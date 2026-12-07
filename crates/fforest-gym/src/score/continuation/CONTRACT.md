# Supplied stock-sensitive continuation tables

Status: bounded numerical implementation of part of §27.9 / BD-239. No sealed
confirmation, biological calibration or continuation feasibility admission.

## Purpose, layer, closure and unlock

`fforest-gym::score::continuation` is a pure K4 module (§31.5) in the parent gym
closure. It evaluates a frozen, supplied separable stand-value table at a
driver-derived physical handoff. The parent contract owns milestone unlock.

## Ownership and exclusions

The table has fixed management-age, trees-per-acre and/or basal-area axes.
At least one stock axis must vary. Site, species, growth member, reference
prices and other model conditioning belong to the immutable context identity;
no query can override them. The caller owns applicability of that conditioning.
The episode adapter, rather than an actor, derives the query and handoff root.

No I/O, calibration, future-price forecast, field admission, sealer boundary,
registered feasible rollout or policy promotion is implemented here. A
fallback-required result means a feasible rollout or supported replacement
must be obtained; it does not mean the module ran that fallback.

## Public types and formats

`ContinuationSpec` contains a `ContinuationHeader`, canonical ordered axes,
row-major corner money, exact-versus-Monte-Carlo provenance and a supplied
separability declaration. The header freezes source, context, known-at time,
full discount rule, currency version and scale, money basis and carry choice.
Corner money is total stand value at handoff, never per-acre cash relabelled as
total. All marks exclude obligations already outstanding at handoff; the
episode owner must charge those once as separate liabilities.

`FrozenContinuation` privately owns a validated copy. `ContinuationQuery`
contains exact rational coordinates, context, handoff digest and handoff time.
`ContinuationReport` exposes either a `ScoreEnclosure` or a typed
`FallbackReason`, plus the cell, corners, immutable input identity, query and
remaining logical budget. The registered `FMT-CAPPROG-1` family (§20.8, Appendix H)
uses explicit version-1 kinds: `ContinuationTable`, `ContinuationErrorStatement`,
`FrozenContinuationTable` and `ContinuationEvaluation`. The table is the resource
referenced by `TerminalValueRule::TabulatedContinuation`, not a complete
`ContinuationSpec` policy declaration or `ValueOpinion`. Canonical records bind
the table and query; the evaluation includes directions, selected corners,
review identity, error margin and complete monetary conventions.

`ContinuationSpec::p8_bytes` and `from_p8` provide strict typed specification
roundtrips: exact field sets, kind/version, physical axes, monetary fields and
fixed cost/normalization meanings are validated. `FrozenContinuation::from_p8`
reconstructs through the checked constructor and requires byte-identical
recomputed results. Cached statements, edge counts, fallbacks or scope text
cannot bypass verification. All family records use the registered format's
hash domain and retain supplied-only qualifications. Parsing grants no policy
admission or authentication.

## Invariants and guards

### Numerical bounds and their necessary premise

Every parallel edge of every axis is checked, including edges away from the
main diagonal. A missing direction, reversed edge, Monte Carlo corner or
coupled-state declaration leaves the table uncertified. At evaluation, no
out-of-domain value is clipped or extrapolated. An exact grid coordinate uses
that knot; interior coordinates select both adjoining knots. All selected
corners contribute to the exact minimum and maximum.

Monotone corners bound the multilinear interpolant. They do not establish a
bound on biological truth or on an independently calculated continuation.
`ReviewedContinuationError` therefore names an externally reviewed uniform
absolute error premise for the whole frozen domain. Its statement binds both
the complete table and exact claimed error magnitude. The kernel verifies
that binding, but not the contents, authority or authenticity of the review.
No witness, including for a zero margin, means fallback required.

The numerical result is `[minimum corner - margin, maximum corner + margin]`.
Integer money makes these outward limits exact; no optimistic interpolated
point or rounded intermediate replaces the enclosure. An overflowing outward
limit refuses instead of wrapping or saturating. Negative continuation values
are permitted. Hard legal requirements are never priced or discharged here.

### Determinism, bounds and atomic publication

All coordinates, comparisons and money operations are exact. Query coordinate
order is normalized; canonical table axis order is required. Changed source,
conditioning, rate, carry, directions, error or handoff changes the appropriate
identity. A foreign context, missing/duplicate axis, unavailable time or changed
currency version/scale refuses.

Limits are three axes, 2,048 knots per axis, 65,536 total corners and 32 MiB per
canonical record. Caller work caps cannot raise the registered arithmetic
ceiling. Logical work is reserved before directed-edge evaluation and before
queries. Cancellation is checked between phases, across large edge scans,
between selected corners and before publication. Failure returns no partial
table or report; existing objects are immutable. The returned query budget
lets an outer multi-stand scorer debit one shared meter. Construction/restoration
also exposes its remaining budget so a multi-table restorer cannot reset work
allowances for each stand.

`tests/continuation.rs` supplies an independently specified affine surface,
same-age depletion, non-diagonal edge reversal, three-axis corners, decreasing
directions, missing proof, Monte Carlo and coupled fallbacks, out-of-support
queries, proof/margin substitution, malformed grids, currency/time/provenance
mismatches, outward overflow, all cancellation polls and exhausted budgets. Persist/restore tests reject
changed format meanings, stale cached certification, altered proof margins,
unknown fields and future inputs; decoding preserves uncertified fallbacks.

## Refusals

Uses existing codes: 108 for unavailable temporal context, 115/117 for money
or rate mismatch, 111 for invalid margins or unrepresentable outward money,
218 for malformed/binding-mismatched data, 609 for age-only terminal valuation,
624 for resource ceilings and 242 for bounded arithmetic exhaustion. Logical
kernel cancellation/budget stops retain their typed `KernelStop` values.
Unsupported but well-formed model premises return `FallbackRequired` with no
monetary enclosure.

## No claims

No true-forest calibration, proof authentication, feasible continuation
admission, complete ownership valuation, rights verification, sealed receipt
or promotion. A supplied-model enclosure remains conditional on the reviewed
error, separability and applicability premises. Corner order is not empirical
validation.

## Stack, lifts and analogues

Uses S0 exact ratios, money declarations, canonical encoding and kernel
controls; reuses the market's carry/source DTOs and the gym's score enclosure.
No external dependency, new lift or alternate math implementation.

## Verbs and gates

No new CLI verb. The episode terminal adapter consumes this kernel. Tests
cover a supplied functional slice; GATE-GYM-TV-01 and the remainder of BD-239
remain unrecorded until the plan's full continuation and sealed-world
requirements are satisfied.

## Split or retirement

Follows the parent gym score boundary. A future admitted continuation driver
may consume these records; it must not strengthen a supplied premise into
authenticated evidence merely by importing this module.
