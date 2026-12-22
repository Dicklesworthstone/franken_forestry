# Libraries and decision kernels

What each crate computes, for readers who want to build on the code.

- [Using the implemented foundations](#using-the-implemented-foundations)
- [Reconcile inventory, route haul, clear markets and compare rotations](#reconcile-inventory-route-haul-clear-markets-and-compare-rotations)

## Using the implemented foundations

The dependency-free [core crate](../../crates/fforest-core/src/lib.rs) provides these building blocks:

| Module | Available behavior |
|---|---|
| [`time`](../../crates/fforest-core/src/time.rs) | Full-range microsecond timestamps, exact day counts, temporal evidence stamps, anchor-bounded availability queries, retrospective period queries and exact source/vintage selection |
| [`ids`](../../crates/fforest-core/src/ids.rs) | Distinct identifier types, checked parsing for 22 CLI prefixes, canonical replay anchors and domain-separated content addresses |
| [`sha256`](../../crates/fforest-core/src/sha256.rs) | Streaming external-data checksums, distinct from internal BLAKE3 identifiers |
| [`canonical`](../../crates/fforest-core/src/canonical.rs) | Strict P-8 JSON bytes; typed identifier, time and quantity adapters; exact native integers, quoted wide integers and ES2015 floating-point spellings |
| [`units`](../../crates/fforest-core/src/units/mod.rs) | Checked rational arithmetic, typed quantities, 21 registered units, exact definitional conversions, explicit moisture conversions and admitted decimal quantities; edition-aware measurement identities, directional card mappings, distribution specifications, exact validity boxes and immutable conversion-card data |
| [`snapshot`](../../crates/fforest-core/src/snapshot.rs) | Immutable publication metadata, witness-independent snapshot identity, stored and reference-only document references, and canonical provenance bytes |
| [`money`](../../crates/fforest-core/src/money.rs) | Basis-aware money with admitted accounting-unit scales, all nine signed rounding laws, checked exact arithmetic and certified annual/continuous discounting with replayable proof records |
| [`math`](../../crates/fforest-core/src/math.rs) | Outward rational logarithm and square-root bounds with explicit precision and exact work limits; no floating-point fallback |
| [`rand`](../../crates/fforest-core/src/rand.rs) | Identity-keyed, indexed Philox draws and named seed roots; one stand's extra draws do not shift another stand's stream |
| [`kernelctl`](../../crates/fforest-core/src/kernelctl.rs) | Logical time, declared determinism, replicate/identity key composition, atomic work budgets and cooperative cancellation for pure kernels |

Unit arithmetic preserves dimension, basis and the admitted unit definition. Green and oven-dry mass are distinct
types. Exact quantities enter arithmetic through an explicit `UnitRegistry`; matching numeric unit IDs alone do
not make conflicting definitions compatible. A measurement identity also pins the method edition and every basis
tag. Changing only the edition requires an explicit directional mapping; mappings do not imply an inverse or a
transitive conversion. Conversion cards record their source, support, evidence grade, validity region and stated
dispersion. Registered cards execute exact point and interval conversions with explicit output rounding;
empirically sourced forestry card corpora remain future work.

Temporal queries distinguish when a fact was valid, collected, available and recorded. Decision-time queries
include a record only when its availability interval ends at or before the decision and its sequence is inside the
supplied cell anchor. Publication queries match both source and vintage. Snapshot identity excludes the attached
witness, so adding witness evidence does not change the identity of the publication it describes.

Simulation draws now bind realization space, replicate, process family, member, entity and linked event or
occurrence. They can be accessed in any order without changing another entity's draws. The shared kernel
controller charges stand-years and solver iterations before work, preserves both counters when a mixed charge
fails, and keeps cancellation or exhaustion latched for that invocation. Kernels publish only complete results.
The controls are pure library APIs. The [runtime crate](../../crates/fforest-runtime/CONTRACT.md) now owns a private
asupersync executor and supervises one drained blocking task per replicate. Each task receives its own derived
seed, logical time and work budget. Complete results are returned in logical replicate order only after all
submitted work and its child region retire. Child cancellation leaves the parent available for a full restart;
root cancellation closes further admission. Cancellation is cooperative, and a timed shutdown reports any
unfinished resources.

The supplied `growth_run` example connects this executor to atomic stand advancement over 30 annual steps,
two stands and 16 replicates. It compares one and four workers, reversed stand order, complete restart, an
insufficient work budget and pre-cancellation. Its biological terms are synthetic. The example belongs to
`fforest-runtime`. The gym also builds that crate for Unix sockets, peer credentials and other OS services. The runtime
drains the native retirement epilogue for the last active caller while preserving independent concurrent batches.
A historical [GitHub CI run](https://github.com/Dicklesworthstone/franken_forestry/actions/runs/46929251949/job/143632885509)
(from before `.github/workflows/` was removed under ADR-SCOPE-05; CI is `xtask ci` via `dsr`)
passed all 18 runtime regressions and the complete supplied growth example, including identical digests across
worker counts, stand order and restart. Runtime admission certificates, durable checkpoints,
the sealed gym and calibrated biological models remain pending.

The [ledger crate](../../crates/fforest-ledger/CONTRACT.md) provides durable CAS storage, framed append-only journals,
anchored rebuildable projections and read-only verification of committed history and its transitive evidence.
Verification checks referenced bytes; it does not repair missing evidence, certify a storage model, or grant
authority to act.

The [claim crate](../../crates/fforest-claim/CONTRACT.md) now provides checked evidence meets, semantic interval types,
anchored immutable state assessments, evidence-color composition, contract calibration inheritance and exact absence inference. Negative
surveys account for detection, false positives and explicit repeat dependence. Historical occupancy, uncertain
current occupancy and expiring clearance remain separate values. These kernels do not yet implement the full
Claim admission pipeline. Color composition retains all source datasets and intersects validation domains without
improving the weakest input guarantee. Family transitions distinguish observations, contract outputs, counterfactuals,
population effects and model contrasts. Causal admission checks identification, interference and population scope;
randomized matched-block effects retain exact arithmetic and refuse unsupported designs.

Money operations require explicit immutable accounting-unit scales and an economic basis; currency scales are
not guessed. Discounting keeps integer horizons exact and uses outward logarithm/exponential bounds for
fractional horizons. Signed cash flows are combined before one final rounding. An exhausted proof budget returns
an error and available bounds rather than an unproved amount. FX, tax/deflator rebasing and production admission
of the pinned accounting registry remain future work.

## Reconcile inventory, route haul, clear markets and compare rotations

The [inventory kernel](../../crates/fforest-growth/src/inventory/CONTRACT.md) reconciles independently supplied closing stock
against opening stock, gross growth, mortality, realized harvest, signed remeasurement and paired age/product
reclassification. Harvest comes from dated bookings and explicit correction chains. Repeated booking identities
are errors; distinct bookings are counted even when they share a source. Every age/product cell must reconcile
before the kernel returns a next state. A failed cell leaves the complete opening state unchanged.

State and audit identities bind the world, Landbase version, calendar, interval, measurement definitions and
booking sources. Growth-to-drain remains separated by stand, age and product, with realized harvest as drain and
mortality reported separately. A numerical `StepWitness` guard checks finite per-product flows and balanced
reclassification before any exact inventory commit. The exact inventory path requires already admitted quantities;
raw engine floats must first pass an explicit recorded quantization. These operations check supplied stocks and
flows; they do not generate biological growth or establish model calibration.

The [supplied growth-family posterior](../../crates/fforest-growth/src/inventory/posterior.rs) combines a frozen
model roster, exact prior weights and caller-supplied per-condition log likelihoods. Every model uses the same
eligible support: harvested conditions and declared holdout lineages cannot leak into training, and missing
support remains distinct from a genuine zero likelihood. County predictions mix the admitted members' supplied
normal laws analytically, retaining their parameter uncertainty and explicit variance inflation. The known-answer
example yields weights 0.880797/0.119203, mean 0.238406 ft³/ac/year and an 80% model interval
[-1.208418, 1.806017]. These are conditional, uncalibrated model predictions. FIA likelihood evaluation,
biological parameter fitting and empirical coverage calibration remain separate work.

The stand projection takes tree records and a member's supplied five-year growth and mortality
terms. It projects diameter, height and surviving trees per acre for one to five years. The report
accounts for gross basal-area growth and subtracts mortality at the grown diameter. In the
synthetic one-year example, 100 trees per acre at 10 inches become 80 survivors per acre at
12 inches. Stand basal area rises from 54.54 to 62.83 square feet per acre even as tree count
falls. The example supplies its own coefficients. [Growth contract](../../crates/fforest-growth/CONTRACT.md)

The [batch projection adapter](../../crates/fforest-growth/src/projection_batch.rs) evaluates multiple stands under one
shared work budget. It charges growth years before each stand, preserves canonical list order and returns a result
only after the whole batch and its final cancellation check succeed. Duplicate lists, stale bindings and mismatched
logical times refuse; the slab remains unchanged. The adapter reports the existing kernel's per-ISA determinism
and rejects requests for a stronger portable or exact guarantee. `advance_batch` also applies those projections to
the live slab: every opening, roster and packed record is validated before a final cancellation gate and an
infallible commit of all affected stands. Late failure leaves the complete slab unchanged; successful results retain
the closing contexts and explicit storage adjustments needed for the next period. This is in-memory atomicity,
not a durable transaction or a calibrated biological model.

Boundary harvests now debit the packed stand itself. They support thinning from below to residual tree density
or basal area, proportional removal, and final harvest with explicit retention and waste disposition. Prepared
cuts are bound to the opening records and commit atomically; their outputs retain the removed trees' geometry
and source context. `BoundFiveYearTerms::advance` writes growth and surviving density back to the same stand,
reporting f32 storage effects separately. The continuity test starts with 100 trees/ac, thins 40, grows the
remaining 60 with 15 deaths, then harvests only 45 survivors. Earlier removals never reappear. These are supplied
physical prescriptions and member terms; treatment authority, taper and product-volume estimation remain pending.

A committed cut can also return an immutable removal receipt for later merchandising.
The same bucking optimizer accepts that receipt without cutting the living stand again, and
preserves its original tree geometry, exact expansion weights and result identity. Failed
profile attempts leave the receipt available for retry; stock admission still controls duplicate use.

Selected bucking outputs now enter custody directly from that committed harvest. Commercial
quantities are copied exactly once; explicit waste stays separate. A retained physical-opening
record blocks duplicate stock even if an alternative profile, price or landing is supplied, and
survives splitting or delivery of the lots. The `harvest_cash_probe` example follows a selected
lot through accepted delivery, invoicing, explicit payment and dated valuation. Acceptance creates
an invoice; cash appears only when the payment event is supplied.

Planting now extends that sequence through first-year establishment. A supplied survival table selects species,
site preparation and stock-specific rows, while distinct planting actions retain distinct cohorts. Establishment
occurs at the explicit next growth-year boundary, with age-one geometry and survival applied once. Staged additions
reject stale openings and duplicate entry-year batches and report storage rounding separately from biological losses.
The synthetic `regeneration_cycle` example harvests 100 trees/ac, establishes 400 survivors from 500 planted seedlings,
and advances those survivors to 360 trees/ac the following year. Survival and growth coefficients remain caller-supplied;
calibrated regeneration and natural ingrowth are still pending.

The [annual-cycle kernel](../../crates/fforest-growth/src/cycle.rs) now joins boundary cuts, retained-tree
growth and age-one establishment across multiple stands. Every member evaluation sees the same
post-cut world. All stand records and their logical clocks advance together, so a late failure
or cancellation cannot leave only part of the requested forest a year older. New seedlings enter
after the retained-tree mortality step. The clock also rejects a repeated old-boundary update,
including when a stand is empty or its biological state does not change. Successful cut receipts
feed the existing bucking and custody chain without removing trees a second time. In the `forest_cycle`
example, species coefficients and the trees left after thinning determine diameter growth, height growth
and mortality at each boundary. The two-year run uses synthetic coefficients and supplied planting survival.

The [physical regime compiler](../../crates/fforest-market/src/regime/physical.rs) joins annual growth, thinning,
final harvest and planting in one explicit dated trajectory. Each growth request sees the actual residual
stand and intervention history; planted cohorts establish once at the next supplied site boundary. Declared
plant-by requirements can block a trajectory and remain visible when due beyond the horizon. Results retain
all supplied terms, sources, removals, establishment events and terminal records. The input slab remains
unchanged even on a late failure. Each removal retains an immutable committed receipt that can feed the
existing merchandising API after the trajectory finishes, without another cut. This is a physical compilation
on supplied laws, with no inferred legal
permission, calibrated treatment response, product yield or monetary value.

The `physical_cash_probe` example runs the same 20-acre rotation with two growth assumptions
through merchandising and discounted cash flow. With identical actions, prices and payment dates,
the supplied tree increments give $25,920.00 in final-harvest proceeds. The example's site-conditioned
coefficients give $29,894.70. Both calculations retain the growth assumption used.

The [landbase routing kernel](../../crates/fforest-landbase/CONTRACT.md) searches an explicitly supplied road graph using exact
integer millimetres. Each month selects its own available shortest path; equal distances are resolved by the full
edge sequence, and identical monthly winners merge into one season mask. Routes retain exact road-class totals and
source identities. Missing attachments, seasonal closures, disconnected paths and mixed distance bases produce
explicit gaps. Market attachment must match the mill's haul cell. Off-property and oracle-lane routes retain
Transferred evidence, and resource limits produce errors rather than partial route tables.

The [landbase compiler](../../ingest/crates/fforest-ingest/src/compile/oracle.rs) runs the external
recipe in its own directory. Relative `--sources`, `--ops` and `--work-dir` paths start in the
directory where you launched `fforest-ingest landbase compile`. Supply `--work-dir DIR` to keep
each attempt's intermediate files under `DIR/.work-oracle-<pid>-<n>/`. A retry starts with an
empty directory. Without that flag, the compiler removes its temporary directory after the run.
On a retry the compiler checks the binary, manifest, table roots, stage receipts and original
oracle capture together. The first successful run keeps its timestamp and operator. A missing
file or conflicting tool pin stops the retry and leaves the evidence intact.

Use `--csv-dir` for previously captured inputs. Supply either `--tools` or both
`--oracle-version` and `--oracle-sha256`. Only a live recipe can honor `--terrain-subgrid`,
`--work-dir` or `--base ID --ops FILE`. The latter requires the actual base artifact, a matching
producer and a typed operation that needs replacement tiles. The recipe reads a private copy of
the validated operation file. Promotion and applying those replacement tiles are separate steps.

The [process test](../../ingest/crates/fforest-ingest/tests/oracle_lane.rs) passes prepared CSVs
through a shell recipe, reloads the sealed landbase and reads a stand area and a route.
Independent GIS source compilation, vehicle limits and legal access still need verification.

The [woodflow kernel](../../crates/fforest-market/src/woodflow/CONTRACT.md) joins those monthly paths to explicitly supplied
product prices and freight costs. Loaded, empty-return, backhaul, loading, queue and unloading charges retain their
own units and evidence. Fixed charges and distance rates produce an exact netback and economic reach, with a single
HalfEven export to millimetres. Each month's actual route retains its distance, costs, remaining margin and any
closure or connectivity gap. Prices for one product or season never silently determine another's reach.

### Price a route from a sealed landbase

Run `rch exec --job -- python3 -I e2e/oracle_haul.py` to compile the synthetic road network,
check eight simultaneous retries and price the result at two mill prices. The probe uses example
costs in US cents per green short ton. It subtracts 1,500 for stumpage, 1,000 for logging, 100 for
handling and 100 for the required margin. Freight costs 200 plus 22 cents per mile after backhaul.

| Road availability | Freight per ton | Remaining at $40 | Remaining at $43 |
| --- | ---: | ---: | ---: |
| January–June, 30 miles | $8.60 | $4.40 | $7.40 |
| July–November, 60 miles | $15.20 | −$2.20 | $0.80 |
| December, both roads closed | — | — | — |

For your own promoted GDAL landbase, build the example with
`cargo build -j 2 --locked -p fforest-market --example haul_probe`. Pass one request line
followed by the binary bytes on standard input. Set `ROOT` to the expected 64-character
hexadecimal landbase digest. This example selects harvest unit 0, mill M1 and a $40 price.

```bash
{
  printf 'oracle %s 0 M1 4000 GeodesicEllipsoid E1 E1,E2 M1=0,0,0,1\n' "$ROOT"
  cat "exchange/FMT-LB-1/$ROOT/artifact.lb1"
} | "${CARGO_TARGET_DIR:-target}/debug/examples/haul_probe"
```

Use the original distance basis (`GeodesicEllipsoid`, `LocalTangentGround` or
`ProjectedGrid=PPM`). The next two fields list one-way and off-property edge IDs, respectively.
Separate IDs with commas and use `-` for an empty list. Include every market as
`ID=tile_y,tile_x,row,col`. These declarations affect the graph identity even if the shortest
path stays the same. Replay requires at least one sealed path with provenance and checks every
claim, gap and provenance row. A mismatch produces no estimate. The JSON includes the rate
assumptions, monthly margins, route evidence and a feasible-month mask with January in bit 0.
This diagnostic grants no dispatch or access authority.

To see the effect of the same roads on buyer selection, settlement and the choice to
harvest or hold, use [the mapped mill comparison](policies-and-episodes.md#compare-mills-on-a-sealed-road-network).

The `haul_probe` example calculates a logging rate from machine costs and output per productive hour.
At $6.50 per green short ton the 60-mile winter route has $1.30/t of margin. Reserving five of the
crew's eight hours on another property leaves capacity for 60 tons at that rate.

Fleet throughput uses a supplied jurisdiction/season payload rule and separate driving, mill-queue and woods-loading
minutes. It counts complete trips per truck per day, so partial trips cannot pool across trucks or days. The plan's
five-truck example produces 375 tonnes/day and 15,000 tonnes over 40 trafficable days; a longer queue reduces those
capacities without changing the driving or loading assumptions. Both calculations retain source declarations and
measurement bases. They describe conditional economics and capacity; they do not authorize dispatch or establish
lawful access, outlet acceptance or verified payload rules.

The fixed-price allocator consumes those actual routes, realized cut stock and explicit outlet headroom for one
product and a dated window within one month. It shares each outlet's capacity across all units, ranks eligible
routes by exact normalized remaining margin within the prescribed unit order, and applies only closures and
curtailments available at the declared as-of time. Daily capacity factors are summed exactly before one final
rounding. The plan's 1,000-ton example fills A with 500 tons and B with 100, leaves C empty, and retains 400 tons
stranded at the landing. Every stock balance checks cut = allocated + stranded; deferred standing timber stays
separate. Results retain their sources and complete scenario inputs, and are marked `NotCertified`. They create
no custody lot, offer, acceptance or dispatch authority.

`allocate_fixed_with_fleet` adds one shared transport-capacity limit to that allocation. Each supplied
truck calculation is mapped to explicit operating dates; duplicate fleet/day assignments, out-of-period
dates and evidence unavailable at the as-of are refused. Capacity is floored once to the stock scale,
with the exact remainder retained. A 525-tonne fleet bound changes the 1,000-tonne example to 500 for A,
25 for B and 475 stranded. This is a period throughput check; daily outlet overlap, route-specific
cycles and crew scheduling still require a physical schedule. Capacity is not reserved across requests.

An explicit allocation-to-custody adapter turns those original cut rows into source-preserving lots. Its mandatory
`OldestCutFirst` policy identifies which dated source cohorts fill each outlet assignment; the rest remain stranded
at their landing. Exact splits and merges retain duplicate source rows, unequal cut dates and the allocation's
evidence limitations. Assigned stock also remains on hand until an explicit delivery event. The combined example
projects the stranded 400 tons from their original May 31 cut date, obtaining 179/200 value on June 21; after expiry,
the same 400 physical tons remain in custody. Deferred standing produces no cut lot.

The supplied product catalog checks log facts against physical and intended-use requirements before merchandising.
It supports minimum and maximum diameters, length, sweep, defect, explicitly based moisture, grades, treatment,
preservative retention, penetration, acceptance and certification. Grade and treatment assessments carry their
standard edition; matching text from an older edition is insufficient. Superseded use or required-certification
editions invalidate affected product cards. Qualification retains full facts, standard sources and weak evidence;
one log may qualify for several products, but qualification creates no sale. The catalog is supplied in process;
partner specifications and the registry-file reader remain future work.

`compile_merchandising` connects that catalog to the bucking solvers. It takes supplied log segments and
whole-log gross prices, haul and processing costs; checks usable length plus trim and kerf; records rejected
product alternatives; and emits only qualified commercial arcs alongside explicit waste. The generated graph
must cover the complete stem. Competing products become alternatives in one cutting path, so one log is not
counted twice. The integration reproduces the plan's $29 optimum versus $23 greedy result and the $52 shared
quota result. Taper, per-log quantities and price components remain supplied inputs.

`buck_harvest` now connects a prepared growth-kernel harvest to that merchandising and bucking path.
It binds supplied inside-bark profiles to the complete removed-tree roster, validates full stem geometry,
and derives represented stems from the exact change in stored trees per acre and the stand's admitted area.
Qualification and optimization complete before the harvest debits the stand; a failed profile, stale opening
or exhausted budget leaves standing stock intact. The synthetic 20-acre example removes 50 trees per acre,
yielding 1,000 represented stems and an exact $29,000 optimum versus $23,000 greedy result. Supplied taper,
product definitions and prices retain their evidence limits; no calibrated taper or custody transfer is implied.

`admit_harvest_stock` carries the selected committed bucking pattern into custody. It copies exact weighted
quantities into traceable lots, preserves cut dates and tree/profile/arc lineage, and keeps positive waste on
hand under an explicit product identity. Price changes cannot admit the same physical cut again. Alternative
cuts from one opening also cannot both create stock; successive cuts must follow the prior residual at that
boundary. These guards survive delivery, disposal, splitting and merging. The immutable transition conserves
each product exactly and returns no next state on failure.

The supplied-arc bucking optimizer chooses a complete path through a stem's declared cut graph. Exact dynamic
programming accounts for downstream cuts; on the plan's six-arc example it returns $29 where greedy returns $23.
Waste requires an explicit arc. Stem weights multiply quantity and money exactly, each stem has one pattern per
draw, and alternative draws are reported separately. All arcs retain their physical and monetary definitions,
including imported log-rule editions; even unused arcs are checked. Results bind the supplied world condition and
keep the evidence limits of competing patterns. Geometry, product qualification and per-log rule evaluation
remain separate work.

Two joint bucking APIs support different inputs. `optimize_bucking_with_quotas` finds the best complete paths
through the supplied graphs under up to eight outlet/product caps. Unlisted destinations are unrestricted.
If each stem's best cuts together fit those caps, they also solve the joint problem. When a quota binds
and those cuts exceed it, a bounded dynamic program searches for the best feasible combination.
`bucking::slate_quota::optimize_bucking_quotas` chooses one complete pattern per stem from explicit candidate slates while
sharing finite outlet/product quotas. In the plan's two-stem example, independent $29 choices would exceed a
one-unit sawlog quota; the feasible joint optimum is $29 + $23 = $52. Exact stem weights apply to quota use as well
as money. Each alternative draw gets its own capacity accounting, and canonical ties preserve deterministic
choices. All supplied paths and capacities validate before search. Infeasible slates and exhausted search budgets
return refusals; no stem is silently dropped and no unfinished search is reported as an optimum. The guarantee
for the slate API is exact over the supplied slates, with their original graphs and evidence retained in the result.

The custody kernel replays dated moves, splits, merges, scale tickets, rejections, accepted deliveries and
disposals atomically. It checks exact conservation by product and by original cut source. A rejection or scale
ticket cannot erase wood, and a partial delivery requires an explicit split. Merging lots retains each original
cut date and source; splitting mixed-age stock requires explicit source attribution. Full world identity,
availability dates and current-state validity prevent histories or storage conditions from being silently mixed.
The runnable custody example keeps 400 of 1,000 tons at the landing after an explicit 600-ton delivery, including
at day 100; an unexplained missing closing stock refuses 167.

Degradation projects quality and value separately for every retained source cohort, without removing physical
quantity. Rules explicitly bind product, stage, causal cut season, quantity context, edition and world applicability.
The plan's supplied southern-pine simulation rules reproduce a warm-season value factor of 179/200 on day 21,
require repricing against an explicit salvage product after day 30, and mark wood expired after day 90. These
fixtures are `Assumed` and Sim-only. Missing applicable rules remain indeterminate. A later move changes the
applicable storage-stage rule without restarting the cut clock; historical projections need the corresponding
earlier custody snapshot. Full product admission, physical-loss accounting and field calibration remain open.

The [market response kernel](../../crates/fforest-market/src/market/CONTRACT.md) clears one supplied piecewise supply curve
against one demand curve. It finds the first exact crossing, the least quantity on an overlap, or an explicit
no-trade/capacity-bound price band. Different knot grids and nonmonotone prices are supported. The plan's shifted
examples remain exactly `(260/3, 56/3)` and `(1700/21, 416/21)` until their requested quantity/price exports produce
`(86.667, 18.67)` and `(80.952, 19.81)`. Complete physical and monetary definitions remain attached to the result.

The supplied OwnImpact family evaluates every declared elasticity against the exact change in flow share;
it subtracts baseline flow once and retains the prescribed zero-price floor. Every clearing and impact result
carries an explicit world-condition identity and `NotCalibrated`. These are calculations on supplied scenarios,
with no fitted elasticity, inferred market curve, executable quote or settlement transaction.

The supplied basket analyzer now joins those haul routes to product-specific historical receipts and dated mill
operations. It groups outlet aliases by physical facility and computes exact concentration bounds while retaining
omitted fringe mass. Unknown receipts, fringe and reachability remain explicit; an absent route cannot silently
turn a basket into a monopoly. Closure and residue-loss scenarios return before/after snapshots at fixed prices,
with every alias of the affected mill treated consistently. Availability checks apply before event revisions,
including the availability of alias mappings, and receipt windows cannot extend beyond the operational date.
These are receipt-share diagnostics; verified capacity and calibrated price responses remain pending.

The [price-process kernel](../../crates/fforest-market/src/market/process/mod.rs) advances checked log-OU,
price-level martingale, two-regime and seasonal scenarios. OU parameters explicitly distinguish a long-run
arithmetic mean from a log-median. Paths use deterministic Philox draws and math, retain unrounded state,
and replay identically across stop/resume boundaries. Each realized price has an effective and availability
time; the released view omits the draw key and hidden state. Monetary export rounds only on request.
These are supplied world conditions, with retained source evidence; calibrated forecasts, sealed-gym
admission and continuous-price harvest-timing certification remain separate work.

The [contract cash kernel](../../crates/fforest-market/src/contracts/CONTRACT.md) replays supplied lump-sum standing,
pay-as-cut and delivered invoices, advances, partial payments and holdback releases. Scale or acceptance creates
an invoice, while only an explicit receipt creates cash at its actual date. Recognition is a separate supplied
event. Exact measured pricing rounds invoice gross once, then calculates holdback from that posted amount;
every rounding is retained. A shared advance balance can be applied only once across invoices. Principal and
held balances reconcile exactly with cash, and repeated source occurrences or overpayments are refused.
Payment terms determine due dates independently of actual settlement dates. Actual receipts feed the existing
core discount routine. This is a supplied-history calculation; full contract state machines, legal acceptance,
tax treatment, refunds and financial postings remain unfinished.

To see the original events alongside each invoice and receipt, run
`rch exec -- cargo run -j 2 --locked -p fforest-market --example contract_cash_json`.
The supplied example bills $150,000 and receives $55,000. It still has $85,000 of open principal
and $10,000 held back. The $30,000 advance is fully applied across the two invoices.

`rch exec --job -- python3 -I e2e/stand_cash_fa.py --contract-controls` checks this example
against the pinned FrankenAccounting reference crate in a separate temporary source export.
It compares both gross sides of the advance even though the remaining credit is zero.
It also checks the source dates and invoice assignments, which can change without moving
a single column total. These are synthetic controls. No book is opened and no journal entry
is proposed.

`invoice_deliveries` connects accepted custody exits to that replay. It reads each delivered lot's exact product,
quantity and date from the immutable custody state, checks the supplied contract/outlet association, and generates
invoice events. Prior delivery invoices must join accepted exits in the same retained history; a parent lot
cannot be billed separately and then billed again through its split children. Active, rejected and disposed
stock cannot supply new delivery invoices. Cash still requires an explicit receipt. Duplicate protection covers
the supplied history; persistent protection across contracts needs the future ledger integration.

The [valuation kernel](../../crates/fforest-market/src/value/CONTRACT.md) evaluates an explicitly supplied recurring cash-flow
schedule at a positive annual discount rate. It computes land expectation value, ranks alternatives before rounding,
retains exact ties, and solves the terminal cash adjustment needed to match another rotation. Annual carry must be
explicitly included or excluded. A supplied denominator retains its admitted physical unit and measurement identity,
so cash per acre, cash per hectare and whole-property cash cannot silently become comparable. Results bind the cash
schedule, rate, economic basis and evidence references. StandingRotation prices each planted age and separates the
cash earned during a projection from the value of the forest remaining at the horizon. The valuation example reproduces
the plan’s 100,000-acre, 30-year comparison of pay-as-cut and capacity-limited delivered sales from supplied prices,
costs and yields.

The [dated-cash DCF kernel](../../crates/fforest-market/src/value/dcf.rs) extends valuation to actual settlement dates,
supplied scenario cash and explicit horizon continuation marks. Contract imports retain receipts and replay
availability, including when no payment has occurred. Declared rights scopes prevent a disposal from also
receiving continuation value; missing scopes remain an explicit partial value. Cash, rates and marks must be
available at the knowledge date, with scenario draws and carry treatment consistent throughout. Combined signed
cash rounds once after certified discounting. The example values the same $100,000 receipt at $100,000 today
or $99,201.18 after 60 days at a supplied 5% annual rate. This is a conditional calculation, not an admitted appraisal.

`CashSet::merge_checked` joins admitted contract receipts and explicit scenario expenses while retaining every
original source, currency scale, scenario draw, evidence limit and availability time, even for zero-cash holds.
Nested unions cannot repeat a contract snapshot, payment occurrence or expense contribution. Equal amounts from
distinct receipts still add. Alternative projections of the same physical wood conflict, and projected sale
proceeds cannot be mixed with actual contract payments without a separate disjoint-contribution proof.
Missing terminal inventory value remains explicit after aggregation.

The owner-capture bridge now carries a physical improvement through its declared party allocation to owner
receipts and six explicit cost/risk categories. Checked S0 `ValueBridge` records conserve total surplus and
owner cash exactly; pure transfers add no surplus. `capture_value` can calculate unit savings against an exact
quantity, allocate a supplied share without losing rounding cents, and import actual receipt differences from
contract histories. The plan's $3/t saving on 100,000 tonnes produces $300,000 of surplus but owner net values
of $0 under fixed stumpage, $75,000 under the supplied sharing contract, and $225,000 under delivered sale.
Unpaid allocations stay separate from receipts, and physical and capture evidence retain separate limits.

`project_regime_cash` connects a compiled physical trajectory to dated scenario owner proceeds. Every
nonzero removal must match its immutable merchandising report, and every cohort must use the same admitted
stand acreage. The bridge prices already expanded selected product quantities once using explicit owner
rates; bucking netbacks and waste are not treated as owner receipts. Every scheduled action needs an explicit
cost, including zero, and included carry covers every physical interval plus any payment tail. Declared
installments conserve each rounded sale amount exactly. The resulting cash set feeds DCF with retained
knowledge dates, source evidence and a frozen currency scale; ownership, actual payments and terminal value
remain explicit inputs or separate evidence.

The [harvest-timing kernel](../../crates/fforest-market/src/value/timing.rs) compares cutting now with holding under
explicitly supplied prices, yields, carry and bare-land continuation. Its one-step calculation reproduces the
plan's $20.91/tonne break-even price. A sparse finite-state solver chooses a contingent cutting policy and compares
it with every fixed cutting age on the identical price law, retaining exact ties before display rounding. In the
synthetic three-age example, waiting for observed prices is worth $17.50/acre versus $15/acre for the strongest
fixed-age choice. Future realized prices never enter an earlier decision. A martingale check describes the supplied
law; fixed continuation can still create option value. These are exact conditional calculations on a supplied finite
law, marked `NotCalibrated`; continuous-price enclosures and operational harvest authority remain separate work.

The [harvest-path evaluator](../../crates/fforest-market/src/value/timing/path.rs) now executes that policy against a
complete supplied price path, comparing it with a fixed cutting age chosen before future prices are observed.
It returns dated harvest and carry cash, a separate exact continuation mark, and both expected and realized gains.
Calendar dates must match the solver's annual discount convention. Its DCF bridge retains explicit cash-rounding
records and the resulting valuation difference, preserving per-acre support and the full replay's knowledge date.

`replay_price_policies` now runs declared hold/cut/threshold policies on one common, identity-keyed price path
and carries each decision through settlement and DCF. Decisions use only quotes released by that date; late
older reports cannot replace a newer visible quote, and missing quotes cause threshold rules to hold. The
existing exact one-step timing crossing can drive the rule without display rounding. Settlement multiplies
the unrounded price by admitted yield, then rounds cash once, with explicit cutting costs, holding intervals,
payment delays and disjoint residual rights. The opening monetary price stays exact, including in a
zero-volatility martingale. The example compares two policies across all four supplied price families.
This is a conditional author replay with full diagnostics; calibrated optimization and a sealed agent runtime
remain separate work.

The [forecast scoring kernel](../../crates/fforest-verify/CONTRACT.md) admits finite predictive laws with exact probabilities
and provides CRPS, Brier and interval scores, randomized PIT and central coverage checks. Auction scores combine the
published status with the conditional normalized price. Unpublished results remain Missing; outcomes outside the
registered status roster remain Void. Neither becomes a zero loss. Missing-result score bounds use the full frozen
outcome domain. The scorer does not register forecasts, authenticate resolution evidence or issue calibration flags.

For paired comparisons, `ForecastRaceUnit` freezes candidate and baseline predictions, forecast IDs and
weights before resolution. It scores each observed binary outcome with Brier loss or each scalar outcome
with finite-law CRPS on the registered support. Missing, void and redacted slots stay in the denominator
and receive the worst registered difference. The result includes their separate counts, the weighted
mean loss difference and the bounded input for one race update. [Forecast scoring contract](../../crates/fforest-verify/CONTRACT.md)

Forestry `PairwiseRace` now folds those score units into an ordered one-sided betting process. `BlockPair` monitors
coverage with separate up/down arms and exact weighted block rosters; missing, void and redacted observations contribute
zero to both arms without leaving the denominator. Both retain the first numerical threshold crossing, reject repeated
or skipped update ordinals, and commit only complete successful folds. Canonical `NullContract` records bind the supplied
null and explicit caller proof admission. Diagnostic paths remain diagnostic, and caller admission is not proof verification
or a calibration certificate. The `monitors_probe` example connects raw binary forecasts and supplied coverage histories
to these monitor APIs.

The forestry drift monitor ranks each new residual against the complete preceding stream and randomizes over the
full tie range. It tracks conservative two-arm wealth bounds, retains the random words and rank audit needed for
replay, and rejects changed context or draw material. Deterministic fixture replay also verifies the keyed Philox
stream. Missing observations retain their ordinals and cannot silently preserve proof-backed status without an
explicitly admitted selection proof. Numerical crossings and caller-admitted historical crossings remain distinct;
full proof authentication and atomic settlement publication belong to the driver.
