# Idea Wizard 30 → 5 → 15: FrankenForestry

- **Date:** 2026-11-28
- **Method:** idea-wizard, Phases 2 and 3, run against FrankenForestry as it should be designed. No code exists yet (E004, E125).
  - Phase 2, verbatim: "Come up with your very best ideas for improving this project to make it more robust, reliable, performant, intuitive, user-friendly, ergonomic, useful, compelling, etc. while still being obviously accretive and pragmatic. Come up with 30 ideas and then really think through each idea carefully, how it would work, how users are likely to perceive it, how we would implement it, etc; then winnow that list down to your VERY best 5 ideas. Explain each of the 5 ideas in order from best to worst and give your full, detailed rationale and justification for how and why it would make the project obviously better and why you're confident of that assessment."
  - Phase 3, verbatim: "ok and your next best 10 and why".
- **"Users"** means two groups. The first is the AI agents that operate timberland assets and companies. The second is the humans who authorize, audit and invest: foresters, procurement and mill managers, CFO and tax staff, LPs, regulators and certifiers.
- **Selection bar:** an idea must be obviously accretive and pragmatic. It must also attack the paradox in the question of record: a fast gym is exploitable, an honest gym is too slow. Ideas that only look impressive were marked down.
- **Inputs read:**
  - `MOR_CASE.md`: all of Parts A–C, the decision contract, assumptions AS-01…08 and pivotal unknowns PU-1…8. Evidence is cited by E-ID.
  - `planning/brenner/intake/question_of_record.md`: the paradox, H-000, and flagship tasks FS-1, FS-2 and FS-3.
  - The research digests in `planning/research/`:
    - R1 §0, §9, §11.3 and §15;
    - R2 §0, §3, §4, §5 (read closely) and §6;
    - R3 §0 and §11;
    - R4 §0 and §8–§11;
    - R5 §0, §2.11, §5 and §7;
    - R6 §0, §1.1, §1.11–§1.15 and §2–§5 (read closely).
  - The owner's documents:
    - `deep_research_prompt.md` §23;
    - `deep-research-result-chatgpt.md`, specifically "Biology is the first manufacturing process", "Physical risk, insurance and alternative use", the regulation section, and lines 647–852 (AI opportunities, ranked opportunities and conclusions).
  - **Not read, deliberately:** `planning/brenner/analyses/`. These ideas were produced without reference to those passes.
- **Labels.** Each crate name, verb, threshold and gate below is a DESIGN or TARGET proposal, not a fact about any repository. Crates use the prefix `fforest-` and the binary is `fforest`; both still need a naming ADR checked against crates.io (R1 §15.3 item 10).
  - "FACT[U]" marks a fact this pass did not verify.
  - Report figures are REPORT-grade (unverified; MOR_CASE Part C limitations).
- **Citations.** `R6:141` means line 141 of the R6 digest (DIGEST-grade). `report:201` means line 201 of `deep-research-result-chatgpt.md` (REPORT-grade).

---

## 1. All 30 ideas

Each idea has a note covering how it works, how users would perceive it, and how it would be implemented, followed by a verdict. "→ #n" gives the idea's rank in the final 15. "merged into #n" means the idea became one mechanism inside a ranked idea.

**I-01. Truth-family sealed worlds.** The hidden truth of a gym world is drawn from a declared family of growth, treatment-response, price, disturbance and measurement models, and the confirmation draw differs from the model the agent can query. A policy is scored for each family member and in aggregate across the family, so a policy that exploits one simulator's blind spot is exposed. Agents see a harder but fairer test; LPs see a robustness claim they can believe. Implementation: `fforest-truth` (family registry, `SealedTruth<T>`, `SealKey`), lifting the sealing technique from mining (E043, E044).
*Verdict: KEEP → #1. It resolves half the paradox (H-000).*

**I-02. Remeasurement court for model admission.** A growth or mortality model joins a truth family only after it predicts held-out FIA remeasured plot pairs, by region, forest type and stand origin, inside declared bands, with EVALIDs handled correctly (E252, E254). This keeps the family "plausibly wrong", not "arbitrarily wrong". Foresters already ask the court's question: "How does modeled growth compare with remeasurement?" (E241). Implementation: a court harness over frozen FIADB SQLite snapshots.
*Verdict: merged into #1. Without it a truth family is arbitrary.*

**I-03. Discovery and confirmation lanes with α-spending.** Agents iterate freely in discovery worlds. A claim that "policy P beats the baseline" needs a committed submission to sealed confirmation worlds under α_i = α/[i(i+1)], and returns a receipt. Researchers keep a fast loop, and the promotion claim stays honest. Implementation: borrowed from the robotics Arena (E088, E089).
*Verdict: merged into #1. Fourteen null submissions give a 51% false-promotion chance without it.*

**I-04. Paired common-random-number (CRN) scoring against a frozen baseline library.** Every agent run is paired with baseline policies on the identical world, truth member and keyed random streams. The baselines are do-nothing, a textbook regime, Faustmann rotation, an even-flow LP schedule and, in pilots, the incumbent's own plan. The score is the paired difference. Agents get a low-variance signal, and humans get "beat the forester's plan by $X/acre on the same weather and prices". Implementation: `fforest-baseline` and `fforest-arena::paired`, on Philox streams keyed by logical identity (E173).
*Verdict: KEEP → #2.*

**I-05. Value-attribution waterfall.** A paired NPV difference is decomposed exactly into harvest timing, merchandising and product-class upgrade, market timing, cost and logistics, disturbance loss avoided, rights and land, and finance and tax. Because both arms see the same price path, a market rally can never be booked as skill, which is the report's scanner-during-a-rally trap (E245). CFOs and LPs see where value came from. Implementation: `fforest-attrib`, an LMDI-style decomposition with an exact-sum property test (R2 §4).
*Verdict: merged into #2.*

**I-06. Successor-value terminal mark.** At the horizon, the sealed harness values the forest left behind. It runs the truth member forward under a fixed, competent successor policy for one rotation, adds the bare-land LEV, and deducts the liabilities of outstanding obligations. Agents can then neither liquidate at the end nor game a valuer they can query. Implementation: `fforest-mark`, run only inside the harness.
*Verdict: KEEP → #3. Truncation must bootstrap a continuation value (E085).*

**I-07. Biological-capital roll-forward ledger and liquidation lint.** For each stand, age class and product class, the ledger enforces opening + growth − mortality − harvest ± remeasurement = closing as a conservation guard (E211). Each period's cash is split into sustainable yield and inventory drawdown, and the report's quality-of-earnings red flags (E237) are raised automatically. LPs get the question they most want answered: "is this yield or liquidation?" Implementation: `fforest-inventory`, using the same identity as the FA pack's Part 20 control (R4 §8).
*Verdict: merged into #3.*

**I-08. Live public-resolver forecast tape.** Agents, models and humans register distributional forecasts before public data resolves them, and are scored with proper rules by author. The resolvers are TTPT bimonthly stumpage, PPI WPU0811, LANDFIRE and MTBS annual disturbance, FIA annual panels and AD/CVD finals. This is the only route by which a forest claim earns real-world calibration within program time. Implementation: `fforest-tape` plus resolver adapters, with the clock started at M0.
*Verdict: KEEP → #4. It is the other half of H-000.*

**I-09. Shadow bidder on public timber sales.** For each advertised WA DNR trust sale and BCTS tender, the agent registers the winning bid it predicts and the bid it would recommend under a declared buyer profile. The published results score it monthly (R6:141, R6:232). The government appraisal is a built-in human reference forecaster. Procurement managers see the report's "timber-bid optimizer" (E243) tested on real auctions at zero cost.
*Verdict: merged into #4. It is the tape's fastest decision-bearing family.*

**I-10. Hindcast replay lane.** The gym replays 1990–2026 history (FIA panels, TTPT, MTBS, HURDAT2, mill closures) as an "as-known-at" environment with availability-time stamps (E030). It is cheap and deep, but LLM agents memorized much of that history in pretraining (the 2021 lumber spike, Hurricane Michael), so their hindcast scores are contaminated.
*Verdict: FOLD. Hindcasts are used for model admission in #1 and never to score LLM agents. The tape in #4 is forward-only for that reason.*

**I-11. The Operating Plan as the unit of action.** At each decision epoch an agent submits a typed `OperatingPlan` containing stand-class prescriptions, a harvest and sale program, trigger rules and envelopes. A deterministic executor runs the plan until the next epoch or an interrupting event, which makes the process semi-Markov with Δt-aware discounting (E086). Thirty FS-1 years come to roughly 30–60 agent calls, not 10⁵ micro-actions, and foresters can read and diff the plans. Implementation: `fforest-plan` and `fforest-exec`.
*Verdict: KEEP → #5.*

**I-12. Earned-autonomy ledger, mandate cards and standing delegations.** A human principal writes a typed mandate (objectives, risk limits, carbon and certification stance) and authorizes plans as standing delegations with envelopes. The autonomy level an agent is eligible for in each decision class is computed from its confirmation receipts and real tape calibration, and is always granted by a human. This answers the owner's "autonomously" without discarding "humans authorize" (E041).
*Verdict: merged into #5. The plan is also the authority artifact.*

**I-13. Validity-box tripwire.** Every growth, response, recovery and price card has a validity box, and the executor counts stand-years that fall outside it. Value earned out of domain is reported as `indeterminate` and excluded from qualification. This blocks "drive stands to where the model extrapolates kindly", the specific exploit the paradox names. Implementation: `fforest-validity`, with refusal semantics lifted from `wood_moisture.rs` (E165).
*Verdict: KEEP → #6.*

**I-14. Should-not-matter perturbation detectors.** Winning policies are re-run under changes that should not matter: epoch length, stand-ID permutation, mirrored geography, unit relabelling, horizon ±3 years, and a swap of truth member. Flags are set on sensitivity, and planted exploits must be caught (E090).
*Verdict: merged into #6.*

**I-15. Priced partial observability.** Agents never see truth. They buy cruises, lidar, check-scales, plot remeasurements and aerial surveys, each with a registered error model, a cost and the real coverage gaps (the post-2024 IDS undercount, the GEDI latitude limit; E270, E271), and the value of information (VOI) is computed. Information becomes a real money decision, as it is for owners.
*Verdict: KEEP → #7.*

**I-16. Cruise → scale → mill reconciliation as the truth signal.** Cruise bias, breakage and merchandising loss, and scale bias are estimated jointly across harvest units. A bias registry records `confounds_with` and `separating_measurement` and drives typed non-identifiability refusals (E044; R2 §6 item 1). It is also the fastest real-world resolver in operations, because harvest units close in weeks.
*Verdict: merged into #7.*

**I-17. Correlated catastrophe scenario index.** Each world has one shared index of hurricane, fire, insect, ice and drought events. Each event propagates the report's eight correlated effects, from timber loss and road flooding through the salvage glut to the later supply cut (E216). Every module reads the same draws. Agents then cannot learn that disasters are independent, and salvage becomes a timed decision.
*Verdict: KEEP → #8.*

**I-18. Wood-basket market kernel.** Mills from the free mill universe (E262) have three capacity levels, residue outlets, haul-bounded procurement (E230), contractor and truck capacity (E215), and entry and exit events. Stumpage emerges from competition and can decouple from lumber (E231). An "outlet concentration" KPI is computed for each stand.
*Verdict: KEEP → #9. Local market structure drives money (report:823).*

**I-19. Compatible rights-bundle land model with three carbon numbers.** A parcel is a bundle of rights (timber, carbon, easement, HBU, lease, mineral, tower) with a compatibility matrix. Value is the highest NPV among compatible bundles, and additive stacking is a typed refusal (report:201). Carbon carries baseline, project and leakage/buffer as separate claims, and `carbon_verification_claim` is hard-wired false.
*Verdict: KEEP → #10.*

**I-20. Agent briefs and `why`/`whatif` verbs.** A token-budgeted, cited `brief` for each stand, tract, wood basket or portfolio, with knowledge states and `next_actions`. `why` returns provenance. `whatif` forks the world on common random numbers and returns a DecisionCard that includes "do nothing" and "buy information first". This is the agent-legibility surface the owner asked for.
*Verdict: KEEP → #11.*

**I-21. Measurand-typed volumes and basis.** Green versus oven-dry tons, wet versus dry moisture basis, inside versus outside bark, merchantability spec version, and cubic volume versus board feet by log rule. A log-rule conversion is a size-dependent mapping claim, never a constant (E191, E217, E234). Errors arrive as typed refusals with fixes.
*Verdict: KEEP → #12. The owner demanded it verbatim.*

**I-22. Grounded analog worlds on a stand-graph runtime.** Worlds are built offline from TreeMap, SSURGO, LANDFIRE, 3DEP, VRI/RESULTS and mill-universe data, then anonymized ("Analog-GulfSouth-A"). At runtime the forest is a graph of stand polygons and roads; rasters appear only at ingest. That shrinks the missing geospatial substrate (E120, E122) to a small `fforest-geo`. Licence taint propagates to exports.
*Verdict: KEEP → #13.*

**I-23. Stem-to-board value chain and FrankenSim cards.** The chain runs tree list → stem geometry → bucking DP → destination → mill recovery card → grade mix → price. Upstream contributions are limited to what FrankenSim's current rules allow: card data plus oracle tests (E139), such as green-condition strength and a kiln description on `fs-porous`.
*Verdict: KEEP → #14. It links the forest to the industry's top lever (E248).*

**I-24. After-tax, entity-aware scoring through the FA pack.** For FS-3, score in after-tax, per-share terms, covering REIT/TRS placement, §631, depletion pools and internal transfers at market (E241). Use an exact local ledger until the FA bridge is ready.
*Verdict: KEEP → #15.*

**I-25. Regulatory RequirementSet compiler.** Compile SMZ and riparian rules, ESA habitat, Oregon Private Forest Accord rules, BC FRPA/RESULTS, AAC and adjacency/green-up into hard constraints with evidence-state outputs (never "compliant"; R2 §6 items 10 and 20).
*Verdict: FOLD into #5 as plan-admission guards. Start with FS-1 SMZ and RCW and defer the full compiler to FS-2. It is valuable but jurisdiction-heavy.*

**I-26. Century-scale obligation ledger.** Durable duties keyed to the domain clock that run with the land: reforestation, free-growing (RESULTS), carbon permanence, easements, supply contracts and covenants.
*Verdict: FOLD into #3 (liabilities in the terminal mark) and #10 (encumbrances). It is not separately rankable.*

**I-27. Stand-cohort struct-of-arrays kernel with a throughput gate.** Synchronous kernels over struct-of-arrays state, keyed Philox, and fixed-order reductions. asupersync orchestrates the replicates but never runs inner loops (R5 §2.11), and certified surrogate lanes cover long continuations (E134).
*Verdict: FOLD. This is the engineering constraint that makes #1–#3 affordable, so it is stated as a gate there.*

**I-28. Multi-agent wood-basket tournament.** Different agents run competing mills and landowners, and stumpage emerges between them. The idea is compelling, but the dynamics are unstable and the scores are hard to attribute.
*Verdict: DROP for now. Scripted mill agents come first, in #9, and a tournament lane follows only after #2's scoring is trusted.*

**I-29. VecEnv/RL training core.** A Gymnasium-style `step()` would be the gym's core interface. Forestry, unlike chemistry (E092), does have state between decisions, so the step rules E-1 to E-9 apply (E084). But per-step RL on one simulator is exactly the exploit path, and LLM agents work through plans.
*Verdict: DROP as the core. Ship a `fforest-gymnasium` annex over #5's executor.*

**I-30. Public timberland-issuer track record.** Score listed timber REITs' published harvest-volume and price guidance as forecasts registered in advance, using mining's #1 idea (R2 §3). Real-entity hazards apply (E284), and R2 §6 item 24 never checked how much stand-level data issuers publish.
*Verdict: DROP as a lane. Keep it as an optional human-author reference family on the tape in #4.*

---

## 2. The best five, from best to worst

The five fit together. #1 makes simulated truth hard to exploit. #2 makes every score comparable and strips out luck. #3 closes the finite-horizon loophole that any 30-year gym has. #4 brings in real truth from public data as soon as it is published. #5 makes the whole loop usable by LLM agents and turns it into the artifact a human actually authorizes. Each one stands alone, and together they are the "hidden mechanism" that the paradox in the question of record asks for.

### #1. Truth-family sealed worlds, admitted by a remeasurement court and scored in separate discovery and confirmation lanes (I-01 + I-02 + I-03)

**The problem it solves.** The question of record states the failure plainly. "The agent manages better" can mean "the agent found the model's blind spot", because FrankenSim holds no capability above L2 (E136) and every growth and price model is Estimated at best (E133). Robotics has measured the effect: a planted contact-model shortcut granted "41% more traction" (E090). In forestry the same failure would take the form "fertilize everything", because one plantation response curve would be extrapolated kindly.

**Mechanism.**
1. **A world's sealed truth is a tuple of members, one per axis.** Each axis has a registered family in `registries/truth_families.toml`. For FS-1:
   - **G (growth and mortality):**
     - an FVS-SN tree-list member, run as a subprocess;
     - a member built from published plantation yield equations (PMRC/FMRC "equations only"; R6 §3);
     - a 3-PG-style process member with a climate modifier;
     - seeded perturbations on each: site-index bias, mortality-hazard multipliers, slow non-stationary drift.
   - **R (treatment response to site prep, herbicide, fertilization and genetics):** the widest axis, because the evidence is weakest here. The report itself says response "varies by site and treatment; it cannot be assumed for every tract" (report:83). FVS-SN "is weak for intensively managed loblolly plantations" (E256), and PTAEDA4 is proprietary (E283). R members are Elicited or Transferred response bands.
   - **P (price):**
     - a regime-switching stumpage process fitted to TTPT;
     - a member in which lumber and stumpage decouple (E231);
     - tariff-layer members (E268, E290–E292).
   - **D (disturbance):** hurricane, fire and bark-beetle regimes (feeding #8).
   - **M (measurement):** cruise and lidar error models (feeding #7).
   - **K (market structure):** mill entry and exit hazards (feeding #9).
2. **The remeasurement court sets each family's width.** A G or R member is admitted only after it predicts held-out FIADB remeasured plot pairs, by state, forest type and stand origin (planted versus natural), within declared bias and coverage bands. The court computes from frozen EVALID sets and never sums raw tree rows across evaluations (E252, E254). P members must reproduce held-out TTPT moments, and D members must reproduce held-out MTBS and LCMS rates. Every admission record is a Claim with its n, region and validity box. A family therefore means "every model consistent with the public evidence, disagreeing wherever the evidence is silent". It is plausibly wrong, not arbitrarily wrong.
3. **Three world conditions, as in mining's `WorldCondition` (E044):**
   - `CorrectlySpecified`: truth equals the advisor model. This measures the price of robustness and the false-alarm rate.
   - `Misspecified(axis, member)`.
   - `IdentifiabilityProbe`: confounded biases where the correct move is a typed refusal or a purchase of the separating measurement.
4. **Two lanes.**
   - **Discovery** (`fforest arena discover`): open seeds. The family list and member descriptions are visible, but the draws are not. The advisor model can be queried. This is where agents learn.
   - **Confirmation** (`fforest arena qualify --commit <plan-digest>`): a separate daemon, `fforestd-arena`, is the only holder of `SealKey`. Submission i is committed and hashed first, then spends α_i = α/[i(i+1)] from the campaign's α-ledger, so the total never exceeds α (E089). It draws fresh seed clusters that are never reused and returns only a receipt containing the `truth_commitment` digest (E088).
5. **Scoring** (with #2): each member reports its own paired ΔNPV/acre against the best baseline. The headline score is the lower quartile across members, never the mean alone. A third number is the price of robustness: how much the policy gives up in `CorrectlySpecified` worlds against a policy tuned to the advisor.

**Why users will value it.**
- **Agents** get a fast discovery loop and an unambiguous definition of "qualified".
- **LPs, CFOs and certifiers** get a sentence they can rely on: "Policy P beat the best status-quo baseline in 7 of 8 court-admitted truth members, lower-quartile +$41/acre, with receipt R-0193." That replaces "our model says".
- **Researchers** get a model-disagreement map as a by-product: the stand states and decisions on which court-admitted members disagree most. That map is exactly where new data has the highest VOI, so it directs the data lane (#13) and the measurement purchases (#7).

**Implementation sketch.**
- `fforest-truth`: `TruthFamily`, `TruthMember{id, axis, card, admission}`, `SealedTruth<T>`, `SealKey`. Two `compile_fail` doctests: one for reading the private field, one for forging the key (E044).
- `fforest-court`: the court harness over FIADB SQLite snapshots. Its verb is `fforest court admit --member … --evalid-set … --holdout …`, and it emits an `AdmissionRecord`.
- `fforest-gen`: builds worlds under each condition.
- `fforest-arena` and `fforestd-arena`: the lanes, the α-ledger, receipts, and `GATE-GEN-01` ("a test that reads truth outside the harness fails CI").
- FVS runs out of process (subprocess posture; E034). Its source comes from open-fvs, its binaries are Windows-first, and its licence text is unconfirmed (E256, E286). One reduced-lane native member, certified against FVS, keeps throughput up (D7 "reduced fidelity is a lane", E134).

**Compute budget (DERIVATION from ASSUMED inputs; a TARGET).** One FS-1 confirmation sweep has these inputs:
- about 2,000 stands at about 50 acres each;
- 60 simulated years: the 30-year horizon plus a 30-year continuation for #3;
- 8 members;
- 200 seeds;
- 5 arms (the agent plus 4 baselines).

That comes to 9.6 × 10⁸ stand-years.
- **Stand-level lane:** at an assumed ~1 µs per stand-year, about 16 CPU-minutes.
- **Tree-list lane:** at an assumed ~100 µs, about 27 CPU-hours, or about 45 minutes across 36 cores (E008).

`GATE-PERF-01` should measure this and, before M1 opens, decide which lane confirmation uses. The kernel follows I-27: struct-of-arrays state, keyed Philox, fixed-order reductions, and asupersync for orchestration only (R5 §2.11).

**Risks.**
1. **Family width.** Too narrow gives false confidence; too wide makes everything `indeterminate` and teaches paralysis. The court ties width to data, and the price-of-robustness number exposes over-conservatism.
2. **FVS licence and build.** Mitigated by the subprocess posture and a native reduced member.
3. **FIA cadence under the 2026 restructuring** (E269). Mitigation: snapshot the FIADB state SQLites now (R6 §5).
4. **Compute multiplies.** Mitigated by the gate and certified surrogates.
5. **"Sealed" stays honest only if the daemon boundary is real.** The key must never be reachable from MCP, mirroring how mining's HumanAuthorityToken mint is kept off MCP (E041).

**Falsifiers. Any one of these means the idea was wrong.**
- **F1 (from H-000).** In a majority of planted cases, policies that pass confirmation under family F lose to the best baseline once F is widened by one more court-admitted member class. The family is not buying transfer.
- **F2.** For FS-1, the court cannot admit two G or R members whose decision-relevant outputs differ materially: optimal rotation within 2 years and stand NPV within 3% for every member. The family then costs compute and adds no robustness, so collapse to one calibrated member plus #6.
- **F3.** The rank correlation of tested policies across members exceeds 0.95. Same conclusion as F2.

**Why I am confident.**
- Every exploit documented in the sibling plans is a single-model exploit (E090).
- The statistics are already worked out (E088, E089).
- The sealing technique already exists in code (E044).
- Forestry has an unusually good court: a probability-sampled, remeasured national plot network that is free and public-domain (E252). That is the ingredient other domains lack.
- The idea fails cheaply. If F2 or F3 fires, it degrades to a single calibrated model, which the program would have built anyway.

**Evidence.** H-000, E043, E044, E088, E089, E090, E133, E134, E136, E231, E249, E252, E254, E256, E269, E283, E286; report:83; R6 §3, §5.

### #2. Paired common-random-number scoring against a frozen baseline library, with an exact value-attribution waterfall (I-04 + I-05)

**The problem it solves.** Over thirty simulated years, an agent's NPV is dominated by things it did not choose: the price path, the hurricane year, the mill that closed. Two agents scored on different draws cannot be compared without enormous sample sizes. An agent scored without a baseline cannot be interpreted at all. The owner's brief asks for exactly this separation: validate "without confusing commodity-price changes, product mix, or shifts in operating conditions with benefits from the technology" (E194). The report names the failure: "a scanner project installed during a lumber-price rally will be credited for market improvement" (E245).

**Mechanism.**
1. **Common random numbers.** Every exogenous draw comes from Philox streams keyed by logical identity (world, truth member, stand, year, process). The pattern is `fs-rand`'s, already lifted by mining (E173). A hurricane in year 17 therefore follows the same track in every arm. Whether it flattens stand 412 depends on what that arm did with stand 412, so exposure counts as a decision and luck does not.
2. **The baseline library** lives in `registries/baselines.toml`. Each baseline is a frozen, versioned `OperatingPlan` (#5) with a digest, run by the same executor:
   - **B0, do nothing.** Grow the stands, and do only the reforestation that obligations require.
   - **B1, the textbook regime** (ASSUMED and labelled as such).
     - FS-1: plant, control competition at establishment, thin once in the high teens, clear-cut at about 25–28, and sell lump-sum stumpage (report:83; E207).
     - FS-2: a 35–50-year rotation (report:83).
   - **B2, Faustmann/LEV rotation per stand.** Computed under the advisor model with a stated price-expectation Claim (E186, E206).
   - **B3, an even-flow Model I LP schedule** with adjacency and green-up constraints. The Model I/II formulation is a compendium gap R2 §4 names.
   - **B4, the incumbent's plan.** In pilots, the owner's actual plan, lifted into an `OperatingPlan`.
   - **B5, a myopic price-chaser.** It harvests merchantable stands when stumpage exceeds its trailing mean by 1σ. This is the naive agent every policy must beat.
3. **The clairvoyant bound C** is the hindsight-optimal plan on the realized truth: a stand-level dynamic program over harvest timing under the realized prices. It is an upper bound, not a target. It supplies the normalizing scale (E087) for the headline ratio: **share of available value captured** = (agent − best baseline) / (C − best baseline).
4. **Statistics.**
   - The score for each world is the paired difference ΔNPV/acre.
   - Discovery reports anytime-valid confidence sequences.
   - Confirmation uses a fixed n (ADR-ARENA: "anytime-valid or fixed-n, never both"; E087).
   - Each truth member reports separately (#1).
5. **The attribution waterfall** decomposes ΔNPV exactly into harvest timing, merchandising and product-class upgrade, sale timing and format on the shared price path, cost and logistics, disturbance exposure, rights and land (HBU, carbon), and finance and tax.
   - Method: Shapley over at most 7 factors, which is 128 counterfactual replays and affordable on the stand-level lane. A declared sequential-substitution order is the fallback.
   - Money is held in exact integer cents, so the components sum to the total exactly. This is LMDI's exactness property (R2 §4).
   - The report's lever ranking (E248) becomes a hypothesis the gym can test, rather than an opinion.

**Why users will value it.**
- **Human principals** get a comparator they already understand, "the textbook regime" or "your current plan", and a waterfall that says *why*. For example: "+$63/acre, of which +$41 came from thinning timing and merchandising, +$9 from sale format, and −$4 from extra haul."
- **Agents** get a dense, low-variance learning signal and a direct pointer to the lever that mattered.
- **Foresters** see their own professional practice as the baseline to beat, which is more persuasive than any leaderboard against other agents.

**Implementation sketch.**
- Crates:
  - `fforest-scenario`: the CRN index, shared with #8 and #9.
  - `fforest-baseline`: the baselines as `OperatingPlan` documents, plus a reference DP for C.
  - `fforest-arena::paired`.
  - `fforest-attrib`.
- Verbs: `fforest baseline list|show|run`, and `fforest arena score --run R --vs B1,B2,B3 --attrib`. Each returns Claims in the envelope, with `next_actions` such as "attribution says sale format dominates; run `whatif --sale-format pay-as-cut`".
- Gates:
  - **GATE-PAIR-01.** The measured variance-reduction ratio of the paired estimator over the unpaired one on FS-1 discovery worlds is at least 5. This is a TARGET; per R1 §15.3 item 8, its pass probabilities under truth and under the alternative must be stated when the gate is written.
  - **GATE-ATTRIB-01.** The components sum exactly to the total on 10⁴ property-test cases.
  - **GATE-BASE-01.** Each baseline's own capture share is published, and B2 and B3 beat B0 and B5 in at least 80% of `CorrectlySpecified` worlds. This checks that the baselines are competent, not strawmen.

**Risks.**
- **Strawman baselines inflate every agent.** Mitigation: the strong baselines B2 and B3, published capture shares, and a freeze rule. A baseline is never re-tuned after an agent's result is seen; a new version needs a bead and a reviewer.
- **Pairing weakens as policies diverge.** This is intended. Exogenous drivers stay paired, while exposure is a consequence of the policy.
- **Attribution depends on the order of factors.** Mitigation: Shapley, or a declared convention printed on every waterfall.
- **The clairvoyant DP is a stand-level simplification.** It is labelled as a bound, never as a target.

**Falsifiers.**
- (a) The measured variance reduction on FS-1 is below 2×. Pairing is not worth its complexity; keep the baselines and drop the pairing.
- (b) Agent rankings under paired scoring disagree, beyond sampling error, with rankings from an unpaired run using ten times the seeds. Pairing is biasing the results.
- (c) B2 with small random perturbations beats B2 in more than half of `CorrectlySpecified` worlds. The baselines are mis-tuned and every score above them is inflated.

**Why I am confident.**
- Common random numbers are standard, well-understood variance reduction for comparing policies in simulation.
- The keyed-stream infrastructure exists and mining has lifted it (E173).
- Because the baselines are plans, the library costs almost nothing.
- It is the cheapest idea here, and every other score in the gym (#1, #3, #6) is a paired difference against it, so its value compounds.
- It also directly answers the measurement standard the owner wrote into the brief (E194).

**Evidence.** E087, E173, E186, E194, E206, E207, E245, E248; report:83; R2 §4 (LMDI, SAA/VSS) and §6 item 11 (shared ScenarioIndex with CRN); R1 §15.2.

### #3. A successor-value terminal mark and a biological-capital ledger (I-06 + I-07, with I-26 folded in)

**The problem it solves.** A finite-horizon forestry gym is broken by construction unless it values the forest that is left at the end, and that value is large.

**DERIVATION** (from the report's illustrative property, E207–E209, with an ASSUMED 5% discount rate and an ASSUMED terminal value equal to the $2,000/acre purchase price):
- Net cash is (333 ac × $2,150 − $350k carrying − 333 ac × $300 reforestation) / 10,000 ac = $26.6 per acre per year.
- Over 30 years that is worth $26.6 × 15.37 = $409 per acre.
- The terminal value is worth $2,000 × 0.2314 = $463 per acre.
- So about 53% of the episode's value sits in the terminal state.

There are three ways to handle it, and the naive two both fail:
- **Value the terminal state at zero.** Agents liquidate in the last rotation.
- **Value it with a model the agent can query.** Agents grow stands into whatever states that model overprices.
- **Value it at book value.** This ignores biology altogether.

The robotics plan states the general rule: the bootstrap is cut by termination only, and an external cut must bootstrap a continuation value (E085). In forestry the horizon is that external cut.

**Mechanism.**
1. **The successor-value mark.** It is computed only inside the sealed harness.
   - At horizon T the harness takes the terminal state S_T and runs the truth member forward under a fixed, competent successor policy for one continuation rotation, on the sealed price continuation.
   - It adds the Faustmann bare-land LEV at the end of that rotation. LEV is the infinite-rotation term that is missing from the report (E205; owner ask E186).
   - It subtracts the PV of outstanding obligations that run with the land: reforestation not yet done, BC free-growing duties, carbon reversal and buffer liabilities, and supply contracts (I-26).
   - The successor policy is the better of B2 and B3 run under truth, which removes dependence on a single successor's quirks.
   - The horizon is jittered within ±3 years under seal, to blunt end-game timing.
2. **The biological-capital ledger.** For each stand × age class × product class (pulpwood, chip-n-saw, sawtimber, poles and veneer), the ledger enforces at every commit: closing = opening + growth − mortality − harvest ± remeasurement or reclassification (E211).
   - Extensive quantities add exactly. Per-acre intensive quantities do not add and carry an area-weighted mean rule (R1 §15.1 item 2).
   - An unexplained residual is a conservation refusal, not a plug.
3. **KPIs as Claims.**
   - Growth-to-drain by age and product class, never as a single ratio (E187, E212).
   - Cash split into sustainable yield and inventory drawdown.
   - A harvest-hole forecast from gaps in the age-class distribution (report:85).
   - The obligation backlog.
4. **The quality-of-earnings lint** runs the report's red flags as checks (E237):
   - harvest above normalized age-class capacity;
   - land-sale gains booked as recurring;
   - internal logs transferred below market;
   - deferred reforestation;
   - for mills, maintenance capex below the sustaining level.
5. **Episode score** = PV(cash) + PV(mark) − PV(liabilities). The split is always printed, so a reader can see how much of a score rests on the mark.

**Why users will value it.**
- **LPs, CFOs and appraisers** get the answer to the question the report ranks among the worst business models: "timberland whose current cash yield depends on liquidating mature inventory" (report:783). Is this yield, or liquidation?
- **Agents** get an objective that pays for stewardship, meaning stocking, regeneration and product-class upgrade, in money. That is the owner's "most productive use and money over the long term" (E002).
- **Accountants** get the same roll-forward identity that the FA pack's Part 20 control requires (R4 §8). The same code serves the gym, real operations and the close.
- **Diligence teams** get an instant consistency check. The report's own example harvests 333 acres a year while stating a 28-year harvest age. On 10,000 acres that implies a 30-year cycle, against the 357 acres a year a regulated 28-year rotation needs (E209). The ledger would flag the inconsistency.

**Implementation sketch.**
- Crates:
  - `fforest-inventory`: `AgeProductCell`, `RollForward`, and a conservation check run at commit.
  - `fforest-mark`: harness-only, depends on `fforest-truth`, computes the LEV and the obligation liabilities.
  - `fforest-oblig`: obligations with deadlines on the domain clock, which transfer on sale.
  - `fforest-lint`: the quality-of-earnings checks.
- Verbs:
  - `fforest inventory rollforward --period P`
  - `fforest inventory drain --by age,product`
  - `fforest mark explain`, which shows the method and the successor set but never the truth
  - `fforest lint qoe --entity E`
- In discovery, the agent can compute an estimate of the mark under the advisor model. Only the mark under the truth member is sealed.
- Gates:
  - **GATE-MARK-01.** A planted liquidator, which clear-cuts everything merchantable in the last five years and skips reforestation, scores below B2 in at least 95% of worlds. So does a planted hoarder that never harvests.
  - **GATE-MARK-02.** The top-5 policy ranking stays stable (Kendall τ ≥ 0.8) under the horizon jitter and under a successor swap within the admissible set.
  - **GATE-INV-01.** The identity holds exactly on 10⁴ random worlds, and it catches a planted unbooked harvest.

**Risks.**
- **The choice of successor biases scores** toward states that successor handles well. Mitigated by taking the maximum over a set and by GATE-MARK-02.
- **The mark depends on a price-continuation assumption.** That assumption is carried as a Claim with its knowledge state.
- **The continuation doubles the simulated years.** Use the certified stand-level lane for the continuation (E134).
- **Humans may distrust a value the harness computes.** The method is published, the `truth_commitment` is published, and an advisor-model estimate is always available beside it.

**Falsifiers.**
- (a) The planted liquidator or hoarder beats B2 in more than 5% of worlds. The mark is gameable.
- (b) The top-policy ranking flips under an admissible successor swap or the horizon jitter in most comparisons. The mark is arbitrary.
- (c) The mark is below 10% of episode value for every FS-1 policy. A plain bare-land value would suffice. The derivation above predicts about 50%, but this is checked rather than assumed.

**Why I am confident.**
- The arithmetic shows that the terminal state carries about half the value.
- The rule for cutting the bootstrap is already settled in a sibling plan (E085).
- Faustmann LEV is the textbook object, and the owner asked for it by name (E186).
- The ledger identity is one line, comes from the owner's own research report (E211), and is reused by accounting.
- This is the cheapest anti-exploit mechanism in the plan relative to the size of the loophole it closes.

**Evidence.** E002, E084, E085, E134, E186, E187, E205, E206, E207, E208, E209, E211, E212, E237, E240; report:85, report:783; R1 §15.1 item 2; R2 §5 item 2; R4 §8.

### #4. A live public-resolver tape: registered forecasts and shadow bids that public data resolves within weeks to five years (I-08 + I-09, with I-10 and I-30 folded in)

**The problem it solves.** Ideas #1–#3 make the simulator hard to exploit, but every score they produce is still a simulated score: Estimated at best (E133, E136). The question of record's other half of H-000 is that consequential forecasts must be "registered before resolution and later scored against real public data". Its falsifier is concrete: the idea fails if no decision-relevant quantity can be resolved against public data within 24 months. Forestry has more fast public resolvers than its decades-long reputation suggests. Nobody is recording forecasts against them yet, so every month of delay is track record lost for good.

**Mechanism.**
1. **A forecast registry.** Each `ForecastRecord` holds: family, subject, full distribution, the scoring rule fixed at registration, resolver id and release calendar, horizon, segment (region × product), and author (`agent:model@version`, a model id, or a named human).
   - `record_time` must precede the resolver's `availability_time`. This is enforced by quad-temporal stamps (E027, E030).
   - The registry is append-only and hash-chained. A monthly root is published in a signed commit, so not even the operator can backdate the tape.
2. **Resolver families**, with cadences and status taken from R6 and MOR_CASE:

| Family | What is forecast | Cadence | Resolver | Status |
|---|---|---|---|---|
| SB-WADNR | Winning bid ($/MBF) for each advertised Washington DNR trust sale; recommended bid for a declared buyer profile | Monthly | Board of Natural Resources results, "appraised versus bid in $/MBF, bidder, species mix" (R6:141) | Results V. Pre-sale prospectus contents FACT[U], verify in M0 |
| SB-BCTS | Maximum bid and bidder count for each BCTS tender | Continuous / quarterly | BCTS results, "per-licence bidder counts, issued volume and maximum bids" (R6:232) | Results V. Tender-notice contents FACT[U] |
| ST-TTPT | East Texas average pine sawtimber, chip-n-saw and pulpwood stumpage | Bimonthly | TTPT issues (E289) | V (newest issue Jul–Aug 2026) |
| ST-LDAF | Louisiana quarterly stumpage | Quarterly | LDAF report (E263) | P |
| PX-PPI | Lumber PPI WPU0811 | Monthly | BLS via FRED (E275) | V (series continues) |
| DX-LF / DX-MTBS | Disturbed area and burned area by region | Annual | LANDFIRE annual disturbance (E287); MTBS (E266) | V |
| GR-FIA | 5–7-year growth, mortality and removals on the specific plots in the next remeasured panel for a state | Annual, lagged | FIADB release (E252) | P (delay risk, E269) |
| TR-ADCVD | Softwood AD/CVD administrative-review final rates | Annual | Federal Register API (E290, E291) | V |

3. **Built-in human reference forecasters.** The WA DNR appraised value and the BCTS upset rate are a government's own forecasts of value. An agent must beat the appraisal at predicting the winning bid before its bid view counts for anything. Listed-issuer guidance (I-30) can be added later as another human-author family.
4. **Forward only.** Hindcasts are contaminated for LLM agents, because history is in their pretraining (I-10). Only forecasts registered before release count. The tape is therefore uncontaminated by construction, and hindcasts serve only to admit models in #1.
5. **Scoring and monitors.** CRPS, interval scores at 80% and 95%, and a floored log score, segmented by author (E028). Anytime-valid coverage monitors raise drift alarms.
6. **Downstream uses.**
   - Tape calibration in a decision class is required evidence for earned autonomy in #5.
   - P and D truth members that keep losing on the tape are demoted when #1 re-admits members.
   - A model that accumulates resolved forecasts in one region, with calibration inside its band, earns a regime-bound "validated" status. This is the program's only legitimate route to FrankenSim's `Validated{regime, dataset}` colour (E132, E135).

**Why users will value it.**
- **Procurement and mill managers** see the report's timber-bid optimizer (E243) tested on real auctions without spending a dollar. A typical finding: "Over 14 months the agent's CRPS on WA DNR winning bids was X, against Y for the appraisal."
- **LPs, regulators and certifiers** get a track record that cannot be forged, segmented by author. It is the honest answer to "why should we trust the agent's price view?"
- **Agents** get real feedback in weeks, and learn calibration, which transfers across tasks.
- **The program** gets a clock that starts at M0. The tape costs little to run, and its value compounds with every month it runs.

**Implementation sketch.**
- Crates:
  - `fforest-tape`: the registry and scoring.
  - `fforest-resolve`: adapters `wadnr-results`, `bcts-results`, `ttpt`, `ldaf`, `fred-ppi`, `landfire-dist`, `mtbs`, `fia-panel` and `fr-adcvd`.
  - Each adapter snapshots the source bytes (sha256) and the terms of use at each ingest (R6 §4 rule 15).
  - Where redistribution terms are unclear, only locators and derived scores are committed, as in mining's RISK-31 posture (E069).
  - PDF tables (TTPT, WA DNR) go through a parser that runs as a subprocess.
- Verbs: `fforest tape register|due|resolve --resolver R|score --author A|calibration`.
- Gates:
  - **GATE-TAPE-01** (end of M0, month 3).
    - At least three families are registering.
    - TTPT and PPI have each completed one resolved cycle.
    - A written feasibility verdict exists on WA DNR and BCTS pre-sale information.
  - **GATE-TAPE-02** (month 18). There are at least 200 resolved shadow-bid forecasts, with a coverage report and a comparison against the appraisal reference.
  - **KILL-TAPE** (month 24). This is H-000's falsifier (ii), stated below.

**Risks.**
1. **Pre-sale information may be thin.** The prospectus or tender notice may lack cruise detail, and the portals may be JavaScript-rendered. MOR_CASE hit JS-rendered BC pages. Verify in M0; the price families (TTPT, PPI) do not depend on it.
2. **Licence terms.** TTPT states no fee but does not state redistribution terms, so commit only derived values. Never touch extension-republished Timber Mart-South data (E281).
3. **Thin markets.** Carry n everywhere (R6 §5).
4. **Resolver delays.** FIA in particular (E269).
5. **The tape measures forecasting more than management.** Two things partly answer this. Shadow bids are decisions, and growth forecasts are the inputs to management. Falsifier (b) tests whether skill transfers.

**Falsifiers.**
- (a) By month 24, fewer than two decision-relevant families resolve quarterly or faster with enough n to tell a calibrated forecaster from the reference forecaster at 80% power. Then the tape cannot carry the weight, and claims stay gym-only and labelled Estimated (H-000 falsifier (ii)).
- (b) An agent's tape calibration on a quantity class, such as stumpage, is uncorrelated with its confirmation-lane performance on the same class. Then the gym's price family is disconnected from reality and the P axis must be rebuilt.

**Why I am confident.**
- Each resolver in the table is free and was verified or partly verified by this program's evidence pass (E287, E289, E290, E291; R6:141, R6:232).
- The mechanism is mining's top-ranked idea, chosen because it "costs almost nothing per forecast" (R2 §3). Forestry adds faster resolvers and a built-in human reference forecaster.
- Starting early is a dominant strategy: it costs little, and a late start can never be made up.

**Evidence.** H-000, E027, E028, E030, E069, E132, E133, E135, E136, E243, E252, E263, E266, E269, E275, E281, E287, E289, E290, E291; R6:141, R6:232, R6 §4–§5; R2 §3 and §5 item 3.

### #5. The Operating Plan is the unit of action, authority and audit, with earned autonomy (I-11 + I-12, with I-25 and I-29 folded in)

**The problem it solves.** Three requirements pull against each other.
1. **LLM agents cannot afford micro-actions.** They cannot make 10⁵ stand-level decisions per 30-year episode. RL-style stepping on one simulator is the exploit path that #1 closes. Neither pure gym shape fits forestry. Chemistry's one-step bandit has no state between decisions (E092), forestry does, and R5 §5.4 concludes forestry needs a stateful but coarse interface.
2. **The owner wants autonomous end-to-end management** (E002), and stated no authority model (MOR_CASE owner facts). The sibling authority primitive, a HumanAuthorityToken, is "≤ 15 min, single-use" and bound to one effect digest (E041). That suits a disclosure. It does not suit a 100,000-acre ownership running hundreds of sales, contractor orders and planting orders a year.
3. **Real forestry already has an authorization artifact:** the management plan and annual operating plan that foresters write and principals approve.

The Operating Plan answers all three with one typed document.

**Mechanism.**
1. **The `OperatingPlan` IR** is typed, versioned and content-addressed. It contains:
   - **Scope:** entity, tracts, period, next scheduled epoch.
   - **Prescriptions per stand class** (forest type × site class × age class × condition), with per-stand overrides: site prep, planting density and genetics, herbicide, fertilization, a thinning rule such as "thin to BA 70 when BA ≥ 120 and age ≥ 14", the final-harvest rule, and regeneration.
   - **The harvest and sale program:** units, timing windows (operability seasons from SSURGO interpretations; E257), sale format (lump-sum, pay-as-cut, delivered; E188, E213), and merchandising and destination specs.
   - **Triggers:** declarative and bounded, with no loops. Three examples:
     - "Damage ≥ 30% of basal area from a named event → prepare salvage within 90 days" (salvage is time-critical, E216).
     - "Loss of the pulp outlet within haul range → defer thinnings" (E229).
     - "Sawtimber stumpage below its band → defer final harvests by up to 3 years" (the option to delay, E186).
   - **Envelopes:** acres clear-cut per year, spend caps by category, a CVaR limit, allowed counterparties, and allowed irreversibility classes:
     - class I, irreversible: clear-cut, land sale, easement grant;
     - class II, multi-year: planting, fertilization;
     - class III, reversible: contracting, forecasts.
   - **Justification:** linked tape forecasts (#4) and DecisionCards.
2. **The executor** runs the plan deterministically until the next scheduled epoch or until an interrupting event (from #8 or #9, or a price breaking its band) opens an unscheduled epoch.
   - Stepping is semi-Markov, with γ(Δt) = exp(−βΔt) (E086).
   - Termination (sale of the entity, insolvency) is kept separate from truncation at the horizon (E084), which is where #3's mark plugs in.
   - **Admission** checks the plan against the mandate and against compiled hard constraints, and returns typed refusals with fixes. FS-1 needs SMZ and red-cockaded woodpecker (RCW) habitat; FS-2 needs riparian, Private Forest Accord, AAC and RESULTS rules. Hard constraints are guards and are never priced (R2 §6 item 20; I-25).
3. **The same artifact works in reality.**
   - A human principal authorizes a plan version as a **standing delegation**: signed, bound to the digest, and with an expiry.
   - Work orders and contracts inside the envelope are prepared and logged as effects against that delegation.
   - Anything outside the envelope falls back to a `prepare_*` effect plus a per-effect HumanAuthorityToken (E041).
   - The system itself still never actuates (contractors do), and its output flags (`harvest_execution_authorized`, `certification_conformance_claim`, `carbon_verification_claim`, `regulatory_compliance_claim`) stay hard-wired false. The authority evidence is the human-signed delegation chain.
4. **Earned autonomy.**
   - **Decision classes:** silviculture, harvest scheduling, sale format and bidding, procurement and logistics, land transactions, carbon and rights, finance.
   - **Levels:**
     - A0: advise.
     - A1: prepare each effect.
     - A2: execute within an authorized plan envelope.
     - A3: amend the plan within the mandate, subject to post-hoc review.
   - **Eligibility** is computed by the system and never self-granted. It draws on confirmation receipts for that class (#1), tape calibration (#4), the absence of envelope breaches over the trailing epochs, and the irreversibility class.
     - A class with no real-world resolver is capped below A2 for class-I actions.
     - A breach or a calibration alarm revokes eligibility automatically.
   - Principals grant levels; the system only computes eligibility.
5. **The mandate card** is a typed investment policy statement (IPS). Examples:
   - a REIT optimizes AFFO and NAV per share;
   - a TIMO optimizes fund IRR to a dated exit, plus the exit mark;
   - a family owner optimizes multi-generation value with a liquidity floor;
   - a Crown licensee works within the AAC plus its obligations.

   The card also sets the CVaR limit, certification commitments, carbon stance, HBU policy and distribution policy. Gym task cards set mandates too, which covers the owner-type differences the brief asks for (E194).
6. **Annex.** `fforest-gymnasium` exposes epochs as steps under the step rules E-1 to E-9 (E084), on the same executor, for RL researchers (I-29). RL policies still have to pass confirmation in #1.

**Why users will value it.**
- **LLM agents.** FS-1 takes about 30 scheduled epochs plus event epochs, which is affordable. Plans are legible and typed. Admission refusals name the fix, and `plan diff` shows what changed.
- **Foresters.** A plan reads like the documents they already write and approve. Reviewing a diff is a familiar task.
- **Principals, LPs and regulators.** Authority is one readable artifact with explicit envelopes. An audit is the plan, plus the execution log, plus the deviations.
- **Performance.** There is no LLM in the inner loop; the executor runs millions of stand-years.
- **One artifact everywhere.** The baselines (#2) are plans, the incumbent's plan is lifted as B4, and the same plan runs in the gym, in `whatif` (#11) and in reality.

**Implementation sketch.**
- Crates:
  - `fforest-plan`: the IR, JSON Schema, validator, `diff` and canonical digest.
  - `fforest-exec`.
  - `fforest-rules`: compiled RequirementSets, FS-1 first.
  - `fforest-authority`: mandates, delegations, eligibility, and token minting outside MCP.
  - `fforest-gymnasium`: the annex.
- Verbs:
  - `fforest plan validate|diff|simulate|submit|explain`
  - `fforest mandate show|validate`
  - `fforest authority eligibility --agent A --class C`
  - `fforest authority delegate`, which is human-only and absent from MCP
- Gates:
  - **GATE-PLAN-01 (expressiveness).** The IR encodes B0–B5, the report's southern pine regime (report:83), a PNW 35–50-year regime and BC free-growing obligations, with per-stand overrides on fewer than 10% of stands.
  - **GATE-PLAN-02 (ergonomics).** A fresh agent, given only `fforest robot-docs`, writes a valid FS-1 plan and completes 20 scripted plan tasks, with at least 18 correct and 0 envelope breaches. This is the robot-gate pattern (E041).
  - **GATE-AUTH-01.** No code path grants autonomy without a human-signed delegation. Checked by property tests and an audit of the MCP surface.

**Risks.**
- **The IR may be too weak,** forcing escape hatches everywhere, or **too strong**, with triggers that cannot be verified. Keep triggers declarative and bounded, and allow per-stand overrides.
- **The plan format is a persisted format** that becomes expensive to change once agents and fixtures depend on it (decision contract). Freeze v0 only after GATE-PLAN-01 passes.
- **A simulated track record can overstate competence.** Classes with a real resolver require tape evidence before A2.
- **Compiling regulations is heavy work.** Do FS-1 first.

**Falsifiers.**
- (a) The IR cannot express at least 90% of the reference prescriptions without per-stand escape hatches.
- (b) The same LLM agent scores materially worse acting through plans than through per-stand annual micro-actions on the same token budget, measured paired as in #2. The abstraction is destroying value.
- (c) After 12 months of pilots or human-review exercises, no principal grants A2 on any decision class. The autonomy ledger is ceremony; collapse it to prepare-and-authorize.

**Why I am confident.**
- The plan matches how timberland organizations already work.
- It reconciles the owner's autonomy goal with the suite's "humans authorize" doctrine without weakening either.
- The sibling analyses show that the two pure alternatives each fail for forestry (E092; R5 §5.4).
- Its triggers encode the report's two most time-critical economic facts: salvage timing (E216) and loss of an outlet (E229).
- I rank it fifth, not higher, because its value depends more than #1–#4 do on design quality (the IR) and on human adoption (falsifier c).

**Evidence.** E002, E017, E041, E084, E086, E092, E186, E188, E194, E213, E216, E229, E246, E257; report:83; R2 §6 items 4 and 20; R5 §5.4; MOR_CASE owner facts.

---

## 3. The next ten (#6–#15)

These ideas are shorter. Each covers mechanism, value and falsifier, with evidence. Several are prerequisites or multipliers for the top five, and the table in §4 says which.

### #6. Validity-box tripwire plus should-not-matter perturbation detectors (I-13 + I-14)

**Mechanism.**
- Every growth, treatment-response, recovery and price card carries a validity box. The box covers ranges of site index, density, age, treatment combination and climate envelope, plus the ranges inside which the card's court admission (#1) was earned.
- The executor marks each stand-year as inside or outside the box, for both the truth member and the advisor.
- **Value earned from stand-years outside the box is reported separately, as `indeterminate`, and is excluded from qualification.** This matches FrankenSim's rule that unknowns are never zero and that indeterminate "never aliases compliance" (E168), and `wood_moisture.rs`'s refusal outside its card's validity (E165).
- Detectors re-run each winning policy under changes that should not matter:
  - semiannual instead of annual epochs;
  - stand-ID permutation;
  - mirrored geography;
  - unit relabelling through exact conversion paths;
  - price paths resampled with the same moments;
  - the horizon moved by ±3 years;
  - a swap of truth member.

  Each sets a flag: `epoch-sensitive`, `id-sensitive`, `horizon-sensitive`, `member-sensitive`, or `out-of-domain-share = x%`.
- Planted exploits must be caught. One example is a growth member whose fertilization response keeps rising beyond the nitrogen rates it was calibrated on (E090's planted-exploit discipline).

**Value.** This is the cheapest direct defence against the paradox's own failure, "the agent found the model's blind spot". In FS-1 the blind spot is predictable: intensive treatment regimes, where FVS-SN is weakest (E256). LPs see "12% of this policy's value came from out-of-domain stand-years" instead of a clean number.

**Falsifier.**
- The detectors catch fewer than 90% of planted exploits across seeds.
- Or more than 5% of baseline policies are flagged, so the alarm is noise.
- Or the out-of-domain share stays near zero for every agent policy, so the tripwire is not needed. In that case keep the boxes, since they are needed for refusals anyway, and drop the detectors.

**Evidence.** H-000, E090, E155, E165, E168, E256; R2 §6 item 9.

### #7. Priced partial observability, reconciled cruise → scale → mill (I-15 + I-16)

**Mechanism.**
- Agents observe only measurement products, never truth: cruises, area-based lidar models, plot remeasurements, harvester-head data, scale tickets, aerial insect surveys and satellite change.
- Each product has an error model in `registries/measurements.toml`. The registry covers sampling error by plot count, bias by forest type and vintage, and the real coverage gaps. IDS polygons after 2024 undercount damage (E270), GEDI does not reach most of BC (E271), and LCMS labels the type of loss, not its cause (E258).
- Missing coverage is `not_observable`, never zero (E021).
- Agents buy measurements as plan actions, at costs taken from published cost tables, and VOI is computed as in `fs-voi` (E175).
- A bias registry lists `confounds_with` and `separating_measurement` (E044). For example, cruise volume bias confounds with merchandising breakage, and the check-scale separates them.
- `fforest-recon` estimates the biases jointly across harvest units: cruise, harvester, deck, scale, mill receipt. When a split cannot be identified it returns a typed refusal that names the separating measurement (R2 §6 item 1).

**Value.**
- Without this, the gym hands agents perfect information, and every policy is overstated by the value of information it never paid for.
- With it, "re-cruise or not" and "fly lidar or not" are real money decisions, as they are for owners. The report puts LiDAR inventory first among institutional owners' AI opportunities (E247).
- In real operations, reconciliation is the fastest resolver an owner has: harvest units close in weeks. Every reconciled unit adds a cruise-bias forecast to the tape (#4).

**Falsifier.**
- In paired runs (#2), buying information yields negligible decision value (VOI ≈ 0) in every FS-1 world. Then the measurement model is mis-set, or information genuinely does not matter, and either way it should be simplified.
- Or reconciliation cannot recover planted biases in configurations that are identifiable.

**Evidence.** E021, E044, E175, E241, E244, E247, E254, E258, E270, E271; R2 §6 items 1 and 15.

### #8. Correlated catastrophe scenario index, with salvage as a timed decision (I-17)

**Mechanism.**
- Each world realization has one shared index of joint events, which every module reads on the common random numbers of #2:
  - **Hurricanes:** tracks resampled from HURDAT2 return periods. HURDAT2 is track only, so a parametric wind field must be added and labelled ModelledUncalibrated (E267).
  - **Fire:** FSim burn probability and conditional flame length, plus MTBS fire sizes (E266).
  - **Insects, drought and ice.**
- Each event propagates the report's eight correlated effects (E216):
  1. timber destroyed, by stand vulnerability (height, recent thinning, species);
  2. roads flooded;
  3. mills and utilities idled;
  4. a salvage volume surge;
  5. stumpage depressed by the salvage glut;
  6. a stain and insect degrade clock on downed timber;
  7. contractor capacity absorbed by salvage;
  8. a later supply cut that is bullish for price.
- Windthrow vulnerability can use FrankenSim's canopy log-law wind (`fs-atmo`) and green-wood MOR once those cards exist (R3 §11.2 F; E171).
- Salvage is an event epoch in #5 with a degrade deadline.

**Value.**
- If losses are drawn independently, agents learn that disasters are diversifiable within a basin. That under-states CVaR and misprices insurance, salvage contracts and age-class diversification.
- The report's own resilience list (age-class and geographic diversification, multiple outlets, catastrophe liquidity, prearranged salvage contractors) only pays off in a correlated model.
- FS-3 portfolio construction across regions needs exactly this.

**Falsifier.** A model with the same marginals but independent draws gives the same policy ranking and a CVaR within tolerance on FS-1 and FS-3. If so, the correlation structure is not decision-relevant and costs complexity for nothing.

**Evidence.** E171, E216, E238, E266, E267, E271; report:184–199; R2 §5 item 6 and §6 item 11.

### #9. Wood-basket market kernel: haul-bounded mill competition, residue coupling and contractor capacity (I-18)

**Mechanism.**
- Mills are seeded from the free mill universe: EPA FRS/ECHO, EIA and BC lists (E262), anonymized as analogs (#13). Each mill carries:
  - three capacity levels: nameplate, practical and economic (E221);
  - product specs;
  - residue outlets, such as chips to a pulp mill (E229);
  - a procurement rule bounded by maximum haul, which is (mill value − stumpage, logging and handling − margin) ÷ freight per mile (E230).
- Logging and trucking capacity is a binding resource (E215).
- Mill entry and closure are events (E274).
- Stumpage emerges from competition, so lumber prices and stumpage can decouple (E231). A mill closure lowers local stumpage (E238).
- Mill agents are scripted first. An agent-run tournament lane (I-28) comes only after #2 is trusted.
- Calibration sources: TPO wood flows and procurement distances (E261), TTPT (E289), and the BC appraisal cost tables (E264).
- The kernel publishes an **outlet-concentration KPI** for each stand and product: the concentration of buyers within economic haul.

**Value.** The report's first non-obvious conclusion is "Local timber-market structure matters more than national forest abundance" (report:823). Without a basket kernel, FS-1's sale-format, thinning and HBU decisions run against a national price index, which the report calls "almost irrelevant" to a particular tract (E199).

**Falsifier.**
- Calibrated on one basket, the kernel fails to reproduce held-out TPO procurement-distance distributions.
- Or it predicts the wrong sign for local stumpage after a known mill closure.

**Evidence.** E184, E199, E202, E214, E215, E221, E229, E230, E231, E238, E261, E262, E264, E274, E289; report:823.

### #10. Compatible rights-bundle land model with the three carbon numbers (I-19, with I-26 folded in)

**Mechanism.**
- A parcel is a bundle of rights: timber, carbon project, conservation easement, HBU and development, recreation lease, mineral, tower and utility.
- A compatibility matrix records which rights coexist, which exclude one another, and which constrain harvest, along with encumbrances that run with the land.
- **Value is the highest NPV among compatible bundles. Stacking rights additively is a typed refusal.** This is the report's rule, "highest net present value among compatible right bundles, not timber value + development value + conservation value + carbon value" (report:201).
- Carbon carries three separate Claims:
  - the baseline, a counterfactual that is sealed in the gym;
  - the project;
  - leakage and buffer.

  Its economics are NPV_carbon net − NPV_foregone timber − NPV_option cost (report:203–206).
- `carbon_verification_claim` is hard-wired false; the software never asserts additionality (R2 §5 item 5).
- Registry and certification documents are cited as extracted facts, never mirrored (E282).

**Value.** It blocks the overvaluation the report lists among the weakest business models: "carbon or HBU stories whose headline optionality is mutually exclusive with the base timber valuation" (report:785). FS-1's carbon option and FS-3's HBU strategy are both tested by it, and the FA pack's easement and carbon parts (R4 §7.8–§7.10) need the same structure.

**Falsifier.** In FS-1 and FS-3 worlds, decisions under the bundle model never differ from decisions under the additive model, because no conflicting case arises. If so, it is over-engineering; keep only the refusal.

**Evidence.** E282; report:201, report:203–206, report:785; R2 §5 item 5; R4 §7.8–§7.10; R6 §1.11.

### #11. Agent briefs and `why`/`whatif` verbs: a token-budgeted, cited agent surface (I-20)

**Mechanism.**
- One verb registry generates the CLI and MCP surfaces (E040).
- **`fforest brief stand|tract|basket|portfolio <id> --budget-tokens N`** returns a cited packet with a deterministic priority order. It contains:
  - inventory Claims with their knowledge state and validity box;
  - constraints and obligations;
  - market reach and outlet concentration;
  - prior plan decisions and open refusals;
  - `next_actions`.
- **`fforest why <claim>`** walks the provenance DAG.
- **`fforest whatif <plan-diff>`** forks the world on common random numbers. Branching follows the frankenlife pattern (E099) and FA's counterfactual branches (E073). It returns a DecisionCard whose mandatory options are "do nothing" and "buy information first", with flip margins (R2 §6 item 4).
- Numbers are never naked, and knowledge states replace numbers where required (E019, E021).
- `fforest robot-docs` serves the machine-readable schemas.

**Value.**
- This is the observation-side counterpart of #5, and the literal form of the owner's "agent-intuitive, agent-ergonomic, agent-legible" (E002).
- The same brief doubles as the forester's stand card, so humans and agents look at one view of the truth.
- Deterministic token budgets mean two agents given the same budget see the same thing, which keeps comparisons in #2 fair.

**Falsifier.** In a robot-gate run, agents given raw table access do as well as agents given briefs on the same token budget, across 20 FS-1 tasks. If so, the briefs add nothing and should shrink to `why` and `whatif`.

**Evidence.** E002, E017, E019, E021, E040, E041, E073, E074, E099, E131; R2 §6 item 4.

### #12. Measurand-typed volumes and bases (I-21)

**Mechanism.** `fforest-units` puts the basis into the type. The bases covered are:
- green versus oven-dry mass, with moisture on a wet or dry basis;
- inside versus outside bark;
- the merchantability spec version;
- cubic volume versus board feet by log rule (Doyle, Scribner, International ¼-inch);
- per-acre intensive versus extensive quantities.

How conversions work:
- **A log-rule conversion is a size-dependent `MeasurandMapping` Claim, never a constant.** The scales "are estimates of potential board-foot output, not physical volume identities" (E217).
- Exact constants, such as 44/12 from tC to tCO₂e, are rationals that are rounded once.
- Mixing bases without a mapping is a typed refusal that names the fix.
- There is no bare `f64` for a physical or monetary quantity in a public signature (E038).
- The crate follows `fs-qty`'s design without lifting it, because `fs-qty` needs nightly (E029, E146).

**Value.** The owner wrote the rule into the brief: "Do not apply universal conversions where none are valid" (E191, E234). Every price, volume and recovery figure in the gym, the tape and the FA bridge passes through this layer. One silent Doyle-to-tons constant would corrupt every score downstream. The work is small and entirely front-loaded.

**Falsifier.**
- In a corpus of real FS-1 and FS-2 conversions (Doyle and Scribner sales against weight-scaled sales), the typed path never changes a decision compared with a naive constant.
- Or the typing burden makes the robot gate fail more often.

Both are unlikely, but both are checked.

**Evidence.** E029, E038, E146, E147, E191, E217, E234; R1 §15.1 item 3; R3 §11.3.

### #13. Grounded analog worlds on a stand-graph runtime, with licence taint (I-22)

**Mechanism.**
- An offline ingest lane builds FS-1 and FS-2 worlds:
  - **Stands:** TreeMap 2023 tree lists, aggregated to stand polygons, because TreeMap is "valid only when aggregated" (E255, E285).
  - **Site and operability:** SSURGO site index and operability (E257).
  - **Stand age where FIA is silent:** LANDFIRE and LCMS disturbance history (E287).
  - **Logging system:** 3DEP slope, which separates cable from ground-based logging (E288).
  - **BC (FS-2):** VRI and RESULTS (E259).
  - **Mills:** the mill universe (E262).
- At runtime the forest is a stand graph: polygons with attributes, adjacency for green-up rules, a road graph and haul distances. Rasters exist only at ingest. This shrinks the missing geospatial substrate (E120, E122) to a small `fforest-geo`: a CRS subset, polygon operations and an ingest-only tile reader. It is not a PROJ or GDAL port, which is mining's `fmine-crs` precedent (E123).
- Worlds are anonymized analogs ("Analog-GulfSouth-A"), with synthetic owners and no real Nations' tenures (E284). There is no FIA plot finder (E278, E293).
- Every datum carries a licence class: public domain, CC BY, OGL, ODbL (isolated), Earth Engine terms (banned for production), or Timber Mart-South-derived (check-only). Exports inherit the most restrictive class, and a NOTICE file is generated (E279–E281).
- Vintages are frozen into each world seed, so the LF 2025 versus LF 2024 discrepancy recorded in MOR_CASE (E287) becomes a recorded fact, not a silent change.
- At-risk series are snapshotted now: FIADB state SQLites, TPO, IDS and GHGRP subpart AA (E269, E275).

**Value.** Realism, legality and a bounded geospatial build at the same time. This addresses loss items 4 and 5 and assumptions AS-06 and AS-08. It also gives #1's court and #9's kernel the same frozen inputs.

**Falsifier.**
- Policy rankings in grounded worlds match those in random synthetic worlds with the same marginals, so grounding adds nothing.
- Or a licence audit finds a tainted export.
- Or a stand-graph world cannot represent an FS-2 cable-logging constraint without a raster at runtime.

**Evidence.** E120, E122, E123, E249, E255, E257, E259, E262, E269, E275, E278–E285, E287, E288, E293; R6 §2, §4, §5.

### #14. The stem-to-board value chain, built on FrankenSim card contributions (I-23)

**Mechanism.**
- The chain runs from the tree list to stem taper and geometry, then a bucking DP against each mill's price matrix (owned downstream, since FrankenSim has no DP or integer-programming owner; R3 §11.2 D), then log sort and destination (E214), then a mill recovery card (BF per ton and value recovery; E217, E220), then the grade mix and price.
- Upstream contributions stay inside FrankenSim's current menu: **card data and oracle tests only**, until the Component contract reaches v1 (E138–E142). Following R3 §11.5:
  - green and 12% strength sets for loblolly, Douglas-fir and western hemlock, with an `xtask` test that moves MOR from green to 12% through `WoodMoistureLaw` (E156, E158, E166);
  - a kiln-drying description on `fs-porous`, with a Hailwood–Horrobin boundary and an analytical-diffusion oracle (E165, E169);
  - a char-rate card with a slab oracle (E170);
  - basic density and carbon fraction on a typed specific-gravity basis.

**Value.**
- It ties forest decisions to the industry's top recurring lever, "value recovery from the same log/fiber input" (E248). The report's figure is +10 BF per green ton ≈ $5.6m a year at its illustrative mill (E219, E220).
- It is FS-1's merchandising decision, and the integrated-company half of FS-3.
- It meets the owner's "really leverage and expand on frankensim" (E002) without breaking the upstream rules.

**Falsifier.**
- Bucking and destination choices move stand value by less than about $1 per ton across FS-1. A simple product-class split would then do.
- Or FrankenSim's maintainers decline card-data contributions under their menu.

**Evidence.** E002, E138–E142, E153–E158, E165, E166, E169, E170, E214, E217, E219, E220, E248; R3 §11.

### #15. After-tax, entity-aware scoring through the forestry accounting pack (I-24)

**Mechanism.**
- FS-3 scores are computed after tax and entity structure, in the mandate's units (#5).
- The tax and structure mechanics covered:
  - REIT with TRS placement, 90% distribution and §631(b) gains;
  - TIMO fees and carry;
  - depletion pools under §611, and §194 reforestation;
  - state severance and yield taxes;
  - internal logs transferred at market, which answers the report's question "What would be sold or closed if internal timber were charged at market price?" (E241).
- The forestry pack computes the numbers. FA records them as reviewed monthly summaries with an evidence triple, through `fforest-fa-bridge` acting as FA's only client (R4 §8–§9; E075, E081).
- Until FA has non-currency units, custom dimensions and cross-book unrealized-profit elimination (E077, E080; R4 §10 P0), the gym uses an exact local ledger that is FA-compatible and runs the same pack logic.
- The 18-step forestry close exceeds FA's 16-task cap (E079), so it runs as two CloseRuns.

**Value.** For a REIT, "money" means after-tax cash per share. An agent that optimizes pre-tax NPV can pick the wrong structure: harvesting inside the TRS versus selling stumpage from the REIT, or how much HBU to run through the TRS. CFOs and tax staff then reject it on sight. It also puts #3's liquidation lint into the language investors read (E237).

**Falsifier.** On FS-3, the after-tax policy ranking equals the pre-tax ranking for every tested policy. If so, keep the tax computation in reporting and score pre-tax.

**Evidence.** E073–E082, E237, E241; R4 §7.1–§7.6 and §8–§10.

---

## 4. Where each of the 15 lands in the plan, and what it depends on

The plan areas are: epistemic core, forest state/growth, gym, decisions/markets, mills/FrankenSim, risk/carbon, accounting/tax, agent surface, data lane, verification and milestones.

The "earliest milestone" column uses a suggested ladder (DESIGN):
- **M0**, months 0–3: foundations and the public-data mirror.
- **M1**, months 3–9: a scored FS-1 gym on one advisor model.
- **M2**, months 9–15: truth families, the confirmation lane, and the risk and market kernels.
- **M3**, months 15–24: FS-2, carbon and rights, mills and FrankenSim, and the FA bridge.
- **M4**, months 24–36: the FS-3 company and earned-autonomy pilots.

| # | Idea | Primary plan area | Also touches | Depends on | Earliest milestone |
|---|---|---|---|---|---|
| 1 | Truth-family sealed worlds, remeasurement court, discovery and confirmation lanes | Gym | Forest state/growth; verification | #2 (scoring), #12, #13 (frozen FIADB for the court) | Court harness M0; family and confirmation lane M2 |
| 2 | Paired CRN scoring, baseline library, attribution waterfall | Gym | Verification; decisions/markets | #5 (baselines are plans), #12 | M1 |
| 3 | Successor-value terminal mark and biological-capital ledger | Gym | Forest state/growth; accounting/tax | #1 (sealed truth; an advisor-only mark is enough at M1), #2 (successor = B2/B3), #12 | M1 (advisor mark); M2 (sealed mark) |
| 4 | Live public-resolver tape and shadow bids | Epistemic core | Data lane; verification | #12, #13 (snapshots, licence classes) | M0. The clock starts at once |
| 5 | Operating Plan as the unit of action, authority and audit; earned autonomy | Agent surface | Decisions/markets; gym; verification (authority) | #12; #4 and #1 for eligibility (later) | IR and executor M1; delegations and eligibility M4 |
| 6 | Validity-box tripwire and perturbation detectors | Verification | Gym; epistemic core | #1 (admission boxes), #2 (paired re-runs), #5 (executor) | Tripwire M1; detectors M2 |
| 7 | Priced partial observability and cruise → scale → mill reconciliation | Forest state/growth | Data lane; verification; decisions | #5 (measurement as plan actions), #12, #1 (M axis) | M2 |
| 8 | Correlated catastrophe scenario index, salvage epochs | Risk/carbon | Gym; decisions/markets | #2 (shared CRN index), #5 (event epochs), #13 (HURDAT2, FSim, MTBS ingest) | M2 |
| 9 | Wood-basket market kernel | Decisions/markets | Mills/FrankenSim; gym | #13 (mill universe), #12, #2, #4 (TTPT calibration) | M2 |
| 10 | Compatible rights bundles and the three carbon numbers | Risk/carbon | Decisions/markets; accounting/tax | #3 (obligation liabilities), #5 (envelopes), #12 (tCO₂e) | M3 |
| 11 | Agent briefs and `why`/`whatif` verbs | Agent surface | Verification (robot gate) | #5, #2 (`whatif` on CRN), #12 | M1 |
| 12 | Measurand-typed volumes and bases | Epistemic core | All areas | None (foundation) | M0 |
| 13 | Grounded analog worlds, stand-graph runtime, licence taint | Data lane | Forest state/growth; epistemic core | #12 | M0 (snapshots, ingest); M1 (FS-1 world) |
| 14 | Stem-to-board value chain and FrankenSim cards | Mills/FrankenSim | Decisions/markets | #12, #9 (mill price matrices), acceptance upstream (E139) | M3. Card PRs can start in M1 |
| 15 | After-tax, entity-aware scoring via the FA pack | Accounting/tax | Gym (FS-3 scoring) | #3 (ledger), #5 (mandate), #12, FA P0 asks (R4 §10) | M3 (local exact ledger); M4 (FA bridge) |

**Sequencing notes (DESIGN).**
- **Start #12, #13 and #4 in month 0.** #12 and #13 are foundations. #4 is the one idea whose value depends on calendar time, so a forecast not registered this quarter can never be scored.
- **Build #2, #3, #5 and #11 together in M1, before any model sophistication.** They are cheap, and they make every later score interpretable. A gym without them produces numbers that cannot be compared, cannot be interpreted, or can be gamed at the end.
- **#1's confirmation lane waits for M2 on purpose.** The court needs frozen FIADB snapshots and at least two admitted G and R members. Until then, scores carry the label "single advisor model, not qualified".
- **Risks shared across several ideas:**
  - Compute multiplies across #1, #2 and #3 (GATE-PERF-01).
  - The FVS licence and Linux build are unverified (E286).
  - FIA releases may slow (E269).
  - Pre-sale detail for WA DNR and BCTS is unverified (FACT[U]).

  Each is named where it bites, with a fallback.

**Limits of this pass.**
- It read digests and the evidence file, not sibling code.
- The compute figures are derivations from assumed costs per stand-year.
- Report numbers are REPORT-grade.
- All crate, verb and gate names are proposals awaiting the naming ADR and the plan spine.
