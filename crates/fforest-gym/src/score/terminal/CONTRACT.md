# Supplied episode forest-value contract

## Purpose, layer, closure and unlock

`fforest-gym::score::terminal` is a K4 supplied-model slice of §27.9 / BD-239.
It joins checked operating cash to stock-sensitive frozen forest continuation
and future regeneration provisions. Closure and unlock follow the parent gym
contract; BD-239 remains incomplete.

## Ownership and exclusions

The evaluator reads an ended annual Sim environment and its complete operating
cash evidence through `score::episode`. It accepts no caller terminal amount or
horizon. Actual ending stock, management age and handoff date determine queries.
The frozen recipe partitions all declared forest rights into disjoint stands.
Each table must share the exact rate, total-money basis, currency version/scale
and carry convention of the operating endpoint.

Each continuation statement binds world, landbase, calendar, tree-list identity
and a bounded supported live-species roster. Actual live species are checked at
the ending slab; changing species through planting cannot silently reuse an
inapplicable table. Species membership is an applicability guard, not evidence
of a calibrated biological model. Source-specific site and model assumptions
remain the responsibility of the supplied reviewed statement.

Unsold timber, uninvoiced deliveries and receivables remain explicit unvalued
assets. Any such asset prevents a total ownership bound. No cash is invented
from delivery, invoice issuance or an open receivable.

Unapplied customer advances remain explicit per-contract obligations and also
prevent a complete total. Their actual receipts enter dated operating cash
once, and later invoice offsets reduce the available credit without another
cashflow. A residual credit balance is neither ignored nor assigned an inferred
refund date, remedy or zero value. Fully applying that credit clears only this
represented obligation; the supplied model makes no claim of complete legal
performance under a real-world contract.

An attached commercial account's unexpired capacity reservations remain
explicitly unvalued commitments. They prevent a complete total because the
current separable forest tables do not evaluate that constrained continuation.
Expiry is determined by the actual annual environment at its handoff boundary.

Known physical harvest-resource windows extending beyond the handoff are also
explicitly incomplete terminal coverage, including future windows with no usage
yet. Independent stand tables do not establish feasibility under shared stem
or treated-area limits. An actual reference continuation inherits and enforces
these limits. Expiry does not establish supported future harvesting: the owned
book still refuses a nonzero cut without a current declared window. Resources
whose entire window roster has expired therefore produce the distinct
MissingHarvestResourceContinuation reason. Current separable tables contain no
resource-regime coordinate or explicit release proof; every attached resource
book keeps the total incomplete. Actual operating cash, stand marks and checked
requirements remain inspectable. No missing future operating declaration or
unconstrained regime is inferred from a table.

`evaluate_guarded_episode_value` also audits the complete constructor-private
guarded history against the actual ending environment. Its ordered receipts
must equal those used for operating cash, and both reports must bind the same
environment, trace and handoff. Audit, join and valuation share one logical
budget. The resulting `GuardedEpisodeValue::compliant_total` is available only
when value coverage is complete and every supplied requirement is Compliant.
Paying or pricing a future planting provision cannot turn an unresolved hard
duty into compliance. Retrospective reporting derives the audit boundary from
the actual ending environment; it never accepts a caller-selected horizon.

`evaluate_paired_episode_value` and its guarded counterpart recompute both
actual episodes against one frozen recipe, common opening state and observations,
and annual model/random conventions. They difference the original dated cash, future
provisions and conservative terminal endpoints before one discount rounding.
Only complete identical handoffs cancel shared terminal uncertainty; equal
stock aggregates or table cells alone do not. Both-arm coverage is required for
a contrast, and both compliant requirement audits are required for
`compliant_contrast`. See [`paired/CONTRACT.md`](paired/CONTRACT.md) for the
handoff identity, uncertainty deduction and byte-exact replay contract.

### Executed reference continuation

The continued evaluator recomputes original operating cash and the actual
lineage-bound reference tail. One unchanged endpoint and original valuation
date price all dated cash. The source and tail preserve declared growth,
observation, survival and random conventions. Original handoff marks and future
provisions are not added to the final result: only actual cash, the tail's final
mark and its remaining provisions contribute. A finite trajectory alone cannot
create a complete continuation bound. Source unsold wood and uninvoiced deliveries
carry through checked exact cumulative custody. Original receivables and customer
advance credit carry through exact original contract/event prefixes, with only
new receipts after the handoff entering tail revenue. Refreshed inherited invoices
must bind that cumulative custody and may consume available advance credit.
Every original contract with an unpaid balance or unapplied advance must remain
represented. Unpaid final balances, remaining advance obligations, unsupported
final assets, reservations, unexpired physical-resource windows, missing future
resource support or table coverage withhold the total.
The guarded entry point freshly audits both histories using the derived
ContinuationRequirements and resolves only exact inherited pending duties
fulfilled on time. See [`continued/CONTRACT.md`](continued/CONTRACT.md).

### Paired executed continuations

The paired continued evaluator recomputes two original episodes and their
reference tails. Both original openings and declared dynamics must agree, as
must the normalized reference recipe, future terms and final horizon. It joins
all original dated cash and only final marks and provisions before rounding.
Shared terminal uncertainty cancels only for complete identical final handoffs;
otherwise both arms' bounds remain. Missing coverage in either arm withholds
the contrast. The guarded variant requires the same original normalized rules
and compliant audits across all four histories. Actual inherited harvest
histories may differ. Replay rechecks the full result on one remaining budget.
See [`continued_pair/CONTRACT.md`](continued_pair/CONTRACT.md).

## Public types and formats

`FrozenEpisodeValuation`, `StandContinuation` and `FrozenRegenerationCost` form
the immutable author-side recipe. Recipe, table, endpoint, discount-rate and
cost evidence must exist by recipe freeze, no later than the opening decision.
This checks declared times; it does not authenticate them or create a sealer.

`EpisodeValueReport` retains operating evidence, each physical stand query,
fallback reasons, obligation accounting, unique future planting provisions,
discount proofs, conservative monetary bounds and the remaining logical budget.
The registered §20.8 `FMT-CAPPROG-1` continuation family uses version 1 and
explicit `SuppliedEpisodeValuation` / `SuppliedEpisodeValue` kinds. It binds the
actual trace, forest/clock/custody handoff and recipe, and embeds child records.
These kinds cannot be decoded as a complete ValueOpinion or sealed receipt.
`FrozenEpisodeValuation::from_p8` checks exact field sets, restores and rechecks
every table on a shared remaining budget, re-admits the recipe and demands
byte-identical re-encoding. `replay_episode_value` recomputes the actual episode
and compares the full recorded result; report bytes alone cannot create a score.

## Invariants and guards

### Actual stock and conservative value

Queries use actual terminal age, density and/or basal area as required by the
table. Native floating stock summaries convert exactly into bounded rational
coordinates; unrepresentable values remain unsupported, never clamped. Missing
error review, unsupported stock/species or uncertified table direction returns
an incomplete result without a forest or total bound as applicable.

Cash, continuation at the actual horizon and future costs at their due dates
are discounted on the same frozen rate. The total discounts original signed
cash and both mark endpoints before one final rounding; it never sums rounded
component displays. Monetary proof bounds export outward to minor units.

### Obligations and once-only costs

A satisfied duty refers to its actual planting action, whose explicit expense
is already required by operating-cash admission. It receives no future charge.
Open duties on one stand share one future planting provision because the annual
environment's planting transition fulfils all open duties on that stand. The
expense occurs once at their earliest original due date. Every duty retains its
own deadline/status and references the shared provision, preventing downstream
double counting. Missing costs remain explicit and prevent total scoring.
An outstanding duty remains legally outstanding even when its cost is provided.
The evaluator does not discharge duties or certify general feasibility.

### Resources and atomicity

Recipes admit at most 4,096 stands, 64 disjoint rights, 256 supported species per
stand and 32MiB of continuation records. The operating endpoint's row ceilings
also apply. Table queries share the remaining episode logical work budget, and
reading actual live-species records is charged. Exact-arithmetic dependencies
each retain their bounded caller-lowered limb-work ceiling. Cancellation is
checked between phases and at publication. Failure returns no report and
mutates no physical, custody, contract or controller state.

Native stock summaries retain `DeterministicPerIsa`; exact and portable
determinism claims remain refused. Monetary arithmetic is exact/outward.

## Refusals

Foreign endpoints, roster/context changes, duplicate rights/duties and changed
species applicability statements refuse with 218. Inconsistent monetary bases
use 115; unavailable freeze-time evidence uses 108; overdue open planting uses
606; bounded resource or cancellation failures remain explicit. Continuation,
operating-cash and exact-arithmetic refusals propagate without fabricated bounds.

## No claims

No calibrated forestry continuation, feasible-rollout fallback, coupled
landscape value, working-asset appraisal, absorption/disposition endpoint,
authenticated freeze, sealed harness, promotion or complete BD-239 closure.
The tests' continuation surfaces are explicit synthetic assumptions.

## Stack, lifts and analogues

Uses existing K4 episode/continuation/environment APIs, K1 physical state and
K0 exact money/canonical records. No new external dependency, lift or analogue.

## Verbs and gates

No CLI verb. `tests/episode_value.rs` exercises actual-state valuation, dates,
missing assets/proofs/costs, species changes, evidence timing, budget and final
cancellation. Module tests cover exact stock conversion and overlapping duties
sharing one provision. Parent gym gate rows remain unrecorded.
`tests/guarded_episode_value.rs` additionally exercises the actual-rule/value
association, foreign or incomplete history, pending duties, later reporting,
shared budgets and final-publication cancellation.

## Split or retirement

Follows the parent gym contract. A future sealed endpoint may reuse this pure
accounting path after supplying authenticated continuation and asset coverage.
