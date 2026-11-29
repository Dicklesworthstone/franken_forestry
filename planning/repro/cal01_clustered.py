"""GATE-CAL-01 band test with worlds as clusters. Pure stdlib; run with python3 -I.
Pass: pooled coverage K/n in [0.75, 0.85], n = 12R, R independent worlds, m = 12 post-alarm resolutions each.
Within-world dependence enters through the ICC rho (design effect deff = 1 + 11 rho).
(1) normal approximation (as X4 3.8 and P4 27.20); (2) exact beta-binomial convolution (exchangeable ICC model).
"""
import math

M, LO, HI = 12, 0.75, 0.85

def ncdf(x): return 0.5 * (1 + math.erf(x / math.sqrt(2)))

def normal_pass(R, rho, p):
    s = math.sqrt(p * (1 - p) * (1 + (M - 1) * rho) / (M * R))
    return ncdf((HI - p) / s) - ncdf((LO - p) / s)

def world_pmf(rho, p):
    if rho == 0:
        return [math.comb(M, k) * p**k * (1 - p)**(M - k) for k in range(M + 1)]
    if rho == 1:
        return [1 - p] + [0.0] * (M - 1) + [p]
    t = 1 / rho - 1; a, b = p * t, (1 - p) * t
    lb = lambda x, y: math.lgamma(x) + math.lgamma(y) - math.lgamma(x + y)
    return [math.comb(M, k) * math.exp(lb(k + a, M - k + b) - lb(a, b)) for k in range(M + 1)]

def exact_pass(R, rho, p):
    w = world_pmf(rho, p); tot = [1.0]
    for _ in range(R):
        nxt = [0.0] * (len(tot) + M)
        for i, x in enumerate(tot):
            if x < 1e-300: continue
            for k, y in enumerate(w): nxt[i + k] += x * y
        tot = nxt
    n = M * R
    klo, khi = math.ceil(LO * n - 1e-9), math.floor(HI * n + 1e-9)
    return sum(tot[klo:khi + 1])

print("rho     R   normal(0.80/0.70)   exact beta-binomial(0.80/0.70)")
for rho in (0.0, 0.1, 0.2, 0.5, 1.0):
    for R in (50, 150, 250):
        print(f"{rho:4.1f} {R:5d}   {normal_pass(R, rho, .8):.3f} / {normal_pass(R, rho, .7):.3f}"
              f"       {exact_pass(R, rho, .8):.3f} / {exact_pass(R, rho, .7):.3f}")

print("\nSizing rule: smallest R with P(pass|0.80) >= 0.95 and P(pass|0.70) <= 0.05")
z = 1.959964
for rho in (0.0, 0.1, 0.2, 0.3, 0.5, 0.75, 1.0):
    closed = math.ceil((z / 0.05) ** 2 * 0.16 * (1 + 11 * rho) / M)
    Rn = next(R for R in range(1, 400) if normal_pass(R, rho, .8) >= .95 and normal_pass(R, rho, .7) <= .05)
    Re = next(R for R in range(max(1, Rn - 15), 400) if exact_pass(R, rho, .8) >= .95 and exact_pass(R, rho, .7) <= .05)
    print(f"rho={rho:4.2f} closed-form={closed:4d} normal-min={Rn:4d} exact-min={Re:4d}"
          f"  exact at closed-form: {exact_pass(closed, rho, .8):.3f} / {exact_pass(closed, rho, .7):.3f}")
