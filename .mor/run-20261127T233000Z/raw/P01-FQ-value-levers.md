RESULT_STATUS: MATERIAL_INCREMENT

# P01-FQ-value-levers — Fermi / Quantitative (run 20261127T233000Z)

Subquestion: where, and how large, is the value an end-to-end agent could add in timberland management (FS-1, FS-3),
which levers dominate or depend on contested assumptions, and what does a simulator that scores them cost in compute?

Unit used throughout: **headroom**. It is the value of the best decision minus that of a *competent professional
baseline*, in $/acre/yr for FS-1 (100,000 ac of Gulf South loblolly plantation that sells stumpage). Headroom is an
upper bound on what any agent could add. It is **not** an "AI uplift" estimate, and no uplift percentage is asserted
anywhere. Tags: [S] = figure seen only in a search-engine summary of the named page (not page-fetched); [U] =
unverified recollection; [A] = my modelling assumption; [REPORT] = `deep-research-result-chatgpt.md`, unverified;
[C] = computed by the repro scripts below.

## WHAT I CHECKED

- Rules and prompts: `SHARED_INTEGRITY_BLOCK.md`, `PROMPT2_OPERATOR.md`, `OPERATOR_ADDENDA.md` (Fermi addendum).
- `MOR_CASE.md`: Decision Contract; Part C E180–E294, including its negative evidence and unknowns; Assumptions AS-01
  to AS-08; Pivotal Unknowns. Part A/B rows E033, E113, E131, E173 and E174, via grep for compute terms.
- `planning/brenner/intake/question_of_record.md` (FS-1, FS-2, FS-3, H-000).
- `deep-research-result-chatgpt.md`, lines :79–213 (biology, DCF, worked acquisition, contracts, merchandising, logging,
  risk, HBU, carbon), :415–489 (prices, freight, cycle, trade), and :577–851 (tax, QoE, stress matrix, KPI, AI table,
  implementation, ranked levers, capital hierarchy).
- R6 price rows (`R6_…md` :142, :158–162, :293); R2 rows :538 and :802 (secondary digests).
- Not read, as instructed: `planning/brenner/analyses/`, `planning/idea_wizard/` and other raw outputs.
- Web: 10 calls, the cap. 7 searches; 3 fetches failed (Rayonier release HTTP 403; Rayonier 2024 annual-report
  redirect, then a >10 MB failure).
  - [S] South-wide pine stumpage, Q3 2026, Timber Mart-South via the UADA Q3-2026 report
    (https://uaex.uada.edu/environment-nature/forestry/Q3-2026.pdf): sawtimber $23.88/t, chip-n-saw $16.78/t,
    pulpwood $5.18/t.
  - [S] Mississippi, Q2 2026 (https://extension.msstate.edu/media/31022/download): $22.03 / $12.52 / $4.77 per ton.
    This is licensed TMS data (E281), used only as a plausibility check and not stored as a series.
  - [S] Cut-and-haul, from UA Monticello "Cut & Haul" (https://uamont.edu/academics/CFANR/forestbusiness/4Q23CutHaul.pdf;
    …/Q323CutHaul.pdf): about $22–24/t South-wide in 2023–24. The summary's date label is inconsistent with the file
    name. Arkansas, Q3 2023: cut-skid-load $13.50/t, haul $0.12/t per loaded mile, total about $19/t.
  - [S] Rayonier Southern Timber (businesswire / ir.rayonier.com releases):
    - Adjusted EBITDA $130.1M in 2025 and $151.3M in 2024.
    - Weighted net stumpage $18.64, $19.18 and $19.81 per ton in Q1–Q3 2025.
    - Harvest 1.58, 1.60 and 1.94 Mt in Q1–Q3 2025; FY2025 guidance 6.9–7.0 Mt.
    - Southern acreage not found; [U] about 1.65–1.9M ac before PotlatchDeltic.
  - [S] IFM carbon, week to 2026-11-04 (https://www.fastmarkets.com/?p=139778): US IFM avoidance $7.75/tCO2e, US IFM
    removal $18.25/tCO2e. Sylvera, H1 2026
    (https://www.sylvera.com/blog/ifm-improved-forest-management-carbon-projects-2026): BBB+ averaged $18.65,
    BB-or-lower $13.06.
  - [S] Bidder count raises southern pine stumpage (hedonic study on TMS 1998–2007, Kim,
    https://koreascience.kr/article/JAKO201508556261992.view). **The size of the effect was not found.**
- Executions, all with `python3 -I`; scripts and outputs are in `.mor/run-20261127T233000Z/repro/`:
  - `p01_levers.py` → `p01_levers.out.txt`: stylized loblolly yield and product model; Faustmann LEV and rotation
    flatness (36 cases); thinning grid (216 cases); carbon break-even by rotation extension in a regulated forest
    (24 cases); reconstruction of the report's IRR; price-contingent timing against a fixed rotation on common random
    numbers (8 price processes, 400 training and 1,500 test paths, threshold chosen out of sample).
  - `p01_identify.py` → `p01_identify.out.txt`: Dickey–Fuller power and the half-life estimates that 25 or 40 annual
    observations produce (4,000 simulations per cell).
  - `p01_compute.py` → `p01_compute.out.txt`: numpy micro-benchmark of an FVS-like distance-independent tree update
    and a k=12 neighbour competition index. The host was at load average 325 / 262 / 184 on 36 cores during the run,
    so the timings are upper-side.
  - `p01_table.py` → `p01_table.out.txt`: the lever headroom table and the compute table.

## SUMMARY

1. **FS-1 baseline (central):** about $104/ac/yr gross stumpage, about $60/ac/yr net cash, so about $6M/yr for the
   ownership; range $3.5–11M.
2. **Headroom by class** (simple sums; the levers overlap):
   - Robust, price-independent levers: about $3–34/ac/yr, central about $11 (≈18% of net cash).
   - Market-model levers: about $1–26, central about $6. They need a bidder and mill-demand model whose key inputs
     are missing.
   - Contested levers (price timing, carbon, capital allocation, HBU): about $0–33, central about $5. They can be
     negative, and their sign is set by the simulator's assumptions, not by agent skill.
   - Dominant by central estimate: overhead and labour. Widest ranges: merchandising/destination and capital
     allocation. Small: deterministic rotation timing, HBU (on average), tax (a constraint, not a lever) and mills
     (not applicable to FS-1).
3. **The report's 3.8% IRR is reproducible.** My reconstruction matches all 9 cells of its sensitivity grid to within
   0.05 pp. Its return is mostly assumed exit appreciation on top of a ≈1.3% cash yield.
4. **Price predictability cannot be identified from free data.** Naive AR(1) fits to 25 years of a true random walk
   give a median half-life of 3.7 years. A gym calibrated that way would hand agents a "timing alpha" of up to about
   $5.6/ac/yr that does not exist.
5. **Compute for FS-1:**
   - Individual trees: about 10^9 tree-years per 30-year replicate. At a central 9,000 episodes per policy
     evaluation, that is about 10^13 tree-years, or roughly 300–1,400 core-hours (distance-independent) and
     roughly 4,600–12,700 core-hours (distance-dependent).
   - Tree records with expansion factors: about 0.3–11 core-hours per evaluation.
   - An LLM agent in the loop would need about 5×10^9 to 5×10^10 tokens per evaluation, which dominates everything
     else.

## FS-1 BASELINE (what the levers are measured against)

| Quantity | Low / central / high | Basis |
|---|---|---|
| Harvest, green t/ac/yr | 4 / 6 / 8 | [A]; Rayonier 2025 ≈ 6.95 Mt ÷ 1.65–1.9M ac [S, acreage U] = 3.7–4.2 |
| Weighted stumpage, $/t | 15 / 17.4 / 20 | [S] 25/25/50 mix at Q3-2026 South-wide = $17.43; Rayonier 2025 realised $18.6–19.8 [S] |
| Gross stumpage, $/ac/yr | 60 / 104 / 160 | product of the two rows above |
| Net cash, $/ac/yr | 35 / 60 / 110 | gross less carry $15–35/ac/yr and reforestation $300–450/ac per 25–28-yr rotation [A]; cross-check Rayonier Adj. EBITDA $130.1M ÷ [U] acreage = $68–79/ac/yr |
| FS-1 net cash | $3.5M / $6.0M / $11.0M per yr | ×100,000 ac |

Report comparison [C]:
- The report's illustrative 10,000-ac deal nets ($716k − $350k − $100k) ÷ 10,000 ≈ $27/ac/yr, about 2.5–3× below
  the Rayonier-implied figure. Its $35/ac/yr carry drives most of that gap.
- Its stumpage ($8 / $18 / $28) is 54% above Q3-2026 South-wide pulpwood and 17% above sawtimber [S]. At its own
  20/25/55 mix, the value per ton falls from $21.50 to $18.37 (−15%), so its $2,150/ac gross becomes about $1,837/ac.
- Bare-land LEV at 2026 South-wide prices on a report-like site (≈100 t/ac at 28) runs from −$182 to +$580/ac at
  4–6% real [C]. Most of a $2,000/ac price is therefore standing timber plus appreciation expectations, not
  management.

## LEVER HEADROOM TABLE (FS-1, $/ac/yr over a competent baseline)

| Lever | Class | Low | Central | High | Dominant term / what sets the size | Basis |
|---|---|---|---|---|---|---|
| L13 Overhead / labour (forestry staff, inventory admin, G&A) | robust | 1.6 | 5.2 | 15.0 | management cost/ac × automatable share | [A/U] cost $8–25/ac/yr (TIMO fees ≈0.5–1% of AUM is [U]); share 20–60% [A]; bounded by an authority model and field work |
| L5 Merchandising + destination | market-model | 0.4 | 3.1 | 17.6 | share of tons upgraded × class spread × capture share | spreads [S]: pulp→CNS $11.6/t, CNS→saw $7.1/t; upgraded share 1–6%, destination netback $0.25–1.5/t, capture 0.3–1 [A]; report's "several $/ton" is [REPORT] |
| L4 Silviculture targeting (genetics, density, herbicide, fertiliser) | uncalibrated | 0.7 | 3.2 | 5.8 | treatment-response surface | 5–15% of a ≈$650/ac LEV gap between an intensive and a report-like site [C, A]; FVS-SN "weak for intensively managed loblolly" (E256) |
| L6 Sale format & procurement | market-model | 0.6 | 2.6 | 8.0 | bidder response × gross stumpage | 1–5% of gross [A]; effect size per bidder **missing** [S direction only] |
| L12 Capital allocation (FS-3) | contested | 0 (can be <0) | 2.5 | 15.0 | turnover × pricing edge × $/ac | turnover 2–10%/yr, edge 0–5%, $1.8–3k/ac [A]; winner's curse makes the sign uncertain |
| L7 Logging & haul scheduling | robust | 0.0 | 2.1 | 9.2 | efficiency × cut-and-haul × landowner capture | $19–24/t [S]; 2–8% efficiency, 0–60% captured under stumpage sales [A]; 1 mile less average haul = $0.12/t [S] = $0.72/ac/yr at 6 t/ac |
| L3 Thinning regime fine-tuning | robust | 0.7 | 2.0 | 4.5 | saw-share response to thinning; pulp outlet | [C] a wrong thin/no-thin call costs a median $2.8–9.4/ac/yr; fine-tuning taken as 25–50% of that [A] |
| L10 Carbon (enrol and extend, or not) | contested | 0 | 1.5 | 10.6 | credit tier and protocol baseline | [C] net −$34 to +$10.6/ac/yr at $7.75–18.25 [S] |
| L1 Rotation timing, deterministic | robust | 0.7 | 1.2 | 5.6 | flat LEV optimum | [C] $0.65–2.3 for ±3 yr error, $1.7–5.6 for ±5 yr |
| L2 Price-contingent timing | contested | 0 (≤0 under a random walk) | 1.0 | 5.6 | mean-reversion half-life and volatility | [C] |
| L9 HBU land sales (agent increment) | contested | 0.02 | 0.2 | 1.5 | location: share of acres with HBU × premium | 1–5% of acres over 30 yr, premium $500–3,000/ac, agent adds 10–30% of premium [A]; whole HBU programme $0.17–5/ac/yr |
| L11 Tax structure | constraint | 0 | 0 | 0 | one-time structure (REIT/TRS, §631(b)) | worth 21% × net cash ≈ $7–23/ac/yr against a C-corp, but a competent baseline already has it; the agent only avoids errors. The $10k §194 deduction (`deep-research-result-chatgpt.md:579`) is negligible at 100k ac unless many qualified timber properties exist [U] |
| L8 Mill recovery / kiln | n/a for FS-1 | — | — | — | FS-3 with mills only | [REPORT] 1–3% value recovery on an illustrative 200 MMBF mill = $1.1–3.3M/yr ≈ $3–9 per supplying acre/yr; mature optimiser technology (E242) |

By class (simple sums; overlapping, and the highs cannot all be reached together) [C]:

| Class | Low | Central | High | Central as % of net cash |
|---|---|---|---|---|
| Robust | 3.0 | 10.6 | 34.3 | 17.6% |
| Market-model | 1.0 | 5.7 | 25.6 | 9.6% |
| Contested | 0.0 | 5.2 | 32.7 | 8.7% |
| Uncalibrated | 0.7 | 3.2 | 5.8 | 5.4% |

For the company, the robust central of $10.6/ac/yr is about $1.06M/yr on FS-1. Capitalised at 4–5% real that is
about $21–27M, against an asset value of roughly $180–300M (100,000 ac × $1,800–3,000/ac [A/U]), or about 7–15%.

## CANDIDATE CLAIMS

### P01-C01 — the report's 3.8% IRR is reproducible
- **Type:** deductive (reproduction).
- **Statement:** The report's 3.8% unlevered IRR and its whole 3×3 sensitivity grid (E210) follow from one simple
  schedule:
  - purchase −$20.0m at t=0;
  - CF_t = 333 ac × $2,150 × (1+g)^t − ($35 × 10,000 + $300 × 333), with flat nominal costs;
  - an exit at year 20 of $20.0m × (1+h)^20;
  - no tax and no transaction cost.

  The reconstruction gives 1.33/3.12/4.95, 2.13/3.75/5.46 and 3.08/4.53/6.09%, against the report's 1.3/3.1/5.0,
  2.1/3.8/5.5 and 3.1/4.5/6.1. Every cell matches within 0.05 pp.
- **Scope:** E207–E210 only.
- **Evidence:** `repro/p01_levers.out.txt` §5; E207, E210.
- **Inference and implications:**
  - Year-1 cash yield is ≈1.33% ($266k on $20m). Raising land appreciation h by 2 pp adds about 1.7–1.9 pp of IRR;
    raising timber appreciation g by 2 pp adds only about 0.6–0.9 pp. The exit-value assumption dominates the
    report's return.
  - With 2% cost inflation the base case falls to 3.40%.
- **Assumptions:** the schedule above. Uniqueness is not proven.
- **Defeater check:** another schedule could match too, for example mid-year discounting or a different terminal
  basis. A 9-cell match within 0.05 pp makes that improbable, but the result is a reconstruction, not a disclosure.
- **Resolution:** the report's author supplying its schedule.
- **Reversal condition:** a disclosed schedule that differs.
- **Materiality:** medium. It closes the MOR_CASE unknown on "how the report computed the 3.8%" for the IRR half
  (the 333 ac/yr input stays unexplained, E209). It also shows the report's acquisition economics are
  appreciation-driven.
- **Uncertainty basis:** reconstruction fit.

### P01-C02 — FS-1 baseline cash and the report's inputs
- **Type:** observation plus derivation.
- **Statement:**
  - FS-1 baseline: gross stumpage $60–160/ac/yr (central ≈$104) and net cash $35–110/ac/yr (central ≈$60), i.e.
    $3.5–11M/yr for the ownership.
  - Cross-check: Rayonier Southern Timber 2025 Adjusted EBITDA $130.1M [S] on 1.65–1.9M ac [U] is $68–79/ac/yr, and
    harvest is 3.7–4.2 t/ac/yr.
  - The report's illustrative deal nets ≈$27/ac/yr, and its stumpage sits 15% (mix-weighted) above Q3-2026
    South-wide levels [S].
- **Scope:** Gulf South plantation that sells stumpage, 2025–26 price regime.
- **Evidence:** web [S] rows above; E207–E209; `p01_levers.out.txt` §6.
- **Inference:** per-acre arithmetic.
- **Assumptions:** harvest intensity; carry cost; the Rayonier acreage [U].
- **Defeater check:**
  - Rayonier EBITDA excludes silviculture capex and includes non-timber income, so it overstates cash. That pushes
    the FS-1 cash estimate toward the lower half. It does not change the order of magnitude.
  - 2025 was a weak price year (realisations −12% [S]).
- **Resolution:** Rayonier 10-K Southern Timber acreage and silviculture capex (EDGAR, free).
- **Reversal condition:** net cash outside $30–120/ac/yr.
- **Materiality:** high. Every lever percentage uses this denominator.
- **Uncertainty basis:** [S]/[U] inputs; ±40%.

### P01-C03 — deterministic rotation timing is a small lever
- **Type:** deductive (model).
- **Statement:** Across 36 cases (two yield sites, three price sets including two observed in 2026, r = 4–6% real,
  establishment cost $300–450), the Faustmann LEV optimum is flat. Missing it by ±3 years costs $0.65–2.3/ac/yr;
  by ±5 years, $1.7–5.6/ac/yr.
- **Scope:** even-aged loblolly, stylized yield and product-share curves [A].
- **Evidence:** `p01_levers.out.txt` §1.
- **Inference:** the cost of an error is second-order near an interior optimum.
- **Assumptions:** Chapman-Richards yield; logistic product transitions; no thinning; deterministic prices.
- **Defeater check:**
  - Sharp product thresholds (pole or plylog premiums) could create kinks and a less flat optimum. Not modelled
    [A]; pole premiums are unknown.
  - Percentage losses are unstable wherever bare-land LEV ≈ 0 (seen in 7 cases). $/ac/yr is the reliable unit.
- **Resolution:** rerun on FVS-SN or a calibrated loblolly yield system with merchandising specifications.
- **Reversal condition:** a calibrated model gives a ±3-year loss above $5/ac/yr.
- **Materiality:** medium. It says rotation optimisation alone is not a "massive" lever.
- **Uncertainty basis:** functional form.

### P01-C04 — thinning value is set by an uncalibrated response
- **Type:** deductive (model) with a calibration gap.
- **Statement:**
  - Thinning against not thinning, each at its own optimal rotation, has median ΔLEV $47–235/ac ($2.8–9.4/ac/yr).
    It is positive in 94–100% of a 216-case grid: removal 30–40% at age 15, 30–90% of removed tons not regrown, and a
    saw-share gain of 5–15 points.
  - The size scales with the assumed saw-share response and the existence of a pulp outlet (2026 pulpwood
    $3–5/t [S]).
  - A competent baseline already thins, so the headroom is only the fine-tuning fraction (≈$0.7–4.5/ac/yr [A]).
- **Scope:** FS-1.
- **Evidence:** `p01_levers.out.txt` §2; E229; E256.
- **Inference:** sensitivity on the grid.
- **Assumptions:** the saw-share response is an assumption, not a calibrated growth-model output. Thinning logging
  cost is not modelled.
- **Defeater check:** thinning stumpage is often below clearcut pulpwood price, and some baskets lack thinning
  outlets (E229). Both shrink or flip the value. That supports, rather than defeats, the point that the lever is set
  by market and response inputs.
- **Resolution:** a thinning-response calibration from FIA remeasurement or published loblolly thinning trials.
- **Reversal condition:** calibrated responses make thinning negative in most Gulf South cases, which would raise
  the binary-decision headroom.
- **Materiality:** medium.
- **Uncertainty basis:** the response is unmeasured here.

### P01-C05 — price-timing value depends on the price process the simulator assumes
- **Type:** deductive (model) on a contested assumption.
- **Statement:** For a single acre over 150 years on common random numbers, a price-threshold harvest window
  (R*−6 to R*+8) against a fixed R* gains:
  - **random walk, σ 10–20%:** −$0.6 to −$1.7/ac/yr (the rule loses);
  - **mean reversion, half-life 10 yr:** −$0.2 (σ 10%) to +$2.8 (σ 20%);
  - **half-life 4 yr:** +$1.1 to +$4.4;
  - **half-life 2 yr:** +$1.6 to +$5.6.

  The threshold was chosen on separate training paths.
- **Scope:** one stand. Price impact and harvest-flow limits are not modelled; both shrink the gain at FS-1 scale
  (0.4–0.8 Mt/yr into one basket).
- **Evidence:** `p01_levers.out.txt` §3; E231 (timber and lumber decouple).
- **Inference:** under a martingale price the harvest rule is price-homogeneous, so a price-contingent rule has no
  value. Mean reversion creates it.
- **Assumptions:** one common price factor; a constant threshold.
- **Defeater check:** a better policy class (an age-dependent threshold) would raise the mean-reverting gains
  somewhat. It cannot create value under a random walk beyond the establishment-cost non-homogeneity.
- **Resolution:** see C06. The parameter cannot be resolved from free data.
- **Reversal condition:** local stumpage is shown to follow a strongly mean-reverting process, half-life ≤ 4 yr,
  out of sample.
- **Materiality:** high for gym design.
- **Uncertainty basis:** the price process is the decisive unknown.

### P01-C06 — mean reversion cannot be identified from free price history
- **Type:** deductive (simulation).
- **Statement:**
  - With 25 years of annual stumpage, the Dickey–Fuller test rejects a random walk only 8%, 12% and 26% of the time
    when the true half-life is 10, 4 and 2 years. With 40 years: 8%, 19% and 51%.
  - A naive AR(1) fit to a true random walk gives a median estimated half-life of 3.7 years at 25 years of data and
    6.1 years at 40, with 5th percentiles of 1.0 and 1.7 years.
  - Calibrating a price model by naive fit therefore builds in spurious mean reversion. Agents would then earn the
    C05 timing gains (up to ≈$5.6/ac/yr) that a random-walk world would not pay.
- **Scope:** annual-frequency identification. Frequency does not substitute for span.
- **Evidence:** `p01_identify.out.txt`; E263, E289 (TTPT and LDAF spans); E276 (paid series).
- **Inference:** small-sample AR(1) bias (the Hurwicz/Kendall bias) plus low unit-root test power.
- **Assumptions:** σ = 15%; the asymptotic DF critical value of −2.86. Small-sample critical values are more
  negative, so these power figures are optimistic.
- **Defeater check:** panel data across states or products could raise power. They are correlated, so the gain is
  limited. Not tested.
- **Resolution:** a panel unit-root analysis of TTPT, LDAF and filing realisations.
- **Reversal condition:** panel evidence rejects a random walk with a tight half-life interval.
- **Materiality:** high. This is a concrete Goodhart path into Loss item 1.
- **Uncertainty basis:** simulation, 4,000 draws per cell.

### P01-C07 — carbon by rotation extension is a sign-flipping lever
- **Type:** deductive (model) on a contested assumption.
- **Statement:** Extending rotation by 5, 10 or 15 years in a regulated forest:
  - **Break-even credit price:** $4.7–21.5/tCO2e gross; $9–28 after a 20% buffer and $3/ac/yr project cost.
  - **Net at the US IFM avoidance price ($7.75 [S]):** −$1.5 to −$34/ac/yr.
  - **Net at the US IFM removal price ($18.25 [S]):** −$17 to +$10.6/ac/yr; best case is a +5-year extension on the
    intensive site.
  - **Credits:** 15–77 tCO2e/ac, counted by ratchet on the smoothed stock excess, about 1.3–1.45× the steady-state
    stock change of 10–61 t.
- **Scope:** FS-1, own-regime baseline.
- **Evidence:** `p01_levers.out.txt` §4; E282; `deep-research-result-chatgpt.md:203–209`.
- **Inference:** PV of timber given up against PV of credits.
- **Assumptions:** 0.917 tCO2e per green ton of stem, ×1.25 for the whole tree [A]; no leakage deduction; no
  reversal events; buffer and cost as stated.
- **Defeater check:** real protocols measure additionality against a common-practice or performance baseline, not
  the owner's own optimum. That can move creditable tonnes either way and is the decisive missing input. One-year
  deferral programmes are not modelled.
- **Resolution:** pick a protocol and compute its baseline for a Gulf South plantation.
- **Reversal condition:** a protocol-specific baseline puts break-even below $7.75, which would make carbon robustly
  positive.
- **Materiality:** medium-high. The gym's carbon price tier alone flips the sign.
- **Uncertainty basis:** protocol and prices.

### P01-C08 — lever classification and dominance for FS-1
- **Type:** forecast (bounded estimate).
- **Statement:** Headroom over a competent baseline, in $/ac/yr (low / central / high):
  - **Robust, price-independent: 3 / 10.6 / 34.** Overhead and labour 1.6 / 5.2 / 15; logging and haul 0 / 2.1 / 9.2;
    thinning fine-tuning 0.7 / 2.0 / 4.5; deterministic rotation 0.7 / 1.2 / 5.6.
  - **Market-model: 1 / 5.7 / 26.** Merchandising and destination 0.4 / 3.1 / 17.6; sale format 0.6 / 2.6 / 8.
  - **Contested: 0 / 5.2 / 33, can be negative.** Capital allocation 0 / 2.5 / 15; carbon 0 / 1.5 / 10.6; price
    timing 0 / 1.0 / 5.6; HBU 0.02 / 0.2 / 1.5.
  - **Uncalibrated:** silviculture targeting 0.7 / 3.2 / 5.8.
  - **Tax:** ≈0; treat it as a constraint. **Mills:** not applicable to FS-1.

  Dominance:
  - Largest central: overhead and labour (≈9% of net cash).
  - Widest ranges: merchandising/destination and capital allocation.
  - Small: deterministic rotation, HBU (on average; it is parcel-concentrated), tax.
- **Scope:** FS-1. The sums are not additive.
- **Evidence:** `p01_table.out.txt`; C02–C07; [S] rows.
- **Inference:** each lever = the size of the addressable pool × the decision-quality gap. Only the pool is bounded
  from evidence; the gap is [A] and stated per row.
- **Assumptions:** per row in the table. The overhead cost per acre is [A/U], not verified.
- **Defeater check:**
  - If the management cost per acre is below $8, the robust class shrinks to roughly $2–20.
  - If the owner runs a delivered-wood programme instead of selling stumpage, L5 and L7 capture rises toward 1 and
    the market-model class roughly doubles. That changes the ranking, not the classification.
- **Resolution:** REIT/TIMO G&A per acre and forestry-staff counts from 10-Ks; a per-bidder effect size; tract-level
  delivered-price differentials.
- **Reversal condition:** any of these moves a lever across a class boundary.
- **Materiality:** high, for the thesis, wedge and scoring.
- **Uncertainty basis:** mostly [A] gap parameters, hence wide ranges.

### P01-C09 — "massive" improvement is not supported for a competently run FS-1
- **Type:** forecast / value-relevant.
- **Statement:**
  - On a competently run southern pine ownership that sells stumpage, the robust plus market-model central headroom
    is ≈$16/ac/yr. That is ≈27% of net cash, ≈$1.6M/yr on FS-1, or ≈$30–40M capitalised.
  - Doubling cash would take one of three things:
    - the contested band at its high end, which is set by the simulator's price, land and carbon assumptions;
    - a weak baseline;
    - vertical integration (FS-3 with mills), where report-illustrative recovery gains are $3–9 per supplying acre
      per year and cross-boundary allocation (E247) is unquantified.
- **Scope:** FS-1 and FS-3.
- **Evidence:** C02, C08; E218, E243, E247.
- **Inference:** sum against the denominator.
- **Assumptions:** a competent baseline exists and is used.
- **Defeater check:** many small private owners are not competent baselines (`deep-research-result-chatgpt.md:155`:
  owners who "transact only once or twice in a lifetime"). There, the headroom against a naive baseline is much
  larger. That market is not FS-1.
- **Resolution:** a gym run of a strong baseline against an LLM agent in calibrated worlds.
- **Reversal condition:** a robust-class headroom above $40/ac/yr is shown in calibrated worlds that include a
  random-walk control.
- **Materiality:** high for the plan's thesis wording.
- **Uncertainty basis:** C08 ranges.

### P01-C10 — the baseline choice changes measured uplift by 2–4×
- **Type:** recommendation.
- **Statement:** The same decision quality scores 2–4× differently depending on the baseline:
  - against "never thin" or "wrong thin call": $2.8–9.4/ac/yr; against a competent thinning regime: $0.7–4.5;
  - against a rotation off by ±5 years: $1.7–5.6; off by ±3 years: $0.65–2.3.

  The gym should score against a declared strong baseline (Faustmann-optimal scheduling plus a standard regime),
  attribute the score by lever (R2 :802 mentions LMDI-style waterfalls), and report contested levers conditional on
  the world assumption. It should also plant a random-walk control world, where real timing alpha is ≤ 0.
- **Scope:** gym scoring.
- **Evidence:** C03–C06.
- **Inference:** arithmetic on the computed losses.
- **Assumptions:** none beyond C03–C06.
- **Defeater check:** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK. I examined whether any lever in the table is insensitive
  to baseline choice: only tax (zero) and mills (not applicable).
- **Promotion condition:** adopted if the scoring spec names its baselines.
- **Retirement condition:** a baseline-free scoring rule that resists strawman inflation.
- **Materiality:** high (Loss item 1).
- **Uncertainty basis:** low.

### P01-C11 — the report's lever ranking is mill-centric
- **Type:** observation plus inference.
- **Statement:** The report ranks value recovery first and labour last (E248). That ranking fits mills and
  integrated firms. For FS-1, which sells stumpage, cut-and-haul ($19–24/t [S]), bucking and destination value
  belong mostly to the buyer. The landowner captures them only through competition, the sale format, or a
  delivered-wood programme. Overhead, sale design and the timing and regime levers are therefore relatively larger
  for FS-1.
- **Scope:** institutional landowners that sell stumpage, not integrated companies.
- **Evidence:** E213, E214, E247, E248; [S] cut-and-haul.
- **Inference:** who holds which cost line.
- **Assumptions:** stumpage-sale dominance in FS-1 (the FS-1 list includes delivered sales as an option).
- **Defeater check:** competitive bidding passes some buyer-side efficiency through in price, so capture is above 0,
  modelled as 0.3–1.
- **Resolution:** the share of the agent's sales that are delivered against stumpage.
- **Reversal condition:** FS-1 defined as delivered-wood-dominant.
- **Materiality:** medium (wedge choice).
- **Uncertainty basis:** capture share.

### P01-C12 — compute per episode and per policy evaluation
- **Type:** forecast (compute), anchored by a measurement.
- **Statement:**
  - **State size:** FS-1 at individual-tree level is 2.5–5×10^7 trees [A: 250–500 trees/ac averaged over age
    classes], so 7.5×10^8 to 1.5×10^9 tree-years per 30-year replicate.
  - **Measured cost:** a distance-independent update costs 170–380 ns per tree-year and a k=12 neighbour index adds
    2.3–3.0 µs. Both were measured in numpy at load 325 on 36 cores.
  - **Per episode, by representation:**
    - distance-independent trees: 127–570 core-s;
    - distance-dependent trees: 1,850–5,070 core-s;
    - per-stem bucking on top of either: 50–3,000 core-s [A: 2–50 µs per stem];
    - tree records (1,000–4,000 stands × 20–100 records): 0.1–4.6 core-s;
    - strata: 0.015–1.5 core-s.
  - **Per policy evaluation at a central 9,000 episodes (10 worlds × 300 paths × 3 policies):** records 0.3–11
    core-h; distance-independent trees 320–1,400 core-h; distance-dependent trees 4,600–12,700 core-h. That is about
    10^13 tree-years for individual trees.
  - **Memory:** 2.4–4.8 GB per individual-tree world.
- **Scope:** FS-1, compute only.
- **Evidence:** `p01_compute.out.txt`, `p01_table.out.txt`; E008 (36 cores, 256 GiB, loaded).
- **Inference:** multiplication.
- **Assumptions:** trees per acre, records per stand, the bucking cost, the episode design.
- **Defeater check:**
  - A Rust kernel could run 2–10× faster than numpy [U], which moves the individual-tree tier to roughly
    10^2–10^3 core-h. Still days of wall time on a shared host.
  - Rebuilding the kd-tree every year overstates the distance-dependent cost when positions are static.
- **Resolution:** a Rust micro-benchmark under `rch`.
- **Reversal condition:** measured per-tree cost more than 10× lower.
- **Materiality:** high (PU-2 representation choice).
- **Uncertainty basis:** contended timing, ±3×.

### P01-C13 — replicate needs depend on the lever being scored
- **Type:** deductive.
- **Statement:**
  - Price-independent levers on common random numbers have near-zero paired variance and need about 1–10 paths per
    world.
  - Price-reactive levers need 14–385 paths to detect a real effect at 80% power ([C] C05: paired 14–120, unpaired
    23–385).
  - Showing that timing gains are null to within ±$0.5/ac/yr needs about 1,060–18,300 paths (paired SD $116–483 per
    acre). At 20 worlds × 5 policies that is about 2×10^6 episodes: 57–2,500 core-h with tree records, and
    7×10^4–3×10^6 core-h with individual trees, which is infeasible.
- **Scope:** gym power.
- **Evidence:** `p01_levers.out.txt` §3; `p01_table.out.txt`.
- **Inference:** n = (2.8 σ_d / δ)².
- **Assumptions:** the single-acre SD stands in for estate-level SD.
- **Defeater check:** an estate with spread age classes diversifies over time and lowers the paired SD. The order
  of magnitude stands.
- **Resolution:** estate-level runs.
- **Reversal condition:** estate paired SD more than 3× lower.
- **Materiality:** high (the PU-3 unit of work).
- **Uncertainty basis:** model.

### P01-C14 — an LLM agent in the loop dominates cost; evaluate policies instead
- **Type:** design_option.
- **Statement:**
  - An LLM agent acting every simulated year needs 30 steps × 2×10^4 to 2×10^5 tokens [A], i.e. 6×10^5 to 6×10^6
    tokens per episode. At 9,000 episodes that is 5.4×10^9 to 5.4×10^10 tokens per evaluation. At any plausible
    per-token price [U] this is several orders of magnitude above the cost of the record-level simulation, and
    comparable to or above the individual-tree tier in wall time.
  - **Option:** make the scored unit of work a policy or plan artifact submitted by the agent and executed by the
    harness across worlds × paths. Reserve LLM-in-the-loop episodes for small-n lanes (about 10–50 paths) and state
    their power.
- **Mechanism:** decouple statistical power from inference cost.
- **Breakpoint:** decisions that need language-level judgement each step (negotiation, document review) cannot be
  compiled into a policy. Score those in separate small-n lanes.
- **Cheapest prototype:** a rule-language policy for FS-1 harvest and sales, evaluated at 300 paths × 10 worlds with
  tree records.
- **Promotion threshold:** the harness reproduces C05/C10 effects with stated CIs.
- **Retirement threshold:** policies too expressive to sandbox, or exploits through the policy language.
- **Evidence:** C12, C13.
- **Materiality:** high.
- **Uncertainty basis:** token counts are [A].

### P01-C15 — the wood basket and the disturbance raster bound the representation
- **Type:** deductive.
- **Statement:**
  - Scoring sale format, merchandising and timing needs the surrounding supply. A basket of 1–3M ac [A] puts FS-1 at
    3–10% of it. Simulating the basket at individual-tree level would cost 10–30× FS-1's own tree budget, so the
    basket must run at strata or record level, with only the agent's ownership at higher resolution.
  - A daily 30 m disturbance grid over FS-1 is 449,651 pixels, i.e. 4.9×10^9 pixel-steps over 30 years, about
    individual-tree cost. Fire and wind should be event-driven or run on the 270 m grid FSim uses (E266).
- **Scope:** PU-2 and PU-4.
- **Evidence:** `p01_table.out.txt`; E202, E266.
- **Inference:** arithmetic.
- **Assumptions:** basket size.
- **Defeater check:** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK. I examined whether a reduced-form market (an exogenous
  price path) removes the basket. It does, but then sale-format and merchandising levers become unscoreable and
  timing gains become an artifact of the exogenous process (C05/C06).
- **Resolution:** a basket size from TPO wood-flow (E261).
- **Reversal condition:** basket at or below 0.3M ac.
- **Materiality:** medium.
- **Uncertainty basis:** basket size.

### P01-C16 — compute is not the binding constraint
- **Type:** question / hypothesis.
- **Statement:** With tree records the compute is minutes to hours per policy evaluation. Honest scoring is then
  limited by the number of independently calibrated worlds (growth-response, price-process, carbon-protocol and
  land-price families), not by core-hours. Each world needs data and validation that the accessible evidence lacks
  for L4, L5, L6, L10 and L12.
- **Evidence:** C04–C08, C12.
- **Resolution:** count how many world families can be calibrated from the E249–E251 sources.
- **Materiality:** high.
- **Uncertainty basis:** HYPOTHESIS.

## NUMBERS THAT ARE ILLUSTRATIVE OR UNREPRODUCIBLE (do not use as data)

- **IRR:** the 3.8% IRR reproduces (C01), but its inputs are illustrative. The 333 ac/yr cut against a 28-year
  rotation (E209) is still unexplained.
- **Value recovery and merchandising:** "1–3% value recovery" (E243) and "several $/ton"
  (`deep-research-result-chatgpt.md:658`) are targets with unresolvable citations (MOR_CASE Part C negative
  evidence). I used them only as [REPORT] reference rows.
- **Sawmill +10 BF/t = $5.6M (E219–E220):** the arithmetic checks, but the figure is gross revenue before drying,
  planing and freight, on an illustrative mill.
- **Report stumpage ($8 / $18 / $28):** above Q3-2026 South-wide levels [S]; the mix value is 15% lower today.

## NULL OR BLOCKED PARTS (missing inputs; cheapest resolving step)

- **Sale format (L6):** the per-bidder stumpage effect size. Cheapest step: Bhahurothu (UGA, 2011) and Kim
  coefficients.
- **Destination (L5):** tract-level delivered-price differentials across competing mills. No free delivered series
  exists (E276). Cheapest step: bottom-up from TTPT stumpage plus cut-and-haul tables, or filings.
- **Silviculture (L4):** calibrated loblolly treatment-response surfaces for genetics, fertiliser and density
  (AS-01; E256). Cheapest step: published loblolly fertilisation and genetics trials, plus FIA remeasurement.
- **Overhead (L13):** REIT/TIMO management cost and G&A per acre. Cheapest step: G&A and acreage from EDGAR 10-Ks
  (Rayonier, Weyerhaeuser).
- **Carbon (L10):** a protocol baseline for a Gulf South plantation.
- **Timing (L2):** local stumpage persistence. Not identifiable from short annual series (C06); a panel test is the
  next step.
- **HBU (L9):** the share of acres with HBU and the premium for a Gulf South basket. These are location data, not
  derivable here.
