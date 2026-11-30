# Revisions to the comprehensive plan from the Gemini deep research

Date: 2026-11-30. Source: [`deep-research-result-gemini.md`](deep-research-result-gemini.md) (cited as "Gemini §N" by its
section headings). The revisions were applied to the beads with `br`; the plan markdown itself is unchanged.

## Evidence rule

Every Gemini figure is **[U]**: literature that has not been verified locally. Gemini labels many of its own numbers
"bounded estimates", and its "Verified" table captions are not verification here. [U] figures enter only as:

- scenario ranges and prior bands;
- plausibility fixtures;
- seed rows that carry their evidence class.

They never enter as calibration truth, pinned known answers, or defaults on a Real-anchored path. Numbers marked
**DERIVED** are exact arithmetic on stated inputs and can be tested exactly. Examples: OSB 3/8″ vs 7/16″ = 6/7; sheet
price × 31.25 = $/MSF; Doyle (D−4)² at 6/10/14/18/24″ = 4/36/100/196/400 BF; CNS − pulp = $16.78 − $5.18 = $11.60/t.

## Where the edits are

- **Revised beads.** Each description ends with `## Revisions from Gemini deep research (2026-11-30)`, and its
  acceptance criteria gain one line starting `Gemini revisions (2026-11-30):`.
- **BD-171.** Its description was already at the 40 KB bound, so it keeps only the acceptance line. Its content moved to
  BD-181.

## New beads

| Bead (br id) | What | Depends on | Blocks |
|---|---|---|---|
| **BD-908** (`ff-wp-11-a07.1`) | §19/§18 named stress-scenario library and cross-participant margin-incidence report. Seven shocks (+ hurricane via BD-475) composed from existing events, families and cost cards. Tests are sign patterns, not levels. | BD-199, 200, 372, 373, 910 | BD-475 |
| **BD-909** (`ff-wp-06-fyq.1`) | §17.4–§17.5 executed vs prescribed sort: `LoggerPayScheme`, `SortCompliance` world condition, stump-to-ticket audit. Exact KA: a $3/t sort bonus at compliance 0.9 nets +$776 on 1,000 t. | BD-191, 192, 195 | BD-227 (KILL-WOOD-1), 488, 489 |
| **BD-910** (`ff-wp-06-fyq.2`) | §19.3 deliverable-supply filters: FIA inventory → basket-deliverable supply through five ordered filters (willingness, set-aside, seasonal operability, diameter/form, capacity as a final minimum). Exact KA: 1.0M t → 450,000 t, capacity binding. | BD-199, 195 | BD-908 |

br gave the new beads hierarchical child ids because they were created with `--parent`; their BD numbers are in
`external_ref`.

## Revised beads, by theme

**Wood basket, haul and custody**

| Bead | Change |
|---|---|
| BD-193 | Basket is a drive-time isochrone on the road graph, not a circle. Haul $/ton-mile and product-radius priors. Payload from jurisdiction/season `PayloadRule` rows. Mill-queue and woods-load minutes split out. Seasonal access classes (wet season, mud season, frozen ground, breakup). |
| BD-194 | Season-dependent stain onset: summer sawlogs stain in 2–3 wk and are sawmill-unusable after 8–10 wk; pulp accepts storm wood for ~8 mo. `WetDeck` yard treatment. Acceptance windows force reroute or `Dispose`. |
| BD-195 | Contractor P&L fixture drives `Active → Stressed → Exited`. Exit is hysteretic: re-entry needs a declared lag and capital. Crews are basket- and terrain-specific. Logging capacity can bind before inventory does. |
| BD-910 | Deliverable-supply filters (new). |

**Merchandising and contracts**

| Bead | Change |
|---|---|
| BD-192 | DP value is labelled prescribed-sort value; executed value comes from BD-909. |
| BD-703 | Maximum-diameter qualifications (debarker/headrig throat), so price is non-monotone in DBH. Grade-graduation ladder fixture: pulp → CNS 3.24× → saw 4.61× → poles 8–10×. |
| BD-211 | Seller `SellerInformation` and `Representation` world parameters. Unrepresented owners net 20–40% less; cruised sealed bids clear 15–30% higher. Bidder-count stress adds 16. A WSA emits an encumbrance reference. TMS-indexed WSA formulas are Contract terms, never a mirrored series. |
| BD-488 | Stump-to-ticket sort-ratio audit flags CNS→pulp and pole→saw leakage. |
| BD-489 | Work orders record their `LoggerPayScheme`. |
| BD-909 | Executed vs prescribed sort (new). |

**Markets and prices**

| Bead | Change |
|---|---|
| BD-199 | Outlet absence is a typed state (no thinning market in pulp-closure basins), never a low price. Oligopsony and closure fixtures. Mill entry uses the same Layer-1 machinery as closure once capacity is bound. |
| BD-200 | New `BindingStageIncidence` family: rents go to the binding stage (2020–22 lumber spike with flat stumpage). Entry/closure response seeds. Pass-through lag rows. Catches the misreading "lumber rallies lift Southern stumpage". |
| BD-196 | Basis-bridge KAs (OSB thickness 6/7, sheet→MSF ×31.25), grade-mix drag, prompt-pay, list-to-net rebates, width/regional spreads never netted. Trade-stack rows stay sensitivity-only until evidenced Implemented. No stumpage hedge (thin CME LBR, SYP non-deliverable). Catches the misreading "headline print = mill realization". |
| BD-429 | Gemini's three falsifiable triggers become candidate conditional forecast questions: Southern sawtimber inflection, US–Canada settlement, woody SAF demand. The TMS-defined trigger must resolve on public series or be recorded unresolvable (TMS is T4). |
| BD-908 | Stress library and incidence report (new). |

**Mills**

| Bead | Change |
|---|---|
| BD-372 | Shutdown, stay-in-business and greenfield threshold seeds, with the ordering checked. Curtailment hysteresis (mothball, idle, restart $ and lag). Sustaining-capex norms. Practical capacity 90–94% of nameplate. |
| BD-373 | Mass-balance fixture per MBF; the rounding residue is reported. Chip-outlet coupling: the sawmill halts when chip storage fills (~48 h). Pulp-closure chip-freight shock. Byproduct radii. Bioenergy and pellet announcements are unverified optionality. |
| BD-371 | LRF/CRR by mill vintage. Overrun is log-rule bias. OSB furnish rejects chips and sawdust. |

**Growth, regimes and measurement**

| Bead | Change |
|---|---|
| BD-181 | Overdue-thinning response comes from a BD-171 card row, not an ad hoc penalty. 2024 ACES regime cost seeds. Hardwood high-grading trap. |
| BD-171 | Acceptance line only: a treatment-timing response row exists. |
| BD-622 | ALS vs cruise error seeds. Tree-level diameter and species claims from ALS alone are refused. |
| BD-887 | LiDAR as fixed mobilization + per-acre cost, so it is bought at 100k ac but not at 1,500 ac. |
| BD-036 | Gemini log-rule table as a cross-check, not the OPEN-UNIT-1 pin; the Doyle column is DERIVED. Price conversion factors are never constants. |
| BD-244 | PX-20 high-grading seed (~50-year value loss). |

**Valuation, capital and liabilities**

| Bead | Change |
|---|---|
| BD-213 | Five-component return decomposition. `biological_growth` splits into volume growth + grade graduation, and `price_land_reval` into stumpage price + land/HBU; the exact sum is kept. Appraisal-smoothing label. Regional-average comps trap. |
| BD-202 | Bare-land check: when market bare land exceeds timber-only LEV, report both the implied rate and the optionality gap. |
| BD-520 | Case Study 1 acquisition pair (Tract A vs pulp-closure Tract B) as a structural ranking fixture. Diligence question bank on the acquisition card. Legacy environmental diligence. |
| BD-521 | TIMO fund-life forced disposition windows reported as mandate cost. HBU-proceeds recycling tracked. |
| BD-802 | Site kinds: wood-preserving/dip tank (RCRA F032/F034/F035), CERCLA, PFAS. `NotAssessed` is never clean. |
| BD-481 | Rights rows for CCS pore space (coexists), solar option → lease (exclusive on its footprint), easements extinguishing HBU and solar, and WSA encumbrance. Catches the misreading "stack timber + HBU + solar + carbon on one acre". |
| BD-480 | IFM priors (buffer, leakage, permanence, fees) for unpinned protocols only. Fees are separate leaves. Carbon wins on stranded, steep tracts. |
| BD-475 | Two-phase disaster priors (salvage discounts, logger productivity, scarcity premium). Insurance vs diversification. Registers the hurricane in BD-908. |

**Accounting, KPIs and trials**

| Bead | Change |
|---|---|
| BD-515 | Adjusted EBITDDA is not FCF: subtract capitalized reforestation. Catches that misreading. |
| BD-516 | Fixture seeds for the five Gemini QoE traps, including transfer pricing at depletion vs market. |
| BD-509 | The TRS asset limit becomes edition-dated: 20% → 25% for tax years after 2025-12-31 per Gemini (OBBBA §70439) [U]. The plan's existing "TRS 20%" row stays under OPEN-ACCT-1 verification. |
| BD-583 | KPI seed rows: sawlog G:D by cohort (red flag < 0.85× for 3+ years), FCF/ac bands, replanting red flag, payload and turn time, winter-accessible share. An aggregate-only G:D is rejected. |
| BD-624 | ROI-isolation protocol: `Switchback` assignment, a frozen benchmark price vector by digest, cohort stratification, and no month-over-month EBITDA estimands. |

All five investor misreadings in Gemini §25 now have a named guard and a planted acceptance line: BD-196, BD-213,
BD-515, BD-200 and BD-481.

## Checked and already covered (no bead change)

- **Real vs nominal rates:** §8.3 ("nominal rates go with nominal flows and real with real").
- **Log-rule typing and no universal conversion:** ADR-UNIT-03 and E234.
- **Moisture basis:** BD-032.
- **Contractor solvency states, cross-ownership commitments and seasonal downtime:** §17.5 and E215.
- **Glut-then-shortage disturbance transmission and insurance only as declared scenarios:** ADR-RISK-08.
- **Growth-to-drain by age and product class:** §14 and IW-03.
- **QoE classes** (over-cutting, one-off sales, transfer pricing, starved maintenance, working capital): BD-516's nine
  checks.
- **Cruise/scale/conversion reconciliation:** BD-176 and BD-488.
- **Outlet HHI and Layer-1 closure:** BD-199.
- **Bidder-count stress and auction formats:** BD-211.
- **Mill run/idle/close option with restart lag:** BD-372.
- **Rights double-counting check:** BD-481.
- **Separate appraisal, transaction and listed-equity lanes:** BD-213.

## Not adopted

- **Gemini's ownership and producer tables** (Gemini §3 Tables 4A–4C) and company-specific figures. No bead needs them
  now; FS-3 world catalogs may cite them later as [U].
- **Gemini's point estimates as defaults anywhere.** They seed ranges only, as above.

## Validation

- `python3 -I planning/tools/br_check.py --workspace . --phase B3 --beads planning/beads/beads.tsv --removals
  planning/beads/br_edge_removals.tsv` → `problems=0` (648 issues).
- `br dep cycles` → none.
- `bv --robot-insights` → cycles `[]`, cluster density 0.0054.
