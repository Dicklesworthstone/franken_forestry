# fforest-market::woodflow contract

Status: partial implementation of BD-191, BD-192, BD-193, BD-194, BD-195, BD-197 and BD-207 (§0.4). Versions: exact-haul-v1,
monthly-haul-assessment-v1, whole-trip-truck-capacity-v1, fixed-stock-allocation-v1, supplied-arc-bucking-v1,
supplied-custody-v1, supplied-degradation-v1, allocation-custody-v1, supplied-quota-bucking-v1 and
supplied-bucking-quotas-v1, dated-fleet-period-throughput-v1, supplied-log-merchandising-v1 and
delivered-custody-invoicing-v1, supplied-harvest-bucking-v1 and supplied-harvest-stock-v1.
Arithmetic is exact and pure.

## Purpose, layer, closure and unlock

Boundary module of fforest-market (§31.6), K2 market/operations, main closure, unlocked at M0.
It evaluates caller-supplied freight/netback inputs, joins them to the existing monthly RoadNetwork
compiler output, and calculates whole-trip fleet throughput from explicit capacity inputs.
It allocates supplied realized cut across shared outlet headroom within a dated monthly window,
with an optional shared fleet throughput bound.
The economics answer concerns one product identity, market node, quantity basis and season.

## Ownership and exclusions

evaluate_haul implements the §17.6 economic reach calculation with six separately priced freight
leg kinds. assess_routes reads the public RouteTables::route and provenance interfaces, preserving
each month's actual distance, path, road-class mix, distance basis and evidence. truck_capacity
uses explicit payload, operating hours, cycle components, trafficable days and fleet size.
allocate_fixed consumes paired immutable haul economics and route assessments, supplied stock, and explicit
period headroom. Closure and curtailment adjustments carry both availability and effective dates.
allocate_fixed_with_fleet additionally binds already-checked TruckCapacity results to explicit
operating dates and debits one shared fleet bucket across all units and outlets.
optimize_bucking selects complete cut patterns over caller-supplied qualified arcs. It does not generate taper
geometry, infer product qualification, render log rules or construct a PriceMatrix from observations.
merchandising::compile_merchandising supplies a checked front end: it qualifies supplied log facts against
market::products, validates consumed geometry, and constructs arcs from explicit whole-log economics.
optimize_bucking_with_quotas searches all complete paths in the supplied graphs under up to eight explicit caps.
slate_quota::optimize_bucking_quotas jointly chooses one complete pattern per stem from caller-supplied slates under
finite shared outlet/product capacities. The solver's exact optimality scope is the supplied slate roster.
replay_custody applies supplied lot events atomically; check_custody_closing compares an independent declared
closing roster. project_degradation_utc computes per-cohort quality/value outcomes without changing stock.
build_allocation_custody explicitly attributes original cut cohorts to allocated and stranded balances and
constructs their conserving custody split/merge trace. It requires the caller to select OldestCutFirst.
invoice_deliveries derives invoice sources from accepted-delivery exits in an immutable CustodyState
and runs the existing contracts replay. Product, quantity, lot and delivery date are read from that state.
The contract/outlet association is an explicit supplied declaration, not verified counterparty authority.

Source prices, cost levels, product qualifications, applicability coordinates, payload rules and
cycle durations belong to the caller. No empirical cost, legal payload, travel time, trafficable
day count or margin is inferred. Required margin is explicit; a caller may deliberately supply zero.
Payload jurisdiction labels and source references are retained declarations, not verified law.

The landbase loader implements LandbaseView. Its oracle replay checks claims, gaps and
provenance before exposing RouteTables to woodflow. The supplied ProductSpec catalog lives
in market::products. Its partner registry-file loader, FreightCard, admitted market-state histories,
contract admission, pricing feeds and dispatch remain separate work. Direct BuckArc inputs retain
caller-qualified product identities; the optional merchandising compiler performs supplied-fact qualification.
These kernels do not complete BD-193 or BD-197.

### Logging costs at a supplied operating point (§17.5)

`woodflow::logging::system_rate` costs a logging chain from the supplied productivity
of each machine in an explicit regional validity box. Each machine's ownership, repair,
fuel and fringe-loaded labour expense per scheduled hour is divided by that machine's
productive output per hour times utilization. Output counts the card's explicit mass
denominator. The system sum and its ±25% sensitivity endpoints stay in exact major currency
per denominator. `LoggingCost::haul_rate` rounds the central rate once, HalfEven, for
`NetbackInputs.logging` and returns the rounding receipt. Each rate retains the monetary
basis, denominator, measurement method and digest of the canonical operating inputs.

All cost entries, including zeros, must use compatible currencies and economic bases.
A missing or inapplicable region refuses 210. Prices and physical input magnitudes must be
nonnegative, sampled productivity must be positive, and utilization must be in (0, 1].
Reordering machines preserves the digest. Duplicate machine rows represent repeated stages.
Measured input declarations are capped at ModelledUncalibrated, and weaker evidence follows
the inputs. The sensitivity endpoints quantify a scenario around a supplied price, without
establishing empirical coverage. Source capture, fitted productivity curves and the regional
prior still require independent evidence.

The §17.5 known answer puts $130 per scheduled hour over 20 green short tons per scheduled
hour, yielding $6.50/t. Run `cargo test -p fforest-market --test haul machine_cost` to
exercise the netback, mixed-throughput, evidence, rounding and refusal cases.
The `haul_probe` example compares this cost with a supplied $10/t case. On the same
60-mile winter route, the remaining margin moves from −$2.20/t to +$1.30/t.

### Contractor capacity across ownerships (§17.5)

`crew::crew_capacity` compares one contractor's gross crew-hours for a half-open operating
window with the supplied world's booking table. Every overlapping reservation on that contractor
debits its full hours once across all ownerships. A reservation ending at the window start or
starting at its end consumes zero. A referenced reservation missing from that contractor's table
makes capacity unknown. Solvency `Exited` prevents assignment. Active and stressed contractors
use the same supplied capacity and system cost until a declared change occurs.

The result identifies overlapping reservations and retains the cost source, output denominator,
request, sorted world bookings and evidence. For a working crew, divide the exact remaining hours
by the sum of crew-hours per output unit across all machines in the checked logging system. A chain
with zero labour demand has no finite labour-based ceiling. This bounds production for one request.
A caller supplying overlapping alternatives must reserve hours before treating their outputs as
simultaneously achievable. No move-in schedule or contractor financing model is assumed.

The $6.50/t fixture consumes one crew-hour per 20 green short tons. Five hours committed on another
ownership leave a three-hour, 60-ton ceiling in an eight-hour request. Booking the last three hours
removes the crew from availability while its cost rate stays $6.50/t. The `machine_cost` tests
also cover half-open boundaries, other contractors, unresolved commitments, exit and duplicate IDs.

### Committed harvest selections into custody

`receive_harvest_custody` connects one immutable `HarvestBuckingReport` to an existing custody
history. The bridge copies already cohort-weighted selected quantities exactly once. Positive
commercial arcs become original cut-source lots at the supplied landing, retaining product,
selected destination, physical source, original cut clock and profile/stem/arc lineage. A
selected destination establishes neither a haul route nor dispatch, acceptance or payment.

Selected explicit waste stays in measured residue rows in the retained ingress receipt, separate
from commercial stock. The supplied harvest waste disposition does not execute burning, sale,
loss or removal. Commercial plus retained-waste quantity equals all selected measured outputs
exactly. This equality does not establish whole-tree fibre balance or convert unmeasured kerf,
bark or recovery into stock. A waste-only selection still retains its source fence.

An immutable receipt binds the complete physical harvest, including opening/closing, prescription,
source, removals and context, and the bucking result. A separate context/opening fence prevents
another price/profile selection or conflicting prescription over that same physical opening
from adding stock again. Changing landing or availability cannot bypass it. The fence and
residue receipt survive subsequent splits, merges, deliveries and disposals, even after all
commercial stock has left. Distinct later cuts append new origins without deleting existing
custody history or restarting old clocks.

Ingress validates the full world and quantity coordinate, requires chronological physical time
and availability, rechecks conservation, and publishes a new immutable state only after complete
success. Durable uniqueness across independent history roots remains the ledger's responsibility.
These local diagnostic receipts do not claim FMT-LOT-1 or institutional admission.

The `harvest_cash_probe` example links a selected commercial lot to explicit accepted delivery,
invoice, actual payment and dated DCF. Its synthetic 50 trees/ac on 20 acres yields 2,000 supplied
commercial tonnes and 1,000 retained-waste tonnes. One 1,000-tonne delivery at a supplied
$100/tonne produces a $100,000 invoice and initially zero cash. An explicit receipt 60 days later
has an expected $99,201.18 PV at the supplied 5% annual Act/365 rate. The unsold commercial lot
remains at the landing and the waste remains separate.

Run `cargo test -p fforest-market --test harvest_custody` and
`cargo run -p fforest-market --example harvest_cash_probe` for these regression assertions.

### Custody continuation across a closed boundary

`later.check_replay_extension(previous, work_limit)` checks cumulative ancestry between
constructor-private custody states. It retains the exact physical coordinate, every original
source lot, both harvest-admission histories, the full ordered event and exit prefixes, and
retired identities. Physical time and availability cannot regress; inherited evidence cannot
be strengthened. New events, original stock and cuts must occur strictly after the earlier
snapshot, so an event at the closed horizon cannot be accounted for again in its continuation.

Every added origin must be covered exactly by a new checked harvest ingress or stock admission.
Replacing the opening with old stock plus newly seeded quantity is refused. Waste-only cuts
also retain and check their original cut time even though they create no commercial lot.
The private receipt caches read these facts from the same immutable harvest outputs already
bound by the existing canonical bytes; no prior record format or digest changes.

The result reports bounded comparison work across custody rows, nested cohort/ticket/child
rows and 64-byte blocks of retained ingress records. Failure publishes no partial result and
changes neither state. Private constructors and per-origin conservation establish this supplied
physical ancestry; the check does not establish ownership, route or acceptance authority,
persistent uniqueness across independent histories, or invoice/cash settlement. Run
`cargo test -p fforest-market --test custody_extension --test harvest_custody --test harvest_stock`.

### Executed vs prescribed sort compliance (`ff-wp-06-fyq.1`)

`woodflow::sort_compliance` models `LoggerPayScheme` (`FlatPerTon`, `TieredSortBonus`,
`PayAsCutShare`), uncalibrated `SortCompliance` world-condition families (`leak_pairs`),
exact rational `evaluate_executed_sort`, deterministic BLAKE3 keyed per-stem compliance
draws (`draw_executed_sort_keyed`), `BonusPayoffComparison` (paying iff recovered leakage
strictly exceeds incremental bonus cost), and stump-to-ticket `SortAudit` ratios. All
tonnage and leakage calculations preserve exact per-pair conservation
(`prescribed == executed + leaked`) and never treat compliance as a fitted behavioral model.

### Material lot moisture conversion and mill settlement reconciliation (`ff-wp-11-a07.2`, `.3`)

`woodflow::mill_lot` composes `fforest_core::units::moisture` (`dry_from_wet`, `wet_from_dry`,
`oven_dry_from_green`) with whole and split delivery billing, explicit rounding-residual
allocation, residue single-service enforcement (`FFOREST-REF-172` / `.ref172`), shared-limit
multi-debtor receivables, canonical P-8 snapshot reload after partial payment, and per-lot /
per-debtor debit-credit reconciliation (`reconcile_lot_and_debtor_ledger`). Swapped wet/dry
basis tags, missing cards, repeated economic services on the same residue, oversold dry mass,
credit-limit overruns, and swapped debtor proceeds with equal consolidated totals are refused.

## Public types and formats

The harvest_bucking module connects physical cuts to the supplied merchandising compiler and exact DP.
Its buck_harvest consumes a growth::PreparedHarvest, a complete StepContext, a HarvestProfileBatch,
product registrations and the admitted economics context. It validates and optimizes every profile
before committing the prepared cut. The first slab mutation is the last fallible operation; all
profile, pricing, resource or stale-opening failures leave every stand unchanged. A public mutable
HarvestReport is never accepted as evidence of a debit. The returned HarvestBuckingReport retains
the committed physical report and immutable merchandising/bucking results behind shared getters.

buck_committed_harvest borrows a growth::CommittedHarvest created only by a successful physical
commit. It runs the identical profile compiler and optimizer, retaining the same input and result
identities, without reading or modifying the current stand. A cut from an earlier boundary remains
bound to its original geometry after subsequent growth or planting. An invalid profile leaves the
receipt available for retry. Multiple profile alternatives remain calculations; custody ingestion
must fence the physical occurrence so alternatives cannot create the same timber twice. The receipt
does not attest persistent storage or treatment authority.

Each nonzero removed record needs exactly one HarvestStemProfile with the identical opening TreeRecord.
The batch binds the full world, Landbase, calendar, date, stand, realization, particle and opening digest.
The bridge derives represented stems as (exact opening f32 TPA - exact residual f32 TPA) times an
exact admitted acre area (FMT-UNITS-1 unit 9). It does not round a requested cut share or expand a
cohort into individual trees. A reduced weight outside Ratio's bounds refuses 218. The lineage
retains both the exact removed density and the weighted stem count. Stand/profile evidence is
combined with product, price and scale evidence by the existing meet operations, with a Derived
ceiling for the calculated result.

Profiles supply ordered inside-bark stations from zero to the Floor-to-mm full tree height, with
non-increasing diameters. Candidate species and usable endpoint diameters must match those stations;
diameters above breast height cannot exceed packed outside-bark DBH. Imperial interpretation uses
the registered ft-to-m and in-to-ft constants, checked against the stable packed-growth convention.
The existing merchandising compiler checks trim/kerf, product qualification, all price/quantity
definitions and a complete path. The full height must be covered with declared commercial or waste
arcs. Waste quantity and cost remain supplied; geometry never invents mass, yield or a free waste path.

This first bridge supports only zero packed damage and defect codes; nonzero codes refuse 210 until
a decoder/card law exists. It does not generate taper, render log-scale rules, admit biological
validity boxes, authenticate species mappings, create a custody lot, assert a verified grade, authorize
a treatment, or expose the full BD-207 --from-belief CLI. Sources and geometry are explicit declarations.
Local canonical bridge identities bind the physical opening/closing, cut prescription, area, sources,
profile geometry, exact expansions and the complete merchandising request. They are not FMT-LOT-1.

Bridge refusals: 110 for a cut with no physical removal; 218 for absent/incomplete or invalid
removed-stock coverage; 160 for
duplicate profile records; 214 for stale/mismatched cut bindings; 308 for complete-world mismatch;
210 for unsupported or inconsistent geometry/defects; 107/109/121 for area or conversion admission;
218 for malformed exact expansion; 242 for resource limits. Compiler/DP refusals retain their codes.
The request shares one work budget across bridge arithmetic, merchandising and optimization, with
at most 256 removed records, 2,048 stations per record, 16,384 total stations/candidate rows and a
32 MiB bridge input record. Any exhausted limit produces no result and no physical cut.

Run cargo test -p fforest-market --test harvest_bucking and cargo run -p fforest-market --example
harvest_bucking_probe. The synthetic 50 trees/ac on 20 acres produces one weighted cohort of 1,000
stems, with exact $29,000 DP versus $23,000 greedy netback and zero residual trees. Tests additionally
cover exact partial-cohort packing, stale and cross-world cuts, missing/duplicate profiles, geometry,
unit changes, complete tops/waste coverage, resource failures and canonical reordered inputs.
All fixture economics and profiles are Assumed. Full BD-207 and its acceptance gate remain open.

### Committed harvest to custody stock

`custody::harvest::admit_harvest_stock` admits only an immutable `HarvestBuckingReport`. Each selected optimal
arc becomes a source lot with its already weighted exact quantity; acreage and removed tree density are
never multiplied a second time. The retained line binds the record, stem, original profile, chosen pattern,
arc, product, proposed destination and original physical cut date. A proposed destination is not a delivery.
Positive waste needs an explicit supplied product identity and stays on hand until a later disposal event;
zero-quantity waste remains in the admission receipt without creating an artificial lot.

The transition appends to an immutable custody opening and preserves original cohorts, retired lot identities,
source clocks, event history and delivery/disposal exits. Per-product opening plus admitted stock must equal
closing stock exactly. Every validation, chronology, accounting or resource failure returns no next state.
One shared exact work allowance covers the bounded transition and its conservation checks.

Physical-cut identity is independent of prices, profile evidence, acreage and landing. Admissions also retain
their physical boundary and consumed opening/closing digests. A second use of an opening or an alternative
same-boundary fork refuses; a genuine successive cut may start from the previous admitted residual closing.
These guards survive splits, merges, deliveries and disposals, including after all source lots have exited.
They protect the supplied history, not arbitrary fabricated fresh openings or separate history branches.
The boundary guard is shared with `receive_harvest_custody`: changing admission APIs cannot spend an opening
twice, and valid successive residual cuts may pass through either API. The two waste treatments stay explicit:
that API retains unproductized residue separately, while this admission requires a supplied waste product for
positive waste placed into on-hand stock. Both receipt histories remain intact through subsequent replay.

States created solely from supplied openings or `receive_harvest_custody` retain their existing v1 bytes and
identity. The first `admit_harvest_stock` selects explicit v2 state serialization; mixed states retain both
immutable harvest receipt histories through later custody replay.
These are local canonical diagnostic records, not admitted FMT-LOT-1, legal title, field-operation evidence,
verified grades or delivery authority. No biological taper or mass estimate is inferred from geometry.

Tests: `cargo test -p fforest-market --test harvest_stock`. Example:
`cargo run -p fforest-market --example harvest_stock_probe` admits selected output, delivers a source lot,
retains the remainder and demonstrates refusal of a second admission of the physical cut.

The bucking::merchandising module exports LogCandidate, CandidatePrice, WasteCut, MerchandisingStem,
CandidateDecision, MerchandisingReport and compile_merchandising. LogCandidate provides usable geometry,
explicit trim/kerf, admitted whole-log quantity and edition-bound quality facts. CandidatePrice supplies
whole-log gross, haul and processing Money in one complete economic context. It does not accept unit rates
whose multiplication would require a hidden intermediate rounding policy. MerchandisingReport retains
all source inputs, eligibility decisions and immutable admitted graphs for the existing optimizers.

The graph solver exports BuckQuota, QuotaDraw and QuotaOutcome through the bucking module. Unlisted destinations
are unrestricted in that API, and proved infeasibility is a typed QuotaOutcome::Infeasible.
The separate slate_quota module's PatternSlate references an immutable supplied stem graph and lists complete paths by ordered arc IDs, with
explicit slate evidence. BuckingQuota binds one outlet/product capacity, its complete quantity admission and
evidence. QuotaRequest and QuotaLimits declare the finite scenario and arithmetic/search bounds. QuotaBuckingReport
retains graph/slate/request identities, selected patterns and exact allocated/remaining capacity separately per draw.

Inputs: HaulDenominator, HaulEvidence, QuantityRate, HaulLegKind, HaulLeg, HaulScope, NetbackInputs,
PayloadRule, HaulCycleMinutes and TruckSchedule. HaulDenominator privately retains a positive
ExactValue, its complete immutable UnitRow and its full MeasurandId. Supported wood denominators
are Mass and physical Volume, with a positive SI definition; Length is admitted for freight distance denominators. Log-scale and
nominal lumber are refused because their additional rule/merchandising admission is not retained
by ExactValue. No same-dimension conversion authorizes an unlike wood denominator.

HaulEconomics and RouteAssessment are immutable. ExactHaulAmount retains its quantity denominator,
accounting-unit version and scale, economic basis and exact major-currency fraction. PricedHaulLeg
retains each original rate/source/denominator with its normalized signed rate. MonthlyHaul contains
Priced, Gap or OutsideRoster; each Priced record retains its RouteClaim, RouteProvenance and RouteCost.
EconomicReach is WithinRadius, BeyondRadius or NoPositiveMargin. EconomicAvailability describes all,
some or none of the requested months; it is not a booking state. TruckCapacity retains exact daily
and total MeasuredQty throughput, completed trips and unused minutes per truck-day.

AllocationPeriod is a checked half-open UTC/Gregorian complete-day window within one calendar month.
AllocationScope binds product, period, as-of time, quantity denominator and HalfEven export. AllocationStock
distinguishes RealizedCut from DeferredStanding. OutletHeadroom has an explicit whole-period quantity and
running-shift baseline; OutletAdjustment carries an available_at and a Closure or Curtailment effect.
AllocationReport privately retains allocated, stranded, deferred, per-stock balances, outlet usage, totals,
full input bytes and evidence. Every result has AllocationCertification::NotCertified.
AllocationCustodyReport binds that report, its exact supplied request, a full WorldKind and the explicit
AllocationCohortPolicy. AllocationLotPurpose distinguishes planned outlet assignments from stranded stock.
Every derived lot remains physically on hand at its original landing.

DatedFleetInput names a supplied fleet identity, its immutable TruckCapacity, explicit operating
days, evidence availability and the source of that dated mapping. FleetCapacityUse retains admitted
rows, raw aggregate capacity, conservatively quantized usable capacity and allocated/remaining
capacity. AllocationReport::fleet returns this bound when supplied. The existing no-fleet entry
point keeps its original record bytes; an explicitly empty fleet roster means zero capacity.

CustodyContext binds a full WorldKind and an admitted physical Mass or Volume coordinate. CustodyLot privately
retains its LotId, product, quantity, location/stage, creation and state-valid-from dates, original source cohorts,
scale tickets and evidence. CustodyAction supports Move, Split, Merge, Scale, Reject, AcceptedDelivery and Dispose.
CustodyState retains original sources, active lots, retired IDs, event history and explicit exits. CustodyTransition
binds the opening state, full event inputs, closing state and exact product/source balances.

DeliveryInvoicingRequest supplies that custody state, delivered-sale terms, the declared outlet association,
prior financial events and new DeliveryInvoiceInstructions. Each instruction selects a delivery event and
supplies invoice identifiers, issue/availability dates, advance offset and evidence. It cannot replace the
delivery's lot, quantity or product. DeliveryInvoicingReport retains generated invoice-only events, immutable
DeliveryInvoiceLinks and the exact CashReport, with source and result identities bound together.

`reconcile_delivery_contract` accepts the same request with an empty new-invoice roster.
It binds a complete supplied financial history to the current custody snapshot without
generating invoices or cash. An advance-only history can therefore precede all deliveries:
its actual receipt remains cash and its unapplied credit remains an explicit contract balance.
`invoice_deliveries` still requires at least one new invoice and retains its existing bytes.

DegradeRule binds edition, product, stage, causal UTC cut season, quantity denominator, exact threshold/rate curve,
evidence and either SimOnly or one complete WorldKind. DegradationReport retains every original cohort and one
OriginalProduct exact factor, explicit lower-product Reprice, Expired or Indeterminate outcome per cohort.
Separate canonical diagnostic domains bind full rule and lot input rosters; these are not a full FMT-LOT-1 codec.

Standalone canonical P-8 diagnostics bind supplied money, unit definitions, methods, bases,
evidence, product/node/season scope, domain and applicability inputs. Freight input order is
canonicalized without dropping duplicate charges. Domain-separated identities use the prefix
fforest-market/woodflow/ with haul-inputs-v1, haul-result-v1, route-assessment-v1, payload-rule-v1 and
truck-capacity-v1. RouteAssessment binds the network identity and complete compilation input identity.
Allocation uses allocation-inputs-v1 and allocation-result-v1 under the same prefix. Its record retains original
cut dates and sources, future adjustments, raw headroom, rounded headroom and any rounding record.
Diagnostics are not FMT-OFFER-1, FMT-LOT-1, an admitted Claim or a dispatch credential.

## Invariants and guards

Delivery invoicing requires accepted exits; active, rejected, merely moved and disposed lots are not
billable through this adapter. Every prior delivered invoice must also join an accepted exit retained
in the same custody state, including its original source occurrence, lot, product, quantity and date.
This prevents rebilling split children after a detached invoice of their parent. A repeated delivery
or lot is refused across both prior invoices and the new batch. The snapshot must fit the supplied
through/as-of boundaries; invoice issue cannot precede delivery or source availability. World,
outlet, product and full quantity/money contexts must agree. Input shapes are bounded before copying,
and adapter validation and contract replay share the supplied work limit. A refusal returns no partial
invoices. The adapter creates neither recognition nor cash; only explicit prior financial events
can supply those effects. Cross-contract and persistent duplicate detection still require a ledger.

Reconciliation runs the same delivered-sale, measured-price, world, snapshot, quantity/money
and prior-invoice physical checks. It preserves the supplied events exactly, so rebinding an
advance or payment cannot create another receipt. Because no new invoice can carry an evidence
ceiling, reconciliation refuses a prior invoiced history whose cash-replay evidence exceeds
its checked delivery/outlet evidence. An advance-only history has no physical-delivery ceiling
to infer. Existing invoice-derived histories reconcile with their original event prefixes.
These checks do not establish full delivery promises, contractual performance, bank verification,
refund timing, escrow rights or legal discharge; those are outside the supplied contract model.

The merchandising compiler requires usable length + trim + kerf to equal the consumed stem interval.
Every supplied candidate, price and waste row is validated, including unused or ineligible alternatives.
Product/quantity coordinates and all money contexts must agree before alternatives are filtered. Haul
and processing are nonnegative magnitudes subtracted from signed gross. A complete qualified path must
exist; missing geometry, prices or eligibility never manufacture free waste. Multiple qualifying products
and destinations become alternative arcs over the same consumed segment. Quantity weights remain exact
and are applied once by the downstream solver, separately for each draw.

The compiler admits the product authority once and each log's facts once before comparing its prices.
Crate-private checked facts bind the immutable registry and quantity context; no public unchecked
admission path exists. The FFOREST-MERCHANDISING-INPUT-1 receipt retains the complete catalog, raw facts,
prices, explicit waste, source declarations and money definitions. Generated arc identities bind this
receipt, so changes to rejected alternatives also remain visible. Roster, byte and arithmetic bounds
return no partial compiled report. Taper generation and log-scaling formula execution remain outside.

Supplied bucking arcs move strictly upward within the stem interval; complete paths must reach the terminal.
Waste is explicit, with its quantity and signed cost retained. Dynamic programming selects maximum total
netback, with canonical full-path keys resolving ties. Greedy compares only arcs with a complete continuation.
Netback inputs are whole-arc money, not unit prices. Positive exact stem weights multiply both quantity and
value before rounding. Duplicate stem/draw identities refuse 160; totals never pool alternative draws.
Every arc, including unused ones, validates the full quantity/method/rule/merchandising and money context.
Imported log-scale quantities retain their complete admission; the optimizer does not evaluate the log rule.
Pattern and report identities bind the complete supplied world condition and graph, including competing-arc
evidence. Bounds cap stems, arcs, vertices, canonical bytes and exact arithmetic work.

`optimize_bucking_with_quotas` jointly selects one complete pattern per weighted stem in a draw.
Each supplied outlet/product upper cap uses the same immutable measurement coordinate as the arcs.
The canonical independent optima give an exact upper bound. When their weighted quantities fit every cap,
the solver returns their replayed paths immediately. Otherwise the sparse DP carries exact weighted usage
across stems and resets it for each alternative draw.
Equal netback uses lexicographic full-path order across ascending stem IDs. Each draw reports either
the exact feasible optimum with replayed paths and quantities, or proved infeasibility. Limits are
eight cap dimensions, 8,192 retained states per draw and 262,144 candidate transitions per request.
A conservative 32 MiB retained-output budget counts complete capacity and usage admissions per draw, all
potential selected-arc metadata and bounded fraction storage before cloning quota rosters or entering either
solver path. It may refuse a large declared scenario even when a later selected result would be smaller.
Exceeding a limit refuses 242. Each result binds the supplied graph roster, world condition, capacities
and quota evidence. Unlisted destinations are unrestricted; retain the enclosing QuotaDraw.inputs when using
individual patterns as a joint selection. The plan's two-stem example yields $52 under a shared one-unit sawlog cap.

`slate_quota::optimize_bucking_quotas` validates every arc in every referenced graph, every supplied path and every capacity
before search, including losing alternatives and unused buckets. Paths must chain the full start-to-terminal
interval; every commercial destination in a path needs an explicit finite quota. Waste paths are explicit and
retain signed values. Positive exact stem weights scale both values and quota use. One slate per stem/draw and
one bucket per outlet/product are permitted. Quotas reset independently for each alternative draw.
Exact branch-and-bound uses the sum of each remaining stem's best value as an upper bound. Equal bounds retain
canonical tie candidates. A selected result is replayed against its complete source graphs, exact objective and
all shared capacities. Infeasibility never drops a stem; exhausted work or search budgets return no optimum.
Input, candidate, search and repeated-result metadata bounds prevent unbounded expansion. Results retain the
evidence of competing paths and finite capacities, not just the selected pattern's evidence. The slate API admits
up to 128 quota buckets, with every commercial path destination explicitly bounded, and caps result bytes at 32 MiB.

Custody requires cut <= created <= available, created <= state_valid_from <= snapshot time, and source/event
availability no later than the explicit as-of time. Events are chronological; equal-time events keep their
declared order. Whole batches operate on a clone and return no partial state after failure. Splits conserve each
source cohort exactly, with explicit attribution for mixed-cohort lots. Merges require matching worlds, products,
locations/stages and quantity coordinates; original cut clocks survive. Retired IDs cannot be resurrected.
Moves change location and stage, while scale/reject events keep physical quantity. AcceptedDelivery and Dispose
are whole-lot exits with retained route/source declarations; partial exits require an explicit split. Both product
and original-source balances require opening = closing + delivered + disposed. No inferred loss is an exit.

Degradation retains exact fractional elapsed days from each original cut. A move changes the selected stage rule
without resetting that clock. Rule season comes from the causal cut month, not the projection month. Every
supplied rule validates before matching; duplicate applicable rules refuse and missing/inapplicable field rules
remain Indeterminate. The current lot snapshot cannot be projected before state_valid_from. Supplied southern-pine
rules are explicitly Assumed/Sim-only: warm stain/downgrade/expiry thresholds are 14/30/90 days with daily value
loss 3/200; cool thresholds are 45/90/180 with loss 1/200. Threshold dates are inclusive before the next status:
day 14 retains factor 1, day 21 gives 179/200, day 30 gives 19/25, strictly after day 30 requires a supplied
salvage product, and strictly after day 90 expires. Quality/value changes leave every physical quantity intact.
Custody bounds lots/cohorts to 4,096, event batches to 8,192, split children to 256 and canonical records to 16 MiB.

Every rate, including zero, is checked against one admitted monetary context. Price and charge
magnitudes are nonnegative; Backhaul supplies a credit sign. Rates normalize exactly to the
scope's explicit quantity denominator. Different positive denominator amounts can normalize,
but different wood units, methods or bases require explicit upstream conversion. Freight rates
may additionally name a positive length denominator, whose method must match the scope's distance
method. Its exact SI definition converts it to metres. This admits 5,280 ft and 1,609.344 m as
equivalent mile denominators without installing a compound ton-mile unit.

The presence of a distance denominator, not HaulLegKind, determines the equation. N is mill minus
stumpage, logging, handling, required margin and signed fixed freight. C is the signed sum of
freight rates per metre. Backhaul is a credit for either rate basis. C must be strictly positive.
N <= 0 gives no positive economic radius, following BD-193's detailed rule. Otherwise the exact
radius is N/C metres. An explicit per-mile rate reproduces exactly 1,609.344 m/mile.

Radius uses MeasuredQty::from_fraction and to_exact: HalfEven once at metre scale 3. The original
exact fraction and any required core RoundingRecord remain available. Route distance must remain
the compiler's exact millimetres. The bead's reach test compares that distance against the rounded
radius, inclusive at equality. Exact remaining margin is retained separately, so a sub-millimetre
rounding boundary can be WithinRadius with a tiny negative unrounded margin; this does not promise
profit. Monetary display uses one explicit Money::from_fraction export. Returned Money remains per
the stated quantity and is not total cash for ledger posting.

Every requested month must be in the priced season. Actual RouteClaim distance bases must match.
Known Closed, Unattached, NoPath and MixedBasis gaps remain typed gaps; pairs outside the compiler's
explicit rosters remain OutsideRoster. Neither supplies a zero distance or invented freight.
Distinct monthly winning paths retain their lengths and evidence. The applicability domain must
contain the supplied point. During assessment the actual route distance replaces the corresponding
distance-axis coordinate before rechecking that domain; a short illustrative point cannot admit
a longer out-of-domain route. Other coordinates remain caller declarations because the route
kernel does not contain those facts.

Evidence is the NL-2 meet of Derived and every rate input, then actual route provenance where
applicable. Uncalibrated costs remain uncalibrated; off-property evidence is not upgraded. Unit
redefinition under the same ID, changed currency scale and incompatible monetary contexts refuse.

Truck throughput floors completed trips separately for each truck-day. The explicit cycle is drive
plus mill queue/service plus woods loading/service. Partial trips cannot pool across trucks or days.
Payload requires an admitted positive mass, explicit jurisdiction, season and evidence; requested
months must fit the rule. Working hours are in [0,24], cycle components nonnegative and total cycle
strictly positive. Zero trucks or trafficable days gives zero output after context validation.
Trafficable days and durations are inputs, not inferred from season masks or road distance. Capacity
evidence meets Derived with both payload-rule and schedule-input evidence.

Allocation requires cut stock to exist by the period start and before its source becomes available. All supplied
stock must be available at as_of and fit the declared quantity scale exactly; raw binary64-origin quantities
require upstream recorded quantization. Duplicate stock rows count separately; duplicate outlet capacity
buckets or unit/outlet routes refuse. Every route validates complete quantity/method/money context even if its
margin is negative, capacity is zero, or the selected month is a gap. All routes use one frozen network compilation.
Each unit has at most one distinct realized-cut landing; repeated rows for that same landing still sum. The
caller asserts that this landing corresponds to the unit's compiled access origin. RouteAssessment currently
binds the unit and compilation but does not expose a checked NodeRef-to-NodeId mapping; this diagnostic does not
independently establish that physical binding or infer it from equal identifier strings.

Units and then landings fill in ascending identifier order. Within that order, eligible routes rank by exact
remaining margin normalized to the common quantity denominator, then outlet ID. Exactly zero margin is eligible;
a negative exact margin cannot fill even when a rounded economic radius includes the path. Each outlet's capacity
is shared across the full stock roster. Both per-stock and aggregate balances require cut = allocated + stranded.
Deferred standing is never allocated or stranded. Stranded totals are landing diagnostics, not custody lots or
degradation-clock inputs; the full cut history remains in the bound scenario record.

The separate allocation-to-custody adapter rechecks every supplied stock/headroom quantity's admission before
matching the report's canonical input bytes, including binary64-origin markers on zero and deferred rows. It
canonicalizes original cut rows without deduplication and derives occurrence identities bound to the full world,
allocation and explicit policy. Within each unit, the oldest original cut sources fill in the allocator's outlet
order. Remaining source quantities become stranded; all splits and merges retain original cohort clocks and
sources. Allocation evidence limits every resulting lot, even when no split/merge was necessary. Deferred standing
never becomes a cut lot. Assigned wood stays at the landing: the adapter generates no delivery/disposal events.
The bridge reconciles source totals and each stranded landing, shares one arithmetic budget across attribution
and custody replay, and binds the full opening state and event trace in a bounded canonical diagnostic.

Outlet adjustments first filter available_at <= as_of. Closure is inclusive; curtailment is half-open and
scales the baseline shifts. Overlapping known curtailments require upstream resolution. Exact daily factors
sum before one final HalfEven headroom rounding. Historical receipts never synthesize a capacity ceiling.
Each fill inherits the whole scenario's evidence limitation because competing stock and capacity affect selection.
The undated truck-capacity result is not silently assigned to this dated allocation period.

The fleet-aware entry point requires every operating date inside the exact allocation period
and the payload/schedule season, with the number of dates equal to trafficable_days. Reusing a
fleet on the same day, even in different rows, is refused. Mapping evidence must be available
at the allocation as-of. Every supplied row retains the full physical measurement coordinate;
zero capacity does not waive admission. Exact fleet capacities are summed before one floor
export to the allocation scale, so quantization cannot create transport capacity. One bucket
is consumed in the existing UnitId/netback order. Fleet-limited wood remains stranded and
passes through the conserving custody adapter, including fleet evidence and input identity.

This is a period throughput constraint. It does not prove a feasible daily schedule or match
outlet operating days, route-specific cycle times, loaders or crew assignments. Distinct fleet
identities are caller declarations of distinct resources; the kernel cannot discover aliases.
Capacity is shared within one supplied product/scenario request; separate requests do not reserve
resources against each other.

Arithmetic shares bounded WorkBudget; exhaustion produces no partial result or floating substitute.
Haul inputs additionally limit freight legs to 256, applicability to 64 axes and canonical input
bytes to one MiB. These are implementation bounds, not forestry or operating policy.
Allocation bounds stocks to 256, outlets to 64, routes to 1,024 and adjustments per outlet to 128. A cumulative
16 MiB canonical-input budget checks repeated borrowed route inputs before expanding nested records.

## Refusals

Completed core refusals are preserved: 107 incompatible denominator/distance method or missing
admission; 109 redefined/absent immutable unit; 110 malformed seasons, nonpositive denominators,
negative charge magnitudes or invalid truck inputs; 111 unrepresentable output; 115/116 incompatible
money contexts/currency; 121 invalid rounding; 210 applicability/season outside scope; 218 invalid
net distance freight or canonical input; 242 exhausted resource bound. Other completed core
quantity/money errors propagate with their original code. Route gaps are successful data.
Allocation additionally uses 108 for unavailable stock, 101 for an internal conservation failure, 121 for
unquantized binary input or invalid export, and 218 for duplicate capacity/routes or unresolved curtailments.
There is no booking operation here, so this slice does not mint a REF-163 booking decision.
Supplied bucking uses 160 for repeated stem/draw inputs; quantity differences retain 105/106/107/109/113,
money differences 115/116, malformed or unreachable graphs 110, and resource exhaustion 242.
Merchandising preserves product qualification and stale-edition refusals; failed eligibility is retained
as candidate data, while malformed geometry, missing references, contexts and stale specifications refuse.
Custody uses 165 for broken lot/source conservation, 167 for unexplained disappearing closing stock, 108 for
unavailable evidence, 210 for causal chronology, and 218 for incompatible identities/events. Degradation preserves
quantity/rule errors, rejects past-state projections with 210, ambiguous matching rules with 218 and resource
exhaustion with 242. Missing applicable degradation rules are explicit result data.

## No claims

No calibration, real price forecast, legal access permission, mill opening/acceptance, axle-limit
approval, crew/truck availability, lawful payload, field source admission or dispatch commitment is
established. EconomicAvailability never means Bookable. The supplied fixed-price allocation is NotCertified;
no G-SEP-1 certificate, full BD-193/BD-197 closure, GATE-WOOD-01 pass, FMT-OFFER-1 publication or registered
command is claimed. Supplied custody events do not establish ownership, access, verified mill acceptance or
disposal authority. Physical degradation and dispute-ledger accounting remain separate work. Supplied quality
curves establish no field calibration, and their expiry does not establish a physical quantity loss.
Supplied bucking does not establish verified grade, taper validity, optimality beyond the declared alternatives
or full BD-192 completion. Unconstrained optimization and optimize_bucking_with_quotas cover complete paths in the
supplied cut graphs; slate_quota::optimize_bucking_quotas covers only its explicitly supplied complete-pattern
slates. The slate solver does not generate omitted alternatives. Lagrangian quota prices, dual certificates,
contract admission and dispatch authority remain outside both APIs.

## Stack, lifts and analogues

Uses fforest-core exact money, quantities, canonical encoding and hashing; fforest-claim evidence
meets; and fforest-landbase checked RouteTables. No K4 value helper is imported. No new numerical
dependency, I/O, clock, randomness, network request or floating arithmetic is used by the kernels.

## Verbs and gates

Delivery invoicing: cargo test -p fforest-market --test delivery_invoicing connects accepted physical
exits to exact invoices and exercises source joins, split-lot duplicate protection, snapshot timing,
complete contexts, invoice-only effects and bounded atomic failures.
Merchandising: cargo test -p fforest-market --test merchandising --test product_qualification covers
qualified log alternatives, trim/kerf, explicit waste, oversize rejection, exact netback, unchanged
weights/draws, malformed unused inputs and the $29/$23 and $52 integrated bucking examples.

Library: evaluate_haul, assess_routes, truck_capacity and allocate_fixed. Run cargo test -p fforest-market,
cargo run -p fforest-market --example haul_probe and cargo run -p fforest-market --example allocation_probe.
Registered M1 woodflow verbs remain separate work.
Allocation-to-custody: build_allocation_custody and cargo run -p fforest-market --example allocation_custody_probe.
Tests cover oldest-cut attribution, unequal-clock stranded merges and degradation, duplicate source occurrences,
exact fractional fills, no-op evidence inheritance, all-input admission, complete world identity and no delivery
from a planned assignment.
Supplied bucking: optimize_bucking; cargo run -p fforest-market --example bucking_probe. Its tests include the
$29-versus-$23 plan example, independent exhaustive path enumeration, exact fractional weights, negative values,
canonical ties, per-draw separation, complete admission on unused arcs, resource limits and replay identities.
Graph quotas: optimize_bucking_with_quotas. Supplied slates: slate_quota::optimize_bucking_quotas and
cargo run -p fforest-market --example bucking_quota_probe. Tests include
the plan's $52 two-stem answer, independent exhaustive joint enumeration, weighted quota accounting, per-draw
capacity independence, negative explicit waste, canonical ties, full admission and no optimum after exhaustion.
Custody: replay_custody, check_custody_closing and cargo run -p fforest-market --example custody_probe. Tests
exercise conserving and planted-failure chains, atomicity, original-source attribution, chronology, full contexts,
retired identities, exact fractions and no physical disappearance from scale, rejection or age.
Degradation: project_degradation_utc and cargo run -p fforest-market --example degrade_probe. Tests cover warm/cool
and fractional boundary values, mixed-age cohorts, moves without clock reset, past-stage refusal, evidence meets,
missing/ambiguous rules, complete applicability, exact arithmetic and unchanged physical stock after expiry.

Haul tests cover 24 independent Python Fraction answers, six-leg decomposition, unit/method/currency
guards, denominator normalization, exact length conversion, canonical order, duplicate charges,
evidence caps, route gaps, seasonal paths, applicability against actual distance, monotonicity,
large cancelling sums, resource limits and HalfEven boundary behavior. The probe compiles a real
synthetic graph and joins it to supplied prices: a 50-mile economic radius, 30-mile summer path with
$8.60/ton freight and $4.40/ton remaining margin, 60-mile winter path with $15.20/ton freight and
-$2.20/ton remaining margin, then a typed gap when that alternate road closes. These are fixture
identities, not observed prices. Truck tests cover the 375 t/day and 15,000 t/40-day Fermi identity,
queue shocks and the declared payload/season/measurement guards.

With a request line and sealed GDAL landbase bytes on stdin, `haul_probe` passes the verified
`Landbase::replay_oracle_routes` output into `assess_routes`. The supplied price and assumed
cost card apply to one named unit and market. The probe exports half-even cents alongside
the assessment digest and monthly path evidence. `e2e/oracle_haul.py` checks a synthetic
30-mile route, a 60-mile route and a closed month at two prices through the ingest and market
executables. Empty stdin retains the original demo.

The CLI example `episode_value --mills … --roads …` uses the same replay to price the
Sim cut at the selected unit's access node. It passes the shift month's actual routes
to `allocate_fixed_with_fleet`. Discounted and debtor-constrained alternatives also
exclude gaps and negative exact margins before per-tonne invoice rounding. The shared
truck cycle and cut location are assumptions. The example creates no dispatch authority.

Allocation tests cover the plan's 1,000 = 500 + 100 + 400 identity, shared capacity across multiple units,
exact normalized ranks, deterministic ties, break-even and tiny-negative margins, closure availability,
effective dates, seasonal gaps, final headroom rounding, fractional fills, deferred stock, duplicates,
context checks on skipped routes, conflicting unit landings, canonical identity, evidence limitations and bounded
work/input records.

## Split or retirement

At M2 this boundary becomes fforest-woodflow (K2); move the kernels and contract together.
