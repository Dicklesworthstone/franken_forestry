# Task: integrate the R4 P4 review

Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md.

- **Review:** planning/reviews/R4_agy_P4.md (Gemini; 13 changes C01–C13). Its diffs are against
  planning/reviews/R4_inputs/R4_P4.md, an extract of planning/snapshots/plan_R4_input.md.
- **Also apply** the items routed to P4 in planning/reviews/R4_CROSS_PART_from_lead.md and
  planning/reviews/R4_CROSS_PART_from_P3C.md (and any other R4_CROSS_PART_from_*.md that exists when you start),
  under the same re-derive and self-containment rules. Record each as its own row in your report.
- **Your file:** planning/plan_parts/P4.md (§27–§29). Backup dir: $BUILD_SSD/tmp/r4p4/pre/.
- **Repro script:** planning/repro/r4_p4_checks.py: the §27 power register under exact PairedT (n = 475/586/741/862
  claimed versus 473/583/737/857 at normal quantiles), every POSCTL/COST-01 number, the §27.15 factorial allocation
  and its variance denominator, and GATE-VALUE-01's PairedT n = 101 at paired SD 81.76 $/ac, $2.1/ac/yr, J = 8,
  α₁ = 0.025 (the lead text in §2 now cites §27.20 for it: make §27.20 state it).
- **Lead rulings:**
  - One test law per gate: where a gate uses PairedT, every n in the plan for that gate is the exact-t n.
  - Worlds are Sim, Replay, Shadow and Real (no Paper world). Shadow never executes effects (329); `--reserve`
    registers a recommendation.
  - Every verb a journey template uses must be in §29.4 and planning/reviews/R2_VERB_MAP.tsv; a new verb needs a
    §29.4 row and a VERB_MAP row (you may append to the TSV) with its owning section.
  - R4_RULES §4: P4 owns ADR-SURF-02, INV-AUTH-7 and OPEN-AUTH-10; ADR-GYM-10 becomes a retired alias citing P3C's
    ADR-RISK-01 (keep any Why that differs under ADR-RISK-01 by routing it to P3C in your cross-part file); keep
    `Disposition` (P2's investigation outcome becomes `CaseDisposition`).
- **Report:** planning/reviews/R4_P4_integration.md. **DONE line:** `INTEGRATE R4-P4 DONE planning/reviews/R4_P4_integration.md`
