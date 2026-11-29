# R7 addendum: open R5 probe rows in P3A and P3C (lead, 2026-11-28)

Repo `~/projects/franken_forestry` (planning only: no git, no cargo). Read `planning/reviews/R7_RULES.md`,
`planning/reviews/MO/R5_FIX_LANE.md` (Edits, Repro and Checks rules) and the rows below in
`planning/reviews/VALIDATION_PROBE_R5.md` §9.2, plus the probe's per-bead findings for each bead (§4 regression table
and §5 fresh table). An independent probe found these defects in the plan after round 5. Rounds 6 and 7 changed the
plan since, so re-check each defect against the current part file first; some parts may already be fixed.

| Lane | File you own | Rows (beads) |
|---|---|---|
| P3A-PROBE | `planning/plan_parts/P3A.md` | 9 (BD-173), 10 (BD-168), 11 (BD-163), 25 (BD-472) |
| P3C-PROBE | `planning/plan_parts/P3C.md` | 18 (BD-385), 24 (BD-489) |

Rules:
- Edit only your file, your repro script and your bead files: `planning/beads/patches_R7_<LANE>.tsv` (new file; same
  columns as `planning/beads/patches_R7_P3AC.tsv`: id, field, old, new, reason) and, only if a new bead is truly
  needed, `planning/beads/beads_R7_<LANE>.tsv` with ids BD-782–BD-789 (P3A-PROBE) or BD-807–BD-809 (P3C-PROBE).
  Never delete any file; use Python for in-place edits; scratch under
  `$BUILD_SSD/tmp/r7_<LANE>/`, never `/tmp`.
- Fix both ends together (governing text, type or fixture, and the bead's done_when). Pin every number a fixture
  needs; a bead must be buildable without asking a human. Keep each touched done_when ≤ 800 characters, lines
  ≤ 118 characters, no split backtick spans, and the claim labels.
- Extend `planning/repro/r6_P3AC_checks.py` only by appending a clearly separated section for any new number.
- Finish with `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r7_<LANE>/verify`; it must
  print `VERIFY: clean` (the ownership checker is now required, so no new unregistered verb, unowned format,
  unschemaed registry or cross-layer field may appear).
- Write `planning/reviews/R7_probe_<LANE>.md`: one row per probe row (defect as found, current status before your
  edit, fix, locations, beads, net bytes), then the checks table. Then print exactly `R7 <LANE> DONE` with your lane
  name, for example `R7 P3A-PROBE DONE`.
