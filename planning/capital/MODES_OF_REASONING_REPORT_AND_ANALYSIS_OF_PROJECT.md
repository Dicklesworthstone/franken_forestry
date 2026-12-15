# How settlement evidence can change the next forestry decision

**Start with two independent Sim tasks.** Let the owner ask which harvest can actually be funded on each payment date (`ff-wp-05-5uf.33`). In parallel, make a historical comparison use only settlements visible at its cutoff (`ff-wp-05-5uf.34`). Both can build on the existing stand example. Neither needs access to a company book.

The next decision is whether to connect that calculation to the planned company program. Use an opening balance certified for the right entity and date, subtract each outstanding obligation once, then compare operations and financing on the same scenarios. Stop certification if the funding arithmetic depends on an unmodelled interaction, the source cannot establish the available balance, or the solver cannot establish feasibility. The owner retains control of mandates, releases and external commitments.

This is a proposed implementation sequence, from M0 Sim through M4 company planning. It answers the owner's request for deeper FrankenAccounting integration and more productive agent work. The costliest mistakes would be recommending an unfunded choice, counting a receipt twice, using future information or suppressing a required review. The project can reverse a Sim experiment cheaply. An incorrect financial commitment has a different cost.

## What the evidence establishes

| Claim | Finding at Forestry `fe22194` | Consequence |
|---|---|---|
| C001 | Repricing under the same 300 ft³ cap improved the synthetic property result by 1,037¢. The reserve test was per acre. | Keep this as a physical control. Shared funding remains untested in the product. |
| C002 | BD-751 covers an isolated candidate probe. BD-508 owns M4 admission, BD-506 balance authority, BD-519–524 the company program and its checks, and BD-641 the financing experiment. | Extend their inputs and connect their results. A candidate pin alone cannot authorize a booked balance. |
| C003 | The feedback reader validates a supplied sample. The rows alone cannot establish when their contents became knowable. | Keep manual selection visible and test a cutoff-aware alternative. |
| C004 | With exactly one choice per stand, fixed additive cash and common dates, subtracting each stand's minimum cumulative withdrawal from its offers and the sum of those minima from capacity preserves feasibility. | Try the existing nonnegative row solver. Independently replay each winner. Retire the encoding on any discrepancy. |
| C005 | One cent can make a held plan unavailable despite a positive value. | Separate a required repair from an optional improvement. |
| C006 | On the same eligible slate, a capital program and its decision card can break an exact tie differently. | Keep each choice, rationale and stability count attached to its own rule. |

**A precise decision test.** Give two one-acre stands explicit idle options. X receives 100¢ on date one. Y costs 100¢ on date two and returns 151¢ on date three. With zero opening and no marks or discounting, XY wins. Reduce X's receipt to 99¢. XY still has value 150¢, but it lacks 1¢ on date two. X alone wins at 99¢. The owner needs to see the shortfall and alternative. Reporting a −51¢ optimization gain would compare a feasible choice against an unavailable one. One cent of opening restores XY. Moving the original receipt to the payment date instead requires 100¢ opening under costs-first ordering.

**A second test for decision identity.** Under equal weights, a constant baseline of 1, α = 2/3 and a risk ceiling of 1, A = (0,1,3) and B = (0,2,2) both have expected value 4/3 and loss CVaR 1. If A sorts first, the program tie rule selects A. The card prefers B by second-order stochastic dominance. The lower quantile integrals at 2/3 are 1/3 and 2/3. This conditional example does not establish a disagreement in a running company integration. If a consumer requires one answer, it needs a decision on precedence.

## Five priorities, ranked by benefit and cost of being wrong

The ranking reflects impact. The dependency links control execution order. Use `br list --label capital-feedback --limit 0 --json` to retrieve the tasks and `br ready --json` to find the current starting points. The table uses the suffixes of `ff-wp-05-5uf` for Sim and `ff-wp-16-tcb` for company work.

| Rank | Work and rationale | Beads | Claim |
|---|---|---|---|
| I01 | Search affordable harvests directly. A post-solve rejection loses cheaper combinations. Reuse physical search and compare against exhaustive dated replay and separately compiled native amounts. | Sim .33, .35, .37, .39 | C004, C007 |
| I02 | Reconcile certified opening and unsettled commitments. This protects every downstream choice from phantom funds or duplicated charges. Test the same payable through a lost acknowledgement and the next certified head. | Company .1, .2 | C002, C009 |
| I03 | Reprice the held assignment alongside the new optimum. The one-cent example changes what the owner should do without needing a large model or a live book. | Sim .36 | C005, C007 |
| I04 | Prepare one reproducible comparison population for many forecasts. Check backdated revisions, aliases and voids against hand selection before relying on it. Preparation savings remain a hypothesis. | Sim .34 | C003, C008 |
| I05 | Put debt service, costs, maturities and tests on the lender calendar. Moving a receipt through the due date should expose a gap even when annual totals stay fixed. | Company .4 | C009 |

## Ten further opportunities and their rejection tests

| Rank | What becomes possible | Beads | What would change the decision |
|---|---|---|---|
| I06 | Compare a different harvest, delay, sale, draw, refinance or equity issue with holding the plan. | Company .5 | Reject invented surplus, incompatible parcels or a choice missing a required stand. |
| I07 | Expose rate and forestry shocks that fail together. Allow only recourse available after a witnessed signal. | Company .6 | Reject a policy using future information, independent marginal risk sums or partial draws labelled stable. |
| I08 | Explain revised costs by quantity, rate, interaction, timing and coverage. Feed approved terms forward. | Sim .38, Company .3 | Withhold attribution on unmatched occurrences or unexplained cents. |
| I09 | Keep the program and card intelligible on ties. | Company .7 | A stability count changing owners on serialization fails the test. |
| I10 | Group reviews around a changed source within one authorized view. | Company .9 | Drop grouping on a hidden affected card, review, cash breach or disclosure. |
| I11 | Give a reviewer the earliest blocker and required human path in the existing brief. | Company .10 | A clipped blocker or leaked detail disqualifies the brief. |
| I12 | Use BD-221 to compare an information request with acting and waiting. | Company .11 | A signal worth 13 before cost 2 beats acting at 10 but loses to waiting at 12. |
| I13 | Recompute only demonstrably changed pure projections. | Company .12 | One stale answer ends the experiment. Full replay remains available. |
| I14 | Carry actual cash, debt, decisions and a correction through two closes. | Company .8 | Reject a second charge, changed prior cut or different outcome after recovery. |
| I15 | Measure assisted and ordinary review on matched cases including mistakes and timeouts. | Company .13 | Withhold a benefit claim without observed reviewer effort, preserved coverage and full costs. |

I05–I09 and I14 use the planned company interfaces under C009. The proposed rate bridge in I08 also depends on C008. I10, I11 and I15 test C010. I12 tests C011. I13 tests C012.

## What agents could take off the operator's desk

For one revised invoice, prepare the visible source history, identify all affected plans, replay the held and funded choices, and show the first changed constraint and permitted review path. If a measurement could change a decision before expiry, compare its net value with the best available alternative. An agent's proposal stays an assertion subject to existing review. It grants no authority to post, spend, reserve, release, sign, send a request or change a mandate.

**Confidence and limits.** The algebra and tiny counterexamples are reproducible. The recommendation to start with Sim (C007) depends on exact additivity and bounded search. The company sequence (C009) depends on planned interfaces, admitted evidence, owner terms and milestone checks. C008 and C010–C012 are hypotheses. No operator time, company performance, native admission or release qualification was measured here.

For the optional reuse experiment (C012), cap scope at one pure calculation. Compare interleaved cold and selective runs on sparse and dense edits, counting validation costs. The proposed screen requires zero mismatches, at least 20% median improvement on sparse changes and at most 10% regression on dense changes. Retire on ambiguity or a missed threshold. This experiment blocks no other work. The separate reviewer trial proposes at least 24 matched cases across six templates, no lost mandatory reviews or correctness, at least 20% lower median active time with a paired interval excluding zero savings, and no higher total cost. These are local experimental choices, not project gates.

The other 15 proposals were screened out. A parallel accounting adapter, balance store, automatic pin changes, transaction posting and autonomous treasury actions conflict with the intended scope or authority. A second optimizer, risk engine, dashboard, forecast registry and mandate language overlap existing work. Inferred limits or preferences, pooling private observations across owners, autonomous negotiation and speculative GPU work lack evidence, permission or a measured bottleneck.

## Evidence and reproduction

[Case and evidence index](MOR_CASE.md) · [Audited claims](MOR_CLAIMS.jsonl) · [Independent checks](.mor/run-20261215T033429Z/audit/AUD01.jsonl) · [Run record](.mor/run-20261215T033429Z/STATE.md)

Run `20261215T033429Z` uses the December 14 Eastern checkout at `fe221943188436c00340c8e193a18c85affe630d`. These claim numbers are local to this decision. From the repository root run

```sh
python3 -I planning/capital/.mor/run-20261215T033429Z/repro/prefix.py
python3 -I planning/capital/.mor/run-20261215T033429Z/repro/decisions.py
```

The first script compared direct and shifted inequalities for 131,220 assignments in 32,805 tiny cases with zero mismatches. It nets flows within a step. The second illustrates the separate costs-first and tie examples using exact arithmetic. Neither runs the Forestry optimizer. Native money, fractional mapped areas, authorization and multi-period behavior remain explicit tests in the Beads.
