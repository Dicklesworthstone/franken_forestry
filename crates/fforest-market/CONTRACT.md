# fforest-market contract

Status: exact recurring-rotation valuation, single-market clearing, supplied price-impact families,
seasonal haul economics, supplied fleet throughput, conserved fixed-price allocation, supplied-arc bucking,
atomic custody replay and per-cohort degradation projection exist;
full market, woodflow and regime execution and formal §0.4 completion remain planned. Arithmetic is pure and exact.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas) woodflow, sales, market, regimes and LEV/DCF. The value boundary is K4 valuation within this
main-closure crate; the remaining market/operations modules are K2 (§31.5). Unlocked at M0.

## Ownership and exclusions

The value module evaluates repeating, supplied cash schedules, compares exact LEVs and computes terminal-cash
break-even amounts. The woodflow module computes separately priced haul legs, economic reach and actual monthly
route costs, plus whole-trip fleet throughput from explicit jurisdiction/season payload and cycle inputs.
It also allocates supplied realized cut against shared outlet capacity, with dated closures and curtailments,
exact per-stock conservation and separate deferred standing stock.
Its bucking optimizer selects complete paths through supplied cut graphs, with exact stem weights and separate
totals per realization draw. One joint API searches complete graph paths under explicit destination/product caps;
another searches finite caller-supplied complete-pattern slates. Taper, product qualification and per-log business-rule
evaluation remain external.
Custody replays supplied lot events with exact source-cohort conservation; degradation projects supplied quality
and value rules against original cut clocks. A value loss or expired product never removes physical stock.
An explicit oldest-cut-first adapter connects an allocation's original source rows to conserving custody lots,
retaining original clocks and allocation evidence while leaving both assigned and stranded stock on hand.
Market implements exact first-crossing clearing of supplied piecewise curves and every member of an explicit
OwnImpact family. The modules reuse core admission/arithmetic/rounding; haul and value also use evidence meets.
Full market simulation, price processes,
growth-to-cash compilation, sales and scheduling remain planned. Numerical contracts are in src/value/CONTRACT.md
and src/woodflow/CONTRACT.md; market response behavior is in src/market/CONTRACT.md.

### Checked cash aggregation

Checked cash aggregation: `value::dcf::CashSet::merge_checked` retains the complete provenance, scale,
availability and evidence of contract, physical-projection and supplied-expense parents, including empty
hold paths. Nested overlap and repeated accounting contributions refuse; equal independent amounts remain
additive. `scenario_costs` and `empty_scenario` provide explicitly supplied Sim expenses without inventing
actual receipts or terminal inventory value. The precise scope and limits are in `src/value/CONTRACT.md`;
regressions are in `tests/cash_merge.rs`.

### Terminal-rights handoff reconciliation

`value::reconcile` (`reconcile_terminal_handoff`, `solve_whole_ownership_successor`,
`classify_terminal_advantage`, `LiabilityLedger`, `TerminalBounds`, `RobustVerdict`) pairs dated DCF
valuation (`value::dcf::discounted_cash_flow`, propagating `185` double-counting and `190`
partial-as-total) with mandatory carry admission (`require_carry_stated`, `147`), explicit discounted
liability deduction, whole-ownership feasible joint successors under shared mill capacity (forbidding
reusing an independent optimum twice against one shared slot), and strict `C + L > 0` / `C + U < 0`
classification preserving exact ties, straddling intervals, and unknown endpoints.

## Public types and formats

value exports RotationCash, RotationSchedule, mandatory Carry, CashBasis, checked CashDenominator,
ValuationEvidence, immutable LevValue/ExactCashValue/TerminalCash, and RotationComparison.
Canonical diagnostic records retain cash inputs, admitted accounting scale, economic basis, rate, support,
full denominator unit definition and declared evidence. They are not FMT-CAPPROG-1 or admitted Claim objects.

woodflow exports checked HaulDenominator, NetbackInputs, HaulEconomics, RouteAssessment, PayloadRule,
HaulCycleMinutes, TruckSchedule, TruckCapacity, AllocationPeriod, AllocationRequest and AllocationReport.
Monthly records distinguish actual paths, known gaps and pairs
outside the routing roster. Canonical diagnostic records bind product/season, every priced leg, complete units,
source declarations and graph identities; they are not FMT-OFFER-1 or sealed Landbase admission.
BuckingContext, BuckArc, SuppliedStem and BuckingReport retain all arc inputs, full quantity/money definitions,
an explicit WorldConditionId and complete optimal/greedy patterns. These are supplied-graph diagnostics.
The graph API exports BuckQuota, QuotaDraw, QuotaOutcome and optimize_bucking_with_quotas. The separate
bucking::slate_quota module exports PatternSlate, BuckingQuota, QuotaRequest, QuotaLimits and QuotaBuckingReport and retains complete graphs, every supplied
candidate path, exact selected patterns and per-draw quota residuals. Optimality covers the declared slates only.
CustodyContext, CutLotInput, CustodyLot, CustodyState, CustodyEvent, CustodyBatch and CustodyTransition retain
full worlds, dated history and original source cohorts. DegradeRule and DegradationReport retain supplied rule
editions and per-cohort outcomes. Their canonical diagnostic records are not the full FMT-LOT-1 format.
AllocationCohortPolicy, AllocationLotPurpose and AllocationCustodyReport bind the allocation's exact inputs,
explicit source-attribution policy, full world and complete custody transition.

market exports PriceBasis, PiecewiseCurve, ClearResult/ClearOutcome, ExactPrice, OwnImpact,
ImpactElasticityFamily and ImpactResult. Exact results retain their inputs, physical/money definitions and a
mandatory WorldConditionId with NotCalibrated. Explicit exports retain the original exact result and rounding
records; they are not persisted market-observation or ResponseFamily codecs.

### Convergence to authoritative formats

- **Existing pure kernels:** `woodflow` (`HaulError`, `BuckingReport`, `CustodyTransition`,
  `AllocationReport`), `market` (`ClearResult`, `OwnImpact`), `contracts`, `value`
  (`LevValue`, `ValuationError`, `timing`, `dcf`, `price_replay`), and `regime`.
- **Frozen legacy `FFOREST-SUPPLIED-*` domains (8, ratcheted by `xtask check-formats`):**
  `FFOREST-SUPPLIED-BASKET-1/inputs`, `FFOREST-SUPPLIED-DEGRADE-RULE-1`,
  `FFOREST-SUPPLIED-HARVEST-PROFILE-1`, `FFOREST-SUPPLIED-LOG-FACTS-1`,
  `FFOREST-SUPPLIED-PRICE-PATH-2`, `FFOREST-SUPPLIED-PRICE-PROCESS-1`,
  `FFOREST-SUPPLIED-PRODUCT-1`, and `FFOREST-SUPPLIED-PRODUCT-REGISTRY-1`.
- **Target authoritative B3 formats & beads:** `FMT-REGIME-1`, `FMT-OFFER-1`, `FMT-LOT-1`,
  `FMT-CAPPROG-1`, and §17–20 contracts (`BD-180..229`; refusal block `160..199`).
- **Refusal adapters:** `HaulError::to_refusal(&self) -> Refusal` and
  `ValuationError::to_refusal(&self) -> Refusal` return their embedded catalogue-backed S0
  `Refusal` envelopes with exact spine exit codes (never exit 1).
- **Ratchet rule:** Legacy `FFOREST-SUPPLIED-*` domains may only retire as WP-06 B3 codecs land;
  no new `FFOREST-SUPPLIED-*` domain is permitted.

## Invariants and guards

All money, including zero cash/carry, must share the rate's economic basis and one admitted currency version/scale.
Comparison also requires identical support, total/per-denominator basis and full RateClaim. Denominators retain
admitted positive quantities, unit definitions and method editions: USD/acre cannot compare with USD/hectare.
Included carry is a nonnegative year-end annual cost; excluding it is explicit. Only positive annual rates and
positive integer rotation lengths are admitted. Exact fractions determine ranks before one requested final rounding.
Duplicate cash rows remain real cash; input order cannot change the result or input digest.

For a fixed pair of saved Sim paths, `stand_price_bands` varies the removal quote.
`StockMarks::price_bands` instead varies the standing timber quote at the horizon
and reprices both residuals at each trial price. Both compare rounded present
values for one declared product in whole cents per 100 cubic feet.
Each arm is nondecreasing because quantities are nonnegative, rounding is monotone and
discount factors are positive. Only disjoint arm bounds or two constant arms permit
skipping interior prices. Otherwise subdivide, keeping ties and repeated changes of
order. More than 256 paired evaluations refuses with 242. These conditional results
give no joint robustness or certification verdict.

`posterior_price_bands` uses the same search on one pair of Sim prescriptions.
Each trial changes one product's removal price, closing mark or both. On each
matched tree list, settle the products and discount each prescription to cents
per acre before applying its conditional mass and equal draw weight. The sign
of the exact weighted difference determines the band. A displayed mean of
zero cents can have a strict winner. The win and tie probabilities apply to
the reported endpoints only. All comparisons require matching opening volumes
and check the column body and terminal digests before pricing.

`VolumePlan` compares two immediate binary observations on that same opening.
Errors are independent conditional on the complete tree list. Pool the joint
outcomes consistent with the observed signals before choosing a prescription.
Charge only the checks taken and enforce the supplied fee limit on each
positive-mass branch. Report every policy tied for the greatest feasible
expected net gain, including a decision without further measurement.

`VolumeCheck::compare_funded` and `VolumePlan::compare_funded` pay observed
fees from the opening reserve. For each treatment take the maximum cash
need among all possible paths consistent with the observed results before
choosing the lower expected loss among funded treatments. Minimize exact
expected loss including fees even when no fixed treatment can be funded.
Loss measures foregone discounted cents versus choosing the higher value
with full knowledge on every path, ignoring funding in that benchmark.
Zero displayed probability does not establish impossibility.

`CashReserve` uses the priced stand's dated settlement lines at the checked
FA USD version 0 scale. Show the largest deficit with costs paid before
receipts and with same-date netting. Terminal inventory, discounting and
unsupplied financing never fund operations. Posterior comparisons use the
same joint weights for both arms and test coverage before rounding.

Haul rates preserve quantity/method/money context; per-quantity legs enter fixed costs, distance-denominated legs
enter variable costs, and explicit Backhaul legs are credits. Net distance cost must be positive. Reach is exported
once to exact millimetres, with the exact remaining margin retained. Actual path distance is checked against the
declared applicability domain. Fleet throughput floors trips per truck/day before multiplication and retains
separate driving, queue and loading times; a payload rule must cover every requested month.
Allocation validates all route contexts before eligibility, uses nonnegative exact actual-route netback, debits
one shared bucket per outlet, and checks realized cut = allocated + stranded. Known-at filtering precedes dated
capacity effects; one HalfEven export follows exact day-factor aggregation. Deferred standing never fills a bucket.
Custody batches are atomic, conserve product and source quantities, and retain retired identities. Mixed-source
splits require explicit attribution; merges keep original clocks. Current snapshots cannot be projected before
their state-valid-from date. Degradation never mutates custody and never silently supplies a missing field rule.

Market curves admit every knot before evaluation, require strictly increasing quantity coordinates from zero,
and compare complete quantity, support and monetary contexts. The solver scans the common domain without
extrapolation, selects the first crossing and returns typed no-trade/capacity results. OwnImpact subtracts
baseline flow once and preserves all supplied members. Both use bounded exact arithmetic until explicit HalfEven
exports; changed unit, log-rule, merchandising or monetary definitions refuse before solve or export.

## Refusals

Completed S0 refusals are propagated: 102 support/denominator mismatch; 107 unknown monetary context or incompatible
denominator; 110 malformed rotation/carry/denominator; 111 unrepresentable rounded amount; 115/116/117 incompatible
monetary/rate contexts; 121 rounding error; 210 nonconvergent/unsupported perpetuity; 218 malformed canonical input;
242 resource limit. Mandatory Carry makes omission unrepresentable; a future command handler owns REF-147.

## No claims

No growth, thinning efficacy, calibrated yield, appraisal, empirical rate, spatial conversion or confirmation-safe
terminal policy is established. Caller evidence references are retained, not authenticated. Repeated annual cash
is a mathematical assumption, not a future-price forecast. KA-1b is the plan's undebited-thin cash identity and
cannot be treated as a physical RegimeColumn. BD-202, GATE-VAL-01 and milestone completion remain open.
Haul economics and fleet arithmetic grant no booking, legal-access, vehicle, source, mill-state or dispatch
authority. The supplied payload rule is not an independently verified statement of law. Full BD-193 remains open.
Allocation is a supplied single-product, single-month scenario marked NotCertified. Full ProductSpec/FMT-LOT-1
admission, physical degradation/dispute accounting, dated truck-cap integration and full BD-194/BD-197 remain open.
Supplied salvage defaults are Assumed and Sim-only; they establish no calibrated field deterioration rule.
Market response outputs are uncalibrated scenarios, not observed trades, inferred elasticities or firm quotes.
Network clearing, contract settlement, registered market verbs and full BD-200 completion remain open.

## Stack, lifts and analogues

Uses fforest-core, fforest-claim and the lower-layer fforest-landbase routing API, including WideFrac, WideInt, WorkBudget, Money, MoneyBasisBook,
FaUnitScales, ExactValue and the NL-2 evidence meet. No numerical dependency, floating fallback, I/O, clock or RNG
is used by the kernel. The independent known-answer generator uses Python's standard-library Fraction.

## Verbs and gates

Library: value::land_expectation_value, value::compare_rotations and value::terminal_cash_to_match.
Woodflow: evaluate_haul, assess_routes and truck_capacity; run cargo run -p fforest-market --example haul_probe.
Allocation: allocate_fixed; run cargo run -p fforest-market --example allocation_probe.
Bucking: optimize_bucking, optimize_bucking_with_quotas and bucking::slate_quota::optimize_bucking_quotas;
run cargo run -p fforest-market --example bucking_quota_probe.
Allocation-to-custody: build_allocation_custody; run cargo run -p fforest-market --example allocation_custody_probe.
Custody: replay_custody and check_custody_closing; run cargo run -p fforest-market --example custody_probe.
Degradation: project_degradation_utc; run cargo run -p fforest-market --example degrade_probe.
Market: partial_eq and own_impact; run cargo run -p fforest-market --example market_clearing_probe. Tests include
136 independent Fraction clearing answers and the plan's exact price/quantity and OwnImpact fixtures.
Run cargo test -p fforest-market and cargo run -p fforest-market --example lev_probe.
The tests cover 100 exact oracle answers, optimal rotations, flips, cancellation, rounding, evidence, bases and
metamorphic invariants. M1 value verbs, full continuation admission and GATE-VAL-01 remain planned.

## Split or retirement

At M2, woodflow moves to fforest-woodflow, value to fforest-value and regime to fforest-schedule (§31.4).
The callable numerical value boundary and its contract move together.
