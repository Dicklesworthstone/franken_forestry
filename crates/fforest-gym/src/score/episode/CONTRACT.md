# Supplied episode operating-cash contract

Status: a functional policy-to-operating-cash slice of §27.9 / BD-239.
The pure K4 adapter joins existing annual environment, K1 physical harvest and
K3 custody/contract/dated-value APIs. It performs no I/O, payment submission,
ledger mutation, calibration, sealing, terminal appraisal or promotion.

## Purpose, layer, closure and unlock

The `fforest-gym::score::episode` adapter (K4, §31.5) named in the status above.
Closure and unlock are the parent [fforest-gym contract](../../../CONTRACT.md)'s.

## Ownership and exclusions

### Endpoint and complete physical trace

`evaluate_operating_cash` accepts an ended Sim `AnnualEnvironment`, its complete
ordered `StepReceipt` chain and a supplied `OperatingCashEndpoint`. Only
ExternalTruncation is supported. The endpoint declares total-cash support,
rights, currency version/scale, economic basis, scenario draw, opening-time
discount rate and source/availability. It cannot accept a caller terminal mark
or relabel total contract cash as per-acre or per-share value. The horizon comes
from the completed environment. Opening-time declarations remain trusted input
facts; this API does not authenticate when a driver froze them.

Every step must belong to the same initial environment and extend the exact
trace chain. The final observation, live slab and stand clock must equal the
supplied ending environment. Every nonzero physical cut needs exactly one
matching immutable `HarvestBuckingReport` and `HarvestCustodyReport`. The whole
original removal report must match; matching only a source label or total is
insufficient. Final custody must retain precisely those ingress receipts and
original lots, in the same world at the physical horizon. The adapter reads
committed cuts and never removes trees again.

When the environment owns physical harvest resources, the original registered
stand acreage also governs the physical-to-commercial join. The evaluator
recomputes constructor-private exact use from the actual committed cut and
compares it with the exact sum of the bucking report's represented stems.
Bucking the same density removal over a larger or smaller acreage cannot evade
the resource charge or manufacture additional commercial stock. The comparison
uses bounded rational arithmetic and does not infer merchantable volume.

### Accepted delivery, invoice and actual contract cash

An `EpisodeContract` joins the delivery-invoicing report to its final cumulative
`CashReport`. The invoicing report must name the exact final custody snapshot.
Each accepted delivery can be invoiced at most once, and only one final replay
per contract is accepted. Later replay must preserve the frozen canonical
contract, product and money declarations and the entire original event history
as an unchanged prefix. Its through-time and knowledge time cannot move backward.
Every invoice preserves its issuance facts, evidence and rounding proofs.

Unique actual Advance receipts and InvoicePayment receipts tied to those
accepted-delivery invoices enter operating cash at their original settlement
dates. An invoice, due date, recognized revenue or open receivable does not
create cash. Invoice advance offsets consume the contract's available customer
credit and reduce principal; they create no second receipt. Market conservation
and exact event-prefix checks prevent overapplication or rewritten history.
`reconcile_delivery_contract` admits a contract with no new invoices, including
an advance-only history with empty custody, while preserving the same context,
delivery and prior-invoice guards. Uninvoiced deliveries, unpaid principal/holdback
and unapplied customer credit remain explicit in terminal inventory. Report
availability is retrospective and separate from each actor's decision-time
observation.

### Inherited receivables in a checked continuation

The continued evaluator may supply a private context for source receivables
and customer advances. It first recomputes the complete original operating
history. The tail must retain every original contract with unpaid principal,
holdback or unapplied advance credit, even when no source wood or invoice exists.
Collecting the original invoices may use the exact original delivery-invoicing
report. Additional invoices require a refreshed delivery-invoicing report bound
to the checked cumulative custody snapshot and extending the complete original
cash history. Original accepted-delivery provenance remains retained; fresh
tail contracts still require their own complete tail custody joins.

A checked contract extension preserves immutable terms, money definitions,
the entire event prefix, original invoice facts and all prior receipts. New
invoices may bill retained, previously uninvoiced deliveries on that same
contract and apply its actual available advance credit. Every appended invoice,
advance, payment and recognition event must occur strictly after the source horizon, with the
entire financial extension checked under the remaining work budget. Only new
receipt occurrences enter tail cash. Parent
cash receipts, including those at the handoff, can finance later work without
entering revenue twice. Distinct occurrences may share documentary evidence.
Unpaid final principal and holdback remain in terminal receivables; residual
advance credit remains a customer obligation. Either prevents complete value.

The market cash-extension proof binds both checked report digests and the
partition boundary, and survives checked merges and DCF records. This scoped
path is available only through the lineage-checked continued evaluator; a child
environment cannot be scored independently as a fresh ordinary episode.

### Inherited physical inventory

Unsold source lots and accepted but uninvoiced deliveries require a cumulative
tail custody snapshot. The market extension check preserves every source
origin, cut-ingress receipt, retired identity, event and exit. New ordinary
custody events must occur strictly after H. A new actual child cut at H can
enter through a complete chain of immutable harvest-ingress reports starting
at the exact source custody digest; each opening/closing pair proves its
order after source closing. The ordinary cut join independently checks each
report against a real child removal. Source cohorts retain
their original cut, availability and state-validity clocks; they are never
reseeded as fresh stock. The source's already checked ingress/origin roster and
the tail's actual new cuts must together cover final custody exactly once.

Source wood can remain in custody, be explicitly disposed, or be accepted and
invoiced under a fresh or checked inherited contract. A pre-H accepted delivery
can likewise be invoiced after H. New contract invoices, receipts and recognition events must
occur strictly after H. Original settled contracts need not be replayed only
to cover their old accepted exits: the source invoice coverage remains checked
and contributes no new revenue. Final unsold lots, uninvoiced deliveries and
receivables remain visible and withhold complete terminal value.

When the source has no outstanding physical stock or uninvoiced delivery, an
independent tail custody history remains supported. Reusing any source lot or
ingress identity instead selects the cumulative extension checks. A refreshed
inherited invoicing admission also requires cumulative custody, so an
advance-only empty source cannot supply an unproved later first invoice. H ingress
chains must be unique, complete and connected; equal dates alone supply no
ordering proof. Other same-H custody effects still need a supported ordering
path and remain refused here.

## Public types and formats

### Partial value and terminal inventory

No terminal mark is accepted. Every supplied residual right remains
`ValueCoverage::PartialValue`, even when the operating cash is positive.
`operating_enclosure()` describes only the declared operating endpoint. It is
not a bound on total ownership value and cannot, by itself, justify promotion.

The report separately retains the exact terminal forest/clock/custody digests,
per-stand physical stock summaries, active unsold lots with exact quantities,
uninvoiced delivered-event identities, open invoice principal and holdback,
per-contract unapplied advance balances,
and all regeneration obligation identities/statuses. These are unvalued assets,
customer obligations and requirements; their absence from operating cash is
explicit. Customer credit is not assigned an inferred refund date, remedy or
zero terminal value. A hard open
regeneration requirement is not assigned an invented price. Stock-sensitive
feasible continuation, once-only terminal liability assignment, full requirement
assessment and absorption/disposition scoring remain separate work.

## Invariants and guards

### Explicit costs, dates and conservative monetary bounds

Every applied non-abstention action needs an explicit nonnegative `ActionExpense`,
including zero. Its stable economic contribution identity binds the environment,
step, tier and action ordinal independently of the declared amount. Costs may
be prepaid but their settlement must stay inside the episode. Included carry
requires exactly one explicit cost per annual interval, paid at its closing;
exclusion requires a source available at opening. Missing, duplicate, foreign,
future-known or differently denominated costs refuse.

When an environment owns an `env::commerce` account, these declarations must
equal the charges committed by its complete commercial step history: action
identity, amount, settlement date, evidence and availability all match. Carry
exclusion or interval charges must also match. The final book digest must equal
the ending environment's account, and every credited cash receipt must occur
unchanged in an accepted episode contract replay. For every actually funded contract,
the complete retained funding report must be an exact prefix of the accepted
final replay, preserving the original terms, price and event history. Cash that
financed work cannot disappear or be attached to rewritten terms in the
retrospective score. Opening endowed cash is not
operating revenue. `recorded_commercial_costs` provides bounded, immutable
expense/carry views for constructing a request; the evaluator independently
checks the complete trace and custody joins.

The adapter builds a checked scenario expense set and joins it to checked actual
contract receipts with `CashSet::merge_checked`. This preserves scale, draw,
evidence, availability and source lineage, including a zero-receipt hold policy.
Evidence remains at most Assumed for these supplied expense declarations.
DCF discounts signed cash at its actual settlement dates and rounds the total
once. `discounted_enclosure` exports the original major-unit proof bounds to
minor-unit score bounds with outward endpoint rounding.

### Determinism, resources and receipts

All monetary arithmetic and interval exports remain exact/outward. The complete
report also calculates native floating terminal density summaries, so its
declared guarantee is `EPISODE_DETERMINISM = DeterministicPerIsa`. Exact and
BitwisePortable requests refuse before the main work reservation. The report
exposes and canonically binds its actual class.

Ceilings bound 4,096 annual steps, 256 cuts, 256 contracts, 64 rights, 65,536 joined
rows and 32MiB of admitted input/output bytes. Joined rows include terminal
physical records, even for a hold forest. Logical row work is reserved before
the joins, with cancellation checks between phases and at final publication.
Each called exact-arithmetic kernel has a bounded caller-lowered work ceiling;
this adapter does not claim one shared limb counter across those dependencies.
Any failure returns no report and leaves environment, custody and contract
objects unchanged.

Canonical records use `FFOREST-SUPPLIED-OPERATING-CASH-1`. They bind environment,
policy, complete trace, endpoint, physical/custody/invoice/payment identities,
expense and carry declarations, complete DCF input/output records, conservative
operating bounds, terminal inventory and determinism. They are supplied
execution receipts, not the authoritative sealed score format.
The `unapplied_advances` inventory field is present only when customer credit
remains, preserving ordinary no-credit record bytes.

`tests/episode_cash.rs` exercises complete and unpaid payment paths, delayed
settlement, unvalued terminal assets, source/context tampering, omitted/repeated
physical and financial contributions, cost completeness, temporal availability,
all cancellation polls, row budget, replay identity and determinism admission.
The no-argument `episode_cash` example executes both cut/replant and hold policies.
Its synthetic zero-rate known answer is $160,000 received minus $7,000 action
costs and $700 carry = $152,300 partial operating PV. Without payment, the same
$160,000 invoice produces only -$7,700 cash and remains a receivable. The example
retains 376.2 trees/ac and an unsold 1,600-tonne lot unvalued; its broad one-cluster
paired comparison is Inconclusive.

With `--settled 230`, the CLI example `episode_value` uses the shared gym
fixture to invoice both measured 1,600-tonne lots
at 230 cents per tonne and pays their actual open principal on day 61. The
operating difference is +36,000 cents. The guarded paired evaluator includes
the ending stands under one frozen table, yielding [−207,000, −142,200] cents
for harvest minus hold. The example tests cover the changes of ordering at
275 and 295 cents per tonne, replay and input bounds. `--unpaid` leaves two
receivables. `--pending-planting` leaves a priced but outstanding requirement.
Both withhold the guarded difference. These are synthetic discovery runs.

`tests/commercial_episode_cash.rs` joins actual commercial forest execution to
operating and terminal valuation. It covers reservation costs and paid carry,
settled timber cash funding later work, expense/evidence substitution, omitted
or changed credited payments, bounded cost extraction, and unexpired capacity
commitments withholding complete terminal value.

`tests/harvest_resource_value.rs` joins actual physical resource execution to
cash and continued valuation, rejecting mismatched commercial acreage and
withholding a separable terminal value both for unexpired resource windows and
for unsupported future harvesting after the declared windows expire.

`tests/continued_inventory.rs` exercises real inherited lots and delayed
invoicing, once-only settled source coverage, explicit disposal, missing final
coverage, retained cohort clocks, history loss, cutoff events and original-date
discounting through the checked continuation evaluator.
`tests/continued_inventory_contract.rs` extends an existing supplied contract
with additional delivered stock, preserving old receipts while collecting old
and new invoices, refusing changed histories or terms, and retaining unpaid
balances. `tests/continued_inventory_harvest.rs` combines inherited stock with
an actual new reference-policy harvest, including an exactly ordered cut at H,
and checks exact combined cut coverage and disconnected or duplicated chains.

## Refusals

Exact and BitwisePortable requests refuse before the main work reservation, and any
failure returns no report and leaves environment, custody and contract objects unchanged (see
Determinism, resources and receipts).

## No claims

No I/O, payment submission, ledger mutation, calibration, sealing, terminal appraisal or
promotion; its records are supplied execution receipts, not the authoritative sealed score format.

## Stack, lifts and analogues

Uses the gym annual environment and the fforest-growth and fforest-market APIs named in the
status above; no franken-stack crate directly, and no lift or analogue row.

## Verbs and gates

Serves no CLI verb. tests/episode_cash.rs and the episode_cash example exercise it; the
parent's GATE-GYM-* rows will measure it, and none is recorded.

## Split or retirement

Follows the parent fforest-gym contract.
