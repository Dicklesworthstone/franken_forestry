# Dispatch loads, check bills and collect payment

For a logging business or timber dealer with trucks on the road. Every example runs offline with Python 3.9
or later. Run the commands from the repository root.

- [Which loads should go to each mill?](#which-loads-should-go-to-each-mill)
- [Did the buyer credit every load?](#did-the-buyer-credit-every-load)
- [Did I get charged twice for the same truck?](#did-i-get-charged-twice-for-the-same-truck)
- [What is still owed on the last cut?](#what-is-still-owed-on-the-last-cut)
- [Which deliveries never made it onto a bill?](#which-deliveries-never-made-it-onto-a-bill)
- [What changes when a mill corrects an invoice?](#what-changes-when-a-mill-corrects-an-invoice)
- [How much is still open on each timber purchase?](#how-much-is-still-open-on-each-timber-purchase)
- [Does the cash from each mill cover the work?](#does-the-cash-from-each-mill-cover-the-work)
- [Did the job make money after buying the timber?](#did-the-job-make-money-after-buying-the-timber)
- [Which loads should I cut with the cash I have?](#which-loads-should-i-cut-with-the-cash-i-have)
- [What can ship before the buyer pays?](#what-can-ship-before-the-buyer-pays)
- [Does the route still fit after checking tickets?](#does-the-route-still-fit-after-checking-tickets)

## Which loads should go to each mill?

Ridge has four slots. It pays the most for both chip-n-saw and sawlogs.
Taking the first four chip-n-saw trucks uses all four slots to earn an extra
$1.96 per ton over Fork. A sawlog truck earns an extra **$15.68 per ton** at Ridge.
Reserve the four slots for the heaviest sawlog loads and send the chip-n-saw to Fork.

Run the [12-load example](../../tools/timber_sale/dispatch_example) from the repo root.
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

- [bids.csv](../../tools/timber_sale/dispatch_example/bids.csv) and
  [rates.csv](../../tools/timber_sale/dispatch_example/rates.csv) follow the bid comparison above.
  Use a delivered bid for each participating mill. Enter per-unit prices, logging and haul
  costs in USD. Include the correct measurement basis in each unit.
- [intake.csv](../../tools/timber_sale/dispatch_example/intake.csv) lists only mills that accept
  split deliveries. Repeat each mill's shared truck limit in `slots` for every product.
  Enter a separate `product_slots` limit, including zero for excluded grades.
  An extra shared slot leaves the grade limits unchanged.
- [loads.csv](../../tools/timber_sale/dispatch_example/loads.csv) lists indivisible loads and their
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


## Did the buyer credit every load?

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

Use the agreed `bids.csv` and `rates.csv` with [tickets.csv](../../tools/timber_sale/example/tickets.csv)
and [statement.csv](../../tools/timber_sale/example/statement.csv). No forecast is needed.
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


## Did I get charged twice for the same truck?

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

* [cost_bills.csv](../../tools/timber_sale/dispatch_example/cost_bills.csv) gives the
  vendor, bill identifier, date issued and total of the service lines in USD.
  Each vendor may reuse another vendor's bill number.
* [cost_lines.csv](../../tools/timber_sale/dispatch_example/cost_lines.csv) gives each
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


## What is still owed on the last cut?

The [dispatch example](../../tools/timber_sale/dispatch_example) includes earlier invoices from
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

- [buyers.csv](../../tools/timber_sale/dispatch_example/buyers.csv) assigns bids to the buyer
  who owes the money. Repeat a shared limit and outside exposure identically for all
  that buyer's mills. Both count once. Use the limit and outside balance applicable
  to the report date. Exclude invoices already in this batch from `other_open_usd`.
- [invoices.csv](../../tools/timber_sale/dispatch_example/invoices.csv) starts with the billed
  amount before receipts. Enter separate, nonoverlapping holdback and disputed portions.
  The remainder is principal due on `due`. Supply `holdback_due` only for a nonzero
  holdback with a known release date. A dispute stays out of the collection queue.
- [receipts.csv](../../tools/timber_sale/dispatch_example/receipts.csv) records money received.
  Leave clearance blank until confirmed. A return cancels the full receipt on that date.
- [applications.csv](../../tools/timber_sale/dispatch_example/applications.csv) splits a receipt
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


## Which deliveries never made it onto a bill?

Start from accepted scale tickets. A truck that never made it onto an invoice
cannot appear on an aging report. The [example sale](../../tools/timber_sale/dispatch_example)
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

* [deliveries.csv](../../tools/timber_sale/dispatch_example/deliveries.csv) lists each accepted
  delivery with its mill, ticket ID, delivery date, product, unit and quantity.
* [invoice_lines.csv](../../tools/timber_sale/dispatch_example/invoice_lines.csv) lists each
  billed ticket with the mill, invoice ID, stated product, unit, quantity, rate and gross.
  The lines must sum to the original invoice amount before receipts, holds and disputes.

Ticket IDs can repeat across mills. Each mill can use a ticket only once on each sheet.
Split or consolidated tickets need reconciliation at source. A later invoice leaves
the earlier delivery unbilled until its issue date. The tool checks all input rows,
then reports activity through the cutoff. Ticket errors remain visible after payment.
This comparison cannot establish that the supplied delivery list is complete.


## What changes when a mill corrects an invoice?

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

* [invoice_revisions.csv](../../tools/timber_sale/reissue_example/invoice_revisions.csv)
  gives the original mill and invoice, a reference unique within the sale,
  the posting date and the full replacement terms. Use one revision per
  invoice per day, after the original issue date. Keep the agreed due
  dates if they still apply. They can precede the correction.
* [invoice_revision_lines.csv](../../tools/timber_sale/reissue_example/invoice_revision_lines.csv)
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


## How much is still open on each timber purchase?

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

* [purchases.csv](../../tools/timber_sale/dispatch_example/purchases.csv) gives
  the signed date, owner and form for each tract. Use `fixed` with the
  agreed `fixed_usd` or `pay_as_cut` with that amount blank. A fixed price
  or guaranteed minimum counts from signing, even before the first load.
* [stumpage.csv](../../tools/timber_sale/dispatch_example/stumpage.csv) uses
  the negotiation format. Include only signed pay-as-cut tracts and use
  the agreed rates and minimums. Omit this file for fixed purchases only.
* [deliveries.csv](../../tools/timber_sale/dispatch_example/deliveries.csv)
  supplies accepted mill scale. Match every mill and ticket pair to exactly
  one tract in [origins.csv](../../tools/timber_sale/dispatch_example/origins.csv).
  Keep leading zeros. The same local ticket number may occur at other mills.
  The check sums each tract's quantity per product across mills before
  multiplying by its rate and rounding to cents, ties to even. The tract
  charge is the greater of the sum of those extensions and its minimum.
* [owner_payments.csv](../../tools/timber_sale/dispatch_example/owner_payments.csv)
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


## Does the cash from each mill cover the work?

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


## Did the job make money after buying the timber?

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


## Which loads should I cut with the cash I have?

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


### What is left to ship after the first tickets arrive?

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

### What if a truck has left but the mill hasn't weighed it?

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

### What if a mill turns a truck away?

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

### What if the mill closes after the first dispatch?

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

### How many instructions must change to make the shift pay?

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

### What if I can change only one truck's instructions?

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

### What if the crew already has a revised list?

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

### Can I resume a financed dispatch?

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

### How much of the original job cash is still available?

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

### What if a cleared payment comes back?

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

### How much more cash would improve the plan?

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


### Which invoices could fund a better shift?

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


### Will the mills pay in time to repay the draw?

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
[credit.csv](../../tools/timber_sale/dispatch_example/credit.csv). Give each
participating intake mill installments totaling 100% in
[payments.csv](../../tools/timber_sale/dispatch_example/payments.csv). Count days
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

### Will I have cash for the next shift by day 15?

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

### Can the shift cover two payouts?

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

### How many extra days should I ask for?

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

### How much must clear to earn a target after financing?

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

### What if one buyer pays several mills late?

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

### What if the buyer can only pay part of the bill?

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

## What can ship before the buyer pays?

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


## Does the route still fit after checking tickets?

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
