# Agreement with the external deep review (lead's final judgement)

The source is `~/Downloads/FRANKEN_FORESTRY_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md` together with the
pasted owner summary. It has 101 numbered items (A01–A16, AX-01–05, EC-01–25, FS-01–18, H01–H13, M01–M20, X1–X4),
plus the owner summary's sections §3, §4 and §6, all of which were applied. Every item has at least one disposition
row in a round-6 register.
The 132 rows, each with its reason, are in `planning/reviews/R6_AGREEMENT.md`.

This file gives the lead's own verdict per item. It does not average the lanes' self-ratings. Where the lead differs
from a lane, the lead's view is stated.

Verdicts:
- **W:** agree wholeheartedly; applied as proposed, or with a mechanically equivalent fix.
- **S:** agree somewhat; applied, but narrowed or with a caveat.
- **D (part):** disagree with one part of the item; that part was applied differently, and the reason is
  recorded. Three S items also carry a disagreed part (§4).

Rounds 7 and 8 then made the integration build-consistent; independent probes R7 and R8 graded the result.

## 1. Totals

| Verdict | Items | Share |
|---|---:|---:|
| W | 90 | 89% |
| S | 10 | 10% |
| D (part) | 1 | 1% |
| D (whole item) | 0 | 0% |

## 2. Wholehearted (90)

- **Statistics and method, M01–M20 (all 20).** Each is a real error of the "right formula, wrong null" kind:
  - M02: a marginal PIT or a fixed-reference rank does not license bets in the live filtration.
  - M09: the published Cox approximation fails at the boundary.
  - M17: a confidence region is not a prediction interval.
  - M04: the rare-loss t contract fails on the exact null.

  M01 was applied with a different but equivalent mechanism (uniform discrete insertion ranks), which is still W.
- **Economics and accounting, EC-01–EC-25 except EC-16 (24).**
  - EC-01: distributions plus NAV double-count retained cash.
  - EC-02: Money is compared against Money per share.
  - EC-04: the 4.22× moisture understatement.
  - EC-06: a closure confounded with a macro shock.
  - EC-13: ASU 2026-02.
  - EC-20: IRR and cash yield are not additive.
  - EC-23: the fringe HHI mass.

  Each one is checkable arithmetic, and each was re-derived in a repro script.
- **Forest science, FS-01–FS-18 except FS-02, FS-16 and FS-17 (15; FS-14 as FS-14A–C).**
  - FS-04: truncating observed negative growth invents 0.7979σ.
  - FS-03: Albers directional scales.
  - FS-08: displacement height invariant to thinning.
  - FS-11: CAR v5.1 permanence per issuance.
  - FS-07: continuity of the detection likelihood.
- **Strategy and architecture, A01–A16 except A07, A08, A09 and A12 (12), plus X1–X4 (4).**
  - A01: the bootstrap cycle.
  - A02, A03, A04: the substrate and pin rules.
  - A05: the charter. The loss order had made guard strength the objective.
  - A06, A10, A11, A13, A14, A15.
  - A16: the preserve list, kept intact.
  - The X1–X4 cross-cutting items.
- **Ambition programs, H01–H13 except H04, H06 and H12 (10), plus AX-01–AX-05 (5).**
  - H01: the owner workbench, measuring comprehension first.
  - H02: causal learning.
  - H03: tree-to-product value.
  - H05/H13: resilience and financial structure.
  - H07: sensing as a portfolio.
  - H08: the statistical contract compiler.
  - H09: contract design.
  - H10: the permanent adversary.
  - H11: public-company underwriting in a separate read-only plane.

  Each now has a first experiment, an acceptance test and a stop rule (§5.3, WP-18–WP-20).

## 3. Somewhat (10)

| Item | What was applied | Caveat |
|---|---|---|
| A08 partner learning and three eligibilities | Earlier partner and data-rights work. RealSourceData in read-only analysis. | Scoped, reversible RealAction trials before M4 are admitted only behind per-partner `granted` lists and the M2 authority gates. The lead would have kept RealAction later. |
| A09 schedule model | WIP alarm wording; ranges and bottlenecks. | Per-bead duration fields are worth their bookkeeping only if refitted from actuals. |
| A12 specification compiler | Kept as program J1, as a contradiction detector. | Generating docs and bead skeletons from the same model as the oracles couples tests to implementations, so review stays independent. |
| H04 / FS-16 climate-adaptive regeneration | Program with a simulation-only first experiment. | Its evidence class stays low for years. |
| H06 strategic market laboratory | Merged into program E. | Equilibrium models are unidentifiable on public data, so a result must survive several response families. |
| H12 multi-owner coordination | Exact small case first. | Negotiation failure and transaction costs usually dominate. |
| EC-16 public-only core | The overlay adds a capability only under declared terms. Earth Engine is labelled correctly. | The public-only core was a legitimate policy, not a legal error, and stays the default. |
| FS-02 native support (§33.8 producer side) | §33.8 keeps native support and positional error. | The resolution decision belongs to the §13 consumer certificate, not the producer. |
| FS-16 site-capital state (§32 side) | Stateful `SiteCapitalState` in §13–§16. | Its schemas belong to the consuming models; matdb is not their home until FrankenSim admits a soil law. |
| FS-17 fuel treatments (§32 side) | First-class actions in §15/§21. | §32 only routes the char surface and fuel cards. |

## 4. Disagreed parts (A07, and parts of three S items)

- **A07, early vertical slice.** The review asked for a decision at M0. The slice decides at M1 (month 6 or
  earlier), because the growth and value kernels it must reuse, rather than duplicate, close at M1 (BD-189, BD-229),
  and the review's own acceptance test forbids a second implementation.
- **A12, the generation part.** As above: generated bead skeletons are not adopted.
- **EC-16, the framing.** The review called the public-only core a legal error. It is a policy choice; only its
  description was wrong.
- **FS-16, the matdb placement.** Site-capital state lives with the models, not in FrankenSim's materials database.

## 5. What the integration then needed (rounds 7–8)

The review's changes were correct, but integrating them left structural and semantic seams:
- unregistered verbs;
- unowned formats;
- one-sided types;
- verb registration placed after the kernels that run the verbs.

Round 7 added `check_ownership.py` (now a required check) and cleared 178 candidates.

Independent probe R7 graded the plan "not converging": 45% of fresh beads passed, against R5's 15%, with 0 No.
Round 8 then closed its 20 routed seams and added the `verb.order` rule.

Probe R8 found the text steady (word churn 0.015), but only 35% of fresh beads could be built from the plan alone.
Each fresh draw finds new cross-section gaps at about the same rate, so fixing the sampled beads does not lower the
overall rate.

Round 9 closed the 23 routed cross-part seams under binding lead decisions D0–D14. D0 says a fix must also extend
its producer. `verify_all` is clean on `plan_final.md` (618 beads, 1,983 edges).

The owner chose to sweep the remaining long tail during the br conversion. Every bead is elaborated, and any gap in
a section becomes a decision request to the lead rather than an invented value
(`planning/beads/BR_CONVERSION_PLAN.md` §B0, §B3).
