# Question of Record — RS-20261127-how-should-frankenforestry-be

## Question
How should FrankenForestry be architected, and in what order built, so that it is (a) a bottom-up, evidence-honest
simulation of timberland — soil, tree, stand and landscape through silviculture, harvest, logistics, mills, wood-
basket markets, disturbance risk, carbon, land use, accounting and tax — and (b) a gym in which AI agents manage
timberland assets and whole timberland companies end to end and their performance can be measured without being
gamed, built on asupersync, the franken suite, and FrankenSim with its materials database?

## Paradox
A gym needs fast, repeatable feedback, but a forest's truth (growth, mortality, prices, fire, the value of a
thinning) arrives over decades. A simulator gives fast feedback, but then the simulator itself is what agents learn
to exploit, and its growth and price models are calibrated only Estimated (MOR_CASE Part B: nothing in FrankenSim
above L2) — so "the agent manages better" can mean "the agent found the model's blind spot". Meanwhile the model
project's epistemic core ("no naked numbers", Indeterminate when unknown) would mark most 30-year forecasts
Indeterminate, yet a timberland owner must decide every year. Either the gym is fast and untrustworthy, or honest
and too slow to train or evaluate anything — unless a hidden mechanism makes it both.

## Falsifier
The session stops if either holds:
- (a) **Already answered.** franken_mining's plan transfers to forestry by renaming alone: at least 90% of its
  subsystems and its gym-free testpit map to forestry with no new mechanism. Check: MOR_CASE Part A (E010–E099) and
  `planning/research/R2…md` §5. *Pre-check (operator, 2026-11-28 00:10Z): does not fire* — forestry needs mechanisms
  mining lacks: biological growth and renewable inventory, decades-long resolution, wood-basket spatial markets,
  counterfactual carbon, correlated disturbance, and a responsive environment the mining generator lacks
  (it has no step/action/reward, MOR_CASE Part A).
- (b) **Malformed.** No US or Canadian region has both a published growth-and-yield model with free calibration plot
  data and a free stumpage-price series. *Pre-check: does not fire* — FVS variants are distributed free (E286),
  FIADB provides national remeasured plots (E249, E252), TreeMap 2023 imputes FIA tree lists to 30 m pixels (E285),
  and Texas A&M TTPT publishes bimonthly stumpage reports (E289). Each pane must still re-check (b) for its own
  domain: if a decisive quantity in your pass has no published quantitative model and no free data, say so.

## Flagship tasks (concrete test cases for every pass; not a wedge decision)
- **FS-1 Southern pine plantation ownership.** About 100,000 acres of loblolly pine plantation in one Gulf South
  wood basket with several competing sawmills, pulp/OSB mills and chip markets; 30 simulated years. Decisions: site
  preparation, planting density and genetics, herbicide and fertilization, thinning, final-harvest timing, product
  merchandising, sale format (stumpage lump sum, pay-as-cut, delivered), haul, roads, land sales (HBU) and a carbon
  option.
- **FS-2 Pacific Northwest / coastal BC Douglas-fir–western hemlock.** Steep ground (cable and tethered logging),
  riparian and wildlife rules, export-log markets, fire and windthrow risk, 40–60-year rotations; plus a BC Crown-
  tenure variant (allowable annual cut, stumpage appraisal, RESULTS reforestation obligations, First Nations
  consultation).
- **FS-3 Timberland company.** A REIT or TIMO portfolio across regions, optionally with mills: acquisitions and
  dispositions, capital allocation, financing, carbon and HBU strategy, accounting and tax (depletion, REIT/TRS),
  investor and regulatory reporting.

## Scope
- Architecture and crate map; consumption posture toward asupersync, the suite and FrankenSim.
- Forest-state representation, growth and yield, uncertainty and assimilation.
- The gym: unit of work, spaces, scoring, lanes, anti-exploitation, long-horizon resolution, agent surface.
- Decisions and value: silviculture, scheduling, procurement, merchandising, logistics, mills, markets, capital.
- Risk, carbon, regulation, certification and obligations.
- Agency and assurance: autonomy levels, authority, audit of agent actions.
- FrankenSim and matdb expansion (wood, bark, soil, fuels, char, kiln), and the public-data lane.
- Wedge, build order, kill criteria, pre-mortem.

## Out of Scope
- Writing implementation code in this session (bounded probes and scripts in `deliverables/scripts/` are allowed).
- Legal, tax, appraisal or investment advice to real parties; any action on real land, accounts or markets.
- Field hardware (harvesters, drones) beyond their data products.
- Editing any sibling repository (FrankenSim, mining, FA, asupersync): read-only.

## Mode
fresh-question (design-space investigation over code and documents).

## Provenance
Owner request (MOR_CASE E001–E003). Evidence base: `~/projects/franken_forestry/MOR_CASE.md`
(E001–E294). Digests: `~/projects/franken_forestry/planning/research/R1–R6`.

## Stakes
The answer fixes the costliest-to-reverse choices (claim and ledger schemas, forest-state representation, the gym's
unit of work, substrate and geospatial posture) and the build order of a 24–36-month program. A wrong gym design
produces false claims that agents manage forests better; a wrong substrate choice forces a rewrite; a wrong wedge
repeats the model project's open-M0 breadth problem.

## Initial paradox bead

H-000 (origin: anomaly_spawned, state: proposed):

```yaml
claim: A timberland gym can be both fast and honest only if (i) agents are scored in sealed worlds whose hidden
  truth model differs from any model the agent can query, across a declared family of misspecifications, and
  (ii) every consequential forecast is registered before resolution and later scored against real public data
  (FIA remeasurement, price reports, disturbance records) as it arrives.
mechanism: Exploiting one simulator's blind spot does not transfer across a family of differently-wrong truth
  models; registered forecasts convert slow real-world truth into a growing, unforgeable score record.
falsifier: An agent policy that wins in sealed worlds loses to the status-quo baseline when the truth family is
  widened by one plausible misspecification class, in a majority of planted cases; or registered forecasts
  cannot be resolved against public data within 24 months for any decision-relevant quantity.
expected_evidence: Public data with remeasurement cadence ≤ 5 years (FIA panels), bimonthly stumpage reports,
  annual disturbance products; published model families that disagree materially (FVS variants vs 3-PG-style
  process models vs empirical yield tables).
category: phenomenological
origin: anomaly_spawned
confidence: speculative
parent: Q-001
session: RS-20261127-how-should-frankenforestry-be
```

---

## Self-test
1. [x] Out of Scope names read-only siblings and no-code; hard to misread.
2. [x] Falsifier (a) and (b) are checkable from MOR_CASE in under an hour; both pre-checked.
3. [x] Scope bullets are each bound to a named pass below.
