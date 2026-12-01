# fforest-market::market contract

Status: exact single-market clearing and supplied OwnImpact kernels exist as a numeric slice of BD-200;
supplied product qualification and standard supersession implement a functional slice of BD-703.
Full BD-200/BD-703, their codecs, registered verbs and formal §0.4 completion remain open.
Version: supplied-market-response-v1. Determinism: exact rational arithmetic, no floating fallback.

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

`response::own_impact` evaluates p = max(0, p0*(1-eta*delta_share)) for every explicitly supplied member,
where delta_share = (total_flow-baseline_flow)/basket_volume. The baseline is subtracted exactly once.
Baseline price/flow and total flow are nonnegative; basket volume is positive. Lower flow can increase
the scenario price. The prescribed zero floor is the only clamp. Member order and duplicates remain
visible. No central member, default grid, fitted scalar, average price or estimated elasticity is selected.

Network clearing, haul arcs, bidder behavior, contract/settlement events, basket admission, market-event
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
