# fforest-market::woodflow contract

Status: partial implementation of BD-193 (§0.4). Versions: exact-haul-v1,
monthly-haul-assessment-v1 and whole-trip-truck-capacity-v1. Arithmetic is exact and pure.

## Purpose, layer, closure and unlock

Boundary module of fforest-market (§31.6), K2 market/operations, main closure, unlocked at M0.
It evaluates caller-supplied freight/netback inputs, joins them to the existing monthly RoadNetwork
compiler output, and calculates whole-trip fleet throughput from explicit capacity inputs.
The economics answer concerns one product identity, market node, quantity basis and season.

## Ownership and exclusions

evaluate_haul implements the §17.6 economic reach calculation with six separately priced freight
leg kinds. assess_routes reads the public RouteTables::route and provenance interfaces, preserving
each month's actual distance, path, road-class mix, distance basis and evidence. truck_capacity
uses explicit payload, operating hours, cycle components, trafficable days and fleet size.

Source prices, cost levels, product qualifications, applicability coordinates, payload rules and
cycle durations belong to the caller. No empirical cost, legal payload, travel time, trafficable
day count or margin is inferred. Required margin is explicit; a caller may deliberately supply zero.
Payload jurisdiction labels and source references are retained declarations, not verified law.

The full LandbaseView and sealed-Landbase loader remain pending. RouteTables is an existing checked
compiler result, not an implementation of that future interface. ProductSpec, FreightCard,
market-state/as-known-at events, contract admission, pricing feeds, custody and dispatch remain
separate work. A product Digest32 identifies the caller's immutable specification; no qualification
or full ProductSpec is synthesized. These kernels do not complete BD-193 or BD-197.

## Public types and formats

Inputs: HaulDenominator, HaulEvidence, QuantityRate, HaulLegKind, HaulLeg, HaulScope, NetbackInputs,
PayloadRule, HaulCycleMinutes and TruckSchedule. HaulDenominator privately retains a positive
ExactValue, its complete immutable UnitRow and its full MeasurandId. Supported wood denominators
are Mass and physical Volume; Length is admitted for freight distance denominators. Log-scale and
nominal lumber are refused because their additional rule/merchandising admission is not retained
by ExactValue. No same-dimension conversion authorizes an unlike wood denominator.

HaulEconomics and RouteAssessment are immutable. ExactHaulAmount retains its quantity denominator,
accounting-unit version and scale, economic basis and exact major-currency fraction. PricedHaulLeg
retains each original rate/source/denominator with its normalized signed rate. MonthlyHaul contains
Priced, Gap or OutsideRoster; each Priced record retains its RouteClaim, RouteProvenance and RouteCost.
EconomicReach is WithinRadius, BeyondRadius or NoPositiveMargin. EconomicAvailability describes all,
some or none of the requested months; it is not a booking state. TruckCapacity retains exact daily
and total MeasuredQty throughput, completed trips and unused minutes per truck-day.

Standalone canonical P-8 diagnostics bind supplied money, unit definitions, methods, bases,
evidence, product/node/season scope, domain and applicability inputs. Freight input order is
canonicalized without dropping duplicate charges. Domain-separated identities use the prefix
fforest-market/woodflow/ with haul-inputs-v1, haul-result-v1, route-assessment-v1, payload-rule-v1 and
truck-capacity-v1. RouteAssessment binds the network identity and complete compilation input identity.
Diagnostics are not FMT-OFFER-1, FMT-LOT-1, an admitted Claim or a dispatch credential.

## Invariants and guards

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

Arithmetic shares bounded WorkBudget; exhaustion produces no partial result or floating substitute.
Haul inputs additionally limit freight legs to 256, applicability to 64 axes and canonical input
bytes to one MiB. These are implementation bounds, not forestry or operating policy.

## Refusals

Completed core refusals are preserved: 107 incompatible denominator/distance method or missing
admission; 109 redefined/absent immutable unit; 110 malformed seasons, nonpositive denominators,
negative charge magnitudes or invalid truck inputs; 111 unrepresentable output; 115/116 incompatible
money contexts/currency; 121 invalid rounding; 210 applicability/season outside scope; 218 invalid
net distance freight or canonical input; 242 exhausted resource bound. Other completed core
quantity/money errors propagate with their original code. Route gaps are successful data.
There is no booking operation here, so this slice does not mint a REF-163 booking decision.

## No claims

No calibration, real price forecast, legal access permission, mill opening/acceptance, axle-limit
approval, crew/truck availability, lawful payload, field source admission or dispatch commitment is
established. EconomicAvailability never means Bookable. No full BD-193 closure, GATE-WOOD-01 pass,
fixed-price allocation, G-SEP-1 certification, FMT-OFFER-1 publication or registered command is claimed.

## Stack, lifts and analogues

Uses fforest-core exact money, quantities, canonical encoding and hashing; fforest-claim evidence
meets; and fforest-landbase checked RouteTables. No K4 value helper is imported. No new numerical
dependency, I/O, clock, randomness, network request or floating arithmetic is used by the kernels.

## Verbs and gates

Library: evaluate_haul, assess_routes and truck_capacity. Run cargo test -p fforest-market and
cargo run -p fforest-market --example haul_probe. Registered M1 woodflow verbs remain separate work.

Haul tests cover 24 independent Python Fraction answers, six-leg decomposition, unit/method/currency
guards, denominator normalization, exact length conversion, canonical order, duplicate charges,
evidence caps, route gaps, seasonal paths, applicability against actual distance, monotonicity,
large cancelling sums, resource limits and HalfEven boundary behavior. The probe compiles a real
synthetic graph and joins it to supplied prices: a 50-mile economic radius, 30-mile summer path with
$8.60/ton freight and $4.40/ton remaining margin, 60-mile winter path with $15.20/ton freight and
-$2.20/ton remaining margin, then a typed gap when that alternate road closes. These are fixture
identities, not observed prices. Truck tests cover the 375 t/day and 15,000 t/40-day Fermi identity,
queue shocks and the declared payload/season/measurement guards.

## Split or retirement

At M2 this boundary becomes fforest-woodflow (K2); move the kernels and contract together.
