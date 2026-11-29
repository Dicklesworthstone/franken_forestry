# B3 decision drafts: WP-11a (scheduling, mill cards, risk and obligation guards)

Drafter: B3 decider for lane WP-11a, 2026-11-29. Inputs:
- the requests, `planning/beads/br_lanes/B3_DECISIONS_WP-11a.tsv` (69 rows: 01–26, 40–65 and 70–86);
- the lane report, `B3_WP-11a.md`;
- the context pack, `packs2/WP-11.md`;
- the frozen plan (`plan:N`) and the current plan as assembled at 13:36 (`plan_now:N`);
- the register.

## Files

| File | Rows | What |
|---|---|---|
| `DRAFT_WP-11a.tsv` | 68 | one row per decided request (11a-15 is left out as undecided) |
| `EDITS_WP-11a.tsv` | 20 | P3A §16.4/§16.8 (16), P3B §18.9/§18.12 (3), P4 §29.7 (1), in apply order |
| `PATCHES_WP-11a.tsv` | 14 | 11 done_when, 3 depends+ |
| `ROUTE_WP-11a.tsv` | 174 | description updates for 41 beads |

**Dry run: clean.** The `apply_b3_batch.py` dry run (no `--apply`) printed `edits=20 parts=3 patches=14 register+=68 mode=dry` and exited 0.

I also ran these checks on a scratch copy of the parts with the edits applied (no plan part was written):
- check_types: 0 undefined names, both before and after the edits.
- gen_registers: problems=0.
- check_xrefs: problems=0.
- check_ownership: 0 candidates.
- Line length: every new plan line is 118 characters or fewer.
- Patched done_when lengths, all 800 or fewer:

  | Bead | Before | After |
  |---|---|---|
  | BD-353 | 261 | 333 |
  | BD-354 | 665 | 673 |
  | BD-358 | 487 | 539 |
  | BD-362 | 548 | 589 |
  | BD-364 | 525 | 533 |
  | BD-365 | 309 | 371 |
  | BD-368 | 379 | 512 |
  | BD-369 | 300 | 336 |
  | BD-370 | 786 | 789 |
  | BD-389 | 545 | 536 |
  | BD-210 | 758 | 772 |

- The three new edges, BD-360→BD-145, BD-366→BD-139 and BD-361→BD-363, are acyclic and not already reachable. I checked them against the live br graph as well as beads.tsv.

## Counts by scope

| Scope | n | Requests |
|---|---|---|
| answered | 3 | 03, 24, 26 |
| bead-only | 53 | everything else in the DRAFT |
| plan+beads | 12 | 02, 11, 12, 13, 17, 22, 23, 45, 48, 63, 79, 81 |
| undecided (not in the DRAFT) | 1 | 15 |

## plan+beads, ranked by beads unblocked

| Rank | Req | Beads | Edit |
|---|---|---|---|
| 1 | 11a-12 | 5: BD-350, 351, 352, 364, 366 | §16.4 `ScheduleProblem.uses` plus three new types (RowUse, UseKey, UseAmount): the INV-SCHED-8 quantities the checker and Model I sum |
| 1 | 11a-13 | 5: BD-350, 351, 359, 364, 366 | §16.4 `ScheduleProblem.observed`: per-draw delivered-observation digests for INV-SCHED-5 |
| 1 | 11a-02 | 5: BD-350, 351, 352, 364, 472 | §16.4: MaxOpening/Capacity limits, the EvenFlow band (+ basis) and SustainedYieldClaim lo/hi become ExactQty |
| 1 | 11a-11 | 5: BD-350, 351, 352, 360, 472 | §16.4: new WindowEnd enum on GreenUpPair/MaxOpening, plus a green-up bullet (synthetic editions Exclusive) |
| 1 | 11a-23 | 5: BD-350, 355, 357, 358, 366 | §16.4: `RationalDualCheck { matrix, proof }`; gap formula; DualCheckFailed causes |
| 6 | 11a-22 | 4: BD-350, 354, 355, 358 | §16.4: `BoundMethod::Separable { certificate }` |
| 6 | 11a-45 | 4: BD-370, 371, 372, 373 | §18.12: new Sim read verb `fforest mill card list --kind <k>` (id discovery) |
| 8 | 11a-17 | 3: BD-355, 356, 357 | §16.4: the "oracle parity: tests only" comment moves from RationalDualCheck to Backend::HighsLab |
| 8 | 11a-48 | 3: BD-370, 372, 375 | §18.9: `IdleTerms.evidence: IdleEvidence` (INV-MILL-4; 177) |
| 8 | 11a-81 | 3: BD-364, 810, 845 | §29.7: `schedule yield` joins the async_job list (rewrapped) |
| 11 | 11a-63 | 2: BD-370, 371 | §18.9: StageOp gains ten §18.3 stage kinds |
| 11 | 11a-79 | 2: BD-362, 363 | §16.8: the GATE-SCHED-SOLVE-01 label becomes "Performance" (one primary ClaimType) |

Several edits must apply in order. EDITS keeps file order:
- 11a-13 edits the line that 11a-12 creates.
- 11a-23 edits the comment that 11a-17 writes.
- 11a-11 edits the MaxOpening line after 11a-02 has changed it.

## Overrides of the lane's recommendation

- **11a-06 (lane: (b), a new code in 158–159).** Rejected, because 158 and 159 are now §13.6's (UnsupportedSourceEncoding, ProducerFrozen; plan_now:15266-15267).
  - A malformed problem refuses 110 (exit 2) through the CLI, and persisted bytes refuse 218. That is the lane's option (a) plus the 218 split.
  - No new code is needed.
- **11a-16 (lane: (a), a plan edit widening `shadow` to a five-tuple).** I chose (b).
  - Keep `(RowId, BoundSide, Money)`, where each entry is the row-level dual over all draws and the row window.
  - The triple is fixed in three places (plan:4254, 4291, 4532) and in BD-350's golden.
  - Per-instance multipliers stay auditable in the RationalDualCheck proof (11a-23).
  - BD-358's done_when is patched.
- **11a-76 (lane: (a), three edges to BD-145).** Partial: only BD-360 depends+ BD-145.
  - BD-351 and BD-353 must not wait on a month-9 WP-04 gate run.
  - The 20 GATE-LB-04 fixtures enter the CHECK-01 manifest at BD-360 (11a-20).
- **11a-80 (lane: (a), "frozen by BD-362 under B3D-WP-02b-11").** Kept (a) but replaced the gate mechanism: BD-362 registers the row with `xtask gate record --register` (B3D-LEAD-09). The older argv rule is not cited.
- **11a-13 (lane: (a) with an AccessClass per entry).** Refined: `observed` holds only delivered, actor-visible observations, as `(ForestTime, Digest32)` pairs. AccessClass is a §27 K4 type (plan_now:8491) that K3 may not import, so the caller filters by access class before it builds the table.
- **11a-12 (lane: (a), "RowId or ResourceId/BudgetLineId/LimitRef → ExactQty or Money").** Made concrete as a typed `ScheduleProblem.uses` field with UseKey and UseAmount. This was the lane's intent, but it needs a §16.4 edit, so the scope is plan+beads.
- **11a-22.** The lane recommended (b), and I accepted it. Option (a), relabelling singleton tiles as LagrangianTiles, would misstate the §16.8 proof.

## Undecided (left for the lead)

- **11a-15: how a column selection is tied to one PolicyDigest.**
  - Affected beads: BD-351, 353, 354 and 358.
  - The open questions:
    - how K3 verifies the tie;
    - what `schedule check --plan` names.
  - Why I left it: this needs the K4/§26 owner. PolicyArtifact (FMT-POLICY-1) is a K4 gym type (BD-230), and the register already leaves the neighbouring PolicyArtifact → OperatingPlan compile undecided (B3D-WP-06b-16 (4)).
  - Recommendation (the lane's (a)):
    - add a K3 `PlanRef { policy: PolicyDigest, selection: Vec<(UnitId, UnitColumnRef)> }` with digest FMT-PLANCERT-1/plan;
    - the S1 caller compiles the selection into the FMT-POLICY-1 PolicyArtifact and records the selection → PolicyDigest binding in CELL-PLAN;
    - RowCheckReceipt binds both digests.
  - Who compiles, and at which milestone, is the lead's call.
- **A producer the lead should note (from 11a-08).** PlanCertificate.forecast_error is made a required caller input, and certify refuses 110 without it. No WP-11 bead produces the belief's forecast-error ClaimRef, and the §14 owner should confirm which bead does.

## New refusal code

The lead assigns the number:
- **Name:** NEWCODE-B3D-WP-11a-07 ProbabilityWithoutJointLaw.
- **Exit:** 3.
- **Table text:** "strategic-tier ExpectedOverR or Cvar without a registered joint law (OPEN-SCHED-2)".
- **Section:** 16.6.
- **Citing bead:** BD-359, and BD-845 lists it on the propose row.
- **Next action:** "set objective.rule = MaxRegret".

The P3A block 130–159 is full, so the number must come from a free block, with the matching ADR-GUARD-02 range update.

No new FMT id or registry is introduced:
- New digest contexts are FMT-PLANCERT-1/<part>, FMT-MILLCARD-1/<part>, FMT-REQSET-1/<part>, FMT-SURVEYLIK-1/effort and FMT-GATEREC-1/kill-assessment (the B3D-WP-02a-02 rule).
- The 41 KILL-RISK-PHYS cases are testpit fixtures with FMT-ORACLE-1 captures.

## Owner action

- **Real OPEN-SCHED-4 rule editions (from 11a-11).**
  - Each real green-up or maximum-opening edition must declare its WindowEnd (Exclusive or Inclusive).
  - Recommendation: take the end from the edition's legal text; never default it.
  - What waits: real-edition rows only. The three synthetic editions are decided here as Exclusive.
- **Real determination roles (from 11a-58).**
  - The `[[determination]]` rows of `registries/requirements.toml` for real requirement sets name who may decide each transition.
  - Recommendation: the owner supplies them per jurisdiction.
  - What waits: Real-world human transitions only. Sim fixtures use role "owner", and Real acts already refuse 325 until OPEN-AUTH-1.
- **A real mill's required return (context of 11a-46).** Nothing at M2 needs an owner value, because the thresholds are tested on Assumed values. The required return becomes an owner value when a real mill is modelled.

### Role actions (not owner; named in the decisions)

- **Mill lead:**
  - ratifies the Assumed fixture sheet (42), the KPI formulas (44) and the threshold split (46) before GATE-MILL-01 freezes digests;
  - may replace the Assumed masses with an EPA-cited sheet before GATE-MILL-03 (52).
- **Schedule maintainer:** sets `enum_cap` in the regime CONTRACT before BD-353 closes (19).
- **BD-363's pre-registration:** fixes the MILP nodes and lp_iters (70) and the 4 × 3 pattern set and pilot (78).
- **Risk maintainer:** curates the 41 benchmark cases (53).
- **Hazard maintainer:** sets the per-agent clearance decay (54).

## Lead README actions

- **BD-145 (WP-04) becomes a named interface bead:** "GATE-LB-04 FS-01 opening fixtures, read by GATE-SCHED-CHECK-01". The PATCHES add BD-360 depends+ BD-145 (11a-76).
- **BD-139 (WP-04) becomes a named interface bead:** "FS-1 basket Landbase, read by the FS-1 schedule". The PATCHES add BD-366 depends+ BD-139 (11a-84).
- Precedents for both: BD-444, BD-331 and BD-117.

## Routed instead of patched

Some beads change only by ROUTE rows:
- Done_when over 800 characters, or the patch would push it past 800: BD-351, BD-352, BD-367, BD-371 and BD-700.
- Probed by name: BD-472.
- Description-only changes: BD-222, BD-382, BD-385, BD-386, BD-396, BD-474, BD-580, BD-803, BD-810 and BD-845.

## Coupled lane WP-11b

No `DRAFT_WP-11b.tsv` existed when this batch was written, so the comparisons below are against 11b's request text.

### Gaps that belong to both lanes, decided here

- **412.** 11a-65 builds the S0 PlanLineStaleNotice in BD-700 and has BD-368 register the 412 row (fix_cmd null, with the §23.5 text). This matches 11b-36 (a). 11b-36's other field values (retryable false, requires_input the named human role, the docs anchor) are kept as theirs.
- **The CELL-OBL appender and Custom numbers.**
  - Under 11a-57 and 11a-59:
    - the appender is fforest-runtime::obligations, built by BD-368;
    - the Custom numbers are listed by BD-368 in fforest-obligations/CONTRACT.md.
  - Both agree with 11b-43 (a).
  - 11a-57 is also compatible with 11b-38 (a): BD-386 drives the appender from a T integration target, and the effect-side race stays GATE-EFFECT-01's.
- **The fsci_opt confinement module.** 11a-05 names it `milp` (regime::slate::milp, then fforest-schedule::milp). This fills the "name per B3D-WP-11a module decisions" placeholder in 11b-42 (a).
- **Yield.** 11a-81 makes yield async_job, and 11a-01 makes BD-364's verbs the CELL-PLAN appender, so certify commits. Both agree with 11b-30 (a): yield async_job, certify kind commit.
- **11b-03 (a)'s module list for fforest-obligations** (including `automaton`) is compatible with 11a-57 and 11a-61.

### Related, no conflict

- 11b-19 ↔ 11a-56: the GATE-RISK-ABS-01 generator supplies the PerfectDependence rows.
- 11b-33 ↔ 11a-61 (1): `continuing` comes from the requirement row.
- 11b-07 and 11b-08 ↔ 11a-42, 11a-47, 11a-48 and 11a-52: card values, 175 triggers, the option encoding and the Assumed masses.

### Disagreement with 11b's request text

11b-01 restates the older argv rule: BD-007 seeds every gate row, and run beads freeze an argv under B3D-WP-02b-11. B3D-LEAD-09 replaced that rule. This batch registers GATE-SCHED-SOLVE-01 through BD-362 with `--register` (11a-79, 11a-80), and 11b's drafter should do the same for the mill, risk and obligation gates.

## Notes for the lead

- VerifiedHumanAct minting is not re-decided. 11a-58 reuses B3D-WP-02b-26 (batch LEAD-13):
  - `fforest_ledger::humanact::verify` (BD-063) alone mints it;
  - a failed check refuses 247;
  - a Real-world act refuses 325 until OPEN-AUTH-1;
  - BD-368 checks only its own scope digest.
- WP-09's decisions are reused:
  - B3D-WP-09-02 for the mill verb rows (11a-45);
  - B3D-WP-09-05 for id_discovery and verb-landing order (11a-45, 11a-62);
  - B3D-WP-05b-15 as the precedent for the §29.7 rewrap (11a-81).
- **11a-50's cycle claim.** beads.tsv does not show it, but in br BD-222 already depends on the WP-11 exit BD-389. So BD-373 cannot depend on BD-222, while BD-222 can read BD-373's OutletLossEffect through the existing exit edge.
