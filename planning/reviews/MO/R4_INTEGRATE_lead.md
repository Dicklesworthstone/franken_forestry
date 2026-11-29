# Task: integrate the R4 lead review

Follow planning/reviews/MO/R4_INTEGRATE_COMMON.md.

- **Review:** planning/reviews/R4_cod_lead.md (GPT; 21 ranked changes, net −15,179 B). Its diffs are against
  planning/reviews/R4_inputs/R4_lead.md, an extract of planning/snapshots/plan_R4_input.md.
- **Your files:** planning/plan_parts/P01_lead.md (Part 0, Part I §1–§6), P6_lead.md (§35–§39), P7_lead.md
  (§40–§41), PA/PB/PC/PD/PG/PH/PI_*_lead.md (appendices A–D, G–I), and planning/tools/assemble_plan.py (generated
  indexes, §37 Checked at). Backup dir: $BUILD_SSD/tmp/r4lead/pre2/.
- **Repro script:** planning/repro/r4_lead_checks.py. Must independently reproduce at least: GATE-VALUE-01 exact
  PairedT joint lower bound 0.7855 at n = 99 and n = 101 reaching ≥ 0.804, marginal pass .258 at $0.7, futility
  bounds .877/.445/.075; GATE-OPEX-01 P(pass) .973/.061 at .35/.5, P(kill) .038/.886 at 1/1.3, gamma CV .3 ≈ .047.
- **Lead rulings:**
  - §2 BET rows keep claim, kill trigger with consequence, and gate (reject the one-clause compressions in changes
    1–2 that drop them; keep the review's corrected numbers).
  - Journeys A–D (§3) must run verbatim against the verb registry (P4 §29.4; planning/reviews/R2_VERB_MAP.tsv) and
    refusal tables. Apply journey fixes only where the verb or refusal exists; otherwise route to the owner.
  - PairedT and §27.20 belong to P4: route the n and test-law change there; the lead text cites §27.20.
- **Report:** planning/reviews/R4_lead_integration.md. **DONE line:** `INTEGRATE R4-LEAD DONE planning/reviews/R4_lead_integration.md`
