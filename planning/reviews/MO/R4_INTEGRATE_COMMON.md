# Round-4 integration — common rules (lead)

You integrate one R4 review into the plan's source part files (planning/plan_parts/). The project is planning-only and
not a git repo; nothing is built. Read first: planning/reviews/R3_RULES.md (rule order correctness >
self-containment > justification > size; §1 protected content), planning/reviews/R4_RULES.md (§2: each part's net
change ≤ 0 bytes), planning/reviews/R4_BRIEF.md, and one earlier integration report for format
(planning/reviews/R3_P3C_integration.md).

1. **Re-derive every number before applying it.** Write a new stdlib, seeded repro script (named in your task) that
   reproduces each number you apply, independently of the reviewer's script. A number that does not reproduce is
   not applied; record it as rejected with your value.
2. **Self-containment beats terseness.** Reject or soften a compression that leaves a passage unable to stand alone
   (a reader must still get the claim, the rule, its trigger and consequence, and where it is checked). Find bytes
   in duplication, history and restatement instead.
3. **Edit only your part's files.** A change another part owns goes to your own file
   `planning/reviews/R4_CROSS_PART_from_<yourpart>.md`: owning part, exact proposed text, why.
4. **No bead edits.** Do not edit planning/beads/ files. List bead consequences (done_when text, new or retired
   codes, edges) in your report under "Bead items for the lead". `assemble_plan.py` regenerates beads.tsv from the
   bead sources; running it is fine.
5. **Generated blocks** (`<!-- GEN:… -->`) come from registers: edit the PART-REGISTERS block in the owning part or
   planning/tools/assemble_plan.py, never the generated text.
6. **Line width.** New lines ≤ 118 characters; wrap prose without splitting a backtick span.
7. **Backups and safety.** Before your first edit, copy your part files to the backup directory named in your task.
   Never delete any file. Another integrator is editing a different part at the same time: if a check fails in a
   part you did not edit, report it and do not fix it.

8. **Routed items.** Apply the items routed to your part in every `planning/reviews/R4_CROSS_PART_from_*.md` that
   exists when you start (re-derive and self-containment rules apply); one report row each, citing the file.

**Checks** (all must pass for your part):
- `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` → problems=0
- `python3 -I planning/tools/assemble_plan.py --check` → problems=0
- assemble to your scratch dir, then `python3 -I planning/tools/check_xrefs.py --plan <assembled>` → 0
- `python3 -I planning/tools/check_types.py --plan <assembled>` → report the count (98 at R4 start); your part's
  undefined names must not rise, and should fall where the review defines types
- your repro script → drift=0 (and `planning/repro/appendix_d.py` if App. D or §2 numbers change)

**Report** `planning/reviews/R4_<part>_integration.md`: per change — disposition (applied / applied with changes /
rejected), reason, net bytes per part file; the checks table; cross-part items routed; bead items for the lead; any
number that failed to reproduce. When done print exactly the DONE line named in your task.
