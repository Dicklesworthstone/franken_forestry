//! County-cluster CR1 sandwich covariance and Wald statistics (`BD-167`, `B3D-WP-05a-46`).
//!
//! Computes `V_CR1 = (G / (G - 1)) * B * (Σ_{c=1}^G s_c s_c^T) * B^T` in canonical ascending
//! `Fips` order with fixed-order `f64` accumulation so cluster covariances are independent of
//! input pair order.

use super::math::{invert_matrix, solve_linear};
use fforest_core::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::Fips;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use std::collections::BTreeMap;

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn square(dim: usize, entries: &[f64]) -> bool {
    dim != 0 && dim.checked_mul(dim) == Some(entries.len()) && entries.iter().all(|v| v.is_finite())
}

/// Square dense `dim × dim` matrix in row-major order.
#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub dim: usize,
    pub entries: Vec<f64>,
}

impl Matrix {
    /// Validate dimensions and finiteness of a dense square matrix.
    #[allow(clippy::result_large_err)]
    pub fn validated(self) -> Result<Self, Refusal> {
        if !square(self.dim, &self.entries) {
            return Err(ref_218("growth.fit.cluster.invalid_matrix"));
        }
        Ok(self)
    }

    #[inline]
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.entries[r * self.dim + c]
    }
}

/// Parameter vector wrapped in a domain type (`INV-UNIT-1`).
#[derive(Clone, Debug, PartialEq)]
pub struct ParamVector(pub Vec<f64>);

/// County-indexed score vectors summed within each `Fips` cluster.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CountyScoreMap(pub BTreeMap<Fips, Vec<f64>>);

/// CR1 county-cluster sandwich covariance matrix (`B3D-WP-05a-46`, `FMT-FITREC-1`).
#[derive(Clone, Debug, PartialEq)]
pub struct Cr1Covariance {
    pub dim: usize,
    pub clusters: u32,
    pub entries: Vec<f64>,
}

impl Cr1Covariance {
    /// Estimates may be singular, including an all-zero covariance. Check
    /// the shape first since the fields can be changed after decoding.
    #[allow(clippy::result_large_err)]
    pub(super) fn check(&self) -> Result<(), Refusal> {
        if self.clusters < 2 || !square(self.dim, &self.entries) {
            return Err(ref_218("growth.fit.cluster.invalid_cr1_cov"));
        }
        for i in 0..self.dim {
            if self.get(i, i) < 0. || (0..i).any(|j| self.get(i, j) != self.get(j, i)) {
                return Err(ref_218("growth.fit.cluster.invalid_cr1_cov"));
            }
        }
        Ok(())
    }

    /// Validate dimensions, cluster count, symmetry and nonnegative variances.
    #[allow(clippy::result_large_err)]
    pub fn validated(self) -> Result<Self, Refusal> {
        self.check()?;
        Ok(self)
    }

    #[inline]
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.entries[r * self.dim + c]
    }

    /// Cluster-robust standard error for parameter `idx` (`sqrt(V[idx, idx])`).
    #[allow(clippy::result_large_err)]
    pub fn se(&self, idx: usize) -> Result<f64, Refusal> {
        self.check()?;
        if idx >= self.dim {
            return Err(ref_218("growth.fit.cluster.se_index"));
        }
        Ok(det::sqrt(self.get(idx, idx)))
    }

    /// Leading `sub_dim × sub_dim` principal submatrix (for example, extracting `β` from `(β, ln σ_ζ)`).
    #[allow(clippy::result_large_err)]
    pub fn submatrix(&self, sub_dim: usize) -> Result<Self, Refusal> {
        self.check()?;
        if sub_dim == 0 || sub_dim > self.dim {
            return Err(ref_218("growth.fit.cluster.submatrix_dim"));
        }
        let mut out = Vec::with_capacity(sub_dim * sub_dim);
        for r in 0..sub_dim {
            for c in 0..sub_dim {
                out.push(self.get(r, c));
            }
        }
        Self {
            dim: sub_dim,
            clusters: self.clusters,
            entries: out,
        }
        .validated()
    }

    /// Exact quadratic form `(estimate - target)^T V^{-1} (estimate - target)` (Wald χ² statistic).
    #[allow(clippy::result_large_err)]
    pub fn wald_stat(&self, estimate: &ParamVector, target: &ParamVector) -> Result<f64, Refusal> {
        self.check()?;
        if estimate.0.len() != self.dim || target.0.len() != self.dim {
            return Err(ref_218("growth.fit.cluster.wald_dim"));
        }
        let diff: Vec<f64> = estimate
            .0
            .iter()
            .zip(&target.0)
            .map(|(a, b)| a - b)
            .collect();
        let sol = solve_linear(self.dim, &self.entries, &diff)
            .ok_or_else(|| ref_218("growth.fit.cluster.wald_singular"))?;
        let mut w = 0.0_f64;
        for i in 0..self.dim {
            w += diff[i] * sol[i];
        }
        if !w.is_finite() || w < -1e-12 {
            return Err(ref_218("growth.fit.cluster.wald_invalid"));
        }
        Ok(w.max(0.0))
    }
}

impl Canonical for Cr1Covariance {
    fn to_value(&self) -> Value {
        obj([
            ("clusters", self.clusters.to_value()),
            ("dim", (self.dim as u64).to_value()),
            ("entries", self.entries.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["clusters", "dim", "entries"])?;
        let dim = usize::try_from(u64::from_value(value.get("dim").expect("checked"))?)
            .map_err(|_| CanonicalError::new(0, "Cr1Covariance dimension out of range"))?;
        let clusters = u32::from_value(value.get("clusters").expect("checked"))?;
        let entries = Vec::<f64>::from_value(value.get("entries").expect("checked"))?;
        Self {
            dim,
            clusters,
            entries,
        }
        .validated()
        .map_err(|_| CanonicalError::new(0, "invalid Cr1Covariance"))
    }
}

/// Compute CR1 county-cluster covariance `V_CR1 = (G / (G - 1)) * B * M * B^T` (`B3D-WP-05a-46`).
///
/// `bread` is `(-H)^{-1}` (inverse negative Hessian), and `scores` holds the county-summed score
/// vectors keyed by `Fips` (iterated in canonical ascending `Fips` order).
#[allow(clippy::result_large_err)]
pub fn cr1(bread: &Matrix, scores: &CountyScoreMap) -> Result<Cr1Covariance, Refusal> {
    let dim = bread.dim;
    if !square(dim, &bread.entries) {
        return Err(ref_218("growth.fit.cluster.invalid_matrix"));
    }
    let g = scores.0.len();
    if g < 2 {
        return Err(ref_218("growth.fit.cluster.too_few_clusters"));
    }
    let clusters = u32::try_from(g).map_err(|_| ref_218("growth.fit.cluster.cluster_overflow"))?;

    let mut meat = vec![0.0_f64; dim * dim];
    for s in scores.0.values() {
        if s.len() != dim || !s.iter().all(|v| v.is_finite()) {
            return Err(ref_218("growth.fit.cluster.score_dim"));
        }
        for r in 0..dim {
            for c in 0..dim {
                meat[r * dim + c] += s[r] * s[c];
            }
        }
    }

    // tmp = B * M
    let mut tmp = vec![0.0_f64; dim * dim];
    for r in 0..dim {
        for c in 0..dim {
            let mut acc = 0.0_f64;
            for k in 0..dim {
                acc += bread.get(r, k) * meat[k * dim + c];
            }
            tmp[r * dim + c] = acc;
        }
    }

    // out = (G / (G - 1)) * tmp * B^T, symmetrized.
    let scale = (g as f64) / ((g - 1) as f64);
    let mut out = vec![0.0_f64; dim * dim];
    for r in 0..dim {
        for c in 0..dim {
            let mut acc = 0.0_f64;
            for k in 0..dim {
                acc += tmp[r * dim + k] * bread.get(c, k);
            }
            out[r * dim + c] = scale * acc;
        }
    }
    for r in 0..dim {
        for c in (r + 1)..dim {
            let avg = 0.5 * (out[r * dim + c] + out[c * dim + r]);
            out[r * dim + c] = avg;
            out[c * dim + r] = avg;
        }
    }

    Cr1Covariance {
        dim,
        clusters,
        entries: out,
    }
    .validated()
}

/// Invert negative Hessian `-H` into the sandwich bread matrix `B = (-H)^{-1}`.
#[allow(clippy::result_large_err)]
pub(crate) fn bread_from_neg_hessian(dim: usize, neg_hessian: &[f64]) -> Result<Matrix, Refusal> {
    let inv = invert_matrix(dim, neg_hessian)
        .ok_or_else(|| ref_218("growth.fit.cluster.singular_hessian"))?;
    Matrix { dim, entries: inv }.validated()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cr1_kat() {
        // Clusters {1, 3}, {2, 6}, {4, 8}: mean = 4.0, n = 6, bread = 1/6,
        // county score sums = (-4, 0, 4), CR1 = (3/2) * 32 / 36 = 4/3 = 1.3333..., SE = 1.1547...
        let bread = Matrix {
            dim: 1,
            entries: vec![1.0 / 6.0],
        }
        .validated()
        .unwrap();
        let mut map = BTreeMap::new();
        map.insert(Fips::new("48001").unwrap(), vec![-4.0]);
        map.insert(Fips::new("48003").unwrap(), vec![0.0]);
        map.insert(Fips::new("48005").unwrap(), vec![4.0]);
        let cov = cr1(&bread, &CountyScoreMap(map)).unwrap();
        assert_eq!(cov.clusters, 3);
        let var = cov.get(0, 0);
        let se = cov.se(0).unwrap();
        assert!((var - (4.0 / 3.0)).abs() < 1e-12, "var={var}");
        assert!((se - (4.0_f64 / 3.0).sqrt()).abs() < 1e-12, "se={se}");
        assert!((var - 1.3333333333333333).abs() < 1e-4);
        assert!((se - 1.1547005383792515).abs() < 1e-4);
    }

    #[test]
    fn cr1_matches_main_dgp_spread() {
        use crate::fit::recovery::cached_main_reps_0_to_9;

        let reports = cached_main_reps_0_to_9();
        assert_eq!(reports.len(), 10);
        let b1s: Vec<f64> = reports.iter().map(|r| r.growth_fit.beta[1]).collect();
        let mean_b1 = b1s.iter().sum::<f64>() / (b1s.len() as f64);
        let emp_var = b1s
            .iter()
            .map(|&v| (v - mean_b1) * (v - mean_b1))
            .sum::<f64>()
            / ((b1s.len() - 1) as f64);
        let emp_sd = det::sqrt(emp_var);
        let mean_cr1_se = reports
            .iter()
            .map(|r| r.growth_fit.cov_cr1.as_ref().unwrap().se(1).unwrap())
            .sum::<f64>()
            / (reports.len() as f64);
        let rel_diff = (mean_cr1_se - emp_sd).abs() / emp_sd.max(1e-12);
        assert!(
            rel_diff <= 0.30,
            "mean CR1 SE of β_1 ({mean_cr1_se}) not within 30% of empirical SD ({emp_sd}); rel_diff={rel_diff}"
        );
    }
}
