# Round-5 fix lane — common rules (lead)

You fix one lane of defects in the FrankenForestry plan (repo ~/projects/franken_forestry; planning
only, not a git repo; nothing is built). Your task message names your lane (A, B or C), pane and DONE line.

**Read first:** `planning/reviews/R5_RULES.md` (all of it, especially §5: your rows, names, parts, id range and the
lead decisions LD-1 to LD-4, which bind you), `planning/reviews/MO/R4_INTEGRATE_COMMON.md` (rules 1, 2, 5, 6 and 7
still apply), and in `planning/reviews/VALIDATION_PROBE_R4.md`: §1.4, §9.2 (your rows), §9.3, and the §4, §5, §7.3
and §7.4 entries for every bead your rows name. Then `planning/reviews/R5_inputs/R5_undefined_code_names.md` (your
lane's names).

**Work, in this order.**
1. **Rows.** For each of your §9.2 rows, highest rank first: confirm the defect in the current part files (line
   numbers in the probe refer to `planning/snapshots/plan_after_R4.md`), then fix it as the row says or better. Both
   ends together (LD-2): producer and consumer types, §31.5 layer edge, App. H rows, and the done_when and edges of
   every bead the row names, in the same pass. If you disagree with the probe's fix, make the smallest fix that
   closes the defect and say why in your report. A defect that needs the owner or an upstream repo becomes or
   updates an `OPEN-*` item with owner, default and due milestone.
2. **Names.** Define each of your lane's names once, in its owning section: a `struct`/`enum`/`type` line in the
   section's rust block, or a bold-lead definition, or replace it with the existing type it means (for example
   `GeomRef` → `FootprintRef`, as probe row 23 says). Lane B: build §12.4's typed-id table under LD-1.
3. **Sweep your defect classes.** For each row's defect class, search your own parts for the same defect elsewhere
   (probe §9.3 rules 1–2) and fix what you find; list each in the report as a sweep fix.

**Edits.** Edit only part files that hold your rows; another lane edits other sections of some of the same files
at the same time. So make small, exact edits; re-read the region right before each edit; never rewrite a whole
file, never run `sed -i` or a read-modify-write script over a part file. If an edit's old text is missing, re-read
and retry; never overwrite someone else's change. Bead changes go only in your `planning/beads/patches_R5_<lane>.tsv`
and new beads only in `planning/beads/beads_R5_<lane>.tsv` (LD-2; tab-separated, header row first). Never delete
any file. Back up the part files you will touch to `$BUILD_SSD/tmp/r5_<lane>/pre/` before your first edit.

**Repro.** Every number you add or change is re-derived by your new stdlib script
`planning/repro/r5_<lane>_checks.py` (seeded; prints `drift=0`; exit 8 on drift), as in R4.

**Checks** (run all before you finish; scratch dir `$BUILD_SSD/tmp/r5_<lane>/`):
`python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r5_<lane>/verify` runs everything.
Your lane is done when: assemble, registers and xrefs show 0 problems; `gen_beads` shows 0 cycles and 0 warnings;
none of your lane's names is still undefined in `check_types` (other lanes' names may still be pending); your repro
script shows drift=0; `check_ancestry` shows 0 candidates on the beads you touched. A failure in a part you did not
edit is reported, not fixed.

**Report** `planning/reviews/R5_lane_<lane>.md`:
- one table row per §9.2 row: disposition (fixed / fixed differently / OPEN), plan locations, bead patches and new
  beads, net bytes;
- one line per name: how it was defined, or what replaced it;
- sweep fixes;
- the checks table, with net bytes per part file (LD-4: at most +12 KB in all);
- anything that needs another lane or the lead.

When done, print exactly the DONE line in your task.
