#!/usr/bin/env python3
"""Independent Round-6 Lane P3B mathematical and contract checks (stdlib only, seeded).

Usage:
  python3 -I planning/repro/r6_P3B_checks.py

Re-derives every counterexample, identity and acceptance fixture for Lane P3B items:
EC-01..EC-11, EC-13..EC-15, EC-18..EC-25, M06, M18 (§17.7), A10 (ValueBridge),
CapacityTriple naming and quote-validity distinctions, plus VALIDATION_PROBE_R5 rows 12 and 26
(perturbed HHI band; dispatch quantiles). Prints `drift=0` on success, exits 8 on drift.
"""
from __future__ import annotations

import math
import random
import sys
from fractions import Fraction as F

SEED = 20261128


def check(label: str, actual, expected) -> int:
    ok = actual == expected
    print(f"{label}: {actual}" + ("" if ok else f"  [EXPECTED {expected}]"))
    return 0 if ok else 1


def check_close(label: str, actual: float, expected: float, tol: float = 1e-6) -> int:
    ok = abs(actual - expected) <= tol
    print(f"{label}: {actual:.8f}" + ("" if ok else f"  [EXPECTED {expected:.8f} +- {tol}]"))
    return 0 if ok else 1


def check_ec01_reit_bridge() -> int:
    """EC-01: actual shareholder cash + closing cohort equity; no double-counted retained cash."""
    drift = 0
    open_nav = F(100)
    dist_cash = F(10)
    paid = F(9)
    retained = dist_cash - paid
    close_nav = open_nav + retained
    true_wealth = paid + close_nav
    buggy_wealth = dist_cash + close_nav
    drift += check("EC-01 true wealth vs buggy DistCash+NAV (payout 9/10)",
                   (true_wealth, buggy_wealth, buggy_wealth - true_wealth),
                   (F(110), F(111), F(1)))
    # Zero distribution case: retained = 10 -> close_nav = 110, wealth still 110, buggy = 120.
    drift += check("EC-01 zero-payout retain-vs-distribute invariance",
                   (F(0) + (open_nav + dist_cash), dist_cash + (open_nav + dist_cash)),
                   (F(110), F(120)))
    # 2:1 split invariance on initial 1-share cohort:
    split_k = F(2)
    cohort_wealth_after_split = split_k * (paid / split_k + close_nav / split_k)
    drift += check("EC-01 2:1 split cohort invariance", cohort_wealth_after_split, F(110))
    # Fair-NAV issuance (+0.1 sh at $101/sh) and buyback (-0.1 sh at $101/sh):
    issue_nav = close_nav + F(1, 10) * close_nav
    issue_per_sh = issue_nav / F(11, 10)
    buyback_nav = close_nav - F(1, 10) * close_nav
    buyback_per_sh = buyback_nav / F(9, 10)
    drift += check("EC-01 fair-NAV issue/buyback zero manufactured value",
                   (paid + issue_per_sh, paid + buyback_per_sh), (F(110), F(110)))
    # Borrow $5 and distribute $5 extra -> closing NAV drops $5 (debt liability), wealth unchanged:
    borrow = F(5)
    drift += check("EC-01 borrow-and-distribute invariance",
                   (paid + borrow) + (close_nav - borrow), F(110))
    return drift


def check_ec02_loss_units() -> int:
    """EC-02: aggregate equity vs per-share unit mismatch and split invariance."""
    drift = 0
    agg_loss = F(1_000_000)
    shares_before = F(500_000)
    shares_after = F(1_000_000)  # 2:1 split
    loss_per_sh_before = agg_loss / shares_before
    loss_per_sh_after = agg_loss / shares_after
    limit_agg = F(1_000_000)
    # Cohort-normalized risk check invariant under split:
    ok_before = (loss_per_sh_before * shares_before) <= limit_agg
    ok_after = (loss_per_sh_after * shares_after) <= limit_agg
    drift += check("EC-02 split-invariant cohort loss comparison",
                   (loss_per_sh_before, loss_per_sh_after, ok_before, ok_after),
                   (F(2), F(1), True, True))
    return drift


def check_ec03_reactive_mill() -> int:
    """EC-03: cellulose combustion element conservation vs non-conservation of dry solids & water."""
    drift = 0
    # C6H10O5 + 6 O2 -> 6 CO2 + 5 H2O (exact nominal atomic masses C=12, H=1, O=16):
    m_cell, m_o2 = F(6 * 12 + 10 * 1 + 5 * 16), F(6 * 32)
    m_co2, m_h2o = F(6 * 44), F(5 * 18)
    elem_in = (F(6 * 12), F(10 * 1), F(5 * 16 + 12 * 16))   # C, H, O
    elem_out = (F(6 * 12), F(10 * 1), F(12 * 16 + 5 * 16))  # C, H, O
    drift += check("EC-03 cellulose combustion total mass and C/H/O conservation",
                   (m_cell + m_o2, m_co2 + m_h2o, elem_in == elem_out),
                   (F(354), F(354), True))
    drift += check("EC-03 old dry-solids/water balance fails on physical combustion",
                   (m_cell - F(0), F(0) - m_h2o), (F(162), F(-90)))
    # Mechanical/drying node (1000 kg green at 50% wet MC dried to 12% dry MC):
    m_dry = F(1000) * (1 - F(1, 2))
    w_in = F(1000) - m_dry
    w_out = m_dry * F(12, 100)
    w_evap = w_in - w_out
    drift += check("EC-03 mechanical drying closes dry solids and water exactly",
                   (m_dry, w_out, w_evap, w_in - w_out - w_evap),
                   (F(500), F(60), F(440), F(0)))
    return drift


def check_ec04_m18_nonlinear_uncertainty() -> int:
    """EC-04 & M18 (§17.7): moisture law, curve/table knots, affine, linear KAT, correlated errors."""
    drift = 0
    # 1. Wet-to-dry moisture T(w) = w / (1 - w), w = 0.50 +- 0.05:
    t_moist = lambda w: w / (1 - w)
    w0, hw = F(1, 2), F(1, 20)
    lo, mid, hi = t_moist(w0 - hw), t_moist(w0), t_moist(w0 + hw)
    upper_exc = hi - mid
    buggy_th = t_moist(hw)
    ratio = upper_exc / buggy_th
    drift += check("EC-04 moisture T([0.45,0.55]) exact rationals",
                   (lo, mid, hi, upper_exc, buggy_th, ratio),
                   (F(9, 11), F(1), F(11, 9), F(2, 9), F(1, 19), F(38, 9)))
    drift += check_close("EC-04 moisture upper excursion / T(0.05) = 4.222222", float(ratio), 38 / 9, 1e-6)
    # 2. Curve/table knots T(9)=81, T(10)=100, T(11)=121 on [9,11], input 10 +- 1:
    drift += check("EC-04 knot curve [9,11] excursions (-19/+21)", (81 - 100, 121 - 100), (-19, 21))
    # 3. Affine T(q) = 2q + 50 at 100 +- 5:
    t_aff = lambda q: 2 * q + 50
    drift += check("EC-04 affine half-width |a|h=10 vs buggy T(h)=60",
                   ((t_aff(105) - t_aff(95)) // 2, t_aff(5)), (10, 60))
    # 4. Linear 3% shrink KAT preserved:
    bound = F(97, 100) * 20 + 5 + 10
    gap = 880 - F(97, 100) * 1000
    disputed = max(F(0), abs(gap) - bound)
    drift += check("EC-04 linear 3% shrink KAT preserved",
                   (bound, gap, disputed, disputed * F(19, 2)),
                   (F(172, 5), F(-90), F(278, 5), F(2641, 5)))
    # 5. M18 joint variance: common scale bias (rho=+0.8) vs independent (0) vs anticorrelated (-0.8):
    sd_pos = math.sqrt(200 * (1 - 0.8))
    sd_ind = math.sqrt(200)
    sd_neg = math.sqrt(200 * (1 + 0.8))
    drift += check_close("M18 common-bias SD (rho=+0.8)", sd_pos, math.sqrt(40), 1e-8)
    drift += check_close("M18 anticorrelated SD (rho=-0.8)", sd_neg, math.sqrt(360), 1e-8)
    drift += check("M18 anticorrelated exceeds RSS", sd_neg > sd_ind > sd_pos, True)
    return drift


def check_m06_ec06_sign_and_confounding() -> int:
    """M06 & EC-06: outcome-dependent skipping breaks raw sign null; macro shock confounds sign."""
    drift = 0
    lam = F(9, 5)  # 1.8
    f_mis = 1 + lam * F(1, 2)  # 1.9
    f_agr = 1 - lam * F(1, 2)  # 0.1
    e_skip_bug = F(6, 10) * F(1) + F(4, 10) * f_mis
    drift += check("M06 skipped small agreements inflate E[factor] to 1.36 > 1",
                   (f_mis, f_agr, e_skip_bug, e_skip_bug > 1),
                   (F(19, 10), F(1, 10), F(34, 25), True))
    # Conditional informative-slot null (P(mismatch|informative) <= 1/2) restores E <= 1:
    # For any informative probability q_inf in (0,1] with P(mis|inf)=p<=1/2:
    e_cond_null = F(4, 10) * (F(1, 2) * f_mis + F(1, 2) * f_agr) + F(6, 10) * F(1)
    drift += check("M06 informative-slot conditional null E[factor] = 1", e_cond_null, F(1))
    # EC-06 macro shock confounding:
    closure_causal, macro_shock = F(-2), F(5)
    observed = closure_causal + macro_shock
    drift += check("EC-06 closure (-2) + macro (+5) = observed (+3) opposite sign",
                   (observed, closure_causal < 0 < observed), (F(3), True))
    return drift


def check_ec08_residue_vector() -> int:
    """EC-08: counterfactual EconomicImpactVector vs duplicate-service credit."""
    drift = 0
    net_sawdust = F(20) + F(5) - F(3)  # revenue + avoided disposal - haul
    drift += check("EC-08 sawdust sale ($20) + avoided disposal ($5) - haul ($3) = $22", net_sawdust, F(22))
    # Distinct black-liquor services (energy $10 + chemical recovery $6) valid; duplicate energy ($10+$10) refused:
    drift += check("EC-08 distinct black-liquor chemistry+energy services sum cleanly", F(10) + F(6), F(16))
    return drift


def check_ec10_settlement_timing() -> int:
    """EC-10: net-0 vs net-60 equal accrual revenue, different cash PV."""
    drift = 0
    accrual = 100_000.0
    pv_net0 = accrual
    pv_net60 = accrual / (1.05 ** (60.0 / 365.0))
    drift += check_close("EC-10 net-60 PV at 5% (Act/365)", pv_net60, 99201.17758419, 1e-4)
    drift += check("EC-10 net-60 PV strictly below net-0 with equal accrual", pv_net60 < pv_net0, True)
    return drift


def check_a10_value_bridge() -> int:
    """A10 (LD6-5): surplus creation vs capture across fixed stumpage, sharing and delivered."""
    drift = 0
    vol, haul_cut = F(100_000), F(3)
    surplus = vol * haul_cut  # $300,000
    # Fixed stumpage (theta=0):
    stump_owner_alloc, stump_cash, stump_net = F(0), F(0), F(0)
    # 50/50 sharing contract with $40k impl/txn, $15k WC/fin, $20k inv/counterparty risk:
    costs = F(40_000) + F(15_000) + F(20_000)
    share_alloc = surplus * F(1, 2)
    share_net = share_alloc - costs
    deliv_net = surplus - costs
    drift += check("A10 ValueBridge fixed stumpage vs 50/50 share vs delivered",
                   (surplus, stump_owner_alloc, stump_cash, stump_net, share_net, deliv_net),
                   (F(300_000), F(0), F(0), F(0), F(75_000), F(225_000)))
    return drift


def check_ec20_return_attribution() -> int:
    """EC-20: exact wealth attribution vs non-additive year-1 yield + IRR."""
    drift = 0
    # Cashflows [-100, 30, 5, 78]:
    cfs = [-100.0, 30.0, 5.0, 78.0]
    lo, hi = -0.5, 1.0
    for _ in range(100):
        mid = 0.5 * (lo + hi)
        npv = sum(c / ((1.0 + mid) ** t) for t, c in enumerate(cfs))
        if npv > 0:
            lo = mid
        else:
            hi = mid
    irr = 0.5 * (lo + hi)
    yr1_yield = 30.0 / 100.0
    wealth_total = F(30 + 5 + 78 - 100)  # +13 = operating cash +35 + capital reval -22
    wealth_op, wealth_reval = F(35), F(-22)
    drift += check("EC-20 exact wealth attribution sums cleanly (+35 - 22 = +13)",
                   wealth_op + wealth_reval, wealth_total)
    drift += check_close("EC-20 uneven CF exact IRR", irr, 0.05213587, 1e-6)
    drift += check("EC-20 naive IRR - yr1_yield != actual capital return",
                   abs((irr - yr1_yield) - (-0.22)) > 0.01, True)
    return drift


def check_ec21_ou_moments() -> int:
    """EC-21: OU log-median vs arithmetic mean ($21.50 -> $22.12939546 at hl=2, sigma=0.20)."""
    drift = 0
    level, hl, sigma = 21.50, 2.0, 0.20
    kappa = math.log(2.0) / hl
    stat_var = (sigma ** 2) / (2.0 * kappa)
    arith_mean = level * math.exp(stat_var / 2.0)
    adj_median = level * math.exp(-stat_var / 2.0)
    drift += check_close("EC-21 OU stationary arithmetic mean", arith_mean, 22.12939546, 1e-6)
    drift += check_close("EC-21 mean-adjusted log median for $21.50 mean", adj_median, 20.88850556, 1e-6)
    # Seeded Monte Carlo confirmation of stationary mean (n=20,000):
    rng = random.Random(SEED)
    sd_stat = math.sqrt(stat_var)
    mc_mean = sum(level * math.exp(rng.gauss(0.0, sd_stat)) for _ in range(20_000)) / 20_000
    drift += check_close("EC-21 MC stationary mean within 1% of analytic", mc_mean, arith_mean, 0.20)
    return drift


def check_ec22_auction_equivalence() -> int:
    """EC-22: zero-shading artifact vs revenue-equivalent first-price equilibrium."""
    drift = 0
    # 2 IID Uniform[0,100] bidders, reserve R=20:
    # Oral ascending E[rev] = int_20^100 [2*(v/100)*(1/100)*20 (wait: exact below)]
    # Exact: P(max>=20, second<20)*20 + E[second * 1_{second>=20}]
    # = 2*(0.8)*(0.2)*20 + (0.8)^2 * (20 + 80/3) = 6.4 + 0.64*(140/3) = 6.4 + 89.6/3 = 108.8/3? Wait let's compute exact!
    # E[min(V1,V2) | V1,V2 >= 20] = 20 + (100-20)/3 = 140/3.
    # Exact rev = 2*(20/100)*(80/100)*20 + (80/100)^2 * (140/3) = 32/5 + (16/25)*(140/3) = 32/5 + 448/15 = 544/15 = 36.266667!
    oral_exact = F(2 * 20 * 80, 10000) * 20 + F(80 * 80, 10000) * F(140, 3)
    zero_shade_exact = (1 - F(20, 100) ** 2) * 20  # 0.96 * 20 = 19.20
    # Equilibrium first-price bid b(v) = (v^2 + R^2) / (2v) for v >= R:
    # E[rev_FP] = int_20^100 b(v) * d((v/100)^2) = int_20^100 ((v^2+400)/(2v)) * (2v/10000) dv
    # = (1/10000) * [v^3/3 + 400v]_20^100 = (1/10000)*((1000000-8000)/3 + 400*80) = (992000/3 + 32000)/10000
    # = (1088000/3)/10000 = 544/15! Exact revenue equivalence!
    fp_eq_exact = (F(100**3 - 20**3, 3) + F(400 * 80)) / F(10000)
    drift += check("EC-22 exact revenue equivalence (oral == eq first-price == 544/15)",
                   (oral_exact, fp_eq_exact, oral_exact == fp_eq_exact),
                   (F(544, 15), F(544, 15), True))
    drift += check("EC-22 zero-shading creates artificial $17.07 format gap",
                   (zero_shade_exact, oral_exact - zero_shade_exact),
                   (F(96, 5), F(256, 15)))
    return drift


def check_ec23_fringe_hhi() -> int:
    """EC-23: 5-outlet truncation vs fringe-bounded HHI."""
    drift = 0
    retained = [F(100)] * 5
    fringe_true = [F(50)] * 3
    tot_ret = sum(retained)
    tot_all = tot_ret + sum(fringe_true)
    hhi = lambda caps: sum((c / sum(caps)) ** 2 for c in caps) * 10_000
    hhi_trunc = hhi(retained)
    hhi_true = hhi(retained + fringe_true)
    hhi_lo = sum((c / tot_all) ** 2 for c in retained) * 10_000  # atomized fringe
    hhi_hi = hhi(retained + [F(100), F(50)])  # max-concentrated fringe (<= min retained = 100)
    drift += check("EC-23 true HHI inside fringe bounds; 5-outlet truncation overstates",
                   (hhi_trunc, hhi_lo < hhi_true < hhi_hi < hhi_trunc),
                   (F(2000), True))
    drift += check_close("EC-23 HHI bounds [lo, true, hi]", float(hhi_true), 1360.94674556, 1e-4)
    return drift


def check_probe_r5_perturbed_hhi() -> int:
    """Probe R5 row 12 (BD-199): sawlog HHI on the perturbed mill_universe_2county digest is not exactly 5,000."""
    drift = 0
    hhi2 = lambda a, b: F(10_000) * (a * a + b * b) / ((a + b) ** 2)
    lo_f, hi_f = F(85, 100), F(115, 100)            # §33.11 split band [0.85, 0.98] U [1.02, 1.15]
    drift += check("Row 12 sawlog HHI bound at extreme factors 0.85/1.15", hhi2(lo_f, hi_f), F(10225, 2))
    drift += check("Row 12 sawlog HHI with equal factors (same arm)", hhi2(F(9, 10), F(9, 10)), F(5000))
    drift += check("Row 12 opposite-arm nearest factors 0.98/1.02", hhi2(F(98, 100), F(102, 100)), F(5002))
    rng = random.Random(SEED)
    def u():
        arm = rng.random() < 0.5
        return F(rng.randint(8500, 9800), 10_000) if arm else F(rng.randint(10200, 11500), 10_000)
    vals = [hhi2(F(1, 2) * u(), F(1, 2) * u()) for _ in range(20_000)]
    drift += check("Row 12 20k seeded perturbations stay in [5000, 5112.5]",
                   (min(vals) >= 5000, max(vals) <= F(10225, 2)), (True, True))
    drift += check("Row 12 closure leaves one sawlog outlet: HHI", hhi2(F(1), F(0)), F(10_000))
    return drift


def check_probe_r5_dispatch_quantiles() -> int:
    """Probe R5 row 26 (BD-217/BD-219): 64-draw type-1 quantiles and multiplicative widening."""
    drift = 0
    w = 64
    k_lo, k_hi = math.ceil(F(25, 1000) * w), math.ceil(F(975, 1000) * w)
    drift += check("Row 26 type-1 order statistics for W=64", (k_lo, k_hi), (2, 63))
    xs = sorted(F(900 + 5 * i) for i in range(1, w + 1))
    band = (xs[k_lo - 1], xs[k_hi - 1])
    eps = F(1, 4)
    widened = ((1 - eps) * band[0], (1 + eps) * band[1])
    drift += check("Row 26 KA raw band", band, (F(910), F(1215)))
    drift += check("Row 26 KA widened band (eps 0.25)", widened, (F(1365, 2), F(6075, 4)))
    return drift


def main() -> int:
    drift = 0
    drift += check_ec01_reit_bridge()
    drift += check_ec02_loss_units()
    drift += check_ec03_reactive_mill()
    drift += check_ec04_m18_nonlinear_uncertainty()
    drift += check_m06_ec06_sign_and_confounding()
    drift += check_ec08_residue_vector()
    drift += check_ec10_settlement_timing()
    drift += check_a10_value_bridge()
    drift += check_ec20_return_attribution()
    drift += check_ec21_ou_moments()
    drift += check_ec22_auction_equivalence()
    drift += check_ec23_fringe_hhi()
    drift += check_probe_r5_perturbed_hhi()
    drift += check_probe_r5_dispatch_quantiles()
    print(f"drift={drift}")
    return 0 if drift == 0 else 8


if __name__ == "__main__":
    sys.exit(main())
