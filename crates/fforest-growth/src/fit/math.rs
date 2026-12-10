//! Deterministic numerical primitives for `fforest-growth::fit` (`BD-167`, `B3D-WP-05a-46`).
//!
//! All elementary functions route through `fforest_core::lift::det` (L-02) and IEEE-754
//! arithmetic (`+`, `-`, `*`, `/`, `mul_add`, `sqrt`), guaranteeing bitwise-portable quadrature
//! nodes, normal CDF/inverse-CDF evaluations, and fixed-order linear algebra across ISAs.

use fforest_core::lift::det;
use std::f64::consts::{FRAC_1_SQRT_2, PI};

/// `1 / sqrt(2 * pi)`.
pub(crate) const INV_SQRT_2PI: f64 = 0.398_942_280_401_432_7;
/// `1 / sqrt(pi)`.
const INV_SQRT_PI: f64 = 0.564_189_583_547_756_3;
/// `sqrt(2)`.
const SQRT_2: f64 = std::f64::consts::SQRT_2;
/// `pi^(-1/4)` for normalized Hermite polynomial recurrence.
const PI_NEG_QUARTER: f64 = 0.751_125_544_464_942_5;

// Cody (1969) rational minimax coefficients for erf / erfcx (public domain, Netlib SLATEC calerf).
const CODY_A: [f64; 5] = [
    3.161_123_743_870_565_6e00,
    1.138_641_541_510_501_6e02,
    3.774_852_376_853_02e2,
    3.209_377_589_138_469_5e03,
    1.857_777_061_846_031_5e-1,
];
const CODY_B: [f64; 4] = [
    2.360_129_095_234_412e01,
    2.440_246_379_344_441_7e02,
    1.282_616_526_077_372_3e03,
    2.844_236_833_439_171e3,
];
const CODY_C: [f64; 9] = [
    5.641_884_969_886_701e-1,
    8.883_149_794_388_376e00,
    6.611_919_063_714_163e01,
    2.986_351_381_974_001e2,
    8.819_522_212_417_69e2,
    1.712_047_612_634_070_6e03,
    2.051_078_377_826_071_5e03,
    1.230_339_354_797_997_2e03,
    2.153_115_354_744_038_5e-8,
];
const CODY_D: [f64; 8] = [
    1.574_492_611_070_983_5e01,
    1.176_939_508_913_125e02,
    5.371_811_018_620_099e02,
    1.621_389_574_566_690_2e03,
    3.290_799_235_733_459_6e03,
    4.362_619_090_143_247e03,
    3.439_367_674_143_721_6e03,
    1.230_339_354_803_749_4e03,
];
const CODY_P: [f64; 6] = [
    3.053_266_349_612_323_4e-1,
    3.603_448_999_498_044_4e-1,
    1.257_817_261_112_292_5e-1,
    1.608_378_514_874_228e-2,
    6.587_491_615_298_378e-4,
    1.631_538_713_730_209_8e-2,
];
const CODY_Q: [f64; 5] = [
    2.568_520_192_289_822,
    1.872_952_849_923_460_5e00,
    5.279_051_029_514_284e-1,
    6.051_834_131_244_132e-2,
    2.335_204_976_268_692e-3,
];

/// Evaluate `erf(ax)` for `0 <= ax <= 0.46875` via Cody (1969) rational minimax (zero `exp` calls).
#[inline]
fn erf_cody_small(ax: f64) -> f64 {
    let ysq = ax * ax;
    let mut xnum = CODY_A[4] * ysq;
    let mut xden = ysq;
    for i in 0..3 {
        xnum = (xnum + CODY_A[i]) * ysq;
        xden = (xden + CODY_B[i]) * ysq;
    }
    ax * (xnum + CODY_A[3]) / (xden + CODY_B[3])
}

/// Evaluate `erfcx(ax) = exp(ax^2) * erfc(ax)` for `ax > 0.46875` via Cody (1969) (zero `exp` calls).
#[inline]
fn erfcx_cody_ge_thresh(ax: f64) -> f64 {
    if ax <= 4.0 {
        let mut xnum = CODY_C[8] * ax;
        let mut xden = ax;
        for i in 0..7 {
            xnum = (xnum + CODY_C[i]) * ax;
            xden = (xden + CODY_D[i]) * ax;
        }
        (xnum + CODY_C[7]) / (xden + CODY_D[7])
    } else {
        let ysq = 1.0 / (ax * ax);
        let mut xnum = CODY_P[5] * ysq;
        let mut xden = ysq;
        for i in 0..4 {
            xnum = (xnum + CODY_P[i]) * ysq;
            xden = (xden + CODY_Q[i]) * ysq;
        }
        (INV_SQRT_PI - ysq * (xnum + CODY_P[4]) / (xden + CODY_Q[4])) / ax
    }
}

/// Evaluate `erfc(ax)` for `ax >= 0` reusing precomputed `exp_neg_ax2 = det::exp(-ax * ax)`.
#[inline]
fn erfc_nonneg_with_exp(ax: f64, exp_neg_ax2: f64) -> f64 {
    if ax <= 0.46875 {
        1.0 - erf_cody_small(ax)
    } else {
        exp_neg_ax2 * erfcx_cody_ge_thresh(ax)
    }
}

/// Standard normal PDF `φ(z)` via `lift::det::exp`.
#[inline]
pub(crate) fn normal_pdf(z: f64) -> f64 {
    INV_SQRT_2PI * det::exp(-0.5 * z * z)
}

/// Standard normal CDF `Φ(z)` via `lift::det::erfc`.
#[inline]
pub(crate) fn normal_cdf(z: f64) -> f64 {
    0.5 * det::erfc(-z * FRAC_1_SQRT_2)
}

/// Cancellation-free `Φ(z_hi) - Φ(z_lo)` for `z_hi >= z_lo`, using precomputed
/// `e_lo = det::exp(-0.5 * z_lo^2)` and `e_hi = det::exp(-0.5 * z_hi^2)` (zero extra `exp`).
#[inline]
fn normal_interval_from_exps(z_lo: f64, z_hi: f64, e_lo: f64, e_hi: f64) -> f64 {
    if z_lo >= 0.0 {
        let a_lo = z_lo * FRAC_1_SQRT_2;
        let a_hi = z_hi * FRAC_1_SQRT_2;
        let diff = erfc_nonneg_with_exp(a_lo, e_lo) - erfc_nonneg_with_exp(a_hi, e_hi);
        (0.5 * diff).max(0.0)
    } else if z_hi <= 0.0 {
        let a_hi = (-z_hi) * FRAC_1_SQRT_2;
        let a_lo = (-z_lo) * FRAC_1_SQRT_2;
        let diff = erfc_nonneg_with_exp(a_hi, e_hi) - erfc_nonneg_with_exp(a_lo, e_lo);
        (0.5 * diff).max(0.0)
    } else {
        // z_lo < 0 < z_hi: Φ(z_hi) - Φ(z_lo) = 1 - 0.5*(erfc(z_hi/√2) + erfc(-z_lo/√2))
        // When both are small, use 0.5*(erf(z_hi/√2) + erf(-z_lo/√2)) to avoid cancellation.
        let a_hi = z_hi * FRAC_1_SQRT_2;
        let a_lo = (-z_lo) * FRAC_1_SQRT_2;
        let p_hi = if a_hi <= 0.46875 {
            erf_cody_small(a_hi)
        } else {
            1.0 - e_hi * erfcx_cody_ge_thresh(a_hi)
        };
        let p_lo = if a_lo <= 0.46875 {
            erf_cody_small(a_lo)
        } else {
            1.0 - e_lo * erfcx_cody_ge_thresh(a_lo)
        };
        (0.5 * (p_hi + p_lo)).max(0.0)
    }
}

/// Endpoint interval probability `P(o | D*) = Φ((o + h - D*)/σ) - Φ((o - h - D*)/σ)`
/// (`B3D-WP-05a-46`, §14.1).
#[inline]
pub(crate) fn endpoint_interval_prob(o: f64, h: f64, d_star: f64, sigma: f64) -> f64 {
    let inv_s = 1.0 / sigma;
    let z_lo = (o - h - d_star) * inv_s;
    let z_hi = (o + h - d_star) * inv_s;
    if z_hi < -35.0 || z_lo > 35.0 {
        return 0.0;
    }
    let e_lo = det::exp(-0.5 * z_lo * z_lo);
    let e_hi = det::exp(-0.5 * z_hi * z_hi);
    normal_interval_from_exps(z_lo, z_hi, e_lo, e_hi)
}

/// Endpoint interval probability and its first two exact derivatives with respect to `D*`:
/// `(P, ∂P/∂D*, ∂²P/∂D*²)` using only two `lift::det::exp` evaluations.
#[inline]
pub(crate) fn endpoint_prob_and_derivs(
    o: f64,
    h: f64,
    d_star: f64,
    inv_sigma: f64,
) -> (f64, f64, f64) {
    let z_lo = (o - h - d_star) * inv_sigma;
    let z_hi = (o + h - d_star) * inv_sigma;
    let e_lo = det::exp(-0.5 * z_lo * z_lo);
    let e_hi = det::exp(-0.5 * z_hi * z_hi);
    let p = normal_interval_from_exps(z_lo, z_hi, e_lo, e_hi);
    let phi_lo = INV_SQRT_2PI * e_lo;
    let phi_hi = INV_SQRT_2PI * e_hi;
    let dp_dd = -(phi_hi - phi_lo) * inv_sigma;
    let d2p_dd2 = -(z_hi * phi_hi - z_lo * phi_lo) * (inv_sigma * inv_sigma);
    (p, dp_dd, d2p_dd2)
}

/// Deterministic inverse standard normal CDF `Φ⁻¹(u)` for `u ∈ (0, 1)` built exclusively from
/// IEEE-754 arithmetic and `lift::det::{ln, sqrt, erfc, exp}` (Acklam rational core + 2 Newton
/// polish iterations; accuracy `< 1e-15`).
pub(crate) fn normal_inv(u: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e01,
        2.209_460_984_245_205e02,
        -2.759_285_104_469_687e02,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e01,
        2.506_628_277_459_239e00,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e01,
        1.615_858_368_580_409e02,
        -1.556_989_798_598_866e02,
        6.680_131_188_771_972e01,
        -1.328_068_155_288_572e01,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-03,
        -3.223_964_580_411_365e-01,
        -2.400_758_277_161_838e00,
        -2.549_732_539_343_734e00,
        4.374_664_141_464_968e00,
        2.938_163_982_698_783e00,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-03,
        3.224_671_290_700_398e-01,
        2.445_134_137_142_996e00,
        3.754_408_661_907_416e00,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    let p = u.clamp(1e-16, 1.0 - 1e-16);
    let mut x = if p < P_LOW {
        let q = det::sqrt(-2.0 * det::ln(p));
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = det::sqrt(-2.0 * det::ln(1.0 - p));
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };

    // Two deterministic Newton polish steps against `lift::det::erfc` / `lift::det::exp`.
    for _ in 0..2 {
        let err = normal_cdf(x) - p;
        let pdf = normal_pdf(x);
        if pdf > 1e-300 {
            x -= err / pdf;
        }
    }
    x
}

/// Deterministic 48-node Gauss–Legendre nodes and weights on `[-1, 1]` (`B3D-WP-05a-46`).
/// Exact symmetric construction via Newton's method on the Legendre three-term recurrence.
pub(crate) fn gl48_nodes_weights() -> ([f64; 48], [f64; 48]) {
    const N: usize = 48;
    let mut xs = [0.0_f64; N];
    let mut ws = [0.0_f64; N];
    let half = N / 2;
    let nf = N as f64;
    for i in 0..half {
        let mut z = det::cos(PI * (i as f64 + 0.75) / (nf + 0.5));
        let mut pp = 1.0_f64;
        for _ in 0..14 {
            let mut p1 = 1.0_f64;
            let mut p2 = 0.0_f64;
            for j in 1..=N {
                let jf = j as f64;
                let p3 = p2;
                p2 = p1;
                p1 = ((2.0 * jf - 1.0) * z * p2 - (jf - 1.0) * p3) / jf;
            }
            pp = nf * (z * p1 - p2) / (z * z - 1.0);
            let dz = p1 / pp;
            z -= dz;
            if dz.abs() < 1e-16 {
                break;
            }
        }
        let w = 2.0 / ((1.0 - z * z) * pp * pp);
        xs[i] = -z;
        xs[N - 1 - i] = z;
        ws[i] = w;
        ws[N - 1 - i] = w;
    }
    (xs, ws)
}

/// Deterministic 32-node standard-normal Gauss–Hermite nodes and weights (`B3D-WP-05a-46`):
/// `E[f(Z)] ≈ Σ_j w_j f(z_j)` for `Z ~ N(0, 1)`, strictly ascending in `z_j`, `Σ w_j = 1`.
pub(crate) fn gh32_normal_nodes_weights() -> ([f64; 32], [f64; 32]) {
    const N: usize = 32;
    let mut t_nodes = [0.0_f64; N];
    let mut w_phys = [0.0_f64; N];
    let half = N / 2;
    let nf = N as f64;
    let mut z = 0.0_f64;
    for i in 0..half {
        if i == 0 {
            let two_n_plus_1 = 2.0 * nf + 1.0;
            z = det::sqrt(two_n_plus_1) - 1.85575 * det::pow(two_n_plus_1, -1.0 / 6.0);
        } else if i == 1 {
            z -= 1.14 * det::pow(nf, 0.426) / z;
        } else if i == 2 {
            z = 1.86 * z - 0.86 * t_nodes[N - 1];
        } else if i == 3 {
            z = 1.91 * z - 0.91 * t_nodes[N - 2];
        } else {
            z = 2.0 * z - t_nodes[N - i + 1];
        }
        let mut pp = 1.0_f64;
        for _ in 0..24 {
            let mut p1 = PI_NEG_QUARTER;
            let mut p2 = 0.0_f64;
            for j in 1..=N {
                let jf = j as f64;
                let p3 = p2;
                p2 = p1;
                p1 = z * det::sqrt(2.0 / jf) * p2 - det::sqrt((jf - 1.0) / jf) * p3;
            }
            pp = det::sqrt(2.0 * nf) * p2;
            let dz = p1 / pp;
            z -= dz;
            if dz.abs() < 1e-15 {
                break;
            }
        }
        let w = 2.0 / (pp * pp);
        t_nodes[N - 1 - i] = z;
        t_nodes[i] = -z;
        w_phys[N - 1 - i] = w;
        w_phys[i] = w;
    }
    let mut z_norm = [0.0_f64; N];
    let mut w_norm = [0.0_f64; N];
    for i in 0..N {
        z_norm[i] = SQRT_2 * t_nodes[i];
        w_norm[i] = w_phys[i] * INV_SQRT_PI;
    }
    (z_norm, w_norm)
}

/// Deterministic Gaussian elimination with partial pivoting solving `A x = b` for small dense `k×k`.
pub(crate) fn solve_linear(dim: usize, a_flat: &[f64], b: &[f64]) -> Option<Vec<f64>> {
    if dim == 0 || a_flat.len() != dim * dim || b.len() != dim {
        return None;
    }
    let mut aug = vec![0.0_f64; dim * (dim + 1)];
    let mut max_entry = 0.0_f64;
    for r in 0..dim {
        for c in 0..dim {
            let v = a_flat[r * dim + c];
            if !v.is_finite() {
                return None;
            }
            let av = v.abs();
            if av > max_entry {
                max_entry = av;
            }
            aug[r * (dim + 1) + c] = v;
        }
        if !b[r].is_finite() {
            return None;
        }
        aug[r * (dim + 1) + dim] = b[r];
    }
    if max_entry == 0.0 {
        return None;
    }
    let piv_tol = 1e-12 * max_entry;

    for col in 0..dim {
        let mut pivot_row = col;
        let mut pivot_abs = aug[col * (dim + 1) + col].abs();
        for r in (col + 1)..dim {
            let v = aug[r * (dim + 1) + col].abs();
            if v > pivot_abs {
                pivot_abs = v;
                pivot_row = r;
            }
        }
        if pivot_abs <= piv_tol || !pivot_abs.is_finite() {
            return None;
        }
        if pivot_row != col {
            for c in col..=dim {
                aug.swap(col * (dim + 1) + c, pivot_row * (dim + 1) + c);
            }
        }
        let piv = aug[col * (dim + 1) + col];
        for r in (col + 1)..dim {
            let factor = aug[r * (dim + 1) + col] / piv;
            aug[r * (dim + 1) + col] = 0.0;
            for c in (col + 1)..=dim {
                aug[r * (dim + 1) + c] -= factor * aug[col * (dim + 1) + c];
            }
        }
    }

    let mut x = vec![0.0_f64; dim];
    for r in (0..dim).rev() {
        let mut sum = aug[r * (dim + 1) + dim];
        for c in (r + 1)..dim {
            sum -= aug[r * (dim + 1) + c] * x[c];
        }
        let diag = aug[r * (dim + 1) + r];
        if diag.abs() <= piv_tol {
            return None;
        }
        let xi = sum / diag;
        if !xi.is_finite() {
            return None;
        }
        x[r] = xi;
    }
    Some(x)
}

/// Deterministic Gauss–Jordan matrix inverse for small dense `k×k` matrices.
pub(crate) fn invert_matrix(dim: usize, a_flat: &[f64]) -> Option<Vec<f64>> {
    if dim == 0 || a_flat.len() != dim * dim {
        return None;
    }
    let cols = 2 * dim;
    let mut aug = vec![0.0_f64; dim * cols];
    let mut max_entry = 0.0_f64;
    for r in 0..dim {
        for c in 0..dim {
            let v = a_flat[r * dim + c];
            if !v.is_finite() {
                return None;
            }
            let av = v.abs();
            if av > max_entry {
                max_entry = av;
            }
            aug[r * cols + c] = v;
        }
        aug[r * cols + dim + r] = 1.0;
    }
    if max_entry == 0.0 {
        return None;
    }
    let piv_tol = 1e-12 * max_entry;

    for col in 0..dim {
        let mut pivot_row = col;
        let mut pivot_abs = aug[col * cols + col].abs();
        for r in (col + 1)..dim {
            let v = aug[r * cols + col].abs();
            if v > pivot_abs {
                pivot_abs = v;
                pivot_row = r;
            }
        }
        if pivot_abs <= piv_tol || !pivot_abs.is_finite() {
            return None;
        }
        if pivot_row != col {
            for c in 0..cols {
                aug.swap(col * cols + c, pivot_row * cols + c);
            }
        }
        let inv_piv = 1.0 / aug[col * cols + col];
        for c in 0..cols {
            aug[col * cols + c] *= inv_piv;
        }
        for r in 0..dim {
            if r == col {
                continue;
            }
            let factor = aug[r * cols + col];
            if factor != 0.0 {
                for c in 0..cols {
                    aug[r * cols + c] -= factor * aug[col * cols + c];
                }
            }
        }
    }

    let mut inv = vec![0.0_f64; dim * dim];
    for r in 0..dim {
        for c in 0..dim {
            let v = aug[r * cols + dim + c];
            if !v.is_finite() {
                return None;
            }
            inv[r * dim + c] = v;
        }
    }
    Some(inv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cody_erfc_matches_det_erfc() {
        for k in -80..=80 {
            let z = f64::from(k) * 0.1;
            let e = det::exp(-0.5 * z * z);
            let ax = z.abs() * FRAC_1_SQRT_2;
            let got = if z >= 0.0 {
                1.0 - 0.5 * erfc_nonneg_with_exp(ax, e)
            } else {
                0.5 * erfc_nonneg_with_exp(ax, e)
            };
            let exact = normal_cdf(z);
            assert!(
                (got - exact).abs() < 1e-13,
                "z={z}: got={got} exact={exact}"
            );
        }
    }

    #[test]
    fn normal_inv_roundtrips_cdf() {
        for p in [1e-6, 1e-3, 0.01, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 1.0 - 1e-6] {
            let z = normal_inv(p);
            let back = normal_cdf(z);
            assert!((back - p).abs() < 1e-14, "p={p} z={z} back={back}");
        }
    }
}
