# Task: R4 review of Part II (P2)

Read planning/reviews/R4_BRIEF.md first and follow it exactly (R4_RULES.md §2: each part is net zero bytes; pair
every addition with a cut of duplication or restatement). Chunk: planning/reviews/R4_inputs/R4_P2.md — Part II,
the epistemic core (§7 claims and evidence; §8 units, money, time; §9 support and reference classes; §10 forecast
registry, scores, monitors, honesty loop; §11 refusals and envelope; §12 ledger, CAS, certificates, determinism).
GPT reviewed it in R2 and Claude in R3. An earlier R4 attempt stopped unfinished; do not use its scratch.

Weight heavily:
1. §10.9 GATE-FCST-03, rebuilt in R3 around the registered capped block bet: n_req 329/394/624 for m_b = 1/2/4 at
   s/SD = 3; null alarm rates crossing 1.5% near ρ = 0.0017 (single sales) and 0.0068 (two-sale updates); the F-pivot
   ρ limit needing more than 40 quarters; months 16.7 and 23.0. Re-derive with your own script (do not reuse
   planning/repro/fcst03_registered_bet_check.py). Check that the gate is honest and cannot be gamed by the
   registrant's choice of m_b or span.
2. GATE-CAL-01 at R = 500 (pass probability 0.957, foil leg counted): exact binomial arithmetic.
3. P2 rows of VALIDATION_PROBE_R3.md §9: the FMT-CAS-1 grammar (chunking, fanout, root encoding, digest framing —
   two implementers must get identical bytes); the forecast settlement update unit, defined three ways (plan:1320,
   1482, 1589 of the R3 snapshot), and its receipt fields; the NL-10 vs G-WORLD join rule.
4. TYPES_R4.md rows first used in §7–§12 (e.g. SealedTruth, SealKey, KnowledgeState, RealizationSpaceId,
   OvenDryTons, LossSpan, QuestionId, SnapshotId, RecordTime, GateId, KillId, BeadId, HostId, OracleId, SectionRef):
   define each once, with fields, in its owning section, or show where it is defined.
5. R4_RULES §3 item 15 (P2 §10.6's investigation outcome → `CaseDisposition`; P4 keeps `Disposition`; give the
   exact renames) and item 16 (fuzz rule home is P2 INV-SUP-3); §4 merges P2 owns (INV-RISK-3 into INV-CLAIM-2;
   OPEN-FCST-1 into P4's OPEN-AUTH-10).

Write planning/reviews/R4_<you>_P2.md (you = agy or cod). Scratch under $BUILD_SSD/tmp/r4p2b/. Do not edit
plan or bead files. Never delete files. DONE line: `REVIEW R4-P2 DONE planning/reviews/R4_<you>_P2.md`
