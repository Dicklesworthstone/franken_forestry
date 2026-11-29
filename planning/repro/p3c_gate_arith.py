"""P3C §21–§25 gate and kill arithmetic re-derived for review round 2 (standard library only).

Run: python3 -I planning/repro/p3c_gate_arith.py
1. ADR-RISK-03. The record maximum of n independent years covers q95 with probability 1 - 0.95^n; the smallest n
   reaching 0.95.
2. ADR-RISK-05. d = 0.67h and z0 = 0.10h at FS-1's 15-25 m loblolly; the height above which z0 > 1.0 m.
3. GATE-CARB-02 / KILL-CARB-CFBRANCH. N = 2(1 - rho)(s/C)^2 / 0.04^2 at s = C; TOST at alpha = 0.05 against
   +/-0.15 C with SE = 0.04 C (per-case pass at a true zero gap and at a true 0.15 C gap); P(>= 27 of 30); the
   Fisher-z one-sided 95% lower bound on a 50-pair pilot's rho = 0.9 and the pair multiplier it implies.
4. §24.1 FS-1 Fermi on the 20 t/ac thin: 100,000 ac / 28 y x (100 + 20) t/ac, 26 t loads, 250 workdays.
5. GATE-ACCT-02. Per perturbed arm (n = 142, pass at <= 8 misses): pass probability at 0.02 and at 0.10, the joint
   pass over 18 arms, the unambiguous-arm bound 1 - 0.05^(1/20), and the fixture count 9 x (20 + 20 + 142 + 142).
"""
import math
from statistics import NormalDist

Z = NormalDist()


def binom_cdf(k, n, p):
    return sum(math.comb(n, x) * p ** x * (1 - p) ** (n - x) for x in range(k + 1))


def main():
    print("1. ADR-RISK-03")
    for n in (41, 42, 58, 59):
        print(f"   n = {n}: 1 - 0.95^n = {1 - 0.95 ** n:.4f}")
    n_min = next(n for n in range(1, 200) if 1 - 0.95 ** n >= 0.95)
    print(f"   smallest n with coverage >= 0.95: {n_min}")

    print("2. ADR-RISK-05")
    for h in (15, 25):
        print(f"   h = {h} m: d = {0.67 * h:.2f} m, z0 = {0.10 * h:.2f} m")
    print("   z0 > 1.0 m when h > 10 m")

    print("3. GATE-CARB-02 / KILL-CARB-CFBRANCH")
    for rho in (0.0, 0.5, 0.9):
        print(f"   rho = {rho}: N = {2 * (1 - rho) / 0.04 ** 2:,.0f} pairs at s = C")
    for rho, g in ((0.0, 0.2), (0.5, 0.2), (0.9, 0.2)):
        print(f"   gap-only target at gap/s = {g}, rho = {rho}: N = {2 * (1 - rho) / (0.1 * g) ** 2:,.0f}")
    se, m, z = 0.04, 0.15, Z.inv_cdf(0.95)
    half = m - z * se
    p0 = 2 * Z.cdf(half / se) - 1
    p_at_m = Z.cdf((half - m) / se) - Z.cdf((-half - m) / se)
    print(f"   TOST: |g| < {half:.4f} C; P(pass | gap 0) = {p0:.4f}; P(pass | gap 0.15 C) = {p_at_m:.4f}")
    print(f"   'within one SE' at gap 0: {2 * Z.cdf(1) - 1:.4f}")
    n_c = 30
    p_kill0 = 1 - binom_cdf(26, n_c, p0)
    p_kill_m = 1 - binom_cdf(26, n_c, p_at_m)
    print(f"   P(>= 27 of 30 | gap 0) = {p_kill0:.4f}; P(>= 27 of 30 | gap 0.15 C) "
          f"{'< 1e-12' if p_kill_m < 1e-12 else f'= {p_kill_m:.2e}'}")
    r, npil = 0.9, 50
    lo = math.tanh(math.atanh(r) - z / math.sqrt(npil - 3))
    print(f"   Fisher z lower bound at rho^ = 0.9, n = 50: {lo:.4f}; pair multiplier {(1 - lo) / (1 - r):.3f}")

    print("4. §24.1 FS-1 Fermi")
    ac = 100_000 / 28
    for thin in (20, 30):
        t = ac * (100 + thin)
        print(f"   thin {thin} t/ac: {t:,.0f} t/yr, {t / 26:,.1f} loads, {t / 26 / 250:.1f} per workday")

    print("5. GATE-ACCT-02")
    arm = binom_cdf(8, 142, 0.02)
    bad = binom_cdf(8, 142, 0.10)
    print(f"   arm passes (<= 8 misses of 142) at 0.02: {arm:.4f}; all 18 arms: {arm ** 18:.4f}")
    print(f"   arm at 0.10: {bad:.4f}")
    print(f"   unambiguous 20/20 bound: {1 - 0.05 ** (1 / 20):.4f}; 0.861^20 = {0.861 ** 20:.4f}")
    print(f"   fixtures: {9 * (20 + 20 + 142 + 142):,}")


if __name__ == "__main__":
    main()
