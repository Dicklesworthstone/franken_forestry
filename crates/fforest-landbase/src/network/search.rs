use super::{
    MAX_NETWORK_EDGES, MAX_NETWORK_NODES, MAX_PATH_ITEMS, MAX_SEARCH_WORK, NetworkEdge, RoadClass,
    RouteError, RoutePath, identifier, limit, month_check, record,
};
use fforest_core::ids::{Digest32, EdgeId, NodeId};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque},
};

#[derive(Clone, Debug, Eq, PartialEq)]
struct Arc {
    edge: usize,
    next: NodeId,
}

/// Structurally checked, immutable graph over caller-admitted source facts.
/// An explicitly empty graph is known empty; an absent network layer must not
/// be represented by constructing one. No source or legal access is verified.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoadNetwork {
    pub(super) edges: BTreeMap<EdgeId, NetworkEdge>,
    pub(super) one_way: BTreeSet<EdgeId>,
    pub(super) off_property: BTreeSet<EdgeId>,
    adjacency: BTreeMap<NodeId, Vec<Arc>>,
    edge_ids: Vec<EdgeId>,
    id: Digest32,
}
impl RoadNetwork {
    /// Listed one-way edges permit only from -> to. Unlisted edges are
    /// undirected. Attribute lists must refer to existing, unique edge IDs.
    pub fn new(
        edges: &[NetworkEdge],
        one_way: &[EdgeId],
        off_property: &[EdgeId],
    ) -> Result<Self, RouteError> {
        limit("network edges", edges.len(), MAX_NETWORK_EDGES)?;
        limit("oneway rows", one_way.len(), MAX_NETWORK_EDGES)?;
        limit("off-property rows", off_property.len(), MAX_NETWORK_EDGES)?;
        let mut rows = BTreeMap::new();
        for edge in edges {
            identifier("EdgeId", edge.id.as_str())?;
            identifier("NodeId", edge.from.as_str())?;
            identifier("NodeId", edge.to.as_str())?;
            if edge.length_mm == 0 {
                return Err(RouteError::NonPositiveLength {
                    edge: edge.id.clone(),
                });
            }
            if !edge.season.is_valid() {
                return Err(RouteError::InvalidSeason {
                    edge: edge.id.clone(),
                    mask: edge.season.0,
                });
            }
            if rows.insert(edge.id.clone(), edge.clone()).is_some() {
                return Err(RouteError::DuplicateEdge {
                    edge: edge.id.clone(),
                });
            }
        }
        let one_way = attributes(&rows, "oneway", one_way)?;
        let off_property = attributes(&rows, "off_property", off_property)?;
        let mut adjacency: BTreeMap<NodeId, Vec<Arc>> = BTreeMap::new();
        for (index, edge) in rows.values().enumerate() {
            adjacency.entry(edge.from.clone()).or_default().push(Arc {
                edge: index,
                next: edge.to.clone(),
            });
            let reverse = adjacency.entry(edge.to.clone()).or_default();
            if !one_way.contains(&edge.id) {
                reverse.push(Arc {
                    edge: index,
                    next: edge.from.clone(),
                });
            }
        }
        limit("network nodes", adjacency.len(), MAX_NETWORK_NODES)?;
        let id = record::network_id(&rows, &one_way, &off_property)?;
        let edge_ids = rows.keys().cloned().collect();
        Ok(Self {
            edges: rows,
            one_way,
            off_property,
            adjacency,
            edge_ids,
            id,
        })
    }
    pub fn id(&self) -> Digest32 {
        self.id
    }
    pub fn edges(&self) -> impl Iterator<Item = &NetworkEdge> {
        self.edges.values()
    }
    pub fn edge(&self, id: &EdgeId) -> Option<&NetworkEdge> {
        self.edges.get(id)
    }
    pub fn is_one_way(&self, id: &EdgeId) -> bool {
        self.one_way.contains(id)
    }
    pub fn is_off_property(&self, id: &EdgeId) -> bool {
        self.off_property.contains(id)
    }
    pub fn contains_node(&self, id: &NodeId) -> bool {
        self.adjacency.contains_key(id)
    }
    pub fn nodes(&self) -> impl Iterator<Item = &NodeId> {
        self.adjacency.keys()
    }
    pub fn p8_bytes(&self) -> Result<Vec<u8>, RouteError> {
        record::network_bytes(&self.edges, &self.one_way, &self.off_property)
    }

    /// Dijkstra labels compare exact distance then the complete edge sequence
    /// in travel order. Positive lengths make settled labels final, including
    /// equal-distance ties; predecessor IDs never substitute for this order.
    pub fn route_search(
        &self,
        origin: &NodeId,
        target: &NodeId,
        month: u8,
    ) -> Result<Option<RoutePath>, RouteError> {
        self.search(origin, target, month, &mut SearchWork::new())
    }

    pub(super) fn search(
        &self,
        origin: &NodeId,
        target: &NodeId,
        month: u8,
        work: &mut SearchWork,
    ) -> Result<Option<RoutePath>, RouteError> {
        month_check(month)?;
        identifier("NodeId", origin.as_str())?;
        identifier("NodeId", target.as_str())?;
        if !self.adjacency.contains_key(origin) || !self.adjacency.contains_key(target) {
            return Ok(None);
        }
        if origin == target {
            return Ok(Some(RoutePath {
                edges: vec![],
                length_mm: 0,
            }));
        }
        // Indices follow EdgeId byte order, preserving full-sequence ordering
        // while avoiding a deep String clone at every path relaxation.
        let mut best = BTreeMap::from([(origin.clone(), (0_u64, Vec::<usize>::new()))]);
        let mut heap = BinaryHeap::from([Reverse((0_u64, Vec::<usize>::new(), origin.clone()))]);
        let mut settled = BTreeSet::new();
        let mut path_items = 0_usize;
        while let Some(Reverse((length, sequence, node))) = heap.pop() {
            path_items -= sequence.len();
            if best
                .get(&node)
                .is_none_or(|(n, path)| *n != length || path != &sequence)
                || !settled.insert(node.clone())
            {
                continue;
            }
            if &node == target {
                return Ok(Some(RoutePath {
                    edges: sequence
                        .into_iter()
                        .map(|index| self.edge_ids[index].clone())
                        .collect(),
                    length_mm: length,
                }));
            }
            for arc in &self.adjacency[&node] {
                work.debit()?;
                // Do not overflow on an irrelevant return cycle. Positive
                // edge lengths cannot improve an already settled neighbor.
                if settled.contains(&arc.next) {
                    continue;
                }
                let edge = &self.edges[&self.edge_ids[arc.edge]];
                if edge.class == RoadClass::Closed || !edge.season.contains_month(month) {
                    continue;
                }
                let candidate_length = length
                    .checked_add(edge.length_mm)
                    .ok_or(RouteError::LengthOverflow)?;
                let mut candidate_sequence = sequence.clone();
                candidate_sequence.push(arc.edge);
                let candidate = (candidate_length, candidate_sequence);
                if best.get(&arc.next).is_none_or(|old| &candidate < old) {
                    let old_len = best.get(&arc.next).map_or(0, |(_, path)| path.len());
                    path_items = path_items - old_len + 2 * candidate.1.len();
                    limit("stored path indices", path_items, MAX_PATH_ITEMS)?;
                    best.insert(arc.next.clone(), candidate.clone());
                    heap.push(Reverse((candidate.0, candidate.1, arc.next.clone())));
                }
            }
        }
        Ok(None)
    }

    /// Topological reachability respects source direction but ignores class
    /// and season, distinguishing a closure gap from an absent physical path.
    pub(super) fn connected(
        &self,
        origin: &NodeId,
        target: &NodeId,
        work: &mut SearchWork,
    ) -> Result<bool, RouteError> {
        let mut seen = BTreeSet::from([origin.clone()]);
        let mut queue = VecDeque::from([origin.clone()]);
        while let Some(node) = queue.pop_front() {
            if &node == target {
                return Ok(true);
            }
            for arc in self.adjacency.get(&node).into_iter().flatten() {
                work.debit()?;
                if seen.insert(arc.next.clone()) {
                    queue.push_back(arc.next.clone());
                }
            }
        }
        Ok(false)
    }
}

pub(super) struct SearchWork {
    used: usize,
}
impl SearchWork {
    pub(super) fn new() -> Self {
        Self { used: 0 }
    }
    fn debit(&mut self) -> Result<(), RouteError> {
        self.used += 1;
        limit("search arc visits", self.used, MAX_SEARCH_WORK)
    }
}

fn attributes(
    edges: &BTreeMap<EdgeId, NetworkEdge>,
    attribute: &'static str,
    ids: &[EdgeId],
) -> Result<BTreeSet<EdgeId>, RouteError> {
    let mut out = BTreeSet::new();
    for edge in ids {
        if !edges.contains_key(edge) {
            return Err(RouteError::UnknownEdgeAttribute {
                attribute,
                edge: edge.clone(),
            });
        }
        if !out.insert(edge.clone()) {
            return Err(RouteError::DuplicateEdgeAttribute {
                attribute,
                edge: edge.clone(),
            });
        }
    }
    Ok(out)
}

/// Convenience search for a declared undirected graph with no off-property
/// metadata. Use RoadNetwork when source one-way attributes are present.
pub fn route_search(
    edges: &[NetworkEdge],
    origin: &NodeId,
    target: &NodeId,
    month: u8,
) -> Result<Option<RoutePath>, RouteError> {
    RoadNetwork::new(edges, &[], &[])?.route_search(origin, target, month)
}
