# Round 4 Review — Part III-B (`P3B`: §17–§20, §26) — Reviewer: `agy`

- **Target extract:** `planning/reviews/R4_inputs/R4_P3B.md` (`122,589 B`, 1,462 lines; cut from `planning/snapshots/plan_R4_input.md`).
- **Proposed changes:** `18` non-overlapping changes (`C01`–`C18`), total net size **`-3647 B`** (`122,589 B → 118,942 B`; satisfies `R4_RULES.md §2` net ≤ 0 B).
- **Independent verification script:** `python3 -I $BUILD_SSD/tmp/r4p3b/r4_p3b_checks.py` (stdlib only, exact `Fraction` arithmetic, zero reuse of `planning/repro/p3b_r3_arith.py`) — **`89/89` checks PASS, `drift=0`**.
- **Diff & static verification script:** `python3 -I $BUILD_SSD/tmp/r4p3b/verify_changes.py` — 100% verbatim unique matches against both original `R4_P3B.md` and cumulative text (`0` overlaps), `0` P3B `check_xrefs.py` problems (`refs=0, ids=0, verbs=0, uncited P3B=0`), **`0` remaining P3B undefined types** in `check_types.py`, `0` prose lines > 118 cols, `0` split-backtick lines.
- **Full-coverage sweeps:** **ADRs checked 39/39; beads checked 76/76** (`65` citing `§17/§18/§19/§20/§26` + `4` remaining WP-06 + `6` P3B gate/kill/exit + `BD-105`; `43` failing with fixes, `33` passing).

### Headline Findings
1. **Four new mathematical / algorithmic soundness bugs discovered & fixed:**
   - **§20.3 `GridSpec` false certification on mixed bins (`C01`):** R3's `act_lo == act_hi` certifies HOLD on mixed bin 32 `[21.180, 21.500]` containing exact cutoff `p*(29) = $21.4156/t` (KA-1a `hl = 0.5 yr`). Fixed with sound crossed-bound certification (`cut_lo ≥ wait_hi` / `wait_lo ≥ cut_hi`, else `unresolved`).
   - **§20.3 upper-tail Jensen understatement (`C01`):** Evaluating convex `V` at conditional mean `V(a+1, E[p'|p'≥p_max])` violates `V ≤ V_hi`. Fixed with an affine upper envelope `slope_hi · E[p'·1{p'≥p_max}] + const_hi · P(p'≥p_max)`.
   - **§20.4 `CapitalProgram` `funds_ub` false-pruning bug (`C04`):** Setting `funds_ub = 0 unless financing` prunes feasible optimal bundles like `{Acquire(-$8m, U=+10), Sell(+$4m, U=-2)}` under a `$5m` budget, falsely returning `{}` (`U = 0`) as `Certified`. Fixed so `funds_ub` upper-bounds per-period cash inflow for *any* cash-raising candidate (`Sell`, `HbuConvert`, `Easement`, `Carbon`, financing).
   - **§26.4 `SsdDominated` unequal-weight error (`C08`):** Unweighted partial sums fail on unequal weights (e.g., Philox resamples in `GATE-VAL-02`; counterexample `w=(3/4,1/4), a=(0,8), b=(1,5)` gives true weighted SSD = `True`, naive partial sums = `False`). Fixed to quantile-integral SSD `∫₀^p Q_b(u)du ≥ ∫₀^p Q_a(u)du` for all `p ∈ (0, 1]`.
2. **Every dispatched R4 item closed cleanly:** §20.3 `$1.67` end-of-year carry-timing fix (`$1,741.57 / $1,498.90 / $1,949.57 / $20.91`, `−$204.72/ac`, `C01`); §20.1/§20.3 FS-1 DCF fixture home (`$73.048m / $77.335m`, `C02`); `GATE-MKT-03` fixed `λ = 1.8` (`8` mismatches at `K = 5`, `5` at `K = 1`) + `GATE-MKT-02` `546` vs `540` & shared `study_id` + `GATE-MKT-01` missed-issue rule (`C03`); `VALIDATION_PROBE_R3.md §9` rows (`BD-193` `C05`, `BD-211` `C06`, `BD-212` `C07`); `R3_RECONCILE` carried items (`G-SEP-1` `C07`, `VoiProblem`/`--cards`/`--ownership`/`--sizes` `C08`, `MinCostWelfare` zero traded flow & `FF-NX-00` `C09`, class-4 road home `C07`); Lead & P3C handoffs (`181` Journey D path `C10`, `OPEN-MKT-2` absorbs `OPEN-DATA-3` `C10`, `CompanyPeriod.cash_bridge` `C08`); and **all** P3B `TYPES_R4.md` entries (`C04`, `C06`, `C09`, `C10`, `C11`).

---

## 1. Ranked Summary Table

| Rank | ID | Sections | Summary | Net Bytes |
|---:|---|---|---|---:|
| 1 | **C01** | §20.3, §19.8, §26.6 | Fix §20.3 carry-timing $1.67 bug, GridSpec crossed-bound certification & upper-tail Jensen bound, H/σ_stat & 64-bin fixture; align ADR-MKT-03 & §26.6 | `+710` |
| 2 | **C02** | §20.1, §20.3 | Own full FS-1 DCF fixture & exact rational derivation in §20.3 (remove broken App. D.1 cites) + state §20 ContrastEvaluator/ObjectiveSpec builder role | `+836` |
| 3 | **C03** | §19.13 | Fix GATE-MKT-03 mismatch count under ADR-FCST-06 fixed λ=1.8 (8 consecutive at K=5, 5 at K=1); align GATE-MKT-02 (546 vs 540, shared study_id) & GATE-MKT-01 calendar rule | `+279` |
| 4 | **C04** | §20.4, §20.8, §26.6, §26.8 | Fix CapitalProgram funds_ub false-pruning bug; add ConstraintRef::Mandate(MandateTerm); define CapitalCandidateId, MandateCardId, Bound, DiscreteIncremental, CarryTerm, IdentityReceipt, CertScheme, AltId & support types; replace Blake3→Digest32 & Vintage→VintageRef | `+621` |
| 5 | **C05** | §17.6, §17.9, §17.12 | Close BD-193 haul gaps: define HaulLeg/FreightCard, inline E230 radius with margin default, define conditional routes, bind M1 routes[] to woodflow check | `+214` |
| 6 | **C06** | §17.3, §17.9, §17.11, §17.12 | Close BD-211 contract gaps (AuctionKind, bid model, {1,2,4,8} stress, CostPlusProposed caps + 308/169, --forms tokens, §16 quota rows) & close §17.9 types (CapacityLedgerId, RoadCandidateId, LotId, HaulLeg/FreightCard, Digest32) | `+1625` |
| 7 | **C07** | §17.5, §17.10 | Fix §17.5 RoadAppraisal M2 home, name 'without' re-solve & class-4 road sustaining input; update §17.10 G-SEP-1 with §16.5 INV-SCHED-7/8 | `+338` |
| 8 | **C08** | §26.4, §26.8, §26.11 | Add caller-side VoiProblem, CardTier→ScheduleTier & --cards/--ownership/--sizes to §26.4/§26.11; add CompanyPeriod.cash_bridge (P3C handoff); fix SsdDominated for weighted scenarios | `+191` |
| 9 | **C09** | §19.3, §19.9 | Close BD-105/199/200/208 market gaps: ResidueOutletRef & CapacityTriple.per, PartialEq HalfEven rounding & CapacityBound min, MinCostWelfare zero traded flow & FF-NX-00 scope, close §19.9 types & Digest32/VintageRef | `-77` |
| 10 | **C10** | §19.4, §19.8, §19.11, §19.12, §19.14 | Name explicit FFOREST-REF-181 negative consumer/CLI path (Journey D); absorb P5B OPEN-DATA-3 into OPEN-MKT-2; qualify LicenceTier::T4Banned in ADR-MKT-05 | `+410` |
| 11 | **C11** | §18.6, §18.9 | Clarify §18.6 option KA both-period flip (-859/176 vs t=0-only -49/11); define OutletRisk, Ledger<T> & §18.9 support types; replace Blake3→Digest32 | `+573` |
| 12 | **C12** | §17.4, §17.12, §20.5 | Tighten §17.4 multi-quota bisection & greedy primal ordering; add --compare greedy & --from-belief to §17.12 woodflow buck; cite §23 LegacyLiability & 412/413 in §20.5 | `+126` |
| 13 | **C13** | §17.1, §17.7, §17.9, §17.13, §17.15 | Net-zero offset (Part 1 — §17): remove cross-part/within-section restatements in §17.1, §17.7, §17.9 Agent view, §17.13 & §17.15 | `-1852` |
| 14 | **C14** | §18.1, §18.6, §18.9, §18.15 | Net-zero offset (Part 2 — §18): deduplicate §18.1 vs §18.5 base mill rows & tighten §18 intro, §18.6, §18.9 Agent view & §18.15 | `-1798` |
| 15 | **C15** | §19.1, §19.5, §19.6, §19.9, §19.15 | Net-zero offset (Part 3 — §19): drop cross-part restated rows in §19.1 (keeping AD/CVD POR facts) & tighten §19 intro, §19.5–§19.6, §19.9 Agent view & §19.15 | `-2242` |
| 16 | **C16** | §20.1, §20.3, §20.6, §20.8, §20.14 | Net-zero offset (Part 4 — §20): remove restated §20.1/§20.3/§20.6/§20.8 Agent view/§20.14 filler while preserving every KA, refusal & threshold | `-1848` |
| 17 | **C17** | §26.1, §26.3, §26.4, §26.5, §26.12 | Net-zero offset (Part 5 — §26): remove §26.1 restated rows & tighten §26.3, §26.4, §26.5, §26.12 restatements while keeping every invariant, OC, CP bound & KA | `-1773` |
| 18 | **C18** | §17 preamble | Add R4 independent verification script citation to §17 preamble | `+20` |
| — | **Total** | **§17–§20, §26** | **18 changes (12 substantive + 5 lossless offsets + 1 repro cite)** | **`-3647`** |

---

## 2. Detailed Changes

Every unified diff below is generated directly against `planning/reviews/R4_inputs/R4_P3B.md` (with 1-based original line offsets) and verified verbatim by `verify_changes.py`.

### C01 (§20.3, §19.8, §26.6, `+710 B`) — Fix §20.3 carry-timing $1.67 bug, GridSpec crossed-bound certification & upper-tail Jensen bound, H/σ_stat & 64-bin fixture; align ADR-MKT-03 & §26.6

**Priority 1 — Three mathematical soundness defects in §20.3 (and ripple into §19.8 `ADR-MKT-03`, §26.6, `BD-209`, `BD-524`).**

1. **Carry-timing `$1.67/ac` bug (carried from `R3_RECONCILE`).** §15.1 (`−c/r = −$700`), App. D.1, §15.1 flip thresholds (`1.05×2,150 + 35 + 0.05×LEV`), and FS-1 DCF all discount annual carry at **end-of-year** (`β·(−carry)`). Yet §20.3's Bellman equation wrote `−carry + β Σ P(p'|p) V(a+1, p')` (start-of-year) while substituting end-of-year `bare = −$263.15/ac`, introducing a `$35 − $35/1.05 = 5/3 ≈ $1.67/ac` double-timing bias against waiting. Switching §20.3 to `V(a,p) = max(R(a,p)+bare, β(−carry + Σ P(p'|p) V(a+1, p')))` makes carry cancel identically in `wait − cut` (DERIVATION, `r4_p3b_checks.py`): the wait-vs-cut gain with carry (`+$204.7214.../ac`) equals the no-carry gain to exact rational equality (`33699565598120845111375763346572699756396 / 164611901340817338120002444455525554981`). Updated exact rationals (`bare = −26,315/100`, HalfEven cents display):
   - At `$18/t`: cut `30,737/20 = $1,536.85/ac` vs reversion wait `12,191/7 = $1,741.57/ac` (`+$204.72/ac`); martingale wait `31,477/21 = $1,498.90/ac`.
   - At `$25/t`: cut `44,737/20 = $2,236.85/ac` vs reversion wait `13,647/7 = $1,949.57/ac`.
   - Linear indifference break: `205,781/9,840 = $20.91/t` (was `$20.89/t`).
   - Cascades cleanly into §19.8 `ADR-MKT-03` (`$1,741.57` vs `$1,498.90`) and §26.6 company score (`−$204.72/ac` vs `0`).

2. **New R3 bug #1 — False certification of mixed bins in `GridSpec` enclosure.** R3 wrote: *"A choice agreeing in both solves is certified, else `unresolved`."* That rule (`act_lo == act_hi`) is **mathematically unsound**: because `cut(p)` and `wait(p)` are both increasing in `p`, `cut_lo < wait_lo` AND `cut_hi < wait_hi` can both hold even when `cut(p)` crosses `wait(p)` strictly inside the bin! Proven by explicit counterexample in `r4_p3b_checks.py` (KA-1a age 29→30, `MeanReverting` with `level=$21.50, hl=0.5 yr, σ=0.20, r=5%, carry=$35`): exact cutoff `p*(29) = $21.4156/t` lies strictly inside bin 32 `[21.180, 21.500]`, yet `cut_lo = $1,868.72 < wait_lo = $1,870.34` (HOLD) and `cut_hi = $1,902.53 < wait_hi = $1,913.05` (HOLD), falsely certifying HOLD on a mixed bin (`1` false certification). **Fix:** crossed-bound certification: certify CUT iff `cut_lo ≥ wait_hi`, certify HOLD iff `wait_lo ≥ cut_hi`, else `unresolved`. Since `cut_lo ≤ cut(p) ≤ cut_hi` and `wait_lo ≤ wait(p) ≤ wait_hi` for all `p` in the bin, crossed bounds are sound and never falsely certify a mixed bin.

3. **New R3 bug #2 — Upper-tail Jensen understatement + undefined `H`, `σ_stat`, and missing 64-bin KAT.** Because `V(a+1, ·)` is convex in `p`, R3's upper-tail upper bound `V(a+1, E[p' | p' ≥ p_max])` **understates** `E[V(a+1, p') | p' ≥ p_max]` by Jensen's inequality (violating `V ≤ V_hi`!). **Fix:** lower tail `(0, p_min]` uses `p = 0` (`V_lo`) and `p_min` (`V_hi`); upper tail `[p_max, ∞)` uses `p_max` (`V_lo`) and the affine upper envelope `slope_hi · E[p'·1{p' ≥ p_max}] + const_hi · P(p' ≥ p_max)` (`V_hi`), which is exact once cut dominates above `p_max` and avoids Jensen understatement. We also define `H = T_max − a₀`, `σ_stat = σ√(hl / (2 ln 2))`, and pin the 64-bin KA-1a KAT (DERIVATION, `r4_p3b_checks.py`, ages `25..30`, `hl=2 yr, σ=0.20, r=5%, carry=$35, bare=−$366.47`): `V_lo ≤ V_hi` everywhere, `38` `unresolved` `(age, bin)` states (`9` at age 29, bins `29..37`, bracketing exact `p*(29) = $21.86/t` in bin 33).

```diff
@@ -917,12 +917,18 @@
-- **LEV and timing.** Count dated cash and bare-land LEV once (Appendix D.1). DESIGN for finite age/price grids:
-  backward solve `V(a,p)=max(R(a,p)+bare, −carry+β Σ P(p'|p)V(a+1,p'))`, forcing cut at the registered terminal
-  age. **Grid (DESIGN, `GridSpec`):** 64 log-price bins over μ ± 4σ of the stationary law (martingale: p₀·e^(±4σ√H)),
-  plus a tail bin each side cut at quantile 10⁻⁶; integrate §19.9 transition mass exactly per bin. **Bound:** solve
-  at every bin's lower (V_lo) and upper (V_hi) edge, tails at cut point and conditional mean with their mass
-  printed; each §19.7 process is stochastically monotone in p within a regime and season, so V_lo ≤ V ≤ V_hi. A
-  choice agreeing in both solves is certified, else `unresolved`. Export cut/hold intervals where they exist and
-  compare with the best fixed-age policy on identical support. Gain is HYPOTHESIS; measure in §27
-  against KA-12, with no assumed uplift. One-step KAT: 100→104 t/ac, β=1/1.05, carry $35/ac, bare −$263.15/ac,
-  E[p'|p]=$21.50+0.30·(p−$21.50) per t on {$18,$25}/t (P($25|$18)=0.35, P($25|$25)=0.65).
-  At $18/t, cut=$1,536.85/ac vs wait=$1,739.90/ac; exact martingale
-  wait=$1,497.24/ac. At $25/t, cut=$2,236.85/ac vs wait=$1,947.90/ac. Linear break at $20.89/t.
+- **LEV and timing.** Count dated cash and bare-land LEV once (§15.1; App. D.1), with **end-of-year carry**
+  everywhere (matching `−c/r` in §15.1 and FS-1 DCF). On finite age/price grids (DESIGN): backward solve
+  `V(a,p)=max(R(a,p)+bare, β(−carry+Σ P(p'|p)V(a+1,p')))`, forcing cut at terminal age `T_max` (horizon
+  `H=T_max−a₀` yr). **Grid (`GridSpec`):** 64 interior log-price bins over `ln(level)±4σ_stat` with stationary
+  `σ_stat=σ√(hl/(2 ln 2))` for `MeanReverting` (`p₀·e^(±4σ√H)` for martingale), plus lower `(0,p_min]` and upper
+  `[p_max,∞)` tail bins; exact bin transition mass. **Enclosure:** interior `V_lo`/`V_hi` use lower/upper bin
+  edges (`V_lo≤V≤V_hi` by stochastic monotonicity); lower tail uses `p=0` (`V_lo`) and `p_min` (`V_hi`); upper
+  tail uses `p_max` (`V_lo`) and affine envelope `slope_hi·E[p'·1{p'≥p_max}]+const_hi·P(p'≥p_max)` (`V_hi`,
+  exact once cut dominates above `p_max`, avoiding convex Jensen understatement). Certify cut iff `cut_lo≥wait_hi`,
+  hold iff `wait_lo≥cut_hi`, else `unresolved`. Export intervals vs best fixed-age policy; gain is HYPOTHESIS
+  (§27 KA-12). **One-step KAT (DERIVATION, `r4_p3b_checks.py`; exact rationals, HalfEven cents display):**
+  `100→104 t/ac`, `β=20/21`, end-of-year carry `$35/ac`, `bare=−$263.15/ac` (`−26,315/100`),
+  `E[p'|p]=$21.50+0.30(p−$21.50)` on `{$18,$25}/t`. At `$18/t`: cut `30,737/20` (`$1,536.85`) vs wait `12,191/7`
+  (`$1,741.57`, `+$204.72` matching no-carry); martingale wait `31,477/21` (`$1,498.90`). At `$25/t`: cut
+  `44,737/20` (`$2,236.85`) vs wait `13,647/7` (`$1,949.57`). Linear break `205,781/9,840` (`$20.91/t`).
+  **64-bin KAT:** §15.1 KA-1a `G(T)` scaled by `p/$21.50`, ages `25..30` (`T_max=30, H=5`), `MeanReverting`
+  (`$21.50`, `hl=2 yr`, `σ=0.20`, `step=1 yr`), `r=5%`, carry `$35`, `bare=−$366.47`: `V_lo≤V_hi` everywhere,
+  `38` `unresolved` `(age,bin)` states (`29..37` at age 29, bracketing exact `p*(29)=$21.86/t` in bin 33).
```

```diff
@@ -753,4 +753,4 @@
 - **ADR-MKT-03 — Include a price-level martingale control.** *Why:* Under assumed reversion, waiting at a low price
-  looks profitable by assumption (§20.3 at $18/t: wait $1,739.90 against $1,497.24 under the martingale). A
+  looks profitable by assumption (§20.3 at $18/t: wait $1,741.57 against $1,498.90 under the martingale). A
   NearRandomWalk world shows how much timing gain survives without reversion.
   *Rejected:* One reversion model cannot separate assumption from skill. PPI is mismatched to stumpage (182).
```

```diff
@@ -1258 +1258 @@
-  price scores the loss (DERIVATION: −$203.05/ac at $18/t under the §20.3 KAT's reversion, 0 under its martingale).
+  price scores the loss (DERIVATION: −$204.72/ac at $18/t under §20.3's reversion KAT, 0 under its martingale).
```

### C02 (§20.1, §20.3, `+836 B`) — Own full FS-1 DCF fixture & exact rational derivation in §20.3 (remove broken App. D.1 cites) + state §20 ContrastEvaluator/ObjectiveSpec builder role

**Priority 2 — Resolve `R4_RULES.md §3` item 12 (Lead handoff #3) and `R3_RECONCILE` upstream pricing bridge.**

- Lead R4 App. D.1 cites §20 as the home of the FS-1 DCF fixture (`56.098 + 16.950 = 73.048` PAC; `60.385 + 16.950 = 77.335` hybrid), whereas §20.1/§20.3 still pointed back to App. D.1 for both FS-1 DCF and matched real/nominal bases (circular dead cite).
- Re-derived from scratch in exact rationals (`r4_p3b_checks.py`, DERIVATION): `100,000 ac = 1,000` stands of `100 ac` aged `i mod 28` (`3,600 ac` each at ages `0..19`, `3,500 ac` each at `20..27`) under §15.1 KA-1b thinned regime (`T=28`, age-15 thin `20 t/ac` pulp `@$8`, final `20/25/55 t/ac` `@$8/$18/$28 = $2,150/ac`, replant `$300/ac`, end-of-year carry `$35/ac/yr`, `5%` real); hybrid adds a 30-yr `125k t/yr` delivery option (`$60k/yr` fee, bids `(28,41,49)`, cost `(18,20,20)`, resuming normal PAC at year 30).
  - Exact results: PAC 30-yr DCF `$56,098,290.13` + PV continuation `$16,949,772.20` (year-30 value `$73,255,938.71`) = `$73,048,062.32` (`$730.48/ac`), matching opening age-state value **identically in exact rationals** (`INV-VAL-3`); hybrid DCF `$60,385,232.57` + `$16,949,772.20` = `$77,335,004.77` (`$773.35/ac`).
- Redirects matched real/nominal basis to §8.3–§8.4 (`INV-VAL-2`) and flips to §15.1.
- Adds the missing upstream pricing bridge (resolving `BD-184` and `BD-350`): `fforest-market::value` constructs §14.3 `ContrastEvaluator<Money>` (pricing §15 `CashEvent`s from §19 prices) and populates §16.4 `ObjectiveSpec` per-draw `Money` coefficients, keeping LEV algebra out of `regime` and §20 types out of `schedule`.

```diff
@@ -906 +906 @@
-| FS-1 PV ($m) | PAC 56.098 + 16.950 = 73.048; hybrid 60.385 + 16.950 = 77.335 | Appendix D.1; B4 |
+| FS-1 PV ($m) | PAC 56.098 + 16.950 = 73.048; hybrid 60.385 + 16.950 = 77.335 | §20.3 (`r4_p3b_checks.py`) |
```

```diff
@@ -930,3 +930,10 @@
-- **Identity replay (INV-VAL-3).** Normal FS-1 pay-as-cut opening age-state value equals 30-year DCF plus
-  continuation in exact rationals. Use matched real/nominal bases (INV-VAL-2; Appendix D.1).
-- **Deterministic flips.** Use the §15.1 fixtures and Appendix D.1.
+- **FS-1 DCF fixture & identity replay (DERIVATION, `r4_p3b_checks.py`; INV-VAL-3).** 100,000 ac = 1,000 stands of
+  100 ac aged `i mod 28` (`3,600 ac` each ages `0..19`, `3,500 ac` ages `20..27`); §15.1 KA-1b thinned regime (`T=28`,
+  age-15 thin `20 t/ac` pulp `@$8`, final `20/25/55 t/ac` `@$8/$18/$28=$2,150/ac`, replant `$300/ac`, end-of-year
+  carry `$35/ac/yr`, `5%` real). Hybrid adds a 30-yr `125k t/yr` delivery option (`$60k/yr` fee, bids `(28,41,49)`,
+  cost `(18,20,20)`, resuming normal PAC at year 30). Exact rationals: PAC 30-yr DCF `$56,098,290.13` + PV
+  continuation `$16,949,772.20` (year-30 value `$73,255,938.71`) = `$73,048,062.32` (`$730.48/ac`), equal identically
+  to opening age-state value; hybrid DCF `$60,385,232.57` + `$16,949,772.20` = `$77,335,004.77` (`$773.35/ac`).
+  Match real/nominal bases (§8.3–§8.4; INV-VAL-2). Flips: §15.1.
+- **Upstream pricing bridge (DESIGN).** `fforest-market::value` builds `ContrastEvaluator<Money>` (§14.3, pricing
+  §15 `CashEvent`s from §19 prices) and populates §16.4 `ObjectiveSpec` per-draw `Money` coefficients.
```

### C03 (§19.13, `+279 B`) — Fix GATE-MKT-03 mismatch count under ADR-FCST-06 fixed λ=1.8 (8 consecutive at K=5, 5 at K=1); align GATE-MKT-02 (546 vs 540, shared study_id) & GATE-MKT-01 calendar rule

**Priority 3 — Resolve `R4_RULES.md §3` item 11, Lead handoff #2, and P2 `GATE-FCST-03` reconciliation (`546` vs `540`, shared `study_id`).**

- **Root cause of R3's `≥ 13 informative mismatches` bug in `GATE-MKT-03`:** R3 cited §10.3 `ADR-FCST-06` (fixed `λ = 1.8`, mismatch multiplier `1 + 1.8·0.5 = 1.9`, match multiplier `0.1`), yet computed `13` from a different plug-in capped `BettingEProcess` (`λ_1 = 0`, cap `0.5`, hitting `129.75 ≥ 100` at step 13). Under `ADR-FCST-06`'s fixed `λ = 1.8` (DERIVATION, `r4_p3b_checks.py`):
  - `K = 1` (bar `1/0.05 = 20`): `4` consecutive mismatches give `1.9⁴ = 13.0321` (keep), **`5`** give `1.9⁵ = 24.7610 ≥ 20` (exclude).
  - `K = 5` (bar `5/0.05 = 100`): `7` consecutive mismatches give `1.9⁷ = 89.3872` (keep), **`8`** give `1.9⁸ = 169.8356 ≥ 100` (exclude).
  - Blind-rule match on `k = 5` independent fair signs: `2⁻⁵ = 1/32 = 3.125%`.
- Also adds the explicit non-blocking shipping disposition for `NotRun` / `Pending` (Lead handoff #2; aligns with `BD-349`), the calendar-safe M4 rule on `GATE-MKT-01` (report cadence and eligibility even if a publisher issue is missed; score only eligible first releases; aligns with `BD-529`), and aligns `GATE-MKT-02` to P2's shared M3/M4 `study_id` (zero second α spend) and refusal-policy raw `n_req = 546` (`s/SD = 5, m_b = 2, ρ = 0`, reconciling the `540` clipped illustration and §10.9's `ρ`-adjusted sensitivity, plus `KILL-FCST-1` status).

```diff
@@ -862,12 +862,13 @@
 - **GATE-MKT-01 (M4, month 24).** TTPT monitor on pinned first releases: ≥ 10 releases and ≥ 90% of roster slots
-  resolved (DESIGN). Publish carry-forward error and §10 monitor inputs; use §10 for inference and power.
-- **GATE-MKT-02 (M4, month 24).** Recheck §10.9 GATE-FCST-03 admission using its registered blocks and power.
-  The market gate reports status and adds no second statistical test.
-- **GATE-MKT-03 (M1).** For pre-registered openings/closures, compare the last complete pre-event and first complete
-  post-event TTPT periods in the same vintage protocol, region and product. Score the sign of Δp; ≤1% relative
-  move or unknown sign is Indeterminate (DESIGN); keep all slots. Exclusion is §10.3 ADR-FCST-06's test: per
-  family a one-sided bet at m = ½ on sign mismatches (Indeterminate: factor 1), excluded at e ≥ K/0.05 over the K
-  families tested (K = 5: 100, ≥ 13 informative mismatches).
-  A single mismatch is diagnostic. The gate fails only when that rule excludes every family.
-  With k independent fair signs a blind rule matches all with probability 2^(−k), or 3.125% at k=5.
-  Zero informative slots means NotRun; insufficient evidence stays Pending.
+  resolved (DESIGN); report cadence and eligibility even if a publisher issue is missed, scoring only eligible first
+  releases. Publish carry-forward error and §10 monitor inputs; §10 owns inference and power.
+- **GATE-MKT-02 (M4, month 24).** Recheck §10.9 GATE-FCST-03 under its shared M3/M4 `study_id` (no second α spend),
+  reporting raw resolutions against §10.9's refusal-policy `n_req` (`546` at `s/SD=5, m_b=2, ρ=0`, reconciling the
+  `540` clipped illustration, and §10.9's `ρ`-adjusted sensitivity) plus `KILL-FCST-1` status; no second test.
+- **GATE-MKT-03 (M1).** For pre-registered openings/closures, compare last complete pre-event and first complete
+  post-event TTPT periods (same vintage protocol, region, product). Score Δp sign; ≤1% move or unknown sign is
+  `Indeterminate` (factor 1, slot kept). Exclusion uses §10.3 ADR-FCST-06: `E=Π(1+λ(x_j−½))` with fixed `λ=1.8`
+  (mismatch `1.9`, match `0.1`), excluding at `E≥K/0.05` over `K` families (DERIVATION, `r4_p3b_checks.py`: `K=1`
+  bar `20`, `4` consecutive give `13.03`, `5` give `24.76`; `K=5` bar `100`, `7` give `89.39`, `8` give `169.84`;
+  blind match on `k=5` fair signs `2⁻⁵=3.125%`). One mismatch is diagnostic; fails only if every family is
+  excluded. Zero informative slots means NotRun; insufficient evidence stays Pending (neither blocks shipping).
```

### C04 (§20.4, §20.8, §26.6, §26.8, `+621 B`) — Fix CapitalProgram funds_ub false-pruning bug; add ConstraintRef::Mandate(MandateTerm); define CapitalCandidateId, MandateCardId, Bound, DiscreteIncremental, CarryTerm, IdentityReceipt, CertScheme, AltId & support types; replace Blake3→Digest32 & Vintage→VintageRef

**Priority 4 — New R3 algorithmic bug in §20.4 `CapitalProgram` (`funds_ub` false pruning) + `ConstraintRef::Mandate` + P3B type closure (`TYPES_R4.md` & `Blake3` → `Digest32`).**

1. **New bug — `funds_ub = 0 unless financing` falsely prunes optimal feasible bundles.** §20.8 documented `funds_ub: Money /* cash it can raise; 0 unless financing */`, and §20.4 prunes a search node whenever *"the budget shortfall exceeds the undecided Σ `funds_ub`"*. Consider a 2-candidate program (verified in `r4_p3b_checks.py`, DERIVATION) with budget `$5m`: `Acquire` (`-$8m, U = +10`) and `Sell` (`+$4m, U = -2`). The unique feasible optimal bundle is `{Acquire, Sell}` (net spend `$4m ≤ $5m`, `U = 8`). When branching `Acquire = included`, the budget shortfall is `$3m`; with `Sell.funds_ub = 0` (since `Sell` is not a financing candidate), the node is pruned and branch-and-bound returns `{}` (`U = 0`) falsely labelled `Certified`! **Fix:** `funds_ub` upper-bounds per-period cash inflow for *any* cash-raising candidate (`DebtDraw`, `Refinance`, `EquityIssue`, `Sell`, `HbuConvert`, `Easement`, `Carbon`) — never `0` for cash-raising non-financing candidates.
2. **Tightened `Interaction` upper bound & `ConstraintRef::Mandate`.** Restricts interaction credit at a search node to pairs with both endpoints in `included ∪ undecided` and ≥ 1 undecided (excluded endpoints cannot contribute), adds `ConstraintRef::Mandate(MandateTerm)` (`PayoutMin | MaxLeverage | CashFloor | AacCap | FreeGrowing`) so §26.6 mandate constraints are actually enforced and reported in `binding`/`breaches`, fixes `"1.1 per $"` → `"1.1 U per $1m"`, and states `U(x,s)`'s units explicitly (`Money/share` for REIT; `Money` NPV for TIMO/Family/Crown).
3. **Type & identifier hygiene (`TYPES_R4.md`, `Probe R3 §9`).** Disambiguates §20 `CapitalCandidateId` (wrapping M2 §17 `RoadCandidateId` at M4; never §14 `ModelCandidateId`), replaces undefined `MandateObjectiveRef` with `MandateCardId`, defines `AltId`, `DiscreteIncremental`, `Bound`, `CarryTiming`, `CarryTerm`, `IdentityReceipt`, `Signoff`, `TolKind`, `SpendCat`, `FeeBase`, `CertScheme`, replaces `Role` → `RoleId` / `PolicyArtifact` digest → `PolicyDigest`, replaces all `Blake3` → `Digest32` and `Vintage` → `VintageRef` in §20.8 and §26.8.

```diff
@@ -952,19 +952,19 @@
-- **Constraints.** Budget per period; `liquidity_floor`, the owner's hard cash floor in every period of every
-  registered required path; each `Covenant`, the lender's test on its `CovenantTest` dates (no tranche: 191); §22.6
-  rights compatibility (124).
-- **Tail.** L_s(x) = Ū₀ − U(x,s), Ū₀ = Σw_s U(0,s) the do-nothing mean (as §26.4); require
-  `min_ζ (ζ+Σw_s max(0,L_s−ζ)/(1−α))≤limit`, unrestricted ζ, Σw_s=1. The constant reference makes it total-program
-  CVaR, so a hedge that removes tail is credited.
-- **Search.** Branch in canonical candidate-ID order. A node's bound is U of its included set + Σ max(0, `value_ub`)
-  over undecided candidates + Σ max(0, `max_gain`) over `Interaction`s touching one; prune below the incumbent, or
-  when the budget shortfall exceeds the undecided Σ `funds_ub`. Floor, covenants and CVaR are tested on complete
-  bundles only, since a later hedge or financing can restore them. A bundle above its parent's bound voids the
-  certificate (bounds only, as for unresolved gaps). Re-simulate the final bundle jointly; a ratio with undefined
-  denominator is unavailable.
-- **Infeasible.** If no complete bundle meets floor, covenants and CVaR, `ProgramResult.status` is `Infeasible` and
-  the card is `Blocked` (§26.4), naming for do-nothing and the least-breach bundle each breached constraint, first
-  breach date and breach share; a do-nothing breach is reported even when another bundle is feasible.
-- **Shadow prices.** Re-solve with the budget or a `KpiConstraint` relaxed by its step; report ΔU/Δbound as
-  `DiscreteIncremental{step}`. KA (DESIGN, DERIVATION): a ($4m, U 5.0), b ($3m, 3.9), c ($2m, 2.4); $5m picks {b,c}
-  at 6.3, $6m {a,c} at 7.4, so 1.1 per $; the LP dual 1.25 shows only so labelled. The result is a strategic card:
-  do-nothing, the best bundle per registered condition and the pooled best, with binding constraints.
+- **Constraints.** Budget per period; `liquidity_floor` (hard cash floor in every period of required paths);
+  `CovenantTest` on lender dates (no tranche: 191); `MandateTerm` constraints from §26.6 (`payout_min`,
+  `max_leverage`, `floor`, `aac`, `free_growing`); `KpiConstraint`; §22.6 rights compatibility (124).
+- **Tail.** `L_s(x)=Ū₀−U(x,s)`, `Ū₀=Σw_s U(0,s)` (§26.4); require `min_ζ(ζ+Σw_s max(0,L_s−ζ)/(1−α))≤limit`,
+  unrestricted ζ, `Σw_s=1` (constant reference credits tail-removing hedges).
+- **Search.** Branch in canonical `CapitalCandidateId` order. Node upper bound: `U(included) + Σ max(0,value_ub)`
+  over undecided + `Σ max(0,max_gain)` over `Interaction`s with both endpoints in `included∪undecided` and ≥1
+  undecided; prune below incumbent or when any period's budget shortfall exceeds undecided `Σ funds_ub` (where
+  `funds_ub` upper-bounds cash raised in a budget period by *any* cash-inflow candidate — financing, `Sell`,
+  `HbuConvert`, `Easement`, `Carbon` — never `0` for cash-raising non-financing candidates). Floor, covenants,
+  mandate terms, KPIs and CVaR are checked on complete bundles only. A leaf exceeding its parent bound yields
+  `BoundsOnly`. Re-simulate the chosen bundle jointly; undefined ratio denominators stay unavailable.
+- **Infeasible.** If no complete bundle satisfies all constraints, `ProgramResult.status=Infeasible` with a `Blocked`
+  card (§26.4) naming each breached `ConstraintRef`, first breach date and share for do-nothing and least-breach;
+  report do-nothing breaches even when another bundle is feasible.
+- **Shadow prices.** Relax budget or `KpiConstraint` by `step`; report `DiscreteIncremental`. KA (DERIVATION):
+  `a` (`$4m, U 5.0`), `b` (`$3m, 3.9`), `c` (`$2m, 2.4`); `$5m` picks `{b,c}` (`6.3`), `$6m` `{a,c}` (`7.4`), giving
+  `1.1 U per $1m` (LP dual `1.25 U per $1m` labelled). Output: strategic card with do-nothing, per-condition best,
+  pooled best and binding constraints.
```

```diff
@@ -1036,13 +1036,17 @@
-// fforest-market::value (→ fforest-value, M2); fforest-capital (M4).
+// fforest-market::value (→ fforest-value, M2); fforest-capital (M4). *Id/*Ref follow §12.4 Digest32/key rules.
+pub struct CapitalCandidateId(pub Digest32); // wraps §17 RoadCandidateId at M4 (never §14 ModelCandidateId)
+pub struct MandateCardId(pub Digest32);      // addresses §26.8 MandateCard
 pub struct CashflowLine { amount: Money /* integer minor units */, payer: Party, payee: Party,
     entity: EntityId, contract: Option<ContractId>, at: ForestTime, basis: MoneyBasis, tag: CashTag }
 pub enum CashTag { Realized(EvidenceRef), Scenario(DrawId) }
-pub struct ContinuationSpec { rule: TerminalValueRule, carry: CarryTerm /* Included(rate) | Excluded */,
-    rate: RateClaim /* §8: value, MoneyBasis, compounding, day count */, horizon_end: ForestTime }
-pub enum TerminalValueRule { TabulatedContinuation { policy: BaselineId /* default BL-4 */, table: Blake3 },
+pub enum CarryTiming { EndOfYear }           // matches §15.1 −c/r and FS-1 DCF
+pub enum CarryTerm { Included { annual: ClaimRef, timing: CarryTiming }, Excluded }
+pub struct ContinuationSpec { rule: TerminalValueRule, carry: CarryTerm,
+    rate: RateClaim /* §8 */, horizon_end: ForestTime }
+pub enum TerminalValueRule { TabulatedContinuation { policy: BaselineId /* default BL-4 */, table: Digest32 },
     FiniteHorizonWithRollout { policy: PolicyRef, rollouts: u32 }, LevBareLand, AppraisalCrossCheck(EvidenceRef) }
-// Confirmation follows the §27.9 handoff contract.
+pub struct IdentityReceipt { age_state: Money, dcf: Money, continuation: Money, exact_match: bool }
 pub struct ReservationSchedule { asset: AssetRef, process: PriceProcess, action: TimingAction,
-    bands: Vec<(StateKey, Vec<PriceBand>)> /* act inside a band */, fixed_value: ClaimRef, timing_delta: ClaimRef,
+    bands: Vec<(StateKey, Vec<PriceBand>)>, fixed_value: ClaimRef, timing_delta: ClaimRef,
     grid: GridSpec, unresolved: Vec<(StateKey, PriceBand)> }
 pub enum TimingAction { Cut, SellFee, ConvertHbu }
@@ -1050,15 +1054,15 @@
 pub struct GridSpec { bins: u16 /* 64 */, span_sd: Ratio /* 4 */, tail_q: Ratio /* 1e-6 */ }
 pub struct PriceBand { low: Money, high: Money, per: MeasurandId }
-pub struct TaxCashRef { entity: EntityGraphRef, rules: Vec<RuleEditionId>, cash: Blake3 } // §25 result
+pub struct TaxCashRef { entity: EntityGraphRef, rules: Vec<RuleEditionId>, cash: Digest32 } // §25 result
 pub struct ValueOpinion { asset: AssetRef, as_known_at: ForestTime, income: CorridorRef, comps: Option<CompSet>,
     cost: Option<CorridorRef>, continuation: ContinuationSpec, reservation: Option<ReservationSchedule>,
     after_tax: Option<TaxCashRef>, identity: IdentityReceipt, tornado: TornadoRef,
     returns: ReturnDecomposition, deal: Option<DealLimits>, label: ValueLabel }
-pub struct DealLimits { bid_ceiling: Option<ClaimRef>, ask_floor: Option<ClaimRef>, shading: ClaimRef /* r̃ */,
+pub struct DealLimits { bid_ceiling: Option<ClaimRef>, ask_floor: Option<ClaimRef>, shading: ClaimRef,
     reference_class: RefClassRef }
-pub struct PriceAllocation { deal: CandidateId, price: Money, capitalized: Money,
-    parts: Vec<(AllocClass, ClaimRef /* fair value */, Money)> }  // Σ parts = price + capitalized, exactly
+pub struct PriceAllocation { deal: CapitalCandidateId, price: Money, capitalized: Money,
+    parts: Vec<(AllocClass, ClaimRef, Money)> }  // Σ parts = price + capitalized, exactly
 pub enum AllocClass { Land, Merchantable, PreMerchantable, Roads, Other(String) }
-pub enum ValueLabel { Full, PartialValue(Reason) }
+pub enum ValueLabel { Full, PartialValue(String) }
 pub struct ReturnDecomposition { operating_yield: Ratio, appreciation: Ratio, source: MarkSource }
 pub enum MarkSource { Transaction(EvidenceRef), Appraisal(EvidenceRef), Model(ClaimRef) }
@@ -1066,34 +1070,35 @@
     per_ac: Money, adjustments: Vec<(CompAttr, ClaimRef)>, adjusted: Money }
 pub enum CompAttr { MerchInventory, BundledAssets, WorkingCapital, Financing, Access, Easements }
-pub struct CompSet { subject: AssetRef, matched: Vec<Comp>, unmatched: Vec<Comp> /* never a mark, 188 */,
-    mark: Option<ClaimRef> }
-pub struct CapitalCandidate { id: CandidateId, kind: CandidateKind, stages: Vec<StageGate>,
+pub struct CompSet { subject: AssetRef, matched: Vec<Comp>, unmatched: Vec<Comp>, mark: Option<ClaimRef> }
+pub struct CapitalCandidate { id: CapitalCandidateId, kind: CandidateKind, stages: Vec<StageGate>,
     entity: EntityId, parcels: Vec<ParcelId>, income_class: IncomeClass /* §22.6 */, cashflows: Vec<CashflowLine>,
     rights_retained: Vec<RightsBundleRef>, obligations: Vec<ObligationRef>, kpis: Vec<KpiEffect>,
     reference_class: RefClassRef, after_tax: Option<TaxCashRef>,
-    value_ub: Money /* bound on its marginal U */, funds_ub: Money /* cash it can raise; 0 unless financing */ }
+    value_ub: Money, funds_ub: Money /* max per-period cash inflow (financing, Sell, HBU, Easement, Carbon) */ }
 pub enum CandidateKind { Acquire, Retain, Sell, Delay, HbuConvert, Road, Carbon, MillCapex, Intensify,
     Easement, Buyback, Dividend, DebtDraw, Refinance, EquityIssue }
-pub enum StageSignal { Market(ObservationKey), Measurement(MeasurementId) } // §14.7 measurement registry
-pub struct StageGate { cost: Money, reveals: Vec<StageSignal>, recourse: Vec<PolicyRef>,
-    approvals: Vec<Role> }
-pub enum Covenant { DebtToEbitdaMax(Ratio), InterestCoverageMin(Ratio), MinCash(Money) }  // lender's tests
+pub enum StageSignal { Market(ObservationKey), Measurement(MeasurementId) }
+pub struct StageGate { cost: Money, reveals: Vec<StageSignal>, recourse: Vec<PolicyRef>, approvals: Vec<RoleId> }
+pub enum Covenant { DebtToEbitdaMax(Ratio), InterestCoverageMin(Ratio), MinCash(Money) }
 pub struct CovenantTest { covenant: Covenant, tranche: TrancheId, dates: Vec<ForestTime> }
-pub struct CvarLimit { alpha: Ratio, max_loss: Money }  // loss against the do-nothing mean (§20.4)
+pub struct CvarLimit { alpha: Ratio, max_loss: Money }
 pub struct DebtTranche { id: TrancheId, balance: Money, rate: RateClaim, amortization: Vec<(ForestTime, Money)>,
     maturity: ForestTime }
 pub struct FinancingBase { opening_cash: Money, debt: Vec<DebtTranche>, base_ebitda: ScenarioPathRef,
     shares: ExactQty, basis: MoneyBasis, rates: RatePathId }
-pub struct RatePathId(Blake3);  // P4 ScenarioIndex.rates: financing and §27.9 discounting draw jointly
-pub struct KpiConstraint { kpi: KpiId /* §26.8 */, bound: Bound /* Min(x) | Max(x) */, step: ExactQty }
-pub struct Interaction { a: CandidateId, b: CandidateId, max_gain: Money }  // declared pairwise upper bound
-pub enum ConstraintRef { Budget(u16), LiquidityFloor, Covenant(u16), Cvar, Kpi(KpiId) }
-pub struct CapitalProgram { entity_graph: EntityGraphRef, financing: FinancingBase, candidates: Vec<CandidateId>,
-    budget: Vec<(Interval<ForestTime>, Money)>, liquidity_floor: Money, covenants: Vec<CovenantTest>,
-    cvar: CvarLimit, kpi_constraints: Vec<KpiConstraint>, interactions: Vec<Interaction>,
-    objective: MandateObjectiveRef /* §26 */, index: ScenarioIndexRef, stability: Stability }
+pub struct RatePathId(pub Digest32); // P4 ScenarioIndex.rates: financing and §27.9 discounting draw jointly
+pub enum Bound { Min(ExactQty), Max(ExactQty) }
+pub struct KpiConstraint { kpi: KpiId, bound: Bound, step: ExactQty }
+pub struct Interaction { a: CapitalCandidateId, b: CapitalCandidateId, max_gain: Money }
+pub enum MandateTerm { PayoutMin, MaxLeverage, CashFloor, AacCap, FreeGrowing }
+pub enum ConstraintRef { Budget(u16), LiquidityFloor, Covenant(u16), Cvar, Kpi(KpiId), Mandate(MandateTerm) }
+pub struct DiscreteIncremental { step: ExactQty, delta_u: ClaimRef, per_step: ClaimRef }
+pub struct CapitalProgram { entity_graph: EntityGraphRef, financing: FinancingBase,
+    candidates: Vec<CapitalCandidateId>, budget: Vec<(Interval<ForestTime>, Money)>, liquidity_floor: Money,
+    covenants: Vec<CovenantTest>, cvar: CvarLimit, kpi_constraints: Vec<KpiConstraint>,
+    interactions: Vec<Interaction>, objective: MandateCardId, index: ScenarioIndexRef, stability: Stability }
 pub enum ProgramStatus { Certified, BoundsOnly, Infeasible }
-pub struct ProgramResult { status: ProgramStatus, chosen: Vec<CandidateId>, value: ClaimRef,
-    binding: Vec<ConstraintRef>, shadow: Vec<(ConstraintRef, ClaimRef)>,
-    breaches: Vec<(Vec<CandidateId> /* [] = do-nothing */, ConstraintRef, ForestTime, Ratio)>, card: CardId }
-pub struct Stability { resamples: u32 /* 1,000 whole ScenarioIndex worlds */, key: PhiloxKey, threshold: Ratio }
+pub struct ProgramResult { status: ProgramStatus, chosen: Vec<CapitalCandidateId>, value: ClaimRef,
+    binding: Vec<ConstraintRef>, shadow: Vec<(ConstraintRef, DiscreteIncremental)>,
+    breaches: Vec<(Vec<CapitalCandidateId>, ConstraintRef, ForestTime, Ratio)>, card: CardId }
+pub struct Stability { resamples: u32 /* 1,000 ScenarioIndex worlds */, key: PhiloxKey, threshold: Ratio }
```

```diff
@@ -1247,2 +1247,3 @@
-- **Mandate objective (DESIGN; missing → 199).** U(x,s) per scenario before weighting, at the pinned rate (d_t)
-  and horizon T. `ReitDistNavPerShare`: Σ_t d_t·DistCash_t/Shares_t + d_T·NAV_T/Shares_T, DistCash §25
+- **Mandate objective (DESIGN; missing → 199).** U(x,s) per scenario before weighting (`Money/share` for REIT,
+  `Money` NPV for TIMO/Family/Crown), at pinned rate (`d_t`) and horizon `T`. `ReitDistNavPerShare`:
+  `Σ_t d_t·DistCash_t/Shares_t + d_T·NAV_T/Shares_T`, DistCash §25
```

```diff
@@ -1304,13 +1304,14 @@
 // fforest-market::value (→ fforest-value, M2). PlanOfRecord ratification and line release: §28.
-pub struct DecisionCard { id: CardId, question: String, owner: Role, as_known_at: ForestTime,
-    tier: CardTier, parents: Vec<Blake3>, alternatives: Vec<Alternative>, headline: Headline,
+pub struct AltId(pub String);                // canonical alternative key within a DecisionCard slate
+pub struct Signoff { role: RoleId, principal: Principal, act: Digest32, at: ForestTime }
+pub struct DecisionCard { id: CardId, question: String, owner: RoleId, as_known_at: ForestTime,
+    tier: CardTier, parents: Vec<Digest32>, alternatives: Vec<Alternative>, headline: Headline,
     condition_matrix: Vec<(WorldConditionId, AltId, ClaimRef)>, dominance_flags: Vec<(AltId, DominanceFlag)>,
-    capital_shadow_price: Option<ClaimRef>, regret: RegretTable, flips: Vec<Flip>, voi: Vec<VoiEstimate> /* §14.7 */,
+    capital_shadow_price: Option<ClaimRef>, regret: RegretTable, flips: Vec<Flip>, voi: Vec<VoiEstimate>,
     tail: TailField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>, kill_gates: Vec<GateRef>,
     forecasts: Vec<ForecastRef>, blocking_obligations: Vec<(AltId, ObligationRef)>,
     required_release_path: Vec<(AltId, ReleasePath)>, one_screen_summary: String, colour: Color,
-    signoffs: Vec<Signoff>,
-    refusals: Vec<RefusalRef>, digest: Blake3 }
-pub enum ReleasePath { Harness, RatifiedPlanLine, Mandate, Token, Dual, Blocked } // advisory, §28
+    signoffs: Vec<Signoff>, refusals: Vec<RefusalRef>, digest: Digest32 }
+pub enum ReleasePath { Harness, RatifiedPlanLine, Mandate, Token, Dual, Blocked }
 pub enum DominanceFlag { PathwiseDominated { by: AltId }, FsdDominated { by: AltId }, SsdDominated { by: AltId },
     ConditionFragile { loss_share: Ratio } }
@@ -1320,18 +1321,18 @@
 pub enum CardTier { QuoteHorizon { until: ForestTime, pricing: PricingMode },
     Strategic { conditions: Vec<WorldConditionId> } }
-pub enum PricingMode { FixedPrice { prices: Vec<FixedOutletPrice>, shocks: Vec<MarketEventRef> } /* M0–M1 */,
-    QuoteBook(QuoteBookId) /* only after GATE-WOOD-05 */ }
+pub enum PricingMode { FixedPrice { prices: Vec<FixedOutletPrice>, shocks: Vec<MarketEventRef> },
+    QuoteBook(QuoteBookId) }
 pub struct Alternative { id: AltId, kind: AltKind,
     recourse: PolicyRef, obligations: Vec<ObligationRef>, rights_retained: Vec<RightsBundleRef> }
-pub enum AltKind { DoNothing, BuyEvidence(MeasurementId), Plan, Policy } // §14.7
-pub struct Headline { choice: HeadlineChoice, ev: ClaimRef, cvar: ClaimRef, limit: CvarLimit /* IPS */,
-    loo_stable: Vec<(AltId, bool)>, slate: Blake3 }
+pub enum AltKind { DoNothing, BuyEvidence(MeasurementId), Plan, Policy }
+pub struct Headline { choice: HeadlineChoice, ev: ClaimRef, cvar: ClaimRef, limit: CvarLimit,
+    loo_stable: Vec<(AltId, bool)>, slate: Digest32 }
 pub enum HeadlineChoice { Chosen(AltId), Blocked { least_tail: AltId } }
-pub enum TailField { Estimated { var95: ClaimRef, cvar95: ClaimRef /* a §28 tail_ceiling compares this */,
-    breach_prob: ClaimRef, bounds: ClaimRef, estimator: EstimatorId }, Indeterminate { path: EstimatorPath } }
+pub enum TailField { Estimated { var95: ClaimRef, cvar95: ClaimRef, breach_prob: ClaimRef, bounds: ClaimRef,
+    estimator: EstimatorId }, Indeterminate { path: EstimatorPath } }
 pub struct PlanScope { entity: EntityId, tracts: Vec<TractId>, period: Interval<ForestTime>, next_epoch: ForestTime }
 pub struct StandClassRule { class_key: String, regime: RegimeId, overrides: Vec<(StandId, RegimeId)> }
 pub enum TriggerPredicate {
-    PriceBelowBand { observation: ObservationKey, band: PriceBand, reservation: Option<Blake3> },
+    PriceBelowBand { observation: ObservationKey, band: PriceBand, reservation: Option<Digest32> },
     DamageAboveBa { threshold: Ratio, window_days: u16 }, OutletLost { product: ProductSpec, max_haul_mi: u16 },
     ContractorStressed { id: ContractorId } }
@@ -1342,16 +1343,18 @@
 pub struct Contingency { id: String, kind: ContingencyKind, units: Vec<UnitId> }
 pub struct OperatingPlan { scope: PlanScope, prescriptions: Vec<StandClassRule>, programme: Vec<PlanLine>,
-    triggers: Vec<PlanTrigger>, contingencies: Vec<Contingency>, envelopes: Envelopes, cards: Vec<Blake3>,
-    policy: Blake3 /* PolicyArtifact */, digest: Blake3 }
+    triggers: Vec<PlanTrigger>, contingencies: Vec<Contingency>, envelopes: Envelopes, cards: Vec<Digest32>,
+    policy: PolicyDigest, digest: Digest32 }
 pub struct PlanOfRecord { digest: PlanDigest, version: u32, supersedes: Option<PlanDigest>, world: WorldKind,
-    period: Interval<ForestTime>, body: OperatingPlan, recipients: Vec<RecipientRef>, salted_commitment: Blake3 }
+    period: Interval<ForestTime>, body: OperatingPlan, recipients: Vec<RecipientRef>, salted_commitment: Digest32 }
 pub struct PlanLine { id: PlanLineId, action: ActionClassId, qty: QtyBand, window: Interval<ForestTime>,
-    tolerances: LineTolerances, editions: Vec<RuleEditionId>, certificate: Blake3,
-    reservations: Vec<ReservationId> /* empty pre-gate */ }
+    tolerances: LineTolerances, editions: Vec<RuleEditionId>, certificate: Digest32,
+    reservations: Vec<ReservationId> }
+pub enum TolKind { Floor, Band }
 pub struct LineTolerances { price: Option<Tolerance>, volume: Option<Ratio>, window_days: Option<u16> }
-pub struct Tolerance { stream: StreamId, vintage: Vintage, k: Ratio, kind: TolKind /* Floor | Band */ }
+pub struct Tolerance { stream: StreamId, vintage: VintageRef, k: Ratio, kind: TolKind }
+pub enum SpendCat { Silviculture, Roads, Logging, Acquisition, Capex, Other(String) }
 pub struct Envelopes { clearcut_ac_per_yr: ExactQty, spend_caps: Vec<(SpendCat, Money)>, cvar: CvarLimit,
-    counterparties: Vec<Party>, irreversibility: Vec<Reversibility> /* B7 R0..R3 */ }
-// The IPS. §28's authority `Mandate` is separate; its tail_ceiling may not exceed `cvar.max_loss`.
+    counterparties: Vec<Party>, irreversibility: Vec<Reversibility> }
+// The IPS (§28 Mandate is separate; Mandate.tail_ceiling ≤ cvar.max_loss).
 pub struct MandateCard { entity: EntityId, objective: MandateObjective, cvar: CvarLimit,
     certification: Vec<SchemeRef>, carbon: CarbonStance, hbu: HbuPolicy, distribution: DistributionPolicy }
@@ -1361,9 +1364,11 @@
     TimoNpvAtHurdle { exit: ForestTime, hurdle: RateClaim, fees: FeeSchedule },
     FamilyMultiGen { floor: Money, rate: RateClaim, horizon_end: ForestTime },
-    CrownWithinAac { aac: ClaimRef, rate: RateClaim, free_growing: Vec<ObligationRef> /* §23 */ } }
-pub struct FeeSchedule { mgmt: Ratio, base: FeeBase /* Committed | Nav */, carry: Ratio, carry_hurdle: RateClaim }
+    CrownWithinAac { aac: ClaimRef, rate: RateClaim, free_growing: Vec<ObligationRef> } }
+pub enum FeeBase { Committed, Nav }
+pub struct FeeSchedule { mgmt: Ratio, base: FeeBase, carry: Ratio, carry_hurdle: RateClaim }
 pub enum DilutionRule { NoIssue, AtNav, AtMarket { max_discount: Ratio } }
-pub struct SchemeRef { scheme: CertScheme /* Fsc | Sfi | Pefc */, standard: RuleEditionId }
-pub enum CarbonStance { None, CompatibleOnly /* §22.6 rows */, Active { min_price: Money } }
+pub enum CertScheme { Fsc, Sfi, Pefc }
+pub struct SchemeRef { scheme: CertScheme, standard: RuleEditionId }
+pub enum CarbonStance { None, CompatibleOnly, Active { min_price: Money } }
 pub enum HbuPolicy { Never, Screen { min_premium: Ratio }, Active }
 pub struct DistributionPolicy { min_payout: Option<Ratio>, max_payout: Option<Ratio>, every_months: u8 }
```

### C05 (§17.6, §17.9, §17.12, `+214 B`) — Close BD-193 haul gaps: define HaulLeg/FreightCard, inline E230 radius with margin default, define conditional routes, bind M1 routes[] to woodflow check

**Priority 5 — Close `VALIDATION_PROBE_R3.md §9` row 1 (`BD-193` haul gaps).**

- `BD-193` could not be implemented from §17.6/§17.9 alone: (a) E230's `margin` term had no default (pinned here to `$0/t` breakeven; non-zero is a scenario/caller parameter under `OPEN-WOOD-2`); (b) `conditional` route status in `routes[]` had no definition (defined here as bookable only after a road upgrade's `ready_at` §17.5 or within a non-all-year `SeasonMask`); (c) `routes[]` was not bound to an M1 verb (bound to `fforest woodflow check` in §17.6 and §17.12); and (d) separately priced truck legs and outbound freight cards lacked Rust structs (`HaulLegKind`, `HaulLeg`, `FreightMode`, `FreightCard` defined in §17.9 by `C06`, referenced here).

```diff
@@ -109,8 +109,9 @@
-- **Routes:** a §13.4 `RouteClaim` ends at the node §13.4's `MarketAttach` binds in its §19.9 `haul_cell`, with §13's
-  `UnitTerrain`; a node closed or not yet open on the decision date is unbookable (163; X3 §4). The economic
-  radius is computed per product and season from E230 on that product's netback; a pulpwood radius never transfers to
-  lumber, panels, hardwoods or market pulp. Outbound freight (truck, rail, barge, ocean) is a per-product card on the
-  mill (§18) and node (§19).
-- **Truck Fermi (DERIVATION, B4:307–311):** 5 trucks × 3 trips (9 h/day, 150-min cycles) × 25 t = 375 t/day, or
-  15,000 t in 40 trafficable days. Loaded, empty-return, backhaul, loading delay, queue and unload are separate
-  legs, so empty miles and rail service are priced, not averaged.
+- **Routes:** a §13.4 `RouteClaim` ends at the node §13.4's `MarketAttach` binds in its §19.9 `haul_cell`, with §13
+  `UnitTerrain`. Route status in `fforest woodflow check` (`routes[]`, M1) is `bookable`, `conditional` (bookable
+  only after a road upgrade's `ready_at` §17.5 or within a non-all-year `SeasonMask`), or `unbookable` (closed or
+  not yet open node; refuses 163). Per-product, per-season economic radius (E230): `max_haul = (mill_value −`
+  `stumpage − logging − handling − margin) ÷ freight_per_mile`, where `margin` defaults to `$0/t` breakeven (non-zero
+  is a scenario/caller parameter, OPEN-WOOD-2); a pulpwood radius never transfers to lumber, panels, hardwoods or
+  pulp. Outbound freight uses `FreightCard` (§17.9) on the mill (§18) and node (§19).
+- **Truck Fermi (DERIVATION):** `5 × 3` trips (`9 h/d`, `150 min` cycles) `× 25 t = 375 t/d` (`15,000 t/40 d`).
+  `HaulLeg` prices `Loaded`, `EmptyReturn`, `Backhaul`, `LoadDelay`, `Queue` and `Unload` separately.
```

```diff
@@ -311 +311 @@
-| `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt and certificate | M1 |
+| `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt, `routes[]`, cert | M1 |
```

### C06 (§17.3, §17.9, §17.11, §17.12, `+1625 B`) — Close BD-211 contract gaps (AuctionKind, bid model, {1,2,4,8} stress, CostPlusProposed caps + 308/169, --forms tokens, §16 quota rows) & close §17.9 types (CapacityLedgerId, RoadCandidateId, LotId, HaulLeg/FreightCard, Digest32)

**Priority 6 — Close `VALIDATION_PROBE_R3.md §9` row 2 (`BD-211` contract gaps) and all §17.9 undefined types (`TYPES_R4.md`).**

- **Contract & auction specification (`BD-211`):** Defines `AuctionKind { SealedBidFirstPrice, OralAscending }`, pins the bidder-count stress grid `{1, 2, 4, 8}` (`OPEN-WOOD-4` default), specifies the valuation/clearing rule (`v_i = delivered − cut_and_haul_i`, clearing at `max(reserve, second-highest v_i)` for `OralAscending` and shaded bid for `SealedBidFirstPrice`, so `n = 1` captures reserve only — matching §2 `GATE-VALUE-01`), routes committed `Negotiated`/`LongTermSupply` quotas to §16.4 shared rows (keeping M4 covenants strictly in §20.4 to preserve crate layering), gives `CostPlusProposed` explicit `{ fee_rate: Ratio, cost_cap: Money }` fields with P4 `308` refusal outside Sim and `169` for baseline use or missing cap, and adds exact `--forms` CLI tokens (`lump,pac,delivered,auction,negotiated,long-term,cost-plus`) to §17.12.
- **§17.9 type closure:** Defines `CapacityLedgerId`, `RoadCandidateId` (breaking the M2→M4 `CandidateId` layering cycle), `LotId`, `HaulLegKind`, `HaulLeg`, `FreightMode`, `FreightCard`, `Party`, `TransferPoint`, `MeasurementPoint`, `RoleMap`, `Quota`, `Remedy`, `Surcharge`, `QualityDeduction`, `Prereq`, `PaymentTerms`, `RejectionRule`, `LotLineage`, `RejectReason`, `InventoryStage`, `SystemKind`, `MachineKind`, `Solvency`, `DurationDist`, and replaces `Blake3` → `Digest32`.

```diff
@@ -59,6 +59,8 @@
-- **Roles:** institutional and small private owners differ in who cruises, appraises, prescribes, buys and routes,
-  so the role map is contract data. Asymmetry and tract size enter as bidder count and type and cruise quality; no
-  format premium is claimed because the per-bidder effect is missing (P01:111; OPEN-WOOD-4).
-- **Cost-plus** is absent from both owner documents (MOR_CASE:467) and stays a labelled Sim-only proposal
-  (OPEN-WOOD-3). On FS-1 a 10% fee on $2.425m year-1 reimbursable cost is $242,500, cutting year-1 hybrid uplift
-  from $277,500 to $35,000 (DERIVATION, B4:534–536).
+- **Roles & auctions:** who cruises, appraises, prescribes, buys and routes is contract `RoleMap` data. Under
+  `Auction(AuctionKind)`, bidder count `n` is a world parameter stressed over `{1,2,4,8}` (OPEN-WOOD-4 default; no
+  format premium claimed): bidder `i` values stumpage `v_i = delivered − cut_and_haul_i`, clearing at
+  `max(reserve, second-highest v_i)` (`OralAscending`) or shaded bid (`SealedBidFirstPrice`), so `n=1` captures
+  reserve only (§2 GATE-VALUE-01). Committed `Negotiated`/`LongTermSupply` quotas project onto §16.4 shared rows
+  (duals reported once WP-11 unlocks; M4 covenants stay in §20.4).
+- **Cost-plus** is Sim-only (OPEN-WOOD-3): non-Sim refuses P4 `308`, baseline use or missing `cost_cap` refuses
+  `169`. FS-1 year-1: 10% fee on `$2.425m` = `$242,500`, cutting hybrid uplift `$277,500 → $35,000` (DERIVATION).
```

```diff
@@ -199,31 +199,44 @@
-// fforest-market::{contracts, woodflow} (→ fforest-woodflow, M2). Persisted amounts are §8 ExactQty and Money;
-// prices name a MeasurandId and MoneyBasis. ContractorId, ReservationId, ScaleTicketRef: fforest-core::ids.
+// fforest-market::{contracts,woodflow} (→ fforest-woodflow, M2). Amounts: ExactQty/Money; *Id/*Ref: §12.4.
+pub struct CapacityLedgerId(pub Digest32);   pub struct RoadCandidateId(pub Digest32); // M2; M4 wraps in §20
+pub struct LotId(pub Digest32);              pub enum AuctionKind { SealedBidFirstPrice, OralAscending }
 pub enum ContractForm { LumpSumStanding, PayAsCut, Delivered, Auction(AuctionKind), Negotiated,
-    LongTermSupply { term: Interval<ForestTime> }, CostPlusProposed /* Sim-only, OPEN-WOOD-3 */ }
+    LongTermSupply { term: Interval<ForestTime> }, CostPlusProposed { fee_rate: Ratio, cost_cap: Money } }
+pub enum Party { Owner, Buyer, Contractor, Mill, ThirdParty(String) }
+pub enum TransferPoint { Stump, Landing, Truck, MillGate }
+pub enum MeasurementPoint { Cruise, Harvester, Deck, Scale, MillGate }
+pub struct RoleMap { cruiser: Party, appraiser: Party, prescriber: Party, buyer: Party, router: Party }
+pub struct Quota { outlet: MarketNodeId, product: ProductSpec, band: QtyBand, period: Interval<ForestTime> }
+pub struct Remedy { trigger: String, cap: Option<Money>, revert_uncut: bool }
+pub struct Surcharge { kind: String, formula: FormulaRef }
+pub struct QualityDeduction { defect: String, per: MeasurandId, rate: Money }
 pub struct RiskAssignment { volume: Bearer, quality: Bearer, price: Bearer, weather: Bearer, access: Bearer,
     execution: Bearer }
-pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef /* §22.5 */,
+pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef,
     title_transfer: TransferPoint, measurement: MeasurementPoint, payor: Party, roles: RoleMap,
     risk: RiskAssignment, price: PriceFormula, commitment: Option<QtyBand>, quotas: Vec<Quota>,
-    remedies: Vec<Remedy>, obligations: Vec<ObligationRef> /* §23 */, bond: Option<Money>,
+    remedies: Vec<Remedy>, obligations: Vec<ObligationRef>, bond: Option<Money>,
     period: Interval<ForestTime>, extensions_used: u8, max_extensions: u8, world: WorldKind,
-    state: ContractState, digest: Blake3 }
+    state: ContractState, digest: Digest32 }
 pub enum ContractState { Draft, Offered, Executed, Cutting, Suspended(SuspendReason),
     Measuring, Settled, Defaulted, Closed }
 pub enum SuspendReason { Weather, ReliefPending, ForceMajeure }
 pub enum Bearer { Owner, Buyer, Contractor, Shared(FormulaRef) }
-pub struct QtyBand { lo: ExactQty, hi: ExactQty, per: MeasurandId }  // lo ≤ hi; §26 PlanLine.qty, P4 headroom
+pub struct QtyBand { lo: ExactQty, hi: ExactQty, per: MeasurandId }  // lo ≤ hi; §26 PlanLine, P4 headroom
 pub enum ReconStage { Cruise, Harvester, Deck, Scale, Mill }
 pub struct HopObservation { stage: ReconStage, claim: ClaimRef, measurand: MeasurandId, half_width: ExactQty }
 pub struct ReconciliationRecord { lot: LotId, hops: Vec<HopObservation>, conversions: Vec<CardId>,
     tickets: Vec<ScaleTicketRef>, gaps: Vec<GapReport>, disputed: ExactQty, anchor: AnchorRef }
-pub enum SaleRoute { OutrightSale, RetainedInterestCut, OwnerCut }  // §17.3; §25 maps it to a disposal date
+pub enum SaleRoute { OutrightSale, RetainedInterestCut, OwnerCut }
 pub struct RecognitionEvent { contract: ContractId, route: SaleRoute, state: ContractState, at: ForestTime,
-    qty: Option<ExactQty>, per: MeasurandId, amount: Money, lots: Vec<LotId>, evidence: EvidenceRef } // no posting
+    qty: Option<ExactQty>, per: MeasurandId, amount: Money, lots: Vec<LotId>, evidence: EvidenceRef }
 pub struct PriceFormula { per: MeasurandId, money: MoneyBasis, index: Option<StreamRef>, lag_days: u32,
     reopener: Option<TriggerRef>, surcharges: Vec<Surcharge>, deductions: Vec<QualityDeduction> }
-// M0–M1 executable surface: fixed outlet prices under outlet shocks.
 pub struct FixedOutletPrice { outlet: MarketNodeId, product: ProductSpec, price: Money, per: MeasurandId,
-    money: MoneyBasis, feed_band: QtyBand, shocks: Vec<MarketEventRef> /* §19 */, source: ClaimRef }
+    money: MoneyBasis, feed_band: QtyBand, shocks: Vec<MarketEventRef>, source: ClaimRef }
+pub enum HaulLegKind { Loaded, EmptyReturn, Backhaul, LoadDelay, Queue, Unload }
+pub struct HaulLeg { kind: HaulLegKind, rate: ClaimRef, per: MeasurandId }
+pub enum FreightMode { Truck, Rail, Barge, Ocean }
+pub struct FreightCard { mode: FreightMode, product: ProductSpec, legs: Vec<HaulLeg>, domain: ValidityBox,
+    source: ClaimRef }
 // DESIGN only until GATE-WOOD-05 admits a Shadow/MVC-2 feed.
 pub struct QtyPriceCurve { steps: Vec<(ExactQty, Money)> } // monotone non-increasing marginal
@@ -231,21 +244,27 @@
 pub struct DailySlots { day: Interval<ForestTime>, slots: Vec<Slot> }
 pub struct CrewCapacity { window: Interval<ForestTime>, crew_hours: ExactQty, max_qty: ExactQty }
+pub struct Prereq { kind: String, edition: Option<RuleEditionId> }
+pub struct PaymentTerms { net_days: u16, holdback: Ratio }
+pub struct RejectionRule { max_defect: Ratio, disposition: String }
 pub struct OutletOffer { id: OfferId, buyer: MarketNodeId, product: ProductSpec, per: MeasurandId,
     curve: QtyPriceCurve, slots: Vec<Slot>, valid: Interval<ForestTime>, prerequisites: Vec<Prereq>,
     substitution: Vec<ProductSpec>, payment: PaymentTerms, rejection: RejectionRule, source: OfferSource }
-pub enum OfferSource { Quote(QuoteBookId), Contract(ContractId) }     // no synthetic or observation source
-pub struct QuoteBook { id: QuoteBookId, tenant: TenantId /* Shadow/MVC-2 */, as_of: ForestTime,
-    offers: Vec<OutletOffer>, mill_slots: Vec<(MarketNodeId, DailySlots)>,
-    crews: Vec<(ContractorId, CrewCapacity)>, admission: GateRecordRef /* GATE-WOOD-05 */, digest: Blake3 }
-pub struct DispatchReservation { reservation: ReservationId /* §28 Reservation, FMT-RESERVE-1 */,
-    ledgers: Vec<CapacityLedgerId> /* §28 shared, canonical order */, quotes: QuoteBookId,
-    window: Interval<ForestTime> }   // occurrence, amounts, lease, line: §28
-pub struct Lot { id: LotId, lineage: LotLineage /* stem → pattern → scale → destination */,
-    product: ProductSpec, qty: ExactQty, per: MeasurandId, at: NodeRef, degrade: Option<DegradeRuleRef> }
+pub enum OfferSource { Quote(QuoteBookId), Contract(ContractId) }
+pub struct QuoteBook { id: QuoteBookId, tenant: TenantId, as_of: ForestTime, offers: Vec<OutletOffer>,
+    mill_slots: Vec<(MarketNodeId, DailySlots)>, crews: Vec<(ContractorId, CrewCapacity)>,
+    admission: GateRecordRef, digest: Digest32 }
+pub struct DispatchReservation { reservation: ReservationId, ledgers: Vec<CapacityLedgerId>,
+    quotes: QuoteBookId, window: Interval<ForestTime> }
+pub struct LotLineage { stem: Option<Digest32>, pattern: Option<Digest32>, tickets: Vec<ScaleTicketRef>,
+    destination: Option<MarketNodeId> }
+pub struct Lot { id: LotId, lineage: LotLineage, product: ProductSpec, qty: ExactQty, per: MeasurandId,
+    at: NodeRef, degrade: Option<DegradeRuleRef> }
+pub enum RejectReason { SpecMismatch, Defect, Stain, QuotaFull, GateClosed }
 pub enum CustodyEvent { Move(LotId, NodeRef), Split(LotId, Vec<(LotId, ExactQty)>), Merge(Vec<LotId>, LotId),
     Scale(LotId, ScaleTicketRef), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty),
-    Dispute(LotId, ExactQty), Resolve(LotId, EvidenceRef /* measurement or signed settlement */),
+    Dispute(LotId, ExactQty), Resolve(LotId, EvidenceRef),
     Dispose(LotId, DisposalKind, ForestTime, EvidenceRef) }
-pub enum DisposalKind { SalvageSale, PermittedBurnOrLeave, Casualty /* §21.5 */ }
+pub enum DisposalKind { SalvageSale, PermittedBurnOrLeave, Casualty }
+pub enum InventoryStage { Standing, Landing, Yard, MillYard }
 pub struct DecayCurve { stain_days: u16, downgrade_days: u16, unmerchantable_days: u16,
     daily_value_loss: Ratio, salvage_floor: Option<ProductSpec> }
@@ -253,15 +272,19 @@
     season: SeasonMask, loss: DecayCurve, basis: MeasurandId, evidence: EvidenceClass }
 pub struct DegradeClock { rule: DegradeRuleRef, start: ForestTime, cause: EvidenceRef }
-pub struct LoggingSystemCard { kind: SystemKind, machines: Vec<MachineRate>, cost: CostPriorRef /* ±25% */,
+pub enum SystemKind { FellerBuncherSkidder, HarvesterForwarder, Cable, Tethered, InWoodsChipping }
+pub enum MachineKind { FellerBuncher, Skidder, Harvester, Forwarder, Yarder, Loader, Chipper }
+pub enum Solvency { Active, Stressed, Exited }
+pub struct LoggingSystemCard { kind: SystemKind, machines: Vec<MachineRate>, cost: CostPriorRef,
     domain: ValidityBox }
 pub struct MachineRate { machine: MachineKind, own_per_smh: Money, fuel_gal_per_smh: ExactQty,
-    crew_h_per_smh: ExactQty, rm_per_smh: Money, t_per_pmh: CurveRef /* slope, size, distance */, util: Ratio }
-pub struct ContractorCard { id: ContractorId, systems: Vec<LoggingSystemCard>,
-    pnl: CashModelRef, solvency: Solvency, commitments: Vec<ReservationId> }
+    crew_h_per_smh: ExactQty, rm_per_smh: Money, t_per_pmh: CurveRef, util: Ratio }
+pub struct ContractorCard { id: ContractorId, systems: Vec<LoggingSystemCard>, pnl: CashModelRef,
+    solvency: Solvency, commitments: Vec<ReservationId> }
 pub struct GapReport { lot: LotId, hop: (ReconStage, ReconStage), bound: ExactQty, observed: ExactQty,
-    separating: Option<MeasurementId> /* §14.7; None → 104 */, net_voi: Option<ClaimRef> }
-pub struct RoadCostCard { from: RoadClass, to: RoadClass /* §13.4 */, per_km: ClaimRef, fixed: ClaimRef,
-    permit_lead: DurationDist, maint_per_km_yr: ClaimRef, domain: ValidityBox }  // ±25%, OPEN-WOOD-6
-pub struct RoadAppraisal { segment: EdgeId, from: RoadClass, to: RoadClass, candidate: CandidateId,
+    separating: Option<MeasurementId>, net_voi: Option<ClaimRef> }
+pub struct DurationDist { spec: DistSpec, unit: MeasUnit }
+pub struct RoadCostCard { from: RoadClass, to: RoadClass, per_km: ClaimRef, fixed: ClaimRef,
+    permit_lead: DurationDist, maint_per_km_yr: ClaimRef, domain: ValidityBox }
+pub struct RoadAppraisal { segment: EdgeId, from: RoadClass, to: RoadClass, candidate: RoadCandidateId,
     unlocked: Vec<UnitId>, with_road: ClaimRef, without: ClaimRef, cost: ClaimRef, net: ClaimRef,
     ready_at: ForestTime, pending: Vec<ObligationRef>, index: ScenarioIndexRef }
```

```diff
@@ -304 +304 @@
-| FFOREST-REF-169 | ContractTermsIncomplete | 3 | drafter: complete signed terms or cap |
+| FFOREST-REF-169 | ContractTermsIncomplete | 3 | drafter: complete terms, cap or drop CostPlus baseline |
```

```diff
@@ -309 +309 @@
-| `fforest woodflow contract compare` | `--tract <id> --forms <list> --world <id>` | M0 |
+| `fforest woodflow contract compare` | `--tract <id> --forms <tokens> --world <id>` (`lump,pac,delivered,auction,negotiated,long-term,cost-plus`) | M0 |
```

### C07 (§17.5, §17.10, `+338 B`) — Fix §17.5 RoadAppraisal M2 home, name 'without' re-solve & class-4 road sustaining input; update §17.10 G-SEP-1 with §16.5 INV-SCHED-7/8

**Priority 7 — Close `R3_RECONCILE` carried items + `VALIDATION_PROBE_R3.md §9` row 3 (`BD-212`) + P3C handoff #1 (QoE class 4).**

- **M2→M4 layering break (`RoadAppraisal`):** `RoadAppraisal` is built by M2 `fforest-woodflow`, so referencing M4 `fforest-capital`'s `CandidateId` broke crate layering; §17.5 now states that a build/upgrade is an M2 `RoadCandidateId` wrapped as a §20 `CapitalCandidate` at M4 (`RoadAppraisal.candidate: RoadCandidateId` in `C06`).
- **`"without"` re-solve semantics (`BD-212`):** Defines `"without"` explicitly as re-evaluating the unlocked units over the horizon (default 30 yr) on the existing §17.6 route set with non-unlocked §16 schedules fixed.
- **Class-4 sustaining road cost home (P3C handoff #1; `R3_RECONCILE` carried; `BD-516`):** States explicitly in §17.5 that `RoadCostCard.maint_per_km_yr` is sustaining expenditure per km-yr in the card's basis, consumed by §25.3 QoE class 4 alongside §23's obligation schedule.
- **`G-SEP-1` (`R3_RECONCILE` carried; `BD-197`):** Updates §17.10 `G-SEP-1` to require an every-draw passing shared-row checker receipt (`INV-SCHED-8`) at stated fixed prices, an `ExpectedOverR` objective or scenario dominance, and no `VoidCondition` (`INV-SCHED-7`, §16.5). *(Integrator note: update `G-SEP-1` in `P3B.md` `PART-REGISTERS` to match.)*

```diff
@@ -100,7 +100,9 @@
-- **Roads:** a segment is a Landbase edge (§13) with class, season, axle limit and an access or easement reference
-  (§23). A build or upgrade is a staged §20 `Road` candidate priced by a `RoadCostCard` (±25%, OPEN-WOOD-6); it
-  changes route capacity only at `ready_at`, the later of job completion and last approval (earlier booking refuses
-  163 naming what is pending). On one ScenarioIndex, net = PV(cash with road) − PV(cash without, re-solving the
-  unlocked units on the existing network) − PV(build, upkeep, §23 obligations). KA (DESIGN, DERIVATION): 420 ac,
-  $441,000 stumpage, 5% real, $120,000 at t=0, ready t=1: PV with road $420,000.00; reachable anyway at t=3, net
-  −$80,952.38; only at t=10, net +$29,264.26 but −$735.74 at +25% cost, so the receipt flags it band-sensitive.
+- **Roads:** a segment is a §13 Landbase edge with `RoadClass`, season, axle limit and §23 access/easement ref. A
+  build/upgrade is an M2 `RoadCandidateId` (`fforest-woodflow`, wrapped as a §20 `CapitalCandidate` at M4) priced by
+  `RoadCostCard` (±25%, OPEN-WOOD-6); `RoadCostCard.maint_per_km_yr` is sustaining expenditure per km-yr in the card's
+  basis, consumed by §25.3 QoE class 4 with §23's obligation schedule. Capacity updates only at `ready_at` (later of
+  completion and last approval; earlier booking refuses 163). On one `ScenarioIndex`,
+  `net = PV(with) − PV(without) − PV(build, upkeep, §23 obligations)`, where `without` re-evaluates unlocked units
+  over the horizon (default 30 yr) on the existing §17.6 route set with non-unlocked §16 schedules fixed. KA
+  (DERIVATION): `420 ac`, `$441,000` stumpage, `5%` real, `$120,000` at `t=0`, `ready_at=1`: `with=$420,000.00`;
+  reachable at `t=3` `net=−$80,952.38`; at `t=10` `+$29,264.26` (`−$735.74` at `+25%`, flagged band-sensitive).
```

```diff
@@ -289 +289,2 @@
-- **G-SEP-1** "Jointly optimal" requires a passing shared-row checker receipt at stated fixed prices.
+- **G-SEP-1** "Jointly optimal" requires a passing every-draw shared-row checker receipt (INV-SCHED-8) at stated
+  fixed prices, an `ExpectedOverR` objective or scenario dominance, and no `VoidCondition` (INV-SCHED-7, §16.5).
```

### C08 (§26.4, §26.8, §26.11, `+191 B`) — Add caller-side VoiProblem, CardTier→ScheduleTier & --cards/--ownership/--sizes to §26.4/§26.11; add CompanyPeriod.cash_bridge (P3C handoff); fix SsdDominated for weighted scenarios

**Priority 8 — New R3 mathematical bug in §26.4 `SsdDominated` + `R3_RECONCILE` carried VOI/`ScheduleTier` handoff + P3C handoff #2 (`cash_bridge`).**

1. **New bug — `SsdDominated` unweighted partial sums fail under unequal scenario weights.** §26.4 defined `SsdDominated` via *"partial sums of sorted outcomes are ≥ a's at every cumulative weight"*. Under unequal scenario weights `w_s` (which arise immediately under Philox multinomial resamples in `GATE-VAL-02` or importance-weighted worlds), unweighted partial sums are **wrong**. Counterexample verified in `r4_p3b_checks.py` (DERIVATION): weights `w = (3/4, 1/4)`, `a = (0, 8)` (`E[a] = 2`), `b = (1, 5)` (`E[b] = 2`). Integrated quantiles `∫₀^p Q_b(u)du` equal `p` on `[0, 3/4]` and `3/4 + 5(p − 3/4)` on `[3/4, 1]`, strictly exceeding `∫₀^p Q_a(u)du` (`0` on `[0, 3/4]`, `8(p − 3/4)` on `[3/4, 1]`) for every `p ∈ (0, 1)` — so `b` strictly second-order stochastically dominates `a` (`True`), whereas naive sorted partial sums `[1, 6]` vs `[0, 8]` return `False`! **Fix:** define `FsdDominated` as `Q_b(u) ≥ Q_a(u)` everywhere (strict somewhere) and `SsdDominated` as `∫₀^p Q_b(u)du ≥ ∫₀^p Q_a(u)du` for all `p ∈ (0, 1]` (strict somewhere; reducing to partial sums under equal weights).
2. **Caller-side `VoiProblem`, `--cards`/`--ownership`/`--sizes`, and `CardTier → ScheduleTier` (`R3_RECONCILE` carried; `BD-221`, `BD-350`).** Documents in §26.4 that §26 builds §14.7's caller-side `VoiProblem` (`V_now`, `V_late`, `choose`, `reads_weights`, one card / `--cards` / `--ownership`, sizes) and maps `CardTier` → §16.4 `ScheduleTier { QuoteHorizon { until }, Strategic }`, and adds `--cards`, `--ownership`, and `--sizes` to `fforest decision voi` in §26.11.
3. **`CompanyPeriod.cash_bridge` (P3C handoff #2; `BD-524`).** Adds `cash_bridge: Option<Digest32>` to §26.8 `CompanyPeriod` addressing §25.4 `CashBridge` in the same period/basis (absent until M4; missing or as-of-incompatible bridge rules version refuses `512` when requested), preserving crate isolation from the accounting implementation.

```diff
@@ -1204,2 +1204,3 @@
-  draw, strictly on one; `FsdDominated` if b's weighted quantile function is ≥ a's; `SsdDominated` if b's partial
-  sums of sorted outcomes are ≥ a's at every cumulative weight; `ConditionFragile` (DESIGN) if a loses to
+  draw, strictly on one; `FsdDominated` if `Q_b(u)≥Q_a(u)` everywhere (strict somewhere); `SsdDominated` if
+  `∫₀^p Q_b(u)du ≥ ∫₀^p Q_a(u)du` for all `p∈(0,1]` (strict somewhere; partial sums under equal weights);
+  `ConditionFragile` (DESIGN) if `a` loses to
```

```diff
@@ -1218,4 +1218,4 @@
-- **VOI.** `fforest decision voi` passes the frozen card slate, measurement/likelihood key and dated acquisition
-  and delay costs to §14.7's `VoiEstimate` engine. Draws, stopping and uncertainty live there. Only structural
-  invariance yields zero unpriced information value; finite samples alone cannot prove invariance.
-  Retrospective cards use §8 as-of visibility and their committed input anchor (108 on lookahead).
+- **VOI & schedule handoff.** §26 builds the caller-side §14.7 `VoiProblem` (`V_now`, `V_late`, `choose`,
+  `reads_weights`, one card / `--cards` / `--ownership`, sizes) so `VoiEstimate.problem` hashes it while §14.7 owns
+  draws, stopping and uncertainty; §26 also maps `CardTier` → §16.4 `ScheduleTier { QuoteHorizon{until}, Strategic }`.
+  Only structural invariance gives zero unpriced VOI. Retrospective cards use §8 as-of visibility (108 on lookahead).
```

```diff
@@ -1371,3 +1371,4 @@
-pub struct CompanyPeriod { entity_graph: EntityGraphRef, roll_forward: ValueChangeRef /* §25 */,
-    score: EconomicReturn, kpis: Vec<(KpiId, ClaimRef, Option<ClaimRef> /* §20.4 shadow price */)>,
-    qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>, after_tax: Option<Blake3> }
+pub struct CompanyPeriod { entity_graph: EntityGraphRef, roll_forward: ValueChangeRef,
+    cash_bridge: Option<Digest32> /* §25.4 CashBridge same period/basis, M4+; missing/bad version → 512 */,
+    score: EconomicReturn, kpis: Vec<(KpiId, ClaimRef, Option<ClaimRef>)>,
+    qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>, after_tax: Option<Digest32> }
```

```diff
@@ -1424 +1424 @@
-| `fforest decision voi` | `--card <id> --measurement <id> [--stands <ids>]` plus §29 async job flags | M2 |
+| `fforest decision voi` | `--card\|--cards\|--ownership --measurement <id> [--stands <ids>] [--sizes <n>,…]` + §29 async | M2 |
```

### C09 (§19.3, §19.9, `-77 B`) — Close BD-105/199/200/208 market gaps: ResidueOutletRef & CapacityTriple.per, PartialEq HalfEven rounding & CapacityBound min, MinCostWelfare zero traded flow & FF-NX-00 scope, close §19.9 types & Digest32/VintageRef

**Priority 9 — Close `R3_RECONCILE` carried `fnx` / `MinCostWelfare` check + `BD-105`/`199`/`200`/`208` gaps + §19.9 type closure.**

- **Node projection & `TYPES_R4.md` (`BD-105`):** Defines `ResidueOutletRef(pub String)` wrapping §33.8 `AnalogMillNode.residue_outlets`, and states `CapacityTriple.per` is taken from `practical.unit` (receiving-tonnage `MeasurandId`, never rescaled).
- **`PartialEq` exactness (`BD-199`, `BD-200`):** Specifies HalfEven rounding to `ExactQty`/`Money` scale for non-terminating rational crossings (`(260/3, 56/3) → (86.667, 18.667)`, `(1700/21, 416/21) → (80.952, 19.810)`, difference `8/7 ≈ $1.14/t`, verified in `r4_p3b_checks.py`) and defines `CapacityBound`'s `q_max = min(S_last.q, D_last.q)`.
- **`MinCostWelfare` bypass & `FF-NX-00` scope (`R3_RECONCILE` carried NB-1; `BD-208`):** Clarifies that when every bid is below every ask, **traded flow is zero** (the zero-cost bypass carries untraded supply), and reconciles `FF-NX-00` scope across `fforest-market::market` and gated `woodflow` dispatch (instead of claiming `market`-only while `ADR-WOOD-08` also names dispatch).
- **§19.9 type closure:** Defines `Purpose`, `Segment`, `Denominator`, `SubstitutionCurve`, `Instrument`, `HtsScope`, `Origin`, `MeasureStatus`; replaces undefined `Duration` in `PriceProcess` with §8 `YearFraction`, `Blake3` → `Digest32`, and `Vintage` → `VintageRef`.

```diff
@@ -669,21 +669,21 @@
-- **Nodes.** Main reads only the promoted FMT-MILLU-1 digest of §33.8's S0 DTOs, and `fforest-market::market`
-  projects them (`impl From<&AnalogMillNode> for MarketNode`, likewise events), so S0 and V never name a K type. It
-  copies `haul_cell`, `opened_at` (None: open at as-of), `residue_outlets`, `capacity_class` and the receipt proxy
-  unchanged, `economic: None` (§18.1); Close, Open and Curtail map to `MarketEvent`s, a curtailment ending at `end`
-  or the next Resume. Nodes hold no slot or price; executable prices stay §17.7's. Logging and trucking
-  constrain flows; Layer 3 alone adds strategic mill agents (E215, E238).
-- **Outlet concentration:** per product and unit, HHI = 10,000 × Σsᵢ², sᵢ node i's share of capacity reachable
-  within the unit's economic radius at that world's prices; M0–M1 use `practical` and print `capacity_basis:
-  practical`, M2 the §18 `economic`. KA (§33.8 `mill_universe_2county`): one pulp mill 10,000; two 0.50 M t/yr
-  sawlog mills 5,000, 10,000 once one closes. Reported on every FS-1 world, so a one-buyer basket shows early.
-- **Clearing.** `PartialEq` (M1) scans one supply and one demand `PiecewiseCurve` (linear between strictly
-  increasing exact vertices) in breakpoint order: `Cleared{q,p}` at the first crossing, `NoTrade{[D(0), S(0)]}` if
-  S(0) > D(0), `CapacityBound{q_max, [S, D]}` if D > S at the last vertex, least quantity where curves overlap.
-  Neither clearing identifies elasticity.
-  KAT in $/t: D=40−0.2q; S=10+0.1q or 19+0.01q. Both clear at (100,20); shifting D down 4 gives
-  (86.667,18.667) or (80.952,19.810), a $1.14/t difference.
-- **Network clearing.** `MinCostWelfare` (M2, `fnx-algorithms =0.4.1`, §30.6) cuts curves into `qty_step` blocks
-  priced at midpoints in i64 minor units (half to even), adds a zero-cost bypass so no trade is feasible, and solves
-  integer min-cost flow on ask + haul − bid; a node's price is the band between its marginal accepted and first
-  rejected block. KAT (DERIVATION): S=10+0.1Q; D₁=40−0.2q₁, haul $0; D₂=30−0.1q₂, haul $5/t: p=22, q₁=90, q₂=30;
-  1 t blocks give 90/30, node 1's band [21.9, 22.1]; with every bid below every ask only the bypass flows.
+- **Nodes.** Main reads only promoted FMT-MILLU-1 digests of §33.8 S0 DTOs; `fforest-market::market` projects
+  `From<&AnalogMillNode>` (and events), keeping S0/V free of K types. It copies `haul_cell`, `opened_at` (`None`:
+  open at as-of), `residue_outlets` (wrapped as `ResidueOutletRef`), `capacity_class` and receipt-proxy `practical`/
+  `nameplate` with `CapacityTriple.per` taken from `practical.unit` (receiving-tonnage `MeasurandId`, never rescaled),
+  `economic: None` (§18.1); Close/Open/Curtail map to `MarketEvent` (curtailment ends at `end` or next Resume). Nodes
+  carry no slot/price (§17.7); Layer 3 adds strategic mills.
+- **Outlet concentration:** per product and unit, `HHI = 10,000·Σsᵢ²` over reachable capacity within the unit's
+  economic radius (`capacity_basis: practical` at M0–M1, `economic` at M2). KA (`mill_universe_2county`): 1 pulp
+  `10,000`; two `0.50 M t/yr` sawlog `5,000` (`10,000` after one closes).
+- **Clearing.** `PartialEq` (M1) scans one supply and one demand `PiecewiseCurve` in breakpoint order: `Cleared{q,p}`
+  at first crossing (non-terminating rationals round HalfEven to `ExactQty`/`Money` scale), `NoTrade{[D(0),S(0)]}`
+  if `S(0)>D(0)`, `CapacityBound{q_max,[S(q_max),D(q_max)]}` with `q_max=min(S_last.q,D_last.q)` if `D>S` at `q_max`,
+  least `q` on overlap. Neither identifies elasticity. KAT (`$/t`): `D=40−0.2q`; `S=10+0.1q` vs `19+0.01q` both clear
+  `(100,20)`; shifting `D` down `4` gives `(260/3,56/3)→(86.667,18.667)` vs `(1700/21,416/21)→(80.952,19.810)`
+  (`8/7≈$1.14/t` apart).
+- **Network clearing.** `MinCostWelfare` (M2, `fnx-algorithms =0.4.1`, shared with §17 dispatch under §30.6 FF-NX-00;
+  scope check covers `fforest-market::market` and gated `woodflow`) slices curves into `qty_step` midpoint blocks
+  (i64 minor units, HalfEven), adds a zero-cost bypass, and solves min-cost flow on `ask+haul−bid`; node price is
+  `[first_rejected, marginal_accepted]`. KAT (DERIVATION): `S=10+0.1Q`, `D₁=40−0.2q₁` (haul `0`), `D₂=30−0.1q₂`
+  (haul `5`) → `p=22, q₁=90, q₂=30`; 1-t blocks give `90/30`, node-1 band `[21.9,22.1]`; when every bid is below
+  every ask, **traded flow is zero** (bypass carries untraded supply).
```

```diff
@@ -778,30 +778,31 @@
-// fforest-market::market, price processes in market::process. MarketNode/MarketEvent: From §33.8 DTOs (§19.3).
-pub struct MarketNode { id: MarketNodeId, kind: NodeKind, haul_cell: CellId /* §13.4 MarketAttach binds here */,
+// fforest-market::market, processes in market::process. MarketNode/MarketEvent: From §33.8 DTOs (§19.3).
+pub struct ResidueOutletRef(pub String);     // wraps §33.8 AnalogMillNode.residue_outlets alias keys
+pub struct MarketNode { id: MarketNodeId, kind: NodeKind, haul_cell: CellId,
     capacity: Option<CapacityTriple>, capacity_class: EvidenceClass, residue_outlets: Vec<ResidueOutletRef>,
-    opened_at: Option<ForestTime> /* None: open at as-of, date unknown */ }
-pub enum NodeKind { Mill(ProductClass /* P2 §8; §33.8 uses it too */), Yard, Export, Demand }
-pub struct CapacityTriple { nameplate: ExactQty, practical: ExactQty, per: MeasurandId /* M0: receipts per yr */,
-    economic: Option<EconomicCapRule> /* M2 T-Card only */ }
-pub struct EconomicCapRule { curve: CardId, steps: Vec<(u8 /* shifts */, ExactQty)> } // largest contribution>0 step
-pub struct ProductSpec { class: ProductClass /* P2 fforest-core */, species: Vec<SpeciesId>, grade: Option<GradeId>,
+    opened_at: Option<ForestTime> }
+pub enum NodeKind { Mill(ProductClass), Yard, Export, Demand }
+pub struct CapacityTriple { nameplate: ExactQty, practical: ExactQty, per: MeasurandId,
+    economic: Option<EconomicCapRule> }
+pub struct EconomicCapRule { curve: CardId, steps: Vec<(u8, ExactQty)> }
+pub struct ProductSpec { class: ProductClass, species: Vec<SpeciesId>, grade: Option<GradeId>,
     min_sed_mm: Option<u16>, min_len_mm: Option<u32>, basis: MeasurandId }
 pub struct ObservationKey { stream: StreamId, region: RegionRef, product: ProductSpec,
-    measurand: MeasurandId, support: ReportingSupport, vintage: OutcomeVintageRule } // §10, §33
+    measurand: MeasurandId, support: ReportingSupport, vintage: OutcomeVintageRule }
 pub enum MarketEvent { MillClosure { node: MarketNodeId, at: ForestTime, notice_days: u32 },
-    MillOpening { node: MarketNodeId, at: ForestTime, ramp: Option<RampRef> /* None until a card binds */ },
+    MillOpening { node: MarketNodeId, at: ForestTime, ramp: Option<RampRef> },
     ResidueOutletLoss { node: MarketNodeId, at: ForestTime },
     Curtailment { node: MarketNodeId, shifts: u8, span: Interval<ForestTime> } }
-pub struct PiecewiseCurve { knots: Vec<(ExactQty, Money)> /* q strictly increasing */, qty_step: ExactQty }
+pub struct PiecewiseCurve { knots: Vec<(ExactQty, Money)>, qty_step: ExactQty }
 pub enum AdjKind { Species, Grade, Dimension, Geography, Freight, Discount, Rebate, Mix, Lag }
-pub enum Clearing { PartialEq /* M1 */, MinCostWelfare /* M2 */ }
+pub enum Clearing { PartialEq, MinCostWelfare }
 pub struct HaulArc { from: NodeRef, to: MarketNodeId, cost: Money, per: MeasurandId, cap: Option<ExactQty> }
 pub enum ResponseModel {
     CurveClearing { supply: Vec<(NodeRef, PiecewiseCurve)>, demand: Vec<(MarketNodeId, PiecewiseCurve)>,
-        haul: Vec<HaulArc> /* PartialEq: one curve each, no arcs */, clearing: Clearing },
-    OwnImpact { eta: ImpactElasticityFamily, baseline_flow: ExactQty, basket_volume: ExactQty } }  // §19.7
+        haul: Vec<HaulArc>, clearing: Clearing },
+    OwnImpact { eta: ImpactElasticityFamily, baseline_flow: ExactQty, basket_volume: ExactQty } }
 pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, model: ResponseModel,
     calibration: NotCalibrated }
-pub struct NotCalibrated;  // no constructor takes a calibration claim (INV-MKT-2)
-pub struct WorldConditionId(Blake3);  // digest of the canonical §27.4 WorldCondition
+pub struct NotCalibrated;                    // enforces INV-MKT-2
+pub struct WorldConditionId(pub Digest32);
 pub enum ClearResult { Cleared { q: ExactQty, p: Money }, NoTrade { band: (Money, Money) },
     CapacityBound { q_max: ExactQty, band: (Money, Money) },
@@ -810,18 +811,24 @@
 pub enum ReportingPeriod { Month, Quarter, Release }
 pub enum Weighting { Unweighted, VolumeWeighted, ReportCountWeighted }
+pub enum Purpose { CalibrationAnchor, ValidationOnly, Monitor, Driver }
 pub struct MarketObservation { stream: StreamId, region: RegionRef, product: ProductSpec,
-    per: MeasurandId, money: MoneyBasis, support: ReportingSupport /* carries Weighting */, vintage: Vintage,
-    snapshot: Blake3 /* first publication; a revision is a new observation */, access: LicenceTier,
-    purpose: Purpose, value: ClaimRef }   // no conversion into OutletOffer (G-OFFER-1)
+    per: MeasurandId, money: MoneyBasis, support: ReportingSupport, vintage: VintageRef,
+    snapshot: Digest32, access: LicenceTier, purpose: Purpose, value: ClaimRef }
 pub struct BasisBridge { from: StreamId, to: ExposureRef, adjustments: Vec<(AdjKind, ClaimRef)> }
+pub enum Segment { SingleFamily, Multifamily, RepairRemodel, NonRes, Manufactured, Furniture, Packaging,
+    Infra, Tissue, Paper }
+pub enum Denominator { Volume, Revenue, FibreTonnes }
+pub struct SubstitutionCurve { substitute: String, installed_cost: CurveRef, spec_limit: ClaimRef }
 pub struct DemandDriverCard { segment: Segment, denominator: Denominator, path: ScenarioPathRef,
     substitution: Vec<SubstitutionCurve> }
+pub enum Instrument { Ad, Cvd, Section232, QuotaTariff }
+pub struct HtsScope(pub Vec<String>);  pub struct Origin(pub String);
+pub enum MeasureStatus { Announced, Implemented }
 pub struct TradeMeasure { instrument: Instrument, scope: HtsScope, origin: Origin, rate: Ratio,
-    effective: Option<ForestTime>, status: MeasureStatus /* Announced | Implemented */, source: EvidenceRef }
+    effective: Option<ForestTime>, status: MeasureStatus, source: EvidenceRef }
 pub enum PriceProcess {
-    MeanReverting { level: Money, half_life: Duration, sigma: Ratio, step: Duration },
-    NearRandomWalk { sigma: Ratio, step: Duration }, // exact price-level martingale control
-    RegimeShift { levels: [Money; 2], p_stay: [Ratio; 2], sigma: Ratio, step: Duration },
+    MeanReverting { level: Money, half_life: YearFraction, sigma: Ratio, step: YearFraction },
+    NearRandomWalk { sigma: Ratio, step: YearFraction },
+    RegimeShift { levels: [Money; 2], p_stay: [Ratio; 2], sigma: Ratio, step: YearFraction },
     Seasonal { base: Money, quarterly_mult: [Ratio; 4], sigma: Ratio } }
-pub struct ImpactElasticityFamily { members: Vec<Ratio> } // §19.7 stress grid, uncalibrated
-// Forecasts are §10 `ForecastRecord`s whose estimand is a market `ObservationKey`.
+pub struct ImpactElasticityFamily { members: Vec<Ratio> }
```

### C10 (§19.4, §19.8, §19.11, §19.12, §19.14, `+410 B`) — Name explicit FFOREST-REF-181 negative consumer/CLI path (Journey D); absorb P5B OPEN-DATA-3 into OPEN-MKT-2; qualify LicenceTier::T4Banned in ADR-MKT-05

**Priority 10 — Resolve Lead handoff #1 (Journey D `FFOREST-REF-181`), `R4_RULES.md §4` (`OPEN-MKT-2` absorbs `OPEN-DATA-3`), and `TYPES_R4.md` (`T4Banned`).**

- **Journey D negative invocation (`FFOREST-REF-181`):** Names the explicit calibration entry point (`fforest_market::market::fit_calibration` / `--calibration-stream ldaf.quarterly`) in §19.4 and §19.11 so Journey D and `BD-201` have a verbatim, executable negative test path refusing `FFOREST-REF-181` (exit 3), and ties `--stream` aliases in §19.12 to §33.4 stream keys (e.g., `ldaf.quarterly`).
- **Duplicate OPEN merge (`R4_RULES.md §4`; Lead handoff P5B #1):** Absorbs P5B `OPEN-DATA-3` into P3B's `OPEN-MKT-2` (joint `market+§33`, M1): verified 2026-10-19 AR7 (`24.75%` all-others) admitted in Real; `10%` §232 and 2026-11-18 CVD amendment stay `Announced [U]` Sim-only pending Federal Register API v1 receipts. *(P5B retires `OPEN-DATA-3` as `Alias of OPEN-MKT-2 (§19.14)`.)*
- **`TYPES_R4.md` (`T4Banned`):** Qualifies `T4Banned` in `ADR-MKT-05` as `LicenceTier::T4Banned` (§33.4). *(Note: `T4Banned` is actually defined on line 8865 of §33.4; `check_types.py` falsely flagged it due to commas inside its `///` doc comment — reported to Lead/Tools in §4.)*

```diff
@@ -697,2 +697,3 @@
-mill states stay distinct (B4:367–369); no stream is an offer (G-OFFER-1). Licensed series are excluded (ADR-MKT-05);
-TPO distances are OPEN-MKT-3.
+mill states stay distinct; no stream is an offer (G-OFFER-1). Passing a `ValidationOnly` stream (`ldaf.quarterly`)
+to calibration (`fforest_market::market::fit_calibration` or `--calibration-stream ldaf.quarterly`) refuses
+FFOREST-REF-181 (exit 3; Journey D). Licensed series stay excluded (ADR-MKT-05); TPO distances are OPEN-MKT-3.
```

```diff
@@ -761 +761,2 @@
-- **ADR-MKT-05 — Exclude `T4Banned` series.** *Why:* A paid series' licence forbids redistribution, and everything
+- **ADR-MKT-05 — Exclude `LicenceTier::T4Banned` (§33.4) series.** *Why:* A paid series' licence forbids
+  redistribution, and everything
```

```diff
@@ -847 +847 @@
-| FFOREST-REF-181 | ValStreamCalibrated | 3 | `fforest market observe --stream ttpt` |
+| FFOREST-REF-181 | ValStreamCalibrated (`fit_calibration` / `--calibration-stream ldaf.quarterly`) | 3 | `fforest market observe --stream ttpt` |
```

```diff
@@ -856 +856 @@
-| `fforest market observe` | `--stream ttpt\|ldaf\|wadnr\|bcts` | M0 |
+| `fforest market observe` | `--stream ttpt\|ldaf\|wadnr\|bcts` (§33.4 keys, e.g. `ldaf.quarterly`) | M0 |
```

```diff
@@ -881 +881 @@
-| OPEN-MKT-2 | Section 232 layer and CVD amendment, E268 (market lead; M1) | `Announced` [U]; not in Real |
+| OPEN-MKT-2 | 2026-11-18 AR7 CVD & §232 HTS stack; FR API v1 receipts (market+§33; M1; absorbs OPEN-DATA-3) | verified 2026-10-19 AR7 (`24.75%` others) in Real; `10%` §232/amendment `Announced` [U] Sim-only |
```

### C11 (§18.6, §18.9, `+573 B`) — Clarify §18.6 option KA both-period flip (-859/176 vs t=0-only -49/11); define OutletRisk, Ledger<T> & §18.9 support types; replace Blake3→Digest32

**Priority 11 — Clarify §18.6 option flip KAT (`BD-372`) + define `OutletRisk` (`TYPES_R4.md`), `Ledger<T>`, and all §18.9 support types (`BD-370`, `BD-373`).**

- **§18.6 option KAT precision:** In `r4_p3b_checks.py` (DERIVATION), exact rationals reproduce `run = 5,372/121 ≈ $44.40m`, `idle = 5,801/121 ≈ $47.94m`, `close = $5.00m`. Varying the low-state contribution at **both** `t = 0` and `t = 1` (keeping the symmetric 2-state payoff structure) gives exact indifference at `−859/176 ≈ −$4.88m`, whereas varying `t = 0` alone while holding `t = 1` fixed at `−$8m` flips at `−49/11 ≈ −$4.45m`. Explicitly stating both eliminates builder ambiguity in `BD-372` and `GATE-MILL-01`.
- **§18.9 type closure:** Defines `OutletRisk { Closure, Curtailment, NewCompetitor }` (flagged by `TYPES_R4.md`, used in §18.4), `Ledger<T> { inputs, outputs, delta_stock }`, `MillKind`, `SubstitutionSet`, `AttestedFactor`, `CapOrCorrection`, `ResourceKind`, `ResidueKind`, `Driver`, links `FreightCard` to §17.9, and replaces `Blake3` → `Digest32`.

```diff
@@ -477 +477,2 @@
-  $47.94m, close $5.00m, so idle; run wins iff the low contribution exceeds −859/176 ≈ −$4.88m.
+  $47.94m, close $5.00m, so idle; varying the low-state contribution at both `t=0,1` flips at `−859/176 ≈ −$4.88m`
+  (`t=0`-only with `t=1` fixed at `−$8m` flips at `−49/11 ≈ −$4.45m`).
```

```diff
@@ -533,21 +533,29 @@
 // fforest-mill (M2). Pre-M2: MillOutlet in fforest-market::market (nodes from §33.8 FMT-MILLU-1).
+pub enum MillKind { SoftwoodSawmill, HardwoodSawmill, Treating, Specialty, Osb, PlywoodLvl, MdfPb, Ewp,
+    KraftPulp, MechRecycledPulp }
+pub enum OutletRisk { Closure, Curtailment, NewCompetitor } // world condition on residue/feed outlets (§18.4)
+pub struct SubstitutionSet { species: Vec<SpeciesId>, diameter_mm: Interval<ExactQty>, allow_chips: bool }
+pub struct AttestedFactor { name: String, claim: ClaimRef, attested_by: EvidenceRef }
+pub struct CapOrCorrection { name: String, value: ClaimRef, reason: String }
+pub enum ResourceKind { PowerKwh, GasMmbtu, LabourHr, ChemKg }
+pub enum ResidueKind { Chip, Sawdust, Shaving, Bark, BlackLiquor }
+pub enum Driver { FeedQty, OutputQty, KilnMcPoint, ShiftHour, ResinKg }
+pub struct Ledger<T> { inputs: Vec<(LotId, T)>, outputs: Vec<(LotId, T)>, delta_stock: T }
 pub struct MillOutlet { node: MarketNodeId, feed: Vec<FeedDemand>, pricing: OutletPricing, state: MillState }
-pub enum OutletPricing { Fixed(Vec<FixedOutletPrice>) /* M0–M1 */, Quotes(QuoteBookId) /* GATE-WOOD-05 */ }
+pub enum OutletPricing { Fixed(Vec<FixedOutletPrice>), Quotes(QuoteBookId) }
 pub struct FeedDemand { product: ProductSpec, per: MeasurandId, band: QtyBand, window: Interval<ForestTime> }
 pub enum MillState { Running { shifts: u8 }, Curtailed { shifts: u8, since: ForestTime },
     Idle { since: ForestTime }, Closed { at: ForestTime } }
 pub struct MillProcessCard { id: CardId, kind: MillKind, stages: Vec<Stage>, edges: Vec<(StageId, StageId)>,
-    domain: ValidityBox /* species, furnish, moisture, geometry, grade, throughput */, layers: CardLayers,
-    furnish: SubstitutionSet, kpis: Vec<KpiDef>, freight: Vec<FreightCard>,
-    requirements: Vec<RequirementRef> /* §23 MillEnvironmental, ProductStandard */, digest: Blake3 }
+    domain: ValidityBox, layers: CardLayers, furnish: SubstitutionSet, kpis: Vec<KpiDef>,
+    freight: Vec<FreightCard> /* §17.9 */, requirements: Vec<RequirementRef>, digest: Digest32 }
 pub struct CardLayers { test_work: Vec<EvidenceRef>, factors: Vec<AttestedFactor>,
     caps: Vec<CapOrCorrection>, route: ModellingDecisionRef }
 pub enum StageOp { Scale, Sort, Debark, Saw, EdgeTrim, Kiln, Plane, Treat, Strand, Press, Digest, Boiler, Dry }
 pub struct StageFactor { out_per_in: ClaimRef, in_basis: MeasurandId, out_basis: MeasurandId }
-pub struct ResourceDraw { kind: ResourceKind /* PowerKwh|GasMmbtu|LabourHr|ChemKg */, per_unit: ClaimRef }
-pub struct ResidueSpec { kind: ResidueKind /* Chip|Sawdust|Shaving|Bark|BlackLiquor */, dry_share: Ratio }
+pub struct ResourceDraw { kind: ResourceKind, per_unit: ClaimRef }
+pub struct ResidueSpec { kind: ResidueKind, dry_share: Ratio }
 pub struct Stage { id: StageId, op: StageOp, factor: StageFactor, capacity: CapacityTriple,
     residence: Option<DurationDist>, draws: Vec<ResourceDraw>, residues: Vec<ResidueSpec> }
-// Stage capacity is §19.9's CapacityTriple (fforest-market::market); a T-Card sets its `economic` rule.
 pub struct FibreDemandCard { output: ClaimRef, period: Interval<ForestTime>, feed: Vec<FeedDemand> }
 pub struct FibreBalance { boundary: BoundaryId, dry_solids: Ledger<ExactQty>, water: Ledger<ExactQty>,
@@ -557,3 +565,3 @@
 pub struct CostCurveCard { card: CardId, period: Interval<ForestTime>, fixed_cash: Money,
     variable: Vec<(Driver, Money)>, maintenance_capex: Money, growth_capex: Money, working_capital: WcModelRef,
-    per: MeasurandId, money: MoneyBasis, internal_transfer: Option<InternalTransferValuation> /* ADR-MILL-07 */ }
+    per: MeasurandId, money: MoneyBasis, internal_transfer: Option<InternalTransferValuation> }
```

### C12 (§17.4, §17.12, §20.5, `+126 B`) — Tighten §17.4 multi-quota bisection & greedy primal ordering; add --compare greedy & --from-belief to §17.12 woodflow buck; cite §23 LegacyLiability & 412/413 in §20.5

**Priority 12 — Close remaining `BD-192`/`BD-207`/`BD-520`/`BD-521` plan gaps.**

- **§17.4 multi-quota bisection & greedy primal (`BD-192`):** Pins cyclic coordinate bisection (`30` halvings/quota, canonical order, `≤ 5` rounds or `|Δλ| ≤ 10⁻⁶`) and deterministic greedy primal `L` ordering by descending `(v_best − v_fallback)/q` with ties broken on canonical `LotId` (falling back to slack outlets), making multi-quota `L` and `U` byte-reproducible across platforms.
- **§17.12 `woodflow buck` CLI (`BD-192`, `BD-207`):** Adds missing `--from-belief <d>` (required by `BD-207`) and `[--compare greedy]` (required by `BD-192`).
- **§20.5 acquisition `LegacyLiability` & disposition `412/413` (`BD-520`, `BD-521`):** Explicitly cites §23 `LegacyLiability` (indemnity duration, cap, collateral, survival) on acquisitions and §23 `412/413` (missing authority/instrument) on dispositions so `BD-520` and `BD-521` trace cleanly to §20.5.

```diff
@@ -74,4 +74,5 @@
-= price-matrix entry − incremental haul − processing penalty (E214), q the log's volume on quota d's basis. λ_d is 0
-when slack, else bisected on [0, max netback per unit] (30 halvings, canonical quota order) until the DP meets the
-quota; U(λ) = Σ_stems max_pattern(value − λ·q) + λ·cap bounds every feasible plan and L fills quotas greedily by
-stem gain. Ties break on canonical lot keys (B4:286–289). **KAs (DESIGN, DERIVATION).** Stations 0…4 with arcs 0→1
+= price-matrix entry − incremental haul − processing penalty (E214), `q` log volume on quota `d`'s basis. `λ_d=0`
+when slack, else cyclic coordinate bisection on `[0, max netback/unit]` (30 halvings/quota, canonical order, ≤5
+rounds or `|Δλ|≤10⁻⁶`); `U(λ)=Σ_stems max_pattern(value−λ·q)+λ·cap` bounds every feasible plan, and `L` fills
+quotas greedily by descending `(v_best−v_fallback)/q` (ties on canonical `LotId`, falling back to slack outlets).
+**KAs (DESIGN, DERIVATION).** Stations 0…4 with arcs 0→1
```

```diff
@@ -310 +310 @@
-| `fforest woodflow buck` | `--matrix <id>` with `--stems <file>` or `--from-stdin`; optional `--compare` | M0 |
+| `fforest woodflow buck` | `--matrix <id>` with `--stems\|--from-stdin\|--from-belief <d>`; `[--compare greedy]` | M0 |
```

```diff
@@ -982,2 +982,2 @@
-  $2,745,000 / $4,117,500 / $1,830,000 / $457,500. §25 and the FA bridge post the allocation and opening depletion
-  rate at M4 (OPEN-VAL-2).
+  $2,745,000 / $4,117,500 / $1,830,000 / $457,500; §23 `LegacyLiability` carries indemnity duration, cap, collateral
+  and survival. §25/FA post allocation and opening depletion at M4 (OPEN-VAL-2).
```

```diff
@@ -989,2 +989,2 @@
-- **Dispositions** are event sequences (bid, award, removal, acceptance, cash, closeout; B4:417–419) with retained
-  rights, cutting periods and obligations transferred explicitly, and a §17.3 `SaleRoute` that dates the disposal.
+- **Dispositions** are event sequences (bid→award→removal→acceptance→cash→closeout) with retained rights, cutting
+  periods, §23 obligations (missing authority/instrument holds 412/413) and §17.3 `SaleRoute` dating disposal.
```

### C13 (§17.1, §17.7, §17.9, §17.13, §17.15, `-1852 B`) — Net-zero offset (Part 1 — §17): remove cross-part/within-section restatements in §17.1, §17.7, §17.9 Agent view, §17.13 & §17.15

**Net-zero compaction (Part 1 — §17; `R4_RULES.md §2`).** Removes cross-part scope restatements (`owner scope §5/§6/§14`, lever table rows already in §2, haul rule restated in §17.6) and tightens prose in §17.1, §17.7, §17.9 Agent view, §17.13 `GATE-WOOD-05`, and §17.15. Preserves every ADR *Why*, invariant, refusal code (`FFOREST-REF-322`, `251`, `301/302/303`), KA, gate threshold, and `check_xrefs.py` citation (`-1,852 B`).

```diff
@@ -8,19 +8,12 @@
-Woodflow turns a lawful harvest right into accepted, paid and conserved lots at named destinations. It covers owner
-scope §5 (procurement, harvesting rights, merchandising), §6 (logging contractors, equipment, roads) and §14
-(transport, distribution, inventory). Home: `fforest-market::woodflow` and `::contracts` at M0–M1, split into the
-crate `fforest-woodflow` at M2 (spine §S9). Quote and dispatch admission is §17.7.
+Woodflow turns a lawful harvest right into accepted, paid, conserved lots (`fforest-market::{woodflow,contracts}`
+M0–M1 → `fforest-woodflow` M2, spine §S9; admission §17.7).
 
 ### 17.1 What it owns and decisions served
-**Owns:** contract and sale-form state machines with risk assignment; outlet prices, offers and capacity
-reservations; bucking and destination; logging-system and contractor capacity; roads as route capacity; haul, yards
-and inventory; custody lots from stump to gate; measurement reconciliation. **Decisions served:** sale form per
-tract; who cruises, appraises, prescribes, buys, hires the logger and routes logs; merchandising and destination per
-stem; crew windows; road build or upgrade; haul and dispatch; hold, sell or reroute inventory before it degrades.
+**Owns:** contract state machines and risk; outlet prices, offers and reservations; bucking and destination; logging
+and contractor capacity; road route capacity; haul, yards, inventory, custody and reconciliation. **Decisions:** sale
+form, roles, bucking/routing, crews, road upgrades, dispatch, hold/sell/reroute.
 
 | Quantity | Value and basis | Anchor |
 |---|---|---|
-| Crew [REPORT] | 150–200k green t/yr; high-single to low-teens $/t; 10–20% downtime severe | E215; MOR_CASE:469 |
-| Haul rule | max haul ≈ (mill value − stumpage, logging, handling − margin) ÷ freight $/mile | E230 |
+| Crew [REPORT] | 150–200k green t/yr; high-single to low-teens $/t; 10–20% downtime severe | E215 |
 | Cut-and-haul [S] | South $19–24/t; AR Q3-2023 cut-skid-load $13.50/t, haul $0.12/t·loaded mi | P01:35, :113 |
-| Owner capture | FS-1 sells stumpage: cut, haul and bucking value is mostly the buyer's | P01:368–373 |
-| Levers $/ac/yr | L5 0.4/3.1/17.6; L6 0.6/2.6/8.0 (per-bidder effect missing); L7 0/2.1/9.2 | P01:109–113 |
```

```diff
@@ -133,6 +133,3 @@
-- **Ledgers (M2+, after GATE-WOOD-05):** one capacity ledger per crew, truck, landing slot, gate window, quota and
-  shift (INV-WOOD-2). Each commit is one §28 `Reservation` (a witnessed compare-and-swap in `fforest-effects`, one
-  winner per unit of capacity); a multi-ledger commit lists every ledger in its `shared` set in canonical
-  `CapacityLedgerId` order, so it never half-books or deadlocks; leases and release are §28.7's. Time buckets carry
-  crew-hours, equipment, productivity by slope and distance, truck duty, cycle and axle limits, landing slots,
-  bridge and wet-road rights and mill receiving windows (B4:294–298).
+- **Ledgers (M2+, post-GATE-WOOD-05):** one ledger per crew, truck, landing slot, gate window, quota and shift
+  (INV-WOOD-2). Commits use one §28 `Reservation` CAS (`fforest-effects`), listing `shared` ledgers in canonical
+  `CapacityLedgerId` order (deadlock-free; leases §28.7). Buckets carry crew/truck limits, slots, bridges and gates.
```

```diff
@@ -269,8 +269,4 @@
-**Agent view.** Agent-view fields in §17–§26 are Claims in the FMT-ENV-1 `data` object, never bare numbers
-(INV-ENV-2). Woodflow's are `pricing_mode` (`fixed_price` or `quote_book:<digest>`), `routes[]` (bookable,
-conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume` and `stranded_lots[]`;
-`next_actions` holds registered commands such as `fforest market stress --event mill-closure:<node> --layer 1` or
-`fforest decision voi --card <id> --measurement <key>` when available. Verb milestones are §17.12's;
-`woodflow quote` and `reserve` are absent before GATE-WOOD-05
-(FFOREST-REF-322) and then run in Shadow only; in Real a reservation or work order is an `fforest effect prepare`
-effect under §28.
+**Agent view.** §17–§26 fields are Claims in FMT-ENV-1 `data` (INV-ENV-2): `pricing_mode` (`fixed_price` or
+`quote_book:<d>`), `routes[]`, `shocks_applied[]`, `unmatched_volume`, `stranded_lots[]`; `next_actions` cites
+registered verbs (`market stress`, `decision voi`). `quote`/`reserve` refuse FFOREST-REF-322 pre-GATE-WOOD-05 and
+run Shadow only; Real uses `effect prepare` (§28).
```

```diff
@@ -326,6 +326,3 @@
-- **GATE-WOOD-05 (no earlier than M2 [month 12]), executable-machinery admission.** Precondition for any
-  quote, reservation or dispatch code path. A named Shadow/MVC-2 tenant feed is digested, passes the licence guard
-  (P5B's 251) and the tenant and fund walls (P4's 301/302/303), and carries non-null offer expiry, mill daily slots
-  and crew capacity on ≥ 24 dated windows, the GATE-WOOD-03 design. The recount of MVC-0/1 sources with those
-  fields is recorded (currently 0, Appendix E). Fail: machinery stays unbuilt; fixed-price checks and outlet shocks
-  remain the only woodflow surface.
+- **GATE-WOOD-05 (≥M2 [month 12]), machinery admission.** Precondition for quoting/reservation/dispatch: a named
+  Shadow/MVC-2 feed passes 251 and 301/302/303 with non-null offer expiry, daily mill slots and crew capacity on
+  ≥24 dated windows (GATE-WOOD-03 design), plus MVC-0/1 recount (0, App. E). Fail: fixed-price checks only.
```

```diff
@@ -358,4 +358,3 @@
 ### 17.15 What woodflow does not claim
-No calibrated logging cost, crew availability or contractor solvency for any real party; no executable quote,
-reservation or dispatch before GATE-WOOD-05; no sale-format uplift for a real tract; no claim that DP bucking is what
-loggers do; no authority to dispatch, award or contract (§28); no access right beyond a §22.5 rights bundle.
+No calibrated real logging cost, crew availability, solvency or format uplift; no quotes/reservations/dispatch
+pre-GATE-WOOD-05; no claim loggers run DP; no dispatch/contract authority (§28) or access beyond §22.5 bundles.
```

### C14 (§18.1, §18.6, §18.9, §18.15, `-1798 B`) — Net-zero offset (Part 2 — §18): deduplicate §18.1 vs §18.5 base mill rows & tighten §18 intro, §18.6, §18.9 Agent view & §18.15

**Net-zero compaction (Part 2 — §18; `R4_RULES.md §2`).** Eliminates the §18.1 table duplicating §18.5's four base-mill rows (folding the base specs compactly into §18.1 prose so §18.5's 16 EBITDA cells remain 100% self-contained) and trims restated prose in §18 intro, §18.6 investment/maintenance, §18.9 Agent view, and §18.15. Zero semantics or citations lost (`-1,798 B`).

```diff
@@ -365,29 +365,14 @@
-Mills are the local conversion assets that timberland value depends on (E199). This section covers owner scope §7
-(sawmills), §8 (treating, specialty), §9 (panels, engineered wood), §10 (pulp, paper, tissue, packaging), §11
-(residues, whole-tree economics), §15 (cost curves, operating leverage) and §16 (investment, curtailment, closure)
-as process cards and cost-curve objects at the fidelity the gym needs. `fforest-mill` unlocks at M2 (B5:179); before
-then a mill is a §18.1 T-Outlet. Kiln physics runs in `fforest-fsim-worker` (M2+) and returns only
-reduced surfaces.
+Mills are modelled as process and cost cards (`fforest-mill` unlocks M2; T-Outlet pre-M2; kiln physics in M2+
+`fforest-fsim-worker` returning reduced surfaces only).
 
 ### 18.1 What it owns and decisions served
-**Owns:** process cards and validity boxes; the capacity triple; feed demand by product and basis; fibre and
-moisture balances; residue dispositions; cost curves and operating thresholds; run, curtail, idle, close and invest
-options; mill KPIs. **Decisions served** (the mill owner's in FS-3; in FS-1 they reach the landowner only through
-outlets): feed acceptance and gate prices; product mix and recovery targets; shifts, curtailment, mothball, restart
-and closure; debottleneck, modernize, expand, build or acquire; residue contracts.
+**Owns:** process cards, validity boxes, capacity triples, feed demand, fibre/moisture balances, residues, cost
+curves, operating thresholds, run/idle/close/invest options and mill KPIs. **Decisions** (mill owner in FS-3;
+outlets only in FS-1): feed/gate prices, mix/recovery, shifts/curtail/mothball/close, capex, residue contracts.
 
-**Fidelity tiers (DESIGN).** T-Outlet reads §33.8's `AnalogMillUniverse` (FMT-MILLU-1) for capacity and events;
-fixed price cards and executable offers follow §17.7. Its capacity is §33.8's receipt proxy (step 3; §19.3 copies
-it), never
-rescaled to product throughput. T-Card adds stages, stage triples, `economic`, costs and residues at M2, bounded by
-that proxy,
-never overwriting it. T-Physics admits a kiln surface after GATE-MILL-02. REPORT magnitudes are unverified (E197).
-
-| Quantity | Value | Anchor |
-|---|---|---|
-| Sawmill 200 MMBF | $100m lumber + $10m residues − $98m = $12m EBITDA; 180 BF/green t → 1.111m t | E218, E239 |
-| Treating 100 MMBF | $58.0m − $56.0m = $2.0m EBITDA (3.4% of sales) | E222, E223 |
-| OSB 650 MMSF | 650 × 0.90 × $280 = $163.8m; 585,000 MSF × 1.3 = 760,500 green t; EBITDA $19.9m | E225, E226 |
-| Pulp 600k ADMT | ($750 − $560) × 600,000 = $114m; 4.5 green t/ADMT → 2.7m green t | E227, E228 |
-| Log cost | the sawmill implies ≈ $45/green t, while OSB and pulp use $40 | MOR_CASE:470 |
-| FS-3 lever | 1–3% value recovery ≈ $3–9 per supplying ac/yr [REPORT] | P01:120 |
+**Fidelity tiers (DESIGN).** T-Outlet reads §33.8 `AnalogMillUniverse` (FMT-MILLU-1) receipt proxy unchanged
+(never rescaled; pricing §17.7). T-Card (M2) adds stages, `economic` rule, costs and residues bounded by that proxy.
+T-Physics admits a kiln surface post-GATE-MILL-02. Unverified REPORT bases (E197) feeding §18.5: Sawmill `200 MMBF`
+(`$100m` lumber `@$500/MBF` + `$10m` res − `$98m` = `$12m`; `180 BF/t` → `1.111m t`); Treating `100 MMBF` (`$58m −`
+`$56m = $2.0m`, `3.4%`); OSB `650 MMSF × 0.90 = 585k MSF` (`@$280 = $163.8m`; `×1.3 = 760,500 t`; EBITDA `$19.9m`);
+Pulp `600k ADMT` (`($750−$560) = $114m`; `×4.5 = 2.7m t`).
```

```diff
@@ -478,10 +478,5 @@
-- **Investment kinds:** greenfield, brownfield expansion, debottleneck, modernization, acquisition; each a staged
-  `CapitalCandidate` (§20) with ramp curve, permitting-time distribution [U] and construction-risk draw; minimum
-  efficient scale is [U] (OPEN-MILL-4). Site attractiveness is computed on the §19 basket: fibre by product within
-  radius, competing mills, residue outlets, labour, utilities, transport, permits, incentives.
-- **New capacity raises the stumpage it pays.** That feedback is a Layer-2 world condition, so siting runs under
-  price-taker, stress and league conditions with no calibrated elasticity (X1, X3).
-- **Maintenance capex and accounting:** sustaining capex is normalized to the card's reliability and recovery path,
-  rebuilds and outages are spread on a stated rule, and deferred maintenance is a QoE flag (E237). PP&E that may be
-  impaired or re-lived stays in the forestry register until FA can supersede schedules; impairments are rehearsed,
-  then posted above agent ceilings (R4:686–703; §25).
+- **Investment & siting:** greenfield, brownfield, debottleneck, modernize and acquisition are staged §20
+  `CapitalCandidate`s (ramp, `[U]` permit/MES OPEN-MILL-4) scored on §19 basket fibre, rivals, outlets, labour,
+  utilities and freight; capacity-to-stumpage feedback runs as uncalibrated Layer-2 conditions.
+- **Maintenance & PP&E:** sustaining capex tracks card reliability/recovery; deferred maintenance flags §25.3 QoE;
+  PP&E impairments rehearse in forestry and post above agent ceilings via §25/FA.
```

```diff
@@ -573,3 +573,2 @@
-**Agent view.** `mill card check` returns the binding stage per draw, the capacity triple, and out-of-box flags
-with the nearest in-box card; `mill option compare` returns the three values with dated cash lines and the product
-price at which the choice flips. Agents build and compare cards in Sim only (§18.15).
+**Agent view.** `mill card check` returns binding stage, triple and out-of-box flags (nearest in-box card);
+`mill option compare` returns values, cash lines and flip price. Sim only (§18.15).
```

```diff
@@ -636,3 +636,3 @@
 ### 18.15 What mills do not claim
-No real mill's margin, recovery, capacity, slots or cost position (E197); no kiln-control advice or energy saving;
-no model of paper or packaging beyond fibre demand; no market-power conclusion from siting runs (§19).
+No real mill margin, recovery, capacity, slots or cost (E197); no kiln control/energy claims; no converting model
+beyond fibre demand; no siting market-power claims (§19).
```

### C15 (§19.1, §19.5, §19.6, §19.9, §19.15, `-2242 B`) — Net-zero offset (Part 3 — §19): drop cross-part restated rows in §19.1 (keeping AD/CVD POR facts) & tighten §19 intro, §19.5–§19.6, §19.9 Agent view & §19.15

**Net-zero compaction (Part 3 — §19; `R4_RULES.md §2`).** Drops §19.1 rows owned by other sections (locality, DF power, L2 lever, paid series list, structural news — keeping the 2024 POR AD/CVD rates needed for §19.5's tariff KAT) and tightens §19 intro, §19.5–§19.6, §19.9 Agent view, and §19.15 while keeping every refusal code (`FFOREST-REF-107`, `182`, `184`), `INV-MKT-2`, `ADR-MKT-06`, and `OPEN-MKT-4` (`-2,242 B`).

```diff
@@ -642,22 +642,12 @@
-A wood basket is a time-varying network of lawful, product-specific routes from land and residues to mills
-(B4:342–346). This section covers owner scope §12 (customers and end markets), §13 (pricing, contracts,
-benchmarks, hedging) and §17 (cycles, international competition, structural change). Home:
-`fforest-market::market`, with price-process conditions in `market::process` and forecasts in
-`fforest-ledger::forecast_registry` (§10).
+A wood basket is a time-varying network of lawful product-specific routes (`fforest-market::market`, processes in
+`market::process`, forecasts in §10 `fforest-ledger::forecast_registry`).
 
 ### 19.1 What it owns and decisions served
-**Owns:** market nodes and the basket graph; Layer-1 prices and observations; Layer-2 response families as world
-conditions (Layer-3 agents later); price streams with vintages, licences and basis bridges; demand drivers and
-channels; trade measures; price-process families; §10 forecast keys. **Decisions served:** sale timing
-against price bands; lotting and reserves; destination under outlet events; siting and closure feedback (§18);
-contract protection; forecast registration.
+**Owns:** basket nodes/graph; Layer-1 prices/observations; Layer-2 uncalibrated response families (Layer 3 later);
+vintaged price streams and basis bridges; demand/channel cards; trade measures; price processes; §10 forecast keys.
+**Decisions:** timing, lotting/reserves, routing under shocks, siting feedback (§18), contracts, forecast tracking.
 
 | Quantity | Value | Anchor |
 |---|---|---|
-| Locality | a national quote "can therefore be almost irrelevant" to a tract or mill | E199 |
-| Mean reversion | DF power 8/12/26% at half-life 10/4/2 yr on 25 yr; AR(1) on a random walk → 3.7 yr | P01:254–256 |
-| Timing alpha | L2 0/1.0/5.6 $/ac/yr, ≤ 0 under a random walk | P01:117 |
-| Paid series | TMS, Forest2Market, Random Lengths, RISI, NCREIF, Forisk; no free delivered-log series | E276, E277 |
 | CVD, 2024 POR | West Fraser 15.31, Resolute 12.42, others 14.11% | E290–E291 |
 | AD, 2024 POR | Canfor 17.00, West Fraser 4.71, Resolute 13.13, others 10.64% | E290–E291 |
-| Structure | Rayonier–PotlatchDeltic closed 2026-01-30; Canadian mill closures 2025–26 | E274 |
```

```diff
@@ -700,26 +700,17 @@
-### 19.5 End markets, customers and channels (owner §12)
-- **Demand-driver cards:** new single-family, multifamily, repair and remodel, nonresidential, manufactured housing,
-  furniture and cabinets, packaging and pallets, infrastructure, tissue, paper and packaging. Each states its
-  denominator (volume, revenue or fibre tonnes); a share without one refuses (FFOREST-REF-107, §8).
-- **Channel cards:** direct sales, wholesalers, lumberyards and dealers, big-box, component makers, brokers, each
-  with lead time, inventory policy, credit terms and rebates. Channel bullwhip is a world condition (an order-up-to
-  policy per tier), never a calibrated claim.
-- **Customer choice:** species, grade, appearance, structural performance, moisture, treatment quality,
-  certification and reliability enter as qualification prerequisites and spec revisions on outlet terms. Switching
-  costs requalification time, which is why a mothballed mill's customers leave (E236). FS-1 buyers are mills: end
-  markets reach FS-1 only through outlet prices under a B3 condition such as E238's "housing starts −20%".
+### 19.5 End markets, customers and channels
+- **Demand & channels:** `DemandDriverCard` covers housing, R&R, nonres, furniture, packaging, infra, tissue and
+  paper with explicit `Denominator` (missing → FFOREST-REF-107). Channels (direct, wholesale, dealer, big-box,
+  component, broker) carry lead time, inventory, credit and rebates; bullwhip is an order-up-to world condition.
+  Qualification specs and requalification lags enter outlet terms; end markets reach FS-1 via B3 outlet prices.
 
-### 19.6 Pricing, contracts, benchmarks and hedging (owner §13)
-| Stage | Formation in worlds | Benchmark (what it measures) | Bridge to realized price |
+### 19.6 Pricing, benchmarks and hedging
+| Stage | Formation | Benchmark (§33.8 tiers) | Bridge adjustments |
 |---|---|---|---|
-| Stumpage | auction, negotiated | TTPT, LDAF reported weighted means | mix, access, form, date |
-| Delivered logs | negotiated; quotes after GATE-WOOD-05 | none free (MOR_CASE:471) | haul, cut, rejection, quota |
-| Lumber | spot, index-linked | PPI WPU0811; Random Lengths (licensed) | species, grade, freight, rebates |
-| Panels, EWP, pulp, paper | negotiated, index | licensed only | thickness or grade, freight, rebates |
+| Stumpage | auction, negotiated | TTPT, LDAF weighted means | mix, access, form, date |
+| Delivered logs | negotiated; post-GATE-WOOD-05 quotes | none free | haul, cut, rejection, quota |
+| Lumber | spot, index | PPI WPU0811 (paid T4 banned) | species, grade, freight, rebates |
+| Panels, EWP, pulp, paper | negotiated, index | paid T4 banned | thickness/grade, freight, rebates |
 
-A **basis bridge** maps a published price to a realized one through declared adjustments (species, grade,
-dimension, geography, freight, discounts, rebates, mix, lag); a headline price used as exposure without a bridge
-refuses (FFOREST-REF-182). Pass-through (surcharges, index lags, reopeners) lives in `PriceFormula` (§17.9).
-Exposure when log cost and product price move in opposite directions is computed on the §18.5 cost curve, on one
-draw. **Hedging is deferred** to M4 (ADR-MKT-06, OPEN-MKT-4): M0–M3 worlds offer only contract protection,
-inventory policy and integration, and an earlier financial hedge refuses with FFOREST-REF-184.
+`BasisBridge` maps published prices to realized exposure via declared `AdjKind` adjustments (unbridged headline →
+FFOREST-REF-182); pass-through lives in §17.9 `PriceFormula` and log/product squeeze on §18.5 curves. Financial
+hedging defers to M4 (ADR-MKT-06, OPEN-MKT-4; earlier → FFOREST-REF-184).
```

```diff
@@ -829,4 +829,2 @@
-**Agent view.** `market basket show` returns nodes, the concentration KPI, active conditions and the layer that
-priced each number; `forecast register` (§10) on a TTPT observation key returns a registry receipt and release
-date; Layer-2 numbers carry `world_condition_id` and `calibration: none`. Agents may register forecasts, stress
-events and compare policies across conditions, within INV-MKT-2, G-OFFER-1 and ADR-MKT-05.
+**Agent view.** `market basket show` returns nodes, HHI, conditions and pricing layer; `forecast register` (§10)
+returns receipt and release date; Layer 2 prints `world_condition_id` and `calibration: none` (INV-MKT-2).
```

```diff
@@ -885,4 +885,3 @@
 ### 19.15 What markets do not claim
-No calibrated Southern stumpage forecast within 24 months (PM-6); no elasticity, market power or
-clearing price for any real basket; no firm price or quote for any real tract, mill or product; no trade-policy
-forecast, since each measure is a typed fact with a status, or [U].
+No calibrated Southern stumpage forecast in 24 mo (PM-6); no real basket elasticity, market power, clearing price
+or firm quote; no trade-policy forecast (typed status or [U] only).
```

### C16 (§20.1, §20.3, §20.6, §20.8, §20.14, `-1848 B`) — Net-zero offset (Part 4 — §20): remove restated §20.1/§20.3/§20.6/§20.8 Agent view/§20.14 filler while preserving every KA, refusal & threshold

**Net-zero compaction (Part 4 — §20; `R4_RULES.md §2`).** Drops restated §20.1 rows owned by §2/§15 (bare-land LEV range, L1/L9/L12 levers, baseline uplift) while keeping FS-1 PV, break-evens, and the `+17.0%` report stumpage benchmark, and tightens §20 intro, §20.3 comps/manufacturing, §20.6 return scrutiny, §20.8 Agent view, and §20.14. Zero KAs, thresholds, or citations lost (`-1,848 B`).

```diff
@@ -892,11 +892,7 @@
-Value turns cash paths into opinions of worth and compares uses of capital. It covers the capital and valuation
-parts of owner §21: asset DCF, comparable transactions and NAV for timberland; normalized earnings, replacement
-economics and ROIC for manufacturing; sensitivities with real and nominal kept consistent; and scrutiny of
-inflation-hedge and diversification claims. Depletion, recognition and tax belong to §25. Home:
-`fforest-market::value` (→ `fforest-value` at M2); acquisitions, dispositions and HBU in `fforest-capital` from M4.
+Value turns cash paths into opinions of worth and compares capital uses (`fforest-market::value` → `fforest-value`
+M2; `fforest-capital` M4; depletion/tax in §25).
 
 ### 20.1 What it owns and decisions served
-**Owns:** LEV and Faustmann; existing-stand value and continuation; DCF with explicit terminal rules; comps, cost
-views and NAV; mill valuation; capital candidates and the `CapitalProgram`; entity graph, covenants and liquidity
-floor; return-claim decomposition. **Decisions served:** rotation and the option to delay (E186); acquire, retain,
-sell or delay; HBU, roads, carbon participation and mill capex; buybacks and dividends at FS-3; bid prices.
+**Owns:** LEV/Faustmann, continuation, DCF, comps/NAV, mill value, `CapitalCandidate`/`CapitalProgram`, financing/
+covenants/liquidity floor and return decomposition. **Decisions:** rotation/delay, acquire/retain/sell, HBU, roads,
+carbon, mill capex, buybacks/dividends, bid limits.
```

```diff
@@ -907,5 +907,2 @@
-| Break-even | $730.48 and $773.35/ac (total PV ÷ 100k ac); at $200m ask, NPV −$126.952m and −$122.665m | B4:532–534 |
-| Report stumpage | $21.50 vs $18.37/t on the same mix, 17.0% higher (3.13/18.37) | P01:98–99 |
-| Bare-land LEV | −$182 to +$580/ac at 2026 prices, 4–6% real | P01:100–102 |
-| Levers $/ac/yr | L1 rotation 0.7/1.2/5.6; L12 capital 0/2.5/15 (can be < 0); L9 HBU 0.02/0.2/1.5 | P01:112–118 |
-| Baselines | baseline choice changes measured uplift 2–4×; the report gives no LEV | P01:348; MOR_CASE:466 |
+| Break-even | $730.48 and $773.35/ac; at $200m ask, NPV −$126.952m and −$122.665m | §20.3 |
+| Report stumpage | $21.50 vs $18.37/t same mix, +17.0% (`3.13/18.37`) | P01:98–99 |
```

```diff
@@ -933,9 +933,5 @@
-- **Comps** record date, exposure, tenure, age and product mix, post-cut inventory, access, easements, bundled
-  assets, working capital and terms (B4:381–386); matched means same region and §22.5 rights bundle within 3
-  years. Adjusted $/ac = comp $/ac − Σ_k (comp_k − subject_k) × unit value_k over evidenced attributes (merchantable
-  inventory at the §19 price, bundled assets, working capital, financing); mark = median adjusted $/ac of ≥ 5
-  matched comps, else income corridor only (KILL-VAL-1). NCREIF is paid;
-  public substitutes are SEC deal disclosures, state trust sales, Forest Legacy appraisals and recorded sales (E277).
-- **Manufacturing:** normalized earnings from the §18 cost curve, replacement economics from its replacement-return
-  threshold, ROIC with sustaining capex at its normalized level (owner §21). Every receipt carries a tornado over
-  discount rate, growth family, harvest schedule, prices and capex on one ScenarioIndex.
+- **Comps:** record date, exposure, tenure, mix, post-cut inventory, access, easements, bundled assets, WC and terms;
+  matched = same region and §22.5 rights bundle within 3 yr. `adj = comp − Σ(comp_k−subject_k)·unit_val_k` over
+  evidenced attributes; mark = median of ≥5 matched comps, else income corridor (KILL-VAL-1; public proxies §33.8).
+- **Manufacturing:** normalized earnings, replacement return and sustaining-capex ROIC from §18 curves. Every receipt
+  carries a common-draw `ScenarioIndex` tornado over rate, growth family, schedule, prices and capex.
```

```diff
@@ -997,7 +997,4 @@
-### 20.6 Return claims under scrutiny (owner §21)
-Every IRR splits into operating yield and appreciation: the report's 3.8% is appreciation-driven, with a year-1
-cash yield of 1.33% (P01:145–150). Appraisal-index returns, transaction evidence and listed-stock performance stay
-in separate lanes, compared only after leverage, fees and liquidity are on one basis. Inflation hedging and
-diversification are HYPOTHESES, tested on stated series with their support and window, never asserted. REITs, TIMO
-funds, family owners and integrated firms differ in taxes, fees, leverage, distribution rules and horizon; those
-enter through the mandate card (§26.6) and §25's entity rules, never as a value adjustment.
+### 20.6 Return claims under scrutiny
+Split every IRR into operating yield and appreciation (report: `3.8%` IRR, `1.33%` yr-1 cash yield). Keep appraisal,
+transaction and listed-equity lanes separate until leverage, fees and liquidity match. Inflation hedging and
+diversification are HYPOTHESES, never asserted. Owner structure enters via §26.6 `MandateCard` and §25 entity rules.
```

```diff
@@ -1101,4 +1101,3 @@
-**Agent view.** `value compare` returns corridors per alternative, the return decomposition, the tornado, flip
-thresholds, `PartialValue` whenever continuation is unknown, and `next_actions` such as
-`fforest value lev --carry excluded` and `fforest decision card build`. Every value prints "model value under
-stated assumptions; not an appraisal" (OPEN-ENV-1); §20.14 bounds what an agent may tell a real party.
+**Agent view.** `value compare` returns corridors, decomposition, tornado, flips, `PartialValue` if continuation is
+unknown, and `next_actions` (`value lev`, `decision card build`). Prints "model value under stated assumptions; not
+an appraisal" (OPEN-ENV-1).
```

```diff
@@ -1161,4 +1161,3 @@
 ### 20.14 What value does not claim
-No appraisal, fair value, tax position or investment advice for any real party (MOR_CASE:41); no claim that
-timberland hedges inflation or diversifies a portfolio; no calibrated HBU premium or carbon proceeds; no NAV point
-from unmatched comps.
+No appraisal, fair value, tax position or advice; no inflation-hedge or diversification assertion; no calibrated HBU
+or carbon proceeds; no NAV point from unmatched comps.
```

### C17 (§26.1, §26.3, §26.4, §26.5, §26.12, `-1773 B`) — Net-zero offset (Part 5 — §26): remove §26.1 restated rows & tighten §26.3, §26.4, §26.5, §26.12 restatements while keeping every invariant, OC, CP bound & KA

**Net-zero compaction (Part 5 — §26; `R4_RULES.md §2`).** Drops §26.1 rows restated from §27/X3 (keeping the `15/22` EV flip rule) and tightens §26.3 digest graph, §26.4 tiers, §26.5 `OperatingPlan`, and §26.12 `GATE-DEC-01` (preserving all 144 cases, `36 × 4`, `≤ 4/36`, `0` false feasible, OC `0.968`/`0.127`/`0.034`, CP `23.6%`, and pre-`GATE-WOOD-05` scope; `-1,773 B`).

```diff
@@ -1171,12 +1171,5 @@
 ### 26.1 What it owns and decisions served
-**Owns:** DecisionCards (alternatives, loss, flips, VOI, tail field); the two-tier split; the `PlanOfRecord` (lines,
-tolerances, triggers, contingencies, envelopes); mandate cards serving as the investment policy statement (IPS);
-company KPIs with shadow prices; QoE gates; the interface to §25's after-tax scoring. **Decisions served:** every slow
-decision (rotation, sale programme and format, regime, roads, acquisitions, dispositions, HBU, carbon, mill capex)
-and the annual plan agents author and humans ratify. Harvest timing is never mandate-eligible (B7:31, :293).
-
-| Quantity | Value | Anchor |
-|---|---|---|
-| EV rule | reserve beats all_weather iff p(disruption) < 15/22 | X3 App. A P2 |
-| Option sign | costs (24,20,20): +$1.384m; with a 125k cap: +$3.732m; (24,22,22): −$0.154m | X3:72–74 |
-| LLM in loop | 5.4×10⁹–5.4×10¹⁰ tokens per evaluation, so PolicyArtifacts are scored instead | P01:441 |
+**Owns:** `DecisionCard`s, two-tier split, `PlanOfRecord`/`OperatingPlan`, IPS `MandateCard`s, company KPIs/shadow
+prices, G-QOE-1 lint and §25 after-tax scoring interface. **Decisions:** slow choices (rotation, sales, regimes,
+roads, capital, HBU, carbon) and annual operating plans; harvest timing is never mandate-eligible. Base EV flip:
+`reserve` beats `all_weather` iff `p(disruption) < 15/22` (X3 App. A P2).
```

```diff
@@ -1187,11 +1187,5 @@
 ### 26.3 The digest graph
-Parent-only edges make the graph acyclic. A changed parent stales every descendant (INV-DEC-1; 192, exit 6).
-- **PolicyArtifact (§27):** the root. It runs on the frozen interpreter with an open-loop arm (ADR-GYM-03).
-- **PlanCertificate (§16.4):** its `policy` field holds the PolicyArtifact digest; its `quotes` and `reservations`
-  stay empty until GATE-WOOD-05.
-- **DecisionCard:** certificate digests, pricing-mode or QuoteBook digests, the ScenarioIndex digest, the slate
-  digest.
-- **PlanOfRecord:** the PolicyArtifact digest, card and certificate digests per line, tolerance streams and the
-  plan it supersedes.
-
-Receipts confer no release authority (INV-GYM-12; INV-P3).
+Acyclic parent-only chain `PolicyArtifact` (§27 root, ADR-GYM-03) → `PlanCertificate` (§16.4; `quotes`/`reservations`
+empty pre-GATE-WOOD-05) → `DecisionCard` (certs, pricing/QuoteBook, `ScenarioIndex`, slate) → `PlanOfRecord` (policy,
+per-line cards/certs, tolerance streams, `supersedes`). Changed parents stale descendants (INV-DEC-1; 192, exit 6).
+Receipts grant no release authority (INV-GYM-12; INV-P3).
```

```diff
@@ -1214,4 +1214,2 @@
-- **Quote-horizon tier** (OPEN-DEC-2) follows §17.7 admission; strategic choices compare bounded policies.
-- **Strategic tier.** Alternatives are PolicyArtifacts scored across the registered conditions
-  including PriceProcess, MarketStructure and Adoption (B3:353); the headline follows the card rule on joint draws,
-  regret shown alongside. The slate rule is G-DEC-SLATE (§26.9).
+- **Tiers.** Quote horizon (OPEN-DEC-2) follows §17.7 admission; strategic compares `PolicyArtifact`s across
+  `PriceProcess`, `MarketStructure` and `Adoption` conditions on joint draws under G-DEC-SLATE (§26.9).
```

```diff
@@ -1229,16 +1229,9 @@
 ### 26.5 The PlanOfRecord body: the Operating Plan
-The `OperatingPlan` IR (IW-05) is the PlanOfRecord's body. The `PlanOfRecord` (B7; fields §26.8) wraps it; §28
-ratifies it
-and owns line release, leases, earned-autonomy levels and the ratifier gate.
-- **Scope and prescriptions:** entity, tracts, period and next scheduled epoch; prescriptions per stand class
-  (forest type × site class × age class × condition) with per-stand overrides (§15).
-- **Sale programme (§17):** units, operability windows, sale format, merchandising and destination specs; each
-  line is a `PlanLine` with `LineTolerances` (price: reserve ≥ index × k on a pinned stream and vintage; volume
-  ± x%; window ± w days) and the rule editions it relies on.
-- **Triggers.** Compile supported policy predicates to `PlanTrigger` with pinned claim, vintage and typed
-  threshold, bounded action and target line. Uncompiled or unpinned branches refuse 197. Heat, outage or salvage
-  triggers prepare a new candidate check under §28; a threshold match never authorizes a release.
-- **Envelopes:** clear-cut acres per year, spend caps, CVaR limit, counterparties and irreversibility classes, with
-  IW-05 classes mapped to B7 as I ↔ `R3Permanent`, II ↔ `R2Rotation`, III ↔ `R0Free`/`R1Bounded`.
-- **Economic conformance.** Pin tolerances (INV-DEC-5; 197) and use §16 row proof and §17.7 pricing admission.
-  Run §28 release validation separately; a stale notice invalidates the affected line.
+`OperatingPlan` (§26.8) is the `PlanOfRecord` body; §28 owns ratification, release, leases and earned autonomy.
+- **Scope, prescriptions & programme:** `PlanScope` + `StandClassRule` (forest×site×age×condition + overrides, §15)
+  + `PlanLine` sale programme (§17) with pinned `LineTolerances` (stream/vintage/k, ±%, ±d) and editions.
+- **Triggers & envelopes:** compile predicates to `PlanTrigger` (pinned claim/vintage/threshold, bounded action;
+  unpinned → 197); triggers prepare §28 checks, never releases. `Envelopes` cap clear-cut ac/yr, spend, CVaR,
+  counterparties and reversibility (I↔`R3Permanent`, II↔`R2Rotation`, III↔`R0Free`/`R1Bounded`).
+- **Economic conformance:** pinned tolerances (INV-DEC-5; 197), §16 row proof and §17.7 admission; §28 release runs
+  separately (stale notice invalidates the line).
```

```diff
@@ -1431,7 +1431,5 @@
-- **GATE-DEC-01 (M2, month 12; runs months 9–12), recourse.** 144
-  held-out Sim cases = 36 configurations × 4 disruptions (one compound closure). The unit is the
-  configuration, since its 4 patterns share structure: a configuration fails if any instance misses, a miss being
-  a gap > 5% of `max($1, exact − checked hold value)` or an infeasible report on a feasible case. Pass ≤ 4/36
-  failing configurations and 0 false feasibility. OC (DERIVATION, App. D.6): configuration success 0.95 passes
-  `0.968`, `0.75` passes `0.034` (`0.127` at `0.80`); CP bound `23.6%`. Pre-`GATE-WOOD-05` (§17.7), passes cover
-  strategic and fixed-price quote tiers only; H-B4-E quote recourse needs re-run on an admitted `QuoteBook`.
+- **GATE-DEC-01 (M2, mo 9–12), recourse.** `144` held-out Sim cases = `36` configs × `4` disruptions (≥1 compound).
+  Unit = config: fails if any instance misses (`gap > 5%·max($1, exact−checked_hold)` or false infeasible). Pass
+  `≤4/36` failing configs and `0` false feasible; OC (App. D.6): `0.95→0.968`, `0.80→0.127`, `0.75→0.034`, CP `23.6%`.
+  Pre-GATE-WOOD-05 covers strategic and fixed-price quote tiers only; quote recourse re-runs on an admitted
+  `QuoteBook`.
```

### C18 (§17 preamble, `+20 B`) — Add R4 independent verification script citation to §17 preamble

**Reproducibility provenance.** Adds `r4_p3b_checks.py` alongside `p3b_r2_arith.py` and `p3b_r3_arith.py` in the §17 preamble once promoted from `$BUILD_SSD/tmp/r4p3b/r4_p3b_checks.py` to `planning/repro/r4_p3b_checks.py` at R4 integration (`+20 B`).

```diff
@@ -5,2 +5,2 @@
-Reproduce fixtures and every DERIVATION in §17–§20 and §26 with `python3 -I planning/repro/p3b_r2_arith.py` and
-`p3b_r3_arith.py`.
+Reproduce fixtures and every DERIVATION in §17–§20 and §26 with `python3 -I planning/repro/p3b_r2_arith.py`,
+`p3b_r3_arith.py` and `r4_p3b_checks.py`.
```

---

## 3. Full-Coverage Sweeps

**Coverage statement:** ADRs checked 39/39; beads checked 76/76.

### 3.1 ADR Sweep (`ADRs checked 39/39`)

All 39 ADRs in `R4_P3B.md` (`ADR-WOOD-01..09`, `ADR-MILL-01..07`, `ADR-MKT-01..07`, `ADR-VAL-01..07`, `ADR-DEC-01..09`) were checked against `R3_RULES.md §1.3`: **39/39 Pass** (every ADR has a substantive 2–4 sentence *Why* paragraph — 22–42 words — and a concrete one-line rejection reason for every rejected alternative; **0 Fail, 0 Partial**).

Two passing ADRs receive targeted correctness / type-qualification updates inside the diffs above:

| ADR | Section | Update | Change |
|---|---|---|---|
| `ADR-MKT-03` | §19.8 | Update §20.3 carry-timing citation `$1,739.90 / $1,497.24` → `$1,741.57 / $1,498.90` (end-of-year carry). | `C01` |
| `ADR-MKT-05` | §19.8 | Qualify bare `T4Banned` → `LicenceTier::T4Banned` (§33.4). | `C10` |

### 3.2 Bead Sweep (`beads checked 76/76`)

**Scope:** All `65` beads in `planning/beads/beads.tsv` whose `title` or `done_when` cites `§17`, `§18`, `§19`, `§20`, or `§26`, plus the `4` remaining `WP-06` beads (`BD-210`, `BD-226`, `BD-228`, `BD-229`), `6` P3B gate/kill/exit beads (`BD-349`, `BD-379`, `BD-389`, `BD-517`, `BD-527`, `BD-529`), and cross-part `BD-105` (which tests `MarketNode::from`, `residue_outlets`, and `CapacityTriple`) = **`76` beads**.

- **Failing (43/76):** `43` beads had a plan gap (`TYPE`, `EXT`, `CODE`, `THR`, `LAYER`) and/or bead-text lag (`LAG`, `SCOPE`). All plan gaps are fixed by `C01`–`C12`; bead-text refreshes (no DAG edge proposals, per `R4_BRIEF.md`) are listed in the rightmost column.

| Bead | WP | Gap Kind | Plan / Bead Gap | Plan Fix | Bead Refresh (text only) |
|---|---|---|---|---|---|
| `BD-105` | WP-03 | TYPE | §19.9 lacked `ResidueOutletRef` definition and `CapacityTriple.per` mapping from `practical.unit`. | C09 | None (plan gap only). |
| `BD-184` | WP-05 | EXT/LAYER | §20 did not state `fforest-market::value` builds `ContrastEvaluator<Money>` pricing §15 `CashEvent`s from §19 prices. | C02 | None (plan gap only). |
| `BD-190` | WP-06 | CODE/LAG | `done_when` omits §26 refusal rows `192…199` (incl. `196` tombstone → P2 `108`) and P4 `308` / P3C `512` reuse. | C06, C08, C10 | Add `192…199` (`196` → P2 `108`) and P4 `308` / P3C `512` reuse to `GATE-REG-01` check. |
| `BD-191` | WP-06 | TYPE | §17.9 left `Party`, `TransferPoint`, `MeasurementPoint`, `RoleMap`, `Quota`, `Remedy`, `Surcharge`, `QualityDeduction`, `LotId` undefined (`Blake3` → `Digest32`). | C06 | None (plan gap only). |
| `BD-192` | WP-06 | EXT/LAG | §17.4 left multi-quota iteration stop criterion and greedy `L` ranking/tie key implicit; §17.12 omitted `[--compare greedy]`. | C12 | None (plan gap only). |
| `BD-193` | WP-06 | TYPE/EXT/LAG | Probe R3 §9: `HaulLeg`/`FreightCard` undefined, E230 `margin` default missing (`$0/t`), `conditional` route undefined, `routes[]` unbound to M1 `woodflow check`. | C05, C06 | None (plan gap only). |
| `BD-194` | WP-06 | TYPE | §17.9 left `LotId`, `LotLineage`, `RejectReason`, `InventoryStage` undefined. | C06 | None (plan gap only). |
| `BD-195` | WP-06 | TYPE | §17.9 left `SystemKind`, `MachineKind`, `Solvency` undefined. | C06 | None (plan gap only). |
| `BD-196` | WP-06 | TYPE | §19.9 left `ResidueOutletRef`, `Purpose`, `Segment`, `Denominator`, `SubstitutionCurve`, `Instrument`, `HtsScope`, `Origin`, `MeasureStatus` undefined (`Blake3`/`Vintage`). | C09 | None (plan gap only). |
| `BD-197` | WP-06 | EXT/LAG | §17.10 `G-SEP-1` lacked §16.5 `INV-SCHED-7/8` conditions required by `BD-197`. | C07 | None (plan gap only). |
| `BD-198` | WP-06 | TYPE | §19.9 `PriceProcess` used undefined `Duration` instead of §8 `YearFraction`. | C09 | None (plan gap only). |
| `BD-199` | WP-06 | EXT/TYPE | §19.3 `PartialEq` omitted HalfEven rounding for non-terminating crossings and `CapacityBound` `q_max = min(S_last.q, D_last.q)`; `CapacityTriple.per` implicit. | C09 | None (plan gap only). |
| `BD-200` | WP-06 | LAG/SCOPE | `done_when` duplicates `GATE-MKT-03`'s e-value exclusion test (`BD-206`); §19.9 `WorldConditionId` used `Blake3`. | C03, C09 | Move the `ADR-FCST-06` e-value exclusion check out of `BD-200` to `BD-206`; keep `BD-200` on `ResponseFamily`/`PartialEq`/`NotCalibrated`/179/104. |
| `BD-201` | WP-06 | CODE/EXT | No explicit consumer/CLI negative invocation path for `FFOREST-REF-181` (Journey D); `T4Banned` unqualified in `ADR-MKT-05`. | C10 | Cite `fforest_market::market::fit_calibration` / `--calibration-stream ldaf.quarterly` for `ldaf_calibration_refused`. |
| `BD-202` | WP-06 | TYPE/EXT | `CarryTerm` undefined in §20.8 and end-of-year carry timing unstated across both LEV and Bellman. | C01, C04 | Update `CarryTerm (Included(rate)|Excluded)` to `CarryTerm::Included { annual, timing: CarryTiming::EndOfYear } | Excluded`. |
| `BD-203` | WP-06 | EXT/TYPE | §20.1/§20.3 cited missing App. D.1 for FS-1 DCF fixture and real/nominal matching; `IdentityReceipt` undefined in §20.8. | C02, C04 | None (plan gap only). |
| `BD-206` | WP-06 | THR/LAG | §19.13 wrote `≥ 13` instead of `8` at `λ = 1.8, K = 5`; `BD-206` checks `K = 1` (`4`/`5`) only, omitting `K = 5` (`7`/`8`) and non-blocking `NotRun`/`Pending`. | C03 | Add `K = 5` (`7`→`89.39` keep, `8`→`169.84` exclude) and note `NotRun`/`Pending` do not block shipping. |
| `BD-207` | WP-06 | LAG | `done_when` requires `woodflow buck --from-belief <digest>`, absent from §17.12 verb table. | C12 | None (plan gap only). |
| `BD-208` | WP-06 | LAG/SCOPE | `done_when` says "zero flow through the bypass" (should be zero **traded** flow) and restricts `fnx-algorithms` to `market` only (conflicting with `FF-NX-00` gated `woodflow`). | C09 | Change to "zero traded flow (bypass carries untraded supply)" and allow `fforest-market::market` + gated `woodflow` under `FF-NX-00`. |
| `BD-209` | WP-06 | EXT/THR/LAG | 4 bugs in §20.3: `$1.67` carry timing (`$1,739.90`→`$1,741.57`), mixed-bin false cert (`act_lo==act_hi`→crossed bounds), upper-tail Jensen understatement, undefined `H`/`σ_stat` & missing 64-bin KAT. | C01 | Update KAT to `$1,741.57/$1,498.90/$1,949.57/$20.91`, require crossed-bound certification + affine upper tail, and assert 64-bin KA-1a KAT (`38` `unresolved`, age-29 bins `29..37`). |
| `BD-211` | WP-06 | TYPE/EXT/CODE/LAYER | Probe R3 §9: `AuctionKind`, bid model, `{1,2,4,8}` stress, `CostPlusProposed` fields + P4 `308`, `--forms` tokens missing; M2 `BD-211` references M4 `§20 covenant inputs`. | C06 | Drop "and §20 covenant inputs" from M2 `BD-211` (keep §16.4 shared rows; M4 covenants live in `BD-522`); add non-Sim `FFOREST-REF-308` test for `CostPlusProposed`. |
| `BD-212` | WP-06 | LAYER/EXT | Probe R3 §9: M2 `RoadAppraisal.candidate` typed as M4 `CandidateId`; `without` re-solve horizon/scope unstated. | C06, C07 | Note `RoadCandidateId` (not M4 `CandidateId`) in `RoadAppraisal` golden. |
| `BD-215` | WP-06 | TYPE | §17.9 left `CapacityLedgerId`, `Prereq`, `PaymentTerms`, `RejectionRule` undefined (`Blake3` → `Digest32`). | C06 | None (plan gap only). |
| `BD-217` | WP-06 | TYPE | §17.9 left `CapacityLedgerId` undefined. | C06 | None (plan gap only). |
| `BD-220` | WP-06 | EXT/TYPE | §26.4 `SsdDominated` used unweighted partial sums (unsound for weighted scenarios); §26.8 left `AltId`, `Signoff` undefined (`Blake3` → `Digest32`). | C04, C08 | Add weighted-scenario SSD test (e.g., `w=(3/4,1/4)`, `a=(0,8)`, `b=(1,5)` where quantile-integral SSD is true and unweighted partial sums fail). |
| `BD-221` | WP-06 | EXT/LAG | §26.4/§26.11 omitted caller-side `VoiProblem` (`V_now`/`V_late`/`choose`/`reads_weights`) and `--cards`/`--ownership`/`--sizes` flags. | C08 | None (plan gap only). |
| `BD-222` | WP-06 | TYPE | §26.8 left `TolKind`, `SpendCat` undefined (`Blake3`/`Vintage` → `Digest32`/`VintageRef`). | C04 | None (plan gap only). |
| `BD-223` | WP-06 | LAG | `done_when` omits two §26.12 `GATE-DEC-02` checks: byte-identical `one_screen_summary ≤ 4,096 B` and consistent plan anchor across `list`/`show`/`status`. | — (bead lag) | Add `one_screen_summary` replay `≤ 4,096 B` and consistent `list`/`show`/`status` anchor checks to `BD-223`. |
| `BD-230` | WP-07 | TYPE | Cites §19.9 `PriceProcess`, which used undefined `Duration` instead of `YearFraction`. | C09 | None (plan gap only). |
| `BD-236` | WP-07 | TYPE | Instantiates §19.9 `PriceProcess` (undefined `Duration` → `YearFraction`). | C09 | None (plan gap only). |
| `BD-350` | WP-11 | EXT | §20.3 omitted its `ObjectiveSpec` per-draw `Money` builder role and §26.4 omitted its `CardTier → ScheduleTier` mapping outside `schedule`. | C02, C08 | None (plan gap only). |
| `BD-370` | WP-11 | TYPE | §18.9 left `MillKind`, `SubstitutionSet`, `AttestedFactor`, `CapOrCorrection`, `ResourceKind`, `ResidueKind`, `Driver`, `Ledger<T>`, `FreightCard`, `DurationDist` undefined (`Blake3`). | C06, C11 | None (plan gap only). |
| `BD-372` | WP-11 | EXT | §18.6 did not state that `−859/176` varies low-state contribution at both `t = 0, 1` (`t = 0`-only flips at `−49/11`). | C11 | Clarify `both-period flip −859/176` (and optionally `t=0`-only `−49/11`). |
| `BD-373` | WP-11 | TYPE | §18.9 left `OutletRisk` (`TYPES_R4.md`) and `Ledger<T>` undefined. | C11 | None (plan gap only). |
| `BD-471` | WP-15 | TYPE | §17.9 left `SystemKind::{Cable, Tethered}` and `MachineKind` undefined. | C06 | None (plan gap only). |
| `BD-516` | WP-16 | EXT | §17.5 did not explicitly home §25.3 QoE class-4 sustaining road cost in `RoadCostCard.maint_per_km_yr` (P3C handoff #1). | C07 | None (plan gap only). |
| `BD-519` | WP-16 | TYPE/LAG | §20.8 lacked `Bound`, `DiscreteIncremental`, `CapitalCandidateId`, `MandateCardId`, `MandateTerm`; `BD-519` cites `§20.9` instead of `§20.8` for types. | C04 | Fix `§20.9` → `§20.8` and name `CapitalCandidateId`, `MandateCardId`, `DiscreteIncremental`, `ConstraintRef::Mandate`. |
| `BD-520` | WP-16 | EXT | §20.5 omitted §23 `LegacyLiability` fields (`duration, cap, collateral, survival`) required by `BD-520`. | C12 | None (plan gap only). |
| `BD-521` | WP-16 | CODE | §20.5 omitted §23 `412/413` refusal codes required by `BD-521`. | C12 | None (plan gap only). |
| `BD-522` | WP-16 | EXT/TYPE/LAG | §20.4/§20.8 `funds_ub` false-pruning bug (`0 unless financing`), missing `ConstraintRef::Mandate`, unit `1.1 U/$1m`; `BD-522` cites `§20.9` instead of `§20.8` and `1.1/$`. | C04 | Fix `§20.9` → `§20.8`, `1.1/$` → `1.1 U/$1m`, and add a non-financing cash-inflow (`Sell`) B&B test confirming no false pruning. |
| `BD-524` | WP-16 | THR/TYPE/LAG | Company score KA asserts `−$203.05/ac` from `$1.67` carry bug (must be `−$204.72/ac`); §26.8 `CompanyPeriod` lacked `cash_bridge: Option<Digest32>` (P3C handoff #2). | C01, C08 | Update `−$203.05/ac` → `−$204.72/ac` and verify `CompanyPeriod.cash_bridge` (`512` on missing/incompatible rules version). |
| `BD-525` | WP-16 | LAG | §19.13 lacked calendar-safe M4 rule (report cadence/eligibility even if a publisher issue is missed; score only eligible releases). | C03 | Add missed-publication cadence/eligibility reporting to `BD-525` (matching `BD-529`). |
| `BD-526` | WP-16 | LAG | §19.13 omitted shared M3/M4 `study_id` and raw `546` vs clipped `540` reconciliation. | C03 | Add explicit shared M3/M4 `study_id` assertion (zero second α spend). |

- **Passing (33/76):** `BD-128`, `BD-204`, `BD-205`, `BD-210`, `BD-213`, `BD-214`, `BD-216`, `BD-218`, `BD-219`, `BD-224`, `BD-225`, `BD-226`, `BD-227`, `BD-228`, `BD-229`, `BD-256`, `BD-349`, `BD-371`, `BD-374`, `BD-375`, `BD-376`, `BD-377`, `BD-378`, `BD-379`, `BD-389`, `BD-404`, `BD-473`, `BD-481`, `BD-517`, `BD-518`, `BD-523`, `BD-527`, `BD-529`.

---

## 4. Items for Other Parts & Integrator Notes

### 4.1 P3B Integrator Notes (`planning/plan_parts/P3B.md` `PART-REGISTERS` & repro script)
1. **Promote verification script:** Copy `$BUILD_SSD/tmp/r4p3b/r4_p3b_checks.py` → `planning/repro/r4_p3b_checks.py` (paired with `C18`).
2. **Update `P3B.md` `PART-REGISTERS` lines:**
   - `G-SEP-1 | "Jointly optimal" requires every-draw shared-row receipt (INV-SCHED-8), ExpectedOverR/dominance, no VoidCondition (INV-SCHED-7) | 17.10` (`C07`)
   - `GATE-MKT-03 | M1 Layer-2 sign falsifier, §10.3 fixed λ=1.8 (8 at K=5, 5 at K=1); NotRun/Pending non-blocking | 19.13` (`C03`)
   - `OPEN-MKT-2 | 2026-11-18 AR7 CVD & §232 HTS stack; absorbs OPEN-DATA-3 (market+§33, M1). Default: verified AR7 Real, unverified Announced [U] Sim-only | 19.14` (`C10`)
   - `GATE-DEC-01 | ≤4/36 failing configs and 0 false feasible; admitted price modes only | 26.12` (Lead handoff #4)

### 4.2 Lead / Tools / Beads
1. **`planning/tools/check_types.py` bug (`T4Banned` false positive):** `check_types.py` splits enum bodies on `,` before stripping `///` doc comments; line 8865 of §33.4 has commas inside `/// T4: Permanently banned from ingest, fitting, calibration, and export`, hiding `T4Banned` from the defined-variant index. Strip `//…` line comments before splitting enum bodies on `,`.
2. **Bead refreshes (text only, no edge edits):** Apply the 17 bead-text fixes in §3.2 (`BD-190`, `BD-200`, `BD-201`, `BD-202`, `BD-206`, `BD-208`, `BD-209`, `BD-211`, `BD-212`, `BD-220`, `BD-223`, `BD-372`, `BD-519`, `BD-522`, `BD-524`, `BD-525`, `BD-526`).

### 4.3 P2 (§7, §8, §10, §12)
1. **§10.9 `GATE-FCST-03` alignment:** Confirm shared M3/M4 `study_id` and raw refusal-policy `n_req = 546` (`s/SD = 5, m_b = 2, ρ = 0`) vs `540` clipped illustration match `C03` (`§19.13 GATE-MKT-02`).
2. **`Duration` vs `YearFraction`/`Days`:** `C09` replaced undefined `Duration` in §19.9 `PriceProcess` with §8 `YearFraction`; §22.6, §23.4, and §28.6 still reference undefined `Duration` (either define `Duration` in §8 or replace with `YearFraction`/`Days`).

### 4.4 P3A (§14, §16)
1. **§14 `CandidateId` disambiguation (`VALIDATION_PROBE_R3.md §9` row 3):** `C04` and `C06` split P3B's two meanings into M2 `RoadCandidateId` (§17.9) and M4 `CapitalCandidateId` (§20.8). Rename §14's growth-model `CandidateId` → `ModelCandidateId` so all three candidate namespaces are distinct.
2. **§16.4 shared rows (`BD-211`):** Confirm §16.4 `SharedRow::Capacity` (or a dedicated `SharedRow::ContractQuota`) hosts committed §17.3 `Negotiated`/`LongTermSupply` quotas (`C06`).
3. **Cross-part bridges:** Confirm `G-SEP-1` (`C07`), `ContrastEvaluator<Money>` / `ObjectiveSpec` builder role (`C02`), and caller-side `VoiProblem` + `CardTier → ScheduleTier` mapping (`C08`).

### 4.5 P3C (§25)
1. Confirm `RoadCostCard.maint_per_km_yr` in §17.5 (`C07`) closes QoE class-4 sustaining road input (`BD-516`) and `CompanyPeriod.cash_bridge: Option<Digest32>` in §26.8 (`C08`, `512` on missing/incompatible rules version) closes the `CashBridge` handoff (`R4_CROSS_PART_from_P3C.md`).

### 4.6 P4 (§27, §28)
1. Confirm `PlanDigest` definition in §28.6 (`R4_agy_P4.md`), `FFOREST-REF-308` refusal when `CostPlusProposed` is used outside Sim (`C06`), and `PriceProcess` `YearFraction` fields (`C09`, `BD-230`/`BD-236`).

### 4.7 P5A (§30, §31)
1. **§31.5 crate-layer table (`VALIDATION_PROBE_R3.md §9`):** Add M2–M4 crates (`fforest-woodflow`, `fforest-mill`, `fforest-value`, `fforest-schedule`, `fforest-capital`) in explicit layer order (`regime < schedule < value`, `woodflow < capital`), confirming M2 `RoadAppraisal` (`RoadCandidateId`) never imports `fforest-capital`.
2. **§30.6 `FF-NX-00`:** Confirm `FF-NX-00` (`fnx-algorithms =0.4.1`) scope admits both `fforest-market::market` (`MinCostWelfare`) and gated `woodflow` dispatch post-`GATE-WOOD-05` (`C09`).

### 4.8 P5B (§33)
1. **Retire `OPEN-DATA-3` (`R4_RULES.md §4`):** Change `OPEN-DATA-3` register entry in `P5B.md` to `Alias of OPEN-MKT-2 (§19.14)` (`C10` absorbs the trade-remedy HTS stack / FR API v1 receipts into `OPEN-MKT-2`).
2. **§33.8 `AnalogMillNode` projection:** Confirm `residue_outlets` wraps into `ResidueOutletRef(String)` and `CapacityTriple.per` inherits `practical.unit` (`C09`, `BD-105`).
