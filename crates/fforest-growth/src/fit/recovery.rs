//! §14.8 `GATE-GROW-RECOVER-01` pinned 4+3 recovery DGP generator and recovery report (`BD-167`,
//! `B3D-WP-05a-46`, `-47`, `-49`, `-58`).
//!
//! Strictly I/O-free (`fit_no_io`). Simulates genuine S0 [`FiaPairCorpus`] panels (`C = 60`
//! counties × `10` plots × `10` live planted-loblolly trees = `6,000` stems/replicate) from
//! `SeedRoot` domain `"GATE-GROW-RECOVER-01/v1"` (`derive_key("FFOREST-SEEDROOT-1")`), and runs
//! the production `build_growth_design` / `build_mortality_design` / `fit_latent_endpoint` /
//! `fit_hurdle` / `fit_cloglog` pipeline to produce [`RecoveryReport`].

mod evidence;

use super::cluster::{Cr1Covariance, ParamVector};
use super::contract::{FIT_RECEIPT_DOMAIN, FitReceipt, ProductionEstimator};
use super::design::{
    METRES_PER_FOOT, TaperCard, build_growth_design, build_mortality_design,
};
use super::eiv::{
    D0Domain, EivConfig, EndpointLaw, GrowthFit, ReferenceStem, fit_hurdle, fit_latent_endpoint,
};
#[cfg(any(test, feature = "t-layer"))]
use super::eiv::run_positive_only_foil;
use super::math::{normal_cdf, normal_inv};
use super::mortality::{MortalityFit, fit_cloglog};
use super::{GrowthEstimand, GrowthEstimatorKind, GrowthFitContract, HeightChangeRule, MortalityEstimand};
use crate::families::DataLineage;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::{
    CauseProtocol, CensoringRecord, DbhProtocol, EcoUnitCode, EvalType, FIA_UNIT_FEET,
    FIA_UNIT_INCHES, FIA_UNIT_METRES, FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE,
    FiaPairCond, FiaPairCorpus, FiaPairRow, FiaPairTree, FiaSnapshotRef, SpeciesCode, StateCode,
    StemMeasurementProtocol, FiaTreeStatus,
};
use fforest_core::ids::{
    CardRef, Digest32, Fips, RealizationIdx, RealizationSpaceId, Sha256, SourceId,
};
use fforest_core::kernelctl::{KernelCtl, KernelStop};
use fforest_core::lift::det;
use fforest_core::rand::{self, DrawIdentity, DrawLink, PhiloxKey, draw_u64};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{BasisSet, Interval, Known, MeasUnit, QtyValue, Ratio, UnknownWhy};

/// Base `SeedRoot` domain string (`B3D-WP-05a-49`).
pub const RECOVER_DOMAIN: &str = "GATE-GROW-RECOVER-01/v1";
/// Default kernel word (`toy-bitwise-kernel` in `registries/kernels.toml`, `BitwisePortable`).
pub const RECOVER_KERNEL_WORD: u32 = 1001;
/// Panel dimensions: 60 counties × 10 plots × 10 trees = 6,000 stems.
pub const RECOVER_COUNTIES: usize = 60;
pub const RECOVER_PLOTS_PER_COUNTY: usize = 10;
pub const RECOVER_TREES_PER_PLOT: usize = 10;
pub const RECOVER_TOTAL_STEMS: usize =
    RECOVER_COUNTIES * RECOVER_PLOTS_PER_COUNTY * RECOVER_TREES_PER_PLOT;

/// Pinned §14.8 growth target `β_g = (0.60, 0.85, -0.0060, 0.015)` (`k_g = 4`).
pub const BETA_G_TRUE: [f64; 4] = [0.60, 0.85, -0.0060, 0.015];
/// Pinned §14.8 low-growth Probe (2) intercept `β_0 = -2.4647` (`ΔDBH = 0.0500000 in` at ref stem).
pub const PROBE_LOW_BETA0: f64 = -2.4647;
/// Pinned §14.8 mortality target `β_m = (-4.40, -0.12, 0.015)` (`k_m = 3`).
pub const BETA_M_TRUE: [f64; 3] = [-4.40, -0.12, 0.015];
/// County random-effect SD `σ_{u_c} = 0.15` and stem residual SD `σ_η = 0.30`.
pub const SIGMA_U_C: f64 = 0.15;
pub const SIGMA_ETA: f64 = 0.30;
/// Measurement error SD `σ_meas = 0.15 in` and tape rounding `0.1 in`.
pub const SIGMA_MEAS_IN: f64 = 0.15;
pub const ROUNDING_IN: f64 = 0.10;
/// Within-county Gaussian copula correlation for mortality (`ρ = 0.10`, zero attenuation).
pub const COPULA_RHO: f64 = 0.10;
/// Probe (3) remeasurement height (`5.5 ft`) and taper slope (`-1%/ft`).
pub const PROBE_HEIGHT_FT: f64 = 5.5;
pub const PROBE_TAPER_SLOPE_PER_FT: f64 = -0.01;
/// Probe (4) mortality coupling `-0.5 * η / 0.30`.
pub const PROBE_MORT_ETA_SLOPE: f64 = -0.5 / 0.30;

/// §14.8 χ²(0.9545) thresholds (`k = 7`, `k_g = 4`, `k_m = 3`).
pub const CHI2_7_CRIT: f64 = 14.3371;
pub const CHI2_4_CRIT: f64 = 9.7156;
pub const CHI2_3_CRIT: f64 = 8.0249;
/// Probe (1) predicted 5-year `ΔDBH` upper bound (`0.05 in`).
pub const PROBE_ZERO_DDBH_MAX_IN: f64 = 0.05;
/// Probe (1) `PositiveOnlyFoil` lower bound (`0.15 in`, exact `0.2076`).
pub const PROBE_ZERO_FOIL_MIN_IN: f64 = 0.15;

/// Volume edition pinned on synthetic recovery corpora and taper cards.
pub const RECOVER_VOLUME_EDITION: &str = "NSVB-2023";
/// Number of regression parameters in the 4+3 recovery target (`k_g + k_m = 7`).
pub const RECOVER_K: usize = 7;
/// Pinned §14.8 replicates per arm (`BD-168`).
pub const RECOVER_REPS_PER_ARM: usize = 100;
/// Pinned §14.8 minimum recovered replicates per counted arm (`>= 90/100`, `BD-168`).
pub const RECOVER_MIN_PASSES: usize = 90;
/// BD-041 pinned `SeedRoot` derived digest hex for `"GATE-GROW-RECOVER-01/v1"` (`B3D-WP-05a-49`).
pub const RECOVER_SEED_ROOT_HEX: &str =
    "40a2e02e1a855d2ff01d6b58e28bddca4afc7ebe56645d0e9fd375641d42aec8";

const TWO_POW_53_F64: f64 = 9_007_199_254_740_992.0;

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Pinned §14.8 recovery DGP probe family (`BD-167`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Probe {
    /// Main 4+3 DGP (`W_g + W_m <= 14.3371`).
    Main,
    /// Probe (1): `DDS_5* ≡ 0` hurdle point mass (`HurdleCensoredEiv` ΔDBH <= 0.05 in; foil >= 0.15 in).
    Zero,
    /// Probe (2): low growth `β_0 = -2.4647` (`W_g <= 9.7156`).
    Low,
    /// Probe (3): 20% stems remeasured at 5.5 ft with −1%/ft taper card (`W_g <= 9.7156`).
    Height,
    /// Probe (4): `−0.5·η/0.30` added to cloglog mortality (diagnostic only, logged).
    Mortality,
}

impl Probe {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Zero => "zero",
            Self::Low => "low",
            Self::Height => "height",
            Self::Mortality => "mortality",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "main" => Some(Self::Main),
            "zero" => Some(Self::Zero),
            "low" => Some(Self::Low),
            "height" => Some(Self::Height),
            "mortality" => Some(Self::Mortality),
            _ => None,
        }
    }

    /// `SeedRoot` domain string (`B3D-WP-05a-49`, §14.8): `"GATE-GROW-RECOVER-01/v1"` for `Main`,
    /// appending `"/fs04-<name>"` for each FS-04 probe.
    pub fn seed_domain(self) -> &'static str {
        match self {
            Self::Main => "GATE-GROW-RECOVER-01/v1",
            Self::Zero => "GATE-GROW-RECOVER-01/v1/fs04-zero",
            Self::Low => "GATE-GROW-RECOVER-01/v1/fs04-low",
            Self::Height => "GATE-GROW-RECOVER-01/v1/fs04-height",
            Self::Mortality => "GATE-GROW-RECOVER-01/v1/fs04-mortality",
        }
    }

    /// True growth parameter target `β_g` for this probe.
    pub const fn true_beta_g(self) -> [f64; 4] {
        match self {
            Self::Low => [
                PROBE_LOW_BETA0,
                BETA_G_TRUE[1],
                BETA_G_TRUE[2],
                BETA_G_TRUE[3],
            ],
            Self::Main | Self::Zero | Self::Height | Self::Mortality => BETA_G_TRUE,
        }
    }
}

impl Canonical for Probe {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| CanonicalError::new(0, "unknown Probe"))
    }
}

/// Recovery DGP configuration (`RECOVER_KERNEL_WORD = 1001` by default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecoveryDgp {
    pub probe: Probe,
    pub kernel_word: u32,
}

/// Fixed plot-and-stem covariates drawn once from replicate 0 of stream `"covariates"` under
/// `"GATE-GROW-RECOVER-01/v1"` (`B3D-WP-05a-49`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedStemCovariates {
    pub county_idx: usize,
    pub plot_idx: usize,
    pub tree_idx: usize,
    pub ba_ft2_ac: f64,
    pub si_ft: f64,
    pub remper_centi: i64,
    pub d0_true_in: f64,
    pub cr_pct: u8,
}

/// Realization noise draw for one stem at replicate `rep` under `probe.seed_domain()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatentStemDraw {
    pub covariates: FixedStemCovariates,
    pub u_c: f64,
    pub eta: f64,
    pub e0: f64,
    pub e1: f64,
    pub w_c: f64,
    pub mort_eps: f64,
}

fn recovery_stream_key(
    space: RealizationSpaceId,
    rep: u32,
    member: &str,
    kernel_word: u32,
) -> PhiloxKey {
    let id = DrawIdentity {
        space,
        r: RealizationIdx(rep),
        family: "dgp".to_owned(),
        member: member.to_owned(),
        entity: String::new(),
        link: DrawLink::None,
    };
    PhiloxKey::derive(&id, kernel_word).expect("short recovery stream name")
}

#[inline]
fn draw_unif(key: &PhiloxKey, idx: u64) -> f64 {
    let bits = draw_u64(key, idx) >> 11;
    ((bits as f64) + 0.5) / TWO_POW_53_F64
}

#[inline]
fn draw_std_norm(key: &PhiloxKey, idx: u64) -> f64 {
    normal_inv(draw_unif(key, idx))
}

impl RecoveryDgp {
    /// Pinned §14.8 main 4+3 recovery DGP (`GATE-GROW-RECOVER-01/v1`, `BD-168`).
    pub const fn pinned() -> Self {
        Self::new(Probe::Main)
    }

    pub const fn new(probe: Probe) -> Self {
        Self {
            probe,
            kernel_word: RECOVER_KERNEL_WORD,
        }
    }

    /// Declared −1%/ft taper card for Probe (3) (`Height`).
    pub fn height_taper_card() -> TaperCard {
        TaperCard {
            card_ref: CardRef(Digest32::derive("GATE-GROW-RECOVER-01/v1", b"taper-card")),
            volume_edition: RECOVER_VOLUME_EDITION.to_owned(),
            reference_height_ft: 4.5,
            slope_per_ft: PROBE_TAPER_SLOPE_PER_FT,
        }
        .validated()
        .expect("valid pinned taper card")
    }

    /// Draw the fixed 6,000-stem covariate table from replicate 0 of stream `"covariates"` under
    /// `"GATE-GROW-RECOVER-01/v1"` (`B3D-WP-05a-49`). Identical across all replicates and probes.
    pub fn fixed_covariates(kernel_word: u32) -> Vec<FixedStemCovariates> {
        let (cov_root, _) = rand::seed_root(RECOVER_DOMAIN, kernel_word);
        let cov_space = RealizationSpaceId(cov_root);
        let cov_key = recovery_stream_key(cov_space, 0, "covariates", kernel_word);

        let mut out = Vec::with_capacity(RECOVER_TOTAL_STEMS);
        let mut stem_global_idx = 0u64;
        for c in 0..RECOVER_COUNTIES {
            for p in 0..RECOVER_PLOTS_PER_COUNTY {
                let plot_idx = (c * RECOVER_PLOTS_PER_COUNTY + p) as u64;
                let cov_plot_base = plot_idx * 3;
                let ba_ft2_ac = 40.0 + 100.0 * draw_unif(&cov_key, cov_plot_base);
                let si_ft = 55.0 + 30.0 * draw_unif(&cov_key, cov_plot_base + 1);
                let remper_raw = 4.0 + 2.0 * draw_unif(&cov_key, cov_plot_base + 2);
                let remper_centi = (remper_raw * 100.0).round() as i64;
                for t in 0..RECOVER_TREES_PER_PLOT {
                    let s_idx = stem_global_idx;
                    stem_global_idx += 1;
                    let cov_tree_base = 10_000 + s_idx * 2;
                    let d0_true_in = 5.0 + 11.0 * draw_unif(&cov_key, cov_tree_base);
                    let cr_pct =
                        (30.0 + 40.0 * draw_unif(&cov_key, cov_tree_base + 1)).round() as u8;
                    out.push(FixedStemCovariates {
                        county_idx: c,
                        plot_idx: p,
                        tree_idx: t,
                        ba_ft2_ac,
                        si_ft,
                        remper_centi,
                        d0_true_in,
                        cr_pct,
                    });
                }
            }
        }
        out
    }

    /// Draw the complete latent panel (fixed covariates + replicate `rep` noise streams) under
    /// `self.probe.seed_domain()` (`B3D-WP-05a-49`).
    pub fn draw_replicate_latents(&self, rep: u32) -> Vec<LatentStemDraw> {
        let covs = Self::fixed_covariates(self.kernel_word);
        let (root_digest, _) = rand::seed_root(self.probe.seed_domain(), self.kernel_word);
        let space = RealizationSpaceId(root_digest);

        let uc_key = recovery_stream_key(space, rep, "u_c", self.kernel_word);
        let eta_key = recovery_stream_key(space, rep, "eta", self.kernel_word);
        let e0_key = recovery_stream_key(space, rep, "e0", self.kernel_word);
        let e1_key = recovery_stream_key(space, rep, "e1", self.kernel_word);
        let mort_c_key = recovery_stream_key(space, rep, "mort_c", self.kernel_word);
        let mort_key = recovery_stream_key(space, rep, "mort", self.kernel_word);

        let mut u_c_by_county = [0.0_f64; RECOVER_COUNTIES];
        let mut w_c_by_county = [0.0_f64; RECOVER_COUNTIES];
        for c in 0..RECOVER_COUNTIES {
            u_c_by_county[c] = SIGMA_U_C * draw_std_norm(&uc_key, c as u64);
            w_c_by_county[c] = draw_std_norm(&mort_c_key, c as u64);
        }

        let mut out = Vec::with_capacity(RECOVER_TOTAL_STEMS);
        for (idx, covariates) in covs.into_iter().enumerate() {
            let s_idx = idx as u64;
            let c = covariates.county_idx;
            out.push(LatentStemDraw {
                covariates,
                u_c: u_c_by_county[c],
                eta: SIGMA_ETA * draw_std_norm(&eta_key, s_idx),
                e0: SIGMA_MEAS_IN * draw_std_norm(&e0_key, s_idx),
                e1: SIGMA_MEAS_IN * draw_std_norm(&e1_key, s_idx),
                w_c: w_c_by_county[c],
                mort_eps: draw_std_norm(&mort_key, s_idx),
            });
        }
        out
    }

    /// Simulate replicate `rep` as a complete S0 [`FiaPairCorpus`] (`60` counties × `10` plots ×
    /// `10` stems = `6,000` stems).
    #[allow(clippy::result_large_err)]
    pub fn simulate(&self, rep: u32) -> Result<FiaPairCorpus, Refusal> {
        let (root_digest, _) = rand::seed_root(self.probe.seed_domain(), self.kernel_word);
        let latents = self.draw_replicate_latents(rep);

        let sqrt_rho = det::sqrt(COPULA_RHO);
        let sqrt_one_minus_rho = det::sqrt(1.0 - COPULA_RHO);
        let beta_g = self.probe.true_beta_g();
        let beta_m = BETA_M_TRUE;
        let law = EndpointLaw::RecoverDgp;
        let taper_5_5 = 1.0 + PROBE_TAPER_SLOPE_PER_FT * (PROBE_HEIGHT_FT - 4.5);

        let mut pairs = Vec::with_capacity(RECOVER_COUNTIES * RECOVER_PLOTS_PER_COUNTY);

        for plot_chunk in latents.as_chunks::<RECOVER_TREES_PER_PLOT>().0 {
            let first = plot_chunk[0].covariates;
            let c = first.county_idx;
            let p = first.plot_idx;
            let fips_str = format!("48{:03}", 1 + c * 2);
            let county = Fips::new(&fips_str).expect("valid TX county FIPS");
            let ba = first.ba_ft2_ac;
            let si = first.si_ft;
            let remper_ratio = Ratio::new(first.remper_centi, 100).expect("valid positive REMPER");
            let remper_y = remper_ratio.as_f64();

            let mut stems = Vec::with_capacity(RECOVER_TREES_PER_PLOT);
            for draw in plot_chunk {
                let d0_true = draw.covariates.d0_true_in;
                let cr_pct = draw.covariates.cr_pct;
                let t = draw.covariates.tree_idx;

                let d1_true = match self.probe {
                    Probe::Zero => d0_true,
                    Probe::Main | Probe::Low | Probe::Height | Probe::Mortality => {
                        let mu = beta_g[0]
                            + beta_g[1] * det::ln(d0_true)
                            + beta_g[2] * ba
                            + beta_g[3] * si
                            + draw.u_c
                            + draw.eta;
                        let dds_5 = det::exp(mu);
                        law.eval_d1(d0_true, remper_y, dds_5)
                    }
                };

                // Probe (3): 20% of stems (t < 2 out of 10) remeasured at 5.5 ft (−1%/ft taper).
                let height_5_5 = self.probe == Probe::Height && t < 2;
                let d1_at_meas_ht = if height_5_5 {
                    taper_5_5 * d1_true
                } else {
                    d1_true
                };

                let d0_obs = ((d0_true + draw.e0) * 10.0).round().max(1.0) / 10.0;
                let d1_obs = ((d1_at_meas_ht + draw.e1) * 10.0).round().max(1.0) / 10.0;

                // Exact-marginal Gaussian copula mortality (`ρ = 0.10`, zero attenuation).
                let is_dead = match self.probe {
                    Probe::Zero => false,
                    Probe::Main | Probe::Low | Probe::Height | Probe::Mortality => {
                        let z = sqrt_rho * draw.w_c + sqrt_one_minus_rho * draw.mort_eps;
                        let mut eta_m = beta_m[0] + beta_m[1] * d0_true + beta_m[2] * ba;
                        if self.probe == Probe::Mortality {
                            eta_m += PROBE_MORT_ETA_SLOPE * draw.eta;
                        }
                        let p_mort = -det::expm1(-det::exp(eta_m) * remper_y);
                        normal_cdf(z) < p_mort
                    }
                };

                let (status, dbh_known, at_risk_y, censoring) = if is_dead {
                    (
                        FiaTreeStatus::Dead,
                        Known::Unknown(UnknownWhy::Unrecorded),
                        Interval::new(Ratio::new(0, 1).unwrap(), remper_ratio).unwrap(),
                        CensoringRecord::IntervalDetected {
                            lo_y: Ratio::new(0, 1).unwrap(),
                            hi_y: remper_ratio,
                        },
                    )
                } else {
                    (
                        FiaTreeStatus::Survivor,
                        Known::Is(qty(d1_obs, FIA_UNIT_INCHES)),
                        Interval::new(remper_ratio, remper_ratio).unwrap(),
                        CensoringRecord::Uncensored,
                    )
                };

                let dbh_protocol = if height_5_5 {
                    DbhProtocol::ExceptionalHeight {
                        height_m: qty(PROBE_HEIGHT_FT * METRES_PER_FOOT, FIA_UNIT_METRES),
                    }
                } else {
                    DbhProtocol::FiaBreastHeight4_5Ft
                };

                stems.push(FiaPairTree {
                    species: SpeciesCode(131), // Pinus taeda (loblolly pine)
                    cond_id: 1,
                    prev_dbh: Some(qty(d0_obs, FIA_UNIT_INCHES)),
                    dbh: dbh_known,
                    prev_ht: Known::Unknown(UnknownWhy::Unrecorded),
                    ht: Known::Unknown(UnknownWhy::Unrecorded),
                    prev_cr_pct: Known::Is(cr_pct),
                    tpa: qty(6.018_046, FIA_UNIT_TREES_PER_ACRE),
                    condition_ba: qty(ba, FIA_UNIT_SQFT_PER_ACRE),
                    status,
                    at_risk_y,
                    censoring,
                    cause: CauseProtocol {
                        cause_code: Known::Unknown(UnknownWhy::Unrecorded),
                        status_edition: "FIADB-v9.3".to_owned(),
                    },
                    meas_protocol: StemMeasurementProtocol {
                        dbh_protocol,
                        uphill_leaning_rule: "fia-v9.3".to_owned(),
                        bark_basis: "outside-bark".to_owned(),
                        age_ref: "bh".to_owned(),
                        measured: true,
                    },
                });
            }

            let mut tag_bytes = Vec::with_capacity(12);
            tag_bytes.extend_from_slice(&rep.to_le_bytes());
            tag_bytes.extend_from_slice(&(c as u32).to_le_bytes());
            tag_bytes.extend_from_slice(&(p as u32).to_le_bytes());

            pairs.push(FiaPairRow {
                id: Digest32::derive("GATE-GROW-RECOVER-01/row", &tag_bytes),
                lineage: Digest32::derive("GATE-GROW-RECOVER-01/lineage", &tag_bytes),
                county,
                prev_meas_year: 2018,
                meas_year: 2023,
                remper_y: remper_ratio,
                water_mm_y: Known::Unknown(UnknownWhy::Unrecorded),
                site: Known::Unknown(UnknownWhy::Unrecorded),
                eco_unit: Known::Is(EcoUnitCode("232Fb".to_owned())),
                conds: vec![FiaPairCond {
                    cond_id: 1,
                    condprop: Ratio::new(1, 1).unwrap(),
                    slope_pct: Known::Is(2),
                    aspect_deg: Known::Is(180),
                    si_ft: Known::Is(qty(si, FIA_UNIT_FEET)),
                    stdage_y: Known::Is(16),
                    siteclcd: Known::Is(3),
                    fortypcd: 161,
                    stdorgcd: 1,
                    trtcd: [0, 0, 0],
                    site_trees: Vec::new(),
                }],
                stems,
            });
        }

        let snap = FiaSnapshotRef {
            state: StateCode::new("TX").unwrap(),
            source: SourceId::new("recover-01-synthetic").unwrap(),
            release: "recover-v1".to_owned(),
            content_sha256: Sha256(root_digest.0),
        };
        FiaPairCorpus::new(
            vec![snap],
            ForestTime::from_micros(1_780_272_000_000_000),
            RECOVER_VOLUME_EDITION.to_owned(),
            vec![(StateCode::new("TX").unwrap(), EvalType::ExpGrow, 480001)],
            Digest32::derive(self.probe.seed_domain(), b"no-holdout"),
            pairs,
        )
    }
}

fn qty(v: f64, unit: MeasUnit) -> QtyValue {
    QtyValue {
        v,
        unit,
        bases: BasisSet::new(),
    }
}

fn zero_cr1_cov(dim: usize, clusters: u32) -> Cr1Covariance {
    Cr1Covariance {
        dim,
        clusters: clusters.max(2),
        entries: vec![0.0; dim * dim],
    }
    .validated()
    .expect("valid zero CR1 fallback")
}

fn opt_finite_value(v: f64) -> Value {
    if v.is_finite() {
        v.to_value()
    } else {
        Value::Null
    }
}

fn recovery_fit_contract(probe: Probe) -> GrowthFitContract {
    let estimator = match probe {
        Probe::Zero => GrowthEstimatorKind::HurdleCensoredEiv {
            meas_sd: qty(SIGMA_MEAS_IN, FIA_UNIT_INCHES),
            rounding: qty(ROUNDING_IN, FIA_UNIT_INCHES),
        },
        Probe::Main | Probe::Low | Probe::Height | Probe::Mortality => {
            GrowthEstimatorKind::LatentEndpointEiv {
                meas_sd: qty(SIGMA_MEAS_IN, FIA_UNIT_INCHES),
                rounding: qty(ROUNDING_IN, FIA_UNIT_INCHES),
            }
        }
    };
    GrowthFitContract {
        estimand: GrowthEstimand::SurvivorConditional,
        mortality_estimand: MortalityEstimand::IndependentCensoring {
            assumption: "RECOVER-01 exact-marginal Gaussian copula (rho=0.10)".to_owned(),
        },
        estimator,
        includes_nonpositive: true,
        height_change_rule: HeightChangeRule::ExplicitCovariate,
    }
}

/// Derived 32-byte `SeedRoot` digest for `probe.seed_domain()` (`B3D-WP-05a-49`).
pub fn seed_root_bytes(probe: Probe) -> Digest32 {
    rand::seed_root(probe.seed_domain(), RECOVER_KERNEL_WORD).0
}

/// Canonical P-8 parameter block pinning every §14.8 DGP constant (`BD-168`).
pub fn pinned_dgp_params_value() -> Value {
    obj([
        ("beta_g_true", BETA_G_TRUE.to_vec().to_value()),
        ("beta_m_true", BETA_M_TRUE.to_vec().to_value()),
        ("chi2_3_crit", CHI2_3_CRIT.to_value()),
        ("chi2_4_crit", CHI2_4_CRIT.to_value()),
        ("chi2_7_crit", CHI2_7_CRIT.to_value()),
        ("copula_rho", COPULA_RHO.to_value()),
        ("counties", (RECOVER_COUNTIES as u64).to_value()),
        ("domain", Value::str(RECOVER_DOMAIN)),
        ("kernel_word", RECOVER_KERNEL_WORD.to_value()),
        ("min_passes", (RECOVER_MIN_PASSES as u64).to_value()),
        (
            "plots_per_county",
            (RECOVER_PLOTS_PER_COUNTY as u64).to_value(),
        ),
        ("probe_height_ft", PROBE_HEIGHT_FT.to_value()),
        ("probe_low_beta0", PROBE_LOW_BETA0.to_value()),
        ("probe_mort_eta_slope", PROBE_MORT_ETA_SLOPE.to_value()),
        (
            "probe_taper_slope_per_ft",
            PROBE_TAPER_SLOPE_PER_FT.to_value(),
        ),
        ("probe_zero_ddbh_max_in", PROBE_ZERO_DDBH_MAX_IN.to_value()),
        ("probe_zero_foil_min_in", PROBE_ZERO_FOIL_MIN_IN.to_value()),
        ("reps_per_arm", (RECOVER_REPS_PER_ARM as u64).to_value()),
        ("rounding_in", ROUNDING_IN.to_value()),
        ("sigma_eta", SIGMA_ETA.to_value()),
        ("sigma_meas_in", SIGMA_MEAS_IN.to_value()),
        ("sigma_u_c", SIGMA_U_C.to_value()),
        ("trees_per_plot", (RECOVER_TREES_PER_PLOT as u64).to_value()),
        ("volume_edition", Value::str(RECOVER_VOLUME_EDITION)),
    ])
}

/// BLAKE3 digest of [`pinned_dgp_params_value`] canonical P-8 bytes (`BD-168`).
pub fn pinned_dgp_params_digest() -> Digest32 {
    let bytes = canonical::encode(&pinned_dgp_params_value()).expect("pinned DGP params P-8");
    Digest32::derive(RECOVER_DOMAIN, &bytes)
}

/// Complete recovery summary logged by `GATE-GROW-RECOVER-01` (`BD-167`, `BD-168`).
#[derive(Clone, Debug, PartialEq)]
pub struct RecoveryReport {
    pub k: usize,
    pub w_g: f64,
    pub w_m: f64,
    pub w: f64,
    pub recovered: bool,
    pub per_coef_within_2se: [bool; RECOVER_K],
    pub foil_mean_ddbh: Option<f64>,
    pub pi_hat: Option<f64>,
    pub predicted_ref_ddbh_in: f64,
    pub probe: Probe,
    pub replicate: u32,
    pub growth_fit: GrowthFit,
    pub mortality_fit: Option<MortalityFit>,
    pub growth_receipt: FitReceipt,
    pub growth_receipt_digest: Digest32,
    pub mortality_receipt: Option<FitReceipt>,
    pub mortality_receipt_digest: Option<Digest32>,
}

fn fits_converged(probe: Probe, growth: &GrowthFit, mortality: Option<&MortalityFit>) -> bool {
    growth.converged
        && match probe {
            Probe::Main | Probe::Mortality => mortality.is_some_and(|fit| fit.converged),
            Probe::Zero | Probe::Low | Probe::Height => mortality.is_none(),
        }
}

/// The mortality sensitivity arm reports the joint statistic for comparison.
/// Only the pass rule decides which arms count toward acceptance.
fn recovered_at(probe: Probe, converged: bool, w: f64, w_g: f64, ddbh: f64) -> bool {
    converged
        && match probe {
            Probe::Main | Probe::Mortality => w.is_finite() && w <= CHI2_7_CRIT,
            Probe::Zero => ddbh.is_finite() && ddbh <= PROBE_ZERO_DDBH_MAX_IN,
            Probe::Low | Probe::Height => w_g.is_finite() && w_g <= CHI2_4_CRIT,
        }
}

impl RecoveryReport {
    /// True iff every fit required for this arm converged (`B3D-WP-05a-46`).
    pub fn converged(&self) -> bool {
        fits_converged(self.probe, &self.growth_fit, self.mortality_fit.as_ref())
    }
}

impl Canonical for RecoveryReport {
    fn to_value(&self) -> Value {
        let within_arr = Value::Array(
            self.per_coef_within_2se
                .iter()
                .map(|b| b.to_value())
                .collect(),
        );
        obj([
            ("converged", self.converged().to_value()),
            ("foil_mean_ddbh", self.foil_mean_ddbh.to_value()),
            (
                "growth_receipt_digest",
                self.growth_receipt_digest.to_value(),
            ),
            ("k", (self.k as u64).to_value()),
            (
                "mortality_receipt_digest",
                self.mortality_receipt_digest.to_value(),
            ),
            ("per_coef_within_2se", within_arr),
            ("pi_hat", self.pi_hat.to_value()),
            (
                "predicted_ref_ddbh_in",
                opt_finite_value(self.predicted_ref_ddbh_in),
            ),
            ("probe", self.probe.to_value()),
            (
                "recovered",
                ReplicateOutcome::from_report(self)
                    .effective_recovered(self.probe)
                    .to_value(),
            ),
            ("replicate", self.replicate.to_value()),
            ("w", opt_finite_value(self.w)),
            ("w_g", opt_finite_value(self.w_g)),
            ("w_m", opt_finite_value(self.w_m)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let _ = require_fields(
            value,
            &[
                "converged",
                "foil_mean_ddbh",
                "growth_receipt_digest",
                "k",
                "mortality_receipt_digest",
                "per_coef_within_2se",
                "pi_hat",
                "predicted_ref_ddbh_in",
                "probe",
                "recovered",
                "replicate",
                "w",
                "w_g",
                "w_m",
            ],
        )?;
        Err(CanonicalError::new(
            0,
            "RecoveryReport is a write-only summary record; reconstruct via recovery::report",
        ))
    }
}

/// Run one replicate of `probe` through the production fit pipeline and return [`RecoveryReport`]
/// (`BD-167`, `BD-168`).
///
/// Under `cfg(any(test, feature = "t-layer"))`, Probe (1) (`Zero`) also records
/// `foil_mean_ddbh = Some(mean_positive_ddbh_in)` from `run_positive_only_foil`; in release builds
/// without `t-layer`, `foil_mean_ddbh` is `None` because the foil kernel is not compiled.
#[allow(clippy::result_large_err)]
pub fn report(
    probe: Probe,
    replicate: u32,
    ctl: &KernelCtl<'_>,
) -> Result<RecoveryReport, KernelStop> {
    let dgp = RecoveryDgp::new(probe);
    let corpus = dgp.simulate(replicate)?;
    let taper = if probe == Probe::Height {
        Some(RecoveryDgp::height_taper_card())
    } else {
        None
    };

    let growth_design = build_growth_design(
        &corpus,
        None,
        taper.as_ref(),
        HeightChangeRule::ExplicitCovariate,
    )?;

    let growth_fit = match probe {
        Probe::Zero => {
            let cfg = EivConfig {
                estimator: ProductionEstimator::HurdleCensoredEiv {
                    meas_sd_in: SIGMA_MEAS_IN,
                    rounding_in: ROUNDING_IN,
                },
                law: EndpointLaw::RecoverDgp,
                d0_domain: D0Domain::RECOVER_DEFAULT,
            };
            fit_hurdle(&growth_design, &cfg, ctl)?
        }
        Probe::Main | Probe::Low | Probe::Height | Probe::Mortality => {
            let cfg = EivConfig {
                estimator: ProductionEstimator::LatentEndpointEiv {
                    meas_sd_in: SIGMA_MEAS_IN,
                    rounding_in: ROUNDING_IN,
                },
                law: EndpointLaw::RecoverDgp,
                d0_domain: D0Domain::RECOVER_DEFAULT,
            };
            fit_latent_endpoint(&growth_design, &cfg, ctl)?
        }
    };

    let mortality_fit = match probe {
        Probe::Main | Probe::Mortality => {
            let mort_design = build_mortality_design(&corpus, None)?;
            let estimand = MortalityEstimand::IndependentCensoring {
                assumption: "RECOVER-01 exact-marginal Gaussian copula (rho=0.10)".to_owned(),
            };
            Some(fit_cloglog(&mort_design, &estimand, ctl)?)
        }
        Probe::Zero | Probe::Low | Probe::Height => None,
    };

    let beta_g_true = probe.true_beta_g();
    let mut per_coef_within_2se = [false; RECOVER_K];

    let w_g = if growth_fit.converged && probe != Probe::Zero {
        match &growth_fit.cov_cr1 {
            Some(cov) => {
                for idx in 0..4 {
                    let se = cov.se(idx).unwrap_or(f64::INFINITY);
                    per_coef_within_2se[idx] =
                        (growth_fit.beta[idx] - beta_g_true[idx]).abs() <= 2.0 * se;
                }
                cov.wald_stat(
                    &ParamVector(growth_fit.beta.to_vec()),
                    &ParamVector(beta_g_true.to_vec()),
                )
                .unwrap_or(f64::INFINITY)
            }
            None => f64::INFINITY,
        }
    } else if probe == Probe::Zero {
        0.0
    } else {
        f64::INFINITY
    };

    let w_m = match &mortality_fit {
        Some(mf) if mf.converged => match &mf.cov_cr1 {
            Some(cov) => {
                for idx in 0..3 {
                    let se = cov.se(idx).unwrap_or(f64::INFINITY);
                    per_coef_within_2se[4 + idx] =
                        (mf.alpha[idx] - BETA_M_TRUE[idx]).abs() <= 2.0 * se;
                }
                cov.wald_stat(
                    &ParamVector(mf.alpha.to_vec()),
                    &ParamVector(BETA_M_TRUE.to_vec()),
                )
                .unwrap_or(f64::INFINITY)
            }
            None => f64::INFINITY,
        },
        Some(_) => f64::INFINITY,
        None => 0.0,
    };

    let w = w_g + w_m;
    let predicted_ref_ddbh_in = growth_fit.predict_ddbh(&ReferenceStem::RECOVER_REF);

    #[cfg(any(test, feature = "t-layer"))]
    let foil_mean_ddbh = if probe == Probe::Zero {
        Some(run_positive_only_foil(&growth_design)?.mean_positive_ddbh_in)
    } else {
        None
    };
    #[cfg(not(any(test, feature = "t-layer")))]
    let foil_mean_ddbh: Option<f64> = None;

    let converged = fits_converged(probe, &growth_fit, mortality_fit.as_ref());
    let recovered = recovered_at(probe, converged, w, w_g, predicted_ref_ddbh_in);

    if !w.is_finite() && recovered {
        return Err(KernelStop::Refused(ref_218(
            "growth.fit.recovery.nonfinite_wald",
        )));
    }

    let seed_digest = seed_root_bytes(probe);
    let contract = recovery_fit_contract(probe);
    let pairs_count = corpus.pairs.len() as u64;

    let mut growth_params = Vec::with_capacity(6);
    growth_params.extend_from_slice(&growth_fit.beta);
    growth_params.push(growth_fit.sigma_zeta);
    if let Some(pi) = growth_fit.pi_hat {
        growth_params.push(pi);
    }
    let growth_form = Digest32::derive(
        RECOVER_DOMAIN,
        if probe == Probe::Zero {
            b"form/growth-hurdle-eiv-v1"
        } else {
            b"form/growth-latent-eiv-v1"
        },
    );
    let growth_receipt = FitReceipt {
        contract: contract.clone(),
        lineage: DataLineage::None,
        form: growth_form,
        stems: growth_fit.n,
        pairs: pairs_count,
        counties: growth_fit.counties,
        cv_nll_path: growth_fit.nll_path.clone(),
        params: growth_params,
        cr1_cov: growth_fit
            .cov_cr1
            .clone()
            .unwrap_or_else(|| zero_cr1_cov(4, growth_fit.counties)),
        recovery: Some(seed_digest),
        determinism: growth_fit.determinism,
        converged: growth_fit.converged,
    };
    let growth_receipt_digest = growth_receipt.digest()?;

    let (mortality_receipt, mortality_receipt_digest) = match &mortality_fit {
        Some(mf) => {
            let mr = FitReceipt {
                contract,
                lineage: DataLineage::None,
                form: Digest32::derive(RECOVER_DOMAIN, b"form/mortality-cloglog-v1"),
                stems: mf.n,
                pairs: pairs_count,
                counties: mf.counties,
                cv_nll_path: mf.nll_path.clone(),
                params: mf.alpha.to_vec(),
                cr1_cov: mf
                    .cov_cr1
                    .clone()
                    .unwrap_or_else(|| zero_cr1_cov(3, mf.counties)),
                recovery: Some(seed_digest),
                determinism: mf.determinism,
                converged: mf.converged,
            };
            let dig = mr.digest()?;
            (Some(mr), Some(dig))
        }
        None => (None, None),
    };

    Ok(RecoveryReport {
        k: RECOVER_K,
        w_g,
        w_m,
        w,
        recovered,
        per_coef_within_2se,
        foil_mean_ddbh,
        pi_hat: growth_fit.pi_hat,
        predicted_ref_ddbh_in,
        probe,
        replicate,
        growth_fit,
        mortality_fit,
        growth_receipt,
        growth_receipt_digest,
        mortality_receipt,
        mortality_receipt_digest,
    })
}

/// Lightweight per-replicate outcome logged in `GATE-GROW-RECOVER-01` measurement blocks (`BD-168`).
#[derive(Clone, Debug, PartialEq)]
pub struct ReplicateOutcome {
    pub replicate: u32,
    pub converged: bool,
    pub w_g: f64,
    pub w_m: f64,
    pub w: f64,
    pub predicted_ref_ddbh_in: f64,
    pub per_coef_within_2se: [bool; RECOVER_K],
    pub foil_mean_ddbh: Option<f64>,
    pub growth_receipt_digest: Digest32,
    pub mortality_receipt_digest: Option<Digest32>,
}

impl ReplicateOutcome {
    pub fn from_report(rep: &RecoveryReport) -> Self {
        Self {
            replicate: rep.replicate,
            converged: rep.converged(),
            w_g: rep.w_g,
            w_m: rep.w_m,
            w: rep.w,
            predicted_ref_ddbh_in: rep.predicted_ref_ddbh_in,
            per_coef_within_2se: rep.per_coef_within_2se,
            foil_mean_ddbh: rep.foil_mean_ddbh,
            growth_receipt_digest: rep.growth_receipt_digest,
            mortality_receipt_digest: rep.mortality_receipt_digest,
        }
    }

    /// §14.8 recovery rule for one replicate (`B3D-WP-05a-46`): a non-converged replicate NEVER
    /// counts as recovered, even if its partial `W` or `ΔDBH` lies below the threshold.
    pub fn effective_recovered(&self, probe: Probe) -> bool {
        recovered_at(
            probe,
            self.converged,
            self.w,
            self.w_g,
            self.predicted_ref_ddbh_in,
        )
    }

    fn to_p8_value(&self, probe: Probe) -> Value {
        obj([
            ("converged", self.converged.to_value()),
            (
                "per_coef_within_2se",
                self.per_coef_within_2se.to_vec().to_value(),
            ),
            (
                "growth_receipt_digest",
                self.growth_receipt_digest.to_value(),
            ),
            (
                "mortality_receipt_digest",
                self.mortality_receipt_digest.to_value(),
            ),
            (
                "predicted_ref_ddbh_in",
                opt_finite_value(self.predicted_ref_ddbh_in),
            ),
            ("recovered", self.effective_recovered(probe).to_value()),
            ("rep", self.replicate.to_value()),
            ("w", opt_finite_value(self.w)),
            ("w_g", opt_finite_value(self.w_g)),
            ("w_m", opt_finite_value(self.w_m)),
        ])
    }
}

/// Summary of all replicates executed for one [`Probe`] arm (`BD-168`).
#[derive(Clone, Debug, PartialEq)]
pub struct ArmSummary {
    pub probe: Probe,
    pub total: usize,
    pub converged_count: usize,
    pub recovered_count: usize,
    pub per_coef_within_2se_counts: [usize; RECOVER_K],
    pub foil_mean_ddbh_avg: Option<f64>,
    pub replicates: Vec<ReplicateOutcome>,
}

struct ArmTotals {
    converged_count: usize,
    recovered_count: usize,
    per_coef_within_2se_counts: [usize; RECOVER_K],
    foil_mean_ddbh_avg: Option<f64>,
}

impl ArmTotals {
    fn from_rows(probe: Probe, replicates: &[ReplicateOutcome]) -> Self {
        let mut converged_count = 0usize;
        let mut recovered_count = 0usize;
        let mut per_coef_within_2se_counts = [0usize; RECOVER_K];
        let mut foil_sum = 0.0_f64;
        let mut foil_n = 0usize;

        for out in replicates {
            if out.converged {
                converged_count += 1;
            }
            if out.effective_recovered(probe) {
                recovered_count += 1;
            }
            for (slot, hit) in per_coef_within_2se_counts
                .iter_mut()
                .zip(out.per_coef_within_2se.iter())
            {
                if *hit {
                    *slot += 1;
                }
            }
            if let Some(f) = out.foil_mean_ddbh
                && f.is_finite()
            {
                foil_sum += f;
                foil_n += 1;
            }
        }

        let foil_mean_ddbh_avg = if foil_n > 0 {
            Some(foil_sum / (foil_n as f64))
        } else {
            None
        };

        Self {
            converged_count,
            recovered_count,
            per_coef_within_2se_counts,
            foil_mean_ddbh_avg,
        }
    }
}

impl ArmSummary {
    pub fn from_outcomes(probe: Probe, replicates: Vec<ReplicateOutcome>) -> Self {
        let actual = ArmTotals::from_rows(probe, &replicates);
        Self {
            probe,
            total: replicates.len(),
            converged_count: actual.converged_count,
            recovered_count: actual.recovered_count,
            per_coef_within_2se_counts: actual.per_coef_within_2se_counts,
            foil_mean_ddbh_avg: actual.foil_mean_ddbh_avg,
            replicates,
        }
    }

    fn to_p8_value(&self) -> Value {
        let counts = Value::Array(
            self.per_coef_within_2se_counts
                .iter()
                .map(|&c| (c as u64).to_value())
                .collect(),
        );
        let reps = Value::Array(
            self.replicates
                .iter()
                .map(|r| r.to_p8_value(self.probe))
                .collect(),
        );
        obj([
            ("converged", (self.converged_count as u64).to_value()),
            ("per_coef_within_2se_counts", counts),
            ("probe", self.probe.to_value()),
            ("recovered", (self.recovered_count as u64).to_value()),
            ("replicates", reps),
            ("seed_root", seed_root_bytes(self.probe).to_value()),
            ("total", (self.total as u64).to_value()),
        ])
    }
}

/// All five §14.8 arms (Main + FS-04 Probes 1–4) collected for `GATE-GROW-RECOVER-01` (`BD-168`).
#[derive(Clone, Debug, PartialEq)]
pub struct Recover01Suite {
    pub main: ArmSummary,
    pub zero: ArmSummary,
    pub low: ArmSummary,
    pub height: ArmSummary,
    pub mortality: ArmSummary,
}

/// Gate verdict for `GATE-GROW-RECOVER-01` (`BD-168`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recover01Verdict {
    Pass,
    Fail,
}

impl Recover01Verdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
        }
    }
}

/// Structured evaluation of the §14.8 PASS rule (`BD-168`).
#[derive(Clone, Debug, PartialEq)]
pub struct PassRuleEvaluation {
    pub verdict: Recover01Verdict,
    pub min_recovered: usize,
    pub main_passed: bool,
    pub zero_passed: bool,
    pub zero_foil_control_passed: bool,
    pub low_passed: bool,
    pub height_passed: bool,
    pub main_recovered: usize,
    pub zero_recovered: usize,
    pub low_recovered: usize,
    pub height_recovered: usize,
    pub mortality_recovered_diagnostic: usize,
    pub zero_foil_mean_ddbh: Option<f64>,
}

/// Evaluate the §14.8 `GATE-GROW-RECOVER-01` PASS rule (`BD-168`):
/// - PASS iff Main and Probes (1)–(3) (`zero`, `low`, `height`) each recover in `>= min_recovered`
///   replicates AND Probe (1) `PositiveOnlyFoil` mean `ΔDBH >= 0.15 in`.
/// - Probe (4) (`mortality`) is diagnostic only: logged, never counted toward PASS.
/// - All five rosters must be complete. A malformed summary cannot pass, and
///   [`measurement_block_p8`] refuses it instead of publishing a measured miss.
pub fn evaluate_recover01_pass_rule(
    suite: &Recover01Suite,
    min_recovered: usize,
) -> PassRuleEvaluation {
    let complete = evidence::complete(suite, min_recovered);
    summarize_pass_rule(suite, min_recovered, complete)
}

fn summarize_pass_rule(
    suite: &Recover01Suite,
    min_recovered: usize,
    complete: bool,
) -> PassRuleEvaluation {
    let main_passed = complete && suite.main.recovered_count >= min_recovered;
    let zero_passed = complete && suite.zero.recovered_count >= min_recovered;
    let low_passed = complete && suite.low.recovered_count >= min_recovered;
    let height_passed = complete && suite.height.recovered_count >= min_recovered;
    let zero_foil_control_passed = complete
        && suite
            .zero
            .foil_mean_ddbh_avg
            .is_some_and(|m| m >= PROBE_ZERO_FOIL_MIN_IN);

    let verdict =
        if main_passed && zero_passed && zero_foil_control_passed && low_passed && height_passed {
            Recover01Verdict::Pass
        } else {
            Recover01Verdict::Fail
        };

    PassRuleEvaluation {
        verdict,
        min_recovered,
        main_passed,
        zero_passed,
        zero_foil_control_passed,
        low_passed,
        height_passed,
        main_recovered: suite.main.recovered_count,
        zero_recovered: suite.zero.recovered_count,
        low_recovered: suite.low.recovered_count,
        height_recovered: suite.height.recovered_count,
        mortality_recovered_diagnostic: suite.mortality.recovered_count,
        zero_foil_mean_ddbh: suite.zero.foil_mean_ddbh_avg,
    }
}

fn matches_panel(suite: &Recover01Suite, eval: &PassRuleEvaluation) -> bool {
    evidence::complete(suite, eval.min_recovered)
        && *eval == summarize_pass_rule(suite, eval.min_recovered, true)
}

/// Run replicates `1..=reps` for a single arm (`probe`) and aggregate its [`ArmSummary`].
#[allow(clippy::result_large_err)]
pub fn run_arm(probe: Probe, reps: u32, ctl: &KernelCtl<'_>) -> Result<ArmSummary, KernelStop> {
    let mut outcomes = Vec::with_capacity(reps as usize);
    for r in 1..=reps {
        let rep = report(probe, r, ctl)?;
        outcomes.push(ReplicateOutcome::from_report(&rep));
    }
    Ok(ArmSummary::from_outcomes(probe, outcomes))
}

/// Run all five §14.8 arms (`Main`, `Zero`, `Low`, `Height`, `Mortality`) for replicates
/// `1..=reps_per_arm` (`BD-168`).
#[allow(clippy::result_large_err)]
pub fn run_suite(reps_per_arm: u32, ctl: &KernelCtl<'_>) -> Result<Recover01Suite, KernelStop> {
    Ok(Recover01Suite {
        main: run_arm(Probe::Main, reps_per_arm, ctl)?,
        zero: run_arm(Probe::Zero, reps_per_arm, ctl)?,
        low: run_arm(Probe::Low, reps_per_arm, ctl)?,
        height: run_arm(Probe::Height, reps_per_arm, ctl)?,
        mortality: run_arm(Probe::Mortality, reps_per_arm, ctl)?,
    })
}

/// Canonical P-8 JSON measurement block `{"controls":...,"results":...,"thresholds":...}` printed
/// as the final stdout line of `gate_grow_recover_01` (`BD-168`).
#[allow(clippy::result_large_err)]
pub fn measurement_block_p8(
    suite: &Recover01Suite,
    eval: &PassRuleEvaluation,
) -> Result<String, Refusal> {
    if !matches_panel(suite, eval) {
        return Err(ref_218("growth.fit.recovery.inconsistent_measurements"));
    }
    let foil_per_rep = Value::Array(
        suite
            .zero
            .replicates
            .iter()
            .map(|r| {
                obj([
                    ("foil_mean_ddbh_in", r.foil_mean_ddbh.to_value()),
                    ("rep", r.replicate.to_value()),
                ])
            })
            .collect(),
    );
    let controls = obj([
        (
            "positive_only_foil",
            obj([
                ("control_passed", eval.zero_foil_control_passed.to_value()),
                ("mean_ddbh_in", eval.zero_foil_mean_ddbh.to_value()),
                ("min_threshold_in", PROBE_ZERO_FOIL_MIN_IN.to_value()),
                ("per_replicate", foil_per_rep),
            ]),
        ),
        ("probe_4_mortality_diagnostic", suite.mortality.to_p8_value()),
    ]);
    let results = obj([
        ("height", suite.height.to_p8_value()),
        ("k", (RECOVER_K as u64).to_value()),
        ("low", suite.low.to_p8_value()),
        ("main", suite.main.to_p8_value()),
        ("verdict", Value::str(eval.verdict.as_str())),
        ("zero", suite.zero.to_p8_value()),
    ]);
    let thresholds = obj([
        ("chi2_3_crit", CHI2_3_CRIT.to_value()),
        ("chi2_4_crit", CHI2_4_CRIT.to_value()),
        ("chi2_7_crit", CHI2_7_CRIT.to_value()),
        ("dgp_params_digest", pinned_dgp_params_digest().to_value()),
        ("fit_receipt_domain", Value::str(FIT_RECEIPT_DOMAIN)),
        ("k", (RECOVER_K as u64).to_value()),
        ("min_recovered", (eval.min_recovered as u64).to_value()),
        ("probe_zero_ddbh_max_in", PROBE_ZERO_DDBH_MAX_IN.to_value()),
        ("probe_zero_foil_min_in", PROBE_ZERO_FOIL_MIN_IN.to_value()),
        ("reps_per_arm", (suite.main.total as u64).to_value()),
        ("seed_root_domain", Value::str(RECOVER_DOMAIN)),
        (
            "seed_root_hex",
            seed_root_bytes(Probe::Main).to_hex().to_value(),
        ),
    ]);
    let doc = obj([
        ("controls", controls),
        ("results", results),
        ("thresholds", thresholds),
    ]);
    let bytes = canonical::encode(&doc).map_err(|_| ref_218("growth.fit.recovery.measure_p8"))?;
    String::from_utf8(bytes).map_err(|_| ref_218("growth.fit.recovery.measure_utf8"))
}

/// Shared test helper caching Main DGP replicates 0..10 so `eiv::tests`, `mortality::tests`, and
/// `cluster::tests` verify the exact deterministic 10-replicate panel without redundant work.
#[cfg(test)]
pub(crate) fn cached_main_reps_0_to_9() -> &'static [RecoveryReport] {
    use fforest_core::kernelctl::{DeterminismClass, NeverCancel, WorkBudget};
    use std::sync::OnceLock;

    static CACHE: OnceLock<Vec<RecoveryReport>> = OnceLock::new();
    CACHE.get_or_init(|| {
        static NC: NeverCancel = NeverCancel;
        let ctl = KernelCtl {
            seed: PhiloxKey {
                seed: 1,
                kernel: RECOVER_KERNEL_WORD,
                tile: 0,
            },
            now: ForestTime::from_micros(1_780_272_000_000_000),
            budget: WorkBudget {
                stand_years: 0,
                solver_iters: 100,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NC,
        };
        (0u32..10)
            .map(|r| report(Probe::Main, r, &ctl).expect("main recovery replicate"))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    mod evidence;

    /// Seeded full-size diagnostic from the original 500-row replay.
    /// This is a converged fit outside the reported joint ellipsoid.
    #[test]
    fn mortality_diagnostic_agrees_with_the_replayed_row() {
        let mut r = report(Probe::Mortality, 6, &test_ctl()).unwrap();
        assert!(r.converged());
        assert_eq!(
            r.growth_receipt_digest.to_hex(),
            "0629ecced8cd5ef168816aa0796cee8bca208ab26c6d413839c65c6381d59019"
        );
        assert_eq!(
            r.mortality_receipt_digest.unwrap().to_hex(),
            "e9e99d07d061a1c000a0825587e7d78a86c6fe5c44a9242809548eac118f980a"
        );
        assert_eq!(r.w, 14.868443089133903);
        let recovered = ReplicateOutcome::from_report(&r).effective_recovered(Probe::Mortality);
        assert!(!recovered);
        assert_eq!(r.recovered, recovered);
        assert_eq!(r.to_value().get("recovered"), Some(&Value::Bool(false)));
        r.mortality_fit = None;
        assert!(!r.converged());
        r.probe = Probe::Main;
        assert!(!r.converged());
    }

    #[test]
    fn joint_report_requires_both_fits() {
        let mut r = cached_main_reps_0_to_9()[1].clone();
        assert!(r.converged());
        r.probe = Probe::Height;
        assert!(!r.converged());
        r.probe = Probe::Main;
        r.mortality_fit = None;
        assert!(!r.converged());
        assert_eq!(r.to_value().get("recovered"), Some(&Value::Bool(false)));
    }

    use super::*;
    use crate::fit::contract::{CardBindingMeta, bind_card, check as check_contract, test_helpers};
    use fforest_core::ids::SourceRef;
    use fforest_core::kernelctl::{DeterminismClass, NeverCancel, WorkBudget};
    use fforest_core::units::EvidenceClass;

    fn test_ctl() -> KernelCtl<'static> {
        static NC: NeverCancel = NeverCancel;
        KernelCtl {
            seed: PhiloxKey {
                seed: 1,
                kernel: RECOVER_KERNEL_WORD,
                tile: 0,
            },
            now: ForestTime::from_micros(1_780_272_000_000_000),
            budget: WorkBudget {
                stand_years: 0,
                solver_iters: 100,
            },
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NC,
        }
    }

    /// Build a canonical P-8 `xtask::gates::MeasureDoc` JSON line compatible with
    /// `e2e/gate_harness_exec.sh` and `xtask gate record` (`FMT-GATEREC-1`).
    fn build_xtask_measure_doc_json(
        suite: &Recover01Suite,
        eval: &PassRuleEvaluation,
    ) -> String {
        assert!(matches_panel(suite, eval));
        // Planted negative control: production fit contract MUST refuse `PositiveOnlyFoil`
        // with `FFOREST-REF-218` (exit 8, INV-GROW-18).
        let mut foil_contract = recovery_fit_contract(Probe::Main);
        foil_contract.estimator = GrowthEstimatorKind::PositiveOnlyFoil;
        let (foil_obs_code, foil_exit, foil_diag_bytes) = match check_contract(&foil_contract) {
            Err(r) => (
                Some(i64::from(r.code().0)),
                i64::from(r.exit().0),
                format!("{} {}", r.code(), r.where_().as_str()).into_bytes(),
            ),
            Ok(_) => (None, 0i64, b"unexpected-ok".to_vec()),
        };
        let foil_ctrl_digest = Digest32::derive("GATE-GROW-RECOVER-01/control", &foil_diag_bytes);
        let controls = Value::Array(vec![Value::Array(vec![
            Value::str("inv_grow_18_positive_only_foil_refused"),
            Value::Int(218),
            foil_obs_code.map_or(Value::Null, |c| Value::Int(i128::from(c))),
            Value::Int(i128::from(foil_exit)),
            Value::str(foil_ctrl_digest.to_hex()),
        ])]);

        let inputs = Value::Array(vec![
            Value::str("crates/fforest-growth/src/fit/cluster.rs"),
            Value::str("crates/fforest-growth/src/fit/contract.rs"),
            Value::str("crates/fforest-growth/src/fit/design.rs"),
            Value::str("crates/fforest-growth/src/fit/eiv.rs"),
            Value::str("crates/fforest-growth/src/fit/mortality.rs"),
            Value::str("crates/fforest-growth/src/fit/recovery.rs"),
        ]);

        let thresholds = Value::Array(vec![
            Value::Array(vec![
                Value::str("main_wald_k7"),
                Value::str(format!(
                    "W = W_g + W_m <= {CHI2_7_CRIT} in >= {}/{}",
                    eval.min_recovered, suite.main.total
                )),
            ]),
            Value::Array(vec![
                Value::str("probe_1_zero_hurdle"),
                Value::str(format!(
                    "HurdleCensoredEiv ref dDBH <= {PROBE_ZERO_DDBH_MAX_IN} in in >= {}/{}",
                    eval.min_recovered, suite.zero.total
                )),
            ]),
            Value::Array(vec![
                Value::str("probe_1_foil_control"),
                Value::str(format!(
                    "PositiveOnlyFoil mean dDBH >= {PROBE_ZERO_FOIL_MIN_IN} in (exact 0.2076)"
                )),
            ]),
            Value::Array(vec![
                Value::str("probe_2_low_wald_k4"),
                Value::str(format!(
                    "W_g <= {CHI2_4_CRIT} in >= {}/{}",
                    eval.min_recovered, suite.low.total
                )),
            ]),
            Value::Array(vec![
                Value::str("probe_3_height_wald_k4"),
                Value::str(format!(
                    "W_g <= {CHI2_4_CRIT} in >= {}/{}",
                    eval.min_recovered, suite.height.total
                )),
            ]),
            Value::Array(vec![
                Value::str("probe_4_mortality_diagnostic"),
                Value::str("logged only; excluded from PASS rule"),
            ]),
        ]);

        let arm_receipts_digest = |arm: &ArmSummary| -> String {
            let mut buf = Vec::new();
            for r in &arm.replicates {
                buf.extend_from_slice(&r.growth_receipt_digest.0);
                if let Some(m) = r.mortality_receipt_digest {
                    buf.extend_from_slice(&m.0);
                }
            }
            Digest32::derive(FIT_RECEIPT_DOMAIN, &buf).to_hex()
        };

        let results = Value::Array(vec![
            Value::Array(vec![
                Value::str("seed_root_and_dgp_params"),
                Value::str(format!(
                    "seed_root={} dgp_params={}",
                    seed_root_bytes(Probe::Main).to_hex(),
                    pinned_dgp_params_digest().to_hex()
                )),
                Value::Bool(seed_root_bytes(Probe::Main).to_hex() == RECOVER_SEED_ROOT_HEX),
            ]),
            Value::Array(vec![
                Value::str("main_wald_k7"),
                Value::str(format!(
                    "recovered={}/{} converged={}/{} per_coef_2se={:?} receipts={}",
                    suite.main.recovered_count,
                    suite.main.total,
                    suite.main.converged_count,
                    suite.main.total,
                    suite.main.per_coef_within_2se_counts,
                    arm_receipts_digest(&suite.main)
                )),
                Value::Bool(eval.main_passed),
            ]),
            Value::Array(vec![
                Value::str("probe_1_zero_hurdle"),
                Value::str(format!(
                    "recovered={}/{} converged={}/{} receipts={}",
                    suite.zero.recovered_count,
                    suite.zero.total,
                    suite.zero.converged_count,
                    suite.zero.total,
                    arm_receipts_digest(&suite.zero)
                )),
                Value::Bool(eval.zero_passed),
            ]),
            Value::Array(vec![
                Value::str("probe_1_foil_control"),
                Value::str(format!(
                    "mean_ddbh_in={:.6} min_in={PROBE_ZERO_FOIL_MIN_IN}",
                    eval.zero_foil_mean_ddbh.unwrap_or(f64::NAN)
                )),
                Value::Bool(eval.zero_foil_control_passed),
            ]),
            Value::Array(vec![
                Value::str("probe_2_low_wald_k4"),
                Value::str(format!(
                    "recovered={}/{} converged={}/{} per_coef_2se={:?} receipts={}",
                    suite.low.recovered_count,
                    suite.low.total,
                    suite.low.converged_count,
                    suite.low.total,
                    suite.low.per_coef_within_2se_counts,
                    arm_receipts_digest(&suite.low)
                )),
                Value::Bool(eval.low_passed),
            ]),
            Value::Array(vec![
                Value::str("probe_3_height_wald_k4"),
                Value::str(format!(
                    "recovered={}/{} converged={}/{} per_coef_2se={:?} receipts={}",
                    suite.height.recovered_count,
                    suite.height.total,
                    suite.height.converged_count,
                    suite.height.total,
                    suite.height.per_coef_within_2se_counts,
                    arm_receipts_digest(&suite.height)
                )),
                Value::Bool(eval.height_passed),
            ]),
            Value::Array(vec![
                Value::str("probe_4_mortality_diagnostic"),
                Value::str(format!(
                    "diagnostic_recovered={}/{} converged={}/{} per_coef_2se={:?} receipts={}",
                    suite.mortality.recovered_count,
                    suite.mortality.total,
                    suite.mortality.converged_count,
                    suite.mortality.total,
                    suite.mortality.per_coef_within_2se_counts,
                    arm_receipts_digest(&suite.mortality)
                )),
                Value::Bool(true),
            ]),
        ]);

        let doc = obj([
            ("controls", controls),
            ("inputs", inputs),
            ("n", Value::Int(i128::from(suite.main.total as u64))),
            ("n_eff", Value::Null),
            ("results", results),
            ("synthetic", Value::Bool(true)),
            ("thresholds", thresholds),
        ]);
        let bytes = canonical::encode(&doc).expect("MeasureDoc P-8");
        String::from_utf8(bytes).expect("UTF-8")
    }

    #[test]
    fn reference_stem_pinned_kats() {
        // §14.8 pinned known answers at (10 in, BA = 90, SI = 70, 5 y):
        // Main ΔDBH = 1.02187 in, Low Probe ΔDBH = 0.0500000 in, Mortality p_mort = 0.068837.
        let mu_main = BETA_G_TRUE[0]
            + BETA_G_TRUE[1] * det::ln(10.0)
            + BETA_G_TRUE[2] * 90.0
            + BETA_G_TRUE[3] * 70.0;
        let ddbh_main = EndpointLaw::RecoverDgp.eval_d1(10.0, 5.0, det::exp(mu_main)) - 10.0;
        assert!((ddbh_main - 1.02187).abs() < 1e-4, "ddbh_main={ddbh_main}");

        let mu_low = PROBE_LOW_BETA0
            + BETA_G_TRUE[1] * det::ln(10.0)
            + BETA_G_TRUE[2] * 90.0
            + BETA_G_TRUE[3] * 70.0;
        let ddbh_low = EndpointLaw::RecoverDgp.eval_d1(10.0, 5.0, det::exp(mu_low)) - 10.0;
        assert!((ddbh_low - 0.05).abs() < 1e-6, "ddbh_low={ddbh_low}");

        let eta_m = BETA_M_TRUE[0] + BETA_M_TRUE[1] * 10.0 + BETA_M_TRUE[2] * 90.0;
        let p_mort = -det::expm1(-det::exp(eta_m) * 5.0);
        assert!((p_mort - 0.068837).abs() < 1e-5, "p_mort={p_mort}");
    }

    /// BD-168: `D_0*`, `BA`, `SI`, `CR` and `REMPER` are bit-identical across replicates 1 and 2,
    /// while `u_c`, `η`, `e_0` and `e_1` differ.
    #[test]
    fn covariates_fixed_across_replicates() {
        let dgp = RecoveryDgp::pinned();
        let rep1 = dgp.draw_replicate_latents(1);
        let rep2 = dgp.draw_replicate_latents(2);
        assert_eq!(rep1.len(), RECOVER_TOTAL_STEMS);
        assert_eq!(rep2.len(), RECOVER_TOTAL_STEMS);

        let mut diff_uc = 0usize;
        let mut diff_eta = 0usize;
        let mut diff_e0 = 0usize;
        let mut diff_e1 = 0usize;
        for (a, b) in rep1.iter().zip(rep2.iter()) {
            assert_eq!(
                a.covariates.d0_true_in.to_bits(),
                b.covariates.d0_true_in.to_bits()
            );
            assert_eq!(
                a.covariates.ba_ft2_ac.to_bits(),
                b.covariates.ba_ft2_ac.to_bits()
            );
            assert_eq!(a.covariates.si_ft.to_bits(), b.covariates.si_ft.to_bits());
            assert_eq!(a.covariates.cr_pct, b.covariates.cr_pct);
            assert_eq!(a.covariates.remper_centi, b.covariates.remper_centi);

            if a.u_c.to_bits() != b.u_c.to_bits() {
                diff_uc += 1;
            }
            if a.eta.to_bits() != b.eta.to_bits() {
                diff_eta += 1;
            }
            if a.e0.to_bits() != b.e0.to_bits() {
                diff_e0 += 1;
            }
            if a.e1.to_bits() != b.e1.to_bits() {
                diff_e1 += 1;
            }
        }
        assert_eq!(diff_uc, RECOVER_TOTAL_STEMS);
        assert_eq!(diff_eta, RECOVER_TOTAL_STEMS);
        assert_eq!(diff_e0, RECOVER_TOTAL_STEMS);
        assert_eq!(diff_e1, RECOVER_TOTAL_STEMS);

        // Also check the compiled S0 corpora match on exact plot/tree covariates.
        let c1 = dgp.simulate(1).unwrap();
        let c2 = dgp.simulate(2).unwrap();
        assert_eq!(c1.pairs.len(), c2.pairs.len());
        for (p1, p2) in c1.pairs.iter().zip(c2.pairs.iter()) {
            assert_eq!(p1.remper_y, p2.remper_y);
            assert_eq!(p1.conds[0].si_ft, p2.conds[0].si_ft);
            for (s1, s2) in p1.stems.iter().zip(p2.stems.iter()) {
                assert_eq!(s1.condition_ba, s2.condition_ba);
                assert_eq!(s1.prev_cr_pct, s2.prev_cr_pct);
            }
        }
    }

    /// BD-168: `/fs04-zero`, `/fs04-low`, `/fs04-height` and `/fs04-mortality` produce distinct
    /// noise streams while sharing bit-identical covariates with `Main` and each other.
    #[test]
    fn probe_suffix_streams_distinct() {
        let probes = [
            Probe::Main,
            Probe::Zero,
            Probe::Low,
            Probe::Height,
            Probe::Mortality,
        ];
        let draws: Vec<(Probe, Vec<LatentStemDraw>)> = probes
            .iter()
            .map(|&p| (p, RecoveryDgp::new(p).draw_replicate_latents(1)))
            .collect();

        let base_covs: Vec<FixedStemCovariates> =
            draws[0].1.iter().map(|d| d.covariates).collect();
        for (probe, panel) in &draws[1..] {
            assert_eq!(panel.len(), RECOVER_TOTAL_STEMS, "{probe:?}");
            for (a, b) in base_covs.iter().zip(panel.iter().map(|d| d.covariates)) {
                assert_eq!(a.d0_true_in.to_bits(), b.d0_true_in.to_bits(), "{probe:?}");
                assert_eq!(a.ba_ft2_ac.to_bits(), b.ba_ft2_ac.to_bits(), "{probe:?}");
                assert_eq!(a.si_ft.to_bits(), b.si_ft.to_bits(), "{probe:?}");
                assert_eq!(a.cr_pct, b.cr_pct, "{probe:?}");
                assert_eq!(a.remper_centi, b.remper_centi, "{probe:?}");
            }
        }

        // Every pair of probes must have distinct seed roots and distinct noise streams.
        for i in 0..draws.len() {
            for j in (i + 1)..draws.len() {
                let (pi, di) = &draws[i];
                let (pj, dj) = &draws[j];
                assert_ne!(
                    seed_root_bytes(*pi),
                    seed_root_bytes(*pj),
                    "{pi:?} vs {pj:?}"
                );
                assert_ne!(di[0].u_c.to_bits(), dj[0].u_c.to_bits(), "{pi:?} vs {pj:?}");
                assert_ne!(di[0].eta.to_bits(), dj[0].eta.to_bits(), "{pi:?} vs {pj:?}");
                assert_ne!(di[0].e0.to_bits(), dj[0].e0.to_bits(), "{pi:?} vs {pj:?}");
                assert_ne!(di[0].e1.to_bits(), dj[0].e1.to_bits(), "{pi:?} vs {pj:?}");
            }
        }
    }

    /// BD-168: `SeedRoot` derived bytes for `"GATE-GROW-RECOVER-01/v1"` equal BD-041's pinned
    /// golden, and stream `"covariates"` replicate 0 is the exact source of every covariate.
    #[test]
    fn seed_root_derived_bytes() {
        let (digest, key) = rand::seed_root(RECOVER_DOMAIN, RECOVER_KERNEL_WORD);
        assert_eq!(digest.to_hex(), RECOVER_SEED_ROOT_HEX);
        assert_eq!(
            key.seed,
            u64::from_le_bytes(digest.0[0..8].try_into().unwrap())
        );
        assert_eq!(
            key.tile,
            u32::from_le_bytes(digest.0[8..12].try_into().unwrap())
        );
        assert_eq!(key.kernel, RECOVER_KERNEL_WORD);

        // Verify stream `covariates` at r = 0 generates every covariate bit-for-bit.
        let cov_id = DrawIdentity {
            space: RealizationSpaceId(digest),
            r: RealizationIdx(0),
            family: "dgp".to_owned(),
            member: "covariates".to_owned(),
            entity: String::new(),
            link: DrawLink::None,
        };
        let cov_key = PhiloxKey::derive(&cov_id, RECOVER_KERNEL_WORD).unwrap();
        let covs = RecoveryDgp::fixed_covariates(RECOVER_KERNEL_WORD);
        assert_eq!(covs.len(), RECOVER_TOTAL_STEMS);
        let ba0 = 40.0 + 100.0 * draw_unif(&cov_key, 0);
        let si0 = 55.0 + 30.0 * draw_unif(&cov_key, 1);
        let remper0 = ((4.0 + 2.0 * draw_unif(&cov_key, 2)) * 100.0).round() as i64;
        let d0_0 = 5.0 + 11.0 * draw_unif(&cov_key, 10_000);
        let cr0 = (30.0 + 40.0 * draw_unif(&cov_key, 10_001)).round() as u8;
        assert_eq!(covs[0].ba_ft2_ac.to_bits(), ba0.to_bits());
        assert_eq!(covs[0].si_ft.to_bits(), si0.to_bits());
        assert_eq!(covs[0].remper_centi, remper0);
        assert_eq!(covs[0].d0_true_in.to_bits(), d0_0.to_bits());
        assert_eq!(covs[0].cr_pct, cr0);
    }

    /// BD-168: a replicate whose fit returns `converged = false` counts as NOT recovered even when
    /// its partial `W` or predicted `ΔDBH` would otherwise pass, and yields no fitted card.
    #[test]
    fn nonconverged_not_recovered() {
        let dig = Digest32::derive(FIT_RECEIPT_DOMAIN, b"nonconv-test");
        let nonconv_main = ReplicateOutcome {
            replicate: 1,
            converged: false,
            w_g: 0.25,
            w_m: 0.25,
            w: 0.50, // well below CHI2_7_CRIT = 14.3371
            predicted_ref_ddbh_in: 1.02,
            per_coef_within_2se: [true; RECOVER_K],
            foil_mean_ddbh: None,
            growth_receipt_digest: dig,
            mortality_receipt_digest: Some(dig),
        };
        assert!(!nonconv_main.effective_recovered(Probe::Main));
        assert!(!nonconv_main.effective_recovered(Probe::Low));
        assert!(!nonconv_main.effective_recovered(Probe::Height));

        let nonconv_zero = ReplicateOutcome {
            replicate: 1,
            converged: false,
            w_g: 0.0,
            w_m: 0.0,
            w: 0.0,
            predicted_ref_ddbh_in: 0.0, // well below PROBE_ZERO_DDBH_MAX_IN = 0.05
            per_coef_within_2se: [false; RECOVER_K],
            foil_mean_ddbh: Some(0.2076),
            growth_receipt_digest: dig,
            mortality_receipt_digest: None,
        };
        assert!(!nonconv_zero.effective_recovered(Probe::Zero));

        let summary = ArmSummary::from_outcomes(Probe::Main, vec![nonconv_main]);
        assert_eq!(summary.converged_count, 0);
        assert_eq!(summary.recovered_count, 0);

        // A FitReceipt with converged = false must return card = None under bind_card.
        let receipt = test_helpers::sample_receipt(recovery_fit_contract(Probe::Main), false);
        let meta = CardBindingMeta {
            validity: test_helpers::sample_validity(),
            source: SourceRef(Digest32::derive("fit/test", b"nonconv-src")),
            evidence: EvidenceClass::ModelledCalibrated,
            volume_edition: RECOVER_VOLUME_EDITION.to_owned(),
        };
        let bound = bind_card(receipt, meta).unwrap();
        assert!(bound.card.is_none());
        assert!(!bound.receipt.converged);
    }

    fn synthetic_arm(probe: Probe, total: usize, pass_count: usize, foil: Option<f64>) -> ArmSummary {
        let dig = Digest32::derive(FIT_RECEIPT_DOMAIN, probe.as_str().as_bytes());
        let outcomes = (1..=total)
            .map(|i| {
                let pass = i <= pass_count;
                let (w_g, w_m, pred_ddbh) = match probe {
                    Probe::Main | Probe::Mortality => {
                        if pass {
                            (3.0, 2.0, 1.02)
                        } else {
                            (12.0, 5.0, 1.02)
                        }
                    }
                    Probe::Zero => (0.0, 0.0, if pass { 0.005 } else { 0.09 }),
                    Probe::Low | Probe::Height => {
                        if pass {
                            (3.0, 0.0, 0.05)
                        } else {
                            (12.0, 0.0, 0.05)
                        }
                    }
                };
                ReplicateOutcome {
                    replicate: i as u32,
                    converged: true,
                    w_g,
                    w_m,
                    w: w_g + w_m,
                    predicted_ref_ddbh_in: pred_ddbh,
                    per_coef_within_2se: [pass; RECOVER_K],
                    foil_mean_ddbh: foil,
                    growth_receipt_digest: dig,
                    mortality_receipt_digest: matches!(probe, Probe::Main | Probe::Mortality)
                        .then_some(dig),
                }
            })
            .collect();
        ArmSummary::from_outcomes(probe, outcomes)
    }

    /// BD-168: 89/100 in any counted arm gives Fail; 90/100 in all four counted arms (with foil
    /// control >= 0.15 in) gives Pass; Probe (4) mortality is ignored by the PASS rule.
    #[test]
    fn pass_rule_counts() {
        let make = |m: usize, z: usize, l: usize, h: usize, mort: usize, foil: Option<f64>| {
            Recover01Suite {
                main: synthetic_arm(Probe::Main, 100, m, None),
                zero: synthetic_arm(Probe::Zero, 100, z, foil),
                low: synthetic_arm(Probe::Low, 100, l, None),
                height: synthetic_arm(Probe::Height, 100, h, None),
                mortality: synthetic_arm(Probe::Mortality, 100, mort, None),
            }
        };

        // 89/100 in any one counted arm -> Fail.
        for (name, suite) in [
            ("main_89", make(89, 100, 100, 100, 100, Some(0.2076))),
            ("zero_89", make(100, 89, 100, 100, 100, Some(0.2076))),
            ("low_89", make(100, 100, 89, 100, 100, Some(0.2076))),
            ("height_89", make(100, 100, 100, 89, 100, Some(0.2076))),
            ("foil_too_low", make(90, 90, 90, 90, 100, Some(0.1499))),
            ("foil_missing", make(90, 90, 90, 90, 100, None)),
        ] {
            let eval = evaluate_recover01_pass_rule(&suite, RECOVER_MIN_PASSES);
            assert_eq!(eval.verdict, Recover01Verdict::Fail, "{name}: {eval:?}");
        }

        // 90/100 in all 4 counted arms with foil >= 0.15 -> Pass, regardless of Probe 4 mortality.
        for mort_hits in [0usize, 50, 100] {
            let suite = make(90, 90, 90, 90, mort_hits, Some(0.2076));
            let eval = evaluate_recover01_pass_rule(&suite, RECOVER_MIN_PASSES);
            assert_eq!(
                eval.verdict,
                Recover01Verdict::Pass,
                "mort_hits={mort_hits}: {eval:?}"
            );
            assert_eq!(eval.mortality_recovered_diagnostic, mort_hits);
        }
    }

    /// BD-168 smoke test (not ignored): runs 3 replicates (`1..=3`) of each arm and verifies report
    /// shape (`k = 7`, finite `W` values, one `FMT-FITREC-1` `FitReceipt` digest per fit), Probe (1)
    /// foil mean > `0.15` in, and Probe (4) logged but excluded from PASS.
    #[test]
    fn gate_recover_01_smoke() {
        let ctl = test_ctl();
        // Reuse cached Main replicates 1..=3 (exact `report(Probe::Main, r, &ctl)` outputs).
        let main_reps: Vec<ReplicateOutcome> = cached_main_reps_0_to_9()[1..=3]
            .iter()
            .map(|r| {
                assert_eq!(r.k, RECOVER_K);
                assert!(r.w_g.is_finite() && r.w_m.is_finite() && r.w.is_finite());
                assert_eq!(r.growth_receipt.digest().unwrap(), r.growth_receipt_digest);
                assert_eq!(
                    r.mortality_receipt.as_ref().unwrap().digest().unwrap(),
                    r.mortality_receipt_digest.unwrap()
                );
                ReplicateOutcome::from_report(r)
            })
            .collect();
        let main = ArmSummary::from_outcomes(Probe::Main, main_reps);

        let zero = run_arm(Probe::Zero, 3, &ctl).expect("zero smoke arm");
        let low = run_arm(Probe::Low, 3, &ctl).expect("low smoke arm");
        let height = run_arm(Probe::Height, 3, &ctl).expect("height smoke arm");
        let mortality = run_arm(Probe::Mortality, 3, &ctl).expect("mortality smoke arm");

        for arm in [&main, &zero, &low, &height, &mortality] {
            assert_eq!(arm.total, 3, "{:?}", arm.probe);
            assert_eq!(arm.converged_count, 3, "{:?} must converge", arm.probe);
            for r in &arm.replicates {
                assert!(r.w_g.is_finite() && r.w_m.is_finite() && r.w.is_finite());
                assert_ne!(r.growth_receipt_digest, Digest32([0u8; 32]));
                if matches!(arm.probe, Probe::Main | Probe::Mortality) {
                    assert!(r.mortality_receipt_digest.is_some());
                } else {
                    assert!(r.mortality_receipt_digest.is_none());
                }
            }
        }

        let foil_avg = zero.foil_mean_ddbh_avg.expect("cfg(test) foil present");
        assert!(
            foil_avg >= PROBE_ZERO_FOIL_MIN_IN,
            "Probe (1) PositiveOnlyFoil mean {foil_avg:.4} in must exceed {PROBE_ZERO_FOIL_MIN_IN} in"
        );

        let suite = Recover01Suite {
            main,
            zero,
            low,
            height,
            mortality,
        };
        let eval = evaluate_recover01_pass_rule(&suite, 2);
        let block = measurement_block_p8(&suite, &eval).unwrap();
        let parsed = canonical::decode(block.as_bytes()).expect("canonical P-8 block");
        assert!(parsed.get("thresholds").is_some());
        assert!(parsed.get("results").is_some());
        assert!(parsed.get("controls").is_some());
        assert!(
            parsed
                .get("controls")
                .and_then(|c| c.get("probe_4_mortality_diagnostic"))
                .is_some()
        );
        let xtask_doc = build_xtask_measure_doc_json(&suite, &eval);
        let parsed_doc = canonical::decode(xtask_doc.as_bytes()).expect("canonical MeasureDoc");
        assert_eq!(parsed_doc.get("synthetic"), Some(&Value::Bool(true)));
        assert_eq!(parsed_doc.get("n"), Some(&Value::Int(3)));

        // Verify Probe (4) is never counted toward PASS by zeroing its outcomes.
        let mut zeroed_mort = suite.clone();
        zeroed_mort.mortality = synthetic_arm(Probe::Mortality, 3, 0, None);
        assert_eq!(
            evaluate_recover01_pass_rule(&zeroed_mort, 2).verdict,
            eval.verdict
        );
    }

    /// §14.8 `GATE-GROW-RECOVER-01` M0 gate test (`BD-168`, `#[ignore]`, release): runs 100
    /// replicates (`1..=100`) of Main and FS-04 Probes (1)–(4) (500 fits total), prints the
    /// `GATE_MEASURE_JSON` line for `e2e/gate_harness_exec.sh` and the canonical P-8 measurement
    /// block as the final stdout line, and asserts PASS (`>= 90/100` on Main & Probes 1–3, plus
    /// Probe 1 foil mean `>= 0.15 in`).
    #[test]
    #[ignore]
    fn gate_grow_recover_01() {
        let ctl = test_ctl();
        let suite = run_suite(RECOVER_REPS_PER_ARM as u32, &ctl).expect("RECOVER-01 5x100 suite");
        let eval = evaluate_recover01_pass_rule(&suite, RECOVER_MIN_PASSES);

        let measure_doc = build_xtask_measure_doc_json(&suite, &eval);
        let block = measurement_block_p8(&suite, &eval).expect("canonical measurement block");
        println!("GATE_MEASURE_JSON:{measure_doc}");
        println!("{block}");

        assert_eq!(
            eval.verdict,
            Recover01Verdict::Pass,
            "GATE-GROW-RECOVER-01 FAILED: main={}/100 (pass={}), zero={}/100 (pass={}), \
             foil_mean={:?} (pass={}), low={}/100 (pass={}), height={}/100 (pass={}), \
             mortality_diag={}/100",
            eval.main_recovered,
            eval.main_passed,
            eval.zero_recovered,
            eval.zero_passed,
            eval.zero_foil_mean_ddbh,
            eval.zero_foil_control_passed,
            eval.low_recovered,
            eval.low_passed,
            eval.height_recovered,
            eval.height_passed,
            eval.mortality_recovered_diagnostic,
        );
    }
}
