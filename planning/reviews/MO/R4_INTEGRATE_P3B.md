# Task: integrate the R4 P3B review

Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md (rule 8: also apply items routed to P3B in every
planning/reviews/R4_CROSS_PART_from_*.md).

- **Review:** planning/reviews/R4_agy_P3B.md (Gemini). Diffs are against planning/reviews/R4_inputs/R4_P3B.md.
- **Your file:** planning/plan_parts/P3B.md (§17–§20, §26). Backup dir: $BUILD_SSD/tmp/r4p3bi/pre/.
- **Repro script:** planning/repro/r4_p3b_checks.py: every number the review changes, GATE-MKT-03's mismatch count
  under fixed λ = 1.8 (R4_RULES §3 item 11), §19.13's example, and FS-1 PV 73.048/77.335 with matched real/nominal
  bases (item 12).
- **Lead rulings:**
  - Item 12: derive FS-1 PV and the real/nominal matching in §20 with the repro script. If App. D.1 should carry the
    rows instead, route exact rows to the lead in your cross-part file.
  - G-SEP-1 states P3A's conditions (INV-SCHED-7/8) by citing §16.5. §26.11 builds the caller-side VoiProblem with
    `--cards`, `--ownership` and `--sizes`, each verb flag in P4 §29.4 / R2_VERB_MAP.tsv (append rows if new).
  - OPEN-MKT-2 is P3B's; P5B's OPEN-DATA-3 becomes its alias (route to P5B).
- **Report:** planning/reviews/R4_P3B_integration.md. **DONE line:** `INTEGRATE R4-P3B DONE planning/reviews/R4_P3B_integration.md`
