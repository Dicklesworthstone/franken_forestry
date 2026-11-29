# R3 review: P3A (Part III heading, §13–§16), reviewer cc

Extract `R3_inputs/R3_P3A.md` (from `plan_after_R2.md`, sha256 0a62a4162c994679), read in full, together with
PLAN_SPINE, R2_RULES §1–§3, R3_RULES, VALIDATION_PROBE_R2 (it probed no P3A bead, so it has no P3A routing rows),
the INTEGRATION_NOTES carry-forward list, R3_CROSS_PART, and the cross-referenced parts of the assembled plan
(§17.10, §19, §20.3, §20.4, §25.3, §26.3–§26.4, §26.11, §27.14, §27.20, §31.5, §32.4).

Scripts are under `$BUILD_SSD/tmp/r3p3a/`, all `python3 -I` with the standard library only:

| Script | What it checks or derives |
|---|---|
| `r3p3a_numbers.py` | Every §13–§16 number: 70 checks, 0 fails. New DERIVATIONs: the c_rec at which W_request reaches the cap; W_request at 100 and 300 ns; the 11,352-arm request; 434 core-h of rollouts; the BA-floor release |
| `r3p3a_faustmann.py` | KA-1a/1b, flip thresholds, thin break-even and T* with margins, in exact `Fraction`s; the §20.3 carry timing (P3B) |
| `r3p3a_voi.py` | VOI degeneracy shares and EVSI accuracy on 64, 512 and 1,024 particles |
| `r3p3a_ka6.py` | KA-6 EVPI on the continuous prior against the 64-point and 1,024-point priors |
| `r3p3a_search.py` | Regime-search selection bias in-sample and on a holdout; near-tie retention |
| `r3p3a_cost.py` | Cost of the VOI value matrix and of a regime-search grammar |
| `r3p3a_lb.py` | Fixed-width coverage-atom bytes; u32 area limits |
| `r3p3a_adj.py` | Generates C22's hunks from the extract |
| `r3p3a_check_diffs.py` | Every `-` and context line below occurs verbatim in the extract; net bytes per change |

**Domain verdict in one paragraph.** All 14 money known answers in §15.1 reproduce to the cent in exact rationals:
KA-1a is +333.53 / −366.47, KA-1b is +436.85 / −263.15, the thin adds +103.32, the flip thresholds are 2,279.34
and 2,274.18, the thin break-even is 301.70 → 2,451.70, and T* = 28 with margins 1.66 and 2.86 (27 by 0.07 on the
120/3 table). The FVS-SN release arithmetic (×1.505, ×2.49), the gate binomials, the NULL-01 power, the Hargreaves
fixture, and the LP basis and LU sizes all reproduce. Seven things are wrong or missing:
- the KILL-GROW-COST trigger is inconsistent with the cap it protects;
- the §14.4 reference request and rollout numbers are stale (391/9,384/11.21/359 should be 473/11,352/13.56/434);
- the VOI engine's degeneracy rule makes ordinary cruises Indeterminate, a weight-free rule yields a false
  `DoNotBuy`, and its type sits in a back-edge;
- the separability certificate is claimed under objectives that are not separable;
- FIA estimation has no stated contract: per-acre expansion, REMPER, pair de-duplication and the population
  estimator are all missing;
- `Observed` triggers read the draw's own state, a free perfect cruise;
- the regime/schedule/value modules form a dependency cycle at M0 that becomes a crate cycle at M2.

## 1. Ranked summary

Net bytes are UTF-8 bytes added minus bytes removed by the diff lines of the change, computed by
`r3p3a_check_diffs.py`. P = the brief's priority: 1 domain correctness, 2 sweep, 3 owner value, 4 layering; "size" marks an offset.

| Rank | ID | Change | Sections | P | Net bytes |
|---|---|---|---|---|---|
| 1 | C01 | VOI engine: a caller-built `VoiProblem` (no back-edge to §26), 1,024 particles with an ESS floor of 32, `RuleIgnoresWeights` instead of a false `DoNotBuy`, stratified draws, per-state delay (V_late), card sets and a sample-size ladder; VOI-01 parts (4)–(6) | §14.7, §14.8 | 1, 3, 4 | +1,174 |
| 2 | C02 | Regime search: `fforest forest regime search` over a declared grammar; legality first, paired successive halving, holdout de-biasing, near-ties passed to §16; ADR-REG-07, FFOREST-REF-139, GATE-REG-SEARCH-01 | §15 | 3 | +2,282 |
| 3 | C03 | Break the regime ↔ value ↔ schedule cycle: regime emits unpriced cash events; §20 builds evaluators; ScheduleProblem gets a caller-priced `ObjectiveSpec` and `ScheduleTier` | §14.3, §15, §16.4 | 4 | +715 |
| 4 | C04 | Separability needs a separable objective (`NonSeparableObjective`, scenario-dominance exception); every-draw legality (INV-SCHED-8); multi-stand `UnitColumn` (INV-SCHED-9) | §16.3–§16.6, §16.8 | 1 | +1,052 |
| 5 | C05 | Bounds at FS-1 scale: a tile-Lagrangian bound as the M2 default above 250 units, a relax-and-repair incumbent, the connected-component cut formula, ≥-row negation, and shadow prices on non-legal rows | §16.3–§16.8 | 1, 3 | +1,073 |
| 6 | C06 | FIA estimation contract: one EXPGROW EVALID per state, pair de-duplication, per-acre-of-condition expansion, REMPER and a cloglog mortality law, M-FIA fitting and variance inflation, the post-stratified estimator, GATE-GROW-FIAEST-01 | §14.1, §14.6, §14.8 | 1 | +1,518 |
| 7 | C07 | KILL-GROW-COST trigger at 220 ns (it was 300 ns, which already fails the cap), plus the stale 11,352 / 13.56 / 434 numbers | §14.4, §14.8 | 1 | -5 |
| 8 | C08 | Growth split layering: belief ids in core, `StandBeliefRef` into `inventory`, card types into `cards`, `GrowthValidityBox`, a wider INV-GROW-16 | §14.1, §14.3–§14.5 | 4 | +303 |
| 9 | C09 | Regime compile semantics: `Observed` triggers see simulated observations, with their cost (INV-REG-8); the flip-threshold search algorithm | §15.4, §15.5 | 1, 3 | +551 |
| 10 | C10 | Sustained-yield claim (the home §25.3 and G-QOE-1 cite) and `fforest schedule yield`; GATE-SCHED-YIELD-01 | §16.1, §16.4, §16.7, §16.8 | 2, 3 | +816 |
| 11 | C11 | NVEL R8 gated on OPEN-GROW-13; a clean-room R8 profile fallback | §14.3, §14.9 | 1 | +224 |
| 12 | C12 | Observation likelihoods: cruise counts and DBH, scale tickets, and the reconciliation design-rank rule | §14.4 | 1, 2 | +687 |
| 13 | C13 | Growth forms stated in the plan: the FVS-SN DDS equation and the 3-PG-lite modifier | §14.3, §14.4 | 1, 2 | +692 |
| 14 | C14 | Nonanticipativity check algorithm; G-SEP-1 homed in §16.5 | §16.5 | 1, 2 | +379 |
| 15 | C15 | §13 type closure and collisions: `LandUnitRef`, `HarvestUnitId`, `SourceInput`, `Known<T>`, `RoadClass`, `AmendOp`, `LandbaseView`, convergence and tolerances | §13.4, §13.5 | 2, 4 | +839 |
| 16 | C16 | §16 type closure: RowId, ResourceId, BudgetLineId, LimitRef, PriceBasis, Backend, PinRef, SolverStatus, BoundAbsent, ScenarioCoverage, Omission, ObjectiveBreakdown | §16.4 | 2 | +915 |
| 17 | C17 | §14 type closure: ProductClass/ProductVec, ObsBiasDraw, CruiseDesign/Design, Period/EnvPeriod, TreatmentHistory, ParticleIdx, age-class width | §14.4 | 2 | +734 |
| 18 | C18 | FMT-LB-1 really fixed-width: per-layer atom slots, u64 sums, and the atom table in the size base rate | §13.1, §13.4, §13.5 | 1, 2 | +219 |
| 19 | C19 | Landbase algorithms: Horn slope and aspect, Dijkstra routes, the default unit formation | §13.4, §13.5 | 2 | +268 |
| 20 | C20 | ADR *Why* and rejection reasons for the 15 failing ADRs; the Assumed-band default in ADR-REG-04 | §13.3, §14.3, §15.3, §16.3 | 2 | +1,347 |
| 21 | C21 | Offsets: retired refusal rows 133/137/707/713 become notes; restated t_table, COST-01a, INV-GROW-4, U-114, UA-FSCI-1 and §16.10 text cut; retired-gate history cut | §13.6, §14.4–§14.9, §16.7–§16.10 | size | -1,749 |
| 22 | C22 | Offsets: drop 24 review-round ADJ tags (separable) | §13–§16 | size | -293 |
| | | **Total** | | | +13,741 |

**Budget (R3_RULES §4).** P3A may grow by 9% of its 136,838 B extract, which is +12,315 B. Changes C01–C20 add
+15,783 B; the offsets C21 and C22 remove −2,042 B. The net is +13,741, so the part is **1,426 B over**.
- **The item that needs the overage is C02**, regime search (+2,282 B). Without it P3A nets +11,459 B, inside the
  budget, and keeps every correctness, self-containment and *Why* item.
- C02 is the brief's owner-value priority, not an R3_RULES §1 item, so the integrator chooses. One option is to
  keep C02 and pass the 1.4 KB to the lead's R4 cross-part cuts (R3_RULES §5). The other is to defer it to R4.
- I recommend keeping it: it is the one verb that finds the regime, and it is what turns the stand-level ranking
  into §16 columns.
- The diffs are already compact. I found no further duplication in P3A that could be cut without removing a
  rule, a type or a fixture.

## 2. Detailed changes

Hunk headers give the starting line of each hunk in the extract. Lines inside a hunk are `-` (removed, verbatim
in the extract), `+` (added) or ` ` (context, verbatim). The diffs are written compactly, as R3_RULES §4 asks;
the rationales are review text and do not count toward the budget.

### C01 — VOI engine: layering, degeneracy, weight-free rules, owner scope (§14.7, §14.8)

**Rationale.**
1. **Layering (priority 4).** §26.4's `DecisionCard` holds `voi: Vec<VoiEstimate>`, and `VoiEstimate.card` is a
   `DecisionCardRef`. Computing V also needs §20 prices and the card's rule. In `fforest-growth::inventory`
   (→ `fforest-belief`), that is a back-edge to `fforest-market::value` (→ `fforest-value`). ADR-GROW-13 already
   solves this pattern for contrasts (`ContrastEvaluator`). A caller-built `VoiProblem` does the same here, and
   the estimate keeps only a digest.
2. **Degeneracy (priority 1).** "ESS < W/8 is degenerate; over 5% degenerate → Indeterminate" on W = 64 makes
   ordinary cruises Indeterminate, although the estimator is accurate. DERIVATION, `r3p3a_voi.py` (prior SD 25%,
   a two-action card kinked at the prior mean, n = 4,096):
   - the rule flags 8.3% of draws at a 10% cruise SE (20.6% at 5%, 100% at 2%);
   - EVSI is 0.0918 against the continuous-prior 0.0926 at 10%, and 0.0975 against 0.0978 at 5%;
   - on W × R_v = 1,024 particles with an absolute ESS floor of 32, the degenerate shares are 1.6% and 3.4%.
3. **Weight-free rules (priority 1).** Under max regret without a joint law (ADR-SCHED-06's default), the rule
   never reads weights, so d ≡ 0 always and the plan returns a false `DoNotBuy`.
4. **Stratified draws.** World index = i mod W gives exact strata at no cost, because every look (256…4,096) is a
   multiple of 64. My first simulation run used n = 4,000, whose partial cycle biased EVSI low.
5. **Assimilation mismatch.** At R_s = 1, real assimilation regenerates tree lists, while the engine reweights.
   New gate part (4) checks in Sim that the two agree on average; the existing *Checks* sentence already says so.
6. **Owner value (priority 3).**
   - A cruise moves a common-mode bias, which is 99.9% of ownership variance (X-B2-5 §5), so it moves every card.
     Single-card EVSI understates the value; `--cards` and `--ownership` sum d_i on one y.
   - `--sizes` returns the sample-size curve on common random numbers.
   - V_late replaces the constant delay cost with a per-state value.
7. **Cost.** V for one stand is about 29 core-s at A = 6 (`r3p3a_cost.py`).

````diff
@@ -775 +775 @@ §14.7 verb table
-| `fforest forest inventory voi` | `--card <id> --measurement <id> --stands <ids>` plus §29 async job flags | `VoiEstimate`: net value under the card's own rule, SE and verdict; 714 without an error model | M2 |
+| `fforest forest inventory voi` | `--card <id>\|--cards <ids>\|--ownership --measurement <id> --stands <ids> [--sizes <n>,…]` plus §29 async job flags | a `VoiEstimate` per size: net value under the cards' rules, SE and verdict; 714 without an error model | M2 |
@@ -778 +778 @@ §14.7 VOI types
-// fforest-growth::inventory (→ fforest-belief at M2): the one VOI engine; P3B §26.11 calls it.
-pub struct VoiEstimate { pub measurement: MeasurementId, pub card: DecisionCardRef, pub set: RealizationSetId,
-    pub n: u32, pub looks: u8, pub evsi: Money, pub cost: Money, pub net: Money, pub se: Money,
+// fforest-growth::inventory (→ fforest-belief at M2): the one VOI engine; P3B §26.11 supplies the VoiProblem.
+pub trait VoiProblem { fn id(&self) -> Digest32; fn actions(&self) -> u16; fn reads_weights(&self) -> bool;
+    fn value(&self, a: u16, p: ParticleIdx, late: bool) -> Money; fn choose(&self, w: &[f64]) -> u16; }
+pub struct VoiEstimate { pub measurement: MeasurementId, pub problem: Digest32, pub set: RealizationSetId,
+    pub size: u32, pub n: u32, pub looks: u8, pub evsi: Money, pub cost: Money, pub net: Money, pub se: Money,
     pub degenerate: u32, pub verdict: VoiVerdict }
-pub enum VoiVerdict { Buy, DoNotBuy, BreakEven, Indeterminate { lo: Money, hi: Money } }
+pub enum VoiVerdict { Buy, DoNotBuy, BreakEven, Indeterminate { lo: Money, hi: Money, why: VoiWhy } }
+pub enum VoiWhy { SignUnresolved, ParticleDegenerate, RuleIgnoresWeights }
@@ -786 +786 @@ §14.7 VOI engine
-  - *Inputs.* The card's frozen slate and rule; one `registries/measurements.toml` row (error model, lead time,
-    acquisition cost); c = acquisition + delay, the card's PV loss from deciding a lead time later; the actor's
-    realization set (W = 64), never sealed members (INV-P1), so one estimate serves every mode.
-  - *Loop.* The card's W × A value matrix V is computed once. Draw i (Philox key: card digest, measurement, i;
-    P2 ADR-DET-02) takes θ_i among the W draws, simulates y_i with the `ObservationOperator` (ADR-GROW-05),
-    reweights the W draws by `log_lik(y_i)`, takes a*(y_i) by the card's rule and records
-    d_i = V(a*(y_i), θ_i) − V(a*_prior, θ_i). EVSI = mean d_i, net = EVSI − c, SE = sd(d)/√n.
+  - *Inputs.* A caller-built `VoiProblem` (one card, `--cards` or `--ownership`): its rule, and each action's §20
+    value decided now (V_now) or a lead time later (V_late). One `registries/measurements.toml` row (error model,
+    lead time, acquisition cost c). The actor's realization set, never sealed members (INV-P1): W = 64 draws,
+    each with R_v = 16 stand jitters from the `BeliefSpec` priors for a stand-scale measurement.
+  - *Loop.* V is computed once per particle. Draw i (Philox key: problem, measurement, size, i; P2 ADR-DET-02)
+    takes world i mod W (stratified) and a jitter, simulates y_i with the `ObservationOperator` (ADR-GROW-05),
+    reweights by `log_lik(y_i)`, takes a*(y_i) = `choose(w)` and records d_i = V_late(a*(y_i), θ_i) −
+    V_now(a*_prior, θ_i), summed over the cards. EVSI = mean d_i, net = EVSI − c, SE = sd(d)/√n. Sizes share the y streams.
@@ -795 +795 @@ §14.7 VOI stop
-    at 4,096 with its interval. A reweighting with ESS < W/8 is degenerate unless the error model is exact;
-    over 5% degenerate draws gives `Indeterminate`. If no y can change a*, d ≡ 0: EVSI = 0, SE = 0, `DoNotBuy`.
+    at 4,096 with its interval. A reweighting with ESS < 32 is degenerate unless the error model is exact; over
+    5% degenerate doubles R_v once and, if still over, gives `ParticleDegenerate` (at a 10% cruise SE, ESS < 8 on
+    64 draws flags 8.3% with EVSI exact, 1,024 particles 1.6%; DERIVATION, `r3p3a_voi.py`). A rule with `reads_weights()`
+    false gives `RuleIgnoresWeights`. Otherwise, if no y can change a*, d ≡ 0: EVSI = 0, SE = 0, `DoNotBuy`.
@@ -800 +800 @@ §14.7 VOI rejected
     *Rejected:* nested Monte Carlo (W× the cost); a Gaussian preposterior (values kink at action switches); a
-    second engine in §26 (two answers to one question).
+    second engine in §26 (two answers to one question); V computed in belief, a back-edge to §20; a constant
+    delay cost, which misprices waiting whose loss depends on state.
@@ -832 +832 @@ §14.8 GATE-GROW-VOI-01
-| GATE-GROW-VOI-01 | Known answer | M2 | At fixed n = 4,096: (1) on 100 two-action menus with Gaussian error, `VoiEstimate` lies within 2.576·SE of the exact EVSI of the same W-point prior (quadrature over y) in ≥ 97; (2) an exact measurement gives EVPI within 2.576·SE, and one that cannot flip a* gives `DoNotBuy` at EVSI = 0; (3) a measurement with no error model returns 714 | P(≥ 97 \| 0.99 coverage) = 0.982; \| 0.95 = 0.258; \| 0.90 = 0.008 (exact binomial). (2) and (3) are deterministic |
+| GATE-GROW-VOI-01 | Known answer | M2 | At fixed n = 4,096: (1) on 100 two-action menus with Gaussian error, `VoiEstimate` lies within 2.576·SE of the exact EVSI of the same particle prior (quadrature over y) in ≥ 97; (2) an exact measurement gives EVPI within 2.576·SE, and one that cannot flip a* gives `DoNotBuy` at EVSI = 0; (3) a measurement with no error model returns 714; (4) over 50 sealed wedge worlds, buying, assimilating and acting gains on truth within 2.576·SE of the mean `evsi` [TARGET]; (5) a max-regret card gives `RuleIgnoresWeights`; (6) a 5% cruise SE gives no `ParticleDegenerate` | P(≥ 97 \| 0.99 coverage) = 0.982; \| 0.95 = 0.258; \| 0.90 = 0.008 (exact binomial). (2), (3), (5) and (6) are deterministic; (4) passes with P = 0.99 if unbiased |
````

### C02 — Regime search with holdout de-biasing (§15)

**Rationale (priority 3, the owner's top lever).**
- **What is missing.** §15 can check, compile and compare two named regimes, but nothing finds the regime. An agent
  must guess specs and re-use the same draws, and the winner of many noisy comparisons is biased upward (the
  optimizer's curse). DERIVATION, `r3p3a_search.py`: 256 equal specs, $50/ac per-draw SD, successive halving over
  16/32/64 draws, 200 replicates. The in-sample winner shows +$17.28/ac of pure selection; the same winner on an
  independent holdout shows +$0.06 ± 0.45.
- **How the design answers it.** Each step reuses a plan mechanism: legality first (INV-REG-1), pairing
  (INV-GROW-3), a second realization set for the holdout, INV-REG-7 for certification, and Holm near-ties passed to
  §16 as extra columns, so the scheduler has room when a shared row binds (the stand-to-forest link).
- **The grammar** is per-step options over the existing `Trigger` and `Action` types, so density, thinning,
  treatments, `Observed` levels and `PriceBand` reservation-price timing need no new vocabulary.
- **Cost.** 158 core-s per stand class for a full 4,096-spec grammar (`r3p3a_cost.py`). 139 is free in P3A's range.
- **Budget.** This is the one change that is not correctness, self-containment or justification, so it is the item
  §1's budget line names.

````diff
@@ -1027 +1027 @@ §15.3 after ADR-REG-06
   `regime`, a second value algebra beside §20's.
+- **ADR-REG-07: Regime search is legal first, paired and held out.** `fforest forest regime search` expands a
+  `RegimeGrammar` (≤ 4,096 specs, else 139) and drops illegal specs, counted by family (INV-REG-1). Legal specs
+  are ranked by paired advantage over the incumbent on common draws (INV-GROW-3): 16 draws keep ¼, 32 keep ½,
+  then 64, ties to the lower spec id. The top 8 re-run on a holdout set (seed root BLAKE3(seed_root,
+  "holdout")) that gives every reported value; specs not Holm-below the winner (one-sided 95%) go to §16 as
+  near-tie columns. *Why:* finding the regime is the owner's largest lever, and density, thinning, treatments
+  and price-band timing interact. The best of many noisy estimates is inflated: of 256 equal specs at $50/ac
+  per-draw SD, the in-sample winner shows +$17.28/ac and its holdout +$0.06 (DERIVATION, `r3p3a_search.py`).
+  *Rejected:* continuous optimizers (triggers are discrete, and each probe needs a legality receipt); the
+  in-sample winner (the optimizer's curse); one column per stand to §16, which forces a worse repair when a
+  row binds.
@@ -1064 +1064 @@ §15.4 types
     pub intervals: Vec<(Principal, f32, f32)> }   // each expert's 5th–95th % relative response; band = hull
+pub struct RegimeGrammar { pub base: RegimeSpec, pub incumbent: RegimeId,
+    pub options: Vec<(u8, Vec<Option<(Trigger, Action)>>)> }   // per base step; None drops it; specs = product
+pub struct RegimeSearchReport { pub legal: u32, pub illegal: Vec<(u16, u32)> /* code, count */,
+    pub holdout: RealizationSetId, pub winner: RegimeComparison, pub near_ties: Vec<RegimeId>,
+    pub selection_gap: Money }    // in-sample minus holdout
@@ -1096 +1096 @@ §15.6 refusals
-### 15.6 Refusals (FFOREST-REF-140…147)
+### 15.6 Refusals (FFOREST-REF-139…147)
 
 | Code | Name | Trigger | Fix offered in `next_actions` | Exit |
 |---|---|---|---|---|
+| FFOREST-REF-139 | GrammarTooLarge | a `RegimeGrammar` over 4,096 specs | split it, or fix the options the card does not drive | 2 usage |
@@ -1115 +1115 @@ §15.7 verbs
 | `fforest forest regime compare` | `--stand <id> --a <regime> --b <regime> --currency ... --prices <scenario>` | `RegimeComparison`: contrast, cash delta, flips, verdict | M1 |
+| `fforest forest regime search` | `--grammar <g.toml> --stand <id>\|--class <c> --cut <id> --currency ... --prices <scenario>` plus §29 async job flags | `RegimeSearchReport` | M1 |
@@ -1138 +1138 @@ §15.8 gates
   - Deterministic; 100% required. The cash identities are shared with GATE-VAL-01 (§20).
+- **GATE-REG-SEARCH-01 (Known answer, M1).** (1) Ages 16–40 on §15.1's unthinned table give T* = 28 by $1.66/ac.
+  (2) 256 equal specs at $50/ac noise, 200 replicates: mean holdout winner advantage within ±2.576 SE of 0, and
+  all top 8 near-ties in ≥ 90% (186/200, `r3p3a_search.py`); P = 0.99 if unbiased. (3) An uncarded treatment
+  counts 143 per spec; 4,097 specs refuse 139. (1) and (3) are deterministic.
````

### C03 — Break the regime ↔ value ↔ schedule cycle (§14.3, §15, §16.4)

**Rationale (priority 4).** The modules today form a cycle:
- `fforest-market::regime` names §20 types (`ContinuationSpec`, `CarryTerm`, `CashflowLineRef`).
- `regime::{slate, rows}` (→ `fforest-schedule`) names `ContinuationSpec` and §26's `CardTier`.
- §20 and §26 live in `fforest-market::value` (→ `fforest-value` at M2, spine §S9). They consume regime cash and
  PlanCertificates.

At M0 that is a module cycle inside one crate, which the spine forbids ("own CONTRACT section, no back-edges"). At
M2 it is a crate cycle between `fforest-market`, `fforest-schedule` and `fforest-value`. The fix follows
ADR-GROW-13's move for growth: regime emits unpriced cash events; `value` builds evaluators, which regime only
passes through; `ScheduleProblem` takes an `ObjectiveSpec` whose per-column, per-r coefficients `value` computes;
§26 maps `CardTier` onto `ScheduleTier`. The order becomes growth < regime < schedule < value (an item for §31.5).
`ObjectiveRule` also lets C04 detect non-separable objectives. Lines 1270 and 1273 also take C15's `HarvestUnitId`
and C04's `UnitColumnRef`.

````diff
@@ -499 +499 @@ §14.3 ADR-GROW-13
-  - A valued contrast takes a `ContrastEvaluator<V>` from the caller. `fforest-market::regime` supplies cash
-    and LEV evaluators from §19–§20 prices (`fforest forest regime compare`, §15.7). `fforest-carbon` supplies
+  - A valued contrast takes a `ContrastEvaluator<V>` from the caller. `fforest-market::value` (§20) builds cash
+    and LEV evaluators from §19 prices; `regime` passes them through (§15.7). `fforest-carbon` supplies
     registry-pool evaluators from M3.
@@ -946 +946 @@ §15.1
-  season, the obligations it creates, its cash lines (priced by §20, never here), its successor trigger and its
+  season, the obligations it creates, its unpriced cash events (§20 prices them), its successor trigger and its
@@ -1002 +1002 @@ §15.3 ADR-REG-03
-  Cash and LEV currencies enter through a `ContrastEvaluator<Money>` that `regime` builds from §19–§20 prices
-  and passes to the growth contrast (ADR-GROW-13). Carbon currencies come from `fforest-carbon` at M3.
+  Cash and LEV currencies enter through a `ContrastEvaluator<Money>` that §20's `value` builds from §19 prices
+  and `regime` passes to the growth contrast (ADR-GROW-13). Carbon currencies come from `fforest-carbon` at M3.
@@ -1023 +1023 @@ §15.3 ADR-REG-06
-- **ADR-REG-06: Value algebra stays in §20.** The regime emits cash lines and terminal state; LEV and
+- **ADR-REG-06: Value algebra stays in §20.** The regime emits unpriced cash events and terminal state; LEV and
@@ -1032 +1032 @@ §15.4 types
 // fforest-market::regime (M0). Consumes fforest-growth through StandBeliefRef; never touches truth.
+// Names no §19–§20 type: evaluators and continuation arrive as ids or digests, so `value` reads regime, not back.
@@ -1042 +1042 @@ §15.4 RegimeSpec
 pub struct RegimeSpec { pub id: RegimeId, pub steps: Vec<(Trigger, Action)>, pub edition: RuleEditionId,
-                        pub currency: RegimeCurrency, pub continuation: ContinuationSpec /* §20 */ }
+                        pub currency: RegimeCurrency, pub continuation: Digest32 /* §20 ContinuationSpec */ }
 pub enum RegimeCurrency { Physical(PhysicalCurrency),                 // passed through to growth
-    Cash { prices: PriceScenarioRef, carry: CarryTerm /* §20 */ },    // regime builds ContrastEvaluator<Money>
-    External { evaluator: EvaluatorId } }                             // e.g. fforest-carbon pools (M3)
+    Evaluated { evaluator: EvaluatorId } }  // cash and LEV built by §20 (carry in its spec, 147); carbon from M3
@@ -1053 +1053 @@ §15.4 RegimeColumn
-    pub cash: Vec<CashflowLineRef>,          // §20's CashflowLine, priced there
+    pub cash: Vec<CashEvent>,                // unpriced; §20 prices each into a CashflowLine
     pub successor: SuccessorTrigger, pub terminal_state: StandSliceRef,    // slab slice + StandMeta digest
     pub validity: ValidityReport, pub legality: LegalityReceipt }
+pub struct CashEvent { pub at: ForestTime, pub item: CashItem, pub qty: Qty }
+pub enum CashItem { Removal { product: ProductClass }, Treatment(TreatmentKind), Measurement(MeasurementId),
+                    Obligation(ObligationRef), Carry }
@@ -1268 +1268 @@ §16.4 ScheduleProblem
-// fforest-market::regime::{slate, rows} (M0-M1) -> fforest-schedule (M2); same CONTRACT both sides.
+// fforest-market::regime::{slate, rows} (M0-M1) -> fforest-schedule (M2); same CONTRACT both sides. Names no §20
+// or §26 type: §20 prices the objective, §26 maps CardTier to ScheduleTier (regime < schedule < value).
 pub struct ScheduleProblem { pub landbase: LandbaseId, pub cut: EvidenceCutId, pub set: RealizationSetId,
-    pub columns: Vec<(UnitId, Vec<RegimeColumnRef>)>,  // hold/defer always present (INV-REG-3)
+    pub columns: Vec<(HarvestUnitId, Vec<UnitColumnRef>)>,  // hold/defer always present (INV-REG-3)
     pub rows: Vec<SharedRow>, pub editions: Vec<RuleEditionId>, pub scenarios: ScenarioFamilyRef,
-    pub objective: ObjectiveSpec, pub continuation: ContinuationSpec /* §20 */, pub tier: CardTier /* §26 */ }
-pub enum SharedRow { GreenUpPair { a: UnitId, b: UnitId, window_y: u16, edition: RuleEditionId },
+    pub objective: ObjectiveSpec, pub tier: ScheduleTier /* Operational | Strategic */ }
+pub struct ObjectiveSpec { pub coef: Vec<(UnitColumnRef, Vec<Money>)> /* by r */, pub rule: ObjectiveRule,
+                           pub basis: Digest32 /* §20 deck, carry, continuation */ }
+pub enum ObjectiveRule { ExpectedOverR, MaxRegret, Cvar { alpha: Ratio } }   // only ExpectedOverR is separable
+pub enum SharedRow { GreenUpPair { a: HarvestUnitId, b: HarvestUnitId, window_y: u16, edition: RuleEditionId },
````

### C04 — Separability needs a separable objective; every-draw legality; unit columns (§16)

**Rationale (priority 1).**
- **Separability.** ADR-SCHED-01's proof ("the joint problem is the independent problem plus shared rows, and
  adding constraints cannot raise a maximum") holds only for an objective that is a sum over units. The
  expectation over r is one. Max regret and CVaR across scenarios are not: per-unit best columns under max regret
  do not combine into the joint min-max-regret plan. ADR-SCHED-06 makes max regret the strategic tier's rule
  whenever no joint law exists, which is OPEN-SCHED-2's default, so as written the certificate would be issued
  exactly where it is invalid. The one exception is scenario dominance: if one column is best for its unit in every
  scenario, the combined plan is best in every scenario and has zero regret.
- **Every-draw legality.** Columns are contingent per (stand, r) (ADR-REG-01), so a plan can satisfy green-up on
  average and break it in one draw. A legal row must hold in every draw.
- **Unit columns.** `RegimeColumn` is per stand, so a multi-stand `HarvestUnit` (§13.4) has no defined column.

````diff
@@ -1212 +1212 @@ §16.3 ADR-SCHED-01
   prices in the declared currency. Then run the shared-row checker over the combined plan. If every shared row
   holds, the plan is jointly optimal at those prices: the joint problem is the independent problem plus shared
-  rows, and adding constraints cannot raise a maximum. The certificate records `SeparabilityCertificate`
+  rows, and adding constraints cannot raise a maximum. That needs an objective summed over units: the
+  expectation over r is one, but max regret and CVaR are not, so under them the certificate is void unless one
+  column is best for its unit in every scenario (regret 0). The certificate records `SeparabilityCertificate`
@@ -1278 +1278 @@ §16.4 SeparabilityCertificate
 pub struct SeparabilityCertificate { pub rows_checked: u32, pub binding: Vec<RowId>, pub prices: PriceBasis,
-                                     pub void_if: Vec<VoidCondition> }  // ResponsiveMarket | CrossUnitState
+    pub rule: ObjectiveRule, pub dominance: bool, pub void_if: Vec<VoidCondition> }
+pub enum VoidCondition { ResponsiveMarket, CrossUnitState, NonSeparableObjective }
+pub struct UnitColumn { pub unit: HarvestUnitId, pub regime: RegimeId, pub stands: Vec<RegimeColumnRef>,
+                        pub openings: Vec<OpeningEvent> }   // INV-SCHED-9
@@ -1316 +1316 @@ §16.5 invariants
-- **INV-SCHED-7 Separability voids.** The separability certificate is never emitted in C′ worlds or under
-  cross-unit state dependence.
+- **INV-SCHED-7 Separability voids.** The separability certificate is never emitted in C′ worlds, under
+  cross-unit state dependence, or under `MaxRegret` or `Cvar` without scenario dominance.
+- **INV-SCHED-8 Every-draw rows.** Every row but a declared cash target holds in every draw r and scenario;
+  legal on average but not in one draw is 148, naming the draw.
+- **INV-SCHED-9 Unit columns.** A multi-stand `HarvestUnit` has one `UnitColumn` per regime: one harvest date
+  per r, the earliest legal for every member (none: 140), with openings on the unit's area.
@@ -1332 +1332 @@ §16.6 refusals
-| FFOREST-REF-153 | SeparabilityVoid | separability asked where void (responsive market, cross-unit state) | escalate to exact or decomposed search | 4 degraded |
+| FFOREST-REF-153 | SeparabilityVoid | separability asked where void (responsive market, cross-unit state, max regret or CVaR without dominance) | escalate to exact or decomposed search | 4 degraded |
@@ -1365 +1365 @@ §16.8 GATE-SCHED-CHECK-01
   - 24 separability instances: 12 where the independent plan is jointly optimal, and 12 with a binding green-up
-    or opening row (the spatial twin of GATE-WOOD-02).
+    or opening row (the spatial twin of GATE-WOOD-02); plus 6 max-regret instances (3 dominant, 3 void) and 6
+    plans legal on average but not in one draw (148).
   - PASS: 60/60 dispositions, objective within one settlement tick after declared rounding, 60/60 planted
-    violations refused, and 24/24 separability labels correct. At 0/60, the one-sided 95% upper bound on the
+    violations refused, 30/30 separability labels and 6/6 draw refusals correct. At 0/60, the one-sided 95% upper bound on the
````

### C05 — Verified bounds and incumbents at FS-1 scale; cut formula; ≥ rows; shadow prices (§16)

**Rationale (priorities 1 and 3).**
- **No bound at FS-1 scale.** Above 250 units the plan offers only "rolling-horizon or heuristic incumbent with an
  absent-bound receipt" (REF-152). FS-1 has about 2,500 stands, so the flagship would never carry a verified gap.
- **Component split gives nothing.** The Lagrangian bound relaxes only rows that couple adjacency components, but a
  contiguous forest is one component, and the bound is "not M2 scope" anyway.
- **Tile partition.** Relaxing every row that crosses a tile edge is still a valid Lagrangian relaxation (any
  subset of rows may be relaxed, with λ ≥ 0 on ≤ rows), and each ≤ 250-unit tile is bounded by the existing
  `RationalDualCheck`. The rewrite keeps the existing verification text in place.
- **Incumbent.** Relax-and-repair always terminates, because every move goes toward the hold column, which breaks
  no legal row.
- **Cut formula.** The connected-component cut is pre-registered but never stated (BD-352). It cuts off no legal
  plan, since opening all of a minimal over-limit set C breaks the limit.
- **≥ rows.** Even-flow lower bands are ≥ rows, which the dual formula does not cover until they are negated.
- **Shadow prices.** The verified dual already prices non-legal binding rows. Relaxing row i by one unit raises U
  by at most y_i, and L ≥ U − gap, so one more unit (a crew-week, say) is worth at most y_i + gap. Legal rows get
  none (INV-P6).

````diff
@@ -1225 +1225 @@ §16.3 ADR-SCHED-02
     unit (INV-LB-10).
+  - Opening rows are connected-component cuts: for each period t and each minimal connected set C over the
+    edition's area limit, Σ_{s∈C} open[s,t] ≤ |C| − 1 − p, where open[s,t] sums the x[s,k] whose column cuts s in
+    the green-up window ending at t, and p counts C's fixed open members (pre-horizon or counted external
+    openings), which carry no x. The checker adds cuts lazily from the incumbent's over-limit components; none
+    cuts off a legal plan.
@@ -1236 +1236 @@ §16.3 ADR-SCHED-03
   - Forestry computes its own upper bound in exact rationals (`RationalDualCheck`). For max cᵀx with rows
-    Ax ≤ b (y ≥ 0) or Ax = b (y free) and 0 ≤ x ≤ u, U = bᵀy + Σ_j u_j·max(0, c_j − a_jᵀy) ≥ the optimum for
+    Ax ≤ b (y ≥ 0; a ≥ row is negated first) or Ax = b (y free) and 0 ≤ x ≤ u, U = bᵀy + Σ_j u_j·max(0, c_j − a_jᵀy) ≥ the optimum for
     any such y, since cᵀx = yᵀAx + (c − Aᵀy)ᵀx on every feasible x. The solver's dual, rounded to rationals and
@@ -1241 +1241 @@ §16.3 ADR-SCHED-03
-  - After KILL-SCHED-SOLVE only, a Lagrangian bound (§16.8) may also be Verified. Tiny instances are solved by
+  - Above 250 units, or after KILL-SCHED-SOLVE, a tile-Lagrangian bound (§16.8) may also be Verified. Tiny instances are solved by
     exact enumeration. HiGHS runs only in the lab lane, under Oracle posture.
@@ -1286 +1286 @@ §16.4 PlanCertificate
-    pub recourse: Vec<RecourseRef>, pub refusals: Vec<RefusalRef>, pub supersedes: Option<Digest32> }
+    pub recourse: Vec<RecourseRef>, pub refusals: Vec<RefusalRef>, pub supersedes: Option<Digest32>,
+    pub shadow: Vec<(RowId, Money)> }   // bound's dual on binding non-legal rows: one more unit adds ≤ y + gap
@@ -1290 +1290 @@ §16.4 BoundMethod
 pub enum BoundMethod { ExactEnumeration, RationalDualCheck,                  // oracle parity: tests only
-    LagrangianComponents { components: u32, multipliers: Digest32 } }         // after KILL-SCHED-SOLVE only
+    LagrangianTiles { tiles: u32, multipliers: Digest32 } }       // > 250 units, or after KILL-SCHED-SOLVE
@@ -1319 +1319 @@ §16.5 G-BOUND
-  reason, never a gap. A `LagrangianComponents` bound renders as Verified only if every component bound is
+  reason, never a gap. A `LagrangianTiles` bound renders as Verified only if every tile bound is
@@ -1331 +1331 @@ §16.6 refusals
-| FFOREST-REF-152 | InstanceAboveQualifiedScale | above the qualified size (> 250 blocks before SOLVE-01 passes; > 50 blocks for fsci MILP after KILL-SCHED-SOLVE) or the memory cap | rolling-horizon or heuristic incumbent with an absent-bound receipt | 4 degraded |
+| FFOREST-REF-152 | InstanceAboveQualifiedScale | above the qualified size (> 250 blocks before SOLVE-01 passes; > 50 blocks for fsci MILP after KILL-SCHED-SOLVE) or the memory cap | `--method decomposed` (relax-and-repair with a tile-Lagrangian bound, §16.8), or rolling horizon with an absent-bound receipt | 4 degraded |
@@ -1388 +1388 @@ §16.8 Lagrangian bound
-  - **Lagrangian component bound (built only if the kill fires; not M2 scope).** A heuristic incumbent may then
-    carry a `LagrangianComponents` bound. Relax the rows that couple spatial components (capacity, even-flow,
-    cash targets) with multipliers λ; the rest splits into the adjacency graph's connected components, and
-    U = Σ_c U_c(λ) + λᵀb, where U_c(λ) bounds component c under objective c_c − A_cᵀλ. It is Verified only if
+  - **Tile-Lagrangian bound (above 250 units, or after the kill).** A contiguous forest is one adjacency
+    component, so units split into tiles of ≤ 250 (Landbase tile order, then breadth-first by unit id). An
+    incumbent may carry a `LagrangianTiles` bound: relax every row with members in two tiles (capacity, even-flow,
+    cash targets, cross-edge green-up and opening rows) with multipliers λ; the rest splits by tile, and
+    U = Σ_c U_c(λ) + λᵀb, where U_c(λ) bounds tile c under objective c_c − A_cᵀλ. It is Verified only if
     λ ≥ 0 on every relaxed ≤ row (free only on equality rows), every U_c is itself `ExactEnumeration` or
     `RationalDualCheck`, and the checker recomputes U from the multiplier digest in exact rationals; λ may come
-    from any method, f64 subgradient steps included. A component without its own verified bound gives no U_c,
+    from any method, f64 subgradient steps included. A tile without its own verified bound gives no U_c,
     so the receipt is `Absent` (INV-SCHED-2). Before the first Verified receipt, U must be at least the
-    enumerated optimum on every GATE-SCHED-CHECK-01 instance; component sizes are a [HYPOTHESIS].
+    enumerated optimum on every GATE-SCHED-CHECK-01 instance.
+  - **Relax-and-repair incumbent.** Solve each tile at the final λ and assemble. While the checker fails, move
+    the member of a violated cross-tile row with the least loss per unit of violation to its next lawful column;
+    hold breaks no legal row (ADR-REG-05), so this ends, and L with U gives a verified gap at FS-1 scale.
````

### C06 — FIA estimation contract (§14.1, §14.8)

**Rationale (priority 1).** §14 names EVALIDs, `POP_EVAL` hashes and FIA pairs, but no estimation rule.
- **Population estimator.** REF-707's fix says "use the population estimator", and none is defined.
- **Expansion.** No rule turns `TPA_UNADJ` into per-acre-of-condition covariates, so BA, BAL and SDI are wrong on
  mixed plots.
- **REMPER.** FIA remeasurement intervals are fractional, but every member is a 5-year form (ADR-GROW-07). Without
  a stated interval law, a 7.1-year pair is fitted as 5 years. A cloglog model with a ln(REMPER) offset is exactly
  ADR-GROW-07's compounding law; DDS is scaled by 5/REMPER as ADR-GROW-07 scales DG by τ.
- **Pair de-duplication.** Annual moving-window EXPGROW evaluations overlap. A union of EVALIDs duplicates pairs
  and understates the SEs that RECOVER-01, SKILL-01 and NULL-01 rely on. REF-257 guards population sums, not fit
  corpora.
- **Variance inflation.** SKILL-01's inflated comparator has no calibration rule (BD-172); this gives it one.
- **Parity gate.** An EVALIDator parity gate makes the estimator checkable. FIADB column semantics are [U] here,
  because I could not open the FIADB User Guide in this workspace; the gate checks them.
- **Offset.** C21 folds REF-707's row into a note that points here.

````diff
@@ -315 +315 @@ §14.1 outside the crate
-  (INV-GROW-12). Disturbance damage is written by `fforest-hazard` (§21), not by a growth crate (ADJ X7 r8).
+  (INV-GROW-12). Disturbance damage is written by `fforest-hazard` (§21), not by a growth crate.
+- **FIA estimation contract** (built in `fforest-ingest::compile`; FIADB columns [U], checked by
+  GATE-GROW-FIAEST-01).
+  - *Pairs:* one EXPGROW EVALID per state, the latest published by the as-of date; a (`PLT_CN`, `PREV_PLT_CN`)
+    pair enters a corpus once, however many windows hold it.
+  - *Per acre of condition:* Σ `TPA_UNADJ`·x over the condition's trees (6.018 subplot, 74.965 microplot) ÷
+    `SUBPPROP_UNADJ` or `MICRPROP_UNADJ`; other conditions' trees are dropped and mixed plots counted.
+  - *Interval:* `REMPER` per pair. 5-year DDS = (DIB² − PREV_DIB²)·5/REMPER, DIB from DIA by the member's bark
+    ratio; mortality is cloglog with offset ln(REMPER), P(die) = 1 − exp(−exp(Xβ)·REMPER), ADR-GROW-07's law
+    with 1 − p_1 = exp(−exp(Xβ)).
+  - *Fits:* OLS on ln(DDS), ML mortality, county-cluster SEs, variables by county-blocked 5-fold CV; SKILL-01's
+    inflation k by bisection to 80% coverage of training pairs.
+  - *Population* (NULL-01 totals, TreeMap priors): post-stratified (Bechtold and Patterson 2005) on one EVALID of
+    the matching `EVAL_TYP`, Ŷ = Σ_h EXPNS_h Σ_{i∈h} Σ `TPA_UNADJ`·`ADJ_FACTOR_SUBP|MICR`·x, with its stratified
+    variance.
@@ -827 +827 @@ §14.8 gates
 | GATE-GROW-HOLDOUT-01 | Reconciliation (real data) | M1 [month 6] | Time-split FIA, planted loblolly (`STDORGCD = 1`, `FORTYPCD = 161`), multi-state Gulf South (TX, LA, MS, AL), pinned `POP_EVAL` snapshot. The training cut holds only evaluations published by its as-of date (per-state lags: P2 §10.4). Strata: two weather epochs on the Daymet water-balance index below, frozen before any holdout is read. PASS if pooled 80% coverage (n_eff ≥ 200) is in [0.72, 0.88] and each epoch (n_eff ≥ 100) is in [0.70, 0.90] | Pooled: P(in band \| 0.80) = 0.996, \| 0.65 = 0.021, \| 0.95 < 0.001. Per epoch at n_eff = 100: P(in band \| 0.80) = 0.992, \| 0.65 = 0.173. Union bound: P(PASS \| 0.80) ≥ 0.979; P(PASS \| 0.65) ≤ 0.021. n_eff = 200 needs ≈ 380 pairs in ≥ 38 counties at 10 per county and ICC 0.1 [U] (X-B2-4) |
+| GATE-GROW-FIAEST-01 | Parity (real data) | M1 [month 5] | TX, LA, MS, AL × {timberland area; planted-loblolly growth, mortality, removals}: within 0.1% of EVALIDator [U: lab lane] on totals, 1% on SEs. Planted: a pair in two EVALIDs enters once; a mixed plot's BA; a 7.1-year pair's survival | Deterministic; 16/16 and 3/3 |
````

### C07 — KILL-GROW-COST trigger and stale reference numbers (§14.4, §14.8)

**Rationale (priority 1).**
- **The trigger.** KILL-GROW-COST fires at c_rec > 300 ns, justified as "11,352 world-arms × (6.45 + 2.15)
  core-s ≈ 27.1 core-h … against the 27.12 core-h cap". That counts stepping and bucking only. GATE-GYM-COST-01
  caps the whole request (BD-262: "its V_cont tables included"), and P4's W_request adds (1 + d) and
  M = 1,892 tables.
- **The arithmetic.** At 300 ns the request is 33.5 core-h even with t_score = t_fixed = 0, so M1 passes a kernel
  that M2 must fail. The cap is reached at 220.7 ns (d = 0.10) or 234.8 ns (d = 0.05). At 100 ns the request is
  17.4 core-h (DERIVATION, `r3p3a_numbers.py`).
- **Agreement with the P4 reviewer.** R3_CROSS_PART item 9 says the inputs stand, and I agree; this change is
  about the threshold.
- **Stale numbers.** §14.4 still has P4's R1 reference (391; 9,384; 11.21; 359). The current values are
  n = 473: 11,352 world-arms, 13.56 core-h, 434 core-h of rollouts (32×).

````diff
@@ -667 +667 @@ §14.4 cost
-  - **Reference request** (P4 §27.14: n = 391, C = 4, A = 6, H_max = 43): 9,384 world-arms, 11.21 core-h of
+  - **Reference request** (P4 §27.14, §27.20: n = 473, C = 4, A = 6, H_max = 43): 11,352 world-arms, 13.56 core-h of
     physics at these values.
@@ -670 +670 @@ §14.4 cost
-    on 36 cores at H = 30, 138 s at H = 43. One per world-arm of the reference request would be 359 core-h, 32×
+    on 36 cores at H = 30, 138 s at H = 43. One per world-arm of the reference request would be 434 core-h, 32×
@@ -881 +881 @@ §14.8 KILL-GROW-COST
-- **KILL-GROW-COST.** At M1, trigger if COST-01a measures c_rec > 300 ns per record-year. At 300 ns, the reference
-  request uses 11,352 world-arms × (6.45 + 2.15) core-s ≈ 27.1 core-h at H_max = 43, against the 27.12 core-h cap.
-  At 1 µs it uses 74.6 core-h (DERIVATION, `planning/repro/p4_r2_arith.py`). At M2, trigger on any
+- **KILL-GROW-COST.** At M1, trigger if COST-01a's terms put P4 §27.14's W_request (t_score = t_fixed = 0,
+  d = 0.10, M = 1,892) above the 27.12 core-h cap: c_rec > 220 ns at c_buck = 2.0 µs (235 ns at d = 0.05). At
+  300 ns it is 33.5 core-h, at 100 ns 17.4 (DERIVATION, `r3p3a_numbers.py`). At M2, trigger on any
````

### C08 — Growth split layering (§14.1, §14.3–§14.5)

**Rationale (priority 4).** Three edges break when the M2 splits happen as written:
1. **`StandBeliefRef` in `state`.** It sits in `state` (which stays in `fforest-growth`) but names `inventory`'s
   ids, and `inventory` moves to `fforest-belief`, which depends on growth: a back-edge. The ids, plus
   `PolicyDigest` (used by P2 §7 and §16, defined in §27), are cross-section join keys, so they belong in
   `fforest-core::ids`; `StandBeliefRef` moves into `inventory`.
2. **Card types in `families`.** `ResponseCard`, `ResponseForm`, `ValidityBox` and `TreatmentKind` sit in
   `families`, but the `cards` reader (→ `fforest-cards`) returns them, a cycle once `families` uses cards. They
   move into `cards`.
3. **The `ValidityBox` name.** §14's `ValidityBox` is the plan's only definition, yet P2 §8.4's `ConversionCard`
   and §17, §18 and §32 use the name for other domains. Renaming §14's box to `GrowthValidityBox` frees it for P2.

INV-GROW-16 also grows to cover the M2 crates above growth.

````diff
@@ -304 +304 @@ §14.1 module table
-| `families` | `GrowthModel`; axis registry; members: M-FVS-SN lift first (ADR-GROW-11), then M-FIA, M-FVS-PN/WC, M-ORG for OC/OP, 3-PG-lite modifier; validity boxes; response-card application | M0 | — |
+| `families` | `GrowthModel`; axis registry; members: M-FVS-SN lift first (ADR-GROW-11), then M-FIA, M-FVS-PN/WC, M-ORG for OC/OP, 3-PG-lite modifier; response-card application | M0 | — |
@@ -308 +308 @@ §14.1 module table
-| `cards` | card-corpus reader (taper, defect, allometry, site index, survival, response, log rules) | M0 | crate `fforest-cards` at M2 |
+| `cards` | card-corpus reader (taper, defect, allometry, site index, survival, response, log rules) and the card types it returns | M0 | crate `fforest-cards` at M2 |
@@ -472 +472 @@ §14.3 ADR-GROW-11
-    explicit DBH, BA and SDI ceilings in its `ValidityBox`, set from the member's fitting support
+    explicit DBH, BA and SDI ceilings in its `GrowthValidityBox`, set from the member's fitting support
@@ -531 +531 @@ §14.4 state, cards, families
-pub struct StandBeliefRef { pub stand: StandId, pub cut: EvidenceCutId, pub spec: SpecHash,
-                            pub set: RealizationSetId }                        // §15 RegimeColumn input
+// fforest-growth::cards (→ fforest-cards at M2): the types its reader returns; families imports them.
+pub enum TreatmentKind { SitePrep, Herbicide, FertilizeNP, Genetics, PlantingDensity, Thin, Prune }
+pub struct GrowthValidityBox { pub site_index: Interval, pub age_y: Interval, pub dbh_in_max: f32,
+    pub ba_ft2_ac: Interval, pub sdi_max: f32,          // explicit ceilings (ADR-GROW-11; OPEN-GROW-17)
+    pub release: ReleaseHull,                           // joint (ΔBA, ΔPBAL) seen in the support (MOR C072)
+    pub regimes: RegimeClassSet, pub climate: ClimateClassSet, pub support: SupportRef }
+pub struct ResponseCard { pub treatment: TreatmentKind, pub form: ResponseForm, pub band: Interval,
+    pub duration_y: u16, pub validity: GrowthValidityBox, pub source: SourceRef, pub evidence: EvidenceClass }
+pub enum ResponseForm { DdsMultiplierPath(Vec<(u16, f32)>), HtMultiplierPath(Vec<(u16, f32)>),
+                        SiteIndexShift(f32), SurvivalShift(f32), MaxDensityShift(f32) }
 // fforest-growth::families
 pub enum FluxAxis { DiameterGrowth, HeightGrowth, BackgroundMortality, MaxDensity, Ingrowth,
                     Response(TreatmentKind), Climate }
-pub enum TreatmentKind { SitePrep, Herbicide, FertilizeNP, Genetics, PlantingDensity, Thin, Prune }
@@ -542 +542 @@ §14.4 families
-                        pub validity: ValidityBox, pub card: CardRef, pub evidence: EvidenceClass }
+                        pub validity: GrowthValidityBox, pub card: CardRef, pub evidence: EvidenceClass }
@@ -546 +546 @@ §14.4 families
-pub struct ValidityBox { pub site_index: Interval, pub age_y: Interval, pub dbh_in_max: f32,
-    pub ba_ft2_ac: Interval, pub sdi_max: f32,          // explicit ceilings (ADR-GROW-11; OPEN-GROW-17)
-    pub release: ReleaseHull,                           // joint (ΔBA, ΔPBAL) seen in the support (MOR C072)
-    pub regimes: RegimeClassSet, pub climate: ClimateClassSet, pub support: SupportRef }
 pub struct ValidityReport { pub out: Vec<(MemberId, u32)>, pub out_share: Ratio }  // stand-years out (G-VBOX)
@@ -554 +554 @@ §14.4 families
-pub struct ResponseCard { pub treatment: TreatmentKind, pub form: ResponseForm, pub band: Interval,
-    pub duration_y: u16, pub validity: ValidityBox, pub source: SourceRef, pub evidence: EvidenceClass }
-pub enum ResponseForm { DdsMultiplierPath(Vec<(u16, f32)>), HtMultiplierPath(Vec<(u16, f32)>),
-                        SiteIndexShift(f32), SurvivalShift(f32), MaxDensityShift(f32) }
 pub struct WorldDraw { pub r: RealizationIdx, pub members: AxisSelection, pub params: ParamVecRef,
@@ -567 +567 @@ §14.4 inventory
 // fforest-growth::inventory (crate fforest-belief at M2)
+// RealizationSetId, EvidenceCutId, SpecHash and PolicyDigest compile into fforest-core::ids (§16, §19, §21 join).
+pub struct StandBeliefRef { pub stand: StandId, pub cut: EvidenceCutId, pub spec: SpecHash,
+                            pub set: RealizationSetId }                        // §15 RegimeColumn input
@@ -713 +713 @@ §14.5 INV-GROW-16
 - **INV-GROW-16 Physical core.** No `fforest-growth` type names a price, LEV or carbon protocol (ADR-GROW-13);
-  `xtask` checks it has no dependency edge to `fforest-market` or `fforest-carbon`.
+  `xtask` checks it has no edge to `fforest-market`, `fforest-carbon` or a higher M2 crate, and `fforest-cards`
+  none to it.
````

### C09 — Regime compile semantics: observed triggers and flip search (§15.4, §15.5)

**Rationale.**
- **Observed triggers (priorities 1 and 3).** `RegimeColumn.events` are "actions actually triggered in this draw".
  If an `Observed` trigger (thin when BA ≥ x) reads the draw's own state, every contingent regime gets a free,
  perfect, continuous cruise. That inflates exactly the state-contingent regimes the owner most wants to value,
  and it contradicts §14.7, which charges for measurements. The fix simulates the source through the one operator
  at its cadence and charges its cost.
- **Flip search (BD-184).** It has no stated algorithm; this states one.

````diff
@@ -1059 +1059 @@ §15.4 FlipQuantity
 pub enum FlipQuantity { AgeGross, MortalityK, ResponseBand }                       // `regime flip` (§15.7)
+// Search: AgeGross in closed form (§15.1); MortalityK by 40-step bisection on k ∈ [0.1, 10] for a sign change of
+// the paired mean; ResponseBand at both band ends. No sign change in range: "> 10" or "< 0.1".
@@ -1084 +1084 @@ §15.5 invariants
 - **INV-REG-2 Observable triggers.** A trigger reads only actor-accessible observations at availability time.
   A trigger on truth or on an unobserved quantity is refused; in the gym it counts as a sealed-truth access
   attempt (§27).
+- **INV-REG-8 Simulated observations.** In compile, an `Observed` trigger reads an observation simulated from the
+  draw's state by its source's `ObservationOperator` (Philox key: column, step, epoch), at the source's cadence
+  and `max_vintage_d`, and its cost enters as a `CashEvent`; reading the state itself is a free perfect cruise.
````

### C10 — Sustained-yield claim (§16)

**Rationale (priorities 2 and 3).**
- **The cited home does not exist.** §25.3 class (1) flags "harvest > 1.10 × §16's sustainable-yield claim",
  G-QOE-1 runs it, and BD-522 plants a fixture against it. §16 defines no such claim.
- **What it is.** It is also the owner's most basic long-run number: the largest even flow without drawing down
  inventory.
- **How it is computed.** Existing machinery gives both ends: the verified `RationalDualCheck` bound on max h, and
  a checked plan found by bisection. The definition sits in the type's comment to avoid a second paragraph.

````diff
@@ -1175 +1175 @@ §16.1 owns
-  checker; the separability certificate; the solver posture; and the `PlanCertificate` receipt. Crate
+  checker; the separability certificate; the solver posture; the `PlanCertificate` receipt; and the
+  sustained-yield claim §25.3 reads. Crate
@@ -1294 +1294 @@ §16.4 types
 pub struct RowCheckReceipt { pub plan: PolicyDigest, pub rows: u32, pub violated: Vec<RowId>, pub checker: Digest32 }
+// Sustained yield (§25.3): the largest even flow h with a checked plan (harvest ≥ h every year and draw, ending
+// inventory ≥ opening, every legal row); hi = verified bound on max h, lo = best of 20 bisection probes on [0, hi].
+pub struct SustainedYieldClaim { pub problem: Digest32, pub product: Option<ProductClass>, pub lo: Qty,
+    pub hi: Qty, pub per_draw: [Qty; 3] /* P10, P50, P90 */, pub plan: Digest32 }   // a capacity claim, not a forecast
@@ -1345 +1345 @@ §16.7 verbs
 | `fforest schedule diff` | `<cert-a> <cert-b>` | changed units, rows and objective terms | M2 |
+| `fforest schedule yield` | `--problem <p.toml> --product <p>\|all` plus §29 async job flags | `SustainedYieldClaim` | M2 |
@@ -1369 +1369 @@ §16.8 gates
     misdisposition rate is 4.9%.
+- **GATE-SCHED-YIELD-01 (Known answer, M2).** On 6 enumerable instances the enumerated maximum h* lies in
+  [`lo`, `hi`] with h* − lo ≤ 2⁻²⁰·hi, in exact rationals; 6/6 required.
````

### C11 — NVEL R8 gated on OPEN-GROW-13 (§14.3, §14.9)

**Rationale (priority 1).** ADR-GROW-11 lifts "NVEL R8 volumes and taper", and BD-155 tests them. But the same ADR
says embedded third-party components are not lifted until OPEN-GROW-13's audit, and BD-106 records NVEL under
that carve-out, so the M0 lift depends on an owner decision that may not come by M0. The fail-closed fallback is a
clean-room member of the published R8 profile models, parity-checked by ORACLE-01. Line 923 also drops its ADJ tag
(C22's rule).

````diff
@@ -462 +462 @@ §14.3 ADR-GROW-11
-  `sn/regent.f:6-12`), bark, crown and height equations, and NVEL R8 volumes and taper. FVS runs only as a
+  `sn/regent.f:6-12`), and bark, crown and height equations. NVEL R8 volumes and taper are lifted only once
+  OPEN-GROW-13 clears NVEL (BD-106's carve-out); until then a clean-room R8 profile member (Clark et al. 1991,
+  GTR SE-282 [U]) serves, checked by ORACLE-01. FVS runs only as a
@@ -923 +923 @@ §14.9 OPEN
-| OPEN-GROW-13 | FVS third-party-component audit (`license.txt:14-20`) and a Linux build receipt (E286 narrowed; ADJ X7 r9) | Owner | M0 | FVS used only as an oracle outside every graph; embedded third-party components not lifted; no FVS-derived binary redistributed |
+| OPEN-GROW-13 | FVS third-party-component audit (`license.txt:14-20`) and a Linux build receipt (E286 narrowed) | Owner | M0 | FVS used only as an oracle outside every graph; embedded third-party components, NVEL included, not lifted (R8 volumes from the clean-room member); no FVS-derived binary redistributed |
````

### C12 — Observation likelihoods and the reconciliation rule (§14.4)

**Rationale (priorities 1 and 2).** `log_lik` drives assimilation, VOI and reconciliation, but no likelihood is
stated (BD-161, BD-176). A fresh agent would invent one, and the sealed sensor and the real-data likelihood could
drift, which INV-GROW-7 exists to prevent. This states the standard horizontal-point-sampling count model
(expected count = BA/BAF), the DBH error model with the world draw's cruiser bias, scale tickets, and a log-ratio
design whose rank makes REF-704 a computable test. β_c and β_conv are the log biases of cruise volume and of the
volume-to-tons conversion, so cruise tons over ticket tons carries both.

````diff
@@ -639 +639 @@ §14.4 after the operator table
 | Treatment record | applies a response card | state transition | inherits the card's class |
+
+- **Likelihoods** (`simulate` and `log_lik` share parameters, INV-GROW-7). Cruise counts per species × 1-in class
+  k: negative binomial, mean TPA_k·b_k/F at a BAF-F prism point (b_k: BA per tree) or TPA_k·a on an a-acre plot.
+  Tallied DBH: dbh·(1 + β_d) + N(0, σ_d²), β_d the world's cruiser bias; heights lognormal. Scale tons:
+  N(volume × green density × (1 + β_mc), σ_t²). Reconciliation per lot, with β_c and β_conv the log biases of cruise
+  volume and conversion: ln(cruise tons/tickets) = β_c + β_conv + ε, ln(cruise/stem volume) = β_c + ε′,
+  ln(card/sample density) = β_conv + ε″. A rank-deficient design is 704, naming the row that restores rank.
````

### C13 — Growth forms stated in the plan (§14.3, §14.4)

**Rationale (priorities 1 and 2).** The DDS equation is specified only by the FVS source (BD-154). Stating the
form, with PLTB and PNTBL as b7 and b8, makes the lift reviewable; the coefficients stay [U] until read at the pin.
The 3-PG-lite modifier has no form (BD-170). The standard 3-PG modifiers, normalized at the calibration climate,
make `stationary_climate_identity` true by construction.

````diff
@@ -463 +463 @@ §14.3 ADR-GROW-11
   subprocess Oracle, and `FVS-SN-Surrogate@digest` is only the KILL-GROW-LIFT fallback.
+  - **Form.** ln(DDS) = b1 + b2·ln(DBH) + b3·DBH² + b4·ln(CR) + b5·RELHT + b6·SI + b7·BA + b8·PBAL + b9·SLOPE
+    + b10·SLOPE·cos(ASP) + b11·SLOPE·sin(ASP) + FORTYPE + ECOUNIT + PLANT by species, DDS the 5-year change in
+    squared inside-bark DBH; b7 = PLTB, b8 = PNTBL [U: `sn/dgf.f:290-328, 1124-1143` at `5315d09e`].
@@ -625 +625 @@ §14.4 family table
 | Climate | stationary against a 3-PG-lite modifier (ProcessPhysiology) | same |
+
+- **3-PG-lite (clean room; forms after Landsberg and Waring 1997 [U]).** DDS multiplier m = f_T·f_θ / (f_T·f_θ
+  at the calibration climate), f_T = ((T − T_min)/(T_opt − T_min))·((T_max − T)/(T_max − T_opt))^((T_max −
+  T_opt)/(T_opt − T_min)), f_θ = 1/(1 + ((1 − r_θ)/c_θ)^n_θ), r_θ relative soil water; stationary climate: m = 1.
````

### C14 — Nonanticipativity check algorithm; G-SEP-1 home (§16.5)

**Rationale (priorities 1 and 2).** INV-SCHED-5's check has no algorithm (BD-359). Grouping draws by
observation-history digest is exact and costs O(W·T·units). G-SEP-1 is defined in §17.10 but is §16's concept, and
BD-197 already cites "a §16 G-SEP-1 receipt"; §17 then cites it (an item for P3B).

````diff
@@ -1312 +1312 @@ §16.5 INV-SCHED-5
 - **INV-SCHED-5 Nonanticipativity.** Decisions are equal across histories indistinguishable at decision time.
-  The checker verifies this.
+  The checker groups the draws at each decision time t by the digest of the observations visible at t
+  (ADR-REG-01; ScenarioIndex keys up to t). Each group must carry one action per unit; otherwise it is 154.
@@ -1318 +1318 @@ §16.5 before G-BOUND
+- **G-SEP-1 (home; §17.10 cites it).** "Jointly optimal" needs a passing every-draw checker receipt at stated
+  fixed prices, an `ExpectedOverR` rule or scenario dominance, and no `VoidCondition`.
 - **G-BOUND.** Before render, a certificate with `BoundReceipt::Absent` shows "heuristic, unbounded" with its
````

### C15 — §13 type closure and name collisions (§13.4, §13.5)

**Rationale (priorities 2 and 4).**
- **Collisions.** `UnitRef` is P2's measurement unit (§7 `ClaimCard.unit`, §8.4 `ExactQty.unit`) and §13's land
  unit. `UnitId` is §32's measurement unit and §13/§16's harvest unit. `InputRecord` is §32's card input and §13's
  source record. One name for two concepts breaks R2_RULES §3, so the §13 types are renamed.
- **Undefined types.** `RoadClass` (no variants), `AmendOp`, `LandbaseView`, `ConvergenceTable`, `GeoTolerances`
  and `Known<T>` are undefined (BD-120, BD-132, BD-140).
- **Hunks owned elsewhere.** Lines 98–99 are in C18's hunk, and §16's `UnitId` sites are in C03's.

````diff
@@ -80 +80 @@ §13.4 header
-// Shared core types (Digest32, Qty, Money, ForestTime, ClaimRef, Interval, Ratio, EvidenceClass) are P2's (§8);
+// Shared core types (Digest32, Qty, Money, ForestTime, ClaimRef, Interval, Ratio, EvidenceClass, SeasonMask, and
+// Known<T> = Is(T) | Unknown(NoEvidence | NoCrosswalkRow | OutsideMirror | Unrecorded)) are P2's (§8);
@@ -89 +89 @@ §13.4 manifest
-    pub convergence: ConvergenceTable,                  // grid north -> true north per tile
-    pub inputs: Vec<InputRecord>,                       // source, sha256, licence tier, vintage (§33)
+    pub convergence: Vec<(TileId, i32)>,                // grid north -> true north per tile, 10⁻⁴ deg
+    pub inputs: Vec<SourceInput>,                       // source, sha256, licence tier, vintage (§33)
     pub producer: Producer,                             // FforestGeo{version} | ExternalOracle{tool, version}
-    pub tolerances: GeoTolerances,                      // segmentation, snapping, distortion bound
+    pub tolerances: [u32; 3],                           // segmentation mm, snapping mm, distortion ppm
@@ -96 +96 @@ §13.4 units
-pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
+pub enum LandUnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
                    ExternalOpening(ExternalOpeningId) }  // off-property opening in the edition's band
@@ -100 +100 @@ §13.4 coverage
-pub struct Coverage { pub cell: CellRef, pub unit: UnitRef, pub area_cm2: u32 }   // Σ atoms holding `unit`
+pub struct Coverage { pub cell: CellRef, pub unit: LandUnitRef, pub area_cm2: u32 }   // Σ atoms holding `unit`
@@ -103 +103 @@ §13.4 terrain
-pub struct UnitTerrain { pub unit: UnitRef, pub slope_p50_permille: u16, pub slope_p90_permille: u16,
+pub struct UnitTerrain { pub unit: LandUnitRef, pub slope_p50_permille: u16, pub slope_p90_permille: u16,
@@ -112 +112 @@ §13.4 adjacency
-pub struct Adjacency { pub a: UnitRef, pub b: UnitRef, pub shared_edge_mm: u64, pub corner_contact: bool,
+pub struct Adjacency { pub a: LandUnitRef, pub b: LandUnitRef, pub shared_edge_mm: u64, pub corner_contact: bool,
@@ -118 +118 @@ §13.4 openings
-pub struct OpeningRecord { pub unit: UnitRef, pub opened_at: ForestTime, pub kind: OpeningKind,
+pub struct OpeningRecord { pub unit: LandUnitRef, pub opened_at: ForestTime, pub kind: OpeningKind,
@@ -123 +123 @@ §13.4 network
                          pub class: RoadClass, pub grade_permille: i16, pub season: SeasonMask }
+pub enum RoadClass { Paved, AllWeatherGravel, DrySeasonNative, Spur, OffPropertyPublic }  // §17 reads speeds
@@ -125 +125 @@ §13.4 routes, units, amendments
-pub struct RouteClaim { pub from: UnitId, pub to: MarketNodeId, pub distance: Qty,
+pub struct RouteClaim { pub from: HarvestUnitId, pub to: MarketNodeId, pub distance: Qty,
                         pub class_mix: Vec<(RoadClass, Qty)>, pub season: SeasonMask,
                         pub provenance: ProvenanceRef }  // compiled here; consumed by §17 (same fields)
-pub struct HarvestUnit { pub id: UnitId, pub stands: Vec<StandId>, pub area: ClaimRef /* area_gis */ }
+pub struct HarvestUnit { pub id: HarvestUnitId /* u32 */, pub stands: Vec<StandId>, pub area: ClaimRef /* area_gis */ }
 pub struct LandbaseAmendment { pub base: LandbaseId, pub ops: Vec<AmendOp>, pub result: LandbaseId }
+pub enum AmendOp { SplitStand { stand: StandId, by: SourceRef }, MergeStands(Vec<StandId>), AddOpening(OpeningRecord),
+    ReclassifyOpening { unit: LandUnitRef, kind: OpeningKind, evidence: EvidenceRef }, AddTerrainTile(TileId),
+    ReplaceSource(SourceInput) }                        // applied in order (ADR-LB-05)
+pub struct SourceInput { pub source: SourceRef, pub sha256: Digest32, pub tier: LicenceTier, pub vintage: Vintage }
+pub trait LandbaseView { /* stand_area, coverage, atoms, adjacency, openings, site, terrain, routes: Known<_> */ }
 ```
@@ -133 +133 @@ §13.4 coverage atoms
-  units, at most one per `UnitRef` layer; atoms partition the cell, and an atom with no units is no-data. Area:
+  units, at most one per `LandUnitRef` layer; atoms partition the cell, and an atom with no units is no-data. Area:
@@ -199 +199 @@ §13.5 INV-LB-6
-- **INV-LB-6 No coordinates outside the manifest.** Public types carry `CellRef` and `UnitRef`. Bearings, slopes
+- **INV-LB-6 No coordinates outside the manifest.** Public types carry `CellRef` and `LandUnitRef`. Bearings, slopes
````

### C16 — §16 type closure (§16.4)

**Rationale (priority 2).** BD-350 tests the §16.4 types, yet 14 of their field types are defined nowhere in the
plan (grep over `plan_after_R2.md`), so FMT-PLANCERT-1 cannot be laid out. `ObjectiveSpec`, `ObjectiveRule` and
`VoidCondition` come from C03 and C04.

````diff
@@ -1289 +1289 @@ §16.4 types
 pub enum BoundScope { FullRelaxation, RestrictedSlate { slate: Digest32 } }   // never conflated
+pub struct RowId(pub u32); pub struct ResourceId(pub u32); pub struct BudgetLineId(pub u32);
+pub struct LimitRef { pub mandate: Digest32, pub line: u32 }   // §28
+pub enum PriceBasis { Fixed { deck: Digest32 }, QuoteBook { snapshot: Digest32 } }   // QuoteBook: §17
+pub enum Backend { ExactEnumeration, FsciMilp, RelaxAndRepair, HighsLab }
+pub struct PinRef { pub krate: String, pub version: String, pub commit: Option<String> }
+pub enum SolverStatus { Optimal, Feasible, Infeasible, TimeCap, MemCap, NodeCap, Error(String) }
+pub enum BoundAbsent { AboveQualifiedScale, SolverNoBound, DualCheckFailed, TileUnbounded, TimeCap }
+pub struct ScenarioCoverage { pub family: ScenarioFamilyRef, pub draws: u16, pub covered: u16 }
+pub enum Omission { Unit(HarvestUnitId, RefusalRef), Row(RowId, RefusalRef) }
+pub struct ObjectiveBreakdown { pub total: Money, pub by_unit: Digest32, pub by_r: Digest32, pub slack: Money }
````

### C17 — §14 type closure (§14.4)

**Rationale (priority 2).** `ProductClass`, `ProductVec`, `ObsBiasDraw`, `CruiseDesign`, `Design`, `Period`,
`EnvPeriod` and `TreatmentHistory` are named in §14.4's signatures and defined nowhere. `ProductClass` is used in
§14, §16 and §19, so it should be a core registry id. BD-164 also needs the age-class width; §27.14's V_cont grid
uses 5-year classes, and this uses the same. `ParticleIdx` serves C01.

````diff
@@ -509 +509 @@ §14.4 header
 // fforest-growth::state (ADR-GROW-12). 10 buffers per world; 27 B per record.
+// ProductClass: fforest-core registry id (veneer, poles, sawtimber, chip-and-saw, pulpwood, fuel, cull; §17);
+// ProductVec = [f64; P] indexed by it, P fixed per registry version.
@@ -520 +520 @@ §14.4 state
                        pub history: TreatmentHistory }
+pub struct TreatmentHistory(pub Vec<(ForestTime, TreatmentKind, Option<Qty>)>);
+pub struct Period { pub from: ForestTime, pub years: u8 }                  // 1..=5
+pub struct EnvPeriod { pub period: Period, pub climate: ClimateDrawRef }  // on r (§21)
+pub struct ObsBiasDraw { pub cruiser: f32, pub scale_mc: f32, pub lidar: f32 }  // relative
+pub enum Design { Cruise { prism_baf: Option<f32>, plot_ac: Option<f32>, points: u16 }, Lidar, Scale, Stems }
+pub struct ParticleIdx { pub r: RealizationIdx, pub v: u8 }                // §14.7
@@ -575 +575 @@ §14.4 Evidence
-pub enum Evidence { CruisePlot { design: CruiseDesign, tally: TallyRef },
+pub enum Evidence { CruisePlot { design: Design, tally: TallyRef },
@@ -603 +603 @@ §14.4 roll-forward
-pub struct AgeProductCell { pub stand: StandId, pub age_class: u8, pub product: ProductClass }
+pub struct AgeProductCell { pub stand: StandId, pub age_class: u8 /* 5-y classes */, pub product: ProductClass }
````

### C18 — FMT-LB-1 really fixed-width; u64 sums; atom bytes (§13.1, §13.4, §13.5)

**Rationale (priorities 1 and 2).** FMT-LB-1 promises fixed-width rows, but `CoverageAtom.units` is a `Vec`. The
invariant already allows at most one unit per layer, so the atom fits six u32 slots: 38 B, padded to 40
(`r3p3a_lb.py`). One tile is 9.44 × 10¹² cm², and 2³² cm² is only 106 ac, so tile totals and unit areas overflow
u32. The atom table, about 22 MB at FS-1 [U: 1.2 atoms per cell], is missing from the size base rate.

````diff
@@ -30 +30 @@ §13.1 base rates
     10.4M ac 4.3–6.5 GB against 38.7–58.1 GB.
+  - Atom table (40 B fixed rows): about 22 MB at FS-1 at 1.2 atoms per cell [U] (DERIVATION, `r3p3a_lb.py`).
@@ -98 +98 @@ §13.4 CoverageAtom
-pub struct CoverageAtom { pub cell: CellRef, pub idx: u16,       // canonical: sorted by `units`
-    pub units: Vec<UnitRef>, pub area_cm2: u32 }  // ≤ 1 unit per UnitRef layer; empty = no-data; Exact class
+pub struct CoverageAtom { pub cell: CellRef, pub idx: u16,       // canonical: sorted by (cell, slots)
+    pub slots: [u32; 6], pub area_cm2: u32 }  // one per LandUnitRef layer, 0 = none; all 0 = no-data; Exact
@@ -138 +138 @@ §13.4 FMT-LB-1
 - **Persisted (FMT-LB-1).** Every table above and `LandbaseAmendment`, under one `LandbaseId` in the CAS (§12):
-  little-endian fixed-width rows sorted by key, one table per file, a BLAKE3 root over the table digests.
+  little-endian fixed-width rows sorted by key (lists as an offsets column plus a value table), one table per
+  file, a BLAKE3 root over the table digests. Sums over cells are u64 (a tile is 9.44 × 10¹² cm²).
````

### C19 — Landbase algorithms: slope and aspect, routes, unit formation (§13.4, §13.5)

**Rationale (priority 2).** Three algorithms are missing: the slope estimator behind GATE-LB-04's "slope within
1‰" (BD-138), route construction (BD-128) and the default unit formation (BD-127). This picks Horn's 3×3
estimator (the common GIS default), Dijkstra with deterministic ties, and one stand per unit unless an owner layer
or an amendment says otherwise.

````diff
@@ -150 +150 @@ §13.4 compile stage 6
   6. Derive terrain from 3DEP DEMs: 30 m everywhere, 10 m sparse tiles where an SMZ or slope rule reads it.
+     Slope and aspect use Horn's 3×3 differences (slope as tan × 1000; aspect clockwise from grid north,
+     rotated by the tile's convergence).
@@ -166 +166 @@ §13.4 compile stage 9
   9. Attach market nodes (from §19's mill universe) and compile route claims over the network plus declared
-     off-property route classes.
+     off-property route classes: Dijkstra on `length_mm` per `SeasonMask`, ties to the lower edge-id sequence.
@@ -193 +193 @@ §13.5 INV-LB-3
-- **INV-LB-3 Units.** Harvest units are whole-stand unions or compiled candidate units. Adjacency counts corner
+- **INV-LB-3 Units.** Harvest units are one stand by default, or unions from an owner layer or `MergeStands`,
+  never a kernel's. Adjacency counts corner
   contact and the rule edition's distance band. A unit with perimeter²/area above the edition's bound (default
````

### C20 — ADR justification (sweep fixes) (§13.3, §14.3, §15.3, §16.3)

**Rationale (priority 2, R2_RULES §2 and R3_RULES §1).** The 15 ADRs that fail the sweep (§3.1) have a *Why* that
is a pointer or a single clause, or a rejection with no reason. Each fix adds the shortest text that gives the
reason; where a hunk touches a line with an ADJ tag, the tag goes too (C22's rule). ADR-REG-04 also gets the
fail-closed default that BD-171 needs, because no card can exist at M0 without a named human.

````diff
@@ -47 +47 @@ ADR-LB-01
-  everywhere buys nothing and costs 9× the rows (38.7–58.1 GB at FS-3); every source raster is 30 m anyway
-  (ADJ X2). *Rejected:* a 10 m default grid; binary centre-in rasterization (p95 error 1.75–11.42% at 30 m).
+  everywhere buys nothing and costs 9× the rows (38.7–58.1 GB at FS-3); every source raster is 30 m anyway, and
+  only slope rules need 10 m slope near their thresholds. *Rejected:* a 10 m default grid; binary centre-in
+  rasterization (p95 error 1.75–11.42% at 30 m).
@@ -53 +53 @@ ADR-LB-02
-  *Rejected:* runtime CRS and coordinates in kernels (H-B1-E; suite extraction is OPEN-LB-1); collapsing ingest
-  into main before that gate.
+  *Rejected:* runtime CRS and coordinates in kernels, which tie every result to projection code (H-B1-E; suite
+  extraction is OPEN-LB-1); collapsing ingest into main before that gate, which admits parsers unproven.
@@ -70 +70 @@ ADR-LB-05
-  every world seed, receipt and PlanCertificate names a Landbase digest (INV-P5). *Rejected:* in-place edits,
+  every world seed, receipt and PlanCertificate names a Landbase digest (INV-P5), so a new digest per amendment
+  stales exactly its descendants. *Rejected:* in-place edits,
@@ -75 +75 @@ ADR-LB-06
-  GeoKeys and overviews (B1 §6.6). *Rejected:* external pure-Rust geo crates as dependencies (H-B1-D).
+  GeoKeys and overviews (B1 §6.6). *Rejected:* external pure-Rust geo crates as dependencies (H-B1-D), whose
+  graphs are far larger than this subset.
@@ -368 +368 @@ ADR-GROW-01
-  A ledger-plus-spec authority is the mining Strata pattern (`mining plan:1690-1705`). *Rejected:* the
+  With authority in ledger and spec, every projection regenerates bit-for-bit (INV-GROW-1), so no cache drifts
+  from its evidence. *Rejected:* the
@@ -400 +400 @@ ADR-GROW-04
-  orthogonal to the decision's own mechanism flux (B2 §3.7). *Rejected:* ranking on unpaired level forecasts,
+  orthogonal to the decision's own mechanism flux (B2 §3.7), so that flux must vary: one member cannot disagree
+  with itself, hence (2) and (3), and (4) keeps a card band from flipping the verdict. *Rejected:* ranking on
+  unpaired level forecasts,
@@ -407 +407 @@ ADR-GROW-06
-  at M2 and `cards` to `fforest-cards` at M2. `fit` performs no I/O and reads compiled corpora only. *Why:* the
-  spine's crate homes win (§S9), and every boundary is written from day one so each split is mechanical.
-  *Rejected:* separate crates from M0, against the spine's crate set through M1.
+  at M2 and `cards` to `fforest-cards` at M2. `fit` performs no I/O and reads compiled corpora only. *Why:* main
+  holds at most 12 crates through M1 (§S9), and `inventory` and `cards` have one consumer each until M2; their own
+  CONTRACT and no back-edges (`xtask deps`) make each split a file move. *Rejected:* separate crates from M0,
+  which spend two of the 12 slots on single-consumer modules.
@@ -483 +483 @@ ADR-GROW-11
-  - *Why:* an unbounded lift would reopen PX-05, out-of-domain growth, inside the Rust kernel (P4 §27.13;
-    tripwire §27.11). *Rejected:* a lift without the site constant, whose parity gate compares two different
-    models (X7 E-06; ADJ X7 r5); the surrogate as the primary member.
+  - *Why:* `DGCONS` and small-tree growth both move the totals ORACLE-01 compares, so only a whole lift makes
+    parity meaningful; an unbounded lift would reopen PX-05, out-of-domain growth, inside the Rust kernel (P4
+    §27.13; tripwire §27.11). *Rejected:* a lift without the site constant, whose parity gate compares two
+    different models (X7 E-06); the surrogate as primary, which matches FVS only inside its training design.
@@ -994 +994 @@ ADR-REG-01
-  that read truth would leak sealed state (INV-P1). *Rejected:* FVS keyword files as the regime language (an
-  oracle fixture format only); whole-stand yield tables as regime state (H-B2-C), which stay projections.
+  that read truth would leak sealed state (INV-P1). *Rejected:* FVS keyword files, which cannot state observation
+  vintages; whole-stand yield tables as regime state (H-B2-C), which lose the stem-level removals thinning acts on.
@@ -999 +999 @@ ADR-REG-02
-  creates (reforestation, BC free-growing) for §23 and §16 as constraints, never as costs alone. *Why:* legal
-  constraints are never priced (INV-P6). *Rejected:* obligations as penalty costs, which let a plan buy a breach.
+  creates (reforestation, BC free-growing) for §23 and §16 as constraints, never as costs alone. *Why:* an
+  illegal sequence has no lawful value, and pricing it first could let it outrank a legal one before §16 checks
+  it (INV-P6). *Rejected:* obligations as penalty costs, which let a plan buy a breach.
@@ -1007 +1007 @@ ADR-REG-03
-  (k* = 0.452), and minimax choices depend on the slate (§26). *Rejected:* rotation age as a point optimum;
-  stand-wise Faustmann with fixed stumpage as the scheduler (H-B4-A; ADR-SCHED-01).
+  (k* = 0.452), and minimax choices depend on the slate (§26). *Rejected:* rotation age as a point optimum,
+  which hides that T* moves with the table (§15.1); stand-wise Faustmann with fixed stumpage as the scheduler,
+  wrong once a row binds (H-B4-A; ADR-SCHED-01).
@@ -1010 +1010 @@ ADR-REG-04
-  refused, never simulated as zero effect. Cards default to Elicited bands. A card is `Elicited` only when a named
+  refused, never simulated as zero effect. Cards default to Elicited bands; until a named human enters one, the
+  card is an `Assumed` band, Sim only and labelled. A card is `Elicited` only when a named
@@ -1022 +1022 @@ ADR-REG-05
-  like a property of the plan (X3 A3; ADJ X3 r7). *Rejected:* undebited fixture yields in columns (145).
+  like a property of the plan (X3 A3). *Rejected:* undebited fixture yields in columns (145), which count a
+  thin's volume twice.
@@ -1232 +1232 @@ ADR-SCHED-02
-    period or earlier" precedence cannot express a regeneration lag; Model II first; pairwise-only rows.
+    period or earlier" precedence cannot express a regeneration lag; Model II first, with no measured need
+    (OPEN-SCHED-3); pairwise-only rows, for the gap above.
@@ -1246 +1246 @@ ADR-SCHED-03
-    *Rejected:* HiGHS at runtime (E034); the 1,000-block month-6 solve gate (ADJ X3 r1); pinning untagged HEAD.
+    *Rejected:* HiGHS at runtime, a C++ dependency against the suite convention (E034); the 1,000-block month-6
+    gate, whose basis reaches 2.05 GiB (§16.1); pinning untagged HEAD, which no release has vetted.
@@ -1261 +1261 @@ ADR-SCHED-06
-  scenario-specific flips are shown, never probabilities (B4 §4; OPEN-SCHED-2). *Why:* §26 can score the
-  strategic tier only as policies across conditions (ADR-DEC-02). *Rejected:* a separate decomposition design
-  (H-B4-D, merged into bounds); the contingent envelope (H-B4-E) before GATE-DEC-01; weights without a joint law.
+  scenario-specific flips are shown, never probabilities (B4 §4; OPEN-SCHED-2). *Why:* a plan that differs
+  across histories not yet distinguishable uses future information, frozen families stop picking scenarios after
+  seeing results, and without a joint law there is no probability to weight by. *Rejected:* a separate
+  decomposition design (H-B4-D), which duplicated §16.8's bounds; the contingent envelope (H-B4-E) before
+  GATE-DEC-01 shows recourse is scorable; weights without a joint law, an unregistered belief shown as a probability.
````

### C21 — Offsets: duplication, history and restatement in P3A (§13.6, §14.4–§14.9, §16.7, §16.8, §16.10)

**Rationale (R3_RULES §4: "cut duplication, history and restatement elsewhere in the part").** Each cut keeps its
content reachable in its one home:
- **Retired rows.** The four retired refusal rows (133, 137, 707, 713) are tombstones whose content lives at P5B
  §33.6 and Appendix I. A one-line note per table keeps the numbers reserved; the 707 note points at C06's
  estimator.
- **Restatements.** §14.4's t_table bullet restates P4 §27.14's grid and arithmetic; COST-01a's (1) restates
  §14.4's c_rec scope; INV-GROW-4's last sentence restates ADR-GROW-11; §16.7's U-114 example repeats §13.7's;
  KILL-SCHED-SOLVE repeats UA-FSCI-1's contents from ADR-SCHED-03; §16.10's last bullet restates INV-SCHED-7.
- **History.** SKILL-01's 400-replicate sentence and its two "replaces GATE-GROW-FAMILY-01" notes are the history
  of a retired gate that ADR-GROW-09 already rejects with its reason. Closed OPEN-GROW-14 keeps a one-cell row,
  because the §42 index still cites it.

````diff
@@ -222 +222 @@ §13.6 refusals
-| FFOREST-REF-133 | Retired | sub-radius join → P2 FFOREST-REF-120 (§9.5); plot-to-lidar, NAIP, pixel or parcel match → P5B FFOREST-REF-252 (§33.6) | as those codes state | 3 (120); 7 (252) |
@@ -226 +226 @@ §13.6 refusals
-| FFOREST-REF-137 | Retired | area certification or real-data gate on an oracle-lane Landbase → P5B FFOREST-REF-259 (§33.6) | recompile with `fforest-geo` after GATE-GEO-01/02 | 8 (259) |
 | FFOREST-REF-138 | TerrainSubgridMissing | a slope-governed rule needs 10 m terrain that was not compiled | `fforest landbase amend <id> --ops <terrain.toml>` adds a sparse terrain tile | 3 domain-law refusal |
+
+133 and 137 are retired: sub-radius joins are P2's 120, imagery or parcel matches P5B's 252, and oracle-lane certification is P5B's 259 (Appendix I).
@@ -663 +663 @@ §14.4 cost
-  - **t_table**, one V_cont table per truth member: G × (R × H_c × c_rec + R × K × c_buck), with G cells, H_c
-    continuation years and K harvest ages bucked per cell, from the task's `ContinuationSpec` (P4's grid: G = 975,
-    H_c = 60, K = 9). At planning values t_table = 975 × (1.2 ms + 3.6 ms) = 4.68 s, an upper bound: price classes
-    share one physics step, and stepping 195 physics cells gives 3.74 s. M × t_table is P4's term.
+  - **t_table**, one V_cont table per truth member on P4 §27.14's grid: 4.68 s at planning values (3.74 s when
+    price classes share one physics step). M × t_table is P4's term.
@@ -686 +686 @@ §14.5 INV-GROW-4
 - **INV-GROW-4 No extrapolation.** A member outside its validity box contributes no draw and the renormalization
-  is logged. If every member of an axis is outside, the result is refused, never extrapolated. The box includes
-  explicit DBH, BA and SDI ceilings and joint BA/PBAL release limits, whatever the member's own bounding does
-  (ADR-GROW-11).
+  is logged. If every member of an axis is outside, the result is refused, never extrapolated (box: ADR-GROW-11).
@@ -746 +746 @@ §14.6 refusals
-| FFOREST-REF-707 | Retired | raw FIA tree rows summed across evaluations, or a query without `EVALID` (E254) → P5B FFOREST-REF-257 FiaEvalidAggregationError (§33.6) | select one EVALID, or use the population estimator | 3 (257) |
@@ -752 +752 @@ §14.6 refusals
-| FFOREST-REF-713 | Retired | FIA forecast resolved against an unpinned snapshot → P5B FFOREST-REF-258 VintageOrRevisionConflict (§33.6), also at fit-corpus construction: a `FiaPairCorpus` needs its `POP_EVAL` hash | resolve against the pinned first-publication `snapshot_sha256` of the target EVALID | 6 (258) |
@@ -756 +756 @@ §14.6 note
 130, 701 and 711 fire in place of P2's generic 101 ConservationResidual (§9.5), never beside it.
+707 and 713 are retired: EVALID mixes are P5B's 257 (fix: one EVALID or §14.1's estimator), and unpinned snapshots, at resolution or corpus build, are P5B's 258.
@@ -825 +825 @@ §14.8 GATE-GROW-COST-01a
-| GATE-GROW-COST-01a | Performance (world scale) | M0 [month 3] | Measures P4 §27.14's per-record terms on the reference host, at R_s = 1, with no stepped continuation. (1) c_rec, truth stepping with the per-cycle DBH sort, stand BA/SDI, `lift::det` transcendentals, `StepWitness` and slab rebuilds: ≤ 100 ns per record-year. (2) c_buck ≤ 2.0 µs per bucked stem, so t_buck ≤ t_step at 1.5 buckings per record per 30 y. (3) t_table ≤ 4.68 s per truth member on P4's reference V_cont grid. (4) ≤ 32 B per record, measured (OPEN-GROW-16). Scaling: the 800-arm FS-1 kernel slice (80 worlds × 5 classes × 2 arms, H = 30) ≤ 120 s on 36 cores | The slice is 2,400 core-s, 66.7 s at ideal scaling, so the cap needs parallel efficiency ≥ 0.556. Whole requests are P4's GATE-GYM-COST-01 (M2) |
+| GATE-GROW-COST-01a | Performance (world scale) | M0 [month 3] | Measures P4 §27.14's per-record terms on the reference host, at R_s = 1, with no stepped continuation. (1) c_rec, with everything §14.4 lists: ≤ 100 ns per record-year. (2) c_buck ≤ 2.0 µs per bucked stem, so t_buck ≤ t_step at 1.5 buckings per record per 30 y. (3) t_table ≤ 4.68 s per truth member on P4's reference V_cont grid. (4) ≤ 32 B per record, measured (OPEN-GROW-16). Scaling: the 800-arm FS-1 kernel slice (80 worlds × 5 classes × 2 arms, H = 30) ≤ 120 s on 36 cores | The slice is 2,400 core-s, 66.7 s at ideal scaling, so the cap needs parallel efficiency ≥ 0.556. Whole requests are P4's GATE-GYM-COST-01 (M2) |
@@ -828 +828 @@ §14.8 GATE-GROW-SKILL-01 row
-| GATE-GROW-SKILL-01 | Reconciliation (real data) plus planted known answers | M1 [month 6] | Replaces GATE-GROW-FAMILY-01 (ADJ X7 r1); see below | See below |
+| GATE-GROW-SKILL-01 | Reconciliation (real data) plus planted known answers | M1 [month 6] | See below | See below |
@@ -850 +850 @@ §14.8 GATE-GROW-SKILL-01
-- **GATE-GROW-SKILL-01 (replaces the concentration gate ADR-GROW-09 rejects; ADJ X7 r1).** Three parts, all
+- **GATE-GROW-SKILL-01.** Three parts, all
@@ -862 +862 @@ §14.8 SKILL-01 3(a)
-       claim. At the 0.05 design rate, P(PASS) = 0.972 (exact binomial). In 400 simulated replicates (38
-       counties × 10 pairs, seed 20261128; DERIVATION, checked in as the gate fixture) ESS/N ≤ 0.5 held in all
-       400 while the skill test issued no claim.
+       claim. At the 0.05 design rate, P(PASS) = 0.972 (exact binomial); fixture: 38 counties × 10 pairs, seed
+       20261128.
@@ -924 +924 @@ §14.9 OPEN-GROW-14
-| OPEN-GROW-14 | Closed: weather epochs for HOLDOUT-01 use the Daymet V4 R1 interval-mean county P − PET index, split at the pair median (§14.8) | Growth maintainer with §21 | Closed | — |
+| OPEN-GROW-14 | Closed (§14.8 weather epochs) | — | Closed | — |
@@ -1347 +1347 @@ §16.7 agent view
-  `separability`, `blocked_units` and `next_actions`. For example: "unit U-114 blocked: opening history unknown →
-  `fforest landbase amend <id> --ops openings.toml` (requires_input: owner cut records), or accept the block".
+  `separability`, `blocked_units` and `next_actions`, as in §13.7's U-114 example.
@@ -1385 +1385 @@ §16.8 KILL-SCHED-SOLVE
-  unit and oracle checks until UA-FSCI-1 (sparse LP, warm start, dual bounds) lands in a pinned release.
+  unit and oracle checks until UA-FSCI-1 lands in a pinned release.
@@ -1416 +1416 @@ §16.10
-- Separability certificates hold only at fixed prices and without cross-unit state dependence.
````

### C22 — Offsets: drop review-round ADJ tags (24 lines in §13–§16)

**Rationale (R2_RULES §4 and R3_RULES §1 item 4: "removing … review history").** `(ADJ Xn rm)` tags point at the
round-1/2 adjudication files. Every decision they mark now carries its own reason in the plan (R3_RULES §1, item 3),
so the tags are review history; the adjudication files keep the trail. The hunks are generated by `r3p3a_adj.py`
from the extract, so each `-` line is verbatim. Lines that other changes already edit drop their tag inside those
changes (C06 line 315, C11 line 923, C20 lines 48, 485, 1022 and 1246, C21 lines 828 and 850). This change is
separable: rejecting it costs about 0.3 KB of budget.

````diff
@@ -57 +57 @@
-  `fforest-geo` matures in parallel, off the M0 gate (ADJ X4 r7). *Why:* geometry was the M0 critical-path risk
+  `fforest-geo` matures in parallel, off the M0 gate. *Why:* geometry was the M0 critical-path risk
@@ -65 +65 @@
-  spread needs slope (ADJ X2; X3 §4), and M-FVS-SN's `DGCONS` reads the stand's slope, aspect vector terms and
+  spread needs slope (X3 §4), and M-FVS-SN's `DGCONS` reads the stand's slope, aspect vector terms and
@@ -151 +151 @@
-     MVC-0 (M0–M1) is DEM-only; lidar point clouds and the canopy height model enter with MVC-1 (ADJ X4 r7).
+     MVC-0 (M0–M1) is DEM-only; lidar point clouds and the canopy height model enter with MVC-1.
@@ -185 +185 @@
-| Point clouds | MVC-1 onward: LAS 1.4 reader lifted from `fmine-io/src/las.rs` for small tiles | Lidar/CHM in MVC-0 (ADJ X4 r7); raw LAZ in-graph (OPEN-LB-2) |
+| Point clouds | MVC-1 onward: LAS 1.4 reader lifted from `fmine-io/src/las.rs` for small tiles | Lidar/CHM in MVC-0; raw LAZ in-graph (OPEN-LB-2) |
@@ -266 +266 @@
-- **Milestone exit (M0).** The wedge (`Analog-SabinePine-01`) runs on an oracle-lane Landbase by Month 2
-  (ADJ X4 r7).
+- **Milestone exit (M0).** The wedge (`Analog-SabinePine-01`) runs on an oracle-lane Landbase by Month 2.
@@ -273 +273 @@
-| OPEN-GEO-TIFF | Admit the `tiff` crate inside the ingest closure only? (ADJ X2.) Only `tiff-0.11.3` is in the local cargo cache; no other geo crate is (X-B1-16). Owned here; P5A §31 cites it | Owner | M0, week 4 | Own minimal GeoTIFF/COG reader (ADR-LB-06) |
+| OPEN-GEO-TIFF | Admit the `tiff` crate inside the ingest closure only? Only `tiff-0.11.3` is in the local cargo cache; no other geo crate is (X-B1-16). Owned here; P5A §31 cites it | Owner | M0, week 4 | Own minimal GeoTIFF/COG reader (ADR-LB-06) |
@@ -313 +313 @@
-  `fit` reads only that corpus (ADJ X7 r6, r8). FVS has Oracle posture: it runs only as a subprocess, from a
+  `fit` reads only that corpus. FVS has Oracle posture: it runs only as a subprocess, from a
@@ -336 +336 @@
-  - **FACT (E286 closed; ADJ X7 r9).** FVS is U.S. public domain, with embedded third-party open-source
+  - **FACT (E286 closed).** FVS is U.S. public domain, with embedded third-party open-source
@@ -378 +378 @@
-  that share FIA-derived data (ADJ X7 r4). FVS runs only as an offline oracle. *Why:* the snt01 thinning gain
+  that share FIA-derived data. FVS runs only as an offline oracle. *Why:* the snt01 thinning gain
@@ -387 +387 @@
-  only in single-stand studies and diagnostics (ADJ X7 r2). Ownership totals join on r and are never sampled
+  only in single-stand studies and diagnostics. Ownership totals join on r and are never sampled
@@ -391 +391 @@
-  extends the direction numbers (ADJ X7 r3). *Why:* common-mode bias is 99.9% of ownership-scale variance
+  extends the direction numbers. *Why:* common-mode bias is 99.9% of ownership-scale variance
@@ -443 +443 @@
-  variance-inflated single member on a frozen FIA panel (GATE-GROW-SKILL-01; ADJ X7 r1). *Why:* with two members
+  variance-inflated single member on a frozen FIA panel (GATE-GROW-SKILL-01). *Why:* with two members
@@ -654 +654 @@
-- **Cost (DERIVATION; B2 §6.12, X-B2-5 §6, ADJ X7 r2).** P4 §27.14 owns the request workload W_request, its
+- **Cost (DERIVATION; B2 §6.12, X-B2-5 §6).** P4 §27.14 owns the request workload W_request, its
@@ -692 +692 @@
-  recorded and reported, and does not by itself block certification (ADJ X7 r4). Beyond H_cal, levels carry
+  recorded and reported, and does not by itself block certification. Beyond H_cal, levels carry
@@ -830 +830 @@
-| GATE-GROW-RECON-01 | Known answer (sealed worlds) | M1 [month 6] | Three probes. (1) Recover a planted +8% cruise bias within ±3% from 40 harvested stands with re-cruise. (2) Return FFOREST-REF-704 when a growth bias is also planted and no separating measurement exists. (3) Plant a cruise bias together with a systematic moisture/SG conversion bias: return FFOREST-REF-704 when only re-cruise and scale tickets exist, and recover both only when stem-volume or moisture-basis samples are supplied (ADJ X7 r7) | (1) P = 0.961 at n = 40 (0.856 at n = 20); 40 FS-1 stands ≈ 0.45 years of final harvests (X-B2-4). (2) and the refusal half of (3) are structural (rank of the design) and required in 100% of planted cases. The recovery half of (3) is OPEN-GROW-15 |
+| GATE-GROW-RECON-01 | Known answer (sealed worlds) | M1 [month 6] | Three probes. (1) Recover a planted +8% cruise bias within ±3% from 40 harvested stands with re-cruise. (2) Return FFOREST-REF-704 when a growth bias is also planted and no separating measurement exists. (3) Plant a cruise bias together with a systematic moisture/SG conversion bias: return FFOREST-REF-704 when only re-cruise and scale tickets exist, and recover both only when stem-volume or moisture-basis samples are supplied | (1) P = 0.961 at n = 40 (0.856 at n = 20); 40 FS-1 stands ≈ 0.45 years of final harvests (X-B2-4). (2) and the refusal half of (3) are structural (rank of the design) and required in 100% of planted cases. The recovery half of (3) is OPEN-GROW-15 |
@@ -833 +833 @@
-| GATE-GROW-CONTRAST-01 | Reconciliation across the family | M2 [month 12] | 100 stand types in 20 strata (5 regime contrasts × 4 dominant mechanisms: accretion, mortality, response, climate) × 5 types. Statistic: stratum-weighted certified-sign share. PASS ≥ 0.88, KILL < 0.75. A stratum below 3/5 is named, and its decisions render Indeterminate whatever the pooled result (ADJ X7 r7) | Beta-binomial over strata (20,000 trials, seed 20261128; DERIVATION). Within-stratum ICC ρ = 0 / 0.1 / 0.3: P(PASS \| 0.90) = 0.80 / 0.76 / 0.72; P(PASS \| 0.80) = 0.025 / 0.046 / 0.091; P(KILL \| 0.70) = 0.84 / 0.79 / 0.745. ρ comes from a pilot, and the thresholds are restated before first run if ρ > 0.3 |
+| GATE-GROW-CONTRAST-01 | Reconciliation across the family | M2 [month 12] | 100 stand types in 20 strata (5 regime contrasts × 4 dominant mechanisms: accretion, mortality, response, climate) × 5 types. Statistic: stratum-weighted certified-sign share. PASS ≥ 0.88, KILL < 0.75. A stratum below 3/5 is named, and its decisions render Indeterminate whatever the pooled result | Beta-binomial over strata (20,000 trials, seed 20261128; DERIVATION). Within-stratum ICC ρ = 0 / 0.1 / 0.3: P(PASS \| 0.90) = 0.80 / 0.76 / 0.72; P(PASS \| 0.80) = 0.025 / 0.046 / 0.091; P(KILL \| 0.70) = 0.84 / 0.79 / 0.745. ρ comes from a pilot, and the thresholds are restated before first run if ρ > 0.3 |
@@ -880 +880 @@
-  P4's GATE-GYM-SURR-01 (ADJ X4 r8, X7 r5), with the lift's ceilings and release limits; M-FIA becomes primary.
+  P4's GATE-GYM-SURR-01, with the lift's ceilings and release limits; M-FIA becomes primary.
@@ -886 +886 @@
-- **KILL-GROW-FAMILY (M1; keys on GATE-GROW-SKILL-01, ADJ X7 r1).** Fires if no family candidate earns a
+- **KILL-GROW-FAMILY (M1; keys on GATE-GROW-SKILL-01).** Fires if no family candidate earns a
@@ -993 +993 @@
-  stays replayable and hashable. *Why:* the gym scores frozen contingent policies (ADJ X1 r2), and a trigger
+  stays replayable and hashable. *Why:* the gym scores frozen contingent policies, and a trigger
@@ -1025 +1025 @@
-  the cash lines (values: §15.1; ADJ X4). *Why:* the earlier "Faustmann refuter" was a carry artefact, and an
+  the cash lines (values: §15.1). *Why:* the earlier "Faustmann refuter" was a carry artefact, and an
@@ -1189 +1189 @@
-  - **FACT (X3 L07, A5; ADJ X3).** Published `fsci-opt =0.5.1`'s `MilpResult` has no bound or gap field. The
+  - **FACT (X3 L07, A5).** Published `fsci-opt =0.5.1`'s `MilpResult` has no bound or gap field. The
@@ -1218 +1218 @@
-  so its responses enter only as C′ world conditions (ADJ X3 r3).
+  so its responses enter only as C′ world conditions.
@@ -1255 +1255 @@
-  authority (ADJ X1 r9; INV-P3). Real effects release only against signed plan lines (ADJ X5 r2). *Why:* one
+  authority (INV-P3). Real effects release only against signed plan lines. *Why:* one
@@ -1372 +1372 @@
-- **GATE-SCHED-SOLVE-01 (Performance plus Known answer, M2, months 9–12; ADJ X3 r1).**
+- **GATE-SCHED-SOLVE-01 (Performance plus Known answer, M2, months 9–12).**
````
## 3. Sweep tables

### 3.1 ADRs (31 in §13–§16)

The test is R2_RULES §2: the *Why* gives two to four sentences of reason, not a pointer, and every rejected
alternative has a one-line reason.

| ADR | Verdict | What fails | Fix |
|---|---|---|---|
| ADR-LB-01 | Fail (weak) | The *Why* does not say why 10 m terrain exists at all | C20: slope rules need 10 m slope near their thresholds |
| ADR-LB-02 | Fail | Both rejections lack reasons | C20 |
| ADR-LB-03 | Pass | — | — |
| ADR-LB-04 | Pass | — | — |
| ADR-LB-05 | Fail | *Why* is one pointer clause (INV-P5) | C20: a new digest per amendment stales exactly its descendants |
| ADR-LB-06 | Fail | The rejection is a pointer (H-B1-D) | C20: dependency graphs far larger than the needed subset |
| ADR-GROW-01 | Fail | The second *Why* sentence is a pointer (`mining plan`) | C20: regenerate-and-check reason |
| ADR-GROW-02 | Pass | — | — |
| ADR-GROW-03 | Pass | — | — |
| ADR-GROW-04 | Fail | The *Why* does not justify conditions (2)–(4) | C20 |
| ADR-GROW-05 | Pass | — | — |
| ADR-GROW-06 | Fail | *Why* is "the spine wins"; the rejection is "against the spine" | C20: crate-slot and single-consumer reason |
| ADR-GROW-07 | Pass | — | — |
| ADR-GROW-08 | Pass | — | — |
| ADR-GROW-09 | Pass | — | — |
| ADR-GROW-10 | Pass | — | — |
| ADR-GROW-11 | Fail | The *Why* justifies only the bounds, not "lifted whole" or "primary"; the surrogate rejection has no reason | C20 (also C11 and C13 for content) |
| ADR-GROW-12 | Pass (borderline) | One-sentence *Why*, but its rejection carries the reason (1.44M allocations) | — |
| ADR-GROW-13 | Pass | — | Content change in C03 |
| ADR-REG-01 | Fail | Rejections are statuses ("oracle fixture format only", "stay projections"), not reasons | C20 |
| ADR-REG-02 | Fail | *Why* is a pointer (INV-P6) | C20 |
| ADR-REG-03 | Fail | Both rejections are pointers | C20 |
| ADR-REG-04 | Pass | No fail-closed default for an M0 with no human elicitor | C20 adds the Assumed-band default |
| ADR-REG-05 | Fail | The rejection is a code (145) | C20 |
| ADR-REG-06 | Pass | — | Content change in C03 |
| ADR-SCHED-01 | Pass on form | The content is wrong under non-separable rules | C04 |
| ADR-SCHED-02 | Fail | "Model II first" has no reason | C20 |
| ADR-SCHED-03 | Fail | The E034, ADJ X3 r1 and HEAD rejections are pointers | C20 |
| ADR-SCHED-04 | Pass | — | — |
| ADR-SCHED-05 | Pass | — | — |
| ADR-SCHED-06 | Fail | *Why* is a pointer (ADR-DEC-02); all three rejections lack reasons | C20 |

New in this review: ADR-REG-07 (C02), written to the rule.

**ADRs checked 31/31** (15 fail and are fixed in C20; ADR-SCHED-01 has a content fix in C04).

### 3.2 Beads (scope: every bead whose title or done_when cites §13–§16, plus all of WP-04, WP-05 and BD-350–369)

The scope script (`beads_scope.py` on `beads/beads.tsv`) selects 103 beads. Every WP-04, WP-05 and BD-350–369 bead
is among them.

| Bead | Gap type | Plan gap | Fix |
|---|---|---|---|
| BD-120 | Undefined type; name collision | `UnitRef` (P2's measurement unit), `UnitId` (§32), `RoadClass` without variants, `InputRecord` (§32) | C15. done_when: `LandUnitRef`, `HarvestUnitId`, `SourceInput`, `RoadClass`, `AmendOp` |
| BD-121 | Plan contradiction | FMT-LB-1 says fixed-width, but `CoverageAtom.units` is a `Vec`; the sort key is undefined | C18. done_when adds `fmt_lb1_atom_fixed_width` (40 B rows) and the offsets-column layout |
| BD-127 | Algorithm missing | No default rule for unit formation | C19: one stand per unit; multi-stand only by owner layer or `MergeStands` |
| BD-128 | Algorithm missing | No route algorithm | C19: Dijkstra, ties by edge-id sequence; add test `route_dijkstra_hand_network` |
| BD-132 | Undefined type | `LandbaseView` appears only in the bead | C15 defines it; done_when unchanged |
| BD-136 | Algorithm cited only from outside | Projection formulas and the NAD83↔WGS84 Helmert parameters are not named | Name the EPSG method codes (9822 Albers, 9802 LCC 2SP, 9807 TM) and the registered Helmert parameter-set id in the CRS registry; GATE-GEO-02 is the check |
| BD-138 | Algorithm missing | No slope/aspect estimator | C19: Horn 3×3; done_when names `terrain_horn_planted_planes` |
| BD-140 | Undefined type | `AmendOp` | C15 |
| BD-150 | Layering break | `StandBeliefRef` in `state` names belief ids; the split leaves a back-edge | C08; done_when: `StandBeliefRef` in `inventory`; ids in `fforest-core::ids`; `xtask deps` covers M2 crates |
| BD-151 | Layering break; collision | Card types in `families`; `ValidityBox` is P2's name | C08; tests renamed to `GrowthValidityBox`; `fforest-cards` has no edge to growth |
| BD-154 | Algorithm cited only from outside | The DDS form exists only in FVS source | C13 states the form; done_when cites ADR-GROW-11's form plus the pinned lines |
| BD-155 | Depends on an undecided OPEN | NVEL lift against the OPEN-GROW-13 carve-out | C11; add dep BD-106; `nvel_r8_volume_*` runs on the clean-room R8 member until the audit clears |
| BD-157 | Lags the plan / wrong threshold | Logs c_rec against 300 ns | C07: "against the M1 trigger W_request ≤ 27.12 core-h (c_rec ≤ 220 ns at d = 0.10, M = 1,892)" |
| BD-161 | Algorithm missing | No likelihoods | C12; add tests `cruise_count_negbin_mean_ba_over_baf` and `simulate_loglik_same_params` |
| BD-164 | Threshold with no value | Age-class width | C17: 5-year classes |
| BD-166 | Algorithm missing | No pair de-duplication, per-acre rule or REMPER | C06; add tests `pair_once_across_evalids`, `per_acre_by_condition_prop` and `remper_read_per_pair` |
| BD-167 | Algorithm missing | "Estimation" unspecified | C06: OLS or ML with county-cluster SEs |
| BD-169 | Algorithm missing | M-FIA variable selection and forms | C06: county-blocked 5-fold CV; cloglog with REMPER offset |
| BD-170 | Algorithm missing | No 3-PG-lite form | C13: f_T and f_θ, normalized; `stationary_climate_identity` holds by construction |
| BD-171 | done_when not reachable | "Elicited band cards" need a named human, and none exists at M0 | C20 (ADR-REG-04): Assumed bands in Sim until an `ElicitationRecord` exists; test `agent_elicited_card_refused` |
| BD-172 | Algorithm missing | Variance-inflation calibration | C06: k by bisection to 80% training coverage |
| BD-176 | Algorithm missing | Joint bias model | C12: log-ratio linear model and the design-rank rule for 704 |
| BD-184 | Algorithm missing | Flip-threshold search | C09: closed form, bisection, band ends |
| BD-197 | Bead lags the plan | Cites "a §16 G-SEP-1 receipt"; G-SEP-1 is defined in §17.10 | C14 homes G-SEP-1 in §16.5 |
| BD-221 | Layering break; algorithm; KA tolerance | `DecisionCardRef` in belief; the degeneracy rule; KA-6's $119.7 is the continuous-prior EVPI, while on a 64-point midpoint prior it is $119.18 (1,024: $119.66; DERIVATION, `r3p3a_ka6.py`) | C01; done_when: KA-6 "within 2.576·SE of $119.68 (about $7 at n = 4,096) on the 1,024-particle set"; `RuleIgnoresWeights` fixture |
| BD-228 | Bead lags the plan | VOI-01 has three parts | C01: parts (4)–(6) |
| BD-350 | Undefined type | 14 field types undefined | C16, C03 and C04 |
| BD-351 | Semantics missing | Checking per draw | C04 (INV-SCHED-8); test `legal_on_average_breaks_in_draw_refused` |
| BD-352 | Algorithm missing | Cut formula; ≥ rows | C05; test `component_cut_minimal_cover` |
| BD-354 | Correctness | No `NonSeparableObjective` void | C04; tests `separability_void_max_regret`, `separable_under_dominance` |
| BD-355 | Algorithm cited only from outside; contradiction | Cites `fmine-lp/CONTRACT.md:74-88`; "outward rounding" contradicts the exact rational recomputation | "U = bᵀy + Σ u_j·max(0, c_j − a_jᵀy) recomputed in exact rationals from a rounded, sign-clipped dual (ADR-SCHED-03); ≥ rows negated" |
| BD-357 | Algorithm missing | Rolling horizon and slices unspecified above 250 units | C05 relax-and-repair; tests `repair_terminates_at_hold`, `tile_bound_verified` |
| BD-358 | Layering break | Tagged by `CardTier` (§26) | C03: `ScheduleTier` |
| BD-359 | Algorithm missing | Nonanticipativity check | C14; test `split_history_group_refused` |
| BD-362 | Bead lags the plan | "Lagrangian … not M2 scope" | C05: the tile bound is M2 scope above 250 units |
| BD-366 | done_when not an outcome | No quantitative outcome | "PlanCertificate with a Verified `LagrangianTiles` bound and gap reported (≤ 5% [TARGET]) or a named `BoundAbsent`; 0 violated rows in every draw; wall and peak memory within the §16.7 caps" |
| BD-470 | Bead lags the plan | `TreeRecords` was renamed | `WorldTreeSlab` |
| BD-522 | Bead lags the plan; missing home | Cites the §16 sustainable-yield claim, which does not exist | C10 defines `SustainedYieldClaim` |

Passing (65): BD-106, 122, 123, 124, 126, 130, 131, 134, 135, 137, 139, 141, 142, 143, 144, 145, 146, 149, 152, 153,
156, 159, 160, 162, 163, 165, 168, 173, 174, 175, 177, 178, 179, 180, 181, 182, 185, 186, 187, 188, 189, 190, 192,
193, 202, 204, 205, 222, 256, 262, 333, 334, 338, 353, 356, 360, 361, 363, 364, 365, 367, 368, 369, 380, 472.
BD-367 and BD-368 are §21 and §23 content inside the BD-350–369 range; I checked them for layering only and found
no edge from a lower crate. BD-139, 142–145 and §36 agree on the geometry grace: "M1, grace to month 9" ends in M2.

**ADRs checked 31/31; beads checked 103/103** (38 fail, 65 pass).

Beads these changes make necessary (for the R3 bead refresh, not added here):
- a regime-search build bead and a GATE-REG-SEARCH-01 run bead (C02);
- a GATE-GROW-FIAEST-01 run bead (C06);
- a tile-Lagrangian and relax-and-repair bead (C05);
- a `fforest schedule yield` and GATE-SCHED-YIELD-01 bead (C10);
- BD-364 gains the `yield` verb.

## 4. Items for other parts

| Part | Item |
|---|---|
| P2 (§7–§8) | Host `Known<T>` (C15's definition), a generic `ValidityBox` for `ConversionCard` and §17/§18/§32 (C08 renames §14's box), and `fforest-core::ids` entries for `RealizationSetId`, `EvidenceCutId`, `SpecHash`, `PolicyDigest`, `HarvestUnitId` and the `ProductClass` registry id (C08, C17). This is the carry-forward "define shared types once" item, plus `FlipMargin`, `SeasonMask` and `PhiloxKey`, which §14–§15 use. `UnitRef` stays P2's measurement unit (C15) |
| P3B §17.10 | Cite G-SEP-1 from its new §16.5 home (C14); read `RoadClass` variants (C15); `RouteClaim.from` is now `HarvestUnitId` |
| P3B §20 | Build the `ContrastEvaluator<Money>` and price `CashEvent`s (C03); compute `ObjectiveSpec` coefficients by r for §16. Carry timing in §20.3 is inconsistent (DERIVATION, `r3p3a_faustmann.py`): wait-18 is $1,739.91 with start-of-year carry and $1,741.57 with end-of-year carry, so wait − cut is $203.05 against $204.72, and $204.72 equals the no-carry difference. The convention is off by $1.67 = 35 − 35/1.05, and the linear break moves from $20.89 to $20.91/t. State the timing once |
| P3B §26.4, §26.11 | Build the `VoiProblem` (V_now, V_late, `choose`, `reads_weights`); `VoiEstimate.card` becomes `problem: Digest32`; add `--cards`, `--ownership` and `--sizes` to `fforest decision voi`; map `CardTier` onto `ScheduleTier` (C01, C03) |
| P3C §25.3 | Class (1) now has a home (C10). Class (4) cites "§16's road plan", which does not exist and is not added here: home it in §17 or reword |
| P4 §27.14, §27.20 | GATE-GYM-COST-01 and KILL-GROW-COST now use one threshold (C07). P4's own "No change needed" note (R3_CROSS_PART item 9) concerns the inputs, which stand |
| P5A §30, §31.5 | Assign layers to the M2 crates. Proposed: claim < landbase < growth < cards? (cards must not depend on growth; C08) < belief < market (with regime) < schedule < value < gym < verify. Add the `xtask deps` rules of INV-GROW-16 (C08) |
| Lead / beads | The new verbs `fforest forest regime search` and `fforest schedule yield` join their existing clusters in `registries/verbs.toml`; the new beads listed in §3.2; the bead fixes in §3.2 |

## 5. Verification

`r3p3a_check_diffs.py` parses every ```diff block above. It checks that each `-` line and each context line occurs
verbatim as a whole line in `R3_inputs/R3_P3A.md`, and it sums the net bytes per change. Result: 170 '-' lines and 69 context lines checked, 0 not verbatim; 313 '+' lines; total net +13,741 B.
