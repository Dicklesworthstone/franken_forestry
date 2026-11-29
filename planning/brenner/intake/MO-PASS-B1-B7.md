# Marching order: Brenner passes B1–B7 (Phases 3–4 merged per pass: propose → refuter-first test → self-attack)

Session `RS-20261127-how-should-frankenforestry-be`. Workspace
`~/projects/franken_forestry/planning/brenner`. Coordination mode: **ntm-inbox**. Do not register or
send Agent Mail, and never restart or repair it. Brenner operators in play: ◊ Paradox-Hunt, ✂ Exclusion-Test,
⊘ Level-Split, 𝓛 Recode, ⌂ Materialize, ⊞ Scale-Check, † Theory-Kill, and the forced third alternative.

## Your assignment

Find your pane (or subagent label) in the table and do only that pass. Write only your output file and your beads.

| Pane | Pass | Output file |
|---|---|---|
| cc_1 | B1 Substrate, consumption, FrankenSim/matdb expansion | `analyses/B1_substrate_consumption_and_frankensim.md` |
| cc_2 | B2 Forest representation, growth and inventory belief | `analyses/B2_forest_state_and_growth.md` |
| cc_3 | B3 The gym | `analyses/B3_gym.md` |
| cod_1 | B4 Decisions, markets and value | `analyses/B4_decisions_markets_value.md` |
| agy_1 | B5 Wedge, data and pre-mortem | `analyses/B5_wedge_data_premortem.md` |
| sub_6 | B6 Risk, carbon and obligations | `analyses/B6_risk_carbon_obligations.md` |
| sub_7 | B7 Agency, assurance and agent surface | `analyses/B7_agency_assurance_surface.md` |

### Pivotal questions

- **B1 — PQ-1/PQ-8 Substrate, consumption and FrankenSim expansion.** How exactly should FrankenForestry build on
  asupersync (0.7.0 current; mining HEAD links none while its working tree is linking 0.6.2; FA pins 0.5.0;
  frankenlife 0.6.2; frankensim's constellation pins 0.5.0 but resolves 0.6.2 and 0.7.0 — MOR_CASE E005, E053–E055,
  E098, E100–E114, E143–E144), the franken suite (fsqlite, frankenscipy, franken_numpy, frankenpandas,
  franken_networkx, frankentorch, fastmcp_rust …), FrankenSim (path-only, nightly, nothing above L2,
  card-data-plus-oracle-test rule until the Component contract reaches v1, enumeration ratchet — E136–E148) and
  franken_accounting (units/dimensions/consolidation gaps — E076–E082)? Decide the crate map (forestry-local vs
  upstream), consume / lift / subprocess / oracle per dependency, version-pin policy, how one asupersync `Cx` is
  reached, and LOC/scope budgets that learn from E057–E065. Decide the **geospatial substrate** (the suite has none —
  E120–E123): what to build (CRS subset, polygons and topology, rasters/COG, LAS/LAZ point clouds, GeoPackage,
  shapefile, parcel fabric), what to ask of the suite, and what to refuse. Decide the **matdb expansion**: which
  forestry cards go upstream as card data + oracle tests (wood species green and 12% strength completion, Mp/SG
  bases, bark, char and pyrolysis, kiln schedules on fs-porous, soil van Genuchten sets, fuels, pulp fibre, basic
  density and carbon fraction), what is non-physics and stays downstream (allometry, growth models, prices), and the
  schema asks (moisture-basis axis, SG basis, population variability, categorical claims, spatial observations).
  Check the crate-name prefix (`fforest-`, `ffor-`, others) against crates.io and the suite.
- **B2 — PQ-2 Forest state, growth and inventory belief.** What is the unit of forest state? Candidates include an
  individual-tree list per plot or stand (FVS-style), whole-stand yield tables, diameter-class matrices, 30 m pixels
  with imputed tree lists (TreeMap 2023), lidar individual-tree segments, a process-based carbon/water model (3-PG
  style), or a hybrid multi-resolution belief ledger. What growth, mortality, regeneration and climate-response
  machinery runs on it — port FVS variant equations to Rust as an oracle-checked lift, run FVS as a subprocess
  oracle, fit own models to FIADB remeasurements, or process-based? How is inventory uncertainty represented and
  assimilated over decades (cruise plots, FIA, lidar, harvest scale tickets as a measurement of removed volume),
  how do stems become logs (taper, stem form, defect), how does state map to the model project's `Claim` (support,
  additivity, evidence class), and what does it cost (Fermi: trees × years × ensemble members × stands)? Use
  loblolly pine (FVS-SN) and Douglas-fir (FVS-PN/WC, ORGANON) as the test cases.
- **B3 — PQ-3 The gym.** Unlike chemistry, whose decisions are a one-step bandit (E091–E092), forestry looks
  genuinely sequential: stand state carries across years, actions (plant, thin, fertilize, harvest) change future
  dynamics, and outcomes arrive decades later — but that must be tested, not assumed. What is the unit of work and
  the environment contract? Candidates include (A) a VecEnv with annual or event steps at stand, ownership and
  company scales (robotics E-1…E-9, E083–E090); (B) plan evaluation: submit a multi-decade policy or schedule,
  simulated in sealed worlds; (C) evidence purchase (buy a cruise, lidar flight or market survey); (D) forecast
  registration scored against real public data as it arrives; and a forced third alternative. Specify observation
  and action spaces per scale; time-step semantics; discounting in physical time; termination vs truncation for an
  infinite-horizon problem (Faustmann LEV is infinite-horizon); sealed truth worlds and misspecification families
  (mining's sealed-truth generator and WorldCondition, Part A); baselines (status quo, Faustmann-optimal stand
  policy, regional rules of thumb); requirements vs rewards; discovery and confirmation lanes (α_i = α/[i(i+1)]);
  exploitation detectors (growth-model artefacts, price-model arbitrage, ignoring disturbance tails); budgets and
  determinism; competing agents in one wood basket; the agent surface; and how an agent manages a whole company
  inside the gym (a hierarchy of environments?).
- **B4 — PQ-4 Decisions, markets and value.** How are the economic decision problems represented and coupled:
  silvicultural regimes; harvest scheduling (Model I/II LP/MIP, adjacency and green-up, spatial blocks,
  stochastic/robust variants); procurement and log merchandising (bucking against mill specs and prices, haul,
  contract forms: stumpage lump sum, pay-as-cut, delivered, cost-plus — E205–E213); logging and haul systems (crew
  capacity, seasonality, weather); mills (sawmill recovery, kiln via FrankenSim fs-porous, OSB, pulp — the report's
  worked mill models E214–E228); the wood-basket market (spatial competition, hedonic stumpage, partial equilibrium
  vs agent-based mills, price reports as observations); valuation (Faustmann LEV, DCF, appraisal approaches,
  comparable sales); capital allocation (acquisitions, dispositions, HBU, carbon). Which solvers exist in the suite
  or FrankenSim (fs-opt, frankenscipy …) and which must be built? What are the mining analogues (Pushback's
  PlanCertificate, Helm DecisionCards, Crucible) and where do they break? Work FS-1's economics end to end.
- **B5 — PQ-5 Wedge, data and pre-mortem.** Which first end-to-end journey proves the system: FS-1, FS-2, FS-3, or a
  smaller wedge (one wood basket; one FIA evaluation; "inventory → growth → one thinning decision → registered
  forecast")? What data feeds calibration and validation (MOR_CASE Part C, E249–E294): licences, confidentiality
  (FIA perturbed coordinates), at-risk sources (FIA restructuring, aerial-survey collapse), paywalled-only series
  (delivered prices, Timber Mart-South) and free proxies; minimum validation corpus. Build order with what is
  reachable at 6, 12 and 24 months; kill criteria; gate arithmetic computed up front (the model project computed
  gates after the fact — E066–E072). Pre-mortem: assume 18 months later the program failed; give the five most likely
  causes and the earliest observable signal of each.
- **B6 — PQ-6 Risk, carbon and obligations.** Fire (burn probability, spread, fuels from LANDFIRE, FrankenSim
  charring and wind carriers), insects and disease (and why absence of a damage polygon ≠ no damage), wind, ice and
  hurricanes, drought; correlated losses and insurance; carbon (IFM baselines, additionality, leakage, buffer
  pools, permanence, reversals, registries and protocols — a counterfactual quantity); regulation (state forest-
  practices acts, BMPs and SMZs, ESA, Clean Water Act silviculture exemption, BC FRPA, reforestation obligations),
  certification (SFI, FSC, PEFC), Indigenous rights and consultation in Canada, OCAP. How each is represented
  honestly in claims and guards, and which quantities are Indeterminate by design.
- **B7 — PQ-7 Agency, assurance and the agent surface.** What may an agent do without human authority in simulation
  and in reality; the authority-token model; the agent surface (CLI, MCP, robot-docs, verbs, envelopes, errors that
  teach the next command); proof of what an agent did and how well (forecast ledger by author, scorecards); field-
  operation interfaces (crews, contractors, scale tickets, telematics); conflicts of interest and material non-public
  information for listed REITs; quarantine of uploads; an agent-ergonomics gate analogous to mining's GATE-ROBOT-01;
  and how a company is run "end to end" by a chain of delegated agents (portfolio → region → procurement) with
  accountability that decomposes.

## Read first (all)

1. `intake/question_of_record.md` (this workspace), including the flagship tasks FS-1, FS-2, FS-3.
2. `~/projects/franken_forestry/MOR_CASE.md` — the neutral case file. Cite its E### IDs.
3. The digests relevant to your pass in `~/projects/franken_forestry/planning/research/`:
   R1 (mining cross-cutting architecture), R2 (mining subsystems and forestry analogues), R3 (FrankenSim and matdb),
   R4 (franken_accounting and a forestry pack), R5 (asupersync and suite), R6 (free public data). Digests are
   secondary and have known errors (MOR_CASE "Digest Corrections"); verify load-bearing facts in primary sources.
4. Primary sources as needed (read-only): `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`
   (811 KB — grep and read ranges, never whole), the mining repo, `~/projects/frankensim` (plan,
   `docs/MATURITY_LEVELS.md`, `AGENTS.md`, `crates/*/CONTRACT.md`, `data/matdb/`), `~/projects/asupersync`,
   `~/projects/franken_accounting`, `~/projects/franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md`
   §23–§24, `~/projects/franken_chemistry/planning/brenner/analyses/` (a same-day sibling session; a
   precedent, not an authority), and the owner's domain documents
   `~/projects/franken_forestry/deep_research_prompt.md` and `deep-research-result-chatgpt.md`.
   Never read a file over 1 MiB whole.

## Procedure

1. **Propose** at least four competing hypotheses (candidate designs or answers) for your pivotal question. One must
   be the status-quo or simplest baseline (for example "copy the mining design" or "use the incumbent tool"). One
   must be a **forced third alternative** outside the obvious binary, labelled `origin: third_alternative`. For each
   give: claim · mechanism · sharp falsifier · expected evidence · cheapest discriminating test.
2. **File beads** from this workspace directory (`cd ~/projects/franken_forestry/planning/brenner`):
   `br create "H-B<n>-<letter>: <one line>" --type=task --labels=hypothesis,pass-B<n> --priority=2 --external-ref=H-B<n>-<letter> --description="claim: ...\nmechanism: ...\nfalsifier: ...\nexpected_evidence: ...\ncategory: design\norigin: proposed|third_alternative\nconfidence: speculative|low|medium|high\nstate: active\nparent: Q-001"`.
   If `br` fails (lock contention is possible with several writers), wait 20 s and retry twice; then record the
   failure in your output file and continue. Never try to repair the database.
3. **Test, refuter-first.** Try to kill each hypothesis with evidence from code, data and documents before gathering
   support. Cite `path:line`, or the command you ran and its output. Bounded executions are encouraged (shell, `rg`,
   `jq`, small Python scripts under `deliverables/scripts/` with `python3 -I`). **Do not run cargo builds** — the
   build host is heavily loaded (E008). Literature you cannot verify locally is marked **[U]**. Never invent a
   citation, number or result. A Fermi estimate shows its inputs.
4. **Self-attack.** Argue against the hypothesis you currently favour. Name the observation that would make you
   abandon it.
5. **Verdict table**: KILL / DOWNGRADE / SURVIVE (amended), one row per hypothesis, with its role in the final design.
   Update each bead's description to `state: killed|downgraded|survived` and its confidence (`br update <id> --description=...`).
6. **Recommended design**, as concrete as a plan section: data structures, crate or module boundaries, interfaces,
   invariants; claims labelled FACT (verified, cited), DESIGN (proposed), HYPOTHESIS (testable), TARGET (measurable
   goal) and OPEN (unresolved, each with a fail-closed default); bets, each with a falsifier and the milestone where
   it is tested; gates and kill criteria with their arithmetic stated up front.
7. **Flagship check.** How your answer serves FS-1, FS-2 and FS-3. Re-check falsifier (b) for your domain: which
   decisive quantities have, or lack, a published quantitative model and free data.
8. **Plan-ready summary** (last section, ≤ 60 lines): the crates, types, verbs, gates, kill criteria and OPEN items
   your pass contributes, so the plan author can integrate without rereading the whole file.

## Output file format

Start with a header table (pass, pane, pivotal question, inputs read, commits checked, beads filed, label legend),
then sections: 0 Verdict (one screen) · 1 The paradox in your terms · 2 Hypotheses · 3 Tests, refuter-first ·
4 Self-attack · 5 Verdicts and bead updates · 6 Recommended design · 7 Flagship check · 8 Plan-ready summary.
Typical length 400–800 lines. Write decisions, not essays. When finished, print exactly one line to your pane:
`DONE B<n> analyses/<file> beads=<ids>`.
