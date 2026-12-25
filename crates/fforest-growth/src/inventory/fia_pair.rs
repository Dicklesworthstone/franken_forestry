//! §14.1 FIA-pair population likelihood operator: M1 untreated family posterior weights,
//! common-support `DropCounts`, `OPEN-LB-6` `EcoCrosswalk` resolution into `SiteDraw`,
//! `FFOREST-REF-717` holdout lineage refusal, and analytic mixture 80% interval (`BD-846`,
//! Layer K1; `B3D-WP-04-03`, `B3D-WP-04-33`, `B3D-WP-05a-41`, `B3D-WP-05a-53`,
//! `B3D-WP-05a-100`, `B3D-WP-05b-21`, `B3D-LEAD-13`).
//!
//! Pure K1 kernel: zero I/O, zero clocks, zero serde, `L-02` `lift::det` math only.
//! The 80% interval is bisected directly on the analytic Gaussian-mixture CDF
//! `F(x) = Σ_m w_m · Φ((x - μ_m) / (k_m · σ̂_m))`, NEVER from the 64 world draws.

use crate::fit::design::check_holdout_lineage;
use crate::fit::eiv::{EndpointScoreSpec, score_endpoint_interval};
use crate::fit::mortality::{StemContributionSpec, stem_likelihood_contribution};
use crate::state::SiteDraw;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{
    FiaHoldoutManifest, FiaPairCond, FiaPairCorpus, FiaPairRow, FiaTreeStatus,
};
use fforest_core::ids::{ClaimId, ClaimRef, Digest32, Fips, MemberId, Sha256};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, REF_700, Refusal};
use fforest_core::units::{EvidenceClass, Known, Ratio, UnknownWhy};
use fforest_landbase::terrain::EcoCrosswalk;
use std::collections::{BTreeMap, BTreeSet};

/// 5-node Gauss-Hermite abscissae (for standard normal `z ~ N(0, 1)`, i.e. `√2 * x_i`).
const GH5_Z: [f64; 5] = [
    -2.856_970_013_872_805_6,
    -1.355_626_179_974_266,
    0.0,
    1.355_626_179_974_266,
    2.856_970_013_872_805_6,
];

/// 5-node normalized Gauss-Hermite weights summing to 1.
const GH5_W: [f64; 5] = [
    0.011_257_411_327_720_69,
    0.222_075_922_005_612_64,
    0.533_333_333_333_333_3,
    0.222_075_922_005_612_64,
    0.011_257_411_327_720_69,
];

/// Fixed bisection iteration count matching `planning/repro/r9_P3A_checks.py`.
pub const MIXTURE_BISECT_ITERS: usize = 200;

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("registered 218")
}

fn r700(loc: &str) -> Refusal {
    Refusal::at(REF_700, loc).expect("registered 700")
}

/// Reason a member could not score a pair on common support (`B3D-WP-05b-21`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DropReason {
    UnknownEcoUnit,
    MissingSiteInput,
}

impl DropReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnknownEcoUnit => "unknown_eco_unit",
            Self::MissingSiteInput => "missing_site_input",
        }
    }
}

/// Per-(member, reason) common-support drop counts (`B3D-WP-05b-21`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DropCounts {
    counts: BTreeMap<(MemberId, DropReason), usize>,
}

impl DropCounts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, member: MemberId, reason: DropReason) {
        *self.counts.entry((member, reason)).or_insert(0) += 1;
    }

    pub fn get(&self, member: &MemberId, reason: DropReason) -> usize {
        self.counts.get(&(member.clone(), reason)).copied().unwrap_or(0)
    }

    pub fn total_for_member(&self, member: &MemberId) -> usize {
        self.counts
            .iter()
            .filter(|((m, _), _)| m == member)
            .map(|(_, &c)| c)
            .sum()
    }

    pub fn entries(&self) -> &BTreeMap<(MemberId, DropReason), usize> {
        &self.counts
    }
}

/// Untreated-axis member scoring parameters (`M-FIA`, `M-FVS-SN`) with frozen `BD-172` `(σ̂_m, k_m)`.
#[derive(Clone, Debug, PartialEq)]
pub struct FiaPairMemberSpec {
    pub member: MemberId,
    pub prior: Ratio,
    /// True for `M-FVS-SN`: reads `SiteDraw.fvs_sn_eco_unit` and refuses `700` on `Unknown`
    /// without calling any lookup (`B3D-WP-05a-100`). False for `M-FIA` (codes ECOMAP07 directly).
    pub reads_eco_unit: bool,
    pub k_m_digest: Digest32,
    pub sigma_hat: f64,
    pub k_m: f64,
    /// `LatentEndpointEiv` growth parameters: `[β0, β1 (ln DBH), β2 (BA/100), β3 (SI/70)]`.
    pub growth_beta: [f64; 4],
    pub growth_sigma_zeta: f64,
    pub meas_sd_in: f64,
    pub rounding_in: f64,
    /// Cloglog annual mortality hazard linear predictor `[α0, α1 (ln DBH), α2 (BA/100)]`.
    pub mort_beta: [f64; 3],
    /// Poisson ingrowth count rate `ln(λ_yr) = γ0 + γ1 * (BA/100)`.
    pub ingrowth_beta0: f64,
    pub ingrowth_beta1: f64,
}

impl FiaPairMemberSpec {
    /// Default fixture parameterization for `M-FIA` (codes ECOMAP07 directly, `reads_eco_unit = false`).
    pub fn default_mfia(prior: Ratio, k_m_digest: Digest32) -> Self {
        Self {
            member: MemberId::new("m-fia").expect("m-fia"),
            prior,
            reads_eco_unit: false,
            k_m_digest,
            sigma_hat: 1.0,
            k_m: 1.0,
            growth_beta: [-0.85, 0.35, -0.18, 0.25],
            growth_sigma_zeta: 0.25,
            meas_sd_in: 0.08,
            rounding_in: 0.1,
            mort_beta: [-4.2, -0.35, 0.30],
            ingrowth_beta0: -0.9,
            ingrowth_beta1: -0.45,
        }
    }

    /// Default fixture parameterization for `M-FVS-SN` (reads `SiteDraw.fvs_sn_eco_unit`, refuses `700`).
    pub fn default_mfvs_sn(prior: Ratio, k_m_digest: Digest32) -> Self {
        Self {
            member: MemberId::new("m-fvs-sn").expect("m-fvs-sn"),
            prior,
            reads_eco_unit: true,
            k_m_digest,
            sigma_hat: 1.0,
            k_m: 1.0,
            growth_beta: [-0.92, 0.32, -0.15, 0.22],
            growth_sigma_zeta: 0.28,
            meas_sd_in: 0.08,
            rounding_in: 0.1,
            mort_beta: [-4.0, -0.30, 0.25],
            ingrowth_beta0: -1.0,
            ingrowth_beta1: -0.40,
        }
    }
}

/// Resolve `pair.eco_unit` through `BD-126`'s [`EcoCrosswalk::fvs_sn`] and construct the
/// [`SiteDraw`] passed to members (`B3D-WP-04-33`, `B3D-WP-05a-100`).
///
/// The member (`M-FVS-SN`) NEVER calls `EcoCrosswalk::fvs_sn`; it only reads `fvs_sn_eco_unit`.
pub fn build_pair_site_draw(
    pair: &FiaPairRow,
    cond: &FiaPairCond,
    crosswalk: &EcoCrosswalk,
) -> SiteDraw {
    let fvs_sn_eco_unit = match &pair.eco_unit {
        Known::Is(code) => crosswalk.fvs_sn(code),
        Known::Unknown(_) => Known::Unknown(UnknownWhy::NoCrosswalkRow),
    };
    let site_index_ft = match &cond.si_ft {
        Known::Is(q) => Known::Is(q.v as f32),
        Known::Unknown(why) => Known::Unknown(*why),
    };
    let slope_permille = match cond.slope_pct {
        Known::Is(s) => s.saturating_mul(10),
        Known::Unknown(_) => 0,
    };
    let (cos_pm, sin_pm) = match cond.aspect_deg {
        Known::Is(deg) => {
            let rad = f64::from(deg) * (std::f64::consts::PI / 180.0);
            let s = f64::from(slope_permille);
            let c = (s * det::cos(rad)).round().clamp(-30_000.0, 30_000.0) as i16;
            let sn = (s * det::sin(rad)).round().clamp(-30_000.0, 30_000.0) as i16;
            (c, sn)
        }
        Known::Unknown(_) => (0, 0),
    };
    SiteDraw {
        site_index: ClaimRef {
            id: ClaimId(pair.id),
            assessment: None,
        },
        site_index_ft,
        slope_permille,
        slope_cos_aspect_permille: cos_pm,
        slope_sin_aspect_permille: sin_pm,
        eco_unit: pair.eco_unit.clone(),
        fvs_sn_eco_unit,
    }
}

/// True iff `cond` has a cutting treatment (`trtcd` contains `10`) OR any stem on `cond.cond_id`
/// has status [`FiaTreeStatus::Removed`] (HOLDOUT-01 removal exclusion).
pub fn condition_is_removed(pair: &FiaPairRow, cond: &FiaPairCond) -> bool {
    if cond.trtcd.contains(&10) {
        return true;
    }
    pair.stems
        .iter()
        .any(|s| s.cond_id == cond.cond_id && s.status == FiaTreeStatus::Removed)
}

fn log_factorial(k: usize) -> f64 {
    let mut acc = 0.0_f64;
    for i in 2..=k {
        acc += det::ln(i as f64);
    }
    acc
}

/// Score one member on one [`FiaPairRow`] using its pre-resolved [`SiteDraw`] by summing the
/// three sub-model log-likelihoods (`Growth` `LatentEndpointEiv` keeping nonpositive increments,
/// `Mortality` cloglog with `at_risk_y` & `CensoringRecord`, `Ingrowth` Poisson with
/// `ln(remper_y * condprop)`).
///
/// Refuses `FFOREST-REF-700` when `member.reads_eco_unit` and `site_draw.fvs_sn_eco_unit` is
/// `Known::Unknown(_)` (`B3D-WP-05a-53`, `B3D-WP-05a-100`).
pub fn fia_pair_loglik(
    member: &FiaPairMemberSpec,
    pair: &FiaPairRow,
    site_draw: &SiteDraw,
) -> Result<f64, Refusal> {
    if member.reads_eco_unit && matches!(site_draw.fvs_sn_eco_unit, Known::Unknown(_)) {
        return Err(r700("growth.inventory.fia_pair.unknown_fvs_sn_eco_unit"));
    }

    let remper = pair.remper_y.as_f64();
    if !remper.is_finite() || remper <= 0.0 {
        return Err(r218("growth.inventory.fia_pair.invalid_remper"));
    }
    let si_ft = match site_draw.site_index_ft {
        Known::Is(v) if v.is_finite() && v > 0.0 => f64::from(v),
        _ => 70.0,
    };

    let mut total_ll = 0.0_f64;
    for cond in &pair.conds {
        if condition_is_removed(pair, cond) {
            continue;
        }
        let cond_stems: Vec<_> = pair
            .stems
            .iter()
            .filter(|s| s.cond_id == cond.cond_id)
            .collect();
        let ba = cond_stems
            .first()
            .map_or(80.0, |s| s.condition_ba.v.max(0.0));

        // 1. Growth sub-model (`LatentEndpointEiv`): full live-to-live roster; NEVER drops D1 <= D0!
        let mut growth_ll = 0.0_f64;
        for stem in &cond_stems {
            if stem.status != FiaTreeStatus::Survivor {
                continue;
            }
            let (Some(prev), Known::Is(curr)) = (&stem.prev_dbh, &stem.dbh) else {
                continue;
            };
            let d0 = prev.v.max(0.1);
            let d1_obs = curr.v;
            let mu_ln_dds = member.growth_beta[0]
                + member.growth_beta[1] * det::ln(d0)
                + member.growth_beta[2] * (ba / 100.0)
                + member.growth_beta[3] * (si_ft / 70.0)
                + det::ln(remper / 5.0);
            let half_h = member.rounding_in * 0.5;
            let mut prob = 0.0_f64;
            for (&z, &w) in GH5_Z.iter().zip(GH5_W.iter()) {
                let dds = det::exp(mu_ln_dds + member.growth_sigma_zeta * z);
                let d1_star = (d0 * d0 + dds).sqrt();
                let p_i = score_endpoint_interval(&EndpointScoreSpec {
                    obs_in: d1_obs,
                    half_rounding_in: half_h,
                    latent_in: d1_star,
                    meas_sd_in: member.meas_sd_in,
                })?;
                prob += w * p_i;
            }
            growth_ll += det::ln(prob.max(1e-300));
        }

        // 2. Mortality sub-model (cloglog with offset ln(exposure), per-stem at_risk_y & censoring).
        let mut mort_ll = 0.0_f64;
        for stem in &cond_stems {
            if !matches!(stem.status, FiaTreeStatus::Survivor | FiaTreeStatus::Dead) {
                continue;
            }
            let Some(prev) = &stem.prev_dbh else {
                continue;
            };
            let d0 = prev.v.max(0.1);
            let eta = member.mort_beta[0]
                + member.mort_beta[1] * det::ln(d0)
                + member.mort_beta[2] * (ba / 100.0);
            let contrib = stem_likelihood_contribution(&StemContributionSpec {
                linear_pred: eta,
                at_risk_lo_y: stem.at_risk_y.lo().as_f64(),
                at_risk_hi_y: stem.at_risk_y.hi().as_f64(),
                censoring: stem.censoring,
            })?;
            if let Some(p) = contrib {
                mort_ll += det::ln(p.max(1e-300));
            }
        }

        // 3. Ingrowth sub-model (Poisson count per plot-condition with offset ln(remper_y * condprop)).
        let ingrowth_count = cond_stems
            .iter()
            .filter(|s| s.status == FiaTreeStatus::Ingrowth)
            .count();
        let exposure = (remper * cond.condprop.as_f64()).max(1e-9);
        let ln_lambda =
            member.ingrowth_beta0 + member.ingrowth_beta1 * (ba / 100.0) + det::ln(exposure);
        let lambda = det::exp(ln_lambda);
        let ingrowth_ll =
            (ingrowth_count as f64) * ln_lambda - lambda - log_factorial(ingrowth_count);

        total_ll += growth_ll + mort_ll + ingrowth_ll;
    }

    if !total_ll.is_finite() {
        return Err(r218("growth.inventory.fia_pair.nonfinite_ll"));
    }
    Ok(total_ll)
}

/// Evaluate common support across `members` and `pairs` (`B3D-WP-05b-21`).
///
/// Returns `(common_pair_indices, drop_counts, member_common_loglik_sums)`.
/// Every member's `Σℓ_m` is summed ONLY over the common pair indices.
pub fn common_support(
    members: &[FiaPairMemberSpec],
    pairs: &[&FiaPairRow],
    crosswalk: &EcoCrosswalk,
) -> Result<(Vec<usize>, DropCounts, Vec<f64>), Refusal> {
    let mut drops = DropCounts::new();
    let mut common_indices = Vec::new();
    let mut sums = vec![0.0_f64; members.len()];

    for (pair_idx, pair) in pairs.iter().enumerate() {
        let Some(first_cond) = pair.conds.first() else {
            continue;
        };
        // Skip pairs where every plot-condition was excluded for removal/cutting.
        if pair.conds.iter().all(|c| condition_is_removed(pair, c)) {
            continue;
        }
        let site_draw = build_pair_site_draw(pair, first_cond, crosswalk);
        let mut row_scores = Vec::with_capacity(members.len());
        let mut all_scored = true;
        for m in members {
            match fia_pair_loglik(m, pair, &site_draw) {
                Ok(ll) => row_scores.push(ll),
                Err(e) if e.code() == REF_700 => {
                    drops.record(m.member.clone(), DropReason::UnknownEcoUnit);
                    all_scored = false;
                }
                Err(e) => return Err(e),
            }
        }
        if all_scored {
            common_indices.push(pair_idx);
            for (sum, ll) in sums.iter_mut().zip(row_scores) {
                *sum += ll;
            }
        }
    }

    Ok((common_indices, drops, sums))
}

/// Typed inputs for [`family_weights`] (zero bare `f64` parameters in K1 API).
#[derive(Clone, Copy, Debug)]
pub struct FamilyWeightInput<'a> {
    pub priors: &'a [f64],
    pub sum_logliks: &'a [f64],
}

/// Log-sum-exp posterior family weights `w_m ∝ prior_m * exp(Σℓ_m)` (§14.1, `BD-846`).
///
/// Shift-invariant and numerically stable even at extreme magnitudes (`Σℓ = (-10⁴, -10⁴ - 2)`).
pub fn family_weights(input: &FamilyWeightInput<'_>) -> Result<Vec<f64>, Refusal> {
    let FamilyWeightInput {
        priors,
        sum_logliks,
    } = *input;
    if priors.is_empty() || priors.len() != sum_logliks.len() {
        return Err(r218("growth.inventory.fia_pair.weights_len"));
    }
    let mut max_ll = f64::NEG_INFINITY;
    for (&p, &ll) in priors.iter().zip(sum_logliks.iter()) {
        if !p.is_finite() || p < 0.0 || !ll.is_finite() {
            return Err(r218("growth.inventory.fia_pair.weights_input"));
        }
        if p > 0.0 && ll > max_ll {
            max_ll = ll;
        }
    }
    if !max_ll.is_finite() {
        return Err(r218("growth.inventory.fia_pair.zero_prior"));
    }
    let mut unnorm = Vec::with_capacity(priors.len());
    let mut z = 0.0_f64;
    for (&p, &ll) in priors.iter().zip(sum_logliks.iter()) {
        let term = if p > 0.0 { p * det::exp(ll - max_ll) } else { 0.0 };
        unnorm.push(term);
        z += term;
    }
    if !z.is_finite() || z <= 0.0 {
        return Err(r218("growth.inventory.fia_pair.zero_normalizer"));
    }
    Ok(unnorm.into_iter().map(|t| t / z).collect())
}

/// Typed inputs for [`mixture_interval`] (zero bare `f64` parameters in K1 API).
#[derive(Clone, Copy, Debug)]
pub struct GaussianMixtureInput<'a> {
    pub weights: &'a [f64],
    pub means: &'a [f64],
    pub sds: &'a [f64],
}

/// Analytic 10th–90th percentile of the Gaussian mixture `F(x) = Σ_m w_m · Φ((x - μ_m) / s_m)`,
/// bisected for 200 iterations on `[min μ - 10 · max s, max μ + 10 · max s]` (§14.1, `BD-846`,
/// `r9_P3A_checks.py`). Never uses 64 sampled draws.
pub fn mixture_interval(input: &GaussianMixtureInput<'_>) -> Result<(f64, f64), Refusal> {
    let GaussianMixtureInput { weights, means, sds } = *input;
    if weights.is_empty() || weights.len() != means.len() || weights.len() != sds.len() {
        return Err(r218("growth.inventory.fia_pair.mixture_len"));
    }
    let mut min_mu = f64::INFINITY;
    let mut max_mu = f64::NEG_INFINITY;
    let mut max_s = 0.0_f64;
    let mut w_sum = 0.0_f64;
    for ((&w, &mu), &s) in weights.iter().zip(means.iter()).zip(sds.iter()) {
        if !w.is_finite() || w < 0.0 || !mu.is_finite() || !s.is_finite() || s <= 0.0 {
            return Err(r218("growth.inventory.fia_pair.mixture_input"));
        }
        if w > 0.0 {
            min_mu = min_mu.min(mu);
            max_mu = max_mu.max(mu);
            max_s = max_s.max(s);
            w_sum += w;
        }
    }
    if !w_sum.is_finite() || w_sum <= 0.0 {
        return Err(r218("growth.inventory.fia_pair.mixture_zero_weight"));
    }

    let lo_init = min_mu - 10.0 * max_s;
    let hi_init = max_mu + 10.0 * max_s;
    let cdf = |x: f64| -> f64 {
        let mut acc = 0.0_f64;
        for ((&w, &mu), &s) in weights.iter().zip(means.iter()).zip(sds.iter()) {
            if w > 0.0 {
                let z = ((x - mu) / s) * std::f64::consts::FRAC_1_SQRT_2;
                acc += w * 0.5 * det::erfc(-z);
            }
        }
        acc / w_sum
    };
    let bisect = |target: f64| -> f64 {
        let mut lo = lo_init;
        let mut hi = hi_init;
        for _ in 0..MIXTURE_BISECT_ITERS {
            let mid = 0.5 * (lo + hi);
            if cdf(mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };

    Ok((bisect(0.10), bisect(0.90)))
}

/// Calibration record emitted by the FIA-pair operator (`EvidenceClass::ModelledCalibrated`,
/// `BD-846`, `B3D-WP-05b-21`).
#[derive(Clone, Debug, PartialEq)]
pub struct FiaPairCalibrationRecord {
    pub evidence_class: EvidenceClass,
    pub corpus_snapshot_sha256: Sha256,
    pub k_m_digests: Vec<(MemberId, Digest32)>,
    pub holdout_lineage_exclusions: usize,
    pub removed_condition_exclusions: usize,
    pub common_support_pairs: usize,
    pub drop_counts: DropCounts,
    pub counties: Vec<Fips>,
    pub p8_bytes: Vec<u8>,
    pub digest: Digest32,
}

/// Full output of [`evaluate_fia_pair_posterior`].
#[derive(Clone, Debug, PartialEq)]
pub struct FiaPairPosteriorResult {
    pub members: Vec<MemberId>,
    pub sum_logliks: Vec<f64>,
    pub weights: Vec<f64>,
    pub untreated_axes_at_prior: Vec<String>,
    pub calibration: FiaPairCalibrationRecord,
}

/// Evaluate the §14.1 FIA-pair population likelihood operator over `corpus` on county support.
///
/// - When `enforce_holdout_manifest` is `Some(manifest)`, calls `BD-167`'s
///   [`check_holdout_lineage`] BEFORE any likelihood is computed, refusing `FFOREST-REF-717`
///   (exit 3) if ANY training pair's lineage meets the holdout manifest (`B3D-WP-05a-41`).
/// - When `excluded_holdout_lineages` is non-empty (audit/filtering path when manifest refusal
///   was not requested), excludes and counts matching lineages so weights match the corpus
///   without them (`fia_pair_holdout_lineage_excluded`).
/// - Always excludes and counts plot-conditions with a `Removed` stem or `trtcd` containing `10`.
/// - Sorts pairs canonically by `pair.id` so weights are bit-identical under any pair permutation.
pub fn evaluate_fia_pair_posterior(
    corpus: &FiaPairCorpus,
    enforce_holdout_manifest: Option<&FiaHoldoutManifest>,
    excluded_holdout_lineages: &BTreeSet<Digest32>,
    members: &[FiaPairMemberSpec],
    untreated_axes_without_evidence: &[String],
    crosswalk: &EcoCrosswalk,
) -> Result<FiaPairPosteriorResult, Refusal> {
    if let Some(manifest) = enforce_holdout_manifest {
        check_holdout_lineage(corpus, manifest)?;
    }

    // Canonical sort by pair.id guarantees permutation invariance (fixed-order accumulation).
    let mut sorted_pairs: Vec<&FiaPairRow> = corpus.pairs.iter().collect();
    sorted_pairs.sort_by_key(|p| p.id.0);

    let mut holdout_exclusions = 0usize;
    let mut removed_cond_exclusions = 0usize;
    let mut eligible_pairs: Vec<&FiaPairRow> = Vec::new();
    let mut counties = BTreeSet::new();

    for pair in sorted_pairs {
        if excluded_holdout_lineages.contains(&pair.lineage) {
            holdout_exclusions += 1;
            continue;
        }
        for cond in &pair.conds {
            if condition_is_removed(pair, cond) {
                removed_cond_exclusions += 1;
            }
        }
        eligible_pairs.push(pair);
    }

    let (common_idx, drop_counts, sum_lls) = common_support(members, &eligible_pairs, crosswalk)?;
    for &idx in &common_idx {
        counties.insert(eligible_pairs[idx].county);
    }

    let priors: Vec<f64> = members.iter().map(|m| m.prior.as_f64()).collect();
    let weights = if common_idx.is_empty() {
        priors.clone()
    } else {
        family_weights(&FamilyWeightInput {
            priors: &priors,
            sum_logliks: &sum_lls,
        })?
    };

    let k_m_digests: Vec<(MemberId, Digest32)> = members
        .iter()
        .map(|m| (m.member.clone(), m.k_m_digest))
        .collect();
    let drop_val = Value::Array(
        drop_counts
            .entries()
            .iter()
            .map(|((m, r), &c)| {
                obj([
                    ("count", Value::Int(c as i128)),
                    ("member", Value::str(m.as_str())),
                    ("reason", Value::str(r.as_str())),
                ])
            })
            .collect(),
    );
    let km_val = Value::Array(
        k_m_digests
            .iter()
            .map(|(m, d)| obj([("digest", d.to_value()), ("member", Value::str(m.as_str()))]))
            .collect(),
    );
    let cal_val = obj([
        ("common_support_pairs", Value::Int(common_idx.len() as i128)),
        ("corpus_snapshot_sha256", corpus.snapshot_sha256.to_value()),
        ("drop_counts", drop_val),
        ("evidence_class", Value::str("ModelledCalibrated")),
        (
            "holdout_lineage_exclusions",
            Value::Int(holdout_exclusions as i128),
        ),
        ("k_m_digests", km_val),
        (
            "removed_condition_exclusions",
            Value::Int(removed_cond_exclusions as i128),
        ),
    ]);
    let p8_bytes =
        canonical::encode(&cal_val).map_err(|_| r218("growth.inventory.fia_pair.cal_p8"))?;
    let digest = Digest32::derive("FMT-BELIEF-1/fia-pair-cal", &p8_bytes);

    Ok(FiaPairPosteriorResult {
        members: members.iter().map(|m| m.member.clone()).collect(),
        sum_logliks: sum_lls,
        weights,
        untreated_axes_at_prior: untreated_axes_without_evidence.to_vec(),
        calibration: FiaPairCalibrationRecord {
            evidence_class: EvidenceClass::ModelledCalibrated,
            corpus_snapshot_sha256: corpus.snapshot_sha256,
            k_m_digests,
            holdout_lineage_exclusions: holdout_exclusions,
            removed_condition_exclusions: removed_cond_exclusions,
            common_support_pairs: common_idx.len(),
            drop_counts,
            counties: counties.into_iter().collect(),
            p8_bytes,
            digest,
        },
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use fforest_core::data_contract::{
        CauseProtocol, CensoringRecord, DbhProtocol, EcoUnitCode, EvalType, FIA_UNIT_FEET,
        FIA_UNIT_INCHES, FIA_UNIT_MM_PER_YEAR, FIA_UNIT_SQFT_PER_ACRE, FIA_UNIT_TREES_PER_ACRE,
        FiaEpochEntry, FiaPairTree, FiaSnapshotRef, SpeciesCode, StateCode,
        StemMeasurementProtocol,
    };
    use fforest_core::ids::SourceId;
    use fforest_core::refusal::REF_717;
    use fforest_core::time::ForestTime;
    use fforest_core::units::{BasisSet, Interval, QtyValue};

    fn qty(v: f64, unit: fforest_core::units::MeasUnit) -> QtyValue {
        QtyValue {
            v,
            unit,
            bases: BasisSet::new(),
        }
    }

    fn sample_crosswalk() -> EcoCrosswalk {
        let toml = concat!(
            "[[row]]\n",
            "symbol = \"232Fb\"\n",
            "fvs_sn = \"232\"\n",
            "source = \"sn/dgf.f:1039-1050@5315d09e\"\n",
            "admitted = true\n",
            "evidence = \"growth-lead 2026-12-01T00:00:00Z\"\n",
            "[[row]]\n",
            "symbol = \"231Aa\"\n",
            "fvs_sn = \"231\"\n",
            "source = \"sn/dgf.f:1051-1060@5315d09e\"\n",
            "admitted = false\n",
            "evidence = \"\"\n",
        );
        EcoCrosswalk::parse(toml.as_bytes()).expect("crosswalk")
    }

    fn sample_protocol() -> StemMeasurementProtocol {
        StemMeasurementProtocol {
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            uphill_leaning_rule: "fia-v9".to_owned(),
            bark_basis: "outside_bark".to_owned(),
            age_ref: "bh".to_owned(),
            measured: true,
        }
    }

    fn survivor_stem(cond_id: u8, d0: f64, d1: f64) -> FiaPairTree {
        FiaPairTree {
            species: SpeciesCode(131),
            cond_id,
            prev_dbh: Some(qty(d0, FIA_UNIT_INCHES)),
            dbh: Known::Is(qty(d1, FIA_UNIT_INCHES)),
            prev_ht: Known::Is(qty(50.0, FIA_UNIT_FEET)),
            ht: Known::Is(qty(55.0, FIA_UNIT_FEET)),
            prev_cr_pct: Known::Is(40),
            tpa: qty(6.018046, FIA_UNIT_TREES_PER_ACRE),
            condition_ba: qty(90.0, FIA_UNIT_SQFT_PER_ACRE),
            status: FiaTreeStatus::Survivor,
            at_risk_y: Interval::new(Ratio::ZERO, Ratio::new(5, 1).expect("5")).expect("iv"),
            censoring: CensoringRecord::Uncensored,
            cause: CauseProtocol {
                cause_code: Known::Unknown(UnknownWhy::Unrecorded),
                status_edition: "fia-v9".to_owned(),
            },
            meas_protocol: sample_protocol(),
        }
    }

    fn removed_stem(cond_id: u8) -> FiaPairTree {
        let mut s = survivor_stem(cond_id, 10.0, 10.5);
        s.status = FiaTreeStatus::Removed;
        s.censoring = CensoringRecord::UntimedRemoval;
        s
    }

    fn make_pair(
        id_byte: u8,
        lineage_byte: u8,
        eco: Known<EcoUnitCode>,
        trtcd: [u8; 3],
        stems: Vec<FiaPairTree>,
    ) -> FiaPairRow {
        FiaPairRow {
            id: Digest32([id_byte; 32]),
            lineage: Digest32([lineage_byte; 32]),
            county: Fips::new("13121").expect("fips"),
            prev_meas_year: 2016,
            meas_year: 2021,
            remper_y: Ratio::new(5, 1).expect("5"),
            water_mm_y: Known::Is(qty(1200.0, FIA_UNIT_MM_PER_YEAR)),
            site: Known::Unknown(UnknownWhy::NoEvidence),
            eco_unit: eco,
            conds: vec![FiaPairCond {
                cond_id: 1,
                condprop: Ratio::ONE,
                slope_pct: Known::Is(5),
                aspect_deg: Known::Is(180),
                si_ft: Known::Is(qty(70.0, FIA_UNIT_FEET)),
                stdage_y: Known::Is(25),
                siteclcd: Known::Is(3),
                fortypcd: 161,
                stdorgcd: 1,
                trtcd,
                site_trees: vec![],
            }],
            stems,
        }
    }

    fn make_corpus_and_manifest(
        pairs: Vec<FiaPairRow>,
        holdout_lineages: &[u8],
    ) -> (FiaPairCorpus, FiaHoldoutManifest) {
        let snap = FiaSnapshotRef {
            state: StateCode::new("GA").expect("GA"),
            source: SourceId::new("fia").expect("src"),
            release: "2026-01".to_owned(),
            content_sha256: Sha256([0x33; 32]),
        };
        let as_of = ForestTime::from_micros(1_767_225_600_000_000);
        let entries: Vec<FiaEpochEntry> = holdout_lineages
            .iter()
            .enumerate()
            .map(|(i, &lb)| FiaEpochEntry {
                id: Digest32([0xE0 + i as u8; 32]),
                lineage: Digest32([lb; 32]),
                county: Fips::new("13121").expect("fips"),
                prev_meas_year: 2016,
                meas_year: 2021,
                water_mm_y: Known::Is(qty(1200.0, FIA_UNIT_MM_PER_YEAR)),
            })
            .collect();
        let manifest = FiaHoldoutManifest::new(
            vec![snap.clone()],
            as_of,
            "nsvb-2024".to_owned(),
            vec![(StateCode::new("GA").expect("GA"), EvalType::ExpGrow, 132103)],
            entries,
        )
        .expect("manifest");
        let corpus = FiaPairCorpus::new(
            vec![snap],
            as_of,
            "nsvb-2024".to_owned(),
            vec![(StateCode::new("GA").expect("GA"), EvalType::ExpGrow, 132103)],
            manifest.manifest_digest,
            pairs,
        )
        .expect("corpus");
        (corpus, manifest)
    }

    fn two_members() -> Vec<FiaPairMemberSpec> {
        let half = Ratio::new(1, 2).expect("1/2");
        vec![
            FiaPairMemberSpec::default_mfia(half, Digest32([0xA1; 32])),
            FiaPairMemberSpec::default_mfvs_sn(half, Digest32([0xA2; 32])),
        ]
    }

    #[test]
    fn fia_pair_weights_logsumexp() {
        let w = family_weights(&FamilyWeightInput {
            priors: &[0.5, 0.5],
            sum_logliks: &[-10.0, -12.0],
        })
        .expect("weights");
        assert!((w[0] - 0.880_797_077_977_882_3).abs() < 1e-6);
        assert!((w[1] - 0.119_202_922_022_117_55).abs() < 1e-6);

        // Stress case: Σℓ = (-10^4, -10^4 - 2) gives identical weights!
        let w_stress = family_weights(&FamilyWeightInput {
            priors: &[0.5, 0.5],
            sum_logliks: &[-10_000.0, -10_002.0],
        })
        .expect("stress");
        assert!((w_stress[0] - w[0]).abs() < 1e-12);
        assert!((w_stress[1] - w[1]).abs() < 1e-12);
    }

    #[test]
    fn fia_pair_mixture_interval() {
        let w = family_weights(&FamilyWeightInput {
            priors: &[0.5, 0.5],
            sum_logliks: &[-10.0, -12.0],
        })
        .expect("w");
        let (q10, q90) = mixture_interval(&GaussianMixtureInput {
            weights: &w,
            means: &[0.0, 2.0],
            sds: &[1.0, 1.0],
        })
        .expect("interval");
        assert!((q10 - (-1.2084)).abs() < 5e-5, "q10={q10}");
        assert!((q90 - 1.8060).abs() < 5e-5, "q90={q90}");

        // Single-component N(0, 1) control has q90 = 1.2816.
        let (_, q90_std) = mixture_interval(&GaussianMixtureInput {
            weights: &[1.0],
            means: &[0.0],
            sds: &[1.0],
        })
        .expect("std");
        assert!((q90_std - 1.28155).abs() < 1e-4, "q90_std={q90_std}");
    }

    #[test]
    fn fia_pair_holdout_lineage_excluded() {
        let cw = sample_crosswalk();
        let members = two_members();
        let eco = Known::Is(EcoUnitCode("232Fb".to_owned()));
        let p1 = make_pair(1, 0x11, eco.clone(), [0, 0, 0], vec![survivor_stem(1, 10.0, 11.2)]);
        let p_hold = make_pair(2, 0x99, eco, [0, 0, 0], vec![survivor_stem(1, 8.0, 9.8)]);

        let (c_clean, _) = make_corpus_and_manifest(vec![p1.clone()], &[]);
        let (c_with_hold, _) = make_corpus_and_manifest(vec![p1, p_hold], &[]);

        let mut excl = BTreeSet::new();
        excl.insert(Digest32([0x99; 32]));
        let r_clean = evaluate_fia_pair_posterior(&c_clean, None, &BTreeSet::new(), &members, &[], &cw)
            .expect("clean");
        let r_excl = evaluate_fia_pair_posterior(&c_with_hold, None, &excl, &members, &[], &cw)
            .expect("excl");

        assert_eq!(r_clean.weights, r_excl.weights);
        assert_eq!(r_excl.calibration.holdout_lineage_exclusions, 1);
    }

    #[test]
    fn fia_pair_removed_condition_excluded() {
        let cw = sample_crosswalk();
        let members = two_members();
        let eco = Known::Is(EcoUnitCode("232Fb".to_owned()));
        let p_ok = make_pair(1, 0x11, eco.clone(), [0, 0, 0], vec![survivor_stem(1, 10.0, 11.2)]);
        let p_rem = make_pair(
            2,
            0x12,
            eco.clone(),
            [0, 0, 0],
            vec![survivor_stem(1, 10.0, 11.0), removed_stem(1)],
        );
        let p_trt10 = make_pair(
            3,
            0x13,
            eco,
            [10, 0, 0],
            vec![survivor_stem(1, 10.0, 11.5)],
        );

        let (c_ok, _) = make_corpus_and_manifest(vec![p_ok.clone()], &[]);
        let (c_all, _) = make_corpus_and_manifest(vec![p_ok, p_rem, p_trt10], &[]);

        let r_ok = evaluate_fia_pair_posterior(&c_ok, None, &BTreeSet::new(), &members, &[], &cw)
            .expect("ok");
        let r_all = evaluate_fia_pair_posterior(&c_all, None, &BTreeSet::new(), &members, &[], &cw)
            .expect("all");

        assert_eq!(r_ok.weights, r_all.weights);
        assert_eq!(r_all.calibration.removed_condition_exclusions, 2);
    }

    #[test]
    fn fia_pair_untreated_axes_listed() {
        let cw = sample_crosswalk();
        let members = two_members();
        let eco = Known::Is(EcoUnitCode("232Fb".to_owned()));
        let p = make_pair(1, 0x11, eco, [0, 0, 0], vec![survivor_stem(1, 10.0, 11.2)]);
        let (corpus, _) = make_corpus_and_manifest(vec![p], &[]);
        let untreated = vec!["height-allometry".to_owned(), "thinning-response".to_owned()];

        let res =
            evaluate_fia_pair_posterior(&corpus, None, &BTreeSet::new(), &members, &untreated, &cw)
                .expect("res");
        assert_eq!(res.untreated_axes_at_prior, untreated);
        assert_eq!(res.calibration.evidence_class, EvidenceClass::ModelledCalibrated);
    }

    #[test]
    fn fia_pair_nonpositive_increment_kept() {
        let cw = sample_crosswalk();
        let members = two_members();
        let eco = Known::Is(EcoUnitCode("232Fb".to_owned()));
        // D1 = 9.9 <= D0 = 10.0 (nonpositive increment): MUST be kept and yield finite LL!
        let p_neg = make_pair(1, 0x11, eco, [0, 0, 0], vec![survivor_stem(1, 10.0, 9.9)]);
        let sd = build_pair_site_draw(&p_neg, &p_neg.conds[0], &cw);
        let ll = fia_pair_loglik(&members[0], &p_neg, &sd).expect("finite LL");
        assert!(ll.is_finite());
        assert!(ll < 0.0);
    }

    #[test]
    fn fia_pair_common_support() {
        let cw = sample_crosswalk();
        let members = two_members();
        let p_both = make_pair(
            1,
            0x11,
            Known::Is(EcoUnitCode("232Fb".to_owned())),
            [0, 0, 0],
            vec![survivor_stem(1, 10.0, 11.2)],
        );
        let p_unk = make_pair(
            2,
            0x12,
            Known::Unknown(UnknownWhy::NoEvidence),
            [0, 0, 0],
            vec![survivor_stem(1, 9.0, 10.3)],
        );

        let (c1, _) = make_corpus_and_manifest(vec![p_both.clone()], &[]);
        let (c2, _) = make_corpus_and_manifest(vec![p_both, p_unk], &[]);

        let r1 = evaluate_fia_pair_posterior(&c1, None, &BTreeSet::new(), &members, &[], &cw)
            .expect("r1");
        let r2 = evaluate_fia_pair_posterior(&c2, None, &BTreeSet::new(), &members, &[], &cw)
            .expect("r2");

        assert_eq!(r1.weights, r2.weights);
        assert_eq!(r1.sum_logliks, r2.sum_logliks);
        assert_eq!(
            r2.calibration
                .drop_counts
                .get(&MemberId::new("m-fvs-sn").expect("m"), DropReason::UnknownEcoUnit),
            1
        );
        assert_eq!(
            r2.calibration
                .drop_counts
                .get(&MemberId::new("m-fia").expect("m"), DropReason::UnknownEcoUnit),
            0
        );
    }

    #[test]
    fn fia_pair_eco_crosswalk_unknown_700() {
        let cw = sample_crosswalk();
        let members = two_members();
        // Symbol "999Zz" has no OPEN-LB-6 crosswalk row -> Unknown(NoCrosswalkRow).
        let p = make_pair(
            5,
            0x55,
            Known::Is(EcoUnitCode("999Zz".to_owned())),
            [0, 0, 0],
            vec![survivor_stem(1, 10.0, 11.0)],
        );
        let sd = build_pair_site_draw(&p, &p.conds[0], &cw);
        assert_eq!(sd.fvs_sn_eco_unit, Known::Unknown(UnknownWhy::NoCrosswalkRow));

        // M-FIA still scores it on subsection code.
        let ll_mfia = fia_pair_loglik(&members[0], &p, &sd).expect("M-FIA scores it");
        assert!(ll_mfia.is_finite());

        // M-FVS-SN refuses 700.
        let err = fia_pair_loglik(&members[1], &p, &sd).expect_err("M-FVS-SN refuses 700");
        assert_eq!(err.code(), REF_700);
    }

    #[test]
    fn fia_pair_fills_fvs_sn_eco_unit() {
        let cw = sample_crosswalk();
        let members = two_members();

        // Admitted row "232Fb" -> SiteDraw.fvs_sn_eco_unit == Is("232").
        let p_ok = make_pair(
            1,
            0x11,
            Known::Is(EcoUnitCode("232Fb".to_owned())),
            [0, 0, 0],
            vec![survivor_stem(1, 10.0, 11.1)],
        );
        let sd_ok = build_pair_site_draw(&p_ok, &p_ok.conds[0], &cw);
        assert_eq!(
            sd_ok.fvs_sn_eco_unit,
            cw.fvs_sn(&EcoUnitCode("232Fb".to_owned()))
        );
        assert!(fia_pair_loglik(&members[1], &p_ok, &sd_ok).is_ok());

        // Unadmitted row "231Aa" (`admitted = false`) -> Unknown(NoCrosswalkRow) -> 700 + counted!
        let p_unadm = make_pair(
            2,
            0x12,
            Known::Is(EcoUnitCode("231Aa".to_owned())),
            [0, 0, 0],
            vec![survivor_stem(1, 10.0, 11.1)],
        );
        let sd_unadm = build_pair_site_draw(&p_unadm, &p_unadm.conds[0], &cw);
        assert_eq!(
            sd_unadm.fvs_sn_eco_unit,
            Known::Unknown(UnknownWhy::NoCrosswalkRow)
        );
        assert_eq!(
            fia_pair_loglik(&members[1], &p_unadm, &sd_unadm)
                .unwrap_err()
                .code(),
            REF_700
        );
    }

    #[test]
    fn fia_pair_holdout_lineage_refused_717() {
        let cw = sample_crosswalk();
        let members = two_members();
        let p = make_pair(
            1,
            0x77,
            Known::Is(EcoUnitCode("232Fb".to_owned())),
            [0, 0, 0],
            vec![survivor_stem(1, 10.0, 11.1)],
        );
        let (corpus, manifest) = make_corpus_and_manifest(vec![p], &[0x77]);

        let err = evaluate_fia_pair_posterior(
            &corpus,
            Some(&manifest),
            &BTreeSet::new(),
            &members,
            &[],
            &cw,
        )
        .expect_err("holdout lineage in training must refuse 717");
        assert_eq!(err.code(), REF_717);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn prop_permutation_invariant_weights() {
        let cw = sample_crosswalk();
        let members = two_members();
        let eco = Known::Is(EcoUnitCode("232Fb".to_owned()));
        let pairs = vec![
            make_pair(1, 0x11, eco.clone(), [0, 0, 0], vec![survivor_stem(1, 8.0, 9.2)]),
            make_pair(2, 0x12, eco.clone(), [0, 0, 0], vec![survivor_stem(1, 10.0, 10.9)]),
            make_pair(3, 0x13, eco, [0, 0, 0], vec![survivor_stem(1, 12.0, 13.1)]),
        ];
        let mut rev = pairs.clone();
        rev.reverse();
        let (c1, _) = make_corpus_and_manifest(pairs, &[]);
        let (c2, _) = make_corpus_and_manifest(rev, &[]);
        let r1 = evaluate_fia_pair_posterior(&c1, None, &BTreeSet::new(), &members, &[], &cw)
            .expect("r1");
        let r2 = evaluate_fia_pair_posterior(&c2, None, &BTreeSet::new(), &members, &[], &cw)
            .expect("r2");
        for (a, b) in r1.weights.iter().zip(r2.weights.iter()) {
            assert_eq!(a.to_bits(), b.to_bits());
        }
    }

    #[test]
    fn prop_constant_shift_invariant_weights() {
        let base = family_weights(&FamilyWeightInput {
            priors: &[0.3, 0.7],
            sum_logliks: &[-15.2, -16.8],
        })
        .expect("base");
        for shift in [-10_000.0, -50.0, 0.0, 50.0, 10_000.0] {
            let shifted = family_weights(&FamilyWeightInput {
                priors: &[0.3, 0.7],
                sum_logliks: &[-15.2 + shift, -16.8 + shift],
            })
            .expect("shift");
            assert!((base[0] - shifted[0]).abs() < 1e-12);
            assert!((base[1] - shifted[1]).abs() < 1e-12);
        }
    }

    #[test]
    fn prop_mixture_interval_ordered_in_bracket() {
        for i in 1..=20u32 {
            let w0 = f64::from(i) / 21.0;
            let w1 = 1.0 - w0;
            let mu0 = -2.0 + 0.3 * f64::from(i);
            let mu1 = mu0 + 1.5;
            let s0 = 0.5 + 0.1 * f64::from(i % 5);
            let s1 = 0.7 + 0.1 * f64::from((i + 2) % 5);
            let lo_b = mu0.min(mu1) - 10.0 * s0.max(s1);
            let hi_b = mu0.max(mu1) + 10.0 * s0.max(s1);
            let (q10, q90) = mixture_interval(&GaussianMixtureInput {
                weights: &[w0, w1],
                means: &[mu0, mu1],
                sds: &[s0, s1],
            })
            .expect("iv");
            assert!(q10 < q90);
            assert!(q10 > lo_b && q90 < hi_b);
        }
    }
}
