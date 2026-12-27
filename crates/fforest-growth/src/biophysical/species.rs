//! Multi-region US commercial timberland species biophysical trait library.
//!
//! Provenance: clean-room ecological parameter priors compiled from published USFS Silvics of
//! North America (Burns & Honkala, Agric. Handbook 654), USDA FPL Wood Handbook (FPL-GTR-282),
//! Niinemets & Valladares (2006) shade/drought/waterlogging tolerance synthesis, Landsberg &
//! Waring (1997) 3-PG physiology, Ryan & Reinhardt (1988) fire-bark mortality, ForestGALES
//! overturning mechanics, and Ungerer et al. (1999) / Tran et al. (2007) bark-beetle thermal
//! physiology. All default rows carry `EvidenceClass::Assumed` until calibrated on pinned FIA,
//! MTBS, and IDS panels.
//!
//! Pure K1 kernel: zero filesystem, clock, network, or platform libm calls (`BitwisePortable`
//! through [`fforest_core::lift::det`]).

use fforest_core::data_contract::SpeciesCode;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::units::EvidenceClass;

/// Major US commercial timberland regions represented by public US government surveys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TimberlandRegion {
    /// Lower Atlantic & Gulf Coastal Plain (loblolly, slash, longleaf, baldcypress, sweetgum).
    UsSouthCoastal,
    /// Southern Piedmont & Interior Uplands (loblolly, shortleaf, yellow-poplar, white/red oak).
    UsSouthPiedmont,
    /// Maritime Coast Range, Olympic Peninsula & West Cascades (Douglas-fir, hemlock, Sitka spruce, redcedar).
    PacificNorthwest,
    /// Northern & Central Rockies, Inland Empire, East Cascades & Sierra (ponderosa, lodgepole, Douglas-fir).
    InlandWest,
    /// Great Lakes conifer/aspen/northern-hardwood belt (red pine, white pine, sugar maple, aspen).
    LakeStates,
    /// New England / Acadian spruce-fir & northern hardwoods (red spruce, balsam fir, white pine, sugar maple).
    NortheastAcadian,
}

impl TimberlandRegion {
    pub const ALL: [Self; 6] = [
        Self::UsSouthCoastal,
        Self::UsSouthPiedmont,
        Self::PacificNorthwest,
        Self::InlandWest,
        Self::LakeStates,
        Self::NortheastAcadian,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            Self::UsSouthCoastal => "us-south-coastal",
            Self::UsSouthPiedmont => "us-south-piedmont",
            Self::PacificNorthwest => "pacific-northwest",
            Self::InlandWest => "inland-west",
            Self::LakeStates => "lake-states",
            Self::NortheastAcadian => "northeast-acadian",
        }
    }

    /// Reference latitude (degrees north) for region-level defaults when site latitude is omitted.
    pub const fn reference_latitude_deg(self) -> f64 {
        match self {
            Self::UsSouthCoastal => 31.5,
            Self::UsSouthPiedmont => 34.5,
            Self::PacificNorthwest => 45.5,
            Self::InlandWest => 46.5,
            Self::LakeStates => 46.0,
            Self::NortheastAcadian => 45.0,
        }
    }
}

/// Functional foliage phenology & canopy architecture habit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LeafHabit {
    EvergreenConifer,
    DeciduousBroadleaf,
    DeciduousConifer,
}

/// Post-fire regeneration strategy governing seedling/sprout recruitment after burn mortality.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FireRegenStrategy {
    /// Relies on surviving off-site windblown seed; slow recolonization after high-severity fire.
    ObligateSeeder,
    /// Thick-barked mature trees + fire-resistant grass stage (e.g., longleaf pine).
    GrassStageFireAdapted,
    /// Resin-sealed serotinous cones that open in canopy fire heat (e.g., lodgepole pine).
    SerotinousConeBank,
    /// Root-collar or clonal root-sucker resprouting after top-kill (e.g., aspen, shortleaf, oaks).
    Resprouter,
}

/// Pest / pathogen functional guild affecting US timberlands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PestGuild {
    /// *Dendroctonus frontalis* — major pine killer across the US South & mid-Atlantic.
    SouthernPineBeetle,
    /// *Dendroctonus ponderosae* — major bark beetle across Inland West & Rockies pines.
    MountainPineBeetle,
    /// *Choristoneura fumiferana* — cyclic defoliator of balsam fir and spruce in Northeast/Lake States.
    SpruceBudworm,
    /// *Lymantria dispar* — defoliator of oaks and northern hardwoods in Northeast/Lake States/Piedmont.
    SpongyMoth,
}

impl PestGuild {
    pub const ALL: [Self; 4] = [
        Self::SouthernPineBeetle,
        Self::MountainPineBeetle,
        Self::SpruceBudworm,
        Self::SpongyMoth,
    ];

    /// PackedDamage hazard code (`u8`) reserved by the biophysical kernel for each pest guild.
    pub const fn packed_hazard_code(self) -> u8 {
        match self {
            Self::SouthernPineBeetle => 31,
            Self::MountainPineBeetle => 32,
            Self::SpruceBudworm => 33,
            Self::SpongyMoth => 34,
        }
    }
}

/// Species-level pest host susceptibility (`[0, 1]`) and resin defense capacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PestSusceptibility {
    /// Host preference / attack susceptibility for Southern Pine Beetle (`0` = non-host, `1` = prime host).
    pub spb_host: f64,
    /// Host preference / attack susceptibility for Mountain Pine Beetle (`0` = non-host, `1` = prime host).
    pub mpb_host: f64,
    /// Host preference for Eastern Spruce Budworm defoliation (`0..=1`).
    pub spruce_budworm_host: f64,
    /// Host preference for Spongy Moth defoliation (`0..=1`).
    pub spongy_moth_host: f64,
    /// Constitutive oleoresin / secondary-metabolite defense factor (`[0, 1]`; longleaf ≈ 0.85, loblolly ≈ 0.45).
    pub resin_defense: f64,
}

impl PestSusceptibility {
    pub fn susceptibility_for(self, guild: PestGuild) -> f64 {
        match guild {
            PestGuild::SouthernPineBeetle => self.spb_host,
            PestGuild::MountainPineBeetle => self.mpb_host,
            PestGuild::SpruceBudworm => self.spruce_budworm_host,
            PestGuild::SpongyMoth => self.spongy_moth_host,
        }
    }
}

/// Complete biophysical trait profile for one US commercial timberland tree species.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeciesBiology {
    /// Official USFS FIA `SPCD` species code.
    pub species: SpeciesCode,
    pub common_name: &'static str,
    pub scientific_name: &'static str,
    pub primary_region: TimberlandRegion,
    pub habit: LeafHabit,
    /// Evidence classification of these default priors (`Assumed` until FIA/MTBS calibration).
    pub evidence: EvidenceClass,

    // --- Growth potential & canopy physiology (Landsberg–Waring / 3-PG + Beer–Lambert) ---
    /// Maximum canopy quantum efficiency `alpha_c` (g dry biomass per MJ absorbed PAR).
    pub quantum_efficiency_g_per_mj: f64,
    /// Maximum physiological annual stem biomass growth potential multiplier (species vigor index).
    pub growth_rate_index: f64,
    /// Light extinction coefficient `k_ext` in Beer–Lambert `I(z) = I0 * exp(-k_ext * LAI(z))`.
    pub light_extinction_k: f64,
    /// Shade tolerance `[0, 1]` (0 = ultra-intolerant pioneer, 1 = ultra-tolerant climax).
    pub shade_tolerance: f64,
    /// Half-saturation fractional PAR for photosynthetic light-response curve (`0.05..0.55`).
    pub par_half_sat_frac: f64,
    /// Minimum fractional PAR at lower crown before self-pruning/recession accelerates (`0.02..0.25`).
    pub crown_prune_par_frac: f64,
    /// Phototropic plasticity `[0, 1]`: sensitivity of lateral branch extension & stem lean to light gradients.
    pub phototropic_plasticity: f64,
    /// Specific leaf area (m² projected leaf area per kg dry foliage).
    pub sla_m2_per_kg: f64,
    /// Maximum leaf-area-to-sapwood-area ratio (`m² / cm²`), governing crown leaf area density.
    pub leaf_to_sapwood_m2_per_cm2: f64,

    // --- Allometry, bark, roots & wood mechanics (Wood Handbook / ForestGALES) ---
    /// Asymptotic maximum height on high-quality sites (m).
    pub max_height_m: f64,
    /// Asymptotic maximum DBH (cm).
    pub max_dbh_cm: f64,
    /// Species Reineke maximum Stand Density Index (stems/ac at 10-inch QMD).
    pub sdi_max: f64,
    /// Typical longevity / senescence onset age (years).
    pub longevity_years: f64,
    /// Inside-bark / outside-bark diameter ratio (`0.80..0.96`).
    pub bark_ratio: f64,
    /// Double-bark thickness scaling coefficient `cm bark per cm DBH` (controls fire cambial insulation).
    pub bark_thickness_per_dbh: f64,
    /// Basic wood density (kg oven-dry wood per m³ green volume).
    pub wood_density_kg_m3: f64,
    /// Green wood Modulus of Rupture (MPa; controls wind/ice stem snapping resistance).
    pub green_mor_mpa: f64,
    /// Effective maximum rooting depth on unrestricted soil (m).
    pub root_depth_m: f64,
    /// ForestGALES root-plate overturning resistance constant `C_reg` (N·m per kg green stem mass).
    pub root_anchorage_nm_per_kg: f64,
    /// Open-grown crown radius allometry `R_crown_m = crown_a + crown_b * dbh_cm`.
    pub crown_radius_a_m: f64,
    pub crown_radius_b_m_per_cm: f64,
    /// Species carbon fraction allocated to stem wood at full light (`0.35..0.62`).
    pub stem_allocation_base: f64,
    /// Height-growth allocation priority under shade (`> 1` indicates strong shade-avoidance etiolation).
    pub shade_height_priority: f64,

    // --- Thermal, VPD, drought, flood & phenology responses ---
    /// Cardinal temperatures for net photosynthesis (`T_min < T_opt < T_max`, °C).
    pub t_min_c: f64,
    pub t_opt_c: f64,
    pub t_max_c: f64,
    /// Stomatal conductance VPD sensitivity `k_vpd` (kPa⁻¹) in `f_vpd = exp(-k_vpd * VPD)`.
    pub k_vpd_per_kpa: f64,
    /// Landsberg–Waring soil-water drought threshold `c_theta` & steepness `n_theta`.
    pub c_theta: f64,
    pub n_theta: f64,
    /// Flood / waterlogging root-hypoxia tolerance `[0, 1]` (0 = dies quickly, 1 = swamp-adapted).
    pub flood_tolerance: f64,
    /// Winter chilling days (`Tmean < 7°C`) needed for normal spring budburst (0 for southern pines).
    pub chill_days_required: f64,
    /// Spring Growing Degree Days above 5°C to trigger budburst / flush.
    pub budburst_gdd_5c: f64,
    /// Late-spring frost sensitivity `[0, 1]` once flushed (`Tmin < -2°C`).
    pub late_frost_sensitivity: f64,
    /// Extreme winter freeze lethal threshold (`°C`; below this xylem embolism & bud kill accelerate).
    pub winter_freeze_kill_c: f64,
    /// Acute summer heat-stress damage threshold (`°C`; above this foliar/hydraulic injury accelerates).
    pub heat_stress_damage_c: f64,

    // --- Fire & pests ---
    pub fire_regen: FireRegenStrategy,
    pub pests: PestSusceptibility,
}

impl SpeciesBiology {
    /// Validate physical/mathematical invariants of a species parameter profile.
    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        let finite_pos = [
            self.quantum_efficiency_g_per_mj,
            self.growth_rate_index,
            self.light_extinction_k,
            self.par_half_sat_frac,
            self.crown_prune_par_frac,
            self.sla_m2_per_kg,
            self.leaf_to_sapwood_m2_per_cm2,
            self.max_height_m,
            self.max_dbh_cm,
            self.sdi_max,
            self.longevity_years,
            self.bark_thickness_per_dbh,
            self.wood_density_kg_m3,
            self.green_mor_mpa,
            self.root_depth_m,
            self.root_anchorage_nm_per_kg,
            self.crown_radius_b_m_per_cm,
            self.c_theta,
            self.n_theta,
            self.k_vpd_per_kpa,
            self.shade_height_priority,
        ];
        if finite_pos.iter().any(|&v| !v.is_finite() || v <= 0.0) {
            return Err(bad("growth.biophysical.species.nonpositive_param"));
        }
        let unit_interval = [
            self.shade_tolerance,
            self.phototropic_plasticity,
            self.flood_tolerance,
            self.late_frost_sensitivity,
            self.stem_allocation_base,
            self.pests.spb_host,
            self.pests.mpb_host,
            self.pests.spruce_budworm_host,
            self.pests.spongy_moth_host,
            self.pests.resin_defense,
        ];
        if unit_interval
            .iter()
            .any(|&v| !v.is_finite() || !(0.0..=1.0).contains(&v))
        {
            return Err(bad("growth.biophysical.species.unit_interval"));
        }
        if !(self.bark_ratio > 0.5 && self.bark_ratio <= 1.0) {
            return Err(bad("growth.biophysical.species.bark_ratio"));
        }
        if !(self.t_min_c.is_finite()
            && self.t_opt_c.is_finite()
            && self.t_max_c.is_finite()
            && self.t_min_c < self.t_opt_c
            && self.t_opt_c < self.t_max_c)
        {
            return Err(bad("growth.biophysical.species.temp_order"));
        }
        if !(self.winter_freeze_kill_c.is_finite()
            && self.heat_stress_damage_c.is_finite()
            && self.winter_freeze_kill_c < self.t_opt_c
            && self.heat_stress_damage_c > self.t_opt_c)
        {
            return Err(bad("growth.biophysical.species.thermal_extremes"));
        }
        if !(self.crown_radius_a_m.is_finite()
            && self.crown_radius_a_m >= 0.0
            && self.chill_days_required.is_finite()
            && self.chill_days_required >= 0.0
            && self.budburst_gdd_5c.is_finite()
            && self.budburst_gdd_5c >= 0.0)
        {
            return Err(bad("growth.biophysical.species.phenology_or_crown"));
        }
        Ok(())
    }

    /// Estimate single-bark thickness (cm) at breast height from outside-bark DBH (cm).
    pub fn bark_thickness_cm(&self, dbh_cm: f64) -> f64 {
        let d = dbh_cm.max(0.0);
        // Slightly sublinear juvenile-to-mature scaling so thick-bark species build armor with age.
        0.5 * self.bark_thickness_per_dbh * d * det::pow((d / 20.0).max(0.15), 0.12)
    }

    /// Open-grown crown radius (m) from DBH (cm), scaled by live crown ratio fraction.
    pub fn crown_radius_m(&self, dbh_cm: f64, cr_frac: f64) -> f64 {
        let base = self.crown_radius_a_m + self.crown_radius_b_m_per_cm * dbh_cm.max(0.0);
        let cr_scale = 0.45 + 0.55 * cr_frac.clamp(0.05, 1.0);
        base * cr_scale
    }

    /// Approximate whole-tree projected foliage area (m²) from DBH (cm) and crown ratio fraction.
    pub fn leaf_area_m2(&self, dbh_cm: f64, cr_frac: f64) -> f64 {
        let d = dbh_cm.max(0.5);
        // Sapwood area scales roughly as ~0.45 of stem cross-sectional area at small DBH, saturating
        // toward outer active rings in large mature stems (`d^1.72` pipe-model scaling).
        let sapwood_cm2 = 0.42 * det::pow(d, 1.72);
        let cr_scale = det::pow(cr_frac.clamp(0.05, 1.0), 0.85);
        sapwood_cm2 * self.leaf_to_sapwood_m2_per_cm2 * cr_scale
    }

    /// Green stem + crown above-ground mass (kg) used in ForestGALES overturning moment calculations.
    pub fn green_stem_mass_kg(&self, dbh_cm: f64, height_m: f64) -> f64 {
        let r_m = (dbh_cm.max(0.5) * 0.01) * 0.5;
        let cyl_vol_m3 = std::f64::consts::PI * r_m * r_m * height_m.max(1.0);
        // Conical/paraboloid stem form factor (~0.44) + green moisture factor (~1.65x oven-dry).
        let stem_vol_m3 = 0.44 * cyl_vol_m3;
        stem_vol_m3 * self.wood_density_kg_m3 * 1.65
    }

    /// Landsberg–Waring nonlinear temperature response `f_T(T)` in `[0, 1]`.
    pub fn temp_modifier(&self, temp_c: f64) -> f64 {
        if !temp_c.is_finite() || temp_c <= self.t_min_c || temp_c >= self.t_max_c {
            return 0.0;
        }
        let left = (temp_c - self.t_min_c) / (self.t_opt_c - self.t_min_c);
        let right = (self.t_max_c - temp_c) / (self.t_max_c - self.t_opt_c);
        let exp = (self.t_max_c - self.t_opt_c) / (self.t_opt_c - self.t_min_c);
        (left * det::pow(right, exp)).clamp(0.0, 1.0)
    }

    /// Landsberg–Waring soil-water response `f_theta(r)` in `[0, 1]`.
    pub fn water_modifier(&self, rel_soil_water: f64) -> f64 {
        let r = rel_soil_water.clamp(0.0, 1.0);
        let deficit = 1.0 - r;
        if deficit == 0.0 {
            return 1.0;
        }
        1.0 / (1.0 + det::pow(deficit / self.c_theta, self.n_theta))
    }

    /// Stomatal conductance VPD response `f_vpd = exp(-k_vpd * vpd_kpa)` in `(0, 1]`.
    pub fn vpd_modifier(&self, vpd_kpa: f64) -> f64 {
        let v = vpd_kpa.max(0.0);
        det::exp(-self.k_vpd_per_kpa * v).clamp(0.05, 1.0)
    }

    /// Michaelis–Menten + light-compensation photosynthetic response to fractional incident PAR (`0..=1.5`).
    pub fn light_response(&self, par_frac: f64) -> f64 {
        let l = par_frac.max(0.0);
        // Shade-tolerant species have a much lower light compensation & half-saturation point.
        let lcp = 0.015 + 0.065 * (1.0 - self.shade_tolerance);
        if l <= lcp {
            return 0.0;
        }
        let eff = l - lcp;
        let denom = eff + self.par_half_sat_frac;
        // Normalize so full open-sky light (par_frac = 1.0) maps to 1.0.
        let at_one = (1.0 - lcp) / ((1.0 - lcp) + self.par_half_sat_frac);
        if at_one <= 0.0 {
            return 0.0;
        }
        ((eff / denom) / at_one).clamp(0.0, 1.35)
    }
}

/// Complete built-in US commercial timberland species library (21 species across 6 regions).
pub const US_TIMBERLAND_SPECIES: [SpeciesBiology; 21] = [
    // 1. Loblolly pine (US South Coastal / Piedmont flagship)
    SpeciesBiology {
        species: SpeciesCode(131),
        common_name: "Loblolly pine",
        scientific_name: "Pinus taeda",
        primary_region: TimberlandRegion::UsSouthCoastal,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.95,
        growth_rate_index: 1.30,
        light_extinction_k: 0.50,
        shade_tolerance: 0.24,
        par_half_sat_frac: 0.34,
        crown_prune_par_frac: 0.16,
        phototropic_plasticity: 0.58,
        sla_m2_per_kg: 4.8,
        leaf_to_sapwood_m2_per_cm2: 0.24,
        max_height_m: 39.0,
        max_dbh_cm: 95.0,
        sdi_max: 450.0,
        longevity_years: 140.0,
        bark_ratio: 0.88,
        bark_thickness_per_dbh: 0.078,
        wood_density_kg_m3: 470.0,
        green_mor_mpa: 50.3,
        root_depth_m: 1.8,
        root_anchorage_nm_per_kg: 118.0,
        crown_radius_a_m: 0.55,
        crown_radius_b_m_per_cm: 0.095,
        stem_allocation_base: 0.52,
        shade_height_priority: 1.25,
        t_min_c: 2.0,
        t_opt_c: 23.0,
        t_max_c: 40.0,
        k_vpd_per_kpa: 0.42,
        c_theta: 0.65,
        n_theta: 7.0,
        flood_tolerance: 0.42,
        chill_days_required: 15.0,
        budburst_gdd_5c: 180.0,
        late_frost_sensitivity: 0.30,
        winter_freeze_kill_c: -22.0,
        heat_stress_damage_c: 41.0,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.95,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.05,
            resin_defense: 0.44,
        },
    },
    // 2. Slash pine (Gulf / Atlantic Flatwoods)
    SpeciesBiology {
        species: SpeciesCode(111),
        common_name: "Slash pine",
        scientific_name: "Pinus elliottii",
        primary_region: TimberlandRegion::UsSouthCoastal,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.88,
        growth_rate_index: 1.22,
        light_extinction_k: 0.48,
        shade_tolerance: 0.22,
        par_half_sat_frac: 0.36,
        crown_prune_par_frac: 0.17,
        phototropic_plasticity: 0.52,
        sla_m2_per_kg: 4.5,
        leaf_to_sapwood_m2_per_cm2: 0.22,
        max_height_m: 34.0,
        max_dbh_cm: 85.0,
        sdi_max: 430.0,
        longevity_years: 130.0,
        bark_ratio: 0.87,
        bark_thickness_per_dbh: 0.085,
        wood_density_kg_m3: 540.0,
        green_mor_mpa: 60.0,
        root_depth_m: 1.5,
        root_anchorage_nm_per_kg: 112.0,
        crown_radius_a_m: 0.50,
        crown_radius_b_m_per_cm: 0.088,
        stem_allocation_base: 0.51,
        shade_height_priority: 1.22,
        t_min_c: 4.0,
        t_opt_c: 24.5,
        t_max_c: 41.0,
        k_vpd_per_kpa: 0.39,
        c_theta: 0.62,
        n_theta: 6.5,
        flood_tolerance: 0.68,
        chill_days_required: 5.0,
        budburst_gdd_5c: 160.0,
        late_frost_sensitivity: 0.45,
        winter_freeze_kill_c: -16.0,
        heat_stress_damage_c: 42.0,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.68,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.0,
            resin_defense: 0.62,
        },
    },
    // 3. Longleaf pine (Fire-adapted & SPB-resistant Coastal Plain champion)
    SpeciesBiology {
        species: SpeciesCode(121),
        common_name: "Longleaf pine",
        scientific_name: "Pinus palustris",
        primary_region: TimberlandRegion::UsSouthCoastal,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.70,
        growth_rate_index: 0.96,
        light_extinction_k: 0.46,
        shade_tolerance: 0.14,
        par_half_sat_frac: 0.42,
        crown_prune_par_frac: 0.20,
        phototropic_plasticity: 0.45,
        sla_m2_per_kg: 4.1,
        leaf_to_sapwood_m2_per_cm2: 0.21,
        max_height_m: 38.0,
        max_dbh_cm: 95.0,
        sdi_max: 400.0,
        longevity_years: 300.0,
        bark_ratio: 0.85,
        bark_thickness_per_dbh: 0.115,
        wood_density_kg_m3: 540.0,
        green_mor_mpa: 58.6,
        root_depth_m: 2.8,
        root_anchorage_nm_per_kg: 162.0,
        crown_radius_a_m: 0.60,
        crown_radius_b_m_per_cm: 0.090,
        stem_allocation_base: 0.47,
        shade_height_priority: 1.15,
        t_min_c: 3.0,
        t_opt_c: 24.0,
        t_max_c: 41.5,
        k_vpd_per_kpa: 0.34,
        c_theta: 0.72,
        n_theta: 7.5,
        flood_tolerance: 0.30,
        chill_days_required: 10.0,
        budburst_gdd_5c: 190.0,
        late_frost_sensitivity: 0.25,
        winter_freeze_kill_c: -19.0,
        heat_stress_damage_c: 42.5,
        fire_regen: FireRegenStrategy::GrassStageFireAdapted,
        pests: PestSusceptibility {
            spb_host: 0.14,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.0,
            resin_defense: 0.90,
        },
    },
    // 4. Shortleaf pine (Southern Piedmont / Ouachita / Ozarks)
    SpeciesBiology {
        species: SpeciesCode(110),
        common_name: "Shortleaf pine",
        scientific_name: "Pinus echinata",
        primary_region: TimberlandRegion::UsSouthPiedmont,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.72,
        growth_rate_index: 1.02,
        light_extinction_k: 0.50,
        shade_tolerance: 0.25,
        par_half_sat_frac: 0.35,
        crown_prune_par_frac: 0.16,
        phototropic_plasticity: 0.54,
        sla_m2_per_kg: 4.9,
        leaf_to_sapwood_m2_per_cm2: 0.23,
        max_height_m: 36.0,
        max_dbh_cm: 90.0,
        sdi_max: 420.0,
        longevity_years: 220.0,
        bark_ratio: 0.87,
        bark_thickness_per_dbh: 0.095,
        wood_density_kg_m3: 470.0,
        green_mor_mpa: 51.0,
        root_depth_m: 2.3,
        root_anchorage_nm_per_kg: 138.0,
        crown_radius_a_m: 0.50,
        crown_radius_b_m_per_cm: 0.092,
        stem_allocation_base: 0.49,
        shade_height_priority: 1.20,
        t_min_c: 0.0,
        t_opt_c: 21.5,
        t_max_c: 39.5,
        k_vpd_per_kpa: 0.36,
        c_theta: 0.74,
        n_theta: 7.5,
        flood_tolerance: 0.25,
        chill_days_required: 25.0,
        budburst_gdd_5c: 210.0,
        late_frost_sensitivity: 0.22,
        winter_freeze_kill_c: -28.0,
        heat_stress_damage_c: 41.0,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.92,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.05,
            resin_defense: 0.46,
        },
    },
    // 5. Sweetgum (Southern Bottomlands & Piedmont)
    SpeciesBiology {
        species: SpeciesCode(611),
        common_name: "Sweetgum",
        scientific_name: "Liquidambar styraciflua",
        primary_region: TimberlandRegion::UsSouthCoastal,
        habit: LeafHabit::DeciduousBroadleaf,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.68,
        growth_rate_index: 1.05,
        light_extinction_k: 0.58,
        shade_tolerance: 0.32,
        par_half_sat_frac: 0.30,
        crown_prune_par_frac: 0.13,
        phototropic_plasticity: 0.72,
        sla_m2_per_kg: 13.5,
        leaf_to_sapwood_m2_per_cm2: 0.34,
        max_height_m: 38.0,
        max_dbh_cm: 110.0,
        sdi_max: 390.0,
        longevity_years: 200.0,
        bark_ratio: 0.90,
        bark_thickness_per_dbh: 0.055,
        wood_density_kg_m3: 460.0,
        green_mor_mpa: 49.0,
        root_depth_m: 1.6,
        root_anchorage_nm_per_kg: 126.0,
        crown_radius_a_m: 0.70,
        crown_radius_b_m_per_cm: 0.118,
        stem_allocation_base: 0.46,
        shade_height_priority: 1.24,
        t_min_c: 3.0,
        t_opt_c: 23.0,
        t_max_c: 39.5,
        k_vpd_per_kpa: 0.46,
        c_theta: 0.62,
        n_theta: 6.5,
        flood_tolerance: 0.76,
        chill_days_required: 30.0,
        budburst_gdd_5c: 230.0,
        late_frost_sensitivity: 0.50,
        winter_freeze_kill_c: -24.0,
        heat_stress_damage_c: 41.0,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.45,
            resin_defense: 0.55,
        },
    },
    // 6. Yellow-poplar (Southern Appalachian / Piedmont Coves)
    SpeciesBiology {
        species: SpeciesCode(621),
        common_name: "Yellow-poplar",
        scientific_name: "Liriodendron tulipifera",
        primary_region: TimberlandRegion::UsSouthPiedmont,
        habit: LeafHabit::DeciduousBroadleaf,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.92,
        growth_rate_index: 1.28,
        light_extinction_k: 0.56,
        shade_tolerance: 0.25,
        par_half_sat_frac: 0.34,
        crown_prune_par_frac: 0.16,
        phototropic_plasticity: 0.78,
        sla_m2_per_kg: 15.0,
        leaf_to_sapwood_m2_per_cm2: 0.36,
        max_height_m: 48.0,
        max_dbh_cm: 140.0,
        sdi_max: 430.0,
        longevity_years: 250.0,
        bark_ratio: 0.90,
        bark_thickness_per_dbh: 0.068,
        wood_density_kg_m3: 400.0,
        green_mor_mpa: 41.4,
        root_depth_m: 1.9,
        root_anchorage_nm_per_kg: 122.0,
        crown_radius_a_m: 0.75,
        crown_radius_b_m_per_cm: 0.115,
        stem_allocation_base: 0.53,
        shade_height_priority: 1.32,
        t_min_c: 2.0,
        t_opt_c: 21.0,
        t_max_c: 37.5,
        k_vpd_per_kpa: 0.54,
        c_theta: 0.54,
        n_theta: 6.0,
        flood_tolerance: 0.20,
        chill_days_required: 45.0,
        budburst_gdd_5c: 220.0,
        late_frost_sensitivity: 0.65,
        winter_freeze_kill_c: -29.0,
        heat_stress_damage_c: 39.0,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.12,
            resin_defense: 0.60,
        },
    },
    // 7. White oak (Eastern Upland Hardwood)
    SpeciesBiology {
        species: SpeciesCode(802),
        common_name: "White oak",
        scientific_name: "Quercus alba",
        primary_region: TimberlandRegion::UsSouthPiedmont,
        habit: LeafHabit::DeciduousBroadleaf,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.48,
        growth_rate_index: 0.80,
        light_extinction_k: 0.60,
        shade_tolerance: 0.54,
        par_half_sat_frac: 0.24,
        crown_prune_par_frac: 0.10,
        phototropic_plasticity: 0.76,
        sla_m2_per_kg: 12.2,
        leaf_to_sapwood_m2_per_cm2: 0.30,
        max_height_m: 36.0,
        max_dbh_cm: 135.0,
        sdi_max: 370.0,
        longevity_years: 350.0,
        bark_ratio: 0.89,
        bark_thickness_per_dbh: 0.088,
        wood_density_kg_m3: 600.0,
        green_mor_mpa: 57.2,
        root_depth_m: 2.5,
        root_anchorage_nm_per_kg: 168.0,
        crown_radius_a_m: 0.85,
        crown_radius_b_m_per_cm: 0.132,
        stem_allocation_base: 0.44,
        shade_height_priority: 1.12,
        t_min_c: 1.0,
        t_opt_c: 20.5,
        t_max_c: 38.5,
        k_vpd_per_kpa: 0.38,
        c_theta: 0.72,
        n_theta: 7.0,
        flood_tolerance: 0.35,
        chill_days_required: 50.0,
        budburst_gdd_5c: 260.0,
        late_frost_sensitivity: 0.45,
        winter_freeze_kill_c: -34.0,
        heat_stress_damage_c: 40.5,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.90,
            resin_defense: 0.50,
        },
    },
    // 8. Northern red oak
    SpeciesBiology {
        species: SpeciesCode(833),
        common_name: "Northern red oak",
        scientific_name: "Quercus rubra",
        primary_region: TimberlandRegion::NortheastAcadian,
        habit: LeafHabit::DeciduousBroadleaf,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.62,
        growth_rate_index: 0.95,
        light_extinction_k: 0.59,
        shade_tolerance: 0.50,
        par_half_sat_frac: 0.25,
        crown_prune_par_frac: 0.11,
        phototropic_plasticity: 0.78,
        sla_m2_per_kg: 13.0,
        leaf_to_sapwood_m2_per_cm2: 0.32,
        max_height_m: 38.0,
        max_dbh_cm: 130.0,
        sdi_max: 380.0,
        longevity_years: 260.0,
        bark_ratio: 0.90,
        bark_thickness_per_dbh: 0.074,
        wood_density_kg_m3: 560.0,
        green_mor_mpa: 57.2,
        root_depth_m: 2.2,
        root_anchorage_nm_per_kg: 156.0,
        crown_radius_a_m: 0.80,
        crown_radius_b_m_per_cm: 0.128,
        stem_allocation_base: 0.47,
        shade_height_priority: 1.18,
        t_min_c: 0.0,
        t_opt_c: 19.5,
        t_max_c: 36.5,
        k_vpd_per_kpa: 0.42,
        c_theta: 0.68,
        n_theta: 6.8,
        flood_tolerance: 0.28,
        chill_days_required: 60.0,
        budburst_gdd_5c: 240.0,
        late_frost_sensitivity: 0.50,
        winter_freeze_kill_c: -37.0,
        heat_stress_damage_c: 39.0,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.92,
            resin_defense: 0.48,
        },
    },
    // 9. Baldcypress (Floodplain & Hurricane Champion)
    SpeciesBiology {
        species: SpeciesCode(221),
        common_name: "Baldcypress",
        scientific_name: "Taxodium distichum",
        primary_region: TimberlandRegion::UsSouthCoastal,
        habit: LeafHabit::DeciduousConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.65,
        growth_rate_index: 0.90,
        light_extinction_k: 0.48,
        shade_tolerance: 0.44,
        par_half_sat_frac: 0.28,
        crown_prune_par_frac: 0.12,
        phototropic_plasticity: 0.50,
        sla_m2_per_kg: 9.2,
        leaf_to_sapwood_m2_per_cm2: 0.28,
        max_height_m: 44.0,
        max_dbh_cm: 180.0,
        sdi_max: 520.0,
        longevity_years: 600.0,
        bark_ratio: 0.91,
        bark_thickness_per_dbh: 0.062,
        wood_density_kg_m3: 420.0,
        green_mor_mpa: 45.5,
        root_depth_m: 2.0,
        root_anchorage_nm_per_kg: 195.0,
        crown_radius_a_m: 0.65,
        crown_radius_b_m_per_cm: 0.088,
        stem_allocation_base: 0.48,
        shade_height_priority: 1.15,
        t_min_c: 4.0,
        t_opt_c: 24.5,
        t_max_c: 41.0,
        k_vpd_per_kpa: 0.44,
        c_theta: 0.50,
        n_theta: 5.5,
        flood_tolerance: 0.98,
        chill_days_required: 10.0,
        budburst_gdd_5c: 210.0,
        late_frost_sensitivity: 0.35,
        winter_freeze_kill_c: -22.0,
        heat_stress_damage_c: 42.0,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.0,
            resin_defense: 0.82,
        },
    },
    // 10. Douglas-fir (Pacific Northwest & Inland West Powerhouse)
    SpeciesBiology {
        species: SpeciesCode(202),
        common_name: "Douglas-fir",
        scientific_name: "Pseudotsuga menziesii",
        primary_region: TimberlandRegion::PacificNorthwest,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 2.15,
        growth_rate_index: 1.38,
        light_extinction_k: 0.54,
        shade_tolerance: 0.46,
        par_half_sat_frac: 0.26,
        crown_prune_par_frac: 0.11,
        phototropic_plasticity: 0.55,
        sla_m2_per_kg: 5.8,
        leaf_to_sapwood_m2_per_cm2: 0.36,
        max_height_m: 78.0,
        max_dbh_cm: 190.0,
        sdi_max: 600.0,
        longevity_years: 500.0,
        bark_ratio: 0.87,
        bark_thickness_per_dbh: 0.112,
        wood_density_kg_m3: 450.0,
        green_mor_mpa: 53.1,
        root_depth_m: 2.4,
        root_anchorage_nm_per_kg: 148.0,
        crown_radius_a_m: 0.55,
        crown_radius_b_m_per_cm: 0.075,
        stem_allocation_base: 0.56,
        shade_height_priority: 1.24,
        t_min_c: -2.0,
        t_opt_c: 17.5,
        t_max_c: 36.0,
        k_vpd_per_kpa: 0.48,
        c_theta: 0.66,
        n_theta: 7.0,
        flood_tolerance: 0.18,
        chill_days_required: 45.0,
        budburst_gdd_5c: 230.0,
        late_frost_sensitivity: 0.42,
        winter_freeze_kill_c: -32.0,
        heat_stress_damage_c: 39.5,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.12,
            spruce_budworm_host: 0.25,
            spongy_moth_host: 0.05,
            resin_defense: 0.60,
        },
    },
    // 11. Western hemlock (PNW Ultra-Shade-Tolerant Climax)
    SpeciesBiology {
        species: SpeciesCode(263),
        common_name: "Western hemlock",
        scientific_name: "Tsuga heterophylla",
        primary_region: TimberlandRegion::PacificNorthwest,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 2.05,
        growth_rate_index: 1.22,
        light_extinction_k: 0.62,
        shade_tolerance: 0.94,
        par_half_sat_frac: 0.12,
        crown_prune_par_frac: 0.04,
        phototropic_plasticity: 0.66,
        sla_m2_per_kg: 7.4,
        leaf_to_sapwood_m2_per_cm2: 0.44,
        max_height_m: 66.0,
        max_dbh_cm: 165.0,
        sdi_max: 680.0,
        longevity_years: 420.0,
        bark_ratio: 0.92,
        bark_thickness_per_dbh: 0.046,
        wood_density_kg_m3: 420.0,
        green_mor_mpa: 45.5,
        root_depth_m: 1.2,
        root_anchorage_nm_per_kg: 96.0,
        crown_radius_a_m: 0.50,
        crown_radius_b_m_per_cm: 0.072,
        stem_allocation_base: 0.54,
        shade_height_priority: 1.05,
        t_min_c: -2.0,
        t_opt_c: 15.5,
        t_max_c: 33.0,
        k_vpd_per_kpa: 0.60,
        c_theta: 0.52,
        n_theta: 6.0,
        flood_tolerance: 0.35,
        chill_days_required: 40.0,
        budburst_gdd_5c: 200.0,
        late_frost_sensitivity: 0.35,
        winter_freeze_kill_c: -28.0,
        heat_stress_damage_c: 36.5,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.15,
            spongy_moth_host: 0.0,
            resin_defense: 0.55,
        },
    },
    // 12. Sitka spruce (PNW Hyper-Maritime Fog Belt)
    SpeciesBiology {
        species: SpeciesCode(98),
        common_name: "Sitka spruce",
        scientific_name: "Picea sitchensis",
        primary_region: TimberlandRegion::PacificNorthwest,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 2.25,
        growth_rate_index: 1.42,
        light_extinction_k: 0.58,
        shade_tolerance: 0.72,
        par_half_sat_frac: 0.18,
        crown_prune_par_frac: 0.07,
        phototropic_plasticity: 0.54,
        sla_m2_per_kg: 6.2,
        leaf_to_sapwood_m2_per_cm2: 0.42,
        max_height_m: 76.0,
        max_dbh_cm: 210.0,
        sdi_max: 660.0,
        longevity_years: 500.0,
        bark_ratio: 0.93,
        bark_thickness_per_dbh: 0.040,
        wood_density_kg_m3: 370.0,
        green_mor_mpa: 39.3,
        root_depth_m: 1.3,
        root_anchorage_nm_per_kg: 118.0,
        crown_radius_a_m: 0.55,
        crown_radius_b_m_per_cm: 0.076,
        stem_allocation_base: 0.55,
        shade_height_priority: 1.12,
        t_min_c: -2.0,
        t_opt_c: 14.5,
        t_max_c: 31.0,
        k_vpd_per_kpa: 0.66,
        c_theta: 0.48,
        n_theta: 5.5,
        flood_tolerance: 0.58,
        chill_days_required: 35.0,
        budburst_gdd_5c: 170.0,
        late_frost_sensitivity: 0.40,
        winter_freeze_kill_c: -25.0,
        heat_stress_damage_c: 35.0,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.22,
            spongy_moth_host: 0.0,
            resin_defense: 0.62,
        },
    },
    // 13. Western redcedar
    SpeciesBiology {
        species: SpeciesCode(242),
        common_name: "Western redcedar",
        scientific_name: "Thuja plicata",
        primary_region: TimberlandRegion::PacificNorthwest,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.78,
        growth_rate_index: 1.04,
        light_extinction_k: 0.64,
        shade_tolerance: 0.90,
        par_half_sat_frac: 0.13,
        crown_prune_par_frac: 0.05,
        phototropic_plasticity: 0.60,
        sla_m2_per_kg: 6.8,
        leaf_to_sapwood_m2_per_cm2: 0.40,
        max_height_m: 62.0,
        max_dbh_cm: 200.0,
        sdi_max: 620.0,
        longevity_years: 700.0,
        bark_ratio: 0.92,
        bark_thickness_per_dbh: 0.044,
        wood_density_kg_m3: 310.0,
        green_mor_mpa: 35.9,
        root_depth_m: 1.5,
        root_anchorage_nm_per_kg: 124.0,
        crown_radius_a_m: 0.60,
        crown_radius_b_m_per_cm: 0.078,
        stem_allocation_base: 0.50,
        shade_height_priority: 1.06,
        t_min_c: -3.0,
        t_opt_c: 16.0,
        t_max_c: 34.0,
        k_vpd_per_kpa: 0.56,
        c_theta: 0.55,
        n_theta: 6.0,
        flood_tolerance: 0.65,
        chill_days_required: 40.0,
        budburst_gdd_5c: 195.0,
        late_frost_sensitivity: 0.30,
        winter_freeze_kill_c: -30.0,
        heat_stress_damage_c: 37.5,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.05,
            spongy_moth_host: 0.0,
            resin_defense: 0.85,
        },
    },
    // 14. Ponderosa pine (Inland West Drought & Fire Champion)
    SpeciesBiology {
        species: SpeciesCode(122),
        common_name: "Ponderosa pine",
        scientific_name: "Pinus ponderosa",
        primary_region: TimberlandRegion::InlandWest,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.58,
        growth_rate_index: 0.92,
        light_extinction_k: 0.45,
        shade_tolerance: 0.22,
        par_half_sat_frac: 0.38,
        crown_prune_par_frac: 0.18,
        phototropic_plasticity: 0.48,
        sla_m2_per_kg: 4.0,
        leaf_to_sapwood_m2_per_cm2: 0.22,
        max_height_m: 54.0,
        max_dbh_cm: 150.0,
        sdi_max: 420.0,
        longevity_years: 450.0,
        bark_ratio: 0.84,
        bark_thickness_per_dbh: 0.125,
        wood_density_kg_m3: 380.0,
        green_mor_mpa: 35.2,
        root_depth_m: 3.0,
        root_anchorage_nm_per_kg: 160.0,
        crown_radius_a_m: 0.55,
        crown_radius_b_m_per_cm: 0.082,
        stem_allocation_base: 0.46,
        shade_height_priority: 1.15,
        t_min_c: -4.0,
        t_opt_c: 18.5,
        t_max_c: 39.0,
        k_vpd_per_kpa: 0.28,
        c_theta: 0.80,
        n_theta: 8.0,
        flood_tolerance: 0.12,
        chill_days_required: 55.0,
        budburst_gdd_5c: 220.0,
        late_frost_sensitivity: 0.20,
        winter_freeze_kill_c: -39.0,
        heat_stress_damage_c: 42.0,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.78,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.0,
            resin_defense: 0.58,
        },
    },
    // 15. Lodgepole pine (Inland West Serotinous / MPB Host)
    SpeciesBiology {
        species: SpeciesCode(108),
        common_name: "Lodgepole pine",
        scientific_name: "Pinus contorta",
        primary_region: TimberlandRegion::InlandWest,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.52,
        growth_rate_index: 0.88,
        light_extinction_k: 0.48,
        shade_tolerance: 0.18,
        par_half_sat_frac: 0.40,
        crown_prune_par_frac: 0.19,
        phototropic_plasticity: 0.52,
        sla_m2_per_kg: 4.4,
        leaf_to_sapwood_m2_per_cm2: 0.23,
        max_height_m: 34.0,
        max_dbh_cm: 75.0,
        sdi_max: 560.0,
        longevity_years: 180.0,
        bark_ratio: 0.92,
        bark_thickness_per_dbh: 0.042,
        wood_density_kg_m3: 380.0,
        green_mor_mpa: 37.9,
        root_depth_m: 1.6,
        root_anchorage_nm_per_kg: 108.0,
        crown_radius_a_m: 0.40,
        crown_radius_b_m_per_cm: 0.068,
        stem_allocation_base: 0.50,
        shade_height_priority: 1.28,
        t_min_c: -5.0,
        t_opt_c: 15.0,
        t_max_c: 34.5,
        k_vpd_per_kpa: 0.32,
        c_theta: 0.75,
        n_theta: 7.5,
        flood_tolerance: 0.38,
        chill_days_required: 70.0,
        budburst_gdd_5c: 180.0,
        late_frost_sensitivity: 0.15,
        winter_freeze_kill_c: -46.0,
        heat_stress_damage_c: 38.5,
        fire_regen: FireRegenStrategy::SerotinousConeBank,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.96,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.0,
            resin_defense: 0.36,
        },
    },
    // 16. Red pine (Lake States Plantation)
    SpeciesBiology {
        species: SpeciesCode(125),
        common_name: "Red pine",
        scientific_name: "Pinus resinosa",
        primary_region: TimberlandRegion::LakeStates,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.68,
        growth_rate_index: 1.04,
        light_extinction_k: 0.48,
        shade_tolerance: 0.24,
        par_half_sat_frac: 0.36,
        crown_prune_par_frac: 0.17,
        phototropic_plasticity: 0.46,
        sla_m2_per_kg: 4.6,
        leaf_to_sapwood_m2_per_cm2: 0.24,
        max_height_m: 36.0,
        max_dbh_cm: 85.0,
        sdi_max: 500.0,
        longevity_years: 250.0,
        bark_ratio: 0.89,
        bark_thickness_per_dbh: 0.075,
        wood_density_kg_m3: 410.0,
        green_mor_mpa: 40.0,
        root_depth_m: 2.1,
        root_anchorage_nm_per_kg: 136.0,
        crown_radius_a_m: 0.45,
        crown_radius_b_m_per_cm: 0.076,
        stem_allocation_base: 0.52,
        shade_height_priority: 1.22,
        t_min_c: -4.0,
        t_opt_c: 17.0,
        t_max_c: 35.0,
        k_vpd_per_kpa: 0.35,
        c_theta: 0.72,
        n_theta: 7.0,
        flood_tolerance: 0.16,
        chill_days_required: 70.0,
        budburst_gdd_5c: 200.0,
        late_frost_sensitivity: 0.18,
        winter_freeze_kill_c: -44.0,
        heat_stress_damage_c: 38.5,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.08,
            mpb_host: 0.15,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.08,
            resin_defense: 0.66,
        },
    },
    // 17. Eastern white pine (Lake States & Northeast)
    SpeciesBiology {
        species: SpeciesCode(129),
        common_name: "Eastern white pine",
        scientific_name: "Pinus strobus",
        primary_region: TimberlandRegion::NortheastAcadian,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.88,
        growth_rate_index: 1.18,
        light_extinction_k: 0.52,
        shade_tolerance: 0.56,
        par_half_sat_frac: 0.23,
        crown_prune_par_frac: 0.10,
        phototropic_plasticity: 0.62,
        sla_m2_per_kg: 6.2,
        leaf_to_sapwood_m2_per_cm2: 0.32,
        max_height_m: 48.0,
        max_dbh_cm: 130.0,
        sdi_max: 520.0,
        longevity_years: 350.0,
        bark_ratio: 0.90,
        bark_thickness_per_dbh: 0.072,
        wood_density_kg_m3: 340.0,
        green_mor_mpa: 33.8,
        root_depth_m: 1.9,
        root_anchorage_nm_per_kg: 128.0,
        crown_radius_a_m: 0.55,
        crown_radius_b_m_per_cm: 0.090,
        stem_allocation_base: 0.52,
        shade_height_priority: 1.18,
        t_min_c: -3.0,
        t_opt_c: 18.0,
        t_max_c: 35.5,
        k_vpd_per_kpa: 0.40,
        c_theta: 0.66,
        n_theta: 6.5,
        flood_tolerance: 0.30,
        chill_days_required: 65.0,
        budburst_gdd_5c: 215.0,
        late_frost_sensitivity: 0.25,
        winter_freeze_kill_c: -42.0,
        heat_stress_damage_c: 38.5,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.18,
            mpb_host: 0.0,
            spruce_budworm_host: 0.05,
            spongy_moth_host: 0.18,
            resin_defense: 0.55,
        },
    },
    // 18. Red spruce (Northeast / Acadian)
    SpeciesBiology {
        species: SpeciesCode(97),
        common_name: "Red spruce",
        scientific_name: "Picea rubens",
        primary_region: TimberlandRegion::NortheastAcadian,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.56,
        growth_rate_index: 0.86,
        light_extinction_k: 0.60,
        shade_tolerance: 0.84,
        par_half_sat_frac: 0.15,
        crown_prune_par_frac: 0.06,
        phototropic_plasticity: 0.50,
        sla_m2_per_kg: 5.5,
        leaf_to_sapwood_m2_per_cm2: 0.38,
        max_height_m: 34.0,
        max_dbh_cm: 85.0,
        sdi_max: 580.0,
        longevity_years: 320.0,
        bark_ratio: 0.92,
        bark_thickness_per_dbh: 0.045,
        wood_density_kg_m3: 370.0,
        green_mor_mpa: 41.4,
        root_depth_m: 1.0,
        root_anchorage_nm_per_kg: 92.0,
        crown_radius_a_m: 0.45,
        crown_radius_b_m_per_cm: 0.070,
        stem_allocation_base: 0.50,
        shade_height_priority: 1.08,
        t_min_c: -4.0,
        t_opt_c: 15.0,
        t_max_c: 32.0,
        k_vpd_per_kpa: 0.50,
        c_theta: 0.58,
        n_theta: 6.2,
        flood_tolerance: 0.44,
        chill_days_required: 75.0,
        budburst_gdd_5c: 190.0,
        late_frost_sensitivity: 0.35,
        winter_freeze_kill_c: -42.0,
        heat_stress_damage_c: 35.5,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.72,
            spongy_moth_host: 0.0,
            resin_defense: 0.52,
        },
    },
    // 19. Balsam fir (Northeast / Lake States Primary Spruce Budworm Host)
    SpeciesBiology {
        species: SpeciesCode(12),
        common_name: "Balsam fir",
        scientific_name: "Abies balsamea",
        primary_region: TimberlandRegion::NortheastAcadian,
        habit: LeafHabit::EvergreenConifer,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.54,
        growth_rate_index: 0.94,
        light_extinction_k: 0.62,
        shade_tolerance: 0.92,
        par_half_sat_frac: 0.13,
        crown_prune_par_frac: 0.05,
        phototropic_plasticity: 0.52,
        sla_m2_per_kg: 6.4,
        leaf_to_sapwood_m2_per_cm2: 0.40,
        max_height_m: 26.0,
        max_dbh_cm: 60.0,
        sdi_max: 560.0,
        longevity_years: 110.0,
        bark_ratio: 0.93,
        bark_thickness_per_dbh: 0.036,
        wood_density_kg_m3: 330.0,
        green_mor_mpa: 37.9,
        root_depth_m: 0.9,
        root_anchorage_nm_per_kg: 84.0,
        crown_radius_a_m: 0.42,
        crown_radius_b_m_per_cm: 0.068,
        stem_allocation_base: 0.50,
        shade_height_priority: 1.08,
        t_min_c: -5.0,
        t_opt_c: 14.5,
        t_max_c: 31.0,
        k_vpd_per_kpa: 0.54,
        c_theta: 0.56,
        n_theta: 6.0,
        flood_tolerance: 0.50,
        chill_days_required: 80.0,
        budburst_gdd_5c: 165.0,
        late_frost_sensitivity: 0.30,
        winter_freeze_kill_c: -46.0,
        heat_stress_damage_c: 34.5,
        fire_regen: FireRegenStrategy::ObligateSeeder,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.96,
            spongy_moth_host: 0.0,
            resin_defense: 0.32,
        },
    },
    // 20. Sugar maple (Lake States & Northeast Northern Hardwoods)
    SpeciesBiology {
        species: SpeciesCode(318),
        common_name: "Sugar maple",
        scientific_name: "Acer saccharum",
        primary_region: TimberlandRegion::LakeStates,
        habit: LeafHabit::DeciduousBroadleaf,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.50,
        growth_rate_index: 0.84,
        light_extinction_k: 0.65,
        shade_tolerance: 0.94,
        par_half_sat_frac: 0.12,
        crown_prune_par_frac: 0.04,
        phototropic_plasticity: 0.84,
        sla_m2_per_kg: 16.0,
        leaf_to_sapwood_m2_per_cm2: 0.38,
        max_height_m: 36.0,
        max_dbh_cm: 120.0,
        sdi_max: 410.0,
        longevity_years: 320.0,
        bark_ratio: 0.91,
        bark_thickness_per_dbh: 0.052,
        wood_density_kg_m3: 560.0,
        green_mor_mpa: 64.8,
        root_depth_m: 1.8,
        root_anchorage_nm_per_kg: 152.0,
        crown_radius_a_m: 0.78,
        crown_radius_b_m_per_cm: 0.125,
        stem_allocation_base: 0.45,
        shade_height_priority: 1.06,
        t_min_c: -2.0,
        t_opt_c: 17.5,
        t_max_c: 34.0,
        k_vpd_per_kpa: 0.52,
        c_theta: 0.58,
        n_theta: 6.5,
        flood_tolerance: 0.22,
        chill_days_required: 75.0,
        budburst_gdd_5c: 210.0,
        late_frost_sensitivity: 0.55,
        winter_freeze_kill_c: -42.0,
        heat_stress_damage_c: 36.5,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.28,
            resin_defense: 0.55,
        },
    },
    // 21. Quaking aspen (Lake States & Inland West Pioneer Clonal Resprouter)
    SpeciesBiology {
        species: SpeciesCode(746),
        common_name: "Quaking aspen",
        scientific_name: "Populus tremuloides",
        primary_region: TimberlandRegion::LakeStates,
        habit: LeafHabit::DeciduousBroadleaf,
        evidence: EvidenceClass::Assumed,
        quantum_efficiency_g_per_mj: 1.98,
        growth_rate_index: 1.32,
        light_extinction_k: 0.52,
        shade_tolerance: 0.12,
        par_half_sat_frac: 0.42,
        crown_prune_par_frac: 0.21,
        phototropic_plasticity: 0.80,
        sla_m2_per_kg: 14.2,
        leaf_to_sapwood_m2_per_cm2: 0.33,
        max_height_m: 30.0,
        max_dbh_cm: 68.0,
        sdi_max: 440.0,
        longevity_years: 95.0,
        bark_ratio: 0.92,
        bark_thickness_per_dbh: 0.038,
        wood_density_kg_m3: 350.0,
        green_mor_mpa: 35.2,
        root_depth_m: 1.5,
        root_anchorage_nm_per_kg: 112.0,
        crown_radius_a_m: 0.55,
        crown_radius_b_m_per_cm: 0.102,
        stem_allocation_base: 0.51,
        shade_height_priority: 1.35,
        t_min_c: -4.0,
        t_opt_c: 17.0,
        t_max_c: 34.5,
        k_vpd_per_kpa: 0.48,
        c_theta: 0.62,
        n_theta: 6.5,
        flood_tolerance: 0.34,
        chill_days_required: 75.0,
        budburst_gdd_5c: 175.0,
        late_frost_sensitivity: 0.35,
        winter_freeze_kill_c: -48.0,
        heat_stress_damage_c: 37.0,
        fire_regen: FireRegenStrategy::Resprouter,
        pests: PestSusceptibility {
            spb_host: 0.0,
            mpb_host: 0.0,
            spruce_budworm_host: 0.0,
            spongy_moth_host: 0.86,
            resin_defense: 0.38,
        },
    },
];

/// Look up a built-in US commercial species biophysical profile by USFS FIA `SpeciesCode`.
pub fn lookup_species(code: SpeciesCode) -> Option<&'static SpeciesBiology> {
    US_TIMBERLAND_SPECIES.iter().find(|sp| sp.species == code)
}

/// Return all built-in species primarily associated with `region`.
pub fn species_in_region(region: TimberlandRegion) -> Vec<&'static SpeciesBiology> {
    US_TIMBERLAND_SPECIES
        .iter()
        .filter(|sp| sp.primary_region == region)
        .collect()
}
