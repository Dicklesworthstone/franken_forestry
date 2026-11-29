# Task: integrate the R4 P3A review

Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md.

- **Review:** planning/reviews/R4_cod_P3A.md (GPT). Its diffs are against planning/reviews/R4_inputs/R4_P3A.md, an
  extract of planning/snapshots/plan_R4_input.md.
- **Also apply** the items routed to P3A in every planning/reviews/R4_CROSS_PART_from_*.md that exists when you
  start, under the same re-derive and self-containment rules; one report row each.
- **Your file:** planning/plan_parts/P3A.md (§13–§16). Backup dir: $BUILD_SSD/tmp/r4p3a/pre/.
- **Repro script:** planning/repro/r4_p3a_checks.py: every number the review changes or adds, including t_table and
  the V_cont grid (§14.4, their fixture home), the FIA remeasurement estimator and GATE-GROW-FIAEST-01,
  GATE-REG-SEARCH-01, GATE-SCHED-YIELD-01, the KA-1a/KA-1b LEV fixtures (§15.1, their home), and R4_RULES §3 item 10
  (the $3.2 response-targeting share of the $5.2 class, with the thinning share so the two sum).
- **Lead rulings:**
  - §13: the NAD83↔WGS84 transform is either a pinned Helmert parameter set (with epoch and source) or a numeric
    identity tolerance with its justification; CellId, TileId and UnitId keep S0 homes in fforest-core::ids
    (route a missing P2 §8.4 S0-homes row to P2); UnitRef stays §13's spatial ref.
  - R4_RULES §3 item 14: UA-FSIM-QMC → UA-FSIM-13 everywhere in P3A. Item 16: INV-LB-4 and INV-GROW-8 apply and cite
    P2 INV-SUP-3, and do not restate it.
  - Fixture homes (R4_RULES §4): other sites cite the home and keep only the numbers they compute with.
- **Report:** planning/reviews/R4_P3A_integration.md. **DONE line:** `INTEGRATE R4-P3A DONE planning/reviews/R4_P3A_integration.md`
