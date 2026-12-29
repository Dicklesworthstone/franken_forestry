//! Mechanistic, `BitwisePortable` biophysical tree growth and coupled disturbance subsystem.
//!
//! Models individual-tree & stand forest dynamics across nine major US commercial timberland
//! regions using published ecological/physical equations (`FormLineage::ProcessPhysiology`,
//! `EvidenceClass::Assumed` until calibrated on pinned FIA/MTBS/IDS corpora):
//!
//! - [`species`]: 30 US commercial tree species (`SpeciesBiology`, official USFS FIA `SPCD`)
//!   with species-specific growth vigor, shade tolerance, light extinction, phototropic
//!   plasticity, bark thickness, green MOR, root anchorage, drought/VPD/flood/freeze/heat
//!   thresholds, fire regeneration strategy, and pest host vulnerability.
//! - [`topography`]: Actual US government survey topography (USGS 3DEP DEM slope/aspect/8-sector
//!   horizon shading/TWI/TPI/TOPEX + USDA NRCS SSURGO soils + USFS ECOMAP07), exact inclined-plane
//!   solar geometry, 8-sector sky PAR, adiabatic lapse rate, and cold-air drainage.
//! - [`phototropism`]: 20-layer vertical Beer–Lambert PAR attenuation + 8-sector neighbor/edge
//!   shadow cones, persistent auxin/gravitropic stem lean, asymmetric 8-sector branch elongation,
//!   lateral crown centroid foraging, and dynamic lower-crown self-pruning.
//! - [`teleconnections`]: Gulf Stream North Wall / SST anomaly, AMO, ENSO ONI, NAO, and PDO
//!   regional climate & hazard coupling (modulating coastal warmth, SPB winter kills, hurricanes,
//!   droughts, and snowpack).
//! - [`weather_hydrology`]: 12-month topographic hydrology, canopy interception, SSURGO soil water
//!   bucket, drought cavitation, growing-season flood root hypoxia, VPD stomatal closure,
//!   heatwaves, winter chilling, GDD budburst, late-spring frost, and winter freeze embolism.
//! - [`disturbances`]: Coupled multi-hazard mechanics — Raupach (1994) / ForestGALES windthrow &
//!   snapping with wet-soil anchorage collapse & phototropic lean leverage, freezing-rain ice
//!   glaze, slope-amplified Byram/Van Wagner/Ryan–Reinhardt wildfire, and Southern Pine Beetle
//!   (with `-16°C` winter thermal mortality gate), Mountain Pine Beetle, Eastern Spruce Budworm,
//!   and Spongy Moth.
//! - [`engine`]: Unified [`BiophysicalStandModel`], [`BiophysicalClimateMember`] (`GrowthModel`
//!   adapter), `BoundFiveYearTerms` / `StandViewMut` integration, and canonical
//!   [`BiophysicalRenderFrame`] exports for photorealistic 3D forest visualization.

pub mod disturbances;
pub mod engine;
pub mod phototropism;
pub mod quantities;
pub mod species;
pub mod teleconnections;
pub mod topography;
pub mod weather_hydrology;

pub use disturbances::{
    DisturbanceForcing, DisturbanceSummary, FireForcing, HAZARD_DROUGHT, HAZARD_FLOOD_ANOXIA,
    HAZARD_FREEZE_EMBOLISM, HAZARD_HEATWAVE, HAZARD_ICE_STORM, HAZARD_NONE, HAZARD_WILDFIRE,
    HAZARD_WIND_SNAP, HAZARD_WIND_UPROOT, PestForcing, StormForcing, TreeDisturbanceInput,
    TreeDisturbanceOutcome, evaluate_disturbances, hwa_winter_survival_fraction,
    mpb_winter_survival_fraction, spb_winter_survival_fraction,
};
pub use engine::{
    BIOPHYSICAL_CLIMATE_MEMBER_ID, BIOPHYSICAL_FORCING_DOMAIN, BIOPHYSICAL_RENDER_FRAME_DOMAIN,
    BiophysicalClimateMember, BiophysicalRenderFrame, BiophysicalStandModel,
    BiophysicalStandState, BiophysicalStepReport, BiophysicalTreeStep, BiophysicalYearDrivers,
    DecodedBiophysicalForcing, ForcingUnknownPolicy, TreeRenderSnapshot,
    decode_biophysical_forcing_bundle,
};
pub use phototropism::{
    CanopyGapBoundary, CanopyLightSummary, TreeLightInput, TreeLightOutcome, TreePhototropism,
    deterministic_plot_positions, solve_canopy_phototropism,
};
pub use quantities::{
    ElevationM, Lai, LatitudeDeg, LightFraction, LongitudeDeg, ParMjM2Yr, PlotM, SoilFertility,
    SoilWaterMm, StepYears, TempC, XylemPsiMpa,
};
pub use species::{
    CrownForm, FireRegenStrategy, LeafHabit, PestGuild, PestSusceptibility, SpeciesBiology,
    TimberlandRegion, US_TIMBERLAND_SPECIES, lookup_species, species_in_region,
};
pub use teleconnections::{
    OceanAtmosphereState, TeleconnectionModifiers, evaluate_teleconnections,
};
pub use topography::{
    DAYS_IN_MONTH, MONTH_MID_DOY, SECTOR_AZIMUTH_DEG, SoilDrainageClass, SoilProfile,
    TopographicMicroclimate, TopographicSite, UsTimberlandBenchmark,
    compute_topographic_microclimate, us_timberland_atlas,
};
pub use weather_hydrology::{
    AnnualClimateForcing, HydrologyOpeningState, SpeciesPhysiologyResponse, StandHydrologySummary,
    evaluate_species_physiology, solve_stand_hydrology, solve_stand_hydrology_with_state,
};
