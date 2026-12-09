//! Pure-stdin `INV-CX-1`-clean `BD-127` E2E probe (`units`, `adjacency`, `bearing`, `fragmented`,
//! `kinds`, `counts`, `components`, `foil`, `refine`, `external`).
//!
//! Protocol: first line on stdin is `<step>` or `<step> <field>`; remaining stdin bytes are the
//! compact P-8 JSON fixture. Zero `std::fs` / `std::env` / `std::net` calls (`check-caps` 516).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    CellId, Digest32, ExternalOpeningId, LandbaseId, SourceRef, StandId, TileId, UnitId,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId, UnknownWhy};
use fforest_landbase::{
    Adjacency, AgentCode, AmendmentFaceMap, AreaGis, AreaRow, Counted, Coverage, CoverageAtom,
    CrsCode, ExternalOpening, FaceId, FaceIncidence, FootprintRow, Formation, HarvestUnit,
    Knownness, Landbase, LandbaseArtifact, LandbaseManifest, LocalMetricSpec, OpeningKind,
    Producer, Tables, TileAtomGroup, TileSumRow, TopologyEdition, UNIT_SQUARE_METRE, UnitError,
    UnitFormation, UnitRef, UnknownCause, VerticalRef, adjacent_under, area_bound, counts, encode,
    is_fragmented, is_inferred, load, opening_components, refuse_136, true_bearing_ddeg,
    validate_face_map, validate_units,
};

fn int_f(v: &Value, k: &str) -> Result<i128, ()> {
    match v.get(k) {
        Some(Value::Int(n)) => Ok(*n),
        _ => Err(()),
    }
}

fn str_f<'a>(v: &'a Value, k: &str) -> Result<&'a str, ()> {
    match v.get(k) {
        Some(Value::Str(s)) => Ok(s.as_str()),
        _ => Err(()),
    }
}

fn bool_f(v: &Value, k: &str) -> Result<bool, ()> {
    match v.get(k) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(()),
    }
}

fn arr_f<'a>(v: &'a Value, k: &str) -> Result<&'a [Value], ()> {
    match v.get(k) {
        Some(Value::Array(a)) => Ok(a.as_slice()),
        _ => Err(()),
    }
}

fn minimal_manifest(convergence: Vec<(TileId, i32)>) -> LandbaseManifest {
    LandbaseManifest {
        crs: CrsCode("EPSG:5070".to_owned()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 100,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille: 0,
        },
        cell_m: 30,
        tile_cells: 16,
        terrain_subgrid_m: None,
        convergence,
        inputs: Vec::new(),
        producer: Producer::FforestGeo {
            version: "0.0.0-probe".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: Vec::new(),
        tolerances: [10, 5, 100, 250],
        horizon_start: ForestTime::from_micros(441_763_200_000_000),
    }
}

fn minimal_landbase() -> Landbase {
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId {
        tile,
        row: 0,
        col: 0,
    };
    let s1 = StandId::new("S1").expect("S1");
    let q = ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE);
    let b = area_bound(&q, 100);
    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1.clone()]];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![CoverageAtom {
            cell: c0,
            idx: 0,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: 9_000_000,
        }],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: 9_000_000,
    }];
    tables.coverage = vec![Coverage {
        cell: c0,
        unit: UnitRef::Stand(s1.clone()),
        area_cm2: 9_000_000,
    }];
    tables.areas = vec![AreaRow {
        unit: UnitRef::Stand(s1.clone()),
        area: AreaGis {
            area: q,
            bound: b,
            class: EvidenceClass::Derived,
        },
    }];
    tables.knownness = vec![Knownness {
        unit: UnitRef::Stand(s1),
        terrain: Known::Is(()),
        openings: Known::Is(()),
        topology: Known::Is(()),
        openings_known_from: ForestTime::from_micros(441_763_200_000_000),
    }];
    let sealed = encode(&LandbaseArtifact {
        manifest: minimal_manifest(vec![(tile, 0)]),
        tables,
        amendment: None,
    })
    .expect("seal");
    load(&sealed.bytes, &sealed.id).expect("load")
}

fn edition_by_name(name: &str) -> Result<TopologyEdition, ()> {
    match name {
        "wedge-txla-assumed-v1" => Ok(TopologyEdition::wedge_txla_assumed_v1()),
        "fs2-or-coast-assumed-v1" => Ok(TopologyEdition::fs2_or_coast_assumed_v1()),
        "fs2-bc-crown-assumed-v1" => Ok(TopologyEdition::fs2_bc_crown_assumed_v1()),
        _ => Err(()),
    }
}

fn run_units(v: &Value) -> Result<u8, ()> {
    let mut all_stands = Vec::new();
    for s in arr_f(v, "all_stands")? {
        let Value::Str(name) = s else { return Err(()) };
        all_stands.push(StandId::new(name.clone()).map_err(|_| ())?);
    }
    let q = ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE);
    let b = area_bound(&q, 100);
    let mut units = Vec::new();
    let mut forms = Vec::new();
    for u in arr_f(v, "units")? {
        let id = UnitId(u32::try_from(int_f(u, "id")?).map_err(|_| ())?);
        let mut stands = Vec::new();
        for s in arr_f(u, "stands")? {
            let Value::Str(name) = s else { return Err(()) };
            stands.push(StandId::new(name.clone()).map_err(|_| ())?);
        }
        let src = match str_f(u, "formation")? {
            "SingleStand" => Formation::SingleStand,
            "OwnerLayer" => Formation::OwnerLayer {
                source: SourceRef(Digest32([0xA1; 32])),
            },
            "MergeStands" => Formation::MergeStands {
                amendment: Digest32([0xB2; 32]),
            },
            _ => return Err(()),
        };
        units.push(HarvestUnit {
            id,
            stands,
            area: AreaGis {
                area: q,
                bound: b,
                class: EvidenceClass::Derived,
            },
        });
        forms.push(UnitFormation { unit: id, source: src });
    }
    match validate_units(&units, &forms, &all_stands) {
        Ok(()) => println!("{{\"units\":{},\"error\":null,\"exit\":0}}", units.len()),
        Err(UnitError::KernelFormedUnion { .. }) => {
            println!("{{\"units\":{},\"error\":\"KernelFormedUnion\",\"exit\":0}}", units.len())
        }
        Err(e) => println!("{{\"units\":{},\"error\":\"{e:?}\",\"exit\":0}}", units.len()),
    }
    Ok(0)
}

fn run_adjacency(v: &Value) -> Result<u8, ()> {
    let e = TopologyEdition {
        id: RuleEditionId("probe".to_owned()),
        gap_mm: u64::try_from(int_f(v, "gap_mm")?).map_err(|_| ())?,
        corner_contact: bool_f(v, "corner_contact")?,
        counted: None,
        fragmented_bound: 50,
        min_positional_accuracy_mm: None,
        cable_subgrid_m: None,
    };
    let mut flags = Vec::new();
    for p in arr_f(v, "pairs")? {
        let sh = u64::try_from(int_f(p, "shared_edge_mm")?).map_err(|_| ())?;
        let cc = bool_f(p, "corner_contact")?;
        let gm = u64::try_from(int_f(p, "gap_mm")?).map_err(|_| ())?;
        flags.push(if adjacent_under(&e, sh, cc, gm) {
            "1"
        } else {
            "0"
        });
    }
    println!("{{\"adjacent\":\"{}\",\"exit\":0}}", flags.join(","));
    Ok(0)
}

fn run_bearing(v: &Value) -> Result<u8, ()> {
    if bool_f(v, "enclosed")? {
        let adj = Adjacency::new(
            UnitRef::Stand(StandId::new("S1").map_err(|_| ())?),
            UnitRef::Stand(StandId::new("S2").map_err(|_| ())?),
            120_000,
            false,
            0,
            None,
        )
        .map_err(|_| ())?;
        let b = match adj.bearing_ddeg {
            Some(d) => d.to_string(),
            None => "null".to_owned(),
        };
        println!("{{\"bearing\":{b},\"exit\":0}}");
        return Ok(0);
    }
    let mut conv = Vec::new();
    for c in arr_f(v, "convergence")? {
        let y = i32::try_from(int_f(c, "y")?).map_err(|_| ())?;
        let x = i32::try_from(int_f(c, "x")?).map_err(|_| ())?;
        let c_e4 = i32::try_from(int_f(c, "c_e4")?).map_err(|_| ())?;
        conv.push((TileId { y, x }, c_e4));
    }
    let m = minimal_manifest(conv);
    let main = v.get("main").ok_or(())?;
    let wrap = v.get("wrap").ok_or(())?;
    let md = true_bearing_ddeg(
        i64::try_from(int_f(main, "grid_e4")?).map_err(|_| ())?,
        &TileId {
            y: i32::try_from(int_f(main, "y")?).map_err(|_| ())?,
            x: i32::try_from(int_f(main, "x")?).map_err(|_| ())?,
        },
        &m,
    )
    .map_err(|_| ())?;
    let wd = true_bearing_ddeg(
        i64::try_from(int_f(wrap, "grid_e4")?).map_err(|_| ())?,
        &TileId {
            y: i32::try_from(int_f(wrap, "y")?).map_err(|_| ())?,
            x: i32::try_from(int_f(wrap, "x")?).map_err(|_| ())?,
        },
        &m,
    )
    .map_err(|_| ())?;
    println!("{{\"main_ddeg\":{md},\"wrap_ddeg\":{wd},\"exit\":0}}");
    Ok(0)
}

fn run_fragmented(v: &Value) -> Result<u8, ()> {
    let bound = u32::try_from(int_f(v, "bound")?).map_err(|_| ())?;
    let mut flags = Vec::new();
    for s in arr_f(v, "shapes")? {
        let p = u64::try_from(int_f(s, "perimeter_mm")?).map_err(|_| ())?;
        let a = u64::try_from(int_f(s, "area_cm2")?).map_err(|_| ())?;
        flags.push(if is_fragmented(p, a, bound) { "1" } else { "0" });
    }
    println!("{{\"flags\":\"{}\",\"exit\":0}}", flags.join(","));
    Ok(0)
}

fn run_kinds() -> Result<u8, ()> {
    let all = [
        OpeningKind::VerifiedClearcut,
        OpeningKind::VerifiedPartialCut,
        OpeningKind::VerifiedSalvage,
        OpeningKind::NaturalDisturbance {
            agent: AgentCode("fire".to_owned()),
        },
        OpeningKind::LcmsFastLossInferred,
        OpeningKind::LandfireDisturbanceInferred,
    ];
    let inf = all.iter().filter(|k| is_inferred(k)).count();
    println!("{{\"variants\":{},\"inferred\":{inf},\"exit\":0}}", all.len());
    Ok(0)
}

fn run_counts(v: &Value, field_hint: Option<&str>) -> Result<u8, ()> {
    let e = edition_by_name(str_f(v, "edition")?)?;
    let lcms = counts(&e, &OpeningKind::LcmsFastLossInferred);
    let label = match lcms {
        Counted::Counted => "Counted",
        Counted::NotCounted => "NotCounted",
        Counted::Indeterminate => "Indeterminate",
    };
    if lcms == Counted::Indeterminate {
        let lb = minimal_landbase();
        let u = UnitRef::Stand(StandId::new("S1").map_err(|_| ())?);
        let r = refuse_136(&lb, &u, UnknownCause::InferredUnderHarvestOnly);
        let code_str = format!("FFOREST-REF-{}", r.code().0);
        let exit = if field_hint == Some("block") {
            r.exit().0
        } else {
            0
        };
        println!("{{\"lcms\":\"{label}\",\"block\":\"{code_str}\",\"exit\":{exit}}}");
        return Ok(exit);
    }
    println!("{{\"lcms\":\"{label}\",\"block\":null,\"exit\":0}}");
    Ok(0)
}

type ParsedFaceGraph = (
    TopologyEdition,
    BTreeSet<FaceId>,
    Vec<FaceIncidence>,
    BTreeMap<FaceId, u64>,
    BTreeMap<FaceId, String>,
);

fn parse_face_graph(v: &Value) -> Result<ParsedFaceGraph, ()> {
    let e = edition_by_name(str_f(v, "edition")?)?;
    let tile = TileId { y: 0, x: 0 };
    let mut id_map = BTreeMap::<i128, FaceId>::new();
    let mut area_map = BTreeMap::<FaceId, u64>::new();
    let mut stand_map = BTreeMap::<FaceId, String>::new();
    for f in arr_f(v, "faces")? {
        let key = int_f(f, "id")?;
        let c = CellId {
            tile,
            row: u16::try_from(int_f(f, "row")?).map_err(|_| ())?,
            col: u16::try_from(int_f(f, "col")?).map_err(|_| ())?,
        };
        let idx = u16::try_from(int_f(f, "idx")?).map_err(|_| ())?;
        let fid = FaceId::new(c, idx).map_err(|_| ())?;
        let area = u64::try_from(int_f(f, "area_cm2")?).map_err(|_| ())?;
        let stand = str_f(f, "stand")?.to_owned();
        id_map.insert(key, fid);
        area_map.insert(fid, area);
        stand_map.insert(fid, stand);
    }
    let mut active = BTreeSet::new();
    for a in arr_f(v, "active")? {
        let Value::Int(k) = a else { return Err(()) };
        active.insert(*id_map.get(k).ok_or(())?);
    }
    let mut incs = Vec::new();
    for inc in arr_f(v, "incidences")? {
        let a = *id_map.get(&int_f(inc, "a")?).ok_or(())?;
        let b = *id_map.get(&int_f(inc, "b")?).ok_or(())?;
        incs.push(FaceIncidence {
            a,
            b,
            shared_edge_mm: u64::try_from(int_f(inc, "shared_edge_mm")?).map_err(|_| ())?,
            corner_contact: bool_f(inc, "corner_contact")?,
            gap_mm: u64::try_from(int_f(inc, "gap_mm")?).map_err(|_| ())?,
            bearing_ddeg: None,
            edition: e.id.clone(),
        });
    }
    Ok((e, active, incs, area_map, stand_map))
}

fn run_components(v: &Value) -> Result<u8, ()> {
    let (e, active, incs, area_map, _) = parse_face_graph(v)?;
    let comps = opening_components(&active, &incs, &e, &|f| area_map[&f]);
    let total: u64 = comps.iter().map(|(_, a)| *a).sum();
    println!("{{\"components\":{},\"union_cm2\":{total},\"exit\":0}}", comps.len());
    Ok(0)
}

fn run_foil(v: &Value) -> Result<u8, ()> {
    let (_, active, _, _, stand_map) = parse_face_graph(v)?;
    let mut stand_areas = BTreeMap::<String, u64>::new();
    for sa in arr_f(v, "stand_areas")? {
        stand_areas.insert(
            str_f(sa, "stand")?.to_owned(),
            u64::try_from(int_f(sa, "area_cm2")?).map_err(|_| ())?,
        );
    }
    let active_stands: BTreeSet<String> = active.iter().map(|f| stand_map[f].clone()).collect();
    let names: Vec<String> = active_stands.iter().cloned().collect();
    let mut parent: Vec<usize> = (0..names.len()).collect();
    let find = |p: &mut [usize], mut x: usize| {
        while p[x] != x {
            x = p[x];
        }
        x
    };
    for edge in arr_f(v, "unit_adj")? {
        let a = str_f(edge, "a")?;
        let b = str_f(edge, "b")?;
        if let (Some(ia), Some(ib)) = (
            names.iter().position(|n| n == a),
            names.iter().position(|n| n == b),
        ) {
            let ra = find(&mut parent, ia);
            let rb = find(&mut parent, ib);
            if ra != rb {
                parent[rb] = ra;
            }
        }
    }
    let roots: BTreeSet<usize> = (0..names.len()).map(|i| find(&mut parent, i)).collect();
    let foil_area: u64 = names.iter().map(|n| stand_areas[n]).sum();
    let oracle_c = usize::try_from(int_f(v, "oracle_components")?).map_err(|_| ())?;
    let oracle_a = u64::try_from(int_f(v, "oracle_union_cm2")?).map_err(|_| ())?;
    let matches = roots.len() == oracle_c && foil_area == oracle_a;
    println!(
        "{{\"foil_components\":{},\"foil_union_cm2\":{foil_area},\"foil_matches_oracle\":{matches},\"exit\":0}}",
        roots.len()
    );
    Ok(0)
}

fn run_refine(v: &Value) -> Result<u8, ()> {
    let tile = TileId { y: 0, x: 0 };
    let pv = v.get("parent").ok_or(())?;
    let p_cell = CellId {
        tile,
        row: u16::try_from(int_f(pv, "row")?).map_err(|_| ())?,
        col: u16::try_from(int_f(pv, "col")?).map_err(|_| ())?,
    };
    let parent = FaceId::new(p_cell, u16::try_from(int_f(pv, "idx")?).map_err(|_| ())?)
        .map_err(|_| ())?;
    let parent_area = u64::try_from(int_f(pv, "area_cm2")?).map_err(|_| ())?;
    let mut children = Vec::new();
    let mut careas = BTreeMap::new();
    for cv in arr_f(v, "children")? {
        let cc = CellId {
            tile,
            row: u16::try_from(int_f(cv, "row")?).map_err(|_| ())?,
            col: u16::try_from(int_f(cv, "col")?).map_err(|_| ())?,
        };
        let cf = FaceId::new(cc, u16::try_from(int_f(cv, "idx")?).map_err(|_| ())?)
            .map_err(|_| ())?;
        careas.insert(cf, u64::try_from(int_f(cv, "area_cm2")?).map_err(|_| ())?);
        children.push(cf);
    }
    let map = AmendmentFaceMap { parent, children };
    let valid = validate_face_map(&map, parent_area, &|f| careas[&f]).is_ok();
    println!("{{\"valid\":{valid},\"exit\":0}}");
    Ok(0)
}

fn run_external(v: &Value) -> Result<u8, ()> {
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId {
        tile,
        row: 0,
        col: 0,
    };
    let fp = FootprintRow::exact(vec![(c0, 0)], vec![FaceId::new(c0, 0).map_err(|_| ())?]);
    let mut tables = Tables::empty();
    let mut ids = Vec::new();
    for raw_id in arr_f(v, "ids")? {
        let Value::Str(s) = raw_id else {
            return Err(());
        };
        let ext_id = ExternalOpeningId::new(s.clone()).map_err(|_| ())?;
        ids.push(ext_id.clone());
        tables.external_openings.push(ExternalOpening {
            id: ext_id,
            footprint: fp.to_ref(LandbaseId(Digest32([0; 32]))),
            area: ExactQty::new(4_500_000, 4, UNIT_SQUARE_METRE),
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: OpeningKind::LcmsFastLossInferred,
        });
    }
    tables.footprints = vec![fp];
    tables.dict_external_opening = vec![vec![], ids];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: vec![CoverageAtom {
            cell: c0,
            idx: 0,
            slots: [0, 0, 0, 0, 0, 1],
            area_cm2: 9_000_000,
        }],
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: 9_000_000,
    }];
    let sealed = encode(&LandbaseArtifact {
        manifest: minimal_manifest(vec![(tile, 0)]),
        tables,
        amendment: None,
    })
    .map_err(|_| ())?;
    let mut leaked = 0usize;
    for tok in arr_f(v, "forbidden_tokens")? {
        let Value::Str(s) = tok else { return Err(()) };
        if sealed
            .bytes
            .windows(s.len())
            .any(|w| w == s.as_bytes())
        {
            leaked += 1;
        }
    }
    println!("{{\"leaked_identity\":{leaked},\"exit\":0}}");
    Ok(0)
}

fn main() -> ExitCode {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() {
        return ExitCode::from(8);
    }
    let Some((header, body)) = raw.split_once('\n') else {
        return ExitCode::from(8);
    };
    let mut parts = header.split_whitespace();
    let Some(step) = parts.next() else {
        return ExitCode::from(8);
    };
    let field_hint = parts.next();
    let Ok(val) = canonical::decode(body.trim().as_bytes()) else {
        return ExitCode::from(8);
    };
    let res = match step {
        "units" => run_units(&val),
        "adjacency" => run_adjacency(&val),
        "bearing" => run_bearing(&val),
        "fragmented" => run_fragmented(&val),
        "kinds" => run_kinds(),
        "counts" => run_counts(&val, field_hint),
        "components" => run_components(&val),
        "foil" => run_foil(&val),
        "refine" => run_refine(&val),
        "external" => run_external(&val),
        _ => Err(()),
    };
    match res {
        Ok(code) => ExitCode::from(code),
        Err(()) => ExitCode::from(8),
    }
}
