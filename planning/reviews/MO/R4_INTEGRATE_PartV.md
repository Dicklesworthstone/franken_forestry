# Task: integrate the R4 Part V review

Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md (rule 8: also apply items routed to P5A or P5B in every
planning/reviews/R4_CROSS_PART_from_*.md).

- **Review:** planning/reviews/R4_agy_PartV.md (Gemini). Diffs are against planning/reviews/R4_inputs/R4_PartV.md.
- **Your files:** planning/plan_parts/P5A.md (§30–§32) and P5B.md (§33–§34, Appendices E–F). Backup dir:
  $BUILD_SSD/tmp/r4p5i/pre/.
- **Repro script:** planning/repro/r4_p5_checks.py: every number the review changes, and a re-check of every
  sibling-repo FACT the review touches, read-only: `git -C ~/projects/<repo> show <rev>:<path>` and
  `git -C … grep <pattern> <rev>` (FrankenSim read pin f2cc89fb85, FA b91345bc). Never read working trees; never run
  cargo. A fact you cannot confirm at its pin is not applied as FACT; mark it [U] with the command that would
  confirm it.
- **Public-data facts** (Appendix E, §33): apply an endpoint, licence, cadence or suppression change only if the
  review cites a source you can open; otherwise mark it [U]. Never send personal data in any request.
- **Lead rulings:**
  - §31.5's layer table includes the M2–M4 crates, ordered regime < schedule < value.
  - §30.6 P-8 canonical JSON is specified completely enough to build: key order, number and string forms, Unicode
    normalisation (or its absence), whitespace, and a golden vector.
  - R4_RULES §3 item 14 (UA-FSIM-QMC → UA-FSIM-13); §4: P5A owns ADR-SURF-07 (ADR-SCOPE-02 becomes its alias), P5B
    owns ADR-DATA-09 (P3C's ADR-FIELD-01 is already retired to it), ADR-SUB-05 cites P4's ADR-SURF-02.
- **Report:** planning/reviews/R4_PartV_integration.md. **DONE line:** `INTEGRATE R4-PARTV DONE planning/reviews/R4_PartV_integration.md`
