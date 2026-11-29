"""Arithmetic behind the lead parts' gate and appendix numbers (P01 §1.4/§2, P6 §36, P7 §40-§41, App. D).

Run: python3 -I planning/repro/r2_lead_checks.py [beads.tsv]   (stdlib only; exact binomials in Fractions)
Prints each quantity the lead parts quote, so a reader can re-derive it:
  GATE-VALUE-01 (§2): PASS / futility-kill probabilities, n = 82 pairs per condition, C = 4 conditions.
  GATE-OPEX-01 (§2): one-sided 90% t-bounds on the mean weekly log cost ratio over 12 weeks, log-SD 0.3 [A].
  The positive control and FAM-01 kill counts (BET-1, BET-2), D.2's joint power form, D.6's 20/20 bound,
  the auction-lane month (§40.5, from P2 §10.9's rate), the §1.4 doubling sum, and the bead-graph milestones.
"""
import csv
import math
import re
import sys
from fractions import Fraction
from pathlib import Path


def phi(x):
    return 0.5 * math.erfc(-x / math.sqrt(2))


def z(p):  # inverse normal by bisection (p in (0, 1))
    lo, hi = -10.0, 10.0
    for _ in range(200):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if phi(mid) < p else (lo, mid)
    return (lo + hi) / 2


def binom_tail(n, k, p):
    """P(X >= k), X ~ Binomial(n, p), exact in Fractions."""
    p = Fraction(p)
    return float(sum(math.comb(n, j) * p ** j * (1 - p) ** (n - j) for j in range(k, n + 1)))


def t_cdf(x, df, ncp=0.0, steps=4000):
    """P(T <= x) for a (noncentral) t: integrate Phi(x*sqrt(V/df) - ncp) over V ~ chi2(df), Simpson's rule."""
    def chi2_pdf(v):
        return math.exp((df / 2 - 1) * math.log(v) - v / 2 - (df / 2) * math.log(2) - math.lgamma(df / 2))
    a, b = 1e-9, df + 40 * math.sqrt(2 * df)
    h = (b - a) / steps
    s = 0.0
    for i in range(steps + 1):
        v = a + i * h
        w = 1 if i in (0, steps) else (4 if i % 2 else 2)
        s += w * chi2_pdf(v) * phi(x * math.sqrt(v / df) - ncp)
    return s * h / 3


def t_quantile(p, df):
    lo, hi = 0.0, 10.0
    for _ in range(80):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if t_cdf(mid, df) < p else (lo, mid)
    return (lo + hi) / 2


print("== GATE-VALUE-01 (P01 §2) ==")
sd, delta_pv, annuity, n, C = 81.76, 2.1, 15.372, 82, 4
se = sd / math.sqrt(n) / annuity                      # $/ac/yr per condition
z_pass, z_fut = z(1 - 0.025), z(1 - 0.025 / C)
cut_pass, cut_fut = z_pass * se, delta_pv - z_fut * se
print(f"se {se:.3f} $/ac/yr; PASS needs every d > {cut_pass:.3f} (z {z_pass:.3f}); "
      f"futility if some d < {cut_fut:.3f} (UB at alpha_1/4, z {z_fut:.3f})")
for h in (0.0, 0.7, 1.4, 2.1):
    p_one_pass = 1 - phi((cut_pass - h) / se)
    p_kill = 1 - (1 - phi((cut_fut - h) / se)) ** C
    print(f"  headroom ${h}: P(pass) {p_one_pass ** C:.3f} (per condition {p_one_pass:.3f}); P(kill) {p_kill:.4f}")

print("== GATE-OPEX-01 (P01 §2): 12 weekly log ratios, SD 0.3 [A], one-sided 90% t-bounds (df 11) ==")
weeks, lsd = 12, 0.3
tq = t_quantile(0.90, weeks - 1)
print(f"t_0.90,11 = {tq:.3f}; se of the mean log ratio {lsd / math.sqrt(weeks):.4f}")
for r in (0.35, 0.5):
    ncp = (math.log(0.5) - math.log(r)) / (lsd / math.sqrt(weeks))
    print(f"  true ratio {r}: P(pass: UB <= 0.5) = {1 - t_cdf(tq, weeks - 1, ncp):.3f}")
for r in (1.0, 1.3):
    ncp = (math.log(r) - math.log(1.0)) / (lsd / math.sqrt(weeks))
    print(f"  true ratio {r}: P(kill: LB > 1) = {1 - t_cdf(tq, weeks - 1, ncp):.3f}")

print("== Positive control (BET-2) and GATE-GYM-FAM-01 (BET-1): exact binomial ==")
for p in (0.8, 0.65, 0.5):
    print(f"  promoted in >= 13 of 20 at joint power {p}: {binom_tail(20, 13, Fraction(str(p))):.3f}")
for p in (0.3, 0.5, 0.7):
    print(f"  FAM-01 kill >= 11 of 20 at flip rate {p}: {binom_tail(20, 11, Fraction(str(p))):.3f}; "
          f">= 6 of 10: {binom_tail(10, 6, Fraction(str(p))):.3f}")

print("== D.2 joint power form ==")
sdg, dg = 81.76, 14.747
zj = z(0.8 ** (1 / 4))
for name, zb in (("per comparison", z(0.8)), ("joint, C = 4", zj)):
    print(f"  {name}: z_beta {zb:.3f}, n = {math.ceil(((z(0.975) + zb) * sdg / dg) ** 2)}")
print(f"  0.25 * Delta_ref = {dg / 4:.2f} $/ac PV (GATE-GYM-BASE-01 regret bound)")

print("== D.6 small gates ==")
for k in (20, 24, 50):
    print(f"  0/{k}: one-sided 95% CP upper bound {1 - 0.05 ** (1 / k):.4f}")

print("== §40.5 auction lane (rate from P2 §10.9 / C062) ==")
rate = (133 + 10) / 9 + 100 / 12                      # BCTS Apr-Dec 2025 incl. no-bids, plus WA DNR ~100/yr
start = 0.5                                            # week 2
by18 = (18 - start) * rate
print(f"  {rate:.2f}/month, {rate * 12:.1f}/yr; about {by18:.0f} by month 18 from week 2")
for nreq in (368, 375):
    print(f"  n_req {nreq}: M3 holds while deff <= {by18 / nreq:.3f}; M4 (month 24) while deff <= "
          f"{(24 - start) * rate / nreq:.3f}")

print("== §1.4 doubling ==")
print(f"  robust high 29.8 + market-model high 25.6 = {29.8 + 25.6:.1f} < 60 (doubling the $60 central)")

print("== Bead graph: milestone by exit ancestry, orphans, title tags ==")
path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1] / "beads" / "beads.tsv"
with open(path, newline="", encoding="utf-8") as f:
    rows = {r["id"]: r for r in csv.DictReader(f, delimiter="\t")}
deps = {b: [d.strip() for d in r["depends"].split(",") if d.strip() not in ("", "-")] for b, r in rows.items()}
exits = {"M0": "BD-330", "M1": "BD-349", "M2": "BD-348", "M3": "BD-499", "M4": "BD-529"}


def under(root):
    seen, st = {root}, [root]
    while st:
        for d in deps.get(st.pop(), []):
            if d not in seen:
                seen.add(d)
                st.append(d)
    return seen


anc = {m: under(b) for m, b in exits.items()}
ms = {b: next((m for m in exits if b in anc[m]), None) for b in rows}
print("  under no exit bead:", ", ".join(sorted(b for b, m in ms.items() if m is None)) or "none")
for b, r in sorted(rows.items()):
    tags = set(re.findall(r"\((M\d)\b", r["title"]))
    if tags and ms[b] and ms[b] not in tags:
        print(f"  title tag {','.join(sorted(tags))} but under {ms[b]} first: {b}")
