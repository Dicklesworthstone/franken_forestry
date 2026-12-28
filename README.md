# FrankenForestry

FrankenForestry answers the questions that decide whether a timber job makes money. Which bid leaves
the landowner the most, which mill each truck should go to, whether the mill paid for every load, and
whether to thin a stand now or hold it. Every amount is exact to the cent and every run repeats.

It is also the start of something larger. The plan is a simulated timber company, built in Rust from the
single stand up, where AI agents can be tested against sealed worlds before anyone trusts one with real land.

See it working at [franken-forestry.com](https://franken-forestry.com/).

## Quick start

Compare the offers on your own timber. You need [Python](https://www.python.org/downloads/) 3.9
or later and nothing else. On Windows, type `py` in place of `python3`.
It runs offline and your numbers stay in a folder you choose.

```bash
git clone https://github.com/Dicklesworthstone/franken_forestry
cd franken_forestry
python3 tools/timber_sale --new my-sale
```

Without git, [download the calculator](https://franken-forestry.com/downloads/timber-sale.zip), unzip it
and run `python3 timber_sale --new my-sale` in the folder that holds it.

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

## What you can ask today

**[Selling timber or buying the cut](docs/guide/bids-and-tracts.md)**

- [Which timber bid leaves the most cash?](docs/guide/bids-and-tracts.md#which-timber-bid-leaves-the-most-cash)
- [Does it pay to finance the cut?](docs/guide/bids-and-tracts.md#does-it-pay-to-finance-the-cut)
- [How much can a buyer pay for the standing cut?](docs/guide/bids-and-tracts.md#how-much-can-a-buyer-pay-for-the-standing-cut)
- [Which tracts can I buy together?](docs/guide/bids-and-tracts.md#which-tracts-can-i-buy-together)
- [Can a pay-as-cut offer work for both sides?](docs/guide/bids-and-tracts.md#can-a-pay-as-cut-offer-work-for-both-sides)
- [What if a mill closes after I buy the timber?](docs/guide/bids-and-tracts.md#what-if-a-mill-closes-after-i-buy-the-timber)

**[Moving loads and getting paid](docs/guide/loads-and-payments.md)**

- [Which loads should go to each mill?](docs/guide/loads-and-payments.md#which-loads-should-go-to-each-mill)
- [Which loads should I cut with the cash I have?](docs/guide/loads-and-payments.md#which-loads-should-i-cut-with-the-cash-i-have)
- [What if a mill turns a truck away?](docs/guide/loads-and-payments.md#what-if-a-mill-turns-a-truck-away)
- [Did the buyer credit every load?](docs/guide/loads-and-payments.md#did-the-buyer-credit-every-load)
- [What is still owed on the last cut?](docs/guide/loads-and-payments.md#what-is-still-owed-on-the-last-cut)
- [Will the mills pay in time to repay the draw?](docs/guide/loads-and-payments.md#will-the-mills-pay-in-time-to-repay-the-draw)
- [Did the job make money after buying the timber?](docs/guide/loads-and-payments.md#did-the-job-make-money-after-buying-the-timber)

**[Planning stands and a whole property](docs/guide/stands-and-property.md)**

- [What does a thinning do to a stand over two years?](docs/guide/stands-and-property.md#project-a-stand-and-replay-a-thinning)
- [How does thinning compare with holding across the property?](docs/guide/stands-and-property.md#how-does-thinning-compare-with-holding-across-the-property)
- [Can the property pay for that harvest?](docs/guide/stands-and-property.md#can-the-property-pay-for-that-harvest)
- [Which capacity offer should I take?](docs/guide/stands-and-property.md#which-capacity-offer-should-i-take)
- [What price makes cutting sawlogs worthwhile?](docs/guide/stands-and-property.md#what-price-makes-cutting-sawlogs-worthwhile)

**[Deciding from a cruise](docs/guide/cruise-and-timing.md)**

- [How much sawlog volume does the cruise support?](docs/guide/cruise-and-timing.md#how-much-sawlog-volume-does-the-cruise-support)
- [How often does harvesting beat holding?](docs/guide/cruise-and-timing.md#how-often-does-harvesting-beat-holding)
- [What is a volume check worth before harvest?](docs/guide/cruise-and-timing.md#what-is-a-volume-check-worth-before-harvest)
- [What is the remaining stand worth?](docs/guide/cruise-and-timing.md#what-is-the-remaining-stand-worth)
- [Can I pay the thinning crew before the buyer pays me?](docs/guide/cruise-and-timing.md#can-i-pay-the-thinning-crew-before-the-buyer-pays-me)

**[Running a policy through a harvest](docs/guide/policies-and-episodes.md)**

- [Compare harvesting with holding](docs/guide/policies-and-episodes.md#compare-harvesting-with-holding)
- [How much of the cut will the mill buy?](docs/guide/policies-and-episodes.md#how-much-of-the-cut-will-the-mill-buy)
- [Which mill should I choose if payment dates matter?](docs/guide/policies-and-episodes.md#which-mill-should-i-choose-if-payment-dates-matter)
- [What bid covers both price pressure and late payment?](docs/guide/policies-and-episodes.md#what-bid-covers-both-price-pressure-and-late-payment)

**[Working with public forest data](docs/guide/data-and-forecasts.md)**

- [Where is timberland concentrated?](docs/guide/data-and-forecasts.md#where-is-timberland-concentrated)
- [How many planted loblolly visits are in one FIADB evaluation?](docs/guide/data-and-forecasts.md#how-many-planted-loblolly-visits-are-in-one-fiadb-evaluation)
- [How do I register a forecast and its baselines?](docs/guide/data-and-forecasts.md#how-do-i-register-a-forecast-and-its-baselines)

Building on the code? Read [what each library computes](docs/guide/kernels.md). The
[timberland field guide](docs/timberland/README.md) covers 629 US reporting areas and 1,357 public
activities in Texas and Louisiana. To run the website against this checkout, see
[`web/`](web/README.md).

## Run the Rust examples

The first two groups above need only Python. The others use the Rust workspace, plus some Python tools for
the data. [rustup](https://rustup.rs)
installs the pinned compiler the first time you build, and every dependency comes from crates.io.

```bash
cargo run -j 2 --locked -q -p fforest-cli --example episode_value -- --settled 230
```

This runs two policies on the same synthetic 20 acres and prices the result at $2.30 a tonne. Harvesting
leads by $360 in cash. Holding leads by $1,422 to $2,070 once the trees still standing are counted.
[See how the comparison works](docs/guide/policies-and-episodes.md#compare-harvesting-with-holding).

To run the 30-species biophysical growth and multi-hazard simulation (`crates/fforest-growth/src/biophysical/`,
anchored to ten US federal survey benchmarks across nine timberland regions with 3D phototropism, snowpack SWE,
coastal fog drip, ocean teleconnections, windthrow, wildfire, floods, ice, bark beetles, and hemlock woolly adelgid):

```bash
cargo run -j 2 --locked -q -p fforest-growth --example biophysical_showcase
```

Its canonical BLAKE3-hashed frames drive the live 3D forest at [franken-forestry.com/#biophysical](https://franken-forestry.com/#biophysical).

## Where it stands

M0, the foundation milestone, is in progress. The sale calculator, the stand and property examples and the
`fforest` commands for stands, ledgers and evidence work today, on synthetic or supplied inputs. Calibrated
growth, network clearing, runtime admission and sealed policy confirmation remain open. The first data
decision is whether the public remeasurement and price records support a growth model for Sabine Pine.
The [delivery review](planning/TODO.md#delivery-review-2026-12-17) has the evidence and limits, and a milestone
or bead closes only on its full acceptance evidence (§0.4).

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

## Related projects

- [franken_mining](https://github.com/Dicklesworthstone/franken_mining): the evidence-native mining system of record.
  Its lessons are recorded as rules in §6.
- [franken_accounting](https://github.com/Dicklesworthstone/franken_accounting) supplies the money rule tables
  and is the [planned company ledger](docs/guide/data-and-forecasts.md#does-a-simulated-harvest-reach-the-company-books).
- [frankensim](https://github.com/Dicklesworthstone/frankensim): the simulation substrate, and the subject of an
  expansion program (§32).
- [asupersync](https://github.com/Dicklesworthstone/asupersync): the async runtime. All work runs under its one
  `Cx` (§30).

## License

MIT with the OpenAI/Anthropic rider. See [LICENSE](LICENSE).
