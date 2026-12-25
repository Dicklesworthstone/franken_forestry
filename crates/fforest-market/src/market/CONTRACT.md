# fforest-market::market contract

Status: exact single-market clearing and supplied OwnImpact kernels exist as a numeric slice of BD-200;
supplied product qualification and standard supersession implement a functional slice of BD-703.
Supplied reachable-buyer concentration and fixed-price closure scenarios implement a slice of BD-199.
Checked replayable price processes implement the numerical slice of BD-198 described below.
Full BD-198/BD-199/BD-200/BD-703, their registered formats/verbs and formal §0.4 completion remain open.
Version: supplied-market-response-v1; supplied-price-process-v1. Response and basket arithmetic are exact rational;
price processes explicitly use binary64 with lifted deterministic math and Philox.

## Purpose, layer, closure and unlock

K2 market boundary within the main-closure fforest-market crate (§31.5). The crate is unlocked at M0;
these are the pure mathematical operations described for M1 in §19.3/BD-200. They accept supplied curves
and scenario elasticities. They neither infer an empirical market nor create transactions.

## Ownership and exclusions

`clearing::partial_eq` scans one supply and one demand curve on their common quantity domain. Curves are
linear between their supplied knots. Quantity knots must start at zero and strictly increase. Prices may
be nonmonotone or signed: the scan returns the first crossing even when later crossings exist.
If S(0) > D(0), it returns NoTrade with [D(0), S(0)]. Otherwise equality at zero or over an interval selects
the least quantity. Without a crossing, the shorter curve ends at CapacityBound with [S(q_max), D(q_max)].
The algorithm merges knot grids and solves each intervening linear gap exactly, with no extrapolation.

`partial_eq_with_capacity` additionally accepts a nonnegative measured limit on the same
admitted coordinate. The result retains this limit even when slack. The scan stops at the
least of the three ceilings, interpolating the original segments at that quantity. Neither
price schedule moves. The opening no-trade and equality rules still apply. With zero capacity
and positive excess willingness to pay, the band is evaluated at zero and nothing trades.
An input with binary64 lineage needs its own logged export before admission.

`response::own_impact` evaluates p = max(0, p0*(1-eta*delta_share)) for every explicitly supplied member,
where delta_share = (total_flow-baseline_flow)/basket_volume. The baseline is subtracted exactly once.
Baseline price/flow and total flow are nonnegative; basket volume is positive. Lower flow can increase
the scenario price. The prescribed zero floor is the only clamp. Member order and duplicates remain
visible. No central member, default grid, fitted scalar, average price or estimated elasticity is selected.

Network clearing, haul arcs, bidder behavior, contract/settlement events, promoted basket admission, fully admitted market-event
replay, curve fitting and calibrated forecasts remain outside this slice. The one-curve kernel has no
unused network quantity-step parameter. BD-208 owns the discretized MinCostWelfare network solver.

`products::ProductRegistry` admits a supplied product catalog and optional separate StandardEdition
authority. ProductSpec separates MaterialIdentity from SalesSku and edition-pinned IntendedUseSpec.
Qualification applies supplied species, minimum/maximum small-end diameter, maximum butt diameter,
length, sweep, defect, moisture, visual/structural grade, treatment-use category, preservative retention,
penetration, acceptance and certification requirements. Missing required observations do not qualify.
Moisture names wet-mass or dry-mass basis explicitly. Multiple products may qualify for the same log;
this result neither selects a cutting pattern nor creates a sale or custody event.

StandardEdition retains a supplied identifier, family, source, optional checksum and evidence.
Grading/treatment/certification authority is separate from UnitRegistry's log-scaling rule rows.
The caller supplies the authority snapshot; the kernel does not look up standards or infer an edition.
Physical-only product rows may use ProductRegistry::new; rows referring to quality standards use
new_with_standards. Substitution SKU references must resolve but never waive qualification.

### Supplied basket concentration and Layer-1 shocks

`basket::analyze_basket` joins an explicit outlet roster and product-specific historical receipts to
immutable `HaulEconomics`/`RouteAssessment` pairs for one unit, product and operational instant. The UTC
month selects each route. The route must bind the same node, unit, product, economics digest and common
network compilation. Exact nonnegative margin and an economically feasible path are both required;
a rounded economic radius cannot make a negative exact margin eligible. Missing assessments, route
gaps, outside-roster nodes, uneconomic routes, unopened mills and closures remain distinct states.
Missing, outside-roster, unattached or mixed-basis routes for positive or unknown receipt mass produce
`UnknownReachability`, never a concentration bound that silently excludes a possible buyer. Known
seasonal closures and disconnected supplied paths remain explicit exclusions. A declared zero receipt
mass cannot change the receipt-share HHI even when its route is unknown.

Each receipt identifies its product, complete admitted measurement coordinate, historical window,
availability and evidence. All included quantities use the same window and measurement definition,
and that historical window must end by both the operational instant and the knowledge cutoff.
A missing or unavailable receipt produces `MissingReceipts`; no zero is imputed. Facilities sharing a
`facility_group` are summed before squaring shares. Outputs always state `share_basis: receipts`.
Historical receipts are never promoted to rated or practical capacity, utilization, spare headroom or
a capacity envelope. Verified-capacity concentration requires a future admission boundary.

`FringeReceipts` retains omitted mass for the same unit/product/window and a supplied cap per physical
fringe facility. The caller declares fringe facilities reachable at the operational instant and
disjoint from retained facility groups; the cap applies after alias grouping. Unknown affiliation,
reachability or omitted mass must use `None`, yielding `UnknownFringe`, even when retained mass is zero.
An explicit zero fringe is required to declare no omitted reachable mass. Positive fringe requires a
positive cap. HHI bounds include all fringe mass in the denominator. The lower bound atomizes its
squared shares; the upper packs it into whole capped facilities plus an exact residual. No facility-count
loop or floating arithmetic is used. Five retained facilities of 100 with 150 fringe capped at 100 give
retained-only 2,000 and exact bounds 200,000/169 through 250,000/169. A fully listed fringe of three 50s
gives 230,000/169, inside the interval. No positive known mass yields `NoPositiveMass`, not HHI zero.

Events support open, close, residue loss and half-open curtailment spans. The named node selects its
physical facility group, and the operation applies to every known alias. Aliases must agree on their
initial opening date; operations before that date refuse. Both the event and its target node's
identity/group declaration must be available before supersession and effective-time evaluation.
A future alias-to-facility mapping cannot transmit an otherwise known event to a known alias. A known revision can correct an earlier event's date;
an unavailable revision cannot suppress a known event. Revision chains must be acyclic, unambiguous,
availability-ordered and confined to one node. Contradictory same-time open/close changes refuse;
corroborating reports retain both source identities.
Overlapping curtailments take their minimum supplied factor. A partial curtailment retains original
historical receipts; factor zero removes the outlet. Reopening the mill does not silently restore a
lost residue outlet. Residue treatment is an explicitly supplied product role.

`basket::stress_layer_one` applies a supplied mill-closure or residue-loss counterfactual to the
target's entire physical facility, including every known alias, in an immutable basket report. It returns before/after snapshots while leaving the baseline unchanged.
Prices and original receipts remain fixed; no OwnImpact or clearing response runs. A residue-loss
shock changes only a residue-role basket. Unknown targets refuse, and scenario evidence is met with
Assumed. The result retains `pricing_layer: 1`, its baseline identity and the exact shock.

All supplied rows, including excluded or unavailable rows, are structurally validated before a result
is released. Rosters are bounded at 256 outlets/routes and 1,024 events, individual diagnostic records
at 256 KiB, and complete inputs at 16 MiB. One shared S0 WorkBudget bounds arithmetic. Canonical input
identities retain complete supplied sources, measurement definitions, routes, economics, events and
fringe; permutations do not change results. Audit bytes contain all supplied inputs and are not an
agent-safe projection of sealed or unavailable information.

These are supplied-input diagnostics, not FMT-MILLU-1 decoding, an authenticated mill universe,
FMT-MKTOBS-1 admission, a verified capacity model, booking authority, fitted market power, a price
forecast or formal BD-199 completion. Anonymous fringe reachability and affiliation are explicit
caller assumptions. Tests in `tests/basket.rs` define the plan fringe answer, facility grouping,
facility-wide closures, revised availability, curtailment, residue separation, missing data,
unknown reachability, route integration, historical timing, canonical permutations, common mass
scaling, context refusals and work-budget exhaustion.

### Supplied price processes (§19.7–19.9, BD-198 numerical slice)

`process::PriceProcess` checks a `PriceProcessSpec`, opening Money, complete PriceBasis, WorldConditionId
and declared ProcessEvidence against MarketContext. OU half-life and model steps are positive exact
YearFractions, retained in input identity and only approximated for numerical evaluation. Volatility,
transition probabilities and seasonal multipliers are exact Ratios. All prices/levels must be positive
and share the opening money's complete version, accounting scale and economic basis. Seasonal multipliers
must be positive and sum to exactly four; no approximate equality or silent normalization is used.

The four laws follow §19.7. Log-OU uses kappa=ln(2)/half_life and rho=exp(-kappa*step).
LongRunLogMedian(m) targets ln(m); LongRunArithmeticMean(mu) targets ln(mu)-sigma²/(4*kappa).
`expm1` preserves OU innovation variance for small steps. The price-level NearRandomWalk applies
-sigma²*step/2 to its log drift. RegimeShift first switches using the current regime's stay probability,
then samples the chosen level times exp(sigma*z-sigma²/2). Seasonal samples the explicitly selected quarter
with the same corrected level multiplier and advances the quarter modulo four. Regime/seasonal sigma is
per sampled level, not per square-root year. The supplied regime step is retained as time metadata; it
does not rescale the stated per-step transition probabilities. No price is clipped or floored. A zero,
nonfinite or otherwise unrepresentable computed price returns a domain error with no partial path.

`SuppliedDrawKey` is an explicitly supplied seed/tile/kernel tuple. Counter s maps to
Philox4x32-10([s low,s high,tile,kernel],[seed low,seed high]), matching core's lift golden word layout.
One block is used per step. Normal input is (out[0]+0.5)/2^32, transformed with pinned Acklam coefficients
and two Newton steps through lifted det::ln/sqrt/erfc/exp. Regime switching compares out[1]'s exact
midpoint rational to p_stay with u128 arithmetic, without first rounding that threshold to binary64.
No additional draw, rejection loop, ISA transcendental, clock, filesystem or network is used.

`ProcessState` privately binds the model identity and supplied key, unrounded price and log, counter,
regime/next quarter and previous effective date. `start`, `advance` and `path` never recurse on exported
Money cents. Whole and resumed paths agree bit for bit under the same inputs. Effective dates must
strictly increase, including across resumed paths. Every supplied PriceRelease retains its effective
date, availability date and source. A generated realization cannot be released before its effective
date; future announcements belong to the separate MarketEvent layer. `as_known_at` exposes only released
price/date/source views, including when publication order differs from effective order. The view's
accessors and Debug omit draw keys, counters, hidden regime and continuation state.

Process prices remain conditional uncalibrated scenarios. Evidence meets Assumed with the supplied
source class; neither deterministic evaluation nor exact output representation strengthens it.
`stationary_mean` and `stationary_log_median` report analytic continuous-law moments for OU. A mean anchor
of $21.50 has median $20.88850556; a median anchor of $21.50 has mean $22.12939546 at half-life 2 and sigma
0.20. The finite uniform grid and binary64 arithmetic approximate those laws; their samples are not
asserted to satisfy an exact continuous Gaussian distribution or exact martingale identity.

`export` checks model/context identity and uses one explicit HalfEven monetary export. The supplied opening
retains exact Money provenance, which survives only true identity transitions of a zero-volatility
NearRandomWalk. It therefore preserves ordinary monetary threshold ties and exact opening-price proceeds.
Generated prices use the exact fraction of their computed binary64 bits; matching the opening's bits never
invents exact monetary provenance. The resulting PriceExport retains condition, denominator and the exact
fraction beside rounded Money. This fraction is not an exact analytic price forecast. Internal settlement
consumers share the same admission and arithmetic meter while multiplying before the aggregate export.

Canonical diagnostic process inputs retain all exact parameter declarations, opening money, admitted
money definition/scale, full price-denominator admission, world condition, source and evidence. Diagnostic
path records additionally retain release sources/clocks, draw words and unrounded states. Path v2 records
and their hash domain explicitly bind optional exact-opening provenance; process input identity remains v1.
There is no implicit reinterpretation of existing v1 path bytes. Input records
are bounded to 1 MiB, paths to at most 65,536 steps (callers can lower this limit), and canonical path
records to 64 MiB, checked incrementally while encoding. Exact admission/export arithmetic uses the S0
WorkBudget; fixed-cost floating transitions use the explicit step bound. Counter exhaustion refuses.
These author-side diagnostics contain the supplied key. They must not be used as sealed-gym agent
receipts; the restricted released view does not establish an OS-process isolation boundary.

Completed S0 errors cover 109 definition changes, 115/116 money mismatches, 121 export policy,
210 invalid domains/nonrepresentable numerical output, 218 mismatched model/state or malformed metadata,
and 242 resource exhaustion. `require_martingale_control` produces typed MissingMartingaleControl with
registered code 178 and qual:admin guidance when a timing-sensitive supplied roster omits NearRandomWalk.
The 178 catalogue row remains incomplete upstream; this helper does not fabricate a full Refusal envelope.

Module tests cover the published OU moments and cent exports, known Random123 output, Normal tails,
continuous-law midpoint quadrature, a fixed-key 20,000-draw OU moment, regime-switch word independence,
exact switch thresholds, sigma-zero behavior, full/resumed replay, source/clock/scale mutations, visibility,
unrepresentable prices and input/step/counter limits. `cargo run -p fforest-market --example
price_process_probe` emits all four families (both OU anchors), dated scenario prices and control failures.
Linux tests do not establish the separate aarch64-darwin portability gate. Kernel registry admission,
KernelCtl/identity/replicate key derivation, full EventClock/FMT-MKTOBS-1 codecs, ConfirmationTask freeze,
KA-12's timing optimizer, forecast registration and sealed-world wiring remain outside this slice.

### Deliverable-supply filters (`ff-wp-06-fyq.2`)

`market::supply_filters` defines `FilterKind`, `RatioOrRange`, `SupplyFilter`,
`WaterfallStep`, `SupplyWaterfall`, `reject_raw_fia_as_supply`, and
`compute_supply_waterfall`. Raw FIA standing volume is never admitted directly as
deliverable supply (`FFOREST-REF-210`). Filters must execute in canonical order
(`Willingness`, `SetAside`, `SeasonalOperability`, `DiameterForm`, then `Capacity`
applied last strictly as a minimum), propagating [`EvidenceClass`] via
`fforest_claim::claim::evidence::meet` so any uncalibrated `[U]` or weaker filter
caps the resulting waterfall's evidence class.

### Named stress-scenario library (`ff-wp-11-a07.1`)

`market::stress_library` defines `Participant`, `BindingStage`, `OutletState`,
`ShockComponent`, `UContext`, `StressScenario`, `MechanismCatalog`,
`StressScenarioLibrary`, `Fs1FixtureBasket`, `IncidenceReport`, and
`evaluate_stress_scenario`. The seven M2 named scenarios compose existing Layer-1
events, Layer-2 families (`BindingStageIncidence`), diesel/freight cards, and the
`supply_filters` deliverable-supply waterfall; unknown mechanism references and
non-`[U]` Gemini context figures refuse `FFOREST-REF-210`. Assertions test
structural sign patterns and keyed determinism rather than `[U]` level magnitudes.

### KPI and product registry readers (`BD-583`, `BD-703`)

`market::kpis` implements the §26.8 `FMT-KPI-1` (`registries/kpis.toml`) §30.6 TOML
reader, canonical P-8 row hashing (`derive_key("FMT-KPI-1")`), dated rule-edition
evaluation (`Kpi`, `CashBridge`, `QoePack`), period-end window enforcement
(`FFOREST-REF-512` exit 3), strict structural validation (`FFOREST-REF-218` exit 8),
and subset enforcement (`FFOREST-REF-527` exit 8).

`market::products_toml` implements the §17.4 / §19.9 `FMT-PRODUCT-1`
(`registries/products.toml`) §30.6 TOML reader, canonical row hashing
(`derive_key("FMT-PRODUCT-1")`), multi-product physical/commercial qualification,
single-sale custody guard (`FFOREST-REF-165` exit 8), treatment/use-category mismatch
refusal (`FFOREST-REF-161` exit 3), and standard-edition supersession staling
(`FFOREST-REF-214` exit 6). Launch rows remain supplied downstream; M1 fixture rows
are explicitly labelled `fixture = true` / `Assumed`.

## Public types and formats

MarketContext borrows caller-admitted UnitRegistry, MoneyBasisBook and FaUnitScales definitions.
PriceBasis binds SupportRef, full MeasurandId and a positive exact price denominator. It keeps an admitted
zero MeasuredQty as a coordinate identity: equality includes the immutable UnitRow and, where applicable,
the entire rule-edition and merchandising rows, rather than only the unit number or rule label.

PiecewiseCurve admits every decimal quantity and Money knot before returning a checked immutable curve.
CurveKnot exposes its admitted quantity and original money. ClearResult retains both complete input
curves, the condition identity, NotCalibrated, its exact ClearOutcome and arithmetic work usage.
Outcomes are Cleared, NoTrade and CapacityBound. Exact quantities remain MeasuredQty fractions; exact
prices remain major-currency WideFrac values per the retained PriceBasis.

OwnImpact retains its checked baseline price, physical flows, basket volume and ImpactElasticityFamily.
The family constructor explicitly names assumed scenarios. ImpactResult retains the model, total flow,
delta_share and every ImpactPrice member. Each ExactPrice has a mandatory WorldConditionId and the only
admitted calibration state, NotCalibrated. Private fields prevent erasing or replacing that context.

ClearResult::to_exact and ExactPrice::to_money perform explicit HalfEven exports through existing S0
MeasuredQty::to_exact and Money::from_fraction. A clearing export retains the exact original result,
one quantity rounding record when quantity is present, and one record per price endpoint. Even an
exactly representable quantity records the requested export policy. No intermediate is rounded.
PriceExport retains its exact price and denominator beside its Money DTO. The Money is a price per that
denominator, not total cash authorized for posting. Rounded bands are display values; attached exact
endpoints retain the actual mathematical bounds.

These types are checked in-process inputs/results, not the complete ProductSpec/ResponseFamily DTOs,
FMT-MKTOBS-1 records, persisted claims or a decoder admitting external results. The example emits labeled
diagnostic NDJSON; it does not establish a new registered storage format.

Product registrations retain full quantity coordinates and applicable standard definitions in bounded
canonical bytes. Qualification retains the product and registry identities, full canonical supplied
facts, unmet requirements and weakest input evidence. A changed source, standard definition or log
observation changes its audit identity. ProductRegistry::spec_current and the free spec_current guard
reject affected product cards when the supplied authority declares a cited edition superseded.
These are local FFOREST-SUPPLIED-PRODUCT diagnostic records; the FMT-PRODUCT-1 TOML reader and partner
launch catalog remain pending.

## Invariants and guards

Supply and demand require identical support, physical denomination, full measurement basis/method and
admitted definition. An equal dimension or a shared numeric unit id never substitutes for compatibility.
Every curve knot is checked, including later knots beyond an early crossing or no-trade condition.
Zero prices still require admitted currencies and economic bases.

All monetary inputs share one immutable currency version, accounting scale and economic basis. Checked
curves and impact models recheck definitions at evaluation; exports recheck both physical and monetary
definitions. A changed log-rule checksum, merchandising row or unit SI factor is refused at solve/export.
No automatic kg/tonne, board-foot/log-rule, real/nominal, tax, financing or FX conversion is performed.

The public numerical calls share a WorkBudget across their entire computation and cannot raise S0's
DEFAULT_WORK_LIMIT. Curves contain at most 16,384 knots and impact rosters at most 4,096 members, bounding
allocation/admission independently of arithmetic. S0 limb bounds also apply. A failure returns no partial
clearing, member roster, rounded money or substitute approximation.

Products enforce bounds on catalog/standard rosters, fields, quantity metadata and encoded bytes.
All supplied quality observations are admitted even when a particular product does not require them.
Retention thresholds compare exact quantities only after full method/unit/basis compatibility checks;
binary-origin quantities require explicit prior quantization. Supersession chains must be acyclic and
unambiguous. Required grades and acceptance labels use exact equality, with no invented grade ordering.
Interpreted quality observations carry an explicit assessment edition, and required label comparisons must
use the intended-use edition. A grade constraint without an edition-pinned SKU is refused. Superseding
a required certification also stales the affected product, including a card from an older catalog snapshot.

## Refusals

Existing completed S0 refusals cover 102 support mismatch; 105 physical basis or price-denominator
mismatch; 106 inconsistent log-rule/merchandising binding; 107 undeclared units or currency;
109 coordinate/admitted-definition changes; 111 monetary export range; 113 method-edition mismatch;
115 currency-version/accounting-scale/economic-basis mismatch;
116 cross-currency conversion required; 121 missing/incorrect export policy; 210 invalid quantity/model
domain; 218 malformed curve order/size or identifier admission; 242 knot/member/work/limb limits.

MarketError retains MoneyError, CardApplyError and WideError variants. Physical arithmetic failures stay
typed when S0 provides no corresponding monetary refusal mapping. Refusal messages use completed S0
constructors; no new market code or registry row is synthesized. Missing scenario identity and a calibrated
result are unrepresentable here. Broader fitted-point-input/Layer-2 decode checks remain BD-200 integration.

Product qualification uses 161 for unmet selected-product requirements and 214 for a cited superseded
standard. ProductError retains the code, field and detail; unresolved/contradictory declarations use 218,
quantity context errors preserve their S0 codes, and bounded-input exhaustion uses 242.

## No claims

These are uncalibrated supplied world conditions. Mathematical exactness does not establish observed
supply, demand, future prices, market power, a firm quote, a feasible dispatch or real trade. Input support
and world-condition references are retained, not authenticated. The module neither observes nor fits
data. It provides no auction cash, forecast registration, FMT-MKTOBS-1 codec, stress-event CLI or gate
completion. BD-200 and downstream market/network/forecast beads remain open.

Product and standard evidence are supplied declarations, not authenticated grading, treatment, buyer
acceptance or certification. Qualification does not estimate taper, render a log-scaling formula,
infer substitutions or permit selling the same wood twice. Product sales and custody remain downstream.

## Stack, lifts and analogues

Numeric kernels use S0 quantity admission, exact fractions, work bounds, money admission and rounding.
Product qualification also uses the existing claim evidence meet. The module imports
no K4 valuation helpers, numerical dependency, solver, clock, RNG, file or network interface. Existing core
MeasuredQty carries complete unit admission and executes quantity export; no duplicate rounding law is
implemented. The independent Python Fraction corpus intersects all pairs of line segments algebraically,
then selects the least admissible root; it reads no Rust output and differs from the merged-knot scan.

## Verbs and gates

Library checks are in tests/clearing.rs and tests/own_impact.rs. They cover the §19.3 exact pairs
(260/3, 56/3) and (1700/21, 416/21), the exact 8/7 price gap, HalfEven exports 86.667/18.67 and
80.952/19.81, 136 independent oracle cases, overlaps, nonmonotone multiple crossings, unequal knot grids,
no trade, capacity, redundant knots, signed ties, late-invalid knots, all contextual mismatches and limits.
OwnImpact tests cover the explicit five-member grid at delta_share=0.06, retained duplicates/order, baseline
subtraction, reduced flow, zero floor, invalid inputs, exact-before-overflow behavior and shared work limits.

tests/product_qualification.rs covers multiple eligible products, inclusive oversize limits, missing quality
facts, exact retention, grade/treatment assessment editions, both supersession guards, certification revisions,
complete source identity, conflicting authority declarations and refusal of unquantized binary quantities.

`cargo run -p fforest-market --example market_clearing_probe` prints six clearing scenarios and all five
explicit OwnImpact members, each with pricing layer, condition identity, calibration none and exact/rounded
values. This is a library example, not a registered verb. GATE-MKT-03 and all formal milestones remain open.

## Split or retirement

Market remains in fforest-market at the M2 split (§31.4). Network clearing can consume these exact contexts
after its separately specified admission. Retain this contract with the numeric boundary.
