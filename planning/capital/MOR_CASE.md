# Forestry capital decisions with FrankenAccounting

Run 20261215T033429Z at Forestry fe221943188436c00340c8e193a18c85affe630d. Paths below are relative to the repository. This material directory is scoped to the capital decision. The project plan at lines 19–33 relies on the November root evidence IDs.

## Decision contract

Which additional work should the project owner fund and sequence to carry settlement information into multi-year forestry decisions, and what may agents do on their own? The owner controls scope and release authority. This is planning from M0 through the company milestone, with no changes to live books, policies, external commitments, releases or milestone gates. A useful outcome supplies executable task boundaries, valid prerequisites and a way to tell if a decision or amount of manual work changed.

An unfunded plan, future information, duplicate cash or unauthorized action costs more than deferring a recommendation. Missed feasible choices, repeated manual work and duplicating existing projects also matter. Sim experiments and ordering are reversible. Financial acts and admitting external authority lie outside this planning exercise. No time savings or field benefit has been measured.

## Evidence index

- E001. The owner requested the whole proposed financing and capital extension as complete Beads, including further autonomy and productivity ideas. The earlier request prioritizes functional connections, minimal ceremony, granular tracking and marking actual work.
- E002. AGENTS.md sets main-only, evidence, layering and build rules. README.md lines 1–18 and 2220–2246 describe the simulated product and milestone context. The current FA pin is b91345bc593669140b3b748cac98781b3ece8c92.
- E003. crates/fforest-cli/examples/forest_stand/value/feedback.rs and value.rs implement sample selection by caller, rate updates, direct repricing and comparison. crates/fforest-market/src/value/stand_cash/reserve.rs lines 10–162 price dated cash with a per-acre reserve. harvest.rs lines 8–194 define the mapped search, physical limits and plan replay.
- E004. docs/delivery/artifacts/66d21e5c5f1020291331d2c04affbfb1e417a0ca4a6799ce08f179819deff265 lines 58–65 record a synthetic change of −7079 to 4662 cents/ac and a property gain of 1037 cents at a cap of 300 ft³. See e2e/stand_cash_fa.py and e2e/stand_cash_fa/oracle.rs. These results concern that fixture only.
- E005. COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md lines 6301–6337, 6462–6568 and 8252–8350 define capital, constraints, uncertainty, decision cards and the company tier. Line 444 describes the program F experiment.
- E006. The same plan lines 7712–8230, 12752 onward in section 34.2 and crates/xtask/src/runtime_ids.rs set accounting and admission boundaries. Inspect the pinned sibling through git show in ../franken_accounting if needed. No claim of executable qualification.
- E007. .beads/issues.jsonl at fe22194 holds 740 rows including ff-wp-05-5uf.32, BD-500 through BD-529, BD-641 and BD-751. br ready --json returned [] and br dep cycles --json reported zero. These are tracker facts at one revision, not release evidence.
- E008. The plan sections 26–28 and existing authority, forecast, work-order and evaluation Beads govern what an agent can observe, propose, execute and measure. The right delegation boundary, cost of computation and operational savings of a new link are open questions.

- E009. crates/fforest-market/src/regime/rows.rs lines 1–35, 126–182 and 223 onward describe one choice per stand, nonnegative uses, inclusive bands and search. Signed cash is a different input.
- E010. The run's repro/prefix.py and repro/prefix.txt enumerate small integer schedules against a direct cumulative cash test. This derivation checks an encoding on bounded inputs only.

## Source access

Source, plan, local Beads and retained test evidence are available in this checkout. The source pin is locally inspectable in the sibling. This study reads no company books and exercises no external effect. E### and C### here are scoped to this run.

## Pivotal unknowns

Check whether existing tasks already cover a proposed contract, whether a unit, timing or permission mismatch prevents composition, and whether a cheaper treatment preserves the decision. Verify old flows and changed choices under explicit alternatives. No sample of actual owners or decision costs is available. Treat candidate productivity gains as experiments.
