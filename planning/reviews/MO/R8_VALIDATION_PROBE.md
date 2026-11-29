# Task: validation probe R8 (read-only)

Repeat the validation loop on the plan after round 8. Use the method, verdict scales and report structure of
`planning/reviews/VALIDATION_PROBE_R7.md` (read its header, §1–§3 and §7–§9 first; skim its tables).

You did not write this plan. Until your verdicts are recorded, do not read:
- any R6, R7 or R8 lane register or report (`planning/reviews/R6_register_*.md`, `R7_lane_*.md`, `R7_probe_*.md`,
  `R8_lane_*.md`);
- `R6_AGREEMENT.md`;
- `planning/STATE.md`.

Grade the plan text, not claims about it. `planning/reviews/R5_RULES.md` §4 gives the exit test, and
`planning/reviews/R8_RULES.md` §1 says what round 8 targeted.

**Inputs (freeze them first).**
- Assemble with `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/probe8/plan.md`.
- Copy `planning/beads/beads.tsv` to `$BUILD_SSD/tmp/probe8/`.
- Cite `plan:N` against that copy. Also read `planning/PLAN_SPINE.md`.

1. **Regression set.** Grade each bead R7 did not pass, with its R7 verdict against your R8 verdict:
   - R7 fresh, not passing: BD-046, BD-081, BD-116, BD-166, BD-169, BD-177, BD-197, BD-210, BD-302, BD-400,
     BD-620.
   - R7 regression, Partly: BD-097, BD-163, BD-168, BD-173, BD-470, BD-484, BD-516.
   - Also re-check R7's three Partial ADRs: ADR-REG-04, ADR-SCOPE-03 and ADR-SUB-01.
2. **Fresh sample.** Draw 20 beads and 12 ADRs uniformly with seed 20261208.
   - Exclude everything sampled in R2, R3, R4, R5 or R7 (each probe report lists its sample) and the regression set.
   - Include beads created in R6–R8 (BD-600 and above) in the frame.
   - Write pre-registered suspicions to `probe8/suspicions.md` after drawing and before reading any sampled bead's
     sections. Then grade.
   - Report the pass rate (Yes or Yes-with-gaps) with a 95% Wilson interval, and the number of No beads.
3. **Self-containment.** For each sampled bead: could a fresh agent build and prove it from the bead plus the plan
   sections it cites, without asking a human?
   - Name every load-bearing piece that would have to be invented.
   - Check both ends of every interface the bead touches: producer type, consumer type, §31.5 layer, App. H row and
     both beads.
4. **DAG.** Run `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/probe8/verify`. It runs
   every checker, including `check_ownership.py` with its new `verb.order` rule. Then, for each sampled bead,
   confirm by hand that every type, code, engine and verb its done_when needs is built by an ancestor in an allowed
   layer and milestone. Say whether each defect you find is one a checker should have seen.
5. **Justification.** Each sampled ADR has a Why with evidence, and a Rejected alternative with a reason.
6. **Steady state.** Run `python3 -I planning/tools/steady_state.py --old planning/snapshots/plan_after_R7.md --new
   <frozen plan> --out $BUILD_SSD/tmp/probe8/steady.md` and `python3 -I planning/tools/word_churn.py
   planning/snapshots/plan_after_R7.md <frozen plan>`. Report both, with every section at ≥ 0.15 by words, and the
   prose size against the 1,040,000 B soft cap.
7. **Verdict.**
   - Apply `R5_RULES.md` §4 and say which band holds: converged, converging or not converging.
   - Also classify every remaining defect in a sampled bead as section-level or bead-local.
     - Section-level: a contradiction between plan sections, an engine or format with no owner, or a wrong
       milestone or layer.
     - Bead-local: a missing pinned value, field or test detail that the bead's own elaboration could add from text
       already in the plan.
   - If the plan has not converged, give a routing table by part, ranked by beads blocked.

**Rules.**
- Edit nothing except your own report and scratch, and never delete any file.
- Scratch goes under `$BUILD_SSD/tmp/probe8/`.
- Write `planning/reviews/VALIDATION_PROBE_R8.md`.
- DONE line: `REVIEW PROBE8 DONE planning/reviews/VALIDATION_PROBE_R8.md`
