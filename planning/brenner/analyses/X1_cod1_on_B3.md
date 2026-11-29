# X1 · Cross-examination of B3, the gym

| Field | Record |
|---|---|
| Assignment | cod_1 · Phase 5, wave 1 · RS-20261127-how-should-frankenforestry-be |
| Target | `analyses/B3_gym.md`, 673 lines as audited. Locator shorthand B3 refers to this file. |
| Evidence | Question of Record, MOR_CASE E###, B1/B4/B5/B6/B7 interfaces, B2 artifacts available at review, pinned sibling source and primary data pages |
| Execution | `python3 -I deliverables/scripts/b3_gym_probe.py`, 77.06 s wall, exit 0. SHA-256 `b1dc4b33139b4154a0c310bce0f3dc8e1d0ee4c1c79c42943f681d54a870a581`. Additional bounded standard-library calculations below. |
| Verdict | Keep contingent artifacts, the event kernel, and prospective forecast scoring. Amend the promotion rule, invalid-world handling, terminal accounting and M6 obligations before calling the gym confirmation-ready. |

## 1. Locator audit

A VERIFIED numerical result refers to the given toy or arithmetic. UNVERIFIABLE marks unverified claims [U].

| ID | Target claim and opened locator | Audit |
|---|---|---|
| L01 | Robotics VecEnv and E-1…E-9, B3 §6.1, E083–E085. `franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:12406–12475`. | **VERIFIED.** Reset and snapshots are explicit, with separate ending masks. E-4 zero-weight applies to policy updates. See A2 for qualification. |
| L02 | Physical discounting, B3 F-10, E086. Robotics plan :12477–12485. | **VERIFIED.** Discounts follow duration, rates are integrated, events count once. Increasing decision frequency can change the problem. |
| L03 | Fresh clusters and α spending, B3 §6.9, E087–E089. Robotics plan :13310–13344, :13873–13900. | **VERIFIED.** The protocol does not define forestry's estimand, test, or campaign-level scope. |
| L04 | Mining world condition and harness inventory, B3 §3.2, E043–E044. `franken_mining/crates/fmine-gen/src/worlds.rs:16–34`, `harness.rs:25,64,78,92–159`. | **VERIFIED.** Named APIs and types exist. The step/reward/VecEnv/Env search was negative. Cited paths match B3's pin at checked HEAD 1019f552. |
| L05 | Sealing with compile-fail tests, B3 §§3.2, 6.15, E044. `fmine-gen/src/seal.rs:1–20,48–68,76–99,104–129`. | **VERIFIED** compile-fail fixtures are present. **WRONG** as runtime authority: mint is crate-visible, a matching key opens truth, and the object exposes its seed root. |
| L06 | Mining forecasts registered before outcome, B3 §§3.2, 6.9, E027–E028. Mining plan :934–945, :955–1000. | **VERIFIED.** Distribution, source, horizon, score and author register before outcome. Existing outcomes scored later stay retrospective. |
| L07 | Chemistry reasoning, B3 §3.1, E091–E094. `franken_chemistry/planning/brenner/analyses/B3_gym.md:94–99,252–258`. | **VERIFIED** for the recipe tasks, with a process-control exception. This does not require a VecEnv implementation in forestry. |
| L08 | FrankenSim VOI methods and sensor taxonomy, B3 §§3.4, 3.10, E175. `frankensim/crates/fs-voi/CONTRACT.md:15–54`, `fs-evidence/src/action.rs:157–179`. | **VERIFIED.** The interface ranks a fixed menu by estimated EVPI reduction per cost and has SensorCampaign. It supplies no field sampling law. |
| L09 | Scenario, racing, risk and keyed randomness tools, B3 §§3.10, 6.11, E173 E175–E176. `frankensim/crates/{fs-scenario,fs-eproc,fs-race,fs-robust,fs-rand,fs-session}/CONTRACT.md` purpose and public API sections. | **VERIFIED** source interfaces for seeded scenarios, empirical CVaR, e-races, keyed RNG and budget estimates. Runtime receipts and forestry admission remain open. |
| L10 | No FrankenSim optimizer contract advertises MDP/DP, B3 §3.5. Repeated B3's `rg -n 'bellman|value iteration|dynamic programming|markov decision|\bMDP\b|real option|longstaff'` with case-insensitivity over `crates/*/CONTRACT.md`. | **VERIFIED** negative search over the contracts. **UNVERIFIABLE** as a claim about every library or undocumented routine. |
| L11 | FrankenLife exact ticks, refusal on damaged checkpoints and branch-at-tick, B3 §3.10, E098–E099. `frankenlife/README.md:50–55,73–82,101–108`. | **VERIFIED** documentation, without runtime replay. Branching supplies no independent identification. |
| L12 | Requirement verdict tri-state, B3 §6.8, E168. `frankensim/crates/fs-evidence/src/uncertainty.rs:889–900,1458–1468`. | **VERIFIED.** Indeterminate cannot pass as compliant. Specify the comparator and measurement interval separately. |
| L13 | asupersync spawn/join and cooperativity, B3 §§3.3, 6.11, E108 E113. `asupersync/README.md:51,1223–1233`. | **VERIFIED** p50 under the reported 4-worker setup. 30,000 × 4.4–10.7 μs = 0.132–0.321 s. **UNVERIFIABLE** as production or p95 cost. |
| L14 | TTPT bimonthly and Jul–Aug 2026, B3 §§3.2, 6.19, E289. Source index checked. | **VERIFIED** volume-weighted East Texas stumpage, including Jul–Aug 2026. **UNVERIFIABLE** two-month release lag. [TTPT publisher](https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/). |
| L15 | LANDFIRE 2025 annual disturbance out 2026-09-30, B3 §3.2, E287. Publisher data alert checked. | **VERIFIED** AK/CONUS 2025 release on 2026-09-30. **UNVERIFIABLE** universal one-year resolution. [LANDFIRE](https://landfire.gov/). |
| L16 | MTBS since 1984, B3 §§3.2, 3.9, E266. Project scope checked. | **VERIFIED** start year. **WRONG** as all-disturbance detection: MTBS maps qualifying large fires (≥500 acres East, ≥1,000 West). [MTBS](https://www.mtbs.gov/project-overview). |
| L17 | FIA density, remeasurement and imminent model-racing sample size, B3 §3.2, E252–E254. FIADB guide, FIA program and DataMart opened. | **VERIFIED** approximate sampling grid and regional cycle. **UNVERIFIABLE** a preregisterable cohort resolving in 1–3 years or independent sample size of 550–770. [FIA program](https://research.fs.usda.gov/programs/fia), [FIADB guide](https://research.fs.usda.gov/sites/default/files/2024-12/wo-v9-3_dec2024_ug_fiadb_database_description_nfi.pdf). |
| L18 | P0/P1 stand yield, LEV and reservation prices, B3 §§0, 3.1. Probe :18–40, :156–170, :238–269 and rerun. | **VERIFIED** Y(28)=100.00062, T=28, $333.5/acre and $347.7 vs $273.5. **WRONG** as “schedules lose 27%”: uplift over fixed is 27.1%; loss relative to DP is 21.3%. P1 sweeps fixed T=10…45. |
| L19 | P2 exact zero and monotone KA-3, B3 §§0, 3.1, 6.16. Probe :264–279 plus unrounded replay. | **VERIFIED** P2 at x=0 within 1e-6 (−6.3335e-7), harvest ages 28…60. **UNVERIFIABLE** full monotonicity from six printed ages. |
| L20 | P3 contrasting SD and power, B3 §3.5 and §6.18. Probe :310–360 and independent normal-quantile arithmetic. | **VERIFIED** effect 94.98, SDs 232.3/81.76/60.82 and large-sample plug-in ceilings 37/5/3. First-request 1% effect requires ceiling 242, not printed 241. |
| L21 | P5 forest “mill closure” and “fat fire tail,” B3 §3.7. Probe :54–66, :181–218, :243–249. | **WRONG** mechanisms. T2 changes the AR long-run mean from start with no closure, mill or quotas. T3 increases independent Bernoulli fire probabilities; no clustered severity/tail law. |
| L22 | T1 +$9.9 over the best fixed rotation, B3 §§0, 3.1. Probe :251–258, :281–304. | **WRONG** as a T1 optimization result. T28 was selected under T0. The +$9.9 comparison to T28 and −$38.2 against rule25 are **VERIFIED**. |
| L23 | P6 zero EVPI in the age-index case, B3 §3.4. Probe :362–396 and extension using its own formula. | **VERIFIED** at given multipliers and $20.49 size-index EVPI, $119.7/$25/$59.8 acquisition EVPI. **WRONG** that T is independent of yield multiplier: T=30 at m=0.25, T=28 at m=0.8. |
| L24 | P7 liquidation and gate inference, B3 §§3.6, 6.18. Probe :323–335 and full rerun. | **VERIFIED** T0 liquidation 1.1%/99.5% (with/without TV), T1 10.5%/96.6%, 1,500 worlds per condition. **WRONG** mean-power inference. See A3. |
| L25 | FS-1 nominal basin shares imply market power, B3 §3.8, E219 E226 E228. Recomputed E worksheet capacities. | **VERIFIED** 357,143 / 5.683–6.794m = 5.26–6.28%. **UNVERIFIABLE** as actual market share or marginal capacity. |
| L26 | Replay has 41 years in common, B3 §3.9, E258 E266 E267. Daymet and MTBS opened and quoted date ranges intersected. | **WRONG** with cited vintages. Intersection 1985–2024 is 40 years before matching prices. Still one 30-year or eight 5-year windows. [Daymet](https://daymet.ornl.gov/overview), [MTBS](https://www.mtbs.gov/project-overview). |
| L27 | Beads updated to target `state:` values, B3 §5. Workspace `br show` for all seven before X1 append. | **WRONG** as a persisted verdict receipt. All seven had state: active at audit time. X1 preserves it. |

## 2. Refutations and limits

**A1 · Event kernel and policy submission.** P1 proves value for a finite threshold policy in one toy. It
neither requires materializing vector batches nor compares artifacts with live planning. Begin with one
deterministic event transition and optional batching. Checkpoint controller state: identical current quote and
age can conceal different earlier exercises of a reservation. Use approved observations or bounded state to
distinguish those histories. Artifact exceptions take a predeclared action or refuse. A live delegate requires
its own frozen controller/tool/budget regime. Test timeouts, unavailable evidence and simultaneous commitments.
The attack on structural sequentiality fails: physical inventory and obligations carry forward. E030 E084 E092
E211.

**A2 · Invalidity, causality and environmental contract.** B3 F-4 grants zero weight to an out-of-card state
that an action can reach. In a planted two-cluster benchmark, one candidate outcome is −100 and the other is +1.
If only the −100 path triggers invalidity and drops from the mean, the candidate changes from −49.5 to +1. For
confirmation keep one fixed denominator. A genuine request-independent harness error makes the affected
evaluation Inconclusive unless an independently recorded replacement rule applies to all arms. Candidate-caused
unsupported transitions produce typed refusal and a defined fallback, or candidate ineligibility. Keep distinct
`study_fault`, `unsupported_action`, `external_truncation` and `absorbing_end`. Seal the actor interface to
information legitimately delivered to that role, including authorized private synthetic cruise results and bids.
F-8's literal “published data only” conflicts with the ownership and company action spaces. F-9 should check
histories with equal delivered observations and policy randomness, then vary undisclosed truth. Test equal actor
receipt bytes and refusal metadata before any differing causal observation. E030 E084 E087.

**A3 · Terminal accounting and detector classification.**

- The liquidation demonstration is strong for the fixture it runs. A per-world win probability gives no bound on
  the sign of a sample mean without payoff magnitudes. A toy policy with 1% chance of +1,000 and 99% chance of
  −1 averages +9.01 and sees at least one positive result in a 50-world sample with probability 39.5%. Power a
  gate against a prespecified *paired mean and dispersion*, and also measure improper wins. An exact planted
  fixture validates that fixture. Under independent trials, 0 false flags in 20 gives a one-sided 95% upper
  bound of 13.9% on a population false-flag rate. Twenty out of twenty cannot justify “zero rate” outside that
  battery.
- A harness-owned terminal rule is necessary and insufficient. A stateless `BaselineContinuation` can lose
  accrued timber/rights, miss debt or plant a profitable last-period liquidation opportunity via overly generous
  estate value. A known-answer option costs $100 at t=0 and yields $600 at year 35. At 5% effective, its NPV is
  +$8.77. A 30-year truncation that discards the contractual receipt gives −$100. A correct year-30 continuation
  includes the same dated receipt and yields +$8.77. Test policy hands-off, physical inventory,
  option/reservation rights, arrears, and closure/debt/warranty obligations at the cut. The forecast
  continuation should use one frozen feasible policy per continuation arm and its authorized information. Report
  where the ranking depends on the chosen policy envelope, and show how much score comes from terminal value.
- Termination for an absorbing insolvency/exit gets a settlement waterfall and evidence of each transfer or
  retained liability. “All land disposed” and “converted to nonforest” need a task scope. For a timber operating
  episode these could be terminal; for a timberland company with debt, residual contractual risk or a permitted
  re-acquisition, they need not be. Only a declared absorbing state with final liabilities charged ends value.
  Partition the event at H exactly once by phase and event identity, with a pre- or post-event checkpoint
  matching that accounting. Adopt B4 `ContinuationSpec` and B6 obligation transitions. A transfer recorded under
  the applicable rules can change the obligor without erasing the obligation.
- Prefer exact money postings and canonical rounding plus a numeric PV result. The expression exp(−ρt) does not
  turn discounting into exact fixed-point arithmetic. For a 5% effective annual rate use ρ=ln(1.05); year-30
  discounts are 0.231377 with that mapping and 0.223130 at continuous ρ=0.05. Record day count, cash settlement
  basis, normalization denominator and rounding. FS-3 per-share score needs fully diluted shares, capital flows,
  leverage and exit/reinvestment rules. Dropping liabilities or changing the denominator can fake “skill.”
- Use hard invariants for identity renaming under a policy/action mapping, reversible unit conversions, or pure
  integration subdivision with identical decisions. Longer horizons, different terminal policies, giving an
  agent extra decisions, coarser growth models and rake/lead-time variations can legitimately change ranking. A
  label-only bijection and a real-world time/scale transformation are different experiments. Give the latter
  detectors a sensitivity status, without automatic exploit conviction. Keep `inventory-created` on a physical
  closure ledger with measurement/reclassification distinct from growth. E029 E086 E090 E205 E211 E212.

**A4 · Promotion rule, power and administration.** Use a frozen test of improvement over the strongest
applicable baseline and noninferiority to the specified baseline across the agreed class set. Pick paired
margins, minimum relevant effect, endpoints and class allocation before draw. The maximum sample baseline mean
is a selected comparator. A predeclared intersection of paired baseline tests is valid for the claim “beats
all,” using intersection–union logic. Separate claims on individual conditions or fallback margins need their
own simultaneous accounting. Set a lower confidence bound above the declared noninferiority margin. Failure to
show a loss is insufficient. Establish one spend ledger for the claimed task across revisions of equivalent
baselines, policies, endpoints and family digests. Two independent .05 campaigns would give a .0975 chance of at
least one false positive under that simplified null. Distinguish public release of a new version from spending
reset. Use one immutable receipt per accepted index and bind registration, seed commitment, statistical spec and
executed controller digest atomically. Pre-admission can reject before a draw using only public information.
After accepted commit, cancellation, fault and inconclusiveness consume the declared index.

Numerical checks use `statistics.NormalDist().inv_cdf(1-alpha_i)`, the stated z-power 0.842,
`ceil(((z+0.842)*SD/delta)**2)`, and B3's assumed 3 s per episode.

| Scenario | Sample and cost implication |
|---|---|
| Toy 1% at 14.747 $/acre and SD 81.76 | Request 1 raw n=241.32 → 242 per condition. Request 10 raw n=531.75 → 532. At four conditions, six policies, 3 s per episode, physics is 4.84 and 10.64 core-h, respectively. B3's ≤8 core-h target fails at request 10 even before haul, scenario generation, TV, detectors, retries or B7 role ablation. |
| T1-like 38.2 $/acre and SD 226.8 | n=219 after ceiling at one-sided 0.05. At request 1's α=.025 it is 277, and at request 10's α=.0004545 it is 610. The reported 219 is outside the request-specific α. |
| B5's n=80 pair minimum | At SNR=.5, normal plug-in power is 93.8% at request 5 and 87.6% at request 10, compatible with B5's narrow example. At B3's roughly .180 SNR, it is 36.4% at request 1 and 4.4% at request 10. An 800-world across-request budget cannot be read as 80 in every condition of every request. |
| Live fallback n≤20 | At the B3 toy's 1% SNR and request 1 α=.025, normal plug-in power is about 12.4%. “Two campaigns per quarter” changes request frequency, while the component test remains underpowered. Keep comparative live evidence descriptive until precomputed budget supports the claim. |

The assumptions behind the planning formula include independent clusters, variance representative of the target
alternative, and a specified one-sided estimand. If all four independent required tests separately have 80%
power, joint power is 0.8^4=41.0%; overlapping draws change this relationship. Positive dependency and tail
mixtures should be measured at cluster level. Use deterministic exact/null fixtures for correctness, separately
from empirical power. Compare policy eligibility first, report feasible scores second, and make withdrawal or
budget exhaustion a receipt with disposition. E045 E070 E087–E089.

**A5 · Sealing and independent evidence.** A seal is a conditional simulation boundary. Register B2 response
uncertainty and B6 joint historical event sets, including cross-cases coupling closures, hazards, mortality and
markets. Preserve donor lineage and reserve event/year/region blocks before drawing, or scope scores to
resampling an empirical distribution. Repeated draws are fresh simulations and add no independent historical
disasters. Commit hidden classes with a nonce where the menu is small, and segregate seed roots, truth and
traces from the policy. Compile-fail is scoped to trusted-code API access. E043 E044 E253 E266 E270.

**A6 · Forecasts and model pruning.** Bind TTPT to the actual release vintage, region, basis, product, sale
weighting, interval and publication/revision rule. A prospective score can refute that observable prediction
contrast. Equal reporting means can coexist with incompatible local quotes or responses to intervention. Failure
to reject a unit root establishes neither its truth nor a harvest policy. Keep classes with indistinguishable
forecasts or no support for pruning. Version and retest a changed family. A known TTPT outcome is historical
even if the test is written before reading it. Pin an untouched as-of split or register prospectively. Declare
FIA paired strata and coverage, LF/MTBS eligibility and publication dates. The attack fails against prospective
forecast scoring itself. E027 E028 E030 E252–E254 E261–E263 E270 E289.

**A7 · Regret, evidence value and markets.** The regret identity holds in expectation with the correct Markov
state and continuation. A truth oracle that sees which half of equally plausible hidden states pays $100 beats a
lawful actor's attainable $50. Label this an information gap. In T1 dp_agent already averages $94.52 of regret.
To detect forced liquidation, compare the same controller with and without the forced action. SD ratio .744 is
fixture-specific. C's EVPI ceilings support evidence actions, but use observation-specific EVSI less cost and
delay. Market impact also lacks identification. A 6% owner facing perfectly elastic residual supply could be
price-taking, while a 1% owner could saturate a product/seasonal outlet. Pair exogenous processes across
endogenous prices, test coupling variance, and use B4 quote/market rules. E199 E213 E229–E231 E238 E261 E289.

B4 §3.2 constructs the same observed price and quantity with different responses to a demand shock. Test
alternative residual supply and demand before adopting a single simulated clearing law.

## 3. Integration seams

| Seam | Evidence and failure mode | X1 disposition |
|---|---|---|
| Naming and runtime | B3 §6.3 explicitly marks `ffor-` placeholder. B1 §6.2 and summary choose `fforest-`, `fforest`, `FFOREST-REF` and one main asupersync 0.7.0. B1 also chooses a WIP cap, controlled scope, lifted/pinned worker patterns. | Use B1's names and consume postures. Keep the gym as modules until the stand and micro-basket slice establishes the dependency boundary. `gym-core` can use a pure transition interface, with cancellation, scheduling and budget plumbing behind B1's runtime bridge. Do not link FrankenSim's worker runtime into the gym. |
| Landbase vs B3 observations and hazards | B1 §6.6 has `Coverage`, `Adjacency`, `NetworkEdge` with length/grade/season and exact area. B4 §§6.2–6.5 needs closure-aware routes and candidate harvest blocks. B6 §§6.1–6.4 needs matched footprint/hazard cells. B3 §6.13 has an open-ended Road action and §6.10 omits B1's fragmented-unit flag. | Pass a Landbase ID, typed coverage/graph and event footprints resolved to cells/units. Pre-compile destinations/feed quotas, allowed road upgrades and opening components. Ingest compiles new road alignments and returns versioned amendments. A state-free edge ID cannot imply a wet reopening, new geometry or safe slope. Add a fragmented/corner/sliver control against the geometry oracle. |
| B2 inventory and uncertainty | No `analyses/B2_forest_state_and_growth.md` available in the analysis directory at cross-check. B3 §§6.6, 6.13 promises B2 belief and a growth-family seam. E253–E256 and B1 §6.6 block actual FIA point-to-pixel matching. B2 probe scripts exist and are not a signed interface. | Mark B2 interface check pending. Require observation vs truth state, privacy-safe support, dated growth transitions, physical basis, cross-rung equivalence and applicability before qualification. Keep TreeMap imputation tied to declared aggregate support. |
| B3 artifact vs B7 authority | B3 §§6.4, 6.12 hashes contingent policy tables, then calls higher-tier decision bounds `Mandate`. B7 §§6.2–6.4 needs ratification, signatures, caveats, review and live authority on a specific plan-of-record and role. | Distinct objects. `PolicyDigest` names evaluation semantics. `PlanDigest` binds a selected plan/period, budgets, conditions, tolerances and accepted evidence, optionally referencing a policy. `MandateId` authorizes certain effects only. Generate simulation-only constraints with no authority crossover. B7 owns issuance, refusals and human signature. |
| B3 tiers vs B7 scorecard | B3 §6.12 swaps three controller tiers, eight ablation arms. B7 §6.8 mentions four factors and 16 replays, with role chain and separate attestations at §6.9. | Define role and purpose of each intervention. “Replace procurement controller” differs from “hold a market factor fixed.” Register feasible bounds, matched observations and common shock support across all arms. Report endogenous interactions once at their joint level. For thresholds state scale, normalization and minimum meaningful effect. If a legal interaction is not identified, use a whole-chain score. |
| B6 backbone, B2 families and blind spots | B3 §6.6 lists one `MisspecKind` per condition. B6 §§3.3, 6.4 shares spatial/time donor sets with unmatched tails, UU and adaptation restrictions. E216 describes coupled losses plus closures and later price effects. | Make a versioned joint scenario spec, with donormap, climate/placement guards, trend/tail family, B2 growth/response operator and market backlash. A disturbance count alone cannot verify spatial damage, causal treatment effect, or the observed frequency of a tail. |
| B4 optimizer/version and policy baseline | B1 §6.2 admits `fsci-opt =0.5.1` in main. Checked FrankenSciPy workspace :28, manifest :3 and `fsci-opt/src/lib.rs:1686` show workspace 0.5.1 and source MILP. B4 §§3.4, 6.2 and B4-SOLVE distinguish checking from scale proof. | Pins align nominally. Runtime/package graph and exact parity remain planned. During M6 use a checked feasible heuristic or finite plans to validate B3 semantics. Add LP/MIP certified baseline only where B4's checked incumbent/routing/model bounds pass. Exact bound in an encoded schedule cannot certify the Truth DP or field execution. |
| B5 wedge, horizon and qualification gate | B5 §§6.1, 6.4–6.5 starts 10–25k East TX/W. LA and a tabular PNW/BC analog, with 100k scale/MIP deferred to months 6–12. B3 calls phase A stand-scale yet requires ownership M6, full FS-1 cost, and a different pass rule. | Name milestones by elapsed month. At month 6 qualify the micro-basket's event semantics, paired replay and first prospective receipts. Keep production costs and full FS-1 confirmation as following scale gates. A B4 synthetic solver scenario is separate from the installed wedge. Unify n per condition, cluster cap, α, class aggregation and comparison baselines before launch. Tabular BC support is no proof of FS-2's terminal, access or authority behavior. |

## 4. Dispositions

The target's KILL verdicts on mining's static generator as a complete gym, all-world live calls at every epoch
as a default, and public history as fresh confirmation stand. Retain their useful components. Scope an open-loop
design as a lawful benchmark and task variant when adaptivity is demonstrably immaterial. A failed attack on a
formal identity or architectural requirement leaves it standing within its verified assumptions.

| ID | B3 verdict or design | X1 disposition | Decisive evidence | Plan change |
|---|---|---|---|---|
| H-B3-A `bb-pt0` | SURVIVE engine; KILL live default | **AMEND** | A1–A2, L01–L02 L07 L13 | Build single event transition plus replay/checkpoint first. Validate order and role visibility. Batch when measured. |
| H-B3-B `bb-lcu` | SURVIVE contingent artifact | **AMEND** | P1/P5, L18–L22; A1 | Compute on a frozen interpreter with bounded state and deterministic exception semantics. Compare to a strong live frozen alternative and a lawful open-loop arm under actual power. |
| H-B3-C `bb-vpt` | DOWNGRADE to evidence action | **UPHOLD** | A7, L08 L23 | Use measured or conditional EVSI and delay/irreversibility, plus information-only scenarios where suitable. |
| H-B3-D `bb-p40` | KILL as gym, retain seal and real-world registry | **UPHOLD** | L04–L06, A5–A6 | Adapt pattern, add scientific and service-level isolation. Make any public claim forecast-specific. |
| H-B3-E `bb-i7s` | DOWNGRADE to regret and attribution | **AMEND** | A7, L20 L24 | Keep known answers and local diagnostic branches, with actor-accessible oracle or labelled perfect-information gap. Validate causation independently of per-decision additivity. |
| H-B3-F `bb-idx` | DOWNGRADE league to conditions | **AMEND** | L21 L25, A7, B4 §6.5 | Keep price-taker, stress and discretionary league worlds. No fixed market-power premise. Preserve exogenous coupling and disclose variance. |
| H-B3-G `bb-a61` | KILL historical confirmation, retain obfuscated fixtures | **AMEND** | L26, E030, A3 A5 | Use historical fixtures with held-out event/region lineage and invariance-controlled relabeling. Obfuscation alone proves neither freshness nor memorization. |
| D01 | §6.1 borrowing and dependency posture | **AMEND** | L01–L11, B1 §6.2 | Reuse contracts or pinned workers/lifts where qualified. Reject a direct runtime implication. |
| D02 | §§6.2–6.4 stack, types, six crates | **AMEND** | A1 and integration | Include canonical controller state, task/authority domain, opening-cut digests, role-scoped state, receipt and inferential contract. Commit to modules first. |
| D03 | §6.5 F-1…F-3 and F-5 reset, checks | **UPHOLD** | L01 A1 A3 | Preserve terminal/truncated distinction, final observation and pre-mutation action checking. Add deterministic multi-tier same-date ordering and fallback. |
| D04 | §6.5 F-4/F-6…F-12 and §6.15 INV-01…10 | **AMEND** | A2–A5, E018 E029–E031 | Adjudicate missing outcomes and currency/stock bases, verify role-filtered traces, distinguish transfer of liability from discharge, and scope reproducibility to pinned build and math class. Maintain region/world cluster independence. |
| D05 | §6.6 sealed family and pruning | **AMEND** | A5–A6 and L21 | Pin joint family, release information barrier and identify observation-level tests. Keep indistinguishable causal branches as alternative worlds. |
| D06 | §6.7 baseline slate | **AMEND** | L22; B4 feasibility and B7 oversight | Hash the eligible slate and controller source. Include feasible hold if economically meaningful; disposition an illegal liquidate-now arm as a stress control. Treat truth DP as diagnostic only. |
| D07 | §6.8 cash + TV, requirements, training, promotion | **AMEND** | A2–A4 | Dated cash/terminal obligations and compatible money basis. Inconclusive on mandated unknowns. Predefine training continuation or retain RL as exploratory; plain cash reward at finite episode cut encourages the very liquidation being tested. |
| D08 | §6.9 four lanes | **AMEND** | A1 A4–A6 | Discovery and forecasts stand; confirmation has one spend ledger/estimand, and live comparison ships as conformance/detail until separately powered. Keep outcome scopes separate. |
| D09 | §6.10 detectors and planted controls | **AMEND** | A3 A5 A7, L21 L24 | Separate invariance violations from plausible model/cadence/rung sensitivity. Add arm-specific invalidity, same-date settlement, book denominator, shared quota and masked private evidence controls. |
| D10 | §6.11 costs, determinism, cancellation | **AMEND** | L13, A4; B1 synchronous tiles | Budget checked scenario generation, TV, role arms, detector repeats, traces and I/O. Derive counter keys from linked event IDs, process family/member, entity and occurrence, with canonical reductions. Confirm replications only in the supported determinism class. |
| D11 | §§6.12–6.13 hierarchy and spaces | **AMEND** | A1–A2, B4/B7 seams | Put constraint state and date under typed commitments, limit role visibility, test conflict and expiry, and separate causal interventions from tag-level statistics. |
| D12 | §6.14 surface and refusals | **AMEND** | B1/B7 naming; A2 A4 | Generate verbs from B7 registry. A qualify receipt may publish eligibility outcome at accepted completion; aggregate diagnostics or class results can wait until campaign close. Use stable refusal classes for invalid, ineligible, insufficient power and unreleased outcomes. |
| D13 | §6.16 known answers | **AMEND** | L18–L24, A3 | Keep independent rational/algebraic fixtures. Also test full predicate shape rather than six thresholds, observable-vs-truth regret, confidence/rounding, and exactly-once terminal bankruptcy, transfer and P&L boundaries. |
| D14 | §§6.17–6.19 bets, gates, kills, opens | **AMEND** | A3–A7; B5 seam | Specify independent cluster denominators and costs before promotion; do not relax scope after failures. Lock KILL-GYM-1 to task configuration, KILL-GYM-2 to the tested oracle estimand, KILL-GYM-3 to rung-conditional claims, KILL-GYM-4 to a descriptive live fallback until powered, and KILL-GYM-5 to discovery. Refute H-000 with evidence-warranted class widening, separately from fixing a fixture. |
| D15 | §7 flagship and falsifier (b) | **AMEND** | L14–L17 L25, A3 A6; B5/B6/B7 seams | Public growth/index overlap suffices to keep the question. Establish model fitness, matching data/support and authorization per decision. Align FS-2 horizon with 40–60-year rotation/rights. Qualify FS-3 on owner/entity cash, rights, obligations and group closure, without assuming corporate-book readiness or data access. |

## 5. Cheap checks for adjudication

1. Construct an action-dependent invalid cluster with values −100 and +1. Verify the request cannot promote on
   the survivor alone.
2. Apply both horizon cuts to the $100/600 delayed claim and settle a same-date proceeds/liability pair. Both
   partitions must agree when they represent the same continuation.
3. In T1 either name the baseline fixedT28 from T0 or rerun a T1-optimal rotation sweep. Inspect :243–249 for
   the actual perturbations used by T2/T3.
4. Calculate request-10 budget using a per-condition ceiling, the same `alpha_i` and measured paired SD.
   Reconcile B3's four-condition 532-per-condition example with B5's 80-pair floor and 800-world campaign limit.
5. Compare two policies with indistinguishable actor observations but different hidden truth, and replay a
   timeout and simultaneous quota claims. Confirm identical pre-reveal action inputs and deterministic bounded
   exception handling.
6. Inspect the last three issue/report dates and independently archived publication timestamps. Confirm the
   forecast pipeline can prove as-of availability without assuming a fixed delay or pooling unlike price
   supports.
7. Require one compiled Landbase with product/road capacity, an adjacency/corner case, B6 compound event overlap
   and an aggregated imputation. Replay closure and reserve under both actor and evaluator views without exact
   private plot coordinates.
8. Compare the digest schemas for a B3 artifact, a B7 ratified plan and an attenuated mandate, and attempt to
   feed a Sim receipt to the live release guard. A qualification receipt must supply no release authority.

## 6. Bead handling

Appended one X1 line to each of the seven target hypothesis descriptions. The updates preserve the target's
existing description fields and issue statuses. The seven corresponding beads are listed in §4.
