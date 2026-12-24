# fforest-market::value contract

Status: pure LEV, standing-age DCF, dated DCF, terminal break-even and supplied harvest-timing kernels exist (parts of BD-202/203/209); timing execution validation and formal §0.4 completion remain pending.
Version: recurring-cash-lev-v1. Determinism: exact rational arithmetic with canonical sorted inputs.

## Purpose, layer, closure and unlock

Boundary module of fforest-market (§31.6) owning LEV/DCF valuation. Layer K4 (§31.5), main closure, unlocked at M0.
This slice supplies §15.1 and §20.3 recurring-cash identities without requiring an invented biological model.

## Ownership and exclusions

Inputs are a positive integer-year rotation, signed money settled at years 0 through T, explicit carry, a positive
annual RateClaim, admitted currency scales/economic bases, and declared cash/rate evidence. Positive cash is
received by the owner; negative cash is paid. Year-zero costs recur at every rotation start; terminal receipts
recur at every harvest. All cash names one support and total or per-denominator basis. Year k is exactly k annual
compounding periods from RateClaim.valuation_at; there is no calendar-day inference. The original day-count
convention is retained.

The kernel groups same-date cash with WideInt and compounds through gaps between dates:
LEV = FV(cycle cash) / ((1+r)^T - 1) - c/r.
Included annual carry is a nonnegative cost paid every year end, forever; c is zero only for an explicit
Carry::Excluded. Callers must not duplicate this cost in cash rows.

Harvest timing compares cutting now with holding until a later supplied yield. `one_step_timing` accepts an
affine conditional price mean and solves the cut/hold values and nonnegative crossing price in exact rationals.
`finite_harvest_timing` solves the complete contingent policy on a supplied finite, fully observed price-state
law. It applies V(age,state) = max(cut, beta * (E[V_next] - carry)), with forced cutting at the last age.
Bare-land continuation enters exactly once, on cutting; a held year pays carry at year end. Yield rows describe
alternative stopping ages, not sequential removals. The price law is stationary across annual steps.

### Dated cash and explicit continuation (BD-203 slice)

`value::dcf::discounted_cash_flow` values a supplied `CashSet` over explicit settlement dates and a declared
horizon. It reuses S0 certified discounting: integer annual horizons remain exact, fractional/continuous
horizons retain outward proof bounds, and the combined signed cash plus terminal marks rounds only once.
Separately displayed operating and continuation amounts may differ by a cent from their rounded sum.

`CashSet::from_contract` binds the immutable cash replay, complete world, total-cash support and admitted currency
scale. It imports only actual advance/payment receipts, never invoices, recognition, due dates or unpaid amounts.
A contract total cannot be relabeled as a per-acre amount. The replay as-of is a conservative availability bound.
Replay availability and aggregate source evidence remain binding even when the report contains no receipts.
Supplied scenario cash can explicitly retain its own checked per-denominator basis.

`CashSet::from_contract_extension` imports only new actual receipts from a later cumulative
contract replay that retains the entire original canonical history and admitted definitions.
Every original receipt remains exact. Newly introduced receipt occurrences must settle strictly
after the original report's through boundary; an omitted historical or exact-boundary payment
cannot be relabeled as continuation revenue. The original report's already-counted receipts,
including payments exactly at the boundary, do not enter the returned set again. Invoice due
dates still create no cash; actual late installments and holdback releases retain their dates.

The constructor-private `ContractCashExtension` proof binds both replay and input digests,
contract, complete world/support/money coordinate, cutoff and later boundaries, retained
receipt count and selected source-occurrence IDs. `contract_extension()` exposes this proof
on a direct CashSet and on each original CashAdmission after a checked union. The registered
FMT-CAPPROG-1 family uses explicit version1/kind SuppliedContractCashExtension for this supplied
diagnostic. Direct extension DCF uses existing v3 records with conditional provenance;
ordinary unextended DCF and merge record bytes remain unchanged. Empty extensions retain
their later knowledge time and weakest replay evidence. Documentary EvidenceRefs may repeat;
distinct actual source-occurrence IDs remain separate payments.

Checked unions retain their conservative whole-contract exclusivity: an original full replay
and its extension cannot both enter one union, nor can overlapping extensions. A consumer
joining original and future cash must retain the checked ancestry and combine the admitted
dated legs explicitly. This bridge admits no forecast payment, new valuation premise,
terminal mark or payment authority. Admission charges both input records, inspected receipts
and proof bytes; nested unions bound extension metadata before cloning or serialization.

Every request names the money/rate basis, knowledge time, rate availability, settlement horizon and carry choice.
Included carry requires dated nonpositive Carry rows, including an explicit zero when appropriate; no calendar
or annual expense is inferred. Continuation marks must match the horizon and carry treatment. All monetary
definitions are admitted before arithmetic, and results retain source evidence without improving its class.
Scenario cash and scenario-specific terminal marks must use one ScenarioDrawId; distinct outcomes are valued
separately. Duplicate scenario rows are retained, while duplicate actual receipt occurrences refuse.

The caller supplies a nonempty roster of disjoint accounting rights scopes. Disposal cash extinguishes its
scopes; a terminal mark can cover a remaining scope once. Overlapping disposals/marks return registered code185.
Missing scopes yield PartialValue, or registered code190 when complete coverage is required. These two local
error variants report their catalogued codes and exit3 without claiming a completed S0 Refusal envelope.
Coverage means only coverage of the supplied roster, never legal title validation or a verified asset appraisal.

Canonical diagnostic inputs/results bind all raw rows, admitted definitions, world/support, knowledge and
settlement dates, source identities, marks, carry, rate, rounding and discount proofs. Reordering rows has no
effect; source/date/definition changes do. Limits cover rows, rights, canonical bytes and one shared arithmetic
work budget. Failure returns no partial valuation; DiscountError retains available proof bounds.

The supplied continuation is not a registered ConfirmationTask policy or FMT-CAPPROG-1 ValueOpinion. Full
BD-203, common-draw tornado/return decomposition, CLI reachability and formal gate evidence remain open.
Focused validation: `cargo test -p fforest-market --test dated_dcf`; synthetic demonstration:
`cargo run -p fforest-market --example dated_dcf_probe` (the same $100,000 settled now vs after60days).

### Owner capture and actual receipts (§20.3)

`capture::capture_value` computes the checked S0 ValueBridge for one declared lever and baseline. Physical
surplus is exact unit improvement times quantity/quoted denominator, with complete quantity admission and
one aggregate HalfEven export. Aggregate physical output cannot acquire a per-acre label without an explicit
normalization. Fixed-stumpage no-pass-through, delivered capture, fractional sharing and supplied party
allocations retain their distinct assumptions. A sharing allocation rounds the owner once and gives the
exact minor-unit residual to the other party, conserving every cent.

Owner cash is mandatory and separate from allocation: either an explicitly sourced scenario amount or the
actual-receipt difference between two immutable contract replays on the same world, through date and money
basis. Unpaid invoices and recognition create no cash. Even empty reports retain replay availability and
evidence. Contract totals cannot be relabeled per denominator. All source dates must be available at the
knowledge time. Physical evidence remains separate from capture/cash/cost evidence; overall evidence is their
meet with a Derived ceiling. The record retains all assumptions, source identities, admitted money/quantity
definitions and rounding inputs. Costs are signed changes against the baseline, including explicit savings.

`OwnerCash::MatchedDeliveries` compares two complete supplied rosters by contract ID.
Each side allows up to 256 contracts and 4,096 receipts in total, one measured
accepted-delivery invoice per contract, no advances. Invoice, event, source,
issue date, product, quantity and lot identities must match across sides.
Within each side, repeated contracts, invoices, lots, operational sources
and settlement events or sources refuse. Empty sides require zero surplus.
The caller establishes completeness and physical savings. Actual cash differences
sum before the single owner cost deduction. The capture digest binds both
sets of replay digests in contract order.

This is a bounded conditional calculation, not source authentication, a payment or an admitted contract.
It does not certify nonoverlapping headroom across different levers or claim to complete BD-700/203.
Tests: `cargo test -p fforest-market --test owner_capture`. Example: `owner_capture_probe`.

### Executing finite harvest policies and reconciling cash (BD-209/203 integration)

`value::timing::path::evaluate_harvest_path` solves the declared finite-state timing problem and executes its
adaptive policy alongside the strongest fixed harvest age selected from the opening state's expected values.
The caller chooses how adaptive cut/hold ties and best-fixed-age ties are resolved. Terminal cutting remains
mandatory. Each policy cuts once; its decision trace ends at that cut. Its future realized prices never select
an earlier action or the fixed benchmark. The result reports expected policy values separately from realized
path values: realized adaptive-minus-fixed gains can be negative even when the expected gain is positive.

A complete path contains exactly one dated state for every admitted age. Every state, source availability and
positive-probability transition is checked, including points after both policies have stopped. The policy must
be available at opening. Opening is the rate valuation date; each later date must be an exact integer number
of years from opening and exactly one year from its predecessor under the rate's own day-count convention.
Leap years are therefore accepted under an agreeing convention, never silently treated as 365-day periods.
Full-path validation is author-side work, not an actor observation view or a sealed-world isolation boundary.

The replay emits signed exact harvest and carry cash. Holding incurs carry at the next annual decision date;
cutting incurs no additional holding-year charge. Bare land, including an unrounded `LevValue`, enters once
as a continuation at cutting. Operating PV, continuation PV and their total retain exact rational values,
complete cash support/denominator, source evidence and the original scenario draw. Input/results bind the
policy law, full path, both tie choices, dates and references. Limits share the solver's bounded state/age/arc
and canonical-record sizes and one aggregate exact-arithmetic budget.

`HarvestPathComparison::to_dcf` provides the executable accounting bridge. It exports cash and the bare-land
mark to integer Money using explicit HalfEven rounding, preserves every rounding record, then invokes the
existing dated DCF with a caller-supplied world, rights roster and continuation identity. An immediate cut
with included carry exports an explicit zero carry row. Cash density remains cash density: no per-acre amount
becomes total cash. The export reports the exact discounted quantization effect separately from the original
unrounded policy path value. The complete replay record is conservatively available only after all its source
observations; an early cut cannot backdate knowledge of a proof containing later prices.

This evaluates a supplied fully observed finite law. It does not map continuous PriceProcess samples to grid
states, establish calibration, execute physical harvesting, admit continuation rights, or complete BD-209's
continuous crossed-enclosure certificate. Scenario identities are supplied, not a joint ScenarioIndex receipt.
The focused target is `cargo test -p fforest-market --test harvest_path`; the end-to-end demonstration is
`cargo run -p fforest-market --example harvest_path_probe`. Tests cover exhaustive small-path expectation
replay, future-path independence, negative realized gains, explicit ties, annual dates, carry/continuation,
exact LEV, DCF quantization, full-path refusal and canonical evidence retention. Validation in the authoring
session passed all 12 harvest-path tests, alongside all 13 timing and 21 dated-DCF regression tests.

### Observable price-policy replay (§19.2/§20.2/§20.3)

`price_replay::replay_price_policies` freezes complete dated hold/cut/threshold rule tables, derives one
logical-identity draw key through core rand/KernelCtl, generates one common price path, and values every
policy on that same path. All opportunities, quantities, costs, source dates and policy declarations are
admitted before simulation. Generated outcomes require a Sim world. The explicit day-count mapping must
match the price process's exact step; no implicit calendar conversion or fractional process step is supplied.

Threshold decisions see only the newest effective quote whose release date has arrived. A missing quote
causes a threshold rule to hold, and a late older release cannot overwrite a newer visible price. Declared
cuts remain explicit. `HarvestRule::OneStep` retains the exact existing timing crossing and its direction;
rounding a crossing for display never changes the executed rule. The policy result separately records the
visible decision quote and the actual same-date scenario price used to fix sale proceeds, even if that
execution price was not yet observable. Future prices, latent regimes, counters and random keys cannot enter
the internal decision function.

The supplied opening Money retains its exact fraction, including across a zero-volatility martingale's
identity transitions. Genuinely generated prices retain the exact fraction of their computed binary64 bits.
That distinction is explicit in price diagnostics. Settlement multiplies the unrounded price by admitted
yield/price denominator, then rounds the aggregate cash once. Cutting cost, interval holding expenses,
settlement lag and a supplied residual mark with rights disjoint from timber all enter the existing DCF.
When carry is Included, the first opportunity must be at the valuation origin so no initial holding interval
silently disappears. The last opportunity has no further interval and requires zero holding cost.

Cash source identities bind the complete frozen inputs, common price-path digest and individual policy.
Receipts retain this source preimage, complete decisions, settlement, cash lines, continuation rights,
discount certificates and separate input/result identities. Evidence is the meet of the supplied sources
with the scenario calculation ceiling. One control meter and one shared exact arithmetic allowance cover
price admission, all policy decisions, aggregate settlement and all DCF calls; failure returns no partial
policy result. Explicit bounds also cover steps, opportunities, policies, rights and canonical record size.

This is an author-side conditional replay. Its full report includes future diagnostics and is not a sealed
agent observation surface. It does not authenticate policy-freeze timestamps, source availability or a seed
commitment, fit a price law, optimize a continuous-price policy, issue a timing enclosure, or register a
ConfirmationTask. Full BD-198/203/209 and their admission gates remain open.

Tests: `cargo test -p fforest-market --test price_replay`. Example:
`cargo run -p fforest-market --example price_policy_replay` emits two supplied policies under all four price
families, keeping their common scenario draw and realized cash/PV separate from a calibration claim.

### Physical trajectory to scenario owner cash (§20.3)

`physical_cash::project_regime_cash` joins a `CompiledPhysicalRegime`, every nonzero committed cut's immutable
`HarvestBuckingReport`, explicit per-product owner prices and dated payment shares. Every cut must match its
complete physical report exactly, including world, list, date, source, opening and removal records. All-waste
cuts remain explicit and retain zero projected payments. The supplied stand area must use the admitted acre
coordinate, and every lineage's exact removed density times that common area must equal represented stems.
No support-to-stand association, ownership or spatial area is inferred.

Selected optimal arc quantities already contain cohort expansion. The bridge sums them by product without
another weight multiplication, checks product/price quantity coordinates and positive denominators, and
requires exactly one explicit owner rate for each selected sale product. Waste is excluded from sale revenue.
The optimizer's gross or netback is never substituted for owner proceeds. Exact product proceeds are summed
before one HalfEven aggregate sale export. Positive payment shares must sum exactly to one; rounding their
cumulative targets and taking successive differences conserves the rounded sale amount without losing cents.

Every scheduled action requires one explicit nonnegative expense, including a deliberate zero. Its declared
payment may precede the action, such as a seedling prepayment, but must remain within the regime opening and
financial horizon. Sale payments cannot precede the associated cut. Included carry requires an explicit row
for every physical boundary interval and any terminal-to-payment-horizon tail; exclusion requires a source.
No annualization, default free intervention or silent missing holding interval is supplied.

Only Sim trajectories are accepted, on total cash support with no per-denominator relabeling. Every source
must be available at the projection knowledge cutoff, which cannot precede the physical compiler's retained
knowledge time. All proceeds and expenses are Scenario/Operating or Scenario/Carry. Ordinary harvest revenue
does not dispose of land or future timber rights. The resulting immutable `CashSet` can enter existing DCF;
its caller still supplies terminal marks, declared rights, rate and valuation horizon. No invoice, scale
ticket, actual receipt, contract admission, title, calibrated forecast or complete value opinion is created.

Checked scenario cash freezes its admitted currency scale and retains aggregate source identity, availability
and evidence separately from contract replay. DCF rejects a changed same-code/version currency scale rather
than reinterpreting calculated minor units. Projection-bearing DCF records explicitly use v2 diagnostics;
ordinary supplied cash and actual contract replay retain their existing v1 record bytes. Even a pure hold or
zero-proceeds trajectory retains projection provenance and evidence. The exact input preimage, product joins,
cost roster, payment allocation, rounding records and complete output cash remain available for replay.

The projection is all-or-none and bounded by cut/product/payment/action/carry rosters, selected arc count,
canonical bytes and one shared exact work budget. It is a functional physical-to-value slice of BD-181/203;
their full admission gates remain open. Tests: `cargo test -p fforest-market --test physical_cash`.
Example: `cargo run -p fforest-market --example physical_cash_probe`.

### Checked cash unions and supplied episode expenses

`dcf::CashSet::merge_checked` combines checked contract replays, physical cash projections and supplied
scenario expense sets on one identical complete world, total-cash support, currency version/scale and
economic basis. It refuses raw `CashSet::supplied` parents. The union retains every original leaf's source
identity, kind, evidence, availability, scenario draw, exclusive contribution keys and canonical cash-row
digest, even when a leaf has no cash. Parent order and nested grouping yield the same immutable union.
`merge_proof()` exposes the complete canonical union, original admissions and digest. Evidence meets all
parents and rows; availability is their latest bound. DCF v3 retains this provenance and its frozen scale.
Existing supplied/contract v1 and physical projection v2 record layouts remain unchanged.

Duplicate original admissions, cumulative snapshots of the same contract, repeated realized receipt
occurrences, and overlapping declared expense contributions refuse. A union containing both projected sale
proceeds and actual contract cash also refuses, including through nesting: no cross-lane disjoint-contribution
proof exists, so the same wood cannot count first as forecast receipts and again as payment. Contract cash
may combine with explicit scenario expenses; physical projections may combine across disjoint lists.
Distinct payments or expenses with
equal amounts remain additive. Physical projections conservatively reserve their complete world/tree-list
source: repricing or rebuilding the same physical wood cannot add a second version, and disjoint time
intervals on one list are not inferred. Different source references are not authenticated or independently
proved semantically disjoint by this kernel.

`CashSet::scenario_costs` admits explicit nonpositive Operating/Carry rows in a Sim world. Every row uses the
retained draw and monetary coordinate and has its own stable economic-contribution source identity; this is
not a shared price-document reference. The driver owns complete action/interval coverage and linkage to the
physical trajectory. The aggregate declaration and every line's source/availability are retained, and evidence
is capped at Assumed. No payment, invoice, right disposal or actual receipt is fabricated. `empty_scenario`
uses the same admission for a deliberate zero-cash hold, preserving source, draw, scale and availability.
An empty parent therefore cannot erase weak evidence, admit a different terminal draw or become known early.

The merge is bounded by 1,024 immediate parents, 4,096 original admissions, 65,536 cash rows, source rosters,
16MiB canonical output and a caller-lowered admission-work budget. Errors return no partial set. No union or
expense constructor adds terminal inventory value; an operating-only DCF remains PartialValue until its
declared residual rights are separately covered. Focused regressions: `cargo test -p fforest-market --test cash_merge`.

### Supplied Sim stand terms

`stand_cash::plan_mapped` prices both live Sim projections on each stand,
then passes the exact area-weighted DCF and removal coefficients to
`regime::rows::Selection`. The annual cap sums all six products separately
at each boundary. Product floors and ceilings apply to the same unrounded
quantities. The winning ownership DCF rounds once to nominal USD cents.
An infeasible pair set has no selection. A resource refusal yields no optimum.

`HarvestLimits.required_regimes` fixes at most one offered regime per
mapped stand, by ID in either arm order. Restrict the menu before
computing the independent optimum and the minimum withdrawals used to
shift dated cash rows. Both uniform plans still describe the original
arm order. A uniform plan that omits a required regime is infeasible.

Each `HarvestLimits.separation` entry specifies a distinct unordered
stand pair and a positive minimum gap in years. Every positive removal
counts, including unpriced products and both end dates. For each arm
of the first stand, at most one of that arm and the conflicting arms
of the second stand may be chosen. Replay the selected years directly.
These two rows per pair and any required regimes stay fixed throughout
capacity, cash, fee and repricing comparisons. Empty lists preserve
the unrestricted menus. Pairs come from the caller. This calculation
does not certify spatial opening or green-up rules.

`replan_mapped` repeats that solve at updated prices. Recheck each
prior column, stand and regime against the offered choices and the exact
flows against the prior limits. Reprice the prior assignment from the
revised DCF coefficients. Its cached PV plays no part in the new price.
Both plans must agree on feasibility. Two infeasible plans have no PV
comparison. Callers supply the same projections, areas and limits.

`capacity_bands` keeps all product limits fixed, solves the largest
remaining cap and computes the ceiling of the maximum exact withdrawal
of that winner. Its assignment is optimal through that lower endpoint
because all tighter feasible sets are subsets of the first. Deterministic
tie order is independent of capacity. One node budget and one arithmetic
budget cover the entire search, up to 256 bands. Exhaustion withholds
the whole range.

`plan_funded_range` and `replan_funded_range` hold the dated funding
rows fixed as annual capacity falls. Replay each winner at the smallest
reported capacity and return the minimum opening cents including the
reserve. The detailed plan, held choice and cash describe HIGH before fees.
For a feasible LOW winner, price the largest one-time opening payment for
HIGH whose funded optimum less the fee matches or exceeds the exact LOW
PV. Subtract each fee increase from all dated cash bounds. A schedule can
change only after its last affordable cent. At that point search the
entire menu again, including choices absent from the capacity intervals.
The fee search shares the remaining node and arithmetic budgets and
refuses more than 256 price steps. Replay the winning assignment with
the fee deducted from opening cash. No financing or ledger entry follows.

`plan_funded_study` and `replan_funded_study` also accept a menu of
1–16 distinct upgrades above the annual limit. Include the original
capacity at zero fee. Price each column once per set of rates, keep
product rows fixed, replace the annual limits and tighten every dated
cash bound by the one-time opening fee. Replay each funded schedule
on its reduced opening. Rank whole-property PV less the fee in exact
cents, breaking ties by lower fee then smaller capacity. Round net PV
and the difference from the base independently, half-even. Without a
funded base the difference is absent. The base and upgrades share one
node budget per set of rates. Search exhaustion refuses the entire menu.

When repricing a menu, also hold its original winning offer fixed,
including a free base winner. Recheck the assigned columns against the
purchased capacity and product limits, then replay revised operating
payments after deducting the original fee once. Reuse the funded result
at that offer. Compute the rate effect, gain from reassigning stands
and value of choosing the offer later on exact net PV before half-even
rounding. An unfunded held choice has no reallocation gain. If no plan
works at the locked offer there is no flexibility value. A missing
original choice gives no commitment.

`harvest_regret` compares the original and revised operating terms on
the same paired projections, closing marks and physical constraints.
For each case, the benchmark is the best feasible net present value over
the base and all offers. Regret is that benchmark less the chosen net
value, in exact cents. Minimize the larger regret without weights.
Ties favor lower fee then smaller capacity. The fixed plan breaks
assignment ties in original column rank order.

Lock one purchase before observing the case. With flexible assignments
choose the best affordable columns in each case for that purchase.
With fixed assignments require common column IDs, checking both sets of
dated withdrawals. Each stand contributes the nonnegative difference
from its best eligible value in each case. Adding these differences to
the benchmark minus the independent after-fee value gives regret.
The maximum of the two partial sums including those offsets bounds the
eventual worst loss from below. Do not use the independent shortcut
for conflicting preferences. Replay the reported choices in each case.

The two benchmark searches, all offers and all common assignment
searches share one node limit. Refuse exhaustion. An infeasible case
has no benchmark. A purchase may allow only flexible assignments or
none at all. Report a difference in worst regret only when both
policies exist. This Sim sensitivity supplies no scenario probabilities
or strategic planning certificate.

`price_for_pv` varies one quoted removal product in whole cents per
CCF, from zero through the supplied ceiling, after validating the
original comparison. Closing marks are fixed. Compare the exact
property value less the upfront capacity fee against a whole-cent
target or strictly against the best assignment with zero removal of
that product on every date. Preserve other product rows, required
regimes, separation, and any dated funding checks. A positive product
floor can rule out retention. Without a feasible retention alternative
there is no comparative threshold.

Increasing a quote cannot reduce a fixed schedule's proceeds or the
balance available before later costs. A qualifying plan therefore stays
available at every higher quote, although a different offer or schedule
can win. Use at most 66 price trials and one additional retention solve.
All base and upgrade searches for one threshold share a node budget.
Refuse exhaustion. Report the adjacent miss unless zero qualifies,
or the ceiling if even that falls short. The optional settlement
comparison revises operating assumptions before the same search.

`offer_opening_bands` sweeps pre-purchase cash. A selected offer and
assignment remain optimal down to the fee plus the minimum opening on
their post-fee replay. Below that threshold, recompute all choices,
including the free base. Keep at most 256 bands, sharing one node
budget across all limits and balances for that sweep. Exhaustion is
an error. A proved infeasible interval carries no choice.

`stand_cash::value_opening` marks one simulated opening at supplied
nominal USD cents per CCF. The caller verifies the common cut and complete,
disjoint ownership before passing mapped stands in ID order. The single
stand basis is per acre. The ownership basis uses exact GIS cm², the
registered acre ratio and the exact binary64 ft³/ac for each stand.
Sum each product over the support before rounding half-even to cents.
All positive volumes need a quote, including an explicit zero for an
unpriced use. Invalid area, duplicate IDs or prices, invalid quantities
and overflow refuse the whole result. This mark excludes expenses, tax,
financing, land and future activity. It creates no dated payment.

`stand_cash::value_posterior` uses the same opening settlement on each
positive-weight list in a Sim `PosteriorInventory`. The caller supplies the
verified inventory from `posterior_inventory`. Its 64 ordered draws each
receive equal mass. Within each draw, use the eight post-resampling weights
as binary fractions. Reject weights outside [0, 1] or a sum differing from
one by more than eight binary64 epsilons. The first largest weight absorbs
the rounding residual so no draw gains mass and no zero weight becomes
positive. Compute the discrete inverse CDF of the whole-list cents per
acre at 5%, 50% and 95%. Round the weighted mean of those settled totals
half-even to cents. Marginal product bands never enter this calculation.

`stand_cash::value_stand_pair` consumes two distinct compiled prescriptions on one
Sim opening and realization. Callers authenticate stored columns before constructing
`StandPath`. Each annual boundary's six cubic removals must agree with its witness.
Group fragments by product and date before applying the supplied cents per hundred
cubic feet and rounding half-even. Charge each thinning, planted dose and obligation
at its event date. A single terminal carry marker covers the whole horizon. Included
carry settles on each anniversary, starting one year after opening.

Each residual mark belongs to its column. The resulting assumed cash and explicit
continuation use the dated DCF engine, nominal pre-tax unlevered USD per acre and
annual 30/360 discounting. A missing quote, unknown activity or incomplete pair
refuses the comparison. No price is inferred from inventory, delivery or custody.

`stand_cash::CashReserve` reuses that exact sequence of payments with the
same checked FA USD scale, version and money basis. The opening reserve
is nonnegative. For each settlement date debit all costs before crediting
receipts. Also compute the requirement at date close with netting. Keep
negative balances visible without assuming borrowing. An empty schedule
requires zero. A posterior summary weights maximum funding gaps over all
positive-mass pairs, including zero for covered paths. Test for any gap
before rounding its probability to ppm.

`stand_cash::compare_posterior` takes two fresh cubic projections compiled
under common growth assumptions by the caller. They must agree on Sim world,
cut, opening projection, belief, landbase, horizon, ordered roster and all
conditional weights. Check the column and terminal list identities. Apply
the same mass rule as `value_posterior`. On each positive pair, mark the
terminal slabs at the supplied closing quotes and settle dated activities
at the separate removal quotes and costs. Compute A minus B on the two
settled total present values before taking the mean or any percentile.
Encode the signed 128-bit cent amounts as decimal strings, including the
summary statistics. The existing opening inventory mark keeps numeric cents.
Report A wins, ties and B wins independently rounded half-even to the
nearest part per million. A refusal withholds the entire comparison.

`VolumeCheck::compare` also prices one immediate binary observation of
whether opening stock of a named product reaches a positive whole ft³/ac
threshold. Both first opening balances must agree. The supplied sensitivity
and specificity in parts per million apply within each threshold class.
Choose the lower expected opportunity loss before and after observing
the signal. The smaller prior loss is the ceiling from knowing the full
path. Gross value is that ceiling less the expected remaining loss.
Subtract the nominal fee once. Choices and net sign use unrounded mass.
An impossible outcome has no conditional mean and is marked unreachable.
This finite Sim calculation assumes no delay or feedback on growth or
prices. It makes no calibration or acquisition claim.

`stand_cash::compare_mapped` requires complete disjoint support verified
by the caller. Each `MappedPair` uses the same ordered pair of regimes,
world, cut, realization, horizon, terminal date and price assumptions.
Stand IDs must increase strictly and every column ID must be unique
across both arms and all stands. Quote order and terminal mark order
are immaterial. For each arm, multiply each stand's
exact discounted USD/ac by its GIS area, sum and convert with the
registered acre ratio. Round the resulting cents half-even once.
The caller subtracts the two rounded totals. An interval-only DCF
refuses the calculation. This adds separate projections and assumes
no shared harvest limits or price response.

`stand_price_bands`, `StockMarks::quote_bands` and `mapped_price_bands`
validate the supplied comparison before replacing a price. A trial can
change one removal quote, one closing quote or both quotes for the
same product. `MappedQuote::Shared` requires both entries and sets
them to the same cents per CCF for the trial. The supplied prices may
differ. Settle each removal at its own date and mark only the remaining
stock at the horizon. Keep other prices, fixed costs and volumes unchanged.

The mapped calculation returns the original comparison alongside the
bands and rounds each arm over the entire property at each trial. The
stand calculation compares rounded cents per acre. Both skip intermediate
prices only for disjoint bounds or two flat arms. Return inclusive bands
of constant ordering or refusal 242 if more than 256 trial prices are
needed. Never return a partial range.

`StockMarks::new` accepts two distinct column IDs and their last verified closing
vectors in ft³/ac. One supplied schedule of nonnegative cents per 100 ft³ applies
to both. Price the exact binary64 volumes and round half-even once per product
per column. An explicit zero price is valid. A missing positive-volume quote,
repeated quote or unrepresentable mark fails. Add the common non-timber
residual exactly once. `StockMarks::value_pair` requires the resolved marks
in the terms and binds the schedule and balances to the DCF scenario.
Standing wood affects only the continuation. It creates no operating payments.

### Terminal-rights handoff reconciliation

`value::reconcile` (`reconcile_terminal_handoff`, `solve_whole_ownership_successor`,
`classify_terminal_advantage`, `LiabilityLedger`, `TerminalBounds`, `RobustVerdict`)
combines `require_carry_stated` (`FFOREST-REF-147`), `value::dcf::discounted_cash_flow`
(`FFOREST-REF-185` on overlapping disposal/terminal rights, `FFOREST-REF-190` on partial
coverage asserted as total), discounted liability ledgers, exact whole-ownership feasible
joint successors under shared mill-slot capacity (forbidding using an independent optimum
twice against one shared slot), and strict `C + L > 0` / `C + U < 0` dominance that
preserves exact zero ties, straddling intervals, and unknown endpoints.

### FS-3 company tier and capital feedback (`ff-wp-16-tcb.1`..`.8`, `.15`)

`value::company` provides pure K4 integer-cent and exact-rational company-tier capital
accounting without any external accounting-crate dependency (`INV-ACCT-1` / `GATE-FA-02`):
spendable opening cash binding (`project_spendable_opening_cash`, refusing missing or
non-balance certificates `501`/`.ref501` and stale heads `214`), exact-once obligation
deduction across overlapping plan/reservation/attempt/invoice views (`deduct_obligations_once`),
certified monthly-close CashBridge reconciliation (`reconcile_monthly_close`), lender-date
debt service and covenant testing (`evaluate_lender_calendar`, refusing missing tranches
`191`/`.ref191`), timed capital-alternative comparison (`compare_capital_alternatives`),
exact Rockafellar-Uryasev static CVaR (`exact_static_cvar`), joint shock headroom and
resample stability (`evaluate_joint_shock_headroom`, `classify_resample_stability`),
exact-tie `CapitalProgram` vs `DecisionCard` choice-identity reconciliation
(`reconcile_choice_identity`), controlled REIT NAV conservation and restartable P-8 close
snapshots (`evaluate_reit_period`, `CompanyCloseSnapshot`), and shared-buyer-limit receipt
reconciliation (`reconcile_buyer_receipt`, refusing cross-company offsetting `308`).

### FS-3 window coverage, collection choice, impact queue, brief, VOI & review (`ff-wp-16-tcb.9`..`.14`, `.16`)

`value::company_review` extends the pure K4 FS-3 kernel with zero external accounting-crate
dependencies (`INV-ACCT-1` / `GATE-FA-02`): independent-roster feed-window coverage across
multi-subject feeds (`reconcile_feed_window`, detecting joined omissions, same-amount
substitutions, shifted recorded prefixes, zero-net gross sides, Unknown slots, and
unavailable native manifest operations with zero retries), exact-cent collection vs reroute
vs wait boundaries (`evaluate_collection_choice`, never counting disputed/proposed or late
receipts as current cash), clearance-partitioned impact queue grouping (`build_impact_queue`),
4,096-byte UTF-8-bounded funding briefs preserving blocked status and `305` escalation
proposals without submitting (`project_funding_brief`, `refuse_delegation_305`), VOI request
ranking against act-now/wait baselines and `108` post-cut refusals (`rank_evidence_requests`),
default-off selective sparse replay with cold-rebuild validation (`run_sparse_replay`,
`evaluate_sparse_replay_screen`), and full-denominator paired review effort evaluation
withholding benefit claims on scripted-only runs (`evaluate_paired_review`).

### DecisionCard (`FMT-DECCARD-1`) and §26.4/§26.8 selection rules (`value::cards`, BD-220)

`value::cards` defines `DecisionCard` (`FMT-DECCARD-1`), `CardTier::{QuoteHorizon, Strategic}`,
`PricingMode::{FixedPrice, QuoteBook}`, `Alternative`, `Headline`, `TailField` (bound to S0
`RiskPreference`), `DominanceFlag`, `NextExperiment` (referencing `fforest_growth::inventory::voi::VoiEstimate`),
and strict P-8 canonical JSON encode/decode with self-digest validation. Enforces required
charter fields (`evidence_class`, `next_experiment`), exact EV-under-CVaR headline selection
and leave-one-out stability (`G-DEC-SLATE`), Pathwise/FSD/weighted-SSD dominance, exact
`VaR95`/`CVaR95` tails with `Indeterminate` ranking strictly above every ceiling (`INV-DEC-3`),
4,096-byte blockers-first summaries, `ObjectiveUnit` checks (`105`/`117`), `QuoteBook`
admission (`162`/`.ref162`), stale parents (`192`/`.ref192`), mandate estimator requirement
(`193`/`.ref193`), frozen slate (`194`/`.ref194`), required alternatives (`195`/`.ref195`),
lookahead `108` (never retired `196`), and `whatif` confirmation denial (`615`/`.ref615`) with
zero authority-bearing fields (`INV-DEC-4`).

## Public types and formats

RotationCash, RotationSchedule and Carry hold the schedule. CashBasis binds SupportRef and an optional checked
CashDenominator; None means total. CashDenominator retains a positive ExactValue with its full admitted UnitRow,
quantity magnitude and bases, plus a validated matching MeasurandId. Its private fields prevent later mutation.
Thus one acre, one hectare and 1000 board feet remain distinct; any conversion is explicit.

ValuationEvidence names cash/rate EvidenceRefs and declared classes, covering rotation/carry assumptions.
LevValue, ExactCashValue and TerminalCash have private fields and expose exact fractions with read-only context.
ExactCashValue::round calls S0 Money::from_fraction and returns MoneyRoundingRecord retaining the exact input.
The exported Money retains its currency/economic basis but not CashBasis. A per-denominator amount remains a
cash density; a caller must retain its support/denominator and explicitly convert or aggregate it before any
admission as total postable cash. Monetary export alone does not authorize a ledger posting.

Diagnostic P-8 bytes include all sorted raw cash rows, rate, scale, full MoneyBasis, support/denominator,
provenance, exact intermediate/result fractions and work usage. Existing valuation hashes are numerical identities,
not registered Claim or ValueOpinion credentials. The explicit supplied contract-extension proof described above
uses its registered format family. There is no context-free decoder admitting an external result as a valuation.

compare_rotations returns all exact optimal indices. terminal_cash_to_match gives signed additional terminal
cash on every candidate rotation: (target LEV - candidate LEV) * ((1+r)^T - 1).
Omit candidate harvest proceeds to get their full break-even amount; otherwise this is an increment.
Negative results mean terminal cash can be reduced while matching the target.

StandingRotation compiles a schedule already admitted by land_expectation_value. Ages are post-action:
zero is a planted stand whose opening establishment cash has settled. At harvest the final payment, next
establishment and annual carry settle once. The table works backward from the planted value and checks its
opening mark against the independently computed recurring LEV. next_year_cash exposes each annual payment.
project discounts the requested horizon's net cash and one closing-age mark, reconciling their sum exactly
with the opening-age value. The output retains the source input digest, evidence and cash basis. This
deterministic continuation assumes the same schedule and prices for future rotations.

TimingBasis binds the world condition, physical price denominator, cash support/denominator, explicit carry,
rate and evidence. BareContinuation accepts either a declared Money amount or the exact LevValue; the latter
must share support, currency, rate and carry, and retains its complete source record. TimingPriceState and
PriceTransition describe the finite price law; TimingYear supplies consecutive annual harvest quantities.
TimingCell exposes exact cut, wait and optimal values with Cut/Hold/Either/ForcedCut. FixedAgeChoice compares
the adaptive policy with every fixed cutting age on the identical law and cash assumptions, retaining all ties
and the exact incremental timing value. Sparse backward induction and forward expected-price propagation cost
O(years * (states + transitions)), with no path enumeration in production.

Timing records retain canonical sorted inputs and exact result fractions, plus the NotCalibrated marker.
TimingThreshold retains the originating world condition, cash support/denominator, physical price denominator
and monetary basis even when cloned out of its result. The finite law's price-level martingale property is
checked by exact conditional expectations in every state. It is not a BD-198 NearRandomWalk credential:
fixed continuation can produce option value even when prices are martingales. The homogeneous no-fixed-cost
control and a positive fixed-continuation control exercise both cases.

## Invariants and guards

Every money row, including zero cash/carry, is checked for currency/version and complete economic basis.
No real/nominal, tax or financing rebasing is inferred. Comparison requires the same accounting scale, support,
denominator and full RateClaim. A changed unit scale refuses when an existing value is rounded.

The Derived ceiling meets declared cash/rate evidence through NL-2. RateSource::Assumed caps the result at
Assumed; Assertion remains Assertion. Exact arithmetic cannot strengthen source evidence.

Calls accept at most 65,536 cash/comparison rows and at most S0 DEFAULT_WORK_LIMIT. S0 limb limits also apply.
Failures return no partial money or floating result. Canonical input sorting retains duplicates. Same-date cash
sums before scaling/rounding, so intermediate cancellation cannot overflow i128 stored money.

Timing admits all state prices, quantity definitions and transition rows before solving, including unreachable
states. Sparse probabilities are strictly positive and every row sums exactly to one; missing arcs mean zero,
never an inferred self-loop. Duplicate/unknown states and arcs refuse. Prices and supplied yields are nonnegative;
binary-origin quantities need explicit recorded quantization first. No hidden unit or method conversion occurs.
Finite timing supports annual rates strictly greater than -100%, at most 128 states and 128 consecutive ages,
16,384 transition arcs, one shared S0 WorkBudget, and 16 MiB canonical records. Negative values remain negative;
the solver never inserts a free abandonment payoff. Exact ties remain explicit before display rounding.

## Refusals

102 support/denominator mismatch; 107 missing/unknown monetary context or measurand/denominator mismatch;
110 zero rotation, out-of-rotation cash, negative carry or nonpositive denominator; 111 final money-width overflow;
115 incompatible versions/scales/economic bases; 116 FX required; 117 rate/cash or cross-result rate mismatch;
121 rounding policy error; 210 nonpositive rate or continuous compounding; 218 malformed canonical input/method;
242 work, row or limb exhaustion. All use completed S0 constructors. Carry omission is unrepresentable here;
the future command missing-argument handler owns 147.
Contract extensions also preserve shared replay refusals: 108 for backwards report dates or newly introduced
receipts at/before the inherited cutoff, and 214 for rewritten original terms, registry declarations or event history.

## No claims

No physical yield, thinning response, appraisal, external FA admission, spatial resolution or authenticated source
evidence is provided. The annual-period identity does not schedule civil dates. No ContinuationSpec, arbitrary
terminal-value credential, confirmation-policy admission, ledger posting or registered verb is provided by the recurring-rotation slice. KA-1b's undebited-thin fixture cannot serve as a physical RegimeColumn.
BD-202/203, GATE-VAL-01 and milestone completion remain open.

The timing result is exact only on the supplied finite, fully observed state law. It is not the planned 64-bin
continuous-price enclosure, a lognormal/OU process, a SellFee/ConvertHbu schedule, a fitted biological or market
model, a registered ReservationSchedule, or permission to harvest. BD-209 remains open; continuous transition
mass/envelope certification and formal admission are separate work. Caller evidence does not authenticate the
state's observability, prices, yields or terminal assumption.

## Stack, lifts and analogues

Uses fforest-core money/units/canonical primitives and fforest-claim evidence meets. No sibling valuation code is
copied. Analogue A-04 in registries/lifts.toml remains a future risk-lane pattern, not implemented CVaR.
The independent Python Fraction oracle discounts every leg and each annual carry payment, then applies the
geometric-series denominator; it reads no Rust output.

## Verbs and gates

cargo test -p fforest-market covers all rotations 16 through 40 for KA-1a/KA-1b with/without carry against 100
committed exact answers, T*=28, flips, ties, scaling, permutations, carry invariance, duplicates, wide cancellation,
evidence and refusals. cargo run -p fforest-market --example lev_probe prints explicit assumptions, optimal
rotations, four plan values, a terminal threshold and a canonical diagnostic record.
The example is not an M1 registered verb. GATE-VAL-01 still needs growth, DCF/continuation and admission evidence.

`cargo test -p fforest-market --test timing` covers all §20.3 one-step rational answers and the $20.91 threshold,
carry-shift invariance, exact LEV continuation, complete policy enumeration and price paths across 24 small worlds,
matched fixed-age comparisons, positive and zero martingale option-value controls, canonical replay and admission
failures. `cargo run -p fforest-market --example timing_probe` exercises the plan's $18/$25 cut/hold decisions and a
three-age conditional policy worth $17.50/ac versus $15/ac for its strongest fixed-age alternative.

`cargo test -p fforest-market --test contract_cash_extension` covers actual future installments, exact-boundary
receipt exclusion, genuinely late settlement, retained history and money definitions, empty/evidence provenance,
conditional DCF records, nested checked unions, conservative contract exclusivity and admission budgets.

Validation status: timing tests and the example have been added but were not executed in the authoring session
because the execution environment repeatedly disconnected. No passing timing run or portability gate is claimed.

## Split or retirement

At M2 this boundary becomes fforest-value (K4); move this contract with it.
