# R8 lane P3A: growth §14, landbase §13 and scheduling §15–§16 seams

Lane P3A of round 8 (`R8_RULES.md` §4 row P3A). Lead decisions D3, D4, D5 and D6 were applied as written.
- **Files edited:** `planning/plan_parts/P3A.md` and `planning/repro/r6_P3AC_checks.py`. Backups of both are in
  `$BUILD_SSD/tmp/r8_P3A/pre/`.
- **Edit method:** exact-match Python scripts (`$BUILD_SSD/tmp/r8_P3A/scripts/`). Every replacement
  asserts that its old text occurs exactly once. No other lane edits `P3A.md`, and before the first write its sha256
  matched the backup.
- **Rewrapping:** paragraphs I touched were rewrapped at 118 characters, so their line breaks moved. No backtick span
  is split and every claim label is kept.
- **New files:**
  - `planning/beads/patches_R8_P3A.tsv` (20 rows);
  - `planning/beads/beads_R8_P3A.tsv` (2 new beads, `BD-845` and `BD-846`; ids BD-847–BD-854 are unused).
- **Repro:** a new appended section `checks_r8_p3a()` in `r6_P3AC_checks.py` (19 checks, `drift=0`), called from
  `main()`.
- No file was deleted. Scratch is under `$BUILD_SSD/tmp/r8_P3A/` only.
- **Size:** `P3A.md` 201,978 → 206,070 B, **+4,092 B** net (cap +4,096). Additions total +5,238 B and duplicate removals
  −1,146 B.

## Items

Locations are current `P3A.md` line numbers. Bead fields are in `patches_R8_P3A.tsv` unless marked new.

| # | Item | Defect | Fix | Locations | Beads | Net bytes |
|---|---|---|---|---|---|---:|
| 1 | Row 5 (`BD-163`) | INV-GROW-10 re-steps "with only α neutralized", but no trait, `WorldDraw` or `KernelCtl` field carries the override. ADR-GROW-04 rule 4's "same-sign enclosure" had no K1 procedure | New K1 `StepOverride { neutralize: Option<FluxAxis>, response_at: Vec<(TreatmentKind, Ratio)> }` (band point lo + λ(hi − lo)). `GrowthModel::step` takes `ov: &StepOverride`, which defaults to (None, []) and is never hashed; members neutralize only the axes they own. INV-GROW-10 names the carrier. **Rule 4 procedure:** domain = product of the `Response(k)` bands either arm applies (none: vacuous; at most 8). Evaluate all corners, the centre and λ_k ∈ {0, 1/4, 3/4, 1} on each axis line through the centre. Pass iff every value is nonzero with the centre's sign, each line's five values are monotone, and no draw leaves the box. **KATs:** `3−2u−2v` and the FS-14A foil are Indeterminate; `1 + u/2 − v/2` is certified with hull [1/2, 3/2] | 523, 729–731, 733, 983 | `BD-163` done_when rewritten (800 chars) + `depends+ BD-155` (brings `BD-154`). `BD-151`: trait test `step_override_default_identity`; title fixed "13" → "14 flux axes". `BD-154`: `mfvssn_neutralize_*` (DDS, HTG, p_mort, sdi_max). `BD-155`: `ingrowth_neutralized_zero` | +904 |
| 2 | Row 7, P3A side (D3) | S0 `FiaPairRow` had no condition id or proportion. `FiaPairTree` could not hold ingrowth and lacked CR, slope, aspect and eco unit. The corpus and manifest crossed ingest → main in no INV-SUB-1 format | **FMT-FIAPAIR-1** is defined in the §14.4 S0 block. Encoding: P-8 JSON v1 of `FiaPairCorpus` (one per training or holdout cut) and `FiaHoldoutManifest`, under BLAKE3 `derive_key("FMT-FIAPAIR-1")`. It is the INV-SUB-1 crossing ingest → main, and the S0 reader is the golden reader. **Fields added:** `FiaPairRow.eco_unit` (PLOT ECOSUBCD) and `conds`; new `FiaPairCond` (CONDID, CONDPROP_UNADJ, slope, aspect, SICOND, FORTYPCD, STDORGCD, TRTCD1–3, site trees); `FiaPairTree.cond_id`, `prev_cr_pct` and `prev_dbh: Option<Qty>`; `FiaTreeStatus::Ingrowth` (`prev_dbh` None iff Ingrowth). **Register:** PART-REGISTERS row `FMT-FIAPAIR-1`, which generates the App. H.2 row | 802–803, 807–813, 819–824, 2149 | `BD-166` title gains "FMT-FIAPAIR-1" (registry owner). Its done_when is rewritten (793): golden round trips, conditions, SITREE, prior CR, eco unit, Ingrowth | +987 (with row 9's `FiaSiteTree`) |
| 3 | Row 8 (`BD-173`) | "The M1 family posterior" needs an FIA-pair population likelihood, and no bead built one. Removals in "net change" were undefined | §14.1 *FIA-pair likelihood*: on training pairs at county support, score each untreated-axis member by `LatentEndpointEiv` growth, cloglog mortality (offset ln `at_risk_y`) and Poisson ingrowth. w_m ∝ prior·exp(Σℓ) by log-sum-exp; other axes keep prior weights and are listed. **§14.8 removal rule:** net = survivor growth + ingrowth − mortality; plot-conditions with a `Removed` stem or `trtcd` 10 are excluded and counted. HOLDOUT-01 now cites `BD-846` | 440–443, 910, 1216–1226 | **New `BD-846`** (WP-05; deps `BD-161`, `BD-166`, `BD-169`; KAT Σℓ = (−10, −12) → w = (0.880797, 0.119203)). `BD-173`: `depends+ BD-846`, removal rule and operator named (799). It is a new bead because `BD-161` is at 954 chars | +537 |
| 4 | Row 9 (`BD-169`) | No variable re-selection criterion, no M-FIA height or ingrowth form, and no `SITREE` in the corpus | §14.1 *M-FIA form*: forward selection over 12 listed FVS-SN covariates plus `water_mm_y`, scored by county-blocked 5-fold CV NLL with the one-SE rule (ties by list order). Height: Wykoff `ĥ(D) = 4.5 + exp(b_0 + b_1/(D + 1))`, fit to `FiaSiteTree` and measured heights, with HTG = ĥ(D_1) − ĥ(D_0). Ingrowth: Poisson per plot-condition with offset ln(remper_y·condprop), entering at the training-median DBH with TPA 6.018046. `FiaSiteTree` (SITREE SPCD, DIA, HT, AGEDIA) is added to the corpus | 433–439, 813 | `BD-169` done_when rewritten (750) | +731 |
| 5 | Row 11 (`BD-168`) | The four FS-04 probes had no DGP, replicate count or pass rule, and μ = 0 was impossible under the lognormal latent | 100 replicates each, Philox suffix `/fs04-<name>`. (1) `DDS_5* ≡ 0` hurdle point mass: `HurdleCensoredEiv` passes iff 5-y ΔDBH ≤ 0.05 in, and `PositiveOnlyFoil` must show a mean ≥ 0.15 in (exact 0.2076). (2) `β_0 = −2.4647` (0.05 in at the reference stem). (3) 20% of stems remeasured at 5.5 ft, taper −1%/ft (DESIGN), normalized by the taper card. (2) and (3) pass iff W_g ≤ 9.7156. (4) Informative mortality `−0.5·η/0.30` is diagnostic only. PASS = main DGP and probes 1–3, each ≥ 90/100. P = 0.994 per criterion, 0.982 jointly | 1172–1198 | `BD-168` done_when rewritten (760; keeps `232Fb`) | +402 |
| 6 | Row 12 (`BD-177`) | Probe 1's world noise was unstated (P = 0.961 implies σ ≈ 0.092). The done_when required probe-3 recovery, which OPEN-GROW-15's default excludes | One sealed world with per-stand log residual SD σ = 0.0918 (DESIGN); P = 2Φ(0.03√n/σ) − 1 = 0.961 / 0.856. The refusal probes run 10/10 planted cases each. Probe 3's recovery half is logged outside PASS under OPEN-GROW-15's refusal-only default | 1253–1261 | `BD-177` done_when rewritten (464) | +167 |
| 7 | Row 13, §16 side (D4) | M1 G-SEP-1 needed the M2 `RowCheckReceipt` | INV-SCHED-7: before the M2 shared-row checker, G-SEP-1 returns only `not_certified` (`BD-197`); `BD-354` tests the tight-but-feasible pass at M2 | 1960–1962 | `BD-354` takes the G-SEP-1 tight-but-feasible pass, with an every-draw `BD-351` `RowCheckReceipt` (665) | +145 |
| 8 | Row 17 (`BD-470`) | The BET-LB-1 FS-2 trial had no workload, event driver or counting rule | §13.8 *Workload (DESIGN)*: replay the basket's last 30 complete mirrored years of event layers (FMT-CORPUS-1) as simulated years 1–30. Sources: LCMS fast loss and MTBS for FS-1 and ORCoast; BC Cutblocks/RESULTS and NBAC for BCCrown. One source record is one event and at most one `LandbaseAmendment`, never batched (a yearly batch caps a 10,000-ac basket at 1/yr, so the falsifier could never fire). Only recompiling ops count; `AddOpening`/`ReclassifyOpening` over existing atoms are appends. Rate = amendments ÷ (30 × area/10,000 ac); latency = max per-tile recompile time | 346–353 | `BD-146` (M2 FS-1) and `BD-470` (M3 FS-2) cite the §13.8 workload | +574 |
| 9 | Row 20, P3A ADRs (D6) | 7 stripped ADRs and 1 borderline (`ADR-LB-01`); `ADR-REG-04`'s *Why* was 10 words | One short reason per rejected alternative. R5 text was restored where it existed (`ADR-REG-03`, `-04`, `-05`, `ADR-GROW-02`, `-03`, `-05`, `ADR-SCHED-06`); new short reasons elsewhere (`ADR-LB-01` items 1–2, `ADR-REG-03` items 2–3, `ADR-REG-04` item 3, `ADR-REG-05` item 2, `ADR-GROW-02` item 2, `ADR-GROW-05` item 1, `ADR-SCHED-06` item 3). `ADR-REG-04`'s *Why* now has R5's two sentences with evidence (X-B2-7) | 34, 499, 513, 535, 1464, 1476, 1491, 1821 | — | +791 |
| 10 | `verb.order` schedule check (`BD-361`/`BD-364`, D5) | `BD-361` runs `fforest schedule check`, but its registering bead `BD-364` was not an ancestor; registration sat in the e2e bead | **New `BD-845`** (WP-11, deps only `BD-329` and `BD-350`) registers the six §16.7 rows, with parity. `BD-364` loses its registration sentence (no "regist" left) and gains `depends+ BD-845`; `BD-361` gains `depends+ BD-845`. Only `BD-361`, `BD-364` and `BD-845` name a schedule verb | — | new `BD-845` (366); `BD-364` (525); `BD-361` | 0 |
| 11 | Size (§5): duplicate restatements removed, one canonical statement kept | — | Removed restatements: §13.10 sub-cell bullet (ADR-LB-01 is canonical); "Growth family" REF-716 sentence (§14.6); §14.1 foil and removal-year restatements (INV-GROW-18, §14.4 `CensoringRecord`); §14.8 weather "Pipeline & split" (§14.4 DTO comments, HOLDOUT-01 freeze); `BET-GROW-6` bead range; ADR-SCHED-02 legal-rows bullet (merged into INV-SCHED-3 with "priced"); CHECK-01 FS-01 list (now cites GATE-LB-04); ADR-GROW-03 "join on r" sentence (its *Why* and *Rejected* keep it); §16.10 legal non-claim shortened to cite §15.10 | 383, 416–432, 513, 880, 1288–1290, 1356, 1952, 2020–2024, 2087 | — | −1,146 |

**Sweep (defect classes of the rows above, in my parts):**
- **ADR reasons.** All 32 P3A ADR *Rejected* clauses were screened; every item now carries a reason.
  - ADR-SCHED-02's "Model II awaits OPEN-SCHED-3" is a deferral whose reason is in the bullet above it. I left it.
- **Verb names.** No other §13–§16 bead names a schedule verb.
- **ingest → main crossings.** The other §13/§14 S0 crossings already have formats (FMT-LB-1, FMT-BCCORPUS-1).
- **Fix found by the sweep.** `BD-151`'s title said "13 flux axes", against the 14 in ADR-GROW-02 and INV-GROW-10.

**Residuals (not fixed; for probe R8 or br elaboration):**
- `FiaTreeStatus` is shared with `BcPlotPairTree`, whose `prev_dbh` stays `Qty`. The §14.4 comment says BC rows carry
  no Ingrowth, but `BD-670` (WP-17, not mine) has no test that its reader refuses one.
- `BD-161` is still 954 characters, which is pre-existing.

## Handoffs

- **P5 (D3, INV-SUB-1):** the row `FIA pair corpus and hold-out manifest | ingest → main | FMT-FIAPAIR-1 | P3A §14`
  already appears in the assembled plan (P5A INV-SUB-1 table). P5B's `pair_corpora` comment and §33 text name
  FMT-FIAPAIR-1. That matches the single `derive_key("FMT-FIAPAIR-1")` defined here, so no action is needed.
- **Lead (App. H.2):** the H.2 row is generated from P3A's PART-REGISTERS. `gen_registers` reports 0 problems and the
  assembled H.2 shows `FMT-FIAPAIR-1 | `FiaPairCorpus` and `FiaHoldoutManifest` P-8 JSON, ingest → main (INV-SUB-1) |
  14.4`. No manual H.2 edit is needed.
- **P3B (D4):**
  - Their `BD-197` patch keeps M1 at `not_certified` and defers certified and tight-but-feasible cases to `BD-354`.
    That matches my `BD-354` patch and INV-SCHED-7 text.
  - `unmatched_volume`/`stranded_lots` are defined on their side (§17.7).
- **Lead (README interface rows):** none needed.
  - The only cross-WP edge added is `BD-845 → BD-329`, which D5 names (and `BD-364` already had).
  - Every other new edge stays inside WP-05 or WP-11.
- **Lead (`ancestry_allow.tsv`, `check_ownership_allow.tsv`):** no rows needed. The ancestry, edges and ownership
  checks are all 0 without allow rows.

## Checks

`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r8_P3A/verify` → **`VERIFY: clean`**.

| Check | Result |
|---|---|
| assemble --out / --check | problems=0 / problems=0 |
| gen_registers | problems=0 (H.2 carries FMT-FIAPAIR-1) |
| check_xrefs | xref problems=0 |
| repro (all r4–r8 scripts, appendix_d) | drift=0 everywhere; `r6_P3AC_checks.py` drift=0 including the 19 new `R8-P3A` checks |
| check_types | undefined=0 (in beads 0; in code 0) |
| gen_beads | 607 beads, 1937 edges, 0 cycles, 0 warnings |
| check_ancestry | candidates=0, ambiguous owners=0 |
| check_edges | candidates=0 (cite 0, ref 0, layer 0) |
| check_ownership | candidates=0 (crate 0, verb 0 incl. `verb.order`, registry 0, layer 0) |
| Other lanes' failures | none at run time |
| `P3A.md` bytes | 201,978 → 206,070 (+4,092 ≤ +4,096). By section: §13.3 +42, §13.8 +574, §13.10 −142, §14.1 +962, §14.3 +666, §14.4 +1,119, §14.5 +34, §14.8 +322, §15.3 +475, §16.3 +32, §16.5 +153, §16.8 −196, §16.10 −51, registers +102 |
| Bead files | `patches_R8_P3A.tsv` 7,729 B (20 rows); `beads_R8_P3A.tsv` 1,399 B (2 beads) |
| done_when ≤ 800 | all 16 touched or new beads (max 800, `BD-163`) |
| Lines ≤ 118, backtick spans | 0 lines over 118 in `P3A.md`; every non-fence line has an even backtick count |

**New derived numbers** (all in `checks_r8_p3a()`):
- σ = 0.0918 → P = 0.96125 at n = 40 and 0.85612 at n = 20.
- β_0 = −2.4647, with a ΔDBH round trip of 0.05 in.
- Exact foil mean 0.20759 in, against a continuous 0.7979σ_Y of 0.1724 (σ_Y = 0.21602); the 0.05 in bound is 17.9 SE.
- P(≥ 90/100 | 0.9545) = 0.99412, and its cube is 0.98246.
- The three rule-4 KATs and the 289 evaluations needed at |K| = 8.
- Log-sum-exp weights (0.880797, 0.119203).
- The yearly-batch rate cap of 1 (10,000 ac) and 0.1 (100,000 ac).

R8 LANE P3A DONE planning/reviews/R8_lane_P3A.md
