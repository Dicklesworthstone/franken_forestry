//! Pure stdin/stdout probe for `BD-124` (`e2e/landbase_fuzz_boundary.sh`).
//! Zero filesystem or environment access (`INV-CX-1` K0 capability cleanliness).
//!
//! Input on stdin: first line is step (`fuzz-floor` | `plot-recovery` | `vintage` | `binding`);
//! remaining bytes (for the first three steps) are compact canonical JSON fixture bytes.
//! Output on stdout: one compact JSON line `{"code":"...","exit":<u8>,"detail":"..."}`.

use std::io::{self, Read};
use std::process::ExitCode;

use fforest_claim::claim::support::{CoarseSupport, GridSpec, SpatialSupport};
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    CellId, Digest32, Fips, GridId, LandbaseId, ParcelId, RegionId, Sha256, SmzId, SourceRef,
    StandId, TileId, UnitId,
};
use fforest_core::time::ForestTime;
use fforest_landbase::{
    BindsLandbase, CrsCode, LandbaseArtifact, LandbaseManifest, LocalMetricSpec, PlotJoinTarget,
    Producer, SourceInput, Tables, VerticalRef, Vintage, check_support_resolution, encode,
    refuse_plot_recovery,
};

fn str_of<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    match v.get(key)? {
        Value::Str(s) => Some(s.as_str()),
        _ => None,
    }
}

fn u32_of(v: &Value, key: &str) -> Option<u32> {
    match v.get(key)? {
        Value::Int(n) => u32::try_from(*n).ok(),
        _ => None,
    }
}

fn i32_of(v: &Value, key: &str) -> Option<i32> {
    match v.get(key)? {
        Value::Int(n) => i32::try_from(*n).ok(),
        _ => None,
    }
}

fn parse_support(v: &Value) -> Option<SpatialSupport> {
    match str_of(v, "kind")? {
        "FuzzedPoint" => {
            let c = v.get("coarse")?;
            let radius = u32_of(v, "radius_m")?;
            let swap = u32_of(v, "swap_probability_ppm")?;
            match str_of(c, "kind")? {
                "County" => {
                    let fips = Fips::new(str_of(c, "fips")?).ok()?;
                    SpatialSupport::fuzzed_point(CoarseSupport::County(fips), None, radius, swap)
                        .ok()
                }
                "Grid" => {
                    let gid = GridId::new(str_of(c, "grid")?).ok()?;
                    let side_m = u32_of(c, "side_m")?;
                    let cell = u32_of(c, "cell")?;
                    let spec = GridSpec {
                        id: gid.clone(),
                        side_m,
                    };
                    SpatialSupport::fuzzed_point(
                        CoarseSupport::grid(&spec, cell),
                        Some(&spec),
                        radius,
                        swap,
                    )
                    .ok()
                }
                _ => None,
            }
        }
        "County" => Some(SpatialSupport::County(
            Fips::new(str_of(v, "fips")?).ok()?,
        )),
        "Stand" => Some(SpatialSupport::Stand(
            StandId::new(str_of(v, "id")?).ok()?,
        )),
        "Parcel" => Some(SpatialSupport::Parcel(
            ParcelId::new(str_of(v, "id")?).ok()?,
        )),
        "Smz" => Some(SpatialSupport::Smz(SmzId::new(str_of(v, "id")?).ok()?)),
        "Unit" => Some(SpatialSupport::Unit(UnitId(u32_of(v, "id")?))),
        "Region" => Some(SpatialSupport::Region(
            RegionId::new(str_of(v, "id")?).ok()?,
        )),
        "NonSpatial" => Some(SpatialSupport::NonSpatial),
        "Cell" => Some(SpatialSupport::Cell(CellId {
            tile: TileId {
                y: i32_of(v, "ty")?,
                x: i32_of(v, "tx")?,
            },
            row: u16::try_from(u32_of(v, "row")?).ok()?,
            col: u16::try_from(u32_of(v, "col")?).ok()?,
        })),
        _ => None,
    }
}

fn parse_target(v: &Value) -> Option<PlotJoinTarget> {
    match str_of(v, "kind")? {
        "Imagery" => Some(PlotJoinTarget::Imagery),
        "Lidar" => Some(PlotJoinTarget::Lidar),
        "Pixel" => Some(PlotJoinTarget::Pixel(CellId {
            tile: TileId {
                y: i32_of(v, "ty")?,
                x: i32_of(v, "tx")?,
            },
            row: u16::try_from(u32_of(v, "row")?).ok()?,
            col: u16::try_from(u32_of(v, "col")?).ok()?,
        })),
        "Parcel" => Some(PlotJoinTarget::Parcel(
            ParcelId::new(str_of(v, "id")?).ok()?,
        )),
        "Stand" => Some(PlotJoinTarget::Stand(
            StandId::new(str_of(v, "id")?).ok()?,
        )),
        _ => None,
    }
}

fn parse_manifest(v: &Value) -> Option<LandbaseManifest> {
    let source = SourceRef(Digest32::from_hex_full(str_of(v, "source_hex")?).ok()?);
    let sha256 = Sha256(Digest32::from_hex_full(str_of(v, "sha256_hex")?).ok()?.0);
    Some(LandbaseManifest {
        crs: CrsCode(str_of(v, "crs")?.to_owned()),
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
        cell_m: u16::try_from(u32_of(v, "cell_m")?).ok()?,
        tile_cells: u32_of(v, "tile_cells")?,
        terrain_subgrid_m: None,
        convergence: vec![(TileId { y: 0, x: 0 }, 0)],
        inputs: vec![SourceInput {
            source,
            sha256,
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: u16::try_from(u32_of(v, "year")?).ok()?,
                edition: str_of(v, "edition")?.to_owned(),
            },
        }],
        producer: Producer::FforestGeo {
            version: "0.1.0".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: vec![Digest32([0x44; 32])],
        tolerances: [10, 5, 100, 250],
        horizon_start: ForestTime::from_micros(1_767_225_600_000_000),
    })
}

struct StubCarrier(LandbaseId);
impl BindsLandbase for StubCarrier {
    fn landbase(&self) -> &LandbaseId {
        &self.0
    }
}

fn main() -> ExitCode {
    let mut raw = String::new();
    if io::stdin().read_to_string(&mut raw).is_err() {
        println!("{{\"code\":\"error\",\"exit\":2,\"detail\":\"stdin_read_failed\"}}");
        return ExitCode::from(2);
    }
    let (step_raw, payload_raw) = match raw.split_once('\n') {
        Some((s, p)) => (s.trim(), p.trim()),
        None => (raw.trim(), ""),
    };
    match step_raw {
        "fuzz-floor" => {
            let Ok(v) = canonical::decode(payload_raw.as_bytes()) else {
                println!("{{\"code\":\"error\",\"exit\":3,\"detail\":\"invalid_json\"}}");
                return ExitCode::from(3);
            };
            let (Some(from), Some(to)) = (
                v.get("from").and_then(parse_support),
                v.get("to").and_then(parse_support),
            ) else {
                println!("{{\"code\":\"error\",\"exit\":3,\"detail\":\"invalid_support\"}}");
                return ExitCode::from(3);
            };
            match check_support_resolution(&from, &to) {
                Ok(()) => {
                    println!("{{\"code\":\"ok\",\"exit\":0,\"detail\":\"lawful_target\"}}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    println!(
                        "{{\"code\":\"FFOREST-REF-{}\",\"exit\":{},\"detail\":\"{}\"}}",
                        err.code().0,
                        err.exit().0,
                        err.where_().as_str()
                    );
                    ExitCode::from(err.exit().0)
                }
            }
        }
        "plot-recovery" => {
            let Ok(v) = canonical::decode(payload_raw.as_bytes()) else {
                println!("{{\"code\":\"error\",\"exit\":3,\"detail\":\"invalid_json\"}}");
                return ExitCode::from(3);
            };
            let Some(target) = v.get("target").and_then(parse_target) else {
                println!("{{\"code\":\"error\",\"exit\":3,\"detail\":\"invalid_target\"}}");
                return ExitCode::from(3);
            };
            let err = refuse_plot_recovery(target);
            println!(
                "{{\"code\":\"FFOREST-REF-{}\",\"exit\":{},\"detail\":\"{}\"}}",
                err.code().0,
                err.exit().0,
                err.where_().as_str()
            );
            ExitCode::from(err.exit().0)
        }
        "vintage" => {
            let Ok(Value::Array(items)) = canonical::decode(payload_raw.as_bytes()) else {
                println!("{{\"code\":\"error\",\"exit\":3,\"detail\":\"invalid_vintage_pair\"}}");
                return ExitCode::from(3);
            };
            if items.len() != 2 {
                println!("{{\"code\":\"error\",\"exit\":3,\"detail\":\"expected_two_manifests\"}}");
                return ExitCode::from(3);
            }
            let (Some(m1), Some(m2)) = (parse_manifest(&items[0]), parse_manifest(&items[1])) else {
                println!("{{\"code\":\"error\",\"exit\":3,\"detail\":\"invalid_manifest\"}}");
                return ExitCode::from(3);
            };
            let id1 = encode(&LandbaseArtifact {
                manifest: m1,
                tables: Tables::empty(),
                amendment: None,
            })
            .expect("encode m1")
            .id;
            let id2 = encode(&LandbaseArtifact {
                manifest: m2,
                tables: Tables::empty(),
                amendment: None,
            })
            .expect("encode m2")
            .id;
            let rel = if id1 != id2 { "distinct" } else { "equal" };
            println!(
                "{{\"code\":\"ok\",\"exit\":0,\"detail\":\"{rel} {} {}\"}}",
                id1.0.to_hex(),
                id2.0.to_hex()
            );
            ExitCode::SUCCESS
        }
        "binding" => {
            let a = StubCarrier(LandbaseId(Digest32([0x24; 32])));
            let b = StubCarrier(LandbaseId(Digest32([0x25; 32])));
            let da = Digest32::derive("fforest-test/bd124/probe", &a.landbase().0.0);
            let db = Digest32::derive("fforest-test/bd124/probe", &b.landbase().0.0);
            let rel = if da != db { "distinct" } else { "equal" };
            println!(
                "{{\"code\":\"ok\",\"exit\":0,\"detail\":\"{rel} {} {}\"}}",
                da.to_hex(),
                db.to_hex()
            );
            ExitCode::SUCCESS
        }
        _ => {
            println!("{{\"code\":\"error\",\"exit\":2,\"detail\":\"unknown_step\"}}");
            ExitCode::from(2)
        }
    }
}
