RESULT_STATUS: MATERIAL_INCREMENT

# P02-SB-long-horizon-calibration — Statistical / Bayesian operator

Run `20261127T233000Z`. Assignment `P02-SB-long-horizon-calibration`. Final. Inputs read:
`SHARED_INTEGRITY_BLOCK.md`, `PROMPT2_OPERATOR.md`, and the Statistical / Bayesian section of `OPERATOR_ADDENDA.md`.
No other raw outputs, `planning/brenner/analyses/` or `planning/idea_wizard/` were read.

Bottom line:
- **Resolvable within 24 months:**
  - fast lanes: sale-level public auctions, TTPT, LDAF quarterly, PPI, SEC quarterly;
  - FIA plot remeasurement, with timing caveats;
  - one annual outcome each from LANDFIRE disturbance, NBAC and LDAF severance volumes.
- **Not resolvable within 24 months:** MTBS whole fire years.
- **Not resolvable in program time:** 30-year yield and catastrophe frequency.
- **Not resolvable observationally at any horizon:** LEV/rotation value and carbon additionality.
- **Key power figure:** fixed-n needs n = 6.18/δ², so δ = 0.2 needs 155 independent resolutions (about 325
  anytime-valid). Aggregate price series reach only n_eff ≈ 12-50 by 24 months, an MDE of δ ≈ 0.35-0.72.

## WHAT I CHECKED

Local sources (read-only):
- `MOR_CASE.md` :25-57 (Decision Contract), :97-217 (Part A; forecast-ledger rows E027 register-before-resolve, E028 scoring
  and Coverage monitor, E030 QuadTemporalStamp, E070 gate power repairs, E087-E089 robotics lanes and alpha spending,
  E093 chemistry sealed registry), :344-499 (Part C), :513-545 (AS-05, PU-3, PU-5).
- `planning/research/R6_free_public_forest_data_us_canada.md` :1-35, :47-92, :132-182, :208-246, :351-362, :461-527.

Web checks (11 of the 12 allowed; generic queries, no project information sent):
1. `apps.fs.usda.gov/fiadb-api/fullreport/parameters/evalgrp` -> "evalgrp not found" (no data; API revision v2.1.7, 2026-07-30).
2. `apps.fs.usda.gov/fia/datamart/CSV/GA_POP_EVAL.csv` -> Georgia POP_EVAL table, 120 rows, saved as
   `repro/dl_fia/GA_POP_EVAL.csv` (sha256 `f949456d...f094`) and parsed with `python3 -I` (output quoted below).
3. `tfsweb.tamu.edu/TimberPriceTrends/` (two prompts on the same page) and the Jul-Aug 2026 eLibrary item page.
4. `www.ldaf.la.gov/land/forestry/forestry-reports`.
5. `www.mtbs.gov/` and `www.mtbs.gov/data-availability`.
6. `cwfis.cfs.nrcan.gc.ca/datamart` (title only) and one search on NBAC (result summary plus metadata file name).
7. One search on BC Timber Sales auction volumes.

Executions: `repro/p02_power.py` (stdlib only, fixed seeds; run `python3 -I repro/p02_power.py`), output in
`repro/p02_power_final.out` (sha256 `67a5fec6...2669`). An earlier `repro/p02_power.out` contains a duplicated
section 11 from an interactive run and is superseded; it was not deleted.

Not checked (each marked [U] where used): TTPT issue PDFs (product list, per-average counts), LDAF quarterly PDFs,
NBAC 2024/2025 releases, IDS release lag, BLS PPI and SEC filing deadlines (stated from standing knowledge), FIA lags
for any state other than Georgia, plot counts by INVYR, BCTS licence counts, WA DNR and BLM sale counts, any mill-event
registry.

## RESOLUTION-LANE TABLE

Timing is measured from the first registration date R. Counts assume R = 1 January (the FIA field season is the
calendar year) and the strict rule (outcome valid time entirely after R; mining INV-008, E027). "Avail." is the relaxed
rule: the outcome may predate R but must be unpublished at R (QuadTemporalStamp availability_time, E030). V = verified
in this pass, P = partly verified, D = DIGEST (R6) only, U = unverified.

| Lane | Estimand (support) | Source, cadence | First-release lag | Revisions | Frame / confidentiality | Resolved by 6 / 12 / 24 mo (strict) |
|---|---|---|---|---|---|---|
| FIA state evaluation | State GRM: average annual net growth, mortality, removals (state x evaluation window) | FIADB POP_EVAL, annual per state (V, Georgia) | 6.8-14.4 mo after INVYR year end, median 12.8 (V, Georgia, n=12) | Yes: prior evaluations re-modified 2023-11-03 and 2025-02-12 (V) | Probability sample; GRM window 2011-2020 -> 2016-2025 in GA 2025 (V) | 0 / 0 / ~0.42 chance of 1 per state |
| FIA plot remeasurement | Per-plot periodic annual growth, mortality, removal (plot x remeasurement interval of 5-10 yr) | FIADB tree/plot tables, same release | as above | as above | Tree data public; coordinates perturbed or swapped (D, E253), so covariates are degraded, not outcomes | 0 / 0 / ~0.42 chance of one INVYR; avail. rule: INVYR year(R)-1 at R+7-14 mo |
| TTPT | East Texas volume-weighted average stumpage by product (region x 2 months) | Bimonthly PDF + annual (V) | >27 and <=88 days (one issue, V) | U | Up to 60 cooperators; volume-weighted (V); products and per-average n not on page (U) | 1-2 / 4-5 / 10-11 periods |
| LDAF quarterly | Louisiana stumpage at first point of sale by product (state x quarter) | Quarterly (V) | >58 and <=150 days (V, one quarter) | U | Bid and negotiated sales; excludes intra/inter-company and long-term contracts (V) | 0-1 / 2-3 / 6-7 quarters |
| LDAF annual severance | Volumes severed by parish and species (parish x year) | Annual "Timber and Pulpwood" report, from Dept. of Revenue compilations (V) | <=~11 mo (2025 report visible 2026-11; V) | U | Tax-reported severance | 0 / 0 / 1 year |
| LANDFIRE disturbance | Annual disturbance area by type (30 m x year) | Annual; Dist25 released 2026-09-30 (V, E287) | ~9 mo | Preliminary releases precede final (V, E287) | Composite of other sources (U) | 0 / 0 / 1 year |
| MTBS | Burned area and severity, fires >=1,000 ac West / >=500 ac East, wildfire and prescribed (V) | Quarterly releases Feb/May/Aug/Nov (V) | Fire years 2023-2025 still being mapped; 2023-2024 targeted to finish by end FY2026, so ~21-33 mo for a whole year (V) | Partial years fill in over releases | Size-truncated; order of mapping not random (U) | 0 / 0 / 0 whole years |
| NBAC (Canada) | Annual burned area (national composite x year) | Annual, built the year after the fires (P) | ~5 mo (v8.4 "1972-2023" dated 2024-05-30; P) | U | Best-available-source composite; ~+/-9.7% CI (P, search summary) | 0 / 0 / 1 year |
| IDS aerial survey | Damage polygons by agent (survey extent x year) | Annual (D) | U | U | Coverage collapsed in 2025 (D, E270); "no polygon is not no damage" | resolvable only inside the survey extent |
| Public timber auctions | Winning bid per licence/sale, plus P(no sale) | BCTS per-licence quarterly reports (V); WA DNR monthly (D); BLM O&C monthly (D); Idaho IDL monthly (D) | Days to weeks (U) | U | Public timber only; upset price censors unsold sales | O(10^2) / O(10^2-10^3) / O(10^3) sales (derived, U) |
| PPI WPU0811 | US softwood lumber PPI (nation x month) | Monthly (D, continues) | ~2-3 weeks (U) | Revised at +4 mo (U) | Index, not $/MBF | 5 / 11 / 23 months |
| SEC/SEDAR filings | Realized log price, fee harvest volume by segment (company-region x quarter) | Quarterly (D, E265) | 10-Q 40-45 days, 10-K 60-90 days (U) | Segment restatements after M&A (D) | Few issuers | 1 / 3 / 7 quarters |
| Mill openings/closures | Binary: announcement of closure/curtailment/opening by date | No canonical free registry (D, E262) | Announcement date | Definitions shift (announced vs implemented; E192) | No frame; FRS keeps closed mills (D) | events only; O(10^1)/yr (U) |

## POWER ARITHMETIC (from `repro/p02_power_final.out`)

Setting: forecaster F and a baseline B are registered at the same time with the same information set. For each
resolved question i, d_i = S(B,i) - S(F,i) under a proper score registered beforehand (CRPS for continuous quantities,
interval score for quantile bands, Brier for events). δ = E[d]/SD[d] is the standardized skill margin per independent
resolution. δ is swept. **No value of δ for real forest forecasters is claimed.**

1. Fixed-n paired test, one-sided α = 0.05, power 0.80: n = (1.645 + 0.842)^2 / δ^2 = 6.18 / δ^2.
   δ = 0.1 -> 619; 0.2 -> 155; 0.3 -> 69; 0.5 -> 25.
2. Anytime-valid normal-mixture e-process (Ville threshold 1/α = 20; 1,500-4,000 Monte Carlo paths): n for 80% power is
   about 2.1-2.3 times fixed-n. δ = 0.1 -> ~1,300; 0.2 -> ~325; 0.3 -> ~143; 0.5 -> ~55.
3. Minimum detectable δ at fixed n: n = 12 -> ~0.72; 20 -> 0.56; 50 -> 0.35; 100 -> 0.25; 400 -> 0.12; 1,000 -> 0.08.
4. Correlation: with m equicorrelated questions per period, n_eff = periods x m / (1 + (m-1)ρ). TTPT with an assumed
   5 products [U]: by 6/12/24 months n_eff = 5/20/50 at ρ = 0, 1.7/6.7/16.7 at ρ = 0.5, 1.2/4.8/11.9 at ρ = 0.8.
   MDE at 24 months is 0.35-0.72. LDAF: 0/10/30 down to 0/2.4/7.1, so the 24-month MDE is 0.45-0.93. PPI: 5/11/23,
   with a 24-month MDE of 0.52.
5. Calibration is easier to test than skill. Exact binomial test, one-sided α = 0.05:
   - nominal 80% coverage, true 58%: power 0.21 at n = 6, 0.39 at 12, 0.74 at 24, 0.89 at 36;
   - nominal 80%, true 70%: power 0.27 at 24, 0.55 at 60, 0.81 at 120;
   - nominal 90%, true 80%: power 0.34 at 24, 0.90 at 120.
   This is an independent fixed-n check of the mining plan's monthly Coverage monitor ("about 2 years (26 months)" to
   alarm at 80% -> ~58%; E028). The two methods agree on order of magnitude.
6. Multiple submissions: under α_i = α/[i(i+1)] (robotics, E088), fixed-n inflates 1.27x at i = 1, 2.31x at i = 5,
   2.80x at i = 10 and 3.97x at i = 50. At δ = 0.3, the 10th submission needs 194 independent resolutions even before
   the anytime-valid cost.
7. Binary events (mill closures). For a calibrated forecaster against climatology, δ = 0.046-0.26 across base rates of
   5-20% and AUC 0.65-0.85, so n80 = 92-2,862 questions.
8. Catastrophe frequency, testing a rate ratio of 2: about 9 expected events are needed under H0 (18 under H1). For a
   1%/yr event that is 901 independent unit-years, or 450 independent units over 2 years. For 0.2%/yr it is 4,504
   unit-years.
9. FIA moving window. With k equal panels and state sampling error σ, the surprise at resolution has
   SD = σ/√k, a single panel has SE = σ√k, and a true 5% shift in the new panel moves the published estimate by 5%/k.
   - σ = 5%, k = 10: surprise SD 1.6%, new-panel SE 15.8%, true-shift footprint 0.5%;
   - σ = 5%, k = 5: 2.2%, 11.2% and 1.0%.
   σ values are a sweep [U]. The cheapest check is the sampling error EVALIDator reports for Georgia removals.

## CANDIDATE CLAIMS

### P02-C01: FIA publication lag and the strict-rule timing trap
- Type: observation (lag) + deductive (window consequence).
- Statement:
  - Georgia's FIA evaluations were created 6.8-14.4 months after the end of their inventory year (median 12.8;
    INVYR 2014-2025, n = 12).
  - Take a registry whose first registration is at R and which applies strict register-before-resolve (all
    measurements after R). It resolves FIA plots measured in year(R) only after R + 19-26 months when R is 1 January,
    and later when R falls later in the year.
  - In 5 of the 12 Georgia years, the lag was short enough to resolve inside 24 months.
  - Under the availability-time rule (register before an already-measured INVYR is published), resolution comes at
    R + 7-14 months.
- Scope: Georgia only. CREATED_DATE is treated as a lower bound on public availability [assumption].
- Evidence: `repro/dl_fia/GA_POP_EVAL.csv` (fetched 2026-11-27), parsed rows `GEORGIA 2014` ... `GEORGIA 2025`
  (e.g. "GEORGIA 2025: 2016-2025: CURRENT AREA, CURRENT VOLUME", CREATED_DATE 2026-07-27); lag table in
  `repro/p02_power_final.out` §8 and §11.
- Inference: lag = CREATED_DATE − 31 Dec of END_INVYR.
- Assumptions: other states have similar lags; the 2026 restructuring (E269) does not lengthen them.
- Alternative/defeater: the public DataMart release could precede CREATED_DATE. That is implausible, since a row
  cannot be served before it exists. The release could also follow CREATED_DATE, which would make lags longer and
  strengthen the claim. A shortening trend (2024: 11.1 months; 2025: 6.8 months) would weaken the trap.
- Reversal condition: FIA lags for ≥5 other states, measured the same way, have a median ≤ 9 months; or FIA publishes
  a release calendar with shorter lags.
- Materiality: HIGH. It decides whether the growth engine meets any real-world resolution inside a 24-month program
  window, and it forces a choice between strict and availability-time registration.
- Uncertainty: one state; 12 years; reorganization risk not observable yet.

### P02-C02: Published FIA state GRM estimates are wide moving windows, so annual changes carry little new signal
- Type: observation + deductive.
- Statement:
  - The Georgia 2025 GRM evaluation spans time-1 2011-2020 to time-2 2016-2025.
  - The current-area window has widened from 5 years (2015 evaluation: 2011-2015) to 10 years (2025 evaluation:
    2016-2025), through 6, 7, 8, 8 and 9 years for the 2020-2024 evaluations.
  - With a k-panel window, a forecaster who knows the published panels faces a resolution surprise of only σ/√k.
  - A true 5% change in the newly measured panel moves the published estimate by 5%/k, about 0.5% at k = 10.
  - A persistence-plus-panel-arithmetic baseline will therefore be very hard to beat. A "win" on state GRM estimates
    mostly measures sampling noise, not foresight about harvest or mortality dynamics.
- Scope: state-level design-based estimates. The equal-weight panel model approximates post-stratified estimators.
- Evidence: GA_POP_EVAL rows `GEORGIA 2015: 2011-2015`, `GEORGIA 2020: 2015-2020` ... `GEORGIA 2025: 2016-2025`;
  `GEORGIA 2025: 2011-2020 to 2016-2025: AREA CHANGE, GROWTH, REMOVALS, MORTALITY`; DIGEST E254 ("Removals are
  remeasurement-based … harvest is not observed directly").
- Assumptions: panels are roughly equal in size; σ is in the range 3-10% [U].
- Alternative/defeater: if FIA moved to unequal panel weights or model-based annual estimators, the new panel's
  weight could exceed 1/k. None was seen (ESTN_METHOD = "Post-Stratification").
- Reversal condition: EVALIDator shows year-on-year changes in state removals much larger than σ/√k, beyond what
  the window shift explains.
- Materiality: HIGH for the gym's real-world lane. State FIA totals should be a calibration and monitoring target, not
  a skill gate.
- Uncertainty: σ not retrieved.

### P02-C03: FIA values are revised retroactively, so resolution and hindcasts need pinned snapshots
- Type: observation + recommendation.
- Statement:
  - Georgia evaluations from 1997-2021 carry MODIFIED_DATE 2023-11-03, and GRM evaluations from 2014-2023 carry
    2025-02-12. Previously published estimates have therefore been re-modified after first release.
  - A registry must resolve against a hashed FIADB snapshot taken at first publication of the target EVALID, and must
    record later revisions as separate events.
  - Any hindcast lane must use locally archived vintages, because current DataMart rows do not reproduce what was known
    then.
- Evidence: GA_POP_EVAL MODIFIED_DATE column (parsed output above); R6 §5 "Freeze vintages … Mirror at-risk federal
  series now".
- Assumptions: a modified POP_EVAL row implies changed estimates. The cause (for example a change in volume and
  biomass equations) is [U].
- Alternative/defeater: the modifications could be metadata-only. The cheapest check is to compare one EVALIDator
  estimate from an archived snapshot with the current one.
- Reversal condition: the archived and current estimates for a pre-2023 EVALID are identical.
- Materiality: MEDIUM-HIGH. Without this rule a known-at violation enters every FIA-based score (Statistical addendum).

### P02-C04: The FIA plot remeasurement lane has high n, but it measures projection skill, not foresight
- Type: design_option.
- Statement:
  - Estimand: per-plot periodic annual net growth, mortality and removals (ft³ or biomass per acre per year) for every
    plot due for remeasurement. Each forecast is registered before the plot's time-2 measurement date (strict) or
    before publication (availability rule).
  - Resolution comes from the first publication of that INVYR (hashed snapshot).
  - Tree and plot measurements are public. The perturbed or swapped coordinates (E253) degrade covariates, not
    outcomes.
  - Size: n is O(10²) forested plots per state-year. Design arithmetic for Georgia gives about 400-800 [U].
  - Power: with a design effect of about 2 for county clustering, n_eff per state-year is about 200-400, so the MDE is
    δ ≈ 0.12-0.18. A Southern multi-state pool reaches δ < 0.1.
  - Timing, not n, is the binding constraint (C01).
  - Most of each 5-10-year growth interval precedes R, so the lane certifies projection skill on unpublished
    remeasurements. It does not certify foresight, and it does not certify 30-year yield.
- Evidence: E252-E254 (DIGEST), E278 (confidentiality hazard); C01 and C02; power §1-§3.
- Assumptions: about 1 plot per 6,000 acres (DIGEST E252); Georgia forest area is about 24-25 M acres [U]; FIA field
  visits continue.
- Alternative/defeater:
  - Selection: the plots actually visited may not be random, especially as the window lengthens (C12) or under
    nonresponse. Register every due plot, report the resolution rate, and run a sensitivity analysis.
  - Leakage: someone could match fuzzed plots to lidar or NAIP to recover locations. That is both a confidentiality
    hazard (E278) and a gaming path, so it must be banned in the registry.
- Reversal condition: a count of GA_PLOT rows by INVYR shows fewer than 100 forested plots per year, or FIA
  remeasurement pauses.
- Materiality: HIGH. This is the only real-world lane that tests the growth engine (AS-01, PU-2) in program time.

### P02-C05: Southern stumpage series resolve fast, but within 24 months they detect only gross failures
- Type: observation (cadence) + deductive (power).
- Statement:
  - TTPT is bimonthly East Texas stumpage, volume-weighted from up to 60 cooperators. The newest issue, Jul-Aug 2026,
    was posted by 2026-11-27, and Sep-Oct was not, so the lag is between 27 and 88 days.
  - LDAF is quarterly. Q2 2026 was visible and Q3 was not, so the lag is between 58 and 150 days. LDAF excludes
    inter- and intra-company sales and long-term contracts.
  - Under the strict rule, the 24-month windows yield 10-11 TTPT periods and 6-7 LDAF quarters. That is n_eff ≈ 12-50
    for TTPT and 7-30 for LDAF, depending on cross-product ρ, with an MDE of δ ≈ 0.35-0.93.
  - They can detect gross miscalibration (80% → 58% coverage: power 0.74 at n = 24). They cannot certify modest skill
    over a persistence baseline.
- Evidence: web checks 3-4 (quoted above); E263, E289; power §1-§5.
- Assumptions:
  - 5 products per issue [U]. The TTPT page names no product categories, and the issue page carries only a summary.
  - The lag bounds come from one issue or quarter each.
- Alternative/defeater: if TTPT reports n per average and many more products, or if several states' series were
  pooled, n_eff would rise. The 2-month common-market shock keeps ρ high, so the gain is bounded.
- Reversal condition: TTPT PDFs show ≥15 weakly correlated product-region cells per issue.
- Materiality: MEDIUM. These series suit calibration monitors and regime alarms, not real-world skill gates.

### P02-C06: Whole-year disturbance outcomes resolve at about 17-21 months (LANDFIRE, NBAC); MTBS misses 24 months
- Type: observation.
- Statement:
  - MTBS releases quarterly (February, May, August, November). It "is currently mapping fires from the 2023, 2024, and
    2025 seasons" and plans to finish 2023 and 2024 "by the end of FY2026". A whole fire year therefore completes about
    21-33 months after it ends, and a fire year starting after R completes outside 24 months.
  - LANDFIRE annual disturbance for year Y arrived on 30 September of Y+1 (Dist25; E287), so it resolves about
    21 months after R = 1 January.
  - NBAC is built the year after the fires. The latest release found, v8.4 covering 1972-2023, is dated 2024-05-30,
    so it resolves at about 17 months [P].
  - Each annual product gives about one outcome per region-year.
- Evidence: web checks 5-6; E287; R6 §1.3.
- Alternative/defeater: MTBS per-fire severity can be forecast once a perimeter is known and before mapping. That gives
  n of O(10²) fires per year, but which fires are mapped first is not random [U].
- Reversal condition: a 2024 or 2025 NBAC release dated more than 12 months after year end; or an MTBS statement of
  faster whole-year completion.
- Materiality: MEDIUM-HIGH. Disturbance lanes contribute one or two annual outcomes per region in program time, so they
  cannot gate skill.

### P02-C07: Catastrophe frequency cannot be resolved in program time
- Type: deductive.
- Statement:
  - Distinguishing a rate ratio of 2 needs about 9 expected events under H0. For a 1%/yr event that is 901 independent
    unit-years.
  - Hurricanes and fire seasons hit many units at once, so the number of independent units observed in 2-3 years is far
    below the roughly 450 needed.
  - Catastrophe frequency and severity tails must remain ModelledUncalibrated or Transferred (E020), with a UU term
    (E023). Pooled pixel burn probabilities test the mean rate, not the tail.
- Evidence: power §8; E216 (correlated hurricane effects), E266.
- Alternative/defeater: a long historical record (MTBS since 1984, NBAC since 1972, HURDAT2 since 1851) supports
  hindcast calibration. That is not register-before-resolve and carries data-snooping risk. NONE_IDENTIFIED for
  prospective resolution.
- Reversal condition: none within program time, short of a design with hundreds of independent exposure units and
  documented low cross-unit correlation.
- Materiality: HIGH (loss item 2).

### P02-C08: Sale-level public auctions are the highest-n fast price lane
- Type: design_option, with derived counts.
- Statement:
  - Estimand: per-sale winning bid ($/m³ or $/MBF), together with P(no sale). Forecasts are registered before auction
    close, using the published appraisal, cruise and upset price.
  - Sources: BCTS per-licence quarterly reports (V), WA DNR monthly results, BLM O&C and Idaho IDL (D).
  - Volume: BCTS "annually sells up to 13 million cubic metres". Licence examples run 7,978-29,218 m³, which implies
    O(10²-10³) licences per year [derived, U].
  - Power: with n ≈ 300-600 resolutions per year, the 12-month MDE is δ ≈ 0.10-0.14 (fixed-n) if sales are roughly
    independent after conditioning on appraisal.
  - Scope: public timber in BC, the PNW and the Inland West. It says nothing about Southern private stumpage, which has
    no free sale-level series (E263, E276).
- Evidence: web check 7; E264, R6 §1.8 and §1.14.
- Assumptions: unsold or no-bid sales are scored through P(no sale), not dropped (censoring).
- Alternative/defeater: clustering by business area and quarter cuts n_eff. A count of the FY2026 Q3 report rows is
  the cheapest check.
- Reversal condition: fewer than 100 licences per year with recoverable bids, or bid results that cannot be matched to
  pre-auction appraisals.
- Materiality: HIGH for a "timber bidding" capability (E243), which can be shadow-tested without acting on real land.

### P02-C09: Mill-event and annual severance lanes cannot certify skill in 24 months
- Type: deductive.
- Statement:
  - For a calibrated forecaster against climatology, the Brier δ is 0.05-0.26, so 92-2,862 binary questions are needed.
    Mill events number O(10¹) per year [U] and cluster on common market shocks (E274).
  - LDAF annual severance volumes give one year of parish-by-species cells within 24 months.
  - Both are useful as monitors and narrative checks, not as gates.
  - Mill-event questions need registered definitions: announced versus implemented, curtailment versus permanent
    closure, and the resolution source (8-K, SEDAR+, company release) (E192, E262).
- Evidence: power §7; web check 4.
- Reversal condition: a free event registry with ≥100 well-defined events per year.
- Materiality: MEDIUM.

### P02-C10: Several long-horizon quantities never resolve in program time, and two never resolve observationally at all
- Type: deductive + recommendation.
- Statement:
  - 30-year yield and catastrophe frequency resolve on decadal scales, beyond 24-36 months.
  - Rotation value (LEV/Faustmann, E186) and carbon additionality are counterfactual. Each real stand realizes one
    policy path, and additionality's baseline is never observed. Neither is resolvable from observational data at any
    horizon.
  - What follows: the gym may claim real-world skill only per (estimand, lane, baseline, window) actually resolved,
    worded as "registered forecasts of X in lane L beat baseline B by Δ with e-value E".
  - Long-horizon and management-value claims must be conditional on the model, with explicit evidence class
    (ModelledUncalibrated or Transferred; E020). Under NL-4, calibration is not inherited (E022), so short-horizon
    calibration does not transfer.
  - The supportable architecture is component calibration in the real-world lane (growth via C04, prices via
    C05/C08, disturbance rates via C06) plus sealed synthetic truth for long-horizon policy skill (E043, E088, E093).
    Results there are reported as "skill in world family W".
- Evidence: Decision Contract loss items 1-2; E020, E022, E027, E043, E088, E093.
- Alternative/defeater: a hindcast lane on archived vintages, such as FIA GRM back to "GEORGIA 1961 to 1972", gives
  multi-decade evidence. It is not register-before-resolve: developers have seen the history (data snooping), and C03
  shows current rows are revised. At best it is a separately labelled, weaker class.
- Reversal condition: a design that observes counterfactual policy outcomes, such as randomized assignment of
  management across many comparable real stands. That falls outside the exclusions ("no action on real lands").
- Materiality: HIGH (AS-05, PU-3).

### P02-C11: Registry schema and gate rules implied by the arithmetic
- Type: recommendation.
- Statement: each registered forecast row should carry:
  - estimand id;
  - spatial and temporal support;
  - resolution source and snapshot rule (first publication, hashed);
  - expected availability window, from the lag table;
  - rule flag (strict or availability-time);
  - the baseline forecast, registered in the same transaction with the same information set;
  - scoring rule;
  - cluster id (for n_eff);
  - gate eligibility.

  A gate may use a lane only if its n_eff at the gate date reaches the required n for the declared δ after
  anytime-valid (about 2.1x) and α-spending (1.3-4x) inflation. By that test only C04 and C08 can carry skill gates
  within 24 months. C05 and C06 carry calibration and coverage monitors.
- Evidence: power §1-§6; E027, E028, E070, E087-E089.
- Reversal condition: measured ρ and n per lane differ materially from the sweeps used here.
- Materiality: HIGH for the plan's gates.

### P02-C12: Georgia's widening FIA window may mean a longer remeasurement cycle
- Type: question/HYPOTHESIS.
- Statement: the current-area window grew from 5 years to 10 years between the 2019 and 2025 evaluations. That is
  consistent with Georgia moving from about a 5-year cycle toward about a 10-year cycle, which would halve per-year
  plot resolutions and lengthen remeasurement intervals. It is also consistent with a small set of delayed plots.
- Cheapest check: count GA_PLOT rows by INVYR for 2016-2025 (DataMart CSV), or EVALIDator plot counts.
- Materiality: MEDIUM. It changes n in C04 by a factor of up to 2, and it bears on E269.

## NULL OR BLOCKED RESULT (partial)

These cadences or sizes were not established. Each entry gives the cheapest resolving step.
- TTPT product list and per-average counts: open one issue PDF from the TTPT eLibrary.
- LDAF quarterly product list: open the Q2 2026 PDF.
- NBAC releases after the 2023 season: list `cwfis.cfs.nrcan.gc.ca/downloads/nbac/`.
- IDS release lag: check the FHP data-explorer release notes.
- FIA lag in other states: fetch `{ST}_POP_EVAL.csv` for 4-5 more states (one request each) and rerun the parse.
- BCTS, WA DNR and BLM sale counts: count the rows in the FY2026 Q3 BCTS report and in one WA DNR monthly results PDF.
- PPI revision rule and SEC deadlines: confirm from the BLS PPI technical note and SEC Form 10-Q/10-K instructions.
- Real-world δ for any lane: unknowable before registering. The plan should treat δ as a registered prior range and let
  the first 6 months of paired scores estimate SD[d], under a pre-declared rule that keeps discovery and confirmation
  apart (E087).
