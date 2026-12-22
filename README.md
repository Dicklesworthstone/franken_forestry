# FrankenForestry

A bottom-up timberland-management simulation and an adversarial AI-agent gym being built in Rust, on [asupersync](https://github.com/Dicklesworthstone/asupersync), the franken
suite, [FrankenSim](https://github.com/Dicklesworthstone/frankensim) and its materials database, matdb.

The [timberland field guide](docs/timberland/README.md) covers 629 US reporting
areas and a [detailed study of 1,357 public activities](#inspect-the-offline-field-atlas)
in Texas and Louisiana. Follow a point through eight aerial campaigns, inspect
measured returns in a cross-section and look up its annual classifications.

The [project website](https://franken-forestry.com/) lets you compare timber bids,
check a mill statement and explore two laser surveys of a Sabine thinning.
[Build the site locally](web/README.md) to run the examples against this checkout.

## Quick start

Compare the offers on your own timber. You need Python 3.9 or later and nothing else.
It runs offline and your numbers stay in a folder you choose.

```bash
git clone https://github.com/Dicklesworthstone/franken_forestry
cd franken_forestry
python3 tools/timber_sale --new my-sale
```

It asks for your cash, the tons to be cut and each buyer's terms, then tells you which
offer leaves the most after logging, hauling and fees.

```text
Take Ridge. It leaves you $116,979.50 on average.
That is $13,479.50 more than Oak, the next bid you can fund.
At worst it leaves $77,074.00.
```

Run `python3 tools/timber_sale` for the other questions it answers, such as whether
the mill paid for every load, which mill each truck should go to and whether a loan is worth
taking. Each comes with a command that works on the example files.

> **M0 foundations are in progress.** The workspace supports exact quantities and money,
> certified discounting, edition-aware measurements, temporal queries, publication snapshots, checked conversion-card
> execution, durable content-addressed storage and journals, anchored projections, evidence composition, exact negative-survey inference,
> scoped causal effects and exact inventory transitions. Decision kernels cover seasonal road routing, haul
> economics, fleet throughput, capacity-constrained wood allocation, exact cut-pattern optimization, timber
> custody with conservation checks, cohort-age degradation, exact market clearing, recurring-rotation valuation
> and finite-law forecast scoring. The `fforest` CLI includes read-only ledger and CAS inspection
> and can project a supplied Sim stand, compile its regime and explain the saved result after restart.
> To [compare timber bids on your own tract](#which-timber-bid-leaves-the-most-cash),
> edit three CSVs and run the offline Sim calculator with Python.
> Check [whether financing a better offer pays](#does-it-pay-to-finance-the-cut)
> after the lender's fee and interest.
> A buyer can [find a ceiling for a standing timber offer](#how-much-can-a-buyer-pay-for-the-standing-cut)
> under a profit floor and a loss limit.
> With multiple offers, [choose which tracts to buy](#which-tracts-can-i-buy-together)
> and [set a walk-away price for each seller](#when-should-i-walk-away-from-an-asking-price)
> under one cash balance, crew calendar and set of mill quotas.
> [Price separate destinations for sawlogs and pulpwood](#should-i-send-pulpwood-to-a-different-mill)
> before bidding on the timber.
> [Check whether the same purchases can ship if a mill closes](#what-if-a-mill-closes-after-i-buy-the-timber)
> and [price a reservation for extra mill capacity](#what-is-extra-mill-capacity-worth)
> before committing to a loan.
> [Compare a pay-as-cut offer with a fixed purchase](#can-a-pay-as-cut-offer-work-for-both-sides)
> and check what the landowner would receive.
> If the mills accept split deliveries, [choose a destination for each truck](#which-loads-should-go-to-each-mill)
> and see what one more intake slot would earn.
> Reuse the bid to [check the buyer's statement against scale tickets](#did-the-buyer-credit-every-load).
> [Reconcile partial payments and see which invoices to follow up](#what-is-still-owed-on-the-last-cut).
> [Find deliveries missing from the invoices](#which-deliveries-never-made-it-onto-a-bill) across all mills.
> [Apply a corrected statement](#what-changes-when-a-mill-corrects-an-invoice) and see which trucks it can fund.
> [Check logging and hauling bills](#did-i-get-charged-twice-for-the-same-truck) before paying contractors.
> [Reconcile landowner balances](#how-much-is-still-open-on-each-timber-purchase)
> against accepted scale, advances and outstanding checks.
> [Compare what each mill earns with what has cleared](#does-the-cash-from-each-mill-cover-the-work)
> and see which invoices could cover a shortfall.
> [Check whether the job made money after buying the timber](#did-the-job-make-money-after-buying-the-timber)
> and identify losses by tract.
> [Choose the next loads to cut, reroute or hold](#which-loads-should-i-cut-with-the-cash-i-have)
> after reserving the cost of harvesting, hauling and buying that wood.
> [Resume a dispatch after trucks reach the mill](#what-is-left-to-ship-after-the-first-tickets-arrive)
> using accepted scale to update mill slots and remove delivered loads.
> [Find another mill for a rejected load](#what-if-a-mill-turns-a-truck-away)
> while keeping the failed trip in the job costs.
> [Revise the instructions the crew actually has](#what-if-the-crew-already-has-a-revised-list)
> or [resume a financed dispatch](#can-i-resume-a-financed-dispatch) from a saved decision.
> [Keep the same trucks moving if a payment comes back](#what-if-a-cleared-payment-comes-back)
> and see what that protection costs.
> [Find the smallest collection that improves the next shift](#which-invoices-could-fund-a-better-shift)
> when a buyer is near its credit limit.
> [Check whether the loan still clears if a mill pays late](#will-the-mills-pay-in-time-to-repay-the-draw)
> and see how the choice changes.
> [Fund two payouts from one shift](#can-the-shift-cover-two-payouts) and check the cash left after each.
> [Find how many extra days to ask for](#how-many-extra-days-should-i-ask-for) and which invoices would shorten the wait.
> [Find how much to collect to earn a target after loan costs](#how-much-must-clear-to-earn-a-target-after-financing).
> [Test a delay across every mill paid by the same buyer](#what-if-one-buyer-pays-several-mills-late).
> [Plan around a partial payment](#what-if-the-buyer-can-only-pay-part-of-the-bill).
> Then [see which payment makes a better route possible](#what-can-ship-before-the-buyer-pays)
> and [reserve credit for unbilled trucks](#does-the-route-still-fit-after-checking-tickets).
> The [stand comparison](#what-is-the-remaining-stand-worth) prices removals and remaining timber
> separately and finds the prices at which the preferred treatment changes.
> The [cruise comparison](#how-often-does-harvesting-beat-holding) follows the same
> possible forests through both decisions and measures how often each earns more.
> It also shows [which sawlog offer changes the decision](#what-sawlog-offer-would-change-the-decision).
> You can [price a volume check](#what-is-a-volume-check-worth-before-harvest)
> and decide [when a second check is worth buying](#when-should-i-buy-a-second-volume-check)
> within a fixed budget per acre.
> The [property comparison](#how-does-thinning-compare-with-holding-across-the-property)
> applies those prices across all mapped stands and reports the difference in total cents.
> You can [compare capacity offers](#which-capacity-offer-should-i-take) against the cash
> available before timber sales and [replan after paying the fee](#what-if-i-already-paid-for-capacity)
> if crew costs change.
> [Choose capacity before the crew rate is known](#what-should-i-book-before-i-know-the-crew-rate)
> and see how much it helps to leave the stand assignments open.
> Find the [lowest quote that beats retaining the sawlogs](#what-price-makes-cutting-sawlogs-worthwhile)
> or [reaches a property value target](#what-quote-reaches-a-specific-property-value).
> Several commands write to the store. The [episode value example](crates/fforest-cli/examples/episode_value.rs)
> can now [compare harvesting and replanting with holding](#compare-harvesting-with-holding)
> at a supplied price, including both payments and the ending forest. You can
> [clear the cut against a mill bid](#how-much-of-the-cut-will-the-mill-buy)
> and [find the lowest bid that covers payment delays and price pressure](#what-bid-covers-both-price-pressure-and-late-payment).
> Calibrated growth,
> network clearing, runtime admission and sealed policy confirmation remain open. See the
> [delivery review](planning/TODO.md#delivery-review-2026-12-17) for the evidence and limits.
> The first open data decision is whether the public remeasurement and price records
> support Sabine Pine. [Count provisional FIADB visits](#how-many-planted-loblolly-visits-are-in-one-fiadb-evaluation)
> on a supplied SQLite snapshot, then [measure growth pairs by region](#how-many-of-those-visits-support-growth).
> The [offline rehearsal](e2e/wedge_rehearsal.py) uses synthetic inputs.
> The reviewed plan and [br](https://github.com/Dicklesworthstone/beads_rust) beads define
> the remaining work. Formal milestone and bead completion still require their full
> acceptance evidence (§0.4).

## The problem it takes on

A timberland company manages biological, market, physical and institutional uncertainty across 25–60-year
rotations. Its decisions run from site preparation and planting through thinning, harvest timing, merchandising,
sale formats, haul, mills, wood-basket markets, disturbance, carbon, regulation and the company's own accounts.
FrankenForestry asks whether an AI agent can do that job end to end, in simulation and in shadow mode, without being
fooled.

The hard part is the feedback loop. A gym needs fast, repeatable scoring, but a forest's truth arrives over decades.
A simulator gives fast feedback, and then the simulator becomes the thing agents learn to exploit; its growth and
price models are only estimates. An honest system marks most 30-year forecasts *Indeterminate*, yet an owner has to
decide every year.

The plan resolves this with three mechanisms:

1. **Sealed worlds and paired confirmation (§27).** A frozen policy is scored in a paired `ConfirmationRequest`
   against a strong baseline slate. The worlds are sealed misspecification families, and α is spent per request as
   α_i = α/[i(i+1)]. No score is reported on a world the agent could have tuned against.
2. **Prospective resolution where the world allows it (§10).** Forecasts are registered before their resolution
   data exist. They are scored against public timber auctions, FIA plot remeasurements, disturbance products and
   price reports. Long-horizon yield, catastrophe tails, land expectation value and carbon additionality stay
   model-relative or Indeterminate by design.
3. **Authority bounded by resolution time (§28).** Standing mandates cover only actions that resolve inside their
   review window. Slow decisions go through a ratified `PlanOfRecord`, and signature acts stay with a human, one
   effect at a time.

## Flagships and the wedge

| Flagship | What it exercises |
|---|---|
| **FS-1** Southern pine plantation | About 100,000 acres of loblolly pine in one Gulf South wood basket with competing sawmills, pulp/OSB and chip markets, over 30 simulated years: regeneration, thinning, final harvest, merchandising, sale forms, haul, roads, HBU land sales, a carbon option |
| **FS-2** Pacific Northwest / coastal BC | Douglas-fir–western hemlock on steep ground (cable logging), riparian and wildlife rules, export-log markets, fire and windthrow, plus a BC Crown-tenure variant (allowable annual cut, stumpage appraisal, First Nations consultation) |
| **FS-3** Timberland company | A REIT or TIMO portfolio, optionally with mills: acquisitions and dispositions, capital allocation, financing, carbon and HBU strategy, depletion and REIT/TRS tax, investor reporting |

The first planned closed loop (ADR-WEDGE-01) is `Analog-SabinePine-01`, a 10–25k-acre East Texas /
West Louisiana loblolly micro-gym. Its proposed public inputs include TreeMap 2023 tree lists, FIADB plots,
SSURGO soils, 3DEP terrain and LANDFIRE 2025. The design adds 3–5 synthetic competing mills, three products
and three contract forms, with Texas A&M Forest Service stumpage price reports as the only price calibration
anchor. The data sufficiency check and end-to-end demonstration are still open.

## Using the implemented foundations

The dependency-free [core crate](crates/fforest-core/src/lib.rs) provides these building blocks:

| Module | Available behavior |
|---|---|
| [`time`](crates/fforest-core/src/time.rs) | Full-range microsecond timestamps, exact day counts, temporal evidence stamps, anchor-bounded availability queries, retrospective period queries and exact source/vintage selection |
| [`ids`](crates/fforest-core/src/ids.rs) | Distinct identifier types, checked parsing for 22 CLI prefixes, canonical replay anchors and domain-separated content addresses |
| [`sha256`](crates/fforest-core/src/sha256.rs) | Streaming external-data checksums, distinct from internal BLAKE3 identifiers |
| [`canonical`](crates/fforest-core/src/canonical.rs) | Strict P-8 JSON bytes; typed identifier, time and quantity adapters; exact native integers, quoted wide integers and ES2015 floating-point spellings |
| [`units`](crates/fforest-core/src/units/mod.rs) | Checked rational arithmetic, typed quantities, 21 registered units, exact definitional conversions, explicit moisture conversions and admitted decimal quantities; edition-aware measurement identities, directional card mappings, distribution specifications, exact validity boxes and immutable conversion-card data |
| [`snapshot`](crates/fforest-core/src/snapshot.rs) | Immutable publication metadata, witness-independent snapshot identity, stored and reference-only document references, and canonical provenance bytes |
| [`money`](crates/fforest-core/src/money.rs) | Basis-aware money with admitted accounting-unit scales, all nine signed rounding laws, checked exact arithmetic and certified annual/continuous discounting with replayable proof records |
| [`math`](crates/fforest-core/src/math.rs) | Outward rational logarithm and square-root bounds with explicit precision and exact work limits; no floating-point fallback |
| [`rand`](crates/fforest-core/src/rand.rs) | Identity-keyed, indexed Philox draws and named seed roots; one stand's extra draws do not shift another stand's stream |
| [`kernelctl`](crates/fforest-core/src/kernelctl.rs) | Logical time, declared determinism, replicate/identity key composition, atomic work budgets and cooperative cancellation for pure kernels |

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
The controls are pure library APIs. The [runtime crate](crates/fforest-runtime/CONTRACT.md) now owns a private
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

The [ledger crate](crates/fforest-ledger/CONTRACT.md) provides durable CAS storage, framed append-only journals,
anchored rebuildable projections and read-only verification of committed history and its transitive evidence.
Verification checks referenced bytes; it does not repair missing evidence, certify a storage model, or grant
authority to act.

The [claim crate](crates/fforest-claim/CONTRACT.md) now provides checked evidence meets, semantic interval types,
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

### Which timber bid leaves the most cash?

Start with the [editable example](tools/timber_sale/example). Run from the repo root with Python 3.9+
and the standard library. The calculator reads local files and writes the report to stdout.

```bash
python3 -BI tools/timber_sale tools/timber_sale/example --cash 150000 --target 100000 --cruise-fee 1250
python3 -BI tools/timber_sale tools/timber_sale/example --cash 125000 --target 100000 --cruise-fee 1250
```

In this synthetic sale, the mill's **$232,275 expected gross** leaves **$116,979.50** after
$63,425 logging, $43,025 haul, $4,200 fixed costs and $4,645.50 commission. This is
$13,479.50 more than the fixed standing bid on average. The low-volume case yields only $77,074.
Oak would need to offer **$124,188.96** gross to beat Ridge on mean proceeds at $150,000 cash.

| Bid | Expected net | Lowest net | Chance below $100,000 | Cash needed before payment |
| --- | ---: | ---: | ---: | ---: |
| Ridge, delivered | $116,979.50 | $77,074 | 25% | $140,000 |
| Oak, lump sum | $103,500 | $103,500 | 0% | $1,000 |
| Creek, pay as cut | $102,711.25 | $68,640 | 25% | $1,200 |

At **$125,000 available**, Ridge is $15,000 short in the high case. Oak leads the funded bids.
Creek can beat it by raising its sawlog rate from $32 to **$32.37 per green short ton**.
Each switch moves one price at a time with all other terms unchanged. A higher sale price cannot
pay a bill that comes due before the buyer pays.

With the same $125,000, a $1,250 volume check adds **$6,676.25 in expected net** if all offers
stay open. Choose Oak after a Light reading and Creek after Stocked. Stocked leaves both Base and
High possible, so the owner cannot count on the cheaper Base cut. The check fee comes out of
available cash first. At exactly $140,000 even a one-cent fee rules out Ridge after Stocked,
and the break-even fee falls to zero.

To try your own terms, copy the example folder outside the repository. Edit all three sheets
for one sale, one cut and the same payment date. Keep headers and case-sensitive IDs intact.

- [volumes.csv](tools/timber_sale/example/volumes.csv) has one row per product in each possible
  volume case, with up to three decimal places. Supply explicit zeros. Repeat the probability
  and observable signal on each row of the case. Case percentages must add to 100 counting
  each case once. Use the same signal throughout if a check tells you nothing. Keep products
  together in plausible cases. Separate product percentiles can describe an impossible cut.
- [bids.csv](tools/timber_sale/example/bids.csv) specifies one bid per row. Only `lump` takes
  a fixed gross price. Fixed costs are paid once upfront. Commission is a percent of gross
  deducted at payment. Use USD and percentages to two decimal places, without symbols.
- [rates.csv](tools/timber_sale/example/rates.csv) gives each product's price, logging and haul
  per stated unit for every `delivered` and `pay_as_cut` bid. Set logging and haul to zero
  for pay-as-cut, where the buyer bears them. Use identical units and scale rules for the same
  product everywhere. No conversions are inferred.

Add `--json` for the individual product calculations. Line amounts and the commission on gross
round to nearest cent, ties to even. Ranking uses the unrounded weighted sum of case nets.
Divide `cent_bp` values by 10,000 to obtain expected cents. All exact winners appear.
`--target` measures downside only. `--cash` must cover all upfront costs in every possible case
at the time of the decision. The optional check fee and target default to zero.

This offline Sim comparison assumes full sale and collection with unchanged terms. It excludes
financing, taxes, legal constraints, payment delays and the value of keeping the timber.
Its user-supplied scenarios have no field calibration or ledger admission.


### Does it pay to finance the cut?

At $125,000 available, the [cash comparison](#which-timber-bid-leaves-the-most-cash)
rules out the highest paying mill. The seller needs $140,000 in the high-volume case.
Try the same sale with four competing credit lines.

```bash
python3 -BI tools/timber_sale tools/timber_sale/example --cash 125000 --finance --target 100000
```

Ridge with Bridge financing earns **$116,410.39 expected net**, $12,910.39 more than
Oak's $103,500 cash alternative. There is a tradeoff. In the low-volume case, the seller
takes home **$76,574**, or $26,926 less than Oak. A fixed offer of **$123,589.89** gross
would put Oak ahead on expected proceeds after its costs and commission.

| Credit offer for Ridge | What happens in the high-volume case |
| --- | --- |
| Lean | The $15,000 limit covers the original gap. A $1 signing fee leaves a $1 shortfall. |
| Quick | $15,116.87 is due on day 10. The first collection arrives on day 30. |
| Bridge | The seller draws $15,500 and pays $276.44 interest. The debt clears on day 75. |
| Harvest | Lower interest, but the $1,600 fee applies even if the seller never draws. |

For Bridge, day 30 brings in $7,301 after commission. Of that, $152.88 pays interest
and $7,148.12 reduces principal. The remaining $8,351.88 accrues $123.56 more interest
through day 75. The $500 signing fee applies in all three cases. The buyer and facility
must be selected before the volume is known.

In your copy of the example, edit two more sheets alongside the sale bids and volumes.

- [credit.csv](tools/timber_sale/example/credit.csv) gives each line's principal limit, annual
  percentage, upfront fee and last repayment day. `Cash` is reserved for the no-credit option.
  A header alone permits only cash. The fee comes from available cash before the bill is funded.
- [payments.csv](tools/timber_sale/example/payments.csv) gives the share collected by day for
  each bid. Enter a separate percentage for each installment, totaling 100% per bid. Day 0
  collections follow the upfront outlay. Shares apply to proceeds after commission. Cumulative
  rounding to cents preserves the invoice total.

The tool uses all available cash before drawing. It calculates simple interest on outstanding
principal using actual elapsed days divided by 365, rounding to cents at each positive collection
and at maturity. Receipts cover interest, then principal, then the owner. There is no interest
on unpaid interest. A maturity shortfall disqualifies the whole combination even if cash arrives
the next day. The fee ceiling is the largest signing fee that keeps every case funded and expected
net at least as high as the best cash-only offer. It includes the extra borrowing that fee requires.

Add `--json` to see every facility, including idle lines with fees, and the per-case repayment
history. Exit 1 means no combination can fund the cut and clear its debt in all cases.
Results are nominal dollars under the supplied Sim schedule. They omit time value on the
owner's cash, taxes, other debt, loan covenants, buyer defaults and any extra cruise.


### How much can a buyer pay for the standing cut?

Suppose you buy standing timber for a lump sum and deliver the wood to Ridge.
The seller asks $110,000. You have $125,000 available, need at least $10,000
in expected profit and can absorb at most $25,000 of loss in any supplied case.

```bash
python3 -BI tools/timber_sale tools/timber_sale/example --cash 125000 --buy Ridge \
  --ask 110000 --min-profit 10000 --max-loss 25000
```

The [example](tools/timber_sale/example) gives a ceiling of **$99,457.99** with the
Harvest line, **$10,542.01 below the ask**. The low-volume case sets the limit.
An extra penny violates it even though the expected profit still clears $10,000.

| Standing cut price | Expected profit | Low-volume outcome | Peak loan draw |
| --- | ---: | ---: | ---: |
| $110,000.00 asking price | $3,636.20 | −$35,737.83 | $126,600.00 |
| $99,457.99 ceiling | $14,374.04 | −$25,000.00 | $116,057.99 |

The operator pays the purchase price once at opening, in addition to the selected
delivered bid's fixed, logging and haul costs. Use the buyer's costs, commission,
[credit lines and collection schedule](#does-it-pay-to-finance-the-cut). The
`--buy` argument identifies the downstream delivered offer. Other quoted bids are
alternatives and never add to the buyer's receipts. The calculation excludes land
value, resale optionality, taxes and unmodeled losses.

Each facility must cover every case and clear by maturity. The tool tests the
unrounded weighted profit and the worst case separately. It reports the highest
price that meets both conditions, all tied lines and what breaks at the next cent.
For sensitivity, change only `--max-loss` to `40000`. The expected-profit floor
then binds at $103,752.25.

Add `--json` for the repayment history at the ask, at each ceiling and at the
first failed price. Check `qualifying_at_ask` to see whether the asking price
passes. Exit 0 means at least one price qualifies, which can be below the ask.
Exit 1 means no option qualifies even at zero. Exit 2 flags invalid inputs.
The result is conditional on the supplied cases and payment promises.


### Which tracts can I buy together?

Longleaf earns the most as a single purchase. It also occupies 65 of the available
80 crew days. Passing on Longleaf leaves time to buy both Creek and Hill, raising
expected profit by **$31,669.20** in this [example](tools/timber_sale/portfolio_example).

```bash
book=tools/timber_sale/portfolio_example
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000
```

| Choice at the sellers' asking prices | Funding | Expected profit |
| --- | --- | ---: |
| Creek to Ridge | Cash only | $52,864.50 |
| Longleaf to Ridge | Bridge | $54,281.98 |
| Creek to Ridge and Hill to Fork | Short | $85,951.18 |

The pair costs $189,000 before harvesting and delivery. It uses 77 crew days and
draws at most $74,600. Fork pays half on day 20, enough to repay Short before
day 30. Change that first payment to day 31 in a private copy to see the financing
change. Reducing `--crew-days` to 76 sends the crew to Longleaf instead.

To compare your own standing cuts for one operating window, copy the folder and edit
the following files.

* [tracts.csv](tools/timber_sale/portfolio_example/tracts.csv) names the portfolio
  in `sale` and gives each tract's folder name, asking price and whole crew days.
  Use one row per distinct cut. The cuts must be available together and must not overlap.
* Each [tract folder](tools/timber_sale/portfolio_example/Creek) contains the existing
  `volumes.csv`, `bids.csv`, `rates.csv` and `payments.csv`. Its sale ID must equal
  the folder name. Use delivered bids for potential outlets. Fixed costs apply once
  per selected tract. All folders must use the same joint case names and probabilities.
  A case is one possible world across the whole property. Enter the volume each tract
  would actually have in that world. No independence assumption is made.
* [mill_limits.csv](tools/timber_sale/portfolio_example/mill_limits.csv) sets one
  capacity for each mill and grade in its declared unit. Keep the same mill ID across
  tracts sharing a quota. The combined volume must fit in every joint case.
* [credit.csv](tools/timber_sale/portfolio_example/credit.csv) at the top level is the
  only loan menu used. Keep just the header for cash only. The portfolio pays one
  facility fee and all purchase and operating costs before pooling dated receipts
  after commission. A later payment cannot undo a missed maturity.

The tool commits to one outlet per chosen tract and one financing choice before
volumes are known. It maximizes unrounded mean profit subject to the loss limit
in every case. On ties it favors a higher worst outcome, less borrowing, fewer
crew days and fewer purchases, then uses stable names. Passing earns zero.
Use `--json` for costs, payments, loan history, quota use and rejected plan counts.
Exit 0 includes passing. Exit 2 indicates invalid input or a search exceeding
500,000 nonempty assignment, facility and case combinations before pruning.
This nominal, pretax Sim comparison assumes full payment and transferable pooled
funds. It checks aggregate crew days only. It cannot validate rights, loan approval,
road access, actual calendars or default risk.


### Should I send pulpwood to a different mill?

In the Winter example, Fiber will take pulpwood for $42 per green short ton and
pay on day 15. Send both tracts' pulpwood there, Creek sawlogs to Ridge and Hill
sawlogs to Fork. This raises mean profit by **$35,567.91** before any additional
sorting fee. The high-volume case uses all 3,750 tons of Fiber's quota. Its first
payment covers the $75,300 draw on the Short facility.

```bash
book=tools/timber_sale/portfolio_example
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --split-products
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --split-products --cover-closures
```

| Requirement | One mill per tract | Sorting allowed | Mean gain before extra sorting cost |
| --- | ---: | ---: | ---: |
| Normal operation | $85,951.18 | $121,519.10 | $35,567.91 |
| Can reroute after any single closure | $43,839.25 | $68,439.50 | $24,600.25 |

Gains use unrounded expected profit. With closure protection the buyer takes
only Creek. If Fiber closes, Ridge takes both products. If Ridge closes,
Fork takes the sawlogs while Fiber still takes the pulpwood.

Use `--split-products` only if **all** delivered offers in the tract folders
allow separate products on the stated terms. Each tract's entire volume of a
product goes to one mill in every joint volume case. The tool charges the ask
and crew days once per purchase. Each selected tract and mill pair incurs one
setup charge even in a zero-volume case. Commission and installments apply to
the combined products on that contract. Mill limits still span all tracts.

Optionally list separate mills accepting only a subset of the products in
[specialty.csv](tools/timber_sale/portfolio_example/specialty.csv). Use a new
mill ID and one row per eligible tract, mill and product. Repeat the same
unit and shared capacity for the same mill and product. Repeat its setup,
commission and single payment day within each tract. Keep full-tract offers
in the original sheets. Omit the specialty file to sort among existing mills.
The ordinary command ignores this file.

Add `--quotes` for seller ceilings or `--reserve-quota` for a capacity comparison.
Use `--json` to see each contract's costs, commission and receipt dates. This
estimates the value of sorting before purchase. Check physical access and
truck availability separately.


#### How much can I pay the sorting contractor?

Try a single $10,000 upfront fee for access to the split routes throughout the
operating window. The comparison keeps seller asks and mill quotas fixed.

```bash
book=tools/timber_sale/portfolio_example
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --split-products --sorting-fee 10000
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --split-products --sorting-fee 10000 --cover-closures --routes-csv > routes.csv
```

| Policy | Mean profit at $10,000 | Gain over one mill per tract | Highest fee that improves mean profit |
| --- | ---: | ---: | ---: |
| Normal operations | $111,500.33 | $25,549.14 | $34,700.00 |
| Any one mill may close | $58,439.50 | $14,600.25 | $19,997.49 |

At $34,700 the Short loan reaches its $110,000 limit. A cent more forces the
pair onto Bridge and leaves it $153.32 behind the whole-tract alternative.
With closure protection the buyer takes Creek at $10,000 but switches to Hill
at the fee ceiling. At $19,997.50 sorting Hill only ties the unsplit alternative.
The comparison declines ties. It charges the fee once from cash and retests
every loan and purchase at the first refused cent, including backup deliveries.
Use `--json` for the underlying cases. Run seller and capacity quotes separately.

`--routes-csv` exports the **chosen** purchase. A declined package leaves the
original routes and no package charge. Passing on all tracts gives just the
header. For each scenario, filter to **one** `closed_mill` (blank for normal
operations) and **one** volume `case` before adding any amounts. The rows are
alternative outcomes of the same purchase.

* Sum `quantity` by mill, product and unit to check intake. `contract_receipts_day_usd`
  lists each payment day and amount after commission on the first row of its contract.
* Sum `net_usd` across the chosen scenario for profit. Setup and commission appear
  once per contract, purchase and days once per tract, and loan and package charges
  once per scenario. A single row therefore cannot measure a product's margin.
  Borrowed principal appears in `draw_usd` and contributes no profit.


### What if a mill closes after I buy the timber?

The $189,000 Creek and Hill purchase above needs both mills. Neither has room for
the combined high volume on its own. To require a backup, run the same comparison
with `--cover-closures`.

```bash
python3 -BI tools/timber_sale tools/timber_sale/portfolio_example --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --cover-closures
```

The buyer can take Hill for $85,000 in cash and plan on Ridge. Mean profit is
$43,839.25 with both mills open. If Ridge closes, send Hill to Fork. The worst
supplied case still earns $3,912. Creek alone would earn more normally, but the
low case at Fork loses $22,478. At a $20,000 loss limit Creek needs better terms.

The $42,111.94 difference in normal mean profit measures what the buyer gives
up to require a backup. There is no assumed probability of a mill closing.
The calculator fixes the purchases and credit agreement first. It then picks the
highest mean route for normal operation and for each single closure, with the same
volume probabilities. Each route must handle every volume case, repay the loan
on time and respect the loss limit. Only closures of mills on the normal route
need a different plan. The same checks apply to the single-tract and cash comparisons.

Use `--json` to inspect `ordinary.uncovered`, the winning `best.fallbacks` by
closed mill and each repayment calendar. Funding counts here refer to purchase
sets and facilities. A reroute assumes the closure is known before volumes,
operating costs and draws, with the alternate terms and capacity still available.
Confirm those terms with the mills. This scenario excludes work already in progress,
simultaneous closures and buyer nonpayment.


### Can a pay-as-cut offer work for both sides?

Keep the same $20,000 loss limit and backup requirement. Try paying Creek
$25 per green short ton of sawlogs and $8 per green short ton of pulpwood
with a $94,000 guaranteed minimum for the whole tract.

```bash
book=tools/timber_sale/portfolio_example
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --cover-closures --stumpage
```

| Purchase | Mean profit with both mills open | Worst profit including a closure |
| --- | ---: | ---: |
| Hill at its fixed ask | $43,839.25 | $3,912 |
| Creek paid as cut | $51,864.50 | −$12,478 |

Creek now qualifies. The buyer gains **$8,025.25** in mean profit while
accepting more risk if Ridge closes. The landowner receives $94,000,
$103,700 or $118,600 depending on the harvest. That averages $105,000,
$1,000 above the fixed ask, but the low case pays $10,000 less. Confirm
the scale, the seller's willingness to share that risk and the backup outlet.
With `--max-loss 0` the buyer keeps Hill.

Edit [stumpage.csv](tools/timber_sale/portfolio_example/stumpage.csv) to add
one optional offer per tract. Use the portfolio sale ID, the tract name
and every product with its exact unit from that tract. Repeat the same
`minimum_usd` on each row. Extend each rate by the case quantity and round
to cents, ties to even. Pay the larger of the total and the minimum once,
even if the harvest is zero. Omitted tracts retain only their fixed asks.

The calculator chooses one agreement per purchase before seeing volumes
or closures. It funds the entire case payment before any mill receipts,
so it assumes no credit from the seller. Add `--split-products` to compare
separate outlets or `--routes-csv` to reconcile purchases by case and closure.
`--json` includes every proposed payment and the chosen agreements in
`best.seller_payments`. Run sorting fee and quota fee comparisons separately.


#### How much can I guarantee the landowner?

```bash
book=tools/timber_sale/portfolio_example
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --cover-closures --stumpage --quotes
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --cover-closures --stumpage --quotes-csv > guarantees.csv
```

At Creek's supplied rates the two tests overlap from **$90,000 to $101,522**.

* At $90,000 the landowner's mean payment reaches the $104,000 fixed ask.
  A cent less misses by a quarter of a cent in expectation. The buyer
  averages $52,864.50 with both mills open.
* At $101,522 the buyer averages $49,984 and the seller averages $106,880.50.
  If Ridge closes, the low harvest loses exactly $20,000 at Fork. A cent
  more breaks the buyer's limit. With `--max-loss 0` the ceiling drops to
  $81,522, leaving an $8,478 gap between the two guarantees.

The seller test compares expected gross payments only. The buyer test
requires at least the mean profit of the best alternative, including that
tract's fixed ask, other offers or passing. Ties qualify. The comparison
varies one guarantee at a time and keeps other offers at their submitted
terms. Recalculate before combining changes. The selected purchase above
the quotes uses the submitted guarantees.

`gap` gives the distance between the endpoints. `no_bid` means the buyer
cannot compete even at zero guarantee, when the per-unit rates still apply.
The sheet separates the constraint on the winning purchase from all reasons
the next cent fails. Add `--json` for the alternatives, case payments and
backups under `guarantees`. The quote search stops without reporting prices
if it would exceed two million case evaluations.


#### Can I close a gap by paying more for one product?

Try the same negotiation with no loss permitted in any supplied case.

```bash
python3 -BI tools/timber_sale tools/timber_sale/portfolio_example --cash 350000 --portfolio --crew-days 80 --max-loss 0 --cover-closures --stumpage --quotes
```

Keep Creek's guarantee at $81,522. A higher unit price rewards a larger
harvest while the guarantee still determines the low payment. Each row
below changes **one** price per green short ton.

| Sawlogs | Pulpwood | Seller mean | Buyer mean with mills open | Gain over Hill | Worst buyer result including closure |
| ---: | ---: | ---: | ---: | ---: | ---: |
| $25.00 | $9.89 | $104,006.75 | $52,857.75 | $9,018.50 | $0 |
| $25.74 | $8.00 | $104,026.50 | $52,838.00 | $8,998.75 | $0 |

At $9.88 for pulpwood the seller would average $4.50 below the ask. Even
at $9.89 the seller could receive $22,478 less than the fixed ask in a low
harvest. The buyer breaks even in that case if Ridge closes. There is no
allowance for an unexpected cost or missed payment.

For each `gap`, the calculator holds the guarantee at the original buyer
limit and tries the smallest increase to each product price that would
meet the seller's mean. It rechecks all purchasing, financing and delivery
choices, then ranks qualifying changes by buyer profit. It does not search
combinations of rate changes or lower guarantees. Without closure protection
both changes tested at the new buyer limit lose to the fixed-price pair.

The `counter_` columns of `--quotes-csv` show the best qualifying change.
Use `--json` for each price and its checks under `guarantees` → tract →
`counteroffers`. To replay a proposal, edit that rate and every copy of
the tract minimum in your own `stumpage.csv`, then rerun with `--stumpage`.
The calculator leaves the submitted terms untouched.


### When should I walk away from an asking price?

Longleaf looks profitable at $166,000. Buying it would give up Creek and Hill,
which together earn more. The first command compares each seller against the
best remaining deal. The second exports the negotiation sheet.

```bash
book=tools/timber_sale/portfolio_example
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --quotes
python3 -BI tools/timber_sale "$book" --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --quotes-csv > prices.csv
```

| Tract | Ask | Individual ceiling | Change from ask |
| --- | ---: | ---: | ---: |
| Creek | $104,000 | $135,574.39 | $31,574.39 available |
| Hill | $85,000 | $116,574.39 | $31,574.39 available |
| Longleaf | $166,000 | $135,557.56 | $30,442.44 reduction needed |

**Vary one price at a time.** Creek and Hill compete for the same $31,574.39.
Paying both individual ceilings would spend that margin twice. Edit the asks in
`tracts.csv` together and rerun before combining counteroffers. At the Creek ceiling
the pair could lose $15,148.20 in the low case, compared with a $16,494 profit
at the original asks. The ceiling describes a limit under the supplied assumptions.

For each tract the calculator finds the highest whole cent at which some eligible
plan including that tract matches or beats the best expected profit without it.
It allows the other purchases, mills and financing to change. At its ceiling Longleaf
can use cash, saving the borrowing costs. Paying another cent makes Creek and Hill
more profitable by half a cent in expectation.

The spreadsheet separates the outcome at the ask from the outcome at the ceiling.
It keeps six decimals on expected dollars to show fractional cents. A blank ceiling
means even a free cut cannot compete. A zero ceiling means zero qualifies. Ties on
expected profit qualify even if the ordinary ranking would prefer the alternative
on risk. The final column summarizes why competing plans failed at the tested price.

Add `--json` to `--quotes` for the winning plans, alternative, loan histories and
next-cent checks. The extra search stops without quotes at two million case
evaluations. The ordinary portfolio comparison remains available separately.
No offers are submitted.


#### How much can I pay if I need a second mill?

Add `--cover-closures` to either negotiation command. This reprices the alternatives
as well as the purchase. Both must work if either mill is unavailable.

```bash
python3 -BI tools/timber_sale tools/timber_sale/portfolio_example --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --cover-closures --quotes
```

| Tract | Individual ceiling with cover | What sets the limit |
| --- | ---: | --- |
| Creek | $101,522 | A $2,478 reduction caps the loss at Fork at $20,000. |
| Hill | $108,912 | A cent more breaks the same limit if Ridge closes. |
| Longleaf | No bid | Fork can take 6,000 tons of sawlogs. The high case needs 6,300. |

At $101,522, Creek earns $11,503.25 more in ordinary mean profit than the best
covered alternative, Hill at its original ask. If Ridge closes, Creek goes to
Fork and could lose the full $20,000. A lower price can protect that margin.
No discount fixes Longleaf's missing capacity.

Use `--quotes-csv` in place of `--quotes` for the sheet. The extra columns give
the cover requirement, backup routes, worst profit and peak draw across normal
and backup plans at each ceiling. The blocking constraints summarize all tested
alternatives at the next cent, or at zero for a no-bid result.


### What is extra mill capacity worth?

Suppose the mills will take enough extra volume to let either one handle Creek
and Hill. The fee buys the whole package up front, even if one mill closes.
Try a hypothetical $150 fee with the same $20,000 loss limit.

```bash
python3 -BI tools/timber_sale tools/timber_sale/portfolio_example --cash 350000 --portfolio --crew-days 80 --max-loss 20000 --cover-closures --reserve-quota 150
```

| Winter decision | Normal mean profit | Worst profit including a closure | Peak draw including a closure |
| --- | ---: | ---: | ---: |
| Keep existing quotas and buy Hill | $43,839.25 | $3,912.00 | $0 |
| Pay $150 and buy Creek and Hill with Bridge | $94,865.67 | −$19,971.48 | $110,000 |

The package adds **$51,026.42** in normal mean profit at this price. Deliver both
cuts to Ridge, or both to Fork if Ridge closes. **$178.38 is the last fee that
works.** Try `--reserve-quota 178.39`. With that extra cent, the pair breaches
the loss limit at Fork. The buyer does better keeping the original quotas and
taking Hill alone. Without `--cover-closures`, the comparison starts with both
cuts already purchased on the Short line and the fee limit changes to $8,981.60.

In a private copy, edit [extra_capacity.csv](tools/timber_sale/portfolio_example/extra_capacity.csv).
Use the same sale, mill, grade and unit as `mill_limits.csv`. Enter **additional**
volume to three decimal places or fewer, once per affected mill and grade. Omit
unchanged rows. The report shows the increase required by the chosen routes,
taking the peak across mutually exclusive cases. Confirm the entire package is
available on the quoted terms, including in a disruption.

The reservation and loan fees both come from opening cash. The comparison holds
seller asks fixed, reselects purchases, outlets and credit for each fee and
requires a strict gain over keeping current quotas. A tie means decline.
Use `--json` for the free, quoted, ceiling and next-cent calculations. As with
seller quotes, the extra search stops at two million case evaluations. Run
`--quotes` separately. No contract is made.


### Which loads should go to each mill?

Ridge has four slots. It pays the most for both chip-n-saw and sawlogs.
Taking the first four chip-n-saw trucks uses all four slots to earn an extra
$1.96 per ton over Fork. A sawlog truck earns an extra **$15.68 per ton** at Ridge.
Reserve the four slots for the heaviest sawlog loads and send the chip-n-saw to Fork.

Run the [12-load example](tools/timber_sale/dispatch_example) from the repo root.
The second command produces a spreadsheet with one row per truck.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --dispatch
python3 -BI tools/timber_sale "$sale" --dispatch --dispatch-csv > dispatch.csv
```

Eight destination changes raise the owner's net from $7,766.40 to **$9,172.80** in this
synthetic shift. The new plan needs $6,558.85 upfront, including $465 in fixed costs.
All twelve loads must ship. The tool reassigns the entire batch when capacity changes.

| Change to the optimized plan | Result, before any fee for an extra slot |
| --- | --- |
| One extra Ridge slot | +$376.32 from moving the remaining 24-ton sawlog load |
| One extra Fork or Valley slot | $0 |
| Ridge closes | −$1,559.29 after rerouting and avoiding Ridge's fixed cost |
| Fork closes | At most 11 loads fit |
| Valley closes | At most 10 loads fit |

To try your own shift, copy the example directory outside the repo. Use one landing,
one delivery window and one sale ID throughout. Supply the following four files.

- [bids.csv](tools/timber_sale/dispatch_example/bids.csv) and
  [rates.csv](tools/timber_sale/dispatch_example/rates.csv) follow the bid comparison above.
  Use a delivered bid for each participating mill. Enter per-unit prices, logging and haul
  costs in USD. Include the correct measurement basis in each unit.
- [intake.csv](tools/timber_sale/dispatch_example/intake.csv) lists only mills that accept
  split deliveries. Repeat each mill's shared truck limit in `slots` for every product.
  Enter a separate `product_slots` limit, including zero for excluded grades.
  An extra shared slot leaves the grade limits unchanged.
- [loads.csv](tools/timber_sale/dispatch_example/loads.csv) lists indivisible loads and their
  quantities. Fill `current_bid` for every row or leave the whole column empty. Set `locked`
  to 1 for a truck already committed to its current mill and 0 for a movable one. Locking
  T01 to Ridge in the example reduces the gain by $342.02 and prevents a full plan if Ridge closes.

Use `--json` for the original plan and all scenarios in cents. To export a contingency,
add `--closed Ridge` or `--extra-slot Ridge` to `--dispatch --dispatch-csv`.
The CSV names the scenario. Sum `net_usd` for owner proceeds. Each used mill's setup
fee appears once on its first load in ID order. Gross, commission, logging and haul round
per ticket to the nearest cent, ties to even. Compare actual measured tickets with the
[buyer statement](#did-the-buyer-credit-every-load) separately for each mill.

The solver finds the highest net with whole loads and prefers fewer changes on ties.
It checks combinations of up to eight mills with fixed charges and solves each routing
problem by minimum-cost flow. If the original plan exceeds a limit, the tool reports the
violation and omits the gain. Exit 1 means the requested plan cannot place every truck.
No partial dispatch CSV is issued. Exit 2 flags bad inputs.

This Sim calculation assumes all routes are available, all upfront costs can be funded
and every sale pays in full on the same terms. It does not schedule drivers, check roads,
reserve mill slots or transmit a dispatch.


### Did the buyer credit every load?

The same rate sheet can check a buyer statement for one delivered or pay-as-cut bid.
The example contains five accepted scale tickets and five statement rows.
Both total **$5,559**. Run the first command to see why the statement still needs review.
It deliberately exits **1**. The second reads the correction and exits **0**.

```bash
python3 -BI tools/timber_sale tools/timber_sale/example --audit Ridge
python3 -BI tools/timber_sale tools/timber_sale/example --audit Ridge --statement tools/timber_sale/example/corrected.csv
```

| Ticket | What to check | Difference |
| --- | --- | ---: |
| S-103 | The statement omits 24 tons of pulpwood at $29 | $696 short |
| S-102 | 26 tons of sawlogs at $59 became 25 tons of chip-n-saw at $42 | $484 short |
| S-104 | A higher rate and a $1 arithmetic discrepancy | $25 excess |
| S-999 | No accepted ticket matches this credit | $1,155 unmatched |

The **$1,180 gross shortage** remains visible even though the other two entries offset it.
For S-102, the missing ton accounts for $59. Repricing the remaining 25 tons from sawlog to
chip-n-saw at the agreed rates accounts for $375. The quoted $42 instead of $44 accounts
for the last $50. Each step rounds to cents, so the components add to the ticket difference.

Use the agreed `bids.csv` and `rates.csv` with [tickets.csv](tools/timber_sale/example/tickets.csv)
and [statement.csv](tools/timber_sale/example/statement.csv). No forecast is needed.
Supply a single batch, one accepted line and at most one statement line per ticket ID.
Preserve leading zeros in ticket IDs. A statement with only a header means no loads were credited.
Each statement amount is gross before any commission, costs, taxes, advances or holdbacks.

- Add `--exceptions-csv` for a spreadsheet of disputed rows sorted by absolute dollar amount.
  Amounts are signed cents, positive for shortages. An unmatched credit has no known difference.
  Quantities are thousandths of the named unit. Add `--json` instead for every row and the totals.
- Exit 0 means every ticket and line matched. Exit 1 flags discrepancies, even if money nets
  to zero. Exit 2 means invalid input, including duplicate tickets, mixed sales, conflicting
  units and unpriced products.

The check cannot authenticate tickets, resolve split payments or prove an amount is due.
It does not apply cash or write to a ledger.


### Did I get charged twice for the same truck?

The contractor bills in South80 total **$7,364.78**, exactly what the agreed
rates predict. Two vendors both claim $192 for hauling Ridge ticket 001.
Neither bills for Ridge 007. Comparing totals misses both problems.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --cost-audit 2026-12-15
python3 -BI tools/timber_sale "$sale" --cost-audit 2026-12-15 --exceptions-csv > contractor-review.csv
```

The example flags $250 above terms, including the duplicate, and $200 without
an accepted ticket. Another $450 of work is missing or billed short. Pending
review, reserving the higher amount on each ticket and service gives $7,814.78.
The three bills marked for review also contain valid lines. Their face value
is neither the disputed amount nor an extra cost to add to the reserve.

Use a private copy with `bids.csv`, `rates.csv` and `deliveries.csv` for one sale.
No buyer invoices or forecasts are required. Use two sheets for the contractor bills.

* [cost_bills.csv](tools/timber_sale/dispatch_example/cost_bills.csv) gives the
  vendor, bill identifier, date issued and total of the service lines in USD.
  Each vendor may reuse another vendor's bill number.
* [cost_lines.csv](tools/timber_sale/dispatch_example/cost_lines.csv) gives each
  line a unique ID within its bill. Enter the contractor's actual mill, ticket,
  service (`logging` or `haul`), product, unit, quantity, rate and amount.
  Preserve leading zeros. The detail must sum to the header total.

Supply one charge per mill, ticket and service. The check prices the accepted
quantity at the agreed rate and rounds to cents, ties to even. It flags repeated
charges across vendors even when the amounts offset. Legitimate splits also need
review. Omit taxes, fuel surcharges, flat fees and reversals from both sheets.
Only deliveries and bills through the selected date enter the comparison.

Exit 1 flags exceptions. The CSV lists each affected service once with all bill
references. Exit 0 means the supplied lines agree. Exit 2 rejects invalid data
without exporting a partial list. Use `--json` for all services and bill totals.
The check cannot verify who performed the work or whether a bill has been paid.


### What is still owed on the last cut?

The [dispatch example](tools/timber_sale/dispatch_example) includes earlier invoices from
the same sale. Run the calculation at close of day. Use the second command for a
spreadsheet sorted by the outstanding amount needing follow-up, then days late.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --collections 2026-12-15
python3 -BI tools/timber_sale "$sale" --collections 2026-12-15 --queue-csv > follow-up.csv
```

PineCo has $4,000.01 open, including $500 held until December 20 and $350 disputed.
That leaves $3,150.01 due. A $1,369.21 payment is in transit, leaving **$1,780.80**
for follow-up. That payment clears December 16 and is returned December 18. Rerun
with those dates to see its effect on both the invoice and available credit.

Use a copy of the four sheets below with your own `bids.csv` and `rates.csv`.
Use USD to two decimal places, ISO dates and unique invoice and receipt IDs across
the sale. Keep the header when a sheet has no activity.

- [buyers.csv](tools/timber_sale/dispatch_example/buyers.csv) assigns bids to the buyer
  who owes the money. Repeat a shared limit and outside exposure identically for all
  that buyer's mills. Both count once. Use the limit and outside balance applicable
  to the report date. Exclude invoices already in this batch from `other_open_usd`.
- [invoices.csv](tools/timber_sale/dispatch_example/invoices.csv) starts with the billed
  amount before receipts. Enter separate, nonoverlapping holdback and disputed portions.
  The remainder is principal due on `due`. Supply `holdback_due` only for a nonzero
  holdback with a known release date. A dispute stays out of the collection queue.
- [receipts.csv](tools/timber_sale/dispatch_example/receipts.csv) records money received.
  Leave clearance blank until confirmed. A return cancels the full receipt on that date.
- [applications.csv](tools/timber_sale/dispatch_example/applications.csv) splits a receipt
  across invoice parts (`principal`, `holdback`, `disputed`). Use one row per split.
  A part cannot be allocated twice beyond its value, even while a payment is pending.

Only a cleared and applied amount reduces open exposure. The queue includes payments
in transit in the open amount and excludes them from follow-up. Review any unapplied
amount with the buyer before asking for payment. The CSV repeats this buyer-level
warning on each affected row. Sum only the line amounts. Add `--json` instead for
receipt and invoice details.

This offline Sim replay takes the invoice amounts, dates and clearance status as supplied.
It cannot verify bank records, completeness or payment rights. Use `--audit` separately
to check the underlying scale tickets. No messages or payments are sent.


### Which deliveries never made it onto a bill?

Start from accepted scale tickets. A truck that never made it onto an invoice
cannot appear on an aging report. The [example sale](tools/timber_sale/dispatch_example)
has **$3,128 to investigate** across two mills.

| Mill and ticket | What to check | Gross amount |
| --- | --- | ---: |
| Ridge 007 | 24 tons of sawlogs delivered November 11, still unbilled 34 days later | $1,728 |
| Fork 004 | 25 tons of pulpwood absent from the invoice | $750 |
| Fork 001 | 25 tons of sawlogs billed as pulpwood at $30 instead of $56 | $650 |

Fork also lists ticket 099, a $750 credit with no matching delivery. Check whether
004 and 099 refer to the same truck. The difference between the two grand totals
is $2,378. Neither figure establishes a claim. Invoice F-1 stays out of the collection
queue until reviewed, including its $250 outstanding holdback. The $1,780.80 of
follow-up on the two Ridge invoices remains visible.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --collections 2026-12-15 --reconcile
python3 -BI tools/timber_sale "$sale" --collections 2026-12-15 --reconcile --exceptions-csv > corrections.csv
python3 -BI tools/timber_sale "$sale" --collections 2026-12-15 --reconcile --queue-csv > checked-follow-up.csv
```

All three commands **exit 1** when a ticket needs review, including this example.
Exit 0 means no discrepancies in the supplied records. Exit 2 means invalid input.
Use `--json` for each side of every comparison, buyer totals, invoices and receipt splits.

Add two sheets to a copy of the [collections folder](#what-is-still-owed-on-the-last-cut).
Use the same agreed rates throughout. Preserve leading zeros by importing IDs as text.

* [deliveries.csv](tools/timber_sale/dispatch_example/deliveries.csv) lists each accepted
  delivery with its mill, ticket ID, delivery date, product, unit and quantity.
* [invoice_lines.csv](tools/timber_sale/dispatch_example/invoice_lines.csv) lists each
  billed ticket with the mill, invoice ID, stated product, unit, quantity, rate and gross.
  The lines must sum to the original invoice amount before receipts, holds and disputes.

Ticket IDs can repeat across mills. Each mill can use a ticket only once on each sheet.
Split or consolidated tickets need reconciliation at source. A later invoice leaves
the earlier delivery unbilled until its issue date. The tool checks all input rows,
then reports activity through the cutoff. Ticket errors remain visible after payment.
This comparison cannot establish that the supplied delivery list is complete.


### What changes when a mill corrects an invoice?

A new statement can release money already in the bank. In the South80
example, Union paid $2,750 against Fork invoice F-1. The payment cleared,
but two ticket errors kept that money out of the next shift.

| Statement in force | F-1 billed | Open | Usable from F-1 | Union credit left |
|---|---:|---:|---:|---:|
| December 15, original | $3,000 | $250 | $0 | $13,800 |
| December 16, Fork-A fixes 099 to 004 | $3,000 | $250 | $0 | $14,550 |
| December 17, Fork-B bills 001 as sawlogs | $3,650 | $900 | $2,750 | $14,550 |

Fork-A resolves the missing $750 delivery. The wrong product still
holds the whole invoice for review. Fork-B moves the remaining $650
shortfall from the delivery reserve into open principal. That leaves
Union's credit unchanged. The $900 still due consists of that $650
and $250 of released holdback. Neither counts as cash.

Try the two statements on a fresh copy of the example.

```bash
sale=$(mktemp -d)
cp tools/timber_sale/dispatch_example/*.csv "$sale/"
cp tools/timber_sale/reissue_example/*.csv "$sale/"
python3 -BI tools/timber_sale "$sale" --collections 2026-12-17 --reconcile
```

This exits 1 because Ridge 007 still needs a bill. Fork is clear.
Compare the cash plans and then ask whether collecting from Union alone
could avoid a loan.

```bash
for day in 2026-12-16 2026-12-17; do
  python3 -BI tools/timber_sale "$sale" --next-loads "$day" \
    --job-cash 17049.20 --cash-floor 500
done
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-17 \
  --job-cash 17049.20 --cash-floor 500 --finance --cover-buyer-late 3 \
  --collect-for 5565 --collection-cap PineCo 0
```

Fork-B raises available cash from $4,369.21 to $7,119.21. The cash plan
can send nine loads instead of seven. With financing, the Local draw of
$2,964.19 earns at least $5,561.91 across the covered delays. If **$133.88
of F-1 principal clears first**, ten loads earn $5,565.61 without borrowing.
At a Union cap of $133.87 the best financed result is $5,562.24. Record a
confirmed receipt and its application in the usual sheets before issuing
the improved plan. A pending payment leaves spending power unchanged.

To replay your own statements, keep the original invoices, ticket lines
and payment applications. Add both optional sheets beside them.

* [invoice_revisions.csv](tools/timber_sale/reissue_example/invoice_revisions.csv)
  gives the original mill and invoice, a reference unique within the sale,
  the posting date and the full replacement terms. Use one revision per
  invoice per day, after the original issue date. Keep the agreed due
  dates if they still apply. They can precede the correction.
* [invoice_revision_lines.csv](tools/timber_sale/reissue_example/invoice_revision_lines.csv)
  gives **all** billed tickets on each replacement, including unchanged
  ones. Use the same reference as its header. The lines must add up to
  the replacement total. A dropped delivery becomes unbilled unless
  another active invoice picks it up.

The pair requires the original detail and deliveries. Every version is
checked, including future rows. At each day's close, pending and cleared
applications must fit the amounts on that day's invoice after returns.
No receipt is moved between parts automatically. Use `--reconcile` to
screen the collection queue against scale. Job margins and next loads
always do this. Only posted documents affect the decision.

Save the full `--json` decision for [resuming a shift](#what-if-the-crew-already-has-a-revised-list).
The dispatch CSV identifies the active references. The JSON also retains
the replacement terms and tickets for replay. This offline calculation
cannot authenticate statements or bank clearances.


### How much is still open on each timber purchase?

South80 has issued checks totaling **$7,900.93**, exactly the price of the
timber accepted through December 15. Check CK-25 for $250.93 is pending
on South, which has already been paid in full. North still has $250.93
uncovered even if its own pending check clears. Confirm the two payments
separately before issuing any more money.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --settle 2026-12-15
python3 -BI tools/timber_sale "$sale" --settle 2026-12-15 --settlement-csv > owner-review.csv
```

Both commands exit 1 to flag the excess. On December 16 both pending checks
clear. On December 18 North's $250 check comes back, reopening its balance
to $500.93. The balance on South stays unchanged.

Use a private folder for one sale. The owner check needs no forecasts,
mill prices or invoices.

* [purchases.csv](tools/timber_sale/dispatch_example/purchases.csv) gives
  the signed date, owner and form for each tract. Use `fixed` with the
  agreed `fixed_usd` or `pay_as_cut` with that amount blank. A fixed price
  or guaranteed minimum counts from signing, even before the first load.
* [stumpage.csv](tools/timber_sale/dispatch_example/stumpage.csv) uses
  the negotiation format. Include only signed pay-as-cut tracts and use
  the agreed rates and minimums. Omit this file for fixed purchases only.
* [deliveries.csv](tools/timber_sale/dispatch_example/deliveries.csv)
  supplies accepted mill scale. Match every mill and ticket pair to exactly
  one tract in [origins.csv](tools/timber_sale/dispatch_example/origins.csv).
  Keep leading zeros. The same local ticket number may occur at other mills.
  The check sums each tract's quantity per product across mills before
  multiplying by its rate and rounding to cents, ties to even. The tract
  charge is the greater of the sum of those extensions and its minimum.
* [owner_payments.csv](tools/timber_sale/dispatch_example/owner_payments.csv)
  lists advances and subsequent checks. Use one unique reference per
  payment to one owner on one tract. Leave future or unknown clearing and
  return dates blank. A header alone means no payments. An advance counts
  toward the purchase price. A full return removes the credit on that date.

`open_usd` subtracts cleared payments. `uncommitted_usd` also accounts for
pending checks. `excess_usd` includes pending amounts and already cleared
excess. The reserve is the larger of the purchase and all outstanding or
cleared checks on that tract. Use `--json` for product scale, tickets and
individual checks. Exit 0 means no excess, 1 flags excess on at least
one tract and 2 rejects invalid inputs. This cumulative comparison cannot
establish when a balance is due, authenticate loads or confirm bank activity.


### Does the cash from each mill cover the work?

South80 shows **$7,730.67 of contribution** from accepted wood. On December 15,
cleared receipts that can be attributed to verified invoices still fall
**$5,397.34 short** of covering the work. The two numbers answer different questions.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --margins 2026-12-15
python3 -BI tools/timber_sale "$sale" --margins 2026-12-15 --margins-csv > mill-margins.csv
```

| Mill | Contribution at agreed rates | Usable receipts | Cost reserve | Receipts less reserve |
| --- | ---: | ---: | ---: | ---: |
| Fork | $1,372.00 | $0 | $2,486.00 | −$2,486.00 |
| Ridge | $4,738.67 | $3,000.00 | $4,181.34 | −$1,181.34 |
| Valley | $1,620.00 | $200.00 | $1,930.00 | −$1,730.00 |

Of $6,050 cleared, $100 is unapplied and $2,750 belongs to Fork invoice F-1
under review. Check the $100 first. Collecting all $1,780.80 currently flagged
for follow-up would still leave $3,616.54 uncovered. Rerun on December 16
and 18 to see the effect of a check clearing and then being returned.

Use the [buyer reconciliation](#which-deliveries-never-made-it-onto-a-bill)
and [contractor bill](#did-i-get-charged-twice-for-the-same-truck) sheets together.
Both checks run automatically. Use `--json` for the supporting tickets, receipts,
bill lines and collection targets. The CSV has one additive row per mill.
Exit 1 flags exceptions on either side, 0 means both comparisons agree and
2 indicates invalid inputs. A loss alone does not trigger an exception.

* **Contribution** uses accepted volume at agreed prices, less logging, hauling,
  commission rounded per ticket and one setup charge per mill with accepted wood.
* **Usable receipts** include cleared amounts applied to matching invoices. An
  invoice with a ticket discrepancy stays out in full. Disputed parts and early
  holdbacks stay out until resolved or released. Unapplied, pending and returned
  funds cannot cover the work.
* **Cost reserve** includes commission, setup and the higher of submitted and
  expected cost per ticket and service. It includes unsupported charges for review.
  Counting the entire face value of a flagged bill again would overstate costs.
* **Collection targets** assume proceeds can be pooled across this sale. They
  start with the largest eligible due parts and stop when the gap is covered or
  no more eligible parts remain. Confirm the invoice and any unapplied cash
  before requesting payment. A target never increases usable receipts.

This cumulative comparison deducts the whole cost of the work, including bills
already paid. It cannot establish today's bank balance. Timber acquisition,
financing, overhead and taxes are outside the comparison.


### Did the job make money after buying the timber?

Every mill shows a positive contribution on December 15. Include the
signed purchase prices and South80 **loses $170.26** through that date.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --margins 2026-12-15 --purchases
python3 -BI tools/timber_sale "$sale" --margins 2026-12-15 --purchases --tracts-csv > job.csv
```

| Source | Accepted gross | Logging, haul and commission | Timber purchase | Contribution |
| --- | ---: | ---: | ---: | ---: |
| North | $10,228.01 | $4,494.34 | $4,400.93 | $1,332.74 |
| South | $5,650.00 | $3,188.00 | $3,500.00 | −$1,038.00 |
| Mill setup | | | | −$465.00 |
| **Job** | **$15,878.01** | **$7,682.34** | **$7,900.93** | **−$170.26** |

Use the [owner settlement](#how-much-is-still-open-on-each-timber-purchase)
and [mill margin](#does-the-cash-from-each-mill-cover-the-work) sheets
for the same sale. Each accepted ticket carries its revenue and direct
charges back to one tract. Fixed prices and guarantees enter on signing.
Sum all rows of `--tracts-csv` to include the separate `mill_cost` rows for
setup and contractor claims without a matching ticket. No shared cost is
arbitrarily assigned to a tract.

The job needs **$16,749.20** to cover its cumulative costs and reserves.
That includes the $250.93 excess check for review, plus $450 of excess or
unmatched service claims. With $3,200 in usable receipts, **$13,549.20**
remains uncovered. Collecting all $1,780.80 eligible for follow-up would
leave $11,768.40 uncovered. Costs already paid count once. This measures
coverage from the sale's own receipts, before financing, overhead and tax.

In `--json`, `totals` retains the original mill figures. Use `job.totals`
for the purchase-inclusive results and `job.settlement` for supporting
checks. Collection targets use the full reserve. Exit 1 flags invoice,
service or owner payment exceptions, 0 means the checks agree even on a
loss, and 2 rejects invalid inputs.


### Which loads should I cut with the cash I have?

With **$3,000 available for new work** on South80, send T02 and T05
to Fork, T07 and T09 to Ridge, and T11 to Valley. Hold the other seven.
Those five loads would bring in $7,145.20 against $2,716.00 of new costs.
They add **$4,429.20** to the job, $767.93 more than the best affordable
subset keeping the proposed destinations. If the mills pay in full, the
job moves from a $170.26 loss to a **$4,258.94 contribution** before
overhead, financing and tax.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --dispatch-csv > shift.csv
```

Use the [job sheets](#did-the-job-make-money-after-buying-the-timber)
plus [loads and mill intake](#which-loads-should-go-to-each-mill).
Enter **remaining** mill and product slots. Add `load_origins.csv` with
header `sale,load,tract` and one signed source per new load, for example
`South80,T02,South`. Keep the sale's rates and units consistent. Each load
represents new work after the cutoff. To continue the same shift, keep
the original sheets and [match tickets to the first dispatch](#what-is-left-to-ship-after-the-first-tickets-arrive).

- Only propose uncut loads that can wait at no cost, or mark a commitment
  with `locked=1` and its required `current_bid`. Give every load a current
  destination for the comparison, or leave them all blank. When the whole
  batch must ship, use `--dispatch`.
- Set aside money for **all prior obligations first**. Review the 13 earlier
  exceptions in this example. No expected receipt or disputed amount
  finances the next cut. The plan reserves logging, haul, commission, new
  mill setup and any increase in the owner's contract price before collection.
  It counts unbilled deliveries against the same buyer limit as open invoices.
- South's signed fixed price is already in the job. North earns stumpage on
  cumulative scale by product above the tract guarantee. The calculator
  charges only the change in total liability. It assigns that change and
  first-use setup in load ID order for reporting.

The search maximizes additional contribution, then prefers lower cost,
fewer destination changes and fewer shipments. `--json` includes both
plans when comparable. The CSV marks each load `ship` or `hold`.
Exit 0 means a feasible plan, even if all loads wait. Exit 1 explains
infeasible commitments and withholds the dispatch CSV. Exit 2 rejects
invalid inputs or a search over 200 proposed loads or two million search
nodes. Confirm scale, access, actual slots and ability to collect before
acting. This offline simulation sends no orders.


#### What is left to ship after the first tickets arrive?

On November 28 the $3,000 plan sent T02 to Fork and held T06 and T11.
Suppose all three reached Valley instead. With **$3,000 available for
the remaining work** on November 30, send T05 to Fork, T07 and T09 to
Ridge and T10 to Valley. Those four add **$3,583.45** on $2,411.75 of
new spending. Valley has four slots left, with two per grade.

This example supplies the three load IDs for tickets already in the
sample records. Use a copy so the original example stays unchanged.

```bash
work=$(mktemp -d)
sale="$work/sale"
cp -R tools/timber_sale/dispatch_example "$sale"
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-28 --budget 3000 --dispatch-csv > "$work/first.csv"
cat > "$sale/load_tickets.csv" <<'CSV'
sale,load,bid,ticket
South80,T02,Valley,001
South80,T06,Valley,002
South80,T11,Valley,003
CSV
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --budget 3000 --resume-from "$work/first.csv"
```

Keep the **first** cash dispatch CSV or [full decision JSON](#can-i-resume-a-financed-dispatch),
loads, sources, terms and initial intake for one window. Update the job sheets
as usual. In `load_tickets.csv` pair every accepted delivery after the
first cutoff through the new date with exactly one load. Preserve leading
zeros. Include unbilled tickets and loads that shipped despite a hold.
Use a header alone if none shipped. Split tickets, a different tract,
a broken destination lock or an intake overrun stop the export.

The tool reprices the original routes at the old cutoff. It charges slots
to the **actual** mill and grade. Job costs, credit and receipts come from
the updated records. Supply a fresh net budget or keep the opening
`--job-cash` unchanged. Financing and cash deadlines apply to new work only.
List any [trucks on the road](#what-if-a-truck-has-left-but-the-mill-hasnt-weighed-it)
and [mill rejections](#what-if-a-mill-turns-a-truck-away).
Confirm all other unlinked loads can still wait. With any progress
sheet present, use `--next-loads` with `--resume-from`. Full `--dispatch`
is disabled for that folder to avoid sending the same load twice.
Append new links for each replay. Save the new `--dispatch-csv` separately.
It lists only loads still at the landing and has just the header once all have left.

To check billing against the loads that arrived, use the same files
and compare two cutoffs.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --budget 3000 --resume-from "$work/first.csv" --progress-csv
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-01 --budget 3000 --resume-from "$work/first.csv" --progress-csv
```

T02 brought $1,100 at scale, **$50 below** the original Fork route.
The two trucks sent despite a hold added $2,400 gross. All $3,500 was
unbilled on November 30. Invoice V-1 covers it on December 1. A blank
billed amount means the line was missing. An explicit zero stays zero.
Check short and excess amounts separately. A discrepancy anywhere on an
invoice flags the entire invoice for review. Posting a bill does not
establish payment.

The text and JSON reports compare job contribution against the first
projection. In this example the job earned another $1,319.07 on contract
terms through November 30. Completing the revised plan would bring the
job to $3,413.19, compared with $3,184.95 on the first plan. The difference
includes changed work and the new budget. With `--finance` the comparison
includes fees and interest and shows the worst covered delay when requested.
If the shift is infeasible, `--progress-csv` still reports past deliveries
and exits 1. No new projection or dispatch is available in that case.

#### What if a truck has left but the mill hasn't weighed it?

In the [replay above](#what-is-left-to-ship-after-the-first-tickets-arrive),
suppose T05 is already on the road to Fork. Add the optional sheet
`in_transit.csv` with one row per truck awaiting scale. Use its **actual
destination** even if the original plan held the load or sent it elsewhere.

```bash
printf '%s\n' sale,load,bid South80,T05,Fork > "$sale/in_transit.csv"
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --job-cash 16549.20 --resume-from "$work/first.csv"
```

T05 uses one Fork sawlog slot, one shared slot and $1,344 of Union credit
across Fork and Valley. Its $530.88 cost reserve leaves **$2,970.05**
for new work. Send T07 and T09 to Ridge and T10 and T12 to Valley.
The $3,597.68 projected job contribution includes an estimated $813.12
from T05. No proposed receipt from that truck funds a loan or a cash deadline.

- The estimate uses the original product and weight until scale arrives.
  It charges setup once and updates cumulative stumpage before pricing new
  loads. Outstanding exceptions stay reserved until reconciled. For a net
  `--budget`, set aside transit costs yourself before entering the amount.
  With `--job-cash`, the tool reserves them automatically.
- Check `progress.in_transit` in JSON. These loads appear in neither the
  new dispatch nor the accepted ticket export. When scale arrives, move
  the load from `in_transit.csv` to `load_tickets.csv` and record its
  delivery and source. A load cannot be on both lists.

#### What if a mill turns a truck away?

Fork refuses T05 on December 1 after using its sawlog appointment. The
truck returns with all 24 tons. The failed trip costs an extra $192.
With **one new instruction**, can the crew still deliver that wood?

```bash
retry=$(mktemp -d)
cp -R tools/timber_sale/dispatch_example "$retry/job"
python3 -BI tools/timber_sale "$retry/job" --next-loads 2026-11-28 --budget 3000 \
  --dispatch-csv > "$retry/first.csv"
printf '%s\n' sale,load,bid,ticket South80,T02,Valley,001 South80,T06,Valley,002 \
  South80,T11,Valley,003 > "$retry/job/load_tickets.csv"
printf '%s\n' sale,load,bid South80,T05,Fork > "$retry/job/in_transit.csv"
python3 -BI tools/timber_sale "$retry/job" --next-loads 2026-11-30 --job-cash 16553.45 \
  --resume-from "$retry/first.csv" --json > "$retry/road.json"
printf '%s\n' sale,load,bid > "$retry/job/in_transit.csv"
printf '%s\n' sale,load,bid,rejected,reference,slot_used,extra_usd \
  South80,T05,Fork,2026-12-01,FO-5,1,192 > "$retry/job/rejections.csv"
python3 -BI tools/timber_sale "$retry/job" --next-loads 2026-12-01 --job-cash 16553.45 \
  --resume-from "$retry/first.csv" --issued-from "$retry/road.json" --max-changes 1
```

**Send T05 to Valley.** The four unchanged orders cost $2,578.38. Valley
needs $676.80 more, using exactly the $3,255.18 available. The projected job
contribution is $3,355.76. Add `--cash-floor 0.01` to the last command
and T05 waits. The $1,344 expected at Fork is gone and Union has that
credit available again. The rejection creates no invoice or cash.

- Keep each dated refusal in `rejections.csv` throughout the intake window.
  Give it a unique reference. Use `slot_used=1` if the mill consumed both
  a shared slot and a product slot, or `0` if it released the appointment.
  The mill stays unavailable to this load for the rest of the window.
- Enter only the **extra** cost of the failed trip in `extra_usd`. Exclude
  amounts already in other bills or included in normal delivery costs.
  `--job-cash` reserves this amount automatically. Deduct it yourself
  before supplying a fresh `--budget`. The mill and source tract breakdowns
  in `--margins` and `--margins --purchases` show the same job expense.
- Remove the returned truck from `in_transit.csv`. A restart counts as
  one change. Both crew CSV exports list refusals in `rejected_mills_json`.
  If it leaves again, record its new destination until scale arrives, then
  link the accepted ticket. The extra cost stays on the job.
- Use this for whole loads returning unchanged. Record at most one
  rejection per truck per day. Acceptance must come on a later date
  at another mill. Resolve a locked commitment before replanning.

#### What if the mill closes after the first dispatch?

Continue the [three Valley deliveries](#what-is-left-to-ship-after-the-first-tickets-arrive)
with no trucks in transit. Ridge cancels its remaining slots at the close of November 30.
Keep the original `intake.csv` to replay the first dispatch. In the example copy, record the
new offer and request a replacement crew list.

```bash
cat > "$sale/intake_changes.csv" <<'CSV'
sale,posted,reference,bid,slots,product,unit,product_slots
South80,2026-11-30,R1,Ridge,0,Sawlog,green_short_ton,0
South80,2026-11-30,R1,Ridge,0,Pulpwood,green_short_ton,0
South80,2026-11-30,R1,Ridge,0,ChipNSaw,green_short_ton,0
CSV
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --budget 3000 \
  --resume-from "$work/first.csv" --changes-csv
```

Hold T04, reroute T07 and T09 to Fork, and start T10 to Valley. T05 stays on Fork's list.
The four loads cost **$2,395.08** and add **$2,766.52**, down $816.93 from the open-mill plan.
The same notices apply to borrowing, collections and cash deadlines.

Each notice replaces one mill's **remaining** offer after that day's scale and any rejected
trips that used slots. Give one row per product, including zeros, with the same shared limit
and unique notice reference. Use at most one notice per mill per day after the first dispatch.
Append a later offer when a mill reopens. A new offer cannot cure an earlier overrun.

Include trucks still on the road in the offer. They reserve slots before any new work. If
one no longer fits, resolve its actual delivery or return before issuing another list.
`progress.intake_changes` shows each replacement through the cutoff and `progress.intake`
shows what is left for new work. Crew exports identify the latest notice for each changed mill
in `intake_references_json`. Keep the full JSON for each issued revision.

#### How many instructions must change to make the shift pay?

In the [Ridge closure](#what-if-the-mill-closes-after-the-first-dispatch), suppose the crew can
change only one instruction. Keep this limit in the decision and ask how many changes would
let the next shift earn $2,750.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --budget 3000 \
  --resume-from "$work/first.csv" --max-changes 1 --changes-for 2750
```

The command exits 1. Both T07 and T09 were going to Ridge, so one change leaves a truck headed
to a closed mill. Rerouting both to Fork earns $2,710.35. A third change buys no improvement.
Four changes earn **$2,766.52**. Hold T04 and start T10 to Valley in addition to the two reroutes.

With financing, the comparison uses contribution **after fees and interest** under the worst
covered delay. Here Union can pay both mills three days late. The shift must also leave $900
available on day 15 and pay out $2,000 on day 46.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --budget 3000 \
  --resume-from "$work/first.csv" --max-changes 3 --changes-for 3200 \
  --finance --cover-buyer-late 3 --cash-by 15 900 --pay-by 46 2000 --json
```

Five changes earn at most $3,172.06. Six reach **$3,295.26** with a $3,247.74 draw on Local.
In JSON, `change_goal.first_feasible` shows the smallest workable limit and `minimum` the smallest
that earns the target. `before_first` and `one_fewer` show the preceding limits if they exist.
A null minimum means the target is out of reach even at `unrestricted`.

The comparison uses current funds and agreed payout dates, excluding hypothetical collections
or extra grace. It keeps any reserve against returned receipts. The original `--max-changes`
still governs `best`, replay and the exit code. To issue a list, confirm the new limit and rerun
with that `--max-changes` and `--changes-csv` in place of `--changes-for` and `--json`.

#### What if I can change only one truck's instructions?

Continue the [T05 example](#what-if-a-truck-has-left-but-the-mill-hasnt-weighed-it)
with the same opening cash. Ask for the best plan the crew can carry out
with one change, then export just that instruction.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --job-cash 16549.20 \
  --resume-from "$work/first.csv" --max-changes 1
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --job-cash 16549.20 \
  --resume-from "$work/first.csv" --max-changes 1 --changes-csv
```

| Maximum changes | Changes from the first dispatch | New work cost | Projected job contribution |
| ---: | --- | ---: | ---: |
| 0 | Keep T04 at Fork and T07 and T09 at Ridge | $2,233.04 | $3,357.02 |
| 1 or 2 | Add T10 to Valley | $2,944.79 | $3,545.27 |
| 3 or more | Hold T04 and add T10 and T12 to Valley | $2,578.38 | $3,597.68 |

Each start, hold or reroute counts once. The original dispatch sets the
baseline until you supply an issued revision. The comparison excludes delivered loads and trucks already
on the road. The old `current_bid` column still identifies the proposal
before the first optimization. Use `previous_bid` and `bid` on the
changes sheet to see the instructions before and after revision. A blank
destination means hold. Header alone means no changes.

The limit accepts 0 through 200 and applies to cash, financing, deadlines,
funding steps and collection comparisons. Omitting the limit allows any
number of changes while preserving locks. With either setting,
`--dispatch-csv` gives the full replacement list. Use `--changes-csv`
only if the crew has the instructions you supplied as the baseline.
If no plan fits, neither export issues instructions and the command exits 1.

#### What if the crew already has a revised list?

In the [one-change example](#what-if-i-can-change-only-one-trucks-instructions),
suppose the crew received the November 30 instruction to start T10.
T05 is still on the road. Save the full JSON from the run that produced
the instructions. Keep the first dispatch for the comparison with scale.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-30 --job-cash 16549.20 \
  --resume-from "$work/first.csv" --max-changes 1 --json > "$work/nov30.json"

python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-01 --job-cash 16549.20 \
  --resume-from "$work/first.csv" --issued-from "$work/nov30.json" --max-changes 1
```

On December 1, $2,912.05 is available. The four trucks on the crew list
cost $2,944.79. Leaving T10 off the list would hide the **$32.74 shortfall**.

| Changes allowed | Instructions for December 1 | Projected job contribution |
|---:|---|---:|
| 0 | No cash plan fits | — |
| 1 | Hold T04 | $3,413.19 |
| 2 | Hold T04 and start T12 to Valley | $3,597.68 |

With zero changes, add `--collection-steps` to see the $32.74 needed from
R-1. Alternatively, `--finance` offers a $52.74 draw on Small, including
the $20 fee in the funding requirement. Only the funded decision in
`best` can become the next crew list. Conditional collections and proposed
payout extensions stay outside it.

If the crew received the hold on T04, save that decision too. The next
day **one** new instruction starts T12. Keep each issued revision in order.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-01 --job-cash 16549.20 \
  --resume-from "$work/first.csv" --issued-from "$work/nov30.json" \
  --max-changes 1 --json > "$work/dec1.json"

python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-02 --job-cash 16549.20 \
  --resume-from "$work/first.csv" --issued-from "$work/nov30.json" \
  --issued-from "$work/dec1.json" --max-changes 1 --changes-csv
```

Each decision must have a later cutoff than its predecessor. Keep all the
ticket links and the current transit sheet. The replay rebuilds the earlier
job at each cutoff, including trucks then on the road. Each needs continued
transit, accepted scale or a subsequent rejection at that mill. New
departures and deliveries drop out of the change count.

`previous_bid` on the changes sheet refers to `issued_as_of` when present.
In JSON, `progress.change_since_issue_cents` compares the two latest
projections. `progress.projection_change_cents` and `--progress-csv` keep
the first dispatch as the reference. Only include decisions actually
issued. The replay checks consistency with the sheets and cannot confirm
what the crew received.

#### Can I resume a financed dispatch?

Yes. Save the **full JSON report** for each financed decision. The dispatch
CSV alone lacks the repayment schedule. For example, start a fresh copy
of South80 and simulate a $3,000 net budget for each decision.

```bash
work=$(mktemp -d)
sale="$work/sale"
cp -R tools/timber_sale/dispatch_example "$sale"
python3 -BI tools/timber_sale "$sale" --next-loads 2026-11-28 --budget 3000 \
  --finance --cover-late --json > "$work/loan.json"
printf '%s\n' sale,load,bid,ticket South80,T02,Valley,001 South80,T06,Valley,002 \
  South80,T11,Valley,003 > "$sale/load_tickets.csv"
printf '%s\n' sale,load,bid South80,T05,Fork > "$sale/in_transit.csv"
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 \
  --resume-from "$work/loan.json" --finance --cover-late
```

The first plan projected **$4,109.19** for the job after Local's $35 fee
and $7.34 scheduled interest. The replay recalculates the routes, fees,
repayment dates, delay cases and cash requirements using the original
terms. A change to the saved draw or repayment events stops the export.
The same checks apply to financed replacements supplied with `--issued-from`.

Choose the delay protection for the new shift explicitly. Here,
`--cover-late` selects Season with $3,868.35 of projected job
contribution in the worst covered case. Without that flag the same
trucks go out on Local, but a one-day delay at Valley leaves **$701.50
unpaid at maturity**. The old protection applies only to the old plan.

After any planned draw or payout, supply a **fresh net `--budget`**.
Set aside earlier costs, debt service, payouts and transit costs first.
The tool cannot infer actual borrowing or settlement from an instruction
list. `progress.prior_obligations` records what was planned. Earlier
financing charges are outside the revised projection, which includes
only the new financing. Confirm that any facility offered for new work
is still available before acting on the comparison.

#### How much of the original job cash is still available?

Use `--job-cash` for the money allocated **at the beginning of the sale**,
before paying costs or collecting invoices. Keep that amount fixed as the
sheets change. Use `--budget` instead if you already know the amount available
for new work after all prior obligations. Choose one of the two inputs.

```bash
sale=tools/timber_sale/dispatch_example
for day in 15 16 18; do
  python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-$day \
    --job-cash 17049.20 --cash-floor 500 --json |
    jq '{as_of, job_cash, budget_cents, shipments: (.best.routes | length), net: .best.net_cents}'
done
```

On December 15, $17,049.20 plus $3,200 of usable receipts covers $8,597.34
for earlier work and $8,151.86 for timber purchases. Protecting another
$500 leaves **$3,000** for new loads. The $2,850 cleared but excluded
includes $100 unapplied and $2,750 on a statement under review.

| Receipt B-2 | Available for new work | Loads | Additional contribution |
| --- | ---: | ---: | ---: |
| December 15, pending | $3,000.00 | 5 | $4,429.20 |
| December 16, cleared | $4,369.21 | 7 | $5,178.26 |
| December 18, returned | $3,000.00 | 5 | $4,429.20 |

The calculation uses the [purchase-inclusive job reserves](#did-the-job-make-money-after-buying-the-timber)
and the buyer balances at the same cutoff. A negative `budget_cents` is
the amount still missing, shown with a minus sign. Exit 1 withholds dispatch.
Funding and collection comparisons include that shortfall. A new loan can
finance new work only, and its signing fee must come from available cash.

For example, with $13,449.20 at inception and no floor, the job is $100
short. Try `--job-cash 13449.20 --finance --collect-for 500 --collection-cap PineCo 135`
on December 15. Collecting $135 covers the deficit and Local's $35 fee.
At $134.99, the best shift earns only $385.04 after charges. Record any
real clearance in the receipt and application sheets before rerunning.
The comparison assumes this job's funds stay together. It cannot establish
a bank balance or account for outside withdrawals.

#### What if a cleared payment comes back?

On December 16, South80 has **$4,369.21** available after protecting
$500. That includes $1,369.21 from B-2. To choose a list that still fits
if that receipt returns, run

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-16 \
  --job-cash 17049.20 --cash-floor 500 --cover-return B-2
```

Seven trucks would earn $5,178.26 without a reserve. If B-2 returns,
that list needs another $1,132.94 in cash and exceeds PineCo's credit
by $1,207.21. The two gaps measure different limits. The protected
plan sets aside $1,369.21, sends five loads and earns **$4,429.20**.
It matches the cash plan after the December 18 return.

Use `--cover-return B-1 --cover-return B-3` for either of those two
payments, or `--cover-any-return` for any one cleared receipt. Named
receipts must have cleared and still be outstanding as deposits at the
cutoff. Pending payments and previous returns already contribute no cash.

| One receipt returned on December 16 | Cash lost | Increase in what the buyer owes |
|---|---:|---:|
| PineCo B-1 | $3,000.00 | $3,000.00 |
| PineCo B-2 | $1,369.21 | $1,369.21 |
| Union B-3 | $200.00 | $2,950.00 |

For B-3, $2,750 is on an invoice under review and $100 is unapplied.
Only $200 is spendable. The $2,950 applied across Fork and Valley
consumes Union credit again if the payment comes back.

The job sets aside the largest single cash loss. Each buyer's limit
must also withstand that buyer's largest reversal. Covering all three
leaves **$1,369.21** for new spending, $2,641.20 of PineCo credit and
$10,850 of Union credit. The reserve stays out of the loan and payout
calculations for the whole shift. With `--budget`, enter net cash
**before** this reserve. Use `--job-cash` to calculate it from the sheets.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-16 \
  --job-cash 17049.20 --cash-floor 500 --cover-any-return \
  --finance --cover-buyer-late 3 --collect-for 5000
```

Season can fund ten loads with a $5,977.88 draw. They earn at least
$4,644.77 after financing across the covered delays. To reach $5,000,
collect **$380.80 on R-1 and $578 on R-2** before opening. That changes
the routes, reduces the draw to $5,026.73 and raises the worst contribution
to $5,023.62. A cap of `--collection-cap PineCo 958.79` leaves it at
$4,893.76. The comparison uses only amounts due today or overdue.
Money that would become due again after a return cannot fund this plan.

In JSON, `return_cover.unprotected` shows the original choice and
`return_cover.cases` explains each risk. The exported orders use the
protected choice. Save the full JSON for [later dispatches](#what-if-the-crew-already-has-a-revised-list).
Record actual payments or returns in the sheets and choose coverage again
at each cutoff. The simulation covers one reversal at a time. It assumes
any extra requested collection clears and stays paid. It does not predict
which payment will return or cure existing over-limit balances.

#### How much more cash would improve the plan?

An extra **$412.84** unlocks the first improvement on South80. An extra
**$413.51** keeps the five original routes and adds T12 to Valley. Those
last 67 cents raise the gain by $32.93. See the conditional plans before
deciding how much cash to set aside.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --funding-steps
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --steps-csv > funding.csv
```

| South80 plan | Spending needed | Gain over the $3,000 plan | Highest fee that still leaves a gain |
| --- | ---: | ---: | ---: |
| Current budget | $2,716.00 | $0.00 | |
| First improvement | $3,412.84 | $151.56 | $151.55 |
| Best gain per additional dollar | $3,413.51 | $184.49 | $184.48 |
| Highest contribution | $8,649.82 | $769.68 | $769.67 |

The cheapest way to erase the earlier $170.26 loss costs **$493.00**.
T11 alone to Valley would leave $236.74 on the job. Recovery uses total
job contribution before financing. The fee ceiling compares against the
best plan at the entered budget. It assumes a single charge **after**
full collection. At $184.49 the $3,413.51 alternative ties the current
plan. A charge due up front would also change the available budget.

`--funding-steps --json` and `--steps-csv` retain the least spend for
each improvement within the accepted budget range. Each `routes_json`
maps shipped load IDs to destinations. Other loads wait. If cash alone
prevents a commitment, exit 1 still reports conditional spending levels
without gains or fee ceilings. If no budget can satisfy the commitments,
there are no steps. Recheck actual funds and run `--dispatch-csv` at the
chosen budget for a complete list of shipments and holds.


#### Which invoices could fund a better shift?

On South80, a $3,000 budget covers five loads. If **$412.84** more from
PineCo clears, six loads earn an extra **$151.56**. The best shift within
reach of today's due invoices earns an extra **$749.06**.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --collection-steps
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --collection-steps --json \
  | jq '.collection_steps.steps[] | {collection_cents, gain_cents, targets, routes}'
```

| Alternative | R-1 principal | R-2 principal | Extra cash needed | Credit needed at PineCo | Loads |
| --- | ---: | ---: | ---: | ---: | ---: |
| First improvement | $380.80 | $32.04 | $412.84 | $0 | 6 |
| Highest contribution | $380.80 | $826.41 | $1,132.94 | $1,207.21 | 7 |

The seven loads cost $4,132.94. Applying **$1,207.21** to PineCo's
invoices covers the cash gap and frees enough credit for three loads
at Ridge. The same dollars do both jobs. A payment from another buyer
could fund the work but would leave Ridge short of credit.

Each row is a separate alternative to the current plan. JSON gives every
strict improvement at its least total collection. The calculation reserves
what each buyer must pay first, then fills the remaining cash gap from
the oldest eligible invoice parts. It excludes pending amounts, disputes,
unreleased holds, future payments and invoices under review. Check
unapplied cash before following up. With `--budget`, the estimate assumes earlier
obligations are separately funded. With `--job-cash`, proceeds first cover
any deficit in the job reserves and protected cash.

Today's dispatch and exit status stay unchanged. If commitments cannot
ship today, exit 1 can still show what would cover them. After a receipt
clears, update the receipt and application sheets. Update `--budget` if
using it, or leave `--job-cash` unchanged. Run `--next-loads` again with
`--dispatch-csv` to issue a plan.


#### Will the mills pay in time to repay the draw?

On South80, Local earns the most if everyone pays on schedule. The
$5,684.82 draw clears on day 15, just in time. If Valley pays on day 16,
**$505.35 is still due at maturity**. The same eleven loads on Season
give up $83.53 in scheduled earnings and repay even with any one mill
one day late.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance --cover-late
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance --cover-late --dispatch-csv > funded.csv
```

| Example decision | New loads | Signing fee | Scheduled interest | Added contribution on schedule |
| --- | ---: | ---: | ---: | ---: |
| Cash | 5 | $0 | $0 | $4,429.20 |
| Local, due day 15 | 11 | $35 | $11.38 | $5,152.50 |
| Season, due day 60 | 11 | $110 | $19.91 | $5,068.97 |

Enter the principal limit, annual percentage, cash fee and maturity in
[credit.csv](tools/timber_sale/dispatch_example/credit.csv). Give each
participating intake mill installments totaling 100% in
[payments.csv](tools/timber_sale/dispatch_example/payments.csv). Count days
from the start of the new work. Day 0 receipts come after opening costs.
Use a single sale with known scale and payment schedules.

The search compares the best cash plan with work that needs one draw.
It tries destinations and holds for each offer, because a lower bid can
pay in time to cover a loan. The signing fee must fit available cash.
The draw covers the remaining opening gap. Here commission is reserved
in full at opening, so the payment shares apply to gross. Only these
new shipments service the draw. Interest accrues on outstanding principal
on a 365-day basis, rounded to cents at each payment and maturity.
Receipts pay interest first. Ties with cash go to cash.

`--finance` prices scheduled receipts and shows what a delay would do to
the winning loan. `--cover-late` also requires the same routes and draw
to repay when all installments from any **one** mill slip by one day.
It maximizes the lowest contribution across those cases and the original
schedule. Season adds at least **$638.07 over cash** in these cases.
This single-mill test leaves the other mills on schedule, even when they share a buyer.

In `--json`, `best` prices the loads before financing. For the selected
offer, `events` tracks repayment, `net_cents` includes the fee and scheduled
interest and `decision_net_cents` is the amount used to rank it. The CSV
identifies the facility and delay setting and keeps loan charges separate
from each truck's contribution. Exit 1 withholds dispatch if the commitments
cannot be funded. These are supplied scenarios. No credit is granted or drawn.

#### Will I have cash for the next shift by day 15?

South80's highest earning plan repays the loan on time but leaves only
**$2,176.65** free on day 15. If another shift needs $3,000 that evening,
the best choice still uses Local. Change the routes and send ten loads
instead of eleven. You give up $93.30 in contribution and have **$3,054.75**
available on day 15.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 \
  --finance --cash-by 15 3000
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 \
  --finance --cash-by 15 3000 --cover-buyer-late 6 --collect-for 400
```

| Required protection | Ship now | Facility | Least free on day 15 | Lowest shift contribution |
| --- | ---: | --- | ---: | ---: |
| Scheduled payments | 10 | Local | $3,054.75 | $5,059.20 |
| Any one mill a day late | 7 | Local | $3,072.29 | $4,072.19 |
| Any one buyer up to six days late | 0 | Cash | $3,000.00 | $0 |

In the last case, Union could delay both Fork and Valley beyond the
deadline. Collecting **$493** from PineCo before opening lets T11 go
to Valley for $407 in contribution. A cent less would leave $2,999.99
if Valley paid late. Until that payment clears, the dispatch holds all
loads. The collection target and any buyer caps use the same deadline.

`--cash-by DAY USD` sets one end-of-day requirement. Day zero includes
receipts after opening costs. Only cash left after signing fees, costs,
interest and principal payments counts. With `--job-cash`, this amount
must be available **above** any protected `--cash-floor`. Each facility
and the cash alternative can change routes to meet the requirement.
The loan must still be repaid at maturity, even when the cash deadline
comes earlier.

Look under `offers[existing facility name].cash_by` in JSON for the
scheduled and minimum balances and any binding delay. A conditional
collection has its own `scheduled.cash_by`. The dispatch CSV reports
the day, requirement and minimum on each row. Exit 1 withholds the CSV
if no plan qualifies. This checks the balance once. It neither commits
that money nor simulates spending it on the following shift.

#### Can the shift cover two payouts?

Suppose South80 needs to transfer $3,000 to another crew on day 15
and $4,000 to a second job on day 30. The ten-load plan above passes
the first cash test. By day 30 it has released $6,661.95 in total.
After the first transfer, that leaves **$3,661.95**, a $338.05 shortfall.

Give one `--pay-by DAY USD` for each day cash leaves the job.
The optimizer can change the loads, mills and financing together.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 \
  --finance --pay-by 15 3000 --pay-by 30 4000 --collect-for 5000
```

With scheduled receipts, nine loads on Local cover both payouts.
The first row below is available with the specified budget. The second
requires an additional payment on an old invoice before dispatch.

| Cleared from PineCo invoice R-1 | Loads | Local draw | Left on day 15 | Left on day 30 | Shift contribution |
|---:|---:|---:|---:|---:|---:|
| $0 | 9 | $3,487.56 | $384.29 | $135.49 | $4,846.19 |
| $301.63 | 10 | $4,124.70 | $248.80 | $0.00 | $5,095.62 |

The second plan reaches the $5,000 contribution target. Collecting
$301.62 would leave the day 30 payment a cent short on those routes.
Replanning with that smaller payment covers both payouts but earns
only $4,972.04. Pending and returned receipts leave the original
$3,000 spending limit unchanged.
Cash alone requires $1,207.21 in collections to meet the same target.
Confirm clearance in the job sheets before relying on a collection.

If any one mill could pay a day late, adding `--cover-late` rules out
the original dates with today's budget. Moving **both** payments back
one day gives a feasible seven-load plan. Its lowest contribution is
$4,764.49 and the least cash left on day 31 is $16.29.

```bash
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 \
  --finance --cover-late --pay-by 16 3000 --pay-by 31 4000 --json |
  jq '.offers[.selected] | {routes, decision_net_cents, payouts}'
```

Enter positive amounts in dollars and cents. Combine payments on the
same day. Each amount leaves at the end of its day after mill receipts
and debt service, including on day zero. A `--cash-by` test checks
the balance **after** all payouts through that date. The tested balance
can fund later payouts. The protected `--cash-floor` stays separate.

Payouts are transfers out of the job. They reduce available cash without
changing shift earnings. Exclude costs already priced or reserved.
The loan's `events` show cash before transfers. Read the chosen offer's
`payouts` for scheduled and minimum cash left after each transfer, or
the conditional collection's `scheduled.payouts`. Each date can have
a different worst delay. The dispatch CSV adds each payout and minimum
balance to every instruction. These are simulated plans. No money moves.

#### How many extra days should I ask for?

In the [two-payout example](#can-the-shift-cover-two-payouts), a mill
could pay a day late. The original days 15 and 30 leave no feasible
dispatch. How much time would let the crew work, and how much would
let the job earn $5,000 after financing?

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 \
  --finance --pay-by 15 3000 --pay-by 30 4000 --cover-late \
  --payout-grace 365 --collect-for 5000
```

**One extra day** for each payment allows seven loads on Local.
**Sixteen extra days** allow eleven loads on Season and meet the target
without collecting any old invoices. The table uses the lowest shift
contribution across scheduled payments and each single late mill.

| Extra days allowed per payout | Earliest payouts on the chosen routes | Best contribution with current funds | Least to collect for $5,000 |
|---|---|---:|---:|
| 0 | No plan | Infeasible | Out of reach |
| 1–15 | Days 16 and 31 | $4,764.49 | $383.92 |
| 16–365 | Days 31 and 46 | $5,067.27 | $0 |

If the other crews can wait only one day, the target requires $380.80
from PineCo invoice R-1 and $3.12 from R-2 before opening. With that
payment, ten loads on Season earn at least $5,013.33. A cent less brings
the best contribution down to $4,895.14. A pending or returned payment
leaves the job with its original $3,000. Use `--collection-cap PineCo 383.91`
to see how that limit changes the wait.

`--payout-grace` allows each payout to move independently by up to 0–365
days, in the original order. The last possible day must be at most
99999. The comparison keeps mill receipts, loan maturity, the cash floor
and any `--cash-by` test on their original terms. It assumes no cost for
moving a payout. A later payout cannot repair a missed loan payment.

In JSON, `payout_grace.windows` covers every whole number of extra days
from zero through the limit. Each window shows the best dispatch under
`current` and, with `--collect-for`, the least collection under `for_target`.
A null plan means no solution in that window. Each plan gives its own
routes and earliest safe `payouts`. Transfers falling on one day are
combined. Their `requested_days` identify the original obligations.

The command above **exits 1** because the original dates still control
dispatch. The comparison accepts text or JSON only. After agreeing on
new dates and recording cleared payments, rerun with the agreed
`--pay-by` dates and amounts, omit `--payout-grace` and `--collect-for`,
and review the plan before using `--dispatch-csv`.

#### How much must clear to earn a target after financing?

Suppose South80 needs **$5,175** in contribution from the next shift after
fees and interest. With $3,000 on hand, how much more must PineCo pay before
the trucks leave?

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance --collect-for 5175
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance --collect-for 5175 --cover-late
```

| Payment assumption | Least to collect | Draw on Local | Loads | Shift contribution |
| --- | ---: | ---: | ---: | ---: |
| Mills pay on schedule | $588.01 | $5,083.54 | 11 | $5,184.66 |
| Any one mill a day late | $883.82 | $3,397.58 | 10 | $5,195.63 worst case |
| Cash alone | $1,207.21 | $0 | 7 | $5,178.26 |

The first plan leaves **$666.71 unpaid** at maturity if Valley slips a
day. For the second plan, apply $380.80 to R-1 and $503.02 to R-2. If
Valley is late, Fork's day 10 receipt of $3,404.10 covers the $3,397.58
draw and $6.52 interest exactly. Collecting a cent less leaves a cent
unpaid on day 15.

`--collect-for` compares eligible invoice parts across routes and loans.
The old receipts supply cash and restore credit at the paying buyer.
Only new work earns the target. In `--json`, `collection_goal.minimum`
gives the proposed payments, routes, loan events and what fails one cent
below the minimum. Compare `cash_only` to see whether a loan is needed.
Zero means today's plan already qualifies. A null plan means the target
is out of reach under those terms.

The current plan and exit status still use cleared funds. This comparison
cannot export a dispatch. After payment clears, update the receipt and
application sheets, recheck available cash and rerun without `--collect-for`.

#### What if one buyer pays several mills late?

Union pays both Fork and Valley in the South80 example. If both payments
slip a day, the $883.82 plan above leaves **$0.65 unpaid**. Fork's first
receipt arrives on day 11, when interest has grown from $6.52 to $7.17.
Six days late, neither mill pays by Local's day 15 deadline. The full
draw plus interest, **$3,407.35**, is still due.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance --collect-for 5175 --cover-buyer-late 1
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance --collect-for 5175 --cover-buyer-late 6
```

| Delay at any one buyer | Least to collect from PineCo | Draw | Worst shift contribution |
| --- | ---: | ---: | ---: |
| One day | $884.47 | $3,396.93 on Local | $5,195.63 |
| Up to six days | $1,074.01 | $5,070.63 on Season | $5,292.32 |

For the six-day case, $380.80 on R-1 and $693.21 on R-2 free enough
credit to send the new loads. Season is repaid on day 21 if Union pays
six days late. These routes depend on the old payments clearing first.

`--cover-buyer-late DAYS` accepts 1 through 365. It checks the schedule
and every whole-day delay through that limit, moving all installments
of one buyer together using `buyers.csv`. Routes and draw stay fixed.
Receipts on the same day are pooled before paying interest. Rounding
can make an intermediate day the most expensive. Add `--cover-late`
to require the separate one-mill cases too. Neither option models
defaults or concurrent delays at multiple buyers.

In `--json`, `buyer_delays` shows each buyer's lowest contribution,
affected mills, delay and repayment events for the winning loan.
`collection_goal.minimum` includes the same detail for a conditional
loan. Only a funded current plan can export a dispatch. With buyer
coverage the CSV adds `buyer_delay_days`.

#### What if the buyer can only pay part of the bill?

PineCo has $1,780.80 eligible for follow-up, but suppose it can pay at
most $900 before the next shift. The $1,074.01 payment above is out of
reach. Set a limit without editing the invoices or counting a promise
as cash.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --collection-steps --collection-cap PineCo 900
python3 -BI tools/timber_sale "$sale" --next-loads 2026-12-15 --budget 3000 --finance --collect-for 5175 \
  --cover-buyer-late 6 --collection-cap PineCo 900
```

| South80 with the $900 limit | Least payment for the best shift | Shift contribution |
| --- | ---: | ---: |
| Cash alone | $679.21 | $4,666.45 |
| Season, up to six days late at one buyer | $898.95 | $5,113.39 worst case |

That leaves the financed plan **$61.61 short** of the $5,175 goal. Apply
$380.80 to R-1 and $518.15 to R-2 in this scenario. The last $1.05 of the
$900 would earn nothing extra on this shift. A cent below $898.95 costs
a cent of contribution when Union is six days late.

Repeat `--collection-cap BUYER USD` once per buyer you want to limit.
Zero excludes a buyer from new collections. A cap applies across all
eligible invoice parts. Other buyers retain their normal eligibility.
Each payment adds cash once and restores credit only at its own buyer.

In JSON, compare `eligible_by_buyer_cents` with `available_by_buyer_cents`.
If a capped goal fails, `collection_goal.minimum` stays null.
`best_within_caps` gives the best attainable contribution and the least
payment to earn it, or null if commitments still cannot ship. This is
a conditional comparison. Today's dispatch still uses only cleared funds.

### What can ship before the buyer pays?

The commands below use recorded invoices and other open balances. When accepted
tickets are available, [include unresolved deliveries](#does-the-route-still-fit-after-checking-tickets)
before relying on the remaining credit.

Combine [the load plan](#which-loads-should-go-to-each-mill) with
[the outstanding invoices](#what-is-still-owed-on-the-last-cut) in the same folder.
Give every participating mill a buyer in `buyers.csv`. Include only new loads in
`loads.csv` so earlier invoices count once. Run again when a payment clears or returns.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --dispatch --credit-as-of 2026-12-15
python3 -BI tools/timber_sale "$sale" --dispatch --credit-as-of 2026-12-15 --dispatch-csv > today.csv
```

In this example the original schedule nets $7,766.40. PineCo has $5,999.99 of available
credit at Ridge. The best plan that fits sends three sawlog trucks there and keeps T06 at
Fork. It nets **$8,780.80**, an improvement of **$1,014.40** across the twelve trucks.

| Close of day | Receipt B-2 | T06 | Best delivery net |
| --- | --- | --- | ---: |
| December 15 | Pending | Fork | $8,780.80 |
| December 16 | Cleared and applied | Ridge | $9,172.80 |
| December 18 | Returned | Fork | $8,780.80 |

The fourth Ridge truck needs exactly **$1,369.21** more credit. The report names pending
receipts and shows the gap beyond their allocations to due items. Check B-2 before
requesting money. Its clearance adds **$392** in delivery margin. The payment
itself settles an old invoice. These are alternative dates for the same batch.

Each ticket consumes its gross amount before commission, logging and haul. Fork and
Valley draw on one Union limit. Existing excess must be covered before adding exposure.
The report tests one buyer at a time up to the undisputed amount due, including pending
payments once. It maximizes delivery net, then minimizes the payment needed to reach
that net, then minimizes changes from the original schedule. A collection that rescues
an infeasible batch has no comparable gain. Add `--json` for all conditional routes.

The CSV includes the date, buyer and only the currently feasible assignment. Exit 1
means no complete batch fits today and produces no CSV. The solver bounds each mill by
the cheapest tickets that fit and checks the shared balance across mills. It searches
alternative assignments when a limit binds. It stops with exit 2 and no answer on bad
input or if the run would exceed 4,096 routing solves. The CSV skips hypothetical
searches, so a complex contingency cannot block today's export. Use plain `--dispatch` for
closure and extra-slot comparisons without credit constraints. This offline Sim tool
cannot confirm balances, approve credit, verify road access or book trucks.


### Does the route still fit after checking tickets?

Use `--reconcile` with the [ticket and invoice sheets](#which-deliveries-never-made-it-onto-a-bill)
and the proposed [new loads](#which-loads-should-go-to-each-mill). Keep already delivered
trucks out of the proposed batch. Exclude deliveries covered by these sheets from
`other_open_usd` so the same exposure counts once.

```bash
sale=tools/timber_sale/dispatch_example
python3 -BI tools/timber_sale "$sale" --dispatch --credit-as-of 2026-12-15 --reconcile
python3 -BI tools/timber_sale "$sale" --dispatch --credit-as-of 2026-12-15 --reconcile --dispatch-csv > routes.csv
```

This conservative scenario reserves $1,728 at PineCo and $1,400 across Union's mills.
It adds the agreed value of unbilled tickets and the positive differences on short
lines to the recorded exposure. An unmatched credit or excess on another ticket
cannot offset those amounts. The reserve may overstate exposure while IDs are in dispute.
Billing a load at the agreed amount moves the exposure from the reserve to the invoice.
Cleared, applied payments then release credit. A return reverses that release.

In the example the original schedule exceeds PineCo's limit by **$588.01**.
The best complete plan sends T07 and T09 to Ridge and keeps T08 at Fork.

| What has cleared before dispatch | Best net | Gain over today's best plan |
| --- | ---: | ---: |
| No further receipts | $8,334.96 | $0 |
| Pending B-2 alone | $8,780.80 | $445.84 |
| B-2 and another $1,728 against existing bills | $9,172.80 | $837.84 |

The last step adds **$392** over B-2 alone. One way to cover it is $380.80 on R-1
and $1,347.20 on R-2. The report uses the oldest eligible invoice parts first,
excluding held bills and amounts already in transit. Ticket 007 is still unbilled.
Its value happens to equal the remaining gap. It supplies no collectible money.

Use `--json` to inspect the conditional routes and ticket detail. The CSV marks
`credit_basis` as `invoices_plus_ticket_reserve` and exports only today's full plan.
Exit 1 in dispatch mode means no complete plan fits. Check billing exceptions
separately with `--collections DATE --reconcile` even when a route fits.


### Reconcile inventory, route haul, clear markets and compare rotations

The [inventory kernel](crates/fforest-growth/src/inventory/CONTRACT.md) reconciles independently supplied closing stock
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

The [supplied growth-family posterior](crates/fforest-growth/src/inventory/posterior.rs) combines a frozen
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
falls. The example supplies its own coefficients. [Growth contract](crates/fforest-growth/CONTRACT.md)

The [batch projection adapter](crates/fforest-growth/src/projection_batch.rs) evaluates multiple stands under one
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

The [annual-cycle kernel](crates/fforest-growth/src/cycle.rs) now joins boundary cuts, retained-tree
growth and age-one establishment across multiple stands. Every member evaluation sees the same
post-cut world. All stand records and their logical clocks advance together, so a late failure
or cancellation cannot leave only part of the requested forest a year older. New seedlings enter
after the retained-tree mortality step. The clock also rejects a repeated old-boundary update,
including when a stand is empty or its biological state does not change. Successful cut receipts
feed the existing bucking and custody chain without removing trees a second time. In the `forest_cycle`
example, species coefficients and the trees left after thinning determine diameter growth, height growth
and mortality at each boundary. The two-year run uses synthetic coefficients and supplied planting survival.

The [physical regime compiler](crates/fforest-market/src/regime/physical.rs) joins annual growth, thinning,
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

The [landbase routing kernel](crates/fforest-landbase/CONTRACT.md) searches an explicitly supplied road graph using exact
integer millimetres. Each month selects its own available shortest path; equal distances are resolved by the full
edge sequence, and identical monthly winners merge into one season mask. Routes retain exact road-class totals and
source identities. Missing attachments, seasonal closures, disconnected paths and mixed distance bases produce
explicit gaps. Market attachment must match the mill's haul cell. Off-property and oracle-lane routes retain
Transferred evidence, and resource limits produce errors rather than partial route tables.

The [landbase compiler](ingest/crates/fforest-ingest/src/compile/oracle.rs) runs the external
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

The [process test](ingest/crates/fforest-ingest/tests/oracle_lane.rs) passes prepared CSVs
through a shell recipe, reloads the sealed landbase and reads a stand area and a route.
Independent GIS source compilation, vehicle limits and legal access still need verification.

The [woodflow kernel](crates/fforest-market/src/woodflow/CONTRACT.md) joins those monthly paths to explicitly supplied
product prices and freight costs. Loaded, empty-return, backhaul, loading, queue and unloading charges retain their
own units and evidence. Fixed charges and distance rates produce an exact netback and economic reach, with a single
HalfEven export to millimetres. Each month's actual route retains its distance, costs, remaining margin and any
closure or connectivity gap. Prices for one product or season never silently determine another's reach.

#### Price a route from a sealed landbase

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
harvest or hold, use [the mapped mill comparison](#compare-mills-on-a-sealed-road-network).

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

The [market response kernel](crates/fforest-market/src/market/CONTRACT.md) clears one supplied piecewise supply curve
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

The [price-process kernel](crates/fforest-market/src/market/process/mod.rs) advances checked log-OU,
price-level martingale, two-regime and seasonal scenarios. OU parameters explicitly distinguish a long-run
arithmetic mean from a log-median. Paths use deterministic Philox draws and math, retain unrounded state,
and replay identically across stop/resume boundaries. Each realized price has an effective and availability
time; the released view omits the draw key and hidden state. Monetary export rounds only on request.
These are supplied world conditions, with retained source evidence; calibrated forecasts, sealed-gym
admission and continuous-price harvest-timing certification remain separate work.

The [contract cash kernel](crates/fforest-market/src/contracts/CONTRACT.md) replays supplied lump-sum standing,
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

The [valuation kernel](crates/fforest-market/src/value/CONTRACT.md) evaluates an explicitly supplied recurring cash-flow
schedule at a positive annual discount rate. It computes land expectation value, ranks alternatives before rounding,
retains exact ties, and solves the terminal cash adjustment needed to match another rotation. Annual carry must be
explicitly included or excluded. A supplied denominator retains its admitted physical unit and measurement identity,
so cash per acre, cash per hectare and whole-property cash cannot silently become comparable. Results bind the cash
schedule, rate, economic basis and evidence references. StandingRotation prices each planted age and separates the
cash earned during a projection from the value of the forest remaining at the horizon. The valuation example reproduces
the plan’s 100,000-acre, 30-year comparison of pay-as-cut and capacity-limited delivered sales from supplied prices,
costs and yields.

The [dated-cash DCF kernel](crates/fforest-market/src/value/dcf.rs) extends valuation to actual settlement dates,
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

The [harvest-timing kernel](crates/fforest-market/src/value/timing.rs) compares cutting now with holding under
explicitly supplied prices, yields, carry and bare-land continuation. Its one-step calculation reproduces the
plan's $20.91/tonne break-even price. A sparse finite-state solver chooses a contingent cutting policy and compares
it with every fixed cutting age on the identical price law, retaining exact ties before display rounding. In the
synthetic three-age example, waiting for observed prices is worth $17.50/acre versus $15/acre for the strongest
fixed-age choice. Future realized prices never enter an earlier decision. A martingale check describes the supplied
law; fixed continuation can still create option value. These are exact conditional calculations on a supplied finite
law, marked `NotCalibrated`; continuous-price enclosures and operational harvest authority remain separate work.

The [harvest-path evaluator](crates/fforest-market/src/value/timing/path.rs) now executes that policy against a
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

The [forecast scoring kernel](crates/fforest-verify/CONTRACT.md) admits finite predictive laws with exact probabilities
and provides CRPS, Brier and interval scores, randomized PIT and central coverage checks. Auction scores combine the
published status with the conditional normalized price. Unpublished results remain Missing; outcomes outside the
registered status roster remain Void. Neither becomes a zero loss. Missing-result score bounds use the full frozen
outcome domain. The scorer does not register forecasts, authenticate resolution evidence or issue calibration flags.

For paired comparisons, `ForecastRaceUnit` freezes candidate and baseline predictions, forecast IDs and
weights before resolution. It scores each observed binary outcome with Brier loss or each scalar outcome
with finite-law CRPS on the registered support. Missing, void and redacted slots stay in the denominator
and receive the worst registered difference. The result includes their separate counts, the weighted
mean loss difference and the bounded input for one race update. [Forecast scoring contract](crates/fforest-verify/CONTRACT.md)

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

### Execute supplied management policies

The [policy interpreter](crates/fforest-gym/CONTRACT.md) checks bounded, typed decision
programs before binding their private state. It evaluates available actor observations with
exact quantity and money arithmetic, lazy conditional branches and declared exception hooks.
Company, ownership and stand decisions run in that order. A complete successful decision
returns typed management, sale, reservation, measurement or abstention intents; a late failure
leaves both the state and the emitted batch unchanged.

Policy state and decision records bind the checked program and its supplied coordinate
definitions. Missing observations stay missing, future-known observations refuse, and
critic/evaluation channels cannot enter the actor frame. The `policy_probe` example waits
for a supplied age threshold, emits one final-harvest intent and remembers that decision in
later years. Consumers still admit claims, schedules, product quantities, permissions and
physical feasibility before executing intents. This is the supplied decision kernel for
BD-234; sealed environments, the authoritative policy binary format and full gym evaluation
remain pending.

The [supplied annual environment](crates/fforest-gym/src/env/mod.rs) now executes that policy against a live
multi-stand forest. It stages controller memory, admitted cuts, retained-tree growth, age-one planting,
stand clocks, regeneration deadlines and the closing observation in one transaction. Late failures or
cancellation leave the opening environment unchanged. Seven timestamped, tri-state feasibility and authority
checks are required for every physical action; unsupported sale, reservation, measurement and treatment intents
refuse explicitly. The actor interface receives only its current frame and due decision tiers.

The `annual_policy` example retains 20 trees/ac, cuts 80, then combines 18 retained survivors with 400 planted
survivors to reach 418 trees/ac. The next year reaches 376.2 trees/ac without repeating the cut or establishment.
Discovery checkpoint replay reproduces the complete two-step trace. Final observations are stable at the
horizon, and external truncation preserves continuation. Providers remain trusted, pure supplied inputs;
sealed worlds, subannual phases and financial settlement remain separate work.

The [bounded comparison kernel](crates/fforest-gym/src/score/CONTRACT.md) evaluates fixed-size raw paired
cluster means against caller-reviewed whole-domain support. It computes `alpha/[i(i+1)]` exactly and uses
outward logarithm/square-root bounds for the Hoeffding radius. Both arms' approximation error remains in each
paired interval: an apparent $5/ac gain with $4/ac uncertainty in each arm becomes [-$3,$13], preventing an
unsupported positive conclusion. Breached sample, support or coordinate premises return no numerical bounds.
Every frozen required condition and comparator must clear; a favorable average cannot hide a failing condition.
The record binds the candidate, task, frozen history, units, allocation, proof admission and complete valid input.
`discounted_enclosure` carries exact or outward discounted-cash bounds into score money, converting the declared
currency scale and rounding endpoints outward. It preserves sub-cent uncertainty instead of comparing only
displayed rounded amounts, and refuses overflowing endpoints.
The example uses explicitly synthetic proof admission. Durable alpha spending, authenticated proof review,
sealed confirmation and promotion remain pending.

The [episode operating-cash adapter](crates/fforest-gym/src/score/episode/CONTRACT.md) now connects the
checked policy's complete annual trace to immutable cuts, merchandising, custody, accepted deliveries,
invoices and explicit payments. It checks the complete source chain, retains the original contract history,
requires every action cost and holding interval, and discounts payments at their actual settlement dates.
No second harvest or conversion of an unpaid invoice into cash occurs.

With no arguments, `episode_cash` receives $160,000 from one explicitly supplied payment and deducts $7,000 in
action expenses plus $700 carry, giving $152,300 in partial operating PV at the supplied zero rate.
Without that payment it reports -$7,700 cash and retains the $160,000 receivable. The ending forest,
unsold wood, unpaid invoices and regeneration obligations stay visible and unvalued. The example also runs
a hold policy and feeds the paired operating-cash interval into the bounded comparison, which returns
Inconclusive with its broad one-cluster fixture.

### Compare harvesting with holding

Run two policies on the same synthetic 20 acres. One retains 20% of the trees, makes a final harvest
and replants. The other holds. Supply the delivered price in whole US cents per tonne.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- --settled 230
```

At $2.30 per tonne, the two 1,600-tonne lots bring in $7,360 on day 61. After expenses and carry,
harvesting leaves −$340 in cash against −$700 for holding. **Harvesting leads by $360 in cash,
but holding leads by $1,422 to $2,070 including the ending forest.** The replanted stand ends at
management age 2 with about 376.2 trees per acre, worth $162 to $810 under the supplied table.
The uncut stand ends at age 32 with 81 trees per acre, worth $2,592.

The `--settled` JSON gives whole-property amounts in cents at zero discount. Dates are Unix microseconds.
Both differences subtract hold from harvest. The table bounds each stand using its surrounding
grid corners, priced at age × trees per acre × 100 cents. These deliberately synthetic values
illustrate a decision under uncertainty and have no field calibration.

| `--settled` quote in cents per tonne | `outcome` | Meaning under this table |
| --- | --- | --- |
| 1–274 | `hold` | Holding wins even at the high end of the harvest estimate. |
| 275–294 | `overlap` | The interval spans zero. Neither policy has a clear advantage. |
| 295–4294967295 | `harvest` | Harvesting wins even at the low end. |

Replace `--settled 230` with `--unpaid 10000` to leave two $160,000 invoices open. Harvest cash
falls to −$7,700 and `outcome` is `value_incomplete`. With `--pending-planting 10000`, both
policies get a 2,000-day planting deadline instead of 366 days. The harvest policy takes payment
and defers planting past the handoff. Its $2,000 provision leaves the duty open, so `outcome`
is `requirements_unresolved`. Both cases return a null `guarded_difference_cents`.
The comparison uses supplied requirements and a single simulated episode. It provides no
statistical promotion or sealed confirmation.

### What if the buyer pays later?

Keep the same harvest, replanting, holding policy and $3/tonne price. Change only the days
when the two $4,800 payments arrive. The following run uses 1,000 basis points (10% annually).
The first invoice settles on its due date. The second settles at the end of year two.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --schedule 300 1000 61 730
```

| First payment day | Second payment day | Harvest minus hold, including ending forest | Outcome |
|---:|---:|---:|---|
| 61 | 61 | +$440.03 to +$975.58 | Harvest |
| 61 | 730 | −$317.18 to +$218.37 | Overlap |
| 730 | 730 | −$1,074.39 to −$538.84 | Hold |

Both invoices are issued on day 1 and due on day 61. Each payment can occur on day 1 through
730, counted from January 1, 2029. Use `open` for a missing payment. For example,
`--schedule 300 1000 61 open` counts only the first receipt and withholds the comparison.

`sales` shows nominal cents. The policy values and differences are present values in cents
for the whole property, discounted from actual dates using annual compounding and ACT/365
fixed. The example accepts 0–10,000 basis points. The same annual carry cancels in the
paired cash flows. Even when both payments arrive on day 730, harvesting still leads on
operating cash alone. The ending forest reverses that result under this synthetic model.

### Can the trucks deliver the whole cut?

The harvest produces two 1,600-tonne lots for the same mill. Compare a 10-minute
queue with an 11-minute queue per trip. Keep 43 trucks, a price of $3 per green
tonne, a 10% annual discount rate and payment on day 61 for each delivery.

```bash
for queue in 10 11; do
  cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
    --fleet 300 43 "$queue" 1000 61 61 \
    | jq '{haul, sales: .comparison.sales, outcome: .comparison.outcome}'
done
```

Each truck has one eight-hour shift on day one. A trip carries 25 tonnes and
takes 120 minutes of driving, 30 minutes of loading and the stated queue time.
Three 160-minute trips fit exactly. At 161 minutes only two fit.

| Queue | Trips per truck | Minimum trucks for the cut | Delivered | Left at landing | Nominal receipts |
|---:|---:|---:|---:|---:|---:|
| 10 min | 3 | 43 | 3,200 t | 0 t | $9,600 |
| 11 min | 2 | 64 | 2,150 t | 1,050 t | $6,450 |

The longer queue leaves room for just 550 tonnes of the second lot. The
remaining 1,050 tonnes retain their original cut date in `haul.on_hand`.
With no supplied value for this unsold wood, `comparison.outcome` is
`value_incomplete` and the guarded difference is null. Once all the wood
fits, `comparison` matches `--schedule` at the same price, rate and dates.

Payment days follow the original lot order. Use `open` for an unpaid invoice.
An undelivered lot generates no invoice. If no trip fits, even one truck
cannot finish a turn and `minimum_trucks_for_cut` is null.

### How much of the cut will the mill buy?

A truck can deliver a load only if the mill will take it. In this
example the owner asks $1 per green tonne for the first wood and $2 at
the full 3,200-tonne cut. The mill bids $4 at zero and $3 at its limit of
3,200 tonnes. Both schedules are linear. The same 43 trucks and 10-minute
queue as above can move 3,225 tonnes. The cut and the mill limit bind first.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --clear 100 200 400 300 3200 43 10 0 61 61
```

Give the two asks and two bids in cents per tonne, followed by mill tonnes,
trucks, queue minutes, annual discount in basis points and the two payment
days. Use `open` for either unpaid delivery.

At 3,200 tonnes the buyer still offers more than the seller asks. The
curves leave room to negotiate. The example settles the same cut twice,
once at each end of the price range. Each row is a separate possible sale.

| Price per tonne | Total paid | Harvest minus hold, including ending forest | Better decision |
|---|---:|---:|---|
| $2.00 | $6,400 | −$3,030 to −$2,382 | Hold |
| $3.00 | $9,600 | +$170 to +$818 | Harvest |

Here `ranking_reversal` is true. Even with identical deliveries, the
negotiated price can change the decision. Increase the queue to 11 minutes
and only 2,150 tonnes fit. The truck limit leaves the original curves in
place. The unpriced 1,050 tonnes still at the landing prevent a ranking.

Now lower the mill bids to $3 and $1. Leave the second invoice unpaid.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --clear 100 200 300 100 3200 43 11 0 61 open
```

The curves meet at 6,400/3 tonnes and $5/3 per tonne. Rounding ties to
even gives 2,133,333 kg at $1.67 per tonne. The first lot earns $2,672.
The buyer owes $890.67 on the 533,333 kg accepted from the second lot.
The other 1,066,667 kg remain at the landing. The example reports the
cash and receivable separately and leaves the guarded difference null.

`exact_tonnes` and `exact_usd_per_tonne` retain the fractions before
rounding. A zero shipment issues no invoices. This is a supplied
single-mill simulation with fixed costs. It has no fitted demand,
incremental freight charge or authority to dispatch trucks.

### Can the owner cover the bills before the mill pays?

Put `--funds OPENING_CENTS FLOOR_CENTS` immediately after `--mills`.
Give the owner's cash and the minimum balance to preserve, both in
whole USD cents for the property. This example starts with $7,000.99
and must keep $1 available.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 700099 100 43 10 1000 2 A:320:10:3200:61 \
  | jq '.cases[0].comparison | {outcome, choice: .funding.funded_choice,
      harvest: (.funding.harvest | {required_cents, first_gap_at, worst_gap_cents, ending_cents})}'
```

Harvesting wins on value. The owner pays $5,000 for harvest and
$2,000 for planting up front. That leaves 99¢, a penny below the
floor. The $9,600 receipt on day 61 comes too late to cover that gap.
The owner finishes with $8,900.99 after two annual $350 bills.
Raise the opening to `700100` and `funded_choice` becomes `harvest`.

| Payment day | Minimum opening with a $1 floor |
|---|---:|
| 61 | $7,001 |
| 365 | $7,351 |
| 730 | $7,701 |

The [property cash calculator](crates/fforest-market/src/value/stand_cash/pooled.rs)
charges bills before receipts on the same date. Compare `required_cents`
with `required_if_netted_cents` to see how much same-day netting would
hide. Read `funding.hold` for the cost of keeping the forest. The ending
forest and unpaid invoices contribute no spendable cash.

Each assignment keeps its original bids, ranking and invoice IDs.
`funded_choice` is null if the winner lacks cash or the comparison is
unresolved. This check evaluates the selected plans. It does not search
for a cheaper assignment. Conditional plans still require the indicated
buyer collections. Those earlier payments affect credit only.

### Can the owner afford to lose a buyer?

Mill B offers $4 per green tonne. Its road is 50 km long. At 2 cents
per tonne-km, the owner receives $3. Mill A offers only $3.70, but its
10 km road leaves $3.50. Mill C can take overflow at $1.50 after freight.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 0 2 A:370:10:1600:61 B:400:50:1600:61 C:200:25:1600:61
```

Give the trucks, queue minutes, annual discount in basis points and freight
in cents per green tonne-km. Supply one to five bids as
`NAME:BID_CENTS_PER_TONNE:ROAD_KM:TONNES:PAID_DAY`. Use a distinct
alphanumeric name per mill. A payment day of `open` leaves the bill unpaid.

Each case starts with the same 3,200 tonnes, one shared shift and the
same forest at the start of the episode. Each closure removes just one
buyer. The owner pays the same fixed harvest and planting costs in every
harvest case.

| Closed mill | Buyers of 1,600 tonnes each | Cash received | Harvest minus hold | Better decision |
|---|---|---:|---:|---|
| None | A and B | $10,400 | +$970 to +$1,618 | Harvest |
| A | B and C | $7,200 | −$2,230 to −$1,582 | Hold |
| B | A and C | $8,000 | −$1,430 to −$782 | Hold |
| C | A and B | $10,400 | +$970 to +$1,618 | Harvest |

**What if two mills owe through the same buyer?** Keep every mill open.
Give A and B a combined $10,400 ceiling with $4,800 still outstanding.
The remaining $5,600 covers A's 1,600 tonnes. C can take the other 1,600
for $2,400. The comparison reruns the fleet, custody, invoicing and
decision calculations with those quantities.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 0 2 A:370:10:1600:61 B:400:50:1600:61 C:200:25:1600:61 \
  --debtors P:1040000:480000:0:0:0:0:A+B Q:240000:0:0:0:0:0:C
```

Use `NAME:LIMIT:PRINCIPAL:HELD:PAID:RELEASED:DAY:MILL+MILL` for each
assumed debtor. Give amounts in whole USD cents and cover every outlet
once. Try `P:1040000:480000:0:480000:0:0:A+B` to collect the old
principal before delivery. Change the final day from 0 to 1 to collect
after invoicing. Only day 0 frees room for day 1 shipments. Prior cash
stays outside the harvest score. Each case shows the original assignment's
shortfall, new invoices and remaining room by debtor and collection day.

This optional Sim mode searches whole tonnes on one common shift with up
to three mills and 3,200 tonnes. It maximizes net invoice value before
discounting. Equal values favor higher netback then mill name. Remaining
timber stays at the landing. Use `--capture` separately for freight changes.
Run `rch exec --job -- bash e2e/episode_settlement.sh --case buyer_room`
to compare the example with independent enumeration.

Change C's capacity to 1,000 tonnes. Losing A or B now strands 600 tonnes
at the landing. The comparison stays unranked when wood lacks a sale or a
buyer still owes money. `lost_receipts_cents` measures the change in actual
cash against the all-open case. It can be negative if a replacement pays
and the original buyer does not.

The allocator takes the highest nonnegative bid after freight first and
breaks ties by mill name. Each buyer deducts freight once. Payment dates
affect discounted value after allocation. The examples above use synthetic
roads and bids. All routes share the same assumed truck cycle and payload.
The example supplies no fitted demand, load schedule or dispatch authority.

Payment timing alone can flip the decision. Try two mills that both
leave $3 per tonne after freight, with a 10% annual discount rate.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 1000 2 A:320:10:3200:730 B:400:50:3200:61
```

A wins the tie and pays $9,600 on day 730. Holding wins. Close A and
B pays the same $9,600 on day 61. Harvesting wins. In both cases
`lost_receipts_cents` is zero. Read `comparison.guarded_difference_cents`
to see the effect on present value.

### Compare mills on a sealed road network

Use `--roads` last and omit the road length from each offer. Supply
`NAME:BID_CENTS_PER_GREEN_TONNE:TONNES:PAID_DAY`. The example takes its
January distances from the verified routes for unit 0. It assumes the
3,200-tonne Sim cut is at that unit's access node. The timber volume,
truck cycle and bids remain scenario inputs.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 1000 2 M1:397:3200:730 M2:370:3200:61 M3:999:3200:1 \
  --roads "exchange/FMT-LB-1/$ROOT/artifact.lb1" "$ROOT" 0 \
  GeodesicEllipsoid E1 E1,E2,E3,E4 M1=0,0,0,1 M2=0,0,0,2 M3=0,0,0,3
```

Use the expected landbase root and [original road declarations](#price-a-route-from-a-sealed-landbase).
Include every market cell even if only one mill bids. The sale uses green metric tonnes
and kilometres. It charges the fixed harvest and planting costs through the episode.
The separate haul probe uses short tons, miles and its own cost card.

Run `rch exec --job -- python3 -I e2e/oracle_haul.py` to build and check the
three-mill fixture. M1 offers more per tonne, but its 48.28032 km haul leaves
$3.00 per tonne payable on day 730. M2's 10.25 km haul leaves $3.50 payable
on day 61. M3's road is closed in January. With M2 available, harvest wins
and earns $11,200. Closing M2 leaves $9,600 from M1 and holding wins.

Inspect `inputs.roads.paths` for millimetres, edges, provenance, eligibility and
gaps. Eligibility and ordinary ranking use the exact margin. Each invoice uses
the half-even net price in cents per tonne multiplied by the accepted tonnes.
A loss of half a cent displays as zero and cannot ship. A closed road has a null
price. Put `--receipt-pv`, `--full-cut --debtors …` or `--capture …` before
`--roads` to compare alternatives on the same graph. These calculations establish
neither permission to use the road nor a truck schedule.

#### Check when the mill invoices turn into cash

Save the JSON from a `--mills` run. For example, the first 1,000 tonnes below
earn $3,500 on day one. The remaining 2,200 earn $6,600 on day 61.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 0 2 A:370:10:1000:1 B:400:50:3200:61 > sale.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py sale.json
```

The [sale check](e2e/mill_cash_fa.py) builds the pinned FrankenAccounting
`fa-money` in a temporary export. It needs network access for the pinned source.
It recomputes the per-tonne price from the bid, freight and reported distance.
For each decision and closure, it checks measured loads and individual invoices,
then rolls the new receivables forward. The calendar shows all $10,100 invoiced
before the day-one receipt, $6,600 still open after it and zero after day 61.
An `open` payment has no receipt. Pass several report paths to check them together.
The command emits JSON only after the whole batch reconciles.

The checker builds `episode_value` to recompute `terms` from `inputs`.
Changing the discount rate leaves invoices unchanged but invalidates the
old terms ID. Reformatting the JSON changes only the hash of the file.
To check just this ID on the original canonical output, run
`episode_value --check-mill-terms < sale.json` with the built example.
The ID covers the inputs. It cannot authenticate their source or certify
the resulting assignment.

For reports with `--debtors`, the [buyer check](e2e/buyer_balances.py) also
applies each payment to its own open item in FrankenAccounting's pinned
in-memory `fa-reference` model. Each buyer gets a separate credit ceiling.
The check compares the amount remaining on the item, total receivables
and cash after each movement. Look under `cases[].buyers` for principal,
holdbacks, room after delivery, later collections and unpaid invoice IDs.
The new-sale calendar excludes cash from prior work.

With `--funds`, the checker also reconstructs the two operating calendars
from the example's fixed bills and the individual receipts. It checks
the lowest balance and the closing balance on each date using FA money
arithmetic. The file hash covers the owner inputs. The bid terms ID
stays the same when only the owner's balance changes.

Use reports from the current example. The check assumes the supplied
route data, opening balances and load assignments. It reconstructs the
credit gap on the unconstrained choice. It skips freight-change scenarios
and assumes the supplied credit-constrained allocation. It leaves company
books untouched. Run `rch exec --job -- python3 -I e2e/mill_cash_fa.py --self-test`
to exercise both types of road input and the planted errors.

#### Follow the deliveries into a disposable accounting book

Run the [scratch comparison](e2e/fa_scratch.py) to check what persists
across separate invocations of `fa`. The first command uses the fixed
[sale fixture](tests/fa_probe/sale.json). The second takes a newly generated
mill assignment through the same accounting commands.

```bash
rch exec --job -- python3 -I e2e/fa_scratch.py
rch exec --job -- python3 -I e2e/fa_scratch.py nominal \
  --mills 43 10 0 2 A:370:10:1000:1 B:400:50:3200:61 \
  --debtors P:1120000:110000:0:110000:0:1:A+B
```

Read `example.deliveries` to match each simulated invoice to its journal
entry and receipt. The three loads in this example invoice $10,100. The
buyer pays $3,500 on day one and $6,600 on day 61. An additional $1,100
from earlier work frees credit but stays out of the new-sale journal.
The [independent calendar](e2e/mill_cash_fa.py) and the journal must agree
after invoicing and after each day of collections.

Choose `nominal` or `receipt_pv` before `--mills` for the case with all
mills open. Append the closed mill's name as in `receipt_pv:A` to journal
the [sale with A closed](#what-if-a-mill-was-closed-on-the-first-cut).
The script supplies the discounting flag when needed.
Use the usual bids, optional `--debtors` and optional `--roads` last.
Add `--funds OPENING FLOOR` immediately after `--mills` to include the
owner's cash check. Both numbers are cents. The journal covers timber
invoices and receipts only.
Without a positive invoice it reports `no_positive_invoice` and skips book
creation. Use `--self-test` alone to run the fixed and generated cases.

This builds development versions of `fa` and `fa-verify` from the exact
source revision in an isolated directory. It marks the evidence as
`AgentUpload` and simulates a second reviewer in the temporary book.
It checks both kinds of retry, replays a retained historical balance,
and runs the standalone verifier on the original bundle and a damaged copy.
All books are temporary. These checks confer no human approval, production
posting authority or release qualification.

To keep the evidence, request a new directory. The checker exports one
bundle and one signed receipt for each balance, then verifies them again
after removing the scratch book. It refuses to replace an existing path.

```bash
rch exec --job --result-dir timber-proof -- python3 -I e2e/fa_scratch.py \
  --proof-out timber-proof > comparison.json
```

In this fixed case, the first balance has $9,600 receivable. The closing
balance has $9,599.99 cash and 1¢ receivable. Keep the original
`comparison.json` separately. It contains the expected certificate IDs
and the scratch checkpoint's public key. With a trusted `fa-verify`
from the recorded source, a recipient can check the whole export offline.

```bash
python3 -BI e2e/fa_scratch.py --verify-proof comparison.json timber-proof "$(command -v fa-verify)"
```

Use a directory containing only the exported files. The command checks
their names and hashes, then runs the supplied verifier against each
expected certificate and signed receipt. On success it prints
`verified_sim_reports`, the stages, the hashes of the saved result and
verifier, and `balances` in USD cents. It needs no book, network or build.

For each stage, `cash_cents` is cumulative timber cash and `new_cash_cents`
is the increase since the preceding certified balance. The reader compares
the verifier's cash, receivables and sales rows with the saved amounts and
report sequence. An inconsistent result fails even if the files verify.
The balances alone cannot establish who paid, when a delivery took place,
or whether any real money changed hands.

The same option works before `nominal` or `receipt_pv`. A run without a
positive invoice produces no proof files. A recipient who gets the key
and files from one untrusted source can check internal consistency only.

#### Can I journal the sale I already saved?

Use `--from-sale` with the original episode report and the assignment you
want to try. For example, start with [the two buyers and A closed](#what-if-a-mill-was-closed-on-the-first-cut).
Keep the original `sale.json` in the project directory and choose a new
proof directory.

```bash
rch exec --job --result-dir sale-proof -- python3 -I e2e/fa_scratch.py \
  --proof-out sale-proof --from-sale sale.json receipt_pv:A > comparison.json
jq '.example | {choice, report_sha256, shipped_tonnes, stranded_tonnes, snapshots}' comparison.json
rch exec --job -- python3 -I e2e/fa_scratch.py --reprice-proof \
  comparison.json sale-proof invoiced sale.json receipt_pv:A \
  --mills 43 10 1000 2 A:320:10:3200:61 B:320:10:3200:61 > next.json
```

The journal reads the report once before building. It checks the terms,
invoices, buyer limits and payment calendar, then posts just the selected
assignment. Carry the same bytes and assignment into `--reprice-proof`.
Even changing indentation changes the report hash. Use `closing` in the
last command to see the position after scheduled payments.

For a plain nominal sale, use `nominal`. A dated selection requires a
report with `--receipt-pv`. Repricing also needs `--funds`, `--debtors`
and positive invoices on the first sale. This is a consistency check on
a supplied simulation. It does not authenticate who produced the file.

### Which mill should I choose if payment dates matter?

Append `--receipt-pv` after the bids to compare the usual invoice choice
with the allocation that maximizes discounted net receipts. Both use the
same cut, trucks, roads, bids and payment dates. Each simulation repeats
the comparison with each mill closed in turn.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 1000 2 A:320:10:3200:730 B:400:50:3200:61 --receipt-pv \
  | jq '{invoice: .cases[0].comparison.outcome,
         dated: .receipt_pv.cases[0].comparison.outcome,
         gain: .receipt_pv.cases[0].receipt_gain_cents}'
```

With both mills open, the nominal tie sends 3,200 tonnes to A. The dated
choice sends them to B. Both pay $9,600 after freight. Receiving it on
day 61 instead of day 730 adds **$1,514.41 to $1,514.42** in present value
at 10%. The guarded choice switches from holding to harvesting. Even
raising A's bid to 360 cents per tonne leaves B ahead by $456.56 to $456.57.

Compare `cases` with `receipt_pv.cases` for the same `closed` mill.
The gain bounds cover the change in receipts alone. Use
`comparison.guarded_difference_cents` for harvest versus hold, which
also accounts for expenses and the ending forest. Unsold timber still
withholds that decision. These are assumed dates. Every offer must give
a payment day. Use the ordinary comparison to study an open invoice.

You can put `--debtors` after `--receipt-pv`. Each invoice consumes its
full nominal amount before any same-day collections. A later receipt
can be worth less today without freeing any credit at delivery.
Within the dated cases, `original_shortfall_cents` measures the gap
for the best dated choice before applying buyer limits. For example,
with the higher A bid above, cap B at $3,000. B could take all 3,200
tonnes but can finance only 1,000 of them. The remaining 2,200 go to A
if its limit allows. The extra room needed to send everything to B is $6,600.
Run the fixed-load `--capture` comparison separately.

Read `available_tonnes` as the physical mill limit and `assigned_tonnes`
as the load selected. `shortfall_after_principal_cents` shows what would
still be missing if the buyer paid all outstanding principal before
delivery. With $6.01 missing, $6 of principal and 1¢ held until tomorrow,
`prior_collection_can_restore` is false. The remaining cent prevents the
original assignment even if the buyer pays the entire $6 today.

### How much must the buyer pay before the whole cut can ship?

Two mills share a buyer with an $11,200 limit. The buyer owes $1,600
from an earlier sale and expects to pay it on day 1, after new invoices
are issued. That leaves $9,600 available at dispatch. Mill A offers
$3.50 per tonne after freight on day 61. B pays $3 on day 730.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730 \
  --full-cut --debtors P:1120000:160000:0:160000:0:1:A+B \
  | jq '.full_cut.cases[0] | {status, plans:
      [.minimum_collection, .first_harvest, .highest_pv] | map({
        additional_day0_cents, tonnes: [.mills[].assigned_tonnes],
        decision: .comparison.outcome})}'
```

The dated choice sells 2,742 tonnes to A and one to B. It leaves 457
tonnes unsold, so the owner cannot compare the full harvest with holding.
`--full-cut` keeps that result under `receipt_pv` and prices complete sales.

| Complete sale | Extra principal needed by day 0 | Where the 3,200 tonnes go | Decision |
|---|---:|---|---|
| Least additional collection | $0 | B | Hold |
| First clear harvest win | $556.50 | 1,113 to A and 2,087 to B | Harvest |
| Highest present value | $1,600 | A | Harvest |

At **$556.50**, `first_harvest` puts the advantage of harvesting over
holding between $0.05 and $535.60, including the ending forest.
At $556.49, `one_cent_below` shows that the best sale can use only
$556 of that room. The next whole tonne at A would cost another 50¢
of credit. The advantage ranges from −$0.91 to $534.63, so either
decision could win.

If the first feasible plan already wins, there is no cheaper complete
plan. If even the highest-value sale cannot win, both fields are null.

Change the opening principal from `160000` to `160001` cents. Selling
everything to B now requires one cent before dispatch. The amount needed
to obtain the best price can be much larger than the amount needed to
ship all the wood.

The comparison requires dated bids and `--debtors`. It repeats for each
single mill closure. `physical_shortfall` means the trucks or eligible
outlets cannot take the cut. `buyer_limit` means even collecting every
outstanding principal balance would leave too little credit. Both return
null plans. The simulation moves scheduled principal forward first and
leaves holdbacks on their original schedule. Old payments never count as
new timber revenue. No collection or load is dispatched.

### When would a second cut fit the same buyer limits?

Save one simulated sale with buyer limits, then supply the next bids. Choose
`nominal` or `receipt_pv` from the first report, optionally followed by
`:MILL` for a closure on that sale. The command carries the selected
invoices, buyer assignments and credit limits forward.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 1000 2 A:320:10:3200:1 B:320:10:0:61 \
  --debtors P:1120000:160000:0:160000:0:61:A+B > prior.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py --next-cut prior.json nominal \
  --mills 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730
```

| Point in the prior sale | Available credit | Best complete sale with that credit |
|---|---:|---|
| Day 1, after invoicing | $0 | None |
| Day 1, after the mill pays | $9,600 | B takes 3,200 tonnes. Holding wins. |
| Day 61, after the older invoice clears | $11,200 | A takes 3,200 tonnes. Harvesting wins. |

Read `first` for the first complete sale and first harvest win with each
single mill closed in turn. In `snapshots`, a day-one request for $556.50
of earlier payment would make harvesting win. That amount stays conditional.
The command assumes no other collections at each snapshot. It never frees
credit for an open invoice merely because the due date passed.

Use the same mill names, dated offers and optionally `--roads` last. The
command supplies `--full-cut` and `--debtors`. Each snapshot compares a
separate standardized cut with payment dates relative to that cut. Prices,
the January road season and the truck cycle stay fixed. This comparison
omits changes in standing inventory, waiting costs and actual dispatch dates.

#### What if a mill was closed on the first cut?

Two buyers offer the same $9,600 after freight. P pays on day 30 at A.
Q pays on day 61 at B. Closing A changes the next cut's financing even
though the first sale has exactly the same invoice total.

```bash
rch exec --require-remote -- cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 1470100 100 43 10 1000 2 A:320:10:3200:30 B:320:10:3200:61 --receipt-pv \
  --debtors P:1200000:0:0:0:0:0:A Q:1200000:0:0:0:0:0:B > sale.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py --next-cut sale.json receipt_pv:A \
  --by-day 30 --mills 43 10 1000 2 A:320:10:3200:61 B:320:10:3200:61 \
  | jq '{prior_choice, prior_closed, prior_invoiced_cents,
         day30: .snapshots[-1] | {owner, buyers, advance: .contingency.payment_cents}}'
```

| First sale | Timber cash by day 30 | Owner cash after reserving first-cut costs | Early payment to keep both destinations available |
|---|---:|---:|---:|
| Both open or B closed | $9,600 | $16,601 | $0 |
| A closed | $0 | $7,001 | $7,200 from Q |

When A closes, Q owes $9,600 against its $12,000 limit. That leaves
$2,400 of room. An early $7,200 restores enough credit to send the next
3,200 tonnes to B if A closes again. The next cut still considers both
mills open, A closed and B closed. Keep both names in the new bids.

To rehearse that payment and the $2,400 still due on day 61, use
`--settle-through 61 --early-payment 30 after_collections - contingency`
with `sale.json receipt_pv:A` and the same deadline and next bids.
Keep `receipt_pv:A` when [repricing a verified balance](#how-much-will-still-arrive-on-the-original-payment-date).
Invoice IDs can repeat in different assignments of the same sale.

#### When buyer credit returns before owner cash

Save a sale with both `--funds` and `--debtors`. The same second-cut
command then reports the first dates supported by both credit and cash.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 1050099 100 43 10 1000 2 A:370:10:1200:1 B:320:10:3200:61 \
  --debtors P:2000000:110000:0:110000:0:1:A Q:2000000:0:1:0:1:7:B > prior.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py --next-cut prior.json nominal \
  --mills 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730 \
  | jq '{first: .first[0], dates: [.snapshots[] | {when, owner,
      funding: .cases[0].best_complete_now.funding}]}'
```

Both mills can finance the next cut on day one. The owner starts with
$10,500.99, sets aside all $7,700 of first-cut costs, and preserves a
single $1 floor across the two cuts.

| Point in the first sale | Cash available for the next cut, including its floor | Harvest cash gap |
|---|---:|---:|
| Day 1 before collection | $2,800.99 | $4,200.01 |
| Day 1 after collecting $4,200 | $7,000.99 | $0.01 |
| Day 7 after a prior holdback clears | $7,000.99 | $0.01 |
| Day 61 after collecting $6,000 | $13,000.99 | $0 |

One more cent at opening moves `first_funded_harvest` from day 61 to
day one. `first_funded_complete` asks only whether the selected complete
sale can be financed, even if holding wins. Both dates are calculated
separately for each closure. A second cut cannot repair a shortfall on
the first one. The simulation credits only new timber payments collected
by that point. It gives no credit for future first-cut receipts, older
principal, released holdbacks or borrowing.

#### Which payment would let the second cut go ahead?

In the funded example above, look at
`.snapshots[1].cases[0].early_payment.harvest`. After A pays on day one,
**one cent from B** would cover the remaining cash gap. The report names
the invoice, shows its scheduled day and leaves the other $5,999.99 on
B's invoices outstanding. The scheduled result still says day 61.

Each funded snapshot tests two fixed allocations and searches for the
least payment for a full sale and for a winning harvest. `complete` uses the
sale needing the least extra buyer credit. `harvest` uses the first sale
where harvesting clearly beats holding. A missing target is null. For
each target, every buyer must cover its own credit shortage. Those same
cents also fund the owner. The minimum payment is the larger of the total
credit shortage and the owner's cash gap, provided the right buyers owe
enough. This minimum applies to the displayed loads. Other mixes may
need less cash.

For example, replace the first sale in the command above with this one
and run the same `--next-cut` command.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 700100 100 43 10 1000 2 A:320:10:3200:61 B:320:10:0:61 \
  --debtors P:1120000:0:0:0:0:0:A+B > prior.json
```

P owes $9,600 across both mills and has $1,600 of credit left. Before
any receipts, the three alternatives look like this.

| Target | Credit gap | Cash gap | Conditional payment | Tonnes to A after repricing |
|---|---:|---:|---:|---:|
| Complete sale to B | $8,000 | $8,400 | $8,400 | 800 |
| Least payment for a funded sale | $8,050 | $8,050 | $8,050 | 100 |
| First harvest win | $8,556.50 | $7,700 | $8,556.50 | 1,113 |

**Sending 100 tonnes to A saves $350 in upfront collections.** Read
`early_payment.minimum_funded` for this split. A pays $350 before the
annual bills. B takes the other 3,100 tonnes. At $8,049.99 there is no
whole-tonne mix that fits both the cash floor and the buyer limit.
At $8,050 the owner can finance the cut, but holding still wins.

The search covers one to three mills, separately for each closure.
It minimizes the payment needed to fund a complete delivery. On a tie
it keeps the original complete plan if possible, then prefers less
credit relief and breaks remaining ties by mill order. A null result
means no mix can be funded from these invoices at this point.

For a `conditional` payment, read `replay.selected` for the mill mix,
decision and funding after applying it. Check `replay.changed` before
using the result. A higher-priced mill can win when given free choice
and pay too late to cover the bills. The simulator applies partial
payments to specific first-sale invoices in FrankenAccounting, then
reruns the mill selection. Earlier scheduled receipts come first within
the buyer requirements, with undated items last. An undated item has
no promised payment. No one is contacted and no book is changed.

`ready` needs no payment. `insufficient_invoices` identifies missing
amounts by buyer or for the owner. `past_cash_gap` means the owner
already missed the cash floor, including bills due before that day's
receipts. Neither case proposes a payment.

#### How much would make a funded harvest beat holding?

Use `early_payment.minimum_harvest` for the smallest early payment that
covers both buyer limits and all dated bills while keeping the lower
bound of the harvest advantage above zero. Among equally affordable
winning splits, the search picks the highest discounted receipts.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 700100 100 43 10 1000 2 A:320:10:3200:61 B:320:10:0:61 \
  --debtors P:3000000:0:0:0:0:0:A+B > prior.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py --next-cut prior.json nominal \
  --mills 43 10 1000 2 A:369:10:3200:730 B:220:10:3200:61 \
  | jq '.snapshots[0].cases[0].early_payment.minimum_harvest'
```

In this simulation A pays on day 730, after the last bill. B pays
earlier but offers less. A full sale can be funded for $7,700.
**The first strict harvest win needs $7,918**, with 2,959 tonnes
to A and 241 to B. At $7,917.99, one more tonne must go to B and
the guarded comparison overlaps zero. Read `one_cent_below.plan` for
that split. A null plan means no full sale fits the smaller budget.

Keep the quoted loads to get this result. Automatic selection sends
everything to A and needs $8,400. The report also shows when a winning
mix first needs no early payment in `first_any_funded_harvest` and when
the automatic selection can be funded in `first_funded_harvest`.

#### Would waiting remove the need for early payment?

Add `--by-day 60` between `nominal` and `--mills` in the preceding
`--next-cut` command. Read `.by_day.cases[0].least_payment` and
`.by_day.cases[0].windows`. Up through day 60 the minimum is $7,918.
With `--by-day 61`, the scheduled $9,600 collection brings it to zero.
The comparison holds the bids fixed and assigns no cost to waiting.

Use days 1 through 730. Each window includes its endpoints. Day one
distinguishes invoicing from collection. A missed bill ends the window
before that day even if the buyer ledger has no event then. The report
also prices the deadline itself. To rehearse a payment on a day between
events, give the same day as the deadline and select `after_collections`.

#### What if a mill closes after collection?

Read `snapshots[].contingency` for one collection that keeps a winning
dispatch available with all mills open or any one closed. This assumes
that losing a destination leaves the earlier invoices collectible.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 1470100 100 43 10 1000 2 A:320:10:1600:61 B:320:10:1600:61 \
  --debtors P:1200000:0:0:0:0:0:A Q:1200000:0:0:0:0:0:B > split.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py --next-cut split.json nominal \
  --by-day 60 --mills 43 10 1000 2 A:320:10:3200:61 B:320:10:3200:61 \
  | jq '{windows: .by_day.contingency, offer: .snapshots[-1].contingency}'
```

With both mills open, no early payment is needed. Closing A requires
$2,400 from Q. Closing B requires $2,400 from P. **Before the closure is
known, the minimum is $4,800.** Each buyer must free its own credit.
If the two mills instead share the line `P:1680000:0:0:0:0:0:A+B`,
$2,400 covers either closure. Waiting until day 61 needs no early payment.

Each buyer covers its largest shortfall across the proposed plans.
Those payments also cover the largest cash requirement because only
one plan runs. `fixed_menu_cents` gives the price of keeping each
independent `minimum_harvest` allocation.

With three mills, coordinating the loads can lower that price. Try
these bids and buyer lines in place of the two-mill example.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 1470100 100 43 10 1000 2 A:320:10:1000:61 B:320:10:1000:61 C:320:10:1200:61 \
  --debtors P:660000:0:0:0:0:0:A Q:660000:0:0:0:0:0:B R:720000:0:0:0:0:0:C > three.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py --next-cut three.json nominal \
  --by-day 60 --mills 43 10 1000 2 A:320:10:3200:61 B:320:10:3200:61 C:320:10:3200:61 \
  | jq '.snapshots[-1].contingency'
```

The independent loads need $4,800. Collecting **$1,200 from each of
three buyers** allows each surviving pair to take 1,600 tonnes apiece.
That saves $1,200. The simulator first finds the least credit needed
for every pair, allowing for shared lines. It also respects the largest
independent harvest threshold. It then tests a payment at that lower
bound with no more collections available, checking every load against
the dated bills and the decision to hold.

If that trial fails, `bound_trial.rejected_closures` identifies where
it fell short. For each rejected pair the simulator uses the harvest
comparison to find the first winning whole tonne at the better outlet.
It then finds the least joint payment that covers those loads, the
credit limits and every bill. The new plan must pass with no further
collection. Read `winning_edges` for the adjacent tonne comparisons and
`one_cent_below` for the first budget that cannot cover all outcomes.

For example, change just the **next** bid at C to `C:320:10:3200:475`.
Now $3,600 would leave too much timber at the late-paying mill. Either
early mill needs to take at least 1,746 tonnes when paired with C.
Collecting $1,638 each from P and Q and $762 from R covers all three
closures for **$4,038**, saving $762 over the independent loads.

Check `plans[].target` against `plans[].automatic` to see how the loads
change when mills are reselected. If `replay.automatic_funded` is false,
retain the quoted loads to keep the guarantee. A missing winning plan
appears in `blocked_closures` (`null` means all open) and prevents an
offer. `first_contingency_ready` gives the first zero-payment opportunity
within the simulated dates.

#### Which payment should I rehearse before the deadline?

Use `--least-payment - contingency` to cover every single closure.
For a known closure use `--least-payment A minimum_harvest` (A closed)
or `--least-payment - minimum_harvest` (all open). Choose a deadline
with `--by-day`. The command picks the earliest opportunity with the
smallest early payment, including scheduled receipts on that date.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills --funds 1470100 100 43 10 1000 2 A:320:10:1600:30 B:320:10:1600:61 \
  --debtors P:1200000:0:0:0:0:0:A Q:1200000:0:0:0:0:0:B > staggered.json
rch exec --job --result-dir chosen-proof -- python3 -I e2e/fa_scratch.py \
  --proof-out chosen-proof --least-payment - contingency staggered.json nominal \
  --by-day 60 --mills 43 10 1000 2 A:320:10:3200:61 B:320:10:3200:61 \
  > chosen.json
jq '.example | {collection_choice, snapshots, verified_after_removal}' chosen.json
```

At issue both buyers would need to pay $2,400 early. P pays $4,800
on day 30 under the original terms. Through day 60, only Q needs to
pay $2,400 early. The journal records P's scheduled receipt first,
then Q's conditional payment. It leaves $2,400 open.

With a day-61 deadline both payments arrive on schedule. The decision
is `wait`. A `ready` choice needs no payment at issue and `unavailable`
means there is no winning window. These three choices skip the journal
and produce no proof directory. Omit `--result-dir` and `--proof-out`
when checking an unknown outcome. To preview all choices without
building the journal tools, read `by_day` from `--next-cut`. The
reduction in early payment measures how much less cash must arrive early.

#### Verify the conditional payment in a disposable journal

Recreate the [one-cent example](#when-buyer-credit-returns-before-owner-cash)
with the $10,500.99 opening. Then run

```bash
rch exec --job --result-dir early-proof -- python3 -I e2e/fa_scratch.py \
  --proof-out early-proof --early-payment 1 after_collections - harvest \
  prior.json nominal --mills 43 10 1000 2 A:370:10:3200:61 B:320:10:3200:730 \
  > early.json
jq '.example | {snapshots, early_payment, verified_after_removal}' early.json
```

Choose the day and phase shown in `snapshots[].when`, then the closed
mill (`-` keeps all open) and `complete`, `minimum_funded`, `harvest` or
`minimum_harvest`. For the [closure example](#what-if-a-mill-closes-after-collection),
use `--early-payment 60 after_collections - contingency` followed by
the same arguments starting at `split.json`. The journal applies the
two $2,400 payments once and leaves $4,800 outstanding.

The command recomputes the payment from the prior sale and next bids. It opens a
scratch book only for a conditional result. The first sale creates
$10,200 in receivables. A pays $4,200 and the simulated cent from B
leaves $5,999.99 open. Only the last snapshot is conditional.

By default the journal stops there. It excludes the later payment, older debt,
the next delivery and the owner's starting balance. An invoice ID
identifies a delivery slot within a single assignment. Keep the prior
report hash and selected choice with it. The two exported proofs cover
the balance at invoicing and after the conditional payment. Use the
[offline verification steps](#follow-the-deliveries-into-a-disposable-accounting-book)
with `early-proof` and `early.json`. These simulated balances give no
evidence that a buyer has agreed to pay.

#### How much will still arrive on the original payment date?

Use the [staggered sale](#which-payment-should-i-rehearse-before-the-deadline)
above. Add `--settle-through 61` before `--least-payment` or
`--early-payment` to follow the first sale through the end of day 61.
The dispatch deadline stays at day 60.

```bash
rch exec --job --result-dir settled-proof -- python3 -I e2e/fa_scratch.py \
  --proof-out settled-proof --settle-through 61 --least-payment - contingency \
  staggered.json nominal --by-day 60 --mills 43 10 1000 2 \
  A:320:10:3200:61 B:320:10:3200:61 > settled.json
jq '.example | {snapshots, settlement, verified_after_removal}' settled.json
```

Q pays $2,400 early on day 30. Only **$2,400** of the original $4,800
arrives on day 61. The two receipts apply to the same delivery.
The cash lead lasts 31 days, or 7,440,000 cent-days. This measures
timing only. The simulation assigns no interest or waiting cost.

`settlement.events` compares scheduled and adjusted timber cash and
shows credit available per buyer before any second sale. Older payments
and released holds free credit only. An undated balance stays open.
Choose a day from the selected payment through day 730, inclusive.
A day-one payment after invoicing precedes that day's scheduled receipts.
The simulation stops at the chosen day even if some invoices remain open.

When another receipt posts, the [offline check](#follow-the-deliveries-into-a-disposable-accounting-book)
requires `invoiced`, `conditional` and `closing` together.

```bash
python3 -BI e2e/fa_scratch.py --verify-proof settled.json settled-proof "$(command -v fa-verify)"
```

| Verified balance | Cumulative cash | Cash added | Open invoices |
|---|---:|---:|---:|
| Invoiced | $0 | $0 | $9,600 |
| Conditional | $7,200 | $7,200 | $2,400 |
| Closing | $9,600 | $2,400 | $0 |

The conditional balance includes P's scheduled $4,800 and Q's early
$2,400. Adding those receipts again to closing cash would count them twice.

To try a revised bid from B at day 30, use the `conditional` balance.
Keep the trusted comparison, its proof directory and the original funded sale
together in the project directory. Run the simulation with the same assignment
and the new bids.

```bash
rch exec --job -- python3 -I e2e/fa_scratch.py --reprice-proof \
  settled.json settled-proof conditional staggered.json nominal \
  --mills 43 10 1000 2 A:320:10:3200:61 B:321:10:3200:61 > revised.json
jq '{proof, open_timber, buyers: .snapshot.buyers, contingency: .snapshot.contingency}' revised.json
```

Keep only the exported `.fab` and `.receipt` files in the proof directory.
If a shared Mac volume adds files such as `._closing.receipt`, restore the
original export on a filesystem that preserves the exact file list.

Before fetching the accounting tools, the command checks that the selected
stage exists, all proof files match the trusted comparison, and the original
sale bytes and assignment match. It keeps those two input documents in memory.
After the build, it rechecks the files, verifies the reports with `fa-verify`,
audits the sale and prices the next cut with the remaining invoices. The reports certify
aggregate balances. The simulation takes the invoice allocations from the
trusted comparison and checks their posting order against the sale and
payment schedule. Look at `open_timber`
to see what Q still owes. A payment proposed under `contingency` is a new
scenario. The command makes no journal entry. Use only simulated inputs
on the remote worker.

With no further receipt, `closing` already covers the early payment. Read
`settlement.payment_balance` for the applicable proof name.
The ready, wait and unavailable choices still produce no journal.

To rehearse the two- and three-mill examples from the archived Sim reports,
run the following on RCH with Python 3.10 or newer. Cargo passes the freshly
built example to the replay. The same executable checks the original terms,
prices the revised bids and reruns each single-mill closure.
Add `"--settle-closures"` before `"--cargo-episode"` in the runner list to
also build the scratch journal CLI and replay the two first-sale journals above.

```bash
rch exec --require-remote -- cargo run -j 2 --locked -p fforest-cli --example episode_value \
  --config 'target."cfg(unix)".runner=["python3","-BI","e2e/check_verified_cut.py","--cargo-episode"]'
```

### Can an omitted haul bill make the next job look affordable?

Use the two-load Sim example to check a carrier's work against actual
custody exits. The [carrier schedule](crates/fforest-cli/examples/episode_value/haul.json)
sets the first bill to $1 and the second to 1¢. With $1.01 available
before reservations, paying both leaves zero for a new 1¢ job.

```bash
haul=crates/fforest-cli/examples/episode_value/haul.json
cargo run -q -j 2 --locked -p fforest-cli --example episode_value -- \
  --source-coverage "$haul" > roster.json
jq -cS '{
  roster_sha256,
  groups: [{group:"trip",owner:"woodlot",recipient:"carrier",unit:"USD@v0",
            at:.roster.exits[0].at,role:"haul",signed_cents:-101}],
  parts: [.roster.exits[] as $e | $e.components[] |
          {source,lot:$e.lot,group:"trip",part:1,of:1,signed_cents:(.signed_cents|tonumber)}]
}' roster.json > haul-report.json
cargo run -q -j 2 --locked -p fforest-cli --example episode_value -- \
  --source-coverage "$haul" haul-report.json \
  | jq '{status, reason, reserved_cents, additional_cents, remaining_cents, job_funded}'
```

The command rebuilds custody before invoicing on each run. Supply the
original carrier terms separately from the report. The example above
constructs a matching workpaper for demonstration. A real coverage check
needs independent detail and a separately frozen source population.

Number split parts from 1 through `of`. Keep reversals in separate
groups. A reversal alone cannot supply cash. A prior reservation counts
once against the gross opening. An explicit zero charge remains visible.
Missing terms, mismatched lots, stale evidence or missing detail put
the job on hold with no funding verdict. This example changes no book.
Run `rch exec --job -- bash e2e/episode_settlement.sh --case source_coverage`
for all 16 combinations of declared and submitted charges.

### Who keeps the freight saving?

Suppose hauling gets cheaper. The buyer deducts 1 cent per tonne-km
instead of 2. Keep the same trucks, buyers, loads and payment dates.
The owner would spend $700 up front to make the change under delivered
sales. Under either fixed standing sale the buyer handles the haul.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 0 2 A:370:10:1600:61 B:400:50:1600:61 C:200:25:1600:61 \
  --capture 1 70000 910000 250 1 > capture.json
jq '.cases[] | [.closed, .capture.total_surplus_cents,
    .capture.pay_as_cut.owner_cash_change_cents,
    .capture.delivered.net_change_cents]' capture.json
```

After `--capture`, give the lower freight rate, the one-time delivered
cost in cents, the lump sum in cents, the pay-as-cut price in cents per
green tonne and the payment day for both fixed contracts. Use `open`
for an unpaid bill. All five terms are required.

The lump sum bills $9,100 at closing. Pay-as-cut bills $8,000 on the
supplied scale of 3,200 commercial tonnes at $2.50, even if the buyer
leaves some wood at the landing. Under both fixed contracts the owner
earns **zero extra cash** from cheaper haul. The buyer keeps the saving.
Under delivered sales the owner receives the saving on paid loads.

| Closed mill | Freight saved | Extra owner cash on delivered sales | After the $700 cost |
|---|---:|---:|---:|
| None | $960 | $960 | +$260 |
| A | $1,200 | $1,200 | +$500 |
| B | $560 | $560 | −$140 |
| C | $960 | $960 | +$260 |

With B closed the loads travel only 10 and 25 km. There are too few
tonne-kilometres left to recover the investment. These figures isolate the
freight change within each case. The original harvest comparison stays
unchanged. No new buyer or additional load enters the calculation.

Change B's payment day to `open`. With all mills available, the owner
still has a $960 allocation, but collects just $160 extra. The other
$800 remains on the invoice. The net cash change is now **−$540**.
Check `capture.delivered.net_change_pv_cents` for the discounted change
using actual settlement dates. The cost falls on day zero even if no
wood ships. Other incremental costs are assumed zero. These are
alternative synthetic contracts on one cut. Do not add their proceeds.

### What if the trucks come back?

Add `--return DAY TRUCKS QUEUE_MINUTES PAID_DAY` to collect the remaining
wood in a second shift. For the 11-minute queue above, 14 trucks with a
10-minute queue on day two can carry the last 1,050 tonnes.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --fleet 300 43 11 1000 61 61 --return 2 14 10 62 \
  | jq '{shifts: .haul.shifts, sales: .comparison.sales, outcome: .comparison.outcome}'
```

The first two invoices still pay $6,450 on day 61. The third pays $3,150 on
day 62. Each entry in `haul.shifts` shows the opening tonnes, completed
deliveries, unused capacity and remaining stock for that shift. The totals
in `haul` cover both shifts.

Count days from the cut. The return can occur on days 2–729. Its payment
day applies to each new invoice and must fall between the return and day
730 inclusive. Use `open` to leave those invoices unpaid. Each invoice is
due 60 days after delivery. A due date alone generates no cash.

**When does waiting change the decision?** Suppose only one truck works
on day one. It delivers 75 tonnes. On the return, 42 trucks can collect
the other 3,125 tonnes. At $3 per tonne with a 10% discount rate, payment
60 days after each delivery and the same ending forest values, the example
gives the following results across all 669 return days that allow payment
by day 730.

| Return day | Payment day for the second shift | Result |
|---:|---:|---|
| 2–188 | 62–248 | Harvesting leads |
| 189–428 | 249–488 | The value ranges overlap |
| 429–670 | 489–730 | Holding leads |

Run the four days on either side of the two changes. The first shift
never reaches the second lot, so its `open` entry creates no invoice.

```bash
for day in 188 189 428 429; do
  cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
    --fleet 300 1 10 1000 61 open --return "$day" 42 10 "$((day + 60))" \
    | jq '[.haul.shifts[1].day, .comparison.outcome, .comparison.guarded_difference_cents]'
done
```

Both examples assume unchanged wood condition and fixed costs. They omit
incremental freight, storage losses and mill limits and confer no authority
to dispatch trucks.

### What if stored pine loses value?

In the same one-truck example, append `--pine-degrade` to the return trip.
The first 75 tonnes still earn $225. The price for the remaining 3,125
tonnes now depends on how long the wood has been at the landing.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --fleet 300 1 10 1000 61 open --return 46 42 10 106 --pine-degrade \
  | jq '{return: .haul.shifts[1], sales: .comparison.sales, outcome: .comparison.outcome}'
```

The assumed Southern pine rule uses the January cut date, even for a
split lot picked up in summer. The price holds through day 45, then
falls by 0.5% of the original quote per day through day 90. On day 46,
the factor is 199/200. The example rounds 298.5 cents to 298 cents per
green tonne (ties to even) before invoicing. The two return deliveries
earn $9,312.50 on day 106.

With the same 10% discount rate and payment 60 days after each delivery,
the last day with a clear harvest advantage moves from day 188 to day 52.

| Return day | Result with the assumed storage loss |
|---:|---|
| 2–52 | Harvesting leads |
| 53–63 | The value ranges overlap |
| 64–90 | Holding leads |
| 91–180 | The sawlogs need a lower-grade market. This example has none. |
| 181–670 | The wood has expired under the assumed rule. |

From day 91, the trucks leave empty. The wood stays in inventory without
a price, so the comparison reports `value_incomplete`. Look under
`haul.shifts[1].degradation` for the return price and the projection
for each lot. `comparison.cents_per_tonne` still shows the base price.
These simulated losses affect value only. Freight costs and physical
tonnage stay fixed.

### Can the sale itself change the price?

The same cut delivers 3,200 green tonnes of sawlogs. Suppose the local market handles
25,600 tonnes over the sale period. Harvesting adds one eighth of that volume compared
with holding. Start at $3 per tonne, discount at 10% and pay both invoices on day 61.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --impact 300 25600 1000 61 61
```

The [market response model](crates/fforest-market/src/market/response.rs) reduces the price
by the extra share times each assumed sensitivity η, with a floor of zero. The example
rounds each price to cents per tonne, ties to even, before repricing both contracts.

| Sensitivity η | Delivered price per tonne | Harvest minus hold, including ending forest |
|---:|---:|---:|
| 0 | $3.00 | +$440.03 to +$975.58 |
| 0.10 | $2.96 | +$314.05 to +$849.60 |
| 0.25 | $2.91 | +$156.58 to +$692.13 |
| 0.50 | $2.81 | −$158.36 to +$377.18 |
| 1 | $2.62 | −$756.76 to −$221.21 |

`ranking_reversal` is true when different assumptions give strict wins to opposite
policies. False still allows overlapping intervals. It is null when a missing result
prevents that determination. Use `open` for either unpaid invoice. The wood still counts
toward supply. A zero-cent export gives `no_positive_quote` and no simulated sale.

Inspect `members[].comparison` for the corresponding settlement report. The cut, product
mix and ending forest model stay fixed. The market volumes and sensitivities are hypothetical.
This exercise neither measures market power nor checks mill or trucking capacity.

### What bid covers both price pressure and late payment?

Suppose harvesting has to beat holding by **at least $100 on the 20 acres**.
The mill offers $3 per tonne before the sale affects the market. Keep the
25,600-tonne basket and 10% discount rate from the [price example](#can-the-sale-itself-change-the-price).
Test all five price responses under three possible payment schedules.

```bash
rch exec --require-remote -- cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --bid-floor 300 25600 1000 10000 61:61 61:730 730:730 \
  | jq '{status, minimum_base_cents_per_tonne, increase_cents_per_tonne,
         delivered: [.schedules[].minimum_delivered_cents_per_tonne],
         binding: .one_cent_less.misses}'
```

**Ask for $3.94 per tonne before the price response.** The original offer
falls short by $0.94 per tonne. The two 1,600-tonne deliveries need the
following rates after the market responds. Each gain includes replanting
and the ending forest, using the lower end of harvest minus hold.

| Payment days | Minimum delivered rate | Gain at that rate | Gain one cent per tonne lower |
|---|---:|---:|---:|
| 61 and 61 | $2.90 | $125.08 | $93.59 |
| 61 and 730 | $3.15 | $117.38 | $88.41 |
| 730 and 730 | $3.45 | $115.70 | $89.25 |

At the strongest response, the buyer pays seven eighths of the starting
bid, rounded to cents with ties to even. A $3.94 bid becomes $3.45.
At $3.93 it becomes $3.44 and the last schedule misses the target.

Supply the starting cents per tonne, basket tonnes, annual basis points,
positive gain in **whole-property cents**, then one to eight distinct
`first:second` pairs of payment days (1–730) in delivery order.
`open` leaves an invoice unpaid. Keep all schedules in the same run.
The tool checks each one separately and requires them all to work.

In the full JSON, `offered`, `at_minimum` and `one_cent_less` show the
market responses. Each member lists settlements in input schedule order.
`misses` identifies every failing combination. A sufficient offer gives
`meets_target`, a short one gives `raise_bid`. An open invoice gives
`incomplete`. A zero price even at the largest bid or an unattainable
gain gives `unreachable`. Both leave the common bid null. These are
assumed scenarios for a fixed cut. The calculation checks neither
working capital nor the probability of a payment delay.

### How the ending forest enters the comparison

The [frozen continuation evaluator](crates/fforest-gym/src/score/continuation/CONTRACT.md)
now checks exact grid corners and every axis edge, binds the supplied true-value error premise,
and returns conservative cell bounds widened by that error. Missing review, unsupported stock,
Monte Carlo corners or coupled states require fallback and produce no invented value.
Its typed `FMT-CAPPROG-1` codec rechecks restored tables and rejects changed certification or proofs.

The [terminal episode evaluator](crates/fforest-gym/src/score/terminal/CONTRACT.md) derives table
coordinates from the actual ending forest, including management age and stock. The frozen table must
cover the actual live species. It combines cash, horizon continuation and future planting costs at
their real dates before rounding the total once. Multiple open duties fulfilled by one planting action
share one provision at their earliest deadline; an already paid planting action is not charged again.
Open legal duties remain outstanding independently of monetary provisions. Unvalued timber,
deliveries or receivables prevent a total owner-value bound. The synthetic hold regression has $2,592
terminal continuation and $700 carry, yielding $1,892 at zero discount; this is a supplied model,
not calibrated forestry. Inherited-state reference execution and valuation are described below;
working-asset appraisal and sealed scoring remain pending.

[Computed harvest requirements](crates/fforest-gym/src/env/requirements/CONTRACT.md) now guard
whole annual action batches: adjacent clearcuts, annual clearcut count, exact residual basal-area
retention and enforceable reforestation deadlines. They use the actual physical harvest preview,
including packed residual stock, and preserve independent cash and authority refusals. A private
guarded receipt links each assessment to its committed step; the audit checks the complete history
against the current forest. Missing topology/history/rules and still-pending planting remain
Indeterminate. These explicitly supplied rules do not interpret law or grant external authority.
`evaluate_guarded_episode_value` joins that audit to the exact same monetary episode and shares one
work budget across both. Its `compliant_total()` stays unavailable while a hard duty is unresolved,
even if a future planting provision has already been included in the monetary accounting.

The [annual commercial account](crates/fforest-gym/src/env/commerce/CONTRACT.md) now executes
`Reserve` against exact practical capacity and maintains spendable cash across decisions.
It checks the full simultaneous batch, includes inherited reservations, and charges explicit action
costs and annual carry. Only unique settled invoice payments available by the decision can fund work.
Cash, reservations, forest, controller state and the next observation publish together and survive
discovery checkpoint/restore. `step_with_requirements_and_commerce` combines this with the computed
harvest constraints; an attached account cannot be bypassed through the original step API.

Operating scoring checks the same committed costs, carry and credited payments.
`recorded_commercial_costs` builds the matching expense inputs, so retrospective scoring cannot
replace execution costs or omit a payment used to finance work. Pending capacity commitments at the
horizon withhold complete terminal value until a continuation can account for them. Ownership sales
and measurements remain separate unfinished actions.

The [reference continuation executor](crates/fforest-gym/src/env/continuation/CONTRACT.md)
forks an externally truncated episode into a separately traced reference run. Its policy,
later horizon and additional commercial terms are frozen before the original first decision.
The child inherits the actual forest, management, clock, final observation, cash, reservations,
payment history and planting duties. Future quotes extend the original account without replacing
its cash or commitments. `ContinuationRequirements` derives the child's harvest history from the
complete guarded source trace, so green-up, retention and annual limits survive the handoff.
The original episode remains ended and unchanged; the child advances through the same annual kernels.

The [continued episode evaluator](crates/fforest-gym/src/score/terminal/continued/CONTRACT.md)
joins the checked original cash history to that actual reference run. It discounts original and tail
cash at their real dates from the original valuation date, then adds only the final forest mark and
remaining future duties. An interim planting provision is replaced by actual tail planting expense,
never charged alongside it. Previously scored payments may fund later work without becoming revenue
again. Both guarded histories are re-audited; only an exact inherited pending duty fulfilled on time
can resolve its earlier finding. Unsupported final marks remain incomplete. Previously unpaid,
fully invoiced deliveries can settle during the continuation: the original contract and event
history stay fixed, and only new payment occurrences enter tail cash. Outstanding inherited
invoices must remain in the final account; an unpaid balance keeps total value incomplete.
Unsold wood and deliveries awaiting invoices can also cross the handoff if custody extends the
original record. Later sales must preserve earlier billing and payment history. Any remaining
unsold stock, uninvoiced delivery, open receivable or unapplied advance still withholds total value.

The [paired episode evaluator](crates/fforest-gym/src/score/terminal/paired/CONTRACT.md) now
compares two actual policy histories under one frozen valuation and common opening conditions,
including identical canonical opening observations.
It joins original dated cash, once-only liabilities and terminal bounds before discount rounding.
Common terminal uncertainty cancels only when the full physical handoff, management setup, duties
and commercial state agree; equal table coordinates or equal displayed values are insufficient.
Different handoffs retain both arms' uncertainty: a $5 estimated gain with $4 uncertainty in each
arm yields [-$3,$13]. The guarded path exposes `compliant_contrast()` only when both complete
histories satisfy the same supplied requirements. Missing value coverage in either arm withholds
the contrast. These supplied-model comparisons do not qualify a policy for sealed promotion.

The [paired continuation evaluator](crates/fforest-gym/src/score/terminal/continued_pair/CONTRACT.md)
extends that comparison through both policies' actual reference runs. It requires the same original
opening conditions, frozen reference policy, future commercial terms, final horizon and dynamics.
Both original and continuation cash histories enter the difference at their real dates; only the
final forest marks and remaining planting costs enter terminal value. Full final-state equality is
required to cancel common uncertainty. The guarded comparison re-audits all four histories under
the same original harvest rules, allowing each policy's actual cuts to produce its own inherited
history. A missing final bound or unresolved hard duty keeps the qualified contrast unavailable.

The `micro_basket` example considers nine hold-or-cut schedules across two stands. Two satisfy the
period-volume and green-up constraints. The controller executes the selected cuts and replants in the
annual environment. The $2,000 incremental present value uses the example's supplied alternatives.

When scoring multiple draws, `BoundedMean::evaluate_outcomes` requires one outcome per original draw.
In the KA-8 case the candidate cannot complete the draw worth −100. Keeping both −100 and +1 gives a
diagnostic mean of −49.5 and an ineligible comparison.

Run the implemented APIs with the pinned Rust toolchain:

```bash
cargo test -p fforest-core
cargo test -p fforest-ledger
cargo test -p fforest-claim
cargo test -p fforest-landbase
cargo test -p fforest-growth
cargo test -p fforest-market
cargo test -p fforest-verify
cargo test -p fforest-gym --test policy --test annual_env --test bounded_comparison --test discounted_enclosure --test episode_cash
cargo test -p fforest-growth --test growth_posterior
cargo test -p fforest-cli
cargo run -p fforest-claim --example claim_probe
cargo run -p fforest-claim --example causal_probe
# The probe expects a step name and fixture JSON on stdin. The harness supplies both.
bash e2e/landbase_routes.sh
cargo run -p fforest-growth --example inventory_probe
cargo run -p fforest-growth --example stand_projection
cargo run -p fforest-growth --example regeneration_cycle
cargo run -p fforest-growth --example forest_cycle
cargo run -p fforest-runtime --example growth_run
cargo run -p fforest-gym --example policy_probe
cargo run -p fforest-gym --example annual_policy
cargo run -p fforest-gym --example micro_basket
cargo run -p fforest-gym --example bounded_comparison_probe
cargo run -p fforest-gym --example episode_cash
cargo run -p fforest-growth --example growth_posterior_probe
cargo run -p fforest-market --example haul_probe
cargo run -p fforest-market --example allocation_probe
cargo run -p fforest-market --example allocation_custody_probe
cargo run -p fforest-market --example bucking_probe
cargo run -p fforest-market --example bucking_quota_probe
cargo run -p fforest-market --example harvest_bucking_probe
cargo run -p fforest-market --example harvest_cash_probe
cargo run -p fforest-market --example harvest_stock_probe
cargo run -p fforest-market --example physical_rotation
cargo run -p fforest-market --example custody_probe
cargo run -p fforest-market --example degrade_probe
cargo run -p fforest-market --example market_clearing_probe
cargo run -p fforest-market --example basket_probe
cargo run -p fforest-market --example price_process_probe
cargo run -p fforest-core --example money_probe
cargo run -p fforest-market --example lev_probe
cargo run -p fforest-market --example dated_dcf_probe
cargo run -p fforest-market --example owner_capture_probe
cargo run -p fforest-market --example physical_cash_probe
cargo run -p fforest-market --example timing_probe
cargo run -p fforest-market --example harvest_path_probe
cargo run -p fforest-market --example price_policy_replay
cargo run -p fforest-verify --example scores_probe
cargo run -p fforest-verify --example monitors_probe
cargo run -p fforest-verify --example drift_probe
bash e2e/wp01_measurand.sh
bash e2e/wp01_stamps.sh
```

The new probes use explicit synthetic fixtures. The causal probe computes `(9 - 7 + 12 - 8) / 2 = 3` and
rejects an unidentified study. The routing probe selects different paths in January–June and July–December,
then records a closure when the seasonal alternative becomes unavailable. The valuation probe reproduces the plan's exact recurring-cash examples and
demonstrates how carry and a terminal-cash change affect a ranking. The scoring probe distinguishes a published
award, an unpublished result and an out-of-roster withdrawal while scoring a deliberately wrong point forecast.

The [core contract](crates/fforest-core/CONTRACT.md) records the implemented scope and remaining integration work.
These APIs support the remaining claim and domain implementations; they do not yet close M0.

### Project a stand and replay a thinning

Create a [synthetic store](crates/fforest-cli/examples/forest_stand/main.rs) in a new directory.
The example projects two legal regimes on the same stand and saves both columns. It refuses to overwrite an
existing directory. Run these commands in the same filesystem. With remote builds, the store
lives on the machine running the example. The inspection commands use `jq`.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- ./sim-thinning-demo
store=./sim-thinning-demo
world=$(jq -r .world "$store/example.json")
column=$(jq -r .column "$store/example.json")
unthinned=$(jq -r .unthinned.column "$store/example.json")
jq .thin_minus_unthinned_ft3_per_ac "$store/example.json"
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest inventory show \
  --stand S1 --quantity ba,tpa,vol --support stand --store "$store" --world "$world" --json
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest regime explain \
  "$column" --store "$store" --world "$world" --json
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest regime explain \
  "$unthinned" --store "$store" --world "$world" --json
```

The example starts with 220 planted trees per acre at age 15. Over two years only the thinning
fires. The first balance starts at 2,922.99 ft³/ac. The thinning removes 974.19, the remaining
trees add 104.30, mortality takes 8.28 and the stand ends at 2,044.82. The saved balance includes
the signed rounding from storing the projected trees. Transfers between product classes track
survivors that cross diameter thresholds.

The unthinned prescription omits that one action and keeps the later rotation. For each alternative,
`payload.production` counts the final standing stock once and adds every removal over the horizon.

| Two years, ft³/ac | Standing | Removed | Standing plus removed |
|---|---:|---:|---:|
| Thin | 2,142.00 | 974.19 | 3,116.19 |
| Leave unthinned | 3,193.50 | 0.00 | 3,193.50 |
| Thin minus unthinned | −1,051.49 | 974.19 | −77.30 |

Differences use unrounded values. This is one synthetic realization with an assumed response card.
It cannot establish a financial ranking. The volume balance always stays in ft³/ac.
Changing diameter from 10 to 11 inches changes the projection. A fresh process can still explain
the earlier columns. Columns saved before the production summary return `null` for that field.

To see how the two prescriptions compare in green short tons or metric tonnes of elemental
carbon per acre, use a fresh directory for each run. The example supplies **invented** product
factors. These are arithmetic demonstrations only. Harvested carbon is a flow. Adding it to
standing carbon measures cumulative production, with no claim about storage or credits.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- ./sim-mass --rotations --currency tons
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- ./sim-carbon --rotations --currency biomass
jq '.production.converted, .thin_minus_unthinned_converted' ./sim-carbon/example.json
```

For your own Sim input, set the regime currency and pin the corresponding list of `CardRef`
values in the stand's `production_cards.GreenTons` or `production_cards.BiomassCarbonStock`.
Use one FMT-CONVCARD-1 file per product in the store's `cards/` directory. As for `units cards`,
`FFOREST_CARDS` selects an alternate file. Treatment response cards stay in `forest/cards.json`.
Each conversion takes solid m³ of stem volume (method `fforest-stem-volume-v1`) for one acre,
one product and one event. The card must match the numeric species code across the whole run
and the calendar region. Only all-year support without mill or diameter restrictions is admitted.

With no selection for the requested currency, `production.conversion` reports
`conversion_cards_required`. A missing or changed selected card blocks a new result.
With a complete selection, `production.converted` records the quantities, bindings and cards
used. A saved column can be explained without the live conversion files.

The [shared fixture](crates/fforest-cli/examples/forest_stand/fixture.rs) gives the exact input fields.
See `forest/stands/S1.json` for the opening and `example.json` for the IDs and first balance. The stand
must match the sealed landbase, world, cut and calendar. Run `forest inventory show` to check the
opening quantities. Ownership output identifies missing stands. Use `forest regime check` to save
the spec, then give its ID to `forest growth project`. Use `forest regime compile` to save a column
for `forest regime explain`. The compiler needs matching response cards for the treatments it admits.

To compile every supplied stand in a management class, replace `--stand S1` with
`--class <exact-class-key>`. Every matching stand must use the requested cut. The command
computes the whole class before saving any result; an invalid member refuses the batch.
With multiple members, `payload.columns` lists each stand's column ID, production, horizon,
validity and obligations in stand order. Each ID can be explained separately. A one-member
class keeps the single-stand response. The class validity fraction counts compiled stand
boundaries; it is not an area-weighted ownership estimate. `--dry-run` saves no columns.

`forest inventory cut`, `forest inventory assimilate`, `forest regime check` and `forest regime compile`
write unless you pass `--dry-run`. Assimilation appends evidence to CELL-EVID. A preview gives the
same IDs only with the same clock, head and inputs. The append clock must be strictly later than
the selected cut because the cut includes observations recorded at its exact timestamp.

To correct an observation, keep the JSON result of the last successful append. Suppose
`prior-result.json` contains that result and the first record needs a correction.
Put the replacement in `replacement.json` as one canonical evidence object. The following
preview uses the same store and world as the append. It cites the **record digest** from
`appended_records`. A cut ID or a hash of the observation body won't identify that record.

```bash
cut=$(jq -er .evidence_cut prior-result.json)
target=$(jq -er '.payload.appended_records[0]' prior-result.json)
printf '{"kind":"Supersede","replacement":%s,"supersedes":"%s"}' \
  "$(cat replacement.json)" "$target" > correction.json
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest inventory assimilate \
  --store "$store" --world "$world" --cut "$cut" --evidence correction.json --dry-run --json
```

Omit `--dry-run` to append the correction. The original observation stays readable at
the earlier cut. To correct it again, cite the latest replacement. One array can mix new
observations and corrections. Every target must already exist in the selected cut and
can appear only once in the batch. A stale cut or a repeated target refuses the whole batch.

To check a saved inventory without writing, repeat `forest inventory cut --as-of <timestamp>`
with the same store and world and add `--dry-run --json`. Compare `evidence_cut` with the saved ID.
`payload.event_count` counts visible growth records, including corrections.
`payload.verified_event_bodies` counts distinct stored observation bodies. Two records can share one
body. A missing, corrupt or malformed visible body stops replay with refusal 218. A later body
doesn't affect the earlier cut. These checks cover the evidence records themselves. They do not
validate referenced field files or update the stand distribution.

### How much timber is on the mapped stands?

Use the store and world from the thinning example. This read shows the
area covered by your inventory and which stands still need an opening.

```bash
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest inventory show \
  --ownership --quantity ba,tpa,vol --support ownership --store "$store" --world "$world" --json \
  | jq '.payload.target | {missing_stands, ownership}'
```

The example supplies S1 and leaves S2 out. Each covers 900 m², so
`covered_area_cm2` and `missing_area_cm2` are both 9,000,000. You can
still inspect S1 in `target.stands`. The ownership's `complete` flag is
false and its `measurements` are `null`. A measured empty stand counts
as covered and contributes zero trees. If no stand has an opening, the
command returns refusal 217.

With all mapped stands present at one cut, each measurement gives the
area-weighted `value` per acre and the `total` for all stands. The totals
are basal area in ft², represented trees (which can be fractional) and
standing volume in ft³. For example, two equal areas at 220 and 100 trees/ac
give 160 trees/ac. A larger stand carries more weight. Overlapping stands,
mixed cuts and duplicate cruise assignments refuse with 218.

The calculation uses the sealed GIS areas of the mapped stands.
`gis_bound_cm2` sums their projection error bounds. It describes area
uncertainty only. These quantities describe one simulated opening and
do not establish legal acreage or a calibrated inventory estimate.

### What is the standing timber worth at my prices?

Each `vol` measurement includes `by_product` in the same six classes as
the regime compiler. For each class, `value` is standing ft³/ac. On a
complete ownership, `total` is standing ft³ across the mapped stands.
The simulated diameter rules can leave classes at zero.

To price the opening of S1 in the thinning example, take just the product
quotes from the sample terms. Each quote is an integer number of nominal
US cents per 100 cubic feet (CCF).

```bash
terms=crates/fforest-cli/examples/forest_stand/stock_terms.json
jq -cS '{cents_per_ccf: .terminal_stock.cents_per_ccf}' "$terms" > quotes.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --inventory-value ./sim-thinning-demo quotes.json --stand S1 \
  | jq '{world, evidence_cut, valuation}'
```

S1 starts with about 2,923 ft³/ac of ChipNSaw. At 4,500 cents/CCF that
gives **$1,315.35 per acre**. The report retains the inventory used,
the quotes and each product's contribution to `valuation.total_cents`.
A missing quote for a positive volume stops the calculation. Supply
zero explicitly if a product has no value.

Omit `--stand S1` for total cents over the ownership. The example refuses
that request until S2 also has an opening at the same cut. With complete
coverage it multiplies stand rates by sealed GIS areas, combines each
product across stands and rounds once to cents, with ties to even.
This read-only estimate excludes land, harvesting costs, taxes and
financing. It uses the current opening and makes no forecast of sales.

### How does thinning compare with holding across the property?

Start with two simulated loblolly stands of 900 m² each. Both have 220
trees per acre. The trees in S1 are 10 inches in diameter and those in
S2 are 13 inches. Use a fresh directory for the first command.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  ./sim-ownership --two-stands
a=$(jq -er .regime ./sim-ownership/example.json)
b=$(jq -er .unthinned.regime ./sim-ownership/example.json)
terms=crates/fforest-cli/examples/forest_stand/stock_terms.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership "$terms" 2y "$a" "$b" \
  | jq '{a_pv_cents, b_pv_cents, a_minus_b_pv_cents}'
```

With these assumptions, thinning has a present value of **$1,194.94**
across the property. Holding gives **$1,214.16**, or **$19.22 more**.
The value of the timber left standing matters. Set just the closing
Sawlog price to zero and the difference reverses to **$398.84 in
favor of thinning**. These are hypothetical pre-tax, unlevered values.

The comparison projects both cubic regimes from the current inventory
at one cut. It leaves the store unchanged. The example's saved columns
cover S1 only. Omit the `jq` filter to see each stand's dated payments,
closing product values and model validity. The calculation weights
unrounded discounted values by mapped area, rounds each property total
to cents, then subtracts B from A.

Every mapped stand must have an opening. Supply a `terminal_stock`
schedule and quotes for all products used. A missing quote or failed
projection stops the whole comparison. These separate stand projections
assume fixed prices and no shared harvest capacity limit.

To find where the difference changes sign, vary the closing Sawlog
quote from $0 to $120 per CCF in whole cents. Reuse the directory,
regime IDs and terms from above.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership "$terms" 2y "$a" "$b" \
  --stock-price-range Sawlog 0 12000 | jq '.stock_price_range.bands'
```

For the harvest price, use `--price-range Sawlog 0 12000` and read
`.price_range.bands`. Each band includes both endpoints. `higher_pv`
is `a`, `b` or `equal`. The endpoint differences are A minus B in
**cents across the property**. The main report still uses the original
quotes. Only the selected price varies. If 256 trial prices cannot
resolve every band, narrow the interval and run again.

In this two-year example, even a one-cent step can change the answer.
Each row holds the other Sawlog quote at $65 per CCF.

| Sawlog price varied | Thinning leads | Tie | Holding leads |
|---|---:|---:|---:|
| Timber left standing | $0–$62.00 | $62.01 | $62.02–$120 |
| Timber removed | $67.90–$120 | $67.89 | $0–$67.88 |

For example, thinning leads by seven cents across the property at a
closing quote of $62.00. At $62.02 holding leads by six cents.

If you expect one Sawlog price for both harvest and the remaining
timber, vary the two quotes together. In the same two-year example,
**holding leads at every whole-cent price through $152.32 per CCF**.
Use a narrow interval to see what happens near the switch.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership "$terms" 2y "$a" "$b" \
  --shared-price-range Sawlog 15150 15350 | jq '.shared_price_range.bands'
```

Rounding each treatment's property value to cents produces two ties
separated by a one-cent lead. A single break-even price would miss one.

| Shared Sawlog price per CCF | Higher present value across both stands |
|---|---|
| $151.50–$152.32 | Holding |
| $152.33–$152.35 | Equal |
| $152.36 | Thinning by $0.01 |
| $152.37 | Equal |
| $152.38–$153.50 | Thinning |

Thinning continues to lead through $200, the highest price checked.
These are simulated values with all other product prices held fixed.

### Which stands fit a shared harvest limit?

Use the same two projections and prices, but choose one prescription per
stand. For example, limit total removals across the property to 300 solid
cubic feet at each annual boundary.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership "$terms" 2y "$a" "$b" \
  --annual-cap-ft3 300 | jq '.harvest_plan'
```

The result shows whether either uniform plan fits and which stands the
best feasible mix treats. Its `selected.pv_cents` includes the timber left
standing. The independent value is the upper bound obtained by choosing
the better treatment on each stand before checking capacity. Compare
`independent_flows` with `selected.flows` to see where that choice exceeded
capacity. Each row encloses the actual removal in thousandths of a cubic
foot. The solver checks the unrounded quantities.

To require a particular product mix, append one or more
`--flow-ft3 YEAR PRODUCT MIN MAX` options. For example,
`--flow-ft3 0 Sawlog 50 200` requires 50 to 200 ft³ of Sawlog at the
opening. Year 1 is the first anniversary. A two-year horizon has three
separate boundaries, including the terminal date. Limits apply to standing
removals, including zero-priced products. They do not guarantee mill deliveries.

If no combination satisfies every limit, the result has
`status: infeasible_for_offered_pairs` and `selected: null`. A search
that exceeds its work limit returns an error. This fixed-price Sim
calculation covers only the two offered prescriptions per stand. It
doesn't infer neighbors from a map, check truck availability or confer
operating authority.

### Can two stands be cut in the same year?

Use `--separate-harvest S1 S2 1` to prevent cuts on S1 and S2 at the
same annual boundary. A value of 2 allows cuts in years 0 and 2 but
rules out years 0 and 1. Every positive standing removal counts, including
thinning, zero-priced products and the final boundary. Holding one stand
throughout always satisfies this rule.

Supply each pair once, in either order, with a positive whole number of
years. Repeat the option alongside product limits before capacity offers
or funding. The same rules apply to cash and capacity comparisons and
settlement repricing. You choose the pairs and intervals. The calculation
doesn't establish compliance with local harvesting rules.

### Can the property pay for that harvest?

Append `--property-funding FILE` after the annual capacity and any product
limits. The example starts the whole property with $20 and keeps $1 in
reserve. The file specifies both amounts in whole USD cents.

```bash
funding=crates/fforest-cli/examples/forest_stand/funding.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership "$terms" 2y "$a" "$b" \
  --annual-cap-ft3 300 --property-funding "$funding" | jq '{physical_plan_cash, funded_harvest}'
```

`physical_plan_cash` replays the capacity winner. Each stand contributes
its projected payments scaled by the exact mapped area. On each date the
property pays **all costs before receiving any proceeds**. Only receipts
from earlier dates can fund those costs. Timber left standing contributes
to present value but cannot pay a bill.

`required_cents` is the smallest whole-cent opening that preserves the
floor. Compare it with the less conservative `required_if_netted_cents`.
Use `first_gap_at` to find the first shortfall and `settlements` to see
which stands caused it. For sub-cent differences, divide signed units by
`units_per_cent`. A displayed zero can hide a small deficit. These are
Sim projections and make no changes to a ledger.

`funded_harvest.plan` searches all the offered pairs under that budget,
including the original capacity limits and any product minima. Its
`selected` field is null if every combination fails. For a winner,
`funded_harvest.cash` shows the actual schedule and the dates on which
cash reaches the floor. With the doubled harvest prices below, 300 ft³
of capacity and a $1 floor, $18.79 buys only the two holds. One more
cent allows thinning S1 and raises simulated PV from $1,214.16 to $1,295.91.

### How much opening cash changes the plan?

Append `--opening-range-cents LOW HIGH` after `--property-funding FILE`.
The ordinary plan still uses the file’s opening balance. Each row of
`funded_harvest.opening_range` gives the winning assignments and PV
for every whole-cent balance from `first_cents` through `last_cents`,
inclusive. A null PV and empty assignments mean no offered plan can
meet all constraints in that interval. The floor stays fixed.

```bash
jq -cS '.cents_per_ccf |= with_entries(.value *= 2)' "$terms" > higher.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --annual-cap-ft3 300 --property-funding "$funding" --opening-range-cents 0 3000 \
  | jq '.funded_harvest.opening_range'
```

With settlement feedback, compare the same intervals under the updated
rates in `settlement_feedback.updated_funded_harvest.opening_range`.
The search uses exact costs before same-day receipts and rounds required
opening cash up to a whole cent. Each range shares a 100,000-node budget
and can return at most 256 bands. A limit error leaves no partial result.

### How much additional harvest capacity is worth paying for?

Use `--capacity-range-ft3 LOW HIGH` to see every change in the selected
plan over integer capacities. This example doubles harvest quotes while
keeping closing timber prices and all costs fixed.

```bash
jq -cS '.cents_per_ccf |= with_entries(.value *= 2)' "$terms" > higher.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --capacity-range-ft3 0 1000 | jq '.capacity_range'
```

| Annual limit in ft³ | S1 | S2 | Present value |
|---|---|---|---:|
| 0–216 | Hold | Hold | $1,214.16 |
| 217–665 | Thin | Hold | $1,295.91 |
| 666–881 | Hold | Thin | $1,643.06 |
| 882–1,000 | Thin | Thin | $1,724.81 |

At 300 ft³, raising capacity to 500 ft³ adds no value under these
assumptions. At 666 ft³ the preferred treatment switches from S1 to S2,
adding $347.15. At 882 ft³ both fit, adding another $81.75 before the
cost of additional capacity. These are whole-property present values over two years.
The planner prices the columns once, then finds the lowest integer limit
that still accommodates each winning schedule. All product bands remain
in force. An infeasible interval has no assignments and a null value.
The detailed `harvest_plan` describes the upper endpoint.

If S1 and S2 cannot both be thinned in the same year, the last increase
in capacity buys nothing. The best plan from 666 through 1,000 ft³ holds
S1 and thins S2 for $1,643.06. The `separation` rows show which pairs
would conflict under independent choices and whether the selected plan
satisfies each rule. The selected result is null when no plan fits.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --capacity-range-ft3 0 1000 --separate-harvest S1 S2 1 | \
  jq '{capacity_range, separation: .harvest_plan.separation}'
```

If the crew has already agreed to thin S1, keep the separation rule
and require that stand's thinning regime. The property needs at least
217 ft³ of annual capacity. Above that threshold it thins S1 and holds
S2 for $1,295.91. Even 1,000 ft³ cannot justify switching the job to S2.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --capacity-range-ft3 0 1000 --separate-harvest S1 S2 1 \
  --require-regime S1 "$a" | jq '{capacity_range, harvest_plan}'
```

Repeat `--require-regime STAND REGIME_ID` for other stands before
offers or funding. Each requested ID must match one of the two offered
regimes. Reversing the pair keeps the same requirement. The independent
value respects `required_regimes` before checking shared limits. A
capacity purchase or a change in settlement prices keeps those jobs
fixed. If they cannot be funded, the funded plan is infeasible.

Add `--property-funding "$funding"` to see which of those opportunities
the property can afford. The top-level `capacity_range` still shows the
physical choices. Each interval in `funded_harvest.capacity_range` shows
the best affordable schedule and the minimum opening cents it needs,
including the reserve. A blocked interval has no required amount or PV.

With verified settlement feedback the same calculation runs at the
revised rates in `settlement_feedback.updated_funded_harvest.capacity_range`.
For example, at 300 ft³ and $18.80 of opening cash with a $1 floor, the
original rates allow thinning S1. The crew sample raises the requirement
to $21.02, so the funded choice becomes holding both stands. If you also
request `--opening-range-cents`, the cash sweep holds capacity at HIGH
while the capacity sweep uses the opening balance from the file.

### How much can I pay upfront for extra capacity?

The funded range also prices a one-time upgrade from LOW to HIGH. For
example, with the two stands and doubled quotes above, start with $40
and keep $1 in reserve.

```bash
jq -cS '.opening_cents = 4000' "$funding" > opening.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --capacity-range-ft3 0 1000 --property-funding opening.json \
  | jq '.funded_harvest | {capacity_range, capacity_upgrade}'
```

At no charge both stands can be thinned. That plan needs $36.59, leaving
only $3.41 for a fee. Switching to thinning S2 alone lets the property
pay **$21.20** and still cover its $18.80 opening requirement. Paying
one more cent leaves only the two holds, which cannot recoup the fee.

`max_upfront_cents` is the largest whole-cent payment that keeps every
bill funded and leaves at least the exact present value available at LOW.
`assignments` describes the choice after payment. `net_gain_cents` rounds
the difference after deducting the fee. A null `capacity_upgrade` means
there was no feasible baseline. Zero means the owner can match that
baseline only with a free upgrade. With settlement feedback, the revised
calculation appears under `settlement_feedback.updated_funded_harvest`.
The example assumes one payment at opening and no borrowing.

### Which capacity offer should I take?

Use the same $40 opening and doubled harvest quotes. Suppose you can
keep zero capacity for free, buy 300 ft³ per year for a one-time $1,
or buy 1,000 ft³ per year for $20. The limits are alternatives. Each
replaces the current annual limit for the entire projection.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --annual-cap-ft3 0 --capacity-offer 300 100 --capacity-offer 1000 2000 \
  --property-funding opening.json | jq '.funded_harvest.capacity_offers'
```

At the original rates the $20 offer leaves enough to thin S2. With the
[$90 crew sample](#could-the-crew-bill-have-changed-the-funded-choice), the remaining $20 falls short of the $21.02
needed for a thin. The $1 offer wins instead and S1 gets thinned. Compare
`settlement_feedback.updated_funded_harvest.capacity_offers` with the
original result when using settlement feedback.

Read `alternatives` for after-fee PV and gain over keeping current capacity.
If the base cannot meet a product minimum, an upgrade can still win and
its gain is null. Read `selected` for the winning offer, assignments and
cash after paying the fee. A null selection means none of the choices
can be funded. The ordinary plan and `funded_harvest.opening_range` keep
the original limit with no fee. The separate sweep under `capacity_offers`
includes the cost of each upgrade.

Supply up to 16 distinct capacity and fee pairs after any product limits.
Use whole ft³ above the current limit and nonnegative whole cents. Exact
net PV determines the winner before rounding. Ties favor the lower fee,
then the smaller limit. The comparison leaves the saved property unchanged.

### What price makes cutting sawlogs worthwhile?

Start with the [two simulated stands](#how-does-thinning-compare-with-holding-across-the-property)
and double the harvest quotes. With $20 on hand and a $1 reserve, the
owner can keep zero capacity or buy 1,000 ft³ per year for $1.20.
S1 and S2 cannot be cut at the same annual boundary.

```bash
funding=crates/fforest-cli/examples/forest_stand/funding.json
jq -cS '.cents_per_ccf |= with_entries(.value *= 2)' "$terms" > higher.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --annual-cap-ft3 0 --separate-harvest S1 S2 1 \
  --price-to-cut Sawlog 13000 --capacity-offer 1000 120 \
  --property-funding "$funding" | jq '.price_to_cut'
```

At **$77.81 per CCF**, the owner thins S1 for other products and
holds S2. That leaves all sawlogs standing and gives a present value
of $1,294.71 after the fee. At **$77.82**, switching the crew to S2
raises the value to $1,294.76. Both plans use the $1.20 offer and
require the full $20 opening balance.

`retention` is the best feasible plan with no Sawlog removal at any
date. It may earn money from other products. `minimum` gives the first
whole-cent Sawlog price per CCF that **strictly improves** on that plan,
after paying any capacity fee. `last_miss` shows the result one cent
below it. An exact tie favors retention for this decision, even if the
planner's ordinary tie order selects a cut. A positive gain can round
to zero cents. Check `meets_goal`.

If another constraint forces a Sawlog cut, the alternative may be
infeasible. In that case the result says `no_feasible_retention_plan`
and withholds a break-even quote. If no price through $130 per CCF
improves on retention, `last_miss` describes the ceiling.

### What quote reaches a specific property value?

Use the [same capacity offer and funding](#what-price-makes-cutting-sawlogs-worthwhile).
Now the crew must thin S2 and the owner wants at least $1,400 in
whole-property present value, including the timber left standing.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --annual-cap-ft3 0 --separate-harvest S1 S2 1 --require-regime S2 "$a" \
  --price-for-pv Sawlog 140000 13000 --capacity-offer 1000 120 \
  --property-funding "$funding" | jq '.price_for_pv'
```

The lowest quote is **$93.65 per CCF**. After the fee, present value
rounds to $1,400.06 and the whole-cent floor is $1,400.05. A quote of
$93.64 gives only $1,399.99.
With the [$90 crew sample](#could-the-crew-bill-have-changed-the-funded-choice),
even $130 cannot fund the required thin. The crew needs payment
before the timber receipts arrive.

Only the removal quote changes. Closing prices stay fixed. Each price
gets a fresh choice of capacity and assignments. Compare `net_pv_floor_cents`
with the target to avoid mistaking a rounded-up value for a qualifying
one. When even the ceiling falls short, a null `last_miss.selected` means
no plan fits. Otherwise it shows the best plan below the target. A zero
quote can succeed without a sale. Check `removes_product`.

Use either option before capacity offers and funding. Without funding,
only physical limits apply. A capacity range uses its high endpoint and
an opening range leaves the file's balance in force for this decision.
The ordinary reports retain the supplied prices. Settlement feedback
also produces `updated_price_to_cut` or `updated_price_for_pv` under
`settlement_feedback`. Both searches compare choices before purchase.
They do not change the separate analysis of an already paid fee.

### What if I already paid for capacity?

With settlement feedback and offers, `settlement_feedback.capacity_commitment`
shows what happens if the original winning offer is binding. The property
keeps that limit and pays the fee once. The calculation assumes the
operating work can still change. It makes no purchase or ledger entry.

```bash
demo=crates/fforest-cli/examples/forest_stand
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --prepare-settlements "$demo/crew_snapshot.json" "$demo/crew_rules.json" 5 > prepared.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --settlement-feedback prepared.json \
  --settlement-source "$demo/crew_snapshot.json" "$demo/crew_rules.json" 5 \
  --annual-cap-ft3 0 --capacity-offer 300 100 --capacity-offer 1000 2000 \
  --property-funding opening.json --opening-range-cents 0 6500 \
  | jq '{paid: .settlement_feedback.capacity_commitment,
         before: .funded_harvest.capacity_offers.opening_range,
         after: .settlement_feedback.updated_funded_harvest.capacity_offers.opening_range}'
```

At $40 the original purchase leaves $20. The revised cost of thinning
S2 requires $21.02 including the reserve. The `held` replay exposes the
first cash shortfall and `additional_opening_cents` reports 102. The
planner adds no cash. Under the paid offer, `replanned` holds both
stands. This is a `forced_repair`, so `replanning_gain_cents` is null.
If the owner could wait to choose the offer, the $1 option would still
allow thinning S1. Its net present value is $1,292.69 versus $1,194.16
for holding both after paying $20. The difference is **$98.53** in
this scenario (`flexibility_value_cents` is 9853).

Use `rate_change_cents` for the effect of the new crew rate alone.
Keeping the original assignments would reduce value by $2.22. Subtracting
the displayed values of $1,623.06 and $1,620.83 gives $2.23 because
those values were rounded separately. The planner rounds the change once.

The two `opening_range` arrays inside `capacity_offers` answer a separate
question. How much cash does the property need **before** buying capacity?

| First opening balance for the winning choice | Original rates | Revised rates |
|---|---:|---:|
| Keep the free limit and hold both stands | $11.68 | $11.68 |
| Buy 300 ft³ and thin S1 | $19.80 | $22.02 |
| Buy 1,000 ft³ and thin S2 | $38.80 | $41.02 |
| Buy 1,000 ft³ and thin both | $56.59 | $61.04 |

Each interval includes both endpoints. The selected plan's
`required_opening_cents` includes the fee and the reserve even when the
requested range starts above that amount. A null selection means the
offers and the base all fail. Ordinary `funded_harvest.opening_range`
continues to show the free base only.

### What should I book before I know the crew rate?

Suppose the contractor wants a commitment today. The current thinning
estimate is $80 per acre, but a comparable job cost $90. Use the
[two simulated stands](#how-does-thinning-compare-with-holding-across-the-property)
to compare a binding crew schedule with the option to assign the crew
after learning the rate. Both decisions lock in one capacity offer now.

```bash
demo=crates/fforest-cli/examples/forest_stand
jq -cS '.cents_per_ccf |= with_entries(.value *= 2)' "$demo/stock_terms.json" > higher.json
jq -cS '.opening_cents = 4000' "$demo/funding.json" > opening.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --prepare-settlements "$demo/crew_snapshot.json" "$demo/crew_rules.json" 5 > prepared.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --settlement-feedback prepared.json \
  --settlement-source "$demo/crew_snapshot.json" "$demo/crew_rules.json" 5 \
  --annual-cap-ft3 0 --minimax-regret \
  --capacity-offer 300 100 --capacity-offer 1000 2000 \
  --property-funding opening.json | jq '.settlement_feedback.minimax_regret'
```

Regret is how much present value the owner gives up compared with
choosing both the purchase and the stands after learning the rate.
`original_best` and `revised_best` give those two benchmarks. Each
decision minimizes the larger of its two regrets. Neither rate has
an assigned probability.

With $40 available, the best purchase depends on when the crew needs
its instructions.

| Commitment today | At $80 per acre | At $90 per acre | Worst regret |
|---|---|---|---:|
| Pay $1 for 300 ft³ and fix the stands | Thin S1, $1,294.91 | Thin S1, $1,292.69 | $328.14 |
| Pay $20 for 1,000 ft³ and assign the crew later | Thin S2, $1,623.06 | Hold both, $1,194.16 | $98.53 |

The larger purchase leaves $20 for the work. That covers the original
rate, but the revised rate needs $21.02 including the reserve. If the
crew can wait for instructions, the owner can use the larger purchase
when the rate is low and skip the cut when it is high. This reduces
worst regret by **$229.62**. That figure measures the change in risk
across these two cases. Expected income would require probabilities.
The owner still has just $40 available upfront.

The `fixed` plan must fund the same stand assignments under both rates.
The `flexible` plan may change them before the first job. Each
`required_opening_cents` includes the fee and reserve. The planner
compares exact values and rounds each displayed amount independently.
Subtracting the two rounded losses above gives $229.61. The planner
computes `worst_regret_reduction_cents` by rounding the exact difference
once. Check `strict_reduction` for a saving too small to display.
A missing fixed plan leaves the reduction null.

If the owner cannot fund a plan under one rate, its benchmark is null.
With both benchmarks present, check for `no_common_capacity_offer`
or `requires_flexible_assignments` before promising the crew any work.
The comparison uses the funding file's opening balance and, for a
capacity range, its upper endpoint. It holds closing timber prices and
the simulated growth paths fixed. It does not account for a separate
charge to change crew assignments.

### Open a Sim stand from a measured cruise

You can use the same tally for `inventory show`, `growth project` and `regime compile`.
For example, these three fixed-area points include a skipped point (`null`), a visited
empty plot (`[]`) and two measured trees. Only the two visited plots count toward the
sample area. Two trees on a total of 1/8 acre give **16 trees/ac**.

For a Sim store, give the points directly to `forest inventory assimilate`.
Use an existing cut in `$cut`, a matching `$world` and the directory in
`$store`. Keep the point order and sort the trees within each point by
species, diameter and height.

```bash
tally='[null,[],[{"dbh_in":"10","ht_ft":"58","species":131},{"dbh_in":"10","ht_ft":"58","species":131}]]'
printf '{"CruisePlot":{"design":{"Cruise":{"plot_ac":0.0625,"points":3,"prism_baf":null}},"tally":%s}}' "$tally" > plot.json
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest inventory assimilate \
  --store "$store" --world "$world" --cut "$cut" --evidence plot.json --json > append.json
```

Add `--dry-run` to preview the record and cut IDs without saving the tally
or appending evidence. A commit stores the canonical array under
`forest/tallies/<digest>.json`. The record contains the BLAKE3 digest
of the array, so the same data and clock give the same record as a
digest-only submission against the same journal head.

After committing, use `forest inventory cut --as-of`
to save a cut at a growth-year boundary that includes the observation. Set the stand's
`cut` to that cut's ID and `meta.at` to the same boundary. Replace the `trees` field of
`forest/stands/S1.json` with the following `cruise` field. Keep the other stand inputs.

```bash
record=$(jq -er '.payload.appended_records[0]' append.json)
printf '"cruise":{"cohort_year":2011,"record":"%s"}\n' "$record"
```

The stand assigns the active record to S1. If you submitted only a digest
and the points are absent from the store, include the original `tally` array
in the stand's `cruise` object. Explicit points must match the record.
For a correction, supply the new points in the replacement observation
and use its record at the new cut. Keep the old stand input to replay its original cut.
Ownership rejects using one record for two stands. Inspect `payload.target.stands[].cruise`
for the source, design and counts, and `payload.production.cruise` on a saved column.

This single Sim realization assumes one natural cohort, measured heights, zero diameter
bias and zero diameter error. The growth kernel uses a 50% crown ratio and no damage or
defect. It expands fixed plots by area and prism points by basal area factor. It does
not estimate the cohort year, impute height, fit a posterior or validate field accuracy.

To repeat the [process tests](crates/fforest-cli/tests/forest_verbs.rs), run
`cargo test -j 2 --locked -p fforest-cli --test forest_verbs process_ -- --nocapture`
on a ledger-compatible Linux worker. These tests use disposable stores, a fixed clock and a test
storage marker. They print the measured balance and rebuilt evidence cut.

If the checkout is on writable ext4 but Cargo builds on a separate
filesystem, the integration tests can still get `FFOREST-REF-245`.
Cargo puts the test stores under its build directory. On an x86-64 Linux
worker, run this from the ext4 checkout root so both paths resolve there.
When offloading, expand `$PWD` on the worker.

```bash
cargo test -j 2 --locked --target-dir "$PWD/target" \
  --config "build.build-dir='$PWD/target'" \
  -p fforest-cli --test forest_verbs -- process_posterior --test-threads 1 --nocapture
```

### How much sawlog volume does the cruise support?

A tree measured at 12 inches sits on the example's sawlog boundary.
Each simulated draw starts with four possible lists at 11.875 inches and
four at 12 inches. A 12-inch observation favors the sawlog lists, but
the assumed diameter error of 0.15 inch leaves weight on both groups.
The 64 draws also vary tree height and stocking.

To run this calculation in a disposable store on a ledger-compatible Linux
worker, use the [process tests](crates/fforest-cli/tests/support/cruise.rs).
They provide a test storage marker, commit the cruise, reopen the inventory
and repeat the calculation with an 11.875-inch observation.

```bash
cargo test -j 2 --locked -p fforest-cli --test forest_verbs process_posterior -- --nocapture
```

On a host already configured for ledger writes, create an inspectable store
and read it again. The example writes a synthetic cruise to CELL-EVID.
The second command only reads the store.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- ./sim-prior --posterior
world=sim:W-1111111111111111111111111111111111111111111111111111111111111111
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest inventory show \
  --store ./sim-prior --world "$world" --stand S1 --support stand --quantity vol --json \
  | jq '{ess: .ess.mean_before_resampling, volume: .payload.target.stands[0].measurements[0]}'
```

Read `value` as the mean and `quantiles` as the 5th, 50th and 95th
percentiles under the supplied model. For the 12-inch observation, the
example gives these volumes in cubic feet per acre.

| Volume | Mean | 5th | Median | 95th |
| --- | ---: | ---: | ---: | ---: |
| Sawlog | 618.51 | 0.00 | 791.68 | 1,319.47 |
| ChipNSaw | 428.01 | 0.00 | 0.00 | 1,292.12 |
| Total | 1,046.52 | 775.27 | 791.68 | 1,319.47 |

The means add. Each list in this example contains only one product, so
either product can have zero volume while the total stays positive.
The command computes total percentiles from whole lists.
Adding the two product 95th percentiles would give
2,611.59 ft³/ac, more than any list contains.

The [stand input](crates/fforest-cli/examples/forest_stand/posterior.rs)
in `forest/stands/S1.json` supplies the prior lists, draw IDs, seed and
assumed measurement model. Select one active `record` or a nonempty
`records` array in journal order. Each update starts with the preceding
lists and weights. Use the original cut for historical replay and the
replacement record at a corrected cut. Repeating a measurement under
another record ID is refused.

### Project the conditional inventory through a regime

`forest growth project` also accepts the posterior stand document. Add a
`projection` object containing the supplied-opening fields `meta`, `calendar`,
`class_key`, `climate_class`, `member`, `supports_counterfactual_covariates`,
`rates`, `validity` and `survival`. The [process fixture](crates/fforest-cli/tests/support/posterior_project.rs)
shows a complete example. The cut must fall on that calendar's growth boundary,
the metadata must use the same instant and site claim, and every draw must use
the supplied diameter-growth member. These assumptions are retained in the result.

For that stand and a retained cubic regime, use the same evidence cut:

```bash
cargo run -j 2 --locked -q -p fforest-cli --bin fforest -- forest growth project \
  --store "$store" --world "$world" --stand S1 --cut "$cut" \
  --regime "$regime" --horizon 5y --currency cubic --json \
  | jq '.payload | {production, assumptions, receipt_digest}'
```

The read projects all 64 draws and eight conditional lists per draw separately.
`payload.draws` keeps their original IDs, weights, terminal quantities, removals,
events and volume-balance witnesses. `payload.production` reports means and
5th, 50th and 95th percentiles in ft³/ac. Production is terminal stock plus
removals on each complete path; total percentiles are computed from those path
totals, not from sums of product percentiles. Zero-weight paths remain visible
and do not contribute to the distribution.

This is inventory uncertainty under common supplied Sim growth rates. It does
not fit a growth law or price the projection. Observed regime triggers receive
no future measurements and defer according to the existing compiler rules.
The command accepts horizons of 1–200 years and refuses the complete read if
any path fails or the work budget is exhausted. It does not write columns or
evidence. The envelope's validity share counts compiled particle boundaries;
it is not a posterior probability or an ownership-area share.

```bash
cargo test -j 2 --locked -p fforest-market --test posterior_regime
cargo test -j 2 --locked -p fforest-cli --test forest_verbs process_posterior_project -- --nocapture
```

### What is the standing timber worth under those assumptions?

Add a second measurement at 11.875 inches in a new Sim store. The two
observations give equal support to both diameters under this error model.
The example treats them as measurements of the same stand at one time.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- ./sim-pair --posterior-pair \
  | jq '.payload.target.stands[0].posterior.observations'
printf '%s\n' '{"cents_per_ccf":{"ChipNSaw":2800,"Sawlog":6500}}' > ./sim-quotes.json
for store in ./sim-prior ./sim-pair; do
  cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
    --posterior-value "$store" ./sim-quotes.json --stand S1 | jq '.payload.valuation'
done
```

Supply nominal USD cents per hundred cubic feet for every product with
positive support. For an explicit zero price, list the product with
value `0`. The reader prices each possible tree list, rounds each
product half-even to cents, then computes the mean and percentiles of
the list totals. The result is in cents per acre. It excludes expenses,
tax, financing and future growth. These Sim examples have no field
calibration. The single-list projection, ownership and `--inventory-value`
paths still require a different opening.

The second observation reduces the estimated sawlog volume by about
91 ft³/ac and adds about 89 ft³/ac of lower-priced chip-n-saw. The table
converts the reported cents to dollars.

| Observed diameters | Volume (ft³/ac) | Mean ($/ac) | 5th | Median | 95th |
| --- | ---: | ---: | ---: | ---: | ---: |
| 12 in | 1,046.52 | 521.87 | 217.08 | 514.59 | 857.65 |
| 12 and 11.875 in | 1,044.64 | 487.78 | 217.08 | 361.79 | 857.65 |

The paired example has four equally likely list values. The median is the
first value whose cumulative probability reaches 50%, so it lands on the
second of the four.

### How often does harvesting beat holding?

Compare a harvest at age 18 with holding the trees through the same two
years. Both decisions start from the same cruise observations. Each possible
stand gets its own pair of discounted cash flows, so you can see which
decision wins on that stand and by how much.

Use a fresh directory on a Linux host configured for ledger writes.
The example keeps the original cruise times and takes a new evidence cut
at the first January 1 boundary on or after recording. It supplies a
16-year-old stand at that boundary. The hypothetical measurements describe
that opening, with no intervening growth inferred from the recording date.

This example is a sensitivity exercise. Its sparse stands start below the
growth model's lower limit of 40 ft² of basal area per acre. Check
`source.validity` before interpreting the numbers. The example holds
diameter fixed, so trees on either side of the 12-inch product threshold
stay in their original class.

```bash
cat > sim-terms.json <<'JSON'
{"annual_carry_cents_per_acre":100,"cents_per_ccf":{"ChipNSaw":2800,"Sawlog":6500},"obligation_cents_per_acre":0,"plant_cents_per_tree":0,"rate_bps":500,"terminal_stock":{"cents_per_ccf":{"ChipNSaw":3300,"Sawlog":6100},"non_timber_cents_per_acre":0},"thin_cents_per_acre":0}
JSON

for mode in posterior posterior-pair; do
  store="./decision-$mode"
  cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
    "$store" "--$mode" --with-regimes > /dev/null
  harvest=$(jq -r .harvest "$store/regimes.json")
  hold=$(jq -r .hold "$store/regimes.json")
  cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
    --compare-posterior "$store" sim-terms.json --stand S1 2y "$harvest" "$hold" \
    | jq '{validity: .source.validity, comparison: (.comparison | del(.positive_mass_pairs))}'
done
```

The sale pays $65 per CCF for sawlogs and $28 for chip-n-saw. Remaining
timber is marked at $61 and $33 respectively. Both alternatives pay $1
per acre each year and use a 5% annual discount rate. All other supplied
costs and the non-timber residual are zero. Values are nominal, before
taxes and financing. The horizon ends at harvest, before regeneration.

The comparison reports discounted cents per acre as decimal strings.
`a_minus_b` summarizes the differences on matched paths. Each of 64 draws
has equal weight, with eight conditional tree lists per draw. The three
`*_ppm` fields give the probabilities of either decision winning or a tie,
rounded independently to parts per million. Read `positive_mass_pairs`
for individual outcomes, weights, column IDs and validity. The comparison
leaves the store unchanged. Reversing the regime IDs reverses each difference.

To reproduce the calculation, read each `conditional_weight` as a binary64
number. Within each draw, add the difference between one and the exact
sum of those weights to the first largest weight. The comparison refuses
a discrepancy greater than eight times binary64 machine epsilon. Each
adjusted draw then contributes exactly 1/64 of the probability.

The second observation changes which decision has the higher mean.
These values are discounted dollars per acre. The last three columns
describe harvest minus hold on the same possible stand.

| Observed diameters | Mean harvest | Mean hold | Harvest wins | Mean difference | Median difference |
| --- | ---: | ---: | ---: | ---: | ---: |
| 12 in | 483.53 | 480.43 | 58.59% | +3.10 | +29.64 |
| 12 and 11.875 in | 451.82 | 456.22 | 50.00% | −4.40 | −36.27 |

With both observations, harvesting wins half the time and loses half the
time. The losses are larger on average. Subtracting the two separate
medians would give 333.42 − 393.30 = −59.88. Pairing the decisions first
gives a median difference of −36.27. The 5th and 95th percentiles of the
difference are −59.88 and +48.90 in both runs. Every simulated growth
boundary falls outside the supplied range (`out_share` is `1/1`), so these
figures illustrate how measurement uncertainty affects the comparison.

### What is a volume check worth before harvest?

Suppose you can pay $10 per acre to find out whether the stand has at
least 1,000 ft³ of sawlogs per acre. The check can be wrong. Assume it
reports positive 80% of the time when the stand meets that threshold
and negative 90% of the time when the stand falls short.

Use the same `sim-terms.json` and Linux setup as in the
[harvest comparison](#how-often-does-harvesting-beat-holding).
`--stocked` supplies 100 or 120 trees per acre for the two heights.
The growth limits stay the same. The first decision is harvest and
the second is hold.

```bash
store=./sim-stocked
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  "$store" --posterior-pair --with-regimes --stocked > /dev/null
harvest=$(jq -r .harvest "$store/regimes.json")
hold=$(jq -r .hold "$store/regimes.json")
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-posterior "$store" sim-terms.json --stand S1 2y "$harvest" "$hold" \
  --check-volume Sawlog 1000 800000 900000 1000 \
  | jq '{validity: .source.validity, check: .comparison.volume_check}'
```

The last three arguments give sensitivity and specificity in parts per
million, then the fee in cents per acre. Before checking, holding has the
higher mean discounted value, $1,114.82 per acre versus $1,104.09 for
harvesting. Each possible stand contributes to both observed results
according to the assumed error rates.

| Result | Probability | Mean harvest minus hold ($/ac) | Higher expected value |
| --- | ---: | ---: | --- |
| Positive | 45% | +72.07 | Harvest (`a`) |
| Negative | 55% | −78.47 | Hold (`b`) |

Only a positive result changes the decision. Switching when that happens
adds $32.43 per acre on average. After the fee, the expected gain is
**$22.43 per acre**. Raise the fee to `10000` cents and the net falls to
−$67.57. Choices and `net_sign` use unrounded amounts, so a displayed
zero can conceal a fraction of a cent. An impossible result has choice
`unreachable` and a null conditional mean.

Knowing the full path in advance would add at most $47.86 per acre here.
A perfectly accurate check at 1,000 ft³/ac reaches that ceiling. At
2,500 ft³/ac it adds only $29.35 because some stands below that threshold
still favor harvest. A coin flip adds nothing.

All growth boundaries in this example fall within the supplied limits.
The error rates, prices and growth assumptions remain hypothetical.
The check has no delay, does not change the forest and writes nothing
to the store.

### When should I buy a second volume check?

Use the [stocked stand and terms](#what-is-a-volume-check-worth-before-harvest)
above. Both checks ask whether the stand has at least 1,000 ft³ of sawlogs
per acre. The $1 screen has 95% sensitivity and 70% specificity. The $16
check is assumed to be perfectly accurate. The owner can spend up to $17
per acre, even on the most expensive outcome.

```bash
store=./sim-stocked
harvest=$(jq -r .harvest "$store/regimes.json")
hold=$(jq -r .hold "$store/regimes.json")
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-posterior "$store" sim-terms.json --stand S1 2y "$harvest" "$hold" \
  --check-budget 1700 \
  --check-volume Sawlog 1000 950000 700000 100 \
  --check-volume Sawlog 1000 1000000 1000000 1600 \
  | jq '.comparison.volume_plan | .best_policies as $best |
        .policies[] | select(.policy as $p | $best | index($p))'
```

**Screen first and pay for confirmation only after a positive screen.**
Hold after a negative screen. Otherwise harvest only if the second check
confirms the first. The screen comes back positive 62.5% of the time.
The expected fee is $1 + 0.625 × $16 = **$11 per acre**. The expected gain
after fees is **$34.47 per acre** over holding without measurements.

Reduce the budget by one cent to `1699`. The screen followed by
confirmation could cost $17, so it no longer fits. Buying just the $16
check now wins, with a net gain of $31.86 per acre.

Remove the `jq` filter to see all eight policies, including skipped
checks, unaffordable policies and ties. The two tests can observe
different products or thresholds. The model assumes immediate results
and independent errors given the underlying stand. It uses the same
possible stand for both tests, so their results can still be correlated.

### Will I have enough cash left after checking the stand?

In the [two-check example](#when-should-i-buy-a-second-volume-check),
both treatments need $2 per acre for two years of carry. The second
payment comes due before the harvest receipt on the same day. The owner
needs **$19 per acre** to cover that carry and the possible $17 in checks.

Keep the $17 survey budget fixed and vary opening cash. Use the same
stocked store, terms and regime IDs as above.

```bash
survey=(--check-budget 1700
        --check-volume Sawlog 1000 950000 700000 100
        --check-volume Sawlog 1000 1000000 1000000 1600)
for cash in 1899 1900; do
  cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
    --compare-posterior "$store" sim-terms.json --stand S1 2y "$harvest" "$hold" \
    --cash-reserve "$cash" "${survey[@]}" \
    | jq '.comparison.funded_volume_plan | {opening_cents, best_policies, best_net_cents}'
done
```

| Opening cash per acre | Best plan | Expected gain after fees per acre |
| ---: | --- | ---: |
| $18.99 | Buy the accurate check alone | $31.86 |
| $19.00 | Screen first, confirm only a positive result | $34.47 |

For one check, follow `--cash-reserve` directly with `--check-volume`.
The owner can always consider skipping the check. Each possible result
must leave enough cash for one treatment across **all** stands that could
have produced it. The treatment can change with the result. See
`outcomes[].required_opening_cents` for each treatment including fees.
A policy's `minimum_opening_cents` uses the treatment requiring less
opening cash for each result. `cash_reserve` still describes the stand
before fees. An empty `best_policies` means no choice fits. If skipping
checks is infeasible, the gain relative to skipping is null.

### Would revised carry costs change which check I buy?

Use the same survey and opening cash of $19 per acre. Suppose a prior
settlement was $10.10 for ten acre-years, raising the annual estimate
from $1 to $1.01 per acre. Create a Sim sample using the pinned money
fields from the supplied fixture.

```bash
jq -cS '.rows = [{acre_years:10, amount:"-10.10 USD", id:"annual", kind:"carry"}]' \
  crates/fforest-cli/examples/forest_stand/settlements.json > sim-carry.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-posterior "$store" sim-terms.json --stand S1 2y "$harvest" "$hold" \
  --settlement-feedback sim-carry.json 1900 "${survey[@]}" \
  | jq '{leader_before, leader_after, settlement_source, survey_change}'
```

Holding still has the higher mean value before buying information.
The original screening plan now needs **two more cents per acre**. With
cash fixed, the owner can buy the accurate check alone. The report
shows every tied original purchase and the extra cash it would need
at the revised rates, allowing a fresh treatment choice after each result.

To replay a [prepared sample](#which-settlements-could-the-operator-see-at-decision-time),
substitute the complete prepared report for `sim-carry.json` and add
`--settlement-source SNAPSHOT.json RULES.json CUTOFF_US` after `1900`.
The cutoff must be at or before the cruise opening. The example compares
the contents against the supplied publication index. The caller remains
responsible for the index and the applicability of those settlements.

The [native money test](e2e/stand_cash_fa.py) checks the carry rate and
cash requirements with FrankenAccounting's pinned `fa-money`. Run it
with `rch exec --job -- python3 -I e2e/stand_cash_fa.py --case funded_survey`.

### I paid for the screen. What should I do with the result?

Keep the **original** $19 opening cash and $17 survey budget. Add one
`--observed` per paid check, naming checks in the order you listed them.
For a positive screen, use the same [survey](#will-i-have-enough-cash-left-after-checking-the-stand)
and [carry sample](#would-revised-carry-costs-change-which-check-i-buy).

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-posterior "$store" sim-terms.json --stand S1 2y "$harvest" "$hold" \
  --settlement-feedback sim-carry.json 1900 "${survey[@]}" --observed one positive \
  | jq '{followup_change, current: .repriced.comparison.survey_followup}'
```

The $1 screen leaves $18 cash and $16 for surveys. At the original rates,
the quoted $16 fits after either result. Its value depends on the screen.

| Screen | Maximum confirmation fee per acre | Expected gain at $16 versus stopping | Next step |
| --- | ---: | ---: | --- |
| Positive | $16.00 | +$12.12 | Buy confirmation. Harvest if positive, hold if negative. |
| Negative | $6.38 | −$9.62 | Stop and hold. |

With revised carry, the owner must keep $2.02 available. After a positive
screen **the maximum fee falls to $15.98**. At the quoted $16, stop
measuring and choose harvest based on the positive screen alone.
Raise the original cash amount to `1902` and confirmation fits again.
If you already have both results, append `--observed two negative` or
`--observed two positive` to see the treatment after both fees.

For a decision at one set of prices, replace `--settlement-feedback sim-carry.json 1900`
with `--cash-reserve 1900` and read `.comparison.survey_followup`. The
original `funded_volume_plan` still compares purchases before observing anything.

- `stop.decision` gives the treatment and the probability of the supplied
  results. The two `next_check` outcomes give probabilities conditional on
  those results. Their `required_cents` include the next fee and exclude
  amounts already paid.
- `action` is `buy`, `stop`, `tie` or `unfunded`. The decision uses exact
  weights even when the displayed improvement rounds to zero. The net
  gain compares buying at the quote with stopping now. It is null if
  either option lacks cash. The survey budget is checked separately.
- `next_check.maximum_fee_cents` is the highest whole-cent fee that fits
  both limits and does at least as well as stopping. If stopping cannot
  fund a treatment, only feasibility matters. A null ceiling means even
  a free check cannot help. Once all checks are paid, `next_check` is null.

These Sim results are supplied for this comparison only. The command
leaves the inventory, ledger and settlement sample unchanged.

### What sawlog offer would change the decision?

Keep the stocked stand, two observations and sale terms from the
[volume check](#what-is-a-volume-check-worth-before-harvest). Compare
harvest (`a`) and hold (`b`) before buying any additional information.
Vary the sawlog sale price from $60 to $68 per CCF in whole cents.
Leave the standing sawlogs at $61 per CCF.

```bash
store=./sim-stocked
harvest=$(jq -r .harvest "$store/regimes.json")
hold=$(jq -r .hold "$store/regimes.json")
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-posterior "$store" sim-terms.json --stand S1 2y "$harvest" "$hold" \
  --price-range Sawlog 6000 6800 | jq '.price_range.bands'
```

Holding has the higher mean through **$65.89 per CCF**. Harvesting
takes the lead at **$65.90**. The chance of winning is the same at
both quotes. What changes is how much the owner earns on the stands
where harvesting pays more.

| Sawlog offer per CCF | Mean harvest minus hold per acre | Harvest wins | Hold wins |
| ---: | ---: | ---: | ---: |
| $60.00 | −$70.56 | 0% | 100% |
| $65.89 | −$0.08 | 50% | 50% |
| $65.90 | +$0.04 | 50% | 50% |
| $68.00 | +$25.17 | 50% | 50% |

Each band includes both endpoints. `higher_mean_pv` compares the exact
weighted sums of the 512 paired outcomes after each path settles to
discounted cents per acre. The displayed mean difference rounds to
whole cents, so a zero there can still have a winner. `at_low` and
`at_high` give the mean difference and the probabilities of each
result at those two prices. Win probabilities can vary within a band.
`comparison` still shows the original prices from the file.

To see what the second observation changes, create a fresh stocked
store with `--posterior --with-regimes --stocked` and repeat the
comparison using its regime IDs. With just the 12-inch observation,
harvesting wins on 58.59% of the weighted paths at **$64.45** and
still trails by $0.14 per acre on average. At **$64.46** its mean
pulls ahead by less than half a cent. The report shows `a` and a
displayed difference of `"0"`.

Use `--stock-price-range` and read `.stock_price_range.bands` to vary
only the standing price. Use `--shared-price-range` and read
`.shared_price_range.bands` to set both prices to the same quote.
Supply one range per run. If both values move too closely for the
search to resolve the ordering in 256 price evaluations, it refuses
with code 242. Narrow the range and retry. These are hypothetical
quotes on the same physical paths.

### Follow the stand through two final harvests

Run the same comparison through 2075 in a new directory. Each prescription now supplies planting
stock after both final cuts. The example saves the measured harvest and establishment records.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- ./sim-rotations --rotations
jq '.rotation, .validity, .unthinned.validity' ./sim-rotations/example.json
```

| Final cut | Planted the next year, trees/ac | Alive at age one, trees/ac |
|---|---:|---:|
| 2041 | 500 in 2042 | 450 in 2043 |
| 2073 | 600 in 2074 | 540 in 2075 |

Both alternatives remove 398.629 trees/ac at the second final cut. Across 49 years, standing
stock plus removals totals 7,302.34 ft³/ac with the initial thinning and 7,998.04 without it.
The example uses supplied 90% first-year survival. Both runs fall outside the supplied validity
range at 12 of 50 boundaries (`out_share = 6/25`). These numbers illustrate physical accounting
in one simulation. They cannot establish which treatment is better in the field.

`Regenerate` declares a method and deadline. To establish stock, follow it with explicit
`Plant` actions giving the species, stock and trees per acre. The deadline is measured from the
actual cut in calendar days. A late planting refuses with 141. A planting on the last requested
boundary still closes at age one. Check `production.basis.terminal_at` for the closing date.
`forest regime explain` returns the saved `payload.rotation` or `null` if none was recorded.

### What if the earlier harvest earns cash sooner?

Use the cubic `./sim-rotations` store above. This command reads both saved columns and writes
one JSON result to stdout. It does not rerun growth or change the store.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --value ./sim-rotations crates/fforest-cli/examples/forest_stand/terms.json > stand-value.json
jq '.a.total_pv_cents_per_acre, .b.total_pv_cents_per_acre, .a_minus_b_pv_cents_per_acre' stand-value.json
jq '.a.payments[] | select(.item != "Carry")' stand-value.json
```

The [sample terms](crates/fforest-cli/examples/forest_stand/terms.json) assume stumpage of
$45 for ChipNSaw, $18 for pulpwood and $65 for sawlogs per 100 cubic feet removed. Each acre
incurs $80 per thinning, $30 per regeneration obligation and $12 at each year end. Planting
costs $0.35 per tree planted. Each column has a separate $600/ac residual value at the end.
No sale of the closing inventory is added. The discount rate is 500 basis points (5% annually).

To change a quote, keep the compact, sorted JSON form, for example
`jq -cS '.cents_per_ccf.ChipNSaw = 12000' crates/fforest-cli/examples/forest_stand/terms.json > higher.json`.
Pass that file in place of the sample. Use integer cents or the string `"excluded"` for annual
carry. To select other columns, append their two `COL-…` IDs in order and key the two residual
values to those IDs. The saved opening, realization, currency and horizon must match.

The two prices reverse the ranking in the saved 49-year example. The thinned stand earns
its ChipNSaw payment up front on 974 ft³/ac. The unthinned stand sells 5,169 ft³/ac of
ChipNSaw in 2041, so a higher quote helps it more, even after discounting.

| ChipNSaw price per 100 ft³ | Thinned PV/ac | Unthinned PV/ac | Thinned minus unthinned |
|---|---:|---:|---:|
| $45 | $1,223.03 | $889.44 | +$333.59 |
| $120 | $1,953.67 | $2,754.38 | −$800.71 |

To find where the ranking changes, give one quoted product and an inclusive range
in **cents per 100 cubic feet**. Keep any explicit pair of column IDs after the range.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --value ./sim-rotations crates/fforest-cli/examples/forest_stand/terms.json \
  --price-range ChipNSaw 4500 12000 > chipnsaw.json
jq '.price_range.bands' chipnsaw.json
```

Changing one quote at a time gives these results for the saved pair. For example,
at $67.05 for ChipNSaw the thinned stand leads by $0.10/ac. At $67.06 the
unthinned stand leads by $0.05/ac.

| Product | Cents per 100 ft³ checked | Higher PV for thinning | Higher PV without thinning |
|---|---:|---:|---:|
| ChipNSaw | 4500–12000 | $45.00–$67.05 | $67.06–$120.00 |
| Sawlog | 0–12000 | $45.19–$120.00 | $0.00–$45.18 |
| Pulpwood | 0–12000 | $0.00–$120.00 | None |

Each band gives the higher present value (`a`, `b` or `equal`)
and the signed difference at its two endpoints. The main ledgers still use the
original terms. The range varies only the named quote and covers every whole cent,
including ties. Rounding can cause multiple switches. If the calculation needs
more than 256 paired valuations, it refuses the range. Try smaller intervals.

Amounts are nominal, pre-tax, unlevered USD per acre. The two totals and their signed
difference are strings in cents. Each total discounts operating payments and the residual
together before rounding. Separately rounded components can differ by one cent.
Inspect `a.validity` and `b.validity` alongside the payments. These are hypothetical terms
on one Sim draw, with the same 12 out-of-range boundaries as above. They provide no field
recommendation or appraisal. The M1 `forest regime compare` verb remains locked.

### What is the remaining stand worth?

In the [two-year comparison](#project-a-stand-and-replay-a-thinning), thinning pays
immediately but leaves less timber standing. To include that difference, use
[stock_terms.json](crates/fforest-cli/examples/forest_stand/stock_terms.json) with
the saved `./sim-thinning-demo` store.

```bash
terms=crates/fforest-cli/examples/forest_stand/stock_terms.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --value ./sim-thinning-demo "$terms" > stock-value.json
jq '.terminal_stock.columns, .a_minus_b_pv_cents_per_acre' stock-value.json
```

The top-level `cents_per_ccf` prices removed wood. The separate
`terminal_stock.cents_per_ccf` prices only the timber left at the last boundary.
The table holds the harvest quote at $45 per 100 ft³ of ChipNSaw and varies only
the closing quote for that product. Both stands keep the same assumed $600/ac
non-timber residual and 5% annual discount rate.

| Closing ChipNSaw quote per 100 ft³ | Thinned minus unthinned present value per acre |
|---:|---:|
| $0 | +$358.39 |
| $45 | −$70.79 |
| $120 | −$786.09 |

To find the switch, vary the closing quote in whole cents per 100 ft³.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --value ./sim-thinning-demo "$terms" --stock-price-range ChipNSaw 0 12000 \
  | jq '.stock_price_range.bands'
```

Thinning leads by $0.07/ac at $37.57. At $37.58 the unthinned stand
leads by $0.03/ac. To vary the harvest quote instead, use `--price-range`
and read `.price_range.bands`. With the closing quote fixed at $45, thinning
first leads at a harvest quote of $52.27. Check every band because rounding
can produce several ties or changes in the preferred treatment.

To move both quotes together on this stand, use
`--shared-price-range ChipNSaw 0 12000` and read `.shared_price_range.bands`.
Give the product an explicit price in both schedules. The base report
keeps the two supplied prices even if they differ. The trial price applies
to removals on their payment dates and to timber left at the horizon.

Use either `terminal_stock` or an all-in `terminal_cents_per_acre` keyed by
column. Each positive closing volume needs an explicit quote, even when the
quote is zero. The calculation rounds each product to the nearest cent with
ties to even, adds `non_timber_cents_per_acre`, and discounts that sum once.
The closing timber never appears in `payments`. Inspect `terminal_stock.columns`
for the product volumes and amounts and `terms.terminal_cents_per_acre` for
the two resulting marks.
These figures illustrate a single simulated stand under supplied assumptions.

### Can I pay the thinning crew before the buyer pays me?

Reuse the two-year [thinning example](#project-a-stand-and-replay-a-thinning).
Set the opening reserve to $24 per acre, in cents.

```bash
terms=crates/fforest-cli/examples/forest_stand/stock_terms.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --value ./sim-thinning-demo "$terms" --cash-reserve 2400 \
  | jq '.cash_reserve'
```

| Per acre | Thin (`a`) | Leave unthinned (`b`) |
|---|---:|---:|
| Opening cash needed if costs are due first | $80.00 | $24.00 |
| Opening cash needed if receipts settle against costs that day | $0.00 | $24.00 |
| Largest shortfall with $24 available and costs due first | $56.00 | $0.00 |
| Cash left after two years, including the opening $24 | $358.39 | $0.00 |

Thinning earns $438.39 at the opening boundary. Paying the $80 crew bill
first takes the balance to −$56 before the receipt arrives. Both paths
then pay $12 a year for two years. A negative balance shows an uncovered
payment. The example assumes no loan or financing charge. Unsold timber
and the terminal land value cannot pay a bill.

The `settlements` rows show each date's outflows, inflows and balances.
The cent amounts are decimal strings. `first_shortfall_at` uses the same
microsecond clock as `payments`. Costs omitted from the terms are outside
the calculation.

For a [Sim cruise](#what-is-a-volume-check-worth-before-harvest), pass
`--cash-reserve CENTS_AC` to `--compare-posterior`. Put it before any
[volume checks](#will-i-have-enough-cash-left-after-checking-the-stand).
Read `.comparison.cash_reserve` for each prescription's chance of a shortfall,
mean gap across all outcomes, and 95th percentile and worst opening needs.
`joint` shows how often both alternatives run short on the same draws.
Check `any_shortfall` even when the probability rounds to zero parts per million.

The [cross-project test](e2e/stand_cash_fa.py) independently reprices the
saved example with FrankenAccounting's native `fa-money`. It fetches the
pinned source, compares the three tables, builds in a temporary directory
and checks both sides of each reserve threshold. It also generates the
amount strings for the next example and checks the rates and revised
cash balances. It never opens a book.

```bash
rch exec --job -- python3 -I e2e/stand_cash_fa.py
```

### Which settlements could the operator see at decision time?

Use `--prepare-settlements SNAPSHOT.json RULES.json CUTOFF_US` on the
`forest_stand` example. All dates are signed UTC microseconds. Freeze the
rules and the publisher's index independently of the candidate amounts.
The cutoff must match the rules. The command returns a read-only Sim
report. Keep the full report for a verified property comparison.
Extracting only its `settlements` member produces a manual sample, and
is meaningful only when `status` is `prepared`.

* Both inputs specify `scope` of `Sim` and the same `authority` and
  `population` identifiers. The snapshot also includes `fa_revision` and
  `fa_unit` from the sample settlements, plus an array of `publications`.
* Each publication contains a `source` and the lowercase `sha256` of its
  canonical JSON bytes without a newline. A source contains `occurrence`,
  `work` (a unique job ID), `geography`, `visible_at`, `effective_at`,
  `previous` (the preceding source hash or null) and `row` (a settlement
  whose ID is the occurrence, or null to void it).
* Rules also specify `geography`, `kind`, `product` (null except for
  stumpage), `unit` (the row's exposure field), inclusive `from` and
  `cutoff`, and `index_sha256`. The publisher hashes a canonical JSON
  array of sorted distinct source hashes visible through that cutoff.

Replay with the same rules and cutoff. A later correction with an earlier
effective date cannot revise the earlier result. Missing evidence fails
the index check. No comparable work gives `missing_support`. The caller
supplies the trusted Sim index. This check cannot authenticate a publisher
or establish that manually supplied rows cover a population.

Run `python3 -I e2e/stand_cash_fa.py --case settlement_cut` on an RCH worker
for a complete two-cut example with a replacement and a void.

### Why did cash differ from the forecast?

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --settlement-variance forecast.json snapshot.json policy.json "$cutoff_us" \
  | jq '{complete, jobs, by_activity, unmatched_actual, dates, forecast_cash, observed_cash}'
```

Freeze the forecast before the observation period. It has the snapshot's
`scope`, `population`, `authority`, `fa_unit` and `fa_revision`, plus the
comparison's `geography`, the earlier `cutoff`, property `opening_cents`
and `floor_cents`, and a `lines` array. Each line records the planned
date `at`, a forecast `row` in settlement format, and the `occurrences`
expected to settle it. For a split, give every part its own occurrence,
amount and quantity in the snapshot. The policy contains the independent
`forecast_sha256` of the canonical forecast and a `rules` array with one
publication rule per comparable activity and product.

For a forecast of 2 units at 10¢ and a sale of 3 at 12¢, the additional
16¢ consists of 10¢ for the extra unit, 4¢ for the higher rate on the
original two, and 2¢ for the higher rate on the extra unit. Costs reverse
the signs. Rates use the exact signed amount divided by exposure. Each
component rounds half-even and any residual stays visible.

Timing moves each actual payment from the planned date to the date it
settled. That change sums to zero but can leave a bill unfunded. Missing,
ambiguous or unmatched work sets `complete` to false and leaves
`observed_cash` null. No rate or ledger entry changes. The
`cost_variance` case in [the Sim driver](e2e/stand_cash_fa.py) constructs
all three inputs and replays a month-end delay before and after correction.

### Would different crew bills and timber receipts change the plan?

Run this on the same two-year thinning example with $60/ac available.
The [sample settlements](crates/fforest-cli/examples/forest_stand/settlements.json)
represent **earlier simulated jobs** you judge comparable. Neither
prescription supplies its own future receipts.

```bash
demo=crates/fforest-cli/examples/forest_stand
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --value ./sim-thinning-demo "$demo/stock_terms.json" \
  --settlement-feedback "$demo/settlements.json" 6000 \
  | jq '{pools, before_cents, after_cents, leader_before, leader_after,
         gap_before: .baseline.cash_reserve.a.shortfall_cents,
         gap_after: .repriced.cash_reserve.a.shortfall_cents}'
```

| Prior work | At original rates | Settled | Revised rate |
|---|---:|---:|---:|
| Thin 2 and 8 acres | −$800 | −$160 and −$440 | $60/ac |
| Sell 100 and 900 ft³ of ChipNSaw | +$450 | +$100 and +$450 | $55 per 100 ft³ |

The small load sold for twice the price per cubic foot of the large
one. Pooling the $550 over all 1,000 ft³ gives the large load its proper
weight. The quote for unsold ChipNSaw remains $45 per 100 ft³.

The original rates favor holding by **$70.79/ac**. At the revised
rates, thinning leads by **$46.62/ac**. With $60/ac on hand, the
crew's bill previously left a $20/ac gap. Now that cash covers the
bill exactly, even if the buyer pays later that day.

To reuse the revised rates, save `jq -cS .updated_terms` from the full
output as the next terms file. Run the original and revised terms with
`--cash-reserve 6000` to reproduce `baseline` and `repriced`. On
`--compare-posterior`, append the same feedback option after both
regimes. The leader uses the rounded mean paired PV difference. Each
comparison keeps its full distribution, draw weights and shortfall risk.

The input must be canonical JSON. Keep the sample's Sim scope, FA
revision and USD version. Give each row a unique ID, a signed amount
in the exact FA form (`"-160.00 USD"`) and a positive whole quantity.
Use `thin` with `acres`, `plant` with `trees`, or `carry` with `acre_years`
for expenses. Use `stumpage` with `product` and `ft3` for positive sales.
The report compares each pooled settlement to the old rate on the same
quantity. Rates round once to cents, with ties to even. It rejects
missing quotes and excluded carry. The caller supplies the observations.
No live book is read, and this comparison does not establish that the
sample represents future work.

### What is it worth to change the harvest schedule?

Reuse the [two-stand property](#how-does-thinning-compare-with-holding-across-the-property)
with the same 300 ft³ annual limit. This comparison uses whole-property
PV. The stand's cash reserve does not apply here.

```bash
demo=crates/fforest-cli/examples/forest_stand
a=$(jq -er .regime ./sim-ownership/example.json)
b=$(jq -er .unthinned.regime ./sim-ownership/example.json)
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership "$demo/stock_terms.json" 2y "$a" "$b" \
  --settlement-feedback "$demo/settlements.json" --annual-cap-ft3 300 \
  | jq '{original: .harvest_plan.selected, effect: .settlement_feedback.effect,
         updated: .settlement_feedback.updated_harvest_plan.selected}'
```

`rate_change_cents` holds the old assignment fixed and changes prices.
`replanning_gain_cents` compares assignments at those new rates. The
planner checks the same stands, columns, annual limit and product flows.
With no feasible assignment, `effect` is null.

The old plan holds both stands and remains worth $1,214.16 at the new
rates. Thinning S1 and holding S2 raises that to **$1,224.53**, a gain
of **$10.37**. At a zero cap both plans hold both stands. At 300 ft³,
adding `--flow-ft3 0 Sawlog 1 200` makes both plans infeasible.

### Did the new rates force a change?

Add `--property-funding` to compare the original funded choice, the
same choice at revised rates, and the best affordable replacement.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership "$demo/stock_terms.json" 2y "$a" "$b" \
  --settlement-feedback "$demo/settlements.json" --annual-cap-ft3 300 \
  --property-funding "$demo/funding.json" \
  | jq '{original: .funded_harvest.plan.selected, change: .settlement_feedback}'
```

Read `held.cash.first_gap_at` to find the first payment the original choice
can no longer cover. `held.additional_opening_cents` is the extra cash it
would need. The calculation never adds those funds. A `forced_repair`
can leave the owner with a lower present value. Only a funded held choice
can earn a `replanning_gain_cents` comparison. When none of the offers
remain affordable the result says `no_funded_replacement`. If no plan was
initially affordable it reports `newly_feasible` or `still_blocked`.

### Could the crew bill have changed the funded choice?

The manual example labels its source `caller_selected`. To verify a
prepared sample, keep the original snapshot and rules. Using the saved
two-stand property and regimes above, double the harvest quotes, then
apply a $90 per acre crew bill to the same $20 opening and $1 floor.

```bash
demo=crates/fforest-cli/examples/forest_stand
jq -cS '.cents_per_ccf |= with_entries(.value *= 2)' "$demo/stock_terms.json" > higher.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --prepare-settlements "$demo/crew_snapshot.json" "$demo/crew_rules.json" 5 > prepared.json
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --compare-ownership ./sim-ownership higher.json 2y "$a" "$b" \
  --settlement-feedback prepared.json \
  --settlement-source "$demo/crew_snapshot.json" "$demo/crew_rules.json" 5 \
  --annual-cap-ft3 300 --property-funding "$demo/funding.json" \
  | jq '{settlement_source, original: .funded_harvest.plan.selected, change: .settlement_feedback}'
```

The example rebuilds the selection through the inclusive cutoff and
checks the entire report, including the coverage of excluded jobs.
A missing match, a changed report or a cutoff later than the inventory
cut stops the comparison. The verified report records the cutoff and the
hashes of the rules, publication index and selected settlements. The
caller still supplies the trusted index. Neither input sets the budget.

For an independent check, run
`rch exec --job -- python3 -I e2e/stand_cash_fa.py --case funded_oracle`.
Append `capacity_upgrade capacity_offers` to check the fee ceiling and
priced choices in the same run. All three cases share one private build
of the pinned money executable and use separate saved properties.
The test builds the pinned FrankenAccounting money library separately,
parses the signed amounts and enumerates all four choices on the two
mapped stands. It checks the original plan, the same plan at revised
prices and the best funded alternative. It also reports separately on
injected paths for a one-cent loss, restoration and a search limit.
These checks cover synthetic planning only. They cannot certify a
company balance or authorize a posting.

### Inspect retained stores, claims, units, and substrate registries

The examples below are read-only. **Other commands can write.** In particular, `ledger act commit`,
`forecast register`, `forecast resolve` and several `data` commands can change state. The root and group
help show each command's registered kind. Check the leaf help and [the verb registry](registries/verbs.toml)
for the required role and possible writes.
The registry classifies `data notice` as a read, but it writes `NOTICE.txt` and `attribution.json` under
`--out`. Use a fresh output directory. Commands delegated to ingest may also save their result in a
writable `FFOREST_STORE`, even if a later staged-file check fails. The route harness above writes
`target/e2e/landbase_routes.ndjson` by default. Set `E2E_LOG` to choose a different file.

For `data catalog --role`, use `observation` (alias `measured`) or `prior` (alias `model`). A matching
source is returned with **all** its products. Check each product's method before using it as evidence.
Omit the filter to list both roles. An unknown role returns a usage error even on an empty catalogue.

For `forecast register`, use a provisioned study and set `FFOREST_INFO_SET` to the digest returned by
[`retain_info_set`](crates/fforest-ledger/src/forecast_registry/inputs.rs) for the sorted SHA-256 hashes
of the imported publisher bytes. A missing setting denotes an empty list. It supplies no comparator.
`--baseline persistence` uses the last eligible observation and `--baseline seasonal` requires the same
interval one civil year earlier. `--baseline reference:ID` needs the named institution's witnessed
FMT-FCST-2 publication. An absent or ambiguous comparator returns 224. A preview computes the
prospective IDs without writing. The same IDs require the same head, inputs and clock.

You can retry with the 64-character question ID from a successful registration.
The registry recovers the saved question even if the old question list is unavailable.
If the saved bytes conflict with the question, both `--dry-run` and a live registration
return 218. An unreadable publisher file that could establish an earlier publication
also returns 218. Restore the original file before retrying. A registration at or after
the verified publication cutoff returns 222.

After restart, `forecast ledger` checks retained input membership against the original registration.
Each input digest must identify one release before registration. A missing or ambiguous release
gives 225. A missing or corrupt file for an identified release gives 218. Later imports of identical
bytes cannot change the original selection. For an unresolved auction without proven
lot timing, `forecast due` reports null for both the deadline and overdue flag. Older records are
unchanged. Keep trials in disposable stores. The [forecast exercise](e2e/wp08_forecast_m0.sh)
uses synthetic observations and a test signer. A successful registration alone cannot establish skill.

Run `forecast resolve --question ID --dry-run` to check the mirrored outcome and get a
`confirm_digest`. Replace `--dry-run` with `--confirm DIGEST` to commit. If the forecast journal
has advanced, preview again. Retrying a settled snapshot returns its original record, including
for a void auction. A scored revision also clears the question from `forecast due`.
If a later revision conflicts with the frozen rule, the registry records that revision and
returns 270. This also applies when the mirror receives an older issue of the same release
after settlement. Preview again and confirm with the new digest to read the original score
and the recorded revision.
Another copy of the same publisher bytes cannot create a second outcome.

The recorded score and eligibility answer different questions. A backfill can prove the
outcome was already public when the witness signed. In that case the score stays in the
ledger and eligibility changes to 225. A later valid receipt can cover a registration
after an invalid signature if it still precedes the deadline. A bootstrap registration
keeps its original receipt. The [witness exercise](e2e/wp08_witness_eligibility.sh)
checks these decisions with synthetic signatures, including a copy of the outcome
disguised by a different snapshot ID.

Candidates that share a baseline share a witness deadline. This also holds when a
candidate links two baselines. For example, if one candidate requires a strict
cutoff, a receipt at the target start is too late for every linked forecast.
Filtering `forecast ledger` changes which rows you see. It cannot relax the
deadline. Unrelated forecasts recorded at the same time keep their own deadlines.

### How do I pin the first copy of a publisher's terms?

The [Week-1 manifest](registries/m0_week1_mirror.toml) starts empty. Before activating a release,
the Data Lead records its source ID, release, rationale, tier, verification date and terms URL in the
[selection](docs/delivery/m0_week1_selection.md). The owner records one approval with its dated
reference there. The command checks that record but cannot authenticate the reviewer.

On the data host, the `fforest-mirror` account needs the publisher's declared contact in
`mirror_identity.toml` and the approved `FF-ORA-CURL` pin in `franken-stack.lock`. With
`$root` set to the store directory and the two names copied from the reviewed selection, run

```bash
python3 -I tools/week1/capture.py --root "$root" --observe-terms "$source_id" "$release"
```

This fetches only the terms. The JSON includes the tool pin and retrieval bounds in Unix
microseconds. Check the bytes under `$root/custody/week1/raw/<terms_sha256>` against the intended
terms page before copying the returned `terms_sha256` into the matching manifest row. The observation
leaves activation, release receipts and forecast inputs unchanged. After activating the reviewed
rows, including the expected TTPT and LDAF issues, run

```bash
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" --require-expected-issues
```

Capture rechecks the terms. If they changed, the release stays pending in custody.
To try the sequence locally with synthetic data, run `bash e2e/data_week1_capture.sh`.

### How do I finish a capture after the process stops?

As `fforest-mirror`, repeat the interrupted command with `--resume`. Keep `--retry-pending` if
the interrupted command was a retry. For example, after an interrupted full capture, run

```bash
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" \
  --require-expected-issues --resume
```

After storing a release, capture saves its status and any receipt together in
`custody/week1/capture-progress.json` before publishing either file. Resume checks the manifest
order and pins, selection, publisher settings, consumer holds, curl identity and stored evidence.
It finishes publishing that pair with the original retrieval times, then processes only the rows
listed in `resumed_rows` in the new summary. If only the summary was missing, this list is empty
and there are no network requests.

Until the pass finishes, verification and both exports refuse even if an earlier pass left valid
receipts for every release. A verified summary retires the checkpoint. Use `--retry-pending`
separately for any remaining outages (exit 4). A fresh full capture can contact publishers again.

Recovery covers process interruption after a checkpoint. An unfinished transfer may need to run
again. With no checkpoint, changed inputs or damaged evidence, resume stops before fetching.
If interruption preceded the first checkpoint, repeat the original command. Preserve damaged
stores for inspection.

### How do I retry an outage without refreshing completed releases?

After a pass that wrote a status for every release, use the same reviewed manifest and store.

```bash
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" \
  --require-expected-issues --retry-pending
```

The command rehashes the supplied releases before fetching. Missing or damaged records stop the
retry with exit 8. Completed receipts stay untouched, even if a publisher has since revised a file.
The summary lists `retried_rows`. With no pending rows the command makes no requests and leaves the
previous summary on disk. Omit `--retry-pending` for a full refresh that records new vintages.

After the owner reviews changed terms and re-pins the observed digest, a retry fetches the release
and terms again. A failed fetch keeps the release pending (exit 4) and its dependent gates held.
An earlier receipt cannot satisfy the retry.

If the download succeeds but the terms request fails, the mirror keeps that body in protected
custody. Each distinct body remains linked to its release through later retries and full refreshes.
Verification checks the original custody copy even if a later public download has identical bytes.
Only a completed capture can supply a receipt or forecast input. Older pending records carry their
last known digest forward. A link already lost in a previous refresh cannot be reconstructed.

If a reviewed source-to-consumer map is available, pass `--consumers "$map"` on each capture, retry
or verification. Pending rows then list the consumers for the exact source ID alongside the built-in
admission and BD-110 holds. The supplied map must cover every requested source with a BD-110 entry.
A draft or incomplete map stops the run before any requests. Without this option, the capture
summary lists only the built-in holds. The separate `--handoff` export always requires a map and
defaults to [the repository copy](docs/delivery/data/source_consumers.csv).

### Where is timberland concentrated?

Use [FIA EVALIDator](https://apps.fs.usda.gov/fiadb-api) county estimates to
screen regions before choosing a stand. Save unfiltered FIA `fullreport`
responses as NJSON. Use `County code and name` for rows, `Ownership group - Major`
for columns and the current inventory for both. Choose one evaluation per state.
Keep the query URLs, evaluation years and original files on the external data disk.

With `DATA` set to an existing directory on that disk, read report 3 (timberland
acres) first. The optional reports are 18 (volume), 208 (annual net growth) and
232 (annual removals). All three measure merchantable bole wood of growing-stock
trees at least five inches in diameter at breast height, in cubic feet or cubic
feet per year. A measure can span several files with disjoint state selections.

```bash
python3 -BI ingest/fia_counties.py "$DATA"/area.json "$DATA"/volume.json \
  "$DATA"/growth.json "$DATA"/removals.json
```

The reader checks inventories, database versions, sampling errors and publisher
totals before writing CSV to stdout. Keep `fia_fips` and `evaluation` as text.
Historical county codes may have no match in a current map. `all_` columns are
reported totals, including any unclassified ownership. Read `_se_pct` as relative
sampling error and `_plots` as supporting plot count. Blank cells lack an estimate.
Growth and removals can have support where current acreage is missing.

County totals cannot establish a tract boundary, harvest rights or a stand
inventory. This offline screen does not admit data to the mirror or establish
the remeasurement support required for Sabine Pine.

### What else can I check for each timberland area?

[The public landscape screen](ingest/timber_screen.py) joins a priority CSV
to county summaries stored on the external data disk. Set `DATA` to the existing
project directory there. Keep raw GIS inputs, processing scratch space and
outputs on that volume. The prepared snapshot includes an offline map at
`national/index.html` and its capture manifest at `national/sources.json`.

```bash
python3 -BI ingest/timber_screen.py "$DATA/us-timberland/atlas/major-areas.csv" \
  "$DATA/national/results"
```

The priority CSV adds a `matches_2024_code` flag to the FIA columns above.
The reader selects county layers from `results` and joins by exact five-digit
county code. It accepts a subset of the layers. Blank cells mean unknown and
an observed count of zero stays zero. Keep the FIA sampling errors and plot
counts with any comparison.

TreeMap estimates describe supported 30 m forest pixels. LCMS change acres
span the mapped landscape, including land outside FIA timberland. A 3DEP
footprint hit indicates coverage at a sample point. Ownership classes,
easement intersections and Maine parcel counts cannot establish title.

For a haul scenario, supply both `--usd-per-mile` and `--payload-tons`.
The estimate prices both legs over the mapped in-state primary and secondary
road network to an EPA sawmill candidate. It excludes the two reported gaps
between reference points and roads. Verify access, road restrictions, mill
operations and delivered prices before using a route for a real sale.

### How closely does mapped removal follow a recorded treatment?

[Compare annual LCMS class 9 counts](ingest/treatment_timing.py) around each
FACTS calendar completion date. Use the mounted snapshot from the previous
section. Add `--records` for activity IDs and counts, or `--pooled` to combine
completion years within each activity group.

```bash
python3 -BI ingest/treatment_timing.py "$DATA/national/treatments.csv" \
  --sha256 fdecf837a0e10d663839d43e8189bd280ff1d3aac7bb650d3186e82e912d6254
```

The reader checks all IDs before selecting the 288 records completed in
2023–25. Four describe natural changes. Each year uses its own supported
pixel count. A blank means the observation or comparison is unavailable.
`half` means class 9 covers at least half those pixels. Each pair compares
the completion year with one adjacent year on the same records.
In the fixed 2023–25 window only the 125 activities completed in 2024
have the previous year, completion year and following year.

Of the 36 clearcuts completed in 2024, 14 met the threshold that year alone,
14 in both 2024 and 2025, four in 2025 alone and four in neither year. For
the 73 commercial thinnings the respective counts were seven, zero, four
and 62. These signals can recur within one polygon. Avoid adding annual
counts or treating the comparison as a measure of harvest accuracy.

Open `national/overlap.html` on the data disk to see which 30 m locations
were flagged in both years. The [cell reader](ingest/treatment_overlap.py)
reproduces the cohort export. Add `--records` for all 1,357 activities.

```bash
python3 -BI ingest/treatment_overlap.py "$DATA/national"
```

Each row counts distinct locations within the named group. Groups overlap.
For example, `cells_011` counts locations with support in all three years
and a removal classification in 2024 and 2025 only. Pair columns use support
in both named years. The archive has 397,831 distinct locations, including
20,367 found in multiple activity records. Among the 14 clearcuts above
that met the threshold twice, 1,308 of 1,317 locations flagged in 2025
were also flagged in 2024. This comparison cannot establish a second harvest.

### How do I check that a held-out plot stays out of a growth fit?

Run the [synthetic pair replay](e2e/wp05_fiapair.sh) from the repository
root. It uses RCH and the committed revision. The second command reads the
same three files in the growth workspace.

```bash
bash e2e/wp05_fiapair.sh
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu -p fforest-growth --test fia_pair_crossing
```

In the [invented visits](ingest/crates/fforest-ingest/tests/fixtures/fiapair/mod.rs),
five pairs meet the initial screen. The [compiler](ingest/crates/fforest-ingest/src/compile/fiapair/mod.rs)
holds out one pair and excludes two earlier pairs from the same plot lineage.
The two training pairs retain a zero and a negative diameter change. The
growth test also accounts for one death, two removals and one missing status.
The replay writes 12 checks to `target/e2e/wp05_fiapair.ndjson`. The
three [reference files](ingest/crates/fforest-ingest/tests/golden/fiapair)
contain synthetic observations only.

Eligibility depends on planted loblolly at the **previous** visit. A clearcut
can change the next forest type. The plot stays in the study and its earlier
visits stay out of training if it belongs to the holdout.

The [ingestion tests](ingest/crates/fforest-ingest/tests/mfia.rs) check
which prior condition and sampling share go with each training tree.
The [growth tests](crates/fforest-growth/tests/mfia_training.rs) supply
invented prior conditions independently. The three standard files contain
the current forest type. Using them alone cannot reconstruct the earlier
type or the sampling shares. The earlier inputs stay in quarantine until
there is an approved way to supply them to a live model.

```bash
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu --manifest-path ingest/Cargo.toml -p fforest-ingest --test mfia
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu -p fforest-growth --test mfia_training
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --target x86_64-unknown-linux-gnu -p fforest-growth --lib -- fit::mfia::
```

The [model tests](crates/fforest-growth/src/fit/mfia/tests.rs) use
40 synthetic counties. They recover a known height curve from site trees
and measured stems. For new trees, the model estimates a count over the
sampled share of a condition. Each county sits out a turn so the tests
can compare its predicted counts with rates calculated from the other
32 counties. The example checks how the equations behave on invented data.

The mortality and survivor-growth fits use separate sets of trees. A
recorded death or removal contributes to the mortality calculation.
For growth the tree must have survived to the next measurement, and its
diameter may have stayed the same or fallen. The solver needs a sourced
measurement error and bark ratio. The values in the tests are synthetic.
To run the longer [diameter checks](crates/fforest-growth/src/fit/mfia/diameter/tests.rs)
use the release profile.

```bash
rch exec --require-remote --base "$(git rev-parse HEAD)" --clean-overlay --no-overlay -- \
  cargo test -j 2 --locked --release --target x86_64-unknown-linux-gnu -p fforest-growth --lib -- \
  --ignored --test-threads=1 --nocapture fit::mfia::
```

The compiler takes reviewed measurements and county weather. Public county
totals cannot supply individual observations. A live fit still requires
pinned state snapshots, reviewed field mappings and approved exchange.

### How do I replay the estimation and recovery probes?

Run both commands at the repository root. Each uses RCH to build the
committed revision and runs the probes beside their inputs on the worker.

```bash
bash e2e/wp05_fit.sh
bash e2e/wp05_recover01.sh
```

The first run checks 11 cases, including the variance of a population
estimate, survival over 7.1 years and the refusal of held-out training plots.
The positive-only comparison runs separately with the test feature enabled.
The second run checks five replicates each for ordinary growth, zero growth,
low growth, changed measurement height and mortality dependence. It also
registers a run slot in a temporary directory, checks that a duplicate is
refused and reads the repository registries. It files no gate record.

Inspect `target/e2e/wp05_fit.ndjson` and `target/e2e/wp05_recover01.ndjson`
after a successful run. Set `E2E_LOG` per command to choose a different
path. The runner prints the directory containing the exact commands and
raw worker output. These small synthetic runs check the computation.
The [full recovery experiment](docs/timberland/README.md#what-the-growth-experiment-establishes)
uses 100 replicates per arm. Run `python3 -BI e2e/wp05_replay.py` to
audit all 500 retained outcomes without rebuilding the models. A gate
record still requires a registered host.

### Can I measure a captured FIADB ZIP without unpacking it myself?

Yes. Use the [capture reader](ingest/fiadb_capture.py) on the data host with
a reviewed Week-1 `--handoff` export and its expected SHA-256. Choose a public
`usfs.fiadb` release by its exact manifest label. Use existing scratch space
outside the capture root and set the maximum expanded size in bytes.

```bash
python3 -BI ingest/fiadb_capture.py --root "$root" --handoff "$handoff" \
  --handoff-sha256 "$handoff_sha256" --release "$release" --state TX \
  --scratch "$scratch" --max-member-bytes "$limit" --evalid "$evalid" \
  --sqlite3 "$sqlite3_path" --sqlite3-sha256 "$sqlite3_sha256"
```

The reader checks the selected status, receipt, terms and ZIP in `mirror/week1`.
It accepts one nonempty stored or deflated member and never uses an archive
name as a destination. It removes the scratch database before printing results.
A pending, protected, ambiguous or changed release stops the run. The command
reads no custody payloads and makes no network requests.

The first run gives provisional counts and the uncompressed `snapshot_sha256`.
The separate `capture.archive_sha256` identifies the downloaded ZIP. Supply
`--sha256 "$member_sha256"` to check an independent member pin. Add the
[growth selection flags](#how-many-of-those-visits-support-growth) to measure
the same release against a reviewed county map. The reader relies on the
pinned export for the capture review. It does not verify the entire mirror.

### How many planted loblolly visits are in one FIADB evaluation?

Use [the provisional counter](ingest/fiadb_counts.py) with Python 3.11+ and a reviewed
`sqlite3` CLI supporting safe mode, JSON output and `pragma_table_list`. Run on the data
host under the account authorized to read the file. Keep protected data in custody.
Use the standalone, uncompressed state database. Obtain its expected SHA-256, the
approved executable path and its SHA-256, and the evaluation ID from the reviewed inputs.
The database digest covers the **SQLite member** inside the download.

```bash
python3 -BI ingest/fiadb_counts.py "$database" --state TX --evalid "$evalid" \
  --sha256 "$member_sha256" --sqlite3 "$sqlite3_path" --sqlite3-sha256 "$sqlite3_sha256"
```

Read `county_clusters` and `valid_2015_2025_pairs` together. The
[shared query](ingest/crates/fforest-ingest/src/sources/fiadb_counts.sql) counts distinct
current plots assigned to the evaluation with a planted loblolly condition
(`STDORGCD=1`, `FORTYPCD=161`), a prior key and a measurement year in 2015–2025.
Two qualifying conditions on the same visit count once. The state totals include
all eligible counties in the supplied state. There is no East Texas or West Louisiana
geographic filter. The result includes the pins, SQLite version and query digest.

A valid evaluation can have zero qualifying visits. A missing or mismatched evaluation,
conflicting visits, an invalid county or a database with journal sidecars stops the
command without a report. Evaluation IDs, state codes and measurement years use integer
or decimal text cells. A binary year cannot qualify a visit, even if its bytes look
like a year. A qualifying county code must be stored as an integer from 1 to 999.
The command runs read-only and emits no plot keys or coordinates.
Run `python3 -BI tests/test_fiadb_counts.py -v` to exercise generated databases locally.

These counts are provisional under BD-099. Even 20 Texas counties and 200 visits leave
the county roster, §14 pair eligibility, pinned growth edition and price evidence
for separate review. This command neither admits a release nor issues a wedge verdict.

### How many of those visits support growth?

For Texas or Louisiana, add a reviewed selection file and its expected SHA-256 to
the same command. The selection ties the uncompressed database to a release date,
volume edition, growth evaluation and county map. Obtain both pins from the review.

```bash
python3 -BI ingest/fiadb_counts.py "$database" --state TX --evalid "$evalid" \
  --sha256 "$member_sha256" --sqlite3 "$sqlite3_path" --sqlite3-sha256 "$sqlite3_sha256" \
  --growth-selection "$selection" --selection-sha256 "$selection_sha256"
```

The selection is a UTF-8 JSON object of at most 64 KiB. This small example shows
the shape only. Supply the actual digest, date, evaluation and full reviewed roster.

```json
{
  "state": "TX",
  "snapshot_sha256": "<SHA-256 of the SQLite member>",
  "evalid": 482023,
  "effective_release": "2026-02-01",
  "volume_edition": "NSVB-2023-09",
  "counties": {"48403": "east_tx", "48453": "other"}
}
```

Use five-digit FIPS keys. Each county is `east_tx` or `other` in TX, and `west_la`
or `other` in LA. An unlisted provisional visit stops the calculation. The selection
supplies the release, edition and geography. The command cannot independently
verify those facts with the publisher.

The [growth query](ingest/fiadb_growth.sql) checks the selected population's unique
key against `POP_EVAL_TYP` for `EXPGROW`. It compares the original visits with those
having a positive numeric `PLOT.REMPER`. The [FIA field guide](https://research.fs.usda.gov/sites/default/files/2023-11/wo-fiadb_user_guide_p2_9-1_final.pdf#page=68)
explains why a previous plot key alone does not establish a growth interval.
Missing and nonpositive periods appear separately in `excluded`. Conflicting
periods, text and binary values stop the report.

Read `statewide` and `region` separately. In a generated example, ten missing
and two nonpositive intervals reduced 20 counties and 200 visits to 19 counties
and 188 pairs. The `tx_shortfall` was one county and 12 pairs. Zero shortfalls
cover only the two Texas count thresholds. Louisiana has no assumed threshold.
The result carries no TTPT price evidence, mirror approval or gate decision.

### Which counties still contribute after the growth check?

Add `--county-support` to the growth command above or to `fiadb_capture.py` with
the same growth selection. The report adds two sorted lists of five-digit FIPS
codes. `county_support.statewide` includes each county with a qualifying pair,
and `county_support.region` is the East Texas or West Louisiana subset. A county
loses its place when its last eligible visit drops out. The lists contain no
plot identifiers, coordinates or per-county pair totals.

To use these lists in Rust, retain the exact report bytes and the SHA-256
recorded independently when they left quarantine. The
[wedge verifier](crates/fforest-verify/src/gates/wedge01/growth.rs) checks the
report, reviewed selection and SQLite member against their respective pins.

```rust
use fforest_verify::gates::wedge01::{FiaCountSummary, PinnedGrowthReport};

let tx = PinnedGrowthReport {
    bytes: &report_bytes,
    report_sha256,
    selection_sha256,
    snapshot: &tx_member_pin,
};
let counts = FiaCountSummary::from_growth_reports(tx, None)?;
```

The second argument accepts a Louisiana report as `Some(la)`. Texas supplies
the statewide thresholds. Louisiana contributes only its western subtotal.
Use the same checked member pins when evaluating the wedge. See the
[evidence requirements](crates/fforest-verify/CONTRACT.md#forest-support-for-sabine-pine)
for the state releases, volume edition and remaining price inputs.

### How do I check suppression in a Texas timber price issue?

The price check counts **stumpage cells**. Suppose two products each have
two regional prices. If both rows contain one published price and one
suppressed price, quarantine marks both rows redacted. The price test sees
two suppressed cells out of four. Exactly half is within the limit.
Unavailable prices stay in the denominator. Delivered prices stay out.

The [ingest library](ingest/crates/fforest-ingest/src/sources/southern_prices/ttpt.rs)
offers this calculation for a single admitted Texas Timber Price Trends (TTPT)
issue. Inside the mirror role, call `SouthernAdmissionReport::ttpt_stumpage_counts`
with the configured account UID, registered dialects, parse options, reviewed
text SHA-256 and expected row keys in ID-column order. The method checks the
PDF and conversion against the issue pins and returns counts and digests.
See the [input requirements](ingest/crates/fforest-ingest/CONTRACT.md#southern-stumpage-prices).
The reader expects a reviewed pipe-delimited layout. There is no bundled
publisher dialect or live issue selection.

For Sabine Pine, preserve both expected calendar positions even when one
is pending. Cite the checked issue or suspension notice for each available
position in calendar order. The [decision record](crates/fforest-verify/CONTRACT.md#price-support-for-sabine-pine)
keeps the cell counts and total for each observed issue so readers can
recompute the share. A pending position has no price digest. An observed
issue with no cells supplies no positive evidence. Louisiana reports remain
separate validation evidence.

### Can I run the PDF conversion inside the mirror?

On a Unix mirror host, the [ingest converter](ingest/crates/fforest-ingest/src/mirror/pdf.rs)
runs Poppler's `pdftotext -layout` on the captured bytes. Supply the configured
mirror account UID, a reviewed `OraclePin` for the absolute executable path,
exact version number and SHA-256, and the byte limits and timeout for the issue.

```rust
use fforest_ingest::mirror::pdf::PinnedPdfText;
use fforest_ingest::sources::southern_prices::admit_southern_issues;

let converter = PinnedPdfText::new(mirror_uid, &pin, limits)?;
let report = admit_southern_issues(&manifest, &captures, &prior, &converter, &pin)?;
```

The same converter works with `stage_and_classify_presale` for Washington and
British Columbia packages. A damaged package produces a nonqualifying manifest.
An unverified converter or a different account stops staging. See the
[fixture instructions](ingest/crates/fforest-ingest/CONTRACT.md#pdf-layout-conversion)
to exercise both paths without fetching a publisher document.

### How do I check the forecast inputs against the mirror?

The Python bootstrap registrar can check its forecast inputs against an existing Week-1 capture.
As the `fforest-mirror` account, select a manifest covering the releases you want to verify. With
the store root in `$root`, the chain in `$chain` and its information sets in `$info_dir`, run

```bash
inputs_dir="$(mktemp -d)" &&
python3 -I tools/week1/capture.py --root "$root" --manifest "$manifest" \
  --bootchain-inputs > "$inputs_dir/contents.json" &&
python3 -I tools/bootchain/bootchain.py verify --chain "$chain" --info-dir "$info_dir" \
  --bd115-receipts "$inputs_dir/contents.json"
```

`--bootchain-inputs` reads the store without fetching. It requires current selection approval,
verification dates and terms URLs, and checks that each recorded tier still agrees. Use
`--verify-only` for an offline rehash if approval has been withdrawn. A successful export emits a sorted,
deduplicated array of **current captured content** hashes. Pending releases or damaged records
return diagnostics and a nonzero exit. The same array works with `archive-drill --bd115-receipts`.
Keep the array with the corresponding chain and source evidence. Later exports can change when
a publisher revises a release. The array checks membership only. Proving availability at forecast
time still requires a witness.

To rehearse the retrospective drill with synthetic outcomes, run

```bash
gold=tools/bootchain/goldens
python3 -I tools/bootchain/bootchain.py archive-drill \
  --archive-dir "$gold/archive" --ids-csv "$gold/ids.csv" \
  --bd115-receipts "$gold/bd115_receipts.json"
```

For owner data use the frozen `ids.csv`, one `<stream_id>.csv` per listed stream and the corresponding
capture array. Give WA DNR and BCTS the same lane ID for a joint auction study. The drill combines
their rows **before** balancing the quarters. It keeps the earliest sales by date and outcome ID,
breaking ties by stream ID. A sale ID may recur in the other market, but only once per stream.
Use `YYYY-MM-DD` dates in the stated calendar quarter. A missing file or invalid row stops the drill
with `FFOREST-REF-218` even when balancing would have dropped the row.

The [example CSV](tools/bootchain/goldens/archive/bc.bcts.auction.csv) includes the eight transcription
columns plus `baseline_score`, `forecast_score` and `span`. Supply both scores on a common scale across
the lane. For constant spans, `--spans-json` accepts a canonical JSON object keyed by stream ID.
Per-row spans take precedence. A missing span leaves the breach rate undefined and the lane descriptive.
With raw outcomes alone, the drill can compare persistence to the prior mean within each stream
for diagnosis. It leaves mixed-unit prices unpooled. The drill spends no prospective resolutions.

To exercise the handoffs without a mirror account, run these from the repository root.
The deadline rehearsal needs Python with SQLite serialization support. The other two
commands use RCH for Rust, and the wedge check also uses `b3sum`.

```bash
bash e2e/week1_close_witness.sh
bash e2e/wedge_evidence_join.sh
bash e2e/week1_forecast_inputs.sh
```

The first command interrupts and restarts a fixture close, then checks whether the
original two-week deadline survives a reopen and a restore. The second uses synthetic
SQLite rows and price tokens to check county support and the last two expected
issues. A `match` means the observed outcome agrees with the fixture, including
expected refusals. The third replays staged releases in a scratch forecast registry.
Two Washington sales have identical bytes, so their shared digest alone cannot
identify the sale once both have been imported. None of these commands records a
live gate or starts the Week-1 clock.

Add `--require-pairable` to `verify` before comparing scores. Every forecast must cite
an earlier baseline or reference in its batch with the same information set. Ordinary
verification also lists differences in question or scoring rule under `unpairable_224`.
The frozen example illustrates why this matters. Its PPI forecast at sequence 4 cites the
BCTS auction baseline at sequence 2. The chain is intact, but both fields differ, so
`--require-pairable` returns FFOREST-REF-224 (exit 3).

### How do I register a forecast and its baselines?

Use `register` to write one local batch of Week-2 price forecasts. This
[sample batch](tools/bootchain/registration.json) compares a TTPT forecast
with a persistence baseline. Try it in a temporary directory from the repository root.

```bash
run_dir="$(mktemp -d)" &&
gold=tools/bootchain/goldens &&
python3 -I tools/bootchain/bootchain.py register --batch tools/bootchain/registration.json \
  --chain "$run_dir/forecasts.ndjson" --ids-csv "$gold/ids.csv" \
  --bd115-receipts "$gold/bd115_receipts.json" &&
python3 -I tools/bootchain/bootchain.py verify --chain "$run_dir/forecasts.ndjson" \
  --info-dir "$run_dir/info" --ids-csv "$gold/ids.csv" \
  --bd115-receipts "$gold/bd115_receipts.json" --require-pairable
```

The two lines match the first two lines of `golden.ndjson`. Both appear in
`deferred_seqs` because this command makes no push and issues no witness receipt.

For a new batch, use your own chain path, frozen `ids.csv` and the Week-1 content
array described above. Write ordinary JSON following the sample. The registrar
produces canonical P-8 bytes and the `info/` files beside the chain.

- Give each batch its own unsigned 64-bit number. Each question supplies a source,
  method edition, target window in Unix microseconds, horizon in days, registration
  rule, scoring rule and the content hashes actually read. The stream selects
  the series, resolver, lane and region from a single frozen row.
- Put all `Baseline` or `Reference` records first in each question. Each following
  candidate cites all of them. Use another question group if the inputs or
  comparator set differ. Supply the actual procedure digest for each record.
- The command covers raw regional price forecasts for the stated window under
  `FirstPublicationHashed`. Supply a Normal, LogNormal, Uniform, Bernoulli or Dirac
  law. Dirac requires an exact quantity and basis digest. An auction also needs
  `status_p` in the declared status order. Native import checks the basis in CAS
  and verifies the witness signature.

Keep the returned line digests. To detect an edit to an unwitnessed last line,
pass the previously saved head to `register --expected-head` when adding the
next batch. After a daily push, use its `receipt_digest`. Retrying an identical
batch with its original predecessor leaves the chain unchanged, even after a
receipt. Reusing the number with changed records fails. Each registration checks
the supplied inputs against the current capture array and earlier information
files against their own committed digests.

### How do I verify forecasts after a publisher revises an input?

Keep one private capture directory per chain. Pass `--batch-receipts` from the first
registration onward. Set `$today` to the Week-1 `--bootchain-inputs` export used to
prepare this batch, and `$captures` to a directory outside the witness repository.

```bash
python3 -I tools/bootchain/bootchain.py register --chain "$chain" --batch "$batch" \
  --ids-csv "$ids" --bd115-receipts "$today" --batch-receipts "$captures" &&
python3 -I tools/bootchain/bootchain.py verify --chain "$chain" \
  --info-dir "$(dirname "$chain")/info" --ids-csv "$ids" \
  --batch-receipts "$captures" --require-pairable
```

Batch 7 saves the sorted, deduplicated export in `$captures/7.json`. Register batch 8
with its own export. If a price changed overnight, each batch can now cite the version
it used. Combining the lists would let a withdrawn price pass the later check.
The verifier reports the batch numbers in `verified_capture_batches`. A missing file or
an input absent from its batch's list stops verification with FFOREST-REF-218.

For a retry, supply the original batch and its original export. The registrar refuses
to replace a different saved list. For an existing chain, copy each retained export
to its batch number before enabling the option. If those exports are lost, the chain
alone cannot reconstruct them. Keep the original publisher receipts with your records.

Pass the same `--batch-receipts "$captures"` before `--token-hook` on `daily-push`,
including recovery. It checks the whole local chain before contacting the witness.
Only the chain goes to Git. Its information digests commit to the cited inputs.
The full capture lists remain operator-supplied evidence and cannot prove when
the publisher made a file available.

### What if a forecast or receipt write runs out of space?

Keep the chain in a writable directory as a regular file with a single name.
Allow space for a second complete copy. The registrar locks the chain, writes
and syncs the new copy beside it, then replaces the path after rechecking the
previous bytes. Readers should reopen the path to see a new batch or receipt.
Symbolic links and hard links to the chain are refused.

If a write fails, restore space and verify the current head. Repeat the same
registration with its original inputs. A complete capture or information file
may already be there. If the witness accepted a push before the receipt write
failed, use the reported commit with [daily push recovery](#how-do-i-recover-a-daily-push-if-the-witness-reply-is-lost).
This protects against a partial write. Power-loss recovery depends on the filesystem.

### Did the forecast reach the witness in time?

Run `verify` with `--availability "$availability"` to compare each forecast's first covering
receipt with the outcome's earliest publication time. The [example availability file](tools/bootchain/goldens/availability.json)
uses forecast sequence numbers as keys and Unix microseconds as values inside each row.
For a strict registration, the committed window start still applies when publication time
is unknown. A receipt at the cutoff is already late.

Check the report even on exit 0. The verifier lists late registrations in `ineligible_225`,
forecasts awaiting a covering receipt in `deferred_seqs`, and covered availability-rule
forecasts with no supplied publication date in `missing_availability`. None of those lists
proves that a forecast is eligible for a gate.

### How do I recover a daily push if the witness reply is lost?

Use a dedicated Git repository for the chain. Start with an empty repository or
continue from the last received commit. Keep `info/` beside the chain or pass
`--info-dir`. The owner's `daily-push` checks the chain and those files, then sends
one commit containing only the chain. It refuses unrelated commits and multiple push
destinations. The witness ref must be readable at the push destination.

Pass the latest local line digest to `--expected-head`. Put `--token-hook` last.
The registrar calls the hook with the manifest digest, commit ID and ref name.
The hook must retrieve the original token for that commit and ref and return JSON
with `token_hex`, `at_lo_us` and `at_hi_us`. Both times must equal the token's receive
time. The Rust importer verifies the signature against the registered witness key.

If the hook fails, retry the same command while the chain is unchanged. If another
batch arrived, save its last line digest as `local_head` and use the full commit ID
from the refusal as `received_commit`. With the same repo, remote, ref and hook,
run the following recovery command.

```bash
python3 -I tools/bootchain/bootchain.py daily-push --repo "$chain_repo" \
  --chain-rel forecasts.ndjson --remote origin --refname refs/heads/bootchain \
  --expected-head "$local_head" --resume-commit "$received_commit" \
  --token-hook "$witness_hook"
```

Recovery makes no push. It checks that the received commit still heads the ref
and that its chain is an exact prefix of the local file. It appends one receipt
for that prefix only. If `deferred_seqs` lists later forecasts, run `daily-push`
again without `--resume-commit` and use the returned `receipt_digest` as the new
`--expected-head`. The registrar refuses a duplicate recovery or a concurrent edit.

To try the handoff without publisher access, run
`python3 -I -m unittest discover -s tools/week1 -k BootstrapInputsTests -v`. This captures three
fixture sources on loopback and checks the frozen chain and archive results.

### How do I recheck the archive when importing the forecast chain?

The [Rust importer](crates/fforest-ledger/examples/bootchain_import.rs) can register
forecasts in the public real-world ledger. Run the built executable on the prepared
data host with the intended writable store, imported snapshots, storage evidence,
resolver configuration and witness keys. Give it a directory containing the exact
witnessed chain as `chain.ndjson` and the corresponding `info/` files.

To recheck the retrospective evidence, use the same three inputs you supplied to
`archive-drill`. The receipts file here is the archive's Week-1 content array.

```bash
"$bootchain_import" "$chain_dir" --store "$store" --keys "$witness_keys" \
  --remote "$witness_remote" --archive-dir "$archive" --ids-csv "$ids" \
  --bd115-receipts "$archive_receipts"
```

The importer opens one CSV per frozen stream and checks every citation, including
rows dropped when balancing quarters. It checks that dates fall in the stated
quarter, values and optional scores are finite, and any supplied span is positive.
It checks each forecast's resolver, lane and
region against one row of `ids.csv`. A mismatched stream, market or citation stops
registration with FFOREST-REF-218. The `archive_streams` list identifies the streams
checked. Review `imported`, `already_present`, `deferred_seqs` and `ineligible`
separately. Omit all three archive flags to import without the retrospective check.
The importer does not recompute the drill statistics or authenticate the source files.

Run `python3 -I planning/tools/m0_inventory.py` from the repository root with Python 3.11 or later for a
read-only JSON inventory. It reports M0 commands by family and kind, lists locked names and highlights
prepare, admin and commit operations. See `known_ingest_effects` for output files and possible CAS writes.
The effects list is advisory. The inventory also shows the full M0 exit roster alongside registered runs and
historical exports. Dispatch placement describes the generated surface. Only the gate verification and
milestone review can establish qualification.

To inspect an existing store, use the following examples.

```bash
cargo run -p fforest-cli --bin fforest -- --help
cargo run -p fforest-cli --bin fforest -- ledger head --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger verify --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger cas verify FULL_DIGEST --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger cas get FULL_DIGEST --store /path/to/store --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- ledger cas get FULL_DIGEST --store /path/to/store --world shadow:tenant --offset 4096 --length 256 --json
cargo run -p fforest-cli --bin fforest -- claim refclass list --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- units cards --from Mass:scale.v1:Green --to Mass:scale.v1:OvenDry --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- substrate status --closure Main --world shadow:tenant --json
cargo run -p fforest-cli --bin fforest -- substrate scope status --world shadow:tenant --json
```

Use the actual stored world and full lowercase digest. `--cell 1` or a canonical name such as `CELL-EVID`
selects one ledger cell. Verification and CAS reads accept `--max-bytes`; the default is 64 MiB per CAS
root, and rendered CAS payloads are capped at 64 MiB. Sim and Replay selections recover their complete
metadata from committed headers. With `--length`, CAS get verifies the entire object and renders
up to the requested number of bytes beginning at `--offset` (default zero). For an object over
64 MiB, set `--max-bytes` to cover its full length even when reading a small range. Real reads require an explicit `--world real:<tenant>` flag.

M0 output is a canonical JSON payload or registered refusal followed by one newline. CAS get returns verified
payload bytes encoded as hexadecimal. An absent requested root is a stale reference (217/exit 6); a missing
retained child is integrity damage (218/exit 8). Resource limits exit 4 without mislabeling data as corrupted.
The [CLI contract](crates/fforest-cli/CONTRACT.md) describes these boundaries and the remaining command surface.

After changing registered adapters, regenerate and check the derived surface:

```bash
cargo run -p xtask -- gen verbs
cargo run -p xtask -- check-generated
```

## Milestones

The months below are plan targets. M0 remains open. The [exit roster](planning/beads/gate_beads.tsv)
includes gates whose runs have yet to be registered.

| Milestone | Month | Closes when |
|---|---|---|
| M0 Foundations | 0–3 | the ledger, CAS, guards, refusal catalogue, gate register and agent surface exist |
| M1 The wedge closes its loop | 6 | Sabine Pine runs end to end with registered forecasts and paired confirmation |
| M2 FS-1 at scale | 12 | full FS-1, bounded authority and the first evaluation campaign |
| M3 FS-2 | 18 | the spatial lane (steep ground, riparian rules) and carbon |
| M4 FS-3 | 24 | the company tier and the [franken_accounting](https://github.com/Dicklesworthstone/franken_accounting) bridge |

Each milestone closes only on recorded gate evidence (§36, §40.1). A claim ceiling (§40.7) caps what each milestone
may claim, so nothing is announced ahead of the evidence that would support it.

### Does a simulated harvest reach the company books?

No. Today, Forestry calculates cash locally. [Stand pricing](crates/fforest-market/src/value/stand_cash.rs)
looks up the USD version 0 scale and keeps the money basis (price level, tax and financing) with each amount.
Before the first valuation it [checks the digests, rounding laws and currency scales](crates/fforest-core/src/money/fa_laws.rs) against
[three tables copied from FrankenAccounting](crates/fforest-core/tests/golden/money/fa_tables.sha256) at
`b91345bc`. The [dependency check](crates/xtask/src/runtime_ids.rs) rejects FA packages in both workspaces.
The [settlement comparison](#would-different-crew-bills-and-timber-receipts-change-the-plan)
accepts simulated expenses and receipts in FA's amount format. The
[scratch comparison](#follow-the-deliveries-into-a-disposable-accounting-book)
also runs the native CLI with synthetic sales and a disposable journal.
It never opens an existing company book.

The [plan](COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md) separates two steps.

- **M1, §34.2** tests a specific `fa` executable on a scratch book. It checks replay, historical balances and
  bundle integrity. Retrieving the source alone cannot qualify that executable.
- **M4, §25** gives FrankenAccounting sole authority over booked balances. Forestry keeps load detail, quantities
  and estimates. For a real harvest it prepares monthly summaries with workpapers, independent evidence and
  human review. The bridge sends approved requests through `fa --json`. If a reply is lost, it reconciles the
  original key before retrying. Pending requests stay in a signed outbox and simulations stay unbooked.

## What is in the repository

| Path | Contents |
|---|---|
| [`crates/`](crates) | The main workspace's crates: `fforest-core` and the other `fforest-*` crates, and `xtask` (the CI checks) |
| [`ingest/`](ingest) | The sealed ingest workspace; its crates sit in `ingest/crates/` |
| [`registries/`](registries) | The TOML registries the code and the checks read: units, identifiers, refusals, gates, layers, crossings, lifts, verbs, allowlists, schedule |
| [`e2e/`](e2e), [`tests/planted/`](tests/planted) | End-to-end scripts with NDJSON logs, and the planted-negative fixtures each check must refuse |
| [`COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md) | The assembled plan: 42 sections and Appendices A–I (data catalogue, licensing, glossary, registries, refusal catalogue) |
| [`planning/plan_parts/`](planning/plan_parts) | The plan's source parts, one per owner. Edit these, then reassemble the root plan |
| [`.beads/issues.jsonl`](.beads/issues.jsonl) | The br export of implementation beads and work-package epics, with acceptance criteria and dependency edges |
| [`planning/beads/`](planning/beads) | Bead tables, interface and gate maps, the B3 decision register (`B3_DECISIONS.md`) and the owner queue (`B3_OWNER_QUEUE.md`) |
| [`MOR_CASE.md`](MOR_CASE.md), [`MOR_CLAIMS.jsonl`](MOR_CLAIMS.jsonl) | The neutral evidence base (322 rows) and the 104 independently audited claims |
| [`MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`](MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md) | The modes-of-reasoning decision report (run in [`.mor/`](.mor)) |
| [`planning/brenner/`](planning/brenner) | The Brenner-style design investigation: seven passes, cross-examinations, adjudication, distillations and the hypothesis ledger |
| [`planning/reviews/`](planning/reviews), [`planning/snapshots/`](planning/snapshots) | Review rounds R1–R9, validation probes and steady-state measurements, and the plan as frozen after each round |
| [`planning/research/`](planning/research) | Studies of the sibling projects (franken_mining, frankensim, franken_accounting) |
| [`planning/tools/`](planning/tools), [`planning/repro/`](planning/repro) | The Python checks that hold the plan and beads consistent, and the reproduction scripts behind the plan's derived numbers |
| [`planning/STATE.md`](planning/STATE.md) | The operator log of the whole planning effort |
| [`CHANGELOG.md`](CHANGELOG.md) | The history of the plan and the beads, by phase |

## Working with the plan and beads

The beads are the implementation handoff. Each one states its background, scope, interfaces, tests, refusal codes
and acceptance criteria, so an implementing agent does not need to open the plan.

```bash
br ready --json                 # beads with no open blockers
br show ff-bd-007-<suffix> --json
bv --robot-triage               # graph-aware triage (never run bare `bv`; it opens a TUI)
bv --robot-plan                 # parallel execution tracks
br dep cycles --json            # must stay empty
```

The plan and beads are checked by Python tools that need only the standard library:

```bash
python3 -I planning/tools/assemble_plan.py           # rebuild the root plan from planning/plan_parts
python3 -I planning/tools/verify_all.py --out-dir "$BUILD_SSD/tmp/ff_verify"
python3 -I planning/tools/br_check.py --workspace . --phase B3 --out "$BUILD_SSD/tmp/ff_check.md"
```

`BUILD_SSD` names a scratch volume for large outputs. When it is unset, the tools that need scratch fall back to
`.scratch/` in the repository, which is ignored by git.

## How the plan was made

- **Evidence first.** `MOR_CASE.md` recorded 322 neutral evidence rows, drawn from the sibling repositories at the
  commits read and from public sources, before any thesis was written.
- **Design investigation.** Seven Brenner-style passes proposed and attacked hypotheses about the design space (B1–B7,
  cross-examinations X1–X7). The lead adjudicated, and 44 hypotheses were closed.
- **Modes of reasoning.** Bounded reasoning passes were run on pivotal questions. Each claim was audited
  independently: 104 claims, of which 55 were verified, 46 partly supported, 2 kept as hypotheses and 1 rejected.
- **Idea wizard.** 30 candidate improvements were cut to 5, then extended to 15.
- **Nine review rounds (R1–R9).** Each round had per-part integration, a fresh-eyes validation probe and a
  steady-state churn measurement, and ended in a frozen snapshot.
- **Bead conversion (B0–B3).** The plan was imported into br with exact fidelity. Each work package was then
  elaborated in its own lane, and every gap was filed as a decision request rather than answered by invention. The
  lead ruled on 1,414 requests in `planning/beads/B3_DECISIONS.md`, and the rulings were written back into both the
  plan and the beads.

Owner-only decisions, such as money, legal terms, partner data and owner values, are not guessed. They wait in
[`planning/beads/B3_OWNER_QUEUE.md`](planning/beads/B3_OWNER_QUEUE.md), each with a recommendation and a fail-closed
default.

## Public data

The plan calls for free US and Canadian government data. Appendices E and F catalogue the sources and
licence tiers. A source listed here still needs approved terms, capture and admission before use.

- **US (active M0–M4 ingest beads):** FIADB and EVALIDator, TreeMap 2023, BIGMAP, LANDFIRE, MTBS, LCMS, 3DEP lidar, SSURGO, NHDPlus HR, Daymet, and PRISM.
- **Markets and filings (active M0–M4 ingest beads):** Texas A&M timber price reports, Louisiana LDAF quarterly reports, WA DNR trust sales, Census and BLS series, USITC trade data, and SEC EDGAR / SEDAR+ filings.
- **Canada (active M0–M4 ingest beads):** SCANFI, CanLaD, CWFIS fire data, and from BC the VRI, RESULTS, BEC/SIBEC, along with TIPSY, VDYP and TASS.
- **Later hazard inputs.** The MVC-1 corpus in §33.8 includes NOAA Storm Events, HURDAT2 and the US Drought Monitor. BD-380 requires the first two for the M2 event set. The drought series is a separate covariate. All still need source and terms checks before use.
- **Other Appendix E references** include PAD-US, gridMET, Canada's National Forest Inventory, BC Harvest Billing System, Ontario FRI, Quebec SIEF and CBM-CFS3. Check the planned use and admission of each source separately.

Paid series appear only as optional, licence-gated inputs. No result depends on them.

### Inspect the offline field atlas

With the data drive mounted, open `/Volumes/USBNVME16TB/franken_forestry/index.html`.
On a copy, open `index.html` at its root. **Guide & data** leads to the methods,
downloadable tables, checksums and the exact source archive for that edition.
The large imagery, lidar and satellite files stay on the drive.

Use **National map** to rank reporting areas across 40 states. Open
**US coverage** and select **Both tests** to see where the seven grids,
a lidar footprint and a road route coincide with four inventory estimates
at or below 20% relative sampling error. [Twelve areas meet both tests](docs/timberland/README.md#where-do-the-national-data-meet-both-tests).
The layers can cover different ground within an area. The
[national checks](docs/delivery/artifacts/1b5186e622818227c3efa5d1102aadfe03c29ab337896f211bd0ef1b73771d59) trace the numbers back to
the 12 FIA reports and 13 spatial summaries.

The detailed observations cover 88,512 distinct mapped acres in two states.
Use **Find activity** on narrow screens or the search box on the left to
look up these examples.

- Select `4524870010602` and follow a point through 41 satellite years and
  eight flights. The last photo predates the reported completion date.
- Open `4452055010602` to compare changes inside the polygon and nearby.
  The image index fell in both places and fell more outside. Of 1,132
  supported activities, 249 have opposite signs for the interior change
  and the difference from nearby ground.
- Select `4872222010602` to compare the same cross-section in two surveys.
  Only 42 of the 1,357 activities intersect two work units.

The atlas is an observational study. Its map keys come from public activity
polygons. They do not identify ownership, individual FIA plots, harvestable
volume or the cause of a change. The [landbase compiler](ingest/crates/fforest-ingest/src/compile/lbsrc.rs)
keeps lidar, canopy height models and 1 m elevation inputs out of MVC-0.
These observations cannot calibrate a stand or certify a simulation decision.

The [publication receipt](docs/delivery/artifacts/c7dbff9bb6b5ccf4888cca9db90086e79ee01496a9ce598fc0ceddb971088d3d) covers the
four root files, the full Chrome run and independent Firefox and WebKit
checks of the displayed tables. To [verify a copy](docs/timberland/README.md#checking-a-copy-of-the-atlas)
from this checkout with Python 3.11 or later, run

```bash
python3 -BI ingest/atlas_verify_catalog.py /Volumes/USBNVME16TB/franken_forestry \
  --sha256 a5628e7887039018ad976ff8bbfd147dd284eaf372d52956ba47cd09fc8cdf95
```

### Check a detached export

Run `fforest data license-check --json --corpus /absolute/corpus.json --export-path /absolute/export`
with `FFOREST_INGEST_BIN` pointing to the matching `fforest-ingest` executable.
Use a stored corpus manifest and a file or directory that stays unchanged during the check.
Keep the staging and store directories outside the export.

On success, read `staged` in the result. Under `FFOREST_DATA_ROOT` the receipt is
`staging/FMT-DATASRC-1/<digest>/payload.json`. Its `member_digests` list pairs
each relative path with its SHA-256. Nested files and the root `NOTICE.txt` and
`attribution.json` now count toward the receipt, so rechecking a directory
containing them will change its recorded membership. Only the root pair serves
as notice evidence. A single file keeps its basename. Use regular files with UTF-8
names. Links, special files and custody directories fail the check.

The detached check recognizes an exact copy of a restricted T3 source from its
manifest digest. Checking excerpts against source text still requires the mirror
workflow. A successful receipt alone gives no permission to distribute a source.

Run `rch exec --job -- bash e2e/data_oracle_licence.sh --fixture` to exercise
the validator and both executables on synthetic data. Omit `--fixture` to check
the delivery records. Missing `docs/delivery/OPEN-GROW-13.md` or
`docs/delivery/oracle-sbom.toml` leaves the corresponding steps blocked and
returns exit 8. The two runs write separate JSON lines logs under `e2e/logs`
or `E2E_LOG_DIR`. Neither runs FVS.

## Related projects

- [franken_mining](https://github.com/Dicklesworthstone/franken_mining): the evidence-native mining system of record.
  Its lessons are recorded as rules in §6.
- [franken_accounting](https://github.com/Dicklesworthstone/franken_accounting) supplies the money rule tables
  and is the [planned company ledger](#does-a-simulated-harvest-reach-the-company-books).
- [frankensim](https://github.com/Dicklesworthstone/frankensim): the simulation substrate, and the subject of an
  expansion program (§32).
- [asupersync](https://github.com/Dicklesworthstone/asupersync): the async runtime. All work runs under its one
  `Cx` (§30).

## License

MIT with the OpenAI/Anthropic rider. See [LICENSE](LICENSE).
