//! Unified coupled biophysical tree-growth engine, `GrowthModel` / `WorldTreeSlab` integration,
//! and canonical 3D visualization state export.
//!
//! Couples all six biophysical subsystems in a deterministic, `BitwisePortable` annual/multi-year
//! step:
//! 1. **Gulf Stream & Ocean-Atmosphere Teleconnections** ([`crate::biophysical::teleconnections`])
//! 2. **US Government Topography, Solar Geometry & Horizon Shading** ([`crate::biophysical::topography`])
//! 3. **12-Month Coupled Hydrology, Drought, Floods, Heatwaves & Cold Spells** ([`crate::biophysical::weather_hydrology`])
//! 4. **3D Vertical Beer–Lambert PAR & 8-Sector Phototropism** ([`crate::biophysical::phototropism`])
//! 5. **30-Species Physiological NPP, Carbon Partitioning, Shade-Avoidance Height & Crown Recession** ([`crate::biophysical::species`])
//! 6. **Coupled Storms / Windthrow / Ice / Wildfire / Southern Pine Beetle & Pest Disturbances** ([`crate::biophysical::disturbances`])
//!
//! All built-in process parameters carry `EvidenceClass::Assumed` / `FormLineage::ProcessPhysiology`
//! and `DataLineage::None` until calibrated against pinned FIA/MTBS/IDS corpora.
//! Pure K1 kernel: `#![forbid(unsafe_code)]`, std-only, zero platform libm (`lift::det` only).

use std::collections::BTreeMap;
use std::f64::consts::PI;

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{PackedDamage, SpeciesCode};
use fforest_core::ids::{Digest32, MemberId};
use fforest_core::kernelctl::KernelCtl;
use fforest_core::lift::det;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{REF_218, REF_254, REF_700, Refusal};
use fforest_core::units::{EvidenceClass, Known, UnknownWhy};

use crate::biophysical::disturbances::{
    DisturbanceForcing, DisturbanceSummary, FireForcing, HAZARD_DROUGHT, HAZARD_FLOOD_ANOXIA,
    HAZARD_FREEZE_EMBOLISM, HAZARD_HEATWAVE, HAZARD_NONE, PestForcing, StormForcing,
    TreeDisturbanceInput, TreeDisturbanceOutcome, evaluate_disturbances,
};
use crate::biophysical::phototropism::{
    CanopyGapBoundary, CanopyLightSummary, TreeLightInput, TreePhototropism,
    deterministic_plot_positions, solve_canopy_phototropism,
};
use crate::biophysical::quantities::{
    Lai, ParMjM2Yr, PlotM, SoilFertility, SoilWaterMm, StepYears,
};
use crate::biophysical::species::{
    FireRegenStrategy, SpeciesBiology, TimberlandRegion, lookup_species,
};
use crate::biophysical::teleconnections::{
    OceanAtmosphereState, TeleconnectionModifiers, evaluate_teleconnections,
};
use crate::biophysical::topography::{
    SoilDrainageClass, SoilProfile, TopographicMicroclimate, TopographicSite,
    compute_topographic_microclimate,
};
use crate::biophysical::weather_hydrology::{
    AnnualClimateForcing, HydrologyOpeningState, SpeciesPhysiologyResponse, StandHydrologySummary,
    evaluate_species_physiology, solve_stand_hydrology, solve_stand_hydrology_with_state,
};
use crate::families::{
    AxisMember, DataLineage, FluxAxis, FormLineage, GrowthModel, K_BA, PartialCycleLaw,
    StepOverride, StepRefusal, WorldDraw,
};
use crate::cards::GrowthValidity;
use crate::projection::{BoundFiveYearTerms, FiveYearTerms, ProjectionError, StepContext};
use crate::state::{
    EnvPeriod, PackedOrigin, Period, ProductVec, StandViewMut, StepWitness, TreeOrigin,
    TreeRecord, WorldTreeSlab,
};

const FT_TO_M: f64 = 0.3048;
const M_TO_FT: f64 = 1.0 / FT_TO_M;
const IN_TO_CM: f64 = 2.54;
const CM_TO_IN: f64 = 1.0 / IN_TO_CM;

/// Registered FS `MemberId` slug for the biophysical process-physiology climate axis member.
pub const BIOPHYSICAL_CLIMATE_MEMBER_ID: &str = "biophysical-process-climate";

/// BLAKE3 derive-key domain for canonical [`BiophysicalRenderFrame`] exports consumed by 3D visuals.
pub const BIOPHYSICAL_RENDER_FRAME_DOMAIN: &str = "FFOREST-BIOPHYSICAL-RENDER-FRAME-1";

/// BLAKE3 derive-key domain for canonical P-8 multi-survey forcing bundles crossing
/// `fforest-ingest` (Layer V) -> `fforest-growth` (Layer K1). Must match
/// `fforest_ingest::compile::biophysical::BIOPHYSICAL_FORCING_DOMAIN`.
pub const BIOPHYSICAL_FORCING_DOMAIN: &str = "FFOREST-INGEST-BIOPHYSICAL-1";

/// Persistent biophysical memory carried across annual steps for one stand.
#[derive(Clone, Debug, PartialEq)]
pub struct BiophysicalStandState {
    /// Per-tree 3D phototropic stem/crown architectural state keyed by `rec_id`.
    pub phototropism: BTreeMap<u32, TreePhototropism>,
    /// Per-tree carried predisposition stress (`[0, 1]`) from prior fire/storm/defoliation, keyed by `rec_id`.
    pub predisposition: BTreeMap<u32, f64>,
    /// Per-tree Non-Structural Carbohydrate (NSC) carbon reserve fraction (`[0, 1]`), keyed by `rec_id`.
    /// Buffers bad drought/defoliation years; depletion below `0.20` drives carbon-starvation mortality.
    pub nsc_reserve: BTreeMap<u32, f64>,
    /// Per-tree cumulative xylem Percentage Loss of Conductivity (`PLC ∈ [0, 1]`), keyed by `rec_id`.
    /// Rises during drought/freeze embolism, recovers via new sapwood rings, drives hydraulic failure > 0.78.
    pub hydraulic_plc: BTreeMap<u32, f64>,
    /// Root-zone soil water storage carried from end of previous hydrological year (mm).
    pub soil_water_mm: f64,
    /// Snowpack Snow Water Equivalent carried from end of previous hydrological year (mm SWE).
    pub snowpack_swe_mm: f64,
    /// Standing dead snag fuel biomass accumulated from beetle/fire/pest mortality (t/ha dry wood).
    pub standing_dead_fuel_t_ha: f64,
    /// Downed coarse woody slash fuel biomass accumulated from windthrow & ice breakage (t/ha dry wood).
    pub downed_woody_fuel_t_ha: f64,
    /// Multi-year bark-beetle epidemic momentum from prior storm blowdown & scorched hosts (`[0, 2.0]`).
    pub beetle_wave_carryover: f64,
    /// Next deterministic `rec_id` available for post-disturbance regeneration cohorts.
    pub next_rec_id: u32,
    /// Cumulative growing-season years simulated since initialization.
    pub elapsed_years: u32,
}

impl BiophysicalStandState {
    /// Initialize upright deterministic positions and 75%-full opening soil water for a stand's records.
    pub fn initialize_for_records(
        rec_ids: &[u32],
        site: &TopographicSite,
        seed_word: u32,
    ) -> Self {
        let positions = deterministic_plot_positions(rec_ids, seed_word);
        let mut phototropism = BTreeMap::new();
        let mut predisposition = BTreeMap::new();
        let mut nsc_reserve = BTreeMap::new();
        let mut hydraulic_plc = BTreeMap::new();
        let mut max_id = 0u32;
        for (&id, pos) in rec_ids.iter().zip(positions) {
            phototropism.insert(id, pos);
            predisposition.insert(id, 0.0);
            nsc_reserve.insert(id, 0.80);
            hydraulic_plc.insert(id, 0.0);
            if id > max_id {
                max_id = id;
            }
        }
        Self {
            phototropism,
            predisposition,
            nsc_reserve,
            hydraulic_plc,
            soil_water_mm: 0.75 * site.soil.awc_mm,
            snowpack_swe_mm: 0.0,
            standing_dead_fuel_t_ha: 0.0,
            downed_woody_fuel_t_ha: 0.0,
            beetle_wave_carryover: 0.0,
            next_rec_id: max_id.saturating_add(1).max(1),
            elapsed_years: 0,
        }
    }

    /// Ensure every record in `rec_ids` has phototropism, predisposition, NSC, and PLC entries
    /// (initializing new ingrowth/planted cohorts deterministically).
    pub fn ensure_records(&mut self, rec_ids: &[u32], seed_word: u32) {
        let missing: Vec<u32> = rec_ids
            .iter()
            .copied()
            .filter(|id| !self.phototropism.contains_key(id))
            .collect();
        if !missing.is_empty() {
            let new_pos = deterministic_plot_positions(&missing, seed_word);
            for (id, pos) in missing.into_iter().zip(new_pos) {
                self.phototropism.insert(id, pos);
                self.predisposition.entry(id).or_insert(0.0);
                self.nsc_reserve.entry(id).or_insert(0.80);
                self.hydraulic_plc.entry(id).or_insert(0.0);
            }
        }
        for &id in rec_ids {
            self.predisposition.entry(id).or_insert(0.0);
            self.nsc_reserve.entry(id).or_insert(0.80);
            self.hydraulic_plc.entry(id).or_insert(0.0);
            if id >= self.next_rec_id {
                self.next_rec_id = id.saturating_add(1);
            }
        }
    }
}

/// Complete annual biophysical driver bundle for one stand step.
#[derive(Clone, Debug, PartialEq)]
pub struct BiophysicalYearDrivers {
    pub ocean: OceanAtmosphereState,
    pub climate: AnnualClimateForcing,
    pub disturbance: DisturbanceForcing,
    pub canopy_gap: Option<CanopyGapBoundary>,
}

impl BiophysicalYearDrivers {
    pub fn validate(&self) -> Result<(), Refusal> {
        self.ocean.validate()?;
        self.climate.validate()?;
        self.disturbance.validate()
    }
}

/// Per-tree biological growth, phototropism, stress, and disturbance output for one annual step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiophysicalTreeStep {
    pub rec_id: u32,
    pub species: SpeciesCode,
    pub opening_dbh_in: f64,
    pub closing_dbh_in: f64,
    pub opening_ht_ft: f64,
    pub closing_ht_ft: f64,
    pub opening_tpa: f64,
    pub closing_tpa: f64,
    pub opening_cr_pct: u8,
    pub closing_cr_pct: u8,
    /// Five-year equivalent inside-bark squared diameter growth `DDS_5` (in²), compatible with `FiveYearTerms`.
    pub five_year_dds_in2: f64,
    /// Five-year equivalent height increment (ft), compatible with `FiveYearTerms`.
    pub five_year_ht_inc_ft: f64,
    /// Total annual mortality probability (background + competition + abiotic stress + multi-hazard).
    pub annual_mortality_prob: f64,
    /// Net annual stem wood biomass increment per surviving tree (kg dry wood / tree / yr).
    pub stem_biomass_inc_kg: f64,
    /// Closing Non-Structural Carbohydrate (NSC) carbon reserve fraction (`[0, 1]`).
    pub nsc_reserve: f64,
    /// Closing xylem hydraulic Percentage Loss of Conductivity (`PLC ∈ [0, 1]`).
    pub hydraulic_plc: f64,
    /// Foliage health index `[0, 1]` (`1.0` lush green, `0.5` drought/beetle fade, `0.0` bare/scorched) for 3D rendering!
    pub foliage_health: f64,
    /// Annual absorbed PAR (MJ/tree/yr) and crown PAR fraction.
    pub crown_par_frac: f64,
    pub foraging_light_gain: f64,
    /// Updated 3D phototropic architectural state.
    pub phototropism: TreePhototropism,
    /// Species physiological response & abiotic mortality decomposition.
    pub physiology: SpeciesPhysiologyResponse,
    /// Multi-hazard disturbance breakdown & packed damage code.
    pub disturbance: TreeDisturbanceOutcome,
    /// Final packed damage (including abiotic drought/flood/freeze/heat when stronger than disturbance).
    pub final_damage: PackedDamage,
}

/// Full stand-level diagnostic report from one biophysical step.
#[derive(Clone, Debug, PartialEq)]
pub struct BiophysicalStepReport {
    pub evidence: EvidenceClass,
    pub dt_years: f64,
    pub microclimate: TopographicMicroclimate,
    pub teleconnections: TeleconnectionModifiers,
    pub hydrology: StandHydrologySummary,
    pub canopy: CanopyLightSummary,
    pub disturbances: DisturbanceSummary,
    pub opening_ba_ft2_ac: f64,
    pub closing_ba_ft2_ac: f64,
    pub opening_tpa: f64,
    pub closing_tpa: f64,
    /// Stand-level relative Reineke SDI (`SDI / species-weighted SDI_max`).
    pub relative_sdi: f64,
    /// Stand-level mean climate growth multiplier (for `FluxAxis::Climate` coupling).
    pub stand_climate_multiplier: f64,
    /// Closing standing dead snag fuel load (t/ha dry wood) carried into future wildfire steps.
    pub standing_dead_fuel_t_ha: f64,
    /// Closing downed coarse woody slash fuel load (t/ha dry wood) from windthrow & ice.
    pub downed_woody_fuel_t_ha: f64,
    /// Stand TPA-weighted mean Non-Structural Carbohydrate (NSC) carbon reserve (`[0, 1]`).
    pub mean_nsc_reserve: f64,
    /// Stand TPA-weighted mean xylem hydraulic embolism (`PLC ∈ [0, 1]`).
    pub mean_hydraulic_plc: f64,
    pub trees: Vec<BiophysicalTreeStep>,
}

/// Pure coupled biophysical stand growth engine.
#[derive(Clone, Debug)]
pub struct BiophysicalStandModel {
    member_id: MemberId,
    site: TopographicSite,
    microclimate: TopographicMicroclimate,
    custom_species: BTreeMap<SpeciesCode, SpeciesBiology>,
}

impl BiophysicalStandModel {
    /// Construct a validated biophysical stand model for `site`.
    pub fn new(site: TopographicSite) -> Result<Self, Refusal> {
        site.validate()?;
        let microclimate = compute_topographic_microclimate(&site);
        let member_id = MemberId::new(BIOPHYSICAL_CLIMATE_MEMBER_ID)
            .expect("valid static biophysical MemberId");
        Ok(Self {
            member_id,
            site,
            microclimate,
            custom_species: BTreeMap::new(),
        })
    }

    /// Register or override a species biophysical profile (e.g., regionally calibrated prior).
    pub fn with_species(mut self, bio: SpeciesBiology) -> Result<Self, Refusal> {
        bio.validate()?;
        self.custom_species.insert(bio.species, bio);
        Ok(self)
    }

    pub fn site(&self) -> &TopographicSite {
        &self.site
    }

    pub fn microclimate(&self) -> &TopographicMicroclimate {
        &self.microclimate
    }

    pub fn species_profile(&self, code: SpeciesCode) -> Result<&SpeciesBiology, Refusal> {
        if let Some(sp) = self.custom_species.get(&code) {
            return Ok(sp);
        }
        lookup_species(code).ok_or_else(|| {
            Refusal::at(
                REF_700,
                format!("growth.biophysical.unknown_species.{}", code.0),
            )
            .expect("registered REF_700")
        })
    }

    /// Evaluate one coupled biophysical growth step of duration `dt_years` (`(0, 5]`, normally `1.0`)
    /// on a slice of [`TreeRecord`]s and update `state` in place (only after validation succeeds).
    pub fn evaluate_records(
        &self,
        records: &[TreeRecord],
        state: &mut BiophysicalStandState,
        drivers: &BiophysicalYearDrivers,
        dt_years: StepYears,
    ) -> Result<BiophysicalStepReport, Refusal> {
        let dt_years = dt_years.0;
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        if !dt_years.is_finite() || dt_years <= 0.0 || dt_years > 5.0 {
            return Err(bad("growth.biophysical.engine.dt_range"));
        }
        drivers.validate()?;

        // Resolve all species profiles first so any unsupported species refuses cleanly with REF_700.
        let mut profiles: Vec<&SpeciesBiology> = Vec::with_capacity(records.len());
        let mut rec_ids = Vec::with_capacity(records.len());
        for rec in records {
            rec_ids.push(rec.rec_id);
            if rec.tpa > 0.0 {
                profiles.push(self.species_profile(SpeciesCode(rec.species))?);
            } else {
                // Zero-density placeholder: fall back to lookup or loblolly placeholder without failing.
                let fallback = lookup_species(SpeciesCode(rec.species))
                    .unwrap_or(&crate::biophysical::species::US_TIMBERLAND_SPECIES[0]);
                profiles.push(fallback);
            }
        }

        // Work on a staged copy of persistent state so any error leaves `state` unchanged.
        let mut staged_state = state.clone();
        staged_state.ensure_records(&rec_ids, 0xB10F_0001);

        // 1. Ocean-atmosphere teleconnections (Gulf Stream, AMO, ENSO, NAO, PDO).
        let tele = evaluate_teleconnections(self.site.region, &drivers.ocean)?;

        // 2. Opening stand metrics (BA, TPA, SDI, opening LAI & canopy fog capture estimate).
        let mut opening_ba = 0.0_f64;
        let mut opening_tpa = 0.0_f64;
        let mut sdi_max_weighted = 0.0_f64;
        let mut fog_capture_weighted = 0.0_f64;
        let mut approx_lai = 0.0_f64;
        for (rec, sp) in records.iter().zip(profiles.iter().copied()) {
            if rec.tpa <= 0.0 {
                continue;
            }
            let d = f64::from(rec.dbh_in);
            let tpa = f64::from(rec.tpa);
            let ba_i = K_BA * d * d * tpa;
            opening_ba += ba_i;
            opening_tpa += tpa;
            sdi_max_weighted += sp.sdi_max * ba_i;
            fog_capture_weighted += sp.fog_capture_efficiency * ba_i;
            let cr_f = (f64::from(rec.cr_pct) / 100.0).clamp(0.05, 1.0);
            approx_lai += sp.leaf_area_m2(d * IN_TO_CM, cr_f) * tpa / 4_046.856_422_4;
        }
        let stand_sdi = if opening_tpa > 0.0 && opening_ba > 0.0 {
            let qmd = det::sqrt(opening_ba / (K_BA * opening_tpa));
            opening_tpa * det::pow(qmd / 10.0, 1.605)
        } else {
            0.0
        };
        let eff_sdi_max = if opening_ba > 0.0 {
            (sdi_max_weighted / opening_ba).max(200.0)
        } else {
            450.0
        };
        let stand_fog_capture = if opening_ba > 0.0 {
            (fog_capture_weighted / opening_ba).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let relative_sdi = (stand_sdi / eff_sdi_max).clamp(0.0, 2.0);

        // 3. Coupled 12-month topographic hydrology, snowpack SWE, fog drip, drought, floods, heat, cold spells.
        let hydro = solve_stand_hydrology_with_state(
            &self.site,
            &self.microclimate,
            &drivers.climate,
            &tele,
            Lai(approx_lai),
            HydrologyOpeningState {
                soil_water_mm: staged_state.soil_water_mm,
                snowpack_swe_mm: staged_state.snowpack_swe_mm,
                stand_fog_capture,
            },
        )?;

        // 4. 3D vertical Beer–Lambert PAR & 8-sector phototropism solver.
        let light_inputs: Vec<TreeLightInput<'_>> = records
            .iter()
            .zip(profiles.iter().copied())
            .map(|(rec, sp)| TreeLightInput {
                rec_id: rec.rec_id,
                species: sp,
                dbh_in: f64::from(rec.dbh_in),
                ht_ft: f64::from(rec.ht_ft),
                tpa: f64::from(rec.tpa),
                cr_pct: rec.cr_pct,
            })
            .collect();
        let prev_photos: Vec<TreePhototropism> = records
            .iter()
            .map(|rec| staged_state.phototropism[&rec.rec_id])
            .collect();
        let canopy = solve_canopy_phototropism(
            &light_inputs,
            &prev_photos,
            &self.microclimate,
            ParMjM2Yr(hydro.annual_incident_par_mj_m2_yr),
            drivers.canopy_gap,
            StepYears(dt_years),
        )?;

        // 5. Per-tree physiology, carbon assimilation -> diameter & height growth, vigor.
        let mut phys_list = Vec::with_capacity(records.len());
        let mut vigors = Vec::with_capacity(records.len());
        let mut dds5_list = Vec::with_capacity(records.len());
        let mut ht5_list = Vec::with_capacity(records.len());
        let mut bio_inc_list = Vec::with_capacity(records.len());
        let mut clim_mult_weighted = 0.0_f64;

        // Crowding / below-ground root competition suppression as stand approaches Reineke SDI_max.
        let crowding_mod = (1.0 / (1.0 + det::pow((relative_sdi / 0.85).max(0.0), 3.0))).clamp(0.15, 1.0);

        for (idx, (rec, sp)) in records.iter().zip(profiles.iter().copied()).enumerate() {
            let phys = evaluate_species_physiology(
                sp,
                &hydro,
                &drivers.climate,
                SoilFertility(self.site.soil.fertility_rating),
            );
            phys_list.push(phys);
            if rec.tpa <= 0.0 {
                vigors.push(1.0);
                dds5_list.push(0.0);
                ht5_list.push(0.0);
                bio_inc_list.push(0.0);
                continue;
            }
            let light = &canopy.trees[idx];
            let d_in = f64::from(rec.dbh_in).max(0.2);
            let d_cm = d_in * IN_TO_CM;
            let h_ft = f64::from(rec.ht_ft).max(1.5);
            let h_m = h_ft * FT_TO_M;

            // NPP from absorbed PAR × species quantum efficiency × climate × light × hydraulic conductance × crowding × aging.
            let size_ratio = (h_m / sp.max_height_m).clamp(0.0, 0.995);
            let age_hydraulic_mod = (1.0 - 0.68 * det::pow(size_ratio, 2.6)).clamp(0.18, 1.0);
            let pre_stress = staged_state.predisposition.get(&rec.rec_id).copied().unwrap_or(0.0);
            let prev_plc = staged_state.hydraulic_plc.get(&rec.rec_id).copied().unwrap_or(0.0);
            let prev_nsc = staged_state.nsc_reserve.get(&rec.rec_id).copied().unwrap_or(0.80);
            let plc_conductance = (1.0 - 0.72 * prev_plc).clamp(0.15, 1.0);
            let nsc_buffer = (0.55 + 0.56 * prev_nsc).clamp(0.55, 1.12);
            let stress_carry = (1.0 - 0.35 * pre_stress).clamp(0.45, 1.0);

            // Gross primary production -> net wood carbon (NPP ≈ 0.47 * GPP; stem allocation adjusted by light, drought, & wind).
            // Use species Michaelis–Menten + LCP light response (`light_growth_modifier`) without
            // double-multiplying linear `crown_par_frac`, and convert quantum efficiency from g C/MJ
            // to g dry biomass/MJ (`2.0 g DM / g C`, Landsberg & Waring 1997 3-PG).
            let eff_par_mj =
                (light.absorbed_par_mj_tree_yr / light.crown_par_frac.max(0.01))
                    * light.light_growth_modifier;
            let gpp_kg =
                (eff_par_mj * (2.0 * sp.quantum_efficiency_g_per_mj) * 0.001)
                    * phys.climate_growth_modifier
                    * plc_conductance
                    * nsc_buffer
                    * crowding_mod
                    * age_hydraulic_mod
                    * stress_carry
                    * sp.growth_rate_index;
            let npp_kg = (0.47 * gpp_kg).max(0.0);

            // Dynamic root:shoot & shade-avoidance partitioning:
            // - Under drought, trees shift carbon to fine roots (reducing above-ground stem share);
            // - Under wind exposure (thigmomorphogenesis), trees shift height growth into radial buttress taper!
            let shade_factor = (1.0 - light.crown_par_frac.min(1.0)).clamp(0.0, 1.0);
            let drought_root_shift = (1.0 - 0.18 * (hydro.drought_severity - 0.30).max(0.0)).clamp(0.82, 1.0);
            let stem_alloc = (sp.stem_allocation_base
                * (0.85 + 0.25 * light.crown_par_frac.min(1.0))
                * drought_root_shift)
                .clamp(0.22, 0.68);
            let stem_bio_inc_kg = npp_kg * stem_alloc;
            bio_inc_list.push(stem_bio_inc_kg);

            // Convert annual stem wood biomass increment (kg) into outside-bark diameter & height increments
            // via cylindrical/paraboloid wood volume identity: V = 0.44 * (pi/4) * D^2 * H.
            let vol_inc_m3 = stem_bio_inc_kg / sp.wood_density_kg_m3;
            let stem_d_m = d_cm * 0.01;
            let curr_vol_m3 = (0.44 * (PI / 4.0) * stem_d_m * stem_d_m * h_m).max(0.0005);

            // Partition fractional volume gain `dV/V = 2*dD/D + dH/H` between height and diameter:
            // young or shaded trees allocate more to height; wind-exposed stems shift into radial taper!
            let ht_headroom = (1.0 - size_ratio).clamp(0.02, 1.0);
            let ht_share = (((0.22 + 0.30 * ht_headroom)
                * (1.0 + 0.45 * shade_factor * (sp.shade_height_priority - 1.0)))
                / light.thigmomorphogenesis_radial_boost)
                .clamp(0.08, 0.65);
            let rel_vol_inc = (vol_inc_m3 / curr_vol_m3).clamp(0.0, 1.6);

            let ann_dh_m = (h_m * ht_share * rel_vol_inc * ht_headroom)
                .clamp(0.0, 2.2 * sp.growth_rate_index);
            let ann_dd_m = (0.5 * stem_d_m * (1.0 - ht_share) * rel_vol_inc)
                .clamp(0.0, 0.045 * sp.growth_rate_index);

            let ann_dd_in = ann_dd_m * 100.0 * CM_TO_IN;
            let ann_dh_ft = ann_dh_m * M_TO_FT;

            // Convert annual outside-bark diameter growth into 5-year equivalent inside-bark DDS_5
            // so `FiveYearTerms` and `projection::inside_bark_increment` reproduce `ann_dd_in` exactly!
            // With `DG_5 = 5 * ann_dd_in * bark_ratio`, `DDS_5 = (DIB + DG_5)^2 - DIB^2 = DG_5 * (2*DIB + DG_5)`.
            let dib_in = d_in * sp.bark_ratio;
            let dg5_ib = 5.0 * ann_dd_in * sp.bark_ratio;
            let dds5_in2 = (dg5_ib * (2.0 * dib_in + dg5_ib)).max(0.0);
            let ht5_ft = (5.0 * ann_dh_ft).max(0.0);

            // Radial growth vigor index (`1.0` = healthy vigorous growth, `< 0.4` = suppressed/stressed -> SPB target!).
            let vigor = (phys.climate_growth_modifier
                * light.light_growth_modifier
                * crowding_mod
                * stress_carry)
                .clamp(0.05, 1.40);
            vigors.push(vigor);
            dds5_list.push(dds5_in2);
            ht5_list.push(ht5_ft);
            clim_mult_weighted += phys.climate_growth_modifier * f64::from(rec.tpa);
        }

        // 6. Coupled multi-hazard disturbances with live dead-fuel & beetle-wave cascade feedbacks!
        // Prior beetle snags & hurricane windthrow slash amplify wildfire intensity; prior windthrown
        // pine phloem & fire-scorched pines amplify next-year bark beetle waves!
        let mut effective_dist = drivers.disturbance;
        let dead_fuel_boost = (staged_state.standing_dead_fuel_t_ha / 55.0).min(1.40)
            + (staged_state.downed_woody_fuel_t_ha / 45.0).min(1.20);
        if effective_dist.fire.burned && dead_fuel_boost > 0.0 {
            effective_dist.fire.fuel_load_multiplier =
                (effective_dist.fire.fuel_load_multiplier * (1.0 + dead_fuel_boost)).clamp(0.05, 5.0);
        }
        if staged_state.beetle_wave_carryover > 0.01 {
            effective_dist.pests.spb_neighbor_contagion =
                (effective_dist.pests.spb_neighbor_contagion + 0.65 * staged_state.beetle_wave_carryover)
                    .clamp(0.0, 5.0);
            effective_dist.pests.mpb_regional_pressure =
                (effective_dist.pests.mpb_regional_pressure + 0.55 * staged_state.beetle_wave_carryover)
                    .clamp(0.0, 5.0);
        }

        let dist_inputs: Vec<TreeDisturbanceInput<'_>> = records
            .iter()
            .zip(profiles.iter().copied())
            .enumerate()
            .map(|(i, (rec, sp))| {
                let base_pre = staged_state
                    .predisposition
                    .get(&rec.rec_id)
                    .copied()
                    .unwrap_or(0.0);
                let plc = staged_state
                    .hydraulic_plc
                    .get(&rec.rec_id)
                    .copied()
                    .unwrap_or(0.0);
                let nsc = staged_state
                    .nsc_reserve
                    .get(&rec.rec_id)
                    .copied()
                    .unwrap_or(0.80);
                // Xylem embolism and low carbohydrate reserves directly weaken pine resin defenses!
                let eff_pre = (base_pre + 0.40 * plc + 0.30 * (0.80 - nsc).max(0.0)).clamp(0.0, 1.0);
                TreeDisturbanceInput {
                    rec_id: rec.rec_id,
                    species: sp,
                    dbh_in: f64::from(rec.dbh_in),
                    ht_ft: f64::from(rec.ht_ft),
                    tpa: f64::from(rec.tpa),
                    cr_pct: canopy.trees[i].updated_cr_pct,
                    phototropism: canopy.trees[i].phototropism,
                    growth_vigor: vigors[i],
                    prior_predisposition: eff_pre,
                }
            })
            .collect();
        let disturbances = evaluate_disturbances(
            &dist_inputs,
            &self.site,
            &self.microclimate,
            &hydro,
            &tele,
            &effective_dist,
        )?;

        // 7. Combine background, self-thinning, shade-starvation, carbon-starvation, hydraulic-failure,
        // abiotic stress, and disturbance mortality; evolve persistent NSC, PLC, fuel, and pest state.
        let mut tree_steps = Vec::with_capacity(records.len());
        let mut closing_ba = 0.0_f64;
        let mut closing_tpa = 0.0_f64;
        let mut nsc_weighted_sum = 0.0_f64;
        let mut plc_weighted_sum = 0.0_f64;

        for (i, (rec, sp)) in records.iter().zip(profiles.iter().copied()).enumerate() {
            let light = canopy.trees[i];
            let phys = phys_list[i];
            let dist = disturbances.trees[i];
            let opening_d = f64::from(rec.dbh_in);
            let opening_h = f64::from(rec.ht_ft);
            let open_tpa = f64::from(rec.tpa);

            if open_tpa <= 0.0 {
                tree_steps.push(BiophysicalTreeStep {
                    rec_id: rec.rec_id,
                    species: SpeciesCode(rec.species),
                    opening_dbh_in: opening_d,
                    closing_dbh_in: opening_d,
                    opening_ht_ft: opening_h,
                    closing_ht_ft: opening_h,
                    opening_tpa: 0.0,
                    closing_tpa: 0.0,
                    opening_cr_pct: rec.cr_pct,
                    closing_cr_pct: rec.cr_pct,
                    five_year_dds_in2: 0.0,
                    five_year_ht_inc_ft: 0.0,
                    annual_mortality_prob: 0.0,
                    stem_biomass_inc_kg: 0.0,
                    nsc_reserve: 0.0,
                    hydraulic_plc: 1.0,
                    foliage_health: 0.0,
                    crown_par_frac: 0.0,
                    foraging_light_gain: 0.0,
                    phototropism: light.phototropism,
                    physiology: phys,
                    disturbance: dist,
                    final_damage: PackedDamage::pack(HAZARD_NONE, 0, 0),
                });
                continue;
            }

            // Evolve per-tree xylem hydraulic conductivity loss (PLC) and NSC carbon store!
            let prev_plc = staged_state.hydraulic_plc.get(&rec.rec_id).copied().unwrap_or(0.0);
            let prev_nsc = staged_state.nsc_reserve.get(&rec.rec_id).copied().unwrap_or(0.80);
            let freeze_plc = 0.55 * (1.0 - det::exp(-phys.freeze_mortality_hazard));
            let acute_plc = phys.hydraulic_plc_increment.max(freeze_plc);
            // New annual sapwood rings gradually restore hydraulic conductivity in vigorous trees.
            let xylem_repair = (0.38 * vigors[i] * dt_years).clamp(0.02, 0.72);
            let next_plc = (prev_plc * (1.0 - xylem_repair)).max(acute_plc).clamp(0.0, 0.99);

            let plc_cond = (1.0 - 0.72 * next_plc).clamp(0.15, 1.0);
            let c_supply = phys.climate_growth_modifier * light.light_growth_modifier * plc_cond;
            let c_demand = 0.24
                + 0.14 * hydro.drought_severity
                + 0.30 * (f64::from(dist.crown_loss_pct) / 80.0);
            let next_nsc = (prev_nsc + 0.38 * (c_supply - c_demand) * dt_years).clamp(0.02, 1.0);

            // Hydraulic failure (> 78% xylem cavitation) and carbon starvation (NSC < 20%) hazards!
            let hydraulic_failure_hazard = if next_plc > 0.78 {
                let ex = (next_plc - 0.78) / 0.22;
                0.85 * ex * ex
            } else {
                0.0
            };
            let carbon_starvation_hazard = if next_nsc < 0.20 {
                let ex = (0.20 - next_nsc) / 0.20;
                0.90 * ex * ex
            } else {
                0.0
            };

            // Background longevity mortality (`~1.5 / longevity` baseline + senescence above 75% max size).
            let h_ratio = (opening_h * FT_TO_M / sp.max_height_m).clamp(0.0, 1.2);
            let bg_hazard = (1.6 / sp.longevity_years) * (1.0 + 3.0 * det::pow(h_ratio, 4.0));

            // Reineke self-thinning competition hazard accelerates sharply above relative SDI > 0.55.
            let comp_hazard = if relative_sdi > 0.55 {
                0.08 * det::pow((relative_sdi - 0.55) / 0.45, 2.4) * (1.35 - 0.7 * light.crown_par_frac.min(1.0))
            } else {
                0.0
            };

            // Carbon starvation / shade-suppression hazard when crown PAR falls below species light response.
            let shade_hazard = if light.light_growth_modifier < 0.25 {
                let deficit = (0.25 - light.light_growth_modifier) / 0.25;
                0.28 * deficit * deficit * (1.25 - 0.75 * sp.shade_tolerance)
            } else {
                0.0
            };

            let abiotic_hazard = phys.drought_mortality_hazard
                + phys.flood_mortality_hazard
                + phys.freeze_mortality_hazard
                + phys.heat_mortality_hazard
                + hydraulic_failure_hazard
                + carbon_starvation_hazard;
            let continuous_hazard = (bg_hazard + comp_hazard + shade_hazard + abiotic_hazard).max(0.0);
            let continuous_surv = det::exp(-continuous_hazard * dt_years);

            // Combine continuous biological/abiotic survival with episodic multi-hazard disturbance survival.
            let dist_surv = det::pow((1.0 - dist.combined_mortality_prob).clamp(0.001, 1.0), dt_years);
            let total_surv = (continuous_surv * dist_surv).clamp(0.0, 1.0);
            let annual_mortality_prob = (1.0 - total_surv).clamp(0.0, 0.999);

            // Apply diameter & height increment over `dt_years` (exact ADR-GROW-07 partial-cycle scaling).
            let tau = dt_years / 5.0;
            let dib = opening_d * sp.bark_ratio;
            let dg5 = if dds5_list[i] > 0.0 {
                dds5_list[i] / (det::sqrt(dib * dib + dds5_list[i]) + dib)
            } else {
                0.0
            };
            let closing_d = (opening_d + tau * dg5 / sp.bark_ratio)
                .min(opening_d.max(sp.max_dbh_cm * CM_TO_IN));
            let closing_h = (opening_h + tau * ht5_list[i])
                .min(opening_h.max(sp.max_height_m * M_TO_FT));
            let closing_t = open_tpa * total_surv;
            let closing_cr = light.updated_cr_pct.saturating_sub(dist.crown_loss_pct).max(8);

            // Determine dominant damage tag including abiotic stress when disturbance was quiet.
            let mut final_damage = dist.packed_damage;
            let abiotic_peaks: [(u8, f64); 4] = [
                (HAZARD_DROUGHT, phys.drought_mortality_hazard + hydraulic_failure_hazard),
                (HAZARD_FLOOD_ANOXIA, phys.flood_mortality_hazard),
                (HAZARD_FREEZE_EMBOLISM, phys.freeze_mortality_hazard),
                (HAZARD_HEATWAVE, phys.heat_mortality_hazard),
            ];
            let mut best_ab_code = HAZARD_NONE;
            let mut best_ab_val = 0.0_f64;
            for (c, v) in abiotic_peaks {
                if v > best_ab_val {
                    best_ab_val = v;
                    best_ab_code = c;
                }
            }
            let ab_prob = 1.0 - det::exp(-best_ab_val);
            if ab_prob > (f64::from(final_damage.severity()) / 255.0) && ab_prob >= 0.03 {
                let sev = (ab_prob * 255.0).round().clamp(1.0, 255.0) as u8;
                final_damage = PackedDamage::pack(best_ab_code, sev, 0);
            }

            // Compute visual foliage health `[0, 1]` for photorealistic rendering:
            // `1.0` = healthy deep green; drops with SPB/MPB/HWA attack, fire scorch,
            // drought cavitation, low NSC, flood chlorosis, or severe defoliation!
            let foliage_health = (1.0
                - 0.85 * dist.spb_kill_prob
                - 0.85 * dist.mpb_kill_prob
                - 0.80 * dist.hwa_kill_prob
                - 0.75 * dist.fire_kill_prob
                - 0.55 * (f64::from(dist.crown_loss_pct) / 80.0)
                - 0.40 * (1.0 - phys.drought_modifier)
                - 0.35 * next_plc
                - 0.25 * (0.50 - next_nsc).max(0.0)
                - 0.45 * (1.0 - phys.flood_growth_modifier))
                .clamp(0.05, 1.0);

            closing_ba += K_BA * closing_d * closing_d * closing_t;
            closing_tpa += closing_t;
            nsc_weighted_sum += next_nsc * closing_t;
            plc_weighted_sum += next_plc * closing_t;

            staged_state.phototropism.insert(rec.rec_id, light.phototropism);
            staged_state.predisposition.insert(rec.rec_id, dist.next_predisposition);
            staged_state.nsc_reserve.insert(rec.rec_id, next_nsc);
            staged_state.hydraulic_plc.insert(rec.rec_id, next_plc);

            tree_steps.push(BiophysicalTreeStep {
                rec_id: rec.rec_id,
                species: SpeciesCode(rec.species),
                opening_dbh_in: opening_d,
                closing_dbh_in: closing_d,
                opening_ht_ft: opening_h,
                closing_ht_ft: closing_h,
                opening_tpa: open_tpa,
                closing_tpa: closing_t,
                opening_cr_pct: rec.cr_pct,
                closing_cr_pct: closing_cr,
                five_year_dds_in2: dds5_list[i],
                five_year_ht_inc_ft: ht5_list[i],
                annual_mortality_prob,
                stem_biomass_inc_kg: bio_inc_list[i],
                nsc_reserve: next_nsc,
                hydraulic_plc: next_plc,
                foliage_health,
                crown_par_frac: light.crown_par_frac,
                foraging_light_gain: light.foraging_light_gain,
                phototropism: light.phototropism,
                physiology: phys,
                disturbance: dist,
                final_damage,
            });
        }

        // Update stand-level multi-year fuel & pest wave memory (wildfire consumes surface/snag fuel!).
        let burn_consume = if effective_dist.fire.burned { 0.65 } else { 0.0 };
        let snag_decay = (0.10 * dt_years).clamp(0.0, 0.5);
        let slash_decay = (0.15 * dt_years).clamp(0.0, 0.6);
        staged_state.standing_dead_fuel_t_ha = (staged_state.standing_dead_fuel_t_ha
            * (1.0 - burn_consume)
            * (1.0 - snag_decay)
            + disturbances.added_standing_dead_fuel_t_ha)
            .clamp(0.0, 260.0);
        staged_state.downed_woody_fuel_t_ha = (staged_state.downed_woody_fuel_t_ha
            * (1.0 - burn_consume * 0.85)
            * (1.0 - slash_decay)
            + disturbances.added_downed_woody_fuel_t_ha)
            .clamp(0.0, 260.0);
        // Storm-felled pine phloem & scorched hosts build next-year bark beetle wave momentum
        // (suppressed if an extreme winter freeze killed the overwintering brood!).
        let beetle_thermal_gate = disturbances
            .spb_winter_survival
            .max(disturbances.mpb_winter_survival);
        staged_state.beetle_wave_carryover = ((staged_state.beetle_wave_carryover * 0.52
            + 0.55 * disturbances.windthrow_beetle_breeding_pulse
            + 0.40 * disturbances.fire_scorch_beetle_attractant)
            * beetle_thermal_gate)
            .clamp(0.0, 2.0);

        staged_state.soil_water_mm = hydro.closing_soil_water_mm;
        staged_state.snowpack_swe_mm = hydro.closing_snowpack_swe_mm;
        staged_state.elapsed_years = staged_state.elapsed_years.saturating_add(1);
        let standing_dead_fuel_t_ha = staged_state.standing_dead_fuel_t_ha;
        let downed_woody_fuel_t_ha = staged_state.downed_woody_fuel_t_ha;
        *state = staged_state;

        let stand_climate_multiplier = if opening_tpa > 0.0 {
            (clim_mult_weighted / opening_tpa).clamp(0.0, 2.0)
        } else {
            1.0
        };
        let mean_nsc_reserve = if closing_tpa > 0.0 {
            (nsc_weighted_sum / closing_tpa).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let mean_hydraulic_plc = if closing_tpa > 0.0 {
            (plc_weighted_sum / closing_tpa).clamp(0.0, 1.0)
        } else {
            0.0
        };

        Ok(BiophysicalStepReport {
            evidence: EvidenceClass::Assumed,
            dt_years,
            microclimate: self.microclimate,
            teleconnections: tele,
            hydrology: hydro,
            canopy,
            disturbances,
            opening_ba_ft2_ac: opening_ba,
            closing_ba_ft2_ac: closing_ba,
            opening_tpa,
            closing_tpa,
            relative_sdi,
            stand_climate_multiplier,
            standing_dead_fuel_t_ha,
            downed_woody_fuel_t_ha,
            mean_nsc_reserve,
            mean_hydraulic_plc,
            trees: tree_steps,
        })
    }

    /// Deterministically spawn natural post-disturbance & canopy-gap regeneration cohorts
    /// (serotinous post-fire seedlings, root/stump resprouts, and sunlit gap recruits) into
    /// `records` and `state`, bounded by `max_cohorts`.
    pub fn spawn_regeneration_cohorts(
        &self,
        records: &mut Vec<TreeRecord>,
        state: &mut BiophysicalStandState,
        report: &BiophysicalStepReport,
        max_cohorts: usize,
    ) -> Vec<TreeRecord> {
        let mut spawned = Vec::new();
        if records.len() >= max_cohorts {
            return spawned;
        }
        let mut candidate_species: Vec<(u16, f32, f32, f32, u8)> = Vec::new();

        // 1. Serotinous post-fire cone rain (lodgepole pine / jack pine)!
        if report.disturbances.post_fire_serotiny_pulse >= 0.08 {
            for t in &report.trees {
                if let Ok(sp) = self.species_profile(t.species)
                    && sp.fire_regen == FireRegenStrategy::SerotinousConeBank
                {
                    let pulse = report.disturbances.post_fire_serotiny_pulse as f32;
                    candidate_species.push((sp.species.0, 1.4, 9.5, (14.0 * pulse).clamp(4.0, 24.0), 78));
                    break;
                }
            }
        }

        // 2. Vigorous post-fire / windthrow basal & root-sucker resprouts (aspen, redwood, oaks, sweetgum)!
        if report.disturbances.post_fire_resprout_pulse >= 0.08 {
            for t in &report.trees {
                if let Ok(sp) = self.species_profile(t.species)
                    && sp.fire_regen == FireRegenStrategy::Resprouter
                {
                    let pulse = report.disturbances.post_fire_resprout_pulse as f32;
                    candidate_species.push((sp.species.0, 1.6, 12.5, (12.0 * pulse).clamp(4.0, 20.0), 74));
                    break;
                }
            }
        }

        // 3. Sunlit canopy-gap natural recruitment when disturbance opens the stand!
        if report.canopy.understory_par_frac >= 0.22 && report.closing_ba_ft2_ac < 130.0 {
            for sp in crate::biophysical::species::species_in_region(self.site.region) {
                if report.canopy.understory_par_frac >= 0.35 || sp.shade_tolerance >= 0.65 {
                    let already = candidate_species.iter().any(|c| c.0 == sp.species.0);
                    if !already {
                        candidate_species.push((sp.species.0, 1.5, 10.5, 8.0, 72));
                        if candidate_species.len() >= 3 {
                            break;
                        }
                    }
                }
            }
        }

        let year_word = state.elapsed_years;
        for (k, (spcd, dbh, ht, tpa, cr)) in candidate_species.into_iter().enumerate() {
            if records.len() >= max_cohorts {
                break;
            }
            let rec_id = state.next_rec_id;
            state.next_rec_id = state.next_rec_id.saturating_add(1);
            let blk = philox4x32_10(
                [rec_id, year_word, k as u32, 0x5245_474E],
                [0xC0DE, 0x7EED],
            );
            let ux = f64::from(blk[0]) / f64::from(u32::MAX);
            let uy = f64::from(blk[1]) / f64::from(u32::MAX);
            // Place sapling inside the plot's sunlit gap zone `[-18, +18] m`.
            let x_m = -18.0 + 36.0 * ux;
            let y_m = -18.0 + 36.0 * uy;

            let rec = TreeRecord {
                rec_id,
                species: spcd,
                origin: PackedOrigin::new(TreeOrigin::Natural, 0).expect("valid natural origin"),
                dbh_in: dbh,
                ht_ft: ht,
                tpa,
                cr_pct: cr,
                defect: 0,
                damage: 0,
            };
            state
                .phototropism
                .insert(rec_id, TreePhototropism::upright(PlotM(x_m), PlotM(y_m)));
            state.predisposition.insert(rec_id, 0.0);
            state.nsc_reserve.insert(rec_id, 0.74);
            state.hydraulic_plc.insert(rec_id, 0.0);
            records.push(rec);
            spawned.push(rec);
        }
        spawned
    }

    /// Bind biophysical step outputs directly into `fforest-growth`'s native [`BoundFiveYearTerms`]
    /// so the biophysical engine drives `projection::advance` and `cycle::advance_cycle_batch`!
    pub fn bind_five_year_terms(
        &self,
        slab: &WorldTreeSlab,
        context: &StepContext,
        state: &mut BiophysicalStandState,
        drivers: &BiophysicalYearDrivers,
    ) -> Result<(BoundFiveYearTerms, BiophysicalStepReport), Refusal> {
        let stand = slab
            .stand(&context.list)
            .ok_or_else(|| Refusal::at(REF_218, "growth.biophysical.bind.unknown_stand").expect("218"))?;
        let records: Vec<TreeRecord> = stand.records().collect();
        let report = self.evaluate_records(&records, state, drivers, StepYears(1.0))?;

        let mut rows = Vec::with_capacity(report.trees.len());
        for t in &report.trees {
            let sp = self
                .species_profile(t.species)
                .unwrap_or(&crate::biophysical::species::US_TIMBERLAND_SPECIES[0]);
            // Convert annual survival `(1 - p_1)` into equivalent 5-year probability `p_5 = 1 - (1 - p_1)^5`
            // so `BoundFiveYearTerms::project(..., years = 1)` recovers `p_1` exactly under ADR-GROW-07!
            let p5 = (1.0 - det::pow((1.0 - t.annual_mortality_prob).clamp(0.0, 1.0), 5.0))
                .clamp(0.0, 1.0);
            rows.push(FiveYearTerms {
                rec_id: t.rec_id,
                dds_in2: t.five_year_dds_in2 as f32,
                bark_ratio: sp.bark_ratio as f32,
                height_increment_ft: t.five_year_ht_inc_ft as f32,
                mortality_probability: p5,
            });
        }

        let bound = BoundFiveYearTerms::bind(
            slab,
            context.clone(),
            self.member_id.clone(),
            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements),
            rows,
        )
        .map_err(|e: ProjectionError| {
            Refusal::at(REF_218, format!("growth.biophysical.bind.{e:?}")).expect("218")
        })?;
        Ok((bound, report))
    }

    /// Execute one coupled biophysical step directly on a [`StandViewMut`], updating `dbh_in`,
    /// `ht_ft`, `tpa`, `cr_pct`, and `damage` (`PackedDamage`), and returning an exact
    /// conservation-closing [`StepWitness`] (`INV-GROW-2`) plus the detailed [`BiophysicalStepReport`].
    pub fn step_stand_view(
        &self,
        view: &mut StandViewMut<'_>,
        state: &mut BiophysicalStandState,
        drivers: &BiophysicalYearDrivers,
        dt: Period,
    ) -> Result<(StepWitness, BiophysicalStepReport), Refusal> {
        let n = view.rec_id.len();
        let mut records = Vec::with_capacity(n);
        for i in 0..n {
            records.push(TreeRecord {
                rec_id: view.rec_id[i],
                species: view.species[i].0,
                origin: view.origin[i],
                dbh_in: view.dbh_in[i],
                ht_ft: view.ht_ft[i],
                tpa: view.tpa[i],
                cr_pct: view.cr_pct[i],
                defect: view.defect[i].0,
                damage: view.damage[i].0,
            });
        }
        let report =
            self.evaluate_records(&records, state, drivers, StepYears(f64::from(dt.years)))?;

        // Track basal-area-proxy product slot 0 conservation exactly (`closing = opening + accretion - mortality`).
        let mut opening_ba = 0.0_f64;
        let mut accretion_ba = 0.0_f64;
        let mut mortality_ba = 0.0_f64;
        let mut closing_ba = 0.0_f64;

        for (i, t) in report.trees.iter().enumerate() {
            let d0 = f64::from(view.dbh_in[i]);
            let t0 = f64::from(view.tpa[i]);
            let d1 = t.closing_dbh_in;
            let t1 = t.closing_tpa;

            let open_i = K_BA * d0 * d0 * t0;
            let grown_i = K_BA * d1 * d1 * t0;
            let acc_i = (grown_i - open_i).max(0.0);
            let close_i = K_BA * d1 * d1 * t1;
            let mort_i = (grown_i - close_i).max(0.0);

            opening_ba += open_i;
            accretion_ba += acc_i;
            mortality_ba += mort_i;
            closing_ba += close_i;

            view.dbh_in[i] = t.closing_dbh_in as f32;
            view.ht_ft[i] = t.closing_ht_ft as f32;
            view.tpa[i] = t.closing_tpa as f32;
            view.cr_pct[i] = t.closing_cr_pct;
            view.damage[i] = t.final_damage;
        }

        let witness = StepWitness {
            opening: ProductVec([opening_ba, 0.0, 0.0, 0.0, 0.0, 0.0]),
            accretion: ProductVec([accretion_ba, 0.0, 0.0, 0.0, 0.0, 0.0]),
            mortality: ProductVec([mortality_ba, 0.0, 0.0, 0.0, 0.0, 0.0]),
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec([closing_ba, 0.0, 0.0, 0.0, 0.0, 0.0]),
        };
        Ok((witness, report))
    }
}

/// `GrowthModel` (`FluxAxis::Climate`) adapter wrapping [`BiophysicalStandModel`] so the full
/// topographic + hydrologic + Gulf Stream/teleconnection climate multiplier plugs cleanly into
/// `families::step_selection` and `DdsChain`, honoring `StepOverride::neutralize` bit-identically!
#[derive(Clone, Debug)]
pub struct BiophysicalClimateMember {
    model: BiophysicalStandModel,
    drivers: BiophysicalYearDrivers,
    reference_multiplier: f64,
}

impl BiophysicalClimateMember {
    /// Create a normalized `FluxAxis::Climate` member whose multiplier equals `1.0` under the
    /// baseline normal year for `site.region` (matching Landsberg–Waring calibration normalization).
    pub fn new(site: TopographicSite, drivers: BiophysicalYearDrivers) -> Result<Self, Refusal> {
        drivers.validate()?;
        let model = BiophysicalStandModel::new(site.clone())?;
        let base_climate = AnnualClimateForcing::regional_baseline(site.region);
        let base_hydro = solve_stand_hydrology(
            &site,
            model.microclimate(),
            &base_climate,
            &TeleconnectionModifiers::NEUTRAL,
            Lai(3.5),
            SoilWaterMm(0.75 * site.soil.awc_mm),
        )?;
        let ref_sp = crate::biophysical::species::species_in_region(site.region)
            .into_iter()
            .next()
            .unwrap_or(&crate::biophysical::species::US_TIMBERLAND_SPECIES[0]);
        let ref_phys = evaluate_species_physiology(
            ref_sp,
            &base_hydro,
            &base_climate,
            SoilFertility(site.soil.fertility_rating),
        );
        let reference_multiplier = ref_phys.climate_growth_modifier.max(0.05);
        Ok(Self {
            model,
            drivers,
            reference_multiplier,
        })
    }

    pub fn axis_member(validity: GrowthValidity, card: fforest_core::ids::CardRef) -> AxisMember {
        AxisMember {
            axis: FluxAxis::Climate,
            id: MemberId::new(BIOPHYSICAL_CLIMATE_MEMBER_ID).expect("valid static MemberId"),
            form: FormLineage::ProcessPhysiology,
            data: DataLineage::None,
            validity,
            card,
            evidence: EvidenceClass::Assumed,
            reads_site_index: false,
            reads_eco_unit: false,
        }
    }
}

impl GrowthModel for BiophysicalClimateMember {
    fn step(
        &self,
        _ctl: &KernelCtl<'_>,
        _s: &mut StandViewMut<'_>,
        _w: &WorldDraw,
        _ov: &StepOverride,
        _env: &EnvPeriod,
        _dt: Period,
    ) -> Result<StepWitness, StepRefusal> {
        Ok(StepWitness {
            opening: ProductVec::ZERO,
            accretion: ProductVec::ZERO,
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec::ZERO,
        })
    }

    fn partial_cycle(&self) -> Option<PartialCycleLaw> {
        Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
    }

    fn climate_multiplier(
        &self,
        _ctl: &KernelCtl<'_>,
        s: &StandViewMut<'_>,
        _w: &WorldDraw,
        ov: &StepOverride,
        _env: &EnvPeriod,
        dt: Period,
    ) -> Option<Result<f64, Refusal>> {
        if ov.neutralize == Some(FluxAxis::Climate) {
            return Some(Ok(1.0));
        }
        let n = s.rec_id.len();
        let mut records = Vec::with_capacity(n);
        for i in 0..n {
            records.push(TreeRecord {
                rec_id: s.rec_id[i],
                species: s.species[i].0,
                origin: s.origin[i],
                dbh_in: s.dbh_in[i],
                ht_ft: s.ht_ft[i],
                tpa: s.tpa[i],
                cr_pct: s.cr_pct[i],
                defect: s.defect[i].0,
                damage: s.damage[i].0,
            });
        }
        let mut state = BiophysicalStandState::initialize_for_records(s.rec_id, self.model.site(), 1);
        match self
            .model
            .evaluate_records(&records, &mut state, &self.drivers, StepYears(f64::from(dt.years)))
        {
            Ok(report) => Some(Ok(
                (report.stand_climate_multiplier / self.reference_multiplier).clamp(0.05, 2.5),
            )),
            Err(r) => Some(Err(r)),
        }
    }
}

// -----------------------------------------------------------------------------
// Canonical 3D Photorealistic Visualization Export (`BiophysicalRenderFrame`)
// -----------------------------------------------------------------------------

/// Per-tree 3D photorealistic rendering snapshot exported directly from core simulation state.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeRenderSnapshot {
    pub rec_id: u32,
    pub species: u16,
    pub crown_form: u8,
    pub x_m: f64,
    pub y_m: f64,
    pub dbh_m: f64,
    pub height_m: f64,
    pub live_crown_frac: f64,
    pub crown_radius_m: f64,
    pub stem_lean_rad: f64,
    pub stem_lean_azimuth_rad: f64,
    pub crown_offset_x_m: f64,
    pub crown_offset_y_m: f64,
    pub sector_reach_ratio: [f64; 8],
    pub compression_wood_frac: f64,
    pub crown_par_frac: f64,
    pub nsc_reserve: f64,
    pub hydraulic_plc: f64,
    pub foliage_health: f64,
    pub damage_hazard: u8,
    pub damage_severity: u8,
    pub surviving_tpa: f64,
}

/// Complete stand + atmosphere + topography + hazard frame emitted by the core biophysical engine
/// for photorealistic WebGL/Three.js rendering.
#[derive(Clone, Debug, PartialEq)]
pub struct BiophysicalRenderFrame {
    pub year_index: u32,
    pub region: String,
    pub latitude_deg: f64,
    pub elevation_m: f64,
    pub slope_ratio: f64,
    pub aspect_deg: f64,
    pub twi: f64,
    pub soil_moisture_mean: f64,
    pub drought_severity: f64,
    pub growing_flood_days: f64,
    pub peak_snowpack_swe_mm: f64,
    pub annual_fog_drip_mm: f64,
    pub effective_gust_m_s: f64,
    pub wind_from_azimuth_deg: f64,
    pub ice_radial_mm: f64,
    pub fire_intensity_kw_m: f64,
    pub fire_scorch_height_m: f64,
    pub standing_dead_fuel_t_ha: f64,
    pub downed_woody_fuel_t_ha: f64,
    pub spb_stand_hazard: f64,
    pub spb_winter_survival: f64,
    pub hwa_winter_survival: f64,
    pub effective_abs_tmin_c: f64,
    pub effective_abs_tmax_c: f64,
    pub gulf_stream_sst_anom_c: f64,
    pub nao_index: f64,
    pub enso_oni_c: f64,
    pub stand_lai: f64,
    pub understory_par_frac: f64,
    pub mean_stem_lean_deg: f64,
    pub mean_nsc_reserve: f64,
    pub mean_hydraulic_plc: f64,
    pub closing_ba_ft2_ac: f64,
    pub trees: Vec<TreeRenderSnapshot>,
}

impl BiophysicalRenderFrame {
    /// Build a photorealistic render frame directly from one [`BiophysicalStandModel`] step report.
    pub fn from_step(
        year_index: u32,
        site: &TopographicSite,
        drivers: &BiophysicalYearDrivers,
        report: &BiophysicalStepReport,
    ) -> Self {
        let soil_moisture_mean =
            report.hydrology.monthly_rel_soil_water.iter().sum::<f64>() / 12.0;
        let trees = report
            .trees
            .iter()
            .map(|t| {
                let sp = lookup_species(t.species)
                    .unwrap_or(&crate::biophysical::species::US_TIMBERLAND_SPECIES[0]);
                let cr_f = f64::from(t.closing_cr_pct) / 100.0;
                TreeRenderSnapshot {
                    rec_id: t.rec_id,
                    species: t.species.0,
                    crown_form: sp.crown_form.code(),
                    x_m: t.phototropism.x_m,
                    y_m: t.phototropism.y_m,
                    dbh_m: t.closing_dbh_in * IN_TO_CM * 0.01,
                    height_m: t.closing_ht_ft * FT_TO_M,
                    live_crown_frac: cr_f,
                    crown_radius_m: sp.crown_radius_m(t.closing_dbh_in * IN_TO_CM, cr_f),
                    stem_lean_rad: t.phototropism.stem_lean_rad,
                    stem_lean_azimuth_rad: t.phototropism.stem_lean_azimuth_rad,
                    crown_offset_x_m: t.phototropism.crown_offset_x_m,
                    crown_offset_y_m: t.phototropism.crown_offset_y_m,
                    sector_reach_ratio: t.phototropism.sector_reach_ratio,
                    compression_wood_frac: t.phototropism.compression_wood_frac,
                    crown_par_frac: t.crown_par_frac,
                    nsc_reserve: t.nsc_reserve,
                    hydraulic_plc: t.hydraulic_plc,
                    foliage_health: t.foliage_health,
                    damage_hazard: t.final_damage.hazard(),
                    damage_severity: t.final_damage.severity(),
                    surviving_tpa: t.closing_tpa,
                }
            })
            .collect();

        Self {
            year_index,
            region: site.region.slug().to_owned(),
            latitude_deg: site.latitude_deg,
            elevation_m: site.elevation_m,
            slope_ratio: site.slope_ratio,
            aspect_deg: site.aspect_deg.unwrap_or(180.0),
            twi: site.twi,
            soil_moisture_mean,
            drought_severity: report.hydrology.drought_severity,
            growing_flood_days: report.hydrology.growing_season_flood_days,
            peak_snowpack_swe_mm: report.hydrology.peak_snowpack_swe_mm,
            annual_fog_drip_mm: report.hydrology.annual_fog_drip_mm,
            effective_gust_m_s: report.disturbances.effective_gust_m_s,
            wind_from_azimuth_deg: drivers.disturbance.storm.wind_from_azimuth_deg,
            ice_radial_mm: drivers.disturbance.storm.ice_radial_mm,
            fire_intensity_kw_m: report.disturbances.effective_fireline_intensity_kw_m,
            fire_scorch_height_m: report.disturbances.fire_scorch_height_m,
            standing_dead_fuel_t_ha: report.standing_dead_fuel_t_ha,
            downed_woody_fuel_t_ha: report.downed_woody_fuel_t_ha,
            spb_stand_hazard: report.disturbances.spb_stand_hazard,
            spb_winter_survival: report.disturbances.spb_winter_survival,
            hwa_winter_survival: report.disturbances.hwa_winter_survival,
            effective_abs_tmin_c: report.hydrology.effective_abs_tmin_c,
            effective_abs_tmax_c: report.hydrology.effective_abs_tmax_c,
            gulf_stream_sst_anom_c: drivers.ocean.gulf_stream_sst_anom_c,
            nao_index: drivers.ocean.nao_index,
            enso_oni_c: drivers.ocean.enso_oni_c,
            stand_lai: report.canopy.stand_lai,
            understory_par_frac: report.canopy.understory_par_frac,
            mean_stem_lean_deg: report.canopy.mean_stem_lean_deg,
            mean_nsc_reserve: report.mean_nsc_reserve,
            mean_hydraulic_plc: report.mean_hydraulic_plc,
            closing_ba_ft2_ac: report.closing_ba_ft2_ac,
            trees,
        }
    }

    /// Encode this render frame to canonical P-8 JSON bytes and compute its domain-separated BLAKE3 digest.
    pub fn to_canonical_json_and_digest(&self) -> Result<(Vec<u8>, Digest32), Refusal> {
        let tree_vals: Vec<Value> = self
            .trees
            .iter()
            .map(|t| {
                obj([
                    ("compression_wood_frac", t.compression_wood_frac.to_value()),
                    ("crown_form", u64::from(t.crown_form).to_value()),
                    ("crown_offset_x_m", t.crown_offset_x_m.to_value()),
                    ("crown_offset_y_m", t.crown_offset_y_m.to_value()),
                    ("crown_par_frac", t.crown_par_frac.to_value()),
                    ("crown_radius_m", t.crown_radius_m.to_value()),
                    ("damage_hazard", u64::from(t.damage_hazard).to_value()),
                    ("damage_severity", u64::from(t.damage_severity).to_value()),
                    ("dbh_m", t.dbh_m.to_value()),
                    ("foliage_health", t.foliage_health.to_value()),
                    ("height_m", t.height_m.to_value()),
                    ("hydraulic_plc", t.hydraulic_plc.to_value()),
                    ("live_crown_frac", t.live_crown_frac.to_value()),
                    ("nsc_reserve", t.nsc_reserve.to_value()),
                    ("rec_id", u64::from(t.rec_id).to_value()),
                    (
                        "sector_reach_ratio",
                        Value::Array(t.sector_reach_ratio.iter().map(|v| v.to_value()).collect()),
                    ),
                    ("species", u64::from(t.species).to_value()),
                    ("stem_lean_azimuth_rad", t.stem_lean_azimuth_rad.to_value()),
                    ("stem_lean_rad", t.stem_lean_rad.to_value()),
                    ("surviving_tpa", t.surviving_tpa.to_value()),
                    ("x_m", t.x_m.to_value()),
                    ("y_m", t.y_m.to_value()),
                ])
            })
            .collect();

        let root = obj([
            ("annual_fog_drip_mm", self.annual_fog_drip_mm.to_value()),
            ("aspect_deg", self.aspect_deg.to_value()),
            ("closing_ba_ft2_ac", self.closing_ba_ft2_ac.to_value()),
            ("downed_woody_fuel_t_ha", self.downed_woody_fuel_t_ha.to_value()),
            ("drought_severity", self.drought_severity.to_value()),
            ("effective_abs_tmax_c", self.effective_abs_tmax_c.to_value()),
            ("effective_abs_tmin_c", self.effective_abs_tmin_c.to_value()),
            ("effective_gust_m_s", self.effective_gust_m_s.to_value()),
            ("elevation_m", self.elevation_m.to_value()),
            ("enso_oni_c", self.enso_oni_c.to_value()),
            ("fire_intensity_kw_m", self.fire_intensity_kw_m.to_value()),
            ("fire_scorch_height_m", self.fire_scorch_height_m.to_value()),
            ("growing_flood_days", self.growing_flood_days.to_value()),
            (
                "gulf_stream_sst_anom_c",
                self.gulf_stream_sst_anom_c.to_value(),
            ),
            ("hwa_winter_survival", self.hwa_winter_survival.to_value()),
            ("ice_radial_mm", self.ice_radial_mm.to_value()),
            ("latitude_deg", self.latitude_deg.to_value()),
            ("mean_hydraulic_plc", self.mean_hydraulic_plc.to_value()),
            ("mean_nsc_reserve", self.mean_nsc_reserve.to_value()),
            ("mean_stem_lean_deg", self.mean_stem_lean_deg.to_value()),
            ("nao_index", self.nao_index.to_value()),
            ("peak_snowpack_swe_mm", self.peak_snowpack_swe_mm.to_value()),
            ("region", self.region.to_value()),
            ("slope_ratio", self.slope_ratio.to_value()),
            ("soil_moisture_mean", self.soil_moisture_mean.to_value()),
            ("spb_stand_hazard", self.spb_stand_hazard.to_value()),
            ("spb_winter_survival", self.spb_winter_survival.to_value()),
            ("stand_lai", self.stand_lai.to_value()),
            (
                "standing_dead_fuel_t_ha",
                self.standing_dead_fuel_t_ha.to_value(),
            ),
            ("trees", Value::Array(tree_vals)),
            ("twi", self.twi.to_value()),
            ("understory_par_frac", self.understory_par_frac.to_value()),
            (
                "wind_from_azimuth_deg",
                self.wind_from_azimuth_deg.to_value(),
            ),
            ("year_index", u64::from(self.year_index).to_value()),
        ]);

        let bytes = canonical::encode(&root)
            .map_err(|_| Refusal::at(REF_218, "growth.biophysical.render_frame.encode").expect("218"))?;
        let digest = Digest32::derive(BIOPHYSICAL_RENDER_FRAME_DOMAIN, &bytes);
        Ok((bytes, digest))
    }
}

// -----------------------------------------------------------------------------
// Canonical P-8 Ingest -> Core Growth Forcing Bundle Decoder (Layer V -> Layer K1)
// -----------------------------------------------------------------------------

/// Policy governing `G-DATA-ABS` (`Known::Unknown` / JSON `null`) survey fields inside a P-8
/// [`BIOPHYSICAL_FORCING_DOMAIN`] bundle emitted by `fforest-ingest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForcingUnknownPolicy {
    /// Strict `G-DATA-ABS`: refuse with `FFOREST-REF-254` whenever any required SSURGO soil,
    /// MTBS wildfire, or USFS IDS pest field was unrecorded / outside the survey coverage mask.
    StrictFail254,
    /// Substitute explicit regional `EvidenceClass::Assumed` priors for unrecorded fields AND
    /// record every substituted field path inside [`DecodedBiophysicalForcing::unknown_fields`].
    RegionalAssumedPriorFallback,
}

/// Decoded, digest-verified multi-survey site + annual drivers crossing from `fforest-ingest`
/// (Layer V) into `fforest-growth` (Layer K1).
#[derive(Clone, Debug, PartialEq)]
pub struct DecodedBiophysicalForcing {
    pub bundle_digest: Digest32,
    pub year: u16,
    pub soil_mukey: String,
    pub forprod_si_ft: Known<f64>,
    pub site: TopographicSite,
    pub drivers: BiophysicalYearDrivers,
    /// Canonical field paths that were `Known::Unknown` (`null`) in the ingest bundle and filled
    /// from regional `EvidenceClass::Assumed` priors under [`ForcingUnknownPolicy::RegionalAssumedPriorFallback`].
    pub unknown_fields: Vec<String>,
}

fn ref_218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("registered REF_218")
}

fn ref_254(loc: &str) -> Refusal {
    Refusal::at(REF_254, loc).expect("registered REF_254")
}

fn req_field<'a>(obj: &'a Value, key: &str, loc: &str) -> Result<&'a Value, Refusal> {
    obj.get(key).ok_or_else(|| ref_218(loc))
}

fn req_f64(obj: &Value, key: &str, loc: &str) -> Result<f64, Refusal> {
    let v = f64::from_value(req_field(obj, key, loc)?).map_err(|_| ref_218(loc))?;
    if !v.is_finite() {
        return Err(ref_218(loc));
    }
    Ok(v)
}

fn req_f64_array<const N: usize>(obj: &Value, key: &str, loc: &str) -> Result<[f64; N], Refusal> {
    let arr = req_field(obj, key, loc)?
        .as_array()
        .ok_or_else(|| ref_218(loc))?;
    if arr.len() != N {
        return Err(ref_218(loc));
    }
    let mut out = [0.0_f64; N];
    for (slot, item) in out.iter_mut().zip(arr) {
        let v = f64::from_value(item).map_err(|_| ref_218(loc))?;
        if !v.is_finite() {
            return Err(ref_218(loc));
        }
        *slot = v;
    }
    Ok(out)
}

fn opt_known_f64(
    obj: &Value,
    key: &str,
    path: &str,
    fallback: f64,
    policy: ForcingUnknownPolicy,
    unknown_fields: &mut Vec<String>,
) -> Result<f64, Refusal> {
    let v = req_field(obj, key, path)?;
    if matches!(v, Value::Null) {
        return match policy {
            ForcingUnknownPolicy::StrictFail254 => Err(ref_254(path)),
            ForcingUnknownPolicy::RegionalAssumedPriorFallback => {
                unknown_fields.push(path.to_owned());
                Ok(fallback)
            }
        };
    }
    let num = f64::from_value(v).map_err(|_| ref_218(path))?;
    if !num.is_finite() {
        return Err(ref_218(path));
    }
    Ok(num)
}

/// Decode a canonical P-8 `BiophysicalForcingBundle` produced by
/// `fforest_ingest::compile::biophysical::encode_biophysical_forcing_bundle`, verify its
/// `BIOPHYSICAL_FORCING_DOMAIN` BLAKE3 digest (if `expected_digest` is supplied), enforce
/// `G-DATA-ABS` (`REF_254`) according to `policy`, and construct validated [`TopographicSite`]
/// and [`BiophysicalYearDrivers`] ready to drive [`BiophysicalStandModel`].
pub fn decode_biophysical_forcing_bundle(
    bytes: &[u8],
    expected_digest: Option<Digest32>,
    policy: ForcingUnknownPolicy,
) -> Result<DecodedBiophysicalForcing, Refusal> {
    let bundle_digest = Digest32::derive(BIOPHYSICAL_FORCING_DOMAIN, bytes);
    if let Some(exp) = expected_digest
        && bundle_digest != exp
    {
        return Err(ref_218("growth.biophysical.forcing.digest_mismatch"));
    }

    let root = canonical::decode(bytes)
        .map_err(|_| ref_218("growth.biophysical.forcing.canonical_decode"))?;
    let schema = req_field(&root, "schema_version", "growth.biophysical.forcing.schema")?
        .as_int()
        .ok_or_else(|| ref_218("growth.biophysical.forcing.schema"))?;
    if schema != 1 {
        return Err(ref_218("growth.biophysical.forcing.unsupported_schema"));
    }

    let year_i = req_field(&root, "year", "growth.biophysical.forcing.year")?
        .as_int()
        .ok_or_else(|| ref_218("growth.biophysical.forcing.year"))?;
    let year = u16::try_from(year_i).map_err(|_| ref_218("growth.biophysical.forcing.year"))?;
    let region_slug = req_field(&root, "region", "growth.biophysical.forcing.region")?
        .as_str()
        .ok_or_else(|| ref_218("growth.biophysical.forcing.region"))?;
    let region = TimberlandRegion::from_slug(region_slug)?;

    let latitude_deg = req_f64(&root, "latitude_deg", "growth.biophysical.forcing.lat")?;
    let longitude_deg = req_f64(&root, "longitude_deg", "growth.biophysical.forcing.lon")?;
    let climate_ref_elevation_m = req_f64(
        &root,
        "climate_ref_elevation_m",
        "growth.biophysical.forcing.climate_ref_elev",
    )?;
    let floodplain_exposure = req_f64(
        &root,
        "floodplain_exposure",
        "growth.biophysical.forcing.floodplain",
    )?;
    let fertility_rating = req_f64(
        &root,
        "fertility_rating",
        "growth.biophysical.forcing.fertility",
    )?;

    let terrain_v = req_field(&root, "terrain", "growth.biophysical.forcing.terrain")?;
    let aspect_deg = match req_field(terrain_v, "aspect_deg", "growth.biophysical.forcing.aspect")? {
        Value::Null => None,
        other => {
            let a = f64::from_value(other)
                .map_err(|_| ref_218("growth.biophysical.forcing.aspect"))?;
            if !a.is_finite() {
                return Err(ref_218("growth.biophysical.forcing.aspect"));
            }
            Some(a)
        }
    };
    let elevation_m = req_f64(terrain_v, "elevation_m", "growth.biophysical.forcing.elev")?;
    let slope_ratio = req_f64(terrain_v, "slope_ratio", "growth.biophysical.forcing.slope")?;
    let horizon_deg =
        req_f64_array::<8>(terrain_v, "horizon_deg", "growth.biophysical.forcing.horizon")?;
    let twi = req_f64(terrain_v, "twi", "growth.biophysical.forcing.twi")?;
    let tpi_m = req_f64(terrain_v, "tpi_m", "growth.biophysical.forcing.tpi")?;
    let topex_shelter_deg = req_f64(
        terrain_v,
        "topex_shelter_deg",
        "growth.biophysical.forcing.topex",
    )?;

    let mut unknown_fields = Vec::new();
    let soil_prior = SoilProfile::for_region_prior(region);
    let soil_v = req_field(&root, "soil", "growth.biophysical.forcing.soil")?;
    let soil_mukey = req_field(soil_v, "mukey", "growth.biophysical.forcing.soil.mukey")?
        .as_str()
        .ok_or_else(|| ref_218("growth.biophysical.forcing.soil.mukey"))?
        .to_owned();
    let awc_mm = opt_known_f64(
        soil_v,
        "awc_mm",
        "soil.awc_mm",
        soil_prior.awc_mm,
        policy,
        &mut unknown_fields,
    )?;
    let depth_m = opt_known_f64(
        soil_v,
        "depth_m",
        "soil.depth_m",
        soil_prior.depth_m,
        policy,
        &mut unknown_fields,
    )?;
    let ksat_mm_per_hr = opt_known_f64(
        soil_v,
        "ksat_mm_per_hr",
        "soil.ksat_mm_per_hr",
        soil_prior.ksat_mm_per_hr,
        policy,
        &mut unknown_fields,
    )?;
    let drainage = match req_field(soil_v, "dominant_drainage", "soil.dominant_drainage")? {
        Value::Null => match policy {
            ForcingUnknownPolicy::StrictFail254 => return Err(ref_254("soil.dominant_drainage")),
            ForcingUnknownPolicy::RegionalAssumedPriorFallback => {
                unknown_fields.push("soil.dominant_drainage".to_owned());
                soil_prior.drainage
            }
        },
        other => {
            let s = other
                .as_str()
                .ok_or_else(|| ref_218("growth.biophysical.forcing.soil.drainage"))?;
            SoilDrainageClass::from_ssurgo_label(s)?
        }
    };
    let hydric = match req_field(soil_v, "hydric", "soil.hydric")? {
        Value::Null => match policy {
            ForcingUnknownPolicy::StrictFail254 => return Err(ref_254("soil.hydric")),
            ForcingUnknownPolicy::RegionalAssumedPriorFallback => {
                unknown_fields.push("soil.hydric".to_owned());
                soil_prior.hydric
            }
        },
        other => other
            .as_bool()
            .ok_or_else(|| ref_218("growth.biophysical.forcing.soil.hydric"))?,
    };
    let forprod_si_ft = match req_field(soil_v, "forprod_si_ft", "soil.forprod_si_ft")? {
        Value::Null => Known::Unknown(UnknownWhy::Unrecorded),
        other => {
            let v = f64::from_value(other)
                .map_err(|_| ref_218("growth.biophysical.forcing.soil.forprod"))?;
            if !v.is_finite() || v <= 0.0 {
                return Err(ref_218("growth.biophysical.forcing.soil.forprod"));
            }
            Known::Is(v)
        }
    };

    let site = TopographicSite {
        region,
        latitude_deg,
        longitude_deg,
        elevation_m,
        climate_ref_elevation_m,
        slope_ratio,
        aspect_deg,
        horizon_deg,
        twi,
        tpi_m,
        topex_shelter_deg,
        windward_edge_dist_m: None,
        windward_edge_azimuth_deg: None,
        edge_acclimation_years: 10.0,
        floodplain_exposure,
        soil: SoilProfile {
            awc_mm,
            depth_m,
            ksat_mm_per_hr,
            drainage,
            hydric,
            fertility_rating,
        },
        eco_unit: Known::Unknown(UnknownWhy::Unrecorded),
    };
    site.validate()?;

    let daymet_v = req_field(&root, "daymet", "growth.biophysical.forcing.daymet")?;
    let climate = AnnualClimateForcing {
        precip_mm: req_f64_array::<12>(daymet_v, "precip_mm", "daymet.precip_mm")?,
        tmin_c: req_f64_array::<12>(daymet_v, "tmin_c", "daymet.tmin_c")?,
        tmax_c: req_f64_array::<12>(daymet_v, "tmax_c", "daymet.tmax_c")?,
        vpd_kpa: req_f64_array::<12>(daymet_v, "vpd_kpa", "daymet.vpd_kpa")?,
        srad_mj_m2_day: req_f64_array::<12>(daymet_v, "srad_mj_m2_day", "daymet.srad_mj_m2_day")?,
        river_flood_days: req_f64_array::<12>(
            daymet_v,
            "river_flood_days",
            "daymet.river_flood_days",
        )?,
        annual_abs_tmin_c: req_f64(daymet_v, "annual_abs_tmin_c", "daymet.annual_abs_tmin_c")?,
        annual_abs_tmax_c: req_f64(daymet_v, "annual_abs_tmax_c", "daymet.annual_abs_tmax_c")?,
        late_spring_tmin_c: req_f64(daymet_v, "late_spring_tmin_c", "daymet.late_spring_tmin_c")?,
        winter_chill_days: req_f64(daymet_v, "winter_chill_days", "daymet.winter_chill_days")?,
        gdd_5c: req_f64(daymet_v, "gdd_5c", "daymet.gdd_5c")?,
        heatwave_days: req_f64(daymet_v, "heatwave_days", "daymet.heatwave_days")?,
    };

    let ocean_v = req_field(&root, "ocean", "growth.biophysical.forcing.ocean")?;
    let ocean = OceanAtmosphereState {
        gulf_stream_north_wall_z: req_f64(
            ocean_v,
            "gulf_stream_north_wall_z",
            "ocean.gulf_stream_north_wall_z",
        )?,
        gulf_stream_sst_anom_c: req_f64(
            ocean_v,
            "gulf_stream_sst_anom_c",
            "ocean.gulf_stream_sst_anom_c",
        )?,
        amo_index_c: req_f64(ocean_v, "amo_index_c", "ocean.amo_index_c")?,
        enso_oni_c: req_f64(ocean_v, "enso_oni_c", "ocean.enso_oni_c")?,
        nao_index: req_f64(ocean_v, "nao_index", "ocean.nao_index")?,
        pdo_index: req_f64(ocean_v, "pdo_index", "ocean.pdo_index")?,
    };

    let storm_v = req_field(&root, "storm", "growth.biophysical.forcing.storm")?;
    let storm = StormForcing {
        peak_gust_m_s: req_f64(storm_v, "peak_gust_m_s", "storm.peak_gust_m_s")?,
        wind_from_azimuth_deg: req_f64(
            storm_v,
            "wind_from_azimuth_deg",
            "storm.wind_from_azimuth_deg",
        )?,
        ice_radial_mm: req_f64(storm_v, "ice_radial_mm", "storm.ice_radial_mm")?,
    };

    let fire = match req_field(&root, "fire", "growth.biophysical.forcing.fire")? {
        Value::Null => match policy {
            ForcingUnknownPolicy::StrictFail254 => return Err(ref_254("fire")),
            ForcingUnknownPolicy::RegionalAssumedPriorFallback => {
                unknown_fields.push("fire".to_owned());
                FireForcing::NONE
            }
        },
        fire_v => FireForcing {
            burned: req_field(fire_v, "burned", "fire.burned")?
                .as_bool()
                .ok_or_else(|| ref_218("fire.burned"))?,
            base_fireline_intensity_kw_m: req_f64(
                fire_v,
                "base_fireline_intensity_kw_m",
                "fire.base_fireline_intensity_kw_m",
            )?,
            fuel_load_multiplier: req_f64(
                fire_v,
                "fuel_load_multiplier",
                "fire.fuel_load_multiplier",
            )?,
            burn_ambient_temp_c: req_f64(
                fire_v,
                "burn_ambient_temp_c",
                "fire.burn_ambient_temp_c",
            )?,
        },
    };

    let pests_v = req_field(&root, "pests", "growth.biophysical.forcing.pests")?;
    let pests = PestForcing {
        spb_regional_pressure: opt_known_f64(
            pests_v,
            "spb_regional_pressure",
            "pests.spb_regional_pressure",
            PestForcing::ENDEMIC.spb_regional_pressure,
            policy,
            &mut unknown_fields,
        )?,
        spb_neighbor_contagion: opt_known_f64(
            pests_v,
            "spb_neighbor_contagion",
            "pests.spb_neighbor_contagion",
            PestForcing::ENDEMIC.spb_neighbor_contagion,
            policy,
            &mut unknown_fields,
        )?,
        mpb_regional_pressure: opt_known_f64(
            pests_v,
            "mpb_regional_pressure",
            "pests.mpb_regional_pressure",
            PestForcing::ENDEMIC.mpb_regional_pressure,
            policy,
            &mut unknown_fields,
        )?,
        spruce_budworm_pressure: opt_known_f64(
            pests_v,
            "spruce_budworm_pressure",
            "pests.spruce_budworm_pressure",
            PestForcing::ENDEMIC.spruce_budworm_pressure,
            policy,
            &mut unknown_fields,
        )?,
        spongy_moth_pressure: opt_known_f64(
            pests_v,
            "spongy_moth_pressure",
            "pests.spongy_moth_pressure",
            PestForcing::ENDEMIC.spongy_moth_pressure,
            policy,
            &mut unknown_fields,
        )?,
        hwa_regional_pressure: opt_known_f64(
            pests_v,
            "hwa_regional_pressure",
            "pests.hwa_regional_pressure",
            PestForcing::ENDEMIC.hwa_regional_pressure,
            policy,
            &mut unknown_fields,
        )?,
    };

    let drivers = BiophysicalYearDrivers {
        ocean,
        climate,
        disturbance: DisturbanceForcing { storm, fire, pests },
        canopy_gap: None,
    };
    drivers.validate()?;

    Ok(DecodedBiophysicalForcing {
        bundle_digest,
        year,
        soil_mukey,
        forprod_si_ft,
        site,
        drivers,
        unknown_fields,
    })
}

impl BiophysicalStandModel {
    /// Construct a validated [`BiophysicalStandModel`] directly from a canonical P-8
    /// `fforest-ingest` forcing bundle, returning both the model and the decoded site/drivers.
    pub fn from_forcing_bundle(
        bytes: &[u8],
        expected_digest: Option<Digest32>,
        policy: ForcingUnknownPolicy,
    ) -> Result<(Self, DecodedBiophysicalForcing), Refusal> {
        let decoded = decode_biophysical_forcing_bundle(bytes, expected_digest, policy)?;
        let model = Self::new(decoded.site.clone())?;
        Ok((model, decoded))
    }
}

#[cfg(test)]
mod forcing_bundle_tests {
    use super::*;

    fn sample_bundle_bytes(hwa_val: Value) -> (Vec<u8>, Digest32) {
        let root = obj([
            ("climate_ref_elevation_m", 80.0_f64.to_value()),
            (
                "daymet",
                obj([
                    ("annual_abs_tmax_c", 37.5_f64.to_value()),
                    ("annual_abs_tmin_c", (-4.2_f64).to_value()),
                    ("gdd_5c", 5100.0_f64.to_value()),
                    ("heatwave_days", 18.0_f64.to_value()),
                    ("late_spring_tmin_c", 4.0_f64.to_value()),
                    (
                        "precip_mm",
                        Value::Array([120.0_f64; 12].iter().map(|v| v.to_value()).collect()),
                    ),
                    (
                        "river_flood_days",
                        Value::Array([1.0_f64; 12].iter().map(|v| v.to_value()).collect()),
                    ),
                    (
                        "srad_mj_m2_day",
                        Value::Array([16.0_f64; 12].iter().map(|v| v.to_value()).collect()),
                    ),
                    (
                        "tmax_c",
                        Value::Array([26.0_f64; 12].iter().map(|v| v.to_value()).collect()),
                    ),
                    (
                        "tmin_c",
                        Value::Array([14.0_f64; 12].iter().map(|v| v.to_value()).collect()),
                    ),
                    (
                        "vpd_kpa",
                        Value::Array([1.0_f64; 12].iter().map(|v| v.to_value()).collect()),
                    ),
                    ("winter_chill_days", 32.0_f64.to_value()),
                ]),
            ),
            ("fertility_rating", 0.65_f64.to_value()),
            (
                "fire",
                obj([
                    ("base_fireline_intensity_kw_m", 0.0_f64.to_value()),
                    ("burn_ambient_temp_c", 26.0_f64.to_value()),
                    ("burned", false.to_value()),
                    ("fuel_load_multiplier", 1.0_f64.to_value()),
                ]),
            ),
            ("floodplain_exposure", 0.10_f64.to_value()),
            ("latitude_deg", 31.2_f64.to_value()),
            ("longitude_deg", (-90.4_f64).to_value()),
            (
                "ocean",
                obj([
                    ("amo_index_c", 0.45_f64.to_value()),
                    ("enso_oni_c", (-0.8_f64).to_value()),
                    ("gulf_stream_north_wall_z", 1.5_f64.to_value()),
                    ("gulf_stream_sst_anom_c", 1.35_f64.to_value()),
                    ("nao_index", 0.5_f64.to_value()),
                    ("pdo_index", (-0.3_f64).to_value()),
                ]),
            ),
            (
                "pests",
                obj([
                    ("hwa_regional_pressure", hwa_val),
                    ("mpb_regional_pressure", 0.0_f64.to_value()),
                    ("spb_neighbor_contagion", 0.25_f64.to_value()),
                    ("spb_regional_pressure", 1.1_f64.to_value()),
                    ("spongy_moth_pressure", 0.0_f64.to_value()),
                    ("spruce_budworm_pressure", 0.0_f64.to_value()),
                ]),
            ),
            ("region", "us-south-coastal".to_owned().to_value()),
            ("schema_version", 1u64.to_value()),
            (
                "soil",
                obj([
                    ("awc_mm", 155.0_f64.to_value()),
                    ("depth_m", 1.5_f64.to_value()),
                    ("dominant_drainage", "Well drained".to_owned().to_value()),
                    ("forprod_si_ft", Value::Null),
                    ("hydric", false.to_value()),
                    ("ksat_mm_per_hr", 22.0_f64.to_value()),
                    ("mukey", "654321".to_owned().to_value()),
                ]),
            ),
            (
                "storm",
                obj([
                    ("ice_radial_mm", 0.0_f64.to_value()),
                    ("peak_gust_m_s", 42.0_f64.to_value()),
                    ("wind_from_azimuth_deg", 160.0_f64.to_value()),
                ]),
            ),
            (
                "terrain",
                obj([
                    ("aspect_deg", 180.0_f64.to_value()),
                    ("elevation_m", 85.0_f64.to_value()),
                    (
                        "horizon_deg",
                        Value::Array([3.0_f64; 8].iter().map(|v| v.to_value()).collect()),
                    ),
                    ("slope_ratio", 0.08_f64.to_value()),
                    ("topex_shelter_deg", 3.0_f64.to_value()),
                    ("tpi_m", (-1.5_f64).to_value()),
                    ("twi", 8.2_f64.to_value()),
                ]),
            ),
            ("year", 2024u64.to_value()),
        ]);
        let bytes = canonical::encode(&root).unwrap();
        let digest = Digest32::derive(BIOPHYSICAL_FORCING_DOMAIN, &bytes);
        (bytes, digest)
    }

    #[test]
    fn forcing_bundle_decodes_verifies_digest_enforces_254_and_drives_simulation() {
        let (bytes, digest) = sample_bundle_bytes(0.0_f64.to_value());
        // Tampered expected digest refuses REF_218.
        let wrong = Digest32::derive(BIOPHYSICAL_FORCING_DOMAIN, b"wrong");
        assert_eq!(
            BiophysicalStandModel::from_forcing_bundle(
                &bytes,
                Some(wrong),
                ForcingUnknownPolicy::StrictFail254
            )
            .unwrap_err()
            .code(),
            REF_218
        );

        // Exact digest succeeds and drives a real biophysical stand step!
        let (model, decoded) = BiophysicalStandModel::from_forcing_bundle(
            &bytes,
            Some(digest),
            ForcingUnknownPolicy::StrictFail254,
        )
        .unwrap();
        assert_eq!(decoded.bundle_digest, digest);
        assert_eq!(decoded.year, 2024);
        assert_eq!(decoded.forprod_si_ft, Known::Unknown(UnknownWhy::Unrecorded));
        assert!(decoded.unknown_fields.is_empty());

        let records = vec![TreeRecord {
            rec_id: 1,
            species: 131, // loblolly pine
            origin: PackedOrigin::new(TreeOrigin::Planted, 10).unwrap(),
            dbh_in: 10.5,
            ht_ft: 68.0,
            tpa: 180.0,
            cr_pct: 45,
            defect: 0,
            damage: 0,
        }];
        let mut state = BiophysicalStandState::initialize_for_records(&[1], model.site(), 7);
        let report = model
            .evaluate_records(&records, &mut state, &decoded.drivers, StepYears(1.0))
            .unwrap();
        assert!(report.disturbances.effective_gust_m_s > 30.0);
        assert!(report.disturbances.spb_stand_hazard > 0.05);

        // Unflown IDS pest (null) strictly refuses REF_254 under StrictFail254,
        // and transparently records the fallback field under RegionalAssumedPriorFallback!
        let (unk_bytes, unk_digest) = sample_bundle_bytes(Value::Null);
        assert_eq!(
            decode_biophysical_forcing_bundle(
                &unk_bytes,
                Some(unk_digest),
                ForcingUnknownPolicy::StrictFail254
            )
            .unwrap_err()
            .code(),
            REF_254
        );
        let fb = decode_biophysical_forcing_bundle(
            &unk_bytes,
            Some(unk_digest),
            ForcingUnknownPolicy::RegionalAssumedPriorFallback,
        )
        .unwrap();
        assert_eq!(fb.unknown_fields, vec!["pests.hwa_regional_pressure"]);
    }
}
