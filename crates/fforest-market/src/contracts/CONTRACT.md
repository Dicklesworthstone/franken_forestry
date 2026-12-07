# fforest-market::contracts contract

Status: partial implementation of BD-191 (§0.4), supplied invoicing and actual-cash replay.
Arithmetic is exact, with explicit invoice/holdback money exports and immutable diagnostic results.

## Purpose, layer, closure and unlock

Contracts is a K2 boundary in the main-closure fforest-market crate. The same-layer order is
market < contracts < woodflow. This slice calculates invoices and replays supplied payment
records. It imports no woodflow or value implementation and performs no external action.

## Ownership and exclusions

replay_contract_cash admits one supplied contract's terms and ordered event history. Pay-as-cut
billing requires a supplied scale source, delivered billing requires a supplied acceptance source,
and lump-sum standing billing uses the explicit closing amount. The calculation checks these
declared source kinds; it does not authenticate a scale ticket or infer legal acceptance.

Invoice issue creates a receivable, explicit recognition records track separately supplied accrual,
and only supplied advance/payment receipts create cash. The contract's payment period defines an
invoice due date; it never supplies an actual payment date. There is no forecast that invoices will
be paid, no bank operation, no automatic tax disposal, and no contract state-machine facade.

## Public types and formats

ContractContext supplies admitted quantity, money-basis and currency definitions, with a product
registry required for measured pricing. Fixed lump sums need no fabricated product.
CashReplayRequest binds ContractTerms, a complete ordered ContractEvent history and through/as-of
boundaries. The terms and report retain the full WorldKind and ContractId.

CashReport retains invoices, supplied recognitions, payment receipts, exact balance totals,
input/result identities and weakest evidence. cashflows returns core DatedCash values at the
actual receipt dates for the existing S0 discount routine. These canonical diagnostic records
are not the complete frozen FMT-OFFER-1/FMT-LOT-1 schemas or authenticated financial postings.

`later.check_replay_extension(previous)` checks ancestry between two constructor-private
cumulative CashReports. It requires the same canonical version, method, terms, product and
money declarations, the entire earlier event sequence as an exact prefix, and every earlier
receipt unchanged. Both through and as-of boundaries must be monotone. This shared check
does not itself select cash, authenticate payments or impose a consumer's future-cash cutoff.

`later.check_continuation_extension(previous, work_limit)` additionally partitions a closed
accounting horizon: every appended event must occur strictly after the earlier through date.
This includes invoice and recognition events that create no cash. Original events at the
boundary remain in the retained prefix. Canonical input bytes are budgeted before decoding;
the returned comparison work charge can be retained by a composing consumer.

## Invariants and guards

Measured invoicing uses exact price × quantity / explicit positive price denominator. The full
product/method/unit/basis coordinate is checked; no conversion or grade mapping is inferred.
Gross is exported once under explicit HalfEven money rounding. Holdback is calculated from the
invoiced gross and retains its own rounding record, as specified by BD-191. Zero amounts still
require valid money and physical contexts. A superseded product specification is refused at use.
Evidence includes the required use and certification standards, even when their product
registration has a stronger evidence class.

Each supplied advance receipt creates cash and one pool of unapplied credit. Invoice offsets
debit that shared pool once. Principal payments and holdback releases cannot exceed their
respective outstanding balances. Every invoice satisfies:

gross = applied advance + paid principal + released holdback + open principal + held.

The complete contract also satisfies:

invoiced gross + unapplied advance = actual cash + open principal + held.

Recognition is a separate supplied instruction bounded by the invoiced amount; it creates no
cash and never changes these balances. Occurrence IDs and source-occurrence IDs are unique;
documentary EvidenceRefs may repeat. Same-time events preserve the supplied sequence, so an
advance cannot fund an earlier invoice by a hidden reordering.

The complete replay is staged. A late invalid event returns no partial result. Input counts,
metadata and canonical bytes are bounded, and arithmetic uses the existing WorkBudget.
Extension checking retains those constructor-enforced bounds. Event-prefix equality includes
old occurrence IDs, amounts, dates, evidence and equal-time order; matching totals cannot
replace it. A later replay may add actual payments without rewriting the original obligations.

## Refusals

Existing completed refusal codes cover malformed terms, chronology, duplicate occurrences,
context changes, incompatible quantities/money, resource limits and conservation failures.
Per-load actions under lump-sum standing refuse 160; stale product editions refuse 214.
Replay extensions use 108 for backwards report boundaries, 214 for changed declarations or
event prefixes, 115 for changed money definitions and 218 for missing or changed receipt identity.
This slice does not invent legal-transition, title, tax or contract-authority decisions.

## No claims

Supplied terms and receipts do not establish a signed contract, actual bank verification,
ownership, treatment authority, mill acceptance, title transfer, tax treatment or recognition
policy. The result is a NotCertified diagnostic over the supplied history. Full BD-191 state
machines, remedies, defaults, escrow adjudication, refunds, signed offers, partner feeds,
registered verbs and formal gate completion remain separate work.

## Stack, lifts and analogues

Uses S0 admitted quantities, exact money, bounded fractions, explicit ForestTime boundaries,
canonical records and content identities, plus the supplied product catalog and evidence meet.
Discounting uses the existing core DatedCash/discount API; there is no duplicate PV engine.
The kernel performs no I/O, clock access, randomness, ledger writes or external communication.

## Verbs and gates

Library validation exercises source-form guards, invoice and holdback rounding, unpaid invoices,
partial payments, shared advances, overpayments, duplicate receipts, chronology, context guards
and atomic failures. The net-0/net-60 fixture has equal invoiced/recognized amounts and different
actual-date cash PV. No registered command or full BD-191 completion is claimed.
`contract_cash_extension` also exercises exact cumulative replay ancestry and its checked
future-receipt bridge into value, including partial installments and holdback releases.
`contract_continuation_extension` exercises subsequent invoices on the same contract,
noncash backfill refusal, exact boundary retention and bounded continuation admission.

## Split or retirement

Contracts remains in fforest-market at M2. Preserve this boundary below woodflow and value as
the full admitted contract state machines and event schemas are implemented.
