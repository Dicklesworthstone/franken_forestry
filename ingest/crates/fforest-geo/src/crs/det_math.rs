//! Pure IEEE-754 + L-02 deterministic transcendental functions for `fforest-geo::crs`
//! (`BD-136` Scope §9, `B3D-WP-04-75`).
//!
//! Zero `f64::mul_add` and zero platform `libm` calls in this module: every function is built
//! strictly from IEEE-754 `+`, `-`, `*`, `/`, `sqrt` and `fforest_core::lift::det` (`L-02`).

use fforest_core::lift::det;

const LN_2: f64 = std::f64::consts::LN_2;

#[inline]
pub fn det_sin(x: f64) -> f64 {
    det::sin(x)
}

#[inline]
pub fn det_cos(x: f64) -> f64 {
    det::cos(x)
}

#[inline]
pub fn det_sin_cos(x: f64) -> (f64, f64) {
    det::sin_cos(x)
}

#[inline]
pub fn det_tan(x: f64) -> f64 {
    det::tan(x)
}

#[inline]
pub fn det_atan(x: f64) -> f64 {
    det::atan(x)
}

#[inline]
pub fn det_atan2(y: f64, x: f64) -> f64 {
    det::atan2(y, x)
}

#[inline]
pub fn det_asin(x: f64) -> f64 {
    det::asin(x)
}

#[inline]
pub fn det_exp(x: f64) -> f64 {
    det::exp(x)
}

#[inline]
pub fn det_ln(x: f64) -> f64 {
    det::ln(x)
}

/// Deterministic `sinh(x)` built from `det::expm1` / `det::exp` (no libm, no `mul_add`).
#[must_use]
pub fn det_sinh(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    let a = x.abs();
    let sign = if x.is_sign_negative() { -1.0 } else { 1.0 };
    if a == 0.0 {
        return x;
    }
    if a < 1.0 {
        // Avoid cancellation near 0 using expm1: sinh(a) = 0.5 * (e + e/(1+e)) where e = expm1(a).
        let e = det::expm1(a);
        return sign * 0.5 * (e + e / (1.0 + e));
    }
    if a > 709.78 {
        let half = det::exp(0.5 * a);
        return sign * (0.5 * half) * half;
    }
    let ep = det::exp(a);
    sign * 0.5 * (ep - 1.0 / ep)
}

/// Deterministic `cosh(x)` built from `det::exp` (no libm, no `mul_add`).
#[must_use]
pub fn det_cosh(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    let a = x.abs();
    if a == 0.0 {
        return 1.0;
    }
    if a > 709.78 {
        let half = det::exp(0.5 * a);
        return (0.5 * half) * half;
    }
    let ep = det::exp(a);
    0.5 * (ep + 1.0 / ep)
}

/// Deterministic `atanh(x)` for `|x| < 1` (exact odd symmetry, no libm, no `mul_add`).
#[must_use]
pub fn det_atanh(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    let sign = if x.is_sign_negative() { -1.0 } else { 1.0 };
    let a = x.abs();
    if a > 1.0 {
        return f64::NAN;
    }
    if a == 1.0 {
        return sign * f64::INFINITY;
    }
    if a == 0.0 {
        return x;
    }
    if a < 1.0e-4 {
        // Odd Taylor polynomial: a * (1 + z/3 + z^2/5 + z^3/7 + z^4/9); tail < 1e-44.
        let z = a * a;
        let poly = 1.0 + z * (1.0 / 3.0 + z * (1.0 / 5.0 + z * (1.0 / 7.0 + z * (1.0 / 9.0))));
        return sign * a * poly;
    }
    sign * 0.5 * det::ln((1.0 + a) / (1.0 - a))
}

/// Deterministic `asinh(x)` (exact odd symmetry, no libm, no `mul_add`).
#[must_use]
pub fn det_asinh(x: f64) -> f64 {
    if x.is_nan() {
        return f64::NAN;
    }
    let sign = if x.is_sign_negative() { -1.0 } else { 1.0 };
    let a = x.abs();
    if a.is_infinite() {
        return x;
    }
    if a == 0.0 {
        return x;
    }
    if a < 1.0e-4 {
        // Odd Taylor polynomial: a * (1 - z/6 + 3z^2/40 - 5z^3/112 + 35z^4/1152); tail < 1e-44.
        let z = a * a;
        let poly = 1.0
            + z * (-1.0 / 6.0
                + z * (3.0 / 40.0 + z * (-5.0 / 112.0 + z * (35.0 / 1152.0))));
        return sign * a * poly;
    }
    if a > 1.0e150 {
        return sign * (det::ln(a) + LN_2);
    }
    sign * det::ln(a + (a * a + 1.0).sqrt())
}
