# Actual inherited-state continuation contract

Status: Implemented supplied reference-execution slice. Version: 1.
Determinism: DeterministicPerIsa.

## Purpose, layer, closure and unlock

This K4 env boundary executes the physical handoff portion of §27.9 / BD-239
using the existing annual transition. It enables the frozen-trajectory horizon
check to start from the actual ended episode, rather than rebuilding an opening
forest or rerunning the candidate with a later horizon. BD-231/233/239 remain
partial; monetary coverage, requirement qualification and sealed admission have
their own boundaries.

## Ownership and exclusions

The frozen reference plan owns its policy identity, future annual horizon,
predecision availability and append-only commercial terms. The original
environment owns the actual handoff: packed trees, clock, current management,
actor frame, obligations, cash, reservations, physical harvest-resource usage
and receipt-replay history.

A fork is a distinct reference environment. It neither resumes nor restores the
ended source. The source still returns its final observation and cannot advance.
Only an ExternalTruncation at the frozen original horizon can fork; an unfinished
or absorbing episode cannot. Source mode is preserved, and Evaluation still
refuses discovery checkpoint/restore. Nested continuation plans are outside
this single-source-plus-tail slice.

Growth, observation and guard callbacks remain supplied trusted pure inputs.
Annual receipts record their model and random conventions; the continued-value
adapter checks their continuity. This API does not authenticate a growth model
or grant authority to use an arbitrary monetary continuation.

## Public types and formats

ContinuationSpec declares source, available_at, future horizon and optional
CommercialContinuationTerms. FrozenContinuation::freeze binds the plan to a
pristine original environment before its first decision. It cannot be rebound
after observing the source outcome. Its recipe digest identifies the normalized
reference rule independently of source policy identity; its plan digest also
binds the particular original environment.

FrozenContinuation::fork takes the actual ended source and the frozen reference
controller. It returns ContinuationFork with the new environment, opaque
ContinuationHandoff and remaining logical budget. The handoff remains attached
to AnnualEnvironment through all future steps, clones and discovery restores.
Its accessors expose source and child bindings, source trace/snapshot, original
opening, actual H, child opening snapshot, reference recipe, horizon, inherited
commercial evidence and the complete inherited duties.

Diagnostic canonical records use the existing FMT-GYMTRACE-1 family, version 1,
with SuppliedContinuationRecipe, SuppliedFrozenContinuation,
SuppliedContinuationOrigin and SuppliedContinuationHandoff kinds. Handoff bytes
reference the complete source snapshot/book and child opening; they do not
create an executable handoff through a decoder. Actual typed source evidence is
retained and rechecked. matches_source supports metered retrospective joins at
or after H and returns the remaining shared budget.

## Invariants and guards

### Exact operational inheritance

The new forest and clock are copied from the actual source. Management age,
site preparation, retention and waste convention retain their current values.
The reference controller receives the exact final actor frame, with a new
controller state bound from its frozen identity. Only controller state, trace
root, local epoch counter and the horizon/end marker are initialized for the
new reference episode. The child binding includes the source plan, trace and
snapshot through an explicit origin anchor.

Every planting obligation keeps its original id, creation time, deadline,
source and status, including the actual planting evidence of satisfied duties.
A future deadline is not restarted at H. The ordinary transition can fulfill it
with an actual planting action, or refuse an interval that would miss it.
The inherited harvest-history adapter separately preserves green-up and other
requirements; an opaque handoff alone does not claim complete feasibility.

### Cash and commitments

CommercialContinuationTerms can only append action prices, included carry rows
and capacity windows starting at or after H. It cannot specify opening cash or
replace reservations. All new evidence must be known at the original opening.
The expanded book re-admits every old and new row against the original currency,
MoneyBasis and quantity definitions. Carry exactly covers the original opening
through the new horizon; an Excluded treatment cannot change. Existing prices,
capacity windows and unit/basis coordinates cannot be overwritten.

At the fork, the actual balance, pending reservations with original creation
times, credited payment occurrences, source-id uniqueness map and per-contract
replay watermarks are copied unchanged. Only the immutable future terms expand.
The account retains its original payment lower bound, so complete historical
replays remain valid and idempotent; a changed or omitted pre-H receipt refuses.
Additional actual settlements can fund future work through the existing checks.
No new endowment can attach through with_commerce on any continuation.

### Physical harvest resources

An attached harvest-resource book is inherited with its exact accumulated use,
stand-acre declarations and dated limits. A window crossing H retains every
source debit; a hold, controller change or fork cannot restart its allowance.
Future windows must be declared in the original pristine book, before the source
policy acts. A continuation cannot attach a replacement book or introduce new
limits after observing the handoff. Missing applicable windows still refuse an
actual harvest; independent cash and requirement checks remain in force.

The normalized reference recipe commits the immutable resource terms, so paired
reference executions cannot silently use different capacities. The handoff also
retains the actual source resource-state digest. Source matching rechecks it,
and the source and child snapshots commit the complete inherited usage.
Environments without a resource book retain their existing record shape.

### Resources and publication

Plans retain the original ceilings. The total original-plus-tail year span must
fit max_epochs; cost/capacity/carry/history bounds still apply. Logical work is
charged before copying packed records, observations, duties and retained account
history and physical resource usage. One meter spans each freeze/fork/source-match invocation. A caller
composing these operations passes the returned remainder to its next phase.
Cancellation is checked before work and again immediately before publishing the
new child. Any failure returns no child and leaves the actual source unchanged.

## Refusals

Late freeze, unavailable future evidence or invalid horizon return 108. Missing
reference/source identities or inconsistent account-extension presence return
607. A foreign source, wrong controller, unfinished/absorbing handoff or changed
source state returns 218. New endowment attachment returns 612. Monetary,
quantity, carry and practical-capacity refusals retain their commerce codes.
Unsupported determinism returns 220; row/byte limits and logical stops remain
explicit. No failed or missing check grants feasibility.

## No claims

No calibrated forestry, legal authority, bank authentication, working-asset
appraisal, complete coupled-landscape value bound, registered feasible-rollout
admission, sealed evaluation, promotion or full bead closure. A finite reference
run still needs valid terminal coverage and once-only source/tail accounting.

## Stack, lifts and analogues

Uses the existing pure annual environment, growth state/clock, commercial
account and core canonical/logical-work types. No new dependency, lift or
analogue. Requirement-history and monetary joins live in their existing layers.

## Verbs and gates

No new CLI verb. continuation_execution tests use real annual growth,
regeneration and contract-cash kernels to check exact state inheritance,
open/satisfied duties, pending commitments, liquidity, immutable terms,
payment-history replay, evaluation restrictions, budgets and cancellation.
`continued_harvest_resources` exercises real source/tail cuts against shared
windows, immutable reference terms, exhausted inherited headroom, new dated
windows, checkpoint replay and resource-aware terminal coverage.
The required repository static checks apply before publication.

## Split or retirement

Moves with env. A future sealed scorer can supply admitted reference recipes,
world models, policy/contract authority and complete working-asset coverage
without allowing callers to substitute handoff state or reset inherited duties.
