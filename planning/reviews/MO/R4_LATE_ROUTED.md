# Task: apply late-routed R4 cross-part items

Integrators routed items to other parts in planning/reviews/R4_CROSS_PART_from_*.md (lead, P2, P3A, P3B, P3C, P4,
and PartV if present). Several files were written after the target part's integration had started, so some items
were never applied. Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md (re-derive every number; self-containment over
terseness; net ≤ 0 per part for the round counts the whole round, so small additions are fine where the part is
already negative; new lines ≤ 118 characters; no bead edits; never delete any file).

1. For every item addressed to one of **your target parts** (below), decide whether it is already applied: read the
   target's planning/reviews/R4_<part>_integration.md (lead: R4_lead_integration.md, including its §7) and the
   current part text. Applied → record "already applied (where)". Not applied → apply it if it is correct (verify
   verbs against P4 §29.4 and planning/reviews/R2_VERB_MAP.tsv, ids against the registers, numbers by your own
   script planning/repro/r4_late_<you>_checks.py), or reject it with the reason.
2. Bead consequences go under "Bead items for the lead" in your report.
3. Checks after your edits: `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/late_<you>/`
   — assemble, registers and xrefs must stay clean for your parts (an ancestry candidate count above 0 is expected
   until bead refresh pass 2; do not edit beads).

Write planning/reviews/R4_LATE_ROUTED_<you>.md (one row per item: source file, target, disposition, reason, bytes).
DONE line: `INTEGRATE R4-LATE-<YOU> DONE planning/reviews/R4_LATE_ROUTED_<you>.md`

**Split (two agents work at once on disjoint parts):**
- agy_1 → target parts **lead** (P01, P6, P7, App. A–D, G–I), **P2**, **P3C**. `<you>` = agy, `<YOU>` = AGY.
- cod_2 → target parts **P3A**, **P3B**, **P4**. `<you>` = cod, `<YOU>` = COD.
- Items for **P5A/P5B** are being handled by the Part V integrator now; leave them, but list any that its report
  (planning/reviews/R4_PartV_integration.md, when it exists) does not record.
