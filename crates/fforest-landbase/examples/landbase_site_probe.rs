//! Pure-stdin `INV-CX-1`-clean `BD-126` E2E probe (`stand-site`, `unit-terrain`, `eco-unit`).
//!
//! Protocol: first line on stdin is the step name (`stand-site` | `unit-terrain` | `eco-unit`);
//! remaining stdin bytes are the compact P-8 JSON fixture. Zero `std::fs` / `std::env` / `std::net`
//! calls (`xtask check-caps` 516 clean).

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::process::ExitCode;

use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::EcoUnitCode;
use fforest_core::ids::{
    CellId, ClassCommitment, Digest32, FamilyDigest, HostId, StandId, TileId, TruthCommitment,
    WorldId, WorldKind,
};
use fforest_core::units::{EvidenceClass, Known, UnknownWhy};
use fforest_landbase::{
    CellTerrain, Coverage, EcoCrosswalk, StandSite, TerrainClass, TerrainSource, UnitRef,
    fvs_sn_for_stand, harvest_unit_terrain, sim_eco_default, stand_site, unit_terrain,
};

const SYN_CROSSWALK: &[u8] = include_bytes!("../tests/fixtures/site/eco_crosswalk_syn.toml");

fn cell(row: u16, col: u16) -> CellId {
    CellId {
        tile: TileId { y: 0, x: 0 },
        row,
        col,
    }
}

fn int_field(v: &Value, k: &str) -> Result<i128, ()> {
    match v.get(k) {
        Some(Value::Int(n)) => Ok(*n),
        _ => Err(()),
    }
}

fn opt_u16_field(v: &Value, k: &str) -> Result<Option<u16>, ()> {
    match v.get(k) {
        Some(Value::Null) => Ok(None),
        Some(Value::Int(n)) => u16::try_from(*n).map(Some).map_err(|_| ()),
        _ => Err(()),
    }
}

fn str_field<'a>(v: &'a Value, k: &str) -> Result<&'a str, ()> {
    match v.get(k) {
        Some(Value::Str(s)) => Ok(s.as_str()),
        _ => Err(()),
    }
}

fn bool_field(v: &Value, k: &str) -> Result<bool, ()> {
    match v.get(k) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(()),
    }
}

fn arr_field<'a>(v: &'a Value, k: &str) -> Result<&'a [Value], ()> {
    match v.get(k) {
        Some(Value::Array(a)) => Ok(a.as_slice()),
        _ => Err(()),
    }
}

fn class_str(c: TerrainClass) -> &'static str {
    match c {
        TerrainClass::Ground => "Ground",
        TerrainClass::GroundSteep => "GroundSteep",
        TerrainClass::CableCandidate => "CableCandidate",
        TerrainClass::Unknown => "Unknown",
    }
}

fn source_str(s: TerrainSource) -> &'static str {
    match s {
        TerrainSource::Dem30 => "Dem30",
        TerrainSource::Dem10Sparse => "Dem10Sparse",
        TerrainSource::NativeFine { .. } => "NativeFine",
    }
}

fn run_stand_site(v: &Value) -> Result<(), ()> {
    let stand = StandId::new(str_field(v, "stand")?).map_err(|_| ())?;
    let unit = UnitRef::Stand(stand.clone());
    let mut cover = Vec::new();
    for item in arr_field(v, "cover")? {
        let row = u16::try_from(int_field(item, "row")?).map_err(|_| ())?;
        let col = u16::try_from(int_field(item, "col")?).map_err(|_| ())?;
        let area_cm2 = u32::try_from(int_field(item, "area_cm2")?).map_err(|_| ())?;
        cover.push(Coverage {
            cell: cell(row, col),
            unit: unit.clone(),
            area_cm2,
        });
    }
    let mut tmap = BTreeMap::<CellId, CellTerrain>::new();
    for item in arr_field(v, "terrain")? {
        let row = u16::try_from(int_field(item, "row")?).map_err(|_| ())?;
        let col = u16::try_from(int_field(item, "col")?).map_err(|_| ())?;
        let elev_dm = i32::try_from(int_field(item, "elev_dm")?).map_err(|_| ())?;
        let slope_permille = u16::try_from(int_field(item, "slope_permille")?).map_err(|_| ())?;
        let aspect_ddeg = opt_u16_field(item, "aspect_ddeg")?;
        let c = cell(row, col);
        tmap.insert(
            c,
            CellTerrain {
                cell: c,
                elev_dm,
                slope_permille,
                aspect_ddeg,
            },
        );
    }
    let site = stand_site(&stand, &cover, &|c| tmap.get(c).copied(), &[]).map_err(|_| ())?;
    let asp = match site.aspect_ddeg {
        Some(a) => a.to_string(),
        None => "null".to_owned(),
    };
    println!(
        "{{\"slope_permille\":{},\"slope_cos_aspect_permille\":{},\"slope_sin_aspect_permille\":{},\"aspect_ddeg\":{},\"elev_dm\":{},\"exit\":0}}",
        site.slope_permille,
        site.slope_cos_aspect_permille,
        site.slope_sin_aspect_permille,
        asp,
        site.elev_dm
    );
    Ok(())
}

fn run_unit_terrain(v: &Value) -> Result<(), ()> {
    let mode = str_field(v, "mode")?;
    let mut cover = Vec::new();
    for item in arr_field(v, "cover")? {
        let row = u16::try_from(int_field(item, "row")?).map_err(|_| ())?;
        let col = u16::try_from(int_field(item, "col")?).map_err(|_| ())?;
        let area_cm2 = u32::try_from(int_field(item, "area_cm2")?).map_err(|_| ())?;
        let sname = item
            .get("stand")
            .and_then(|s| match s {
                Value::Str(x) => Some(x.as_str()),
                _ => None,
            })
            .unwrap_or("S1");
        let stand = StandId::new(sname).map_err(|_| ())?;
        cover.push(Coverage {
            cell: cell(row, col),
            unit: UnitRef::Stand(stand),
            area_cm2,
        });
    }
    let mut tmap = BTreeMap::<CellId, (CellTerrain, bool)>::new();
    for item in arr_field(v, "terrain")? {
        let row = u16::try_from(int_field(item, "row")?).map_err(|_| ())?;
        let col = u16::try_from(int_field(item, "col")?).map_err(|_| ())?;
        let slope_permille = u16::try_from(int_field(item, "slope_permille")?).map_err(|_| ())?;
        let subgrid = bool_field(item, "subgrid")?;
        let c = cell(row, col);
        let aspect_ddeg = if slope_permille == 0 { None } else { Some(0) };
        tmap.insert(
            c,
            (
                CellTerrain {
                    cell: c,
                    elev_dm: 0,
                    slope_permille,
                    aspect_ddeg,
                },
                subgrid,
            ),
        );
    }
    let (p50, p90, cls, src) = match mode {
        "unit" => {
            let uname = StandId::new(str_field(v, "unit")?).map_err(|_| ())?;
            let ut = unit_terrain(
                &UnitRef::Stand(uname),
                &cover,
                &|c| tmap.get(c).map(|x| x.0),
                &|c| tmap.get(c).is_some_and(|x| x.1),
            )
            .ok_or(())?;
            (
                ut.slope_p50_permille,
                ut.slope_p90_permille,
                ut.class,
                ut.source,
            )
        }
        "harvest_union" => harvest_unit_terrain(
            &cover,
            &|c| tmap.get(c).map(|x| x.0),
            &|c| tmap.get(c).is_some_and(|x| x.1),
        )
        .ok_or(())?,
        _ => return Err(()),
    };
    println!(
        "{{\"slope_p50_permille\":{},\"slope_p90_permille\":{},\"class\":\"{}\",\"source\":\"{}\",\"exit\":0}}",
        p50,
        p90,
        class_str(cls),
        source_str(src)
    );
    Ok(())
}

fn known_eco_label<T: AsRef<str>>(k: Known<T>) -> String {
    match k {
        Known::Is(v) => v.as_ref().to_owned(),
        Known::Unknown(UnknownWhy::NoCrosswalkRow) => "Unknown(NoCrosswalkRow)".to_owned(),
        Known::Unknown(UnknownWhy::NoEvidence) => "Unknown(NoEvidence)".to_owned(),
        Known::Unknown(UnknownWhy::OutsideMirror) => "Unknown(OutsideMirror)".to_owned(),
        Known::Unknown(UnknownWhy::Unrecorded) => "Unknown(Unrecorded)".to_owned(),
    }
}

fn run_eco_unit(v: &Value) -> Result<(), ()> {
    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).map_err(|_| ())?;
    let no_row_sym = EcoUnitCode(str_field(v, "no_row_symbol")?.to_owned());
    let no_row = match xwalk.fvs_sn(&no_row_sym) {
        Known::Is(k) => k.0,
        Known::Unknown(w) => known_eco_label::<String>(Known::Unknown(w)),
    };
    let mut subs = Vec::new();
    for item in arr_field(v, "subsections")? {
        let sym = EcoUnitCode(str_field(item, "symbol")?.to_owned());
        let area = u64::try_from(int_field(item, "area_cm2")?).map_err(|_| ())?;
        subs.push((sym, area));
    }
    let stand = StandId::new("S1").map_err(|_| ())?;
    let c0 = cell(0, 0);
    let cov = [Coverage {
        cell: c0,
        unit: UnitRef::Stand(stand.clone()),
        area_cm2: 9_000_000,
    }];
    let ct = CellTerrain {
        cell: c0,
        elev_dm: 100,
        slope_permille: 0,
        aspect_ddeg: None,
    };
    let site = stand_site(&stand, &cov, &|_| Some(ct), &subs).map_err(|_| ())?;
    let largest = match site.eco_unit {
        Known::Is(code) => code.0,
        Known::Unknown(w) => known_eco_label::<String>(Known::Unknown(w)),
    };
    let sim_def = sim_eco_default(Some(str_field(v, "sim_default")?), true)
        .map_err(|_| ())?
        .ok_or(())?;
    let d = Digest32([0x11; 32]);
    let sim_world = WorldKind::Sim {
        world: WorldId(d),
        truth: TruthCommitment::new(
            FamilyDigest(d),
            d,
            vec![ClassCommitment::new("wedge", d)],
            HostId::new("sealer-1").map_err(|_| ())?,
        )
        .map_err(|_| ())?,
    };
    let missing_site = StandSite {
        stand,
        slope_permille: 0,
        slope_cos_aspect_permille: 0,
        slope_sin_aspect_permille: 0,
        aspect_ddeg: None,
        eco_unit: Known::Is(no_row_sym),
        elev_dm: 100,
    };
    let (sim_key, sim_cls) = match fvs_sn_for_stand(
        &missing_site,
        &xwalk,
        &sim_world,
        Some(&sim_def),
        EvidenceClass::Derived,
    ) {
        Known::Is((k, EvidenceClass::Assumed)) => (k.0, "Assumed"),
        Known::Is((k, _)) => (k.0, "Other"),
        Known::Unknown(_) => ("Unknown".to_owned(), "Unknown"),
    };
    println!(
        "{{\"no_row\":\"{}\",\"largest_subsection\":\"{}\",\"sim_default_key\":\"{}\",\"sim_default_class\":\"{}\",\"exit\":0}}",
        no_row, largest, sim_key, sim_cls
    );
    Ok(())
}

fn main() -> ExitCode {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() {
        return ExitCode::from(3);
    }
    let Some((step_raw, body_raw)) = raw.split_once('\n') else {
        return ExitCode::from(3);
    };
    let step = step_raw.trim();
    let body = body_raw.trim();
    let Ok(val) = canonical::decode(body.as_bytes()) else {
        return ExitCode::from(3);
    };
    let res = match step {
        "stand-site" => run_stand_site(&val),
        "unit-terrain" => run_unit_terrain(&val),
        "eco-unit" => run_eco_unit(&val),
        _ => Err(()),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(()) => ExitCode::from(3),
    }
}
