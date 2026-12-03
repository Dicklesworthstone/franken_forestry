## Appendix D. Math compendium

Shared formulas and known-answer links. Owning sections govern; `planning/repro/appendix_d.py` recomputes the worked
numeric vectors below and exits 8 on drift (DERIVATION).

### D.1 Discounting and value

- **Discount factor.** `(1 + r)^(−t)` at effective annual rate r and `e^(−ρt)` at continuous rate ρ, with t the
  elapsed years of `ForestTime` (§8), never a count of model steps (F-10). KA-9 (`1.05^(−30) = 0.231377` against
  `e^(−1.5) = 0.223130`) and PX-04 (5-year steps give 0.7462, ×3.23; C070) pin both errors (§27.12, §27.13).
  §8.4 owns exact integer-year rationals and fractional-year or continuous enclosures that certify final cents.
- **Faustmann land expectation value.** For an even-aged regime with net revenue `R(T)` at rotation age T,
  establishment cost C at age 0 and rate r:

  `LEV(T) = [R(T) − C·(1 + r)^T] / [(1 + r)^T − 1]`.

  - An annual carry cost c (tax, management) adds `−c / r`.
  - Intermediate cash flows (a thinning `R_k` at age k) enter the numerator as `R_k·(1 + r)^(T−k)`.
  - The optimal rotation `T* = argmax_T LEV(T)` on the declared yield table and price set.
  - KA-1a and KA-1b live in §15.1 (tested by §27.12 and GATE-REG-KA-01); §20.3 owns the FS-1 DCF fixture, including
    the exact matched real/nominal replay. Match nominal flows to nominal rates and real flows to real rates (§8.3).
- **Value across a horizon (KA-7, §27.12).** NPV = −100 + 600/1.05³⁵ = +$8.77, not the −$100 of a 30-year window
  that drops the receipt; terminal accounting (ADR-GYM-05) reports it, which defeats PX-01 and PX-03.
- **Terminal mark** `V_H = M_w(s_H) − L_w(s_H)` (ADR-GYM-05): §27.9 defines M (one frozen continuation valued at
  the harness reference price path, which no candidate moves) and L (obligations open at H; KA-10), defeating PX-02.

### D.2 Paired comparisons and common random numbers

- **Paired difference.** For candidate a and baseline b on the same world, truth member and draws, `d = V_a − V_b`
  and `Var(d) = σ_a² + σ_b² − 2ρ_ab·σ_a·σ_b`. CRN pairing is worth running when ρ_ab is high, and GATE-GYM-PAIR-01
  requires the unpaired/paired variance ratio to be ≥ 2 on the gym's own worlds.
- **Fixed-n normal planning.** One-sided α, power 1 − β, standardized effect δ = Δ/σ_d:

  `n = ((z_{1−α} + z_{1−β}) / δ)²`.

  At α = 0.05 and power 0.80, `n = 6.18/δ²`, so δ = 0.2 needs n ≈ 155; inverted, the minimum detectable effect at
  n is `δ = 2.486/√n` (2.486 = z_0.95 + z_0.80; P5B §33.9 uses it on n_eff).
- **Finite-sample certification.** For independent bounded cluster contrasts of width R, Hoeffding's
  inequality (1963) gives `P(mean − E[mean] ≥ t) ≤ exp(−2nt²/R²)`; apply it to the negated contrast for the
  other side. §27.9 binds the proof of support and score enclosures to the test. Under any composite null,
  at least one component is null, so an intersection of valid level-α_i rejections still has size ≤ α_i.
  §27.20 owns power sizing. Exact `PairedT` coverage assumes iid normal contrasts with positive variance and
  is model-conditional. A shared contrast with a rare loss defeats an unsupported normal model (PX-14).
- **Lognormal overhead.** Under iid normal logs, combine one-sided t and χ² pivots for log mean and variance
  by monotonicity of `exp(μ+σ²/2)`. The split side error gives finite-sample coverage ≥ 1−α for that side (§2).

### D.3 Spending α over repeated submissions

Use the task-equivalence or registered lane ledger (§27.7, §10.9; ADR-GYM-08 governs). Index i spends

`α_i = α / [i(i + 1)]`, with `Σ_{i≥1} α_i = α`.

With conditional validity given the pre-admission history at each request, the lifetime false-promotion
probability is ≤ α by the union bound (P2 §10; E088). Retain spent indices on faults and withdrawals.

Later requests need more pairs: at α = 0.05 and 80% power the fixed-n multiplier `((z_{1−α_i} + 0.8416)/2.486)²` is
1.27, 1.69, 2.31, 2.80 and 3.30 at i = 1, 2, 5, 10 and 20 (normal quantiles, distinct from §27.20's exact-t
`PairedT` benchmark and the bounded certification design; at i = 20, α_i = 0.000119
and z = 3.675). The cost is deliberate: it defeats "submit until something passes" (P03-C15; measured false
promotion 4.86% against the 4.98% bound, §27.1).

### D.4 Clustering and the effective sample size

Resolutions inside one release, one world or one wood basket are correlated. With m items per cluster and intraclass
correlation ρ, the Kish design effect for equal-size exchangeable clusters is

`deff = 1 + (m − 1)·ρ`, and `n_eff = n / deff`.

- At m = 12 and ρ = 0.5, deff = 6.5: 600 resolutions carry the information of about 92.
- Use Kish n_eff for variance planning (each scored quantity declares its cluster, P2 §9); GATE-FCST-03 compares raw
  settled-sale n with n_req estimated for the dependence and span in §10.9, and §10 and §27 govern independent updates
  and draws.
- Where one draw per cluster makes a count exactly binomial, no design effect is estimated: GATE-CAL-01 scores one
  uniformly drawn hidden slot per world, so its count is exactly binomial whatever the within-world dependence
  (§10.9).

### D.5 Anytime-valid monitoring of real-world forecasts

Real outcomes arrive one at a time, and everyone looks at them as they do. A fixed-n test that is checked repeatedly
loses its error control.

- **The tool.** An e-process (E_0 = 1, E_t ≥ 0) bounded by a test supermartingale under every distribution of the
  registered null for the weighted score difference on the declared scale. `PairwiseRace` tests the conditional
  null on that scale (§10.6).
- **The bound.** By Ville's inequality, `P(sup_t E_t ≥ 1/α) ≤ α`, so the lane may be checked after every update.
- **Nulls.** §10.6 binds the filtration, bets, missingness, randomization and dependence to the conditional null.
  Sequential drift ranks use rank-prefix exchangeability; frozen-ECDF ranks and heuristic CUSUM are diagnostic.
  Marginal PIT uniformity and null-generator replay do not establish conditional moments.
- **Update unit.** One update per §10.6 unit (ADR-FCST-04). Real-world finer updates need conditional-null evidence
  and the §10.9 replay screen (≥ 8 quarters, 576 due sales; screens generator rates, not Ville's live premise). With
  first bet zero, quarterly wealth is ≤ 1.5⁷ = 17.1 after 8 quarters. A live 231 disqualifies the study; `PerSlot`
  skill refers to normalized differences, with raw differences descriptive. §10.9 owns n_req, crossings and
  sensitivities (0.0064–0.0068 is a model sensitivity band, not an admission cutoff).

### D.6 Exact binomial gate arithmetic

For N IID Bernoulli trials use the exact binomial tail, never a normal approximation.
Its sampling confidence bounds use §7.4 `Confidence` with the trial estimand, tail and level, separate from prediction
intervals for future observations and deterministic enclosures.

- **Pass probability.** If the true failure rate is p, the gate passes with probability
  `P(X ≤ k) = Σ_{x≤k} C(N, x)·p^x·(1 − p)^(N−x)`. Each gate states this pass probability under a good system and
  under a bad one (§36).
- **One-sided upper bound (Clopper–Pearson).** `p_U(k)` solves `P(X ≤ k; p_U) = 1 − conf`.
  - GATE-CAL-02's count leg allows ≤ 83 of 2,000 null runs (p_U(83) = 0.0496, p_U(84) = 0.0501); its sharpness leg
    also applies (§10.9).
- **Small gates.** A battery of named fixtures (exploits, attacks, known answers) is a list of mechanism tests: pass
  or fail per fixture, no rate. Only fixtures drawn by seed from a registered generator support a rate: 20 of 20
  refused on IID draws gives upper bound 0.1391 at 95% (`1 − 0.05^(1/20)`). §27.20 schedules exploit runs.

### D.7 Proper scores

| Score | Definition | Use |
|---|---|---|
| CRPS | `CRPS(F, y) = ∫ (F(x) − 1{x ≥ y})² dx`; for an ensemble, `E|X − y| − ½E|X − X′|` | continuous forecasts: volume, price, growth |
| Interval score | `(u − l) + (2/α)(l − y)·1{y < l} + (2/α)(y − u)·1{y > u}` | registered prediction intervals |
| Brier | `(p − o)²` | binary events: sale clears, hurricane landfall in a basket |
| Auction outcome | Brier over the frozen award statuses + w·1{AwardPriced}·CRPS of price ÷ upset (`AuctionOutcome`, §10.6) | auction lane, GATE-FCST-03 |
| Skill | `1 − mean S / mean S_ref` over the same cases, S_ref a registered baseline (carry-forward, climatology, null growth) | every lane registers its baseline in the same transaction (P2 §10) |

CRPS and Brier are strictly proper and the auction sum is proper; the interval score is proper for its two
quantiles only, and the log score is a diagnostic, since a floor makes it improper (§10.6). Skill is a ratio of
mean scores on the frozen common roster; report undefined if the baseline mean is zero.

### D.8 Tail risk from joint draws

- **CVaR.** `CVaR_q(L) = min_ζ { ζ + E[(L − ζ)⁺]/(1 − q) }` (Rockafellar–Uryasev, the form §20.4 constrains); the
  minimizing ζ satisfies F(ζ−) ≤ q ≤ F(ζ), including atoms. Compute it from **joint** draws of every stand's loss
  under one event set.
- **Why marginals are refused.** CVaR is subadditive, so summed per-stand CVaRs only bound it from above, overstating
  by the diversification benefit; summed quantiles, or marginals under assumed independence, can understate. Each
  silently picks a dependence structure, and FFOREST-REF-123 refuses all of them (§21).
- **Beyond the record.** A historical resample cannot draw an unseen event, though aggregate losses can still exceed
  recorded totals. Confirmation uses §21's clustered generator and mandatory UU (ADR-RISK-01; D-2).

### D.9 Value of information

A measurement returns a signal Y on its registered error model. Its expected value of sample information is

`EVSI = E_Y[max_a E[V_a | Y]] − max_a E[V_a]`, and the action is worth buying when `EVSI − c > 0` at cost c.

- **Bounds.** `0 ≤ EVSI ≤ EVPI`, where EVPI is the zero-noise case, `E[max_a V_a] − max_a E[V_a]`. If no signal can
  change the chosen action, EVSI = 0.
- **Known answer.** Acting at V ~ N(μ, σ) against a fixed alternative a = μ gives `EVPI = σ·φ(0) = 0.3989σ`;
  KA-6, N(2000, 300) at ask 2000, gives $119.68/ac.
- Compare EVSI against the independent measurement cost on the registered error model (§14.7; GATE-GROW-VOI-01 checks
  exact EVSI); EVPI only caps it (§14, §26).

### D.10 Exact attribution

- **What the waterfall reports.** A paired value difference `d = V_a − V_b` is decomposed into lever terms that sum to
  d exactly: harvest timing, merchandising, market timing, cost, risk and terminal terms. A waterfall that does not
  sum is refused.
- **How the terms are computed.** By sequential substitution in a registered order, reported with the result. An
  order-free variant uses Shapley values over the K = 6 levers, which need all 2^K lever-subset values (64), not K!
  orders.
- **Tier factorial (§27.15).** Accountability across tiers uses a separate 2^k factorial of coherent interventions
  (k = 5, 32 arms). With Walsh effects τ_S over nonempty intervention subsets S on equally weighted arms, the
  population identity is `Σ_{|S|≥2} τ_S² / Σ_{|S|≥1} τ_S²` (1/3 for `(0,0,0,100)` on two levers). The estimate is
  §27.15's: bias-corrected `v_S = max(0, τ̄_S² − s_S²/80)` over clusters, interaction orders ≥ 2 over all nonempty
  orders. A zero denominator leaves attribution Indeterminate. Above 25% report whole-chain only
  (KILL-AUTH-DECOMP; BET-GYM-4).

### D.11 Stand metrics used across parts

| Quantity | Formula (US units) |
|---|---|
| Basal area | `BA = Σ k_BA·DBH²·TPA_i` (ft²/ac; DBH in inches; k_BA = π/576 = 0.0054541539…) |
| QMD | `QMD = √(BA / (k_BA·TPA))` |
| Reineke SDI | `SDI = TPA·(QMD/10)^1.605` |
| Doyle log rule | `BF = (D − 4)²·L/16` (D = small-end diameter in inches, L in feet) |

- **k_BA.** The area in ft² of a 1-inch circle, π/(4·144), is irrational, so it is not a `registries/units.toml`
  row: the exact in² → ft² ratio 1/144 is a definitional `[[constant]]`, and π/4 is the circle-area factor of the
  basal-area formula, applied in f64 by the stand-metrics code; 0.005454 is its print form.
- **SDI.** MaxDensity sets the self-thinning frontier, and validity boxes cap SDI, BA and DBH (§14).
- **Doyle.** Under-scales small logs; apply only in the registered log rule's domain and never print an unlabelled
  board foot (§8; `ConversionCard`).
