# B3 lane WP-05b report

- **Lane:** WP-05b, the second half of WP-05. It covers the skill-test machinery and M1 growth gates, reconciliation, FIADB facts, regime types, compilation, legality, search, comparison, flips, KA, verbs, CONTRAST-01, L-07, the WP-05 exit and the M2 belief/cards crate moves.
- **Beads:** 22: BD-172 through BD-189, BD-780, BD-781, BD-846 and BD-885. WP-05a owns BD-150 to BD-171, and none of those beads was edited.
- **Plan:** `planning/snapshots/plan_final.md`, sha256 80d74cffead2d72132e3b0232f2f38863161f804b4b7ab445be6df5218b76523.
- **Scratch:** `$BUILD_SSD/tmp/brconv/b3/WP-05b/`. It holds:
  - the source descriptions (`<plan-id>.md`) and the built files (`out/<plan-id>.md`, `out/<plan-id>.acceptance.txt`);
  - the scripts `tools/build.py`, `tools/apply.py` and `tools/write_tsv.py`;
  - `summary.json`, `apply_log.json` and `check.md`.
- **Decision requests:** `planning/beads/br_lanes/B3_DECISIONS_WP-05b.tsv`, 22 rows (B3D-WP-05b-01 to -22).

## How the beads were applied

Every bead got a nine-heading description through `--description-file`. Its acceptance is the br acceptance text (the plan done_when) verbatim, followed by "Added by B3:" items. It was passed as a python argument list with no shell interpolation. Every br call used `--no-auto-import --no-auto-flush`.

Each bead got the label `b3`. The 20 beads that cite an OPEN-B3 request also got `open-b3`; BD-185 and BD-189 did not.

Before applying, `tools/build.py` checked each bead for:
- the nine headings, in order and unique;
- a size of 1,500–40,000 bytes;
- no pointer of the form "see/per/as in/cf. §N" outside Provenance;
- the plan sha in Provenance;
- the plan done_when contained in the built acceptance.

After applying, a re-read of every bead confirmed:
- the stored description and acceptance are byte-identical to the `out/` files;
- the labels are correct.

`br dep cycles` returns 0. No bead was split, deleted or closed, and no plan edge was removed.

## Beads

The "Tests named" column counts the named unit, property and gate tests, followed by the e2e script.

| br id | plan id | description bytes | tests named | edges added | splits | OPEN-B3 ids |
|---|---|---|---|---|---|---|
| ff-bd-172-r0ws | BD-172 | 12846 | 12; e2e/growth_skill.sh | — | — | 01, 02, 03, 04, 05 |
| ff-bd-173-cm9l | BD-173 | 10638 | 9; e2e/growth_holdout.sh | — | — | 07, 21 |
| ff-bd-174-lu8w | BD-174 | 8778 | 9; e2e/growth_skill_gate.sh | — | — | 01, 02, 04, 05, 06 |
| ff-bd-175-e1mu | BD-175 | 7412 | 7; e2e/growth_null.sh | — | — | 02, 04, 05 |
| ff-bd-176-nf0f | BD-176 | 7908 | 6; e2e/inventory_reconcile.sh | — | — | 09 |
| ff-bd-177-47tf | BD-177 | 6038 | 6; e2e/growth_recon.sh | — | — | 08 |
| ff-bd-178-lgtd | BD-178 | 5744 | 5; e2e/growth_cost.sh | — | — | 10 |
| ff-bd-179-bo80 | BD-179 | 6981 | 4; e2e/fiadb_facts.sh | — | — | 11 |
| ff-bd-180-npps | BD-180 | 11726 | 9; e2e/regime_verbs.sh | — | — | 12, 13 |
| ff-bd-181-cofc | BD-181 | 11820 | 10; e2e/regime_verbs.sh | — (gains dependent BD-182) | — | 12, 14 |
| ff-bd-182-hhlo | BD-182 | 6786 | 8; e2e/regime_legal.sh | BD-182 → BD-181 | — | 13, 14 |
| ff-bd-183-4phi | BD-183 | 8166 | 8; e2e/regime_search.sh | — | — | 15 |
| ff-bd-184-8poz | BD-184 | 9925 | 10; e2e/regime_verbs.sh | — | — | 16, 17 |
| ff-bd-185-0ui6 | BD-185 | 8238 | 13; e2e/regime_ka.sh | — | — | — |
| ff-bd-186-7wcc | BD-186 | 13840 | 18; e2e/growth_verbs.sh, e2e/regime_verbs.sh | — | — | 14, 15, 18 |
| ff-bd-187-m9a7 | BD-187 | 6926 | 7; e2e/growth_contrast_gate.sh | — | — | 14, 19 |
| ff-bd-188-nv6o | BD-188 | 7660 | 8; e2e/lift_l07.sh | — | — | 20, 22 |
| ff-bd-189-mlne | BD-189 | 6927 | 6; e2e/wp05_exit.sh | — | — | — |
| ff-bd-780-7s2u | BD-780 | 7105 | 6; e2e/belief_unlock.sh | — | — | 22 |
| ff-bd-781-aiuc | BD-781 | 7082 | 7; e2e/cards_unlock.sh | — | — | 22 |
| ff-bd-846-zrug | BD-846 | 10505 | 6; e2e/growth_fia_pair.sh | — | — | 21 |
| ff-bd-885-ty2w | BD-885 | 8035 | 7; e2e/growth_verbs.sh | — | — | 17 |

**Edge added:** `ff-bd-182-hhlo` → `ff-bd-181-cofc`. GATE-REG-LEGAL-01's missing-card family must return FFOREST-REF-143, which compilation (BD-181) raises, not the legality checker (BD-180). The edge stays within WP-05 and creates no cycle.

**Edges considered and not added:**
- BD-177 → BD-269 (sealed worlds) would create a cycle. It is filed as -08.
- BD-181 → BD-350 (§16.4 `ExecutableBaseline`) would create a cycle. It is filed as -12.
- BD-187 → BD-269 is allowed (M1 before M2, no cycle), but waits on -19.
- These are proposed in -22 and need interface naming:
  - BD-221 → BD-780 and BD-887 → BD-780;
  - BD-455 → BD-781 and BD-906 → BD-781;
  - BD-188 → BD-221.

  All five were checked cycle-free against beads.tsv.

## Decision requests (summary)

| id | kind | beads | gap |
|---|---|---|---|
| 01 | unpinned | 172, 174 | `Score` in `SkillTest` is undefined |
| 02 | producer | 172, 174, 175 | null cell keys (FiaPairCond lacks age and site class; BD-166) and the null's predictive law |
| 03 | layer | 172 (and BD-273) | the K1 CRPS/MAE home versus the K4 `fforest-verify::scores` |
| 04 | unpinned | 172, 174, 175 | the OPEN-GROW-12 decision-log location, the pre-2015 pilot, and the per-county reduction form |
| 05 | unpinned | 172, 174, 175 | the "training-selected" or frozen candidate rule |
| 06 | unpinned | 174 | the biases, inflation factor and seeds for planted cases (b) and (c) |
| 07 | unpinned | 173 | `T_cut`, the epoch_split.json fields, the ICC estimator, a short n_eff, and "horizon" |
| 08 | producer | 177 | the sealed world for RECON-01 (gym generator edge would cycle) |
| 09 | unpinned | 176 | "staged posterior under matching scope" and the `mill` chain link |
| 10 | unpinned | 178 | the COST-01b workload fixtures |
| 11 | unpinned | 179 | the fact-receipt format and home, and the SDI columns (engine pin shared with B3D-WP-03-14) |
| 12 | milestone | 180, 181 | the §16.4 `ExecutableBaseline`/`AnalyticalComparator` builder (BD-350, M2) is downstream |
| 13 | producer | 180, 182 | the rule-edition registry at M0–M1 (FMT-REQSET-1 is M2) and the KILL-REG-LEGAL library |
| 14 | unpinned | 181, 182, 186, 187 | the "stand type" key |
| 15 | contradiction | 183, 186 | `regime search` is async in §15.7 but missing from §29.7's async list |
| 16 | unpinned | 184 | the mechanism of "no LEV algebra in regime" |
| 17 | unpinned | 885, 184 | the ExactQty encoding of non-decimal flip margins, the unit, and the DocRef |
| 18 | unpinned | 186 | the FMT-VERBS-1 row values for the 21 forest verbs |
| 19 | unpinned | 187 | the CONTRAST-01 types, contrasts, mechanism assignment and pilot ρ |
| 20 | unpinned | 188 | the L-07 golden corpus and the "registered local acquisition fallback" |
| 21 | unpinned | 846, 173 | common support when M-FVS-SN refuses 700 (eco unit Unknown) |
| 22 | producer | 780, 781, 188 | ordering of the M2 module moves against WP-06/WP-14 writers and readers, and BD-188's need for BD-221 |

## Handoffs

- **WP-05a:**
  - -02: add the stand-age and site-class fields to `FiaPairCond` (BD-166, FMT-FIAPAIR-1).
  - -10: reuse BD-157's COST-01a fixture generator for COST-01b.
  - BD-185/BD-189 rely on BD-163 certification and BD-171 cards as written.
- **WP-06:**
  - -22: BD-221 (VOI engine) and BD-887 (portfolio) write into `fforest-growth::inventory`, which BD-780 moves at M2. BD-188's L-07 parity needs BD-221's `VoiProblem`/`VoiEstimate`. BD-228 (GATE-GROW-VOI-01) consumes the L-07 reference.
  - BD-185 shares cash identities with GATE-VAL-01 (BD-205).
  - BD-184 prices only through `ContrastEvaluator<Money>`.
- **WP-07:**
  - -08: RECON-01 cannot take a gym sealed world without a cycle.
  - -19: CONTRAST-01 may take its types from sealed worlds through BD-269.
- **WP-08:**
  - -03: the CRPS KAT bytes from BD-273 for the K1 parity golden.
  - BD-186's `forest growth forecast register` wraps BD-560 (through BD-299).
- **WP-09:**
  - -18: the FMT-VERBS-1 row values. The same pattern is in B3D-WP-01b-05 and B3D-WP-00-20.
  - BD-302's locked-name table must hold `forest inventory voi` before M2.
- **WP-11:** -12: BD-350 owns the §16.4 `ExecutableBaseline`/`AnalyticalComparator`, but BD-180/BD-181 need them at M1.
- **WP-14:** -22: BD-455 and BD-906 read the §32.5 card reader that BD-781 moves at M2.
- **WP-03:** BD-179 cites the shared engine pin B3D-WP-03-14.
- **WP-11 (BD-382, FMT-REQSET-1, M2):** -13: synthetic rule editions are needed at M0–M1, before FMT-REQSET-1 exists.
- **Lead / P4 plan edits:**
  - -15: add `regime search` to §29.7's async list.
  - -14: define "stand type".
  - -16: the no-LEV-algebra check mechanism.

## br_check result

`br sync --flush-only --json` exported 639 issues (`errors: []`).

`python3 -I planning/tools/br_check.py --workspace . --phase B3 --out $BUILD_SSD/tmp/brconv/b3/WP-05b/check.md` reported `br_check: problems=798 (structure 798); issues=639 tasks=618 plan_beads=618 phase=B3`. None of those problems is in this lane's beads:
- `check.md` lists no row for any of the 22 ids.
- br_check caps its notes at 400, so the same structure, fidelity and graph rules were re-run over the 22 ids alone against `.beads/issues.jsonl`. They returned 0 problems (headings, acceptance, pointers, size, done_when containment, plan edges, parent epic, dependents).
- The remaining structure problems belong to beads that other B3 lanes have not yet applied.
