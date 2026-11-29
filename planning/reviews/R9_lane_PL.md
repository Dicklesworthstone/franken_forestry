# R9 lane PL report

Lane PL owns `plan_parts/P01_lead.md` (§0–6), `P6_lead.md` (§35–39) and `P7_lead.md` (§40–42). The bead changes
are in `planning/beads/patches_R9_PL.tsv` (20 patches). There is no `beads_R9_PL.tsv`, because ids BD-910–914 were
not needed. The patches apply last, after LEAD, P2, P3A, P3BC, P4 and P5.

## 1. Items

| Row | Defect | Fix | Locations | Beads | Net bytes |
|---|---|---|---|---|---|
| 1 (D14, BD-623) | `partners.toml` had no `dependents`. "Late" was undefined. The planted late-agreement fixture sat in BD-627 (a later WP-00 bead). The clock had no milestone. | Added `dependents = [...]`, which holds bead or capability ids; a capability id resolves through the new capabilities.toml `beads` key. `lead_time_days` is now [p50, p90] in calendar days. The clock is stated once, in §40.8: each agreement is a `partner`-class node with `legal` edges, its duration is lognormal, and it is **late** when unratified `lead_time_days[1]` days after `requested`, after which it is redrawn conditional on the elapsed days and the report gives each dependent's P90 shift. §40.2 names it as an M0 deliverable. The §41.2 schedule model is now lognormal with legal edges. check-partners gains the `dependents` and p50 ≤ p90 rules. The fixture `late_agreement_moves_p90` moved to BD-620. | P7 §40.2, §40.8 (clock, check-partners, schema), §41.2; P01 §5.3 capabilities schema | BD-620 (title, done_when), BD-623, BD-627, BD-645; BD-330 depends+ BD-623 (M0) | P7 +831, P01 +107 = +938 |
| 3 (D4, §36.1/§37 side) | A KILL-SUB-FSQL Fail could close before its fallback existed. | §36.1: a fallback that a bead builds counts as verified only once that bead passes (KILL-SUB-FSQL: BD-905, §30.11). §37: each checked kill records any fallback bead. | P6 §36.1, §37 | none (BD-905 is P5A's; BD-119 depends+ BD-905 under BD-330) | P6 +122 |
| 12 (D6, §5.3 side) | The H row had BD-691 change the frozen §15.4 enum, used a `ResourceId` crew, put the §21.5 coupling in the wrong bead and gave unsigned fixtures. | In the H row, BD-691 builds `experimental/` `fforest-slice::fuel` types with no `Action` variant and no FMT-REGIME-1 change, so BD-180's enum is untouched. The crew is the S0 `ContractorId`. BD-895 owns the §21.5 fuel strata and its signed fixtures. BD-643 offers each unit a treated and an untreated `UnitColumn` on one `RegimeId`, in the §16 `ScheduleProblem`, and the paired net value must be > 0 on one registered fixture and < 0 on another. The target is M4; BD-691 depends on BD-499, a P3BC patch. | P01 §5.3 H row | BD-643 (done_when) | P01 +361 |
| 17 (D10, §5.3 side) | The C row named a single-measurement VOI and an unbuilt oracle at an M2 target, while BD-638 had no M2 ancestry. | The C row now builds on §14.7 `VoiPortfolio` (budgeted, two-stage), its exact rational oracle and GATE-GROW-VOI-01 (7). Experiment: on pinned fixtures P1–P5 the engine picks the exact optimum with net within 2.576·SE, and on P6 it buys the FMT-MEAS-1 `scale-check` over a re-cruise. Target M3. | P01 §5.3 C row; P7 §40.7 (C moved to the M3 column) | BD-638 (done_when; depends+ BD-348) | P01 −48 (C and D rows together) |
| 21 (D12) | There was no record type for a program experiment's `EvidenceOutcome`. | Added a `programs.toml` `[[outcome]]` record (program, experiment, outcome, evidence_ref in the §0.4 form) and its check-programs rules. Each program bead appends one; BD-649 reads the latest. §36.1 says a §5.3 experiment records its outcome there. A new target rule says a program's `target` must lie after every milestone whose closer is an ancestor of its beads. §40.1's restatement of the §36.1/§37 consequences was cut. | P01 §5.3 schema; P6 §36.1; P7 §40.1 | BD-635, BD-636, 637, 638, 640, 641, 642, 643, 644, 647, BD-649 | P01 +799, P6 +117, P7 −138 = +778 |
| 22 (D13, BD-639) | BD-639 was a build bead for an unspecified cooperative game. | BD-639 is now a specification bead. A new "Program D specification" block covers the world (3 synthetic owners, one basket, a shared road and a mill gate), the TU game over 7 coalitions and 5 partitions at `owner_cash`, Shapley with participation and core checks (nucleolus fallback), the constraints, the reservation-margin failure model, four fixtures, and a pass test on 20 seeded held-out draws. A reviewer who did not write it re-derives the fixtures. There is no build bead until the spec passes. D's `[[outcome]]` is `InsufficientEvidence`. | P01 §5.3 D row and spec block; P7 §40.7 ("D's spec") | BD-639 (title, done_when), BD-649 | P01 +1,852, P7 +10 = +1,862 |
| Savings | Duplicated restatements | Removed or cut: the duplicate OPEN-THESIS-1 charter bullet (its default merged into §1.4's bullet), the "massive" line, the §5.3 decision and rules restatements, RISK-04's and ADR-NAME-01's restated text (§39.2 is canonical), the §40.2 restatements of the OPEN-SUB-RIDER rule and the research-track list, §40.8's MTBS/NBAC/IDS bullet (stated canonically below it), §41.2's long edge example, its oracle-Landbase line (stated in §40.2) and its "WP-10 integrates" item (stated in §40.2). | P01 §1.4, §5.3; P6 §39.1–39.2; P7 §40.2, §40.8, §41.2 | none | P01 −660, P6 −44, P7 −460 = −1,164 |

**Bytes.**

| File | Before | After | Net |
|---|---|---|---|
| P01_lead.md | 50,098 | 52,509 | +2,411 |
| P6_lead.md | 27,502 | 27,697 | +195 |
| P7_lead.md | 27,648 | 27,891 | +243 |
| Total | 105,248 | 108,097 | +2,849 (≤ +3,072) |

No requirement, number or fixture was cut. Each removed line has its canonical statement elsewhere; the
locations are in the Savings row.

## 2. D0 requirements and producers

| Requirement added | Producer |
|---|---|
| `partners.toml` `dependents` (bead or capability ids) | §40.8 schema (P7, this lane); BD-620 validates it; App. H.1 row (lead, Handoff 1) |
| `lead_time_days` = [p50, p90] calendar days, with 0 < p50 ≤ p90 | §40.8 schema; BD-620 check-partners |
| A capability id in `dependents` resolves to implementing beads | §5.3 capabilities.toml `beads` key (P01, this lane); BD-645 |
| Lognormal durations (median p50, 90th percentile p90), calendar days | §41.2 schedule model (P7); BD-627 |
| Agreement nodes: `partner` class, no agent capacity, `legal` edges, conditional redraw when late, P90-shift report | §40.8 clock (P7); BD-627 (engine, synthetic test `legal_node_past_p90_moves_dependents`); BD-623 (M0 report) |
| Planted fixture `late_agreement_moves_p90` at M0 | BD-620 |
| Clock at M0 | BD-330 depends+ BD-623; §40.2 deliverable line |
| `[[outcome]]` record (program, experiment, outcome, evidence_ref) | §5.3 schema (P01); §36.1 (P6); written by BD-636, 637, 638, 639, 640, 641, 642, 643, 644 and 647; checked by BD-635; read by BD-649; App. H.1 row (Handoff 1) |
| `EvidenceOutcome` spelling and the §0.4 evidence forms | Existing: §36.1 enum and §0.4 close-reason forms |
| Rule that `target` must follow every closer that is an ancestor of the program's beads | BD-635 check-programs |
| A KILL-SUB-FSQL Fail closes only when its fallback bead passes | BD-905 (P5A, §30.11), under BD-330 through BD-119 |
| Program D specification and review | §5.3 spec block (P01); BD-639 |
| C: `VoiPortfolio`, exact rational oracle, GATE-GROW-VOI-01 (7) fixtures P1–P6, FMT-MEAS-1 `scale-check` | P3A §14.7–§14.8 (in P3A.md now); BD-887 (beads_R9_P3A.tsv) and BD-228, both ancestors of BD-638 through BD-348 |
| H: `fforest-slice::fuel` types and the `ContractorId` crew | P3A §15.4 (in P3A.md now); BD-691 |
| H: §21.5 fuel strata, killed-volume modifier, signed fixtures | P3C §21.5 (in P3C.md now); BD-895 (beads_R9_P3BC.tsv) |
| H: a treated and an untreated `UnitColumn` on one `RegimeId`, told apart by `policy` digest | Existing §16.4 `UnitColumn { regime, policy, … }`; no type change. Optional agreement text in Handoff 3 |
| `owner_cash` stage | Existing §20 value bridge |

## 3. Handoffs

1. **Lead, App. H.1 (exact rows).**
   - `| `registries/partners.toml` | partner, data scope, terms digest, licence tier, labels, permitted worlds,
     retention, erasure, expiry, each requested real-world eligibility, `granted`, `requested`, `lead_time_days`
     [p50, p90], `dependents` (bead or capability ids) and `ratified` | §40.8 | `xtask check-partners` (BD-620);
     `xtask schedule` agreement nodes (BD-627) |`
   - `| `registries/programs.toml` | one `[[program]]` row per §5.3 expansion program (bridge stage, first
     experiment, evidence and authority class, target, dependencies, stop rule) and `[[outcome]]` records (program,
     experiment, outcome, evidence_ref) | §5.3 | `xtask check-programs` (BD-635); GATE-REG-01 |`
   - In the `registries/capabilities.toml` row, append ", implementing beads" to the field list.
   - No README interface rows are needed.
2. **P3A: none open.** BD-638 already reaches P3A's new `BD-887` through BD-348 → BD-228 → BD-887, because P3A
   patches BD-228 to depend on BD-887. I tried a direct `BD-638 depends+ BD-887` and dropped it: gen_beads warns on
   it under the §41.2 rule against cross-package edges to an internal bead. Mid-round, `r6_P3AC_checks.py` drifted
   on `"§32.5 downstream"`; P3A's later edit cleared it (the count is now 2).
3. **§16.4 owner (P3A; P3BC's report says the §16.4 edit is P3A's). Optional, for D6's "§16.4 and §5.3 agree".**
   `- **Research columns (§5.3 program H, BD-643).** An `experimental/` caller may offer a unit a treated and an
   untreated `UnitColumn` on one `RegimeId`, told apart by `policy` digest (keyed by the `FuelTreatmentSpec`);
   §16 treats them as any two columns of that unit and adds no row kind.`
4. **Lead, repro.** Every number this lane adds is re-derived by
   `$BUILD_SSD/tmp/r9_PL/scripts/r9_PL_checks.py` (`drift=0`): 7 non-empty coalitions and 5 partitions
   of 3 owners, and the lognormal with p50 30 and p90 120 giving median 30, P90 120 and P(D ≤ p90) = 0.9 at the
   late boundary. `planning/repro/` is outside this lane's edit list. Copy the script to
   `planning/repro/r9_PL_checks.py` if verify_all should run it.

## 4. Checks

| Check | Result |
|---|---|
| assemble --out / --check | problems=0 |
| gen_registers | problems=0 |
| check_xrefs | 0 problems |
| check_types | undefined=0 |
| gen_beads | 618 beads, 1,983 edges, 0 cycles, warnings 0 |
| check_ancestry | candidates=0 |
| check_edges | candidates=0 |
| check_ownership | candidates=0 |
| Milestone placement | BD-623 and BD-905 are ancestors of BD-330 (M0). BD-638 is first under BD-529 (M4) and sits under BD-348, so its target is M3. BD-643 sits under BD-499 and BD-895 |
| repro scripts | all drift=0 |
| r9_PL_checks.py (scratch) | drift=0 |
| done_when ≤ 800 | max 796 (BD-627); BD-620 795, BD-639 732 |
| New lines ≤ 118 chars | yes; the four longer lines in my files are older register rows |
| Net bytes | +2,849 (≤ +3 KB) |
| `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r9_PL/verify` | `VERIFY: clean` |

R9 LANE PL DONE planning/reviews/R9_lane_PL.md
