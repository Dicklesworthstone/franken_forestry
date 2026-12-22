# Turn a cruise into a harvest decision

Start from measured cruise points, carry the uncertainty through both choices and see what would change the
answer. Run the commands from the repository root.

- [Open a Sim stand from a measured cruise](#open-a-sim-stand-from-a-measured-cruise)
- [How much sawlog volume does the cruise support?](#how-much-sawlog-volume-does-the-cruise-support)
- [Project the conditional inventory through a regime](#project-the-conditional-inventory-through-a-regime)
- [What is the standing timber worth under those assumptions?](#what-is-the-standing-timber-worth-under-those-assumptions)
- [How often does harvesting beat holding?](#how-often-does-harvesting-beat-holding)
- [What is a volume check worth before harvest?](#what-is-a-volume-check-worth-before-harvest)
- [When should I buy a second volume check?](#when-should-i-buy-a-second-volume-check)
- [Will I have enough cash left after checking the stand?](#will-i-have-enough-cash-left-after-checking-the-stand)
- [Would revised carry costs change which check I buy?](#would-revised-carry-costs-change-which-check-i-buy)
- [I paid for the screen. What should I do with the result?](#i-paid-for-the-screen-what-should-i-do-with-the-result)
- [What sawlog offer would change the decision?](#what-sawlog-offer-would-change-the-decision)
- [Follow the stand through two final harvests](#follow-the-stand-through-two-final-harvests)
- [What if the earlier harvest earns cash sooner?](#what-if-the-earlier-harvest-earns-cash-sooner)
- [What is the remaining stand worth?](#what-is-the-remaining-stand-worth)
- [Can I pay the thinning crew before the buyer pays me?](#can-i-pay-the-thinning-crew-before-the-buyer-pays-me)
- [Which settlements could the operator see at decision time?](#which-settlements-could-the-operator-see-at-decision-time)
- [Why did cash differ from the forecast?](#why-did-cash-differ-from-the-forecast)
- [Would different crew bills and timber receipts change the plan?](#would-different-crew-bills-and-timber-receipts-change-the-plan)
- [What is it worth to change the harvest schedule?](#what-is-it-worth-to-change-the-harvest-schedule)
- [Did the new rates force a change?](#did-the-new-rates-force-a-change)
- [Could the crew bill have changed the funded choice?](#could-the-crew-bill-have-changed-the-funded-choice)

## Open a Sim stand from a measured cruise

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

To repeat the [process tests](../../crates/fforest-cli/tests/forest_verbs.rs), run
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

## How much sawlog volume does the cruise support?

A tree measured at 12 inches sits on the example's sawlog boundary.
Each simulated draw starts with four possible lists at 11.875 inches and
four at 12 inches. A 12-inch observation favors the sawlog lists, but
the assumed diameter error of 0.15 inch leaves weight on both groups.
The 64 draws also vary tree height and stocking.

To run this calculation in a disposable store on a ledger-compatible Linux
worker, use the [process tests](../../crates/fforest-cli/tests/support/cruise.rs).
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

The [stand input](../../crates/fforest-cli/examples/forest_stand/posterior.rs)
in `forest/stands/S1.json` supplies the prior lists, draw IDs, seed and
assumed measurement model. Select one active `record` or a nonempty
`records` array in journal order. Each update starts with the preceding
lists and weights. Use the original cut for historical replay and the
replacement record at a corrected cut. Repeating a measurement under
another record ID is refused.

## Project the conditional inventory through a regime

`forest growth project` also accepts the posterior stand document. Add a
`projection` object containing the supplied-opening fields `meta`, `calendar`,
`class_key`, `climate_class`, `member`, `supports_counterfactual_covariates`,
`rates`, `validity` and `survival`. The [process fixture](../../crates/fforest-cli/tests/support/posterior_project.rs)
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

## What is the standing timber worth under those assumptions?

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

## How often does harvesting beat holding?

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

## What is a volume check worth before harvest?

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

## When should I buy a second volume check?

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

## Will I have enough cash left after checking the stand?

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

## Would revised carry costs change which check I buy?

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

The [native money test](../../e2e/stand_cash_fa.py) checks the carry rate and
cash requirements with FrankenAccounting's pinned `fa-money`. Run it
with `rch exec --job -- python3 -I e2e/stand_cash_fa.py --case funded_survey`.

## I paid for the screen. What should I do with the result?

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

## What sawlog offer would change the decision?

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

## Follow the stand through two final harvests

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

## What if the earlier harvest earns cash sooner?

Use the cubic `./sim-rotations` store above. This command reads both saved columns and writes
one JSON result to stdout. It does not rerun growth or change the store.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example forest_stand -- \
  --value ./sim-rotations crates/fforest-cli/examples/forest_stand/terms.json > stand-value.json
jq '.a.total_pv_cents_per_acre, .b.total_pv_cents_per_acre, .a_minus_b_pv_cents_per_acre' stand-value.json
jq '.a.payments[] | select(.item != "Carry")' stand-value.json
```

The [sample terms](../../crates/fforest-cli/examples/forest_stand/terms.json) assume stumpage of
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

## What is the remaining stand worth?

In the [two-year comparison](stands-and-property.md#project-a-stand-and-replay-a-thinning), thinning pays
immediately but leaves less timber standing. To include that difference, use
[stock_terms.json](../../crates/fforest-cli/examples/forest_stand/stock_terms.json) with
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

## Can I pay the thinning crew before the buyer pays me?

Reuse the two-year [thinning example](stands-and-property.md#project-a-stand-and-replay-a-thinning).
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

The [cross-project test](../../e2e/stand_cash_fa.py) independently reprices the
saved example with FrankenAccounting's native `fa-money`. It fetches the
pinned source, compares the three tables, builds in a temporary directory
and checks both sides of each reserve threshold. It also generates the
amount strings for the next example and checks the rates and revised
cash balances. It never opens a book.

```bash
rch exec --job -- python3 -I e2e/stand_cash_fa.py
```

## Which settlements could the operator see at decision time?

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

## Why did cash differ from the forecast?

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
`cost_variance` case in [the Sim driver](../../e2e/stand_cash_fa.py) constructs
all three inputs and replays a month-end delay before and after correction.

## Would different crew bills and timber receipts change the plan?

Run this on the same two-year thinning example with $60/ac available.
The [sample settlements](../../crates/fforest-cli/examples/forest_stand/settlements.json)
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

## What is it worth to change the harvest schedule?

Reuse the [two-stand property](stands-and-property.md#how-does-thinning-compare-with-holding-across-the-property)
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

## Did the new rates force a change?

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

## Could the crew bill have changed the funded choice?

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
