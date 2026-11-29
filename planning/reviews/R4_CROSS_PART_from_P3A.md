# Round-4 cross-part items from P3A

Source: integration of `planning/reviews/R4_cod_P3A.md` (C01–C19), lead rulings in
`planning/reviews/MO/R4_INTEGRATE_P3A.md`, incoming routes (`R4_CROSS_PART_from_lead.md` and
`R4_CROSS_PART_from_P4.md`), and `planning/repro/r4_p3a_checks.py`. P3A edited only `planning/plan_parts/P3A.md`;
each owner applies its own part edits below.

---

## P2 (`planning/plan_parts/P2.md`: §8.4, §9.5, §12.4)

1. **§8.4 S0-homes table — add `TileId` (Lead ruling; `R3_RECONCILE.md`; C05).**
   - *Why:* P3A §13.4 defines `TileId { pub y: i32, pub x: i32 }`, `UnitId(pub u32)` and `CellId` with S0 homes in
     `fforest-core::ids`, but P2 §8.4's S0-homes table currently lists only `P3A's CellId, UnitId` and omits `TileId`.
     `UnitRef` stays §13's coverage handle, `MeasUnit` stays §8's, and `ValidityBox` stays separate from §14's
     `GrowthValidity`.
   - *Proposed text (§8.4 table `ids` row):*
     `| \`ids\` | \`Digest32\`, \`Sha256\`, \`ClaimId\`, \`ClaimRef\`, \`LedgerCell\`, \`Principal\` (§12.4); P3A's \`CellId\`, \`TileId\`, \`UnitId\` |`

2. **§9.5 `INV-SUP-3` — remove backward citations to P3A (`R4_RULES §3` item 16; C10).**
   - *Why:* `INV-SUP-3` is the single home of the fuzz-floor rule; P3A `INV-LB-4` and `INV-GROW-8` now apply and
     cite `INV-SUP-3` without restating it, and `INV-SUP-3` must cite neither back. Keep 120 and 252 dispatch
     predicates at their respective owners (P2 §9.5 / P5B §33.6).
   - *Proposed text (§9.5 `INV-SUP-3`):*
     `- **INV-SUP-3.** A \`FuzzedPoint\` is never joined to a support finer than its coarse support, which is never finer than its radius (120); FIA covariates come from grids of at least 2 km, and swapped private plots from counties only.`

3. **§12.4 `fforest-core::ids` — confirm S0 `Digest32` newtypes (C05).**
   - *Why:* P3A §14.4 corrected `RealizationSetId` from `[u8; 32]` to `pub struct RealizationSetId(pub Digest32);`
     aligned with §12.4's prose rule. Confirm §12.4 remains the single definition for `RealizationSetId`,
     `EvidenceCutId`, `SpecHash` and `PolicyDigest` (in Rust syntax so `check_types.py` recognizes them at their S0
     home).

---

## P3B (`planning/plan_parts/P3B.md`: §17.6, §17.10, §20.1/§20.3, §26.11)

1. **§26.11 `VoiProblem` — time-dependent `choose(&self, w: &[f64], late: bool) -> u16` (C14).**
   - *Why:* P3A §14.7 separates honest switching value `EVSI` from `delay` cost using `A_0 = choose(prior, false)` and
     `A_L = choose(prior, true)` so delayed-decision loss is never folded into statistical EVSI.
   - *Proposed text (§26.11):* Build `VoiProblem` with `fn choose(&self, w: &[f64], late: bool) -> u16` and wire
     `--cards`, `--ownership` and `--sizes` identically across `fforest decision voi` and `fforest forest inventory voi`.

2. **§17.6 & §17.10 — road-change replay home, `G-SEP-1`, and `CandidateId` split (`VALIDATION_PROBE_R3 §9`; C05, C16).**
   - *Why:* §16 reads immutable route capacities; §25.3 QoE class 4 needs a concrete road-input home; `CandidateId`
     collided across §14, §17 and §20 (P3A §14.4 now uses `ModelCandidateId`).
   - *Proposed text:* Home physical road-change and without-road replay inputs in §17.6 (period, route-set digest,
     fixed policy). Align §17.10 `G-SEP-1` with §16.3 `ADR-SCHED-01` and §16.5 `INV-SCHED-7`/`INV-SCHED-8` (tight-but-
     feasible independent winner is optimal under `ExpectedOverR`; `MaxRegret`/`Cvar` require pointwise dominance and
     a fixed benchmark). If §17 adds `SharedRow::ContractQuota`, give it a typed `RowId`, quantity and direction for
     the §16 checker. Rename P3B deal/road ids to `CapitalCandidateId` (§20) and `RoadCandidateId` (§17).

3. **§20.1 / §20.3 — cite §15.1 KA home and settle `$1.67` carry seam (`R4_RULES §4`; C13).**
   - *Why:* §15.1 is the single fixture home for KA-1a and KA-1b LEV values; other sites cite §15.1 and keep only the
     numbers they compute with. Resolve §20.3's `$1.67` carry-timing difference at its §20 home.

---

## P3C (`planning/plan_parts/P3C.md`: §25.3)

1. **§25.3 QoE class 1 — align with `SustainedYieldClaim` interval (`lo`, `hi`) (C02).**
   - *Why:* P3A §16.4 replaced `per_draw` quantiles on `SustainedYieldClaim` with a certified physical horizon
     capacity interval `[lo, hi]` backed by `plan: PolicyDigest`, `checked_rows` and `upper_proof`.
   - *Proposed text (§25.3 QoE class 1):* Read §16.4's `SustainedYieldClaim` on the same land, product, horizon and
     quantity basis. Reported harvest `> 1.10 × hi` triggers 198; `≤ 1.10 × lo` clears class 1; overlap or an absent
     lower witness renders `Indeterminate`. Cite §17.6 as the road-input home for class 4. Keep §14 physical core free
     of accounting crate dependencies.

---

## P4 (`planning/plan_parts/P4.md`: §27.9, §27.12, §27.14)

1. **§27.14 `V_cont` grid home (`R4_RULES §4`; C06).**
   - *Why:* `R4_RULES §4` places the `t_table` and 975-cell `V_cont` grid home in P3A §14.4 (`4.68 s/tuple`, `3.744 s`
     when stepping is shared across price classes). P3A §14.4 and §14.8 have already adopted P4's `n = 475` route
     (`11,400` arms, `M = 1,900`, `13.62 core-h` arms physics, `2.47 core-h` tables, `27.23 core-h` cap, `220.7`/
     `234.8 ns` cutoffs).
   - *Proposed text (§27.14):* Replace the duplicated `V_cont` grid knot breakdown with a citation to §14.4's grid
     home, retaining only the workload denominators (`M = 1,900`, `2.47 core-h`, `W_request`) needed for §27.14.

2. **§27.9 `V_cont` monotone enclosure and §27.12 KA-1a cite (`R4_RULES §4`; C06, C13).**
   - *Why:* Sampled monotonicity does not prove enclosure validity across interior states.
   - *Proposed text:* In §27.9 require checking all interpolation cell corners across every varying dimension before
     certifying a monotone enclosure (coupled or interior states use registered rollout/enclosure until certified), and
     record input axes and digests on the kernel test. In §27.12 keep only KA-1a numbers computed with and cite §15.1.

---

## P5A and P5B (`planning/plan_parts/P5A.md`, `P5B.md`: §31.5, §33.6, §33.8, §34.4)

1. **P5A §31.5 & §34.4 — M2 layer order and `UA-FSIM-13` (C05, C10).**
   - *Why:* Make `regime < schedule < value` explicit in §31.5's M2 crate layer table. P3A removed legacy
     `UA-FSIM-QMC` from §14.3 and `PART-REGISTERS`; `UA-FSIM-13` (§34.4) is the sole upstream ask and `L-06` is the
     Sobol/Owen lift.

2. **P5B §33.6 & §33.8 — `FFOREST-REF-258` cross-edition predicate and `FiaPairCorpus` handoff (C01, C05).**
   - *Why:* §14.1 and `ADR-GROW-10` refuse cross-edition volume/biomass joins on `FiaPairCorpus` / GRM parity with
     P5B's `FFOREST-REF-258` rather than allocating a second code.
   - *Proposed text (§33.6 `FFOREST-REF-258` and §33.8):* State in §33.6 that 258 fires on unpinned snapshots OR
     incompatible volume/biomass edition joins on `FiaPairCorpus` / GRM parity. Pass S0 `FiaPairCorpus`
     (`fforest-core::data_contract`, §14.4) from `fforest-ingest::compile` to `fit`, pinning volume edition on parity
     and keeping effective releases and `EcoUnitCode` inputs within admitted support.

---

## Lead (`planning/plan_parts/P6_lead.md`, `P7_lead.md`, `PD_appendixD_lead.md`)

1. **Generated registers & App. D.1 (`R4_RULES §4`; C01, C02, C08, C10, C13).**
   - Re-assembling picks up P3A's updated register rows (`GATE-GEO-03`, `GATE-LB-04`, `KILL-GEO-1`, `KILL-GROW-LIFT`,
     `KILL-GROW-COST`, `GATE-SCHED-YIELD-01`, `OPEN-GROW-1`, `OPEN-REG-1`, `ADR-GROW-07`, `ADR-REG-05`, `ADR-REG-07`,
     `INV-LB-1`, `INV-REG-3`, `INV-SCHED-9`) and removal of legacy `UA-FSIM-QMC`.
   - Confirm App. D.1 cites §15.1 for KA-1a/KA-1b without duplicating the fixture table, and preserve `Pending` status
     for masked or unavailable EVALIDator parity evidence in `GATE-GROW-FIAEST-01` at gate review.
