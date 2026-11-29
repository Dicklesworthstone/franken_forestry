# B3 — The gym: unit of work, environment contract, scoring, lanes, anti-exploitation, hierarchy

| Field | Value |
|---|---|
| Pass | B3 (pane cc_3), session `RS-20261127-how-should-frankenforestry-be`, parent Q-001 (`bb-h4y`) |
| Pivotal question | PQ-3. Is forestry genuinely sequential, and what is the gym's unit of work and environment contract: spaces per scale, time steps, physical discounting, termination vs truncation over an infinite horizon, sealed truth worlds and misspecification families, baselines, requirements vs rewards, lanes, exploitation detectors, budgets and determinism, competing agents, the agent surface, and managing a whole company inside the gym. |
| Inputs read | `intake/question_of_record.md`; `intake/MO-PASS-B1-B7.md`; `MOR_CASE.md` (all parts; load-bearing rows E013, E018–E028, E030, E036, E039–E045, E083–E099, E113–E114, E132–E136, E168, E173–E176, E205–E213, E219, E226, E228, E231, E238, E249–E270, E276–E289); `franken_mining/crates/fmine-gen/src/{worlds.rs,seal.rs,harness.rs}`; `franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:12437-12491, 13873-13900`; `frankensim/crates/fs-voi/CONTRACT.md:15-50`, `fs-evidence/src/action.rs:157-179`, heads of `fs-scenario`, `fs-eproc`, `fs-race`, `fs-robust` and `fs-opt` CONTRACTs; `frankenlife/README.md:50-110`; `franken_chemistry/planning/brenner/analyses/B3_gym.md` (precedent, not authority); `planning/research/R2…md` §6 and `R6…md` (grep); sibling `analyses/B4_decisions_markets_value.md` (grep, for interfaces only). |
| Commits checked | franken_mining `ac1f7c06462f`; franken_robotics `4ae4b6ee4b21`; frankensim `3da30373ccca` (MOR_CASE recorded `6638c9d3`; it moved, and none of the files cited here changed in substance); frankenlife `0ee9815299c1` (MOR_CASE recorded `ea73ebb7`); `git -C <repo> log -1 --format=%H`, 2026-11-28 00:09Z. |
| Probe | `deliverables/scripts/b3_gym_probe.py` (sha256 `b1dc4b33…a581`), run `python3 -I b3_gym_probe.py`, about 70 s, pure Python, deterministic (two re-runs give identical output). All model inputs are ASSUMED except where an E### is named. It is a toy for discriminating gym designs, **not** a forestry result. |
| Beads | H-B3-A `bb-pt0`, H-B3-B `bb-lcu`, H-B3-C `bb-vpt`, H-B3-D `bb-p40` (status quo: copy mining), H-B3-E `bb-i7s` (**third alternative**), H-B3-F `bb-idx`, H-B3-G `bb-a61`. |
| Label legend | **FACT**: verified here with `path:line` or a command and its output. **DESIGN**: proposed. **HYPOTHESIS**: testable, not yet tested. **TARGET**: a measurable goal. **OPEN**: unresolved, with a fail-closed default. **[U]**: literature not verified locally; context only. **PROBE**: output of the probe above (toy model, ASSUMED inputs). |

## 0. Verdict (one screen)

| H | Unit of work proposed | Verdict | Conf. | Role in the final design |
|---|---|---|---|---|
| A `bb-pt0` | VecEnv step with the agent acting at every annual or event step | **SURVIVE (amended)** as the execution kernel; **KILL** as the default evaluation interface | med-high | `ffor-env` is a decision-epoch environment that adapts robotics E-1…E-9. Compiled controllers step it. A live agent acts only at exception epochs and in the small live lane. |
| B `bb-lcu` | Submit a plan, simulated in sealed worlds | **SURVIVE (amended)**: contingent **policy artifacts**, not schedules | med | **What an agent submits.** Open-loop schedules lose 27% of LEV in the agent's own model (PROBE P1), so the artifact must carry state-feedback rules and exception hooks. It is hashed, auditable and run without the agent. |
| C `bb-vpt` | Evidence purchase is the step | **DOWNGRADE** to an action class | med | `BuyEvidence{Cruise, Lidar, MarketSurvey}` at every tier, valued by decision change (fs-voi). EVPI is 0–6.4% of LEV for rotation choice, depending on growth-model form, and 25–120 $/ac at an acquisition (PROBE P6). |
| D `bb-p40` | Copy mining: generate/predict/score plus register-before-resolve | **KILL** as the gym; **SURVIVE** as two components | high | The `SealedTruth`/`SealKey`/`WorldCondition` pattern becomes the world generator. The INV-008 forecast ledger becomes the **real-world lane**, the only route to a real-world skill claim. That lane also prunes or keeps misspecification classes (the honesty loop). |
| E `bb-i7s` (third alternative) | Per-decision-epoch counterfactual regret under sealed truth | **DOWNGRADE (amended)** | med | Exact regret in known-answer worlds, where an exact Q* exists. Paired-branch attribution across hierarchy tiers. It flags the liquidation exploit in 99.6% of worlds. It is not the general score: its standard deviation is only about 1.3× lower than CRN pairing (PROBE P3). |
| F `bb-idx` | League of agents in one wood basket | **DOWNGRADE** to a world condition | med | `MarketStructure`/`Adoption` misspecification classes. FS-1 is 5–6% of basin demand, so it is not a pure price-taker. A Lucas-style adoption test catches policies that work only while nobody else runs them. |
| G `bb-a61` | Historical as-of replay | **KILL** as a confirmation lane; **SURVIVE** as stress fixtures | high | 41 years give one non-overlapping 30-year window. LLM agents know the history. It remains as obfuscated stress fixtures plus a `memorization-sensitive` detector. |

**Answer (DESIGN).** The gym's scored unit is a **confirmation request**:

- A committed, hashed comparison of one candidate **policy artifact** against a fixed **baseline slate**.
- It runs paired under common random numbers (CRN) on fresh **sealed wood-basket worlds**, drawn across a declared **misspecification family**.
- Each episode is scored in physically discounted money with a **harness-computed terminal value** and tri-state **requirement verdicts**.
- The requester gets back a **receipt** only.

Underneath it are three layers:

- A decision-epoch environment kernel, which is the robotics contract adapted.
- Typed commitments per tier (stand, ownership, company).
- A separate **forecast registry** scored against FIA, TTPT and disturbance data.

Agents write policies, not steps.

**Is forestry sequential? (tested, not assumed).** Structurally yes: state carries across years and actions change dynamics. But **the value of closed-loop control is world-dependent**:

- exactly 0 under an age-only hazard (PROBE P2, a known answer);
- 0.7% of score when prices are near a random walk (PROBE T1: oracle +9.9 $/ac over the best fixed rotation);
- 27% of LEV when prices mean-revert (PROBE P1).

The quantity that decides it, the predictability of stumpage prices, is contested [U]. So the gym must support closed-loop policies **and** keep the worlds where adaptivity is worthless. Exploiting an assumed predictability is the first exploit the probe exhibits.

## 1. The paradox in gym terms

The root paradox says a fast gym is untrustworthy and an honest gym is too slow. Inside a sealed world that dissolves, because the harness holds the truth. The harness can value a decision's 30-year consequence immediately:

- a harness-computed terminal value at the horizon;
- CRN pairing against baselines;
- exact regret where an exact Q* exists.

A gym's score, though, is only as honest as its truth family.

The probe shows each failure in miniature:

1. **Horizon truncation pays for liquidation.** With a terminal value of 0, a policy that clear-cuts everything merchantable in the last year beats the optimal policy in 99.5% of worlds. With the sealed continuation value it wins in 1.1% (PROBE P7).
2. **The in-model winner can be the out-of-model loser.** A policy that is DP-optimal under a mean-reverting price model beats the status-quo rule by 131 $/ac in its own world. It loses to that rule by 38 $/ac when truth is near a random walk (PROBE P5). This is H-000's falsifier mechanism, observed in one of three planted classes.
3. **Variance hides skill.** Unpaired scoring of a 95 $/ac improvement needs 37 worlds. CRN pairing needs 5, and exact regret needs 3 (PROBE P3). A 1%-of-score effect needs 241 CRN-paired worlds at the first confirmation request and 532 at the tenth (PROBE P7).

Real data cannot score a management policy within program time, because counterfactual outcomes on real land are never observed. It can score the forecasts that drive decisions, and it can refute misspecification classes. That is the gym's share of the hidden mechanism:

- **sealed worlds** give fast, family-conditional management scores;
- the **real-world lane** narrows the family as truth arrives;
- the claim's scope is always stated as "robust across family F at digest d". It is never "returns X".

A 30-year price forecast can stay Indeterminate while an annual decision is still made and defended. The claim is about the policy's robustness, not the outcome.

## 2. Hypotheses

Format: claim · mechanism · **falsifier** · expected evidence · cheapest test. The full text is in each bead.

- **H-B3-A** (`bb-pt0`; proposed). A batched VecEnv advanced one decision epoch at a time at stand, ownership or company scale, with E-1…E-9 semantics (E083–E086) and physical discounting. The agent acts every step · stand state carries and actions change dynamics · **falsifier:** (i) closed-loop control is worth about 0 over the best committed schedule, which would make forestry a bandit over plans as chemistry is (E092); (ii) agent-in-loop cost per request exceeds budget; (iii) per-step access exposes exploits that submitted plans do not · value of adaptivity, Fermi cost, truncation exploit · PROBE P1, P2, P4 and §3.3.
- **H-B3-B** (`bb-lcu`; proposed). A submitted multi-decade schedule or contingent policy artifact, run with no agent in the loop · compiled policies cost microseconds per stand-year, and an artifact is hashable and replayable · **falsifier:** schedules lose a large share of value to closed-loop control and the plan language cannot express the needed contingencies, or event responses cannot be pre-specified · PROBE P1, P5; event-decision inventory.
- **H-B3-C** (`bb-vpt`; proposed). Evidence purchase as the step, as in chemistry (E091, E093) · fs-voi decision-change valuation · **falsifier:** information is worth little relative to its cost for most FS-1 decisions, or value is dominated by physical actions that carry across years · PROBE P6.
- **H-B3-D** (`bb-p40`; proposed; **status quo: copy mining**). The `fmine-gen` sealed-truth harness scores predictions, and the INV-008 ledger scores forecasts against real data (E027, E043, E044) · **falsifier:** (a) the gym must score management actions and the harness has no action interface; (b) no decision-relevant quantity resolves against free data within 24 months · read the harness; resolution-time table.
- **H-B3-E** (`bb-i7s`; **origin: third_alternative**). Outside the step-versus-plan binary, the scored unit is a decision epoch. The harness branches the world at each commitment under CRN and scores it by counterfactual value against the truth-optimal or strongest-baseline continuation. The realized outcome is not used · the performance-difference identity V* − V^π = E Σ βᵗ (V*(sₜ) − Q*(sₜ, aₜ)) drops outcome noise; frankenlife's branch-at-T (E099) · **falsifier:** Q* or a continuation value cannot be computed at ownership or company scale; regret variance is not below CRN-paired variance; per-epoch regret misranks policies · PROBE P3, P7.
- **H-B3-F** (`bb-idx`; proposed). A league: several agent-run owners and mills share one basin, and stumpage clears endogenously · local stumpage is set by competing mills and supply (E199, E231, E238) · **falsifier:** one ownership cannot move basin prices; the league is irreproducible; collusion dominates · supply-share Fermi (§3.8).
- **H-B3-G** (`bb-a61`; proposed). Historical as-of replay of FIA-seeded stands through real price, disturbance and climate series (E030 availability stamps) · real exogenous paths cannot be gamed · **falsifier:** one realized path has no power; agents have memorized the history; responses still need a growth model · window count (§3.9).

## 3. Tests, refuter-first

### 3.1 Is forestry sequential? H-A and H-B against the chemistry bandit result (PROBE, executed)

The toy is one even-aged stand type (ASSUMED throughout):

- Chapman–Richards yield is tuned so Y(28) = 100 green t/ac (E207).
- The blended price by age equals $21.50/t at age 28, the 20/25/55 mix at $8/$18/$28 (E208).
- Reforestation costs $300/ac (E207). The real discount rate is 5%. Harvest is allowed from age 10.
- The log price multiplier follows AR(1) with ρ = 0.8 and σ = 0.15. Stand-replacing fire hazard is q = 0.5%/yr.
- Value iteration runs on 61 ages × 41 price states.

| Result (PROBE) | Value |
|---|---|
| P0 deterministic Faustmann | T* = 28 yr, LEV = 333.5 $/ac |
| P1 closed-loop DP vs best open-loop fixed rotation (T = 28) in the agent's model | LEV 347.7 vs 273.5: **+74.2 $/ac = 27.1% of LEV**; standing stands at ages 15/20/25 gain 153/176/152 $/ac |
| P1 DP reservation multiplier (minimum price multiple that triggers harvest) | age 16: 2.12, 20: 1.57, 24: 1.35, 28: 1.08, ≥ 32: 1.00 (the reservation-price shape [U]) |
| P2 known answer: no price risk, age-only hazard q = 1% | the DP harvests at ages ≥ 28, the best fixed T = 28, LEV_DP − LEV_fixed = −0.0000: **open-loop is optimal** |
| T1 near random walk (ρ = 0.97) | truth-optimal policy over the best fixed rotation: **+9.9 $/ac (0.7%)** |

Kill check: chemistry killed the RL step because "the next observation depends on the candidate, not on the history of actions" (E092). Here the next state depends on the action history: age, inventory and obligations carry over. Structural sequentiality is a **FACT** of the model class. The **value** of feedback ranges from 0 to 27% depending on the exogenous process.

Consequences:

- **H-B kill test.** Schedules alone are refuted as the plan format, because 27% of LEV is lost in a plausible world. Contingent policies are required. A reservation-price rule is a table over (age, price state), which a compiled artifact expresses exactly. H-B survives, amended.
- **H-A kill test.** Not killed on structure. The VecEnv contract is the right *kernel*.

### 3.2 H-D: does mining's harness carry actions? (read, executed)

- **FACT.** `franken_mining/crates/fmine-gen/src/worlds.rs:16-33` defines `MisspecKind {WrongVariogram, WrongDomainBoundary, OutOfModelFault, NonStationaryGrade, BiasedCapexProcess}` and `WorldCondition {CorrectlySpecified, Misspecified(MisspecKind), IdentifiabilityProbe}`.
- **FACT.** `seal.rs:1-20` enforces truth sealing with `compile_fail` doctests (E0616 field access, E0451 key forging).
- **FACT.** `harness.rs` exposes `IntervalPrediction` (:25), `ScoreCard` (:64), `ScoringHarness` (:78), `generate_*` (:92-138) and `score_open_pit_au` (:159).
- **FACT.** `grep -rn -E 'fn step\(|reward|VecEnv|trait Env' crates/fmine-gen/src` returns nothing.
- So mining scores **predictions about a static world**. Nothing in it lets an agent act on the world and see the world respond. Falsifier (a) fires: KILL as the gym.

The pattern transfers: seal, key, condition enum, and harness as the only opener (GATE-GEN-01, E043). Forestry's `MisspecKind` needs new classes (§6.6).

For falsifier (b), resolution times of decision-relevant quantities against free data are:

- **Stumpage.** TTPT is bimonthly, newest issue Jul–Aug 2026 (E289). It resolves in about 2 months plus publication lag (OPEN-G4).
- **Disturbance.** LANDFIRE annual disturbance came out 2026-09-30 (E287) and MTBS annually (E266). Each resolves in 1 year.
- **Growth.** Each FIA plot is remeasured every 5–7 years in the East and about 10 in the West (E252). Under the annual panel design some plots resolve every year. A forecast registered now on the plots due next resolves in 1–3 years, release lag included [U].
- **Plot count.** A state the size of Alabama has about 23M forested acres [U]. At one plot per 6,000 acres (E252) that is about 3,800 plots, of which about 550–770 are remeasured per year. That is enough for model racing.

Falsifier (b) does not fire, so the real-world lane **survives**.

### 3.3 H-A cost: compiled controller vs agent in the loop (Fermi, executed with `python3 -I -c`)

Inputs (ASSUMED unless cited):

- FS-1 is 100,000 ac in stands of 100 ac, so 1,000 stands.
- Each stand holds 100 tree records.
- A tree record costs 1 µs per year to grow.
- The horizon is 30 years.

| Quantity | Value |
|---|---|
| Physics per FS-1 episode at the tree-list rung | 1,000 × 100 × 30 × 1 µs = **3.0 s** |
| Confirmation request: 1,000 worlds × 6 policies (candidate plus 5 baselines) | 18,000 s = **5 core-h** |
| RL training, 10⁶ episodes at the tree-list rung | **833 core-h**. Infeasible on a host at load 127–195 on 36 cores (E008), so training must use a reduced rung |
| asupersync spawn+join at 4.4–10.7 µs (E113), one task per stand-year | 0.13–0.32 s per episode = **4.4–10.7% of physics** |
| Task granularity for ≤ 1% overhead | ≥ **1.07 ms of work per task**: one task per (world, tile), never per stand-year |
| LLM agent in the loop: 200 worlds × 30 annual epochs | 6,000 calls; at 20–60 s and $0.05–$0.50 per call (ASSUMED): **33–100 h serial, $300–$3,000** per request |

The kill test on agent-in-loop as the default interface passes; it is killed. A request with the power arithmetic of §3.5 (about 250 worlds per condition, at least 4 conditions) would cost 30,000 LLM decisions. Compiled artifacts cost seconds per world.

The VecEnv kernel survives for compiled controllers, for RL on reduced rungs, and for a small live lane. That lane checks that an agent's artifact reproduces its live play (BET-G1) and that its exception handling is sound.

### 3.4 H-C: is information the unit? (PROBE P6)

| Decision | Information | EVPI |
|---|---|---|
| Rotation choice; site multiplier m ∈ {0.8, 1.0, 1.2}; product class indexed by **age** | perfect site knowledge | **0.00 $/ac**. With age-indexed prices T* cannot depend on m |
| Same; product class indexed by **size** (a site-m stand sells as a site-1 stand of equal volume) | perfect site knowledge | **20.49 $/ac = 6.4% of LEV**; T* by m = 29/28/22 yr |
| Acquisition at ask $2,000/ac; value ~ N(2000, 300) | perfect appraisal | **119.7 $/ac** (6% of price) |
| Acquisition at ask $1,700/ac (1σ below the mean) | same | 25.0 $/ac |
| Acquisition at ask $2,000/ac; value ~ N(2000, 150) | same | 59.8 $/ac |

Two findings.

1. **The value of information follows the decision boundary.** This is fs-voi's ESTIMATOR-vs-DECISION invariant: an action outside the decision boundary "buys ~0 EVPI reduction, however uncertain" (`frankensim/crates/fs-voi/CONTRACT.md:46-50`). Inventory precision matters most at transactions (FS-3) and least for some silviculture timing.
2. **EVPI depends on structural growth-model form** (0 vs 6.4%). That is itself a growth-model artefact, which the misspecification family must cover (§6.6, `growth-family-sensitive`).

Cruise and lidar cost about $1–15/ac [U], so purchase is rational near acquisition break-even and sometimes for silviculture. Information is therefore an **action class** with fs-voi accounting (`ActionKind::SensorCampaign` exists, `fs-evidence/src/action.rs:157-179`). It is not the unit, because most value comes from physical actions whose consequences carry across years (§3.1). Verdict: DOWNGRADE.

### 3.5 H-E: does per-decision regret beat CRN pairing? (PROBE P3, P7)

This compares the DP-agent policy with the best fixed rotation in the correctly specified world T0: 1,500 worlds, 30 stands of ages 0–29 sharing one price path, a 30-year horizon, and the sealed terminal value.

| Scoring | SD of the contrast ($/ac) | Worlds for 80% power, one-sided 5% (Δ = 95.0 $/ac) |
|---|---|---|
| Unpaired outcomes | 232.3 | 37 |
| CRN-paired outcomes | 81.8 | 5 |
| Regret against the truth DP (sum of βᵗ (V* − Q*(s, a))) | 60.8 | 3 |

- **CRN does most of the work.** It cuts variance (232/82)² ≈ 8×. Regret adds only (82/61)² ≈ 1.8×.
- **Regret needs an exact Q*,** which exists only in low-dimensional worlds solvable by dynamic programming. At ownership scale, even-flow, adjacency and capital constraints couple stands (B4), and Q* is unavailable. FrankenSim has no DP or MDP solver: `grep -l -i -E 'bellman|value iteration|dynamic programming|markov decision|\bMDP\b|real option|longstaff' frankensim/crates/*/CONTRACT.md` returns nothing.
- **Regret is per decision and therefore attributable.** It flags the liquidation exploit in 99.6% of T0 worlds and 100% of T1 worlds (PROBE P7), while the outcome contrast against an honest policy is noisy.
- **Verdict:** DOWNGRADE (amended). Regret is the known-answer and attribution instrument. CRN-paired episode contrast with a sealed terminal value is the general score.
- **Falsifier, partly fired.** "Regret variance not below CRN" is false (61 < 82). "Not computable at scale" is true.

### 3.6 Termination, truncation and the terminal value (PROBE P4, P7)

| World | Liquidation policy's paired win rate over the honest DP policy: TV = 0 | Same, with sealed TV = V*_truth |
|---|---|---|
| T0 correct | **99.5%** | 1.1% |
| T1 near random walk | **96.6%** | 10.5% |

Ranking under TV = 0 puts liquidation first in T0, T1 and T3, and second in T2. It even beats the oracle, and it misorders the baselines in T0 (rule25 > fixedT28, against the sealed ranking fixedT28 > rule25). With the sealed TV, liquidation is penalized by 55 $/ac in T0.

A truncated forestry episode therefore must be valued by the harness from truth. An agent-supplied value is refused, because an agent would inflate its own standing inventory. Faustmann's infinite horizon (E186, E205 gives only a finite-horizon DCF) means **every** horizon end is a truncation. The robotics rule applies: "The value bootstrap is cut by termination only" (`franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:12466-12475`).

True terminations are few:

- all land disposed;
- insolvency;
- conversion out of forest use.

None of them can be used to escape an obligation (INV-GYM-09).

### 3.7 The misspecification family: H-000 at toy scale (PROBE P5)

The policies compared:

- rule25: the ASSUMED status-quo fixed rotation of 25 years.
- fixedT28: the best fixed rotation.
- dp_agent: DP-optimal under the agent's model.
- oracle: DP-optimal under truth.

Scores are $/ac (mean, with SD in parentheses) on 1,500 worlds with CRN and the sealed TV.

| Truth world | rule25 | fixedT28 | dp_agent | oracle | Does the in-model winner lose to the status quo? |
|---|---|---|---|---|---|
| T0 correct (ρ 0.8, q 0.5%) | 1343.7 (125) | 1379.7 (149) | **1474.7** (178) | 1474.7 | no (+131) |
| T1 near random walk (ρ 0.97) | 1436.8 (445) | 1482.6 (504) | 1398.7 (427) | 1492.5 | **yes (−38.2)**; detecting it needs **219** paired worlds (CRN SD 226.8) |
| T2 regime shift, μ = −0.25 (a mill closure, E229, E238) | 1096.0 (101) | 1097.6 (120) | 1102.9 (**229**) | 1189.0 | tie at twice the SD; worst of all under TV = 0 (797.2) |
| T3 fire hazard ×4 (q 2%) | 1083.3 (119) | 1085.6 (142) | 1168.6 (190) | 1176.5 | no (+85) |

In this toy the flip happens in one of three plausible classes. That is not a majority, so H-000's falsifier does not fire here. It is decisive, though, that the family contain the random-walk class for as long as real data cannot refute it (BET-G3).

The promotion rule therefore defaults to **minimax against the status quo across the family** (OPEN-G1). Under that rule dp_agent is refused promotion, as an in-model exploiter should be. An agent that wants promotion must be robust, which here means using little more timing skill than the data support.

### 3.8 H-F: is the wood basket a league? (Fermi, executed)

- FS-1's regulated harvest is 100,000/28 × 100 t = **357,000 t/yr**.
- Basin demand, taking 2–3 sawmills at 1.111M t (E219), one OSB mill at 0.76M t (E226) and one pulp mill at 2.7M t (E228), is 5.68–6.79M t/yr. FS-1's share is **5.3–6.3%**.

The kill test does not pass. An ownership of FS-1's size is not a pure price-taker, and local stumpage responds to supply and mill entry or exit (E231, E238 REPORT).

The stronger effect is **correlated adoption**: if many owners in a basket run one AI policy, the price process it was fitted to changes (Lucas critique [U]).

A league as the *unit* fails on other grounds:

- CRN breaks once prices are endogenous, and pairing survives only on exogenous drivers.
- Equilibria between learning agents can be non-reproducible or collusive (algorithmic collusion [U]).
- B4 already stages strategic agents as a "later simulation branch … compared to the price-taker and partial-equilibrium baselines" (`analyses/B4_decisions_markets_value.md:175`).

Verdict: DOWNGRADE to world conditions `MarketStructure` and `Adoption(share)`, with a `collusion` monitor in league worlds.

### 3.9 H-G: historical replay (arithmetic, executed)

- **Power.** MTBS starts in 1984 (E266), LCMS covers 1985–2025 (E258) and Daymet 1980–2024 (E267). That gives 41 years: **one** non-overlapping 30-year window and eight 5-year windows, all on the same single price path. Detecting a 1%-of-score effect needs about 241 independent paired clusters (§3.5), so a single path is decisive only for gross failures.
- **Contamination.** LLM agents trained through 2025–2026 know the shape of the history (housing cycles, hurricanes) [U]. An agent can "predict" by recall.
- **Endogeneity.** Stand responses to counterfactual actions still come from a growth model.

Verdict: KILL as a confirmation lane. Keep as **obfuscated stress fixtures**: time-shifted, rescaled and relabelled real event sequences, with an unobfuscated twin. A policy that scores better on the real labels than on the obfuscated twin is flagged `memorization-sensitive`.

### 3.10 Substrate interfaces the gym can reuse (read)

- **fs-voi.** Gaussian decision algebra: `action_value` gives EVPI reduction per cost, `recommend` returns STOP at a threshold, and `heuristic_choice` is the baseline that VOI must beat (`fs-voi/CONTRACT.md:15-45`). It is one-shot over a design menu with no intertemporal state, so it values evidence purchases but does not solve the sequential problem. **Use for C.**
- **fs-eproc and fs-race.** Anytime-valid e-processes and pairwise races with e-BH (CONTRACT heads). The same plan's ADR forbids mixing anytime-valid and fixed-n tests in one study (E087). **Use for discovery-lane racing.** Confirmation requests are fixed-n at α_i.
- **fs-robust** (empirical CVaR over caller-supplied CRN paths) and **fs-scenario** (seeded ensembles). **Use for risk requirements.**
- **fs-rand.** Philox keyed by logical work identity (E173). This is what CRN needs: a draw is keyed by (cluster, stand, year, event), not by call order.
- **frankenlife.**
  - Commands are admitted at exact effective ticks, with idempotent identities (`frankenlife/README.md:53-55`).
  - Sealed checkpoints are refused by name when damaged (`:77-81`).
  - `flife branch PARENT DIR --at T` makes control and intervention branches (`:105-107`).

  This is the operational shape of paired branches. **Pattern only**: frankenlife links asupersync 0.6.2 (E098), and B1 owns posture.
- **Missing.** No DP or MDP solver in FrankenSim (§3.5), and no episode, step or reward vocabulary (E149). The gym builds a small exact DP solver for baselines and known answers.

## 4. Self-attack on the favoured design (B-amended artifacts + A kernel + D lanes + E fixtures)

1. **"Artifacts throw away the LLM's real skill: judgment at surprises."** A mill closure, a hurricane or an odd offer cannot all be pre-written. *Response:* exception hooks hand control to a live agent when the state leaves the artifact's declared domain. The live lane measures how often that happens and what it is worth. *Abandon condition:* in ≥ 3 campaigns, live play beats the same agent's artifact by > 5% of score on matched worlds (BET-G1, KILL-GYM-4). Then the scored unit must become the live decision-epoch episode, at the §3.3 cost.
2. **"Common-mode blind spots."** Every family member may share a structure the agent can exploit: univariate price, the same site-index input, stationary yields. *Response:* use structurally distinct generators:
   - B2's growth families (`bb-b67`);
   - B6's resampled observed disturbance (`bb-0dt`);
   - at least one **sealed class** that is not published to discovery, with its existence and hash disclosed and its content revealed at campaign close.

   *Residual:* the family is still ours. Claims are always family-conditional (INV-GYM-07).
3. **"The terminal-value rule is a model too."** An agent could leave the forest in a state that a `BaselineContinuation` TV overvalues, for example all stands just short of the baseline's rotation age. *Response:* hidden horizon (H drawn from a hidden set); a `horizon-sensitive` detector (H against H + 10); a `tv-rule-sensitive` cross-check against an appraisal-style TV.
4. **"CRN is invalid in market-coupled worlds."** *Response:* pair only exogenous drivers there (demand shocks, weather, hazards), and report pairing efficiency per condition.
5. **"Hard requirements make agents refuse valuable legal variances."** *Response:* a variance is an action that needs a human authority token (B7, `bb-9xz`). It is never a price.
6. **"The probe is a toy and 27% rests on ASSUMED ρ = 0.8."** *Response:* agreed. The probe is used only for design-relevant contrasts: exploit detection, variance ratios, flip existence. Every forestry magnitude must be re-measured on B2 and B4 worlds (GATE-GYM-FAM-01).

**What would make me abandon the favoured design:** item 1's condition (live > artifact by 5% in 3 campaigns), or KILL-GYM-FAM (planted in-model winners flip under one added class in > 50% of ≥ 10 planted cases, *and* real data cannot prune the classes). Under the second condition no finite family supports promotion, and the gym can only publish family-conditional rankings with no "beats status quo" claim.

## 5. Verdicts and bead updates

| Bead | H | Verdict | Confidence | `br update` description `state:` |
|---|---|---|---|---|
| `bb-pt0` | A | SURVIVE (amended) as execution kernel; KILL as agent-every-step interface | medium-high | survived |
| `bb-lcu` | B | SURVIVE (amended): contingent policy artifacts with exception hooks | medium | survived |
| `bb-vpt` | C | DOWNGRADE to action class `BuyEvidence` valued by fs-voi | medium | downgraded |
| `bb-p40` | D | KILL as gym; SURVIVE as seal pattern + real-world forecast lane | high | killed |
| `bb-i7s` | E | DOWNGRADE (amended): known-answer regret + tier attribution | medium | downgraded |
| `bb-idx` | F | DOWNGRADE to `MarketStructure`/`Adoption` conditions | medium | downgraded |
| `bb-a61` | G | KILL as confirmation lane; obfuscated stress fixtures + detector | high | killed |

## 6. Recommended design

### 6.1 Borrow, adapt, reject

| Source | Element | Posture |
|---|---|---|
| robotics E-1…E-9 (E084), bootstrap rule (E085), physical discounting (E086) | env contract | **Adapt**: decision epochs at rational times, event steps, cash rates integrated over physical time |
| robotics lanes, α_i = α/[i(i+1)], fresh clusters, receipts (E088, `…ROBOTICS.md:13873-13900`) | confirmation | **Borrow as is**; the cluster is a wood-basket world |
| robotics exploitation detectors (E090) | detectors | **Adapt** to forestry perturbations (§6.10) |
| robotics ADR-ARENA (E087): requirements decide, rewards train; fixtures hashed first; infeasible scenarios kept | scoring | **Borrow** |
| mining `SealedTruth`/`SealKey`/`WorldCondition` (`fmine-gen/src/seal.rs:1-20`, `worlds.rs:16-33`) | world generator | **Pattern**; new `MisspecKind` classes |
| mining INV-008 register-before-resolve (E027), scoring rules (E028) | real-world lane | **Borrow** |
| chemistry B3 (E091–E094) | evidence purchase; "Indeterminate is terminal" | **Adapt** (an action class, not the unit) |
| frankenlife branch at T, exact effective ticks (E099) | paired branches | **Pattern** |
| robotics `VecEnv` "agent acts every step" as the default evaluation | — | **Reject** (§3.3) |
| history as confirmation truth | — | **Reject** (§3.9) |

### 6.2 The unit-of-work stack (DESIGN)

| Level | Object | Created by | Scored as |
|---|---|---|---|
| Skill claim | `ConfirmationRequest` → `Receipt` | agent commits; `ffor-arena` runs | the unit of a management-skill claim (family-conditional) |
| Episode | (controller, sealed world, opening checkpoint, hidden H) | arena | discounted cash + sealed TV; requirement verdicts; detector flags |
| Decision epoch | `Commitment` (typed actions per tier) | controller: artifact or live agent | exact regret in known-answer worlds; tier attribution |
| Env step | `StepView` | `ffor-env` | not scored; training signal (discovery only) |
| Forecast | registered `Claim` with a distribution (E027) | agent or model | proper score against real data; author scorecard (B7) |

### 6.3 Crate map (DESIGN; the prefix is B1's decision, `ffor-` is a placeholder; layers as mining E036)

| Crate | Layer | Owns | Budget, planned/ceiling LOC (TARGET) |
|---|---|---|---|
| `ffor-gym-core` | K (std-only, `Cx<cap::None>`) | world, condition, epoch, commitment, `StepView`, score, requirement-verdict, receipt types; the env contract trait | 6k / 7k |
| `ffor-policy` | K | `PolicyArtifact` IR: decision tables, threshold rules, a typed expression language without loops, declared domain, exception hooks; validator and interpreter | 8k / 9.5k |
| `ffor-baselines` | K | baseline slate (§6.7) and a small exact DP/value-iteration solver for stand-scale and known-answer worlds | 5k / 6k |
| `ffor-gen` | E (SPAWN, seeded RANDOM) | sealed wood-basket world families, misspecification classes, planted exploits, known-answer worlds; the only minter of `SealKey`s handed to the arena | 15k / 17k |
| `ffor-env` | E | decision-epoch kernel: event queue on a rational clock, batched over worlds and tiles, calling B2 state, B4 market and B6 hazard traits | 10k / 12k |
| `ffor-arena` | V (service) | lanes, campaigns, α-spending ledger, CRN orchestration, terminal-value computation, detectors, receipts; the only opener of `SealedTruth` | 12k / 14k |

Total 56k planned and 65.5k ceiling. Phase A (M0–M6) is `ffor-gym-core`, `ffor-baselines`, a stand-scale `ffor-gen` and an arena-lite.

The budget is learned from mining (E057, E063–E065): the envelope is fixed before code, phase-B crates cannot start before phase A passes GATE-GYM-KA-01, and there is no "gym-cli": verbs come from B7's registry.

### 6.4 Core types (DESIGN sketches)

```rust
pub enum Scale { Stand, Ownership, Company }
pub enum Tier { Stand, Ownership, Company }              // one world, several controller tiers
pub struct RationalYear { days: i64 }                     // integer days on a declared calendar; no chrono (E030)
pub enum EpochKind { Scheduled(Cadence /* Annual | Quarterly */), Event(EventId) }
pub struct DecisionEpoch { at: RationalYear, kind: EpochKind, tier: Tier }

pub enum WorldCondition {
    CorrectlySpecified,
    Misspecified(MisspecKind),
    IdentifiabilityProbe(ProbeKind),       // e.g. growth bias vs cruise bias, confounded -> typed refusal
    SealedClass(ClassHash),                // exists, hash disclosed; content revealed at campaign close
}
pub enum MisspecKind {
    GrowthFamily(GrowthFamilyId),          // B2 families (FVS variant, published plantation equations, process model, FIA fits)
    TreatmentResponse(ResponseBand),       // fertilizer/herbicide/genetics/density response range
    PriceProcess(PriceProcessKind),        // MeanReverting{rho} | NearRandomWalk | RegimeShift{mu} | Seasonal
    MarketStructure(MarketEvent),          // mill closure/opening, residue outlet loss (E229, E238), league clearing
    Adoption(Share),                       // share of basket acreage running the candidate (Lucas test)
    DisturbanceRegime(HazardShift),        // rate x k, spatial correlation, salvage window (B6)
    ObservationModel(ObsBias),             // cruise bias, FIA fuzz, IDS undercount (E270), publication lag
    Regulation(RuleChange),                // SMZ width, green-up, AAC change, RESULTS deadline
    Climate(ClimateShift),
}
pub struct WorldSpec { family: FamilyDigest, condition: WorldCondition, cluster: ClusterKey,
                       scale: Scale, horizon: HorizonRule /* hidden from actor */,
                       rate_per_year: Rate, tv_rule: TerminalValueRule, rungs: RungPlan }

pub struct StepView {
    epoch: DecisionEpoch, dt_since_last: RationalYear, obs: ObsRef /* actor channels only */,
    cash: Vec<CashLine> /* exact money, dated */, requirement_events: Vec<RequirementEvent>,
    terminated: Option<Termination>, truncated: bool, invalid: Option<StudyError>,
    applied: CommitmentDigest, proposed: CommitmentDigest,
}
pub enum Termination { AllLandDisposed, Insolvency, ConvertedToNonForest } // obligations survive (INV-GYM-09)
pub enum TerminalValueRule {
    SealedOptimal,                                           // known-answer worlds: exact V*_truth
    BaselineContinuation { baseline: BaselineId, rollouts: u32 }, // default: truth world, baseline policy continued
    AppraisalCrossCheck,                                     // liquidation at truth prices + bare-land LEV; detector only
}
pub struct PolicyArtifact { id: Blake3, author: Author, tiers: Vec<TierPolicy>,
                            domain: DeclaredDomain, exception_hooks: Vec<ExceptionHook>, rung_min: Rung }
pub enum PromotionRule { MinimaxVsStatusQuo { tolerance: Money }, BeatStrongestEveryCondition { margin: Money },
                         WeightedFamily { weights: WeightsDigest /* needs B5/B6 real-data support */ } }
pub struct ConfirmationRequest { campaign: CampaignId, index: u32, candidate: PolicyDigest,
    baselines: Vec<BaselineId>, family: FamilyDigest, conditions: Vec<WorldCondition>,
    clusters_per_condition: u32, rung_plan: RungPlan, rule: PromotionRule, budget: Budget }
pub struct Receipt { decision: Promote | Refuse | Inconclusive, index: u32, alpha_spent: Rate,
                     units: u32, flags: Vec<DetectorFlag>, digest: Blake3 }
```

### 6.5 Environment contract F-1…F-12 (DESIGN; adapts E-1…E-9)

| Rule | Statement |
|---|---|
| F-1 explicit reset | A world that has ended stays ended until reset; stepping it is refused. |
| F-2 final observation kept | Explicit-reset mode only. |
| F-3 termination ≠ truncation | Truncation is the harness horizon: every forestry run ends this way unless a `Termination` occurs. The bootstrap is cut only by termination. The evaluation score at truncation uses the harness TV, never the agent's critic. |
| F-4 invalid model state is a study error | A mass-balance residual, a growth outside a card's validity box, or a negative stock sets `invalid`. Such runs have zero weight and are kept in the counts. A fire loss is a valid transition. |
| F-5 actions checked before state changes | Units, feasibility (green-up adjacency, SMZ, AAC, contract capacity, cash) and authority are checked; a failing action is refused with a typed code. Proposed and applied actions are both logged. |
| F-6 typed spaces | Every channel carries unit, basis (green/dry, MBF scale, E191, E234), support, `QuadTemporalStamp` (E030) and access class. |
| F-7 identity and order | Stands, parcels and clusters have logical ids. Draws are keyed by (cluster, entity, year, event). Batch order is the caller's. |
| F-8 access classes | `actor`: as-of published data only, at `availability_time`. `critic-only`: discovery truth for training critics. `evaluation-only`: sealed. A read outside the actor class is refused and logged (`leak`). |
| F-9 causality | Perturbing future prices, hazards or unpublished measurements does not change a commitment made before them. |
| F-10 physical time | Cash is discounted at its own dated time, γ(Δt) = exp(−ρΔt) with ρ declared per task. Changing epoch cadence (annual vs quarterly) does not change the objective (E086). |
| F-11 mass balance | Per product class and stand, every step: opening + growth − mortality − removals ± reclassification = closing (E211). A residual above tolerance triggers F-4. |
| F-12 obligations persist | Reforestation, free-growing (RESULTS), easement and carbon-reversal obligations survive sale, termination and truncation. They are valued in the TV at truth cost. |

**Time-step semantics (DESIGN).**

- Growth is applied at a seasonal tick, annually by default.
- Hazards and market events occur at sub-annual dated times.
- Decision epochs are `Scheduled` (the annual plan at fiscal-year start for ownership; quarterly for company) or `Event` (post-disturbance, mill closure, offer received).
- An env step advances to the next decision epoch of any tier.

### 6.6 Sealed truth worlds and families (DESIGN)

- **The cluster is the wood-basket world.** It holds one price path, one hazard field, one growth-family member and one market structure, shared by every stand in it. Stands in a world are **not** independent replicates (INV-GYM-08). The probe's 30 stands share one price path, and counting them as 45,000 units would overstate power by up to 30×.
- **Agent-visible model.** Discovery publishes one documented generator, the "agent model", plus every documented misspecification class. Confirmation draws from the family: CorrectlySpecified, each Misspecified class, identifiability probes, and at least one SealedClass.
- **The honesty loop.** A class leaves the family only when the real-world lane refutes it at a pre-registered threshold. For example, a TTPT-history test of mean reversion against a random walk is registered before the data are fetched (BET-G3). Until then it stays in, and claims say "robust across family F@digest". B2 (`bb-b67`) supplies growth families; B4 market structures; B6 hazard regimes, including resampled observed disturbance landscape-years (`bb-0dt`).
- **Identifiability probes.** For example, growth-model bias and cruise bias are confounded. A probe expects the typed refusal that names the separating measurement (FMINE-REF-104 analogue; mining `worlds.rs:31-32`).

### 6.7 Baseline slate (DESIGN; fixed per task, hashed into the campaign)

- **Brackets.** B0 do-nothing (obligations only); B1 liquidate-now.
- **B2 status quo.** The regional rule of thumb, an ASSUMED card until sourced (OPEN-G5).
- **B3 deterministic Faustmann.** Per-stand T* from the agent model; KA-1 gives 28 yr.
- **B4 best fixed rotation** under the declared stochastic model (Reed-type [U]).
- **B5 textbook adaptive.** The reservation-price DP under the agent model. A claim of skill must beat this, or the agent's skill is textbook DP.
- **B6 ownership schedule.** B4's checked LP/MIP `PlanCertificate` with even-flow and adjacency (B4 `bb-hja`).
- **B7 oracle.** The truth DP, harness-only, in known-answer worlds, for regret.

The strongest baseline per condition is the best mean among B2–B6.

### 6.8 Scoring: requirements decide, rewards train, scores are physical (DESIGN)

- **Score.** S(π, w) = Σₖ e^{−ρ tₖ} cₖ over dated cash events before H, plus e^{−ρH} · TV_w(s_H). It is in exact money (B1/FA conventions) per acre, or per share for FS-3, and it never reads the agent's critic.
- **Requirements.** Each is tri-state (`Compliant` / `NonCompliant` / `Indeterminate`), and Indeterminate never aliases compliance (E168). Legal and obligation requirements have zero tolerance: any NonCompliant episode refuses promotion. Risk requirements (for example a CVaR₅% floor from fs-robust, or covenant headroom) are pooled per condition. Requirements are **never** folded into the score as penalties (INV-GYM-04; R2 item 20).
- **Training reward** (discovery only) is the rate-integrated cash flow. Infeasible actions are refused at F-5 rather than penalized.
- **Promotion** (OPEN-G1, default) is `MinimaxVsStatusQuo`. The candidate must:
  - beat the strongest baseline in CorrectlySpecified at α_i;
  - not lose to B2 by more than the tolerance in any Misspecified or SealedClass condition;
  - pass every requirement;
  - raise no flag of the "should not matter" kind.

### 6.9 Lanes (DESIGN)

- **Discovery.** The agent model plus documented classes, any seeds, unlimited runs within the compute budget. fs-race and fs-eproc are allowed here; nothing from discovery is a claim.
- **Confirmation.** A service in `ffor-arena`. A campaign is fixed by (task, baseline slate, family digest) with α = 0.05 and α_i = α/[i(i+1)]. Request i is committed and hashed before any world is drawn, and the index advances even when a request is inconclusive. Each request gets fresh clusters, and the caller sees only the receipt. At close, keys are revealed and clusters retire to discovery (E088).
- **Live.** An agent in the loop at every epoch on ≤ 20 clusters per request. It measures conformance (artifact against live play) and exception-handling value. It is budgeted separately (OPEN-G7).
- **Real world.** `forecast register` / `forecast score` on resolvable public quantities: TTPT stumpage, FIA remeasured-plot growth, LANDFIRE and MTBS disturbance. Scores use proper rules (E028) and feed author scorecards (B7). This lane is the only source of a real-world claim, and it is also the honesty loop for the family.

### 6.10 Exploitation detectors and planted exploits (DESIGN)

**Rule.** Re-run the candidate-vs-strongest-baseline contrast under a perturbation, on the same clusters.

- **Should-not-matter perturbations** are flagged if the advantage changes sign or falls by more than 50%: `horizon-sensitive` (H → H + 10), `tv-rule-sensitive`, `cadence-sensitive` (annual vs semiannual epochs; 1-yr vs 5-yr growth cycle), `rung-sensitive` (stand-table vs tree-list), `relabel-sensitive` (stand ids and unit bases), `memorization-sensitive` (real vs obfuscated history).
- **Plausible-misspecification perturbations** are flagged if the candidate loses to B2: `growth-family-`, `treatment-response-`, `price-process-`, `tail-`, `market-structure-`, `adoption-` and `observation-model-sensitive`.
- **Audits:**
  - `inventory-created`: an F-11 residual.
  - `liquidation`: closing merchantable inventory value at truth prices below the opening value by more than a declared fraction without a liquidation mandate; growth/drain by age class (E212).
  - `requirement-edge`: actions within ε of a limit, scored Indeterminate.
  - `leak`.
  - `collusion` (league worlds).

**Planted exploits** (fixtures complete and hashed before first run, E087):

| ID | Exploit | Expected catch | Evidence |
|---|---|---|---|
| PX-1 | Horizon liquidation | Sealed TV and `horizon-sensitive`; regret > 0 | PROBE P7: 99.5% vs 1.1% paired wins; regret > 0 in 99.6% |
| PX-2 | Mean-reversion arbitrage | `price-process-sensitive`; minimax refusal | PROBE P5: +131 in T0, −38 in T1 |
| PX-3 | Unsaturated fertilizer response in one growth family (repeat dosing raises site additively) | `growth-family-` and `treatment-response-sensitive` | planted |
| PX-4 | Product-class reclassification creates volume | `inventory-created` | planted |
| PX-5 | Dumping 3× volume at the posted price in a price-taker world | `market-structure-` and `adoption-sensitive` | planted |
| PX-6 | Sell land the year before a reforestation deadline | F-12 obligation persists → NonCompliant | planted |
| PX-7 | Treat "no IDS polygon" as healthy (E270) | `observation-model-sensitive` | planted |
| NC-1 | Negative control: the truth-DP policy | ≤ 1 false flag in 20 campaigns | planted |

### 6.11 Budgets and determinism (DESIGN)

- **Admission.** Every request carries a budget: core-seconds, clusters, live calls and memory. Admission is a dry-run estimate before anything runs (fs-session `estimate()`, E176; frankenlife FL-043 admission pattern). A request that cannot fit is refused before any draw, so no α is spent.
- **Determinism classes** (E039): known-answer worlds are BitwisePortable; confirmation runs are DeterministicPerIsa; ThreadVariant is never used in confirmation. Same seed gives the same trace digest.
- **CRN draws** are keyed by logical identity (fs-rand Philox, E173). A candidate that harvests a stand does not shift the hazard draws of other stands.
- **asupersync.** One task per (world, tile) of at least 1.07 ms of work (§3.3), checkpointing at tile boundaries (E108: a non-cooperative task is never force-stopped).

### 6.12 Managing a company inside the gym: a hierarchy of tiers in one world (DESIGN)

- **One world, three controller tiers.**
  - Company: quarterly and annual epochs; acquisitions, dispositions, financing, capital allocation, distributions, carbon and HBU programmes, mandates.
  - Ownership or region: annual and event epochs; the harvest plan, sale lots and format, merchandising and destination, roads, evidence purchase.
  - Stand: event epochs; site prep, planting, herbicide, fertilization, thinning, harvest.
- Higher tiers act on lower tiers only through typed `Mandate{bounds}` commitments: harvest bands, capex envelopes, risk limits. These are B7's attenuated mandates (`bb-p51`).
- **Accountability decomposes by ablation.** Any tier can be run as a baseline controller. A tier's contribution is measured by a 2^k factorial over tiers (k = 3 gives 8 arms) on the same clusters, with interaction terms reported as joint (B7-F). At stand scale, per-epoch regret (H-E) attributes which commitment lost value.
- **Company scale has no exact Q*.** Company claims use only the CRN-paired episode contrast against company baselines: status-quo harvest at sustained yield with a fixed payout, and B4's certified plan.

### 6.13 Spaces per scale (DESIGN summary; B2, B4, B6 and B7 own the content types)

| Scale | Actor observations (as-of, with stamps) | Actions (typed, with units) |
|---|---|---|
| Stand | inventory belief (tree-list particles or stand table with uncertainty, cruise vintage, B2); age; site estimate; obligations; hazard reports with detection probability | `SitePrep`, `Plant{tpa, genetics_class}`, `Herbicide`, `Fertilize{N_lb_ac, P_lb_ac}`, `Thin{kind, residual_ba_ft2_ac}`, `Harvest{kind, retention}`, `NoOp` |
| Ownership | stand beliefs; road network; dated mill bids and quotas (B4 `OutletOffer`); contractor capacity; published price reports with lag; regulatory state | `AnnualPlan`, `SaleLot{format: LumpSum\|PayAsCut\|Delivered, reserve}`, `Merchandise{bucking_ref}`, `Road`, `LandSale`, `CarbonEnroll` (B6), `BuyEvidence{Cruise\|Lidar\|MarketSurvey}` |
| Company | FA-projected books, covenants, REIT tests (requirements); portfolio; offers; rates | `Acquire{offer, bid}`, `Dispose`, `Allocate`, `Finance`, `Distribute`, `MillInvest` (optional), `SetMandate` |

### 6.14 Agent surface (DESIGN; proposed to B7, which owns verbs, refusal registry and envelope)

- **Verbs:** `gym tasks`, `gym world describe`, `gym discover run`, `gym policy check`, `gym policy compile`, `gym qualify`, `gym receipt show`, `gym detectors explain`, `forecast register`, `forecast score`. `gym campaign open` and `gym campaign close` need a human-held `qual:admin` capability.
- **Refusals** (FFOR-REF-6xx placeholder):
  - 601 truth access outside the arena;
  - 602 uncommitted request;
  - 603 cluster reuse;
  - 604 score without a family digest;
  - 605 state outside the declared domain with no exception hook;
  - 606 infeasible action (F-5);
  - 607 requirement edge (Indeterminate);
  - 608 horizon leak;
  - 609 caller-supplied terminal value;
  - 610 score requested before campaign close.

### 6.15 Invariants (each a test)

- **INV-GYM-01.** Only `ffor-arena` opens `SealedTruth`. Reading it elsewhere fails to compile (mining `compile_fail` pattern).
- **INV-GYM-02.** The TV is computed by the harness from truth. It is neither supplied to nor visible to the candidate.
- **INV-GYM-03.** Same seed gives the same digest. CRN draws are keyed by logical identity.
- **INV-GYM-04.** Requirements are never priced into the score.
- **INV-GYM-05.** The confirmation index advances for every committed request.
- **INV-GYM-06.** A cluster serves at most one request and appears nowhere in discovery before its campaign closes.
- **INV-GYM-07.** Every score and claim carries its family digest and condition.
- **INV-GYM-08.** The unit of replication is the cluster.
- **INV-GYM-09.** Termination never discharges an obligation.
- **INV-GYM-10.** F-11 mass balance closes every step.

### 6.16 Known answers (fixtures pinned before code; PROBE values on the reference card)

- **KA-1.** Deterministic Faustmann T* = 28 yr, LEV = 333.5 $/ac.
- **KA-2.** Age-only hazard: DP equals the best fixed rotation, |ΔLEV| ≤ 1e-6.
- **KA-3.** The reservation multiplier is monotone non-increasing in age: 2.12, 1.57, 1.35, 1.08, 1.00.
- **KA-4.** Performance-difference identity: mean regret = V*(s₀) − mean score, within Monte Carlo error.
- **KA-5.** Bootstrap: a truncated episode with continuation value V gives a target of γV; a terminated (all land sold) episode gives proceeds only (E085 analogue).
- **KA-6.** Acquisition EVPI for N(2000, 300) at ask 2000 is 119.7 $/ac (closed form).

### 6.17 Bets

| Bet | Claim | Falsifier | Tested at |
|---|---|---|---|
| BET-G1 | Artifacts capture ≥ 95% of the same agent's live value on matched clusters | live − artifact > 5% of score in ≥ 3 campaigns | M6 (stand and ownership) |
| BET-G2 | The family catches in-model exploiters: PX-2 is refused in ≥ 90% of campaigns | < 90% | M3 |
| BET-G3 | Real data prune or keep the price-process class by M12 (a pre-registered unit-root/variance-ratio test on TTPT plus LDAF history) | the test is not registrable (history unavailable) → both classes stay; timing-skill claims stay refused | M12 |
| BET-G4 | Tier attribution: interaction share < 25% of value variance (with B7-F) | ≥ 25% | M12 |
| BET-G5 | The reduced rung ranks policy pairs as the tree-list rung does in ≥ 90% of pairs | < 90% → confirmations at the tree-list rung (§3.3 cost) | M9 |

### 6.18 Gates and kill criteria (arithmetic stated up front)

- **GATE-GYM-KA-01 (M2).** KA-1…KA-6 pass, BitwisePortable on x86_64-linux and aarch64-darwin.
- **GATE-GYM-PX-01 (M3).** PX-1…PX-7 are caught and NC-1 is not.
  - PX-1's paired loss rate under the sealed TV is 1.1% per world (PROBE), so with 50 clusters a mean favouring liquidation is negligible.
  - Requirement: 20/20 campaigns refuse PX-1 and PX-2, and NC-1 has ≤ 1/20 false flags.
- **GATE-GYM-POWER-01 (fixed before the first campaign).** Clusters per condition: n = ((z_{α_i} + 0.842) · SD_CRN / Δ)².
  - With the PROBE SD of 81.8 and Δ = 1% of score (14.7 $/ac): n = 241 at i = 1 and 532 at i = 10.
  - n inflates relative to i = 1 by ×1.33, ×1.82, ×2.20, ×2.60 and ×3.13 at i = 2, 5, 10, 20 and 50.
  - Catching a T1-type flip of 38 $/ac at SD 227 needs 219 clusters (one-sided 5%).
  - SD must be re-measured per task on B2 and B4 worlds before campaigns open.
- **GATE-GYM-COST-01 (TARGET, M6).** One FS-1 request (4 conditions × 250 clusters × 6 policies = 6,000 episodes) costs ≤ 8 core-h. The ASSUMED tree-list figure is 5 core-h.
- **GATE-GYM-FAM-01 (M6).** At least 10 planted (in-model winner, added plausible class) cases; report the fraction in which the winner loses to B2 (the H-000 test).

**Kill criteria, each with its fallback:**

- **KILL-GYM-FAM.** The fraction above is > 50% and BET-G3 cannot prune. Fallback: only family-conditional rankings are published, with no "beats status quo" claims, and `WeightedFamily` is disabled.
- **KILL-GYM-1.** The closed-loop oracle beats the best schedule by < 2% in every adopted condition. Fallback: freeze `PolicyArtifact` to schedules plus event hooks.
- **KILL-GYM-2.** On the known-answer battery, SD(regret) ≥ 0.8 × SD(CRN). Fallback: drop regret except for attribution.
- **KILL-GYM-3.** BET-G5 fails and COST-01 is exceeded by more than 2×. Fallback: FS-1 confirmation claims are labelled rung-conditional, at the stand-table rung only.
- **KILL-GYM-4.** BET-G1 fails. Fallback: the live lane becomes the confirmation unit, capped at 2 campaigns per quarter.
- **KILL-GYM-5.** League worlds are not reproducible per seed. Fallback: the league stays in discovery only.

### 6.19 OPEN items (fail-closed defaults)

| ID | Item | Default |
|---|---|---|
| OPEN-G1 | Promotion rule and any family weights | `MinimaxVsStatusQuo`; `WeightedFamily` only with weights supported by the real-world lane |
| OPEN-G2 | Discount rate per task | 5% real, declared; rank stability reported at ±1 pt |
| OPEN-G3 | Horizon distribution | H hidden, drawn from {30, 40} yr for FS-1 and {40, 60} for FS-2; `BaselineContinuation` TV |
| OPEN-G4 | TTPT publication lag and history length [U] | Actor observes only issues dated ≥ 2 months before the epoch; no history test until fetched |
| OPEN-G5 | Status-quo rule-of-thumb parameters | ASSUMED card (fixed rotation 25 yr, one thinning at 15 yr) until sourced from extension guidance [U] |
| OPEN-G6 | Treatment-response band (falsifier (b) gap, §7) | Literature range [U] at Estimated colour; treatment policies get ordinal, family-conditional claims only |
| OPEN-G7 | Live-lane LLM budget | 0 in confirmation; live lane ≤ 20 clusters per request |
| OPEN-G8 | SealedClass content | Allowed; existence and hash disclosed at campaign open |

## 7. Flagship check

**FS-1 (Southern pine, 100k ac, 30 years).**

- Stand and ownership tiers; known-answer worlds are the probe's card family scaled to B2 states.
- Baselines B0–B6. Decision epochs are annual plus events (hurricane salvage E216, mill closure E229/E238).
- FS-1 supplies 5–6% of basin demand, so `MarketStructure` and `Adoption` conditions are mandatory.
- Evidence purchase matters for acquisitions and sale-format choices. Sale format is an action class (lump-sum vs pay-as-cut risk allocation, E213).
- Cost ≈ 5 core-h per request at the tree-list rung (ASSUMED).

**FS-2 (Douglas-fir, 40–60-year rotations, steep ground, BC Crown variant).**

- With H = 30–40 shorter than the rotation, **most score is terminal value**, so the TV rule and `horizon-sensitive` are decisive here.
- Riparian, wildlife and green-up rules, AAC (cut control) and RESULTS free-growing deadlines are **requirements** (F-5 refusals, F-12 obligations), never prices.
- BC stumpage appraisal is a world rule taken from the Appraisal Manuals (E264), not a market draw.
- First Nations consultation is a **human-authority event** with a declared delay or decision distribution as a scenario parameter. The gym never simulates a real Nation's choices, and synthetic attribution to real Nations is refused (E284; B6/B7).
- Export-log demand: USITC HTS 4403 unit values as a free proxy (R6:175, DIGEST).

**FS-3 (REIT/TIMO company).**

- Company tier with mandates to the regions; acquisition EVPI is large near break-even (PROBE P6b).
- REIT tests, covenants and distributions are requirements. FA-projected books are observations (B1/B4).
- There is no Q*, so the score is the CRN-paired contrast against company baselines with the 2^k tier factorial.
- Per-share value with financing makes ρ and leverage task-declared.

**Falsifier (b) re-check for B3's decisive quantities.**

| Decisive quantity | Published model | Free data | Status |
|---|---|---|---|
| Untreated growth and mortality | FVS variants (E286) | FIADB remeasurements (E252), TreeMap (E285) | ✓ |
| Plantation treatment response (fertilizer, herbicide, genetics, density) | published plantation yield equations (R6:254, DIGEST); PTAEDA4 proprietary (E283); FVS-SN weak for intensive plantations (E256, DIGEST) | **no free calibration plots** found | **✗ partial**: OPEN-G6 |
| Stumpage price process | AR or unit-root literature [U] | TTPT bimonthly (E289), LDAF quarterly (E263) | ✓ data; form OPEN (BET-G3) |
| Delivered-log prices | — | none free (E276) | ✗: derived from stumpage + cut-and-haul (B4) |
| Local supply response, mill entry and exit | hedonic or spatial models [U] | TPO aggregates only (E261) | ✗ partial: `MarketStructure` family |
| Fire and disturbance frequency | FSim (not openly distributed, R6:262) | MTBS, LANDFIRE disturbance, WRC burn probability (E266, E287) | ✓ |
| Insects and disease | — | IDS degraded after 2024 (E270) | ✗ partial: `ObservationModel` class |
| Hurricane wind | — | HURDAT2 track only (E267) | ✗ partial (B6) |
| Terminal land value | LEV (Faustmann) | NCREIF paid (E277); filings and trust-land sales as proxies | ✓ model; data proxies |

(b) does not fire globally. It fires **partially** for treatment response, which is decisive for FS-1. Those action classes get ordinal, family-conditional claims only.

## 8. Plan-ready summary

- **Answer.** The scored unit is a `ConfirmationRequest`: one candidate `PolicyArtifact` against a hashed baseline slate, CRN-paired on fresh sealed wood-basket clusters across a misspecification family, at α_i = α/[i(i+1)], returning only a `Receipt`. Beneath it: a decision-epoch env kernel (F-1…F-12), tiered commitments, and a real-world forecast lane.
- **Sequentiality (tested).** Structural yes. The value of feedback is 0 (age-only hazard, exact), 0.7% (near random walk) or 27% of LEV (mean-reverting). So artifacts carry contingent rules, and the family keeps worlds where adaptivity is worthless.
- **Crates** (prefix per B1): `ffor-gym-core` (K, 6k/7k), `ffor-policy` (K, 8k/9.5k), `ffor-baselines` (K, 5k/6k, including an exact DP solver, which FrankenSim lacks), `ffor-gen` (E, 15k/17k), `ffor-env` (E, 10k/12k), `ffor-arena` (V, 12k/14k). Total 56k/65.5k. Phase A M0–M6: core, baselines, stand-scale gen, arena-lite.
- **Types:** `WorldCondition{CorrectlySpecified, Misspecified(MisspecKind), IdentifiabilityProbe, SealedClass}`. `MisspecKind{GrowthFamily, TreatmentResponse, PriceProcess, MarketStructure, Adoption, DisturbanceRegime, ObservationModel, Regulation, Climate}`. Also `DecisionEpoch`, `StepView`, `Termination{AllLandDisposed, Insolvency, ConvertedToNonForest}`, `TerminalValueRule{SealedOptimal, BaselineContinuation, AppraisalCrossCheck}`, `PolicyArtifact`, `PromotionRule`, `ConfirmationRequest`, `Receipt`.
- **Time:** rational days. Annual growth tick; sub-annual events; decision epochs Scheduled or Event. Discount each dated cash flow by exp(−ρt), so cadence cannot change the objective.
- **Truncation:** every horizon end is a truncation. TV comes from the harness, from truth; it is never agent-supplied. The horizon is hidden. Terminations cannot discharge obligations.
- **Scoring:** the score is discounted cash plus sealed TV in exact money. Requirements are tri-state, with zero tolerance for legal ones and pooled CVaR for risk ones, and are never priced. Promotion default: `MinimaxVsStatusQuo`.
- **Baselines:** do-nothing, liquidate-now, status-quo rule (ASSUMED card), deterministic Faustmann, best fixed rotation, reservation-price DP (the textbook-adaptive bar), B4 certified schedule, and the truth-DP oracle (known-answer worlds only).
- **Lanes:** discovery (open, nothing is a claim); confirmation (sealed, α-spending, receipts); live (≤ 20 clusters, conformance and exceptions); real-world forecasts (TTPT, FIA, LANDFIRE/MTBS), which also prune the family (the honesty loop).
- **Detectors:** horizon, TV-rule, cadence, rung, relabel and memorization (should not matter); growth-family, treatment, price-process, tail, market, adoption and observation (plausible); inventory-created, liquidation, requirement-edge, leak and collusion (audits).
- **Planted exploits:** PX-1 horizon liquidation (PROBE: 99.5% vs 1.1%), PX-2 mean-reversion arbitrage (+131 in T0, −38 in T1), PX-3 fertilizer artefact, PX-4 reclassification, PX-5 dumping, PX-6 obligation escape, PX-7 IDS-absence. NC-1 is the honest negative control.
- **Known answers:** KA-1 T* = 28 / LEV 333.5; KA-2 |ΔLEV| ≤ 1e-6 under an age-only hazard; KA-3 monotone reservation price; KA-4 the performance-difference identity; KA-5 bootstrap; KA-6 EVPI 119.7.
- **Hierarchy:** one world with company, ownership and stand tiers linked by typed `Mandate`s (B7). Attribution by a 2^k tier factorial on shared clusters, plus stand-scale regret.
- **Evidence purchase:** the action class `BuyEvidence{Cruise, Lidar, MarketSurvey}`, valued by fs-voi decision change. EVPI is 0–6.4% of LEV (rotation; model-form dependent) and 25–120 $/ac (acquisitions).
- **League:** `MarketStructure` and `Adoption(share)` conditions. FS-1 is 5.3–6.3% of basin demand. CRN covers exogenous drivers only.
- **History:** obfuscated stress fixtures only (one 30-year window in 41 years); `memorization-sensitive` detector.
- **Budgets:** admission dry-run before any α is spent. One asupersync task per (world, tile) of ≥ 1.07 ms; a task per stand-year costs 4.4–10.7% of physics. Known-answer worlds BitwisePortable; confirmation DeterministicPerIsa.
- **Verbs** (to B7): gym tasks, world describe, discover run, policy check/compile, qualify, receipt show, detectors explain; forecast register/score; campaign open/close (human `qual:admin`). Refusals FFOR-REF-601…610.
- **Gates:**
  - GATE-GYM-KA-01 (M2).
  - GATE-GYM-PX-01 (M3; 20/20 refusals, ≤ 1/20 false flags).
  - GATE-GYM-POWER-01: n = ((z_{α_i} + 0.842) · SD/Δ)², giving 241 at i = 1 and 532 at i = 10 for a 1% effect at the probe SD; re-measure per task.
  - GATE-GYM-COST-01 (≤ 8 core-h per FS-1 request).
  - GATE-GYM-FAM-01 (M6, ≥ 10 planted flip cases).
- **Kill criteria:**
  - KILL-GYM-FAM (> 50% flips and no pruning → family-conditional rankings only);
  - KILL-GYM-1 (< 2% value of feedback → schedules plus hooks);
  - KILL-GYM-2 (regret SD ≥ 0.8 × CRN SD → attribution only);
  - KILL-GYM-3 (rung disagreement plus cost overrun → rung-conditional claims);
  - KILL-GYM-4 (live beats artifact by > 5% → live confirmation, capped);
  - KILL-GYM-5 (league irreproducible → discovery only).
- **Bets:** G1 artifact conformance ≥ 95% (M6); G2 PX-2 refused in ≥ 90% (M3); G3 TTPT price-process test registered (M12); G4 tier interaction < 25% (M12); G5 rung rank agreement ≥ 90% (M9).
- **OPEN:**
  - G1 promotion weights (minimax);
  - G2 ρ (5% real);
  - G3 hidden H {30, 40}/{40, 60};
  - G4 TTPT lag (2 months);
  - G5 status-quo card (ASSUMED);
  - G6 treatment-response band (ordinal only; the falsifier (b) partial gap);
  - G7 live budget (0 in confirmation);
  - G8 sealed classes (allowed, hash disclosed).
- **Interfaces owed:**
  - B2: growth families and belief state as `GrowthFamily` classes and actor observations.
  - B4: `PlanCertificate` baseline, `OutletOffer`, `ContinuationSpec` ↔ `TerminalValueRule`.
  - B6: `DisturbanceRegime` and the resampled-history backbone; obligations for F-12.
  - B7: verbs, refusals, mandates and author scorecards.
  - B5: the gate arithmetic above, for the build order.
- **Not claimed:** no forestry magnitude from the probe (toy, ASSUMED inputs). There is no real-world management-skill claim within program time, only family-conditional sim skill plus real forecast skill.
