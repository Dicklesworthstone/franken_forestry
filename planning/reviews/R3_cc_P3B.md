# R3 review of P3B (§17 woodflow, §18 mills, §19 markets, §20 valuation, §26 decisions), reviewer cc

Chunk: `planning/reviews/R3_inputs/R3_P3B.md` (101,440 B). Rules: `R3_BRIEF.md`, `R3_RULES.md`, `R2_RULES.md` §1–§3. Line numbers below are extract lines.

Scripts (stdlib, `python3 -I`):
- `$BUILD_SSD/tmp/r3p3b/repro/r3_p3b_arith.py` recomputes every number this review disputes or introduces, plus the part's existing fixtures it touches (96 checks, 0 failures). Every new number below is marked DERIVATION with its check id (N1–N16). The integrator copies it to `planning/repro/r3_p3b_arith.py` (C10 adds the pointer).
- `$BUILD_SSD/tmp/r3p3b/check_diffs.py` parses this file. It confirms that every `-` line of every diff occurs verbatim in the extract at the stated line, that no two hunks overlap, and that each change's net bytes match the summary table. Result: 23 changes, 231 `-` lines, all verbatim at their stated lines, 0 errors. The
  change data and builder are `$BUILD_SSD/tmp/r3p3b/changes_{a,b,c}.py`, `sweep.py` and `build_review.py`.
  The builder reads each `-` line from the extract rather than retyping it.

## 1. Ranked summary

| Rank | Change | Sections | Fixes | Net bytes |
|---|---|---|---|---|
| 1 | **C1** Break the S0→K→M2 cycle: project `MarketNode` from S0 DTOs, move the capacity triple to K | §17.6, §18.9, §18.10, §19.3, §19.9 | BD-105 (probe), BD-128, BD-196, BD-199, BD-370 | +1,131 |
| 2 | **C2** Make the CapitalProgram computable: financing base, one loss convention, bounds, shadow prices, a refusal | §20.4, §20.8, §20.10 | BD-522 (probe), BD-519, BD-523 | +2,604 |
| 3 | **C3** Let Layer-2 families express network clearing; specify both clearing algorithms | §19.3, §19.9 | BD-200 (probe), BD-196, BD-236; new M2 bead | +1,673 |
| 4 | **C4** Road appraisal: cost card, net-value rule, `ready_at` with a refusal, a known answer | §17.5, §17.9, §17.12, §17.14 | BD-212 (probe) | +1,177 |
| 5 | **C5** Reconciliation: a stated bound, an in-plan escrow rule, a selection rule for the separating measurement | §17.7, §17.9, §17.10, §17.11 | BD-212 (probe), BD-194 | +1,566 |
| 6 | **C6** ADR sweep §19.8 (ADR-MKT-01…07), including the probe's thin ADR-MKT-05 | §19.8 | ADR sweep; probe ADR row | +1,635 |
| 7 | **C7** ADR sweep §20.7 (ADR-VAL-01…07), including the probe's thin ADR-VAL-02 | §20.7 | ADR sweep; probe ADR row | +1,392 |
| 8 | **C8** DecisionCard headline rule, one loss convention and four dominance tests | §26.4, §26.8 | BD-220; owner value (decision-card dominance) | +1,056 |
| 9 | **C9** Type the mandate objectives the text describes, and define the IPS fields | §26.6, §26.8 | BD-522, BD-524; owner value (after-tax, per-share objective) | +1,046 |
| 10 | **C10** Correct GATE-DEC-01's CP bound (23.6%, not 23.7%) and point at the R3 repro script | §17 preamble, §26.12 | BD-225 | +37 |
| 11 | **C11** Specify the reservation-price timing kernel: grid, two-sided enclosure, state-keyed bands | §20.3, §20.8 | BD-205, BD-198; missing kernel bead; owner value (HBU and disposition timing) | +796 |
| 12 | **C12** Company score: economic return per share; KPIs defined once and kept out of the score | §26.6, §26.8 | BD-370, BD-518, BD-519, BD-524; owner value (company-tier KPIs, Goodhart) | +1,120 |
| 13 | **C13** Acquisition bid ceiling, disposition ask floor, and HBU/sale timing on the §20.3 kernel | §20.5, §20.8 | BD-520, BD-521; owner value (acquisition underwriting, HBU and disposition timing) | +923 |
| 14 | **C14** Mill fixtures in the plan: GATE-MILL-01's 16 answers, binding stage, option card, closure bound | §18.3, §18.6, §18.10, §18.13 | BD-371, BD-372, BD-373, BD-375, BD-376 | +1,324 |
| 15 | **C15** ADR sweep §17.8 (ADR-WOOD-01…09) | §17.8 | ADR sweep | +2,312 |
| 16 | **C16** ADR sweep §26.7 (ADR-DEC-01…09) | §26.7 | ADR sweep | +1,629 |
| 17 | **C17** ADR sweep §18.8 (ADR-MILL-01…07) | §18.8 | ADR sweep | +1,377 |
| 18 | **C18** Quota prices for bucking: bisection plus a Lagrangian certificate | §17.4 | BD-192 | +373 |
| 19 | **C19** GATE-MKT-03: state the registered exclusion rule (an e-process with a numeric threshold) | §19.13 | BD-206, BD-200 | +370 |
| 20 | **C20** Contract cash per state in the plan, replacing the external B4:275–277 rule | §17.3 | BD-191 | +721 |
| 21 | **C21** Define `CompSet`, the matching rule, the adjustment and the mark | §20.3, §20.8 | BD-213, BD-520 | +772 |
| 22 | **C22** Logging cost per tonne: state the machine-rate composition | §17.5, §17.9 | BD-195, BD-471 | +512 |
| 23 | **C23** One home each: drop §26.9's restated QoE table, GATE-DEC-04's restated counts and the doubled slate rule | §26.4, §26.9, §26.12 | BD-516, BD-518; size | -1,051 |
| | **Total** | | | **+24,495** |

**Budget (R3_RULES §4).** P3B's budget is +9% of the extract, 9,129 B. This review's net is +24,495 B, over by
+15,366 B. The overage goes to the items R3_RULES says never to drop. The ADR sweep (C6, C7, C15–C17) is +8,345 B:
39 *Why* paragraphs grow from one sentence to two or three. The five probe fixes (C1–C5) are +8,151 B of types,
algorithms and known answers that the beads need. Cuts are taken where the rules allow them: restated tables, counts
and rules (C23, -1,051 B) and two restated G-QOE-1 sentences (inside C12). If the integrator must cut further,
three items are owner-value features rather than fixes: C12's score prose, C13's deal-limit prose and C11's grid
prose. Their type definitions stay, because BD-205, BD-519, BD-520 and BD-524 need them. The prose can then move
into the beads' done_whens (about 2 KB), not out of the plan's outcomes.

## 2. Detailed changes

### C1. Break the S0→K→M2 cycle: project `MarketNode` from S0 DTOs, move the capacity triple to K

*Sections:* §17.6, §18.9, §18.10, §19.3, §19.9. *Fixes:* BD-105 (probe), BD-128, BD-196, BD-199, BD-370. *Net:* +1,131 B.

VALIDATION_PROBE_R2 routes BD-105 here. Three layering breaks meet at `MarketNode`:
(1) §33.8's builder (P5B, `fforest-ingest::compile`) emits `nodes: Vec<MarketNode>, events: Vec<MarketEvent>`
across the INV-SUB-1 crossing, so the ingest closure would need K's `fforest-market`; (2) §19.9's `MarketNode` (K, M0) holds `Option<CapacityTriple>`, whose
`EconomicCapRule` is defined in §18.9 `fforest-mill`, an M2 crate; (3) BD-370 creates `CapacityTriple` inside
`fforest-mill`, cementing (2). The node also has no haul cell, so §13's routes cannot say where they attach, and
`opened_at: ForestTime` cannot hold a TPO row that has no opening date. Separately, §19.3's HHI uses "economic
capacity", which needs §18 cost curves that do not exist before M2, so BD-199's M1 HHI cannot be computed.
`ProductSpec` appears 11 times in this part and is defined nowhere.

The fix keeps one direction of dependency. P5B owns plain S0 DTOs in `fforest-core::data_contract` (`AnalogMillNode`, `AnalogMillEvent`), K projects
them with `From`, and the capacity triple moves down into K with `economic: Option<..>`, set only by a T-Card at M2.
The HHI then names its capacity basis. The KA uses the BD-105 two-county fixture's numbers (0.50 + 0.50 M t/yr
sawlog, one pulp mill), so BD-105 and BD-199 share one fixture. Item for P5B: retype `AnalogMillUniverse` to the DTOs
(§4).

```diff
@@ -93,2 +93,4 @@
-- **Routes:** `RouteClaim` is §13's Landbase output, needing `MarketNode`, terrain class and `opened_at` (X3 §4;
-  ADJ X2). The economic radius is computed per product and season from E230 on that product's netback; a pulpwood
+- **Routes:** `RouteClaim` is §13.4's Landbase output (from, to, distance, class_mix, season, provenance). It reads
+  `MarketNode.haul_cell` and `opened_at` (§19.9) and §13's `UnitTerrain`; a route to a node not open on the
+  decision date is unbookable (163). The economic radius is computed per product and season from E230 on that
+  product's netback; a pulpwood
@@ -480,2 +482,1 @@
-pub struct CapacityTriple { nameplate: Rate, practical: Rate, economic: EconomicCapRule }
-pub struct EconomicCapRule { curve: CardId, steps: Vec<(u8 /* shifts */, Rate)> }  // largest step, contribution > 0
+// CapacityTriple and EconomicCapRule are fforest-market::market types (§19.9); a T-Card sets `economic`.
@@ -516,2 +517,2 @@
-- **INV-MILL-5** nameplate ≥ practical ≥ economic at every evaluated mix; dispatch and asset decisions keep their
-  own cost bases (FFOREST-REF-171, 175).
+- **INV-MILL-5** nameplate ≥ practical, and practical ≥ economic once a T-Card sets it, at every evaluated mix;
+  dispatch and asset decisions keep their own cost bases (FFOREST-REF-171, 175).
@@ -601,5 +602,10 @@
-- **Nodes.** Consume §33.8 `AnalogMillUniverse` (FMT-MILLU-1) node and event rows. Logging and trucking constrain
-  flows. Layer 3 alone includes strategic mill agents (E215, E238).
-- **Outlet concentration:** a Herfindahl index of reachable economic capacity by product within each unit's radius,
-  evaluated at the base fixed prices and again at each stress world's prices (economic capacity and radius move with
-  price), reported on every FS-1 world so a one-buyer basket is visible before a policy leans on it.
+- **Nodes.** §33.8's `fforest-ingest::compile` emits FMT-MILLU-1 rows as S0 `fforest-core::data_contract` types
+  `AnalogMillNode` and `AnalogMillEvent`; `fforest-market::market` projects them (`impl From<&AnalogMillNode> for
+  MarketNode`, likewise for events), so S0 and V never name a K type. The projection copies `haul_cell`, the §13
+  `CellId` holding the node's gate, and sets `opened_at: None` when the row has no date. Logging and trucking
+  constrain flows. Layer 3 alone includes strategic mill agents (E215, E238).
+- **Outlet concentration:** per product and unit, HHI = 10,000 × Σsᵢ², sᵢ = node i's share of capacity reachable
+  within the unit's economic radius at that world's prices (the radius moves with price). M0–M1 use `practical`
+  capacity and print `capacity_basis: practical`; from M2 the §18 cost curve supplies `economic`. KA (DESIGN): one
+  pulp mill gives 10,000; two 0.50 M t/yr sawmills give 5,000, and 10,000 once one closes. Reported on every FS-1
+  world so a one-buyer basket is visible before a policy leans on it.
@@ -694,2 +700,7 @@
-pub struct MarketNode { id: MarketNodeId, kind: NodeKind /* mill, yard, export, demand */,
-    capacity: Option<CapacityTriple>, outlets: Vec<ResidueOutletRef>, opened_at: ForestTime }
+pub struct MarketNode { id: MarketNodeId, kind: NodeKind /* Mill | Yard | Export | Demand */,
+    haul_cell: CellId /* §13 */, capacity: Option<CapacityTriple>, outlets: Vec<ResidueOutletRef>,
+    opened_at: Option<ForestTime> /* None: open at as_of, date unknown */ }
+pub struct CapacityTriple { nameplate: Rate, practical: Rate, economic: Option<EconomicCapRule> /* M2 T-Card */ }
+pub struct EconomicCapRule { curve: CardId, steps: Vec<(u8 /* shifts */, Rate)> }  // largest step, contribution > 0
+pub struct ProductSpec { class: ProductClass /* fforest-core */, species: Vec<SpeciesCode>, grade: Option<GradeId>,
+    min_sed_mm: Option<u16>, min_len_mm: Option<u32>, basis: MeasurandId }
```

### C2. Make the CapitalProgram computable: financing base, one loss convention, bounds, shadow prices, a refusal

*Sections:* §20.4, §20.8, §20.10. *Fixes:* BD-522 (probe), BD-519, BD-523. *Net:* +2,604 B.

VALIDATION_PROBE_R2 routes BD-522 here: nothing refuses an infeasible program. The deeper gaps are that a
fresh agent cannot compute the program at all. There is no financing base (opening cash, debt tranches, base
EBITDA), so `DebtToEbitdaMax`, `InterestCoverageMin` and the liquidity floor have nothing to test; `L_s` is never
defined, so "CVaR ≤ limit" has no unit; `liquidity_floor` and `Covenant::MinCash` overlap with no stated difference;
the branch-and-bound "certified objective bound" has no formula; `KpiId` is undefined; and nothing says how the
result reaches the owner.

The fix fixes one loss convention, L_s(x) = V̄₀ − V(x,s) with V̄₀ the do-nothing mean. Because the reference is a
constant, CVaR keeps translation equivariance and measures the whole program's tail. An incremental CVaR against
each scenario's own do-nothing would penalize a hedge for removing tail it did not cause. Financing becomes a
candidate kind, so debt competes with assets for the budget, which is how an owner actually maximizes per-share
cash. KPIs enter as constraints and leave as shadow prices. Prices typed into the objective would mix a non-cash
proxy into U. Shadow prices are labelled discrete re-solves, because binary programs have no exact dual.
FFOREST-REF-157 is proposed from the free 100–199 codes (P3B's 160–199 block is full; 112, 139, 157–159 are free).
The lead must allocate it (§4). DERIVATION for N8 is `r3_p3b_arith.py`.

```diff
@@ -840,8 +840,21 @@
-- **CapitalProgram.** On §21 joint scenarios, maximize Σw_s U(x,s) over feasible binary bundles. Check budget,
-  dated liquidity and covenants on all registered required paths; §22.6 excludes incompatible rights (124).
-  For loss L_s, require `min_ζ (ζ+Σw_s max(0,L_s−ζ)/(1−α))≤limit`, with unrestricted ζ, Σw_s=1.
-  Branch in canonical candidate-ID order. Prune only an infeasible prefix or one with a certified objective
-  bound; unresolved gaps return bounds only. Any ratio with undefined denominator is unavailable.
-  After-tax cash comes from §25 rule editions and EntityGraph (510 otherwise); use eligible carbon cash (§22),
-  harvest (B4:390–392); eligibility is §22's. **Winner's curse:** L12's sign is uncertain (P01:112), so a bid is
-  judged against the reference class of realized deals, not the seller's appraisal (G-CAP-REF).
+- **CapitalProgram.** On §21 joint scenarios, maximize Σw_s U(x,s) over feasible binary bundles x, U the §26.6
+  mandate objective per scenario. A `FinancingBase` fixes opening cash, debt tranches, the base EBITDA path, shares
+  and money basis; `DebtDraw`, `Refinance` and `EquityIssue` are candidates, so leverage competes for the budget.
+- **Constraints.** Budget per period. `liquidity_floor` is the owner's hard cash floor in every period of every
+  registered required path; a `Covenant` is the lender's test on its test dates. Each draw's first breach date is
+  computed and reported as breach probabilities. §22.6 excludes incompatible rights (124).
+- **Tail.** L_s(x) = V̄₀ − V(x,s), V̄₀ = Σw_s V(0,s) the do-nothing mean (§26.4 uses the same); require
+  `min_ζ (ζ+Σw_s max(0,L_s−ζ)/(1−α))≤limit`, unrestricted ζ, Σw_s=1. This is total-program CVaR.
+- **Search.** Branch in canonical candidate-ID order. A prefix's bound is its exact value plus each remaining
+  candidate's optimistic marginal value plus each declared pairwise `Interaction` bound. Prune only an infeasible
+  prefix or one bounded below the incumbent; re-simulate the final bundle jointly; unresolved gaps return bounds.
+  Any ratio with undefined denominator is unavailable.
+- **Infeasible.** If x = 0 breaches the floor, a covenant or the CVaR limit, or no bundle meets all three, return
+  FFOREST-REF-157 naming the binding constraint, its first breach date and the share of scenarios that breach.
+- **Shadow prices.** Re-solve with the budget or a `KpiConstraint` relaxed by its registered step and report
+  ΔU/Δbound as `DiscreteIncremental{step}` (KA, DERIVATION N8: U* $100.0m → $100.6m on +$1m budget, 0.6 per $);
+  an LP-relaxation dual is shown only so labelled. The result is a strategic-tier card (§26.4): do-nothing, the
+  best bundle per registered condition and the pooled best, with binding constraints.
+- After-tax cash comes from §25 rule editions and EntityGraph (510 otherwise); use eligible carbon cash (§22),
+  harvest (B4:390–392); eligibility is §22's. **Winner's curse:** L12's sign is uncertain (P01:112), so a bid is
+  judged against the reference class of realized deals, not the seller's appraisal (G-CAP-REF; §20.5 limits).
@@ -918,2 +931,2 @@
-pub enum CandidateKind { Acquire, Retain, Sell, Delay, HbuConvert, Road, Carbon, MillCapex, Intensify,
-    Easement, Buyback, Dividend }
+pub enum CandidateKind { Acquire, Retain, Sell, Delay, HbuConvert, Road, Carbon, MillCapex, Intensify,
+    Easement, Buyback, Dividend, DebtDraw, Refinance, EquityIssue }
@@ -923,6 +936,17 @@
-pub enum Covenant { DebtToEbitdaMax(Ratio), InterestCoverageMin(Ratio), MinCash(Money) }
-pub struct CvarLimit { alpha: Ratio, max_loss: Money }
-pub struct CapitalProgram { entity_graph: EntityGraphRef, candidates: Vec<CandidateId>, budget: Money,
-    liquidity_floor: Money, covenants: Vec<Covenant>, cvar: CvarLimit, kpi_prices: Vec<(KpiId, Money)>,
-    objective: MandateObjectiveRef /* §26 */, index: ScenarioIndexRef, stability: Stability }
-pub struct Stability { resamples: u32 /* 1,000 whole ScenarioIndex worlds */, key: PhiloxKey, threshold: Ratio }
+pub enum Covenant { DebtToEbitdaMax(Ratio), InterestCoverageMin(Ratio), MinCash(Money) }  // lender's tests
+pub struct CovenantTest { covenant: Covenant, tranche: TrancheId, dates: Vec<ForestTime> }
+pub struct CvarLimit { alpha: Ratio, max_loss: Money }  // loss against the do-nothing mean (§20.4)
+pub struct DebtTranche { id: TrancheId, balance: Money, rate: RateClaim, amortization: Vec<(ForestTime, Money)>,
+    maturity: ForestTime }
+pub struct FinancingBase { opening_cash: Money, debt: Vec<DebtTranche>, base_ebitda: ScenarioPathRef,
+    shares: ExactQty, basis: MoneyBasis }
+pub struct KpiConstraint { kpi: KpiId /* §26.8 */, bound: Bound /* Min(x) | Max(x) */, step: ExactQty }
+pub struct Interaction { a: CandidateId, b: CandidateId, max_gain: Money }  // declared pairwise upper bound
+pub enum ConstraintRef { Budget(u16), LiquidityFloor, Covenant(u16), Cvar, Kpi(KpiId) }
+pub struct CapitalProgram { entity_graph: EntityGraphRef, financing: FinancingBase, candidates: Vec<CandidateId>,
+    budget: Vec<(Interval<ForestTime>, Money)>, liquidity_floor: Money, covenants: Vec<CovenantTest>,
+    cvar: CvarLimit, kpi_constraints: Vec<KpiConstraint>, interactions: Vec<Interaction>,
+    objective: MandateObjectiveRef /* §26 */, index: ScenarioIndexRef, stability: Stability }
+pub struct ProgramResult { chosen: Vec<CandidateId>, value: ClaimRef, binding: Vec<ConstraintRef>,
+    shadow: Vec<(ConstraintRef, ClaimRef)>, breaches: Vec<(ConstraintRef, ForestTime, Ratio)>, card: CardId }
+pub struct Stability { resamples: u32 /* 1,000 whole ScenarioIndex worlds */, key: PhiloxKey, threshold: Ratio }
@@ -959,1 +983,2 @@
-| FFOREST-REF-191 | CandidateIncomplete | 3 | capital analyst: complete candidate |
+| FFOREST-REF-191 | CandidateIncomplete | 3 | capital analyst: complete candidate |
+| FFOREST-REF-157 | CapitalProgramInfeasible | 3 | capital analyst: relax the named constraint or add financing |
```

### C3. Let Layer-2 families express network clearing; specify both clearing algorithms

*Sections:* §19.3, §19.9. *Fixes:* BD-200 (probe), BD-196, BD-236; new M2 bead. *Net:* +1,673 B.

VALIDATION_PROBE_R2 routes BD-200 here. A `ResponseFamily` holds one supply and one demand curve, so
`Clearing::MinCostWelfare` cannot be expressed: a network clears several supply and demand nodes through haul arcs.
The family also fuses curve clearing with §19.7's own-impact rule, which has different inputs (a baseline flow and
a basket volume that no type holds; BD-236 cites them). `NotCalibrated`, `WorldConditionId`, `ReportingSupport` and
`Weighting` are undefined. `PartialEq` has no rule for curves that never cross or for S(0) > D(0). Network clearing
needs `fnx-algorithms`, which §30.6 admits only at M2, yet BD-200 is M1.

The fix is a `ResponseModel` enum with exact edge-case results, a network algorithm stated in enough detail to
build, and a two-node KAT whose discrete answer equals the continuous one (DERIVATION `r3_p3b_arith.py` N3:
S=10+0.1Q, D₁=40−0.2q₁, D₂=30−0.1q₂ with $5 haul → p=22, Q=120, q=90/30). Reporting a node price as the interval
between its marginal accepted and rejected blocks is honest about discreteness. A point "dual" would claim a
precision the blocks do not have. BD-200 keeps M1 `PartialEq`; a new M2 bead builds `MinCostWelfare` (§3.3). Item
for P5A: §30.6's fnx row must list `fforest-market::market` as a consumer.

```diff
@@ -606,6 +606,12 @@
-- **Clearing.** Partial equilibrium intersects nondecreasing supply and nonincreasing demand segments; use a
-  canonical breakpoint scan and apply a registered tie rule (least traded quantity when welfare ties).
-  Network welfare maximizes demand bid value less supply ask and haul cost via integer min-cost flow, using
-  ordered marginal blocks at the registered quantity step and a zero-flow option. Neither identifies elasticity.
-  KAT in $/t: D=40−0.2q; S=10+0.1q or 19+0.01q. Both clear at (100,20); shifting D down 4 gives
-  (86.667,18.667) or (80.952,19.810), a $1.14/t difference.
+- **Clearing.** `PartialEq` (M1) scans one supply and one demand `PiecewiseCurve` (strictly increasing quantity
+  vertices, linear between, exact rationals) in canonical breakpoint order: `Cleared{q,p}` at the first crossing;
+  `NoTrade{band: [D(0), S(0)]}` when S(0) > D(0); `CapacityBound{q_max, band: [S, D]}` when D > S at the last
+  vertex; the least traded quantity when the curves overlap on a segment. Neither clearing identifies elasticity.
+  KAT in $/t: D=40−0.2q; S=10+0.1q or 19+0.01q. Both clear at (100,20); shifting D down 4 gives
+  (86.667,18.667) or (80.952,19.810), a $1.14/t difference.
+- **Network clearing.** `MinCostWelfare` (M2, `fnx-algorithms =0.4.1`, §30.6) cuts every curve into `qty_step`
+  blocks priced at their midpoints in i64 minor units, adds a zero-cost source→sink bypass so zero trade is
+  feasible, and solves integer min-cost flow on ask + haul − bid. A node's price is the interval between its
+  marginal accepted and first rejected block. KAT (DERIVATION, `r3_p3b_arith.py` N3): S=10+0.1Q; D₁=40−0.2q₁ at
+  haul $0; D₂=30−0.1q₂ at haul $5/t. Continuous p=22, Q=120, q₁=90, q₂=30; 1 t blocks give 90/30 and node 1's
+  band [21.9, 22.1].
@@ -702,5 +708,18 @@
-pub struct PiecewiseCurve { knots: Vec<(ExactQty, Money)>, qty_step: ExactQty }
-pub enum AdjKind { Species, Grade, Dimension, Geography, Freight, Discount, Rebate, Mix, Lag }
-pub enum Clearing { PartialEq, MinCostWelfare }
-pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, supply: PiecewiseCurve,
-    demand: PiecewiseCurve, clearing: Clearing, impact: ImpactElasticityFamily, calibration: NotCalibrated }
+pub struct PiecewiseCurve { knots: Vec<(ExactQty, Money)> /* q strictly increasing */, qty_step: ExactQty }
+pub enum AdjKind { Species, Grade, Dimension, Geography, Freight, Discount, Rebate, Mix, Lag }
+pub enum Clearing { PartialEq /* M1 */, MinCostWelfare /* M2 */ }
+pub struct HaulArc { from: NodeRef, to: MarketNodeId, cost: Money, per: MeasurandId, cap: Option<ExactQty> }
+pub enum ResponseModel {
+    CurveClearing { supply: Vec<(NodeRef, PiecewiseCurve)>, demand: Vec<(MarketNodeId, PiecewiseCurve)>,
+        haul: Vec<HaulArc> /* PartialEq: one curve each, no arcs */, clearing: Clearing },
+    OwnImpact { eta: ImpactElasticityFamily, baseline_flow: ExactQty, basket_volume: ExactQty } }  // §19.7
+pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, model: ResponseModel,
+    calibration: NotCalibrated }
+pub struct NotCalibrated;  // no constructor takes a calibration claim (INV-MKT-2)
+pub struct WorldConditionId(Blake3);  // digest of the canonical §27.4 WorldCondition
+pub enum ClearResult { Cleared { q: ExactQty, p: Money }, NoTrade { band: (Money, Money) },
+    CapacityBound { q_max: ExactQty, band: (Money, Money) },
+    Network { flows: Vec<(NodeRef, MarketNodeId, ExactQty)>, bands: Vec<(MarketNodeId, Money, Money)> } }
+pub struct ReportingSupport { period: ReportingPeriod, weighting: Weighting, min_reports: Option<u16> }
+pub enum ReportingPeriod { Month, Quarter, Release }
+pub enum Weighting { Unweighted, VolumeWeighted, ReportCountWeighted }
```

### C4. Road appraisal: cost card, net-value rule, `ready_at` with a refusal, a known answer

*Sections:* §17.5, §17.9, §17.12, §17.14. *Fixes:* BD-212 (probe). *Net:* +1,177 B.

VALIDATION_PROBE_R2 routes BD-212 here. The road rule "changes route capacity only once the job and
approvals complete" cites B4:416–418 for its substance and has no refusal when a plan books an upgraded class early.
There is no road cost model, no formula for "valued as that capacity change", and no known answer. The verb takes
only `--segment --upgrade-class`, so it cannot name the world, index or rate the value depends on.

Roads are among an owner's largest capital levers: a road that opens timber now instead of later is worth the
present value of the earlier cash, and nothing else. The fix states that rule, prices construction with a
`RoadCostCard` that is honestly uncalibrated (new OPEN-WOOD-6, ±25%), defines `ready_at`, and refuses with the
existing 163 (RouteUnbookable). It names the pending job or approval, so an agent sees what to wait for. The KA
shows the decision turning on the alternative access date: the same $120,000 road loses $80,952.38 if the timber
is reachable by year 3 anyway and earns $29,264.26 if not until year 10 (DERIVATION `r3_p3b_arith.py` N1). The
`--upgrade-class` value uses §13.4's `RoadClass`, whose variants P3A must list (§4).

```diff
@@ -87,4 +87,8 @@
-- **Roads:** a segment is a Landbase edge (§13) with class, season, axle limit and an access or easement reference
-  (§23). A build or upgrade is a staged §20 candidate that changes route capacity only once the job and approvals
-  complete (B4:416–418); opening inaccessible timber is valued as that capacity change on the shared scenario
-  index, net of road cost and obligations.
+- **Roads:** a segment is a Landbase edge (§13) with class, season, axle limit and an access or easement reference
+  (§23). A build or upgrade is a staged §20 `CapitalCandidate` (kind `Road`) priced by a `RoadCostCard`
+  (`ModelledUncalibrated`, ±25%, OPEN-WOOD-6). It changes route capacity only at `ready_at`, the later of job
+  completion and the last approval; a plan booking the new class earlier refuses 163 naming what is pending.
+  On one ScenarioIndex, net = PV(cash with road) − PV(cash without) − PV(build + maintenance), "without" re-solving
+  the unlocked units on the existing network. KA (DESIGN, DERIVATION `r3_p3b_arith.py` N1): 420 ac, $441,000
+  stumpage, 5% real, build $120,000 at t=0, ready t=1, no maintenance; PV with road $420,000.00. Reachable anyway
+  at t=3: gain $39,047.62, net −$80,952.38, do not build. Only at t=10: gain $149,264.26, net +$29,264.26.
@@ -212,1 +216,6 @@
-    pnl: CashModelRef, solvency: Solvency, commitments: Vec<ReservationId> }
+    pnl: CashModelRef, solvency: Solvency, commitments: Vec<ReservationId> }
+pub struct RoadCostCard { from: RoadClass, to: RoadClass /* §13.4 */, per_km: ClaimRef, fixed: ClaimRef,
+    permit_lead: DurationDist, maint_per_km_yr: ClaimRef, domain: ValidityBox }  // ±25%, OPEN-WOOD-6
+pub struct RoadAppraisal { segment: EdgeId, from: RoadClass, to: RoadClass, candidate: CandidateId,
+    unlocked: Vec<UnitId>, with_road: ClaimRef, without: ClaimRef, cost: ClaimRef, net: ClaimRef,
+    ready_at: ForestTime, pending: Vec<ObligationRef>, index: ScenarioIndexRef }
@@ -258,1 +267,1 @@
-| `fforest woodflow road appraise` | `--segment --upgrade-class` | M2 |
+| `fforest woodflow road appraise` | `--segment <edge> --upgrade-class <from>:<to> --world <w> --index <i> --rate <r>` | M2 |
@@ -300,1 +309,2 @@
-| OPEN-WOOD-5 | species × damage × season decay evidence (woodflow + §21; M2) | §17.6 Sim defaults only |
+| OPEN-WOOD-5 | species × damage × season decay evidence (woodflow + §21; M2) | §17.6 Sim defaults only |
+| OPEN-WOOD-6 | road build, upgrade and maintenance cost by class pair (woodflow lead + §13; M2) | ±25%, never "calibrated" |
```

### C5. Reconciliation: a stated bound, an in-plan escrow rule, a selection rule for the separating measurement

*Sections:* §17.7, §17.9, §17.10, §17.11. *Fixes:* BD-212 (probe), BD-194. *Net:* +1,566 B.

The probe's second BD-212 defect: the escrow rule is B4:299–302 (external), "beyond bound" has no bound, the
separating measurement is typed `MeasurementKind` (undefined; §14.7's registry uses `MeasurementId`), nothing says
how to choose among measurements, and FFOREST-REF-166's `fix_cmd` is the same `reconcile` verb that just refused, a
loop.

The fix: per hop, gap = observed − converted prior, and bound = linear sum of converted half-widths. The sum is
linear because hop errors are not independent (one moisture state drives both deck and scale). The candidate
measurements come from a hop table and `measurements.toml`'s `confounds_with`; the choice is §14.7's highest net VOI,
so the owner buys the cheapest evidence that settles the money. Escrow becomes a custody state, so disputed wood is
neither revenue nor loss until resolved, which closes INV-WOOD-4. Lump-sum lots reconcile inventory only, since
their price does not depend on measurement. KA: DERIVATION `r3_p3b_arith.py` N2.

```diff
@@ -127,4 +127,13 @@
-- **Reconciliation (IW-07):** cruise → harvester → deck → scale → mill, each hop with measurand and basis. An
-  identified gap beyond bound returns FFOREST-REF-166 naming the measurement that would separate the explanations,
-  which becomes a buy-evidence alternative (§26); a gap no available measurement separates is P2's 104. Tickets and
-  cycle times reconcile with discrepancy escrow (B4:299–302).
+- **Reconciliation (IW-07):** cruise → harvester → deck → scale → mill, each hop a `HopObservation` (measurand,
+  basis, 95% half-width h). With Tᵢ hop i's registered conversion card (basis and shrink), gap = qᵢ₊₁ − Tᵢ(qᵢ) and
+  bound = Tᵢ(hᵢ) + hᵢ₊₁ + h_T, linear since hop errors are not independent. Beyond it, FFOREST-REF-166 names the
+  candidate below whose `measurements.toml` `confounds_with` covers the explanations and whose §14.7 net VOI is
+  highest; it becomes a buy-evidence alternative (§26). If none separates, P2's 104. Candidates by hop: cruise →
+  harvester, check cruise or taper audit; harvester → deck, head calibration or deck sample; deck → scale,
+  moisture and SG sample or load trace; scale → mill, scale certificate or conversion-card audit.
+- **Escrow.** On pay-as-cut and delivered lots, max(0, |gap| − bound) stays in custody as `Disputed`, outside
+  revenue and loss, until that measurement or a signed settlement (`Resolve`). Lump-sum lots reconcile inventory
+  only. KA (DESIGN, DERIVATION `r3_p3b_arith.py` N2): deck 1,000 t ± 20, shrink 3% → 970 t; scale 880 t ± 5;
+  conversion ± 10; bound 34.4 t, gap −90 t → 166 naming the moisture and SG sample (the fixture's higher net VOI),
+  55.6 t `Disputed` ($528.20 at $9.50/t). A 945 t scale (gap −25 t) reconciles. Tickets and truck cycle times
+  reconcile by the same rule.
@@ -180,1 +189,4 @@
-pub struct ReconciliationRecord { tickets: Vec<ScaleTicketRef>, gap: Option<GapReport>, anchor: AnchorRef }
+pub enum ReconStage { Cruise, Harvester, Deck, Scale, Mill }
+pub struct HopObservation { stage: ReconStage, claim: ClaimRef, measurand: MeasurandId, half_width: ExactQty }
+pub struct ReconciliationRecord { lot: LotId, hops: Vec<HopObservation>, conversions: Vec<CardId>,
+    tickets: Vec<ScaleTicketRef>, gaps: Vec<GapReport>, disputed: ExactQty, anchor: AnchorRef }
@@ -203,2 +215,3 @@
-pub enum CustodyEvent { Move(LotId, NodeRef), Split(LotId, Vec<(LotId, ExactQty)>), Merge(Vec<LotId>, LotId),
-    Scale(LotId, ScaleTicketRef), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty) }
+pub enum CustodyEvent { Move(LotId, NodeRef), Split(LotId, Vec<(LotId, ExactQty)>), Merge(Vec<LotId>, LotId),
+    Scale(LotId, ScaleTicketRef), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty),
+    Dispute(LotId, ExactQty), Resolve(LotId, EvidenceRef /* measurement or signed settlement */) }
@@ -213,1 +226,2 @@
-pub struct GapReport { lot: LotId, bound: ExactQty, observed: ExactQty, separating: MeasurementKind }
+pub struct GapReport { lot: LotId, hop: (ReconStage, ReconStage), bound: ExactQty, observed: ExactQty,
+    separating: Option<MeasurementId> /* §14.7; None → 104 */, net_voi: Option<ClaimRef> }
@@ -229,1 +243,2 @@
-- **INV-WOOD-4** Merchantable volume leaves only by accepted delivery, documented disposal or a degrade rule.
+- **INV-WOOD-4** Merchantable volume leaves only by accepted delivery, documented disposal or a degrade rule;
+  `Disputed` quantity stays in custody, neither revenue nor loss, until `Resolve`.
@@ -247,1 +262,1 @@
-| FFOREST-REF-166 | ReconciliationGap | 4 | `fforest woodflow reconcile --lot <l>` |
+| FFOREST-REF-166 | ReconciliationGap | 4 | `fforest decision voi --card <c> --measurement <m>` (named measurement) |
```

### C6. ADR sweep §19.8 (ADR-MKT-01…07), including the probe's thin ADR-MKT-05

*Sections:* §19.8. *Fixes:* ADR sweep; probe ADR row. *Net:* +1,635 B.

All seven *Why* paragraphs are one sentence, and ADR-MKT-05's is only a pointer ("§33 owns the licence
admission boundary"), which the probe flags. The rewrite gives each ADR two or three sentences of reason and a
reason for every rejected alternative. ADR-MKT-05 now states the actual risk: a paid series' licence reaches
everything derived from it, including fitted parameters. It adds the rejected alternative the probe asked for,
storing parameters fitted on a paid series (INV-DATA-1). Numbers cited are already in the part (§19.3 $1.14/t;
§20.3 $1,739.90 vs $1,497.24).

```diff
@@ -670,19 +670,32 @@
-- **ADR-MKT-01 — Use three market layers.** *Why:* Closures require response models even when elasticity is
-  unidentified (§19.3).
-  *Rejected:* Aggregate curve fitting is unidentified. A fixed power premise suppresses stress sensitivity.
-- **ADR-MKT-02 — Use TTPT as Southern anchor and LDAF for validation.** *Why:* Suppression and revision change
-  observed support (C100).
-  *Rejected:* Pooling LDAF hides those differences and inflates apparent power (181).
-- **ADR-MKT-03 — Include a price-level martingale control.** *Why:* Assumed reversion can manufacture timing gains
-  (§27.12).
-  *Rejected:* A single reversion model lacks a control. PPI is mismatched to tract price (182).
-- **ADR-MKT-04 — Type trade measures with status and date.** *Why:* An announcement and an effective duty enter cash
-  on different dates (E192).
-  *Rejected:* Applying unimplemented measures in Real fabricates cash impact (180).
-- **ADR-MKT-05 — Exclude `T4Banned` series.** *Why:* §33 owns the licence admission boundary.
-  *Rejected:* Caching paid feeds violates the stated licence ceiling (251).
-- **ADR-MKT-06 — Defer financial hedges until M4.** *Why:* Contract protection and inventory cover FS-1.
-  *Rejected:* Earlier hedges lack a basis-risk and liquidity specification (OPEN-MKT-4).
-- **ADR-MKT-07 — Require independent evidence of market power.** *Why:* Share alone cannot identify price response
-  (C018).
-  *Rejected:* Single-model power is generator-specific. Unconditioned hedonics confound price and lot mix.
+- **ADR-MKT-01 — Use three market layers.** *Why:* Price-taking suits small owners, but closures and new mills move
+  local prices although basket elasticity is not identified (§19.3). Layer 2 therefore carries uncalibrated
+  response families and Layer 3 strategic agents, and each number names the mechanism that priced it.
+  *Rejected:* One fitted aggregate curve is unidentified (§19.3: same equilibrium, $1.14/t apart after a shift). A
+  fixed market-power premise removes stress sensitivity.
+- **ADR-MKT-02 — Use TTPT as Southern anchor and LDAF for validation.** *Why:* TTPT reports Southern stumpage by
+  product on a regular cycle, while LDAF's suppression and revisions change its observed support (C100). Fitting
+  on one and validating on the other keeps validation independent.
+  *Rejected:* Pooling LDAF with TTPT hides those differences and counts one market twice, inflating power (181).
+- **ADR-MKT-03 — Include a price-level martingale control.** *Why:* Under assumed reversion, waiting at a low price
+  always looks profitable, so a timing gain can come from the assumption alone (§20.3: wait $1,739.90 against
+  $1,497.24 under the martingale at $18/t). A NearRandomWalk world shows how much gain survives without reversion.
+  *Rejected:* One reversion model has no control, so assumption and skill cannot be separated. PPI is mismatched
+  to tract stumpage (182).
+- **ADR-MKT-04 — Type trade measures with status and date.** *Why:* An announced duty may never take effect, and an
+  implemented one changes cash only from its effective date (E192). Status and date let Sim stress announcements
+  while Real-anchored worlds apply only implemented measures.
+  *Rejected:* Applying unimplemented measures in Real fabricates cash on dates when none exists (180).
+- **ADR-MKT-05 — Exclude `T4Banned` series.** *Why:* A paid series' licence forbids redistribution, and everything
+  derived from it inherits the limit: fitted parameters, cached tables, replay bundles. One stored value or fitted
+  parameter would taint every derived corpus, so markets stores neither; §33 assigns the tier (INV-DATA-1).
+  *Rejected:* Caching paid feeds breaks the licence ceiling (251). Storing parameters fitted on a paid series
+  leaks the series through its estimates.
+- **ADR-MKT-06 — Defer financial hedges until M4.** *Why:* FS-1 owners manage price risk with contract form, timing
+  and standing inventory, which the plan models. A hedge needs a basis-risk model from contract index to tract
+  price and a liquidity specification (OPEN-MKT-4), and only the M4 company tier would use one.
+  *Rejected:* Earlier hedges would rest on an unspecified basis and liquidity, so their value is assumed (184).
+- **ADR-MKT-07 — Require independent evidence of market power.** *Why:* A buyer's share does not show it can move
+  price; that depends on supply response and rival capacity, which share does not identify (C018). Without
+  independent identification, power enters only as an `OwnImpact` stress family.
+  *Rejected:* Power found inside one model is a property of that generator. Hedonics without lot-mix
+  conditioning confound price with mix.
```

### C7. ADR sweep §20.7 (ADR-VAL-01…07), including the probe's thin ADR-VAL-02

*Sections:* §20.7. *Fixes:* ADR sweep; probe ADR row. *Net:* +1,392 B.

All seven *Why* paragraphs are one sentence. ADR-VAL-02's is the probe's example ("can reverse LEV's
sign", with no magnitude). The rewrite gives the mechanism and its size: $35/ac/yr at 5% subtracts $700/ac and turns
KA-1a's +$333.53 into −$366.47 (35/0.05 = 700, verified in `r3_p3b_arith.py`). It also rejects a global default
carry rate, as the probe asks. ADR-VAL-06 now explains why M4: the inputs that decide deal order are after-tax
lines that arrive with §25.

```diff
@@ -870,19 +870,33 @@
-- **ADR-VAL-01 — Count each right and terminal cash stream once.** *Why:* Exact replay audits the
-  opening-to-continuation identity.
-  *Rejected:* Overlapping extinguished rights double count (185). Unbounded float marks break exact replay (186).
-- **ADR-VAL-02 — Declare carry in every known answer.** *Why:* Recurring costs can reverse LEV's sign (Appendix
-  D.1).
-  *Rejected:* Implicit zero carry changes the estimand (147).
-- **ADR-VAL-03 — Allow dated finite or stochastic continuations.** *Why:* Price and growth drift defeat stationary
-  LEV.
-  *Rejected:* Universal static LEV assumes stationarity. Partial cash cannot support a total valuation (190).
-- **ADR-VAL-04 — Use matched transactions or scenario comps.** *Why:* Rights, inventory and location affect
-  comparability.
-  *Rejected:* Unmatched sale marks confound attributes. Appraisal indexes do not observe transactions.
-- **ADR-VAL-05 — Compare candidates on one joint ScenarioIndex.** *Why:* Common shocks expose joint tail risk.
-  *Rejected:* Marginal CVaRs drop dependence (123). Separate scenario tapes break paired contrasts.
-- **ADR-VAL-06 — Unlock capital at M4.** *Why:* Company cash, tax and rights precede credible deal ranking.
-  *Rejected:* Earlier M&A ranking omits those inputs.
-- **ADR-VAL-07 — Split operating yield, appreciation and mark source.** *Why:* An appraisal change supplies no
-  distributable cash.
-  *Rejected:* Blended returns obscure which gains come from the cash path.
+- **ADR-VAL-01 — Count each right and terminal cash stream once.** *Why:* The common valuation error is counting a
+  right twice: continuation after an HBU sale, or a terminal value on cash already in the horizon. Requiring each
+  stream once and replaying value = DCF + continuation in exact rationals turns that error into a refusal.
+  *Rejected:* Overlapping extinguished rights double count (185). Float marks with unbounded error cannot replay
+  exactly (186).
+- **ADR-VAL-02 — Declare carry in every known answer.** *Why:* A recurring cost c at rate r subtracts c/r from LEV:
+  $35/ac/yr at 5% subtracts $700/ac and turns KA-1a's +$333.53 into −$366.47 (Appendix D.1). Carry can decide the
+  sign, so every answer states `Included(rate)` or `Excluded`.
+  *Rejected:* Implicit zero carry changes the estimand (147). A global default carry rate hides a constant that
+  decides results.
+- **ADR-VAL-03 — Allow dated finite or stochastic continuations.** *Why:* Faustmann LEV assumes prices, costs and
+  growth repeat forever, which drifting prices and shifting growth break. A named, dated `ContinuationSpec` lets
+  each receipt say what priced the tail.
+  *Rejected:* Universal static LEV assumes a stationarity the scenarios lack. Partial cash cannot stand as a total
+  value (190).
+- **ADR-VAL-04 — Use matched transactions or scenario comps.** *Why:* Prices vary with rights, merchantable
+  inventory, access and location, so a sale is a mark only for a comparable asset. Matching and evidenced
+  adjustments (§20.3) make comps comparable; scenario comps cover thin regions.
+  *Rejected:* Unmatched sale marks confound the attributes that differ (188). Appraisal indexes report
+  appraisals, not transactions, and lag.
+- **ADR-VAL-05 — Compare candidates on one joint ScenarioIndex.** *Why:* Candidates share price, disturbance and
+  rate shocks, so the owner bears their joint tail. Common draws keep that dependence and make paired contrasts
+  exact.
+  *Rejected:* Marginal CVaRs drop dependence and misstate the tail (123). Separate tapes break pairing and add
+  noise.
+- **ADR-VAL-06 — Unlock capital at M4.** *Why:* Ranking deals and financing needs company cash, after-tax lines
+  from the entity graph and rights accounting, which arrive with §25 and FS-3 at M4. Before then a ranking would
+  sort on pre-tax asset value, which rarely decides deals.
+  *Rejected:* Earlier M&A ranking omits tax, financing and rights inputs and can reverse the order.
+- **ADR-VAL-07 — Split operating yield, appreciation and mark source.** *Why:* An appraisal gain raises reported
+  return but pays no distribution, and timberland IRRs are often mostly appreciation (§20.6). Splitting the
+  return and naming the mark source shows how much is cash, which payout mandates need.
+  *Rejected:* Blended returns hide which gains came from cash and which from a mark.
```

### C8. DecisionCard headline rule, one loss convention and four dominance tests

*Sections:* §26.4, §26.8. *Fixes:* BD-220; owner value (decision-card dominance). *Net:* +1,056 B.

§26.4 says the headline "is EV with CVaR" but never says how the choice is made from the two. Loss is
undefined, and the CVaR95 KA uses an unnamed reference. `DominanceFlag::FsdDominated` names no dominating
alternative, and FSD alone misses the two dominance relations an owner most needs: pathwise (better on every
draw) and second-order (better for every risk-averse owner). BD-220 therefore cannot test the headline.

The rule: maximize EV subject to the IPS tail limit (§26.6 `MandateCard.cvar`). Dominance breaks ties, then lower
CVaR, then canonical id. If nothing meets the limit the card is `Blocked`. This is the standard mean–CVaR choice. It
uses the same loss convention as §20.4, so a card and a capital program never disagree about what "loss" means.
The invariant "the headline is never strictly dominated" holds because a dominating alternative has at least equal
EV and lower or equal CVaR. The KA (DERIVATION `r3_p3b_arith.py` N4) exhibits all three relations: A FSD-dominates B
without pathwise dominance, and C SSD-dominates B without FSD. Two limits choose two different headlines, and the
dominated B is never chosen.

```diff
@@ -1034,4 +1034,12 @@
-- **Card.** Compare paired condition outcomes on the frozen slate. Report each margin and tied winners. Flag
-  empirical first-order dominance only when CDF ordering holds on joint support; a loss in at least half of
-  eligible conditions is a DESIGN fragility flag. For discrete choices show repriced incremental headroom,
-  or a labelled LP relaxation dual. Alternatives name obligations, kept rights and recourse (INV-DEC-2).
+- **Card.** Compare paired condition outcomes on the frozen slate. Loss is L_s(a) = V̄₀ − V(a,s), V̄₀ the do-nothing
+  weighted mean (§20.4). **Headline:** among alternatives with CVaR ≤ the IPS limit at its α (§26.6), the highest
+  EV; ties go to the dominating alternative, then lower CVaR, then canonical `AltId`; if none qualifies the card
+  is `Blocked` naming the least-tail alternative. **Dominance** on joint draws: `PathwiseDominated{by}` if b ≥ a
+  on every draw, strictly on one; `FsdDominated{by}` if b's weighted quantile function is ≥ a's; `SsdDominated{by}`
+  if b's partial sums of sorted outcomes are ≥ a's at every cumulative weight; `ConditionFragile{loss_share}`
+  (DESIGN) if a loses to do-nothing in at least half of eligible conditions. The headline is never strictly
+  dominated. KA (DERIVATION `r3_p3b_arith.py` N4; four equal draws, α = 0.5): do-nothing [5,5,5,5]; A [2,10,5,6]
+  EV 5.75, CVaR 1.5; B [9,5,6,0] EV 5.0, CVaR 2.5; C [3,6,6,6] EV 5.25, CVaR 0.5. A FSD-dominates B, not
+  pathwise; C SSD-dominates B, not FSD. Limit 1.0 picks C, 2.0 picks A; B never. For discrete choices show
+  repriced incremental headroom, or a labelled LP relaxation dual. Alternatives name obligations, kept rights and
+  recourse (INV-DEC-2).
@@ -1127,1 +1135,2 @@
-pub enum DominanceFlag { FsdDominated, ConditionFragile }
+pub enum DominanceFlag { PathwiseDominated { by: AltId }, FsdDominated { by: AltId }, SsdDominated { by: AltId },
+    ConditionFragile { loss_share: Ratio } }
@@ -1138,2 +1147,3 @@
-pub struct Headline { choice: AltId, ev: ClaimRef, cvar: ClaimRef, loo_stable: Vec<(AltId, bool)>,
-    slate: Blake3 }
+pub struct Headline { choice: HeadlineChoice, ev: ClaimRef, cvar: ClaimRef, limit: CvarLimit /* IPS */,
+    loo_stable: Vec<(AltId, bool)>, slate: Blake3 }
+pub enum HeadlineChoice { Chosen(AltId), Blocked { least_tail: AltId } }
```

### C9. Type the mandate objectives the text describes, and define the IPS fields

*Sections:* §26.6, §26.8. *Fixes:* BD-522, BD-524; owner value (after-tax, per-share objective). *Net:* +1,046 B.

The text and the types disagree, and the types cannot be evaluated. The text says a TIMO maximizes NPV
at the hurdle, but the type is `TimoIrrToExit`, an IRR objective. IRR is undefined when cash signs change more than
once, and it ranks scale-blind. The REIT text says distributable cash plus NAV per share, but the type is a unit
variant with no rate, payout or leverage. `FamilyMultiGen{floor}` has no rate or horizon. `CrownWithinAac` has no
free-growing obligations. `CarbonStance`, `HbuPolicy`, `DistributionPolicy`, `SchemeRef` and `DilutionRule` are
undefined. Without these, U(x,s) in §20.4 cannot be computed, so BD-522 and BD-524 cannot be built.

Each variant now carries its formula's inputs, and the formula is stated once in §26.6. The IPS (`MandateCard`)
and §28's authority `Mandate` share a word but do different jobs. The comment fixes the relation: §28's tail ceiling
may not exceed the IPS limit (P4 item; a rename to `IpsCard` is offered to the lead).

```diff
@@ -1076,5 +1076,7 @@
-- **Mandate objective (DESIGN; missing → 199).** REIT maximizes discounted distributable cash per share plus
-  discounted terminal NAV per share, under registered payout and leverage terms. TIMO maximizes dated net-of-fee
-  equity NPV at the hurdle; report IRR if defined. Family maximizes after-tax wealth NPV with a hard cash floor.
-  Crown maximizes cash NPV within the dated legal AAC and free-growing requirements. Rate, dilution and risk
-  terms are pinned in the mandate (OPEN-DEC-3). Each objective is evaluated on one scenario before weighting.
+- **Mandate objective (DESIGN; missing → 199).** U(x,s) per scenario, before weighting, at the pinned rate
+  (discount factor d_t) and horizon T. `ReitDistNavPerShare`: Σ_t d_t·DistCash_t/Shares_t + d_T·NAV_T/Shares_T,
+  payout ≥ `payout_min`, leverage ≤ `max_leverage`, issues per `DilutionRule`. `TimoNpvAtHurdle`: net-of-fee
+  equity cash and exit proceeds at the hurdle; IRR is reported only when cash changes sign once.
+  `FamilyMultiGen`: after-tax (§25) cash NPV to `horizon_end`, with after-tax cash ≥ `floor` in every period.
+  `CrownWithinAac`: cash NPV with harvest ≤ the dated legal AAC and every free-growing obligation met. Unset terms
+  stay OPEN-DEC-3 and refuse 199.
@@ -1166,4 +1168,15 @@
-pub struct MandateCard { entity: EntityId, objective: MandateObjective, cvar: CvarLimit,
-    certification: Vec<SchemeRef>, carbon: CarbonStance, hbu: HbuPolicy, distribution: DistributionPolicy }
-pub enum MandateObjective { ReitAffoNavPerShare, TimoIrrToExit { exit: ForestTime, hurdle: RateClaim },
-    FamilyMultiGen { floor: Money }, CrownWithinAac { aac: ClaimRef } }
+// The IPS. §28's authority `Mandate` is separate; its tail_ceiling may not exceed `cvar.max_loss`.
+pub struct MandateCard { entity: EntityId, objective: MandateObjective, cvar: CvarLimit,
+    certification: Vec<SchemeRef>, carbon: CarbonStance, hbu: HbuPolicy, distribution: DistributionPolicy }
+pub enum MandateObjective {
+    ReitDistNavPerShare { rate: RateClaim, payout_min: Ratio, max_leverage: Ratio, dilution: DilutionRule,
+        horizon_end: ForestTime },
+    TimoNpvAtHurdle { exit: ForestTime, hurdle: RateClaim, fees: FeeSchedule },
+    FamilyMultiGen { floor: Money, rate: RateClaim, horizon_end: ForestTime },
+    CrownWithinAac { aac: ClaimRef, rate: RateClaim, free_growing: Vec<ObligationRef> /* §23 */ } }
+pub struct FeeSchedule { mgmt: Ratio, base: FeeBase /* Committed | Nav */, carry: Ratio, carry_hurdle: RateClaim }
+pub enum DilutionRule { NoIssue, AtNav, AtMarket { max_discount: Ratio } }
+pub struct SchemeRef { scheme: CertScheme /* Fsc | Sfi | Pefc */, standard: RuleEditionId }
+pub enum CarbonStance { None, CompatibleOnly /* §22.6 rows */, Active { min_price: Money } }
+pub enum HbuPolicy { Never, Screen { min_premium: Ratio }, Active }
+pub struct DistributionPolicy { min_payout: Option<Ratio>, max_payout: Option<Ratio>, every_months: u8 }
```

### C10. Correct GATE-DEC-01's CP bound (23.6%, not 23.7%) and point at the R3 repro script

*Sections:* §17 preamble, §26.12. *Fixes:* BD-225. *Net:* +37 B.

The one-sided 95% Clopper–Pearson upper bound at 4/36 is 0.236476, i.e. 23.6%. The plan prints 23.7%, in
§26.12 and in BD-225. The same convention reproduces the part's other bounds exactly (0/36 → 7.99%, 3/24 → 29.2%,
3/20 → 34.4%), so this is a rounding error, not a convention difference (DERIVATION `r3_p3b_arith.py`, which
recomputes all of them). The preamble names the new script so every DERIVATION in this review resolves inside the
repository. The integrator copies `$BUILD_SSD/tmp/r3p3b/repro/r3_p3b_arith.py` to `planning/repro/`.

```diff
@@ -5,1 +5,1 @@
-Reproduce fixtures with `python3 -I planning/repro/p3b_r2_arith.py`.
+Reproduce fixtures with `python3 -I planning/repro/p3b_r2_arith.py` and `planning/repro/r3_p3b_arith.py`.
@@ -1235,1 +1235,1 @@
-  `0.968`, `0.75` passes `0.034` (`0.127` at `0.80`); CP bound `23.7%`. Pre-`GATE-WOOD-05` (§17.7; D-12), passes cover
+  `0.968`, `0.75` passes `0.034` (`0.127` at `0.80`); CP bound `23.6%`. Pre-`GATE-WOOD-05` (§17.7; D-12), passes cover
```

### C11. Specify the reservation-price timing kernel: grid, two-sided enclosure, state-keyed bands

*Sections:* §20.3, §20.8. *Fixes:* BD-205, BD-198; missing kernel bead; owner value (HBU and disposition timing). *Net:* +796 B.

The timing kernel is a HYPOTHESIS the gym measures (§27, KA-12), so the kernel itself must be exact, or
the gym measures an implementation artefact. §20.3 asks for "a pinned price grid, including the tail bins" and "a
registered grid-error bound" but defines neither. `ReservationSchedule.cut_bands` is keyed by `u16` (age only), so
the same kernel cannot time a land sale or an HBU conversion, which are keyed by date. No bead builds the kernel:
BD-202 is LEV, BD-198 the processes, and BD-205 omits the §20.3 fixture that GATE-VAL-01 lists.

The enclosure works because every §19.7 process is stochastically monotone in p within a regime and season, and
cut value is increasing in p. Evaluating each bin at its lower (upper) edge then gives a value below (above) the
continuous one. A choice that agrees in both solves is certified; one that disagrees is reported as unresolved. That
is what "attach a registered grid-error bound or report unresolved thresholds" needs and never said. The default
grid sizes (64 bins, ±4σ, 10⁻⁶ tails) are DESIGN and live in `GridSpec`.

```diff
@@ -816,2 +816,6 @@
-  age. Integrate §19.9 transition mass over a pinned price grid, including the tail bins. Attach a registered
-  grid-error bound or report unresolved thresholds. Export cut/hold intervals where they
+  age. **Grid (DESIGN, `GridSpec`):** 64 log-price bins over μ ± 4σ of the stationary law (martingale: p₀·e^(±4σ√H)
+  over horizon H), plus one tail bin each side cut at quantile 10⁻⁶; integrate §19.9 transition mass exactly per
+  bin. **Bound:** solve twice, evaluating each bin's reward and transition at its lower edge (V_lo) and upper edge
+  (V_hi); tail bins use their cut point and conditional mean, and their mass is printed. Each §19.7 process is
+  stochastically monotone in p within a regime and season, so V_lo ≤ V ≤ V_hi up to that mass. A state whose
+  choice agrees in both solves is certified; otherwise it is `unresolved`. Export cut/hold intervals where they
@@ -903,2 +907,6 @@
-pub struct ReservationSchedule { asset: AssetRef, process: PriceProcess, cut_bands: Vec<(u16, Vec<PriceBand>)>,
-    fixed_value: ClaimRef, timing_delta: ClaimRef }
+pub struct ReservationSchedule { asset: AssetRef, process: PriceProcess, action: TimingAction,
+    bands: Vec<(StateKey, Vec<PriceBand>)> /* act inside a band */, fixed_value: ClaimRef, timing_delta: ClaimRef,
+    grid: GridSpec, unresolved: Vec<(StateKey, PriceBand)> }
+pub enum TimingAction { Cut, SellFee, ConvertHbu }
+pub enum StateKey { Age(u16), Date(ForestTime) }
+pub struct GridSpec { bins: u16 /* 64 */, span_sd: Ratio /* 4 */, tail_q: Ratio /* 1e-6 */ }
```

### C12. Company score: economic return per share; KPIs defined once and kept out of the score

*Sections:* §26.6, §26.8. *Fixes:* BD-370, BD-518, BD-519, BD-524; owner value (company-tier KPIs, Goodhart). *Net:* +1,120 B.

The company tier has no primary score, so the gym has no reward for whole-company runs. `KpiId`, `KpiDef`
and `KpiEffect` are used in §18.9, §20.8 and §26.8 and defined nowhere. Without a score that counts NAV change,
every recurring KPI is gameable: cutting below the reservation price raises cash yield while destroying value, and
a harvest at 1.09 × sustainable yield sits just under QoE class 1.

Economic return per share (distributions + ΔNAV − contributions) is the owner's quantity. Converting standing value
to cash at the mark scores zero, and cutting below the reservation price scores the loss. N7 checks this in
`r3_p3b_arith.py`: −$203.05/ac at $18/t under the §20.3 KAT's reverting process. Under the martingale the same
cut is optimal and scores zero, so the score inherits the mark's process. KPIs stay diagnostics beside the score,
with their QoE exclusions, so there is no reward for pushing one. `KpiDef` lives in K (`fforest-market::market`) because §18.9's
mill cards use it and must not depend on `fforest-value`. The edit also drops two sentences that restate G-QOE-1
(§26.9 owns it).

```diff
@@ -1081,3 +1081,7 @@
-- **Company book.** §25 owns entity eliminations (511), metric bases and the nine QoE thresholds and controls.
-  G-QOE-1 runs all nine before recurring scores. Referenced flagged items refuse 198. Report drain/growth, outlet
-  and recovery KPIs alongside scarcity estimates to expose short-term harvest incentives.
+- **Company book.** §25 owns entity eliminations (511), metric bases and the nine QoE thresholds and controls.
+- **Company score (DESIGN).** Economic return per share for the period = (distributions + ΔNAV − contributions) ÷
+  opening NAV, ΔNAV from §25.4 `ValueChange` lines on the §27.9 mark. Cutting or selling at the mark scores zero;
+  cutting below the reservation price scores the loss (DERIVATION `r3_p3b_arith.py` N7: −$203.05/ac at $18/t
+  under the §20.3 KAT's reverting process). Drain/growth, outlet, recovery and cost KPIs are `KpiDef`s reported
+  beside the score with scarcity estimates; none enters it, so pushing a KPI to just under a §25.3 threshold earns
+  nothing.
@@ -1171,2 +1175,11 @@
-pub struct CompanyPeriod { entity_graph: EntityGraphRef, roll_forward: ValueChangeRef /* §25 */,
-    kpis: Vec<(KpiId, ClaimRef, Money)>, qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>, after_tax: Option<Blake3> }
+pub struct CompanyPeriod { entity_graph: EntityGraphRef, roll_forward: ValueChangeRef /* §25 */,
+    score: EconomicReturn, kpis: Vec<(KpiId, ClaimRef, Option<ClaimRef> /* §20.4 shadow price */)>,
+    qoe: Vec<QoeFlag>, pre_tax: Vec<CashflowLine>, after_tax: Option<Blake3> }
+pub struct EconomicReturn { distributions: Money, delta_nav: Money, contributions: Money, opening_nav: Money,
+    per_share: ClaimRef, mark: MarkSource }
+// KpiId, KpiDef, KpiFormula and KpiEffect stay in fforest-market::market (K): §18.9 cards use them.
+pub struct KpiId(String);  // registries/kpis.toml key
+pub struct KpiDef { id: KpiId, formula: KpiFormula, per: MeasurandId, basis: MoneyBasis,
+    excludes: Vec<u8> /* §25.3 classes */, higher_is_better: bool }
+pub enum KpiFormula { Ratio { num: MetricRef, den: MetricRef }, Sum(Vec<MetricRef>), Claim(ClaimRef) }
+pub struct KpiEffect { kpi: KpiId, delta: ClaimRef, at: ForestTime }  // on a §20.8 CapitalCandidate
```

### C13. Acquisition bid ceiling, disposition ask floor, and HBU/sale timing on the §20.3 kernel

*Sections:* §20.5, §20.8. *Fixes:* BD-520, BD-521; owner value (acquisition underwriting, HBU and disposition timing). *Net:* +923 B.

§20.5 tells an agent how to allocate a purchase price but not what to pay. The reference class appears
only as a refusal (187), so winner's-curse protection has no number. Dispositions are an event sequence with no
floor, and HBU timing has no method, although HBU and land sales are where an owner's largest one-off value sits.

The bid ceiling shades the modelled value by the reference class's realized-to-underwritten ratio. That is the
direct correction for winner's curse, and it is capped at 1 so it never inflates a bid. The ceiling is then lowered
until the CapitalProgram stays feasible, because a deal the balance sheet cannot carry is worth less than its asset
value. The ask floor is the after-tax indifference price. HBU and sale timing reuse the §20.3 kernel (C11's
`TimingAction`) on the land bid, with the martingale control mandatory, so a "sell later" gain that exists only
under reversion is labelled. The 5-deal floor matches KILL-VAL-1. KA: DERIVATION `r3_p3b_arith.py` N6.

```diff
@@ -853,1 +853,6 @@
-  at M4 (OPEN-VAL-2).
+  at M4 (OPEN-VAL-2).
+- **Deal limits (`DealLimits`).** Bid ceiling = r̃ × V_asset − deal costs, V_asset the ScenarioIndex mean after-tax
+  value of the acquired streams and r̃ = min(1, median realized ÷ underwritten value in the matched reference
+  class); under 5 matched deals refuses 187. Then lower the price until the CapitalProgram with the deal stays
+  feasible (§20.4). KA (DESIGN, DERIVATION N6): r̃ 0.92, V_asset $10.0m, costs $0.15m → $9.05m. Ask floor = the
+  lowest price whose after-tax proceeds net of selling costs equal after-tax hold value (§25), by bisection.
@@ -859,1 +864,3 @@
-  sale proceeds as finite monetization (§25) and route any dealer-sale classification through §25.
+  sale proceeds as finite monetization (§25) and route any dealer-sale classification through §25. **Timing:**
+  conversion and sale dates use the §20.3 kernel on the $/ac land bid (`TimingAction::ConvertHbu`/`SellFee`); the
+  `NearRandomWalk` control is mandatory (INV-MKT-5).
@@ -910,1 +917,3 @@
-    returns: ReturnDecomposition, label: ValueLabel }
+    returns: ReturnDecomposition, deal: Option<DealLimits>, label: ValueLabel }
+pub struct DealLimits { bid_ceiling: Option<ClaimRef>, ask_floor: Option<ClaimRef>, shading: ClaimRef /* r̃ */,
+    reference_class: RefClassRef }
```

### C14. Mill fixtures in the plan: GATE-MILL-01's 16 answers, binding stage, option card, closure bound

*Sections:* §18.3, §18.6, §18.10, §18.13. *Fixes:* BD-371, BD-372, BD-373, BD-375, BD-376. *Net:* +1,324 B.

GATE-MILL-01 (BD-375) must reproduce 16 card × state cases "to the cent", but the plan holds only the
sawmill's four. The other twelve, and the meaning of "price", "log cost" and "residue" for treating, OSB and pulp,
live in E218–E228 (external). INV-MILL-1 and GATE-MILL-03 say "close within bounds" with no bound (BD-373, BD-376).
`mill card check` returns "the binding stage" and `mill option compare` "three values and the flip price", but
neither has a known answer (BD-371, BD-372).

The fixes define the shocks once (product revenue −20%, which equals the sawmill's −$100/MBF at $500/MBF; +$10 per
green t of feed) and tabulate the 16 answers from the §18.1 base rows. The closure bound reuses C5's linear
half-width rule, which is exactly 0 for exact-rational Sim fixtures. The option KA is the smallest case that shows
"a mothballed mill is not costless": idling beats running a loss-making year only after its own idle, mothball and
restart costs are charged. The
flip contribution −859/176 ≈ −$4.88m is solved jointly over both periods. All numbers are DERIVATION
`r3_p3b_arith.py` N10–N12.

```diff
@@ -370,1 +370,5 @@
-  (recovery, OEE, kiln yield, downgrade, kWh/MBF; E240), credited only where the binding stage allows (INV-MILL-3).
+  (recovery, OEE, kiln yield, downgrade, kWh/MBF; E240), credited only where the binding stage allows (INV-MILL-3).
+- **Binding stage:** on each draw the stage with the highest need ÷ practical capacity binds, and output is the
+  least stage capacity in output units. KA (DERIVATION N10): the 200 MMBF sawmill takes 1.111m green t;
+  recovery 180 → 190 BF/t would give 211.1 MMBF, but kilns hold 205 MMBF, so 5,000 MBF ($2.5m at $500/MBF) is
+  credited, not E220's $5.56m; claiming more refuses 174.
@@ -414,1 +418,4 @@
-  brackets where action ordering changes and the increment over the best lawful fixed action (§20.9; 189 for plugs).
+  brackets where action ordering changes and the increment over the best lawful fixed action (§20.9; 189 for plugs).
+  KA (DESIGN, DERIVATION N12): annual steps, d = 1/1.1; contribution $12m or −$8m, each 0.5, iid; idle −$3m/yr,
+  mothball −$1m, restart −$2m, close +$5m net; at t=2 run $60m, idle $58m, closed $0. Running at t=0 in a low year:
+  run $44.40m, idle $47.94m, close $5.00m, so idle; run wins iff the low contribution exceeds −859/176 ≈ −$4.88m.
@@ -509,1 +516,2 @@
-- **INV-MILL-1** Dry solids and water close within bounds, never via a log scale or BF yield (FFOREST-REF-106/109).
+- **INV-MILL-1** Dry solids and water each close: |in − out − Δstock| ≤ the linear sum of the measured terms' 95%
+  half-widths (§17.7), 0 for exact-rational Sim fixtures; never via a log scale or BF yield (106/109; open → 173).
@@ -544,3 +552,13 @@
-- **GATE-MILL-01 (M2).** Match cash/fibre outputs for sawmill, treating, OSB and pulp × four card states
-  (base, price, log cost, residue shock). Check §18.7's 42.35 h and 535 for missing closure. Three plants each
-  for duplicate residues (172), uncarded BF conversion (106), out-of-domain (210) and cost-basis mix (175) refuse.
+- **GATE-MILL-01 (M2).** Match EBITDA ($m, exact rationals) for four cards × four states: base (§18.1); price =
+  product revenue −20%; log = +$10 per green t of feed (treating: per MBF of untreated feed); residue = loss of
+  every external residue outlet plus disposal (DESIGN, DERIVATION N11):
+
+| Card | Base | Price | Log | Residue |
+|---|---|---|---|---|
+| Sawmill | 12.00 | −8.00 | 0.888889 | 0.00 |
+| Treating | 2.00 | −9.60 | 1.00 | 2.00, no external residue |
+| OSB | 19.90 | −12.86 | 12.295 | 19.90, residues burned |
+| Pulp | 114.00 | 24.00 | 87.00 | 114.00, black liquor internal |
+
+  Check §18.7's 42.35 h and 535 for missing closure. Three plants each for duplicate residues (172), uncarded BF
+  conversion (106), out-of-domain (210) and cost-basis mix (175) refuse.
```

### C15. ADR sweep §17.8 (ADR-WOOD-01…09)

*Sections:* §17.8. *Fixes:* ADR sweep. *Net:* +2,312 B.

Every *Why* is one clause ("Dated cash follows custody and title"; "Atomic §28 reservations prevent double
booking"). That states the decision's effect, not the reason it beats the alternatives. The rewrite adds the
reason (risk allocation, nonlinear log rules, deadlock order, D-12's zero recount) and gives each rejected
alternative its own reason. ADR-WOOD-08 now records that the same pinned solver serves §19's network clearing (C3).

```diff
@@ -133,25 +133,44 @@
-- **ADR-WOOD-01 — Type contract states and allocate risk.** *Why:* Dated cash follows custody and title (E188).
-  *Rejected:* Scalar contracts hide risk. Cost-plus lacks baseline evidence (OPEN-WOOD-3).
-- **ADR-WOOD-02 — Use downstream cut-DAG bucking.** *Why:* It evaluates nonlinear log-rule quantities exactly
-  (§17.4).
-  *Rejected:* Greedy misses combinations. Static sort tables miss live netbacks. Upstream DP mixes prices with
-  geometry.
-- **ADR-WOOD-03 — Use a fenced ledger per physical capacity.** *Why:* Atomic §28 reservations prevent double
-  booking.
-  *Rejected:* Unkeyed pools hide the scarce unit. Unordered locks can deadlock.
-- **ADR-WOOD-04 — Keep stranded lots in custody.** *Why:* The accounting survives a failed route (INV-WOOD-4).
-  *Rejected:* Unbounded disposal arcs hide infeasibility.
-- **ADR-WOOD-05 — Use regional uncalibrated cost priors.** *Why:* The ±25% DESIGN band exposes sensitivity (§17.5).
-  *Rejected:* BC dollar levels change basis. Point priors erase uncertainty.
-- **ADR-WOOD-06 — Keep observations distinct from offers.** *Why:* Weighted transactions have retrospective support
-  (§19.4).
-  *Rejected:* Casting aggregates to offers invents expiry and commitments.
-- **ADR-WOOD-07 — Certify separability at M0–M2.** *Why:* Independent optima qualify only when shared rows close
-  (§16).
-  *Rejected:* An early joint MILP exceeds the wedge budget and lacks a certifying in-process solver (X3).
-- **ADR-WOOD-08 — Use `fnx-algorithms =0.4.1` integer network simplex.** *Why:* Minor-unit arcs support exact
-  replay.
-  *Rejected:* General event simulation wastes compute outside queues. Model calls add latency and cannot replay.
-- **ADR-WOOD-09 — Apply §17.7 before executing quotes or reservations.** *Why:* MVC-0/1 lacks expiry, slots and
-  crews.
-  *Rejected:* Early execution has no feed. Synthetic books are not commitments (162).
+- **ADR-WOOD-01 — Type contract states and allocate risk.** *Why:* The owner's dated cash depends on where custody
+  and title pass and on who bears volume, quality, price, weather, access and execution risk (E188). A typed state
+  machine with a cash rule per state (§17.3) makes form comparison exact and a lump-sum per-load action refusable.
+  *Rejected:* A scalar price per form hides who bears which risk and when cash moves. Cost-plus in baselines would
+  rank a form with no observed practice (OPEN-WOOD-3).
+- **ADR-WOOD-02 — Use downstream cut-DAG bucking.** *Why:* Log value depends on where every cut falls, and log
+  rules are nonlinear in diameter and length. A DP over discrete cut stations scores each log exactly and finds
+  the stem's optimum ($29 vs greedy $23, §17.4), and quota prices enter the same recursion as λ_d.
+  *Rejected:* Greedy takes the best first log and misses better combinations. Static sort tables ignore live
+  netbacks. An upstream DP that mixes price lookup into geometry must rebuild the graph for every price change.
+- **ADR-WOOD-03 — Use a fenced ledger per physical capacity.** *Why:* Crews, trucks, landing slots, gate windows
+  and quotas are each scarce at one place and time, and no unit may be booked twice. A §28 compare-and-swap per
+  ledger gives one winner per unit, and canonical ledger order makes multi-ledger commits deadlock-free.
+  *Rejected:* Unkeyed pools hide which unit is scarce, so a conflict cannot be explained or priced. Locks taken
+  in request order deadlock on opposite-order requests.
+- **ADR-WOOD-04 — Keep stranded lots in custody.** *Why:* Cut wood that cannot reach a mill still exists, degrades
+  and costs money. Custody with a degrade clock dates the loss, and conservation (INV-WOOD-1, INV-WOOD-4) catches
+  any lot that vanishes.
+  *Rejected:* An unbounded disposal arc lets the optimizer dump wood for free, hiding route infeasibility and
+  overstating plan value.
+- **ADR-WOOD-05 — Use regional uncalibrated cost priors.** *Why:* No public source calibrates Southern logging and
+  haul cost at plan resolution, so the honest prior is a modelled level with a stated band. The ±25% DESIGN band
+  shows each decision's sensitivity, and KILL-WOOD-2's 10-K check can falsify it.
+  *Rejected:* BC dollar levels import another terrain, wage and system basis. A point prior erases the
+  uncertainty that decides close calls.
+- **ADR-WOOD-06 — Keep observations distinct from offers.** *Why:* A price series is a retrospective weighted
+  average over a reporting support (§19.4); an offer is a forward commitment with expiry, quantity and conditions.
+  Distinct types and G-OFFER-1 stop a plan from booking wood against a number nobody bid.
+  *Rejected:* Casting aggregates into offers fabricates expiry, quantity and acceptance (162).
+- **ADR-WOOD-07 — Certify separability at M0–M2.** *Why:* Stand optima are jointly optimal only when no shared
+  haul, mill or quota row binds, and the shared-row checker proves that at fixed prices or names the binding row
+  (§16). That answers most FS-1 plans exactly without a joint solver; GATE-WOOD-02 measures how often rows bind.
+  *Rejected:* An early joint MILP exceeds the wedge budget and has no in-process solver that emits a replayable
+  certificate (X3).
+- **ADR-WOOD-08 — Use `fnx-algorithms =0.4.1` integer network simplex.** *Why:* Dispatch and §19.3 network clearing
+  are min-cost flows, which network simplex solves exactly. Integer minor-unit costs and a pinned version make the
+  result and its tie-breaking byte-replayable.
+  *Rejected:* General discrete-event simulation spends compute on queues that do not change routing. A model call
+  per dispatch adds latency and cannot replay.
+- **ADR-WOOD-09 — Apply §17.7 before executing quotes or reservations.** *Why:* Executable dispatch needs offer
+  expiry, mill daily slots and crew capacity, and the MVC-0/1 recount found no public source with them (D-12).
+  Building execution first would test it only on invented inputs, so M0–M1 use fixed-price checks and shocks.
+  *Rejected:* Early execution has no admissible feed. Synthetic books are not commitments and would make recourse
+  look feasible (162).
```

### C16. ADR sweep §26.7 (ADR-DEC-01…09)

*Sections:* §26.7. *Fixes:* ADR sweep. *Net:* +1,629 B.

Each *Why* is one sentence, several of them pointers ("§26.12 shows a decisional decoy flip"; "Replay audits
each decision (§27)"). The rewrite states the mechanism behind each choice: why digests point only to parents,
why the tiers differ in evidence, why EV under a CVaR limit resists decoys when minimax regret does not, and why a
missing tail must never pass a ceiling. ADR-DEC-06 and ADR-DEC-07 now connect to the typed objectives (C9) and the
company score (C12).

```diff
@@ -1088,23 +1088,37 @@
-- **ADR-DEC-01 — Use the acyclic graph in §26.3.** *Why:* Parent-only pointers expose stale plans (192).
-  *Rejected:* Mutable plans defeat ratification audit. Cyclic digests cannot be constructed bottom-up.
-- **ADR-DEC-02 — Use separate quote and strategic tiers.** *Why:* Expiry governs commitments and later decisions
-  need contingent policies.
-  *Rejected:* A single tier treats hypothetical future spot prices as current offers.
-- **ADR-DEC-03 — Freeze the slate and lead with EV/CVaR and leave-one-out.** *Why:* §26.12 shows a decisional decoy
-  flip.
-  *Rejected:* Minimax regret depends on irrelevant options. Refreezing after results invites selection.
-- **ADR-DEC-04 — Carry estimated tails or an Indeterminate path.** *Why:* A $1m loss with 4% probability is
-  invisible to VaR95 (§26.4).
-  *Rejected:* VaR-only ceilings hide tail size. Silent fallback fabricates an estimator (193).
-- **ADR-DEC-05 — Use OperatingPlan as the PlanOfRecord body.** *Why:* One schema tests planning across all worlds
-  (IW-05).
-  *Rejected:* Separate Sim and deployment schemas allow rehearsal to miss release constraints.
-- **ADR-DEC-06 — Type the mandate objectives.** *Why:* Cash and constraint priorities differ by owner (E194).
-  *Rejected:* One fixed objective conceals whose economics the solver optimizes.
-- **ADR-DEC-07 — Gate recurring scores with §25 QoE controls.** *Why:* An agent can otherwise improve a score by
-  selling finite rights (E237).
-  *Rejected:* Advisory flags leave the reward available (198).
-- **ADR-DEC-08 — Score frozen policy and plan artifacts.** *Why:* Replay audits each decision (§27).
-  *Rejected:* Per-step model calls amplify cost and defeat deterministic replay.
-- **ADR-DEC-09 — Apply §17.7 to quote recourse.** *Why:* Expiry and capacity govern feasible actions.
-  *Rejected:* Synthetic receipts cannot establish actual headroom (162).
+- **ADR-DEC-01 — Use the acyclic graph in §26.3.** *Why:* Policies, certificates, cards and plans depend one way,
+  so each stores only its parents' digests. A superseded parent then makes every descendant stale (192), which is
+  what ratification audit needs.
+  *Rejected:* Mutable plans can change under their signature. Cyclic digests cannot be computed, since each needs
+  the other first.
+- **ADR-DEC-02 — Use separate quote and strategic tiers.** *Why:* Inside live offers' expiry, choices commit to
+  real prices and capacity; beyond it, the owner picks policies that react to prices not yet seen. The tiers need
+  different pricing modes and evidence.
+  *Rejected:* A single tier treats hypothetical future spot prices as current offers.
+- **ADR-DEC-03 — Freeze the slate and lead with EV/CVaR and leave-one-out.** *Why:* Minimax regret changes its
+  winner when an irrelevant option is added (§26.12 decoy), while EV under a CVaR limit does not. Freezing before
+  evidence stops slate edits after results, and leave-one-out shows reliance on any one alternative.
+  *Rejected:* Minimax regret depends on irrelevant options. Refreezing after results invites selection.
+- **ADR-DEC-04 — Carry estimated tails or an Indeterminate path.** *Why:* VaR95 can be $0 while CVaR95 is $800k
+  (§26.4), so VaR alone hides the loss that matters. A card carries a tail with its estimator, or Indeterminate
+  with the path to one, and Indeterminate never passes a ceiling.
+  *Rejected:* VaR-only ceilings hide tail size. A silent fallback fabricates an estimator (193).
+- **ADR-DEC-05 — Use OperatingPlan as the PlanOfRecord body.** *Why:* The body rehearsed in Sim is the body
+  ratified and released (IW-05), so rehearsal tests the constraints release enforces. One schema checks
+  tolerances, triggers and line conformance identically in every world.
+  *Rejected:* Separate Sim and deployment schemas let rehearsal pass fields release never checks.
+- **ADR-DEC-06 — Type the mandate objectives.** *Why:* A REIT, a TIMO, a family and a Crown licensee maximize
+  different quantities under different constraints (E194). Typing each with its rate, horizon and constraints
+  (§26.6) makes the optimizer's target explicit, and a missing term refuses (199).
+  *Rejected:* One fixed objective hides whose economics the solver optimizes.
+- **ADR-DEC-07 — Gate recurring scores with §25 QoE controls.** *Why:* An agent scored on recurring earnings can
+  raise them by selling land, overcutting or deferring reforestation, all finite or borrowed gains (E237). The
+  nine checks run first and flagged items refuse in recurring scores, which removes that reward.
+  *Rejected:* Advisory flags leave the reward in place, and an optimizer will take it (198).
+- **ADR-DEC-08 — Score frozen policy and plan artifacts.** *Why:* A digested artifact replays exactly and can be
+  audited later (§27). It is also scored across thousands of worlds at fixed cost, with the agent's reasoning
+  finished before freezing.
+  *Rejected:* Per-step model calls multiply cost by worlds × steps and make replay non-deterministic.
+- **ADR-DEC-09 — Apply §17.7 to quote recourse.** *Why:* Recourse inside the quote horizon uses real offers, slots
+  and crews, whose expiry and capacity decide feasibility. Until GATE-WOOD-05 admits a feed, recourse is checked
+  at fixed prices only, and GATE-DEC-01 records quote recourse as untested.
+  *Rejected:* Synthetic receipts cannot show actual headroom, so feasibility would be invented (162).
```

### C17. ADR sweep §18.8 (ADR-MILL-01…07)

*Sections:* §18.8. *Fixes:* ADR sweep. *Net:* +1,377 B.

All seven *Why* paragraphs are a single sentence. ADR-MILL-05 is a pointer ("The empirical envelope covers
pre-gate studies (§18.7)"). The rewrite states the reason for each choice: what FS-1's owner actually sees of a
mill, why evidence layers differ, why dispatch and asset choices need different cost bases, why only separate
dry-solid and water balances close, and how below-market transfers hide an uneconomic mill.

```diff
@@ -438,20 +438,32 @@
-- **ADR-MILL-01 — Use outlet cards until the M2 mill unlock.** *Why:* FS-1 primarily sells standing timber (B4).
-  *Rejected:* Early full twins exceed the wedge. Saw-line twins lack matched recovery data.
-- **ADR-MILL-02 — Use four-layer cards, validity boxes and a capacity triple.** *Why:* Test evidence, assumptions
-  and economic limits differ (E221).
-  *Rejected:* Maximizing BF ignores value. Extrapolation drops the evidence boundary (210).
-- **ADR-MILL-03 — Use margin for dispatch and full cash for asset choices.** *Why:* Marginal loads and sustained
-  operation incur different costs.
-  *Rejected:* Average cost misallocates fixed costs and capex (175).
-- **ADR-MILL-04 — Close dry solids and water and assign each residue once.** *Why:* Fibre and realized by-product
-  economics must reconcile.
-  *Rejected:* Board feet cannot close mass (173). Two dispositions double revenue (172).
-- **ADR-MILL-05 — Gate kiln worker surfaces on GATE-MILL-02.** *Why:* The empirical envelope covers pre-gate studies
-  (§18.7).
-  *Rejected:* Ungated surfaces lack held-out charge evidence (176). Reduced surfaces lack control validation.
-- **ADR-MILL-06 — Project downstream mills as fibre-demand cards.** *Why:* The decision needs substitution and feed
-  demand.
-  *Rejected:* Full converting twins add stages outside that decision.
-- **ADR-MILL-07 — Carry reported and opportunity transfer values.** *Why:* Below-market transfers can hide
-  uneconomic mills (E237).
-  *Rejected:* Reported-only books omit the cost of the foregone sale.
+- **ADR-MILL-01 — Use outlet cards until the M2 mill unlock.** *Why:* FS-1's owner sells standing timber and sees a
+  mill only as an outlet with a price, a feed band and closure risk (B4). Outlet cards carry exactly that from
+  §33.8; process cards arrive at M2, when FS-3 needs mill internals.
+  *Rejected:* Early full twins exceed the wedge budget for no FS-1 decision. Saw-line twins need matched recovery
+  data that no public source has.
+- **ADR-MILL-02 — Use four-layer cards, validity boxes and a capacity triple.** *Why:* Test evidence, attested
+  factors, caps and the modelling route carry different evidence classes (E221), so layers show where each number
+  came from. The box refuses extrapolation, and the triple separates what equipment can do, normally does and
+  profitably does.
+  *Rejected:* Maximizing BF recovery ignores product value. Extrapolating outside the box drops the evidence
+  boundary (210).
+- **ADR-MILL-03 — Use margin for dispatch and full cash for asset choices.** *Why:* One more load is worth running
+  if price covers avoidable variable cost, but keeping or building a mill must also cover fixed cost, sustaining
+  capex and capital. One basis for both makes one of the decisions wrong.
+  *Rejected:* Average cost charges fixed cost to marginal loads and hides capex in dispatch (175).
+- **ADR-MILL-04 — Close dry solids and water and assign each residue once.** *Why:* Wood is traded wet and dry
+  and kilns evaporate water, so only separate dry-solid and water balances close. Each residue lot earns revenue,
+  fuel, avoided cost or a liability, but only one, which keeps by-product economics honest.
+  *Rejected:* Board-foot yields cannot close mass (173). Two dispositions for one lot double count revenue (172).
+- **ADR-MILL-05 — Gate kiln worker surfaces on GATE-MILL-02.** *Why:* The §18.7 empirical envelope serves every
+  pre-gate study inside its tested box. A reduced physics surface earns trust only after held-out charges confirm
+  it on one domain.
+  *Rejected:* Ungated surfaces have no held-out charge evidence (176). Reduced surfaces have no control
+  validation, so schedule advice would exceed what was tested.
+- **ADR-MILL-06 — Project downstream mills as fibre-demand cards.** *Why:* To a supplier, paper, tissue and
+  containerboard matter as fibre demand by type, substitution limits and operating rate. The card carries those;
+  grade conversions stay capital candidates with explicit diffs.
+  *Rejected:* Full converting twins add stages that no FrankenForestry decision reads.
+- **ADR-MILL-07 — Carry reported and opportunity transfer values.** *Why:* An integrated firm can sell its logs to
+  its mill below market, so the mill looks profitable while the forest underearns (E237). Carrying both values
+  shows the gap, which §25.3 class 3 flags.
+  *Rejected:* Reported-only books omit the foregone sale at market and hide an uneconomic mill.
```

### C18. Quota prices for bucking: bisection plus a Lagrangian certificate

*Sections:* §17.4. *Fixes:* BD-192. *Net:* +373 B.

§17.4 puts λ_d in the recursion but never says how λ_d is set. BD-192 then requires
`one_stem_one_pattern_per_draw` to "hold mill and period quotas" while "LP-dual pattern pricing stays off (λ_d = 0)
until §16's solver unlock". With λ_d = 0 the DP ignores the quotas, so the bead contradicts itself. Bisection on each
binding quota's price needs no LP solver, works at M0, and yields the standard Lagrangian upper bound, so the
existing "certified gap ≤ 1%" target has a computable U. The KA is the smallest binding case: two stems, one
sawlog slot, L = U = $52 at λ = 6 (DERIVATION `r3_p3b_arith.py` N14).

```diff
@@ -65,2 +65,6 @@
-processing penalty (E214), q the log's volume on d's quota basis, λ_d ≥ 0 that quota's dual (0 if slack); ties
-break on canonical lot keys (B4:286–289). Vertices are discrete cut heights, so non-linear log rules (§8) score
+  processing penalty (E214), q the log's volume on d's quota basis and λ_d ≥ 0 quota d's price: 0 when slack,
+  else found by bisection on [0, max netback per unit] until the stems' DP choices meet the quota (canonical quota
+  order, 30 halvings). U(λ) = Σ_stems max_pattern(value − λ·q) + λ·cap bounds every feasible plan; L is the best
+  feasible pattern set. KA (DERIVATION N14): two stems, sawlog $29 using 1 quota unit or pulp $23, quota 1: λ = 6,
+  L = U = $52. Ties break on canonical lot keys (B4:286–289). Vertices are discrete cut heights, so non-linear
+  log rules (§8) score
```

### C19. GATE-MKT-03: state the registered exclusion rule (an e-process with a numeric threshold)

*Sections:* §19.13. *Fixes:* BD-206, BD-200. *Net:* +370 B.

GATE-MKT-03 and KILL-MKT-1 turn on "§10's registered prospective rule for exclusion", but no rule,
statistic or threshold is registered, so BD-206 cannot say when a family is excluded. A sign-match e-process fits
the gate. It is valid at any stopping time (Ville's inequality), so the slots can accrue as events happen. It needs
no power calculation, and Indeterminate slots are simply neutral. Under the null "no worse than a blind sign"
(mismatch probability ≤ 0.5) each factor has expectation ≤ 1 for λ ≤ 2. The machinery stays §10.3's; this edit
fixes the parameters. Item for P2: register them (§4). DERIVATION `r3_p3b_arith.py` N5.

```diff
@@ -764,2 +764,5 @@
-  move or unknown sign is Indeterminate (DESIGN); keep all slots. Use §10's registered prospective rule for
-  exclusion. A single mismatch is diagnostic. The gate fails only when that rule excludes every family.
+  move or unknown sign is Indeterminate (DESIGN); keep all slots. **Exclusion (registered with §10.3 before the first
+  event):** E_f = Π_j (1 + λ(x_j − m₀)) over family f's informative slots, x_j = 1 on a sign mismatch, m₀ = 0.5,
+  λ = 1.8; other slots count 1. Exclude f once E_f ≥ 20, so a family no worse than a blind sign is wrongly excluded
+  with probability ≤ 5% (Ville). Five mismatches give 1.9⁵ = 24.76; four give 13.03; a match multiplies by 0.1
+  (DERIVATION N5). A single mismatch is diagnostic. The gate fails only when the rule excludes every family.
```

### C20. Contract cash per state in the plan, replacing the external B4:275–277 rule

*Sections:* §17.3. *Fixes:* BD-191. *Net:* +721 B.

BD-191 requires "each party's cash follows from each valid state and matches an exact oracle on 12
cash-state fixtures", but the rule that maps states to cash is B4:275–277, outside the plan. The table gives the
oracle for the three M1 forms. The later forms (auction, negotiated, long-term) take their underlying column, as
the §17.3 risk table already says. The 12 fixtures can then be written from the plan alone.

```diff
@@ -35,1 +35,10 @@
-work scope, approved scale and risk settlement; each party's cash follows from each valid state (B4:275–277).
+work scope, approved scale and risk settlement. Each party's cash follows from each valid state (DESIGN; later forms
+use their underlying column; each entry is a dated §20.8 `CashflowLine`):
+
+| State entered | Lump-sum standing | Pay-as-cut | Delivered |
+|---|---|---|---|
+| Executed | buyer pays price (or signed instalments), posts bond | buyer posts bond or advance | none |
+| Cutting | none | none | supplier pays logging and haul as incurred |
+| Measuring | none | buyer pays scale × grade schedule per ticket | mill pays delivered price per accepted ticket |
+| Defaulted | bond forfeits per signed remedy; uncut rights revert | same, plus billed tickets | rejected loads stay supplier's |
+| Settled, Closed | escrow released; bond returned net of damages | `Disputed` resolved (§17.7); bond returned | `Disputed` resolved |
```

### C21. Define `CompSet`, the matching rule, the adjustment and the mark

*Sections:* §20.3, §20.8. *Fixes:* BD-213, BD-520. *Net:* +772 B.

`ValueOpinion.comps: Option<CompSet>` uses an undefined type. "Matched" (BD-520, FFOREST-REF-188) and
"evidenced adjustments" (B4:381–386, external) have no rule, so a fresh agent cannot tell a matched comp from an
unmatched one or compute an adjusted price. The rule reuses KILL-VAL-1's thresholds (5 matched deals within 3
years), so the gate, the kill and the mark agree.

```diff
@@ -828,3 +828,6 @@
-- **Comps** record date, exposure, tenure, age and product mix, post-cut inventory, access, easements, bundled
-  assets, working capital and terms, with evidenced adjustments (B4:381–386). NCREIF is paid; public substitutes are
-  SEC deal disclosures, state trust sales, Forest Legacy appraisals and recorded sales (E277).
+- **Comps** record date, exposure, tenure, age and product mix, post-cut inventory, access, easements, bundled
+  assets, working capital and terms. A comp is matched when its region and rights bundle (§22.5) equal the
+  subject's and it is within 3 years. Adjusted $/ac = comp $/ac − Σ_k (comp_k − subject_k) × unit value_k over
+  evidenced attributes k (merchantable inventory at the §19 price, bundled assets, working capital, financing).
+  Mark = median adjusted $/ac of ≥ 5 matched comps, else income corridor only (KILL-VAL-1's rule). NCREIF is paid;
+  public substitutes are SEC deal disclosures, state trust sales, Forest Legacy appraisals and recorded sales (E277).
@@ -913,1 +916,6 @@
-pub enum MarkSource { Transaction(EvidenceRef), Appraisal(EvidenceRef), Model(ClaimRef) }
+pub enum MarkSource { Transaction(EvidenceRef), Appraisal(EvidenceRef), Model(ClaimRef) }
+pub struct Comp { evidence: EvidenceRef, date: ForestTime, region: RegionRef, rights: RightsBundleRef,
+    per_ac: Money, adjustments: Vec<(CompAttr, ClaimRef)>, adjusted: Money }
+pub enum CompAttr { MerchInventory, BundledAssets, WorkingCapital, Financing, Access, Easements }
+pub struct CompSet { subject: AssetRef, matched: Vec<Comp>, unmatched: Vec<Comp> /* never a mark, 188 */,
+    mark: Option<ClaimRef> }
```

### C22. Logging cost per tonne: state the machine-rate composition

*Sections:* §17.5, §17.9. *Fixes:* BD-195, BD-471. *Net:* +512 B.

The logging-system card lists productivity drivers and the cost sources but never says how they combine
into $/t, so BD-195's Southern prior cannot be built into a card. The machine-rate composition is the standard
forestry costing method. Its inputs are exactly the sources §17.5 already names (BT23 ownership and R&M, EIA
diesel, BLS wages), so the edit adds no new data dependency. KA: DERIVATION `r3_p3b_arith.py` N13.

```diff
@@ -82,1 +82,4 @@
-  realizations minus TTPT stumpage (P5B REIT-MACRO-CHECK, M2+; B5:146; OPEN-WOOD-2).
+  realizations minus TTPT stumpage (P5B REIT-MACRO-CHECK, M2+; B5:146; OPEN-WOOD-2). Cost per t =
+  Σ_m (own_m + fuel_m·diesel + crew_m·wage·(1 + fringe) + rm_m) ÷ (t_per_pmh_m · util_m) over the system's
+  machines, per scheduled machine-hour; KA (DERIVATION N13): own $60, 5 gal at $4, 1 crew-h at $25 × 1.4, R&M
+  $15, 25 t/PMH at 80% utilization → $6.50/t.
@@ -210,1 +213,4 @@
-pub struct LoggingSystemCard { kind: SystemKind, productivity: CurveRef, cost: CostPriorRef, domain: ValidityBox }
+pub struct LoggingSystemCard { kind: SystemKind, machines: Vec<MachineRate>, cost: CostPriorRef /* ±25% */,
+    domain: ValidityBox }
+pub struct MachineRate { machine: MachineKind, own_per_smh: Money, fuel_gal_per_smh: ExactQty,
+    crew_h_per_smh: ExactQty, rm_per_smh: Money, t_per_pmh: CurveRef /* slope, size, distance */, util: Ratio }
```

### C23. One home each: drop §26.9's restated QoE table, GATE-DEC-04's restated counts and the doubled slate rule

*Sections:* §26.4, §26.9, §26.12. *Fixes:* BD-516, BD-518; size. *Net:* -1,051 B.

§26.9 restates all nine §25.3 thresholds in a table, and the copies already differ in wording (class 3
omits "same product, node and month"; class 6 rewords the replacement-cost basis). R2_RULES' one-concept-one-home
rule and R3_RULES §1.4 both ask for the restated table to go. BD-518 lags the same way: it maps only five lint
flags, while G-QOE-1 runs all nine. GATE-DEC-04 restates GATE-ACCT-02's fixture counts, and the frozen-slate rule is
stated twice (§26.4 and G-DEC-SLATE), so it keeps one home in §26.9. These cuts pay for part of this review's
growth.

```diff
@@ -1045,2 +1045,1 @@
-- **Frozen slate (G-DEC-SLATE):** frozen and digested before evidence, with any change re-freezing it; every
-  headline reports leave-one-out stability (drop each alternative in turn; does the choice change?).
+- **Frozen slate:** G-DEC-SLATE (§26.9).
@@ -1187,1 +1186,2 @@
-- **G-DEC-SLATE** The slate is frozen and digested before evidence; every headline carries leave-one-out stability.
+- **G-DEC-SLATE** The slate is frozen and digested before evidence, and any change re-freezes it (194); every
+  headline carries leave-one-out stability (drop each alternative in turn and re-choose).
@@ -1189,14 +1189,2 @@
-- **G-QOE-1.** Apply the nine §25.3 pack thresholds before recurring KPIs and company scores. Use the same
-  `rules_version` and trailing window (§25.3). Flagged inputs in recurring scores refuse 198.
-
-| §25.3 class | G-QOE-1 trigger (DESIGN, same rule edition) |
-|---|---|
-| 1, harvest pressure | Harvest >1.10 × sustainable yield |
-| 2, finite monetization | Any finite monetization entering a recurring metric |
-| 3, internal transfer | Internal log price <0.95 × matched delivered price |
-| 4, sustaining spend | Maintenance silviculture and road spend <0.80 × sustaining need |
-| 5, working-capital release | Release >25% of operating cash flow with price >1 SD below its 5-year mean |
-| 6, replacement cost | Absolute book-to-replacement gap >20% of replacement cost |
-| 7, acquisition effects | EBITDA rises, acquisitions supply >half the rise, and same-asset ROIC falls |
-| 8, spot mill earnings | Spot earnings used with spread above its 10-year 90th percentile |
-| 9, reforestation | Spend < dated §23 reforestation schedule |
+- **G-QOE-1.** Apply the nine §25.3 pack thresholds, their only home, before recurring KPIs and company scores.
+  Use the same `rules_version` and trailing window (§25.3). Flagged inputs in recurring scores refuse 198.
@@ -1244,3 +1232,2 @@
-- **GATE-DEC-04 (M4).** Alias of §25.7 GATE-ACCT-02. Supply FS-3 company-period fixtures for each §25.3 class:
-  20 clear flagged, 20 clear unflagged, 142 perturbed flagged and 142 perturbed unflagged (2,916 total).
-  Feed the same record and refusal evidence (198) to the owning gate.
+- **GATE-DEC-04 (M4).** Alias of §25.7 GATE-ACCT-02, which owns the fixtures; G-QOE-1 feeds it the same record
+  and the 198 refusal evidence.
```

## 3. Sweep tables

### 3.1 ADRs

All 39 fail R3_RULES §3: each *Why* is a single sentence or clause (several are pointers, e.g. ADR-MKT-05 "§33 owns the licence admission boundary", ADR-MILL-05 "covers pre-gate studies (§18.7)", ADR-DEC-03 "§26.12 shows a decisional decoy flip"). Most rejected alternatives carry a reason, but some carry only a label (ADR-WOOD-05 "BC dollar levels change basis"; ADR-VAL-04 "Appraisal indexes do not observe transactions"). The fix text is in the named change, one diff per section.

| ADRs | Failure | Fix |
|---|---|---|
| ADR-WOOD-01…09 | one-clause *Why*; WOOD-05 and WOOD-08 rejections are labels | C15 |
| ADR-MILL-01…07 | one-sentence *Why*; MILL-05 is a pointer | C17 |
| ADR-MKT-01…07 | one-sentence *Why*; MKT-05 a pointer (probe); MKT-05 lacks the fitted-parameter rejection | C6 |
| ADR-VAL-01…07 | one-sentence *Why*; VAL-02 has no magnitude (probe) and no global-default rejection | C7 |
| ADR-DEC-01…09 | one-sentence *Why*; DEC-03 and DEC-08 are pointers | C16 |

### 3.2 Beads

Scope: every bead whose title or done_when cites §17–§20 or §26 (65, by script over `beads.tsv`), plus the WP-06 and WP-11m exits and M2 beads that depend on this part's types (BD-210, BD-226, BD-228, BD-229, BD-379), the probe-routed BD-105 and the WP-16 seal re-run BD-528. Failures:

| Bead | Plan gap | Fix |
|---|---|---|
| BD-105 | Layering break (probe): §33.8 `AnalogMillUniverse` (S0) holds §19.9 `MarketNode`/`MarketEvent` (K). | C1 plus P5B item 1. Add: "`AnalogMillUniverse` holds only S0 `AnalogMillNode`/`AnalogMillEvent` rows (`cargo xtask scope`: no fforest-market import in fforest-core); `MarketNode::from` keeps haul_cell and opened_at None." |
| BD-128 | Lags plan: "field set identical to §17.6", but §17.6 lists no field set. | Replace with "field set identical to §13.4 `RouteClaim`; §17.6 reads `MarketNode.haul_cell` and `opened_at`" (C1). |
| BD-191 | Algorithm external: cash per state is B4:275–277. | C20 puts the table in §17.3. Replace "each party's cash follows from each valid state" with "each party's cash per state matches §17.3's table" (767 → ≈780 chars). |
| BD-192 | Self-contradiction: quotas must hold while λ_d = 0 until §16's unlock; no rule sets λ_d. | C18. Replace "LP-dual pattern pricing stays off (λ_d = 0) until §16's solver unlock, then a" with "§17.4 bisection sets quota prices (two-stem KA: λ = 6, L = U = $52, `quota_price_bisection`); a" (774 → ≈760). |
| BD-195 | Algorithm missing: no rule combines rates, fuel, wages and productivity into $/t. | C22. Add "`machine_rate_ka` gives $6.50/t on §17.5's KA". |
| BD-196 | Undefined types (`ProductSpec`, `ReportingSupport`, `Weighting`, `NotCalibrated`); `MarketNode` lacks haul_cell. | C1, C3. Replace "(MeasurandId, MoneyBasis and a first-publication snapshot digest)" with "(§19.9 fields, incl. ProductSpec and ReportingSupport); MarketNode with haul_cell and Option opened_at" (786 → ≈790). |
| BD-198 | Algorithm outside the part: KA-12's +0.000/+0.047/+1.037% rest on §27.12 toy inputs the plan does not print. | P4 item 3 (print KA-12's inputs). No P3B text change. |
| BD-199 | Threshold uncomputable at M1: HHI on "economic capacity" needs M2 cost curves. | C1. Replace "reachable economic capacity" with "reachable practical capacity (`capacity_basis: practical`), 10,000 / 5,000 / 10,000 on §19.3's KA". |
| BD-200 | Probe: one supply and one demand curve cannot express MinCostWelfare; fnx is M2-only; edge cases unstated. | C3. New done_when (648 chars) in §3.3; MinCostWelfare moves to NB-1. |
| BD-205 | Lags plan: GATE-VAL-01 lists "§20.3 timing fixture"; the bead omits it. | Add "and NB-2's §20.3 timing record" (457 → ≈490). |
| BD-206 | Threshold with no value: exclusion is "§10.3's prospective rule", which has no parameters. | C19. Replace "Only §10.3's prospective rule may exclude members." with "The §19.13 e-process (λ 1.8, m₀ 0.5) excludes at E ≥ 20: five mismatches 24.76 excluded, four 13.03 kept." |
| BD-212 | Probe: no road cost or net rule, B4:416–418 and B4:299–302 external, no early-use refusal, undefined `MeasurementKind`, 166 fix_cmd loops. | C4, C5. New done_when (650 chars) in §3.3. |
| BD-213 | Undefined type `CompSet`; matching and adjustment rules external (B4:381–386). | C21. Add "`comp_mark_median_of_five`: mark = median of ≥ 5 matched comps, else corridor". |
| BD-220 | Algorithm missing: no headline choice rule; `DominanceFlag` names no dominating alternative. | C8. Replace "(VaR95, CVaR95, breach probability and bounds, or Indeterminate{path})" with "(§26.8)" and add "`headline_rule_ka`: §26.4's KA picks C at limit 1.0, A at 2.0; A FsdDominates B, C SsdDominates B" (779 → ≈790). |
| BD-223 | Threshold mismatch: "Indeterminate on 6 fixtures within 2·SE"; §14.7 stops at 2.576·SE. | Replace "within 2·SE" with "with abs(net) < 2.576·SE at n = 4,096 (§14.7)". |
| BD-225 | Wrong number: CP at 4/36 is 23.6% (0.23648), not 23.7%. | C10. Replace "23.7%" with "23.6%". |
| BD-236 | Undefined fields: OwnImpact's baseline flow and basket volume are held by no type. | C3 adds `ResponseModel::OwnImpact { eta, baseline_flow, basket_volume }`; cite it in place of "(eta …, share)". |
| BD-370 | Layering break: builds `CapacityTriple`/`EconomicCapRule` in fforest-mill (M2), though K's `MarketNode` uses them. | C1. Replace "CapacityTriple with a serializable EconomicCapRule" with "fforest-market::market's CapacityTriple re-exported, `economic` set by T-Cards". |
| BD-371 | Non-outcome: "returns the binding stage per draw" with no expected answer. | C14. Add "`binding_stage_ka`: kilns bind; 5,000 MBF ($2.5m) credited, more refuses 174". |
| BD-372 | Non-outcome: option compare "returns three values … and the flip price" with none stated. | C14. Add "`mill_option_ka`: run $44.40m, idle $47.94m, close $5.00m; flip −859/176". |
| BD-373 | Threshold with no value: "close … within bounds". | C14 INV-MILL-1 bound; add "residual 0 on Sim fixtures". |
| BD-375 | Algorithm external: 12 of 16 expected values live in E218–E228. | C14. Replace "reproduce E218–E228 and E239" with "reproduce §18.13's 16-cell table". |
| BD-376 | Threshold with no value: "closing … within bounds". | C14. Replace "within bounds" with "to residual 0 (INV-MILL-1)". |
| BD-471 | Missing refusal code: `unit_beyond_cable_bound_refused` names none. | Add "(P2 FFOREST-REF-210, edge `domain.slope`)". |
| BD-518 | Lags plan: five lint flags, while G-QOE-1 runs all nine §25.3 classes. | C23. Replace the five-flag mapping with "each lint flag maps to exactly one of §25.3's nine classes, and all nine run before any score". |
| BD-519 | Undefined types: `KpiEffect`, `KpiId`; no `FinancingBase`. | C2, C12. Add "`FinancingBase`, `KpiConstraint`, `ProgramResult` goldens round trip". |
| BD-520 | Undefined rule: "matched" comp; no bid limit outcome. | C13, C21. Add "`bid_ceiling_ka` gives $9.05m (§20.5); under 5 matched deals refuses 187". |
| BD-522 | Probe: no refusal for an infeasible program; no financing base, loss or bound definition. | C2. New done_when (718 chars) in §3.3. |
| BD-524 | Undefined types: the REIT/TIMO objectives cannot be evaluated (unit variant; IRR vs NPV). | C9. Add "the REIT card uses `ReitDistNavPerShare` with all terms set". |

Pass (43): BD-184, BD-190, BD-193, BD-194, BD-197, BD-201, BD-202, BD-203, BD-204, BD-207, BD-210, BD-211, BD-214, BD-215, BD-216, BD-217, BD-218, BD-219, BD-221, BD-222, BD-224, BD-226, BD-227, BD-228, BD-229, BD-256, BD-263, BD-374, BD-377, BD-378, BD-379, BD-404, BD-473, BD-475, BD-516, BD-517, BD-521, BD-523, BD-525, BD-526, BD-527, BD-528, BD-529. BD-404 cites §26 only for an existing verb row (`plan diff`); BD-228 depends on this part's VOI front end, which exists; BD-227's $4.22/ac/yr and BD-219's OC 0.970/0.042 and CP 29.2% reproduce in `r3_p3b_arith.py`.

### 3.3 New and rewritten done_whens

Each is at most 800 characters (checked by `sweep.py`). NB-1 and NB-2 are new beads whose ids the lead allocates.

| Bead | Chars | done_when |
|---|---|---|
| BD-200 | 648 | §19.3, §19.9 and §19.13: `ResponseFamily` holds a `ResponseModel` (CurveClearing or OwnImpact) and `NotCalibrated`, so a calibrated family fails compilation. PartialEq reproduces (86.667,18.667) and (80.952,19.810), selects the least traded quantity on a tied fixture, returns NoTrade when S(0) > D(0) and CapacityBound when the curves never cross. The `market stress --layer 2` e2e output carries world_condition_id and calibration: none (INV-MKT-2). A missing condition returns FFOREST-REF-179 and a point elasticity FFOREST-REF-104 (INV-MKT-4). Only the §19.13 registered e-process removes a member. MinCostWelfare network clearing is NB-1 (M2). |
| BD-212 | 650 | §17.5, §17.7: `woodflow road appraise --segment --upgrade-class <from>:<to> --world --index --rate` returns a RoadAppraisal matching §17.5's KA (PV with road $420,000.00; net −$80,952.38 with access at t=3, +$29,264.26 at t=10); booking the upgraded class before ready_at refuses FFOREST-REF-163 naming the pending job or approval. `woodflow reconcile --lot` on §17.7's KA reports bound 34.4 t, gap −90 t and FFOREST-REF-166 (exit 4) naming the moisture and SG sample (highest net VOI), with 55.6 t Disputed outside revenue; the 945 t case reconciles; a gap no measurement separates refuses P2's FFOREST-REF-104. Both verbs pass e2e with NDJSON logs. |
| BD-522 | 718 | §20.4, §20.9: `fforest value capital program check --program P --bootstrap 1000` returns a ProgramResult and strategic-tier card under the mandate objective, liquidity floor, covenant tests and joint-draw CVaR on loss against the do-nothing mean. A program whose do-nothing bundle breaches the floor refuses FFOREST-REF-157 naming the constraint, first breach date and breach share. The budget shadow price is a DiscreteIncremental re-solve (0.6 per $ on §20.4's KA). 799/1,000 is fragile, 800/1,000 stable, with MC SE. Trailing-3-year harvest above 1.10 × sustainable yield is flagged (§25.3 class 1) and refuses 198 in a recurring score. Marginal CVaR, an option plug and a missing objective return 123, 189 and 199. |
| NB-1 | 461 | §19.3 network KAT: with 1 t blocks MinCostWelfare gives flows 90/30 and node-1 band [21.9, 22.1]; a fixture with every bid below every ask returns zero flow through the bypass; costs are i64 minor units and flows replay byte-identically on x86_64-linux and aarch64-darwin; a CurveClearing family under `market stress --layer 2` carries world_condition_id and NotCalibrated; fnx-algorithms =0.4.1 is imported only by fforest-market::market (`cargo xtask scope`). |
| NB-2 | 466 | §20.3 one-step KAT in exact rationals (cut $1,536.85 vs wait $1,739.90/ac at $18/t; martingale wait $1,497.24; $2,236.85 vs $1,947.90 at $25/t; break $20.89/t); the 64-bin GridSpec solve gives V_lo ≤ V_hi in every state, certified states agree and the rest are listed in `unresolved`; a `TimingAction::SellFee` land-bid fixture without a NearRandomWalk world refuses FFOREST-REF-178; ReservationSchedule round-trips its golden; GATE-VAL-01 (BD-205) cites the record. |

- **NB-1** (WP-06, M2): "§19.3 MinCostWelfare network clearing on fnx-algorithms"; depends on BD-200, BD-210 and the M2 fnx admission.
- **NB-2** (WP-06, M1): "§20.3 ReservationSchedule timing kernel with GridSpec enclosure"; depends on BD-198 and BD-202. BD-205 then depends on NB-2.

**Coverage: ADRs checked 39/39; beads checked 72/72** (29 fail, 43 pass; 2 new beads proposed).

## 4. Items for other parts

| To | Item | Why |
|---|---|---|
| P5B | 1. Retype §33.8 `AnalogMillUniverse` to S0 DTOs `AnalogMillNode { id, kind, haul_cell: CellId, nameplate, practical, outlets, opened_at: Option<ForestTime> }` and `AnalogMillEvent`; update BD-105 and FMT-MILLU-1. | C1; probe BD-105 (S0 must not name K types). |
| P5B or core owner | 2. Define `enum ProductClass` (used in §12, §16, §33.8; no definition). Proposed: Sawlog, ChipNSaw, Veneer, Pole, Pulpwood, Fuelwood, Residue, Lumber, Panel, Pulp. | `ProductSpec.class` (C1). |
| P5A | §30.6 FF-NX-00: add `fforest-market::market` (M2, MinCostWelfare) as an fnx consumer beside `woodflow`. | C3, NB-1. |
| P3A | §13.4: list `RoadClass` variants (proposed Paved, AllWeather, DryWeather, Native, Closed); `CellId` for `MarketNode.haul_cell`. | C4's `--upgrade-class <from>:<to>`, C1. |
| P4 | 1. §27.4 `ScenarioIndex` has no rate or inflation path; add `rates: RatePathId` so financing (C2) and discounting draw jointly. 2. `MarketCondition::OwnImpact` should carry §19.9's `ResponseModel::OwnImpact` fields. 3. §27.12: print KA-12's toy inputs (BD-198, BD-236). 4. §28 `Mandate.tail_ceiling` ≤ the IPS `MandateCard.cvar.max_loss`. | C2, C3, C9. |
| P2 | 1. §10.3: register GATE-MKT-03's e-process parameters (λ 1.8, m₀ 0.5, threshold 20). 2. `registries/measurements.toml`: rows with `confounds_with` for check cruise, taper audit, head calibration, deck sample, moisture and SG sample, load trace, scale certificate, conversion-card audit. | C19, C5. |
| Lead | 1. Allocate FFOREST-REF-157 `CapitalProgramInfeasible` (exit 3) to P3B; its block 160–199 is full and 157 is free. 2. Allocate ids for NB-1 and NB-2. 3. Copy `r3_p3b_arith.py` into `planning/repro/`. 4. Optional: rename `MandateCard` to `IpsCard` (mentions in §0.6, §20.6, §26.1, §26.8, FMT-DECCARD-1, BD-522, BD-524, REF-199's name) to end the clash with §28's `Mandate`. | C2, §3.3, C10, C9. |

