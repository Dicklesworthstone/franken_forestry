//! §14.4 held-out growth skill-test machinery (`BD-172`, `ADR-GROW-09`, `INV-GROW-14`,
//! `B3D-WP-05b-01`..`-05`, `B3D-WP-05a-52`, `B3D-WP-05a-116`, `B3D-LEAD-12`, `B3D-LEAD-13b`).
//!
//! Pure `BitwisePortable` K1 kernel: zero I/O, zero clocks, zero K4 `fforest-verify` imports
//! (`FFOREST-REF-524`), zero `HashMap`/`HashSet` iteration, and zero bare-float `pub fn`
//! parameters. Implements:
//! - [`inflate_member`]: residual SD `σ̂_m` and bisected `k_m` hitting 80% central Normal coverage
//!   on training pairs while blocking every `FiaHoldoutManifest` plot lineage.
//! - [`null_predict`] / [`NullModel`]: age-class (`⌊stdage_y / 5⌋`) × `siteclcd` × `stdorgcd`
//!   training-cut null with empty-cell fallback (`exact` → `pooled_origin` → `age_only`), fail-closed
//!   exclusion of `Unknown` `stdage_y` (never imputed, leaves panel for both bounds), and 80%
//!   training-coverage `k_null` bisection.
//! - [`select_single`]: frozen training-cut single-member selector (CRPS for SKILL-01, MAE for
//!   NULL-01, ties by ascending `ModelCandidateId`).
//! - [`pilot_sigma`] & [`format_open_grow_12_adr`]: pre-2015 (`meas_year <= 2014`) county relative
//!   reduction SD for `OPEN-GROW-12`.
//! - [`reform_candidate_id`]: four-input `ModelCandidateId` digest covering `(FormSpecHash,
//!   FitReceipt, inflation digest, FMT-FIAPAIR-1/lineage-set digest)` with `FFOREST-REF-717`
//!   refusal on any holdout-lineage overlap.
//! - [`skill_test`], [`diagnostics`], and [`require_preferred_family`]: equal-county-weight paired
//!   CRPS/MAE reductions with one-sided Student-t `C − 1` df, 4-test intersection-union max-p,
//!   step-down Holm at `α = 0.05`, diagnostic-only `ess_over_n`/`log_bf` (never read by
//!   `preferred`), and `FFOREST-REF-712` refusal on unsupported preferred-family claims.

use super::belief::{FamilyUpdate, ModelCandidateId, NullCellCounts, PairedBound, Score, SkillTest};
use super::contrast::{canon_f64, map_kernel_stop, ref_218};
use super::score::{
    NonNegativeScale, NonNegativeWeight, NormalLaw, ScalarValue, crps_normal, mae,
};
use crate::families::FluxAxis;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{FiaHoldoutManifest, FiaPairRow};
use fforest_core::ids::{CorpusId, Digest32, Fips, Sha256, SnapshotDigest};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_712, REF_717, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::units::{Known, Ratio};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

/// Domain separation label for `ModelCandidateId` (`B3D-WP-05a-52`, `B3D-WP-05a-116`).
pub const MODEL_CANDIDATE_ID_DOMAIN: &str = "ModelCandidateId";
/// Domain separation label for training lineage-set digests (`B3D-WP-05a-116`).
pub const LINEAGE_SET_DOMAIN: &str = "FMT-FIAPAIR-1/lineage-set";
/// Domain separation label for inflation factor digests (`B3D-WP-05a-52`).
pub const INFLATION_DIGEST_DOMAIN: &str = "FMT-BELIEF-1/inflation";
/// Domain separation label for `FormSpecHash` (`B3D-WP-05a-52`).
pub const FORM_SPEC_HASH_DOMAIN: &str = "FormSpecHash";

/// Standard Normal 90th percentile `Φ⁻¹(0.90)` for central 80% intervals `μ ± z_80 · σ`.
const Z_CENTRAL_80: f64 = 1.281_551_565_544_600_4;
/// Target empirical training coverage for `k_m` and `k_null` bisection (§14.1).
const TARGET_CENTRAL_COVERAGE: f64 = 0.80;
/// Maximum `meas_year` included in the `OPEN-GROW-12` pre-2015 pilot (`B3D-WP-05b-04`).
pub const PILOT_MAX_MEAS_YEAR: u16 = 2014;
/// Default Assumed pilot σ before the pre-2015 pilot runs (`OPEN-GROW-12`).
pub const DEFAULT_ASSUMED_PILOT_SIGMA: f64 = 0.4;

fn ref_712(locator: &str) -> Refusal {
    Refusal::at(REF_712, locator).expect("registered REF_712")
}

fn ref_717(locator: &str) -> Refusal {
    Refusal::at(REF_717, locator).expect("registered REF_717")
}

/// Content digest of a candidate model's functional form spec (`B3D-WP-05a-52`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FormSpecHash(pub Digest32);

/// One compiled FIA-pair observation record consumed by pure K1 skill machinery (`BD-172`).
#[derive(Clone, Debug, PartialEq)]
pub struct SkillPair {
    pub id: Digest32,
    pub lineage: Digest32,
    pub county: Fips,
    pub meas_year: u16,
    pub stdage_y: Known<u16>,
    pub siteclcd: Known<u8>,
    pub stdorgcd: u8,
    pub observed_growth: ScalarValue,
}

impl SkillPair {
    /// Extract a [`SkillPair`] from a compiled S0 [`FiaPairRow`] using its dominant condition
    /// (highest `condprop`, ties broken by ascending `cond_id`) and caller-computed observed
    /// 5-year net cubic growth (recomputed under the ADR-GROW-10 NVEL R8 resolver).
    #[allow(clippy::result_large_err)]
    pub fn from_fia_pair_row(
        row: &FiaPairRow,
        observed_growth: ScalarValue,
    ) -> Result<Self, Refusal> {
        let primary = row
            .conds
            .iter()
            .max_by(|a, b| {
                a.condprop
                    .cmp(&b.condprop)
                    .then_with(|| b.cond_id.cmp(&a.cond_id))
            })
            .ok_or_else(|| ref_218("growth.skill.pair_row_no_conditions"))?;
        Ok(Self {
            id: row.id,
            lineage: row.lineage,
            county: row.county,
            meas_year: row.meas_year,
            stdage_y: primary.stdage_y.clone(),
            siteclcd: primary.siteclcd.clone(),
            stdorgcd: primary.stdorgcd,
            observed_growth,
        })
    }

    /// 5-year previous-visit age class index `⌊stdage_y / 5⌋`, or `None` when `stdage_y` is
    /// `Known::Unknown` (`B3D-WP-05b-02`, `B3D-LEAD-12`).
    pub const fn age_class(&self) -> Option<u16> {
        match self.stdage_y {
            Known::Is(age) => Some(age / 5),
            Known::Unknown(_) => None,
        }
    }
}

/// Extract the full set of frozen holdout plot lineages from a [`FiaHoldoutManifest`].
pub fn holdout_lineages(manifest: &FiaHoldoutManifest) -> BTreeSet<Digest32> {
    manifest.entries.iter().map(|e| e.lineage).collect()
}

/// Refuse `FFOREST-REF-717` (`HoldoutLineageInTraining`, exit 3) if any training lineage meets the
/// frozen holdout lineage set (`B3D-WP-05a-41`, `B3D-WP-05a-116`).
#[allow(clippy::result_large_err)]
pub fn check_no_holdout_lineage(
    train_lineages: &[Digest32],
    holdout: &BTreeSet<Digest32>,
) -> Result<(), Refusal> {
    for lineage in train_lineages {
        if holdout.contains(lineage) {
            return Err(ref_717("growth.skill.holdout_lineage_in_training"));
        }
    }
    Ok(())
}

/// Compute `derive_key("FMT-FIAPAIR-1/lineage-set")` over the P-8 array of distinct training pair
/// `lineage` digests sorted strictly ascending by raw bytes (`B3D-WP-05a-116`).
#[allow(clippy::result_large_err)]
pub fn lineage_set_digest(train_lineages: &[Digest32]) -> Result<Digest32, Refusal> {
    let mut distinct: Vec<Digest32> = train_lineages.to_vec();
    distinct.sort_by_key(|a| a.0);
    distinct.dedup();
    let arr = Value::Array(distinct.iter().map(Canonical::to_value).collect());
    let bytes =
        canonical::encode(&arr).map_err(|_| ref_218("growth.skill.lineage_set_encode"))?;
    Ok(Digest32::derive(LINEAGE_SET_DOMAIN, &bytes))
}

/// Compute the P-8 inflation digest (`None` for provisional `BD-169` id, `Some(k_m)` once frozen;
/// `B3D-WP-05a-52`).
#[allow(clippy::result_large_err)]
pub fn inflation_digest(k_m: Option<NonNegativeScale>) -> Result<Digest32, Refusal> {
    let val = match k_m {
        None => Value::Null,
        Some(k) => canon_f64(k.get()).to_value(),
    };
    let bytes = canonical::encode(&val).map_err(|_| ref_218("growth.skill.inflation_encode"))?;
    Ok(Digest32::derive(INFLATION_DIGEST_DOMAIN, &bytes))
}

/// Form or re-form a [`ModelCandidateId`] over `(FormSpecHash, FitReceipt digest, inflation digest,
/// training lineage-set digest)` (`B3D-WP-05a-52`, `B3D-WP-05a-116`).
///
/// When `holdout_manifest` is supplied, refuses `FFOREST-REF-717` (`HoldoutLineageInTraining`,
/// exit 3) if any training lineage intersects the frozen holdout manifest.
#[allow(clippy::result_large_err)]
pub fn reform_candidate_id(
    form: FormSpecHash,
    fit_receipt: Digest32,
    k_m: Option<NonNegativeScale>,
    train_lineages: &[Digest32],
    holdout_manifest: Option<&FiaHoldoutManifest>,
) -> Result<ModelCandidateId, Refusal> {
    if let Some(manifest) = holdout_manifest {
        crate::fit::design::check_candidate_training_lineage(
            &train_lineages.iter().copied().collect(),
            manifest,
        )?;
    }
    let infl_digest = inflation_digest(k_m)?;
    let lset_digest = lineage_set_digest(train_lineages)?;
    let body = obj([
        ("fit_receipt", fit_receipt.to_value()),
        ("form", form.0.to_value()),
        ("inflation", infl_digest.to_value()),
        ("lineage_set", lset_digest.to_value()),
    ]);
    let bytes =
        canonical::encode(&body).map_err(|_| ref_218("growth.skill.candidate_id_encode"))?;
    Ok(ModelCandidateId(Digest32::derive(
        MODEL_CANDIDATE_ID_DOMAIN,
        &bytes,
    )))
}

/// Output of [`inflate_member`] (`§14.1`, `BD-172`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MemberInflation {
    pub residual_sd: NonNegativeScale,
    pub k_m: NonNegativeScale,
    pub training_pairs_used: u32,
    pub holdout_lineage_excluded: u32,
    pub achieved_coverage: f64,
}

impl MemberInflation {
    /// Inflated predictive SD `k_m · σ̂_m`.
    #[allow(clippy::result_large_err)]
    pub fn inflated_sd(self) -> Result<NonNegativeScale, Refusal> {
        NonNegativeScale::from_f64_checked(self.k_m.get() * self.residual_sd.get())
    }
}

/// Deterministic bisection of `k >= 0` such that `|err_i| <= Z_CENTRAL_80 * k * base_sd_i` covers
/// `TARGET_CENTRAL_COVERAGE` (80%) of `pairs` (within `<= 1` pair for finite `n`).
fn bisect_coverage_k(abs_standardized: &[f64]) -> (f64, f64) {
    let n = abs_standardized.len();
    debug_assert!(n > 0);
    let max_u = abs_standardized
        .iter()
        .copied()
        .fold(0.0_f64, f64::max);
    let mut lo = 0.0_f64;
    let mut hi = (max_u * 1.05).max(1.0);
    // Ensure upper bracket achieves >= target coverage.
    while coverage_fraction(abs_standardized, hi) < TARGET_CENTRAL_COVERAGE {
        hi *= 2.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if coverage_fraction(abs_standardized, mid) < TARGET_CENTRAL_COVERAGE {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let k = canon_f64(hi);
    let cov = canon_f64(coverage_fraction(abs_standardized, k));
    (k, cov)
}

fn coverage_fraction(abs_standardized: &[f64], k: f64) -> f64 {
    let covered = abs_standardized.iter().filter(|&&u| u <= k).count();
    (covered as f64) / (abs_standardized.len() as f64)
}

/// Compute `(σ̂_m, k_m)` for one untreated member on its training-cut predictions (`§14.1`,
/// `BD-172`).
///
/// Every pair whose `lineage` appears in `holdout_lineages` is excluded before computing `σ̂_m` and
/// bisecting `k_m` ("Block the entire plot lineage of a HOLDOUT-01 pair from fitting, feature
/// selection and inflation"). Callers supply out-of-fold county-blocked 5-fold predictions for
/// `M-FIA` and all-training-pair predictions for `M-FVS-SN`.
#[allow(clippy::result_large_err)]
pub fn inflate_member(
    train_pairs: &[SkillPair],
    predictions: &BTreeMap<Digest32, ScalarValue>,
    holdout: &BTreeSet<Digest32>,
) -> Result<MemberInflation, Refusal> {
    let mut residuals: Vec<f64> = Vec::new();
    let mut excluded: u32 = 0;

    // Sort by pair id bytes for deterministic floating-point summation independent of input order.
    let mut sorted_pairs: Vec<&SkillPair> = train_pairs.iter().collect();
    sorted_pairs.sort_by_key(|a| a.id.0);

    for pair in sorted_pairs {
        if holdout.contains(&pair.lineage) {
            excluded = excluded.saturating_add(1);
            continue;
        }
        let pred = predictions
            .get(&pair.id)
            .ok_or_else(|| ref_218("growth.skill.inflate_missing_prediction"))?;
        let r = pair.observed_growth.get() - pred.get();
        if !r.is_finite() {
            return Err(ref_218("growth.skill.inflate_nonfinite_residual"));
        }
        residuals.push(r);
    }

    if residuals.len() < 2 {
        return Err(ref_218("growth.skill.inflate_insufficient_pairs"));
    }

    // Residual SD around 0 (prediction error RMSE with n-1 df): sqrt(sum(r_i^2) / (n - 1)).
    let n = residuals.len();
    let mut ss = 0.0_f64;
    for &r in &residuals {
        ss += r * r;
    }
    let sigma_hat = det::sqrt(ss / ((n - 1) as f64));
    if !sigma_hat.is_finite() || sigma_hat <= 0.0 {
        return Err(ref_218("growth.skill.inflate_zero_or_nonfinite_sd"));
    }

    let denom = Z_CENTRAL_80 * sigma_hat;
    let abs_std: Vec<f64> = residuals.iter().map(|r| r.abs() / denom).collect();
    let (k_m_f, achieved_coverage) = bisect_coverage_k(&abs_std);

    Ok(MemberInflation {
        residual_sd: NonNegativeScale::from_f64_checked(sigma_hat)?,
        k_m: NonNegativeScale::from_f64_checked(k_m_f)?,
        training_pairs_used: u32::try_from(n)
            .map_err(|_| ref_218("growth.skill.inflate_pair_count_overflow"))?,
        holdout_lineage_excluded: excluded,
        achieved_coverage,
    })
}

/// Summary statistics for one cell of [`NullModel`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NullCellStats {
    pub count: u32,
    pub mean: f64,
    pub residual_sd: f64,
}

/// Result of querying [`NullModel::predict_pair`] (`B3D-WP-05b-02`, `B3D-LEAD-12`, `B3D-LEAD-13b`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NullPrediction {
    /// Matched the exact `(age_class, siteclcd, stdorgcd)` cell.
    Exact(NormalLaw),
    /// Exact cell absent; fell back to `(age_class, siteclcd)` pooled over origin.
    PooledOrigin(NormalLaw),
    /// Both exact and age×site absent (or `siteclcd` unknown); fell back to `age_class` alone.
    AgeOnly(NormalLaw),
    /// Previous-visit `stdage_y` is `Known::Unknown`; excluded without imputation (`B3D-LEAD-12`).
    StdageUnknown,
    /// Previous-visit `stdage_y` is known, but that 5-year age class never appeared in training.
    UnseenAgeClass { age_class: u16 },
}

impl NullPrediction {
    pub const fn law(self) -> Option<NormalLaw> {
        match self {
            Self::Exact(l) | Self::PooledOrigin(l) | Self::AgeOnly(l) => Some(l),
            Self::StdageUnknown | Self::UnseenAgeClass { .. } => None,
        }
    }
}

/// Frozen training-cut untreated null model (`B3D-WP-05b-02`, `B3D-LEAD-12`).
///
/// Keyed by `(⌊stdage_y / 5⌋, siteclcd, stdorgcd)` at the previous visit, with predictive law
/// `N(cell_mean, (k_null · cell_sd)^2)` where `k_null` is bisected to 80% training coverage over
/// included training pairs (all `stdage_unknown` and holdout-lineage pairs excluded).
#[derive(Clone, Debug, PartialEq)]
pub struct NullModel {
    pub exact_cells: BTreeMap<(u16, u8, u8), NullCellStats>,
    pub pooled_origin_cells: BTreeMap<(u16, u8), NullCellStats>,
    pub age_only_cells: BTreeMap<u16, NullCellStats>,
    pub global_residual_sd: NonNegativeScale,
    pub k_null: NonNegativeScale,
    pub achieved_training_coverage: f64,
    pub training_pairs_used: u32,
    pub holdout_lineage_excluded: u32,
    /// Counts recorded while fitting the training cut (panel counts live per [`SkillTest`] in
    /// `SkillTest.null_cells` per `B3D-LEAD-13b`).
    pub fallbacks: NullCellCounts,
}

fn summarize_cell(values: &[f64]) -> (u32, f64, Option<f64>) {
    let n = values.len();
    let mean = values.iter().sum::<f64>() / (n as f64);
    let sd = if n >= 2 {
        let mut ss = 0.0;
        for &v in values {
            let d = v - mean;
            ss += d * d;
        }
        let s = det::sqrt(ss / ((n - 1) as f64));
        (s.is_finite() && s > 0.0).then_some(canon_f64(s))
    } else {
        None
    };
    (n as u32, canon_f64(mean), sd)
}

/// Fit the frozen age × site class × origin null model on the training cut (`B3D-WP-05b-02`,
/// `B3D-LEAD-12`).
#[allow(clippy::result_large_err)]
pub fn null_predict(
    train_pairs: &[SkillPair],
    holdout: &BTreeSet<Digest32>,
) -> Result<NullModel, Refusal> {
    let mut sorted_pairs: Vec<&SkillPair> = train_pairs.iter().collect();
    sorted_pairs.sort_by_key(|a| a.id.0);

    let mut exact_vals: BTreeMap<(u16, u8, u8), Vec<f64>> = BTreeMap::new();
    let mut pooled_vals: BTreeMap<(u16, u8), Vec<f64>> = BTreeMap::new();
    let mut age_vals: BTreeMap<u16, Vec<f64>> = BTreeMap::new();
    let mut included_pairs: Vec<&SkillPair> = Vec::new();
    let mut holdout_excluded: u32 = 0;
    let mut training_counts = NullCellCounts::default();

    for pair in sorted_pairs {
        if holdout.contains(&pair.lineage) {
            holdout_excluded = holdout_excluded.saturating_add(1);
            continue;
        }
        let Some(age_cls) = pair.age_class() else {
            training_counts.stdage_unknown = training_counts.stdage_unknown.saturating_add(1);
            continue;
        };
        let y = pair.observed_growth.get();
        included_pairs.push(pair);
        age_vals.entry(age_cls).or_default().push(y);
        if let Known::Is(site_cls) = pair.siteclcd {
            pooled_vals.entry((age_cls, site_cls)).or_default().push(y);
            exact_vals
                .entry((age_cls, site_cls, pair.stdorgcd))
                .or_default()
                .push(y);
            training_counts.exact = training_counts.exact.saturating_add(1);
        } else {
            training_counts.age_only = training_counts.age_only.saturating_add(1);
        }
    }

    if included_pairs.len() < 2 {
        return Err(ref_218("growth.skill.null_insufficient_training_pairs"));
    }

    type CellSummary = (u32, f64, Option<f64>);
    // Compute raw means first to determine a non-zero global within-cell residual SD fallback for
    // singleton cells (`count == 1`).
    let mut age_raw: BTreeMap<u16, CellSummary> = BTreeMap::new();
    for (&k, vals) in &age_vals {
        age_raw.insert(k, summarize_cell(vals));
    }
    let mut pooled_raw: BTreeMap<(u16, u8), CellSummary> = BTreeMap::new();
    for (&k, vals) in &pooled_vals {
        pooled_raw.insert(k, summarize_cell(vals));
    }
    let mut exact_raw: BTreeMap<(u16, u8, u8), CellSummary> = BTreeMap::new();
    for (&k, vals) in &exact_vals {
        exact_raw.insert(k, summarize_cell(vals));
    }

    // Overall SD across included training pairs (fallback only if every cell is singleton).
    let (_, overall_mean, overall_sd) = summarize_cell(
        &included_pairs
            .iter()
            .map(|p| p.observed_growth.get())
            .collect::<Vec<_>>(),
    );
    let mut within_ss = 0.0_f64;
    let mut within_n = 0usize;
    for pair in &included_pairs {
        let age_cls = pair.age_class().expect("known age");
        let cell_mean = match pair.siteclcd {
            Known::Is(sc) => exact_raw
                .get(&(age_cls, sc, pair.stdorgcd))
                .map_or(overall_mean, |t| t.1),
            Known::Unknown(_) => age_raw.get(&age_cls).map_or(overall_mean, |t| t.1),
        };
        let d = pair.observed_growth.get() - cell_mean;
        within_ss += d * d;
        within_n += 1;
    }
    let within_sd = if within_n >= 2 {
        det::sqrt(within_ss / ((within_n - 1) as f64))
    } else {
        0.0
    };
    let global_sd_f = if within_sd.is_finite() && within_sd > 0.0 {
        within_sd
    } else {
        overall_sd.ok_or_else(|| ref_218("growth.skill.null_zero_variance"))?
    };

    let mut age_only_cells = BTreeMap::new();
    for (k, (count, mean, sd_opt)) in age_raw {
        age_only_cells.insert(
            k,
            NullCellStats {
                count,
                mean,
                residual_sd: sd_opt.unwrap_or(global_sd_f),
            },
        );
    }

    let mut pooled_origin_cells = BTreeMap::new();
    for (k, (count, mean, sd_opt)) in pooled_raw {
        let fallback_sd = age_only_cells
            .get(&k.0)
            .map_or(global_sd_f, |c| c.residual_sd);
        pooled_origin_cells.insert(
            k,
            NullCellStats {
                count,
                mean,
                residual_sd: sd_opt.unwrap_or(fallback_sd),
            },
        );
    }

    let mut exact_cells = BTreeMap::new();
    for (k, (count, mean, sd_opt)) in exact_raw {
        let fallback_sd = pooled_origin_cells
            .get(&(k.0, k.1))
            .map(|c| c.residual_sd)
            .or_else(|| age_only_cells.get(&k.0).map(|c| c.residual_sd))
            .unwrap_or(global_sd_f);
        exact_cells.insert(
            k,
            NullCellStats {
                count,
                mean,
                residual_sd: sd_opt.unwrap_or(fallback_sd),
            },
        );
    }

    // Bisect k_null to 80% coverage across included training pairs using their resolved cell law.
    let mut abs_std = Vec::with_capacity(included_pairs.len());
    for pair in &included_pairs {
        let age_cls = pair.age_class().expect("known age");
        let stats = match pair.siteclcd {
            Known::Is(sc) => exact_cells
                .get(&(age_cls, sc, pair.stdorgcd))
                .or_else(|| pooled_origin_cells.get(&(age_cls, sc)))
                .or_else(|| age_only_cells.get(&age_cls))
                .expect("training cell exists"),
            Known::Unknown(_) => age_only_cells
                .get(&age_cls)
                .expect("training age cell exists"),
        };
        abs_std.push((pair.observed_growth.get() - stats.mean).abs() / (Z_CENTRAL_80 * stats.residual_sd));
    }
    let (k_null_f, achieved_cov) = bisect_coverage_k(&abs_std);

    Ok(NullModel {
        exact_cells,
        pooled_origin_cells,
        age_only_cells,
        global_residual_sd: NonNegativeScale::from_f64_checked(global_sd_f)?,
        k_null: NonNegativeScale::from_f64_checked(k_null_f)?,
        achieved_training_coverage: achieved_cov,
        training_pairs_used: u32::try_from(included_pairs.len())
            .map_err(|_| ref_218("growth.skill.null_pair_count_overflow"))?,
        holdout_lineage_excluded: holdout_excluded,
        fallbacks: training_counts,
    })
}

impl NullModel {
    /// Predict the null Normal law `N(cell_mean, (k_null · cell_sd)^2)` for one pair using the
    /// exact `B3D-WP-05b-02` / `B3D-LEAD-12` fallback hierarchy.
    #[allow(clippy::result_large_err)]
    pub fn predict_pair(&self, pair: &SkillPair) -> Result<NullPrediction, Refusal> {
        let Some(age_cls) = pair.age_class() else {
            return Ok(NullPrediction::StdageUnknown);
        };
        let make_law = |stats: NullCellStats| -> Result<NormalLaw, Refusal> {
            Ok(NormalLaw::new(
                ScalarValue::from_f64_checked(stats.mean)?,
                NonNegativeScale::from_f64_checked(self.k_null.get() * stats.residual_sd)?,
            ))
        };
        if let Known::Is(site_cls) = pair.siteclcd {
            if let Some(&stats) = self.exact_cells.get(&(age_cls, site_cls, pair.stdorgcd)) {
                return Ok(NullPrediction::Exact(make_law(stats)?));
            }
            if let Some(&stats) = self.pooled_origin_cells.get(&(age_cls, site_cls)) {
                return Ok(NullPrediction::PooledOrigin(make_law(stats)?));
            }
        }
        if let Some(&stats) = self.age_only_cells.get(&age_cls) {
            return Ok(NullPrediction::AgeOnly(make_law(stats)?));
        }
        Ok(NullPrediction::UnseenAgeClass {
            age_class: age_cls,
        })
    }

    /// Predict across a panel and tally [`NullCellCounts`] (`B3D-LEAD-13b`), excluding
    /// `stdage_unknown` pairs without imputation.
    #[allow(clippy::result_large_err)]
    pub fn predict_panel(
        &self,
        panel: &[SkillPair],
    ) -> Result<(BTreeMap<Digest32, NormalLaw>, NullCellCounts), Refusal> {
        let mut preds = BTreeMap::new();
        let mut counts = NullCellCounts::default();
        for pair in panel {
            match self.predict_pair(pair)? {
                NullPrediction::Exact(law) => {
                    counts.exact = counts.exact.saturating_add(1);
                    preds.insert(pair.id, law);
                }
                NullPrediction::PooledOrigin(law) => {
                    counts.pooled_origin = counts.pooled_origin.saturating_add(1);
                    preds.insert(pair.id, law);
                }
                NullPrediction::AgeOnly(law) => {
                    counts.age_only = counts.age_only.saturating_add(1);
                    preds.insert(pair.id, law);
                }
                NullPrediction::StdageUnknown => {
                    counts.stdage_unknown = counts.stdage_unknown.saturating_add(1);
                }
                NullPrediction::UnseenAgeClass { .. } => {
                    return Err(ref_218("growth.skill.null_unseen_age_class"));
                }
            }
        }
        Ok((preds, counts))
    }
}

/// Frozen single-member selection output (`B3D-WP-05b-05`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SingleMemberChoice {
    pub candidate: ModelCandidateId,
    pub score: Score,
    pub training_value: f64,
    pub training_pairs_used: u32,
}

/// Evaluate one pair under `score` (`Score::Crps` or `Score::Mae`).
#[allow(clippy::result_large_err)]
fn score_pair(law: NormalLaw, obs: ScalarValue, score: Score) -> Result<f64, Refusal> {
    match score {
        Score::Crps => crps_normal(law, obs),
        Score::Mae => Ok(mae(law.mean, obs)),
    }
}

/// Select the registered untreated candidate with the lowest training score (`B3D-WP-05b-05`):
/// CRPS for `SKILL-01`, MAE for `NULL-01`, ties broken by ascending [`ModelCandidateId`].
///
/// Every pair whose `lineage` appears in `holdout` is excluded so no holdout pair is ever read
/// before the choice is frozen.
#[allow(clippy::result_large_err)]
pub fn select_single(
    candidates: &[(ModelCandidateId, BTreeMap<Digest32, NormalLaw>)],
    train_pairs: &[SkillPair],
    holdout: &BTreeSet<Digest32>,
    score: Score,
) -> Result<SingleMemberChoice, Refusal> {
    if candidates.is_empty() {
        return Err(ref_218("growth.skill.select_single_empty_candidates"));
    }
    let mut included: Vec<&SkillPair> = train_pairs
        .iter()
        .filter(|p| !holdout.contains(&p.lineage))
        .collect();
    included.sort_by_key(|a| a.id.0);
    if included.is_empty() {
        return Err(ref_218("growth.skill.select_single_empty_training"));
    }

    // Evaluate in ascending ModelCandidateId order so tie-breaking is deterministic.
    let mut ordered: Vec<&(ModelCandidateId, BTreeMap<Digest32, NormalLaw>)> =
        candidates.iter().collect();
    ordered.sort_by_key(|a| a.0.0.0);

    let mut best: Option<(ModelCandidateId, f64)> = None;
    for (id, preds) in ordered {
        let mut total = 0.0_f64;
        for pair in &included {
            let law = preds
                .get(&pair.id)
                .ok_or_else(|| ref_218("growth.skill.select_single_missing_prediction"))?;
            total += score_pair(*law, pair.observed_growth, score)?;
        }
        let mean_score = canon_f64(total / (included.len() as f64));
        match best {
            None => best = Some((*id, mean_score)),
            Some((_, best_val)) if mean_score < best_val => best = Some((*id, mean_score)),
            _ => {}
        }
    }

    let (candidate, training_value) = best.expect("non-empty candidates");
    Ok(SingleMemberChoice {
        candidate,
        score,
        training_value,
        training_pairs_used: u32::try_from(included.len())
            .map_err(|_| ref_218("growth.skill.select_single_count_overflow"))?,
    })
}

/// Pre-2015 (`meas_year <= 2014`) county-level relative reduction SD (`OPEN-GROW-12`,
/// `B3D-WP-05b-04`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PilotSigma {
    pub mae: f64,
    pub crps: f64,
    pub pairs: u32,
    pub counties: u32,
}

/// Compute `OPEN-GROW-12` pilot σ on training-cut pairs with `meas_year <= 2014` (`B3D-WP-05b-04`):
/// sample SD across counties `c` of `1 − score_cand,c / score_null,c` for both MAE and CRPS.
#[allow(clippy::result_large_err)]
pub fn pilot_sigma(
    train_pairs: &[SkillPair],
    candidate_preds: &BTreeMap<Digest32, NormalLaw>,
    null_model: &NullModel,
    holdout: &BTreeSet<Digest32>,
) -> Result<PilotSigma, Refusal> {
    let mut by_county: BTreeMap<Fips, Vec<(f64, f64, f64, f64)>> = BTreeMap::new();
    let mut sorted_pairs: Vec<&SkillPair> = train_pairs
        .iter()
        .filter(|p| p.meas_year <= PILOT_MAX_MEAS_YEAR && !holdout.contains(&p.lineage))
        .collect();
    sorted_pairs.sort_by_key(|a| a.id.0);

    let mut used_pairs: u32 = 0;
    for pair in sorted_pairs {
        let Some(null_law) = null_model.predict_pair(pair)?.law() else {
            continue;
        };
        let cand_law = candidate_preds
            .get(&pair.id)
            .ok_or_else(|| ref_218("growth.skill.pilot_missing_prediction"))?;
        let c_mae = mae(cand_law.mean, pair.observed_growth);
        let n_mae = mae(null_law.mean, pair.observed_growth);
        let c_crps = crps_normal(*cand_law, pair.observed_growth)?;
        let n_crps = crps_normal(null_law, pair.observed_growth)?;
        by_county
            .entry(pair.county)
            .or_default()
            .push((c_mae, n_mae, c_crps, n_crps));
        used_pairs = used_pairs.saturating_add(1);
    }

    if by_county.len() < 2 {
        return Err(ref_218("growth.skill.pilot_insufficient_counties"));
    }

    let mut rel_mae = Vec::with_capacity(by_county.len());
    let mut rel_crps = Vec::with_capacity(by_county.len());
    for rows in by_county.values() {
        let k = rows.len() as f64;
        let mean_c_mae = rows.iter().map(|r| r.0).sum::<f64>() / k;
        let mean_n_mae = rows.iter().map(|r| r.1).sum::<f64>() / k;
        let mean_c_crps = rows.iter().map(|r| r.2).sum::<f64>() / k;
        let mean_n_crps = rows.iter().map(|r| r.3).sum::<f64>() / k;
        if mean_n_mae <= 0.0 || mean_n_crps <= 0.0 {
            return Err(ref_218("growth.skill.pilot_zero_null_score"));
        }
        rel_mae.push(1.0 - mean_c_mae / mean_n_mae);
        rel_crps.push(1.0 - mean_c_crps / mean_n_crps);
    }

    let sd_mae = sample_sd(&rel_mae)?;
    let sd_crps = sample_sd(&rel_crps)?;
    Ok(PilotSigma {
        mae: sd_mae,
        crps: sd_crps,
        pairs: used_pairs,
        counties: u32::try_from(by_county.len())
            .map_err(|_| ref_218("growth.skill.pilot_county_count_overflow"))?,
    })
}

/// Deterministically render the `docs/adr/OPEN-GROW-12.md` decision-log entry and its SHA-256
/// digest (`B3D-WP-05b-04`; pure string formatting, zero I/O).
pub fn format_open_grow_12_adr(
    pilot: &PilotSigma,
    corpus: CorpusId,
    candidate: ModelCandidateId,
) -> (String, Sha256) {
    let text = format!(
        "# OPEN-GROW-12: Pre-2015 Pilot Sigma for NULL-01 / SKILL-01\n\n\
         - Corpus: `{}`\n\
         - Candidate: `{}`\n\
         - Filter: `meas_year <= {PILOT_MAX_MEAS_YEAR}` (training cut only; holdout lineages blocked)\n\
         - Pairs: `{}`\n\
         - Counties: `{}`\n\
         - Pilot relative MAE SD (`NULL-01`): `{:.12}`\n\
         - Pilot relative CRPS SD (`SKILL-01`): `{:.12}`\n",
        corpus.0.to_hex(),
        candidate.0.to_hex(),
        pilot.pairs,
        pilot.counties,
        canon_f64(pilot.mae),
        canon_f64(pilot.crps),
    );
    let digest = sha256(text.as_bytes());
    (text, digest)
}

/// Diagnostic-only ESS/N and log Bayes factors (`ADR-GROW-09`, `INV-GROW-14`).
///
/// These values are purely diagnostic and are NEVER read by [`skill_test`] when setting
/// `FamilyUpdate.preferred`.
#[allow(clippy::result_large_err)]
pub fn diagnostics(
    weights: &[NonNegativeWeight],
    log_marginal_liks: &[(ModelCandidateId, ScalarValue)],
) -> Result<(f32, Vec<(ModelCandidateId, f64)>), Refusal> {
    if weights.is_empty() {
        return Err(ref_218("growth.skill.diagnostics_empty_weights"));
    }
    let mut sum_w = 0.0_f64;
    let mut sum_w2 = 0.0_f64;
    for w in weights {
        let v = w.get();
        sum_w += v;
        sum_w2 += v * v;
    }
    if !sum_w.is_finite() || (sum_w - 1.0).abs() > 1e-9 || sum_w2 <= 0.0 {
        return Err(ref_218("growth.skill.diagnostics_unnormalized_weights"));
    }
    let ess = 1.0 / sum_w2;
    let ess_over_n = (ess / (weights.len() as f64)) as f32;
    if !ess_over_n.is_finite() {
        return Err(ref_218("growth.skill.diagnostics_nonfinite_ess"));
    }

    let mut sorted_liks: Vec<(ModelCandidateId, f64)> = log_marginal_liks
        .iter()
        .map(|&(id, ll)| (id, ll.get()))
        .collect();
    sorted_liks.sort_by_key(|a| a.0.0.0);
    let min_ll = sorted_liks
        .iter()
        .map(|(_, ll)| *ll)
        .fold(f64::INFINITY, f64::min);
    let log_bf = if sorted_liks.is_empty() {
        Vec::new()
    } else {
        sorted_liks
            .into_iter()
            .map(|(id, ll)| (id, canon_f64(ll - min_ll)))
            .collect()
    };
    Ok((if ess_over_n == 0.0 { 0.0 } else { ess_over_n }, log_bf))
}

/// Candidate input slice handed into [`skill_test`].
pub struct SkillCandidateInput<'a> {
    pub id: ModelCandidateId,
    pub predictions: &'a BTreeMap<Digest32, NormalLaw>,
}

/// Pure request bundle for [`skill_test`] (`BD-172`, `ADR-GROW-09`, `INV-GROW-14`).
pub struct SkillTestRequest<'a> {
    pub axis: FluxAxis,
    pub corpus: CorpusId,
    pub panel_digest: SnapshotDigest,
    pub panel: &'a [SkillPair],
    pub candidates: &'a [SkillCandidateInput<'a>],
    pub null_model: &'a NullModel,
    pub inflated_single: &'a BTreeMap<Digest32, NormalLaw>,
    pub diagnostics_weights: &'a [NonNegativeWeight],
    pub diagnostics_log_liks: &'a [(ModelCandidateId, ScalarValue)],
    /// Total number of registered concluding `(candidate, axis)` hypotheses in the Holm family
    /// (defaults to `candidates.len()` when `None`; must be `>= candidates.len()` when `Some`).
    pub total_concluding_hypotheses: Option<u32>,
    /// Family-wise error rate `α` (typically `1/20 = 0.05`).
    pub alpha: Ratio,
}

/// Detailed per-candidate p-value breakdown returned alongside [`FamilyUpdate`] for auditing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CandidatePValues {
    pub candidate: ModelCandidateId,
    pub crps_vs_null: f64,
    pub crps_vs_inflated_single: f64,
    pub mae_vs_null: f64,
    pub mae_vs_inflated_single: f64,
    /// Four-test intersection-union omnibus p-value `max(p_1, p_2, p_3, p_4)`.
    pub iut_max: f64,
    pub holm_rejected: bool,
}

/// Full output of [`skill_test_detailed`]: persisted [`FamilyUpdate`] plus per-candidate p-values.
#[derive(Clone, Debug, PartialEq)]
pub struct SkillTestReport {
    pub update: FamilyUpdate,
    pub p_values: Vec<CandidatePValues>,
}

struct PairedStats {
    mean: f64,
    se: f64,
    one_sided_p: f64,
}

#[allow(clippy::result_large_err)]
fn paired_county_stats(diffs: &[f64]) -> Result<PairedStats, Refusal> {
    let c = diffs.len();
    if c < 2 {
        return Err(ref_218("growth.skill.insufficient_clusters"));
    }
    let mean = canon_f64(diffs.iter().sum::<f64>() / (c as f64));
    let sd = sample_sd(diffs)?;
    let se = canon_f64(sd / det::sqrt(c as f64));
    let df = (c - 1) as u32;
    let p = if se == 0.0 {
        if mean > 0.0 { 0.0 } else { 1.0 }
    } else {
        student_t_one_sided_p(mean / se, df)?
    };
    Ok(PairedStats {
        mean,
        se,
        one_sided_p: p,
    })
}

#[allow(clippy::result_large_err)]
fn lower_bound_at_alpha(stats: &PairedStats, df: u32, alpha_adj: f64) -> Result<PairedBound, Refusal> {
    let lower = if stats.se == 0.0 {
        stats.mean
    } else {
        let t_crit = student_t_one_sided_crit(alpha_adj, df)?;
        canon_f64(stats.mean - t_crit * stats.se)
    };
    Ok(PairedBound {
        mean_reduction: stats.mean,
        lower_95_holm: lower,
    })
}

/// Evaluate paired county-cluster CRPS and MAE reductions against both the frozen null and the
/// training-selected inflated single member, apply 4-test IUT + step-down Holm at `req.alpha`, and
/// return [`SkillTestReport`] (`BD-172`, `ADR-GROW-09`, `INV-GROW-14`).
///
/// `FamilyUpdate.preferred` is determined strictly from the Holm-adjusted 4-test intersection-union
/// bounds and NEVER reads `ess_over_n` or `log_bf`.
#[allow(clippy::result_large_err)]
pub fn skill_test_detailed(
    ctl: &KernelCtl<'_>,
    req: &SkillTestRequest<'_>,
) -> Result<SkillTestReport, Refusal> {
    if !DeterminismClass::BitwisePortable.satisfies(ctl.determinism) {
        return Err(ref_218("growth.skill.determinism_class"));
    }
    if matches!(req.axis, FluxAxis::Response(_)) {
        return Err(ref_218("growth.skill.treated_axis_unsupported"));
    }
    if req.candidates.is_empty() {
        return Err(ref_218("growth.skill.empty_candidates"));
    }
    let alpha_f = req.alpha.as_f64();
    if !alpha_f.is_finite() || alpha_f <= 0.0 || alpha_f >= 1.0 {
        return Err(ref_218("growth.skill.invalid_alpha"));
    }
    let mut meter = ctl.meter();
    meter.checkpoint().map_err(map_kernel_stop)?;

    let m_total = match req.total_concluding_hypotheses {
        None => u32::try_from(req.candidates.len())
            .map_err(|_| ref_218("growth.skill.candidate_count_overflow"))?,
        Some(m) => {
            if (m as usize) < req.candidates.len() {
                return Err(ref_218("growth.skill.holm_m_below_candidates"));
            }
            m
        }
    };

    // Build canonical sorted candidate list (rejecting duplicate candidate IDs) for strict order
    // independence (`skill_bounds_holm_order_independent`).
    let mut ordered_cands: Vec<&SkillCandidateInput<'_>> = req.candidates.iter().collect();
    ordered_cands.sort_by_key(|a| a.id.0.0);
    for w in ordered_cands.windows(2) {
        if w[0].id == w[1].id {
            return Err(ref_218("growth.skill.duplicate_candidate_id"));
        }
    }

    // Filter panel via null model (`B3D-LEAD-13b`): stdage_unknown pairs leave the panel for BOTH
    // vs_null and vs_inflated_single and are counted in SkillTest.null_cells.stdage_unknown.
    let mut sorted_panel: Vec<&SkillPair> = req.panel.iter().collect();
    sorted_panel.sort_by_key(|a| a.id.0);

    let mut null_cells = NullCellCounts::default();
    let mut included_by_county: BTreeMap<Fips, Vec<(&SkillPair, NormalLaw, NormalLaw)>> =
        BTreeMap::new();

    for pair in sorted_panel {
        meter.step_solver_iters(1).map_err(map_kernel_stop)?;
        let null_law = match req.null_model.predict_pair(pair)? {
            NullPrediction::Exact(l) => {
                null_cells.exact = null_cells.exact.saturating_add(1);
                l
            }
            NullPrediction::PooledOrigin(l) => {
                null_cells.pooled_origin = null_cells.pooled_origin.saturating_add(1);
                l
            }
            NullPrediction::AgeOnly(l) => {
                null_cells.age_only = null_cells.age_only.saturating_add(1);
                l
            }
            NullPrediction::StdageUnknown => {
                null_cells.stdage_unknown = null_cells.stdage_unknown.saturating_add(1);
                continue;
            }
            NullPrediction::UnseenAgeClass { .. } => {
                return Err(ref_218("growth.skill.panel_unseen_age_class"));
            }
        };
        let single_law = *req
            .inflated_single
            .get(&pair.id)
            .ok_or_else(|| ref_218("growth.skill.missing_inflated_single_prediction"))?;
        included_by_county
            .entry(pair.county)
            .or_default()
            .push((pair, null_law, single_law));
    }

    let clusters = u32::try_from(included_by_county.len())
        .map_err(|_| ref_218("growth.skill.cluster_count_overflow"))?;
    if clusters < 2 {
        return Err(ref_218("growth.skill.insufficient_clusters"));
    }
    let df = clusters - 1;

    // Precompute per-county comparator means once.
    let mut county_null_crps = Vec::with_capacity(included_by_county.len());
    let mut county_null_mae = Vec::with_capacity(included_by_county.len());
    let mut county_single_crps = Vec::with_capacity(included_by_county.len());
    let mut county_single_mae = Vec::with_capacity(included_by_county.len());

    for rows in included_by_county.values() {
        let k = rows.len() as f64;
        let mut nc = 0.0;
        let mut nm = 0.0;
        let mut sc = 0.0;
        let mut sm = 0.0;
        for &(pair, null_law, single_law) in rows {
            nc += crps_normal(null_law, pair.observed_growth)?;
            nm += mae(null_law.mean, pair.observed_growth);
            sc += crps_normal(single_law, pair.observed_growth)?;
            sm += mae(single_law.mean, pair.observed_growth);
        }
        county_null_crps.push(nc / k);
        county_null_mae.push(nm / k);
        county_single_crps.push(sc / k);
        county_single_mae.push(sm / k);
    }

    struct CandRaw {
        id: ModelCandidateId,
        crps_null: PairedStats,
        crps_single: PairedStats,
        mae_null: PairedStats,
        mae_single: PairedStats,
        iut_p: f64,
    }

    let mut raw_cands: Vec<CandRaw> = Vec::with_capacity(ordered_cands.len());
    for cand in ordered_cands {
        meter.step_solver_iters(1).map_err(map_kernel_stop)?;
        let mut d_crps_null = Vec::with_capacity(included_by_county.len());
        let mut d_crps_single = Vec::with_capacity(included_by_county.len());
        let mut d_mae_null = Vec::with_capacity(included_by_county.len());
        let mut d_mae_single = Vec::with_capacity(included_by_county.len());

        for (c_idx, rows) in included_by_county.values().enumerate() {
            let k = rows.len() as f64;
            let mut cc = 0.0;
            let mut cm = 0.0;
            for &(pair, _, _) in rows {
                let law = *cand
                    .predictions
                    .get(&pair.id)
                    .ok_or_else(|| ref_218("growth.skill.missing_candidate_prediction"))?;
                cc += crps_normal(law, pair.observed_growth)?;
                cm += mae(law.mean, pair.observed_growth);
            }
            let cand_crps = cc / k;
            let cand_mae = cm / k;
            d_crps_null.push(county_null_crps[c_idx] - cand_crps);
            d_crps_single.push(county_single_crps[c_idx] - cand_crps);
            d_mae_null.push(county_null_mae[c_idx] - cand_mae);
            d_mae_single.push(county_single_mae[c_idx] - cand_mae);
        }

        let crps_null = paired_county_stats(&d_crps_null)?;
        let crps_single = paired_county_stats(&d_crps_single)?;
        let mae_null = paired_county_stats(&d_mae_null)?;
        let mae_single = paired_county_stats(&d_mae_single)?;
        let iut_p = crps_null
            .one_sided_p
            .max(crps_single.one_sided_p)
            .max(mae_null.one_sided_p)
            .max(mae_single.one_sided_p);
        raw_cands.push(CandRaw {
            id: cand.id,
            crps_null,
            crps_single,
            mae_null,
            mae_single,
            iut_p: canon_f64(iut_p),
        });
    }

    // Step-down Holm over m_total registered concluding hypotheses sorted by (iut_p, ModelCandidateId).
    let mut rank_order: Vec<usize> = (0..raw_cands.len()).collect();
    rank_order.sort_by(|&a, &b| {
        raw_cands[a]
            .iut_p
            .total_cmp(&raw_cands[b].iut_p)
            .then_with(|| raw_cands[a].id.0.0.cmp(&raw_cands[b].id.0.0))
    });

    let mut holm_rejected = vec![false; raw_cands.len()];
    let mut holm_alpha_adj = vec![alpha_f / (m_total as f64); raw_cands.len()];
    let mut still_rejecting = true;
    let mut stop_denom: u32 = m_total;

    for (step, &idx) in rank_order.iter().enumerate() {
        let denom = m_total - (step as u32);
        let eff_denom = if still_rejecting { denom } else { stop_denom };
        let alpha_adj = alpha_f / (eff_denom as f64);
        holm_alpha_adj[idx] = alpha_adj;
        if still_rejecting && raw_cands[idx].iut_p <= alpha_adj {
            holm_rejected[idx] = true;
        } else if still_rejecting {
            still_rejecting = false;
            stop_denom = denom;
        }
    }

    // Emit exactly two SkillTest rows per candidate (Score::Crps, Score::Mae) in canonical
    // ascending ModelCandidateId order.
    let mut skill_rows: Vec<(ModelCandidateId, SkillTest)> = Vec::with_capacity(raw_cands.len() * 2);
    let mut p_values: Vec<CandidatePValues> = Vec::with_capacity(raw_cands.len());
    let mut best_preferred: Option<(ModelCandidateId, f64)> = None;

    for (idx, raw) in raw_cands.iter().enumerate() {
        let adj = holm_alpha_adj[idx];
        let crps_test = SkillTest {
            panel: req.panel_digest,
            clusters,
            score: Score::Crps,
            vs_null: lower_bound_at_alpha(&raw.crps_null, df, adj)?,
            vs_inflated_single: lower_bound_at_alpha(&raw.crps_single, df, adj)?,
            null_cells,
        };
        let mae_test = SkillTest {
            panel: req.panel_digest,
            clusters,
            score: Score::Mae,
            vs_null: lower_bound_at_alpha(&raw.mae_null, df, adj)?,
            vs_inflated_single: lower_bound_at_alpha(&raw.mae_single, df, adj)?,
            null_cells,
        };
        let all_four_positive = holm_rejected[idx]
            && crps_test.vs_null.lower_95_holm > 0.0
            && crps_test.vs_inflated_single.lower_95_holm > 0.0
            && mae_test.vs_null.lower_95_holm > 0.0
            && mae_test.vs_inflated_single.lower_95_holm > 0.0;
        if all_four_positive {
            let gain = crps_test.vs_null.mean_reduction;
            match best_preferred {
                None => best_preferred = Some((raw.id, gain)),
                Some((best_id, best_gain)) => {
                    if gain > best_gain
                        || (gain.to_bits() == best_gain.to_bits() && raw.id.0.0 < best_id.0.0)
                    {
                        best_preferred = Some((raw.id, gain));
                    }
                }
            }
        }
        skill_rows.push((raw.id, crps_test));
        skill_rows.push((raw.id, mae_test));
        p_values.push(CandidatePValues {
            candidate: raw.id,
            crps_vs_null: raw.crps_null.one_sided_p,
            crps_vs_inflated_single: raw.crps_single.one_sided_p,
            mae_vs_null: raw.mae_null.one_sided_p,
            mae_vs_inflated_single: raw.mae_single.one_sided_p,
            iut_max: raw.iut_p,
            holm_rejected: holm_rejected[idx],
        });
    }

    // Diagnostics computed independently and strictly NEVER read by `preferred` above (INV-GROW-14).
    let (ess_over_n, log_bf) = diagnostics(req.diagnostics_weights, req.diagnostics_log_liks)?;

    let update = FamilyUpdate {
        axis: req.axis,
        corpus: req.corpus,
        ess_over_n,
        log_bf,
        skill: skill_rows,
        preferred: best_preferred.map(|(id, _)| id),
    };
    update.validate()?;
    Ok(SkillTestReport { update, p_values })
}

/// Convenience entry point returning the persisted [`FamilyUpdate`] directly (`BD-172`).
#[allow(clippy::result_large_err)]
pub fn skill_test(
    ctl: &KernelCtl<'_>,
    req: &SkillTestRequest<'_>,
) -> Result<FamilyUpdate, Refusal> {
    Ok(skill_test_detailed(ctl, req)?.update)
}

/// Gate a preferred-family claim against a persisted [`FamilyUpdate`] (`INV-GROW-14`,
/// `FFOREST-REF-712` exit 3).
///
/// Succeeds only when `update.preferred == Some(claimed)` AND `update.skill` contains both
/// `Score::Crps` and `Score::Mae` [`SkillTest`] records for `claimed` with all four Holm-adjusted
/// lower bounds strictly positive.
#[allow(clippy::result_large_err)]
pub fn require_preferred_family(
    update: &FamilyUpdate,
    claimed: ModelCandidateId,
) -> Result<ModelCandidateId, Refusal> {
    if update.preferred != Some(claimed) {
        return Err(ref_712("growth.skill.preferred_family_unsupported"));
    }
    let mut saw_crps = false;
    let mut saw_mae = false;
    for (id, st) in &update.skill {
        if *id != claimed {
            continue;
        }
        let passes = st.vs_null.lower_95_holm > 0.0 && st.vs_inflated_single.lower_95_holm > 0.0;
        if !passes {
            return Err(ref_712("growth.skill.preferred_bounds_not_positive"));
        }
        match st.score {
            Score::Crps => saw_crps = true,
            Score::Mae => saw_mae = true,
        }
    }
    if !(saw_crps && saw_mae) {
        return Err(ref_712("growth.skill.preferred_missing_score_rows"));
    }
    Ok(claimed)
}

#[allow(clippy::result_large_err)]
fn sample_sd(values: &[f64]) -> Result<f64, Refusal> {
    let n = values.len();
    if n < 2 {
        return Err(ref_218("growth.skill.sd_insufficient_samples"));
    }
    let mean = values.iter().sum::<f64>() / (n as f64);
    let mut ss = 0.0;
    for &v in values {
        let d = v - mean;
        ss += d * d;
    }
    let sd = det::sqrt(ss / ((n - 1) as f64));
    if !sd.is_finite() {
        return Err(ref_218("growth.skill.sd_nonfinite"));
    }
    Ok(canon_f64(sd))
}

/// Deterministic Lanczos approximation of `ln(Γ(z))` for `z > 0` using `lift::det::ln`.
fn ln_gamma(z: f64) -> f64 {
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
    let z_shift = z - 1.0;
    let mut x = COEFFS[0];
    for (i, &c) in COEFFS.iter().enumerate().skip(1) {
        x += c / (z_shift + (i as f64));
    }
    let t = z_shift + 7.5;
    0.5 * det::ln(2.0 * PI) + (z_shift + 0.5) * det::ln(t) - t + det::ln(x)
}

/// Regularized incomplete beta function `I_x(a, b)` via modified Lentz continued fraction using
/// pinned `lift::det::{exp, ln}` (zero external stats crates).
fn regularized_incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let ln_bt = ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b)
        + a * det::ln(x)
        + b * det::ln(1.0 - x);
    let bt = det::exp(ln_bt);
    if x < (a + 1.0) / (a + b + 2.0) {
        (bt * betacf(a, b, x) / a).clamp(0.0, 1.0)
    } else {
        (1.0 - bt * betacf(b, a, 1.0 - x) / b).clamp(0.0, 1.0)
    }
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const MAX_ITERS: usize = 200;
    const EPS: f64 = 3.0e-14;
    const FPMIN: f64 = 1.0e-300;

    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0_f64;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;

    for m in 1..=MAX_ITERS {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        // Even step.
        let aa_even = mf * (b - mf) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa_even * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_even / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;

        // Odd step.
        let aa_odd = -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa_odd * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_odd / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

/// One-sided upper-tail Student-t p-value `P(T_df >= t)` (`df >= 1`).
#[allow(clippy::result_large_err)]
pub(crate) fn student_t_one_sided_p(t: f64, df: u32) -> Result<f64, Refusal> {
    if !t.is_finite() || df == 0 {
        return Err(ref_218("growth.skill.invalid_student_t"));
    }
    let nu = f64::from(df);
    let x = nu / (nu + t * t);
    let two_sided = regularized_incomplete_beta(x, 0.5 * nu, 0.5);
    let p = if t >= 0.0 {
        0.5 * two_sided
    } else {
        1.0 - 0.5 * two_sided
    };
    Ok(canon_f64(p.clamp(0.0, 1.0)))
}

/// One-sided upper critical value `t_{1 - alpha, df}` satisfying `P(T_df >= t) == alpha`.
#[allow(clippy::result_large_err)]
pub(crate) fn student_t_one_sided_crit(alpha: f64, df: u32) -> Result<f64, Refusal> {
    if !alpha.is_finite() || alpha <= 0.0 || alpha >= 0.5 || df == 0 {
        return Err(ref_218("growth.skill.invalid_student_t_alpha"));
    }
    let mut lo = 0.0_f64;
    let mut hi = 2.0_f64;
    while student_t_one_sided_p(hi, df)? > alpha {
        hi *= 2.0;
        if hi > 1e12 {
            return Err(ref_218("growth.skill.student_t_crit_overflow"));
        }
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if student_t_one_sided_p(mid, df)? > alpha {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(canon_f64(0.5 * (lo + hi)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::belief::fmt_belief;
    use crate::inventory::draws::{identity_key, standard_normal};
    use fforest_core::data_contract::{EvalType, FiaEpochEntry, FiaSnapshotRef, StateCode};
    use fforest_core::ids::{RealizationIdx, SourceId, SpecHash};
    use fforest_core::kernelctl::{NeverCancel, WorkBudget as KernelWorkBudget};
    use fforest_core::rand;
    use fforest_core::time::ForestTime;
    use fforest_core::units::UnknownWhy;
    use std::str::FromStr;

    fn sv(x: f64) -> ScalarValue {
        ScalarValue::from_f64_checked(x).unwrap()
    }

    fn sc(x: f64) -> NonNegativeScale {
        NonNegativeScale::from_f64_checked(x).unwrap()
    }

    fn wt(x: f64) -> NonNegativeWeight {
        NonNegativeWeight::from_f64_checked(x).unwrap()
    }

    fn d32(tag: &str) -> Digest32 {
        Digest32::derive("test/bd172", tag.as_bytes())
    }

    fn fips(code: &str) -> Fips {
        Fips::new(code).unwrap()
    }

    fn test_ctl() -> KernelCtl<'static> {
        let mut budget = KernelWorkBudget::ZERO;
        budget.solver_iters = 1_000_000;
        KernelCtl {
            seed: rand::seed_root("bd172/test", 1).1,
            now: ForestTime::from_str("2027-01-01T00:00:00.000000Z").unwrap(),
            budget,
            determinism: DeterminismClass::BitwisePortable,
            cancel: &NeverCancel,
        }
    }

    fn test_key(member: &str) -> rand::PhiloxKey {
        let spec = SpecHash(d32("spec"));
        identity_key(spec, RealizationIdx(0), "bd172", member, "pair", 1).unwrap()
    }

    fn make_pair(
        id_tag: &str,
        lin_tag: &str,
        county: &str,
        meas_year: u16,
        cell: (Known<u16>, Known<u8>, u8),
        y: f64,
    ) -> SkillPair {
        let (stdage_y, siteclcd, stdorgcd) = cell;
        SkillPair {
            id: d32(id_tag),
            lineage: d32(lin_tag),
            county: fips(county),
            meas_year,
            stdage_y,
            siteclcd,
            stdorgcd,
            observed_growth: sv(y),
        }
    }

    fn make_manifest(lin_tags: &[&str]) -> FiaHoldoutManifest {
        let ts = ForestTime::from_str("2025-01-01T00:00:00.000000Z").unwrap();
        let snap = FiaSnapshotRef {
            state: StateCode::new("GA").unwrap(),
            source: SourceId::new("fia.usfs").unwrap(),
            release: "2025".to_owned(),
            content_sha256: sha256(b"ga-fia-snapshot"),
        };
        let entries: Vec<FiaEpochEntry> = lin_tags
            .iter()
            .enumerate()
            .map(|(i, tag)| FiaEpochEntry {
                id: d32(&format!("holdout-id-{i}")),
                lineage: d32(tag),
                county: fips("13001"),
                prev_meas_year: 2015,
                meas_year: 2020,
                water_mm_y: Known::Unknown(UnknownWhy::Unrecorded),
            })
            .collect();
        FiaHoldoutManifest::new(
            vec![snap],
            ts,
            "NSVB-2023".to_owned(),
            vec![(StateCode::new("GA").unwrap(), EvalType::ExpGrow, 132020)],
            entries,
        )
        .unwrap()
    }

    fn build_synthetic_panel(n_counties: usize, pairs_per_county: usize) -> (Vec<SkillPair>, NullModel) {
        let key = test_key("panel_synth");
        let mut train = Vec::new();
        for i in 0..200 {
            let county = format!("13{:03}", (i % 10) + 1);
            let y = 50.0 + 4.0 * standard_normal(&key, i as u64);
            train.push(make_pair(
                &format!("tr-{i}"),
                &format!("tr-lin-{i}"),
                &county,
                2012 + ((i % 3) as u16),
                (Known::Is(22), Known::Is(3), 1),
                y,
            ));
        }
        let null_model = null_predict(&train, &BTreeSet::new()).unwrap();

        let mut panel = Vec::new();
        let mut seq = 10_000u64;
        for c in 0..n_counties {
            let county = format!("13{:03}", c + 1);
            for j in 0..pairs_per_county {
                seq += 1;
                let y = 50.0 + 4.0 * standard_normal(&key, seq);
                panel.push(make_pair(
                    &format!("ho-{c}-{j}"),
                    &format!("ho-lin-{c}-{j}"),
                    &county,
                    2020,
                    (Known::Is(22), Known::Is(3), 1),
                    y,
                ));
            }
        }
        (panel, null_model)
    }

    #[test]
    fn student_t_closed_form_kat() {
        // df = 1 (Cauchy): P(T_1 >= t) = 0.5 - atan(t)/pi.
        for t in [-2.0, -0.5, 0.0, 1.0, 3.0, 12.706_204_736_432_095] {
            let exact = 0.5 - det::atan(t) / PI;
            let got = student_t_one_sided_p(t, 1).unwrap();
            assert!((got - exact).abs() < 1e-12, "df=1 t={t}: got={got} exact={exact}");
        }
        // df = 2: P(T_2 >= t) = 0.5 * (1 - t / sqrt(2 + t^2)).
        for t in [-1.5, 0.0, 1.0, 2.919_985_580_355_516] {
            let exact = 0.5 * (1.0 - t / det::sqrt(2.0 + t * t));
            let got = student_t_one_sided_p(t, 2).unwrap();
            assert!((got - exact).abs() < 1e-12, "df=2 t={t}: got={got} exact={exact}");
        }
        // Large df approaches z_{0.95} = 1.64485362695.
        let crit_large = student_t_one_sided_crit(0.05, 100_000).unwrap();
        assert!((crit_large - 1.644_853_6).abs() < 1e-4, "crit={crit_large}");
    }

    #[test]
    fn ess_two_member_floor() {
        // ADR-GROW-09 KAT: 20:1 Bayes factor -> w = (20/21, 1/21), ESS = 441/401, ESS/N = 441/802.
        let w = [
            NonNegativeWeight::from_ratio(Ratio::new(20, 21).unwrap()).unwrap(),
            NonNegativeWeight::from_ratio(Ratio::new(1, 21).unwrap()).unwrap(),
        ];
        let c1 = ModelCandidateId(d32("c1"));
        let c2 = ModelCandidateId(d32("c2"));
        let (ess_over_n, log_bf) =
            diagnostics(&w, &[(c1, sv(det::ln(20.0))), (c2, sv(0.0))]).unwrap();
        let expected = (441.0_f64 / 802.0_f64) as f32;
        assert!((ess_over_n - expected).abs() < 1e-6, "ess_over_n={ess_over_n}");
        assert!((f64::from(ess_over_n) - 0.5499).abs() < 1e-4);
        assert_eq!(log_bf.len(), 2);
    }

    #[test]
    fn inflation_k_hits_80pct_training() {
        // Synthetic Normal fixture where true error SD is 2 * sigma_hat (here sigma_hat is computed
        // from the residuals themselves, so k_m ≈ 1 on pure Normal residuals, and with a bimodal
        // heavy-scale residual set or scaled test we verify both k_m and 80% empirical coverage).
        let key = test_key("inflate_80");
        let n = 1000usize;
        let mut pairs = Vec::with_capacity(n);
        let mut preds = BTreeMap::new();
        for i in 0..n {
            let mu = 40.0 + (i % 7) as f64;
            // True error ~ N(0, 6.0^2); sample SD ≈ 6.0 -> central 80% coverage hits at k ≈ 1.0.
            let y = mu + 6.0 * standard_normal(&key, i as u64);
            let p = make_pair(
                &format!("inf-{i}"),
                &format!("inf-lin-{i}"),
                "13001",
                2016,
                (Known::Is(25), Known::Is(3), 1),
                y,
            );
            preds.insert(p.id, sv(mu));
            pairs.push(p);
        }
        let inf = inflate_member(&pairs, &preds, &BTreeSet::new()).unwrap();
        assert_eq!(inf.training_pairs_used, n as u32);
        assert!((inf.residual_sd.get() - 6.0).abs() < 0.35);
        assert!((inf.k_m.get() - 1.0).abs() < 0.12, "k_m={}", inf.k_m.get());
        // Within one pair of 80% of training count.
        let covered = (inf.achieved_coverage * (n as f64)).round();
        assert!((covered - 800.0).abs() <= 1.0, "covered={covered}");

        // Distinct non-Gaussian residuals (160 uniform in [0.05..8.00], 40 heavy-tail outliers in
        // [20.0..23.9]): bisection finds k != 1 hitting within 1 pair of 80% (160/200).
        let mut wide_pairs = Vec::with_capacity(200);
        let mut wide_preds = BTreeMap::new();
        for i in 0..200 {
            let mag = if i < 160 {
                ((i + 1) as f64) * 0.05
            } else {
                20.0 + ((i - 160) as f64) * 0.1
            };
            let err = if i % 2 == 0 { mag } else { -mag };
            let p = make_pair(
                &format!("w-{i}"),
                &format!("w-lin-{i}"),
                "13001",
                2016,
                (Known::Is(25), Known::Is(3), 1),
                10.0 + err,
            );
            wide_preds.insert(p.id, sv(10.0));
            wide_pairs.push(p);
        }
        let wide_inf = inflate_member(&wide_pairs, &wide_preds, &BTreeSet::new()).unwrap();
        let wide_cov = (wide_inf.achieved_coverage * 200.0).round();
        assert!((wide_cov - 160.0).abs() <= 1.0, "wide_cov={wide_cov}");
        assert!((wide_inf.k_m.get() - 1.0).abs() > 0.1);
    }

    #[test]
    fn inflation_excludes_holdout_lineage() {
        let key = test_key("inflate_excl");
        let mut base_pairs = Vec::new();
        let mut preds = BTreeMap::new();
        for i in 0..80 {
            let p = make_pair(
                &format!("ok-{i}"),
                &format!("ok-lin-{i}"),
                "13001",
                2015,
                (Known::Is(20), Known::Is(2), 1),
                30.0 + 3.0 * standard_normal(&key, i as u64),
            );
            preds.insert(p.id, sv(30.0));
            base_pairs.push(p);
        }
        let manifest = make_manifest(&["holdout-lin-A", "holdout-lin-B"]);
        let holdout = holdout_lineages(&manifest);

        let clean = inflate_member(&base_pairs, &preds, &holdout).unwrap();

        // Inject extreme outlier pairs sharing holdout plot lineages (even with distinct pair IDs).
        let mut contaminated = base_pairs.clone();
        for (i, lin) in ["holdout-lin-A", "holdout-lin-B"].iter().enumerate() {
            let p = make_pair(
                &format!("leak-{i}"),
                lin,
                "13001",
                2012,
                (Known::Is(20), Known::Is(2), 1),
                10_000.0,
            );
            preds.insert(p.id, sv(30.0));
            contaminated.push(p);
        }
        let filtered = inflate_member(&contaminated, &preds, &holdout).unwrap();

        assert_eq!(filtered.holdout_lineage_excluded, 2);
        assert_eq!(clean.residual_sd.get().to_bits(), filtered.residual_sd.get().to_bits());
        assert_eq!(clean.k_m.get().to_bits(), filtered.k_m.get().to_bits());
    }

    #[test]
    fn null_same_training_cut() {
        let (panel, n1) = build_synthetic_panel(6, 5);
        let (_, n2) = build_synthetic_panel(6, 5);
        assert_eq!(n1, n2);
        for p in &panel {
            assert_eq!(n1.predict_pair(p).unwrap(), n2.predict_pair(p).unwrap());
        }
    }

    #[test]
    fn null_cells_age_site_origin() {
        let pairs = vec![
            make_pair("a1", "la1", "13001", 2015, (Known::Is(12), Known::Is(2), 1), 10.0),
            make_pair("a2", "la2", "13001", 2015, (Known::Is(14), Known::Is(2), 1), 14.0),
            make_pair("b1", "lb1", "13001", 2015, (Known::Is(11), Known::Is(2), 2), 20.0),
            make_pair("b2", "lb2", "13001", 2015, (Known::Is(13), Known::Is(2), 2), 24.0),
            make_pair("c1", "lc1", "13001", 2015, (Known::Is(25), Known::Is(4), 1), 40.0),
            make_pair("c2", "lc2", "13001", 2015, (Known::Is(29), Known::Is(4), 1), 46.0),
        ];
        let model = null_predict(&pairs, &BTreeSet::new()).unwrap();
        // Age 12, 14 -> class 12/5 = 2, site 2, origin 1 -> mean 12.0.
        assert_eq!(model.exact_cells.get(&(2, 2, 1)).unwrap().mean, 12.0);
        // Age 11, 13 -> class 2, site 2, origin 2 -> mean 22.0.
        assert_eq!(model.exact_cells.get(&(2, 2, 2)).unwrap().mean, 22.0);
        // Age 25, 29 -> class 5, site 4, origin 1 -> mean 43.0.
        assert_eq!(model.exact_cells.get(&(5, 4, 1)).unwrap().mean, 43.0);
    }

    #[test]
    fn null_fallback_counted() {
        let train = vec![
            make_pair("t1", "lt1", "13001", 2015, (Known::Is(20), Known::Is(2), 1), 10.0),
            make_pair("t2", "lt2", "13001", 2015, (Known::Is(22), Known::Is(2), 1), 14.0),
            make_pair("t3", "lt3", "13001", 2015, (Known::Is(23), Known::Is(3), 2), 30.0),
            make_pair("t4", "lt4", "13001", 2015, (Known::Is(24), Known::Is(3), 2), 34.0),
        ];
        let model = null_predict(&train, &BTreeSet::new()).unwrap();
        assert_eq!(model.fallbacks.exact, 4);
        assert_eq!(model.fallbacks.stdage_unknown, 0);

        let panel = vec![
            // Exact match: (4, 2, 1) -> mean 12.0.
            make_pair("p1", "lp1", "13001", 2020, (Known::Is(21), Known::Is(2), 1), 12.0),
            // Pooled origin: (4, 2, 2) absent -> falls back to (4, 2) mean 12.0.
            make_pair("p2", "lp2", "13001", 2020, (Known::Is(21), Known::Is(2), 2), 15.0),
            // Age only: (4, 5, 1) absent -> falls back to age class 4 mean (10+14+30+34)/4 = 22.0.
            make_pair("p3", "lp3", "13001", 2020, (Known::Is(21), Known::Is(5), 1), 20.0),
        ];
        let (preds, counts) = model.predict_panel(&panel).unwrap();
        assert_eq!(counts.exact, 1);
        assert_eq!(counts.pooled_origin, 1);
        assert_eq!(counts.age_only, 1);
        assert_eq!(counts.stdage_unknown, 0);
        assert_eq!(preds.get(&panel[0].id).unwrap().mean.get(), 12.0);
        assert_eq!(preds.get(&panel[1].id).unwrap().mean.get(), 12.0);
        assert_eq!(preds.get(&panel[2].id).unwrap().mean.get(), 22.0);
    }

    #[test]
    fn null_k_hits_80pct_training() {
        let key = test_key("null_k80");
        let mut train = Vec::with_capacity(300);
        for i in 0..300 {
            let age = if i % 2 == 0 { 16 } else { 31 };
            let mean = if i % 2 == 0 { 25.0 } else { 60.0 };
            let sd = if i % 2 == 0 { 3.0 } else { 7.0 };
            train.push(make_pair(
                &format!("nk-{i}"),
                &format!("nkl-{i}"),
                "13001",
                2015,
                (Known::Is(age), Known::Is(2), 1),
                mean + sd * standard_normal(&key, i as u64),
            ));
        }
        let model = null_predict(&train, &BTreeSet::new()).unwrap();
        let covered = (model.achieved_training_coverage * 300.0).round();
        assert!((covered - 240.0).abs() <= 1.0, "covered={covered}");
    }

    #[test]
    fn stdage_unknown_excluded_not_imputed_and_leaves_both_bounds() {
        let (mut panel, null_model) = build_synthetic_panel(12, 4);
        // Add 3 pairs in a brand-new county ("13999") with stdage_y = Unknown(Unrecorded) and huge
        // sentinel outcomes: they must take NO fallback, leave BOTH vs_null and vs_inflated_single,
        // NOT increment SkillTest.clusters, and be counted once in SkillTest.null_cells.stdage_unknown.
        let mut extra_unknown = Vec::new();
        for j in 0..3 {
            extra_unknown.push(make_pair(
                &format!("unk-{j}"),
                &format!("unk-lin-{j}"),
                "13999",
                2020,
                (Known::Unknown(UnknownWhy::Unrecorded), Known::Is(3), 1),
                99_999.0,
            ));
        }
        let mut preds_a = BTreeMap::new();
        let mut single = BTreeMap::new();
        for p in panel.iter().chain(extra_unknown.iter()) {
            // Candidate A beats both null and single cleanly on known pairs, while predicting
            // catastrophically on stdage_unknown pairs (proving those pairs leave vs_inflated_single too!).
            let is_unk = matches!(p.stdage_y, Known::Unknown(_));
            if is_unk {
                preds_a.insert(p.id, NormalLaw::new(sv(0.0), sc(1.0)));
                single.insert(p.id, NormalLaw::new(sv(99_999.0), sc(1.0)));
            } else {
                preds_a.insert(p.id, NormalLaw::new(p.observed_growth, sc(0.5)));
                single.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 2.5), sc(2.0)));
            }
        }
        let c1 = ModelCandidateId(d32("cand-a"));
        let w = [wt(1.0)];
        let ll = [(c1, sv(0.0))];
        let alpha = Ratio::new(1, 20).unwrap();

        let without_unk = skill_test(
            &test_ctl(),
            &SkillTestRequest {
                axis: FluxAxis::DiameterGrowth,
                corpus: CorpusId(d32("corp")),
                panel_digest: SnapshotDigest(d32("panel")),
                panel: &panel,
                candidates: &[SkillCandidateInput {
                    id: c1,
                    predictions: &preds_a,
                }],
                null_model: &null_model,
                inflated_single: &single,
                diagnostics_weights: &w,
                diagnostics_log_liks: &ll,
                total_concluding_hypotheses: None,
                alpha,
            },
        )
        .unwrap();

        panel.extend(extra_unknown);
        let with_unk = skill_test(
            &test_ctl(),
            &SkillTestRequest {
                axis: FluxAxis::DiameterGrowth,
                corpus: CorpusId(d32("corp")),
                panel_digest: SnapshotDigest(d32("panel")),
                panel: &panel,
                candidates: &[SkillCandidateInput {
                    id: c1,
                    predictions: &preds_a,
                }],
                null_model: &null_model,
                inflated_single: &single,
                diagnostics_weights: &w,
                diagnostics_log_liks: &ll,
                total_concluding_hypotheses: None,
                alpha,
            },
        )
        .unwrap();

        assert_eq!(without_unk.skill[0].1.clusters, 12);
        assert_eq!(with_unk.skill[0].1.clusters, 12); // county 13999 excluded!
        for ((_, st_no), (_, st_yes)) in without_unk.skill.iter().zip(with_unk.skill.iter()) {
            assert_eq!(st_yes.null_cells.stdage_unknown, 3);
            assert_eq!(st_yes.null_cells.exact, 48);
            assert_eq!(st_no.vs_null, st_yes.vs_null);
            assert_eq!(st_no.vs_inflated_single, st_yes.vs_inflated_single);
        }
    }

    #[test]
    fn skill_bounds_holm_two_candidates_one_passes_and_order_independent() {
        let (panel, null_model) = build_synthetic_panel(16, 4);
        let c_good = ModelCandidateId(d32("cand-good"));
        let c_bad = ModelCandidateId(d32("cand-bad"));
        let mut p_good = BTreeMap::new();
        let mut p_bad = BTreeMap::new();
        let mut single = BTreeMap::new();
        for p in &panel {
            p_good.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 0.1), sc(0.6)));
            p_bad.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 6.0), sc(5.0)));
            single.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 2.5), sc(2.5)));
        }
        let w = [wt(0.5), wt(0.5)];
        let ll = [(c_good, sv(0.0)), (c_bad, sv(10.0))];
        let alpha = Ratio::new(1, 20).unwrap();

        let fwd = skill_test_detailed(
            &test_ctl(),
            &SkillTestRequest {
                axis: FluxAxis::DiameterGrowth,
                corpus: CorpusId(d32("corp")),
                panel_digest: SnapshotDigest(d32("panel")),
                panel: &panel,
                candidates: &[
                    SkillCandidateInput { id: c_good, predictions: &p_good },
                    SkillCandidateInput { id: c_bad, predictions: &p_bad },
                ],
                null_model: &null_model,
                inflated_single: &single,
                diagnostics_weights: &w,
                diagnostics_log_liks: &ll,
                total_concluding_hypotheses: None,
                alpha,
            },
        )
        .unwrap();
        let rev = skill_test_detailed(
            &test_ctl(),
            &SkillTestRequest {
                axis: FluxAxis::DiameterGrowth,
                corpus: CorpusId(d32("corp")),
                panel_digest: SnapshotDigest(d32("panel")),
                panel: &panel,
                candidates: &[
                    SkillCandidateInput { id: c_bad, predictions: &p_bad },
                    SkillCandidateInput { id: c_good, predictions: &p_good },
                ],
                null_model: &null_model,
                inflated_single: &single,
                diagnostics_weights: &w,
                diagnostics_log_liks: &ll,
                total_concluding_hypotheses: None,
                alpha,
            },
        )
        .unwrap();

        assert_eq!(fwd, rev);
        assert_eq!(fwd.update.preferred, Some(c_good));
        let good_p = fwd.p_values.iter().find(|p| p.candidate == c_good).unwrap();
        let bad_p = fwd.p_values.iter().find(|p| p.candidate == c_bad).unwrap();
        assert!(good_p.holm_rejected);
        assert!(!bad_p.holm_rejected);
        // iut_max_of_four_p exact check.
        let expected_max = good_p
            .crps_vs_null
            .max(good_p.crps_vs_inflated_single)
            .max(good_p.mae_vs_null)
            .max(good_p.mae_vs_inflated_single);
        assert_eq!(good_p.iut_max.to_bits(), expected_max.to_bits());

        // skill_bounds_holm_counts_every_registered_concluding_candidate: inflating m tightens the
        // step-down threshold alpha/m so a borderline candidate only changes via the Holm count.
        let strict_m = skill_test_detailed(
            &test_ctl(),
            &SkillTestRequest {
                axis: FluxAxis::DiameterGrowth,
                corpus: CorpusId(d32("corp")),
                panel_digest: SnapshotDigest(d32("panel")),
                panel: &panel,
                candidates: &[
                    SkillCandidateInput { id: c_good, predictions: &p_good },
                    SkillCandidateInput { id: c_bad, predictions: &p_bad },
                ],
                null_model: &null_model,
                inflated_single: &single,
                diagnostics_weights: &w,
                diagnostics_log_liks: &ll,
                total_concluding_hypotheses: Some(100),
                alpha,
            },
        )
        .unwrap();
        // Lower bound with m=100 is strictly smaller than with m=2.
        let lb_2 = fwd
            .update
            .skill
            .iter()
            .find(|(id, st)| *id == c_good && st.score == Score::Crps)
            .unwrap()
            .1
            .vs_null
            .lower_95_holm;
        let lb_100 = strict_m
            .update
            .skill
            .iter()
            .find(|(id, st)| *id == c_good && st.score == Score::Crps)
            .unwrap()
            .1
            .vs_null
            .lower_95_holm;
        assert!(lb_100 < lb_2);
    }

    #[test]
    fn preferred_needs_both_bounds_and_preferred_family_unsupported_refused() {
        let (panel, null_model) = build_synthetic_panel(14, 4);
        let c1 = ModelCandidateId(d32("cand-one"));
        let mut p_c1 = BTreeMap::new();
        let mut single = BTreeMap::new();
        for p in &panel {
            // Candidate beats null on CRPS and MAE, and beats single on CRPS (tighter SD),
            // but has the SAME mean as single -> fails vs_inflated_single on MAE!
            p_c1.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 1.0), sc(0.8)));
            single.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 1.0), sc(4.0)));
        }
        // Extreme diagnostic ESS/N and log_bf MUST NOT promote preferred (INV-GROW-14).
        let w = [
            NonNegativeWeight::from_ratio(Ratio::new(999, 1000).unwrap()).unwrap(),
            NonNegativeWeight::from_ratio(Ratio::new(1, 1000).unwrap()).unwrap(),
        ];
        let ll = [(c1, sv(500.0)), (ModelCandidateId(d32("other")), sv(0.0))];
        let update = skill_test(
            &test_ctl(),
            &SkillTestRequest {
                axis: FluxAxis::DiameterGrowth,
                corpus: CorpusId(d32("corp")),
                panel_digest: SnapshotDigest(d32("panel")),
                panel: &panel,
                candidates: &[SkillCandidateInput { id: c1, predictions: &p_c1 }],
                null_model: &null_model,
                inflated_single: &single,
                diagnostics_weights: &w,
                diagnostics_log_liks: &ll,
                total_concluding_hypotheses: None,
                alpha: Ratio::new(1, 20).unwrap(),
            },
        )
        .unwrap();

        assert_eq!(update.preferred, None);
        // one_skilltest_per_score + FMT-BELIEF-1 round-trip preserving Score and NullCellCounts.
        assert_eq!(update.skill.len(), 2);
        assert_eq!(update.skill[0].1.score, Score::Crps);
        assert_eq!(update.skill[1].1.score, Score::Mae);
        let bytes = fmt_belief::encode(&update).unwrap();
        let rt: FamilyUpdate = fmt_belief::decode(&bytes).unwrap();
        assert_eq!(rt, update);

        // Requesting preferred without passing bounds refuses FFOREST-REF-712, exit 3.
        let err = require_preferred_family(&update, c1).unwrap_err();
        assert_eq!(err.code(), REF_712);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn single_member_lowest_training_score() {
        let train = vec![
            make_pair("s1", "ls1", "13001", 2014, (Known::Is(20), Known::Is(2), 1), 10.0),
            make_pair("s2", "ls2", "13001", 2014, (Known::Is(20), Known::Is(2), 1), 20.0),
        ];
        let c_lo = ModelCandidateId(Digest32([1u8; 32]));
        let c_hi = ModelCandidateId(Digest32([2u8; 32]));
        // c_lo has slightly larger MAE (1.5 vs 1.0) but much sharper calibrated SD (lower CRPS).
        let mut p_lo = BTreeMap::new();
        let mut p_hi = BTreeMap::new();
        for p in &train {
            p_lo.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 1.5), sc(1.0)));
            p_hi.insert(p.id, NormalLaw::new(sv(p.observed_growth.get() + 1.0), sc(6.0)));
        }
        let cands = vec![(c_hi, p_hi.clone()), (c_lo, p_lo.clone())];
        let by_crps = select_single(&cands, &train, &BTreeSet::new(), Score::Crps).unwrap();
        let by_mae = select_single(&cands, &train, &BTreeSet::new(), Score::Mae).unwrap();
        assert_eq!(by_crps.candidate, c_lo);
        assert_eq!(by_mae.candidate, c_hi);

        // Exact tie breaks to smaller ModelCandidateId.
        let tie = vec![(c_hi, p_lo.clone()), (c_lo, p_lo)];
        assert_eq!(
            select_single(&tie, &train, &BTreeSet::new(), Score::Mae)
                .unwrap()
                .candidate,
            c_lo
        );
    }

    #[test]
    fn pilot_sigma_relative_reduction() {
        let train = vec![
            make_pair("p1", "l1", "13001", 2012, (Known::Is(20), Known::Is(2), 1), 10.0),
            make_pair("p2", "l2", "13001", 2014, (Known::Is(20), Known::Is(2), 1), 14.0),
            make_pair("p3", "l3", "13003", 2013, (Known::Is(20), Known::Is(2), 1), 20.0),
            make_pair("p4", "l4", "13003", 2014, (Known::Is(20), Known::Is(2), 1), 24.0),
            // Post-2014 pair MUST be excluded from the pre-2015 pilot.
            make_pair("p5", "l5", "13005", 2018, (Known::Is(20), Known::Is(2), 1), 500.0),
        ];
        let null_model = null_predict(&train[..4], &BTreeSet::new()).unwrap();
        let mut preds = BTreeMap::new();
        // County 13001: null mean = 17, errors |10-17|=7, |14-17|=3 -> mean null MAE = 5.0;
        // candidate errors = 1.0 -> relative reduction = 1 - 1/5 = 0.8.
        preds.insert(train[0].id, NormalLaw::new(sv(11.0), sc(1.0)));
        preds.insert(train[1].id, NormalLaw::new(sv(13.0), sc(1.0)));
        // County 13003: null mean = 17, errors |20-17|=3, |24-17|=7 -> mean null MAE = 5.0;
        // candidate errors = 3.0 -> relative reduction = 1 - 3/5 = 0.4.
        preds.insert(train[2].id, NormalLaw::new(sv(17.0), sc(1.0)));
        preds.insert(train[3].id, NormalLaw::new(sv(21.0), sc(1.0)));
        preds.insert(train[4].id, NormalLaw::new(sv(0.0), sc(1.0)));

        let pilot = pilot_sigma(&train, &preds, &null_model, &BTreeSet::new()).unwrap();
        assert_eq!(pilot.pairs, 4);
        assert_eq!(pilot.counties, 2);
        // Sample SD of [0.8, 0.4] is sqrt((0.2^2 + 0.2^2)/1) = sqrt(0.08) = 0.282842712474619.
        assert!((pilot.mae - det::sqrt(0.08)).abs() < 1e-12);
        assert!(pilot.crps.is_finite() && pilot.crps > 0.0);

        let (md1, sha1) = format_open_grow_12_adr(&pilot, CorpusId(d32("c")), ModelCandidateId(d32("m")));
        let (md2, sha2) = format_open_grow_12_adr(&pilot, CorpusId(d32("c")), ModelCandidateId(d32("m")));
        assert_eq!(md1, md2);
        assert_eq!(sha1, sha2);
    }

    #[test]
    fn candidate_id_reformed_with_k_m_lineage_set_and_717_refusal() {
        let form = FormSpecHash(d32("form-mfia-v1"));
        let fit = d32("fit-receipt-1");
        let l1 = d32("lin-1");
        let l2 = d32("lin-2");
        let l3 = d32("lin-3");

        let provisional = reform_candidate_id(form, fit, None, &[l1, l2], None).unwrap();
        let reformed =
            reform_candidate_id(form, fit, Some(sc(1.15)), &[l1, l2], None).unwrap();
        assert_ne!(provisional, reformed);

        // Permuting or repeating lineages leaves ID identical; adding one distinct lineage changes it.
        let permuted =
            reform_candidate_id(form, fit, Some(sc(1.15)), &[l2, l1, l2], None).unwrap();
        assert_eq!(reformed, permuted);
        let extended =
            reform_candidate_id(form, fit, Some(sc(1.15)), &[l1, l2, l3], None).unwrap();
        assert_ne!(reformed, extended);

        // lineage_set_digest matches derive_key("FMT-FIAPAIR-1/lineage-set") over sorted P-8 array.
        let mut sorted = [l1, l2];
        sorted.sort_by_key(|a| a.0);
        let manual_bytes =
            canonical::encode(&Value::Array(sorted.iter().map(Canonical::to_value).collect()))
                .unwrap();
        assert_eq!(
            lineage_set_digest(&[l2, l1, l1]).unwrap(),
            Digest32::derive("FMT-FIAPAIR-1/lineage-set", &manual_bytes)
        );

        // Intersecting FiaHoldoutManifest refuses FFOREST-REF-717, exit 3.
        let manifest = make_manifest(&["lin-2"]);
        let err =
            reform_candidate_id(form, fit, Some(sc(1.15)), &[l1, l2], Some(&manifest)).unwrap_err();
        assert_eq!(err.code(), REF_717);
        assert_eq!(err.exit().0, 3);

        let mut edited = manifest;
        edited.entries.clear();
        assert_eq!(
            reform_candidate_id(form, fit, Some(sc(1.15)), &[l1, l2], Some(&edited))
                .unwrap_err()
                .code(),
            fforest_core::refusal::REF_218
        );
    }

    #[test]
    fn no_k4_import() {
        let cargo_toml = include_str!("../../Cargo.toml");
        assert!(!cargo_toml.contains("fforest-verify"));
        assert!(!cargo_toml.contains("fforest-gym"));
    }
}
