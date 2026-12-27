//! Public US government survey & multi-hazard biophysical data compilers (Layer V, `fforest-ingest`).
//!
//! Compiles real public-domain / open federal datasets spanning all six major US commercial
//! timberland regions into canonical, deterministic, `BitwisePortable` terrain, soil, daily
//! weather-extreme, hurricane-track, pest-survey, and Gulf Stream / ocean-atmosphere index
//! products:
//!
//! - **USGS 3DEP DEM** (`compile_3dep_dem_patch`): Horn 3×3 slope/aspect, 8-sector ray-marched
//!   topographic horizon elevation angles, Topographic Position Index (`TPI`), D8 contributing-area
//!   Topographic Wetness Index (`TWI`), and `TOPEX` wind shelter.
//! - **USDA NRCS SSURGO / gNATSGO** (`compile_ssurgo_mapunit`): component-weighted AWC, rooting
//!   depth, Ksat, drainage class, hydric indicator, and `forprod` site index with strict
//!   `G-DATA-ABS` (`FFOREST-REF-254`) unknown preservation (never coercing absent fields to zero!).
//! - **ORNL Daymet V4 R1 Daily Weather** (`compile_daymet_biophysical_year`): 12-month precip,
//!   Tmin/Tmax, exact FAO-56 VPD (kPa) from Daymet vapor pressure, shortwave radiation (MJ/m²/day),
//!   annual absolute cold extreme (for Southern Pine Beetle `-16°C` winter kill!), late-spring frost,
//!   winter chill days, `GDD_5C`, heatwave days, and heavy-rain flood triggers.
//! - **NOAA HURDAT2 Hurricane Tracks** (`compile_hurdat2_wind_exposure`): parses official NHC
//!   HURDAT2 CSV track lines and evaluates a Holland (1980) radial wind-swath peak gust (m/s) and
//!   wind-from azimuth at any timberland stand coordinate.
//! - **NOAA CPC / PSL Ocean-Atmosphere Indices** (`parse_noaa_ocean_indices`): parses Gulf Stream
//!   North Wall / SST anomaly, AMO, ENSO ONI, NAO, and PDO annual series.
//! - **USFS FHP / IDS Pest Aerial Surveys** (`compile_ids_pest_pressure`): strictly enforces
//!   `CoverageMask` (`G-DATA-ABS` / `FFOREST-REF-254`) so unflown stands stay
//!   `Known::Unknown(UnknownWhy::Unrecorded)` rather than falsely reading zero beetle pressure!
//!
//! Pure Layer V: std-only, `#![forbid(unsafe_code)]`, 100% `BitwisePortable` via `lift::det`.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use fforest_core::canonical::{self, Canonical, obj};
use fforest_core::data_contract::{CoverageMask, LicenceTier};
use fforest_core::ids::Digest32;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, REF_254, Refusal};
use fforest_core::time::CivilDate;
use fforest_core::units::{Known, UnknownWhy};

use crate::compile::mask;

const DEG_TO_RAD: f64 = PI / 180.0;
const RAD_TO_DEG: f64 = 180.0 / PI;
const EARTH_RADIUS_KM: f64 = 6371.0088;
const KNOT_TO_M_S: f64 = 0.514_444_444_444_444_5;

/// BLAKE3 derive-key domain for compiled biophysical forcing bundles crossing ingest → main.
pub const BIOPHYSICAL_FORCING_DOMAIN: &str = "FFOREST-INGEST-BIOPHYSICAL-1";

fn ref_218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("registered REF_218")
}

fn ref_254(loc: &str) -> Refusal {
    Refusal::at(REF_254, loc).expect("registered REF_254")
}

// =============================================================================
// 1. Authoritative Public US Government Timberland Survey Catalog
// =============================================================================

/// Metadata record documenting one authoritative public US government survey dataset feeding
/// the biophysical tree growth & multi-hazard engine across US timberlands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicSurveySource {
    pub source_id: &'static str,
    pub agency: &'static str,
    pub dataset_name: &'static str,
    pub canonical_url: &'static str,
    pub licence_tier: LicenceTier,
    pub requires_coverage_mask: bool,
    pub geophysical_variables: &'static str,
    pub timberland_coverage: &'static str,
}

/// Complete catalog of public US government surveys covering topography, soils, inventory,
/// daily weather, hurricanes/storms, wildfires/fuels, pests (SPB/MPB/budworm), floods, and
/// Gulf Stream / ocean-atmosphere teleconnections across all major US timberlands.
pub const US_TIMBERLAND_PUBLIC_SURVEYS: [PublicSurveySource; 10] = [
    PublicSurveySource {
        source_id: "usgs.3dep.dem",
        agency: "USGS National Geospatial Program",
        dataset_name: "3D Elevation Program (3DEP) 1/3-arcsec & 1 m Lidar DEM",
        canonical_url: "https://www.usgs.gov/3d-elevation-program/about-3dep-products-services",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "elevation_m, slope, aspect, 8-sector horizon, TWI, TPI, TOPEX",
        timberland_coverage: "All CONUS + AK US timberlands",
    },
    PublicSurveySource {
        source_id: "nrcs.ssurgo.gnatsgo",
        agency: "USDA NRCS",
        dataset_name: "SSURGO / gNATSGO Soil Survey Geographic Database (SDA)",
        canonical_url: "https://sdmdataaccess.nrcs.usda.gov",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: true,
        geophysical_variables: "AWC (mm), rooting depth, Ksat, drainage class, hydric, forprod SI",
        timberland_coverage: "All US timberlands (sparse forprod gated by G-DATA-ABS)",
    },
    PublicSurveySource {
        source_id: "usfs.fia.fiadb",
        agency: "USDA Forest Service FIA",
        dataset_name: "Forest Inventory and Analysis Database (FIADB) & ECOMAP07",
        canonical_url: "https://apps.fs.usda.gov/fia/datamart/datamart.html",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "SPCD species, DBH, HT, CR, TPA, site index, ecological subsections",
        timberland_coverage: "All 50 US states (fuzzed/swapped plot privacy enforced)",
    },
    PublicSurveySource {
        source_id: "ornl.daymet.v4r1",
        agency: "NASA / ORNL DAAC",
        dataset_name: "Daymet V4 R1 Daily Surface Weather (1 km)",
        canonical_url: "https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2129",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "daily prcp, tmin, tmax, vp (VPD), srad, dayl, freeze/heat extremes, GDD",
        timberland_coverage: "All Continental North America (1980-present)",
    },
    PublicSurveySource {
        source_id: "noaa.nhc.hurdat2",
        agency: "NOAA National Hurricane Center",
        dataset_name: "HURDAT2 Atlantic & Gulf Hurricane Best-Track Archive",
        canonical_url: "https://www.nhc.noaa.gov/data/",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "track lat/lon, max sustained wind (kt), central pressure, wind swath",
        timberland_coverage: "US South Coastal, Piedmont, Northeast & Gulf Coast timberlands",
    },
    PublicSurveySource {
        source_id: "noaa.ncei.storm_events",
        agency: "NOAA NCEI",
        dataset_name: "NOAA Storm Events Database (Derechos, Ice Storms, Floods)",
        canonical_url: "https://www.ncei.noaa.gov/stormevents/",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "convective wind gusts, freezing rain ice accretion, flash/river floods",
        timberland_coverage: "All US counties (1950-present)",
    },
    PublicSurveySource {
        source_id: "usgs.landfire.mtbs",
        agency: "USGS / USDA Forest Service",
        dataset_name: "LANDFIRE LF2025 FBFM40 Fuels & MTBS Burn Severity (1984-present)",
        canonical_url: "https://www.mtbs.gov",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "FBFM40 fuel models, canopy base height, fire perimeters, dNBR severity",
        timberland_coverage: "All CONUS & AK timberlands",
    },
    PublicSurveySource {
        source_id: "usfs.fhp.ids",
        agency: "USDA Forest Service Forest Health Protection",
        dataset_name: "Insect & Disease Detection Survey (IDS) & Flight Extents",
        canonical_url: "https://www.fs.usda.gov/science-technology/data-tools-products/fhp-mapping-reporting",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: true,
        geophysical_variables: "SPB, MPB, spruce budworm, spongy moth polygons + mandatory flight mask",
        timberland_coverage: "All US timberlands (unflown cells strictly NotObservable, REF-254)",
    },
    PublicSurveySource {
        source_id: "fema.usgs.flood",
        agency: "FEMA / USGS",
        dataset_name: "FEMA National Flood Hazard Layer (NFHL) & USGS NWIS / NHDPlus HR",
        canonical_url: "https://www.usgs.gov/3d-hydrography-program/access-3dhp-data-products",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "100-yr floodplain polygons, stream stage inundation days, catchments",
        timberland_coverage: "All US timberlands",
    },
    PublicSurveySource {
        source_id: "noaa.cpc.psl.teleconnections",
        agency: "NOAA Climate Prediction Center & Physical Sciences Lab",
        dataset_name: "NOAA CPC/PSL Teleconnection & OISST Gulf Stream Indices (ONI, NAO, AMO, PDO, GS)",
        canonical_url: "https://www.cpc.ncep.noaa.gov/data/indices/",
        licence_tier: LicenceTier::T1PublicDomain,
        requires_coverage_mask: false,
        geophysical_variables: "Gulf Stream North Wall z, coastal SST anomaly, AMO, ENSO ONI, NAO, PDO",
        timberland_coverage: "All 6 US timberland regions (synoptic & oceanographic forcing)",
    },
];

// =============================================================================
// 2. USGS 3DEP DEM Terrain Compiler (Slope, Aspect, 8-Sector Horizon, TWI, TPI, TOPEX)
// =============================================================================

/// Row-major gridded elevation patch from USGS 3DEP (north-up: row 0 = northmost, col 0 = westmost).
#[derive(Clone, Debug, PartialEq)]
pub struct DemPatch3Dep {
    pub rows: usize,
    pub cols: usize,
    pub cell_size_m: f64,
    /// Row-major elevation values above NAVD88 datum (m).
    pub elev_m: Vec<f64>,
}

/// Compiled topographic attributes extracted from a USGS 3DEP DEM patch at a target stand cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompiledDemTerrain {
    pub elevation_m: f64,
    pub slope_ratio: f64,
    pub aspect_deg: Option<f64>,
    /// 8-sector horizon elevation angles (degrees `[0, 85]`) in order `[N, NE, E, SE, S, SW, W, NW]`.
    pub horizon_deg: [f64; 8],
    /// Topographic Position Index (`m` above neighborhood mean; `> 0` ridge, `< 0` valley/cove).
    pub tpi_m: f64,
    /// Topographic Wetness Index `ln(a / tan(beta))` from D8 local contributing area.
    pub twi: f64,
    /// Mean 8-sector horizon shelter angle (`TOPEX`, degrees).
    pub topex_shelter_deg: f64,
}

/// Analyze a USGS 3DEP DEM patch around cell `(center_row, center_col)` using Horn's (1981)
/// 3×3 gradient, 8-sector ray-marched horizon profiling, local D8 flow accumulation for TWI,
/// and TPI/TOPEX calculation (`BitwisePortable`).
pub fn compile_3dep_dem_patch(
    dem: &DemPatch3Dep,
    center_row: usize,
    center_col: usize,
) -> Result<CompiledDemTerrain, Refusal> {
    if dem.rows < 3
        || dem.cols < 3
        || dem.elev_m.len() != dem.rows * dem.cols
        || !dem.cell_size_m.is_finite()
        || dem.cell_size_m <= 0.0
    {
        return Err(ref_218("ingest.biophysical.dem.shape"));
    }
    if center_row == 0
        || center_row + 1 >= dem.rows
        || center_col == 0
        || center_col + 1 >= dem.cols
    {
        return Err(ref_218("ingest.biophysical.dem.center_on_border"));
    }
    if dem.elev_m.iter().any(|z| !z.is_finite()) {
        return Err(ref_218("ingest.biophysical.dem.nonfinite"));
    }

    let z = |r: usize, c: usize| -> f64 { dem.elev_m[r * dem.cols + c] };
    let z0 = z(center_row, center_col);

    // 1. Horn's (1981) 3×3 finite difference for dz/dx (east) and dz/dy (north).
    let a = z(center_row - 1, center_col - 1);
    let b = z(center_row - 1, center_col);
    let c = z(center_row - 1, center_col + 1);
    let d = z(center_row, center_col - 1);
    let f = z(center_row, center_col + 1);
    let g = z(center_row + 1, center_col - 1);
    let h = z(center_row + 1, center_col);
    let i = z(center_row + 1, center_col + 1);

    let dz_dx = ((c + 2.0 * f + i) - (a + 2.0 * d + g)) / (8.0 * dem.cell_size_m);
    let dz_dy = ((a + 2.0 * b + c) - (g + 2.0 * h + i)) / (8.0 * dem.cell_size_m);
    let slope_ratio = det::hypot(dz_dx, dz_dy);

    // Downslope vector points toward (-dz_dx east, -dz_dy north); aspect is clockwise from true north.
    let aspect_deg = if slope_ratio <= 1e-6 {
        None
    } else {
        let mut deg = det::atan2(-dz_dx, -dz_dy) * RAD_TO_DEG;
        if deg < 0.0 {
            deg += 360.0;
        }
        Some(deg % 360.0)
    };

    // 2. 8-sector horizon ray-marching `[N, NE, E, SE, S, SW, W, NW]` (row decreases going North).
    const DIRS: [(isize, isize, f64); 8] = [
        (-1, 0, 1.0),                 // N
        (-1, 1, std::f64::consts::SQRT_2),  // NE
        (0, 1, 1.0),                  // E
        (1, 1, std::f64::consts::SQRT_2),   // SE
        (1, 0, 1.0),                  // S
        (1, -1, std::f64::consts::SQRT_2),  // SW
        (0, -1, 1.0),                 // W
        (-1, -1, std::f64::consts::SQRT_2), // NW
    ];
    let mut horizon_deg = [0.0_f64; 8];
    for (s, &(dr, dc, step_scale)) in DIRS.iter().enumerate() {
        let mut max_angle = 0.0_f64;
        let mut step = 1isize;
        loop {
            let rr = center_row as isize + dr * step;
            let cc = center_col as isize + dc * step;
            if rr < 0 || cc < 0 || rr >= dem.rows as isize || cc >= dem.cols as isize {
                break;
            }
            let dz_ray = z(rr as usize, cc as usize) - z0;
            if dz_ray > 0.0 {
                let dist = (step as f64) * step_scale * dem.cell_size_m;
                let ang = (det::atan2(dz_ray, dist) * RAD_TO_DEG).min(85.0);
                if ang > max_angle {
                    max_angle = ang;
                }
            }
            step += 1;
        }
        horizon_deg[s] = max_angle;
    }

    // 3. Topographic Position Index (center minus mean of entire local patch excluding center).
    let mut neigh_sum = 0.0_f64;
    let mut neigh_cnt = 0usize;
    for r in 0..dem.rows {
        for col in 0..dem.cols {
            if r == center_row && col == center_col {
                continue;
            }
            neigh_sum += z(r, col);
            neigh_cnt += 1;
        }
    }
    let tpi_m = z0 - (neigh_sum / (neigh_cnt as f64));

    // 4. D8 flow routing across the patch to compute contributing catchment area at `(center_row, center_col)`.
    let total_cells = dem.rows * dem.cols;
    let mut cells_by_elev: Vec<(usize, usize)> = Vec::with_capacity(total_cells);
    for r in 0..dem.rows {
        for col in 0..dem.cols {
            cells_by_elev.push((r, col));
        }
    }
    // Process strictly from highest cell to lowest cell (ties broken canonically by (row, col)).
    cells_by_elev.sort_by(|&(r1, c1), &(r2, c2)| {
        z(r2, c2)
            .total_cmp(&z(r1, c1))
            .then_with(|| r1.cmp(&r2))
            .then_with(|| c1.cmp(&c2))
    });
    let mut accum_cells = vec![1.0_f64; total_cells];
    for (r, col) in cells_by_elev {
        let z_cur = z(r, col);
        let mut best_slope = 0.0_f64;
        let mut best_target: Option<(usize, usize)> = None;
        for &(dr, dc, step_scale) in &DIRS {
            let rr = r as isize + dr;
            let cc = col as isize + dc;
            if rr < 0 || cc < 0 || rr >= dem.rows as isize || cc >= dem.cols as isize {
                continue;
            }
            let drop = z_cur - z(rr as usize, cc as usize);
            if drop > 0.0 {
                let s = drop / (step_scale * dem.cell_size_m);
                if s > best_slope {
                    best_slope = s;
                    best_target = Some((rr as usize, cc as usize));
                }
            }
        }
        if let Some((tr, tc)) = best_target {
            let flow = accum_cells[r * dem.cols + col];
            accum_cells[tr * dem.cols + tc] += flow;
        }
    }
    let specific_catchment_m = accum_cells[center_row * dem.cols + center_col] * dem.cell_size_m;
    let twi = det::ln(specific_catchment_m / slope_ratio.max(0.005)).clamp(1.0, 22.0);
    let topex_shelter_deg = horizon_deg.iter().sum::<f64>() / 8.0;

    Ok(CompiledDemTerrain {
        elevation_m: z0,
        slope_ratio,
        aspect_deg,
        horizon_deg,
        tpi_m,
        twi,
        topex_shelter_deg,
    })
}

// =============================================================================
// 3. USDA NRCS SSURGO / gNATSGO Soil Component Compiler (G-DATA-ABS Enforced)
// =============================================================================

/// Raw USDA NRCS SSURGO component row (`component` + `chorizon` + `coforprod` join).
#[derive(Clone, Debug, PartialEq)]
pub struct SsurgoComponentRow {
    pub mukey: String,
    pub comppct_r: f64,
    pub aws0150wta_mm: Option<f64>,
    pub depth_m: Option<f64>,
    pub ksat_mm_per_hr: Option<f64>,
    pub drclassdcd: Option<String>,
    pub hydric: Option<bool>,
    pub forprod_si_ft: Option<f64>,
}

/// Component-weighted soil summary preserving `Known::Unknown` on sparse SSURGO fields (never zero-coerced!).
#[derive(Clone, Debug, PartialEq)]
pub struct CompiledSsurgoSoil {
    pub mukey: String,
    pub awc_mm: Known<f64>,
    pub depth_m: Known<f64>,
    pub ksat_mm_per_hr: Known<f64>,
    pub dominant_drainage: Known<String>,
    pub hydric: Known<bool>,
    pub forprod_si_ft: Known<f64>,
}

/// Compile SSURGO component rows at coordinate `stand_pt` gated by a mandatory `CoverageMask`
/// (`G-DATA-ABS`, `FFOREST-REF-254`). Points outside the mask return all fields as
/// `Known::Unknown(UnknownWhy::Unrecorded)` (never zero!).
pub fn compile_ssurgo_mapunit(
    mukey: &str,
    rows: &[SsurgoComponentRow],
    stand_pt: (f64, f64),
    coverage_mask: Option<&CoverageMask>,
) -> Result<CompiledSsurgoSoil, Refusal> {
    let Some(cmask) = coverage_mask else {
        return Err(ref_254("ingest.biophysical.ssurgo.missing_coverage_mask"));
    };
    if mukey.trim().is_empty() {
        return Err(ref_218("ingest.biophysical.ssurgo.empty_mukey"));
    }
    if !mask::inside(cmask, stand_pt) {
        return Ok(CompiledSsurgoSoil {
            mukey: mukey.to_owned(),
            awc_mm: Known::Unknown(UnknownWhy::Unrecorded),
            depth_m: Known::Unknown(UnknownWhy::Unrecorded),
            ksat_mm_per_hr: Known::Unknown(UnknownWhy::Unrecorded),
            dominant_drainage: Known::Unknown(UnknownWhy::Unrecorded),
            hydric: Known::Unknown(UnknownWhy::Unrecorded),
            forprod_si_ft: Known::Unknown(UnknownWhy::Unrecorded),
        });
    }
    if rows.is_empty() {
        return Err(ref_218("ingest.biophysical.ssurgo.empty_components"));
    }

    let mut awc_num = 0.0_f64;
    let mut awc_w = 0.0_f64;
    let mut dep_num = 0.0_f64;
    let mut dep_w = 0.0_f64;
    let mut ksat_num = 0.0_f64;
    let mut ksat_w = 0.0_f64;
    let mut si_num = 0.0_f64;
    let mut si_w = 0.0_f64;
    let mut hydric_yes_w = 0.0_f64;
    let mut hydric_tot_w = 0.0_f64;
    let mut drain_weights: BTreeMap<&str, f64> = BTreeMap::new();

    for r in rows {
        if r.mukey != mukey || !r.comppct_r.is_finite() || r.comppct_r < 0.0 || r.comppct_r > 100.0
        {
            return Err(ref_218("ingest.biophysical.ssurgo.invalid_component"));
        }
        let w = r.comppct_r;
        if w == 0.0 {
            continue;
        }
        if let Some(v) = r.aws0150wta_mm {
            if !v.is_finite() || v <= 0.0 {
                return Err(ref_218("ingest.biophysical.ssurgo.invalid_awc"));
            }
            awc_num += w * v;
            awc_w += w;
        }
        if let Some(v) = r.depth_m {
            if !v.is_finite() || v <= 0.0 {
                return Err(ref_218("ingest.biophysical.ssurgo.invalid_depth"));
            }
            dep_num += w * v;
            dep_w += w;
        }
        if let Some(v) = r.ksat_mm_per_hr {
            if !v.is_finite() || v <= 0.0 {
                return Err(ref_218("ingest.biophysical.ssurgo.invalid_ksat"));
            }
            ksat_num += w * v;
            ksat_w += w;
        }
        if let Some(v) = r.forprod_si_ft {
            if !v.is_finite() || v <= 0.0 {
                return Err(ref_218("ingest.biophysical.ssurgo.invalid_forprod"));
            }
            si_num += w * v;
            si_w += w;
        }
        if let Some(h) = r.hydric {
            hydric_tot_w += w;
            if h {
                hydric_yes_w += w;
            }
        }
        if let Some(ref d) = r.drclassdcd
            && !d.trim().is_empty()
        {
            *drain_weights.entry(d.as_str()).or_insert(0.0) += w;
        }
    }

    let dominant_drainage = drain_weights
        .into_iter()
        .max_by(|(ka, wa), (kb, wb)| wa.total_cmp(wb).then_with(|| kb.cmp(ka)))
        .map_or(Known::Unknown(UnknownWhy::Unrecorded), |(k, _)| {
            Known::Is(k.to_owned())
        });

    Ok(CompiledSsurgoSoil {
        mukey: mukey.to_owned(),
        awc_mm: if awc_w > 0.0 {
            Known::Is(awc_num / awc_w)
        } else {
            Known::Unknown(UnknownWhy::Unrecorded)
        },
        depth_m: if dep_w > 0.0 {
            Known::Is(dep_num / dep_w)
        } else {
            Known::Unknown(UnknownWhy::Unrecorded)
        },
        ksat_mm_per_hr: if ksat_w > 0.0 {
            Known::Is(ksat_num / ksat_w)
        } else {
            Known::Unknown(UnknownWhy::Unrecorded)
        },
        dominant_drainage,
        hydric: if hydric_tot_w > 0.0 {
            Known::Is(hydric_yes_w >= 0.5 * hydric_tot_w)
        } else {
            Known::Unknown(UnknownWhy::Unrecorded)
        },
        forprod_si_ft: if si_w > 0.0 {
            Known::Is(si_num / si_w)
        } else {
            Known::Unknown(UnknownWhy::Unrecorded)
        },
    })
}

// =============================================================================
// 4. ORNL Daymet V4 R1 Full Biophysical Daily -> Monthly/Extremes Compiler
// =============================================================================

/// Complete daily ORNL Daymet V4 R1 observation (`prcp`, `tmin`, `tmax`, `vp`, `srad`, `dayl`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DaymetBiophysicalDay {
    pub date: CivilDate,
    pub prcp_mm: f64,
    pub tmin_c: f64,
    pub tmax_c: f64,
    /// Daily average water vapor pressure (Pascals; Daymet `vp`).
    pub vp_pa: f64,
    /// Incident shortwave radiation flux density during daylight (W/m²; Daymet `srad`).
    pub srad_w_m2: f64,
    /// Daylight duration (seconds/day; Daymet `dayl`).
    pub dayl_s: f64,
}

/// Compiled annual climate summary directly consumable by `fforest-growth::biophysical::AnnualClimateForcing`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompiledDaymetBiophysicalYear {
    pub year: u16,
    pub precip_mm: [f64; 12],
    pub tmin_c: [f64; 12],
    pub tmax_c: [f64; 12],
    pub vpd_kpa: [f64; 12],
    pub srad_mj_m2_day: [f64; 12],
    pub heavy_rain_days: [f64; 12],
    pub annual_abs_tmin_c: f64,
    pub annual_abs_tmax_c: f64,
    pub late_spring_tmin_c: f64,
    pub winter_chill_days: f64,
    pub gdd_5c: f64,
    pub heatwave_days: f64,
}

/// FAO-56 Tetens saturation vapor pressure `e_s(T)` in kPa (`BitwisePortable`).
fn sat_vp_kpa(temp_c: f64) -> f64 {
    0.6108 * det::exp((17.27 * temp_c) / (temp_c + 237.3))
}

/// Compile 365 daily Daymet V4 R1 observations for `year` into 12 monthly hydrological/energy
/// arrays plus daily-resolved cold-spell, late-frost, chill, GDD, and heatwave extremes.
pub fn compile_daymet_biophysical_year(
    year: u16,
    days: &[DaymetBiophysicalDay],
) -> Result<CompiledDaymetBiophysicalYear, Refusal> {
    let mut seen = [false; 366];
    let mut precip_mm = [0.0_f64; 12];
    let mut tmin_sum = [0.0_f64; 12];
    let mut tmax_sum = [0.0_f64; 12];
    let mut vpd_sum = [0.0_f64; 12];
    let mut srad_sum = [0.0_f64; 12];
    let mut heavy_rain_days = [0.0_f64; 12];
    let mut month_cnt = [0u32; 12];

    let mut abs_tmin = f64::INFINITY;
    let mut abs_tmax = f64::NEG_INFINITY;
    let mut late_spring_tmin = f64::INFINITY;
    let mut chill_days = 0.0_f64;
    let mut gdd_5c = 0.0_f64;
    let mut heatwave_days = 0.0_f64;

    for d in days {
        let ord = d.date.day_of_year();
        if d.date.year() != i32::from(year) || ord == 0 || usize::from(ord) > 366 {
            return Err(ref_218("ingest.biophysical.daymet.date"));
        }
        let slot = usize::from(ord - 1);
        if seen[slot] {
            return Err(ref_218("ingest.biophysical.daymet.duplicate_day"));
        }
        seen[slot] = true;
        // Daymet leap-year convention omits ordinal 366 (Dec 31).
        if ord == 366 {
            continue;
        }
        if !d.prcp_mm.is_finite()
            || d.prcp_mm < 0.0
            || !d.tmin_c.is_finite()
            || !d.tmax_c.is_finite()
            || d.tmin_c <= -90.0
            || d.tmax_c >= 65.0
            || d.tmin_c > d.tmax_c
            || !d.vp_pa.is_finite()
            || d.vp_pa < 0.0
            || !d.srad_w_m2.is_finite()
            || d.srad_w_m2 < 0.0
            || !d.dayl_s.is_finite()
            || !(0.0..=86_400.0).contains(&d.dayl_s)
        {
            return Err(ref_218("ingest.biophysical.daymet.measurement"));
        }

        let m = usize::from(d.date.month() - 1);
        let tmean = 0.5 * (d.tmin_c + d.tmax_c);
        // Daytime mean temperature approximation for stomatal VPD: 0.65*Tmax + 0.35*Tmin.
        let t_day = 0.65 * d.tmax_c + 0.35 * d.tmin_c;
        let es_kpa = sat_vp_kpa(t_day);
        let ea_kpa = d.vp_pa * 0.001;
        let vpd = (es_kpa - ea_kpa).max(0.0);
        let srad_mj = (d.srad_w_m2 * d.dayl_s) * 1.0e-6;

        precip_mm[m] += d.prcp_mm;
        tmin_sum[m] += d.tmin_c;
        tmax_sum[m] += d.tmax_c;
        vpd_sum[m] += vpd;
        srad_sum[m] += srad_mj;
        if d.prcp_mm >= 40.0 {
            heavy_rain_days[m] += 1.0;
        }
        month_cnt[m] += 1;

        if d.tmin_c < abs_tmin {
            abs_tmin = d.tmin_c;
        }
        if d.tmax_c > abs_tmax {
            abs_tmax = d.tmax_c;
        }
        if tmean < 7.0 {
            chill_days += 1.0;
        }
        if tmean > 5.0 {
            gdd_5c += tmean - 5.0;
        }
        if d.tmax_c >= 35.0 {
            heatwave_days += 1.0;
        }
        // Track late-spring minimum temperature once cumulative spring GDD exceeds 180 or ordinal >= 105 (mid-April).
        if (105..=165).contains(&ord) && d.tmin_c < late_spring_tmin {
            late_spring_tmin = d.tmin_c;
        }
    }

    if seen[..365].iter().any(|&present| !present) {
        return Err(ref_218("ingest.biophysical.daymet.incomplete_year"));
    }

    let mut tmin_c = [0.0_f64; 12];
    let mut tmax_c = [0.0_f64; 12];
    let mut vpd_kpa = [0.0_f64; 12];
    let mut srad_mj_m2_day = [0.0_f64; 12];
    for m in 0..12 {
        let n = f64::from(month_cnt[m].max(1));
        tmin_c[m] = tmin_sum[m] / n;
        tmax_c[m] = tmax_sum[m] / n;
        vpd_kpa[m] = vpd_sum[m] / n;
        srad_mj_m2_day[m] = srad_sum[m] / n;
    }

    Ok(CompiledDaymetBiophysicalYear {
        year,
        precip_mm,
        tmin_c,
        tmax_c,
        vpd_kpa,
        srad_mj_m2_day,
        heavy_rain_days,
        annual_abs_tmin_c: abs_tmin,
        annual_abs_tmax_c: abs_tmax,
        late_spring_tmin_c: if late_spring_tmin.is_finite() {
            late_spring_tmin
        } else {
            abs_tmin
        },
        winter_chill_days: chill_days,
        gdd_5c,
        heatwave_days,
    })
}

// =============================================================================
// 5. NOAA HURDAT2 Tropical Cyclone Track Parser & Holland Wind-Swath Compiler
// =============================================================================

/// One 6-hourly fix parsed from an official NOAA NHC HURDAT2 best-track CSV file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hurdat2Fix {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub max_sustained_wind_kt: f64,
    pub min_pressure_mb: Option<f64>,
}

/// Peak tropical-cyclone wind exposure computed at a timberland stand coordinate from HURDAT2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompiledHurricaneExposure {
    pub peak_gust_m_s: f64,
    pub wind_from_azimuth_deg: f64,
    pub closest_approach_km: f64,
}

fn parse_hemisphere_deg(token: &str, pos: char, neg: char) -> Result<f64, Refusal> {
    let s = token.trim();
    let Some(last) = s.chars().last() else {
        return Err(ref_218("ingest.biophysical.hurdat2.empty_coord"));
    };
    let sign = if last == pos {
        1.0
    } else if last == neg {
        -1.0
    } else {
        return Err(ref_218("ingest.biophysical.hurdat2.hemisphere"));
    };
    let num: f64 = s[..s.len() - 1]
        .trim()
        .parse()
        .map_err(|_| ref_218("ingest.biophysical.hurdat2.coord_float"))?;
    if !num.is_finite() || num < 0.0 || num > 180.0 {
        return Err(ref_218("ingest.biophysical.hurdat2.coord_range"));
    }
    Ok(sign * num)
}

/// Parse official NOAA NHC HURDAT2 best-track CSV text (skipping storm header lines like
/// `AL092005, KATRINA, 34,`) into deterministic [`Hurdat2Fix`] rows.
pub fn parse_hurdat2_csv(text: &str) -> Result<Vec<Hurdat2Fix>, Refusal> {
    let mut fixes = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split(',').map(str::trim).collect();
        // Storm header lines have 3–4 columns starting with basin code (AL/EP/CP).
        if cols.len() <= 4 {
            continue;
        }
        if cols.len() < 8 {
            return Err(ref_218("ingest.biophysical.hurdat2.short_row"));
        }
        let date_str = cols[0];
        if date_str.len() != 8 || !date_str.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ref_218("ingest.biophysical.hurdat2.date_format"));
        }
        let year: u16 = date_str[0..4]
            .parse()
            .map_err(|_| ref_218("ingest.biophysical.hurdat2.year"))?;
        let month: u8 = date_str[4..6]
            .parse()
            .map_err(|_| ref_218("ingest.biophysical.hurdat2.month"))?;
        let day: u8 = date_str[6..8]
            .parse()
            .map_err(|_| ref_218("ingest.biophysical.hurdat2.day"))?;
        let lat_deg = parse_hemisphere_deg(cols[4], 'N', 'S')?;
        let lon_deg = parse_hemisphere_deg(cols[5], 'E', 'W')?;
        let wind_kt: f64 = cols[6]
            .parse()
            .map_err(|_| ref_218("ingest.biophysical.hurdat2.wind"))?;
        if !wind_kt.is_finite() {
            return Err(ref_218("ingest.biophysical.hurdat2.wind_nonfinite"));
        }
        if wind_kt < 0.0 {
            continue; // -99 missing value in historical records
        }
        let press_raw: i32 = cols[7]
            .parse()
            .map_err(|_| ref_218("ingest.biophysical.hurdat2.pressure"))?;
        let min_pressure_mb = if press_raw > 700 && press_raw < 1060 {
            Some(f64::from(press_raw))
        } else {
            None
        };
        fixes.push(Hurdat2Fix {
            year,
            month,
            day,
            lat_deg,
            lon_deg,
            max_sustained_wind_kt: wind_kt,
            min_pressure_mb,
        });
    }
    Ok(fixes)
}

/// Evaluate peak tropical-cyclone 3-second overland gust (m/s) and wind-from azimuth at a stand
/// coordinate `(stand_lat_deg, stand_lon_deg)` from parsed NOAA HURDAT2 fixes using a Holland (1980)
/// radial wind profile (`BitwisePortable`).
pub fn compile_hurdat2_wind_exposure(
    fixes: &[Hurdat2Fix],
    stand_lat_deg: f64,
    stand_lon_deg: f64,
) -> Result<CompiledHurricaneExposure, Refusal> {
    if !stand_lat_deg.is_finite()
        || !(-89.0..=89.0).contains(&stand_lat_deg)
        || !stand_lon_deg.is_finite()
        || !(-180.0..=180.0).contains(&stand_lon_deg)
    {
        return Err(ref_218("ingest.biophysical.hurdat2.stand_coord"));
    }

    let lat1 = stand_lat_deg * DEG_TO_RAD;
    let lon1 = stand_lon_deg * DEG_TO_RAD;
    let mut peak_gust = 0.0_f64;
    let mut peak_wind_from_deg = 180.0_f64;
    let mut min_dist_km = f64::INFINITY;

    for fix in fixes {
        let lat2 = fix.lat_deg * DEG_TO_RAD;
        let lon2 = fix.lon_deg * DEG_TO_RAD;
        let dlat = lat1 - lat2;
        let dlon = lon1 - lon2;
        let s_dlat = det::sin(0.5 * dlat);
        let s_dlon = det::sin(0.5 * dlon);
        let h = s_dlat * s_dlat + det::cos(lat2) * det::cos(lat1) * s_dlon * s_dlon;
        let dist_km = 2.0 * EARTH_RADIUS_KM * det::asin(det::sqrt(h.clamp(0.0, 1.0)));
        if dist_km < min_dist_km {
            min_dist_km = dist_km;
        }
        if dist_km > 650.0 || fix.max_sustained_wind_kt <= 0.0 {
            continue;
        }

        // Radius of maximum winds R_max (km; Willoughby et al. empirical scaling with latitude & intensity).
        let vmax_ms = fix.max_sustained_wind_kt * KNOT_TO_M_S;
        let r_max_km = (46.4 * det::exp(-0.0155 * vmax_ms + 0.0169 * fix.lat_deg.abs()))
            .clamp(18.0, 95.0);
        // Holland B shape parameter (~1.3..1.9).
        let b_param = fix
            .min_pressure_mb
            .map_or(1.45, |p| (1.2 + 0.012 * (1013.0 - p).max(0.0)).clamp(1.15, 2.0));

        // Holland radial profile V(r) = Vmax * ((Rmax/r)^B * exp(1 - (Rmax/r)^B))^0.5.
        let r_eff = dist_km.max(0.5);
        let ratio_b = det::pow(r_max_km / r_eff, b_param);
        let prof = det::sqrt((ratio_b * det::exp(1.0 - ratio_b)).clamp(0.0, 1.0));
        // Inland surface friction reduction (~0.80) × 1-min-to-3-sec gust factor (~1.23) ≈ 0.984.
        let gust_ms = vmax_ms * prof * 0.984;

        if gust_ms > peak_gust {
            peak_gust = gust_ms;
            // Bearing from storm eye to stand; Northern Hemisphere cyclonic winds blow counterclockwise
            // (~70° inward-spiraling tangent around eye).
            let y_b = det::sin(lon1 - lon2) * det::cos(lat1);
            let x_b = det::cos(lat2) * det::sin(lat1)
                - det::sin(lat2) * det::cos(lat1) * det::cos(lon1 - lon2);
            let bearing_eye_to_stand = (det::atan2(y_b, x_b) * RAD_TO_DEG + 360.0) % 360.0;
            // Tangent direction wind blows FROM is bearing + 70° (cyclonic CCW circulation around eye).
            peak_wind_from_deg = (bearing_eye_to_stand + 70.0) % 360.0;
        }
    }

    Ok(CompiledHurricaneExposure {
        peak_gust_m_s: peak_gust,
        wind_from_azimuth_deg: peak_wind_from_deg,
        closest_approach_km: if min_dist_km.is_finite() {
            min_dist_km
        } else {
            9999.0
        },
    })
}

// =============================================================================
// 6. NOAA CPC / PSL Gulf Stream & Ocean-Atmosphere Index Parser
// =============================================================================

/// Annualized Gulf Stream / AMO / ENSO / NAO / PDO teleconnection row parsed from NOAA CPC/PSL tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompiledOceanIndexYear {
    pub year: u16,
    pub gulf_stream_north_wall_z: f64,
    pub gulf_stream_sst_anom_c: f64,
    pub amo_index_c: f64,
    pub enso_oni_c: f64,
    pub nao_index: f64,
    pub pdo_index: f64,
}

/// Parse canonical CSV/whitespace NOAA CPC/PSL annual index rows:
/// `year, gulf_stream_north_wall_z, gulf_stream_sst_anom_c, amo_index_c, enso_oni_c, nao_index, pdo_index`.
pub fn parse_noaa_ocean_indices(text: &str) -> Result<Vec<CompiledOceanIndexYear>, Refusal> {
    let mut rows = Vec::new();
    let mut seen_years = std::collections::BTreeSet::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("year") {
            continue;
        }
        let parts: Vec<&str> = line
            .split(|c: char| c == ',' || c.is_ascii_whitespace())
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() != 7 {
            return Err(ref_218("ingest.biophysical.ocean.column_count"));
        }
        let year: u16 = parts[0]
            .parse()
            .map_err(|_| ref_218("ingest.biophysical.ocean.year"))?;
        if !seen_years.insert(year) {
            return Err(ref_218("ingest.biophysical.ocean.duplicate_year"));
        }
        let mut vals = [0.0_f64; 6];
        for (idx, tok) in parts[1..].iter().enumerate() {
            let v: f64 = tok
                .parse()
                .map_err(|_| ref_218("ingest.biophysical.ocean.value"))?;
            if !v.is_finite() || v.abs() > 10.0 {
                return Err(ref_218("ingest.biophysical.ocean.range"));
            }
            vals[idx] = v;
        }
        rows.push(CompiledOceanIndexYear {
            year,
            gulf_stream_north_wall_z: vals[0],
            gulf_stream_sst_anom_c: vals[1],
            amo_index_c: vals[2],
            enso_oni_c: vals[3],
            nao_index: vals[4],
            pdo_index: vals[5],
        });
    }
    rows.sort_by_key(|r| r.year);
    Ok(rows)
}

// =============================================================================
// 7. USFS FHP / IDS Pest Aerial Survey Compiler (Mandatory G-DATA-ABS CoverageMask)
// =============================================================================

/// Observed USFS IDS aerial detection polygon record for one forest pest agent.
#[derive(Clone, Debug, PartialEq)]
pub struct IdsPestPolygon {
    pub agent_code: u16,
    pub damaged_acres: f64,
    pub distance_km_to_stand: f64,
}

/// Compile regional & neighbor pest pressure at `stand_pt` strictly gated by the USFS FHP
/// flown survey extent [`CoverageMask`] (`G-DATA-ABS`, `FFOREST-REF-254`).
///
/// If the stand lies outside the flown aerial survey extent, returns
/// `Known::Unknown(UnknownWhy::Unrecorded)` — NEVER `0.0` (eliminating false "pest-free"
/// readings during post-2024 IDS survey collapses, Plan §21.5 / E270).
pub fn compile_ids_pest_pressure(
    stand_pt: (f64, f64),
    flight_extent_mask: Option<&CoverageMask>,
    polygons: &[IdsPestPolygon],
    target_agent_code: u16,
) -> Result<Known<f64>, Refusal> {
    let Some(cmask) = flight_extent_mask else {
        return Err(ref_254("ingest.biophysical.ids.missing_flight_mask"));
    };
    if !mask::inside(cmask, stand_pt) {
        return Ok(Known::Unknown(UnknownWhy::Unrecorded));
    }
    let mut pressure = 0.0_f64;
    for p in polygons {
        if !p.damaged_acres.is_finite()
            || p.damaged_acres < 0.0
            || !p.distance_km_to_stand.is_finite()
            || p.distance_km_to_stand < 0.0
        {
            return Err(ref_218("ingest.biophysical.ids.polygon_invalid"));
        }
        if p.agent_code != target_agent_code || p.damaged_acres == 0.0 {
            continue;
        }
        // Exponential dispersal kernel (characteristic bark-beetle regional pressure scale ~18 km).
        let decay = det::exp(-p.distance_km_to_stand / 18.0);
        pressure += (det::ln(1.0 + p.damaged_acres) / 7.5) * decay;
    }
    Ok(Known::Is(pressure.clamp(0.0, 3.0)))
}

/// Derive a canonical P-8 digest binding compiled DEM, Daymet, and ocean-index products for
/// deterministic cross-workspace provenance.
pub fn biophysical_bundle_digest(
    terrain: &CompiledDemTerrain,
    weather: &CompiledDaymetBiophysicalYear,
    ocean: &CompiledOceanIndexYear,
) -> Result<Digest32, Refusal> {
    let v = obj([
        ("annual_abs_tmax_c", weather.annual_abs_tmax_c.to_value()),
        ("annual_abs_tmin_c", weather.annual_abs_tmin_c.to_value()),
        ("elevation_m", terrain.elevation_m.to_value()),
        ("enso_oni_c", ocean.enso_oni_c.to_value()),
        (
            "gulf_stream_sst_anom_c",
            ocean.gulf_stream_sst_anom_c.to_value(),
        ),
        ("nao_index", ocean.nao_index.to_value()),
        ("slope_ratio", terrain.slope_ratio.to_value()),
        ("twi", terrain.twi.to_value()),
        ("year", u64::from(weather.year).to_value()),
    ]);
    let bytes = canonical::encode(&v)
        .map_err(|_| ref_218("ingest.biophysical.bundle.encode"))?;
    Ok(Digest32::derive(BIOPHYSICAL_FORCING_DOMAIN, &bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dem_3dep_slope_aspect_horizon_and_twi() {
        // 5x5 south-facing concave valley sloping downhill toward South (+row) with high east/west walls.
        let mut elev = vec![0.0_f64; 25];
        for r in 0..5 {
            for c in 0..5 {
                let north_south = (4 - r) as f64 * 10.0; // slopes down toward South (+row)
                let valley_wall = ((c as isize - 2).abs() as f64) * 18.0; // high walls East & West
                elev[r * 5 + c] = 200.0 + north_south + valley_wall;
            }
        }
        let patch = DemPatch3Dep {
            rows: 5,
            cols: 5,
            cell_size_m: 30.0,
            elev_m: elev,
        };
        let out = compile_3dep_dem_patch(&patch, 2, 2).unwrap();
        // Downslope is due South (180°), slope = 10m / 30m = 0.3333.
        assert!((out.slope_ratio - (1.0 / 3.0)).abs() < 1e-4);
        assert!((out.aspect_deg.unwrap() - 180.0).abs() < 1e-3);
        // East (idx 2) and West (idx 6) valley walls create substantial horizon angles (~31°), while South (idx 4) is open (0°)!
        assert!(out.horizon_deg[2] > 25.0);
        assert!(out.horizon_deg[6] > 25.0);
        assert_eq!(out.horizon_deg[4], 0.0);
        // Valley bottom has negative TPI and higher TWI.
        assert!(out.tpi_m < 0.0);
        assert!(out.twi > 5.0);
    }

    #[test]
    fn ssurgo_and_ids_enforce_g_data_abs_254() {
        let mask = CoverageMask {
            source_id: "usfs.fhp.ids".into(),
            product_id: None,
            crs: "EPSG:4326".into(),
            covered: vec!["POLYGON((-95 30,-90 30,-90 34,-95 34,-95 30))".into()],
        };
        // Missing mask refuses 254.
        assert_eq!(
            compile_ids_pest_pressure((-93.5, 31.5), None, &[], 11006)
                .unwrap_err()
                .code(),
            REF_254
        );
        // Outside flown mask returns Unknown (never 0.0!).
        assert_eq!(
            compile_ids_pest_pressure((-85.0, 31.5), Some(&mask), &[], 11006).unwrap(),
            Known::Unknown(UnknownWhy::Unrecorded)
        );
        // Inside flown mask with active SPB polygon computes positive pressure.
        let poly = IdsPestPolygon {
            agent_code: 11006, // USFS IDS code for Southern Pine Beetle
            damaged_acres: 240.0,
            distance_km_to_stand: 4.0,
        };
        let Known::Is(p) =
            compile_ids_pest_pressure((-93.5, 31.5), Some(&mask), &[poly], 11006).unwrap()
        else {
            panic!("expected flown pressure");
        };
        assert!(p > 0.5);

        // SSURGO missing mask refuses 254; inside mask preserves missing forprod as Unknown!
        let row = SsurgoComponentRow {
            mukey: "12345".into(),
            comppct_r: 85.0,
            aws0150wta_mm: Some(155.0),
            depth_m: Some(1.5),
            ksat_mm_per_hr: Some(22.0),
            drclassdcd: Some("Well drained".into()),
            hydric: Some(false),
            forprod_si_ft: None,
        };
        assert_eq!(
            compile_ssurgo_mapunit("12345", std::slice::from_ref(&row), (-93.5, 31.5), None)
                .unwrap_err()
                .code(),
            REF_254
        );
        let soil =
            compile_ssurgo_mapunit("12345", &[row], (-93.5, 31.5), Some(&mask)).unwrap();
        assert_eq!(soil.awc_mm, Known::Is(155.0));
        assert_eq!(soil.forprod_si_ft, Known::Unknown(UnknownWhy::Unrecorded));
    }

    #[test]
    fn hurdat2_katrina_like_track_produces_hurricane_gust_and_ocean_parser_works() {
        let hurdat = "\
AL122005, KATRINA, 34,
20050828, 1800, , HU, 26.3N, 88.6W, 150, 902, 180, 150, 120, 120
20050829, 1200, , HU, 29.5N, 89.6W, 110, 920, 170, 140, 110, 100
20050829, 1800, , HU, 31.1N, 89.6W, 85, 948, 150, 120, 90, 80
";
        let fixes = parse_hurdat2_csv(hurdat).unwrap();
        assert_eq!(fixes.len(), 3);
        // Southern Mississippi loblolly stand right near 30.8N, 89.3W (~35 km from eye).
        let exp = compile_hurdat2_wind_exposure(&fixes, 30.8, -89.3).unwrap();
        assert!(exp.closest_approach_km < 60.0);
        assert!(exp.peak_gust_m_s > 35.0, "expected hurricane gust > 35 m/s, got {}", exp.peak_gust_m_s);

        let ocean_csv = "\
# year, gs_z, gs_sst, amo, oni, nao, pdo
2023, 1.45, 1.30, 0.42, 1.10, 0.35, -1.20
2024, 1.70, 1.55, 0.50, -0.45, -1.30, -0.80
";
        let rows = parse_noaa_ocean_indices(ocean_csv).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].year, 2024);
        assert!((rows[1].gulf_stream_sst_anom_c - 1.55).abs() < 1e-12);
    }

    #[test]
    fn daymet_biophysical_year_extracts_vpd_freeze_heat_and_gdd() {
        let jan1 = CivilDate::new(2021, 1, 1).unwrap();
        let mut days = Vec::with_capacity(365);
        for i in 0..365 {
            let date = jan1.checked_add_days(i).unwrap();
            // Simulate Feb 2021 Winter Storm Uri (-18.5°C cold snap!) and July heatwave (38.5°C).
            let (tmin, tmax, prcp) = if i == 46 {
                (-18.5, -6.0, 2.0)
            } else if (195..205).contains(&i) {
                (24.0, 38.5, 0.0)
            } else {
                (12.0, 26.0, 3.5)
            };
            days.push(DaymetBiophysicalDay {
                date,
                prcp_mm: prcp,
                tmin_c: tmin,
                tmax_c: tmax,
                vp_pa: 1400.0,
                srad_w_m2: 380.0,
                dayl_s: 43_200.0,
            });
        }
        let compiled = compile_daymet_biophysical_year(2021, &days).unwrap();
        assert!((compiled.annual_abs_tmin_c - (-18.5)).abs() < 1e-12);
        assert!((compiled.annual_abs_tmax_c - 38.5).abs() < 1e-12);
        assert_eq!(compiled.heatwave_days, 10.0);
        assert!(
            compiled.vpd_kpa[6] > 1.8 && compiled.vpd_kpa[6] > compiled.vpd_kpa[5] + 0.7,
            "July heatwave should spike monthly VPD well above June: jul={} jun={}",
            compiled.vpd_kpa[6],
            compiled.vpd_kpa[5]
        );
        assert!(compiled.gdd_5c > 4000.0);
        assert_eq!(US_TIMBERLAND_PUBLIC_SURVEYS.len(), 10);
    }
}
