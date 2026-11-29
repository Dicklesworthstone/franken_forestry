## Appendix C. Audited design findings (modes-of-reasoning run)

Each row states a finding in its corrected, scoped form and the plan sections it binds. Statuses mean:
- **VERIFIED:** holds as scoped.
- **PARTIAL** (`PARTIALLY_SUPPORTED` in the ledger): holds only in the narrowed form shown here.
- **HYPOTHESIS:** unresolved. No design choice may rest on it.
- **REJECTED:** false.

A "question" row records an open question whose framing holds, not an answer. A design rule after the finding is the
consequence the auditor recorded (`decision_impact`), not part of the graded statement. Full statements, scope,
evidence and reversal conditions are in `MOR_CLAIMS.jsonl` under the same C### id.

### C.1 Findings that bind the plan

| C### | status | corrected finding (one line) | plan section(s) it binds |
|---|---|---|---|
| C001 | PARTIAL | FrankenSim is unpublished, path-only and pinned to nightly-2026-07-06 (fs-qty uses generic_const_exprs), so exact-pin crates.io Consume is unavailable; only path/git-rev, Lift, Subprocess or Oracle remain | §30, §32 |
| C002 | VERIFIED | Mining is Lift-only. Robotics declares consume-path with bedrock-direct bypasses, and every one of its INT-FSIM gates reads "not run". There is no settled FrankenSim posture to inherit | §30, §32 |
| C003 | PARTIAL | Siblings link asupersync 0.5.0 (FA), 0.6.2 (mining, frankenlife) and 0.7.0 (robotics), and asupersync itself is 0.7.0, pre-1.0; FrankenForestry's pin decides which siblings can link in-process | §30, §34 |
| C004 | PARTIAL | fsqlite 0.5.1 requires asupersync ^0.6.2, so next to 0.7.0 it resolves a second id that no [patch] can merge. Collapsing needs an unreleased fsqlite at or after 2fd94f0f7 (C090) or a subprocess boundary | §13, §30, §31 |
| C005 | VERIFIED | No CRS, raster or vector I/O exists in the suite; mining's fmine-crs and its LAS 1.4 reader (which refuses LAZ) are unpublished; no GeoTIFF, shapefile, GeoPackage or GeoJSON reader exists | §9, §13, §30 |
| C006 | PARTIAL | Every first spatial adapter needs a new or lifted decoder, or an Oracle pre-conversion. GeoTIFF (TreeMap; LANDFIRE unconfirmed) and WKT/GML (SSURGO) readers would cover the South; FIADB needs none | §13, §33 |
| C007 | VERIFIED | matdb and fs-material cover drying, grading and product properties, not growth, mortality, allometry or disturbance; no pack carries green strength; fs-atmo refuses z0 > 1.0 m (forest canopies) | §18, §21, §32 |
| C008 | VERIFIED | Owner-agreed FrankenSim Rule 1 admits card data and oracle tests for existing laws; new wood laws (kiln schedule, pyrolysis, growth, allometry) need an owner exception | §32 |
| C009 | PARTIAL | FVS is US public domain with third-party carve-outs (NVEL licence unchecked); tagged releases (2027.1.1, FS2026.3) allow pinning by tag | §14, §33 |
| C010 | PARTIAL | FVS can be a pinned subprocess Oracle and a specification, never a linked dependency; an SN port is ~3.94 MB of Fortran plus NVEL; the build and the snt01/snt02 checks are unverified | §14, §30 |
| C011 | PARTIAL (question) | A published loblolly plantation system exists (PMRC TR 1996-1). Open: whether a licence-clean system's fitting domain covers the wedge regime and passes a pre-declared hindcast | §14, §15 |
| C012 | PARTIAL | Free data support tree lists per stand, condition, polygon or imputed plot as the finest truth unit, as well as coarser stand-table and whole-stand states, but not pixel-level individual-tree truth | §9, §14 |
| C013 | VERIFIED | The harvest core is an MDP/POMDP, not a bandit; closed-loop value is world-dependent (0 / ~0.7% / 27% of LEV); the gym accepts closed-loop policies and keeps worlds where adaptivity is worthless | §16, §27 |
| C014 | PARTIAL | Multi-decade quality (LEV, 30-year yield, catastrophe frequency, additionality) is claimable only model-relative or as labelled hindcasts; one-interval FIA rates and short-cadence series resolve prospectively | §1, §7, §10 |
| C015 | PARTIAL | Mining's SealedTruth type seal is no boundary, even in-process, against code run on fmine-gen or anyone with seeds plus generator code; if agents can run code or read seeds, truth needs a process-and-secret seal | §12, §27, §28 |
| C016 | VERIFIED | Zero or land-only terminal value pays horizon liquidation (+29.97%), and a harness continuation value reverses it; the horizon check re-scores a frozen trajectory | §20, §27 |
| C017 | PARTIAL | Own-harvest basket price impact is a mechanism-level hypothesis with no known elasticity; it is a declared parameter family with a zero-impact control and a scale cap | §19, §27 |
| C018 | PARTIAL | Harvest pulsing pays only under fast, volatile mean reversion. Linear own-harvest inverse demand flips its sign at eta × share ≈ 0.015-0.02, and so does a harvest cap of 2× normal | §19, §27 |
| C019 | PARTIAL | Free official stumpage: TTPT (East Texas), LDAF (Louisiana); TMS figures are free to read, not redistributable; no free redistributable delivered-log series or mill-capacity database was found | §19, §33 |
| C020 | VERIFIED | Fixtures carry a per-source licence class and a reference-only (locator plus SHA-256) mode; derived products never re-identify FIA plots; CAR v5.1 may not be reproduced | §12, §33 |
| C021 | VERIFIED | Several sources are degrading or changing (IDS coverage, GHGRP subpart AA proposal, NHD to 3DHP, AIES, LF 2025); a missing record is not_observable, never zero; adapters carry vintage and coverage fields | §7, §21, §33 |
| C022 | PARTIAL | Sibling projects show breadth running ahead of closure; with n = 3 and a common owner and process, this is a risk hypothesis that justifies a precautionary closure gate | §31 |
| C023 | PARTIAL | Owner-agreed sibling rules reveal a preference for delivery over enumerated breadth, not ratified for FrankenForestry; the owner's LoC waiver concerns size budgets only | §1, §31 |
| C024 | VERIFIED | The loss-function order is lead-proposed and unratified, so any choice that trades upside for guard strength depends on ratification | §1 |
| C025 | VERIFIED | The first wedge region is a value-versus-data choice that evidence alone cannot settle: the owner's US emphasis against BC's OGL-BC polygons and auctions | §1, §33 |
| C026 | PARTIAL | Under the current exclusions no land or account effect needs an authority token; data publication, upstream contributions and rate-limited services still need gates; verb and refusal names stay forward-compatible | §11, §28, §29 |
| C027 | VERIFIED | franken_accounting has 13 units (money, share, hour, each) and none physical, no domain packs, and RED status; depletion quantities live in a forestry-side quantity ledger with money-only FA legs | §8, §25, §34 |
| C028 | VERIFIED | The only gym precedent in code is mining's fmine-gen; the robotics and chemistry gym designs are unimplemented text, and adopting them is new work | §27 |
| C029 | PARTIAL | Three resolution lanes: model-relative (mills, procurement), hindcast (silviculture), prospective public-price (stumpage marketing, within power limits) | §10, §17, §18 |
| C030 | PARTIAL | Industry-report figures are Assertion class (at most Assumed after named review, never Elicited), and its prices are not current (C034); figures that match a primary source enter from that source | §1, §7, §33 |
| C031 | VERIFIED (question) | Open: can gym agents read code, seeds, generator files or ledgers? The answer decides the seal design; until then, confirmation runs at a process-and-secret boundary | §27, §28 |
| C032 | VERIFIED | The report's 3.8% IRR reproduces from its own inputs and is appreciation-driven: +2 pp of land appreciation adds 1.45-1.83 pp of IRR | §1, §20 |
| C033 | PARTIAL | FS-1's $60/ac/yr central net cash is a judgment, against an input envelope of $7-134; the verified comparator harvests ~4 t/ac/yr; the denominator is declared, not inferred | §1, §20 |
| C035 | VERIFIED | Deterministic rotation timing is a minor lever, model-relative: an error of ±3 or ±5 years costs $0.65-2.3 or $1.7-5.6/ac/yr | §1, §15, §16 |
| C036 | PARTIAL | Thinning's sign is uncalibrated: positive in 98%, 69% or 39% of cases depending on saw-share response and thinning prices; the thin/no-thin call is itself uncalibrated | §14, §15 |
| C037 | VERIFIED | Price-contingent timing value is set by the simulator's price process: ~0 under a martingale with proportional costs, small with fixed costs, large under fast mean reversion | §19, §27 |
| C038 | VERIFIED | 25-40 years of annual prices cannot identify mean reversion; a naive AR(1) fit invents it; price processes are declared world families, not naive fits | §19, §27, App D |
| C039 | VERIFIED | Carbon from rotation extension flips sign at current IFM prices; the renderer takes its baseline and leakage from the pinned protocol, not the owner's own optimum | §22 |
| C040 | PARTIAL | The FS-1 headroom table is an assumption-labelled prior for choosing which levers to instrument; thinning is uncalibrated, and "overhead largest" awaits a 10-K G&A check | §1, §26 |
| C043 | PARTIAL | Scores use a declared strong baseline and lever-attributed waterfalls, because uplift depends on the baseline by construction (C042); the random-walk control's alpha is harness-computed, not assumed zero | §27 |
| C044 | VERIFIED | For stumpage sellers, cut-and-haul, bucking and destination value mostly belong to the buyer; FS-1 states its stumpage/delivered mix | §1, §17 |
| C046 | PARTIAL | Per FS-1 policy evaluation: tree records 0.3-11 core-h, individual-tree DI ~10^2-10^3, distance-dependent ~10^3-10^4; numpy timings (C045) are upper-side anchors; a Rust benchmark precedes any individual-tree commitment | §14, §27 |
| C047 | VERIFIED | Price-independent levers need ~1-10 CRN paths and price-reactive ones 14-385; certifying "no timing edge" needs 1,060-18,300 paths, which is feasible only on tree records or strata | §27, App D |
| C048 | VERIFIED (design option) | The scored unit is a policy or plan artifact that the harness runs across worlds × paths; LLM-in-the-loop lanes are small-n (~10-50 paths) and separately powered | §27, §29 |
| C049 | VERIFIED | The wood basket runs at strata or record level; disturbance is event-driven or on a coarse grid, never a daily 30 m grid | §19, §21 |
| C050 | VERIFIED (question) | Open for the tree-record tier: is compute or the number of calibratable world families the binding constraint? Count the families before investing in kernel speed | §14, §27 |
| C054 | PARTIAL | Georgia's published state FIA estimates average ~5 effective panels (C053); state totals are monitors, not skill gates | §10 |
| C056 | VERIFIED | Every lane resolves against a hashed first-publication snapshot, with revisions recorded as events (FIA rows are re-modified, C055; TTPT and LDAF revise); hindcasts use archived vintages | §10, §12, §33 |
| C057 | PARTIAL (design option) | FIA plot lane under the strict rule: ~960 forested Georgia plots per INVYR (C067), 374-1,660 resolving by R+24; the design effect is unmeasured, so gates pool states and estimate rho first | §10, §14 |
| C059 | VERIFIED | By month 24 Southern stumpage reaches n_eff ~12-55 (TTPT) and ~7-35 (LDAF), cadence per C058; this supports monitors and an alarm, not certification of modest skill | §10, §19 |
| C060 | VERIFIED | Annual disturbance products (MTBS 21-33 months, NBAC 4-6 months) give one outcome per region-year and serve as calibration monitors | §10, §21 |
| C061 | VERIFIED | Catastrophe frequency cannot be resolved in program time (~9 expected events needed); tails stay ModelledUncalibrated or Transferred with a UU term | §7, §10, §21 |
| C062 | PARTIAL (design option) | Public auctions (BCTS, WA DNR) give ~290 verified resolutions/yr, supporting gates at delta ~0.15-0.2 by month 24 if sales are independent; nothing about Southern private stumpage | §10, §19, §33 |
| C063 | VERIFIED | Mill-event and annual severance lanes cannot certify skill within 24 months; they are monitors with registered definitions | §10, §18 |
| C064 | VERIFIED | LEV (rotation value) and carbon additionality are counterfactual and never resolvable from observation | §7, §20, §22 |
| C065 | VERIFIED | Real-world skill claims are scoped to (estimand, lane, baseline, window); long-horizon claims are model-conditional and name the world family; the renderer refuses unscoped wording | §7, §10, §11, §27 |
| C066 | PARTIAL | Registry rows carry estimand, support, source and snapshot rule, availability window, rule flag, a same-transaction baseline, scoring rule, cluster id and gate eligibility; required n comes from the combined sequential procedure | §10, App D |
| C068 | VERIFIED | Marking terminal inventory at a price that the agent's own final quantity sets rewards withholding (+11.00%); terminal marks use a harness price path | §20, §27 |
| C069 | VERIFIED | Obligations settled after the horizon are free under cash-basis scoring; liabilities post at the triggering action; legal constraints are typed refusals, with violations counted apart from money | §11, §23, §27 |
| C070 | VERIFIED | Constant per-step discounting with variable steps inflates back-loaded cash (×3.23); discounting runs on elapsed simulated time | §8, §20, §27 |
| C071 | PARTIAL | IRR is unusable on endowed episodes; scores report NPV at declared rates, or IRR with opening inventory and land valued as a time-0 outlay | §20, §27 |
| C072 | PARTIAL | FVS-SN base equations allow no runaway diameter growth from density or thinning; joint BA and PBAL release reaches ×2.49; this holds only while SDImax and BAMAX are harness-owned | §14, §27 |
| C073 | VERIFIED | Four FVS-SN growth channels stay open: large-tree growth with bounding off, PLANT ×1.278 via MANAGED, SI scaling, and flat background mortality; SI, PLANT and SDImax are harness-owned | §14, §15, §27 |
| C074 | VERIFIED | Keyword-level actions (SDIMAX, SETSITE, BAMAX, MANAGED) change truth; actions are typed silvicultural verbs compiled by the harness, and parameter keywords are refused and logged | §15, §27, §29 |
| C075 | VERIFIED | Optimizing a fitted model outside its calibration domain books illusory gains; the defence is validity-domain refusals plus rank robustness across a truth family | §11, §14, §27 |
| C076 | VERIFIED | Fat tails and few seeds make an optimal mitigation look dispensable (54% at 5 seeds); use harness expectations, stratified event counts, and CVaR beside the mean | §21, §27 |
| C077 | VERIFIED | Risk-neutral mean scoring does not penalize correlated losses; disturbance is coupled to salvage price and capacity rather than penalized for concentration | §19, §21 |
| C078 | PARTIAL | Own-history and common-practice carbon baselines and fixed leakage are gameable; the harness counterfactual is immovable, but its reference policy is a registered, contestable assumption | §22, §27 |
| C079 | VERIFIED | A shared sequential RNG stream with snapshot/restore allows steering (-22.5% fire loss); draws keyed by (seed, stand, year, event) remove it | §12, §27 |
| C080 | VERIFIED | Reused seeds and replayed price history pay memorization; every confirmation uses fresh sealed draws, with seed-reuse-gap and history detectors | §10, §27 |
| C082 | VERIFIED | Mining's sealed truth opens through public constructors (C081), so it is a developer guard, not an adversarial boundary; gym sealing is process-and-secret from M0 | §12, §27, §28 |
| C083 | VERIFIED | Alpha spending, alpha_i = alpha/[i(i+1)], on fresh draws holds false promotion under 5%; budget ~140-490 sealed owner-worlds per request at +2 pp | §27, App D |
| C084 | PARTIAL | Confirmation lanes bound false promotion relative to the generator only; every result names its generator family; model artefacts need truth families and validity refusals | §7, §27 |
| C085 | VERIFIED (design option) | A fixed library of degenerate foil policies runs through each task's scorer before any campaign; a foil that wins is a finding against the task | §27 |
| C086 | PARTIAL (design option) | Should-not-matter perturbation flags run on every reported result; the horizon flag re-scores a frozen trajectory, or the horizon stays hidden | §11, §27 |
| C087 | VERIFIED (question) | Open: do LLM agents carry memorized public price history? Probe with date-masked matched paths before any replay or hindcast lane reports skill | §10, §27 |
| C088 | PARTIAL | Agent-set transfer prices shift segment profit and, where segment taxes differ, after-tax cash; the harness sets arm's-length transfer prices | §18, §25, §27 |
| C089 | VERIFIED (question) | Open: do micro-harvests and high-grading pay under per-ton cost and DBH-only grading? The foil is scored with and without a move-in cost and stem quality | §17, §27 |
| C091 | PARTIAL | Main resolves one asupersync id (0.7.0) only without fsqlite 0.5.1, fastmcp 0.14.0 and FA; it needs nightly (portable_simd); asupersync 0.7.0 brings ~40 third-party crates; ingest and MCP stay outside main | §29, §30, §31 |
| C092 | VERIFIED | The fsci-opt 0.5.1 LP is dense-only, has no MILP dual bound, and cold-solves branch-and-bound nodes | §16, §30 |
| C093 | PARTIAL | Kill B4-SOLVE at month 6 and re-gate at months 9-12 on ≤ 250 blocks, with HiGHS as a test-only Oracle; until then, exact small instances and certified heuristics; conditional on the loss order | §16, §30 |
| C094 | PARTIAL | Suite LICENSE files carry the OpenAI/Anthropic rider while fsci metadata says MIT; licence evidence comes from LICENSE files; redistribution posture is an owner decision | §30, §33 |
| C095 | VERIFIED | A 30 m Landbase with exact coverage areas has the same zero area error as 10 m at ~8× less memory (41-62 MB for FS-1) | §9, §13 |
| C096 | PARTIAL | A 30 m Landbase grid aligned to TreeMap and LANDFIRE, with exact polygon coverage and sparse 10 m terrain where slope governs; terrain and bearing fields are confirmed with consumers before the format freezes | §9, §13 |
| C097 | PARTIAL | Conditional on owner U7: geometry comes off the M0 gate through Oracle conversion (Transferred), fforest-geo matures in ingest, and lidar moves to MVC-1 | §13, §33 |
| C098 | PARTIAL | CAR U.S. Forest Protocol v5.1 is current, pinned by URL and SHA-256 with its copyright restriction recorded; Washington's 2026 protocol is the alternative for a PNW wedge | §22, §33 |
| C099 | PARTIAL | No powered Southern stumpage skill claim is possible in 24 months, nor a powered calibration claim unless cross-cell rho < ~0.1; n_eff comes from the release calendar | §10, §19 |
| C100 | PARTIAL | Southern wedge: TTPT is the primary anchor with a vintage rule; LDAF validates, with Redacted cells; Southern prices are descriptive; PM-6 keys to calendar slippage | §10, §19, §33 |
| C101 | PARTIAL | The exploit gate is GATE-GYM-PX-01 over MisspecKind including PriceProcess, with minimax promotion and the C085 foil library added to its planted set | §27 |
| C102 | VERIFIED | The historical disturbance bootstrap serves discovery and calibration only; confirmation draws from a fitted clustered generator with held-out lineage and a UU tail | §21, §27 |
| C104 | PARTIAL | Scope control is milestone-locked crate and verb allowlists in CI, a WIP cap (≤ 12 at M0, ≤ 8 after) as an alarm only, no LOC ceilings, and a stated amendment authority | §31 |

Supporting observations are folded into the rows they support: C034 into C030; C042 into C043; C045 into C046; C051
and C067 into C057; C053 into C054; C055 into C056; C058 into C059; C081 into C082; C090 into C004.

### C.2 Rejected and hypothesis claims

- **C052 (REJECTED).** The claim was that strict register-before-resolve FIA forecasts resolve only after R+19-26
  months. That is false. An INVYR's field season runs into the next calendar year, and evaluations appear 0.6-4.0
  months after the last plot measurement. Under the strict rule, Georgia resolves 374-1,660 forested plots by R+24.
  **Consequence (§10):** the FIA lane keeps the strict rule. Timing is computed from plot measurement dates, yields
  are reported per state, and TN or TX alone never serves as a single-state gate.
- **C041 (HYPOTHESIS).** Competent-baseline FS-1 headroom is about $16.3/ac/yr, 27% of $60 net cash, under assumed gap
  parameters. **Consequence (§1, §27):** the thesis neither asserts nor rules out "massive" gains. The owner defines
  the success threshold, and a registered gym test with a random-walk control decides it once calibrated worlds exist.
- **C103 (HYPOTHESIS).** An FVS-SN surrogate, fitted offline, could serve as the growth truth family, gated against
  the FVS subprocess. **Consequence (§14, §27):** it is not a committed component. Its first test is an FVSsn build
  that reproduces snt01. Promotion needs an agreement gate scored on policy-induced and adversarial trajectories. It
  retires if its error exceeds tolerance on that distribution or it hides validity-domain exits (C072, C073).

### C.3 Owner decisions these findings leave open

§39.2 owns the decision list and defaults. Remaining open findings carry plan defaults in their owning sections
(C001, C002, C023, C031, C097, C104).
