//! 12-month coupled topographic hydrology, soil water bucket, drought cavitation, flooding /
//! root hypoxia, VPD stomatal closure, heatwaves, phenology, and cold spells.
//!
//! Consumes daily-compiled monthly & extreme climate forcing (from ORNL Daymet V4 R1, NOAA
//! NCEI, PRISM, USGS NWIS / FEMA NFHL), applies topographic lapse/aspect/TWI routing from
//! [`crate::biophysical::topography`] and regional ocean-atmosphere teleconnection shifts from
//! [`crate::biophysical::teleconnections`], and evaluates species-specific physiological stress
//! modifiers and direct stress mortality hazards.
//!
//! Pure K1 kernel: 100% `BitwisePortable` via [`fforest_core::lift::det`].

use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};

use crate::biophysical::species::{LeafHabit, SpeciesBiology, TimberlandRegion};
use crate::biophysical::teleconnections::TeleconnectionModifiers;
use crate::biophysical::topography::{
    DAYS_IN_MONTH, SoilDrainageClass, TopographicMicroclimate, TopographicSite,
};

/// Full annual meteorological & hydrological forcing for one growth year (12 monthly slices +
/// acute extreme indicators compiled from daily US government climate & stream-gauge records).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnualClimateForcing {
    /// Monthly total precipitation (mm/month).
    pub precip_mm: [f64; 12],
    /// Monthly mean daily minimum air temperature (°C).
    pub tmin_c: [f64; 12],
    /// Monthly mean daily maximum air temperature (°C).
    pub tmax_c: [f64; 12],
    /// Monthly mean daytime Vapor Pressure Deficit (kPa, `>= 0`).
    pub vpd_kpa: [f64; 12],
    /// Monthly mean incoming horizontal shortwave solar radiation (MJ/m²/day).
    pub srad_mj_m2_day: [f64; 12],
    /// Monthly riverine / standing-water floodplain inundation days (`0..=31`).
    pub river_flood_days: [f64; 12],
    /// Annual absolute minimum winter air temperature (°C; key trigger for xylem freeze & SPB winter kill!).
    pub annual_abs_tmin_c: f64,
    /// Annual absolute maximum summer air temperature (°C; triggers acute heatwave injury).
    pub annual_abs_tmax_c: f64,
    /// Minimum air temperature during post-budburst late spring (°C; `< -2°C` causes late-frost shoot kill).
    pub late_spring_tmin_c: f64,
    /// Number of winter chilling days (`Tmean < 7°C`).
    pub winter_chill_days: f64,
    /// Annual Growing Degree Days above `5°C` (`GDD_5C`, governs budburst & insect voltinism).
    pub gdd_5c: f64,
    /// Number of acute heatwave days (`Tmax >= 35°C`).
    pub heatwave_days: f64,
}

impl AnnualClimateForcing {
    /// Validate physical finiteness and ordering of all climate fields (no silent clamping!).
    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        for m in 0..12 {
            if !self.precip_mm[m].is_finite() || self.precip_mm[m] < 0.0 {
                return Err(bad("growth.biophysical.climate.precip"));
            }
            if !self.tmin_c[m].is_finite()
                || !self.tmax_c[m].is_finite()
                || self.tmin_c[m] <= -90.0
                || self.tmax_c[m] >= 65.0
                || self.tmin_c[m] > self.tmax_c[m]
            {
                return Err(bad("growth.biophysical.climate.temp"));
            }
            if !self.vpd_kpa[m].is_finite() || !(0.0..=12.0).contains(&self.vpd_kpa[m]) {
                return Err(bad("growth.biophysical.climate.vpd"));
            }
            if !self.srad_mj_m2_day[m].is_finite() || !(0.0..=45.0).contains(&self.srad_mj_m2_day[m]) {
                return Err(bad("growth.biophysical.climate.srad"));
            }
            if !self.river_flood_days[m].is_finite() || !(0.0..=31.0).contains(&self.river_flood_days[m]) {
                return Err(bad("growth.biophysical.climate.flood_days"));
            }
        }
        let scalars = [
            self.annual_abs_tmin_c,
            self.annual_abs_tmax_c,
            self.late_spring_tmin_c,
            self.winter_chill_days,
            self.gdd_5c,
            self.heatwave_days,
        ];
        if scalars.iter().any(|v| !v.is_finite())
            || self.annual_abs_tmin_c <= -90.0
            || self.annual_abs_tmax_c >= 65.0
            || self.annual_abs_tmin_c > self.annual_abs_tmax_c
            || self.winter_chill_days < 0.0
            || self.gdd_5c < 0.0
            || self.heatwave_days < 0.0
        {
            return Err(bad("growth.biophysical.climate.extremes"));
        }
        Ok(())
    }

    /// Reference normal-year climate template (`EvidenceClass::Assumed`) for each US timberland
    /// region, useful for scenario experiments and synthetic verification fixtures.
    pub fn regional_baseline(region: TimberlandRegion) -> Self {
        match region {
            TimberlandRegion::UsSouthCoastal => Self {
                precip_mm: [125.0, 115.0, 130.0, 110.0, 115.0, 135.0, 145.0, 135.0, 115.0, 95.0, 110.0, 125.0],
                tmin_c: [4.5, 6.2, 10.0, 13.8, 18.2, 21.8, 23.0, 22.8, 20.0, 13.8, 8.8, 5.5],
                tmax_c: [16.5, 18.8, 22.8, 26.5, 30.0, 32.8, 34.0, 33.8, 31.2, 26.5, 21.5, 17.5],
                vpd_kpa: [0.55, 0.65, 0.82, 1.02, 1.18, 1.32, 1.38, 1.34, 1.16, 0.96, 0.72, 0.56],
                srad_mj_m2_day: [10.5, 13.2, 16.8, 20.0, 21.8, 22.4, 21.8, 20.2, 17.5, 14.5, 11.4, 9.8],
                river_flood_days: [1.0, 1.0, 1.5, 1.0, 0.5, 0.5, 0.5, 0.5, 1.0, 0.5, 0.5, 1.0],
                annual_abs_tmin_c: -6.5,
                annual_abs_tmax_c: 37.5,
                late_spring_tmin_c: 3.0,
                winter_chill_days: 38.0,
                gdd_5c: 5200.0,
                heatwave_days: 22.0,
            },
            TimberlandRegion::UsSouthPiedmont => Self {
                precip_mm: [110.0, 105.0, 120.0, 100.0, 105.0, 110.0, 115.0, 110.0, 100.0, 88.0, 98.0, 108.0],
                tmin_c: [0.5, 2.2, 6.2, 10.5, 15.2, 19.5, 21.2, 20.8, 17.2, 10.8, 5.2, 1.8],
                tmax_c: [11.5, 14.0, 18.8, 23.5, 27.5, 31.0, 32.5, 31.8, 28.5, 23.0, 17.2, 12.8],
                vpd_kpa: [0.48, 0.58, 0.78, 1.02, 1.15, 1.30, 1.36, 1.28, 1.08, 0.88, 0.65, 0.50],
                srad_mj_m2_day: [9.8, 12.6, 16.4, 19.8, 21.6, 22.5, 21.8, 19.8, 16.8, 13.8, 10.5, 9.0],
                river_flood_days: [0.0; 12],
                annual_abs_tmin_c: -11.0,
                annual_abs_tmax_c: 36.5,
                late_spring_tmin_c: 0.5,
                winter_chill_days: 78.0,
                gdd_5c: 4150.0,
                heatwave_days: 14.0,
            },
            TimberlandRegion::PacificNorthwest => Self {
                precip_mm: [285.0, 225.0, 210.0, 145.0, 95.0, 62.0, 24.0, 32.0, 72.0, 175.0, 290.0, 310.0],
                tmin_c: [1.5, 2.0, 3.2, 4.8, 7.5, 10.2, 12.2, 12.4, 10.0, 6.8, 3.8, 1.8],
                tmax_c: [7.8, 9.5, 11.8, 14.5, 18.2, 21.2, 25.0, 25.2, 22.0, 16.0, 10.2, 7.5],
                vpd_kpa: [0.22, 0.28, 0.38, 0.52, 0.68, 0.84, 1.15, 1.18, 0.90, 0.48, 0.26, 0.20],
                srad_mj_m2_day: [4.2, 6.8, 11.0, 15.2, 19.0, 20.8, 22.8, 19.5, 14.8, 8.8, 4.6, 3.6],
                river_flood_days: [1.0, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.5, 1.5],
                annual_abs_tmin_c: -9.5,
                annual_abs_tmax_c: 33.5,
                late_spring_tmin_c: 0.5,
                winter_chill_days: 115.0,
                gdd_5c: 2150.0,
                heatwave_days: 2.0,
            },
            TimberlandRegion::InlandWest => Self {
                precip_mm: [78.0, 64.0, 62.0, 52.0, 58.0, 48.0, 22.0, 24.0, 34.0, 50.0, 74.0, 82.0],
                tmin_c: [-7.5, -5.8, -2.5, 1.0, 5.2, 9.0, 12.0, 11.4, 7.0, 1.8, -3.2, -7.0],
                tmax_c: [1.0, 4.2, 9.2, 14.5, 19.8, 24.5, 30.0, 29.5, 23.5, 15.5, 6.2, 1.2],
                vpd_kpa: [0.22, 0.30, 0.48, 0.72, 0.98, 1.32, 1.92, 1.88, 1.32, 0.72, 0.32, 0.20],
                srad_mj_m2_day: [5.8, 9.2, 13.8, 18.2, 21.8, 24.2, 25.5, 22.0, 17.2, 11.2, 6.4, 5.0],
                river_flood_days: [0.0; 12],
                annual_abs_tmin_c: -26.0,
                annual_abs_tmax_c: 36.5,
                late_spring_tmin_c: -2.0,
                winter_chill_days: 175.0,
                gdd_5c: 1950.0,
                heatwave_days: 9.0,
            },
            TimberlandRegion::LakeStates => Self {
                precip_mm: [42.0, 36.0, 52.0, 72.0, 88.0, 102.0, 96.0, 92.0, 85.0, 72.0, 58.0, 46.0],
                tmin_c: [-14.5, -12.5, -6.2, 0.5, 6.8, 12.2, 15.0, 14.0, 9.2, 3.2, -3.2, -10.8],
                tmax_c: [-4.5, -1.8, 4.8, 12.5, 19.5, 24.5, 26.8, 25.5, 20.5, 13.2, 4.8, -2.2],
                vpd_kpa: [0.16, 0.22, 0.36, 0.62, 0.88, 1.05, 1.12, 1.02, 0.78, 0.52, 0.28, 0.18],
                srad_mj_m2_day: [5.5, 8.8, 13.2, 17.0, 20.5, 22.2, 21.8, 18.8, 14.2, 9.2, 5.6, 4.5],
                river_flood_days: [0.0; 12],
                annual_abs_tmin_c: -32.0,
                annual_abs_tmax_c: 33.0,
                late_spring_tmin_c: -1.5,
                winter_chill_days: 185.0,
                gdd_5c: 2050.0,
                heatwave_days: 2.0,
            },
            TimberlandRegion::NortheastAcadian => Self {
                precip_mm: [88.0, 76.0, 90.0, 92.0, 96.0, 102.0, 104.0, 98.0, 96.0, 104.0, 102.0, 94.0],
                tmin_c: [-13.0, -11.5, -5.8, 0.4, 6.4, 11.6, 14.5, 13.6, 9.0, 3.4, -2.2, -9.2],
                tmax_c: [-3.2, -1.2, 4.2, 11.2, 18.2, 23.2, 25.8, 24.8, 20.0, 13.0, 5.8, -0.8],
                vpd_kpa: [0.18, 0.22, 0.34, 0.55, 0.78, 0.92, 0.98, 0.90, 0.68, 0.46, 0.28, 0.18],
                srad_mj_m2_day: [5.6, 8.8, 13.0, 16.5, 19.6, 21.0, 20.8, 18.2, 13.8, 9.0, 5.5, 4.5],
                river_flood_days: [0.0, 0.0, 0.5, 1.5, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                annual_abs_tmin_c: -30.0,
                annual_abs_tmax_c: 32.5,
                late_spring_tmin_c: -1.0,
                winter_chill_days: 180.0,
                gdd_5c: 1920.0,
                heatwave_days: 1.5,
            },
        }
    }
}

/// Stand-level coupled monthly hydrological & thermal state output.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandHydrologySummary {
    /// Monthly relative available soil water `r_theta ∈ [0, 1]`.
    pub monthly_rel_soil_water: [f64; 12],
    /// Monthly effective site air temperature (°C, after lapse rate & teleconnection shifts).
    pub monthly_tmean_c: [f64; 12],
    /// Monthly effective site daytime VPD (kPa).
    pub monthly_vpd_kpa: [f64; 12],
    /// Monthly waterlogged / anoxic days (combining soil saturation overflow + river floodplain days).
    pub monthly_waterlogged_days: [f64; 12],
    /// Effective annual absolute minimum temperature at the stand (°C; includes lapse + cold-air drainage + NAO/Gulf Stream shift!).
    pub effective_abs_tmin_c: f64,
    /// Effective annual absolute maximum temperature at the stand (°C).
    pub effective_abs_tmax_c: f64,
    /// Effective late-spring frost minimum temperature (°C).
    pub effective_late_spring_tmin_c: f64,
    /// Effective annual GDD above 5°C at the stand.
    pub effective_gdd_5c: f64,
    /// Annual drought severity index `[0, 1]` (`0` = wet, `1` = extreme multi-month soil water depletion).
    pub drought_severity: f64,
    /// Growing-season total waterlogged / inundated days.
    pub growing_season_flood_days: f64,
    /// Dormant-season total waterlogged / inundated days.
    pub dormant_season_flood_days: f64,
    /// Peak-storm wet-soil root anchorage multiplier in `[0.35, 1.0]` (`1.0` = dry firm soil,
    /// `< 0.6` = saturated soil prone to hurricane/windstorm uprooting!).
    pub wet_root_anchorage: f64,
    /// Fine-fuel dryness index `[0, 1]` driving wildfire ignition intensity & crown scorch.
    pub fuel_dryness_index: f64,
    /// Total annual terrain-adjusted incident PAR (MJ/m²/yr).
    pub annual_incident_par_mj_m2_yr: f64,
    /// Ending root-zone soil water storage (mm) carried to next year.
    pub closing_soil_water_mm: f64,
}

/// Species-specific integrated annual physiological growth modifier & abiotic stress mortality.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeciesPhysiologyResponse {
    /// Integrated annual photosynthetic climate modifier (`f_T * f_VPD * f_theta * f_flood * f_pheno`).
    pub climate_growth_modifier: f64,
    /// Growing-season mean temperature modifier `f_T`.
    pub temp_modifier: f64,
    /// Growing-season mean soil-water drought modifier `f_theta`.
    pub drought_modifier: f64,
    /// Growing-season mean stomatal VPD modifier `f_vpd`.
    pub vpd_modifier: f64,
    /// Flood / root-hypoxia growth penalty factor `(0.15..=1.0)`.
    pub flood_growth_modifier: f64,
    /// Phenology & late-frost modifier (`0.35..=1.0`).
    pub phenology_modifier: f64,
    /// Direct abiotic annual mortality hazard rate (`yr⁻¹`) from severe drought hydraulic failure.
    pub drought_mortality_hazard: f64,
    /// Direct abiotic annual mortality hazard rate (`yr⁻¹`) from prolonged root-zone flooding / anoxia.
    pub flood_mortality_hazard: f64,
    /// Direct abiotic annual mortality hazard rate (`yr⁻¹`) from extreme winter freeze / xylem embolism.
    pub freeze_mortality_hazard: f64,
    /// Direct abiotic annual mortality hazard rate (`yr⁻¹`) from acute summer heatwave thermal injury.
    pub heat_mortality_hazard: f64,
}

/// Solve the 12-month coupled topographic water balance, VPD, drought, flooding, heatwave, and
/// cold-spell state for a stand given its [`TopographicSite`], [`TopographicMicroclimate`],
/// [`AnnualClimateForcing`], [`TeleconnectionModifiers`], stand `LAI`, and opening soil water (mm).
pub fn solve_stand_hydrology(
    site: &TopographicSite,
    topo: &TopographicMicroclimate,
    climate: &AnnualClimateForcing,
    tele: &TeleconnectionModifiers,
    stand_lai: f64,
    opening_soil_water_mm: f64,
) -> Result<StandHydrologySummary, Refusal> {
    site.validate()?;
    climate.validate()?;

    let awc = site.soil.awc_mm;
    let mut storage_mm = opening_soil_water_mm.clamp(0.0, awc);
    let mut monthly_rel_sw = [0.0_f64; 12];
    let mut monthly_tmean = [0.0_f64; 12];
    let mut monthly_vpd = [0.0_f64; 12];
    let mut monthly_waterlogged = [0.0_f64; 12];

    // Canopy interception fraction (up to ~24% of light rains intercepted & evaporated off dense crowns).
    let intercept_frac = (0.24 * (1.0 - det::exp(-0.45 * stand_lai.max(0.0)))).clamp(0.0, 0.24);
    // Low-ksat soils pond longer when rainfall exceeds storage on flat/poorly-drained terrain.
    let ksat_pond = (10.0 / (site.soil.ksat_mm_per_hr + 10.0)).clamp(0.10, 0.95);
    // Gravity drains excess water rapidly off sloped hillsides (Darcy lateral flow ∝ slope).
    let slope_pond = 1.0 / (1.0 + 35.0 * site.slope_ratio);
    let class_pond = match site.soil.drainage {
        SoilDrainageClass::ExcessivelyDrained | SoilDrainageClass::SomewhatExcessivelyDrained => {
            0.0
        }
        SoilDrainageClass::WellDrained => {
            if site.soil.hydric || (site.slope_ratio < 0.025 && site.twi > 11.5) {
                0.08
            } else {
                0.0
            }
        }
        SoilDrainageClass::ModeratelyWellDrained => {
            if site.soil.hydric {
                0.14
            } else {
                0.03
            }
        }
        SoilDrainageClass::SomewhatPoorlyDrained => 0.22,
        SoilDrainageClass::PoorlyDrained => 0.65,
        SoilDrainageClass::VeryPoorlyDrained => 0.90,
    };

    let mut annual_par_mj = 0.0_f64;
    let mut drought_accum = 0.0_f64;
    let mut growing_flood_days = 0.0_f64;
    let mut dormant_flood_days = 0.0_f64;
    let mut max_saturation = 0.0_f64;
    let mut peak_fuel_dryness = 0.0_f64;
    let mut gdd_accum = 0.0_f64;

    for m in 0..12 {
        let days = DAYS_IN_MONTH[m];
        let is_winter = matches!(m, 0..=2 | 10 | 11);
        let is_summer = matches!(m, 4..=8);
        let is_growing = (3..=9).contains(&m);

        // Apply elevation lapse rate + teleconnection seasonal temperature shifts.
        let tmin_shift = topo.elevation_temp_offset_c
            + 0.65 * topo.cold_air_drainage_c
            + if is_winter {
                tele.winter_tmin_shift_c
            } else {
                0.35 * tele.summer_tmax_shift_c
            };
        let tmax_shift = topo.elevation_temp_offset_c
            + if is_summer {
                tele.summer_tmax_shift_c
            } else {
                0.35 * tele.winter_tmin_shift_c
            };
        let tmin = climate.tmin_c[m] + tmin_shift;
        let tmax = (climate.tmax_c[m] + tmax_shift).max(tmin + 0.5);
        let tmean = 0.5 * (tmin + tmax);
        monthly_tmean[m] = tmean;

        if tmean > 5.0 {
            gdd_accum += (tmean - 5.0) * days;
        }

        // Aspect, slope, and teleconnections modulate VPD and potential evapotranspiration.
        let vpd = (climate.vpd_kpa[m] * topo.aspect_vpd_multiplier * tele.vpd_multiplier)
            .clamp(0.02, 8.0);
        monthly_vpd[m] = vpd;

        // Terrain-modulated monthly PAR (combine observed/forcing horizontal shortwave with terrain insolation ratio).
        let par_day = (0.47 * climate.srad_mj_m2_day[m] * topo.monthly_insolation_ratio[m]).max(0.0);
        annual_par_mj += par_day * days;

        // Effective precipitation entering the soil after canopy interception + TWI lateral subsidy/runoff.
        let raw_precip = climate.precip_mm[m] * tele.precip_multiplier;
        let throughfall = raw_precip * (1.0 - intercept_frac);
        let lateral_inflow = throughfall * topo.twi_moisture_multiplier;

        // Priestley–Taylor / Penman–Monteith proxy PET (mm/month) driven by terrain radiation, temp, and VPD.
        let temp_evap = ((tmean + 4.0).max(0.0) / 24.0).clamp(0.05, 1.85);
        let pet_mm = (days * (0.14 * par_day * temp_evap + 2.35 * vpd * temp_evap)).clamp(4.0, 320.0);

        // Actual transpiration scales with canopy LAI and current relative soil moisture.
        let pre_rel = (storage_mm / awc).clamp(0.0, 1.0);
        let canopy_frac = (1.0 - det::exp(-0.55 * stand_lai.max(0.2))).clamp(0.15, 1.0);
        let soil_evap_frac = 0.25 * (1.0 - canopy_frac);
        let aet_mm = pet_mm * (canopy_frac * det::sqrt(pre_rel.max(0.02)) + soil_evap_frac * pre_rel);

        let raw_balance = storage_mm + lateral_inflow - aet_mm;
        let excess_mm = (raw_balance - awc).max(0.0);
        storage_mm = raw_balance.clamp(0.0, awc);

        let rel_sw = (storage_mm / awc).clamp(0.0, 1.0);
        monthly_rel_sw[m] = rel_sw;

        // Waterlogging days = soil-saturation ponding from excess rainfall on flat, slow-draining /
        // hydric soils PLUS teleconnection-scaled riverine floodplain inundation days.
        let ponding_days = if excess_mm > 0.0 && class_pond > 0.0 {
            let hydric_boost = if site.soil.hydric { 1.35 } else { 1.0 };
            let twi_pond = (1.0 + 0.10 * (site.twi - 9.0).max(0.0)).min(1.8);
            ((excess_mm / 36.0) * class_pond * slope_pond * ksat_pond * hydric_boost * twi_pond * 5.0)
                .min(days)
        } else {
            0.0
        };
        let river_days = (climate.river_flood_days[m]
            * tele.flood_multiplier
            * (0.4 + 1.5 * site.floodplain_exposure))
            .min(days);
        let waterlogged = (ponding_days + river_days).min(days);
        monthly_waterlogged[m] = waterlogged;

        if is_growing {
            growing_flood_days += waterlogged;
            drought_accum += (1.0 - rel_sw).max(0.0) * (1.0 - rel_sw).max(0.0);
        } else {
            dormant_flood_days += waterlogged;
        }

        // Track saturation level for wet-soil windthrow anchorage collapse.
        let month_sat = (rel_sw + 0.35 * (waterlogged / days)).clamp(0.0, 1.35);
        if month_sat > max_saturation {
            max_saturation = month_sat;
        }

        // Fuel dryness index peaks during warm, high-VPD, low-soil-water months.
        if tmean > 6.0 {
            let dry_soil = (1.0 - rel_sw).clamp(0.0, 1.0);
            let vpd_dry = (vpd / 2.2).clamp(0.0, 1.2);
            let dryness = (0.55 * dry_soil + 0.45 * vpd_dry) * tele.fire_weather_multiplier;
            if dryness > peak_fuel_dryness {
                peak_fuel_dryness = dryness;
            }
        }
    }

    // Drought severity normalized over the 7 growing-season months.
    let drought_severity = (det::sqrt(drought_accum / 7.0)).clamp(0.0, 1.0);

    // Wet-soil root anchorage factor (1.0 = dry/firm, drops toward soil's saturated floor when wet/flooded).
    let sat_floor = site.soil.drainage.saturated_anchorage_floor();
    let sat_excess = ((max_saturation - 0.72) / 0.63).clamp(0.0, 1.0);
    let wet_root_anchorage = (1.0 - sat_excess * (1.0 - sat_floor)).clamp(0.32, 1.0);

    // Effective site extremes combining station extreme + elevation lapse + cold-air drainage + teleconnections.
    let effective_abs_tmin_c = climate.annual_abs_tmin_c
        + topo.elevation_temp_offset_c
        + topo.cold_air_drainage_c
        + tele.winter_tmin_shift_c;
    let effective_abs_tmax_c = climate.annual_abs_tmax_c
        + topo.elevation_temp_offset_c
        + tele.summer_tmax_shift_c
        + 1.5 * (topo.aspect_vpd_multiplier - 1.0);
    let effective_late_spring_tmin_c = climate.late_spring_tmin_c
        + topo.elevation_temp_offset_c
        + topo.cold_air_drainage_c
        + 0.55 * tele.winter_tmin_shift_c;
    let effective_gdd_5c = if climate.gdd_5c > 0.0 {
        // Blend supplied daily-integrated GDD with the temperature-shifted monthly estimate.
        let base_monthly_gdd: f64 = (0..12)
            .map(|m| {
                let tm = 0.5 * (climate.tmin_c[m] + climate.tmax_c[m]);
                (tm - 5.0).max(0.0) * DAYS_IN_MONTH[m]
            })
            .sum();
        let ratio = if base_monthly_gdd > 50.0 {
            (gdd_accum / base_monthly_gdd).clamp(0.5, 1.8)
        } else {
            1.0
        };
        (climate.gdd_5c * ratio).max(0.0)
    } else {
        gdd_accum
    };

    Ok(StandHydrologySummary {
        monthly_rel_soil_water: monthly_rel_sw,
        monthly_tmean_c: monthly_tmean,
        monthly_vpd_kpa: monthly_vpd,
        monthly_waterlogged_days: monthly_waterlogged,
        effective_abs_tmin_c,
        effective_abs_tmax_c,
        effective_late_spring_tmin_c,
        effective_gdd_5c,
        drought_severity,
        growing_season_flood_days: growing_flood_days,
        dormant_season_flood_days: dormant_flood_days,
        wet_root_anchorage,
        fuel_dryness_index: peak_fuel_dryness.clamp(0.0, 1.0),
        annual_incident_par_mj_m2_yr: annual_par_mj,
        closing_soil_water_mm: storage_mm,
    })
}

/// Evaluate species-specific annual photosynthetic climate growth modifier and acute abiotic
/// stress mortality hazards (drought hydraulic cavitation, flood anoxia, winter freeze embolism,
/// summer heatwaves, and chilling/late-frost phenology).
pub fn evaluate_species_physiology(
    species: &SpeciesBiology,
    hydro: &StandHydrologySummary,
    climate: &AnnualClimateForcing,
    fertility_rating: f64,
) -> SpeciesPhysiologyResponse {
    // Integrate monthly physiological modifier over the active leaf-on / photosynthetically active months.
    let mut weighted_mod = 0.0_f64;
    let mut t_sum = 0.0_f64;
    let mut w_sum = 0.0_f64;
    let mut v_sum = 0.0_f64;
    let mut active_weight = 0.0_f64;

    for m in 0..12 {
        let leaf_on = match species.habit {
            LeafHabit::EvergreenConifer => {
                // Conifers photosynthesize year-round whenever temperature permits (winter-warm south!).
                if (3..=9).contains(&m) { 1.0 } else { 0.45 }
            }
            LeafHabit::DeciduousBroadleaf | LeafHabit::DeciduousConifer => {
                // Deciduous canopy active during warm spring-through-autumn leaf-on months.
                if (3..=9).contains(&m) && hydro.monthly_tmean_c[m] > 4.0 {
                    1.0
                } else {
                    0.0
                }
            }
        };
        if leaf_on <= 0.0 {
            continue;
        }
        let ft = species.temp_modifier(hydro.monthly_tmean_c[m]);
        let fw = species.water_modifier(hydro.monthly_rel_soil_water[m]);
        let fv = species.vpd_modifier(hydro.monthly_vpd_kpa[m]);

        // Monthly soil-anoxia root conductance penalty when waterlogged during active season.
        let flood_frac = (hydro.monthly_waterlogged_days[m] / DAYS_IN_MONTH[m]).clamp(0.0, 1.0);
        let hypoxia_sens = 1.0 - species.flood_tolerance;
        let f_anox = (1.0 - 0.85 * hypoxia_sens * flood_frac).clamp(0.15, 1.0);

        let month_phys = ft * fw * fv * f_anox;
        weighted_mod += leaf_on * month_phys;
        t_sum += leaf_on * ft;
        w_sum += leaf_on * fw;
        v_sum += leaf_on * fv;
        active_weight += leaf_on;
    }

    let (base_phys, temp_modifier, drought_modifier, vpd_modifier) = if active_weight > 0.0 {
        (
            weighted_mod / active_weight,
            t_sum / active_weight,
            w_sum / active_weight,
            v_sum / active_weight,
        )
    } else {
        (0.0, 0.0, 0.0, 0.0)
    };

    // Growing-season flood hypoxia growth modifier.
    let hypoxia_sens = 1.0 - species.flood_tolerance;
    let gs_flood_stress = (hydro.growing_season_flood_days / 45.0).clamp(0.0, 2.5);
    let flood_growth_modifier = det::exp(-0.55 * hypoxia_sens * gs_flood_stress).clamp(0.15, 1.0);

    // Phenology: winter chilling fulfillment + late-spring frost shoot kill after GDD budburst.
    let chill_mod = if species.chill_days_required > 0.0 {
        let ratio = (climate.winter_chill_days / species.chill_days_required).clamp(0.0, 1.0);
        0.72 + 0.28 * ratio
    } else {
        1.0
    };
    let late_frost_penalty = if hydro.effective_late_spring_tmin_c < -1.5
        && hydro.effective_gdd_5c > species.budburst_gdd_5c
    {
        let frost_depth = (-1.5 - hydro.effective_late_spring_tmin_c).min(12.0);
        (1.0 - 0.045 * species.late_frost_sensitivity * frost_depth).clamp(0.45, 1.0)
    } else {
        1.0
    };
    let phenology_modifier = (chill_mod * late_frost_penalty).clamp(0.35, 1.0);

    // 3-PG fertility modifier `f_N = 0.65 + 0.55 * FR` (range 0.65..1.20).
    let fertility_mod = (0.65 + 0.55 * fertility_rating.clamp(0.0, 1.0)).clamp(0.60, 1.25);

    let climate_growth_modifier =
        (base_phys * phenology_modifier * fertility_mod).clamp(0.0, 1.65);

    // --- Direct acute abiotic mortality hazards (annual hazard rate yr⁻¹) ---

    // 1. Drought hydraulic cavitation mortality: kicks in when drought severity + VPD exceed species tolerance.
    let drought_thresh = 0.42 + 0.30 * species.c_theta;
    let drought_excess = (hydro.drought_severity - drought_thresh).max(0.0);
    let heat_vpd_amp = 1.0 + 0.025 * climate.heatwave_days.min(60.0);
    let drought_mortality_hazard = if drought_excess > 0.0 {
        (0.55 * det::pow(drought_excess / (1.0 - drought_thresh).max(0.15), 2.1) * heat_vpd_amp)
            .clamp(0.0, 0.85)
    } else {
        0.0
    };

    // 2. Flood / root-anoxia mortality: growing-season flooding is ~5x more lethal than dormant-season flooding!
    let eff_flood_days = hydro.growing_season_flood_days + 0.20 * hydro.dormant_season_flood_days;
    // Tolerant species (baldcypress: flood_tolerance=0.98) endure 220+ swamp days; intolerant (Douglas-fir/yellow-poplar) die after 15–30 days.
    let safe_flood_days = 10.0 + 225.0 * det::pow(species.flood_tolerance, 2.2);
    let flood_mortality_hazard = if eff_flood_days > safe_flood_days {
        let excess = (eff_flood_days - safe_flood_days) / 45.0;
        (0.45 * hypoxia_sens * det::pow(excess, 1.65)).clamp(0.0, 1.20)
    } else {
        0.0
    };

    // 3. Extreme winter cold-spell freeze / xylem embolism mortality.
    let freeze_mortality_hazard = if hydro.effective_abs_tmin_c < species.winter_freeze_kill_c {
        let cold_excess = species.winter_freeze_kill_c - hydro.effective_abs_tmin_c;
        (0.12 * det::pow(cold_excess, 1.55)).clamp(0.0, 1.50)
    } else {
        0.0
    };

    // 4. Acute summer heatwave thermal / hydraulic failure mortality.
    let heat_mortality_hazard = if hydro.effective_abs_tmax_c > species.heat_stress_damage_c {
        let heat_excess = hydro.effective_abs_tmax_c - species.heat_stress_damage_c;
        let dry_boost = 1.0 + 1.2 * hydro.drought_severity;
        (0.08 * det::pow(heat_excess, 1.5) * dry_boost).clamp(0.0, 0.90)
    } else {
        0.0
    };

    SpeciesPhysiologyResponse {
        climate_growth_modifier,
        temp_modifier,
        drought_modifier,
        vpd_modifier,
        flood_growth_modifier,
        phenology_modifier,
        drought_mortality_hazard,
        flood_mortality_hazard,
        freeze_mortality_hazard,
        heat_mortality_hazard,
    }
}
