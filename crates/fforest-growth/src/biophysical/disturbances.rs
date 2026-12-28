//! Mechanistic coupled multi-hazard disturbance engine: storms (windthrow, hurricanes, derechos,
//! ice glazing), forest fires (topographic slope intensity, Van Wagner crown scorch, Ryan–Reinhardt
//! bark survival), and forest pests (Southern Pine Beetle, Mountain Pine Beetle, Eastern Spruce
//! Budworm, Spongy Moth).
//!
//! Directly couples with:
//! - [`crate::biophysical::topography`] (slope fire amplification, topographic wind exposure,
//!   windward harvest edge `f_edge`, SSURGO soil drainage anchorage),
//! - [`crate::biophysical::weather_hydrology`] (wet-soil root anchorage collapse, drought-impaired
//!   oleoresin defense, winter extreme-cold SPB/MPB lethal freeze gate, GDD voltinism, fuel dryness),
//! - [`crate::biophysical::phototropism`] (eccentric stem-lean overturning moment leverage),
//! - [`crate::biophysical::teleconnections`] (Gulf Stream / AMO / ENSO / NAO / PDO hazard shifts).
//!
//! All rates and vulnerability curves are explicitly `EvidenceClass::Assumed` / `ModelledUncalibrated`
//! process-model priors (plan §21.3 ADR-RISK-04 / §21.5). Pure K1, 100% `BitwisePortable` via
//! [`fforest_core::lift::det`].

use std::f64::consts::PI;

use fforest_core::data_contract::PackedDamage;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};

use crate::biophysical::phototropism::TreePhototropism;
use crate::biophysical::quantities::TempC;
use crate::biophysical::species::{FireRegenStrategy, PestGuild, SpeciesBiology};
use crate::biophysical::teleconnections::TeleconnectionModifiers;
use crate::biophysical::topography::{TopographicMicroclimate, TopographicSite};
use crate::biophysical::weather_hydrology::StandHydrologySummary;

const DEG_TO_RAD: f64 = PI / 180.0;
const FT_TO_M: f64 = 0.3048;
const IN_TO_CM: f64 = 2.54;
const SQ_M_PER_ACRE: f64 = 4_046.856_422_4;
const K_BA: f64 = PI / 576.0;
/// Air density at standard sea-level atmosphere (kg / m³; plan §21.5).
const AIR_DENSITY_KG_M3: f64 = 1.226;

/// Standardized `PackedDamage` hazard agent codes emitted by the biophysical disturbance engine.
pub const HAZARD_NONE: u8 = 0;
pub const HAZARD_WIND_UPROOT: u8 = 10;
pub const HAZARD_WIND_SNAP: u8 = 11;
pub const HAZARD_ICE_STORM: u8 = 12;
pub const HAZARD_WILDFIRE: u8 = 20;
pub const HAZARD_DROUGHT: u8 = 40;
pub const HAZARD_FLOOD_ANOXIA: u8 = 41;
pub const HAZARD_FREEZE_EMBOLISM: u8 = 42;
pub const HAZARD_HEATWAVE: u8 = 43;

/// Windstorm / hurricane / derecho / ice-storm forcing for one annual step (compiled from
/// NOAA HURDAT2/IBTrACS wind swaths and NOAA NCEI Storm Events).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StormForcing {
    /// Annual peak 3-second gust speed at 10 m above canopy displacement height `d` (m/s;
    /// e.g. `18` breeze, `32` severe gale/derecho, `48` Cat-2 hurricane, `62` Cat-4 hurricane).
    pub peak_gust_m_s: f64,
    /// Compass azimuth FROM which the peak storm wind blows (degrees clockwise from true north).
    pub wind_from_azimuth_deg: f64,
    /// Freezing-rain radial ice accretion thickness on branches (mm; `0` = none, `12..30` = severe ice storm).
    pub ice_radial_mm: f64,
}

impl StormForcing {
    pub const CALM: Self = Self {
        peak_gust_m_s: 12.0,
        wind_from_azimuth_deg: 225.0,
        ice_radial_mm: 0.0,
    };

    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        if !self.peak_gust_m_s.is_finite() || !(0.0..=120.0).contains(&self.peak_gust_m_s) {
            return Err(bad("growth.biophysical.disturbance.storm_gust"));
        }
        if !self.wind_from_azimuth_deg.is_finite()
            || !(0.0..360.0).contains(&self.wind_from_azimuth_deg)
        {
            return Err(bad("growth.biophysical.disturbance.storm_azimuth"));
        }
        if !self.ice_radial_mm.is_finite() || !(0.0..=100.0).contains(&self.ice_radial_mm) {
            return Err(bad("growth.biophysical.disturbance.ice_mm"));
        }
        Ok(())
    }
}

/// Fire event forcing for one annual step (compiled from LANDFIRE FBFM40 fuels, MTBS/NIFC
/// ignitions, and fire weather).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireForcing {
    /// Whether a surface/wildfire ignition reached this stand during the year.
    pub burned: bool,
    /// Baseline flat-ground head-fire Byram fireline intensity (kW/m) BEFORE topographic slope
    /// and fuel-dryness scaling (e.g., `150` prescribed burn, `800` moderate surface wildfire,
    /// `3500+` extreme crown-threatening wildfire).
    pub base_fireline_intensity_kw_m: f64,
    /// Surface fuel load multiplier from LANDFIRE FBFM40 / slash accumulation (`0.2` fuel-treated
    /// to `2.5` heavy slash/unburned understory).
    pub fuel_load_multiplier: f64,
    /// Ambient air temperature during the burn (°C; used in Van Wagner scorch height).
    pub burn_ambient_temp_c: f64,
}

impl FireForcing {
    pub const NONE: Self = Self {
        burned: false,
        base_fireline_intensity_kw_m: 0.0,
        fuel_load_multiplier: 1.0,
        burn_ambient_temp_c: 25.0,
    };

    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        if !self.base_fireline_intensity_kw_m.is_finite()
            || !(0.0..=100_000.0).contains(&self.base_fireline_intensity_kw_m)
        {
            return Err(bad("growth.biophysical.disturbance.fire_intensity"));
        }
        if !self.fuel_load_multiplier.is_finite()
            || !(0.05..=5.0).contains(&self.fuel_load_multiplier)
        {
            return Err(bad("growth.biophysical.disturbance.fuel_load"));
        }
        if !self.burn_ambient_temp_c.is_finite()
            || !(-20.0..=55.0).contains(&self.burn_ambient_temp_c)
        {
            return Err(bad("growth.biophysical.disturbance.burn_temp"));
        }
        Ok(())
    }
}

/// Regional pest & bark-beetle pressure for one annual step (compiled from USFS FHP / IDS
/// aerial detection surveys + neighbor-stand contagion state).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PestForcing {
    /// Regional Southern Pine Beetle background/epidemic outbreak pressure (`0` = absent,
    /// `0.15` = endemic, `1.0` = active regional outbreak, `2.0` = severe epidemic).
    pub spb_regional_pressure: f64,
    /// Active SPB contagion pressure from adjacent infested pine stands (`0..=2.0`).
    pub spb_neighbor_contagion: f64,
    /// Regional Mountain Pine Beetle outbreak pressure (`0..=2.0`).
    pub mpb_regional_pressure: f64,
    /// Regional Eastern Spruce Budworm outbreak cycle intensity (`0..=2.0`).
    pub spruce_budworm_pressure: f64,
    /// Regional Spongy Moth outbreak defoliation pressure (`0..=2.0`).
    pub spongy_moth_pressure: f64,
    /// Regional Hemlock Woolly Adelgid infestation pressure (`0..=2.0`; Appalachian/Northeast hemlock).
    pub hwa_regional_pressure: f64,
}

impl PestForcing {
    pub const ENDEMIC: Self = Self {
        spb_regional_pressure: 0.10,
        spb_neighbor_contagion: 0.0,
        mpb_regional_pressure: 0.05,
        spruce_budworm_pressure: 0.05,
        spongy_moth_pressure: 0.05,
        hwa_regional_pressure: 0.0,
    };

    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        let vals = [
            self.spb_regional_pressure,
            self.spb_neighbor_contagion,
            self.mpb_regional_pressure,
            self.spruce_budworm_pressure,
            self.spongy_moth_pressure,
            self.hwa_regional_pressure,
        ];
        if vals.iter().any(|&v| !v.is_finite() || !(0.0..=5.0).contains(&v)) {
            return Err(bad("growth.biophysical.disturbance.pest_pressure"));
        }
        Ok(())
    }
}

/// Combined annual multi-hazard disturbance forcing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisturbanceForcing {
    pub storm: StormForcing,
    pub fire: FireForcing,
    pub pests: PestForcing,
}

impl DisturbanceForcing {
    pub const QUIET: Self = Self {
        storm: StormForcing::CALM,
        fire: FireForcing::NONE,
        pests: PestForcing::ENDEMIC,
    };

    pub fn validate(&self) -> Result<(), Refusal> {
        self.storm.validate()?;
        self.fire.validate()?;
        self.pests.validate()
    }
}

/// Per-tree input record for multi-hazard disturbance evaluation.
#[derive(Clone, Copy, Debug)]
pub struct TreeDisturbanceInput<'a> {
    pub rec_id: u32,
    pub species: &'a SpeciesBiology,
    pub dbh_in: f64,
    pub ht_ft: f64,
    pub tpa: f64,
    pub cr_pct: u8,
    pub phototropism: TreePhototropism,
    /// Stress/vigor index from current-year growth (`1.0` vigorous, `< 0.5` stressed -> weak resin).
    pub growth_vigor: f64,
    /// Carried-over predisposition stress from prior-year fire scorch, storm damage, or defoliation (`[0, 1]`).
    pub prior_predisposition: f64,
}

/// Per-tree multi-hazard outcome emitted by [`evaluate_disturbances`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeDisturbanceOutcome {
    pub rec_id: u32,
    /// Annual mortality probability from wind uprooting (`[0, 1]`).
    pub wind_uproot_prob: f64,
    /// Annual mortality probability from wind stem snapping (`[0, 1]`).
    pub wind_snap_prob: f64,
    /// Annual mortality probability from freezing-rain ice breakage (`[0, 1]`).
    pub ice_kill_prob: f64,
    /// Annual mortality probability from wildfire cambial + crown scorch (`[0, 1]`).
    pub fire_kill_prob: f64,
    /// Annual mortality probability from Southern Pine Beetle attack (`[0, 1]`).
    pub spb_kill_prob: f64,
    /// Annual mortality probability from Mountain Pine Beetle attack (`[0, 1]`).
    pub mpb_kill_prob: f64,
    /// Annual mortality probability from cumulative defoliation (budworm / spongy moth, `[0, 1]`).
    pub defoliator_kill_prob: f64,
    /// Annual mortality probability from Hemlock Woolly Adelgid sap feeding (`[0, 1]`).
    pub hwa_kill_prob: f64,
    /// Combined competing-risk disturbance mortality probability (`[0, 1]`).
    pub combined_mortality_prob: f64,
    /// Crown ratio loss percentage points caused by wind/ice breakage, fire scorch, or defoliation.
    pub crown_loss_pct: u8,
    /// Updated predisposition stress (`[0, 1]`) carried into next year (fire/wind/defoliation weaken bark-beetle defenses!).
    pub next_predisposition: f64,
    /// Dominant hazard tag & severity packed for `WorldTreeSlab.damage` (`PackedDamage`).
    pub packed_damage: PackedDamage,
}

/// Stand-level diagnostic summary of multi-hazard physics (Raupach canopy aerodynamics, fire
/// scorch height, SPB winter-freeze survival, and post-fire regeneration cues).
#[derive(Clone, Debug, PartialEq)]
pub struct DisturbanceSummary {
    /// Raupach (1994) zero-plane displacement height `d` (m; uncapped!).
    pub canopy_displacement_m: f64,
    /// Raupach (1994) aerodynamic roughness length `z0` (m; uncapped!).
    pub canopy_roughness_m: f64,
    /// Effective peak storm gust speed after terrain & teleconnection scaling (m/s).
    pub effective_gust_m_s: f64,
    /// Windward edge amplification factor `f_edge >= 1.0`.
    pub wind_edge_factor: f64,
    /// Effective slope- and dryness-amplified Byram fireline intensity (kW/m).
    pub effective_fireline_intensity_kw_m: f64,
    /// Van Wagner lethal crown scorch height (m).
    pub fire_scorch_height_m: f64,
    /// Southern Pine Beetle winter thermal survival fraction (`[0, 1]`; plunges toward `0` below `-16°C`!).
    pub spb_winter_survival: f64,
    /// Southern Pine Beetle stand outbreak hazard index (`[0, 1]`; driven by host pine BA, drought, winter survival, GDD).
    pub spb_stand_hazard: f64,
    /// Mountain Pine Beetle winter thermal survival fraction (`[0, 1]`; plunges below `-35°C`).
    pub mpb_winter_survival: f64,
    /// Hemlock Woolly Adelgid winter thermal survival fraction (`[0, 1]`; `LT50 ≈ -22°C`, Skinner et al. 2003).
    pub hwa_winter_survival: f64,
    /// Triggered post-fire regeneration signal for serotinous conifers (`[0, 1]`).
    pub post_fire_serotiny_pulse: f64,
    /// Triggered post-fire regeneration signal for basal/clonal resprouters (`[0, 1]`).
    pub post_fire_resprout_pulse: f64,
    /// Newly generated standing dead snag fuel biomass (t/ha dry wood) from beetle/pest/fire mortality.
    pub added_standing_dead_fuel_t_ha: f64,
    /// Newly generated downed woody slash fuel biomass (t/ha dry wood) from windthrow & ice breakage.
    pub added_downed_woody_fuel_t_ha: f64,
    /// Fresh windthrown host pine phloem pulse (`[0, 1.5]`) amplifying next-year bark-beetle waves.
    pub windthrow_beetle_breeding_pulse: f64,
    /// Scorched surviving pine attractant (`[0, 1.2]`) raising next-year bark-beetle susceptibility.
    pub fire_scorch_beetle_attractant: f64,
    /// Per-tree disturbance outcomes in input record order.
    pub trees: Vec<TreeDisturbanceOutcome>,
}

/// Compute Southern Pine Beetle (*Dendroctonus frontalis*) overwinter thermal survival fraction
/// from annual absolute minimum air temperature (`abs_tmin_c`, °C; Ungerer et al. 1999 /
/// Lombardero et al. 2000: sharp hemolymph supercooling mortality centered on `LT50 ≈ -16°C`).
pub fn spb_winter_survival_fraction(abs_tmin_c: TempC) -> f64 {
    let abs_tmin_c = abs_tmin_c.0;
    let z = (abs_tmin_c + 16.0) / 1.05;
    (1.0 / (1.0 + det::exp(-z))).clamp(0.002, 1.0)
}

/// Compute Mountain Pine Beetle (*Dendroctonus ponderosae*) overwinter thermal survival fraction
/// (`LT50 ≈ -35°C` for cold-hardened mid-winter larvae).
pub fn mpb_winter_survival_fraction(abs_tmin_c: TempC) -> f64 {
    let abs_tmin_c = abs_tmin_c.0;
    let z = (abs_tmin_c + 35.0) / 2.2;
    (1.0 / (1.0 + det::exp(-z))).clamp(0.002, 1.0)
}

/// Compute Hemlock Woolly Adelgid (*Adelges tsugae*) overwinter survival fraction (`LT50 ≈ -22°C`,
/// Skinner et al. 2003 / Paradis et al. 2008: severe Arctic outbreaks halt northern expansion).
pub fn hwa_winter_survival_fraction(abs_tmin_c: TempC) -> f64 {
    let abs_tmin_c = abs_tmin_c.0;
    let z = (abs_tmin_c + 22.0) / 1.35;
    (1.0 / (1.0 + det::exp(-z))).clamp(0.002, 1.0)
}

/// Evaluate coupled multi-hazard disturbances across all trees in a stand.
pub fn evaluate_disturbances(
    trees: &[TreeDisturbanceInput<'_>],
    site: &TopographicSite,
    topo: &TopographicMicroclimate,
    hydro: &StandHydrologySummary,
    tele: &TeleconnectionModifiers,
    forcing: &DisturbanceForcing,
) -> Result<DisturbanceSummary, Refusal> {
    site.validate()?;
    forcing.validate()?;

    let n = trees.len();
    if n == 0 {
        return Ok(DisturbanceSummary {
            canopy_displacement_m: 0.0,
            canopy_roughness_m: 0.0,
            effective_gust_m_s: forcing.storm.peak_gust_m_s
                * topo.wind_exposure_multiplier
                * tele.storm_gust_multiplier,
            wind_edge_factor: 1.0,
            effective_fireline_intensity_kw_m: 0.0,
            fire_scorch_height_m: 0.0,
            spb_winter_survival: spb_winter_survival_fraction(TempC(hydro.effective_abs_tmin_c)),
            spb_stand_hazard: 0.0,
            mpb_winter_survival: mpb_winter_survival_fraction(TempC(hydro.effective_abs_tmin_c)),
            hwa_winter_survival: hwa_winter_survival_fraction(TempC(hydro.effective_abs_tmin_c)),
            post_fire_serotiny_pulse: 0.0,
            post_fire_resprout_pulse: 0.0,
            added_standing_dead_fuel_t_ha: 0.0,
            added_downed_woody_fuel_t_ha: 0.0,
            windthrow_beetle_breeding_pulse: 0.0,
            fire_scorch_beetle_attractant: 0.0,
            trees: Vec::new(),
        });
    }

    // -------------------------------------------------------------------------
    // 1. Canopy structure & Raupach (1994) wind aerodynamics (plan §21.5)
    // -------------------------------------------------------------------------
    let mut total_tpa = 0.0_f64;
    let mut total_ba = 0.0_f64;
    let mut spb_host_ba = 0.0_f64;
    let mut mpb_host_ba = 0.0_f64;
    let mut sbw_host_ba = 0.0_f64;
    let mut frontal_area_sum = 0.0_f64;
    let mut cw_weighted_sum = 0.0_f64;
    let mut mean_height_weighted = 0.0_f64;

    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        trees[b]
            .dbh_in
            .total_cmp(&trees[a].dbh_in)
            .then_with(|| trees[a].rec_id.cmp(&trees[b].rec_id))
    });
    let mut top40_h_sum = 0.0_f64;
    let mut top40_tpa = 0.0_f64;
    for &idx in &order {
        let t = &trees[idx];
        if t.tpa <= 0.0 {
            continue;
        }
        let h_m = (t.ht_ft * FT_TO_M).max(0.5);
        if top40_tpa < 40.0 {
            let take = t.tpa.min(40.0 - top40_tpa);
            top40_h_sum += h_m * take;
            top40_tpa += take;
        }
        let d_cm = (t.dbh_in * IN_TO_CM).max(0.5);
        let cr_f = (f64::from(t.cr_pct) / 100.0).clamp(0.05, 1.0);
        let cw = 2.0 * t.species.crown_radius_m(d_cm, cr_f);
        let cd = h_m * cr_f;
        let ba_i = K_BA * t.dbh_in * t.dbh_in * t.tpa;

        total_tpa += t.tpa;
        total_ba += ba_i;
        spb_host_ba += ba_i * t.species.pests.spb_host;
        mpb_host_ba += ba_i * t.species.pests.mpb_host;
        sbw_host_ba += ba_i * t.species.pests.spruce_budworm_host;
        frontal_area_sum += t.tpa * 0.5 * cw * cd;
        cw_weighted_sum += cw * t.tpa;
        mean_height_weighted += h_m * t.tpa;
    }

    let h_dom_m = if top40_tpa > 0.0 {
        top40_h_sum / top40_tpa
    } else if total_tpa > 0.0 {
        mean_height_weighted / total_tpa
    } else {
        1.0
    };
    let mean_cw_m = if total_tpa > 0.0 {
        (cw_weighted_sum / total_tpa).clamp(1.8, 12.0)
    } else {
        4.0
    };
    // Bound effective aerodynamic catchment spacing to ~1.55x mean crown width so sparse
    // post-disturbance or open-grown trees do not absorb wind momentum across empty clearings.
    let spacing_d_m = if total_tpa > 0.0 {
        det::sqrt(SQ_M_PER_ACRE / total_tpa).clamp(1.2, 1.55 * mean_cw_m)
    } else {
        6.0
    };

    // Raupach (1994) roughness area index λ = Σ(tpa * 0.5 * cw * cd) / 4046.86 (uncapped d & z0!).
    let lambda = (frontal_area_sum / SQ_M_PER_ACRE).clamp(0.02, 2.5);
    let root_15l = det::sqrt(15.0 * lambda);
    let d_over_h = (1.0 - (1.0 - det::exp(-root_15l)) / root_15l).clamp(0.15, 0.92);
    let canopy_disp_m = d_over_h * h_dom_m;
    let ustar_over_uh = det::sqrt(0.003 + 0.3 * lambda).min(0.30);
    let z0_over_h = ((1.0 - d_over_h) * det::exp(0.193 - 0.4 / ustar_over_uh)).clamp(0.01, 0.35);
    let z0_m = (z0_over_h * h_dom_m).max(0.05);

    // Windward edge amplification `f_edge` (plan §21.5): fresh harvest edge facing wind within 45°.
    let wind_edge_factor = match (site.windward_edge_dist_m, site.windward_edge_azimuth_deg) {
        (Some(dist_m), Some(edge_az)) => {
            let mut diff = (forcing.storm.wind_from_azimuth_deg - edge_az).abs();
            if diff > 180.0 {
                diff = 360.0 - diff;
            }
            let zone_m = (5.0 * h_dom_m).max(30.0);
            if diff <= 45.0 && dist_m < zone_m {
                let dist_w = 1.0 - dist_m / zone_m;
                let acclim_w = (1.0 - site.edge_acclimation_years / 8.0).clamp(0.0, 1.0);
                let align_w = det::cos(diff * 2.0 * DEG_TO_RAD).max(0.0);
                1.0 + 0.85 * dist_w * acclim_w * align_w
            } else {
                1.0
            }
        }
        _ => 1.0,
    };

    let effective_gust_m_s = (forcing.storm.peak_gust_m_s
        * topo.wind_exposure_multiplier
        * tele.storm_gust_multiplier)
        .clamp(0.0, 110.0);

    // Friction velocity at meteorological reference height 10 m above canopy top (`z_ref = h + 10`,
    // so `z_ref - d = 10 + (h - d)`, Gardiner et al. 2000 ForestGALES / Raupach 1994; von Karman κ = 0.4).
    // Convert 3-second peak gust to 10-minute mean wind speed using the WMO forested-terrain
    // gust ratio (G_{3s,10m} = 1.66; Harper et al. 2010) so `gust_factor` does not double-count gusts.
    let z_minus_d = (10.0 + (h_dom_m - canopy_disp_m).max(0.0)).max(1.25 * z0_m);
    let log_term = det::ln((z_minus_d / z0_m).max(1.25));
    let u_mean_m_s = effective_gust_m_s / 1.66;
    let u_star = 0.4 * u_mean_m_s / log_term;
    let gust_factor = (2.2 + 3.2 * (spacing_d_m / h_dom_m.max(4.0)).min(0.8)).clamp(2.2, 4.8);

    // -------------------------------------------------------------------------
    // 2. Wildfire intensity & Van Wagner crown scorch height
    // -------------------------------------------------------------------------
    let (eff_fire_kw_m, scorch_h_m) = if forcing.fire.burned
        && forcing.fire.base_fireline_intensity_kw_m > 0.0
    {
        // Centered at ~1.0 under typical dry fire-season conditions (`fuel_dryness_index ≈ 0.70`),
        // dampened in wet fuels and amplified under severe drought.
        let dryness_scale = (0.40 + 0.85 * hydro.fuel_dryness_index).clamp(0.40, 1.35);
        let intensity = (forcing.fire.base_fireline_intensity_kw_m
            * forcing.fire.fuel_load_multiplier
            * dryness_scale
            * topo.fire_slope_factor)
            .clamp(10.0, 120_000.0);
        // Van Wagner (1973) lethal scorch height (m): h_s = 0.1483 * I^(2/3) * (40 / (60 - T_amb)).
        let temp_denom = (60.0 - forcing.fire.burn_ambient_temp_c).clamp(12.0, 65.0);
        let hs = 0.1483 * det::pow(intensity, 2.0 / 3.0) * (40.0 / temp_denom);
        (intensity, hs.clamp(0.0, 80.0))
    } else {
        (0.0, 0.0)
    };

    // -------------------------------------------------------------------------
    // 3. Bark beetle & defoliator stand outbreak hazard
    // -------------------------------------------------------------------------
    let spb_winter_survival = spb_winter_survival_fraction(TempC(hydro.effective_abs_tmin_c));
    let mpb_winter_survival = mpb_winter_survival_fraction(TempC(hydro.effective_abs_tmin_c));
    let hwa_winter_survival = hwa_winter_survival_fraction(TempC(hydro.effective_abs_tmin_c));

    // SPB voltinism scales with growing-season degree days (4200 GDD_5C ≈ warm Gulf South).
    let spb_voltinism = (hydro.effective_gdd_5c / 4200.0).clamp(0.10, 1.55);
    // SPB hazard explodes when susceptible pine BA exceeds ~90–120 ft²/ac!
    let spb_ba_factor = (1.0 / (1.0 + det::exp(-(spb_host_ba - 95.0) / 22.0))).clamp(0.0, 1.0);
    let spb_drought_amp = 0.65 + 1.65 * hydro.drought_severity;
    // Hill / Allee mass-attack threshold (`p^2 / (K^2 + p^2)`): endemic background beetles
    // (`p ≈ 0.10`) rarely overcome healthy pine resin defenses, whereas epidemic mass-attack
    // pheromone waves (`p >= 1.0`) saturate rapidly (Billings 2011; Friedenberg et al. 2008).
    let spb_pressure_total =
        (forcing.pests.spb_regional_pressure + 1.35 * forcing.pests.spb_neighbor_contagion).min(4.0);
    let spb_allee = (spb_pressure_total * spb_pressure_total)
        / (0.65 * 0.65 + spb_pressure_total * spb_pressure_total);
    let spb_stand_hazard = (spb_winter_survival
        * spb_voltinism
        * spb_ba_factor
        * spb_drought_amp
        * spb_allee)
        .clamp(0.0, 1.0);

    let mpb_ba_factor = (1.0 / (1.0 + det::exp(-(mpb_host_ba - 85.0) / 20.0))).clamp(0.0, 1.0);
    let mpb_pressure = forcing.pests.mpb_regional_pressure;
    let mpb_allee = (mpb_pressure * mpb_pressure) / (0.60 * 0.60 + mpb_pressure * mpb_pressure);
    let mpb_stand_hazard = (mpb_winter_survival
        * mpb_ba_factor
        * (0.65 + 1.50 * hydro.drought_severity)
        * mpb_allee)
        .clamp(0.0, 1.0);

    let sbw_host_share = if total_ba > 0.0 {
        (sbw_host_ba / total_ba).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // -------------------------------------------------------------------------
    // 4. Per-tree failure, mortality, crown damage, and PackedDamage assignment
    // -------------------------------------------------------------------------
    let mut outcomes = Vec::with_capacity(n);
    let mut serotiny_accum = 0.0_f64;
    let mut resprout_accum = 0.0_f64;
    let mut added_standing_dead_fuel_t_ha = 0.0_f64;
    let mut added_downed_woody_fuel_t_ha = 0.0_f64;
    let mut windthrow_beetle_breeding_pulse = 0.0_f64;
    let mut fire_scorch_beetle_attractant = 0.0_f64;

    for t in trees {
        if t.tpa <= 0.0 {
            outcomes.push(TreeDisturbanceOutcome {
                rec_id: t.rec_id,
                wind_uproot_prob: 0.0,
                wind_snap_prob: 0.0,
                ice_kill_prob: 0.0,
                fire_kill_prob: 0.0,
                spb_kill_prob: 0.0,
                mpb_kill_prob: 0.0,
                defoliator_kill_prob: 0.0,
                hwa_kill_prob: 0.0,
                combined_mortality_prob: 0.0,
                crown_loss_pct: 0,
                next_predisposition: t.prior_predisposition * 0.5,
                packed_damage: PackedDamage::pack(HAZARD_NONE, 0, 0),
            });
            continue;
        }

        let d_cm = (t.dbh_in * IN_TO_CM).max(0.5);
        let stem_dbh_m = d_cm * 0.01;
        let h_m = (t.ht_ft * FT_TO_M).max(0.5);
        let cr_f = (f64::from(t.cr_pct) / 100.0).clamp(0.05, 1.0);
        let crown_base_m = h_m * (1.0 - cr_f);

        // --- A. ForestGALES Windthrow (overturning vs snapping) ---
        let rel_h = (h_m / h_dom_m.max(1.0)).clamp(0.20, 1.25);
        let shelter_factor = det::pow(rel_h, 1.6);
        let crown_streamline = (0.75 + 0.35 * cr_f).clamp(0.75, 1.15);
        let lean_leverage = t.phototropism.wind_moment_leverage(h_m);
        // Slenderness ratio H/DBH amplifies dynamic sway buckling when > 80.
        let slenderness = h_m / stem_dbh_m.max(0.01);
        let slender_amp = (1.0 + 0.008 * (slenderness - 75.0).max(0.0)).clamp(1.0, 1.75);

        // Plan §21.5 base turning moment: M = G * f_edge * rho * D^2 * d_disp * u_star^2 (N·m)
        let wind_moment_nm = gust_factor
            * wind_edge_factor
            * AIR_DENSITY_KG_M3
            * (spacing_d_m * spacing_d_m)
            * canopy_disp_m
            * (u_star * u_star)
            * shelter_factor
            * crown_streamline
            * lean_leverage
            * slender_amp;

        // Overturning critical resistance M_uproot = C_reg * SW * wet_root_anchorage * soil_depth_factor (N·m).
        let sw_kg = t.species.green_stem_mass_kg(d_cm, h_m);
        let depth_factor = (site.soil.depth_m / t.species.root_depth_m.max(0.4)).clamp(0.40, 1.15);
        let m_uproot_crit_nm = (t.species.root_anchorage_nm_per_kg
            * sw_kg
            * hydro.wet_root_anchorage
            * depth_factor)
            .max(250.0);

        // Stem snapping critical resistance M_snap = defect_factor * MOR_Pa * pi * DBH^3 / 32 (N·m).
        // Thigmomorphogenesis wind-taper acclimation strengthens stem flexure resistance on ridges/edges.
        let mor_pa = t.species.green_mor_mpa * 1_000_000.0;
        let defect_factor = (1.0 - 0.25 * t.prior_predisposition).clamp(0.65, 1.0);
        let thigmo_strength = 1.0 + 0.14 * t.phototropism.wind_taper_acclimation;
        let m_snap_crit_nm = (defect_factor
            * thigmo_strength
            * mor_pa
            * PI
            * stem_dbh_m
            * stem_dbh_m
            * stem_dbh_m
            / 32.0)
            .max(200.0);

        // Zero-anchored smooth logistic failure probability around the critical load ratio:
        // vanishes continuously below ratio <= 0.20 (no spurious windthrow in mild breezes on ridges)
        // and rises smoothly through ~50% failure at ratio == 1.0.
        let uproot_ratio = wind_moment_nm / m_uproot_crit_nm;
        let snap_ratio = wind_moment_nm / m_snap_crit_nm;
        let wind_failure = |ratio: f64, k: f64| -> f64 {
            if effective_gust_m_s < 16.0 || ratio <= 0.20 {
                0.0
            } else {
                let base = 1.0 / (1.0 + det::exp(k * 0.80));
                let raw = 1.0 / (1.0 + det::exp(-k * (ratio - 1.0)));
                ((raw - base) / (1.0 - base)).clamp(0.0, 0.98)
            }
        };
        let wind_uproot_prob = wind_failure(uproot_ratio, 4.6);
        let wind_snap_prob = wind_failure(snap_ratio, 4.8);
        let wind_crown_loss = if uproot_ratio > 0.55 || snap_ratio > 0.55 {
            (18.0 * (uproot_ratio.max(snap_ratio) - 0.50).clamp(0.0, 1.2)).min(28.0)
        } else {
            0.0
        };

        // --- B. Freezing-Rain Ice Storm Glaze Breakage ---
        let (ice_kill_prob, ice_crown_loss) = if forcing.storm.ice_radial_mm > 3.0 {
            let ice = forcing.storm.ice_radial_mm;
            // Broad flat crowns, slender stems, and lower MOR suffer heavier glaze loading & snap.
            let mor_resist = (t.species.green_mor_mpa / 50.0).clamp(0.65, 1.45);
            let glaze_load = ((ice - 3.0) / 18.0) * (0.65 + 0.55 * cr_f) * slender_amp / mor_resist;
            let wind_combo = 1.0 + 0.025 * (effective_gust_m_s - 10.0).max(0.0);
            let stress = glaze_load * wind_combo;
            let p_kill = (1.0 / (1.0 + det::exp(-3.8 * (stress - 1.05))) - 0.018).clamp(0.0, 0.92);
            let c_loss = (26.0 * stress).clamp(0.0, 45.0);
            (p_kill, c_loss)
        } else {
            (0.0, 0.0)
        };

        // --- C. Wildfire Bark-Thickness Cambial & Van Wagner Crown-Scorch Mortality ---
        let (fire_kill_prob, fire_crown_loss) = if eff_fire_kw_m > 0.0 {
            let bark_cm = t.species.bark_thickness_cm(d_cm);
            // Fraction of live crown length scorched by lethal plume height `scorch_h_m`.
            let live_crown_len = (h_m - crown_base_m).max(0.5);
            let cls = ((scorch_h_m - crown_base_m) / live_crown_len).clamp(0.0, 1.0);
            // Crown volume scorched (CVS, %): paraboloid crown volume scales roughly as cls*(2 - cls).
            let cvs_pct = 100.0 * (cls * (2.0 - cls)).clamp(0.0, 1.0);
            // Ryan & Reinhardt (1988) logistic survival law in bark thickness & squared CVS:
            // P_mort = 1 / (1 + exp(-(-1.941 + 6.316 * (1 - exp(-0.3937 * bark_cm)) - 0.000535 * CVS^2)))
            // Wait: standard Ryan-Reinhardt sign: thicker bark REDUCES mortality, higher CVS INCREASES mortality!
            let bark_term = 6.316 * (1.0 - det::exp(-0.3937 * bark_cm));
            let scorch_term = 0.000_535 * cvs_pct * cvs_pct;
            // Ryan & Reinhardt (1988) already captures basal cambial injury in the intercept and
            // bark term; only extreme crown-fire radiant pulses (> 2500 kW/m) add extra basal char.
            let char_pulse = 0.25 * det::ln((eff_fire_kw_m / 2500.0).max(1.0));
            // Grass-stage / fire-adapted longleaf gets extra basal-bud thermal shielding on surface fires.
            let grass_shield = if t.species.fire_regen == FireRegenStrategy::GrassStageFireAdapted
                && eff_fire_kw_m < 1500.0
            {
                0.85
            } else {
                0.0
            };
            let logit = 1.941 - bark_term + scorch_term + char_pulse - grass_shield;
            let p_fire = (1.0 / (1.0 + det::exp(-logit))).clamp(0.0, 0.995);
            let c_loss = (0.75 * cvs_pct).clamp(0.0, 80.0);

            if t.species.fire_regen == FireRegenStrategy::SerotinousConeBank && eff_fire_kw_m > 400.0 {
                serotiny_accum += p_fire * t.tpa / total_tpa.max(1.0);
            }
            if t.species.fire_regen == FireRegenStrategy::Resprouter && p_fire > 0.15 {
                resprout_accum += p_fire * t.tpa / total_tpa.max(1.0);
            }
            (p_fire, c_loss)
        } else {
            (0.0, 0.0)
        };

        // --- D. Pests: Southern Pine Beetle, Mountain Pine Beetle, Spruce Budworm, Spongy Moth ---
        // Resin defense collapses under drought, low radial vigor, or prior fire/wind injury!
        let resin_defense_eff = (t.species.pests.resin_defense
            * (0.35 + 0.65 * t.growth_vigor.clamp(0.1, 1.3))
            * (1.0 - 0.55 * hydro.drought_severity)
            * (1.0 - 0.50 * t.prior_predisposition))
            .clamp(0.05, 0.95);

        // Southern Pine Beetle targets pole-to-sawtimber pines (DBH >= 4 in) with weak resin.
        let spb_size_vuln = ((t.dbh_in - 3.0) / 5.0).clamp(0.0, 1.0);
        let spb_kill_prob = if t.species.pests.spb_host > 0.0 && spb_stand_hazard > 0.0 {
            let raw = spb_stand_hazard
                * t.species.pests.spb_host
                * spb_size_vuln
                * (1.0 - 0.72 * resin_defense_eff)
                * (1.0 + 0.55 * t.prior_predisposition);
            (1.0 - det::exp(-1.45 * raw)).clamp(0.0, 0.96)
        } else {
            0.0
        };

        // Mountain Pine Beetle requires thick phloem (DBH >= 6–8 in) in lodgepole/ponderosa pines.
        let mpb_size_vuln = ((t.dbh_in - 5.0) / 6.0).clamp(0.0, 1.0);
        let mpb_kill_prob = if t.species.pests.mpb_host > 0.0 && mpb_stand_hazard > 0.0 {
            let raw = mpb_stand_hazard
                * t.species.pests.mpb_host
                * mpb_size_vuln
                * (1.0 - 0.70 * resin_defense_eff)
                * (1.0 + 0.50 * t.prior_predisposition);
            (1.0 - det::exp(-1.35 * raw)).clamp(0.0, 0.95)
        } else {
            0.0
        };

        // Defoliators: Eastern Spruce Budworm (fir/spruce) and Spongy Moth (oaks/aspen).
        let sbw_defol = if t.species.pests.spruce_budworm_host > 0.0
            && forcing.pests.spruce_budworm_pressure > 0.0
        {
            let p = forcing.pests.spruce_budworm_pressure;
            (t.species.pests.spruce_budworm_host
                * (0.45 + 0.55 * sbw_host_share)
                * (p / (0.75 + p)))
                .clamp(0.0, 0.95)
        } else {
            0.0
        };
        let sm_defol = if t.species.pests.spongy_moth_host > 0.0
            && forcing.pests.spongy_moth_pressure > 0.0
        {
            let p = forcing.pests.spongy_moth_pressure;
            (t.species.pests.spongy_moth_host * (p / (0.80 + p))).clamp(0.0, 0.95)
        } else {
            0.0
        };
        let total_defol = sbw_defol.max(sm_defol);
        let defol_crown_loss = (42.0 * total_defol).clamp(0.0, 50.0);
        // Single-year defoliation mostly weakens & strips crowns; repeated defoliation (high prior
        // predisposition) or co-occurring drought causes heavy mortality!
        let defoliator_kill_prob = if total_defol > 0.20 {
            let mult = 0.25 + 0.95 * t.prior_predisposition + 0.65 * hydro.drought_severity;
            (1.0 - det::exp(-0.55 * total_defol * total_defol * mult)).clamp(0.0, 0.85)
        } else {
            0.0
        };

        // Hemlock Woolly Adelgid (*Adelges tsugae*): sap-feeder limited by winter cold (< -22°C)
        // that causes progressive needle loss and multi-year decline in Eastern hemlock.
        let (hwa_kill_prob, hwa_crown_loss) = if t.species.pests.hwa_host > 0.0
            && forcing.pests.hwa_regional_pressure > 0.0
        {
            let p = forcing.pests.hwa_regional_pressure;
            let hwa_intensity = hwa_winter_survival
                * t.species.pests.hwa_host
                * (p / (0.65 + p))
                * (0.85 + 0.55 * hydro.drought_severity);
            let hwa_c_loss = (34.0 * hwa_intensity).clamp(0.0, 44.0);
            let mult = 0.62 + 0.85 * t.prior_predisposition + 0.50 * hydro.drought_severity;
            let p_kill = (1.0 - det::exp(-0.95 * hwa_intensity * mult)).clamp(0.0, 0.88);
            (p_kill, hwa_c_loss)
        } else {
            (0.0, 0.0)
        };

        // --- E. Competing-risk survival combination, fuel cascades, & PackedDamage classification ---
        let surv = (1.0 - wind_uproot_prob)
            * (1.0 - wind_snap_prob)
            * (1.0 - ice_kill_prob)
            * (1.0 - fire_kill_prob)
            * (1.0 - spb_kill_prob)
            * (1.0 - mpb_kill_prob)
            * (1.0 - defoliator_kill_prob)
            * (1.0 - hwa_kill_prob);
        let combined_mortality_prob = (1.0 - surv).clamp(0.0, 0.998);

        // Compounding disturbance feedbacks: convert dead wood into t/ha standing/downed fuels
        // and bark-beetle breeding / scorch-attractant pulses for subsequent years!
        // Dry stem biomass per hectare ≈ (sw_kg / 1.65) * tpa * (10000 / 4046.856) / 1000.
        let dry_t_ha = (sw_kg / 1.65) * t.tpa * (10.0 / SQ_M_PER_ACRE);
        let pest_fire_kill = (1.0
            - (1.0 - spb_kill_prob)
                * (1.0 - mpb_kill_prob)
                * (1.0 - hwa_kill_prob)
                * (1.0 - defoliator_kill_prob)
                * (1.0 - 0.65 * fire_kill_prob))
            .clamp(0.0, 1.0);
        let wind_ice_kill = (1.0
            - (1.0 - wind_uproot_prob) * (1.0 - wind_snap_prob) * (1.0 - ice_kill_prob))
            .clamp(0.0, 1.0);
        added_standing_dead_fuel_t_ha += dry_t_ha * pest_fire_kill;
        added_downed_woody_fuel_t_ha += dry_t_ha * wind_ice_kill;

        let is_pine_host = t.species.pests.spb_host.max(t.species.pests.mpb_host);
        if is_pine_host > 0.25 {
            windthrow_beetle_breeding_pulse +=
                is_pine_host * wind_ice_kill * (t.tpa / total_tpa.max(1.0)) * 2.2;
            if fire_crown_loss >= 12.0 {
                let surv_scorched = (1.0 - fire_kill_prob) * (fire_crown_loss / 60.0).min(1.0);
                fire_scorch_beetle_attractant +=
                    is_pine_host * surv_scorched * (t.tpa / total_tpa.max(1.0)) * 1.8;
            }
        }

        let crown_loss_pct = (wind_crown_loss
            + ice_crown_loss
            + fire_crown_loss
            + defol_crown_loss
            + hwa_crown_loss)
            .round()
            .clamp(0.0, 80.0) as u8;

        // Carry weakened tree predisposition into the next year (decays ~50%/yr if undisturbed).
        let new_shock = (0.65 * fire_kill_prob
            + 0.45 * wind_uproot_prob.max(wind_snap_prob)
            + 0.55 * total_defol
            + 0.55 * hwa_kill_prob
            + 0.35 * ice_kill_prob)
            .clamp(0.0, 1.0);
        let next_predisposition = (0.52 * t.prior_predisposition + new_shock).clamp(0.0, 1.0);

        // Pack the dominant active hazard & severity (0..=255) into `PackedDamage`.
        let candidates: [(u8, f64); 9] = [
            (HAZARD_WIND_UPROOT, wind_uproot_prob),
            (HAZARD_WIND_SNAP, wind_snap_prob),
            (HAZARD_ICE_STORM, ice_kill_prob.max(ice_crown_loss / 60.0)),
            (HAZARD_WILDFIRE, fire_kill_prob.max(fire_crown_loss / 80.0)),
            (PestGuild::SouthernPineBeetle.packed_hazard_code(), spb_kill_prob),
            (PestGuild::MountainPineBeetle.packed_hazard_code(), mpb_kill_prob),
            (PestGuild::SpruceBudworm.packed_hazard_code(), sbw_defol * 0.85),
            (PestGuild::SpongyMoth.packed_hazard_code(), sm_defol * 0.85),
            (PestGuild::HemlockWoollyAdelgid.packed_hazard_code(), hwa_kill_prob.max(hwa_crown_loss / 55.0)),
        ];
        let mut dom_code = HAZARD_NONE;
        let mut dom_sev = 0.0_f64;
        for (code, score) in candidates {
            if score > dom_sev {
                dom_sev = score;
                dom_code = code;
            }
        }
        let packed_damage = if dom_sev >= 0.03 {
            let sev_u8 = (dom_sev * 255.0).round().clamp(1.0, 255.0) as u8;
            let flags = u16::from(crown_loss_pct);
            PackedDamage::pack(dom_code, sev_u8, flags)
        } else {
            PackedDamage::pack(HAZARD_NONE, 0, 0)
        };

        outcomes.push(TreeDisturbanceOutcome {
            rec_id: t.rec_id,
            wind_uproot_prob,
            wind_snap_prob,
            ice_kill_prob,
            fire_kill_prob,
            spb_kill_prob,
            mpb_kill_prob,
            defoliator_kill_prob,
            hwa_kill_prob,
            combined_mortality_prob,
            crown_loss_pct,
            next_predisposition,
            packed_damage,
        });
    }

    Ok(DisturbanceSummary {
        canopy_displacement_m: canopy_disp_m,
        canopy_roughness_m: z0_m,
        effective_gust_m_s,
        wind_edge_factor,
        effective_fireline_intensity_kw_m: eff_fire_kw_m,
        fire_scorch_height_m: scorch_h_m,
        spb_winter_survival,
        spb_stand_hazard,
        mpb_winter_survival,
        hwa_winter_survival,
        post_fire_serotiny_pulse: serotiny_accum.clamp(0.0, 1.0),
        post_fire_resprout_pulse: resprout_accum.clamp(0.0, 1.0),
        added_standing_dead_fuel_t_ha,
        added_downed_woody_fuel_t_ha,
        windthrow_beetle_breeding_pulse: windthrow_beetle_breeding_pulse.clamp(0.0, 1.5),
        fire_scorch_beetle_attractant: fire_scorch_beetle_attractant.clamp(0.0, 1.2),
        trees: outcomes,
    })
}
