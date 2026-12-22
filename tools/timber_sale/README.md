# Timber sale calculator

Compare timber bids, check a mill's statement and plan loads. It works offline and your numbers stay on your computer.

You need [Python](https://www.python.org/downloads/) 3.9 or later and nothing else. On Windows, type `py` in place of
`python3`.

Open a terminal in the folder that holds `timber_sale`. To set up your own sale, answer a few questions:

```bash
python3 timber_sale --new my-sale
```

For the other questions it answers, with a command for each, run:

```bash
python3 timber_sale
```

## Which sheets to fill in

Every sheet is a CSV file you can edit in Excel, Numbers or Google Sheets. Keep them together in one folder.
`--new` writes the first three. For the rest, copy the file of the same name from the example folder and replace
the rows under its header. If one is missing, the calculator tells you which and shows its columns.

| Question | Sheets it reads |
| --- | --- |
| Which bid leaves me the most? | `volumes.csv`, `bids.csv`, `rates.csv` |
| Is it worth borrowing to take a better bid? | the same three, `credit.csv`, `payments.csv` |
| What can I pay for standing timber? | the same three, `credit.csv`, `payments.csv` |
| Which tracts can I buy together? | `tracts.csv`, `mill_limits.csv`, `credit.csv`, and a folder for each tract with the same three and `payments.csv` |
| Which mill should each truck go to? | `loads.csv`, `intake.csv`, `bids.csv`, `rates.csv` |
| Did the mill pay for every load? | `tickets.csv`, `statement.csv`, `bids.csv`, `rates.csv` |
| What am I still owed? | `invoices.csv`, `receipts.csv`, `applications.csv`, `buyers.csv`, `bids.csv`, `rates.csv` |
| Did a contractor bill me twice? | `deliveries.csv`, `cost_bills.csv`, `cost_lines.csv`, `bids.csv`, `rates.csv` |
| What do I still owe the landowners? | `purchases.csv`, `stumpage.csv`, `origins.csv`, `deliveries.csv`, `owner_payments.csv` |
| Did the job make money? | the sheets for the last three, and `invoice_lines.csv` |
| Which loads should I cut next with the cash I have? | the sheets for "Did the job make money?", `loads.csv`, `load_origins.csv`, `intake.csv` |

- Use the same sale name on every row, and the same unit for a product on every sheet.
- Write amounts as plain numbers: `1400.50`, with no dollar sign or comma.
- Write dates as `2026-12-15`. Excel changes them to `12/15/2026` when it saves, which works too. A date with
  slashes is always read as month/day/year.
- In `bids.csv`, `form` is `lump` for one payment, `pay_as_cut` for a price by the ton as it's cut, or `delivered`
  for a price at the mill. Only a delivered bid takes your logging and haul costs off the price.
- In `volumes.csv`, the `probability_pct` of the cases must add up to 100.

Results are before tax. Check the underlying tickets and contracts before you act on a difference.

[More worked examples](https://franken-forestry.com/questions/) show loans, closed mills, rejected loads and late payments.
