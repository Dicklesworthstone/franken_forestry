# B6 — Risk, carbon and obligations: what is a world quantity, what is a contract quantity, and what is counterfactual

| Field | Value |
|---|---|
| Pass | B6 (subagent `sub_6`), session `RS-20261127-how-should-frankenforestry-be`, parent Q-001 (`bb-h4y`) |
| Pivotal question | PQ-6. How are fire, insects and disease, wind, ice, hurricanes and drought, correlated losses and insurance, carbon (IFM baselines, additionality, leakage, buffer pools, permanence, reversals, registries), regulation (state forest-practices acts, BMPs and SMZs, ESA, CWA §404(f), BC FRPA, reforestation obligations), certification (SFI, FSC, PEFC), and Indigenous rights, consultation and OCAP represented honestly in claims and guards, and which quantities are Indeterminate by design? |
| Inputs read | `intake/MO-PASS-B1-B7.md`; `intake/question_of_record.md` (FS-1/2/3, H-000); `MOR_CASE.md` (all parts); digests R1 §1 (Claim, evidence classes, NL rules, UU forms, guards, refusals, flags), R2 §0, §1.1 Lodestar, §1.4 Highwall, §1.8 Freeboard, §1.14 Hallmark, §5–§6, R3 §11.2–§11.5, R4 §7.9, §7.10, §7.15, §7.16, R6 §0, §1.3, §1.6, §1.8, §1.11–§1.15, §4. Primary: mining plan (grep plus ranges 677–725, 747–769, 827–870, 1148–1165, 2118–2130, 2523, 3387–3480, 3590–3640, 5040–5075, 8293); FrankenSim `fs-thermal/CONTRACT.md:1870–1996`, `fs-thermal/src/enthalpy/pyrolysis/slab/charring.rs:1–12`, `fs-atmo/CONTRACT.md:1–14`, `fs-atmo/src/lib.rs:70–90`, `fs-system/CONTRACT.md:10–18`, `fs-evidence/src/uncertainty.rs:835–930`, `AGENTS.md:233–265`; owner documents `deep_research_prompt.md:132–147`, `deep-research-result-chatgpt.md:184–209, 484–494`. External (10 calls): 33 U.S.C. 1344 (Cornell LII); CAR Forest Project Protocol v5.0 PDF (text extracted locally); BC FRPA (BC Laws, three offsets); four searches (CAR permanence, Verra VM0045, OCAP, FSim/WRC methods). |
| Commits checked | frankensim `3da30373cc` (2026-11-27; MOR_CASE read `6638c9d3`, so FrankenSim moved during the session, and every FrankenSim line cited here was re-read at `3da30373cc`); franken_mining `ac1f7c06`; franken_accounting `b91345bc`; asupersync `9c64d5d89`; frankenlife `0ee9815` (`git -C <repo> log -1 --format='%h %cs'`). |
| Probe | `deliverables/scripts/b6_risk_probe.py` (standard library only; `python3 -I b6_risk_probe.py`). All hazard rates in it are an **illustrative grid**, not measurements of any real ownership. |
| Beads | H-B6-A `bb-ckz`, H-B6-B `bb-o8x`, H-B6-C `bb-unn`, H-B6-D `bb-0dt` (third alternative), H-B6-E `bb-w4x`, H-B6-F `bb-bxj`. |
| Label legend | **FACT**: verified in this pass, with `path:line`, a command and its output, or a fetched primary text. **DESIGN**: proposed by this pass. **HYPOTHESIS**: testable, not yet tested. **TARGET**: a measurable goal. **OPEN**: unresolved, with a fail-closed default. **[U]**: not verified locally or only seen in a search-result summary; context, not proof. **DERIVATION**: arithmetic from stated inputs (probe section numbers given as `P§n`). |

## 0. Verdict (one screen)

| H | Hypothesis | Verdict | Confidence | Role in the final design |
|---|---|---|---|---|
| H-B6-A | Baseline: rename mining's risk and obligation machinery (Highwall, Lodestar absence, Freeboard, Hallmark, ScenarioIndex) | **DOWNGRADE** (survives as substrate) | high | About two thirds of the constructs transfer unchanged (§3.1). Six mechanisms are new: decaying absence, joint catastrophe draws coupled to markets, counterfactual quantities, obligations put into relief by disturbance, sovereign data, and protocol-edition renderers. |
| H-B6-B | Incumbent hazard products and protocol calculators as exogenous per-stand rates | **DOWNGRADE** | high | Products are marginal **calibration and validation targets** (VAL/CAL), never the generator. Per-pixel independence understates P(≥5% annual loss) by more than 10⁸⁰⁰⁰ (P§2). Protocol calculators survive as pure **renderers** inside H-B6-E. |
| H-B6-C | Bottom-up FrankenSim physics (Rothermel on LANDFIRE fuels, fs-atmo wind, fs-thermal char, mechanistic windthrow) | **DOWNGRADE** to a contrast lane | medium | Physics enters only as a **bounded relative modifier** (treatment A vs B on the same draw), coloured `Estimated`, never as an absolute probability. Wildland spread stays downstream; member charring is an upstream card-plus-oracle ask. Kill gate KILL-B6-PHYS. |
| H-B6-D | **Third alternative.** Hazard is a sealed resampling of observed disturbance landscape-years (a historical event-set backbone) | **SURVIVE (amended)** | medium | **The frequency and correlation backbone.** Amended with: a parametric tail extension carrying a UU term beyond the record, a declared non-stationarity family (a misspecification class for the gym), and management effects only through C's bounded modifiers. Kill gate KILL-B6-BACKBONE. |
| H-B6-E | Every carbon and obligation quantity is typed World, Contract or Counterfactual; counterfactuals only by paired sealed branches | **SURVIVE (amended)** | medium-high | **The epistemic rule of the pass.** Amended for matched-control baselines (VM0045 [U]), which make a baseline a statistical estimate with a structural assumption, not truth. Obligations gain a `relief_pending` state, because BC FRPA s.108 makes post-disturbance relief a ministerial determination (FACT). |
| H-B6-F | Price obligations as expected-penalty costs in the objective | **KILL** | high | Becomes a ban, G-OBL-3: legal constraints are never priced. CWA §404(f) exemptions are conditional on BMP-conforming roads and void under recapture (FACT), so a violation changes the legal regime rather than adding a marginal cost. |

**Answer in one sentence (DESIGN).** Risk, carbon and obligations are carried by three typed measurand families:

- **World quantities.** Stocks, losses and burned or damaged area. They are measurable with error and calibratable through registered forecasts.
- **Contract quantities.** Credits issued, buffer contribution, leakage deduction, SMZ width, free-growing date and AAC. Each is a deterministic function of World inputs under a named rule edition, computed by pure, edition-pinned renderers.
- **Counterfactual quantities.** Additionality, true leakage and the true baseline. They are computable **only inside sealed gym worlds**, as paired common-random-number branches, and in reality are `Refused` or carry a flip margin, with calibration `NotCalibratable`.

Disturbance comes from a sealed **historical event-set backbone** (H-B6-D) with a UU-bearing tail, calibrated against incumbent marginals (B), with management effects only as bounded contrasts (C). Obligations are Freeboard requirement sets with disturbance-driven re-opening (A, amended). Nothing in the system states "safe", "compliant", "certified", "verified", "additional" or "consulted".

**Indeterminate by design** (full table in §6.3):

- real-world additionality, true leakage and the true counterfactual baseline;
- the probability of a beyond-record catastrophe season;
- pest presence where no sensitive survey looked;
- drought-versus-insect attribution of a mortality pulse;
- the probability of a future rule change or species listing;
- legal compliance, certification conformance, consultation adequacy and the existence or scope of Aboriginal rights;
- the avoidable-versus-unavoidable reversal classification in reality;
- insurance pricing for timber.

## 1. The paradox in risk, carbon and obligation terms

The question of record says the gym is either fast and untrustworthy or honest and too slow. PQ-6 sharpens this in three ways.

1. **The decisive losses are rare, correlated and heavy-tailed, and the record is short.**
   - A tail-ignoring policy wins most episodes. At an illustrative 1%/yr major-event rate, 74% of 30-year episodes contain no event (DERIVATION, P§10).
   - Scoring on the mean episode outcome therefore teaches agents to skip mitigation, insurance and diversification.
   - The free record cannot fix this. The continuous 30 m disturbance products run 1984/1985–2025, about 41 years (MTBS, LCMS, CanLaD; E266, E273, R6:81, :83, :215). From 41 years the 95th-percentile annual loss has no finite upper confidence bound at 90%: the shortest interval runs from the 37th order statistic to "beyond the record" (P§3). A 1%/yr event appears at least once in such a record only 33.8% of the time.
2. **Carbon pays for a quantity defined against a world that never happens.**
   - CAR's credits are the difference between actual and baseline stocks. The baseline is a modelled 100-year scenario (FACT, CAR FPP v5.0 extracted text, "estimate 100 years of carbon stock changes", line 2408 of the extracted text).
   - "Additional" cannot be measured, even in principle, on the real project.
   - Yet the money is real, and it can reverse. CAR counts a reversal whenever QR_y < 0 "regardless of the cause" (FACT, §7.1).
3. **Obligations are not numbers.**
   - Whether a harvest complied with a forest-practices act, whether a certificate holder conforms, or whether consultation was adequate is a determination by a regulator, auditor, court or the Crown.
   - The determinations are themselves state-dependent. After a wildfire, BC relief from a free-growing obligation is something the minister "must grant" only if the holder "did not cause or contribute to the cause of the damage" or "exercised due diligence" (FACT, FRPA s.108(1)(b)).

**Hidden mechanism (DESIGN).** The rescue is separation, not more modelling:

- Type separation (World / Contract / Counterfactual) stops a protocol number being laundered into a climate fact.
- Sealed worlds make counterfactuals computable exactly where truth is known, by forking the world with and without the project on the same random draw (frankenlife `flife branch PARENT DIR --at T`, E099; fs-rand Philox keyed by logical identity, E173).
- A history backbone makes correlation honest without claiming physics.
- Management effects enter only as bounded contrasts, so an agent cannot win by finding a hazard-model blind spot outside the declared interval.
- Scoring moves from episode means to joint-draw CVaR over a sealed tail family.

## 2. Hypotheses

### H-B6-A — Baseline: rename mining's machinery (`bb-ckz`, origin: proposed)

- **Claim.** Mining's constructs cover PQ-6 by renaming alone:
  - Highwall's three-valued triggers and "PoF only with a reference class";
  - Lodestar's absence classes A0–A4 and G-ABS;
  - Freeboard's `RequirementSet`, `EsCommitment`, `OB-COMMIT`, G-FREE-1 and the three-numbers rule;
  - Hallmark's store-once-render-many and "never classifies";
  - Helm's `ScenarioIndex` with CVaR on joint draws;
  - BD-354 insurance-recovery evidence.
- **Mechanism.** Evidence honesty for hazards and obligations does not depend on the domain.
- **Falsifier.** At least one decisive PQ-6 quantity needs a mechanism with no mining counterpart.
- **Expected evidence.** A construct-by-construct map, with gaps where the mining target is static, single-owner or measurable.
- **Cheapest test.** Map each PQ-6 item to a primary-source mining line (§3.1).

### H-B6-B — Incumbent products as exogenous per-stand rates (`bb-o8x`, origin: proposed)

- **Claim.** Use WRC/FSim burn probability, NIDRM, IDS, MTBS and HURDAT2 directly as per-stand annual hazards, and carbon protocol calculators as rule engines. The system generates no hazard of its own.
- **Mechanism.** The incumbents already integrate fuels, weather and ignition, so reusing them is cheaper and more defensible.
- **Falsifier.** Any one of:
  - marginals cannot produce portfolio tails;
  - static products cannot respond to management;
  - coverage gaps break FS-2 or FS-1.
- **Expected evidence.** Tail arithmetic, product vintages and coverage.
- **Cheapest test.** P§2 tail comparison; R6 rows.

### H-B6-C — Bottom-up FrankenSim physics (`bb-unn`, origin: proposed)

- **Claim.** Simulate hazard bottom-up:
  - fire spread from LANDFIRE FBFM40 fuels with Rothermel surface spread and Van Wagner crown initiation;
  - wind from fs-atmo;
  - member char and degrade from fs-thermal;
  - windthrow from turning moment against anchorage and green MOR;
  - carbon pools on the fs-system mass ledger.
- **Mechanism.** A management-responsive hazard gives agents real leverage over risk.
- **Falsifier.** Any one of:
  - the carriers are missing or barred by FrankenSim's contribution rules;
  - output is capped at `Estimated`;
  - the dominant uncertainty is ignition, weather and tail frequency, not spread physics.
- **Expected evidence.** Contracts, the matdb census, AGENTS.md rules.
- **Cheapest test.** Read the contracts (§3.3).

### H-B6-D — Historical event-set backbone (`bb-0dt`, origin: **third_alternative**)

- **Claim.** Fitted marginals (B) and physics (C) are both wrong as the generator. Resample whole observed **landscape-years** jointly, as a block bootstrap, and map their footprints onto synthetic landscapes. The sources are MTBS perimeters, LCMS loss, IDS polygons with survey extent, CanLaD, HURDAT2 tracks and Storm Events.
- **Mechanism.** History carries spatial, cross-hazard and cross-region correlation for free, and its limits are explicit (record length → UU term).
- **Falsifier.** Any one of:
  - about 41 years of record cannot represent 30–60-year episodes or tails;
  - non-stationarity biases the backbone low;
  - footprints are tied to real terrain;
  - the backbone has no management response.
- **Expected evidence.** Record-length arithmetic; the FSim evaluation literature.
- **Cheapest test.** P§3, P§4; the FSim evaluation search (§3.4).

### H-B6-E — World / Contract / Counterfactual typing (`bb-w4x`, origin: proposed)

- **Claim.** Every carbon and obligation quantity has exactly one of three measurand families:
  - **World**: measurable;
  - **Contract**: deterministic under a named rule edition;
  - **Counterfactual**: paired sealed branches only; `Refused` or flip margin in reality.
- **Mechanism.** "Method = measurand" (R2 §6 item 8), applied to carbon and obligations, removes the path by which a protocol number becomes a climate fact.
- **Falsifier.** Either:
  - a protocol quantity is neither deterministic under its rule nor measurable; or
  - a counterfactual becomes measurable in reality.
- **Expected evidence.** CAR equations and risk rating, VM0045, FRPA s.108.
- **Cheapest test.** Read the CAR FPP v5.0 text (§3.5).

### H-B6-F — Priced obligations (`bb-bxj`, origin: proposed)

- **Claim.** Represent legal rules, voluntary standards and consultation as expected-penalty costs (fine × detection probability) and certification premiums, so that agents trade them off.
- **Mechanism.** One scalar objective is simpler than a constraint system.
- **Falsifier.** Exemptions and reliefs are conditional on compliance, so a violation changes the regime rather than adding a marginal cost.
- **Expected evidence.** Statutes; mining G-PUSH-1 and INV-002.
- **Cheapest test.** 33 U.S.C. 1344(f) and FRPA s.108 text (§3.6).

## 3. Tests, refuter-first

### 3.1 H-B6-A — does renaming suffice?

Each PQ-6 item is mapped to its mining construct (primary lines) and checked for whether renaming covers it.

| PQ-6 item | Mining construct (FACT, line in `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`) | Transfers by renaming? | New mechanism needed |
|---|---|---|---|
| Silent trap network or weather station | Three-valued trigger; "`Indeterminate` escalates like `Triggered`" (:2126) | Yes | — |
| Pest and disease surveys | Absence classes A0–A4 (:1151–1159); G-ABS (:753) | Partly | **Decay.** A mining deposit is static, so an A2 negative never ages. A pest population spreads between flights, so an A2 negative must decay toward A1 (R2 §1.1(g) "an A2 negative decays with time"). |
| Hazard probabilities | PoF only with a reference class; flip margin otherwise (:845, :856 "Flip margin only") | Yes | — |
| Correlated catastrophe | `ScenarioIndex` fields market, inflation, country, geology, execution, climate (:5049–5056); "Portfolio CVaR is computed only on joint draws" (:5059) | Partly | **No disturbance path.** `climate` means water balance and TSF scenarios (:5056). Forestry needs a joint `disturbance` path coupled to the wood-basket market (salvage glut, then shortage; E216) and to contractor capacity. `grep -c -i catastroph` on the plan returns 1. |
| Insurance | BD-354: "economic loss, policy-eligible loss and recovery kept apart" (:8293) | Yes, as evidence | **Capacity.** A capacity and premium path correlated with catastrophe (hardening after events) has no counterpart. |
| Regulation and certification | `RequirementSet` with edition, jurisdiction, `DocApproval` (:3465–3468); `EsCommitment` with firmness and a trigger that is "shown, never hidden" (:3470–3474); G-FREE-1 refuses "safe", "stable", "conformant" (:3624) | Yes | — |
| Reforestation and permanence obligations | `OB-COMMIT` falls due at a frequency (:6000) | Partly | **Re-opening.** A satisfied reforestation obligation can be destroyed by fire, and its legal state then depends on a ministerial determination (FRPA s.108, s.108.2; §3.6). |
| Carbon register | Hallmark: store once, render many; never classifies (R2 §1.14); three closure numbers "never reconciled as one quantity" (:3606–3609) | Partly | **Counterfactual quantities.** Mining's numbers (reserves, closure cost) are about the real world. A baseline is not (R2 §1.14(g), "cannot be measured even in principle"). Needs H-B6-E. |
| Indigenous data | Confidentiality lattice `Public < Internal < Venture(V) < Mnpi(Wall)` (:696, :6905) | No | **Sovereign data.** Data owned and governed by an external nation sits outside an issuer-centred chain (§3.7). |
| Protocol editions | Hallmark renderers per code (`jorc2012`, `ni43101`, `sk1300`; R2 §1.14) | Yes, as pattern | Each carbon protocol edition is a pure renderer with Exact determinism (§6.4). |

**Result (FACT for the mapping, DERIVATION for the count).** 10 items: 4 transfer fully (trigger, PoF form, requirements and certification, protocol renderers), 5 partly, 1 not at all. Six mechanisms are new: decaying absence, a joint disturbance path, catastrophe-correlated insurance capacity, counterfactual typing, disturbance-driven obligation relief, and sovereign data. **H-B6-A is falsified as "renaming alone"** and survives as the substrate. This agrees with the question of record's pre-check that falsifier (a) does not fire ("counterfactual carbon, correlated disturbance").

### 3.2 H-B6-B — are incumbent marginals enough?

**Refutation 1: tails (DERIVATION, P§1–P§2).**

- FS-1 is 100,000 ac = 404.7 km² = 449,651 pixels of 30 m.
- Treat a published annual burn probability p as independent per pixel. Then P(annual burned area ≥ 5% of the ownership) is at most 10^−13,897 at p = 0.005 (Chernoff bound).
- If the same burned area arrives as fires of 5,000 ac, P = 0.0952; with 20,000-ac fires, P = 0.0247. At p = 0.01 and 5,000-ac fires, P = 0.181.
- No amount of calibration closes a gap of thousands of orders of magnitude. The error is structural, which makes it a support/additivity error in mining's sense (G-SUPPORT, R1 §1.6).

**Refutation 2: static and stale (FACT).**

- WRC burn probability comes from FSim at 270 m, upsampled to 30 m, on 2020 landscape conditions. It is "an annual mean, not a sampler of extreme years" (R6:80; E266).
- A search summary [U] reports an evaluation against 2016–2022 fires across 128 regions: the map "was useful … but may have underestimated burned areas where input data did not reflect recent climate change, vegetation change or human ignition patterns" (USGS pubs 70261922 / IJWF WF23196, search result only).
- No published product changes when an agent thins, burns or builds a fuel break. A gym built on it therefore cannot reward risk management, and agents rationally ignore risk.

**Refutation 3: coverage (FACT from R6 and MOR_CASE).**

- HURDAT2 is "track only, with no wind field" (R6:119; E267).
- IDS polygons after 2024 undercount damage. The 2025 California flights covered under a quarter of the usual area, and the Eastern Region stopped flying in 2023 (E270; R6:25). The Eastern Region is the Northeast and Lake States; the Southern Region's status for FS-1 was not checked [U].
- NIDRM is "A model, not observations" (R6:78).
- FSim "is not openly distributed" (R6:262).
- CWFIS status is U (R6:219), so FS-2's BC side has no confirmed burn-probability product.

**What survives.** The products are excellent **marginal targets**. The backbone's simulated mean annual burn fraction per pyrome must sit inside the product's band, so they are CAL and VAL. Protocol calculators survive as pure renderers, because the CAR risk rating is a closed formula (§3.5). **Verdict: DOWNGRADE.**

### 3.3 H-B6-C — can FrankenSim carry the hazard physics now?

| Needed piece | FrankenSim today (FACT) | Consequence |
|---|---|---|
| Wildland fire spread | `fs-thermal` pyrolysis contract: "multi-step wood chemistry and fire-spread closure remain separate capabilities" (`fs-thermal/CONTRACT.md:1979`, read at `3da30373cc`). `grep -l -i -E 'rothermel\|fuel.?bed\|fbfm\|crown fire' crates/*/CONTRACT.md` → no matches | Spread has no owner. A new spread law plus a landscape Component is outside the accepted menu until the Component contract reaches v1. The menu is "compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws" (`AGENTS.md:262–265`; E139, E140). |
| Fuels | `ls data/matdb/seed-v1 \| grep -i -E 'fuel\|bark\|char\|soil\|duff\|litter'` → only `molycop-sag-charge-…`, `stick-hickory-shagbark-…`, `varnish-…` (name matches; none is a fuel, bark or char card); E164 | No fuel-bed, bark-thickness or char-rate cards exist. |
| Member charring | `heated_pyrolysis_slab` uses NIST/MaCFP PMMA inputs; "its optional 20% char sensitivity is explicitly not a wood material fit" (`fs-thermal/CONTRACT.md:1994`); `charring.rs:1–9` is a two-component conservative rezone | A real carrier exists and needs a wood pyrolysis card plus a char-rate oracle. That is permitted card data plus an oracle test. |
| Canopy wind | `FlatSiteLogLaw{scenario_effective_z0_m, displacement_height_m, reference_height_m, reference_speed_mps}` (`fs-atmo/src/lib.rs:77–85`); the contract cites the Wright Flyer program (`fs-atmo/CONTRACT.md:3–5`) | The fields fit an above-canopy log profile (z₀ and d), but validity is a flat launch site. Midflame wind, terrain and gusts at canopy edges are absent. Downstream use is `Estimated`. |
| Conservation ledger | fs-system owns "the energy, measured mass and entropy ledger" (`fs-system/CONTRACT.md:12–16`) | A **pattern** for a carbon-pool conservation guard (G-CARB-5). No fs-system crate is consumed now (FrankenSim is path-only and nightly; E145, E148). |
| Requirement verdicts | `ComplianceVerdict {Compliant, NonCompliant, Indeterminate{flipping_unknowns, …}}`, "never aliases compliance" (`fs-evidence/src/uncertainty.rs:889–930`) | Lift-worthy for **numeric thresholds** (for example, a measured SMZ width against a rule), not for legal compliance. |
| Maturity | 0 of 27 capabilities at L3 or above (E136); correlation predictions "Validated or Estimated, never promoted by code verification alone" (E133) | Physics output is `Estimated` until a fire-regime validation domain exists. |

**The decisive refutation is epistemic, not computational.**

- Fuels are "calibrated, not measured" (R6:79).
- Rothermel and Van Wagner are semi-empirical correlations (R3 §11.2E).
- FSim itself is driven by "historical fire occurrence, weather, terrain, and fuels" through Monte Carlo seasons [U, search summary], so even the incumbent's absolute burn probability is anchored to history, not derived from spread physics.
- Building spread physics buys **relative** treatment effects: does a thinning or prescribed burn lower crown-fire initiation on this draw? It does not buy absolute frequency.
- An agent given a physics hazard it can manipulate is the robotics exploit pattern ("box-linearized friction cone grants 41% more traction", E090).

**Verdict: DOWNGRADE to a contrast lane.** Its outputs are `ResponseModifier` intervals, colour `Estimated`, used only as paired differences on a shared draw.

### 3.4 H-B6-D — is the record long and rich enough to be the generator?

**Refuter evidence, all DERIVATION (P§3, P§4).**

- **Tail quantiles are unbounded above.** From 41 landscape-years, the 90% confidence interval for the 95th-percentile annual loss has no finite upper end (lower end X₍₃₇₎). P(record maximum < q95) = 0.122.
- **Rare events are mostly unseen.** P(a 1%/yr event appears in 41 years) = 0.338. With HURDAT2's 175 years the interval closes (X₍₁₆₁₎ to X₍₁₇₁₎) and P = 0.828, but HURDAT2 is a track record, not a damage record.
- **Diversity per episode is limited.** A 30-year episode bootstrapped from 41 years uses 21.5 distinct historical years on average (52%); a 60-year episode uses 31.7 (77%).
- **The past is biased low under change.** This is the FSim evaluation's finding as reported [U]. A backbone without a trend family is therefore a misspecification the gym must plant.
- **Footprints are terrain-bound.** A fire perimeter shaped by real ridges, transplanted onto a synthetic landscape, is physically inconsistent with that landscape's terrain.

**Supporting evidence.**

- The backbone preserves what no marginal product carries:
  - spatial clustering (P§2);
  - cross-hazard sequences, such as hurricane → stain and insect degrade → salvage glut → later shortage (E216; report lines 186–197);
  - cross-region co-occurrence for FS-3.
- Every input is free and public domain or open-licensed (R6:77, :81, :83, :119, :215; E266, E273; WRC burn probability is CC BY 4.0, E279).

**Amendments that answer the refuters (DESIGN).**

- **(a) Tail extension.** A parametric tail beyond the largest observed year, with a mandatory `UuTerm`:
  - `ReferenceClass{ε}`, where ε comes from a REFCLASS of record length and region;
  - or a `FlipMargin` when no class exists.
- **(b) Non-stationarity family.** A declared set of trend multipliers on frequency and size. In the gym it is a **misspecification class** for H-000, and in reality a flip margin.
- **(c) Footprint placement.** Footprints are placed by matching pyrome or region, cover type and terrain class, never by copying coordinates. A placement outside the matched class is refused (G-RISK-6).
- **(d) Management response.** It enters only via C's `ResponseModifier` intervals.

**Verdict: SURVIVE (amended).**

### 3.5 H-B6-E — are carbon quantities really World, Contract or Counterfactual?

FACT, from the CAR Forest Project Protocol v5.0 text (October 2019; extracted to the scratchpad; the document states "This material may not be reproduced", line 12):

| CAR element (section) | Text (short quotes) | Measurand family |
|---|---|---|
| Permanence (§3.5, §7.1) | Reductions "maintained for a period of time considered to be permanent (i.e., 100 years)" | Contract (a term) |
| Reversal (§7.1) | If QR_y "in a given year are negative, and CRTs were issued … the Reserve will consider this to be a reversal regardless of the cause" | **Derived Contract** quantity from World stocks |
| Buffer (§7.2.2) | Contribution "will depend on the Forest Project's risk rating"; for example, 10 CRTs at a 10% rating → 9 to the operator, 1 to the pool | Contract |
| Risk rating (App. A, Table A.11) | 100% − [(1−FinancialFailure%)(1−IllegalRemoval%)(1−Conversion%)(1−OverHarvesting%)(1−Social%)(1−Wildfire/Disease/Insect%)(1−OtherCatastrophic%)]. Wildfire X% comes from "the Assessment Area Data File", multiplied by Y = 20% / 70% / 100% depending on how far an approved vegetation-management plan is implemented. Other catastrophic events (hurricane, tornado, high wind) are a **3% default** for every project | Contract (closed formula). Illustrative ratings run 15.4–28.6% (P§7) |
| Unavoidable reversal (§7.3.1) | "not due to the Project Operator's negligence, gross negligence or willful intent"; the Reserve retires buffer CRTs | **Category** (a determination), then Contract |
| Avoidable reversal (§7.3.2) | Includes harvesting and development, and "may also be caused by … overestimation of the project's growth and yield model"; the operator surrenders CRTs | Category, then a Contract liability; **couples to B2** |
| Wood-products leakage (Eq. 6.1 note) | The change in long-lived wood-product carbon "is multiplied by 80 percent … for every tonne of reduced harvesting … the market will compensate with an increase in harvesting of 0.2 tonnes on other lands" | Contract (an assumed constant), not a market estimate |
| Baseline (§6.1.2) | The operator "must estimate 100 years of carbon stock changes" in the baseline | **Counterfactual**, rendered as Contract under the rule |

**Refuter 1: is anything here neither deterministic nor measurable?**

- The risk rating's wildfire term X is a lookup in a CAR data file, and the treatment multiplier Y depends on a verifier's confirmation of plan implementation (an attested input). So X·Y is deterministic **given** an attested input.
- The avoidable/unavoidable split depends on "negligence", a determination.
- This does not break the typing: it adds a fourth representation inside Contract, a **Category input from a human act** (mining's `Representation::Category`, "a label, NEVER mapped to a probability", R1 §1.1).
- **Amendment.** Contract quantities may take attested Category inputs. Their evidence class is then capped by the attestation's underlying evidence (NL-3: a signature changes authority, not evidence).

**Refuter 2: does a counterfactual become measurable?**

- Verra VM0045 builds the baseline from matched control plots in a national forest inventory (FIA in the US). This is a "dynamic performance benchmark", with a composite baseline paired to each sample unit [U, search summary of verra.org pages].
- That converts the baseline into a **statistical estimate from measured controls**. It is still not truth: it assumes the controls represent the project's counterfactual, with no spillover or leakage onto them and comparability on unmatched covariates.
- **Amendment.**
  - A matched-control baseline is `Derived` from `Measured` FIA controls, carrying a `KnownUnknown(Structural{set: ControlValidity})` and a `FlipMargin` on the identification assumption.
  - A modelled baseline (CAR) is `Assumed` or `Elicited`, with `CalibrationFlag::NotCalibratable{reason: CounterfactualNeverObserved}`.
  - Neither is ever `Measured` or `ModelledCalibrated` (G-CARB-1).
  - Both stay strictly stronger than "additionality", which needs a counterfactual about the **decision**: would the owner have managed this way without carbon finance? No data identifies that outside a sealed world.

**Refuter 3: do sealed branches give anything the protocol does not?**

- In a sealed world the harness knows the no-project branch on the same ScenarioIndex draw. It can therefore compute:
  - the **integrity gap** = credits issued − paired-branch additional tonnes;
  - **true leakage** through B4's wood-basket market, against the protocol's 0.2 assumption.
- That is new information. The gym can show that an agent's carbon strategy earns money from over-crediting rather than from additional storage, which no real-world audit can show.
- Cost (DERIVATION, P§11): to resolve the gap to SE ≤ 10% of |gap| when |gap| = 0.2 sd, the gym needs 5,000 independent pairs, 500 at a CRN correlation of 0.9, and 51 at 0.99. CRN is what makes it affordable.

**Verdict: SURVIVE (amended).**

### 3.6 H-B6-F — can obligations be priced?

**FACT, 33 U.S.C. 1344(f), Cornell LII text.**

- (f)(1)(A) exempts discharges "from normal farming, silviculture, and ranching activities such as plowing, seeding, cultivating, minor drainage, harvesting for the production of food, fiber, and forest products".
- (f)(1)(E) exempts forest roads only "where such roads are constructed and maintained, in accordance with best management practices".
- (f)(2) recaptures any discharge "incidental to any activity having as its purpose bringing an area of the navigable waters into a use to which it was not previously subject, where the flow or circulation of navigable waters may be impaired", which "shall be required to have a permit under this section."

So the exemption is **conditional**. A road built outside BMPs loses the exemption, and the activity becomes a permit-requiring discharge.

**FACT, BC FRPA (BC Laws).**

- s.29 obliges a holder who harvests under a forest operations plan or forest stewardship plan to "establish a free growing stand on the net area to be reforested".
- s.108(1)–(2): after "an event causing damage", the minister "must grant" relief or funding only if the obligation cannot be met "without significant extra expense" and the person "did not cause or contribute to the cause of the damage" or "exercised due diligence".
- s.108.2 allows designation of "an area of catastrophic damage" for "(a) wildfire, or (b) a prescribed natural event", with relief subject to conditions including payment.
- s.108(8) bars s.108 relief for a free growing stand in a catastrophic-damage area when it is sought for the event that caused the damage.

**Consequence.**

- A priced violation (a careless burn, a non-BMP road) does more than add a fine. It **forfeits the regime** (exemption, relief) under which other costs were zero.
- Pricing it as fine × detection probability teaches agents to break the law where enforcement is thin. The BMP implementation surveys show it is not perfect: Georgia 96.76% of 271 sites in 2025, East Texas 88.2% of 142 sites in 2023–2025 (R6:206).
- Mining's G-PUSH-1 refuses to price safety constraints (FACT, plan :2523).

**Verdict: KILL**, converted into G-OBL-3 (§6.5). Voluntary standards are treated differently: certification is a hard constraint *once the owner adopts it*, and adoption is a priced decision (market access, premium) on a DecisionCard.

### 3.7 Topic-by-topic coverage

| Topic | What the evidence supports (FACT / [U]) | Representation consequence |
|---|---|---|
| Fire | WRC burn probability at 270 m on 2020 fuels, CC BY 4.0 (R6:80; E266). MTBS from 1984, ≥1,000 ac West / ≥500 ac East, quarterly releases, small fires missing (R6:81). LANDFIRE LF 2025 CONUS final update released 2026-10-27; fuels "calibrated, not measured" (E287; R6:79). RAVG covers National Forest System land only (R6:82). FlamMap is free; FSim is research-only (R6:262). | Backbone from MTBS/LCMS; burn-probability marginals for CAL and VAL; physics lane for treatment contrasts; post-fire mortality from severity is `ModelledUncalibrated` until scored against FIA remeasurement. |
| Member charring and salvage degrade | fs-thermal has a pyrolysis and charring slab, explicitly not a wood fit (`fs-thermal/CONTRACT.md:1994`); there is no char-rate card (E162). | Upstream ask: a wood pyrolysis card plus a char-depth oracle. Until then, char deduction on salvage logs is `Assumed`. |
| Insects and disease | IDS needs the survey-extent layer, and "no polygon does not mean no damage" (R6:77); the 2025 collapse (E270). NIDRM is a model (R6:78). CanLaD v1.1 cuts false positives in the defoliation classes (R6:215). FIA damage and mortality-agent fields as a probability sample [U]. | Absence classes A0–A4 with decay (§6.2). NIDRM is a prior, never an observation. FIA remeasurement is the slow resolution source. |
| Wind, hurricane, ice | HURDAT2 Atlantic tracks 1851–2025, no wind field; Storm Events damage figures are "rough estimates" (R6:119). CAR prices "other catastrophic events" at a flat 3% (FACT, Table A.10). | Parametric swaths from tracks are a model (`ModelledUncalibrated`). Ice has the weakest support and is `Assumed`. The contract rate is never read as a hazard estimate. |
| Drought | PRISM 800 m free since March 2025; Daymet covers Canada at 1 km; gridMET status U (R6:120–122). | Drought is a modifier of growth and mortality hazards, not an event. Drought-versus-insect attribution is non-identifiable without separating measurements (a mining FMINE-REF-104 analogue). |
| Correlated losses | P§2 (clustering), P§8: with 5 regions at ρ = 0.3, n_eff = 2.27 of 5. | Joint draws only; portfolio quantiles are non-additive; a `disturbance` path in ScenarioIndex. |
| Insurance | "Timber insurance exists but exclusions, limits and deductibles frequently make retention of material risk unavoidable" (REPORT, line 199); many owners self-insure [U, R4 §7.16]; no free premium data found. | Terms registry; economic loss, policy-eligible loss and recovery kept apart (mining BD-354); the capacity path is `Assumed` with a flip margin. |
| Carbon | §3.5. CARB issuance table updated twice monthly (R6:187); CAR/ACR documents copyrighted (E282). | World / Contract / Counterfactual typing; pure renderers per protocol edition; no document redistribution. |
| State forest practices, BMPs, SMZs | Oregon FPA and NC SMZ rules (REPORT, lines 488–490); WA FPA applications and FERNS notifications are intentions, not harvests (R6:136, :138). | `RequirementSet::StateFpa{state, edition}`; approved plans are `Assertion`s of intent, never harvests. |
| ESA | ECOS critical habitat; "Ranges are not occupancy. Rules change." (R6:201) | Occupancy is a typed absence problem; a listing change is a regime path; take is never computed. |
| CWA §404(f) | §3.6. | `ExemptionClaim` with conditions (BMP roads; not recaptured), each with an evidence state; applicability is a legal determination. |
| BC FRPA, RESULTS | §3.6; RESULTS is licensee-reported since about 1987 (R6:229). | `OB-REFOREST` with deadline; disturbance → `relief_pending`, not satisfied and not violated. |
| Certification | FSC search tool in beta; FSC and SFI bar bulk commercial reuse (R6:190–191; E282); PEFC endorsement of Canadian schemes [U]. | `RequirementSet::Certification{scheme, standard_edition}`; certificate status is an attributed `Assertion`; conformance is a `CertificationAct` by the certification body. |
| Indigenous rights and consultation | OCAP = Ownership, Control, Access, Possession; the principles are collectively owned by First Nations; FNIGC holds the trademark and stewardship [U, search summary]. First Nations data are often missing from public series, and attributing synthetic data to real Nations is a hazard (E284). The duty to consult rests with the Crown [U]. | A `Sovereign` confidentiality class outside the issuer chain; synthetic Nations only; consultation as a process requirement whose adequacy is never computed. |

## 4. Self-attack on the favoured design (D + E, with A as substrate and B and C as subordinate lanes)

1. **"The backbone is just B with extra steps."** If the burn-probability marginals already calibrate it, why not fit a parametric clustered generator (Poisson ignitions × size distribution × spatial kernel) and skip the bootstrap?
   - Answer: a fitted generator must choose a dependence structure across hazards and regions, and that choice is exactly what the record shows and a model would assume.
   - But if the regional record has fewer than about 10 damaging landscape-years, the bootstrap carries almost no dependence information and the fitted generator is no worse. KILL-B6-BACKBONE encodes this.
   - **I would abandon D for the fitted generator** if the FS-1 and FS-2 regional records each contain fewer than 10 landscape-years with damage ≥ 1% of area (OPEN-B6-3, an MTBS/LCMS count not yet run).
2. **"Counterfactual branches make the gym look more honest than reality, and agents learn to game the integrity gap."**
   - The integrity gap is reported and never rewarded. Rewarding it would make agents optimize a quantity that cannot exist in reality.
   - The risk is that owners read a small sealed-world gap as evidence that their real project is additional. G-CARB-1 blocks the transfer: a sealed-world counterfactual carries `support = SealedWorld{family}`, and G-SUPPORT refuses it on a real subject.
3. **"Refusals will make every carbon DecisionCard unusable."**
   - If the FS-1 carbon option can only render with `Refused` leaves on its decision path, the design has failed the owner's "decide every year" requirement.
   - The card decides on World and Contract quantities (credits under the rule, buffer, cash, forgone timber, reversal exposure), which are all determinate. Only "is this good for the climate" is refused. BET-B6-2 tests this.
4. **"Typed absence with decay needs half-lives nobody knows."**
   - True: decay rates per agent are `Assumed` (OPEN-B6-4). The fail-closed default (an A2 negative becomes A1 after one season) is conservative and costs survey value, not honesty.
5. **"Hard legal constraints make FS-2 infeasible in many draws"** (SMZs plus steep ground plus owl habitat).
   - Infeasibility is information. The gym keeps infeasible scenarios and counts them (robotics ADR-ARENA-09, E087). A plan that is infeasible under law is refused, and the refusal names the binding requirement.
6. **Abandonment observation for the whole design.**
   - H-000's falsifier, specialized: an agent that wins in backbone worlds loses to status quo once one misspecification class is added (heavier fire-size tail, trend family, or cross-region correlation). If that happens in a majority of planted cases, the backbone is too thin to train on.
   - The response is to add the classes to the training family, not to abandon the typing. If it keeps happening after they are added, sealed-world risk scores are not informative at these record lengths, and the plan must say so.

## 5. Verdicts and bead updates

| H | Bead | Verdict | State | Confidence | Role |
|---|---|---|---|---|---|
| H-B6-A | `bb-ckz` | DOWNGRADE | downgraded | high | Substrate: triggers, PoF form, absence classes, RequirementSet, EsCommitment, G-FREE-1, three-numbers rule, joint-draw CVaR, BD-354. |
| H-B6-B | `bb-o8x` | DOWNGRADE | downgraded | high | Marginal CAL/VAL targets; protocol calculators become renderers. |
| H-B6-C | `bb-unn` | DOWNGRADE | downgraded | medium | Contrast lane (`ResponseModifier`), `Estimated`; upstream char card; spread downstream. |
| H-B6-D | `bb-0dt` | SURVIVE (amended) | survived | medium | Event-set backbone, tail UU, trend family, matched placement. |
| H-B6-E | `bb-w4x` | SURVIVE (amended) | survived | medium-high | World / Contract / Counterfactual typing; Category inputs; matched-control baselines; `relief_pending`. |
| H-B6-F | `bb-bxj` | KILL | killed | high | Ban: G-OBL-3. |

Bead descriptions were updated with `br update <id> --description=...` (record in §8).

## 6. Recommended design

### 6.1 The measurand rule (DESIGN; normative)

Every risk, carbon or obligation number carries `measurand_family ∈ {World, Contract, Counterfactual}` inside its `QuantityKind`.

- **World.** Physical stocks and flows, losses, areas, counts. Evidence class up to `Measured`; calibratable through registered forecasts (INV-008, E027).
- **Contract.** A deterministic function `f_rule@edition(World inputs, attested Category inputs)`. `Representation::Projected{policy: RuleEditionId, of}`. Determinism class `Exact` (E039). Evidence class = the weakest input's (NL-2). Never calibrated, because it has no error against itself: the rule *is* the measurand.
- **Counterfactual.** A quantity about a world or decision that did not occur.
  - Sealed world: `Derived` from a paired branch, with `support = SealedWorld{family, draw}`.
  - Reality: `Refused(CounterfactualNotObservable)`, or `Assumed`/`Elicited` with `UuTerm::FlipMargin` and `CalibrationFlag::NotCalibratable`.
- **Rule.** A Counterfactual never enters a `Measured`, `ModelledCalibrated` or disclosure-grade claim (G-CARB-1, G-DISC).

### 6.2 Crates and modules (DESIGN; the prefix is B1's decision, `ffor-` is a placeholder)

Layers follow mining's `T → U → V → E → K → S1 → S0` (E036).

| Crate | Layer | Owns | Depends on |
|---|---|---|---|
| `ffor-hazard-types` | S0 | `HazardKind`, `DisturbanceEvent`, `EventSetId`, `ResponseModifier`, `EffortRecord`, `AbsenceClass` | claim, units, CRS crates (B1) |
| `ffor-eventset` | E (seeded RANDOM only) | Backbone builder (landscape-year blocks), tail extension, trend family, matched placement, `DisturbancePath` per ScenarioIndex draw | hazard-types, lifted fs-rand |
| `ffor-damage` | K | Event → stand transfer: fire severity → mortality (bark thickness, crown scorch), wind → stem breakage or uprooting (green MOR, anchorage), insect → mortality, salvage degrade (stain, checking, char depth) over time | hazard-types, B2 state |
| `ffor-firelane` | K | Rothermel, Van Wagner and minimum-travel-time contrasts on LANDFIRE fuels with a log-law canopy wind (z₀, d); output **only** `ResponseModifier` intervals | hazard-types; fs-atmo pattern |
| `ffor-survey` | V | IDS, FIA damage, trap and imagery ingest into `EffortRecord`; absence classification with decay | hazard-types |
| `ffor-carbon` | K (renderers), S0 (types) | Pools and conservation (G-CARB-5); protocol renderers per edition; reversal ledger; buffer accounting; integrity-gap harness hook | claim, B4 market (true leakage) |
| `ffor-obligations` | S0 (registry), K (evaluation) | `RequirementSet`, `EsCommitment`, `ExemptionClaim`, `Obligation` automaton (`OB-REFOREST`, `OB-PERM`, `OB-SMZ`, `OB-MONITOR`, `OB-CONSULT`) | claim, hazard-types (re-open triggers) |
| `ffor-insure` | K | Terms registry; loss → policy-eligible loss → recovery; retention policies; `CapacityPath` | hazard-types, ScenarioIndex |

**Core types (DESIGN; Rust sketch).**

```rust
pub enum HazardKind { Fire, Wind(WindKind /* Hurricane | Convective | Derecho */), Ice, Insect(AgentId),
                      Disease(AgentId), Drought, Flood }
pub struct DisturbanceEvent { id: EventId, kind: HazardKind, footprint: FootprintRef /* polygon or mask */,
    intensity: IntensityField /* severity class, wind swath, defoliation */, valid: TimeInterval,
    source: EventSource /* Backbone{year, product, locator} | Tail{refclass} | Trend{family} */,
    placement: PlacementMatch /* pyrome, cover, terrain class */ }
pub struct ResponseModifier { treatment: TreatmentKind, hazard: HazardKind, form: Relative,
    effect: Interval /* multiplicative on event intensity or footprint share, lo..hi */,
    evidence: EvidenceClass /* <= Estimated for physics lanes */, oracle: Option<OracleRef> }
pub enum AbsenceClass { A0NotLooked, A1Insensitive, A2Sensitive { q: Prob, observed: Instant,
    decay: DecayLaw /* per agent; OPEN-B6-4 */ }, A3SubThreshold, A4UnrecordedEffort /* Manski */ }
pub enum MeasurandFamily { World, Contract { rule: RuleEditionId }, Counterfactual { branch: BranchSpec } }
pub enum ObligationState { Open, Satisfied { evidence: ClaimId }, Stale { since: Instant },
    ReliefPending { event: EventId, regime: ReliefRegime /* FRPA s108 | s108_2 | protocol */ },
    Relieved { act: HumanActId }, Breached { act: HumanActId }, NotApplicable { attested: HumanActId } }
```

**ScenarioIndex extension (DESIGN; adds to mining's struct at plan :5049).**

```rust
pub struct ScenarioIndex { market: PricePathId /* wood baskets, carbon, rates */, inflation: CostPathId,
    disturbance: DisturbancePathId /* joint across hazards and regions; backbone block ids */,
    regulatory: RegimePathId /* per jurisdiction: rule editions, listings */, insurance: CapacityPathId,
    growth: RealizationSetId /* B2 */, execution: ExecDrawId }
```

**Transmission kernels (DESIGN).** These couple `disturbance` → `market` (salvage glut, then supply deficit; E216), `disturbance` → contractor capacity (B4), and `disturbance` → `insurance` (hardening). Each kernel is a registered, versioned `Assumed` claim with a flip margin until scored.

### 6.3 Domain representation and what is Indeterminate by design

| Domain | World (measurable) | Contract (rule-deterministic) | Counterfactual or Indeterminate **by design** | Default UU form | Fast-resolving forecasts (calibration fuel) | Who signs |
|---|---|---|---|---|---|---|
| Fire | Burned perimeter and severity after the fact (MTBS/RAVG lag); post-fire mortality at remeasurement | Burn bans, permit terms, CAR wildfire X·Y | Absolute P(stand burns) under a novel treatment and climate; a beyond-record season | ReferenceClass (record) → FlipMargin beyond the tail | Annual burned fraction per pyrome; post-fire mortality at year 1–3 | Forester attests salvage cruise |
| Insects and disease | Damage on sensitive surveys (A2/A3); FIA mortality by agent [U] | Quarantine rules [U] | Presence in A0/A1 cells (`not_observable`) | CatchAll over agents | Trap-based outbreak forecasts [U]; next-season survey | Entomologist or forester |
| Wind, hurricane, ice | Post-event damage cruise | CAR flat 3% "other catastrophic" | Return period of a beyond-record storm at a site | ReferenceClass (HURDAT2 175 yr) for tracks; FlipMargin for damage | Damage fraction per event against swath forecast | Forester attests |
| Drought | Climate drivers (PRISM, Daymet) | — | Attribution of mortality to drought versus insects (non-identifiable) | FlipMargin | Growth anomaly at remeasurement | — |
| Correlated losses | Realized portfolio loss | — | Portfolio tail beyond the record | ReferenceClass + FlipMargin | Annual realized loss vs registered quantile | CFO / risk |
| Insurance | Recovered amounts | Policy-eligible loss under terms | Next-year capacity and premium | FlipMargin (no free data) | Renewal terms | Risk manager |
| Carbon stocks | Pools by plot + allometry (`ModelledCalibrated` at best) | Credits QR_y, buffer, 0.80 HWP factor, reversal per §7.1 | Additionality, true leakage, true baseline (reality) | FlipMargin; NotCalibratable | Remeasured stocks; verification outcomes | Verification body (`VerificationAct`) |
| Reversal class | Stock decline | Buffer retirement or operator surrender | Avoidable vs unavoidable in reality (a determination) | — (Category) | — | Registry determination |
| Regulation | Measured SMZ width, road features | Rule-edition requirements (SMZ width, green-up, AAC) | "Compliant"; P(rule change or listing) | FlipMargin | Inspection outcomes | Regulator |
| Reforestation | Stocking and free-growing survey | Deadline under s.29 / state rule | Relief outcome after damage (s.108) | — (pending determination) | Survival at year 1/3/5 | Licensee forester; ministry |
| Certification | Evidence items per clause | Standard edition clauses | Conformance | — | Audit findings | Certification body |
| Indigenous rights | — (sovereign data held by the Nation) | Agreement terms (if shared) | Consultation adequacy; existence or scope of rights or title | — | — | The Crown; courts; the Nation |

### 6.4 Protocol renderers (DESIGN)

- `render::car_fpp_v5_0` is the first, because the text is verified (§3.5). Each further edition is a separate renderer: `acr_ifm_<ed>`, `carb_usfp_2015` [U], `verra_vm0045_v1_2` [U], `bc_fcop_<ed>` [U].
- Each renderer is a pure function `(World claims, attested Category inputs, edition) → Contract claims`. Determinism is Exact.
- The registry row holds edition, issuing body, locator and a hash of the obtained document. The document itself is never committed (CAR: "may not be reproduced"; E282).
- Known-answer tests use the protocol's own formulas, such as the Table A.11 product and the 0.80 HWP factor (GATE-B6-CARB-01).

### 6.5 Guards and refusals (DESIGN; codes are provisional and allocated by B7 and the plan author)

| Guard | Fires when | Action / refusal |
|---|---|---|
| G-RISK-1 | A system-authored label would state or imply "fire-safe", "low risk" or "resilient" | Refuse; render the hazard claim with its knowledge state (G-FREE-1 analogue) |
| G-RISK-2 | A portfolio quantile or CVaR is formed by summing or averaging per-stand marginals | `FFOR-REF-110 TailFromMarginals` (exit 3); quantiles are `NonAdditive` |
| G-RISK-3 | A negative pest or disease update is made outside the survey extent or season, or below q_min | No update; A0/A1 → `not_observable`; A2 decays per `DecayLaw` |
| G-RISK-4 | A hazard product's landscape vintage predates a disturbance or treatment on the same footprint | `stale`; `FFOR-REF-212 StaleHazardLandscape` |
| G-RISK-5 | A treatment effect enters as an absolute probability change, or a physics lane emits a non-contrast output | `FFOR-REF-213 ContrastOnly` |
| G-RISK-6 | A backbone footprint is placed outside its matched pyrome, cover and terrain class | Refuse placement |
| G-RISK-7 | A decision-facing loss claim beyond the record maximum has no `UuTerm` | G-UU; `FFOR-REF-204` |
| G-CARB-1 | A Counterfactual claim with real-world support gains `Measured`, `ModelledCalibrated` or disclosure grade, or a SealedWorld claim is attached to a real subject | `FFOR-REF-210 CounterfactualNotObservable` |
| G-CARB-2 | Contract quantities from different rule editions are combined, or an edition is unregistered | `FFOR-REF-112 RuleEditionMix` |
| G-CARB-3 | Carbon value + full timber value + development value are summed on the same acre-years | `FFOR-REF-111 RightsBundleConflict`; use the "highest NPV among compatible right bundles" (REPORT line 201) |
| G-CARB-4 | Buffer contribution, stochastic reversal estimate and accounting provision are reconciled into one number | Refuse; render side by side (mining :3606–3609) |
| G-CARB-5 | A carbon-pool commit does not conserve carbon across pools and transfers within tolerance | Commit refused (exit 3), as G-CONS |
| G-OBL-1 | A rendering states "compliant", "certified", "conformant", "verified", "additional" or "consulted" | Refuse; render the evidence state; source wording only as an attributed `Assertion` |
| G-OBL-2 | A disturbance footprint intersects a `Satisfied` obligation | State → `ReliefPending` or `Stale` until a human act |
| G-OBL-3 | A plan violates a legal requirement, or an optimizer prices one | `FFOR-REF-311 LegalConstraintPriced` (exit 7); no card |
| G-SOV-1 | Data with `Sovereign{nation}` confidentiality is joined, rendered or used to train without an agreement token issued by that Nation | `FFOR-REF-310 SovereignDataWithoutAgreement` (exit 7) |
| G-SOV-2 | A synthetic tenure, harvest or consultation record names a real Nation | Refuse; synthetic analogues only (E284) |

**Confidentiality extension (DESIGN).** The lattice becomes a product: issuer chain `{Public < Internal < Venture < Mnpi}` × `Sovereign{nation, agreement}`. A sovereign tag never declassifies. "Possession" is honoured by allowing reference-only ingestion (hash plus locator, no copy into the CAS) when the agreement requires it.

**Envelope flags (DESIGN; hand-off to B7).** Hard-wired false:

- `execution_authorized`
- `regulatory_compliance_claim` (kept from mining, E014)
- `certification_conformance_claim`
- `carbon_verification_claim`
- `consultation_adequacy_claim`
- `inventory_disclosure_claim` (R2 §6 item 5)

### 6.6 Gym hooks (DESIGN; hand-off to B3)

- **Scoring.** Requirements and reports use joint-draw CVaR₀.₉₀ and the probability of breaching a declared loss threshold over the sealed tail family, not the mean episode return. Rewards may still be means, but promotion is decided by requirements (ADR-ARENA-01, E087).
- **Misspecification classes for H-000.**
  - `HeavierFireSizeTail`
  - `TrendFamily{k}`
  - `CrossRegionCorrelation{ρ}`
  - `SalvageMarketShock`
  - `SurveyCollapse` (absence ratio jump)
  - `ProtocolEditionChange`
- **Exploitation detectors** (robotics §23.16 pattern, E090).
  - `tail-sensitive`: the result flips when the tail family widens.
  - `modifier-sensitive`: the win depends on the edge of a `ResponseModifier` interval.
  - `integrity-gap-sourced`: carbon revenue exceeds paired-branch additionality by more than a declared share. This is reported, never penalized.
  - `absence-exploit`: a policy harvests or skips treatment preferentially in A0 cells.
- **Counterfactual branch API.** `branch(world, at, intervention) → BranchId` on the same ScenarioIndex draw (frankenlife precedent, E099). Only the scoring harness opens both branches (sealed-truth pattern, E043–E044).
- **Reversal classification in sealed worlds.** The harness knows the true cause and classifies avoidable or unavoidable mechanically. In reality the class is a registry act (OPEN-B6-8).

### 6.7 Upstream and sibling asks (DESIGN)

- **FrankenSim matdb, card data plus oracle (permitted, E139).** Each item is an ask to B1 and the FrankenSim owner.
  - Bark thickness ratio by species, for fire mortality.
  - Green MOR, for windthrow breakage; it is absent for every pack (E158).
  - A wood pyrolysis and char-rate card with a char-depth oracle on `fs-thermal` `heated_pyrolysis_slab`.
  - Fuel particle physical constants: heat content, particle density, surface-area-to-volume ratio.
- **Downstream registry data.** FBFM40 fuel models are calibrated categorical sets and stay downstream with LANDFIRE provenance.
- **Not upstream now.** A wildland spread law and Component wait for Component contract v1 (E140; OPEN-B6-6).
- **franken_accounting** (via R4 §7.10, §7.16): `TCO2E` unit, reversal liabilities via `Accrue`, casualty write-offs as `Original` entries. These are B1/FA asks already listed in E082.

### 6.8 Bets

| Bet | Statement | Falsifier | Tested at |
|---|---|---|---|
| BET-B6-1 | A backbone plus tail-UU plus bounded modifiers gives risk scores that survive one-class widening | An agent wins in backbone worlds and loses to status quo after adding one misspecification class in more than 50% of planted cases (n ≥ 20) | Gym alpha (B5 sets the month) |
| BET-B6-2 | World / Contract / Counterfactual typing keeps carbon decisions usable | The FS-1 carbon DecisionCard has a `Refused` leaf on its decision path in more than 50% of 50 plausible input sets | First carbon card |
| BET-B6-3 | Disturbance-driven obligation relief is material | Fewer than 2% of FS-2 reforestation obligations enter `ReliefPending` over 50 sealed years at backbone rates. For scale, 1 − (1 − p)^T is 5.8–18.2% at p = 0.5–1%/yr and T = 12–20 years (P§5) | FS-2 sealed runs |
| BET-B6-4 | Typed absence with decay beats naive polygon reading | An A0-aware mortality model has no better CRPS than a polygon-only model on FIA remeasured mortality in a held-out region | First FIA hindcast |

### 6.9 Gates and kill criteria (arithmetic stated up front)

| Gate | Pass condition | Arithmetic / rationale |
|---|---|---|
| GATE-B6-TAIL-01 | G-RISK-2 refuses 100% of planted marginal-sum tail requests (n ≥ 50) | The independence error is 10^−13,897 vs 0.0952 at p = 0.005 with 5,000-ac fires (P§2); no tolerance is meaningful |
| GATE-B6-BACKBONE-01 | Simulated mean annual disturbed fraction per pyrome lies inside the 90% bootstrap CI of the record mean; tail checks name **lower bounds only** | From 41 years, q95's upper bound is unbounded at 90% (P§3), so a two-sided tail gate would be dishonest |
| GATE-B6-ABS-01 | 0 negative updates outside survey extent; 100% of A0/A1 cells render `not_observable` (n ≥ 200 planted cells) | Exact property test |
| GATE-B6-CARB-01 | The CAR v5.0 renderer reproduces the Table A.11 product and the 0.80 HWP factor exactly on 100% of planted cases | Exact determinism; oracle = protocol text, never candidate output (E042) |
| GATE-B6-CARB-02 | Integrity gap reported with paired SE ≤ 10% of the gap's magnitude | N ≥ 2(1 − ρ)/(0.1·g)², where g = gap/sd: 500 pairs at ρ = 0.9, g = 0.2; 5,000 independent (P§11) |
| GATE-B6-OBL-01 | Planted 50 obligations, 10 disturbed: 10/10 → `ReliefPending`, 0/40 false transitions | Exact automaton test |
| GATE-B6-SOV-01 | 0 sovereign-tagged joins without a token across a fuzzed provenance-DAG suite (10⁵ DAGs, as PO-PLUMB-1) | Property test |
| KILL-B6-PHYS | Drop the physics lane if its relative effects disagree in sign with the elicited or literature interval in more than 4 of 12 benchmark treatment cases (> 1/3) | Fallback: literature-elicited `ResponseModifier`s only |
| KILL-B6-BACKBONE | Replace the bootstrap with a fitted clustered generator if the FS-1 or FS-2 region has fewer than 10 landscape-years with damage ≥ 1% of area | Fallback named in advance (E045) |
| KILL-B6-CFBRANCH | Stop computing branches by default if the gap is within paired SE of 0 in ≥ 90% of planted cases across ≥ 3 protocol × region cells | Keep as an on-demand probe |

### 6.10 OPEN items (each with a fail-closed default)

| OPEN | Question | Fail-closed default |
|---|---|---|
| OPEN-B6-1 | Current CAR edition. v5.0 (2019) is verified; a permanence reform is under way [U] | Renderer pinned to v5.0; unregistered editions refused |
| OPEN-B6-2 | FSim is not openly distributed | Published burn-probability outputs only, as CAL/VAL; no FSim lift or subprocess |
| OPEN-B6-3 | Damaging landscape-year counts for the FS-1 and FS-2 regions (not computed: no data downloaded) | Run KILL-B6-BACKBONE's count before building the bootstrap; until then use the fitted generator with ReferenceClass UU |
| OPEN-B6-4 | Negative-evidence decay per agent | A2 → A1 after one season |
| OPEN-B6-5 | Insurance premium and capacity data (none free) | Insurance appears only as declared `Assumed` scenarios with flip margins |
| OPEN-B6-6 | Upstream placement of a spread law | Downstream `ffor-firelane` until Component v1 and owner consent |
| OPEN-B6-7 | Southern Region aerial survey status 2024–2026 [U] | Treat FS-1 aerial negatives as A1 unless the survey extent is ingested |
| OPEN-B6-8 | Avoidable/unavoidable classification in reality | A registry act only; the system renders the candidate cause with evidence |
| OPEN-B6-9 | Flags and refusal-code allocation | B7 harmonizes; until then no code is published in a verb schema |
| OPEN-B6-10 | Indigenous data access model | No First Nations data ingested; synthetic analogues only |

## 7. Flagship check

**FS-1, Gulf South loblolly, 100,000 ac, 30 years.**

- Dominant correlated risks are hurricane, beetle, ice and fire. P§10 shows why mean scoring fails: at 1%/yr, 74% of 30-year episodes have no major event.
- The backbone draws hurricane tracks from 175 years of HURDAT2, with swaths modelled (`ModelledUncalibrated`). It draws fire and insect landscape-years from about 41 years of LCMS and MTBS, with IDS read under typed absence.
- The disturbance → market kernel delivers the salvage glut, then the shortage, to B4's wood-basket model.
- The carbon option is rendered under CAR v5.0. A hurricane-exposed project still gets the flat 3% "other catastrophic" buffer term, which the system shows as a contract quantity beside the backbone's stochastic reversal estimate (G-CARB-4).
- Regulation follows the BMP manual edition for the chosen state, §404(f)(1)(E) road conditions, and ESA occupancy as a typed absence.

**FS-2, PNW and coastal BC Douglas-fir–hemlock, 40–60-year rotations.**

- Fire and windthrow dominate. Windthrow interacts with SMZ leave-strip edges and with thinning: physics-lane contrasts, `Estimated`.
- The BC variant adds:
  - `OB-REFOREST` from FRPA s.29;
  - post-fire `ReliefPending` under s.108 or s.108.2;
  - AAC as a Contract quantity from a published determination;
  - First Nations consultation as `RequirementSet::CrownConsultation` with adequacy never computed;
  - sovereign data under G-SOV-1.
- Fire marginals for BC are unconfirmed (CWFIS U), so the BC backbone rests on CanLaD and NBAC, pending verification.

**FS-3, a company across regions.**

- Portfolio CVaR comes from joint draws only. Diversification is limited by correlation: 5 regions at ρ = 0.3 give n_eff = 2.27 (P§8).
- Self-insurance is a retention policy on the same draws, with three loss measurands kept apart.
- Carbon strategy is evaluated per project and pool, with buffer, reversal and provision side by side.
- Casualty write-offs and reversal accruals flow to FA (R4 §7.10, §7.16).
- The obligations register is portfolio-wide, with re-open triggers.

**Falsifier (b) re-check for PQ-6** (does each decisive quantity have a published quantitative model and free data?)

| Quantity | Published model | Free data | Status |
|---|---|---|---|
| Annual burn probability | FSim (outputs only), FlamMap | WRC burn probability (CC BY 4.0), MTBS, LANDFIRE | Holds |
| Treatment effect on fire behaviour | Rothermel, Van Wagner [U] | LANDFIRE fuels | Holds (contrast only) |
| Insect and disease mortality | NIDRM (model) | IDS (degraded), FIA [U], CanLaD | Holds with typed absence |
| Hurricane damage | Parametric wind fields [U] | HURDAT2 tracks, Storm Events | Holds weakly (damage functions [U]) |
| Ice and drought mortality | Weak [U] | PRISM, Daymet, Storm Events | **Fires locally** → `Assumed` |
| Carbon stocks | FIA biomass equations [U] | FIADB | Holds |
| Credits, buffer, leakage factor | CAR v5.0 (verified) | CARB issuance table | Holds |
| Additionality (reality) | None possible | None possible | **Fires by design** → Refused / FlipMargin |
| Insurance premiums and capacity | — | None found | **Fires locally** → `Assumed` scenarios |
| Certification premium | — | None found [U] | **Fires locally** → `Assumed` |
| Consultation outcomes; First Nations data | — | Governed by the Nations (OCAP) | **Fires by design** |

The question-level falsifier (b) still does not fire: growth and price data are B2/B4 matters. PQ-6 has five local gaps, each with a declared representation.

## 8. Plan-ready summary

- **Rule (normative).** Every risk, carbon or obligation number is World, Contract or Counterfactual.
  - Contract = `Projected{policy: RuleEditionId}`, Exact determinism, never calibrated.
  - Counterfactual exists only in sealed worlds as paired CRN branches; in reality it is `Refused(CounterfactualNotObservable)` or `Assumed` + FlipMargin + NotCalibratable.
- **Crates (prefix per B1).**
  - `ffor-hazard-types` (S0)
  - `ffor-eventset` (E)
  - `ffor-damage` (K)
  - `ffor-firelane` (K; contrast-only)
  - `ffor-survey` (V)
  - `ffor-carbon` (S0/K)
  - `ffor-obligations` (S0/K)
  - `ffor-insure` (K)
- **Types.**
  - `HazardKind`, `DisturbanceEvent{source: Backbone|Tail|Trend, placement}`
  - `ResponseModifier{form: Relative, effect: Interval, evidence ≤ Estimated}`
  - `AbsenceClass A0–A4` with `A2{q, observed, decay}`
  - `MeasurandFamily`
  - `ObligationState{Open, Satisfied, Stale, ReliefPending, Relieved, Breached, NotApplicable}`
  - `ExemptionClaim{conditions}`
  - `RequirementSet{StateFpa, BmpManual, Cwa404f, EsaHcp, BcFrpa, Certification, CarbonProtocol, Easement, CrownConsultation}`
  - `Confidentiality × Sovereign{nation, agreement}`
- **ScenarioIndex adds** `disturbance`, `regulatory` and `insurance` paths. Transmission kernels disturbance → market, contractors and insurance are `Assumed` until scored.
- **Generator.** Historical landscape-year backbone (MTBS, LCMS, IDS-with-extent, CanLaD, HURDAT2, Storm Events), a tail extension with a mandatory UU term, a trend family, and matched placement. Burn-probability, NIDRM and similar products are CAL/VAL marginals only.
- **Physics.** Rothermel and Van Wagner contrasts on LANDFIRE fuels with a log-law canopy wind, downstream. FrankenSim asks (card + oracle):
  - bark thickness;
  - green MOR;
  - wood pyrolysis and char-rate card on `heated_pyrolysis_slab`;
  - fuel particle constants.
- **Protocol renderers.** `car_fpp_v5_0` first (verified: 100-year permanence, Table A.11 product, flat 3% catastrophic term, 0.80 HWP factor, avoidable includes growth-model overestimation). No protocol text is committed.
- **Guards.**
  - G-RISK-1…7: no "fire-safe"; no tails from marginals; absence only within extent; stale landscape; contrast-only; matched placement; tail UU.
  - G-CARB-1…5: counterfactual ceiling; edition mix; rights-bundle conflict; three numbers never reconciled; carbon conservation.
  - G-OBL-1…3: no "compliant", "certified" or "consulted"; disturbance → `ReliefPending`; legal constraints never priced.
  - G-SOV-1…2: sovereign data needs a Nation-issued token; no real Nations in synthetic worlds.
- **Refusals (provisional; B7 allocates).**
  - FFOR-REF-110 TailFromMarginals
  - 111 RightsBundleConflict
  - 112 RuleEditionMix
  - 204 unbudgeted unknowns
  - 210 CounterfactualNotObservable
  - 212 StaleHazardLandscape
  - 213 ContrastOnly
  - 310 SovereignDataWithoutAgreement
  - 311 LegalConstraintPriced
- **Flags (to B7).** `execution_authorized`, `regulatory_compliance_claim`, `certification_conformance_claim`, `carbon_verification_claim`, `consultation_adequacy_claim`, `inventory_disclosure_claim`. All hard-wired false.
- **Gym (to B3).**
  - Promotion on joint-draw CVaR and threshold breach over a sealed tail family.
  - Misspecification classes: heavier tail, trend, cross-region ρ, salvage shock, survey collapse, edition change.
  - Detectors: tail-sensitive, modifier-sensitive, integrity-gap-sourced (reported, not penalized), absence-exploit.
  - `branch()` on the same draw, opened only by the harness.
- **Gates.**
  - GATE-B6-TAIL-01 (100% refusals; independence error 10^−13,897 vs 0.095)
  - GATE-B6-BACKBONE-01 (mean in CI; tails lower-bound only, since q95 is unbounded from 41 years)
  - GATE-B6-ABS-01
  - GATE-B6-CARB-01 (exact)
  - GATE-B6-CARB-02 (N ≥ 2(1 − ρ)/(0.1·g)²)
  - GATE-B6-OBL-01 (10/10, 0/40)
  - GATE-B6-SOV-01 (10⁵ DAGs)
- **Kills.**
  - KILL-B6-PHYS (> 4 of 12 sign disagreements → elicited modifiers only)
  - KILL-B6-BACKBONE (< 10 damaging landscape-years → fitted clustered generator)
  - KILL-B6-CFBRANCH (gap ≈ 0 in ≥ 90% of cells → on-demand only)
- **Bets.**
  - BET-B6-1: one-class widening survival
  - BET-B6-2: carbon card usable (≤ 50% refused paths)
  - BET-B6-3: ≥ 2% of FS-2 obligations enter relief
  - BET-B6-4: A0-aware model beats polygons on CRPS
- **Indeterminate by design.**
  - real-world additionality, leakage and baseline;
  - beyond-record catastrophe probability;
  - pest presence in A0/A1;
  - drought/insect attribution;
  - P(rule change or listing);
  - compliance, conformance, consultation adequacy, Aboriginal rights or title;
  - real-world reversal class;
  - insurance pricing.
- **OPEN.** B6-1 CAR edition (pin v5.0); B6-2 FSim (outputs only); B6-3 landscape-year counts (fitted generator until counted); B6-4 decay (one season); B6-5 insurance (scenarios only); B6-6 spread placement (downstream); B6-7 Southern Region surveys (A1); B6-8 reversal class (registry act); B6-9 codes (B7); B6-10 Indigenous data (none ingested).
- **Beads.** `bb-ckz` (A, downgraded), `bb-o8x` (B, downgraded), `bb-unn` (C, downgraded), `bb-0dt` (D, survived), `bb-w4x` (E, survived), `bb-bxj` (F, killed).
- **Probe.** `deliverables/scripts/b6_risk_probe.py`. Every rate in it is illustrative; it shows shapes, not estimates.
