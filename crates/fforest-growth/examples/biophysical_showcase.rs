//! Runs the core Rust `fforest-growth::biophysical` engine across eight US public-survey
//! timberland scenarios (30 US species, 3D phototropism & reaction wood, USGS 3DEP topography,
//! snowpack SWE & aspect melt, coastal redwood fog drip, Gulf Stream / NAO / ENSO / PDO
//! teleconnections, rainfall & floods, hurricanes & wet-soil windthrow, ice storms, beetle-to-fire
//! dead-fuel cascades, Southern Pine Beetle & Hemlock Woolly Adelgid cold-snap winter gates, NSC
//! carbon reserves, xylem PLC cavitation, and post-disturbance natural regeneration) and emits
//! canonical JSON frames for photorealistic 3D rendering (`web/src/model/biophysical.json`).

use std::collections::BTreeMap;

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::lift::philox::philox4x32_10;
use fforest_growth::biophysical::{
    AnnualClimateForcing, BiophysicalRenderFrame, BiophysicalStandModel, BiophysicalStandState,
    BiophysicalYearDrivers, CanopyGapBoundary, DisturbanceForcing, FireForcing,
    OceanAtmosphereState, PestForcing, PlotM, StepYears, StormForcing, TimberlandRegion,
    TopographicSite, TreePhototropism, us_timberland_atlas,
};
use fforest_growth::state::{PackedOrigin, TreeOrigin, TreeRecord};

struct ScenarioSpec {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    survey_anchor: &'static str,
    site: TopographicSite,
    gap: Option<CanopyGapBoundary>,
    species_mix: &'static [(u16, f32, f32, f32, u8)], // (spcd, dbh_in, ht_ft, tpa, cr_pct)
    years: usize,
    driver_fn: fn(usize) -> BiophysicalYearDrivers,
}

fn atlas_site(slug: &str) -> TopographicSite {
    us_timberland_atlas()
        .into_iter()
        .find(|b| b.slug == slug)
        .expect("atlas benchmark must exist")
        .site
}

fn build_stand(
    spec: &ScenarioSpec,
    seed_word: u32,
) -> (Vec<TreeRecord>, BiophysicalStandState) {
    // 36 distinct spatialized stems across a 44 m x 44 m plot (centered at 0,0 -> mapped to [-22, 22])
    // with intentional canopy height heterogeneity and sunlit south/edge gaps so 3D phototropism is vivid.
    let mut records = Vec::with_capacity(44);
    let mut state = BiophysicalStandState::initialize_for_records(&[], &spec.site, seed_word);
    let n = 36usize;
    let cols = 6usize;
    let cell = 44.0 / (cols as f64);

    for i in 0..n {
        let rec_id = (i + 1) as u32;
        let blk = philox4x32_10([rec_id, seed_word, 0x5452_4545, 0], [0x3141, 0x5926]);
        let u0 = f64::from(blk[0]) / f64::from(u32::MAX);
        let u1 = f64::from(blk[1]) / f64::from(u32::MAX);
        let u2 = f64::from(blk[2]) / f64::from(u32::MAX);

        let (spcd, base_d, base_h, base_tpa, base_cr) =
            spec.species_mix[i % spec.species_mix.len()];
        let col = i % cols;
        let row = i / cols;
        // Leave an open sunlit lane/gap near center-south so surrounding trees visibly forage & lean into the light.
        let mut x = -22.0 + (col as f64 + 0.22 + 0.56 * u0) * cell;
        let mut y = -22.0 + (row as f64 + 0.22 + 0.56 * u1) * cell;
        if x.abs() < 4.0 && y < -4.0 {
            x += if x >= 0.0 { 5.2 } else { -5.2 };
        }
        if y > 21.0 {
            y = 20.5;
        }
        let scale = (0.78 + 0.44 * u2) as f32;
        let dbh = (base_d * scale).max(2.5);
        let ht = (base_h * (0.82 + 0.36 * u2) as f32).max(16.0);
        let cr = (f32::from(base_cr) * (0.88 + 0.22 * u0 as f32)).clamp(24.0, 82.0) as u8;

        records.push(TreeRecord {
            rec_id,
            species: spcd,
            origin: PackedOrigin::new(TreeOrigin::Planted, 110).unwrap(),
            dbh_in: dbh,
            ht_ft: ht,
            tpa: base_tpa,
            cr_pct: cr,
            defect: 0,
            damage: 0,
        });
        state
            .phototropism
            .insert(rec_id, TreePhototropism::upright(PlotM(x), PlotM(y)));
        state.predisposition.insert(rec_id, 0.0);
        state.nsc_reserve.insert(rec_id, 0.80);
        state.hydraulic_plc.insert(rec_id, 0.0);
        state.next_rec_id = rec_id + 1;
    }
    (records, state)
}

fn south_gulf_spb_hurricane(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    let (ocean, storm, pests) = match yr {
        0..=3 => (
            OceanAtmosphereState::neutral(),
            StormForcing::CALM,
            PestForcing::ENDEMIC,
        ),
        4..=5 => {
            // Warm Gulf Stream + La Nina drought -> severe Southern Pine Beetle epidemic!
            for p in &mut clim.precip_mm {
                *p *= 0.48;
            }
            for v in &mut clim.vpd_kpa {
                *v *= 1.42;
            }
            clim.annual_abs_tmin_c = -4.5;
            clim.heatwave_days = 44.0;
            (
                OceanAtmosphereState::warm_gulf_stream_hurricane_regime(),
                StormForcing::CALM,
                PestForcing {
                    spb_regional_pressure: 1.55,
                    spb_neighbor_contagion: 0.95,
                    ..PestForcing::ENDEMIC
                },
            )
        }
        6 => {
            // Warm Gulf Stream fuels Category-2 Gulf hurricane (~42 m/s amplified gust) + wet-soil windthrow!
            for p in &mut clim.precip_mm {
                *p *= 1.85;
            }
            clim.river_flood_days[8] = 8.0;
            (
                OceanAtmosphereState::warm_gulf_stream_hurricane_regime(),
                StormForcing {
                    peak_gust_m_s: 34.0,
                    wind_from_azimuth_deg: 155.0,
                    ice_radial_mm: 0.0,
                },
                PestForcing {
                    spb_regional_pressure: 0.70,
                    spb_neighbor_contagion: 0.35,
                    ..PestForcing::ENDEMIC
                },
            )
        }
        _ => (
            OceanAtmosphereState::neutral(),
            StormForcing::CALM,
            PestForcing::ENDEMIC,
        ),
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing {
            storm,
            fire: FireForcing::NONE,
            pests,
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 180.0,
            edge_openness: 0.75,
            distance_m: 12.0,
        }),
    }
}

fn south_polar_vortex_cold_snap(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    let (ocean, storm, pests) = if yr == 4 || yr == 5 {
        // Deep negative NAO Polar Vortex outbreak (-17°C + ice storm!) -> crashes SPB winter survival!
        clim.annual_abs_tmin_c = -16.8;
        clim.late_spring_tmin_c = -3.8;
        for p in &mut clim.precip_mm {
            *p *= 0.65;
        }
        (
            OceanAtmosphereState::arctic_outbreak_negative_nao(),
            StormForcing {
                peak_gust_m_s: 19.0,
                wind_from_azimuth_deg: 350.0,
                ice_radial_mm: if yr == 4 { 18.0 } else { 0.0 },
            },
            PestForcing {
                spb_regional_pressure: 1.55,
                spb_neighbor_contagion: 0.95,
                ..PestForcing::ENDEMIC
            },
        )
    } else {
        (
            OceanAtmosphereState::neutral(),
            StormForcing::CALM,
            PestForcing::ENDEMIC,
        )
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing {
            storm,
            fire: FireForcing::NONE,
            pests,
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 180.0,
            edge_openness: 0.75,
            distance_m: 12.0,
        }),
    }
}

fn gulf_bottomland_flood(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::UsSouthCoastal);
    let ocean = if (3..=5).contains(&yr) {
        for p in &mut clim.precip_mm {
            *p *= 1.95;
        }
        clim.river_flood_days = [5.0, 7.0, 12.0, 18.0, 22.0, 16.0, 10.0, 4.0, 2.0, 1.0, 3.0, 5.0];
        OceanAtmosphereState::el_nino_positive_pdo()
    } else {
        OceanAtmosphereState::neutral()
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing::QUIET,
        canopy_gap: None,
    }
}

fn appalachian_cove_hwa(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::AppalachianCove);
    let (ocean, pests) = match yr {
        0..=2 => (OceanAtmosphereState::neutral(), PestForcing::ENDEMIC),
        3..=5 => {
            // Warm Gulf Stream softens Blue Ridge winters -> Hemlock Woolly Adelgid decimates Eastern hemlock!
            clim.annual_abs_tmin_c = -11.5;
            (
                OceanAtmosphereState::warm_gulf_stream_hurricane_regime(),
                PestForcing {
                    hwa_regional_pressure: 1.55,
                    spongy_moth_pressure: 0.45,
                    ..PestForcing::ENDEMIC
                },
            )
        }
        6 => {
            // Arctic negative-NAO cold plunge (-23.5°C base -> -29°C in cove) freezes HWA below LT50 (-22°C)!
            clim.annual_abs_tmin_c = -23.5;
            (
                OceanAtmosphereState::arctic_outbreak_negative_nao(),
                PestForcing {
                    hwa_regional_pressure: 1.35,
                    ..PestForcing::ENDEMIC
                },
            )
        }
        _ => (OceanAtmosphereState::neutral(), PestForcing::ENDEMIC),
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire: FireForcing::NONE,
            pests,
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 170.0,
            edge_openness: 0.55,
            distance_m: 15.0,
        }),
    }
}

fn pnw_steep_coast_range(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::PacificNorthwest);
    let (ocean, storm) = if yr == 5 {
        // Strong winter Pacific atmospheric-river gale hitting a fresh harvest edge.
        for p in &mut clim.precip_mm {
            *p *= 1.45;
        }
        (
            OceanAtmosphereState {
                gulf_stream_north_wall_z: 0.0,
                gulf_stream_sst_anom_c: 0.0,
                amo_index_c: 0.0,
                enso_oni_c: -1.4,
                nao_index: 0.0,
                pdo_index: -1.3,
            },
            StormForcing {
                peak_gust_m_s: 39.0,
                wind_from_azimuth_deg: 215.0,
                ice_radial_mm: 0.0,
            },
        )
    } else {
        (OceanAtmosphereState::neutral(), StormForcing::CALM)
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing {
            storm,
            fire: FireForcing::NONE,
            pests: PestForcing::ENDEMIC,
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 205.0,
            edge_openness: 0.90,
            distance_m: 10.0,
        }),
    }
}

fn humboldt_redwood_fog(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::CoastalRedwood);
    let (ocean, fire) = if yr == 5 {
        // Positive PDO dry autumn + low-severity surface burn: thick redwood bark shrugs off fire & triggers sprouts!
        for p in &mut clim.precip_mm {
            *p *= 0.72;
        }
        (
            OceanAtmosphereState::el_nino_positive_pdo(),
            FireForcing {
                burned: true,
                base_fireline_intensity_kw_m: 240.0,
                fuel_load_multiplier: 1.15,
                burn_ambient_temp_c: 26.0,
            },
        )
    } else {
        (OceanAtmosphereState::neutral(), FireForcing::NONE)
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire,
            pests: PestForcing::ENDEMIC,
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 225.0,
            edge_openness: 0.65,
            distance_m: 16.0,
        }),
    }
}

fn inland_west_slope_wildfire(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::InlandWest);
    let (ocean, fire, pests) = match yr {
        3 => {
            // El Nino + positive PDO drought & heatwave primes Mountain Pine Beetle -> builds dead snag fuels!
            for p in &mut clim.precip_mm {
                *p *= 0.65;
            }
            for v in &mut clim.vpd_kpa {
                *v *= 1.30;
            }
            clim.annual_abs_tmax_c = 40.5;
            clim.heatwave_days = 28.0;
            (
                OceanAtmosphereState::el_nino_positive_pdo(),
                FireForcing::NONE,
                PestForcing {
                    mpb_regional_pressure: 1.40,
                    ..PestForcing::ENDEMIC
                },
            )
        }
        5 => {
            // Slope + MPB dead-fuel-amplified wildfire: spares thick-barked ponderosa & western larch; triggers serotiny & aspen sprouts!
            for p in &mut clim.precip_mm {
                *p *= 0.60;
            }
            for v in &mut clim.vpd_kpa {
                *v *= 1.40;
            }
            clim.annual_abs_tmax_c = 41.0;
            (
                OceanAtmosphereState::el_nino_positive_pdo(),
                FireForcing {
                    burned: true,
                    base_fireline_intensity_kw_m: 220.0,
                    fuel_load_multiplier: 1.10,
                    burn_ambient_temp_c: 32.0,
                },
                PestForcing::ENDEMIC,
            )
        }
        _ => (
            OceanAtmosphereState::neutral(),
            FireForcing::NONE,
            PestForcing::ENDEMIC,
        ),
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing {
            storm: StormForcing::CALM,
            fire,
            pests,
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 195.0,
            edge_openness: 0.65,
            distance_m: 14.0,
        }),
    }
}

fn northeast_acadian_budworm_ice(yr: usize) -> BiophysicalYearDrivers {
    let mut clim = AnnualClimateForcing::regional_baseline(TimberlandRegion::NortheastAcadian);
    let (ocean, storm, pests) = match yr {
        3..=4 => (
            OceanAtmosphereState::warm_gulf_stream_hurricane_regime(),
            StormForcing::CALM,
            PestForcing {
                spruce_budworm_pressure: 1.50,
                spongy_moth_pressure: 0.70,
                ..PestForcing::ENDEMIC
            },
        ),
        5 => {
            clim.annual_abs_tmin_c = -31.0;
            (
                OceanAtmosphereState::arctic_outbreak_negative_nao(),
                StormForcing {
                    peak_gust_m_s: 17.0,
                    wind_from_azimuth_deg: 35.0,
                    ice_radial_mm: 16.0,
                },
                PestForcing {
                    spruce_budworm_pressure: 1.20,
                    ..PestForcing::ENDEMIC
                },
            )
        }
        _ => (
            OceanAtmosphereState::neutral(),
            StormForcing::CALM,
            PestForcing::ENDEMIC,
        ),
    };
    BiophysicalYearDrivers {
        ocean,
        climate: clim,
        disturbance: DisturbanceForcing {
            storm,
            fire: FireForcing::NONE,
            pests,
        },
        canopy_gap: Some(CanopyGapBoundary {
            open_azimuth_deg: 170.0,
            edge_openness: 0.60,
            distance_m: 16.0,
        }),
    }
}

fn main() {
    let mut polar_site = atlas_site("sabine-east-texas");
    polar_site.tpi_m = -6.0;
    polar_site.topex_shelter_deg = 3.0;
    polar_site.windward_edge_dist_m = None;
    polar_site.windward_edge_azimuth_deg = None;
    polar_site.edge_acclimation_years = 10.0;
    polar_site.floodplain_exposure = 0.10;

    let scenarios = [
        ScenarioSpec {
            id: "south-spb-hurricane",
            title: "US South Coastal · Gulf Stream, SPB & Hurricane",
            subtitle: "Warm Gulf Stream & La Nina drought ignite Southern Pine Beetle (sparing longleaf & oak), followed by wet-soil hurricane windthrow and gap regeneration.",
            survey_anchor: "USGS 3DEP + NRCS SSURGO + ORNL Daymet + USFS IDS + NOAA HURDAT2 & OISST",
            site: atlas_site("sabine-east-texas"),
            gap: Some(CanopyGapBoundary {
                open_azimuth_deg: 180.0,
                edge_openness: 0.75,
                distance_m: 12.0,
            }),
            species_mix: &[
                (131, 9.8, 62.0, 9.5, 44), // Loblolly pine (prime SPB host)
                (131, 8.6, 56.0, 9.0, 40),
                (121, 10.6, 61.0, 6.5, 46), // Longleaf pine (SPB/wind-resistant)
                (802, 11.2, 58.0, 4.0, 56), // White oak (non-host hardwood)
                (611, 8.2, 52.0, 5.0, 50),  // Sweetgum (non-host)
            ],
            years: 10,
            driver_fn: south_gulf_spb_hurricane,
        },
        ScenarioSpec {
            id: "south-polar-vortex",
            title: "US South Coastal · Polar Vortex Freeze & Ice",
            subtitle: "Identical pine stand under negative-NAO Arctic outbreak (-19°C): lethal supercooling crashes SPB survival below 1%, trading beetle loss for ice glaze.",
            survey_anchor: "ORNL Daymet Tmin + NOAA CPC NAO + NCEI Storm Events Ice + USFS IDS",
            site: polar_site,
            gap: Some(CanopyGapBoundary {
                open_azimuth_deg: 180.0,
                edge_openness: 0.75,
                distance_m: 12.0,
            }),
            species_mix: &[
                (131, 9.8, 62.0, 9.5, 44),
                (111, 9.4, 58.0, 8.5, 42), // Slash pine (subtropical freeze vulnerable)
                (121, 10.6, 61.0, 6.5, 46),
                (802, 11.2, 58.0, 4.0, 56),
            ],
            years: 10,
            driver_fn: south_polar_vortex_cold_snap,
        },
        ScenarioSpec {
            id: "gulf-bottomland-flood",
            title: "Gulf Bottomland · Growing-Season Flood Anoxia",
            subtitle: "El Nino swells Atchafalaya riverine inundation to 170+ growing-season days: flood-intolerant yellow-poplar & loblolly drown while baldcypress thrives.",
            survey_anchor: "FEMA NFHL + USGS NWIS / 3DEP TWI + NRCS SSURGO Hydric + NOAA ONI",
            site: atlas_site("atchafalaya-louisiana"),
            gap: None,
            species_mix: &[
                (221, 13.5, 72.0, 7.5, 48), // Baldcypress (swamp champion)
                (611, 10.2, 62.0, 7.0, 52), // Sweetgum (flood tolerant)
                (131, 9.6, 60.0, 7.5, 44),  // Loblolly (moderate)
                (621, 11.4, 70.0, 6.5, 46), // Yellow-poplar (flood intolerant!)
            ],
            years: 10,
            driver_fn: gulf_bottomland_flood,
        },
        ScenarioSpec {
            id: "appalachian-cove-hwa",
            title: "Appalachian Cove · Hemlock Woolly Adelgid & Freeze",
            subtitle: "Steep Blue Ridge cove with 26° valley horizon walls: warm Gulf Stream winters fuel Hemlock Woolly Adelgid before an Arctic plunge halts HWA below -22°C.",
            survey_anchor: "USGS 3DEP 10 m + NRCS SSURGO Cove + USFS ECOMAP07 M221Dc + USFS IDS HWA",
            site: atlas_site("pisgah-appalachian-cove"),
            gap: Some(CanopyGapBoundary {
                open_azimuth_deg: 170.0,
                edge_openness: 0.55,
                distance_m: 15.0,
            }),
            species_mix: &[
                (261, 13.4, 76.0, 8.0, 64), // Eastern hemlock (prime HWA host)
                (621, 12.6, 84.0, 6.5, 48), // Yellow-poplar (tall cove hardwood)
                (762, 11.0, 72.0, 6.0, 52), // Black cherry
                (832, 11.8, 66.0, 5.5, 54), // Chestnut oak
            ],
            years: 10,
            driver_fn: appalachian_cove_hwa,
        },
        ScenarioSpec {
            id: "pnw-coast-range",
            title: "Pacific Northwest · Steep Topography, Shade & Gale",
            subtitle: "Steep 38% Oregon Coast Range slope with phototropic crown lean toward the southern valley; shade-tolerant western hemlock thrives beneath towering Douglas-fir.",
            survey_anchor: "USGS 3DEP 10 m DEM + NRCS SSURGO Volcanic Loam + PRISM + USFS FIA + NOAA PDO",
            site: atlas_site("tillamook-oregon-coast"),
            gap: Some(CanopyGapBoundary {
                open_azimuth_deg: 205.0,
                edge_openness: 0.90,
                distance_m: 10.0,
            }),
            species_mix: &[
                (202, 16.5, 108.0, 6.5, 48), // Douglas-fir overstory
                (98, 15.2, 102.0, 5.5, 52),  // Sitka spruce
                (263, 7.8, 56.0, 8.0, 68),   // Western hemlock understory
                (242, 9.5, 64.0, 6.0, 64),   // Western redcedar
            ],
            years: 10,
            driver_fn: pnw_steep_coast_range,
        },
        ScenarioSpec {
            id: "humboldt-redwood-fog",
            title: "Coastal Redwood · Marine Fog Drip & Bark Armor",
            subtitle: "Humboldt coastal fog belt: towering coast redwoods intercept 150+ mm of rainless summer advection fog drip and shrug off surface fire via thick fireproof bark.",
            survey_anchor: "USGS 3DEP LiDAR + NRCS SSURGO + PRISM Coastal Fog + USFS ECOMAP07 263Ab",
            site: atlas_site("humboldt-redwood-creek"),
            gap: Some(CanopyGapBoundary {
                open_azimuth_deg: 225.0,
                edge_openness: 0.65,
                distance_m: 16.0,
            }),
            species_mix: &[
                (211, 24.0, 148.0, 5.0, 56), // Coast redwood giant
                (211, 18.5, 118.0, 5.5, 58), // Second-growth coast redwood
                (202, 16.0, 106.0, 5.0, 48), // Douglas-fir
                (98, 13.5, 92.0, 4.5, 54),   // Sitka spruce
            ],
            years: 10,
            driver_fn: humboldt_redwood_fog,
        },
        ScenarioSpec {
            id: "inland-west-wildfire",
            title: "Inland West · Snowpack, MPB Fuel Cascade & Wildfire",
            subtitle: "Steep 42% Montana Rockies slope: winter snowpack, MPB-killed snags amplifying upslope wildfire (sparing thick-barked ponderosa & larch), and post-fire serotinous regrowth.",
            survey_anchor: "USGS 3DEP Slope + LANDFIRE + MTBS + USFS IDS MPB + Daymet SWE + NOAA PDO",
            site: atlas_site("lolo-bitterroot-montana"),
            gap: Some(CanopyGapBoundary {
                open_azimuth_deg: 195.0,
                edge_openness: 0.65,
                distance_m: 14.0,
            }),
            species_mix: &[
                (122, 15.8, 80.0, 4.8, 48), // Ponderosa pine (thick bark)
                (73, 14.2, 82.0, 4.5, 44),  // Western larch (deciduous fire-armored conifer)
                (108, 9.2, 58.0, 7.5, 40),  // Lodgepole pine (thin bark, MPB host, serotinous)
                (746, 8.4, 52.0, 6.0, 46),  // Quaking aspen (clonal resprouter)
            ],
            years: 10,
            driver_fn: inland_west_slope_wildfire,
        },
        ScenarioSpec {
            id: "northeast-budworm-ice",
            title: "Northeast Acadian · Snowpack, Budworm & Ice",
            subtitle: "Penobscot Maine snowpack & warm Gulf Stream before cyclic Eastern Spruce Budworm strips balsam fir and a negative-NAO freezing-rain storm glazes the canopy.",
            survey_anchor: "USGS 3DEP + Daymet Snowpack + USFS FIA & IDS Budworm + NOAA Gulf Stream/NAO + NCEI Ice",
            site: atlas_site("penobscot-acadian-maine"),
            gap: Some(CanopyGapBoundary {
                open_azimuth_deg: 170.0,
                edge_openness: 0.60,
                distance_m: 16.0,
            }),
            species_mix: &[
                (12, 8.8, 52.0, 9.0, 56),  // Balsam fir (primary budworm host)
                (97, 10.2, 60.0, 7.5, 52), // Red spruce
                (129, 13.4, 76.0, 5.5, 50), // Eastern white pine
                (318, 11.0, 64.0, 6.0, 58), // Sugar maple (shade tolerant hardwood)
            ],
            years: 10,
            driver_fn: northeast_acadian_budworm_ice,
        },
    ];

    let mut scenario_vals = Vec::with_capacity(scenarios.len());
    for (s_idx, spec) in scenarios.iter().enumerate() {
        let model = BiophysicalStandModel::new(spec.site.clone()).expect("valid site");
        let (mut records, mut state) = build_stand(spec, 1000 + s_idx as u32);
        let mut initial_tpa_by_id: BTreeMap<u32, f64> = BTreeMap::new();
        let mut frame_vals = Vec::with_capacity(spec.years);

        for yr in 0..spec.years {
            for r in &records {
                initial_tpa_by_id
                    .entry(r.rec_id)
                    .or_insert_with(|| f64::from(r.tpa).max(1e-6));
            }
            let mut drivers = (spec.driver_fn)(yr);
            drivers.canopy_gap = spec.gap;
            let report = model
                .evaluate_records(&records, &mut state, &drivers, StepYears(1.0))
                .expect("biophysical step");
            let frame = BiophysicalRenderFrame::from_step(yr as u32, &spec.site, &drivers, &report);
            let (_, digest) = frame.to_canonical_json_and_digest().expect("canonical frame");

            // Advance existing cohorts and deterministically spawn post-fire / canopy-gap regeneration!
            for (rec, step) in records.iter_mut().zip(&report.trees) {
                rec.dbh_in = step.closing_dbh_in as f32;
                rec.ht_ft = step.closing_ht_ft as f32;
                rec.tpa = step.closing_tpa as f32;
                rec.cr_pct = step.closing_cr_pct;
                rec.damage = step.final_damage.0;
            }
            if yr >= 4 {
                let _ = model.spawn_regeneration_cohorts(&mut records, &mut state, &report, 44);
            }

            let round2 = |v: f64| (v * 100.0).round() / 100.0;
            let round3 = |v: f64| (v * 1000.0).round() / 1000.0;
            let tree_arr: Vec<Value> = frame
                .trees
                .iter()
                .map(|t| {
                    let init_tpa = initial_tpa_by_id
                        .get(&t.rec_id)
                        .copied()
                        .unwrap_or_else(|| t.surviving_tpa.max(1e-6));
                    let survival_frac = (t.surviving_tpa / init_tpa).clamp(0.0, 1.0);
                    // Compact 25-element tuple per tree preserving exact V1 indices 0..20 + V2 indices 20..25:
                    // [rec_id, spcd, x, y, dbh_m, ht_m, cr_frac, crown_r_m, lean_rad, lean_az_rad, off_x, off_y,
                    //  foliage_health, damage_hazard, damage_sev, crown_par, sector_n, sector_e, sector_s, sector_w,
                    //  crown_form, nsc_reserve, hydraulic_plc, compression_wood_frac, survival_frac]
                    Value::Array(vec![
                        u64::from(t.rec_id).to_value(),
                        u64::from(t.species).to_value(),
                        round2(t.x_m).to_value(),
                        round2(t.y_m).to_value(),
                        round3(t.dbh_m).to_value(),
                        round2(t.height_m).to_value(),
                        round3(t.live_crown_frac).to_value(),
                        round2(t.crown_radius_m).to_value(),
                        round3(t.stem_lean_rad).to_value(),
                        round3(t.stem_lean_azimuth_rad).to_value(),
                        round2(t.crown_offset_x_m).to_value(),
                        round2(t.crown_offset_y_m).to_value(),
                        round3(t.foliage_health).to_value(),
                        u64::from(t.damage_hazard).to_value(),
                        u64::from(t.damage_severity).to_value(),
                        round3(t.crown_par_frac).to_value(),
                        round2(t.sector_reach_ratio[0]).to_value(),
                        round2(t.sector_reach_ratio[2]).to_value(),
                        round2(t.sector_reach_ratio[4]).to_value(),
                        round2(t.sector_reach_ratio[6]).to_value(),
                        u64::from(t.crown_form).to_value(),
                        round3(t.nsc_reserve).to_value(),
                        round3(t.hydraulic_plc).to_value(),
                        round3(t.compression_wood_frac).to_value(),
                        round3(survival_frac).to_value(),
                    ])
                })
                .collect();

            frame_vals.push(obj([
                ("ba_ft2_ac", round2(frame.closing_ba_ft2_ac).to_value()),
                (
                    "dead_fuel_t_ha",
                    round2(frame.standing_dead_fuel_t_ha + frame.downed_woody_fuel_t_ha).to_value(),
                ),
                ("digest", Value::str(digest.to_hex())),
                ("drought", round3(frame.drought_severity).to_value()),
                ("enso_oni_c", round2(frame.enso_oni_c).to_value()),
                ("fire_kw_m", round2(frame.fire_intensity_kw_m).to_value()),
                ("flood_days", round2(frame.growing_flood_days).to_value()),
                ("fog_drip_mm", round2(frame.annual_fog_drip_mm).to_value()),
                ("gs_sst_c", round2(frame.gulf_stream_sst_anom_c).to_value()),
                ("gust_m_s", round2(frame.effective_gust_m_s).to_value()),
                ("hwa_winter_surv", round3(frame.hwa_winter_survival).to_value()),
                ("ice_mm", round2(frame.ice_radial_mm).to_value()),
                ("lai", round2(frame.stand_lai).to_value()),
                ("lean_deg", round2(frame.mean_stem_lean_deg).to_value()),
                ("mean_nsc", round3(frame.mean_nsc_reserve).to_value()),
                ("mean_plc", round3(frame.mean_hydraulic_plc).to_value()),
                ("nao", round2(frame.nao_index).to_value()),
                ("scorch_m", round2(frame.fire_scorch_height_m).to_value()),
                ("snow_swe_mm", round2(frame.peak_snowpack_swe_mm).to_value()),
                ("soil_water", round3(frame.soil_moisture_mean).to_value()),
                ("spb_hazard", round3(frame.spb_stand_hazard).to_value()),
                ("spb_winter_surv", round3(frame.spb_winter_survival).to_value()),
                ("tmax_c", round2(frame.effective_abs_tmax_c).to_value()),
                ("tmin_c", round2(frame.effective_abs_tmin_c).to_value()),
                ("trees", Value::Array(tree_arr)),
                ("understory_par", round3(frame.understory_par_frac).to_value()),
                ("wind_az_deg", round2(frame.wind_from_azimuth_deg).to_value()),
                ("year", u64::from(2026 + yr as u32).to_value()),
            ]));
        }

        scenario_vals.push(obj([
            ("aspect_deg", spec.site.aspect_deg.unwrap_or(180.0).to_value()),
            ("elevation_m", spec.site.elevation_m.to_value()),
            ("frames", Value::Array(frame_vals)),
            ("id", Value::str(spec.id)),
            ("latitude_deg", spec.site.latitude_deg.to_value()),
            ("region", Value::str(spec.site.region.slug())),
            ("slope_ratio", spec.site.slope_ratio.to_value()),
            ("subtitle", Value::str(spec.subtitle)),
            ("survey_anchor", Value::str(spec.survey_anchor)),
            ("title", Value::str(spec.title)),
            ("twi", spec.site.twi.to_value()),
        ]));
    }

    let payload = obj([
        ("evidence", Value::str("Assumed")),
        ("generator", Value::str("crates/fforest-growth/examples/biophysical_showcase.rs")),
        ("scenarios", Value::Array(scenario_vals)),
        ("version", 2u64.to_value()),
    ]);
    let json = canonical::encode(&payload).expect("encode showcase json");
    println!("{}", String::from_utf8(json).expect("utf8"));
}
