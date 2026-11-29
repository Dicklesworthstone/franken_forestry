# Phase 7: genuine conflicts. Run 20261127T233000Z

**Input:** canonical `MOR_CLAIMS.jsonl`, 104 claims, all independently audited (55 VERIFIED, 46 PARTIALLY_SUPPORTED,
2 HYPOTHESIS, 1 REJECTED). Audited corrected statements were compared, not raw proposals.

**Gate (SKILL Phase 7; SYNTHESIS_METHODOLOGY §6; EIP §8).** Two claims conflict only when all of the following hold:
they concern the same proposition or action; claim type, definitions, scope, horizon, assumptions and value authority
align; both survived audit; and they cannot both hold or be jointly recommended. Only GENUINE_FACTUAL_CONFLICT,
GENUINE_CAUSAL_CONFLICT and GENUINE_ACTION_TRADEOFF qualify.

## Result

**Genuine conflicts: 0.** No pair passed the gate, so no decisive-premise resolution step was needed. The closest
candidates are listed below with the premise that separates them. The report uses those premises to word each pair
so that the two claims are not read as opposed.

## Bounded check performed

1. **Pairs the auditors flagged.** Both definitional flags in `audit/BATCHES.md` §4 (C030 vs C032, C059 vs C099).
   Also every audit record whose text uses "conflict", "contradict" or "incompatible" (AUD02-C023, AUD02-C030,
   AUD02-C040, AUD02-C041, AUD03a-C100, AUD01-C002, AUD01-C004).
2. **Pairs within a design object.** Claims were grouped into 11 design objects:
   - substrate and runtime;
   - geospatial and Landbase;
   - FrankenSim and matdb;
   - growth core and FVS;
   - forecast registry and lanes;
   - gym scoring and exploits;
   - value and headroom;
   - data licences and prices;
   - carbon;
   - governance and build order;
   - accounting.

   Within each group, every pair was checked when the two `statement` or `decision_impact` fields prescribe
   different values for the same design variable.
3. **Support edges.** Every `supporting_claim_ids` edge where the supported claim narrows or revises the claim it
   rests on.

Not done: an exhaustive check of all 5,356 cross-group pairs. Claims in different design objects do not prescribe
the same variable, so a cross-group conflict would need a shared hidden premise. None was identified while reading
all 104 statements.

## Ineligible by status

- **C052 (REJECTED).** It held that strict register-before-resolve FIA plots resolve only after R+19-26 months.
  That contradicted C014 and C057 as audited, and the audit settled it by rejection (AUD03a-C052): the premise that
  INVYR equals the calendar year is false. This is not an open conflict.
- **C041 and C103 (HYPOTHESIS).** Both are unresolved, so neither can be one side of a factual conflict. C103 also
  keeps FVS as an offline Oracle, which is compatible with C010.

## Candidate pairs examined (all fail the gate)

| # | Pair | Apparent tension | Classification | Separating premise | Treatment |
|---|---|---|---|---|---|
| 1 | C030 / C032 | Report's IRR "not traceable" vs "reproducible" | DIFFERENT_QUESTION | Provenance of inputs vs arithmetic consistency with stated inputs (AUD02-C030) | Both hold. Wording: "schedule undisclosed, inputs Assertion class" |
| 2 | C059 / C099 | Coverage alarm with power 0.74 vs "no powered calibration claim" | COMPLEMENTARY | An alarm that may fire is not a powered claim. The threshold is rho about 0.1 (AUD03a-C059, -C099) | One wording: Southern stumpage lanes are monitors |
| 3 | C029 / C099 (also C019's DI) | Stumpage marketing "scored prospectively" vs no powered skill claim | DIFFERENT_TIME_HORIZON | C029 is bounded by "within the power limits". Registration and descriptive resolution are possible; power inside 24 months is not | Register and resolve; claim no power before M24 |
| 4 | C065 / C099 | "Component calibration ... prices via stumpage and auction lanes" vs no powered Southern calibration | SEMANTIC_AMBIGUITY | "Calibration" as fitting and monitoring model components vs a powered calibration claim. C066 and C100 state that stumpage series carry monitors | Plan text calls stumpage lanes monitors and auction lanes powered |
| 5 | C100 / C038 | TTPT as "primary calibration anchor" vs price process not identifiable | DIFFERENT_QUESTION | Anchoring levels and coverage vs identifying dynamics. C038 still requires declared price-process families | Both apply |
| 6 | C039 / C078 | Renderer baseline from the pinned protocol (Common Practice) vs harness counterfactual | DIFFERENT_QUESTION | Which estimand the number denotes: credit revenue the protocol would issue (cash) vs additionality, a counterfactual (C064) | Both apply to different quantities. The joint two-quantity design is listed as needs-audit (report N1) |
| 7 | C083 / C028 | "Adopt robotics confirmation-lane mechanism unchanged" vs "robotics gym designs are unimplemented text" | DIFFERENT_QUESTION | Design specification (validated in a toy) vs implementation evidence | Adopt the design; build and gate it as new work |
| 8 | C083 / C084 | Lanes hold false promotion at 4.86% vs lanes do not guard against model artefacts | COMPLEMENTARY | Different failure classes: multiple comparisons and memorization vs generator misspecification | Lanes plus truth families plus validity refusals |
| 9 | C015 / C082 (C081) | Seal "not a boundary even in-process" vs "developer guard against accidental access" | COMPLEMENTARY | Accidental vs adversarial access. Same result by two routes | Present as one finding |
| 10 | C072 / C073 | "No runaway diameter growth" vs "large-tree overestimation channel open" | DIFFERENT_QUESTION | Density-release bound vs size-range extrapolation with the bounding function off | Both bind validity limits |
| 11 | C035 / C013 (C037) | Rotation timing a small lever vs closed-loop worth 27% of LEV | DIFFERENT_ASSUMPTION | Deterministic prices vs a mean-reverting price generator | Report timing value conditional on the generator |
| 12 | C018 / C037 | Pulsing negative under a martingale vs a price-contingent rule gaining +0.05-1.04% | DIFFERENT_SCOPE | OU-tuned pulsing policy vs exact optimal stopping with fixed establishment cost | Harness computes the control's alpha (C043) |
| 13 | C040 / C044 | FS-1 merchandising and destination headroom vs value belonging to the buyer under stumpage sales | DIFFERENT_ASSUMPTION | FS-1's stumpage/delivered mix is undeclared | Declare the mix (C044) |
| 14 | C012 / C096 | Truth capped at tree lists per stand vs a 30 m Landbase grid | DIFFERENT_QUESTION | Forest-state truth resolution vs static spatial coverage | Both apply |
| 15 | C049 / C095-C096 | A daily 30 m disturbance grid costs as much as trees vs a 30 m Landbase | DIFFERENT_QUESTION | Per-step disturbance state vs a static coverage table | Event-driven or coarse disturbance on a 30 m Landbase |
| 16 | C006 / C097 | GeoTIFF + WKT readers cover the first sources vs taking geometry off M0 via oracle conversion | DIFFERENT_ASSUMPTION | C097 is conditional on owner U7. C006 is a sizing deduction, not a counter-recommendation | Owner U7 decides. Decoders can mature in ingest either way |
| 17 | C093 / C043 | Scheduling solver deferred to M9-M12 vs a "harness DP optimum" baseline | COMPLEMENTARY | C093 keeps exact small instances and certified heuristics | Both apply |
| 18 | C104 / C023 (E064) | Hard CI allowlist vs the owner's waiver of LoC budgets | DIFFERENT_QUESTION | Membership allowlist vs size budget. Hard vs soft is an owner value question | Ask the owner; add an amendment rule |
| 19 | C026 / C082 | No authority token in the first build vs a process-and-secret seal | DIFFERENT_QUESTION | Real-world effects vs scorer integrity | Both apply |
| 20 | C048 / C013 | Policy artifact as the scored unit vs closed-loop control needed | COMPLEMENTARY | A policy artifact is closed-loop | Both apply |
| 21 | C057 / C066 | Single-state vs pooled FIA gates | COMPLEMENTARY | Both make single-state gates depend on the unmeasured design effect | Pool states; estimate rho first |
| 22 | C001 / C091 | Path consumption gives one runtime id (robotics) vs FrankenSim excluded from main | DIFFERENT_QUESTION | Runtime-id grounds vs publication and toolchain grounds. C091 states both | FrankenSim outside main |

## Fact-vs-value items routed to the owner (not conflicts)

- **C041 vs E002.** The owner's "unlock massive performance improvements" is an undefined value term.
  C041 is a scoped hypothesis.
- **C024 vs C093, C101 and C065.** These recommendations rest on the loss order, which the lead proposed and the owner
  has not ratified.
- **C025.** The first region trades the owner's stated US emphasis against data availability.
- **C026 vs E002.** The exclusions in the case header may not hold beyond the plan horizon.
- **C094.** The redistribution and dependency-metadata posture under the licence rider is an owner and licensor
  decision.
