//! Pure-stdin `INV-CX-1`-clean `BD-128` E2E probe (`route`, `closure`, `season`, `tie1`, `tie2`,
//! `attach`, `offprop`, `basis`).
//!
//! Protocol: first line on stdin is the step name; remaining bytes are a canonical P-8 JSON route
//! fixture. Zero `std::fs` / `std::env` / `std::net` calls (`xtask check-caps` 516 clean).
//! Exits `0` on success and `3` on malformed input or [`RouteError`].

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{AoaId, CellId, Digest32, EdgeId, MarketNodeId, NodeId, TileId, UnitId};
use fforest_core::time::SeasonMask;
use fforest_core::units::EvidenceClass;
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteEvidence,
    RouteGapReason, RouteInputs, UnitAccess, compile_routes,
};

struct ParsedFixture {
    edges: Vec<NetworkEdge>,
    one_way: Vec<EdgeId>,
    off_property: Vec<EdgeId>,
    units: Vec<UnitId>,
    access: Vec<UnitAccess>,
    attach: Vec<MarketAttach>,
    node_cells: Vec<NodeCell>,
    market_cells: Vec<(MarketNodeId, CellId)>,
    oracle_lane: bool,
}

fn str_field<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    match v.get(k) {
        Some(Value::Str(s)) => Ok(s.as_str()),
        _ => Err(format!("missing or non-string field `{k}`")),
    }
}

fn int_field(v: &Value, k: &str) -> Result<i128, String> {
    match v.get(k) {
        Some(Value::Int(n)) => Ok(*n),
        _ => Err(format!("missing or non-int field `{k}`")),
    }
}

fn bool_field(v: &Value, k: &str) -> Result<bool, String> {
    match v.get(k) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(format!("missing or non-bool field `{k}`")),
    }
}

fn arr_field<'a>(v: &'a Value, k: &str) -> Result<&'a [Value], String> {
    match v.get(k) {
        Some(Value::Array(xs)) => Ok(xs.as_slice()),
        _ => Err(format!("missing or non-array field `{k}`")),
    }
}

fn parse_cell(v: &Value) -> Result<CellId, String> {
    let Value::Array(xs) = v else {
        return Err("cell must be 4-element array".into());
    };
    if xs.len() != 4 {
        return Err("cell must have 4 elements".into());
    }
    let get = |i: usize| -> Result<i128, String> {
        match xs[i] {
            Value::Int(n) => Ok(n),
            _ => Err("cell component must be integer".into()),
        }
    };
    let y = i32::try_from(get(0)?).map_err(|_| "tile.y out of i32 range")?;
    let x = i32::try_from(get(1)?).map_err(|_| "tile.x out of i32 range")?;
    let row = u16::try_from(get(2)?).map_err(|_| "cell.row out of u16 range")?;
    let col = u16::try_from(get(3)?).map_err(|_| "cell.col out of u16 range")?;
    Ok(CellId {
        tile: TileId { y, x },
        row,
        col,
    })
}

fn parse_basis(v: &Value) -> Result<DistanceBasis, String> {
    match v {
        Value::Str(s) if s == "GeodesicEllipsoid" => Ok(DistanceBasis::GeodesicEllipsoid),
        Value::Str(s) if s == "LocalTangentGround" => Ok(DistanceBasis::LocalTangentGround),
        Value::Object(_) => {
            let ppm = int_field(v, "ProjectedGrid")?;
            let max_scale_err_ppm =
                u32::try_from(ppm).map_err(|_| "ProjectedGrid ppm out of u32 range")?;
            Ok(DistanceBasis::ProjectedGrid { max_scale_err_ppm })
        }
        _ => Err("invalid distance_basis".into()),
    }
}

fn parse_fixture(raw: &str) -> Result<ParsedFixture, String> {
    let doc = canonical::decode(raw.trim().as_bytes()).map_err(|e| format!("p8 decode: {e}"))?;

    let mut edges = Vec::new();
    for ev in arr_field(&doc, "edges")? {
        let id = EdgeId::new(str_field(ev, "id")?).map_err(|e| format!("edge id: {e}"))?;
        let from = NodeId::new(str_field(ev, "from")?).map_err(|e| format!("from id: {e}"))?;
        let to = NodeId::new(str_field(ev, "to")?).map_err(|e| format!("to id: {e}"))?;
        let length_mm =
            u64::try_from(int_field(ev, "length_mm")?).map_err(|_| "length_mm out of u64 range")?;
        let basis_v = ev
            .get("distance_basis")
            .ok_or_else(|| "missing distance_basis".to_owned())?;
        let distance_basis = parse_basis(basis_v)?;
        let class: RoadClass = str_field(ev, "class")?
            .parse()
            .map_err(|e| format!("road class: {e}"))?;
        let grade_permille = i16::try_from(int_field(ev, "grade_permille")?)
            .map_err(|_| "grade_permille out of i16 range")?;
        let season_u16 =
            u16::try_from(int_field(ev, "season")?).map_err(|_| "season out of u16 range")?;
        edges.push(NetworkEdge {
            id,
            from,
            to,
            length_mm,
            distance_basis,
            class,
            grade_permille,
            season: SeasonMask(season_u16),
        });
    }

    let mut one_way = Vec::new();
    for v in arr_field(&doc, "one_way")? {
        let Value::Str(s) = v else {
            return Err("one_way entry must be string".into());
        };
        one_way.push(EdgeId::new(s).map_err(|e| format!("one_way id: {e}"))?);
    }

    let mut off_property = Vec::new();
    for v in arr_field(&doc, "off_property")? {
        let Value::Str(s) = v else {
            return Err("off_property entry must be string".into());
        };
        off_property.push(EdgeId::new(s).map_err(|e| format!("off_property id: {e}"))?);
    }

    let mut units = Vec::new();
    for v in arr_field(&doc, "units")? {
        let Value::Int(n) = v else {
            return Err("unit entry must be int".into());
        };
        let id = u32::try_from(*n).map_err(|_| "unit id out of u32 range")?;
        units.push(UnitId(id));
    }

    let mut access = Vec::new();
    for av in arr_field(&doc, "access")? {
        let unit = u32::try_from(int_field(av, "unit")?).map_err(|_| "access.unit out of u32")?;
        let node = NodeId::new(str_field(av, "node")?).map_err(|e| format!("access.node: {e}"))?;
        access.push(UnitAccess {
            unit: UnitId(unit),
            node,
        });
    }

    let mut attach = Vec::new();
    for av in arr_field(&doc, "attach")? {
        let node =
            MarketNodeId::new(str_field(av, "node")?).map_err(|e| format!("attach.node: {e}"))?;
        let at = NodeId::new(str_field(av, "at")?).map_err(|e| format!("attach.at: {e}"))?;
        attach.push(MarketAttach { node, at });
    }

    let mut node_cells = Vec::new();
    for nv in arr_field(&doc, "node_cells")? {
        let node =
            NodeId::new(str_field(nv, "node")?).map_err(|e| format!("node_cells.node: {e}"))?;
        let cv = nv.get("cell").ok_or_else(|| "missing node_cells.cell".to_owned())?;
        node_cells.push(NodeCell {
            node,
            cell: parse_cell(cv)?,
        });
    }

    let mut market_cells = Vec::new();
    for mv in arr_field(&doc, "market_cells")? {
        let node = MarketNodeId::new(str_field(mv, "node")?)
            .map_err(|e| format!("market_cells.node: {e}"))?;
        let cv = mv
            .get("cell")
            .ok_or_else(|| "missing market_cells.cell".to_owned())?;
        market_cells.push((node, parse_cell(cv)?));
    }

    let oracle_lane = bool_field(&doc, "oracle_lane")?;

    Ok(ParsedFixture {
        edges,
        one_way,
        off_property,
        units,
        access,
        attach,
        node_cells,
        market_cells,
        oracle_lane,
    })
}

/// Planted BD-128 foil: Dijkstra that breaks equal-distance ties by the smallest incoming edge
/// (last edge at the relaxed node) instead of the full edge-id sequence in travel order.
fn last_edge_foil(
    edges: &[NetworkEdge],
    one_way: &[EdgeId],
    origin: &NodeId,
    target: &NodeId,
    month: u8,
) -> Option<Vec<EdgeId>> {
    let ow: BTreeSet<&str> = one_way.iter().map(EdgeId::as_str).collect();
    let mut adj: BTreeMap<&str, Vec<(&str, &str, u64)>> = BTreeMap::new();
    for e in edges {
        if e.class == RoadClass::Closed || !e.season.contains_month(month) {
            continue;
        }
        adj.entry(e.from.as_str())
            .or_default()
            .push((e.to.as_str(), e.id.as_str(), e.length_mm));
        if !ow.contains(e.id.as_str()) {
            adj.entry(e.to.as_str())
                .or_default()
                .push((e.from.as_str(), e.id.as_str(), e.length_mm));
        }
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
                let better = best.get(v).is_none_or(|&(od, oe, _)| (nd, eid) < (od, oe));
                if better {
                    best.insert(v, (nd, eid, u));
                    heap.push(Reverse((nd, eid, v)));
                }
            }
        }
    }
    None
}

fn gap_reason_str(r: RouteGapReason) -> &'static str {
    match r {
        RouteGapReason::Closed => "Closed",
        RouteGapReason::Unattached => "Unattached",
        RouteGapReason::NoPath => "NoPath",
        RouteGapReason::MixedBasis => "MixedBasis",
    }
}

fn evidence_tag(e: &EvidenceClass) -> &'static str {
    match e {
        EvidenceClass::Derived => "Derived",
        EvidenceClass::Transferred { .. } => "Transferred",
        EvidenceClass::Measured => "Measured",
        EvidenceClass::Assumed => "Assumed",
        _ => "Other",
    }
}

fn run(step: &str, body: &str) -> Result<Value, String> {
    if !matches!(
        step,
        "route" | "closure" | "season" | "tie1" | "tie2" | "attach" | "offprop" | "basis"
    ) {
        return Err(format!("unknown step `{step}`"));
    }
    let fx = parse_fixture(body)?;
    let net = RoadNetwork::new(&fx.edges, &fx.one_way, &fx.off_property)
        .map_err(|e| format!("network: {e}"))?;
    let aoa = AoaId(Digest32::derive(
        "FMT-LB-1/aoa",
        b"bd128-landbase-routes-probe",
    ));
    let tables = compile_routes(
        &net,
        RouteInputs {
            units: &fx.units,
            access: &fx.access,
            attach: &fx.attach,
            node_cells: &fx.node_cells,
            market_cells: &fx.market_cells,
            evidence: RouteEvidence {
                oracle_lane: fx.oracle_lane,
                transfer_aoa: aoa,
            },
        },
    )
    .map_err(|e| format!("compile_routes: {e}"))?;

    let mut claims_json = Vec::new();
    let mut seasons_parts = Vec::new();
    for c in tables.claims() {
        let p = tables
            .provenance(c.provenance)
            .ok_or_else(|| "missing provenance row".to_owned())?;
        let edge_strs: Vec<&str> = p.edges.iter().map(EdgeId::as_str).collect();
        let joined = edge_strs.join(",");
        let sh = format!("{:04X}", c.season.0);
        seasons_parts.push(format!("{sh}:{joined}"));
        let mix_val = Value::Array(
            c.class_mix
                .iter()
                .map(|(rc, qty)| {
                    obj([
                        ("class", Value::str(rc.as_str())),
                        ("mm", Value::Int(qty.mantissa)),
                    ])
                })
                .collect(),
        );
        claims_json.push(obj([
            ("class_mix", mix_val),
            ("distance_mm", Value::Int(c.distance.mantissa)),
            (
                "edges",
                Value::Array(edge_strs.into_iter().map(Value::str).collect()),
            ),
            ("evidence", Value::str(evidence_tag(&p.evidence))),
            ("off_property_mm", Value::Int(i128::from(p.off_property_mm))),
            ("season_hex", Value::str(sh)),
        ]));
    }

    let gaps_json: Vec<Value> = tables
        .gaps()
        .iter()
        .map(|g| {
            obj([
                ("node", Value::str(g.node.as_str())),
                ("reason", Value::str(gap_reason_str(g.reason))),
                ("season_hex", Value::str(format!("{:04X}", g.season.0))),
                ("unit", Value::Int(i128::from(g.unit.0))),
            ])
        })
        .collect();

    let first_claim = tables.claims().first();
    let first_prov = first_claim.and_then(|c| tables.provenance(c.provenance));
    let path_str = first_prov.map(|p| {
        p.edges
            .iter()
            .map(EdgeId::as_str)
            .collect::<Vec<_>>()
            .join(",")
    });
    let distance_val = first_claim.map_or(Value::Null, |c| Value::Int(c.distance.mantissa));
    let evidence_val = first_prov.map_or(Value::Null, |p| Value::str(evidence_tag(&p.evidence)));
    let off_prop_val =
        first_prov.map_or(Value::Null, |p| Value::Int(i128::from(p.off_property_mm)));
    let gap_val = tables
        .gaps()
        .first()
        .map_or(Value::Null, |g| Value::str(gap_reason_str(g.reason)));

    let foil_differs = if let (Some(a), Some(t), Some(p)) =
        (fx.access.first(), fx.attach.first(), first_prov)
    {
        let foil = last_edge_foil(&fx.edges, &fx.one_way, &a.node, &t.at, 1);
        Value::Bool(foil.as_deref() != Some(p.edges.as_slice()))
    } else {
        Value::Bool(false)
    };

    Ok(obj([
        ("claims", Value::Array(claims_json)),
        ("distance_mm", distance_val),
        ("evidence", evidence_val),
        ("exit", Value::Int(0)),
        ("foil_differs", foil_differs),
        ("gap", gap_val),
        ("gaps", Value::Array(gaps_json)),
        ("off_property_mm", off_prop_val),
        ("path", path_str.map_or(Value::Null, Value::str)),
        ("seasons", Value::str(seasons_parts.join(";"))),
        ("step", Value::str(step)),
    ]))
}

fn main() -> ExitCode {
    let mut buf = String::new();
    if io::stdin().read_to_string(&mut buf).is_err() {
        println!("{{\"error\":\"stdin_read\",\"exit\":3}}");
        return ExitCode::from(3);
    }
    let Some((first, rest)) = buf.split_once('\n') else {
        println!("{{\"error\":\"missing_step_newline\",\"exit\":3}}");
        return ExitCode::from(3);
    };
    let step = first.trim();
    match run(step, rest) {
        Ok(val) => {
            let out = canonical::encode(&val).expect("canonical probe JSON");
            println!("{}", String::from_utf8(out).expect("UTF-8 P-8 JSON"));
            ExitCode::SUCCESS
        }
        Err(msg) => {
            let err = obj([("error", Value::str(msg)), ("exit", Value::Int(3))]);
            let out = canonical::encode(&err).expect("canonical error JSON");
            println!("{}", String::from_utf8(out).expect("UTF-8 P-8 JSON"));
            ExitCode::from(3)
        }
    }
}
