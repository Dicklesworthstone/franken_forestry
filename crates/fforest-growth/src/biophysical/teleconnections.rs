//! Ocean-atmosphere teleconnections and Gulf Stream climate coupling across US timberlands.
//!
//! Translates public NOAA CPC / PSL synoptic & oceanographic indices — **Gulf Stream North Wall
//! / SST anomaly**, **Atlantic Multidecadal Oscillation (AMO)**, **ENSO Oceanic Niño Index
//! (ONI)**, **North Atlantic Oscillation (NAO)**, and **Pacific Decadal Oscillation (PDO)** —
//! into transparent regional climate and multi-hazard forcing modifiers for each US timberland
//! region (`EvidenceClass::Assumed` / `ModelledUncalibrated` mechanistic priors until calibrated
//! against historical Daymet/HURDAT2/MTBS/IDS panels).
//!
//! Key physical couplings modeled:
//! - **Gulf Stream warmth / northward shift + positive AMO** → increased Atlantic/Gulf moisture
//!   transport, warmer coastal winter minima (directly reducing Southern Pine Beetle winter-freeze
//!   larval kill!), and stronger tropical-cyclone wind & rainfall intensity along the US South
//!   Coastal Plain and Eastern Seaboard;
//! - **Negative NAO** → Arctic blocking and polar-vortex cold plunges across the Eastern US →
//!   severe winter cold spells (triggering SPB winter die-off below `-16°C` and cold injury on
//!   subtropical pines);
//! - **La Niña (`ONI < -0.5`) vs El Niño (`ONI > +0.5`)** → classic winter/spring dipole between
//!   dry-warm US South (drought/fire/SPB risk) vs wet-cool US South (flooding/wet-soil windthrow),
//!   inverted across the Pacific Northwest & Inland West;
//! - **Positive PDO + El Niño** → warm-dry PNW / Inland West snowpack deficit → severe summer
//!   drought, Mountain Pine Beetle predisposition, and western wildfire danger.
//!
//! Pure K1 kernel: 100% `BitwisePortable` via [`fforest_core::lift::det`].

use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};

use crate::biophysical::species::TimberlandRegion;

/// Standardized annual ocean-atmosphere teleconnection state compiled from public NOAA CPC /
/// PSL / NCEI time series.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OceanAtmosphereState {
    /// Gulf Stream North Wall index (standardized z-score, typically `[-3.0, +3.0]`;
    /// positive = northward shift & enhanced warm core along US East Coast).
    pub gulf_stream_north_wall_z: f64,
    /// Gulf Stream / South Atlantic Bight core SST anomaly (°C, typically `[-2.5, +3.0]`).
    pub gulf_stream_sst_anom_c: f64,
    /// Atlantic Multidecadal Oscillation (AMO) SST anomaly (°C, typically `[-0.8, +0.8]`).
    pub amo_index_c: f64,
    /// NOAA Oceanic Niño Index (ONI, Niño 3.4 3-month SST anomaly °C; `[-2.5, +3.0]`).
    pub enso_oni_c: f64,
    /// Winter-mean North Atlantic Oscillation (NAO) index (`[-3.0, +3.0]`; negative = Arctic cold plunges east).
    pub nao_index: f64,
    /// Pacific Decadal Oscillation (PDO) index (`[-3.0, +3.0]`; positive = warm/dry PNW winters).
    pub pdo_index: f64,
}

impl OceanAtmosphereState {
    /// Climatological neutral baseline (all anomalies `0.0`, every modifier equals exact `1.0` / `0.0`).
    pub const fn neutral() -> Self {
        Self {
            gulf_stream_north_wall_z: 0.0,
            gulf_stream_sst_anom_c: 0.0,
            amo_index_c: 0.0,
            enso_oni_c: 0.0,
            nao_index: 0.0,
            pdo_index: 0.0,
        }
    }

    /// Warm Gulf Stream + positive AMO + neutral/La Niña summer (elevated SE hurricane, warm winter, SPB survival).
    pub const fn warm_gulf_stream_hurricane_regime() -> Self {
        Self {
            gulf_stream_north_wall_z: 1.6,
            gulf_stream_sst_anom_c: 1.4,
            amo_index_c: 0.45,
            enso_oni_c: -0.9,
            nao_index: 0.6,
            pdo_index: -0.4,
        }
    }

    /// Deep negative NAO polar-vortex outbreak with cool Gulf Stream (severe eastern winter cold spells).
    pub const fn arctic_outbreak_negative_nao() -> Self {
        Self {
            gulf_stream_north_wall_z: -1.1,
            gulf_stream_sst_anom_c: -0.8,
            amo_index_c: -0.20,
            enso_oni_c: 0.4,
            nao_index: -2.2,
            pdo_index: 0.2,
        }
    }

    /// Warm/dry Western regime (strong El Niño + positive PDO -> PNW/Inland West drought & fire).
    pub const fn el_nino_positive_pdo() -> Self {
        Self {
            gulf_stream_north_wall_z: 0.3,
            gulf_stream_sst_anom_c: 0.2,
            amo_index_c: 0.10,
            enso_oni_c: 1.9,
            nao_index: 0.2,
            pdo_index: 1.6,
        }
    }

    pub fn validate(&self) -> Result<(), Refusal> {
        let bad = |loc: &str| Refusal::at(REF_218, loc).expect("registered REF_218");
        let checks = [
            (self.gulf_stream_north_wall_z, -5.0, 5.0),
            (self.gulf_stream_sst_anom_c, -5.0, 5.0),
            (self.amo_index_c, -2.0, 2.0),
            (self.enso_oni_c, -4.5, 4.5),
            (self.nao_index, -5.0, 5.0),
            (self.pdo_index, -5.0, 5.0),
        ];
        if checks
            .iter()
            .any(|&(v, lo, hi)| !v.is_finite() || v < lo || v > hi)
        {
            return Err(bad("growth.biophysical.teleconnections.out_of_range"));
        }
        Ok(())
    }
}

/// Decomposed regional climate & disturbance forcing shifts induced by [`OceanAtmosphereState`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TeleconnectionModifiers {
    /// Annual/growing-season precipitation multiplier (`1.0` = neutral).
    pub precip_multiplier: f64,
    /// Cool-season (Nov–Mar) minimum temperature shift (°C; positive = milder winter, fewer SPB freeze kills).
    pub winter_tmin_shift_c: f64,
    /// Warm-season (May–Sep) maximum temperature shift (°C; positive = hotter summer / higher VPD).
    pub summer_tmax_shift_c: f64,
    /// Vapor Pressure Deficit multiplier (`1.0` = neutral).
    pub vpd_multiplier: f64,
    /// Tropical-cyclone / synoptic windstorm peak-gust multiplier (`1.0` = neutral).
    pub storm_gust_multiplier: f64,
    /// Extreme-rainfall / flood duration multiplier (`1.0` = neutral).
    pub flood_multiplier: f64,
    /// Synoptic fire-weather severity multiplier (`1.0` = neutral).
    pub fire_weather_multiplier: f64,
}

impl TeleconnectionModifiers {
    pub const NEUTRAL: Self = Self {
        precip_multiplier: 1.0,
        winter_tmin_shift_c: 0.0,
        summer_tmax_shift_c: 0.0,
        vpd_multiplier: 1.0,
        storm_gust_multiplier: 1.0,
        flood_multiplier: 1.0,
        fire_weather_multiplier: 1.0,
    };
}

/// Evaluate regional climate and hazard modifiers from [`OceanAtmosphereState`] for a given
/// [`TimberlandRegion`]. Returns exact [`TeleconnectionModifiers::NEUTRAL`] when all indices are `0.0`.
pub fn evaluate_teleconnections(
    region: TimberlandRegion,
    state: &OceanAtmosphereState,
) -> Result<TeleconnectionModifiers, Refusal> {
    state.validate()?;
    if *state == OceanAtmosphereState::neutral() {
        return Ok(TeleconnectionModifiers::NEUTRAL);
    }

    let gs = state.gulf_stream_north_wall_z;
    let gs_sst = state.gulf_stream_sst_anom_c;
    let amo = state.amo_index_c;
    let oni = state.enso_oni_c;
    let nao = state.nao_index;
    let pdo = state.pdo_index;

    // Combined Gulf Stream marine heat/advection signal.
    let gs_signal = 0.55 * gs_sst + 0.45 * gs;

    let (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log) = match region {
        TimberlandRegion::UsSouthCoastal => {
            // Gulf Stream + AMO strongly fuel coastal moisture, warm winter minima, and hurricanes;
            // El Niño brings wet cool winters; La Niña brings warm/dry springs & heightened Atlantic hurricanes;
            // Negative NAO brings polar cold outbreaks south.
            let precip_log = 0.075 * oni + 0.055 * gs_signal + 0.08 * amo;
            let winter_dt = 1.35 * gs_signal + 1.15 * nao - 0.55 * oni + 0.85 * amo;
            let summer_dt = 0.45 * gs_signal + 0.70 * amo - 0.30 * oni;
            let storm_log = 0.085 * gs_signal + 0.16 * amo - 0.065 * oni;
            let flood_log = 0.14 * oni + 0.10 * gs_signal + 0.12 * amo;
            let fire_log = -0.14 * oni + 0.08 * amo - 0.04 * gs_signal;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::UsSouthPiedmont => {
            // Moderated Gulf Stream influence inland; strong NAO cold-air sensitivity & ENSO precip dipole.
            let precip_log = 0.065 * oni + 0.030 * gs_signal + 0.04 * amo;
            let winter_dt = 0.85 * gs_signal + 1.45 * nao - 0.45 * oni + 0.60 * amo;
            let summer_dt = 0.30 * gs_signal + 0.55 * amo - 0.35 * oni;
            let storm_log = 0.045 * gs_signal + 0.09 * amo - 0.04 * oni;
            let flood_log = 0.11 * oni + 0.06 * gs_signal + 0.07 * amo;
            let fire_log = -0.13 * oni + 0.07 * amo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::AppalachianCove => {
            // Gulf Stream warmth & NAO modulate Appalachian winter cold extremes (key gate for Hemlock Woolly Adelgid!).
            let precip_log = 0.055 * oni + 0.035 * gs_signal + 0.05 * amo;
            let winter_dt = 0.90 * gs_signal + 1.55 * nao - 0.35 * oni + 0.65 * amo;
            let summer_dt = 0.30 * gs_signal + 0.50 * amo - 0.25 * oni;
            let storm_log = 0.040 * gs_signal + 0.08 * amo - 0.03 * oni;
            let flood_log = 0.12 * oni + 0.08 * gs_signal + 0.09 * amo;
            let fire_log = -0.12 * oni + 0.08 * amo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::PacificNorthwest => {
            // Governed primarily by PDO & ENSO (La Niña / -PDO = wet & cool; El Niño / +PDO = warm & dry).
            let precip_log = -0.085 * oni - 0.070 * pdo;
            let winter_dt = 0.85 * oni + 0.75 * pdo;
            let summer_dt = 0.45 * oni + 0.55 * pdo;
            let storm_log = -0.055 * oni - 0.045 * pdo;
            let flood_log = -0.14 * oni - 0.10 * pdo;
            let fire_log = 0.16 * oni + 0.14 * pdo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::CoastalRedwood => {
            // North Coast California fog belt: PDO & ENSO strongly govern coastal upwelling/fog vs warm wet El Niño.
            let precip_log = 0.055 * oni - 0.055 * pdo;
            let winter_dt = 0.65 * oni + 0.55 * pdo;
            let summer_dt = 0.35 * oni + 0.50 * pdo;
            let storm_log = 0.065 * oni - 0.030 * pdo;
            let flood_log = 0.12 * oni - 0.05 * pdo;
            let fire_log = -0.06 * oni + 0.14 * pdo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::SierraMixedConifer => {
            // Central Sierra Nevada: strong ENSO wet/dry snowpack swing + positive PDO warm summer drought & fire.
            let precip_log = 0.085 * oni - 0.065 * pdo;
            let winter_dt = 0.80 * oni + 0.75 * pdo + 0.25 * amo;
            let summer_dt = 0.45 * oni + 0.60 * pdo + 0.55 * amo;
            let storm_log = 0.055 * oni;
            let flood_log = 0.14 * oni + 0.06 * pdo;
            let fire_log = -0.08 * oni + 0.16 * pdo + 0.14 * amo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::InlandWest => {
            // Strong snowpack sensitivity to ENSO + PDO; positive AMO also nudges western heat/aridity.
            let precip_log = -0.075 * oni - 0.065 * pdo - 0.05 * amo;
            let winter_dt = 0.90 * oni + 0.70 * pdo + 0.40 * amo;
            let summer_dt = 0.55 * oni + 0.50 * pdo + 0.65 * amo;
            let storm_log = 0.02 * oni;
            let flood_log = -0.10 * oni - 0.08 * pdo;
            let fire_log = 0.18 * oni + 0.15 * pdo + 0.14 * amo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::LakeStates => {
            // NAO & ENSO govern winter cold snaps and dry/mild northern tier patterns.
            let precip_log = -0.045 * oni + 0.03 * amo;
            let winter_dt = 1.25 * nao + 0.80 * oni + 0.35 * pdo + 0.30 * gs_signal;
            let summer_dt = 0.30 * oni + 0.45 * amo;
            let storm_log = 0.03 * nao + 0.03 * amo;
            let flood_log = -0.05 * oni + 0.05 * amo;
            let fire_log = 0.10 * oni + 0.08 * amo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
        TimberlandRegion::NortheastAcadian => {
            // Strong Gulf Stream North Wall + NAO coupling along the New England / Acadian coast.
            let precip_log = 0.055 * gs_signal + 0.06 * amo + 0.03 * nao;
            let winter_dt = 1.40 * gs_signal + 1.65 * nao + 0.65 * amo + 0.30 * oni;
            let summer_dt = 0.50 * gs_signal + 0.60 * amo;
            let storm_log = 0.070 * gs_signal + 0.10 * amo - 0.04 * nao;
            let flood_log = 0.10 * gs_signal + 0.09 * amo;
            let fire_log = -0.06 * gs_signal + 0.05 * amo;
            (precip_log, winter_dt, summer_dt, storm_log, flood_log, fire_log)
        }
    };

    let precip_multiplier = det::exp(precip_log).clamp(0.55, 1.65);
    let winter_tmin_shift_c = winter_dt.clamp(-8.0, 6.5);
    let summer_tmax_shift_c = summer_dt.clamp(-4.0, 5.0);
    // Clausius–Clapeyron proxy: ~6.5% VPD sensitivity per °C summer warming minus moisture offset.
    let vpd_multiplier = det::exp(0.065 * summer_tmax_shift_c - 0.20 * precip_log).clamp(0.65, 1.65);
    let storm_gust_multiplier = det::exp(storm_log).clamp(0.75, 1.45);
    let flood_multiplier = det::exp(flood_log).clamp(0.50, 2.20);
    let fire_weather_multiplier = det::exp(fire_log).clamp(0.55, 2.20);

    Ok(TeleconnectionModifiers {
        precip_multiplier,
        winter_tmin_shift_c,
        summer_tmax_shift_c,
        vpd_multiplier,
        storm_gust_multiplier,
        flood_multiplier,
        fire_weather_multiplier,
    })
}
