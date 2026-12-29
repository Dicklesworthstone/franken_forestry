//! Topographic solar geometry, horizon self-shading, soil hydrology parameters, and
//! elevation/aspect microclimate coupling derived from US government surveys (USGS 3DEP DEM,
//! USDA NRCS SSURGO/gNATSGO soils, and USFS ECOMAP07 subsections).
//!
//! Pure K1 kernel: zero filesystem, clock, or network access; 100% `BitwisePortable` arithmetic
//! via [`fforest_core::lift::det`].

use std::f64::consts::PI;

use fforest_core::data_contract::EcoUnitCode;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::units::Known;
use fforest_landbase::StandSite;

use crate::biophysical::quantities::{ElevationM, LatitudeDeg, LongitudeDeg};
use crate::biophysical::species::TimberlandRegion;
use crate::state::SiteDraw;

const DEG_TO_RAD: f64 = PI / 180.0;
const RAD_TO_DEG: f64 = 180.0 / PI;
/// Solar constant (MJ / m² / min -> 0.0820 per FAO-56).
const SOLAR_CONSTANT_MJ_M2_MIN: f64 = 0.0820;

/// Compass sector azimuths (degrees clockwise from true north): N, NE, E, SE, S, SW, W, NW.
pub const SECTOR_AZIMUTH_DEG: [f64; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];

/// Mid-month day-of-year ordinals for the 12 Gregorian months (FAO-56 standard).
pub const MONTH_MID_DOY: [u16; 12] = [15, 46, 74, 105, 135, 166, 196, 227, 258, 288, 319, 349];

/// Days per month in a standard 365-day hydrological year.
pub const DAYS_IN_MONTH: [f64; 12] = [
    31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0,
];

/// USDA NRCS SSURGO / gNATSGO drainage classification (`drclassdcd`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SoilDrainageClass {
    ExcessivelyDrained,
    SomewhatExcessivelyDrained,
    WellDrained,
    ModeratelyWellDrained,
    SomewhatPoorlyDrained,
    PoorlyDrained,
    VeryPoorlyDrained,
}

impl SoilDrainageClass {
    /// Baseline monthly soil drainage fraction (share of excess gravitational water drained quickly).
    pub const fn drainage_rate(self) -> f64 {
        match self {
            Self::ExcessivelyDrained => 0.96,
            Self::SomewhatExcessivelyDrained => 0.88,
            Self::WellDrained => 0.78,
            Self::ModeratelyWellDrained => 0.62,
            Self::SomewhatPoorlyDrained => 0.42,
            Self::PoorlyDrained => 0.24,
            Self::VeryPoorlyDrained => 0.12,
        }
    }

    /// Baseline wet-soil root anchorage penalty floor when saturated (`1.0` = no loss, `< 1.0` = softer soil).
    pub const fn saturated_anchorage_floor(self) -> f64 {
        match self {
            Self::ExcessivelyDrained => 0.84,
            Self::SomewhatExcessivelyDrained => 0.80,
            Self::WellDrained => 0.74,
            Self::ModeratelyWellDrained => 0.66,
            Self::SomewhatPoorlyDrained => 0.56,
            Self::PoorlyDrained => 0.46,
            Self::VeryPoorlyDrained => 0.38,
        }
    }

    /// Official USDA NRCS SSURGO `drclassdcd` canonical display label.
    pub const fn ssurgo_label(self) -> &'static str {
        match self {
            Self::ExcessivelyDrained => "Excessively drained",
            Self::SomewhatExcessivelyDrained => "Somewhat excessively drained",
            Self::WellDrained => "Well drained",
            Self::ModeratelyWellDrained => "Moderately well drained",
            Self::SomewhatPoorlyDrained => "Somewhat poorly drained",
            Self::PoorlyDrained => "Poorly drained",
            Self::VeryPoorlyDrained => "Very poorly drained",
        }
    }

    /// Parse a USDA NRCS SSURGO `drclassdcd` drainage classification label (case-insensitive).
    pub fn from_ssurgo_label(label: &str) -> Result<Self, Refusal> {
        match label.trim().to_ascii_lowercase().as_str() {
            "excessively drained" => Ok(Self::ExcessivelyDrained),
            "somewhat excessively drained" => Ok(Self::SomewhatExcessivelyDrained),
            "well drained" => Ok(Self::WellDrained),
            "moderately well drained" => Ok(Self::ModeratelyWellDrained),
            "somewhat poorly drained" => Ok(Self::SomewhatPoorlyDrained),
            "poorly drained" => Ok(Self::PoorlyDrained),
            "very poorly drained" => Ok(Self::VeryPoorlyDrained),
            _ => Err(Refusal::at(REF_218, "growth.biophysical.soil.unknown_drainage")
                .expect("registered REF_218")),
        }
    }
}

/// Soil hydraulic & fertility properties compiled from USDA NRCS SSURGO / gNATSGO map units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoilProfile {
    /// Plant-available water storage capacity in the root zone (mm; SSURGO `aws0150wta` / layer sum).
    pub awc_mm: f64,
    /// Effective unrestricted rooting depth to bedrock or restrictive pan (m).
    pub depth_m: f64,
    /// Saturated hydraulic conductivity (`mm/hr`; SSURGO `ksat_r`).
    pub ksat_mm_per_hr: f64,
    /// SSURGO natural drainage class.
    pub drainage: SoilDrainageClass,
    /// Hydric / floodplain soil indicator (FEMA NFHL / SSURGO `hydricrating`).
    pub hydric: bool,
    /// Relative soil nutrient fertility rating `[0, 1]` (3-PG `FR`).
    pub fertility_rating: f64,
}

impl SoilProfile {
    /// Representative well-drained upland forest loam prior (`EvidenceClass::Assumed`).
    pub const fn upland_loam() -> Self {
        Self {
            awc_mm: 165.0,
            depth_m: 1.6,
            ksat_mm_per_hr: 28.0,
            drainage: SoilDrainageClass::WellDrained,
            hydric: false,
            fertility_rating: 0.65,
        }
    }

    /// Representative Gulf/Atlantic Coastal Plain sandy flatwoods soil (high water table).
    pub const fn coastal_flatwoods() -> Self {
        Self {
            awc_mm: 130.0,
            depth_m: 1.2,
            ksat_mm_per_hr: 18.0,
            drainage: SoilDrainageClass::SomewhatPoorlyDrained,
            hydric: true,
            fertility_rating: 0.55,
        }
    }

    /// Representative Pacific Northwest deep volcanic/colluvial forest soil.
    pub const fn pnw_deep_loam() -> Self {
        Self {
            awc_mm: 240.0,
            depth_m: 2.2,
            ksat_mm_per_hr: 42.0,
            drainage: SoilDrainageClass::WellDrained,
            hydric: false,
            fertility_rating: 0.80,
        }
    }

    /// Representative shallow rocky Inland West ridge soil.
    pub const fn rocky_ridge() -> Self {
        Self {
            awc_mm: 90.0,
            depth_m: 0.85,
            ksat_mm_per_hr: 35.0,
            drainage: SoilDrainageClass::SomewhatExcessivelyDrained,
            hydric: false,
            fertility_rating: 0.45,
        }
    }

    /// Representative bottomland / alluvial floodplain clay-loam.
    pub const fn alluvial_floodplain() -> Self {
        Self {
            awc_mm: 210.0,
            depth_m: 1.4,
            ksat_mm_per_hr: 6.0,
            drainage: SoilDrainageClass::PoorlyDrained,
            hydric: true,
            fertility_rating: 0.82,
        }
    }

    /// Representative Northern California Coastal Redwood deep alluvial/marine-terrace fog loam.
    pub const fn coastal_redwood_fog_loam() -> Self {
        Self {
            awc_mm: 260.0,
            depth_m: 2.6,
            ksat_mm_per_hr: 38.0,
            drainage: SoilDrainageClass::WellDrained,
            hydric: false,
            fertility_rating: 0.88,
        }
    }

    /// Representative Southern Appalachian rich colluvial cove loam (high fertility, deep roots).
    pub const fn appalachian_cove_loam() -> Self {
        Self {
            awc_mm: 195.0,
            depth_m: 1.9,
            ksat_mm_per_hr: 32.0,
            drainage: SoilDrainageClass::WellDrained,
            hydric: false,
            fertility_rating: 0.84,
        }
    }

    /// Representative Sierra Nevada decomposed granitic montane forest loam.
    pub const fn sierra_granitic_loam() -> Self {
        Self {
            awc_mm: 135.0,
            depth_m: 1.4,
            ksat_mm_per_hr: 48.0,
            drainage: SoilDrainageClass::SomewhatExcessivelyDrained,
            hydric: false,
            fertility_rating: 0.58,
        }
    }

    /// Representative regional soil prior (`EvidenceClass::Assumed`) used ONLY when a caller
    /// explicitly requests fallback for `G-DATA-ABS` `Known::Unknown` SSURGO fields.
    pub const fn for_region_prior(region: TimberlandRegion) -> Self {
        match region {
            TimberlandRegion::UsSouthCoastal => Self::coastal_flatwoods(),
            TimberlandRegion::UsSouthPiedmont => Self::upland_loam(),
            TimberlandRegion::AppalachianCove => Self::appalachian_cove_loam(),
            TimberlandRegion::PacificNorthwest => Self::pnw_deep_loam(),
            TimberlandRegion::CoastalRedwood => Self::coastal_redwood_fog_loam(),
            TimberlandRegion::SierraMixedConifer => Self::sierra_granitic_loam(),
            TimberlandRegion::InlandWest => Self::rocky_ridge(),
            TimberlandRegion::LakeStates | TimberlandRegion::NortheastAcadian => Self::upland_loam(),
        }
    }

    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        if !self.awc_mm.is_finite() || self.awc_mm < 10.0 || self.awc_mm > 600.0 {
            return Err(bad("growth.biophysical.soil.awc_range"));
        }
        if !self.depth_m.is_finite() || self.depth_m < 0.1 || self.depth_m > 10.0 {
            return Err(bad("growth.biophysical.soil.depth_range"));
        }
        if !self.ksat_mm_per_hr.is_finite() || self.ksat_mm_per_hr <= 0.0 {
            return Err(bad("growth.biophysical.soil.ksat_nonpositive"));
        }
        if !self.fertility_rating.is_finite() || !(0.0..=1.0).contains(&self.fertility_rating) {
            return Err(bad("growth.biophysical.soil.fertility_range"));
        }
        Ok(())
    }
}

/// Terrain, geographic, horizon, and soil description of a timberland stand compiled from
/// USGS 3DEP DEM, USDA NRCS SSURGO/gNATSGO, and USFS ECOMAP07 (`StandSite` / `SiteDraw`).
#[derive(Clone, Debug, PartialEq)]
pub struct TopographicSite {
    pub region: TimberlandRegion,
    /// Latitude in decimal degrees north (`18..=72` for US timberlands).
    pub latitude_deg: f64,
    /// Longitude in decimal degrees (`-170..=-65` for US timberlands).
    pub longitude_deg: f64,
    /// Stand mean elevation above NAVD88 datum (m; from USGS 3DEP / `StandSite.elev_dm / 10`).
    pub elevation_m: f64,
    /// Reference climate-grid cell elevation (m) used for adiabatic lapse-rate adjustment.
    pub climate_ref_elevation_m: f64,
    /// Slope rise/run (dimensionless `tan(slope_rad)`; e.g. `0.35` = 35% / 350‰).
    pub slope_ratio: f64,
    /// Aspect azimuth clockwise from true north in degrees `[0, 360)`, or `None` on flat ground.
    pub aspect_deg: Option<f64>,
    /// Topographic horizon obstruction elevation angles (degrees `[0, 85]`) for the 8 compass
    /// sectors `[N, NE, E, SE, S, SW, W, NW]`, ray-marched from USGS 3DEP DEM.
    pub horizon_deg: [f64; 8],
    /// Topographic Wetness Index `ln(a / tan(beta))` (typical range `3.5` dry ridge to `16.0` wet cove).
    pub twi: f64,
    /// Topographic Position Index (m above local neighborhood mean: `> 0` ridge, `< 0` valley/cove).
    pub tpi_m: f64,
    /// Topographic wind-exposure index (sum/mean shelter angle in degrees; `0` exposed ridge, `> 15` sheltered cove).
    pub topex_shelter_deg: f64,
    /// Distance from stand to nearest windward clearcut/opening edge (m; `None` = interior forest).
    pub windward_edge_dist_m: Option<f64>,
    /// Azimuth from stand toward the open edge (degrees clockwise from true north).
    pub windward_edge_azimuth_deg: Option<f64>,
    /// Years since windward edge was created (edges acclimate over ~5–10 yr).
    pub edge_acclimation_years: f64,
    /// FEMA NFHL / USGS floodplain annual inundation probability weight `[0, 1]`.
    pub floodplain_exposure: f64,
    /// Soil profile from SSURGO/gNATSGO.
    pub soil: SoilProfile,
    /// Optional USFS ECOMAP07 subsection code carried from `StandSite` / `SiteDraw`.
    pub eco_unit: Known<EcoUnitCode>,
}

impl TopographicSite {
    /// Construct a [`TopographicSite`] directly from a K0 Landbase [`StandSite`] plus regional
    /// geographic/soil metadata (preserving exact slope, aspect, elevation, and `eco_unit`).
    pub fn from_stand_site(
        site: &StandSite,
        region: TimberlandRegion,
        latitude_deg: LatitudeDeg,
        longitude_deg: LongitudeDeg,
        soil: SoilProfile,
    ) -> Result<Self, Refusal> {
        let latitude_deg = latitude_deg.0;
        let longitude_deg = longitude_deg.0;
        let slope_ratio = f64::from(site.slope_permille) / 1000.0;
        let aspect_deg = site.aspect_ddeg.map(|d| f64::from(d) / 10.0);
        let elevation_m = f64::from(site.elev_dm) / 10.0;
        let out = Self {
            region,
            latitude_deg,
            longitude_deg,
            elevation_m,
            climate_ref_elevation_m: elevation_m,
            slope_ratio,
            aspect_deg,
            horizon_deg: [0.0; 8],
            twi: Self::default_twi_from_slope(slope_ratio),
            tpi_m: 0.0,
            topex_shelter_deg: 4.0,
            windward_edge_dist_m: None,
            windward_edge_azimuth_deg: None,
            edge_acclimation_years: 10.0,
            floodplain_exposure: if soil.hydric { 0.35 } else { 0.02 },
            soil,
            eco_unit: site.eco_unit.clone(),
        };
        out.validate()?;
        Ok(out)
    }

    /// Construct a [`TopographicSite`] from a growth-state [`SiteDraw`] (`slope_permille`,
    /// `slope_cos_aspect_permille`, `slope_sin_aspect_permille`, `eco_unit`).
    pub fn from_site_draw(
        draw: &SiteDraw,
        region: TimberlandRegion,
        latitude_deg: LatitudeDeg,
        longitude_deg: LongitudeDeg,
        elevation_m: ElevationM,
        soil: SoilProfile,
    ) -> Result<Self, Refusal> {
        let latitude_deg = latitude_deg.0;
        let longitude_deg = longitude_deg.0;
        let elevation_m = elevation_m.0;
        let slope_ratio = f64::from(draw.slope_permille) / 1000.0;
        let cx = f64::from(draw.slope_cos_aspect_permille);
        let sy = f64::from(draw.slope_sin_aspect_permille);
        let aspect_deg = if draw.slope_permille == 0 || (cx == 0.0 && sy == 0.0) {
            None
        } else {
            let mut deg = det::atan2(sy, cx) * RAD_TO_DEG;
            if deg < 0.0 {
                deg += 360.0;
            }
            Some(deg % 360.0)
        };
        let out = Self {
            region,
            latitude_deg,
            longitude_deg,
            elevation_m,
            climate_ref_elevation_m: elevation_m,
            slope_ratio,
            aspect_deg,
            horizon_deg: [0.0; 8],
            twi: Self::default_twi_from_slope(slope_ratio),
            tpi_m: 0.0,
            topex_shelter_deg: 4.0,
            windward_edge_dist_m: None,
            windward_edge_azimuth_deg: None,
            edge_acclimation_years: 10.0,
            floodplain_exposure: if soil.hydric { 0.35 } else { 0.02 },
            soil,
            eco_unit: draw.eco_unit.clone(),
        };
        out.validate()?;
        Ok(out)
    }

    fn default_twi_from_slope(slope_ratio: f64) -> f64 {
        // Approximate mid-slope catchment of 1,800 m²/m specific area when DEM flow-accumulation is absent.
        let tan_b = slope_ratio.max(0.01);
        det::ln(1800.0 / tan_b).clamp(4.0, 15.0)
    }

    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        if !self.latitude_deg.is_finite() || !(-89.0..=89.0).contains(&self.latitude_deg) {
            return Err(bad("growth.biophysical.topo.latitude"));
        }
        if !self.longitude_deg.is_finite() || !(-180.0..=180.0).contains(&self.longitude_deg) {
            return Err(bad("growth.biophysical.topo.longitude"));
        }
        if !self.elevation_m.is_finite()
            || !self.climate_ref_elevation_m.is_finite()
            || !(-100.0..=6000.0).contains(&self.elevation_m)
        {
            return Err(bad("growth.biophysical.topo.elevation"));
        }
        if !self.slope_ratio.is_finite() || !(0.0..=4.0).contains(&self.slope_ratio) {
            return Err(bad("growth.biophysical.topo.slope"));
        }
        if let Some(a) = self.aspect_deg
            && (!a.is_finite() || !(0.0..360.0).contains(&a))
        {
            return Err(bad("growth.biophysical.topo.aspect"));
        }
        if self
            .horizon_deg
            .iter()
            .any(|&h| !h.is_finite() || !(0.0..=85.0).contains(&h))
        {
            return Err(bad("growth.biophysical.topo.horizon"));
        }
        if !self.twi.is_finite() || !(1.0..=25.0).contains(&self.twi) {
            return Err(bad("growth.biophysical.topo.twi"));
        }
        if !self.tpi_m.is_finite() || !(-1000.0..=1000.0).contains(&self.tpi_m) {
            return Err(bad("growth.biophysical.topo.tpi"));
        }
        if !self.topex_shelter_deg.is_finite() || !(0.0..=85.0).contains(&self.topex_shelter_deg) {
            return Err(bad("growth.biophysical.topo.topex"));
        }
        if !self.floodplain_exposure.is_finite() || !(0.0..=1.0).contains(&self.floodplain_exposure) {
            return Err(bad("growth.biophysical.topo.floodplain"));
        }
        if let Some(d) = self.windward_edge_dist_m
            && (!d.is_finite() || d < 0.0)
        {
            return Err(bad("growth.biophysical.topo.edge_dist"));
        }
        if let Some(az) = self.windward_edge_azimuth_deg
            && (!az.is_finite() || !(0.0..360.0).contains(&az))
        {
            return Err(bad("growth.biophysical.topo.edge_azimuth"));
        }
        if !self.edge_acclimation_years.is_finite() || self.edge_acclimation_years < 0.0 {
            return Err(bad("growth.biophysical.topo.edge_acclimation"));
        }
        self.soil.validate()
    }

    /// Interpolate terrain horizon elevation angle (degrees) at arbitrary azimuth `az_deg` (`[0, 360)`).
    pub(crate) fn horizon_angle_deg(&self, az_deg: f64) -> f64 {
        let wrapped = ((az_deg % 360.0) + 360.0) % 360.0;
        let scaled = wrapped / 45.0;
        let idx0 = (scaled.floor() as usize) % 8;
        let idx1 = (idx0 + 1) % 8;
        let frac = scaled - scaled.floor();
        self.horizon_deg[idx0] * (1.0 - frac) + self.horizon_deg[idx1] * frac
    }

    /// Sky View Factor (`SVF ∈ (0.2, 1.0]`) integrating cosine-weighted unobstructed hemisphere over
    /// both local slope plane and 8-sector horizon obstructions (Dozier & Frew 1990).
    pub fn sky_view_factor(&self) -> f64 {
        let beta = det::atan(self.slope_ratio);
        let cos_b = det::cos(beta);
        let mut sum = 0.0_f64;
        for &h_deg in &self.horizon_deg {
            let h = h_deg * DEG_TO_RAD;
            let ch = det::cos(h);
            // Unobstructed diffuse fraction for each octant: cos²(h) weighted by slope plane cosine.
            sum += ch * ch;
        }
        let svf_horizon = sum / 8.0;
        // Steep slopes slightly self-occlude half the sky dome: (1 + cos(beta)) / 2.
        let svf_slope = 0.5 * (1.0 + cos_b);
        (svf_horizon * svf_slope).clamp(0.20, 1.0)
    }
}

/// Topographically resolved monthly solar & microclimate fields derived from a [`TopographicSite`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopographicMicroclimate {
    /// Monthly terrain-to-horizontal solar insolation ratio (can exceed 1.0 on steep south slopes,
    /// drop below 0.5 in deep north-facing shaded valleys).
    pub monthly_insolation_ratio: [f64; 12],
    /// Monthly clear-sky direct + diffuse PAR arriving on the sloped terrain surface (MJ/m²/day).
    pub monthly_surface_par_mj_m2_day: [f64; 12],
    /// Growing-season directional sky PAR incoming from each of the 8 compass azimuth sectors
    /// (`[N, NE, E, SE, S, SW, W, NW]`, normalized so mean across sectors = 1.0).
    /// Feeds directly into the phototropism light-gradient solver.
    pub directional_sky_par: [f64; 8],
    /// Sky View Factor in `[0.2, 1.0]`.
    pub sky_view_factor: f64,
    /// Environmental elevation lapse-rate temperature offset (°C; negative when higher than climate cell).
    pub elevation_temp_offset_c: f64,
    /// Nocturnal cold-air drainage offset (°C; negative in concave valleys `TPI < 0`, slightly positive on ridges).
    pub cold_air_drainage_c: f64,
    /// Aspect-and-radiation-driven evaporative demand (VPD/PET) multiplier (`0.72..1.35`).
    pub aspect_vpd_multiplier: f64,
    /// TWI-driven lateral soil moisture subsidy multiplier (`0.72` dry ridge to `1.40` moist cove).
    pub twi_moisture_multiplier: f64,
    /// Topographic wind-speed exposure multiplier (`0.72` deep sheltered cove to `1.32` exposed ridge).
    pub wind_exposure_multiplier: f64,
    /// Rothermel/Byram topographic slope fire-intensity amplification factor (`>= 1.0`).
    pub fire_slope_factor: f64,
    /// Coastal marine-layer summer fog-drip potential `[0, 1]` (highest in Coastal Redwood & PNW coast).
    pub coastal_fog_factor: f64,
}

/// Compute exact `BitwisePortable` terrain solar insolation, 8-sector sky PAR distribution,
/// elevation/cold-air lapse offsets, TWI hydrologic routing, and wind/fire terrain modifiers.
pub fn compute_topographic_microclimate(site: &TopographicSite) -> TopographicMicroclimate {
    let phi = site.latitude_deg * DEG_TO_RAD;
    let (sin_phi, cos_phi) = det::sin_cos(phi);
    let beta = det::atan(site.slope_ratio);
    let (sin_beta, cos_beta) = det::sin_cos(beta);
    let aspect_rad = site.aspect_deg.unwrap_or(180.0) * DEG_TO_RAD;
    let svf = site.sky_view_factor();

    let mut monthly_ratio = [1.0_f64; 12];
    let mut monthly_par = [0.0_f64; 12];
    let mut sector_par_accum = [0.0_f64; 8];

    // Clear-sky atmospheric transmissivity rises slightly with elevation (FAO-56: 0.75 + 2e-5 * z).
    let tau_atm = (0.75 + 2.0e-5 * site.elevation_m.max(0.0)).clamp(0.70, 0.86);
    // Diffuse fraction on typical clear/partly-cloudy days (~0.24) + PAR share of shortwave (~0.47).
    const DIFFUSE_FRAC: f64 = 0.24;
    const PAR_SHARE: f64 = 0.47;

    for m in 0..12 {
        let doy = f64::from(MONTH_MID_DOY[m]);
        let gamma = 2.0 * PI * doy / 365.0;
        let dr = 1.0 + 0.033 * det::cos(gamma);
        let delta = 0.409 * det::sin(gamma - 1.39);
        let (sin_delta, cos_delta) = det::sin_cos(delta);

        let cos_ws = (-det::tan(phi) * det::tan(delta)).clamp(-1.0, 1.0);
        let ws = det::acos(cos_ws);

        // 24-step solar hour-angle integration from -ws to +ws (hourly midpoint quadrature).
        let n_steps = 24usize;
        let d_omega = (2.0 * ws) / (n_steps as f64);
        let mut flat_sum = 0.0_f64;
        let mut slope_sum = 0.0_f64;

        // Weight growing-season months (April..October in Northern Hemisphere) 2x for phototropism sky PAR.
        let growing_weight = if (3..=9).contains(&m) { 2.0 } else { 0.5 };

        if ws > 1e-6 {
            for k in 0..n_steps {
                let omega = -ws + (k as f64 + 0.5) * d_omega;
                let (sin_om, cos_om) = det::sin_cos(omega);
                let sin_alpha = (sin_phi * sin_delta + cos_phi * cos_delta * cos_om).clamp(0.0, 1.0);
                if sin_alpha <= 1e-5 {
                    continue;
                }
                let alpha_rad = det::asin(sin_alpha);
                let alpha_deg = alpha_rad * RAD_TO_DEG;
                let cos_alpha = det::cos(alpha_rad).max(1e-6);

                // Solar azimuth clockwise from true north:
                // East component = -cos(delta) * sin(omega), North component = sin(delta)*cos(phi) - cos(delta)*sin(phi)*cos(omega).
                let east = -cos_delta * sin_om;
                let north = sin_delta * cos_phi - cos_delta * sin_phi * cos_om;
                let mut az_rad = det::atan2(east, north);
                if az_rad < 0.0 {
                    az_rad += 2.0 * PI;
                }
                let az_deg = az_rad * RAD_TO_DEG;

                // Direct beam incidence cosine on sloped terrain:
                // cos(theta_i) = sin(alpha)*cos(beta) + cos(alpha)*sin(beta)*cos(az - aspect).
                let cos_inc = if site.slope_ratio > 0.0 {
                    (sin_alpha * cos_beta + cos_alpha * sin_beta * det::cos(az_rad - aspect_rad))
                        .max(0.0)
                } else {
                    sin_alpha
                };

                // Horizon self-shading check against 3DEP horizon profile.
                let horizon_deg = site.horizon_angle_deg(az_deg);
                let unshaded_beam = if alpha_deg > horizon_deg { 1.0 } else { 0.0 };

                let flat_step = sin_alpha * d_omega;
                let direct_slope = (1.0 - DIFFUSE_FRAC) * unshaded_beam * cos_inc * d_omega;
                let diffuse_slope = DIFFUSE_FRAC * svf * sin_alpha * d_omega;
                let total_slope = direct_slope + diffuse_slope;

                flat_sum += flat_step;
                slope_sum += total_slope;

                // Deposit direct + directional diffuse PAR into the nearest compass octant.
                let oct = (((az_deg + 22.5) / 45.0).floor() as usize) % 8;
                sector_par_accum[oct] += growing_weight * (direct_slope + 0.35 * diffuse_slope);
                // Uniform isotropic diffuse sky fills all 8 sectors proportional to local horizon openness.
                let iso = growing_weight * 0.65 * diffuse_slope / 8.0;
                for s in 0..8 {
                    let h_open = det::cos(site.horizon_deg[s] * DEG_TO_RAD);
                    sector_par_accum[s] += iso * h_open * h_open;
                }
            }
        }

        // Convert integral over hour-angle (rad) to daily MJ/m²/day: factor = (1440 / (2*pi)) * Gsc * dr * tau.
        let mj_scale = (1440.0 / (2.0 * PI)) * SOLAR_CONSTANT_MJ_M2_MIN * dr * tau_atm;
        let flat_mj = flat_sum * mj_scale;
        let slope_mj = slope_sum * mj_scale;
        monthly_ratio[m] = if flat_mj > 1e-4 {
            (slope_mj / flat_mj).clamp(0.25, 1.55)
        } else {
            svf
        };
        monthly_par[m] = (slope_mj * PAR_SHARE).max(0.0);
    }

    // Normalize 8-sector sky PAR to mean = 1.0 (preserving exact N/S/E/W + horizon asymmetry).
    let mean_sector = sector_par_accum.iter().sum::<f64>() / 8.0;
    let directional_sky_par = if mean_sector > 1e-9 {
        std::array::from_fn(|i| sector_par_accum[i] / mean_sector)
    } else {
        [1.0; 8]
    };

    // Environmental lapse rate (-6.5°C / 1000 m elevation above climate station reference).
    let elevation_temp_offset_c = -0.0065 * (site.elevation_m - site.climate_ref_elevation_m);

    // Cold-air drainage pools in concave valleys (TPI < 0) and drains off convex ridges (TPI > 0).
    let cold_air_drainage_c = (0.045 * site.tpi_m).clamp(-3.5, 1.2);

    // Growing-season insolation ratio drives microclimate VPD & evaporative stress.
    let growing_insol = (monthly_ratio[3]
        + monthly_ratio[4]
        + monthly_ratio[5]
        + monthly_ratio[6]
        + monthly_ratio[7]
        + monthly_ratio[8])
        / 6.0;
    // Southwest aspect (225°) gets afternoon heating peak (Beers heat-load effect).
    let sw_heat_bias = if site.slope_ratio > 0.0 {
        let az = site.aspect_deg.unwrap_or(180.0);
        0.10 * site.slope_ratio.min(1.0) * det::cos((az - 225.0) * DEG_TO_RAD)
    } else {
        0.0
    };
    let aspect_vpd_multiplier = (0.65 + 0.35 * growing_insol + sw_heat_bias).clamp(0.72, 1.38);

    // Topographic Wetness Index lateral moisture subsidy (TWI = 8.0 neutral mid-slope).
    let twi_moisture_multiplier = (1.0 + 0.065 * (site.twi - 8.0)).clamp(0.72, 1.42);

    // Wind exposure: ridges (positive TPI, low TOPEX) amplify gust speed; deep valleys shelter it.
    let ridge_boost = (0.004 * site.tpi_m).clamp(-0.18, 0.24);
    let topex_shelter = (1.0 - 0.011 * site.topex_shelter_deg).clamp(0.68, 1.05);
    let wind_exposure_multiplier = (topex_shelter * (1.0 + ridge_boost)).clamp(0.68, 1.35);

    // Rothermel slope factor for upslope fire intensity: phi_s ≈ 1 + 2.6 * slope_ratio^1.6 (capped).
    let fire_slope_factor = (1.0 + 2.6 * det::pow(site.slope_ratio, 1.6)).clamp(1.0, 4.5);

    // Coastal summer marine-layer fog-drip potential (Dawson 1998: peaks below 700 m in coastal redwood & PNW maritime belt).
    let coastal_fog_factor = match site.region {
        TimberlandRegion::CoastalRedwood => {
            let elev_atten = (1.0 - (site.elevation_m - 120.0).max(0.0) / 850.0).clamp(0.15, 1.0);
            (0.92 * elev_atten).clamp(0.15, 1.0)
        }
        TimberlandRegion::PacificNorthwest => {
            let elev_atten = (1.0 - (site.elevation_m - 200.0).max(0.0) / 1100.0).clamp(0.05, 0.70);
            (0.55 * elev_atten).clamp(0.05, 0.70)
        }
        _ => 0.0,
    };

    TopographicMicroclimate {
        monthly_insolation_ratio: monthly_ratio,
        monthly_surface_par_mj_m2_day: monthly_par,
        directional_sky_par,
        sky_view_factor: svf,
        elevation_temp_offset_c,
        cold_air_drainage_c,
        aspect_vpd_multiplier,
        twi_moisture_multiplier,
        wind_exposure_multiplier,
        fire_slope_factor,
        coastal_fog_factor,
    }
}

/// Named US national forest / experimental forest timberland benchmark anchored to public
/// USGS 3DEP, USDA NRCS SSURGO/gNATSGO, USFS ECOMAP07, and USFS FIA survey coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct UsTimberlandBenchmark {
    pub slug: &'static str,
    pub name: &'static str,
    pub state: &'static str,
    pub survey_citations: &'static str,
    pub site: TopographicSite,
    /// Representative FIA `SPCD` species codes native to this benchmark timberland.
    pub characteristic_species: &'static [u16],
}

/// Return the 10-site public-survey US Timberland Benchmark Atlas spanning every major US
/// commercial timberland region (`EvidenceClass::Assumed` survey-anchored reference configurations).
pub fn us_timberland_atlas() -> Vec<UsTimberlandBenchmark> {
    vec![
        UsTimberlandBenchmark {
            slug: "sabine-east-texas",
            name: "Sabine / Angelina National Forest (East Texas Pineywoods)",
            state: "TX",
            survey_citations: "USGS 3DEP 10 m · NRCS SSURGO · USFS ECOMAP07 232Fa · ORNL Daymet · NOAA HURDAT2",
            site: TopographicSite {
                region: TimberlandRegion::UsSouthCoastal,
                latitude_deg: 31.25,
                longitude_deg: -93.85,
                elevation_m: 72.0,
                climate_ref_elevation_m: 72.0,
                slope_ratio: 0.08,
                aspect_deg: Some(175.0),
                horizon_deg: [3.0, 2.0, 2.0, 1.0, 1.0, 2.0, 3.0, 4.0],
                twi: 8.6,
                tpi_m: 4.0,
                topex_shelter_deg: 2.2,
                windward_edge_dist_m: Some(14.0),
                windward_edge_azimuth_deg: Some(160.0),
                edge_acclimation_years: 1.5,
                floodplain_exposure: 0.15,
                soil: SoilProfile::coastal_flatwoods(),
                eco_unit: Known::Is(EcoUnitCode("232Fa".to_owned())),
            },
            characteristic_species: &[131, 121, 110, 802, 611],
        },
        UsTimberlandBenchmark {
            slug: "francis-marion-sc",
            name: "Francis Marion National Forest (Atlantic Coastal Flatwoods)",
            state: "SC",
            survey_citations: "USGS 3DEP LiDAR · NRCS SSURGO · USFS ECOMAP07 232Cb · NOAA OISST Gulf Stream & HURDAT2",
            site: TopographicSite {
                region: TimberlandRegion::UsSouthCoastal,
                latitude_deg: 33.15,
                longitude_deg: -79.75,
                elevation_m: 11.0,
                climate_ref_elevation_m: 11.0,
                slope_ratio: 0.02,
                aspect_deg: Some(135.0),
                horizon_deg: [1.0; 8],
                twi: 11.4,
                tpi_m: -1.0,
                topex_shelter_deg: 1.5,
                windward_edge_dist_m: Some(16.0),
                windward_edge_azimuth_deg: Some(140.0),
                edge_acclimation_years: 2.0,
                floodplain_exposure: 0.32,
                soil: SoilProfile::coastal_flatwoods(),
                eco_unit: Known::Is(EcoUnitCode("232Cb".to_owned())),
            },
            characteristic_species: &[121, 131, 111, 221, 611],
        },
        UsTimberlandBenchmark {
            slug: "atchafalaya-louisiana",
            name: "Atchafalaya / Tensas Alluvial Bottomland",
            state: "LA",
            survey_citations: "USGS 3DEP · FEMA NFHL · USGS NWIS · NRCS SSURGO Hydric · USFS ECOMAP07 234Ae",
            site: TopographicSite {
                region: TimberlandRegion::UsSouthCoastal,
                latitude_deg: 30.85,
                longitude_deg: -91.40,
                elevation_m: 18.0,
                climate_ref_elevation_m: 18.0,
                slope_ratio: 0.04,
                aspect_deg: Some(150.0),
                horizon_deg: [5.0; 8],
                twi: 13.8,
                tpi_m: -14.0,
                topex_shelter_deg: 5.0,
                windward_edge_dist_m: None,
                windward_edge_azimuth_deg: None,
                edge_acclimation_years: 10.0,
                floodplain_exposure: 0.92,
                soil: SoilProfile::alluvial_floodplain(),
                eco_unit: Known::Is(EcoUnitCode("234Ae".to_owned())),
            },
            characteristic_species: &[221, 611, 131, 621],
        },
        UsTimberlandBenchmark {
            slug: "pisgah-appalachian-cove",
            name: "Pisgah / Bent Creek Experimental Forest (Blue Ridge Cove)",
            state: "NC",
            survey_citations: "USGS 3DEP 10 m · NRCS SSURGO · USFS ECOMAP07 M221Dc · USFS IDS HWA · NOAA Gulf Stream/NAO",
            site: TopographicSite {
                region: TimberlandRegion::AppalachianCove,
                latitude_deg: 35.50,
                longitude_deg: -82.63,
                elevation_m: 840.0,
                climate_ref_elevation_m: 680.0,
                slope_ratio: 0.34,
                aspect_deg: Some(40.0),
                horizon_deg: [22.0, 20.0, 14.0, 12.0, 10.0, 16.0, 24.0, 26.0],
                twi: 10.6,
                tpi_m: -26.0,
                topex_shelter_deg: 18.5,
                windward_edge_dist_m: None,
                windward_edge_azimuth_deg: None,
                edge_acclimation_years: 10.0,
                floodplain_exposure: 0.05,
                soil: SoilProfile::appalachian_cove_loam(),
                eco_unit: Known::Is(EcoUnitCode("M221Dc".to_owned())),
            },
            characteristic_species: &[261, 621, 762, 832, 833],
        },
        UsTimberlandBenchmark {
            slug: "tillamook-oregon-coast",
            name: "Tillamook / Siuslaw Coast Range (Pacific Northwest)",
            state: "OR",
            survey_citations: "USGS 3DEP 10 m · NRCS SSURGO Volcanic Loam · USFS ECOMAP07 M242Aa · PRISM · NOAA PDO",
            site: TopographicSite {
                region: TimberlandRegion::PacificNorthwest,
                latitude_deg: 45.40,
                longitude_deg: -123.55,
                elevation_m: 410.0,
                climate_ref_elevation_m: 320.0,
                slope_ratio: 0.38,
                aspect_deg: Some(195.0),
                horizon_deg: [24.0, 18.0, 14.0, 8.0, 4.0, 9.0, 16.0, 22.0],
                twi: 9.2,
                tpi_m: 12.0,
                topex_shelter_deg: 14.0,
                windward_edge_dist_m: Some(12.0),
                windward_edge_azimuth_deg: Some(210.0),
                edge_acclimation_years: 1.0,
                floodplain_exposure: 0.02,
                soil: SoilProfile::pnw_deep_loam(),
                eco_unit: Known::Is(EcoUnitCode("M242Aa".to_owned())),
            },
            characteristic_species: &[202, 98, 263, 242],
        },
        UsTimberlandBenchmark {
            slug: "humboldt-redwood-creek",
            name: "Humboldt / Redwood Creek Coastal Fog Belt",
            state: "CA",
            survey_citations: "USGS 3DEP LiDAR · NRCS SSURGO · USFS ECOMAP07 263Ab · PRISM Fog Belt · NOAA PDO",
            site: TopographicSite {
                region: TimberlandRegion::CoastalRedwood,
                latitude_deg: 41.22,
                longitude_deg: -124.02,
                elevation_m: 190.0,
                climate_ref_elevation_m: 150.0,
                slope_ratio: 0.28,
                aspect_deg: Some(265.0),
                horizon_deg: [18.0, 20.0, 22.0, 14.0, 8.0, 6.0, 5.0, 12.0],
                twi: 10.4,
                tpi_m: -18.0,
                topex_shelter_deg: 13.0,
                windward_edge_dist_m: None,
                windward_edge_azimuth_deg: None,
                edge_acclimation_years: 10.0,
                floodplain_exposure: 0.06,
                soil: SoilProfile::coastal_redwood_fog_loam(),
                eco_unit: Known::Is(EcoUnitCode("263Ab".to_owned())),
            },
            characteristic_species: &[211, 202, 98, 263],
        },
        UsTimberlandBenchmark {
            slug: "tahoe-sierra-mixed-conifer",
            name: "Tahoe / Stanislaus Sierra Nevada Mixed Conifer",
            state: "CA",
            survey_citations: "USGS 3DEP 10 m · NRCS SSURGO Granitic · LANDFIRE FBFM40 · MTBS · USFS ECOMAP07 M261Ef",
            site: TopographicSite {
                region: TimberlandRegion::SierraMixedConifer,
                latitude_deg: 39.05,
                longitude_deg: -120.42,
                elevation_m: 1620.0,
                climate_ref_elevation_m: 1450.0,
                slope_ratio: 0.32,
                aspect_deg: Some(220.0),
                horizon_deg: [16.0, 14.0, 12.0, 6.0, 4.0, 6.0, 10.0, 14.0],
                twi: 6.4,
                tpi_m: 22.0,
                topex_shelter_deg: 8.5,
                windward_edge_dist_m: None,
                windward_edge_azimuth_deg: None,
                edge_acclimation_years: 10.0,
                floodplain_exposure: 0.0,
                soil: SoilProfile::sierra_granitic_loam(),
                eco_unit: Known::Is(EcoUnitCode("M261Ef".to_owned())),
            },
            characteristic_species: &[122, 15, 81, 202],
        },
        UsTimberlandBenchmark {
            slug: "lolo-bitterroot-montana",
            name: "Lolo / Bitterroot National Forest (Northern Rockies)",
            state: "MT",
            survey_citations: "USGS 3DEP 10 m · NRCS SSURGO · LANDFIRE · MTBS · USFS IDS MPB · USFS ECOMAP07 M332Aa",
            site: TopographicSite {
                region: TimberlandRegion::InlandWest,
                latitude_deg: 46.60,
                longitude_deg: -114.15,
                elevation_m: 1480.0,
                climate_ref_elevation_m: 1200.0,
                slope_ratio: 0.42,
                aspect_deg: Some(215.0),
                horizon_deg: [18.0, 12.0, 8.0, 4.0, 2.0, 5.0, 10.0, 16.0],
                twi: 5.4,
                tpi_m: 38.0,
                topex_shelter_deg: 9.0,
                windward_edge_dist_m: None,
                windward_edge_azimuth_deg: None,
                edge_acclimation_years: 10.0,
                floodplain_exposure: 0.0,
                soil: SoilProfile::rocky_ridge(),
                eco_unit: Known::Is(EcoUnitCode("M332Aa".to_owned())),
            },
            characteristic_species: &[122, 108, 73, 93, 746],
        },
        UsTimberlandBenchmark {
            slug: "nicolet-lake-states",
            name: "Chequamegon-Nicolet National Forest (Lake States)",
            state: "WI",
            survey_citations: "USGS 3DEP · NRCS SSURGO Outwash · ORNL Daymet Snowpack · USFS ECOMAP07 212Xc",
            site: TopographicSite {
                region: TimberlandRegion::LakeStates,
                latitude_deg: 45.85,
                longitude_deg: -88.90,
                elevation_m: 485.0,
                climate_ref_elevation_m: 470.0,
                slope_ratio: 0.09,
                aspect_deg: Some(170.0),
                horizon_deg: [5.0; 8],
                twi: 7.8,
                tpi_m: 8.0,
                topex_shelter_deg: 4.5,
                windward_edge_dist_m: None,
                windward_edge_azimuth_deg: None,
                edge_acclimation_years: 10.0,
                floodplain_exposure: 0.02,
                soil: SoilProfile::upland_loam(),
                eco_unit: Known::Is(EcoUnitCode("212Xc".to_owned())),
            },
            characteristic_species: &[125, 105, 129, 318, 746],
        },
        UsTimberlandBenchmark {
            slug: "penobscot-acadian-maine",
            name: "Penobscot Experimental Forest (Northeast Acadian)",
            state: "ME",
            survey_citations: "USGS 3DEP · NRCS SSURGO · USFS FIA & IDS Budworm · NOAA Gulf Stream/NAO · NCEI Ice",
            site: TopographicSite {
                region: TimberlandRegion::NortheastAcadian,
                latitude_deg: 45.20,
                longitude_deg: -69.10,
                elevation_m: 340.0,
                climate_ref_elevation_m: 260.0,
                slope_ratio: 0.18,
                aspect_deg: Some(165.0),
                horizon_deg: [10.0, 8.0, 6.0, 5.0, 4.0, 6.0, 9.0, 11.0],
                twi: 8.8,
                tpi_m: 6.0,
                topex_shelter_deg: 7.4,
                windward_edge_dist_m: None,
                windward_edge_azimuth_deg: None,
                edge_acclimation_years: 10.0,
                floodplain_exposure: 0.04,
                soil: SoilProfile::upland_loam(),
                eco_unit: Known::Is(EcoUnitCode("M211Aa".to_owned())),
            },
            characteristic_species: &[12, 97, 129, 318, 261],
        },
    ]
}
