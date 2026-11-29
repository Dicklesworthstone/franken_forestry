# Review round 4 — rules (lead)

R2_RULES §1–§3 and §5, and R3_RULES §1–§6, still bind. This file adds the round-4 size rule, the rulings on the
drift that DEDUP_R4 found, and the round-4 scope.

## 1. Where round 3 left the plan

- **Snapshot.** `planning/snapshots/plan_after_R3.md`.
- **Churn against R2: 0.266.** The worst section was 0.654 (`STEADY_STATE_R3.md`), so the verdict is STRUCTURAL.
  That was expected: R3 rewrote every ADR *Why* and made beads self-contained.
- **The R4 de-duplication pass is applied.** It made 230 part findings from DEDUP_R4.md; finding P6-08 was
  rejected, so §39.2 keeps the owner-facing Decision and Default columns. It also applied tool options T1–T3:
  - a compact ADR index in §0.6;
  - a compact OPEN index in §39.3;
  - a "Checked at" column in §37, which replaces the per-milestone kill lists in §40.

  T4 was rejected: §36 keeps its threshold column, as the one table where an agent sees every gate's pass rule.
- **Prose is about 1,001 KB and 11,238 lines.** The parts were backed up before the pass, in the session
  scratchpad under `pre_dedup_r4/`.

## 2. Size in round 4

- **Net zero per part.** Every addition is paid for by a cut in the same part. The cut comes from duplication,
  history or restatement; the content §1 protects is never cut. Report net bytes. A part may exceed zero only for a
  correctness fix, and must name it.
- The 11,000-line soft cap is retired. Bytes measure content; lines measure wrapping. The 1,000,000 B prose soft
  cap stands.

## 3. Rulings on the DEDUP_R4 §3 drift items still open

| # | Ruling | Owner in R4 |
|---|---|---|
| 9 | §40.2 governs milestone dates. ADR-LB-03 now says "by month 3 (§40.2)". | Done (lead) |
| 10 | No contradiction if the $3.2/ac/yr is response targeting's share of the uncalibrated class's $5.2. §15.1 must say so, and give the thinning share so that the two sum. Otherwise, fix whichever number is wrong. | P3A |
| 11 | GATE-MKT-03's "≥ 13 informative mismatches" is wrong under ADR-FCST-06's fixed λ = 1.8. Eight consecutive mismatches cross 100 at K = 5 (1.9⁷ = 89.4, 1.9⁸ = 169.8). Restate it from the §10.3 rule and re-derive it. | P3B |
| 12 | §20.1 and §20.3 cite App. D.1 for FS-1 PV 73.048/77.335 and for matched real/nominal bases, but D.1 holds neither. Either derive both in §20 with a repro script, or add them to D.1 with `appendix_d.py` checks. P3B chooses and the lead accepts. | P3B (+ lead if D.1) |
| 13 | There is one FrankenSim read pin, P5A §31.3's `f2cc89fb85`. P3C §21.3 re-reads its fs-atmo fact at that pin (`git -C ../frankensim show f2cc89fb85:<path>`) and cites P5A's pin. If the fact differs at the pin, P3C records the difference as an upstream ask. | P3C |
| 14 | UA-FSIM-QMC is renamed UA-FSIM-13 (§34.4) in P3A and P5A. | P3A, P5A |
| 15 | P4 keeps `Disposition`, the confirmation outcome used on receipts. P2 §10.6's investigation outcome is renamed `CaseDisposition` everywhere, beads included. | P2 (+ bead refresh) |
| 16 | The fuzz rule's home is P2 INV-SUP-3, the general support rule. P3A INV-LB-4 and INV-GROW-8 apply it and cite it; INV-SUP-3 cites neither back. | P2, P3A |

## 4. DEDUP_R4 §4 deferred items

- **Two registered ids for one decision.** The section that owns the concept (spine §S8) keeps the id. The other id
  becomes a retired alias line in its PART-REGISTERS block, and its text becomes a one-line cite. Where the two
  *Why*s differ, both survive under the owner's id. The pairs, and the owner of each:
  - ADR-RISK-01 / ADR-GYM-10: P3C owns the hazard generator. P4 keeps the gym-world use as a cite.
  - ADR-FIELD-01 / ADR-DATA-09: P5B owns quarantine and dialects.
  - ADR-SUB-05 / ADR-SURF-02: P4 owns the agent surface. P5A cites it for the closure fact.
  - ADR-SURF-07 / ADR-SCOPE-02: P5A owns the milestone allowlist.
  - INV-FIELD-1 / INV-AUTH-7: P4 owns the authority boundary.
  - INV-RISK-3 / INV-CLAIM-2: P2 owns the general rule. P3C cites it and keeps only the risk specifics.
  - OPEN-MKT-2 / OPEN-DATA-3: P3B owns the trade-remedy market question.
  - OPEN-FCST-1 / OPEN-AUTH-10: P4 owns the external witness.
- **Fixture homes.**
  - KA-1a/KA-1b LEV values live in §15.1.
  - `t_table` and the V_cont grid live in §14.4.
  - Every other site cites the home and keeps only the numbers it computes with.
- **ADJ tags.** A tag that is an ADR's only anchor stays (spine §S6). Others go.
- **Empty "x.2 Verdicts on method" stubs.** They stay, to avoid renumbering.

## 5. Round-4 scope

R4 reviews are full-chunk reviews like R3, with the shared brief (`R4_BRIEF.md`), which adds three things.
- **Correctness of the new R3 text.** New text is where new bugs live. Re-derive every R3-added number and check
  every R3-added type against its uses in other parts. The high-churn sections (`STEADY_STATE_R3.md`) are §2,
  §25, §14, §16, §34, §3, §10, §13, §15, §20 and §23.
- **Inputs to cover.** The R4 inputs below are known defects to fix:
  - the "Routing by part" rows of `VALIDATION_PROBE_R3.md`;
  - the round-4 items in `R3_RECONCILE.md`;
  - §3 and §4 of this file.
- **Rotation.** Each chunk goes to a model family that has not reviewed it in R2 or R3, where one is available.

## 6. Round-4 assignments (lead)

Prior reviewers by chunk: lead cc→agy; P2 cod→cc; P3A cc→cc; P3B agy→cc; P3C cc→cod; P4 cod→cc; Part V cc→cod.

| Chunk | R4 reviewer | Rotation |
|---|---|---|
| lead | cod_1 | new family |
| P3C | agy_1 | new family |
| P2 | Claude subagent | repeat of R3's family: only two non-Claude panes. P2's numbers are re-derived by independent script, not by reuse of R3's repro |
| Part V | Claude subagent | repeat of R2's family, same reason; sibling facts are re-read at their pins |
| P3A | cod_1, after lead | new family (cc reviewed it twice) |
| P4 | agy_1, after P3C | new family |
| P3B | agy_1 (both GPT panes busy) | differs from R3 (Claude); repeats R2 (Gemini) |
| Bead ancestry | agy_2 (`BEADS_ANCESTRY_R4.md`), after the Claude subagent stopped at its weekly limit | not a review |
| Part V integration | agy_2, same family as its reviewer (both GPT panes busy) | mitigated: every sibling fact re-read at its pin, every data-source change needs an openable source, lead re-checks |
