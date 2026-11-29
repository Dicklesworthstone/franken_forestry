# Task: bead refresh R4

Apply every bead-side consequence of round 4 to the bead sources, through the append-only mechanism, so the beads
match the integrated plan.

**Read first:** planning/beads/README.md; planning/reviews/BEADS_REFRESH_R3b.md (format and mechanism: field patches
appended to planning/beads/lead_patches.tsv with columns id, field, old, new, reason; `depends+` adds edges; new
beads are rows in the owning planning/beads/beads_WP-NN.tsv at free ids in the WP's range);
planning/reviews/BEADS_ANCESTRY_R4.md (the ancestry pass already applied: do not redo it).

**Inputs:** the "Bead items for the lead" sections of every planning/reviews/R4_*_integration.md (lead, P2, P3A,
P3B, P3C, P4, PartV), and every bead item in planning/reviews/R4_CROSS_PART_from_*.md.

1. Apply each item (done_when text, title, new or retired refusal codes, renamed types such as P2's
   `CaseDisposition`, new edges, new beads). For each, read the current plan text it depends on
   (assemble with `python3 -I planning/tools/assemble_plan.py --out $BUILD_SSD/tmp/br4/plan.md`).
2. Sweep all 505+ beads for stale references the integrations created: retired ids (tombstone rows in the plan's
   registers), renamed types, changed n or thresholds (for example GATE-VALUE-01's n = 101 and the §27.20 exact-t
   register), moved sections. One patch per stale bead.
3. Run `python3 -I planning/tools/check_types.py --plan $BUILD_SSD/tmp/br4/plan.md` and fix every
   undefined name that appears only in bead text (rename to the plan's defined name, or route a missing definition
   to the lead in your report).
4. After each batch: `python3 -I planning/beads/assemble_beads.py planning/beads`; `python3 -I
   planning/beads/gen_beads.py planning/beads --p7 planning/plan_parts/P7_lead.md` (exit 0, 0 warnings, 0 cycles);
   `python3 -I planning/beads/check_ancestry.py --plan $BUILD_SSD/tmp/br4/plan.md` (0 candidates: decide
   new ones by edge or reviewed allow row, as in BEADS_ANCESTRY_R4.md); `python3 -I planning/tools/assemble_plan.py
   --check` (problems=0).

Rules: never delete any file; do not edit plan parts, P7_lead.md, gate_beads.tsv or README.md (route needed changes
to the lead in your report). Scratch under $BUILD_SSD/tmp/br4/. Write planning/reviews/BEADS_REFRESH_R4.md
(items applied by source, sweep results, final checker outputs, lead items). DONE line:
`BEADS R4 DONE planning/reviews/BEADS_REFRESH_R4.md`

## Two passes (lead)

- **Pass 1 (now):** inputs are only the lead, P2, P3C and P4 integration reports and R4_CROSS_PART_from_lead/P2/P3C/
  P4.md bead items. P3A, P3B and Part V are still being integrated: do not sweep beads whose sections are §13–§20,
  §26 or §30–§34 except for items in your inputs; their checker candidates may be transient. Write
  planning/reviews/BEADS_REFRESH_R4a.md and print `BEADS R4A DONE planning/reviews/BEADS_REFRESH_R4a.md`.
- **Pass 2 (after the last integration):** the remaining reports and the full sweep and checks above; write
  planning/reviews/BEADS_REFRESH_R4b.md and print `BEADS R4B DONE planning/reviews/BEADS_REFRESH_R4b.md`.
