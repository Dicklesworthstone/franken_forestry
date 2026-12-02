# fforest-market::value contract

Status: pure LEV, standing-age DCF and terminal break-even kernels exist (part of BD-202/203); formal §0.4 completion remains planned.
Version: recurring-cash-lev-v1. Determinism: exact rational arithmetic with canonical sorted inputs.

## Purpose, layer, closure and unlock

Boundary module of fforest-market (§31.6) owning LEV/DCF valuation. Layer K4 (§31.5), main closure, unlocked at M0.
This slice supplies §15.1 and §20.3 recurring-cash identities without requiring an invented biological model.

## Ownership and exclusions

Inputs are a positive integer-year rotation, signed money settled at years 0 through T, explicit carry, a positive
annual RateClaim, admitted currency scales/economic bases, and declared cash/rate evidence. Positive cash is
received by the owner; negative cash is paid. Year-zero costs recur at every rotation start; terminal receipts
recur at every harvest. All cash names one support and total or per-denominator basis. Year k is exactly k annual
compounding periods from RateClaim.valuation_at; there is no calendar-day inference. The original day-count
convention is retained.

The kernel groups same-date cash with WideInt and compounds through gaps between dates:
LEV = FV(cycle cash) / ((1+r)^T - 1) - c/r.
Included annual carry is a nonnegative cost paid every year end, forever; c is zero only for an explicit
Carry::Excluded. Callers must not duplicate this cost in cash rows.

## Public types and formats

RotationCash, RotationSchedule and Carry hold the schedule. CashBasis binds SupportRef and an optional checked
CashDenominator; None means total. CashDenominator retains a positive ExactValue with its full admitted UnitRow,
quantity magnitude and bases, plus a validated matching MeasurandId. Its private fields prevent later mutation.
Thus one acre, one hectare and 1000 board feet remain distinct; any conversion is explicit.

ValuationEvidence names cash/rate EvidenceRefs and declared classes, covering rotation/carry assumptions.
LevValue, ExactCashValue and TerminalCash have private fields and expose exact fractions with read-only context.
ExactCashValue::round calls S0 Money::from_fraction and returns MoneyRoundingRecord retaining the exact input.
The exported Money retains its currency/economic basis but not CashBasis. A per-denominator amount remains a
cash density; a caller must retain its support/denominator and explicitly convert or aggregate it before any
admission as total postable cash. Monetary export alone does not authorize a ledger posting.

Diagnostic P-8 bytes include all sorted raw cash rows, rate, scale, full MoneyBasis, support/denominator,
provenance, exact intermediate/result fractions and work usage. Domain-separated hashes are numerical identities,
not registered Claim/FMT-CAPPROG-1 IDs. There is no context-free decoder admitting an external result as a valuation.

compare_rotations returns all exact optimal indices. terminal_cash_to_match gives signed additional terminal
cash on every candidate rotation: (target LEV - candidate LEV) * ((1+r)^T - 1).
Omit candidate harvest proceeds to get their full break-even amount; otherwise this is an increment.
Negative results mean terminal cash can be reduced while matching the target.

StandingRotation compiles a schedule already admitted by land_expectation_value. Ages are post-action:
zero is a planted stand whose opening establishment cash has settled. At harvest the final payment, next
establishment and annual carry settle once. The table works backward from the planted value and checks its
opening mark against the independently computed recurring LEV. next_year_cash exposes each annual payment.
project discounts the requested horizon's net cash and one closing-age mark, reconciling their sum exactly
with the opening-age value. The output retains the source input digest, evidence and cash basis. This
deterministic continuation assumes the same schedule and prices for future rotations.

## Invariants and guards

Every money row, including zero cash/carry, is checked for currency/version and complete economic basis.
No real/nominal, tax or financing rebasing is inferred. Comparison requires the same accounting scale, support,
denominator and full RateClaim. A changed unit scale refuses when an existing value is rounded.

The Derived ceiling meets declared cash/rate evidence through NL-2. RateSource::Assumed caps the result at
Assumed; Assertion remains Assertion. Exact arithmetic cannot strengthen source evidence.

Calls accept at most 65,536 cash/comparison rows and at most S0 DEFAULT_WORK_LIMIT. S0 limb limits also apply.
Failures return no partial money or floating result. Canonical input sorting retains duplicates. Same-date cash
sums before scaling/rounding, so intermediate cancellation cannot overflow i128 stored money.

## Refusals

102 support/denominator mismatch; 107 missing/unknown monetary context or measurand/denominator mismatch;
110 zero rotation, out-of-rotation cash, negative carry or nonpositive denominator; 111 final money-width overflow;
115 incompatible versions/scales/economic bases; 116 FX required; 117 rate/cash or cross-result rate mismatch;
121 rounding policy error; 210 nonpositive rate or continuous compounding; 218 malformed canonical input/method;
242 work, row or limb exhaustion. All use completed S0 constructors. Carry omission is unrepresentable here;
the future command missing-argument handler owns 147.

## No claims

No physical yield, thinning response, appraisal, external FA admission, spatial resolution or authenticated source
evidence is provided. The annual-period identity does not schedule civil dates. No ContinuationSpec, arbitrary
terminal-value credential, confirmation-policy admission, ledger posting or registered verb is provided by the recurring-rotation slice. KA-1b's undebited-thin fixture cannot serve as a physical RegimeColumn.
BD-202/203, GATE-VAL-01 and milestone completion remain open.

## Stack, lifts and analogues

Uses fforest-core money/units/canonical primitives and fforest-claim evidence meets. No sibling valuation code is
copied. Analogue A-04 in registries/lifts.toml remains a future risk-lane pattern, not implemented CVaR.
The independent Python Fraction oracle discounts every leg and each annual carry payment, then applies the
geometric-series denominator; it reads no Rust output.

## Verbs and gates

cargo test -p fforest-market covers all rotations 16 through 40 for KA-1a/KA-1b with/without carry against 100
committed exact answers, T*=28, flips, ties, scaling, permutations, carry invariance, duplicates, wide cancellation,
evidence and refusals. cargo run -p fforest-market --example lev_probe prints explicit assumptions, optimal
rotations, four plan values, a terminal threshold and a canonical diagnostic record.
The example is not an M1 registered verb. GATE-VAL-01 still needs growth, DCF/continuation and admission evidence.

## Split or retirement

At M2 this boundary becomes fforest-value (K4); move this contract with it.

## Dated cash and explicit continuation (BD-203 slice)

`value::dcf::discounted_cash_flow` values a supplied `CashSet` over explicit settlement dates and a declared
horizon. It reuses S0 certified discounting: integer annual horizons remain exact, fractional/continuous
horizons retain outward proof bounds, and the combined signed cash plus terminal marks rounds only once.
Separately displayed operating and continuation amounts may differ by a cent from their rounded sum.

`CashSet::from_contract` binds the immutable cash replay, complete world, total-cash support and admitted currency
scale. It imports only actual advance/payment receipts, never invoices, recognition, due dates or unpaid amounts.
A contract total cannot be relabeled as a per-acre amount. The replay as-of is a conservative availability bound.
Replay availability and aggregate source evidence remain binding even when the report contains no receipts.
Supplied scenario cash can explicitly retain its own checked per-denominator basis.

Every request names the money/rate basis, knowledge time, rate availability, settlement horizon and carry choice.
Included carry requires dated nonpositive Carry rows, including an explicit zero when appropriate; no calendar
or annual expense is inferred. Continuation marks must match the horizon and carry treatment. All monetary
definitions are admitted before arithmetic, and results retain source evidence without improving its class.
Scenario cash and scenario-specific terminal marks must use one ScenarioDrawId; distinct outcomes are valued
separately. Duplicate scenario rows are retained, while duplicate actual receipt occurrences refuse.

The caller supplies a nonempty roster of disjoint accounting rights scopes. Disposal cash extinguishes its
scopes; a terminal mark can cover a remaining scope once. Overlapping disposals/marks return registered code185.
Missing scopes yield PartialValue, or registered code190 when complete coverage is required. These two local
error variants report their catalogued codes and exit3 without claiming a completed S0 Refusal envelope.
Coverage means only coverage of the supplied roster, never legal title validation or a verified asset appraisal.

Canonical diagnostic inputs/results bind all raw rows, admitted definitions, world/support, knowledge and
settlement dates, source identities, marks, carry, rate, rounding and discount proofs. Reordering rows has no
effect; source/date/definition changes do. Limits cover rows, rights, canonical bytes and one shared arithmetic
work budget. Failure returns no partial valuation; DiscountError retains available proof bounds.

The supplied continuation is not a registered ConfirmationTask policy or FMT-CAPPROG-1 ValueOpinion. Full
BD-203, common-draw tornado/return decomposition, CLI reachability and formal gate evidence remain open.
Focused validation: `cargo test -p fforest-market --test dated_dcf`; synthetic demonstration:
`cargo run -p fforest-market --example dated_dcf_probe` (the same $100,000 settled now vs after60days).
