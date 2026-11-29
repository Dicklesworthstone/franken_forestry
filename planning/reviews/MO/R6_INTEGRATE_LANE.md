# Round-6 integration lane — common rules (lead)

You integrate part of an external deep review into the FrankenForestry plan (repo
~/projects/franken_forestry; planning only, not a git repo; nothing is built). Your task message
names your lane, pane and DONE line.

**Read first:** `planning/reviews/R6_RULES.md` (all of it: your items in §4 and the binding lead decisions LD6-1 to
LD6-10), `planning/reviews/MO/R5_FIX_LANE.md` (its Edits, Repro and Checks rules apply unchanged, with R6 file
names), then, in `planning/reviews/external/FRANKEN_FORESTRY_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md`, the full
text of every item in your lane plus the review's front matter (lines 1–103) and its "What should be preserved" /
A16 lists. `planning/reviews/external/OWNER_SUMMARY.md` restates the owner's priorities.

**For each item, in the review's priority order (Foundation first):**
1. **Verify.** Find the text the item criticises in the current part files (the review cites the R4 plan's line
   numbers: `planning/snapshots/plan_after_R4.md`). Round 5 changed many sections, so the defect may be gone or
   moved. Re-derive every counterexample and number the item relies on in your repro script before acting.
2. **Integrate.** Change the governing text, its types, its acceptance rows and known-answer fixtures, and every
   bead that tests the old statement, in the same pass (R5 LD-2: both ends together; otherwise the tests keep
   enforcing the old error). Prefer the review's acceptance cases as the new fixtures. New capability needs its
   owner section, types, refusal codes (App. I ranges), registry rows (App. H) and beads (your id range).
3. **Record** one row in `planning/reviews/R6_register_<lane>.md`: item, disposition (`Applied`, `Applied
   differently`, `Already addressed`, `Rejected`), plan locations, bead patches and new beads, net bytes, and your
   agreement (wholeheartedly / somewhat / disagree) with one sentence of reason. `Rejected` needs evidence that the
   claim is wrong, and the plan still records the consideration.

**Writing.** Keep the plan's conventions: claim labels (FACT, DESIGN, HYPOTHESIS, TARGET, OPEN, [U],
DERIVATION); new or changed ADRs have Decision, Why (with evidence) and Rejected; new guards state the failure they
prevent and the capability they enable (ADR-CHARTER-01); register new ids in the owning part's PART-REGISTERS
block; new OPEN items have owner, default and due milestone; new lines ≤ 118 characters, never splitting a
backtick span; cite dated external sources with their date. Do not weaken a passing guard unless an item shows it
enforces a wrong statement; then replace it with the correct statement and its test.

**Budget** (LD6-10) and **checks**: as R5 (`verify_all.py` clean at the end, your repro script
`planning/repro/r6_<lane>_checks.py` at drift=0, no new undefined names, 0 ancestry and edge candidates on your
beads). A check failing because of another lane's unfinished work is reported, not fixed.

**Report** `planning/reviews/R6_register_<lane>.md` (the register above, then the checks table, net bytes per part
file, and items for another lane or the lead). When done, print exactly the DONE line in your task.
