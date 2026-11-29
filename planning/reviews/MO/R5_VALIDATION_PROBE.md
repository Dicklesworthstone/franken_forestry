# Task: validation probe R5 (read-only)

Repeat the validation loop on the plan after round 5, with the method and verdict scales of
`planning/reviews/VALIDATION_PROBE_R4.md` (read its method sections first; skim its findings). You did not write
this plan. Do not read any R5 lane report (`planning/reviews/R5_lane_*.md`) or `R5_inputs/` before your verdicts are
recorded: grade the plan text, not the claims about it. `planning/reviews/R5_RULES.md` §4 gives the exit test.

**Inputs (freeze them first):** assemble with `python3 -I planning/tools/assemble_plan.py --out
$BUILD_SSD/tmp/probe5/plan.md`, copy `planning/beads/beads.tsv` to `$BUILD_SSD/tmp/probe5/`, and
cite `plan:N` against that copy. Also read `planning/PLAN_SPINE.md`.

1. **Regression set.** Every bead R4 did not pass: BD-030, BD-211, BD-296, BD-489, BD-515 (R4 regression, Partly);
   BD-163, BD-235, BD-356, BD-470 (R4 fresh, No); BD-015, BD-025, BD-086, BD-087, BD-106, BD-168, BD-219, BD-381,
   BD-407, BD-484 (R4 fresh, Partly). Grade each again: R4 verdict against R5 verdict.
2. **Fresh sample.** Draw 20 beads and 12 ADRs uniformly with seed 20261130, excluding everything sampled in R2, R3
   or R4 (the three probe reports list theirs). Write your pre-registered suspicions to `probe5/suspicions.md` after
   drawing and before reading any sampled bead's sections, then grade. Report the pass rate (Yes or Yes-with-gaps)
   with a 95% Wilson interval and the number of No beads.
3. **Self-containment:** for each sampled bead, could a fresh agent build and prove it from the bead plus the plan
   sections it cites, without asking a human? Name every load-bearing piece that must be invented. Check both ends
   of every interface the bead touches (producer type, consumer type, §31.5 layer, App. H row, both beads).
4. **DAG:** run `python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md`,
   `python3 -I planning/beads/check_ancestry.py --plan <frozen plan>`, `python3 -I planning/beads/check_edges.py
   --plan <frozen plan>` and `python3 -I planning/tools/check_types.py --plan <frozen plan>`; then, for each sampled
   bead, confirm by hand that every type, code, engine and verb its done_when needs is built by an ancestor in an
   allowed layer and milestone (the checkers are heuristics).
5. **Justification:** each sampled ADR has a Why with evidence and a Rejected alternative with a reason.
6. **Steady state:** run `python3 -I planning/tools/steady_state.py --old planning/snapshots/plan_after_R4.md --new
   <frozen plan> --out $BUILD_SSD/tmp/probe5/steady.md` and `python3 -I planning/tools/word_churn.py
   planning/snapshots/plan_after_R4.md <frozen plan>`; report both, with every section at ≥ 0.15 by words.
7. **Verdict:** apply `R5_RULES.md` §4 exactly (word churn and every-section bound; fresh pass rate and No count) and
   say which band holds: converged, converging or not converging. If not converged, give a routing table by part
   (exact defects, plan lines), ranked by how many beads each defect blocks, and say which defects are new in R5.

Rules: edit nothing except your own report and scratch; never delete any file. Scratch under
`$BUILD_SSD/tmp/probe5/`. Write `planning/reviews/VALIDATION_PROBE_R5.md`. DONE line:
`REVIEW PROBE5 DONE planning/reviews/VALIDATION_PROBE_R5.md`
