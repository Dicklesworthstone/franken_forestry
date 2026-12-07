# Paired actual episode-value contract

Status: Implemented supplied-model slice. Version: 1. Determinism: DeterministicPerIsa.

## Purpose, layer, closure and unlock

The K4 terminal paired adapter implements the paired handoff accounting slice
of §27.9 / BD-239. It replays two actual episode histories under one frozen
valuation before constructing their discounted contrast. Closure and unlock
follow the parent terminal and gym contracts; BD-239 remains incomplete.

## Ownership and exclusions

This boundary owns pairing, complete-state cancellation and exact dated
candidate-minus-comparator accounting. The episode evaluator owns operating
cash admission; terminal owns actual-state queries and once-only regeneration
provisions; requirements owns physical constraint histories. The caller supplies
the same immutable author-side continuation recipe and trusted model premises.

One common endpoint binds world, scenario draw, rights, money coordinates, rate
and opening availability. The arms must have the same complete opening
environment specification (management setup, source, mode, horizon and limits),
opening packed forest and clock, canonical initial actor observation, actual
ending boundary, annual dates, growth and observation recipe
identities, survival recipe and random-stream commitments. Different policy
identities and action histories are allowed. Attached commercial books must
have the same frozen initial specification and evidence identity.

The initial observation commitment is constructor-derived from the admitted,
bounded ActorFrame under FMT-GYMTRACE-1/SuppliedOpeningObservation. It retains
channel, claim, availability, value and rung after canonical channel ordering.
Matching later seed declarations alone cannot replace this actual opening
evidence. Later action-dependent observations may differ; their supplied recipe
and stream commitments still must agree.

## Public types and formats

The raw and guarded paired evaluators return constructor-private
PairedEpisodeValue. It retains both recomputed child values, optional opaque
requirement audits, per-stand PairedStandComparison records, the monetary
contrast and a remaining logical budget. PairedRequirementHistory supplies
each guarded arm's environment-bound rules and complete history.

The registered FMT-CAPPROG-1 family uses version 1 and the explicit kind
SuppliedPairedEpisodeValue. Its record binds both child value/operating digests,
condition and handoff identities, deduction diagnostics and original discount
proofs. Child reports remain available through accessors and must be retained
with this referencing record. Raw and guarded replay entry points recompute
all inputs and demand byte-identical output; bytes alone grant no score.

## Invariants and guards

### Handoff and approximation error

A stand cancels only when its full packed record bits, clock, complete current
setup, supported species, rights, table, obligation identities/status/evidence
and any attached commercial account state are identical. Equal table
coordinates, aggregate density or cell bounds do not establish equal state.
Common unknown continuation error cancels only after this complete identity
check and only when both child continuations have supported bounds.

For differing stands the lower contrast uses candidate lower minus comparator
upper; the upper uses candidate upper minus comparator lower. Each record
retains the comparator upper-minus-lower deduction as an exact wide integer
number of minor units at H. Identical stands record zero. All supplied uniform
error margins remain in differing-state bounds; a five-dollar advantage with
four dollars of independent uncertainty per arm has lower bound minus three.

### Exact accounting and hard requirements

The adapter combines original signed dated operating cash, terminal bound
endpoints and unique future regeneration provisions. Core discounting groups
and discounts those legs before one final outward monetary rounding. It never
subtracts already-rounded episode displays. Reversing i128::MIN uses two
same-date bounded legs, so an avoidable intermediate sign overflow cannot
erase an otherwise representable contrast.

Either child's missing asset, continuation or liability coverage withholds the
contrast. Pending capacity commitments remain incomplete under terminal's
supplied separable model. The guarded path also requires equal normalized rule
content; policy-specific environment bindings need not be equal. Its
compliant_contrast accessor requires both audits to be Compliant. Pricing a
duty, cancellation of a shared mark, or a positive monetary contrast never
satisfies an unresolved physical requirement.

### Resource and publication bounds

The existing per-arm episode ceilings apply, alongside a 64MiB paired record
ceiling. Pair admission, both audits/evaluations, handoff inspection and joining
consume one remaining logical budget. Exact-arithmetic and discount calls
retain the caller-lowered limb-work ceiling. Cancellation is polled between
phases and immediately before publication. Failure returns no paired report
and mutates no environment, financial state, controller or requirement history.

## Refusals

Foreign endpoints, opening states, dates, model/random conventions, commercial
books, normalized requirements and changed replay bytes use FFOREST-REF-218.
Incomplete or unequal annual schedules use FFOREST-REF-612. Row/byte ceilings
use FFOREST-REF-624. Child episode, requirement, monetary and cancellation
refusals propagate. Missing valuation coverage returns no contrast, never zero.

## No claims

No registered feasible rollout, calibrated biology, authenticated error proof,
complete coupled-landscape valuation, legal admission, independent cluster
sampling law, sealed evaluation, statistical promotion or complete BD-239
closure. Tests use explicit synthetic continuation assumptions and real
physical, custody, contract and discount kernels.

## Stack, lifts and analogues

Uses the existing gym terminal/episode/requirements paths, growth state and
core canonical/exact monetary primitives. No new dependency, lift or analogue.

## Verbs and gates

No CLI verb. Tests in paired_episode_value.rs cover actual paired histories,
complete-state cancellation, differing-state error, exact dated cash and
liabilities, missing coverage, guarded requirements, budget and cancellation.
The parent terminal/gym gate records remain separate and unpromoted.

## Split or retirement

Moves with the parent terminal boundary. A sealed scorer may reuse this
adapter after supplying admitted common worlds, authenticated continuation
premises, complete asset coverage and the required statistical design.

