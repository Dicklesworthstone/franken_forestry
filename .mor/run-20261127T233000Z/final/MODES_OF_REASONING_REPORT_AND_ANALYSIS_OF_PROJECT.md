# FrankenForestry: Audited Multi-Mode Analysis

**Primary question:** What architecture, scope boundaries, consumption posture toward asupersync, the franken suite and
FrankenSim (with matdb), data strategy and build order should FrankenForestry adopt? It must deliver (a) a bottom-up
timberland simulation and (b) a gym in which AI agents manage timberland assets and whole companies end to end, with
performance that can be measured honestly.
**Scope:** plan design only. Excludes implementation code, advice to real parties, trading, field hardware and any
action on real lands or accounts.
**Decision horizon:** a 24-36-month build. The costliest choices to reverse fall in months 0-3: claim and ledger
schemas, the forest-state unit, the gym's unit of work, consumption posture and the geospatial substrate.
**Evidence cutoff:** case file 2026-11-28 00:05 UTC; audit re-reads and re-fetches 2026-11-28. Sibling commits are cited
per claim. This is a planning-only project with no git revision.
**Run ID:** 20261127T233000Z. **Ledger:** `MOR_CLAIMS.jsonl`, 104 claims, all independently audited: 55 VERIFIED,
46 PARTIALLY_SUPPORTED, 2 HYPOTHESIS, 1 REJECTED.

## Bottom Line

**What appears true.** Three findings carry most of the design weight.

1. **The gym's exposure is in the scorer and the action surface, and every exploit tested has a specific defence.** A
   finite-horizon scorer with zero terminal value pays a liquidator +29.97% (C016). Agent access to model parameters
   changes the truth model itself (C073, C074). Optimizing a fitted model outside its calibration domain books
   +$49.8/ac and realizes -$7.9 or -$60.7 (C075). Reused seeds and replayed prices pay memorization (C080). Without
   alpha spending, 14 null submissions give a 50.7% chance of a false promotion (C083). franken_mining's SealedTruth
   type seal does not stop an agent that can run code or read seeds (C015, C081, C082). Even a correctly run
   confirmation lane certifies skill only relative to its generator (C084).
2. **Real-world validation inside the program is narrow and works at the component level.** Only two lanes can carry
   powered gates by M24: FIA plot remeasurement, where the strict register-before-resolve rule is feasible in most
   Southern states (C052 rejected; C057), and BC/PNW public timber auctions, at about 290 verified resolutions a year
   (C062). Southern stumpage series and annual disturbance products are monitors (C059, C060, C099, C100). Catastrophe
   frequency, rotation value (LEV) and carbon additionality cannot be resolved from observation in program time (C061,
   C064). So a real-world claim is scoped to (estimand, lane, baseline, window), and a long-horizon claim names its
   world family (C065).
3. **The FS-1 value case is an assumption-labelled prior, not a measurement.** Deterministic rotation timing is a small
   lever (C035). Thinning's sign is uncalibrated (C036). Timing value is set by the assumed price process (C037), which
   25-40 years of annual history cannot identify (C038). Carbon from rotation extension flips sign (C039). Whether a
   competent owner has "massive" headroom is an open hypothesis (C041), not a finding either way.

Substrate facts force several structural choices: separate main, ingest and MCP closures (C004, C090, C091); no crates.io
Consume of FrankenSim (C001, C002); no geospatial base in the suite (C005); money-only franken_accounting legs (C027);
and a deferred harvest-scheduling solver (C092, C093).

**Governing values.** The owner names the objective as "the most productive use and money over the long term of
forests", with agents that "manage entire timberland companies and assets end to end autonomously" (E002). The loss
order puts exploit resistance and evidence discipline above upside. The lead proposed it and the owner has not ratified
it (C024). Sibling rules the owner agreed favour closure over breadth, but they do not ratify that order for this
project (C023). Choosing the first region trades the owner's stated US emphasis against data availability, and evidence
alone cannot settle it (C025).

**What to do.** Design the epistemic core and the gym scorer first (R1-R9). Their defences are needed in every branch,
and their persisted formats are the costliest to change. The scorer uses a harness-computed terminal value and
liabilities, typed verbs with model parameters owned by the harness, validity-domain refusals, keyed draws, and fresh
sealed confirmation draws with alpha spending. Truth is sealed at a process-and-secret boundary. A foil library runs
before every campaign, and should-not-matter perturbation flags check every reported result. World families span price
processes, and claim templates are scoped to lane and world family. Build the substrate around the forced splits. Keep value-case numbers as
labelled priors. Put the owner questions below to the owner before the formats they touch freeze.

**Most important reversal condition.** The guard-first ordering rests on the unratified loss order (C024). If the owner
ranks upside above guard strength, the facts stand but sequencing and gate strictness should be re-weighed. On the
physical side, the growth-core plan assumes FVS builds and passes its own known-answer tests. Nobody has checked that
yet (C010, C103).

### Recommended posture

**Action class:** ROBUST for gym integrity, claim scoping and the substrate splits; CONDITIONAL for the items that wait
on owner answers. The integrity mechanisms have concrete, testable specifications. The exploits they defend against
are reproduced in toy executions, and the defences are needed under every wedge, region and threat model. The owner questions change
sequencing and some gates, not the core design.

### Confidence basis

- **High:** repository and registry observations (C001-C005, C027, C028, C081, C090, C092, C094), from `git show` at
  pinned commits and crates.io API queries. No `cargo` resolve ran, so runtime ids rest on locks and a static walk (C091).
- **Moderate to high:** gym-exploit mechanisms (C016, C068-C070, C075, C076, C079, C080, C083), from deterministic toy
  executions an auditor re-ran with variants. Toys establish mechanisms, not forestry magnitudes.
- **Moderate:** lane power (C057, C059, C062, C066, C099), from re-executed power scripts, fresh FIADB downloads and
  re-fetched sources. Within-lane correlation (rho, the design effect) is unmeasured and decisive.
- **Low:** value magnitudes (C033, C035, C036, C040, C041), from one stylized model with assumed gap parameters.

## Decision Contract

- **Decision owner / authority:** the project owner ratifies and the plan proposes. Sibling repositories belong to their
  maintainers and their AGENTS.md rules (E007; C008).
- **Success criterion:** a plan a fresh agent can implement without asking what something means. Its load-bearing
  choices are cited, its no-claim boundaries are explicit, and its gates and kill criteria can be falsified.
- **Most costly errors** (lead-proposed and unratified, C024): (1) an exploitable gym; (2) predictive authority beyond
  the evidence, or laundered evidence classes; (3) breadth that never closes a loop; (4) rewrite-forcing substrate;
  (5) licence or confidentiality violations; (6) duplicated suite capability; (7) missed upside.
- **Attributed values:** E002 (long-run productive use and money; autonomous end-to-end agents; built on the suite;
  expand FrankenSim and matdb; mining as the worked example) and E003 (free US and Canadian data). Also attributable:
  owner-agreed FrankenSim Rule 1 (C008, C023) and the research brief's US emphasis (C025).
- **Non-negotiables:** memory-safe Rust with no C or FFI; Franken-only dependencies plus a short allowlist; determinism
  classes; provenance-complete ledgers; typed agent interfaces with structured refusals.
- **Reversible choices:** crate boundaries and the wedge are cheap to change in months 0-3. The persisted formats
  (claim, ledger, CAS, Landbase), public verb names and refusal codes are not.

## Verified Material Findings and Decision Inputs

The six findings that most change the plan get full blocks; the rest are tabulated by plan area. Each statement
compresses the audited corrected statement, and the ledger holds the full text.

### C082: Mining's sealed-truth pattern is a developer guard, not an adversarial boundary

**Status:** VERIFIED · deductive · NOVEL · Critical.
**Statement:** fmine-gen's sealed truth can be regenerated or opened through its public API by any code in the
dependency graph, and by any agent that can run code against the same build or that holds the seeds and the generator.
Lifting the pattern unchanged does not seal truth from optimizing agents. This is conditional on agents being able to
run code or obtain seeds (C031). An agent confined to a no-code, no-filesystem MCP surface is protected by the process
boundary, and the type seal adds nothing for it.
**Evidence:** E043, E044 and E312, from a static trace at franken_mining 1ea859e7 (C081). `ScoringHarness::new` is pub;
`SealKey::mint` is a deterministic BLAKE3 of seed_root and tag; seed_root is public on observations; and
`fmine-verify/tests/gate_touch_01.rs` already opens truth from outside the crate. C015 reaches the same result from the
seeds-and-generator side. **Limit:** no cargo run exercised the path.
**Action implication:** seal confirmation truth at a process-and-secret boundary from M0. The scorer holds seeds, worlds
and confirmation draws, and seeds never appear in observations an agent can see (§12, §27, §28).

### C016: A finite-horizon scorer without a harness terminal value pays for liquidation

**Status:** VERIFIED · deductive · ELABORATED_KNOWN · Critical.
**Statement:** Scoring discounted cash over horizon T, with terminal value zero or bare land only, rewards liquidating
near T and skipping reforestation due after T (toy 1: +29.97%, +21.60%). Own-harvest impact alone does not remove the
gain (+3.87%). A harness-computed continuation value reverses its sign (-8.18%). A horizon-aware liquidator still wins
when the horizon is merely extended (+6.24% at T = 58), so the horizon check must re-score a frozen trajectory (C086).
**Related:** marking terminal inventory at a price set by the agent's own final quantity rewards withholding (+11.00%;
C068). Obligations settled after the horizon are free under cash-basis scoring (C069). Constant per-step discounting
with variable step lengths inflates back-loaded cash by a factor of 3.23 (C070).
**Action implication:** the score persists a harness-computed terminal value under the registered model, never one
that is zero, land-only or supplied by the agent. Liabilities post at the triggering action, terminal marks use a
harness price path, and discounting runs on elapsed simulated time (§20, §23, §27).

### C084: Confirmation lanes certify skill relative to the generator, not to forests

**Status:** PARTIALLY_SUPPORTED · deductive · NOVEL · Critical.
**Statement:** An OU-exploiting timing policy reaches z of about 8.8 on 256 fresh OU worlds and clears the alpha_i
threshold at every request index up to 10^6, yet loses about 14% under a martingale generator. Lanes defeat seed
memorization (C080) and multiple comparisons (C083). They do not defeat growth extrapolation, out-of-domain
optimization or price-process artefacts (C073, C075, C037).
**Related:** the payoff to timing depends on the assumed price process (C037). Naive AR(1) calibration builds in
spurious mean reversion, because 25-40 annual observations cannot identify it (C038).
**Action implication:** truth families span model classes, including a martingale price member, and promotion needs
rank robustness across them (C101). Every reported result names its generator family (§10, §19, §27).

### C065: Real-world skill claims are scoped to (estimand, lane, baseline, window)

**Status:** VERIFIED · recommendation · ELABORATED_KNOWN · Critical.
**Statement:** The gym may claim real-world skill only in the form "registered forecasts of X in lane L beat baseline B
by D with e-value E". Long-horizon and management-value claims are model-conditional. They carry an explicit evidence
class (ModelledUncalibrated or Transferred) and read "skill in world family W". The supportable architecture is
component calibration in real-world lanes (the FIA plot lane, the public-auction lane and disturbance monitors) plus
sealed synthetic truth for long-horizon policy skill. Every lane resolves against a first-publication snapshot (C056).
**Supports:** C014 (multi-decade quality is claimable only model-relative, or as a labelled hindcast); C064 (LEV and
additionality are counterfactual); and the lanes C057, C059, C060 and C062.
**Acceptance test:** every claim template carries estimand, lane, baseline, window and world-family fields, and the
renderer refuses unscoped wording (§7, §10, §11, §27).

### C091: The main closure resolves one asupersync id, given three exclusions

**Status:** PARTIALLY_SUPPORTED · deductive · NOVEL · High.
**Statement:** A static, feature-aware crates.io walk over the planned main roots finds exactly one asupersync package id
across 276 packages. The roots are 19 fsci-* 0.5.1 crates, franken-kernel, -evidence and -decision 0.7.0, and
asupersync 0.7.0 with default features off. The result holds only if three are excluded: fsqlite 0.5.1, fastmcp 0.14.0
(which requires asupersync =0.6.2) and franken_accounting (git 0.5.0). Main must run on nightly, because six fsci crates
use `portable_simd`. asupersync 0.7.0 brings about 40 third-party crates, not 4.
**Related:** fsqlite 0.5.1 requires asupersync ^0.6.2, and no `[patch]` can merge it into 0.7.0 (C004). Collapsing needs
an unreleased fsqlite at or after 2fd94f0f7 (C090).
**Action implication:** keep ingest (fsqlite) in a separate workspace until a crates.io fsqlite on ^0.7, or an admitted
unreleased pin, exists. Keep the MCP server outside main until fastmcp moves to 0.7. Re-inventory the dependency
allowlist (§29-§31).

### C057 (after C052 was rejected): The strict-rule FIA plot lane is feasible

**Status:** PARTIALLY_SUPPORTED · design_option · NOVEL · High.
**Statement:** Register per-plot periodic growth, mortality and removals for every plot due for remeasurement, before
its measurement date, and resolve from the first publication of that INVYR. Georgia measures about 960 forested
remeasurement plots per INVYR (C067). Under the strict rule with R = 1 January, 374-1,660 Georgia plots resolve by
R+24, but none by R+12 in 7 of 10 years. The design effect is unmeasured and decisive. At intra-class correlation
0.01-0.05, n_eff is 20-90 per state-year, so a margin delta below 0.2 needs pooled multi-state panels. The lane certifies
interval projection skill, not foresight and not 30-year yield.
**Action implication:** promote the lane in §10, pooled across states. Estimate rho from the first-resolution residuals
before enabling any gate (C066).

### Findings by plan area

**Gym scoring and the action surface (§27-§29)**

| Claim | Status | Finding (corrected, compressed) | Design consequence |
|---|---|---|---|
| C013 | VERIFIED | The harvest core is an MDP/POMDP; chemistry's bandit argument does not transfer. Closed-loop value depends on the world: 0 / ~0.7% / 27% of LEV | Accept closed-loop policies; keep worlds where adaptivity is worthless |
| C073, C074 | VERIFIED | Keyword-level actions change truth (SDIMAX, SETSITE, BAMAX, MANAGED). Four FVS-SN growth channels stay open | Typed verbs compiled by the harness; SI, PLANT and SDImax owned by the harness; parameter keywords refused and logged |
| C075 | VERIFIED | Optimizing a fitted model leaves the calibration domain. With a validity refusal, the policy gains under all three truths | Validity-domain refusals plus rank robustness |
| C072 | PARTIALLY_SUPPORTED | No runaway base-model diameter growth. Joint BA plus PBAL release reaches up to ×2.49 for suppressed trees | Encode BA and PBAL jointly in validity limits |
| C076, C077 | VERIFIED | With fat tails and few seeds, an optimal mitigation looks dispensable (54% at 5 seeds, 4.2% at 250). Risk-neutral means do not penalize correlated losses | Harness expectations where tractable; stratified event counts; CVaR beside the mean; disturbance coupled to salvage price and capacity |
| C079, C080 | VERIFIED | Steering a shared RNG stream cuts fire loss 22.5%; keyed draws remove it. Seed reuse and price replay pay memorization | Keyed draws; no snapshot/restore in evaluation; fresh sealed draws; reuse-gap detectors |
| C083 | VERIFIED | alpha_i = alpha/[i(i+1)] on fresh draws holds false promotion at 4.86% over 200 requests | Adopt the robotics lane design; budget ~140-490 sealed owner-worlds per request at +2 pp |
| C017, C018 | PARTIALLY_SUPPORTED | Own-harvest price impact is a hypothesis with no basket elasticity found. Pulsing pays only under mean reversion with high volatility and a short half-life; the gain flips sign at eta × share of about 0.015-0.02 | A declared impact family with a zero-impact control and a scale cap; harvest caps; an impact-sensitive detector |
| C078 | PARTIALLY_SUPPORTED | Own-history baselines, common-practice baselines and fixed leakage are gameable in the toy. The harness counterfactual is immovable, but its reference policy is an assumption | Harness counterfactual; reference policy registered and flagged as baseline-sensitive |
| C088 | PARTIALLY_SUPPORTED | Agent-set transfer prices shift segment profit; with differing segment taxes they change after-tax cash | The harness sets arm's-length transfer prices |
| C071 | PARTIALLY_SUPPORTED | IRR is unusable on endowed episodes unless opening inventory and land are valued as a time-0 outlay | NPV at declared rates |
| C028 | VERIFIED | The only gym precedent in code is mining's fmine-gen. The robotics and chemistry gym designs are unimplemented text | Gate borrowed designs as new work |

**Unit of work and compute (§14, §27)**

| Claim | Status | Finding | Design consequence |
|---|---|---|---|
| C048 | VERIFIED | Per 9,000-episode evaluation, an LLM acting every simulated year needs ~5.4×10^9-5.4×10^10 tokens; at record level the evaluation takes 0.26-11.4 core-h | The scored unit is a policy or plan artifact run by the harness; LLM-in-the-loop lanes are small-n and separately powered |
| C047 | VERIFIED | Price-independent levers need ~1-10 CRN paths and price-reactive ones 14-385. Certifying "no timing edge" within ±$0.5/ac/yr needs 1,060-18,300 paths | Paired CRN campaigns; equivalence tests only on records or strata |
| C046 | PARTIALLY_SUPPORTED | Per policy evaluation: tree records 0.3-11 core-h; individual-tree distance-independent ~100-1,400 core-h; distance-dependent 4,600-12,700 (numpy). Memory 1.2-4.8 GB per individual-tree world | Tree records are the default tier; run the Rust benchmark before committing to individual trees |
| C049 | VERIFIED | Simulating the wood basket at tree level costs 10-30× FS-1's own tree budget. A daily 30 m disturbance grid costs about as much as trees | Basket at strata or record level; disturbance event-driven or on a coarse grid |
| C012 | PARTIALLY_SUPPORTED | Free data support tree lists per stand, condition, polygon or imputed plot as the finest truth unit, plus coarser states. They do not support pixel-level individual-tree truth | Cap persisted truth resolution there; do not mandate tree lists everywhere |

**Real-world lanes and the registry (§10)**

| Claim | Status | Finding | Design consequence |
|---|---|---|---|
| C014 | PARTIALLY_SUPPORTED | Multi-decade quality can only be claimed model-relative, or as labelled hindcasts that disclose leakage. One-interval FIA component rates resolve prospectively | Keep the no-claim boundary; list FIA interval rates as a prospective lane |
| C056 | VERIFIED | FIA rows are routinely re-modified (C055). TTPT revises earlier periods, and LDAF's Q1-2026 pine sawtimber moved from $62.48 to $44.96 | First-publication hashed snapshot plus revision events, for every lane |
| C059, C099 | VERIFIED / PARTIALLY_SUPPORTED | By M24, TTPT reaches n_eff ~12-55 and LDAF ~7-35, with MDE delta 0.35-0.93. A gross-miscalibration alarm reaches power 0.8 only at n_eff ≥ 34 | Southern stumpage lanes are monitors; compute a correlation-adjusted n_eff from the calendar |
| C062 | PARTIALLY_SUPPORTED | BCTS plus WA DNR give ~290 verified resolutions a year (12-month MDE ~0.15 fixed-n, 0.21 anytime-valid). The lane says nothing about Southern private stumpage | The powered price lane, gated at delta 0.15-0.2 by M24 |
| C054 | PARTIALLY_SUPPORTED | Georgia's effective k is ~5 panels. Resolution surprise ~2.2% against a footprint of 1.0% | State totals are monitors, not skill gates |
| C060, C061, C063 | VERIFIED | Annual disturbance products give one outcome per region-year. A catastrophe rate ratio of 2 needs ~9 expected events (900-1,010 unit-years at 1%/yr). Mill events and severance cannot certify skill | Monitors only; tails stay ModelledUncalibrated or Transferred with a UU term |
| C066 | PARTIALLY_SUPPORTED | The registry row fields are listed. A gate's required n comes from the combined sequential procedure (~3.7× fixed-n at i = 5), not the product of inflations | A gate-register script that refuses under-powered gates |
| C029 | PARTIALLY_SUPPORTED | Three resolution lanes: model-relative (mills, procurement), hindcast (silviculture) and prospective public-price (stumpage marketing, within power limits) | Route each claim to its lane |

**Value case and parameters (§1, §15, §17, §20, §22)**

| Claim | Status | Finding | Design consequence |
|---|---|---|---|
| C033 | PARTIALLY_SUPPORTED | FS-1's $60/ac/yr central net cash is a judgment; the input envelope is $7-134. The verified Rayonier comparator harvests ~4 t/ac/yr at $74-77/ac EBITDA | Declare the denominator; do not infer it |
| C035, C036 | VERIFIED / PARTIALLY_SUPPORTED | A rotation error of ±3 or ±5 years costs $0.65-2.3 or $1.7-5.6/ac/yr. Thinning is positive in 98%, 69% or 39% of cases depending on assumed responses and prices | Rotation is a minor lever; thinning needs a calibrated response before it is scored |
| C039, C098 | VERIFIED / PARTIALLY_SUPPORTED | Carbon break-even is $4.7-21.5/tCO2e gross. The current protocol is CAR v5.1 (Common Practice baseline, leakage deduction) | Pin car_fpp_v5_1 by URL and hash; carbon stays contested |
| C040 | PARTIALLY_SUPPORTED | The headroom table is an assumption-labelled prior. Thinning is uncalibrated, and "overhead largest" is a hypothesis | Use it to choose instruments; verify G&A per acre from 10-Ks |
| C042, C043 | PARTIALLY_SUPPORTED | Measured uplift depends on the baseline by construction. With a fixed establishment cost, a random-walk control has small positive alpha (+0.05-1.04%) | Declared strong baselines; the harness computes the control's alpha |
| C044 | VERIFIED | For stumpage sellers the buyer captures cut-and-haul, bucking and destination value | FS-1 states its stumpage/delivered mix |
| C030, C032, C034 | PARTIALLY_SUPPORTED / VERIFIED / VERIFIED | The report's IRR is reproducible from its stated inputs and is driven by appreciation. Its figures are Assertion class, and its prices are not current | Tag report values as Assertion; at most Assumed after review, never Elicited |

**Substrate, suite, FrankenSim and FVS (§16, §18, §30-§32)**

| Claim | Status | Finding | Design consequence |
|---|---|---|---|
| C001, C002 | PARTIALLY_SUPPORTED / VERIFIED | FrankenSim is unpublished, path-only and on nightly-2026-07-06. Mining is Lift-only; robotics' consume-path posture is declared but not admitted | FrankenSim posture is an owner choice (U4), not inherited |
| C003, C004, C090 | PARTIALLY_SUPPORTED / PARTIALLY_SUPPORTED / VERIFIED | Siblings sit on asupersync 0.5.0, 0.6.2 and 0.7.0. fsqlite 0.5.1 forces 0.6.2 | The pin decides which siblings link in-process |
| C092, C093 | VERIFIED / PARTIALLY_SUPPORTED | fsci-opt 0.5.1 has only a dense LP, no MILP dual bound and cold-solved nodes | Defer the scheduling solver (R15) |
| C094 | PARTIALLY_SUPPORTED | Suite LICENSE files carry the OpenAI/Anthropic rider; fsci crate metadata says "MIT" | Record licence evidence from LICENSE files; redistribution posture is an owner decision |
| C007, C008 | VERIFIED | matdb covers the conversion end (no green strength; no soil, fuel or allometry). Rule 1 admits card data for existing laws only | Wood-conversion cards go upstream; growth and allometry stay downstream or need an exception |
| C009, C010 | PARTIALLY_SUPPORTED | FVS is US public domain with a third-party carve-out, and has tagged releases (2027.1.1). A Rust SN port means ~3.94 MB of Fortran plus NVEL. FVS has not been built | FVS is a pinned Oracle and a specification, never linked |
| C011 | PARTIALLY_SUPPORTED (question) | A published loblolly system exists (PMRC 1996-1). Its domain and terms are unverified | Verify domain and terms and hindcast before the wedge freezes |

**Spatial, data lane, accounting and governance (§13, §25, §31, §33, §34)**

| Claim | Status | Finding | Design consequence |
|---|---|---|---|
| C005, C006 | VERIFIED / PARTIALLY_SUPPORTED | No CRS or raster/vector I/O exists in the suite (mining has unpublished fmine-crs and a LAS reader). A GeoTIFF reader plus a WKT reader would cover the first Southern sources | Build, lift or Oracle-convert; FIADB needs no decoder |
| C095, C096 | VERIFIED / PARTIALLY_SUPPORTED | 30 m with exact coverage has the same zero area error as 10 m, at about 8× less memory | 30 m Landbase; confirm terrain and bearing fields with consumers |
| C019, C020, C021 | PARTIALLY_SUPPORTED / VERIFIED / VERIFIED | Free-to-read is not redistributable. Licence classes split the lane. Several sources are degrading | Per-source licence class; reference-only (locator plus SHA-256) mode; vintage and coverage fields |
| C027 | VERIFIED | franken_accounting has 13 units, none physical, and its status is RED | A forestry-side quantity ledger; FA carries money legs only |
| C026 | PARTIALLY_SUPPORTED | Under the current exclusions no land or account effect needs an authority token. Publication and upstream contributions still need gates | Forward-compatible verb and refusal names |
| C022, C023, C024, C025 | PARTIALLY_SUPPORTED / PARTIALLY_SUPPORTED / VERIFIED / VERIFIED | Siblings show breadth running ahead of closure (a risk hypothesis, n = 3). The owner's preference for closure is revealed but not ratified. The loss order is the lead's. Region is a value-versus-data choice | Closure gate as a precaution; closed owner questions |

## Conditions and Pivotal Unknowns

**Owner questions** (each claim's audited decision impact routes these to the owner):

| Claim | Question | Decision under each branch |
|---|---|---|
| C024 | Ratify the loss order, or reorder it? | As proposed, guard-first sequencing (R1-R9) and the M6 solver kill (R15) stand. If upside is ranked first, re-weigh gate strictness and timing; the facts are unchanged |
| C031 | Can gym agents run code or read repository files, seeds or ledgers? | If yes, process-and-secret sealing is mandatory. If agents are confined to MCP, the process boundary suffices. Design for "yes" until answered |
| C025 | First region: US South or BC/PNW? | South keeps the US emphasis, but its price lanes are descriptive through M24 (C099, C100). BC/PNW has a powered auction lane (C062). See N2 |
| C097 (U7) | Accept an Oracle GIS converter and the Transferred class for M0 spatial inputs? | If yes, geometry comes off the M0 gate. If no, M0 spatial inputs need in-repo decoders; a GeoTIFF + WKT reader covers the first Southern sources (C006) |
| C002 (U4) | FrankenSim posture: path/git-rev, Lift, Subprocess or Oracle? | Only non-crates.io postures exist (C001). Choose before §30 freezes |
| C094 | Redistribution and metadata posture under the licence rider? | Sets fixture publication and allowlist evidence rules |
| C023, C104 | Hard ratchets or soft budgets, and who may amend the allowlist? | Hard: a CI allowlist with an amendment rule. Soft: an alarm only |

**Empirical unknowns:**

| Claim | Unknown | Cheapest resolving step | Effect |
|---|---|---|---|
| C010, C103 | Does FVSsn build and reproduce snt01 and snt02? | A lab-host build and run of the makefile diffs | If no, the FVS Oracle and the surrogate option (C103) are unavailable, and C011's published-system route remains |
| C011 | Does a licence-clean plantation model's domain cover the wedge regime? | Read PMRC 1996-1's domain and terms; hindcast it against FVS-SN on FIA planted pairs | Decides whether a South-first growth core is calibrated |
| C057, C066 | Within-lane correlation (rho, the design effect) | Estimate it from the first resolutions | Sets whether single-state or only pooled gates are possible |
| C017, C018 | Basket price flexibility eta at FS-1 shares | No free estimate identified; keep a declared family | Decides whether the timing exploit flips sign at 3-10% share |
| C050 | Is compute or the number of calibratable world families binding? | Count the families calibratable from E249-E251 | If families bind, kernel speed work waits |
| C046 | Rust kernel cost per tree-year | Run the Rust benchmark under rch once the daemon is healthy | Decides whether to commit to the individual-tree tier |
| C087 | Do LLMs carry memorized public price history? | Compare real replay with date-masked matched synthetic paths | Required before any replay or hindcast lane reports skill |
| C089 | Do micro-harvest and high-grading pay under per-ton cost and DBH-only grading? | A foil scored with and without a move-in cost and a stem-quality state | If it pays, the cost and grade models need a move-in cost or stem-quality state |
| C040 | Management cost per acre | Read G&A in REIT and TIMO 10-Ks | Decides whether overhead is the largest lever |

## Recommended Actions and Experiments

Every row is an audited recommendation or design-option claim, shown with its status, in dependency order.

| R | Claim | Class | What to do | Reversal / acceptance test |
|---|---|---|---|---|
| R1 | C065 (VERIFIED) | ROBUST | Claim templates carry estimand, lane, baseline, window and world-family fields; unscoped wording is refused | Acceptance: the renderer refuses unscoped wording. Reverses only if counterfactual outcomes become observable |
| R2 | C056 (VERIFIED) | ROBUST | Every lane resolves against a hashed first-publication snapshot; revisions are events; hindcasts use archived vintages | Acceptance: a pinned EVALID resolves from its snapshot hash |
| R3 | C066 (PARTIALLY_SUPPORTED) | ROBUST | Registry rows carry snapshot rule, availability window, rule flag, baseline, scoring rule, cluster id and gate eligibility; a gate's n comes from its actual combined procedure | Acceptance: a gate-register script computes n_eff from the calendar and refuses gates below n. Reverses if measured rho differs materially |
| R4 | C085 (VERIFIED) | ROBUST | Run the degenerate-foil library through each task's scorer before any campaign; port the P03 toys as fixtures | Promotion: every foil at or below the reference within noise. Retire if foils find nothing the detectors miss |
| R5 | C086 (PARTIALLY_SUPPORTED) | EXPERIMENT_FIRST | Should-not-matter perturbation flags; the horizon flag re-scores a frozen trajectory, or the horizon stays hidden | Each flag fires on its planted exploit and not on the defended scorer |
| R6 | C101 (PARTIALLY_SUPPORTED) | ROBUST (rests on loss item 1) | The exploit gate is GATE-GYM-PX-01 over MisspecKind including PriceProcess, with a minimax rule, extended with the P03 foils | Acceptance: it flags the OU-tuned policy as model-conditional under a martingale member |
| R7 | C043 (PARTIALLY_SUPPORTED) | ROBUST | A declared strong baseline; lever-attributed scores; a random-walk control whose alpha the harness computes | Acceptance: the harness reproduces the C037 and C042 effects with intervals |
| R8 | C048 (VERIFIED) | EXPERIMENT_FIRST | Policy or plan artifacts are the scored unit; LLM-in-the-loop lanes are small-n | Prototype: an FS-1 rule-language policy at 300 paths × 10 worlds. Retire if it cannot be sandboxed |
| R9 | C102 (VERIFIED) | ROBUST | The historical disturbance bootstrap serves discovery and calibration only; confirmation uses a fitted clustered generator with held-out lineage and a UU tail | Acceptance: no seed-reuse or history gap; lag statistics reproduce on held-out regions |
| R10 | C057 (PARTIALLY_SUPPORTED) | EXPERIMENT_FIRST | FIA strict-rule plot lane, pooled across states | Promotion: ≥ 100 forested plots/yr with a reported resolution rate; estimate rho first |
| R11 | C062 (PARTIALLY_SUPPORTED) | EXPERIMENT_FIRST | Public-auction lane: register the winning bid and P(no sale) before close | Retire below 100 licences/yr with recoverable bids; count BLM and IDL |
| R12 | C100 (PARTIALLY_SUPPORTED) | CONDITIONAL (Southern wedge) | TTPT is the primary anchor with a vintage rule; LDAF validates, with Redacted cells; Southern prices are descriptive; re-key PM-6 to calendar slippage | Acceptance: Southern lanes descriptive-only, plus at least one powered lane by M24 |
| R13 | C096 (PARTIALLY_SUPPORTED) | ROBUST | 30 m Landbase aligned to TreeMap and LANDFIRE, with exact polygon coverage and sparse 10 m terrain | Acceptance: the FS-1 Landbase builds and B4/B6 consumers read it. Reverses if a consumer needs sub-30 m state |
| R14 | C097 (PARTIALLY_SUPPORTED) | CONDITIONAL (U7) | Geometry off the M0 gate through the oracle lane (Transferred); lidar moves to MVC-1; a synthetic cruise model | Acceptance: a sealed FS-1 Landbase by month 2 without in-repo decoders |
| R15 | C093 (PARTIALLY_SUPPORTED) | CONDITIONAL (C024) | Kill B4-SOLVE at M6; re-gate at M9-M12 on ≤ 250 blocks; HiGHS as a test-only Oracle, never linked | Acceptance: the root-gap target is met at M9-M12. Reverses early if fsci ships sparse LP and dual bounds |
| R16 | C104 (PARTIALLY_SUPPORTED) | CONDITIONAL (owner) | Milestone-locked crate and verb allowlists; a WIP cap of ≤ 12 (M0) and ≤ 8 after, as an alarm; no LOC ceilings; add an amendment rule | Acceptance: CI refuses an unlisted crate or verb. Reverses on an owner breadth-first preference |

**Dependency order:** owner questions C024, C031 and C025 before M0 freezes formats; R1-R3 with the Part II schemas;
R4-R9 before the first scored campaign; R10-R12 from M0, when the resolver tape starts; R13-R14 with the Landbase
contract; R15-R16 at their milestones.

**Alternatives considered in the claims:** amend GATE-FF-EXPLOIT rather than replace it (C101); pool TTPT and LDAF, or
choose a PNW/BC wedge (C100); build a GeoTIFF/COG reader first (C097); a forestry-side sparse LP or rolling-horizon
formulations (C093); LOC budgets, or a WIP cap alone (C104).

**Needs audit.** These new synthesis items are not audited. They are not recommendations; they are listed so they can
be audited.
- **N1** (from C039 and C078): the carbon renderer emits two separate quantities. Credit revenue under the pinned
  protocol enters cash. Harness-counterfactual additionality enters carbon claims, with a baseline-sensitive flag.
- **N2** (from C062, C099 and C100): under a Southern wedge, the only powered price lane within 24 months lies outside
  the region, so price-dependent Southern claims stay descriptive through M24. If audited, it belongs in C025's
  evidence table.

## Rejected Tempting Claims

### X001: "Strict register-before-resolve FIA forecasts cannot resolve inside 24 months" (C052)

**Why it looked plausible:** Georgia's evaluations were created 6.8-14.4 months after 31 December of their END_INVYR.
That suggested plots measured in year R resolve only after R+19-26 months, so only 5 of 12 years would resolve inside
24 months.
**Audit result:** REJECTED (AUD03a-C052).
**Why it failed:** the premise that INVYR equals the calendar year is false. 8-66% of each Georgia INVYR's plots are
measured in INVYR+1, and evaluations are created 0.6-4.0 months after the last plot measurement (C051). Under the strict
rule, Georgia resolved 374-1,660 forested plots by R+24 in every year 2015-2024, and AL, SC and VA resolved hundreds.
The claim's own reversal test is also met: AL, AR, NC, SC and MS have median lags of 9 months or less.
**Reusable lesson:** time resolution from plot measurement dates, not from the inventory year. Do not give up the strict
rule. Do not gate on TN or TX alone, which are slow and lumpy.

**Original wordings the audit defeated** (do not reintroduce them into the plan):

| Claim | Tempting original wording | Corrected position |
|---|---|---|
| C041 | "'Massive' improvement is not supported for a competently run FS-1" | HYPOTHESIS: "massive" is undefined, and every driving input is assumed |
| C030 | The report's IRR is not reproducible | It is reproduced from the report's own inputs (C032); the schedule is undisclosed |
| C036 | Thinning is positive in 94-100% of cases | Only 39% under thinning-market prices; the sign is uncalibrated |
| C043 | Random-walk control alpha is at most zero | Small but positive with a fixed establishment cost; the harness computes it |
| C086 | "Extend the horizon and look for a ranking flip" | A horizon-aware liquidator survives that; re-score a frozen trajectory |
| C091 | asupersync 0.7.0 adds 4 dependencies | About 40 third-party crates |
| C062 | 300-600 auction resolutions a year, with MDE 0.10-0.14 | About 290 a year; gates at 0.15-0.2 |
| C001 | FrankenSim's lock holds two asupersync ids | Only its uncommitted working tree does; the committed lock has one |
| C015 | The seal protects at least in-process engines | Not even those: the key is deterministic from public inputs |

## Tail Hypotheses Worth Bounded Investigation

### H001: An FVS-SN surrogate as the gym's growth truth family (C103)

**Status:** HYPOTHESIS. It is not part of the main conclusion.
**Mechanism:** an action-responsive surrogate, fitted offline to FVS-SN runs, replaces FVS-SN as a truth family. An
agreement gate checks it against the subprocess, and FVS stays an offline Oracle.
**Verified dependencies:** FVS cannot be linked (C010). It is public domain with a third-party carve-out (C009).
Validity-domain behaviour is documented (C072, C073).
**Asymmetric value:** fast, Rust-native truth stepping with no Fortran build in the loop.
**Uncertainty:** the FVS build is unverified, and surrogate fidelity is unknown.
**Disconfirmers:** agents can exploit surrogate error under policy-induced distribution shift.
**Next test:** build FVSsn on a lab host and reproduce snt01. **Promotion:** the agreement gate passes on trajectories
that candidate policies induce, including adversarial and extreme sequences and the P03 channels. **Retirement:** error
above the registered tolerance on that distribution, or validity-domain exits hidden.

### H002: Competent-baseline FS-1 headroom is about a quarter of net cash (C041)

**Status:** HYPOTHESIS. It is not part of the main conclusion.
**Mechanism:** this is conditional on C040's assumed gaps and a competent baseline. Central robust plus market-model
headroom is about $16.3/ac/yr: 27% of $60 net cash, about $1.63M a year, or $33-41M capitalised at 4-5%. Doubling cash
would need one of: the class highs jointly (P01 says they are not jointly achievable); the contested levers at their
high end; a weak baseline; or vertical integration (FS-3).
**Value of resolving it:** it sets the thesis wording and the owner's success threshold.
**Disconfirmers:** robust-class headroom above $40/ac/yr in calibrated worlds that include a random-walk control. Naive
baselines and the wider "entire companies" scope (E002) also widen headroom.
**Next test:** a registered gym test, strong baseline against an agent, with a random-walk control. It cannot run until
calibrated worlds exist.
**Plan consequence:** do not assert that massive gains are impossible, and do not promise them. Ask the owner to define
the threshold (C024).

## Evidence and Provenance

### Evidence index (groups the findings rest on)

| Evidence | Class | What it establishes | Limits |
|---|---|---|---|
| E002, E003; E181-E203 | OWNER (5 REPORT in E181-E203) | Objective, autonomy aim, substrate, free US/Canada data; the research brief's US emphasis | No region, authority model or loss order stated; the brief was written for a research report |
| E034-E180, E295-E298, E301, E302, E312, E314-E316 | ARTIFACT / EXECUTION / DERIVATION | Sibling manifests, locks, code paths, licences and governance at pinned commits | Read-only; no cargo builds |
| E256, E286, E299, E300, E311 | DIGEST / EXTERNAL / ARTIFACT | FVS licence, releases, sources and SN equations | No FVS build |
| E249-E294, E307, E309, E318, E320 | EXTERNAL / DIGEST | Public data cadence, licences and revisions; FIADB downloads; CAR v5.1 | DIGEST items not re-checked |
| E303-E306, E308, E310 | EXECUTION | P01 lever, compute and table scripts; P02 power; P03 exploit toys | Stylized models; [A] inputs |
| E204-E248 | REPORT / DERIVATION | The owner-supplied industry report, and arithmetic on it | LLM-generated; Assertion class (C030) |
| E317, E319 | DERIVATION / ARTIFACT | Landbase memory; gate definitions in the planning texts | Design text, not measurement |

### Canonical claim index (by status)

- **VERIFIED (55):** C002 C005 C007 C008 C013 C016 C020 C021 C024 C025 C027 C028 C031 C032 C034 C035 C037 C038 C039
  C044 C045 C047 C048 C049 C050 C053 C056 C058 C059 C060 C061 C063 C064 C065 C067 C068 C069 C070 C073 C074 C075
  C076 C077 C079 C080 C081 C082 C083 C085 C087 C089 C090 C092 C095 C102.
- **PARTIALLY_SUPPORTED (46):** C001 C003 C004 C006 C009 C010 C011 C012 C014 C015 C017 C018 C019 C022 C023 C026
  C029 C030 C033 C036 C040 C042 C043 C046 C051 C054 C055 C057 C062 C066 C071 C072 C078 C084 C086 C088 C091 C093 C094
  C096 C097 C098 C099 C100 C101 C104.
- **HYPOTHESIS (2):** C041, C103. **REJECTED (1):** C052.
- **Correlated paths, not counted as corroboration** (`audit/BATCHES.md` §4): p02-power-sim (11 claims), p01-levers-sim
  (10), r6-digest (11), p02-ga-pop-eval-csv (8), sibling-lockfiles (5), mining-seal-source (4) and
  p03-toy3-price-models (3). C099 restates P02's power numbers and is not a second path.

### Known versus novel

Confirmed known (5): C011, C019, C021, C027, C071. Elaborated known (26), including C016, C056, C065, C083 and C085,
each of which adds a mechanism or evidence path to a sibling-plan idea. Novel (73): the rest. Novelty is not evidence.

### Audit provenance

- **Canonical ledger:** `MOR_CLAIMS.jsonl`. Statements are the auditors' corrected statements, and `original_statement`
  keeps the proposer's wording.
- **Raw proposals and audits:** `.mor/run-20261127T233000Z/`, holding `raw/` (P00-P03), `audit/` (AUD01, AUD02,
  AUD03a, AUD03b), `repro/` and `CONFLICTS.md`. The final snapshot is in `final/`.
- **Author/auditor separation:** four generation passes (P00-P03), plus the Brenner adjudication normalized as a source.
  Four auditor identities, none of which audited a claim it wrote; the validator checks for collisions. Each audit
  record holds the evidence inspected, the execution performed and the remaining uncertainty.
- **Conflict check:** no genuine conflicts (`CONFLICTS.md`). The 22 apparent tensions examined resolve as different
  questions, scopes, horizons or assumptions.

## Limits of This Analysis

- **No cargo command ran.** The build host was heavily loaded and rch reported RCH-E500. The closure and runtime-id
  claims rest on committed lockfiles, manifests, crates.io metadata and a static walk that only approximates Cargo's
  resolver (C091). No Rust kernel was benchmarked: C046 used numpy plus a C analogue built with clang.
- **FVS was not built or run.** snt01/snt02 were not reproduced, and the NVEL submodule's licence and size were not
  checked (C009, C010, C103). The PMRC 1996-1 PDF was not read (C011).
- **Lane correlation (rho, the design effect) is unmeasured for every lane.** Power conclusions hold across the swept
  range, not at a measured value.
- **The value model is a single stylized model with assumed gap parameters.** Management cost per acre is unverified
  (C040).
- **The owner has not ratified the loss order, exclusions, region or threat model.** Recommendations that rest on them
  are marked CONDITIONAL.
- **Exploit toys establish mechanisms, not forestry magnitudes.** Adaptive resubmission was not modelled (C083), and
  the toys give agents perfect knowledge of reused paths (C080).
- **Source currency.** External pages are as of 2026-11-28, and DIGEST-grade sources were not re-checked. Only "updated"
  LDAF PDFs were visible, so the -28% revision may compare two revisions (C100). Sibling repositories move daily; pins
  are as cited.
- **Not claimed:** any real-world headroom figure; any legal reading of the licence rider; that any part of the plan is
  implemented or works.
