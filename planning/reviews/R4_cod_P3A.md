# Round 4 review · P3A · cod_1

Reviewed §§13–16 on the R4 extract (151,302 B, SHA-256 `7177d0d47cbbdc97`) from the `fb9675ed644ce7cb` assembled input. The highest-priority changes correct FIADB parity, establish what a sustained-yield receipt proves, and make opening rules replayable. Both fixture homes stay with P3A. Source checks, independent fixture arithmetic and planned field/oracle gates have distinct evidence.

## Ranked changes

| Rank | Proposed change | Net UTF-8 bytes |
|---|---|---:|
| 01 | [Replay the FIA design before grading forecasts](#c01) | +698 |
| 02 | [Certify robust annual yield with physical witnesses](#c02) | +1,272 |
| 03 | [Check connected openings in each draw at event boundaries](#c03) | -146 |
| 04 | [Make tile bounds and repair replayable](#c04) | -207 |
| 05 | [Complete the S0 geometry and growth type homes](#c05) | +650 |
| 06 | [Move the continuation grid home and reconcile cost totals](#c06) | -160 |
| 07 | [Make the GrowthValidity box a paired support check](#c07) | +120 |
| 08 | [Pin the CRS operation and keep physical uncertainty visible](#c08) | +583 |
| 09 | [Retain overlaps in the coverage atoms and pin their wire row](#c09) | -5 |
| 10 | [Use one fuzz rule and one QMC upstream id](#c10) | -244 |
| 11 | [Align response evidence defaults and the $5.2 lever subtotal](#c11) | -609 |
| 12 | [Freeze the search winner before the holdout and test multiplicity](#c12) | -33 |
| 13 | [Keep the LEV known answers and fix the flip contract](#c13) | -1,000 |
| 14 | [Separate honest VOI from delay and use defined sampling error](#c14) | -542 |
| 15 | [Keep empirical holdout and family tests prospective](#c15) | -8 |
| 16 | [Bind the policy, scenarios and objective to the checker](#c16) | -394 |
| 17 | [Make the annual transition and ledger tests executable](#c17) | -158 |
| 18 | [Complete ADR reasons and repair the plan-to-fixture interfaces](#c18) | -120 |
| 19 | [Put a useful witness behind each fixture-shaped interface](#c19) | +303 |
| | **Total** | **+0** |

R4 byte ledger: 39,086 B added and 39,086 B cut or replaced within this extract. Negative changes fund positive changes through deduplication and tighter statements of the same rules. Each proposed patch is against the original extract. The verifier checked every removed line verbatim, checked each patch and their combined patch with `git apply --check` on a scratch copy, and asserted the final byte count. The bead sweep uses the latest reviewed scoped roster, SHA-256 f97e7c33427cbdd4. Review artifact only.

## Detailed changes

### C01

**Replay the FIA design before grading forecasts**

The existing variance is algebraically sound only if v_h is the variance of the stratum **mean**. The input roster, estimator unit and eligible zeroes are missing. Timberland area uses EXPCURR, mortality EXPMORT and harvest removals EXPREMV. A shared EXPGROW roster or replacing GRM expansion weights with standing TPA changes totals even on a common snapshot. The documented growth component can move between sampling bases during an interval. Keep oracle parity on the same published components and edition. Freeze observed attribute resolution independently of the candidate to avoid scoring each model against its own equations. DERIVATION (`r4_p3a_derivations.py`): the toy design yields 50 and variance 3,125, the mixed condition gives 6.56467 ft²/ac, and 7.1 years with annual p = 0.1 gives survival 0.473284. These are synthetic, with 0/16 live estimates run.
[USFS population-estimation guide, chapters 4 and 7](https://research.fs.usda.gov/sites/default/files/2024-05/wo-nov2018_ug_population_estimation.pdf) · [USFS EVALIDator attribute table](https://apps.fs.usda.gov/fiadb-api/fullreport/parameters/snum)

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -360,25 +360,25 @@
   response, log rules) and the card types it returns.
 
-- **Outside the crate.** FIADB extraction (EVALID-aware reads of frozen state SQLites, E254) is I/O. It lives in
-  `fforest-ingest::{dialects, compile}` and emits the content-addressed `FiaPairCorpus` that `fit` reads
-  (INV-GROW-8). FVS has Oracle posture: it runs only as a subprocess, from a
-  pinned build recipe and fixture generator outside every Cargo graph, with fixtures in `fforest-verify::testpit`
-  (INV-GROW-12). Disturbance damage is written by `fforest-hazard` (§21), not by a growth crate.
-- **FIA estimation contract** (built in `fforest-ingest::compile`; FIADB columns [U], checked by
-  GATE-GROW-FIAEST-01).
-  - *Pairs:* one EXPGROW EVALID per state, the latest published by the as-of date; a (`PLT_CN`, `PREV_PLT_CN`)
-    pair enters a corpus once, however many windows hold it; a HOLDOUT-01 panel pair never enters a training
-    corpus.
-  - *Per acre of condition:* Σ `TPA_UNADJ`·x over the condition's trees (6.018 subplot, 74.965 microplot) ÷
-    `SUBPPROP_UNADJ` or `MICRPROP_UNADJ`; other conditions' trees are dropped and mixed plots counted.
-  - *Interval:* `REMPER` per pair. 5-year DDS = (DIB² − PREV_DIB²)·5/REMPER, DIB from DIA by the member's bark
-    ratio; mortality is cloglog with offset ln(REMPER), P(die) = 1 − exp(−exp(Xβ)·REMPER), ADR-GROW-07's law
-    with 1 − p_1 = exp(−exp(Xβ)).
-  - *Fits:* OLS on ln(DDS), ML mortality, county-cluster SEs, variables by county-blocked 5-fold CV; SKILL-01's
-    inflation k by bisection to 80% coverage of training pairs.
-  - *Population* (NULL-01 totals, TreeMap priors): post-stratified (Bechtold and Patterson 2005) on one EVALID of
-    the matching `EVAL_TYP`, Ŷ = Σ_h EXPNS_h Σ_{i∈h} Σ `TPA_UNADJ`·`ADJ_FACTOR_SUBP|MICR`·x. Variance
-    V(Ŷ) = (A²/n)[Σ_h W_h n_h v_h + Σ_h (1 − W_h)(n_h/n) v_h], A the area, W_h stratum weights, v_h the variance
-    of stratum h's mean per-acre value [U: Bechtold and Patterson 2005, ch. 4 form].
+- **FIA contract (§33 admission; INV-GROW-8).** `fforest-ingest::compile` writes `FiaPairCorpus`; pure `fit` reads it.
+  Per state/type pin the latest EVALID published by the cut using §10.4 availability; ties use EVALID id. For fitting,
+  key pairs by (state, PLT_CN, PREV_PLT_CN), link trees by PREV_TRE_CN; deduplicate exact keys. Block the entire plot
+  lineage of a HOLDOUT-01 pair from fitting, feature selection and inflation. No locations or source keys leave ingest.
+  FVS runs as a pinned subprocess Oracle (§14.8); §21 writes damage.
+  - *Conditional BA:* per condition and plot basis, Σ(TPA_UNADJ·π·DIA²/576) divided by sampled condition proportion in
+    that basis (sub/micro/macro); omit a basis with no sample and report it. Do not divide population plot totals by
+    condition area. For remeasurement, keep live-to-live positive DDS = (DIB²−PREV_DIB²)·5/REMPER for log-OLS; report
+    excluded nonpositive DDS. Fit mortality by cloglog with offset ln(exposure years) on initially live stems. For survivors and observed deaths use REMPER;
+    censor known removals at recorded removal time; omit and count unmatched stems or removals without timing. Require positive REMPER, fixed bark equations, county-cluster SE and
+    five county folds. Fit inflation by bisection to ≥80% coverage on out-of-fold training predictions.
+  - *Population parity:* select one EVALID per {EXPCURR, EXPGROW, EXPMORT, EXPREMV}. Follow EVAL → ESTN_UNIT →
+    STRATUM → PLOT_STRATUM_ASSGN → PLOT, and keyed COND / TREE / GRM children. Keep all assigned eligible plots;
+    zero contributions outside the domain. Area sums timberland CONDPROP_UNADJ × ADJ_FACTOR by PROP_BASIS. Timberland
+    requires forest, unreserved and site class 1–6. GRM sums published annual component × GRM expansion TPA ×
+    ADJ_FACTOR_{SUBP,MICR,MACR} by component sampling type. Apply planted-loblolly condition at current visit for
+    survivors/ingrowth/reversion, former visit for mortality/cut/diversion; pin the matching oracle filter.
+  - Per estimation unit g, A = AREA_USED, n_h = P2POINTCNT, n = Σ n_h and W_h = P1POINTCNT_h / Σ P1POINTCNT.
+    T_g = Σ EXPNS_h Σ_i y_hi, with s_h² = (Σ_i y_hi² − (Σ_i y_hi)²/n_h)/(n_h−1).
+    V_g = A² Σ_h [W_h/n + (1−W_h)/n²] s_h². Require an estimable variance; sum T_g and V_g across units, SE = √ΣV_g.
+    Missing/masked evidence is Pending; EVALID mix 257; missing snapshot or incompatible volume edition 258.
 - **Decisions served.** Thinning timing and residual basal area; final-harvest timing; planting density and
   stock; treatment choice (§15); merchandising through stem profiles (§17); whether to buy a cruise, re-cruise or
@@ -515,13 +515,10 @@
 - **ADR-GROW-10: Register before resolve, against pinned snapshots.** Forecasts for FIA plots due for remeasurement
   are registered before the panel is published and resolved against a hashed FIADB snapshot of the first publication
-  of the target EVALID (INV-P4; C051/C052, C03). Resolution reads measured attributes only (`DIA`, `HT`, `STATUSCD`,
-  `PREV_TRE_CN`). Volume, biomass and carbon are recomputed with the member's pinned equations (NVEL R8; §22's
-  allometry for carbon), never read from FIADB's derived columns, which are model output: in September 2023 FIA moved
-  to NSVB (Westfall et al. 2024, GTR WO-104) and recomputed every published inventory [verify the FIADB release]. A
-  derived column a corpus does read carries its volume-biomass edition in the snapshot pin, and a cross-edition join
-  is P5B's FFOREST-REF-258. Growth claims beyond H_cal carry
-  `CalibrationFlag::NotCalibratable{horizon > ledger history}` (`mining plan:718`). *Why:* FIA revises retroactively,
-  so only a pinned snapshot resolves the same way twice. An equation swap must not score as growth skill, and 30-year
-  yield cannot resolve inside the program (MOR P02). *Rejected:* resolving against FIADB's derived volume or biomass,
+  of the target EVALID (INV-P4; C051/C052, C03). Resolve using measured attributes and one pre-registered resolver
+  equation digest common to every candidate (R8 and §22 allometry). Published GRM volumes serve only FIAEST-01;
+  their snapshot pins the volume-biomass edition. Cross-edition joins refuse with 258. Claims beyond H_cal carry
+  `NotCalibratable { reason: HorizonBeyondRecord }`. *Why:* a pinned snapshot replays despite retroactive revisions.
+  Frozen equations keep such revisions out of skill scores. Thirty-year yield cannot resolve inside the program
+  (MOR P02). *Rejected:* candidate-specific or published derived resolution, which changes the truth with the model.
   which moved with NSVB on unchanged trees.
 - **ADR-GROW-11: M-FVS-SN is lifted whole, and it is the primary FVS-SN member.** The lift covers large-tree
@@ -998,8 +995,12 @@
   Union bound: P(PASS | 0.80) ≥ 0.979; P(PASS | 0.65) ≤ 0.021. n_eff = 200 needs ≈ 380 pairs in ≥ 38 counties at 10
   per county and ICC 0.1 [U] (X-B2-4).
-- **GATE-GROW-FIAEST-01** (Parity (real data); M1 [month 5]). TX, LA, MS, AL × {timberland area; planted-loblolly
-  growth, mortality, removals}: within 0.1% of EVALIDator [U: lab lane] on totals, 1% on SEs. Planted: a pair in two
-  EVALIDs enters once; a mixed plot's BA; a 7.1-year pair's survival; a HOLDOUT-01 pair offered to a training corpus
-  is dropped. *Arithmetic:* Deterministic; 16/16 and 4/4.
+- **GATE-GROW-FIAEST-01** (Parity; M1, month 5). In TX, LA, MS and AL compare EVALIDator attributes 3, 208, 220,
+  244 on the same vintage, EVALID per attribute, filter and volume edition (§14.1). Area is acres; three planted
+  loblolly flows are growing-stock ft³/yr (208 net, 220 mortality, 244 harvest). Pin `STDORGCD=1, FORTYPCD=161`
+  on the component's condition visit. Archive oracle query, version, totals and absolute SE. PASS 16/16 within
+  0.1% on totals and 1% on SE (exact equality at zero); masked/unavailable stays Pending. Four planted answers:
+  one duplicate pair, mixed-condition BA 6.56467 ft²/ac (one 10 in subplot tree, TPA 6.018046, share 1/2),
+  survival 0.473284 (annual p=.10, REMPER=7.1), and zero held-out lineages in training. Add a roster KAT:
+  A=100 ac, equal W_h, plot values (0,2) and (0,0) ft³/ac/yr give T=50 ft³/yr, V=3,125 (DERIVATION).
 - **GATE-GROW-SKILL-01** (Reconciliation (real data) plus planted known answers; M1 [month 6]). See below.
   *Arithmetic:* See below.
```

### C02

**Certify robust annual yield with physical witnesses**

Cash bounds in Money cannot certify harvest in tons, a heuristic miss cannot shrink an upper bound, and hold can fail a legal, terminal or capacity row. A printed lower bound needs an actual checked policy. The same policy must cover every draw, with the sale/harvest ledger on one quantity basis. Per-draw reported quantiles should describe this plan and cannot use probability labels when OPEN-SCHED-2 has no law. The result establishes capacity over the stated horizon. Equal total closing stock alone does not establish indefinite rotation, stable age classes or disclosure-grade inventory. DERIVATION (`r4_p3a_derivations.py`): the proposed six small menus have optima 4, 7, 2, 0, infeasible and 8. The 20-probe width uses the initial U₀. If feasibility is unresolved, [L,U] is still valid and exact width is not guaranteed.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -1594,13 +1594,21 @@
                            pub wall_ms: u64, pub peak_bytes: u64 }
 pub struct RowCheckReceipt { pub plan: PolicyDigest, pub rows: u32, pub violated: Vec<RowId>, pub checker: Digest32 }
-// Sustained yield (§25.3): the largest even flow h with a checked plan (harvest ≥ h every year and draw, ending
-// inventory ≥ opening, every legal row); hi = verified bound on max h, lo = best of 20 bisection probes on [0, hi].
 pub struct SustainedYieldClaim { pub problem: Digest32, pub product: Option<ProductClass>, pub lo: Qty,
-    pub hi: Qty, pub per_draw: [Qty; 3] /* P10, P50, P90 */, pub plan: Digest32 }   // capacity, not a forecast
+    pub hi: Qty, pub plan: PolicyDigest, pub checked_rows: Digest32, pub upper_proof: Digest32 }
 ```
 
 - **Persisted.** `ScheduleProblem`, `PlanCertificate` and `RowCheckReceipt` (FMT-PLANCERT-1), append-only. A
   change in Landbase, evidence cut, rule edition, quote snapshot or reservation snapshot supersedes the
-  certificate and stales everything downstream in the chain (ADR-DEC-01).
+  certificate and stales its descendants (ADR-DEC-01).
+
+- **Sustained yield (§25.3).** Over the frozen slate, maximize h ≥ 0 with one nonanticipative policy, all hard
+  rows, and Σ_u H[u,t,r] ≥ h every complete forest year t and draw r. H counts merchantable harvested product,
+  excludes waste, and uses one pinned quantity basis for selected product or all. At H, every r retains at least
+  its opening merchantable inventory on the same land and volume basis; acquisition cannot replenish it.
+  U₀ = min_{t,r} Σ_u max_{k} H[u,k,t,r] is a verified slate upper bound ignoring couplings. A checked feasible
+  policy supplies L; a checked infeasibility proof may lower U. If h=0 is proven infeasible return 148. If no
+  lower witness exists return 149; an undecided probe cannot change either endpoint. Exact lane: 20 bisection
+  probes on [0,U₀] after checking h=0. Budgeted lane reports the certified interval and scope at the cap.
+  This is capacity for the named horizon and slate. Per-draw harvest of the witness may be reported separately.
 
 ### 16.5 Invariants and guards
@@ -1666,5 +1674,6 @@
 - **`fforest schedule diff`** (M2). `<cert-a> <cert-b>` → changed units, rows and objective terms.
 - **`fforest schedule yield`** (M2). `--problem <p.toml> --product <p>|all` plus §29 async job flags →
-  `SustainedYieldClaim`, checked by GATE-SCHED-YIELD-01.
+  `SustainedYieldClaim` (GATE-SCHED-YIELD-01). Emit basis, period and witness digests. A cap with no verified
+  lower witness returns 149 and the unresolved probe. A verified empty feasible set returns 148 with its proof.
 
 - **What the agent sees.** `certificate`, `feasible`, `bound{verified|absent}`, `gap`, `binding_rows`,
@@ -1691,6 +1700,9 @@
     refused, 30/30 separability labels and 6/6 draw refusals correct. At 0/60, the one-sided 95% upper bound on the
     misdisposition rate is 4.9%.
-- **GATE-SCHED-YIELD-01 (Known answer, M2).** On 6 enumerable instances the enumerated maximum h* lies in
-  [`lo`, `hi`] with h* − lo ≤ 2⁻²⁰·hi, in exact rationals; 6/6 required.
+- **GATE-SCHED-YIELD-01** (Known answer; M2). Enumerate six two-column menus over two years (one draw unless
+  shown); yields in comparable t/yr. First/second columns: (0,0)/(4,4) → 4; (7,9)/(10,10) with hard row blocking
+  second → 7; ((2,5),(5,2))/((9,9),(9,9)) with second reading future information → 2; (0,0)/(4,4) with second
+  depleting terminal inventory → 0; both barred at h=0 → 148; (6,6)/(8,8) both lawful → 8. In each feasible case,
+  require a checked lo, verified hi and h* in [lo,hi] with hi−lo ≤ 2⁻²⁰·U₀; 6/6 dispositions.
 - **KILL-SCHED-CHECK.** Any false feasibility in a rule family blocks executable certificates for it. That
   family returns checked replay or refusal only.
```

### C03

**Check connected openings in each draw at event boundaries**

The current cut sums all cuts in a window, so an otherwise valid multi-rotation column can count twice. The displayed sum includes fixed open members and also subtracts them on the right. Fixed-open membership may intersect the same managed unit and graph caches need a refusal on unknown topology. Preserve all connected intermediate openings, including a fixed external polygon that bridges two harvest units. Cutting a row from a single incumbent is sound when each coefficient is a binary membership for the same event and draw, and each area is counted once. DERIVATION (`r4_p3a_derivations.py`): in the three-node chain with center fixed open and limit two, only the both-endpoints-open choice is illegal.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -1491,22 +1491,19 @@
 - **ADR-SCHED-02: Model I with hard legal rows.** One full-horizon column per unit, `Σ_k x[s,k] = 1`, with the
   hold column always present.
-  - Pairwise exclusion `h[s,t] + h[u,k] ≤ 1` applies only where the rule edition declares pairwise overlap.
-  - Maximum opening area is checked on connected open components. They include pre-horizon `OpeningRecord`s,
-    units opened in earlier periods, and `ExternalOpening` units where the rule edition counts them. Only the
-    `OpeningKind`s the edition counts are included, and an inferred kind under a harvest-only edition blocks the
-    unit (INV-LB-10).
-  - Opening rows are connected-component cuts: for each period t and each minimal connected set C over the
-    edition's area limit, Σ_{s∈C} open[s,t] ≤ |C| − 1 − p, where open[s,t] sums the x[s,k] whose column cuts s in
-    the green-up window ending at t, and p counts C's fixed open members (pre-horizon or counted external
-    openings), which carry no x. The checker adds cuts lazily from the incumbent's over-limit components; none
-    cuts off a legal plan.
-  - Clique rows are added only where all pairs really are incompatible. Unknown topology blocks the unit
-    (INV-LB-7).
+  - At each draw and each event where opening membership can change, use the edition's adjacency, kinds and
+    green-up clock, including pre-horizon and external open areas. Retain the edition's strictness at its window
+    boundary. Unknown topology or an unresolved counted opening blocks (136).
+  - For pairwise exclusions require at most one open incompatible endpoint. For maximum area, independently
+    enumerate components of active footprints, measuring their atom union (§13.4). An over-limit connected
+    cover C yields Σ_{s∈C\F} a[s,t,r] ≤ |C\F|−1, F the fixed active nodes at (t,r), counted once even if a
+    managed unit also opens. For each managed footprint, a=Σ_k x[s,k]·1[column k opens it at (t,r)];
+    repeated cuts contribute at most one. Partial or historic footprints use distinct nodes with shared x
+    incidences. An all-fixed breach has no repair. The checker can minimize a cover by dropping nodes while
+    connectivity and over-limit area persist. Add cliques only where every pair is incompatible.
   - Legal rows are never softened. Cash-flow targets may carry priced, disclosed slack.
   - Model II (area flow along action, time and age arcs) waits for a measured need (OPEN-SCHED-3).
-  - *Why:* pairwise exclusion and maximum opening area have different semantics, so one row type cannot express both.
-    Pairwise LPs sit 50–64% above the integer optimum (B4 §3.1). *Rejected:* mining PCPSP with renamed blocks
-    (H-B4-B), whose "same period or earlier" precedence cannot express a regeneration lag; Model II first, with no
-    measured need (OPEN-SCHED-3); pairwise-only rows, for the gap above.
+  - *Why:* pairwise exclusions express incompatible pairs. Connected covers enforce area limits across whole openings.
+    *Rejected:* mining PCPSP lacks a regeneration lag; Model II awaits OPEN-SCHED-3; pairwise-only misses an
+    over-limit connected set even when every pair is lawful.
 - **ADR-SCHED-03: Solver posture.**
   - `fsci-opt =0.5.1` (Consume) is for small instances only: ≤ 250 blocks while GATE-SCHED-SOLVE-01 is
```

### C04

**Make tile bounds and repair replayable**

Closes the single P3A row of VALIDATION_PROBE_R3 §9, including the test cap. A hold column may itself plant, lose stock or trigger a cash obligation, so the loop must attempt repairs of any violated row and can legitimately end without an incumbent. Exact rationals verify the upper bound on the original frozen feasible set even when repair fails. A relaxed cross-tile row can be an equality or a multi-draw constraint. Include them all, or have the receipt explicitly prove it used a relaxation. Guard empty fixed geometry and separable fallback distinctly.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -1688,7 +1688,7 @@
     or opening row (the spatial twin of GATE-WOOD-02); plus 6 max-regret instances (3 dominant, 3 void) and 6
     plans legal on average but not in one draw (148).
-  - PASS: 60/60 dispositions, objective within one settlement tick after declared rounding, 60/60 planted violations
-    refused, 30/30 separability labels and 6/6 draw refusals correct. At 0/60, the one-sided 95% upper bound on the
-    misdisposition rate is 4.9%.
+  - PASS: 60/60 dispositions, objective within one settlement tick, all 60 planted violations refused (148),
+    30/30 separability labels and 6/6 draw refusals correct. Run the tile checker on the same frozen rows and
+    show all bound/enumeration comparisons. The 4.9% CP number assumes iid cases; this suite is curated.
 - **GATE-SCHED-YIELD-01 (Known answer, M2).** On 6 enumerable instances the enumerated maximum h* lies in
   [`lo`, `hi`] with h* − lo ≤ 2⁻²⁰·hi, in exact rationals; 6/6 required.
@@ -1711,19 +1711,17 @@
   Scheduling uses the certified heuristics of ADR-SCHED-01 plus the shared-row checker: smaller slices, rolling
   horizon and enumerated policies, each with an absent-bound receipt. Kernels and certificates are unchanged.
-  - **Tile-Lagrangian bound (above 250 units, or after the kill).** A contiguous forest is one adjacency component, so
-    units split into tiles of ≤ 250 (Landbase tile order, then breadth-first by unit id). An incumbent may carry a
-    `LagrangianTiles` bound: relax every row with members in two tiles (capacity, even-flow, cash targets, cross-edge
-    green-up and opening rows) with multipliers λ; the rest splits by tile, and U = Σ_c U_c(λ) + λᵀb, where U_c(λ)
-    bounds tile c under objective c_c − A_cᵀλ. It is Verified only if λ ≥ 0 on every relaxed row, ≥ rows negated to ≤
-    first (free only on equality rows), every U_c is itself `ExactEnumeration` or `RationalDualCheck`, and the checker
-    recomputes U from the multiplier digest in exact rationals; λ may come from any method, f64 subgradient steps
-    included. A tile without its own verified bound gives no U_c, so the receipt is `Absent` (INV-SCHED-2). Before the
-    first Verified receipt, U must be at least the enumerated optimum on every GATE-SCHED-CHECK-01 instance.
-  - **Relax-and-repair incumbent.** Solve each tile at the final λ and assemble, each unit's columns ordered by
-    objective with hold last. While the checker fails, move the member of a violated cross-tile row with the
-    least loss per unit of violation to its next lawful column. Moves only go toward hold, so the loop ends
-    within Σ columns moves. Hold breaks no ≤ row (ADR-REG-05), but it can break a ≥ row (even-flow floor, cash
-    target): if one is still violated the result is 148 naming it, never a gap. Otherwise L with U gives a
-    verified gap at FS-1 scale.
+  - **Tile-Lagrangian bound (§16.3).** Assign each eligible unit to the TileId of its lowest covered CellId.
+    Within each TileId, BFS from the lowest unassigned UnitId, neighbors in UnitId order; split on cap and
+    restart disconnected components in id order. Cap 250; after the kill cap 50 for enumerated or fsci tiles,
+    or use RationalDualCheck for larger tiles without a MILP. CHECK-01 uses `test_tile_cap = 3`.
+    For every row crossing tiles, use λ ≥ 0 on ≤ rows, negate ≥ rows, λ free on equalities. The remaining
+    relaxation decomposes, so verify U = Σ U_c(λ) + λᵀb with local objective c_c−A_cᵀλ, in exact rationals.
+    Pin the row matrix, multipliers and local proof digests; a missing U_c gives TileUnbounded. Verify
+    U ≥ exact optimum on every enumerable CHECK-01 fixture before first release.
+  - **Repair.** Starting from the tile choices, rank each unit's lawful columns by objective and spec id, hold
+    last. Inspect violated rows in RowId/draw/time order. For the first repairable row, advance an incident unit
+    to a later column that reduces its violation, by least objective loss per reduction, ties by UnitId then
+    column id. Recheck all rows after each move. Within Σ columns moves, return checked L or 148 with
+    remaining breaches and no gap. CHECK-01 includes a within-tile breach, blocked hold and partition replay.
 - **BET-SCHED-1 (M2).** On wedge instances, the independent ranking passes the shared-row checker in ≥ 80% of
   plan-years [TARGET]. *Falsifier:* < 50%. *Consequence:* the wedge default becomes the exact small model.
```

### C05

**Complete the S0 geometry and growth type homes**

TYPES_R4 places five rows first in §14–§16 (FiaPairCorpus, PartialCycle, RealizationSet, BdFt, MilpResult). UnitId first appears in §8.4 but is owned by §13 under the explicit S0 ruling. TileId and UnitId were only named, and the local RealizationSetId redefines the core S0 id. Keep the external solver type external and the FVS column an imported scalar, using typed board feet only after one log rule is known. Give fit the same coordinate-free DTO from ingest through core. Close the nearby CandidateId collision routed to P3B, and leave P2's nominal ids in core. The stand borrow is already `StandView`; BD-161's phantom StandState should use its StandMeta.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -85,10 +85,11 @@
 
 ```rust
-// Shared core types (Digest32, Qty, ExactQty, Money, ForestTime, ClaimRef, Interval, Ratio, EvidenceClass,
-// SeasonMask, ProductClass, Known<T> = Is(T) | Unknown(UnknownWhy)) are P2's (§8.4). CellId, TileId and UnitId are
-// defined here; their S0 home is fforest-core::ids. In §13–§16 an *Id is a content or registry key and a *Ref a
-// handle to a record its named section defines.
-// fforest-landbase (main, std-only). No coordinates in public types except LandbaseManifest.
-pub struct LandbaseId(pub Digest32);                    // BLAKE3 of the sealed artifact
+// §8.4 core scalars and Known<T>; these §13 IDs live in fforest-core::ids.
+// TileId is ordered (y,x) tile index on the manifest's pinned grid, including its origin.
+// CellId is grid-scoped; UnitId is artifact-scoped. Join across artifacts only through an amendment map.
+pub struct TileId { pub y: i32, pub x: i32 }
+pub struct UnitId(pub u32);
+pub struct LandbaseId(pub Digest32);  // S0 content key; binds sealed manifest and table roots
+// fforest-landbase (main, std-only). CRS and grid origin live in the manifest.
 pub struct LandbaseManifest {                           // the only place a CRS appears
     pub crs: CrsCode,                                   // registered code, e.g. EPSG:5070, EPSG:3005
@@ -105,5 +106,5 @@
                                      // (ADR-LB-01): one cell on every Landbase of that (crs, cell_m)
 pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
-                   ExternalOpening(ExternalOpeningId) }  // off-property opening in the edition's band
+                   ExternalOpening(ExternalOpeningId) }  // typed coverage handle; never UnitId.
 pub struct CoverageAtom { pub cell: CellId, pub idx: u16,       // canonical: sorted by (cell, slots)
     pub slots: [u32; 6], pub area_cm2: u32 }  // one per UnitRef layer, 0 = none; all 0 = no-data; Exact
@@ -478,5 +479,5 @@
   order is recorded on the claim.
   - Members fitted to 5-year growth step a full period when the caller asks for one.
-  - §27 ticks growth annually (P4 §27.5), so every 5-year member declares the default `PartialCycle` law below
+  - §27 ticks annually (P4 §27.5). A five-year member declares a `PartialCycleLaw` for the sub-step below,
     for a step of Δt ∈ {1, …, 5} years, with τ = Δt/5. It is the scaling FVS-SN itself
     applies when its cycle length FINT is not 5 years. Trial validation is OPEN-GROW-11.
@@ -553,5 +554,5 @@
     so the box states release limits jointly from the fitting support (post-thin residual BA; per-record PBAL
     against its stand BA), never as a BA ceiling alone (OPEN-GROW-17).
-  - Third-party components embedded in FVS are not lifted until audited (OPEN-GROW-13).
+  - Third-party components remain subject to OPEN-GROW-13.
   - *Why:* `DGCONS` and small-tree growth both move the totals ORACLE-01 compares, so only a whole lift makes parity
     meaningful. An unbounded lift would reopen PX-05, out-of-domain growth, inside the Rust kernel (P4 §27.13;
@@ -647,4 +648,5 @@
 pub enum StepRefusal { OutsideValidity { axis: FluxAxis, member: MemberId }, GrowthStepResidual(f64),
                        PartialCycleUnsupported { member: MemberId } }
+pub enum PartialCycleLaw { CompoundSurvivalLinearIncrements }
 // fforest-growth::inventory (crate fforest-belief at M2)
 // RealizationSetId, EvidenceCutId, SpecHash: fforest-core::ids newtypes (P2 §8.4); §16, §19 and §21 join on them.
@@ -657,10 +659,11 @@
     pub r_stand: u8,                            // 1 at world scale; 8 only in single-stand studies
     pub qmc_axes: Vec<FluxAxis> }               // <= 10, priority order; other axes on keyed Philox
-pub struct RealizationSetId(pub [u8; 32]);                   // BLAKE3(BeliefSpec); joins prices, hazards on r
+pub struct RealizationSet { pub id: RealizationSetId, pub spec: SpecHash, pub draws: Vec<WorldDraw> }
+// RealizationSetId hashes (spec, canonically ordered roster); namespace r by set. Prefixes keep original indices.
 pub enum Evidence { CruisePlot { design: Design, tally: TallyRef },
     LidarAba { metrics: MetricsRef, model: CardRef },
     ScaleTicket { lot: LotId, product: ProductClass, green_tons: Qty, mc_basis: MoistureBasis },
     HarvesterStems { file: ContentHash }, TreeMapPrior { cells: CoverageRef, vintage: Vintage },
-    FiaPair { plot: FuzzedPlotRef, prev: InvYr, cur: InvYr }, OwnerPsp { plot: PlotId },
+    FiaPair { corpus: CorpusId, row: u32 }, OwnerPsp { plot: PlotId },
     Treatment { kind: TreatmentKind, dose: Option<Qty>, at: ForestTime }, Disturbance { event: EventRef } }
 pub trait ObservationOperator {                              // one spec, two uses (ADR-GROW-05)
@@ -673,4 +676,5 @@
     fn eval(&self, r: RealizationIdx, witnesses: &[StepWitness], envelope: &ProductEnvelopeRef) -> V;
 }
+pub struct ModelCandidateId(pub Digest32);  // candidate form + fit + inflation digest
 pub enum ContrastCurrency { Physical(PhysicalCurrency), Evaluated { evaluator: EvaluatorId } }
 pub struct RegimeContrast { pub a: RegimeId, pub b: RegimeId, pub currency: ContrastCurrency,
@@ -680,19 +684,26 @@
     pub data_overlap: Known<Ratio>,          // shared (state, EVALID) share across members (G-LINEAGE)
     pub flip_margin: Vec<FlipMargin>, pub certified: bool }
-pub struct FamilyUpdate { pub axis: FluxAxis, pub corpus: CorpusId,
-    pub ess_over_n: f32, pub log_bf: Vec<(CandidateId, f64)>,            // diagnostics only
-    pub skill: Vec<(CandidateId, SkillTest)>, pub preferred: Option<CandidateId> }
-pub struct SkillTest { pub panel: SnapshotDigest, pub clusters: u32, pub score: Score,  // Crps | Mae
-    pub vs_null: PairedBound, pub vs_inflated_single: PairedBound }     // preferred only if both lower > 0
+pub struct FamilyUpdate { pub axis: FluxAxis, pub corpus: CorpusId, pub ess_over_n: f32,
+    pub log_bf: Vec<(ModelCandidateId, f64)>, pub skill: Vec<(ModelCandidateId, SkillTest)>,
+    pub preferred: Option<ModelCandidateId> }
+pub struct SkillTest { pub panel: SnapshotDigest, pub clusters: u32, pub score: Score,
+    pub vs_null: PairedBound, pub vs_inflated_single: PairedBound }
 pub struct PairedBound { pub mean_reduction: f64, pub lower_95_holm: f64 }
 pub struct AgeProductCell { pub stand: StandId, pub age_class: u8 /* 5-y classes */, pub product: ProductClass }
 pub struct RollForward { pub cell: AgeProductCell, pub period: Period, pub opening: ExactQty,
-    pub growth: ExactQty, pub mortality: ExactQty, pub harvest: ExactQty,   // Σ §24 DepletionEpoch in `period`
-    pub remeasure: ExactQty, pub closing: ExactQty }                        // exact identity (ADR-GROW-08)
+    pub growth: ExactQty, pub mortality: ExactQty, pub harvest: ExactQty,   // §24 DepletionEpoch
+    pub remeasure: ExactQty, pub reclass_in: ExactQty, pub reclass_out: ExactQty, pub closing: ExactQty }
 ```
 
 - **Persisted.** `BeliefSpec`, `EvidenceCut`, `GrowthFamily`, `AxisMember`, `ResponseCard`, `FamilyUpdate`,
   `RollForward` and the evidence events (FMT-BELIEF-1). Tree lists, stand tables and yield tables are cached
-  projections with receipts, never persisted as authority.
+  projections with receipts, never authority.
+- **S0 FIA DTO (`fforest-core::data_contract`; §14.1 ingest-only writer).**
+  `FiaPairCorpus { snapshot_sha256: Sha256, as_of: ForestTime, evalids: Vec<(StateCode,u32)>, holdout: Digest32,
+  pairs: Vec<FiaPairRow> }`; `FiaPairRow { id: Digest32, county: CountyId, remper_y: Ratio,
+  water_mm_y: Known<Qty>, site: Known<CardRef>, stems: Vec<FiaPairTree> }`; `FiaPairTree { species: SpeciesCode, prev_dbh: Qty, dbh: Known<Qty>,
+  prev_ht: Known<Qty>, ht: Known<Qty>, tpa: Qty, condition_ba: Qty, status: FiaTreeStatus }`.
+  `FiaTreeStatus` is Survivor, Dead, Removed or Unmatched. Ingest keeps the private dedup and lineage roster;
+  row ids are opaque. Units and pinned covariates travel with values.
 - **Layers (mining Strata L0–L4 adapted, B2 §6.2).** L0 evidence (append-only, authority), L1 structure (stands
   and cohorts from the Landbase, treatment history), L2 family (axes, members, weights, lineage, validity), L3
@@ -804,5 +815,5 @@
   Swapped private plots get county-level covariates only (OPEN-GROW-4). Plot matching to lidar or NAIP is refused
   (INV-LB-4).
-- **INV-GROW-9 No unlabelled board feet.** FVS `BdFt` is imported only with a declared log rule. Otherwise board
+- **INV-GROW-9 No unlabelled board feet.** Source field `BdFt` is a decimal volume, imported as §8 typed board feet only with a declared log rule. Otherwise board
   feet are recomputed from bucked logs under typed rules (§8; the FVS-SN rule is OPEN-GROW-5).
 - **INV-GROW-10 Derived mechanism axes.** A contrast's `mechanism_axes` come from its flux decomposition, never
@@ -847,5 +858,5 @@
   kernel defect (requires_input: growth maintainer).
 - **FFOREST-REF-702** PartialCycleUnsupported (exit 3). Sub-period step or event on a member that declares no
-  `PartialCycle` law (ADR-GROW-07) → step full periods, or use a member that declares the law.
+  `PartialCycleLaw` (ADR-GROW-07) → step full periods or select a member that declares it.
 - **FFOREST-REF-703** UnpairedContrast (exit 3). Two regimes evaluated on independent draws → evaluate both on one
   `RealizationSetId`.
@@ -1132,5 +1143,5 @@
   reporting horizon (G-DISC). For tax depletion the P50 is the Reg. 1.611-3 quantity estimate, and each later cruise
   enters as a prospective ¶(e) correction (KA-ACCT-2, §25.7), never a restatement.
-- **OPEN-GROW-11** (Growth maintainer; M1). Validate or refine ADR-GROW-07's default annual `PartialCycle` law against
+- **OPEN-GROW-11** (Growth maintainer; M1). Validate ADR-GROW-07's annual `PartialCycleLaw` against
   annual or short-interval trial data (X7 E-05). *Default:* ADR-GROW-07's law: compounded annual survival, DG and HTG
   scaled by Δt/5 as FVS-SN does; `partial-cycle-sensitive` on.
@@ -1457,8 +1468,6 @@
     Mining precedence is "same period or earlier", with one removal (`fmine-optimize/CONTRACT.md:21-22`). It
     cannot express a regeneration lag or green-up packing.
-  - **FACT (X3 L07, A5).** Published `fsci-opt =0.5.1`'s `MilpResult` has no bound or gap field. The
-    global bound arrived in commit `66d59a2ee`
-    (2026-11-23), which no tag contains. Each refactor rebuilds a dense m×m basis (`linprog.rs:769-781`), and
-    branch-and-bound nodes cold-solve (`lib.rs:1872-1883`).
+  - **FACT (X3 L07, A5).** The external `fsci-opt =0.5.1` MILP result has no bound or gap field (added at
+    `66d59a2ee`). Dense basis refactors and cold solves limit the scale (ADR-SCHED-03).
   - **DERIVATION (X3 P5, extended).** m = blocks + 90 capacity rows + k × adjacent pairs, the basis is 8m² bytes,
     and an LU refactor is (2/3)m³ flops:
```

### C06

**Move the continuation grid home and reconcile cost totals**

The grid currently lives in P4, contrary to R4_RULES §4. At nominal c_rec and c_buck the per-tuple figures replicate. The arm-only 13.56 core-h and table-inclusive/detector-inclusive 17.37 core-h are different denominators. The 220 ns cutoff is rounded conservatively, while the stated 235 ns would round the other way. Use the actual workload inequality. A price-state bin can change optimal bucking even if the physical no-cut trajectory can be reused. A declared price axis and replay key matter more than a generic 975-cell loop. DERIVATION (`r4_p3a_derivations.py`): 4.680 and 3.744 s, 2.4596 core-h for the table term, 16.0189 before detectors, 17.3749 at d=.10, and 33.5199 at 300 ns. The thresholds are 220.7196 ns and 234.7777 ns under the stated model. These are planning calculations pending the named gate measurements.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -763,22 +763,18 @@
 - **Decision interface (§15, §16, §17).** `StandBeliefRef` → `RegimeColumn` with yield-by-product projections
   paired on r; `StemProfileRef` → bucking DAG.
-- **Cost (DERIVATION; B2 §6.12, X-B2-5 §6).** P4 §27.14 owns the request workload W_request, its
-  reference sizes, and the V_cont table that keeps continuations out of a request (ADR-GYM-05). This section owns
-  the per-record terms, and GATE-GROW-COST-01a measures them:
-  - **c_rec**, truth stepping per record-year: 100 ns planned, with the per-cycle DBH sort, stand BA/SDI,
-    `lift::det` transcendentals, `StepWitness` and slab rebuilds. t_step = S × R × H × c_rec is 1.5 s per FS-1
-    world-arm at H = 30 (2,500 stands × 200 records) and 2.15 s at H_max = 43.
-  - **c_buck**, bucking per stem: 2.0 µs (X-B2-1 measured 1.94–2.02 µs, synthetic). At about 1.5 buckings per
-    record per 30 years [U] (`b2_family_arith.py:141`), t_buck = S × R × 1.5 × (H/30) × c_buck equals t_step,
-    P4's planning value: 6.0 µs per record per 30-year episode in all.
-  - **t_table**, one V_cont table per truth member on P4 §27.14's grid: 4.68 s at planning values (3.74 s when
-    price classes share one physics step). M × t_table is P4's term.
-  - **Reference request:** 13.56 core-h of physics at these values (P4 §27.20's i = 1 row).
-  - **Actor belief rollout**, costed separately: one FS-1 rollout (W = 64, R_s = 1) is 96 s single-thread, 2.7 s
-    on 36 cores at H = 30, 138 s at H = 43. One per world-arm of the reference request would be 434 core-h, 32×
-    its physics, so confirmation actors read cached `RegimeColumn` tables and roll out at decision epochs only.
-  - **Single-stand study.** W × R_s = 64 × 8 = 512 tree lists × 30 y takes 0.31 s single-thread.
-  - **Memory:** §14.1's DERIVATION until COST-01a measures it (OPEN-GROW-16).
-  - **Runtime grain:** one region task per world or replicate, with synchronous stand loops inside (INV-CX).
+- **Cost (DERIVATION; B2 §6.12, X-B2-5 §6).** P4 §27.14 owns W_request. Here c_rec is 100 ns/record-year,
+  including sorting, BA/SDI, `lift::det`, witnesses and rebuilds; c_buck is 2 µs/stem (synthetic: 1.94–2.02 µs).
+  With S=2,500 stands, R=200 records and 1.5 buckings/record per 30 y [U], t_step=S·R·H·c_rec and
+  t_buck=S·R·1.5(H/30)·c_buck each give 1.50 s at H=30 and 2.15 s at H=43.
+  - **V_cont reference grid and t_table (DESIGN).** FS-1 ContinuationSpec pins the reference knots: site index
+    [50,60,70,80,90] ft at base age 25 y (Assumed), 13 age bins starting 0,5,…,60 (covers 0–64), relative
+    SDI [0.35,0.60,0.85], and five price states (Assumed index multipliers [0.60,0.80,1,1.20,1.40]); 975 cells. Step one 200-record R_s=1 stand per cell for 60 y and buck at nine ages
+    (20,25,…,60). `t_table=975·200·(60·c_rec+9·c_buck)` = 4.68 s per member tuple, or 3.744 s if only
+    stepping is shared across price classes. Key by member tuple, ContinuationSpec and money basis;
+    re-gate coarsening with GATE-GYM-TV-01. The benchmark files its grid digest.
+  - **Reference i=1:** 13.56 core-h arms only (§27.20); at M=1,892 add 2.46 core-h for tables before detectors.
+  - **Actor growth only:** 64×t_step gives 96 s single-thread (ideal 2.7 s on 36 cores) at H=30, 137.6 s at 43,
+    and 434 core-h across 11,352 arms. Confirmation actors use cached columns, with rollouts at decision epochs.
+    A 512-list single-stand study at 30 y is 0.3072 core-s. One task per world/replicate, synchronous stand loops.
 
 ### 14.5 Invariants and guards
@@ -983,5 +979,6 @@
   reference host, at R_s = 1, with no stepped continuation. (1) c_rec, with everything §14.4 lists: ≤ 100 ns per
   record-year. (2) c_buck ≤ 2.0 µs per bucked stem, so t_buck ≤ t_step at 1.5 buckings per record per 30 y. (3)
-  t_table ≤ 4.68 s per truth member on P4's reference V_cont grid. (4) ≤ 32 B per record, measured (OPEN-GROW-16).
+  t_table ≤ 4.68 s per member tuple on §14.4's grid. (4) ≤ 32 B per record (OPEN-GROW-16), including
+  record columns and amortized offsets. Publish slack and second-buffer high-water separately.
   Scaling: the 800-arm FS-1 kernel slice (80 worlds × 5 classes × 2 arms, H = 30) ≤ 120 s on 36 cores. *Arithmetic:*
   The slice is 2,400 core-s, 66.7 s at ideal scaling, so the cap needs parallel efficiency ≥ 0.556. Whole requests are
@@ -1078,9 +1075,9 @@
   `FVS-SN-Surrogate@digest`, an action-responsive surrogate fitted offline to FVS-SN subprocess runs, behind
   P4's GATE-GYM-SURR-01, with the lift's ceilings and release limits; M-FIA becomes primary.
-- **KILL-GROW-COST.** At M1, trigger if COST-01a's terms put P4 §27.14's W_request (t_score = t_fixed = 0, d = 0.10, M
-  = 1,892) above the 27.12 core-h cap: c_rec > 220 ns at c_buck = 2.0 µs (235 ns at d = 0.05). At 300 ns it is 33.5
-  core-h, at 100 ns 17.4 (DERIVATION, `planning/repro/p3a_r3_integration.py` §1). At M2, trigger on any
-  GATE-GYM-COST-01 overrun. *Fallback:* diameter-class compression (the H-B2-C projection) in confirmation worlds,
-  with tree lists at stand tier and for bucking.
+- **KILL-GROW-COST.** At M1, trigger when measured terms in W_request (§27.14) exceed 27.12 core-h at
+  t_score=t_fixed=0, d=.10 and M=1,892. At c_buck=2 µs, §14.4 gives c_rec>220.72 ns (234.78 ns at d=.05);
+  evaluate the inequality before rounding. Budget is 17.37 core-h at 100 ns and 33.52 at 300 ns (DERIVATION).
+  At M2 trigger on any GATE-GYM-COST-01 overrun. *Fallback:* diameter-class compression (H-B2-C) for
+  confirmation, keeping tree lists for stand studies and bucking.
 - **KILL-GROW-FAMILY (M1; keys on GATE-GROW-SKILL-01).** Fires if no family candidate earns a
   preferred-family claim against the variance-inflated single member on any untreated axis. *Fallback:* one
```

### C07

**Make the GrowthValidity box a paired support check**

The supplement bounds a change in squared inside-bark diameter. Misreading a nonpositive BA fallback as a global minimum materially changes the release formula. At exactly zero stand BA the effective BA is 25; for positive residual BA arbitrarily near zero it is near zero. PBAL is point BA times a percentile factor with a stand BAL fallback, so PBAL is not bounded by stand BA by definition. Freeze the effective support and validate treatment jumps before publishing a new state. A convex hull alone interpolates through unobserved holes. Proposal uses an observed joint-cell mask with an explicit resolution and minimum support, rejecting boundary cases outside the observed cell and component ceilings. Applying per-arm validity independently can correlate inside/outside with the treatment and manufacture a passing sign.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -546,11 +546,9 @@
     (OPEN-GROW-17). INV-GROW-4 and G-VBOX then apply. Site index, the `PLANT`/`MANAGED` flag and SDImax are
     harness-owned and never agent-settable (P4 FFOREST-REF-621).
-  - **Density release is bounded jointly in BA and PBAL** (MOR C072). DDS carries
-    `PLTB·BA` and `PNTBL·PBAL` (`sn/dgf.f:295-296`; LP, species 13: PLTB = −0.003408, PNTBL = −0.004184,
-    `:579-603`), and a zero BA is floored at 25 (`:270`). Releasing BA from 120 to 0 multiplies a dominant tree's
-    DDS by at most e^(0.003408·120) = ×1.505, and a suppressed tree's whose PBAL also falls from 120 to 0 by
-    ×1.505 × e^(0.004184·120) = ×2.49. Exponentials of linear terms in non-negative variables cannot run away,
-    so the box states release limits jointly from the fitting support (post-thin residual BA; per-record PBAL
-    against its stand BA), never as a BA ceiling alone (OPEN-GROW-17).
+  - **Joint density release (MOR C072).** For loblolly, PLTB=−0.003408 and PNTBL=−0.004184
+    (`sn/dgf.f:579-603`). BA≤0 maps to 25; PBAL is point BA times (1−PCT/100) with the source fallbacks
+    (`sn/dgf.f:270-285`). From effective 120/120 to 25/0, the density terms alone give ×2.284; with unchanged
+    PBAL they give ×1.382 (DERIVATION). Use actual effective inputs, since positive BA<25 stays positive BA.
+    Check both pre/post states and the joint release cell in GrowthValidity before committing a removal.
   - Third-party components embedded in FVS are not lifted until audited (OPEN-GROW-13).
   - *Why:* `DGCONS` and small-tree growth both move the totals ORACLE-01 compares, so only a whole lift makes parity
@@ -615,7 +613,8 @@
 pub enum TreatmentKind { SitePrep, Herbicide, FertilizeNP, Genetics, PlantingDensity, Thin, Prune }
 pub struct GrowthValidity { pub site_index: Interval, pub age_y: Interval, pub dbh_in_max: f32,
-    pub ba_ft2_ac: Interval, pub sdi_max: f32,          // explicit ceilings (ADR-GROW-11; OPEN-GROW-17)
-    pub release: ReleaseHull,                           // joint (ΔBA, ΔPBAL) seen in the support (MOR C072)
+    pub ba_ft2_ac: Interval, pub sdi_max: f32, pub release: ReleaseSupport,
     pub regimes: RegimeClassSet, pub climate: ClimateClassSet, pub support: SupportRef }
+pub struct ReleaseSupport { pub bins: Vec<(i32,i32)>, pub fit: Digest32 }
+// Sorted observed cells for (pre−post effective BA, pre−post effective PBAL), floor into 1 ft²/ac bins.
 pub struct ResponseCard { pub treatment: TreatmentKind, pub form: ResponseForm, pub band: Interval,
     pub duration_y: u16, pub validity: GrowthValidity, pub source: SourceRef, pub evidence: EvidenceClass }
@@ -792,6 +791,7 @@
   product class, or the step is refused.
 - **INV-GROW-3 Pairing.** Paired contrasts join on r. Independent sampling of two regimes is refused.
-- **INV-GROW-4 No extrapolation.** A member outside its validity box contributes no draw and the renormalization
-  is logged. If every member of an axis is outside, the result is refused, never extrapolated (box: ADR-GROW-11).
+- **INV-GROW-4 Validity.** Test every relevant current/next state and jump. Reject a draw outside either paired arm;
+  report excluded mass against the original joint roster. An all-out axis refuses 700; any unsupported mass leaves
+  the paired result Indeterminate. Marginal display may renormalize only with its own recorded support.
 - **INV-GROW-5 Form-lineage diversity.** A certified contrast, or a decision-facing level inside H_cal, spans
   ≥ 2 form lineages on each mechanism axis it uses; otherwise it renders `indeterminate`. Data lineage is
@@ -1148,6 +1148,8 @@
 - **OPEN-GROW-17** (Growth maintainer; M0, month 2, with ORACLE-01). Values of M-FVS-SN's validity ceilings (DBH, BA,
   SDI) and joint BA/PBAL release limits, from the member's fitting support (ADR-GROW-11; MOR C072, C073). *Default:*
-  The training-cut FIA planted-loblolly support of the pinned snapshot: ceilings at its 99th percentile by species
-  group, and release limited to the (ΔBA, ΔPBAL) pairs it contains. Stand-years beyond them are out of box (G-VBOX).
+  Freeze training-cut FIA support by species group. DBH, BA and SDI ceilings use
+  its nearest-rank 99th percentiles. Release cells use vetted observed paired thinning transitions with a declared
+  thinning event, pre/post density and a matching box. With no eligible data the release cell set is empty.
+  Compute ceilings and cell membership on the training side of the holdout split.
 
 ### 14.10 What it does not claim
```

### C08

**Pin the CRS operation and keep physical uncertainty visible**

R4 hands a choice between a Helmert set and a tolerance. EPSG:1188 is a reproducible geog2D zero-translation operation for the generic NAD83/WGS 84 pair. Its published 4 m accuracy is metadata, not a hard bound or the millimetre arithmetic gate. For legal or near-edge geometry, do not use a metre-accuracy conversion as survey evidence. A CRS code alone does not determine grid origin, axis order, operation direction, or tile bytes. Tie those directly to the manifest. Refuse undeclared realizations and vertical transformations with existing 132. [EPSG:1188 operation record](https://epsg.io/1188)

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -99,5 +99,7 @@
     pub inputs: Vec<SourceInput>,                       // source, sha256, licence tier, vintage (§33)
     pub producer: Producer,                             // FforestGeo{version} | ExternalOracle{tool, version}
-    pub tolerances: [u32; 3],                           // segmentation mm, snapping mm, distortion ppm
+    pub grid_origin_mm: [i64; 2],                       // registry easting/northing origin; default [0,0]
+    pub transforms: Vec<Digest32>,                      // admitted operation receipts, in input order
+    pub tolerances: [u32; 3],                           // segmentation mm, snapping mm, projection ppm
     pub horizon_start: ForestTime,                      // opening history is recorded before this
 }
@@ -194,9 +196,9 @@
     `FCOS·SLOPE·COS(ASPECT)` and `FSIN·SLOPE·SIN(ASPECT)` (`sn/dgf.f:1125-1127`). No member reads a scalar mean
     aspect (ADR-LB-04).
-- **Build scope (DESIGN, B1 §6.6).**
-
-- **CRS.** In scope: EPSG 4269, 4326, 5070, 3005; UTM NAD83/WGS84; generic Albers; LCC 2SP; Transverse Mercator;
-  NAD83↔WGS84 as a recorded Helmert or declared-tolerance identity. Refused: NAD27/NADCON, vertical-datum conversion,
-  PROJ strings, unregistered CRS.
+- **CRS (DESIGN).** EPSG 4269, 4326, 5070, 3005; NAD83/WGS84 UTM, Albers, LCC 2SP, TM. For CONUS and Canada,
+  generic NAD83↔WGS 84 uses EPSG:1188 and its inverse (geog2D, dx=dy=dz=0 m; identity lon/lat, EPSG accuracy
+  4 m). Seal source/target definitions, axis swap to lon/lat, operation and direction, registry digest and accuracy.
+  Admit all other realization/epoch changes only with a registered operation. A rule requiring better positional
+  evidence blocks affected topology (136). NAD27/NADCON, PROJ strings and vertical or unregistered transforms → 132.
 - **Planar geometry.** In scope: Polygons with holes; validity check; area; clip; exact polygon∩grid; buffers with
   declared segmentation error; robust predicates (fs-ivl lift). Refused: Auto-repair, geodesic buffering, 3D topology.
@@ -286,6 +288,7 @@
   with analytic areas: Σ exact coverage equals the analytic area within 1 cm² per atom; INV-LB-1 holds on every tile
   of one FS-1 basket. Deterministic; 100% required.
-- **GATE-GEO-02** (CRS; Parity; M1, grace to month 9). EPSG 5070, 3005, UTM 15N/16N/10N forward and inverse on 10⁴
-  points against an external oracle [U: PROJ, lab lane only]: ≤ 1 mm; round trip ≤ 1 µm.
+- **GATE-GEO-02** (CRS parity; M1, grace to month 9). EPSG 5070, 3005 and UTM 15N/16N/10N forward/inverse
+  on 10⁴ points vs the same pinned lab operation: ≤1 mm; round trip ≤1 µm. Separately verify 1188
+  maps lon/lat unchanged in both directions and records 4 m published accuracy (never a geometry error bound).
 - **GATE-GEO-03** (oracle parity; Parity; M1, grace to month 9). Per-stand area from `fforest-geo` against the
   oracle-lane Landbase of the same basket: max relative difference ≤ 10⁻⁶.
@@ -298,5 +301,5 @@
   20/20.
 
-- **KILL-GEO-1.** Fires if GATE-GEO-01 or GATE-GEO-02 has not passed by month 9. *Fallback:* freeze `fforest-geo`;
+- **KILL-GEO-1.** Fires if any of GEO-01…03 or LB-04 lacks a pass by month 9. *Fallback:* freeze `fforest-geo`;
   Landbases come only from the oracle lane, `Transferred`, with no area certification. Kernels are unchanged.
 - **BET-LB-1 Compile-once suffices for FS-1 and FS-2 (decided M2).** *Falsifier:* more than one amendment per
```

### C09

**Retain overlaps in the coverage atoms and pin their wire row**

A cell containing overlapping SMZs, corridors or external openings violates the single-id-per-layer assumption. Dropping a duplicate membership changes legal limits and area. A per-layer dictionary of sorted sets preserves the six slot indexes and fixed 40 B atom row. Arithmetic on projected coordinates is exact once quantized. Accuracy against source geometry still includes the transform, segmentation and input errors, so describe the zero rasterization error on the quantized overlay only. Bind the sort and row preimage so two producers can build a common digest. The signing digest must not include its own result field.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -102,10 +102,9 @@
     pub horizon_start: ForestTime,                      // opening history is recorded before this
 }
-pub struct CellId { pub tile: TileId, pub row: u16, pub col: u16 }   // tiles index the CRS's fixed grid
-                                     // (ADR-LB-01): one cell on every Landbase of that (crs, cell_m)
+pub struct CellId { pub tile: TileId, pub row: u16, pub col: u16 }  // row/col within the manifest's grid
 pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
                    ExternalOpening(ExternalOpeningId) }  // off-property opening in the edition's band
-pub struct CoverageAtom { pub cell: CellId, pub idx: u16,       // canonical: sorted by (cell, slots)
-    pub slots: [u32; 6], pub area_cm2: u32 }  // one per UnitRef layer, 0 = none; all 0 = no-data; Exact
+pub struct CoverageAtom { pub cell: CellId, pub idx: u16,
+    pub slots: [u32; 6], pub area_cm2: u32 }  // per-layer dictionary index; 0 = empty, all-zero = no-data
 pub struct Coverage { pub cell: CellId, pub unit: UnitRef, pub area_cm2: u32 }   // Σ atoms holding `unit`
 pub struct CellTerrain { pub cell: CellId, pub elev_dm: i32, pub slope_permille: u16,
@@ -142,19 +141,20 @@
     AddOpening(OpeningRecord), ReclassifyOpening { unit: UnitRef, kind: OpeningKind, evidence: EvidenceRef },
     AddTerrainTile(TileId), ReplaceSource(SourceInput) }   // applied in order (ADR-LB-05)
-pub struct SourceInput { pub source: SourceRef, pub sha256: Digest32, pub tier: LicenceTier, pub vintage: Vintage }
-pub trait LandbaseView { /* stand_area, coverage, atoms, adjacency, openings, site, terrain, routes: Known<_> */ }
+pub struct SourceInput { pub source: SourceRef, pub sha256: Sha256, pub tier: LicenceTier, pub vintage: Vintage }
+pub trait LandbaseView { /* keyed lookups return Known<T>; absence of coverage is Unknown, not zero */ }
+// Empty known adjacency differs from unknown topology row.
 ```
 
-- **Coverage atoms (the home P2 §9.4 cites).** In a cell, an atom is a maximal region with one set of covering
-  units, at most one per `UnitRef` layer; atoms partition the cell, and an atom with no units is no-data. Area:
-  each atom's exact area (shoelace, exact rationals on projected vertices) floored to whole cm², then the
-  cell's remaining cm² go one each to the largest fractional parts, ties to the lower `idx`. Atoms sum to the
-  cell area exactly (9,000,000 cm² at 30 m); a unit's `Coverage` is the sum of its atoms, and any union of
-  units, across overlapping layers too, sums each common atom once.
-- **Persisted (FMT-LB-1).** Every table above and `LandbaseAmendment`, under one `LandbaseId` in the CAS (§12):
-  little-endian fixed-width rows sorted by key (lists as an offsets column plus a value table), one table per
-  file, a BLAKE3 root over the table digests. Sums over cells are u64 (a tile is 9.44 × 10¹² cm²).
-  `fforest_landbase::load(id) -> Result<Landbase, Refusal>` checks the root and INV-LB-1 on every tile before any
-  read. `area_gis` is Derived (equal-area CRS, distortion bound stated); `area_legal` is a deed Assertion or
+- **Atoms (§9.4).** Overlay quantized mm rings exactly. Group a cell's faces by the six sorted sets of covering
+  UnitRefs, retaining same-layer overlaps. Order the per-layer set dictionaries lexicographically, empty at 0, and
+  assign idx by slot tuple order within the cell. Floor rational shoelace areas to integer cm² and give remaining
+  cm² to largest fractional parts, ties by idx. Every union counts a matching atom once; each 30 m cell sums to
+  9,000,000 cm². This removes binary-rasterization error on the projected geometry.
+- **FMT-LB-1 (§12 CAS).** Fixed little-endian table rows in key order; lists use u32 offsets with terminal offset.
+  Per-tile atom row is row/col/idx (u16 each), reserved zero u16, six u32 slots, u32 area, zero u32 (40 B).
+  Use u64 tile sums. The root hashes versioned, sorted (table key, digest) pairs and manifest, excluding
+  `LandbaseAmendment.result` from the preimage; append the reference after sealing. Load verifies digests,
+  encoding, key order and INV-LB-1 (130). `area_gis` is Derived with a distortion bound; `area_legal` stays
+  Assertion or Elicited. Oracle areas follow INV-LB-8.
   Elicited claim (INV-LB-2).
 - **Compile pipeline (DESIGN).** Each stage writes a receipt.
@@ -164,5 +164,5 @@
   3. Validate geometry: refuse invalid polygons; never auto-fix.
   4. Project to the manifest CRS through a registered transform. The transform is itself a Claim (E030 pattern).
-  5. Overlay every layer per cell into `CoverageAtom`s with largest-remainder integer cm² areas (above).
+  5. Overlay quantized rings per cell (§13.4). Reject row-key overflows and invalid memberships with 130.
   6. Derive terrain from 3DEP DEMs: 30 m everywhere, 10 m sparse tiles where an SMZ or slope rule reads it.
      Slope and aspect use Horn's 3×3 differences (slope as tan × 1000; aspect clockwise from grid north,
@@ -212,6 +212,6 @@
 ### 13.5 Invariants and guards
 
-- **INV-LB-1 Conservation.** In every cell the `CoverageAtom` areas (§13.4) sum to the cell area, and each
-  layer's `Coverage` to it minus the atoms holding none of that layer's units, in integers, checked at load.
+- **INV-LB-1 Conservation.** Each cell equals Σ atom areas; each unit equals Σ areas of matching atoms. The
+  layer union equals the cell minus its empty-slot area. Check each at load in integer cm².
 - **INV-LB-2 Two areas.** `area_gis` and `area_legal` are separate claims, never merged or reconciled silently.
 - **INV-LB-3 Units.** Harvest units are one stand by default, or unions from an owner layer or `MergeStands`,
@@ -284,6 +284,7 @@
 
 - **GATE-GEO-01** (coverage conservation; Known answer; M1, grace to month 9). 200 random stands and 50 SMZ strips
-  with analytic areas: Σ exact coverage equals the analytic area within 1 cm² per atom; INV-LB-1 holds on every tile
-  of one FS-1 basket. Deterministic; 100% required.
+  with analytic areas must match within 1 cm² per atom; check conservation on every tile of one FS-1 basket.
+  Plant two same-layer footprints of 10 cm² each sharing 5 cm². Both queries return 10 and their union returns
+  15 cm² (DERIVATION); require both producers to preserve all three answers.
 - **GATE-GEO-02** (CRS; Parity; M1, grace to month 9). EPSG 5070, 3005, UTM 15N/16N/10N forward and inverse on 10⁴
   points against an external oracle [U: PROJ, lab lane only]: ≤ 1 mm; round trip ≤ 1 µm.
```

### C10

**Use one fuzz rule and one QMC upstream id**

R4_RULES items 14 and 16. §13 already cites P2's invariant but paraphrases its threshold, and §14 cites §13 rather than the owner. The classification matters because 120 and the statutory 252 have distinct recovery paths. The point is never exported and the fallback cannot offer a finer custom join. L-06 is the actual Sobol/Owen lift. UA-FSIM-13 is the registered upstream ask, but its arrival cannot silently change the frozen specification.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -219,6 +219,5 @@
   contact and the rule edition's distance band. A unit with perimeter²/area above the edition's bound (default
   50, DESIGN; a square is 16) carries the `fragmented-unit` flag, which §27 uses as an exploitation detector.
-- **INV-LB-4 Fuzz floor.** A `FuzzedPoint` never joins a cell finer than its radius (P2 INV-SUP-3; 120). A plot
-  matched to lidar, NAIP, a pixel or a parcel is P5B's statutory 252 (INV-DATA-2), never also 120.
+- **INV-LB-4 Fuzz floor.** Apply P2 INV-SUP-3 (120); statutory plot matching uses P5B INV-DATA-2 (252).
 - **INV-LB-5 Parsing boundary.** No kernel parses a geometry file. Only `fforest-ingest` does.
 - **INV-LB-6 No coordinates outside the manifest.** Public types carry `CellId` and `UnitRef`. Bearings, slopes
@@ -451,6 +450,6 @@
   axes are quasi-random (Sobol/Owen through the fs-rand lift, whose `MAX_SOBOL_DIM = 10` is asserted at
   `fs-rand/src/qmc.rs:31, 83`). The `BeliefSpec` names those 10 in priority order, mechanism axes of the decision
-  under study first. The remaining axes draw from keyed Philox streams until UA-FSIM-QMC extends the direction
-  numbers. *Why:* common-mode bias is 99.9% of ownership-scale variance (X-B2-5 §5), so world draws buy more than
+  under study first. Excess axes use keyed Philox (P5A L-06; UA-FSIM-13, §34.4). Changes require a new spec hash.
+  *Why:* common-mode bias is 99.9% of ownership-scale variance (X-B2-5 §5), so world draws buy more than
   per-stand sampling. Sharing a draw's members and biases across stands keeps ownership totals coherent on r.
   *Rejected:* R_s = 8 at world scale, 8× the memory (129 GiB at FS-3) for a per-stand term worth 0.15% relative SD;
@@ -801,7 +800,5 @@
   disaggregated list reproduces the card's stand-level response within its band (property test).
 - **INV-GROW-7 One operator.** ADR-GROW-05's single digest-checked operator spec.
-- **INV-GROW-8 Fuzz-aware covariates.** FIA covariates are taken on grids coarser than the fuzz radius (≥ 2 km).
-  Swapped private plots get county-level covariates only (OPEN-GROW-4). Plot matching to lidar or NAIP is refused
-  (INV-LB-4).
+- **INV-GROW-8 Fuzz-aware covariates.** Apply P2 INV-SUP-3, including county-only support for exchanged plots.
 - **INV-GROW-9 No unlabelled board feet.** FVS `BdFt` is imported only with a declared log rule. Otherwise board
   feet are recomputed from bucked logs under typed rules (§8; the FVS-SN rule is OPEN-GROW-5).
```

### C11

**Align response evidence defaults and the $5.2 lever subtotal**

The lead's §1.4 independently itemizes thinning at $2.0/ac/yr. The response targeting component of $3.2 leaves $5.2 total. It is an assumption-based headroom prior. On the printed $60 baseline, $3.20 is 5.33%, not 5.4% at one decimal. Remove the redundant ratio. The user asks for the Assumed default across §§14–15. Require a trusted, protocol-bound record to move to Elicited and keep even valid Sim assumptions from issuing a certified claim.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -711,8 +711,7 @@
   for Gulf South conditions [U]; else the 99th percentile of plot SDI = Σ tpa·(d/10)^1.605 by forest type, so the axis
   keeps two lineages). FS-2: same pattern.
-- **Ingrowth / regeneration.** FS-1: planting cohort plus Elicited survival card; FIA ingrowth for natural stands.
-  FS-2: FIA ingrowth (hemlock); RESULTS-reported regeneration as evidence (E259).
-- **Response (fertilize N+P, herbicide, site prep, genetics, density).** Cards per §15.4's table (FS-2
-  fertilization: OPEN-GROW-2).
+- **Ingrowth / regeneration.** FS-1 planting cohorts with survival cards (ADR-REG-04); FIA natural ingrowth.
+  FS-2 FIA hemlock ingrowth and RESULTS regeneration evidence (E259).
+- **Response.** §15.4.
 - **Climate.** FS-1: stationary against a 3-PG-lite modifier (ProcessPhysiology). FS-2: same.
 
@@ -1107,7 +1106,6 @@
 ### 14.9 OPEN
 
-- **OPEN-GROW-1** (Growth maintainer; M0, BET-REG-1). Quantitative FS-1 treatment-response sources (fertilize N+P,
-  herbicide, site prep, genetics, density). *Default:* Elicited bands; dependent contrasts Indeterminate;
-  `treatment-response-sensitive` on.
+- **OPEN-GROW-1** (Growth maintainer; M0, BET-REG-1). FS-1 quantitative response sources. *Default:*
+  ADR-REG-04 (Assumed in Sim pending named elicitation); dependent contrasts Indeterminate and detector on.
 - **OPEN-GROW-2** (Growth maintainer; M3). FS-2 fertilization: ORGANON response not wired in OC/OP; base model
   INW-only (`organon/orgfert.f:6`; `base/ffert.f:117, 128`). *Default:* `Fertilize` on FS-2 renders Indeterminate
@@ -1196,7 +1194,6 @@
       by −$700 and leaves T* alone. With 120 and 3 in place of 125 and 6 the thinned T* moves to 27 by $0.07/ac, so
       T* belongs to the pinned table, never to the $2,150 point alone.
-    - These are screening thresholds, not yield predictions.
-  - **DERIVATION (P01 §1.4; C040).** Silvicultural response targeting is the one uncalibrated lever
-    class: central $3.2/ac/yr, 5.4% of FS-1 net cash.
+  - **DERIVATION (P01 §1.4; C040 inputs Assumed).** Uncalibrated central $5.2/ac/yr = response targeting
+    $3.2 + thinning $2.0 (DERIVATION).
   - **DIGEST (R6:89, R6:254).** The USFS Research Data Archive holds public-domain growth and field-study
     datasets. PTAEDA4 (the FMRC loblolly plantation model) is not free and is avoided.
@@ -1232,6 +1229,6 @@
   Faustmann with fixed stumpage as the scheduler, wrong once a row binds (H-B4-A; ADR-SCHED-01).
 - **ADR-REG-04: Treatment effects only through response cards.** A treatment with no card for the stand type is
-  refused, never simulated as zero effect. Until a named human enters an Elicited band, the card is an `Assumed` band,
-  Sim only and labelled. A card is `Elicited` only when a named human enters it under a registered protocol as an
+  refused (143). An admitted unsourced band begins as `Assumed`, labelled and usable only in Sim,
+  with dependent contrasts Indeterminate. A named human upgrades it under a registered protocol via an
   `ElicitationRecord` (FMT-ELICIT-1, §15.4; P4 §29.4 enforces it): each expert's 5th–95th percentile relative response
   at a stated age and dose, the band their hull. An agent's draft stays a quarantined Assertion (P4 §28.12). A
@@ -1311,11 +1308,10 @@
 ```
 
-| FS-1 treatment | Card lineage at M0 | FIA identifies it? | FS-2 status |
-|---|---|---|---|
-| Site prep, herbicide | Elicited band; trial cards when sourced (BET-REG-1) | No (codes only) | Elicited |
-| Fertilize N+P | Elicited band; trial cards when sourced | No | Indeterminate (OPEN-GROW-2) |
-| Genetics (stock class) | Elicited band (OPEN-REG-1) | No | Elicited |
-| Planting density | FVS-SN dummy is a planted exploit only; Elicited band | No | Elicited |
-| Thin, prune | Kernel removals plus response card for release | Untreated growth only | Kernel plus card |
+| FS-1 treatment | M0 response source (every band follows ADR-REG-04) | FS-2 |
+|---|---|---|
+| Site prep, herbicide, genetics | Assumed → Elicited by FMT-ELICIT-1, then trial-calibrated where held-out evidence passes | Same |
+| Fertilize N+P | Same | Indeterminate (OPEN-GROW-2) |
+| Planting density | Same; FVS-SN dummy only a planted exploit | Same |
+| Thin, prune | Kernel removals plus a band for release | Same |
 
 - **Persisted.** `RegimeSpec`, `RegimeColumn` digests and `LegalityReceipt` (FMT-REGIME-1). Columns are
@@ -1416,12 +1412,10 @@
   site prep, genetics, planting density) have a citable public quantitative source with a validity box. That
   includes at least two USFS RDA long-term loblolly spacing, thinning or fertilization datasets as a held-out
-  Intensive-Trial stratum (B5 A3; R6:89 [DIGEST]). *Falsifier:* fewer than 3. *Consequence:* those treatments
-  stay Elicited bands, their contrasts render Indeterminate, and §27 runs them only as `TreatmentResponse`
-  misspecification classes. Contrasts on them also fall under KILL-GROW-CONTRAST (§14.8).
+  Intensive-Trial stratum (B5 A3). *Falsifier:* fewer than three sources. Those treatments stay under ADR-REG-04, with Indeterminate contrasts and TreatmentResponse misspecification in §27.
+  KILL-GROW-CONTRAST also applies (§14.8).
 
 ### 15.9 OPEN
 
-- **OPEN-REG-1** (Growth maintainer; M1). Public quantitative source for genetic-gain (stock-class) responses.
-  *Default:* Elicited band; dependent contrasts Indeterminate.
+- **OPEN-REG-1** (Growth maintainer; M1). Public genetics-response source. *Default:* ADR-REG-04, Indeterminate.
 - **OPEN-REG-2** (Growth maintainer; M3). Uneven-aged and natural-regeneration regimes outside the wedge. *Default:*
   Refused (FFOREST-REF-700) until a member with an uneven-aged box exists.
@@ -1431,5 +1425,5 @@
 ### 15.10 What it does not claim
 
-- No calibrated treatment response: cards are Elicited or Transferred until trial-calibrated.
+- Treatment-response evidence follows ADR-REG-04.
 - No optimal rotation age: flip thresholds are conditional on stated prices, carry and continuation.
 - No legal compliance: regimes emit obligations, and compliance is never asserted (INV-P6).
```

### C12

**Freeze the search winner before the holdout and test multiplicity**

Selecting the best holdout result reintroduces the same optimizer's curse even if every candidate has an independent discovery seed. The existing +$17.28 and +$0.06 could be one Monte Carlo outcome, but the plan leaves the exact noise model, shortlist rounding, holdout count, winner lock and comparison family open. Define them. Preserve the incumbent even where eight near ties enter scheduling. A baseline shared across all candidates affects incumbent comparisons and cancels in candidate-pair comparisons. DERIVATION (`r4_p3a_derivations.py`): under the explicit Normal fixture, mean in-race +$17.3163/ac, held-out −$0.07685/ac (SE $0.423003/ac) and 188/200 reps retain all eight. At tie retention p=.95, ≥180/200 has probability .99884; the holdout unbiased-mean normal check has nominal .99, not the combined gate. Total candidate work 98,816 spec-draws = 118.58 core-s, plus one cache-miss incumbent replay per discovery and holdout draw (128 more pair keys).

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -1252,14 +1252,14 @@
   thin is a $103.32/ac discrepancy between two correct numbers. *Rejected:* LEV computed inside `regime`, a second
   value algebra beside §20's.
-- **ADR-REG-07: Regime search is legal first, paired and held out.** `fforest forest regime search` expands a
-  `RegimeGrammar` (≤ 4,096 specs, else 139) and drops illegal specs, counted by family (INV-REG-1). Legal specs are
-  ranked by paired advantage over the incumbent on common draws (INV-GROW-3): 16 draws keep ¼, 32 keep ½, then 64,
-  ties to the lower spec id. The top 8 re-run on a holdout set (seed root BLAKE3(seed_root, "holdout")) that gives
-  every reported value; specs not Holm-below the winner (one-sided 95%) go to §16 as near-tie columns. *Why:* finding
-  the regime is the owner's largest lever, and density, thinning, treatments and price-band timing interact. The best
-  of many noisy estimates is inflated: of 256 equal specs at $50/ac per-draw SD, the in-sample winner shows +$17.28/ac
-  and its holdout +$0.06 (DERIVATION, `planning/repro/p3a_r3_integration.py` §5; GATE-REG-SEARCH-01). *Rejected:*
-  continuous optimizers (triggers are discrete, and each probe needs a legality receipt); the in-sample winner (the
-  optimizer's curse); one column per stand to §16, which forces a worse repair when a row binds.
+- **ADR-REG-07: Legal-first paired search.** Expand the grammar canonically (≤4,096 specs, else 139), count
+  illegal specs by code, drop them, and use the legal incumbent as outside option. Rank paired mean advantage
+  on nested 16/32/64 draws, keeping ceil(N/4), then ceil(N/2), ties by spec id. Freeze winner and up to eight
+  finalists before 64 disjoint review draws (seed BLAKE3 over canonical (seed_root, "holdout")). Rank for selection
+  on the race only. Report the frozen winner's holdout estimate and selection gap; run Holm at .05 over all
+  two-sided paired t comparisons among finalists. Offer the winner and those not significantly below it, plus
+  the incumbent. With no legal candidate retain the incumbent and counts.
+  *Why:* coupled density, treatments and timing need a grammar. Fresh draws estimate the selected policy's
+  value after race selection. Near ties give the scheduler feasible repair options. *Rejected:* continuous
+  search skips legality receipts; reporting race values as projected gains selects noise; one column impedes repair.
 
 ### 15.4 Types and interfaces (DESIGN)
@@ -1374,6 +1374,6 @@
 - **`fforest forest regime search`** (M1).
   `--grammar <g.toml> --stand <id>|--class <c> --cut <id> --currency ... --prices <scenario>` plus §29 async job flags
-  → `RegimeSearchReport` (ADR-REG-07). A 4,096-spec grammar is 98,816 spec-draws with draws reused across rounds,
-  about 119 core-s per stand at §14.4's planning values (DERIVATION, `planning/repro/p3a_r3_integration.py` §6).
+  → `RegimeSearchReport` (ADR-REG-07). Full grammar, cached incumbent: 98,816 spec-draws on reused prefixes,
+  about 119 core-s/stand at §14.4's 30-year rates (DERIVATION).
 - **`fforest forest regime flip`** (M1). `--stand <id> --regime <id> --quantity age-gross|mortality-k|response-band` →
   flip thresholds with basis.
@@ -1401,8 +1401,9 @@
   - A `RegimeColumn` that carries KA-1b's undebited final yield refused with FFOREST-REF-145.
   - Deterministic; 100% required. The cash identities are shared with GATE-VAL-01 (§20).
-- **GATE-REG-SEARCH-01 (Known answer, M1).** (1) Ages 16–40 on §15.1's unthinned table give T* = 28 by $1.66/ac. (2)
-  256 equal specs at $50/ac noise, 200 replicates: mean holdout winner advantage within ±2.576 SE of 0, and all top 8
-  near-ties in ≥ 90% (186/200, `planning/repro/p3a_r3_integration.py` §5); P = 0.99 if unbiased. (3) An uncarded
-  treatment counts 143 per spec; 4,097 specs refuse FFOREST-REF-139. (1) and (3) are deterministic.
+- **GATE-REG-SEARCH-01** (Known answer; M1). §15.1's unthinned table yields age 28 by $1.66/ac. Run 200 repeats
+  of 256 equal specs, fixed 0 incumbent, independent candidate Normal(0,50²) $/ac per draw, seed 20261128.
+  Freeze each winner before holdout. Require its mean held-out advantage within ±2.576 SE of zero and all eight
+  retained in ≥180/200 runs; log race bias independently. Plant −100 $/ac on one finalist only in holdout:
+  its estimate changes but frozen winner id cannot. Check uncarded 143 per spec and 4,097-spec refusal 139.
 - **GATE-REG-LEGAL-01 (Known answer, M1).** 60 hand-authored regime specs taken from rule text: 30 legal and 30
   illegal across six families (order, age, regeneration window, missing hold or waste, trigger observability,
```

### C13

**Keep the LEV known answers and fix the flip contract**

The four printed LEVs, the age flips, the thin break-even and the best-versus-runner-up margins reproduce. The source of confusion is conditioning. KA-1b explicitly supplies an unchanged final cash line and is therefore algebra only. The age-29 equation uses a fixed continuation LEV and an additional period of carry. Runtime age should use full matched-basis cash flows when a delay also changes thinning, costs or continuation. Mortality/response signs may be nonmonotone, with multiple roots and endpoints of the same sign. Report a tested bracket and direction, keep otherwise unresolved. The $0.07 alternate slope/curvature case should stay a regression against overclaiming T*.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -458,7 +458,7 @@
 - **ADR-GROW-04: Decisions consume certified paired contrasts.** A `RegimeContrast` is certified only if all four
   hold: (1) `sign_mass ≥ 0.8` across W; (2) each mechanism axis it uses is varied by ≥ 2 members; (3) it spans ≥ 2
-  form lineages on those axes inside H_cal (INV-GROW-5); (4) every response card it depends on has a band whose two
-  ends give the same sign. Otherwise it renders `indeterminate` with flip margins: mortality multiplier k*, the
-  response-band endpoint and the climate class. *Why:* pairing cancels only the errors orthogonal to the decision's
+  form lineages on those axes inside H_cal (INV-GROW-5); (4) each response band has a supported same-sign
+  enclosure under joint sensitivity. Otherwise render Indeterminate with flip margins for mortality,
+  response band and climate class. *Why:* pairing reduces shared noise but cannot resolve the choice's
   own mechanism flux (B2 §3.7), so that flux must vary. One member cannot disagree with itself, hence (2) and (3).
   Condition (4) keeps a card band from flipping the verdict, and (1) keeps a bare majority of draws from passing as a
@@ -1177,23 +1177,13 @@
   - **REPORT (E207, E208).** The illustrative southern pine regime: final cut at 28 years, 100 green t/ac, a
     20/25/55 pulp/chip-and-saw/sawtimber mix at $8/$18/$28 per ton, giving $2,150/ac gross stumpage.
-  - **DERIVATION (fixture, B4 §7.1; the KA home §20 and §27 cite; `planning/repro/p3a_r2_integration.py`).**
-    Exact rationals at 5% real, $35/ac/yr carry and $300/ac replant (1.05²⁸ = 3.920129). Two variants.
-    - **KA-1a, unthinned** (the gym's KA-1a, §27). LEV = (2,150 − 300 × 1.05²⁸)/(1.05²⁸ − 1) = +$333.53/ac without
-      carry, and 333.53 − 35/0.05 = −$366.47/ac with it.
-    - **KA-1b, thinned.** B4's fixture adds an age-15 thin of 20 t/ac pulp at $8/t = $160/ac. That adds
-      160 × 1.05¹³/(1.05²⁸ − 1) = +$103.32/ac, giving +$436.85/ac without carry and −$263.15/ac with it.
-      KA-1b is a cash-line fixture for the value algebra. Its $2,150 final harvest is a stated input that the
-      thin does not debit (X3 A7). As a `RegimeColumn` it would be refused (FFOREST-REF-145, ADR-REG-05).
-    - **Flip thresholds.** Age-29 gross must exceed 1.05 × 2,150 + 35 + 0.05 × LEV to beat cutting at 28. That
-      is $2,279.34/ac under the thinned continuation (LEV −263.15) and $2,274.18/ac under the unthinned one
-      (LEV −366.47).
-    - **Thin break-even.** A no-thin regime beats the thinned one only if its age-28 gross exceeds the thinned
-      regime's final by more than 160 × 1.05¹³ = $301.70/ac, which is $2,451.70/ac against a $2,150 thinned
-      final. Because that final is undebited, the threshold is biased toward thinning (X3 A7).
-    - **Stumpage table** (DESIGN fixture, so that T* is derivable). G(T) = 2,150 + 125(T − 28) − 6(T − 28)² $/ac
-      for T ∈ [16, 40]: G(27) = 2,019, G(29) = 2,269. LEV(T) = (G(T) − 300 × 1.05^T)/(1.05^T − 1) peaks at T* = 28
-      in both variants, by $1.66/ac over T = 29 unthinned and $2.86/ac over T = 27 thinned; carry shifts every LEV
-      by −$700 and leaves T* alone. With 120 and 3 in place of 125 and 6 the thinned T* moves to 27 by $0.07/ac, so
-      T* belongs to the pinned table, never to the $2,150 point alone.
+  - **KA-1a** and **KA-1b** (DERIVATION, B4 §7.1). Cash in $/ac: at t=0 replant 300, at age 28 gross 2,150;
+    KA-1b adds 160 at 15 (20 green t/ac × $8/t). Real d=1.05; LEV(T)=(G(T)+thin·d^(T−15)−300·d^T)/(d^T−1),
+    minus 35/.05=700 with end-year carry. Age 28 KA-1a is +333.53/−366.47, KA-1b +436.85/−263.15 (without/with).
+    KA-1b is a cash identity: its undebited terminal yield as a physical column refuses 145.
+    At fixed carry-inclusive continuation, age-29 flip is d·2,150+35+.05·LEV: 2,274.18 in KA-1a or 2,279.34
+    in KA-1b. No-thin at age 28 ties the latter only at 2,150+160·d^13=2,451.70, an undebited-thin threshold.
+    Stumpage fixture G(T)=2,150+125(T−28)−6(T−28)², integer T=16…40: T*=28 both, margins 1.66 vs 29 and
+    2.86 vs 27 respectively. Carry leaves T* fixed; replacing (125,6) by (120,3) moves KA-1b to 27 by 0.07.
+    Use exact rationals before display settlement; these thresholds apply to the stated cash lines.
     - These are screening thresholds, not yield predictions.
   - **DERIVATION (P01 §1.4; C040).** Silvicultural response targeting is the one uncalibrated lever
@@ -1297,6 +1287,7 @@
 pub enum ContrastVerdict { Certified { sign: Sign }, Indeterminate { margins: Vec<FlipMargin> } }
 pub enum FlipQuantity { AgeGross, MortalityK, ResponseBand }                       // `regime flip` (§15.7)
-// Search: AgeGross in closed form (§15.1); MortalityK by 40-step bisection on k ∈ [0.1, 10] for a sign change of
-// the paired mean; ResponseBand at both band ends. No sign change in range: "> 10" or "< 0.1".
+// AgeGross uses §15.1 only with fixed continuation and unchanged cash lines; else §20 reprices both policies.
+// Report the bracket for a supported sign change; bisect MortalityK only with certified monotonicity on [0.1,10]
+// (40 steps). Endpoint agreement alone proves neither absence of a root nor a response band's stable sign.
 pub struct FlipThreshold { pub quantity: FlipQuantity, pub value: ClaimRef, pub basis: Digest32 }
 pub struct LegalityReceipt { pub spec: RegimeId, pub edition: RuleEditionId, pub checks: Digest32 }
@@ -1396,6 +1387,5 @@
 - **GATE-REG-KA-01 (Known answer, M1; with GATE-GYM-KA-01).** It is M1 because it needs both the growth kernel
   (§14) and the value layer (§20). In exact rational arithmetic:
-  - Faustmann T* = 28 on §15.1's stumpage table in both variants, with both margins ($1.66 and $2.86/ac).
-  - Every §15.1 value to the cent: the four LEVs (KA-1a and KA-1b, with and without carry) and three thresholds.
+  - §15.1's fixture T*, both margins, alternate-table flip, four LEVs and three thresholds, to the cent.
   - A request without the carry flag refused with FFOREST-REF-147.
   - A `RegimeColumn` that carries KA-1b's undebited final yield refused with FFOREST-REF-145.
```

### C14

**Separate honest VOI from delay and use defined sampling error**

The same action can remain optimal and still be worth less when delayed. Use late-vs-late EVSI and carry the late-vs-now loss separately into net. Six actions × 1,024 × 4.8 ms is 29.49 core-s for a one-time matrix, or 58.98 core-s for two times unless reused. The stated MC tail percentages lack a complete error/prior fixture in the plan. ESS for draw rows that share the same world/jitter ensemble and sample sizes with common streams should be computed on normalized weights and SE should account for the generation design. Pin the no-flip and exact measurement cases to zero lead time for the identities. Report repeated-monitor bounds only under a registered CLT approximation; known-answer quadrature is deterministic. DERIVATION (`r4_p3a_derivations.py`): binomial pass rates .981626, .257839 and .007836. Those rates assume independent repetitions at known coverage.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -912,7 +912,8 @@
 // fforest-growth::inventory (→ fforest-belief at M2): the one VOI engine; P3B §26.11 supplies the VoiProblem.
 pub trait VoiProblem { fn id(&self) -> Digest32; fn actions(&self) -> u16; fn reads_weights(&self) -> bool;
-    fn value(&self, a: u16, p: ParticleIdx, late: bool) -> Money; fn choose(&self, w: &[f64]) -> u16; }
+    fn value(&self, a: u16, p: ParticleIdx, late: bool) -> Money; fn choose(&self, w: &[f64], late: bool) -> u16; }
 pub struct VoiEstimate { pub measurement: MeasurementId, pub problem: Digest32, pub set: RealizationSetId,
-    pub size: u32, pub n: u32, pub looks: u8, pub evsi: Money, pub cost: Money, pub net: Money, pub se: Money,
+    pub size: u32, pub n: u32, pub looks: u8, pub evsi: Money, pub delay: Money,
+    pub cost: Money, pub net: Money, pub se: Money,
     pub degenerate: u32, pub verdict: VoiVerdict }
 pub enum VoiVerdict { Buy, DoNotBuy, BreakEven, Indeterminate { lo: Money, hi: Money, why: VoiWhy } }
@@ -921,27 +922,21 @@
 
 - **VOI engine (DESIGN).** `fforest forest inventory voi` and P3B's `fforest decision voi` (§26.11) both return it.
-  - *Inputs.* A caller-built `VoiProblem` (one card, `--cards` or `--ownership`): its rule, and each action's §20
-    value decided now (V_now) or a lead time later (V_late). One `registries/measurements.toml` row (error model,
-    lead time, acquisition cost c). The actor's realization set, never sealed members (INV-P1): W = 64 draws,
-    each with R_v = 16 stand jitters from the `BeliefSpec` priors for a stand-scale measurement.
-  - *Loop.* V is computed once per particle: A = 6 actions × 1,024 particles is 29 core-s per stand at §14.4's values
-    (DERIVATION, `planning/repro/p3a_r3_integration.py` §6). Draw i (Philox key: problem, measurement, size, i; P2
-    ADR-DET-02) takes world i mod W and jitter ⌊i/W⌋ mod R_v (stratified), simulates y_i with the
-    `ObservationOperator` (ADR-GROW-05), reweights by `log_lik(y_i)`, takes a*(y_i) = `choose(w)` and records d_i =
-    V_late(a*(y_i), θ_i) − V_now(a*_prior, θ_i), summed over the cards. EVSI = mean d_i, net = EVSI − c, SE =
-    sd(d)/√n. Sizes share the y streams.
-  - *Stop.* n = 256, doubled at each look to 4,096 (five looks): `Buy` or `DoNotBuy` at the first look with |net| ≥
-    2.576·SE (Bonferroni: 5 × 0.01 = 0.05 family-wise), `BreakEven` once SE ≤ 0.05·c, else `Indeterminate` at 4,096
-    with its interval. A reweighting with ESS < 32 is degenerate unless the error model is exact; over 5% degenerate
-    doubles R_v once and, if still over, gives `ParticleDegenerate`. At a 10% cruise SE and 25% prior SD, ESS < 8 on
-    64 draws flags 8.3% of draws with EVSI correct, and ESS < 32 on 1,024 particles 1.5% (DERIVATION,
-    `planning/repro/p3a_r3_integration.py` §3). A rule with `reads_weights()` false gives `RuleIgnoresWeights`.
-    Otherwise, if no y can change a*, d ≡ 0: EVSI = 0, SE = 0, `DoNotBuy`.
-  - *Checks.* GATE-GROW-VOI-01; the lifted knowledge gradient (P5A L-07) is its large-W Gaussian limit, and a
-    measurement bought in Sim is scored against the estimate through the same operator.
-  - *Why:* reweighting reuses the realization set: n operator calls and n decisions, not n × W nested fits.
-    *Rejected:* nested Monte Carlo (W× the cost); a Gaussian preposterior (values kink at action switches); a
-    second engine in §26 (two answers to one question); V computed in belief, a back-edge to §20; a constant
-    delay cost, which misprices waiting whose loss depends on state.
+  - *Inputs.* One caller-built `VoiProblem` (P3B §26.11), measurement model, lead time, cost c and the actor's weighted
+    particles (64 worlds × 16 jitters for a single stand), with values on a common §20 basis at both decision times.
+  - *Loop.* Cache V_now and V_late per action/particle. For each outer i, sample a particle from the weighted prior
+    by Philox keyed (problem, measurement, i), simulate the largest requested sample and use its prefix for each
+    size. Use log-sum-exp likelihood weights. With A₀=choose(prior) for the current rule and A_L the choice from
+    the same rule using delayed values, let s_i=V_late(A(y_i),θ_i)−V_late(A_L,θ_i) and
+    d_i=V_late(A_L,θ_i)−V_now(A₀,θ_i). Report EVSI=mean(s), delay=mean(d), net=mean(s+d)−c, SE=sd(s+d)/√n,
+    conditional on the frozen weighted roster.
+  - *Stop.* At n=256,512,1024,2048,4096 use mean ± 2.576·SE (Normal approximation, five Bonferroni looks).
+    BreakEven when the whole interval is in ±.05c, otherwise Buy/DoNotBuy only on a resolved sign; unresolved
+    at cap is Indeterminate. ESS=1/Σw²: >5% of draws below 32, except exact models, doubles jitters once and
+    restarts the looks; if still >5%, ParticleDegenerate. A weight-free rule gives RuleIgnoresWeights.
+    A structural no-flip gives EVSI and EVSI SE zero; net still includes delay. With zero delay and positive cost,
+    it gives DoNotBuy. GATE-GROW-VOI-01 checks the same-prior oracle; P5A L-07 is its Gaussian limit.
+  - *Why:* reuse of one roster lowers the cost of conditioning every draw. Carrying delay at the particle level
+    preserves its covariance with switching value. *Rejected:* nested refits (multiply particle cost), Gaussian
+    approximation at action kinks, a second §26 engine, a §20 back-edge, and a constant delay cost (state loss varies).
 
 - **What the agent sees.** Envelope fields `realization_set`, `spec_hash`, `evidence_cut`, `calibration_flag`,
```

### C15

**Keep empirical holdout and family tests prospective**

The one-sided bounds need a real decision procedure. Selecting the best candidate on the test panel then using its unadjusted NULL-01 lower bound inflates qualification. Holm applies to candidates after combining each candidate's four required comparisons through an intersection-union test. A field design effect is a planning assumption, not an exact model for the clustered binary coverage rates. At 38 counties × 10 observations, splitting wet and dry can yield an unbalanced per-epoch cluster design. Distinct missing covariates and no-fit draws must be visible on the frozen roster. DERIVATION (`r4_p3a_derivations.py`): independence-model union lower bound 0.979697, 380/1.9 = 200 pooled, and exact CONTrAST probability rows below. Daymet's stated leap-year convention is confirmed. The current bead's PET value has no temperature fixture; with 20/35 °C and Ra=16.56589 mm/day the result is 6.68477 mm/day. [ORNL Daymet calendar](https://daymet.ornl.gov/overview)

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -992,10 +992,10 @@
 - **GATE-GROW-HOLDOUT-01** (Reconciliation (real data); M1 [month 6]). Time-split FIA, planted loblolly
   (`STDORGCD = 1`, `FORTYPCD = 161`), multi-state Gulf South (TX, LA, MS, AL), pinned `POP_EVAL` snapshot. The
-  training cut holds only evaluations published by its as-of date (per-state lags: P2 §10.4). Strata: two weather
-  epochs on the Daymet water-balance index below, frozen before any holdout is read. PASS if pooled 80% coverage
-  (n_eff ≥ 200) is in [0.72, 0.88] and each epoch (n_eff ≥ 100) is in [0.70, 0.90]. *Arithmetic:* Pooled: P(in band |
-  0.80) = 0.996, | 0.65 = 0.021, | 0.95 < 0.001. Per epoch at n_eff = 100: P(in band | 0.80) = 0.992, | 0.65 = 0.173.
-  Union bound: P(PASS | 0.80) ≥ 0.979; P(PASS | 0.65) ≤ 0.021. n_eff = 200 needs ≈ 380 pairs in ≥ 38 counties at 10
-  per county and ICC 0.1 [U] (X-B2-4).
+  training cut holds only evaluations published by its as-of date (§10.4 and §14.1 lineage exclusion). Freeze the
+  forecast horizon, eligibility and Daymet epochs before settlement. Require pooled 80% coverage in [.72,.88]
+  at n_eff≥200 and each epoch in [.70,.90] at n_eff≥100; report unresolved roster separately, no PASS if masked or
+  missing results could change the disposition. For each population use n_eff=n²/[n+.1·Σ_c n_c(n_c−1)]
+  (ICC .1 Assumed pending pilot). Balanced 38×10 gives 200 pooled (DERIVATION). Binomial power is illustrative:
+  idealized pooled/pass at .80 is .996 and epoch .992, joint ≥.979 by union bound; this does not model county dependence.
 - **GATE-GROW-FIAEST-01** (Parity (real data); M1 [month 5]). TX, LA, MS, AL × {timberland area; planted-loblolly
   growth, mortality, removals}: within 0.1% of EVALIDator [U: lab lane] on totals, 1% on SEs. Planted: a pair in two
@@ -1004,5 +1004,5 @@
 - **GATE-GROW-SKILL-01** (Reconciliation (real data) plus planted known answers; M1 [month 6]). See below.
   *Arithmetic:* See below.
-- **GATE-GROW-NULL-01** (Reconciliation (real data); M1 [month 6]). Best candidate against the null on held-out
+- **GATE-GROW-NULL-01** (Reconciliation; M1). Freeze one candidate on training before the held-out
   planted panels, C ≥ 30 county clusters, σ from a pilot on pre-2015 panels: PASS if mean − 1.645·σ/√C > 10% MAE
   reduction; KILL if mean + 1.645·σ/√C < 10%; otherwise LIMBO. *Arithmetic:* See below.
@@ -1028,9 +1028,7 @@
   contrasts × 4 dominant mechanisms: accretion, mortality, response, climate) × 5 types. Statistic: stratum-weighted
   certified-sign share. PASS ≥ 0.88, KILL < 0.75. A stratum below 3/5 is named, and its decisions render Indeterminate
-  whatever the pooled result. *Arithmetic:* Beta-binomial over strata (20,000 trials, seed 20261128; DERIVATION).
-  Within-stratum ICC ρ = 0 / 0.1 / 0.3: P(PASS | 0.90) = 0.80 / 0.76 / 0.72; P(PASS | 0.80) = 0.025 / 0.046 / 0.091;
-  P(KILL | 0.70) = 0.84 / 0.79 / 0.745. ρ comes from a pilot, and the thresholds are restated before first run if ρ >
-  0.3.
-
+  whatever the pooled result. *Arithmetic:* Exact convolution of 20 independent beta-binomial size-five strata
+  (binomial at ρ=0). For ρ = 0/.1/.3, P(PASS at .90)=.802/.769/.731; at .80=.025/.049/.097.
+  P(KILL at .70)=.837/.794/.740 (DERIVATION). Pilot ρ before thresholds are frozen; above .3 re-size before testing.
 - **GATE-GROW-HOLDOUT-01 weather epochs.** Daymet V4 R1 is in MVC-0 (T1,
   1 km, 1980–2024; P5B §33.8 and App. E.3), so the index needs no new source.
@@ -1040,7 +1038,7 @@
     `tmax` and `tmin`. Ra = 0.408·(1440/π)·0.0820·d_r·(ω_s sin φ sin δ + cos φ cos δ sin ω_s) mm/day at latitude
     φ and day J, with d_r = 1 + 0.033 cos(2πJ/365), δ = 0.409 sin(2πJ/365 − 1.39), ω_s = arccos(−tan φ tan δ).
-    Sums follow Daymet's 365-day years (31 December dropped in leap years [verify]). Both are aggregated over
-    the county's Daymet cells (county-safe support, INV-GROW-8).
-  - **Where it is computed.** `fforest-ingest::compile` computes D into the `FiaPairCorpus`; `fit` only reads it.
+    Sums follow Daymet's 365-day years (omit Dec 31 in leap years). Area-weight county cell intersections.
+    KAT: 31°N, day 196, Tmin 20°C, Tmax 35°C → Ra 16.56589, PET 6.68477 mm/day (DERIVATION).
+  - **Where computed.** Ingest writes the county index into FiaPairCorpus; fit reads it.
   - **Breakpoint.** The median of D over the frozen panel's pairs, computed from weather and pair dates only,
     before any growth outcome is read. Epoch 1 is below the median (drier); epoch 2 is at or above it. The pair
@@ -1052,9 +1050,9 @@
   1. *Diagnostics, reported and never sufficient.* ESS/N and log Bayes factors per untreated axis after the
      time-split update. Moving weight needs 150–1,139 pairs at a 10% member disagreement (X-B2-5 §2).
-  2. *Preferred-family claim.* For each candidate on an axis (up to three members and their mixture), compute
-     county-cluster paired held-out CRPS and MAE reductions on the frozen, digest-pinned HOLDOUT-01 panel
-     against the NULL-01 null and the best single member with calibrated variance inflation. A claim issues only
-     if every one-sided 95% lower bound, Holm-corrected across candidates, exceeds 0, which caps the
-     family-wise false-claim rate at 0.05 when no candidate beats a comparator.
+  2. *Preferred-family claim.* Compute paired reductions in county-cluster CRPS and MAE against the frozen
+     null and training-selected, variance-inflated single member. Use equal county weights, one-sided t on county
+     paired reductions with C−1 df. Form each candidate's p as max of its four p values and apply Holm at .05
+     across every registered concluding candidate/axis. Issue preference only for a passing candidate;
+     require both metrics against both comparators.
   3. *Planted cases, run before the real-data run.*
      - (a) Three members with relative 5-year growth biases of +15%, +20% and −25% and equal predictive
```

### C16

**Bind the policy, scenarios and objective to the checker**

An independently optimal feasible choice stays optimal even when a row is tight. Conversely, best-in-each-draw ranking is an anticipative optimization unless the whole chosen column is one executable contingent policy. Pointwise dominance yields max-regret optimality relative to any fixed benchmark, with zero regret only where the benchmark is equaled. The checker must key visible history, including prior actions and availability, rather than grouping by a future ScenarioIndex. Restore cash-target and proof scopes; a projected delta from a dual is a valid upper bound only for a pure RHS shift on the frozen matrix.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -1478,17 +1478,13 @@
 ### 16.3 Decisions
 
-- **ADR-SCHED-01: Certified default first.** Rank each unit independently: its best lawful column at fixed prices in
-  the declared currency. Then run the shared-row checker over the combined plan. If every shared row holds, the plan
-  is jointly optimal at those prices: the joint problem is the independent problem plus shared rows, and adding
-  constraints cannot raise a maximum. That needs an objective summed over units: the expectation over r is one, but
-  max regret and CVaR are not, so under them the certificate is void unless one column is best for its unit in every
-  scenario (regret 0). The certificate records `SeparabilityCertificate` (G-SEP-1). If any row binds or fails,
-  escalate to the exact small model or decomposed search. The certificate is void when prices respond (C′ worlds) or
-  when one unit's column depends on another's state. *Why:* it is exact, cheap and often sufficient at wedge scale
-  (X3:149). When a shared row binds, the checker names it, so escalation is targeted. *Rejected:* independent ranking
-  as a universal scheduler (H-B4-A), wrong once a row binds; a joint twin with an endogenous market (H-B4-C), not
-  calibratable, so its responses enter only as C′ world conditions.
-- **ADR-SCHED-02: Model I with hard legal rows.** One full-horizon column per unit, `Σ_k x[s,k] = 1`, with the
-  hold column always present.
+- **ADR-SCHED-01: Certified default first.** Rank each unit's lawful contingent columns independently at fixed
+  prices. An every-draw feasible combination attains the uncoupled upper bound for an additive expectation even
+  with tight rows. For regret or CVaR use the shortcut only with pointwise dominance and a fixed benchmark.
+  Escalate on violation, responsive prices or cross-unit state (153 if a separability certificate was requested).
+  *Why:* maximizing the larger uncoupled feasible set supplies the upper bound cheaply at wedge scale
+  (X3:149). A failing row locates the coupling for repair. *Rejected:* universal independent ranking, which
+  can violate a shared row; an endogenous live-market twin, whose feedback lacks calibration (H-B4-C).
+- **ADR-SCHED-02: Model I with hard legal rows.** Select one full-horizon contingent policy column per unit,
+  Σ_k x[s,k]=1, before draws; a legal hold/defer candidate is included where one exists.
   - Pairwise exclusion `h[s,t] + h[u,k] ≤ 1` applies only where the rule edition declares pairwise overlap.
   - Maximum opening area is checked on connected open components. They include pre-horizon `OpeningRecord`s,
@@ -1551,11 +1547,12 @@
 // or §26 type: §20 prices the objective, §26 maps CardTier to ScheduleTier (regime < schedule < value).
 pub struct ScheduleProblem { pub landbase: LandbaseId, pub cut: EvidenceCutId, pub set: RealizationSetId,
-    pub columns: Vec<(UnitId, Vec<UnitColumnRef>)>,  // hold/defer always present (INV-REG-3)
-    pub rows: Vec<SharedRow>, pub editions: Vec<RuleEditionId>, pub scenarios: ScenarioFamilyRef,
+    pub horizon: Interval<ForestTime>, pub columns: Vec<(UnitId, Vec<UnitColumnRef>)>,
+    pub rows: Vec<(RowId, SharedRow)>, pub editions: Vec<RuleEditionId>, pub scenarios: ScenarioFamilyRef,
     pub objective: ObjectiveSpec, pub tier: ScheduleTier }
-pub enum ScheduleTier { QuoteHorizon { until: ForestTime } /* priced on quotes */, Strategic /* on scenarios */ }
-pub struct ObjectiveSpec { pub coef: Vec<(UnitColumnRef, Vec<Money>)> /* by r */, pub rule: ObjectiveRule,
-                           pub basis: Digest32 /* §20 deck, carry, continuation */ }
-pub enum ObjectiveRule { ExpectedOverR, MaxRegret, Cvar { alpha: Ratio } }   // only ExpectedOverR is separable
+pub enum ScheduleTier { QuoteHorizon { until: ForestTime }, Strategic }
+pub struct ObjectiveSpec { pub coef: Vec<(UnitColumnRef, Vec<Money>)> /* keyed by r */,
+    pub rule: ObjectiveRule, pub basis: Digest32, pub benchmark_by_r: Option<Vec<Money>> }
+pub enum ObjectiveRule { ExpectedOverR, MaxRegret, Cvar { alpha: Ratio } }
+// MaxRegret minimizes max_r(benchmark[r]−value[r]); CVaR uses the registered law and signed loss (§21).
 pub enum SharedRow { GreenUpPair { a: UnitId, b: UnitId, window_y: u16, edition: RuleEditionId },
     MaxOpening { limit: Qty, window_y: u16, edition: RuleEditionId },   // checked on connected components
@@ -1566,6 +1563,6 @@
     pub rule: ObjectiveRule, pub dominance: bool, pub void_if: Vec<VoidCondition> }
 pub enum VoidCondition { ResponsiveMarket, CrossUnitState, NonSeparableObjective }
-pub struct UnitColumn { pub unit: UnitId, pub regime: RegimeId, pub stands: Vec<RegimeColumnRef>,
-                        pub openings: Vec<OpeningEvent> }   // INV-SCHED-9
+pub struct UnitColumn { pub unit: UnitId, pub regime: RegimeId, pub policy: PolicyDigest,
+    pub draws: Vec<(RealizationIdx, Vec<RegimeColumnRef>)>, pub openings: Vec<(RealizationIdx, OpeningEvent)> }
 pub struct PlanCertificate { pub policy: PolicyDigest, pub problem: Digest32, pub landbase: LandbaseId,
     pub belief: Digest32, pub editions: Vec<RuleEditionId>, pub quotes: Option<Digest32>,
@@ -1575,5 +1572,5 @@
     pub forecast_error: ClaimRef, pub calibration: CalibrationFlag, pub omissions: Vec<Omission>,
     pub recourse: Vec<RecourseRef>, pub refusals: Vec<RefusalRef>, pub supersedes: Option<Digest32>,
-    pub shadow: Vec<(RowId, Money)> }   // bound's dual on binding non-legal rows: one more unit adds ≤ y + gap
+    pub shadow: Vec<(RowId, Money)> }   // for a unit RHS shift only: Δ optimum ≤ y + (U−L), same matrix and scope.
 pub enum BoundReceipt { Verified { u: Money, method: BoundMethod, scope: BoundScope },
                         Absent { reason: BoundAbsent } }
@@ -1593,5 +1590,6 @@
 pub struct SolverReceipt { pub backend: Backend, pub pin: PinRef, pub status: SolverStatus, pub nodes: u64,
                            pub wall_ms: u64, pub peak_bytes: u64 }
-pub struct RowCheckReceipt { pub plan: PolicyDigest, pub rows: u32, pub violated: Vec<RowId>, pub checker: Digest32 }
+pub struct RowCheckReceipt { pub plan: PolicyDigest, pub problem: Digest32, pub rows: u32,
+    pub violated: Vec<(RowId, RealizationIdx, ForestTime)>, pub checker: Digest32 }
 // Sustained yield (§25.3): the largest even flow h with a checked plan (harvest ≥ h every year and draw, ending
 // inventory ≥ opening, every legal row); hi = verified bound on max h, lo = best of 20 bisection probes on [0, hi].
@@ -1615,17 +1613,15 @@
 - **INV-SCHED-4 Unknown blocks.** INV-LB-7 holds for every row that reads
   topology, opening history or terrain.
-- **INV-SCHED-5 Nonanticipativity.** Decisions are equal across histories indistinguishable at decision time.
-  The checker groups the draws at each decision time t by the digest of the observations visible at t
-  (ADR-REG-01; ScenarioIndex keys up to t). Each group must carry one action per unit; otherwise it is 154.
-- **INV-SCHED-6 One index.** Scenario evaluation joins growth, prices and hazards on the shared realization
-  index (ADR-GROW-03; §21).
-- **INV-SCHED-7 Separability voids.** The separability certificate is never emitted in C′ worlds, under
-  cross-unit state dependence, or under `MaxRegret` or `Cvar` without scenario dominance. "Jointly optimal"
-  (G-SEP-1, §17.10) therefore needs a passing every-draw checker receipt (INV-SCHED-8) at stated fixed prices,
-  an `ExpectedOverR` rule or scenario dominance, and no `VoidCondition`.
-- **INV-SCHED-8 Every-draw rows.** Every row but a declared cash target holds in every draw r and scenario;
-  legal on average but not in one draw is 148, naming the draw.
-- **INV-SCHED-9 Unit columns.** A multi-stand `HarvestUnit` has one `UnitColumn` per regime: one harvest date
-  per r, the earliest legal for every member (none: 140), with openings on the unit's area.
+- **INV-SCHED-5 Nonanticipativity.** At each decision time group draws by visible observations, their
+  availability and prior actions. Compare canonical actions including no-op across each group (154). Never group
+  by future observations or hidden scenario identity. Unit columns encode this invariant before combination.
+- **INV-SCHED-6 One index.** Join growth, prices and hazards on (RealizationSetId,r), with frozen mapping (§21).
+- **INV-SCHED-7 Separability.** ADR-SCHED-01 and INV-SCHED-8 give G-SEP-1 (§17.10). Certify only over the
+  frozen available columns and a verified per-unit optimum/dominance witness.
+- **INV-SCHED-8 Every-draw rows.** Apply all hard rows at each draw and relevant time (148 for a breach).
+  Capacity is the sum of unit resource use in the row window and basis; even-flow is harvested quantity in
+  that period within its band. Cash slack must be declared. Unknown inputs use the originating refusal.
+- **INV-SCHED-9 Unit columns.** Synchronize the selected operations at each common lawful window, preserving
+  every final cut and regeneration. If none, refuse 140. Open only the cut footprint, excluding retention.
 - **G-BOUND.** Before render, a certificate with `BoundReceipt::Absent` shows "heuristic, unbounded" with its
   reason, never a gap. A `LagrangianTiles` bound renders as Verified only under §16.8's rule;
@@ -1659,8 +1655,8 @@
   `--problem <p.toml> --method separable|exact|decomposed --time-cap 120s --mem-cap 2GiB` plus §29 async job flags →
   candidate plus draft PlanCertificate.
-- **`fforest schedule check`** (M1). `--plan <policy-digest> --rows all|greenup|opening|capacity` → authority-free
-  row-check receipt; exit 0, or 3 with FFOREST-REF-148.
-- **`fforest schedule certify`** (M1). `--plan <digest>` → PlanCertificate: bound, gap, separability, coverage,
-  omissions.
+- **`fforest schedule check`** (M1). `--plan <policy-digest> --rows all|greenup|opening|capacity` → scoped
+  row receipt; 148 on breached rows.
+- **`fforest schedule certify`** (M1). `--plan <digest>` → PlanCertificate. Require all-row receipt for the
+  same problem, plan and checker digests (155); superseded input gives 151.
 - **`fforest schedule explain`** (M1). `<certificate>` → binding rows, flips, omissions, recourse, refusals.
 - **`fforest schedule diff`** (M2). `<cert-a> <cert-b>` → changed units, rows and objective terms.
@@ -1685,7 +1681,6 @@
     enumeration and with one hand-authored disposition per rule family, taken from the rule text.
   - 60 planted violations, one per instance, each returning FFOREST-REF-148.
-  - 24 separability instances: 12 where the independent plan is jointly optimal, and 12 with a binding green-up
-    or opening row (the spatial twin of GATE-WOOD-02); plus 6 max-regret instances (3 dominant, 3 void) and 6
-    plans legal on average but not in one draw (148).
+  - 24 separability instances: 12 feasible independent winners (include tight-but-feasible), 12 violating green-up
+    or opening (escalate); plus 6 max-regret (3 dominant, 3 void) and 6 legal-on-average draw breaches (148).
   - PASS: 60/60 dispositions, objective within one settlement tick after declared rounding, 60/60 planted violations
     refused, 30/30 separability labels and 6/6 draw refusals correct. At 0/60, the one-sided 95% upper bound on the
```

### C17

**Make the annual transition and ledger tests executable**

The pinned FVS-SN source converts DG to outside-bark increment through BRATIO. The plan's .014 in example is an inside-bark difference, and source mortality scaling is not a complete simulation of arbitrary treatment timing. A displacement can occur when an action hits exactly on a boundary. Explicitly stage state, use one calendar, and verify a failed step leaves the current digest intact. A missing reclassification line in the typed roll-forward obscures mass leaving an age class; C05 adds both fields. Inventory TPA and basal area per acre are intensive. The sum of basal area in ft² is extensive.
[Pinned FVS-SN mortality source](https://github.com/USDAForestService/ForestVegetationSimulator/blob/5315d09e24c56b403341e6ced7c5335d50b5e80f/sn/morts.f) · [Pinned FVS update source](https://github.com/USDAForestService/ForestVegetationSimulator/blob/5315d09e24c56b403341e6ced7c5335d50b5e80f/base/update.f)

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -485,17 +485,14 @@
     yearly the two differ, which ORACLE-01's annual-law check measures.
   - The inside-bark diameter increment is DG_Δt = τ·DG_5 (`sn/morts.f:225, 645`). Small-tree height increment is
-    HTG_Δt = τ·HTG_5 (`sn/regent.f:134`, `SCALE = FNT/REGYR` with REGYR = 5). The DBH update outside
-    `sn/morts.f` (`base/update.f`) was not read [U].
-  - DG_5 and HTG_5 are evaluated on the state at the start of each sub-step, with BA, BAL, SDI and crown ratio
-    recomputed every year.
-  - Ingrowth enters only at 5-year boundaries; FS-1 planted stands carry planting cohorts instead.
-  - Each sub-step returns its own `StepWitness` (INV-GROW-2), so conservation closes every year, not only at
-    period ends.
-  - A member that declares no law refuses sub-period steps (FFOREST-REF-702). A treatment inside a period
-    applies at the next annual boundary and flags `partial-cycle-sensitive` (FVS precedent, `base/ffert.f:106`).
+    HTG_Δt = τ·HTG_5 (`sn/regent.f:134`). Compute DIB=DBH·bark ratio and DG_5=√(DIB²+DDS_5)−DIB;
+    add τ·DG_5/bark ratio to outside-bark DBH (cf. `base/update.f:115`). Recompute BA, BAL, SDI and crown
+    ratio at each sub-step. Ingrowth enters only on declared five-year boundaries; wedge planting uses cohorts.
+  - At a boundary apply already-visible treatments before mortality; interior events wait to the next
+    annual boundary and flag `partial-cycle-sensitive`. Members without the law refuse 702. Stage the update,
+    validate support and StepWitness before swapping the slice; a refusal leaves its digest unchanged.
   - *Why:* density-dependent mortality must see the response, or a release looks as if it never happened. Annual gym
     episodes need a deterministic, conservation-closing law at M1. FVS's own variable-cycle scaling keeps
-    GATE-GROW-ORACLE-01 parity meaningful. *Rejected:* FVS's order; linear DDS scaling, 0.014 in of DBH off FVS after
-    one year at D = 8 in and DG_5 = 1.2 in (ORACLE-01 allows 0.02 in).
+    GATE-GROW-ORACLE-01 parity meaningful. *Rejected:* post-mortality response hides release in that step;
+    linear DDS scaling misses the intended increment (0.014 in DIB at 8 in and DG_5=1.2 in; DERIVATION).
 - **ADR-GROW-08: Biological-capital roll-forward at every commit (IW-03).** Per stand × age class × product class:
   closing = opening + growth − mortality − harvest ± remeasurement or reclassification (E211). Harvest is the realized
@@ -750,10 +747,8 @@
   ln(card/sample density) = β_conv + ε″. A rank-deficient design is 704, naming the row that restores rank.
 
-- **Claim mapping (DESIGN; B2 §6.7).** Volume, TPA, BA, biomass and carbon are Stand × Instant, extensive, and
-  ensemble-valued over the `RealizationSetId`; their evidence class falls from Measured (plot) to Derived
-  (stand), ModelledCalibrated (≤ H_cal) and ModelledUncalibrated (> H_cal). QMD blends as √(Σ tpa·d² / Σ tpa).
-  Site index refuses blending. Board feet are extensive within one log rule only (§8). A regime contrast is no
-  stronger than its weakest input (E022). Ownership totals join on r. FIA plot quantities live on
-  `FuzzedPoint` support and serve population inference only.
+- **Claim mapping (B2 §6.7).** On Stand × Instant, totals of trees, BA, volume and mass are extensive; their
+  per-acre rates are intensive and aggregate by area. QMD uses √(Σ tpa·d² / Σ tpa), site index refuses blending,
+  and board feet combine only within one log rule (§8). Preserved evidence class and calibration follow §7 and
+  G-HCAL. Fertilizer and conversion contrasts inherit their weakest class. FIA support follows INV-GROW-8.
 - **Gym interface (§27).** The actor sees the published family `F_pub` and its own posterior, built from
   synthetic observations at availability time. Sealed truth is one draw from `F_pub ∪ SealedClass`, in which at
@@ -789,6 +784,6 @@
   Confirmation is never ThreadVariant (P2 INV-DET-2). Only if GATE-GROW-COST-01a fails on `det` alone may a
   per-ISA path serve confirmation worlds, recorded with the target triple; never regeneration or known answers.
-- **INV-GROW-2 Conservation witness.** Every step returns a `StepWitness`, with |residual| ≤ 10⁻⁶ relative per
-  product class, or the step is refused.
+- **INV-GROW-2 Conservation.** Per product check exact finite terms and |closing−opening−net flows| divided
+  by the largest absolute stock or flow ≤ 10⁻⁶; all-zero passes only at zero residual. Fail with 701 before commit.
 - **INV-GROW-3 Pairing.** Paired contrasts join on r. Independent sampling of two regimes is refused.
 - **INV-GROW-4 No extrapolation.** A member outside its validity box contributes no draw and the renormalization
```

### C18

**Complete ADR reasons and repair the plan-to-fixture interfaces**

Several ADRs have the right choice and incomplete reasons for individual rejected alternatives. The same sections also leave build-critical entry points implicit. Give hold and triggers distinct conditions, avoid claiming a no-card fallback is an Elicited card, and state what readiness means for an opening, a harvest and the preview. GATE-GROW-VOI-01's recovery clause and BD-228 must distinguish statistical EVSI from net decision return. Design-value evidence stays Assumed until validated.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -76,9 +76,8 @@
   its descendants and leaves every older result replayable. *Rejected:* in-place edits, which break replay of
   everything that names the old digest.
-- **ADR-LB-06: Own minimal GeoTIFF/COG reader by default.** The `tiff` crate may be admitted inside the ingest closure
-  only, and only by an owner decision (OPEN-GEO-TIFF). *Why:* the suite dependency convention holds (MOR_CASE project
-  identity). The reader needs only strips, tiles, DEFLATE/LZW/PackBits, predictors 2/3, GeoKeys and overviews
-  (B1 §6.6), a small surface to own and test. *Rejected:* external pure-Rust geo crates as dependencies (H-B1-D),
-  whose graphs are far larger than this subset.
+- **ADR-LB-06: Own the GeoTIFF/COG subset.** The ingest-only `tiff` crate is OPEN-GEO-TIFF. *Why:* the required
+  strip/tile, DEFLATE/LZW/PackBits, predictor 2/3, GeoKey and overview subset has a bounded test surface
+  (B1 §6.6). Keeping that surface local avoids pulling a general GIS dependency graph into the oracle comparison.
+  *Rejected:* general geo crates, whose additional parsers enlarge the version and parity surface (H-B1-D).
 
 ### 13.4 Types and interfaces (DESIGN)
@@ -467,6 +466,6 @@
   digest-checked `ObservationOperator` spec. *Why:* if the operators differed, a gym could reward a policy for
   exploiting the synthetic sensor (INV-GROW-7). With one spec, a fix to an error model reaches real assimilation and
-  synthetic worlds together. *Rejected:* a separate synthetic sensor, for that reason; an EnSRF analogue in phase A
-  (OPEN-GROW-7), where particle reweighting suffices.
+  together. *Rejected:* separate synthetic sensors can reward gym-only exploits; an EnSRF adds a second
+  updater before the simpler particle method has failed (OPEN-GROW-7).
 - **ADR-GROW-06: Crate home.** Modules of `fforest-growth` as in §14.1. `inventory` splits to `fforest-belief` at M2
   and `cards` to `fforest-cards` at M2. `fit` performs no I/O and reads compiled corpora only. *Why:* main holds at
@@ -1018,8 +1017,8 @@
   *Arithmetic:* Deterministic; 3/3 planted and 10⁴/10⁴ identities required.
 - **GATE-GROW-VOI-01** (Known answer; M2). At fixed n = 4,096: (1) on 100 two-action menus with Gaussian error,
-  `VoiEstimate` lies within 2.576·SE of the exact EVSI of the same particle prior (quadrature over y) in ≥ 97; (2) an
-  exact measurement gives EVPI within 2.576·SE, and one that cannot flip a* gives `DoNotBuy` at EVSI = 0; (3) a
-  measurement with no error model returns 714; (4) over 50 sealed wedge worlds, buying, assimilating and acting gains
-  on truth within 2.576·SE of the mean `evsi` [TARGET]; (5) a max-regret card gives `RuleIgnoresWeights`; (6) a
+  require ≥97/100 within 2.576·SE of same-prior quadrature. (2) At zero lead, exact measurement gives EVPI within
+  2.576·SE; no-flip gives EVSI=0 and DoNotBuy with positive cost. (3) Missing model is 714. (4) On 50 paired sealed worlds, test
+  measurement vs a no-information decision with the same delay; compare gains to mean EVSI using
+  paired SE. (5) Weight-free max-regret gives RuleIgnoresWeights. (6) Use a
   two-action card kinked at the prior mean (prior SD 25%, 5% cruise SE, 1,024 particles) flags ≤ 5% of draws and gives
   no `ParticleDegenerate`. *Arithmetic:* P(≥ 97 | 0.99 coverage) = 0.982; | 0.95 = 0.258; | 0.90 = 0.008 (exact
@@ -1238,13 +1237,12 @@
   trial-calibrated card needs a source, a validity box and a held-out Intensive-Trial stratum (B5 A3). *Why:* FIA
   cannot identify responses (X-B2-7), so a band must come from trials or named experts. A silent zero is a claim, and
-  an agent-set band would let the actor choose the response its policy is scored on. *Rejected:* the FVS-SN plantation
-  dummy as a response (a planted exploit for GATE-GYM-FAM-01 only); agent-proposed Elicited cards; a pooled-mean band,
-  which hides the expert disagreement the hull keeps.
-- **ADR-REG-05: Lawful hold, defer and waste arcs always exist.** Every regime set offered to scheduling includes a
-  lawful hold or defer column, and every harvest action declares a waste policy (cut-to-waste or declared waste for
-  tops). A thinned regime's final yield comes from the kernel after the removals debit the records, never from an
-  undebited fixture yield. *Why:* a missing arc made the FS-1 142,000 t shortfall look like a property of the plan (X3
-  A3). With hold always present, no schedule is infeasible for want of a column. *Rejected:* undebited fixture yields
-  in columns (145), which count a thin's volume twice.
+  an agent-set band can let the agent choose how its policy is scored. *Rejected:* the FVS plantation dummy confounds
+  origin with treatment and stays a planted exploit; agent-proposed Elicited cards bypass named expert
+  accountability; a pooled mean hides the expert disagreement the hull keeps.
+- **ADR-REG-05: Include lawful exit arcs and debit removals.** Offer lawful hold/defer when the rule edition
+  permits them, otherwise the mandatory-action column or its refusal. Every harvest declares waste policy.
+  *Why:* omission of defer and waste caused a planted 142,000 t routing shortfall (X3 A3). Making those choices
+  explicit lets the scheduler distinguish no route from an absent action. *Rejected:* undebited yield (145),
+  which double-counts a thin's volume.
 - **ADR-REG-06: Value algebra stays in §20.** The regime emits unpriced cash events and terminal state; LEV and
   continuation are §20's. Every known answer states whether annual carry is included, and whether a thin is in the
@@ -1290,4 +1288,5 @@
     pub successor: SuccessorTrigger, pub terminal_state: StandSliceRef,    // slab slice + StandMeta digest
     pub validity: ValidityReport, pub legality: LegalityReceipt }
+pub struct OpeningEvent { pub at: ForestTime, pub footprint: FootprintRef, pub kind: OpeningKind }  // §13 atoms
 pub struct CashEvent { pub at: ForestTime, pub item: CashItem, pub qty: Qty }
 pub enum CashItem { Removal { product: ProductClass }, Treatment(TreatmentKind), Measurement(MeasurementId),
@@ -1306,7 +1305,7 @@
 pub struct RegimeGrammar { pub base: RegimeSpec, pub incumbent: RegimeId,
     pub options: Vec<(u8, Vec<Option<(Trigger, Action)>>)> }   // per base step; None drops it; specs = product
-pub struct RegimeSearchReport { pub legal: u32, pub illegal: Vec<(u16, u32)> /* code, count */,
-    pub holdout: RealizationSetId, pub winner: RegimeComparison, pub near_ties: Vec<RegimeId>,
-    pub selection_gap: Money }    // in-sample minus holdout
+pub struct RegimeSearchReport { pub legal: u32, pub illegal: Vec<(u16, u32)>,
+    pub race: RealizationSetId, pub holdout: RealizationSetId, pub incumbent: RegimeId,
+    pub winner: Option<RegimeComparison>, pub near_ties: Vec<RegimeId>, pub selection_gap: Option<Money> }
 ```
 
@@ -1334,5 +1333,5 @@
   draw's state by its source's `ObservationOperator` (Philox key: column, step, epoch), at the source's cadence
   and `max_vintage_d`, and its cost enters as a `CashEvent`; reading the state itself is a free perfect cruise.
-- **INV-REG-3 Lawful exits.** ADR-REG-05's hold or defer column and waste policy are always present (144).
+- **INV-REG-3 Lawful exits.** ADR-REG-05; applicable hold/defer and declared waste policy (144).
 - **INV-REG-4 Debited yield.** Final yields come from the kernel after earlier removals (145).
 - **INV-REG-5 No silent zero.** A treatment with no applicable response card is refused (143).
@@ -1355,6 +1354,6 @@
 - **FFOREST-REF-143** NoResponseCard (exit 3). Treatment lacks a card for the stand type or box → drop the action, or
   draft a quarantined Assertion for a named human to elicit (requires_input: growth maintainer; ADR-REG-04).
-- **FFOREST-REF-144** MissingHoldColumn (exit 3). Regime set without a lawful hold/defer column or a waste policy →
-  add the hold column; declare the waste policy.
+- **FFOREST-REF-144** MissingHoldColumn (exit 3). Lawful outside option omitted or waste policy missing →
+  recompile with the applicable hold/defer or mandatory action; declare waste.
 - **FFOREST-REF-145** UndebitedYield (exit 3). Column yield not produced by the kernel after removals → recompile
   through the kernel.
```

### C19

**Put a useful witness behind each fixture-shaped interface**

Several named bead tests still require invented data or a different object than the plan shows. Keep the narrow M0–M1 primitives explicit. For spatial reads, distinguish a known-empty row from unknown support, and type observed openings by footprint and evidence. For growth, the pack oracle can exhibit both sign disagreement and loss accounting; an age/product transfer needs a corresponding conservation check. Preserve the lock between legality and priced observations by sharing noise on equivalent observations across regimes. Materialize a planted negative-binomial fixture and a safe default for provisional science.

```diff
--- a/R4_P3A.md
+++ b/R4_P3A.md
@@ -126,8 +126,9 @@
     NaturalDisturbance { agent: AgentCode },                        // event evidence (§21)
     LcmsFastLossInferred, LandfireDisturbanceInferred }             // remote-sensed loss; cause not established
-pub struct OpeningRecord { pub unit: UnitRef, pub opened_at: ForestTime, pub kind: OpeningKind,
-                           pub evidence: EvidenceRef }  // pre-horizon openings (stage 8)
-pub struct ExternalOpening { pub id: ExternalOpeningId, pub area: Qty, pub opened_at: ForestTime,
-                             pub kind: OpeningKind }   // no parcel, owner or address field (INV-DATA-2, §33)
+pub struct OpeningRecord { pub unit: UnitRef, pub footprint: FootprintRef, pub opened_at: Known<ForestTime>,
+    pub kind: OpeningKind, pub evidence: EvidenceRef }
+pub struct FootprintRef { pub landbase: LandbaseId, pub atoms: Digest32 }  // sorted (CellId, idx) coverage keys
+pub struct ExternalOpening { pub id: ExternalOpeningId, pub area: Qty,
+    pub opened_at: Known<ForestTime>, pub kind: OpeningKind }             // no neighbour identity (INV-DATA-2)
 pub struct NetworkEdge { pub id: EdgeId, pub from: NodeId, pub to: NodeId, pub length_mm: u64,
                          pub class: RoadClass, pub grade_permille: i16, pub season: SeasonMask }
@@ -137,5 +138,5 @@
                         pub class_mix: Vec<(RoadClass, Qty)>, pub season: SeasonMask,
                         pub provenance: ProvenanceRef }  // compiled here; consumed by §17 (same fields)
-pub struct HarvestUnit { pub id: UnitId /* u32 */, pub stands: Vec<StandId>, pub area: ClaimRef /* area_gis */ }
+pub struct HarvestUnit { pub id: UnitId, pub stands: Vec<StandId>, pub area: ClaimRef /* area_gis */ }
 pub struct LandbaseAmendment { pub base: LandbaseId, pub ops: Vec<AmendOp>, pub result: LandbaseId }
 pub enum AmendOp { SplitStand { stand: StandId, by: SourceRef }, MergeStands(Vec<StandId>),
@@ -183,6 +184,6 @@
      (`S_USA.EcomapSubsections`; T1, MVC-0; P5B App. E.2, §33.8) through a checked crosswalk to FVS-SN's code
      (`sn/dgf.f:1039-1112`; OPEN-LB-6), `unknown` where no subsection is admitted or the crosswalk has no row.
-  9. Attach market nodes (from §19's mill universe) and compile route claims over the network plus declared
-     off-property route classes: Dijkstra on `length_mm` per `SeasonMask`, ties to the lower edge-id sequence.
+  9. Attach §19 market nodes. For each season run shortest path by positive length_mm on eligible edges,
+     comparing full edge-id sequences on ties. Closed or unattached routes stay unavailable.
   10. Seal: digest, manifest and receipts; INV-LB-1 checked; artifact immutable.
 - **Site inputs (DESIGN).**
@@ -512,5 +513,5 @@
   (0.5499 at a 20:1 Bayes factor). With three biased members of equal predictive variance, weight concentrates while
   every member loses to the null (`by_cod.md` §2). Only held-out skill against the null measures preference.
-  *Rejected:* an ESS/N ≤ 0.5 gate, which can never pass with two members.
+  *Rejected:* ESS/N≤.5 is unreachable with two strictly positive normalized weights.
 - **ADR-GROW-10: Register before resolve, against pinned snapshots.** Forecasts for FIA plots due for remeasurement
   are registered before the panel is published and resolved against a hashed FIADB snapshot of the first publication
@@ -717,7 +718,8 @@
 - **Climate.** FS-1: stationary against a 3-PG-lite modifier (ProcessPhysiology). FS-2: same.
 
-- **3-PG-lite (clean room; forms after Landsberg and Waring 1997 [U]).** DDS multiplier m = f_T·f_θ / (f_T·f_θ
-  at the calibration climate), f_T = ((T − T_min)/(T_opt − T_min))·((T_max − T)/(T_max − T_opt))^((T_max −
-  T_opt)/(T_opt − T_min)), f_θ = 1/(1 + ((1 − r_θ)/c_θ)^n_θ), r_θ relative soil water; stationary climate: m = 1.
+- **3-PG-lite (clean room; Landsberg–Waring lineage [U]).** Normalized DDS multiplier m=(f_T·f_θ)/(f_T·f_θ)_fit,
+  f_T=((T−T_min)/(T_opt−T_min))·((T_max−T)/(T_max−T_opt))^((T_max−T_opt)/(T_opt−T_min)), zero outside the
+  temperature range. f_θ=1/[1+((1−r_θ)/c_θ)^n_θ], r_θ in [0,1]. With invalid fit denominator refuse 700;
+  until the calibration parameters are sourced use only stationary m=1 or an Assumed Sim contrast (OPEN-GROW-3).
 
 - **Observation operators and assimilation (DESIGN; B2 §6.6).** Measurements are plan actions with costs, and
@@ -744,5 +746,6 @@
 
 - **Likelihoods** (`simulate` and `log_lik` share parameters, INV-GROW-7). Cruise counts per species × 1-in class
-  k: negative binomial, mean TPA_k·b_k/F at a BAF-F prism point (b_k: BA per tree) or TPA_k·a on an a-acre plot.
+  k: negative binomial, mean TPA_k·b_k/F at a prism point or TPA_k·a on an a-acre plot. DESIGNED KAT: mean 2, dispersion shape 4 yields variance 3;
+  store shape and DBH/height error parameters in the operator spec.
   Tallied DBH: dbh·(1 + β_d) + N(0, σ_d²), β_d the world's cruiser bias; heights lognormal. Scale tons:
   N(volume × green density × (1 + β_mc), σ_t²). Reconciliation per lot, with β_c and β_conv the log biases of cruise
@@ -1005,5 +1008,5 @@
   *Arithmetic:* See below.
 - **GATE-GROW-NULL-01** (Reconciliation (real data); M1 [month 6]). Best candidate against the null on held-out
-  planted panels, C ≥ 30 county clusters, σ from a pilot on pre-2015 panels: PASS if mean − 1.645·σ/√C > 10% MAE
+  planted comparison, C≥30 county clusters, σ from pre-2015 pilot; PASS if mean−1.645·σ/√C >10% MAE
   reduction; KILL if mean + 1.645·σ/√C < 10%; otherwise LIMBO. *Arithmetic:* See below.
 - **GATE-GROW-RECON-01** (Known answer (sealed worlds); M1 [month 6]). Three probes. (1) Recover a planted +8% cruise
@@ -1331,7 +1334,7 @@
   A trigger on truth or on an unobserved quantity is refused; in the gym it counts as a sealed-truth access
   attempt (§27).
-- **INV-REG-8 Simulated observations.** In compile, an `Observed` trigger reads an observation simulated from the
-  draw's state by its source's `ObservationOperator` (Philox key: column, step, epoch), at the source's cadence
-  and `max_vintage_d`, and its cost enters as a `CashEvent`; reading the state itself is a free perfect cruise.
+- **INV-REG-8 Simulated observations.** Pay once per admitted sample. Key simulator error by realization-set, r,
+  stand, measurement, cadence epoch and sample index, shared across policies; states may differ after actions.
+  Use the latest available observation within max_vintage_d or defer; a missing operator or truth read is 142.
 - **INV-REG-3 Lawful exits.** ADR-REG-05's hold or defer column and waste policy are always present (144).
 - **INV-REG-4 Debited yield.** Final yields come from the kernel after earlier removals (145).
@@ -1560,6 +1563,7 @@
 pub enum SharedRow { GreenUpPair { a: UnitId, b: UnitId, window_y: u16, edition: RuleEditionId },
     MaxOpening { limit: Qty, window_y: u16, edition: RuleEditionId },   // checked on connected components
-    Capacity { resource: ResourceId, season: SeasonMask, limit: Qty },  // harvest, crew, road, gate
-    EvenFlow { product: ProductClass, band: Interval }, Budget { line: BudgetLineId, limit: Money },
+    Capacity { resource: ResourceId, window: Interval<ForestTime>, season: SeasonMask, limit: Qty },
+    EvenFlow { product: ProductClass, window: Interval<ForestTime>, band: Interval },
+    Budget { line: BudgetLineId, window: Interval<ForestTime>, limit: Money },
     Authorized { limit: LimitRef } /* §28 */ }
 pub struct SeparabilityCertificate { pub rows_checked: u32, pub binding: Vec<RowId>, pub prices: PriceBasis,
```

## Independent arithmetic and source checks

DERIVATION throughout this table means `python3 -I $BUILD_SSD/tmp/forestry-r4-cod-p3a/r4_p3a_derivations.py`. It takes the input values from the plan or the named source fixture, parses the pinned SNT01 summary directly, and uses exact fractions, exact binomial sums, beta-binomial convolution or an expressly identified simulation. It did not import or execute the R3 integration script. Gate thresholds chosen as DESIGN or TARGET are inputs to the arithmetic. They do not become empirical facts when the arithmetic closes.

| Area | Independent result and disposition |
|---|---|
| §13 area, memory and topology | 100k ac = 404.686 km²; 449,650.714 / 4,046,856.422 equivalent 30 m / 10 m cells. For 25k, 100k and 10.4M ac, 30 m coverage is 10.34–15.51 MB, 41.37–62.05 MB, 4.302–6.453 GB, all ×9 at 10 m. The 40 B atom assumption yields 21.58 MB at 1.2 atoms/cell and the 1,024×1,024 tile holds 9,437,184,000,000 cm². These figures are area equivalents, with real row counts driven by boundary and source support. A square has perimeter²/area 16. Equal 355°/5° inputs cancel their sine terms. Scanline replay independently yields stand p95 1.74564%/.32478% and SMZ p95 11.41732%/1.37795% at 30/10 m. Gate tolerances remain input targets. |
| §14 source controls | Pinned SNT01 control/run 1 gives 4,450/5,762 cubic ft and 22,900/19,912 board ft per acre as recorded by the oracle, +29.48%/−13.05%. Accretion 6,200/5,115 and mortality 3,115/715 give first-order k*=.452083, inverse 2.21198. Run 2 gives +7.48%/+6.57%, so the result depends on prescription. The summary's board-foot column has no declared log rule. Synthetic C-kernel timing, actual SN annual parity and audited R8 equivalence need their separate runtime records. |
| §14 storage, dependence and support | 27 B payload across nine columns plus offsets; one truth arm payload 13.5 MB, a 64-draw FS-1 ensemble 0.805/6.437 GiB at R_s=1/8 (0.954/7.629 GiB at 32 B), and FS-3 16.093/128.746 GiB (19.073/152.588 GiB at 32 B). FS-1 separate vectors allocate 1.44M payload buffers at R_s=1. Common-mode variance share .999052 at SD .05 versus .077/√2,500. ESS/N at 20:1 is 441/802=.549875. The 150–1,139 pair planning range mixes iid CV=.5 through clustered CV=1 with design effect 1.9. At 8 in DIB with DG₅=1.2 in the linear-DDS annual increment exceeds the intended one by 0.013969 in DIB. BA/PBAL factors and paired validity are C07. |
| §14 growth performance | Each FS-1 30/43 y truth arm uses 1.50/2.15 core-s for stepping, likewise for bucking at the planning rate. 800×3=2,400 core-s, 66.667 s ideal at 36 cores and .555556 required efficiency for 120 s. Physical-only actor rollout and stand cost replicate as C06. The raw estimate does not include assimilation or optimizer work. §14.4 continuation home and i=1 arms/table/detector totals are in C06. |
| §14 FIA population, intervals and Holdout | Under the synthetic 7.1-year example DIB 8→10 gives 25.3521 in²/5 y and p₁=.10 gives 0.473284 survival. C01 specifies the mixed-plot and zero-roster arithmetic. Under an idealized independent model at n=200, pooled pass at p=.80/.65/.95 is .996482/.021306/.000072; at n=100 each epoch .991607/.173019/.028188. Clustered real multiplicity and missingness need the frozen roster and actual receipts. The public oracle was source-checked, with no live 16/16 claim. |
| §14 screening rates | RECOVER-01 P(≥90/100) = .994120/.099447/.005696 at per-replicate p=.9545/.85/.80, and .724861/.003377 if independent 2/5 coordinates individually pass at .9545. Correlated coordinates require the joint ellipsoid with nonsingular estimated covariance, not the coordinate power illustration. SBC α family ≤.01 with 10 valid rank tests. GROW-NULL-01 the eight pass rates and two kill rates agree to shown rounding. SKILL-01 false-claim simulation target P(≤9/100 given .05) = .971812. RECON-01 .961231/.856075 at 40/20 from iid 7.7% and 5% SDs, 40/89.2857=.448 y at the stated harvest rate. These are planning calculations. |
| §14 contrasts and VOI | Exact independent beta-binomial strata probabilities are C15. VOI .981626/.257839/.007836 under ideal fixed coverage .99/.95/.90; five marginal 1% looks give the nominal .05 union ceiling under their stated approximation. The previous 8.3% and 1.5% ESS rates depend on particle and simulator details left open by the draft, and the single-matrix time omits a second valuation basis, addressed in C14. GATE-GROW-VOI-01 remains a planned gate. |
| §15 LEV, search and legal | The original fixture arithmetic holds to cent precision. Exact underlying values are +333.533625/−366.466375 and +436.852297/−263.147703 $/ac, age-29 flips 2,274.176681 and 2,279.342615, age-28 tie 2,451.703863. Margins 1.661250 and 2.859587, alternate-table .067110. Thinning subtotal C11. The 200-repeat holdout reimplementation returns .423003 $/ac SE and 188/200 all-near-tie, using its own fixture generator and Holm tests. Original percentages with insufficient generator detail remain single-run illustrations. Zero misdispositions over 60 curated tests gives the numerical .048703 bound only under iid Bernoulli sampling. |
| §16 LP, PV and certification | Enumerated triangle 100 and LP 150, or 100 with clique; four mutually exclusive alternative-time choices give exact 105 and LP 172.5 by feasible half-vector and sum of a dual whose values are (25,50,25,37.5,17.5,17.5). Excesses 50% and 64.2857%. Second-harvest count 70; §16's dense sizes 3,025/8,830/16,570 and 805/2,200/4,060 reproduce the stated GiB and FLOP approximations. FS-1 B4 gross cash arithmetic gives $73,048,062.32 operating PV, with 9.0389%/21.0464% in first 2/5 years. Wedge 42.9–107.1k t/yr includes the fixture's additional thin and is theoretical steady-state; without thin 35.7–89.3k. The 33.868% bound for 1/12 also requires iid Bernoulli sampling. Yield and adjacency counterexamples are C02–C04. |

The geometry costs are arithmetic on assumed row density. The independent scanline check uses the B1 seed and geometry dimensions. The overlap known answer exercises a different contract. The proposed V_cont grid binds the owner-supplied numeric knots and stock/price bounds before running the benchmark. Gate timing and dimension limits are design settings, with current execution pending.

## Verification

The working parts pass `gen_registers.py` and `assemble_plan.py --check` with zero reported problems. On the scratch assembled proposal, after the C10 register handoff, the register check reports zero problems and the cross-reference check reports zero P3A findings. One pre-existing P3C finding remains in both assembled inputs, the uncited KILL-CARB-RENDER. The arithmetic and proposal receipts are available alongside the independent scripts.

## Full sweep

ADRs checked 32/32; beads checked 102/102.

ADR census by owning section: LB-01…06 (6), GROW-01…13 (13), REG-01…07 (7), SCHED-01…06 (6). The following lacked a specific reason, had a partial *Why*, or based a rejection on a false premise. Proposed text in each linked change preserves the existing decision rationale where it still applies.

| ADR | Gap and replacement reasoning |
|---|---|
| ADR-LB-06 | The current dependency convention is cited without its design reason. The strip/tile and codec subset is small enough to test directly, and keeping it local keeps a general GIS dependency graph out of the oracle comparison. [C18](#c18) |
| ADR-GROW-05 | “For that reason” leaves the sensor alternative without its own one-line reason. Separate sensors can reward policies for exploiting discrepancies exclusive to the gym. [C18](#c18) |
| ADR-GROW-07 | “FVS's order” gives no separate reason. Post-mortality response prevents that step's mortality calculation from seeing a release. [C17](#c17) |
| ADR-GROW-09 | The rejected cutoff rationale needs its strictly positive finite-weight condition. With a zero weight ESS/N can equal .5. Concentration still gives no skill guarantee. [C19](#c19) |
| ADR-REG-04 | “Agent-proposed Elicited cards” is a label. Allowing one would bypass a named expert and make its scoring response actor-selected. The plantation dummy additionally confounds origin with response. [C18](#c18) |
| ADR-REG-05 | The rationale presumes a lawful hold in all states. A pending regeneration duty can require a mandatory action. Explicit lawful exits distinguish omitted actions from structural routing infeasibility. [C18](#c18) |
| ADR-REG-07 | The rejection of in-sample reporting invokes an effect without locking the winner. Selection on noisy race estimates biases the reported gain; offer an independently evaluated fixed winner and near ties. [C12](#c12) |
| ADR-SCHED-01 | “Wrong once a row binds” is false for a tight feasible independent maximum. Independent ranking can violate a shared row, and a feasible uncoupled maximum proves optimality on the frozen slate. [C16](#c16) |
| ADR-SCHED-02 | The rejection treats pairwise-only as a relaxation-quality issue. A pairwise-only formulation misses connected sets that exceed the area cap although each pair is lawful. [C03](#c03) |

Bead denominator uses both title and `done_when`, inclusive ranges where they intersect §13–§16, and excludes dependency edges. The following rows need action. Beads with neighboring owners cite the local evidence while taking their text refresh in that owner's part.

| Bead(s) | Gap and concrete close criterion |
|---|---|
| BD-120–122, 127, 132, 137–138 | Define S0 ids, FootprintRef, wire root and Load read contract. BD-127's ConvergenceTable is the manifest vector and VerifiedClearcut is the OpeningKind variant. Use `Producer::FforestGeo`, not a standalone type, in BD-137. For read conformance require known-empty and unknown outputs, and check a named atom row's 40 bytes, invalid order/seal via 130 and the C09 overlap union. In BD-138 report cells/fixtures whose slope rules and routing attach, then test geometry against independent goldens. [C05](#c05), [C09](#c09), [C19](#c19) |
| BD-123–124, 126, 136, 143 | Pin missing topology → 136 and missing sparse data → 138, and assert §13.7 recovery. BD-124 120/252 remain mutually exclusive. For BD-126 choose DEM subgrid per edition, area-weight order statistics (cumulative weight first reaching target) and freeze weighted slope plus nearest corresponding aspect. BD-136/143 require EPSG:1188 forward and inverse, with 4 m declared accuracy and distinct parity tolerance, or 132 on unsupported transforms. [C08](#c08), [C10](#c10) |
| BD-128, 193 | Same artifact routes must expose distance basis, ready/season semantics and statutory area treatment. §17.6 owns haul conversion, normalized leg rates and the economy radius. Use a planted two-path tie with lower edge-id sequence eligible only in dry season; closed path produces no route, off-property default keeps no travel-time claim. BD-193 should cite the §17.6 named hand inputs rather than E230 alone. |
| BD-130, 134–135, 140–141, 149 | Specify oracle input schema preimage and its malformed result 553; pin exact expected decoder window values per codec, valid polygons with holes, and malformed signatures in §13.4/GEO-01. For BD-140 retain old digest, ordered operations and replay equality; BD-141 name the verb/filter arguments and 136 command round trip. BD-149 closes on a pinned M0 artifact and named load and consuming-kernel outcomes, not all tests green. |
| BD-139, 142, 144–145 | Normalize “M1, grace to month 9” in BD titles and lead schedule. BD-142 now routes all four gates to KILL-GEO-1. Match §13.8 to it. Include same-layer overlap under the atom union and checks 130 for a planted leak. BD-144 uses shared transform/source vintages (not identical producer digests). BD-145 should publish analytic slope/aspect, boundary distance and seeded pair generator, plus known counts. |
| BD-150–152, 155, 159–161, 334 | Core S0 ids and digest preimages, GrowthValidity and partial-cycle law require C05/C07/C17. BD-159 should assert the same roster id from a byte-identical input, and a changed roster or member contract changes it. BD-160 correct L-05→L-06. BD-161 use `StandMeta.site` via `StandView`, with the C19 negative-binomial known moment and identical operator digest both ways. Publish the ResponseForm and log-rule manifest versions. |
| BD-153–156 | Parity oracle and lift need independent pin and complete growth input vectors. Keep base code paths for small trees, bark, crown and height as source lineage, plus the translated algorithms or pinned Golden observations in §14.3 (including dbh/height in inches/feet, well-formed input envelope, tiny tree and no-return statuses). C07/C17 pin annual scaling and release tests. BD-156's M0 month-3 close can hold the gate record; §14.8's month-2 date is a probe target, or align the date if it is a deadline. |
| BD-157, 178, 256 | Cite §14.4's grids, gate-side methodology and detector/coupled cost lines with table cache/miss evidence. BD-157 use the W_request inequality, plus measured per-table terms. BD-178 reports stepping-only cost and records any additional assimilation or bucking separately. BD-256 now labels the Normal planning vs PairedT runs; label 13.56 as arms-only and cite the full request formula for admission. [C06](#c06) |
| BD-158, 166–167, 169, 173, 179, 331 | Freeze query/snapshot ids by EVALID type, do not fit from published GRM. Use C01's individual and roster known answers, C15's temperature KAT and cluster denominator. BD-166's 4.996 mm/day lacks temperature inputs. BD-167 separate fitting diagnostics from the parity gate, which is evidence for the estimator only. BD-169 preserve removals as censoring, report nonpositive DDS, freeze held-out plot lineage. BD-179 route a checked PLOT.ECOSUBCD schema/version or an explicit unknown (125 from P2 only if its predicate applies; the model refusal is 700). BD-331 must count pinned deduplicated pairs and county clusters under the same eligibility and tie rules, separately from HOLDOUT-01. |
| BD-162, 168, 172, 174–175 | Define SBC ranks with uniform random tie-breaks in original order; fix independent seeded stand generation, then exact fixture quantity roster and 13-bin sums. For RECOVER-01 freeze k, coefficient vector, covariance check and simulated noise before running. SKILL-01 selection and covariance follow C15. For the planted SKILL cases freeze null noise, candidate SD and covariance, and provide all outcomes per arm. NULL-01 uses a preselected candidate (C15); the training null needs age/site binning and sparse-cell fallback before freeze. |
| BD-163–165, 170–171, 187, 333 | BD-163 use certified joint response enclosure and show rejected mass; keep priced evaluators separate. BD-164/165 require paired in/out reclass flows plus exact sums by age/product, and a correct age transition rollover without harvesting. BD-170 check no extrapolation outside the temperature range and singular calibration refuses 700. BD-171 assert Assumed, Sim-only, then named-human upgrade, with 143 for a missing applicable card. BD-187 exact convolution arithmetic replaces the MC approximation, and pilot freeze must precede test strata. BD-333 preserve per-axis fallback and KILL-FF-GROWTH precedence. |
| BD-176–177 | Fix identifiability assertions: if both `log(cruise/stem)` and `log(card/sample density)` are unavailable, return 704 naming what makes the design full rank. State the 7.7% / 5% planted independent SDs for the recovery arm. Output expected outcomes for the two refusal fixtures and only the adopted OPEN-GROW-15 scope. |
| BD-180–182, 184, 186 | Bind observed cadence, vintage and sample cost to FMT-REGIME-1. For BD-180 a mandatory action can be the lawful exit. For BD-181 harvest debits the stems before future growth and can cut again on the same land. BD-184 bracket valid roots and render unresolved when support/monotonicity is insufficient (C13). BD-186 registration needs the then-available input cut; settle only on the later pinned first-publication outcome per §10/ADR-GROW-10. BD-182 signs each independent disposition and includes the mandatory-action case. Include C12 winner lock and counts in the search receipt. |
| BD-183, 185, 202, 205 | BD-183 freeze the full C12 simulation design with independent comparison family and all denominators. BD-185 use §15.1 as fixture home and keep exact rationals through settlement. BD-202/205 must compare rationals from inputs and amounts to the cent after conversion; a rounded displayed dollar figure cannot be an exact rational gold. |
| BD-188, 221, 223, 228 | BD-188 parity only in Gaussian limit, using §31.7's pinned inputs, not a replacement VOI engine. BD-221 both verb front ends share the caller-built problem including the early/late choice slot. BD-223 EVSI=0 no-flip stays, correct net for delay. BD-228 same-prior oracle checks EVSI; separately compare delayed/no-info vs current with a planted cost and independently keyed simulation. [C14](#c14) |
| BD-197, 338, 354, 359–361 | Tight-and-feasible certified vs violated-and-escalated, plus genuine coupled regret example and one every-draw/anticipative failure. Use C16's complete prefix grouping and digest; a no-action difference still refuses 154. BD-338 freeze BL-6 eligibility and report denominators/status for excluded conditions. BD-361 give the sample families and plan-year denominator before using its 80/50 screen. |
| BD-350–353, 355, 358 | Keep interface M1 or earlier as §16.1/16.7 promises. Bind receipt preimages to original checked rows, prices, objective and one horizon. Put the enumerated cap or budget and digest on BD-353. Fix C03 binary incidence; distinguish unknown topology 136 and actual breach 148. For BD-355 an optimist dual verifies an upper bound only on its own signed matrix and scope. Shape a row/time/draw counterexample and a stale-input refusal 151 in BD-358. |
| BD-356–357, 362–363, 366 | Apply C04 Probe §9 repairs, post-kill tile cap and proof rules. BD-356 accounting includes construction/checking. BD-362 verify independently before taking the gap percentage. BD-363 pre-register actual root gap and qualified scale, the cap and one-settlement-tick HiGHS tolerance. BD-366 accepts absence only with a checked incumbent and stated scope, and observes runtime caps. |
| BD-364–365 | Only BD-364's exact tiny lane needs 20 successful bisection probes. Record LO witness, HI proof, six exact fixture dispositions, 148 on infeasible base, and absence on unresolved lower evidence (149). Preserve same FMT until adopting a versioned wire change, then prove old formats parse or are rejected explicitly with replay evidence. [C02](#c02) |
| BD-470, 472 | Compare versioned schema and old-format replay digests; publish PNW/BC declaration of slope and opening types from OPEN-LB-3/7 and OPEN-SCHED-4. Missing legal edition is 146 and unknown terrain may block with 136 or missing subgrid 138. An FS-2 receipt on declared synthetic rules is Assumed. |
| BD-514, 516, 522 | §25.3 owns firm distinction between internal biological flow and transaction flows. BD-514 joins same perimeter and §14 exact reclasses before accounting overlays. BD-516 and BD-522 use the checked interval per C02 (over Hi proves breach, below Lo clears this check, overlap is Indeterminate) with matching all-product harvest units and horizon. Reference same product/basis/period on §25.3/§26.9. |

Other in-scope bead rows were read and map to a contract or disposition without a standalone P3A delta: BD-111, BD-131, BD-146, BD-190, BD-204, BD-222. Their report or status checks inherit any changed cited inputs above. No bead edge review was performed.

## Items for other parts

- **P2 §8.4 and §9.5.** Add `TileId` next to `CellId` and `UnitId` in S0 `fforest-core::ids`, and use §13's representation by reference. Keep `UnitRef` exclusively §13, `MeasUnit` exclusively §8 and `ValidityBox` separate from `GrowthValidity`. Remove INV-SUP-3's backward reference to INV-LB-4 and keep both 120/252 dispatch predicates at their owners. Confirm §12.4's digest-id rules remain the single definition.
- **P3B §17.6/§17.10/§20/§26.11.** Home physical road change and without-road replay input in §17.6 (including period, route-set digest and fixed policy); §16 reads immutable route capacities. G-SEP-1 uses INV-SCHED-7/8 and C16. If §17 introduces ContractQuota, use a typed frozen row id and tell §16 checker which quantity and direction it reads. Move P3B deal ids to `CapitalCandidateId` and road work to `RoadCandidateId`. Keep cash and LEV algebra in §20, cite §15.1 for fixture values and resolve §20.3's $1.67 carry timing difference at its home. Build `VoiProblem` with `--cards`, `--ownership`, `--sizes` and time-dependent choose. A usable outcome requires agreement of the actual front ends.
- **P3C §25.3.** QoE class 1 reads C02's checked horizon capacity on the same land/product/units. For a matched reported harvest above 110% of hi flag 198 (existing law); up to 110% of lo clears just that check; between thresholds render Indeterminate. Without an eligible witness preserve Indeterminate. Cite §17.6's road input home for class 4. No direct dependency from §14 core to the accounting layer.
- **P4 §27.9/§27.14/§27.20.** Replace the duplicated grid with §14.4. Retain only denominators needed for workload and any measured numbers used by the consumer. Use the corrected distinction between arm-only pre-detector values and a full request. Align the power register's planning 473 vs actual 475 admission as routed by the probe. In §27.9 a checked monotone enclosure needs all interpolation cell corners for every varying dimension, and sampled monotonicity does not prove it. Until certified, coupled or interior states use the registered rollout/enclosure. The kernel test reports its input axes and digests. §27.12 cites §15.1's KA-1a home and keeps only computed inputs/outputs actually used.
- **P5A/P5B.** UA-FSIM-13 is the sole upstream name, L-06 is the Sobol/Owen lift. Make regime < schedule < value explicit in the M2 layer table. Pass S0 `FiaPairCorpus` from ingest to fit, pin volume edition on parity, and keep effective releases and ECO inputs within admitted support. No new P3A geodata closure edge. Existing P5A `MeasUnit` spelling is correct.
- **Lead §36/§40/App. D/I.** P3A's current part register still has the legacy UA-FSIM-QMC row. Remove that legacy row when applying C10 and cite the already registered UA-FSIM-13 in §34.4. The extract excludes PART-REGISTERS and the old nonnumeric suffix fails register hygiene when marked Retired. Refresh the three gate rows and run beads already promoted in R3, especially the GEO projection/operation distinction and YIELD width relative to its initial upper bound. Keep KA numbers in §15.1 and remove duplicate tables from Appendix D.1 where they are only a repeated fixture. For conflict code 258, state the same predicate as §33.6, not an extra locally allocated code. Pending EVALIDator evidence is Pending, including at a named gate review.


Review scripts and receipts are under `$BUILD_SSD/tmp/forestry-r4-cod-p3a/`: `r4_p3a_derivations.py`, `derivations.txt`, `r4_p3a_report.py` and `combined.diff`.
