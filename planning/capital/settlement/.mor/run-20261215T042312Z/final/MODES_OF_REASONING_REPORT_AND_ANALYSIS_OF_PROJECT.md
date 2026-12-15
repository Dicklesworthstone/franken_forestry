# From an accepted load to the next mill decision

**Check the cash behind the invoice first.** Then test whether several apparently independent outlets draw on one buyer’s ability to pay. The owner needs to know which deliveries can go ahead, which receipt would change that answer and whether all required work is accounted for. The cost of a false green light outweighs the inconvenience of one unresolved source.

## What changes a decision

1. **Separate amounts billed and collected.** The Sim contract fixture has $150,000 invoiced and $55,000 received, with $85,000 of principal outstanding and $10,000 held back. Its $30,000 advance is fully applied. Both sides of that activity must survive reconciliation. The existing CashReport carries the underlying events. Use the pinned FA reference implementation to check gross columns independently, preserving dated identities in Forestry (C001, C002, C006).
2. **Count the work before exporting it.** A declaration and delivered batches can agree while both omit the same charge. In a two-charge example, four of 16 subset pairs agree and only one covers both required charges. Independently witnessed work is what distinguishes them. Missing evidence holds the dependent calculation. A payable already reserved must count once (C004, C007).
3. **Check exposure across outlets.** With 3,200 tonnes, mill capacities of 1,600 each and net invoices of 350, 300 and 150 cents per tonne, the best pair is A+B at $10,400. Give A and B one debtor with a $10,400 ceiling and $4,800 outstanding. Only $5,600 remains available. A+C now wins at $8,000 even with all three mills open (C005).
4. **Ask how much has to arrive, and by when.** Verified collection of the earlier $4,800 before delivery restores A+B in the example. A promise to pay cannot supply the same evidence. Test when an authorized receipt lookup beats rerouting or waiting. No automatic collection request, dispatch or change to a buyer’s terms. The actual harvest-versus-hold result with B open remains a hypothesis (C008).
5. **Match the scope of the accounting evidence.** Compare every relevant subject in the selected feed window, then explain individual gaps. Keep Original coverage, reversals, booked balances and unresolved sends distinct (C003, C007).

## Compatibility and autonomy limits

The plan’s six expected feed operations came from another source review. The inspected FA candidate `b91345bc` routes detail, feed, verify-feed and reconcile-feed. Newer `6bfdc331` adds manifest and verify-manifest. Record all six observations beneath the existing external-subledger evidence digest. Keep the pin and capability keys fixed. A missing operation narrows allowable claims. The later source covers a whole feed and effective window at a recorded prefix, so one subject alone can be incomplete. No source comparison admits a build, proves a delivery universe or authorizes a retry.

A proposed assistant could identify one unresolved source and all affected decisions within the reviewer’s clearance. The optional trial should compare against full review and retire on missed obligations, changed choices under equal inputs, unauthorized disclosure or increased total burden. No productivity gain has been measured. No real buyer was assessed.

## Sequencing and falsification

The six tasks tagged `settlement-controls` cover the contract check, independent roster, bounded mill comparison, company feed reconciliation, intervening debtor balances and the optional review experiment. The first and third can start independently. The company joins depend on existing accounting admission and capital tasks. The ten supporting ideas are individual operation checks, advances, gross sides, substitutions, shifted dates, empty populations, reversals, deduplicated collection evidence, exception isolation and paired review. Duplicate services, approval shortcuts, inferred credit policy and per-load posting were rejected.

At Forestry `a4df863`, [case](MOR_CASE.md), [audited claims](MOR_CLAIMS.jsonl) and [independent review](.mor/run-20261215T042312Z/audit/AUD02.jsonl) define the scope. [Run the bounded calculation](.mor/run-20261215T042312Z/repro/decision.py) with Python 3. It enumerates 1,282,401 full-shipment choices per cut. This checks the arithmetic. The actual scorer, independently certified company evidence and operational savings require separate execution.
