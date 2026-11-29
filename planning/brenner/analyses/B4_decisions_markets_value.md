# B4 · Decisions, markets and value

| Field | Record |
|---|---|
| Pass | B4 · Decisions, markets and value |
| Pane | cod_1 · RS-20261127-how-should-frankenforestry-be · ntm-inbox |
| Pivotal question | PQ-4 · Couple forest decisions, procurement, mill economics, spatial markets and capital with verifiable limits |
| Inputs read | Question of Record, MOR_CASE Parts A–C, relevant R1–R6 sections, owner economics brief and worked report, pinned sibling sources, public primary sources cited below |
| Commits checked | mining `ac1f7c06462fcb8f42a242eb75b0b19046eca8ef`, FrankenSim `3da30373ccca46e61f429aea37232205633ac469`, FrankenSciPy `f2545c6b0f0e100da62b2be7bde24692b0aa524e`, FrankenNetworkX `16d42659c99c5dca6112ca64de8dd6a3c0365a6f`, FrankenAccounting `b91345bc593669140b3b748cac98781b3ece8c92` |
| Beads filed | H-B4-A `bb-p3y`, B `bb-jw3`, C `bb-buy`, D `bb-tv4`, E `bb-hja` |
| Legend | **FACT** verified source or probe result scoped to stated inputs. **DESIGN** proposed implementation. **HYPOTHESIS** testable proposition. **TARGET** proposed threshold. **OPEN** unresolved with default. **[U]** literature or data claim without local verification. |

## 0 Verdict

**Survive (amended) H-B4-E.** A decision card compares feasible contingent policies against time-stamped bids,
fallback rights and reserved bottleneck capacity. Start with a finite slate, checked routing and a stand-policy
baseline. Use the decomposed optimizer from H-B4-D to generate candidates and bounds. A solver gap is
conditional on the encoded problem. Give forecast error and the effect of missing markets their own fields.

Do the first 30-year FS-1 economics run with synthetic gates and costs, and score public stumpage-index
forecasts at their published support separately. In the fixture, a delivery option adds $4.287m PV with normal
outlets and loses $0.922m when stressed conditions last all 30 modeled years. With the alternate outlet
removed, 142,000 green short tons in year 1 have no route and the committed schedule is infeasible. An
unconditional spot margin misses both outcomes.

Use FrankenSciPy LP/MILP for small working models subject to parity and certificate gates. Its current source
has both solvers, with a dense LP interface. Keep sparse model data and independent feasibility checking in
forestry. For large instances, keep a checked incumbent with a verified LP bound where available. Reserve
FrankenSim for bounded physics studies such as kiln envelopes.

## 1 The paradox in B4 terms

**FACT.** Stem growth can lift product value without a matching increase in green mass. Conversely a pulp
outlet loss can remove a thinning market and a sawmill residue outlet at the same time. Harvest feasibility
also depends on roads, crew and truck shifts, and mills have changing feed and processing bottlenecks. Regional
averages cannot fill those fields. E205–E216, E221, E229–E231, E237–E240.

- **◊ Paradox-Hunt.** Maximizing per-stand LEV, per-stem netback, or per-mill output can lower portfolio value.
  The earliest commitment can consume the capacity needed for a more valuable sale, leave a regeneration bill,
  or foreclose a terminal option.
- **⊘ Level-Split.** Stand transitions evolve by age and physical date. Crews, logs and gates have daily or
  seasonal windows. The market observes product and basin aggregates. Capital clears by entity, rights and cash
  date. Reconcile these levels with reservations, state transitions and cash postings.
- **𝓛 Recode.** A mill opportunity is an executable tuple of product spec, delivered bid, place, valid window,
  quantity entitlement, risk allocation and acceptance rule. A regional price report has a different type and
  observation operator.
- **⊞ Scale-Check.** Separate a conditional economic model, a checked operating plan, retrospective fit, and
  observed decision outcomes. A fully specified synthetic scenario can support a reproducible dollar
  comparison. Real decision inputs that are missing keep the realizable price or action eligibility
  Indeterminate.
- **⌂ Materialize.** The B4 probe fixes quantities, contract rules and shocks before calculation. It includes
  an infeasible schedule, fractional relaxations, a non-identified market response and a reversal of the option
  premium.
- **† Theory-Kill.** A static block transfer and a calibrated-from-index integrated market both fail necessary
  properties below.

## 2 Hypotheses

| Ref | Claim and mechanism | Sharp falsifier | Expected evidence and cheapest discriminating test |
|---|---|---|---|
| H-B4-A · baseline | Stand-wise Faustmann and fixed stumpage suffice. Pick the best stand regime and execute in financial priority order. | Two individually preferred plans overbook a destination or fail green-up, or an omitted shared constraint reverses the choice. | Uncoupled replay only works with slack resources. Enumerate three stands and remove the low-grade outlet. |
| H-B4-B | Rename Pushback blocks as stands. Reuse the static precedence and fixed payoff design with a PlanCertificate. | An identical land unit must be harvested twice, with regeneration and treatment changing what can be sold. | Compare the mining contract with 30 years of 28-year cohorts. Try to encode competing regimes without duplicating land or losing state. |
| H-B4-C | Joint multistage twin and endogenous market from day one. Optimize rotations, haul, mills and clearing with a basin-wide objective. | The same observable price and quantity fit two markets that respond differently to the same demand shock, while the required private rows are missing. | Construct two clearing laws through one observation and inspect exact support of TTPT and TPO. |
| H-B4-D | Stage regime generation, harvest and dispatch, with baseline price-based routing and bottleneck feedback. | A plan selected on nominal margins loses feasibility or ranks below a contingent policy when outlet and haul states change together. | Enumerate commitments, then close the primary pulp outlet and reduce owner haul headroom together. |
| H-B4-E · `origin: third_alternative` | Treat the problem as choosing an executable policy with reservation and fallbacks. Compare whole commitments by regret under common stress scenarios. | The interface consistently screens out enough feasible value to miss the thresholds in B4-RECOURSE, or accepts one committed plan with an unbacked fallback. | Enumerate four commitments across two states, compare to integrated exact solutions, then shadow quote and capacity replay. |

## 3 Tests, refuter-first

### 3.1 A and B · isolate one shared rule and one renewable state

**FACT (probe).** Three mutually adjacent one-period blocks are worth 100 each. Pairwise constraints permit
x=(½,½,½) in the LP. Adding them proves the LP maximum is 150. Of 8 binary candidates the best feasible value
is 100. The triangle clique row closes this relaxation. In a two-period green-up fixture, either stand's
harvest blocks the neighbor in both periods. Exact binary enumeration gives 105, while the pairwise LP gives
172.5. This rejects independent ranking as a scheduler, and shows why a bound must survive an independent
spatial check.

```text
python3 -I deliverables/scripts/B4_economics_probe.py --scipy-oracle
scipy=1.18.1 fixture=triangle lp=150.0 mip=100.0 enum=100
scipy=1.18.1 fixture=triangle_with_clique lp=100.0 mip=100.0 enum=100
scipy=1.18.1 fixture=two_period_greenup lp=172.5 mip=105.0 enum=105
```

**FACT (source and probe).** Mining's PCPSP contract schedules the start of whole blocks on a precedence graph
and then does fractional destination polishing. Stochastic scheduling is outside the cited CLI mode. The
30-year forestry fixture produces 1,070 final-cut events on 1,000 distinct land blocks, so 70 blocks have a
second final cut. Cloning a mining block into separate events requires explicit same-land identity, contingent
start ages, regenerated yield and history-dependent eligibility. That is a new forestry transition law.
Harvest-only precedence also cannot express interperiod green-up and maximum contiguous opening together.
`franken_mining/crates/fmine-optimize/CONTRACT.md:21,64,736–737`, mining plan §15.2, E011, E043, E211–E212.

### 3.2 C · try to identify a wood basket from the public series

**FACT (analytical counterexample).** With arbitrary units, D(q)=40−0.2q, S₁(q)=10+0.1q and S₂(q)=19+0.01q both
clear at (100,20). Shift demand down by 4. They clear at (86.667,18.667) and (80.952,19.810), respectively.
Even observing the clearing quantity in addition to the price would leave this pair observationally equivalent
before the shock. This construction refutes that identification argument. Richer time series with exogenous
variation and held-out closures could distinguish candidate models.

**FACT (source).** TTPT reports cooperator transactions weighted by volume sold in East Texas. No executable
offer, tract transaction panel, or delivered series was established from that report index. The case corrects
R6's stronger claim about TTPT delivered prices. TPO combines roundwood receipts by product and origin with
aggregate reporting, with proprietary mill rows outside the free lane. Facility registers and filings can place
or corroborate plants, but effective dates, downtime, operating quotas and private competitors' bid ladders
require separate evidence. E250, E261–E263, E274, E276–E281, E289.
[Texas A&M Forest Service Timber Price Trends](https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/),
[USFS TPO study methods](https://www.fs.usda.gov/nrs/pubs/jrnl/2022/nrs_2022_westfall_001.pdf).

**[U] external literature check.** Published partial equilibrium exists at subregional support. The authors
describe pySRTS as using an aggregate demand signal and basin supply curves. Its presence does not establish
mill-specific marginal willingness to pay, rationing or equipment availability. A primary study of Southern
Appalachians hardwoods makes transport and harvest deductions explicit, with species and site heterogeneity.
Transfer of its estimated relationships to a Gulf South loblolly basket is OPEN.
[pySRTS paper](https://www.forest-journal.com/index.php/JFBR/pysrts-sub-regional-timber-supply-models),
[USFS spatial market study](https://www.srs.fs.usda.gov/econ/pubs/misc/jpp005.pdf).

### 3.3 D and E · consider the failure state first

**FACT (probe).** Four candidate commitments yield (normal, disrupted) outcomes in fixture dollars. Idle=(0,0),
spot=(90,infeasible), reserve=(70,45), and all-weather=(55,52). Spot leads at nominal margins. The benchmark
over jointly feasible commitments gives reference values (70,52), so maximum regret is 70, 7 and 15 for idle,
reserve and all-weather. The separate statewise attainable oracle can use spot in the normal state and gives
(90,52), putting reserve at regret (20,7). The latter is a diagnostic benchmark with perfect state knowledge.
It does not add state knowledge to the policy or enter the solver gap.

**FACT (probe).** On six net-value cut arcs on one stem, the highest immediate log netback gives 23 in total.
Dynamic programming with identical arcs returns 29. Across stems, the independent maximizers can overbook the
same quota. The synthetic FS-1 policy routes the full pulp flow to a priced alternate in the disrupted state.
Removing the alternate triggers a 142,000-green-ton shortfall independent of which party pays for hauling.
E213–E216, E229–E230. **[U]** The published loblolly DP study establishes a method and reports stand- and
market-specific outcomes. Production grade recovery on a given tract remains open.
[USFS loblolly bucking study](https://research.fs.usda.gov/treesearch/67827).

### 3.4 Solver inventory and acquisition decision

| Carrier | Verified source and boundary | B4 disposition |
|---|---|---|
| FrankenSciPy `fsci-opt` | `src/linprog.rs:1–43,195–216` implements bounded primal revised simplex and IPM with a dense interface, no presolve, bundled Rust routines behind HiGHS-shaped names. `src/lib.rs:1394–1450,1529–1580,1671–1686` exposes MILP with branch-and-bound over LP, node/gap reporting and dense row inputs. Conformance test source `crates/fsci-conformance/tests/diff_opt_milp.rs:396–451` invokes SciPy as oracle. | First small LP/MIP backend, exact-pin and qualify under B1. Independently check integer feasibility, bound validity and objective scale. R5's request for a HiGHS-class solver is a scale/qualification gap. LP/MIP API existence is verified. |
| FrankenNetworkX `fnx-algorithms` | `src/lib.rs:168–175`, `src/network_simplex_int.rs:786–813` expose integer network simplex independently of PyO3. E117 scopes the suite rather than any one method. | Candidate for homogeneous min-cost dispatch with integer flow and separable capacities. Shared resource-time rows, multiple grades with coupled quotas and discrete trucks spill into LP/MIP or checked enumeration. |
| Mining `fmine-lp` / `fmine-optimize` | `fmine-lp/src/pdlp.rs:297–306` exposes PDLP. `fmine-lp/CONTRACT.md:74–88,265–283` documents bound certification and known gaps. `fmine-optimize/CONTRACT.md:528,736–737` scopes checked mining schedules and heuristic whole-block starts. | Evaluate reusable sparse LP/bound checking via a pinned oracle or owner-approved extraction. Transfer proof shape and fixed-point check. Keep the mining schedule and geology model out of forestry runtime. |
| FrankenSim `fs-opt`, `fs-dfo`, `fs-bo`, `fs-robust`, `fs-voi` | `fs-opt/CONTRACT.md:3–19,67–81` describes typed optimization IR and routing; DFO contract :3–19 describes derivative-free families; BO contract :3–13 describes GP search. E136 E143–E148 E175 qualify maturity and substrate. | Use ideas and small oracle studies for bounded continuous/calibration tasks, e.g. dry time tradeoffs. Use `fsci-opt` for candidate discrete solutions and qualify bounds independently. |
| Forestry-local | The regime compiler, temporal/spatial rules, bucking DP, quotas, reservation book, limits, cash/continuation logic and exact checker express forestry-specific laws. | Build these and a small enumerator first. Ask for sparse LP/MIP and independently replayable bounds upstream after the scale gate. Approved SciPy/HiGHS oracle remains outside the runtime dependency graph. |

**FACT (execution boundary).** The Python standard-library fixture and optional installed SciPy oracle ran. The
3/3 external oracle comparisons cover small formulations only. All Rust capability claims above derive from
text. The case registry count was reproduced as 10 L1, 17 L2. E008, E034–E035, E115, E136, E145–E148.

## 4 Self-attack

H-B4-E can turn strategic planning into selecting among quotes with short expiry. Long-run planting, road or
mill investments can create their own future capacity and have value even without today's quote. Tight
reservation envelopes could also drive agents toward incumbent mills and discard lower-cost contingencies.
Coarse product windows can hide competing arrivals inside a month. A deterministic stress slate can suppress
valuable options if it treats every imaginable joint shock as executable at once.

- Test on observed histories with dated bids, permit and road windows, cancellations and time to arrange
  alternates. Admit an explicit build/qualify action that creates capacity after lead time, expense and
  required checks. Simulate multi-year market states as hypotheses and keep their outputs conditional.
- Use the same realized releases for the heuristic, candidate policy and exact benchmark. Keep failed
  dispatches and policy refusals in the denominator. Compare hard infeasibility on the compulsory constraint
  set. Use expected loss and CVaR only for a registered, supported joint law. Show max regret and
  scenario-specific flips without probabilities.
- Abandon the envelope as normal ranking if it loses more than 5% of available upgrade value in four or more of
  48 frozen small instances, or if shadow replay finds even one unsupported commitment incorrectly marked
  executable. Keep the exact checker. Switch the failing slice to a tighter joint optimizer or advisory-only
  according to §6.8.
- **OPEN.** Does option capacity purchased before a shock stay usable through shared outages? Require jointly
  exercisable fallback edges. If evidence is missing, block the commitment or present conditional alternatives
  without a booking claim. E216, E229–E231, E245.

## 5 Verdicts and bead updates

The workspace bead descriptions record the tested outcomes and updated confidence. Issue status remains open
for the research record.

| Bead | Verdict | Confidence | Role in recommended design |
|---|---|---|---|
| H-B4-A · `bb-p3y` | KILL | high | Keep the independent LEV policy as a benchmark and use it where separability has been checked. |
| H-B4-B · `bb-jw3` | KILL | high | Keep the certificate and reconciliation patterns. Forestry owns renewable state and its scheduling rules. |
| H-B4-C · `bb-buy` | KILL | medium | A future stress oracle can revisit endogenous response when price, capacity, trade and closure evidence pass held-out checks. |
| H-B4-D · `bb-tv4` | DOWNGRADE | high | Keep decomposition, solver bounds and operations check. Replace static nominal selection with scenario-conditioned recourse. |
| H-B4-E · `bb-hja` | SURVIVE (amended) | medium | Select contingent policies within their evidence domain, and track the value excluded by the interface. |

## 6 Recommended design

### 6.1 Boundaries and common objects

**DESIGN.** Begin with six modules in the first economic implementation boundary. Promote a module to a crate
when it needs an independent dependency/release or authority boundary. B1 chooses the prefix and dependency
pins.

| Module | Owns | Receives or emits |
|---|---|---|
| `regime` | Management action legality, rotation sequences and treatment history | B2 `StandBeliefRef` → `RegimeColumn`, production envelope, successor-state refs |
| `schedule` | Land action assignment, rights and temporal/spatial constraints | `ScheduleProblem` → checked candidate, `PlanCertificate` |
| `woodflow` | Stem merchandising, procurement, lot, haul and capacity custody | `StemProfileRef`, `OutletOffer`, `SupplyContract` → `BuckingPattern`, `DispatchReservation`, `DispatchReceipt` |
| `mill` | Stage capacities, yields and inventory/reconciliation | `MillProcessCard`, `Lot` → finished grades, residue, loss, water, gate and processing cash basis |
| `market` | Price observations, valid offers, conditional demand/supply | `MarketObservation`, `QuoteBook`, `MarketCondition`, forecast targets |
| `value` | Values by use, rights, entity and scenario | `CashflowLine`, `ContinuationSpec`, `CapitalProject`, `DecisionCard` |

- `RegimeColumn` references the land unit, B2 opening state/distribution, ordered treatment actions and
  successor trigger, forecast by product and season, preservation/reforestation obligations, cash lines,
  terminal state, growth/price model refs and validity. Actions include site prep, planting density/genetics,
  herbicide, fertilization, thin type/intensity/window, defer, final harvest, regenerate and retain. Responses
  outside source validity are assumptions or Indeterminate, depending on use.
- `OutletOffer` stores buyer, product, spec revision, price basis, quantity curve or slot bound, availability
  and expiry times, contract/road/right prerequisites, substitution rule, payment and rejection terms.
  `MarketObservation` stores region definition, product, price basis, weighting, vintage, access and purpose.
  Type-level conversion from the latter into a firm bid is unavailable.
- A `DispatchReservation` books residual capacity against distinct resource, owner, date, route, mill and
  scenario/option keys. A single physical crew, gate, quota or shift has one capacity ledger across aliases. A
  policy may book multiple contingent rights with exclusivity guards and upfront option cash. Commit atomically
  against snapshot version. Retry by idempotent reservation key. Release and settlement are typed events.
- `Lot` uses stable lineage from stand/tree cohort → severed stem → cut pattern → scale event → accepted or
  rejected destination → process outputs. Include carrier, species, product, defect/grade evidence, right,
  date, unit, moisture and scale basis. Each custody transition either moves the same lot or emits a conserving
  split or merge. Reweighing or regrading generates reconciliation observations.
- `CashflowLine` has payer/payee/entity/contract/yield event, timestamp, currency, price date, tax/cash
  category, realized-versus-scenario tag and `ClaimRef`. Quantize settlement amounts in integer minor units.
  Verify conversions and retain the residual at declared granularity. Scenario discounts have decimal/rational
  calculation receipts. Use nominal rate with nominal flows or real rate with real flows.
- Decisions and boundary quantities are claims with support, unit and basis, valid/availability time, evidence
  class and uncertainty including explicit unknown-unknown treatment. Lawful operating eligibility has an
  explicit gate distinct from economics. A change in effective rights or evidence supersedes prior claims on an
  append-only history. E018–E025, E027, E029–E031, E039, E147, E234.

### 6.2 Scheduling

**DESIGN.** Start Model I with one full-horizon prescription `x[s,k]` per stand or indivisible operable block,
and a hold/default column wherever lawful. For aggregate fungible strata, continuous acreage fractions sum to
the available area. Keep fractions as a relaxation or aggregate target until binding parcels are assigned.
Maximize discounted cash plus one residual value with scenario-specific downstream recourse. Include spatial,
ecological and cash/resource constraints separately from objectives.

- Set `sum_k x[s,k] = 1` per fixed land unit. Harvest occurrence `h[s,t]` is the selected column's
  clearcut/opening indicator at the applicable date. Require monotone action order, feasible age and prior
  state, and debit removals and add regeneration using B2 transitions. Check inventory physical growth,
  mortality, removals and measurement adjustments by common unit and support. Future stand choices can change
  when realized state becomes available.
- For an adjacency pair and incompatible opening dates, impose `h[s,t] + h[u,k] <= 1` where the versioned local
  green-up rule declares the overlap. Use pre-horizon opening history. When the rule is maximum combined
  opening area, check actual connected open components including units selected in earlier periods and add
  separating cuts or use certified spatial blocks. Pairwise exclusion alone has different semantics. Unknown
  legal topology stays blocked. Use clique cuts only where all pairs really are incompatible.
- Capacity rows cover year/season harvest envelopes, mill product/grade limits, road wet-season access, crew
  skill/machine hours, reforestation budgets, and any authorized acreage/volume limits. Under contractor
  failure or a closure, check minimum commitments and delivery windows before selecting reserve use. Infeasible
  legal rows never get soft penalties. Cash-flow targets can use explicitly priced slack with disclosed
  deficits.
- Model II sends land area along action/time/age/state arcs with equality of flow through successors. It
  compresses cohorts and recurring transitions, and is the candidate when renewing age/ownership allocations or
  rolling horizon decisions exhaust Model I columns. Apply integer/block constraints for spatial execution
  independent of area-flow approximations. Keep treatment/weather history sufficient for both growth and
  green-up.
- Freeze scenario families before ranking. Share decisions across indistinguishable histories
  (nonanticipativity). Use correlated B6 shocks across inventory, access, mill downtime and alternative demand.
  Add second-stage routing, reclassification, deferral and spot purchase only when gates and timing permit. Use
  declared bounded or discrete scenarios first. Use tail risk or SAA only after weights, feasible first-stage
  action and held-out sampling assumptions are justified.
- Keep a sparse forestry IR with immutable original rows. Compute candidate columns/outlet cuts by segment and
  validate the recombined plan. For fixed integer policies, LP/min-cost flow subproblems can return verified
  bounds within their model. If downstream discrete decisions lack valid dual cuts, use explicit rows,
  logic-based cuts with proof, or split-and-replay heuristics. Distinguish bound of a restricted slate from
  bound on the full relaxation. A verified upper bound for a maximization must cover the feasible space named
  on the card.
- **Fermi inputs.** 1,000 blocks × 6 whole-horizon columns = 6,000 variables. 1,000 assignment rows × 6,000 × 8
  B = 48 MB of dense coefficients before spatial, transport or working matrices. An expanded 1,000 × 30 × 4
  variant grid gives 120,000 columns and at least 0.96 GB for those rows alone. 12 scenarios × 12 months ×
  1,000 stands × 3 products × 4 arcs = 1.728m potential dispatch arcs before eligibility. Use warm-started
  small solves, sparse original rows and route pruning with recorded bounds.

### 6.3 Procurement, merchandising and operations

**DESIGN.** A contract explicitly assigns the right and title transfer, measurement location, payor, work
scope, approved scale, risk settlement and enforcement dependencies. Compute owner cash, supplier cash and
consolidated third-party cash from each valid contract state. E213–E216, E230, E234.

| Form | Cash and operations | Risks represented |
|---|---|---|
| Lump-sum standing sale | Scheduled gross price for a bounded tract right, net fee and costs per contract. Buyer schedules and pays harvest and haul where assigned. | Physical yield risk and market risk move after the agreed boundary. Expiry, minimum operation, weather extensions, residue cleanup and default can return risk. Keep real lot removals even when cash is fixed. |
| Pay-as-cut stumpage | Pay actual accepted cut/scale by grade × schedule, with audit, reconciliation, pass-through, floors or minimum guarantee as agreed. | Volume and grade mix vary by measured outcome. Custody, timing and risk depend on the signed scale and payment terms. |
| Delivered wood | Owner/supplier earns mill-gate receipts for accepted volume and pays loading, haul, cut, roads, rejection/rehandle and penalties according to terms. | Arrival windows, downtime, price expiry, rejected or downgraded loads and float of working capital. |
| Cost-plus | A separate service/payment contract with reimbursable documented costs, plus fixed or percentage fee, optional caps and performance terms. Can overlay delivered sales. | Define allowed and prohibited costs, escalation, caps and audit, and track fee incentives and the underlying wood price separately. This row is a proposed contract type. E213's table omits it. |

- Generate bucking DAG vertices at feasible cut positions, including trim/kerf, swept diameter and defect
  boundaries. An arc represents a species/grade/length/diameter-qualified log and destination, or cut-to-waste.
  `V[i] = max(netback(i,j,d) + V[j])`. Predetermined ties use canonical lot keys. Uncertain taper or defects
  yield alternative supports and routed product distributions, never verified grade.
- Keep a bounded slate of additional feasible buck patterns for the master. Enforce mutually exclusive stem use
  and a common mill/period quota across all stems and all contract forms. Dual scarcity from a verified LP can
  generate new patterns. Show integer alternative marginal value via re-solving capacities. A shadow price is
  conditional model information and carries its expiry/scope.
- Start with time-bucketed dispatch constrained by crew-hours, available equipment, logging system productivity
  by slope and distance, truck duty/cycle/axle limit, landing/yard slots, bridge and wet road rights, and mill
  pickup/receiving windows. Truck payload × trips and loading/queuing/drive time jointly determine capacity.
  Capture return leg, idle and unload separately. E215's illustrative crew capacity can seed scenarios. It
  supplies no individual crew availability.
- Capacity per season is conditioned on weather/access and crew commitments across ownerships. Reconcile
  observed scale tickets and actual cycle times against claimed receipts with discrepancy escrow and no double
  booking. Simulate queueing or discrete event operations when a monthly pseudoflow cannot check feasibility.
  Stage `prepare_dispatch` requires authority tokens under B7.
- No unknown-cost emergency sink. Wood left standing after a legal defer remains in B2 state. Cut and stranded
  wood remains in landing inventory, degrades under a versioned rule and needs dated disposal/destination
  evidence. Merchantable material may not vanish to repair the cash model. E211, E214, E216.

- **Fermi truck check.** With five trucks, nine hours per truck per day, 150-minute full cycles and 25 green
  short tons per load, each truck completes three trips in its shift. Total capacity is 375 tons/day or 15,000
  tons in 40 trafficable days. Check the number of contracted groups and operating windows against the planned
  tons.

### 6.4 Mills and coupling to the basket

**DESIGN.** Model the purchasing side as a bounded feed demand and the conversion side as a versioned
`MillProcessCard` for a measured or synthetic operating regime. Every card states validity by species,
log/furnish distribution, moisture, geometry, grade, throughput and operating time. Use a tested conservative
accounting of dry solids and water, and a separate invoice basis. Carry output availability and yield
uncertainty to sales and cap utilization.

| Mill | Minimal model and throughput limits | Known-answer arithmetic (report fixtures) |
|---|---|---|
| Sawmill | Segmented recovery × value by diameter/grade and patterns. Track green sorting, sawline, dry kilns, planer, packing, yard, uptime, size/downgrade and freight. Merchantable lumber BF and physical volume/mass have separate bases. Chips, bark, sawdust and rejects go to distinct lots. | 200 MMBF × $500/MBF + $10m residues − $98m costs = $12m EBITDA. At the example recovery of 180 BF/green ton, feed = 1.111m tons. $10/t higher delivered cost removes $11.111m before responses. E217–E221, E239. |
| Drying / treating | Start with empirical batch envelope for kiln occupancy, energy, moisture exit and downgrade sampled jointly. Add treating inventory and warranty separately if in scope. Use `fs-porous` as an isolated pinned study, one chemistry/sorption closure, species/thickness/card + analytical/oracle trace and measured holdouts before scheduling use. | Treating example $58m sales − $56m costs = $2m EBITDA. E222–E224. The kiln transport kernel has Luikov conformance source but no wood validation established in E169. [USFS Dry Kiln Operator’s Manual](https://research.fs.usda.gov/treesearch/7164). |
| OSB | Furnish species/moisture/strand spec, drying, resin/wax, press time, trim and grade. Demand wood by green or oven-dry basis with declared moisture. Constrain actual sellable MSF at a specified thickness. | 650 MMSF × 90% × $280/MSF = $163.8m. 585,000 MSF × 1.3 green t/MSF = 760,500 t. Costs $143.9m give $19.9m EBITDA. E225–E226. |
| Pulp | Chip quality/furnish mix, digester/recovery bottlenecks, air-dry output assay basis, chemicals, energy and grade. Model black liquor as its own chemical/energy stream. Distinct roundwood, sawmill chips and other ingredients compete by allowed substitution. | 600,000 ADMT × $190/ADMT = $114m EBITDA. 4.5 green t/ADMT × 600,000 = 2.7m green t. E227–E229. |

- Moisture conversions use dry mass `m_d = m_g(1 - w_wet) = m_g/(1 + w_dry)` on the same boundary and
  species/lot. Water evaporated and mass in residues remain in the balance. Never close a mass ledger with a
  log scale, lumber BF yield or assumed moisture. E217, E234.
- Use gross conversion margin for dispatch and incremental output. Use cash fixed cost, maintenance,
  replacement capex, working capital and downtime for run/idle/close or acquisition. Identify which capacity
  binds before crediting extra recovery. E220–E221, E235–E240.
- A mill fuel/residue disposition can earn cash once or offset an evidenced internal purchase/disposal once on
  the selected boundary. Alternate outlets have quality, quantity, handling and compatibility limits. Mill
  closure reroutes both stems and residues and can reduce later thinning. E229, E238.
- Calibrate physical yields with tickets, scanner grades and batches, controlling for mix, price, moisture and
  downtime. Until a holdout gate passes, use bounded assumed cards and preserve their validity/known gaps.
  E169, E243–E245.

### 6.5 Spatial markets and price evidence

**DESIGN.** Define the wood basket as a time-varying network of legal product-specific routes from land and
residues to markets. A mill buys where incremental delivered margin is positive and gates allow throughput.
Route cash, production quota, and realizability jointly determine economic radius. A local closure changes
volumes and demand and may change clearing prices. No permanent circular radius.

1. **Layer 1** uses dated stand-sale bids, delivered offers and agreements, plus conditional curves/scenarios
   by product. Model the owner as price-taker where exposure is small and stress quantity/price feedback
   everywhere it could flip a choice. Publish observations as weighted report aggregates and hold out later
   reports. Public aggregates remain usable without a tract-level market.
2. **Layer 2** optionally uses piecewise residual supply and demand families by species/product, with truck
   constraints and partial equilibrium or min-cost welfare clearing. Include unserved quantities and
   alternative uses in balances. A marginal clearing price requires competitive assumptions and a valid
   solution. Discrete oligopsony, quotas and split rights can leave several price/quantity outcomes. Carry
   scenario bounds and residual dependence rather than a unique inferred bid.
3. **Layer 3** only as a later simulation branch uses strategic mills, landowners and auction/contract agents.
   Hold rival behavior, bid rules and reporting operators fixed by world spec. Compare to the price-taker and
   partial-equilibrium baselines in sealed worlds. Claims about actual market power need independent evidence
   and sensitivity to equally-fitting competitors. E199, E216, E230–E231, E261–E263, E274–E278, E289.

A hedonic price model conditions on product/grade, sale size, contract and date, reachable outlets and tract
access. Fit partial pooling, interval censoring and selective reporting only where required covariates and
sample rights exist. With just TTPT, forecast reported product means `sum(q_i p_i) / sum(q_i)` over the actual
reporting support, with changes in sale mix. A national lumber PPI is an external driver, and stumpage plus
modeled cost is an estimated delivered proxy. Neither publishes a firm quote. Preserve missing prices, count
available sales where disclosed, and carry inactive/unknown mill states distinctly. E234, E250–E251, E263,
E276–E281, E289.

### 6.6 Value, capital and the mining transfer

- **DESIGN.** For a repeatable, stationary cycle with cost `C0` paid at establishment and later net cash `F_t`
  from harvest and thinning after carrying costs, `LEV = (-C0 + sum(F_t/(1+r)^t)) / (1-(1+r)^(-T))`. At final
  harvest, include its cash and newly bare land continuation once. An existing stand has its own remaining cash
  plus discounted LEV at regeneration boundary. For horizons ending with standing timber, include all
  residual-state rights and obligations in an explicit continuation or evidenced terminal sale, once. Use
  physical elapsed time. Pervasive regime/price drift, changing obligations or non-renewable rights require
  finite/stochastic continuation with sensitivity. The algebra and exact rational replay were checked locally.
  **[U]** The public studies illustrate LEV for bare land and continuation for existing stands.
  [UF/IFAS existing stand and LEV](https://ask.ifas.ufl.edu/publication/FR423),
  [USFS terminal value study](https://www.srs.fs.usda.gov/pubs/ja/2024/ja_2024_henderson_001.pdf).
- **DESIGN.** Value opinion views are income/DCF, screened comparable sales, and a cost check for improvements
  or bare land where relevant. Income uses owner net cash, discount/mix scenarios and explicit retained rights.
  Comps record dates, market exposure, tenure, age/product mix, post-cut inventory, location/access, estate and
  easements, bundled assets, working capital and transaction terms. Separate adjustments with evidence.
  Unmatched comps support a broad scenario, never a point mark. Mill cost/replacement and normalized earnings
  require continuing-capex and operating capacity support. E205–E212, E235–E239, E265, E277.
- **DESIGN.** Capital alternatives include acquire, retain, sell, reserve/delay, HBU conversion, contract/road
  investment and compatible carbon participation. Attribute alternative (exclusive or contingent) land uses
  with title/development/approval assumptions, cash timing, rights retained and B6 obligations. Carbon payments
  use only eligible contracted/issued cash states and carry permanence, fees and displaced harvest. Stand
  biological carbon and gross carbon market prices do not price eligibility. Add neither full timber
  continuation to an HBU sale that extinguishes it nor the sale and the value of continued ownership. E197,
  E205, E237, E282.
- **DESIGN.** Use entity/ownership graph, capital rationing by cash, auditable debt service and covenants,
  separation of levered equity and unlevered asset cash, and terminal liability reserve. For integrated
  operations show legal entity and consolidated economics. Eliminate internal realized cash pairs and handle
  intercompany inventory/markup explicitly. `franken_accounting` boundary is a versioned monetary
  intent/workpaper adapter when capabilities qualify, with physical lots and unit bases retained in the
  forestry subledger. Public filings corroborate aggregate disclosures. No assumed native throughput, interbook
  accounting or tax entitlement. E076–E082, E265,
  `franken_accounting/crates/fa/src/consolidation.rs:206,271–275`.
- **FACT → DESIGN.** Pushback's certificate separates optimization, sampling and calibration. Preserve those
  distinctions and add dispatch executability across the joint state, constraint row violations, and
  scenario/domain coverage. It does not confer calibration or rights. Forestry has repeated rotations, mutually
  incompatible openings and market counterparties that reprice. Mining plan §15.2, :2240–2289, E018–E024, E039.
- **FACT → DESIGN.** Helm DecisionCards supply owner, alternatives, dated evidence, flip margins, regret, VOI,
  monitors and attestations. Each forestry alternative must bind an executable recourse policy, obligations and
  retained rights. Add a `buy_evidence` alternative where a cruise, conditional quote or truck-cycle survey can
  change decisions in time. VOI uses the same future decision rule, subtracts acquisition/delay cost, and stays
  OPEN without evidence on the observation and action set. Mining plan §22, :4800–4895, E023–E028.
- **FACT → DESIGN.** Crucible contributes timed flowsheets, stage recovery cards and custody reconciliation.
  Wood flows carry breakage, solids, moisture, grade and residue dispositions. Board-foot scale, green mass and
  selling grades require different observations. Keep operational control at the owner/operator boundary.
  Mining plan §17, :3064–3096, `fmine-plant/CONTRACT.md:18–94`, E217–E240.

- **DESIGN.** An obligation can constrain eligibility, reserve cash, or do both. A road upgrade changes future
  route capacity once the job and access approvals are complete. Treat a timber sale as an event sequence from
  bid and award through removal, acceptance, cash receipt and closeout. Provide a cash bridge between
  operational value, title transfer and accounting recognition.

### 6.7 Receipts, verbs and refusal defaults

**DESIGN.** `PlanCertificate` binds candidate, opening B2 state, rights/rules and observation cut,
model/matrix/solver/scenario digests, appropriation and reservation snapshots, executions, terminal spec,
objective breakdown, feasible primal, verified upper bound or reason absent, gap, sampling/forecast error data,
applicability/calibration, reversals and refusal evidence. Include model omissions and which recourse can
execute after evidence arrives. Keep finite slate and full-model bounds identified separately. Valuation
changes when underlying claims, contracts and terminal assumptions change.

| Verb proposal | Result |
|---|---|
| `regime compare` | Cash and product distributions plus constraints that flip treatment or rotation |
| `schedule propose`, `schedule check` | Deterministic slate and separate authority-free replay/check receipt |
| `woodflow quote`, `woodflow check` | Eligible routes, dated bids, reservations and unmatched volume, with refusal pointers |
| `market forecast`, `market resolve` | Registered observations with publication support and proper scores in B3/B7 ledger |
| `value compare`, `decision inspect` | State-dependent loss/regret, continuation, scenario and evidence refs, exercise/abandon thresholds |

**OPEN → default.** Unknown delivery rate or destination capacity → mark route unbookable. Missing
legal/appraisal status → conditional evaluation only. Missing product basis → refuse price or volume
multiplication. Unknown continuation → show finite cash with partial-value label and scenario corridor. Unknown
portfolio/regime calibration → no realized superiority claim. B3 owns evaluation lanes, B6 rights and coupled
obligations, B7 authority and exposure; these verbs produce claims and proposals.

### 6.8 Gates and kill criteria

**TARGETS.** Freeze fixture IDs, scoring, scenarios, blocked branches and memory/time limits before
implementation. The current synthetic probe supplies boundary examples only. E045–E046, E066–E072, E245.

| Bet and milestone | Arithmetic and pass criterion | Kill criterion and fallback |
|---|---|---|
| B4-CHECK · M3 · contract and schedule independently checkable | 60 tiny instances = 12 each of regime regeneration, adjacency/green-up, product/custody, shared haul/mill, and contract cash/continuation. Compare all 60 with independent exact enumeration or exact cash/flow oracle, including infeasible cases. Require 60/60 correct dispositions and objective within one settlement tick after applying declared rounding. Reject 60/60 fixed planted violations, one per instance. | Any false feasibility or double booking blocks executable certificates for that slice. Return checked replay or refusal. |
| B4-SOLVE · M6 · backend able to generate usable incumbents | 12 fixed 1,000-block 30-year instances = 4 spatial patterns × 3 capacity patterns. On pinned hardware use 120s wall/2 GiB peak for each, include model construction and certificate checking. Require 12/12 explicit result receipts across the preregistered feasible cases, with at least 11/12 checked incumbents under the resource cap with `(U-L)/max(1 USD,abs(L)) <= 5%` from independent verified U. | A status/timeout without bound never earns an optimality label. If target misses, limit to smaller slices or use rolling horizon/enumerated policy, with conditional bounds or absent-bound receipt. Ask upstream for sparse solve geometry with frozen input set. |
| B4-RECOURSE · M6 · the envelope does not discard material value | 48 tiny held-out integrated instances = 12 plant/tract configurations × 4 disruption patterns, including one compound closure. Require zero unsupported commitments. Count cases where the gap from the exact integrated objective exceeds 5% of `max($1, exact-optimum minus checked hold value)`. Preselect a common feasible hold/defer policy and feasibility checker for each. Require at most 3/48 such misses. Any infeasible report on a feasible case counts as a miss. | Four or more misses or one false feasible state kills executable envelope ranking for this slice. Use tighter exact integrated evaluation for this slice or advisory-only status. |
| B4-MARKET · M12/24 · index forecasting has useful resolution | Register before release 12 bimonthly reports × 3 product rows = 36 slots for a pinned TTPT vintage/region schema. Show missing/revised rows, require at least 30/36 scores spanning at least 10 releases, and lower mean absolute error in dollars/green short ton than last-release carry-forward on identical rows. Treat the release as the independent cluster for any interval, and keep this directional check descriptive until enough releases accrue. | If coverage or error criterion misses, keep simple empirical ranges or Indeterminate. Index test cannot promote tract basis, executable quotes or elasticities. |
| B4-DISPATCH · M12 after licensed/operator data · capacity and option exercise | Freeze 24 dated tract-window decisions = 12 ordinary and 12 documented stressed, with at least 4 compound events among stress windows, independent episode keys for inference and all rejects logged. Before event time record bid, reserve, alternates and quantity. Require 24/24 eligible quotes proved by records, 0 unsupported dispatches, and at least 22/24 accepted-volume outcomes within preregistered intervals. | Without the denominator show pending calibration. A false feasible event demotes the relevant route domain to conditional only until retest. |
| B4-KILN · M12+ · useful stand-alone physics envelope | Freeze one species/thickness/schedule domain and 20 independent held-out charges. Target at least 18/20 final moisture results inside preregistered tolerance of ±2 percentage points on stated basis, mass closure within propagated measurement bounds all 20, and compare time-to-target with empirical card on identical charges. | If data or gate fail, retain empirical estimates/Indeterminate. Do not use the solver's output to authorize control or forecast precise energy savings. |

## 7 Flagship check

### 7.1 FS-1 · worked end-to-end conditional case

**DESIGN (synthetic assumptions, real USD, before financing and tax).** The stipulated ownership is 100,000
acres over 30 years. Take E207's 28-year final cut, 100 green short t/ac and final product mix (20/25/55) at
($8/18/28) per ton, ($35/ac/yr) carry and ($300/ac) replant. Use $2,000/ac strictly as an illustrative asking
price. E209 identifies the report's 333-ac vs 357-ac issue at 10,000 acres. E210's cash schedule is absent.
This test declares a 5% real rate, zero appreciation and a new cash schedule. Divide into 1,000 blocks of 100
ac, cyclic initial ages 0–27, with 36 blocks of each age 0–19 and 35 of each age 20–27. Add one assumed age-15
thin at 20 green short t/ac of pulp, before final yield. Initial standing volumes, effect of thin/no-thin on
growth, substitute species, density, genetics and weather productivity are uncalibrated. The fixture supplies
product flows at treatment events. B2 would supply measured/forecast opening and closing inventory for
execution.

1. **Regime and harvest.** Twenty-eight-year regulated rate averages 3,571.43 ac/yr. Year 1 has 3,500 final
   acres and 3,600 thin acres. Final volume is (70,000 pulp, 87,500 chip-and-saw, 192,500 saw) tons. The thin
   adds 72,000 pulp, so aggregate prescriptions require (142,000, 87,500, 192,500) tons. Rotation age choice is
   tested by flip thresholds under the fixed alternative boundary. At age 28 before cutting, age-29 gross must
   exceed `1.05×2150 + 35 + .05×(-263.15) ≈ $2,279.34/ac` to beat cut now at the fixture continuation. With
   other costs, final date and continuation fixed, a no-thin regime needs age-28 gross above
   `2150 + 160×1.05^13 ≈ $2,451.70/ac` to match the age-15 thin. These are screening thresholds, not calibrated
   yield predictions. Position-specific road and opening law checks use §3.1 and §6.2.
2. **Procure and haul.** Combined external buyer network cap is 450,000 tons/yr after all its other
   reservations in this toy basket. Annual residual outlet slots by product are normal pulp (160k primary, 0
   alternate), chip-and-saw (55k,40k), saw (130k,85k). The hybrid buys an owner-operated capacity option up to
   125,000 tons/yr for $60k/year over a fixed 30-year contract. The scenario contract grants pay-as-cut
   fallback for the same eligible volume. Owner mill-gate bid vector (28,41,49), routed cut + haul cost
   (18,20,20), and pay-as-cut baseline (8,18,28) give uplifts (2,3,1) $/t before the fixed fee. Assign the
   capacity to chip-and-saw first and pulp next in the normal state. Contracted buyers pick up the rest on the
   same mill capacity ledger. Fixture annual quotas proxy seasonal availability and admit split tonnage.
   Truck/crew hours and roads need separate replay before a physical plan.
3. **Disruption.** Primary pulp closes, alternate OSB allows 150k tons under the standing contract, pulp owner
   gate bid drops to $22 and buyer stumpage drops to $1, owner delivery cost rises to $24/t and owner cap falls
   to 50k. Chip-and-saw and saw price remain as above. The owner delivers zero under all-negative uplifts.
   Buyer contracted capacity and separate access remain available in this test. At an assumed $19/t buyer
   logistics cost on the stressed OSB route, $22 mill-gate receipt less $1 stumpage and $19 logistics leaves
   $2/t before overhead. Without the OSB slot the committed plan fails. A new policy can defer the thin or
   final cut only with a new lawful regime state and recalculated biological/economic cash.
4. **Settle and convert.** Chip-and-saw moves 55,000/32,500 tons and saw 130,000/62,500 to paired gate groups.
   Baseline and hybrid together illustrate alternative contract accounting, with each policy independently
   conserving its own lots. One 130k sawtimber feed allocation at E219's assumed 180 BF/t yields 23.4 MMBF
   before any extra kiln/planer constraints, as a feed slice of the illustrative sawmill. In the shock 142k
   green tons at 1.3 t/MSF support about 109.23 MMSF on the OSB fixture conversion if the same furnish is
   accepted and press headroom exists. The same 142k normal pulp tons at 4.5 green t/ADMT support about 31.56k
   ADMT as a feed slice under the report's wood accounting. These are separate downstream dispositions for the
   same pulp stream in different worlds. The same receiving capacity applies to both owner-delivered and
   buyer-delivered wood. Mill gross margin enters FS-1 only through gate bid/capacity unless the owner also
   owns a processing stake.

| Year-1 owner cash, $m | Pay-as-cut base | Hybrid base | Pay-as-cut disrupted | Hybrid disrupted |
|---|---:|---:|---:|---:|
| Stumpage receipts | 8.101 | 6.226 | 7.107 | 7.107 |
| Mill gate receipts | 0 | 4.6375 | 0 | 0 |
| Owner cut and haul | 0 | −2.425 | 0 | 0 |
| Carry and replant | −4.55 | −4.55 | −4.55 | −4.55 |
| Delivery option fee | 0 | −0.060 | 0 | −0.060 |
| Net cash | 3.551 | 3.8285 | 2.557 | 2.497 |

5. **Discount and continue.** LEV per planted acre from the stated bare-land continuation formula is −$263.15.
   With set-up cost paid at replant and the terminal phase after scheduled actions, the all-age forest
   continuation totals $73.256m at end year 30, PV $16.950m. The fixture resumes normal stumpage and ends owner
   delivery rights after year 30 in every scenario. It tests that boundary assumption and implies nothing about
   automatic mill reopening or repeatable agreements. In the normal pay-as-cut case the age-state aggregate
   value at time zero equals the 30-year DCF plus continuation exactly in rational arithmetic. A negative LEV
   means that undertaking this modeled repeatable regime on bare land is worth less than zero at the selected
   discount rate. Lawful alternative uses require their own costs, liabilities and terminal values.

| Life of stress within modeled 30 years | Pay-as-cut operating PV | Hybrid operating PV | Option incremental PV |
|---|---:|---:|---:|
| None | $73.048m | $77.335m | +$4.287m |
| Year 1 | $72.101m | $76.067m | +$3.966m |
| All 30 years, normal reset after 30 | $57.693m | $56.771m | −$0.922m |

6. **Capital and decision.** The $200m illustrative purchase leaves normal pay-as-cut NPV −$126.952m and hybrid
   NPV −$122.665m. Break-even consideration for these specific normal operating policies is $730.48/ac and
   $773.35/ac, respectively. A cost-plus service example at year-1 hybrid's $2.425m reimbursable procurement
   cost and 10% fee raises owner outflow by $242,500 and reduces year-1 uplift from $277,500 to $35,000 holding
   bids, fee and capacity fixed. A lump-sum buyer would need to match at least $8.101m at the same receipt time
   to beat year-1 normal pay-as-cut before separate risk/obligations, if both quotes transfer an identical
   cutting right. No HBU premium or carbon proceeds were booked. An exercised HBU/carbon alternative needs
   explicit rights, timing, avoided/lost cash and residual land value evidence. E205–E216, E217–E229.

**FACT (execution).** `python3 -I deliverables/scripts/B4_economics_probe.py` ran exact cash and discount
identity, checked each product route in all 6 × 30 policy-years, reproduced the listed sawmill, OSB and pulp
arithmetic and refused the no-alternate case. See script `dispatch`, `forestry_case`, `finite_counterexamples`,
`main`. Full growth, spatial compilation, calibrated costs and runtime scalability remain unqualified.

### 7.2 FS-2 · PNW and coastal BC

**DESIGN.** Keep distinct Douglas-fir/hemlock regimes, local product specs and unit rules, public/private/Crown
rights, slopes and cable/tethered productivity, spur/landing/crossing capacity, haul to export sorts and
domestic gates, disturbance and reforestation. Encode green-up and route closures by scenario and effective
authority. Trade costs carry SKU, origin, route and effective date, under observable rules only. Separate BC
`CrownRateAssessment` and cutting right, road costs and obligations, from an auction bid or private timber
value. Compare fee-simple DCF to finite tenure cash without a fee-simple LEV terminal, unless ownership and
renewal rights warrant continuation. E250–E251, E256, E264, E286, E290–E292.
[BC Coast Timber Pricing](https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/coast-timber-pricing).

### 7.3 FS-3 · company level

**DESIGN.** Reuse regional schedules and signed capacity/obligation edges. Solve capital plan by legal entity,
currency and authority constraints, with buy, sell, option, defer and maintain actions. Optimize consolidated
cash and risk plus required local operating and rights constraints. Use local exposure correlations for shared
regional shocks. Use current carrying/lender outflows for equity cash and opportunity cost for retained
land/mill comparisons. Carry HBU/carbon under enforceable coexistence rules with value drivers and
sensitivities; report money flows, basis and physical amounts in distinct ledgers. Segment-level comps, capital
and public disclosures are aggregate evidence. E076–E082, E237–E240, E265, E277.

### 7.4 Falsifier (b), PQ-4 evidence support

| Decisive quantity | Published quantitative method and free evidence | Implication |
|---|---|---|
| Stand growth and regional stem supply | FVS variants published, FIADB remeasurements and public TreeMap at aggregate support. Free TX reported stumpage overlaps a Southern pine region. E249, E252–E256, E285–E289. | Falsifier (b) does not fire. This trio provides a bounded public growth/index lane. A local intensive rotation/genetics response still needs relevant trials and calibrated data. |
| Harvest and wood flow | Model I/II LP/MIP and stem DP are quantitative formulations, with generic free studies and synthetic oracles. TPO/wood-flow aggregate and 3DEP can seed geography. E250, E261, E288. [Published Model I/II application](https://www.mdpi.com/1999-4907/15/12/2236), [USFS bucking experiment](https://research.fs.usda.gov/treesearch/67827). | No free end-to-end matched stand, defects, tickets, approved roads, live quota and loads corpus verified. Treat execution capability as pending. |
| Residual supply, demand and delivered prices | Published regional partial-equilibrium and extension stumpage indices. Public TPO and historic filings report aggregates. E261–E265, E274–E281, E289. [pySRTS](https://www.forest-journal.com/index.php/JFBR/pysrts-sub-regional-timber-supply-models). | Free executable gate bids, competitor-specific demand elasticities, shifts/quotas and counterfactual closure responses unavailable on inspected support. Use synthetic/stress cards or conditional protected observations. |
| Mill recovery, kiln, practical capacity | Modeling methods and FPL schedules, reporting illustrations and aggregate shipments are available. E169, E217–E229, E245, E262, E275, E277. [USFS kiln manual](https://research.fs.usda.gov/treesearch/7164). | No verified free matched commercial scanner-to-grade-to-kiln history with practical cost and bottleneck data. Empirical class bounds or assumed processing studies. |
| Asset DCF, comps, BC tenure | Published Faustmann/continuation work, Crown manuals, selected free tax or auction outcomes and public deal disclosures. E205–E212, E251, E264–E265, E277. [USFS terminal value study](https://www.srs.fs.usda.gov/pubs/ja/2024/ja_2024_henderson_001.pdf), [BC Coast Timber Pricing](https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/coast-timber-pricing). | Parcel comparability, full estate/exposure, purchase allocations, private covenants and HBU entitlements need protected/attested records. No free tract-level decision validation was established. |

## 8 Plan-ready summary

- Implement six economics modules `regime`, `schedule`, `woodflow`, `mill`, `market` and `value`. Use B1's
  dependency pins and naming. Keep B2 state transitions authoritative and B6/B7 obligation and authority gates
  on every proposed commitment.
- Persist `RegimeColumn`, `ScheduleProblem`, `OutletOffer`, `MarketObservation`, `SupplyContract`,
  `DispatchReservation`, `DispatchReceipt`, `MillProcessCard`, `CashflowLine`, `ContinuationSpec`,
  `PlanCertificate` and `DecisionCard`.
- Begin with a small Model I prescription slate and checked integer assignments. Add Model II for area/cohort
  flows when needed. Check opening histories, age and regeneration, adjacency, green-up and connected opening
  limits on original spatial supports.
- Use bucking DAG DP plus constrained stand-to-outlet allocation. Represent grade, moisture, species, route,
  dates and risk explicitly. Wet-weather access, crew/truck slots and same mill quota constrain all buyers and
  contracts.
- Expose `regime compare`, `schedule propose/check`, `woodflow quote/check`, `market forecast/resolve`,
  `value compare` and `decision inspect`. Every candidate composes with B7's prepare/authority workflow.
- Use `fsci-opt` for small candidate LP/MIP, integer-network flow where separable, and independent
  integer/financial replay and verified bound. Model estimates, sampling and calibration have distinct receipt
  fields. Heuristics can supply checked candidates. Sparse environment-scale performance is OPEN.
- Start from finite quote-backed contingent policies. Enforce residual and option capacity. Use state-dependent
  regret against the same admissible comparison slate. Public stumpage means supply a forecast observation.
  Partial equilibrium and strategic mill behavior are optional later stress lanes.
- Sawmill, OSB and pulp use bounded process cards with amounts in separate physical and commercial bases. Emit
  residue streams once. `fs-porous` is a candidate isolated kiln study gated on material/charge evidence.
  Calibration applies to the studied species, thickness and schedule.
- Use rotation LEV only with stationary repeatability and an explicit cash boundary. DCF values terminal
  estate/stands/liabilities once. Compare HBU, carbon, disposition and timber mutually exclusive where rights
  require it. Keep risk/financing/entity and nominal/real money consistent.
- Use B4-CHECK 60/60 exact outcomes and planted refusals, B4-SOLVE 11/12 verified gaps ≤5% under caps on
  feasible cases, B4-RECOURSE ≤3/48 material missed cases and zero false feasibility, plus public index,
  dispatch and kiln gates as specified.
- On failure cap schedule claim at checked feasible or conditional. Unsupported fallback, protected private
  capacity, missing contractual terms, unsupported treatment response, permit and rights uncertainty, missing
  comparability or terminal liability each surface an explicit OPEN or refusal.
- B4 probe `deliverables/scripts/B4_economics_probe.py` reproduces cut-capacity counterexamples, market
  nonidentification, mill worksheet arithmetic and 30-year FS-1 cash/continuation. External LP/MIP oracle 3/3
  fixtures with SciPy 1.18.1. Decision economics apply to the stated synthetic inputs.
