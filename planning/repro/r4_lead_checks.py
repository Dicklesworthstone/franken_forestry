"""Independent re-derivation of every round-4 lead number: §1.4, §2, §5.2, §36.2, App. B and App. D.

Run: python3 -I planning/repro/r4_lead_checks.py   (stdlib only; seeded Monte Carlo; exit 8 on drift)

Covers:
  1. §2 GATE-VALUE-01: normal planning (n = 99) and exact PairedT (noncentral t with estimated sample SD,
     df = n - 1) under futility-first precedence (UB < $2.1 fires futility before checking all LB > 0),
     confirming n = 99 falls short (joint lower bound 0.7855 < 0.80) and n = 101 reaches >= 0.804,
     marginal P(pass) at $0.7 = 0.258, and exact PairedT futility lower bounds 0.877 / 0.445 / 0.075.
  2. §2 GATE-OPEX-01: exact 1D numerical integration over V ~ chi2(n - 1) for IID lognormal weekly ratios
     (n = 12, log-SD = 0.3) under Cox's approximate one-sided 95% bounds, plus independent seeded Monte
     Carlo for gamma weekly ratios (CV = 0.3) and the superseded geometric-mean 90% test.
  3. §5.2 tabular WA DNR / BC appraisal known-answer arithmetic (exact Fractions).
  4. §1.4 FS-1 baseline cash sensitivity (4 t/ac/yr, $17.4/t, 25-28 yr rotation) and lever sums.
  5. §36.2 / App. D.6 GATE-CAL-02 rerun thresholds (83, 80, 76), pass rates and Clopper-Pearson bounds.
  6. App. B.1 ESS/N bounds for N = 2 members.
"""
import math
import random
import sys
from fractions import Fraction as F
from statistics import NormalDist, mean, stdev

N = NormalDist()
bad = []


def check(name, got, want, tol):
    ok = abs(got - want) <= tol
    print(f"{'ok ' if ok else 'BAD'} {name}: {got:.6f} (want {want}, tol {tol})")
    if not ok:
        bad.append(name)


def log_chi2_pdf(v, df):
    k = df / 2.0
    return (k - 1.0) * math.log(v) - v / 2.0 - k * math.log(2.0) - math.lgamma(k)


def integrate_chi2(fn, df, steps=6000):
    """Integrate fn(v) * f_{chi2(df)}(v) dv over (0, inf) via composite Simpson on a truncated support."""
    # Support [lo, hi] covers > 1 - 1e-14 of chi2(df) mass for df >= 5
    lo = max(1e-9, df - 14.0 * math.sqrt(2.0 * df))
    if lo < 1e-6:
        lo = 1e-9
    hi = df + 24.0 * math.sqrt(2.0 * df) + 40.0
    # Split into two panels if lo is tiny for accuracy near 0, or uniform when df >= 10
    h = (hi - lo) / steps
    acc = 0.0
    for i in range(steps + 1):
        v = lo + i * h
        w = 1.0 if i in (0, steps) else (4.0 if i % 2 else 2.0)
        acc += w * math.exp(log_chi2_pdf(v, df)) * fn(v)
    return acc * h / 3.0


def t_cdf(x, df, ncp=0.0):
    return integrate_chi2(lambda v: N.cdf(x * math.sqrt(v / df) - ncp), df)


def t_quantile(p, df):
    lo, hi = -12.0, 12.0
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if t_cdf(mid, df) < p:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def binom_cdf(k, n, p):
    lp, lq = math.log(p), math.log1p(-p)
    return sum(
        math.exp(math.lgamma(n + 1) - math.lgamma(x + 1) - math.lgamma(n - x + 1) + x * lp + (n - x) * lq)
        for x in range(k + 1)
    )


def cp_upper(k, n, alpha):
    lo, hi = k / n, 1.0
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if binom_cdf(k, n, mid) > alpha:
            lo = mid
        else:
            hi = mid
    return hi


# ============================================================================
# 1. §2 GATE-VALUE-01: normal planning vs exact PairedT (futility-first)
# ============================================================================
ann = (1.0 - 1.05 ** -30) / 0.05
sd_pv = 81.76          # $/ac paired PV SD [A]
gap = 2.1              # $/ac/yr design alternative
alpha1 = 0.025         # i = 1 one-sided alpha
J = 8                  # ADR-GYM-07 contrast vector

snr = gap * ann / sd_pv
z_lo = N.inv_cdf(1.0 - alpha1)
z_beta = N.inv_cdf(1.0 - 0.20 / J)
z_up = N.inv_cdf(1.0 - alpha1 / J)

n_norm_raw = ((z_lo + z_beta) / snr) ** 2
n_norm = math.ceil(n_norm_raw)
se_99 = sd_pv / (math.sqrt(n_norm) * ann)
p_norm_marg_21 = 1.0 - N.cdf(z_lo - gap / se_99)
p_norm_joint_21 = 1.0 - J * (1.0 - p_norm_marg_21)

check("VALUE annuity (30y, 5% real)", ann, 15.372451, 5e-6)
check("VALUE SNR at $2.1/ac/yr", snr, 0.394840, 5e-6)
check("VALUE normal raw n", n_norm_raw, 98.562818, 5e-6)
check("VALUE normal ceiling n", n_norm, 99, 0)
check("VALUE normal SE at n=99", se_99, 0.534540, 5e-6)
check("VALUE normal marginal power at n=99", p_norm_marg_21, 0.975503, 5e-6)
check("VALUE normal joint LB at n=99", p_norm_joint_21, 0.804026, 5e-6)
for h, want_f in ((0.0, 0.883809), (0.7, 0.454106), (1.4, 0.077103)):
    pf_norm = N.cdf((gap - h) / se_99 - z_up)
    check(f"VALUE normal futility LB at h={h}", pf_norm, want_f, 5e-6)


def paired_t_probs(n, h):
    """Exact single-contrast probabilities for PairedT (df=n-1) at true headroom h ($/ac/yr).
    Returns:
      p_pass_both: P(LB > 0 AND UB >= gap) under futility-first precedence
      p_lb_only:   P(LB > 0)
      p_fut:       P(UB < gap)
    """
    df = n - 1
    se = sd_pv / (math.sqrt(n) * ann)
    t_lo = t_quantile(1.0 - alpha1, df)
    t_up = t_quantile(1.0 - alpha1 / J, df)
    ncp_h = h / se
    ncp_gap = (gap - h) / se

    def fn_both(v):
        r = math.sqrt(v / df)
        # LB > 0  <=> Z > t_lo * r - h/se
        # UB >= gap <=> Z >= (gap - h)/se - t_up * r
        thresh = max(t_lo * r - ncp_h, ncp_gap - t_up * r)
        return 1.0 - N.cdf(thresh)

    def fn_lb(v):
        r = math.sqrt(v / df)
        return 1.0 - N.cdf(t_lo * r - ncp_h)

    def fn_fut(v):
        r = math.sqrt(v / df)
        return N.cdf(ncp_gap - t_up * r)

    return integrate_chi2(fn_both, df), integrate_chi2(fn_lb, df), integrate_chi2(fn_fut, df)


for n_test, want_lb, want_both in (
    (99, 0.785507, 0.785368),
    (100, 0.795228, 0.795069),
    (101, 0.804530, 0.804350),
):
    p_both, p_lb, p_fut = paired_t_probs(n_test, gap)
    joint_both = 1.0 - J * (1.0 - p_both)
    joint_lb = 1.0 - J * (1.0 - p_lb)
    print(f"    [info] PairedT n={n_test}: marg_both={p_both:.6f} marg_lb={p_lb:.6f} "
          f"joint_both={joint_both:.6f} joint_lb={joint_lb:.6f} fut_at_2.1={p_fut:.6f}")
    check(f"VALUE PairedT joint LB (LB>0) at n={n_test}", joint_lb, want_lb, 5e-5)
    check(f"VALUE PairedT joint LB (futility-first) at n={n_test}", joint_both, want_both, 5e-5)

se_101 = sd_pv / (math.sqrt(101) * ann)
check("VALUE design SE at n=101", se_101, 0.529221, 5e-4)

# Marginal pass bound at h = 0.0 and h = 0.7 for n = 101
p0_both, p0_lb, p0_fut = paired_t_probs(101, 0.0)
p07_both, p07_lb, p07_fut = paired_t_probs(101, 0.7)
p14_both, p14_lb, p14_fut = paired_t_probs(101, 1.4)
p21_both, p21_lb, p21_fut = paired_t_probs(101, 2.1)
print(f"    [info] PairedT n=101 h=0.7: p_both={p07_both:.6f}, p_lb={p07_lb:.6f}")
check("VALUE PairedT P(LB>0) at h=0, n=101", p0_lb, 0.025, 5e-6)
check("VALUE PairedT marginal pass at h=0.7, n=101", p07_lb, 0.257862, 5e-5)
check("VALUE PairedT futility union UB at h=2.1, n=101", J * p21_fut, 0.025, 5e-5)
check("VALUE PairedT futility LB at h=0.0, n=101", p0_fut, 0.877, 1e-3)
check("VALUE PairedT futility LB at h=0.7, n=101", p07_fut, 0.445, 1e-3)
check("VALUE PairedT futility LB at h=1.4, n=101", p14_fut, 0.075, 1e-3)

# ============================================================================
# 2. §2 GATE-OPEX-01: exact lognormal Cox integration + seeded gamma MC
# ============================================================================
weeks = 12
df_opex = weeks - 1
t95 = t_quantile(0.95, df_opex)
t90 = t_quantile(0.90, df_opex)
lsd = 0.3

check("OPEX t_{0.95,11}", t95, 1.795885, 5e-5)

# Superseded 90% geometric-mean test at true arithmetic mean 0.5
# log(geom) = log(0.5) - lsd^2/2 => UB_geom <= 0.5 <=> Ybar + t90*S/sqrt(n) <= log(0.5)
ncp_geom = (lsd * lsd / 2.0) / (lsd / math.sqrt(weeks))
p_geom_05 = 1.0 - t_cdf(t90, df_opex, ncp_geom)
check("OPEX superseded 90% geom-mean P(pass) at mean 0.5", p_geom_05, 0.217310, 5e-5)


def cox_exact_lognormal(r_mean):
    """Exact P(UB <= 0.5) and P(LB > 1.0) for IID lognormal(mu, lsd) with E[r] = r_mean."""
    mu = math.log(r_mean) - 0.5 * lsd * lsd
    se_y = lsd / math.sqrt(weeks)

    def fn_pass(v):
        s2 = (lsd * lsd / df_opex) * v
        hw = t95 * math.sqrt(s2 / weeks + s2 * s2 / (2.0 * df_opex))
        z = (math.log(0.5) - mu - 0.5 * s2 - hw) / se_y
        return N.cdf(z)

    def fn_kill(v):
        s2 = (lsd * lsd / df_opex) * v
        hw = t95 * math.sqrt(s2 / weeks + s2 * s2 / (2.0 * df_opex))
        z = (0.0 - mu - 0.5 * s2 + hw) / se_y
        return 1.0 - N.cdf(z)

    return integrate_chi2(fn_pass, df_opex), integrate_chi2(fn_kill, df_opex)


p_pass_035, _ = cox_exact_lognormal(0.35)
p_pass_050, _ = cox_exact_lognormal(0.50)
_, p_kill_100 = cox_exact_lognormal(1.00)
_, p_kill_130 = cox_exact_lognormal(1.30)

check("OPEX exact Cox P(pass) at 0.35", p_pass_035, 0.973079, 5e-5)
check("OPEX exact Cox P(pass) at 0.50", p_pass_050, 0.061239, 5e-5)
check("OPEX exact Cox P(kill) at 1.00", p_kill_100, 0.038379, 5e-5)
check("OPEX exact Cox P(kill) at 1.30", p_kill_130, 0.886167, 5e-5)

# Seeded Monte Carlo for Gamma weeks (CV = 0.3, shape k = 1/0.09, mean = 0.5), fresh seed
rng = random.Random(2026112804)
reps = 200_000
shape_k = 1.0 / (lsd * lsd)
scale_th = 0.5 / shape_k
gamma_pass = 0
for _ in range(reps):
    ys = [math.log(rng.gammavariate(shape_k, scale_th)) for _ in range(weeks)]
    yb = mean(ys)
    s2 = sum((y - yb) ** 2 for y in ys) / df_opex
    hw = t95 * math.sqrt(s2 / weeks + s2 * s2 / (2.0 * df_opex))
    if yb + 0.5 * s2 + hw <= math.log(0.5):
        gamma_pass += 1
p_gamma_05 = gamma_pass / reps
se_mc = math.sqrt(p_gamma_05 * (1.0 - p_gamma_05) / reps)
print(f"    [info] Gamma CV=0.3 MC ({reps} reps): {gamma_pass}/{reps} = {p_gamma_05:.6f} (MC SE {se_mc:.6f})")
check("OPEX gamma CV=0.3 P(pass) at 0.50", p_gamma_05, 0.047, 0.002)

# ============================================================================
# 3. §5.2 Tabular WA DNR / BC KAT (exact rational)
# ============================================================================
wa_net = (F(120_000) - F(20_000)) / F(2_000)
bc_val = F(10_000) * F(175, 100)
check("§5.2 WA DNR net USD/Scribner MBF", float(wa_net), 50.0, 0)
check("§5.2 BC appraisal CAD", float(bc_val), 17_500.0, 0)

# ============================================================================
# 4. §1.4 FS-1 sensitivity & lever sums
# ============================================================================
gross = 4.0 * 17.4
net_hi = gross - 15.0 - 300.0 / 28.0
net_lo = gross - 35.0 - 450.0 / 25.0
net_mid = gross - 25.0 - 375.0 / 26.5
check("§1.4 gross at 4 t/ac/yr", gross, 69.60, 1e-9)
check("§1.4 net cash low (carry 35, refo 450/25)", net_lo, 16.600, 1e-3)
check("§1.4 net cash mid (carry 25, refo 375/26.5)", net_mid, 30.449, 1e-3)
check("§1.4 net cash high (carry 15, refo 300/28)", net_hi, 43.886, 1e-3)
check("§1.4 mult high-cash", 60.0 / net_hi, 1.367, 1e-3)
check("§1.4 mult low-cash", 60.0 / net_lo, 3.614, 1e-3)
check("§1.4 robust central sum", 5.25 + 2.11 + 1.20, 8.56, 1e-9)
check("§1.4 robust + market central", 8.56 + 5.70, 14.26, 1e-9)
check("§1.4 robust + market high sum", 29.8 + 25.6, 55.4, 1e-9)

# ============================================================================
# 5. §36.2 / App. D.6 GATE-CAL-02 reruns & Clopper-Pearson
# ============================================================================
check("D.6 CP upper(83; 2000)", cp_upper(83, 2000, 0.05), 0.0496025, 1e-6)
check("D.6 CP upper(84; 2000)", cp_upper(84, 2000, 0.05), 0.0501439, 1e-6)
check("D.6 0/20 95% UB", 1.0 - 0.05 ** (1.0 / 20.0), 0.139108, 1e-6)
for j, a, k_want, rates in (
    (1, 0.05, 83, (0.998, 0.947, 0.042)),
    (2, 0.025, 80, (0.995, 0.897, 0.020)),
    (3, 0.05 / 6.0, 76, (0.982, 0.788, 0.006)),
):
    k = max(x for x in range(50, 120) if cp_upper(x, 2000, a) <= 0.05)
    check(f"§36.2 CAL-02 run {j} k", k, k_want, 0)
    for p, want in zip((0.03, 0.035, 0.05), rates):
        check(f"§36.2 CAL-02 run {j} P(pass) at {p:.1%}", binom_cdf(k, 2000, p), want, 6e-4)

# ============================================================================
# 6. App. B.1 ESS/N for N = 2
# ============================================================================
# For N=2 with weights (w, 1-w), ESS = 1/(w^2 + (1-w)^2) in [1, 2], so ESS/N in [0.5, 1.0].
ess_over_n = lambda w: 1.0 / (2.0 * (w * w + (1.0 - w) ** 2))
check("App.B ESS/N at degenerate weight (w=1)", ess_over_n(1.0), 0.5, 1e-12)
check("App.B ESS/N at equal weight (w=0.5)", ess_over_n(0.5), 1.0, 1e-12)

print(f"drift={len(bad)}")
sys.exit(8 if bad else 0)
