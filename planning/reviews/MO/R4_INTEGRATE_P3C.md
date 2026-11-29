# Task: integrate the R4 P3C review

Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md.

- **Review:** planning/reviews/R4_agy_P3C.md (Gemini; 16 changes C01–C16, net −953 B). Its diffs are against
  planning/reviews/R4_inputs/R4_P3C.md, an extract of planning/snapshots/plan_R4_input.md.
- **Your file:** planning/plan_parts/P3C.md (§21–§25). Backup dir: $BUILD_SSD/tmp/r4p3c/pre/.
- **Repro script:** planning/repro/r4_p3c_checks.py: every tax known answer (§631(a)/(b), §611 depletion, §194,
  §1231, §857 distribution, TRS routing) in exact fractions; §22.4 paired-difference sizing (N_min, 903); any
  threshold the review sets (q_min = 0.5).
- **Facts from sibling repos are read-only:** `git -C ~/projects/franken_accounting show b91345bc:<path>`
  and `git -C ~/projects/frankensim show f2cc89fb85:<path>`; never read their working trees, never
  run cargo. Verify every FA fact C01 relies on (Unknown recovery, batch_key, FA exit 6 split, Reversal, --against)
  at b91345bc before applying it; an unverifiable FA fact becomes [U] with the command that would verify it.
- **Lead rulings:**
  - C11's retirement of ADR-FIELD-01 and INV-FIELD-1 follows R4_RULES §4 (retired alias line in the PART-REGISTERS
    block; text becomes a one-line cite of P5B ADR-DATA-09 / P4 INV-AUTH-7; differing Whys survive under the owner,
    which you route to P5B/P4 via your cross-part file).
  - INV-RISK-3 keeps only the risk specifics and cites P2 INV-CLAIM-2. ADR-RISK-01 stays P3C's (P4's ADR-GYM-10
    becomes the cite: route to P4).
  - C06's new KILL-CARB-RENDER needs a kills-register row with trigger, fallback and checked-at milestone.
- **Report:** planning/reviews/R4_P3C_integration.md. **DONE line:** `INTEGRATE R4-P3C DONE planning/reviews/R4_P3C_integration.md`
