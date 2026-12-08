# Supplied annual commercial account contract

## Purpose, layer, closure and unlock

This K4 env slice executes current-window capacity reservations and owns the
cash that funds annual decisions. It extends the supplied annual environment
toward BD-231/233 F-5 and F-15. One successful transaction publishes controller,
forest, clocks, obligations, observation, cash and reservations together. It is
usable with the computed harvest-requirement path.

## Ownership and exclusions

The book freezes explicit scenario sources, opening cash, exact action cost
menus, carry treatment, practical capacity windows and opening commitments.
Every expense is a supplied nonnegative total, including an explicit zero.
Action costs settle at the opening decision; included carry settles at the
closing boundary. Opening capital is a liquidity endowment, not episode income.

The slice admits actual Advance and InvoicePayment receipts from checked
contract cash replays. Invoices, recognition and due dates supply no funding.
Applying an invoice advance offset creates no receipt and does not debit cash
again. The receipts are supplied occurrences, not bank authentication. The
episode scorer separately ties credited occurrences and retained funded
contract histories to its accepted custody, delivery, invoicing and cash chain.

Reserve consumes the current declared node/product capacity window. It does not
harvest, transport, deliver, invoice or transfer ownership. Sell and Measure
remain unsupported. Physical harvest capacity and supplied stem/treated-area
allowances are enforced by the optional owned `env::harvest_resources` book
against actual cuts. Independent legal rules,
cash authority and source admission remain explicit external checks. No
reservation cancellation, resale, refund, cross-account credit or credit line
is inferred.

## Public types and formats

CommercialBookSpec contains CommercialActionCost, CommercialCarry,
CapacityWindow and OpeningReservation inputs. AnnualEnvironment::with_commerce
attaches them only to a pristine original opening and changes its initial binding.
CommerceState exposes immutable balance, pending-reservation and retained
funding-report views.

CommercialStepInput holds complete current CashReport replays.
step_with_commerce uses a four-argument observer that can deliver the staged
closing commercial state through declared ActorFrame channels.
step_with_requirements_and_commerce composes the same account with the complete
guarded harvest history. An attached account refuses the legacy step entry
point, preventing a route around owned cash and capacity.

step_observed and step_with_requirements_observed expose the complete staged
ObservationState, including both the closing commercial account and optional
physical harvest resources. An attached account requires Some(CommercialStepInput)
on these composable entrypoints. Existing commercial observer signatures are
preserved through adapters and produce identical canonical transitions when the
provider returns the same admitted frame. Only explicitly selected channels
reach the next actor decision.

StepReceipt::commerce returns an optional, constructor-private
CommercialStepReceipt with charges, explicit carry, newly credited opaque cash
receipts, new reservations, balances and pre/post book digests. No-commerce
successful receipt bytes retain their original shape.

Diagnostic canonical payloads use version 1, distinct kind tags and the already
registered FMT-GYMTRACE-1 digest domain. There is no restore-from-untrusted-bytes
API or new persisted format. The records do not claim the complete plan's
eight-variant gym event trace. Discovery checkpoint/restore clones and binds the
entire private account; evaluation-mode checkpoint restrictions stay intact.
The funding-history cache is serialized only when actual cash has been admitted,
preserving empty and unfunded account records. Both advance-funded and
invoice-funded account digests bind their complete retained cash reports.

## Invariants and guards

### Cash, evidence and time

All monetary inputs share the admitted immutable FA currency version, scale and
MoneyBasis definition. Exact checked integer minor-unit addition/subtraction
cannot wrap or round. Every frozen source is explicit and available by opening.

Each non-abstention action requires one exact matching cost with a half-open
validity window. Overlapping prices for one action refuse. The full batch plus
closing carry must fit opening cash after admitted credits. No future intra-year
receipt may fund the decision, even if the final net cash would be positive.
A hold must still fund its included carry.

Cash replay through/as_of must be no later than the current opening. Payments
predating the episode opening refuse, avoiding an implicit opening-capital
reconciliation. A receipt event and its source occurrence are credited only once
across contracts. Repeated unchanged historical receipts remain valid and add
zero cash. A contract replay cannot retreat in time, change or omit any
previously credited receipt, or reuse an occurrence under another contract.
After an actual receipt funds a contract, the account retains its checked immutable
CashReport. Later funding reports must extend its complete canonical inputs and
event prefix, including when they contain no new receipt. Retrospective episode
cash must likewise extend the retained funded report. An unchanged cash amount
cannot substitute a different contract price, money definition or prior history.

### Exact practical capacity

Every window has an explicit node, product, source and registry-admitted
ExactValue. Mass, volume and board-foot coordinates retain all basis tags and
the complete immutable unit definition. No automatic conversion, binary float
comparison or tolerance enters capacity accounting.

One node/product retains the same full quantity basis and immutable unit
definition across all windows, including adjacent or disjoint windows: a raw
Reserve intent cannot silently switch between green and dry mass or other
coordinates when time advances. Its capacity windows cannot overlap. Opening commitments,
prior pending reservations and the complete current batch all consume the same
window. All competing actions refuse when the batch exceeds capacity; input
order does not select a winner. Pending commitments expire at the half-open
window end and otherwise survive annual steps and checkpoints. The commercial
receipt retains even a reservation whose window ends at the closing boundary.

### Atomicity, visibility and resources

Only the private cloned snapshot receives provisional credits, charges and
reservations. Every later physical-rule refusal, model/observation failure,
resource exhaustion and final cancellation discards that whole staged state.
The observer can inspect the staged closing account before it is committed;
the next controller sees only the resulting admitted ActorFrame.

Spec menus are indexed by canonical action identity; no repeated full cost-menu
scan is needed at each decision. Logical work charges cover input/history rows,
quote candidates and capacity scans. Explicit capacity, cost, history and byte
ceilings bound inputs and records. Exact arithmetic refuses overflow. All
canonical row orders and logical action ordinals are deterministic.
Retained reservations, credits, replay watermarks and funding histories
are charged before the owned snapshot is cloned, including steps with no new
cash reports. Exact prefix comparisons use the remaining bounded work budget.

### Frozen future terms and inherited accounts

CommercialContinuationTerms appends future action prices, included carry and
capacity windows for env::continuation. Freeze occurs before the original first
decision, using the same money and quantity definitions. Old rows are retained;
new rows cannot rewrite an interval before H, overlap an existing quote/window,
change a node/product's basis or switch carry treatment. Included carry must
cover the complete original-plus-tail interval.

The actual handoff balance, reservation identities/times, credited occurrences,
funding histories and replay watermarks are inherited unchanged. The original payment lower bound
is retained, so historical cumulative reports can be checked without crediting
old payments again. No original opening cash is added at the fork. A continuation
cannot attach a replacement account through with_commerce. See
[`continuation/CONTRACT.md`](../continuation/CONTRACT.md) for the opaque source
binding and reference-execution rules.

## Refusals

Missing costs, capacity windows, account attachment or sources return 607.
Future or unavailable evidence, expired replay chronology and out-of-episode
payments return 108. Joint liquidity or capacity breaches return 606. Foreign
worlds return 308; currency/basis, unit or quantity mismatches preserve their
S0 codes. Duplicate, changed or omitted payment occurrences and account
reattachment return 612. Row/byte ceilings return 624. Logical stops propagate
KernelStop and publish no state. Independent failed or indeterminate guards
cannot be strengthened into permission.

## No claims

No completed BD-231/233, statutory compliance, real-world authority, title
transfer, payment authentication, sealed role boundary or policy improvement is
claimed. A reservation is a capacity commitment; it is not a delivery or a
valuation. Pending commitments require explicit treatment in terminal scoring
and cannot silently inherit a separable standing-forest total.

## Stack, lifts and analogues

No new external dependency. Uses S0 exact quantities, currency/basis identities,
canonical encoding, logical budgets and cancellation; K3 opaque contract cash
replays and ValueSource; and the existing annual physical/requirements path.
No clock, filesystem, network, thread, I/O or randomness is introduced.

## Verbs and gates

No CLI or MCP verb. tests/annual_commerce.rs exercises actual growth and
commercial commits, complete-batch overbooking, inherited commitments, exact
scales and units, cash timing and replay integrity, actor feedback, raw-step
bypass, checkpoint replay, atomic observation/cancellation failure and composed
harvest guards. `tests/continued_advances.rs` exercises actual zero-endowment
source and tail operations funded by customer advances before delivery, followed
by once-only cash scoring and invoice credit application. Existing annual,
requirement and score suites remain regression
checks. Broader gate and bead acceptance remains open.

## Split or retirement

Split sale/title transfer, measurement acquisition or dated operating events
only when their complete semantics exist. A future capacity fulfillment path
must consume identified reservations without double allocation and retain the
cash/trace association; a richer finance model must preserve the explicit
opening-capital and receipt reconciliation boundary.

