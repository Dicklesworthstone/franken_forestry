# Task: integrate the R4 P2 review

Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md (rule 8: also apply items routed to P2 in every
planning/reviews/R4_CROSS_PART_from_*.md).

- **Review:** planning/reviews/R4_agy_P2.md (Gemini). Diffs are against planning/reviews/R4_inputs/R4_P2.md.
- **Your file:** planning/plan_parts/P2.md (§7–§12). Backup dir: $BUILD_SSD/tmp/r4p2i/pre/.
- **Repro script:** planning/repro/r4_p2_checks.py: GATE-FCST-03's registered capped block bet (n_req 329/394/624 for
  m_b = 1/2/4 at s/SD = 3; null alarm crossings near ρ = 0.0017 and 0.0068; months 16.7 and 23.0), GATE-CAL-01 at
  R = 500 (exact binomial; 0.957), and every number the review changes. If GATE-FCST-03 numbers change, list every
  other site (§2 BET-4, §36, §40.5, App. D.4–D.5) in your cross-part file for the lead.
- **Lead rulings:**
  - FMT-CAS-1 must be specified to the byte: chunking, fanout, node and root encoding, digest framing, and a golden
    vector small enough to check by hand. Two implementers must produce identical bytes.
  - One forecast settlement update unit, defined once in its owning § with its receipt fields; other sites cite it.
  - R4_RULES §3 item 15: rename P2's investigation outcome to `CaseDisposition` everywhere in P2 (P4 keeps
    `Disposition`); list bead text that names it under "Bead items for the lead". Item 16: INV-SUP-3 is the fuzz
    rule's home and cites neither INV-LB-4 nor INV-GROW-8.
  - R4_RULES §4: INV-CLAIM-2 is the general rule (P3C's INV-RISK-3 now cites it); OPEN-FCST-1 becomes a retired alias
    citing P4's OPEN-AUTH-10.
  - Add TileId to the §8.4 S0 homes table if it is missing.
- **Report:** planning/reviews/R4_P2_integration.md. **DONE line:** `INTEGRATE R4-P2 DONE planning/reviews/R4_P2_integration.md`
