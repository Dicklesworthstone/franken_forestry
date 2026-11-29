# Review round 6 — external deep review integration (lead, 2026-11-28)

R3_RULES §1–§6 and R4_RULES §2–§4 still bind (rule order: correctness > self-containment > justification > size).
R5_RULES §5's lead decisions LD-1 to LD-4 still bind, except that LD-4's size budget is replaced below.

## 1. Input and why this round exists

The owner supplied an external review of the plan and instructed that all of it be reflected in the plan, in place:
`planning/reviews/external/FRANKEN_FORESTRY_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md` (24,564 words; a copy of the
owner's file, read-only), plus the owner's summary of it, saved in the same folder as `OWNER_SUMMARY.md`. The review
graded `planning/snapshots/plan_after_R4.md` (its SHA-256 `12c643a2…` matches). Round 5 changed the plan since, so
every finding is checked against the **current** part files: some are already fixed (for example A01's gate export
is partly addressed by R5 lane A row 2).

The lead verified the review's headline claims before this round: M01's alarm is the mirror of the plan's own §10.6
KAT (`x > max(train)` alarms at obs 20, e = 111.99; residuals tied at the minimum give `u = 0.5/101` and the `1 − u`
arm alarms identically); M10's lock is on the head file the commit replaces, and the head commit omits directory
fsync; A01's chain BD-007 → (BD-058, BD-060) → BD-030 → BD-021 → BD-007 holds in `beads.tsv`; A03's pins
`f2cc89fb85…` and `b91345bc…` exist in the local sibling repos but on no remote branch (never pushed).

Because R6 makes structural changes, the R5 exit test (R5_RULES §4) cannot report convergence this round. R6 is an
integration round; R7 is a defect-only round on R6's probe; convergence is judged after R7 by the same §4 test.

## 2. Dispositions

Every review item gets exactly one row in its lane's register (`planning/reviews/R6_register_<lane>.md`):
`Applied`, `Applied differently` (say how and why), `Already addressed` (cite the current text) or `Rejected`
(only with evidence that the claim is wrong; the plan still records the consideration, for example in the ADR's
Rejected line). Each row also states the integrator's agreement: wholeheartedly, somewhat, or disagree, with one
sentence of reason (planning-workflow integration convention). Review items: A01–A15 (A16 is a preserve list:
honour it), H01–H13, M01–M20, X1–X4, FS-01–FS-18 (FS-14 A–C), EC-01–EC-25, AX-01–AX-05, the "Small register edits"
and the owner summary's items. Cross-references between items (for example A13 and FS-14B) are one fix, recorded in
both rows.

## 3. Lead decisions binding all lanes

- **LD6-1, charter.** §1.4 ADR-CHARTER-01 (written by the lead) replaces the seven-loss order. `RiskPreference` is
  defined by the P4 lane at ADR-GYM-07 (§27.9): default `MinimaxVsStatusQuo` for production promotion,
  `WeightedFamily` for budgeted exploratory policies under explicit authority.
- **LD6-2, evidence outcomes (A06).** One S0 enum `EvidenceOutcome { ConfirmedUseful, ConfirmedHarmful,
  PracticallyEquivalent, InsufficientEvidence, BlockedByData, InvalidMechanism }`, defined in §36.1 with its
  consequences (P4 lane), used by every kill (§37), KILL-SURF-ERGO (§29.12) and milestone closure.
  `InsufficientEvidence` never means "no benefit": it selects another experiment, lowers the claim, or parks the
  branch with a re-entry condition.
- **LD6-3, calibration states (M03).** `Calibrated` is replaced by `ProspectivelyEvaluated`, `NoDetectedDrift`,
  `WithinTolerance` (a certificate naming metric, tolerance, population, horizon, missingness rule and confidence
  region) and `SkillDemonstrated` (against a named baseline). Authority and "decision-grade" wording require
  `WithinTolerance` (P2 lane, §10.8; consumers updated by their lanes).
- **LD6-4, certification tests (M04, M09).** A printed hard guarantee uses a finite-sample-valid test for its
  registered bounded or tail-controlled difference; `PairedT` remains available only under an explicit, checked
  distributional contract and its results carry that contract. Efficiency comes from variance adaptation,
  stratification, control variates or rare-event integration, not from dropping validity (P4 lane, with App. D).
- **LD6-5, value bridge (A10).** S0-visible DTO `ValueBridge { physical, total_surplus, owner_allocation,
  owner_cash, net_after_costs_and_risk }` with transaction costs, working capital, financing, inventory exposure
  and counterparty risk, defined in §20 (P3B lane) and reported by every value gate (§27) and decision card.
- **LD6-6, three real-world eligibilities (A08).** `RealSourceData`, `RealOutcomeClaim` and `RealAction` are
  separate authority decisions (§28, P4 lane); the milestone text (§40, lead lane) starts the partner and
  data-rights track in M0 and admits authorized real-source data to read-only Shadow when its own gates pass.
- **LD6-7, new work packages and beads.** WP-17 FS-2 western/BC biology (FS-06); WP-18 owner decision slice
  (A07, H01) from M0; WP-19 partner, data-rights and measurement track (A08); WP-20 expansion programs (H, X, AX).
  New bead ids: lead BD-600–649, P2 lane BD-650–669, P3A/P3C-science lane BD-670–699, P3B/P3C-economics lane
  BD-700–729, P4 lane BD-730–749, P5 lane BD-750–769. Bead changes go in
  `planning/beads/patches_R6_<lane>.tsv`, new beads in `planning/beads/beads_R6_<lane>.tsv` (R5 LD-2 format and
  rules). New WPs need a `wps.tsv` row: the lead adds it.
- **LD6-8, expansion programs.** A new §5.3 (lead lane) holds one entry per program, merging overlaps: H01 with
  A07; H02 with X2, FS-18 and AX-05; H03 with AX-01; H07 with AX-05; H08 with X1 and A12; H09 with AX-03; H10 with
  X4; H11 with AX-02; H13 with AX-04; X3 with A14. Each entry gives its value bridge, first experiment, evidence
  and authority class, milestone, dependencies, `EvidenceOutcome` continue or stop rule, and WP-20 beads.
- **LD6-9, build and CI host (A02).** The review conveys the owner's execution convention: required build,
  validation and release receipts come through the dsr workflow, and no GitHub Actions workflow is created by
  default. The plan adopts it as an owner instruction (source: the owner-supplied review, 2026-11-28): `xtask`
  produces every receipt and runs on any host; dsr invokes it locally or on a build host and binds the receipt to
  the exact candidate revision and argv; no `.github/workflows` file is required or created. OPEN-CI-1 (owner, M0;
  default: this convention) lets the owner amend it. The P5 lane writes this in §30–§31 and replaces "every PR"
  wording with "every candidate revision".
- **LD6-10, size.** R6 replaces LD-4: net prose growth at most +25 KB for the P2 lane, +30 KB for each of the
  P4, P3B and P3AC lanes, +20 KB for the P5 lane and +45 KB for the lead lane, paid from duplication where
  possible. Prose soft cap for R6: 1,200,000 B (R5's was 1,040,000; the review adds real scope).

## 4. Lanes

| Lane | Pane | Items (primary part in brackets) |
|---|---|---|
| P2 | cod_1 | M01, M02, M03, M05, M07, M10, M11, M12, M13, M14, M16, M17, M18 (§7.4), M19; A11 (§12); A14 (§7–§10); FS-07 (§7.4) |
| P4 | cod_2 | M04, M08, M09, M15, M20 (§27); M07, M14, A11 (§28); A06, A15 (§27, §29.12, §35–§37; sole owner of P6_lead.md this round); LD6-2 enum; LD6-6 types; `RiskPreference` (LD6-1) |
| P5 | Claude subagent (lead-dispatched) | A02, A03, A04 (§30–§32); LD6-9 OPEN-CI-1; EC-12, EC-16, EC-17, EC-18 (§33–§34, App. E–F); FS-02, EC-05, EC-23 (§33.8); FS-15, FS-16, FS-17 (§32); App. F.3 statute citation |
| P3B | agy_1 | EC-01–EC-11, EC-19–EC-25 (§17–§20, §26); M06; M18 and EC-04 (§17.7); A10 (`ValueBridge`); EC-13, EC-14, EC-15, EC-18 (§25); `CapacityTriple` naming; quote-validity distinctions |
| P3AC | agy_2 (after probe R5) | FS-01–FS-14 (FS-14 A–C), FS-16, FS-17, FS-18 (§13–§16, §21–§24); A13; A14 (§15–§16); M20 (§14) |
| Lead | lead, then a free pane | A01, A05 (done), A07, A08, A09, A10 (§1.4 text), A12, H01–H13, X1–X4, AX-01–AX-05, §40–§41, new WPs, App. D items routed by lanes |

A lane may make small, exact edits in another part for its own items (R5 rules: re-read before each edit; never
rewrite a whole file). When the R5 probe reports, its routing rows are added to the owning lanes as an addendum.

## 5. Exit for R6

All part lanes and the lead lane done; `verify_all.py` clean; every review item has a register row; then a bead
refresh, a validation probe R6 (fresh seed) and the steady-state check against `plan_after_R5.md`, reported without
a convergence claim.

## 6. Lead addendum (2026-11-28, after dispatch)

- **WP ids and exits.** `wps.tsv` and `planning/beads/README.md` now list WP-17 (BD-670–BD-689, exit BD-689, owned
  by the P3AC lane: FS-2 western and BC biology), WP-18 (BD-600–BD-619, exit BD-619), WP-19 (BD-620–BD-634, exit
  BD-634) and WP-20 (BD-635–BD-649, exit BD-649); the lead wrote WP-18–WP-20 (`beads_R6_LEAD.tsv`). The P3AC lane's
  other new beads use BD-690–BD-699. BD-610 (GATE-SLICE-01 at M3) and BD-642 (program G) gain `depends+ BD-689`
  once BD-689 exists.
- **Names other lanes must define.** The lead's text uses `EvidenceOutcome` and `RiskPreference` (P4 lane, §36.1
  and §27.9), `ValueBridge` (P3B lane, §20), and `RealSourceData`, `RealOutcomeClaim` and `RealAction` (P4 lane,
  §28). The lead defines `DecisionCard` and the `UnqualifiedResearch` label (§40.1, ADR-TRACK-01) and GATE-SLICE-01.
- **§28 alignment (P4 lane).** §40.1 and §40.7 now admit `RealAction` only for registered, narrowly scoped,
  reversible trials from M3, if their §28 eligibility passes; broad autonomy stays post-M4 under INV-AUTH-16. The
  P4 lane's §28 text decides the eligibility rules; the lead's rows defer to it.
- **§26 decision card (P3B lane).** ADR-CHARTER-01 (§1.4) requires every decision card to show gross modelled
  opportunity, owner-captured opportunity by `ValueBridge` stage, implementation cost, downside under the registered
  `RiskPreference`, evidence class and the highest-value next experiment. §26 owns the decision card (BD-220): the
  P3B lane adds these fields there and patches BD-220. The lead's research beads reuse that card (BD-600) and do
  not redefine it; the research-track label is the S0 enum `Track` (§40.1).
- **Research binaries.** The slice and workbench run as the experimental `fforest-slice` binary, not as `fforest`
  verbs, so the verb inventory (§29) is unchanged and no research command appears in the product surface.

## 7. Exit amendment (lead, 2026-11-28)

The R6 exit probe moves to after R7 (`R7_RULES.md`). The R5 probe already established that the remaining failures
are four structural defect classes, which R6 made measurable with `check_ownership.py` but did not sweep. A probe of
the unswept R6 plan would re-measure those classes at the cost of one more probe round. R6 therefore exits on
`verify_all.py` clean (with `check_ownership` advisory), a register row for every review item and the bead refresh;
the fresh probe and the convergence judgement follow R7.
