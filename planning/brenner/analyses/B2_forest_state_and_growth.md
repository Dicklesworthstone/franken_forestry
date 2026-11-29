# B2 — Forest state, growth and inventory belief (PQ-2)

| Field | Value |
|---|---|
| Pass | B2 (pane cc_2), session `RS-20261127-how-should-frankenforestry-be`, parent Q-001 (`bb-h4y`). This is a fresh restart after an account switch. The predecessor instance filed the six beads and four probe scripts but wrote no file. Every number it left was re-run here before use. |
| Pivotal question | PQ-2. Covers: the unit of forest state; the growth, mortality, regeneration and climate machinery; inventory uncertainty and assimilation over decades; stems to logs; the mapping to `Claim`; and cost. Test cases are loblolly (FVS-SN) and Douglas-fir (FVS-PN/WC, ORGANON). |
| Inputs read | `intake/question_of_record.md`; `intake/MO-PASS-B1-B7.md`; `intake/MO-X-cross-exam.md`; `MOR_CASE.md`: header, Part A rows E013–E045, E066–E099, Part B rows E136–E179, Part C rows E180–E294, and the unknowns sections. Sibling passes: `analyses/B1…md` §6.4, §6.6, §8; `analyses/B3_gym.md` §0, §3.7, §6.3–6.6, §6.13; `analyses/B4…md:190-206, 282-292, 466-472`; `analyses/B5…md:296-338`; `analyses/B6…md:405-416`. Mining plan `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:671-740` (Claim), `:879-893` (shared realization index) and `:1690-1772` (Strata belief and change of support). `planning/research/R6…md` (grep: 90, 235, 251–257, 274, 286, 324, 344). FVS primary sources are listed in the next row. |
| FVS sources (primary) | Repo `USDAForestService/ForestVegetationSimulator`, commit `5315d09e24c56b403341e6ced7c5335d50b5e80f` (`git ls-remote` HEAD = `refs/heads/main`, 2026-11-28 ≈01:36Z). Files read: `license.txt`, `sn/dgf.f`, `sn/morts.f`, `sn/regent.f`, `base/ffert.f`, `base/exclim.f`, `organon/orgfert.f`, `organon/woodqual.f`, `bin/FVSsn_sourceList.txt`, and `tests/FVSsn/snt01.{key,tre,sum.save}`. Local copies are under the predecessor scratchpad `…/a21fd297-…/scratchpad/fvs_probe/` and this pane's `…/5eff5243-…/scratchpad/fvs_dl/`. The sha256 prefixes of the predecessor copies match this pane's re-fetch at the commit: dgf.f `24d072ea`, morts.f `711472e4`, snt01.sum.save `34d1e14d`, source list `46238501`. |
| FIADB headers | `https://apps.fs.usda.gov/fia/datamart/CSV/RI_COND.csv` and `RI_TREE.csv`, range request (HTTP 206), 2026-11-28. COND has 153 columns and TREE has 198. Both are byte-identical to the predecessor's partial downloads. |
| Commits checked | FVS `5315d09e` (above). franken_mining `1ea859e7` (`git log -1`, 2026-11-27; it moved from MOR's `5e95889e` and B3's `ac1f7c06`; only plan ranges were read). Sibling passes were read as files on 2026-11-28. |
| Probes | **X-B2-1** `deliverables/scripts/b2_kernel_timing.c` (sha256 `05764b39…`), built with `xcrun clang -O2` (single file, not cargo). Three runs at load average 274–286 on 36 cores gave 8.8 / 8.8 / 9.4 ns per tree-cycle and 1.94 / 1.98 / 2.02 µs per bucked stem, checksum `6.667492e+08` on all three. **X-B2-2** `b2_fvs_sum_contrast.py` (`6e3d5d50…`) on `snt01.sum.save`. **X-B2-3** `b2_fermi.py` (`ff4a9531…`). **X-B2-4** `b2_gate_arith.py` (`8280ffa5…`). **X-B2-5** `b2_family_arith.py` (`ac824ef9…`, new in this pane). **X-B2-6**: the FVS source reads. **X-B2-7**: the FIADB header reads. All Python ran as `python3 -I`; all probes are deterministic. |
| Beads (reused, none duplicated) | H-B2-A `bb-3x9`, H-B2-B `bb-zx9`, H-B2-C `bb-rn4` (simplest baseline), H-B2-D `bb-ghv`, H-B2-E `bb-5aa`, H-B2-F `bb-b67` (**third alternative**). All six were updated in §5. |
| Label legend | **FACT**: verified here (`path:line`, command and output). **DESIGN**: proposed. **HYPOTHESIS**: testable, not yet tested. **TARGET**: a measurable goal. **OPEN**: unresolved, with a fail-closed default. **[U]**: literature or practice not verified locally. **[DIGEST]**: supported only by an R1–R6 digest. **FIX**: output of FVS's own regression fixture, which is a model result and not a forest observation. |

## 0. Verdict (one screen)

| H | Proposal | Verdict | Conf. | Role in the final design |
|---|---|---|---|---|
| A `bb-3x9` | Run FVS variants as the engine (subprocess) | **KILL** as engine | high | **Oracle** posture at a pinned commit. Its equations are lifted into **M-FVS**, one family member. FVS-SN has one binary plantation dummy (`sn/dgf.f:178-179, 328, 982`) and a rate-independent Inland-NW fertilizer model (`base/ffert.f:110-167`), so it cannot rank FS-1's treatments. The licence is public domain (`license.txt:3-7`). |
| B `bb-zx9` | 30 m pixel with an imputed tree list as the unit | **KILL** as unit | high | TreeMap is a **Transferred prior** aggregated over a stand's Landbase coverage. Cell attributes are a **projection** for B6. Pixels hold 180× the records and 172 GiB vs 0.95 GiB per world (X-B2-3); TreeMap is valid only in aggregate (E255). |
| C `bb-rn4` | Whole-stand and diameter-class tables as state | **DOWNGRADE** | med | In FVS's own fixture, cubic and product currencies disagree in sign: thinning is +29.5% total cubic but −13.0% total board feet (X-B2-2). So whole-stand cubic state is killed. Diameter-class and by-product yield tables survive as **projections** for B4, as the cost fallback, and as a source of response cards. |
| D `bb-ghv` | Process-based 3-PG state | **DOWNGRADE** | med | It survives as a **climate/water modifier axis** written clean-room (r3PG is GPL, E283) and as the `Climate` misspecification class. It is never the state, because it carries no size distribution. |
| E `bb-5aa` | Own FIADB fits, no FVS | **SURVIVE (amended)** | med | It becomes **M-FIA**: FVS functional forms refit to FIADB remeasurement pairs. It is also the calibration and reweighting machinery for every member. FIADB records treatments only as codes (`TRTCD1-3`, X-B2-7), so it cannot identify treatment responses. |
| F `bb-b67` (third alt.) | Belief over (forest, model) with tree-list particles | **SURVIVE (amended, favoured)** | low | This is the design, with five amendments (§0 answer, §4). Its core claim is untested until GATE-GROW-FAMILY-01 (M6) and GATE-GROW-CONTRAST-01 (M12). |

**Answer (DESIGN).**
- **Unit of state.** The stand is the unit of management, support and claim. The **authority** is an append-only evidence ledger plus a hash-addressed `BeliefSpec`, which names the growth family, priors, observation models, response cards and seed root.
- **Computational form.** The computational state is a **tree-record list per stand**, held as a **projection**. It is regenerated bit-for-bit from `(EvidenceCut, SpecHash, seed)`, as in mining's Strata (`mining plan:1690-1705`).
- **Realizations.** A `RealizationSet` has W = 64 **world-level** draws. Each draw names a family member per mechanism axis, a parameter vector and common-mode biases, and is **shared across all stands** in a wood-basket world. Each stand also has R_s = 8 tree-list realizations.
- **Why world-level draws.** At ownership scale, a 5% common-mode bias is 99.9% of the variance, while independent stand cruise error contributes 0.15% (X-B2-5 §5). Particles therefore go to model and bias draws, not to per-stand sampling.
- **Projections.** Stand tables, yield-by-product tables (for B4), carbon pools and fuels (for B6) and cell attributes (through B1's Landbase coverage) are all projections.

**Growth machinery (DESIGN).**
- The family is a product of **mechanism-flux axes**: diameter growth, height growth, background mortality, maximum density, ingrowth, treatment response per treatment, and climate.
- Each axis has members with a declared lineage: the FVS lift, the FIA refit, a published trial source, process physiology, or elicitation.
- Members are mixed by Sobol/Owen points over the axis product, using B1's fs-rand lift.
- FVS runs only as an offline oracle.

**Uncertainty and assimilation (DESIGN).**
- **Stand-level evidence** (cruise plots, lidar area-based metrics, scale tickets, harvester stems) reweights and regenerates particles.
- **Population-level evidence** (FIA time-split remeasurement, owner permanent plots, harvest reconciliations) reweights the family axes. FIA can move only the **untreated** axes.
- Treatment-response axes stay at their prior bands unless trial or owner data exist. Any decision whose sign depends on such a band renders **Indeterminate**, with a flip margin.
- **Fastest real truth signal.** Harvest scale tickets: about 89 FS-1 final-harvest stands per year (100,000 ac ÷ 28 y ÷ 40 ac; E207 [REPORT], X-B2-3).

**Decisions (DESIGN).** Decisions consume **paired regime contrasts** under common draws. Contrasts cancel only the errors orthogonal to the decision's own mechanism flux. The snt01 thinning gain is avoided mortality minus lost accretion, and its sign survives only if FVS-SN overstates mortality by less than 2.21× (X-B2-5 §1). The family must therefore vary exactly the flux each decision works through.

## 1. The paradox in B2's terms

- **Decisions need size distributions; size distributions 30 years out are mostly model.**
  - A thinning or rotation choice is priced in product currency. In FVS's own regression fixture, the regime contrast changes sign between cubic feet (+29.5%) and board feet (−13.0%) (X-B2-2). Stand-level cubic state is therefore not enough.
  - Mortality alone is 50% of gross accretion over 50 years in the fixture's control run (3,115 of 6,200 cuft/ac; X-B2-2), and it is the least-constrained flux. A 30-year tree list is a forecast dominated by structural error.
- **The gym wants one fast simulator; honesty wants several differently wrong ones; the data that separate them seem slow.**
  - FIA remeasures every 5–7 years in the South and about 10 in the West (E252).
  - But time-split historical remeasurement already exists, so family weights can move at M6 without waiting for the future (X-B2-5 §2).
  - Harvest scale tickets resolve stand-level inventory-plus-growth forecasts within months.
- **The treatments an agent most wants to optimize are where free data are absent.**
  - Fertilization, herbicide, genetics and planting density get one binary dummy in FVS-SN (`sn/dgf.f:178-179, 328`).
  - FIADB records treatments only as coded events (X-B2-7).
  - Cooperative trial data are member-only (R6:254, 274 [DIGEST]).
  - "The agent manages better through treatments" is therefore the least verifiable claim the system can make, and B2 must label it so rather than resolve it by assertion.
- **Hidden mechanism (B2's share of H-000).**
  - Structural uncertainty is carried as state, varied per mechanism flux.
  - Data move the fluxes they can see.
  - Decisions are scored as contrasts whose sign is checked across the axes that carry the decision's mechanism.
  - Everything else renders Indeterminate with a flip margin (E023).
  - The gym's truth then draws a member outside the published axes (B3 `SealedClass`).

## 2. Hypotheses

The beads were filed by the predecessor instance. The text below is the bead content; the cheapest discriminating tests are added here.

| H | Claim | Mechanism | Sharp falsifier | Expected evidence | Cheapest discriminating test |
|---|---|---|---|---|---|
| A (status quo: incumbent tool) | State = FVS tree list per stand; every projection runs FVS (SN; PN/WC; OC/OP; BC) as a subprocess | US standard; public domain; both regions; NVEL, FFE, econ bundled | FVS lacks decision-relevant FS-1 responses; it cannot meet the gym's cost or determinism budget; or one model as truth and agent model is exploitable | `sn/dgf.f` plantation term; 5-year cycles; regression stands | Read FVS-SN's diameter-growth, fertilizer and climate code paths for FS-1 treatments (X-B2-6) |
| B (copy mining's block model) | 30 m pixels with imputed tree lists are canonical; stands are aggregations | Spatial explicitness for adjacency, fire, lidar; TreeMap seed | Pixel lists valid only in aggregate (E255); 180× records; FIA fuzz (E253); QL2 lidar too sparse (E260) | E255, E253, E260; pixel Fermi | Count pixels and memory for FS-1 (X-B2-3) |
| C (simplest baseline) | Stand attributes plus an optional diameter-class table; whole-stand or class projection models | Schedulers already eat yield tables; plantation trials fit stand models | A regime contrast flips sign between cubic and product currency; tree-level observations cannot be assimilated without a recovery assumption | FVS snt01 contrasts by currency | Recompute snt01 regime contrasts in cubic and board feet (X-B2-2) |
| D | Process-based (3-PG) pools on a monthly climate step are the state | Mechanistic climate response | No management-response fidelity; no product distribution; does not beat empirical models on a 5–10 y holdout; GPL | E283, E267, E149 | Check licence; check what outputs a pool model can give to merchandising |
| E | Own hierarchical models fitted to FIADB remeasurements; no FVS | Public data, own uncertainty, clean licence | FIADB lacks treatment detail; fuzz blocks site covariates; no parity oracle | E252–E254 | Read FIADB COND/TREE headers for treatment and remeasurement fields (X-B2-7) |
| F (`origin: third_alternative`) | Ledger + per-stand particles over (tree list × family member × parameters × observation biases); families are state; decisions use paired contrasts; sealed truth draws a held-out member | Structural error partly cancels in contrasts; data move weights; blind spots do not transfer | Weights do not move (ESS ≈ N); contrast sign agreement < 75%; particles × families exceed budget | FVS contrasts; gate arithmetic; FIA cadence | Arithmetic on weight movement, common-mode share and cost (X-B2-5); decomposition of the snt01 contrast by flux |

## 3. Tests, refuter-first

### 3.1 Executions

| ID | Command | Output (verbatim where load-bearing) |
|---|---|---|
| X-B2-1 | `xcrun clang -O2 -isysroot $(xcrun --show-sdk-path) -o <scratch>/b2_kernel_timing b2_kernel_timing.c -lm`, then three runs | `growth: 2000000 trees x 5 cycles in 0.089 s = 8.9 ns per tree-cycle`; 8.8 ns; 9.4 ns. `bucking: 200000 stems … = 1.94 / 1.98 / 2.02 us per stem`. Checksum `6.667492e+08` on all three runs. The coefficients are **synthetic** (the file header says so), so this measures cost only, in the FVS-SN functional form (`sn/dgf.f:290-297`). |
| X-B2-2 | `python3 -I b2_fvs_sum_contrast.py …/snt01.sum.save` | `run 1: standing TCuFt -47.5% standing BdFt -63.4% total(standing+removed) TCuFt +29.5% total BdFt -13.0% QMD 10.7 vs 15.3 cumulative mortality 715 vs 3115 cuft/ac`; `run 2: … total TCuFt +7.5% total BdFt +6.6%`; `run 0 cumulative mortality / cumulative accretion = 0.50`. Run 1 is the expanded `THINDBH` cycle-3 prescription (`snt01.key:31-41`); run 0 is the unthinned control (`:9`). |
| X-B2-3 | `python3 -I b2_fermi.py` | 449,651 pixels in 100,000 ac; 2,500 stands at 40 ac [U]; 180× records; 16.7 FIA plots inside FS-1 (E252); stand cruise SE 7.7% (CV 30%, n = 15 [U]); 9.60e8 tree-steps per 64-member, 30-year FS-1 episode = 2.7 s on 36 cores at 100 ns; 0.95 GiB resident; pixel alternative 172 GiB. |
| X-B2-4 | `python3 -I b2_gate_arith.py` | Exact binomial pass probabilities for GATE-GROW-HOLDOUT-01, GATE-GROW-CONTRAST-01 and GATE-RECON-01 (quoted in §6.14). |
| X-B2-5 | `python3 -I b2_family_arith.py …/snt01.sum.save` | §1: `mortality multiplier k (both arms) at which the cubic contrast changes sign 0.452`. §2: a 10% member difference needs 150–1,139 FIA pairs. §5: `common-mode SD 0.05 … 5.00% common-mode share 99.9%`. §6: FS-1 confirmation request 1.20e10 record-years = 33.3 s on 36 cores at 100 ns, plus 33 s of bucking. |
| X-B2-6 | FVS file reads at `5315d09e` (`curl` raw at the commit; `git ls-remote`; GitHub tree API for `organon/`, `clim/`, `canada/`) | Facts are quoted in §3.2. The repo top level contains `sn pn wc oc op organon clim canada volume fire econ …`. `organon/` has 24 files, including `orgfert.f` and `woodqual.f`. `clim/` has `base` and `bc`. `canada/` has `bc` and `on`. |
| X-B2-7 | `curl -r 0-6000 https://apps.fs.usda.gov/fia/datamart/CSV/RI_{COND,TREE}.csv` | COND (153 columns) includes `STDORGCD`, `TRTCD1..3`, `TRTYR1..3`, `SICOND`, `SICOND_FVS`, `DSTRBCD1..3`, `BALIVE` and `SDIMAX_RMRS`. It has **no** column for genetics, fertilizer rate, herbicide or planting density (grep of all 153). TREE (198 columns) includes `PREV_TRE_CN`, `PREVDIA`, `STATUSCD`, `AGENTCD`, `MORTYR`, `CULL`, `CULLFORM`, `ROUGHCULL`, `SAWHT`, `BOLEHT`, `UPPER_DIA`, `UPPER_DIA_HT`, `CENTROID_DIA`, `DRYBIO_*`, `CARBON_AG/BG` and `TPA_UNADJ`. |

### 3.2 H-A: run FVS as the engine — try to kill it

- **Licence blocker? Fails to kill (FACT).**
  - `license.txt:3-7` at `5315d09e`: FVS is "in the U.S. public domain … released without any conditions upon its use".
  - `:14-20` excepts embedded third-party open-source components.
  - This closes MOR's open licence question (E286) and the licence half of B5's OPEN-B5-2. The third-party component inventory and the Linux build receipt remain open.
- **FS-1 decisions without responses? Kills (FACT).**
  - The only "managed" signal in FVS-SN large-tree diameter growth is `KPLANT = 1 if MANAGD > 0` (`sn/dgf.f:178-179`). It adds `PLANT(ISPC)` to ln(DDS) (`:328`).
  - For loblolly (species 13; `:345` "13=LOBLOLLY(131)"), `PLANT(13) = 0.245669` (`:982`). That is exp(0.2457) = 1.28× DDS for any managed stand, the same for every planting density, genetic class, herbicide regime or site preparation.
  - Fertilization uses `base/ffert.f`, which is linked into SN (`bin/FVSsn_sourceList.txt:175`). It is an Inland-Northwest Douglas-fir / grand-fir model: it warns outside habitat codes 520/530 (`:117`) and outside ≥ 50% DF+GF CCF (`:128`).
  - Its DDS ratio `EXP(0.1108*ALOG(D)+0.003004*BAL/ALOG(D+1.))` (`:154`) does not use the N, P or K rates. They are documented at `:110-111` but only `FFPRMS(4)`, efficacy, enters (`:159`). The height ratio is the constant 1.1626 (`:167`).
  - Climate-FVS is stubbed in the SN build (`bin/FVSsn_sourceList.txt:166 ../base/exclim.f`), as is ORGANON (`:172`), although `clim/` exists in the repo.
  - Conclusion: FVS-SN cannot rank FS-1's site preparation, density, genetics, herbicide or fertilization choices. R6 says so too ("FVS-SN is weak for intensively managed loblolly plantations", E256 [DIGEST]); the code now confirms it.
- **FS-2? Partially kills (FACT).** `organon/orgfert.f:6` reads "I'm leaving this out of the OC and OP variants". `:13-16`: ORGANON's own N response cannot be triggered except through the FVS `FERTILIZ` keyword, so "they just as well fake a fertilizer effect using the FVS logic". `:20`: "FVS nitrogen is currently fixed at 200 pounds per acre". `:10-12`: the fertilizer effect is applied after mortality, "so the increased growth rates do not affect mortality. This might be wrong".
- **Gym budget? Kills as the hot-loop engine (FACT + Fermi).**
  - FVS-SN grows on 5-year cycles (`snt01.sum.save` period column = 5).
  - Partial periods produce the warning "BIASED ESTIMATES MAY RESULT" (`base/ffert.f:106`).
  - A process launch per stand per world is incompatible with 1.2e10 record-years per FS-1 confirmation request (X-B2-5 §6). B5 already keeps FVS offline (`B5…md:301`).
- **Exploitability? Kills as sole truth (DESIGN argument).** If the agent's model and the truth are both FVS-SN, any blind spot in it (for example, the binary plantation dummy) is free value (H-000; B3 §3.7).
- **What survives.**
  - FVS is the best available **oracle**: public domain, regionally calibrated, with NVEL taper and volume built in (`bin/FVSsn_sourceList.txt:403-404, 503`: R8 Clark coefficient and dib files), FFE and econ.
  - Its large-tree equations are short: the DDS sum is 8 terms plus forest-type dummies (`sn/dgf.f:290-297, 320-328`). Mortality is a logistic background term `RI=1/(1+EXP(B0+B1*D))` (`sn/morts.f:504`) plus SDI/BAMAX density mortality (`:12-15`).
  - A Rust lift of these forms is a small, parity-testable member.

### 3.3 H-B: pixel as the unit — try to kill it

- TreeMap: pixel-level accuracy "valid only when aggregated" (E255); it inherits FIA fuzz of up to 1 mile with about 20% private-plot swaps (E253). It cannot be calibrated per pixel.
- Cost: 449,651 pixels vs 2,500 stands for FS-1 means 180× the records, and 172 GiB vs 0.95 GiB resident for a 64-member world (X-B2-3 §1, §5). Cost and memory kill pixels as the unit for the confirmation lane.
- Management acts on whole stands or compiled units (B1 INV-LB-3). Claims about a harvest unit are stand-support claims.
- QL2 lidar is ≥ 2 points/m² (E260). Individual-tree segmentation of a closed-canopy plantation at that density is not reliable [U]. Lidar enters through **area-based** stand metrics, not per-tree segments (§6.6).
- What survives: spatial explicitness is real (adjacency, fire spread, haul). B1's Landbase delivers it through `Coverage{cell, unit, area_cm2}` (B1 §6.6). Cell attributes such as canopy height, canopy base height and fuel loads are **projected** from stand state over coverage for B6, and TreeMap pixels over a stand's coverage form a Transferred prior. **KILL** as unit.

### 3.4 H-C: stand tables — try to kill it

- **Currency sign flip (FACT, FIX, X-B2-2).** Same stand, same start (1990, age 60, `snt01.key:7`), 50 years. Expanded THINDBH against the control:
  - total cubic (standing + removed): +29.5%;
  - total board feet: −13.0%;
  - QMD: 10.7 vs 15.3 in.
- A whole-stand cubic yield model ranks the regime the opposite way from a product-value currency. This fixture is a mixed natural stand, not a loblolly plantation, so it shows that the sign *can* flip, not how often.
- **Assimilation.** A cruise tally, harvester stem file or size-selective damage event (fire scorch by bark thickness, B6) acts on individual size classes. A stand-attribute state needs a recovery (disaggregation) model to absorb them [U].
- **What survives.**
  - Diameter-class tables carry the distribution, and are exactly what B4's `RegimeColumn` and harvest schedulers consume (`B4…md:195, 202`).
  - Stand-level plantation models are where managed-trial responses are published (PMRC, FMRC equations, R6:254, 324 [DIGEST]).
  - So C is **DOWNGRADED**: class and product tables are **projections** and the cost fallback (KILL-B2-COST). Stand-model responses become **response cards** disaggregated onto the tree list, with an aggregate-consistency test (INV-B2-6).

### 3.5 H-D: process model as state — try to kill it

- r3PG is GPL-3 (E283; R6:255 [DIGEST]). Linking or modifying it imposes source-disclosure duties. A clean-room implementation from the published equations avoids this [U]; no r3PG code is used.
- Pool models give biomass per stand and a mean tree, not a diameter distribution. By X-B2-2 they cannot price product regimes on their own.
- FrankenSim has no forestry, allometry or growth content (E149), so nothing upstream can be consumed.
- No in-program data can validate a 30–60-year climate response. Daymet and PRISM give climate (E267), not the response.
- What survives: climate non-stationarity is real, and FVS-SN's climate path is stubbed (§3.2). A 3-PG-lite **modifier** (a monthly light-use-efficiency and water-balance multiplier on member growth) is the one member with a process-physiology lineage, which INV-B2-5 needs. It also generates B3's `Climate(ClimateShift)` classes. **DOWNGRADE.**

### 3.6 H-E: own FIADB fits, no FVS — try to kill it

- **Treatment detail (FACT, X-B2-7).** COND carries `STDORGCD` (planted or natural) and up to three `TRTCD`/`TRTYR` pairs. It has no genetics, fertilizer-rate, herbicide or planting-density column among its 153. The meaning of the TRTCD codes (cutting, site preparation, artificial regeneration, "other silvicultural treatment") is [U]. FIA can therefore fit "planted vs natural" and "treated with code k at year y". It cannot fit a dose response. Falsifier part 1 **fires**.
- **Fuzz (FACT E253; DESIGN consequence).** Coordinates are perturbed by up to 1 mile (about 1.6 km), a radius larger than Daymet's 1 km and PRISM's 800 m cells, so a plot's own climate cell is not known. Plot-level climate covariates must be aggregated to ≥ 2 km (or gridMET's 4 km), or treated as errors-in-variables. The ~20% of private plots with swapped coordinates (E253) get county-level covariates only (INV-B2-8). Site covariates from lidar or SSURGO at plot scale are refused (B1 INV-LB-4; E278). Falsifier part 2 **fires for fine site covariates**, not for growth fitting.
- **No parity oracle?** Answered without dropping FVS:
  1. Fit M-FIA in FVS's functional form.
  2. Run a parameter-recovery known-answer test on data simulated from M-FVS with FIA's design (GATE-GROW-RECOVER-01).
  3. Check that M-FIA reproduces FVS-SN when trained on FVS-generated data.
- **Remeasurement linkage exists (FACT).** `PREV_TRE_CN` and `PREVDIA` (TREE) link pairs. `UPPER_DIA`/`UPPER_DIA_HT` and `CENTROID_DIA` supply taper calibration data. `CULL`, `CULLFORM` and `ROUGHCULL` supply defect.
- Verdict: **SURVIVE (amended)** as member M-FIA plus the calibration machinery for every member. "No FVS" is dropped. Treatment axes come from response cards.

### 3.7 H-F: belief over (forest, model) — try to kill it

- **Falsifier "weights do not move" (X-B2-5 §2, arithmetic with [U] inputs).**
  - Two members differ by a mean relative bias δ in 5-year plot growth, with plot-level residual CV of 0.5–1.0 [U]. Reaching a Bayes factor of 20 (log BF ≥ ln 20) needs n ≈ 2·ln20·CV²·deff/δ² pairs:
    - δ = 10%: 150–600 pairs independent, 285–1,139 with county clustering (10 plots per county, ICC 0.1 [U]);
    - δ = 5%: 600–4,554 pairs;
    - δ = 20%: 38–285 pairs.
  - B5's data floor is ≥ 200 remeasured planted-loblolly pairs for the wedge counties (`B5…md:333`). Members that differ by ≥ 10% on an untreated axis can be separated at regional (multi-state Gulf South) scale; 5% differences cannot at wedge scale.
  - **Does not fire** for the untreated axes in principle. Untested in fact: GATE-GROW-FAMILY-01.
  - **Fires for treatment axes**: FIA lacks the doses (§3.6), so those weights cannot move from FIA at all. This is amendment 4.
- **Falsifier "contrasts no more determinate than levels" (FACT decomposition + attack).**
  - In snt01 the thinning contrast (+1,312 cuft/ac) equals lost accretion (−1,085) plus avoided mortality (+2,400); the identity checks to rounding (X-B2-5 §1).
  - The contrast is therefore driven by the mortality model. If both arms' mortality is scaled by k, the sign flips at k* = 1,085 / 2,400 = 0.452 (first order; accretion also responds to stocking).
  - A level error in growth rate cancels in this contrast; a mortality-form error does not.
  - This partly fires the original mechanism: contrasts cancel only errors **orthogonal to the decision's mechanism flux**. Amendment 3: the family varies each mechanism flux on its own axis, and a contrast is certified only when its sign holds across the axes its mechanism uses (INV-B2-10).
- **Falsifier "cost" (X-B2-3, X-B2-5 §6).**
  - FS-1, one confirmation request (B3 shape: 80 worlds × 5 classes × 2 arms, 2,500 stands × 200 records × 30 years) is 1.2e10 record-years:
    - 113 s single-thread at the measured 9.4 ns (synthetic form, X-B2-1);
    - 1,200 s single-thread, or 33 s on 36 cores at ideal scaling, at the 100 ns planning number;
    - bucking adds 33 s on 36 cores at 2.0 µs per stem.
  - B5's 25-stand wedge request is 12 s single-thread, which matches B5's own 10–50 µs per stand-year target (`B5…md:300`).
  - Memory: 0.95 GiB per 64-member FS-1 world; 19 GiB for FS-3 at 2M acres (X-B2-3 §5; host 256 GiB, E008).
  - **Does not fire.**
- **Common mode (X-B2-5 §5).** Ownership-scale relative SD is √(σ_b² + σ_s²/N). With σ_s = 7.7% and N = 2,500, independent cruise error is 0.15%. A 5% common-mode bias makes the total 5.00%, of which 99.9% is common mode. Per-stand particles buy nothing at ownership scale; shared world draws carry the uncertainty that matters. This is amendment 2 (W = 64 world draws, R_s = 8 per stand; MC SD with R_s = 8 is 0.35 of the stand SE).

### 3.8 Assimilation cadence: what arrives when

| Evidence | Support | Cadence in FS-1 | What it identifies | Limit |
|---|---|---|---|---|
| Harvest scale tickets (green tons by product, B4 woodflow) | Lot → stand | ~89 final-harvest stands per year (100,000 ÷ 28 ÷ 40; E207 [REPORT] rotation, 40 ac [U]), plus thinnings | Cruise + growth + conversion bias, **jointly** | Confounded unless a separating measurement exists (GATE-RECON-01 probe) |
| Owner cruise plots | Plot → stand | At sale, acquisition and inventory cycle [U] | Stand tree list (design-based) | Cruiser and method bias |
| Lidar area-based metrics (3DEP QL2, E260, E288) | Cell → stand | One baseline; vintages vary by up to ~15 years (E260) | Height distribution → stand BA and volume via regression | Not per tree at QL2 [U] |
| FIA remeasured pairs | FuzzedPoint (population) | 14–20% of a state's plots per year (E252; X-B2-3 §7) | Untreated growth and mortality axes | No treatment doses; fuzz; restructuring risk (E269) |
| TreeMap 2023 (E285) | Cell → stand prior | Vintage releases | Prior tree list where no cruise exists | Valid only in aggregate (E255) |
| Disturbance products (LCMS, IDS, MTBS) | Cell / polygon | Annual | Hazard events for B6 | "No polygon ≠ no damage" (E270) |

### 3.9 Stems to logs

- **Taper (FACT).** The SN build links NVEL with Region 8 Clark taper coefficients (`bin/FVSsn_sourceList.txt:403-404, 503`). FIADB TREE carries upper-stem diameters (`UPPER_DIA`, `UPPER_DIA_HT`) for taper calibration (X-B2-7). ORGANON carries a separate taper inside its wood-quality routine (`organon/woodqual.f:210` `TAPER_RA_WOOD`). Its wood-quality outputs for export-log grades are [U].
- **Defect (FACT for fields, [U] for models).** Plot-level `CULL`, `CULLFORM`, `ROUGHCULL` and `DAMTYP/DAMSEV`. A defect model is a card with Estimated colour.
- **Bucking cost (X-B2-1).** About 2.0 µs per stem for a 1-ft-grid DP over three products. Caching by (record digest, spec digest) avoids re-bucking each year for reporting, which would otherwise cost 2,016 s per episode (X-B2-3 §4).
- **Board-foot rules.** FVS prints a `BdFt` column without naming the rule in the summary file (`snt01.sum.save`), so the rule is [U]. B1's typed log rules (`BoardFeet<Scribner|Doyle|International14>`) make an unlabelled import a refusal (INV-B2-9).

## 4. Self-attack on the favoured design (F, amended)

1. **"This is Strata again, and Strata never got built"** (mining M0 was all stand-ins, E066–E067; loss item 3).
   - *Response.* Agreed that the full machinery is breadth. The costly-to-reverse part is the *format*: ledger, `BeliefSpec`, `RealizationSetId`, and tree lists as projections. Families can arrive one axis at a time.
   - M0–M1 ships one member per axis (M-FVS-SN), one response card per FS-1 treatment, R_s = 8 and W = 64. M-FIA arrives at M3. The axes become a family only when GATE-GROW-FAMILY-01 runs (M6).
   - *Residual risk:* scope creep in `fforest-belief` (ceiling §6.3).
2. **"Families calibrated on the same FIA data share blind spots, so agreement is not evidence."** This is the strongest attack.
   - M-FVS and M-FIA share FIA lineage: FVS-SN was calibrated on southern inventory data [U]. A contrast on which they agree can be uniformly wrong.
   - *Response:* INV-B2-5, the lineage-diversity rule. A contrast or level that is decision-facing beyond the calibrated horizon needs agreement across at least two lineages on each axis its mechanism uses (for example FIA-refit and trial-published for density response, or FIA and process-physiology for climate). Otherwise it renders Indeterminate with a flip margin.
   - *Residual:* several axes will have one lineage for years. Those decisions stay Indeterminate, and that is the honest output.
3. **"Paired contrasts can hide model error."** Agreed, and the snt01 decomposition shows it (§3.7).
   - *Response:* each `RegimeContrast` carries its flux decomposition (accretion, avoided mortality, product reclassification). The exploitation detector `mortality-capture` flags a policy whose gain comes mostly from the least-constrained flux (§6.10).
4. **"FIA will not move weights within the program, because restructuring delays panels"** (E269).
   - *Response:* the reweighting uses *historical* time-split pairs already published, not future panels. New panels only extend the record.
   - *Residual:* if FIADB releases stop, the M6 gate runs once on existing data and later updates come only from owner remeasurement and scale tickets.
5. **"Scale tickets identify nothing alone."** True.
   - Cruise bias, growth bias and green-weight-to-volume conversion (moisture, SG basis, B1) are confounded.
   - *Response:* the identifiability probe must output `Refused(NonIdentifiable)` naming the separating measurement (re-cruise at harvest, or harvester stem files). With one of them, a planted +8% cruise bias is recovered within ±3% from 40 stands with P = 0.961 (X-B2-4).
6. **"Tree lists are overkill; a diameter-class matrix with the same axes would do."**
   - *Response:* possibly, for the confirmation lane. That is KILL-B2-COST's fallback.
   - Tree records stay canonical because cruise tallies, harvester stems, bark-thickness fire scorch (B6) and bucking all act per stem, and the measured cost is affordable (§3.7).
7. **Observation that would make me abandon F.** Either:
   - (a) on the FIA time-split holdout, a single member with calibrated variance inflation matches the mixture's coverage and decision ranking on every untreated axis (KILL-B2-FAMILY); or
   - (b) top regime contrasts agree in sign across lineages on fewer than 75% of stand types (KILL-B2-CONTRAST).
   - Under (a) the family is ceremony. Under (b) it is honest but decision-useless, and the product becomes a flip-margin decision-support tool (B5 KILL-FF-GYM fallback).

## 5. Verdicts and bead updates

| H | Bead | Verdict | Confidence | Role |
|---|---|---|---|---|
| A | `bb-3x9` | **KILL** (engine) | high | Oracle posture at `5315d09e`; equations lifted as M-FVS (SN first, then PN/WC and OC/OP) |
| B | `bb-zx9` | **KILL** (unit) | high | TreeMap Transferred prior; cell attributes as projections over the Landbase |
| C | `bb-rn4` | **DOWNGRADE** | medium | Class and product tables as projections (B4) and the cost fallback; stand-model responses as cards |
| D | `bb-ghv` | **DOWNGRADE** | medium | Clean-room 3-PG-lite climate/water modifier axis; Climate misspecification class |
| E | `bb-5aa` | **SURVIVE (amended)** | medium | M-FIA plus the calibration and reweighting pipeline (`fforest-fit`) |
| F | `bb-b67` | **SURVIVE (amended)** | low | The B2 design (§6), with five amendments |

**Bead update log (executed 2026-11-28 ≈01:45Z from the workspace directory).** Each call was `br update <id> --description-file - <<'EOF' … EOF`. Each description keeps the original claim, mechanism and falsifier, and sets `state`, `confidence`, `verdict`, `role`, `evidence` and an updated `expected_evidence`.
- `bb-3x9`: state killed, confidence high. Output: `Updated bb-3x9: H-B2-A: …`.
- `bb-zx9`: killed, high. Output: `Updated bb-zx9: …`.
- `bb-rn4`: downgraded, medium. Output: `Updated bb-rn4: …`.
- `bb-ghv`: downgraded, medium. Output: `Updated bb-ghv: …`.
- `bb-5aa`: survived, medium. Output: `Updated bb-5aa: …`.
- `bb-b67`: survived, low. Output: `Updated bb-b67: …`.

There were no lock errors. Each call printed one `WARN fsqlite_core::connection: WAL-FEC requires a caller-owned runtime blocking pool`; it is not an error, and the database was not touched otherwise.

## 6. Recommended design

### 6.1 The answer (DESIGN)

- Forest state = **evidence ledger** (authority) + **`BeliefSpec`** (hash-addressed) + **regenerable projections**.
- The canonical projection is a per-stand **SoA tree-record list** (≤ 200 records after compression [DESIGN]) for each (world draw r, stand realization j).
- Every other view is a projection of it: stand tables, yield by product, carbon, fuels and cells.
- Growth is a **family of mechanism-flux axes**. Decisions are **paired regime contrasts** certified across the axes their mechanism uses.

### 6.2 Layers (mining Strata L1–L5 adapted; `mining plan:1690-1705`)

| Layer | Forestry content | Mutability | Authority? |
|---|---|---|---|
| L0 Evidence | Cruise plots, scale tickets, harvester stems, lidar metrics, FIA pairs (population), TreeMap cells, owner permanent plots, treatment and disturbance records; each a ledger event with `QuadTemporalStamp` (E030) and support | Append-only | **Yes** |
| L1 Structure | Stand delineation and sub-units from the Landbase (B1); species and origin cohorts; treatment history | Versioned human or agent acts (quarantine per B7) | Yes (spec) |
| L2 Family | Axes × members × weights, lineage tags, validity boxes, parameter priors; reweighting is a logged event | Versioned | Yes (spec) |
| L3 Cards | Response cards, taper, defect, allometry/NSVB [U], site index, survival, log rules (B1 `fforest-cards`, capped Estimated or ModelledCalibrated) | Versioned | Yes (spec) |
| L4 Projections | Tree lists per (r, j), stand tables, yield-by-product, carbon pools, cell attributes, `StemProfile`s | Immutable, content-addressed, regenerable, cached | **No** (each carries a receipt) |

### 6.3 Crate map (DESIGN; B1 prefix `fforest-`, not B3's placeholder `ffor-`; ceilings are smell thresholds per B1 SCOPE-3)

| Crate | Layer (E036) | Closure | Owns | Ceiling | Opens |
|---|---|---|---|---|---|
| `fforest-stand` | K | main | `TreeRecords` SoA, `StandState`, `StemProfile`, product classes, `StepWitness` (conservation), projections (class and product tables, cell attributes via Landbase `Coverage`) | 8k | M0 |
| `fforest-grow` | K | main | `GrowthModel` trait; axis registry; members M-FVS-SN (lift), later M-FVS-PN/WC and M-ORG (OC/OP lift), M-FIA (coefficients from cards), 3-PG-lite modifier; response-card application; validity checks | 12k | M0 |
| `fforest-belief` | K (kernels) + E (seeded draws) | main | `EvidenceCut`, `BeliefSpec`, `RealizationSet`, observation operators (simulate and log-likelihood from one spec), particle reweight/resample/regenerate, `RegimeContrast` with flux decomposition | 9k | M2 (SCOPE-2: first gate test is GATE-SBC-01); until then `fforest-grow` holds a single-member stub |
| `fforest-fit` | V-ingest | ingest | FIADB pair extraction (EVALID-aware, E254), time-split, fitting via fsci (`=0.5.1`, B1), parameter recovery, family-weight updates, output as cards with calibration records | 7k | M1 |
| FVS oracle | Oracle (E034) | none | Pinned `5315d09e` Linux gfortran build recipe and fixture generator; outputs into `fforest-testpit`; never in any Cargo graph | 0 in graph | M0–M1 |

B2 adds 36k of ceiling and 2 crates open at M0, within B1 SCOPE-1 (≤ 8 open). For comparison, mining's `fmine-geostat` is 40k planned / 46k ceiling (`mining plan:6454`). Growth equations are simpler than geostatistics, and assimilation is particle-based. EnSRF is not built in phase A (OPEN-B2-7), which narrows B1's `[[analogue]]` note (`B1…md:274, 412`).

### 6.4 Core types (DESIGN sketches; std-only, `#![forbid(unsafe_code)]`)

```rust
// fforest-stand
pub struct TreeRecords {                 // SoA, one stand, one (r, j)
    pub rec_id: Vec<u32>,                // logical id: Philox key component (B3 F-7)
    pub species: Vec<SpeciesCode>, pub origin: Vec<Origin>, // Planted{cohort} | Natural | Ingrowth{year}
    pub dbh_in: Vec<f32>, pub ht_ft: Vec<f32>, pub cr_pct: Vec<u8>, pub tpa: Vec<f32>,
    pub defect: Vec<DefectState>, pub damage: Vec<DamageState>,   // B6 writes damage through ffor-damage
}
pub struct StandState { pub stand: StandId, pub at: ForestTime, pub site: SiteDraw,
                        pub history: TreatmentHistory, pub records: TreeRecords }
pub struct StepWitness {                 // F-11 (B3) per product class, per step
    pub opening: ProductVec, pub accretion: ProductVec, pub mortality: ProductVec,
    pub removals: ProductVec, pub reclass_in: ProductVec, pub reclass_out: ProductVec,
    pub closing: ProductVec, pub residual_rel: f64 }
pub struct StemProfileRef { pub stand: StandId, pub rec: u32, pub r: RealizationIdx, pub j: u8,
                            pub taper: CardRef, pub defect: CardRef }   // B4 woodflow bucks it
pub struct StandBeliefRef { pub stand: StandId, pub cut: EvidenceCutId, pub spec: SpecHash,
                            pub set: RealizationSetId }                 // B4 RegimeColumn input

// fforest-grow
pub enum FluxAxis { DiameterGrowth, HeightGrowth, BackgroundMortality, MaxDensity, Ingrowth,
                    Response(TreatmentKind), Climate }
pub enum TreatmentKind { SitePrep, Herbicide, FertilizeNP, Genetics, PlantingDensity, Thin, Prune }
pub enum Lineage { FvsCalibration { variant: Variant }, FiaRefit { evalids: EvalSetHash },
                   TrialPublished { source: SourceRef }, ProcessPhysiology, Elicited { protocol: RuleId } }
pub struct AxisMember { pub axis: FluxAxis, pub id: MemberId, pub lineage: Lineage,
                        pub validity: ValidityBox, pub card: CardRef, pub evidence: EvidenceClass }
pub struct GrowthFamily { pub id: GrowthFamilyId,      // = BLAKE3(axes, weights, sealed hashes)
                          pub axes: Vec<(FluxAxis, Vec<(MemberId, Weight)>)>,
                          pub sealed: Vec<SealedMemberHash> }          // B3 SealedClass; content withheld
pub struct ResponseCard { pub treatment: TreatmentKind, pub form: ResponseForm, pub band: Interval,
                          pub duration_y: u16, pub validity: ValidityBox, pub source: SourceRef,
                          pub evidence: EvidenceClass }                 // Elicited | Transferred unless trial-calibrated
pub enum ResponseForm { DdsMultiplierPath(Vec<(u16, f32)>), HtMultiplierPath(Vec<(u16, f32)>),
                        SiteIndexShift(f32), SurvivalShift(f32), MaxDensityShift(f32) }
pub struct WorldDraw { pub r: RealizationIdx, pub members: AxisSelection, pub params: ParamVecRef,
                       pub biases: ObsBiasDraw }                       // shared by every stand in a world
pub trait GrowthModel {
    fn step(&self, ctl: &KernelCtl, s: &mut StandState, w: &WorldDraw, env: &EnvPeriod,
            dt: Period) -> Result<StepWitness, StepRefusal>;          // KernelCtl per B1 INV-CX-2
}
pub enum StepRefusal { OutsideValidity { axis: FluxAxis, member: MemberId }, ConservationResidual(f64),
                       PartialCycleUnsupported { member: MemberId } }

// fforest-belief
pub struct BeliefSpec { pub cut: EvidenceCut, pub family: GrowthFamilyId, pub priors: PriorSetRef,
                        pub obs_models: Vec<ObsModelRef>, pub seed_root: SeedRoot,
                        pub w_world: u16 /* 64 */, pub r_stand: u8 /* 8 */ }
pub struct RealizationSetId(pub [u8; 32]);  // BLAKE3(BeliefSpec); joins B4 prices and B6 hazards on r (mining §9.5)
pub enum Evidence { CruisePlot { design: CruiseDesign, tally: TallyRef }, LidarAba { metrics: MetricsRef, model: CardRef },
    ScaleTicket { lot: LotId, product: ProductClass, green_tons: Qty, mc_basis: MoistureBasis },
    HarvesterStems { file: ContentHash }, TreeMapPrior { cells: CoverageRef, vintage: Vintage },
    FiaPair { plot: FuzzedPlotRef, prev: InvYr, cur: InvYr }, OwnerPsp { plot: PlotId },
    Treatment { kind: TreatmentKind, dose: Option<Qty>, at: ForestTime }, Disturbance { event: EventRef } }
pub trait ObservationOperator {            // ONE spec serves synthetic generation and real likelihood (INV-B2-7)
    fn simulate(&self, truth: &StandState, design: &Design, key: PhiloxKey) -> Evidence;
    fn log_lik(&self, s: &StandState, e: &Evidence, w: &WorldDraw) -> f64;
}
pub struct RegimeContrast { pub a: RegimeId, pub b: RegimeId, pub currency: Currency, // Cubic | GreenTons | ProductValue{deck} | Carbon
    pub by_r: ContentHash /* paired on r */, pub sign_mass: f32, pub flux: FluxDecomposition,
    pub mechanism_axes: Vec<FluxAxis>, pub lineages_spanned: Vec<Lineage>, pub flip_margin: Vec<FlipMargin> }
```

### 6.5 The growth family per flagship (DESIGN)

| Axis | FS-1 loblolly members (lineage) | FS-2 DF–WH members | BC variant |
|---|---|---|---|
| Diameter growth | M-FVS-SN lift (`sn/dgf.f:290-328`); M-FIA refit, same form, Gulf-South EVALIDs | M-FVS-PN/WC lift; M-ORG (OC/OP lift); M-FIA-West | M-FIA-BC fit to BC ground plots (OGL-BC, R6:235 [DIGEST]); VDYP or TIPSY only as External Oracle (E283 use policy) |
| Height growth | FVS-SN height equations; FIA site-tree refit (`SITREE`, `SICOND_FVS`) | FVS-PN; ORGANON | BC site-index curves [U] |
| Background mortality | FVS-SN logistic (`sn/morts.f:504`); FIA refit | FVS-PN; ORGANON | FIA-BC |
| Maximum density | SDImax band from FVS (`sn/morts.f:12-15, 334`) and from FIA (`SDIMAX_RMRS` exists in COND, X-B2-7) | same | same |
| Ingrowth / regeneration | Planting cohort plus survival card (Elicited); FIA ingrowth for natural stands | FIA ingrowth (hemlock) | RESULTS-reported regeneration (E259) as evidence |
| Response(FertilizeNP, Herbicide, SitePrep, Genetics, Density) | Cards from published trials or equations [U] (PMRC/FMRC equations only, R6:254 [DIGEST]); band Elicited until sourced | Fertilize: no wired model (`organon/orgfert.f:6`); base FVS model is INW-only (`base/ffert.f:117`) → OPEN-B2-2 | Same as FS-2 |
| Climate | None (stationary) vs 3-PG-lite modifier (ProcessPhysiology) | same | same |

- **Draws.** Members per axis are mixed by W = 64 Sobol/Owen points over the axis product (B1 fs-rand lift). Weights come from `fforest-fit`. Members outside their validity box drop out of a draw with logged renormalization. If every member of an axis is outside, the result is `Refused(NoClaimInDomain)` (INV-B2-4).
- **Order of operations.** Treatment response enters **before** mortality, so density-dependent mortality sees it. This deliberately departs from FVS, where the effect is applied after mortality (`organon/orgfert.f:7-12`). The parity gate therefore runs with responses disabled.
- **Cycle length.** Members fitted to 5-year growth step 5-year periods. Annual epochs (B3) interpolate, and a partial-period event such as a harvest in year 3 uses a declared `PartialCycle` approximation flagged on the claim. FVS's own warning is precedent (`base/ffert.f:106`). See OPEN-B2-11.

### 6.6 Observation operators and assimilation (DESIGN)

| Evidence | Operator (simulate ⇄ log-lik) | Updates | Evidence class of the result |
|---|---|---|---|
| Cruise plot (prism or fixed radius; DBH tally, height subsample) | Design-based sampling of records with inclusion probabilities; cruiser bias b_c from the world draw | Stand particles (reweight, then resample and jitter when ESS < R_s/2) | Measured at plot; Derived at stand |
| Lidar area-based metrics | Height percentiles from the records' heights plus canopy model; regression card with residual SD | Stand particles | Derived (card Estimated) |
| Scale ticket | Removed records' bucked logs → green tons via MC and SG-basis conversion claims (B1) | Population biases (cruise, growth, conversion) — **only with a separating measurement**, else `Refused(NonIdentifiable)` | Measured (tons); Derived (volume) |
| Harvester stems | Per-stem DBH, length, logs | Taper and defect cards; separates cruise bias | Measured |
| FIA pair | Population likelihood over members and parameters; fuzz-aware covariates (INV-B2-8) | Family weights, untreated axes only | ModelledCalibrated (with a calibration record) |
| TreeMap cells | Prior over records from the imputed plots over a stand's coverage | Prior only | Transferred |
| Treatment record | Applies a response card | State transition | Inherits the card's class |

- **Regeneration rule.** A projection is regenerated from `(EvidenceCut, SpecHash, seed)`. A new cut supersedes it and never edits it (E018 supersede rule).
- **Horizon labelling.** Claims beyond the longest horizon with a passing holdout (H_cal; TARGET 10 years at M6) carry `CalibrationFlag::NotCalibratable{horizon > ledger history}` (mining plan:718).

### 6.7 Mapping to `Claim` (DESIGN; mining E018 fields)

| Quantity | Support | Additivity | Best evidence class | Representation |
|---|---|---|---|---|
| TPA, BA, volume by product (cuft, green tons), biomass, carbon | Stand × Instant | Extensive (× area) | Measured (plot) → Derived (stand) → ModelledCalibrated (≤ H_cal) → ModelledUncalibrated (> H_cal) | `Ensemble{RealizationSetId}` |
| QMD | Stand | NonAdditive{blend: √(Σ tpa·d² / Σ tpa)} | Derived | Ensemble |
| Site index, dominant height | Stand | NonAdditive{Refuse} | Measured (site trees) or Transferred (SSURGO `forprod`, E257) | Closed or Ensemble |
| SDI (summation) | Stand | NonAdditive{within-stand sum only} | Derived | Ensemble |
| Stand age | Stand | Ordinal (even-aged); `not_applicable` (uneven-aged) | Measured (records) or Elicited | Category or Closed |
| Board feet | Log → stand | Extensive **within one log rule**; cross-rule refused (B1) | Derived (bucking) | Ensemble |
| Accretion, mortality, removals | Stand × Interval | Extensive (flux × area × time); F-11 witness | ModelledCalibrated | Ensemble |
| Regime contrast | Stand × Interval, paired on r | Extensive | ≤ weakest input (E022 NL-1, NL-5) | Ensemble + `UuTerm::FlipMargin` (E023) |
| Treatment response | Card | n/a | Elicited or Transferred (until trial-calibrated) | Interval band |
| Ownership or company total | Ownership | Extensive; **join on r, never independent sampling** (mining §9.5) | Derived | Ensemble; `Projected{policy}` for books (OPEN-B2-10) |
| Cell attributes (fuels, canopy) | Cell via `Coverage` | Coverage-weighted | Derived from stand, or Transferred (LANDFIRE) | Ensemble or Closed |
| FIA plot quantities | `FuzzedPoint{radius, swap}` (B1) | Population only | Measured | Never joined below radius (B1 INV-LB-4) |

### 6.8 Gym interface (DESIGN; B3 §6.4–6.6, §6.13)

- **Actor view.** The agent sees the **published** family `F_pub` (members, weights, cards) and its own posterior belief, built from synthetic observations at `availability_time`. That means tree-list particles or stand tables with uncertainty and cruise vintage (B3 §6.13).
- **Sealed truth.** One world draw from `F_truth = F_pub ∪ SealedClass members`. At least one sealed member differs from every published member on a mechanism axis by more than the published band (for example, a different mortality form). This instantiates B3's `MisspecKind::GrowthFamily`, `TreatmentResponse` and `Climate`.
- **One operator.** Synthetic observations of truth come from the same `ObservationOperator` specs that score real data (INV-B2-7). B3's identifiability probes include the "growth bias vs cruise bias" case (B3 §6.6).
- **Mass balance.** Each step emits a `StepWitness` for B3 F-11. An over-tolerance residual is a study error (B3 F-4).

### 6.9 Decisions interface (DESIGN; B4)

- B4 consumes `StandBeliefRef` → `RegimeColumn` with yield-by-product projections paired on r, and `StemProfileRef` → bucking DAG (`B4…md:195, 202, 288`).
- A `RegimeContrast` is **certified** only when all four hold:
  1. `sign_mass ≥ 0.8` across W;
  2. its `mechanism_axes` are each varied by ≥ 2 members;
  3. it spans ≥ 2 lineages on those axes (INV-B2-5);
  4. every response card it depends on has a band whose ends give the same sign.
- Otherwise it renders `indeterminate` with flip margins: the mortality multiplier k* (as in §3.7), the response-band endpoint, and the climate class.

### 6.10 Exploitation detectors B2 hands to B3 (DESIGN)

- `mortality-capture`: more than 60% [TARGET, to be calibrated on planted exploits] of a policy's gain over baseline comes from avoided modelled mortality, the least-constrained flux (§3.7).
- `validity-edge`: the policy drives stands into the outer 10% of a member's validity box (for example, planting density beyond the fit range) or outside it, and the members disagree there.
- `treatment-response-sensitive`: the gain changes sign across a response card's band (complements B3 §6.10).
- `partial-cycle-sensitive`: the gain depends on event timing within a 5-year member period.
- `lineage-monoculture`: the gain is certified by members of only one lineage.
- **Planted exploit for GATE-GYM-FAM-01 (B3).** Give the actor's model a binary plantation dummy (the FVS-SN form, `sn/dgf.f:328`) while truth has a density-dependent response. An in-model winner that plants at extreme densities must lose under truth, and `validity-edge` or `treatment-response-sensitive` must fire.

### 6.11 Invariants (each a test)

- **INV-B2-1.** A tree list is never authority. Regenerating from `(EvidenceCut, SpecHash, seed)` reproduces its digest bit-for-bit across x86_64-linux and aarch64-darwin. This is BitwisePortable (E039) via det math (B1 lift), with f32 storage and f64 accumulation in fixed order.
- **INV-B2-2.** Every step returns a `StepWitness`. |residual| ≤ 1e-6 relative per product class, or the step is refused (B3 F-4, F-11; E211).
- **INV-B2-3.** Paired contrasts join on r. Independent sampling of two regimes is refused (`Refused(SupportMismatch)` analogue, E024 G-SUPPORT).
- **INV-B2-4.** A member outside its validity box contributes no draw. If all members of an axis are outside, the result is `Refused(NoClaimInDomain)`, never extrapolation.
- **INV-B2-5 (lineage diversity).** A decision-facing level beyond H_cal, or a certified contrast, spans ≥ 2 lineages on each mechanism axis it uses. Otherwise it renders `indeterminate`.
- **INV-B2-6.** A response card taken from a stand-level model is disaggregated onto records only if the aggregate response of the disaggregated list matches the card's stand-level response within its band (a property test).
- **INV-B2-7.** Synthetic observation generation and real-data likelihood use one `ObservationOperator` spec (digest-checked).
- **INV-B2-8.** FIA covariates are taken at grids coarser than the fuzz radius (≥ 2 km aggregation; E253). Swapped private plots get county-level covariates only. Plot matching to lidar or NAIP is refused (E278; B1 INV-LB-4).
- **INV-B2-9.** No unlabelled board feet. FVS `BdFt` is imported only with a declared log rule. Otherwise volume is recomputed from bucked logs under typed rules (B1).
- **INV-B2-10.** A contrast's `mechanism_axes` are derived from its flux decomposition, never declared by the caller.
- **INV-B2-11.** Treatment responses are applied before mortality, and the order is recorded on the claim.
- **INV-B2-12.** The FVS binary and its outputs never enter a Cargo graph. Oracle fixtures are never regenerated from FrankenForestry output (E042).

### 6.12 Cost (Fermi; inputs labelled)

| Item | Inputs | Result |
|---|---|---|
| Kernel, growth | X-B2-1: 8.8–9.4 ns per tree-cycle (synthetic FVS-SN form); TARGET 100 ns per record-year with stand aggregation | — |
| FS-1 world-arm (one world, one regime) | 2,500 stands [U] × 200 records [DESIGN] × 30 years × 100 ns | 1.5 s single-thread |
| FS-1 belief (64 world draws, one regime) | × 64 | 96 s single-thread; 2.7 s on 36 cores (X-B2-3 §3) |
| FS-1 confirmation request (B3 shape) | 80 worlds × 5 classes × 2 arms | 1,200 s single-thread; 33 s on 36 cores, plus bucking 33 s (X-B2-5 §6) |
| B5 wedge request | 25 stands, same shape | 12 s single-thread (B5's 10–50 µs per stand-year, `B5…md:300`) |
| Memory | 32 B per record [DESIGN] | 0.95 GiB per 64-member FS-1 world; 19 GiB for FS-3 at 2M ac; pixel unit 172 GiB (X-B2-3 §5) |
| Runtime grain | B1 INV-CX-3 and B5: one region task per world or replicate, synchronous stand loops inside | Spawn overhead < 0.5% (`B5…md:301`, E113–E114) |

### 6.13 Bets (each with a falsifier and a milestone)

- **BET-B2-1 (M2).** M-FVS-SN reaches parity with the pinned FVS-SN. *Falsifier:* GATE-GROW-ORACLE-01 fails after two remediation cycles (→ KILL-B2-LIFT).
- **BET-B2-2 (M3).** At least 3 of FS-1's 5 treatment responses (fertilize N+P, herbicide, site prep, genetics, planting density) have a citable public quantitative source with a validity box. *Falsifier:* fewer than 3 by M3. Those treatments then stay Elicited bands, their contrasts render Indeterminate, and B3 runs them only as `TreatmentResponse` classes.
- **BET-B2-3 (M6).** Untreated-axis weights move on FIA time-split data (GATE-GROW-FAMILY-01).
- **BET-B2-4 (M6).** Scale-ticket reconciliation recovers a planted cruise bias when a separating measurement exists, and refuses when it does not (GATE-RECON-01).
- **BET-B2-5 (M12).** Top regime contrasts are certified for ≥ 88% of stand types (GATE-GROW-CONTRAST-01).
- **BET-B2-6 (M18).** FS-2 adds members and cards with no change to `TreeRecords`, `BeliefSpec` or `RegimeContrast`. This is shared with B5 BET-B5-4 (`B5…md:343`). *Falsifier:* a schema migration that breaks FS-1 replay digests.

### 6.14 Gates and kill criteria (arithmetic stated up front; one claim type per gate, E042)

| Gate | Claim type | Milestone | Rule | Arithmetic (exact binomial or normal; X-B2-4, X-B2-5) |
|---|---|---|---|---|
| GATE-GROW-ORACLE-01 | Parity | M2 | M-FVS-SN vs pinned FVS-SN on snt01 runs 0–2 plus 50 synthetic planted-loblolly stands; `NOTRIPLE`, random error off, responses off. Per cycle, stand TPA, BA and TCuFt within 0.5%; per record DBH within 0.02 in over 10 cycles | Deterministic. The tolerance exists because FVS computes in default single-precision `REAL` (`sn/dgf.f:129-134`) while the lift uses f64 det math, so bitwise parity is impossible |
| GATE-GROW-RECOVER-01 | Known answer | M2 | Data simulated from M-FVS-SN on FIA's design; 100 replicate datasets; PASS if ≥ 90 have each target coefficient within 2 SE | P(PASS \| calibrated, p = 0.954) = 0.994; P(PASS \| p = 0.85) = 0.099; P(PASS \| p = 0.80) = 0.006 |
| GATE-SBC-01 | Known answer | M3 | Simulation-based calibration of stand assimilation: 1,000 planted stands × 10 quantities; rank uniformity by χ² at α = 0.01/10 per quantity | Family-wise false fail ≤ 1% by construction |
| GATE-COST-01 | Performance | M3 | ≤ 100 ns per record-year including stand aggregation on the reference host; FS-1 confirmation request ≤ 120 s on 36 cores | X-B2-5 §6: 66 s at ideal scaling |
| GATE-GROW-HOLDOUT-01 | Reconciliation (real data) | M6 | Time-split FIA planted loblolly, Gulf South; n_eff ≥ 200 pairs; 80% interval coverage in [0.72, 0.88] | P(pass \| 0.80) = 0.996; P(pass \| 0.65) = 0.021; P(pass \| 0.95) < 0.001; at the band edges (0.72, 0.88) ≈ 0.53 by construction. n_eff = 200 needs ≈ 380 pairs in ≥ 38 counties at 10 per county and ICC 0.1 [U] |
| GATE-GROW-FAMILY-01 | Reconciliation (real data) | M6 | After the time-split update, ESS/N ≤ 0.5 on at least one untreated axis | Weight movement needs 150–1,139 pairs at δ = 10% (X-B2-5 §2); inconclusive at δ = 5% and wedge scale |
| GATE-RECON-01 | Known answer (sealed worlds) | M6 | Recover a planted +8% cruise bias within ±3% from 40 harvested stands with re-cruise; **and** output `Refused(NonIdentifiable)` when a growth bias is also planted and no separating measurement exists | P = 0.961 at n = 40 (0.856 at n = 20); 40 FS-1 stands ≈ 0.45 years of final harvests |
| GATE-GROW-CONTRAST-01 | Reconciliation across family (synthetic plus real-calibrated) | M12 | m = 100 stand types; certified-sign share; PASS ≥ 0.88, KILL < 0.75 | P(PASS \| 0.90) = 0.80; P(PASS \| 0.80) = 0.025; P(KILL \| 0.70) = 0.84; P(KILL \| 0.85) = 0.003. The rejected 0.90 threshold was a coin flip at a = 0.90 (0.62 at m = 50) |

| Kill | Trigger | Fallback (named in advance) |
|---|---|---|
| KILL-B2-LIFT | GATE-GROW-ORACLE-01 fails after 2 remediation cycles (M3) | FVS-SN stays only as an offline response-surface oracle (Transferred tables); M-FIA becomes the primary member |
| KILL-B2-COST | GATE-COST-01 measured > 1 µs per record-year (M4) | Diameter-class compression (H-C projection) inside confirmation worlds; tree lists only at stand tier and for bucking |
| KILL-B2-FAMILY | ESS/N > 0.8 on all untreated axes after GATE-GROW-FAMILY-01 (M6) | One member per axis with calibrated variance inflation. Families remain only as B3 misspecification classes, labelled "data do not discriminate" |
| KILL-FF-GROWTH (B5, adopted) | M-FIA fails to beat the null by ≥ 10% MAE on held-out planted loblolly (`B5…md:334`) | B5's fallback. **B2 defines the null:** age × site class × origin mean 5-year net cubic growth, from the same training cut |
| KILL-B2-CONTRAST | GATE-GROW-CONTRAST-01 < 0.75 (M12) | Regime claims render Indeterminate unless robust (B3 minimax, OPEN-G1); the product is flip-margin decision support (B5 KILL-FF-GYM fallback) |

### 6.15 OPEN items (fail-closed defaults)

- **OPEN-B2-1. FS-1 treatment-response sources.** *Default:* Elicited bands; contrasts dependent on them render Indeterminate; B3 flags `treatment-response-sensitive`.
- **OPEN-B2-2. FS-2 fertilization.** ORGANON's response is not wired in FVS-OC/OP (`organon/orgfert.f:6`), and the base model is INW-only (`base/ffert.f:117, 128`). *Default:* `Fertilize` on FS-2 renders Indeterminate until a card with a coastal Douglas-fir validity box exists.
- **OPEN-B2-3. Climate response over 30–60 years.** *Default:* no climate-conditioned level claim beyond H_cal. Climate enters only as a misspecification class and a flip margin.
- **OPEN-B2-4. Swapped private FIA plots** (E253). *Default:* county-level covariates (INV-B2-8).
- **OPEN-B2-5. The FVS-SN board-foot rule.** *Default:* refuse unlabelled `BdFt` (INV-B2-9).
- **OPEN-B2-6. BC data and licences** (BC ground plots, VDYP repo scope, TIPSY use policy; E259, E283, E286). *Default:* VRI is a Derived prior; M-FIA-BC fit to OGL-BC plots; TIPSY and VDYP only as External Oracle, never redistributed.
- **OPEN-B2-7. EnSRF analogue** (`B1…md:274, 412`). *Default:* not built in phase A; particle reweighting only.
- **OPEN-B2-8. Within-stand spatial structure** (variable retention, cable corridors, riparian strips; FS-2). *Default:* split stands into Landbase sub-units (B1); no distance-dependent model.
- **OPEN-B2-9. Lidar individual-tree detection.** *Default:* area-based approach only at QL2.
- **OPEN-B2-10. Book-inventory projection policy for depletion** (FS-3; B4, B7, FA). *Default:* `Projected{P50}` with the distribution reachable. It is refused as disclosure-grade (E024 G-DISC) without a calibration record at the reporting horizon.
- **OPEN-B2-11. 5-year-fit members vs annual epochs.** *Default:* 5-year member periods with a flagged `PartialCycle` approximation; `partial-cycle-sensitive` detector on.

## 7. Flagship check

- **FS-1 (loblolly, 100,000 ac).**
  - Thinning, final-harvest timing and merchandising rest on tree lists, the mortality and maximum-density axes, NVEL R8 taper and B4 bucking. Untreated growth and mortality have FVS-SN plus FIADB.
  - Site prep, density, genetics, herbicide and fertilization rest on response cards that are not yet sourced (OPEN-B2-1, BET-B2-2). This is FS-1's weakest link, and the gym must say so.
  - Carbon option: biomass and carbon projections from `DRYBIO_*`/`CARBON_*`-consistent allometry [U], with B1's matdb carbon-fraction card. B6 owns the counterfactual.
  - The confirmation request costs 33 s of growth plus 33 s of bucking on 36 cores (§6.12).
- **FS-2 (DF–WH, PNW and coastal BC).**
  - Members: M-FVS-PN/WC and M-ORG. `pn/`, `wc/`, `oc/`, `op/` and `organon/` all exist at `5315d09e` (X-B2-6). Lifting ORGANON follows the same parity pattern.
  - Fertilization is OPEN-B2-2. Export-log grades lean on ORGANON's wood-quality routine [U] (`organon/woodqual.f`).
  - FIA West remeasures about every 10 years (E252), so family weights move about half as fast per calendar year.
  - Steep-ground and riparian units are Landbase sub-units (OPEN-B2-8). Windthrow and fire act through B6's `ffor-damage` on record height, crown ratio and bark.
  - **BC:** VRI attributes are projected, not remeasured (E259), so they are evidence class Derived. FVS-BC is unmaintained (E286). RESULTS regeneration reports are evidence for B6 obligations.
- **FS-3 (company).**
  - Each region carries its own family. Company totals join on r, so correlated model error is not diversified away by summing stands or regions.
  - Depletion needs `Projected` inventory (OPEN-B2-10).
  - The diligence question "How does modeled growth compare with remeasurement?" (E241) is answered by each region's GATE-GROW-HOLDOUT-01 record.
  - Acquisition cruises are `BuyEvidence` (B3), valued by decision change.

**Falsifier (b) re-check for B2's decisive quantities.**

| Quantity | Published quantitative model | Free calibration data | Status |
|---|---|---|---|
| Untreated loblolly growth and mortality | FVS-SN (public domain, `license.txt`) | FIADB remeasurement pairs (E252; X-B2-7) | **Yes** |
| Untreated DF–WH growth and mortality | FVS-PN/WC; ORGANON in FVS | FIADB West, ~10-year cycles | **Yes** (slower) |
| BC growth | VDYP/TIPSY (use policy); FVS-BC unmaintained | BC ground plots, OGL-BC [DIGEST] | Partial |
| Intensive-management response (N+P, herbicide, genetics, density), loblolly | Cooperative equations [U]; FVS-SN binary dummy only | **None free**: cooperative data member-only (R6:274 [DIGEST]); FIA codes only | **Fires locally** → OPEN-B2-1 |
| Douglas-fir fertilization | ORGANON model [U]; FVS base model INW-only | Cooperative member-only [U] | **Fires locally** → OPEN-B2-2 |
| Taper and volume | NVEL (in FVS) | FIADB upper-stem diameters | **Yes** |
| Defect and log grade | Partial [U] | FIA cull and damage fields | Partial |
| Climate response, 30–60 years | Climate-FVS source (`clim/`), 3-PG | Climate data free; response not validatable in program | Indeterminate by design → OPEN-B2-3 |
| Removed volume | — | Owner scale tickets (private); TPO aggregate only (E261) | Owner data |

The question-level falsifier (b) still does not fire, because untreated growth has both a model and free data in both regions. It fires for **treatment response**, which is exactly where agents will look for gains. B2 represents that gap rather than filling it.

## 8. Plan-ready summary

- **Unit of state.** The stand is the unit of support, management and claims. The authority is the evidence ledger plus a hash-addressed `BeliefSpec`. The tree-record SoA per stand per (r, j) is a regenerable projection (Strata L4 pattern). Stand tables, yield by product, carbon, fuels and cell attributes are projections.
- **Realizations.** W = 64 world draws are shared by every stand in a wood-basket world: family member per axis, parameters, common-mode biases. R_s = 8 tree-list realizations per stand. Rationale: at ownership scale, common mode is 99.9% of the variance at a 5% bias (X-B2-5).
- **Growth family.** Axes: DiameterGrowth, HeightGrowth, BackgroundMortality, MaxDensity, Ingrowth, Response(SitePrep | Herbicide | FertilizeNP | Genetics | PlantingDensity | Thin | Prune) and Climate. Members carry a lineage (FVS, FIA refit, trial, process physiology, elicited), a validity box and an evidence class.
- **Members.** M-FVS-SN (lift, M2), M-FIA (M3), 3-PG-lite modifier (later); FS-2 adds M-FVS-PN/WC and M-ORG.
- **Postures.** FVS is an **Oracle** at `5315d09e`, public domain (`license.txt:3-7`): a Linux build outside every Cargo graph that generates parity fixtures. It is not the engine: FVS-SN has one binary plantation dummy (`sn/dgf.f:178-179, 328, 982`), a rate-independent INW fertilizer model (`base/ffert.f:110-167`), and Climate and ORGANON stubbed (`bin/FVSsn_sourceList.txt:166, 172`). r3PG is not used (GPL); 3-PG-lite is clean-room.
- **Crates (`fforest-`).**
  - `-stand` (K, 8k, M0): records, `StandState`, `StemProfile`, `StepWitness`, projections.
  - `-grow` (K, 12k, M0): `GrowthModel` trait, axes, members, response cards, validity.
  - `-belief` (K+E, 9k, M2): `EvidenceCut`, `BeliefSpec`, `RealizationSetId`, `ObservationOperator`, particle updates, `RegimeContrast`.
  - `-fit` (ingest, 7k, M1): FIADB pairs, time-split, fsci fits, recovery tests, weight updates → cards.
  - FVS oracle: 0 LOC in graph.
- **Types exported to siblings.** B4 gets `StandBeliefRef`, `StemProfileRef`, yield-by-product projections paired on r and `RegimeContrast`. B3 gets `GrowthFamilyId` (→ `MisspecKind::GrowthFamily`, `TreatmentResponse`, `Climate`), sealed members, `ObservationOperator`s and `StepWitness`. B6 gets `RealizationSetId` and records for `ffor-damage`. B7 gets forecasts to register: lot volume by product (resolved by scale tickets), FIA region panels, owner permanent plots.
- **Decision rule.** A contrast is certified only if: its sign mass is ≥ 0.8; its mechanism axes, derived from the flux decomposition, are each varied; it spans ≥ 2 lineages; and its response bands agree in sign. Otherwise it renders `indeterminate` with flip margins (mortality k*, band endpoint, climate class).
- **Invariants.** INV-B2-1 regeneration bit-for-bit (BitwisePortable); -2 conservation witness every step; -3 join on r; -4 no extrapolation outside validity; -5 lineage diversity; -6 disaggregated cards match the stand response; -7 one operator for simulate and likelihood; -8 FIA covariates coarser than the fuzz, swaps county-only; -9 no unlabelled board feet; -10 mechanism axes derived, not declared; -11 response before mortality; -12 the FVS binary never enters a graph and fixtures are never regenerated.
- **Assimilation.** Cruise, lidar area-based metrics, harvester stems and TreeMap update stand particles. FIA time-split pairs update untreated axes only. Scale tickets update biases only with a separating measurement, else `Refused(NonIdentifiable)`. FS-1 produces about 89 harvest reconciliations per year.
- **Detectors handed to B3.** `mortality-capture`, `validity-edge`, `treatment-response-sensitive`, `partial-cycle-sensitive`, `lineage-monoculture`. Planted exploit: a binary plantation dummy in the actor's model vs a density-dependent response in truth.
- **Cost.** FS-1 confirmation request is 1.2e10 record-years: 33 s growth plus 33 s bucking on 36 cores at 100 ns per record-year and 2 µs per stem. Measured kernel: 8.8–9.4 ns (synthetic). Memory 0.95 GiB per world.
- **Gates.**
  - GATE-GROW-ORACLE-01 (M2, parity within 0.5% stand, 0.02 in DBH).
  - GATE-GROW-RECOVER-01 (M2): ≥ 90/100 within 2 SE; P(pass) = 0.994 calibrated, 0.099 at 0.85.
  - GATE-SBC-01 (M3, α = 0.01 family-wise).
  - GATE-COST-01 (M3, ≤ 100 ns per record-year, ≤ 120 s per FS-1 request).
  - GATE-GROW-HOLDOUT-01 (M6): n_eff ≥ 200, band [0.72, 0.88]; P(pass) = 0.996 at 0.80, 0.021 at 0.65.
  - GATE-GROW-FAMILY-01 (M6, ESS/N ≤ 0.5 on one untreated axis).
  - GATE-RECON-01 (M6): ±3% at n = 40, P = 0.961, plus the NonIdentifiable refusal.
  - GATE-GROW-CONTRAST-01 (M12): PASS ≥ 0.88, KILL < 0.75, m = 100; P(PASS \| 0.90) = 0.80, P(KILL \| 0.70) = 0.84.
- **Kills.**
  - KILL-B2-LIFT (M3) → FVS response surfaces plus M-FIA.
  - KILL-B2-COST (M4) → diameter-class compression in the confirmation lane.
  - KILL-B2-FAMILY (M6) → single member plus inflation, families kept only as gym classes.
  - KILL-FF-GROWTH (B5, M6; B2 defines the null).
  - KILL-B2-CONTRAST (M12) → flip-margin decision support.
- **Bets.** BET-B2-1 lift parity (M2); -2 ≥ 3 of 5 FS-1 responses sourced (M3); -3 weights move (M6); -4 reconciliation identifiability (M6); -5 contrasts certified (M12); -6 FS-2 needs no schema change (M18).
- **OPEN (fail-closed).**
  - B2-1 FS-1 responses → Elicited bands, Indeterminate.
  - B2-2 FS-2 fertilization → Indeterminate.
  - B2-3 climate beyond H_cal → no level claim.
  - B2-4 FIA swaps → county covariates.
  - B2-5 FVS BdFt rule → refuse.
  - B2-6 BC licences → External Oracle only.
  - B2-7 EnSRF → not built.
  - B2-8 within-stand structure → Landbase sub-units.
  - B2-9 lidar ITD → area-based only.
  - B2-10 book inventory → `Projected{P50}`, not disclosure-grade.
  - B2-11 partial cycles → flagged approximation.
- **Falsifier (b), B2 domain.** Untreated growth has model plus free data in both regions. Intensive-management response has no free calibration data (FS-1 and FS-2). The 30–60-year climate response is Indeterminate by design.
- **Corrections and integration notes for the plan author.**
  - The FVS licence question in E286 is closed: public domain, with third-party components excepted (`license.txt:14-20`).
  - The FIA DataMart CSV endpoint works (MOR recorded only a JS-rendered page).
  - B3's `ffor-` prefix should read `fforest-` (B1).
  - B5's `ffor-growth` maps to `fforest-stand` + `fforest-grow` (M0) and `fforest-belief` (M2).
