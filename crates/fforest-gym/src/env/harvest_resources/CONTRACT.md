# Owned physical harvest resources contract

## Purpose, layer, closure and unlock

This K4 supplied annual-environment boundary implements an executable part of
BD-231 F-5: shared physical harvest limits that debit actual thin and final-cut
quantities. Contract version 1. Determinism follows the annual environment's
DeterministicPerIsa physical growth and exact deterministic resource arithmetic.

## Ownership and exclusions

The book owns an immutable complete stand-acre roster, supplied resource sources,
stand membership, nonoverlapping dated windows, exact opening usage and private
cumulative usage. Every successful annual transaction publishes forest,
controller, clock, obligations, optional commercial account and this book
together. Its two metrics are represented stems removed and whole declared stand
acres treated by a nonzero harvest. A thinning treats the whole declared stand.

growth::harvest owns physical cutting and constructor-private exact-use proofs.
env::commerce owns cash and node/product reservations. env::requirements owns
supplied green-up, retention, annual clearcut-count and planting requirements.
score owns terminal and realized value. Merchantable volume, polygon footprints,
delivered products, legal authority and external source authentication are not
inferred here.

## Public types and formats

HarvestResourceSpec contains HarvestStandArea, HarvestResource and
HarvestResourceWindow declarations. HarvestMetric and HarvestResourceKind make
each coordinate and Capacity or Allowance check explicit. Allowance maps to the
existing Aac guard, but does not assert a statutory or volume-based AAC.
AnnualEnvironment::with_harvest_resources attaches only at a pristine original
opening. HarvestResourceState exposes immutable bindings, declarations, acreage,
usage and outstanding-window queries. No public constructor can fabricate state.

current_window selects only the resource interval active at the book's current
boundary. remaining computes a bounded exact accounting remainder for a named
window, including historical/future rows; it makes no availability claim by
itself. Unknown identities remain absent. Neither query rounds or narrows the
result to a wire scalar. The ObservationState view exposes the actual staged
closing book to explicit observer callbacks. A provider may select an exact
capacity predicate into an admitted ActorFrame; the book is never automatically
exposed to the actor. The published original/current view remains available to
the driver through AnnualEnvironment::observation_state.

StepReceipt::harvest_resources exposes an optional HarvestResourceReceipt with
opaque exact-use proofs, complete per-action charges and pre/post book digests.
Canonical version-1 diagnostic records use distinct kind tags in the registered
FMT-GYMTRACE-1 domain. The declaration binding includes source availability, full
measurement/unit definitions, normalized stand membership and windows, and the
original world, landbase, calendar, lists and opening. It excludes policy
identity, enabling the same declared regime in paired policy continuations.
The current-state commitment includes all cumulative usage and its boundary.
There is no untrusted-byte restore API or new persisted format. Environments
without a book retain their prior canonical record shape.

## Invariants and guards

### Complete and exact physical accounting

Every environment stand has exactly one positive exact registered-acre quantity
and membership in at least one resource. The embedded acre definition is checked
against the supplied registry and immutable quantity definition. Binary64-origin
acreage and basis substitution refuse. Every actual positive harvest needs a
current half-open window for every applicable resource. A zero removal consumes
zero stems and zero treated acres and needs no current resource window.

The complete proposed annual batch is decoded first. Each stand's prepared cut
is quantified once from exact stored binary32 opening and residual densities,
using growth's opaque proof; rounded removal summaries are never authoritative.
Opening usage, retained usage and every current thin or final cut compete jointly
for shared limits. Every action participating in an exceeded window receives
the failed Capacity or Aac guard. Input order cannot choose a winner. Computed
checks only strengthen supplied checks. Missing windows refuse before physical
growth. The actual atomic cycle must commit the same context, source, opening
and closing cut identities as each charged proof.

### Time, inheritance and atomicity

Sources must be available by the original opening. A window beginning earlier
needs explicit cumulative prior usage, including an explicit zero when none was
used. A future or newly opened window cannot claim nonzero prior use. Negative
limits, overlapping windows, duplicate identities and overused opening states
refuse. Usage is retained by immutable window identity; holds and Reserve actions
never reset it. Future windows are declared at the original opening and inherited
with actual usage by env::continuation. A continuation cannot replace the book.

All annual entrypoints use the same private preflight before advance_cycle_batch,
including raw step and environments without commerce. Only the staged snapshot
is changed. Physical-rule, growth, observer, bounded-work and cancellation
failures discard all provisional usage and every other staged change.
Discovery checkpoint/restore binds and clones the entire book. An outstanding
resource window, including a future one, remains a coupled terminal constraint
for score. Expiring the last declared window does not authorize unrestricted
future harvest: actual nonzero cuts still require a current resource window.
Terminal scoring therefore withholds a complete standing-forest value when
future resource support is missing, as well as while declared windows remain
outstanding.

### Bounded work

Resource, window, membership, metadata and canonical-byte ceilings are checked
before sorting, allocation and nested proof decoding. Immutable declarations are
shared through Arc; retained exact usage is charged before the snapshot clone.
Cut preparation, proof construction, exact limb arithmetic, membership/window
scans and record encoding consume bounded logical work. Cancellation checkpoints
surround these phases. Exact arithmetic does not silently round or overflow.

## Refusals

Missing sources, historical usage, stand coverage or an applicable current
window return 607. Future evidence, fabricated future usage and wholly expired
opening windows return 108. Joint capacity/allowance excess returns 606.
Foreign, duplicated, changed or incomplete identities and late reattachment
return 612. Nonphysical acreage returns 107 and changed immutable unit
definitions return 109. Negative opening usage returns 110. Canonical failures
return 218. Row and byte ceilings return 624. Exact arithmetic preserves its
bounded core refusal; exhausted exact work returns 242. Logical work and
cancellation propagate KernelStop. No refusal publishes staged state.

## No claims

No complete BD-231 closure, statutory AAC, merchantable volume, cut footprint,
sealed authority, real-world compliance, source authentication, policy quality
or automatic learning is claimed. Explicit supplied area and limit assumptions
remain assumptions even when every exact check passes.

## Stack, lifts and analogues

Uses S0 canonical identities, registered quantities, exact wide arithmetic,
logical work and cancellation, plus K1 growth's constructor-private harvest
quantification. No external dependency, lift, clock, I/O, thread, network or
randomness is introduced.

## Verbs and gates

No CLI or MCP verb. tests/harvest_resources.rs exercises actual joint overbooking,
mixed thinning/final cuts, unequal acreage, exact binary32 near-boundary removal,
zero harvests, missing windows, retained multiyear usage, normalized declaration
order, changed definitions, independent guards, checkpoint replay and complete
transaction rollback. Continued-resource and terminal-value tests exercise
inheritance and score integration. Existing annual and commercial suites remain
regression gates; broader F-5 and bead acceptance remain open.
tests/resource_feedback.rs additionally executes a checked adaptive policy,
half-open quota rollover, wide exact remaining fractions, failed/future observer
rollback and inherited depleted observations. The commercial suite composes the
same observed state with owned cash and complete guarded harvest history.

## Split or retirement

A future volume-based harvest allowance must add a separately admitted physical
volume coordinate and source; it cannot reinterpret represented stems as volume.
A future fulfillment path must consume identified resources without resetting
prior usage or losing the charged physical proof. Move this contract with the
owned boundary if the complete event-driven environment supersedes this slice.
