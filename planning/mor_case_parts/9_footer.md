
## Owner Facts, Values, and Authorities

- The owner names the outcome as "the most productive use and money over the long term of forests" (E002): a
  long-horizon value objective, not a single-year harvest or a carbon-only objective.
- The owner names agents as the operators ("manage entire timberland companies and assets end to end
  autonomously", E002). The owner did not state an authority model for real-world actions; sibling plans use
  "agents prepare, humans authorize" (Part A).
- The owner names asupersync, the franken suite, FrankenSim and its materials database as the substrate, and
  franken_mining as the worked example (E002). The owner did not state that franken_mining's mistakes should be
  repeated or avoided; its repo state is recorded as fact (Part A).
- The owner asked for attention to free US and Canadian public data (E003); the owner did not name a first region.

## Assumptions Requiring Validation

| ID | Assumption | Why it matters | Evidence bearing on it |
|---|---|---|---|
| AS-01 | Published growth-and-yield models with free calibration data exist for at least one US or Canadian region at the fidelity a gym needs. | Without them the "bottom-up simulation" has no defensible core. | Part C (FVS variants, FIADB, TreeMap) |
| AS-02 | Free public price data (stumpage and delivered) are sufficient to calibrate a market model for at least one wood basket. | Market value drives most decisions. | Part C (TTPT, Louisiana, BC appraisal; no free delivered-log series) |
| AS-03 | The franken suite can be consumed at pinned versions without forcing a rewrite. | Loss item 4. | Part B (version drift, path-only FrankenSim, nightly), E005 |
| AS-04 | FrankenSim's owner accepts forestry material cards (wood, soil, fuels, bark, char) as matdb content under the current card-data-only rule. | "Expand FrankenSim's materials database" (E002). | Part B (Component contract v0; Rule 1; ratchet) |
| AS-05 | An agent gym over decades-long dynamics can be scored honestly within program time. | Loss item 1; outcomes resolve after years. | Part A (robotics lanes, chemistry registry), Part C |
| AS-06 | A geospatial substrate (CRS, polygons, rasters, point clouds) can be built or obtained without banned dependencies. | Forests are spatial; none exists in the suite. | Part B (no geo capability) |
| AS-07 | franken_accounting can carry forestry books (units, dimensions, depletion, consolidation) via a client-side pack. | End-to-end company management includes the books. | Part A (FA units are money/share/hour/each; no packs; RED status) |
| AS-08 | Licensing and confidentiality constraints (FIA coordinates, OGL-Canada, ODbL, GEE terms, OCAP) permit the data lane as a redistributable fixture set. | Loss item 5. | Part C |

## Pivotal Unknowns (neutral statement; no answer implied)

- **PU-1 Substrate and consumption.** Which suite crates are consumed at which pins, which are lifted, which are
  subprocesses, and what is built new (notably geospatial)? (AS-03, AS-06; Part B)
- **PU-2 Forest representation and growth.** What is the unit of forest state (individual tree, tree list, stand
  table, pixel, lidar segment, or a hybrid) and what growth, mortality and regeneration machinery runs on it, with
  what uncertainty over decades? (AS-01; Part C)
- **PU-3 The gym.** What is the unit of work of a timberland gym — a sequential environment step, a plan
  evaluation, an evidence purchase, a forecast registration, or something else — and how is performance scored
  without exploitation when truth arrives years later? (AS-05; Part A)
- **PU-4 Decisions, markets and value.** How are harvest scheduling, procurement and merchandising, mills, wood-
  basket markets, valuation and capital allocation represented and coupled? (AS-02; Part C)
- **PU-5 Wedge, data and pre-mortem.** Which first end-to-end journey (region, ownership type, decision loop)
  proves the system, with which data, licences and kill criteria? (AS-01, AS-02, AS-08)
- **PU-6 Risk, carbon and obligations.** How are fire, insects, disease, wind, ice and drought, carbon project
  accounting, regulation and certification represented honestly? (Part C)
- **PU-7 Agency and assurance.** What may an agent do autonomously, what needs human authority, and how does the
  system prove what an agent did and how well? (Part A)
- **PU-8 FrankenSim and matdb expansion.** What forestry content goes upstream as card data and oracle tests, what
  stays downstream, and how is the upstream rule honoured? (AS-04; Part B)

## Digest Corrections Recorded

- R5 states mining's Cargo.lock "contains no asupersync and no suite crate". True at committed HEAD; contradicted
  by the uncommitted working tree on 2026-11-27 (E005, E052, E179).
- R6's LANDFIRE freeze list (LF 2024) is superseded by an LF 2025 CONUS release on 2026-10-27 (E287 vs E258).

## Source Access

All sibling repos were read in place, read-only, at the commits above. External sources were re-fetched where Part C
says EXTERNAL; others are DIGEST or EXTERNAL-UNVERIFIED. No builds were run (E008).
