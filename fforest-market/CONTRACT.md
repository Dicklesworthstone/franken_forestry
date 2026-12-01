# fforest-market contract

Status: exact recurring-rotation valuation kernel exists; full market, woodflow and regime execution and formal
§0.4 completion remain planned. Version: recurring-cash-lev-v1. Arithmetic is pure and exact.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas) woodflow, sales, market, regimes and LEV/DCF. The value boundary is K4 valuation within this
main-closure crate; the remaining market/operations modules are K2 (§31.5). Unlocked at M0.

## Ownership and exclusions

The value module evaluates repeating, supplied cash schedules, compares exact LEVs and computes terminal-cash
break-even amounts. It reuses core money admission/arithmetic/rounding and claim evidence meets. Market simulation,
price processes, growth-to-cash compilation, sales, haul and scheduling remain planned. The detailed numerical
contract is in src/value/CONTRACT.md.

## Public types and formats

value exports RotationCash, RotationSchedule, mandatory Carry, CashBasis, checked CashDenominator,
ValuationEvidence, immutable LevValue/ExactCashValue/TerminalCash, and RotationComparison.
Canonical diagnostic records retain cash inputs, admitted accounting scale, economic basis, rate, support,
full denominator unit definition and declared evidence. They are not FMT-CAPPROG-1 or admitted Claim objects.

## Invariants and guards

All money, including zero cash/carry, must share the rate's economic basis and one admitted currency version/scale.
Comparison also requires identical support, total/per-denominator basis and full RateClaim. Denominators retain
admitted positive quantities, unit definitions and method editions: USD/acre cannot compare with USD/hectare.
Included carry is a nonnegative year-end annual cost; excluding it is explicit. Only positive annual rates and
positive integer rotation lengths are admitted. Exact fractions determine ranks before one requested final rounding.
Duplicate cash rows remain real cash; input order cannot change the result or input digest.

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

## Stack, lifts and analogues

Uses only fforest-core and fforest-claim, including WideFrac, WideInt, WorkBudget, Money, MoneyBasisBook,
FaUnitScales, ExactValue and the NL-2 evidence meet. No numerical dependency, floating fallback, I/O, clock or RNG
is used by the kernel. The independent known-answer generator uses Python's standard-library Fraction.

## Verbs and gates

Library: value::land_expectation_value, value::compare_rotations and value::terminal_cash_to_match.
Run cargo test -p fforest-market and cargo run -p fforest-market --example lev_probe.
The tests cover 100 exact oracle answers, optimal rotations, flips, cancellation, rounding, evidence, bases and
metamorphic invariants. M1 value verbs, full continuation admission and GATE-VAL-01 remain planned.

## Split or retirement

At M2, woodflow moves to fforest-woodflow, value to fforest-value and regime to fforest-schedule (§31.4).
The callable numerical value boundary and its contract move together.
