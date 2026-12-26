use super::{
    MAX_NETWORK_EDGES, MAX_NETWORK_NODES, MAX_PATH_ITEMS, MAX_SEARCH_WORK, NetworkEdge, RoadClass,
    RouteError, RoutePath, identifier, limit, month_check, record,
};
use fforest_core::ids::{Digest32, EdgeId, NodeId};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, VecDeque},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PathNode {
    parent: Option<usize>,
    edge: usize,
    depth: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct HeapLabel {
    length: u64,
    path: Option<usize>,
    node: NodeId,
}

fn path_depth(path: Option<usize>, nodes: &[PathNode]) -> u32 {
    path.map_or(0, |idx| nodes[idx].depth)
}

fn ancestor_at(mut path: Option<usize>, mut steps: u32, nodes: &[PathNode]) -> Option<usize> {
    while steps > 0 {
        path = nodes[path.expect("ancestor depth within path")].parent;
        steps -= 1;
    }
    path
}

/// Exact lexicographical comparison of two edge-index sequences in travel order,
/// matching `Vec<usize>::cmp` (UTF-8 byte order via sorted `EdgeId` indices,
/// proper prefix < longer sequence) with zero heap allocations.
fn compare_paths(a: Option<usize>, b: Option<usize>, nodes: &[PathNode]) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let da = path_depth(a, nodes);
    let db = path_depth(b, nodes);
    let common = da.min(db);
    let mut pa = ancestor_at(a, da - common, nodes);
    let mut pb = ancestor_at(b, db - common, nodes);
    let mut earliest_diff: Option<(usize, usize)> = None;
    while pa != pb {
        let na = nodes[pa.expect("common depth a")];
        let nb = nodes[pb.expect("common depth b")];
        if na.edge != nb.edge {
            earliest_diff = Some((na.edge, nb.edge));
        }
        pa = na.parent;
        pb = nb.parent;
    }
    match earliest_diff {
        Some((ea, eb)) => ea.cmp(&eb),
        None => da.cmp(&db),
    }
}

/// Exact comparison of `(parent + [edge])` against `other` without allocating a `PathNode`.
fn compare_extended_with(
    parent: Option<usize>,
    edge: usize,
    other: Option<usize>,
    nodes: &[PathNode],
) -> Ordering {
    let da = path_depth(parent, nodes) + 1;
    let db = path_depth(other, nodes);
    if db == 0 {
        return Ordering::Greater;
    }
    let mut earliest_diff: Option<(usize, usize)> = None;
    let (mut pa, mut pb) = if da <= db {
        let b_at_da = ancestor_at(other, db - da, nodes);
        let nb = nodes[b_at_da.expect("db >= da >= 1")];
        if edge != nb.edge {
            earliest_diff = Some((edge, nb.edge));
        }
        (parent, nb.parent)
    } else {
        let a_at_db = ancestor_at(parent, (da - 1) - db, nodes);
        (a_at_db, other)
    };
    while pa != pb {
        let na = nodes[pa.expect("common depth a")];
        let nb = nodes[pb.expect("common depth b")];
        if na.edge != nb.edge {
            earliest_diff = Some((na.edge, nb.edge));
        }
        pa = na.parent;
        pb = nb.parent;
    }
    match earliest_diff {
        Some((ea, eb)) => ea.cmp(&eb),
        None => da.cmp(&db),
    }
}

fn cmp_heap_labels(a: &HeapLabel, b: &HeapLabel, nodes: &[PathNode]) -> Ordering {
    a.length
        .cmp(&b.length)
        .then_with(|| compare_paths(a.path, b.path, nodes))
        .then_with(|| a.node.cmp(&b.node))
}

struct LabelHeap {
    data: Vec<HeapLabel>,
}

impl LabelHeap {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn push(&mut self, item: HeapLabel, nodes: &[PathNode]) {
        let mut idx = self.data.len();
        self.data.push(item);
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if cmp_heap_labels(&self.data[idx], &self.data[parent], nodes) == Ordering::Less {
                self.data.swap(idx, parent);
                idx = parent;
            } else {
                break;
            }
        }
    }

    fn pop(&mut self, nodes: &[PathNode]) -> Option<HeapLabel> {
        if self.data.is_empty() {
            return None;
        }
        let top = self.data.swap_remove(0);
        let len = self.data.len();
        let mut idx = 0;
        loop {
            let left = 2 * idx + 1;
            if left >= len {
                break;
            }
            let right = left + 1;
            let smallest = if right < len
                && cmp_heap_labels(&self.data[right], &self.data[left], nodes) == Ordering::Less
            {
                right
            } else {
                left
            };
            if cmp_heap_labels(&self.data[smallest], &self.data[idx], nodes) == Ordering::Less {
                self.data.swap(idx, smallest);
                idx = smallest;
            } else {
                break;
            }
        }
        Some(top)
    }
}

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
        self.search_with_path_limit(origin, target, month, work, MAX_PATH_ITEMS)
    }

    pub(super) fn search_with_path_limit(
        &self,
        origin: &NodeId,
        target: &NodeId,
        month: u8,
        work: &mut SearchWork,
        max_path_items: usize,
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
        // Persistent shared-prefix parent-pointer arena: indices follow EdgeId
        // byte order, retaining one stored index per improving relaxation while
        // preserving exact (length_mm, complete edge sequence) ordering.
        let mut nodes: Vec<PathNode> = Vec::new();
        let mut best: BTreeMap<NodeId, (u64, Option<usize>)> =
            BTreeMap::from([(origin.clone(), (0_u64, None))]);
        let mut heap = LabelHeap::new();
        heap.push(
            HeapLabel {
                length: 0,
                path: None,
                node: origin.clone(),
            },
            &nodes,
        );
        let mut settled = BTreeSet::new();
        while let Some(HeapLabel { length, path, node }) = heap.pop(&nodes) {
            if best.get(&node) != Some(&(length, path)) || !settled.insert(node.clone()) {
                continue;
            }
            if &node == target {
                let mut indices = Vec::with_capacity(path_depth(path, &nodes) as usize);
                let mut cursor = path;
                while let Some(idx) = cursor {
                    let entry = nodes[idx];
                    indices.push(entry.edge);
                    cursor = entry.parent;
                }
                indices.reverse();
                return Ok(Some(RoutePath {
                    edges: indices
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
                let improves = match best.get(&arc.next) {
                    None => true,
                    Some(&(old_len, old_path)) => match candidate_length.cmp(&old_len) {
                        Ordering::Less => true,
                        Ordering::Greater => false,
                        Ordering::Equal => {
                            compare_extended_with(path, arc.edge, old_path, &nodes)
                                == Ordering::Less
                        }
                    },
                };
                if improves {
                    limit("stored path indices", nodes.len() + 1, max_path_items)?;
                    let node_idx = nodes.len();
                    nodes.push(PathNode {
                        parent: path,
                        edge: arc.edge,
                        depth: path_depth(path, &nodes) + 1,
                    });
                    best.insert(arc.next.clone(), (candidate_length, Some(node_idx)));
                    heap.push(
                        HeapLabel {
                            length: candidate_length,
                            path: Some(node_idx),
                            node: arc.next.clone(),
                        },
                        &nodes,
                    );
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
