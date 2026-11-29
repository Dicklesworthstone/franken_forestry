#!/usr/bin/env python3
"""Independent stdlib-only re-derivation of every R4 P3A numeric change and fixture.

Run with: python3 -I planning/repro/r4_p3a_checks.py
No reviewer scripts or outputs are imported or read.
"""
from fractions import Fraction
import math
import random
from statistics import mean, stdev

FAILURES = []


def check(label, got, expected, tol=None):
    ok = (got == expected) if tol is None else (abs(got - expected) <= tol)
    status = "OK" if ok else "DRIFT"
    print(f"[{status}] {label}: got={got} expected={expected}")
    if not ok:
        FAILURES.append((label, got, expected))


def check_true(label, cond, detail=""):
    status = "OK" if cond else "DRIFT"
    print(f"[{status}] {label}: {detail or cond}")
    if not cond:
        FAILURES.append((label, detail, True))


def sec1_fia_estimator():
    """§14.1 / §14.8 (C01): FIA remeasurement estimator and GATE-GROW-FIAEST-01 KATs."""
    # Mixed-condition BA: one 10-in subplot tree, TPA_UNADJ = 6.018046, SUBPPROP_UNADJ = 1/2.
    tpa_unadj = 6.018046
    dia_in = 10.0
    subpprop = 0.5
    ba_cond = (tpa_unadj * math.pi * dia_in * dia_in / 576.0) / subpprop
    check("FIA mixed-condition BA (ft2/ac)", round(ba_cond, 5), 6.56467)

    # 7.1-year survival under cloglog with offset ln(REMPER) at annual p_1 = 0.10.
    p1 = 0.10
    remper = 7.1
    surv_71 = math.exp(-(-math.log(1.0 - p1)) * remper)
    check("FIA 7.1y survival (p1=0.10)", round(surv_71, 6), 0.473284)

    # 5-year DDS example: DIB 8 -> 10 over 7.1 y.
    dds_5 = (10.0**2 - 8.0**2) * 5.0 / remper
    check("FIA 5y DDS (8->10 over 7.1y)", round(dds_5, 4), 25.3521)

    # Bechtold & Patterson (2005) ch. 4 post-stratified roster KAT (exact Fractions).
    # A = 100 ac, equal W_h = 1/2, two strata of n_h = 2 plots: (0, 2) and (0, 0) ft3/ac/yr.
    area = Fraction(100)
    strata = [
        (Fraction(1, 2), [Fraction(0), Fraction(2)]),
        (Fraction(1, 2), [Fraction(0), Fraction(0)]),
    ]
    n_tot = sum(len(ys) for _, ys in strata)
    t_total = Fraction(0)
    v_total = Fraction(0)
    v_bp_mean_form = Fraction(0)
    for w_h, ys in strata:
        n_h = len(ys)
        expns_h = area * w_h / n_h
        sum_y = sum(ys)
        sum_y2 = sum(y * y for y in ys)
        t_total += expns_h * sum_y
        s2_h = (sum_y2 - (sum_y * sum_y) / n_h) / (n_h - 1)
        v_mean_h = s2_h / n_h  # variance of stratum mean
        v_total += area * area * (w_h / n_tot + (1 - w_h) / (n_tot * n_tot)) * s2_h
        v_bp_mean_form += (area * area / n_tot) * (w_h * n_h * v_mean_h + (1 - w_h) * Fraction(n_h, n_tot) * v_mean_h)
    check("FIA roster KAT total T_g (ft3/yr)", t_total, Fraction(50))
    check("FIA roster KAT variance V_g", v_total, Fraction(3125))
    check("FIA variance forms algebraically identical", v_total, v_bp_mean_form)


def sec2_sustained_yield():
    """§16.4 / §16.8 (C02): Sustained yield bisection and GATE-SCHED-YIELD-01 6 menus."""
    # Each menu is (name, list of columns); each column is (lawful_flag, list of draws of (y1, y2) tuples, term_ok).
    # Exact bisection on [0, U0] after checking h = 0.
    menus = [
        ("case1_basic", [(True, [(0, 0)], True), (True, [(4, 4)], True)], Fraction(4)),
        ("case2_hard_row", [(True, [(7, 9)], True), (False, [(10, 10)], True)], Fraction(7)),
        (
            "case3_anticipative",
            [(True, [(2, 5), (5, 2)], True), (False, [(9, 9), (9, 9)], True)],
            Fraction(2),
        ),
        ("case4_terminal", [(True, [(0, 0)], True), (True, [(4, 4)], False)], Fraction(0)),
        ("case5_infeasible", [(False, [(0, 0)], True), (False, [(4, 4)], True)], None),
        ("case6_both_lawful", [(True, [(6, 6)], True), (True, [(8, 8)], True)], Fraction(8)),
    ]
    for name, cols, expected_h in menus:
        # U0 = min_{t, r} max_{k in all slate cols} H[k, t, r] (ignoring couplings).
        n_draws = len(cols[0][1])
        u0 = min(
            max(Fraction(c[1][r][t]) for c in cols)
            for r in range(n_draws)
            for t in range(2)
        )
        lawful = [c for c in cols if c[0] and c[2]]
        if not lawful:
            check(f"YIELD-01 {name} infeasible (148)", expected_h, None)
            continue
        h_star = max(min(Fraction(y) for draw in c[1] for y in draw) for c in lawful)
        check(f"YIELD-01 {name} exact h*", h_star, expected_h)
        # Check h = 0 feasibility, then 20 bisection probes on [0, u0].
        feasible = lambda h: any(all(Fraction(y) >= h for draw in c[1] for y in draw) for c in lawful)
        check_true(f"YIELD-01 {name} h=0 feasible", feasible(Fraction(0)))
        lo, hi = Fraction(0), u0
        for _ in range(20):
            mid = (lo + hi) / 2
            if feasible(mid):
                lo = mid
            else:
                hi = mid
        check_true(
            f"YIELD-01 {name} bracket & width",
            lo <= h_star <= hi and (hi - lo) == u0 / (2**20),
            f"lo={float(lo):.6f} h*={h_star} hi={float(hi):.6f} width={hi-lo} bound={u0/(2**20)}",
        )


def sec3_openings_and_tiles():
    """§16.3 / §16.8 (C03, C04): Connected-opening cover cut and tile-Lagrangian bound + repair."""
    # C03: 3-node chain A-B-C, unit area 1 each, B fixed open (F = {B}), area limit 2.
    # Valid choices of (a_A, a_C) in {0,1}^2 must have max connected open area <= 2.
    def max_open_area(a_a, a_c):
        # B is always open; edges A-B, B-C.
        return 1 + a_a + a_c  # all active nodes connect through B

    legal = {(a_a, a_c) for a_a in (0, 1) for a_c in (0, 1) if max_open_area(a_a, a_c) <= 2}
    # Cut: sum_{s in C\F} a[s] <= |C\F| - 1 => a_A + a_C <= 1.
    cut_ok = {(a_a, a_c) for a_a in (0, 1) for a_c in (0, 1) if a_a + a_c <= 1}
    check("C03 chain cut matches exact legal set", cut_ok, legal)
    # Old buggy formula if fixed B counted in sum AND subtracted on RHS: a_A + 1 + a_C <= 3 - 1 - 1 = 1 -> a_A + a_C <= 0.
    buggy_ok = {(a_a, a_c) for a_a in (0, 1) for a_c in (0, 1) if a_a + 1 + a_c <= 1}
    check_true("C03 old double-subtracted cut wrongly excludes legal (1,0)", (1, 0) in legal and (1, 0) not in buggy_ok)

    # C04: Small tile-Lagrangian exact rational verification (test_tile_cap = 3, 2 tiles of 2 units each).
    # Units 1,2 in tile 0; units 3,4 in tile 1. Columns: col 0 (cut, profit c_i, resource 1), col 1 (hold, profit 0, res 0).
    # Cross-tile capacity row: x1 + x2 + x3 + x4 <= 2. Profits: (10, 8, 9, 7).
    profits = [Fraction(10), Fraction(8), Fraction(9), Fraction(7)]
    opt = max(
        sum(profits[i] * x[i] for i in range(4))
        for x0 in (0, 1)
        for x1 in (0, 1)
        for x2 in (0, 1)
        for x3 in (0, 1)
        for x in [(x0, x1, x2, x3)]
        if sum(x) <= 2
    )
    lam = Fraction(8)  # dual >= 0
    u_tile0 = max((profits[0] - lam) * x0 + (profits[1] - lam) * x1 for x0 in (0, 1) for x1 in (0, 1))
    u_tile1 = max((profits[2] - lam) * x2 + (profits[3] - lam) * x3 for x2 in (0, 1) for x3 in (0, 1))
    u_lag = u_tile0 + u_tile1 + lam * Fraction(2)
    check("C04 tile-Lagrangian exact opt", opt, Fraction(19))
    check("C04 tile-Lagrangian verified U == opt at lam=8", u_lag, Fraction(19))
    # Any non-negative rational multiplier gives a valid upper bound >= opt.
    for lam_bad in (Fraction(0), Fraction(5), Fraction(15)):
        u0 = max((profits[0] - lam_bad) * x0 + (profits[1] - lam_bad) * x1 for x0 in (0, 1) for x1 in (0, 1))
        u1 = max((profits[2] - lam_bad) * x2 + (profits[3] - lam_bad) * x3 for x2 in (0, 1) for x3 in (0, 1))
        check_true(f"C04 U(lam={lam_bad}) >= opt", u0 + u1 + lam_bad * 2 >= opt)

    # Curated 60-case Clopper-Pearson upper bound (valid only under iid Bernoulli).
    cp60 = 1.0 - 0.05 ** (1.0 / 60.0)
    check("C04 iid CP bound at 0/60", round(cp60, 6), 0.048703)


def sec4_vcont_and_workload():
    """§14.4 / §14.8 (C06 + P4 route): V_cont grid, t_table, reference request, and KILL-GROW-COST."""
    si_knots = [50, 60, 70, 80, 90]
    age_bins = list(range(0, 65, 5))  # 0, 5, ..., 60 -> 13 bins covering 0-64
    sdi_knots = [0.35, 0.60, 0.85]
    price_knots = [0.60, 0.80, 1.00, 1.20, 1.40]
    g_cells = len(si_knots) * len(age_bins) * len(sdi_knots) * len(price_knots)
    check("V_cont grid cell count", g_cells, 975)

    buck_ages = list(range(20, 65, 5))
    check("V_cont buck age count", len(buck_ages), 9)

    s_stands = 2500
    r_recs = 200
    c_rec_plan = Fraction(1, 10**7)  # 100 ns
    c_buck_plan = Fraction(2, 10**6)  # 2.0 us

    # Per world-arm stepping and bucking at H=30 and H=43.
    t_step_30 = s_stands * r_recs * 30 * c_rec_plan
    t_buck_30 = s_stands * r_recs * Fraction(3, 2) * c_buck_plan
    t_step_43 = s_stands * r_recs * 43 * c_rec_plan
    t_buck_43 = s_stands * r_recs * Fraction(3, 2) * Fraction(43, 30) * c_buck_plan
    check("t_step H=30 (s)", t_step_30, Fraction(3, 2))
    check("t_buck H=30 (s)", t_buck_30, Fraction(3, 2))
    check("t_step H=43 (s)", t_step_43, Fraction(43, 20))
    check("t_buck H=43 (s)", t_buck_43, Fraction(43, 20))

    # V_cont t_table (unshared vs price-shared stepping).
    t_table = g_cells * r_recs * (60 * c_rec_plan + len(buck_ages) * c_buck_plan)
    t_table_shared = r_recs * ((g_cells // len(price_knots)) * 60 * c_rec_plan + g_cells * len(buck_ages) * c_buck_plan)
    check("t_table unshared (s)", t_table, Fraction(468, 100))
    check("t_table price-shared stepping (s)", t_table_shared, Fraction(3744, 1000))

    # Actor growth-only rollout & single-stand study.
    check("Actor rollout H=30 single-thread (s)", 64 * t_step_30, Fraction(96))
    check("Actor rollout H=30 36 cores (s)", round(float(64 * t_step_30 / 36), 4), 2.6667)
    check("Actor rollout H=43 single-thread (s)", 64 * t_step_43, Fraction(1376, 10))
    single_stand = 512 * r_recs * 30 * c_rec_plan
    check("Single-stand 512x30y (core-s)", single_stand, Fraction(3072, 10000))

    # 800-arm M0 slice.
    slice_s = 800 * (t_step_30 + t_buck_30)
    check("800-arm slice (core-s)", slice_s, Fraction(2400))
    check("800-arm slice ideal 36-core (s)", round(float(slice_s / 36), 3), 66.667)
    check("800-arm required efficiency for 120 s", round(float(slice_s / 36 / 120), 6), 0.555556)

    # P4 R4 reference n = 475 (C=4, A=6 -> 11,400 arms, M=1,900 tables) and comparison to n = 473.
    for label, n_ref, cap_printed in [("P4 R4 n=475", 475, Fraction(2723, 100)), ("Pre-R4 n=473", 473, Fraction(2712, 100))]:
        arms = n_ref * 4 * 6
        m_tables = n_ref * 4
        phys_h = arms * (t_step_43 + t_buck_43) / 3600
        cap_exact_h = 2 * phys_h
        tables_h = m_tables * t_table / 3600
        rollout_h = arms * (64 * t_step_43) / 3600

        def w_req(c_rec_ns, d_frac):
            c_rec = Fraction(c_rec_ns, 10**9)
            t_s = s_stands * r_recs * 43 * c_rec
            t_t = g_cells * r_recs * (60 * c_rec + len(buck_ages) * c_buck_plan)
            return (arms * (t_s + t_buck_43) * (1 + d_frac) + m_tables * t_t) / 3600

        def cutoff_ns(cap_h, d_frac):
            # Solve W_req(c_rec) = cap_h linearly in c_rec (exact Fraction).
            w0 = w_req(0, d_frac)
            slope_per_ns = w_req(1, d_frac) - w0
            return (cap_h - w0) / slope_per_ns

        print(
            f"  [{label}] arms={arms} M={m_tables} phys={float(phys_h):.4f}h cap_exact={float(cap_exact_h):.4f}h "
            f"tables={float(tables_h):.4f}h rollout={float(rollout_h):.2f}h"
        )
        w100_d10 = w_req(100, Fraction(1, 10))
        w300_d10 = w_req(300, Fraction(1, 10))
        c_exact_d10 = cutoff_ns(cap_exact_h, Fraction(1, 10))
        c_exact_d05 = cutoff_ns(cap_exact_h, Fraction(1, 20))
        c_print_d10 = cutoff_ns(cap_printed, Fraction(1, 10))
        c_print_d05 = cutoff_ns(cap_printed, Fraction(1, 20))
        print(
            f"    W(100ns,d=.10)={float(w100_d10):.4f}h W(300ns,d=.10)={float(w300_d10):.4f}h "
            f"cut_exact(d=.10/.05)={float(c_exact_d10):.4f}/{float(c_exact_d05):.4f}ns "
            f"cut_printed(d=.10/.05)={float(c_print_d10):.4f}/{float(c_print_d05):.4f}ns"
        )
        if n_ref == 475:
            check("P4 R4 n=475 arms", arms, 11400)
            check("P4 R4 n=475 M", m_tables, 1900)
            check("P4 R4 n=475 physics core-h", round(float(phys_h), 2), 13.62)
            check("P4 R4 n=475 cap core-h", round(float(cap_exact_h), 2), 27.23)
            check("P4 R4 n=475 tables core-h", tables_h, Fraction(247, 100))
            check("P4 R4 n=475 actor rollout core-h", round(float(rollout_h)), 436)
            check("P4 R4 n=475 W(100ns, d=0.10)", round(float(w100_d10), 2), 17.45)
            check("P4 R4 n=475 W(300ns, d=0.10)", round(float(w300_d10), 2), 33.66)
            # Note: under exact 2*phys cap, cutoff is 220.7031 ns (d=0.10) and 234.7604 ns (d=0.05);
            # under printed 27.23 core-h cap, cutoff is 220.6620 ns (d=0.10) and 234.7166 ns (d=0.05).
            check("P4 R4 cutoff exact-cap d=0.10 (ns)", round(float(c_exact_d10), 1), 220.7)
            check("P4 R4 cutoff exact-cap d=0.05 (ns)", round(float(c_exact_d05), 1), 234.8)
            check("P4 R4 cutoff printed-27.23 d=0.10 (ns)", round(float(c_print_d10), 2), 220.66)
            check("P4 R4 cutoff printed-27.23 d=0.05 (ns)", round(float(c_print_d05), 2), 234.72)


def sec5_density_release_and_annual():
    """§14.3 (C07, C17, C19): Density release multipliers, annual DDS vs DG_5, ESS/N, NegBin."""
    pltb = -0.003408
    pntbl = -0.004184
    mult_both = math.exp(pltb * (25.0 - 120.0) + pntbl * (0.0 - 120.0))
    mult_ba_only = math.exp(pltb * (25.0 - 120.0))
    check("C07 release mult (120,120)->(25,0)", round(mult_both, 3), 2.284)
    check("C07 release mult BA only (120->25)", round(mult_ba_only, 3), 1.382)

    # C17: Linear DDS vs linear DG_5 at DIB = 8 in, DG_5 = 1.2 in.
    dib0, dg5 = 8.0, 1.2
    dds5 = (dib0 + dg5) ** 2 - dib0**2
    dg1_linear = 0.2 * dg5
    dg1_dds = math.sqrt(dib0**2 + 0.2 * dds5) - dib0
    check("C17 linear-DDS minus linear-DG5 (in DIB)", round(dg1_dds - dg1_linear, 6), 0.013969)

    # C19: ESS/N at 20:1 Bayes factor with 2 members; NegBin(mu=2, shape=4) -> var=3.
    w1, w2 = Fraction(20, 21), Fraction(1, 21)
    ess_over_n = Fraction(1, 2) / (w1 * w1 + w2 * w2)
    check("C19 ESS/N at 20:1", ess_over_n, Fraction(441, 802))
    mu, shape = Fraction(2), Fraction(4)
    nb_var = mu + (mu * mu) / shape
    check("C19 NegBin(mean=2, shape=4) variance", nb_var, Fraction(3))


def sec6_landbase_overlap_and_layout():
    """§13.4 / §13.8 (C09): Atom row bytes, cell/tile cm2, and same-layer overlap KAT."""
    row_bytes = 2 + 2 + 2 + 2 + 6 * 4 + 4 + 4
    check("C09 CoverageAtom wire row (B)", row_bytes, 40)
    cell_cm2 = 3000 * 3000
    tile_cm2 = 1024 * 1024 * cell_cm2
    check("C09 30m cell cm2", cell_cm2, 9_000_000)
    check("C09 1024x1024 tile cm2", tile_cm2, 9_437_184_000_000)
    # Overlap KAT: footprints A and B each 10 cm2 sharing 5 cm2.
    atoms = [(frozenset({"A"}), 5), (frozenset({"A", "B"}), 5), (frozenset({"B"}), 5)]
    area_a = sum(a for s, a in atoms if "A" in s)
    area_b = sum(a for s, a in atoms if "B" in s)
    area_union = sum(a for s, a in atoms if s & {"A", "B"})
    check("C09 overlap KAT (A, B, A|B)", (area_a, area_b, area_union), (10, 10, 15))

    # C08: EPSG:1188 geocentric (dx=dy=dz=0) shift between GRS80 (NAD83) and WGS 84 ellipsoids.
    a = 6378137.0
    f_grs80 = 1.0 / 298.257222101
    f_wgs84 = 1.0 / 298.257223563
    e2_g = 2.0 * f_grs80 - f_grs80 * f_grs80
    e2_w = 2.0 * f_wgs84 - f_wgs84 * f_wgs84
    max_lat_shift_m = 0.0
    for deg in range(0, 91):
        phi = math.radians(deg)
        s, c = math.sin(phi), math.cos(phi)
        n_g = a / math.sqrt(1.0 - e2_g * s * s)
        x = n_g * c
        z = n_g * (1.0 - e2_g) * s
        # Iterative Bowring/geocentric inverse on WGS84 (h=0 input on GRS80)
        p = x
        phi_w = math.atan2(z, p * (1.0 - e2_w)) if p > 0 else (math.pi / 2.0)
        for _ in range(10):
            sw = math.sin(phi_w)
            nw = a / math.sqrt(1.0 - e2_w * sw * sw)
            phi_w = math.atan2(z + e2_w * nw * sw, p) if p > 0 else (math.pi / 2.0)
        shift_m = abs(phi_w - phi) * a
        max_lat_shift_m = max(max_lat_shift_m, shift_m)
    check_true(
        "C08 EPSG:1188 GRS80->WGS84 geocentric (0,0,0) max lat shift < 0.11 mm",
        max_lat_shift_m < 0.00011,
        f"{max_lat_shift_m * 1000:.6f} mm",
    )


def sec7_lev_and_lever_subtotal():
    """§15.1 / §15.8 (C11, C13): R4_RULES #10 ($5.2 subtotal) and KA-1a/KA-1b LEV fixtures."""
    resp_share = Fraction(32, 10)
    thin_share = Fraction(20, 10)
    uncal_total = resp_share + thin_share
    check("R4_RULES #10 uncalibrated subtotal ($/ac/yr)", uncal_total, Fraction(52, 10))
    check("R4_RULES #10 response % of $60 (exact)", resp_share / 60, Fraction(4, 75))

    d = Fraction(21, 20)
    r = Fraction(1, 20)
    replant = Fraction(300)
    carry = Fraction(35)
    carry_cap = carry / r
    check("Carry capitalized ($/ac)", carry_cap, Fraction(700))

    def lev(t, g_t, thin_15=Fraction(0), with_carry=False):
        num = g_t + thin_15 * (d ** (t - 15)) - replant * (d**t)
        val = num / (d**t - 1)
        return val - carry_cap if with_carry else val

    g28 = Fraction(2150)
    thin = Fraction(20 * 8)
    ka1a_nc = lev(28, g28, Fraction(0), False)
    ka1a_c = lev(28, g28, Fraction(0), True)
    ka1b_nc = lev(28, g28, thin, False)
    ka1b_c = lev(28, g28, thin, True)
    check("KA-1a without carry ($/ac)", round(float(ka1a_nc), 2), 333.53)
    check("KA-1a with carry ($/ac)", round(float(ka1a_c), 2), -366.47)
    check("KA-1b without carry ($/ac)", round(float(ka1b_nc), 2), 436.85)
    check("KA-1b with carry ($/ac)", round(float(ka1b_c), 2), -263.15)
    check("Thin LEV delta ($/ac)", round(float(ka1b_nc - ka1a_nc), 2), 103.32)

    flip_a = d * g28 + carry + r * ka1a_c
    flip_b = d * g28 + carry + r * ka1b_c
    thin_be = g28 + thin * (d**13)
    check("Age-29 flip KA-1a ($/ac)", round(float(flip_a), 2), 2274.18)
    check("Age-29 flip KA-1b ($/ac)", round(float(flip_b), 2), 2279.34)
    check("Thin break-even age 28 ($/ac)", round(float(thin_be), 2), 2451.70)

    def g_table(t, b1=125, b2=6):
        return Fraction(2150 + b1 * (t - 28) - b2 * (t - 28) ** 2)

    check("G(27) and G(29)", (g_table(27), g_table(29)), (Fraction(2019), Fraction(2269)))
    unthinned = {t: lev(t, g_table(t), Fraction(0), True) for t in range(16, 41)}
    thinned = {t: lev(t, g_table(t), thin, True) for t in range(16, 41)}
    t_best_a = max(unthinned, key=unthinned.get)
    t_best_b = max(thinned, key=thinned.get)
    check("Stumpage table T* unthinned", t_best_a, 28)
    check("Stumpage table T* thinned", t_best_b, 28)
    runner_a = sorted(unthinned.items(), key=lambda kv: -kv[1])[1]
    runner_b = sorted(thinned.items(), key=lambda kv: -kv[1])[1]
    check("Margin unthinned T=28 vs runner-up", (runner_a[0], round(float(unthinned[28] - runner_a[1]), 2)), (29, 1.66))
    check("Margin thinned T=28 vs runner-up", (runner_b[0], round(float(thinned[28] - runner_b[1]), 2)), (27, 2.86))

    alt_thinned = {t: lev(t, g_table(t, 120, 3), thin, True) for t in range(16, 41)}
    alt_sorted = sorted(alt_thinned.items(), key=lambda kv: -kv[1])
    check("Alt table (120,3) thinned T* & margin", (alt_sorted[0][0], round(float(alt_sorted[0][1] - alt_sorted[1][1]), 2)), (27, 0.07))


def student_t_two_sided_p(t_abs, df):
    """Exact two-sided p-value of Student-t(df) via regularized incomplete beta / numerical Simpson integration."""
    # For df = 63, integrate PDF from 0 to t_abs using fine Simpson quadrature; exact to <1e-12.
    c = math.lgamma((df + 1) / 2.0) - math.lgamma(df / 2.0) - 0.5 * math.log(df * math.pi)
    if t_abs == 0.0:
        return 1.0
    # Use substitution u = x / (1 + x) on [t_abs, inf) for tail directly so accuracy holds at large t.
    u_lo = t_abs / (1.0 + t_abs)
    steps = 400
    h = (1.0 - u_lo) / steps
    acc = 0.0
    for i in range(steps + 1):
        u = u_lo + i * h
        if u >= 1.0:
            val = 0.0
        else:
            x = u / (1.0 - u)
            pdf = math.exp(c - ((df + 1) / 2.0) * math.log1p((x * x) / df))
            val = pdf / ((1.0 - u) ** 2)
        w = 1 if i in (0, steps) else (4 if i % 2 else 2)
        acc += w * val
    one_tail = acc * h / 3.0
    return min(1.0, max(0.0, 2.0 * one_tail))


def sec8_regime_search():
    """§15.3 / §15.7 / §15.8 (C12): Regime search spec-draws and GATE-REG-SEARCH-01."""
    # Full 4,096-spec grammar spec-draws with reused prefixes.
    n0 = 4096
    n1 = math.ceil(n0 / 4)
    n2 = math.ceil(n1 / 2)
    spec_draws = n0 * 16 + n1 * (32 - 16) + n2 * (64 - 32) + 8 * 64
    check("4,096-spec grammar spec-draws", spec_draws, 98816)
    per_spec_draw_s = Fraction(200 * 30, 10**7) + Fraction(200 * 3, 2 * 10**6) * 2
    # Wait: 200 * 30 * 100ns = 0.6ms; 200 * 1.5 * 2us = 0.6ms -> total 1.2 ms.
    per_spec_draw_s = Fraction(200 * 30, 10**7) + Fraction(200 * 3 * 2, 2 * 10**6)
    core_s = spec_draws * per_spec_draw_s
    check("4,096-spec grammar core-s/stand", round(float(core_s), 2), 118.58)

    # Independent 200-repeat simulation of GATE-REG-SEARCH-01 (seed 20261128).
    # 256 equal specs, fixed 0 incumbent, independent Normal(0, 50^2) per draw.
    rng = random.Random(20261128)
    reps = 200
    n_specs = 256
    race_wins = []
    holdout_wins = []
    retained_all_28 = 0
    retained_all_7 = 0
    for _ in range(reps):
        # Round 1: 16 draws
        draws = [[rng.gauss(0.0, 50.0) for _ in range(16)] for _ in range(n_specs)]
        order = sorted(range(n_specs), key=lambda s: (-sum(draws[s]), s))
        keep1 = order[: math.ceil(n_specs / 4)]
        # Round 2: +16 draws (total 32)
        for s in keep1:
            draws[s].extend(rng.gauss(0.0, 50.0) for _ in range(16))
        order2 = sorted(keep1, key=lambda s: (-sum(draws[s]), s))
        keep2 = order2[: math.ceil(len(keep1) / 2)]
        # Round 3: +32 draws (total 64)
        for s in keep2:
            draws[s].extend(rng.gauss(0.0, 50.0) for _ in range(32))
        order3 = sorted(keep2, key=lambda s: (-sum(draws[s]), s))
        finalists = order3[:8]
        winner = finalists[0]
        race_wins.append(sum(draws[winner]) / 64.0)

        # Holdout: 64 fresh draws per finalist
        h_draws = {s: [rng.gauss(0.0, 50.0) for _ in range(64)] for s in finalists}
        holdout_wins.append(sum(h_draws[winner]) / 64.0)

        # Two-sided paired t-tests among all C(8,2) = 28 pairs (Holm at 0.05) and among 7 pairs vs winner.
        pairs_28 = []
        pairs_7 = []
        for idx_i in range(len(finalists)):
            for idx_j in range(idx_i + 1, len(finalists)):
                si, sj = finalists[idx_i], finalists[idx_j]
                diffs = [h_draws[si][k] - h_draws[sj][k] for k in range(64)]
                m_d = mean(diffs)
                sd_d = stdev(diffs)
                t_val = abs(m_d) / (sd_d / math.sqrt(64.0)) if sd_d > 0 else 0.0
                pval = student_t_two_sided_p(t_val, 63)
                pairs_28.append((pval, si, sj, m_d))
                if idx_i == 0:
                    pairs_7.append((pval, si, sj, m_d))

        def all_eight_kept(pairs):
            pairs_sorted = sorted(pairs, key=lambda x: x[0])
            m = len(pairs_sorted)
            rejected = []
            for rank, item in enumerate(pairs_sorted):
                if item[0] <= 0.05 / (m - rank):
                    rejected.append(item)
                else:
                    break
            # Drop any finalist significantly below the frozen winner (si == winner and m_d > 0).
            for _, si, sj, m_d in rejected:
                if si == winner and m_d > 0:
                    return False
            return True

        if all_eight_kept(pairs_28):
            retained_all_28 += 1
        if all_eight_kept(pairs_7):
            retained_all_7 += 1

    mean_race = mean(race_wins)
    mean_hold = mean(holdout_wins)
    se_hold = stdev(holdout_wins) / math.sqrt(reps)
    print(
        f"  [SEARCH-01 sim] mean_race={mean_race:+.4f} mean_holdout={mean_hold:+.5f} "
        f"se={se_hold:.5f} all8(28-pair)={retained_all_28}/200 all8(7-pair)={retained_all_7}/200"
    )
    check_true("SEARCH-01 holdout mean within +/-2.576 SE of 0", abs(mean_hold) <= 2.576 * se_hold)
    check_true("SEARCH-01 all-8 retention >= 180/200 (28-pair Holm)", retained_all_28 >= 180, f"{retained_all_28}/200")
    check_true("SEARCH-01 all-8 retention >= 180/200 (7-pair Holm)", retained_all_7 >= 180, f"{retained_all_7}/200")
    p_ge_180 = sum(math.comb(200, k) * (0.95**k) * (0.05 ** (200 - k)) for k in range(180, 201))
    check("SEARCH-01 P(Bin(200,0.95) >= 180)", round(p_ge_180, 5), 0.99884)


def sec9_holdout_daymet_contrast_voi():
    """§14.8 (C14, C15): Holdout n_eff & binomial, Daymet PET KAT, Beta-Binomial CONTRAST-01, VOI-01."""
    # Holdout n_eff: 38 counties x 10 pairs, ICC = 0.1.
    n_c = 10
    counties = 38
    n_tot = counties * n_c
    icc = Fraction(1, 10)
    n_eff = Fraction(n_tot * n_tot, n_tot + icc * counties * n_c * (n_c - 1))
    check("HOLDOUT-01 balanced 38x10 n_eff", n_eff, Fraction(200))

    def binom_band(n, lo_k, hi_k, p):
        return sum(math.comb(n, k) * (p**k) * ((1.0 - p) ** (n - k)) for k in range(lo_k, hi_k + 1))

    p_pool_80 = binom_band(200, 144, 176, 0.80)
    p_pool_65 = binom_band(200, 144, 176, 0.65)
    p_pool_95 = binom_band(200, 144, 176, 0.95)
    p_ep_80 = binom_band(100, 70, 90, 0.80)
    p_ep_65 = binom_band(100, 70, 90, 0.65)
    union_80 = 1.0 - (1.0 - p_pool_80) - 2.0 * (1.0 - p_ep_80)
    check("HOLDOUT-01 pooled P(in band|0.80)", round(p_pool_80, 3), 0.996)
    check("HOLDOUT-01 pooled P(in band|0.65)", round(p_pool_65, 3), 0.021)
    check_true("HOLDOUT-01 pooled P(in band|0.95) < 0.001", p_pool_95 < 0.001, f"{p_pool_95:.6f}")
    check("HOLDOUT-01 epoch P(in band|0.80)", round(p_ep_80, 3), 0.992)
    check("HOLDOUT-01 epoch P(in band|0.65)", round(p_ep_65, 3), 0.173)
    check("HOLDOUT-01 union bound at 0.80", round(union_80, 6), 0.979697)

    # Daymet Hargreaves PET KAT: 31 deg N, day 196, Tmin=20 C, Tmax=35 C.
    phi = math.radians(31.0)
    j_day = 196
    dr = 1.0 + 0.033 * math.cos(2.0 * math.pi * j_day / 365.0)
    delta = 0.409 * math.sin(2.0 * math.pi * j_day / 365.0 - 1.39)
    ws = math.acos(-math.tan(phi) * math.tan(delta))
    ra = 0.408 * (1440.0 / math.pi) * 0.0820 * dr * (ws * math.sin(phi) * math.sin(delta) + math.cos(phi) * math.cos(delta) * math.sin(ws))
    tmin, tmax = 20.0, 35.0
    tmean = 0.5 * (tmin + tmax)
    pet = 0.0023 * ra * (tmean + 17.8) * math.sqrt(tmax - tmin)
    check("Daymet KAT Ra (mm/day)", round(ra, 5), 16.56589)
    check("Daymet KAT PET (mm/day)", round(pet, 5), 6.68477)

    # Exact convolution of 20 independent Beta-Binomial(m=5, mean=p, ICC=rho) strata.
    def bb_pmf(m, p, rho):
        if rho == 0.0:
            return [math.comb(m, k) * (p**k) * ((1.0 - p) ** (m - k)) for k in range(m + 1)]
        conc = (1.0 - rho) / rho
        a, b = p * conc, (1.0 - p) * conc
        log_denom = math.lgamma(a + b + m) - math.lgamma(a + b)
        out = []
        for k in range(m + 1):
            lp = (
                math.lgamma(m + 1)
                - math.lgamma(k + 1)
                - math.lgamma(m - k + 1)
                + (math.lgamma(a + k) - math.lgamma(a))
                + (math.lgamma(b + m - k) - math.lgamma(b))
                - log_denom
            )
            out.append(math.exp(lp))
        return out

    def conv_n(pmf, n_strata):
        dist = [1.0]
        for _ in range(n_strata):
            nxt = [0.0] * (len(dist) + len(pmf) - 1)
            for i, pi in enumerate(dist):
                for j, pj in enumerate(pmf):
                    nxt[i + j] += pi * pj
            dist = nxt
        return dist

    expected_contrast = {
        (0.90, 0.0, "PASS"): 0.802,
        (0.90, 0.1, "PASS"): 0.769,
        (0.90, 0.3, "PASS"): 0.731,
        (0.80, 0.0, "PASS"): 0.025,
        (0.80, 0.1, "PASS"): 0.049,
        (0.80, 0.3, "PASS"): 0.097,
        (0.70, 0.0, "KILL"): 0.837,
        (0.70, 0.1, "KILL"): 0.794,
        (0.70, 0.3, "KILL"): 0.740,
    }
    for (p_true, rho, mode), exp_val in expected_contrast.items():
        dist = conv_n(bb_pmf(5, p_true, rho), 20)
        val = sum(dist[88:]) if mode == "PASS" else sum(dist[:75])
        check(f"CONTRAST-01 {mode} (p={p_true}, rho={rho})", round(val, 3), exp_val)

    # VOI-01 binomial rates: P(Bin(100, p) >= 97).
    for p_cov, exp_val in [(0.99, 0.981626), (0.95, 0.257839), (0.90, 0.007836)]:
        got = binom_band(100, 97, 100, p_cov)
        check(f"VOI-01 P(>=97/100 | p={p_cov})", round(got, 6), exp_val)


def main():
    sec1_fia_estimator()
    sec2_sustained_yield()
    sec3_openings_and_tiles()
    sec4_vcont_and_workload()
    sec5_density_release_and_annual()
    sec6_landbase_overlap_and_layout()
    sec7_lev_and_lever_subtotal()
    sec8_regime_search()
    sec9_holdout_daymet_contrast_voi()
    print(f"drift={len(FAILURES)}")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    raise SystemExit(main())
