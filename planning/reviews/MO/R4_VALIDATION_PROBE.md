# Task: validation probe R4 (read-only)

Repeat the planning-workflow validation loop on the plan after round 4, with the method and verdict scales of
planning/reviews/VALIDATION_PROBE_R3.md (read it first, in full). You did not write this plan. Do not read any R4
review or integration report before your verdicts are recorded: grade the plan text, not the claims about it.

**Inputs (freeze them first):** assemble with `python3 -I planning/tools/assemble_plan.py --out
$BUILD_SSD/tmp/probe4/plan.md`, copy planning/beads/beads.tsv to $BUILD_SSD/tmp/probe4/, and cite
`plan:N` against that copy. Also read planning/PLAN_SPINE.md, planning/reviews/R2_RULES.md §1–§2 and R3_RULES.md §3.

1. **Regression set.** The beads R3 graded Partly — BD-030, BD-061, BD-193, BD-211, BD-296, BD-431, BD-478, BD-489,
   BD-515 and BD-432 — and the ADRs graded Partial: ADR-CARB-05, ADR-GUARD-04, ADR-SURF-06. Grade each again,
   R3 verdict against R4 verdict.
2. **Fresh sample.** Draw 16 beads and 12 ADRs uniformly with seed 20261129, excluding everything sampled in R2 or
   R3 (both probes list theirs). Write your pre-registered suspicions to probe4/suspicions.md after drawing and
   before reading any sampled bead's sections, then grade. Report the pass rate with a 95% interval.
3. **Self-containment:** for each sampled bead, could a fresh agent build and prove it from the bead plus the plan
   sections it cites, without asking a human? Name every load-bearing piece that must be invented.
4. **DAG:** run `python3 -I planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md` and
   `python3 -I planning/beads/check_ancestry.py --plan <frozen plan>`; then, for each sampled bead, confirm by hand
   that every type, code or engine its done_when tests is built by an ancestor (the checker is a heuristic).
5. **Justification:** each sampled ADR has a Why with evidence and a Rejected alternative with a reason.
6. **Steady state:** run `python3 -I planning/tools/steady_state.py --old planning/snapshots/plan_after_R3.md --new
   <frozen plan> --out $BUILD_SSD/tmp/probe4/steady.md` and report it.
7. **Verdict:** is the plan ready for bead conversion? If not, give a routing table by part (exact defects, plan
   lines) for a round 5, ranked by how many beads each defect blocks.

Rules: edit nothing except your own report and scratch; never delete any file. Scratch under
$BUILD_SSD/tmp/probe4/. Write planning/reviews/VALIDATION_PROBE_R4.md. DONE line:
`REVIEW PROBE4 DONE planning/reviews/VALIDATION_PROBE_R4.md`
