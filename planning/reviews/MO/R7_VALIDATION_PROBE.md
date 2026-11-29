# Task: validation probe R7 (read-only)

Repeat the validation loop on the plan after rounds 6 and 7, with the method and verdict scales of
`planning/reviews/VALIDATION_PROBE_R5.md` (read its header, §2–§3 and §7–§9 first; skim its tables). You did not
write this plan. Do not read any R6 or R7 lane register or report (`planning/reviews/R6_register_*.md`,
`planning/reviews/R7_lane_*.md`) before your verdicts are recorded: grade the plan text, not claims about it.
`planning/reviews/R5_RULES.md` §4 gives the exit test; `planning/reviews/R7_RULES.md` §1 says why R6–R7 happened.

**Inputs (freeze them first):** assemble with `python3 -I planning/tools/assemble_plan.py --out
$BUILD_SSD/tmp/probe7/plan.md`, copy `planning/beads/beads.tsv` to `$BUILD_SSD/tmp/probe7/`,
and cite `plan:N` against that copy. Also read `planning/PLAN_SPINE.md`.

1. **Regression set.** Every bead R5 did not pass. R5 regression, not passing: BD-296, BD-489, BD-163, BD-235,
   BD-470, BD-015, BD-168, BD-219, BD-381, BD-484. R5 fresh, not passing: BD-035, BD-054, BD-080, BD-097, BD-173,
   BD-190, BD-199, BD-345, BD-385, BD-389, BD-395, BD-425, BD-430, BD-447, BD-472, BD-511, BD-516. Grade each
   again: R5 verdict against R7 verdict.
2. **Fresh sample.** Draw 20 beads and 12 ADRs uniformly with seed 20261201, excluding everything sampled in R2, R3,
   R4 or R5 (the four probe reports list theirs) and the regression set. Include beads created in R6–R7 (BD-600 and
   above) in the frame. Write pre-registered suspicions to `probe7/suspicions.md` after drawing and before reading
   any sampled bead's sections, then grade. Report the pass rate (Yes or Yes-with-gaps) with a 95% Wilson interval
   and the number of No beads.
3. **Self-containment:** for each sampled bead, could a fresh agent build and prove it from the bead plus the plan
   sections it cites, without asking a human? Name every load-bearing piece that must be invented. Check both ends
   of every interface the bead touches (producer type, consumer type, §31.5 layer, App. H row, both beads).
4. **DAG:** run `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/probe7/verify` (it runs
   every checker, including the new `check_ownership.py`); then, for each sampled bead, confirm by hand that every
   type, code, engine and verb its done_when needs is built by an ancestor in an allowed layer and milestone. The
   checkers are heuristics: say explicitly whether any defect you find is one `check_ownership.py` should have seen.
5. **Justification:** each sampled ADR has a Why with evidence and a Rejected alternative with a reason.
6. **Steady state:** run `python3 -I planning/tools/steady_state.py --old planning/snapshots/plan_after_R5.md --new
   <frozen plan> --out $BUILD_SSD/tmp/probe7/steady.md` and `python3 -I planning/tools/word_churn.py
   planning/snapshots/plan_after_R5.md <frozen plan>`; report both, with every section at ≥ 0.15 by words. R6
   integrated an external review, so large churn is expected; report it, and judge convergence on the bead sample.
7. **Verdict:** apply `R5_RULES.md` §4 (fresh pass rate and No count; churn reported) and say which band holds:
   converged, converging or not converging. If not converged, give a routing table by part (exact defects, plan
   lines), ranked by how many beads each defect blocks, and say which defect classes are new.

Rules: edit nothing except your own report and scratch; never delete any file. Scratch under
`$BUILD_SSD/tmp/probe7/`. Write `planning/reviews/VALIDATION_PROBE_R7.md`. DONE line:
`REVIEW PROBE7 DONE planning/reviews/VALIDATION_PROBE_R7.md`
