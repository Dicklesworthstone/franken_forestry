# Round 5 Lane C — domain sections

agy_1 · Probe ranks 10, 11, 12, 17, 19, 21, 22, 23, 24 and 25; 37 Lane C code names in P3A (§13.4, §14.4, §15.4).
Bead patches (49 patch rows across 38 beads) are in `planning/beads/patches_R5_C.tsv`. New beads `BD-580`–`BD-583`
are in `planning/beads/beads_R5_C.tsv`. Repro script is `planning/repro/r5_C_checks.py`. Pre-edit part snapshots
and verification outputs are under `$BUILD_SSD/tmp/r5_C/`.

## 1. Probe §9.2 rows

Net bytes reflect Lane C's isolated hunks for each row (concurrent Lane A/B hunks in shared parts are separated in §4).

| Rank | Disposition | Plan locations and outcome | Bead patches; new beads | Net bytes |
|---:|---|---|---|---:|
| 10 | Fixed | `P3A.md` §14.1, §14.8. Marked `fit` as M0 core / M1 FIA CLI; pinned synthetic FIA-design `GATE-GROW-RECOVER-01` panel (`C=60 × 10 × 10 = 6,000` stems/rep, Philox `SeedRoot` `"GATE-GROW-RECOVER-01/v1"`, in-box covariates), `k=7` M-FVS-SN targets (`ln(DDS)` OLS `k_g=4`, `u_c~N(0,0.15²)`, `ε~N(0,0.30²)` SD `0.3354`, CR1 `V̂_g`; cloglog MLE `k_m=3` with `ln(REMPER)` offset, exact-marginal Gaussian copula `ρ=0.10`, CR1 `V̂_m`), joint Wald `W ≤ χ²_7(0.9545)=14.3371` (`9.7156`/`8.0249`), per-coef `k=7` `1.2e-5`, and M0 `xtask gate record` runner. | `BD-167`, `BD-168` | +794 |
| 11 | Fixed | `P3A.md` §14.4–§14.5, §15.4; `P4.md` §27.11. Defined `FluxDecomposition`, deterministic `≥ 1/20` (5%) `mechanism_axes` rule (`INV-GROW-10`), `FlipAxis`/`ContrastFlip`, `GrowthDetectorKind` (6 variants) / `GrowthDetectorFinding`; added `calibration`, `h_cal_y`, `validity`, `out_of_box_value`, `excluded_mass`, `detectors`, `flip_margin` to `RegimeContrast`; added `evalids: Vec<(StateCode, u32)>` + `evalids_hash` to `DataLineage::Fia` with worst-case pairwise Jaccard (`G-LINEAGE`); bound `ContrastFlip → FlipMargin` in §15.4 and wired all 6 detectors into `P4.md` §27.11. | `BD-163`, `BD-184`, `BD-242` | +1,573 |
| 12 | Fixed differently | `P3B.md` §17.6, §17.9, §17.14, `PART-REGISTERS`. Clarified `BD-193` M1 route-check slice of `woodflow check` (extended by `BD-197`) and M1 seasonal `Conditional` vs M2 `RoadAppraisal.ready_at` (`BD-212`); defined `RouteDisposition`/`RouteEntry`; added `FreightCard` to `FMT-OFFER-1` persisted list and attached outbound `FreightCard` by `MarketNodeId` on §18/§17 lookups; synced `OPEN-WOOD-2` table & register with `$0/t` breakeven haul margin. | `BD-193`, `BD-197` | +465 |
| 17 | Fixed | `P3C.md` §21.5–§21.6, §21.8–§21.9. Replaced K4 `ScenarioIndex` in K1 `fforest-hazard` with S0 `ScenarioIndexRef`/`ScenarioDrawId`; defined `DrawLoss`, `JointLossTable`, `MarginalLossInput`, `TailSummary`, `portfolio_cvar`, `portfolio_cvar_from_marginals` (`123/3`); added `record_max: Vec<(HazardKind, ExactQty)>` to `EventSetManifest` + beyond-record `490/3` predicate + exact-`Ratio` CVaR and logged §8.4 `Rounding` (`HalfEven` display, `Ceiling` upper bound); specified `--threshold <claim>` grammar, `e2e/risk_cvar.sh` NDJSON keys, KA `CVaR₀.₉₀ = 15/1` & strict `breach_prob = 1/20` at threshold `10`, and `fforest risk *` verb registration. | `BD-381`, `BD-383`, `BD-389`; new `BD-580` | +1,558 |
| 19 | Fixed | `P3C.md` §22.4, §22.6, `PART-REGISTERS`; `PH_appendixH_lead.md`. Aligned `car_fpp_v5_1` adopted date to `2023-07-20` (verified MOR fact `AUD02-C098`; PDF filename `7.14.2023` noted as file date), named `e2e/carbon_render.sh`, aligned `BD-478` closure on pure harness + 125 + 5 mix negatives, and registered `registries/protocols.toml` (`FMT-PROTOCOL-1`). | `BD-477`, `BD-478` | +141 |
| 21 | Fixed | `P3C.md` §24.4, §24.6, `PART-REGISTERS`. Added `measurand: MeasurandId` to `Contractor` and `WorkOrder`; added `contractor_id: ContractorId` (`ContractorId(principal.0)`) on `Contractor`; replaced `MillId` with `MarketNodeId` in `ScaleTicket` & `WorkOrder`; added `FMT-CONTRACTOR-1` (`CELL-EVID`, P-8 JSON, `derive_key("FMT-CONTRACTOR-1")`); specified required 4-cert base `CertKind` subset (`MasterLogger`, `CommercialGeneralLiability`, `WorkersComp`, `AutoLiability` + `rx` extras) and `contractor verify` flags; assigned `fforest-field` M2 crate unlock + `CONTRACT.md` to `BD-581`. | `BD-402`, `BD-489`, `BD-493`; new `BD-581` | +566 |
| 22 | Fixed differently | `P3B.md` §17.3, §17.9, §17.12; `P3A.md` §16.4; `P5A.md` §31.5. Homed `Quota → SharedRow::ContractQuota` projection + dual reporting in K3 `fforest-schedule::quota_adapter` (eliminating K2→K3 layer break) and updated §31.5 K3 `May depend on` to `K2 (regime, contracts, woodflow)`; added `BoundSide`, `QuotaBinding`, `ScheduleProblem.quota_bindings` and `PlanCertificate.shadow: Vec<(RowId, BoundSide, Money)>`; added `Bidder`, changed `CostPlusProposed.cost_cap: Option<Money>`, cited `FFOREST-REF-169`, and named `e2e/woodflow_contracts.sh`. | `BD-211`, `BD-350`, `BD-351`, `BD-360` | +898 |
| 23 | Fixed | `P3C.md` §22.5–§22.6, §22.8–§22.9, `PART-REGISTERS`; `PH_appendixH_lead.md`. Specified `FootprintRef` same-`LandbaseId` atom intersection (mismatch `119/3`), `registries/rights_compat.toml` (`FMT-RIGHTSCOMPAT-1`, §30.6 TOML `[[compat]]`, `derive_key("FMT-RIGHTSCOMPAT-1")`, unlisted non-Timber → `Unknown`), `CheckMode`, `CompatOutcome`, `PairVerdict`, `BundleCheckReport`, `check_bundle` + `--mode advisory|enforce`; specified `GATE-CARB-03` 13 fixed cases + seeded Philox `"GATE-CARB-03/v1"` IID battery (50/50 → `124` `< 5.82%`, 20/20 controls pass `< 13.92%`, blocking always-`124`); assigned `fforest carbon *` verb registration to `BD-582`. | `BD-481`, `BD-484`, `BD-499`; new `BD-582` | +2,176 |
| 24 | Fixed differently | `P3B.md` §17.7, §17.9, §17.13, `PART-REGISTERS`; `P7_lead.md` §40.5. Replaced `QuoteBook.admission: GateRecordRef` with `GateRecordId`; defined `DispatchVolumeForecast` (64-draw `network_simplex_int` 95% interval, `CELL-FCST` §10.6 `ForecastRecord` registered before `window.lo`); defined `ordinary`, `stressed`, `compound`, `record-proved`, `unsupported` predicates and non-IID serial-correlation caveat (CP 3/24 = `29.2%`); replaced `"blocked"` with `Verdict::NotApplicable` citing `BD-216`'s `GateRecordId`; added conditional-gates paragraph in `P7_lead.md` §40.5 reconciling §36 (`—`), §40.5 and `BD-499`. | `BD-216`, `BD-217`, `BD-218`, `BD-219` | +1,638 |
| 25 | Fixed differently | `P3C.md` §25.3–§25.4, §25.6–§25.7, `PART-REGISTERS`; `P3B.md` §26.8, `PART-REGISTERS`; `PH_appendixH_lead.md`. Extended `PeriodId` with `PeriodKind { Month(u8), Quarter(u8), Year }` (FA slots require `Month(1..=12)`); added `period: PeriodId`, `basis: MoneyBasisId` to `CompanyPeriod` (M2 `BD-222`, resolved at M4); added `harvest_cash`, `inventory_decline` to `CashBridge` and `FMT-CASHBRIDGE-1` (`derive_key("FMT-CASHBRIDGE-1")`); completed `KA-ACCT-6` `delta_value` inputs (`+$200k`); added `--rules-version`/`--basis` & `e2e/acct_bridge.sh`; defined `KpiRuleKind`, `KpiRuleEdition` (inclusive `[effective_start, effective_end]`) and `registries/kpis.toml` (`FMT-KPI-1`, `BD-583`) for `FFOREST-REF-512`. | `BD-222`, `BD-229`, `BD-501`, `BD-515`, `BD-524`; new `BD-583` | +1,681 |

**Disagreement / design notes for `Fixed differently` rows:**
- **Row 12 (`FreightCard` attachment):** Instead of adding `freight: Vec<FreightCard>` directly onto `MarketNode`, outbound `FreightCard`s are stored in `FMT-OFFER-1` and attached by `MarketNodeId` on §18/§17 lookups. `MarketNode` lives in `fforest-market::market` whereas `FreightCard` lives in `fforest-woodflow` (splitting at M2 and importing `ProductSpec` from `market`), so embedding `FreightCard` inside `MarketNode` would create an M2 crate cycle.
- **Row 22 (K3 `quota_adapter`):** Instead of calling into K3 `fforest-schedule` from K2 `fforest-market::contracts`, K3 `fforest-schedule::quota_adapter` projects K2 `Quota → SharedRow::ContractQuota` and reports `(RowId, BoundSide, Money)` duals, and §31.5 grants K3 a downward dependency on `K2 (regime, contracts, woodflow)`. This preserves the strict K2 < K3 DAG order (`xtask check-layers`).
- **Row 24 (§40.5 conditional gates):** `GATE-WOOD-03..05` are documented in a dedicated `**Conditional gates (not M3 exit gates; gated on OPEN-WOOD-1).**` paragraph immediately after `**Exit gates.**` in `P7_lead.md` §40.5 rather than inside `**Exit gates.**`. `gen_beads.py` enforces an exact 1-to-1 match between §40 `**Exit gates.**` and `planning/beads/gate_beads.tsv` (a shared lead file), so keeping conditional gates separate preserves closure cleanly while resolving the §36 (`—`) vs `BD-499` vs §40.5 contradiction.
- **Row 25 (`BD-583` placement):** `BD-583` (`registries/kpis.toml`, `FMT-KPI-1`) sits under WP-06 before M1 `BD-229` rather than at M4 because `KpiDef` is consumed in §18.9 (WP-11), §28.9 (WP-12), §26.8 (WP-06) and §25.3 (WP-16); placing it before `BD-229` ensures every downstream consumer inherits it with 0 ancestry candidates.

## 2. Lane C undefined code names (37 of 37 defined)

All 37 names from `planning/reviews/R5_inputs/R5_undefined_code_names.md` (lines 210–246) are defined once in their
owning Rust blocks in `planning/plan_parts/P3A.md` (net `+968 B` after comment-alignment tightening in §13.4/§14.4/§15.4):

1. `CrsCode` — §13.4 (`P3A.md:82`): `pub struct CrsCode(pub String);`
2. `Producer` — §13.4 (`P3A.md:83`): `pub enum Producer { FforestGeo { version: String }, ExternalOracle { tool: String, version: String } }`
3. `TerrainSource` — §13.4 (`P3A.md:84`): `pub enum TerrainSource { Dem30, Dem10Sparse }`
4. `AgentCode` — §13.4 (`P3A.md:85`): `pub struct AgentCode(pub String);`
5. `Vintage` — §13.4 (`P3A.md:86`): `pub struct Vintage { pub year: u16, pub edition: String }`
6. `SpeciesCode` — §14.4 (`P3A.md:564`): `pub struct SpeciesCode(pub u16);`
7. `PackedOrigin` — §14.4 (`P3A.md:564`): `pub struct PackedOrigin(pub u16);`
8. `PackedDefect` — §14.4 (`P3A.md:565`): `pub struct PackedDefect(pub u16);`
9. `RecordStage` — §14.4 (`P3A.md:566`): `pub struct RecordStage { pub rec_id: Vec<u32>, pub species: Vec<SpeciesCode>, pub origin: Vec<PackedOrigin>, pub dbh_in: Vec<f32>, pub ht_ft: Vec<f32>, pub tpa: Vec<f32>, pub cr_pct: Vec<u8>, pub defect: Vec<PackedDefect>, pub damage: Vec<PackedDamage> }`
10. `ProductVec` — §14.4 (`P3A.md:565`): `pub struct ProductVec(pub [f64; 6]);`
11. `ClimateClassSet` — §14.4 (`P3A.md:570`): `pub struct ClimateClassSet(pub BTreeSet<String>);`
12. `RegimeClassSet` — §14.4 (`P3A.md:570`): `pub struct RegimeClassSet(pub BTreeSet<String>);`
13. `Variant` — §14.4 (`P3A.md:569`): `pub struct Variant(pub String);`
14. `FormSpecHash` — §14.4 (`P3A.md:571`): `pub type FormSpecHash = Digest32;`
15. `PopEvalHash` — §14.4 (`P3A.md:571`): `pub type PopEvalHash = Digest32;`
16. `EvalSetHash` — §14.4 (`P3A.md:571`): `pub type EvalSetHash = Digest32;`
17. `Weight` — §14.4 (`P3A.md:572`): `pub type Weight = Ratio;`
18. `SealedMemberHash` — §14.4 (`P3A.md:572`): `pub type SealedMemberHash = Digest32;`
19. `AxisSelection` — §14.4 (`P3A.md:625`): `pub struct AxisSelection(pub Vec<(FluxAxis, MemberId)>);`
20. `SeedRoot` — §14.4 (`P3A.md:569`): `pub struct SeedRoot(pub [u8; 32]);`
21. `ContentHash` — §14.4 (`P3A.md:572`): `pub type ContentHash = Digest32;`
22. `FluxDecomposition` — §14.4 (`P3A.md:669`): `pub struct FluxDecomposition { pub shares: Vec<(FluxAxis, Ratio)>, pub total_abs_flux: f64 }`
23. `StateCode` — §14.4 (`P3A.md:569`): `pub struct StateCode(pub [u8; 2]);`
24. `HerbicideKind` — §15.4 (`P3A.md:1252`): `pub enum HerbicideKind { SitePrepBroadcast, HerbaceousBand, WoodyRelease }`
25. `SitePrepKind` — §15.4 (`P3A.md:1250`): `pub enum SitePrepKind { MechanicalBed, ShearPile, Rip, ChemicalOnly, PrescribedBurn, None }`
26. `StockClass` — §15.4 (`P3A.md:1251`): `pub enum StockClass { BareRootOpenPollinated, BareRootCmc, ContainerizedVarietal, NaturalSeedling }`
27. `AgeWindow` — §15.4 (`P3A.md:1255`): `pub struct AgeWindow { pub min_y: u16, pub max_y: u16 }`
28. `ThinKind` — §15.4 (`P3A.md:1253`): `pub enum ThinKind { Row, FromBelow, RowPlusFromBelow, Free, CommercialSelection }`
29. `ThinTarget` — §15.4 (`P3A.md:1254`): `pub enum ThinTarget { ResidualBaFt2Ac(u16), ResidualTpa(u16), ResidualSdi(u16), RemovalSharePermille(u16) }`
30. `WastePolicy` — §15.4 (`P3A.md:1256`): `pub enum WastePolicy { LeaveOnSite, LopAndScatter, PileAndBurn, BiomassChip }`
31. `RegenMethod` — §15.4 (`P3A.md:1257`): `pub enum RegenMethod { Plant, NaturalSeedTree, NaturalShelterwood, Coppice }`
32. `RetentionKind` — §15.4 (`P3A.md:1258`): `pub enum RetentionKind { Dispersed, Aggregated, RipSmzBuffer, WildlifeSnags }`
33. `Cmp` — §15.4 (`P3A.md:1255`): `pub enum Cmp { Lt, Le, Eq, Ge, Gt }`
34. `ObsSource` — §15.4 (`P3A.md:1259`): `pub enum ObsSource { CruisePlot, LidarAba, ScaleTicket, HarvesterStems, MarketObservation, AerialImagery }`
35. `RegimeEvent` — §15.4 (`P3A.md:1260`): `pub struct RegimeEvent { pub at: ForestTime, pub step_idx: u8, pub action: Action }`
36. `SuccessorTrigger` — §15.4 (`P3A.md:1261`): `pub enum SuccessorTrigger { EndOfHorizon, AfterFinalHarvest { regen_within_d: u32 }, MandatorySalvage }`
37. `Sign` — §15.4 (`P3A.md:1262`): `pub enum Sign { Positive, Negative, Zero }`

## 3. Defect-class sweep fixes (probe §9.3 rules 1–2 across P3A, P3B, P3C)

Net bytes across sweep + §14.4 prose tightening: `-832 B` (`P3A -898 B`, `P3B +14 B`, `P3C +96 B`, `PH -44 B`).

- **Typed gate handle (`GateRecordRef` → `GateRecordId`):** `P3B.md` §18.9 `KilnSurface.gate` aligned to `GateRecordId` (matching Row 24 `QuoteBook.admission`).
- **K2→K4 layer leakage (`ScenarioIndex` → S0 `ScenarioIndexRef`):** Replaced K4 `ScenarioIndex` references in `P3B.md` §17.5 & §17.7 and `P3C.md` §22.3 with S0 `ScenarioIndexRef` (matching Row 17).
- **Duplicate enum name (`SlotState` → `FaSlotState`):** Renamed §25.4 `SlotState` in `P3C.md` §25.3–§25.4 (`BD-501`) to `FaSlotState`, eliminating collision with P2 §10.6 `SlotState`.
- **Gate negative controls (`GATE-RISK-TAIL-01` & `GATE-OBL-02`):** Synced `P3C.md` §21.9 `GATE-RISK-TAIL-01` table row with §21.5's joint control `15/1`, and added `20/20` lawful non-crossing negative controls (`0/20 < 13.92%`, blocking always-refuse) to `P3C.md` §23.7 `GATE-OBL-02`, `PART-REGISTERS`, and `BD-387`.
- **Registry schemas, `derive_key` keys, `FMT-*` bindings, App. H.1 rows and bead owners:** Closed 5 unversioned/unkeyed registries across P3A and P3C in addition to Row 23/25 registries:
  - `registries/measurements.toml` (`FMT-MEAS-1`, `derive_key("FMT-MEAS-1")`, `P3A.md` §14.4 & `PART-REGISTERS`, App. H.1, `BD-161`);
  - `registries/elicitation_protocols.toml` (`FMT-ELICIT-1`, `derive_key("FMT-ELICIT-1")`, `P3A.md` §15.4 & `PART-REGISTERS`, App. H.1, `BD-171`);
  - `registries/protocols.toml` (`FMT-PROTOCOL-1`, `derive_key("FMT-PROTOCOL-1")`, `P3C.md` §22.4 & `PART-REGISTERS`, App. H.1, `BD-477`);
  - `registries/requirements.toml` (`FMT-REQSET-1`, `derive_key("FMT-REQSET-1")`, `P3C.md` §23.4 & `PART-REGISTERS`, App. H.1, `BD-382`);
  - `registries/tax_rules.toml` (`FMT-TAXRULE-1`, `derive_key("FMT-TAXRULE-1")`, `P3C.md` §25.4 & `PART-REGISTERS`, App. H.1, `BD-501`).

### Lead dependency candidates (`R5_lead_candidates.md`)

All five Lane C candidates were reviewed and resolved in `planning/beads/patches_R5_C.tsv` (0 Lane C candidates remain in `check_edges.py`, and `cite=0` repo-wide):

| Candidate | Decision |
|---|---|
| `BD-222` → `BD-390` (cited bead) | Fixed wording (`patches_R5_C.tsv`). Removed WP-12 internal bead cite `BD-390` (disallowed cross-WP dep under §41.2; `INV-DEC-4` keeps authority off `PlanOfRecord`) and bound `ratification_binds_plan_version_lines` to the §28.6 S0 `Ratification` DTO while keeping signed `FMT-RATIFY-1` verification in §28. |
| `BD-226` → `BD-216`, `BD-219`, `BD-227` (cited beads) | Fixed wording (`patches_R5_C.tsv`). Replaced non-dependency bead IDs in the post-exit note with gate/kill names (`GATE-WOOD-05`, `GATE-WOOD-04/03`, `KILL-WOOD-1`); M2 exit `BD-348` and M3 exit `BD-499` already track them. |
| `BD-379` → `BD-377`, `BD-378` (cited beads) | Fixed wording (`patches_R5_C.tsv`). Replaced non-dependency bead IDs in the M3 deferral note with gate/kill names (`M3 GATE-MILL-02 and KILL-MILL-2`); M3 exit `BD-499` already depends on them. |
| `BD-171` → `RegimeColumn` (`BD-181`, layer flow) | Fixed title (`patches_R5_C.tsv`). `BD-171` builds K0/K1 `fforest-growth::cards` `ResponseCard`s (§14.4), `ADR-REG-04`/`FMT-ELICIT-1` (§15.3) and `BET-REG-1` (§15.8) and never uses `RegimeColumn` (`BD-181` depends on `BD-171`). Changing the title section ref from `§15.4` to `§14.4, §15.3, §15.8` with `(fforest-growth::cards, FMT-ELICIT-1)` eliminates the section-type over-union. |
| `BD-184`, `BD-185` → `RegimeColumn` (`BD-181`, layer flow) | Fixed titles (`patches_R5_C.tsv`). Both are K2 `fforest-market::regime` beads (same §31.5 layer as `BD-181`, not K1); naming `fforest-market::regime` in both titles aligns layer inference with §31.5. |

## 4. Verification checks and byte budget

### Checks table

All checks were run after the final edit (`planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r5_C/verify`,
`planning/repro/r5_C_checks.py`, `planning/tools/word_churn.py`, `planning/beads/check_edges.py`):

| Check | Result | Notes |
|---|---|---|
| `assemble_plan.py --out` | `problems=0` | Assembled plan `1,321,573 B` (was `1,281,141 B` after R4) |
| `assemble_plan.py --check` | `problems=0` | Clean |
| `gen_registers.py` | `problems=0` | All 9 Lane C `FMT-*` keys and registers valid |
| `check_xrefs.py` | `xref problems=0` | `refs=0 ids=0 verbs=0 uncited=0` |
| `r4_*_checks.py` + `appendix_d.py` (10 scripts) | `drift=0` (all 10) | Zero regressions on R4 invariants (`r4_p3b`: `checks=46 drift=0`) |
| `planning/repro/r5_C_checks.py` | `drift=0` (exit 0) | 44 stdlib seeded checks across all 10 rows + sweep (incl. synthetic 6,000-stem OLS+copula replicate) |
| `check_types.py` | `undefined=0` | `defined=2609 used=1975 undefined=0 (in beads 0; in code 0)`; 0/37 Lane C names undefined |
| `gen_beads.py --p7 P7_lead.md` | `exit 0`, `0` cycles, `0` warnings | `516 beads, 1593 edges, 0 cycles; warnings 0`; max Lane C `done_when` = `787 c` (all ≤ `800 c`) |
| `check_ancestry.py` | `candidates=0 on 0 beads` | `ambiguous owners=0` |
| `VERIFY` (`verify_all.py`) | **`VERIFY: clean`** (exit 0) | Every check clean across the assembled repo |
| `word_churn.py` (vs `plan_after_R4.md`) | overall `0.038`; worst `0.222` | `≥0.40: []`; all 14 Lane C domain sections (§13–§26) `< 0.15` |
| `check_edges.py` (advisory) | `candidates=3` (0 from Lane C) | `cite=0` repo-wide; 0 Lane C candidates (`ref` 1, `layer` 2 are non-Lane-C: `BD-014`, `BD-273`, `BD-543`) |
| Line width (≤ 118 c) & backtick parity | `0` issues introduced by Lane C | Checked on every added/changed prose line in P3A, P3B, P3C, P7_lead |

### Net bytes per part file (LD-4 cap: ≤ +12 KB / +12,288 B)

Because Lanes A and B edited shared files concurrently against our pre-edit snapshots in `$BUILD_SSD/tmp/r5_C/pre/`,
the table reports both the total file delta vs `pre/` and Lane C's isolated net bytes:

| Part file | Pre (`pre/`) | Current | Total file delta | Concurrent Lane A/B | **Lane C net bytes** |
|---|---:|---:|---:|---:|---:|
| `P3A.md` | 166,895 | 171,399 | +4,504 B | +2,026 B | **+2,478 B** |
| `P3B.md` | 136,687 | 139,778 | +3,091 B | +0 B | **+3,091 B** |
| `P3C.md` | 128,364 | 132,902 | +4,538 B | -538 B | **+5,076 B** |
| `P4.md` | 149,692 | 154,447 | +4,755 B | +4,255 B | **+500 B** |
| `P5A.md` | 88,475 | 89,874 | +1,399 B | +1,374 B | **+25 B** |
| `P7_lead.md` | 17,396 | 17,735 | +339 B | +0 B | **+339 B** |
| `PH_appendixH_lead.md` | 6,128 | 5,436 | -692 B | -809 B | **+117 B** |
| **Total** | **693,637** | **711,571** | **+17,934 B** | **+6,308 B** | **+11,626 B (+11.35 KB)** |

Lane C net prose growth is **+11,626 B (+11.35 KB)**, within LD-4's **+12 KB (+12,288 B)** budget (margin: `662 B`).

## 5. Items for another lane or the lead

- **Whole-repo `verify_all.py`:** Already clean (`VERIFY: clean`, `undefined=0`, `candidates=0`, `warnings 0`); no blocking issues remain for other lanes.
- **Advisory `check_edges.py` candidates:** 0 candidates remain for Lane C (`cite=0` repo-wide); the 3 remaining candidates belong to other lanes (`BD-014` Lane A, `BD-273` Lane B, `BD-543` Lane A).
- **`P7_lead.md` §40.5 conditional gates vs `gate_beads.tsv`:** `GATE-WOOD-03..05` are currently documented under `**Conditional gates (not M3 exit gates; gated on OPEN-WOOD-1).**` so `gate_beads.tsv` (owned by lead) requires no edit; if the lead later decides to make them mandatory M3 exit gates, add them to `gate_beads.tsv` and fold them into `**Exit gates.**`.
- **Pre-existing wrapped backtick span in `P3C.md:241–242`:** `fforest\nrisk absence show --agent X --unit U` was wrapped across lines before R5 (outside our Row 17 edit span); noted for completeness.
