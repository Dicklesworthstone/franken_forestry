# Run a management policy through a harvest

A policy decides, the forest grows, trucks deliver and mills pay. Run the commands from the repository root.

- [Execute supplied management policies](#execute-supplied-management-policies)
- [Compare harvesting with holding](#compare-harvesting-with-holding)
- [What if the buyer pays later?](#what-if-the-buyer-pays-later)
- [Can the trucks deliver the whole cut?](#can-the-trucks-deliver-the-whole-cut)
- [How much of the cut will the mill buy?](#how-much-of-the-cut-will-the-mill-buy)
- [Can the owner cover the bills before the mill pays?](#can-the-owner-cover-the-bills-before-the-mill-pays)
- [Can the owner afford to lose a buyer?](#can-the-owner-afford-to-lose-a-buyer)
- [Compare mills on a sealed road network](#compare-mills-on-a-sealed-road-network)
- [Which mill should I choose if payment dates matter?](#which-mill-should-i-choose-if-payment-dates-matter)
- [How much must the buyer pay before the whole cut can ship?](#how-much-must-the-buyer-pay-before-the-whole-cut-can-ship)
- [When would a second cut fit the same buyer limits?](#when-would-a-second-cut-fit-the-same-buyer-limits)
- [Can an omitted haul bill make the next job look affordable?](#can-an-omitted-haul-bill-make-the-next-job-look-affordable)
- [Who keeps the freight saving?](#who-keeps-the-freight-saving)
- [What if the trucks come back?](#what-if-the-trucks-come-back)
- [What if stored pine loses value?](#what-if-stored-pine-loses-value)
- [Can the sale itself change the price?](#can-the-sale-itself-change-the-price)
- [What bid covers both price pressure and late payment?](#what-bid-covers-both-price-pressure-and-late-payment)
- [How the ending forest enters the comparison](#how-the-ending-forest-enters-the-comparison)

## Execute supplied management policies

The [policy interpreter](../../crates/fforest-gym/CONTRACT.md) checks bounded, typed decision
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

The [supplied annual environment](../../crates/fforest-gym/src/env/mod.rs) now executes that policy against a live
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

The [bounded comparison kernel](../../crates/fforest-gym/src/score/CONTRACT.md) evaluates fixed-size raw paired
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

The [episode operating-cash adapter](../../crates/fforest-gym/src/score/episode/CONTRACT.md) now connects the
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

## Compare harvesting with holding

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

## What if the buyer pays later?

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

## Can the trucks deliver the whole cut?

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

## How much of the cut will the mill buy?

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

## Can the owner cover the bills before the mill pays?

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

The [property cash calculator](../../crates/fforest-market/src/value/stand_cash/pooled.rs)
charges bills before receipts on the same date. Compare `required_cents`
with `required_if_netted_cents` to see how much same-day netting would
hide. Read `funding.hold` for the cost of keeping the forest. The ending
forest and unpaid invoices contribute no spendable cash.

Each assignment keeps its original bids, ranking and invoice IDs.
`funded_choice` is null if the winner lacks cash or the comparison is
unresolved. This check evaluates the selected plans. It does not search
for a cheaper assignment. Conditional plans still require the indicated
buyer collections. Those earlier payments affect credit only.

## Can the owner afford to lose a buyer?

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

## Compare mills on a sealed road network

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

Use the expected landbase root and [original road declarations](kernels.md#price-a-route-from-a-sealed-landbase).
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

### Check when the mill invoices turn into cash

Save the JSON from a `--mills` run. For example, the first 1,000 tonnes below
earn $3,500 on day one. The remaining 2,200 earn $6,600 on day 61.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --mills 43 10 0 2 A:370:10:1000:1 B:400:50:3200:61 > sale.json
rch exec --job -- python3 -I e2e/mill_cash_fa.py sale.json
```

The [sale check](../../e2e/mill_cash_fa.py) builds the pinned FrankenAccounting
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

For reports with `--debtors`, the [buyer check](../../e2e/buyer_balances.py) also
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

### Follow the deliveries into a disposable accounting book

Run the [scratch comparison](../../e2e/fa_scratch.py) to check what persists
across separate invocations of `fa`. The first command uses the fixed
[sale fixture](../../tests/fa_probe/sale.json). The second takes a newly generated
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
The [independent calendar](../../e2e/mill_cash_fa.py) and the journal must agree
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

### Can I journal the sale I already saved?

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

## Which mill should I choose if payment dates matter?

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

## How much must the buyer pay before the whole cut can ship?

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

## When would a second cut fit the same buyer limits?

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

### What if a mill was closed on the first cut?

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

### When buyer credit returns before owner cash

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

### Which payment would let the second cut go ahead?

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

### How much would make a funded harvest beat holding?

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

### Would waiting remove the need for early payment?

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

### What if a mill closes after collection?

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

### Which payment should I rehearse before the deadline?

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

### Verify the conditional payment in a disposable journal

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

### How much will still arrive on the original payment date?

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

## Can an omitted haul bill make the next job look affordable?

Use the two-load Sim example to check a carrier's work against actual
custody exits. The [carrier schedule](../../crates/fforest-cli/examples/episode_value/haul.json)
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

## Who keeps the freight saving?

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

## What if the trucks come back?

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

## What if stored pine loses value?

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

## Can the sale itself change the price?

The same cut delivers 3,200 green tonnes of sawlogs. Suppose the local market handles
25,600 tonnes over the sale period. Harvesting adds one eighth of that volume compared
with holding. Start at $3 per tonne, discount at 10% and pay both invoices on day 61.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- \
  --impact 300 25600 1000 61 61
```

The [market response model](../../crates/fforest-market/src/market/response.rs) reduces the price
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

## What bid covers both price pressure and late payment?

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

## How the ending forest enters the comparison

The [frozen continuation evaluator](../../crates/fforest-gym/src/score/continuation/CONTRACT.md)
now checks exact grid corners and every axis edge, binds the supplied true-value error premise,
and returns conservative cell bounds widened by that error. Missing review, unsupported stock,
Monte Carlo corners or coupled states require fallback and produce no invented value.
Its typed `FMT-CAPPROG-1` codec rechecks restored tables and rejects changed certification or proofs.

The [terminal episode evaluator](../../crates/fforest-gym/src/score/terminal/CONTRACT.md) derives table
coordinates from the actual ending forest, including management age and stock. The frozen table must
cover the actual live species. It combines cash, horizon continuation and future planting costs at
their real dates before rounding the total once. Multiple open duties fulfilled by one planting action
share one provision at their earliest deadline; an already paid planting action is not charged again.
Open legal duties remain outstanding independently of monetary provisions. Unvalued timber,
deliveries or receivables prevent a total owner-value bound. The synthetic hold regression has $2,592
terminal continuation and $700 carry, yielding $1,892 at zero discount; this is a supplied model,
not calibrated forestry. Inherited-state reference execution and valuation are described below;
working-asset appraisal and sealed scoring remain pending.

[Computed harvest requirements](../../crates/fforest-gym/src/env/requirements/CONTRACT.md) now guard
whole annual action batches: adjacent clearcuts, annual clearcut count, exact residual basal-area
retention and enforceable reforestation deadlines. They use the actual physical harvest preview,
including packed residual stock, and preserve independent cash and authority refusals. A private
guarded receipt links each assessment to its committed step; the audit checks the complete history
against the current forest. Missing topology/history/rules and still-pending planting remain
Indeterminate. These explicitly supplied rules do not interpret law or grant external authority.
`evaluate_guarded_episode_value` joins that audit to the exact same monetary episode and shares one
work budget across both. Its `compliant_total()` stays unavailable while a hard duty is unresolved,
even if a future planting provision has already been included in the monetary accounting.

The [annual commercial account](../../crates/fforest-gym/src/env/commerce/CONTRACT.md) now executes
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

The [reference continuation executor](../../crates/fforest-gym/src/env/continuation/CONTRACT.md)
forks an externally truncated episode into a separately traced reference run. Its policy,
later horizon and additional commercial terms are frozen before the original first decision.
The child inherits the actual forest, management, clock, final observation, cash, reservations,
payment history and planting duties. Future quotes extend the original account without replacing
its cash or commitments. `ContinuationRequirements` derives the child's harvest history from the
complete guarded source trace, so green-up, retention and annual limits survive the handoff.
The original episode remains ended and unchanged; the child advances through the same annual kernels.

The [continued episode evaluator](../../crates/fforest-gym/src/score/terminal/continued/CONTRACT.md)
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

The [paired episode evaluator](../../crates/fforest-gym/src/score/terminal/paired/CONTRACT.md) now
compares two actual policy histories under one frozen valuation and common opening conditions,
including identical canonical opening observations.
It joins original dated cash, once-only liabilities and terminal bounds before discount rounding.
Common terminal uncertainty cancels only when the full physical handoff, management setup, duties
and commercial state agree; equal table coordinates or equal displayed values are insufficient.
Different handoffs retain both arms' uncertainty: a $5 estimated gain with $4 uncertainty in each
arm yields [-$3,$13]. The guarded path exposes `compliant_contrast()` only when both complete
histories satisfy the same supplied requirements. Missing value coverage in either arm withholds
the contrast. These supplied-model comparisons do not qualify a policy for sealed promotion.

The [paired continuation evaluator](../../crates/fforest-gym/src/score/terminal/continued_pair/CONTRACT.md)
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

The [core contract](../../crates/fforest-core/CONTRACT.md) records the implemented scope and remaining integration work.
These APIs support the remaining claim and domain implementations; they do not yet close M0.
