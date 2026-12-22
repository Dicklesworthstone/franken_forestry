# Compare bids, buy tracts and finance a cut

For anyone selling timber or buying the standing cut. Every example runs offline with Python 3.9 or later.
To enter your own sale, run `python3 tools/timber_sale --new my-sale` from the repository root.

- [Which timber bid leaves the most cash?](#which-timber-bid-leaves-the-most-cash)
- [Does it pay to finance the cut?](#does-it-pay-to-finance-the-cut)
- [How much can a buyer pay for the standing cut?](#how-much-can-a-buyer-pay-for-the-standing-cut)
- [Which tracts can I buy together?](#which-tracts-can-i-buy-together)
- [Should I send pulpwood to a different mill?](#should-i-send-pulpwood-to-a-different-mill)
- [What if a mill closes after I buy the timber?](#what-if-a-mill-closes-after-i-buy-the-timber)
- [Can a pay-as-cut offer work for both sides?](#can-a-pay-as-cut-offer-work-for-both-sides)
- [When should I walk away from an asking price?](#when-should-i-walk-away-from-an-asking-price)
- [What is extra mill capacity worth?](#what-is-extra-mill-capacity-worth)

## Which timber bid leaves the most cash?

Start with the [editable example](../../tools/timber_sale/example). Run from the repo root with Python 3.9+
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

- [volumes.csv](../../tools/timber_sale/example/volumes.csv) has one row per product in each possible
  volume case, with up to three decimal places. Supply explicit zeros. Repeat the probability
  and observable signal on each row of the case. Case percentages must add to 100 counting
  each case once. Use the same signal throughout if a check tells you nothing. Keep products
  together in plausible cases. Separate product percentiles can describe an impossible cut.
- [bids.csv](../../tools/timber_sale/example/bids.csv) specifies one bid per row. Only `lump` takes
  a fixed gross price. Fixed costs are paid once upfront. Commission is a percent of gross
  deducted at payment. Use USD and percentages to two decimal places, without symbols.
- [rates.csv](../../tools/timber_sale/example/rates.csv) gives each product's price, logging and haul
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


## Does it pay to finance the cut?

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

- [credit.csv](../../tools/timber_sale/example/credit.csv) gives each line's principal limit, annual
  percentage, upfront fee and last repayment day. `Cash` is reserved for the no-credit option.
  A header alone permits only cash. The fee comes from available cash before the bill is funded.
- [payments.csv](../../tools/timber_sale/example/payments.csv) gives the share collected by day for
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


## How much can a buyer pay for the standing cut?

Suppose you buy standing timber for a lump sum and deliver the wood to Ridge.
The seller asks $110,000. You have $125,000 available, need at least $10,000
in expected profit and can absorb at most $25,000 of loss in any supplied case.

```bash
python3 -BI tools/timber_sale tools/timber_sale/example --cash 125000 --buy Ridge \
  --ask 110000 --min-profit 10000 --max-loss 25000
```

The [example](../../tools/timber_sale/example) gives a ceiling of **$99,457.99** with the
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


## Which tracts can I buy together?

Longleaf earns the most as a single purchase. It also occupies 65 of the available
80 crew days. Passing on Longleaf leaves time to buy both Creek and Hill, raising
expected profit by **$31,669.20** in this [example](../../tools/timber_sale/portfolio_example).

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

* [tracts.csv](../../tools/timber_sale/portfolio_example/tracts.csv) names the portfolio
  in `sale` and gives each tract's folder name, asking price and whole crew days.
  Use one row per distinct cut. The cuts must be available together and must not overlap.
* Each [tract folder](../../tools/timber_sale/portfolio_example/Creek) contains the existing
  `volumes.csv`, `bids.csv`, `rates.csv` and `payments.csv`. Its sale ID must equal
  the folder name. Use delivered bids for potential outlets. Fixed costs apply once
  per selected tract. All folders must use the same joint case names and probabilities.
  A case is one possible world across the whole property. Enter the volume each tract
  would actually have in that world. No independence assumption is made.
* [mill_limits.csv](../../tools/timber_sale/portfolio_example/mill_limits.csv) sets one
  capacity for each mill and grade in its declared unit. Keep the same mill ID across
  tracts sharing a quota. The combined volume must fit in every joint case.
* [credit.csv](../../tools/timber_sale/portfolio_example/credit.csv) at the top level is the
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


## Should I send pulpwood to a different mill?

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
[specialty.csv](../../tools/timber_sale/portfolio_example/specialty.csv). Use a new
mill ID and one row per eligible tract, mill and product. Repeat the same
unit and shared capacity for the same mill and product. Repeat its setup,
commission and single payment day within each tract. Keep full-tract offers
in the original sheets. Omit the specialty file to sort among existing mills.
The ordinary command ignores this file.

Add `--quotes` for seller ceilings or `--reserve-quota` for a capacity comparison.
Use `--json` to see each contract's costs, commission and receipt dates. This
estimates the value of sorting before purchase. Check physical access and
truck availability separately.


### How much can I pay the sorting contractor?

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


## What if a mill closes after I buy the timber?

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


## Can a pay-as-cut offer work for both sides?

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

Edit [stumpage.csv](../../tools/timber_sale/portfolio_example/stumpage.csv) to add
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


### How much can I guarantee the landowner?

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


### Can I close a gap by paying more for one product?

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


## When should I walk away from an asking price?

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


### How much can I pay if I need a second mill?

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


## What is extra mill capacity worth?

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

In a private copy, edit [extra_capacity.csv](../../tools/timber_sale/portfolio_example/extra_capacity.csv).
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
