//! Observation operators (`INV-GROW-7`, `ADR-GROW-05`, `BD-161`, §14.4, `B3D-WP-05a-62`, `-63`,
//! `-65`, `-67`, `-68`, `-69`, `-102`, `B3D-LEAD-21e`).
//!
//! Exactly **five** `impl ObservationOperator for ...` blocks exist in the entire `fforest-growth`
//! crate — one per M0 evidence family ([`CruiseOperator`], [`ScaleTicketOperator`],
//! [`HarvesterStemsOperator`], [`TreeMapOperator`], [`TreatmentOperator`]). Each resolves a
//! digest-pinned [`ObsLawSpec`] through [`Measurements::resolve_complete`] into one internal law
//! struct carrying optional §27.4 `ObservationStress` fields; there are no shadow samplers or
//! separate stress-mode operator paths.
//!
//! All transcendentals call `fforest_core::lift::det` (`BitwisePortable`). All `pub fn` numeric
//! inputs are wrapped in typed newtypes (`INV-UNIT-1`).

use super::belief::{Evidence, UNIT_SHORT_TON};
use super::draws::{identity_key, sample_dist, standard_normal};
use super::measurements::{
    CruiseTally, HarvesterStem, MeasurementRow, Measurements, ObsLawSpec, ObservationStressKind,
    StemFile, StemLog, TallyTree, UNIT_FOOT, UNIT_INCH, clean_segment, exact_qty_to_f64,
    validate_design,
};
use super::site::admit_treemap_claim;
use crate::cards::{ResponseCard, TreatmentKind};
use crate::families::WorldDraw;
pub use crate::state::DbhIn;
use crate::state::{Design, StandView, StockClass, TreatmentHistory};
use fforest_core::data_contract::{ProductRecord, SpeciesCode, TreeMapStandPrior};
use fforest_core::ids::{AoaId, Digest32, ScaleTicketRef, SpecHash, StandId};
use fforest_core::lift::det;
use fforest_core::money::wide::{WideError, WideFrac, WorkBudget};
use fforest_core::rand::{self, PhiloxKey};
use fforest_core::refusal::{REF_143, REF_218, REF_704, REF_710, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{
    BasisSet, BasisTag, DistSpec, EvidenceClass, ExactQty, MeasUnit, MeasurandId, MoistureBasis,
    ProductClass, QtyValue,
};
use fforest_landbase::Vintage;

/// Basal-area conversion constant `pi / (4 * 144)` in `ft^2 / in^2`.
pub const K_BA_FT2_PER_IN2: f64 = std::f64::consts::PI / 576.0;

const TWO_POW_32_F64: f64 = 4_294_967_296.0;
const TAU: f64 = std::f64::consts::TAU;
const PI: f64 = std::f64::consts::PI;
const SQRT_2: f64 = std::f64::consts::SQRT_2;
const LN_SQRT_TAU: f64 = 0.918_938_533_204_672_8;
const MAX_NEGBIN_COUNT: u32 = 100_000;
const POISSON_STEP: f64 = 250.0;
const DEFAULT_QTY_SCALE: u8 = 4;

/// Required sample size of treated-over-untreated stand-list ratios for `stand_level = Some`
/// response-card admission (`B3D-WP-05a-13`, `B3D-WP-05a-102`).
pub const STAND_LEVEL_ADMISSION_LISTS: usize = 64;

/// Expected event count per point (`mu >= 0`, dimensionless; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanRate(pub f64);

/// Negative-binomial dispersion shape `k > 0` (`Var = mu + mu^2 / k`, dimensionless; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DispersionShape(pub f64);

/// Expansion factor in trees per acre (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TpaAc(pub f64);

/// Multiplicative spatial-support factor (`> 0`, dimensionless; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SupportFactor(pub f64);

/// Dimensionless moisture fraction in `[0, 1)` on wet basis (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoistureFraction(pub f64);

/// Additive diameter measurement standard deviation in inches (`>= 0`; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DbhSdIn(pub f64);

/// Lognormal scale parameter (`>= 0`, dimensionless; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogSd(pub f64);

/// Relative cruiser DBH/volume bias `beta_d(r)` (`ObsBiasDraw.cruiser`, dimensionless; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CruiserBias(pub f32);

/// Relative scale moisture bias `beta_mc(r)` (`ObsBiasDraw.scale_mc`, dimensionless; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaleMcBias(pub f32);

/// Total tree height in feet (`> 0`; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeightFt(pub f32);

/// Per-acre harvested volume removal in `ft^3 / ac` (`>= 0`; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemovalsFt3Ac(pub f64);

impl RemovalsFt3Ac {
    /// Exact cubic feet per acre, preserving the observed binary64 value.
    pub fn exact(self, work: &mut WorkBudget) -> Result<WideFrac, WideError> {
        VolumeFt3Ac(self.0).exact(work)
    }
}

/// Standing or removed volume in cubic feet per acre (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeFt3Ac(pub f64);

impl VolumeFt3Ac {
    /// Check the domain before decomposing the observed binary64 quantity.
    pub fn exact(self, work: &mut WorkBudget) -> Result<WideFrac, WideError> {
        if !self.0.is_finite() || self.0 < 0.0 {
            return Err(WideError::InvalidEncoding);
        }
        crate::state::binary64(self.0, work)
    }
}

/// Stand green wood density in `short_ton / ft^3` (`> 0`; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GreenDensityTonsPerFt3(pub f64);

/// Stand area in acres (`>= 0`; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandAreaAc(pub f64);

/// Relative admission tolerance (`>= 0`, dimensionless; `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelativeTolerance(pub f64);

/// Exact 64-list treated-over-untreated ratio sample for [`admit_stand_level_card`] (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandLevelRatios(pub [f64; STAND_LEVEL_ADMISSION_LISTS]);

/// Paired per-lot cruise and harvester stem volumes (`ft^3`) separating cruiser bias (`beta_d`)
/// from moisture bias (`beta_mc`) (`B3D-WP-05a-68`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LotVolumes {
    pub cruise_vol_ft3: f64,
    pub stem_vol_ft3: f64,
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_143(locator: &str) -> Refusal {
    Refusal::at(REF_143, locator).expect("registered REF_143")
}

fn ref_704(locator: &str) -> Refusal {
    Refusal::at(REF_704, locator).expect("registered REF_704")
}

fn ref_710(locator: &str) -> Refusal {
    Refusal::at(REF_710, locator).expect("registered REF_710")
}

/// Exact mean and variance `(mu, mu + mu^2 / k)` of the Gamma–Poisson negative-binomial count law
/// (`BD-161` KAT: `mu = 2, k = 4 -> (2, 3)`).
#[allow(clippy::result_large_err)]
pub fn negbin_mean_var(mu: MeanRate, k: DispersionShape) -> Result<(f64, f64), Refusal> {
    if !mu.0.is_finite() || mu.0 < 0.0 || !k.0.is_finite() || k.0 <= 0.0 {
        return Err(ref_218("growth.obs.negbin.invalid_params"));
    }
    let mean = if mu.0 == 0.0 { 0.0 } else { mu.0 };
    let var = mean + (mean * mean) / k.0;
    if !var.is_finite() {
        return Err(ref_218("growth.obs.negbin.var_overflow"));
    }
    Ok((mean, var))
}

/// Bitwise-portable negative-binomial log-PMF evaluated via `fforest_core::lift::det::ln`.
#[allow(clippy::result_large_err)]
pub fn negbin_log_pmf(n: u32, mu: MeanRate, k: DispersionShape) -> Result<f64, Refusal> {
    let (mean, _) = negbin_mean_var(mu, k)?;
    let shape = k.0;
    if mean == 0.0 {
        return Ok(if n == 0 { 0.0 } else { f64::NEG_INFINITY });
    }
    if n > MAX_NEGBIN_COUNT {
        return Err(ref_218("growth.obs.negbin.count_exceeds_limit"));
    }
    let mut log_binom = 0.0;
    for i in 0..u64::from(n) {
        log_binom += det::ln(shape + (i as f64)) - det::ln((i + 1) as f64);
    }
    let denom = shape + mean;
    let lp = det::ln(shape / denom);
    let lq = det::ln(mean / denom);
    let out = log_binom + shape * lp + f64::from(n) * lq;
    if out.is_finite() {
        Ok(out)
    } else {
        Err(ref_218("growth.obs.negbin.nonfinite_log_pmf"))
    }
}

fn derive_subkey(key: &PhiloxKey, tag_block: u64, salt: u32) -> PhiloxKey {
    let w = rand::draw(key, tag_block);
    let seed = u64::from(w[0]) | (u64::from(w[1]) << 32);
    let tile = w[2] ^ salt;
    PhiloxKey {
        seed,
        kernel: key.kernel,
        tile,
    }
}

/// Sample one Poisson count deterministically (`BitwisePortable`) via chunked Knuth steps
/// backed strictly by `rand::draw` and `lift::det::exp`.
#[allow(clippy::result_large_err)]
fn sample_poisson(key: &PhiloxKey, pois_tag: u64, lambda: f64) -> Result<u32, Refusal> {
    if !lambda.is_finite() || lambda < 0.0 {
        return Err(ref_218("growth.obs.poisson.invalid_rate"));
    }
    if lambda == 0.0 {
        return Ok(0);
    }
    let pois_key = derive_subkey(key, pois_tag, 0x504F_4953);
    let mut left = lambda;
    let mut count: u32 = 0;
    let mut p = 1.0_f64;
    let exp_pos_step = det::exp(POISSON_STEP);
    for step in 0..1_000_000u64 {
        let w = rand::draw(&pois_key, step)[0];
        let u = (f64::from(w) + 0.5) / TWO_POW_32_F64;
        p *= u;
        while p < 1.0 && left > 0.0 {
            if left > POISSON_STEP {
                p *= exp_pos_step;
                left -= POISSON_STEP;
            } else {
                p *= det::exp(left);
                left = 0.0;
            }
        }
        if p <= 1.0 {
            return Ok(count);
        }
        count = count
            .checked_add(1)
            .ok_or_else(|| ref_218("growth.obs.poisson.count_overflow"))?;
    }
    Err(ref_218("growth.obs.poisson.max_steps"))
}

/// Sample one Gamma–Poisson negative-binomial count deterministically (`BitwisePortable`),
/// delegating the Gamma rate draw to `draws::sample_dist` and sampling Poisson via chunked Knuth
/// steps backed strictly by `rand::draw` and `lift::det::exp`.
#[allow(clippy::result_large_err)]
pub fn sample_negbin(
    key: &PhiloxKey,
    slot: u64,
    mu: MeanRate,
    k: DispersionShape,
) -> Result<u32, Refusal> {
    let (mean, _) = negbin_mean_var(mu, k)?;
    if mean == 0.0 {
        return Ok(0);
    }
    let gamma_slot = slot
        .checked_mul(2)
        .ok_or_else(|| ref_218("growth.obs.negbin.slot_overflow"))?;
    let dist = DistSpec::Gamma {
        k: k.0,
        theta: mean / k.0,
    };
    let lambda = sample_dist(key, &dist, gamma_slot)?;
    if !lambda.is_finite() || lambda < 0.0 {
        return Err(ref_218("growth.obs.negbin.invalid_gamma_rate"));
    }
    if lambda == 0.0 {
        return Ok(0);
    }
    let pois_tag = gamma_slot.saturating_add(1).saturating_mul(4096);
    sample_poisson(key, pois_tag, lambda)
}

/// Expected per-point tally count for one tree record under a prism (`K_BA * d^2 * tpa / baf * s`)
/// or fixed-area (`tpa * plot_ac * s`) cruise design.
#[allow(clippy::result_large_err)]
pub fn cruise_expected_count(
    design: &Design,
    tpa: TpaAc,
    dbh_in: DbhIn,
    support: SupportFactor,
) -> Result<f64, Refusal> {
    validate_design(design)?;
    if !tpa.0.is_finite()
        || tpa.0 < 0.0
        || !dbh_in.0.is_finite()
        || dbh_in.0 < 0.0
        || !support.0.is_finite()
        || support.0 <= 0.0
    {
        return Err(ref_218("growth.obs.cruise.invalid_record_dims"));
    }
    let Design::Cruise {
        prism_baf, plot_ac, ..
    } = *design
    else {
        return Err(ref_218("growth.obs.cruise.expected_cruise_design"));
    };
    let mu = match (prism_baf, plot_ac) {
        (Some(baf), None) => K_BA_FT2_PER_IN2 * dbh_in.0 * dbh_in.0 * tpa.0 / f64::from(baf),
        (None, Some(area)) => tpa.0 * f64::from(area),
        _ => return Err(ref_218("growth.obs.cruise.invalid_design")),
    } * support.0;
    if mu.is_finite() && mu >= 0.0 {
        Ok(if mu == 0.0 { 0.0 } else { mu })
    } else {
        Err(ref_218("growth.obs.cruise.expected_count_overflow"))
    }
}

/// Convert wet-basis moisture content `mc_wb in [0, 1)` to dry-basis `mc_db = mc_wb / (1 - mc_wb)`,
/// refusing values outside `[0, 1)` with `FFOREST-REF-218`.
#[allow(clippy::result_large_err)]
pub fn mc_wet_to_dry(mc_wb: MoistureFraction) -> Result<f64, Refusal> {
    if !mc_wb.0.is_finite() || mc_wb.0 < 0.0 || mc_wb.0 >= 1.0 {
        return Err(ref_218("growth.obs.mc_wet_basis_out_of_range"));
    }
    let out = mc_wb.0 / (1.0 - mc_wb.0);
    if out.is_finite() {
        Ok(if out == 0.0 { 0.0 } else { out })
    } else {
        Err(ref_218("growth.obs.mc_dry_basis_overflow"))
    }
}

/// Admit a [`ResponseCard`] carrying `stand_level = Some(..)` against its 64 paired
/// treated-over-untreated stand-list ratios (`B3D-WP-05a-13`, `B3D-WP-05a-102`).
///
/// Cards with `stand_level = None` pass immediately. Otherwise every ratio must be finite and
/// strictly positive, and the arithmetic mean ratio across all 64 lists must fall inside
/// `[band.lo() * (1 - max_rel_err), band.hi() * (1 + max_rel_err)]`; mismatch refuses
/// `FFOREST-REF-710` (`DisaggregationMismatch`, exit 8).
#[allow(clippy::result_large_err)]
pub fn admit_stand_level_card(
    card: &ResponseCard,
    ratios: &StandLevelRatios,
    max_rel_err: RelativeTolerance,
) -> Result<(), Refusal> {
    if !max_rel_err.0.is_finite() || max_rel_err.0 < 0.0 {
        return Err(ref_218("growth.obs.stand_level.invalid_tolerance"));
    }
    let Some(ref sl) = card.stand_level else {
        return Ok(());
    };
    let mut sum = 0.0_f64;
    for r in ratios.0 {
        if !r.is_finite() || r <= 0.0 {
            return Err(ref_710("growth.obs.stand_level.invalid_ratio"));
        }
        sum += r;
    }
    let mean_ratio = sum / (STAND_LEVEL_ADMISSION_LISTS as f64);
    let lo = sl.band.lo() * (1.0 - max_rel_err.0);
    let hi = sl.band.hi() * (1.0 + max_rel_err.0);
    if !mean_ratio.is_finite() || mean_ratio < lo || mean_ratio > hi {
        return Err(ref_710("growth.obs.stand_level.disaggregation_mismatch"));
    }
    Ok(())
}

/// Validate an observed treatment record against its [`ResponseCard`] and append
/// `(at, kind, dose, None)` atomically (`B3D-WP-05a-102`, `B3D-LEAD-21e`).
///
/// Refuses:
/// - `FFOREST-REF-143` (exit 3) when `card` is `None` or its `treatment` kind disagrees.
/// - `FFOREST-REF-109` / `105` / `218` from [`ResponseCard::check_dose`] when `dose` is `Some`.
/// - `FFOREST-REF-710` (exit 8) when `card.stand_level` is `Some` and either `ratios` is absent
///   or [`admit_stand_level_card`] rejects them.
///
/// On any refusal, `history` is left completely unmodified.
#[allow(clippy::result_large_err)]
pub fn apply_observed_treatment(
    history: &mut TreatmentHistory,
    at: ForestTime,
    kind: TreatmentKind,
    dose: Option<QtyValue>,
    card: Option<&ResponseCard>,
    ratios: Option<&StandLevelRatios>,
    max_rel_err: RelativeTolerance,
) -> Result<EvidenceClass, Refusal> {
    let card = card.ok_or_else(|| ref_143("growth.obs.treatment.no_response_card"))?;
    if card.treatment != kind {
        return Err(ref_143("growth.obs.treatment.card_kind_mismatch"));
    }
    if let Some(ref d) = dose {
        card.check_dose(d)?;
    }
    if card.stand_level.is_some() {
        let sample =
            ratios.ok_or_else(|| ref_710("growth.obs.treatment.stand_level_unadmitted"))?;
        admit_stand_level_card(card, sample, max_rel_err)?;
    }
    history.push((at, kind, dose, None))?;
    Ok(card.evidence.clone())
}

/// Sum effective `TreatmentKind::PlantingDensity` dose recorded on or before `at` (`B3D-LEAD-21e`).
///
/// Observed treatment records always store `None` as their fourth tuple element: they are counted
/// when `group_filter` is `None` (ungrouped total density) and excluded (`0.0` contribution) when
/// a caller queries a specific `(SpeciesCode, StockClass)` group.
#[must_use]
pub fn effective_planting_density_tpa(
    history: &TreatmentHistory,
    at: ForestTime,
    group_filter: Option<(SpeciesCode, StockClass)>,
) -> f64 {
    let mut total = 0.0_f64;
    for (entry_at, kind, dose, stock) in &history.0 {
        if *kind != TreatmentKind::PlantingDensity || *entry_at > at {
            continue;
        }
        let matches = match group_filter {
            None => true,
            Some(target) => *stock == Some(target),
        };
        if matches && let Some(q) = dose {
            total += q.v;
        }
    }
    total
}

fn log_gamma(z: f64) -> f64 {
    // Lanczos approximation (g = 7, n = 9) evaluated strictly through lifted `det`.
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if z < 0.5 {
        det::ln(PI) - det::ln(det::sin(PI * z).abs()) - log_gamma(1.0 - z)
    } else {
        let zm1 = z - 1.0;
        let mut x = COEFFS[0];
        for (i, &c) in COEFFS.iter().enumerate().skip(1) {
            x += c / (zm1 + (i as f64));
        }
        let t = zm1 + 7.5;
        LN_SQRT_TAU + (zm1 + 0.5) * det::ln(t) - t + det::ln(x)
    }
}

fn normal_log_pdf(x: f64, mu: f64, sd: f64) -> f64 {
    if sd == 0.0 {
        if x == mu { 0.0 } else { f64::NEG_INFINITY }
    } else {
        let z = (x - mu) / sd;
        -0.5 * (det::ln(TAU) + 2.0 * det::ln(sd) + z * z)
    }
}

fn normal_log_sf(x: f64, mu: f64, sd: f64) -> f64 {
    if sd == 0.0 {
        return if mu >= x { 0.0 } else { f64::NEG_INFINITY };
    }
    let z = (x - mu) / sd;
    let sf = 0.5 * det::erfc(z / SQRT_2);
    if sf > 0.0 {
        det::ln(sf)
    } else {
        -0.5 * z * z - det::ln(z) - LN_SQRT_TAU
    }
}

fn student_t_log_pdf(x: f64, mu: f64, s: f64, nu: f64) -> f64 {
    if s == 0.0 {
        return if x == mu { 0.0 } else { f64::NEG_INFINITY };
    }
    let z = (x - mu) / s;
    log_gamma(0.5 * (nu + 1.0))
        - log_gamma(0.5 * nu)
        - 0.5 * det::ln(nu * PI)
        - det::ln(s)
        - 0.5 * (nu + 1.0) * det::ln(1.0 + (z * z) / nu)
}

fn logistic(x: f64) -> f64 {
    if x >= 0.0 {
        1.0 / (1.0 + det::exp(-x))
    } else {
        let e = det::exp(x);
        e / (1.0 + e)
    }
}

fn log_logistic(x: f64) -> f64 {
    if x >= 0.0 {
        -det::ln(1.0 + det::exp(-x))
    } else {
        x - det::ln(1.0 + det::exp(x))
    }
}

/// Evaluate `ln E_{gamma ~ Gamma(alpha, rate = beta)}[P(visited | true_point_ba = ba * gamma)]`
/// via 64-node double-exponential quadrature in log-gamma space (`BitwisePortable`, strictly
/// `lift::det`). Exact to `< 1e-11` across `alpha > 0` and exact at `slope == 0.0`.
#[allow(clippy::result_large_err)]
fn mnar_expect_log_visit(
    alpha: f64,
    beta: f64,
    intercept: f64,
    slope: f64,
    ba_ft2_ac: f64,
    visited: bool,
) -> Result<f64, Refusal> {
    if !alpha.is_finite()
        || alpha <= 0.0
        || !beta.is_finite()
        || beta <= 0.0
        || !intercept.is_finite()
        || !slope.is_finite()
        || !ba_ft2_ac.is_finite()
        || ba_ft2_ac < 0.0
    {
        return Err(ref_218("growth.obs.mnar.invalid_quadrature_params"));
    }
    if slope == 0.0 || ba_ft2_ac == 0.0 {
        let ll = if visited {
            log_logistic(intercept)
        } else {
            log_logistic(-intercept)
        };
        return Ok(ll);
    }
    const N_NODES: usize = 64;
    let u0 = det::ln(alpha / beta);
    let s = 1.0 / det::sqrt(alpha);
    let t_lo = -4.5_f64;
    let u_hi_target = det::ln(1.0 + 40.0 / alpha + 12.0 * s);
    let t_hi = (u_hi_target / s).max(4.5);
    let dt = (t_hi - t_lo) / (N_NODES as f64);
    let base = alpha * det::ln(beta) - log_gamma(alpha) + det::ln(s * dt);

    let mut terms = [f64::NEG_INFINITY; N_NODES];
    let mut max_term = f64::NEG_INFINITY;
    for (i, slot) in terms.iter_mut().enumerate() {
        let t = t_lo + ((i as f64) + 0.5) * dt;
        let em = det::exp(-t);
        let u = u0 + s * (t - em);
        if u > 500.0 {
            continue;
        }
        let gamma = if u < -700.0 { 0.0 } else { det::exp(u) };
        let log_jac = det::ln(1.0 + em);
        let lp = base + log_jac + alpha * u - beta * gamma;
        let arg = intercept + slope * ba_ft2_ac * gamma;
        let ll_v = if visited {
            log_logistic(arg)
        } else {
            log_logistic(-arg)
        };
        let term = lp + ll_v;
        if term.is_finite() {
            *slot = term;
            if term > max_term {
                max_term = term;
            }
        }
    }
    if !max_term.is_finite() {
        return Ok(f64::NEG_INFINITY);
    }
    let mut sum = 0.0_f64;
    for &term in &terms {
        if term.is_finite() {
            sum += det::exp(term - max_term);
        }
    }
    Ok(max_term + det::ln(sum))
}

/// Exact marginal log-likelihood of `(visited, counts)` at one cruise point under point-level
/// `MissingNotAtRandom` (`gamma_pt ~ Gamma(k, 1/k)`, `true_point_ba = ba_ft2_ac * gamma_pt`,
/// `counts[i] | gamma_pt ~ Poisson(rec_mu[i] * gamma_pt)`, `B3D-WP-05a-63`).
#[allow(clippy::result_large_err)]
fn mnar_point_count_log_lik(
    counts: &[u32],
    rec_mu: &[f64],
    nb_shape: f64,
    intercept: f64,
    slope: f64,
    ba_ft2_ac: f64,
) -> Result<f64, Refusal> {
    if counts.len() != rec_mu.len() || !nb_shape.is_finite() || nb_shape <= 0.0 {
        return Err(ref_218("growth.obs.mnar.invalid_point_counts"));
    }
    let mut sum_c = 0u64;
    let mut sum_mu = 0.0_f64;
    let mut log_pois_terms = 0.0_f64;
    for (&c, &mu) in counts.iter().zip(rec_mu.iter()) {
        if !mu.is_finite() || mu < 0.0 {
            return Err(ref_218("growth.obs.mnar.invalid_record_rate"));
        }
        if c > 0 {
            if mu == 0.0 {
                return Ok(f64::NEG_INFINITY);
            }
            sum_c = sum_c
                .checked_add(u64::from(c))
                .ok_or_else(|| ref_218("growth.obs.cruise.point_count_overflow"))?;
            log_pois_terms += f64::from(c) * det::ln(mu) - log_gamma(f64::from(c) + 1.0);
        }
        sum_mu += mu;
    }
    if sum_c > u64::from(MAX_NEGBIN_COUNT) {
        return Err(ref_218("growth.obs.negbin.count_exceeds_limit"));
    }
    let alpha = nb_shape + (sum_c as f64);
    let beta = nb_shape + sum_mu;
    let log_prefactor = nb_shape * det::ln(nb_shape) - log_gamma(nb_shape) + log_gamma(alpha)
        - alpha * det::ln(beta)
        + log_pois_terms;
    let log_visit = mnar_expect_log_visit(alpha, beta, intercept, slope, ba_ft2_ac, true)?;
    let out = log_prefactor + log_visit;
    if out.is_finite() {
        Ok(out)
    } else {
        Ok(f64::NEG_INFINITY)
    }
}

fn round_exact_qty(
    val: f64,
    scale: u8,
    unit: MeasUnit,
    locator: &str,
) -> Result<ExactQty, Refusal> {
    if !val.is_finite() {
        return Err(ref_218(locator));
    }
    let mult = det::powi(10.0, i32::from(scale));
    let scaled = val * mult;
    if !scaled.is_finite() || scaled.abs() > 1.0e30 {
        return Err(ref_218(locator));
    }
    let mantissa = scaled.round_ties_even() as i128;
    Ok(ExactQty::new(mantissa, scale, unit))
}

fn req_row_f64(row: &MeasurementRow, key: &str) -> Result<f64, Refusal> {
    row.param_f64(key)?.ok_or_else(|| {
        ref_218(&format!(
            "growth.obs.missing_checked_param.{}.{key}",
            clean_segment(&row.id)
        ))
    })
}

/// Output emitted by `ObservationOperator::simulate`.
#[derive(Clone, Debug, PartialEq)]
pub struct SimulatedObservation {
    pub evidence: Evidence,
    /// Optional canonical P-8 payload bytes (present for `CruisePlot`, `HarvesterStems`, and
    /// `TreeMapPrior`; plain BLAKE3 digest equals the handle carried in `evidence`).
    pub body: Option<Vec<u8>>,
    pub evidence_class: EvidenceClass,
    /// Optional scalar convenience readout (e.g., green short tons for `ScaleTicket`).
    pub scalar_summary: Option<f64>,
}

/// Single shared interface for forward observation generation and likelihood scoring
/// (`INV-GROW-7`, `ADR-GROW-05`, `BD-161`).
pub trait ObservationOperator {
    #[allow(clippy::result_large_err)]
    fn simulate(
        &self,
        truth: &StandView<'_>,
        design: &Design,
        spec: &ObsLawSpec,
        key: PhiloxKey,
    ) -> Result<SimulatedObservation, Refusal>;

    #[allow(clippy::result_large_err)]
    fn log_lik(
        &self,
        state: &StandView<'_>,
        evidence: &Evidence,
        world: &WorldDraw,
        spec: &ObsLawSpec,
    ) -> Result<f64, Refusal>;
}

struct ResolvedCruiseLaw {
    dbh_sd_in: f64,
    ht_log_sd: f64,
    nb_shape: f64,
    bias_add: f64,
    bias_treated_add: f64,
    support_factor: f64,
    mnar: Option<(f64, f64)>,
    clustered: Option<(u32, f64)>,
    heavy_tail_nu: Option<f64>,
    dbh_min_in: Option<f64>,
}

fn resolve_cruise_law(
    registry: &Measurements,
    spec: &ObsLawSpec,
    design: &Design,
) -> Result<ResolvedCruiseLaw, Refusal> {
    validate_design(design)?;
    let row = registry.resolve_complete(spec)?;
    if !matches!(row.design, Design::Cruise { .. }) {
        return Err(ref_218("growth.obs.cruise.row_design_mismatch"));
    }
    let dbh_sd_in = req_row_f64(row, "dbh_sd_in")?;
    let ht_log_sd = req_row_f64(row, "ht_log_sd")?;
    let nb_shape = req_row_f64(row, "nb_shape")?;
    let mut law = ResolvedCruiseLaw {
        dbh_sd_in,
        ht_log_sd,
        nb_shape,
        bias_add: 0.0,
        bias_treated_add: 0.0,
        support_factor: 1.0,
        mnar: None,
        clustered: None,
        heavy_tail_nu: None,
        dbh_min_in: None,
    };
    if let Some(stress) = row.stress {
        match stress {
            ObservationStressKind::AdditiveBias => {
                law.bias_add = req_row_f64(row, "bias_add")?;
            }
            ObservationStressKind::MissingNotAtRandom => {
                let a = req_row_f64(row, "visit_logit_intercept")?;
                let b = req_row_f64(row, "visit_logit_slope")?;
                law.mnar = Some((a, b));
            }
            ObservationStressKind::ClusteredObserver => {
                let crews_f = req_row_f64(row, "crews")?;
                let crews = crews_f.round_ties_even();
                if crews < 1.0 || crews > f64::from(u16::MAX) {
                    return Err(ref_218("growth.obs.cruise.invalid_crews"));
                }
                let observer_sd = req_row_f64(row, "observer_sd")?;
                law.clustered = Some((crews as u32, observer_sd));
            }
            ObservationStressKind::HeavyTail => {
                law.heavy_tail_nu = Some(req_row_f64(row, "t_nu")?);
            }
            ObservationStressKind::Censoring => {
                law.dbh_min_in = Some(req_row_f64(row, "dbh_min_in")?);
            }
            ObservationStressKind::TreatmentDependent => {
                law.bias_treated_add = req_row_f64(row, "bias_treated_add")?;
            }
            ObservationStressKind::WrongSpatialSupport => {
                law.support_factor = req_row_f64(row, "support_factor")?;
            }
        }
    }
    Ok(law)
}

fn crew_bias_offset(law: &ResolvedCruiseLaw, crew_id: Option<u16>, crew_key: &PhiloxKey) -> f64 {
    let Some((crews, observer_sd)) = law.clustered else {
        return 0.0;
    };
    let slot = u64::from(crew_id.unwrap_or(0)) % u64::from(crews);
    observer_sd * standard_normal(crew_key, slot)
}

/// Prism or fixed-area cruise observation operator supporting all seven §27.4 `ObservationStress`
/// modes through [`ResolvedCruiseLaw`] fields (never a second sampler path).
pub struct CruiseOperator<'a> {
    pub registry: &'a Measurements,
    /// Relative world cruiser bias `beta_d(r)` used during forward generation.
    pub cruiser_bias: CruiserBias,
    /// Optional crew index for `ClusteredObserver` stress rows.
    pub crew_id: Option<u16>,
    /// Optional explicit key for deriving the `ClusteredObserver` crew random effect inside
    /// `log_lik` (defaults to `spec.id` when `None` in `log_lik`, or the `simulate` call's `key`).
    pub crew_key: Option<PhiloxKey>,
    /// Set `true` on the treated arm when evaluating `TreatmentDependent` stress (`KA-OBS-LAW`).
    pub treated_arm: bool,
    /// Permille (`0..=1000`) of tallied trees receiving a height measurement during forward draws.
    pub height_fraction_permille: u16,
    /// Decoded canonical tally body supplied when scoring `log_lik` (checked against `tally` hash).
    pub tally_override: Option<&'a CruiseTally>,
}

impl<'a> CruiseOperator<'a> {
    #[must_use]
    pub fn new(registry: &'a Measurements) -> Self {
        Self {
            registry,
            cruiser_bias: CruiserBias(0.0),
            crew_id: None,
            crew_key: None,
            treated_arm: false,
            height_fraction_permille: 1000,
            tally_override: None,
        }
    }

    fn effective_crew_bias(&self, law: &ResolvedCruiseLaw, fallback_key: &PhiloxKey) -> f64 {
        let key = self.crew_key.as_ref().unwrap_or(fallback_key);
        crew_bias_offset(law, self.crew_id, key)
    }

    fn expected_dbh(
        &self,
        law: &ResolvedCruiseLaw,
        true_dbh: f64,
        beta_d: f64,
        crew_rel: f64,
    ) -> Result<f64, Refusal> {
        let mult = 1.0 + beta_d + crew_rel;
        if !mult.is_finite() || mult <= 0.0 {
            return Err(ref_218("growth.obs.cruise.nonpositive_bias_multiplier"));
        }
        let treated_shift = if self.treated_arm {
            law.bias_treated_add
        } else {
            0.0
        };
        Ok(true_dbh * mult + law.bias_add + treated_shift)
    }
}

impl ObservationOperator for CruiseOperator<'_> {
    fn simulate(
        &self,
        truth: &StandView<'_>,
        design: &Design,
        spec: &ObsLawSpec,
        key: PhiloxKey,
    ) -> Result<SimulatedObservation, Refusal> {
        let law = resolve_cruise_law(self.registry, spec, design)?;
        if self.height_fraction_permille > 1000 {
            return Err(ref_218("growth.obs.cruise.invalid_height_fraction"));
        }
        let Design::Cruise { points, .. } = *design else {
            return Err(ref_218("growth.obs.cruise.expected_cruise_design"));
        };
        let beta_d = f64::from(self.cruiser_bias.0);
        let crew_key_default = derive_subkey(&key, 0, 0x4352_4557);
        let crew_rel = self.effective_crew_bias(&law, &crew_key_default);
        let records: Vec<_> = truth.records().collect();
        let ba_ft2_ac: f64 = records
            .iter()
            .map(|rec| {
                let d = f64::from(rec.dbh_in);
                K_BA_FT2_PER_IN2 * d * d * f64::from(rec.tpa)
            })
            .sum();

        let visit_key = derive_subkey(&key, 1, 0x5649_5349);
        let count_key = derive_subkey(&key, 2, 0x434E_5453);
        let meas_key = derive_subkey(&key, 3, 0x4D45_4153);
        let mut out_points = Vec::with_capacity(usize::from(points));
        let mut count_slot = 0u64;
        let mut meas_slot = 0u64;

        for pt_idx in 0..u64::from(points) {
            let point_gamma = if let Some((intercept, slope)) = law.mnar {
                // Point-level heterogeneity `gamma_pt ~ Gamma(k, 1/k)` links true local point BA
                // (`ba_ft2_ac * gamma_pt`) directly to visit probability and point tree counts
                // (`B3D-WP-05a-63`). Unvisited points are `None`, never zero.
                let gamma_pt = sample_dist(
                    &visit_key,
                    &DistSpec::Gamma {
                        k: law.nb_shape,
                        theta: 1.0 / law.nb_shape,
                    },
                    pt_idx * 2 + 1,
                )?;
                if !gamma_pt.is_finite() || gamma_pt < 0.0 {
                    return Err(ref_218("growth.obs.cruise.invalid_point_gamma"));
                }
                let true_point_ba = ba_ft2_ac * gamma_pt;
                let p_visit = logistic(intercept + slope * true_point_ba);
                let w = rand::draw(&visit_key, pt_idx * 2)[0];
                let u = (f64::from(w) + 0.5) / TWO_POW_32_F64;
                if u >= p_visit {
                    out_points.push(None);
                    continue;
                }
                Some(gamma_pt)
            } else {
                None
            };
            let mut tallied = Vec::new();
            for rec in &records {
                let mu = cruise_expected_count(
                    design,
                    TpaAc(f64::from(rec.tpa)),
                    DbhIn(f64::from(rec.dbh_in)),
                    SupportFactor(law.support_factor),
                )?;
                let n = if let Some(gamma_pt) = point_gamma {
                    let pois_tag = count_slot
                        .saturating_mul(2)
                        .saturating_add(1)
                        .saturating_mul(4096);
                    sample_poisson(&count_key, pois_tag, mu * gamma_pt)?
                } else {
                    sample_negbin(
                        &count_key,
                        count_slot,
                        MeanRate(mu),
                        DispersionShape(law.nb_shape),
                    )?
                };
                count_slot += 1;
                let mu_d = self.expected_dbh(&law, f64::from(rec.dbh_in), beta_d, crew_rel)?;
                let true_ht = f64::from(rec.ht_ft);
                for _ in 0..n {
                    let slot = meas_slot;
                    meas_slot += 1;
                    let d_obs = if let Some(nu) = law.heavy_tail_nu {
                        sample_dist(
                            &meas_key,
                            &DistSpec::StudentT {
                                mu: mu_d,
                                s: law.dbh_sd_in,
                                nu,
                            },
                            slot * 2,
                        )?
                    } else {
                        mu_d + law.dbh_sd_in * standard_normal(&meas_key, (slot * 2) * 4096)
                    };
                    if let Some(d_min) = law.dbh_min_in
                        && d_obs < d_min
                    {
                        continue;
                    }
                    let d_pos = if d_obs <= 0.0001 { 0.0001 } else { d_obs };
                    let dbh_qty = round_exact_qty(
                        d_pos,
                        DEFAULT_QTY_SCALE,
                        UNIT_INCH,
                        "growth.obs.cruise.dbh_qty",
                    )?;
                    let ht_base = (slot * 2 + 1) * 4096;
                    let measure_ht = if self.height_fraction_permille == 1000 {
                        true
                    } else if self.height_fraction_permille == 0 {
                        false
                    } else {
                        let w = rand::draw(&meas_key, ht_base)[0];
                        let u_pm = (u64::from(w) * 1000) >> 32;
                        u_pm < u64::from(self.height_fraction_permille)
                    };
                    let ht_ft = if measure_ht {
                        if !true_ht.is_finite() || true_ht <= 0.0 {
                            return Err(ref_218("growth.obs.cruise.nonpositive_true_height"));
                        }
                        let z_h = standard_normal(&meas_key, ht_base + 1);
                        let h_obs = true_ht * det::exp(law.ht_log_sd * z_h);
                        Some(round_exact_qty(
                            h_obs,
                            DEFAULT_QTY_SCALE,
                            UNIT_FOOT,
                            "growth.obs.cruise.ht_qty",
                        )?)
                    } else {
                        None
                    };
                    tallied.push(TallyTree {
                        species: SpeciesCode(rec.species),
                        dbh_in: dbh_qty,
                        ht_ft,
                        age_at_dbh_y: None,
                    });
                }
            }
            tallied.sort_by(TallyTree::cmp_canonical);
            out_points.push(Some(tallied));
        }
        let tally = CruiseTally { points: out_points };
        let body = tally.to_p8_bytes()?;
        let tally_ref = tally.content_digest()?;
        Ok(SimulatedObservation {
            evidence: Evidence::CruisePlot {
                design: *design,
                tally: tally_ref,
            },
            body: Some(body),
            evidence_class: EvidenceClass::Measured,
            scalar_summary: None,
        })
    }

    fn log_lik(
        &self,
        state: &StandView<'_>,
        evidence: &Evidence,
        world: &WorldDraw,
        spec: &ObsLawSpec,
    ) -> Result<f64, Refusal> {
        let Evidence::CruisePlot { design, tally } = evidence else {
            return Err(ref_218("growth.obs.cruise.evidence_kind_mismatch"));
        };
        let law = resolve_cruise_law(self.registry, spec, design)?;
        let decoded = self
            .tally_override
            .ok_or_else(|| ref_218("growth.obs.cruise.missing_tally_body"))?;
        if decoded.content_digest()? != *tally {
            return Err(ref_218("growth.obs.cruise.tally_digest_mismatch"));
        }
        let beta_d = f64::from(world.biases.cruiser);
        let fallback_key = identity_key(
            SpecHash(spec.id),
            world.r,
            "growth.obs.crew",
            "cruise",
            "",
            0,
        )?;
        let crew_rel = self.effective_crew_bias(&law, &fallback_key);
        let records: Vec<_> = state.records().collect();
        let ba_ft2_ac: f64 = records
            .iter()
            .map(|rec| {
                let d = f64::from(rec.dbh_in);
                K_BA_FT2_PER_IN2 * d * d * f64::from(rec.tpa)
            })
            .sum();

        let mut rec_mu_count = Vec::with_capacity(records.len());
        let mut rec_mu_dbh = Vec::with_capacity(records.len());
        let mut rec_log_keep = Vec::with_capacity(records.len());
        for rec in &records {
            let mu_raw = cruise_expected_count(
                design,
                TpaAc(f64::from(rec.tpa)),
                DbhIn(f64::from(rec.dbh_in)),
                SupportFactor(law.support_factor),
            )?;
            let mu_d = self.expected_dbh(&law, f64::from(rec.dbh_in), beta_d, crew_rel)?;
            let log_keep = if let Some(d_min) = law.dbh_min_in {
                normal_log_sf(d_min, mu_d, law.dbh_sd_in)
            } else {
                0.0
            };
            let mu_eff = if law.dbh_min_in.is_some() {
                mu_raw * det::exp(log_keep)
            } else {
                mu_raw
            };
            rec_mu_count.push(mu_eff);
            rec_mu_dbh.push(mu_d);
            rec_log_keep.push(log_keep);
        }

        let mut total_ll = 0.0_f64;
        for pt in &decoded.points {
            let Some(trees) = pt else {
                if let Some((intercept, slope)) = law.mnar {
                    total_ll += mnar_expect_log_visit(
                        law.nb_shape,
                        law.nb_shape,
                        intercept,
                        slope,
                        ba_ft2_ac,
                        false,
                    )?;
                }
                continue;
            };
            let mut counts = vec![0u32; records.len()];
            for tree in trees {
                let d_obs = exact_qty_to_f64(tree.dbh_in, "cruise_tally.dbh_in")?;
                if let Some(d_min) = law.dbh_min_in
                    && d_obs < d_min
                {
                    return Ok(f64::NEG_INFINITY);
                }
                let best = records
                    .iter()
                    .enumerate()
                    .filter(|(_, rec)| rec.species == tree.species.0)
                    .min_by(|(i, _), (j, _)| {
                        (d_obs - rec_mu_dbh[*i])
                            .abs()
                            .total_cmp(&(d_obs - rec_mu_dbh[*j]).abs())
                            .then_with(|| i.cmp(j))
                    });
                let Some((idx, rec)) = best else {
                    return Ok(f64::NEG_INFINITY);
                };
                counts[idx] = counts[idx]
                    .checked_add(1)
                    .ok_or_else(|| ref_218("growth.obs.cruise.point_count_overflow"))?;
                let d_ll = if let Some(nu) = law.heavy_tail_nu {
                    student_t_log_pdf(d_obs, rec_mu_dbh[idx], law.dbh_sd_in, nu)
                } else {
                    normal_log_pdf(d_obs, rec_mu_dbh[idx], law.dbh_sd_in) - rec_log_keep[idx]
                };
                total_ll += d_ll;
                if let Some(ht_qty) = tree.ht_ft {
                    let h_obs = exact_qty_to_f64(ht_qty, "cruise_tally.ht_ft")?;
                    let h_true = f64::from(rec.ht_ft);
                    if h_obs <= 0.0 || h_true <= 0.0 {
                        return Ok(f64::NEG_INFINITY);
                    }
                    let ln_h = det::ln(h_obs);
                    total_ll += normal_log_pdf(ln_h, det::ln(h_true), law.ht_log_sd) - ln_h;
                }
            }
            if let Some((intercept, slope)) = law.mnar {
                total_ll += mnar_point_count_log_lik(
                    &counts,
                    &rec_mu_count,
                    law.nb_shape,
                    intercept,
                    slope,
                    ba_ft2_ac,
                )?;
            } else {
                for (i, &c) in counts.iter().enumerate() {
                    total_ll += negbin_log_pmf(
                        c,
                        MeanRate(rec_mu_count[i]),
                        DispersionShape(law.nb_shape),
                    )?;
                }
            }
        }
        Ok(total_ll)
    }
}

struct ResolvedScaleLaw {
    tons_sd: f64,
    bias_add: f64,
    bias_treated_add: f64,
    tons_cap: Option<f64>,
    separating_measurement: Option<String>,
    row_id: String,
}

fn resolve_scale_law(
    registry: &Measurements,
    spec: &ObsLawSpec,
) -> Result<ResolvedScaleLaw, Refusal> {
    let row = registry.resolve_complete(spec)?;
    if row.design != Design::Scale {
        return Err(ref_218("growth.obs.scale.row_design_mismatch"));
    }
    let tons_sd = req_row_f64(row, "tons_sd")?;
    let mut law = ResolvedScaleLaw {
        tons_sd,
        bias_add: 0.0,
        bias_treated_add: 0.0,
        tons_cap: None,
        separating_measurement: row.separating_measurement.clone(),
        row_id: row.id.clone(),
    };
    if let Some(stress) = row.stress {
        match stress {
            ObservationStressKind::AdditiveBias => {
                law.bias_add = req_row_f64(row, "bias_add")?;
            }
            ObservationStressKind::TreatmentDependent => {
                law.bias_treated_add = req_row_f64(row, "bias_treated_add")?;
            }
            ObservationStressKind::Censoring => {
                law.tons_cap = Some(req_row_f64(row, "tons_cap")?);
            }
            _ => {
                return Err(ref_218(&format!(
                    "growth.obs.scale.unsupported_stress.{}",
                    clean_segment(&row.id)
                )));
            }
        }
    }
    Ok(law)
}

/// Mill scale-ticket observation operator (`B3D-WP-05a-69`).
///
/// Mean delivered green short tons for one stand equals
/// `removals_ft3_ac * area_ac * green_density_tons_per_ft3 * (1 + beta_mc)` plus any configured
/// stress shift. Mixed-stand tickets (`stand_count != 1`) refuse `FFOREST-REF-218`. Population-bias
/// updates without a registered separating measurement refuse `FFOREST-REF-704` naming that row.
pub struct ScaleTicketOperator<'a> {
    pub registry: &'a Measurements,
    pub ticket_ref: ScaleTicketRef,
    pub product: ProductClass,
    pub mc_basis: MoistureBasis,
    pub removals_ft3_ac: RemovalsFt3Ac,
    pub area_ac: StandAreaAc,
    pub green_density: GreenDensityTonsPerFt3,
    pub scale_mc_bias: ScaleMcBias,
    pub stand_count: u16,
    pub treated_arm: bool,
    pub updates_population_bias: bool,
    pub has_separating_measurement: bool,
}

impl ScaleTicketOperator<'_> {
    #[allow(clippy::result_large_err)]
    fn expected_tons(&self, law: &ResolvedScaleLaw, beta_mc: f64) -> Result<f64, Refusal> {
        if self.stand_count != 1 {
            return Err(ref_218("growth.obs.scale.mixed_stand_unsupported"));
        }
        if !self.removals_ft3_ac.0.is_finite()
            || self.removals_ft3_ac.0 < 0.0
            || !self.area_ac.0.is_finite()
            || self.area_ac.0 < 0.0
            || !self.green_density.0.is_finite()
            || self.green_density.0 <= 0.0
        {
            return Err(ref_218("growth.obs.scale.invalid_inputs"));
        }
        let mult = 1.0 + beta_mc;
        if !mult.is_finite() || mult <= 0.0 {
            return Err(ref_218("growth.obs.scale.nonpositive_mc_multiplier"));
        }
        let treated = if self.treated_arm {
            law.bias_treated_add
        } else {
            0.0
        };
        let mean = self.removals_ft3_ac.0 * self.area_ac.0 * self.green_density.0 * mult
            + law.bias_add
            + treated;
        if mean.is_finite() {
            Ok(mean)
        } else {
            Err(ref_218("growth.obs.scale.mean_overflow"))
        }
    }

    #[allow(clippy::result_large_err)]
    fn check_identifiable(&self, law: &ResolvedScaleLaw) -> Result<(), Refusal> {
        if self.updates_population_bias && !self.has_separating_measurement {
            let sep = law
                .separating_measurement
                .as_deref()
                .map(clean_segment)
                .unwrap_or_else(|| "undeclared".to_owned());
            return Err(ref_704(&format!(
                "growth.obs.non_identifiable.{}.needs.{sep}",
                clean_segment(&law.row_id)
            )));
        }
        Ok(())
    }
}

impl ObservationOperator for ScaleTicketOperator<'_> {
    fn simulate(
        &self,
        _truth: &StandView<'_>,
        design: &Design,
        spec: &ObsLawSpec,
        key: PhiloxKey,
    ) -> Result<SimulatedObservation, Refusal> {
        if *design != Design::Scale {
            return Err(ref_218("growth.obs.scale.expected_scale_design"));
        }
        let law = resolve_scale_law(self.registry, spec)?;
        let mean = self.expected_tons(&law, f64::from(self.scale_mc_bias.0))?;
        let raw = mean + law.tons_sd * standard_normal(&key, 0);
        let capped = match law.tons_cap {
            Some(cap) => raw.min(cap),
            None => raw,
        };
        let tons = if capped < 0.0 { 0.0 } else { capped };
        let mut bases = BasisSet::new();
        bases.insert(BasisTag::Green);
        let qty = QtyValue {
            v: tons,
            unit: UNIT_SHORT_TON,
            bases,
        };
        let evidence =
            Evidence::scale_ticket(self.ticket_ref.clone(), self.product, qty, self.mc_basis)?;
        Ok(SimulatedObservation {
            evidence,
            body: None,
            evidence_class: EvidenceClass::Measured,
            scalar_summary: Some(tons),
        })
    }

    fn log_lik(
        &self,
        _state: &StandView<'_>,
        evidence: &Evidence,
        world: &WorldDraw,
        spec: &ObsLawSpec,
    ) -> Result<f64, Refusal> {
        let Evidence::ScaleTicket { green_tons, .. } = evidence else {
            return Err(ref_218("growth.obs.scale.evidence_kind_mismatch"));
        };
        evidence.validate()?;
        let law = resolve_scale_law(self.registry, spec)?;
        self.check_identifiable(&law)?;
        let mean = self.expected_tons(&law, f64::from(world.biases.scale_mc))?;
        let y = green_tons.v;
        if let Some(cap) = law.tons_cap {
            if y > cap + 1.0e-9 {
                return Ok(f64::NEG_INFINITY);
            }
            if y >= cap - 1.0e-9 {
                return Ok(normal_log_sf(cap, mean, law.tons_sd));
            }
        }
        Ok(normal_log_pdf(y, mean, law.tons_sd))
    }
}

struct ResolvedStemsLaw {
    dbh_sd_in: f64,
    length_sd_ft: f64,
    vol_log_sd: f64,
}

fn resolve_stems_law(
    registry: &Measurements,
    spec: &ObsLawSpec,
) -> Result<ResolvedStemsLaw, Refusal> {
    let row = registry.resolve_complete(spec)?;
    if row.design != Design::Stems {
        return Err(ref_218("growth.obs.stems.row_design_mismatch"));
    }
    Ok(ResolvedStemsLaw {
        dbh_sd_in: req_row_f64(row, "dbh_sd_in")?,
        length_sd_ft: req_row_f64(row, "length_sd_ft")?,
        vol_log_sd: req_row_f64(row, "vol_log_sd")?,
    })
}

/// Harvester-head stem-file observation operator (`B3D-WP-05a-68`), scoring per-stem Gaussian DBH
/// and length errors plus optional per-lot `ln(cruise_vol / stem_vol) ~ N(beta_d, vol_log_sd^2)`.
pub struct HarvesterStemsOperator<'a> {
    pub registry: &'a Measurements,
    pub stems_override: Option<&'a StemFile>,
    pub lot_volumes: Option<LotVolumes>,
}

impl ObservationOperator for HarvesterStemsOperator<'_> {
    fn simulate(
        &self,
        truth: &StandView<'_>,
        design: &Design,
        spec: &ObsLawSpec,
        key: PhiloxKey,
    ) -> Result<SimulatedObservation, Refusal> {
        if *design != Design::Stems {
            return Err(ref_218("growth.obs.stems.expected_stems_design"));
        }
        let law = resolve_stems_law(self.registry, spec)?;
        let mut stems = Vec::new();
        for (idx, rec) in truth.records().enumerate() {
            if rec.tpa <= 0.0 {
                continue;
            }
            let base = (idx as u64) * 2;
            let d_obs =
                (f64::from(rec.dbh_in) + law.dbh_sd_in * standard_normal(&key, base)).max(0.0001);
            let l_obs = (f64::from(rec.ht_ft) + law.length_sd_ft * standard_normal(&key, base + 1))
                .max(0.0001);
            let log = StemLog {
                length_ft: round_exact_qty(
                    l_obs * 0.7,
                    DEFAULT_QTY_SCALE,
                    UNIT_FOOT,
                    "growth.obs.stems.log_length",
                )?,
                small_end_in: round_exact_qty(
                    d_obs * 0.5,
                    DEFAULT_QTY_SCALE,
                    UNIT_INCH,
                    "growth.obs.stems.log_sed",
                )?,
            };
            stems.push(HarvesterStem {
                stem: idx as u32,
                species: SpeciesCode(rec.species),
                dbh_in: round_exact_qty(
                    d_obs,
                    DEFAULT_QTY_SCALE,
                    UNIT_INCH,
                    "growth.obs.stems.dbh",
                )?,
                length_ft: round_exact_qty(
                    l_obs,
                    DEFAULT_QTY_SCALE,
                    UNIT_FOOT,
                    "growth.obs.stems.length",
                )?,
                logs: vec![log],
            });
        }
        let file = StemFile { stems };
        let body = file.to_p8_bytes()?;
        let digest = file.content_digest()?;
        Ok(SimulatedObservation {
            evidence: Evidence::HarvesterStems { file: digest },
            body: Some(body),
            evidence_class: EvidenceClass::Measured,
            scalar_summary: None,
        })
    }

    fn log_lik(
        &self,
        state: &StandView<'_>,
        evidence: &Evidence,
        world: &WorldDraw,
        spec: &ObsLawSpec,
    ) -> Result<f64, Refusal> {
        let Evidence::HarvesterStems { file } = evidence else {
            return Err(ref_218("growth.obs.stems.evidence_kind_mismatch"));
        };
        let law = resolve_stems_law(self.registry, spec)?;
        let decoded = self
            .stems_override
            .ok_or_else(|| ref_218("growth.obs.stems.missing_stem_body"))?;
        if decoded.content_digest()? != *file {
            return Err(ref_218("growth.obs.stems.digest_mismatch"));
        }
        let records: Vec<_> = state.records().collect();
        let mut total_ll = 0.0_f64;
        for stem in &decoded.stems {
            let d_obs = exact_qty_to_f64(stem.dbh_in, "stem_file.dbh_in")?;
            let l_obs = exact_qty_to_f64(stem.length_ft, "stem_file.length_ft")?;
            let matched = records
                .get(stem.stem as usize)
                .filter(|r| r.species == stem.species.0)
                .or_else(|| {
                    records
                        .iter()
                        .filter(|r| r.species == stem.species.0)
                        .min_by(|a, b| {
                            (d_obs - f64::from(a.dbh_in))
                                .abs()
                                .total_cmp(&(d_obs - f64::from(b.dbh_in)).abs())
                        })
                });
            let Some(rec) = matched else {
                return Ok(f64::NEG_INFINITY);
            };
            total_ll += normal_log_pdf(d_obs, f64::from(rec.dbh_in), law.dbh_sd_in);
            total_ll += normal_log_pdf(l_obs, f64::from(rec.ht_ft), law.length_sd_ft);
        }
        if let Some(lot) = self.lot_volumes {
            if !lot.cruise_vol_ft3.is_finite()
                || lot.cruise_vol_ft3 <= 0.0
                || !lot.stem_vol_ft3.is_finite()
                || lot.stem_vol_ft3 <= 0.0
            {
                return Err(ref_218("growth.obs.stems.invalid_lot_volumes"));
            }
            let log_ratio = det::ln(lot.cruise_vol_ft3 / lot.stem_vol_ft3);
            total_ll += normal_log_pdf(log_ratio, f64::from(world.biases.cruiser), law.vol_log_sd);
        }
        Ok(total_ll)
    }
}

/// TreeMap stand-polygon prior operator (`B3D-WP-05a-65`). Because TreeMap enters as a
/// `Transferred` initial stand prior rather than a repeated measurement likelihood, `log_lik`
/// returns `Ok(0.0)` after checking the `ObsLawSpec` digest and G-DATA-OBS guards (`REF_255`).
pub struct TreeMapOperator<'a> {
    pub registry: &'a Measurements,
    pub product: &'a ProductRecord,
    pub field: &'a str,
    pub measurand: &'a MeasurandId,
    pub aoa: AoaId,
    pub single_pixel: bool,
    pub as_measured: bool,
    pub stand: StandId,
    pub vintage: Vintage,
    pub prior_vintage: fforest_core::time::VintageRef,
}

impl ObservationOperator for TreeMapOperator<'_> {
    fn simulate(
        &self,
        truth: &StandView<'_>,
        design: &Design,
        spec: &ObsLawSpec,
        _key: PhiloxKey,
    ) -> Result<SimulatedObservation, Refusal> {
        if *design != Design::TreeMapPrior {
            return Err(ref_218("growth.obs.treemap.expected_treemap_design"));
        }
        let row = self.registry.resolve_complete(spec)?;
        if row.design != Design::TreeMapPrior {
            return Err(ref_218("growth.obs.treemap.row_design_mismatch"));
        }
        let evidence_class = admit_treemap_claim(
            self.product,
            self.as_measured,
            self.single_pixel,
            self.field,
            self.measurand,
            self.aoa,
        )?;
        let trees: Vec<(SpeciesCode, u8, f32)> = truth
            .records()
            .map(|r| {
                let cls = if r.dbh_in < 1.0 {
                    0
                } else {
                    r.dbh_in.round_ties_even().clamp(1.0, 255.0) as u8
                };
                (SpeciesCode(r.species), cls, r.tpa)
            })
            .collect();
        let prior = TreeMapStandPrior {
            stand: self.stand.clone(),
            vintage: self.prior_vintage.clone(),
            mix: vec![(1, 9_000_000)],
            lists: vec![(1, trees)],
        };
        let body = prior.to_p8()?;
        let digest = Digest32(fforest_core::lift::hash::hash_bytes(&body).0);
        Ok(SimulatedObservation {
            evidence: Evidence::TreeMapPrior {
                cells: fforest_core::ids::CoverageRef(digest),
                vintage: self.vintage.clone(),
            },
            body: Some(body),
            evidence_class,
            scalar_summary: None,
        })
    }

    fn log_lik(
        &self,
        _state: &StandView<'_>,
        evidence: &Evidence,
        _world: &WorldDraw,
        spec: &ObsLawSpec,
    ) -> Result<f64, Refusal> {
        if !matches!(evidence, Evidence::TreeMapPrior { .. }) {
            return Err(ref_218("growth.obs.treemap.evidence_kind_mismatch"));
        }
        let row = self.registry.resolve_complete(spec)?;
        if row.design != Design::TreeMapPrior {
            return Err(ref_218("growth.obs.treemap.row_design_mismatch"));
        }
        admit_treemap_claim(
            self.product,
            self.as_measured,
            self.single_pixel,
            self.field,
            self.measurand,
            self.aoa,
        )?;
        Ok(0.0)
    }
}

/// Recorded silvicultural treatment operator (`B3D-WP-05a-102`, `B3D-LEAD-21e`). Enforces
/// response-card presence (`FFOREST-REF-143`), dose-unit equality (`FFOREST-REF-109`), and
/// `stand_level` disaggregation admission (`FFOREST-REF-710`), inheriting the card's
/// [`EvidenceClass`]. Because treatment execution is conditioned on as an action record rather
/// than a noisy observation likelihood, `log_lik` returns `Ok(0.0)` after all guards pass.
pub struct TreatmentOperator<'a> {
    pub registry: &'a Measurements,
    pub kind: TreatmentKind,
    pub dose: Option<QtyValue>,
    pub at: ForestTime,
    pub card: Option<&'a ResponseCard>,
    pub stand_level_ratios: Option<&'a StandLevelRatios>,
    pub max_rel_err: RelativeTolerance,
}

impl ObservationOperator for TreatmentOperator<'_> {
    fn simulate(
        &self,
        _truth: &StandView<'_>,
        design: &Design,
        spec: &ObsLawSpec,
        _key: PhiloxKey,
    ) -> Result<SimulatedObservation, Refusal> {
        if *design != Design::TreatmentRecord {
            return Err(ref_218("growth.obs.treatment.expected_treatment_design"));
        }
        let row = self.registry.resolve_complete(spec)?;
        if row.design != Design::TreatmentRecord {
            return Err(ref_218("growth.obs.treatment.row_design_mismatch"));
        }
        let mut scratch = TreatmentHistory::default();
        let evidence_class = apply_observed_treatment(
            &mut scratch,
            self.at,
            self.kind,
            self.dose.clone(),
            self.card,
            self.stand_level_ratios,
            self.max_rel_err,
        )?;
        Ok(SimulatedObservation {
            evidence: Evidence::Treatment {
                kind: self.kind,
                dose: self.dose.clone(),
                at: self.at,
            },
            body: None,
            evidence_class,
            scalar_summary: None,
        })
    }

    fn log_lik(
        &self,
        _state: &StandView<'_>,
        evidence: &Evidence,
        _world: &WorldDraw,
        spec: &ObsLawSpec,
    ) -> Result<f64, Refusal> {
        let Evidence::Treatment { kind, dose, at } = evidence else {
            return Err(ref_218("growth.obs.treatment.evidence_kind_mismatch"));
        };
        let row = self.registry.resolve_complete(spec)?;
        if row.design != Design::TreatmentRecord {
            return Err(ref_218("growth.obs.treatment.row_design_mismatch"));
        }
        let mut scratch = TreatmentHistory::default();
        apply_observed_treatment(
            &mut scratch,
            *at,
            *kind,
            dose.clone(),
            self.card,
            self.stand_level_ratios,
            self.max_rel_err,
        )?;
        Ok(0.0)
    }
}

#[cfg(test)]
mod mnar_unit_tests {
    use super::*;

    #[test]
    fn mnar_zero_slope_matches_negbin_and_logistic() {
        let k = 4.0;
        let mu = 12.0;
        let a = -0.8;
        let unvis = mnar_expect_log_visit(k, k, a, 0.0, 120.0, false).unwrap();
        assert!((unvis - log_logistic(-a)).abs() < 1e-12);
        for c in [0u32, 1, 5, 12, 25] {
            let ll = mnar_point_count_log_lik(&[c], &[mu], k, a, 0.0, 120.0).unwrap();
            let exact =
                negbin_log_pmf(c, MeanRate(mu), DispersionShape(k)).unwrap() + log_logistic(a);
            assert!(
                (ll - exact).abs() < 1e-10,
                "c={c}: ll={ll} vs exact={exact}"
            );
        }
    }

    #[test]
    fn mnar_point_marginal_pmf_conserves_probability() {
        let k = 4.0;
        let ba = 120.0;
        let mu = 12.0;
        let a = -3.5;
        let b = 0.025;
        let mut total_prob = det::exp(mnar_expect_log_visit(k, k, a, b, ba, false).unwrap());
        let mut cond_mean_num = 0.0_f64;
        let mut visit_prob = 0.0_f64;
        for c in 0..=100u32 {
            let p_c = det::exp(mnar_point_count_log_lik(&[c], &[mu], k, a, b, ba).unwrap());
            total_prob += p_c;
            visit_prob += p_c;
            cond_mean_num += f64::from(c) * p_c;
        }
        assert!(
            (total_prob - 1.0).abs() < 1e-7,
            "marginal MNAR point probability must sum to 1.0, got {total_prob}"
        );
        // With positive BA slope, visited points are positively selected: E[count | visited] > mu.
        let cond_mean = cond_mean_num / visit_prob;
        assert!(
            cond_mean > mu * 1.15,
            "positive BA-slope MNAR must bias visited counts upward: cond_mean={cond_mean} vs mu={mu}"
        );
    }
}
