# FrankenForestry

A bottom-up timberland-management simulation and an adversarial AI-agent gym being built in Rust, on [asupersync](https://github.com/Dicklesworthstone/asupersync), the franken
suite, [FrankenSim](https://github.com/Dicklesworthstone/frankensim) and its materials database, matdb.

> **Status: core foundations in progress.** `fforest-core` implements exact time and day counts, typed identifiers,
> replay anchors, provenance hashes, canonical JSON, typed quantities, a unit registry and explicit decimal rounding.
> The workspace also contains development and validation tooling. The growth, market, ledger, runtime and gym crates
> remain scaffolds; there is no end-to-end forestry simulation yet. The reviewed plan and 645
> [br](https://github.com/Dicklesworthstone/beads_rust) beads define the remaining work. Formal milestone and bead
> completion still require their full acceptance evidence (§0.4).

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

Work starts on a deliberately small wedge (ADR-WEDGE-01). `Analog-SabinePine-01` is a 10–25k-acre East Texas /
West Louisiana loblolly micro-gym built only from free data: TreeMap 2023 tree lists, FIADB plots, SSURGO soils, 3DEP
terrain and LANDFIRE 2025. It adds 3–5 synthetic competing mills, three products and three contract forms, with
Texas A&M Forest Service stumpage price reports as the only calibration anchor. It is the smallest closed loop that
exercises every load-bearing mechanism.

## Using the implemented core

The dependency-free [core crate](fforest-core/src/lib.rs) provides these building blocks:

| Module | Available behavior |
|---|---|
| [`time`](fforest-core/src/time.rs) | Full-range microsecond timestamps, Gregorian dates, half-open intervals, exact year fractions, and Act/365 Fixed, Act/360, Act/366, Act/Act and 30/360 Bond Basis day counts |
| [`ids`](fforest-core/src/ids.rs) | Distinct identifier types, checked parsing for 22 CLI prefixes, canonical replay anchors and domain-separated content addresses |
| [`sha256`](fforest-core/src/sha256.rs) | Streaming external-data checksums, distinct from internal BLAKE3 identifiers |
| [`canonical`](fforest-core/src/canonical.rs) | Strict P-8 JSON bytes; typed identifier, time and quantity adapters; exact native integers, quoted wide integers and ES2015 floating-point spellings |
| [`units`](fforest-core/src/units/mod.rs) | Checked rational arithmetic, typed quantities, 21 registered units, exact definitional conversions, explicit moisture conversions and admitted decimal quantities |
| [`money`](fforest-core/src/money.rs) | The nine explicit rounding laws, rounding-site records and the shared day-count conventions; valuation and financial policies remain future work |

Unit arithmetic preserves dimension, basis and the admitted unit definition. Green and oven-dry mass are distinct
types. Exact quantities enter arithmetic through an explicit `UnitRegistry`; matching numeric unit IDs alone do
not make conflicting definitions compatible. Empirical density, merchandising and log-rule conversions require
their future registered cards.

Run the implemented crate and the affected serialization tests with the pinned Rust toolchain:

```bash
cargo test -p fforest-core
cargo test -p xtask p8::tests
cargo test -p xtask toml::
```

The [core contract](fforest-core/CONTRACT.md) records the implemented scope and remaining integration work.
These APIs support the next ledger, claim and domain implementations; they do not yet close M0.

## Milestones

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
| [`COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md) | The assembled plan: 42 sections and Appendices A–I (data catalogue, licensing, glossary, registries, refusal catalogue) |
| [`planning/plan_parts/`](planning/plan_parts) | The plan's source parts, one per owner. Edit these, then reassemble the root plan |
| [`.beads/issues.jsonl`](.beads/issues.jsonl) | The br export: 624 implementation beads and 21 work-package epics, with acceptance criteria and dependency edges |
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

The gym and its calibration run on free US and Canadian government data, catalogued with licence tiers in Appendices
E and F:

- **US:** FIADB and EVALIDator, TreeMap 2023, BIGMAP, LANDFIRE, MTBS, LCMS, 3DEP lidar, SSURGO, NHDPlus HR, PAD-US,
  NOAA storm and HURDAT2 records, Daymet, PRISM and gridMET, and the US Drought Monitor.
- **Markets and filings:** Texas A&M timber price reports, Louisiana LDAF quarterly reports, WA DNR trust sales,
  Census and BLS series, USITC trade data, and SEC EDGAR / SEDAR+ filings.
- **Canada:** the National Forest Inventory, SCANFI, CanLaD, CWFIS fire data, and from BC the VRI, RESULTS, BEC/SIBEC
  and Harvest Billing System, along with TIPSY, VDYP and TASS. Ontario FRI and Quebec SIEF inventories and CBM-CFS3
  are also covered.

Paid series appear only as optional, licence-gated inputs. No result depends on them.

## Related projects

- [franken_mining](https://github.com/Dicklesworthstone/franken_mining): the evidence-native mining system of record.
  Its lessons are recorded as rules in §6.
- [franken_accounting](https://github.com/Dicklesworthstone/franken_accounting): the double-entry system of record
  that the FS-3 accounting bridge pins (§34).
- [frankensim](https://github.com/Dicklesworthstone/frankensim): the simulation substrate, and the subject of an
  expansion program (§32).
- [asupersync](https://github.com/Dicklesworthstone/asupersync): the async runtime. All work runs under its one
  `Cx` (§30).

## License

MIT with the OpenAI/Anthropic rider. See [LICENSE](LICENSE).
