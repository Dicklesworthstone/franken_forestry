//! Pure-stdin `INV-CX-1`-clean `BD-132` E2E probe (`view_probe`).
//!
//! Reads one step name line from stdin, runs the check against the deterministic `view_min`
//! artifact via `&dyn LandbaseView`, prints a single compact JSON line, and exits with the plan
//! exit code (`0`, or `3` for `136`/`120`). Zero `std::fs` / `std::env` / `std::net` calls
//! (`xtask check-caps` 516 clean).

#[path = "../tests/common/view_min.rs"]
mod view_min;

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_claim::claim::support::{
    AmendmentProof, CoarseSupport, FuzzedPoint, SpatialSupport, SupportAtoms, TemporalSupport,
};
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, ClassCommitment, Digest32, FamilyDigest, Fips,
    FootprintGranularity, HostId, LandbaseId, MarketNodeId, Principal, TruthCommitment, UnitId,
    WorldId, WorldKind,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{Known, UnknownWhy};
use fforest_landbase::{
    EcoCrosswalk, LandbaseView, RouteGap, RouteGapReason, RouteRead, TerrainClass, TerrainRead,
    UnitRef, UnknownCause, refuse_136,
};
use view_min::{T_2026_US, cell, load_view_min, sid};

const SYN_CROSSWALK: &[u8] = include_bytes!("../tests/fixtures/site/eco_crosswalk_syn.toml");
const LIB_RS: &str = include_str!("../src/lib.rs");

fn sim_world() -> WorldKind {
    let d = Digest32([0x11; 32]);
    WorldKind::Sim {
        world: WorldId(d),
        truth: TruthCommitment::new(
            FamilyDigest(d),
            d,
            vec![ClassCommitment::new("wedge", d)],
            HostId::new("sealer-1").expect("host"),
        )
        .expect("truth"),
    }
}

fn replay_world() -> WorldKind {
    let anchor = Anchor::new(vec![]).expect("anchor");
    let pt = AnchorPoint::new(ForestTime::from_micros(T_2026_US), anchor, None);
    WorldKind::Replay {
        as_of: AnchorRef::new(pt),
    }
}

fn origin() -> Principal {
    Principal::Baseline {
        id: BaselineId::new("base-1").expect("base"),
    }
}

fn has_float(v: &Value) -> bool {
    match v {
        Value::Float(_) => true,
        Value::Array(a) => a.iter().any(has_float),
        Value::Object(m) => m.iter().any(|(_, x)| has_float(x)),
        _ => false,
    }
}

fn main() -> ExitCode {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() {
        return ExitCode::from(8);
    }
    let step = raw.trim();
    let (lb, bytes_before) = load_view_min(false, true);
    let v: &dyn LandbaseView = &lb;
    let sim = sim_world();
    let xwalk = EcoCrosswalk::parse(SYN_CROSSWALK).expect("xwalk");
    let mill1 = MarketNodeId::new("MILL-1").expect("mill1");

    match step {
        "stand_areas" | "treemap_coverage" => {
            let mut ok = true;
            for name in ["S1", "S2", "S_ISO", "S_STEEP", "S_UNK"] {
                let u = UnitRef::Stand(sid(name));
                match (v.area_gis(u.clone()), v.coverage(u)) {
                    (Known::Is(ag), Known::Is(cov)) => {
                        let s: i128 = cov.iter().map(|r| i128::from(r.area_cm2)).sum();
                        if s != ag.area.mantissa {
                            ok = false;
                        }
                    }
                    _ => ok = false,
                }
            }
            println!("{{\"match\":{ok},\"stands\":5,\"exit\":0}}");
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "area_claim_world" => {
            let u = UnitRef::Stand(sid("S1"));
            let Known::Is(cs) = lb.area_gis_claim(u.clone(), sim, origin(), Label::public()) else {
                return ExitCode::from(8);
            };
            let Known::Is(cr) = lb.area_gis_claim(u, replay_world(), origin(), Label::public())
            else {
                return ExitCode::from(8);
            };
            let (_, bytes_after) = load_view_min(false, true);
            let ok = cs.id != cr.id && !cs.enclosure_certified() && bytes_before == bytes_after;
            println!("{{\"distinct_worlds\":{ok},\"stored\":false,\"exit\":0}}");
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "adjacency_known_empty" => {
            let Known::Is(rows) = v.adjacency(UnitRef::Stand(sid("S_ISO"))) else {
                return ExitCode::from(8);
            };
            println!("{{\"rows\":[],\"count\":{},\"exit\":0}}", rows.len());
            if rows.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "adjacency_unknown" => {
            let u = UnitRef::Stand(sid("S_UNK"));
            if !matches!(v.adjacency(u.clone()), Known::Unknown(_)) {
                return ExitCode::from(8);
            }
            let r = refuse_136(&lb, &u, UnknownCause::Topology);
            println!("{{\"code\":{},\"exit\":{}}}", r.code().0, r.exit().0);
            ExitCode::from(r.exit().0)
        }
        "openings_projection" => {
            let Known::Is(ops) = v.openings(UnitRef::Stand(sid("S1"))) else {
                return ExitCode::from(8);
            };
            let exact = ops
                .iter()
                .filter(|r| matches!(r.footprint.granularity, FootprintGranularity::ExactFaces { .. }))
                .count();
            let env = ops
                .iter()
                .filter(|r| {
                    matches!(
                        r.footprint.granularity,
                        FootprintGranularity::ConservativeEnvelope {
                            area_slack_cm2: 50_000,
                            ..
                        }
                    )
                })
                .count();
            let ok = exact == 1 && env == 1 && ops.iter().all(|r| r.footprint.landbase == *lb.id());
            println!("{{\"preserved\":{ok},\"exact\":{exact},\"envelope\":{env},\"exit\":0}}");
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "stand_site" => {
            let Known::Is(st) = v.stand_site(sid("S1")) else {
                return ExitCode::from(8);
            };
            println!(
                "{{\"slope_permille\":{},\"aspect_ddeg\":{},\"exit\":0}}",
                st.slope_permille,
                st.aspect_ddeg.unwrap_or(9999)
            );
            ExitCode::SUCCESS
        }
        "terrain" => {
            let Known::Is(ct) = v.cell_terrain(cell(0)) else {
                return ExitCode::from(8);
            };
            let Known::Is(ut) = v.unit_terrain(UnitRef::Stand(sid("S1"))) else {
                return ExitCode::from(8);
            };
            println!(
                "{{\"cell_slope\":{},\"unit_p90\":{},\"exit\":0}}",
                ct.slope_permille, ut.slope_p90_permille
            );
            ExitCode::SUCCESS
        }
        "terrain_straddle" => {
            let read = v.terrain_class(UnitRef::Stand(sid("S2")), &sim, None);
            let label = match read {
                Known::Is(TerrainRead::Indeterminate) => "Indeterminate",
                Known::Is(TerrainRead::Class(_)) => "Class",
                Known::Unknown(_) => "Unknown",
            };
            println!("{{\"read\":\"{label}\",\"exit\":0}}");
            ExitCode::SUCCESS
        }
        "routes" => {
            let Known::Is(RouteRead::Claim(c)) = v.route(UnitId(0), mill1.clone(), 1) else {
                return ExitCode::from(8);
            };
            let Known::Is(att) = v.market_attach(mill1) else {
                return ExitCode::from(8);
            };
            let prov = lb.route_provenance(c.provenance).expect("prov");
            let e = lb
                .tables()
                .network_edges
                .iter()
                .find(|e| e.id == prov.edges[0])
                .expect("edge");
            let ok = e.to == att.at;
            println!("{{\"terminal_matches\":{ok},\"distance_mm\":{},\"exit\":0}}", c.distance.mantissa);
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "growth_path" => {
            let ok = matches!(v.stand_site(sid("S1")), Known::Is(_))
                && matches!(v.fvs_sn_eco_unit(sid("S1"), &xwalk, &sim), Known::Is(_))
                && matches!(v.coverage(UnitRef::Stand(sid("S1"))), Known::Is(_));
            println!("{{\"status\":\"{}\",\"exit\":0}}", if ok { "pass" } else { "fail" });
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "regime_path" => {
            let ok = match v.openings(UnitRef::Stand(sid("S1"))) {
                Known::Is(ops) => {
                    !ops.is_empty()
                        && ops
                            .iter()
                            .all(|r| matches!(v.footprint_atoms(&r.footprint), Known::Is(_)))
                }
                _ => false,
            };
            println!("{{\"status\":\"{}\",\"exit\":0}}", if ok { "pass" } else { "fail" });
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "scheduler_path" => {
            let ok = matches!(
                v.terrain_class(UnitRef::Stand(sid("S1")), &sim, None),
                Known::Is(TerrainRead::Class(TerrainClass::Ground))
            ) && matches!(v.adjacency(UnitRef::Stand(sid("S_ISO"))), Known::Is(ref r) if r.is_empty());
            println!("{{\"status\":\"{}\",\"exit\":0}}", if ok { "pass" } else { "fail" });
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "woodflow_path" => {
            let ok = matches!(v.route(UnitId(0), mill1.clone(), 1), Known::Is(RouteRead::Claim(_)))
                && matches!(v.market_attach(mill1), Known::Is(_));
            println!("{{\"status\":\"{}\",\"exit\":0}}", if ok { "pass" } else { "fail" });
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "hazard_path" => {
            let ok = matches!(v.cell_terrain(cell(0)), Known::Is(_))
                && matches!(v.adjacency(UnitRef::Stand(sid("S1"))), Known::Is(ref r) if r[0].bearing_ddeg == Some(900));
            println!("{{\"status\":\"{}\",\"exit\":0}}", if ok { "pass" } else { "fail" });
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "no_coordinates" => {
            let start = LIB_RS.find("pub trait LandbaseView").expect("trait");
            let body = &LIB_RS[start..];
            let tokens: Vec<&str> = body
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .collect();
            let clean = ["lat", "lon", "easting", "northing", "f64", "f32"]
                .iter()
                .all(|f| !tokens.contains(f));
            if clean {
                println!(
                    "{{\"lint\":\"0 public coordinate pairs outside LandbaseManifest\",\"exit\":0}}"
                );
                ExitCode::SUCCESS
            } else {
                println!("{{\"lint\":\"coordinate token found\",\"exit\":8}}");
                ExitCode::from(8)
            }
        }
        "support_atoms" => {
            let Known::Is(a) = SupportAtoms::atoms(
                &lb,
                *lb.id(),
                &SpatialSupport::Stand(sid("S1")),
                &TemporalSupport::Atemporal,
            ) else {
                return ExitCode::from(8);
            };
            let sum: u64 = a.iter().map(|&(_, _, x)| u64::from(x)).sum();
            println!("{{\"sum_cm2\":{sum},\"equal\":{},\"exit\":0}}", sum == 9_000_000);
            if sum == 9_000_000 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(8)
            }
        }
        "amendment_proof" => {
            let sup = SpatialSupport::Stand(sid("S1"));
            let same = AmendmentProof::unchanged(&lb, *lb.id(), *lb.id(), &sup) == Known::Is(true);
            let diff = AmendmentProof::unchanged(
                &lb,
                *lb.id(),
                LandbaseId(Digest32([0xDD; 32])),
                &sup,
            ) == Known::Unknown(UnknownWhy::NoEvidence);
            let ok = same && diff;
            println!("{{\"same\":{same},\"diff_unknown\":{diff},\"exit\":0}}");
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "fuzzed_point_120" => {
            let fp = SpatialSupport::FuzzedPoint(
                FuzzedPoint::new(
                    CoarseSupport::County(Fips::new("48403").expect("fips")),
                    None,
                    1609,
                    0,
                )
                .expect("fp"),
            );
            let Err(r) = v.resolve_support(&fp) else {
                return ExitCode::from(8);
            };
            println!("{{\"code\":{},\"exit\":{}}}", r.code().0, r.exit().0);
            ExitCode::from(r.exit().0)
        }
        "route_gap" => {
            let is_gap = matches!(
                v.route(UnitId(0), mill1.clone(), 7),
                Known::Is(RouteRead::Gap(RouteGap {
                    reason: RouteGapReason::Closed,
                    ..
                }))
            );
            let (lb_no, _) = load_view_min(false, false);
            let is_unk = lb_no.route(UnitId(0), mill1, 1) == Known::Unknown(UnknownWhy::NoEvidence);
            let ok = is_gap && is_unk;
            println!("{{\"closed_gap\":{is_gap},\"no_network_unknown\":{is_unk},\"exit\":0}}");
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        "summary_typed" => {
            let (lb_ora, _) = load_view_min(true, true);
            let val = canonical::decode(&lb_ora.summary(None, None).p8_bytes()).expect("p8");
            let ok = !has_float(&val);
            println!("{{\"typed_only\":{ok},\"exit\":0}}");
            if ok { ExitCode::SUCCESS } else { ExitCode::from(8) }
        }
        _ => ExitCode::from(8),
    }
}
