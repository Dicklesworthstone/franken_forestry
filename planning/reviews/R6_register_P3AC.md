# Round-6 integration register — Lane P3AC (`agy_2`, 2026-11-28)

Scope (`R6_RULES.md` §4 & §6): `FS-01–FS-14` (`FS-14A–C`), `FS-16`, `FS-17`, `FS-18` (§13–§16, §21–§24); `A13`;
`A14` (§15–§16); `M20` (§14); WP-17 FS-2 western/BC biology (`BD-670–BD-689`, exit `BD-689`, folding in probe-R5
row 22 `BD-544` hollow FS-2 bench); other new beads `BD-690–BD-699`. Prose growth budget (LD6-10): ≤ +30 KB net.
Pre-edit backups: `$BUILD_SSD/tmp/r6_P3AC/pre/`.

## 1. Item register

| Item | Priority | Disposition | Plan locations | Bead patches & new beads | Net B | Agreement & reason |
|---|---|---|---|---|---:|---|
| FS-04 | Foundation (P0) | Applied | `P3A.md` §14.1, §14.4, §14.5 (`INV-GROW-18`), §14.8 (`RECOVER-01`, `HOLDOUT-01`), reg | patches: `BD-167`, `BD-168`, `BD-169`, `BD-173` | +2,588 | Wholeheartedly — truncating observed `DDS ≤ 0` invents `σ√(2/π) ≈ 0.7979σ` growth under zero-growth tape noise; `LatentEndpointEiv` with explicit `GrowthEstimand` and planted `PositiveOnlyFoil` closes the bias. |
| FS-06 (+ R5 probe row 22) | Foundation (P0) | Applied | `P3A.md` §14.4 (`FMT-BCCORPUS-1`, `fforest-bench-pnwbc` API/types), §14.6 (`716`), §14.8 (`GATE-GROW-FS2-ORACLE-01`, `GATE-GROW-FS2-HOLDOUT-01`, `BET-GROW-6`), reg; `P5B.md` §33.8 (`EPSG:26910`) | new WP-17: `BD-670–BD-683`, `BD-689`; patches: `BD-544`, `BD-470`, `BD-472`, `BD-499`, `BD-610`, `BD-642`, `BD-090` | +5,111 | Wholeheartedly — FS-2 needed real western/BC biological delivery, protocol conversion, unpooled corpora, explicit `SensitivityOnly` ceilings and additive schema evolution with immutable FS-1 replay, plus closing hollow `BD-544`. |
| FS-01 | Foundation (P1) | Applied | `P3A.md` §13.4 (`FaceId`, `FaceIncidence`, `FootprintGranularity`, `AmendmentFaceMap`, `RefineFace`), §13.8 (`GATE-LB-04`), §16.3 (`ADR-SCHED-02/04`), §16.8 (`GATE-SCHED-CHECK-01`) | patches: `BD-121`, `BD-127`, `BD-138`, `BD-351`, `BD-352` | +1,881 | Wholeheartedly — area atoms conserve area but merge disconnected pieces inside a cell and whole-unit adjacency fails equal-area/different-topology openings; compiling a coordinate-free face-incidence complex fixes connectivity. |
| FS-02 | Foundation (P1) | Applied | `P3A.md` §13.3 (`ADR-LB-01`), §13.4 (`TerrainSource::NativeFine`, `ResolutionCertificate`), §13.8 (`GATE-LB-04`), §13.10, reg | patches: `BD-138`, `BD-145` | +1,171 | Wholeheartedly — exact polygon coverage removes rasterization error on input polygons, never sub-cell terrain, retention, crossing or fuel-connectivity error; per-process refinement with `ResolutionCertificate` fixes the generalization (P5 owns §33.8). |
| FS-03 | Foundation (P1) | Applied | `P3A.md` §13.4 (`DistanceBasis`, `VerticalRef`, `LocalMetricSpec`), §13.6 (`FFOREST-REF-157`), §13.8 (`GATE-GEO-02`, `GATE-LB-04`), reg | patches: `BD-136`, `BD-138`, `BD-143`, `BD-145` | +2,233 | Wholeheartedly — Albers equal-area projections have reciprocal directional scales (`x=2u, y=v/2` halves naive slope), and admitting `NAVD88`/`CGVD2013` while separating vertical mismatch (`157`) from horizontal CRS (`132`) fixes 3DEP DEM ingestion. |
| FS-05 | Foundation (P1) | Applied | `P3A.md` §14.1, §14.4 (`StandMeta.dbh_protocol`, `FiaPairTree` `at_risk_y`/`CensoringRecord`/`CauseProtocol`/`StemMeasurementProtocol`, `MortalityEstimand`) | patches: `BD-166`, `BD-167` | +1,524 | Wholeheartedly — pure `fit` cannot censor timed removals unless the compiled DTO carries stem-level exposure and censoring intervals, and US 4.5 ft vs BC 1.3 m breast heights require explicit protocol normalization rather than bare cm↔in scaling. |
| FS-14A | P0 | Applied | `P3A.md` §15.4 (`ResponseBand` enclosure), §15.8 (`GATE-REG-KA-01` quadratic foil) | patches: `BD-184`, `BD-185` | +350 | Wholeheartedly — endpoint agreement on `f(x)=(x−0.5)²−0.1` (`+0.15` at 0 and 1, `−0.10` at 0.5) proves neither root absence nor stable interior sign; requiring full-domain enclosure closes the `BD-184` contradiction. |
| FS-14B | P1 | Applied | `P3A.md` §15.3 (`ADR-REG-05`), §16.3 (`ADR-SCHED-02`), §16.4 (`ExecutableBaseline`, `AnalyticalComparator`) | patches: `BD-181`, `BD-351`, `BD-352`, `BD-360` | +1,750 *(shared w/ A13)* | Wholeheartedly — requiring a Hold column to be always present contradicted §§15.3/16.3 and gave overdue reforestation obligations an unlawful escape; separating executable lawful baselines from analytical comparators closes it. |
| A13 | High | Applied | `P3A.md` §15.3 (`ADR-REG-05`), §16.3 (`ADR-SCHED-02`), §16.4 (`ExecutableBaseline`, `AnalyticalComparator`, `FeasibilityRepairOption`, `InfeasibilityCertificate`, `PlanCertificate`) | patches: `BD-181`, `BD-351`, `BD-352`, `BD-360` | *(incl. in FS-14B)* | Wholeheartedly — cross-referenced with FS-14B; separating non-executable `AnalyticalComparator::InfeasibleHold` from lawful operational baselines and adding `InfeasibilityCertificate` (IIS, deadlines, repairs) completes the slate contract. |
| FS-14C | P2 | Already addressed | `P3C.md` §22.1, §22.4 (`adopted 2023-07-20`, file date `7.14.2023`); `P5B.md` App. E; `BD-477` (`r5_C_checks.py` row 19) | *(already landed in R5; `BD-477` noted in FS-11)* | 0 | Wholeheartedly — Round 5 row 19 already aligned `car_fpp_v5_1` to `adopted 2023-07-20` while keeping the `7.14.2023` PDF filename intact; FS-11 notes registry-driven derivation to prevent drift. |
| FS-13 | P1 | Applied | `P3C.md` §23.3 (`ADR-OBL-02`), §23.5 (`INV-OBL-1`), §23.7 (`GATE-OBL-02`), reg; `P3A.md` §15.3 (`ADR-REG-02`) | patches: `BD-382`, `BD-387` | +861 | Wholeheartedly — forbidding fines from relaxing law-bound feasibility must not forbid legitimate compliance costs (`RequirementEffect::Cost`) from entering economics once among lawful alternatives. |
| FS-07 | P1 | Applied | `P3C.md` §21.3 (`ADR-RISK-06`), §21.5, §21.6 (`OccupancyTransition`, `ClearancePolicy`, `EffortRecord`), §21.7 (`INV-RISK-4`), §21.9 (`GATE-RISK-ABS-01`), §21.10 (`OPEN-RISK-2`), reg | patches: `BD-367`, `BD-385` | +2,032 | Wholeheartedly — Bayesian detection likelihood is continuous around `q=0.5` (`p=0.5, q=0.4 → 3/8`) and propagates via dynamic occupancy (`3/38 → 5/19`), while `q_min`/expiry properly govern operational clearance only (aligned with P2 `FMT-SURVEYLIK-1`). |
| FS-11 | P1 | Applied | `P3C.md` §22.1, §22.4, §22.6 (`IssuanceClock`, `CarbonClockSet`, `CarbonProject.clocks`) | patches: `BD-477`, `BD-480` | +948 | Wholeheartedly — CAR v5.1 rolls 100-year permanence monitoring per issuance (year-20 issuance runs to year 120) and ties record retention to final issuance; calendar-aware `CarbonClockSet` fixes terminal monitoring/reversal valuation. |
| FS-12 | P1 | Applied | `P3C.md` §24.3 (`ADR-FIELD-04`), §24.4 (`LotFlowEdge`, `UnitJoin::ExclusiveOriginHypothesis`, `PhysicalComposition`) | patch: `BD-488` | +688 | Wholeheartedly — categorical exclusive-origin uncertainty (`A` or `B`) and conserved physical blends (`A` and `B`, 40+60 t) obey different likelihoods and depletion laws; separating them prevents double-depletion and enables conserved lot flows. |
| FS-08 | P1 | Applied | `P3C.md` §21.3 (`ADR-RISK-05`), §21.6 (`WindProfileMember`, `WindExposureSpec`), reg | patch: `BD-474` | +861 | Wholeheartedly — fixed `d=0.67h, z0=0.10h` is completely invariant to thinning from below at constant top height; adding a Raupach area-index member plus edge-acclimation, gust and root-plate anchorage closes the counterexample. |
| FS-09 | P1 | Applied | `P3A.md` §14.1 (`ρ=0.05` equicorrelation `89.3%`), §14.3 (`ADR-GROW-02/03`), §14.4 (`CoherenceBundle`, `CoherenceMode`, `SpatialResidualSpec`) | patches: `BD-159`, `BD-160`, `BD-163` | +1,180 | Wholeheartedly — marginally valid modules can form incoherent joint trajectories, and spatial equicorrelation (`ρ=0.05`) cuts common-mode variance share from 99.9% to 89.3%, requiring explicit coherence bundles and covariance-backed allocation. |
| FS-10 | P1 | Applied | `P3A.md` §14.1 (`FACT X-B2-7`), §14.4 (`ResponseTarget`, `InteractionRule`, `ResponseForm::WoodQualityShift`, `ResponseCard`), §15.3 (`ADR-REG-04`) | patches: `BD-171`, `BD-181` | +990 | Wholeheartedly — thinning release must declare `ResidualOverReference` to avoid double-counting BA/PBAL, combinations require explicit interaction bands (Haywood et al. 2003), and wood-quality shifts allow volume-up/quality-down losses. |
| M20 (§14) | High | Applied | `P3A.md` §14.3 (`ADR-GROW-05`), §14.4 (`ObsLawSpec`, `ObservationOperator`), §14.5 (`INV-GROW-7`), §14.8 (`GATE-GROW-SBC-01`), reg | patches: `BD-161`, `BD-162` | +790 | Wholeheartedly — sharing one operator implementation over P4's `ObservationLawPair { sealed_truth, analyst }` preserves matched-spec SBC while unlocking genuine `ObservationStress` misspecification tests without duplicating code. |
| A14 (§15–§16) | High | Applied | `P3A.md` §15.3 (`ADR-REG-03`), §15.4 (`RegimeComparison.robustness`), §16.3 (`ADR-SCHED-06`), §16.4 (`PlanCertificate.robustness`) | patches: `BD-184`, `BD-351` | +723 | Wholeheartedly — wiring P2's `DecisionRobustness` (`FMT-ROBUST-1`) and joint `FlipMargin` into §15–§16 preserves total-value provenance while certifying exact shared-term cancellation (`12+u` vs `10+u`) and catching joint flips (`3−2u−2v`). |
| FS-16 | P1/P2 | Applied | `P3A.md` §14.4 (`SiteCapitalState`, LTSP & road-sediment citations); `P3C.md` §22.5 (credits vs ecological state) | new: `BD-690`; patch: `BD-642` | +1,195 | Wholeheartedly — adding a reduced stateful `SiteCapitalState` tied to multi-rotation decisions (and keeping ecological credits apart from ecological state) connects silviculture, roads and habitat to §5.3 program G without unvalidated biophysical bloat. |
| FS-17 | P1/P2 | Applied | `P3A.md` §14.3/§14.4 (`TreatmentKind::FuelTreat`, 14 axes), §15.4 (`FuelTreatmentKind`, `FuelTreatmentSpec`, `Action::FuelTreatment`), reg; `P3C.md` §21.5 | new: `BD-691`; patch: `BD-643` | +1,115 | Wholeheartedly — prescribed fire, mastication, fuel breaks and slash treatment belong as first-class actions with weather windows, smoke limits, retreat clocks and short-term stress/mortality rather than hidden inside `SitePrep`. |
| FS-18 | P2 | Applied | `P3A.md` §14.7 (prospective causal VOE); `P3C.md` §24.4 (`TrialDesignSpec`, `StanForD2010Adapter` v4.1 file-first) | new: `BD-692`; patch: `BD-636` | +1,077 | Wholeheartedly — connecting VOI/VOE with operational field trials (`FMT-CAUSAL-1`, interference models, zero-VOI rejection) and a file-first StanForD2010 v4.1 adapter builds a concrete causal learning path without assuming unverified vendor REST APIs. |


### 1.1 Round finish (Claude subagent, 2026-11-28, after `agy_2` hit its quota at 19:40)

| Item | Disposition | Plan locations | Bead patches & new beads | Net B | Agreement & reason |
|---|---|---|---|---:|---|
| Lead ancestry run (19:35): 5 candidates on BD-334/BD-679, 3 ambiguous owners | Applied differently | none (bead side only) | `beads_R6_P3AC.tsv`: titles of BD-670–BD-680 and BD-690–BD-692 restored to the sections and types they build (the 19:32 edit had stripped backticks and `§14.4`/`§15.4` from them, which silenced the check instead of fixing it); BD-670 `depends+ BD-349`; BD-690 `depends+ BD-689`; owners: BD-670 (`RegionTaxonCrosswalk`, `Fs2BiologyPosture`, `SchemaEvolutionContract`, `BcPlotPairCorpus`), BD-673 (`FMT-BCCORPUS-1`), BD-166 (`FiaPairCorpus`), BD-150 (`GrowthFitContract`, `LatentEndpointEiv`), BD-690, BD-691, BD-692; patches: BD-150 title/done_when, BD-179 title, BD-167/168/169 done_when (backticked uses) | 0 | Wholeheartedly — see the notes below. |
| P5 handoff 1 (FS-02 native support) | Applied | `P3A.md` §13.3 ADR-LB-01, §13.4 `ResolutionCertificate.source_product` | patch BD-138 (names the native-support product; never pre-resampled) | +504 (with 2 below, after −253 trimmed from FS-06/FS-16 text) | Wholeheartedly — §33.8 now keeps fine sources at native support, so the §13 certificate must name the product it read and resample only at the consuming process. |
| P5 handoff 2 (FS-16/FS-17 cards in §32.5) | Applied | `P3A.md` §14.4 FS-16 bullet and `SiteCapitalState`, §15.4 FS-17 comment | BD-690, BD-691 done_when: each card names the decision it changes (§32.5) | (in row above) | Wholeheartedly — §32.5 points to `SiteCapitalState`, `FuelTreatmentSpec` and `Action::FuelTreatment`; those are the only definitions, and a card that changes no decision is not admitted. |
| P5 handoff 3 (WS-CHAR consumer) | Applied | `P3C.md` §21.5 Damage | BD-691 done_when reads WS-CHAR via the FMT-SURF-1 reader (BD-464 through BD-469, already an ancestor) | +358 | Wholeheartedly — §21.5 now reads the §32.8 `WS-CHAR` surface as a contrast input; off-grid refuses 533 and an absent surface keeps the term `Assumed`. No bead yet produces the WS-CHAR study (section 4). |

Notes on the ancestry fix.
- **BD-334** (M1 wedge belief, WP-10) uses no FS-2 type; its candidates came only from its `§14.4` title citation,
  which pulls every type in the §14.4 code block. No edge from BD-334 is added and no M3 bead moves earlier. The real
  missing edge runs the other way: `SchemaEvolutionContract` replays the frozen FS-1 v1 formats, which the M1 closed
  loop closes, so WP-17's root BD-670 gains `depends+ BD-349` (the M1 exit, an exit bead). That makes BD-334, BD-184
  and the rest of M1 ancestors of WP-17, so the §14.4 and §15.4 pulls are satisfied by a true dependency.
- **BD-679** uses `RegimeComparison` and `ContrastVerdict` (BD-184) only through a `§15.4` citation. Its cards are
  §14.4 `ResponseCard` types admitted by §15.3 ADR-REG-04, so its title cites `§14.4, §15.3`; BD-184 is now an
  ancestor through BD-349 in any case.
- **Ambiguous owners.** `FiaPairCorpus`: BD-166 (the S0 DTO, WP-05); BD-672 compiles into it. `BcPlotPairCorpus`:
  BD-670, the WP-17 types bead, which every WP-17 bead descends from (BD-673 as owner left WP-17 siblings BD-672,
  BD-674–BD-676 as false candidates); BD-673 owns the format `FMT-BCCORPUS-1` and BD-677 uses both.
  `LatentEndpointEiv`: neither WP-17 fit introduces it. FS-04 puts it in WP-05, so the WP-05 types bead BD-150 owns
  it with `GrowthFitContract`, and BD-167 (estimator), BD-168, BD-169, BD-676 and BD-677 use it. BD-167 as owner
  would leave five shared-section sibling hits (BD-159, 161, 163, 170, 171) needing lead allow rows.
- **BD-179** (non-code M0 FIADB fact checks) now cites `§14.1` (FACT X-B2-7 and the FIA contract) instead of
  `§14.4`; it builds no §14.4 type. Its four allow rows (`ancestry_allow.tsv:134–137`) are now unused (section 4).
- **BD-690** (FS-16) gains `depends+ BD-689`: §5.3 program G builds on WP-17 (P01 §5.3 table), and the edge removes
  the mutual §14.4 hits between WP-17 and BD-690 in both directions.

## 2. Checks table

Final run 20:03, `python3 -I planning/tools/verify_all.py --out-dir $BUILD_SSD/tmp/r6_P3AC/verify`
(other lanes' R7 sweeps were editing at the same time).

| Check | Result | Lane status |
|---|---|---|
| assemble `--out` / `--check` | problems=0 / problems=0 | clean |
| gen_registers | problems=0 | clean |
| check_xrefs | xref problems=0 (refs 0, ids 0, verbs 0, uncited 0) | clean |
| check_types | defined 3,062, used 2,545, undefined 0 | clean |
| gen_beads | 592 beads, 1,840 edges, 0 cycles, 0 warnings | clean |
| check_ancestry | 11 candidates on BD-037 and BD-653, 0 ambiguous owners | 0 on this lane's beads; the 11 come from the P2 R7 sweep in progress (`patches_R7_P2.tsv`, 20:00) |
| check_edges | 0 (cite 0, ref 0, layer 0) | clean (an earlier 20:02 run showed BD-190 cite BD-180 and BD-246 layer while P3B and P4 were mid-edit; both gone at 20:03) |
| repro `r6_P3AC_checks.py` | 45 checks, drift=0 | clean; covers every number the lane added (FS-01, FS-03 incl. the 30.7 km tile, FS-04, FS-05, FS-07, FS-08 incl. `z0 = 0.10h`, FS-09, FS-11, FS-12, FS-13, FS-14A, A14), the bead wiring and this finish (single owners, BD-670 → BD-349 with no WP-17 bead under the M1 or M2 closer, the P5 handoffs). The FS-2 holdout bands reuse GATE-GROW-HOLDOUT-01's, derived in `r4_p3a_checks.py` |
| other repro scripts, `appendix_d.py` | drift=0 (19 scripts) | clean |
| check_ownership | 88 candidates (advisory in R6) | swept in R7 (`R7_lane_P3AC.md`) |

## 3. Net bytes per part file

Against the backups in `$BUILD_SSD/tmp/r6_P3AC/pre/` (19:10):

| File | Pre B | Now B | Net B | This lane |
|---|---:|---:|---:|---|
| `P3A.md` (§13–§16, this lane only) | 171,399 | 194,467 | +23,068 | +23,068 (§13 +5,063, §14 +13,224, §15 +2,087, §16 +2,694) |
| `P3C.md` (§21–§24 this lane; §25 P3B/P5) | 138,176 | 144,905 | +6,729 | +6,669 (§21 +3,378, §22 +1,345, §23 +627, §24 +1,319); §25 +60 is another lane's |
| `P5B.md` §33.8 | 102,912 | (P5 lane) | — | +19 (`EPSG:26910 / NAD83` for row 22); the rest is the P5 lane's |
| `PH_appendixH_lead.md` | 6,347 | 6,347 | 0 | 0 |
| **Lane total** | | | | **+29,756 B**, within the +30 KB (LD6-10) budget by 244 B (964 B if KB = 1,024 B) |

The section 1 column sums to 29,068 B (estimates made per item before re-wrapping); the measured total above binds.
The finish trimmed 253 B of the lane's own repeats (FS-06 posture sentence, FS-16/FS-17 comments) to pay for the
P5 handoffs.

## 4. Items for another lane or the lead

- **Lead (bead refresh):** `ancestry_allow.tsv` rows 134–137 (BD-179 × `BeliefSpec`, `EvidenceCut`,
  `RealizationSetId`, `RegimeContrast`) no longer match a hit, because BD-179's title now cites §14.1; they are
  harmless and can be dropped at the refresh.
- **Lead (bead refresh):** BD-167 (955 characters) and BD-168 (814) exceed the 800-character done_when guide after
  the R6 FS-04/FS-05 patches; the R7 P3A sweep tightens them if its budget allows.
- **Lead / P5 (§32.8):** no bead produces the `WS-CHAR` study (WP-14 has BD-465 for `WS-KILN` only). §21.5 and
  BD-691 now consume it through FMT-SURF-1 and stay `Assumed` until it lands. Suggested exact edit in `P5A.md`
  §32.5, old: `WS-CHAR feeds prescribed-burn stem injury (BD-643)`; new: `WS-CHAR feeds prescribed-burn stem
  injury (§21.5, BD-691 → BD-643)`. A WS-CHAR study bead (M3) needs a P5 id.
- **P2 lane (R7 sweep in progress):** BD-037 (`PhiloxKey`, `WorkBudget` from BD-041) and BD-653 (nine names from
  BD-034/035/037/041/042) were ancestry candidates in the 20:03 run.
- **P3B lane:** BD-190's R6 done_when names BD-180 ("a reserved regime module that BD-180 fills"); BD-180 (WP-05)
  is neither its ancestor nor descendant, so check_edges flags a `cite` whenever that row is live. Name the module
  instead of the bead id, or the lead makes BD-190 an interface bead so BD-180 can depend on it.
- **Lead:** WP-17's root BD-670 now depends on the M1 exit BD-349 (FS-1 v1 formats closed at M1 are the ones
  `SchemaEvolutionContract` freezes); BD-690 depends on the WP-17 exit BD-689. Neither moves an M3 bead earlier
  (`r6_P3AC_checks.py` checks that no WP-17 bead sits under BD-349 or BD-348).

R6 LANE P3AC DONE (finished by Claude subagent)
