# R3 integration: P3A (Part III heading, §13–§16)

Integrator: cc. Review integrated: `R3_cc_P3A.md` (C01–C22). Target: `planning/plan_parts/P3A.md`. Inputs: PLAN_SPINE
(P3A owns FFOREST-REF-130…156 and 700…715), R2_RULES §1–§3, R3_RULES (including §6's type-name rulings, as amended
on disk during this integration), R3_CROSS_PART (P3A rows), VALIDATION_PROBE_R2 (no P3A bead was probed, so it has no
P3A rows), and the live P2, P3B and P3C parts, which were read and not edited.

**Method.** The review's 136 hunks target `R3_inputs/R3_P3A.md`. All 136 matched `P3A.md` uniquely by text, and
were applied in order. Integrator edits were then applied as exact, asserted-unique replacements. Every number a
change adds was re-derived before acceptance in `planning/repro/p3a_r3_integration.py` (`python3 -I`, standard
library, money in exact `Fraction`s). That script has 12 sections, runs in about 10 s, and reports 47 checks, 0
fails. The plan cites it at §13.1 (§7), §14.7 (§3, §6), §14.8 (§1), §15.3 (§5), §15.7 (§6) and §15.8 (§5). The
reviewer's scratch scripts (`r3p3a_*.py`) are no longer cited.

## 1. Verdicts

| ID | Verdict | Reason and re-derivation (script section) |
|---|---|---|
| C01 | Agree wholeheartedly | §3 reproduces the defect. At a 25% prior SD, the 64-draw ESS < 8 rule flags 8.3% of draws at a 10% cruise SE and 20.6% at 5%, so ordinary cruises become `Indeterminate`. On 1,024 particles with ESS < 32 the flags fall to 1.5% and 3.4%, and EVSI stays within 2.576·SE of the continuous value. **Added:** the jitter index ⌊i/W⌋ mod R_v. **Added:** the cost of V, 6 × 1,024 particles = 29.5 core-s per stand (§6). **Added:** VOI-01 (6) now names its fixture: a two-action card kinked at the prior mean, prior SD 25%, 5% cruise SE. |
| C02 | Agree wholeheartedly | §5 gives an in-sample winner advantage of +$17.28/ac against a holdout of +$0.06 ± 0.45, with near ties kept in 186/200 replicates. On 1,000 independent seeds: +17.31, 0.33 ± 0.20 (within 2.576 SE of 0) and 947/1000. 139 is free plan-wide. **Correction:** the review costs a 4,096-spec grammar at 158 core-s, re-running every draw each round. With draws reused it is 98,816 spec-draws, or 118.6 core-s (§6). That figure is now in the verb bullet. |
| C03 | Agree, modified | Breaking the cycle is right. `ScheduleTier` is `{ QuoteHorizon { until }, Strategic }`, mirroring §26's `CardTier`; the review's `Operational \| Strategic` comment did not. |
| C04 | Agree, modified | §9 reproduces the counterexample: per-unit minimax regret picks (Z, Z), with max regret 8, while the joint optimum (X, Y) has 6. **Not adopted:** homing G-SEP-1 in §16.5, because P3B §17.10 defines and registers it. **Instead:** INV-SCHED-7 states the schedule-side condition (every-draw receipt, separable objective or dominance, no `VoidCondition`) and cites G-SEP-1. |
| C05 | Agree somewhat | **Verified (§10).** The tile-Lagrangian bound holds on a 3×3 instance for λ ∈ {0, 5, 8.5, 20}, with U − optimum = 5. Minimal connected-cover cuts match max-opening legality on all 256 plans. **Wrong:** "hold breaks no legal row, so this ends, and L with U gives a verified gap". The loop does terminate, but moving toward hold can break a ≥ row (an even-flow floor or a cash target). **Now stated:** columns are ordered with hold last, termination is bounded by Σ columns, a remaining ≥-row breach returns 148 naming the row (never a gap), and ≥ rows are negated before λ ≥ 0. |
| C06 | Agree, extended | §8 checks TPA_UNADJ 6.018 and 74.965, and that the cloglog offset ln(REMPER) equals ADR-GROW-07's compounding. **Added:** the post-stratified variance V(Ŷ) = (A²/n)[Σ W_h n_h v_h + Σ (1 − W_h)(n_h/n) v_h], tagged [U]. **Added:** HOLDOUT-01 pairs never enter a training corpus. That is a fourth planted case in FIAEST-01, so its tally is now 4/4. |
| C07 | Agree wholeheartedly | §1 at d = 0.10: W_request crosses the 27.12 core-h cap at 220.7 ns (234.8 ns at d = 0.05), and is 33.5 core-h at 300 ns and 17.4 at 100 ns. The retired 27.1 core-h at 300 ns omitted (1 + d) and M × t_table. §2 confirms 11,352 world-arms, 13.56 core-h and 434 core-h (32× physics). |
| C08 | Agree, modified | The box is `GrowthValidity`, per ruling §6. P3A claims only `RealizationSetId`, `EvidenceCutId` and `SpecHash` as core ids; P2 §8.4 already hosts `PolicyDigest`. |
| C09–C13 | Agree wholeheartedly | Observed triggers read simulated observations (INV-REG-8; ADR-REG-01 cites it). Sustained-yield bisection leaves a 2⁻²⁰·hi bracket (§11). NVEL is gated on OPEN-GROW-13 (BD-106's carve-out). Likelihoods and the stated growth forms close bead gaps. |
| C14 | Agree somewhat | The nonanticipativity algorithm is accepted. Homing G-SEP-1 is not: see C04. |
| C15 | Agree somewhat | **Rejected: `LandUnitRef`.** Ruling §6 makes `UnitRef` §13's name. **Rejected: `HarvestUnitId`.** P2 §8.4 now lists P3A's `UnitId` in `fforest-core::ids`, P3B and P3C use `UnitId`, and `MeasUnit` already resolves the collision. **Renamed: `CellRef` → `CellId`** (ruling). It is one cell of the CRS's fixed grid, so P3B and P5B `haul_cell` mean the same cell on any Landbase. **`Known<T>` is cited as P2's**, which now defines it with `UnknownWhy`. **`RoadClass`** is `{ Paved, AllWeather, DryWeather, Native, Closed }`, from P3B's proposal; the review's `Spur` and `OffPropertyPublic` mix function and ownership into a surface class. **Accepted:** `SourceInput`, `AmendOp` (reflowed), `LandbaseView`, convergence and tolerances. |
| C16 | Agree wholeheartedly | §16 type closure. |
| C17 | Agree, modified | `ProductVec` is indexed by P2's `ProductClass` enum (§8.4), not a P3A registry list. |
| C18 | Agree wholeheartedly | §7: 38 B rows padded to 40, 21.6 MB at FS-1 at 1.2 atoms per cell, 2³² cm² = 106.13 ac, a tile is 9.44 × 10¹² cm² (so sums are u64). |
| C19 | Agree wholeheartedly | Horn slope and aspect, Dijkstra routes, default unit formation. |
| C20 | Agree, extended | After the review's sweep, 29 of 32 *Why*s were one semicolon-joined sentence, and seven were under 18 words. All 32 are now 2–4 sentences of reasons. Two rejections (ADR-LB-01, ADR-SCHED-04) gained their one-line reason. ADR-REG-04's contradictory "default to Elicited bands" is fixed to the Assumed default. |
| C21 | Agree wholeheartedly | §16.10 keeps a short "no joint optimality where INV-SCHED-7 voids separability" line. Further offsets: `OPEN-GROW-14` and `BET-GROW-2` body lines, retired-gate and "(was …)" history, AUD history, and three duplicate refusal-format notes. |
| C22 | Agree wholeheartedly | All 33 ADJ tags are gone: 24 by C22's hunks, the rest inside lines other hunks rewrote, plus the GATE-GROW-FAMILY-01 register row. |

**Cross-part items applied in P3A.**
- `RollForward` is `ExactQty`. Harvest is the realized cut only: §24's `DepletionEpoch` quantities dated in the
  period (ADR-GROW-08).
- INV-LB-8: a Transferred Landbase supports rehearsal and never area certification.
- `MarketAttach.at` lies in the node's `haul_cell`.
- `RoadClass` variants are enumerated.
- ECOMAP07 version and OPEN-LB-6 crosswalk, and ORACLE-01 as §14's independent parity gate, are affirmed with no
  change.
- R3_CROSS_PART item 9's "27.1 core-h stands" is superseded by C07.

**Formatting.** The 19 tables wider than 118 columns became definition bullets, with cell text kept and verbs as
bold-command bullets. Two lost table headers were restored as intro lines. All 1,763 lines are now at most 118
columns, and the preface reads R3.

## 2. Bytes against budget

Body bytes are measured as the assembler counts them (no preface, no PART-REGISTERS). The snapshot had 136,656 B;
the integrated part has 153,270 B.

| Step | Net B |
|---|---|
| Review hunks C01–C22 | +13,741 |
| Integrator edits: rulings, cross-part items, corrections (C05 ≥ row, C06 variance and holdout, `ScheduleTier`, cost lines) | +1,530 |
| Table → bullets and reflow to 118 columns | −82 |
| Offsets (history, duplicate intros, compactions) net of restored headers, the VOI loop detail and the §16.10 line | −202 |
| ADR *Why* sweep (32/32 at 2–4 sentences) | +1,627 |
| **Net** | **+16,614** |

The budget is about +13.7 KB (+12 KB plus C02, R3_RULES §6), so P3A is **about 2.9 KB over**. The overage is the
*Why* sweep (+1.6 KB), which R3_RULES §1 ranks above size and forbids cutting, plus the correctness and cross-part
items above (+1.5 KB). If R4 needs bytes, the softest candidates are the two cost lines (VOI matrix and grammar,
about 330 B).

Plan-wide prose is 1,052,901 B, against the 1,000,000 B soft cap: concurrent integrations, for the lead.

## 3. Checks

- `gen_registers.py planning/plan_parts --out /dev/null`: problems=0.
- `assemble_plan.py --check`: problems=0.
- `check_xrefs.py --plan $BUILD_SSD/tmp/r3p3ai/plan.md`: 0 problems in every part, P3A included (refs 0, ids 0,
  verbs 0, uncited 0).
- Registers gained 8 rows: ADR-REG-07, FFOREST-REF-139, GATE-REG-SEARCH-01, GATE-GROW-FIAEST-01, INV-REG-8, INV-SCHED-8,
  INV-SCHED-9 and GATE-SCHED-YIELD-01. Each is cited outside its definition site.
- G-SEP-1 is not registered here; P3B §17.10 owns it.
- `R2_VERB_MAP.tsv` gained 2 appended rows: `fforest forest regime search` (§15.7) and `fforest schedule yield` (§16.7).

## 4. Coverage

ADRs checked 32/32: the 31 in scope plus the new ADR-REG-07. Each has a decision, a 2–4 sentence *Why* and a reason
per rejection.

Beads checked 103/103, the review's scope (`beads_scope.py`: §13–§16 cites plus WP-04, WP-05 and BD-350–369). All
38 gap rows are dispositioned in §6, which corrects the rows that name superseded types.

## 5. Items for other parts (not edited here)

| Part | Item |
|---|---|
| P2 §8.4 | Add `TileId` beside `CellId` and `UnitId` in `fforest-core::ids`, since `CellId` carries it. Nothing else is needed: `Known<T>`/`UnknownWhy`, `ProductClass`, `LedgerCell`, `GrowthValidity` and `PolicyDigest` already match. |
| P3B §17.10 | G-SEP-1 should add P3A's schedule-side condition (an every-draw receipt, INV-SCHED-8; an `ExpectedOverR` rule or dominance; no `VoidCondition`) and cite INV-SCHED-7. `RoadCostCard` reads `RoadClass { Paved, AllWeather, DryWeather, Native, Closed }`. Keep `UnitId`. |
| P3B §20 | Build `ContrastEvaluator<Money>` and price `CashEvent`s. Compute `ObjectiveSpec` coefficients by r. §20.3 carry timing, per the review: wait − cut is $203.05 with start-of-year carry against $204.72 with end-of-year carry, a gap of 35 − 35/1.05 = $1.67. State the convention once. |
| P3B §26.4, §26.11 | Build the `VoiProblem` (V_now, V_late, `choose`, `reads_weights`). `VoiEstimate` carries `problem: Digest32`. Add `--cards`, `--ownership` and `--sizes` to `fforest decision voi`. Map `CardTier` to `ScheduleTier { QuoteHorizon { until }, Strategic }`. |
| P3C §24–§25 | `DepletionEpoch.quantity` (`ExactQty`) is §14's `RollForward.harvest` feed. QoE (1) now has its home in `SustainedYieldClaim` and `fforest schedule yield` (§16.4, §16.7). QoE (4) cites "§16's road plan", which does not exist: home it in §17 or reword. `UnitId` is unchanged. |
| P4 §27.14, GATE-GYM-COST-01 | Use the same threshold as KILL-GROW-COST: W_request > 27.12 core-h, which is c_rec > 220 ns at d = 0.10 and M = 1,892. The 27.1 core-h at 300 ns omitted (1 + d) and M × t_table. |
| P5A §30, §31.5 | Assign M2 crate layers: core < claim < landbase < cards < growth < belief < market (regime) < schedule < value < gym < verify. Cards has no edge to growth (INV-GROW-16), so `xtask deps` should enforce that order. |
| P5B / App. E | Add direct NWI/ECOS endpoints when compiling CON fields (R3_CROSS_PART). |
| Lead | Add `fforest forest regime search` and `fforest schedule yield` to their `registries/verbs.toml` clusters. Prose is over the soft cap. |

## 6. Bead items for the R3 bead refresh

- **BD-120.** Types are `UnitRef`, `UnitId`, `CellId` (with `TileId`), `SourceInput`, `RoadClass` (five variants above),
  `AmendOp`, and P2's `Known<T>`. These replace the review's `LandUnitRef`, `HarvestUnitId` and `CellRef`. The lead's
  re-route to BD-021 + BD-044 stands.
- **BD-121.** 40 B fixed atom rows; u64 sums; the offsets-column layout.
- **BD-127, BD-128, BD-138.** C19's algorithms: one stand per unit by default; Dijkstra with edge-id tie-break; Horn
  3×3.
- **BD-132, BD-140.** Types are now defined in §13.4.
- **BD-136.** Name the EPSG method codes and the Helmert parameter-set id.
- **BD-150.** `StandBeliefRef` lives in `inventory`; the ids live in core; `xtask deps` covers the M2 crates.
- **BD-151.** Use `GrowthValidity`, not `GrowthValidityBox`; `fforest-cards` has no edge to growth.
- **BD-154, BD-170.** ADR-GROW-11's DDS form and the 3-PG-lite modifier.
- **BD-155.** Depends on BD-106; NVEL tests run on the clean-room R8 member until OPEN-GROW-13 clears.
- **BD-157.** Use W_request ≤ 27.12 core-h (c_rec ≤ 220 ns at d = 0.10, M = 1,892), not 300 ns.
- **BD-161, BD-176.** Negative-binomial counts, shared parameters, and the log-ratio design-rank rule for 704.
- **BD-164.** 5-year age classes.
- **BD-166, BD-167, BD-169, BD-172.** The FIA contract. Add tests for:
  - holdout-pair exclusion;
  - the stratified variance against EVALIDator SEs.
- **BD-171.** Assumed bands until an `ElicitationRecord` exists.
- **BD-184.** Flip search: closed form, 40-step bisection, band ends.
- **BD-197.** G-SEP-1 stays P3B §17.10's; the schedule side is INV-SCHED-7 and INV-SCHED-8.
- **BD-221.** KA-6 exact EVPI is $119.66 on the 1,024-particle prior: the continuous value is $119.68 and the
  64-point value is $119.18 (§4). The tolerance is 2.576·SE. The bead also needs `RuleIgnoresWeights` and the
  caller-built `VoiProblem`.
- **BD-228.** VOI-01 parts (4)–(6), including (6)'s named fixture.
- **BD-350, BD-351, BD-352, BD-354, BD-355, BD-359, BD-362, BD-366.** As listed in the review's §3.2.
- **BD-357.** Relax-and-repair. Add a test that a remaining ≥-row breach returns 148 and never a gap.
- **BD-358.** `ScheduleTier { QuoteHorizon, Strategic }`.
- **BD-364.** Gains the `yield` verb.
- **BD-470.** `WorldTreeSlab`.
- **BD-522.** `SustainedYieldClaim`.
- **New beads.**
  - Regime search build, plus a GATE-REG-SEARCH-01 run.
  - GATE-GROW-FIAEST-01 run (4 planted cases).
  - Tile-Lagrangian bound with relax-and-repair.
  - `fforest schedule yield`, plus GATE-SCHED-YIELD-01.
