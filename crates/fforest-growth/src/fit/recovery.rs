//! §14.8 `GATE-GROW-RECOVER-01` pinned 4+3 recovery DGP generator and recovery report (`BD-167`,
//! `B3D-WP-05a-46`, `-47`, `-49`, `-58`).
//!
//! Strictly I/O-free (`fit_no_io`). Simulates genuine S0 [`FiaPairCorpus`] panels (`C = 60`
//! counties × `10` plots × `10` live planted-loblolly trees = `6,000` stems/replicate) from
//! `SeedRoot` domain `"GATE-GROW-RECOVER-01/v1"` (`derive_key("FFOREST-SEEDROOT-1")`), and runs
//! the production `build_growth_design` / `build_mortality_design` / `fit_latent_endpoint` /
//! `fit_hurdle` / `fit_cloglog` pipeline to produce [`RecoveryReport`].

use super::HeightChangeRule;
use super::MortalityEstimand;
use super::cluster::ParamVector;
use super::contract::ProductionEstimator;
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
use fforest_core::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields};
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

impl RecoveryDgp {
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

    /// Simulate replicate `rep` as a complete S0 [`FiaPairCorpus`] (`60` counties × `10` plots ×
    /// `10` stems = `6,000` stems).
    #[allow(clippy::result_large_err)]
    pub fn simulate(&self, rep: u32) -> Result<FiaPairCorpus, Refusal> {
        // §14.8: covariates are fixed once from `"GATE-GROW-RECOVER-01/v1"` (rep 0), while each
        // probe's realization noise streams draw from `self.probe.seed_domain()` at `rep`.
        let (cov_root, _) = rand::seed_root(RECOVER_DOMAIN, self.kernel_word);
        let cov_space = RealizationSpaceId(cov_root);
        let (root_digest, _) = rand::seed_root(self.probe.seed_domain(), self.kernel_word);
        let space = RealizationSpaceId(root_digest);

        let stream_key = |sp: RealizationSpaceId, r: u32, member: &str| -> PhiloxKey {
            let id = DrawIdentity {
                space: sp,
                r: RealizationIdx(r),
                family: "dgp".to_owned(),
                member: member.to_owned(),
                entity: String::new(),
                link: DrawLink::None,
            };
            PhiloxKey::derive(&id, self.kernel_word).expect("short recovery stream name")
        };

        let cov_key = stream_key(cov_space, 0, "covariates");
        let uc_key = stream_key(space, rep, "u_c");
        let eta_key = stream_key(space, rep, "eta");
        let e0_key = stream_key(space, rep, "e0");
        let e1_key = stream_key(space, rep, "e1");
        let mort_c_key = stream_key(space, rep, "mort_c");
        let mort_key = stream_key(space, rep, "mort");

        let unif = |key: &PhiloxKey, idx: u64| -> f64 {
            let bits = draw_u64(key, idx) >> 11;
            ((bits as f64) + 0.5) / TWO_POW_53_F64
        };
        let std_norm = |key: &PhiloxKey, idx: u64| -> f64 { normal_inv(unif(key, idx)) };

        let sqrt_rho = det::sqrt(COPULA_RHO);
        let sqrt_one_minus_rho = det::sqrt(1.0 - COPULA_RHO);
        let beta_g = self.probe.true_beta_g();
        let beta_m = BETA_M_TRUE;
        let law = EndpointLaw::RecoverDgp;
        let taper_5_5 = 1.0 + PROBE_TAPER_SLOPE_PER_FT * (PROBE_HEIGHT_FT - 4.5);

        let mut pairs = Vec::with_capacity(RECOVER_COUNTIES * RECOVER_PLOTS_PER_COUNTY);
        let mut stem_global_idx = 0u64;

        for c in 0..RECOVER_COUNTIES {
            let fips_str = format!("48{:03}", 1 + c * 2);
            let county = Fips::new(&fips_str).expect("valid TX county FIPS");
            let u_c = SIGMA_U_C * std_norm(&uc_key, c as u64);
            let w_c = std_norm(&mort_c_key, c as u64);

            for p in 0..RECOVER_PLOTS_PER_COUNTY {
                let plot_idx = (c * RECOVER_PLOTS_PER_COUNTY + p) as u64;
                // Plot-level covariates from stream `covariates` at replicate 0.
                let cov_plot_base = plot_idx * 3;
                let ba = 40.0 + 100.0 * unif(&cov_key, cov_plot_base);
                let si = 55.0 + 30.0 * unif(&cov_key, cov_plot_base + 1);
                let remper_raw = 4.0 + 2.0 * unif(&cov_key, cov_plot_base + 2);
                // Exact 0.01-year rational representation matching FIA REMPER precision.
                let remper_centi = (remper_raw * 100.0).round() as i64;
                let remper_ratio = Ratio::new(remper_centi, 100).expect("valid positive REMPER");
                let remper_y = remper_ratio.as_f64();

                let mut stems = Vec::with_capacity(RECOVER_TREES_PER_PLOT);
                for t in 0..RECOVER_TREES_PER_PLOT {
                    let s_idx = stem_global_idx;
                    stem_global_idx += 1;
                    // Tree-level covariates from stream `covariates` at replicate 0 (disjoint slots).
                    let cov_tree_base = 10_000 + s_idx * 2;
                    let d0_true = 5.0 + 11.0 * unif(&cov_key, cov_tree_base);
                    let cr_pct = (30.0 + 40.0 * unif(&cov_key, cov_tree_base + 1)).round() as u8;

                    let eta = SIGMA_ETA * std_norm(&eta_key, s_idx);
                    let e0 = SIGMA_MEAS_IN * std_norm(&e0_key, s_idx);
                    let e1 = SIGMA_MEAS_IN * std_norm(&e1_key, s_idx);

                    let d1_true = match self.probe {
                        Probe::Zero => d0_true,
                        Probe::Main | Probe::Low | Probe::Height | Probe::Mortality => {
                            let mu = beta_g[0]
                                + beta_g[1] * det::ln(d0_true)
                                + beta_g[2] * ba
                                + beta_g[3] * si
                                + u_c
                                + eta;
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

                    let d0_obs = ((d0_true + e0) * 10.0).round().max(1.0) / 10.0;
                    let d1_obs = ((d1_at_meas_ht + e1) * 10.0).round().max(1.0) / 10.0;

                    // Exact-marginal Gaussian copula mortality (`ρ = 0.10`, zero attenuation).
                    let is_dead = match self.probe {
                        Probe::Zero => false,
                        Probe::Main | Probe::Low | Probe::Height | Probe::Mortality => {
                            let eps = std_norm(&mort_key, s_idx);
                            let z = sqrt_rho * w_c + sqrt_one_minus_rho * eps;
                            let mut eta_m = beta_m[0] + beta_m[1] * d0_true + beta_m[2] * ba;
                            if self.probe == Probe::Mortality {
                                eta_m += PROBE_MORT_ETA_SLOPE * eta;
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
            ("foil_mean_ddbh", self.foil_mean_ddbh.to_value()),
            ("k", (self.k as u64).to_value()),
            ("per_coef_within_2se", within_arr),
            ("pi_hat", self.pi_hat.to_value()),
            ("predicted_ref_ddbh_in", self.predicted_ref_ddbh_in.to_value()),
            ("probe", self.probe.to_value()),
            ("recovered", self.recovered.to_value()),
            ("replicate", self.replicate.to_value()),
            ("w", self.w.to_value()),
            ("w_g", self.w_g.to_value()),
            ("w_m", self.w_m.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let _ = require_fields(
            value,
            &[
                "foil_mean_ddbh",
                "k",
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

    let recovered = match probe {
        Probe::Main => {
            growth_fit.converged
                && mortality_fit.as_ref().is_some_and(|m| m.converged)
                && w <= CHI2_7_CRIT
        }
        Probe::Zero => growth_fit.converged && predicted_ref_ddbh_in <= PROBE_ZERO_DDBH_MAX_IN,
        Probe::Low | Probe::Height => growth_fit.converged && w_g <= CHI2_4_CRIT,
        Probe::Mortality => {
            // Diagnostic only: logs both growth and mortality fits.
            growth_fit.converged && mortality_fit.as_ref().is_some_and(|m| m.converged)
        }
    };

    if !w.is_finite() && recovered {
        return Err(KernelStop::Refused(ref_218(
            "growth.fit.recovery.nonfinite_wald",
        )));
    }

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
    })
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
    use super::*;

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
}
