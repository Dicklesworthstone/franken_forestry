# Review Round 1 (Gemini / `agy_1`) — `P3B.md` (§17–§20 Woodflow, Mills, Markets, Valuation; §26 DecisionCards, PlanOfRecord, Company Tier)

**Reviewer:** `agy_1` (Gemini)  
**Target reviewed:** `planning/plan_parts/P3B.md` (1,364 lines, `sha256:5ba39819bf11ad50`, authored by `cc_1`)  
**Cross-checked against:** `planning/PLAN_SPINE.md`, `planning/brenner/analyses/ADJ_lead_X1-X7.md`, `planning/brenner/distillations/disagreement_register.md`, `planning/reviews/R1_rulings.md`, `planning/plan_parts/P2.md` (§7–§12), `planning/plan_parts/P3A.md` (§13–§16), `planning/plan_parts/P3C.md` (§21–§25), `planning/plan_parts/P4.md` (§27–§29), `planning/plan_parts/P5B.md` (§33, App. E–F), and `MOR_CASE.md`.

---

## Executive Summary

`P3B.md` is a disciplined, dense operational design for woodflow, mills, wood-basket markets, valuation, and decision objects, and it honors **`D-12`** faithfully at the headline level (gating `OutletOffer`, `QuoteBook`, and `DispatchReservation` execution behind `GATE-WOOD-05` and running M0–M1 on fixed-price checks and outlet shocks). However, cross-examination against `P2`, `P3A`, `P3C`, `P4`, `P5B`, `PLAN_SPINE`, and the `R1_rulings.md` integration rulings uncovered **22 concrete defects and high-value revisions**, including:

1. **A cryptographically impossible BLAKE3 hash cycle** in the §26.3 digest chain (`PolicyArtifact ↔ PlanCertificate ↔ DecisionCard`) caused by `P3A §16.4` putting `policy: PolicyDigest` inside `PlanCertificate` while `P3B §26.3` has `PolicyArtifact` record the `DecisionCard` digest that already hashes `PlanCertificate` and `PolicyRef` (`R3-01`).
2. **A direct violation of `P2 ADR-FCST-04` (`E087`) and `P5B §33.9` in `GATE-MKT-01`**: using a fixed-n permutation p-value (`p ≤ 0.05`) and emitting a `"beats carry"` badge on sequentially arriving, underpowered TTPT releases (`10–11` strict 24-mo periods, not `12`, with `n_eff = 11.5–33` for `m = 3` contradicting `12–50` from `m = 5`) (`R3-02`).
3. **Refusal-ownership duplicates, an exit-code clash (`164` exit 6 vs `P4 313` exit 7), and the requested `R1_rulings.md:41` semantic audit of `P3B 170/171`** (`170` folds into `P2 210` on `domain.furnish`, whereas `171 CapacityTripleInvalid` has zero overlap with `P2 106/109` and must stay) (`R3-03`), plus missing PascalCase names, `R-06` `fix_cmd`/`fix_hint` splits, and unregistered ghost verbs in `Agent view` (`buy_evidence --kind ...`) (`R3-11`).
4. **Statistical gate sizing failures under `R1_rulings.md R2-01`**: `GATE-DEC-04`'s `5 × 4 = 20` rule contradicts `P3C §25.7`'s `9`-class `GATE-ACCT-02` (`CP95 = 52.7%` per flag; `P(20/20 | 0.95) = 0.359`) (`R3-04`); `GATE-DEC-01`'s `12`-config rule simultaneously fails a good `p = 0.95` per-instance solver (`P = 0.318`) and passes broken `p_cfg = 0.80` configs (`P = 0.275`) (`R3-14`); `INV-VAL-5`'s `bootstrap 200` has `SE = 0.0283` (`20.2%` false-fragile rate at `f = 0.82`) and omits cluster-level world resampling (`R3-18`).
5. **Cross-part contract & type drift**: nonexistent `GATE-MARK-01/02` and hindsight `SealedOptimal` contradicting `P4 §27.9` & `R-03` (`R3-05`); omitted **`D-13`** dispatch-mandate arithmetic (`δ ≥ $1.50/t` or multi-owner pooling) and `var95`-only blindness to catastrophic tails contradicting `P4 ADR-AUTH-03` (`R3-06`); `M6`/`M9–M12`/`M24` milestone drift violating `PLAN_SPINE §S3` (`R3-07`); ad-hoc unit/money/time types diverging from `P2 §8` (`R3-08`); un-persistable `RateFn` function pointer violating `P2 ADR-LEDGER-03` (`R3-09`); M0–M1 → M2 crate-DAG inversion embedding `fforest-field::ScaleTicket` inside `fforest-market::woodflow` (`R3-10`); wrong `"public"` licence labels in `§19.4` vs `P5B` `T1/T2/T3` tiers (`R3-12`); unstated age-15 thin and rounded literals (`333.5/−366.5` vs exact `$333.53/−$366.47`) in `GATE-VAL-01` (`R3-13`).

---

## Ranked Change Summary (22 Changes, Most Valuable First)

| Rank | Section(s) | Summary of Proposed Revision | Category |
|---|---|---|---|
| **R3-01** | §26, §26.3, §26.8, Reg | Break BLAKE3 hash cycle (`PolicyArtifact ↔ PlanCertificate ↔ DecisionCard`); establish acyclic DAG | Critical Architecture / Cross-Part (`P3A §16`) |
| **R3-02** | §19.1, §19.4, §19.8, §19.13, Reg | Replace fixed-n permutation p-value & `"beats carry"` in `GATE-MKT-01` with `P2 ADR-FCST-04` e-process; fix `10–11` vs `12` TTPT cadence & monitor-only wording | Cross-Part (`P2 §10`, `P5B §33.9`) / Wrong Math |
| **R3-03** | §17.11, §18.11, §26.10, Reg | Enforce R1 refusal ownership (`164→313/327/214`, `165/173→101`, `196→108`, narrow `161/166`, cite `259`); resolve `R1_rulings.md:41` (`170→210`, keep `171`) | Cross-Part (`P2`, `P4`, `P5B`, `R1_rulings`) |
| **R3-04** | §26.6, §26.12, Reg | Reconcile `GATE-DEC-04` ↔ `P3C GATE-ACCT-02` under `R2-01`; map all 9 `§25.3` QoE classes (`9×4 = 36` deterministic wiring + statistical arm in `P3C`) | Cross-Part (`P3C §25`) / Gate Math (`R2-01`) |
| **R3-05** | §20.3, §20.8 | Replace phantom `GATE-MARK-01/02` with `GATE-GYM-TV-01`; align `TerminalValueRule` with `P4 §27.9` & `R-03` (no `SealedOptimal` or confirmation rollouts) | Cross-Part (`P4 §27`, `R-03`) |
| **R3-06** | §17.7, §26.1/4/7–9/14, Reg | Add **`D-13`** dispatch-mandate arithmetic (`δ ≥ $1.50/t` or pooling); upgrade `VarField` to `TailRiskField` (`var95 + cvar95 + breach_prob`, `P4 ADR-AUTH-03`); fix `B7 INV-5` / `OPEN-B7-1` | Cross-Part (`P4 §28`, `D-13`) / Risk Blindness |
| **R3-07** | §17.2, §19.1/2/8/12/13, §26.12, Reg | Standardize 12 milestone-drift labels (`M6`→`M1 [month 6]`, `M9–M12`→`M2 [months 9–12]`, `M24`→`M4 [month 24]`) per `PLAN_SPINE §S3` | Spine Compliance |
| **R3-08** | §17.9, §18.9, §19.9, §20.8, §26.8 | Align unit, money, discount-rate, and span types with `P2 §8` (`MeasurandId`, `ExactQty`, 4-field `MoneyBasis`, `RateClaim`, `Interval<ForestTime>`) | Cross-Part (`P2 §8`) / Type Safety |
| **R3-09** | §18.5, §18.9, §18.10 | Replace un-persistable `CapacityTriple.economic: RateFn` with serializable `EconomicCapRule` (`P2 ADR-LEDGER-03`); add `CostCurveCard.period`, `InternalTransferValuation`, and `§23` `requirements` | Serialization / Cross-Part (`P2 §12`, `P3C §23`) |
| **R3-10** | §17.9 | Break M0–M1 → M2 crate-DAG inversion: move IDs to `fforest-core::ids`, replace `fforest-field::ScaleTicket` in `CustodyEvent::Scale` with `ScaleTicketRef` | Crate DAG (`PLAN_SPINE §S9`) |
| **R3-11** | §17.9/11, §18.11, §19.11, §20.8/10, §26.10 | Add PascalCase `Name` & `R-06` `fix_cmd`/`fix_hint` columns across all 5 refusal tables; fix unregistered verbs in `Agent view` (`buy_evidence --kind`, etc.) | Agent Ergonomics (`R-06`, `GATE-ENV-01`) |
| **R3-12** | §17.9, §19.1/4/13, §20.9 | Fix `P5B` licence tiers (`T1/T2/T3`, `FMT-NOTICE-1`, `7 U.S.C. § 2276`) in `§19.4`; fix 4 broken cross-refs (`§11's`→`§21.7 REF-123`, `§23`→`§22.5–22.6`, `KILL-FF-DATA`→`KILL-DATA-01`, missing `Resolute 13.13%` AD) | Cross-Part (`P5B`, `P3C`, `MOR_CASE`) |
| **R3-13** | §20.1, §20.3, §20.12 | Disclose age-15 thin (`KA-1a` vs `KA-1b`, `R-18`); fix `GATE-VAL-01` impossible exact-rational match on rounded `333.5/−366.5` (exact cent values `$333.53/−$366.47`) | Wrong Math / Cross-Part (`P3A §15`, `R-18`) |
| **R3-14** | §26.12, §17.13, §18.13 | Resize `GATE-DEC-01` under `R2-01` (`12→36` configs, `144` instances, `≤ 4/36` fails: `P(0.95)=0.968`, `P(0.75)=0.034`); state exact binomial OC for `GATE-WOOD-03` & `GATE-MILL-02` | Statistical Rigor (`R2-01`) |
| **R3-15** | §26.5, §26.8, §26.9 | Add `supersedes` & `world` to `PlanOfRecord`; split `PlanLine.tolerance` into `LineTolerances` (price, volume, window); wire `R-20` leases, `RuleEditionId`, & `§23 ReliefPending` recheck | Schema Consistency / Cross-Part (`P4 §28`, `R-20`) |
| **R3-16** | §17.4 | Add Lagrangian quota duals `λ_d` into bucking DAG DP (`netback − λ_d·q`), bind stem-height log-rule scaling, and compute wrong-destination regret at the same quota duals | Algorithm / Optimization |
| **R3-17** | §19.13 | Harden `GATE-MKT-03`: disallow 0-event vacuous pass (`k ≥ 1` archived `HindcastOnly` events), replace 5-release `"±2"` window (`96.9%` random pass) with fixed post-event relative spread | Gate Rigor / Econ Robustness |
| **R3-18** | §20.9, §20.11, §20.12 | Harden `INV-VAL-5` / `GATE-VAL-02`: specify cluster-level `ScenarioIndex` world bootstrap with deterministic `PhiloxKey`, raise default `B` `200→1,000` (`SE 0.0283→0.0126`), report MC SE | Statistical Rigor / Determinism |
| **R3-19** | §17.9, §18.9, §19.9, §20.8, §26.8 | Scope all `Agent view` domain fields inside `FMT-ENV-1`'s `envelope.data` with `Claim`-wrapped leaves (`INV-ENV-2`); wire `P2 OPEN-ENV-1` / `G-NOCLAIM-1` non-appraisal wording on `§20` | Cross-Part (`P2 §11`, `P4 §29.6`) |
| **R3-20** | §17.7, §17.12, §17.13 | Prevent multi-ledger reservation deadlocks (canonical `CapacityLedgerId` CAS order + `R-20` leases); mark `quote`/`reserve` `M2+` allowlist-excluded (`FFOREST-REF-322`); add `G-DATA-LIC` + `G-MNPI` checks to `GATE-WOOD-05` | Concurrency / `D-12` Hardening |
| **R3-21** | §19.3, §19.9 | Break price↔radius circularity in Outlet Concentration HHI (`BasketConcentration`): declare evaluation price state and report both base and downside-shock HHI | Economic Modeling |
| **R3-22** | §20.5/8/9, §17.3/5/9/13 | Wire `CapitalProgram` to `§22.5` parcel `CompatibilityRow` + `IncomeClass`; enumerate `ContractState` & `DegradeRule` (`§21` salvage link); fix `KILL-WOOD-2` 10-K check to delivered-only product-matched `REIT-MACRO-CHECK` | Domain Completeness / Cross-Part (`P3C`, `P5B`) |

---

## Detailed Changes and Verbatim Diffs

### R3-01 — Break the cryptographically impossible BLAKE3 hash cycle in the §26.3 digest chain

**Rationale:**  
`P3B §26` (`:945`), `§26.3` (`:982–989`), and `ADR-DEC-01` (`:1057`) specify a linear parent-digest chain:
`PlanCertificate (§16) → DecisionCard → PolicyArtifact (§27) → PlanOfRecord`, stating *"Each artifact stores its parent's digest... PolicyArtifact (§27) ... records the card digest it implements."*

This creates a **cryptographically impossible BLAKE3 cycle** across `P3A` and `P3B`:
1. In `P3A §16.3 ADR-SCHED-05` (`P3A:1270`) and `§16.4` (`P3A:1296`), `PlanCertificate` hashes `PolicyArtifact` as its parent: `pub struct PlanCertificate { pub policy: PolicyDigest, ... }`.
2. In `P3B §26.4` (`:1005`) and `§26.8` (`:1084, 1094`), `DecisionCard` evaluates `PolicyArtifact` alternatives (`Alternative.recourse: PolicyRef`) and hashes both their `PlanCertificate` digests and their `PolicyDigest`s.
3. If `PolicyArtifact` then stored `DecisionCard.digest` (`P3B:988`), we would have `PolicyArtifact → PlanCertificate → DecisionCard → PolicyArtifact` — impossible under any collision-resistant hash (`BLAKE3`), and incompatible with `P4 §27.4` where `PolicyArtifact` is an immutable, content-addressed IR object compiled before scoring.

The true, acyclic, content-addressed DAG is:
1. **Candidate layer:** `PolicyArtifact (§27)` → optional `PlanCertificate (§16, hashing policy: PolicyDigest)`.
2. **Evaluation layer:** `DecisionCard (§26, hashing the frozen slate of (PolicyDigest, Option<PlanCertificateDigest>) candidates, PricingMode, and ScenarioIndex)`.
3. **Ratification layer:** `PlanOfRecord (§26/§28, hashing the selected PolicyDigest, its PlanCertificateDigest, the supporting DecisionCardDigests per line, and HumanRoot signatures)`.

Notice that `P3B §26.8`'s own `OperatingPlan` (`:1100–1101`: `cards: Vec<Blake3>, policy: Blake3`) already matches this acyclic DAG! Fixing the prose, `ADR-DEC-01`, and `DecisionCard` parent comments eliminates a build-blocking cross-part contradiction with `P3A §16.4` and `P4 §27`.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -942,10 +942,11 @@
 ## 26. DecisionCards, the PlanOfRecord and the company tier
 
 Agents author and humans ratify the economic decision objects defined here, and the company tier scores whole
-timberland companies. One digest chain links them: PlanCertificate (§16) → DecisionCard → PolicyArtifact (§27) →
-PlanOfRecord. This section owns the `PlanOfRecord` type and content; §28 owns ratification and release. Homes:
-`DecisionCard`, `OperatingPlan` and `PlanOfRecord` in `fforest-market::value` (→ `fforest-value`, M2), with §28's
-`PlanLineRef` in `fforest-core::authz` pointing into them; the company tier in `fforest-capital` (M4).
+timberland companies. One acyclic digest DAG links them: `PolicyArtifact` (§27) → `PlanCertificate` (§16, hashing
+`policy: PolicyDigest`) → `DecisionCard` (hashing candidate policies and certificates) → `PlanOfRecord` (hashing the
+chosen policy, its certificate and the supporting cards). This section owns the `PlanOfRecord` type and content; §28
+owns ratification and release. Homes: `DecisionCard`, `OperatingPlan` and `PlanOfRecord` in `fforest-market::value`
+(→ `fforest-value`, M2), with §28's `PlanLineRef` in `fforest-core::authz` pointing into them; the company tier in `fforest-capital` (M4).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -981,15 +981,16 @@
 ### 26.3 The digest chain
-Each artifact stores its parent's digest; a changed parent stales every descendant (FFOREST-REF-192, exit 6).
-- **PlanCertificate (§16):** feasible primal, bounds or the reason they are absent, and the pricing mode (fixed
-  prices at M0–M1; QuoteBook and reservation snapshots only after GATE-WOOD-05).
-- **DecisionCard:** certificate digests, pricing-mode or QuoteBook digests, the ScenarioIndex digest, the slate
-  digest.
-- **PolicyArtifact (§27):** runs on the frozen interpreter with an open-loop arm (ADJ X1 r2) and records the card
-  digest it implements.
-- **PlanOfRecord:** PolicyArtifact digest, card digests per line, tolerance streams.
+Each artifact stores its parents' digests in a strictly acyclic BLAKE3 DAG; a changed parent stales every descendant
+(FFOREST-REF-192, exit 6; P3A FFOREST-REF-151 for stale certificates).
+- **PolicyArtifact (§27):** immutable, content-addressed frozen-interpreter policy with an open-loop arm (ADJ X1 r2);
+  authored before certification and scoring, so it never hashes a downstream DecisionCard.
+- **PlanCertificate (§16):** hashes `policy: PolicyDigest` (§16.4), feasible primal, bounds or reason absent, Landbase,
+  belief, rule editions and pricing mode (fixed prices at M0–M1; QuoteBook and reservation snapshots only after GATE-WOOD-05).
+- **DecisionCard:** hashes the frozen slate of candidate `(PolicyDigest, Option<PlanCertificateDigest>)` pairs,
+  pricing-mode or QuoteBook digests, and the ScenarioIndex digest; names the selected `choice: AltId`.
+- **PlanOfRecord:** hashes the selected `PolicyArtifact` digest, each line's `PlanCertificate` digest, the supporting
+  `DecisionCard` digests, and pinned tolerance streams, then receives §28 `HumanRoot` signatures.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1056,8 +1056,9 @@
 ### 26.7 Decisions
-- **ADR-DEC-01 — One digest chain.** PlanCertificate → DecisionCard → PolicyArtifact → PlanOfRecord, with any
-  upstream change staling everything downstream (ADJ X3 r6), makes a ratified plan auditable back to its evidence.
+- **ADR-DEC-01 — One acyclic digest DAG.** `PolicyArtifact` → `PlanCertificate` → `DecisionCard` → `PlanOfRecord`,
+  with any upstream change staling every descendant (ADJ X3 r6; §16.4), makes a ratified plan cryptographically
+  auditable back to its policy, certificate and evidence without hash cycles.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1083,7 +1083,7 @@
 pub struct DecisionCard { id: CardId, question: String, owner: Role, as_known_at: ForestTime,
-    tier: CardTier, parents: Vec<Blake3> /* certificates, pricing mode, index, slate */,
+    tier: CardTier, parents: Vec<Blake3> /* candidate policies, certificates, pricing mode, index, slate */,
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1328,7 +1328,7 @@
-ADR-DEC-01 | One digest chain PlanCertificate → DecisionCard → PolicyArtifact → PlanOfRecord | 26.7
+ADR-DEC-01 | One acyclic digest DAG PolicyArtifact → PlanCertificate → DecisionCard → PlanOfRecord | 26.7
```

---

### R3-02 — Reconcile `GATE-MKT-01` & TTPT with `P2 ADR-FCST-04` (`E087`) and `P5B §33.9` (no fixed-n p-value / `"beats carry"` badge; fix strict 24-mo release count and `n_eff`)

**Rationale:**  
`P3B §19` has three interlocking errors on East Texas TTPT:
1. **Direct violation of `P2 ADR-FCST-04` (`E087`, `P2:517, 619, 647`):** `GATE-MKT-01` (`P3B:712–713`) computes *"a one-sided release-clustered sign-flip permutation test. A 'beats carry' flag needs MAE ≤ 0.9 × carry and p ≤ 0.05."* `P2 ADR-FCST-04` explicitly killed fixed-n tests on sequentially arriving real-world data (`P2:498, 517, 619`): *"Real-world skill uses e-processes; gym confirmation uses fixed-n; never both in one study... publish e-process paths rather than p-values."* Worse, emitting a boolean `"beats carry"` badge at `p ≤ 0.05` on `10–11` releases invites downstream consumers to read it as a skill claim in violation of `P2 FFOREST-REF-226`, `P5B FFOREST-REF-263`, and `ADJ X4 r2` (`PM-6`).
2. **Internal cadence & `n_eff` arithmetic inconsistency:** `P3B:544` cites `10–11 TTPT periods by M24; n_eff 12–50` (matching `P2:535, 564` and `P5B:386`, which use verified first-release lag `27–88 d` → `10–11` strict 24-mo releases and `m = 5 [U]` products → `n_eff = 11.9–50.0` for `ρ ∈ [0, 0.8]`). Yet `P3B:710–711` specifies `12 bimonthly TTPT releases × 3 products = 36 slots`, passing at `≥ 30/36` across `≥ 10` releases! Re-derived via Kish's formula `T·m / (1 + (m − 1)ρ)`:
   - At `m = 3`, `T = 10` releases: `n_eff = 30.0` (`ρ = 0`), `13.6` (`ρ = 0.6`), `11.5` (`ρ = 0.8`) — **never `50`**.
   - At `m = 3`, `T = 11` releases: `n_eff = 33.0` (`ρ = 0`), `15.0` (`ρ = 0.6`), `12.7` (`ρ = 0.8`).
   - At `m = 5`, `T = 10` releases: `n_eff = 50.0` (`ρ = 0`), `14.7` (`ρ = 0.6`), `11.9` (`ρ = 0.8`).
   - Moreover, when only `10` strict releases arrive inside 24 months (the verified `27–88 d` lag floor), `10 × 3 = 30` published slots means `≥ 30/36` demands `100%` non-suppression on every slot! The denominator must be the **actually published slots** across `≥ 10` releases (`≥ 90%` resolved, matching `OPEN-MKT-1` once `m` is verified from one TTPT PDF).
3. **Overstated `"CAL anchor"` label without `P5B §33.9` monitor-only qualification:** `P3B:579, 639, 1272` call TTPT `"CAL anchor"` without explicitly stating its `P5B §33.9` / `P2 §10.4` constraint: **monitor-only inside 24 months** (descriptive scores, `BernoulliMixtureCs` coverage monitor, and `fs-eproc` `PairwiseRace` e-process path only; zero powered skill claim inside `M4`).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -541,7 +541,7 @@
 | Locality | a national quote "can therefore be almost irrelevant" to a tract or mill | E199 |
 | Decoupling | lumber can spike while stumpage stays flat; added mills can raise stumpage | E231 |
-| Anchor | TTPT is the sole Southern stumpage anchor; LDAF is VAL with `Redacted` cells | ADJ X4 r1 |
-| TTPT power | 10–11 TTPT periods by M24; n_eff 12–50; δ = 0.2 needs 155 fixed-n, ≈ 325 anytime | P02:78–80, :209 |
+| Anchor | TTPT is the sole Southern anchor (monitor-only inside M4); LDAF is VAL with `Redacted` cells | ADJ X4 r1; §33.9 |
+| TTPT power | 10–11 strict periods by M4 (lag 27–88 d); n_eff 11.5–33 (m=3) or 11.9–50 (m=5 [U]); δ = 0.2 needs 155 fixed-n, ≈ 325 anytime | P02:78–80, :209; §33.9 |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -577,3 +577,3 @@
 | Stream | Measures | Role | Licence and caveats |
 |---|---|---|---|
-| TTPT | East Texas weighted stumpage by product, bimonthly | CAL anchor; forecast target | public; product list [U] |
+| TTPT | East Texas weighted stumpage by product, bimonthly | Sole South CAL anchor (monitor-only inside M4; descriptive + e-process only) | `T3` facts-only PDF; product list [U] (OPEN-MKT-1) |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -639,2 +639,3 @@
-- **ADR-MKT-02 — TTPT is the sole Southern anchor; LDAF is VAL.** This follows ADJ X4 and keeps suppressed and
-  revised cells out of calibration (FFOREST-REF-181).
+- **ADR-MKT-02 — TTPT is the sole Southern anchor (monitor-only inside M4); LDAF is VAL.** This follows ADJ X4 and
+  §33.9: suppressed and revised LDAF cells stay out of calibration (FFOREST-REF-181), and TTPT carries descriptive
+  scores, coverage monitors and e-process paths only, with no powered Southern skill claim inside 24 months (PM-6).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -709,19 +709,18 @@
-- **GATE-MKT-01 (M24), TTPT resolution monitor; amends B4-MARKET (B4:454; ADJ X3 r5).** A registered descriptive
-  monitor, not a skill gate. 12 bimonthly TTPT releases × 3 products = 36 slots, each registered before release as
-  a §10 `ForecastRecord`. It passes when (a) ≥ 30/36 slots resolve across ≥ 10 releases and the monitor publishes
-  (b) aggregate MAE against last-release carry-forward and (c) a one-sided release-clustered sign-flip permutation
-  test. A "beats carry" flag needs MAE ≤ 0.9 × carry and p ≤ 0.05; its no-skill rates (DERIVATION; 4,000 trials on
-  the X3 Appendix A P3 generator, latent random walk with common shock ρ = 0.6) are below. Skill is reported only if
-  the lane's n_eff ≥ n_req (ADR-FCST-05); at n_eff ≈ 12–50 against n_req ≈ 155 fixed-n or ≈ 325 anytime-valid for
-  δ = 0.2 (P02:78–80), the monitor reports "not powered" (ADJ X4 r2; PM-6).
-
-| No-skill forecaster | Rule as B4 wrote it | (b) | (b) + (c) |
-|---|---:|---:|---:|
-| carry + N(0, 0.05²) | 45.8% | 0.0% | 0.0% |
-| 3-release mean, observation noise 0.5 | 18.5% | 4.5% | 0.9% |
+- **GATE-MKT-01 (M4 [month 24]), TTPT resolution monitor; amends B4-MARKET (B4:454; ADJ X3 r5).** A registered
+  descriptive and coverage monitor, never a skill gate inside M4 (P2 ADR-FCST-04; §33.9). Under the verified 27–88 d
+  publication lag, strict 24-month registration resolves 10–11 bimonthly TTPT releases × `m` active products (`m = 3`
+  default until OPEN-MKT-1 pins the product list, `30–33` published slots; `m = 5 [U]` gives `50–55`), each registered
+  before release as a §10 `ForecastRecord` with a same-transaction carry-forward baseline. It passes when (a) ≥ 90% of
+  published slots resolve across ≥ 10 releases from pinned first-publication snapshots, and the monitor publishes
+  (b) descriptive aggregate CRPS/MAE ratios against carry-forward, (c) the anytime-valid `fs-eproc` `PairwiseRace`
+  e-process path (never a fixed-n permutation p-value, which violates P2 ADR-FCST-04 / E087), and (d) the
+  `BernoulliMixtureCs` 80% coverage monitor. No `"beats carry"` skill badge may be emitted while `n_eff < n_req`
+  (FFOREST-REF-226 / P5B FFOREST-REF-263): at `n_eff ≈ 11.5–33` (`m = 3`) or `11.9–50` (`m = 5`, `ρ ∈ [0, 0.8]`)
+  against `n_req ≈ 325` anytime-valid for δ = 0.2 (P02:80), the monitor reports `NotPowered` / `Uncalibrated`
+  (ADJ X4 r2; PM-6). (The earlier B4 fixed-n rule falsely passed no-skill carry + N(0, 0.05²) in 45.8% and 3-release
+  mean in 18.5% of X3 App. A P3 trials; replacing it with an anytime-valid e-process plus `n_eff ≥ n_req` removes both
+  peeking inflation and underpowered skill badges.)
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1272,7 +1272,7 @@
-ADR-MKT-02 | TTPT sole Southern calibration anchor; LDAF VAL | 19.8
+ADR-MKT-02 | TTPT sole Southern calibration anchor (monitor-only inside M4); LDAF VAL | 19.8
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1290,7 +1290,7 @@
-GATE-MKT-01 | M24 TTPT descriptive monitor; skill only if n_eff ≥ n_req, else "not powered" | 19.13
+GATE-MKT-01 | M4 [month 24] TTPT descriptive + e-process monitor (≥10 releases, ≥90% slots); no skill badge below n_req | 19.13
```

---

### R3-03 — Enforce `R1_rulings.md` refusal-ownership rules, resolve exit-code conflicts (`164` exit 6 vs `P4 313` exit 7), and close the `R1_rulings.md:41` semantic check on `170/171`

**Rationale:**  
`R1_rulings.md` (`:38–43`) establishes binding refusal ownership: *"When two parts define the same condition, the part that owns the condition's subject keeps the code; the other cites it. Data lane: P5B. Units and conversion cards: P2 §8. P3B 170/171 retire in favour of P2 210/106/109 after a semantic check. Authority: P4."* Auditing all 40 `P3B` codes (`160..199`) against `P2`, `P4`, and `P5B` reveals six exact overlaps/conflicts plus the exact result of the `170/171` semantic check:

1. **`R1_rulings.md:41` semantic check (`P3B 170` and `171`):**
   - `FFOREST-REF-170` (*feed lot outside the card's furnish set*, exit 3): overlaps `P2 §7.5 FFOREST-REF-210 NoClaimInDomain` (exit 3) once `furnish: SubstitutionSet` is validated as an edge of `MillProcessCard.domain: ValidityBox`. **Retire `170` → cite `P2 FFOREST-REF-210`** with `where_.edge = "domain.furnish"`.
   - `FFOREST-REF-171` (*capacity triple missing or out of order: `nameplate ≥ practical ≥ economic`*, exit 3): has **zero semantic overlap** with `P2 106 LogRuleMix`, `P2 109 UnregisteredConversion`, or `P2 210 NoClaimInDomain`! It enforces a mill-specific structural ordering invariant (`INV-MILL-5`, `E221`). **Keep `171 CapacityTripleInvalid`** (do NOT falsely retire it into `P2 106/109`).
2. **Exit-code conflict on `FFOREST-REF-164` (exit 6 vs `P4 313` exit 7):** `P3B 164` bundles *"reservation on a stale snapshot or over capacity"* under **exit 6**, directly clashing with `P4 §28.14 FFOREST-REF-313` (*Reservation would exceed a line or shared resource*, **exit 7** safety/authorization), `P4 FFOREST-REF-327` (*Reservation lease lapsed before release*, exit 6), and `P2 FFOREST-REF-214 StaleBasis` (exit 6). Under R1 ownership (`Authority: P4`), **retire `164`** and route over-capacity to `P4 313` (exit 7), lapsed lease to `P4 327` (exit 6), and stale snapshot to `P2 214` (exit 6).
3. **Duplicate conservation codes `165` and `173`:** Both `165` (*custody event breaks conservation*, exit 8) and `173` (*fibre balance fails to close*, exit 8) duplicate **`P2 §9.5 FFOREST-REF-101 ConservationResidual`** (exit 8 under `R2-04`). Retire both in favour of `P2 101` with `where_.domain = "woodflow.custody"` / `"mill.fibre_balance"`.
4. **Duplicate lookahead code `196`:** `196` (*retrospective card uses information after `as_known_at`*, exit 3) is an exact duplicate of **`P2 §8.6 FFOREST-REF-108 AvailabilityLookahead`** (exit 3). Retire `196` in favour of `P2 108`.
5. **Narrow `161` vs `P4 324`, `166` vs `P2 104`, and cross-cite `P5B 259` from `162`:**
   - `161` keeps offer-level prerequisite/spec mismatch (exit 3) and pre-release QuoteBook staleness (exit 6), while release-time quote expiry cites **`P4 FFOREST-REF-324`** (exit 6).
   - `166` (exit 4 degraded) applies strictly when an *identified* partial gap report is emitted; when cruise/growth/scale biases are *rank-deficient / non-identifiable*, cite **`P2 FFOREST-REF-104 NonIdentifiable`** (exit 3; cf. `P3A 704`, `P3C 419`).
   - `162` (exit 3) handles observation/world-draw misuse as an offer; when a `synthetic: true` feed is submitted to a real/Shadow gate (`GATE-WOOD-05`/`03`), raise **`P5B FFOREST-REF-259 SyntheticInRealGate`** (exit 8).

*(Note: Structural formatting of all five refusal tables with PascalCase names and `R-06` `fix_cmd`/`fix_hint` is applied in `R3-11`; the diff below updates the invariant/prose references and `PART-REGISTERS` retirement entries cleanly without colliding with `R3-11`.)*

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -117,3 +117,4 @@
   at fixed outlet prices, `FixedOutletPrice`) and **outlet shocks** (§19 `MarketEvent`: closure, curtailment,
-  residue-outlet loss). An offer-shaped object built from synthetic inputs is refused, not simulated
-  (FFOREST-REF-162).
+  residue-outlet loss). An offer-shaped object built from observations or world draws is refused (FFOREST-REF-162, exit 3);
+  submitting a `synthetic: true` feed to a Shadow/Real gate (GATE-WOOD-05/03) is a verification failure
+  (P5B FFOREST-REF-259, exit 8).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -130,3 +130,4 @@
 - **Reconciliation (IW-07):** cruise → harvester → deck → scale → mill, each hop with measurand and basis. A gap
-  beyond bound returns FFOREST-REF-166 naming the measurement that would separate the explanations, which becomes a
-  `buy_evidence` alternative (§26); tickets and cycle times reconcile with discrepancy escrow (B4:299–302).
+  beyond bound returns a degraded gap report with FFOREST-REF-166 (exit 4) when biases are identified, or P2
+  FFOREST-REF-104 `NonIdentifiable` (exit 3) when confounding makes biases rank-deficient, naming the separating
+  measurement that becomes a `buy_evidence` alternative (§26); tickets and cycle times reconcile with discrepancy escrow (B4:299–302).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -340,3 +340,3 @@
 - **Furnish flexibility** (owner §9) is the card's substitution set: species and diameter bands (sawmill),
   roundwood only (OSB), chips vs roundwood and hardwood/softwood mix (pulp), residues and recycled wood (MDF, PB).
-  Anything outside refuses (FFOREST-REF-170).
+  Anything outside refuses via P2 FFOREST-REF-210 `NoClaimInDomain` (`where_.edge = "domain.furnish"`, R1 refusal ownership).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -466,2 +466,2 @@
-- **INV-MILL-2** A card never extrapolates: outside its validity box it refuses with FFOREST-REF-210 (§7), outside
-  its furnish set with FFOREST-REF-170.
+- **INV-MILL-2** A card never extrapolates: outside its validity box or furnish substitution set it refuses with P2
+  FFOREST-REF-210 `NoClaimInDomain` (§7; `FFOREST-REF-170` retired into 210 per R1 refusal ownership).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1197,3 +1197,5 @@
-# P3B allocates FFOREST-REF-160…199 inside the spine §S10 100–199 block. D-12 gating: ADR-WOOD-09, GATE-WOOD-05.
-# Basis, conversion, domain, identifiability and money-basis misuse raise P2's 102/104/105/106/107/109/115/117/210;
-# missing carry raises P3A's 147; QoE detection and intercompany elimination are P3C's (GATE-ACCT-02, 511).
+# P3B allocates FFOREST-REF-160…199 inside the spine §S10 100–199 block (retired under R1 ownership: 164→P4 313/327 + P2 214;
+# 165,173→P2 101; 170→P2 210 [171 retained: CapacityTripleInvalid, unrelated to P2 106/109]; 196→P2 108). D-12 gating: ADR-WOOD-09, GATE-WOOD-05.
+# Conservation, basis, conversion, domain, identifiability, lookahead and money-basis misuse raise P2's 101/102/104/105/106/107/108/109/115/117/210/214;
+# synthetic-in-gate raises P5B 259; reservation/quote release raises P4 313/324/327; missing carry raises P3A 147;
+# tails-from-marginals, rights conflicts, QoE and intercompany elimination are P3C's (123, 124, GATE-ACCT-02, 511).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1218,8 +1218,8 @@
-FFOREST-REF-161 | Offer expired, prerequisite unmet or spec mismatch (exit 6) | 17.11
-FFOREST-REF-162 | Observation, world draw or unadmitted feed used as an offer (exit 3) | 17.11
+FFOREST-REF-161 | OfferSpecOrPrereqMismatch: offer prerequisite unmet, spec mismatch or stale QuoteBook (exit 6; release expiry: P4 324) | 17.11
+FFOREST-REF-162 | NonOfferAsQuote: observation, world draw or unadmitted feed as offer (exit 3; synthetic in gate: P5B 259 exit 8) | 17.11
 FFOREST-REF-163 | Booking an unbookable route (exit 3) | 17.11
-FFOREST-REF-164 | Reservation stale or over capacity (exit 6) | 17.11
-FFOREST-REF-165 | Lot conservation broken (exit 8) | 17.11
-FFOREST-REF-166 | Reconciliation gap; names separating measurement (exit 4) | 17.11
+FFOREST-REF-164 | Retired (R1 ownership): over capacity → P4 313 (exit 7); lapsed lease → P4 327 (exit 6); stale snapshot → P2 214 (exit 6) | 17.11
+FFOREST-REF-165 | Retired (R1 ownership): lot conservation broken → P2 101 ConservationResidual (exit 8) | 17.11
+FFOREST-REF-166 | ReconciliationGapDegraded: identified gap beyond bound; names separating measurement (exit 4; non-identifiable: P2 104 exit 3) | 17.11
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1253,4 +1253,4 @@
-FFOREST-REF-170 | Feed lot outside the card's furnish set (exit 3) | 18.11
-FFOREST-REF-171 | Capacity triple missing or out of order (exit 3) | 18.11
+FFOREST-REF-170 | Retired (R1 ownership): feed outside furnish set → P2 210 NoClaimInDomain (`domain.furnish`, exit 3) | 18.11
+FFOREST-REF-171 | CapacityTripleInvalid: capacity triple missing or out of order (retained after R1:41 semantic check; exit 3) | 18.11
 FFOREST-REF-172 | Residue double-counted (exit 3) | 18.11
-FFOREST-REF-173 | Fibre balance fails to close (exit 8) | 18.11
+FFOREST-REF-173 | Retired (R1 ownership): fibre balance fails to close → P2 101 ConservationResidual (exit 8) | 18.11
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1350,1 +1350,1 @@
-FFOREST-REF-196 | Hindsight in retrospective card (exit 3) | 26.10
+FFOREST-REF-196 | Retired (R1 ownership): retrospective hindsight after as_known_at → P2 108 AvailabilityLookahead (exit 3) | 26.10
```

---

### R3-04 — Reconcile `GATE-DEC-04` with `P3C §25.7` (`GATE-ACCT-02`) and `R1_rulings.md R2-01`, and map all 9 `§25.3` QoE classes

**Rationale:**  
`P3B §26.12` (`:1172–1174`) states: *"GATE-DEC-04 (M4), QoE gating. Alias of GATE-ACCT-02 (one run, one record; §25.7). Its cases (the five flags above × 4 planted company periods, plus 20 clean twins) run inside that suite and pass at 20/20 caught and kept out of every recurring KPI and score, 0/20 clean twins flagged."*

Re-derived binomial operating characteristics expose three problems:
1. **Per-flag sample size `n = 4` is statistically vacuous** if treated as a rate test: `4/4` gives a one-sided 95% Clopper–Pearson miss upper bound of **`52.71%`** (`1 − 0.05^(1/4)`), and pooled `20/20` still has `CP95 = 13.91%` while failing a stochastic `p = 0.95` detector **`64.15%`** of the time (`P(20/20 | p = 0.95) = 0.3585`), violating **`R1_rulings.md R2-01`** (*"P(pass | spec) ≥ 0.95 and P(pass | alt) ≤ 0.05"*).
2. **Incomplete class coverage (`5` of `9` classes):** `P3B:1047` claims *"§25's nine QoE check classes run before any recurring metric"*, yet `P3B:1048–1050` maps only classes `(1, 2, 3, 4, 9)` and omits FS-3 manufacturing/capital classes `(5)` working-capital liquidation, `(6)` inventory replacement-cost masking, `(7)` acquisitions lifting EBITDA while same-asset ROIC falls, and `(8)` mills at peak spreads valued on spot earnings.
3. **Conflation of deterministic gating vs statistical detection:** Checking that a *flagged* QoE item is excluded from recurring KPIs and company scores (`G-QOE-1`, `FFOREST-REF-198`) is a **deterministic invariant** (requiring `100%` pass across all `9` classes × `4` planted FS-3 company periods = `36` cases + `36` clean twins, `CP95 = 7.98%` as a deterministic wiring screen), whereas noisy/thresholded QoE detection power belongs exclusively to `P3C §25.7 GATE-ACCT-02` sized under `R2-01` (no duplicate, contradicting `5 × 4 = 20` rule).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1047,4 +1047,6 @@
 - **QoE gating (E237; G-QOE-1):** §25's nine QoE check classes run before any recurring metric, and a flagged item
-  cannot enter a recurring metric or company score (FFOREST-REF-198). The five company-tier flags map to §25.3's
-  classes: harvest above normalized age-class capacity (1), land-sale gains booked as recurring (2), internal logs
-  priced below market (3), maintenance capex below sustaining (4) and deferred reforestation (9).
+  cannot enter a recurring metric or company score (FFOREST-REF-198). All nine §25.3 classes gate FS-3 company
+  periods: primary timberland/integrated flags — harvest above normalized age-class capacity (1), land-sale gains
+  booked as recurring (2), internal logs priced below market (3), maintenance capex below sustaining (4) and deferred
+  reforestation (9) — plus manufacturing/capital flags: downturn working-capital liquidation (5), inventory
+  replacement-cost masking (6), acquisitions lifting EBITDA while same-asset ROIC falls (7) and peak-spread mills
+  valued on spot earnings (8).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1172,3 +1172,6 @@
-- **GATE-DEC-04 (M4), QoE gating.** Alias of GATE-ACCT-02 (one run, one record; §25.7). Its cases (the five flags
-  above × 4 planted company periods, plus 20 clean twins) run inside that suite and pass at 20/20 caught and kept
-  out of every recurring KPI and score, 0/20 clean twins flagged.
+- **GATE-DEC-04 (M4), QoE gating.** Alias of GATE-ACCT-02 (one run, one record; P3C §25.7 owns statistical detector
+  sizing under R2-01: P(pass | spec) ≥ 0.95, P(pass | alt) ≤ 0.05). The company-tier deterministic gating arm inside
+  that suite covers all 9 §25.3 classes × 4 planted FS-3 company periods = 36 deterministic cases plus 36 clean twins,
+  requiring 36/36 caught and excluded from every recurring KPI and company score (FFOREST-REF-198) and 0/36 clean
+  twins flagged (deterministic wiring screen, CP95 8.0%, not a stochastic rate certificate; replaces the earlier
+  5 × 4 = 20 split whose per-flag 0/4 bound was 52.7%).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1357,1 +1357,1 @@
-GATE-DEC-04 | Alias of GATE-ACCT-02 (one run, one record): 5 flags × 4 planted, 20 clean twins | 26.12
+GATE-DEC-04 | Alias of GATE-ACCT-02 (P3C §25.7 owns R2-01 sizing): 9 classes × 4 deterministic gating cases + 36 clean twins | 26.12
```

---

### R3-05 — Reconcile `TerminalValueRule` with `P4 §27.9` & `R1_rulings.md R-03`, and replace phantom `GATE-MARK-01/02` with `GATE-GYM-TV-01`

**Rationale:**  
`P3B §20.3` (`:791–794`) states: *"B3 `TerminalValueRule` is `SealedOptimal` (harness only), `BaselineContinuation{baseline, rollouts}` or `AppraisalCrossCheck`. The gym scores the successor-value mark (§27, GATE-MARK-01/02; IW-03)."*

This contradicts `P4 §27` and binding ruling **`R1_rulings.md R-03`** in three ways:
1. **`GATE-MARK-01/02` does not exist** anywhere in `P4` or `PLAN_SPINE`; the gym's terminal-mark gate is **`GATE-GYM-TV-01`** (`P4 §27.9:303`, `§27.20:649–652`).
2. **`SealedOptimal` and live confirmation `rollouts` violate `R-03` and `P4 §27.9` (`:294–303`)**: `R-03` ruled *"ADR-GYM-05 uses an unmovable-price mark minus accrued liabilities, so no 60-year hindsight continuation runs in confirmation."* `P4 §27.9` tabulates `V_cont(site class, age class, stock class, price state)` once per truth member under one pre-registered open-loop continuation policy (default `BL-4`), evaluated at the unmovable harness price state; live multi-year continuation rollouts run **only in discovery** (for `GATE-GYM-TV-01` gap diagnostics against `BL-6`) or standalone `§20` DCF runs, never inside confirmation requests (stepping a 60-yr continuation per world-arm triples confirmation cost, `P4:516`).
3. **`TerminalValueRule` is referenced on `P3B:864` (`ContinuationSpec.rule`) without being defined** in `§20.8`, allowing the enum variants to drift between `P3B` and `P4`.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -791,4 +791,6 @@
-- **Terminal rule:** B3 `TerminalValueRule` is `SealedOptimal` (harness only), `BaselineContinuation{baseline,
-  rollouts}` or `AppraisalCrossCheck`. The gym scores the successor-value mark (§27, GATE-MARK-01/02; IW-03);
-  value supplies the roll-forward identity closing = opening + growth − mortality − harvest ± remeasurement (E211)
-  and score = PV(cash) + PV(mark) − PV(liabilities).
+- **Terminal rule:** `TerminalValueRule` follows §27.9 and R1 ruling R-03: confirmation runs use one pre-registered
+  `TabulatedContinuation` (`V_cont` tabulated once per truth member under a fixed feasible policy, default `BL-4`, at
+  the unmovable harness price state — never a hindsight `SealedOptimal` choice or per-arm 60-year rollouts);
+  discovery diagnostics and standalone §20 DCF use `FiniteHorizonWithRollout`, `LevBareLand`, or `AppraisalCrossCheck`
+  (sensitivity only). The gym scores the successor-value mark (§27, GATE-GYM-TV-01; IW-03); value supplies the
+  roll-forward identity closing = opening + growth − mortality − harvest ± remeasurement (E211) and
+  score = PV(cash) + PV(mark) − PV(liabilities).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -864,2 +864,6 @@
 pub struct ContinuationSpec { rule: TerminalValueRule, carry: CarryTerm /* Included(rate) | Excluded */,
-    rate: DiscountRate, basis: MoneyBasis /* Real(base) | Nominal */, horizon_end: ForestTime }
+    rate: RateClaim, horizon_end: ForestTime }
+pub enum TerminalValueRule {
+    TabulatedContinuation { policy: BaselineId /* default BL-4 */, table: Blake3 /* harness confirmation, §27.9 */ },
+    FiniteHorizonWithRollout { policy: BaselineId, rollouts: u32 /* discovery & standalone DCF only */ },
+    LevBareLand { regime: RegimeId /* stationary KA / bare-land */ },
+    AppraisalCrossCheck { comps: CompSetRef /* sensitivity only */ } }
```

---

### R3-06 — Add `D-13` dispatch-mandate arithmetic (`§17.7`, `§26.4`), upgrade `VarField` to `TailRiskField` (`var95 + cvar95 + hard bounds` per `P4 ADR-AUTH-03`), and fix `B7 INV-5` / `OPEN-B7-1`

**Rationale:**  
Two material `P3B ↔ P4 §28` discrepancies weaken authority safety:
1. **Omitted `D-13` dispatch-mandate arithmetic (`disagreement_register.md D-13`; `P4 §28.5:838–841`, `§28.16:1120–1129`):** `P3B:128–129` says *"dispatch mandates stay unavailable until GATE-WOOD-03 (ADJ X3 r6)"*, and `P3B:1016` says *"Dispatch | none yet | Indeterminate; mandates unavailable (GATE-WOOD-03, OPEN-WOOD-1)"*. That implies passing `GATE-WOOD-03` + registering an estimator unlocks an FS-1 dispatch mandate. In fact, **`D-13` proved by exact arithmetic** that even after `GATE-WOOD-05`, `GATE-WOOD-03`, and a registered estimator exist, at `δ = $0.50/t` (SD `$3–5/t`), request 1 needs `343–951` fixed-n effective loads (`4.3–11.9 mo` at `≈ 80` eff. loads/mo) or **`9.0–25.0 mo` anytime-valid**, tripping `KILL-AUTH-MANDATE`! Under `D-13`, `GATE-PROMOTE-dispatch` admits an L3 dispatch mandate **only for `δ ≥ $1.50/t` or multi-owner pooling under one α ledger**; otherwise one FS-1 owner gets **no dispatch mandate** and Real ships as ratified `PlanOfRecord` + per-effect human tokens (`L1/L2`).
2. **`VarField` (`var95`-only) is blind to catastrophic `< 5%` tails (`P4 ADR-AUTH-03:785–787`; `P3C ADR-RISK-09`):** `P4 ADR-AUTH-03` explicitly states: *"Why: a 4% chance of a $1m loss has VaR95 = $0"*, and `P4 §28.6` (`:865–866, 873, 884`) generalizes mandate gating to `tail: ClaimRef`, `tail_ceiling: Money`, and `hard_bounds: Vec<BoundRef>`. Keeping `DecisionCard` limited to `var95: VarField` lets a 4% catastrophic tail report `VaR95 = $0` and look mandate-eligible! Upgrading `VarField` to `TailRiskField` carrying `var95`, `cvar95` (joint-draw expected shortfall), and `breach_prob` against declared `hard_bounds` (or `Indeterminate { path }`) aligns `P3B` cleanly with `P4 §28.6` and `P3C §21.3`.
3. **Stale B7 IDs:** `B7 INV-5` (`P3B:128, 978, 1063`) is now **`INV-AUTH-5`** (`P4 §28.13:1029`), and `OPEN-B7-1` (`P3B:1192`) is now **`OPEN-AUTH-1`** (`P4 §28.17:1152`).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -127,3 +127,6 @@
   (B7:202, :290); elsewhere ≈ 4,464 loads resolve per 90 days (B7:214). Dispatch has no VaR estimator and
-  Indeterminate sits above every ceiling (B7 INV-5), so dispatch mandates stay unavailable until GATE-WOOD-03
-  (ADJ X3 r6).
+  Indeterminate sits above every ceiling (INV-AUTH-5, §28.13), so dispatch mandates stay unavailable until
+  GATE-WOOD-05, GATE-WOOD-03 and a registered tail estimator exist (ADJ X3 r6). Even then, by D-13 (§28.16), a single
+  FS-1 owner gets no L3 dispatch mandate unless the registered uplift is δ ≥ $1.50/t or owners pool under one α ledger
+  (at δ = $0.50/t, ≈ 80 eff. loads/mo needs 9.0–25.0 mo anytime-valid, tripping KILL-AUTH-MANDATE); otherwise Real
+  dispatch ships as a ratified PlanOfRecord plus per-effect human tokens (L1/L2).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -951,1 +951,1 @@
-**Owns:** DecisionCards (alternatives, loss, flips, VOI, `var95`); the two-tier split; the `PlanOfRecord` (lines,
+**Owns:** DecisionCards (alternatives, loss, flips, VOI, `tail` risk: `var95`, `cvar95`, hard-bound breach); the two-tier split; the `PlanOfRecord` (lines,
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -978,1 +978,1 @@
-| `var95` or Indeterminate with estimator path | ADOPTED (ADJ X3 r6; B7 INV-5) | mandate eligibility |
+| `tail` (`var95`, `cvar95`, hard-bound breach) or Indeterminate with path | ADOPTED (ADJ X3 r6; INV-AUTH-5; ADR-AUTH-03) | mandate eligibility |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -996,2 +996,2 @@
   prices, info options, UU terms, monitors, kill gates and registered forecasts; weakest-colour headline, signoffs,
-  refusals; `var95` or `Indeterminate{estimator_path}`. There is no authority field. Each alternative binds a
+  refusals; `tail` (`var95`, `cvar95`, `breach_prob` vs hard bounds) or `Indeterminate{estimator_path}`. There is no authority field. Each alternative binds a
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1016,1 +1016,1 @@
-| Dispatch | none yet | Indeterminate; mandates unavailable (GATE-WOOD-03, OPEN-WOOD-1) |
+| Dispatch | none yet | Indeterminate; requires GATE-WOOD-05, GATE-WOOD-03, estimator, and D-13 (δ ≥ $1.50/t or multi-owner pooling, §28.16; else L1/L2 token only) |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1063,2 +1063,3 @@
-- **ADR-DEC-04 — `var95` or explicit Indeterminate.** Indeterminate fails closed for mandates (B7 INV-5); every
-  card names its estimator path or states that none exists.
+- **ADR-DEC-04 — Joint `tail` (`var95`, `cvar95`, hard-bound breach) or explicit Indeterminate.** Indeterminate fails
+  closed for mandates (INV-AUTH-5), and pairing `cvar95` + hard bounds with `var95` prevents a < 5% catastrophic tail
+  from passing a ceiling at `VaR95 = $0` (ADR-AUTH-03); every card names its estimator path or states that none exists.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1086,1 +1086,1 @@
-    voi: Vec<VoiEstimate>, var95: VarField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>,
+    voi: Vec<VoiEstimate>, tail: TailRiskField, uu: Vec<UuTermRef>, monitors: Vec<MonitorRef>,
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1097,2 +1097,3 @@
-pub enum VarField { Estimated { var95: ClaimRef, estimator: EstimatorId },
+pub enum TailRiskField {
+    Estimated { var95: ClaimRef, cvar95: ClaimRef, breach_prob: ClaimRef, bounds: Vec<BoundRef>, estimator: EstimatorId },
     Indeterminate { path: EstimatorPath } }
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1117,1 +1117,1 @@
-**Agent view.** `decision card build` returns `headline`, `loo_stable`, `pricing_mode`, `var95` (or Indeterminate
+**Agent view.** `decision card build` returns `headline`, `loo_stable`, `pricing_mode`, `tail` (`var95`, `cvar95`, `breach_prob` or Indeterminate
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1128,1 +1128,1 @@
-- **INV-DEC-3** Every card carries `var95` or `Indeterminate{path}`; Indeterminate ranks above every ceiling.
+- **INV-DEC-3** Every card carries `tail` (`var95`, `cvar95`, hard-bound `breach_prob`) or `Indeterminate{path}`; Indeterminate ranks above every ceiling (INV-AUTH-5).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1191,2 +1191,2 @@
 A DecisionCard is not advice and carries no authority. A PlanOfRecord is a proposal until §28 ratifies it,
-and Real stays closed until OPEN-B7-1 closes (ADJ X5 r1). There is no claim that contingent
+and Real stays closed until OPEN-AUTH-1 closes (ADJ X5 r1; §28.17). There is no claim that contingent
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1331,1 +1331,1 @@
-ADR-DEC-04 | var95 or explicit Indeterminate with estimator path | 26.7
+ADR-DEC-04 | Joint tail (var95, cvar95, hard-bound breach) or explicit Indeterminate with estimator path | 26.7
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1339,1 +1339,1 @@
-INV-DEC-3 | var95 or Indeterminate; Indeterminate above every ceiling | 26.9
+INV-DEC-3 | Joint tail (var95, cvar95, breach_prob) or Indeterminate; Indeterminate above every ceiling | 26.9
```

---

### R3-07 — Standardize milestone naming (`M6`, `M9–M12`, `M24`) to `PLAN_SPINE §S3` (`M0..M4`)

**Rationale:**  
`PLAN_SPINE §S3` (`:42`) binds every part to `M0`…`M4` (`M0 = months 0–3, M1 = 6, M2 = 12, M3 = 18, M4 = 24`). `P3B` mixes spine milestones with raw month numbers across 12 lines — even inside the **same sentence** (`P3B:637`: *"Layer 2 runs as world conditions from M6 and Layer 3 from M3"*; `P3B:705`: *"`M1; L2 M6`"*), making month 6 (`M1`) appear to arrive *after* `M3` (month 18) and `M4` (month 24)! Aligning `M6` → `M1 [month 6]`, `M9–M12` → `M2 [months 9–12]`, and `M24` → `M4 [month 24]` matches `P3A §14.8` and `P4 §27.6:233` (*"layer-2 response families are world conditions from M1"*). *(Note: `P3B:544, 709, 1290` are already updated in `R3-02` and `P3B:727, 1159` below or in `R3-14`/`R3-17`; this diff updates all remaining occurrences cleanly.)*

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -32,1 +32,1 @@
-| Joint MILP, 1,000 blocks × 30 yr at M6 | KILLED; re-gate M9–M12 on ≤ 250 blocks (H-B4-B; X3 r1) | §16 owns |
+| Joint MILP, 1,000 blocks × 30 yr at M1 [month 6] | KILLED; re-gate M2 [months 9–12] on ≤ 250 blocks (H-B4-B; X3 r1) | §16 owns |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -556,1 +556,1 @@
-| Layer 2: partial-equilibrium supply/demand families | WORLD CONDITIONS from M6, uncalibrated (X3 r3) | structure |
+| Layer 2: partial-equilibrium supply/demand families | WORLD CONDITIONS from M1 [month 6], uncalibrated (X3 r3; §27.6) | structure |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -637,1 +637,1 @@
-  (D-12); Layer 2 runs as world conditions from M6 and Layer 3 from M3. B3 MarketStructure/Adoption and B6's
+  (D-12); Layer 2 runs as world conditions from M1 [month 6] (§27.6) and Layer 3 from M3. B3 MarketStructure/Adoption and B6's
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -705,1 +705,1 @@
-| `fforest market stress` | `--event mill-closure:<node>\|residue-loss:<node> --layer 1\|2` | M1; L2 M6 |
+| `fforest market stress` | `--event mill-closure:<node>\|residue-loss:<node> --layer 1\|2` | M1 (L1 & L2 [month 6]) |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1271,1 +1271,1 @@
-ADR-MKT-01 | Three market layers; Layer 1 fixed price + shocks pre-QuoteBook; Layer 2 world conditions M6 | 19.8
+ADR-MKT-01 | Three market layers; Layer 1 fixed price + shocks pre-QuoteBook; Layer 2 world conditions M1 [month 6] | 19.8
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1292,1 +1292,1 @@
-GATE-MKT-03 | M6 Layer-2 admission sign falsifier on closure/opening events | 19.13
+GATE-MKT-03 | M1 [month 6] Layer-2 admission sign falsifier on closure/opening events | 19.13
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1354,1 +1354,1 @@
-GATE-DEC-01 | M9–M12 recourse (amends B4-RECOURSE); quote-tier leg only on admitted QuoteBooks | 26.12
+GATE-DEC-01 | M2 [months 9–12] recourse (amends B4-RECOURSE); quote-tier leg only on admitted QuoteBooks | 26.12
```

---

### R3-08 — Align all unit, money, discount-rate, and time-span types with `P2 §8` (`fforest-core`)

**Rationale:**  
`P2 §8.4–8.5` freezes canonical `fforest-core` types (`MeasurandId`, `ExactQty`, `Money`, 4-field `MoneyBasis { level, tax, financing, price_date }`, `RateClaim { value, basis, compounding, day_count, source }`, and `Interval<ForestTime>`), enforced by `R1_rulings.md R2-05` (*"Use P2 §8 basis types; no local `VolumeBasis`"*). `P3B` invents six parallel ad-hoc types that diverge silently from `P2 §8`:
- `MoneyBasis /* Real(base) | Nominal */` (`P3B:865`) drops `tax: TaxBasis`, `financing: Financing`, and `price_date: ForestTime` — breaking `P3B §20.6`'s leverage/tax separation and `P2 FFOREST-REF-115 MoneyBasisMismatch`!
- `DiscountRate` (`P3B:865`) omits `compounding: Annual | Continuous` and `day_count: DayCount` (`P4 KA-9`: `5% effective = 0.231377` vs `continuous 0.05 = 0.223130` at year 30!).
- `PriceBasis` (`:171, 174, 177, 436, 665`) and `UnitBasis` (`:452`) duplicate `P2 §8.4`'s `MeasurandId` (`kind, method, bases: BasisSet`) + `MoneyBasis`.
- `ForestSpan` (`:164, 170, 660, 1102`) and `TimeWindow` (`:178, 185, 436, 1104`) are two unaligned synonyms for `P2 §8.5`'s `Interval<ForestTime>`.
- Unparameterized `Qty` in persisted records (`Lot`, `GapReport`, `FibreBalance`, `Envelopes`) should be `ExactQty` (`P2 ADR-UNIT-01`, `P2:268, 293`) so ledger/contract records undergo one logged rounding (`FFOREST-REF-121`).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -162,25 +162,26 @@
-// fforest-market::{contracts, woodflow} (→ fforest-woodflow, M2). Money in integer minor units (§8).
+// fforest-market::{contracts, woodflow} (→ fforest-woodflow, M2). Reuses §8 Money, MoneyBasis, MeasurandId, ExactQty, Interval<ForestTime>.
 pub enum ContractForm { LumpSumStanding, PayAsCut, Delivered, Auction(AuctionKind), Negotiated,
-    LongTermSupply { term: ForestSpan }, CostPlusProposed /* Sim-only, OPEN-WOOD-3 */ }
+    LongTermSupply { term: Interval<ForestTime> }, CostPlusProposed /* Sim-only, OPEN-WOOD-3 */ }
 pub struct RiskAssignment { volume: Bearer, quality: Bearer, price: Bearer, weather: Bearer, access: Bearer,
     execution: Bearer }                       // Bearer: Owner | Buyer | Contractor | Shared(FormulaRef)
 pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef /* §23 */,
     title_transfer: TransferPoint, measurement: MeasurementPoint, payor: Party, roles: RoleMap,
     risk: RiskAssignment, price: PriceFormula, commitment: Option<QtyBand>, quotas: Vec<Quota>,
-    remedies: Vec<Remedy>, bond: Option<Money>, period: ForestSpan, state: ContractState, digest: Blake3 }
-pub struct PriceFormula { basis: PriceBasis, index: Option<StreamRef>, lag_days: u32,
+    remedies: Vec<Remedy>, bond: Option<Money>, period: Interval<ForestTime>, state: ContractState, digest: Blake3 }
+pub struct PriceFormula { measurand: MeasurandId, money_basis: MoneyBasis, index: Option<StreamRef>, lag_days: u32,
     reopener: Option<TriggerRef>, surcharges: Vec<Surcharge>, deductions: Vec<QualityDeduction> }
 // M0–M1 executable surface: fixed outlet prices under outlet shocks (D-12).
-pub struct FixedOutletPrice { outlet: MarketNodeId, product: ProductSpec, basis: PriceBasis, price: Price,
+pub struct FixedOutletPrice { outlet: MarketNodeId, product: ProductSpec, measurand: MeasurandId, money_basis: MoneyBasis, price: Money,
     feed_band: QtyBand, shocks: Vec<MarketEventRef> /* §19 */, source: ClaimRef }
 // DESIGN only until GATE-WOOD-05 admits a Shadow/MVC-2 feed.
-pub struct OutletOffer { id: OfferId, buyer: MarketNodeId, product: ProductSpec, basis: PriceBasis,
-    curve: QtyPriceCurve, slots: Vec<Slot>, valid: TimeWindow /* expiry */, prerequisites: Vec<Prereq>,
+pub struct OutletOffer { id: OfferId, buyer: MarketNodeId, product: ProductSpec, measurand: MeasurandId, money_basis: MoneyBasis,
+    curve: QtyPriceCurve, slots: Vec<Slot>, valid: Interval<ForestTime> /* expiry */, prerequisites: Vec<Prereq>,
     substitution: Vec<ProductSpec>, payment: PaymentTerms, rejection: RejectionRule, source: OfferSource }
 pub enum OfferSource { Quote(QuoteBookId), Contract(ContractId) }     // no synthetic or observation source
 pub struct QuoteBook { id: QuoteBookId, tenant: TenantId /* Shadow/MVC-2 */, as_of: ForestTime,
     offers: Vec<OutletOffer>, mill_slots: Vec<(MarketNodeId, DailySlots)>,
     crews: Vec<(ContractorId, CrewCapacity)>, admission: GateRecordRef /* GATE-WOOD-05 */, digest: Blake3 }
 pub struct DispatchReservation { reservation: ReservationId /* §28 Reservation, FMT-RESERVE-1 */,
-    ledger: CapacityLedgerId, quotes: QuoteBookId, window: TimeWindow }  // occurrence, amounts, line: §28
+    ledger: CapacityLedgerId, quotes: QuoteBookId, window: Interval<ForestTime> }  // occurrence, amounts, line: §28
 pub struct Lot { id: LotId, lineage: LotLineage /* stem → pattern → scale → destination */,
-    product: ProductSpec, qty: Qty /* basis-tagged */, at: NodeRef, degrade: Option<DegradeRuleRef> }
+    product: ProductSpec, qty: ExactQty, measurand: MeasurandId, at: NodeRef, degrade: Option<DegradeRuleRef> }
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -436,1 +436,1 @@
-pub struct FeedDemand { product: ProductSpec, basis: PriceBasis, band: QtyBand, window: TimeWindow }
+pub struct FeedDemand { product: ProductSpec, measurand: MeasurandId, band: QtyBand, window: Interval<ForestTime> }
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -447,6 +447,6 @@
-pub struct FibreBalance { boundary: BoundaryId, dry_solids: Ledger<Qty>, water: Ledger<Qty>,
+pub struct FibreBalance { boundary: BoundaryId, dry_solids: Ledger<ExactQty>, water: Ledger<ExactQty>,
     residues: Vec<(LotId, ResidueDisposition)> }
 pub enum ResidueDisposition { ExternalRevenue(OutletRef), InternalFuel(EnergyRef),
     AvoidedPurchase(EvidenceRef), AvoidedDisposal(EvidenceRef), WasteLiability(ObligationRef) }
 pub struct CostCurveCard { card: CardId, fixed_cash: Money, variable: Vec<(Driver, MoneyPerUnit)>,
-    maintenance_capex: Money, growth_capex: Money, working_capital: WcModelRef, basis: UnitBasis }
+    maintenance_capex: Money, growth_capex: Money, working_capital: WcModelRef, measurand: MeasurandId, money_basis: MoneyBasis }
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -660,7 +660,7 @@
-    Curtailment { node: MarketNodeId, shifts: u8, span: ForestSpan } }
+    Curtailment { node: MarketNodeId, shifts: u8, span: Interval<ForestTime> } }
 pub struct ResponseFamily { id: WorldConditionId, product: ProductSpec, supply: PiecewiseCurve,
     demand: PiecewiseCurve, clearing: Clearing /* PartialEq | MinCostWelfare */,
     calibration: NotCalibrated /* unit type: no calibrated variant can be constructed */ }
 pub struct MarketObservation { stream: StreamId, region: RegionRef, product: ProductSpec,
-    basis: PriceBasis, weighting: Weighting, support: ReportingSupport, vintage: Vintage,
+    measurand: MeasurandId, money_basis: MoneyBasis, weighting: Weighting, support: ReportingSupport, vintage: Vintage,
     access: LicenceTier, purpose: Purpose, value: ClaimRef }   // no conversion into OutletOffer (G-OFFER-1)
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -860,6 +860,6 @@
-// fforest-market::value (→ fforest-value, M2); fforest-capital (M4).
+// fforest-market::value (→ fforest-value, M2); fforest-capital (M4). Reuses §8 Money, MoneyBasis (4 fields), RateClaim, Interval<ForestTime>.
 pub struct CashflowLine { amount: Money /* integer minor units */, payer: Party, payee: Party,
     entity: EntityId, contract: Option<ContractId>, at: ForestTime, basis: MoneyBasis, tag: CashTag }
 pub enum CashTag { Realized(EvidenceRef), Scenario(DrawId) }
-pub struct ContinuationSpec { rule: TerminalValueRule, carry: CarryTerm /* Included(rate) | Excluded */,
-    rate: DiscountRate, basis: MoneyBasis /* Real(base) | Nominal */, horizon_end: ForestTime }
+pub struct ContinuationSpec { rule: TerminalValueRule, carry: CarryTerm /* Included(rate) | Excluded */,
+    rate: RateClaim /* carries 4-field MoneyBasis, compounding & day_count */, horizon_end: ForestTime }
```

---

### R3-09 — Replace un-persistable `CapacityTriple.economic: RateFn` with serializable `EconomicCapRule`, add `CostCurveCard.period` & `InternalTransferValuation`, and link `§23` mill requirements

**Rationale:**  
`P3B §18.9` (`:431, 446`) declares `MillProcessCard` persisted under hand-written binary `FMT-MILLCARD-1` (`P2 ADR-LEDGER-03`) and BLAKE3-digested (`:441`), yet defines `CapacityTriple { nameplate: Rate, practical: Rate, economic: RateFn }`! A function pointer / closure (`RateFn`) cannot be serialized to little-endian bytes, cannot be BLAKE3-hashed across builds, and violates `INV-DET-1`. Economic capacity is deterministically derived from shift cost steps on `CostCurveCard` (`contribution > 0` at a draw's product and log prices), so it should be a pure serializable `EconomicCapRule`.

Two adjacent schema omissions in `§18.9` should be closed in the same edit:
1. `CostCurveCard` (`:451–452`) stores `fixed_cash: Money`, `maintenance_capex: Money`, and `growth_capex: Money` with **no period/annualization cadence** (dividing annual fixed cost by quarterly output produces a 4× error!), AND omits the **`InternalTransferValuation`** struct mandated by `ADR-MILL-07` (`P3B:427–428`), `§18.5` (`:384`), `P3C §25.3` class (3), and `P4 PX-19`!
2. `P3C §23.1` (`:449–450`) states: *"Mill air, wastewater and chemicals, grading, design values and building codes are registered here as requirement sets. Their content comes from §18."* Adding `requirements: Vec<RequirementSetRef>` to `MillProcessCard` connects `§18` to `§23` directly.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -439,14 +439,19 @@
 pub struct MillProcessCard { id: CardId, kind: MillKind, stages: Vec<Stage>, edges: Vec<(StageId, StageId)>,
     domain: ValidityBox /* species, furnish, moisture, geometry, grade, throughput */, layers: CardLayers,
-    furnish: SubstitutionSet, kpis: Vec<KpiDef>, freight: Vec<FreightCard>, digest: Blake3 }
+    furnish: SubstitutionSet, requirements: Vec<RequirementSetRef> /* §23 MillEnvironmental, ProductStandard */,
+    kpis: Vec<KpiDef>, freight: Vec<FreightCard>, digest: Blake3 }
 pub struct CardLayers { test_work: Vec<EvidenceRef>, factors: Vec<AttestedFactor>,
     caps: Vec<CapOrCorrection>, route: ModellingDecisionRef }
 pub struct Stage { id: StageId, op: StageOp, factor: StageFactor, capacity: CapacityTriple,
     residence: Option<DurationDist>, draws: Vec<ResourceDraw>, residues: Vec<ResidueSpec> }
-pub struct CapacityTriple { nameplate: Rate, practical: Rate, economic: RateFn /* contribution > 0 */ }
+pub struct CapacityTriple { nameplate: Rate, practical: Rate, economic: EconomicCapRule /* serializable */ }
+pub enum EconomicCapRule { FromCostCurve { curve: CardId, steps: Vec<ShiftCapacityStep> /* contribution > 0 */ },
+    FixedRate(Rate) /* T-Outlet only */ }
 pub struct FibreBalance { boundary: BoundaryId, dry_solids: Ledger<Qty>, water: Ledger<Qty>,
     residues: Vec<(LotId, ResidueDisposition)> }
 pub enum ResidueDisposition { ExternalRevenue(OutletRef), InternalFuel(EnergyRef),
     AvoidedPurchase(EvidenceRef), AvoidedDisposal(EvidenceRef), WasteLiability(ObligationRef) }
-pub struct CostCurveCard { card: CardId, fixed_cash: Money, variable: Vec<(Driver, MoneyPerUnit)>,
+pub struct CostCurveCard { card: CardId, period: PeriodUnit /* Annual | Quarterly | Shift */, fixed_cash: Money,
+    variable: Vec<(Driver, MoneyPerUnit)>, internal_transfer: Option<InternalTransferValuation> /* ADR-MILL-07 */,
     maintenance_capex: Money, growth_capex: Money, working_capital: WcModelRef, basis: UnitBasis }
+pub struct InternalTransferValuation { reported_cost: ClaimRef, arm_length_market: ClaimRef,
+    bridge: BasisBridgeRef, qoe_gap: ClaimRef /* §25.3 class (3); PX-19 */ }
```

---

### R3-10 — Break the M0–M1 → M2 crate-DAG inversion (`fforest-market::woodflow` embedding `fforest-field::ScaleTicket`)

**Rationale:**  
Under `PLAN_SPINE §S9` (`:143, 150`), `fforest-market` is an **M0–M1** main-workspace crate, while `fforest-field` (`P3C §24`) and `fforest-effects` (`P4 §28`) do not unlock until **M2**. Yet `P3B §17.9` (`:188–192`) embeds concrete `fforest-field` struct `ScaleTicket` inside `CustodyEvent::Scale(LotId, ScaleTicket)` and references `§24 Contractor` on `ContractorCard`. Importing `fforest-field` types into `fforest-market` violates `GATE-SCOPE-01` (milestone crate allowlist) and creates a build-blocking M0–M1 → M2 inversion.

Moving lightweight ID newtypes (`ScaleTicketId`, `ContractorId`, `ReservationId`, `MarketNodeId`, `ContractId`, `LotId`) to `fforest-core::ids` and storing `(ScaleTicketRef, ExactQty, MeasurandId, EvidenceRef)` inside `CustodyEvent::Scale` keeps `fforest-market` strictly M0-compilable while letting `fforest-field` (M2) populate `ScaleTicket` records and verify contractor qualifications (`FFOREST-REF-414`).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -188,6 +188,7 @@
 pub enum CustodyEvent { Move(LotId, NodeRef), Split(LotId, Vec<(LotId, Qty)>), Merge(Vec<LotId>, LotId),
-    Scale(LotId, ScaleTicket), Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, Qty) }
+    Scale { lot: LotId, ticket: ScaleTicketRef /* fforest-core::ids; §24 ScaleTicket at M2 */,
+        measured: ExactQty, measurand: MeasurandId, source: EvidenceRef },
+    Reject(LotId, RejectReason), Degrade(LotId, DegradeRuleRef, ExactQty) }
 pub struct LoggingSystemCard { kind: SystemKind, productivity: CurveRef, cost: CostPriorRef, domain: ValidityBox }
-pub struct ContractorCard { id: ContractorId /* §24 Contractor */, systems: Vec<LoggingSystemCard>,
+pub struct ContractorCard { id: ContractorId /* fforest-core::ids; §24 verifies certs/insurance at M2 */, systems: Vec<LoggingSystemCard>,
     pnl: CashModelRef, solvency: Solvency, commitments: Vec<ReservationId> }
```

---

### R3-11 — Adopt `R-06` `Name` + `fix_cmd` / `fix_hint` across all five `P3B` refusal tables, and fix unregistered verbs in `Agent view`

**Rationale:**  
`R1_rulings.md R-06` and `R2-03` (`P4 §29.7:1297–1306`, `GATE-ENV-01:1394–1395`) mandate that every refusal carries a structured PascalCase `Name` and splits `fix_cmd` (a command template parsing cleanly against `registries/verbs.toml` with declared flags, or `none` / `null` when no verb exists or the verb is above the active milestone) from `fix_hint` (prose). Currently all five `P3B` refusal tables (`§17.11, §18.11, §19.11, §20.10, §26.10`) omit `Name` and merge prose into `Condition → fix`.

Worse, `P3B`'s `Agent view` blocks emit **unregistered ghost commands** that would fail `GATE-ENV-01`:
- `P3B:197`: `buy_evidence --kind truck-cycle-survey` — **no `buy_evidence` verb exists anywhere in the plan!** VOI analysis uses `fforest decision voi --card <id> --test <obs-key> --mc-se` (`§26.11`), and purchasing evidence uses `fforest effect prepare` (`§28.15`).
- `P3B:197`: `market stress --event mill-closure:<node>` omits the `fforest` binary prefix and required `--layer 1|2` flag (`§19.12:705`).
- `P3B:884–885`: `value lev --carry excluded` and `decision card build` omit `fforest` and required flags (`--regime`, `--rate`, `--basis`, `--tier`, `--pricing`).

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -196,2 +196,3 @@
 (bookable, conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume`, `stranded_lots[]` and
-`next_actions` (e.g. `market stress --event mill-closure:<node>`, `buy_evidence --kind truck-cycle-survey`). At
+`next_actions` (registered `registries/verbs.toml` templates only, e.g. `fforest market stress --event mill-closure:<node> --layer 1`,
+`fforest decision voi --card <card> --test truck-cycle-survey --mc-se`). At
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -214,13 +214,14 @@
 ### 17.11 Refusals
-| Code | Condition → fix | Exit |
-|---|---|---|
-| FFOREST-REF-160 | per-load action under lump-sum, or one stem in two patterns per draw → use contract terms | 3 |
-| FFOREST-REF-161 | offer expired, prerequisite unmet or spec mismatch → refresh the QuoteBook | 6 |
-| FFOREST-REF-162 | observation, world draw or unadmitted feed as an offer → fixed-price check; admit a feed | 3 |
-| FFOREST-REF-163 | booking a route with unknown rate, capacity or season → buy cycle or gate evidence | 3 |
-| FFOREST-REF-164 | reservation on a stale snapshot or over capacity → re-read; split the quantity | 6 |
-| FFOREST-REF-165 | custody event breaks conservation → emit a conserving split/merge | 8 |
-| FFOREST-REF-166 | reconciliation gap beyond bound → buy the named separating measurement | 4 |
-| FFOREST-REF-167 | merchantable volume vanishes → add destination, disposal or degrade rule | 3 |
-| FFOREST-REF-168 | cost equation outside its region or domain → use the regional prior | 3 |
-| FFOREST-REF-169 | contract lacks risk assignment, measurement point, payor or cost-plus caps → complete | 3 |
+`fix_cmd` is a registered `registries/verbs.toml` template (or `none`; emitted `null` above active milestone per §29.7); `fix_hint` is prose.
+| Code | Name | Condition | Exit | `fix_cmd` / `fix_hint` |
+|---|---|---|---|---|
+| FFOREST-REF-160 | InvalidStemOrContractAction | per-load action under lump-sum, or one stem in two patterns per draw | 3 | `fforest contract compare --tract <id> --forms lump,pac,delivered --world <w>` / use contract-valid actions |
+| FFOREST-REF-161 | OfferSpecOrPrereqMismatch | offer prerequisite unmet, spec mismatch or stale QuoteBook (release expiry: P4 324) | 6 | `fforest woodflow quote --quote-book <digest> --window <w>` / refresh against current admitted QuoteBook |
+| FFOREST-REF-162 | NonOfferAsQuote | observation, world draw or unadmitted feed as offer (synthetic in gate: P5B 259, exit 8) | 3 | `fforest woodflow check --plan <digest> --prices fixed --shocks <w>` / run fixed-price check or admit MVC-2 feed |
+| FFOREST-REF-163 | RouteUnbookable | booking a route with unknown rate, capacity or season | 3 | `fforest decision voi --card <card> --test <obs-key> --mc-se` / acquire route, cycle or gate evidence |
+| FFOREST-REF-164 | Retired (R1 ownership) | over capacity → P4 313 (exit 7); lapsed lease → P4 327 (exit 6); stale → P2 214 (exit 6) | — | see P4 §28.14 (313, 327) and P2 §12.5 (214) |
+| FFOREST-REF-165 | Retired (R1 ownership) | custody event breaks conservation → P2 101 `ConservationResidual` | — | see P2 §9.5 (101, exit 8); emit a conserving split/merge |
+| FFOREST-REF-166 | ReconciliationGapDegraded | identified gap beyond bound (non-identifiable confounding: P2 104, exit 3) | 4 | `fforest woodflow reconcile --lot <id>` / inspect named separating measurement and price via `decision voi` |
+| FFOREST-REF-167 | UnaccountedMerchantableVolume | merchantable volume vanishes without delivery, disposal or degrade rule | 3 | none / attach accepted destination, dated disposal or `DegradeRule` |
+| FFOREST-REF-168 | CostPriorOutOfDomain | cost equation applied outside its region or domain (e.g., BC IAM in South) | 3 | none / use the regional `ModelledUncalibrated` prior within its validity box |
+| FFOREST-REF-169 | IncompleteContractTerms | contract lacks risk assignment, measurement point, payor or cost-plus caps | 3 | none / complete missing `SaleContract` terms before comparison or commit |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -476,11 +476,11 @@
 ### 18.11 Refusals
-| Code | Condition → fix | Exit |
-|---|---|---|
-| FFOREST-REF-170 | feed lot outside the card's furnish set → reroute the lot or pick a card that accepts it | 3 |
-| FFOREST-REF-171 | capacity triple missing or out of order (nameplate ≥ practical ≥ economic) → supply it | 3 |
-| FFOREST-REF-172 | residue credited more than once → choose one disposition | 3 |
-| FFOREST-REF-173 | fibre balance fails to close within bounds → add the missing stream; check basis | 8 |
-| FFOREST-REF-174 | gain credited beyond the binding stage → show headroom; add a debottleneck candidate | 3 |
-| FFOREST-REF-175 | run/idle/close priced on gross margin, or dispatch on full cost → switch basis | 3 |
-| FFOREST-REF-176 | kiln surface without a GATE-MILL-02 record, or cited for control or energy saving → envelope | 3 |
-| FFOREST-REF-177 | idle or mothball valued without preservation, restart and deterioration → add terms | 3 |
+| Code | Name | Condition | Exit | `fix_cmd` / `fix_hint` |
+|---|---|---|---|---|
+| FFOREST-REF-170 | Retired (R1 ownership) | feed lot outside furnish set → P2 210 `NoClaimInDomain` (`domain.furnish`) | — | see P2 §7.5 (210, exit 3); reroute lot or pick matching card |
+| FFOREST-REF-171 | CapacityTripleInvalid | capacity triple missing or out of order (`nameplate ≥ practical ≥ economic`) | 3 | `fforest mill card check --card <id> --feed <lot> --draw <d>` / supply ordered triple |
+| FFOREST-REF-172 | ResidueDoubleCounted | residue lot credited under more than one disposition (G-RESIDUE-1) | 3 | `fforest mill card balance --chain <id> --boundary <b>` / assign exactly one disposition |
+| FFOREST-REF-173 | Retired (R1 ownership) | fibre balance fails to close → P2 101 `ConservationResidual` | — | see P2 §9.5 (101, exit 8); check dry-solids/water streams and basis |
+| FFOREST-REF-174 | GainBeyondBindingStage | recovery or throughput gain credited past next binding stage's headroom | 3 | `fforest mill card check --card <id> --feed <lot> --draw <d>` / cap at headroom or add debottleneck candidate |
+| FFOREST-REF-175 | WrongMillCostBasis | run/idle/close priced on gross margin, or dispatch on full fixed cost | 3 | `fforest mill option compare --states run,idle,close` / switch to decision's required cost basis |
+| FFOREST-REF-176 | KilnSurfaceUnadmitted | kiln surface lacks GATE-MILL-02 record, or cited for control or energy saving | 3 | none / fall back to empirical kiln batch envelope |
+| FFOREST-REF-177 | CostlessIdleAssumed | idle or mothball valued without preservation, retained labour, restart or decay | 3 | `fforest mill option compare --states run,idle,close` / supply evidenced `IdleTerms` and `RestartTerms` |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -688,10 +688,10 @@
 ### 19.11 Refusals
-| Code | Condition → fix | Exit |
-|---|---|---|
-| FFOREST-REF-178 | timing-sensitive confirmation without a `NearRandomWalk` control world → add the control | 3 |
-| FFOREST-REF-179 | Layer-2/3 price without condition id, or called calibrated → attach the condition | 3 |
-| FFOREST-REF-180 | announced measure applied as implemented, or no effective date → fetch the notice | 3 |
-| FFOREST-REF-181 | VAL stream (LDAF) used to fit or calibrate a market model → calibrate on TTPT; hold LDAF out | 3 |
-| FFOREST-REF-182 | benchmark used as tract or mill exposure without a basis bridge → build the bridge | 3 |
-| FFOREST-REF-183 | market-power claim without independent evidence → run price-taker and league worlds | 3 |
-| FFOREST-REF-184 | financial hedge before its milestone or without a contract spec → contract protection | 3 |
+| Code | Name | Condition | Exit | `fix_cmd` / `fix_hint` |
+|---|---|---|---|---|
+| FFOREST-REF-178 | MissingRandomWalkControl | timing-sensitive confirmation without a `NearRandomWalk` control world | 3 | `fforest gym world describe <task>` / include `NearRandomWalk` in the price-process family |
+| FFOREST-REF-179 | UnlabelledEndogenousPrice | Layer-2/3 price without `WorldConditionId`, or labelled calibrated | 3 | `fforest market basket show --world <w>` / attach condition id and `NotCalibrated` tag |
+| FFOREST-REF-180 | UnimplementedTradeMeasure | `Announced` trade measure applied as `Implemented`, or missing effective date | 3 | `fforest market trade show --product <p> --origin <o> --as-of <t>` / keep in scenario lane until effective |
+| FFOREST-REF-181 | ValStreamUsedToFit | VAL-only stream (LDAF) used to fit or calibrate a market model | 3 | `fforest market observe --stream ttpt` / calibrate on TTPT and hold LDAF out for validation |
+| FFOREST-REF-182 | UnbridgedBenchmarkExposure | headline benchmark used as tract or mill exposure without a `BasisBridge` | 3 | none / construct a typed `BasisBridge` with declared species, grade, freight and lag adjustments |
+| FFOREST-REF-183 | UnsupportedMarketPower | market-power claim without independent evidence and equal-fit competitor sensitivity | 3 | `fforest market stress --event <e> --layer 2` / compare across price-taker, stress and league conditions |
+| FFOREST-REF-184 | PrematureOrUnspecHedge | financial hedge requested before M4 or without contract spec and liquidity inputs | 3 | `fforest contract compare --tract <id> --forms lump,pac,delivered --world <w>` / use contract protection |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -883,3 +883,4 @@
 **Agent view.** `value compare` returns corridors per alternative, the return decomposition, the tornado, flip
-thresholds, `PartialValue` whenever continuation is unknown, and `next_actions` such as `value lev --carry excluded`
-and `decision card build`. An agent may compute values in every world; it may not give a real party an appraisal,
+thresholds, `PartialValue` whenever continuation is unknown, and `next_actions` such as
+`fforest value lev --regime <id> --rate <r> --carry excluded --basis real` and
+`fforest decision card build --tier quote --pricing fixed`. An agent may compute values in every world; it may not give a real party an appraisal,
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -899,10 +899,10 @@
 ### 20.10 Refusals
-| Code | Condition → fix | Exit |
-|---|---|---|
-| FFOREST-REF-185 | continuation, terminal sale or HBU proceeds double-counted → one terminal disposition | 3 |
-| FFOREST-REF-186 | value receipt lacks its identity replay, or the replay fails → rebuild DCF and continuation | 8 |
-| FFOREST-REF-187 | acquisition or disposition without a realized-deal reference class → attach one | 3 |
-| FFOREST-REF-188 | unmatched comparable used as a point mark → widen to a scenario; match comps | 3 |
-| FFOREST-REF-189 | option value without a revealing stage gate and recourse → stage the candidate | 3 |
-| FFOREST-REF-190 | finite cash requested as total value, continuation unknown → declare or accept partial | 3 |
-| FFOREST-REF-191 | candidate lacks entity, cash timing, retained rights or obligations → complete it | 3 |
+| Code | Name | Condition | Exit | `fix_cmd` / `fix_hint` |
+|---|---|---|---|---|
+| FFOREST-REF-185 | TerminalValueDoubleCount | continuation, terminal sale or HBU proceeds overlap on the same acres/dates | 3 | `fforest value dcf --plan <digest> --continuation <rule> --tornado` / declare one terminal disposition |
+| FFOREST-REF-186 | ValueIdentityReplayFailed | value receipt lacks exact identity replay, or age-state ≠ DCF + continuation | 8 | `fforest value dcf --plan <digest> --continuation <rule> --tornado` / rebuild DCF and continuation receipt |
+| FFOREST-REF-187 | DealRefClassMissing | acquisition or disposition requested without a realized-deal reference class | 3 | `fforest refclass list` / attach a realized-deal `RefClassRef` (G-CAP-REF) |
+| FFOREST-REF-188 | UnmatchedCompPointMark | unmatched comparable transaction used as a point NAV mark | 3 | `fforest value compare --alternatives <alts> --index <idx>` / widen to scenario corridor or match comps |
+| FFOREST-REF-189 | LaunderedOptionValue | option value claimed without a revealing stage gate and recourse policy | 3 | `fforest capital candidate add --kind <k> --stages <s.toml> --entity <e>` / stage observation + recourse |
+| FFOREST-REF-190 | PartialValueAsTotal | finite cashflows requested as total value while continuation is unknown | 3 | `fforest value dcf --plan <digest> --continuation <rule> --tornado` / declare continuation or accept `PartialValue` |
+| FFOREST-REF-191 | IncompleteCapitalCandidate | candidate lacks entity, cash timing, retained rights or obligations | 3 | `fforest capital candidate add --kind <k> --stages <s.toml> --entity <e>` / supply required fields |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1137,11 +1137,11 @@
 ### 26.10 Refusals
-| Code | Condition → fix | Exit |
-|---|---|---|
-| FFOREST-REF-192 | card, policy or plan cites a superseded parent digest → rebuild from current parents | 6 |
-| FFOREST-REF-193 | card requested as mandate-eligible without an estimator → register one; stay advisory | 3 |
-| FFOREST-REF-194 | slate changed after evidence without a re-freeze → re-freeze and re-digest | 6 |
-| FFOREST-REF-195 | do-nothing or `buy_evidence` missing, or no recourse → add the alternative | 3 |
-| FFOREST-REF-196 | retrospective card uses information after `as_known_at` → rebuild bitemporally | 3 |
-| FFOREST-REF-197 | plan-line tolerance without a pinned stream, vintage or coefficient → pin it | 3 |
-| FFOREST-REF-198 | QoE-flagged item in a recurring metric → reclassify as non-recurring | 3 |
-| FFOREST-REF-199 | company or gym task without a mandate objective → attach a mandate card | 3 |
+| Code | Name | Condition | Exit | `fix_cmd` / `fix_hint` |
+|---|---|---|---|---|
+| FFOREST-REF-192 | SupersededParentDigest | card or plan cites a superseded parent digest (stale certificate: P3A 151) | 6 | `fforest decision card build --tier <t> --pricing <p>` / rebuild from current parent digests |
+| FFOREST-REF-193 | TailEstimatorMissing | card requested as mandate-eligible without a registered tail estimator | 3 | `fforest decision inspect --stability --regret` / register an estimator or keep advisory |
+| FFOREST-REF-194 | UnfrozenSlateChanged | alternative slate altered after evidence without re-freezing and re-digesting | 6 | `fforest decision card build --tier <t> --pricing <p>` / re-freeze slate before evidence |
+| FFOREST-REF-195 | RequiredAlternativeMissing | do-nothing or `buy_evidence` missing (with no timing justification), or missing recourse | 3 | `fforest decision voi --card <id> --test <obs-key> --mc-se` / add do-nothing, `buy_evidence` and recourse |
+| FFOREST-REF-196 | Retired (R1 ownership) | retrospective card uses post-`as_known_at` data → P2 108 `AvailabilityLookahead` | — | see P2 §8.6 (108, exit 3); rebuild via `as_of_decision` |
+| FFOREST-REF-197 | UnpinnedLineTolerance | plan-line tolerance lacks pinned stream, vintage or coefficient | 3 | `fforest plan check --plan <digest>` / pin stream, vintage and coefficient on every `PlanLine` |
+| FFOREST-REF-198 | QoeFlagInRecurringMetric | §25 QoE-flagged item included in a recurring KPI or company score | 3 | `fforest company kpi --entity <e> --period <p> --lint` / reclassify item as non-recurring |
+| FFOREST-REF-199 | MandateObjectiveMissing | company or gym task submitted without a `MandateCard` objective | 3 | none / attach a typed `MandateCard` (§26.6) before scoring |
```

---

### R3-12 — Fix `P5B` data licence tiers in `§19.4` and repair four broken cross-references (`§11's`, `§23`, `KILL-FF-DATA`, missing Resolute AD rate)

**Rationale:**  
1. **Wrong `P5B` licence tiers (`P3B:579–585`):** `§19.4` labels `TTPT`, `LA LDAF`, `WA DNR/BCTS/BLM/IDL`, and `PPI WPU0811, filings` generically as **`public`**, hiding the binding `P5B §33.4` & Appendix E/F enforcement rules:
   - `TTPT` and `LA LDAF` are **`T3IsolatedOrFactsOnly`** (free state PDFs: extract derived facts only; redistributing raw PDF bytes triggers `P5B FFOREST-REF-264`, exit 7!).
   - `BCTS` and `BC appraisal manuals` are **`T2OpenAttribution`** (`OGL-BC`), which **mandates `FMT-NOTICE-1`** (`FFOREST-REF-253` if omitted!). `BLM` is `T1PublicDomain`; `WA DNR`/`IDL` are `T2`/`T3` facts-only.
   - `PPI WPU0811` is `T1PublicDomain`, whereas `SEC EDGAR / SEDAR+` filings are **`T3IsolatedOrFactsOnly`** (`≤ 10 req/s` + declared User-Agent + anonymized analog labels, `E265, E284`).
   - `FIA/TPO` is `T1PublicDomain` **plus `StatutoryFiaTpoProtected` (`7 U.S.C. § 2276`, `FFOREST-REF-252`, exit 7)**.
2. **Four broken cross-references / omissions:**
   - `P3B:892` (`INV-VAL-4`): *"the general tails-from-marginals refusal is §11's"* → **WRONG**. It is owned by **`P3C §21.7` (`FFOREST-REF-123 TailFromMarginals`, guard `G-RISK-2`)**!
   - `P3B:167` (`SaleContract`): `right: RightsBundleRef /* §23 */` → **WRONG**. `RightKind`, `CompatibilityRow`, and `FFOREST-REF-124` are owned by **`P3C §22.5–22.6`**, not `§23` (access/regulatory obligations are `§23`).
   - `P3B:732`: **`KILL-FF-DATA`** → renamed in `P5B §33.10` to **`KILL-DATA-01`**.
   - `P3B:549`: omits `Resolute 13.13%` from the AD list (`E291`), making `P3B:628`'s `Resolute 25.55%` (`12.42% + 13.13%`, `E292`) appear un-derivable from `§19.1`!

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -167,1 +167,1 @@
-pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef /* §23 */,
+pub struct SaleContract { id: ContractId, form: ContractForm, right: RightsBundleRef /* §22.5–22.6 */,
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -549,1 +549,1 @@
-| AD/CVD 2024 POR | CVD WF 15.31, Resolute 12.42, others 14.11%; AD Canfor 17.00, WF 4.71, others 10.64% | E290–E291 |
+| AD/CVD 2024 POR | CVD WF 15.31, Resolute 12.42, others 14.11%; AD Canfor 17.00, WF 4.71, Resolute 13.13, others 10.64% | E290–E291 |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -580,6 +580,6 @@
-| LA LDAF | Louisiana first-sale stumpage, quarterly | VAL; `outcome_vintage_rule` | public; suppression [U] |
-| WA DNR, BCTS, BLM, IDL | winning bid per sale and P(no sale) | powered resolution lane | public; upset censoring |
-| BC appraisal manuals | logging and haul cost equations | shape oracle (B5:146) | OGL-BC (E264, E279) |
-| PPI WPU0811, filings | lumber index; realized prices and volumes | drivers; top-down checks | public (E265, E276) |
+| LA LDAF | Louisiana first-sale stumpage, quarterly | VAL only; `outcome_vintage_rule` + `Redacted` | `T3` facts-only PDF (REF-264); Doyle/cord; suppression [U] |
+| WA DNR, BCTS, BLM, IDL | winning bid per sale and P(no sale) | powered resolution lane (PNW/BC only) | BLM `T1`; BCTS `T2` (`OGL-BC`, `FMT-NOTICE-1`); WA DNR/IDL `T2`/`T3`; upset censoring |
+| BC appraisal manuals | logging and haul cost equations | shape oracle (B5:146) | `T2` (`OGL-BC`, `FMT-NOTICE-1` req., REF-253; E264, E279) |
+| PPI WPU0811; EDGAR/SEDAR+ | lumber index; realized prices and volumes | drivers; top-down `REIT-MACRO-CHECK` | PPI `T1`; filings `T3` facts-only (`≤10 req/s` + User-Agent; anonymized analogs, E265, E284) |
 | TMS, RL, F2M, RISI | stumpage, lumber, delivered prices | human plausibility only | `T4Banned` (E281; §33) |
-| FIA/TPO | removals; aggregate procurement distance | volume and radius checks | mill-level confidential (E278) |
+| FIA/TPO | removals; aggregate procurement distance | volume and radius checks | `T1` + `StatutoryFiaTpoProtected` (7 U.S.C. § 2276, REF-252 exit 7; E278, E293) |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -732,2 +732,2 @@
-- **KILL-FF-DATA** (§37; ADJ X4 r9) keys on TTPT continuity with an East-TX-only fallback; markets and woodflow
+- **KILL-DATA-01** (§33.10, §37; ADJ X4 r9; formerly KILL-FF-DATA) keys on TTPT continuity with an East-TX-only fallback; markets and woodflow
   inherit it.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -892,1 +892,1 @@
-- **INV-VAL-4** CVaR and VaR use joint ScenarioIndex draws only; the general tails-from-marginals refusal is §11's.
+- **INV-VAL-4** CVaR and VaR use joint ScenarioIndex draws only; the general tails-from-marginals refusal is §21.7's (P3C FFOREST-REF-123 `TailFromMarginals`, G-RISK-2).
```

---

### R3-13 — Disclose the age-15 thin (`KA-1a` vs `KA-1b`, `R-18`) and fix `GATE-VAL-01`'s impossible exact-rational match on rounded decimals (`333.5/−366.5`)

**Rationale:**  
Just as we caught in `P3A` (`R1_rulings.md R-18`, now integrated in `P3A §15.3 ADR-REG-06:1051–1054`), `P3B §20.1, §20.3, §20.12` reports both `−$263.15/ac` (`$2,279.34/ac` flip) and `333.5 / −366.5` without explaining the **$103.32/ac** difference between them, AND `GATE-VAL-01` (`:920–921`) asks for *"Exact rational equality on FS-1 LEV −$263.15/ac, the carry pair 333.5 / −366.5"*.

Exact rational re-derivation (`fractions.Fraction`, `C0 = $300`, `F28 = $2,150`, `r = 5/100`, `carry = $35/yr`):
- **`KA-1a` (unthinned, T = 28):**
  - No carry: `(-300 + 2150 / 1.05^28) / (1 - 1.05^-28) = $333.5336.../ac` → rounded to cent **`$333.53/ac`** (NOT `333.50`!).
  - With `$35/ac/yr` carry (`-$700.00` PV): `333.5336... - 700 = -$366.4664.../ac` → rounded to cent **`−$366.47/ac`** (NOT `−366.50`!).
  - Age-29 flip threshold (`KA-1a`): `1.05 × 2150 + 35 + 0.05 × (−366.4664...) = $2,274.1767.../ac` (**`$2,274.18/ac`**).
- **`KA-1b` (thinned at age 15: `+20 t/ac × $8/t = +$160/ac`):**
  - Thinning LEV increment: `(160 / 1.05^15) / (1 - 1.05^-28) = +$103.3187.../ac`.
  - No carry: **`$436.8523.../ac`** (`$436.85/ac`); with carry: **`−$263.1477.../ac`** (`−$263.15/ac`).
  - Age-29 flip threshold (`KA-1b`): `1.05 × 2150 + 35 + 0.05 × (−263.1477...) = $2,279.3426.../ac` (**`$2,279.34/ac`**).
  - No-thin age-28 flip vs age-15 thin: `2150 + 160 × 1.05^13 = $2,451.7039.../ac` (**`$2,451.70/ac`**).

Because `1.05^-28` has denominator `21^28`, an implementer asserting exact rational equality against decimal `333.5` or `-366.5` (off by `3.4¢`) or even `-263.15` (off by `0.23¢`) will fail! `GATE-VAL-01` must assert exact rational equality against the closed-form rational formulas and cent-exact equality after `P2 §8.4`'s declared rounding rule.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -764,1 +764,1 @@
-| FS-1 LEV | −$263.15 per planted acre at 5% real (synthetic fixture) | B4:517–518 |
+| FS-1 LEV (KA-1b) | −$263.15/ac with carry (+$436.85/ac without) at 5% real, incl. age-15 thin +$160/ac (adds +$103.32/ac vs KA-1a) | B4:517–518; R-18 |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -770,1 +770,1 @@
-| Carry | 333.5 − 35/0.05 = −366.5; the "Faustmann refuter" was a carry artefact | ADJ X4 |
+| Carry (KA-1a unthinned) | $333.53 − 35/0.05 = −$366.47/ac (rounded 333.5 / −366.5); the "Faustmann refuter" was a carry artefact | ADJ X4; R-18 |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -789,2 +789,3 @@
-  discounted at real rates and nominal at nominal. Carry is always stated: the same regime gives 333.5 without carry
-  and −366.5 with $35/ac/yr at 5% (ADJ X4).
+  discounted at real rates and nominal at nominal. Both carry and any intermediate thin are always stated (R-18;
+  §15.3 ADR-REG-06): unthinned KA-1a gives $333.53/ac without carry and −$366.47/ac with $35/ac/yr at 5% (ADJ X4);
+  thinned KA-1b (+$160/ac at age 15) adds +$103.32/ac, giving $436.85/ac without carry and −$263.15/ac with carry.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -797,3 +797,4 @@
 - **Flip thresholds** (B4:476–480) are screens, not yield predictions: to beat cutting now, age-29 gross must exceed
-  `1.05 × 2150 + 35 + 0.05 × (−263.15) ≈ $2,279.34/ac`; to match the age-15 thin, no-thin needs age-28 gross above
-  `2150 + 160 × 1.05^13 ≈ $2,451.70/ac`.
+  `1.05 × 2150 + 35 + 0.05 × (−263.1477…) ≈ $2,279.34/ac` under thinned KA-1b (`$2,274.18/ac` under unthinned KA-1a
+  with LEV −$366.47/ac); to match the age-15 thin, no-thin needs age-28 gross above `2150 + 160 × 1.05^13 ≈ $2,451.70/ac`.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -920,4 +920,6 @@
-- **GATE-VAL-01 (M1), known answers.** Exact rational equality on FS-1 LEV −$263.15/ac, the carry pair 333.5 /
-  −366.5, the FS-1 identity replay, the flip thresholds $2,279.34 and $2,451.70 and the break-evens $730.48 and
-  $773.35/ac; 12 planted errors (missing carry, real/nominal mix, double continuation; 4 each) all refused. Feeds
-  GATE-GYM-KA-01 (§27).
+- **GATE-VAL-01 (M1), known answers.** Exact rational equality against the closed-form rational formulas (and
+  cent-exact equality after §8.4's declared rounding rule) on KA-1a unthinned LEV ($333.53 without / −$366.47 with
+  $35/ac/yr carry), KA-1b thinned LEV ($436.85 without / −$263.15 with carry), the FS-1 identity replay, the flip
+  thresholds ($2,274.18 KA-1a, $2,279.34 KA-1b, and $2,451.70 no-thin vs thin) and the break-evens $730.48 and
+  $773.35/ac; 12 planted errors (missing carry, real/nominal mix, double continuation; 4 each) all refused. Feeds
+  GATE-GYM-KA-01 (§27).
```

---

### R3-14 — Apply `R1_rulings.md R2-01` exact binomial operating characteristics to `GATE-DEC-01`, `GATE-WOOD-03`, and `GATE-MILL-02`

**Rationale:**  
`R1_rulings.md R2-01` requires every multi-class or rate-based gate to state its exact binomial pass probability at spec (`≥ 0.95`) and at the alternative (`≤ 0.05`). Exact binomial re-derivation of `P3B`'s three stochastic gates reveals a major design flaw in `GATE-DEC-01` and missing operating characteristics in `GATE-WOOD-03` and `GATE-MILL-02`:

1. **`GATE-DEC-01` (`P3B:1159–1166`) fails BOTH ends of `R2-01`!**  
   Current rule: `12` configurations × `4` disruption patterns = `48` instances, pass at `≤ 3/48` misses AND `≤ 1/12` configs with any miss (`CP95 = 33.87%` at `1/12`):
   - **Too harsh on a good per-instance solver:** if each independent instance succeeds at `p = 0.95`, a 4-pattern config is miss-free with probability `0.95^4 = 0.8145`, so the `≤ 1/12` configs rule passes a **`p = 0.95` solver ONLY `31.82%` of the time** (and `76.22%` even at `p = 0.98`)!
   - **Too weak on broken configurations:** at the config level, `≤ 1/12` failing configs has `P(pass | p_cfg = 0.95) = 0.8816 < 0.95`, while passing a bad `p_cfg = 0.80` solver **`27.49%`** of the time (`0.75 → 15.84%`, `0.70 → 8.50%`)!
   - **Cheap fix (synthetic Sim instances):** Enlarge `GATE-DEC-01` from `12` to **`36` independent configurations × `4` disruption patterns = `144` instances**, passing at **`≤ 4/36` failing configs**, `≤ 8/144` total misses, and `0` false feasibility. Exact config-level binomial operating characteristics: **`P(pass | p_cfg = 0.95) = 0.9676 ≥ 0.95`**, **`P(pass | p_cfg = 0.75) = 0.0342 ≤ 0.05`** (`p_cfg = 0.70 → 0.0071`; `CP95 = 23.65%`)! (Alternatively `50` configs, `≤ 5/50` separates `0.95` from `0.80` at `0.9622 / 0.0480`.)
2. **`GATE-WOOD-03` (`≥ 22/24`, `P3B:254–256`) and `GATE-MILL-02` (`≥ 18/20`, `P3B:501–504`):**  
   Because physical held-out kiln charges and Shadow tenant dispatch windows are externally data-limited (`n = 20 / 24`), neither achieves `0.95 / 0.05` separation on `n = 20–24` alone:
   - `GATE-WOOD-03 (≤ 2/24)`: `CP95 = 23.98%`; `P(pass | p = 0.95) = 0.884`, `P(0.90) = 0.564`, `P(0.80) = 0.115`, `P(0.75) = 0.040`.
   - `GATE-MILL-02 (≤ 2/20)`: `CP95 = 28.26%`; `P(pass | p = 0.95) = 0.925`, `P(0.90) = 0.677`, `P(0.80) = 0.206`, `P(0.75) = 0.091`, `P(0.70) = 0.036`.
   Publishing these exact binomial probabilities explicitly per `R2-01` and binding both gates to ongoing post-admission `fs-eproc` `BernoulliMixtureCs` monitoring (`§10.6`) makes their statistical limits transparent.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -254,3 +254,5 @@
 - **GATE-WOOD-03 (after GATE-WOOD-05), dispatch = B4-DISPATCH (B4:455).** 24 dated windows (12 ordinary, 12
   stressed, ≥ 4 compound). Pass 24/24 quotes record-proved, 0 unsupported dispatches, ≥ 22/24 accepted volumes
-  inside pre-registered intervals. CP bound at 2/24 is 24.0% (X3 App. A P4): a screen, never alone a mandate ceiling.
+  inside pre-registered intervals. Exact binomial OC (R2-01): CP95 at 2/24 is 24.0%; P(pass | p = 0.95) = 0.884,
+  P(0.80) = 0.115, P(0.75) = 0.040. Because Shadow windows are data-limited, this is an admission screen paired with
+  ongoing §10.6 `BernoulliMixtureCs` monitoring, never alone a mandate ceiling (see §28.16 D-13).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -501,4 +501,5 @@
 - **GATE-MILL-02 (M3+, after OPEN-MILL-1), kiln = B4-KILN (B4:456).** One species × thickness × schedule domain, 20
   held-out charges. Pass ≥ 18/20 final moisture within ±2 pp on the stated basis, mass closure 20/20, time to target
-  reported against the empirical card. CP bound at 2/20 is 28.3% (X3 App. A P4); a pass admits one surface to one
-  domain and certifies nothing about control.
+  reported against the empirical card. Exact binomial OC (R2-01): CP95 at 2/20 is 28.3%; P(pass | p = 0.95) = 0.925,
+  P(0.80) = 0.206, P(0.75) = 0.091, P(0.70) = 0.036. Because physical charges are data-limited, a pass is a bounded
+  domain-admission screen backed by §10.6 coverage tracking, certifying nothing about control.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1159,8 +1159,10 @@
-- **GATE-DEC-01 (M9–M12), recourse; amends B4-RECOURSE (B4:453; ADJ X3 r4).** 48 held-out instances = 12
-  configurations × 4 disruption patterns (one compound closure), clustered by configuration. A miss is a gap
-  > 5% of `max($1, exact − checked hold value)` or an infeasible report on a feasible case. Pass ≤ 3/48 misses,
-  ≤ 1/12 configurations with any miss, 0 false feasibility; CP bound at 1/12 configurations is 33.9% (X3 App. A P4).
+- **GATE-DEC-01 (M2 [months 9–12]), recourse; amends B4-RECOURSE (B4:453; ADJ X3 r4; sized per R2-01).** 144 held-out
+  Sim instances = 36 independent configurations × 4 disruption patterns (one compound closure), clustered by
+  configuration. A miss is a gap > 5% of `max($1, exact − checked hold value)` or an infeasible report on a feasible
+  case. Pass ≤ 8/144 misses, ≤ 4/36 configurations with any miss, and 0 false feasibility. Exact config-level binomial
+  OC (R2-01): P(pass | p_cfg = 0.95) = 0.968 ≥ 0.95, P(p_cfg = 0.75) = 0.034 ≤ 0.05, P(p_cfg = 0.70) = 0.007, CP95
+  at 4/36 = 23.6% (replacing the 12-config rule, which passed p_cfg = 0.80 at 27.5% and p_inst = 0.95 at only 31.8%).
   Before GATE-WOOD-05 the instances use fixed outlet prices under outlet shocks, so a pass supports the strategic
   tier and the fixed-price quote tier only. **H-B4-E's quote-tier recourse is not tested, and cannot SURVIVE, until
   a re-run on instances built from an admitted Shadow/MVC-2 QuoteBook (D-12).** A pass is necessary for any SURVIVE
   claim, not sufficient.
```

---

### R3-15 — Close `PlanOfRecord` / `PlanLine` schema gaps (`supersedes`, `world`, 3-part `LineTolerances`, `RuleEditionId`, `R-20` leases, and `§23 ReliefPending` send-time recheck)

**Rationale:**  
Inspecting `P3B §26.5` (`:1027–1036`) alongside `§26.8` (`:1099–1108`) and `P4 §28.7` (`:910–924`, `R-20`) exposes four concrete schema defects:
1. **Self-contradiction on `PlanLine` tolerances:** `§26.5` (`:1027–1028`) requires **three** tolerances per line (`reserve ≥ index × k on a pinned stream and vintage; volume ± x%; window ± w days`), yet `§26.8` (`:1104–1106`) provides only a single `tolerance: Option<Tolerance>` carrying `(stream, vintage, k, TolKind)` — leaving no typed fields for volume or window tolerances!
2. **Missing `supersedes: Option<PlanDigest>` and `world: WorldKind` on `PlanOfRecord`:** Unlike `P3A PlanCertificate.supersedes` and `P2 INV-LEDGER-1` (*"corrections supersede"*), `PlanOfRecord` has only a bare `version: u32` with no ancestor digest and no `WorldKind` (risking cross-world confusion against `P4 INV-AUTH-1` / `FFOREST-REF-308`).
3. **Missing `RuleEditionId` and `R-20` `lease_ttl` on `PlanLine`:** `P4 §28.7` (`:915–923`, `R-20`) binds every `Reserved` line reservation to a lease (`min(class quote life, 24 h)`) and requires a **send-time recheck** against `§23 ReliefPending` disturbance shocks (`R2-14`) and superseded rule editions (`FFOREST-REF-146`). Adding `editions: Vec<RuleEditionId>` and `lease_ttl: Option<Duration>` to `PlanLine` makes economic and authority conformance checkable from one schema.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1034,3 +1034,5 @@
 - **Economic conformance** is checked here (authority conformance is §28's): every tolerance names a stream and
   vintage (FFOREST-REF-197); every line is covered by a §16 certificate at its pricing mode, plus a §17 reservation
-  snapshot only once GATE-WOOD-05 has passed; triggers use registered observation keys only.
+  snapshot (with §28.7 lease TTL, R-20) only once GATE-WOOD-05 has passed; every line pins its `RuleEditionId`s and
+  rechecks at send against any §23 `ReliefPending` disturbance shock on its footprint (§28.7); triggers use
+  registered observation keys only.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1102,6 +1102,9 @@
-pub struct PlanOfRecord { digest: PlanDigest, version: u32, period: ForestSpan, body: OperatingPlan,
-    recipients: Vec<RecipientRef>, salted_commitment: Blake3 }   // ratified by §28 HumanRoot signatures
-pub struct PlanLine { id: PlanLineId, action: ActionClassId, qty: QtyBand, window: TimeWindow,
-    tolerance: Option<Tolerance>, certificate: Blake3, reservations: Vec<ReservationId> /* empty pre-gate */ }
-pub struct Tolerance { stream: StreamId, vintage: Vintage, k: Ratio, kind: TolKind /* Floor | Band */ }
+pub struct PlanOfRecord { digest: PlanDigest, version: u32, supersedes: Option<PlanDigest>, world: WorldKind,
+    period: Interval<ForestTime>, body: OperatingPlan, recipients: Vec<RecipientRef>,
+    salted_commitment: Blake3 }                                  // ratified by §28 HumanRoot signatures
+pub struct PlanLine { id: PlanLineId, action: ActionClassId, qty: QtyBand, window: Interval<ForestTime>,
+    tolerances: LineTolerances, editions: Vec<RuleEditionId>, lease_ttl: Option<Duration> /* §28.7 R-20 */,
+    certificate: Blake3, reservations: Vec<ReservationId> /* empty pre-gate */ }
+pub struct LineTolerances { price: Option<PriceTolerance>, volume_pct: Ratio, window_slack_d: u16 }
+pub struct PriceTolerance { stream: StreamId, vintage: Vintage, k: Ratio, kind: TolKind /* Floor | Band */ }
```

---

### R3-16 — Add Lagrangian quota duals `λ_d` into the bucking DAG DP recursion and quota-consistent wrong-destination regret (`§17.4`)

**Rationale:**  
`P3B §17.4` (`:70–76`) writes `V[i] = max_{j,d}(netback(i,j,d) + V[j])` and then says *"LP duals may generate patterns, each with scope and expiry"* and *"Wrong-destination cost is the regret of the chosen routing against the DP optimum under the same quotas and prices"*.

Two mathematical fixes make this column-generation seam actually work:
1. **Include the quota dual term in the DP recursion:** For LP duals `λ_d ≥ 0` on shared mill/period quotas to generate pricing patterns (Dantzig–Wolfe pricing), the DP arc weight must be **`reduced_netback(i, j, d) = netback(i, j, d) − λ_d · q(i, j, d)`** (where `q(i, j, d)` is the log's quota consumption on destination `d`'s declared `MeasurandId`, reducing to `λ_d = 0` at unconstrained fixed prices).
2. **Quota-consistent wrong-destination regret & non-linear log scaling:** Because log rules (Doyle `∝ (D − 4)²·L/16`, Scribner) are non-linear in diameter and length (`P2 §8.4`), vertices `i` index discrete stem height (cm) and each arc `(i, j, d)` evaluates taper/sweep/defect qualification and `ExactQty` on `d`'s `MeasurandId` directly (`O(S · K · D)` ops/stem, `< 6,000` ops for a typical 50-vertex stem). Computing **wrong-destination regret** at the same active quota duals `λ_d` prevents binding mill quotas from falsely appearing as "wrong-destination" errors.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -68,9 +68,11 @@
-Products are veneer, poles, sawtimber, chip-and-saw, pulpwood and fuel (owner §5); the wedge uses pulpwood,
-chip-and-saw and sawtimber (B5:178). The DAG DP's vertices are feasible cuts (trim, kerf, swept diameter, defect
-boundaries); an arc is a qualified log to a destination, or cut-to-waste. The recursion is
-`V[i] = max_{j,d}(netback(i,j,d) + V[j])` with netback = price-matrix entry − incremental haul − processing penalty
-(E214); ties break on canonical lot keys (B4:286–289). Uncertain taper or defect yields routed product
-distributions, never a verified grade. A bounded slate of buck patterns per stand enters the master with exclusive
-stem use and mill and period quotas shared across stems and forms; LP duals may generate patterns, each with scope
-and expiry (B4:290–293). **Wrong-destination cost** (owner §5) is the regret of the chosen routing against the DP
-optimum under the same quotas and prices, per lot and product. The chain runs tree list (§14) → taper → DP against
+Products are veneer, poles, sawtimber, chip-and-saw, pulpwood and fuel (owner §5); the wedge uses pulpwood,
+chip-and-saw and sawtimber (B5:178). The DAG DP's vertices `i` index discrete stem heights (cm) at feasible cuts (trim,
+kerf, swept diameter, defect boundaries); an arc `(i, j, d)` qualifies a log on destination `d`'s declared
+`MeasurandId` (handling non-linear log-rule scaling directly, §8.4), or cuts to waste. The column-generation recursion
+is `V[i] = max_{j,d}(netback(i,j,d) − λ_d·q(i,j,d) + V[j])` with `netback` = price-matrix entry − incremental haul −
+processing penalty (E214), `λ_d ≥ 0` the active mill/period quota dual (`λ_d = 0` at unconstrained fixed prices), and
+`q(i,j,d)` the arc's quota draw; ties break on canonical lot keys (B4:286–289). Uncertain taper or defect yields
+routed product distributions, never a verified grade. A bounded slate of buck patterns per stand enters the master
+with exclusive stem use and shared mill/period quotas; LP duals `λ_d` generate new patterns with scope and expiry
+(B4:290–293). **Wrong-destination cost** (owner §5) is the regret of the chosen routing against the DP optimum at the
+same prices and active quota duals `λ_d`, per lot and product (so binding mill quotas never read as mis-routing). The chain runs tree list (§14) → taper → DP against
```

---

### R3-17 — Fix `GATE-MKT-03` Layer-2 admission sign-falsifier edge cases (vacuous 0-event pass, macro confounding, and 5-release `"±2"` window)

**Rationale:**  
`P3B §19.13` (`:727–729`) defines `GATE-MKT-03`: *"For every closure or opening registered in TTPT's region (E274), the family's predicted sign of local stumpage change must hold within ±2 releases; a family contradicted on any event is not admitted."*

Three methodological defects make this gate fragile:
1. **Vacuous pass at `k = 0`:** If no new East Texas closure/opening occurs by `M1` [month 6], *"a family contradicted on any event is not admitted"* admits **every** family with zero tests!
2. **Existential `"within ±2 releases"` window (`96.9%` false pass!):** Checking whether a sign holds at *any* of the 5 releases `{-2, -1, 0, +1, +2}` (including 4 months *before* the event!) gives a random-sign process a `1 − 0.5^5 = 96.9%` pass rate per event!
3. **Raw nominal stumpage vs relative product spread:** If a pulp mill closes during a macro housing rally, raw East TX stumpage can rise even while pine pulpwood falls sharply relative to sawtimber or `WPU0811`. Measuring a **pre-registered single post-event window** (`[announcement_release, closure_release + 2]`) on the **relative spread** (affected product minus unaffected regional product / `WPU0811` residual) removes macro confounding and eliminates multi-release peeking.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -727,3 +727,7 @@
-- **GATE-MKT-03 (M6), Layer-2 admission (ADJ X3 r3; IW-09).** For every closure or opening registered in TTPT's
-  region (E274), the family's predicted sign of local stumpage change must hold within ±2 releases; a family
-  contradicted on any event is not admitted. With so few events this is a falsifier, not a calibration.
+- **GATE-MKT-03 (M1 [month 6]), Layer-2 admission (ADJ X3 r3; IW-09).** Requires `k ≥ 1` registered mill closures or
+  openings in TTPT's region (drawn from the 2010–2026 archived TTPT history as a `HindcastOnly` admission screen per
+  P2 ADR-FCST-06, plus any prospective events; if `k = 0`, status is `NotRun` and KILL-MKT-1's exogenous-shock
+  fallback applies — never a vacuous pass). For each event, the family's predicted sign must hold on one pre-registered
+  post-event window (`[announcement_release, closure_release + 2]`, never a multi-release `"±2"` existential search)
+  measured on the **affected-product spread** relative to unaffected regional products / `WPU0811` to control for macro
+  trends; a family contradicted on any event is not admitted. This is an admission falsifier, never a calibration.
```

---

### R3-18 — Harden `INV-VAL-5` / `GATE-VAL-02` bootstrap stability (cluster-level `ScenarioIndex` resampling, deterministic seeding, `B = 200 → 1,000`)

**Rationale:**  
`P3B §20.9` (`:893`), `§20.11` (`:917`), and `§20.12` (`:924`) flag a capital-program selection as fragile when its selection frequency over `≥ 200` bootstrap resamples is `< 0.8`. Re-deriving the binomial Monte Carlo error at `B = 200` shows:
- At `f = 0.80`, `SE = sqrt(0.80 × 0.20 / 200) = 0.0283` (`95%` half-width `±5.54%`): a stable `f = 0.82` program is falsely flagged fragile **`20.20%`** of the time, and an unstable `f = 0.78` program escapes **`27.86%`** of the time!
- At **`B = 1,000`** (trivial compute on already-cached `CapitalCandidate` scenario cashflows), `SE` drops to **`0.0126`** (`±2.48%`): the `f = 0.82` false-fragile rate falls to **`4.72%`**, `f = 0.78` detection climbs to **`93.29%`**, and `f = 0.75` detection reaches **`99.99%`**.
- Equally important, `P3B` never specifies **what unit is resampled** or **how the bootstrap is seeded**: to honor `P2 INV-FCST-3` and `P4 INV-GYM-8`, resampling must draw **whole `ScenarioIndex` wood-basket worlds with replacement** using a deterministic `KernelCtl` `PhiloxKey`, and emit the exact binomial MC SE alongside the selection frequency.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -893,1 +893,3 @@
-- **INV-VAL-5** A selection with frequency < 0.8 over ≥ 200 bootstrap resamples is labelled fragile (G-CAP-C).
+- **INV-VAL-5** Bootstrap stability resamples whole `ScenarioIndex` wood-basket worlds (never stands within a world,
+  INV-GYM-8) under a deterministic `KernelCtl` `PhiloxKey`; a selection with frequency < 0.8 over ≥ 1,000 resamples
+  (SE ≤ 0.013 at 0.80, vs 0.028 at 200) is labelled fragile with its MC SE reported (G-CAP-C).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -917,1 +917,1 @@
-| `fforest capital candidate add` / `program check` | `--kind --stages --entity` / `--program --bootstrap 200` | M4 |
+| `fforest capital candidate add` / `program check` | `--kind --stages --entity` / `--program --bootstrap 1000` | M4 |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -924,3 +924,3 @@
-- **GATE-VAL-02 (M4), capital program.** Selection frequency over ≥ 200 resamples reported on FS-3 fixtures; 8
-  planted cases (2 each: laundered option, marginal CVaR, missing reference class, HBU double count). Pass 8/8
-  refused and every fragile selection labelled.
+- **GATE-VAL-02 (M4), capital program.** Whole-world cluster bootstrap selection frequency (≥ 1,000 resamples,
+  deterministic seed, MC SE reported) verified on FS-3 fixtures; 8 planted cases (2 each: laundered option, marginal
+  CVaR, missing reference class, HBU double count). Pass 8/8 refused and every fragile selection labelled.
```

---

### R3-19 — Enforce `FMT-ENV-1` `envelope.data` scoping, `Claim`-wrapped leaves (`INV-ENV-2`), and `P2 OPEN-ENV-1` non-appraisal wording across all five `Agent view` sections

**Rationale:**  
`P3B:195` writes *"The §29 envelope adds `pricing_mode`, `routes[]`..."*, implying ad-hoc top-level keys on `FMT-ENV-1`. Under `P4 §29.6` (`:1261–1293`) and `P2 §11.4–11.5` (`INV-ENV-2`), `FMT-ENV-1` has a frozen top-level layout (`v, event, verb, status, exit, world, mandate, anchor, data, certificate, epistemic, flags, effect_state, refusal, warnings, next_actions, receipts, x-fforest-untrusted`): all domain fields MUST live inside **`envelope.data`** typed by `registries/verbs.toml`'s `output_schema`, with every numeric leaf serialized as a `Claim` so `epistemic` folds over them automatically (`NL-1, NL-2, NL-5`). In addition, `P2 §11.5 OPEN-ENV-1` (`:858–860`) explicitly delegates the non-appraisal disclaimer (`"model value under stated assumptions; not an appraisal"`) and `G-NOCLAIM-1` word ban (`"appraised value"`, `"fair market value"`) to `§20`'s outputs — `P3B §20.8` should enforce it directly.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -195,2 +195,2 @@
-**Agent view.** The §29 envelope adds `pricing_mode` (`fixed_price` or `quote_book:<digest>`), `routes[]`
-(bookable, conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume`, `stranded_lots[]` and
+**Agent view.** Inside `FMT-ENV-1`'s `data` object (never as top-level envelope keys; numeric leaves serialized as
+§7 `Claim`s per INV-ENV-2), woodflow verbs return `pricing_mode` (`fixed_price` or `quote_book:<digest>`), `routes[]`
+(bookable, conditional, or unbookable with reason), `shocks_applied[]`, `unmatched_volume`, `stranded_lots[]` and
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -459,2 +459,2 @@
-**Agent view.** `mill card check` returns the binding stage per draw, the capacity triple, and out-of-box flags
-with the nearest in-box card; `mill option compare` returns the three values with dated cash lines and the product
+**Agent view.** In `envelope.data` (all numeric leaves as `Claim`s), `fforest mill card check` returns the binding
+stage per draw, the capacity triple, and out-of-box flags with the nearest in-box card; `fforest mill option compare`
+returns the three values with dated cash lines and the product
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -675,2 +675,2 @@
-**Agent view.** `market basket show` returns nodes, the concentration KPI, active conditions and the layer that
-priced each number; `forecast register` (§10) on a TTPT observation key returns a registry receipt and release
+**Agent view.** In `envelope.data` (numeric leaves as `Claim`s), `fforest market basket show` returns nodes, base and
+downside concentration KPIs, active conditions and the layer that priced each number; `fforest forecast register` (§10) on a TTPT observation key returns a registry receipt and release
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -883,4 +883,5 @@
-**Agent view.** `value compare` returns corridors per alternative, the return decomposition, the tornado, flip
+**Agent view.** In `envelope.data` (numeric leaves as `Claim`s), `fforest value compare` returns corridors per alternative, the return decomposition, the tornado, flip
 thresholds, `PartialValue` whenever continuation is unknown, and `next_actions` such as `value lev --carry excluded`
-and `decision card build`. An agent may compute values in every world; it may not give a real party an appraisal,
-tax view or investment advice (MOR_CASE:41).
+and `decision card build`. Every §20 output prints `"model value under stated assumptions; not an appraisal"` and bars
+`"appraised value"` / `"fair market value"` via §11 G-NOCLAIM-1 (OPEN-ENV-1). An agent may compute values in every
+world; it may not give a real party an appraisal, tax view or investment advice (MOR_CASE:41).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -1117,3 +1117,3 @@
-**Agent view.** `decision card build` returns `headline`, `loo_stable`, `pricing_mode`, `var95` (or Indeterminate
+**Agent view.** In `envelope.data` (numeric leaves as `Claim`s), `fforest decision card build` returns `headline`, `loo_stable`, `pricing_mode`, `var95` (or Indeterminate
 with its path), `voi[]` and `refusals[]`, with `next_actions` from the `buy_evidence` alternatives and any stale
-parents; `plan check` returns line-by-line economic conformance and names the failing tolerance. An agent may draft
+parents; `fforest plan check` returns line-by-line economic conformance and names the failing tolerance. An agent may draft
```

*(Note: When integrating `R3-19` alongside `R3-06` and `R3-11`, apply the combined `Agent view` text so `tail` (`R3-06`) and registered `next_actions` (`R3-11`) land together.)*

---

### R3-20 — Harden `D-12` boundary & multi-ledger reservation atomicity (`GATE-WOOD-04/05`, `registries/verbs.toml` allowlist)

**Rationale:**  
Three operational gaps remain around `D-12` and `GATE-WOOD-04/05`:
1. **Cross-ledger deadlock prevention (`§17.7`, `GATE-WOOD-04`):** A single dispatch intent commonly reserves **multiple** physical ledgers at once (e.g., `Crew A` + `Truck Fleet B` + `Mill Gate Slot C`). Without a canonical acquisition order (`CapacityLedgerId` lexicographic order) or single-batch multi-key CAS in `CELL-EFFECT` with bounded `R-20` lease TTL, two concurrent intents reserving `(Crew A, Gate C)` and `(Gate C, Crew A)` can deadlock or livelock under crash-replay (`GATE-WOOD-04`).
2. **Milestone verb allowlist (`§17.12`):** `fforest woodflow quote` and `fforest woodflow reserve` must be explicitly marked `M2+ (gated by GATE-WOOD-05; excluded from M0–M1 allowlist → FFOREST-REF-322)` to match `P4 §29.10 INV-SURF-8` and `GATE-SCOPE-01`.
3. **Compliance & wall checks inside `GATE-WOOD-05` (`§17.13`):** Admitting a Shadow/MVC-2 tenant feed into `QuoteBook` must also verify **zero `T4Banned` licence taint** (`P5B G-DATA-LIC`, `FFOREST-REF-251`), **non-null `as_of` / `valid.end` expiry timestamps**, and an **active tenant `G-MNPI` / `G-BASKET` wall** (`P4 §28.11`, `FFOREST-REF-301..303`) so private tenant quotes can never leak across tenants or contaminate the public lane.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -120,5 +120,6 @@
 - **Ledgers (after GATE-WOOD-05):** one capacity ledger per crew, truck, landing slot, gate window, quota and shift.
   Each commit is a §28 `Reservation` (a witnessed compare-and-swap in `fforest-effects`, one winner per unit of
-  capacity) keyed to that ledger, with typed release and settlement. Time buckets carry crew-hours, equipment,
+  capacity) keyed to that ledger, with typed release, settlement and §28.7 lease TTL (R-20). Multi-ledger reservations
+  (e.g., crew + truck + gate slot) commit as one atomic batch in canonical `CapacityLedgerId` order inside `CELL-EFFECT`,
+  preventing cross-ledger deadlocks. Time buckets carry crew-hours, equipment,
   productivity by slope and distance, truck duty, cycle and axle limits, landing slots, bridge and wet-road rights
   and mill receiving windows (B4:294–298).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -236,2 +236,2 @@
-| `fforest woodflow quote` | `--quote-book <digest> --window` (Shadow) | after GATE-WOOD-05 |
-| `fforest woodflow reserve` | `--offer --qty --key` (Shadow) | after GATE-WOOD-05 |
+| `fforest woodflow quote` | `--quote-book <digest> --window` (Shadow) | M2+ (after GATE-WOOD-05; excluded M0–M1 → REF-322) |
+| `fforest woodflow reserve` | `--offer --qty --key` (Shadow) | M2+ (after GATE-WOOD-05; excluded M0–M1 → REF-322) |
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -246,8 +246,10 @@
 - **GATE-WOOD-05 (no earlier than M2), executable-machinery admission (D-12).** Precondition for any quote,
   reservation or dispatch code path. A named Shadow/MVC-2 tenant feed is digested and carries non-null offer
-  expiry, mill daily slots and crew capacity on ≥ 24 dated windows, the GATE-WOOD-03 design. The recount of MVC-0/1
-  sources with those fields is recorded (currently 0, Appendix E). Fail: machinery stays unbuilt; fixed-price
-  checks and outlet shocks remain the only woodflow surface.
+  `as_of`/`valid.end` expiry, mill daily slots and crew capacity on ≥ 24 dated windows (the GATE-WOOD-03 design),
+  passes `G-DATA-LIC` (zero `T4Banned` taint, P5B REF-251) and binds an active `G-MNPI`/`G-BASKET` tenant wall
+  (§28.11, REF-301..303). The recount of MVC-0/1 sources with those fields is recorded (currently 0, Appendix E). Fail:
+  machinery stays unbuilt; fixed-price checks and outlet shocks remain the only woodflow surface.
 - **GATE-WOOD-04 (after GATE-WOOD-05), atomicity.** 3 intents on 2 ledgers whose sum exceeds one ledger, 6 arrival
-  orders × 4 crash points = 24 Shadow schedules. Pass 0 double bookings, 24/24 idempotent replays. GATE-EFFECT-01
-  and GATE-AUTH-02 (§28) extend it to Real effects and plan lines.
+  orders × 4 crash points = 24 Shadow schedules (including opposing two-ledger acquisition pairs `(L1,L2)` vs `(L2,L1)`
+  and crashed-preparer lease reclamation per R-20). Pass 0 double bookings, 0 deadlocks, 24/24 idempotent replays.
+  GATE-EFFECT-01 and GATE-AUTH-02 (§28) extend it to Real effects and plan lines.
```

---

### R3-21 — Break price↔radius circularity in Outlet Concentration HHI (`§19.3`, `§19.9`)

**Rationale:**  
`P3B §19.3` (`:569–570`) defines outlet concentration as *"a Herfindahl index of reachable economic capacity by product within each unit's radius"*. Both **reachability** (the `E230` max haul distance `R = (mill_price − stumpage − cut&load − margin) / freight`) and **economic capacity** (`contribution > 0` at product price) depend on **prices**. A basket with 3 reachable mills (`HHI ≈ 0.35`) at base prices can collapse to 1 buyer (`HHI = 1.00`) in a −20% downturn as marginal mills lose economic capacity and haul radii shrink — precisely when liquidity matters most — and in Layer-2 worlds computing HHI without pinning the evaluation price state is circular. Reporting a typed `BasketConcentration` evaluated at **both** `BaseFixedPrice` and `DownsideP10` (or per-draw `ScenarioIndex`) breaks the circularity and surfaces downturn monopsony risk immediately.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -569,2 +569,4 @@
-- **Outlet concentration:** a Herfindahl index of reachable economic capacity by product within each unit's radius,
-  reported on every FS-1 world so a one-buyer basket is visible before a policy leans on it.
+- **Outlet concentration:** a Herfindahl index (`BasketConcentration`) of reachable practical and economic capacity by
+  product within each unit's E230 haul radius, always evaluated at a declared price state (`BaseFixedPrice` AND
+  `DownsideP10`, or per `ScenarioIndex` draw) to break price↔radius circularity and expose baskets that look
+  competitive at base prices but collapse to a single buyer in a downturn.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -655,2 +655,5 @@
 pub struct MarketNode { id: MarketNodeId, kind: NodeKind /* mill, yard, export, demand */,
     capacity: Option<CapacityTriple>, outlets: Vec<ResidueOutletRef>, opened_at: ForestTime }
+pub struct BasketConcentration { unit: UnitId, product: ProductSpec, eval_state: EvalPriceState,
+    reachable_nodes: u16, hhi_practical: Ratio, hhi_economic: Ratio, single_buyer: bool }
+pub enum EvalPriceState { BaseFixedPrice, DownsideP10, ScenarioDraw(DrawId) }
```

---

### R3-22 — Close three domain-interface seams: `§22.5` parcel compatibility & `IncomeClass` on `CapitalProgram`, `ContractState`/`DegradeRule` schemas (`§17.9`), and delivered-only `KILL-WOOD-2` 10-K check (`§17.5`, `§17.13`)

**Rationale:**  
Three high-leverage domain seams connect `P3B` cleanly to `P3C` and `P5B`:
1. **`CapitalProgram` ↔ `P3C §22.5–22.6` rights-bundle compatibility & `IncomeClass`:** `P3C ADR-CARB-06` (`:305–307`) states *"§20's HBU economics share the matrix"* (`CompatibilityRow`, `FFOREST-REF-124`), yet `P3B §20.8` omits `parcel_scope`, `income_class: IncomeClass /* §22 Recurring | Optional | FiniteMonetization */`, and matrix validation on `CapitalCandidate`/`CapitalProgram`. Adding them makes `§22` exclusivity (`124`), `§20` `G-HBU-1` (`185`), and `§25` QoE class (2) (`FiniteMonetization` gains excluded from recurring cash) compose mechanically.
2. **Enumerated `ContractState` and `DegradeRule` (`§17.9`):** `§17.3` calls `SaleContract` *"a typed state machine"* and `§17.6` / `P3C ADR-RISK-10` depend on `DegradeRule` for landing/salvage value decay, yet neither type is defined in `§17.9` (and `SaleContract` lacks `obligations: Vec<ObligationRef>` and `world: WorldKind`). Defining both aligns `§17` with `§21` salvage deadlines and `§23` obligations.
3. **Delivered-only, mix-matched `KILL-WOOD-2` 10-K check (`§17.5`, `§17.13`):** `P3B:85–86` checks bottom-up Southern cut-and-haul priors against *"10-K Southern realizations minus TTPT stumpage"*. Public timberland REIT 10-Ks (`WY`, `RYN`) mix delivered-log and stumpage sales with varying product weights; subtracting East Texas `TTPT` stumpage from a blended stumpage+delivered average biases the check downward and can falsely fire `KILL-WOOD-2`. Restricting the check to **explicitly disclosed Southern delivered realizations** bridged to `TTPT` product weights via `§19.6 BasisBridge` and `P5B MVC-1`'s `REIT-MACRO-CHECK` (`T3` facts-only, anonymized analogs `E284`) fixes the accounting mismatch.

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -85,2 +85,4 @@
   with a ±25% `UuTerm::RefClass` band, checked top-down against 10-K Southern realizations minus TTPT stumpage
-  (B5:146; OPEN-WOOD-2).
+  using explicitly disclosed **delivered-only** Southern realizations bridged to TTPT product-mix weights via a
+  §19.6 `BasisBridge` (never subtracting stumpage from blended stumpage+delivered issuer averages; anchored to P5B
+  `MVC-1` `REIT-MACRO-CHECK`, anonymized analogs E284; B5:146; OPEN-WOOD-2).
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -169,2 +169,6 @@
     risk: RiskAssignment, price: PriceFormula, commitment: Option<QtyBand>, quotas: Vec<Quota>,
-    remedies: Vec<Remedy>, bond: Option<Money>, period: ForestSpan, state: ContractState, digest: Blake3 }
+    remedies: Vec<Remedy>, obligations: Vec<ObligationRef>, bond: Option<Money>, period: ForestSpan,
+    world: WorldKind, state: ContractState, digest: Blake3 }
+pub enum ContractState { Draft, Offered, Executed, ActiveCutting { extensions_used: u8 },
+    Suspended { reason: SuspendReason /* Weather | ReliefPending | ForceMajeure */ },
+    Measuring, Settled, Defaulted, Closed }
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -193,1 +193,3 @@
 pub struct GapReport { lot: LotId, bound: Qty, observed: Qty, separating: MeasurementKind }
+pub struct DegradeRule { id: RuleId, species: SpeciesId, stage: InventoryStage, season: SeasonMask,
+    decay_curve: DecaySpec /* value loss by elapsed days + downgrade deadline; §21 salvage */, evidence: EvidenceClass }
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -260,2 +260,3 @@
-- **KILL-WOOD-2 (M2).** Fires if the BT23 prior misses the top-down check by more than ±25%. Fallback: an elicited
-  prior with a wider band, labelled ASSUMED.
+- **KILL-WOOD-2 (M2).** Fires if the BT23 prior misses the delivered-only, product-mix-bridged 10-K top-down check
+  (§17.5; P5B `REIT-MACRO-CHECK`) by more than ±25%. Fallback: an elicited prior with a wider band, labelled ASSUMED.
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -872,4 +872,5 @@
 pub struct CapitalCandidate { id: CandidateId, kind: CandidateKind, stages: Vec<StageGate>,
-    entity: EntityId, cashflows: Vec<CashflowLine>, rights_retained: Vec<RightsBundleRef>,
-    obligations: Vec<ObligationRef>, kpis: Vec<KpiEffect>, reference_class: RefClassRef }
+    entity: EntityId, parcels: Vec<ParcelId>, income_class: IncomeClass /* §22 Recurring|Optional|FiniteMonetization */,
+    cashflows: Vec<CashflowLine>, rights_retained: Vec<RightsBundleRef /* §22.6 */>,
+    obligations: Vec<ObligationRef>, kpis: Vec<KpiEffect>, reference_class: RefClassRef }
```

```diff
--- a/planning/plan_parts/P3B.md
+++ b/planning/plan_parts/P3B.md
@@ -889,1 +889,2 @@
-- **INV-VAL-1** Continuation, terminal sale and HBU proceeds never overlap on the same acres and dates (G-HBU-1).
+- **INV-VAL-1** Continuation, terminal sale and HBU proceeds never overlap on the same acres and dates (G-HBU-1, REF-185),
+  and candidates on shared parcels obey §22.5's `CompatibilityRow` matrix (G-CARB-3, P3C REF-124).
```

---

## Consolidated Cross-Part Inconsistency & Re-Derived Claims Audit

### A. Cross-Part Inconsistencies Flagged

| Seam | `P3B.md` Location | Conflicting Part / Ruling | Resolution Change |
|---|---|---|---|
| Digest-chain direction | `§26:945`, `§26.3:982–989`, `§26.7:1057` | `P3A §16.4:1296` (`PlanCertificate.policy`), `P3B §26.4/26.8` → **BLAKE3 cycle** | **R3-01** |
| Real-world TTPT test | `§19.13:712–713` (permutation p-value + `"beats carry"`) | `P2 ADR-FCST-04` (`E087`, e-processes only), `P5B §33.9` (monitor-only, `10–11` periods) | **R3-02** |
| Refusal ownership & exits | `§17.11` (`161,164,165,166,162`), `§18.11` (`170,171,173`), `§26.10` (`196`) | `R1_rulings.md:38–43`, `P2` (`101,104,108,210,214`), `P4` (`313` exit 7, `324,327`), `P5B` (`259` exit 8) | **R3-03** |
| QoE gate & class map | `§26.6:1048–1050` (5 flags), `§26.12:1172–1174` (`5×4=20`) | `P3C §25.3/25.7` (`9 classes`, `GATE-ACCT-02`), `R1_rulings.md R2-01` | **R3-04** |
| Terminal mark & gate | `§20.3:791–792` (`SealedOptimal`, `GATE-MARK-01/02`) | `P4 §27.9/27.20` (`TabulatedContinuation`, `GATE-GYM-TV-01`), `R1_rulings.md R-03` | **R3-05** |
| Dispatch mandate & tail | `§17.7:128–129`, `§26.4:1016`, `§26.8:1086/1097` (`var95` only) | `P4 §28.5/28.16` (`D-13` `δ ≥ $1.50/t` or pooling), `P4 ADR-AUTH-03` (`VaR95 = $0` blindness), `INV-AUTH-5`, `OPEN-AUTH-1` | **R3-06** |
| Milestones `M6/M9–12/M24` | 12 lines (`§17.2, §19.1/2/8/12/13, §26.12, Reg`) | `PLAN_SPINE §S3:42` (`M0..M4`), `P4 §27.6:233` (Layer-2 at `M1`) | **R3-07** |
| Units / Money / Time | `§17.9, §18.9, §19.9, §20.8, §26.8` (ad-hoc types, 2-field `MoneyBasis`) | `P2 §8.4–8.5` (`MeasurandId`, `ExactQty`, 4-field `MoneyBasis`, `RateClaim`, `Interval<ForestTime>`), `R2-05` | **R3-08** |
| Persistence / Determinism | `§18.9:446` (`CapacityTriple.economic: RateFn`) | `P2 ADR-LEDGER-03` (hand-written binary formats), `INV-DET-1` | **R3-09** |
| Crate DAG / Unlock | `§17.9:189,191` (`fforest-field::ScaleTicket` in M0–M1 `fforest-market`) | `PLAN_SPINE §S9:143,150` (`fforest-field` unlocks at M2) | **R3-10** |
| Refusal schema & verbs | `§17.11, §18.11, §19.11, §20.10, §26.10`, `§17.9:197`, `§20.8:884` | `R1_rulings.md R-06`, `R2-03`, `P4 §29.7`, `GATE-ENV-01` (ghost verb `buy_evidence --kind`) | **R3-11** |
| Data licence tiers & refs | `§19.4:579–585` (`"public"`), `§20.9:892` (`§11's`), `§17.9:167` (`§23`), `§19.13:732` (`KILL-FF-DATA`) | `P5B §33.4/33.10/App. E–F` (`T1/T2/T3`, `FMT-NOTICE-1`, `7 U.S.C. § 2276`, `KILL-DATA-01`), `P3C §21.7 REF-123`, `§22.5` | **R3-12** |
| KA-1a vs KA-1b thin | `§20.1:764/770`, `§20.3:789/798`, `§20.12:920` | `P3A §15.3 ADR-REG-06`, `R1_rulings.md R-18` | **R3-13** |
| Envelope layout & copy | `§17.9:195` (*"envelope adds..."*), `§20.8:883–886` | `P4 §29.6` (`FMT-ENV-1` `data` scoping), `P2 §11.5` (`INV-ENV-2`, `OPEN-ENV-1`, `G-NOCLAIM-1`) | **R3-19** |
| `PlanOfRecord` & leases | `§26.5:1027` vs `§26.8:1102–1106` | `P4 §28.7` (`R-20` leases, `§23 ReliefPending` send recheck), `P2 INV-LEDGER-1` (`supersedes`) | **R3-15** |
| Rights compatibility | `§20.8–20.9` (`G-HBU-1` only) | `P3C §22.3 ADR-CARB-06`, `§22.5–22.6` (`CompatibilityRow`, `IncomeClass`, `REF-124`) | **R3-22** |

### B. Re-Derived Numerical Claims & Disputes Verified by Script

Every numerical claim in `P3B.md` was independently re-derived in Python (`fractions.Fraction` and exact binomial combinatorics):

- **Verified correct (kept unchanged):**
  - Cost-plus 10% fee on `$2.425m` = `$242,500`, cutting hybrid uplift `$277,500 → $35,000` (`§17.3:62–63`).
  - Truck Fermi: `floor(540 / 150) = 3` trips × `5` trucks × `25 t` = `375 t/day` × `40 d` = `15,000 t` (`§17.6:101–102`).
  - `KILL-WOOD-1`: `$1/t × 422,000 t / 100,000 ac = $4.22/ac/yr` (`§17.13:258`).
  - `GATE-WOOD-01` CP95 at `0/36`: `1 − 0.05^(1/36) = 7.98%` (`§17.13:242`).
  - Mill fixtures (`§18.1, §18.5`): sawmill `200 MMBF / 180 BF/t = 1,111,111 t`; `+10 BF/t` × `$500/MBF` = `+$5.556m` (`≈ +$5.6m`); OSB `650k × 0.90 × $280 = $163.8m`, `585k × 1.3 = 760,500 t`; pulp `($750 − $560) × 600k = $114m`, `4.5 × 600k = 2.7m t`; lumber `−$100/MBF` → `−$20m` (`$12m → −$8m`); logs `+$10/t` → `−$11.11m`.
  - Market non-identification (`§19.3:571–574`): both clear at `(100, 20)`; after `−4` demand shift, `S1` clears at `(86.667, 18.667)` and `S2` at `(80.952, 19.810)`, gap `$1.1429/t`.
  - BCTS sales/yr (`§19.1:545`): `13M / 29,218 = 445` to `13M / 7,978 = 1,630`.
  - FS-1 quote horizon PV share (`§26.1:959`): `$6.603m / $73.048m = 9.04%`; NPV at `$200m` = `−$126.952m` and `−$122.665m` (`§20.1:766`).
  - Regret decoy & EV rule (`§26.1:960–961`): `70 − 25p > 55 − 3p ⇔ p < 15/22`; adding decoy `(20, 100)` flips minimax regret from `reserve` (`7` vs `15`) to `all_weather` (`48` vs `50` vs `55`).
- **Disputed / Corrected with exact derivations:**
  - **TTPT cadence & `n_eff` (`R3-02`):** `12 × 3 = 36` slots contradicts `10–11` strict 24-mo periods (`27–88 d` lag); `m = 3` gives `n_eff = 11.5–33` (`ρ ∈ [0, 0.8]`), whereas `12–50` requires `m = 5 [U]` (`11.9–50.0`).
  - **`GATE-DEC-04` (`R3-04`):** `5 × 4 = 20` at `20/20` gives per-flag `CP95 = 52.71%` and fails a `p = 0.95` detector `64.15%` of the time (`P = 0.3585`).
  - **`GATE-VAL-01` exact rationals (`R3-13`):** Exact `KA-1a` LEV is `$333.5336...` (`$333.53`) without carry and `−$366.4664...` (`−$366.47`) with carry — NOT exact rational `333.5 / −366.5` (which are off by `3.4¢`); `KA-1b` adds `+$103.3187.../ac` (`$436.85` / `−$263.15`); age-29 flip is `$2,274.18` (KA-1a) vs `$2,279.34` (KA-1b).
  - **`GATE-DEC-01` (`R3-14`):** `12` configs (`≤ 1/12`) gives `P(pass | p_inst = 0.95) = 0.3182`, `P(pass | p_cfg = 0.95) = 0.8816`, and `P(pass | p_cfg = 0.80) = 0.2749`. Resized `36` configs (`≤ 4/36`) gives `P(0.95) = 0.9676 ≥ 0.95` and `P(0.75) = 0.0342 ≤ 0.05`.
  - **`GATE-WOOD-03` & `GATE-MILL-02` (`R3-14`):** `GATE-WOOD-03 (≤ 2/24)` has `P(0.95) = 0.884`, `P(0.80) = 0.115`, `P(0.75) = 0.040`; `GATE-MILL-02 (≤ 2/20)` has `P(0.95) = 0.925`, `P(0.80) = 0.206`, `P(0.75) = 0.091`, `P(0.70) = 0.036`.
  - **`GATE-MKT-03` (`R3-17`):** Existential sign match across 5 releases (`±2`) gives `1 − 0.5^5 = 96.88%` false pass under a random walk, and passes vacuously at `k = 0`.
  - **`INV-VAL-5` (`R3-18`):** At `B = 200`, `SE(0.80) = 0.0283` (`20.20%` false-fragile rate at `f = 0.82`); at `B = 1,000`, `SE(0.80) = 0.0126` (`4.72%` at `f = 0.82`, `93.29%` detection at `f = 0.78`).
  - **AD/CVD Resolute sum (`R3-12`):** `25.55%` at `P3B:628` is correct (`12.42% + 13.13%`, `E290–E292`), but `P3B:549` omitted `Resolute 13.13%` from the AD rates.
