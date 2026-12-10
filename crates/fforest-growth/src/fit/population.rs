//! §14.1 post-stratified FIA population parity estimator `(T_g, V_g, SE)` and mixed-condition
//! basal area helper (`BD-167`, `B3D-WP-05a-44`, `GATE-GROW-FIAEST-01`).
//!
//! Pure, in-memory, never-persisted arithmetic called by `BD-158` (`fforest-ingest` builds `y_hi`
//! and supplies per-unit inputs; only totals, SEs, and digests leave ingest).

use crate::families::K_BA;
use fforest_core::lift::det;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::units::Ratio;
use std::fmt;

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// One estimation-unit stratum (`P1POINTCNT_h`, `P2POINTCNT_h`, and per-plot `y_hi` with
/// `ADJ_FACTOR` terms already applied and zero contributions kept for out-of-domain plots).
#[derive(Clone, Debug, PartialEq)]
pub struct StratumInput {
    pub p1_point_cnt: u64,
    pub p2_point_cnt: u64,
    pub plot_values: Vec<f64>,
}

/// One FIA estimation unit `g` (`AREA_USED` in acres and its post-stratification strata).
#[derive(Clone, Debug, PartialEq)]
pub struct EstimationUnitInput {
    pub area_used_ac: f64,
    pub strata: Vec<StratumInput>,
}

/// Per-unit post-stratified total `T_g`, variance `V_g`, and stratum expansion factors `EXPNS_h`.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitEstimate {
    pub total: f64,
    pub variance: f64,
    pub stratum_expns: Vec<f64>,
}

/// Aggregated post-stratified population estimate across estimation units (`SE = sqrt(Σ V_g)`).
#[derive(Clone, Debug, PartialEq)]
pub struct PopulationEstimate {
    pub units: Vec<UnitEstimate>,
    pub total: f64,
    pub variance: f64,
    pub se: f64,
}

/// Typed refusal when post-stratified variance is not estimable (for example `n_h < 2`), which
/// `BD-158` records as `Pending` without emitting any number (`B3D-WP-05a-44`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotEstimable {
    pub unit_index: usize,
    pub stratum_index: usize,
    pub n_h: u64,
    pub reason: &'static str,
}

impl fmt::Display for NotEstimable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "population variance not estimable at unit {} stratum {} (n_h={}): {}",
            self.unit_index, self.stratum_index, self.n_h, self.reason
        )
    }
}

impl std::error::Error for NotEstimable {}

/// Compute §14.1 post-stratified totals `T_g`, variances `V_g`, aggregate `Σ T_g`, `Σ V_g`, and
/// `SE = sqrt(Σ V_g)` over in-memory [`EstimationUnitInput`] rows (`B3D-WP-05a-44`).
///
/// Exact formulas:
/// - `n_h = P2POINTCNT_h`, `n = Σ n_h`, `W_h = P1POINTCNT_h / Σ P1POINTCNT`
/// - `EXPNS_h = A · W_h / n_h`
/// - `T_g = Σ_h EXPNS_h · Σ_i y_hi`
/// - `s_h² = Σ_i (y_hi − ȳ_h)² / (n_h − 1)` (requires `n_h >= 2` per stratum)
/// - `V_g = A² · Σ_h [W_h / n + (1 − W_h) / n²] · s_h²`
pub fn estimate(units: &[EstimationUnitInput]) -> Result<PopulationEstimate, NotEstimable> {
    if units.is_empty() {
        return Err(NotEstimable {
            unit_index: 0,
            stratum_index: 0,
            n_h: 0,
            reason: "empty estimation unit list",
        });
    }

    let mut unit_estimates = Vec::with_capacity(units.len());
    let mut grand_total = 0.0_f64;
    let mut grand_var = 0.0_f64;

    for (u_idx, unit) in units.iter().enumerate() {
        if !unit.area_used_ac.is_finite() || unit.area_used_ac < 0.0 {
            return Err(NotEstimable {
                unit_index: u_idx,
                stratum_index: 0,
                n_h: 0,
                reason: "invalid AREA_USED",
            });
        }
        if unit.strata.is_empty() {
            return Err(NotEstimable {
                unit_index: u_idx,
                stratum_index: 0,
                n_h: 0,
                reason: "estimation unit has no strata",
            });
        }

        let mut p1_sum = 0u128;
        let mut n_sum = 0u128;
        for (s_idx, st) in unit.strata.iter().enumerate() {
            if st.p2_point_cnt < 2 {
                return Err(NotEstimable {
                    unit_index: u_idx,
                    stratum_index: s_idx,
                    n_h: st.p2_point_cnt,
                    reason: "stratum requires n_h >= 2 for estimable variance",
                });
            }
            if st.plot_values.len() as u64 != st.p2_point_cnt {
                return Err(NotEstimable {
                    unit_index: u_idx,
                    stratum_index: s_idx,
                    n_h: st.p2_point_cnt,
                    reason: "plot_values length must equal P2POINTCNT",
                });
            }
            if !st.plot_values.iter().all(|v| v.is_finite()) {
                return Err(NotEstimable {
                    unit_index: u_idx,
                    stratum_index: s_idx,
                    n_h: st.p2_point_cnt,
                    reason: "nonfinite plot value",
                });
            }
            p1_sum += u128::from(st.p1_point_cnt);
            n_sum += u128::from(st.p2_point_cnt);
        }
        if p1_sum == 0 {
            return Err(NotEstimable {
                unit_index: u_idx,
                stratum_index: 0,
                n_h: 0,
                reason: "sum of P1POINTCNT must be positive",
            });
        }

        let area = unit.area_used_ac;
        let n_f = n_sum as f64;
        let p1_f = p1_sum as f64;
        let mut t_g = 0.0_f64;
        let mut v_term = 0.0_f64;
        let mut expns_vec = Vec::with_capacity(unit.strata.len());

        for st in &unit.strata {
            let n_h = st.p2_point_cnt as f64;
            let w_h = (st.p1_point_cnt as f64) / p1_f;
            let expns_h = area * w_h / n_h;
            expns_vec.push(expns_h);

            let sum_y: f64 = st.plot_values.iter().copied().sum();
            t_g += expns_h * sum_y;

            let mean_y = sum_y / n_h;
            let mut ss = 0.0_f64;
            for &y in &st.plot_values {
                let d = y - mean_y;
                ss += d * d;
            }
            let s2_h = ss / (n_h - 1.0);
            let weight_factor = w_h / n_f + (1.0 - w_h) / (n_f * n_f);
            v_term += weight_factor * s2_h;
        }

        let v_g = area * area * v_term;
        let t_g_clean = if t_g == 0.0 { 0.0 } else { t_g };
        let v_g_clean = if v_g <= 0.0 { 0.0 } else { v_g };

        grand_total += t_g_clean;
        grand_var += v_g_clean;
        unit_estimates.push(UnitEstimate {
            total: t_g_clean,
            variance: v_g_clean,
            stratum_expns: expns_vec,
        });
    }

    let total = if grand_total == 0.0 { 0.0 } else { grand_total };
    let variance = if grand_var <= 0.0 { 0.0 } else { grand_var };
    let se = if variance == 0.0 {
        0.0
    } else {
        det::sqrt(variance)
    };

    Ok(PopulationEstimate {
        units: unit_estimates,
        total,
        variance,
        se,
    })
}

/// One live tree contributing to condition-level basal area (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConditionBaStem {
    pub dbh_in: f64,
    pub tpa: f64,
}

/// Input to [`condition_ba_ft2_ac`]: live trees on one condition and its plot share `CONDPROP`.
#[derive(Clone, Debug, PartialEq)]
pub struct ConditionBaInput {
    pub stems: Vec<ConditionBaStem>,
    pub condition_share: Ratio,
}

/// Compute mixed-condition basal area in ft²/ac (`§14.1`, `GATE-GROW-FIAEST-01`):
/// `BA_cond = (Σ_i (π / 576) · DBH_i² · TPA_i) / CONDPROP`.
#[allow(clippy::result_large_err)]
pub fn condition_ba_ft2_ac(input: &ConditionBaInput) -> Result<f64, Refusal> {
    let share = input.condition_share.as_f64();
    if !share.is_finite() || share <= 0.0 || share > 1.0 {
        return Err(ref_218("growth.fit.population.condition_share"));
    }
    let mut sum_ba = 0.0_f64;
    for st in &input.stems {
        if !st.dbh_in.is_finite()
            || st.dbh_in < 0.0
            || !st.tpa.is_finite()
            || st.tpa < 0.0
        {
            return Err(ref_218("growth.fit.population.condition_ba_stem"));
        }
        sum_ba += K_BA * st.dbh_in * st.dbh_in * st.tpa;
    }
    Ok(sum_ba / share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poststratified_roster_kat() {
        // §14.8 Roster KAT: A = 100 ac, equal W_h, plot values (0, 2) and (0, 0) ft³/ac/yr
        // give T = 50 ft³/yr, V = 3,125 (SE = sqrt(3125) = 55.901699...).
        let unit = EstimationUnitInput {
            area_used_ac: 100.0,
            strata: vec![
                StratumInput {
                    p1_point_cnt: 50,
                    p2_point_cnt: 2,
                    plot_values: vec![0.0, 2.0],
                },
                StratumInput {
                    p1_point_cnt: 50,
                    p2_point_cnt: 2,
                    plot_values: vec![0.0, 0.0],
                },
            ],
        };
        let res = estimate(&[unit]).unwrap();
        assert!((res.total - 50.0).abs() < 1e-12, "T={}", res.total);
        assert!((res.variance - 3125.0).abs() < 1e-12, "V={}", res.variance);
        assert!((res.se - 3125.0_f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn zero_contribution_outside_domain() {
        // Out-of-domain plots kept as zeros dilute EXPNS_h * sum_y correctly vs dropping them.
        let kept_zeros = EstimationUnitInput {
            area_used_ac: 200.0,
            strata: vec![StratumInput {
                p1_point_cnt: 100,
                p2_point_cnt: 4,
                plot_values: vec![0.0, 0.0, 4.0, 8.0],
            }],
        };
        let res = estimate(&[kept_zeros]).unwrap();
        // EXPNS = 200 / 4 = 50; sum = 12 => T = 600.
        assert!((res.total - 600.0).abs() < 1e-12);
        // s^2 of [0, 0, 4, 8] (mean 3): (9 + 9 + 1 + 25) / 3 = 44/3;
        // W_h = 1 => V = 200^2 * (1/4) * (44/3) = 10000 * 44 / 3.
        let expected_v = 40_000.0 * (1.0 / 4.0) * (44.0 / 3.0);
        assert!((res.variance - expected_v).abs() < 1e-9);
    }

    #[test]
    fn exact_zero_total() {
        let unit = EstimationUnitInput {
            area_used_ac: 500.0,
            strata: vec![
                StratumInput {
                    p1_point_cnt: 30,
                    p2_point_cnt: 3,
                    plot_values: vec![0.0, 0.0, 0.0],
                },
                StratumInput {
                    p1_point_cnt: 70,
                    p2_point_cnt: 2,
                    plot_values: vec![0.0, 0.0],
                },
            ],
        };
        let res = estimate(&[unit]).unwrap();
        assert_eq!(res.total.to_bits(), 0.0_f64.to_bits());
        assert_eq!(res.variance.to_bits(), 0.0_f64.to_bits());
        assert_eq!(res.se.to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn stratum_below_two_not_estimable() {
        let unit = EstimationUnitInput {
            area_used_ac: 100.0,
            strata: vec![
                StratumInput {
                    p1_point_cnt: 50,
                    p2_point_cnt: 2,
                    plot_values: vec![1.0, 2.0],
                },
                StratumInput {
                    p1_point_cnt: 50,
                    p2_point_cnt: 1,
                    plot_values: vec![3.0],
                },
            ],
        };
        let err = estimate(&[unit]).unwrap_err();
        assert_eq!(err.unit_index, 0);
        assert_eq!(err.stratum_index, 1);
        assert_eq!(err.n_h, 1);
    }

    #[test]
    fn condition_ba_mixed_condition_kat() {
        // §14.8 FIAEST-01 plant: one 10 in subplot tree, TPA 6.018046, share 1/2 => 6.56467 ft²/ac.
        let ba = condition_ba_ft2_ac(&ConditionBaInput {
            stems: vec![ConditionBaStem {
                dbh_in: 10.0,
                tpa: 6.018_046,
            }],
            condition_share: Ratio::new(1, 2).unwrap(),
        })
        .unwrap();
        assert!((ba - 6.56467).abs() < 1e-5, "ba={ba}");
    }
}
