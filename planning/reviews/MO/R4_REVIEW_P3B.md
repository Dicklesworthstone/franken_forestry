# Task: R4 review of Part III-B (P3B)

Read planning/reviews/R4_BRIEF.md first and follow it exactly (R4_RULES.md §2: net zero bytes). Chunk:
planning/reviews/R4_inputs/R4_P3B.md — Part III-B (§17 contracts, merchandising, logging, roads; §18–§20 markets,
mills, sale design, value and objective; §26 decisions and VOI). Gemini reviewed it in R2 and Claude in R3.

Weight heavily:
1. R3-added numbers and types, re-derived with your own script (do not reuse planning/repro/p3b_r3_arith.py);
   §20 churn was high.
2. R4_RULES §3 item 11: GATE-MKT-03's "≥ 13 informative mismatches" under ADR-FCST-06's fixed λ = 1.8 (eight
   consecutive mismatches cross 100 at K = 5); restate from the §10.3 rule and re-derive. Item 12: §20.1/§20.3 cite
   App. D.1 for FS-1 PV 73.048/77.335 and matched real/nominal bases, which D.1 lacks — derive them in §20 with a
   repro script, or propose D.1 rows (lead). Also the §19.13 mismatch example and its 540 vs P2's 546 sales.
3. Carried items (R3_RECONCILE "Carried to round 4"): G-SEP-1 takes §16.5's conditions (INV-SCHED-7/8); §26.11
   builds the caller-side VoiProblem with --cards, --ownership, --sizes; §20.3's $1.67 carry-timing gap; NB-1's fnx
   check scoped to MinCostWelfare (FF-NX-00 admits the dispatch consumer; the bypass fixture expects zero traded
   flow); the class-4 road input home (§17.5).
4. P3B rows of VALIDATION_PROBE_R3.md §9: haul-leg and freight types, AuctionKind, the M2→M4 CandidateId link;
   TYPES_R4.md rows first used in §17–§20 and §26; R4_RULES §4: P3B owns OPEN-MKT-2 (OPEN-DATA-3 becomes its cite).

Write planning/reviews/R4_<you>_P3B.md. Scratch under $BUILD_SSD/tmp/r4p3b/. Do not edit plan or bead
files. Never delete files. DONE line: `REVIEW R4-P3B DONE planning/reviews/R4_<you>_P3B.md`
