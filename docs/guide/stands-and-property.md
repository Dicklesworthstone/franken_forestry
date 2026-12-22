# Project stands and plan harvests across a property

These examples use the Rust workspace and synthetic stands. Run the commands from the repository root.

- [Project a stand and replay a thinning](#project-a-stand-and-replay-a-thinning)
- [How much timber is on the mapped stands?](#how-much-timber-is-on-the-mapped-stands)
- [What is the standing timber worth at my prices?](#what-is-the-standing-timber-worth-at-my-prices)
- [How does thinning compare with holding across the property?](#how-does-thinning-compare-with-holding-across-the-property)
- [Which stands fit a shared harvest limit?](#which-stands-fit-a-shared-harvest-limit)
- [Can two stands be cut in the same year?](#can-two-stands-be-cut-in-the-same-year)
- [Can the property pay for that harvest?](#can-the-property-pay-for-that-harvest)
- [How much opening cash changes the plan?](#how-much-opening-cash-changes-the-plan)
- [How much additional harvest capacity is worth paying for?](#how-much-additional-harvest-capacity-is-worth-paying-for)
- [How much can I pay upfront for extra capacity?](#how-much-can-i-pay-upfront-for-extra-capacity)
- [Which capacity offer should I take?](#which-capacity-offer-should-i-take)
- [What price makes cutting sawlogs worthwhile?](#what-price-makes-cutting-sawlogs-worthwhile)
- [What quote reaches a specific property value?](#what-quote-reaches-a-specific-property-value)
- [What if I already paid for capacity?](#what-if-i-already-paid-for-capacity)
- [What should I book before I know the crew rate?](#what-should-i-book-before-i-know-the-crew-rate)

## Project a stand and replay a thinning

Create a [synthetic store](../../crates/fforest-cli/examples/forest_stand/main.rs) in a new directory.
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

The [shared fixture](../../crates/fforest-cli/examples/forest_stand/fixture.rs) gives the exact input fields.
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

## How much timber is on the mapped stands?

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

## What is the standing timber worth at my prices?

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

## How does thinning compare with holding across the property?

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

## Which stands fit a shared harvest limit?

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

## Can two stands be cut in the same year?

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

## Can the property pay for that harvest?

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

## How much opening cash changes the plan?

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

## How much additional harvest capacity is worth paying for?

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

## How much can I pay upfront for extra capacity?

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

## Which capacity offer should I take?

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
[$90 crew sample](cruise-and-timing.md#could-the-crew-bill-have-changed-the-funded-choice), the remaining $20 falls short of the $21.02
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

## What price makes cutting sawlogs worthwhile?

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

## What quote reaches a specific property value?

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
With the [$90 crew sample](cruise-and-timing.md#could-the-crew-bill-have-changed-the-funded-choice),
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

## What if I already paid for capacity?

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

## What should I book before I know the crew rate?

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
