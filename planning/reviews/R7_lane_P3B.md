# R7 lane P3B — structural sweep of §17–§20 and §26 (2026-11-28)

Lane P3B owns `planning/plan_parts/P3B.md` (§17 woodflow, §18 mills, §19 markets, §20 valuation, §26 DecisionCards
and the PlanOfRecord). Inputs: `R7_RULES.md`, `MO/R7_SWEEP_LANE.md`, the R6 P4 lane's handoff (`R7_lane_P4.md` rows
73–74) and the lead's 2026-11-28 checker update (sentences split only outside parentheses, schedule wording, literal
`fforest <verb>` spelling; `verify_all.py` fails on any undefined type). The R5 probe rows assigned to P3B (8, 12, 26,
28) and the R6 P5 projection handoff were closed first, in the P3B-PROBE task (`R6_register_P3B.md` §5).

Files written: `P3B.md`; `planning/beads/patches_R7_P3B.tsv` (33 rows: 27 done_when, 4 title, 2 depends+). No new
beads, so there is no `beads_R7_P3B.tsv` and BD-790–BD-799 are unused. No allow rows were added. Scratch:
`$BUILD_SSD/tmp/r7_P3B/` (pre-edit copy in `pre/`, patch builder `p2_beads.py`, plan pairs `p2_plan.py`).

## 1. Candidates fixed (35)

Baseline: `check_ownership.py` on the assembled plan after P3B-PROBE reported 34 candidates in §17–§20/§26, plus
`FMT-DECCARD-1#owner`, which is first mentioned in §5 but defined in §26.8 (owner by format section). After the sweep
the checker reports 0 candidates in P3B's sections (29 in total, all owned by other lanes, §3).

| Rule | Subject | Fix (plan end / bead end) |
|---|---|---|
| `crate.contract` | `fforest-capital#contract` | BD-519 (the M4 unlock bead) now says it unlocks the crate in the M4 allowlist with `fforest-capital/CONTRACT.md` (§31.6) and its §31.5 `layers.toml` row (LD7-1) |
| `crate.contract` | `fforest-mill#contract` | BD-370 (the M2 unlock bead), same three items for `fforest-mill`; codes 171/210 written short to stay ≤ 800 characters |
| `verb.unregistered-family` | `woodflow *` (7 keys) | §17.12 `contract compare` and `buck` were tagged M0 but their kernels BD-191 and BD-192 are M1 (`fforest-market` itself lands at M1, BD-190), so both tags now say M1. Registration in `registries/verbs.toml`: contract compare BD-191 (M1), buck BD-192 (M1), check BD-193 (M1), road appraise and reconcile BD-212 (M2), quote and reserve BD-217 (M3, after the GATE-WOOD-05 pass only). BD-191's e2e script is now `e2e/woodflow_contracts.sh`, the name §17.12 uses |
| `verb.unregistered-family` | `mill *` (6 keys) | §18.12 `mill outlet show` was tagged M0, but its T-Outlet kernel BD-197 is M1, so the tag now says M1. Registered by outlet show BD-197 (M1), card check BD-371, curve and option compare BD-372, balance BD-373 (all M2), and kiln run BD-377 (M3, the §18.12 tag; BD-377 owns its e2e) |
| `verb.unregistered-family` | `value *` (5 keys) | §20.11 `value lev` was tagged M0, but its kernel BD-202 is M1 and JT-M1-WEDGE runs it at M1, so the tag now says M1. Registered by lev BD-202 (M1), dcf and compare BD-203 (M1), decompose BD-213 (M2), capital candidate add BD-519 and capital program check BD-522 (M4) |
| `verb.unregistered` | `decision card`, `decision inspect`, `decision voi`, `decision kpi` | (P4 handoff.) §26.11 tagged `card build`, `card list` and `inspect` M1, but the DecisionCard kernel BD-220 is M2 and Journey A (§3.2), which uses them, is M2, so the tags now say M2. Registered by card build/list and inspect BD-220 (M2), voi BD-221 (M2), kpi BD-518 (M4) |
| `verb.unregistered` | `plan check`, `diff`, `draft`, `list`, `packet`, `show`, `status` | (P4 handoff.) BD-222 (M2) registers all seven §26.11 keys; `request-ratification` stays BD-404's (§28.15). BD-222 now also tests the 4,096 B packet cap, which no bead had tested before. Added `BD-223 depends+ BD-222`, because GATE-DEC-02 checks the plan list/show/status anchors |
| `registry.owner` | `FMT-OFFER-1#owner` | BD-191's title names FMT-OFFER-1 (it is the first bead to round-trip it, at M1). Added `BD-193 depends+ BD-191`, because BD-193's FreightCard round-trips the same format (check_ancestry) |
| `registry.owner` | `FMT-LOT-1#owner` | BD-194's title names FMT-LOT-1 (it has the Lot/CustodyEvent goldens) |
| `registry.owner` | `FMT-MKTOBS-1#owner` | BD-196's title names FMT-MKTOBS-1 |
| `registry.owner` | `FMT-DECCARD-1#owner` | (P4 handoff.) BD-220's title names FMT-DECCARD-1 |
| `registry.schema` | `FMT-MILLCARD-1#schema` | §18.9 now has a lead-in directly above the typed rust fence that names the persisted cards (`MillProcessCard`, `CostCurveCard`, `MillOptionCard`, `FibreBalance`, `EmpiricalKilnEnvelope`, `KilnSurface`) and FMT-MILLCARD-1 (LD7-3). Before, prose said only "process, cost, option, balance and kiln cards" |
| `layer.field` (14) | §20.8: `PriceAllocation.deal`, `CapitalCandidate.{id, cashflows, kpis, after_tax}`, `StageSignal.Market.0`, `KpiConstraint.kpi`, `Interaction.{a, b}`, `ConstraintRef.Kpi.0`, `CapitalProgram.{candidates, objective}`, `ProgramResult.{chosen, breaches}` | LD7-4: each S0 block now ends explicitly. Added `// End of S0: fforest-market::value (→ fforest-value, M2) …` after `ValueBridge`, `// fforest-capital (M4, BD-519) …` before `CapitalCandidate`, `// S0 fforest-core::data_contract (BD-700) …, to CvarLimit` replacing an untagged comment, and `// End of S0: fforest-capital (M4, BD-519/BD-522) …` after `CvarLimit`. The S0 sets are unchanged: `CaptureParty` through `ValueBridge`, and `MandateKind` through `CvarLimit` (BD-700's lists). Deal, return and comp types sit in value; candidate, program and financing types sit in capital. No higher-layer type is embedded in S0 |

Hygiene (R5_FIX_LANE edits rule): two split backtick spans that predate this round were reflowed without changing
text: §19.13 GATE-MKT-03 `P(MaterialContradict|Informative) ≤ ½` and §20.5 deal limits
`0.92 × $10m − $0.15m = $9.05m`. Room for the new bead text came from compressing wording only: codes kept as
`FFOREST-REF-nnn` wherever xrefs needs the citation; "FFOREST-REF-195, …-194, …-193 & 192" became
"FFOREST-REF-192…195"; BD-217 drops "Verdict::" and the duplicate "quote/reserve absent".

## 2. Candidates allowed

None. Every P3B candidate was a real gap. The 14 §20.8 layer rows came from the known missing end-of-S0 marker
(LD7-4), and the fix was to the plan text, not an allow row.

## 3. Candidates handed to another lane

| Subject | Owner | Exact handoff |
|---|---|---|
| `Evidence.ScaleTicket.lot: LotId` (layer.field) | P3A (§14.4 `Evidence`, K1). `LotId` is K2 (§17.9) | In `P3A.md` replace `    ScaleTicket { lot: LotId, product: ProductClass, green_tons: Qty, mc_basis: MoistureBasis },` with `    ScaleTicket { ticket: ScaleTicketRef /* §17.9 CustodyEvent::Scale joins its LotId */, product: ProductClass,` + newline + `        green_tons: Qty, mc_basis: MoistureBasis },`. `ScaleTicketRef` is an S0 `fforest-core::ids` newtype (§12.4), and §17.9 `CustodyEvent::Scale(LotId, ScaleTicketRef)` already joins ticket and lot, so K1 belief evidence does not need the K2 lot id. BD-150/BD-151 do not spell the field, so no bead change is needed. P3B does not move `LotId` down (the other LD7-4 option), because S0 would then need a §12.4 row and a WP-01 owner |
| `fforest-belief`, `fforest-cards` `#contract` | P3A (first user BD-150, WP-05) | LD7-1 wording on the WP-05 unlock bead |
| `fforest-carbon#contract`, `fforest-obligations#unlock/#contract`, `fforest-hazard#unlock/#contract` | P3C (§21–§23) | LD7-1 |
| `acct *`, `field *`, `obligations *`, `risk contrast/insurance/transmission#early` | P3C (§25, §24, §23, §21) | `acct *` must include `acct qoe --entity N --period P --rules-version E --basis B` (R6 P3B §5.2 item 3) |
| `schedule *` | P3A (§16) | LD7-2 |
| `doctor#late` | P4 (§29) | — |
| `registries/rights_compat.toml`, `FMT-CONTRACTOR-1`, `FMT-FAKEY-1`, `FMT-CASHBRIDGE-1`, `RightsBundle.rights: FootprintRef` | P3C | — |
| `registries/measurements.toml`, `FMT-LB-1`, `FMT-BELIEF-1`, `FiaPairCorpus.evalids`, `FiaPairTree.species`, `BcPlotPairTree.species` | P3A | — |

The lead's earlier examples `fforest-effects` (P4), `fforest-fsim-worker` (P5) and `Charter.kpis: KpiDef` (P4, now
`KpiRef`) no longer appear in the checker output; those lanes closed them.

## 4. Probe rows closed

| Probe R5 §9.2 row | Status | Where |
|---|---|---|
| 8 (BD-190 tombstones, BD-180 race, 308 at M1) | Closed on the P3B side; the BD-180→BD-190 edge (README named-interface row) and the M0 308 seed (BD-040) are with the lead/P4 | `R6_register_P3B.md` §5, §5.2 items 1–2 |
| 12 (perturbed HHI, PartialEq, `market *`) | Closed | §5; `r6_P3B_checks.py` |
| 26 (window-total dispatch forecast, quantiles, CELL-FCST fields, deadband) | Closed | §5; `r6_P3B_checks.py` |
| 28 (K4 → acctpack edge, QoE DTOs, BD-516 deps, `acct qoe` flags) | Closed on the P3B side (S0 `QoeCheckReport`, injected); the §25.3/§25.4/§25.6 text is with P3C | §5.2 item 3 (`$BUILD_SSD/tmp/r6_P3B/handoff/p3c_row28.py`) |
| R6 P5 handoff (§19.9 projects §33.8 receipts, capacity, `facility_group`, `AnalogFringe`, event clock) | Closed | §5 |

## 5. Checks (`verify_all.py --out-dir $BUILD_SSD/tmp/r7_P3B/verify`)

| Check | Result |
|---|---|
| assemble `--out` / `--check` | problems=0 / problems=0 |
| gen_registers | problems=0 |
| check_xrefs | 0 problems. An intermediate run flagged 189/199 as uncited after BD-522 was shortened; the `FFOREST-REF-` spellings were restored |
| repro scripts | all drift=0 (incl. `r6_P3B_checks.py`) |
| check_types | defined=3066, undefined=0 |
| gen_beads | 593 beads, 1,855 edges, 0 cycles, 0 warnings |
| check_ancestry | 0 candidates (BD-193 → FMT-OFFER-1 fixed by `depends+ BD-191`) |
| check_edges | 0 candidates |
| check_ownership | 29 candidates, 0 in §17–§20/§26 (crate 7, verb 8, registry 9, layer 5; owners in §3) |
| **VERIFY** | **clean** |

Bead milestones are unchanged by the two new edges (BD-193 M1 after BD-191 M1; BD-223 M2 after BD-222 M2). Every
registering bead is at or after its key's definition tag and is the key's first user (no `verb.early`/`verb.late`).

## 6. Net bytes

| File | Before R7 | After | Net |
|---|---:|---:|---:|
| `P3B.md` (R7 edits) | 166,697 | 167,040 | +343 |
| `P3B.md` (P3B-PROBE, counted against R7's cap) | 164,688 | 166,697 | +2,009 |
| **P3B lane total vs +12 KB (LD7-6)** | | | **+2,352** |

No line over 118 characters was added (the three over 118 are older register rows), and no backtick span is split.

R7 LANE P3B DONE planning/reviews/R7_lane_P3B.md
