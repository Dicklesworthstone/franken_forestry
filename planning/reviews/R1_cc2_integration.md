## R1 integration of P3A (pane cc_2)

Sources: `planning/reviews/R1_agy_P3A_P4.md` (Gemini's review of P3A and P4), `planning/reviews/R1_rulings.md` (the
lead's binding rulings), and INTEGRATION_NOTES items 16–18. Three additions came mid-task from the lead: cc_3's P4
§27.14 formula, the second KILL-GROW-COST trigger, and MOR audit C072. Every change ruled to P3A was integrated in
place in `planning/plan_parts/P3A.md`. No file was deleted. The pre-edit copy is in cc_2's scratchpad
(`p3a/P3A.preR1.md`).

### What changed, by ruling

| Ruling | Where in P3A | Change |
|---|---|---|
| R-02 (P3A side) | §14.1, ADR-GROW-11, §14.4 `ValidityBox`, INV-GROW-4, ORACLE-01, KILL-GROW-LIFT | M-FVS-SN (the Rust lift) is the primary FVS-SN member. FVS runs only as a subprocess Oracle. `FVS-SN-Surrogate@digest` is only the KILL-GROW-LIFT fallback, behind P4's GATE-GYM-SURR-01, and carries the same ceilings. Explicit DBH, BA and SDI ceilings come from the fitting support (new OPEN-GROW-17). SI, `PLANT`/`MANAGED` and SDImax are harness-owned (P4 FFOREST-REF-621). P3A never used OPEN-B5-2, so nothing in P3A needed closing |
| R-03 (P3A side) | §14.4 cost bullets, GATE-GROW-COST-01a, KILL-GROW-COST | The request workload is cited from P4 §27.14. P3A owns c_rec, c_buck (giving t_buck) and the t_table shape. COST-01a measures those terms with no stepped continuation. The 800-arm slice keeps its 120 s cap (66.7 s ideal, parallel efficiency ≥ 0.556). The relation to GATE-GYM-COST-01 is stated (item 17e). KILL-GROW-COST names its second trigger, a GYM-COST-01 overrun at M2 |
| R-04 | §13.6, §13.7, INV-LB-4, INV-LB-8, §14.6, registers | 133 is retired to P2 120 or P5B 252 (stricter exit wins), and 137 to 259. 707 is retired to 257 and 713 to 258. Each pair was checked for meaning first (see below) |
| R-05 | ADR-LB-04, pipeline stage 8, ADR-GROW-11, new OPEN-LB-6 | The eco unit comes from ECOMAP07 subsections (`MAP_UNIT_SYMBOL`, P5B App. E.2), mapped through a crosswalk to the FVS-SN code. Sim worlds carry one declared `Assumed` eco unit. A real stand without a crosswalk row is `unknown`, so M-FVS-SN refuses it (700) while M-FIA still runs |
| R-09 (P3A side) | Pipeline stage 6 | MVC-0 uses 3DEP DEMs only. Lidar and the CHM come with MVC-1 |
| R-10 | §13.4 `CellTerrain`, `StandSite`, `SiteDraw`; ADR-LB-04; site-inputs bullet; GATE-LB-04 | The stand stores area-weighted slope, slope·cos(aspect) and slope·sin(aspect) (i16 ‰), with `Option` aspect (None on flat ground or a zero resultant). These are exactly the linear terms of `sn/dgf.f:1125-1127`. GATE-LB-04 adds a flat plane and a 355°/5° stand that must give 0°, never 180° |
| R-11 | ADR-GROW-07, `GrowthModel::partial_cycle`, REF-702, ORACLE-01, OPEN-GROW-11 | A concrete annual law: survival compounds the annual rate, DG and HTG scale by Δt/5 as FVS-SN itself does (`sn/morts.f:225, 472, 525, 645`; `sn/regent.f:134`), covariates are recomputed yearly, a StepWitness closes every year, and ingrowth comes only at 5-year boundaries. ORACLE-01 adds annual-law parity |
| R-12 | §14.1 DERIVATION, ADR-GROW-01, new ADR-GROW-12, §14.4 types, new INV-GROW-17, OPEN-GROW-16 | A CSR `WorldTreeSlab` with 10 buffers and 27 B per packed record, plus a borrowed `StandView`. Compacting rebuilds keep canonical order when planting or ingrowth changes record counts. Memory figures are DERIVATION until COST-01a measures them |
| R-13 | §14.1, new ADR-GROW-13, §14.4 `PhysicalCurrency`/`ContrastEvaluator<V>`, new INV-GROW-16, §14.7 verbs, ADR-REG-03, §15.4 `RegimeCurrency` | `fforest-growth` is physical. Cash, LEV and carbon enter through a caller-supplied evaluator whose digest enters the contrast hash. `growth project` and `growth contrast` take only physical currencies; `regime compare` prices them |
| R-14 (P3A side) | INV-GROW-1, §14.1 FACT X-B2-1, ORACLE-01 | Determinism classes cite P2 §12.4: regeneration and known answers are BitwisePortable, confirmation is DeterministicPerIsa or stronger. Transcendentals bind `lift::det` including `det/extended.rs` (P5A L-02). The B2 timing kernel's C `<math.h>` calls are disclosed. A per-ISA math path is allowed only for confirmation worlds, only after a det-only COST-01a failure, and is recorded |
| R-16 (my call) | ADR-SCHED-03, §16.4 `BoundMethod`, INV-SCHED-2, G-BOUND, KILL-SCHED-SOLVE | A Lagrangian component bound is allowed only after KILL-SCHED-SOLVE and is not M2 scope. It is Verified only if (1) the multipliers have the sign weak duality needs, (2) every component bound is itself ExactEnumeration or RationalDualCheck, and (3) U is recomputed in exact rationals. Otherwise the receipt is Absent |
| R-17 | §13.4 `UnitRef::ExternalOpening`, `OpeningKind`, `ExternalOpening`; stage 8; new INV-LB-10; §13.10; ADR-SCHED-02; SCHED-CHECK-01; new OPEN-LB-7 | LCMS and LANDFIRE losses are inferred kinds and are never promoted to a harvest. Under a harvest-only edition an inferred opening is Indeterminate and blocks the unit. Off-property openings carry area, date and kind, and no owner or parcel field (INV-DATA-2) |
| R-18 | §15.1, ADR-REG-06, GATE-REG-KA-01 | The age-15 thin is disclosed. KA-1a (unthinned, P4's KA-1) is +333.53 / −366.47; KA-1b (thinned) is +436.85 / −263.15. KA-1b is framed as a cash-line fixture whose final is undebited (X3 A7). There are three thresholds: $2,279.34 and $2,274.18, plus the thin break-even of $2,451.70 (a $301.70 premium) |
| R-22 | GATE-GROW-HOLDOUT-01 epochs bullet, OPEN-GROW-14 (closed), G-LINEAGE, `RegimeContrast.data_overlap` | The epoch index D is the remeasurement-interval mean of county Daymet V4 R1 P − PET (Hargreaves), compiled in `fforest-ingest`. It is split at the pair median, frozen before any outcome is read. `data_overlap` is the Jaccard share of (state, EVALID) pairs, `unknown` (never 0) when lineage is unrecorded |
| Item 16 | §13.9 OPEN-GEO-TIFF | Owned by P3A, with P5A citing it. Deadline M0 week 4; only `tiff-0.11.3` is cached (X-B1-16). P3A never named GATE-DATA-01 |
| Item 17e | COST-01a row, §14.4 cost bullet | COST-01a (M0) measures the kernel terms. GATE-GYM-COST-01 (M2) measures whole requests against the formula built from them, with the 22.4 core-h cap |
| Item 18 | GATE-REG-KA-01 | M1, because it needs the growth kernel (§14) and the value layer (§20) |
| MOR C072 | ADR-GROW-11, `ValidityBox.release`, INV-GROW-4, ORACLE-01, OPEN-GROW-17 | DDS carries both `PLTB·BA` and `PNTBL·PBAL` (`sn/dgf.f:295-296`; LP −0.003408 and −0.004184 at `:579-603`, read locally). A dominant tree's release is at most ×1.505; a suppressed tree's is up to ×2.49. The no-runaway null holds. The box states BA and PBAL release limits jointly |
| Lead note | §16.3 | "SPINE-CONFLICT note 3" became "spine §S9". The review-history wording I had added to the body was rewritten as design rationale |

Other fixes made on the way:
- The `DGCONS` citation now reads `sn/dgf.f:1124-1143`, with the code parse at `:1039-1112`, in §14.1, ADR-GROW-11 and the §14.4 growth-family-per-flagship table. The old `:1056-1075` covered only part of the parse.
- DBHLOW = 998 now cites MOR C073, VERIFIED by AUD03b (SN overview Table 4.7.1.8).
- The §15.7 example used the unregistered `fforest cards propose --elicited`. It now uses the registered `fforest regime treatments --stand-type <t>` plus a prose hint.

Semantic check behind R-04:
- **133 → 120 / 252: match, with an overlap.**
  - P2 120 covers sub-radius joins and plot-to-imagery matches (exit 3).
  - P5B 252 covers de-fuzzing joins under 7 U.S.C. 2276 (exit 7).
  - P3A's 133 covered both. P3A now cites 120 for a plain sub-radius join and 252 for any plot-to-imagery or parcel match, so the stricter exit wins.
- **137 → 259: match.** 259 names a `Transferred` oracle-lane Landbase in a real-data or area-certification gate (exit 8). 137 was exit 3; the stricter exit is accepted.
- **707 → 257: match**, rows summed across evaluations (exit 3). P2 102 states the same trigger (see flags).
- **713 → 258: partial match.**
  - 258 VintageOrRevisionConflict covers resolution against an unpinned or conflicting snapshot (exit 6).
  - Its text does not name fitting. P3A's fit path cannot reach an unpinned snapshot, because `FiaPairCorpus` cannot be built without its `POP_EVAL` hash.
  - P3A now states that the constructor refuses under 258. That needs P5B's text to agree (see flags).

### Registers

- **New:** INV-LB-10, OPEN-LB-6, OPEN-LB-7, ADR-GROW-12, ADR-GROW-13, INV-GROW-16, INV-GROW-17, OPEN-GROW-17.
- **Retired:** `Retired: SupportFinerThanFuzz` (133), `Retired: TransferredNotCertifiable` (137), `Retired: EvalidMix` (707) and `Retired: SnapshotUnpinned` (713). Each names its successor code and exit. The rows stay in §13.6 and §14.6, so no ID was removed.
- **Closed:** OPEN-GROW-14 (R1 R-22).
- **Meanings updated:** ADR-LB-04, GATE-LB-04, OPEN-GEO-TIFF, ADR-GROW-01, ADR-GROW-07, ADR-GROW-11, INV-GROW-1, INV-GROW-4, G-LINEAGE, GATE-GROW-ORACLE-01, GATE-GROW-COST-01a, GATE-GROW-HOLDOUT-01, KILL-GROW-LIFT, KILL-GROW-COST, OPEN-GROW-11, OPEN-GROW-16, ADR-REG-03, ADR-REG-06, GATE-REG-KA-01 (now M1), ADR-SCHED-02, ADR-SCHED-03, INV-SCHED-2, G-BOUND, KILL-SCHED-SOLVE.

### Beads synced (my files only)

28 edits across `beads_WP-04.tsv`, `beads_WP-05.tsv`, `beads_WP-10.tsv` and `beads_WP-11a.tsv`. No ids, dependencies or ranges changed.

| Bead | What changed |
|---|---|
| BD-124, BD-130, BD-166, BD-186 | Successor refusal codes |
| BD-126, BD-127, BD-138, BD-145 | Vector aspect, ECOMAP, typed and external openings, DEM-only MVC-0 |
| BD-150, BD-151, BD-153–BD-157, BD-163 | Slab, ceilings and release limits, annual law, subprocess fixtures, COST-01a kernel terms, physical currency and `data_overlap` |
| BD-173 | Daymet epochs |
| BD-185 | M1; KA-1a and KA-1b; three thresholds |
| BD-343 | KA-1…KA-12, matching P4 line 680 |
| BD-360, BD-362 | Opening kinds; Lagrangian decision entry if the kill fires |

`check_beads.py` reports no errors over 98 cc_2 beads. `merge_all.py` assembles 475 rows to scratch. The lead's `beads.tsv` was not touched.

### Checks run on P3A

- P3A is now 1,648 lines.
- Every non-table line is ≤ 118 columns.
- The code fences are balanced.
- Every PART-REGISTERS ID appears in the body.
- The body IDs missing from the registers are other parts' codes, which P3A cites: P2 120, P5B 252/257/258/259, P4 621 and P5A UA-FSCI-1.
- Every refusal code that was in the pre-R1 copy is still present.

### Numbers re-derived

All were re-run with `python3 -I` (`scratchpad/p3a/r1_arith.py`, exact `Fraction` for KA-1).

| Quantity | Value |
|---|---|
| t_step = t_buck per FS-1 world-arm (100 ns; 2.0 µs × 1.5 buckings / 30 y) | 1.500 s at H = 30; 2.150 s at H = 43 |
| Stepping + bucking per record per 30-y episode | 6.00 µs |
| 80-pair floor (1,920 world-arms) | 1.60 / 2.29 core-h |
| Reference request (n = 391, C = 4, A = 6) physics; 2× cap | 11.21 core-h; 22.42 core-h |
| 800-arm slice | 2,400 core-s; 66.7 s on 36 cores; efficiency 0.556 at 120 s |
| Old stepped 60-y continuation on that slice | 200.0 s on 36 cores |
| Belief rollout W = 64 | 96.0 s (H = 30), 137.6 s (H = 43); 2.67 s on 36 cores |
| One rollout per world-arm of the reference request | 358.7 core-h = 32.0× physics |
| Packed record | 4+2+2+4+4+4+1+2+4 = 27 B |
| 64-draw world memory at 27 B (32 B) | FS-1: 0.80 (0.95) GiB at R_s = 1, 6.44 (7.63) GiB at R_s = 8. FS-3: 16.09 (19.07) GiB at R_s = 1, 128.75 (152.59) GiB at R_s = 8 |
| Per-stand Vec allocations; header bytes | 1.44M at FS-1 (28.8M at FS-3); 33.0 MiB |
| One truth world-arm slab | 13.5 MB |
| 1.05^28 | 3.920129 |
| KA-1a LEV (no carry / carry) | +333.53 / −366.47 |
| Thin term 160 × 1.05^13 / (1.05^28 − 1) | +103.32 |
| KA-1b LEV (no carry / carry) | +436.85 / −263.15 |
| Age-29 thresholds | $2,279.34 (thinned), $2,274.18 (unthinned) |
| Thin break-even | 160 × 1.05^13 = $301.70; $2,451.70 |
| Annual law | (1 − p_1)^5 = 1 − p_5 exactly (p_5 = 0.02, 0.10, 0.30) |
| DG-linear vs DDS-linear 1-y DBH (D = 8, DG_5 = 1.2) | 8.24000 vs 8.25397 in (gap 0.014 in) |
| C072 release | e^(0.003408·120) = 1.5053; e^(0.004184·120) = 1.6522; product 2.487 |
| Aspect | 359°/1° gives a scalar mean of 180° but a vector mean of 0°; 90°/270° has a zero resultant (None); i16 ‰ holds tan up to 88.25° |

### Agreement

**Wholehearted.**
- **R-04.** One owner per condition is right, and the four pairs mean the same thing once the stricter exit is taken. The one gap (258 and fitting) is a P5B wording item, not a semantic clash.
- **R-05.** ECOMAP is the source FVS-SN's own `PCOM` parse expects (`sn/dgf.f:1039-1112`), and P5B already catalogues it in MVC-0. Only the crosswalk is missing, and it is now OPEN-LB-6 with a fail-closed default.
- **R-09.** DEM-only MVC-0 matches ADJ X4 r7. Nothing in §13 needs the CHM before MVC-1.
- **R-10.** This was a real bug, and the FVS source confirms the fix. `DGCON` is linear in SLOPE·COS(ASPECT) and SLOPE·SIN(ASPECT) (`sn/dgf.f:1126-1127`), so their area-weighted means lose nothing for those terms. A scalar mean of 359° and 1° is 180°, the opposite slope.
- **R-13.** `fforest-market` depends on `fforest-growth`, so pricing inside growth would need a back-edge. An evaluator from the caller keeps the graph acyclic, and INV-GROW-16 makes it checkable.
- **R-14.** One owner for determinism classes ends the drift between parts. Disclosing that the B2 timing kernel used `<math.h>` keeps COST-01a honest.
- **R-17.** P5B App. E.2 says LCMS gives loss classes, not harvest cause. Inferring cause would put a guess into hard legal rows, and off-property openings are what green-up rules count.
- **R-18.** The two numbers differ by exactly the thin term (+103.32). Naming both prevents a "discrepancy" between two correct values, and the undebited-final framing keeps KA-1b out of `RegimeColumn` (REF-145).
- **R-22.** Daymet V4 R1 is in MVC-0 (P5B §33.8, App. E.3), so OPEN-GROW-14 can close with no new source.
- **Item 18.** GATE-REG-KA-01 needs both the growth kernel and §20's value layer, so it cannot be M0.
- **Item 16.** The GeoTIFF reader is used only by the §13 ingest closure.

**Somewhat.**
- **R-02.** I agree with the posture (lift primary, subprocess Oracle, surrogate fallback). DBH, BA and SDI ceilings alone are not enough: MOR C072 shows the PBAL term lets a suppressed tree's DDS rise up to ×2.49 on release, a channel a BA ceiling does not bound. I added joint BA/PBAL release limits. The ceiling values are OPEN-GROW-17, and the default is the 99th percentile of the training-cut support [TARGET].
- **R-03.** The diagnosis is correct: a stepped continuation made the old 120 s cap unpassable at 200 s. I did not adopt the review's "≤ 10 s table-build benchmark". The V_cont grid has no stated size (P4 §27.9), so 10 s has no derivation. COST-01a measures and reports t_table, and P4's GYM-COST-01 holds the threshold.
- **R-11.** I adopted a concrete annual law, but not the review's DDS_τ = τ·DDS_5. FVS-SN's own variable-cycle code scales the diameter increment DG linearly, not DDS. The two rules differ by 0.014 in after one year, most of ORACLE-01's 0.02 in tolerance. Whether SN accepts a 1-year cycle for parity fixtures is [U]. The 5×1-year vs 1×5-year fallback tolerance (2%) is a TARGET.
- **R-12.** I agree with the slab. The review did not handle record counts changing on planting and ingrowth, which needs capacity slack and a compacting rebuild in canonical order (INV-GROW-17). Its Vec-header figure is a units slip: 1.44M × 24 B is 34.56 MB, which is 33.0 MiB, not 34.6 MiB. The conclusion stands.
- **R-16.** A fallback-only Lagrangian bound is useful, but the review's construction would not be verified. It solves components "to proven optimality by fsci-opt ≤ 50", yet the pinned fsci 0.5.1 MILP reports no bound, so its component optima are solver status, which INV-SCHED-2 forbids as a bound. Only enumeration or rational-dual-checked LP-relaxation component bounds count. Its "≤ 40-block components" is a [HYPOTHESIS] until measured.

**Disagree.** None of the rulings. These are the review's sub-claims I did not adopt:
1. **The 34.6 MiB figure.** It is 33.0 MiB (see R-12).
2. **fsci component solves as verified bounds** (see R-16).
3. **DDS-linear partial-cycle scaling** (see R-11).
4. **A 1980–2015 climatological median for the epoch split.** Splitting at the median over the frozen panel's pairs keeps each epoch near half the pairs, which the per-epoch n_eff ≥ 100 rule needs. A climatological breakpoint gives no such guarantee when remeasurements cluster in some years. I also average P − PET over each pair's remeasurement interval, the period its growth was measured over, rather than using a 12-month index.
5. **The ≤ 10 s table-build cap** (see R-03).

### Flags for the lead and other parts

1. **P5B (agy_1), FFOREST-REF-258.** Its trigger text names resolution only. P3A now relies on it also refusing `FiaPairCorpus` construction against an unpinned snapshot. Please add that case.
2. **P5B (agy_1), 3DEP.** R-09 makes MVC-0 DEM-only, but the §33.8 MVC-0 row (line 348) does not list the 3DEP DEM, and App. E.3 (line 508) lists 3DEP for MVC-1 only. Please add the DEM to MVC-0.
3. **P2, plot-to-imagery matches.** P2 FFOREST-REF-120 covers them at exit 3, and P5B 252 covers them at exit 7. P3A applies the stricter exit. One code should own the trigger.
4. **P2, summed EVALIDs.** P2 102 and P5B 257 both cover FIA rows summed across evaluations. Same issue.
5. **P2, conservation codes.** P2 101 ConservationResidual overlaps P3A 130, 701 and 711. I read P3A's as domain specialisations; the lead should confirm or retire them.
6. **P2 §9.4.** It cites "§21 (FFOREST-REF-140)", but 140 is P3A §15 IllegalActionSequence.
7. **P4 (cc_3), KA-1.** P4's KA-1 is P3A's KA-1a. Naming it KA-1a in P4 would remove the ambiguity.
8. **P4 (cc_3), V_cont grid.** The grid sizes (site × age × stock × price classes, and continuation years) are unstated. COST-01a measures t_table on a fixture grid until P4 sizes it.
9. **Verb gap.** No registered verb proposes an Elicited card through quarantine; `fforest cards propose --elicited` was never registered. If one is wanted, the card owner and P4 §29.4 should register it.
10. **Beads.** BD-185 (GATE-REG-KA-01) has no dependent.
    - It cannot feed BD-189, because BD-185 → BD-184 → BD-189 would make a cycle.
    - Under the README rule, BD-349 (M1 exit) can depend only on exit or named interface beads.
    - BD-343 cites the GATE-REG-KA-01 record without depending on BD-185.
    - Please make BD-185 a named interface bead, or let BD-349 depend on it, so the M1 exit requires GATE-REG-KA-01.
11. **Still [U].**
    - Whether FVS-SN accepts a 1-year cycle.
    - `base/update.f` (the DBH update outside `sn/morts.f`) was not read.
    - The ECOMAP crosswalk format (OPEN-LB-6).
    - FIA's own subsection field (PLOT table not read).
    - The 1.5 buckings per record per 30 y (`b2_family_arith.py:141`).

## R1b: XREF fixes in P3A (after XREF_REPORT_R1.md)

P3A went from 151,481 to 151,449 bytes (−32), and every non-table line is still ≤ 118 columns. Registers check
clean (assemble problems=0). XREF_REPORT_R1b.md lists no P3A problems.

- **Cites for the 11 uncited OPEN items**, each placed where its default applies:
  - OPEN-LB-1 in the §13.2 `fforest-geo` row;
  - OPEN-GROW-3 in the H-B2-D row and OPEN-GROW-8 in the H-B2-B row;
  - OPEN-GROW-4 in INV-GROW-8 and OPEN-GROW-5 in INV-GROW-9;
  - OPEN-GROW-6 in the FS-2 column header and OPEN-GROW-9 in the lidar row;
  - OPEN-GROW-10 in §14.10 and OPEN-GROW-11 in ADR-GROW-07;
  - OPEN-REG-2 in G-VBOX and OPEN-REG-3 in row 141.
- **Rename.** FFOREST-REF-701 is now GrowthStepResidual, in the §14.6 row, the `StepRefusal` variant and the
  register row. No other part or bead used the old name for 701.
- **101 rule, stated once.** A paragraph under the §14.6 table says that P2 §9.5's 101 is the generic refusal.
  130, 701 and 711 fire in its place, never beside it, each with its exit. It replaces the paragraph that
  restated rows 707 and 713.
- **Trims (text P3A already states elsewhere):**
  - the 713 row's fit-corpus sentence, shortened;
  - §13.6's three bullets, merged into two sentences (rows 133 and 137 already map the codes);
  - §14.1's surrogate clause, kept in ADR-GROW-11;
  - ADR-GROW-09's ESS numbers, kept in the GATE-GROW-SKILL-01 arithmetic in §14.8.
