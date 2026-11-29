# R3 P3B integration (§17–§20, §26)

Input: `reviews/R3_cc_P3B.md` (23 changes, +24.5 KB proposed), the P3B rows of `VALIDATION_PROBE_R2.md`, and the
P3B items in `R3_CROSS_PART.md` (from P3C, Part V, P2 and the P4 integrator). P5B's §33.8 DTOs had landed by the
time of the final check, and P3B uses them as they stand.

**Numbers.** Every number this round adds or corrects is re-derived in `planning/repro/p3b_r3_arith.py`
(`python3 -I`, stdlib, exact Fractions; 117/117 PASS, exit 0, else 8). The reviewer's own script also passes
(96/96). The plan preamble cites the new script.

**Checks.**
- `gen_registers.py`: problems=0 (1,213 ids).
- `assemble_plan.py --check`: problems=0.
- `check_xrefs.py` on `$BUILD_SSD/tmp/r3p3bi/plan.md`: total 0, including the §33.8 citations.
- Every P3B line is at most 118 columns.
- The plan-wide prose size warning is 1,027,541 B against the 1,000,000 B soft cap. That total covers all parts, and P3B's share is the body growth reported below.

## 1. Dispositions

| # | Change | Disposition | Reason / modification |
|---|---|---|---|
| C1 | MarketNode from S0 DTOs; CapacityTriple to K | Agree wholeheartedly | Aligned to P5B §33.8 as landed: `residue_outlets`, `capacity_class`, `Option` `opened_at`. `NodeKind::Mill(ProductClass)` follows the lead's §6 ruling, and §33.8's `MillProduct` maps onto it. `CapacityTriple` is `ExactQty` + `per` (`Rate` was undefined). The M0 capacity is §33.8's receipt proxy, copied unchanged and never rescaled to throughput; `economic` arrives only with an M2 T-Card. Nodes have no slot or price fields (D-12). `ProductSpec` defined. |
| C2 | CapitalProgram computable | Somewhat | Accepted: `FinancingBase`, financing candidates, loss Ū₀ − U, KPIs only as constraints, the liquidity-floor vs covenant split, shadow prices as `DiscreteIncremental`. Corrected the search bound to clamped `value_ub` + `max_gain` terms, a budget-shortfall prune against `funds_ub`, feasibility tested on complete bundles only (a later hedge or financing can restore it), and a rule that voids the certificate. **Rejected FFOREST-REF-157.** 157 sits in P3A's 140–159 range, P3B's 160–199 is full, and an infeasible program is a finding the owner must see, not a malformed request; a refusal would also hide a status-quo breach. Instead: `ProgramResult.status = Infeasible` plus a `Blocked` card naming each breach, its first date and its share, for do-nothing and the least-breach bundle. The 191 text now also covers a covenant with no tranche. Replaced the shadow KA ($100.0m → $100.6m could not be reproduced from stated inputs) with a three-candidate KA that shows a bundle switch: $5m → {b,c} 6.3, $6m → {a,c} 7.4, so 1.1 per $ against the LP dual 1.25. Added `RatePathId` (P4 cites §20.4). |
| C3 | ResponseModel; clearing algorithms | Agree wholeheartedly | Midpoints round half to even. `OwnImpact { eta, baseline_flow, basket_volume }` matches P4's citation. The duplicate `weighting` field on `MarketObservation` was removed (`ReportingSupport` carries it). KAT 90/30, band [21.9, 22.1], bypass zero flow, all re-derived. |
| C4 | Road appraisal | Agree wholeheartedly | Added the ±25% sensitivity: net −$735.74 at +25% cost, so the t=10 case is flagged band-sensitive. `RoadCostCard`, `RoadAppraisal`, OPEN-WOOD-6 and 163-before-`ready_at` are in. |
| C5 | Reconciliation bound, escrow, separating measurement | Agree wholeheartedly | The linear hop bound cites P2 §7.4's conflict law (P2 C12 routing). The 166 `fix_cmd` is `fforest decision voi --card <c> --measurement <m>` (no loop; null + `requires_input` per §17.11 when no card exists). `Dispute`/`Resolve` custody events added; KA 34.4 / −90 / 55.6 t / $528.20 / 945 t re-derived. |
| C6 | ADR-MKT sweep | Somewhat | Substance kept, including MKT-05's fitted-parameter rejection (probe). Written as two-to-three-sentence Whys to save about 1.6 KB. |
| C7 | ADR-VAL sweep | Somewhat | Substance kept, including VAL-02's $700 magnitude and its global-default rejection (probe). Tightened the same way. |
| C8 | Headline rule, loss, dominance | Agree wholeheartedly | Compacted. KA re-derived: A 5.75/1.5, B 5.0/2.5, C 5.25/0.5; limit 1.0 picks C and 2.0 picks A; B is never picked. |
| C9 | Typed mandate objectives, IPS fields | Agree wholeheartedly | The REIT `DistCash` is §25 ADR-ACCT-08's distributable cash. FFO and AFFO are `KpiDef`s on a pinned `rules_version` [verify per filer] and never enter U (P3C item). The `IpsCard` rename is left to the lead. |
| C10 | CP 23.6% | Agree wholeheartedly | 4/36 → 0.2364764 → 23.6% (ordinary rounding; 0/20 → 13.9% shows the convention). The integrator's script is `p3b_r3_arith.py`. |
| C11 | Timing-kernel grid and enclosure | Agree wholeheartedly | Compacted. |
| C12 | Company score; KPI types | Agree wholeheartedly | `KpiDef` gains `rules_version` (for FFO/AFFO). The `registries/kpis.toml` path was dropped because it is not in App. H.1 (lead item). The score KA is −$203.05 under reversion and 0 under the martingale. |
| C13 | Bid ceiling, ask floor, HBU timing | Agree wholeheartedly | Compacted; $9.05m re-derived. Dispositions also carry a §17.3 `SaleRoute`. |
| C14 | Mill fixtures | Agree wholeheartedly | The 16-cell table's one home is §18.5, where it replaces the sawmill-only leverage table; GATE-MILL-01 cites it. Recovery moved into the §18.3 binding-stage KA (5,000 MBF, $2.5m). Option KA 44.40/47.94/5.00 with the exact flip −859/176. All re-derived. |
| C15 | ADR-WOOD sweep | Somewhat | Substance kept and tightened. |
| C16 | ADR-DEC sweep | Somewhat | Substance kept and tightened. |
| C17 | ADR-MILL sweep | Somewhat | Substance kept and tightened. |
| C18 | Quota bisection + Lagrangian bound | Agree wholeheartedly | λ = 6, L = U = $52 re-derived exactly. |
| C19 | GATE-MKT-03 exclusion rule | Somewhat | Accepted that the rule must be stated. **Rejected its parameters** (λ 1.8, m₀ ½, per-family E ≥ 20): they have no multiplicity control across the K families (wrong exclusions up to K × 5%), and R3_CROSS_PART routes BD-200/206 to P2 C10's §10.3 rule (one home). §19.13 now cites §10.3 ADR-FCST-06: a one-sided bet at m = ½, Indeterminate slots count as factor 1, exclusion at e ≥ K/0.05 (K = 5: 100, which needs ≥ 13 informative mismatches; re-derived). The honest consequence is that a few M1 events cannot exclude a family. |
| C20 | Cash per state | Agree wholeheartedly | The Form table (risk, levers) stays and the cash-per-state table is added. Each entry emits a `RecognitionEvent` with its `SaleRoute` (P3C item). |
| C21 | CompSet, matching, mark | Agree wholeheartedly | Compacted. |
| C22 | Machine rate | Agree wholeheartedly | $6.50/t re-derived. |
| C23 | One home: QoE table, GATE-DEC-04 counts, slate rule | Agree wholeheartedly | G-QOE-1 is the plan's one QoE lint (P3C item), and an `Indeterminate` check is reported, never flagged. GATE-DEC-04 points to GATE-ACCT-02, which holds the counts. |

**Probe rows.**
- BD-105: C1, on the landed §33.8 DTOs.
- BD-212: C4 + C5.
- BD-522: C2 as modified.
- BD-200: C3 + the §10.3 exclusion.
- ADR-MKT-05: C6.
- ADR-VAL-02: C7.

**Cross-part items applied.**
- **P3C.**
  - `RecognitionEvent` + `SaleRoute` (§17.3, §17.9).
  - Dated `Dispose(LotId, DisposalKind, ForestTime, EvidenceRef)` and INV-WOOD-4.
  - The `PriceAllocation` capitalization split. Its base is price + capitalized costs; merchantable → depletion basis, pre-merchantable → `immature_basis`. It conserves exactly (KA $9.15m → 2,745,000 / 4,117,500 / 1,830,000 / 457,500).
  - The FFO/AFFO basis.
  - §26.9 as the one QoE lint.
- **Part V.**
  - The §19.3 projection reads only the promoted FMT-MILLU-1 digest.
  - `haul_cell` runs through §17.6, §19.3 and §19.9.
  - The M0 vs M2 capacity semantics in §18.1.
  - Slot and price stay with §17.7/D-12.
- **P4.**
  - 178's fix is `requires_input` Role `qual:admin` on the task (§27.10 refuses at freeze).
  - `QtyBand` is defined (§17.9).
  - `ResponseModel::OwnImpact` and `RatePathId` are landed.
- **P2.**
  - The hop bound cites §7.4.
  - GATE-MKT-03 cites §10.3.

## 2. Bytes against budget

| Measure | Baseline | Now | Delta |
|---|---|---|---|
| P3B.md total | 115,238 | 138,346 | +23,108 |
| Body (extract-equivalent, before PART-REGISTERS) | 101,285 | 123,879 | **+22,594** |
| PART-REGISTERS | 13,953 | 14,467 | +514 |

The budget is an aim of +9 KB and a ceiling of +15 KB. **The body is over the ceiling by about 7.6 KB**, and the
lead should rule on it. The items that need the space, none of which can be dropped under R3_RULES §1:

- **39 ADR *Why* rewrites: +6.5 KB.** This is already about 1.6 KB under the review's text: two to three sentences each, with every rejection reasoned.
- **Types: +7.9 KB.** These are the previously undefined or new types:
  - `MarketNode`, `NodeKind`, `CapacityTriple`, `ProductSpec`;
  - `ResponseModel`, `ClearResult`, `ReportingSupport`;
  - `FinancingBase`, `CovenantTest`, `KpiConstraint`, `Interaction`, `ProgramResult`, `RatePathId`;
  - the `MandateObjective` terms and their six policy types;
  - `EconomicReturn` and the KPI types;
  - `HopObservation`, `RecognitionEvent`, the road types, `MachineRate`, `PriceAllocation`, `DealLimits`, `CompSet`, `GridSpec`, `QtyBand`.
- **Algorithms and KAs in prose: about +8 KB.** By section:
  - CapitalProgram: §20.4 +1.8;
  - deals and allocation: §20.5 +1.1;
  - projection, HHI and clearing: §19.3 +1.1;
  - cash table: §17.3 +0.8;
  - grid and comps: §20.3 +0.7;
  - reconciliation: §17.7 +0.7;
  - roads and machine rate: §17.5 +0.6;
  - card rule: §26.4 +0.6;
  - mandate and score: §26.6 +0.6;
  - mill KAs: §18 +1.0.

These are offset by cuts of about 2.3 KB, none of which removes a Why, algorithm, type or outcome:
- C23's QoE table and GATE-DEC-04 counts;
- the restated x.1 rows (decoupling, report IRR, quote horizon, regret decoy, terminal share, FS-1 LEV pointer, capacity, thresholds, run/idle/close, recovery, carry, robust headroom, three §17.1 rows);
- the D-12 restatement in §17.7;
- agent-view restatements of the §x.15 non-claims;
- the §18 intro.

## 3. Coverage

ADRs checked 39/39. All have a two-to-three-sentence *Why* and reasoned rejections.

Beads checked 72/72, using the review's scope. 29 fail; for those, see §5. 43 pass. Two new beads are proposed: NB-1 and NB-2.

## 4. Items for other parts

| To | Item |
|---|---|
| Lead | 1. P3B's 160–199 is full; no code was added. 157 is in P3A's 140–159 range, so it was not used, and an infeasible program is `Infeasible` + `Blocked` (§20.4). If the lead wants a refusal anyway, it must allocate a code in P3B's range. 2. Allocate NB-1 and NB-2 ids. 3. Optional: rename `MandateCard` to `IpsCard`. 4. App. H.1: add `registries/kpis.toml` (`KpiDef` rows) if KPIs get a registry; P3B cites no path. 5. Settle `MillProduct` vs `ProductClass` (§6); P3B uses `NodeKind::Mill(ProductClass)`. 6. Rule on P3B's +7.6 KB overage (§2). |
| P2 | 1. Define `ProductClass` (P3B `ProductSpec.class`, `NodeKind`). 2. Land C10's §10.3 exclusion test with the parameters P3B §19.13 now cites (m = ½, e ≥ K/0.05, K = 5: 100). 3. Land C12's §7.4 conflict law, which §17.7 cites. 4. In `measurements.toml`, add rows with `confounds_with` for: check cruise, taper audit, head calibration, deck sample, moisture and SG sample, load trace, scale certificate, conversion-card audit. |
| P3A | §13.4: enumerate the `RoadClass` variants that `--upgrade-class <a>:<b>` and `RoadCostCard` use. `MarketAttach` binds within the node's `haul_cell`. |
| P4 | 1. §27.12: print KA-12's inputs (BD-198, BD-236). 2. `MarketCondition::OwnImpact` already matches §19.9. 3. `Mandate.tail_ceiling` ≤ IPS already holds. No other change. |
| P5A | §30.6 FF-NX-00: list `fforest-market::market` (M2 `MinCostWelfare`) as an fnx consumer beside `woodflow`. |
| P5B | §33.8 matches P3B. Note that `MarketEvent` has no Resume variant: Resume ends a `Curtailment`. `AnalogMillEvent.evidence` stays in the digest's provenance. |
| P3C | §25 maps `SaleRoute` → `DisposalDate`/`CutTaxEvent`, and maps `PriceAllocation` → `DepletionAccount.basis`/`immature_basis`. The existing "P3B's G-QOE-1 runs all nine" and GATE-ACCT-02 count ownership are consistent. |

## 5. Bead items for the R3 refresh

Unless a bead says otherwise, apply the review's §3.2 text. Corrections to it:

- **BD-105:** "`AnalogMillUniverse` holds only §33.8 S0 rows; `MarketNode::from` copies `haul_cell`, `residue_outlets`, `capacity_class`, receipt-proxy capacity unchanged and `opened_at` None; `cargo xtask scope`: no fforest-market import in fforest-core."
- **BD-128:** field set identical to §13.4 `RouteClaim`; §17.6 binds through `MarketAttach` in `haul_cell`.
- **BD-191:** "each party's cash per state matches §17.3's table; each entry emits a `RecognitionEvent`".
- **BD-192:** "§17.4 bisection sets quota prices (KA: λ = 6, L = U = $52)".
- **BD-195:** "`machine_rate_ka` gives $6.50/t (§17.5)".
- **BD-196:** "§19.9 fields incl. `ProductSpec`, `ReportingSupport`; `MarketNode` with `haul_cell`, `Option` `opened_at`".
- **BD-199:** "reachable practical capacity (`capacity_basis: practical`): 10,000 / 5,000 / 10,000 on §33.8 `mill_universe_2county`".
- **BD-200:** the review's done_when, with "Only the §10.3 test cited by §19.13 removes a member."
- **BD-205:** add "and NB-2's §20.3 timing record".
- **BD-206:** "only the §10.3 ADR-FCST-06 test cited by §19.13 excludes (m = ½, e ≥ K/0.05; K = 5: 100); fewer than 13 informative mismatches never exclude". This replaces the review's λ 1.8 / E ≥ 20 text.
- **BD-212:** the review's done_when, with the 166 remedy `decision voi --card --measurement`.
- **BD-213:** `comp_mark_median_of_five`.
- **BD-220:** `headline_rule_ka` (C at 1.0, A at 2.0; A FSD- and C SSD-dominate B).
- **BD-223:** `abs(net) < 2.576·SE` at n = 4,096.
- **BD-225:** 23.7% → **23.6%**.
- **BD-236:** cite `ResponseModel::OwnImpact { eta, baseline_flow, basket_volume }`.
- **BD-370:** "fforest-market::market's `CapacityTriple` (`ExactQty`, `per`), `economic` set by M2 T-Cards".
- **BD-371:** binding-stage KA: 5,000 MBF ($2.5m) credited, more refuses 174.
- **BD-372:** option KA $44.40m / $47.94m / $5.00m, flip −859/176.
- **BD-373 and BD-376:** "residual ≤ summed 95% half-widths (INV-MILL-1), 0 on Sim fixtures".
- **BD-375:** "reproduce **§18.5's** 16-cell table" (not §18.13).
- **BD-471:** "(P2 FFOREST-REF-210, edge `domain.slope`)".
- **BD-518:** each lint flag maps to one of §25.3's nine classes, and all nine run first (G-QOE-1).
- **BD-519:** `FinancingBase`, `KpiConstraint`, `ProgramResult` (with `status`) goldens round trip.
- **BD-520:** `bid_ceiling_ka` $9.05m; under 5 matched deals refuses 187.
- **BD-521:** `PriceAllocation` KA conserves $9,150,000 exactly.
- **BD-522**, rewritten for the modified C2 (739 chars):

  > §20.4, §20.9: `fforest value capital program check --program P --bootstrap 1000` returns a ProgramResult and strategic card under the mandate objective, liquidity floor, covenant tests and joint-draw CVaR on loss against the do-nothing mean. With no complete bundle meeting floor, covenants and CVaR, status is Infeasible and the card Blocked, naming each breach, first breach date and share for do-nothing and the least-breach bundle; a do-nothing breach is reported even when another bundle is feasible. §20.4's shadow KA gives DiscreteIncremental 1.1 per $ (LP dual 1.25 labelled). 799/1,000 fragile, 800/1,000 stable, with MC SE. A covenant without a tranche refuses 191; marginal CVaR, an option plug and a missing objective return 123, 189, 199.

- **BD-524:** the REIT card uses `ReitDistNavPerShare` with all terms set and `DistCash` from §25 ADR-ACCT-08.

**New beads.**
- **NB-1** (WP-06, M2, depends on BD-200, BD-210 and the fnx admission): §19.3 `MinCostWelfare`. Use the review's done_when unchanged: 90/30, band [21.9, 22.1], bypass zero flow, i64 replay on two targets, fnx imported only by `fforest-market::market`.
- **NB-2** (WP-06, M1, depends on BD-198 and BD-202; BD-205 then depends on NB-2): the §20.3 `ReservationSchedule` kernel with `GridSpec` enclosure. Use the review's done_when unchanged.
