//! Comprehensive biophysical tree growth, phototropism, US topography, Gulf Stream /
//! teleconnections, hydrology/flood/drought/heat/cold, and multi-hazard disturbance tests
//! (pure K1, `BitwisePortable`).

use std::collections::BTreeMap;
use std::str::FromStr;

use fforest_core::data_contract::{DbhProtocol, EcoUnitCode, FvsSnEcoUnit, PackedDamage, SpeciesCode};
use fforest_core::ids::{
    ClaimId, ClaimRef, ClimateDrawRef, Digest32, FamilyDigest, HostId, LandbaseId, MemberId,
    ParamVecRef, RealizationIdx, RegionId, StandId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::rand::seed_root;
use fforest_core::refusal::{REF_218, REF_700};
use fforest_core::time::{DayOfYear, ForestTime, GrowthCalendar};
use fforest_core::units::{Known, Ratio};
use fforest_growth::biophysical::{
    AnnualClimateForcing, BIOPHYSICAL_CLIMATE_MEMBER_ID, BiophysicalClimateMember,
    BiophysicalRenderFrame, BiophysicalStandModel, BiophysicalStandState, BiophysicalYearDrivers,
    CanopyGapBoundary, DisturbanceForcing, FireForcing, HAZARD_FLOOD_ANOXIA, HAZARD_ICE_STORM,
    HAZARD_WILDFIRE, HAZARD_WIND_UPROOT, HydrologyOpeningState, Lai, LightFraction,
    OceanAtmosphereState, ParMjM2Yr, PestForcing, PestGuild, PlotM, SoilFertility, SoilProfile,
    SoilWaterMm, StepYears, StormForcing, TeleconnectionModifiers, TempC, TimberlandRegion,
    TopographicSite, TreeDisturbanceInput, TreeLightInput, TreePhototropism, US_TIMBERLAND_SPECIES,
    XylemPsiMpa, compute_topographic_microclimate, evaluate_disturbances,
    evaluate_species_physiology, evaluate_teleconnections, hwa_winter_survival_fraction,
    lookup_species, solve_canopy_phototropism, solve_stand_hydrology,
    solve_stand_hydrology_with_state, spb_winter_survival_fraction, species_in_region,
    us_timberland_atlas,
};
use fforest_growth::families::{
    AxisSelection, CoherenceMode, DdsChain, DdsIn2, FluxAxis, GrowthModel, PartialCycleLaw,
    SelectionContext, StepOverride, StepRefusal, WorldDraw, step_selection,
};
use fforest_growth::projection::StepContext;
use fforest_growth::state::{
    EnvPeriod, ListKey, ObsBiasDraw, PackedDefect, PackedOrigin, Period, ProductVec, RecordStage,
    SiteDraw, StagedRecord, StandMeta, StandViewMut, StepWitness, TreeListKey, TreeOrigin,
    TreeRecord, WorldTreeSlab,
};

fn ts(s: &str) -> ForestTime {
    ForestTime::from_str(s).expect("valid timestamp")
}

fn flat_south_site() -> TopographicSite {
    TopographicSite {
        region: TimberlandRegion::UsSouthCoastal,
        latitude_deg: 31.2,
        longitude_deg: -93.8,
        elevation_m: 65.0,
        climate_ref_elevation_m: 65.0,
        slope_ratio: 0.03,
        aspect_deg: Some(180.0),
        horizon_deg: [2.0; 8],
        twi: 8.5,
        tpi_m: 0.0,
        topex_shelter_deg: 2.0,
        windward_edge_dist_m: None,
        windward_edge_azimuth_deg: None,
        edge_acclimation_years: 10.0,
        floodplain_exposure: 0.05,
        soil: SoilProfile::upland_loam(),
        eco_unit: Known::Is(EcoUnitCode("232Fa".to_owned())),
    }
}

fn tree_rec(rec_id: u32, spcd: u16, dbh_in: f32, ht_ft: f32, tpa: f32, cr_pct: u8) -> TreeRecord {
    TreeRecord {
        rec_id,
        species: spcd,
        origin: PackedOrigin::new(TreeOrigin::Planted, 112).unwrap(),
        dbh_in,
        ht_ft,
        tpa,
        cr_pct,
        defect: 0,
        damage: 0,
    }
}

#[test]
fn species_library_validates_all_regions_and_shade_growth_order() {
    assert_eq!(US_TIMBERLAND_SPECIES.len(), 30);
    for sp in &US_TIMBERLAND_SPECIES {
        sp.validate().expect("built-in species must validate");
    }
    for region in TimberlandRegion::ALL {
        assert!(
            !species_in_region(region).is_empty(),
            "region {region:?} must have species"
        );
    }

    let loblolly = lookup_species(SpeciesCode(131)).unwrap();
    let hemlock = lookup_species(SpeciesCode(263)).unwrap();
    let white_oak = lookup_species(SpeciesCode(802)).unwrap();
    let aspen = lookup_species(SpeciesCode(746)).unwrap();

    // Under deep understory shade (10% PAR), shade-tolerant western hemlock thrives while
    // shade-intolerant loblolly and quaking aspen are severely light-limited.
    let shade = LightFraction(0.10);
    assert!(hemlock.light_response(shade) > 0.35);
    assert!(hemlock.light_response(shade) > 3.0 * loblolly.light_response(shade));
    assert!(hemlock.light_response(shade) > 4.0 * aspen.light_response(shade));

    // Fast timber pines outgrow slow-growing white oak in growth vigor index.
    assert!(loblolly.growth_rate_index > white_oak.growth_rate_index);
}

#[test]
fn topography_slope_aspect_horizon_and_lapse_rate_diverge_physically() {
    let south_ridge = TopographicSite {
        region: TimberlandRegion::UsSouthPiedmont,
        latitude_deg: 36.0,
        longitude_deg: -82.5,
        elevation_m: 950.0,
        climate_ref_elevation_m: 450.0,
        slope_ratio: 0.42,
        aspect_deg: Some(180.0),
        horizon_deg: [3.0; 8],
        twi: 5.0,
        tpi_m: 45.0,
        topex_shelter_deg: 2.0,
        windward_edge_dist_m: None,
        windward_edge_azimuth_deg: None,
        edge_acclimation_years: 10.0,
        floodplain_exposure: 0.0,
        soil: SoilProfile::rocky_ridge(),
        eco_unit: Known::Is(EcoUnitCode("M221Dc".to_owned())),
    };
    let north_cove = TopographicSite {
        aspect_deg: Some(0.0),
        horizon_deg: [18.0, 26.0, 34.0, 28.0, 22.0, 28.0, 34.0, 24.0],
        twi: 12.5,
        tpi_m: -40.0,
        topex_shelter_deg: 26.0,
        soil: SoilProfile::upland_loam(),
        ..south_ridge.clone()
    };

    let m_south = compute_topographic_microclimate(&south_ridge);
    let m_north = compute_topographic_microclimate(&north_cove);

    // Steep south ridge receives far more winter/annual solar energy & VPD than shaded north cove.
    assert!(m_south.monthly_insolation_ratio[0] > m_north.monthly_insolation_ratio[0] * 1.8);
    assert!(m_south.aspect_vpd_multiplier > m_north.aspect_vpd_multiplier + 0.15);
    assert!(m_north.twi_moisture_multiplier > m_south.twi_moisture_multiplier + 0.30);
    assert!(m_south.wind_exposure_multiplier > m_north.wind_exposure_multiplier + 0.25);
    // +500m elevation lapse rate = -3.25°C; concave cove pools cold air while convex ridge drains it.
    assert!((m_south.elevation_temp_offset_c - (-3.25)).abs() < 1e-6);
    assert!(m_north.cold_air_drainage_c < -1.0);
    assert!(m_south.cold_air_drainage_c > 0.5);
    // Southern compass sector (idx 4) receives more growing-season sky PAR than Northern sector (idx 0) at 36°N.
    assert!(m_south.directional_sky_par[4] > m_south.directional_sky_par[0]);
}

#[test]
fn phototropism_bends_stem_and_elongates_branches_toward_canopy_gap_and_sun() {
    let site = flat_south_site();
    let topo = compute_topographic_microclimate(&site);
    let loblolly = lookup_species(SpeciesCode(131)).unwrap();
    let poplar = lookup_species(SpeciesCode(621)).unwrap();

    // Place a dominant tall tree 3 m directly NORTH of a shorter tree, plus a bright canopy opening due SOUTH!
    let inputs = [
        TreeLightInput {
            rec_id: 1,
            species: loblolly,
            dbh_in: 14.0,
            ht_ft: 82.0,
            tpa: 90.0,
            cr_pct: 48,
        },
        TreeLightInput {
            rec_id: 2,
            species: poplar,
            dbh_in: 6.5,
            ht_ft: 44.0,
            tpa: 60.0,
            cr_pct: 55,
        },
    ];
    let mut states = [
        TreePhototropism::upright(PlotM(20.0), PlotM(23.0)), // Tall blocker directly North (+y)
        // Target tree shaded on North, open to South (-y)
        TreePhototropism::upright(PlotM(20.0), PlotM(20.0)),
    ];
    let south_gap = Some(CanopyGapBoundary {
        open_azimuth_deg: 180.0,
        edge_openness: 0.9,
        distance_m: 4.0,
    });

    let mut last_summary = None;
    for _year in 0..8 {
        let sum = solve_canopy_phototropism(
            &inputs,
            &states,
            &topo,
            ParMjM2Yr(2600.0),
            south_gap,
            StepYears(1.0),
        ).unwrap();
        states[0] = sum.trees[0].phototropism;
        states[1] = sum.trees[1].phototropism;
        last_summary = Some(sum);
    }
    let final_sum = last_summary.unwrap();
    let target = final_sum.trees[1];

    // Target tree leans noticeably toward South (azimuth near pi ≈ 3.14 rad, negative north crown offset).
    assert!(
        target.phototropism.stem_lean_rad > 0.04,
        "expected phototropic lean > 0.04 rad, got {}",
        target.phototropism.stem_lean_rad
    );
    let az_deg = target.phototropism.stem_lean_azimuth_rad * (180.0 / std::f64::consts::PI);
    assert!(
        (az_deg - 180.0).abs() < 25.0,
        "expected southward phototropic lean (~180°), got {az_deg:.1}°"
    );
    // South branch sector (idx 4) extends further than shaded North sector (idx 0)!
    assert!(target.phototropism.sector_reach_ratio[4] > target.phototropism.sector_reach_ratio[0] + 0.15);
    assert!(target.phototropism.crown_offset_y_m < -0.3);
    // Asymmetric phototropic foraging captures strictly positive extra light!
    assert!(target.foraging_light_gain > 0.01);
}

#[test]
fn gulf_stream_and_teleconnections_modulate_regional_climate_and_spb_winter_gate() {
    let neutral = evaluate_teleconnections(
        TimberlandRegion::UsSouthCoastal,
        &OceanAtmosphereState::neutral(),
    )
    .unwrap();
    assert_eq!(neutral, TeleconnectionModifiers::NEUTRAL);

    let warm_gs = evaluate_teleconnections(
        TimberlandRegion::UsSouthCoastal,
        &OceanAtmosphereState::warm_gulf_stream_hurricane_regime(),
    )
    .unwrap();
    let arctic_nao = evaluate_teleconnections(
        TimberlandRegion::UsSouthCoastal,
        &OceanAtmosphereState::arctic_outbreak_negative_nao(),
    )
    .unwrap();

    // Warm Gulf Stream raises coastal winter Tmin and strengthens tropical-cyclone gust forcing.
    assert!(warm_gs.winter_tmin_shift_c > 1.5);
    assert!(warm_gs.storm_gust_multiplier > 1.15);
    // Negative NAO + cool Gulf Stream plunges Eastern winter Tmin severely!
    assert!(arctic_nao.winter_tmin_shift_c < -3.0);

    // El Niño + positive PDO makes PNW drier/warmer & raises western wildfire weather, while making US South wetter!
    let pnw_en = evaluate_teleconnections(
        TimberlandRegion::PacificNorthwest,
        &OceanAtmosphereState::el_nino_positive_pdo(),
    )
    .unwrap();
    let se_en = evaluate_teleconnections(
        TimberlandRegion::UsSouthCoastal,
        &OceanAtmosphereState::el_nino_positive_pdo(),
    )
    .unwrap();
    assert!(pnw_en.precip_multiplier < 0.85);
    assert!(pnw_en.fire_weather_multiplier > 1.45);
    assert!(se_en.precip_multiplier > 1.10);

    // Verify SPB winter thermal gate (-16°C LT50).
    assert!(spb_winter_survival_fraction(TempC(-6.0)) > 0.99);
    assert!((spb_winter_survival_fraction(TempC(-16.0)) - 0.50).abs() < 1e-6);
    assert!(spb_winter_survival_fraction(TempC(-21.0)) < 0.04);
}

#[test]
fn southern_pine_beetle_spares_hardwoods_and_crashes_under_arctic_cold_snap() {
    let site = flat_south_site();
    let model = BiophysicalStandModel::new(site.clone()).unwrap();

    // Overstocked mixed stand: dense loblolly pine (131), longleaf pine (121), and white oak (802).
    let records = vec![
        tree_rec(1, 131, 10.5, 68.0, 210.0, 38), // Loblolly BA ≈ 126 ft²/ac!
        tree_rec(2, 121, 10.5, 64.0, 40.0, 42),  // High-resin Longleaf
        tree_rec(3, 802, 10.5, 62.0, 35.0, 52),  // Non-host White Oak
    ];

    // Drought year + warm Gulf Stream winter (-5°C) + active SPB outbreak.
    let mut drought_climate = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    for p in &mut drought_climate.precip_mm {
        *p *= 0.42;
    }
    for v in &mut drought_climate.vpd_kpa {
        *v *= 1.45;
    }
    drought_climate.annual_abs_tmin_c = -5.5;

    let spb_drivers_warm = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::warm_gulf_stream_hurricane_regime(),
        climate: drought_climate,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire: FireForcing::NONE,
            pests: PestForcing {
                spb_regional_pressure: 1.4,
                spb_neighbor_contagion: 0.9,
                ..PestForcing::ENDEMIC
            },
        },
        canopy_gap: None,
    };

    let mut st_warm = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &site, 42);
    let rep_warm = model
        .evaluate_records(&records, &mut st_warm, &spb_drivers_warm, StepYears(1.0))
        .unwrap();

    // Same drought + outbreak, EXCEPT hit by a deep -17°C base / negative-NAO Arctic Polar Vortex (effective < -20°C)!
    let mut cold_climate = drought_climate;
    cold_climate.annual_abs_tmin_c = -16.5;
    let spb_drivers_cold = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::arctic_outbreak_negative_nao(),
        climate: cold_climate,
        ..spb_drivers_warm.clone()
    };
    let mut st_cold = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &site, 42);
    let rep_cold = model
        .evaluate_records(&records, &mut st_cold, &spb_drivers_cold, StepYears(1.0))
        .unwrap();

    let lob_warm = rep_warm.trees[0];
    let ll_warm = rep_warm.trees[1];
    let oak_warm = rep_warm.trees[2];
    let lob_cold = rep_cold.trees[0];

    // Under warm winter + drought, SPB devastates dense loblolly, hits longleaf far less, and spares white oak completely!
    assert!(lob_warm.disturbance.spb_kill_prob > 0.35);
    assert!(lob_warm.disturbance.spb_kill_prob > 3.5 * ll_warm.disturbance.spb_kill_prob);
    assert_eq!(oak_warm.disturbance.spb_kill_prob, 0.0);
    assert_eq!(
        lob_warm.final_damage.hazard(),
        PestGuild::SouthernPineBeetle.packed_hazard_code()
    );

    // Under Arctic Polar Vortex cold snap, SPB winter survival plunges and loblolly SPB mortality collapses!
    assert!(rep_cold.disturbances.spb_winter_survival < 0.08);
    assert!(lob_cold.disturbance.spb_kill_prob < 0.05);
    assert!(lob_warm.disturbance.spb_kill_prob > 8.0 * lob_cold.disturbance.spb_kill_prob);
}

#[test]
fn hurricane_wet_soil_windthrow_and_ice_storm_breakage_couple_physically() {
    let mut site_dry = flat_south_site();
    site_dry.soil = SoilProfile::upland_loam();
    let mut site_wet_edge = flat_south_site();
    site_wet_edge.soil = SoilProfile::alluvial_floodplain();
    site_wet_edge.windward_edge_dist_m = Some(8.0);
    site_wet_edge.windward_edge_azimuth_deg = Some(160.0);
    site_wet_edge.edge_acclimation_years = 0.5;

    let topo_dry = compute_topographic_microclimate(&site_dry);
    let topo_wet = compute_topographic_microclimate(&site_wet_edge);

    let mut dry_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    for p in &mut dry_clim.precip_mm {
        *p *= 0.45;
    }
    let mut wet_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    for p in &mut wet_clim.precip_mm {
        *p *= 2.1;
    }
    wet_clim.river_flood_days = [6.0; 12];

    let hydro_dry = solve_stand_hydrology(
        &site_dry,
        &topo_dry,
        &dry_clim,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(3.5),
        SoilWaterMm(80.0),
    )
    .unwrap();
    let hydro_wet = solve_stand_hydrology(
        &site_wet_edge,
        &topo_wet,
        &wet_clim,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(3.5),
        SoilWaterMm(200.0),
    )
    .unwrap();
    assert!(hydro_wet.wet_root_anchorage < hydro_dry.wet_root_anchorage - 0.25);

    let loblolly = lookup_species(SpeciesCode(131)).unwrap();
    let tree = [TreeDisturbanceInput {
        rec_id: 1,
        species: loblolly,
        dbh_in: 11.0,
        ht_ft: 78.0,
        tpa: 180.0,
        cr_pct: 40,
        phototropism: TreePhototropism::upright(PlotM(10.0), PlotM(10.0)),
        growth_vigor: 0.9,
        prior_predisposition: 0.0,
    }];
    let hurricane = DisturbanceForcing {
        storm: StormForcing {
            peak_gust_m_s: 40.0,
            wind_from_azimuth_deg: 165.0,
            ice_radial_mm: 0.0,
        },
        fire: FireForcing::NONE,
        pests: PestForcing::ENDEMIC,
    };

    let d_dry = evaluate_disturbances(
        &tree,
        &site_dry,
        &topo_dry,
        &hydro_dry,
        &TeleconnectionModifiers::NEUTRAL,
        &hurricane,
    )
    .unwrap();
    let d_wet = evaluate_disturbances(
        &tree,
        &site_wet_edge,
        &topo_wet,
        &hydro_wet,
        &TeleconnectionModifiers::NEUTRAL,
        &hurricane,
    )
    .unwrap();

    // Uncapped Raupach roughness length z0 exceeds 1.0 m for a 24 m stand (no fs-atmo 1 m clamp!).
    assert!(d_dry.canopy_roughness_m > 1.0);
    assert!(d_wet.wind_edge_factor > 1.5);
    assert!(d_wet.trees[0].wind_uproot_prob > d_dry.trees[0].wind_uproot_prob + 0.25);
    assert_eq!(d_wet.trees[0].packed_damage.hazard(), HAZARD_WIND_UPROOT);

    // Freezing-rain ice storm breaks crowns & triggers HAZARD_ICE_STORM.
    let ice_forcing = DisturbanceForcing {
        storm: StormForcing {
            peak_gust_m_s: 15.0,
            wind_from_azimuth_deg: 45.0,
            ice_radial_mm: 24.0,
        },
        fire: FireForcing::NONE,
        pests: PestForcing::ENDEMIC,
    };
    let d_ice = evaluate_disturbances(
        &tree,
        &site_dry,
        &topo_dry,
        &hydro_dry,
        &TeleconnectionModifiers::NEUTRAL,
        &ice_forcing,
    )
    .unwrap();
    assert!(d_ice.trees[0].ice_kill_prob > 0.25);
    assert!(d_ice.trees[0].crown_loss_pct >= 15);
    assert_eq!(d_ice.trees[0].packed_damage.hazard(), HAZARD_ICE_STORM);
}

#[test]
fn fire_slope_amplification_bark_survival_and_serotiny_work_realistically() {
    let flat_west = TopographicSite {
        region: TimberlandRegion::InlandWest,
        latitude_deg: 46.5,
        longitude_deg: -114.0,
        elevation_m: 1350.0,
        climate_ref_elevation_m: 1350.0,
        slope_ratio: 0.0,
        aspect_deg: None,
        horizon_deg: [4.0; 8],
        twi: 7.5,
        tpi_m: 0.0,
        topex_shelter_deg: 4.0,
        windward_edge_dist_m: None,
        windward_edge_azimuth_deg: None,
        edge_acclimation_years: 10.0,
        floodplain_exposure: 0.0,
        soil: SoilProfile::rocky_ridge(),
        eco_unit: Known::Is(EcoUnitCode("M332Aa".to_owned())),
    };
    let steep_west = TopographicSite {
        slope_ratio: 0.50,
        aspect_deg: Some(210.0),
        ..flat_west.clone()
    };
    flat_west.validate().unwrap();

    let m_flat = BiophysicalStandModel::new(flat_west.clone()).unwrap();
    let m_steep = BiophysicalStandModel::new(steep_west.clone()).unwrap();

    let records = vec![
        tree_rec(1, 122, 16.0, 82.0, 50.0, 48), // Thick-barked Ponderosa pine
        tree_rec(2, 108, 10.0, 62.0, 90.0, 40), // Thin-barked serotinous Lodgepole pine
        tree_rec(3, 746, 9.0, 56.0, 60.0, 42),  // Thin-barked clonal-resprouting Quaking aspen
    ];

    let drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::el_nino_positive_pdo(),
        climate: AnnualClimateForcing::regional_baseline(TimberlandRegion::InlandWest),
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire: FireForcing {
                burned: true,
                base_fireline_intensity_kw_m: 480.0,
                fuel_load_multiplier: 1.15,
                burn_ambient_temp_c: 30.0,
            },
            pests: PestForcing::ENDEMIC,
        },
        canopy_gap: None,
    };

    let mut s_flat = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &flat_west, 7);
    let mut s_steep = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &steep_west, 7);
    let r_flat = m_flat
        .evaluate_records(&records, &mut s_flat, &drivers, StepYears(1.0))
        .unwrap();
    let r_steep = m_steep
        .evaluate_records(&records, &mut s_steep, &drivers, StepYears(1.0))
        .unwrap();

    // Upslope steep terrain intensifies fireline intensity & Van Wagner scorch height dramatically!
    assert!(r_steep.disturbances.effective_fireline_intensity_kw_m > 1.8 * r_flat.disturbances.effective_fireline_intensity_kw_m);
    assert!(r_steep.disturbances.fire_scorch_height_m > r_flat.disturbances.fire_scorch_height_m * 1.4);

    // Thick-barked ponderosa survives flat moderate fire far better than thin-barked lodgepole & aspen!
    assert!(r_flat.trees[0].disturbance.fire_kill_prob + 0.25 < r_flat.trees[1].disturbance.fire_kill_prob);
    assert_eq!(r_steep.trees[1].final_damage.hazard(), HAZARD_WILDFIRE);
    // Burning triggers serotinous cone pulse (lodgepole) and resprout pulse (aspen)!
    assert!(r_steep.disturbances.post_fire_serotiny_pulse > 0.15);
    assert!(r_steep.disturbances.post_fire_resprout_pulse > 0.15);
}

#[test]
fn floodplain_inundation_heatwaves_and_cold_spells_differentiate_species() {
    let mut flood_site = flat_south_site();
    flood_site.soil = SoilProfile::alluvial_floodplain();
    flood_site.floodplain_exposure = 0.90;
    flood_site.twi = 13.5;

    let model = BiophysicalStandModel::new(flood_site.clone()).unwrap();
    let records = vec![
        tree_rec(1, 221, 14.0, 74.0, 70.0, 45), // Baldcypress (flood_tolerance = 0.98)
        tree_rec(2, 621, 12.0, 72.0, 70.0, 45), // Yellow-poplar (flood_tolerance = 0.20)
    ];

    let mut flood_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    // Prolonged 75-day spring/summer river flood.
    flood_clim.river_flood_days = [4.0, 6.0, 10.0, 18.0, 22.0, 18.0, 12.0, 5.0, 2.0, 0.0, 2.0, 4.0];

    let drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::neutral(),
        climate: flood_clim,
        disturbance: DisturbanceForcing::QUIET,
        canopy_gap: None,
    };
    let mut st = BiophysicalStandState::initialize_for_records(&[1, 2], &flood_site, 99);
    let rep = model
        .evaluate_records(&records, &mut st, &drivers, StepYears(1.0))
        .unwrap();

    // Yellow-poplar suffers severe root anoxia mortality & HAZARD_FLOOD_ANOXIA while baldcypress survives!
    assert!(rep.hydrology.growing_season_flood_days > 60.0);
    assert!(rep.trees[1].physiology.flood_mortality_hazard > 0.30);
    assert_eq!(rep.trees[0].physiology.flood_mortality_hazard, 0.0);
    assert_eq!(rep.trees[1].final_damage.hazard(), HAZARD_FLOOD_ANOXIA);

    // Extreme cold snap (-24°C) injures subtropical slash pine (111) while sparing boreal red pine (125).
    let mut freeze_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthPiedmont);
    freeze_clim.annual_abs_tmin_c = -24.0;
    let hydro_f = solve_stand_hydrology(
        &flat_south_site(),
        model.microclimate(),
        &freeze_clim,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(3.0),
        SoilWaterMm(100.0),
    )
    .unwrap();
    let slash = lookup_species(SpeciesCode(111)).unwrap();
    let red_pine = lookup_species(SpeciesCode(125)).unwrap();
    let p_slash = evaluate_species_physiology(slash, &hydro_f, &freeze_clim, SoilFertility(0.6));
    let p_red = evaluate_species_physiology(red_pine, &hydro_f, &freeze_clim, SoilFertility(0.6));
    assert!(p_slash.freeze_mortality_hazard > 0.50);
    assert_eq!(p_red.freeze_mortality_hazard, 0.0);
}

#[test]
fn integrates_with_world_tree_slab_step_witness_climate_axis_and_render_frame() {
    let site = flat_south_site();
    let model = BiophysicalStandModel::new(site.clone()).unwrap();

    let key = TreeListKey {
        realization: 0,
        particle: 0,
        stand: StandId::new("bio-sabine-01").unwrap(),
    };
    let mut slab = WorldTreeSlab::new(vec![(
        key.clone(),
        vec![
            tree_rec(1, 131, 9.2, 58.0, 180.0, 48),
            tree_rec(2, 121, 10.4, 60.0, 60.0, 44),
            tree_rec(3, 611, 7.5, 48.0, 45.0, 54),
        ],
    )])
    .unwrap();

    let ctx = StepContext {
        world: WorldKind::Sim {
            world: WorldId(Digest32::derive("test/bio", b"w")),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32::derive("test/bio", b"f")),
                Digest32::derive("test/bio", b"t"),
                Vec::new(),
                HostId::new("sim-host").unwrap(),
            )
            .unwrap(),
        },
        landbase: LandbaseId(Digest32::derive("test/bio", b"lb")),
        calendar: GrowthCalendar::new(
            DayOfYear::new(10, 1).unwrap(),
            RegionId::new("south-bio").unwrap(),
        )
        .unwrap(),
        from: ts("2026-10-01T00:00:00.000000Z"),
        list: key.clone(),
    };

    let drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::neutral(),
        climate: AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal),
        disturbance: DisturbanceForcing::QUIET,
        canopy_gap: None,
    };
    let mut state = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &site, 123);

    // 1. Bind BoundFiveYearTerms & advance the WorldTreeSlab atomically!
    let (bound, rep) = model
        .bind_five_year_terms(&slab, &ctx, &mut state, &drivers)
        .unwrap();
    let adv = bound
        .advance(&mut slab, &ctx, 1, ts("2027-10-01T00:00:00.000000Z"))
        .unwrap();
    assert!(adv.projection.summary.gross_growth_ba_ft2_ac > 0.0);
    assert!(adv.projection.summary.closing_tpa < adv.projection.summary.opening_tpa);

    // 2. Step directly via `StandViewMut` and verify exact `StepWitness` conservation (INV-GROW-2)!
    let mut stage = RecordStage::with_capacity(2);
    stage.push(StagedRecord {
        rec_id: 1,
        species: SpeciesCode(131),
        origin: PackedOrigin::from_year(TreeOrigin::Planted, 2012).unwrap(),
        dbh_in: 9.0,
        ht_ft: 56.0,
        tpa: 180.0,
        cr_pct: 48,
        defect: PackedDefect(0),
        damage: PackedDamage::pack(0, 0, 0),
    });
    stage.push(StagedRecord {
        rec_id: 2,
        species: SpeciesCode(802),
        origin: PackedOrigin::from_year(TreeOrigin::Natural, 2005).unwrap(),
        dbh_in: 11.0,
        ht_ft: 62.0,
        tpa: 40.0,
        cr_pct: 55,
        defect: PackedDefect(0),
        damage: PackedDamage::pack(0, 0, 0),
    });
    let mut slab2 = WorldTreeSlab::from_lists(vec![(
        ListKey {
            r: RealizationIdx(0),
            j: 0,
            stand: StandId::new("bio-view-01").unwrap(),
        },
        stage,
    )])
    .unwrap();
    let mut meta = StandMeta {
        stand: StandId::new("bio-view-01").unwrap(),
        at: ts("2027-01-01T00:00:00.000000Z"),
        site: SiteDraw {
            site_index: ClaimRef {
                id: ClaimId(Digest32::derive("test/bio/si", b"1")),
                assessment: None,
            },
            site_index_ft: Known::Is(72.0),
            slope_permille: 30,
            slope_cos_aspect_permille: -30,
            slope_sin_aspect_permille: 0,
            eco_unit: Known::Is(EcoUnitCode("232Fa".to_owned())),
            fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".to_owned())),
        },
        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
        history: Default::default(),
    };
    let mut rec_stage = RecordStage::new();
    let mut st2 = BiophysicalStandState::initialize_for_records(&[1, 2], &site, 7);
    let dt1 = Period::new(ts("2027-01-01T00:00:00.000000Z"), 1).unwrap();
    let (witness, _) = {
        let mut view = slab2.stand_view_mut(0, &mut meta, &mut rec_stage).unwrap();
        model.step_stand_view(&mut view, &mut st2, &drivers, dt1).unwrap()
    };
    let mut wb = fforest_core::money::wide::WorkBudget::default();
    witness.validate(&mut wb).expect("StepWitness must close INV-GROW-2");

    // 3. Test GrowthModel::climate_multiplier via step_selection + neutralize == Some(Climate) -> bit-exact 1.0!
    struct ProbeDds;
    impl GrowthModel for ProbeDds {
        fn step(
            &self,
            ctl: &KernelCtl<'_>,
            s: &mut StandViewMut<'_>,
            w: &WorldDraw,
            ov: &StepOverride,
            env: &EnvPeriod,
            dt: Period,
        ) -> Result<StepWitness, StepRefusal> {
            self.step_with_dds(ctl, s, w, ov, env, dt, DdsChain::default())
        }
        fn partial_cycle(&self) -> Option<PartialCycleLaw> {
            Some(PartialCycleLaw::CompoundSurvivalLinearIncrements)
        }
        fn step_with_dds(
            &self,
            _ctl: &KernelCtl<'_>,
            _s: &mut StandViewMut<'_>,
            _w: &WorldDraw,
            ov: &StepOverride,
            _env: &EnvPeriod,
            _dt: Period,
            dds: DdsChain,
        ) -> Result<StepWitness, StepRefusal> {
            let eff = dds.apply(DdsIn2(10.0), ov.accretion_shift).0;
            Ok(StepWitness {
                opening: ProductVec([100.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                accretion: ProductVec([eff, 0.0, 0.0, 0.0, 0.0, 0.0]),
                mortality: ProductVec::ZERO,
                removals: ProductVec::ZERO,
                reclass_in: ProductVec::ZERO,
                reclass_out: ProductVec::ZERO,
                closing: ProductVec([100.0 + eff, 0.0, 0.0, 0.0, 0.0, 0.0]),
            })
        }
    }

    let clim_member = BiophysicalClimateMember::new(site.clone(), drivers.clone()).unwrap();
    let dg = ProbeDds;
    let clim_id = MemberId::new(BIOPHYSICAL_CLIMATE_MEMBER_ID).unwrap();
    let dg_id = MemberId::new("probe-dg").unwrap();
    let mut models: BTreeMap<MemberId, &dyn GrowthModel> = BTreeMap::new();
    models.insert(dg_id.clone(), &dg);
    models.insert(clim_id.clone(), &clim_member);

    let sel = AxisSelection::new(vec![
        (FluxAxis::DiameterGrowth, dg_id),
        (FluxAxis::Climate, clim_id),
    ])
    .unwrap();
    let w = WorldDraw {
        r: RealizationIdx(0),
        members: sel,
        coherence: CoherenceMode::CoherentJoint,
        params: ParamVecRef(Digest32::derive("test/bio", b"p")),
        biases: ObsBiasDraw::default(),
        spatial: None,
    };
    let env = EnvPeriod {
        period: dt1,
        climate: ClimateDrawRef(Digest32::derive("test/bio", b"c")),
    };
    let cancel = NeverCancel;
    let (_, seed) = seed_root("test/bio", 1);
    let ctl = KernelCtl {
        seed,
        now: ts("2027-01-01T00:00:00.000000Z"),
        budget: WorkBudget::ZERO,
        determinism: DeterminismClass::BitwisePortable,
        cancel: &cancel,
    };
    let ov_neut = StepOverride {
        neutralize: Some(FluxAxis::Climate),
        accretion_shift: Ratio::ONE,
        ..StepOverride::default()
    };
    let mut view = slab2.stand_view_mut(0, &mut meta, &mut rec_stage).unwrap();
    let wit_neut = step_selection(
        &models,
        &ctl,
        &mut view,
        &w,
        &ov_neut,
        &env,
        dt1,
        SelectionContext::default(),
    )
    .unwrap();
    assert_eq!(wit_neut.accretion.0[0].to_bits(), 10.0_f64.to_bits());

    // 4. Canonical render frame export is bit-identical across calls.
    let frame = BiophysicalRenderFrame::from_step(0, &site, &drivers, &rep);
    let (b1, d1) = frame.to_canonical_json_and_digest().unwrap();
    let (b2, d2) = frame.to_canonical_json_and_digest().unwrap();
    assert_eq!(b1, b2);
    assert_eq!(d1, d2);

    // 5. Invalid inputs & unknown species refuse cleanly with REF_218 / REF_700.
    let mut bad_site = site.clone();
    bad_site.latitude_deg = 95.0;
    assert_eq!(BiophysicalStandModel::new(bad_site).unwrap_err().code(), REF_218);
    let unknown_sp = [tree_rec(99, 9999, 8.0, 45.0, 50.0, 50)];
    let mut st_bad = BiophysicalStandState::initialize_for_records(&[99], &site, 1);
    assert_eq!(
        model
            .evaluate_records(&unknown_sp, &mut st_bad, &drivers, StepYears(1.0))
            .unwrap_err()
            .code(),
        REF_700
    );
}

#[test]
fn us_timberland_atlas_snowpack_north_vs_south_melt_and_redwood_fog_drip() {
    let atlas = us_timberland_atlas();
    assert_eq!(atlas.len(), 10);
    for b in &atlas {
        b.site.validate().expect("atlas benchmark site must validate");
        for &spcd in b.characteristic_species {
            assert!(
                lookup_species(SpeciesCode(spcd)).is_some(),
                "atlas benchmark {} species {} missing",
                b.slug,
                spcd
            );
        }
    }

    // Compare steep North vs South Montana Rockies subalpine slopes across a full water year
    // (Year 1 builds Nov-Dec snowpack carried into Year 2 spring melt):
    // South slope receives higher spring insolation and melts snowpack earlier than shaded North slope!
    let mut north_mt = atlas
        .iter()
        .find(|b| b.slug == "lolo-bitterroot-montana")
        .unwrap()
        .site
        .clone();
    north_mt.aspect_deg = Some(0.0);
    north_mt.elevation_m = 1950.0;
    let mut south_mt = north_mt.clone();
    south_mt.aspect_deg = Some(180.0);

    let clim_mt = AnnualClimateForcing::regional_baseline(TimberlandRegion::InlandWest);
    let north_topo = compute_topographic_microclimate(&north_mt);
    let south_topo = compute_topographic_microclimate(&south_mt);
    let h_north_y1 = solve_stand_hydrology_with_state(
        &north_mt,
        &north_topo,
        &clim_mt,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(3.2),
        HydrologyOpeningState {
            soil_water_mm: 70.0,
            snowpack_swe_mm: 0.0,
            stand_fog_capture: 0.0,
        },
    )
    .unwrap();
    let h_south_y1 = solve_stand_hydrology_with_state(
        &south_mt,
        &south_topo,
        &clim_mt,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(3.2),
        HydrologyOpeningState {
            soil_water_mm: 70.0,
            snowpack_swe_mm: 0.0,
            stand_fog_capture: 0.0,
        },
    )
    .unwrap();
    let h_north = solve_stand_hydrology_with_state(
        &north_mt,
        &north_topo,
        &clim_mt,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(3.2),
        HydrologyOpeningState {
            soil_water_mm: h_north_y1.closing_soil_water_mm,
            snowpack_swe_mm: h_north_y1.closing_snowpack_swe_mm,
            stand_fog_capture: 0.0,
        },
    )
    .unwrap();
    let h_south = solve_stand_hydrology_with_state(
        &south_mt,
        &south_topo,
        &clim_mt,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(3.2),
        HydrologyOpeningState {
            soil_water_mm: h_south_y1.closing_soil_water_mm,
            snowpack_swe_mm: h_south_y1.closing_snowpack_swe_mm,
            stand_fog_capture: 0.0,
        },
    )
    .unwrap();
    assert!(h_north.peak_snowpack_swe_mm > 180.0);
    assert!(h_south.peak_snowpack_swe_mm > 160.0);
    // Shaded North slope retains substantially more late-spring snowpack (April, idx 3) than sunlit South slope!
    assert!(
        h_north.monthly_snowpack_swe_mm[3] > h_south.monthly_snowpack_swe_mm[3] + 15.0,
        "north Apr SWE {} should exceed south Apr SWE {}",
        h_north.monthly_snowpack_swe_mm[3],
        h_south.monthly_snowpack_swe_mm[3]
    );

    // Coastal Redwood fog drip supplies substantial summer moisture during rainless Jul-Aug!
    let redwood_site = atlas
        .iter()
        .find(|b| b.slug == "humboldt-redwood-creek")
        .unwrap()
        .site
        .clone();
    let redwood_topo = compute_topographic_microclimate(&redwood_site);
    let redwood_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::CoastalRedwood);
    let h_fog = solve_stand_hydrology_with_state(
        &redwood_site,
        &redwood_topo,
        &redwood_clim,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(6.0),
        HydrologyOpeningState {
            soil_water_mm: 200.0,
            snowpack_swe_mm: 0.0,
            stand_fog_capture: 0.95,
        },
    )
    .unwrap();
    let h_nofog = solve_stand_hydrology_with_state(
        &redwood_site,
        &redwood_topo,
        &redwood_clim,
        &TeleconnectionModifiers::NEUTRAL,
        Lai(6.0),
        HydrologyOpeningState {
            soil_water_mm: 200.0,
            snowpack_swe_mm: 0.0,
            stand_fog_capture: 0.0,
        },
    )
    .unwrap();
    assert!(h_fog.annual_fog_drip_mm > 120.0);
    assert!(h_fog.monthly_rel_soil_water[7] > h_nofog.monthly_rel_soil_water[7] + 0.15);
}

#[test]
fn xylem_hydraulic_plc_nsc_carbon_starvation_and_reaction_wood_thigmomorphogenesis() {
    // Weibull xylem cavitation hits exact 50% at each species' P50, differentiating drought-hardy
    // incense-cedar (P50 = -4.4 MPa) from cavitation-vulnerable yellow-poplar (P50 = -1.9 MPa)!
    let cedar = lookup_species(SpeciesCode(81)).unwrap();
    let poplar = lookup_species(SpeciesCode(621)).unwrap();
    assert!((cedar.xylem_plc_from_psi(XylemPsiMpa(cedar.p50_mpa)) - 0.50).abs() < 1e-6);
    assert!((poplar.xylem_plc_from_psi(XylemPsiMpa(poplar.p50_mpa)) - 0.50).abs() < 1e-6);
    let dry = XylemPsiMpa(-2.6);
    assert!(poplar.xylem_plc_from_psi(dry) > cedar.xylem_plc_from_psi(dry) + 0.55);

    // Multi-year severe drought + defoliation depletes NSC reserves & elevates cumulative PLC!
    let site = flat_south_site();
    let model = BiophysicalStandModel::new(site.clone()).unwrap();
    let mut records = vec![
        tree_rec(1, 621, 10.0, 66.0, 80.0, 44), // Yellow-poplar (sensitive xylem)
        tree_rec(2, 802, 10.0, 58.0, 80.0, 48), // White oak (hardy xylem, spongy moth host)
    ];
    let mut drought_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    for p in &mut drought_clim.precip_mm {
        *p *= 0.28;
    }
    for v in &mut drought_clim.vpd_kpa {
        *v *= 1.65;
    }
    let drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::neutral(),
        climate: drought_clim,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire: FireForcing::NONE,
            pests: PestForcing {
                spongy_moth_pressure: 1.6,
                ..PestForcing::ENDEMIC
            },
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 180.0,
            edge_openness: 0.9,
            distance_m: 6.0,
        }),
    };
    let mut st = BiophysicalStandState::initialize_for_records(&[1, 2], &site, 19);
    let mut last = None;
    for _ in 0..4 {
        let rep = model
            .evaluate_records(&records, &mut st, &drivers, StepYears(1.0))
            .unwrap();
        for (r, s) in records.iter_mut().zip(&rep.trees) {
            r.dbh_in = s.closing_dbh_in as f32;
            r.ht_ft = s.closing_ht_ft as f32;
            r.tpa = s.closing_tpa as f32;
            r.cr_pct = s.closing_cr_pct;
        }
        last = Some(rep);
    }
    let rep = last.unwrap();
    // Yellow-poplar suffers far higher xylem PLC cavitation than white oak under severe drought!
    assert!(rep.trees[0].hydraulic_plc > rep.trees[1].hydraulic_plc + 0.30);
    // Sustained defoliation + drought draws down oak NSC carbon reserves noticeably below initial 0.80.
    assert!(rep.trees[1].nsc_reserve < 0.65);
    // Leaning edge trees accumulate non-zero reaction wood & wind-taper acclimation!
    assert!(rep.trees[0].phototropism.compression_wood_frac > 0.01);
    assert!(rep.trees[0].phototropism.wind_taper_acclimation > 0.10);
}

#[test]
fn hemlock_woolly_adelgid_winter_gate_and_appalachian_cove_response() {
    assert!(hwa_winter_survival_fraction(TempC(-12.0)) > 0.99);
    assert!((hwa_winter_survival_fraction(TempC(-22.0)) - 0.50).abs() < 1e-6);
    assert!(hwa_winter_survival_fraction(TempC(-27.0)) < 0.03);

    let cove = us_timberland_atlas()
        .into_iter()
        .find(|b| b.slug == "pisgah-appalachian-cove")
        .unwrap()
        .site;
    let model = BiophysicalStandModel::new(cove.clone()).unwrap();
    let records = vec![
        tree_rec(1, 261, 13.0, 74.0, 90.0, 64), // Eastern hemlock (prime HWA host)
        tree_rec(2, 762, 12.0, 76.0, 60.0, 50), // Black cherry (non-host)
    ];

    let mut warm_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::AppalachianCove);
    warm_clim.annual_abs_tmin_c = -12.0;
    let mut arctic_clim = warm_clim;
    arctic_clim.annual_abs_tmin_c = -24.5;

    let d_warm = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::warm_gulf_stream_hurricane_regime(),
        climate: warm_clim,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire: FireForcing::NONE,
            pests: PestForcing {
                hwa_regional_pressure: 1.5,
                ..PestForcing::ENDEMIC
            },
        },
        canopy_gap: None,
    };
    let d_cold = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::arctic_outbreak_negative_nao(),
        climate: arctic_clim,
        ..d_warm.clone()
    };

    let mut s1 = BiophysicalStandState::initialize_for_records(&[1, 2], &cove, 3);
    let mut s2 = BiophysicalStandState::initialize_for_records(&[1, 2], &cove, 3);
    let r_warm = model
        .evaluate_records(&records, &mut s1, &d_warm, StepYears(1.0))
        .unwrap();
    let r_cold = model
        .evaluate_records(&records, &mut s2, &d_cold, StepYears(1.0))
        .unwrap();

    // Under Gulf Stream winter warmth, HWA severely damages Eastern hemlock while sparing black cherry.
    assert!(r_warm.trees[0].disturbance.hwa_kill_prob > 0.25);
    assert_eq!(r_warm.trees[1].disturbance.hwa_kill_prob, 0.0);
    assert_eq!(
        r_warm.trees[0].final_damage.hazard(),
        PestGuild::HemlockWoollyAdelgid.packed_hazard_code()
    );
    // Under Arctic negative-NAO plunge (-29°C effective in cove!), HWA survival collapses!
    assert!(r_cold.disturbances.hwa_winter_survival < 0.02);
    assert!(r_cold.trees[0].disturbance.hwa_kill_prob < 0.02);
}

#[test]
fn compounding_beetle_to_wildfire_fuel_cascade_and_post_fire_regeneration_cohorts() {
    let site = us_timberland_atlas()
        .into_iter()
        .find(|b| b.slug == "lolo-bitterroot-montana")
        .unwrap()
        .site;
    let model = BiophysicalStandModel::new(site.clone()).unwrap();
    let base_records = vec![
        tree_rec(1, 122, 16.0, 82.0, 50.0, 48), // Ponderosa pine
        tree_rec(2, 108, 10.5, 64.0, 140.0, 40), // Lodgepole pine (MPB host + serotinous)
        tree_rec(3, 746, 8.5, 52.0, 70.0, 46),  // Quaking aspen (clonal resprouter)
    ];

    let mut dry_clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::InlandWest);
    for p in &mut dry_clim.precip_mm {
        *p *= 0.65;
    }

    // Path A: Stand hit by severe Mountain Pine Beetle wave first -> creates standing dead snag fuels!
    let mpb_drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::el_nino_positive_pdo(),
        climate: dry_clim,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire: FireForcing::NONE,
            pests: PestForcing {
                mpb_regional_pressure: 1.8,
                ..PestForcing::ENDEMIC
            },
        },
        canopy_gap: None,
    };
    let fire_drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::el_nino_positive_pdo(),
        climate: dry_clim,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire: FireForcing {
                burned: true,
                base_fireline_intensity_kw_m: 260.0,
                fuel_load_multiplier: 1.0,
                burn_ambient_temp_c: 31.0,
            },
            pests: PestForcing::ENDEMIC,
        },
        canopy_gap: None,
    };

    let mut rec_cascade = base_records.clone();
    let mut st_cascade = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &site, 77);
    let r_mpb = model
        .evaluate_records(&rec_cascade, &mut st_cascade, &mpb_drivers, StepYears(1.0))
        .unwrap();
    assert!(
        st_cascade.standing_dead_fuel_t_ha > 15.0,
        "MPB kill must accumulate standing dead snag fuel (got {})",
        st_cascade.standing_dead_fuel_t_ha
    );
    for (r, s) in rec_cascade.iter_mut().zip(&r_mpb.trees) {
        r.tpa = s.closing_tpa as f32;
    }
    let r_fire_after_mpb = model
        .evaluate_records(&rec_cascade, &mut st_cascade, &fire_drivers, StepYears(1.0))
        .unwrap();

    // Path B: Identical wildfire WITHOUT prior beetle-killed snag fuels.
    let mut st_clean = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &site, 77);
    let r_fire_clean = model
        .evaluate_records(&base_records, &mut st_clean, &fire_drivers, StepYears(1.0))
        .unwrap();

    // Dead beetle snags meaningfully amplify subsequent wildfire intensity!
    assert!(
        r_fire_after_mpb.disturbances.effective_fireline_intensity_kw_m
            > r_fire_clean.disturbances.effective_fireline_intensity_kw_m * 1.25,
        "beetle dead fuels must intensify fire: after_mpb={} clean={}",
        r_fire_after_mpb.disturbances.effective_fireline_intensity_kw_m,
        r_fire_clean.disturbances.effective_fireline_intensity_kw_m
    );

    // Post-fire regeneration spawns deterministic serotinous lodgepole + clonal aspen cohorts!
    let spawned = model.spawn_regeneration_cohorts(&mut rec_cascade, &mut st_cascade, &r_fire_after_mpb, 12);
    assert!(
        spawned.len() >= 2,
        "expected serotinous & resprout cohorts after fire, got {}",
        spawned.len()
    );
    assert!(spawned.iter().any(|r| r.species == 108)); // Serotinous lodgepole seedlings
    assert!(spawned.iter().any(|r| r.species == 746)); // Clonal aspen resprouts
}

#[test]
fn healthy_stands_exhibit_realistic_pipe_model_lai_positive_net_ba_growth_and_calm_montana_hydraulics() {
    // 1. Closed East Texas loblolly stand (BA ~120 ft²/ac) must yield realistic Shinozaki pipe-model
    // LAI (2.5..=5.5) and strictly positive net basal-area growth in a normal undisturbed year!
    let south_site = flat_south_site();
    let south_model = BiophysicalStandModel::new(south_site.clone()).unwrap();
    let south_records = vec![
        tree_rec(1, 131, 10.0, 62.0, 140.0, 44),
        tree_rec(2, 121, 10.5, 60.0, 50.0, 46),
        tree_rec(3, 802, 11.0, 58.0, 25.0, 54),
    ];
    let south_drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::neutral(),
        climate: AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal),
        disturbance: DisturbanceForcing::QUIET,
        canopy_gap: None,
    };
    let mut south_state = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &south_site, 55);
    let south_rep = south_model
        .evaluate_records(
            &south_records,
            &mut south_state,
            &south_drivers,
            StepYears(1.0),
        )
        .unwrap();
    assert!(
        (2.5..=5.5).contains(&south_rep.canopy.stand_lai),
        "expected realistic closed-canopy loblolly LAI in [2.5, 5.5], got {}",
        south_rep.canopy.stand_lai
    );
    assert!(
        south_rep.closing_ba_ft2_ac > south_rep.opening_ba_ft2_ac + 1.5,
        "healthy undisturbed loblolly stand must grow in net BA: open={} close={}",
        south_rep.opening_ba_ft2_ac,
        south_rep.closing_ba_ft2_ac
    );

    // 2. Normal baseline summer on Lolo/Bitterroot Montana Rockies must NOT trigger acute xylem
    // cavitation mortality (`mean_plc < 0.35`, positive net BA growth, zero calm-breeze windthrow!).
    let mt_site = us_timberland_atlas()
        .into_iter()
        .find(|b| b.slug == "lolo-bitterroot-montana")
        .unwrap()
        .site;
    let mt_model = BiophysicalStandModel::new(mt_site.clone()).unwrap();
    let mt_records = vec![
        tree_rec(1, 122, 15.8, 80.0, 35.0, 48),
        tree_rec(2, 73, 14.2, 82.0, 30.0, 44),
        tree_rec(3, 108, 9.2, 58.0, 60.0, 40),
    ];
    let mt_drivers = BiophysicalYearDrivers {
        ocean: OceanAtmosphereState::neutral(),
        climate: AnnualClimateForcing::regional_baseline(TimberlandRegion::InlandWest),
        disturbance: DisturbanceForcing::QUIET,
        canopy_gap: None,
    };
    let mut mt_state = BiophysicalStandState::initialize_for_records(&[1, 2, 3], &mt_site, 66);
    let mt_rep = mt_model
        .evaluate_records(&mt_records, &mut mt_state, &mt_drivers, StepYears(1.0))
        .unwrap();
    assert!(
        mt_rep.mean_hydraulic_plc < 0.35,
        "normal baseline Montana summer must not trigger massive xylem cavitation: plc={}",
        mt_rep.mean_hydraulic_plc
    );
    assert!(
        mt_rep.closing_ba_ft2_ac > mt_rep.opening_ba_ft2_ac,
        "normal baseline Montana stand must grow in net BA: open={} close={}",
        mt_rep.opening_ba_ft2_ac,
        mt_rep.closing_ba_ft2_ac
    );
    for t in &mt_rep.trees {
        assert_eq!(t.disturbance.wind_uproot_prob, 0.0);
        assert_eq!(t.disturbance.wind_snap_prob, 0.0);
    }
}
