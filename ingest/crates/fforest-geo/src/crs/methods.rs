//! Map projection methods (IOGP GN 7-2) and geocentric datum translation (`BD-136` Scope §§3–4):
//! - `EPSG:9822`: Albers Equal Area (forward & inverse, exact Newton–Raphson on `q(phi)`).
//! - `EPSG:9802`: Lambert Conic Conformal 2SP (forward & inverse, exact iterative latitude).
//! - `EPSG:9807`: Transverse Mercator (Krüger–Karney 6th-order series in third flattening `n`,
//!   < 5 nm accuracy across full UTM/TM areas of use).
//! - `EPSG:1188`: NAD83 ↔ WGS 84 geocentric translation `(dx, dy, dz) = (0, 0, 0)` (shift < 0.11 mm).
//!
//! Strictly deterministic: uses ONLY `det_math` (L-02) and IEEE `+`, `-`, `*`, `/`, `sqrt`
//! (zero `mul_add`, zero platform libm).

use fforest_core::refusal::{REF_132, Refusal};

use super::det_math::{
    det_asin, det_asinh, det_atan, det_atan2, det_atanh, det_cosh, det_exp, det_ln, det_sin,
    det_sin_cos, det_sinh, det_tan,
};

const PI: f64 = std::f64::consts::PI;
const FRAC_PI_2: f64 = std::f64::consts::FRAC_PI_2;
const FRAC_PI_4: f64 = std::f64::consts::FRAC_PI_4;
const DEG_TO_RAD: f64 = PI / 180.0;
const RAD_TO_DEG: f64 = 180.0 / PI;

fn ref_132(locator: &str) -> Refusal {
    Refusal::at(REF_132, locator).expect("registered REF_132")
}

/// Ellipsoid geometry derived from published `(a, 1/f)`.
#[derive(Clone, Copy, Debug)]
pub struct Ellipsoid {
    pub a: f64,
    pub f: f64,
    pub e2: f64,
    pub e: f64,
}

impl Ellipsoid {
    pub fn from_a_inv_f(a: f64, inv_f: f64) -> Result<Self, Refusal> {
        if !a.is_finite() || a <= 0.0 || !inv_f.is_finite() || inv_f <= 1.0 {
            return Err(ref_132("geo.crs.ellipsoid.invalid"));
        }
        let f = 1.0 / inv_f;
        let e2 = f * (2.0 - f);
        let e = e2.sqrt();
        Ok(Self { a, f, e2, e })
    }
}

/// Wrap longitude difference into `(-pi, pi]`.
fn wrap_lon_rad(mut dlon: f64) -> f64 {
    while dlon > PI {
        dlon -= 2.0 * PI;
    }
    while dlon <= -PI {
        dlon += 2.0 * PI;
    }
    dlon
}

// ----------------------------------------------------------------------------- EPSG:9822 Albers Equal Area

#[derive(Clone, Copy, Debug)]
pub struct AlbersParams {
    pub ell: Ellipsoid,
    pub lat0_deg: f64,
    pub lon0_deg: f64,
    pub lat1_deg: f64,
    pub lat2_deg: f64,
    pub false_easting: f64,
    pub false_northing: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Albers9822 {
    ell: Ellipsoid,
    lon0: f64,
    fe: f64,
    fn_: f64,
    n: f64,
    c: f64,
    rho0: f64,
}

fn albers_m(ell: &Ellipsoid, phi: f64) -> f64 {
    let (s, c) = det_sin_cos(phi);
    c / (1.0 - ell.e2 * s * s).sqrt()
}

fn albers_q(ell: &Ellipsoid, phi: f64) -> f64 {
    let s = det_sin(phi);
    let one_minus_e2 = 1.0 - ell.e2;
    let term1 = s / (1.0 - ell.e2 * s * s);
    let term2 = det_atanh(ell.e * s) / ell.e;
    one_minus_e2 * (term1 + term2)
}

impl Albers9822 {
    pub fn new(p: AlbersParams) -> Result<Self, Refusal> {
        let phi0 = p.lat0_deg * DEG_TO_RAD;
        let lon0 = p.lon0_deg * DEG_TO_RAD;
        let phi1 = p.lat1_deg * DEG_TO_RAD;
        let phi2 = p.lat2_deg * DEG_TO_RAD;
        let m1 = albers_m(&p.ell, phi1);
        let m2 = albers_m(&p.ell, phi2);
        let q0 = albers_q(&p.ell, phi0);
        let q1 = albers_q(&p.ell, phi1);
        let q2 = albers_q(&p.ell, phi2);
        let n = if (phi1 - phi2).abs() < 1.0e-12 {
            det_sin(phi1)
        } else {
            (m1 * m1 - m2 * m2) / (q2 - q1)
        };
        if !n.is_finite() || n.abs() < 1.0e-15 {
            return Err(ref_132("geo.crs.albers.degenerate_parallels"));
        }
        let c = m1 * m1 + n * q1;
        let rad0 = c - n * q0;
        if rad0 < 0.0 {
            return Err(ref_132("geo.crs.albers.negative_rho0"));
        }
        let rho0 = (p.ell.a * rad0.sqrt()) / n;
        Ok(Self {
            ell: p.ell,
            lon0,
            fe: p.false_easting,
            fn_: p.false_northing,
            n,
            c,
            rho0,
        })
    }

    /// Forward `(lon_deg, lat_deg) -> (E, N)` in metres.
    pub fn forward(&self, lon_deg: f64, lat_deg: f64) -> Result<[f64; 2], Refusal> {
        let lon = lon_deg * DEG_TO_RAD;
        let phi = lat_deg * DEG_TO_RAD;
        let q = albers_q(&self.ell, phi);
        let rad = self.c - self.n * q;
        if rad < 0.0 {
            return Err(ref_132("geo.crs.albers.forward_domain"));
        }
        let rho = (self.ell.a * rad.sqrt()) / self.n;
        let theta = self.n * wrap_lon_rad(lon - self.lon0);
        let (st, ct) = det_sin_cos(theta);
        let e = self.fe + rho * st;
        let n = self.fn_ + self.rho0 - rho * ct;
        Ok([e, n])
    }

    /// Inverse `(E, N) -> (lon_deg, lat_deg)`.
    pub fn inverse(&self, easting: f64, northing: f64) -> Result<[f64; 2], Refusal> {
        let dx = easting - self.fe;
        let dy = self.rho0 - (northing - self.fn_);
        let rho = (dx * dx + dy * dy).sqrt();
        let theta = if self.n >= 0.0 {
            det_atan2(dx, dy)
        } else {
            det_atan2(-dx, -dy)
        };
        let lon = wrap_lon_rad(self.lon0 + theta / self.n);
        let q = (self.c - (rho * self.n / self.ell.a) * (rho * self.n / self.ell.a)) / self.n;
        let q_pole = albers_q(&self.ell, FRAC_PI_2);
        let phi = if q.abs() >= q_pole {
            if q >= 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 }
        } else {
            // Exact Newton-Raphson inversion of q(phi) = q (converges in <= 5 iterations to < 1e-15 rad).
            let mut phi = det_asin((q / 2.0).clamp(-1.0, 1.0));
            let one_minus_e2 = 1.0 - self.ell.e2;
            for _ in 0..16 {
                let (s, c) = det_sin_cos(phi);
                let denom = 1.0 - self.ell.e2 * s * s;
                let dq_dphi = (2.0 * one_minus_e2 * c) / (denom * denom);
                let err = albers_q(&self.ell, phi) - q;
                let step = err / dq_dphi;
                phi -= step;
                if step.abs() < 1.0e-15 {
                    break;
                }
            }
            phi
        };
        Ok([lon * RAD_TO_DEG, phi * RAD_TO_DEG])
    }

    /// Grid-north → true-north convergence in degrees (`true_bearing = grid_bearing - c`).
    /// For a northern cone (`n > 0`), east of `lon0` meridians tilt west of grid north so `c < 0`.
    pub fn convergence_deg(&self, lon_deg: f64, _lat_deg: f64) -> f64 {
        -self.n * wrap_lon_rad(lon_deg * DEG_TO_RAD - self.lon0) * RAD_TO_DEG
    }
}

// ----------------------------------------------------------------------------- EPSG:9802 Lambert Conic Conformal 2SP

#[derive(Clone, Copy, Debug)]
pub struct Lcc2SpParams {
    pub ell: Ellipsoid,
    pub lat0_deg: f64,
    pub lon0_deg: f64,
    pub lat1_deg: f64,
    pub lat2_deg: f64,
    pub false_easting: f64,
    pub false_northing: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Lcc2Sp9802 {
    ell: Ellipsoid,
    lon0: f64,
    fe: f64,
    fn_: f64,
    n: f64,
    f_const: f64,
    rho0: f64,
}

fn lcc_t(ell: &Ellipsoid, phi: f64) -> f64 {
    let s = det_sin(phi);
    let tan_half = det_tan(FRAC_PI_4 - 0.5 * phi);
    // ((1 - e sin phi)/(1 + e sin phi))^(e/2) = exp(-e * atanh(e sin phi)), so dividing by it
    // multiplies by exp(+e * atanh(e sin phi)).
    tan_half * det_exp(ell.e * det_atanh(ell.e * s))
}

fn det_pow_pos(base: f64, exp: f64) -> f64 {
    if base <= 0.0 {
        0.0
    } else {
        det_exp(exp * det_ln(base))
    }
}

impl Lcc2Sp9802 {
    pub fn new(p: Lcc2SpParams) -> Result<Self, Refusal> {
        let phi0 = p.lat0_deg * DEG_TO_RAD;
        let lon0 = p.lon0_deg * DEG_TO_RAD;
        let phi1 = p.lat1_deg * DEG_TO_RAD;
        let phi2 = p.lat2_deg * DEG_TO_RAD;
        let m1 = albers_m(&p.ell, phi1);
        let m2 = albers_m(&p.ell, phi2);
        let t0 = lcc_t(&p.ell, phi0);
        let t1 = lcc_t(&p.ell, phi1);
        let t2 = lcc_t(&p.ell, phi2);
        let n = if (phi1 - phi2).abs() < 1.0e-12 {
            det_sin(phi1)
        } else {
            (det_ln(m1) - det_ln(m2)) / (det_ln(t1) - det_ln(t2))
        };
        if !n.is_finite() || n.abs() < 1.0e-15 {
            return Err(ref_132("geo.crs.lcc2sp.degenerate_parallels"));
        }
        let f_const = m1 / (n * det_pow_pos(t1, n));
        let rho0 = p.ell.a * f_const * det_pow_pos(t0, n);
        Ok(Self {
            ell: p.ell,
            lon0,
            fe: p.false_easting,
            fn_: p.false_northing,
            n,
            f_const,
            rho0,
        })
    }

    pub fn forward(&self, lon_deg: f64, lat_deg: f64) -> Result<[f64; 2], Refusal> {
        let lon = lon_deg * DEG_TO_RAD;
        let phi = lat_deg * DEG_TO_RAD;
        let t = lcc_t(&self.ell, phi);
        let rho = self.ell.a * self.f_const * det_pow_pos(t, self.n);
        let theta = self.n * wrap_lon_rad(lon - self.lon0);
        let (st, ct) = det_sin_cos(theta);
        let e = self.fe + rho * st;
        let n = self.fn_ + self.rho0 - rho * ct;
        Ok([e, n])
    }

    pub fn inverse(&self, easting: f64, northing: f64) -> Result<[f64; 2], Refusal> {
        let dx = easting - self.fe;
        let dy = self.rho0 - (northing - self.fn_);
        let rho_mag = (dx * dx + dy * dy).sqrt();
        let rho = if self.n >= 0.0 { rho_mag } else { -rho_mag };
        let theta = if self.n >= 0.0 {
            det_atan2(dx, dy)
        } else {
            det_atan2(-dx, -dy)
        };
        let lon = wrap_lon_rad(self.lon0 + theta / self.n);
        let t = det_pow_pos(rho / (self.ell.a * self.f_const), 1.0 / self.n);
        let mut phi = FRAC_PI_2 - 2.0 * det_atan(t);
        for _ in 0..20 {
            let s = det_sin(phi);
            let next = FRAC_PI_2 - 2.0 * det_atan(t * det_exp(-self.ell.e * det_atanh(self.ell.e * s)));
            let diff = (next - phi).abs();
            phi = next;
            if diff < 1.0e-15 {
                break;
            }
        }
        Ok([lon * RAD_TO_DEG, phi * RAD_TO_DEG])
    }

    /// Grid-north → true-north convergence in degrees (`true_bearing = grid_bearing - c`).
    pub fn convergence_deg(&self, lon_deg: f64, _lat_deg: f64) -> f64 {
        -self.n * wrap_lon_rad(lon_deg * DEG_TO_RAD - self.lon0) * RAD_TO_DEG
    }
}

// ----------------------------------------------------------------------------- EPSG:9807 Transverse Mercator (Krüger-Karney 6th order)

#[derive(Clone, Copy, Debug)]
pub struct TmParams {
    pub ell: Ellipsoid,
    pub lat0_deg: f64,
    pub lon0_deg: f64,
    pub k0: f64,
    pub false_easting: f64,
    pub false_northing: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct TransverseMercator9807 {
    ell: Ellipsoid,
    lon0: f64,
    k0: f64,
    fe: f64,
    fn_: f64,
    a_rect: f64,
    alpha: [f64; 6],
    beta: [f64; 6],
    m0: f64,
}

impl TransverseMercator9807 {
    pub fn new(p: TmParams) -> Result<Self, Refusal> {
        if !p.k0.is_finite() || p.k0 <= 0.0 {
            return Err(ref_132("geo.crs.tm.invalid_k0"));
        }
        let n = p.ell.f / (2.0 - p.ell.f);
        let n2 = n * n;
        let n3 = n2 * n;
        let n4 = n2 * n2;
        let n5 = n4 * n;
        let n6 = n4 * n2;

        // Karney (2011) "Transverse Mercator with an accuracy of a few nanometers" eq. (14), (35), (36).
        let a_rect = (p.ell.a / (1.0 + n)) * (1.0 + n2 / 4.0 + n4 / 64.0 + n6 / 256.0);

        let alpha = [
            (1.0 / 2.0) * n
                - (2.0 / 3.0) * n2
                + (5.0 / 16.0) * n3
                + (41.0 / 180.0) * n4
                - (127.0 / 288.0) * n5
                + (7891.0 / 37800.0) * n6,
            (13.0 / 48.0) * n2
                - (3.0 / 5.0) * n3
                + (557.0 / 1440.0) * n4
                + (281.0 / 630.0) * n5
                - (1983433.0 / 1935360.0) * n6,
            (61.0 / 240.0) * n3
                - (103.0 / 140.0) * n4
                + (15061.0 / 26880.0) * n5
                + (167603.0 / 181440.0) * n6,
            (49561.0 / 161280.0) * n4
                - (179.0 / 168.0) * n5
                + (6601661.0 / 7257600.0) * n6,
            (34729.0 / 80640.0) * n5 - (3418889.0 / 1995840.0) * n6,
            (212378941.0 / 319334400.0) * n6,
        ];

        let beta = [
            (1.0 / 2.0) * n
                - (2.0 / 3.0) * n2
                + (37.0 / 96.0) * n3
                - (1.0 / 360.0) * n4
                - (81.0 / 512.0) * n5
                + (96199.0 / 604800.0) * n6,
            (1.0 / 48.0) * n2
                + (1.0 / 15.0) * n3
                - (437.0 / 1440.0) * n4
                + (46.0 / 105.0) * n5
                - (1118711.0 / 3870720.0) * n6,
            (17.0 / 480.0) * n3
                - (37.0 / 840.0) * n4
                - (209.0 / 4480.0) * n5
                + (5569.0 / 90720.0) * n6,
            (4397.0 / 161280.0) * n4
                - (11.0 / 504.0) * n5
                - (830251.0 / 7257600.0) * n6,
            (4583.0 / 161280.0) * n5 - (108847.0 / 3991680.0) * n6,
            (20648693.0 / 638668800.0) * n6,
        ];

        let mut tm = Self {
            ell: p.ell,
            lon0: p.lon0_deg * DEG_TO_RAD,
            k0: p.k0,
            fe: p.false_easting,
            fn_: p.false_northing,
            a_rect,
            alpha,
            beta,
            m0: 0.0,
        };
        if p.lat0_deg != 0.0 {
            let [_, n0] = tm.forward_raw(p.lon0_deg * DEG_TO_RAD, p.lat0_deg * DEG_TO_RAD);
            tm.m0 = n0;
        }
        Ok(tm)
    }

    fn forward_raw(&self, lon: f64, phi: f64) -> [f64; 2] {
        let dlon = wrap_lon_rad(lon - self.lon0);
        let tau = det_tan(phi);
        let sigma = det_sinh(self.ell.e * det_atanh((self.ell.e * tau) / (1.0 + tau * tau).sqrt()));
        let tau_p = tau * (1.0 + sigma * sigma).sqrt() - sigma * (1.0 + tau * tau).sqrt();
        let (slon, clon) = det_sin_cos(dlon);
        let xi_p = det_atan2(tau_p, clon);
        let eta_p = det_asinh(slon / (tau_p * tau_p + clon * clon).sqrt());

        let mut xi = xi_p;
        let mut eta = eta_p;
        for (j_idx, &a_j) in self.alpha.iter().enumerate() {
            let k = (2 * (j_idx + 1)) as f64;
            let (s_xi, c_xi) = det_sin_cos(k * xi_p);
            let sh_eta = det_sinh(k * eta_p);
            let ch_eta = det_cosh(k * eta_p);
            xi += a_j * s_xi * ch_eta;
            eta += a_j * c_xi * sh_eta;
        }
        [self.k0 * self.a_rect * eta, self.k0 * self.a_rect * xi]
    }

    pub fn forward(&self, lon_deg: f64, lat_deg: f64) -> Result<[f64; 2], Refusal> {
        let [x, y] = self.forward_raw(lon_deg * DEG_TO_RAD, lat_deg * DEG_TO_RAD);
        Ok([self.fe + x, self.fn_ + y - self.m0])
    }

    pub fn inverse(&self, easting: f64, northing: f64) -> Result<[f64; 2], Refusal> {
        let eta = (easting - self.fe) / (self.k0 * self.a_rect);
        let xi = (northing - self.fn_ + self.m0) / (self.k0 * self.a_rect);

        let mut xi_p = xi;
        let mut eta_p = eta;
        for (j_idx, &b_j) in self.beta.iter().enumerate() {
            let k = (2 * (j_idx + 1)) as f64;
            let (s_xi, c_xi) = det_sin_cos(k * xi);
            let sh_eta = det_sinh(k * eta);
            let ch_eta = det_cosh(k * eta);
            xi_p -= b_j * s_xi * ch_eta;
            eta_p -= b_j * c_xi * sh_eta;
        }

        let sh_ep = det_sinh(eta_p);
        let (s_xp, c_xp) = det_sin_cos(xi_p);
        let tau_p = s_xp / (sh_ep * sh_ep + c_xp * c_xp).sqrt();
        let dlon = det_atan2(sh_ep, c_xp);

        // Exact Newton iteration for tau from tau_p (Karney eq. 19-21).
        let mut tau = tau_p;
        for _ in 0..10 {
            let t2 = tau * tau;
            let r = (1.0 + t2).sqrt();
            let sigma = det_sinh(self.ell.e * det_atanh((self.ell.e * tau) / r));
            let s_r = (1.0 + sigma * sigma).sqrt();
            let tau_i = tau * s_r - sigma * r;
            let dtau_i_dtau = ((1.0 + tau_i * tau_i).sqrt() * (1.0 - self.ell.e2) * r)
                / (1.0 + (1.0 - self.ell.e2) * t2);
            let step = (tau_p - tau_i) / dtau_i_dtau;
            tau += step;
            if step.abs() < 1.0e-15 * (1.0 + tau.abs()) {
                break;
            }
        }
        let phi = det_atan(tau);
        let lon = wrap_lon_rad(self.lon0 + dlon);
        Ok([lon * RAD_TO_DEG, phi * RAD_TO_DEG])
    }

    /// Grid-north → true-north convergence in degrees (`true_bearing = grid_bearing - c`).
    /// Uses spherical-exact `atan(tan(dlon) * sin(phi))` via L-02 deterministic transcendentals.
    pub fn convergence_deg(&self, lon_deg: f64, lat_deg: f64) -> f64 {
        let dlon = wrap_lon_rad(lon_deg * DEG_TO_RAD - self.lon0);
        let phi = lat_deg * DEG_TO_RAD;
        -det_atan(det_tan(dlon) * det_sin(phi)) * RAD_TO_DEG
    }
}

// ----------------------------------------------------------------------------- EPSG:1188 Geocentric 3-parameter translation

/// Geocentric translation (`dx, dy, dz` in metres) from `src` ellipsoid to `dst` ellipsoid
/// (`EPSG:1188` has `dx = dy = dz = 0.0`, `h = 0.0`, discard output height; `BD-136` Scope §4).
pub fn geocentric_translate(
    lon_deg: f64,
    lat_deg: f64,
    src: &Ellipsoid,
    dst: &Ellipsoid,
    dx: f64,
    dy: f64,
    dz: f64,
) -> [f64; 2] {
    let lon = lon_deg * DEG_TO_RAD;
    let phi = lat_deg * DEG_TO_RAD;
    let (sp, cp) = det_sin_cos(phi);
    let (sl, cl) = det_sin_cos(lon);
    let nu = src.a / (1.0 - src.e2 * sp * sp).sqrt();
    let x = nu * cp * cl + dx;
    let y = nu * cp * sl + dy;
    let z = nu * (1.0 - src.e2) * sp + dz;

    let p = (x * x + y * y).sqrt();
    let out_lon = det_atan2(y, x);
    let mut out_phi = det_atan2(z, p * (1.0 - dst.e2));
    for _ in 0..16 {
        let s = det_sin(out_phi);
        let nu_d = dst.a / (1.0 - dst.e2 * s * s).sqrt();
        let next = det_atan2(z + dst.e2 * nu_d * s, p);
        let diff = (next - out_phi).abs();
        out_phi = next;
        if diff < 1.0e-15 {
            break;
        }
    }
    [out_lon * RAD_TO_DEG, out_phi * RAD_TO_DEG]
}
