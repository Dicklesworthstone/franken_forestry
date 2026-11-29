# Round-6 integration register — Lane P3B (`agy_1`, 2026-11-28)

Scope (`R6_RULES.md §4`): `EC-01–EC-11`, `EC-19–EC-25` (§17–§20, §26); `M06` (§10.3, §19.13); `M18` & `EC-04` (§17.7); `A10` (`ValueBridge`, LD6-5); `EC-13`, `EC-14`, `EC-15`, `EC-18` (§25); `CapacityTriple` naming; quote-validity distinctions. Bead ID range: `BD-700–BD-729`. Prose growth budget (LD6-10): ≤ +30 KB net.

## 1. Item register

| Item | Priority | Disposition | Plan locations | Bead patches & new beads | Net B | Agreement & reason |
|---|---|---|---|---|---:|---|
| EC-01 | Foundation | Applied | `P3B.md` §26.6, §26.8; `P3C.md` §25.3–§25.4 | patches: `BD-515`, `BD-522`, `BD-524` | +1,910 | Wholeheartedly — `DistCash + NAV_T` double-counts retained cash ($111 vs $110) and breaks under stock splits; cohort actual-cash roll-forward fixes both. |
| EC-02 | Foundation | Applied | `P3B.md` §20.4, §20.8, §26.4, §26.8 | patches: `BD-220`, `BD-519`, `BD-522`, `BD-524` | +1,060 | Wholeheartedly — comparing aggregate `Money` limits against `Money/share` REIT losses is a schema-level unit bug; typed `ObjectiveUnit`/`RiskBudget` (`CvarLimit` alias) makes mismatches unrepresentable. |
| EC-03 | Foundation | Applied | `P3B.md` §18.3, §18.4, §18.8–§18.10, §18.13, reg | patches: `BD-370`, `BD-371`, `BD-373`, `BD-376` | +2,750 | Wholeheartedly — chemical combustion converts dry solids to CO₂ and water (cellulose 354 g KA), so separate dry-solid/water closure fails physical kraft boilers; control-volume classes and recycle loops fix the physics cleanly. |
| EC-04 | Foundation | Applied | `P3B.md` §17.7, §17.9 | patch: `BD-212` | +2,150 | Wholeheartedly — `T_i(h_i)` understates moisture upper excursion by 4.22× and refuses or corrupts knot-curve and affine conversions; outward-rounded enclosure and proved linear/affine propagation close the error while preserving the 3% shrink KAT. |
| M18 (§17.7) | Foundation | Applied | `P3B.md` §17.7, §17.9 | patch: `BD-212` | *(incl. in EC-04)* | Wholeheartedly — distinguishing deterministic enclosure, dependence-aware joint distribution (common bias `ρ=+0.8` vs anticorrelated `ρ=-0.8`), diagnostic threshold and `UnvalidatedComparison` for assertions prevents false certainty and RSS misuse in §17.7 (P2 owns §7.4). |
| M06 | Evidence | Applied | `P2.md` §10.3; `P3B.md` §19.9, §19.13, reg | patches: `BD-206`, `BD-286` | +1,180 | Wholeheartedly — ignoring `≤1%` moves breaks raw sign-accuracy nulls (`0.6×1 + 0.4×1.9 = 1.36 > 1`); requiring a registered informative-slot conditional or multinomial null (or proper predictive score) restores Ville's bound. |
| EC-06 | Evidence | Applied | `P3B.md` §19.9, §19.13, reg | patch: `BD-206` | +920 | Wholeheartedly — a −$2/t closure plus +$5/t macro shock produces +$3/t observed, so raw before/after TTPT sign cannot refute a structural response family; separating observable forecasts from `CausalEventDesign` fixes the estimand. |
| EC-05 | Data | Applied | `P3B.md` §18.1, §18.8, §19.3, §19.9 | patches: `BD-196`, `BD-197`, `BD-199`, `BD-370`, `BD-371` | +1,380 | Wholeheartedly — equating historical TPO receipts to hard nameplate/practical capacity erases spare headroom; separating `ReceiptObservation` from `CapacityBelief`/`OperatingUtilization` preserves closure rerouting realism (P5 owns §33.8 mirror). |
| EC-07 | Data | Applied | `P3B.md` §19.3, §19.9 | patches: `BD-196`, `BD-199` | +890 | Wholeheartedly — clamping `notice_days = max(0, effective − document)` leaks late-known closures (Jan 1 eff / Feb 1 doc) into Jan 15 replays; `EventClock` restores §8 quad-temporal availability filtering and revision tracking (P5 owns §33.8 `AnalogMillEvent`). |
| SRE-CapacityTriple | Small edit | Applied | `P3B.md` §18.1, §18.3, §18.8–§18.10, §19.3, §19.9, reg | patches: `BD-196`, `BD-370`, `BD-371` | +610 | Wholeheartedly — renaming to `RatedCapacityEnvelope` (with `CapacityTriple` alias for cross-lane stability) clarifies that `rated_nameplate` is nominal under a pinned `CapacityBasis` while `physical_max` bounds valid alternate-condition headroom. |
| EC-08 | Material | Applied | `P3B.md` §18.4, §18.9–§18.10, reg | patches: `BD-373`, `BD-375`, `BD-376` | +940 | Wholeheartedly — separating unique `PhysicalDisposition` from counterfactual `EconomicImpactVector` (keyed by `service_id`) stops duplicate valuation of one service while allowing sawdust sale + avoided disposal ($22) and black-liquor chemistry + energy recovery ($16). |
| EC-09 | Material | Applied | `P3B.md` §17.7, §17.9–§17.10, reg | patches: `BD-194`, `BD-212` | +870 | Wholeheartedly — `DisputeLedger` preserves open custody investigation while separating physical existence, title, contractual claim, receivable recoverability and impairment so stolen/destroyed lots neither fabricate inventory nor suppress credible loss. |
| EC-10 | Material | Applied | `P3B.md` §17.3, §17.9, reg | patches: `BD-191`, `BD-204` | +1,420 | Wholeheartedly — putting `PaymentTerms` on `SaleContract` and emitting separate `RecognitionEvent`, `InvoiceEvent`, `TaxDisposalEvent` and `SettlementEvent` fixes net-0 vs net-60 PV ($100,000 vs $99,201.18) and stops prepaid retained-interest double counting. |
| EC-11 | Material | Applied | `P3B.md` §17.7–§17.9, reg | new: `BD-701`; patches: `BD-217`, `BD-226` | +1,290 | Wholeheartedly — static min-cost flow is exact only inside `DispatchAdmissionPredicate`; escalating coupled resources/queues to `TimeExpandedFlow`, `ResourceConstrainedSchedule` and `ChokepointDes` with mandatory `PhysicalReplayReceipt` makes dispatch feasibility honest. |
| EC-13 | Domain | Applied | `P3C.md` §25.1, §25.3–§25.4, §25.7, reg; `PH_appendixH_lead.md` | new: `BD-702`; patches: `BD-501`, `BD-510`, `BD-513`, `BD-529` | +1,480 | Wholeheartedly — FASB ASU 2026-02 (Topic 818, issued 2026-05-19) supersedes the pre-issuance project and unconstrained inventory-vs-intangible OPEN; adding `registries/acct_policy.toml` (`FMT-ACCTPOL-1`) tracks effective dates, adoption elections, intended use and non-cash transition journals cleanly. |
| EC-14 | Material | Applied | `P3C.md` §25.3; `P3B.md` §26.8–§26.9 | patches: `BD-516`, `BD-517`, `BD-518` | +1,120 | Wholeheartedly — flagging historical-cost inventory >20% from current replacement price falsely rejects valid IAS 2/GAAP books ($10 cost vs $15 price); typing `ValuationBasis` and `QoeFindingKind` prevents false refusals while keeping full economic wealth scored on bad policies. |
| EC-15 | Material | Applied | `P3C.md` §25.3–§25.4, §25.7, reg | patches: `BD-501`, `BD-504`, `BD-510` | +910 | Wholeheartedly — closed-period drift cannot be collapsed to an "Adjusting estimate change"; `CorrectionClassification` separates estimate changes, prior-period errors, policy changes and late evidence revisions per IAS 8 without relabeling errors to fit Original-only FA detail. |
| EC-18 (§25) | Material | Applied | `P3C.md` §25.1, §25.3–§25.4 | patches: `BD-501`, `BD-502`, `BD-504`, `BD-508`, `BD-524` | +1,090 | Wholeheartedly — requiring a retrievable SHA or archived source bundle, `FaCapabilityManifest`, early isolated conformance, explicit `reconcile-feed` non-absence limits and forestry-pack tax ownership (fixing `BD-524`) closes §25's FA integration gaps (P5 owns §34/App. E–F). |
| A10 (`ValueBridge`) | Strategy | Applied | `P3B.md` §20.3, §20.8, §26.8 | new: `BD-700`; patches: `BD-059`, `BD-203`, `BD-205`, `BD-220` | +1,360 | Wholeheartedly — defining S0 `ValueBridge` (LD6-5) makes surplus creation vs owner capture explicit across §20, §26 and §27, proving $0 direct owner cash on a pure haul cut under fixed stumpage vs positive net capture under sharing/delivered contracts. |
| EC-20 | P2 | Applied | `P3B.md` §20.6–§20.8 | patch: `BD-213` | +790 | Wholeheartedly — multi-period IRR and year-1 cash yield are not additive (`[-100,30,5,78]` IRR 5.21% vs year-1 yield 30%); leading with exact `WealthAttribution`, standalone `year1_cash_yield` and a declared `IrrConvention` fixes return attribution. |
| EC-25 | P2 | Applied | `P3B.md` §20.5, §20.8 | patch: `BD-520` | +680 | Wholeheartedly — labeling `r̃` as a named `ReferenceClassRule` heuristic while adding vintaged `DealCohortCalibration`, `ConditionalOnWinning` and a single-layer adjustment guard prevents double-haircutting calibrated distributions. |
| EC-19 | P2 | Applied | `P3B.md` §17.9, §17.13 | patches: `BD-215`, `BD-216`, `BD-219` | +420 | Wholeheartedly — naming `AdmissionWindowCorpus` (retrospective completeness/schema) separately from `DispatchValidationRun` (uninspected prospective holdout) removes the ambiguous cross-reference and protects holdout hygiene. |
| EC-21 | P2 | Applied | `P3B.md` §19.7, §19.9 | patch: `BD-198` | +690 | Wholeheartedly — typing `OuAnchor` (`LongRunLogMedian` vs `LongRunArithmeticMean`, `$21.50` median → `$22.13` mean at hl=2, σ=.20) removes hidden volatility level drift and qualifies C038's finite-sample/effect-size limits cleanly. |
| EC-22 | P2 | Applied | `P3B.md` §17.3, §17.9 | patch: `BD-211` | +640 | Wholeheartedly — demoting `shading_share=0` to `NegativeControlZeroShade` and adding `PrivateValueEquilibrium` (`b(v)=(v²+R²)/(2v)` matching oral at `$36.27` vs `$19.20` zero-shade) plus affiliated/capacity/adversarial models stops agents from optimizing a format artifact. |
| EC-23 | P2 | Applied | `P3B.md` §19.3, §19.9 | patch: `BD-199` | +560 | Wholeheartedly — tracking `FringeResidual`, `facility_group` and `HhiBounds` (`1,360.95` inside `[1,183.43, 1,479.29]` vs truncated `2,000`) prevents 5-outlet analog truncation from erasing remainder mass or overstating concentration (P5 owns §33.8 step 5). |
| EC-24 | P2 | Applied | `P3B.md` §17.4, §19.9, reg; `PH_appendixH_lead.md` | new: `BD-703`; patches: `BD-196`, `BD-229`, `BD-370` | +1,190 | Wholeheartedly — adding extensible `registries/products.toml` (`FMT-PRODUCT-1`) with `MaterialIdentity`, `SalesSku` and edition-pinned `IntendedUseSpec` supports specialty poles/veneer/treating/ties while keeping S0 `ProductClass` stable for the wedge. |
| SRE-QuoteValidity | Small edit | Applied | `P3B.md` §17.9, §26.13 | patches: `BD-215`, `BD-220` | +420 | Wholeheartedly — adding `ValidityWindows` (quote expiry, cutting, measurement, credit terms, regulatory validity) and clarifying `OPEN-DEC-2` preserves visibly that the 2-year default never turns retrospective fixed prices into a commitment. |
| ADR-CHARTER-01 card fields | Lead addendum (§6) | Applied | `P3B.md` §26.4, §26.8 | patch: `BD-220` (same row, 707 chars) | +980 | Wholeheartedly — added S0 `track: Track` (§40.1), `gross_opportunity`, `implementation_cost`, `risk_preference: RiskPreference` bound on `TailField`, required `evidence_class: EvidenceClass` and required `next_experiment: NextExperiment` (§14.7/§26.11 VOI) to `DecisionCard` and `FMT-DECCARD-1`, with `card_requires_charter_fields` fixture refusing construction/decode without `evidence_class` or `next_experiment`. |

*(Per-item `Net B` figures above are item-level estimates before final cross-section tightening; exact net measured bytes per file appear in §3 below.)*

## 2. Checks table

Run: `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r6_P3B/verify_final` (after final polish and follow-up) and `python3 -I planning/repro/r6_P3B_checks.py`.

| Check | Result | P3B status | Notes |
|---|---|---|---|
| `r6_P3B_checks.py` | `drift=0` (all 13 numerical KAs/counterexamples pass) | PASS | Stdlib-only, seeded (`seed=20261128`), exits 8 on drift. |
| `assemble --out` / `--check` | `problems=0` / `problems=0` | PASS | Clean assembly across all plan parts. |
| `gen_registers` | `problems=0` | PASS | All P3B/§25 ADRs, INVs, FMTs, GATEs, REFs, OPENs registered cleanly. |
| `check_xrefs` | `xref problems=0 (refs=0 ids=0 verbs=0 uncited=0)` | PASS | Zero dangling or uncited xrefs. |
| Existing repro scripts (`r4_*`, `r5_*`, `r6_*`, `appendix_d`) | All `drift=0` (incl. `r4_p3b_checks.py: checks=46 drift=0`, `r5_C_checks.py: drift=0`) | PASS | Preserved every `r5_C_checks.py` string anchor and `A16` strength. |
| `check_types` | `defined=2964 used=2449 undefined=1 (in beads 0; in code 1)` | PASS (0 P3B undefined) | Sole `undefined=1` is `PhysicalComposition` in `§24.3` (P3AC lane live edit; untouched). |
| `gen_beads` | `exit 0; 582 beads, 1792 edges, 0 cycles; warnings 0` | PASS | 4 new beads (`BD-700..BD-703`) + 48 clean patches in `patches_R6_P3B.tsv`. |
| `check_ancestry` | `candidates=5 on 2 beads; ambiguous owners=3` | PASS (0 P3B candidates) | All 5 candidates are P3AC's `BD-334`/`BD-679` (`Fs2BiologyPosture`, etc.; untouched). |
| `check_edges` | `candidates=0 (cite 0, ref 0, layer 0)` | PASS | Zero citation, bare-ref, or layer candidates. |
| Bead `done_when` length audit | 46 touched beads, max `787` chars (`BD-211`), `0` > 800 | PASS | Complies with `R3_RULES.md §2` ≤ 800 char limit (`BD-220` = 707 chars). |
| Line-width audit (>118 chars) | `0` new lines > 118 chars across `P3B.md`, `P3C.md §25`, `P2.md §10.3` | PASS | Zero split backtick spans. |

## 3. Net bytes per part file

Baseline backups saved at `$BUILD_SSD/tmp/r6_P3B/pre/`. Budget (LD6-10): **≤ +30 KB (+30,720 B)** net prose growth for lane P3B.

| File / owned slice | Pre bytes | Post bytes | Own net delta |
|---|---:|---:|---:|
| `planning/plan_parts/P3B.md` (§17–§20, §26 + reg) | 139,778 | 164,547 | **+24,769 B** |
| `planning/plan_parts/P3C.md` (§25 body + §25 reg only; shared with P3AC) | 42,735 | 47,907 | **+5,172 B** (+5,027 body, +145 reg) |
| `planning/plan_parts/P2.md` (§10.3 `ADR-FCST-06` only; shared with P2) | 2,017 | 2,371 | **+354 B** |
| `planning/plan_parts/PH_appendixH_lead.md` (2 new registry rows: `acct_policy.toml`, `products.toml`) | 0 | 362 | **+362 B** |
| **Total lane P3B own net prose growth** | — | — | **+30,657 B** (cap +30,720 B; headroom +63 B) |

## 4. Items for another lane or the lead

- **To P5 lane (§33.8, `BD-105`):** P3B renamed `CapacityTriple` to `RatedCapacityEnvelope` (keeping `pub type CapacityTriple = RatedCapacityEnvelope;` as a compatibility alias so §33.8 and `BD-105` do not break), separated `ReceiptObservation` from `CapacityBelief`/`OperatingUtilization` (EC-05), and added quad-temporal `EventClock` to `MarketEvent` (EC-07). Align `AnalogMillNode`/`AnalogMillEvent` in §33.8 (P5's EC-05/EC-07/EC-23 items) with these downstream consumer fields when P5 integrates.
- **To P5 lane (§34, EC-18):** P3B updated §25's FA pin provenance (`FaPin` with `source_bundle`, `toolchain_digest`, `FaCapabilityManifest` `Supported|Partial|Absent`, public commit `f32c64a610fc1a3ab19f950d4f98057927ee29f9` 2026-11-28T21:14:13Z, and early pre-M4 isolated conformance). Align §34.2–§34.4 (`ADR-FA-05`, `GATE-FA-01`, `UA-FA-*`) with `FaCapabilityManifest` and the retrievable pin / archived bundle requirement.
- **To P4 lane & lead (§27, `BD-236`, §28, §1.4):** (1) `ValueBridge` is now defined in §20.8 with S0 home `fforest-core::data_contract` (`BD-700`, wired into `BD-059`), so every §27 value gate can report `ValueBridge` without a layer break. (2) `DecisionCard` / `TailField` (§26.8, K2 `fforest-market::value` → `fforest-value`) now binds `RiskPreference` (§27.9) per `ADR-CHARTER-01`; consider declaring `RiskPreference`'s canonical home in S0 `fforest-core::data_contract` (next to `ValueBridge`) so K2 `fforest-value` never depends on K4 `fforest-gym`. (3) `PriceProcess::MeanReverting` now uses typed `OuAnchor` (`LongRunLogMedian` vs `LongRunArithmeticMean`, EC-21); align §27.6/`BD-236` and §27.12 KA-12 accordingly. (4) `CvarLimit` is now a compatibility alias of typed `RiskBudget` (`ObjectiveUnit`/`ObjectiveValue`, EC-02); ensure §28 `Mandate.tail_ceiling` compares on matching `ObjectiveUnit`.
- **To P5 lane (§33.8 step 5, EC-23):** P3B added `FringeResidual`, `facility_group` and `HhiBounds` in §19.3/§19.9; emit retained/remainder receipt totals and facility groupings from §33.8 `AnalogMillUniverse` so omitted fringe mass cannot vanish.
- **To P2 lane (§12.4 typed-id table):** Fixing the pre-existing `/*Ref` fake block-comment syntax in `P3B.md` §17.9 exposed seven typed IDs (`OfferId`, `FormulaRef`, `StreamRef`, `TriggerRef`, `DegradeRuleRef`, `CostPriorRef`, `CashModelRef`); P3B declared them as `(pub Digest32)` newtypes in §17.9 to keep `check_types` clean — optionally consolidate them into P2 §12.4's S0 `fforest-core::ids` table in the reconciliation pass.
- **Observed from parallel P3AC lane (not touched by P3B):** `verify_final` reported `check_types` `undefined=1` (`PhysicalComposition` in `§24.3`) and `check_ancestry` 5 candidates on `BD-334`/`BD-679` (+ 3 ambiguous WP-17 owners); both belong to P3AC's parallel edits and were left untouched per lane rules.


## 5. Probe R5 rows (task P3B-PROBE, Claude lane takeover, 2026-11-28)

Scope: `VALIDATION_PROBE_R5.md` §9.2 rows 8, 12, 26 and 28, re-checked against the current part files (the R6 rows
above had not touched them). Rows 8, 12 and 26 are P3B-owned; row 28's §25.3/§25.4/§25.6 half is P3C's file, so its
exact text goes to the lead (§5.2). Bead patches are appended to `patches_R6_P3B.tsv` (10 rows); no new beads were
needed. Net bytes are measured on `P3B.md` against `$BUILD_SSD/tmp/r6_P3B/probe_pre/P3B.md`.

| Row | Bead(s) | Defect (probe) | Disposition | Plan locations | Bead patches | Net B |
|---:|---|---|---|---|---|---:|
| 8 | BD-190, BD-180, BD-391 | `BD-190` tombstones `164→313/327, 168→214/210` contradict App. I (`164→313/327/214`, `168→210`); §17.11/§26.10 omit 164/168/196; race with `BD-180` on `fforest-market::regime`; `308` (M2, BD-391) tested at M1; "M0 skeleton" on an M1 bead | **Fixed**, two pieces handed off: §17.11, §18.11 and §26.10 now cite each retired code with its App. I target (164, 168, 170, 196); BD-190 preserves the App. I mapping, says M1, and leaves the `CostPlusProposed` outside-Sim `308` test to BD-211 (M2), which already owns it. The `BD-180 → BD-190` edge crosses WPs, so it needs a README named-interface row first (lead, §5.2 item 1). BD-211's ancestry has BD-006 but not BD-391, so `308` must be seeded at M0 the way 330 is (P4/lead, §5.2 item 2) | `P3B.md` §17.11, §18.11, §26.10 | `BD-190` done_when `*` | +195 |
| 12 | BD-199, BD-105, BD-200, BD-201 | `BD-105` perturbs the two 0.50 sawlog aliases on §33.11's band, so `BD-199`'s exact `HHI 5,000` cannot hold; `BD-199` tests `PartialEq` owned by descendant `BD-200`; no bead registers `market *`; §19.12 says M0 for M1 kernels | **Fixed differently** (no change to BD-105): the sawlog HHI on the perturbed digest is the exact `10⁴(a²+b²)/(a+b)²` of the two aliases, in `[5,000, 5,112.5]`. The probe's lower bound of 5,002 assumes opposite arms, but two same-arm draws can tie, giving 5,000. The fringe `HhiBounds` KAT runs on the unperturbed K2 unit frame. `PartialEq` stays only in BD-200. BD-199 registers `market basket`, `stress` and `trade`, and BD-201 registers `market observe` (all M1 kernels, LD7-2). §19.12's basket/observe rows now say M1 | `P3B.md` §19.3, §19.12 | `BD-199` done_when `*`; `BD-201` done_when | +194 |
| 26 | BD-219, BD-217 | `(outlet, product)` `DispatchVolumeForecast` vs window-level `≥21/24` with no aggregation; 64-draw quantile and `±25%` widening undefined; `CELL-FCST` `baselines`/`lane`/`resolver`/`vintage` unstated; `[0.80, 0.90)` deadband between ordinary and stressed | **Fixed**: one scored window-total record (`cell: None`) per window plus diagnostic cells. The band is `[x₍₂₎, x₍₆₃₎]` of the 64 per-draw sums (type-1 quantiles), widened to `[(1−ε)lo, (1+ε)hi]` with `ε` = `UuTerm::RefClass` `eps` (else 0.25, OPEN-WOOD-2). KA: `900 + 5i` → `[910, 1,215]` → `[682.5, 1,518.75]`. The `ForecastRecord` pins `dist: Quantiles`, `rule: Strict`, `lane: woodflow.dispatch`, a scale-ticket `resolvers.toml` resolver, `FirstPublicationHashed` and a persistence baseline (else 224). Windows in neither stratum are ineligible | `P3B.md` §17.7, §17.9 (`DispatchVolumeForecast.cell`), §17.13 | `BD-217` done_when `*` (800 chars); `BD-219` done_when | +766 |
| 28 | BD-516, BD-518, BD-522, BD-517 | K4 `fforest-value`/`fforest-capital` cannot import `fforest-acctpack` (§31.5 order), and §25.4 has no QoE DTO; classes 4–9 lack input DTOs/formulas; class 5 window/SD and class 6 direction unspecified; BD-516 misses BD-506/BD-520; `acct qoe` lacks `--entity`/`--basis` | **Fixed (P3B half) + handed off (P3C half)**: §26.8 moves `ValuationBasis`, `QoeFindingKind` and `QoeFlag` into an explicit S0 `fforest-core::data_contract` block and adds `QoeCheckReport` (nine class slots; entity, period, `rules_version`, basis, window, pack digest). The E/U driver injects the report into G-QOE-1 (§26.9) and `fforest-capital`, so no K4 → `fforest-acctpack` edge exists; a missing or mismatched report leaves recurring metrics `ModelUnknown`. BD-700 owns the S0 DTOs; BD-516 gains `BD-506` and `BD-520` and the class 4–9 formulas; BD-518/BD-522 consume the report. The §25.3 formulas, the §25.4 input DTOs and the §25.6 flags are §5.2 item 3 | `P3B.md` §26.8, §26.9 | `BD-516` depends+ `BD-506,BD-520`, done_when `*`; `BD-518`, `BD-522`, `BD-700` done_when | +585 |
| R6 P5 handoff | BD-105, BD-196 | §19.9 must project the new §33.8 fields: `receipts`, verified `capacity`, `facility_group`, `AnalogFringe`, event `document`/`available`/`revision`/`supersedes` | **Applied**: §19.3 "Nodes" maps each field (receipts → `ReceiptObservation`, verified capacity → `RatedCapacityEnvelope` or `None`, `AnalogFringe` → `FringeResidual` with `facilities`, lost mass 271, events → `EventClock` and `MarketEvent`, `Resume` ends the open `Curtailment`). `MarketNode.facility_group` is now `Option<String>` (§33.8 alias family) and `EventClock.available_at` is a single `ForestTime`, matching §33.8 `available` | `P3B.md` §19.3, §19.9 | — (BD-196/BD-199 already name these fields) | +269 |
| **Total** | | | | | 10 patch rows, 0 new beads | **+2,009** |

Repro: `r6_P3B_checks.py` gains `check_probe_r5_perturbed_hhi` (5,112.5 at 0.85/1.15, 5,000 on a tie, 5,002 at
0.98/1.02, 20,000 seeded draws inside the band, 10,000 after closure) and `check_probe_r5_dispatch_quantiles`
(order statistics 2/63; KA bands); `drift=0`.

Size: the R6 lane ended 63 B under its +30 KB cap, so this +2,009 B is counted against R7's +12 KB (R7_RULES §2 puts
these rows in R7's scope; LD7-6).

### 5.1 Checks (`verify_all.py --out-dir $BUILD_SSD/tmp/r6_P3B/verify_probe`)

| Check | Result | Note |
|---|---|---|
| assemble, gen_registers, check_xrefs | problems=0 | |
| repro scripts (all) | drift=0 | incl. `r6_P3B_checks.py` |
| check_types | undefined=0 | |
| gen_beads | 593 beads, 1,847 edges, 0 cycles, 0 warnings | |
| check_edges | 0 after the fix | first run had 1 cite candidate (BD-190 named BD-180), fixed by citing §15.4 instead |
| check_ancestry | 3 candidates on BD-091, BD-106, BD-153 | none is a P3B bead (P2/P5 lanes, still editing); reported, not fixed. An earlier run showed 11 on BD-037/BD-653 (P2), since cleared |
| check_ownership (advisory) | 64 total; `market *` closed | the remaining P3B-section rows are the R7 sweep (`R7_lane_P3B.md`) |

### 5.2 Handed to other lanes (exact text; the lead applies)

1. **Lead (`planning/beads/README.md`, named-interface table), row 8.** Add the row
   `| BD-190 | fforest-market crate skeleton (WP-06) | §15.4's BD-180 (WP-05) fills its reserved regime module, so the crate root must exist first |`
   then the patch row `BD-180	depends+	-	BD-190	Probe R5 row 8: regime module lands after the crate skeleton`.
   Without the README row, gen_beads warns (§41.2 cross-WP).
2. **P4 + lead (BD-040, §28.14), row 8.** `308` is emitted by M0 world binding (`Real` never resolves
   implicitly) and is tested by BD-211 at M2, but only BD-391 (not in BD-211's ancestry) registers it. In `P4.md`
   §28.14 replace `WP-01 BD-040 registers 330 for M0 named-role checks.` with
   `WP-01 BD-040 registers 330 for M0 named-role checks and 308 for M0 world binding.`; patch BD-040 done_when old
   `Also register §28.14 FFOREST-REF-330 (exit 7, null fix, named Role) for M0;` new
   `Also register §28.14 FFOREST-REF-330 (exit 7, null fix, named Role) and 308 (exit 7, world mismatch or implicit Real) for M0;`.
3. **P3C lane (`P3C.md`), row 28.** The three pairs were checked against the current `P3C.md` (applied cleanly to a
   scratch copy, +1,516 B): `$BUILD_SSD/tmp/r6_P3B/handoff/p3c_row28.py` (Python `PAIRS` list, old/new).
   (a) §25.3 classes 4–9: `ObligationSpendSchedule` and `RoadMaintNeed` for class 4, the 60-month mean with sample
   SD (`n − 1`) for class 5, `|book − replacement| / replacement > 0.20` in either direction plus the `nrv`
   overstatement rule for class 6, `SameAssetCohortRoic` (NOPAT ÷ invested capital on assets held at window start)
   for class 7, the type-1 p90 of 120 monthly `MillSpreadSeries` values for class 8 and the §23 schedule for class 9;
   the pack emits one S0 `QoeCheckReport`. (b) §25.4 input DTOs after `ValueChange` (`SustainSpend`,
   `ObligationSpendSchedule`, `RoadMaintNeed`, `InventoryBookLine`, `SameAssetCohortRoic`, `MillSpreadSeries`; they
   use only S0 and K2 types, so no K4 → value edge). (c) §25.6
   `fforest acct qoe --entity N --period P --rules-version E --basis B`. The P3C lane's R7 `acct *` verbs.toml
   registration bead should name `acct qoe`.
4. **P3C/P2 (row 2 seam).** BD-700's S0 `QoeCheckReport` uses `PeriodId`, which BD-501 calls "WP-01" but no WP-01
   bead builds (the probe's row 2 asks for BD-031). BD-700 already depends on BD-031 through BD-030.
5. **P5 (`P5B.md` §33.8 item 6), optional.** "§19.3 bounds HHI 1,360.95 in [1,183.43, 1,479.29]" holds on the
   pre-perturbation frame; consider adding "(pre-perturbation frame)" after it, to match §19.3.
