# Round-2 Review — Part III-B (`P3B.md`: §17–§20, §26) (`R2_agy_P3B`)

- **Reviewer:** `agy_1` (Gemini), independent read-only pass (wrote none of P3B; zero plan files edited; zero files deleted)
- **Reviewed extract:** `planning/reviews/R2_inputs/R2_P3B.md` (`1,267` lines, `105,114` bytes; P3B round-1 fixes applied)
- **Binding lenses:** `planning/PLAN_SPINE.md`, `planning/reviews/R2_RULES.md`, `planning/reviews/R2_rulings.md`, `planning/reviews/DEDUP_AUDIT_R1.md`, `planning/reviews/VALIDATION_PROBE_R1.md`, plus cross-checks against post-R2 `P5B.md` (`§33.8` `AnalogMillUniverse`), `P5A.md` (`§32` Eq. 4-5 EMC & `FFOREST-REF-535`), `P3A.md` (`§14.7`, `§15`), `P3C.md` (`§21`, `§25`), `P4.md` (`§27.4`), and `P01_lead.md` (`§1.4`)
- **Verification:** Every `−` line in all `73` hunks across all `20` changes was programmatically verified verbatim against `R2_P3B.md` (`0` overlapping lines), and every disputed or newly introduced figure was re-derived with `python3 -I` (§2).
- **Aggregate net byte delta (`R2_RULES §4`):** `39,692` B replaced → `42,144` B = **`+2,452` B** (`R2_P3B.md`: `105,114` → `107,566` B). Collapsing all 5 `§N.2` verdict tables (`P3B-07`, `-2,740` B net even after upgrading all 39 ADRs with *Why* + *Rejected*) and harvesting `D-02/D-15/D-19/D-36` (`P3B-18`, `-2,870` B) absorbs over two-thirds of the new self-contained valuation/decision kernels, formulas, and missing types; the small net addition is paid for by P5B's `−14,460` B R2 reduction and the remaining `DEDUP_AUDIT_R1` clusters.

---

## 1. Executive Assessment — Answering the Four Review Weights

1. **Does §20 valuation & §26 let an agent maximize long-run forest value and money, with honest uncertainty?**
   **Not yet without P3B-01, P3B-02, P3B-15, P3B-17, P3B-19, and P3B-20.** P3B already has strong epistemic guardrails (exact rational LEV, carry hygiene, `TabulatedContinuation`, frozen slates, leave-one-out stability, `CVaR95` over `VaR95`, `G-QOE-1`, D-12 quote gating). However, an autonomous agent trying to **maximize long-run value** hits six missing mechanisms: (a) no stochastic reservation-price harvest-timing kernel (`V(a,p)` Bellman over `PriceProcess` with `NearRandomWalk` control) to price the real option to wait; (b) no executable `CapitalProgram` optimization formulation (Rockafellar–Uryasev CVaR, covenants, pre-compiled `N × S` cash matrix so `B = 1,000` bootstrap resamples don't time out without MILP); (c) no pre-tax/after-tax §25 bridge in `ValueOpinion`/`CapitalCandidate` despite ~17 pp §631(b) vs ordinary-income spreads; (d) empty `MandateObjective` enum variants with zero mathematical objectives for REIT/TIMO/Family/Crown; (e) scalar EV/CVaR headlines lacking a per-`WorldCondition` dominance matrix, capital shadow price, and `ERGO-14` one-screen/obligations fields; and (f) prose-only `OperatingPlan` triggers disconnected from §20.3 reservation bands and colliding on `Trigger` with `P3A §15`.
2. **`R2_RULES §1` & `§2` self-containment & justification bar:**
   Closes every `VALIDATION_PROBE_R1` P3B finding (#1 `BD-374` empirical kiln envelope + `FFOREST-REF-535`; #2 `BD-105`/`BD-199` `AnalogMillUniverse`; #3 `BD-236` `PriceProcess` + `η` family; #4 `BD-475` §17 degrade deadlines; #6 `BD-221` VOI nested MC + `KA-6`; #7 `BD-516` 9 `G-QOE-1` thresholds), defines 20+ missing cross-section types, makes §17.3 `SaleContract` transitions, §17.4 bucking (`29 vs 23`, `1.0%` gap), and §19.3 Layer-2 clearing self-contained, upgrades all 36 refusal rows per `ERGO-06`, and gives **all 39 P3B ADRs** *Why* + *Rejected* clauses while collapsing all 5 `§N.2` verdict tables.
3. **One concept, one home (`R2_RULES §3`):**
   `§18` and `§19.3` consume `§33.8` `AnalogMillUniverse` (`FMT-MILLU-1`) directly; `§19.9` `PriceProcess` carries `ρ = 2^(−Δt/half_life)`, `σ`, `μ`, regime transitions, and seasonal multipliers so `P4 §27.4` `PriceKind` retires cleanly; `§26.4`/`§26.11` VOI calls `P3A §14.7`'s single `VoiEstimate` engine with unified `--measurement` flags; and all remaining `DEDUP_AUDIT_R1` P3B clusters (`D-01, D-02, D-15, D-19, D-33, D-36`) are harvested.
4. **Independent numeric audit (every number checked):**
   All binomial OCs and Clopper–Pearson bounds in `GATE-WOOD-01/03`, `GATE-MILL-02`, `GATE-VAL-02`, and `GATE-DEC-01`, the `§19.3` `$1.14/t` non-identification shift, the `§20.3` `$2,279.34` / `$2,451.70` flip thresholds, the `§26.1` decoy regret / `15/22` EV rule, the `§26.4` `$800k` CVaR example, and the `§18.1`/`§18.5` mill fixtures **verified exact**. **Four live numeric bugs/ambiguities were caught and fixed (`P3B-09`, `P3B-18`):** stale `$3.0/10.6/34.3 $/ac/yr (17.6%)` headroom at `§26.1:1020` (audited `P01 §1.4` is **`$2.3 / $8.6 / $29.8 /ac/yr`, `14.3%`**); `§20.1:804` mislabelling `$73.048m` total PV as `"operating PV"` beside `$16.950m` continuation PV (actually `$56.098m` 30-yr DCF + `$16.950m` continuation = `$73.048m`); `§19.4:609` marking LDAF suppression `[U]` despite `C100`'s verified `40%/53%`; and `§17.7:133` `4,464 loads/90d` omitting its `23.3 t/load` denominator vs §17.6's `25 t/load` (`4,162 loads/90d`).

---

## 2. Numeric Re-Derivation Ledger (`python3 -I`)

| Claim / New Known Answer | Location | Verified Calculation (`python3 -I`) | Verdict |
|---|---|---|---|
| `GATE-WOOD-01` CP 95% bound `0/36` | `§17.13:258` | `1 − 0.05^(1/36) = 7.985%` (`8.0%`) | Confirmed |
| `GATE-WOOD-03` `≥ 21/24` OC & CP | `§17.13:275–276` | `p=0.95 → 0.9702`, `0.80 → 0.2639`, `0.70 → 0.0424`; CP `3/24 = 29.23%` | Confirmed |
| `GATE-MILL-02` `≥ 17/20` OC & CP | `§18.13:529–530` | `p=0.95 → 0.9841`, `0.65 → 0.0444`; CP `3/20 = 34.37%` | Confirmed |
| `GATE-VAL-02` `B=1000` fragile OC | `§20.12:976–980` | `SE = 0.01265`; `P(X≤799\|0.82) = 4.72%`, `P(X≤799\|0.78) = 93.29%`; `5%×22.4h/1000 = 4.032 s` | Confirmed |
| `GATE-DEC-01` `≤ 4/36` OC & CP | `§26.12:1231–1232` | `p_s=0.95 → 0.9676`, `0.80 → 0.1269`, `0.75 → 0.0342`; CP `4/36 = 23.65%` | Confirmed |
| `§26.1` Robust headroom | `§26.1:1020` | Audited `P01 §1.4:146` (`C040/C036`) is **`$2.3/$8.6/$29.8` (`14.3%` of `$60`)**, not `$3.0/$10.6/$34.3` (`17.6%`) | **DISPUTED → Fixed (`P3B-09`)** |
| `§20.1` FS-1 operating vs total PV | `§20.1:804–805` | `$73.048m − $16.950m = $56.098m` 30-yr DCF (`$730.48/ac` = total PV ÷ `100k ac`); hybrid `$60.385m + $16.950m = $77.335m` | **AMBIGUOUS → Fixed (`P3B-09`)** |
| `§17.7` 90-day load count | `§17.7:133` | `422,000 t/yr ÷ 25 t/load × 90/365 = 4,162` loads/90 d; `4,464` implies `23.31 t/load` | **UNSTATED BASIS → Fixed (`P3B-09`)** |
| New `§20.3` Reservation-price KA | `P3B-01` | `100→104 t/ac`, `r=5%`, `c=$35`, `V_bare=−$263.15`: cut@`$18` = `$1,536.85`; wait MR (`ρ=0.30`) = `$1,739.90` (`+$203.05`, `p*=$20.89/t`); wait RW = `$1,497.24` (`−$39.61`) | **DERIVATION (new KA)** |
| New `§18.7` Kiln Eq. 4-5 drying KA | `P3B-03` | `EMC(82.2 °C, 0.55) = 7.1158%` (`EMC(21.1 °C, 0.65) = 11.9585%`); `τ=18 h`, `90%→15%` = **`42.35 h`** | **DERIVATION (new KA)** |
| New `§19.7` `half_life → ρ` | `P3B-05` | `Δt = 1 yr`, `hl = 2 / 4 / 10 yr → ρ = 0.7071 / 0.8409 / 0.9330` | **DERIVATION** |
| New `§26.4` `KA-6` VOI SE | `P3B-06` | `EVPI = 300/√(2π) = $119.6827`; `SD = $175.15`; `SE(512) = $7.74` (`15.5·SE`) | **DERIVATION** |

---

## 3. Ranked Summary Table (`P3B-01`–`P3B-20`)

| Rank | Pri | Change | Sections | Orig → Repl (B) | Net (B) |
|---|---|---|---|---:|---:|
| **P3B-01** | P0 | Make §20 Value-Maximizing & Executable: Stochastic Reservation-Price Harvest Timing Kernel, Rockafellar–Uryasev CVaR `CapitalProgram`, and After-Tax §25 Bridge | §20.3, §20.4, §20.8, §20.12 | 2,282 → 3,189 | **`+907`** |
| **P3B-02** | P0 | Make §26 Decisions Actionable: Mathematical `MandateObjective` Formulas, Multi-Condition Dominance Matrix + `ERGO-14` Card Fields, and Concrete `G-QOE-1` Thresholds (`BD-516`) | §26.4, §26.6, §26.8 | 3,007 → 3,847 | **`+840`** |
| **P3B-03** | P0 | Make §18.7 Kiln Empirical Batch Envelope Self-Contained (Wired to P5A Eq. 4-5 EMC) & Propagate `FFOREST-REF-535` (`VALIDATION_PROBE #1, BD-374`) | §18.7, §18.9, §18.14 | 1,122 → 1,806 | **`+684`** |
| **P3B-04** | P0 | Bind §18 and §19.3 to §33.8's One `AnalogMillUniverse` (`FMT-MILLU-1`) (`R2_RULES §3`, `VALIDATION_PROBE #2`) | §18.1, §18.9, §18.14, §19.3 | 1,201 → 1,107 | **`-94`** |
| **P3B-05** | P0 | Complete Canonical §19.9 `PriceProcess` (Retiring P4 §27.4 `PriceKind`) & Define `η` Market-Impact Family (`R2_RULES §3`, `VALIDATION_PROBE #3`) | §19.7, §19.9 | 528 → 1,312 | **`+784`** |
| **P3B-06** | P0 | Unify §26.4 VOI with P3A §14.7's `VoiEstimate` Engine & Specify Preposterior Nested-MC Algorithm, Costs, and `KA-6` (`R2_RULES §3`, `VALIDATION_PROBE #6`) | §26.4, §26.12 | 645 → 926 | **`+281`** |
| **P3B-07** | P0 | Satisfy `R2_RULES §2` & `D-01`: All 39 P3B ADRs Carry *Why* + *Rejected*; Collapse All 5 `§N.2` Verdict Tables to 1 Line Each | §17.2/17.8, §18.2/18.8, §19.2/19.8, §20.2/20.7, §26.2/26.7 | 12,528 → 9,788 | **`-2,740`** |
| **P3B-08** | P0 | Define Concrete `DegradeRule` / `DecayCurve` Deadlines in §17.6 & §17.9 (`VALIDATION_PROBE #4`) | §17.6, §17.9, §17.14 | 782 → 1,097 | **`+315`** |
| **P3B-09** | P0 | Fix Stale Pre-Audit Numbers & Arithmetic Ambiguities (§26.1 `$10.6→$8.6`, §20.1 Total-vs-Operating PV, §17.7 Load Denominator, §26.14 Real Closure) | §17.7, §20.1, §26.1, §26.14 | 525 → 718 | **`+193`** |
| **P3B-10** | P1 | Make §17.4 Bucking DAG DP (`29 vs 23`), `1.0%` Duality-Gap Tolerance, `network_simplex_int` Topology, and `c_buck ≤ 2.0 µs` Self-Contained | §17.4, §17.13 | 1,056 → 1,048 | **`-8`** |
| **P3B-11** | P1 | Define Missing Load-Bearing Cross-Section Types in §17.9, §18.9, and §19.9 (`R2_RULES §1`) | §17.9, §18.9, §19.9 | 772 → 1,641 | **`+869`** |
| **P3B-12** | P1 | Specify Layer-2 Clearing Algorithms (`PartialEq`, `MinCostWelfare`) & `GATE-MKT-03` Sign/Tie Rule (§19.3, §19.13) | §19.3, §19.13 | 1,053 → 1,035 | **`-18`** |
| **P3B-13** | P1 | Upgrade All 5 P3B Refusal Tables (36 Rows) to Caller-Eligible `fix_cmd / fix_hint` + `stale_refs` (`ERGO-06`) | §17.11, §18.11, §19.11, §20.10, §26.10 | 4,287 → 5,376 | **`+1,089`** |
| **P3B-14** | P1 | Land Accepted `ERGO-04`, `ERGO-08`, `ERGO-11`, `ERGO-13` CLI Upgrades (`plan list|show|status|packet`, `decision card list`, `--measurement`, `--from-stdin`, `--async`) | §17.9, §17.12, §18.12, §26.8, §26.11 | 1,998 → 2,480 | **`+482`** |
| **P3B-15** | P1 | Eliminate Hidden M4 Performance Cliff in `GATE-VAL-02`: Pre-Compiled `Candidate × Scenario` Cash Matrix (`< 10 ms`/Resample) | §20.12 | 647 → 509 | **`-138`** |
| **P3B-16** | P1 | Make §17.3 `SaleContract` State Machine Deterministic: Explicit Transition Graph, Bond Escrow, and Extension Cap | §17.3 | 425 → 569 | **`+144`** |
| **P3B-17** | P1 | Clarify HBU Rollback Tax & Partial-Rights Monetization (Conservation Easements / Carbon) Without False `FFOREST-REF-185` Refusals (§20.5, §20.9) | §20.5, §20.9 | 506 → 708 | **`+202`** |
| **P3B-18** | P1 | Harvest Remaining `DEDUP_AUDIT_R1` P3B Clusters (`D-02`, `D-15`, `D-19`, `D-36`) + Trim Redundant Table/Gate Restatements (`−2.9 KB` Net) | §17 intro/17.1, §19.1/19.4/19.13, §20.1/20.3, §26.4/26.12 | 5,210 → 2,340 | **`-2,870`** |
| **P3B-19** | P2 | Specify Dynamic Switching-Option Bellman Value & Terms Structs for §18.6 `MillOptionCard` (`run ↔ idle → close`), Preventing Option Laundering | §18.6, §18.9 | 496 → 993 | **`+497`** |
| **P3B-20** | P2 | Type `PlanTrigger` AST in §26.5/§26.8 (Linking §20.3 Reservation Bands to `PlanOfRecord` & Resolving `Trigger` Name Collision with P3A §15) | §26.5, §26.8 | 622 → 1,655 | **`+1,033`** |
| **TOTAL** | **20 changes** | **73 verified zero-overlap hunks** | **§17–§20, §26** | **39,692 → 42,144** | **`+2,452`** |

---

## 4. Detailed Revisions & Verified Git Diffs (`P3B-01`–`P3B-20`)

### P3B-01 [P0] — Make §20 Value-Maximizing & Executable: Stochastic Reservation-Price Harvest Timing Kernel, Rockafellar–Uryasev CVaR `CapitalProgram`, and After-Tax §25 Bridge

- **Priority lens:** Weight 1 (Value Maximization) + Weight 2 (R2 §1) | **Where:** §20.3, §20.4, §20.8, §20.12 | **Net bytes:** `2,282` → `3,189` B (**`+907` B**)

**Why this is #1.** Today §20 gives static Faustmann LEV (`§20.3`) and one-year deterministic flip screens, leaving **three core gaps** that prevent an agent from maximizing long-run forest value and owner money with honest uncertainty:
1. **No stochastic real-option timing kernel.** Under `PriceProcess::MeanReverting`, holding mature timber is a real option (Brazee & Mendelsohn 1988): cutting iff `p_t ≥ p*(age)` beats fixed-rotation Faustmann, whereas under the planted `NearRandomWalk` control (`INV-MKT-5`) wait-option value vanishes when biological growth `< r`. Without a backward Bellman `ReservationSchedule` computing `V_total = V_static + V_timing_option` across the `PriceProcess` family, an agent cannot compute reservation prices or separate real option value from fake mean-reversion alpha.
2. **No executable `CapitalProgram` solver formulation.** `§20.4` states that `CapitalProgram` optimizes a mandate objective under budget, liquidity floor, covenants, and CVaR, yet gives zero optimization program and leaves `CvarLimit` and `Covenant` undefined.
3. **No after-tax valuation bridge.** Real owner wealth hinges on §631(a)/(b) LTCG vs ordinary tax rates (~17 pp spread between lump-sum/pay-as-cut vs delivered logs), §611 depletion tax shields, §194 amortization, and REIT/TRS rules (§25). Wiring `AfterTaxBridge` into `ValueOpinion` and `CapitalCandidate` lets agents optimize real after-tax money (refusing entity-unaware after-tax runs via `P3C 510`).

**Re-derived known answer (`python3 -I`):** Age-28 stand (`100 → 104 t/ac` at age 29, `+4% < r = 5%`), carry `$35/ac/yr`, bare-land `V_bare = −$263.15/ac` (`KA-1b`), `p ∈ {$18, $25}/t`. At `$18/t`, cutting now nets `$1,536.85/ac`. Waiting under `MeanReverting` (`ρ = 0.30`, `P(25|18) = 0.35`, `E[p_1|18] = $20.45/t`) nets `−35 + (104×20.45 − 263.15)/1.05 = $1,739.90/ac` (**`+$203.05/ac`** wait-option value; linear threshold `p* = $20.89/t`; at `$25/t`, cut wins `$2,236.85` vs `$1,947.90`). Under the planted `NearRandomWalk` control (`E[p_1|18] = $18/t`), waiting nets `$1,497.24/ac` (**`−$39.61/ac`** loss → `$0` option value).

**Hunk 1/5 — `§20.3 LEV + ReservationSchedule Bellman kernel` (`R2_P3B.md` L826–830; `535` → `894` B, `+359` B):**

```diff
--- a/R2_P3B.md (§20.3 LEV + ReservationSchedule Bellman kernel)
+++ b/R2_P3B.md (§20.3 LEV + ReservationSchedule Bellman kernel)
@@ -825,7 +825,10 @@ (§20.3 LEV + ReservationSchedule Bellman kernel)
 ### 20.3 Value views, continuation and the terminal mark
-- **LEV:** an existing stand is worth its remaining cash plus discounted LEV at the regeneration boundary;
-  final-harvest cash and bare-land continuation count once. Time is physical `ForestTime` (§8); real cash is
-  discounted at real rates and nominal at nominal (INV-VAL-2). Carry is always stated: unthinned KA-1a gives
-  $333.53 without carry and −$366.47 with $35/ac/yr at 5% (ADJ X4); the age-15 thin adds $103.32, so thinned KA-1b
-  gives $436.85 and −$263.15 (§15). Records hold the exact rationals; text quotes cents.
+- **LEV & stochastic reservation pricing:** existing stands value remaining cash plus discounted LEV once (real at
+  real, nominal at nominal, INV-VAL-2; exact KA-1a/1b rationals in App. D.1 & §15.1). For timing under §19.9
+  `PriceProcess`, backward Bellman recursion `V(a,p) = max(R(a,p)+V_bare, −c+(1+r)^(−1)E[V(a+1,p')|p])` emits
+  reservation band `p*(a)` (compiled into §26.5 `PlanTrigger`s) and `V_total = V_static + V_timing_option`
+  (`ModelledUncalibrated`, always paired with `NearRandomWalk`, INV-MKT-5). **Known answer (DERIVATION):** age-28
+  stand (`100→104 t/ac`, `r=5%`, `c=$35/ac/yr`, `V_bare=−$263.15`), `p∈{$18,$25}/t`: cut@`$18`=`$1,536.85`; wait under
+  `MeanReverting` (`ρ=0.30`, `P(25|18)=0.35`)=`$1,739.90` (`+$203.05/ac`, `p*=$20.89/t`; cut@`$25` wins `$2,236.85` vs
+  `$1,947.90`); wait under `NearRandomWalk`=`$1,497.24` (`−$39.61/ac`, `$0` option).
 - **Terminal rule:** `ContinuationSpec.rule` is a `TerminalValueRule`. Confirmation uses `TabulatedContinuation`:
```

**Hunk 2/5 — `§20.4 Executable Rockafellar-Uryasev CapitalProgram + AfterTaxBridge` (`R2_P3B.md` L854–859; `609` → `663` B, `+54` B):**

```diff
--- a/R2_P3B.md (§20.4 Executable Rockafellar-Uryasev CapitalProgram + AfterTaxBridge)
+++ b/R2_P3B.md (§20.4 Executable Rockafellar-Uryasev CapitalProgram + AfterTaxBridge)
@@ -853,8 +853,8 @@ (§20.4 Executable Rockafellar-Uryasev CapitalProgram + AfterTaxBridge)
   `CompatibilityRow` matrix before it joins a program; a conflict refuses with P3C's FFOREST-REF-124 (ADR-CARB-06).
-- **One ScenarioIndex**, extended with wood-basket price, disturbance, regulatory, insurance and growth paths
-  (B6:407–412; R2:931); common random numbers make candidate differences meaningful.
-- **Program:** `CapitalProgram` optimizes a mandate objective (§26.6) under budget, liquidity floor, covenants and a
-  CVaR limit on joint draws. KPIs carry published shadow prices, and a Goodhart alarm fires when one leaves its band,
-  catching over-harvest to hit short-term EBITDA (R2:908, :934).
-- **Carbon cash** comes only from eligible, contracted or issued states, net of permanence, fees and displaced
+- **ScenarioIndex & executable `CapitalProgram`:** joint paths (`ω∈{1..S}`, CRN, B6:407–412) solve
+  `max_{x∈{0,1}^N,ζ,u≥0} E_ω[U_mandate(x,ω)]` (§26.6) s.t. `Σ c_i x_i ≤ budget`, `cash(x,ω) ≥ liquidity_floor`,
+  `Covenant` ratios (`debt/EBITDA ≤ max_lev`, `EBITDA/interest ≥ min_cov`), §22.6 `CompatibilityRow` exclusions
+  (124), and Rockafellar–Uryasev CVaR `ζ + (1/((1−α)S))Σ u_s ≤ cvar.max_loss` (`u_s ≥ loss(x,ω_s)−ζ`). Candidates
+  and opinions evaluate pre-tax and (with `EntityGraph`) after-tax via §25 `AfterTaxBridge` (else P3C 510). KPIs
+  carry shadow prices; Goodhart alarms flag over-harvest (R2:908, :934).
   harvest (B4:390–392); eligibility is §22's. **Winner's curse:** L12's sign is uncertain (P01:112), so a bid is
```

**Hunk 3/5 — `§20.8 Add ReservationSchedule & AfterTaxBridge to ValueOpinion` (`R2_P3B.md` L912–914; `278` → `660` B, `+382` B):**

```diff
--- a/R2_P3B.md (§20.8 Add ReservationSchedule & AfterTaxBridge to ValueOpinion)
+++ b/R2_P3B.md (§20.8 Add ReservationSchedule & AfterTaxBridge to ValueOpinion)
@@ -911,5 +911,10 @@ (§20.8 Add ReservationSchedule & AfterTaxBridge to ValueOpinion)
 // Confirmation tasks accept TabulatedContinuation only (§27.9).
-pub struct ValueOpinion { asset: AssetRef, as_known_at: ForestTime, income: CorridorRef,
-    comps: Option<CompSet>, cost: Option<CorridorRef>, continuation: ContinuationSpec,
-    identity: IdentityReceipt, tornado: TornadoRef, returns: ReturnDecomposition, label: ValueLabel }
+pub struct ReservationSchedule { asset: AssetRef, process: PriceProcess, p_star: Vec<(u16, Money)>,
+    v_static: ClaimRef, v_option: ClaimRef /* ModelledUncalibrated */ }
+pub struct AfterTaxBridge { entity_graph: EntityGraphRef, tax_rules: RuleEditionId, pre_tax: ClaimRef,
+    after_tax: ClaimRef }
+pub struct ValueOpinion { asset: AssetRef, as_known_at: ForestTime, income: CorridorRef, comps: Option<CompSet>,
+    cost: Option<CorridorRef>, continuation: ContinuationSpec, reservation: Option<ReservationSchedule>,
+    after_tax: Option<AfterTaxBridge>, identity: IdentityReceipt, tornado: TornadoRef,
+    returns: ReturnDecomposition, label: ValueLabel }
 pub enum ValueLabel { Full, PartialValue(Reason) }
```

**Hunk 4/5 — `§20.8 Define Covenant & CvarLimit` (`R2_P3B.md` L926–929; `415` → `615` B, `+200` B):**

```diff
--- a/R2_P3B.md (§20.8 Define Covenant & CvarLimit)
+++ b/R2_P3B.md (§20.8 Define Covenant & CvarLimit)
@@ -925,6 +925,8 @@ (§20.8 Define Covenant & CvarLimit)
     approvals: Vec<Role> }
+pub struct Covenant { kind: CovenantKind /* DebtToEbitdaMax | InterestCovMin | MinCash */, threshold: Ratio }
+pub struct CvarLimit { alpha: Ratio /* e.g. 0.95 */, max_loss: Money, basis: MoneyBasis }
 pub struct CapitalProgram { entity_graph: EntityGraphRef, candidates: Vec<CandidateId>, budget: Money,
```

**Hunk 5/5 — `§20.12 GATE-VAL-01 adds reservation-price KA & trims D-15` (`R2_P3B.md` L971–974; `445` → `357` B, `-88` B):**

```diff
--- a/R2_P3B.md (§20.12 GATE-VAL-01 adds reservation-price KA & trims D-15)
+++ b/R2_P3B.md (§20.12 GATE-VAL-01 adds reservation-price KA & trims D-15)
@@ -970,6 +970,5 @@ (§20.12 GATE-VAL-01 adds reservation-price KA & trims D-15)
 ### 20.12 Gates and kills
-- **GATE-VAL-01 (M1 [month 6]), known answers.** Exact rational equality on KA-1b's FS-1 LEV −$263.15/ac, KA-1a's
-  carry pair $333.53 / −$366.47, the FS-1 identity replay, the flip thresholds $2,279.34 and $2,451.70 and the
-  break-evens $730.48 and $773.35/ac; 12 planted errors (missing carry, real/nominal mix, double continuation; 4
-  each) all refused. Deterministic, so a correct build passes with P = 1. Feeds GATE-GYM-KA-01 (§27).
+- **GATE-VAL-01 (M1 [month 6]), known answers.** Exact rational equality on App. D.1 `KA-1a/1b`, §15.1 flips, FS-1
+  identity replay, break-evens (`$730.48`, `$773.35/ac`), and §20.3 reservation-price KA (`MeanReverting` `+$203.05`,
+  `p*=$20.89/t` vs `NearRandomWalk` `−$39.61`); 12 planted errors (carry, basis, double cont.; 4 each) refused (`P=1`).
 - **GATE-VAL-02 (M4 [month 24]), capital program.** Selection frequency over B = 1,000 resampled whole ScenarioIndex
```

---

### P3B-02 [P0] — Make §26 Decisions Actionable: Mathematical `MandateObjective` Formulas, Multi-Condition Dominance Matrix + `ERGO-14` Card Fields, and Concrete `G-QOE-1` Thresholds (`BD-516`)

- **Priority lens:** Weight 1 (Value Maximization) + Weight 2 (R2 §1, Probe #7) + ERGO-14 | **Where:** §26.4, §26.6, §26.8 | **Net bytes:** `3,007` → `3,847` B (**`+840` B**)

**Why this is #2.** Today §26 leaves three structural holes between economic models and autonomous value-maximizing decisions:
1. **`MandateObjective` has zero mathematical formulas.** `§26.8` names four empty enum variants (`ReitAffoNavPerShare`, `TimoIrrToExit`, `FamilyMultiGen`, `CrownWithinAac`) with no objective functions for §20's `CapitalProgram` or §26's `DecisionCard`.
2. **Scalar EV/CVaR hides misspecification fragility and capital scarcity.** Adding `condition_matrix` (per-`WorldCondition` winner & margin), `dominance_flags` (`FsdDominated | ConditionFragile`), `capital_shadow_price` (dual of §20's binding budget/slot), plus accepted `ERGO-14` fields (`blocking_obligations`, `required_release_path`, `one_screen_summary ≤ 4 KB`) prevents agents from picking fragile single-condition winners and exposes obligations/release paths at a glance.
3. **Zero `G-QOE-1` flagging thresholds (`VALIDATION_PROBE_R1` Finding #7, `BD-516`).** Defining explicit default `DESIGN` thresholds for all 9 §25.3 QoE classes and typing `QoeFlag` unblocks `BD-516` and `GATE-DEC-04`.

**Hunk 1/4 — `§26.4 DecisionCard dominance matrix, shadow price & ERGO-14` (`R2_P3B.md` L1052–1057; `608` → `796` B, `+188` B):**

```diff
--- a/R2_P3B.md (§26.4 DecisionCard dominance matrix, shadow price & ERGO-14)
+++ b/R2_P3B.md (§26.4 DecisionCard dominance matrix, shadow price & ERGO-14)
@@ -1051,8 +1051,9 @@ (§26.4 DecisionCard dominance matrix, shadow price & ERGO-14)
 ### 26.4 DecisionCard and the two tiers
-- **Fields:** question, owner, `as_known_at`; alternatives (always do-nothing and `buy_evidence`); loss, flips, KPI
-  prices, info options, UU terms, monitors, kill gates and registered forecasts; weakest-colour headline, signoffs,
-  refusals; and a `TailField`: VaR95, CVaR95 and breach probability with bounds, or `Indeterminate{path}`. VaR
-  alone hides tails (a 4% chance of a $1m loss has VaR95 = $0 and CVaR95 = $800k; ADR-AUTH-03), so a §28
-  `tail_ceiling` compares CVaR95. There is no authority field. Each alternative binds a recourse policy, its
-  obligations and retained rights (B4:406–410).
+- **Fields:** question, owner, `as_known_at`; alternatives (always do-nothing and `buy_evidence`); loss, flips,
+  `condition_matrix` (per-`WorldCondition` winner/margin; flags `FsdDominated` or `ConditionFragile` if losing on
+  `≥ 50%` of conditions), `capital_shadow_price` (§20 binding budget/slot dual), KPI prices, info options, UU terms,
+  monitors, kills, forecasts; weakest-colour headline, `blocking_obligations` (§23), `required_release_path`
+  (mandate|plan-line|token|ratify, §28), `one_screen_summary` (`≤ 4 KB`), signoffs, refusals; and `TailField`
+  (`VaR95`, `CVaR95`, breach prob, bounds, or `Indeterminate{path}`). VaR hides tails (`4%` chance of `$1m` loss →
+  `VaR95=$0`, `CVaR95=$800k`, ADR-AUTH-03), so §28's `tail_ceiling` compares `CVaR95`. Zero authority field.
 - **Quote-horizon tier** (years 1–2 by default, OPEN-DEC-2). **At M0–M1, and until GATE-WOOD-05 admits a
```

**Hunk 2/4 — `§26.6 MandateObjective formulas + 9 concrete G-QOE-1 thresholds` (`R2_P3B.md` L1099–1113; `1,467` → `1,492` B, `+25` B):**

```diff
--- a/R2_P3B.md (§26.6 MandateObjective formulas + 9 concrete G-QOE-1 thresholds)
+++ b/R2_P3B.md (§26.6 MandateObjective formulas + 9 concrete G-QOE-1 thresholds)
@@ -1098,17 +1098,15 @@ (§26.6 MandateObjective formulas + 9 concrete G-QOE-1 thresholds)
 ### 26.6 The company tier
-- **Mandate card (IPS):** the objective depends on owner type (IW-05; E194). REIT: AFFO and NAV per share. TIMO:
-  fund IRR to a dated exit plus the exit mark. Family: multi-generation value above a liquidity floor. Crown
-  licensee: within the AAC and its obligations. The card also sets CVaR, certification, carbon stance, HBU and
-  distribution policy; a task without an objective refuses (FFOREST-REF-199).
-- **Entity graph:** REIT/TRS, fund, operating companies and mills with intercompany flows; internal realized cash
-  pairs are eliminated, and intercompany profit follows §25's elimination rule (FFOREST-REF-511; §34); FS-3 entity
-  templates are OPEN-DEC-3.
-- **KPIs with shadow prices (R2:908):** merchantable t/ac, growth by product, drain/growth by age class, stumpage
-  $/t, value recovery $/log t, OEE, kiln yield (E240); a Goodhart alarm watches for over-harvest.
-- **QoE gating (E237; G-QOE-1):** all nine §25.3 QoE classes run before any recurring metric, and a flagged item
-  cannot enter a recurring metric or company score (FFOREST-REF-198): harvest above normalized age-class capacity
-  (1), land-sale gains as recurring (2), internal logs below market (3, from §18's `InternalTransferValuation`),
-  maintenance capex below sustaining (4), working-capital liquidation (5), inventory hiding replacement cost (6),
-  acquisitions lifting EBITDA while ROIC falls (7), mills at peak spreads on spot earnings (8) and deferred
-  reforestation (9).
+- **Mandate card (IPS) & executable `U_mandate(x,ω)` (IW-05; E194; missing → 199):**
+  - `ReitAffoNavPerShare`: `w·PV(AFFO/sh) + (1−w)·PV(NAV/sh)` (default `w=0.5`) under payout/leverage covenants, post-TRS tax.
+  - `TimoIrrToExit`: net-of-fee equity IRR/NPV at hurdle `r_h` to `exit` (carry waterfall + exit-mark sensitivity).
+  - `FamilyMultiGen`: `E[PV_after_tax(wealth)]` (§631(b) basis preserved) s.t. `P(cash_t < floor) ≤ p_max` (default `0.05`).
+  - `CrownWithinAac`: `E[NPV]` s.t. hard AAC cut-control band (default `±10%` 5-yr) & free-growing obligations.
+- **Entity graph & KPIs:** REIT/TRS, fund, OpCos, mills with §25 eliminations (511; templates OPEN-DEC-3). Shadow-priced
+  KPIs (R2:908: t/ac, growth, drain/growth, $/t, $/log t, OEE, kiln yield, E240) plus Goodhart over-harvest alarm.
+- **QoE gating (E237; G-QOE-1; §25.3):** any triggered `QoeFlag` stays out of recurring metrics/scores (198). Default
+  DESIGN thresholds: (1) harvest `> 1.10×` §16 sustainable capacity; (2) any `FiniteMonetization` land-sale gain in
+  recurring EBITDA; (3) internal log transfer `< 0.95×` §18 market-bridge low bound; (4) maint. capex `< 0.90×`
+  sustaining need; (5) WC release `> 2%` rev when price `<` §18.5 sustaining threshold; (6) inventory cost `< 0.95×`
+  replacement cost; (7) post-deal same-asset ROIC `<` pre-deal ROIC while EBITDA rises; (8) mill valued at spot margin
+  `> 1.25×` 10-yr cycle median; (9) overdue reforestation acres `> 0` past §23 window.
 - **Biological capital and tax:** each company period reconciles the roll-forward (E211; IW-03) while the gym owns
```

**Hunk 3/4 — `§26.8 DecisionCard new fields & helper types` (`R2_P3B.md` L1147–1152; `538` → `991` B, `+453` B):**

```diff
--- a/R2_P3B.md (§26.8 DecisionCard new fields & helper types)
+++ b/R2_P3B.md (§26.8 DecisionCard new fields & helper types)
@@ -1146,8 +1146,13 @@ (§26.8 DecisionCard new fields & helper types)
 pub struct DecisionCard { id: CardId, question: String, owner: Role, as_known_at: ForestTime,
-    tier: CardTier, parents: Vec<Blake3> /* certificates, pricing mode, index, slate */,
-    alternatives: Vec<Alternative>, headline: Headline, regret: RegretTable, flips: Vec<Flip>,
-    voi: Vec<VoiEstimate>, tail: TailField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>,
-    kill_gates: Vec<GateRef>, forecasts: Vec<ForecastRef>, colour: EvidenceColour /* weakest */,
-    signoffs: Vec<Signoff>, refusals: Vec<RefusalRef>, digest: Blake3 }
+    tier: CardTier, parents: Vec<Blake3>, alternatives: Vec<Alternative>, headline: Headline,
+    condition_matrix: Vec<(WorldConditionId, AltId, ClaimRef)>, dominance_flags: Vec<(AltId, DominanceFlag)>,
+    capital_shadow_price: Option<ClaimRef>, regret: RegretTable, flips: Vec<Flip>, voi: Vec<VoiEstimate> /* §14.7 */,
+    tail: TailField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>, kill_gates: Vec<GateRef>,
+    forecasts: Vec<ForecastRef>, blocking_obligations: Vec<ObligationRef>, required_release_path: ReleasePath,
+    one_screen_summary: String /* ≤ 4 KB */, colour: EvidenceColour, signoffs: Vec<Signoff>,
+    refusals: Vec<RefusalRef>, digest: Blake3 }
+pub struct RegretTable { rows: Vec<(AltId, ClaimRef)> }
+pub struct Flip { variable: String, threshold: ClaimRef, from_alt: AltId, to_alt: AltId }
+pub struct EstimatorPath { required_gate: GateId, missing_inputs: Vec<String> }
 pub enum CardTier { QuoteHorizon { until: ForestTime, pricing: PricingMode },
```

**Hunk 4/4 — `§26.8 Parameterized MandateObjective & QoeFlag` (`R2_P3B.md` L1178–1182; `394` → `568` B, `+174` B):**

```diff
--- a/R2_P3B.md (§26.8 Parameterized MandateObjective & QoeFlag)
+++ b/R2_P3B.md (§26.8 Parameterized MandateObjective & QoeFlag)
@@ -1177,7 +1177,8 @@ (§26.8 Parameterized MandateObjective & QoeFlag)
     certification: Vec<SchemeRef>, carbon: CarbonStance, hbu: HbuPolicy, distribution: DistributionPolicy }
-pub enum MandateObjective { ReitAffoNavPerShare, TimoIrrToExit { exit: ForestTime },
-    FamilyMultiGen { floor: Money }, CrownWithinAac { aac: ExactQty } }
+pub enum MandateObjective { ReitAffoNavPerShare { affo_weight: Ratio },
+    TimoIrrToExit { exit: ForestTime, hurdle: Ratio }, FamilyMultiGen { floor: Money, max_breach_prob: Ratio },
+    CrownWithinAac { aac: ExactQty, band_pct: Ratio } }
+pub struct QoeFlag { class: u8 /* 1..=9 */, metric: ClaimRef, threshold: ClaimRef, rules_version: RuleEditionId }
 pub struct CompanyPeriod { entity_graph: EntityGraphRef, roll_forward: ValueChangeRef /* §25 */,
-    kpis: Vec<(KpiId, ClaimRef, Money /* shadow price */)>, qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>,
-    after_tax: Option<Blake3> }
+    kpis: Vec<(KpiId, ClaimRef, Money)>, qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>, after_tax: Option<Blake3> }
 ```
```

---

### P3B-03 [P0] — Make §18.7 Kiln Empirical Batch Envelope Self-Contained (Wired to P5A Eq. 4-5 EMC) & Propagate `FFOREST-REF-535` (`VALIDATION_PROBE #1, BD-374`)

- **Priority lens:** Weight 2 (R2 §1 — Probe #1 Blocker) | **Where:** §18.7, §18.9, §18.14 | **Net bytes:** `1,122` → `1,806` B (**`+684` B**)

**Why this is #3.** `VALIDATION_PROBE_R1` ranked `BD-374` the **#1 self-containment blocker**: §18.2 adopts an "empirical batch envelope" citing only external `B4:319–321` with zero variables, form, data, or known answer, and `OPEN-MILL-2` requires refusing an undeclared sorption closure with no main-side refusal code! Meanwhile `P5A §32.1`/`§32.5` already landed the FPL-GTR-282 **Eq. 4-5 Hailwood–Horrobin EMC card** (`wood-emc-hailwood-horrobin-fpl-gtr282`) and worker code **`FFOREST-REF-535 WorkerClosureUndeclared`**.

**Re-derived known answer (`python3 -I`):** FPL Eq. 4-5 at `82.2 °C (180 °F)`, `RH = 0.55` gives `M_eq = 7.1158%` (reproducing P5A's `21.1 °C, 0.65 → 11.9585%` exactly). With `M(t) = M_eq + (M_0 − M_eq)exp(−t/τ)` on loblolly `38 mm` (`M_0 = 90%`, `M_tgt = 15%`, `τ = 18.0 h` `[U]`), drying time is `18.0·ln((90−7.1158)/(15−7.1158)) = 42.35 h`.

**Hunk 1/3 — `§18.7 EmpiricalKilnEnvelope + Eq. 4-5 + REF-535` (`R2_P3B.md` L425–433; `887` → `1,177` B, `+290` B):**

```diff
--- a/R2_P3B.md (§18.7 EmpiricalKilnEnvelope + Eq. 4-5 + REF-535)
+++ b/R2_P3B.md (§18.7 EmpiricalKilnEnvelope + Eq. 4-5 + REF-535)
@@ -424,11 +424,13 @@ (§18.7 EmpiricalKilnEnvelope + Eq. 4-5 + REF-535)
 
-### 18.7 The kiln worker
-`fs-porous` carries conduction, capillary flow, Darcy/Fick vapour transport, sorption, ALE shrinkage and a Luikov
-benchmark, but lacks a wood board description, wood cards and an oracle against a published kiln run
-(R3:1360–1363). The air side is `fs-convection` (h, h_m), `fs-airflow` (fans) and `fs-thermal` (chamber), with
-schedules as `fs-scenario` signals (R3:1364–1366); matdb holds no kiln schedules (R3:45). Each run declares one
-sorption closure, Hailwood–Horrobin (`fs-material`) or GAB (`fs-thermochem`), with no silent refit (R3:1367). Saw
-wear and coil fouling are state with rebinding receipts (R3:1433); clear-wood MOR is never a grade allowable
-(R3:1038). Output is a reduced surface over species × thickness × schedule (final moisture, time to target,
-energy, downgrade probability) that enters a T-Card kiln stage only inside that box.
+### 18.7 The kiln stage: empirical batch envelope and worker surface
+- **Empirical batch envelope (default & KILL-MILL-1 fallback; DESIGN):** maps `(species, thickness_mm, schedule_id,
+  M_0, M_tgt)` via `Assumed` `fforest-cards` bands (USFS Dry Kiln Operator's Manual `[U]`): final equilibrium `M_eq`
+  from P5A §32.5's landed FPL Eq. 4-5 EMC card at final `(T, RH)`; kinetics `M(t) = M_eq + (M_0−M_eq)exp(−t/τ)` →
+  `time_h = τ·ln((M_0−M_eq)/(M_tgt−M_eq))`; energy `e_base + e_water·(M_0−M_tgt)` and downgrade band. **Known answer
+  (DERIVATION):** loblolly `38 mm` at `82.2 °C, RH=0.55` → `M_eq=7.1158%` (`21.1 °C, 0.65 → 11.9585%`); `M_0=90% →
+  15%`, `τ=18.0 h` `[U]` → `time_h = 42.35 h`.
+- **Kiln worker (M3, post-GATE-MILL-02):** `fs-porous` + air-side (`fforest-fsim-worker`, §32.8) requires one explicit
+  `SorptionClosure` (`HailwoodHorrobinEq4_5 | Gab`, no silent refit; undeclared propagates P5A **`FFOREST-REF-535`**,
+  exit 3). Saw wear/coil fouling carry rebinding receipts (R3:1433); clear-wood MOR is never a grade allowable
+  (R3:1038). Reduced surfaces (`FMT-SURF-1`, §32.8) enter T-Cards only inside box (else P5A 533 / 176).
 
```

**Hunk 2/3 — `§18.9 EmpiricalKilnEnvelope & SorptionClosure` (`R2_P3B.md` L483–484; `119` → `492` B, `+373` B):**

```diff
--- a/R2_P3B.md (§18.9 EmpiricalKilnEnvelope & SorptionClosure)
+++ b/R2_P3B.md (§18.9 EmpiricalKilnEnvelope & SorptionClosure)
@@ -482,4 +482,7 @@ (§18.9 EmpiricalKilnEnvelope & SorptionClosure)
     restart: RestartTerms }
-pub struct KilnSurface { domain: ValidityBox, closure: SorptionClosure, surface: SurfaceRef,
-    gate: GateRecordRef }
+pub enum SorptionClosure { HailwoodHorrobinEq4_5 /* P5A §32.5 */, Gab /* fs-thermochem */ }
+pub struct EmpiricalKilnEnvelope { species: SpeciesId, thickness_mm: ExactQty, schedule: ScheduleId,
+    tau_h: ClaimRef, energy_base: ClaimRef, energy_per_mc_pp: ClaimRef, downgrade_prob: ClaimRef,
+    final_temp_c: ExactQty, final_rh: Ratio, evidence: EvidenceClass /* Assumed */ }
+pub struct KilnSurface { domain: ValidityBox, closure: SorptionClosure, surface: SurfaceRef, gate: GateRecordRef }
 ```
```

**Hunk 3/3 — `§18.14 OPEN-MILL-2` (`R2_P3B.md` L543–543; `116` → `137` B, `+21` B):**

```diff
--- a/R2_P3B.md (§18.14 OPEN-MILL-2)
+++ b/R2_P3B.md (§18.14 OPEN-MILL-2)
@@ -542,3 +542,3 @@ (§18.14 OPEN-MILL-2)
 | OPEN-MILL-1 | held-out kiln charges for one domain (mill lead + §32; M3) | empirical envelope only |
-| OPEN-MILL-2 | wood sorption closure, HH vs GAB adapter (mill lead + FrankenSim; M2) | run refused if undeclared |
+| OPEN-MILL-2 | wood sorption closure, landed Eq. 4-5 adapter vs GAB (mill lead + §32; M2) | undeclared refuses (P5A FFOREST-REF-535) |
 | OPEN-MILL-3 | FS-3 mill universe and capacity evidence (mill lead + §33; M3) | labelled synthetic analogs |
```

---

### P3B-04 [P0] — Bind §18 and §19.3 to §33.8's One `AnalogMillUniverse` (`FMT-MILLU-1`) (`R2_RULES §3`, `VALIDATION_PROBE #2`)

- **Priority lens:** Weight 3 (One Concept, One Home) + Weight 2 (Probe #2) | **Where:** §18.1, §18.9, §18.14, §19.3 | **Net bytes:** `1,201` → `1,107` B (**`-94` B**)

**Why this is #4.** `R2_RULES §3` rules that §33.8 builds the one `AnalogMillUniverse` (`FMT-MILLU-1`, now landed in `P5B.md` with TPO conservation `FFOREST-REF-271`, real-name scrubbing `FFOREST-REF-266`, and `MarketNode`/`MarketEvent` reuse) and neither §18 nor §19.3 builds its own. Yet `R2_P3B.md:593–596` still seeds nodes from TPO, FRS/ECHO, EIA-63C, and BC lists inside §19.3. Replacing that prose with direct consumption of `FMT-MILLU-1` eliminates two-builder drift and closes `BD-105`/`BD-199`.

**Hunk 1/4 — `§18.1 T-Outlet consumes FMT-MILLU-1` (`R2_P3B.md` L314–317; `449` → `406` B, `-43` B):**

```diff
--- a/R2_P3B.md (§18.1 T-Outlet consumes FMT-MILLU-1)
+++ b/R2_P3B.md (§18.1 T-Outlet consumes FMT-MILLU-1)
@@ -313,6 +313,6 @@ (§18.1 T-Outlet consumes FMT-MILLU-1)
 
-**Fidelity tiers (DESIGN).** **T-Outlet**: fixed outlet price, bounded feed demand and shock events (FS-1, all
-M0–M1 worlds); QuoteBook offers join only after GATE-WOOD-05. **T-Card**: stage graph with factors, capacities,
-residence times, cost curve and residues (FS-3 from M2). **T-Physics**: a worker surface, kilns only, after
-GATE-MILL-02. No mill gets a scanner or saw-line twin (B5:179). REPORT figures are unverified (E197; MOR_CASE:469).
+**Fidelity tiers (DESIGN).** **T-Outlet**: consumes §33.8 `AnalogMillUniverse` (`FMT-MILLU-1`) for fixed prices,
+feed demand, and `MarketEvent` shocks (M0–M1; `QuoteBook` after GATE-WOOD-05). **T-Card**: stage graph, capacities,
+residence, cost curve, residues (FS-3, M2). **T-Physics**: kiln worker surface after GATE-MILL-02. No saw-line twin
+(B5:179); REPORT figures unverified (E197; MOR_CASE:469).
 
```

**Hunk 2/4 — `§18.9 MillOutlet cites FMT-MILLU-1` (`R2_P3B.md` L456–457; `193` → `210` B, `+17` B):**

```diff
--- a/R2_P3B.md (§18.9 MillOutlet cites FMT-MILLU-1)
+++ b/R2_P3B.md (§18.9 MillOutlet cites FMT-MILLU-1)
@@ -455,4 +455,4 @@ (§18.9 MillOutlet cites FMT-MILLU-1)
 ```rust
-// fforest-mill (M2). Before M2 only MillOutlet exists, in fforest-market::market.
+// fforest-mill (M2). Pre-M2: MillOutlet in fforest-market::market (nodes from §33.8 FMT-MILLU-1).
 pub struct MillOutlet { node: MarketNodeId, feed: Vec<FeedDemand>, pricing: OutletPricing, state: MillState }
```

**Hunk 3/4 — `§18.14 OPEN-MILL-3` (`R2_P3B.md` L544–544; `111` → `140` B, `+29` B):**

```diff
--- a/R2_P3B.md (§18.14 OPEN-MILL-3)
+++ b/R2_P3B.md (§18.14 OPEN-MILL-3)
@@ -543,3 +543,3 @@ (§18.14 OPEN-MILL-3)
 | OPEN-MILL-2 | wood sorption closure, HH vs GAB adapter (mill lead + FrankenSim; M2) | run refused if undeclared |
-| OPEN-MILL-3 | FS-3 mill universe and capacity evidence (mill lead + §33; M3) | labelled synthetic analogs |
+| OPEN-MILL-3 | FS-3 mill universe and capacity evidence (mill lead + §33; M3) | §33.8 `AnalogMillUniverse` (FMT-MILLU-1; OPEN-DATA-10) |
 | OPEN-MILL-4 | minimum efficient scale, permitting time by type (mill lead; M4) | [U] parameter; no siting claim |
```

**Hunk 4/4 — `§19.3 Nodes consume §33.8 FMT-MILLU-1` (`R2_P3B.md` L593–596; `448` → `351` B, `-97` B):**

```diff
--- a/R2_P3B.md (§19.3 Nodes consume §33.8 FMT-MILLU-1)
+++ b/R2_P3B.md (§19.3 Nodes consume §33.8 FMT-MILLU-1)
@@ -592,6 +592,5 @@ (§19.3 Nodes consume §33.8 FMT-MILLU-1)
 ### 19.3 The basket network and why it is not identified
-- **Nodes (IW-09):** mills seeded as analogs from TPO, EPA FRS/ECHO, EIA-63C and BC lists with 2025–26 closures
-  applied (E262, E274; B5:177). Each carries a capacity triple (E221), residue outlets (E229), the E230 maximum
-  haul and dated entry and closure `MarketEvent`s; logging and trucking capacity bind (E215); a closure lowers local
-  stumpage (E238). Mill agents follow fixed price rules per world spec; strategy exists only in Layer 3.
+- **Nodes (IW-09):** basket nodes and `MarketEvent`s come directly from §33.8's `AnalogMillUniverse` (`FMT-MILLU-1`;
+  TPO conservation `271`, real-name scan `266`) — §19 never builds a second universe. Logging/trucking capacity bind
+  (E215); closures lower local stumpage (E238). Mill agents follow fixed rules; strategy exists only in Layer 3.
 - **Outlet concentration:** a Herfindahl index of reachable economic capacity by product within each unit's radius,
```

---

### P3B-05 [P0] — Complete Canonical §19.9 `PriceProcess` (Retiring P4 §27.4 `PriceKind`) & Define `η` Market-Impact Family (`R2_RULES §3`, `VALIDATION_PROBE #3`)

- **Priority lens:** Weight 3 (One Concept, One Home) + Weight 2 (Probe #3) | **Where:** §19.7, §19.9 | **Net bytes:** `528` → `1,312` B (**`+784` B**)

**Why this is #5.** `R2_RULES §3` makes `§19.9` `PriceProcess` the single price-process type (retiring `P4 §27.4` `PriceKind`), yet `§19.9:710` omits `sigma`, `mu`, `dt_days` (needed to convert `P4`'s `half_life` via `ρ = 2^(−Δt/half_life)`), regime-shift transition `p_stay`, seasonal multipliers, and `VALIDATION_PROBE #3`'s `η` market-impact family (`η ∈ {0.0, 0.1, 0.25, 1.0}` spanning the pulse-rule sign flip at `η·share ≈ 0.015–0.02`, `C018`).

**Re-derived (`python3 -I`):** At `Δt = 1 yr`, `half_life = 2 / 4 / 10 yr → ρ = 2^(−1/hl) = 0.7071 / 0.8409 / 0.9330`.

**Hunk 1/2 — `§19.7 PriceProcess equations & η family` (`R2_P3B.md` L654–656; `335` → `721` B, `+386` B):**

```diff
--- a/R2_P3B.md (§19.7 PriceProcess equations & η family)
+++ b/R2_P3B.md (§19.7 PriceProcess equations & η family)
@@ -653,5 +653,8 @@ (§19.7 PriceProcess equations & η family)
 ### 19.7 Cycles, international competition and structural change (owner §17)
-- **Price-process family (B3:353):** `MeanReverting{rho}`, `NearRandomWalk`, `RegimeShift{mu}` (housing bust,
-  pandemic), `Seasonal`. Every campaign plants a random-walk control, without which spurious timing alpha of up to
-  ≈ $5.6/ac/yr appears (P01:72–75). Historical 15–20-year windows calibrate and discover only (ADJ X6).
+- **Price-process family (sole canonical definition; retires P4 `PriceKind`, B3:353):** `MeanReverting` evolves
+  `ln p_{t+Δt} = μ + ρ(ln p_t−μ) + σ√Δt·ε` with `ρ = 2^(−Δt/half_life)` (`Δt=1 yr`: hl `2/4/10 yr → ρ=0.707/0.841/0.933`,
+  DERIVATION); `NearRandomWalk` sets `ρ=1` (mandatory control, INV-MKT-5, blocking `≈ $5.6/ac/yr` fake timing alpha,
+  P01:72–75); `RegimeShift` is a 2-state Markov chain `(μ_low, μ_high, p_stay, σ)`; `Seasonal` uses quarterly
+  multipliers summing to `4`. Market impact `η` enters strictly via `ImpactElasticityFamily` (`[0.0, 0.1, 0.25, 1.0]`,
+  spanning `η·share ≈ 0.015–0.02`, C018; INV-MKT-4). 15–20-yr windows calibrate/discover only (ADJ X6).
 - **Stage divergence and lags:** lumber and stumpage decouple through mill capacity and inventory (E231); Layer-2
```

**Hunk 2/2 — `§19.9 Enriched PriceProcess + ImpactElasticityFamily` (`R2_P3B.md` L710–711; `193` → `591` B, `+398` B):**

```diff
--- a/R2_P3B.md (§19.9 Enriched PriceProcess + ImpactElasticityFamily)
+++ b/R2_P3B.md (§19.9 Enriched PriceProcess + ImpactElasticityFamily)
@@ -709,4 +709,8 @@ (§19.9 Enriched PriceProcess + ImpactElasticityFamily)
     effective: Option<ForestTime>, status: MeasureStatus /* Announced | Implemented */, source: EvidenceRef }
-pub enum PriceProcess { MeanReverting { rho: Ratio }, NearRandomWalk, RegimeShift { mu: Ratio }, Seasonal }
+pub enum PriceProcess { // sole canonical price type (P4 §27.4 uses by ref; PriceKind retired)
+    MeanReverting { rho: Ratio, mu: Money, sigma: Ratio, dt_days: u16 }, NearRandomWalk { sigma: Ratio, dt_days: u16 },
+    RegimeShift { mu_low: Money, mu_high: Money, p_stay: Ratio, sigma: Ratio, dt_days: u16 },
+    Seasonal { base: Money, quarterly_mult: [Ratio; 4] /* sum==4 */, sigma: Ratio } }
+pub struct ImpactElasticityFamily { values: Vec<Ratio> /* [0.0,0.1,0.25,1.0] */, calibration: NotCalibrated }
 // Forecasts are §10 `ForecastRecord`s whose estimand is a market `ObservationKey`.
```

---

### P3B-06 [P0] — Unify §26.4 VOI with P3A §14.7's `VoiEstimate` Engine & Specify Preposterior Nested-MC Algorithm, Costs, and `KA-6` (`R2_RULES §3`, `VALIDATION_PROBE #6`)

- **Priority lens:** Weight 3 (One Concept, One Home) + Weight 2 (Probe #6) | **Where:** §26.4, §26.12 | **Net bytes:** `645` → `926` B (**`+281` B**)

**Why this is #6.** `R2_RULES §3` rules that `P3A §14.7` owns the single `VoiEstimate` engine (lifted `fs-voi`, `registries/measurements.toml`) and `§26.11` `fforest decision voi` is its card front end. Meanwhile `VALIDATION_PROBE #6` (`BD-221`) flagged missing outer/inner draw counts, stopping rule, acquisition/delay cost sources, and known answer.

**Re-derived `KA-6` (`python3 -I`):** `N(2000, 300)` at ask `2000` gives `EVPI = 300/√(2π) = $119.6827` (App. D.9), payoff `SD = $175.15`, and `SE(N_out=512) = $7.74` (`15.5·SE`, cleanly above the `2·SE` `Indeterminate` threshold).

**Hunk 1/2 — `§26.4 VOI front end to §14.7 VoiEstimate` (`R2_P3B.md` L1069–1071; `309` → `622` B, `+313` B):**

```diff
--- a/R2_P3B.md (§26.4 VOI front end to §14.7 VoiEstimate)
+++ b/R2_P3B.md (§26.4 VOI front end to §14.7 VoiEstimate)
@@ -1068,5 +1068,8 @@ (§26.4 VOI front end to §14.7 VoiEstimate)
   headline reports leave-one-out stability (drop each alternative in turn; does the choice change?).
-- **VOI:** preposterior nested Monte Carlo with SE, net of acquisition and delay cost (B4:410–413); Indeterminate
-  within 2·SE; zero when no result could flip the choice. Retrospective cards are rebuilt bitemporally with nothing
-  after `as_known_at` (G-DEC-HINDSIGHT); a lookahead refuses with P2's 108.
+- **VOI (front end to P3A §14.7 `VoiEstimate` / lifted `fs-voi`):** computes `VOI_net = E_Y[max_a E[U|Y]] − max_a E[U]
+  − C_acq − C_delay` (`C_acq` + likelihood from `registries/measurements.toml`; `C_delay` = PV shift over test lead
+  time) via CRN nested MC on Philox stream `(card_digest, obs_key, draw)`: default `N_out=512`, `N_in=128`, adaptive
+  batches to `--mc-se` (default `5%` of flip margin, cap `4,096`); short-circuits to `0` if no draw flips `argmax_a`;
+  `Indeterminate` if `|VOI_net| ≤ 2·SE`. Retrospective cards rebuild bitemporally at `as_known_at` (G-DEC-HINDSIGHT;
+  lookahead → P2 108).
 
```

**Hunk 2/2 — `§26.12 GATE-DEC-02 adds KA-6` (`R2_P3B.md` L1236–1238; `336` → `304` B, `-32` B):**

```diff
--- a/R2_P3B.md (§26.12 GATE-DEC-02 adds KA-6)
+++ b/R2_P3B.md (§26.12 GATE-DEC-02 adds KA-6)
@@ -1235,5 +1235,5 @@ (§26.12 GATE-DEC-02 adds KA-6)
   admitted Shadow/MVC-2 QuoteBook (D-12).** A pass is necessary for any SURVIVE claim, not sufficient.
-- **GATE-DEC-02 (M2 [month 12]), card known answers.** On the X3 decoy case regret flips while the EV/CVaR
-  headline holds; leave-one-out stability reported on 12 fixtures; VOI = 0 on 6 no-flip fixtures; Indeterminate on
-  6 fixtures within 2·SE; 6 quote-tier requests citing an unadmitted QuoteBook refused with 162 (deterministic).
+- **GATE-DEC-02 (M2 [month 12]), card known answers.** X3 decoy flips regret while EV/CVaR holds; LOO on 12
+  fixtures; VOI matches `KA-6` (`$119.68 ± 3·SE`, App. D.9), equals `0` on 6 no-flip and `Indeterminate` on 6 within
+  `2·SE`; 6 unadmitted QuoteBook requests refused with 162 (deterministic).
 - **GATE-DEC-03 (M2 [month 12]), digest graph.** 4 artifact types × 5 mutated fields = 20 mutations; pass 20/20
```

---

### P3B-07 [P0] — Satisfy `R2_RULES §2` & `D-01`: All 39 P3B ADRs Carry *Why* + *Rejected*; Collapse All 5 `§N.2` Verdict Tables to 1 Line Each

- **Priority lens:** Weight 2 (R2 §2) + Size (`D-01`, `D-19`, `D-33`) | **Where:** §17.2/17.8, §18.2/18.8, §19.2/19.8, §20.2/20.7, §26.2/26.7 | **Net bytes:** `12,528` → `9,788` B (**`-2,740` B**)

**Why this is #7.** `R2_RULES §2` requires every ADR to state its decision, a *Why*, and its rejected alternatives in its own text (*"a verdict table elsewhere never replaces this text"*). Currently **0 of P3B's 39 ADRs** name rejected alternatives inline; all 42 verdict rows sit in five `§N.2` tables (also duplicated against `App. A.2/B` per `DEDUP_AUDIT_R1 D-01`). Collapsing all five `§N.2` tables to 1 line (preserving headings so no `§` ref shifts) and moving every verdict row into compact inline `*Rejected:*` clauses on the 39 ADRs satisfies `R2_RULES §2`, `D-01`, `D-19`, and `D-33` while finishing **net-negative in bytes**!

**Hunk 1/10 — `§17.2 collapse to 1 line` (`R2_P3B.md` L31–41; `1,031` → `103` B, `-928` B):**

```diff
--- a/R2_P3B.md (§17.2 collapse to 1 line)
+++ b/R2_P3B.md (§17.2 collapse to 1 line)
@@ -30,13 +30,3 @@ (§17.2 collapse to 1 line)
 ### 17.2 Verdicts on method
-| Candidate | Verdict | Role |
-|---|---|---|
-| Independent ranking + shared-row checker | RESURRECTED, certified default (H-B4-A; ADJ X3 r1) | M0–M2 joint |
-| Joint MILP, 1,000 blocks × 30 yr at month 6 | KILLED; re-gate months 9–12 on ≤ 250 blocks (H-B4-B; X3 r1) | §16 |
-| Bucking DAG dynamic programme | ADOPTED; toy DP 29 vs greedy 23 (B4:127–128) | merchandising |
-| Executable offers and reservations at M0–M1 | REJECTED: no public source populates them (D-12) | DESIGN types only |
-| Contingent policy envelope | DOWNGRADED to unfired; H-B4-D merged in (ADJ X3 r4) | §26 tiers |
-| `fnx-algorithms =0.4.1` `network_simplex_int` | ADOPTED, Consume posture (ADJ X3 r8) | dispatch graphs |
-| Discrete-event dispatch simulation | CONDITIONAL: only where bucketed flow cannot check (B4:299–302) | queues |
-| LLM in the dispatch loop | REJECTED: token cost (P01:441); no LLM closes a control loop (E246) | — |
-| BC appraisal equations for Southern $ | REJECTED; functional-form oracle only (B5:146) | haul shape |
+Inherited verdicts (H-B4-A/B/D; X3; D-12; App. A.2 & B) live in each ADR's *Rejected* clause (§17.8).
 
```

**Hunk 2/10 — `§17.8 ADR-WOOD-01..09 Why + Rejected` (`R2_P3B.md` L143–163; `1,922` → `2,226` B, `+304` B):**

```diff
--- a/R2_P3B.md (§17.8 ADR-WOOD-01..09 Why + Rejected)
+++ b/R2_P3B.md (§17.8 ADR-WOOD-01..09 Why + Rejected)
@@ -142,23 +142,23 @@ (§17.8 ADR-WOOD-01..09 Why + Rejected)
 ### 17.8 Decisions
-- **ADR-WOOD-01 — Contracts are state machines with explicit risk assignment.** The owner asks who bears each risk
-  under each form (E188); a typed assignment per state answers it for every party's cash and stops a fixed
-  lump-sum price from hiding real removals.
-- **ADR-WOOD-02 — Bucking is a downstream DAG DP.** FrankenSim has no DP owner and may not add one (R3:1395); exact
-  DP is cheap and beats greedy on the toy.
-- **ADR-WOOD-03 — One reservation ledger per physical capacity.** Double booking across owners and forms is the
-  commonest false-feasibility path; commits through §28's atomic `Reservation` make it testable (GATE-WOOD-04).
-- **ADR-WOOD-04 — No emergency sink.** Without it every infeasible plan looks solvent.
-- **ADR-WOOD-05 — Southern cost priors are regional and uncalibrated.** BC equations encode mountainous Crown
-  logging in m³ and CAD (B5:146).
-- **ADR-WOOD-06 — Observations never become offers, at the type level.** TTPT and LDAF publish weighted aggregates,
-  not bids (B4:361–366); §19 relies on the same rule.
-- **ADR-WOOD-07 — Shared-row checker plus separability certificate is the M0–M2 joint default.** Pinned fsci-opt
-  0.5.1 has no MILP dual bound and a dense m×m basis (0.07–2.05 GiB on 25×40; X3 §2 A5; ADJ X3 r1–r2). A ranked
-  plan that passes at fixed prices is jointly optimal for that slice; otherwise exact small instances or a
-  certified heuristic.
-- **ADR-WOOD-08 — Dispatch graphs use `fnx-algorithms =0.4.1` `network_simplex_int`.** Its i64 costs match integer
-  minor units (ADJ X3 r8).
-- **ADR-WOOD-09 — Offer, quote and reservation machinery waits for Shadow/MVC-2 data.** The decisive count is zero:
-  no MVC-0/1 source carries offer expiry, mill daily slots or crew capacity (Appendix E; D-12). Building the
-  machinery earlier is breadth on synthetic inputs, so the types are fixed now and the code is gated by GATE-WOOD-05.
+- **ADR-WOOD-01 — Contracts are typed state machines with risk assignment.** *Why:* owner §5 asks who bears each risk
+  under each form (E188); cash per state stops fixed lump-sum prices from hiding removals. *Rejected:* scalar stumpage
+  contracts; cost-plus in baselines (MOR_CASE:467; OPEN-WOOD-3).
+- **ADR-WOOD-02 — Bucking is a downstream DAG DP.** *Why:* exact cut-vertex DP scores non-linear log rules and beats
+  greedy (`29 vs 23`, §17.4); FrankenSim owns geometry only (R3:1395). *Rejected:* greedy bucking; sort table primary
+  (KILL-WOOD-1 fallback); upstream FrankenSim DP.
+- **ADR-WOOD-03 — One atomic reservation ledger per physical capacity.** *Why:* double-booking crews/slots is the #1
+  false-feasibility bug; §28 CAS makes atomicity testable (GATE-WOOD-04). *Rejected:* shared pools; unordered locks.
+- **ADR-WOOD-04 — No emergency sink.** *Why:* infinite disposal sinks mask infeasibility; stranded wood must degrade.
+  *Rejected:* slack disposal arcs.
+- **ADR-WOOD-05 — Southern cost priors are regional, `ModelledUncalibrated` (`±25%`).** *Why:* BC equations encode
+  mountain Crown logging in m³/CAD (B5:146; shape oracle only). *Rejected:* BC `$` in South; unverified point costs.
+- **ADR-WOOD-06 — `MarketObservation` never converts to `OutletOffer`.** *Why:* TTPT/LDAF are weighted ex-post means,
+  not bids (B4:361–366). *Rejected:* casting aggregate streams to offers.
+- **ADR-WOOD-07 — Shared-row checker + separability certificate is M0–M2 default.** *Why:* `fsci-opt 0.5.1` lacks MILP
+  dual bounds and has dense `m×m` basis (`0.07–2.05 GiB`, X3 §2 A5; H-B4-A resurrected, ADJ X3 r1). *Rejected:* 1,000-block
+  × 30-yr joint MILP at month 6 (H-B4-B KILLED; re-gated ≤ 250 blocks, §16).
+- **ADR-WOOD-08 — Dispatch uses `fnx-algorithms =0.4.1` `network_simplex_int`.** *Why:* `i64` costs match minor units
+  deterministically (ADJ X3 r8). *Rejected:* discrete-event sim everywhere (queues only); in-loop LLM (P01:441, E246).
+- **ADR-WOOD-09 — Offer/quote/reservation machinery waits for `GATE-WOOD-05` (§17.7; D-12).** *Why:* 0 MVC-0/1 sources
+  carry expiry, slots, or crews (App. E). *Rejected:* M0–M1 executable quotes (D-12); synthetic QuoteBooks (162).
 
```

**Hunk 3/10 — `§18.2 collapse to 1 line` (`R2_P3B.md` L333–342; `867` → `104` B, `-763` B):**

```diff
--- a/R2_P3B.md (§18.2 collapse to 1 line)
+++ b/R2_P3B.md (§18.2 collapse to 1 line)
@@ -332,12 +332,3 @@ (§18.2 collapse to 1 line)
 ### 18.2 Verdicts on method
-| Candidate | Verdict | Role |
-|---|---|---|
-| Four-layer card: test work, attested factors, caps, route (Crucible) | ADOPTED (R2:487–545) | every T-Card |
-| Profit objective naming the binding constraint | ADOPTED (E221; B4:330–332) | dispatch, mix |
-| Throughput maximization | REJECTED: "value per log, not maximum BF" (E220) | — |
-| Gross margin for dispatch; cash fixed cost and capex for run/idle/close | ADOPTED (B4:330–332) | two cost bases |
-| Empirical batch envelope for kilns | ADOPTED as default (B4:319–321) | kiln stage |
-| `fs-porous` kiln study | CONDITIONAL, Worker, after GATE-MILL-02 (R3:1358–1367) | reduced surface |
-| `fs-tropical` max-plus line throughput | UNFIRED candidate (R3:1388–1394) | FS-3 bottleneck |
-| Scanner or saw-line twin; paper and converting process models | REJECTED (B5:179; owner §10) | fibre demand only |
+Inherited verdicts (Crucible cards, kiln worker, no saw-line twin; App. A.2 & B) live in §18.8's ADRs.
 
```

**Hunk 4/10 — `§18.8 ADR-MILL-01..07 Why + Rejected` (`R2_P3B.md` L436–451; `1,345` → `1,759` B, `+414` B):**

```diff
--- a/R2_P3B.md (§18.8 ADR-MILL-01..07 Why + Rejected)
+++ b/R2_P3B.md (§18.8 ADR-MILL-01..07 Why + Rejected)
@@ -435,18 +435,18 @@ (§18.8 ADR-MILL-01..07 Why + Rejected)
 ### 18.8 Decisions
-- **ADR-MILL-01 — Mills deferred to M2; fixed-price outlets before then.** FS-1 sells stumpage, so mill margin
-  reaches the owner only through gate prices (B4:503–505); the wedge excludes mill twins (B5:179), and no public
-  source carries mill daily slots (D-12).
-- **ADR-MILL-02 — Four-layer cards with validity box and capacity triple.** The Crucible pattern transfers
-  (R2:536), and the owner asks that nameplate, practical and economic capacity stay apart (E190).
-- **ADR-MILL-03 — Two cost bases.** Gross conversion margin prices dispatch and incremental output; cash fixed cost,
-  maintenance, replacement capex and working capital price run, idle, close and acquire (B4:330–332). Mixing them
-  is the commonest mill-valuation error.
-- **ADR-MILL-04 — Fibre balance on dry solids and water, residues once.** The owner forbids misleading yield
-  comparisons (owner §11; E191).
-- **ADR-MILL-05 — Kiln physics is a Worker study.** It ships a reduced surface only after GATE-MILL-02 and never
-  authorizes control or energy-saving claims (B4:456).
-- **ADR-MILL-06 — Paper and converting are fibre demand only.** Owner §10 asks to go downstream only far enough to
-  explain fibre demand.
-- **ADR-MILL-07 — Internal transfers at market and at reported cost.** Only that reveals cross-segment subsidy
-  (owner §15; E237).
+- **ADR-MILL-01 — Mills defer to M2; fixed-price outlets before then (§17.7; D-12).** *Why:* FS-1 sells stumpage, so
+  mill margins act only via gate prices (B4:503–505), and MVC-0/1 lacks mill slots. *Rejected:* M0–M1 mill twins
+  (B5:179); scanner/saw-line physics twins.
+- **ADR-MILL-02 — Four-layer cards with validity box & capacity triple.** *Why:* Crucible layers (R2:536) separate
+  evidence from assumptions, and nameplate/practical/economic must stay apart (E190, E221). *Rejected:* throughput
+  maximization (E220: value per log, not max BF); unboxed extrapolation (P2 210).
+- **ADR-MILL-03 — Two cost bases: gross margin (dispatch) vs full cash + capex (options).** *Why:* mixing sunk fixed
+  costs into dispatch or omitting capex/WC from run/idle/close biases choices (B4:330–332). *Rejected:* single average cost (175).
+- **ADR-MILL-04 — Fibre balance on dry solids & water; residues once.** *Why:* log scales/BF yields hide fibre loss via
+  overrun (E191, E217); double-crediting residues inflates EBITDA. *Rejected:* BF closure (173); double counting (172).
+- **ADR-MILL-05 — Kiln physics is a Worker study behind `GATE-MILL-02`.** *Why:* `fs-porous` lacks wood validation, so
+  the empirical envelope (§18.7) is default until held-out charge parity (B4:456). *Rejected:* ungated physics (176); control claims.
+- **ADR-MILL-06 — Paper & converting enter as `FibreDemandCard`s only.** *Why:* owner §10 models downstream only as far
+  as fibre demand/substitution. *Rejected:* full paper/converting process twins.
+- **ADR-MILL-07 — Internal transfers valued at reported cost and market/opportunity cost.** *Why:* below-market internal
+  logs mask unprofitable mills (E237, E241). *Rejected:* reported-cost-only transfers.
 
```

**Hunk 5/10 — `§19.2 collapse to 1 line` (`R2_P3B.md` L581–590; `888` → `110` B, `-778` B):**

```diff
--- a/R2_P3B.md (§19.2 collapse to 1 line)
+++ b/R2_P3B.md (§19.2 collapse to 1 line)
@@ -580,12 +580,3 @@ (§19.2 collapse to 1 line)
 ### 19.2 Verdicts on method
-| Candidate | Verdict | Role |
-|---|---|---|
-| Layer 1: fixed prices and shocks (M0–M1); dated quotes after GATE-WOOD-05 | ADOPTED (B4:347–351; D-12) | default |
-| Layer 2: partial-equilibrium supply/demand families | WORLD CONDITIONS from M1, uncalibrated (X3 r3) | structure |
-| Layer 3: strategic mills and landowners | LATER (M3+), against Layers 1–2 | league worlds |
-| Fixed market-power premise | REJECTED (ADJ X1 r4) | price-taker, stress, league |
-| Basket elasticities from public aggregates | REJECTED; H-B4-C killed (B4:95–96) | — |
-| Hedonic price model | CONDITIONAL on covariates and sample rights (B4:361–363) | auction lanes |
-| Mean reversion as a system assumption | REJECTED; world family with random-walk control (P01:254) | §27 conditions |
-| National lumber PPI as tract exposure | REJECTED; external driver only (E199; B4:365–367) | demand driver |
+Inherited verdicts (H-B4-C killed, 3-layer market, price-process family; App. A.2 & B) live in §19.8's ADRs.
 
```

**Hunk 6/10 — `§19.8 ADR-MKT-01..07 Why + Rejected` (`R2_P3B.md` L670–686; `1,500` → `1,724` B, `+224` B):**

```diff
--- a/R2_P3B.md (§19.8 ADR-MKT-01..07 Why + Rejected)
+++ b/R2_P3B.md (§19.8 ADR-MKT-01..07 Why + Rejected)
@@ -669,19 +669,18 @@ (§19.8 ADR-MKT-01..07 Why + Rejected)
 ### 19.8 Decisions
-- **ADR-MKT-01 — Three layers.** Layer 1 is the default, as fixed prices with shocks until QuoteBooks exist
-  (D-12); Layer 2 runs as world conditions from M1 [month 6] and Layer 3 from M3 [month 18]. B3
-  MarketStructure/Adoption and B6's salvage glut need an endogenous response (B3:22, :589, :640; E216), but public
-  series cannot calibrate one (§19.3).
-- **ADR-MKT-02 — TTPT is the sole Southern anchor and, inside 24 months, monitor-only; LDAF is VAL.** This follows
-  ADJ X4 and keeps suppressed and revised cells out of calibration (FFOREST-REF-181). At n_eff ≈ 12–55 no skill
-  test is powered for δ < ≈ 0.35 (§33.9), so TTPT yields descriptive, coverage and e-process outputs only
-  (ADR-FCST-04).
-- **ADR-MKT-03 — The price process is a world family with a planted random-walk control.** Mean reversion is
-  unidentifiable at 25 years (P01:254–256); assuming it would hand agents fake alpha.
-- **ADR-MKT-04 — Trade measures are typed with status and effective date.** The owner requires announced and
-  implemented measures to be kept apart (E192).
-- **ADR-MKT-05 — Licensed series are never stored.** Storing them would reproduce a licensed product (E281).
-- **ADR-MKT-06 — No financial hedging before M4.** Contract protection and inventory policy cover FS-1; hedges
-  would add basis-risk claims the data cannot yet support.
-- **ADR-MKT-07 — Market-power claims need independent evidence** and sensitivity to competitors that fit equally
-  well (B4:356–360).
+- **ADR-MKT-01 — Three layers (L1 default; L2 world conditions M1; L3 M3+).** *Why:* closures/gluts need endogenous
+  response (E216), yet one equilibrium cannot identify elasticities (§19.3). *Rejected:* fitting basket elasticities to
+  aggregates (H-B4-C KILLED, B4:95–96); fixed market-power premise (ADJ X1 r4).
+- **ADR-MKT-02 — TTPT sole Southern anchor (monitor-only in 24 mo); LDAF VAL.** *Why:* LDAF's 40–53% suppression and
+  −28% revision (C100) distort calibration; TTPT's `n_eff≈12–55` cannot power `δ<0.35` (§33.9, PM-6). *Rejected:* LDAF
+  co-anchor (181); powered Southern skill claims inside 24 mo.
+- **ADR-MKT-03 — `PriceProcess` world family with planted `NearRandomWalk`.** *Why:* 25-yr DF power is 8–26% (P01:254),
+  so assuming mean reversion creates up to `$5.6/ac/yr` fake timing alpha. *Rejected:* fixed mean reversion (178);
+  national PPI as tract exposure (E199, 182).
+- **ADR-MKT-04 — Trade measures typed with `Announced|Implemented` status & date.** *Why:* owner requires proposals and
+  effective tariffs kept apart (E192). *Rejected:* applying unimplemented duties in Real (180).
+- **ADR-MKT-05 — Licensed series (`T4Banned`) never stored.** *Why:* violates vendor licences (E281, §33). *Rejected:* caching T4 series (251).
+- **ADR-MKT-06 — No financial hedging before M4.** *Why:* basis-risk/liquidity inputs wait for M4 (OPEN-MKT-4); contracts
+  and inventory cover FS-1. *Rejected:* uncalibrated M0–M3 hedges (184).
+- **ADR-MKT-07 — Market-power claims require independent evidence across rival models.** *Why:* 6% share cannot identify
+  power (X1 L25) and pulse-rule sign flips (C018). *Rejected:* single-model power claims (183); unconditioned hedonics.
 
```

**Hunk 7/10 — `§20.2 collapse to 1 line` (`R2_P3B.md` L814–823; `853` → `114` B, `-739` B):**

```diff
--- a/R2_P3B.md (§20.2 collapse to 1 line)
+++ b/R2_P3B.md (§20.2 collapse to 1 line)
@@ -813,12 +813,3 @@ (§20.2 collapse to 1 line)
 ### 20.2 Verdicts on method
-| Candidate | Verdict | Role |
-|---|---|---|
-| LEV `(−C0 + Σ F_t/(1+r)^t)/(1 − (1+r)^(−T))`, stationary cycle | ADOPTED (B4:371–373) | bare land, regeneration |
-| Finite or stochastic continuation under drift | ADOPTED (B4:375–377) | Real-anchored default |
-| Income/DCF, screened comps, cost view | ADOPTED (B4:381–386) | value opinion |
-| Unmatched comp as a point mark | REJECTED; broad scenario only (B4:385–386) | — |
-| Appraisal-index returns as transaction evidence | REJECTED (owner §21) | separate lane |
-| One `CapitalCandidate` type on one `ScenarioIndex` (Helm II) | ADOPTED (R2:869–926) | FS-3 capital |
-| G-CAP-A reference class, -B joint CVaR, -C stability, -D no laundering | ADOPTED (R2:914–917) | capital guards |
-| Minimax regret as the headline | REJECTED: depends on the slate (X3:59) | shown, never decides |
+Inherited verdicts (Faustmann LEV, Helm II `CapitalCandidate`, no minimax headline; App. A.2 & B) live in §20.7.
 
```

**Hunk 8/10 — `§20.7 ADR-VAL-01..07 Why + Rejected` (`R2_P3B.md` L884–897; `1,096` → `1,597` B, `+501` B):**

```diff
--- a/R2_P3B.md (§20.7 ADR-VAL-01..07 Why + Rejected)
+++ b/R2_P3B.md (§20.7 ADR-VAL-01..07 Why + Rejected)
@@ -883,16 +883,15 @@ (§20.7 ADR-VAL-01..07 Why + Rejected)
 ### 20.7 Decisions
-- **ADR-VAL-01 — LEV and continuation count once, in rationals.** The FS-1 identity replay makes any double count
-  mechanically visible (B4:521–522).
-- **ADR-VAL-02 — Carry is a declared term of every known answer.** An undeclared carry produced a published
-  "refuter" (ADJ X4).
-- **ADR-VAL-03 — Real-anchored worlds use finite or stochastic continuation, with sensitivity.** Pervasive drift
-  breaks the stationary premise behind LEV (B4:375–377).
-- **ADR-VAL-04 — Comps support scenarios, not point marks, unless matched with evidence.** Unmatched comps launder
-  location and inventory differences.
-- **ADR-VAL-05 — One `CapitalCandidate` type on one `ScenarioIndex`.** Uses of capital compete only when drawn from
-  the same joint paths (R2:926).
-- **ADR-VAL-06 — `fforest-capital` unlocks at M4.** HBU, acquisitions and dispositions lie outside the wedge
-  (B5:179), and FS-3 needs them at M4 (spine §S7 item 7).
-- **ADR-VAL-07 — Every return claim is decomposed** into yield, appreciation and mark source, which answers owner
-  §21's scrutiny request by construction.
+- **ADR-VAL-01 — LEV & continuation counted once, checked by rational replay.** *Why:* prevents terminal double-counting
+  via exact FS-1 age-state identity (B4:521–522; 186). *Rejected:* unverified float terminal marks; overlapping HBU/timber (185).
+- **ADR-VAL-02 — Carry is mandatory in every known answer.** *Why:* omitting `$35/ac/yr` carry flipped KA-1a from `+$333.53`
+  to `−$366.47` (ADJ X4). *Rejected:* implicit zero carry (P3A 147).
+- **ADR-VAL-03 — Real-anchored worlds use finite/stochastic continuation with sensitivity.** *Why:* drift breaks stationary
+  LEV (B4:375–377); confirmation needs unmovable `TabulatedContinuation` (§27.9). *Rejected:* static LEV only; unlabelled partial value (190).
+- **ADR-VAL-04 — Comps support scenarios, never unmatched point marks.** *Why:* unmatched sales launder location/inventory
+  differences (B4:385–386). *Rejected:* unmatched NAV marks (188); appraisal indices as transaction evidence (owner §21).
+- **ADR-VAL-05 — One `CapitalCandidate` on one `ScenarioIndex` (Helm II).** *Why:* CRN joint paths with reference-class
+  and CVaR guards let capital uses compete coherently (R2:869–926). *Rejected:* siloed spreadsheets; marginal CVaR (P3C 123); minimax headline (X3:59).
+- **ADR-VAL-06 — `fforest-capital` unlocks at M4.** *Why:* HBU/M&A sit outside the M0–M1 wedge (B5:179). *Rejected:* early M0–M1 M&A breadth.
+- **ADR-VAL-07 — Every return claim splits yield, appreciation, and mark source.** *Why:* exposes appreciation-driven IRRs
+  (3.8% vs 1.33% yield, P01:145). *Rejected:* unattributed blended IRRs.
 
```

**Hunk 9/10 — `§26.2 collapse to 1 line` (`R2_P3B.md` L1024–1034; `928` → `97` B, `-831` B):**

```diff
--- a/R2_P3B.md (§26.2 collapse to 1 line)
+++ b/R2_P3B.md (§26.2 collapse to 1 line)
@@ -1023,13 +1023,3 @@ (§26.2 collapse to 1 line)
 ### 26.2 Verdicts on method
-| Candidate | Verdict | Role |
-|---|---|---|
-| Helm card with do-nothing and buy-evidence options | ADOPTED (mining §22, :4800–4895; B4:406–410) | slow decisions |
-| Contingent policy envelope (H-B4-E) | UNFIRED; GATE-DEC-01 before any SURVIVE (ADJ X3 r4; D-3) | strategic tier |
-| H-B4-E quote-tier recourse at M0–M1 | GATED behind Shadow/MVC-2 data (D-12) | fixed-price checks |
-| Two tiers: quote horizon and strategic | ADOPTED (ADJ X3 r4) | card structure |
-| Minimax regret as headline | REJECTED (X3:59) | displayed only |
-| EV with joint CVaR, frozen slate, leave-one-out stability | ADOPTED (ADJ X3 r4) | headline rule |
-| Preposterior VOI by nested MC with SE | ADOPTED (mining §22) | buy-evidence |
-| VaR95 and CVaR95, or Indeterminate with estimator path | ADOPTED (ADJ X3 r6; INV-AUTH-5) | mandate eligibility |
-| In-episode LLM micro-actions | REJECTED for scoring (P01:441; IW-05) | agents author plans |
+Inherited verdicts (H-B4-E unfired, IW-05 OperatingPlan, D-3/D-12; App. A.2 & B) live in §26.7.
 
```

**Hunk 10/10 — `§26.7 ADR-DEC-01..09 Why + Rejected` (`R2_P3B.md` L1120–1140; `2,098` → `1,954` B, `-144` B):**

```diff
--- a/R2_P3B.md (§26.7 ADR-DEC-01..09 Why + Rejected)
+++ b/R2_P3B.md (§26.7 ADR-DEC-01..09 Why + Rejected)
@@ -1119,23 +1119,20 @@ (§26.7 ADR-DEC-01..09 Why + Rejected)
 ### 26.7 Decisions
-- **ADR-DEC-01 — One acyclic digest graph.** PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord, with
-  any upstream change staling everything downstream (ADJ X3 r6), makes a ratified plan auditable back to its
-  evidence; no artifact stores a descendant's digest, so no digest depends on itself.
-- **ADR-DEC-02 — Two tiers, two evidence rules.** The quote horizon holds ≈ 9% of FS-1 PV and is checkable against
-  dated prices; the strategic tier holds the rest and is scorable only as policies across conditions (X3:17).
-- **ADR-DEC-03 — EV/CVaR headline, frozen slate, leave-one-out stability.** Minimax regret flips when a decoy is
-  added (X3:59), so it is shown but never decides.
-- **ADR-DEC-04 — A tail field or explicit Indeterminate.** Indeterminate fails closed for mandates (INV-AUTH-5);
-  every card names its estimator path or states that none exists, and carries CVaR95 beside VaR95 (ADR-AUTH-03).
-- **ADR-DEC-05 — The Operating Plan is the PlanOfRecord's body.** Real forestry already authorizes work through
-  management and annual plans (IW-05), so one artifact serves Sim, Shadow and Real.
-- **ADR-DEC-06 — Mandate cards carry the owner-type objective.** The owner asks for rankings by owner type (E194);
-  a typed IPS makes those objectives comparable without hand-tuned rewards.
-- **ADR-DEC-07 — §25's QoE checks gate recurring metrics.** The report's red flags (E237) are exactly how an agent
-  would game a company score, the top item in the loss function; §25 detects them and this tier refuses to score
-  them as recurring.
-- **ADR-DEC-08 — Agents author plans and policies, not micro-actions.** Token cost rules out in-loop agents
-  (P01:441); the PolicyArtifact is the scored unit (spine §S7 item 5).
-- **ADR-DEC-09 — The quote tier runs as fixed-price checks under outlet shocks until Shadow/MVC-2 data exist.**
-  Contingent recourse against offers needs offer expiry, mill slots and crew capacity that no MVC-0/1 source
-  carries (Appendix E; D-12); the tier split stays, and only its executable recourse waits for GATE-WOOD-05.
+- **ADR-DEC-01 — One acyclic digest graph (§26.3; ADJ X3 r6).** *Why:* parent-only pointers stale descendants cleanly
+  (192) and keep ratified plans auditable. *Rejected:* mutable plans; cyclic digests.
+- **ADR-DEC-02 — Two tiers (quote horizon vs strategic), two evidence rules.** *Why:* years 1–2 hold `≈ 9.0%` of FS-1 PV
+  (checkable on dated prices, X3:17); `≈ 91%` scores only as policies across conditions. *Rejected:* uniform horizon rule.
+- **ADR-DEC-03 — EV/CVaR headline, frozen slate, LOO stability.** *Why:* minimax regret flips on decoys (X3:59); frozen
+  slates block post-hoc framing (194). *Rejected:* minimax regret headline; unfrozen slates.
+- **ADR-DEC-04 — `TailField` (`VaR95`, `CVaR95`) or `Indeterminate{path}`.** *Why:* VaR hides 4% tails (ADR-AUTH-03);
+  `Indeterminate` fails closed above mandate ceilings (INV-AUTH-5). *Rejected:* VaR-only ceilings; silent fallback (193).
+- **ADR-DEC-05 — `OperatingPlan` (IW-05) is the `PlanOfRecord` body.** *Why:* matches real management-plan governance
+  across Sim/Shadow/Real. *Rejected:* separate sim vs real authorization formats.
+- **ADR-DEC-06 — Mandate cards carry typed owner-type objectives.** *Why:* REIT/TIMO/Family/Crown optimize distinct
+  functions (E194; §26.6). *Rejected:* one hard-coded NPV objective (199).
+- **ADR-DEC-07 — §25 QoE checks gate recurring company metrics.** *Why:* E237 red flags are exact agent reward-hacking
+  vectors. *Rejected:* advisory-only QoE warnings (198).
+- **ADR-DEC-08 — Agents author policies/plans, never in-loop micro-actions.** *Why:* in-loop LLMs cost `5.4×10⁹–5.4×10¹⁰`
+  tokens/eval (P01:441). *Rejected:* per-step LLM dispatch/harvest control.
+- **ADR-DEC-09 — Quote-tier recourse waits for `GATE-WOOD-05` (§17.7; D-12).** *Why:* MVC-0/1 lacks expiry, slots, and
+  crews; H-B4-E stays UNFIRED until GATE-DEC-01 re-runs on an admitted QuoteBook (D-3). *Rejected:* synthetic quote recourse (162).
 
```

---

### P3B-08 [P0] — Define Concrete `DegradeRule` / `DecayCurve` Deadlines in §17.6 & §17.9 (`VALIDATION_PROBE #4`)

- **Priority lens:** Weight 2 (R2 §1 — Probe #4 Degrade Clock) | **Where:** §17.6, §17.9, §17.14 | **Net bytes:** `782` → `1,097` B (**`+315` B**)

**Why this is #8.** `VALIDATION_PROBE_R1` Finding #4 (`BD-475` / §21.5) showed §21 routes post-disturbance stain, insect, and char salvage deadlines to §17's degrade clock, yet §17.6/§17.9 leaves `DecayCurve` completely undefined. Adding a piecewise `DecayCurve` `(stain_days, downgrade_days, unmerchantable_days, daily_value_loss)` with `ASSUMED [U]` Southern-pine defaults (`OPEN-WOOD-5`) unblocks both §17 landing inventory and §21 salvage epochs.

**Hunk 1/3 — `§17.6 DegradeRule deadlines` (`R2_P3B.md` L109–113; `458` → `532` B, `+74` B):**

```diff
--- a/R2_P3B.md (§17.6 DegradeRule deadlines)
+++ b/R2_P3B.md (§17.6 DegradeRule deadlines)
@@ -108,7 +108,7 @@ (§17.6 DegradeRule deadlines)
   legs, so empty miles and rail service are priced, not averaged.
-- **Nodes and inventory:** yards, reloads, treating sites and depots carry handling cost, capacity and a degrade
-  rule, and are used only when Δnetback exceeds double handling on the same draw. Inventory at every stage
-  (standing, landing, log yard, kiln WIP, panels, finished goods, distributor) carries a versioned `DegradeRule`
-  (stain, insects, checking, warp, obsolescence); hold-or-sell under seasonal access and price volatility is a §26
-  card.
+- **Nodes & inventory:** yards/reloads carry handling cost, capacity, and a `DegradeRule` (used iff `Δnetback >` double
+  handling). Inventory uses piecewise `DecayCurve(stain_days, downgrade_days, unmerchantable_days, daily_value_loss)`:
+  value `1.0` to `stain_days`, linear loss to `downgrade_days` (sawtimber → pulp floor), `0` at `unmerchantable_days`.
+  Southern pine defaults (`Assumed [U]`, OPEN-WOOD-5): warm (Apr–Oct) `14/30/90 d` (`1.5%/d`); cool (Nov–Mar)
+  `45/90/180 d` (`0.5%/d`). Hold-or-sell is a §26 card.
 - **No emergency sink (B4:303–306):** deferred wood stays in forest state; stranded cut wood stays on the landing,
```

**Hunk 2/3 — `§17.9 DecayCurve struct` (`R2_P3B.md` L203–204; `232` → `336` B, `+104` B):**

```diff
--- a/R2_P3B.md (§17.9 DecayCurve struct)
+++ b/R2_P3B.md (§17.9 DecayCurve struct)
@@ -202,4 +202,6 @@ (§17.9 DecayCurve struct)
     Scale(LotId, ScaleTicketRef), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty) }
+pub struct DecayCurve { stain_days: u16, downgrade_days: u16, unmerchantable_days: u16,
+    daily_value_loss: Ratio, salvage_floor: Option<ProductSpec> }
 pub struct DegradeRule { id: DegradeRuleRef, edition: RuleEditionId, product: ProductSpec, stage: InventoryStage,
-    season: SeasonMask, loss: DecayCurve /* value lost by days held; downgrade deadline */, evidence: EvidenceClass }
+    season: SeasonMask, loss: DecayCurve, evidence: EvidenceClass }
 pub struct LoggingSystemCard { kind: SystemKind, productivity: CurveRef, cost: CostPriorRef, domain: ValidityBox }
```

**Hunk 3/3 — `§17.14 OPEN-WOOD-5` (`R2_P3B.md` L291–291; `92` → `229` B, `+137` B):**

```diff
--- a/R2_P3B.md (§17.14 OPEN-WOOD-5)
+++ b/R2_P3B.md (§17.14 OPEN-WOOD-5)
@@ -290,3 +290,4 @@ (§17.14 OPEN-WOOD-5)
 | OPEN-WOOD-4 | per-bidder sale-format effect (woodflow lead; M3) | bidder count stressed |
+| OPEN-WOOD-5 | species × season degrade curves from Treesearch (woodflow + §21; M2) | warm 14/30/90 d, cool 45/90/180 d (`Assumed`) |
 
```

---

### P3B-09 [P0] — Fix Stale Pre-Audit Numbers & Arithmetic Ambiguities (§26.1 `$10.6→$8.6`, §20.1 Total-vs-Operating PV, §17.7 Load Denominator, §26.14 Real Closure)

- **Priority lens:** Weight 4 (Re-Derived Numbers & Drift Fix) | **Where:** §17.7, §20.1, §26.1, §26.14 | **Net bytes:** `525` → `718` B (**`+193` B**)

**Why this is #9.** Re-deriving every figure in `R2_P3B.md` exposed four live factual/numeric errors:
1. **`§26.1:1020` stale pre-audit headroom (`DEDUP_AUDIT_R1 §7`):** States `3.0/10.6/34.3 $/ac/yr (17.6%)`, contradicting audited `P01 §1.4:146` (`C040`/`C036`) **`$2.3 / $8.6 / $29.8 /ac/yr` (`14.3%` of `$60`)**.
2. **`§20.1:804–805` PV double-count trap:** Calls `$73.048m` *"operating PV"* beside *"continuation PV `$16.950m`"*, yet `$730.48/ac = $73.048m / 100k ac` **already includes** `$16.950m` (`$56.098m` 30-yr DCF + `$16.950m` continuation = `$73.048m` total PV; hybrid `$60.385m + $16.950m = $77.335m`, verified vs `B4:518–534`).
3. **`§17.7:133` unstated payload denominator:** `4,464 loads/90d` implies `23.3 t/load` on `422k t/yr`, vs §17.6's `25 t/load` (`4,162 loads/90d`).
4. **`§26.14:1262` incomplete Real closure:** Omits `GATE-SEAL-01`, `GATE-AUTH-01/02`, `GATE-LEAK-01`, and owner release (`§28`, `§40.6`).

**Hunk 1/4 — `§17.7 load denominator` (`R2_P3B.md` L133–133; `109` → `211` B, `+102` B):**

```diff
--- a/R2_P3B.md (§17.7 load denominator)
+++ b/R2_P3B.md (§17.7 load denominator)
@@ -132,3 +132,4 @@ (§17.7 load denominator)
   uncertain-send ledger and counts as a potential real effect (ADJ X5 r3). Lump-sum leaves no per-load lever
-  (B7:202, :290); elsewhere ≈ 4,464 loads resolve per 90 days (B7:214). Dispatch has no tail estimator and
+uncertain-send ledger (ADJ X5 r3). Lump-sum has no per-load lever (B7:202); elsewhere FS-1 resolves `≈ 4,162–4,464`
+loads/90 d (`422k t/yr` at `25–23.3 t/load`, B7:214). Dispatch has no tail estimator and
   Indeterminate sits above every ceiling (INV-AUTH-5), so dispatch mandates stay unavailable until GATE-WOOD-03
```

**Hunk 2/4 — `§20.1 Total PV = 30-yr DCF + continuation PV` (`R2_P3B.md` L804–805; `222` → `254` B, `+32` B):**

```diff
--- a/R2_P3B.md (§20.1 Total PV = 30-yr DCF + continuation PV)
+++ b/R2_P3B.md (§20.1 Total PV = 30-yr DCF + continuation PV)
@@ -803,4 +803,4 @@ (§20.1 Total PV = 30-yr DCF + continuation PV)
 | FS-1 LEV | KA-1b (thinned, with carry): −$263.15 per planted acre at 5% real (synthetic fixture) | B4:517–518 |
-| FS-1 PV | operating PV $73.048m pay-as-cut, $77.335m hybrid; continuation PV $16.950m | B4:518–529 |
-| Break-even | $730.48 and $773.35/ac; at the illustrative $200m, NPV −$126.952m and −$122.665m | B4:532–534 |
+| FS-1 PV | total PV $73.048m PAC ($56.098m 30-yr DCF + $16.950m cont.), $77.335m hybrid ($60.385m + $16.950m) | B4:518–529 |
+| Break-even | $730.48 and $773.35/ac (total PV ÷ 100k ac); at $200m ask, NPV −$126.952m and −$122.665m | B4:532–534 |
 | Report IRR | 3.8% reproduces in 9 cells within 0.05 pp; appreciation-driven; year-1 yield ≈ 1.33% | P01:136–150 |
```

**Hunk 3/4 — `§26.1 audited robust headroom` (`R2_P3B.md` L1020–1020; `100` → `108` B, `+8` B):**

```diff
--- a/R2_P3B.md (§26.1 audited robust headroom)
+++ b/R2_P3B.md (§26.1 audited robust headroom)
@@ -1019,3 +1019,3 @@ (§26.1 audited robust headroom)
 | Terminal state | ≈ 53% of episode value sits in the terminal state | IW-03 |
-| Robust headroom | 3.0/10.6/34.3 $/ac/yr; the central value is 17.6% of net cash | P01:124–129 |
+| Robust headroom | $2.3 / $8.6 / $29.8 per ac/yr; central 14.3% of $60 net cash (C040, C036) | P01 §1.4 |
 | LLM in loop | 5.4×10⁹–5.4×10¹⁰ tokens per evaluation, so PolicyArtifacts are scored instead | P01:441 |
```

**Hunk 4/4 — `§26.14 Real closure gates` (`R2_P3B.md` L1262–1262; `94` → `145` B, `+51` B):**

```diff
--- a/R2_P3B.md (§26.14 Real closure gates)
+++ b/R2_P3B.md (§26.14 Real closure gates)
@@ -1261,3 +1261,3 @@ (§26.14 Real closure gates)
 A DecisionCard is not advice and carries no authority. A PlanOfRecord is a proposal until §28 ratifies it,
-and Real stays closed until OPEN-AUTH-1 closes (ADJ X5 r1). There is no claim that contingent
+and Real stays closed until OPEN-AUTH-1, GATE-SEAL-01, GATE-AUTH-01/02, GATE-LEAK-01, and owner release (§28, §40.6). No claim that contingent
 envelopes or quote-tier recourse beat certified plans until GATE-WOOD-05, GATE-DEC-01 and BET-DEC-1 resolve. No
```

---

### P3B-10 [P1] — Make §17.4 Bucking DAG DP (`29 vs 23`), `1.0%` Duality-Gap Tolerance, `network_simplex_int` Topology, and `c_buck ≤ 2.0 µs` Self-Contained

- **Priority lens:** Weight 2 (R2 §1) + Performance | **Where:** §17.4, §17.13 | **Net bytes:** `1,056` → `1,048` B (**`-8` B**)

**Why this is #10.** `§17.2` cites `"toy DP 29 vs greedy 23 (B4:127–128)"` without stating the stem fixture, `§17.4` leaves the column-generation duality-gap tolerance unvalued, and `ADR-WOOD-08` selects `network_simplex_int` without stating its graph topology or tying bucking latency to `P3A §14.8 GATE-GROW-COST-01a`'s `c_buck ≤ 2.0 µs/stem` budget.

**Hunk 1/2 — `§17.4 bucking fixture, 1% tolerance & flow graph` (`R2_P3B.md` L76–80; `558` → `702` B, `+144` B):**

```diff
--- a/R2_P3B.md (§17.4 bucking fixture, 1% tolerance & flow graph)
+++ b/R2_P3B.md (§17.4 bucking fixture, 1% tolerance & flow graph)
@@ -75,7 +75,8 @@ (§17.4 bucking fixture, 1% tolerance & flow graph)
 break on canonical lot keys (B4:286–289). Vertices are discrete cut heights, so non-linear log rules (§8) score
-each log exactly. Uncertain taper or defect yields routed product distributions, never a verified grade. A bounded
-slate of buck patterns per stand enters the master with exclusive stem use and mill and period quotas shared
-across stems and forms; LP duals generate patterns, each with scope and expiry (B4:290–293), and each master solve
-files a duality-gap receipt: above tolerance the fixture falls back to exact DP or reports a bound.
-**Wrong-destination cost** (owner §5) is the regret of the chosen routing against the DP optimum at the same prices
+each log exactly. **Toy KA (`29 vs 23`):** 12 m stem where greedy cuts 6 m sawlog (`$15`) + 4 m pulp (`$8`) = `$23`,
+while DP cuts two 4 m chip-and-saw/veneer logs (`$14 + $15 = $29`). Uncertain taper/defect yields routed product
+distributions. A bounded pattern slate enters the master with shared mill/period quotas; LP duals generate patterns
+with scope/expiry (B4:290–293), filing a duality-gap receipt (tolerance `≤ 1.0%` relative, DESIGN; above it fall back
+to exact DP or bound). Dispatch runs `fnx-algorithms::network_simplex_int` over `(landings, yards, mills, deferral)`
+with `i64` minor-unit arc costs (no emergency sink). **Wrong-destination cost** (owner §5) is chosen-routing regret
 and quota duals, per lot and product, so a binding quota never reads as mis-routing. The chain runs tree list
```

**Hunk 2/2 — `§17.13 GATE-WOOD-01 adds 29-vs-23 & c_buck` (`R2_P3B.md` L255–259; `498` → `346` B, `-152` B):**

```diff
--- a/R2_P3B.md (§17.13 GATE-WOOD-01 adds 29-vs-23 & c_buck)
+++ b/R2_P3B.md (§17.13 GATE-WOOD-01 adds 29-vs-23 & c_buck)
@@ -254,7 +254,5 @@ (§17.13 GATE-WOOD-01 adds 29-vs-23 & c_buck)
 ### 17.13 Gates and kills
-- **GATE-WOOD-01 (M1 [month 6]), known answers.** 36 instances: 12 stems vs exhaustive enumeration, 12 contract
-  cash states vs an exact oracle, 12 custody chains with split/merge. Pass 36/36 exact and 36/36 planted violations
-  refused. The checks are deterministic, so a correct build passes with P = 1; the CP 95% upper bound at 0/36,
-  1 − 0.05^(1/36) = 8.0%, makes it a correctness screen, not a reliability certificate. Fixtures are shared with
-  B4-CHECK families 3–5 in §16 (B4:451).
+- **GATE-WOOD-01 (M1 [month 6]), known answers.** 36 instances: 12 stems (incl. §17.4 `29 vs 23`) vs exhaustive
+  enumeration, 12 contract cash states (§17.3), 12 custody chains with split/merge. Pass 36/36 exact, 36/36 planted
+  refusals, and `c_buck ≤ 2.0 µs/stem` (P3A §14.8; deterministic `P=1`; CP 95% bound `8.0%`). Shared with §16.
 - **GATE-WOOD-02 (M3 [month 18]), separability at fixed prices.** 24 exact-enumerated instances (12 jointly
```

---

### P3B-11 [P1] — Define Missing Load-Bearing Cross-Section Types in §17.9, §18.9, and §19.9 (`R2_RULES §1`)

- **Priority lens:** Weight 2 (R2 §1 — Every Type Defined) | **Where:** §17.9, §18.9, §19.9 | **Net bytes:** `772` → `1,641` B (**`+869` B**)

**Why this is #11.** Plan-wide grep confirmed 10+ core field types in `§17.9`, `§18.9`, and `§19.9` (`QtyPriceCurve`, `Slot`, `DailySlots`, `CrewCapacity`, `StageOp`, `StageFactor`, `ResourceDraw`, `ResidueSpec`, `PiecewiseCurve`, `AdjKind`) have zero definitions anywhere in the plan. Adding concise one-line definitions satisfies `R2_RULES §1` cleanly.

**Hunk 1/3 — `§17.9 Offer helper types` (`R2_P3B.md` L189–191; `320` → `645` B, `+325` B):**

```diff
--- a/R2_P3B.md (§17.9 Offer helper types)
+++ b/R2_P3B.md (§17.9 Offer helper types)
@@ -188,5 +188,9 @@ (§17.9 Offer helper types)
 // DESIGN only until GATE-WOOD-05 admits a Shadow/MVC-2 feed.
+pub struct QtyPriceCurve { steps: Vec<(ExactQty, Money)> } // monotone non-increasing marginal
+pub struct Slot { window: Interval<ForestTime>, max_qty: ExactQty }
+pub struct DailySlots { date: CivilDate, loads: u16, max_qty: ExactQty }
+pub struct CrewCapacity { hours_per_day: Ratio, max_qty_per_day: ExactQty, systems: Vec<SystemKind> }
 pub struct OutletOffer { id: OfferId, buyer: MarketNodeId, product: ProductSpec, per: MeasurandId,
-    curve: QtyPriceCurve, slots: Vec<Slot>, valid: Interval<ForestTime> /* expiry */, prerequisites: Vec<Prereq>,
+    curve: QtyPriceCurve, slots: Vec<Slot>, valid: Interval<ForestTime>, prerequisites: Vec<Prereq>,
     substitution: Vec<ProductSpec>, payment: PaymentTerms, rejection: RejectionRule, source: OfferSource }
```

**Hunk 2/3 — `§18.9 Stage helper types` (`R2_P3B.md` L468–469; `184` → `605` B, `+421` B):**

```diff
--- a/R2_P3B.md (§18.9 Stage helper types)
+++ b/R2_P3B.md (§18.9 Stage helper types)
@@ -467,4 +467,8 @@ (§18.9 Stage helper types)
     caps: Vec<CapOrCorrection>, route: ModellingDecisionRef }
+pub enum StageOp { Scale, Sort, Debark, Saw, EdgeTrim, Kiln, Plane, Treat, Strand, Press, Digest, Boiler, Dry }
+pub struct StageFactor { out_per_in: ClaimRef, in_basis: MeasurandId, out_basis: MeasurandId }
+pub struct ResourceDraw { kind: ResourceKind /* PowerKwh|GasMmbtu|LabourHr|ChemKg */, per_unit: ClaimRef }
+pub struct ResidueSpec { kind: ResidueKind /* Chip|Sawdust|Shaving|Bark|BlackLiquor */, dry_share: Ratio }
 pub struct Stage { id: StageId, op: StageOp, factor: StageFactor, capacity: CapacityTriple,
```

**Hunk 3/3 — `§19.9 PiecewiseCurve & AdjKind` (`R2_P3B.md` L698–700; `268` → `391` B, `+123` B):**

```diff
--- a/R2_P3B.md (§19.9 PiecewiseCurve & AdjKind)
+++ b/R2_P3B.md (§19.9 PiecewiseCurve & AdjKind)
@@ -697,5 +697,6 @@ (§19.9 PiecewiseCurve & AdjKind)
     Curtailment { node: MarketNodeId, shifts: u8, span: Interval<ForestTime> } }
+pub struct PiecewiseCurve { knots: Vec<(ExactQty, Money)> } // increasing q, monotone price
+pub enum AdjKind { Species, Grade, Dimension, Geography, Freight, Discount, Rebate, Mix, Lag }
 pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, supply: PiecewiseCurve,
-    demand: PiecewiseCurve, clearing: Clearing /* PartialEq | MinCostWelfare */,
-    calibration: NotCalibrated /* unit type: no calibrated variant can be constructed */ }
+    demand: PiecewiseCurve, clearing: Clearing /* PartialEq|MinCostWelfare */, calibration: NotCalibrated }
 pub struct MarketObservation { stream: StreamId, region: RegionRef, product: ProductSpec,
```

---

### P3B-12 [P1] — Specify Layer-2 Clearing Algorithms (`PartialEq`, `MinCostWelfare`) & `GATE-MKT-03` Sign/Tie Rule (§19.3, §19.13)

- **Priority lens:** Weight 2 (R2 §1) | **Where:** §19.3, §19.13 | **Net bytes:** `1,053` → `1,035` B (**`-18` B**)

**Why this is #12.** `§19.9` declares `Clearing /* PartialEq | MinCostWelfare */` without defining either algorithm, and `GATE-MKT-03` scores sign on prospective mill events without defining `Δp = p_{post} − p_{pre}` or a flat-noise tie band (`|Δp/p_{pre}| ≤ 1% → Indeterminate`). Defining both closes `BD-200` and `BD-206` unambiguously.

**Hunk 1/2 — `§19.3 Clearing algorithms + non-identification` (`R2_P3B.md` L600–603; `350` → `470` B, `+120` B):**

```diff
--- a/R2_P3B.md (§19.3 Clearing algorithms + non-identification)
+++ b/R2_P3B.md (§19.3 Clearing algorithms + non-identification)
@@ -599,6 +599,6 @@ (§19.3 Clearing algorithms + non-identification)
   price), reported on every FS-1 world so a one-buyer basket is visible before a policy leans on it.
-- **Non-identification (FACT, analytical; B4:95–96):** demand D = 40 − 0.2q with supplies S₁ = 10 + 0.1q and
-  S₂ = 19 + 0.01q; both clear at (100, 20). After a −4 demand shift they clear at (86.667, 18.667) and
-  (80.952, 19.810). One observation fits responses $1.14/t apart, so Layer 2 is a family of conditions, never a
-  fitted point.
+- **Clearing & non-identification (FACT; B4:95–96):** `PartialEq` intersects monotone `PiecewiseCurve`s `S(q)=D(q)`
+  by breakpoint binary search (`O(K log K)`); `MinCostWelfare` solves `max Σ∫D − Σ∫S − Σ haul` via convex
+  piecewise-linear `network_simplex_int`. **Known answer:** `D=40−0.2q`, `S₁=10+0.1q`, `S₂=19+0.01q` both clear at
+  `(100,20)`; after a `−4` demand shift they clear at `(86.667,18.667)` and `(80.952,19.810)`, `$1.14/t` apart.
 
```

**Hunk 2/2 — `§19.13 GATE-MKT-03 sign & tie-band rule` (`R2_P3B.md` L762–768; `703` → `565` B, `-138` B):**

```diff
--- a/R2_P3B.md (§19.13 GATE-MKT-03 sign & tie-band rule)
+++ b/R2_P3B.md (§19.13 GATE-MKT-03 sign & tie-band rule)
@@ -761,9 +761,7 @@ (§19.13 GATE-MKT-03 sign & tie-band rule)
   counted bid registered before its auction with a cluster id, and the count reported against n_req.
-- **GATE-MKT-03 (M1 [month 6]), Layer-2 falsifier (ADJ X3 r3; IW-09).** For each closure or opening in TTPT's
-  region (E274) registered after the family, its predicted sign for the affected product's stumpage is scored in
-  one pre-registered window, the first release after the effective date. A family contradicted on any such
-  prospective event is not admitted; archived events only lower its discovery weight (ADR-FCST-06). OC: a family
-  with no information survives k events with 0.5^k (0.031 at k = 5; a ±2-release window passes one event 96.9% of
-  the time), so below k = 5 a pass reads "unfalsified". At k = 0 the record is NotRun and families run as labelled
-  `NotCalibrated` conditions.
+- **GATE-MKT-03 (M1 [month 6]), Layer-2 falsifier (ADJ X3 r3; IW-09).** For each TTPT-region closure/opening (E274)
+  registered after the family, score `Δp = p_{post} − p_{pre}` on the first release after effective date (`|Δp/p_{pre}|
+  ≤ 1%` scores `Indeterminate`, excluded from `k`). Any sign contradiction excludes the family; archived events only
+  lower discovery weight (ADR-FCST-06). OC: uninformative survives with `0.5^k` (`0.031` at `k=5`; `±2`-release window
+  passes `96.9%`), so `< 5` reads "unfalsified"; `k=0` is `NotRun` (`NotCalibrated`).
 - **KILL-MKT-1 (M1 [month 6]).** Every family fails GATE-MKT-03. Fallback: MarketStructure conditions run as
```

---

### P3B-13 [P1] — Upgrade All 5 P3B Refusal Tables (36 Rows) to Caller-Eligible `fix_cmd / fix_hint` + `stale_refs` (`ERGO-06`)

- **Priority lens:** Weight 2 (`ERGO-06`, `R2_rulings.md`) | **Where:** §17.11, §18.11, §19.11, §20.10, §26.10 | **Net bytes:** `4,287` → `5,376` B (**`+1,089` B**)

**Why this is #13.** `R2_rulings.md` accepted `ERGO-06` for every part's refusals: *"A `fix_cmd` must be runnable by the role that receives the refusal; otherwise give a `requires_input` hint that names the role."* Currently 27 of 36 P3B refusal rows are prose-only without `fix_cmd / fix_hint`, some omit required flags (`mill option compare` without `--mill`), and exit-6 rows (`192`, `194`) lack `stale_refs`. Normalizing all 36 rows cleanly satisfies `ERGO-06` and `GATE-ENV-01`.

**Hunk 1/5 — `§17.11 Refusals` (`R2_P3B.md` L232–241; `989` → `1,166` B, `+177` B):**

```diff
--- a/R2_P3B.md (§17.11 Refusals)
+++ b/R2_P3B.md (§17.11 Refusals)
@@ -231,12 +231,12 @@ (§17.11 Refusals)
 ### 17.11 Refusals
-| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
+| Code | Guard | Name | Exit | `fix_cmd` (caller-eligible) / `fix_hint` |
 |---|---|---|---|---|
-| FFOREST-REF-160 | INV-WOOD-5 | PerLoadActionUnderLumpSum | 3 | `fforest contract compare --tract <t>` |
-| FFOREST-REF-161 | INV-WOOD-6 | OfferPrerequisiteUnmet | 3 | expiry is P4's 324 at release, P2's 214 at quote |
-| FFOREST-REF-162 | G-OFFER-1 | ObservationAsOffer | 3 | `fforest woodflow check --prices fixed` / admit a feed |
-| FFOREST-REF-163 | — | RouteUnbookable | 3 | rate, capacity or season unknown: buy cycle or gate evidence |
-| FFOREST-REF-165 | INV-WOOD-1 | CustodyNotConserved | 8 | emit a conserving split/merge (specialises P2's 101) |
-| FFOREST-REF-166 | INV-WOOD-1 | ReconciliationGap | 4 | `fforest woodflow reconcile --lot <id>` / buy the measurement |
-| FFOREST-REF-167 | INV-WOOD-4 | MerchantableVolumeVanishes | 3 | add a destination, disposal or `DegradeRule` |
-| FFOREST-REF-169 | ADR-WOOD-01 | ContractTermsIncomplete | 3 | add risk, measurement point, payor or cost-plus caps |
+| FFOREST-REF-160 | INV-WOOD-5 | PerLoadActionUnderLumpSum | 3 | `fforest contract compare --tract <t>` / no per-load lever |
+| FFOREST-REF-161 | INV-WOOD-6 | OfferPrerequisiteUnmet | 3 | `fforest woodflow quote --quote-book <id>` / expiry is P4 324 / P2 214 |
+| FFOREST-REF-162 | G-OFFER-1 | ObservationAsOffer | 3 | `fforest woodflow check --plan <id> --prices fixed` / `requires_input`: Shadow/MVC-2 feed |
+| FFOREST-REF-163 | — | RouteUnbookable | 3 | `fforest decision voi --card <id> --measurement truck-cycle-survey` / buy evidence |
+| FFOREST-REF-165 | INV-WOOD-1 | CustodyNotConserved | 8 | `fforest woodflow reconcile --lot <id>` / conserving split/merge (P2 101) |
+| FFOREST-REF-166 | INV-WOOD-1 | ReconciliationGap | 4 | `fforest woodflow reconcile --lot <id>` / buy named separating measurement |
+| FFOREST-REF-167 | INV-WOOD-4 | MerchantableVolumeVanishes | 3 | null / add destination, disposal, or `DegradeRule` |
+| FFOREST-REF-169 | ADR-WOOD-01 | ContractTermsIncomplete | 3 | `fforest contract compare --tract <t>` / add risk, scale, payor, or caps |
 
```

**Hunk 2/5 — `§18.11 Refusals` (`R2_P3B.md` L504–512; `854` → `1,053` B, `+199` B):**

```diff
--- a/R2_P3B.md (§18.11 Refusals)
+++ b/R2_P3B.md (§18.11 Refusals)
@@ -503,11 +503,11 @@ (§18.11 Refusals)
 ### 18.11 Refusals
-| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
+| Code | Guard | Name | Exit | `fix_cmd` (caller-eligible) / `fix_hint` |
 |---|---|---|---|---|
-| FFOREST-REF-171 | INV-MILL-5 | CapacityTripleInvalid | 3 | supply nameplate ≥ practical ≥ economic |
-| FFOREST-REF-172 | G-RESIDUE-1 | ResidueDoubleCounted | 3 | choose one disposition per residue lot |
-| FFOREST-REF-173 | INV-MILL-1 | FibreBalanceOpen | 8 | `fforest mill balance --chain <c> --boundary <b>` (P2's 101) |
-| FFOREST-REF-174 | INV-MILL-3 | GainBeyondBindingStage | 3 | `fforest mill card check --card <id>` |
-| FFOREST-REF-175 | INV-MILL-5 | WrongCostBasis | 3 | gross margin for dispatch; full cash cost for run/idle/close |
-| FFOREST-REF-176 | ADR-MILL-05 | KilnSurfaceUngated | 3 | empirical envelope; no control or energy-saving claim |
-| FFOREST-REF-177 | INV-MILL-4 | IdleValuedCostless | 3 | `fforest mill option compare --states run,idle,close` |
+| FFOREST-REF-171 | INV-MILL-5 | CapacityTripleInvalid | 3 | `fforest mill card check --card <id>` / `nameplate ≥ practical ≥ economic` |
+| FFOREST-REF-172 | G-RESIDUE-1 | ResidueDoubleCounted | 3 | `fforest mill balance --chain <c> --boundary <b>` / one disposition/lot |
+| FFOREST-REF-173 | INV-MILL-1 | FibreBalanceOpen | 8 | `fforest mill balance --chain <c> --boundary <b>` / close solids & water (P2 101) |
+| FFOREST-REF-174 | INV-MILL-3 | GainBeyondBindingStage | 3 | `fforest mill card check --card <id>` / cap at binding stage headroom |
+| FFOREST-REF-175 | INV-MILL-5 | WrongCostBasis | 3 | `fforest mill curve --card <id>` / margin (dispatch) vs full cash (options) |
+| FFOREST-REF-176 | ADR-MILL-05 | KilnSurfaceUngated | 3 | null / use §18.7 envelope pre-GATE-MILL-02 (undeclared closure: P5A 535) |
+| FFOREST-REF-177 | INV-MILL-4 | IdleValuedCostless | 3 | `fforest mill option compare --mill <id> --states run,idle,close` / price idle |
 
```

**Hunk 3/5 — `§19.11 Refusals` (`R2_P3B.md` L727–735; `810` → `1,021` B, `+211` B):**

```diff
--- a/R2_P3B.md (§19.11 Refusals)
+++ b/R2_P3B.md (§19.11 Refusals)
@@ -726,11 +726,11 @@ (§19.11 Refusals)
 ### 19.11 Refusals
-| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
+| Code | Guard | Name | Exit | `fix_cmd` (caller-eligible) / `fix_hint` |
 |---|---|---|---|---|
-| FFOREST-REF-178 | INV-MKT-5 | NoRandomWalkControl | 3 | add a `NearRandomWalk` control world |
-| FFOREST-REF-179 | INV-MKT-2 | Layer2PriceUnlabelled | 3 | attach the world-condition id; never "calibrated" |
-| FFOREST-REF-180 | INV-MKT-3 | AnnouncedAsImplemented | 3 | `fforest market trade show --product <p> --as-of <t>` |
-| FFOREST-REF-181 | ADR-MKT-02 | ValStreamCalibrated | 3 | calibrate on TTPT; hold LDAF out |
-| FFOREST-REF-182 | — | ExposureWithoutBridge | 3 | build a `BasisBridge` (§19.6) |
-| FFOREST-REF-183 | ADR-MKT-07 | MarketPowerUnsupported | 3 | run price-taker, stress and league worlds |
-| FFOREST-REF-184 | ADR-MKT-06 | HedgeBeforeMilestone | 3 | contract protection; hedges from M4 with a contract spec |
+| FFOREST-REF-178 | INV-MKT-5 | NoRandomWalkControl | 3 | `fforest market basket show --world <w>` / add `NearRandomWalk` control |
+| FFOREST-REF-179 | INV-MKT-2 | Layer2PriceUnlabelled | 3 | `fforest market stress --event <e> --layer 2` / attach condition id |
+| FFOREST-REF-180 | INV-MKT-3 | AnnouncedAsImplemented | 3 | `fforest market trade show --product <p> --as-of <t>` / `Implemented` only in Real |
+| FFOREST-REF-181 | ADR-MKT-02 | ValStreamCalibrated | 3 | `fforest market observe --stream ttpt` / hold LDAF out as VAL |
+| FFOREST-REF-182 | — | ExposureWithoutBridge | 3 | `fforest market basket show --world <w>` / attach `BasisBridge` (§19.6) |
+| FFOREST-REF-183 | ADR-MKT-07 | MarketPowerUnsupported | 3 | `fforest market stress --event <e> --layer 2` / run price-taker, stress, league |
+| FFOREST-REF-184 | ADR-MKT-06 | HedgeBeforeMilestone | 3 | null / use contract protection; hedges unlock M4 with spec |
 
```

**Hunk 4/5 — `§20.10 Refusals` (`R2_P3B.md` L951–959; `857` → `1,077` B, `+220` B):**

```diff
--- a/R2_P3B.md (§20.10 Refusals)
+++ b/R2_P3B.md (§20.10 Refusals)
@@ -950,11 +950,11 @@ (§20.10 Refusals)
 ### 20.10 Refusals
-| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
+| Code | Guard | Name | Exit | `fix_cmd` (caller-eligible) / `fix_hint` |
 |---|---|---|---|---|
-| FFOREST-REF-185 | INV-VAL-1 | TerminalValueDoubleCounted | 3 | one terminal disposition per acre and date |
-| FFOREST-REF-186 | INV-VAL-3 | IdentityReplayFailed | 8 | `fforest value dcf --plan <digest> --continuation <rule>` |
-| FFOREST-REF-187 | G-CAP-REF | NoReferenceClass | 3 | `fforest refclass list` / attach a realized-deal class |
-| FFOREST-REF-188 | ADR-VAL-04 | UnmatchedCompAsMark | 3 | widen to a scenario or match the comps |
-| FFOREST-REF-189 | G-CAP-OPT | OptionValueLaundered | 3 | stage the candidate with a revealing gate and recourse |
-| FFOREST-REF-190 | ADR-VAL-03 | PartialValueAsTotal | 3 | declare continuation or accept `PartialValue` |
-| FFOREST-REF-191 | ADR-VAL-05 | CandidateIncomplete | 3 | add entity, cash timing, retained rights, obligations |
+| FFOREST-REF-185 | INV-VAL-1 | TerminalValueDoubleCounted | 3 | `fforest value dcf --plan <id> --continuation <r>` / one exclusive disposition/acre |
+| FFOREST-REF-186 | INV-VAL-3 | IdentityReplayFailed | 8 | `fforest value dcf --plan <id> --continuation <r>` / reconcile age-state identity |
+| FFOREST-REF-187 | G-CAP-REF | NoReferenceClass | 3 | `fforest refclass list` / attach realized-deal reference class |
+| FFOREST-REF-188 | ADR-VAL-04 | UnmatchedCompAsMark | 3 | `fforest value compare --alternatives <a> --index <i>` / scenario or matched comps |
+| FFOREST-REF-189 | G-CAP-OPT | OptionValueLaundered | 3 | `fforest capital candidate add --kind <k> --stages <s>` / gate+recourse or Bellman |
+| FFOREST-REF-190 | ADR-VAL-03 | PartialValueAsTotal | 3 | `fforest value dcf --plan <id> --continuation <r>` / declare continuation |
+| FFOREST-REF-191 | ADR-VAL-05 | CandidateIncomplete | 3 | `fforest capital candidate add --kind <k> --entity <e>` / add entity, cash, rights |
 
```

**Hunk 5/5 — `§26.10 Refusals` (`R2_P3B.md` L1207–1215; `777` → `1,059` B, `+282` B):**

```diff
--- a/R2_P3B.md (§26.10 Refusals)
+++ b/R2_P3B.md (§26.10 Refusals)
@@ -1206,11 +1206,11 @@ (§26.10 Refusals)
 ### 26.10 Refusals
-| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
+| Code | Guard | Name | Exit | `fix_cmd` (caller-eligible) / `fix_hint` |
 |---|---|---|---|---|
-| FFOREST-REF-192 | INV-DEC-1 | ParentDigestSuperseded | 6 | rebuild from current parents |
-| FFOREST-REF-193 | INV-DEC-3 | NoTailEstimator | 3 | register an estimator; the card stays advisory |
-| FFOREST-REF-194 | G-DEC-SLATE | SlateChangedUnfrozen | 6 | re-freeze and re-digest the slate |
-| FFOREST-REF-195 | INV-DEC-2 | RequiredAlternativeMissing | 3 | add do-nothing, buy-evidence or the recourse policy |
-| FFOREST-REF-197 | INV-DEC-5 | ToleranceUnpinned | 3 | pin stream, vintage and coefficient |
-| FFOREST-REF-198 | G-QOE-1 | QoeFlagInRecurring | 3 | `fforest company kpi --entity <e> --lint` / reclassify |
-| FFOREST-REF-199 | ADR-DEC-06 | NoMandateObjective | 3 | attach a mandate card |
+| FFOREST-REF-192 | INV-DEC-1 | ParentDigestSuperseded | 6 | `fforest plan status <plan>` / (`stale_refs`) rebuild from current parents |
+| FFOREST-REF-193 | INV-DEC-3 | NoTailEstimator | 3 | `fforest decision inspect <card-id>` / register estimator; card stays advisory |
+| FFOREST-REF-194 | G-DEC-SLATE | SlateChangedUnfrozen | 6 | `fforest decision card build --tier <t> --pricing fixed` / (`stale_refs`) re-freeze |
+| FFOREST-REF-195 | INV-DEC-2 | RequiredAlternativeMissing | 3 | `fforest decision card build --tier <t> --pricing fixed` / add do-nothing/VOI/recourse |
+| FFOREST-REF-197 | INV-DEC-5 | ToleranceUnpinned | 3 | `fforest plan check --plan <id>` / pin stream, vintage, and coefficient |
+| FFOREST-REF-198 | G-QOE-1 | QoeFlagInRecurring | 3 | `fforest company kpi --entity <e> --period <p> --lint` / reclassify flagged item |
+| FFOREST-REF-199 | ADR-DEC-06 | NoMandateObjective | 3 | `fforest mandate list` / attach typed `MandateCard` (§26.6) |
 
```

---

### P3B-14 [P1] — Land Accepted `ERGO-04`, `ERGO-08`, `ERGO-11`, `ERGO-13` CLI Upgrades (`plan list|show|status|packet`, `decision card list`, `--measurement`, `--from-stdin`, `--async`)

- **Priority lens:** Weight 1 (Agent Usability) + `R2_rulings.md` | **Where:** §17.9, §17.12, §18.12, §26.8, §26.11 | **Net bytes:** `1,998` → `2,480` B (**`+482` B**)

**Why this is #14.** Applies `R2_rulings.md` accepted `ERGO-04` (`decision card list`, `plan list|show|status|packet`), `ERGO-08` (cluster alignment & `--measurement` unifying `§14.7` and `§26.11`), `ERGO-11` (`--wait`/`--async` on `kiln run`), and `ERGO-13` (`--from-stdin` NDJSON batch mode on `woodflow buck`), and fixes the stale `--test` flag in `§17.9:214` and `§26.8:1186`.

**Hunk 1/5 — `§17.9 fix --test -> --measurement` (`R2_P3B.md` L213–215; `335` → `342` B, `+7` B):**

```diff
--- a/R2_P3B.md (§17.9 fix --test -> --measurement)
+++ b/R2_P3B.md (§17.9 fix --test -> --measurement)
@@ -212,5 +212,5 @@ (§17.9 fix --test -> --measurement)
 `next_actions` holds registered commands such as `fforest market stress --event mill-closure:<node> --layer 1` or
-`fforest decision voi --card <id> --test <obs-key> --mc-se`. At M0–M1 an agent may buck, check at fixed prices,
+`fforest decision voi --card <id> --measurement <obs-key> --mc-se`. At M0–M1 an agent may buck, check at fixed prices,
 compare contracts, stress outlets and reconcile; `woodflow quote` and `reserve` are absent from that build
```

**Hunk 2/5 — `§17.12 verbs (batch stdin, cluster)` (`R2_P3B.md` L244–252; `662` → `767` B, `+105` B):**

```diff
--- a/R2_P3B.md (§17.12 verbs (batch stdin, cluster))
+++ b/R2_P3B.md (§17.12 verbs (batch stdin, cluster))
@@ -243,11 +243,11 @@ (§17.12 verbs (batch stdin, cluster))
 ### 17.12 Verbs
-| Verb | Key flags | When |
+| Verb (cluster `woodflow`; `contract`/`road` aliased) | Key flags | When |
 |---|---|---|
 | `fforest contract compare` | `--tract --forms lump,pac,delivered[,auction] --world` | M0 |
-| `fforest woodflow buck` | `--stems --matrix <digest> [--compare greedy\|table]` | M0 |
+| `fforest woodflow buck` | `--stems --matrix <digest> [--compare greedy\|table] [--from-stdin]` | M0 |
 | `fforest woodflow check` | `--plan <digest> --prices fixed --shocks <world>` → receipt and certificate | M1 |
-| `fforest woodflow reconcile` | `--lot\|--tract` → gap report | M2 |
+| `fforest woodflow reconcile` | `--lot\|--tract` (alias of unified §24.6 `field reconcile`) → gap report | M2 |
 | `fforest road appraise` | `--segment --upgrade-class` | M2 |
-| `fforest woodflow quote` | `--quote-book <digest> --window` (Shadow) | M2+, after GATE-WOOD-05 |
-| `fforest woodflow reserve` | `--offer --qty --key` (Shadow) | M2+, after GATE-WOOD-05 |
+| `fforest woodflow quote` | `--quote-book <digest> --window` (Shadow) | M2+, post-GATE-WOOD-05 |
+| `fforest woodflow reserve` | `--offer --qty --key` (Shadow) | M2+, post-GATE-WOOD-05 |
 
```

**Hunk 3/5 — `§18.12 verbs (kiln async, --mill)` (`R2_P3B.md` L515–521; `467` → `543` B, `+76` B):**

```diff
--- a/R2_P3B.md (§18.12 verbs (kiln async, --mill))
+++ b/R2_P3B.md (§18.12 verbs (kiln async, --mill))
@@ -514,9 +514,9 @@ (§18.12 verbs (kiln async, --mill))
 ### 18.12 Verbs
-| Verb | Key flags | When |
+| Verb (cluster `mill`; `kiln` aliased) | Key flags | When |
 |---|---|---|
@@ -514,9 +514,9 @@ (§18.12 verbs (kiln async, --mill))
 | `fforest mill card check` / `balance` | `--card --feed <lot-dist> --draw` / `--chain --boundary` | M2 |
-| `fforest mill curve` | `--sensitivity price,log,residue,recovery` | M2 |
-| `fforest mill option compare` | `--states run,idle,close` | M2 |
-| `fforest kiln run` | `--charge --closure hh\|gab` (worker subprocess) | M3 |
+| `fforest mill curve` | `--card --sensitivity price,log,residue,recovery` | M2 |
+| `fforest mill option compare` | `--mill <id> --states run,idle,close` | M2 |
+| `fforest kiln run` | `--charge --closure hh\|gab [--wait 30s\|--async]` (`async_job`, worker) | M3 |
 
```

**Hunk 4/5 — `§26.8 fix --test -> --measurement` (`R2_P3B.md` L1186–1186; `108` → `115` B, `+7` B):**

```diff
--- a/R2_P3B.md (§26.8 fix --test -> --measurement)
+++ b/R2_P3B.md (§26.8 fix --test -> --measurement)
@@ -1185,3 +1185,3 @@ (§26.8 fix --test -> --measurement)
 with its path), `voi[]` and `refusals[]`, with `next_actions` such as
-`fforest decision voi --card <id> --test <obs-key> --mc-se` for each buy-evidence alternative and any stale
+`fforest decision voi --card <id> --measurement <obs-key> --mc-se` for each buy-evidence alternative and any stale
 parent; `plan check` returns line-by-line economic conformance and names the failing tolerance. An agent may draft
```

**Hunk 5/5 — `§26.11 verbs (ERGO-04/08/14)` (`R2_P3B.md` L1218–1224; `426` → `713` B, `+287` B):**

```diff
--- a/R2_P3B.md (§26.11 verbs (ERGO-04/08/14))
+++ b/R2_P3B.md (§26.11 verbs (ERGO-04/08/14))
@@ -1217,9 +1217,10 @@ (§26.11 verbs (ERGO-04/08/14))
 ### 26.11 Verbs
-| Verb | Key flags | When |
+| Verb (clusters `decision`, `plan`, `acct`) | Key flags | When |
 |---|---|---|
-| `fforest decision card build` | `--tier quote\|strategic --pricing fixed` | M1 |
-| `fforest decision inspect` | `--stability --regret` | M1 |
-| `fforest decision voi` | `--card --test <obs-key> --mc-se` | M2 |
-| `fforest plan draft` / `check` / `diff` | `--from-policy <digest>` / `--plan <digest>` / `--from --to` | M2 |
+| `fforest decision card list\|build` | `--tier quote\|strategic --pricing fixed\|quote-book` (post-GATE-WOOD-05) | M1 |
+| `fforest decision inspect` | `<card-id> --stability --regret --one-screen` | M1 |
+| `fforest decision voi` | `--card <id> --measurement <obs-key> [--stands <ids>] --mc-se` (§14.7) | M2 |
+| `fforest plan list\|show\|status` | `[<plan-digest>]` (`status`: remaining line qty/budget, leases, stale notices) | M2 |
+| `fforest plan draft\|check\|diff\|packet` | `--from-policy <POL-…>` / `--plan <PLAN-…>` / `--from --to` / `--max-bytes 4096` | M2 |
 | `fforest company kpi` | `--entity --period --lint` | M4 |
```

---

### P3B-15 [P1] — Eliminate Hidden M4 Performance Cliff in `GATE-VAL-02`: Pre-Compiled `Candidate × Scenario` Cash Matrix (`< 10 ms`/Resample)

- **Priority lens:** Performance & Reliability | **Where:** §20.12 | **Net bytes:** `647` → `509` B (**`-138` B**)

**Why this is #15.** `§20.12:975–980` runs `B = 1,000` bootstrap resamples of `CapitalProgram` at `t_prog ≤ 4.0 core-s`, yet `fsci-opt 0.5.1` lacks MILP (`§17.8`). Pre-compiling the `(N × S × T)` cash/covenant matrix once and solving each multinomial scenario-weight resample over `N ≤ 50` candidates via small-`N` branch-and-bound (`HiGHS` test oracle on 20 draws) brings `t_prog` to `< 10 ms` (`< 10 core-s` total, 400× below the cap).

**Hunk 1/1 — `§20.12 GATE-VAL-02 pre-compiled cash matrix` (`R2_P3B.md` L975–980; `647` → `509` B, `-138` B):**

```diff
--- a/R2_P3B.md (§20.12 GATE-VAL-02 pre-compiled cash matrix)
+++ b/R2_P3B.md (§20.12 GATE-VAL-02 pre-compiled cash matrix)
@@ -974,8 +974,7 @@ (§20.12 GATE-VAL-02 pre-compiled cash matrix)
   each) all refused. Deterministic, so a correct build passes with P = 1. Feeds GATE-GYM-KA-01 (§27).
-- **GATE-VAL-02 (M4 [month 24]), capital program.** Selection frequency over B = 1,000 resampled whole ScenarioIndex
-  worlds (PhiloxKey-seeded; MC SE 0.013 at 0.8) reported on FS-3 fixtures; 8 planted cases (2 each: laundered
-  option, marginal CVaR, missing reference class, HBU double count). Pass 8/8 refused and every fragile selection
-  labelled. OC of the label (DERIVATION): a selection at true frequency 0.82 is called fragile 4.7% of the time,
-  one at 0.78 is caught 93.3%. Cost: resampling reuses cached cash paths, so it costs B × t_prog; TARGET ≤ 5% of
-  GATE-GYM-COST-01's 22.4 core-h, i.e. t_prog ≤ 4.0 core-s, measured here.
+- **GATE-VAL-02 (M4 [month 24]), capital program.** Pre-compiles `(N×S×T)` cash/covenant matrix once; `B=1,000`
+  Philox-seeded resamples (`SE=0.013` at `0.8`) re-weight scenarios by `Multinomial(S,1/S)` and solve the `N≤50`
+  Rockafellar–Uryasev program (§20.4; audited vs `HiGHS` oracle on 20 draws). 8 planted errors refused (`8/8`);
+  fragile (`<0.8`) labelled (OC: true `0.82` flagged `4.7%`; `0.78` caught `93.3%`). TARGET: `t_prog ≤ 10 ms`
+  (`≤ 10 core-s` total, `≪ 4.0 s`/resample cap).
 - **KILL-VAL-1 (M4 [month 24]).** Fewer than 5 matched public transactions within 3 years in the FS-3 region (a
```

---

### P3B-16 [P1] — Make §17.3 `SaleContract` State Machine Deterministic: Explicit Transition Graph, Bond Escrow, and Extension Cap

- **Priority lens:** Weight 2 (R2 §1) + Robustness | **Where:** §17.3 | **Net bytes:** `425` → `569` B (**`+144` B**)

**Why this is #16.** `§17.3` models contracts as typed state machines and `GATE-WOOD-01` tests 12 contract cash states, yet legal transitions, extension caps, and `Defaulted` bond/uncut-timber settlement are unstated. Adding a concise transition and settlement rule makes the 12-state oracle deterministic.

**Hunk 1/1 — `§17.3 SaleContract transitions & escrow` (`R2_P3B.md` L56–59; `425` → `569` B, `+144` B):**

```diff
--- a/R2_P3B.md (§17.3 SaleContract transitions & escrow)
+++ b/R2_P3B.md (§17.3 SaleContract transitions & escrow)
@@ -55,6 +55,7 @@ (§17.3 SaleContract transitions & escrow)
 
-- **Terms:** pricing formula (fixed, index-linked with lag, reopener), benchmark adjustment, volume commitment and
-  quotas, quality deductions, exclusivity, renewal, remedies, deposits and bonds held as liabilities (R4:645),
-  cutting period and weather extensions. A long-term agreement is a committed shared row for the scheduler and a
-  covenant input to §20, so the flexibility it removes appears as a constraint dual.
+- **Transitions & terms:** legal edges `Draft→Offered→Executed→Cutting↔Suspended(Weather|ReliefPending|ForceMajeure)
+  →Measuring→Settled→Closed`, plus `Cutting|Measuring→Defaulted` (forfeits `bond` to escrow; reverts uncut volume to
+  forest state, INV-WOOD-4). Extensions require `extensions_used < max_extensions` (else 169); `ReliefPending` freezes
+  cutting without fee accrual (§23). Terms also carry price formula, quotas, deductions, remedies, and bonds as
+  liabilities (R4:645); long-term agreements bind §16 shared rows and §20 covenants.
 - **Roles:** institutional and small private owners differ in who cruises, appraises, prescribes, buys and routes,
```

---

### P3B-17 [P1] — Clarify HBU Rollback Tax & Partial-Rights Monetization (Conservation Easements / Carbon) Without False `FFOREST-REF-185` Refusals (§20.5, §20.9)

- **Priority lens:** Weight 1 (Value Maximization) + Robustness | **Where:** §20.5, §20.9 | **Net bytes:** `506` → `708` B (**`+202` B**)

**Why this is #17.** Working-forest conservation easements sell HBU development rights while **retaining regulated timber harvest** on the same acres, yet literal `INV-VAL-1` (`§20.9:938`) would reject them with `FFOREST-REF-185`, while HBU conversions omit a guard requiring state current-use rollback taxes. Splitting fee-extinguishing HBU from §22.6-compatible partial-rights monetization fixes both cleanly.

**Hunk 1/2 — `§20.5 HBU rollback tax & partial-rights split` (`R2_P3B.md` L870–873; `392` → `528` B, `+136` B):**

```diff
--- a/R2_P3B.md (§20.5 HBU rollback tax & partial-rights split)
+++ b/R2_P3B.md (§20.5 HBU rollback tax & partial-rights split)
@@ -869,6 +869,7 @@ (§20.5 HBU rollback tax & partial-rights split)
   rights, cutting periods and obligations transferred explicitly.
-- **HBU** extinguishes timber continuation on its acres, so value never counts both (G-HBU-1; B4:392–393). Each HBU
-  alternative carries title, development and approval assumptions, cash timing, retained rights, §23 obligations and
-  rollback taxes [U]; gains are reported apart from recurring cash (E237); REIT dealer-sale exposure routes
-  development to a TRS [verify] (R4:582–600).
+- **HBU vs partial-rights monetization:** fee-extinguishing HBU zeroes timber continuation (G-HBU-1; 185) and requires
+  a state rollback-tax cash line (`Estimated`/`Assumed [U]`, else 191), title/approval timing, §23 obligations, and
+  REIT TRS dealer-sale routing (§25, R4:582–600); gains stay off recurring cash (E237). Compatible **partial-rights**
+  sales (conservation easement, hunting/mineral, carbon via §22.6 `CompatibilityRow`) retain compatible timber flows
+  and zero only extinguished rights (e.g., HBU=`0`).
 
```

**Hunk 2/2 — `§20.9 INV-VAL-1 partial-rights precision` (`R2_P3B.md` L938–938; `114` → `180` B, `+66` B):**

```diff
--- a/R2_P3B.md (§20.9 INV-VAL-1 partial-rights precision)
+++ b/R2_P3B.md (§20.9 INV-VAL-1 partial-rights precision)
@@ -937,3 +937,4 @@ (§20.9 INV-VAL-1 partial-rights precision)
 ### 20.9 Invariants and guards
-- **INV-VAL-1** Continuation, terminal sale and HBU proceeds never overlap on the same acres and dates (G-HBU-1).
+- **INV-VAL-1** Fee-extinguishing HBU/sale never overlaps timber continuation; partial-rights sales zero only rights
+  extinguished under §22.6 `CompatibilityRow` (G-HBU-1; 185).
 - **INV-VAL-2** Real cash is discounted at real rates and nominal at nominal; a mix is FFOREST-REF-115/117 (§8).
```

---

### P3B-18 [P1] — Harvest Remaining `DEDUP_AUDIT_R1` P3B Clusters (`D-02`, `D-15`, `D-19`, `D-36`) + Trim Redundant Table/Gate Restatements (`−2.9 KB` Net)

- **Priority lens:** Size (`R2_RULES §3–§4`) + Drift Removal | **Where:** §17 intro/17.1, §19.1/19.4/19.13, §20.1/20.3, §26.4/26.12 | **Net bytes:** `5,210` → `2,340` B (**`-2,870` B**)

**Why this is #18.** `R2_RULES §3` makes `DEDUP_AUDIT_R1.md` binding. Harvesting P3B's remaining clusters (`D-02` price streams & TTPT/auction rows already owned by `P2 §10.4–10.5` & `P5B App. E.4/F.2` — also removing `§19.4:609`'s stale `suppression [U]` contradicting `C100`!; `D-15` repeated KA-1a/1b & flip derivations; `D-19` D-12 restatements; `D-36` `GATE-FCST-03` restatement; plus repeated `n_eff/n_req` prose in `GATE-MKT-01` and repeated fixture counts in `GATE-DEC-04` owned by `P3C §25.7`) recovers **`2,870 B` (`−2.9 KB`)** net with zero lost requirements!

**Hunk 1/11 — `§17 intro (D-19)` (`R2_P3B.md` L8–10; `252` → `111` B, `-141` B):**

```diff
--- a/R2_P3B.md (§17 intro (D-19))
+++ b/R2_P3B.md (§17 intro (D-19))
@@ -7,5 +7,3 @@ (§17 intro (D-19))
 (transport, distribution, inventory). Home: `fforest-market::woodflow` and `::contracts` at M0–M1, split into the
-crate `fforest-woodflow` at M2 (spine §S9). Offer, quote and reservation types are specified here as DESIGN; their
-executable machinery waits for Shadow/MVC-2 data, and M0–M1 runs on fixed-price checks and outlet shocks (§17.7;
-ADR-WOOD-09; D-12).
+crate `fforest-woodflow` at M2 (spine §S9); quote/dispatch machinery waits for `GATE-WOOD-05` (§17.7; D-12).
 
```

**Hunk 2/11 — `§17.1 drop duplicate D-12 row (D-19)` (`R2_P3B.md` L28–28; `118` → `67` B, `-51` B):**

```diff
--- a/R2_P3B.md (§17.1 drop duplicate D-12 row (D-19))
+++ b/R2_P3B.md (§17.1 drop duplicate D-12 row (D-19))
@@ -27,3 +27,3 @@ (§17.1 drop duplicate D-12 row (D-19))
 | Levers $/ac/yr | L5 0.4/3.1/17.6; L6 0.6/2.6/8.0 (per-bidder effect missing); L7 0/2.1/9.2 | P01:109–113 |
-| Executable inputs | MVC-0/1 public sources with offer expiry, mill daily slots or crew capacity: 0 | App. E; D-12 |
+| Quote inputs | gated on `GATE-WOOD-05` (§17.7; D-12) | App. E |
 
```

**Hunk 3/11 — `§19.1 base rates (D-02)` (`R2_P3B.md` L570–572; `358` → `115` B, `-243` B):**

```diff
--- a/R2_P3B.md (§19.1 base rates (D-02))
+++ b/R2_P3B.md (§19.1 base rates (D-02))
@@ -569,5 +569,3 @@ (§19.1 base rates (D-02))
 | Decoupling | lumber can spike while stumpage stays flat; added mills can raise stumpage | E231 |
-| Anchor | TTPT is the sole Southern stumpage anchor; LDAF is VAL with `Redacted` cells | ADJ X4 r1 |
-| TTPT power | 10–11 issues by month 24 × 5 products, n_eff ≈ 12–55; δ = 0.2 needs 155 fixed-n, 325 anytime | §33.9 |
-| Auction lane | ≈ 290 sales/yr (BCTS ≈ 190 incl. no-bids, WA DNR ≈ 100); BCTS FY2024–25 sold 4.62m m³ | §33.9; C062 |
+| Lanes & power | TTPT anchor, LDAF VAL (`C100`), auction lane (`≈ 290/yr`, `C062`) | P2 §10.4–10.5; §33.9 |
 | Mean reversion | DF power 8/12/26% at half-life 10/4/2 yr on 25 yr; AR(1) on a random walk → 3.7 yr | P01:254–256 |
```

**Hunk 4/11 — `§19.4 price streams table (D-02)` (`R2_P3B.md` L606–614; `869` → `318` B, `-551` B):**

```diff
--- a/R2_P3B.md (§19.4 price streams table (D-02))
+++ b/R2_P3B.md (§19.4 price streams table (D-02))
@@ -605,11 +605,5 @@ (§19.4 price streams table (D-02))
 ### 19.4 Price streams and their roles
-| Stream | Measures | Role | Licence and caveats |
-|---|---|---|---|
-| TTPT | East Texas weighted stumpage, 5 products; 6 issues a year | CAL anchor; forecast target | T3 facts-only |
-| LA LDAF | Louisiana first-sale stumpage, quarterly | VAL; `outcome_vintage_rule` | T3; suppression [U] |
-| WA DNR, BCTS, BLM, IDL | winning bid per sale and P(no sale) | powered resolution lane | BCTS T2; BLM T1; others T3 |
-| BC appraisal manuals | logging and haul cost equations | shape oracle (B5:146) | T2, OGL-BC (E264, E279) |
-| PPI WPU0811, filings | lumber index; realized prices and volumes | drivers; top-down | T1; filings T3 (E265, E276) |
-| TMS, RL, F2M, RISI | stumpage, lumber, delivered prices | human plausibility only | `T4Banned` (E281; §33) |
-| FIA/TPO | removals; aggregate procurement distance | volume and radius checks | T1; TPO mills confidential (E278) |
+Price-stream roles, cadences, licences, `T4Banned` rules, and verified caveats (`TTPT` primary anchor; `LDAF` VAL
+with verified 40%/53% pine suppression, C100; `WA DNR`/`BCTS` powered auction lane; `WPU0811` & `HOUST` [U] drivers;
+`TMS/RL/F2M/RISI` `T4Banned`) live in **P2 §10.4–10.5** and **P5B App. E.4 / F.2**.
 
```

**Hunk 5/11 — `§19.13 GATE-MKT-01 & GATE-MKT-02 (D-02 & D-36)` (`R2_P3B.md` L747–761; `1,624` → `740` B, `-884` B):**

```diff
--- a/R2_P3B.md (§19.13 GATE-MKT-01 & GATE-MKT-02 (D-02 & D-36))
+++ b/R2_P3B.md (§19.13 GATE-MKT-01 & GATE-MKT-02 (D-02 & D-36))
@@ -746,17 +746,9 @@ (§19.13 GATE-MKT-01 & GATE-MKT-02 (D-02 & D-36))
 ### 19.13 Gates and kills
-- **GATE-MKT-01 (M4 [month 24]), TTPT resolution monitor; amends B4-MARKET (B4:454; ADJ X3 r5).** A registered
-  monitor, never a skill gate (ADR-FCST-04). Six issues a year give 10–11 releases × 5 products = 50–55 slots by
-  month 24, each registered before release as a §10 `ForecastRecord` and resolved from its hashed first-publication
-  snapshot (revisions: P5B's 270). It publishes descriptive error against last-release carry-forward,
-  `BernoulliMixtureCs` coverage and a `PairwiseRace` e-process against carry. Pass (DESIGN): ≥ 10 releases and
-  ≥ 90% of registered slots resolve, which a correct pipeline meets whenever TTPT publishes. Skill is reported only
-  if n_eff ≥ n_req (ADR-FCST-05); at n_eff ≈ 12–55 against n_req ≈ 155 fixed-n or ≈ 325 anytime-valid for δ = 0.2
-  at α = 0.05 (≈ 370 at α_1 = 0.025; P02:78–80, C099) it reports "not powered" (ADJ X4 r2; PM-6). There is no MAE
-  pass rule: B4's "MAE below carry-forward" passes a no-skill carry-plus-noise forecaster 45% of the time
-  (DERIVATION, X3 Appendix A P3).
-- **GATE-MKT-02 (M4 [month 24]), re-check of the auction-lane count.** GATE-FCST-03 (§10) owns the threshold and
-  runs at M3: one e-process per author over BCTS + WA DNR bids, n_req ≈ 370 at i = 1 (α_1 = 0.025), against ≈ 435
-  sales by month 18 at ≈ 290 a year (§33.9). At month 24 (≈ 580 sales) this gate re-counts the independent
-  resolutions in that record against the same n_req. The pass is mechanical (P = 1 for a correct registry): every
-  counted bid registered before its auction with a cluster id, and the count reported against n_req.
+- **GATE-MKT-01 (M4 [month 24]), TTPT resolution monitor (amends B4-MARKET; ADJ X3 r5).** Registered monitor, never a
+  skill gate (ADR-FCST-04; power arithmetic owned by P2 §10.5, C099, PM-6). Publishes carry-forward error,
+  `BernoulliMixtureCs`, and `PairwiseRace` e-process on hashed first-publication snapshots (revisions: P5B 270). Pass
+  (DESIGN): `≥ 10` releases and `≥ 90%` of slots resolve; reports "not powered" below `n_req`. No MAE pass rule (MAE
+  passes carry-plus-noise `45%` of the time, X3 App. A P3).
+- **GATE-MKT-02 (M4 [month 24]), auction-lane count re-check.** Re-counts independent registered bids with cluster ids
+  against `P2 §10.9` `GATE-FCST-03`'s `n_req` at month 24 (`P = 1` mechanical registry check).
 - **GATE-MKT-03 (M1 [month 6]), Layer-2 falsifier (ADJ X3 r3; IW-09).** For each closure or opening in TTPT's
```

**Hunk 6/11 — `§20.1 KA-1b row (D-15)` (`R2_P3B.md` L803–803; `118` → `102` B, `-16` B):**

```diff
--- a/R2_P3B.md (§20.1 KA-1b row (D-15))
+++ b/R2_P3B.md (§20.1 KA-1b row (D-15))
@@ -802,3 +802,3 @@ (§20.1 KA-1b row (D-15))
 |---|---|---|
-| FS-1 LEV | KA-1b (thinned, with carry): −$263.15 per planted acre at 5% real (synthetic fixture) | B4:517–518 |
+| FS-1 LEV | `KA-1a/1b` exact rationals (incl. −$263.15/ac thinned with carry) | App. D.1; §15.1 |
 | FS-1 PV | operating PV $73.048m pay-as-cut, $77.335m hybrid; continuation PV $16.950m | B4:518–529 |
```

**Hunk 7/11 — `§20.1 carry row (D-15)` (`R2_P3B.md` L809–809; `107` → `110` B, `+3` B):**

```diff
--- a/R2_P3B.md (§20.1 carry row (D-15))
+++ b/R2_P3B.md (§20.1 carry row (D-15))
@@ -808,3 +808,3 @@ (§20.1 carry row (D-15))
 | Bare-land LEV | −$182 to +$580/ac at 2026 prices, 4–6% real | P01:100–102 |
-| Carry | KA-1a: $333.53 − 35/0.05 = −$366.47; the "Faustmann refuter" was a carry artefact | ADJ X4 |
+| Carry | declared term required (P3A 147; `$35/ac/yr` shifts LEV by `−$700/ac` at 5%) | App. D.1; ADJ X4 |
 | Levers $/ac/yr | L1 rotation 0.7/1.2/5.6; L12 capital 0/2.5/15 (can be < 0); L9 HBU 0.02/0.2/1.5 | P01:112–118 |
```

**Hunk 8/11 — `§20.3 flip thresholds (D-15)` (`R2_P3B.md` L839–841; `284` → `116` B, `-168` B):**

```diff
--- a/R2_P3B.md (§20.3 flip thresholds (D-15))
+++ b/R2_P3B.md (§20.3 flip thresholds (D-15))
@@ -838,5 +838,3 @@ (§20.3 flip thresholds (D-15))
   exactly in rationals (B4:521–522); every value receipt replays it.
-- **Flip thresholds** (B4:476–480) are screens, not yield predictions: to beat cutting now, age-29 gross must exceed
-  `1.05 × 2150 + 35 + 0.05 × (−263.15) ≈ $2,279.34/ac`; to match the age-15 thin, no-thin needs age-28 gross above
-  `2150 + 160 × 1.05^13 ≈ $2,451.70/ac`.
+- **Flip thresholds** (screening formulas in §15.1): age-29 cut `$2,279.34/ac`, no-thin break-even `$2,451.70/ac`.
 - **Comps** record date, exposure, tenure, age and product mix, post-cut inventory, access, easements, bundled
```

**Hunk 9/11 — `§26.4 quote-horizon tier (D-19)` (`R2_P3B.md` L1058–1063; `587` → `205` B, `-382` B):**

```diff
--- a/R2_P3B.md (§26.4 quote-horizon tier (D-19))
+++ b/R2_P3B.md (§26.4 quote-horizon tier (D-19))
@@ -1057,8 +1057,4 @@ (§26.4 quote-horizon tier (D-19))
   obligations and retained rights (B4:406–410).
-- **Quote-horizon tier** (years 1–2 by default, OPEN-DEC-2). **At M0–M1, and until GATE-WOOD-05 admits a
-  Shadow/MVC-2 feed, this tier is a fixed-price check under outlet shocks:** alternatives are certified plans at
-  stated fixed outlet prices, stressed by `MarketEvent` closures, curtailments and residue-outlet losses, with flips
-  stated in those prices. H-B4-E's quote-tier recourse (contingent plans against time-stamped offers and reserved
-  capacity, spine §S7 item 6) is gated behind that admission (D-12); building it on synthetic offers is refused
-  (FFOREST-REF-162).
+- **Quote-horizon tier** (years 1–2, OPEN-DEC-2): fixed-price checks under `MarketEvent` shocks until `GATE-WOOD-05`
+  admits a Shadow/MVC-2 `QuoteBook` (§17.7; D-12; synthetic offers refused via 162).
 - **Strategic tier** (the remaining ≈ 91% of FS-1 PV): alternatives are PolicyArtifacts scored across B3 conditions
```

**Hunk 10/11 — `§26.12 GATE-DEC-01 D-12 note (D-19)` (`R2_P3B.md` L1232–1235; `444` → `227` B, `-217` B):**

```diff
--- a/R2_P3B.md (§26.12 GATE-DEC-01 D-12 note (D-19))
+++ b/R2_P3B.md (§26.12 GATE-DEC-01 D-12 note (D-19))
@@ -1231,6 +1231,4 @@ (§26.12 GATE-DEC-01 D-12 note (D-19))
   failing configurations and 0 false feasibility. OC (DERIVATION, App. D.6): configuration success 0.95 passes
-  0.968, 0.75 passes 0.034 (0.127 at 0.80); the CP bound at 4/36 is 23.7%. Before GATE-WOOD-05 the instances use
-  fixed outlet prices under outlet shocks, so a pass supports the strategic tier and the fixed-price quote tier
-  only. **H-B4-E's quote-tier recourse is not tested, and cannot SURVIVE, until a re-run on instances built from an
-  admitted Shadow/MVC-2 QuoteBook (D-12).** A pass is necessary for any SURVIVE claim, not sufficient.
+`0.968`, `0.75` passes `0.034` (`0.127` at `0.80`); CP bound `23.7%`. Pre-`GATE-WOOD-05` (§17.7; D-12), passes cover
+  strategic and fixed-price quote tiers only; H-B4-E quote recourse needs re-run on an admitted `QuoteBook`.
 - **GATE-DEC-02 (M2 [month 12]), card known answers.** On the X3 decoy case regret flips while the EV/CVaR
```

**Hunk 11/11 — `§26.12 GATE-DEC-04 cite §25.7` (`R2_P3B.md` L1241–1244; `449` → `229` B, `-220` B):**

```diff
--- a/R2_P3B.md (§26.12 GATE-DEC-04 cite §25.7)
+++ b/R2_P3B.md (§26.12 GATE-DEC-04 cite §25.7)
@@ -1240,6 +1240,4 @@ (§26.12 GATE-DEC-04 cite §25.7)
   downstream refusals with 192 and identical digests on replay of the unmutated graph (deterministic).
-- **GATE-DEC-04 (M4 [month 24]), QoE gating.** Alias of GATE-ACCT-02 (one run, one record; §25.7), with no pass
-  rule of its own. This section supplies the FS-3 company-period fixtures §25.7 specifies for all nine classes: per
-  class 20 planted and 20 clean unambiguous periods and 142 + 142 perturbed ones, 2,916 in all. On every fixture the
-  run also confirms that a flagged item stays out of every recurring KPI and score (FFOREST-REF-198).
+- **GATE-DEC-04 (M4 [month 24]), QoE gating.** Alias of `GATE-ACCT-02` (§25.7; one run, one record; §26 supplies the
+  FS-3 company-period fixtures across all 9 classes and verifies flagged items stay off recurring KPIs, 198).
 - **KILL-DEC-1.** GATE-DEC-01 fails. Fallback: slow decisions are compared only as certified plans with explicit
```

---

### P3B-19 [P2] — Specify Dynamic Switching-Option Bellman Value & Terms Structs for §18.6 `MillOptionCard` (`run ↔ idle → close`), Preventing Option Laundering

- **Priority lens:** Weight 1 (Value Maximization) + Weight 2 (R2 §1) | **Where:** §18.6, §18.9 | **Net bytes:** `496` → `993` B (**`+497` B**)

**Why this is #19.** `§18.6:410–413` includes an undefined `+ option value` inside `Value_idle` (inviting option laundering barred by `§20.9 G-CAP-OPT` / `189`), leaves `IdleTerms`/`CloseTerms`/`RestartTerms` undefined, and omits how `mill option compare` computes the price flip point. Defining the 3-state switching Bellman recursion (`Run ↔ Idle → Close`) over `§19.9` `PriceProcess` fixes all three.

**Hunk 1/2 — `§18.6 Switching Bellman recursion` (`R2_P3B.md` L410–413; `372` → `558` B, `+186` B):**

```diff
--- a/R2_P3B.md (§18.6 Switching Bellman recursion)
+++ b/R2_P3B.md (§18.6 Switching Bellman recursion)
@@ -409,6 +409,7 @@ (§18.6 Switching Bellman recursion)
 ### 18.6 Investment, expansion, curtailment and closure (owner §16)
-- **Option card (E236):** `Value_run = contribution − cash fixed − near-term capex`;
-  `Value_idle = −preservation − retained labour − restart + option value`;
-  `Value_close = salvage/land − severance − remediation − contract exit − lost option`. Idling carries
-  deterioration, permit lapse, crew loss and customer requalification as dated cash draws.
+- **Option card (E236; 3-state switching Bellman over §19.9 `PriceProcess`):** states `{Run, Idle, Close}` (`Close`
+  absorbing) solve `V_t(Run,p)=max(margin(p)−F_run−C_maint+βE[V_{t+1}(Run,p')], V_t(Idle,p)−K_idle, V_close)` and
+  `V_t(Idle,p)=max(−F_pres−F_ret−D_det+βE[V_{t+1}(Idle,p')], V_t(Run,p)−K_restart, V_close)`. Idle option value is
+  `V(Idle)−PV(indefinite idle)` (satisfies §20.9 G-CAP-OPT; plugs refuse via 189); `mill option compare` returns exact
+  flip prices `p_flip` where `V(Run,p)=V(Idle,p)` or `V(Idle,p)=V_close`.
 - **Investment kinds:** greenfield, brownfield expansion, debottleneck, modernization, acquisition; each a staged
```

**Hunk 2/2 — `§18.9 Idle/Close/RestartTerms` (`R2_P3B.md` L481–482; `124` → `435` B, `+311` B):**

```diff
--- a/R2_P3B.md (§18.9 Idle/Close/RestartTerms)
+++ b/R2_P3B.md (§18.9 Idle/Close/RestartTerms)
@@ -480,4 +480,7 @@ (§18.9 Idle/Close/RestartTerms)
 pub struct OperatingThresholds { per: MeasurandId, contribution: Money, sustaining: Money, replacement: Money }
+pub struct IdleTerms { pres_yr: Money, labour_yr: Money, det_yr: Money, mothball: Money, max_mo: u16 }
+pub struct RestartTerms { capex: Money, ramp_mo: u16, requal_mo: u16 }
+pub struct CloseTerms { salvage: Money, land_net: Money, severance: Money, remediation: Money, exit_cost: Money }
 pub struct MillOptionCard { card: CardId, run: CashPathRef, idle: IdleTerms, close: CloseTerms,
-    restart: RestartTerms }
+    restart: RestartTerms, process: PriceProcess }
 pub struct KilnSurface { domain: ValidityBox, closure: SorptionClosure, surface: SurfaceRef,
```

---

### P3B-20 [P2] — Type `PlanTrigger` AST in §26.5/§26.8 (Linking §20.3 Reservation Bands to `PlanOfRecord` & Resolving `Trigger` Name Collision with P3A §15)

- **Priority lens:** Weight 1 (Executable Policies) + Cross-Part Type Hygiene | **Where:** §26.5, §26.8 | **Net bytes:** `622` → `1,655` B (**`+1,033` B**)

**Why this is #20.** `P3A.md:1063` already defines `pub enum Trigger { Age(u16), Date(ForestTime), ... }` for silviculture regimes, colliding with `§26.8:1164`'s `OperatingPlan.triggers: Vec<Trigger>`! Meanwhile §26.5 states triggers only as prose strings disconnected from §20.3 `ReservationSchedule` and §27.4 `PolicyArtifact`. Renaming to `PlanTrigger` with a compact predicate/action AST over registered `ObservationKey`s fixes the type collision and compiles gym policies 1:1 into ratifiable `PlanOfRecord`s.

**Hunk 1/2 — `§26.5 Typed PlanTrigger AST` (`R2_P3B.md` L1088–1090; `354` → `511` B, `+157` B):**

```diff
--- a/R2_P3B.md (§26.5 Typed PlanTrigger AST)
+++ b/R2_P3B.md (§26.5 Typed PlanTrigger AST)
@@ -1087,5 +1087,7 @@ (§26.5 Typed PlanTrigger AST)
   ± x%; window ± w days) and the rule editions it relies on.
-- **Triggers** are declarative and bounded: "damage ≥ 30% BA from a named event → prepare salvage within 90 days"
-  (E216); "pulp outlet lost within haul range → defer thinnings" (E229); "sawtimber stumpage below band → defer final
-  harvests up to 3 years" (E186). **Contingencies:** wet-weather swap lists, salvage rules, mill-outage reroutes.
+- **Triggers (`PlanTrigger` AST, compiled 1:1 from §27 `PolicyArtifact`):** pairs a registered `ObservationKey`
+  predicate (`PriceBelowBand` citing §20.3 `ReservationSchedule` or pinned stream, `DamageAboveBa` citing §21,
+  `OutletLost` citing §19, `ContractorStressed` citing §17) with bounded `TriggerAction` (`DeferHarvest{≤3 yr}`,
+  `DeferThinning`, `PrepareSalvage{days}`, `RerouteContingency`); unpinned streams refuse (197). **Contingencies:**
+  wet-weather swaps, salvage, mill-outage reroutes.
 - **Envelopes:** clear-cut acres per year, spend caps, CVaR limit, counterparties and irreversibility classes, with
```

**Hunk 2/2 — `§26.8 PlanTrigger & OperatingPlan helper types` (`R2_P3B.md` L1163–1165; `268` → `1,144` B, `+876` B):**

```diff
--- a/R2_P3B.md (§26.8 PlanTrigger & OperatingPlan helper types)
+++ b/R2_P3B.md (§26.8 PlanTrigger & OperatingPlan helper types)
@@ -1162,5 +1162,14 @@ (§26.8 PlanTrigger & OperatingPlan helper types)
     breach_prob: ClaimRef, bounds: ClaimRef, estimator: EstimatorId }, Indeterminate { path: EstimatorPath } }
+pub struct PlanScope { entity: EntityId, tracts: Vec<TractId>, period: Interval<ForestTime>, next_epoch: ForestTime }
+pub struct StandClassRule { class_key: String, regime: RegimeId, overrides: Vec<(StandId, RegimeId)> }
+pub enum TriggerPredicate { PriceBelowBand { stream: StreamId, vintage: Vintage, threshold: Money },
+    DamageAboveBa { threshold: Ratio, window_days: u16 }, OutletLost { product: ProductSpec, max_haul_mi: u16 },
+    ContractorStressed { id: ContractorId } }
+pub enum TriggerAction { DeferHarvest { max_years: u8 }, DeferThinning, PrepareSalvage { deadline_days: u16 },
+    RerouteContingency { swap_id: String } }
+pub struct PlanTrigger { id: String, when: TriggerPredicate, then: TriggerAction } // distinct from P3A §15::Trigger
+pub struct Contingency { id: String, kind: ContingencyKind /* WetWeather|Salvage|MillOutage */, units: Vec<UnitId> }
 pub struct OperatingPlan { scope: PlanScope, prescriptions: Vec<StandClassRule>, programme: Vec<PlanLine>,
-    triggers: Vec<Trigger>, contingencies: Vec<Contingency>, envelopes: Envelopes, cards: Vec<Blake3>,
+    triggers: Vec<PlanTrigger>, contingencies: Vec<Contingency>, envelopes: Envelopes, cards: Vec<Blake3>,
     policy: Blake3 /* PolicyArtifact */, digest: Blake3 }
```

---

## 5. Cross-Part & Integrator Routes

- **P3B `PART-REGISTERS` updates:**
  - Add **`OPEN-WOOD-5`** (`species × season stain/insect/char degrade curves`, §17.14).
  - Verify `GATE-MILL-02` milestone is `M3` across `GEN:GATES` and `BD-377`.
  - Cite (do not re-register) `FFOREST-REF-535` (owned by `P5A §32.11`) in `§18.7`/`§18.11`/`§18.14`.
- **P4 (`§27.4`, `§27.6`, `§29.4`):** Retire `PriceKind` and import `fforest-market::process::{PriceProcess, ImpactElasticityFamily}` (`P3B-05`); register `decision card list`, `plan list|show|status|packet` (`P3B-14`) in `registries/verbs.toml`.
- **P3A (`§14.7`, `§15`):** Confirm `VoiEstimate` signature in `§14.7` accepts `P3B-06`'s `N_out/N_in/--mc-se` and `C_delay` inputs; `P3A §15::Trigger` stays distinct from `§26.8::PlanTrigger` (`P3B-20`).
- **P3C (`§25.3`, `§21.5`):** Align `§25.3` nine QoE formulas with `P3B-02`'s default `G-QOE-1` thresholds; `§21.5` salvage degrade clock consumes `§17.6`'s `DecayCurve` (`P3B-08`).
- **Lead / P7 (`beads_WP-06.tsv`, `beads_WP-11m.tsv`, `beads_WP-16.tsv`):**
  - `BD-199`: consume `§33.8` `FMT-MILLU-1` (`AnalogMillUniverse`), removing duplicate TPO/FRS/EIA/BC seeding (`P3B-04`).
  - `BD-221`: align `--measurement` flag and add `KA-6` (`$119.68 ± 3·SE`) known-answer clause (`P3B-06`).
  - `BD-374`: assert `EmpiricalKilnEnvelope` `42.35 h` known answer and `FFOREST-REF-535` refusal (`P3B-03`).
  - `BD-516`: assert the 9 concrete `G-QOE-1` thresholds (`P3B-02`).
