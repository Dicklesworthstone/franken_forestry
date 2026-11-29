# R9 lane P3A report (P3A §13–16)

Scope: probe R8 §9.3 rows 7 (`BD-163`), 8 (`BD-168`), 9 (`BD-157` per D5; `BD-169`), 11 (`BD-173`), 12 (§15.4 side of
D6), 17 (D10) and 19 (`BD-470`), plus two lead hand-offs (`§32.5 downstream`; the §16.4 research-columns bullet).
Files: `planning/plan_parts/P3A.md`; `planning/beads/beads_R9_P3A.tsv` (new `BD-885`, `BD-886`, `BD-887`);
`planning/beads/patches_R9_P3A.tsv` (24 rows); `planning/repro/r9_P3A_checks.py` (new, seeded stdlib, `drift=0`).
The pre-edit copy is `$BUILD_SSD/tmp/r9_P3A/pre/P3A.md`.

**Bytes.** P3A.md 206,070 → 209,067 (**+2,997 B**, under the +3 KB cap). The growth is paid for by removing
restatements whose canonical copy sits elsewhere: −768 B in rows S1–S9, plus −222 B (row 7) and −46 B (row 11).
The new non-prose files are beads_R9_P3A.tsv 2,682 B, patches_R9_P3A.tsv 9,336 B and r9_P3A_checks.py 15,087 B.

**Row 7, one-line justification.** The fix extends `StepOverride` and K1 computes the flips, because only the K1
growth step computes p_mort and DDS, so a K2 bisection in `BD-184` would still need the same hook.

## 1. Items

| Row | Defect | Fix | Locations | Beads | Net B |
|---|---|---|---|---|---:|
| 7 (`BD-163`) | ADR-GROW-04's Indeterminate branch named "flip margins for mortality multiplier k\*, response band…", which did not match the §14.4 `FlipAxis` values. No bead or text said how a `ContrastFlip` margin is computed: no grid, no bisection rule, no margin or bound definition, and no hook for moving mortality or accretion. §15.4 kept a second bisection on [0.1, 10] in K2. | Single fix: K1 computes every flip. `StepOverride` gains `mortality_scale` k (p_mort → 1 − (1 − p_mort)^k) and `accretion_shift` a (DDS → a·DDS). Its default (None, [], 1, 1) is never hashed, and members apply only the axes they own. A new §14.4 comment fixes the grids: k and a on 9 reciprocal-symmetric points, and λ = j/8 over all applied bands, with x0 = 1, 1, 1/2. Each axis is moved with the others at default. The nearest sign change is found with 40 halvings, and margin = default-side end − x0. With no sign change, margin = nearer edge − x0, and \|margin\| = ceiling means no flip inside. bound = `Bounded{\|edge − x0\| that side, §14.4}` and p is `NotStated`. ADR-GROW-04 now says "one `ContrastFlip` per `FlipAxis`: `MortalityScale` k, `ResponseEdge` λ and `AccretionShift` a (climate acts through a)". The §15.4 comment now says MortalityK and ResponseBand copy the K1 flips and are never re-bisected; the old K2 bisect comment is removed. KATs: g = k − 0.452 gives margin −0.548 with ceiling 9/10; g = a − 1.7 gives 0.7 with ceiling 1; no flip gives (−9/10, 9/10). | §14.3 ADR-GROW-04; §14.4 `StepOverride`, `FlipAxis`/`ContrastFlip` comment; §15.4 flip comment | New `BD-885` (WP-05, M1; depends `BD-163`, `BD-154`, `BD-169`, `BD-170`; `BD-189 depends+ BD-885`). Hooks: `BD-151`, `BD-154` (`mfvssn_flip_hooks`), `BD-170` (`climate_flip_hook`). `BD-163`: ContrastFlip moves to `BD-885`. `BD-184` `*`: copies the K1 flips (789 chars). | +345 (+58 +124 +385 −222) |
| 8 (`BD-168`) | GATE-GROW-RECOVER-01 probe (1) runs `HurdleCensoredEiv`, but §14.1 did not define it, `GrowthEstimatorKind` did not list it and `BD-167` did not build it. The pass arithmetic did not separate the criteria. | §14.1 Conditional BA now gives the endpoint scoring for both EIV forms: Φ((o + h − D\*)/σ) − Φ((o − h − D\*)/σ), with σ = `meas_sd` and h = `rounding`/2, under quadrature over D_0\* and the latent residual. `HurdleCensoredEiv` puts mass 1 − π on `DDS_5* = 0` and π on the `LatentEndpointEiv` law, and scores ΔDBH as π̂·E[ΔD\* \| DDS_5\* > 0]. `GrowthEstimatorKind` gains `HurdleCensoredEiv { meas_sd, rounding }`. RECOVER-01's arithmetic: probe (1)'s 0.05 in bound is 17.9 SE (σ_Y = 0.2160 at 6,000 stems), so it passes with P ≈ 1; P = 0.994 per Wald criterion and 0.982 over main and probes 2–3. | §14.1 Conditional BA; §14.4 `GrowthEstimatorKind`; §14.8 RECOVER-01 | `BD-167` `*`: builds `HurdleCensoredEiv` with `hurdle_zero_mass_recovers` (796). `BD-168` `*`: names the estimator and the corrected arithmetic (795). | +467 |
| 9a (`BD-157`, D5) | M0's GATE-GROW-COST-01a timed c_buck and t_table on the §17.4 DP, which `BD-192` builds in K2 at M1. KILL-GROW-COST's M1 evaluation had no producer. | COST-01a (2)–(3) now time a `fforest-growth` bench port of §14.1's X-B2-1 synthetic DP (no K2 import), filed as synthetic. `BD-886` re-times them on §17.4's DP at M1. KILL-GROW-COST names `BD-886` for the M1 trigger. | §14.8 COST-01a, KILL-GROW-COST | `BD-157` `*` (637). New `BD-886` (WP-06, M1; depends `BD-192`, `BD-189`; `BD-229 depends+ BD-886`). It carries `kill_grow_cost_inequality_exact`: 220.7 ns at c_buck 2.0 µs, and 17.45 core-h at 100 ns. | +105 |
| 9b (`BD-169`) | The M-FIA form ran one selection across all sub-models. The mortality and ingrowth covariates were unstated, and height had b_0 "linear in the selected terms", which site trees lack. | Each sub-model now runs its own forward selection by CV NLL with the one-SE rule. Growth (`LatentEndpointEiv` ln(DDS)) and cloglog mortality choose from the 12 terms. Ingrowth (Poisson, with offset) uses condition terms only. Height (Wykoff) is unselected, with b_0 linear in the slope terms, eco unit and `water_mm_y`. `FiaSiteTree`s share these with measured heights, since site trees nest in `FiaPairCond`/`FiaPairRow`. | §14.1 M-FIA form | `BD-169` `*`: `mfia_selection_per_submodel`, `mfia_ingrowth_condition_terms`, `mfia_height_site_tree_design`; applies the `StepOverride` hooks (794). | +227 |
| 11 (`BD-173`) | The family posterior's 80% interval was undefined: nothing said whether it came from 64 world draws or from a mixture. `BD-173` had no edge to the inflation owner `BD-172`. | §14.1 FIA-pair: member m predicts N(μ_m, (k_m·σ̂_m)²), with k_m bisected to 80% coverage, out-of-fold for `M-FIA` and on all pairs for `M-FVS-SN` (`BD-172`). The interval is the 10th–90th percentile of Σ w_m·N(μ_m, (k_m·σ̂_m)²), bisected on that CDF and never taken from the 64 draws. KAT: w = (0.880797, 0.119203), μ = (0, 2), sd 1 gives [−1.2084, 1.8060], against a single-Normal q90 of 1.2816. The Conditional BA inflation sentence moves here, and HOLDOUT-01 cites §14.1 for the members. | §14.1 Conditional BA, FIA-pair; §14.8 HOLDOUT-01 | `BD-172`: k_m per member (713). `BD-846` `*`: mixture interval and `fia_pair_mixture_interval` (790), plus `depends+ BD-172`. `BD-173`: `depends+ BD-172` and "§14.1 mixture-interval posterior" (791). | +237 (+366 −83 −46) |
| 12 (§15.4 side, D6) | `Action::FuelTreatment` was a production action, and `crew_cap: ResourceId` named a K3 schedule id. §16.4 said nothing about research columns. | `FuelTreatmentKind`/`FuelTreatmentSpec` move to the end of the §15.4 fence under `fforest-slice::fuel` (`experimental/`, `BD-691`). They are not an `Action`, there is no FMT-REGIME-1 change, and `crew_cap` is `ContractorId` (S0, §12.4). `§32.5 downstream` appears twice again (lead hand-off 1). New §16.4 **Research columns** bullet (lead/PL hand-off): treated and untreated `UnitColumn`s on one `RegimeId`, told apart by `policy` digest; no row kind is added. | §15.4 fence; §16.4 | `BD-691`: 2 substring patches ("In experimental/ (fforest-slice::fuel; no Action variant, FMT-REGIME-1 unchanged), implement…", P3BC's H1; and "crew_cap: S0 ContractorId"). P3BC's two substitutions and the `BD-499` edge still apply after them (760). | +335 (+45 +290) |
| 17 (D10) | §14.7 handled one measurement. It had no budgeted set, no two-stage choice and no exact oracle, so PL's `BD-638` (§5.3 C) had no engine, fixtures or mill-scale repair row to run. | New §14.7 types `VoiPortfolio` (≤ 8 menu rows, budget, two_stage) and `VoiPortfolioEstimate`. New **Measurement portfolio** bullet: S₁ now and S₂(y₁) ⊆ menu ∖ S₁, within budget on every path. net = App. D.9 EVSI + delay − c(S₁) − E[c(S₂)]. Rows correlate only through the world draw. All S₁ share one outer roster, and S₂ is chosen per draw by an inner 256-draw estimate. A policy wins only with a 2.576·SE paired lead, else `Indeterminate`. GATE-GROW-VOI-01 gains (7), six fixtures with exact optima: nets 30, 6, 14, 26, 70 and 9. P6 is §5.3 C's mill-scale repair, as FMT-MEAS-1 row `scale-check` (`Design::Scale` test load on `ObsBiasDraw.scale_mc`). Its value path is the settlement choice: lump 970 against pay-as-cut 1000·v·(1 + b). Knowing b = 0 switches to pay-as-cut, so EVSI is 15, against 4.6 for a re-cruise of v; net 9. The optima lead every other feasible policy by ≥ 7 paired SE at n = 4,096 (minimum z = 7.14, P4). | §14.7 fence, VOI bullets; §14.8 GATE-GROW-VOI-01 | New `BD-887` (WP-06, M2; depends `BD-221`): engine, exact rational oracle, `scale-check` row, `portfolio_oracle_p1_p6`, `portfolio_engine_matches_oracle`, `portfolio_budget_every_path`. `BD-228`: (7), plus `depends+ BD-887`; PL relies on this edge for `BD-638` → `BD-348` → `BD-228` → `BD-887`. | +1,798 |
| 19 (`BD-470`) | §13.4 did not say when an event compiles `RefineFace` and when it emits `ConservativeEnvelope`. BET-LB-1 did not define an LCMS "source event". | §13.4: compile `RefineFace`; emit `ConservativeEnvelope` only when `area_slack_cm2` ≤ 1/100 of the exact footprint area (DESIGN; `BD-140`). BET-LB-1: an LCMS record is one 8-connected annual fast-loss patch of ≥ 5 pixels (0.45 ha, 1.11 ac); smaller patches are dropped and counted. MTBS, NBAC and Cutblocks records are their polygons. Only recompiling ops count; `AddOpening`/`ReclassifyOpening` and §13.4 envelopes are appends. | §13.4 atoms; §13.8 BET-LB-1 | `BD-140`: `refine_when_slack_over_1pct` (546). `BD-146`: `lcms_patch_records` (575). `BD-470`: reuses `BD-146`'s record rule and harness (711). | +251 |
| S1 | ADR-GROW-03 restated §14.1's 99.9% / 89.3% common-mode shares. | Cites §14.1 and X-B2-5; the numbers stay in §14.1. | §14.3 | — | −34 |
| S2 | §14.4 Cost's "Reference i = 1" bullet restated P4's 13.62 core-h (§27.20 table) and 2.47 core-h (§27.14). | Removed; the Actor bullet cites §27.20. | §14.4 | — | −148 |
| S3 | FS-18 restated §24.4 `TrialDesignSpec`'s designs (paired, cluster_rct, staggered, factorial). | Points to §24.4; the interference channels (pests, water, markets, fire) are kept. | §14.7 | — | −94 |
| S4 | COST-01b restated §14.4's 0.3072 core-s and 2.7 s. | "*Arithmetic:* §14.4 Cost." | §14.8 | — | −45 |
| S5 | BET-GROW-6 restated the §14.4 bench module list. | Cites `run_pnwbc_bench`. | §14.9 | — | −103 |
| S6 | The §16.4 steep-ground and FS-2 bullets restated OPEN-LB-3's 350/500/700‰ thresholds, the `UnitColumn.system` fence comment, the `138` subgrid rule and the `Assumed` label. | Each is now stated once; the class ranges and every refusal code stay. | §16.4 | — | −225 |
| S7 | GATE-SCHED-SOLVE-01 restated ADR-SCHED-03's 120 s / 2 GiB. | Cites ADR-SCHED-03. | §16.8 | — | −38 |
| S8 | OPEN-SCHED-1 restated ADR-SCHED-03's ≤ 250 / ≤ 50 block caps. | Cites ADR-SCHED-03. | §16.9 | — | −35 |
| S9 | OPEN-SCHED-4 restated the two §16.4 edition ids. | "(both pinned in §16.4)". | §16.9 | — | −46 |

Inside the rows, three more restatements were removed: COST-01a (2)'s t_buck = t_step derivation (§14.4), the
`(P3B §26.11)` in VOI *Inputs*, and HOLDOUT-01's member list. Two cuts I made mid-round turned out to have no other
home, and both are restored: KILL-GROW-COST's "234.8 ns at d = 0.05" and FS-18's spillover channels.

## 2. D0: requirements added, with their producers

| # | Requirement (consumer) | Producer, and where it is extended |
|---|---|---|
| 1 | `StepOverride.mortality_scale` and `accretion_shift`, default identity (§14.4; `BD-885`) | `BD-151` (trait, default (None, [], 1, 1) bit-identical) — patched |
| 2 | Members apply the hooks on the axes they own (`BD-885`) | `BD-154` M-FVS-SN (`mfvssn_flip_hooks`), `BD-169` M-FIA, `BD-170` Climate (`climate_flip_hook`) — patched; all are deps of `BD-885` |
| 3 | K1 `ContrastFlip` per `FlipAxis` (ADR-GROW-04; §15.4 `BD-184`) | New `BD-885`, an ancestor of `BD-184` (via `BD-189`) |
| 4 | `HurdleCensoredEiv` (RECOVER-01 probe 1; `BD-168`) | `BD-167` (patched); an ancestor of `BD-168` |
| 5 | X-B2-1 synthetic K1 bench port (COST-01a, M0) | `BD-157` builds and times it (patched) |
| 6 | KILL-GROW-COST M1 evaluation on the §17.4 DP (§14.8; P3B §17.4 Cost) | New `BD-886` (depends `BD-192` for the DP, and `BD-189`; closes under `BD-229`) |
| 7 | Per-member inflation k_m (FIA-pair interval; SKILL-01) | `BD-172` (patched); an ancestor of `BD-846` and `BD-173` through the new edges |
| 8 | Mixture 80% interval (HOLDOUT-01; `BD-173`) | `BD-846` (patched); an ancestor of `BD-173` |
| 9 | `VoiPortfolio` engine, exact oracle, §14.8 (7) fixtures (`BD-228`; PL `BD-638`) | New `BD-887` (depends `BD-221`); `BD-228 depends+ BD-887` |
| 10 | FMT-MEAS-1 row `scale-check` (§14.8 P6; `BD-638`) | `BD-887` registers it; `ObsBiasDraw.scale_mc` and `Design::Scale` already exist in §14.4 (`BD-161`, an ancestor of `BD-887`) |
| 11 | §13.4 `RefineFace`/`ConservativeEnvelope` rule (BET-LB-1; `BD-146`, `BD-470`) | `BD-140` (patched); an ancestor of `BD-146` |
| 12 | LCMS/MTBS/NBAC/Cutblocks source records (BET-LB-1 `BD-146`; FS-2 `BD-470`) | `BD-146` harness (patched); `BD-470` reuses it (patched); `BD-146` is an ancestor of `BD-470` |
| 13 | `fforest-slice::fuel` types in `experimental/` (P3BC §21.5 `BD-895`; PL `BD-643`) | `BD-691` (patched); an ancestor of `BD-895` |
| 14 | `ContractorId` as an S0 id (`FuelTreatmentSpec.crew_cap`) | Existing: §12.4 `BD-030`, an ancestor of `BD-691`. No change |
| 15 | Site-tree slope, aspect, eco unit and `water_mm_y` (M-FIA height b_0) | Existing: `FiaSiteTree` nests in `FiaPairCond` (slope, aspect) inside `FiaPairRow` (`eco_unit`, `water_mm_y`), from `BD-166`, an ancestor of `BD-169`. No change |
| 16 | Research columns (§16.4 bullet; §5.3 H `BD-643`) | Existing `UnitColumn` (`policy` digest); no new row kind or producer |

## 3. Handoffs

**H1 → lead.** App. H / FMT-MEAS-1: `registries/measurements.toml` gains the row `scale-check` (`Design::Scale`
certified test load observing `ObsBiasDraw.scale_mc`, $6), registered by `BD-887`. If App. H lists FMT-MEAS-1 rows,
the exact text is: "`scale-check` | Design::Scale certified test load; observes ObsBiasDraw.scale_mc; $6 | BD-887".
`planning/repro/r9_P3A_checks.py` is already in `planning/repro/`, and verify_all runs it.

**H2 → PL. None open.** `BD-638`'s done_when matches §14.8 (7) and the `scale-check` row. The
`BD-228 → BD-887` edge is kept, as PL asked. PL's §16.4 bullet is applied, tightened only in wording.

**H3 → P3BC. None open.** P3BC H1 is done: `BD-691` begins "In experimental/ (fforest-slice::fuel; no Action variant,
FMT-REGIME-1 unchanged), implement §15.4 FuelTreatmentKind". The patch is a substring patch, so P3BC's smoke-fixture and
`BD-895` substitutions still apply after it; they are checked on the assembled text. P3BC H2 is done: P3B §17.4
Cost already matches §14.8, and `BD-886`'s done_when cites that note. P3C no longer says `Action::FuelTreatment`
(grep finds none).

## 4. Checks

| Check | Result |
|---|---|
| `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r9_P3A/verify` | **VERIFY: clean** at 00:43. Assemble, `--check`, registers and xrefs: 0 problems. All 24 repro scripts (r4–r9 and appendix_d): drift=0. check_types: undefined=0. gen_beads: 618 beads, 1983 edges, 0 cycles, 0 warnings. check_ancestry, check_edges and check_ownership: 0 candidates. |
| Failures I caused mid-round and cleared | (a) `r6_P3AC_checks.py`: `§32.5 downstream` count (lead hand-off 1; restored to 2). (b) `r6_P3AC_checks.py`: pinned `` `BD-160`/`BD-169`/`BD-846` `` in HOLDOUT-01, dropped by a dedup and restored. (c) Ancestry and layer candidates: backticked `ContrastFlip`/`FlipAxis` in `BD-885`'s title made it their owner (unbackticked), and `VoiPortfolio` was read as K2 until the title named `fforest-growth::inventory`. (d) The §41.2 warning on PL's direct `BD-638 → BD-887`, which PL then dropped. |
| `python3 -I planning/repro/r9_P3A_checks.py` | drift=0, exit 0, 0.4 s. Row 7: grids, the 3 KATs. Row 8: 0.216025, 17.9 SE, (0.994, 0.982). Row 11: w1 0.880797, q10 −1.208418, q90 1.806017, single q90 1.281552. Row 17: P1–P6 optima, nets and runner-ups, z ≥ 7 each (P2 7.39, P4 7.14), P6 EVSI (15, 23/5), P4 EVSI (20, 20, 28). Row 19: (0.45 ha, 1.11 ac). |
| done_when lengths (≤ 800) | BD-885 748, BD-886 681, BD-887 733; BD-140 546, BD-146 575, BD-151 797, BD-154 796, BD-157 637, BD-163 786, BD-167 796, BD-168 795, BD-169 794, BD-170 533, BD-172 713, BD-173 791, BD-184 789, BD-228 713, BD-470 711, BD-691 760, BD-846 790. No double quotes in either TSV. |
| Cross-WP depends | `BD-885`: WP-05 to WP-05 only. `BD-886`: `BD-192` (WP-06) and the `BD-189` exit. `BD-887`: `BD-221` (WP-06). `BD-189`/`BD-229` gain edges from their own WP's new bead. |
| Bead patch collisions | P3BC patches `BD-691` after mine; both of its substitutions still match. PL adds `BD-638 depends+ BD-348` and `BD-691 depends+ BD-499`. No other lane patches a bead I patch. |
| Prose lines > 118, split backtick spans, list-marker line starts | None in my edits (the edit helper refuses overlong lines and re-wraps only at spaces outside backtick spans). |
| Bytes | P3A.md 206,070 → 209,067 (+2,997). New files: beads_R9_P3A.tsv 2,682, patches_R9_P3A.tsv 9,336, r9_P3A_checks.py 15,087. |
