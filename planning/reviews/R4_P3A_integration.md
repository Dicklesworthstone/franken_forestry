# Round-4 integration report for P3A (§13–§16)

Integrated all 19 review items from `planning/reviews/R4_cod_P3A.md` (C01–C19), the lead rulings in
`planning/reviews/MO/R4_INTEGRATE_P3A.md`, and all incoming P3A items from the route files present at startup
(`planning/reviews/R4_CROSS_PART_from_lead.md` and `planning/reviews/R4_CROSS_PART_from_P4.md`;
`R4_CROSS_PART_from_P3C.md` had no P3A rows). The project is planning-only; no files were deleted and no bead
sources or other part files were edited. Backup of baseline `P3A.md` is in `$BUILD_SSD/tmp/r4p3a/pre/`.
ADRs checked **32/32** (LB 6, GROW 13, REG 7, SCHED 6); beads checked **102/102** in the 505-row `beads.tsv`.

## 1. Files and net bytes

| File | Before (B) | After (B) | Net (B) |
|---|---:|---:|---:|
| `planning/plan_parts/P3A.md` | 168,011 | 166,225 | **−1,786** |
| `planning/repro/r4_p3a_checks.py` (new) | 0 | 29,158 | +29,158 |
| `planning/reviews/R4_CROSS_PART_from_P3A.md` (new) | 0 | 7,944 | +7,944 |

`P3A.md` satisfies the `R4_RULES §2` net-zero ceiling (**−1,786 B**). Savings came from removing the obsolete
`REVIEW R3:` banner and legacy `UA-FSIM-QMC` register row, tightening restated bullets in §13.1/§13.4/§13.7/§13.9,
§14.1/§14.7–§14.9, §15.1/§15.7 and §16.1/§16.8, and keeping fixture homes compact without cutting any ADR *Why*,
*Rejected:*, algorithm, type, threshold, refusal or outcome.

## 2. Review dispositions (`R4_cod_P3A.md`, C01–C19)

| Change | Disposition | Summary and integration notes |
|---|---|---|
| C01 | Applied with changes | Rewrote §14.1 FIA contract, ADR-GROW-10 and GATE-GROW-FIAEST-01. Fixed dangling NSVB sentence fragment in the diff, kept `fforest-verify::testpit` (INV-GROW-12), explicitly stated `n_h ≥ 2` and `EXPNS_h = A·W_h/n_h`, tagged EVALIDator snum 3/208/220/244 `[U: EVALIDator snum]`, and avoided backticking `P1POINTCNT`/`P2POINTCNT`/`HorizonBeyondRecord` so `check_types.py` stays clean. |
| C02 | Applied | Updated `SustainedYieldClaim` (`plan: PolicyDigest`, `checked_rows`, `upper_proof`), added §16.4 physical sustained-yield contract with `U₀`, 148/149 outcomes and 20-probe exact lane, updated `schedule yield` and GATE-SCHED-YIELD-01 (6 menus, `hi − lo ≤ 2⁻²⁰·U₀`), and aligned `PART-REGISTERS`. |
| C03 | Applied with changes | Fixed connected-opening cut to `Σ_{s∈C\F} a[s,t,r] ≤ |C\F| − 1` (eliminating double-counting of fixed nodes and multi-rotation double incidence) at event boundaries. Kept explicit `INV-LB-7`/`INV-LB-10` cites and §16.1's 50–64% LP gap evidence in ADR-SCHED-02's *Why*. |
| C04 | Applied | Closed the single P3A row of `VALIDATION_PROBE_R3 §9` (BD-357): deterministic `TileId`/`CellId`/BFS tiling, `test_tile_cap = 3` in CHECK-01, post-kill `≤ 50` cap or `RationalDualCheck`, exact rational Lagrangian verification, and general violated-row repair in `(RowId, draw, time)` order returning `L` or `148`. |
| C05 | Applied with changes | Defined `TileId`, `UnitId`, `EcoUnitCode` (§13.4), `PartialCycleLaw`, `RealizationSet`, `ModelCandidateId`, `RollForward` reclass fields, and S0 `FiaPairCorpus`/`FiaPairRow`/`FiaPairTree`/`FiaTreeStatus` inside §14.4's fenced Rust block (avoiding prose undefined types). Fixed `RealizationSetId` from `[u8; 32]` to `Digest32` (aligned with P2 §12.4 without regressing `check_types.py`). Un-backticked `BdFt` in both INV-GROW-9 and OPEN-GROW-5, and `MilpResult` in §16.1. |
| C06 | Applied with changes | Moved the 975-cell `V_cont` grid and `t_table` (`4.68 s`, `3.744 s` shared stepping) fixture home into §14.4 (`R4_RULES §4`). Reconciled reference workload and KILL-GROW-COST to P4's integrated `n = 475` route (`11,400` arms, `13.62 core-h` physics, `M = 1,900`, `2.47 core-h` tables, `436 core-h` rollouts, `27.23 core-h` cap, `220.7`/`234.8 ns`, `17.45`/`33.66 core-h`), plus M0 overrun recording from Lead route #2. |
| C07 | Applied | Corrected ADR-GROW-11 joint density release (`120/120 → 25/0` = `×2.284`, unchanged PBAL = `×1.382`, `BA ≤ 0 → 25`, positive `BA < 25` unchanged), replaced `ReleaseHull` with `ReleaseSupport` 1 ft²/ac observed cells, strengthened INV-GROW-4 paired validity check, and tightened OPEN-GROW-17 to training-split p99 ceilings and vetted thinning pairs. |
| C08 | Applied with changes | Added `grid_origin_mm` and `transforms` to `LandbaseManifest`; pinned generic CONUS/Canada NAD83↔WGS 84 to `EPSG:1188` and inverse (`dx = dy = dz = 0 m`, published EPSG accuracy `4 m` as metadata only). Refined wording from literally unchanged lat/lon to `< 0.11 mm` GRS80/WGS 84 ellipsoid shift (verified `0.105 mm`), matching PROJ within 1 mm in GATE-GEO-02. Expanded KILL-GEO-1 to all four month-9 gates. |
| C09 | Applied with changes | Retained same-layer overlaps via per-layer set dictionaries in `CoverageAtom`, pinned the 40 B little-endian row layout and amendment preimage (excluding `result`), fixed `SourceInput.sha256: Sha256`, updated INV-LB-1 and GATE-GEO-01's 10/10/15 cm² overlap KAT, and removed the diff's dangling `Elicited claim (INV-LB-2)` fragment. |
| C10 | Applied | Applied `R4_RULES §3` items 14 and 16: replaced `UA-FSIM-QMC` with `UA-FSIM-13` (§34.4, `P5A L-06`) in ADR-GROW-03 and removed the legacy `UA-FSIM-QMC` row from `PART-REGISTERS`; made INV-LB-4 and INV-GROW-8 apply and cite P2 `INV-SUP-3` without restating its threshold. |
| C11 | Applied with changes | Applied `R4_RULES §3` item 10 in §15.1 (`$5.2/ac/yr = $3.2 response targeting + $2.0 thinning`, dropping erroneous `5.4%`) and aligned §14.4, OPEN-GROW-1, ADR-REG-04, §15.4 table, BET-REG-1, OPEN-REG-1, §15.10 and `PART-REGISTERS` to the `Assumed` in Sim default pending `FMT-ELICIT-1`. Kept §15.10 self-contained. |
| C12 | Applied | Updated ADR-REG-07 (canonical grammar expansion, nested 16/32/64 keeping `ceil(N/4)`/`ceil(N/2)`, winner + ≤ 8 finalists frozen before 64 holdout draws, Holm at 0.05 over two-sided paired t comparisons, incumbent outside option), §15.7 `98,816` spec-draws, and GATE-REG-SEARCH-01 (explicit seeded design, holdout winner-lock plant, `≥ 180/200` all-8 retention). |
| C13 | Applied with changes | Retained §15.1 as KA-1a/KA-1b fixture home (`R4_RULES §4`) with exact rational values, flip thresholds, stumpage table and alternate `(120, 3)` flip; updated ADR-GROW-04 condition (4) to supported same-sign enclosure under joint sensitivity; fixed `FlipQuantity` contract for non-fixed continuation and nonmonotone brackets; tightened GATE-REG-KA-01. |
| C14 | Applied | Separated honest switching `EVSI` from `delay` in §14.7 `VoiProblem` (`choose(&self, w: &[f64], late: bool)`) and `VoiEstimate` (`delay: Money`), defined `s_i`/`d_i` decomposition, five Bonferroni looks (`BreakEven` when whole interval lies in `±0.05c`), ESS doubling/degeneracy, and zero-EVSI no-flip with delay preserved. |
| C15 | Applied | Made HOLDOUT-01, NULL-01 and SKILL-01 prospective (freeze horizon/epochs/candidate before holdout; explicit clustered `n_eff`; IUT max-p across 4 comparisons + Holm at 0.05 across registered candidates/axes), replaced CONTRAST-01 MC numbers with exact 20-stratum beta-binomial convolution, confirmed Daymet leap-year Dec 31 omission, and added the Daymet Hargreaves PET KAT (`Ra = 16.56589`, `PET = 6.68477 mm/day`). |
| C16 | Applied | Updated ADR-SCHED-01 (tight-but-feasible optimality under additive expectation, pointwise dominance + fixed benchmark for regret/CVaR), `ScheduleProblem` (`horizon`, keyed `RowId`s), `ObjectiveSpec` (`benchmark_by_r`), `UnitColumn` (`policy`, per-draw refs/openings), `PlanCertificate.shadow` scope, `RowCheckReceipt` (`problem`, `(RowId, r, t)`), INV-SCHED-5…9, `schedule check`/`certify` (155/151), and GATE-SCHED-CHECK-01 tight-feasible cases. |
| C17 | Applied | Fixed ADR-GROW-07 outside-bark DBH update (`τ·DG_5 / bark ratio`), boundary/interior staging and atomic refusal preservation, and corrected the rejected linear-DDS figure (`0.014 in DIB`); fixed §14.4 Claim mapping (totals extensive, per-acre rates intensive); defined exact relative residual denominator and all-zero rule in INV-GROW-2 (701 before commit). |
| C18 | Applied | Completed ADR reasons (ADR-LB-06, ADR-GROW-05, ADR-REG-04, ADR-REG-05), allowed mandatory-action exits alongside hold/defer in ADR-REG-05 / INV-REG-3 / REF-144 / `PART-REGISTERS`, defined `OpeningEvent` and optional `winner`/`selection_gap` in `RegimeSearchReport`, and aligned GATE-GROW-VOI-01 zero-lead (2) and paired same-delay (4) clauses. |
| C19 | Applied | Added `FootprintRef` and `Known<ForestTime>` on `OpeningRecord`/`ExternalOpening`, clarified stage-9 tie-breaking on full edge-id sequences, refined ADR-GROW-09 rejection (`strictly positive normalized weights`), guarded 3-PG-lite outside temperature range and invalid fit denominator (`700`), added NegBin KAT (`mean 2, shape 4 → var 3`), fixed INV-REG-8 shared simulator keying across policies, and added `window: Interval<ForestTime>` to `SharedRow::{Capacity, EvenFlow, Budget}`. |

## 3. Incoming routes applied

| Source and item | Disposition | P3A location |
|---|---|---|
| `R4_CROSS_PART_from_lead.md` P3A #1 | Applied | §13.8 `KILL-GEO-1` covers `GATE-GEO-01…03` and `GATE-LB-04`; `PART-REGISTERS` rows for `GATE-GEO-03`, `GATE-LB-04`, `KILL-GEO-1` updated. |
| `R4_CROSS_PART_from_lead.md` P3A #2 | Applied with changes | §14.8 & `PART-REGISTERS`: `KILL-GROW-LIFT` covers two pinned parity failures or no admitted lift at M0; `KILL-GROW-COST` records M0 kernel overrun and applies §14.8 compression triggers at M1/M2 (`> 27.23 core-h`, reconciled with P4 route). |
| `R4_CROSS_PART_from_lead.md` P3A #3 | Applied | §15.4 defines `pub struct RuleId(pub String); // S0 validated key in registries/elicitation_protocols.toml` and cites literal `registries/elicitation_protocols.toml` in §15.3/§15.4. |
| `R4_CROSS_PART_from_P4.md` P3A #1 | Applied | §14.4 & §14.8 updated to P4's integrated `PairedT n = 475`: `11,400` arms, `1,900` tables, `13.62 core-h` physics, `2.47 core-h` tables, `436 core-h` belief rollouts, `27.23 core-h` cap, `220.7`/`234.8 ns` cutoffs at `d = 0.10`/`0.05`, and `17.45`/`33.66 core-h` at `100`/`300 ns`. |

## 4. Independent re-derivations (`planning/repro/r4_p3a_checks.py`)

Every applied number reproduced independently (`drift=0`, stdlib + exact `Fraction`s; no reviewer script used):

- **FIA & GATE-GROW-FIAEST-01 (§1):** Mixed-condition BA `6.56467 ft²/ac`; 7.1-year survival `0.473284`; 5-year DDS
  `25.3521 in²/5 y`; Bechtold–Patterson roster KAT `T_g = 50 ft³/yr`, `V_g = 3,125` (exact `Fraction`, verified
  algebraically identical to the stratum-mean-variance form).
- **Sustained yield & GATE-SCHED-YIELD-01 (§2):** Six menus yield exact `h* = 4, 7, 2, 0, infeasible (148), 8`; 20
  bisection probes on `[0, U₀]` satisfy `lo ≤ h* ≤ hi` and `hi − lo = U₀ / 2²⁰` in exact rationals across all 5
  feasible menus (including `h* = 0`, where the old `2⁻²⁰·hi` width failed).
- **Openings & tile-Lagrangian (§3):** Three-node chain with fixed center `B` and area cap 2: `a_A + a_C ≤ 1` matches
  exact legal set `{(0,0), (1,0), (0,1)}` while the old double-subtracted cut wrongly excluded `(1,0)`. Toy 2-tile
  Lagrangian bound verifies `U(λ = 8) = opt = 19` and `U(λ) ≥ 19` for all tested `λ ≥ 0`; IID Clopper–Pearson 0/60
  bound = `0.048703` (`4.9%`).
- **`V_cont` grid, `t_table` and P4 `n = 475` workload (§4):** 975 cells (5 × 13 × 3 × 5), 9 buck ages;
  `t_step = t_buck = 1.50 s` (`H = 30`), `2.15 s` (`H = 43`); `t_table = 4.68 s` unshared (`3.744 s` shared
  stepping); actor rollout `96 s` (`2.6667 s` ideal on 36 cores) at `H = 30`, `137.6 s` at `H = 43`; single-stand
  `0.3072 core-s`; 800-arm slice `2,400 core-s` (`66.667 s` ideal, efficiency `≥ 0.555556`).
  - **Reconciled from review C06 (`n = 473`) to P4 route (`n = 475`):** C06's `13.56 / 2.46 / 27.12 / 17.37 / 33.52 / 434`
    figures assumed pre-R4 `n = 473` (`11,352` arms, `M = 1,892`). Under P4's integrated `n = 475` (`11,400` arms,
    `M = 1,900`), exact values are `13.6167 core-h` (`13.62`), `2.4700 core-h` (`2.47`), `435.73 core-h` (`436`),
    exact `2×` cap `27.2333 core-h` (`27.23`), `W(100 ns, d=0.10) = 17.4483 core-h` (`17.45`), `W(300 ns, d=0.10) =
    33.6617 core-h` (`33.66`), and `c_rec` cutoffs `220.7031 ns` / `234.7604 ns` against the exact `2×` cap
    (`220.6620 ns` / `234.7175 ns` against literal `27.23 core-h`), justifying `220.7` / `234.8 ns` with the rule to
    evaluate the exact `W_request` inequality before rounding.
- **Density release, annual scaling, ESS/N, NegBin (§5):** Release multipliers `×2.284` (`120/120 → 25/0`) and
  `×1.382` (`BA` only); linear-DDS minus linear-`DG_5` = `0.013969 in DIB`; 2-member 20:1 `ESS/N = 441/802 = 0.549875`;
  `NegBin(mean=2, shape=4)` variance = `3`.
- **Landbase atoms, overlap KAT, EPSG:1188 (§6):** Fixed row = `40 B`; 30 m cell = `9,000,000 cm²`; 1,024² tile =
  `9,437,184,000,000 cm²`; overlap KAT returns `(10, 10, 15 cm²)`.
  - **Refined from review C08:** Geocentric `(0,0,0)` translation between GRS80 and WGS 84 ellipsoids shifts geodetic
    latitude by up to `0.105001 mm` (`< 0.11 mm`), not strictly zero; text updated accordingly while keeping the 1 mm
    oracle-parity gate and 4 m published accuracy metadata.
- **R4_RULES #10 & KA-1a/KA-1b LEV home (§7):** `$3.2 + $2.0 = $5.2/ac/yr` (`$3.2/$60 = 5.333%`, rejecting the old
  `5.4%`). Exact `Fraction` LEVs: KA-1a `+$333.53/−$366.47`, KA-1b `+$436.85/−$263.15` (delta `+$103.32`), age-29
  flips `$2,274.18` / `$2,279.34`, thin break-even `$2,451.70`, stumpage table `T* = 28` by `$1.66` (vs 29) and
  `$2.86` (vs 27), alternate `(120, 3)` shifts KA-1b to `T* = 27` by `$0.07`.
- **Regime search & GATE-REG-SEARCH-01 (§8):** Full 4,096-spec grammar = `98,816` spec-draws = `118.58 core-s/stand`.
  Independent 200-repeat seeded simulation (`20261128`): `mean_race = +$17.3437/ac`, `mean_holdout = −$0.7377/ac`
  (`SE = $0.4583/ac`, inside `±2.576 SE`), all-8 retention = `200/200` (28-pair Holm) and `198/200` (7-pair Holm),
  both `≥ 180/200` (`P(Bin(200, 0.95) ≥ 180) = 0.99884`).
- **Holdout, Daymet PET, CONTRAST-01 & VOI-01 (§9):** Balanced `38 × 10` gives exact `n_eff = 200`; binomial pooled
  `0.996 / 0.021 / <0.001`, epoch `0.992 / 0.173`, union bound `0.979697`. Daymet KAT (31°N, day 196, 20/35 °C) gives
  `Ra = 16.56589`, `PET = 6.68477 mm/day`. Exact 20-stratum beta-binomial convolution reproduces all 9 CONTRAST-01
  cells (`0.802/0.769/0.731`, `0.025/0.049/0.097`, `0.837/0.794/0.740`). VOI-01 binomial tails reproduce
  `0.981626 / 0.257839 / 0.007836`.

No applied number failed to reproduce.

## 5. Checks

| Check | Result |
|---|---|
| `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` | `problems=0` (`ids=1230`, `unique=1230`) |
| `python3 -I planning/tools/assemble_plan.py --check` | `problems=0` (prose `983,553 B` < 1,000,000 B cap) |
| `python3 -I planning/tools/check_xrefs.py --plan $BUILD_SSD/tmp/r4p3a/plan_final.md` | **0 P3A findings** (3 concurrent non-P3A findings: P4 uncited 1, P5A ref `§3.2.2.3` 1, P5B uncited 1; untouched per rule 7) |
| `python3 -I planning/tools/check_types.py --plan $BUILD_SSD/tmp/r4p3a/plan_final.md` | **6 global undefined** (down from 98 at R4 start / 70 at local baseline): **0 in plan prose**, all 6 in beads only (5 P3A beads listed in §7) |
| `python3 -I planning/repro/r4_p3a_checks.py` | `drift=0` |
| Line width, backticks, ADRs, hygiene | 0 lines > 118 chars; 0 split backtick spans; 32/32 ADRs pass *Why* & *Rejected*; 0 `UA-FSIM-QMC` hits; 3 literal `registries/elicitation_protocols.toml` cites |

Note: `VerifiedClearcut` in `BD-127` is already a variant of §13.4's `OpeningKind` enum; `check_types.py` reports it
only because a comma inside the preceding inline comment splits the variant token before comment stripping.

## 6. Cross-part items routed

Written to `planning/reviews/R4_CROSS_PART_from_P3A.md`:
- **P2 (§8.4, §9.5, §12.4):** add `TileId` to §8.4's `fforest-core::ids` S0-homes table; remove `INV-SUP-3`'s
  backward citations to `INV-LB-4` and `INV-GROW-8`; confirm S0 `Digest32` newtypes.
- **P3B (§17.6, §17.10, §20.1/§20.3, §26.11):** update `VoiProblem::choose(&self, w: &[f64], late: bool)`; home
  road-change replay in §17.6; align `G-SEP-1` with §16; split `CandidateId` to `CapitalCandidateId`/`RoadCandidateId`;
  cite §15.1 KA home and resolve the `$1.67` carry seam.
- **P3C (§25.3):** align QoE class 1 with `SustainedYieldClaim` `[lo, hi]` interval and cite §17.6 for class 4.
- **P4 (§27.9, §27.12, §27.14):** replace duplicated `V_cont` grid with citation to §14.4 home; require all-corner
  monotone enclosure checks in §27.9; cite §15.1 KA-1a home in §27.12.
- **P5A / P5B (§31.5, §33.6, §33.8, §34.4):** state `regime < schedule < value` in M2 layers; confirm `UA-FSIM-13`
  sole id; extend `FFOREST-REF-258` predicate to cross-edition volume/biomass joins on `FiaPairCorpus`/GRM parity.
- **Lead (§36, §37, App. D.1):** regenerate registers from updated `PART-REGISTERS`; keep App. D.1 free of duplicate
  KA tables; preserve `Pending` for masked/unavailable EVALIDator parity evidence.

## 7. Bead items for the lead (no bead files edited)

- **Bead-only undefined type spellings (`check_types.py`):**
  - **BD-127:** replace `ConvergenceTable` with `LandbaseManifest.convergence` (and note `VerifiedClearcut` is an
    `OpeningKind` variant).
  - **BD-137:** replace standalone `FforestGeo` with `Producer::FforestGeo`.
  - **BD-155:** rename `PartialCycle` to `PartialCycleLaw` (matching ADR-GROW-07, REF-702 and §14.4).
  - **BD-161:** replace phantom `StandState` with `StandMeta.site` via `StandView` and add C19's NegBin KAT
    (`mean 2, shape 4 → var 3`).
- **Landbase & geometry (BD-120–124, 126–128, 130, 132, 134–145, 149):**
  - Update for S0 `TileId`/`UnitId`/`EcoUnitCode`, `FootprintRef`, `Known<ForestTime>` openings, 40 B fixed atom row,
    same-layer overlap 10/10/15 cm² KAT, `SourceInput.sha256: Sha256`, and `130` on key-order/seal failure.
  - **BD-136 / BD-143:** pin `EPSG:1188` forward/inverse (`dx = dy = dz = 0 m`, `< 0.11 mm` ellipsoid shift, `4 m`
    accuracy metadata, distinct from 1 mm parity tolerance) and `132` on unsupported transforms.
  - **BD-139 / BD-142 / BD-144–145:** align `KILL-GEO-1` across all four month-9 gates (`GEO-01…03`, `LB-04`); test
    stage-9 shortest-path tie-break by full edge-id sequence; distinguish known-empty adjacency from unknown (`136`).
- **Growth, FIA & VOI (BD-150–179, 187–188, 221, 223, 228, 256, 331, 333–334):**
  - **BD-155 / BD-156:** update for `PartialCycleLaw`, outside-bark DBH update (`τ·DG_5 / bark ratio`), atomic staged
    refusal digest preservation, `ReleaseSupport` 1 ft²/ac bins, `×2.284`/`×1.382` release bounds, and `KILL-GROW-LIFT`
    M0 no-admitted-lift disposition.
  - **BD-157 / BD-178 / BD-256:** cite §14.4's `V_cont` grid home (`4.68 s`/`3.744 s`), P4's `n = 475` reference
    workload (`11,400` arms, `M = 1,900`, `13.62 core-h`, `2.47 core-h` tables, `27.23 core-h` cap, `220.7`/`234.8 ns`),
    M0 overrun logging, and separate slack/second-buffer high-water reporting.
  - **BD-158 / BD-166–167 / BD-169 / BD-179 / BD-331:** bind S0 `FiaPairCorpus`, per-type EVALIDs (`EXPCURR`,
    `EXPGROW`, `EXPMORT`, `EXPREMV`), C01 planted KATs (`6.56467 ft²/ac`, `0.473284`, roster `T = 50`, `V = 3,125`),
    censoring of timed removals, full holdout-lineage blocking, `257`/`258`, and C15's Daymet Hargreaves KAT
    (`Ra = 16.56589`, `PET = 6.68477 mm/day` at 31°N, day 196, 20/35 °C — replacing BD-166's unparameterized `4.996`).
  - **BD-160:** update `L-05 → L-06` and `UA-FSIM-QMC → UA-FSIM-13`.
  - **BD-162–165 / BD-168 / BD-170–177 / BD-187 / BD-333:** update for `ModelCandidateId`, `RollForward` `reclass_in`/
    `reclass_out` + INV-GROW-2 relative residual (`701`), INV-GROW-4 paired validity mass exclusion, 3-PG-lite range
    clamping & `700` on invalid denominator, ADR-REG-04 `Assumed` default (`143`), prospective NULL-01/SKILL-01
    IUT+Holm testing, exact 20-stratum beta-binomial CONTRAST-01 convolution, and `RealizationSet` roster hashing.
  - **BD-188 / BD-221 / BD-223 / BD-228:** update `VoiProblem::choose(&self, w, late)` and `VoiEstimate.delay`; check
    zero-lead EVPI/no-flip in (2) and paired same-delay EVSI recovery in (4).
- **Regimes & scheduling (BD-180–186, 197, 202, 205, 338, 350–366, 470, 472, 514, 516, 522):**
  - **BD-180–186 / BD-202 / BD-205:** bind `RuleId` and `registries/elicitation_protocols.toml`; allow mandatory-action
    exits alongside hold/defer (`144`); share INV-REG-8 observation noise across policies; bracket nonmonotone flip
    roots; freeze ADR-REG-07 winner before 64 holdout draws with C12's seeded `GATE-REG-SEARCH-01` fixture (`≥ 180/200`
    retention + holdout `−$100/ac` lock plant); cite §15.1 KA-1a/1b home in exact rationals.
  - **BD-350–366 / BD-197 / BD-338 / BD-470 / BD-472 / BD-514 / BD-516 / BD-522:** update for C03 connected-opening
    cut `Σ_{s∈C\F} a ≤ |C\F| − 1` with binary incidence; C04 Probe §9 deterministic tiling, `test_tile_cap = 3`,
    post-kill `≤ 50` / `RationalDualCheck`, and general violated-row repair (`148`); C16 tight-but-feasible
    separability, complete nonanticipativity prefix grouping (`154`), `ScheduleProblem.horizon`/keyed rows, `SharedRow`
    windows, `RowCheckReceipt` `(RowId, r, t)`, and `schedule certify` `155`/`151`; C02 `SustainedYieldClaim` `[lo, hi]`
    with 6 exact menus, `hi − lo ≤ 2⁻²⁰·U₀`, `148`/`149` and matching QoE class-1 interval tests in BD-516/BD-522.
