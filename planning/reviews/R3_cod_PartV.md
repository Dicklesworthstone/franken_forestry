# Round 3 review · Part V

Prioritize the mill-universe crossing, the pinned wood-card and worker formats, the resolver handoff, and the FA release hold. The catalog can gain independent price, inventory and constraint sources without adding to the M0 validation denominator.

## Ranked changes

| Rank | Change | Scope | Net UTF-8 bytes |
|---:|---|---|---:|
| 1 | Publish one M0 mill artifact with an S0 wire type | §30.5, §33.6, §33.8 · BD-105/117/199 | +1,193 |
| 2 | Specify the pinned wood-card input and typed claims | §32.4–§32.7, §32.10–§32.13 · BD-022/448–451/459–461 | +3,653 |
| 3 | Freeze FMT-SURF-1 framing and interpolation semantics | §32.8/§32.13 · BD-464/466 | +1,485 |
| 4 | Settle public forecasts in main after immutable capture | §30.5, §33.7/§33.9 · BD-420–432 | +817 |
| 5 | Give envelope provenance and quarantine contracts lower-layer homes | §33.4–§33.7 · BD-052/090/094/097/108/303 | +1,049 |
| 6 | Make FF-FA-00 an admission suite for the P3C protocol | §34.1–§34.4 · BD-502/508/527/529 | +1,071 |
| 7 | Reconcile pinned source facts and dependency admission | §30.1/§30.5–§30.12, §32.1/§34.4 · BD-011/014/015/019/027/072/077 | -1,564 |
| 8 | Correct and extend the US public catalog | Appendix E.1–E.4/E.7 · BD-099/103/104/424/429 | +2,278 |
| 9 | Distinguish Canadian inventory, auction, charges and open terms | Appendix E.5/E.7, §33.9/§33.11 | +2,213 |
| 10 | Make mirror and confidentiality guards testable | §33.5/§33.8–§33.11, Appendix F · BD-093/095/098–115 | -1,954 |
| 11 | Explain substrate choices at their decision sites | §30.3 · ADR-SUB-01–10 | -732 |
| 12 | Explain milestone and lift decisions, then specify their checks | §31.3/§31.5/§31.7–§31.10 · ADR-SCOPE-02 and BD-004/005/017/020 | +263 |
| 13 | Explain materials program tradeoffs and fallback gates | §32.3/§32.4/§32.7/§32.8/§32.13 | -560 |
| 14 | Restore decision reasoning on the public-data lane | §33.3 · ADR-DATA-01–10 | -5,600 |
| 15 | Make platform fixtures executable and fail closed | §30.5–§30.11 · BD-019/027/028/073–077/113/117 | +33 |
| 16 | Add deterministic outcomes to the data gates and kill drills | §33.5/§33.9/§33.10 · BD-095/109–112/421/434–436 | -1,431 |
| | **Total** | 171,529 B → 173,743 B | **+2,214** |

DERIVATION (`build_review.py`). Net growth is 1.29% of the extract, against the Part V cap of +15,000 B and the R3 +9% allocation. Bead and other-part recommendations are outside these patch totals.

## Detailed changes

### 1. Publish one M0 mill artifact with an S0 wire type

Both dependencies must point into S0. Read the frozen analog in market and add §18 economics only where that layer exists. TPO producer volume, mill receipts and nominal capacity are different measurands. Conserve only like-for-like receipt totals and keep the pre-selection audit private. The original missing-sawmill negative cannot fail a residual computed after equal shares are recomputed. The proposed negative plants the discrepancy after allocation, with separate frame and redaction cases. Public capacities, fine cells and stable aliases can still identify a mill. Treat the perturbation as one test, and hold exports that fail the independent disclosure check.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -111,2 +111,3 @@
 | corpus bundle (manifest, records, quarantine, tables) | ingest → main | FMT-CORPUS-1 with FMT-DATASRC-1 | P5B §33 |
+| analog mill universe | ingest → main | FMT-MILLU-1 | §33.8 |
 | resolver snapshots | ingest → main | FMT-SNAP-1 | P2 §12 |
@@ -1054,3 +1055,3 @@
 | FFOREST-REF-270 | `VintageRevisionConflict` | 6 | Retroactive source revision conflicts with bound `OutcomeVintageRule` (`stale_refs`, C056). | `fforest data resolver list --domain <r>` / resolve on bound `snapshot_sha256`; log revision separately |
-| FFOREST-REF-271 | `MillUniverseNotConserved` | 8 | Analog capacities for a `(state, product)` miss TPO receipts by `> 0.1%`, or county frame count `>` CBP establishments (§33.8 step 4). | `fforest data verify --corpus <id>` / fix frame or `registries/mill_events.toml` rows; never rescale silently |
+| FFOREST-REF-271 | `MillUniverseNotConserved` | 8 | §33.8 step 4: receipt residual, published CBP count cap, or uncovered positive mass. | `fforest data verify --corpus <id>` / repair frame or input basis; preserve the failed audit |
 | FFOREST-REF-553 | `OracleLanePreprocessorFailure` | 5 | M0–M2 external GIS oracle preprocessor or FVS-SN subprocess exited non-zero or timed out (`retryable=true`). | `fforest doctor --json` / inspect stderr digest in `QuarantineReport` & verify pinned container hash |
@@ -1123,37 +1124,50 @@
 
-**The analog mill universe (`AnalogMillUniverse`; the one artifact §18 mills and §19.3 basket nodes consume — neither
-builds its own).** `fforest-ingest::compile` builds one per wedge and `as_of` date (DESIGN):
-
-1. **Frame.** Open facilities in EPA FRS/ECHO under NAICS 321113, 321212, 321219, and 3221 [U: verify codes against
-   the NAICS 2022 manual at mirror time], plus EIA-63C pellet plants (`≥ 10 kt/yr`), inside the product's §19.3 E230
-   haul radius. FRS retains closed mills (E262), so step 2 always runs. *MVC-1 PNW/BC extension:* reads BBER OR/WA mill
-   censuses (App. E.4) and the BC Major Primary Timber Processing Facilities list [U: URL to App. E.7, gated on
-   OPEN-DATA-4].
-2. **Events (FMT-MILLEVT-1).** `registries/mill_events.toml`: one row per dated opening, closure, or curtailment,
-   each citing a mirrored primary document by `content_sha256` — state WARN notice, SEC 8-K, or company press release
-   (T3 facts-only; endpoints [U] until added to E.7). News articles are not a source. Facilities closed on or before
-   `as_of` leave the frame; later rows emit §19.9 `MarketEvent`s at their dates.
-3. **Capacity.** State × product TPO receipts `R(s, p)` (E261) split across the state's open class-`p` facilities in
-   proportion to EIA-63C capacity (pellets) or GHGRP Subpart AA biogenic CO₂ (pulp); sawmills and panel mills take
-   equal shares tagged `Assumed` (no free facility-level proxy). The allocated share sets §19.9's `practical` capacity;
-   `nameplate = practical` tagged `Assumed`; `economic` follows §18's contribution rule.
-4. **Conservation.** Before step 5, `Σ capacity(s, p) = R(s, p)` within `0.1%` for every `(s, p)`, and each county's
-   frame count `≤` CBP's establishment count; otherwise FFOREST-REF-271 names `(s, p)` and the residual (never silently
-   rescaled).
-5. **Selection and anonymisation.** Keep the five largest reachable facilities, including at least one pulp or pellet
-   outlet if reachable (§19.3 residue outlets). Each becomes `Analog-Mill-<n>` (carrying `RealEntityAnalog`, P4 §28.11)
-   at its haul-cell centroid, with capacity multiplied by a factor drawn uniformly from the split band `[0.85, 0.98] ∪
-   [1.02, 1.15]` (OPEN-DATA-10: symmetric `E[u] = 1` while excluding `(0.98, 1.02)` so 0% of draws violate the `±2%`
-   re-identification test, vs 13.3%/mill or 51.1% across 5 mills under continuous `[0.85, 1.15]`) on Philox stream
-   `(universe_id, n)`, held by `fforest-sealer` for confirmation worlds (INV-DATA-7). FRS ids, names, addresses, and
-   coordinates never leave `ingest/`; §33.5's residual PII scan against frame names and ids refuses any hit with
-   FFOREST-REF-266.
-6. **Output (FMT-MILLU-1, INV-SUB-1 crossing).** `pub struct AnalogMillUniverse { pub id: String, pub wedge: String,
-   pub as_of: ForestTime, pub nodes: Vec<MarketNode>, pub events: Vec<MarketEvent>, pub conservation: Vec<(StateCode,
-   ProductClass, Qty, Qty)>, pub sources: LicenceSet }` referencing §19.9's `MarketNode`/`MarketEvent`. **Known answer
-   (DERIVATION):** a 2-county TPO fixture (`1.00 M t/yr` sawlog, `0.60 M t/yr` pulpwood) with 3 open facilities (2
-   sawmills, 1 pulpmill) and 1 WARN closure `≤ as_of` on a 4th sawmill drops the closed mill, allocates `0.50 / 0.50 M
-   t/yr` sawlog and `0.60 M t/yr` pulpwood with `0.0%` conservation residual (omitting a sawmill without updating TPO
-   triggers FFOREST-REF-271), and after step 5 emits `Analog-Mill-1..3` each `≥ 2%` from unperturbed capacity with 0
-   residual name/id leaks (planted real name triggers FFOREST-REF-266).
+**AnalogMillUniverse (§18 and §19.3).** Ingest builds one artifact per wedge and as-of date. S0
+`fforest-core::data_contract` owns these wire types. Main projects them to §19.9, keeping the cell, reported
+capacity and evidence. M0 has no economic-capacity rule; §18 supplies it downstream at M2.
+
+```rust
+pub enum MillProduct { Sawlog, Panelwood, Pulpwood, Pelletwood }
+pub enum MillJurisdiction { Us([u8; 2]), Canada([u8; 2]) } // uppercase postal codes
+pub enum MillEventKind { Open, Close, Curtail, Resume }
+pub struct AnalogMillNode { pub id: String, pub kind: MillProduct, pub haul_cell: CellId,
+    pub practical: ExactQty, pub nameplate: ExactQty, pub capacity_class: EvidenceClass,
+    pub opened_at: Option<ForestTime>, pub residue_outlets: Vec<String> }
+pub struct AnalogMillEvent { pub node: String, pub kind: MillEventKind, pub at: ForestTime,
+    pub notice_days: u32, pub shifts: Option<u8>, pub end: Option<ForestTime>, pub evidence: Digest32 }
+pub struct AnalogMillUniverse { pub version: u16, pub id: String, pub wedge: String, pub as_of: ForestTime,
+    pub nodes: Vec<AnalogMillNode>, pub events: Vec<AnalogMillEvent>, pub sources: LicenceSet, pub label: Label }
+```
+
+1. Frame FRS/ECHO NAICS 321113, 321212, 321219 and 3221 [U: pin NAICS 2022 crosswalk], plus EIA-63C pellet
+   plants. Join/dedupe on the registered protected facility crosswalk and allocate across the whole receiving
+   state before filtering by §19.3 haul radius. Admit BC/BBER additions only with a matched regional receipt
+   total, unit and reference year. Missing opening date → None; no residue edge without an admitted destination.
+2. FMT-MILLEVT-1: `[[event]]` holds private facility key, kind, effective date, document date, receipt SHA-256,
+   and optional positive shifts and end date greater than effective date. Dates use §8 ISO date strings.
+   Require primary WARN, SEC 8-K or issuer notice; reject unknown keys, contradictory same-date events or
+   invalid bindings with 260. Sort by date then key; apply events through as-of, emit later events only for
+   retained aliases. Future openings join at effective time and require a separately bound capacity card.
+3. Allocate state × product **mill receipts** (exclude residues and origin-side production) in their native
+   exact quantity basis using EIA-63C or GHGRP AA weights only with complete positive same-year coverage.
+   Otherwise use equal weights, Assumed. Allocate integer quanta by largest remainder, ties by private key.
+   The result is an Estimated/Assumed practical proxy. Nameplate equals practical, tagged Assumed.
+4. On the complete frame, require |allocated−receipts| ≤ 0.001 × receipts, zero allocated at zero receipts,
+   and a nonempty frame for positive receipts. Compare exact county CBP establishment counts only for aligned
+   year/NAICS/support. For Redacted or absent counts, use an independently published like-for-like upper bound
+   if available; otherwise record the county FIPS in the private audit and check the comparable state count.
+   If that count is also unavailable, retain Unknown coverage and lower the capacity class to Assumed. An excess
+   or conservation failure is 271. Store expected and allocated ExactQty, basis, scope and reasons in the ingest-only audit. Group rows are keyed by (MillJurisdiction, MillProduct, reference year);
+   each binds observed/allocated ExactQty, sorted missing/redacted county FIPS (five digit strings),
+   source SHA-256s and verified/unknown count-cap state. Main receives the audit disposition, not the keys.
+5. Select five reachable mills by capacity then stable private key; replace the last selection with the largest
+   reachable pulp/pellet outlet when none was selected. Alias by rank within the universe; use only sealed
+   synthetic haul cells and Philox rank keys under INV-DATA-7. Draw equal arms uniformly on the §33.11 split
+   band. Release only after §33.5 residual identity scan (266) and OPEN-DATA-10's same-cell candidate check.
+6. FMT-MILLU-1 is the version-1 §12.4 canonical JSON payload in FMT-CAS-1; sort nodes by alias, events by date,
+   alias and kind. No private crosswalk, exact locations or unperturbed facility allocations cross. The public
+   manifest binds the promoted digest. Fixture `mill_universe_2county`: one closed mill drops; 1.00/0.60 M t/yr
+   receipts allocate 0.50/0.50/0.60 before perturbation. A suppressed county passes under a valid state cap;
+   state cap breach and removal of a nonzero allocated row before step 4 each return 271. Three aliases promote
+   and read in main; a planted real name returns 266. No fixture evidences production anonymity.
 
@@ -1216,3 +1230,3 @@
 | OPEN-DATA-9 | Define network-egress confinement for sealed confirmation sessions so agents cannot fetch underlying public corpora during scoring (INV-DATA-7). | §27/§28 Lead | M1 (month 6) | Container/sandbox policy + GATE-SEAL-01 check. | No network egress during confirmation sessions. |
-| OPEN-DATA-10 | Perturbation band and conservation tolerance for `AnalogMillUniverse` (§33.8 steps 4–5). | Data Lead | M1 (month 6) | Re-identification test: no analog within `±2%` of a facility's public capacity in its cell. | `[0.85, 0.98] ∪ [1.02, 1.15]` and `0.1%`. |
+| OPEN-DATA-10 | Analog release linkage audit and tolerance | Data Lead | M1 | On the protected frame, compare every alias against every plausibly matching public capacity in its cell and product; any ±2% match or unique candidate after joins holds release (266). | Split band `[0.85, 0.98] ∪ [1.02, 1.15]`, residual tolerance `0.1%`; use a fully synthetic frame when the audit is absent or fails. |
 
```

### 2. Specify the pinned wood-card input and typed claims

A reader built from the original prose silently invents column order, uncertainty, unit conversions and a source scope. The admitted subset below is based on every selected manifest and source blob. It distinguishes input syntax from pack schema 8. The EMC bundle is an extra required input. The three-decimal cited values cannot satisfy a relative 10⁻¹² check. Test the unrounded formula and compare rounded display separately.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -574,3 +574,3 @@
 | **P3a** | green bending MOE and Mp for loblolly, coast Douglas-fir, western hemlock | `WoodMoistureLaw` | upstream (UA-FSIM-3) | M1 |
-| **P3b** | green and 12% strength completion; DERIVATION 33 × 10 × 2 = 660 − ≈ 50 present ≈ 610 claims (B1 §6.7) | strength laws [U] | upstream (UA-FSIM-4) | M2 |
+| **P3b** | cited green and 12% strength completion; enumerate `(species, property, moisture)` missing from the pinned ledger before estimating work | strength laws [U] | upstream (UA-FSIM-4) | M2 |
 | **P3c** | new packs: shortleaf pine, red alder, Pacific silver fir | as P3a/P3b | upstream (UA-FSIM-5) | M1–M2 |
@@ -581,5 +581,5 @@
 
-**Hazard (FACT + [U]).** Loblolly's only pack SG is 0.51 at 12% MC (`properties.tsv:35`; X-B1-12); the handbook's
-basic SG is 0.47 [U: page to transcribe]. Reading "specific_gravity" as basic overstates biomass and
-carbon by 0.51 / 0.47 − 1 = 8.5%, so SG basis is a type (§8) and P1 has its own name.
+Loblolly's pinned SG is 0.51 at 12% MC (`properties.tsv:35`). The FPL Handbook basic-SG candidate 0.47 needs
+its table edition and page bound before use; substituting 0.51 for 0.47 would overstate results by 8.51%
+(DERIVATION, `r3_partv_numbers.py`). SG basis is a type (§8), so a P1 twin needs its own cited value.
 
@@ -591,5 +591,37 @@
   the pin are read; a pack in review is served by its labelled twin (INV-CARD-1).
-- **Reader.** `fforest-growth::cards` parses `material-tsv-v1` rows (`xtask/src/matdb_pack.rs:123`) into Claims with
-  unit, basis, validity box, class and source (pack @ rev, line), and implements three FPL-GTR-282 forms as
-  analogues of fs-material, never linking it (`wood_moisture.rs:6–12`; M moisture %, T °C, h relative humidity):
+- **Reader (M0 `material-tsv-v1` subset).** Read UTF-8 LF/CRLF; no BOM, NUL or blank records. Fields are
+  literal TAB-separated without escapes. Manifest header `frankensim.matdb-manifest.v1` or `.v3` with the same
+  prefix. Required singleton rows: `pack_id id`, `redistribution permitted reason`, `citation text`,
+  `license id`. `source id relative_path material-tsv-v1` binds a pinned regular file, refusing absolute
+  paths, traversal, symlinks and undeclared members. In v3, `axis src dst kind` and `property src dst kind`
+  are unique maps; allowed kinds are dimensional, absolute-temperature, thermal-conductivity and
+  moisture-dry-mass. Source header is `frankensim.matdb-source.v1`. Its row forms, space-separated below:
+
+  | Row | Fields after tag |
+  |---|---|
+  | observation | id, specimen, method, caveats (`-` allowed) |
+  | scalar | claim id, comma-separated observation ids, property, value, unit, interpolation |
+  | curve | claim id, observation ids, property, axis, x unit, y unit, comma-separated x:y points, interpolation |
+  | validity | claim id, axis, lower, upper, unit |
+  | uncertainty | claim id, `unstated|absolute|relative`, magnitude, unit, confidence, confidence unit (four `-` for unstated) |
+
+  IDs are nonempty ASCII alphanumeric plus `_.-`, ≤128 B. Use finite signed decimal with optional exponent;
+  normalize −0 to +0. Unit table: `1` unity, `%` ×0.01, `kPa/MPa/GPa` ×10³/10⁶/10⁹ to Pa,
+  `kJ/m3` ×10³ to J/m³; `J/kg/K` is permitted for heat-capacity curves. `kg/m3` and `kg/m^3` alias. `K, K-1, K-2, N, W/m/K, J/kg/K` are SI.
+  Enforce property/axis measurands (§8.4), unique IDs, existing references, one validity per claim/axis and
+  one uncertainty per claim (absent → Unstated). Bounds are inclusive and ordered; curves have ≥2 increasing
+  x values in one dimension; `linear` interpolates inside, `tabulated` reads exact knots, `constant` applies to
+  scalar validity. Absolute widths use value dimensions and no affine offset; relative widths and confidence
+  are unitless ratios, confidence unit must be `1` and value in (0,1), width ≥0. Bound manifest and line to 1 MiB, source to 64 MiB,
+  bundle to 256 MiB, 256 sources and 200,000 rows (origin bounds). Bad syntax, dimension, reference or limit
+  returns 539 with pack/path/line/field. Before dispatch normalize field/property/axis keys to lowercase
+  underscore and reject coordinate/CRS, plot/map-unit/parcel IDs, easting/northing, latitude/longitude,
+  geometry and WKT with 538; citation text stays untrusted and is never a location input. Other profiles
+  require their own admitted grammar. Lineage: FF-SIM-00 `xtask/src/matdb_pack.rs:1044,1836,5214–5465`.
+
+- **Law analogues.** Use required named claims from the pinned cards (§32.10); M is dry-basis percent, T °C,
+  h fractional RH. Refuse a missing coefficient with 532 and a query outside the intersection of admitted
+  validity and the equation domain with 533. Eq. 5-3 uses the declared branch through M_p and P_g above it where the source admits that regime. Require
+  positive P₁₂/P_g and M_p>12, 0≤S₀<1, M_fs>0, and h and T within both coefficient and card supports.
+  Moisture-specific support on a 12% coefficient binds the reference point, not every evaluation point.
   - **Eq. 4-5 (EMC):** M = (1800/W)·[Kh/(1 − Kh) + (K₁Kh + 2K₁K₂K²h²)/(1 + K₁Kh + K₁K₂K²h²)], each of W, K, K₁,
@@ -599,9 +631,10 @@
   - **Eq. 5-3 (property below M_p):** P(M) = P₁₂(P₁₂/P_g)^((12 − M)/(M_p − 12)); known answers in GATE-CARD-01a.
-- **Basis mapping.** GTR-282 `specific_gravity` maps to `SgBasis::AtMoisture(12%)`, `specific_gravity_basic` to
-  `SgBasis::Basic`; a `dimensional` moisture axis maps to dry basis only through a row of
-  `registries/card_conventions.toml` (FMT-CARDCONV-1: pack, axis, basis, citation). M0 ships one row, Sitka
-  (`spruce-sitka-fpl-gtr282/manifest.tsv:10`), which GATE-CARD-01a needs. An unmapped property is refused (531).
-- **Downstream corpus.** Format-identical to FrankenSim (`material-tsv-v1`; `constitutive-v1` for allometry, taper,
-  growth). Biological and economic cards are capped at Estimated or ModelledCalibrated until a regime holdout
-  exists (D6).
+- **Basis mapping.** GTR-282 `specific_gravity` is `SgBasis::AtMoisture { mc: 12/100 }`;
+  `specific_gravity_basic` and the GTR-190 sapele/teak `specific_gravity_green_basis` are Basic (ovendry mass,
+  green volume). A Janka load in N is force, not pressure. `moisture-dry-mass` is explicit; a dimensional
+  moisture axis uses a cited FMT-CARDCONV-1 row (pack, axis, basis, citation), else 531 at law use. The Sitka
+  dry-basis row is the first law fixture (manifest line 10); it does not certify every pack's law domain.
+- **Downstream corpus.** Physical twins use the same reader. Biological/economic cards own their schemas at
+  the consuming model, cap at Estimated until a regime holdout, and preserve citation and twin identity.
+  No `constitutive-v1` compiler is required by BD-449.
 
@@ -671,9 +704,19 @@
 ```rust
-pub struct CardPin { pub fsim_rev: String, pub bundles: Vec<(String, GitBlobId, Digest32)> } // FMT-CARDPIN-1
-pub enum CardSource { Upstream { bundle: String, rev: String, line: u32 },
-    Downstream { card: CardId, twin_of: Option<UpstreamAskId> } }
-pub struct CardClaim { pub property: PropertyName, pub value: Qty, pub basis: Basis, pub validity: ValidityBox,
+pub struct CardPin { pub fsim_rev: String, pub files: Vec<CardPinFile> } // FMT-CARDPIN-1
+pub struct CardPinFile { pub path: String, pub git_blob_hex: String, pub digest: Digest32, pub rows: Vec<u32> }
+pub enum CardSource { Upstream { path: String, rev: String, line: u32 },
+    Downstream { card: String, twin_of: Option<String> } }
+pub enum CardBasis { Dimensional, Gravity(SgBasis), Moisture(MoistureBasis) }
+pub struct MaterialQty { pub si: f64, pub unit: UnitRef } // §8.4 measurement UnitRef
+pub enum CardValue { Scalar(MaterialQty), Curve { axis: String, points: Vec<(MaterialQty,MaterialQty)>,
+    linear: bool } }
+pub enum CardUncertainty { Unstated, Absolute { width: MaterialQty, confidence: f64 },
+    Relative { fraction: f64, confidence: f64 } }
+pub struct MaterialAxisBound { pub axis: String, pub lower: MaterialQty, pub upper: MaterialQty, pub basis: CardBasis }
+pub struct CardClaim { pub property: String, pub value: CardValue, pub basis: CardBasis,
+    pub validity: Vec<MaterialAxisBound>, pub uncertainty: CardUncertainty,
     pub class: EvidenceClass, pub source: CardSource }
-pub struct LawCompleteness { pub law: LawId, pub equation: EquationId /* Eq4_5 | Eq4_9 | Eq5_3 */,
-    pub species: SpeciesId, pub present: Vec<PropertyName>, pub missing: Vec<PropertyName> }
+pub enum WoodEquation { Eq4_5, Eq4_9, Eq5_3 }
+pub struct LawCompleteness { pub equation: WoodEquation, pub species: SpeciesId,
+    pub present: Vec<String>, pub missing: Vec<String> }
 ```
@@ -721,3 +764,3 @@
 |---|---|---|---|
-| GATE-CARD-01a | offline: each cached bundle's BLAKE3 against CardPin; grammar, units, validity, basis of each consumed row; known answers | 0 digest, parse or mapping errors (530, 539 CardRowMalformed, 531). Eq. 5-3 on Sitka (`properties.tsv:49,61,64`: P12 = 10,800 MPa, Pg = 8,500 MPa, Mp = 27%) gives 10,800.000, 9,813.452, 8,917.023 MPa at 12, 18, 24% MC; FPL white ash: 103,000 × (103,000 / 66,000)^(4/12) = 119,472.6 kPa vs handbook 119,500, within 50 kPa (`wood_moisture.rs:809–815`); Eq. 4-5, 4-9 as §32.5 (DERIVATION, `python3`); rel. error ≤ 10⁻¹². Planted: loblolly Eq. 5-3 refused (532), its Eq. 4-9 passes | M0 |
+| GATE-CARD-01a | offline BLAKE3 + grammar/bases over 35 species packs and the EMC bundle | 0 digest/parse errors; both GTR-190 Basic claims preserve 0.55. Sitka P12/Pg/Mp = 10800/8500 MPa/27%; compare the unrounded Eq. 5-3 reference at 12, 18, 24% with rel. ≤ 10⁻¹²; display 10800.000, 9813.452, 8917.023 MPa. White ash: 103000 × (103000/66000)^(4/12) kPa, compare 119500 within 50 kPa. Eq. 4-5/4-9 use similarly unrounded references. Planted 530/531/538/539; loblolly Eq. 5-3 → 532, Eq. 4-9 passes. | M0 |
 | GATE-CARD-01b | parity with the worker build at the same pin | every consumed claim equals `fs-matdb-store` (value, unit, validity); Eq. 5-3 and 4-9 analogues equal fs-material on 10³ moisture points per complete species (rel. ≤ 10⁻¹²) | M2 |
```

### 3. Freeze FMT-SURF-1 framing and interpolation semantics

A raw BLAKE3 separator prescription leaves length parsing and CAS identity ambiguous. The inner payload identity and FMT-CAS-1 root serve different purposes. Integer or categorical coordinates should never be interpolated into new codes. Fit error measures observed simulation discrepancy and supplies no confidence coverage.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -648,16 +648,33 @@
 ```rust
-pub struct StudyId(pub String);  // "WS-KILN" | "WS-CHAR" | "WS-STEM"
-pub struct InputRecord { pub kind: InputKind /* Card | Schedule | CardPin */, pub id: String, pub digest: Digest32 }
-pub struct SurfaceAxis { pub name: String, pub unit: UnitId, pub kind: AxisKind /* Continuous | Categorical */,
-    pub knots: Vec<f64> }  // strictly increasing; categorical: codes
-pub struct SurfaceFit { pub held_out: u32, pub max_abs: f64, pub rms: f64 } // interpolated vs simulated
-pub struct SurfaceHeader { pub study: StudyId, pub output: (String, UnitId), pub fsim_rev: String,
-    pub worker_digest: Digest32, pub toolchain: String, pub inputs: Vec<InputRecord>, pub axes: Vec<SurfaceAxis>,
-    pub validity: ValidityBox, pub class: EvidenceClass /* ≤ Estimated */, pub fit: SurfaceFit }
+pub struct InputRecord { pub kind: InputKind, pub id: String, pub digest: Digest32 }
+pub enum InputKind { Card, Schedule, CardPin }
+pub enum AxisKind { Continuous, Categorical }
+pub struct SurfaceAxis { pub name: String, pub unit: UnitRef, pub kind: AxisKind,
+    pub knots: Vec<f64>, pub valid: (f64, f64) }
+pub struct SurfaceFit { pub held_out: u32, pub max_abs: f64, pub rms: f64 }
+pub struct SurfaceHeader { pub version: u16, pub study: String, pub output: (String, UnitRef),
+    pub fsim_rev: String, pub worker_digest: Digest32, pub toolchain: String, pub inputs: Vec<InputRecord>,
+    pub axes: Vec<SurfaceAxis>, pub class: EvidenceClass, pub fit: SurfaceFit }
 pub struct SurfaceArtifact { pub header: SurfaceHeader, pub values: Vec<f64>, pub digest: Digest32 }
-// One artifact per (study, output). values: row-major (last axis fastest), Π knots long, finite LE binary64;
-// digest = BLAKE3(canonical JSON of header ‖ 0x00 ‖ value bytes). Query: categorical axes match a knot; continuous
-// axes interpolate multilinearly (2^d corners, d ≤ 4); off the box → 533 with the clamped point. The Claim's
-// half-width is fit.max_abs.
 ```
+
+One output per artifact. Payload is `u16le(1) || u32le(header byte count) || canonical UTF-8 header JSON ||
+row-major f64le values` (last axis fastest). The header's JSON is an explicit ADR-LEDGER-03 exception;
+§30.6 P-8 defines canonicalization. No padding, noncanonical form or trailing bytes. Payload digest is
+BLAKE3 derive-key context `FMT-SURF-1` over the entire payload; stage the FMT-CAS-1 object under its CAS root.
+Both readers validate before allocating: compare lengths with the object size and checked product of knot
+counts, unique axes/inputs, 1–4 axes, finite canonical scalars, increasing knots, at least 2 per continuous
+axis and 1 per categorical axis, integer category codes, ordered ranges with nonempty support, held_out > 0,
+and class Estimated or lower under §7's active evidence ceiling. Use finite nonnegative errors, RMS ≤ max_abs subject
+to one rounding ulp, and the exact output measurand/axis units of the registered study. Malformation or either digest mismatch → 218, valid wrong pin → 534.
+
+Use exact knots on categorical axes; unknown categories return 533 with valid codes and no projected point.
+For continuous axes intersect inclusive validity and knot extrema; an out-of-range axis returns 533 with the
+clamped diagnostic point, never a value. Interior evaluation uses the enclosing adjacent knots, fixed axis
+order and multilinear weights; exact boundary knots use the endpoint. Missing/extra axes refuse 533. Each
+finite output Claim reports fit.max_abs as held-out discrepancy. RMS is sqrt(mean(e²)); e is held-out
+interpolant minus simulator output. KAT `surface_2x2`: rows [0,2,4,6] on [0,1]² yield 3 at (½,½);
+(-1,½) refuses with (0,½); mutate count, NaN, order, class or hash → 218; pin → 534.
+The S0 wire structs and payload writer/reader live in `fforest-core::data_contract`. Keep runtime provenance
+comparison at the caller. The inner digest is bound in the promotion receipt; the CAS root is the object id.
 
```

### 4. Settle public forecasts in main after immutable capture

The lead has already assigned WP-08 the only score and monitor implementation. The remaining boundary needs a concrete handoff and idempotent settlement. First observed bytes after a missed release cannot stand in for first publication. Frozen missing slots must remain in the estimand, with confidence claims driven only by P2’s eligibility and power rules.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -111,3 +111,3 @@
 | corpus bundle (manifest, records, quarantine, tables) | ingest → main | FMT-CORPUS-1 with FMT-DATASRC-1 | P5B §33 |
-| resolver snapshots | ingest → main | FMT-SNAP-1 | P2 §12 |
+| resolver snapshots, with mirror and publication evidence | ingest → main | FMT-SNAP-1 | P2 §12, §33.7 |
 | worker reduced surfaces | worker-fsim → main | FMT-SURF-1 | §32.8 |
@@ -1075,3 +1075,3 @@
 | `fforest data resolver list` | M0 | `read` (agent) | `--domain <region>` | Lists `ResolverSourceSpec` rows (cadence, lag bounds, vintage rule, cluster unit, unit basis). Power, `n_req`, and eligibility live in P2 §10.9 (`forecast lanes`). |
-| `fforest data resolver snapshot` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--stream <id>`, `--anchor <rfc3161\|git>` | Captures first-publication public resolver artifact, hashes bytes, appends revision-safe event to `fforest-ledger`. |
+| `fforest data resolver snapshot` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--stream <id>`, `--anchor <rfc3161\|git>` | Captures publisher bytes and witness/mirror receipts; stages FMT-SNAP-1 for promotion. Main imports the receipt as described below. |
 
@@ -1161,9 +1161,17 @@
 
-Lane cadences, 6/12/24-month strict counts, `n_eff`, MDEs, and gate eligibility are owned by **P2 §10.4–10.5**
-(C052–C066, C099–C100; e-process inflation `≈ 2.1×` fixed-n, `≈ 3.7–4.2×` with telescoping `α_i`, and Kish clustering
-live in **Appendix D**). MDEs follow one-sided `α = 0.05`, power `0.8`: `δ = 2.486/√n_eff` (DERIVATION:
-`z_0.95 + z_0.80 = 1.64485 + 0.84162 = 2.48647`; e.g., `n = 290 → 0.146`, `n = 23 → 0.518`, `n = 55 → 0.335`; LDAF
-6–7 quarters gives `n_eff = 7.14–35 → δ = 0.42–0.93`, reconciling P2 §10.5's 6-quarter `7.1–30 → 0.45–0.93`). Every
-M0–M4 lane resolves on `FirstPublicationHashed` with later revisions logged separately (FFOREST-REF-270);
-`FinalRevisionAtHorizon` is legal only on a `resolvers.toml` row citing the publisher's revision policy (§33.4).
+**Capture and settlement (BD-432, DESIGN).** Ingest records publisher release id, observation bounds, blob
+SHA-256, retrieval, terms and witness in the promoted FMT-SNAP-1 bundle. Earliest independently evidenced
+publisher issue is First; a later fetch after a missed issue stays missing unless the original issue is
+independently recovered. A repeated hash deduplicates; a changed hash for the same release is Restated, 270,
+and preserves the first score. 268 records fetch failure. Main verifies source, digests, mirror principal and
+witness and checks the registered publisher issue id and vintage policy before appending the snapshot event (258 if unpinned); it uses P2 §10.3/§10.6 to resolve and score.
+
+Run WP-08 on the frozen due roster ordered by P2 ResolutionOrder. Use its registered CRPS, Interval, Brier
+or AuctionOutcome plus LossSpan. Aggregate normalized paired baseline-minus-candidate losses equally within each final
+block and update once per distinct lane/block/roster digest. Carry slot states and claim/resolution refs in
+the ledger receipt; a duplicate import returns the existing receipt. For missing slots use the registered
+worst improvement (loss lower minus upper), never remove them. Keep Void/Redacted and revision counts
+separate under P2 §10.3/§10.6. KAT `campaign_two_blocks`: Brier paired losses (1,0) plus one missing slot
+yield 0 in the first block; a single (1,0) yields 1 in the next. A restatement never advances either monitor;
+model prior → 256; outside LossSpan → 231. P2 owns all cadence-independent n_eff, MDE and eligibility math.
 
```

### 5. Give envelope provenance and quarantine contracts lower-layer homes

A dynamic envelope must distinguish no data, actual coverage gaps and withheld metadata. Preserve per-source terms and T3 conditions across joins, because a numeric maximum cannot authorize export. Give the verifier stable known answers and keep provenance references safe under the label policy.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -968,14 +968,17 @@
 
-// DESIGN — ingest-closure compiler & quarantine interfaces (fforest-ingest)
+pub struct DataLaneProvenance { // FMT-ENV-1 keys in this order
+    pub synthetic: bool, pub mvc_tier: Option<MvcTier>, pub license_ceiling: Option<LicenceTierKey>,
+    pub confidentiality_join: Label, pub notice_digest: Option<Digest32> /* SHA-256 */,
+    pub coverage_gaps: Vec<Digest32>,
+}
+pub struct ValidationCorpusManifest { // FMT-CORPUS-1; S0
+    pub corpus_id: String, pub tier: MvcTier, pub synthetic: bool,
+    pub sources: Vec<DataSourceRecord>, pub licences: LicenceSet, pub notice_bundle_sha256: Option<Digest32>,
+    pub compiled_landbase_digests: Vec<Digest32>, pub analog_mill_universe: Option<Digest32>,
+}
+// Ingest only
 pub struct QuarantineReport {
-    pub source_id: String, pub dialect_id: String, pub rows_read: u64,
-    pub rows_emitted: u64, pub rows_redacted: u64, pub rows_not_observable: u64,
-    pub rows_dropped: u64,                 // MUST equal 0 (FFOREST-REF-261); rows_read == rows_emitted + rows_redacted + rows_not_observable + rows_dropped, else 261
-    pub pii_tokens_detected: u64,          // >0 after strip => FFOREST-REF-265
-    pub cas_digest: [u8; 32],
-}
-pub struct ValidationCorpusManifest {      // FMT-CORPUS-1; signed/hashed input to Landbase & gym
-    pub corpus_id: String, pub tier: MvcTier, pub synthetic: bool,
-    pub sources: Vec<DataSourceRecord>, pub licences: LicenceSet, pub notice_bundle_sha256: [u8; 32],
-    pub compiled_landbase_digests: Vec<[u8; 32]>,
+    pub source_id: String, pub dialect_id: String, pub rows_read: u64, pub rows_emitted: u64,
+    pub rows_redacted: u64, pub rows_not_observable: u64, pub rows_dropped: u64,
+    pub pii_tokens_detected: u64, pub cas_digest: Digest32, pub stderr_digest: Option<Digest32>,
 }
@@ -987,2 +990,9 @@
 FMT-MILLEVT-1 (`registries/mill_events.toml`, §33.8), and FMT-MILLU-1 (`AnalogMillUniverse` crossing, §33.8).
+FMT-DIALECT-1 rows bind dialect id, source, vendor/version, container, source columns, measurand and support,
+CRS/time zone where applicable, absence tokens and PII strip roles. Bind before parse (260). Partition logically
+parsed input records once into emitted, redacted or not observable; malformed records retain their position and
+refuse 261 before publication. PDF/GIS oracle outputs keep original and conversion digests. FMT-NOTICE-1 sorts
+by (source_id, licence_id, text, change_note) and deduplicates identical entries; UTF-8 LF and canonical JSON map
+carry source, attribution, licence URL, terms digest and change note. Missing mandatory facts-only bounds hold
+raw export (264). Persist the input source ids/terms for every joined licence, including T3.
 
@@ -1059,6 +1069,8 @@
 
-All data-lane verbs (cluster `data`; `corpus` and `resolver` retained as aliases per P4 §29.4) emit FMT-ENV-1
-(defined in P2 §11.4; example and stream rules in P4 §29.6). This section owns the six `epistemic.provenance` fields
-(`synthetic`, `mvc_tier`, `license_ceiling`, `confidentiality_join`, `notice_digest` required at T2, `coverage_gaps`
-mask digests); `fallbacks_active` records oracle-lane `Transferred` Landbases and MVC-0/1 paywall ceilings.
+Data verbs emit FMT-ENV-1 (P2 §11.4). Compute provenance from admitted input ancestry: OR synthetic, highest
+MVC tier present, max licence tier for display, §28.11 Label join, sorted unique authorized gap-mask digests.
+Null tier and notice plus empty gaps represent no data. T2 requires a verified notice SHA-256 even in a T2+T3
+join; absence returns 253 before export. A refused result exposes only metadata permitted by §28.11.
+Empty data always has decision_grade=false. Fixture: T2+T3 retains both policies and the notice; withholding a
+restricted mask exposes no digest; empty produces no grade. Fallbacks bind their actual provenance and ceiling.
 
```

### 6. Make FF-FA-00 an admission suite for the P3C protocol

The source anchor used for exit mapping covers only one FA exit. A native Workpaper and a signed forestry intent exercise different parsers and authorities. Verification has to induce phase-specific crashes and check entry counts, preserve exact evidence, then test a positive lookup with the admitted executable. Source inspection found no supported read-only key lookup in the examined CLI surface. Keep named-build lookup and adjustment admission pending independently of synthetic recovery tests.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -1240,6 +1240,4 @@
 
-P3C §25 defines the FA bridge (`FaIntent`, `SlotState`, `FaPin`, slot key FMT-FAKEY-1, call protocol ADR-ACCT-10,
-exit translation, codes 501–512, verbs, GATE-FA-02/-03). This section owns which FA build the bridge calls and how
-that pin moves (§34.2), the acceptance record at a pin (§34.3) and the register of asks to every sibling (§34.4).
-The link ban is FFOREST-REF-563 (§30.9).
+P3C §25 owns FMT-FAINTENT-1, FMT-FAKEY-1, the state machine, native Workpaper certification and exits
+501–513. This section owns FF-FA-00, pin admission and sibling asks. 563 enforces the link ban (§30.9).
 
@@ -1247,11 +1245,11 @@
 
-- **ADR-FA-05 — The bridge calls one FA build, which moves only by drift record.** FF-FA-00 holds FA's revision
-  (read `b91345bc`, 2026-11-27; HEAD `47a8b993`), the digest of the `fa` binary built from its `git archive` and of
-  FA's exit table (`registries/exit_codes.toml:30–34`; §25.4 translates it). Why: FA was RED at its last verified
-  tip (`README.md:16`; E078), and its exits and JSON are the contract a silent upgrade would change. *Rejected:*
-  tracking FA HEAD (moves the contract under live slots); vendoring FA source (a fork, KILL-FA-BRIDGE).
-- **Every call** checks both digests first; a mismatch is P3C's FFOREST-REF-505 (exit 8).
-- **Re-pin** only by a GATE-SUB-02 drift record (quarterly, and when an FA ask lands): GATE-FA-01 green at the new
-  pin before any call, and no slot `Sent` or `Unknown` at the old one (INV-ACCT-3). Before M4 there are no FA
-  calls; §25's outbox and Workpapers carry the intents.
+- **ADR-FA-05 — Admit one FA build and move it only by drift record.** FF-FA-00 binds the source revision,
+  toolchain and target, executable digest and full `registries/exit_codes.toml` digest. `b91345bc` is a
+  source-read candidate (README:16 reports RED at 46e48c36102d). *Why:* moving the executable can change exit
+  interpretation, key admission and the state a retry sees. An immutable candidate and isolated conformance
+  book allow us to exercise those semantics before touching any Real slot. *Rejected:* HEAD tracking (changes
+  the contract under live slots); vendoring (obliges forestry to maintain a second GL).
+- Check both digests per call (505). Re-pin through GATE-SUB-02 with a same-build GATE-FA-01 record and all old
+  Sent/Unknown slots reconciled before switching traffic. Test candidates on isolated books at M4. OPEN-ACCT-4
+  and OPEN-ACCT-6 hold Real release while lookup or adjustment evidence is missing.
 
@@ -1261,15 +1259,22 @@
 |---|---|---|---|
-| GATE-FA-01 | one record at the FA pin: bridge cases (1)–(13) below and §25.7's content cases; GATE-FA-03 runs at the same pin | digests equal FF-FA-00; every case passes | M4; each re-pin |
-
-Bridge cases (lineage: mining's FA-ACC-01…13; exits after §25.4): (1) each verb used returns FA's envelope and a
-tabled exit, never 1; (2) one intent twice → `already_recorded`, same entry refs; (3) one slot key, other members →
-exit 6, nothing posted; (4) a Workpaper at the detail-row cap (128, P3C §25.1), at cap + 1, and with a
-non-folding summary → accept, refuse, refuse; (5) generated-only evidence, Agent profile, trunk → refused; (6) an
-Original into a Closed period → FA-REF-010, exit 7; an approved Adjusting entry → accepted; (7) `fa replay` of the
-trial balance for forestry-posted months → byte-identical; (8) `fa bundle produce`, `fa-verify` → exit 0; after a
-one-byte tamper, 8; (9) release build, 10⁵-entry book, 300 summaries → p99 ≤ 2 s per post (TARGET); (10) a unit
-leg → refused; after UA-FA-1 an unbalanced one → FA-REF-001, exit 3; (11) only if OPEN-FA-1 admits `fad`: a
-second `fad` on one book → FA-REF-018, exit 6, and the outbox; (12) `fa` killed between dry run and commit at
-1,000 seeded points → no duplicate; the slot is `Unknown`, reconciled by key (506); (13) a batch of
-external-subledger summaries → accepted, or per-entry posting recorded.
+| GATE-FA-01 | `scripts/e2e/fa_pin.sh`, cases 1–13 and §25.7, same-pin GATE-FA-03 | All applicable cases pass on the recorded executable and protocol; unresolved lookup/adjustment = Pending. | M4 and each re-pin |
+
+| Case | Pin-conformance outcome (P3C §25.4 owns translation) |
+|---|---|
+| 1 | Validate the signed forestry message before compiling FA JSON. Tamper → 505, zero calls. Every admitted verb emits the pinned envelope and a tabled exit. |
+| 2 | Use the compact §25.4 golden, below FA's 64-byte cap. Exact replay → already_recorded with original entry, evidence and certificate; entry count unchanged. |
+| 3 | Same key with changed intent/evidence → typed FA 6 and proven no publication, mapped to 507/Replan. Check book, history and outbox before/after. |
+| 4 | 128-row independently Reviewed native Workpaper passes; 129 rows, unbalanced/non-folding detail or wrong source fail. Verify exact evidence/OID and certificate binding. |
+| 5 | Refuse generated-only provenance and wrong reviewer/grant: typed FA 3/7 with proven no publication → 507/Refused. |
+| 6 | Closed Original → FA-REF-010/7, zero new entries. Require one positively certified authorized Adjusting case on the candidate under OPEN-ACCT-6. |
+| 7 | Replay the historical trial balance at frozen head; compare canonical result bytes. |
+| 8 | Bundle verify 0; one-byte tamper 8. |
+| 9 | Release executable, 10⁵-entry book, 300 posts; nearest-rank p99 ≤ 2s (TARGET), include every timeout as a failure. |
+| 10 | Physical unit leg refuses (P3C 501); after UA-FA-1 admission, native unbalanced units → FA-REF-001/3. |
+| 11 | If OPEN-FA-1 admits fad, second writer lease → FA-REF-018/6 and outbox held. Otherwise record inapplicability. |
+| 12 | 1,000 seeded kills across import, review, dry run, before Sent, Sent/pre-commit, mid-commit and post-publication/pre-ack. Before Sent retain durable phase (504 or 505). After Sent, unproved outcome → 506/Unknown; require positive read-only same-book lookup (UA-FA-9) returning original entry/cert, zero redispatch. Negative, absent or conflicting evidence stays held. |
+| 13 | Test batch admission with equivalent per-entry totals and certs; default to ordered per-entry publication and assert preserved partial state. |
+
+Count CAD translation as local Workpaper parity until a native FA case certifies it. Stub cases are state-machine
+checks. A same-build positive lookup must show identical committed book head before and after the read.
 
@@ -1287,6 +1292,7 @@
 
-**ADR-UA-01 — Every ask carries a fail-closed local path and a needed-by milestone (`none` when the local path is
-complete).** Why: an ask without a fallback is a hidden dependency on a schedule forestry does not control.
-*Rejected:* milestones that wait on asks; editing siblings (INV-UA-1). The lead routes asks, with the owner's
-approval, to each target's channel; rows are drafted, not sent, in `registries/upstream_asks.toml` (FMT-ASK-1).
+**ADR-UA-01 — Each ask has a local fallback and a needed-by milestone (`none` if complete).** *Why:* upstream
+release timing is outside our control. A checked fallback keeps the forestry milestone executable and makes the
+integration tradeoff visible. *Rejected:* wait-only asks (no local completion); edits in siblings (bypass the
+maintainer’s landing lane). FMT-ASK-1 `[[ask]]` has id, target, request, anchor, fallback, needed, status
+(Drafted|Sent|Landed|Declined), optional patch digest, sent time and landed rev. Lead routes with owner approval.
 
@@ -1308,3 +1314,4 @@
 | UA-FA-1…5 | FA | in order: units (short ton, tonne, MBF, m³, cord, CCF, acre, ha, tCO2e); custom dimension kinds (tax blocks vs GAAP pools); consolidation (translation, CTA, unrealized-profit elimination); authenticated segregation of duties; close-run cap above 16 | P3C §25.1; E077, E080, E081 | money legs + memo (ADR-ACCT-04); chart-leaf encoding; per-entity statements; release via `fforest-authd`; two close runs | M4 |
-| UA-FA-6…8 | FA | in order: units-of-production depletion schedule with supersession; fair-value remeasurement, non-currency `Rate` documents (IAS 41); document kinds (cruise, scale ticket, appraisal, deed, permit) | R4 §10 P1 | computed in §25, posted as money; marks computed in the pack; generic kind + tag | M4; UA-FA-7 after |
+| UA-FA-6…8 | FA | in order: superseding depletion schedule; fair-value remeasurement and Rate; document kinds | §25 | local workpapers and money-only intents; generic document kind/tag | M4; UA-FA-7 after |
+| UA-FA-9 | FA | Supported read-only book/key lookup returning intent/evidence, entry and certificate | §34.3 case 12; OPEN-ACCT-4 | 506 held, signed outbox/Workpapers, Real release held | M4 |
 | UA-SUITE-1 | suite owners | one toolchain (2026-07-06 and 2026-08-25 → 2026-08-31) | X-B1-7; R5 §7.5 U-7 | a closure per toolchain | none |
```

### 7. Reconcile pinned source facts and dependency admission

The v0.5.1 SQLite and v0.4.1 NetworkX lockfiles resolve 0.6.2. They cannot corroborate the extract’s 0.7.0 cohort without separate revisions. Source manifests permit a candidate graph, while an admitted build must record resolved features and artifacts. A source license file and package payload are separate checks. The mining deny skips are evidence for what to look for, with each forestry skip earned by its own graph.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -15,11 +15,9 @@
 |---|---|
-| asupersync 0.7.0 is the latest tag (2026-11-21); HEAD `9c64d5d89` is 197 commits past it | `Cargo.toml:24`; E101 |
-| Lockfiles resolve asupersync 0.7.0 (8 repos, incl. frankensqlite, frankenscipy, franken_networkx), 0.6.2 (fastmcp_rust, frankensearch, frankenlife, franken_mining), 0.5.0 (FA) | X-B1-1; C003 |
-| No `[patch]` folds fsqlite 0.5.1 onto 0.7.0 (it acts only within `^0.6.2`; `=0.6.1` fails to resolve); collapse needs fsqlite on ^0.7, from crates.io or a git rev at or after `2fd94f0f7` | C004; C090 |
-| crates.io fsqlite tops out at 0.5.1 on asupersync 0.6.2; untagged HEAD `9433883bb` declares 0.7.0 with `Cx` in public APIs | `v0.5.1:Cargo.toml:216`; HEAD `:207–216` |
-| fastmcp-rust 0.14.0 pins `=0.6.2` on nightly-2026-08-25 | `fastmcp_rust/Cargo.toml:18,43–44` |
-| FrankenSim (`f2cc89fb85`; HEAD `819d36bd96`) is path-only on nightly-2026-07-06; its lock has one asupersync (path, 0.6.2), but relative paths to asupersync and frankensqlite leave its build unpinned | `rust-toolchain.toml:15`; `Cargo.lock:117–118`; `Cargo.toml:201`; C001 |
-| asupersync 0.7.0 has 39 direct dependencies on unix (31 non-optional, 7 non-wasm, 1 unix; 3 franken-*); a lock walk reaches ≤ 150 third-party packages on unix (175 all targets) | `v0.7.0:Cargo.toml:537–539`; C091 |
-| fsci-opt, -stats, -spatial, -interpolate take no asupersync (0.7.0 enters via fsci-conformance); fsci needs `portable_simd` | `fsci-conformance/Cargo.toml:43`; `fsci-linalg/src/lib.rs:1`; X-B1-7 |
-| FA links asupersync 0.5.0 (git `78b64636`) | `franken_accounting/Cargo.lock:122–123` |
+| asupersync v0.7.0 (`d6364ac476b`); historical read `9c64d5d89` is 197 commits past this tag (DERIVATION, `git_receipts.py`) | `Cargo.toml:24`; E101 |
+| Pinned lockfiles: asupersync v0.7.0 and fsci v0.5.1 resolve 0.7.0; fsqlite v0.5.1, fnx v0.4.1, MCP v0.14.0 and FrankenSim `f2cc89fb85` resolve 0.6.2; FA `b91345bc` resolves git 0.5.0 | pin-specific `Cargo.lock`; §30.6 |
+| fsqlite v0.5.1 requests ^0.6.2; a 0.7.0 patch cannot satisfy it. `2fd94f0f7` and `9433883bb` request 0.7.0; public Cx-bearing APIs still need review | `Cargo.toml` at each ref; C004 |
+| MCP v0.14.0 requests =0.6.2 on nightly-2026-08-25 | manifest and toolchain file |
+| FrankenSim `f2cc89fb85` uses nightly-2026-07-06 with relative asupersync/frankensqlite paths; worker remains candidate until exact export triple qualifies | `Cargo.toml:195–205`, `Cargo.lock`, `rust-toolchain.toml` |
+| fsci v0.5.1 declares a runtime edge in fsci-conformance and portable_simd in fsci-linalg. Feature-resolved effects in forestry are admission checks. | `crates/fsci-conformance/Cargo.toml:43`; `crates/fsci-linalg/src/lib.rs:1` |
+| FA `b91345bc` pins asupersync at git `78b64636` (0.5.0) | `Cargo.lock:122–123` |
 
@@ -131,4 +129,4 @@
 |---|---|---|---|---|---|---|
-| FF-AS-00 | asupersync | Consume | main | `=0.7.0`, defaults off, `slim-runtime-profile` (`Cargo.toml:196–199`: no http or child processes, for every consumer) | `fforest-runtime` | M0 WP-00 |
-| FF-SCI-00 | frankenscipy | Consume | main, ingest | `=0.5.1` per crate imported; effects recorded (P-7) | named modules | first use |
+| FF-AS-00 | asupersync | Consume | main | `=0.7.0`, defaults off, `slim-runtime-profile`; prove forbidden features absent after unification | `fforest-runtime` | M0 WP-00 |
+| FF-SCI-00 | frankenscipy | Consume | main, ingest | exact crate-specific package versions from the cited v0.5.1 release, subject to P-7 | named modules | first use |
 | FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`; fnx-runtime's `asupersync-integration` off (asupersync `<0.7`, `fnx-runtime/Cargo.toml:19`) | `fforest-market::woodflow` | M2 |
@@ -140,9 +138,7 @@
 | FF-ORA-* | GDAL/PROJ/PDAL [U], FVS by tag (`2027.1.1`, C009), HiGHS, sqlite3 [U], `curl`, `bsdtar`, `pdftotext` | Oracle | none | version + binary digest | fixtures; ingest runners | per fixture |
-| FF-PAT-* | mining lock, lifts, `deny.toml`, regions; robotics airlock | Pattern | none | commit read | CONTRACT.md | — |
-
-Third-party allowlist per closure, each with a licence row and a `deny.toml` check. **main:** FF-AS-00's packages,
-listed from its `Cargo.lock` at admission, importable by no forestry crate; serde and serde_json for envelope and
-registries only (§29; E040); one signature crate for `HumanRoot` (P4 OPEN-AUTH-1; ed25519-dalek 2.2.0 is in via
-nkeys, P-7). **ingest:** fsqlite's closure; `tiff` only if P3A's OPEN-GEO-TIFF admits it. Other M0 needs have
-std-only homes (DESIGN), each reachable from ingest, which never links `fforest-ledger`:
+| FF-PAT-* | mining lock, lifts, deny and region model | Pattern | none | named git revision | CONTRACT.md | — |
+
+Third-party allowlists and licence rows are closure-specific. Main permits FF-AS-00 dependencies from its
+admission lock and explicit §30.6 suite rows; serde/serde_json support envelopes and registries. HumanRoot's
+signature suite is P4 OPEN-AUTH-1, tiff admission is P3A OPEN-GEO-TIFF. These tools serve ingest without ledger:
 
@@ -165,4 +161,3 @@
   No build reads a sibling's working tree.
-- **P-2.** One asupersync package id per closure (`xtask check-runtime-ids` on `cargo metadata` per workspace);
-  `deny.toml` sets `multiple-versions = "deny"`, skips justified pair by pair (as mining's).
+- **P-2.** Main has one asupersync id; ingest, worker and MCP have at most one. Scan every target's unified features and resolved graph. `deny.toml` denies duplicates unless an exact justified pair is recorded.
 - **P-3.** `asupersync =0.7.0`, defaults off, every feature named; nightly-only `nightly-outcome-try` (a default,
@@ -174,18 +169,16 @@
   suite leaves nightly, main changes one line.
-- **P-6.** A quarterly, append-only drift record (GATE-SUB-02) runs `xtask substrate-probe` (a port of B1's
-  `b1_substrate_probe.py`, lineage only). It reads siblings by `git show`/`git rev-parse` only, never a working tree
-  or cargo, and per stack-lock row compares the pin with the newest tag and HEAD: `Cargo.lock` asupersync versions,
-  `rust-toolchain.toml`, `LICENSE` sha256; for FF-SIM-00 also whether each lift and worker carrier reaches fs-qty,
-  fs-exec or asupersync, and every `lifts.toml` and CardPin blob id (§32.5). Each difference is a `SiblingMove`.
-  Re-pin when a new tag fixes what an open ask or advisory needs, or the pin is unreachable; else no-op; either with
-  a reason. An unqualified sibling anchor here resolves at that repository's stack-lock pin (FF-PAT: the commit
-  read); any other revision is named, and the probe re-resolves every anchor.
-- **P-7. Admission records transitive effects:** (a) forced features (fsci's `serde_json` `preserve_order` and
-  `float_roundtrip`, `frankenscipy@v0.5.1:Cargo.toml:59`); (b) thread pools (rayon in fsci-sparse, fnx-algorithms);
-  (c) each duplicate version with a `deny.toml` skip. asupersync 0.7.0 alone brings mining's nine skipped pairs,
-  eight via nkeys 0.4 → ed25519-dalek 2 (sha2 0.10.9 beside 0.11.1, digest, …) plus syn 2/3.
-- **P-8.** Canonical JSON comes from `fforest-core::canonical` (keys sorted
-  bytewise, one shortest-round-trip float form), never `serde_json::Map` order, which `preserve_order` changes.
-- **P-9.** Each fsci or fnx entry point a kernel calls has a `kernels.toml` row (P2 OPEN-DET-1) naming its rayon
-  use [U]; unless its replay digest is equal at 1 and 4 threads, the row carries a weaker class (P2 220).
+- **P-6.** Quarterly `xtask substrate-probe` reads git objects and refs. Select the highest release tag for
+  the row's declared series; compare pin, tag and captured tip: lock ids, toolchain, licence digest, lifts,
+  CardPin blobs and worker manifest edges. A missing pin, moved tag, new release, changed edge or blob is a
+  typed SiblingMove. Record resolved refs and sorted changes with a probe digest in an append-only UTC quarter
+  record; duplicate identity returns that record. Re-pin a required fix or unreachable pin after admission;
+  otherwise record NoOp with reason. Prior records reference immutable objects.
+- **P-7.** Record resolved features (fsci serde_json preserve_order/float_roundtrip), rayon paths and duplicate
+  pairs with graph witnesses. Mining's deny entries are lineage. Each skip identifies both package ids, the
+  forcing paths and its retirement condition; missing or surplus skips return 518.
+- **P-8.** Canonical JSON sorts keys by UTF-8 bytes, preserves arrays, normalizes −0, rejects duplicate keys and
+  nonfinite values, uses shortest round-trip finite floats and compact UTF-8 JSON. Strings escape quote,
+  backslash and controls only (JSON lower-case hex for remaining control escapes).
+- **P-9.** Each admitted fsci/fnx kernel names its rayon use and determinism class (P2 OPEN-DET-1; 220).
+  Compare replay digests at 1 and 4 threads; use the measured weaker class or hold the entry.
 
@@ -193,19 +186,14 @@
 
-- **FACT.** Nine siblings carry "MIT License (with OpenAI/Anthropic Rider)" in byte-identical 73-line `LICENSE`
-  files (sha256 `32a82e0a5754…`): the seven consumed (§30.6), frankentui and franken_mining (2026-11-28; C094).
-  asupersync and its franken_{kernel,evidence,decision} declare `LicenseRef-MIT-OpenAI-Anthropic-Rider`
-  (`Cargo.toml:26`, `:5`), but those three published 0.7.0 crates and fsci-opt 0.5.1 ship no `LICENSE`.
-- **FACT.** The rider (`asupersync/LICENSE:12–62`) defines "Restricted Parties" (`:18–22`) and "use", including an
-  "evaluation harness, or pipeline for machine learning or other automated systems" (`:34–39`); any distribution
-  must include it unmodified (`:41–44`); `:46–62` set termination and remedies. frankenscipy declares
-  `license = "MIT"` (`Cargo.toml:29`) over it (UA-FSCI-3); frankensqlite says "NOT permissive MIT"
-  (`Cargo.toml:36–41`); mining admits rider crates by name only (`franken_mining:deny.toml:20`).
+- **FACT.** The nine audited repository licence blobs at the §30.6 pins and Pattern revisions carry the same
+  73-line rider (SHA-256 `32a82e0a5754…`, DERIVATION, `git_receipts.py`). Its restricted-party/use language
+  includes automated evaluation and its distribution clause requires unmodified text. fsci v0.5.1 declares
+  MIT over that repo text; fsqlite v0.5.1 declares `license-file`; mining records named exceptions.
+  Record each published package payload separately at admission (source blobs cannot prove archive contents).
 - **Owner decision (OPEN-SUB-RIDER), due M0, not gating M0 exit** (`fforest doctor` reports it; R-08). Default: ship
   with the rider unmodified, to allowlisted targets only (none yet); the owner states how it applies to the
-  agent-operated gym (CLI or MCP agents, gym runs, published results). The plan gives no legal analysis.
-- **G-RIDER (DESIGN).** `xtask check-licences` reads `LICENSE` text, not SPDX, with a licence row per rider crate; a
-  crate published without one is checked against its repository's `LICENSE` at the tag. FrankenForestry's `LICENSE`
-  and every release artifact contain `LICENSE:12–62` byte-equal. Targets come from
-  `registries/distribution_targets.toml` (FMT-DISTTGT-1), owner-signed, empty by default. A release omitting or
-  altering the rider, or naming an unlisted target, is refused: P5B's 269 RiderConditionUnmet (exit 7).
+  contextual usage and prospective exports.
+- **G-RIDER.** Check the pinned repository licence and package evidence in each rider row. A missing archive
+  licence needs the matching tagged text and owner disposition before distribution. Release bytes retain
+  the unmodified rider and target authority comes from signed FMT-DISTTGT-1, empty by default. Refuse altered
+  rider or unlisted target with 269. Internal M0 checks never serve as release qualification.
 
@@ -254,12 +242,14 @@
 pub enum Pin { CratesIo { exact: String }, GitRev { rev: String, tag: Option<String>, fallback: String },
-    Export { revs: Vec<(String, String)> } /* worker-fsim */,
+    Export { revs: Vec<(String, String)> },
     Binary { rev: String, digest: Digest32, exit_table: Digest32 }, Tool { ver: String, sum: Digest32 } }
-pub struct FoundationRow { pub id: String, pub repo: String, pub posture: Posture, pub closure: ClosureId,
+pub struct FoundationRow { pub id: String, pub repo: String, pub posture: Posture, pub closure: Option<ClosureId>,
     pub pin: Pin, pub features: Vec<String>, pub confined_to: Vec<String>, pub licence_text_header: String,
-    pub licence_ruling: OpenId, pub admitted: Option<(LockLine, GateRecordId)>, pub exit_condition: String }
+    pub licence_ruling: Option<String>, pub admitted: Option<Admission>, pub exit_condition: String }
+pub struct Admission { pub artifact: String, pub gate: GateRecordId } // Consume lock line; other postures: bound proof
+// FMT-STACK-1 [[foundation]], one (id, posture, closure) row; repeated ids share their pin group.
 pub struct DriftRecord { pub quarter: u16, pub at: String, pub probe: Digest32 /* BLAKE3 of probe JSON */,
     pub moves: Vec<SiblingMove>, pub decision: DriftDecision }
-pub struct SiblingMove { pub row: String, pub from_rev: String, pub to_rev: String, pub kind: MoveKind,
     pub anchor: String }
-pub enum MoveKind { NewTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlob, CardBlob, PinUnreachable }
+pub enum MoveKind { NewTag, RetargetedTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlob, CardBlob,
+    WorkerEdgeChanged, PinUnreachable }
 pub enum DriftDecision { NoOp { reason: String }, RePin { rows: Vec<String>, reason: String } }
@@ -276,3 +266,3 @@
 |---|---|---|---|---|
-| FFOREST-REF-515 | SecondRuntimeId | main, ingest or mcp resolves more than one asupersync package id | 8 | amend the stack-lock row, or move the crate to another closure |
+| FFOREST-REF-515 | SecondRuntimeId | any forestry closure resolves more than one asupersync package id, or main lacks its required exact id | 8 | review stack-lock and isolate incompatible dependencies |
 | FFOREST-REF-516 | CxOutsideRuntime | an INV-CX-1 ban outside its exempt module (asupersync path, clock, spawn, RNG; fs, net or env in S0/K) | 8 | take `KernelCtl`; submit a `ReplicatePlan`; spawn from an FF-ORA runner; take bytes, not paths |
@@ -307,3 +297,3 @@
 |---|---|---|---|
-| GATE-SUB-01 | per-workspace `cargo metadata`; `xtask check-runtime-ids`, `-caps`, `-features`, `-licences`, `-crossings` | main: 1 asupersync id, `=0.7.0`, lock line present; ingest, mcp ≤ 1; 0 `#![feature]`; 0 INV-CX-1 hits; a licence row per rider crate; only INV-SUB-1 crossings; skips = recorded pairs; P-7 probes; a LabRuntime protocol test | M0 (WP-00), every PR |
+| GATE-SUB-01 | per-workspace resolved graph, targets and capability fixtures | main exactly =0.7.0 runtime id; others ≤1 each; zero unexpected capability/feature hits; exact P-7 skip witnesses; listed crossings; every rider row; LabRuntime protocol case | M0 onward, every PR |
 | GATE-SUB-02 | quarterly drift record | quarter k (months [3(k−1), 3k) after M0 start) has a record dated in it; its `probe` digest re-derives at the same revisions; each `SiblingMove` has a decision and reason; a `RePin` cites GATE-SUB-01, -LIFT-01, -CARD-01a records at the new pin | quarterly from M0 |
@@ -340,5 +330,4 @@
 
-This section owns which crates and modules exist at each milestone, their layer, contract and lifts. It guards the
-model project's costliest early mistake: breadth before one trusted loop (mining planned 59 crates and a 1.18M-LOC
-envelope, then built 42 with phase-A crates missing and M0 open; E037, E057, E058).
+This section owns crate/module unlocks, layers, contracts and lifts. Mining's committed plan (:6426/:6506 at
+`4cf651d639`) is lineage for why breadth and on-disk crate count cannot demonstrate closure.
 
@@ -509,3 +498,3 @@
 
-It does not claim the atlas is the final crate set (unlock rows are not commitments), or that LOC predicts effort.
+The atlas is an unlock list. OPEN-SCOPE-1 consumes the spare slot only through a signed scope amendment.
 
@@ -527,3 +516,3 @@
 | The Hailwood–Horrobin EMC (Eq. 4-5) landed as pack `wood-emc-hailwood-horrobin-fpl-gtr282` (13 coefficients; 271.95–405.35 K, RH 0.05–0.95; `d7cae69f9c`, 2026-10-23), read by `equilibrium_moisture_content` | `wood_moisture.rs:6–8,57–110` |
-| Loblolly has MOE (`:40`), shrinkage 12.3% (`:16`), FSP 30% (`:22`), no green MOE or Mp; coast Douglas-fir and western hemlock lack both; the law refuses all three | `pine-loblolly-fpl-gtr282/properties.tsv` |
+| Loblolly, coast Douglas-fir and western hemlock lack green MOE and M_p at this pin; loblolly's 12% MOE, shrinkage and FSP remain available | `data/matdb/seed-v1/*/properties.tsv`; Eq. 5-3 completeness by §32.10 |
 | No shortleaf pine, red alder or Pacific silver fir pack; no soil, fuel, allometry, biomass, bark or char-rate bundle | `ls data/matdb/seed-v1`; E162, E164 |
@@ -1298,3 +1287,3 @@
 | UA-FSIM-13 | frankensim | Sobol direction numbers beyond 10 dims | `qmc.rs:22,31` | ≤ 10 QMC dims, rest keyed Philox | M2 |
-| UA-FSCI-1 | frankenscipy | tagged sparse LP/MILP (CSC/CSR), warm-started B&B, MILP dual bounds | dense rows (`linprog.rs:208–216`), m×m basis (`:769–781`); `mip_dual_bound` 0 at v0.5.1, 8 at HEAD; 1,000 × 120,000 × 8 B = 0.96 GB (B4:267–270) | small exact instances; HiGHS test Oracle; B4-SOLVE M9–M12 (ADJ X3) | M2–M3 |
+| UA-FSCI-1 | frankenscipy | tagged sparse LP/MILP, warm-started B&B, MILP dual bounds | v0.5.1 dense inputs/basis (`crates/fsci-opt/src/linprog.rs:208–216,769–781`); §16 owns scale and solver gate | exact small instances; HiGHS test Oracle; §16 B4-SOLVE | M2–M3 |
 | UA-FSCI-2 | frankenscipy | raise or tile `MAX_RBF_POINTS = 4096` | `fsci-interpolate/src/lib.rs:6227` (v0.5.1) | tiled local interpolation; refuse above cap | none |
@@ -1312,3 +1301,3 @@
 
-Not raised: R5's censored-likelihood ask, met at the pin (`frankenscipy@v0.5.1:crates/fsci-stats/src/censored.rs`).
+The tagged fsci-stats `censored.rs` exists at v0.5.1. §14 still needs the required estimator, supported censoring cases and conformance results before relying on it.
 
```

### 8. Correct and extend the US public catalog

The base catalog covers the major public forest layers but mixes products, licences and time semantics. Census HOUST and state auction records have primary endpoints. NAIP is reusable with requested credit, whereas NCED applies its own terms. Add independent stumpage observations and specialty crop statistics without enlarging MVC-0. The public catalog lists useful sources rather than claiming that every state has a comparable free series.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -1318,9 +1318,6 @@
 
-This catalog consolidates the US and Canadian free public forest-data universe (R6, MOR_CASE E249–E294, P02, X4, ADJ
-X4). Status tags follow R6 updated by primary re-fetches through 2026-11-28: **V** verified from an official page, API,
-or dated release; **P** partly verified (endpoint live, minor version/licence/current year unconfirmed); **U**
-unverified ([U], must be checked before reliance); **B** banned (`T4Banned`, listed solely to prevent accidental
-ingest). Role tags: **SEED** world initialization, **CAL** parameter calibration, **VAL** held-out validation, **DRV**
-exogenous driver, **CON** regulatory/physical constraint. `Obs?` distinguishes observations (Yes) from modelled priors
-(No, G-DATA-OBS).
+This is the admitted and candidate US/Canada catalog (E249–E294). **V** = publisher/series verified; **P** =
+endpoint or release confirmed, with terms, coverage or dialect pending; **U** = candidate; **B** = T4 refused.
+SEED/CAL/VAL/DRV/CON = seeding/calibration/validation/driver/constraint. Obs? describes the named field.
+A catalog listing alone grants no gate admission.
 
@@ -1340,6 +1337,6 @@
 |---|---|---|---|---|---|---|
-| **FIADB** (USFS FIA) | All US; `~1 plot / 6,000 ac`; tree/plot/cond/DWM; East/South 5–7 yr (GA eff. `k ≈ 5`, C053), West ~10 yr; CSV & SQLite | Public domain (T1) | **P** (9.x unconfirmed; lags V C052) | Yes | SEED, CAL, VAL (MVC-0/1) | Perturbed `0.5–1 mi`, `~20%` private swapped (7 U.S.C. § 2276, E253, E293); never sum across `EVALID` (E254); retroactive `MODIFIED_DATE` (C055–C056); 2026 restructuring (E269). |
+| **FIADB** (USFS FIA) | National design-based plot/tree/condition inventory; state CSV/SQLite bundles vary by edition | Federal public tabulations T1, protected microdata excluded | **V/P** | Yes | SEED/CAL/VAL (MVC-0/1) | Nominal sampling density ≈1 plot/6,000 ac; check panel/coverage by state. Pin archive and evaluation group (EVALID); do not mix NSVB editions (113) or link public coordinates to external locations (252). |
 | **EVALIDator / FIADB-API / DATIM** (USFS FIA) | State/county design-based totals + SEs; REST JSON (`v2.1.7`, 2026-07-30, P02:29) | Public domain (T1) | **P** | Yes | VAL, CAL (MVC-0/1) | Rate-limit calls; store `EVALID` with every result; moving windows dilute state GRM annual signal (C054). |
 | **rFIA / FIESTA** (Stanke et al. / USFS) | R packages for offline design-based FIADB estimators | GPL (T3) | **U** | N/A | Offline VAL oracle (MVC-0) | Copyleft (T3 subprocess only); `rFIA` maintenance intermittent (R6:53). |
-| **TPO / NRUM** (USFS FIA) | County-of-origin mill roundwood receipts & residues (e.g., AL 2024) | Public domain (T1) | **V** | Yes | CAL, VAL (MVC-0/1) | Individual mills confidential (E261, E278); cycles differ by state; residue-only mills excluded. |
+| **TPO / NRUM** (USFS FIA) | Roundwood production by origin; mill receipts by destination; residues and interstate flows | T1 published federal aggregates; confidential responses excluded | **V** | Yes | CAL, VAL (MVC-0/1) | Bind reference year, origin/destination, product and unit. Receipts are historical throughput, not installed capacity. |
 | **NWOS** (USFS FIA) | Private owner holding sizes, objectives, harvest intentions (`2013, 2018, 2023`) | Public domain (T1) | **V** | Yes | SEED (MVC-1) | Stated intentions; microdata restricted (E278); survey weights mandatory (R6:55). |
@@ -1356,3 +1353,3 @@
 | **NIDRM** (USFS FHP) | CONUS 2024–2038 `>25%` BA-loss risk (2012 GIS CC BY 4.0) | CC BY 4.0 (T2, 2012) | **V** (2024 raster P) | No | CAL prior (MVC-1) | Modelled prior, not observation; 2024 raw raster download unconfirmed (E279, R6:78). |
-| **LANDFIRE** (USGS / USFS) | US 30 m EVT/EVC/EVH, BpS, FBFM40, canopy fuels, annual dist (**LF 2025 CONUS Final 2026-10-27**) | Public domain (T1) | **V** (E287) | No | SEED, CAL, CON (MVC-0/1) | Overrides R6 LF 2024 (E287); historical dist retired 2026-01-28; ~9 mo dist lag (C060); fuels are calibrated priors. |
+| **LANDFIRE** (USGS / USFS) | 30 m EVT/EVC/EVH, BpS, FBFM40, canopy fuels and mapped disturbance, LF 2025 product family | T1 for publisher federal rasters; reference plots have separate access | **V/P** | Mixed | SEED/CAL/CON (MVC-0/1) | Pin product, domain and release. Modelled fuel/vegetation stays a prior; mapped disturbance is edition- and support-specific. |
 | **Wildfire Risk to Communities (FSim)** (USFS) | US burn probability & conditional flame length (270 m FSim upsampled 30 m, 2020 fuels) | **CC BY 4.0** (T2, E279) | **V** | No | CAL, VAL (MVC-1) | Annual mean only (no extreme-year portfolio tail, `B6`); hazard update slated early 2027 (E266). |
@@ -1368,3 +1365,3 @@
 |---|---|---|---|---|---|---|
-| **3DEP Lidar & DEMs** (USGS) | US baseline complete 2026-09-30 (`>= QL2`, `2+ pts/m²`, 1 m/10 m/30 m DEMs, 2008–2026); AWS/PC COPC | Public domain (T1, E288) | **V** (E288) | Yes | SEED, CON: `1` & `1/3` arc-sec DEM in MVC-0; point clouds, 1 m DEM & CHM in MVC-1 | `<= 15 yr` vintage spread, mixed leaf-on/off (E260); lidar/CHM deferred to MVC-1 (ADJ X4 #7); never join to fuzzed FIA `PLT_CN`. |
+| **3DEP Lidar & DEMs** (USGS) | Point clouds and source DEMs; 1 m project DEM and 1/3- or 1-arcsecond seamless elevation | US public domain (T1) | **V** | Mixed | SEED, CON | Pin acquisition vintage, QL and local coverage. MVC-0 coarse DEM; MVC-1 admitted points/1 m and derived CHM. Alaska IfSAR is a distinct product. |
 | **Census TIGER/Line Roads** (US Census Bureau) | All US; annual vintages; `PRIMARYROADS`/`ROADS` per county | Public domain (T1) | **V** (URL 200) | Yes | SEED (MVC-0, §13/§17) | Private-land haul geometry (`MTFCC` class only, no weight limits or surface class); pair with state DOT inventories in MVC-1. |
@@ -1373,4 +1370,5 @@
 | **NHD / NHDPlus HR / 3DHP** (USGS) | Streams/catchments (`NHD` retired 2023-10-01; `NHDPlus HR` Rel. 2 static; `3DHP` rolling out) | Public domain (T1) | **V** | Yes | CON (MVC-0/1) | `3DHP` takes years for national completion (E272); state forest-practice stream types override NHD (R6:101). |
-| **PAD-US 4.1 & NCED** (USGS / partners) | Public fee lands, GAP codes, easements (`v4.1`, 2025-03) | Public domain (T1; NGO mix check) | **V** | Yes | SEED, CON (MVC-0/1) | Easement coverage incomplete; mixes NGO partner data (E279, R6:102). |
-| **Landsat C2, HLS v2.0 & NAIP** (USGS / NASA / USDA FSA) | 30 m Landsat 8/9 (1972–pres), 30 m HLS ~1.6 d revisit (2013–pres), 30/60 cm NAIP (2025 done, 2026 partial) | Public domain (T1) | **V/P** | Yes | DRV, VAL (MVC-1) | Pull from DAAC/AWS/Planetary Computer, never GEE prod (E280); L7 SLC gap; NAIP uneven state years (`R6:103, 114–115`). |
+| **PAD-US 4.1** (USGS) | Fee, designation, easement and GAP status | Published USGS release T1 subject to layer metadata | **V** | Yes | SEED, CON | Edition changes reflect database updates as well as land changes; registry and title evidence govern real parcels. |
+| **NCED** (partners) | Easements, incomplete footprints | T3 pending source-specific use/redistribution terms | **P** | Yes | CON candidate | Keep separate from PAD-US; no raw public mirror. |
+| **Landsat C2, HLS v2.0 & NAIP** | Landsat archive since 1972 (8/9 era from 2013); 30 m HLS based on Landsat 8/9 and Sentinel-2; 30/60 cm NAIP by state, tile and year | T1 for Landsat/NAIP federal releases; credit USDA FPAC-BC GEO for NAIP; HLS source notices per release | **V/P** | Yes | DRV, VAL (MVC-1) | Dates, source cloud masks and footprints pinned; NAIP is optical imagery and cannot identify FIA plots (252). |
 | **GEDI L2A/L4A/L4B & ICESat-2 ATL08** (NASA) | GEDI `51.6°N–51.6°S` (`L2A V003` active after `2023-03..2024-04` gap; `L4B v2.1` 1 km); ATL08 global | Public domain (T1) | **V/P** | Yes | CAL, VAL (MVC-1) | GEDI misses northern BC (`> 51.6°N` → `NotObservable`, E271); use ATL08 north of `51.6°N` (R6:109–110). |
@@ -1382,5 +1380,5 @@
 | **EIA Gasoline & Diesel Fuel Update** (EIA) | Weekly retail on-highway diesel by PADD (`PADD 3` Gulf Coast) | Public domain (T1) | **V** (URL 200) | Yes | DRV (MVC-0, §17) | Weekly and revised; resolves under `FirstPublicationHashed`. |
-| **SSURGO / gSSURGO / gNATSGO** (NRCS) | US `1:12k–1:24k` & 10 m raster; `forprod` SI & forestry operability; Oct 1 annual refresh (2025 V, 2026 U) | Public domain (T1) | **V** (2025) | Mixed | SEED, CAL, CON (MVC-0) | Component-level 1960–1990 values; varying base ages (`25`/50 yr); missing `forprod` → `NotObservable` (E257). |
+| **SSURGO / gSSURGO / gNATSGO** (NRCS) | Survey polygons and tabular components; raster derivatives at product-specific grid sizes | T1 federal release, retain NRCS citation | **V/P** | Mixed | SEED, CAL, CON (MVC-0) | Join map unit → component → forprod, retain component weights and SI species/basis; missing is NotObservable (254). gNATSGO mixes surveys with fill sources, so preserve source resolution. |
 | **EPA ECHO/FRS, TRI/NEI & GHGRP AA** | NAICS `321/322` facility register, permits, pulp biogenic CO₂ (`RY2025` due 2026-10-30) | Public domain (T1) | **V** (`GHGRP`), **U** (`ECHO`) | Yes | SEED, CON (MVC-0) | Closed mills linger in FRS (E262); GHGRP Subpart AA removal proposed Sept 2025 → mirror M0 Week 1 (E275). |
-| **USFWS ECOS/NWI, USACE 404/RIBITS, OSHA/FMCSA & State BMPs** | T&E habitat (RCW, NSO, murrelet, NLEB), wetlands, `404(f)` permits, logging safety/trucks, state BMP audits (GA `96.76%`, E. TX `88.2%`) | Public domain (T1; state PDFs T3 facts-only) | **U** (`BMPs` V) | Yes | CON, CAL (MVC-0/1) | Ranges `!=` occupancy; NWI vintages `1970s–2020s`; `404(f)` silviculture exemption conditional on BMPs (R6:201–206). |
+| **USFWS NWI / ECOS critical habitat, USACE RIBITS, state BMPs** | Wetland inventories, designated/proposed critical habitat, mitigation banks and practice compliance | Federal publisher works T1; verify partner and state items per layer | **V/P** | Mixed | CON (MVC-0/1) | Use national overlays as screening; territorial permits and field delineations determine site conclusions. [NWI](https://www.fws.gov/program/national-wetlands-inventory/data-download) · [ECOS](https://ecos.fws.gov/ecp/report/table/critical-habitat.html). |
 
@@ -1394,10 +1392,12 @@
 | **TX Comptroller & LA Tax Commission Timber Values** | Annual per-acre timberland productivity/use tax values by region & soil/site class (two `source_id`s) | State public (T3 facts-only) | **U** (portals 200) | Yes | DRV (MVC-0, §20/§25) | Property-tax bases for carry cost, not market prices; millage is per taxing unit; pin statute edition. |
-| **MS State & UADA Extension Timber Reports** | Quarterly MS/AR summaries (Q2/Q3 2026) | **Licensed TMS (`T4Banned`)** | **B** (E281) | Yes | **Banned** (FFOREST-REF-251) | Republishes Timber Mart-South (E281); never ingest, fit, or ship. GA has no free official series (E263). |
-| **NC, OK, PA, OH, MI, WI, MN, ME State Reports** | Regional stumpage/processor reports (`PA` Q2 2026, `OH` Jan 2026, `MI/WI` 2026, `ME` `2024/2023`) | State PDFs/tables (T3 facts-only) | **V/P** | Yes | Non-South CAL/VAL (MVC-1) | Check NC/OK for TMS taint before ingest; thin samples (`PA` red oak `n = 4`, R6:162); Doyle/tax smoothing caveats. |
-| **WA DNR Trust Sales & FPARS; WA DOR** | Monthly Board trust bids (`99/100` FY26, `403,744 MBF`, C062), nightly FPARS permits, semiannual DOR tables (`WSR 26-14-025`) | Separate `source_id`s: T3 (sales PDFs, DOR); T2 only if FPARS states open licence | **V** (URL 404 X4:11) | Yes | **PNW fast CAL/VAL**, CON (MVC-0/1) | Verify working trust-sale URL (OPEN-DATA-6); DOR tables tax-smoothed; FPARS approval `!=` harvest (R6:140–142). |
+| **TMS-derived Extension issues** | MS State, UADA and LSU AgCenter issues carrying TMS data | T4 for the TMS content and mixed issues that cannot be separated at source | **B** | Yes | Excluded (251) | A freely accessible PDF or TMS public bulletin does not grant harvesting, fitting or redistribution rights. Use the independent LDAF agency series. |
+| **State price reports & auctions** | NC/OK/PA/OH/MI/WI/ME; MN DNR auction price review, NYSDEC stumpage survey and state sale awards; NH DRA assessed stumpage | T3 facts-only per publisher; classify each series and reject TMS-derived issues | **V/P** | Yes | Regional CAL/VAL candidates | Keep bid/award, survey and tax schedules separate; pin species/product and log rule. |
+| **WA DNR Trust Sales & FPARS; WA DOR** | Individual auction results/packets; FPARS permit records and semiannual tax schedules | Separate source ids, T3 facts-only until release terms establish T2 | **V/P** | Yes | CAL/VAL, CON (MVC-0/1) | Record lot outcome and bid-basis units; permits are approvals and DOR tables assess tax. |
 | **BLM O&C, ODF FERNS/BBER, CAL FIRE/CDTFA, ID IDL, MT DNRC** | Western OR auctions (`FY25` 241 MMBF, `Q1/Q3 2026`), OR harvest/mill census (`BBER`), CA THPs/yield tax, ID monthly endowment sales | Separate `source_id`s: `BLM` (T1); State PDFs/GIS (T3) | **V/P** (`MT` U) | Yes | PNW/West CAL/VAL/CON (MVC-1) | FERNS/CalTREES approvals `!=` harvests; NTMP metadata advises against redistribution (R6:136–146). |
 | **Statewide Parcels & Severance Taxes** | Free statewide layers (TX StratMap, NC, FL, MT, WA) + current-use & severance tax rolls | One `source_id` per state; default T3 + `ParcelPiiStripped` | **P/V** | Yes | SEED, DRV (MVC-0/1) | Strip owner names/addresses pre-staging (FFOREST-REF-265, E282); no free national layer (Regrid T4). |
-| **Census Starts (FRED `HOUST` [U]), CBP & AIES; BLS PPI/QCEW/OEWS; EIA-63C/860/923; FRED** | Housing starts (`HOUST` [U]), county NAICS 1133/321/322, 2024 AIES (2026-09-03), `WPU0811` (270.307 Feb 2026), pellet prices (74 plants Jul 2026) | Public domain (T1; verify FRED series terms) | **V/U** | Yes | SEED, CAL, DRV (MVC-0/1) | CBP cells suppressed (`Redacted`); AIES `!=` ASM; BLS dropped ~350 PPIs Jul 2025 (`WPU0811` continues, `FirstPublicationHashed`, §33.9); EIA-63C `>= 10k t/yr` only (E275, R6:170–177). |
+| **Census NRC/HOUST, CBP, AIES** | Census/HUD monthly total private starts (HOUST = SAAR in thousand units); county establishment counts; annual business stats | Federal T1; cite publisher, HOUST also requests citation | **V/P** | Yes | SEED/DRV | Pin first Census release; FRED cross-check only. CBP employment flags and unpublished small-cell counts are different fields; absent counts cannot bound a county. |
+| **BLS PPI/QCEW/OEWS and EIA-63C/860/923** | `WPU0811` lumber PPI; employment and wages; pellet, plant and generation series | T1 US federal tables; credit publisher | **V/P** | Yes | CAL, DRV (MVC-0/1) | PPI is an index, not transaction price; use BLS vintage. EIA-63C frame is limited by survey scope, not a census of every wood mill. |
+| **USDA NASS Quick Stats / Census of Agriculture** | Christmas trees and qualifying nursery production; published state/county data | T1 federal tabulations, retain source credit | **V** | Yes | DRV candidate | Keep disclosure flags; specialty farm products do not proxy forest inventory, sawlog stumpage or TPO. |
 | **USITC DataWeb & Federal Register AD/CVD + Sec 232** | Monthly HS `4401–4412/47xx` trade; AR7 finals 2026-10-19 (`24.75%` all-others: CVD `14.11%` + AD `10.64%`, E290–E292); `10%` Sec 232 (`Proc. 10976/11000`) | Public domain (T1) | **V** (E290–E291) | Yes | DRV (MVC-1) | DataWeb API needs Login.gov; 2026-11-18 CVD amendment & Sec 232 HTS stack in OPEN-DATA-3; cabinet tariff `50%` 2027-01-01 (E268). |
-| **SEC EDGAR & SEDAR+** | `10-K/10-Q/40-F` XBRL (`WY, RYN` post-2026-01-30 PCH merger, `LP, BCC, UFPI, IP, SW, PKG, MERC, WFG, CFP, IFP`) | Public (T3 facts-only; `<= 10 req/s`) | **V** (E265, E274) | Yes | VAL (`REIT-MACRO-CHECK`, MVC-1) | Declare User-Agent; M&A segment restatements; anonymized analog labels only (E284). |
+| **SEC EDGAR & SEDAR+** | Issuer filing facts: WY, RYN and historical PCH; downstream processors tracked separately | T3 facts-only; SEC declared User-Agent and ≤10 req/s aggregate | **V/P** | Yes | VAL (MVC-1) | Bind filing/accession and reporting entity/period; distinguish pre-merger Rayonier and PCH from successor RYN (CIKs in E.7); pin amendments. SEDAR+ terms and rate policy separate. |
 | **CARB, WA Ecology, CAR, ACR, Verra, FSC & SFI** | Compliance offset issuances (Q1–Q3 2026); **WA Ecology Ch. 173-446 WAC** (adopted 2026-06-16, eff. 2026-07-17, C098); **CAR v5.1 (2023-07-20)** (C098); Verra registry (2026-07-27) | CARB/WA WAC (T1/T3 state); CAR/ACR/Verra/FSC/SFI (T3 facts-only) | **V/P/U** | Yes | CAL, CON (M3 carbon) | CAR v5.1 PDF copyrighted (SHA-256 `a852c03d…`, C098); FSC/SFI/Verra restrict bulk commercial reuse & trademarks (E282); never mirror raw PDFs publicly. |
@@ -1435,7 +1435,20 @@
 
-Every URL below is copied verbatim from R6 §6, MOR_CASE (E249–E293), or primary 2026-11-28 fetches (80/89 baseline
-URLs returned 200; the 9 marked *"not re-fetched 2026-11-28 (bot-blocked or timeout)"* failed automated check). Never
-fetch production inputs from unverified third-party mirrors or Google Earth Engine (ADR-DATA-01). Pending [U] URLs
-to add at mirror time: FRED `HOUST`, state WARN portals (`mill_events.toml`), SEC EDGAR User-Agent policy text, and
-BC Major Primary Timber Processing Facilities (OPEN-DATA-4).
+Publisher landing and download endpoints follow. At admission record the exact downloadable resource, release,
+terms, SHA-256 and dialect under its own source id; landing page availability is a discovery check.
+- **US release metadata:** [FIA DataMart](https://research.fs.usda.gov/products/dataandtools/fia-datamart) ·
+  [LF 2025](https://www.landfire.gov/data/lf2025) · [NAIP](https://catalog.data.gov/dataset/national-agriculture-imagery-program-naip-imagery) ·
+  [3DEP products](https://www.usgs.gov/3d-elevation-program/about-3dep-products-services) ·
+  [PAD-US history](https://www.usgs.gov/programs/gap-analysis-project/pad-us-data-history) ·
+  [NCED terms/download](https://conservationeasement.us/downloads/) ·
+  [SSURGO](https://www.nrcs.usda.gov/resources/data-and-reports/soil-survey-geographic-database-ssurgo).
+- **US markets:** [Census NRC](https://www.census.gov/construction/nrc/) · [HOUST](https://fred.stlouisfed.org/series/HOUST) ·
+  [BLS terms](https://www.bls.gov/opub/copyright-information.htm) · [WPU0811](https://data.bls.gov/timeseries/WPU0811) ·
+  [CBP methodology](https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html) ·
+  [NASS](https://www.nass.usda.gov/Quick_Stats/) · [WA outcomes](https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results) ·
+  [MN DNR](https://www.dnr.state.mn.us/forestry/timbersales/stumpage.html) · [NY DEC](https://dec.ny.gov/nature/forests-trees/forest-products-utilization/selling-forest-products) ·
+  [NH DRA](https://www.revenue.nh.gov/taxes-glance/timber-tax/average-stumpage-value-information) ·
+  [TMS data republication example](https://www.uaex.uada.edu/environment-nature/forestry/timber-price-report.aspx) ·
+  [SEC fair access](https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data);
+  WY 106535, historical RYN 52827, successor RYN 1806931
+  ([SEC successor filing](https://www.sec.gov/Archives/edgar/data/1806931/000005282726000106/ryn-20260930.htm)).
 
@@ -1479,3 +1492,3 @@
   2026-11-28: bot-blocked or timeout)* · Soil Data Access `https://sdmdataaccess.nrcs.usda.gov`
-- **US States, Markets, Trade, Carbon & Law:** East TX TTPT `https://tfsweb.tamu.edu/TimberPriceTrends/` · TFS Harvest
+- **US States, Markets, Trade, Carbon & Law:** East TX TTPT `https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/` · TFS Harvest
   Trends `https://tfsweb.tamu.edu/harvest-trends/` · TX Comptroller `https://comptroller.texas.gov/taxes/property-tax/`
@@ -1486,4 +1499,3 @@
   `https://bber.umt.edu/FIR/HarvestOR.aspx` · WA DNR FPARS GIS
-  `https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington` (note: WA
-  DNR trust-sale URL returned 404 on 2026-11-27, X4:11, [U] in OPEN-DATA-6) · WA DOR
+  `https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington` · WA DOR
   `https://dor.wa.gov/taxes-rates/other-taxes/forest-tax/stumpage-value-determination-tables` · CAL FIRE GIS
```

### 9. Distinguish Canadian inventory, auction, charges and open terms

An open aerial survey can support an observation at its footprint. A projected inventory and an appraisal schedule have different evidence. Separate BC, Ontario and Quebec inventory and pricing datasets, and give terms and product-specific defaults. Add public constraints for protected lands and soils that were materially absent on the Canadian side.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -1410,6 +1410,6 @@
 |---|---|---|---|---|---|---|
-| **Canada NFI** (CFS + provinces) | `2×2 km` photo grid + `1,100+` ground plots (`T0`, T1, T2 in progress; listing 2026-04-17) | OGL-Canada (T2; plot request) | **V** | Yes | CAL, VAL (MVC-1) | **Plot locations confidential** (R6:212); sparse in managed BC vs VRI. |
+| **Canada NFI** (CFS + provinces) | 2 × 2 km photo plots sampled on a national grid, ground plots and public reports | OGL-Canada (T2) for released records; transfer conditions on requested strata | **V** | Mixed | CAL, VAL (MVC-1) | Request coordinate-bearing data separately. Keep survey times and strata; reports are aggregates, and locations are protected. |
 | **SCANFI v2 & NTEMS** (CFS) | Canada 30 m: SCANFI `v2` (`~2020`, rel. 2026-01); NTEMS annual change 1985+, species 1984–2022, structure 2022 | OGL-Canada (T2) | **V/P** | No | SEED, CAL (MVC-1) | Modelled Landsat/photo-plot products (`is_observation = false`, R6:213–214). |
 | **CanLaD v1.1** (CFS Laurentian) | Canada 30 m fire/harvest/insect/wind 1985–2025 (readme 2026-05-08; pre-1985 to 1965) | OGL-Canada (T2) | **V** (E273) | No | SEED, CAL (MVC-1) | Partial harvest missed; v1.1 adds Sentinel-2 filter for noisy defoliation (R6:215). |
-| **NFD, StatCan 16-10-0017 & CanElevation** | Provincial harvest/silviculture (`Zenodo` 2026-04-17), monthly lumber (3.87M m³ May 2026), HRDEM/lidar | OGL-Canada / StatCan Open (T2) | **V/P** | Yes | SEED, DRV, VAL (MVC-1) | NFD ~14 mo lag; StatCan metric/unadjusted; CanElevation patchy/mixed vintages (R6:216–220). |
+| **NFD; StatCan 16-10-0017; NRCan CanElevation** | Administrative harvest/silviculture; monthly lumber production/shipments/stock; HRDEM and lidar | Record terms separately. StatCan Open Licence and OGL-Canada (T2) for their respective open releases; NFD dataset/host licence verified per edition | **V/P** | Mixed | SEED, DRV, VAL (MVC-1) | Different provincial reporting bases; StatCan metric, protect suppressed fields; pin CanElevation footprints and vertical datum. |
 | **CWFIS: NFDB & NBAC** (CFS) | Fire perimeters `1950s+`, NBAC 1972–2025 (2025 rel. 2026-05-13, 4–6 mo lag, C060) | OGL-Canada (T2) | **V/P** (C060) | Yes | CAL, DRV (MVC-1) | `NBAC` fits inside 24-mo monitor window (C060); CWFIS web pages intermittent (R6:219). |
@@ -1417,4 +1417,8 @@
 | **BC BEC Map & SIBEC** (BC Gov) | Biogeoclimatic zones/subzones/variants (`BEC`); site index by site series (`SIBEC`) | Separate `source_id`s: `BEC` OGL-BC (T2); `SIBEC` T3 (U) | **V/U** (BEC 200; SIBEC 404) | No | SEED, CAL (MVC-1, §14/FS-2) | Pin `BEC` version to `TIPSY`/`VDYP` expectation; `SIBEC` values are modelled estimates (OPEN-DATA-4). |
-| **BC HBS, BCTS, Appraisal Manuals 2026, TSR/AAC, Ground Plots, Primary Mills & LidarBC** | Scale billing (HBS P), BCTS per-licence bids (FY24-25 4.62 M m³, `≈ 190/yr`, C062), Interior & Coast 2026 manuals (`iam_2026_master_b.pdf`), plots, BC Major Primary Timber Processing Facilities [U], LAZ/DEM | OGL-BC (T2; LidarBC & BC primary mills T3 pending OPEN-DATA-4) | **V/P/U** | Yes | CAL, DRV, CON (MVC-0/1) | IAM `!=` Coast manual (X4 §3.10); BCTS upset censors no-bids & 30% single-bidder (C062); HBS public query unverified (E264); BC mill list URL [U] for MVC-1 `AnalogMillUniverse` (§33.8). |
-| **AB AVI & Dues; SK FRI/SFVI; MB Dues; ON eFRI/Charges; QC Carte/BMMB; NB/NS** | AB dues (`$8.26/m³` Jun 2026); ON SPL lidar (`25+ pts/m²`, 2025-06-03) & stumpage; QC 11.9 GB GeoPackage (2026-06-19); NS Registry of Buyers (2026) | OGL-AB/ON (T2); QC **CC BY 4.0** (T2); SK **SFVI `T4Banned` until licensed** | **V/P** | Mixed | Regional SEED/CAL/VAL (M3+) | SK older `SFVI` restricted (`T4Banned`, as F.2, R6:238); QC French schema (R6:242); NS Registry of Buyers is rare full buyer census (R6:245). |
+| **BC HBS / BCTS / IAM / Coast / TSR / Ground Plots / LidarBC** | Scaling and billing, sales and no-bid outcomes, fee appraisals, AAC decisions, plots, lidar | OGL-BC (T2) where the individual layer declares it; otherwise T3, LidarBC/partners pending | **V/P** | Mixed | CAL, DRV, CON | Separate aggregate auction counts, lot prices, upset and billed charges; each with currency, volume basis and release key. |
+| **BC primary timber processing facilities** | Provincial map layer and report | T3 pending layer-specific verified terms | **P** | Yes | MVC-1 frame candidate | Legacy facility list is prior evidence; event audit and matched throughput needed (§33.8). |
+| **Ontario FRI status/eFRI/Lidar, Crown Timber Charges** | Status/coverage, stand polygons and inventories, leaf-on lidar and posted charges | OGL-Ontario (T2) for listed open status, lidar and charges; pin each forest unit inventory's terms | **V/P** | Mixed | Regional SEED/CAL/CON | Status layer is coverage, not stand values. Charges by product/zone are administered schedules, not auction prices. |
+| **Quebec Carte écoforestière + inventory and BMMB** | Original inventories and annually updated layer; advertised and awarded public timber sales, Crown stumpage schedules | CC BY 4.0 inventory (T2); BMMB T3 facts-only until exact product terms | **V/P** | Mixed | Regional SEED/CAL/DRV | Preserve original vs updated stand vintages and French units; strike absent bids from price support only, retain them in outcome roster. |
+| **AB AVI/dues, SK FRI/SFVI, MB and NB charges, NS Inventory/Buyers** | Forest inventory, administered dues/royalties and buyer census | Per-source OGL where stated; SK older restricted SFVI T4; other unresolved tables T3 | **V/P** | Mixed | Regional CAL/VAL | Separate royalty basis, harvest unit, tenure and buyer-report period. |
+| **Canadian soils and protected lands** | AAFC Soil Landscapes of Canada v3.2; ECCC Canadian Protected and Conserved Areas Database | OGL-Canada (T2) on publisher releases, with attribution and third-party/Indigenous exclusions | **V** | Mixed | SEED, CON candidate (MVC-1+) | Soil scale limits site inference. CPCAD coverage and geometry cannot establish a legal harvest right. |
 
@@ -1536,3 +1540,11 @@
   · NS Inventory `https://novascotia.ca/natr/forestry/gis/forest-inventory.asp` · NS Buyers 2026
-  `https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf`
+  `https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf` ·
+  [NFI photo-plot licence](https://open.canada.ca/data/en/dataset/6433173f-bca8-44e6-be8e-3e8a19d3c299) ·
+  [NFI access](https://nfi.nfis.org/en/datarequest) · [Canada OGL](https://open.canada.ca/en/open-government-licence-canada/) ·
+  [BC mill map metadata](https://catalogue.data.gov.bc.ca/dataset/67daf53d-e3bb-45ee-9121-8aa1193b7492) ·
+  [Ontario inventory status](https://open.canada.ca/data/en/dataset/3860d06b-5ea0-4133-83a4-351965aa5842) ·
+  [Quebec original inventory](https://www.donneesquebec.ca/recherche/dataset/resultats-d-inventaire-et-carte-ecoforestiere) ·
+  [StatCan lumber](https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610001701) ·
+  [Canada soils](https://open.canada.ca/data/en/dataset/5ad5e20c-f2bb-497d-a2a2-440eec6e10cd) ·
+  [CPCAD](https://open.canada.ca/data/dataset/6c343726-1e92-451a-876a-76e17d398a1c).
 
```

### 10. Make mirror and confidentiality guards testable

The §1642(e) cross-reference is source-verifiable. It applies to covered inventory and analysis information rather than placing a single statutory claim over all unrestricted products. Keep the engineering rule against re-identification. T4 is absorbing in the public lane even if a tenant later acquires contractual rights. Hashing and staging alone do not prove complete Week 1 capture or clean derivation.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -1067,3 +1067,3 @@
 | `fforest data catalog` | M0 | `read` (agent) | `--region`, `--role`, `--tier`, `--proxy-for <paid>` | Filtered `registries/sources.toml` entries with vintage, `is_observation`, licence tier, paywall proxy mapping, and known gotchas. |
-| `fforest data mirror` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--verify-only` | Fetches pinned public endpoints (EDGAR `<= 10 req/s`, E265, User-Agent contact from owner-set `registries/mirror_identity.toml`, never an agent's or a default [U: SEC policy text to E.7]), writes CAS blobs, snapshots `terms_sha256`, emits `MirrorReceipt`. |
+| `fforest data mirror` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--manifest <toml>`, `--source <id>`, `--verify-only` | Verify exact publisher identity and allowlisted redirects, then record content/terms SHA-256. SEC's declared User-Agent and aggregate ≤10 requests/s (App. E.7); redact secrets from HTTP receipt fields. |
 | `fforest data verify` | M0 | `read` (agent) | `--corpus <id>`, `--perturb-check` | Verifies every `content_sha256` and `terms_sha256`; `--perturb-check` flips one byte of a scratch copy (expects P2 218) and hides one member (expects FFOREST-REF-267). |
@@ -1095,9 +1095,7 @@
 
-**M0 Week-1 Mandatory Local Mirror Set (ADR-DATA-04, §33.1, C055–C056):** Before any model fitting runs,
-`fforest-mirror` executes `fforest data mirror --manifest registries/m0_week1_mirror.toml` with `content_sha256` and
-`terms_sha256` (keeping copyrighted T3 PDFs outside public git) across six at-risk groups tabulated in MVC-0/1 and
-App. E: (1) FIADB (`TX,LA,AL,MS,GA,OR,WA`) + `POP_EVAL` CSVs; (2) EPA GHGRP Subpart AA (RY2015–RY2025); (3) USFS
-Treesearch cost/taper PDFs, USFS RDA ≥ 2 loblolly trials, TreeMap 2023 (`RDS-2026-0038`, E285); (4) USFS TPO reports &
-pre-2025 IDS geodatabases + survey extents; (5) LANDFIRE LF 2025 CONUS Final (2026-10-27, E287) & LCMS v2025-11;
-(6) East TX TTPT, LA LDAF, WA DNR, BCTS, and BC 2026 IAM (`iam_2026_master_b.pdf`).
+**Week-1 mirror (ADR-DATA-04).** The mirror role runs `data mirror --manifest registries/m0_week1_mirror.toml`
+for FIADB/POP_EVAL (TX, LA, AL, MS, GA, OR, WA), GHGRP AA, Treesearch and ≥2 loblolly RDA trials, TreeMap,
+TPO and IDS with extents, LANDFIRE/LCMS plus wedge SSURGO, TTPT, LDAF, WA DNR, BCTS, BC IAM and MVC-0 drivers.
+Record each original URL, release, retrieval and content/terms SHA-256. Mark unavailable issues pending with
+268 and hold dependent gates. Keep T3 raw files in protected mirror custody.
 
@@ -1107,5 +1105,5 @@
 |---|---|---|---|---|
-| **MVC-0** *(M0–M1, Wedge 1)* | FIADB (`TX,LA,MS,AL`, pinned `EVALID`, `STDORGCD=1/0`), USFS RDA (≥ 2 trials), TreeMap 2023, 3DEP 30 m/10 m DEM (no lidar/CHM; synthetic cruise obs model, ADJ X4 #7), USFS ECOMAP 2007 (`EcoUnitCode`), SSURGO `forprod`, LF 2025 CONUS Final, LCMS v2025-11, TIGER/Line + EDW roads, TTPT, LDAF, TPO, EPA FRS/ECHO/GHGRP, EIA-63C, CBP, DOE BT23, Treesearch, BLS QCEW/OEWS, EIA PADD 3 diesel, WA DNR, BCTS, BC 2026 IAM, Daymet V4 R1, PRISM 800 m, FRED `WPU0811` & `HOUST` [U], FPA-FOD, Forest ownership 2017, TFS Harvest Trends, TX/LA tax tables; `M-FVS-SN` Rust lift + offline FVS Oracle (ADR-DATA-08). | T1, T2, T3 (0 T4) | Retrospective: `C >= 30` TX/LA county clusters + Gulf South (`TX,LA,MS,AL`) holdout (GATE-GROW-HOLDOUT-01) + RDA trials (tests BET-DATA-1). Prospective: per-domain lanes starting M0 (§33.9, P2 §10.4). | See Paywall Proxy table below (L3 max). |
+| **MVC-0** *(M0–M1, Wedge 1)* | FIADB (`TX,LA,MS,AL`, pinned `EVALID`, `STDORGCD=1/0`), USFS RDA (≥ 2 trials), TreeMap 2023, 3DEP 30 m/10 m DEM (no lidar/CHM; synthetic cruise obs model, ADJ X4 #7), USFS ECOMAP 2007 (`EcoUnitCode`), SSURGO `forprod`, LF 2025 CONUS Final, LCMS v2025-11, TIGER/Line + EDW roads, TTPT, LDAF, TPO receipts, EPA FRS/ECHO/GHGRP, EIA-63C, CBP, DOE BT23, Treesearch, BLS QCEW/OEWS, EIA PADD 3 diesel, WA DNR, BCTS, BC 2026 IAM, Daymet V4 R1, PRISM 800 m, BLS `WPU0811` & Census NRC (FRED cross-check), FPA-FOD, Forest ownership 2017, TFS Harvest Trends, TX/LA tax tables; `M-FVS-SN` Rust lift + offline FVS Oracle (ADR-DATA-08). | T1, T2, T3 (0 T4) | Retrospective: `C >= 30` TX/LA county clusters + Gulf South (`TX,LA,MS,AL`) holdout (GATE-GROW-HOLDOUT-01) + RDA trials (tests BET-DATA-1). Prospective: per-domain lanes starting M0 (§33.9, P2 §10.4). | See Paywall Proxy table below (L3 max). |
 | **MVC-1** *(M2 FS-1; M3 FS-2)* | Adds 3DEP lidar (COPC), 1 m DEM & CHM, FIADB (`GA,OR,WA`), MTBS, WRC FSim, HURDAT2, Storm Events, USDM, NTAD, HLS v2.0, Sentinel-1/2, GEDI (`<= 51.6°N` mask), BC (VRI 2024 R1, BEC/SIBEC, RESULTS, Cutblocks, LidarBC, Coast 2026 IAM, primary mill list [U]), CanLaD v1.1, SCANFI v2, NBAC, BBER OR/WA mills, EDGAR/SEDAR+ (`REIT-MACRO-CHECK`), FR AD/CVD & Sec 232. | T1, T2, T3 (0 T4) | Full FS-1 (100k ac) spatial & catastrophe backbone (1984–2025 blocks, ADJ X6), PNW/BC hindcasts, annual disturbance monitors, M2+ REIT macro check. | See Paywall Proxy table below (L3 max). |
-| **MVC-2** *(M4, Contingent Private)* | Optional partner cruises, harvester/scale-ticket pairs, mill recovery logs, or separately licensed TMS/Forest2Market isolated behind a tenant MNPI wall (§28.11). | `Label` walls and tenants (§28.11); never mixed into public repo/exports. | Required only to promote covered strata from L3 (`Estimated`) to **L4 (`Validated`)** (`acquisition-log-v1.tsv`). M0–M4 succeeds honestly at L3 if OPEN-DATA-8 declines MVC-2. | Closes L3 ceiling only on strata with paired physical metrology. |
+| **MVC-2** *(M4, Contingent Private)* | Optional partner cruises, scale-ticket pairs and mill recovery logs under §28.11. | Tenant-private permissions; T4 remains excluded from all MVC tiers. | L4 review only for covered metrology strata and an independent holdout. | L3 when OPEN-DATA-8 remains open. |
 
@@ -1173,7 +1171,7 @@
 |---|---|
-| **Public auctions (WA DNR, BCTS)** (C062) | BCTS FY2024–25 auctioned **4.62 M m³** (target 7.50, not "up to 13 M"), `≈ 177` licences + `≈ 13` no-bid, 30% single-bidder (FACT); WA DNR `≈ 100/yr` (URL [U], OPEN-DATA-6); days–weeks lag [U]; `FirstPublicationHashed` (tests BET-DATA-2). |
-| **FIA plot panels & state GRM** (C052–C054, C057) | `INVYR ≠ calendar year`; GA `≈ 960` forested plots/yr, 53 delayed locations (51 from 2020) give effective `k ≈ 5` (5% shift moves state GRM 1.0%, SNR `≈ 0.45`); 5/10 other Southern states median lag `≤ 9 mo` (`AL -1.7, NC 2.6, AR 4.2, SC 6.8, MS 8.5`; `LA 17.7, TX 29.4` mo); `deff = 2` unsupported (`ρ = 0.01–0.05` → `n_eff = 20–90`/state-yr → pool states). |
-| **East TX TTPT & LA LDAF** (C056, C058, C100) | TTPT verified lag **46–72 d** (median 50 d, 5 products, 4–83 sales/avg, revises prior periods per fn. 4 & re-posts); LDAF lag 58–150 d, suppression and −28% revision as App. E.4 (`Redacted` cells, native Doyle/cord basis); both `FirstPublicationHashed`. |
-| **LANDFIRE Dist, NBAC & MTBS** (C060, E287) | LF ~9 mo (historical dist retired 2026-01-28); NBAC verified **4–6 mo** (2025 posted 2026-05-13/22, fits 24-mo monitor); MTBS 21–33 mo whole fire year (per-fire mapping order non-random [U], retrospective only). |
-| **BLS PPI `WPU0811` & Census starts (FRED `HOUST` [U])** (P02, E275) | Monthly; `~2–3 wk` lag [U]; resolves on `FirstPublicationHashed` (later BLS revision [U] logged under FFOREST-REF-270, never re-scored); forecast horizons **1 and 3 releases** ahead (`23` mo → MDE `δ ≈ 0.52` fixed-n); exogenous DRV and calibration monitor. |
+| **WA DNR & BCTS** (C062) | Pin official auction lot outcomes, including no bids; appraisal and issued/auctioned volumes are different. Preserve USD/MBF and CAD/m³ as released. E.7 supplies endpoints; lag is measured from exact lot/issue dates. |
+| **FIA panels / GRM** | §10.4–§10.5 own lag and independence estimates. Pin availability interval, plot measurement date and EVALID; no cross-edition aggregation. |
+| **TTPT & LDAF** | TTPT observed 46–72 d (median 50, C058); the §10.4 27–88 d input is a separate scheduling envelope pending an issue-by-issue calendar. Measure from period close to evidenced original release, keep re-posts separate, and hold any strict eligibility with unknown first release. LDAF stays VAL in native units with Redacted cells. |
+| **LANDFIRE Dist, NBAC & MTBS** | Pin versions and survey scope. §10.4 owns release lags and eligibility. |
+| **BLS PPI & Census starts** | Register forecasts 1 and 3 releases ahead. Archive BLS WPU0811 and Census NRC first releases; pin HOUST only as a comparison and log revisions (270). |
 | **Federal Register AD/CVD & §232** (E268, E290–E292) | Per final action (`≤ 2` actions in 24 mo); each final action resolves one registered interval forecast of the duty/tariff rate; descriptive only, never a gate. |
@@ -1210,7 +1208,7 @@
 | OPEN-DATA-3 | Fetch 2026-11-18 amended AR7 CVD rate and Section 232 HTS stacking table (E268, E290–E292, OPEN-B5-3). | Market/Data Lead | M1 (month 6) | Federal Register API v1 JSON receipts. | Use verified 2026-10-19 AR7 rates (24.75% all-others) + 10% Sec 232 scenario range. |
-| OPEN-DATA-4 | Verify LidarBC licence text, VRI 2025 R1 status, ECOMAP 2025↔2007 crosswalk, TreeMap 2026-1 provenance, SSURGO 2026 refresh, SIBEC working URL, BC primary mill list URL (§33.8), and EPA GHGRP Subpart AA final rule (E255, E259–E260, E275, R6 §7). | Data Lead | M2 (before MVC-1) | Official portal licence/metadata snapshots + `terms_sha256` / FR JSON. | Hold LidarBC/SIBEC out of T2; pin ECOMAP 2007, VRI 2024 R1, TreeMap 2023, SSURGO 2025, NBAC 2025 (C060), and M0 GHGRP mirror; BC mill nodes stay OPEN until verified. |
-| OPEN-DATA-5 | Fetch verbatim text of 16 U.S.C. § 1642(e) to confirm statutory FIA link from 7 U.S.C. § 2276(d)(10) (E293–E294, X4 L12). | Data Lead | M0 Week 2 | Verified US Code snapshot + SHA-256. | Enforce `FiaTpoProtected` (G-DATA-CONF) unconditionally as if confirmed. |
-| OPEN-DATA-6 | Confirm TTPT delivered-price presence (5 stumpage products and 4–83 sales/avg verified, C058), working WA DNR monthly trust-sale URL (404, X4:11), and BLM O&C / ID IDL annual sale counts (BCTS `≈ 190/yr` & WA DNR `≈ 100/yr` verified, C062). | Data Lead | M0 Week 3 | Quarantined PDF parse logs + dialect rows in `registries/dialects.toml`. | Treat TTPT as stumpage-only (`ModelledUncalibrated` delivered proxy); size auction lane at `≈ 290/yr` (C062). |
-| OPEN-DATA-7 | Fetch `{ST}_POP_EVAL.csv` for OR, WA (Southern lags and GA 53-delayed-plot 5-subcycle structure verified, C052–C053) and estimate empirical cross-plot `ρ̂` / `deff` from first pooled-state FIA residuals (C057). | Stats/Data Lead | M0 Week 4 / M1 | Parsed `POP_EVAL` table + residual ICC estimate. | Pool Gulf/SE states under strict rule (C052); assume conservative `deff` until `ρ̂` is measured (C057). |
-| OPEN-DATA-8 | Decide whether contingent MVC-2 private partner data (cruises, scale tickets, or separately licensed TMS/Forest2Market) is funded for L4 promotion (OPEN-B5-5). | Owner | M2 (month 12) | Written budget/agreement + walled MNPI plan (§28.11). | Remain honestly capped at **L3** integrated workflow on free MVC-0/1 corpus. |
+| OPEN-DATA-4 | Resolve LidarBC/SIBEC exact terms, admitted VRI edition, ECOMAP crosswalk, new TreeMap/SSURGO releases, BC mill activity and GHGRP AA coverage | Data Lead | M2 | Publisher receipts and typed layer/coverage checks | Older registered pins; exclude unresolved BC layers and use synthetic mill frame until admitted. |
+| OPEN-DATA-5 | Snapshot official 16 U.S.C. § 1642(e) and 7 U.S.C. § 2276(d)(10) for admission | Data Lead | M0 Week 2 | Office of Law Revision Counsel source and SHA-256 | Apply G-DATA-CONF. |
+| OPEN-DATA-6 | TTPT delivered-price series and WA/BCTS/BLM/IDL release dialects, counts and first-available dates | Data Lead | M0 Week 3 | Per-issue parse/capture receipts; WA endpoint in E.7 | TTPT stumpage-only; auction volumes are planning estimates until roster capture. |
+| OPEN-DATA-7 | OR/WA POP_EVAL and empirical ICC / design effect | Stats/Data Lead | M1 | Mirrored POP_EVAL edition and residual ICC | P2 §10.4 conservative cluster plan; no stand-alone underpowered lane. |
+| OPEN-DATA-8 | Fund/admit independent private MVC-2 metrology | Owner | M2 | Agreement, authority and covered strata | L3, no T4 intake. |
 | OPEN-DATA-9 | Define network-egress confinement for sealed confirmation sessions so agents cannot fetch underlying public corpora during scoring (INV-DATA-7). | §27/§28 Lead | M1 (month 6) | Container/sandbox policy + GATE-SEAL-01 check. | No network egress during confirmation sessions. |
@@ -1550,3 +1548,4 @@
 |---|---|---|---|---|
-| Consumed Franken-suite crates & Rust allowlist (`FF-AS/SQL/SCI/SIM/NX/MCP/FA-00`, `tiff`, Ed25519) | Pinned in P5A §30.6 | `MIT + OpenAI/Anthropic Rider` (`LICENSE:12–62`, C094; OSI for allowlist) | Closure pins (`asupersync 0.7.0`: 39 direct on unix, `≈ 150` transitive, §30.1, C091), G-RIDER text check (incl. `frankenscipy` metadata mismatch UA-FSCI-3), and allowlist rules live in **P5A §30.6–30.7** (incl. OPEN-GEO-TIFF, OPEN-AUTH-1). | OPEN-SUB-RIDER, P5A §30.6–30.7 |
+| Franken-suite crates | §30.6 pins | Rider per verified repo licence blob; published package proof at admission | G-RIDER and owner-signed targets (§30.7) | OPEN-SUB-RIDER |
+| Third-party allowlist | exact source/package versions | Per-package SPDX and text, separate from suite rider | `deny.toml` plus per-closure allowlist, §30.6 | OPEN-GEO-TIFF, OPEN-AUTH-1 |
 | **FVS** (`USDAForestService/ForestVegetationSimulator`) | Tag `2027.1.1` / `5315d09e` (C009) | **US public domain (T1, `license.txt:3–7`)**; third-party carve-out (`:14–20`, C009) | Offline Linux subprocess Oracle only; never linked (ADR-DATA-08); lifted `M-FVS-SN` equations carry provenance headers (§14). | C009–C010, P3A OPEN-GROW-13 |
@@ -1560,3 +1559,3 @@
 Every dataset in Appendix E maps to one `LicenceTier` per `source_id` enforced by G-DATA-LIC and GATE-DATA-01. Never
-infer public domain from a `.gov` hostname (E279). Every ingest snapshots `terms_url` and `terms_sha256` (R6 §4 #15).
+infer public domain from a `.gov` hostname. Snapshot publisher terms per vintage. T2 attribution names source and licence, describes changes when required, excludes third-party material and implies no endorsement. Evaluate T3 conditions per source even within a T2+T3 union.
 
@@ -1575,6 +1574,6 @@
 G-COI-ALLOC, G-COI-RPT, GATE-LEAK-01, FFOREST-REF-301..303, 319, 320; OPEN-AUTH-6) live in **P4 §28.11**.
-Domain-specific confidentiality controls live in their owning sections: FIA/TPO/NWOS statutory confidentiality (7
-U.S.C. § 2276, penalty up to `$10,000` or 1 yr, E293; 16 U.S.C. § 1642(e) [U], OPEN-DATA-5; FFOREST-REF-252), parcel
-PII stripping (FFOREST-REF-265, E282), and real-entity non-attribution (`RealEntityAnalog` carried on
-`AnalogMillUniverse` and world specs, FFOREST-REF-266, E284) in **§33.5–33.6 & §33.8**; Indigenous OCAP (G-SOV-1,
+Domain-specific controls live at §33.5–§33.6. [16 U.S.C. § 1642(e)](https://uscode.house.gov/us/usc/119-120/t16/s1642/)
+establishes FIA. The coverage hook for such information is [7 U.S.C. § 2276](https://uscode.house.gov/us/usc/119-142/t7/s2276/);
+§ 2276(d)(10) expressly lists that authority. Keep 252 for prohibited linkage, 265 for parcel PII and 266
+for real-entity attribution; a public release carries its own data-use metadata. Indigenous OCAP (G-SOV-1,
 G-SOV-2, `PossessionMode::ReferenceOnly` default, P3C FFOREST-REF-410) in **P3C §23.3**; and sealed gym custody
```

### 11. Explain substrate choices at their decision sites

Each rationale makes the failure mode legible to a later integrator. The slim profile and one-Cx rule remain admission conditions. The release-history examples become evidence at named revisions.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -32,46 +32,38 @@
 
-- **ADR-SUB-01 — Six postures, per dependency and closure (§30.4; H-B1-C).** Why: the suite resolves asupersync 0.7.0,
-  0.6.2 and 0.5.0 on three toolchains, so the checkable unit is a closure with one runtime id. *Rejected:* mining's
-  one graph, 0.6.2 patched to git `a5d23e8` (H-B1-A; C003, C004; its lock, lifts and `deny.toml` stay Pattern).
-- **ADR-SUB-02 — Main: `nightly-2026-08-31`, one asupersync `=0.7.0`, owned by `fforest-runtime` (INV-P7).** Why:
-  fsci needs `portable_simd`; eight sibling lockfiles resolve 0.7.0, and fsqlite HEAD has left 0.6.2. 0.7.0 removed
-  no public item, but nine types lost `UnwindSafe` (`CHANGELOG.md:121–138`), so `fforest-runtime` holds no
-  asupersync value in `catch_unwind`. *Rejected:* 0.6.2 plus `[patch]` (C004); stable (no
-  `portable_simd`); a second id in main (splits replay digests).
-- **ADR-SUB-03 — Ingest is a separate closure by default.** Why: fsqlite in main would be a second id (C004); one
-  workspace, metered by KILL-SUB-CLOSURES, keeps the FIADB SQLite and GeoPackage readers. *Rejected:* an fsqlite git
-  rev in main now (X2 E-03: untagged, `Cx` in APIs; GATE-INT-FSQL-01 decides); external geo crates (H-B1-D;
-  GIS tools are Oracles); Oracle conversion of every SQLite source (KILL-SUB-FSQL's fallback: `Transferred` rows).
-- **ADR-SUB-04 — FrankenSim physics runs in a `worker-fsim` workspace on `nightly-2026-07-06`.** Why: every physics
-  carrier reaches `fs-exec`, asupersync and nightly `fs-qty` (X-B1-6), and its outputs are offline-fitted surfaces
-  (D7, E134), so the boundary costs O(10²) runs per pin (WS-KILN: 330), never an inner-loop call. *Rejected:*
-  FrankenSim in main or as its domain (H-B1-B; C001); a FrankenSim `--json` CLI (none verified [U]); linking its
-  physics crates only (they reach `fs-qty`).
-- **ADR-SUB-05 — The MCP sidecar has its own closure.** Why: fastmcp 0.14.0 pins `=0.6.2` on a third nightly, and
-  MCP only projects the CLI (§29; ADJ X5), so the sidecar calls the pinned `fforest` binary (570).
-  *Rejected:* an in-process server (H-B7-E: a second id, an authority path in the agent surface); waiting for
-  fastmcp on 0.7.x (UA-FMCP-1).
-- **ADR-SUB-06 — franken_accounting only by subprocess `fa … --json` (P3C ADR-ACCT-01; pin in §34).** Why: FA links
-  a third asupersync (0.5.0) and was RED at its last verified tip (E078); a process boundary removes the runtime-id
-  coupling, and pinned binary and exit-table digests (§34.2) make its behaviour a recorded contract.
-  *Rejected:* linking FA crates (ADR-ACCT-01, P3C §25.3; 563); a ledger inside forestry (KILL-FA-BRIDGE); `fad`
-  before M4 (OPEN-FA-1).
-- **ADR-SUB-07 — Pin policy P-1…P-9 (§30.6).** Why: mining's pins moved twice in one day (E053 vs P00-OBS-1);
-  exact pins, recorded transitive effects and a drift record make each sibling move a row before it breaks a
-  build. *Rejected:* caret ranges (`cargo update` moves replay digests); git revs without tag or fallback; reading
-  sibling working trees.
-- **ADR-SUB-08 — franken-kernel, -evidence and -decision are Pattern at M0–M1.** Why: beside `fforest-claim` and
-  `fforest-ledger` their schemas make two ledgers with disagreeing ids (ADJ X2); they are in main anyway via
-  asupersync, so the rule is "named by no forestry crate" (INV-CX-4); `franken-decision` may enter at M2 for a use
-  persisting none of its types (OPEN-SUB-FK). *Rejected:* them as the ledger; lifting them (they name
-  `franken_kernel::Cx`).
-- **ADR-SUB-09 — The licence rider is an owner decision due at M0 (OPEN-SUB-RIDER, D-14), with a safe default
-  (§30.7); M0 exits without it (R-08).** Why: the rider's "use" covers evaluation harnesses and automated pipelines
-  (`LICENSE:34–39`); its application is a legal reading the plan does not make, so the default is the most
-  conservative, and nothing distributes before a release. *Rejected:* blocking M0 on the ruling;
-  SPDX-only checks (frankenscipy says "MIT" over a rider `LICENSE`); admitting rider crates by name only.
-- **ADR-SUB-10 — Kernels never see a `Cx`; they take `KernelCtl` (§30.8; INV-P5).** Why: determinism comes from
-  keyed streams and fixed-order reductions, which need no runtime; the suite has five `Cx` types (X-B1-5), and
-  naming one writes a release into every kernel signature. *Rejected:* `&Cx` in kernels (mining's S3(a) class,
-  E032); a task per stand-year (33–80 s of spawn per FS-1 run, INV-CX-3); a forestry runtime (loss 6).
+- **ADR-SUB-01 — Six postures per dependency and closure (§30.4; H-B1-C).** *Why:* The suite's runtime pins
+  differ across builds. A posture makes each dependency's link, refresh and proof boundary visible.
+  *Rejected:* mining's single graph plus patch (a patch cannot satisfy an incompatible semver requirement).
+- **ADR-SUB-02 — Main owns one asupersync =0.7.0 in fforest-runtime on nightly-2026-08-31.** *Why:* fsci
+  requires portable_simd, and this pin admits a common closure for selected libraries. The v0.7.0 changelog
+  documents lost UnwindSafe implementations, so keep runtime values out of catch_unwind.
+  *Rejected:* 0.6.2 plus patch (fails ^0.7 requirements); stable (portable_simd); two ids (split runtime semantics).
+- **ADR-SUB-03 — Keep ingest separate by default.** *Why:* Tagged fsqlite 0.5.1 needs its own runtime id.
+  Isolated blocking readers preserve SQLite parity while leaving main replay independent of ingest.
+  *Rejected:* unreleased git fsqlite in main (unqualified lock/API); geo crates in main (unneeded native
+  dependencies); blanket CSV conversion (loses typed SQLite parity and can only be Transferred).
+- **ADR-SUB-04 — Batch FrankenSim in worker-fsim on its own nightly.** *Why:* The proposed physics carriers
+  reach incompatible runtime and quantity code. A reduced surface pays that build/run cost per pin and gives
+  the hot path an immutable input. *Rejected:* linking all FrankenSim (path/toolchain coupling); linking
+  physics alone (transitive fs-exec/fs-qty); external CLI as worker (no qualified study contract).
+- **ADR-SUB-05 — Build MCP in its own closure.** *Why:* fastmcp v0.14.0 declares =0.6.2. A sidecar projects
+  the CLI's one authority path while leaving the kernel's runtime choice independent.
+  *Rejected:* in-process server (second id and authority path); wait for upstream (would stall M2 surface).
+- **ADR-SUB-06 — FA is a pinned subprocess (§34; P3C ADR-ACCT-01).** *Why:* FA's runtime and persisted contracts
+  move separately. A process boundary and pin let forestry qualify each output without inheriting a GL.
+  *Rejected:* direct linking (second runtime/private types); local GL (second booking authority);
+  early fad (writer recovery has no admitted contract).
+- **ADR-SUB-07 — Exact graph, effects and drift policy (P-1…P-9).** *Why:* A feature change can move a replay
+  digest even when a crate still compiles. Recording the revision and resolved graph makes failures bisectable.
+  *Rejected:* ranges (implicit change); rev without fallback (strands recovery); sibling working tree (mutable).
+- **ADR-SUB-08 — franken-kernel/evidence/decision are Pattern through M1.** *Why:* Their types already arrive
+  transitively through asupersync. A second evidence store would introduce ids and promotion rules that can
+  diverge from forestry. *Rejected:* reusing them as ledger (competing authorities); lifting them (Cx coupling).
+- **ADR-SUB-09 — Owner rules on distribution by M0, with §30.7’s closed default.** *Why:* The rider describes
+  automated evaluation and requires its text with distribution. An empty target allowlist lets internal
+  engineering advance while publication remains held. *Rejected:* block M0 (no release needed); SPDX-only
+  (fsci metadata differs from text); name-only allowlist (contents can drift).
+- **ADR-SUB-10 — Kernels take KernelCtl and no Cx.** *Why:* Keyed randomness and fixed reductions need no
+  runtime handle. This keeps cancellation explicit and preserves math behavior across runtime upgrades.
+  *Rejected:* passing Cx (capabilities and version leak into kernels); per-stand-year tasks (dispatch
+  overhead, §30.8); new runtime (reimplements the suite's lifecycle contracts).
 
```

### 12. Explain milestone and lift decisions, then specify their checks

A ceiling and a reserved slot are distinct checks. The current WIP definition can alarm immediately on a trailing count or after a sustained breach depending on which text is read. The plan should use the same rule as BD-004. A scope scan must see qualified paths and module-level references as well as use statements.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -351,29 +351,26 @@
 
-- **ADR-SCOPE-01 — Modules first, crates when earned; the atlas is spine §S9.** Why: a module written with its
-  future boundary splits mechanically; an early crate stays open until its neighbours close (§31.1). A crate needs
-  its milestone open and its first gate test (B1 SCOPE-2). *Rejected:* B1's 14 phase-A crates (X2 E-02); a crate per
-  concept from day one.
-- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; a WIP
-  alarm at > 8 active crates after M1.** Why: mining's constraint was closure, not typing speed (≈ 19.3k
-  lines/day, X-B1-10), so the control bounds what is open, and an unplanned crate or verb fails CI. The alarm does
-  not block, as M0 needs 11 crates. *Rejected:* ≤ 8 open crates as a hard control (B1 SCOPE-1); LOC ceilings.
-- **ADR-SCOPE-03 — LOC is reported, never a control.** Why: the owner wrote "I don't care at all about LoC budgets,
-  they are dumb" (`franken_mining:docs/delivery/BUDGET-AMEND-017-fmine-cli.md:33`); mining's 17 amendments made
-  ceilings standing allowances, the ceremony RULE 0.1 bans (E059, E061, E064). *Rejected:* LOC ceilings (B1
-  SCOPE-3); per-crate LOC amendments.
-- **ADR-SCOPE-04 — Every crate and boundary module has an xtask-checked contract.** Why: §0.4 criteria 2 and 7 make
-  "usable from `robot-docs` and its contract alone" part of Implemented; an unchecked CONTRACT.md drifts from its
-  codes and verbs. *Rejected:* free-form READMEs; crate-level contracts only (boundary modules become crates).
-- **ADR-LIFT-01 — Lifts copy files from the FrankenSim origin, never mining's copies.** Why: one provenance chain
-  per file (path, commit, blob id) lets GATE-LIFT-01 detect drift with `git show` alone; mining's copies carry its
-  edits (B1 §6.1). *Rejected:* lifting mining's copies; fs-* crates as dependencies (H-B1-B).
-- **ADR-LIFT-02 — The fs-atmo lift is killed; canopy wind is downstream.** Why: `fs-atmo` caps z0 at `MAX_Z0_M =
-  1.0` m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced `:108–112`) and d at 1 m (`:118–123`), so a lift
-  refuses every forest canopy (ADJ X2); `fforest-hazard` (M2, §21) writes the log law with d, z0 > 1 m.
-  *Rejected:* lifting and raising the caps (an edited lift, INV-SCOPE-3); an upstream ask (fs-atmo is for flat
-  sites).
-- **ADR-LIFT-03 — fs-evidence colour algebra is an analogue.** Why: `fs-evidence/src/color.rs:19` imports four
-  types from a 68 kB `lib.rs` whose `ValidityDomain` holds `fs_qty::QuantitySpec` (`lib.rs:472–475`), so a lift
-  drags in fs-qty; `fforest-claim` owns persisted evidence classes (ADJ X2). *Rejected:* lifting it with
-  fs-qty; consuming it as a crate (H-B1-B).
+- **ADR-SCOPE-01 — Modules first; unlock a crate with its first gate (§31.4).** *Why:* An explicit module
+  boundary makes the later split mechanical. Early packages multiply contracts before a loop can exercise them.
+  *Rejected:* B1's phase-A map (opens untested boundaries); per-concept crates (integrates too early).
+- **ADR-SCOPE-02 — Milestone-lock crates and verbs; main ≤12 through M1; alarm above 8 active crates after M1.**
+  *Why:* A locked allowlist controls which dependencies and interfaces can become obligations. Eleven main
+  members already serve M0, and the WIP signal helps sequence M2 cuts without preventing a declared unlock.
+  *Rejected:* hard cap of 8 (blocks the M0 atlas); LOC cap (standing amendments leave unfinished boundaries).
+- **ADR-SCOPE-03 — Report LOC and keep it out of gates.** *Why:* LOC records exposure to review. The mining
+  amendments and owner decision (`4cf651d639:docs/delivery/BUDGET-AMEND-017-fmine-cli.md:34`) show that
+  ceilings can turn into standing exceptions. *Rejected:* LOC thresholds (size is no closure proof);
+  per-crate amendments (administrative churn without an interface test).
+- **ADR-SCOPE-04 — Check every crate and boundary module contract.** *Why:* A boundary describes what an
+  agent can call and what it will refuse. Checking links and required headings catches drift before a split.
+  *Rejected:* free-form README (no machine coverage); crate-only contracts (module migrations lack a baseline).
+- **ADR-LIFT-01 — Lift from FrankenSim origins.** *Why:* One file/blob lineage makes replay defects traceable.
+  Exact import rewrites and fixtures isolate the adaptation from upstream behavior.
+  *Rejected:* mining copies (contain downstream changes); crate links (pull runtime/type dependencies).
+- **ADR-LIFT-02 — Use a downstream canopy law and retire the fs-atmo lift.** *Why:* Pinned fs-atmo bounds
+  roughness and displacement at 1 m (`crates/fs-atmo/src/lib.rs:49,108–123`). The canopy regime needs to be
+  admitted under §21 rather than extending the site's existing proof.
+  *Rejected:* raise caps in the lift (invalidates its regime); change upstream (flat-site law has its own scope).
+- **ADR-LIFT-03 — Use fs-evidence colour as an analogue.** *Why:* Its colour algebra is coupled to
+  `ValidityDomain` and fs-qty. Persisting forestry evidence in its own claim schema preserves replay.
+  *Rejected:* lift with fs-qty (semantic coupling); crate consumption (imports sibling validity types).
 
@@ -405,4 +402,3 @@
 
-M0–M1 main uses 11 of 12 crate slots (OPEN-SCOPE-1) plus 1 bin, ingest 2; the M2 row opens in P7 §40.4's two
-waves of seven, each under the alarm of 8.
+M0–M1 main uses 11 of 12 slots (OPEN-SCOPE-1), with one sealer bin; ingest has two crates. Scope unlocks are tied to §40.4's gates and each row's closure. The roadmap's wave count can vary with admitted modules.
 
@@ -420,4 +416,5 @@
 
-Kernels sit below the runtime, so INV-CX-1 is also a layer property; `xtask check-layers` reads `use` paths per
-module, so the law holds before a split (GATE-LAYER-01).
+Kernels sit below runtime (INV-CX-1). Check Cargo edges for all configured targets and resolved Rust module
+paths, including aliased imports, reexports and qualified calls/references, against the ordered layer registry.
+Unknown or upward edges → 524. The S0 data and label DTOs may cross; §28's policy/authorization code stays above S0.
 
@@ -435,3 +432,3 @@
 GATE-LIFT-01 detects drift without a FrankenSim build. Each lifted file opens with
-`//! Provenance: frankensim <path> @ <commit>; licence <id>; Changes: <list>; Left out: <list>` (E035).
+`//! Provenance: frankensim <path> @ <commit>; licence <id>; Changes: <list>; Left out: <list>` (E035). FMT-LIFT-1 rows bind id, origin/rev/path/blob, target, exact import edits, excluded ranges, golden digest and unlock. Check target bytes after just the registered edit; drift → 519.
 
@@ -442,3 +439,3 @@
 | L-03 | `fs-rand/src/philox.rs` (171 lines, no `use`) | `lift::philox` | stream keys are P2 §12's; `Stream`/`StreamKey` not lifted | 10⁴ draws × 16 keys bit-equal |
-| L-04 | `fs-eproc` (`lib.rs`, `bernoulli.rs`, `hardening.rs`; 1,303 non-blank lines) | `fforest-verify::monitors::eproc` | `lib.rs:32` `use fs_math::det` (L-02); tests need dev-deps fs-obs, fs-rand, fs-surrogate, so stay | 10³ e-process paths equal an Oracle run of the origin crate (`git archive`) |
+| L-04 | `fs-eproc` lib, bernoulli and hardening | `fforest-verify::monitors::eproc` | rewrite both lib and bernoulli `fs_math::det` imports; origin keeps dev-deps | 10³ path outputs vs archived Oracle |
 | L-05 | `fs-ivl/src/{expansion.rs, predicates.rs}` (309 + 1,047 non-blank) | `fforest-geo::vector::predicates` | `expansion.rs:27` uses only `fs_math::eft`; `predicates.rs:37` uses `crate::expansion` | origin's degenerate-orientation cases |
@@ -469,3 +466,3 @@
 
-"Under active change" means a commit in the trailing 14 days on a crate that is not Implemented (§0.4).
+An active crate is unimplemented (§0.4) with a commit touching its owned paths in the last 14 days; count once at each check. At M2+ count >8 warns (exit 0). Slot 12 needs a signed allowlist amendment through M1; a 13th crate always refuses 523.
 
@@ -492,3 +489,3 @@
 |---|---|---|---|
-| GATE-SCOPE-01 | `xtask check-allowlist` on members, `crates/*`, bins and `verbs.toml` | 0 items outside the allowlist; 0 verbs above the active milestone; main ≤ 12 through M1; alarm (not block) above 8 for > 14 days | M0, every PR |
+| GATE-SCOPE-01 | `xtask check-allowlist` scans all workspace members/dirs, bins and verbs | 0 off-allowlist; main ≤12 through M1, slot 12 authorized; after M1 warn on >8 active crates in trailing 14 days | every PR |
 | GATE-LAYER-01 | `xtask check-layers` | 0 back-edges across §31.5 | M0, every PR |
@@ -498,3 +495,3 @@
 - **Arithmetic.** Deterministic checks; planted negatives that must fail: `crates/fforest-carbon` at M0; a
-  `fforest-authd` bin at M0; a verb with `milestone = "M3"` at M0; a twelfth main crate at M1; `use
+  `fforest-authd` bin at M0; a verb with `milestone = "M3"` at M0; an unapproved twelfth or any thirteenth main crate at M1; `use
   fforest_runtime` in `fforest-growth::state`; a one-byte edit to a lifted file.
```

### 13. Explain materials program tradeoffs and fallback gates

Several ADRs cite a verdict instead of explaining how the alternative fails. Refusals and fallback must reflect what is really supported at a pin. Bound a reduced surface's admitted error before running it, keep the empirical lane when a worker cannot qualify, and admit a new bridge crate explicitly at M4.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -540,26 +540,22 @@
 
-- **ADR-FSIM-01 — Upstream only physical-property card data plus oracle tests, through FrankenSim's landing
-  lane.** Why: both are on its menu (§32.1), and its Rule 2 (behaviour is computed, never put in) keeps
-  correlations and recipes out; SG, MOE, Mp and shrinkage are measurements any law can reuse (H-B1-H).
-  *Rejected:* every forestry card upstream, allometry, growth and kiln schedules included (H-B1-G); mining's data
-  commit `197a837fca` as template (predates the 2026-11-09 rules, E178).
-- **ADR-FSIM-02 — Forestry data-consumes seed-v1 bundles at a pinned commit.** Why: read at the pin, each value
-  has one source, so an upstream correction arrives by a pin bump GATE-CARD-01a checks offline, never a hand edit;
-  the gate is split so M0 never waits on the M2 worker. *Rejected:* hand-copied values (two sources); one card
-  gate coupling M0 data checks to the worker (ADJ X2); linking fs-matdb (H-B1-B).
-- **ADR-FSIM-03 — Biological, economic, recipe cards are downstream (`fforest-growth::cards` → `fforest-cards`
-  M2).** Why: pack v8 is frozen; allometry and growth are fitted correlations (D6, E133) and kiln schedules
-  recipes, which no FrankenSim law reads; format identity (§32.5) retires a card that later lands by a pin bump.
-  *Rejected:* upstream placement (H-B1-G); a forestry-only format.
-- **ADR-FSIM-04 — Soil van Genuchten and wildland fuels are downstream.** Why: no upstream law consumes them
-  (fs-porous uses van Genuchten only as a capillary closure; there is no fire-spread law); they graduate when
-  FrankenSim owns one. *Rejected:* soil upstream now (B1 P4, ADJ X2).
-- **ADR-FSIM-05 — Worker studies emit reduced surfaces, each a Claim at most Estimated.** Why: reduced fidelity is
-  its own lane (D7, E134), Validated needs an external `fs-vvreg` corpus (L4, E135) no wood capability has, and a
-  pinned, hashed surface behind a golden-tested reader keeps FrankenSim out of the gym loop. *Rejected:* a
-  FrankenSim `--json` CLI (R3 §11.4; none verified); the worker in a gym step (INV-WORKER-1).
-- **ADR-FSIM-06 — No direct FrankenSim consumption in M0–M3 (H-B1-B KILL); graduation only through
-  GATE-FSIM-01.** Why: FrankenSim is Component v0, builds path-only on another nightly with an unpinned asupersync
-  (§30.1) and has no capability above L2 (10 L1, 17 L2; E136); direct use brings all three into main. *Rejected:*
-  a FrankenSim domain (H-B1-B); robotics' path airlock before GATE-FSIM-01 (P00-OBS-3).
+- **ADR-FSIM-01 — Offer measured physical-property cards and oracle tests through the landing lane.** *Why:*
+  Existing leaf laws can reuse measured SG, MOE, Mp and shrinkage without a schema change. Keeping fitted
+  models downstream preserves the separation between data and behaviour in the pinned upstream rules.
+  *Rejected:* all forestry cards upstream (recipes encode policy); mining's 197a837fca template (predates the rules).
+- **ADR-FSIM-02 — Consume seed-v1 files at one revision.** *Why:* A pin gives every claim a stable source and
+  permits offline digest checks. M0 grammar and basis admission can run before the M2 worker exists.
+  *Rejected:* hand copy (drifts); one shared gate (delays M0); fs-matdb link (imports the worker graph).
+- **ADR-FSIM-03 — Keep biology, economics and recipes downstream.** *Why:* These fits have different units,
+  supports and validation regimes from physical cards. The owning model can update them without rewriting pack v8.
+  *Rejected:* upstream model cards (no admitted leaf consumer); separate physical twin format (two readers drift).
+- **ADR-FSIM-04 — Keep soils and wildland fuel beds downstream.** *Why:* The existing porous closure consumes
+  capillary parameters in its solver, and does not define the forestry soil measurand. Fuel-bed behaviour needs
+  a separate law and oracle regime. *Rejected:* upstream transfer now (would grant reuse without law evidence).
+- **ADR-FSIM-05 — Emit worker surfaces at most Estimated.** *Why:* A reproducible reduction only bounds its
+  discrepancy on recorded test cases. A hashed artifact makes the reduction cheap to use and auditable.
+  *Rejected:* direct sibling CLI (no qualified protocol); in-step worker (violates latency and replay boundary).
+- **ADR-FSIM-06 — Consider direct consumption at M4 only via GATE-FSIM-01.** *Why:* The pinned workspace
+  ties path dependencies and component maturity to the upstream code snapshot. Checking a versioned compatible
+  component avoids making graduation depend on local checkouts. *Rejected:* early linking (unqualified ABI);
+  permanent exclusion (prevents reuse after qualification).
 
@@ -619,8 +615,6 @@
 
-Each pack is a bundle: `manifest.tsv`, `properties.tsv`, a page-cited `FORESTRY_*.md` guide and an
-`xtask/tests/forestry_*.rs` oracle test through the consuming law (P3a: `WoodMoistureLaw::from_card` succeeds and
-Eq. 5-3 reproduces the handbook example; P1/P2: a query test). It goes to FrankenSim's coordinator as `git
-format-patch` marked UNCOMPILED (compiled when the host allows); forestry never pushes (INV-UA-1). Each starts a
-12-week clock (BET-B1-3). Card patches start in M1 (IW-14); nothing waits on them, as twins carry the same rows,
-and whether "card data" covers P1/P2 is OPEN-FSIM-CARDDATA.
+A draft pack contains `manifest.tsv`, `properties.tsv`, page-cited `FORESTRY_*.md` and consuming-law
+oracle test (`xtask/tests/forestry_*.rs`); P1/P2 use query-only fixtures. The M1 builder prepares an UNCOMPILED
+`git format-patch`; the owner-authorized handoff starts the 12-week clock when a send receipt exists. Keep
+the labelled twin until upstream lands and the new pin qualifies under GATE-CARD-01a.
 
@@ -639,5 +633,3 @@
   300 grid runs plus 30 held-out cell-centre runs per pin; at 10 s per run, 3,300 s ≈ 55 min once per pin.
-- **Bucking stays downstream** in `fforest-market::woodflow` (DP over stem segments per mill price matrix; R3
-  §11.2 D). A kiln case declares its sorption closure; GAB is never fitted silently (OPEN-FSIM-EMC; 535
-  WorkerClosureUndeclared).
+- Bucking and empirical kiln response live in §17–§18. WS-KILN declares its EMC adapter or GAB (535 when missing). Surface admission also requires §18’s independent fit limits; OPEN-MILL-2 default is empirical.
 
@@ -665,4 +657,3 @@
 
-After GATE-FSIM-01 an optional `fforest-simbridge` may join main behind feature groups (robotics' airlock,
-P00-OBS-3), persisting no FrankenSim type (P-4); earliest review M4.
+GATE-FSIM-01 is necessary for an optional M4 `fforest-simbridge`: signed scope amendment (523), isolated feature group, and no sibling types in persisted artifacts (P-4).
 
@@ -723,3 +714,3 @@
 | GATE-CARD-01b | parity with the worker build at the same pin | every consumed claim equals `fs-matdb-store` (value, unit, validity); Eq. 5-3 and 4-9 analogues equal fs-material on 10³ moisture points per complete species (rel. ≤ 10⁻¹²) | M2 |
-| GATE-WORKER-01 | two runs at the pin; FMT-SURF-1 round trip; held-out fit | identical surface digests; main reader golden-equal; `fit` re-derives from the held-out runs; a planted off-box query returns 533 | M2 |
+| GATE-WORKER-01 | same-pin repeat, reader and held-out fit | identical CAS roots; §32.8 KAT outcomes; max_abs/RMS agree with independent residual recomputation; §18/§21 consumer gates set error limits before use | M2+ |
 | GATE-FSIM-01 | simbridge admission (`cargo metadata` on both) | FrankenSim's asupersync equals main's; suite or stable toolchain; versioned sibling deps; Component v1 (v0 today) | M4 earliest |
@@ -732,3 +723,3 @@
 
-### 32.14 OPEN and what it does not claim
+### 32.14 OPEN and program limits
 
```

### 14. Restore decision reasoning on the public-data lane

Keep the actual design decisions and place each justification directly below it. ADR-DATA-04 gets a concrete rationale for each rejected alternative, and the narrow publication rule agrees with the capture contract.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -791,87 +791,40 @@
 
-- **ADR-DATA-01 — Four-tier licence firewall at ingest and export (DESIGN; E276–E283, R6 §4).** Every source enters
-  through one `LicenceTier`: `T1PublicDomain`, `T2OpenAttribution`, `T3IsolatedOrFactsOnly`, or `T4Banned`. T4 is
-  refused at constructor time (FFOREST-REF-251); T2 exports carry a machine-generated FMT-NOTICE-1 bundle; T3 copyleft
-  software and copyrighted documents stay behind subprocess or facts-only boundaries and are never linked or
-  redistributed raw; derived artifacts carry the `LicenceSet` union under joins (IW-22). *Why:* the free-data universe
-  mixes federal public domain, attribution licences, copyrighted state PDFs, and paid series republished by extension
-  offices (E276–E283); one tainted row (e.g., licensed TMS prices inside MS State or UADA reports, E281) makes every
-  derived world unshippable, so taint must be a boundary type rather than a review step, and a union (not a max)
-  preserves every required notice. *Rejected:* scraping paid-proxy extension PDFs, OSM ODbL roads, or GEE commercial
-  exports (KILL: TMS taint E281, ODbL share-alike and GEE ToS E280); a binary public/private split (cannot express
-  facts-only or subprocess-only isolation); inferring T1 from a `.gov` hostname (E279).
-- **ADR-DATA-02 — TTPT + TX FIA as sole primary Southern anchor; LDAF as VAL-only (DESIGN; ADJ X4 #1, C100, E289).**
-  East Texas Timber Price Trends (TTPT, bimonthly, `$/ton`) and Texas FIADB remeasured plots anchor the M0–M1 Southern
-  wedge (`Analog-SabinePine-01`); Louisiana LDAF quarterly reports (`$/MBF Doyle`, `$/standard cord`) enter strictly as
-  a VAL/plausibility stream with suppressed cells kept `KnowledgeState::Redacted`, native units unconverted (E234), and
-  `OutcomeVintageRule` bound up front. *Why:* TTPT has a verified 46–72 d publication lag (median 50 d, C058) and
-  matches the wedge's `$/ton` basis, whereas LDAF suppressed 40% (6/15) and 53% (8/15) of pine cells in Q1/Q2-2026 and
-  retroactively revised Q1 pine sawtimber by −28% (C100, App. E.4), so co-anchoring on LDAF would inject missingness,
-  revision drift, and a Doyle-to-ton conversion assumption into the wedge. *Rejected:* LDAF as co-equal Southern anchor
-  (DOWNGRADE, X4 §3.2); public REIT 10-K/10-Q filings as primary calibration corpus (KILL as primary, H-B5-A: regional
-  granularity, PU coverage 0/5; retained only as M2+ `REIT-MACRO-CHECK` in MVC-1).
-- **ADR-DATA-03 — Per-domain calibration with release-epoch clustering (DESIGN; ADJ X4 #2, C052, C057, C059, C062,
-  C066).** Scores are reported strictly per `(region, estimand, lane, baseline, window)` with release epochs as
-  clusters; powered real-world skill gates inside 24 months run only on pooled multi-state FIA remeasured plot panels
-  and WA DNR/BCTS public auctions, with eligibility and power thresholds owned by P2 §10. *Why:* Southern stumpage
-  yields 10–11 TTPT periods in 24 months (`n_eff ≈ 12–55`, C059), which cannot power `δ < 0.35` fixed-n (P2 §10.5,
-  PM-6), and pooling `≈ 290/yr` PNW/BC auctions into a Southern claim launders PNW bidding data into Southern prices
-  (X4 §3.1); release-epoch clustering counts truly independent units. *Rejected:* dual-clock pooled PNW + South
-  `n_eff ≥ 35` claim inside 12–18 months (KILL as pooled claim, H-B5-E: Southern epochs reach only 6–8 at M12, C100);
-  unclustered fixed-n tests (overstate power under statewide shocks, C057).
-- **ADR-DATA-04 — M0 Week-1 mirroring and pinned first-publication snapshots (DESIGN; E269–E275, C055–C056, C100).**
-  The at-risk series of §33.8 are mirrored locally in M0 Week 1 with `content_sha256`, `terms_sha256`, canonical URL,
-  and `RecordTime`; every M0–M4 forecast lane resolves against a hashed first-publication snapshot and logs later
-  revisions separately (FFOREST-REF-270). *Why:* federal data infrastructure is eroding now (§33.1), and both FIADB
-  (`GA_POP_EVAL` `MODIFIED_DATE` batches, C055) and Southern price series (TTPT fn. 4, LDAF −28%, C056, C100) revise
-  published values, so resolving against a live URL would score forecasts against numbers that did not exist at
-  registration (INV-P4). *Rejected:* unversioned live federal URLs in the gym loop (KILL, C056, E269, E275);
-  final-revision resolution everywhere (permitted only per lane via `FinalRevisionAtHorizon` citing a publisher policy,
-  §33.4).
-- **ADR-DATA-05 — Statutory confidentiality and the de-fuzzing ban (DESIGN; E253, E278, E282, E293–E294).**
-  `fforest-ingest` prohibits joins matching perturbed FIA coordinates to 3DEP lidar, NAIP, or parcel geometry
-  (FFOREST-REF-252); `PLT_CN`-to-TreeMap joins stay internal to `ingest/`; exported worlds emit synthetic stands under
-  `Analog-*` aliases with parcel owner PII stripped pre-staging (FFOREST-REF-265) and zero synthetic attribution to
-  real companies or real Indigenous Nations (FFOREST-REF-266, E284). *Why:* 7 U.S.C. § 2276 bars disclosure of FIA/TPO
-  data except in statistical form (E293; 16 U.S.C. § 1642(e) link is [U], OPEN-DATA-5), and public FIA coordinates are
-  perturbed 0.5–1 mi with ~20% private plots swapped (E253) specifically to prevent re-identification. *Rejected:*
-  "plot finder" joins to sharpen calibration (the statutory breach itself); exact FIA coordinates by agreement (outside
-  M0–M4; OPEN-DATA-8 decides private MVC-2).
-- **ADR-DATA-06 — Absence is not zero and observations are typed (DESIGN; E021, E255, E257, E270–E271).** Every
-  `DataSourceRecord` declares `is_observation: bool` so modelled priors (TreeMap, BIGMAP, NIDRM, FSim, NTEMS, VDYP)
-  never satisfy `Measured` claims (FFOREST-REF-256), and coverage holes emit `KnowledgeState::NotObservable` with
-  coverage masks — never 0 (FFOREST-REF-254). *Why:* coverage holes are large and expanding (2025 IDS `< 25%` CA and
-  stopped in the East, E270; GEDI stops at `51.6°N`, E271; sparse SSURGO `forprod`, E257), and coercing gaps to zero or
-  treating imputed pixels as measurements silently corrupts downstream fits. *Rejected:* zero-filling unflown extents;
-  single TreeMap pixels as stand observations (FFOREST-REF-255).
-- **ADR-DATA-07 — Oracle-lane Landbase by Month 2; `fforest-geo` off the M0 gate (DESIGN; ADJ X4 #7, ADJ X2, C097).**
-  First MVC-0 Landbases compile through an isolated external GIS lane (T3, marked `Transferred`, never gate-eligible
-  for area certification, FFOREST-REF-259; subprocess failure refuses via FFOREST-REF-553) by Month 2, staged to
-  `staging/` for mirror promotion (§30.5). MVC-0 includes 3DEP 30 m/10 m DEM terrain (P3A §13 step 6); `fforest-geo`
-  matures in `ingest/` and 3DEP lidar / 1 m DEM / CHM defer to MVC-1 (M2), with MVC-0 using a synthetic cruise obs
-  model. *Why:* the M0–M1 wedge holds 20–30 strata × 3–5 mills (`≤ 25` haul cells), while CHM requires LAS/LAZ tooling
-  (PM-3), so putting pure-Rust raster readers on M0 would stall the kernel loop on GIS plumbing. *Rejected:* pure-Rust
-  `fforest-geo` + 3DEP CHM/lidar on the M0 critical path (DOWNGRADE, H-B1-F, X4 §3.5); external pure-Rust geo crates
-  as main dependencies (H-B1-D, KILL narrowed).
-- **ADR-DATA-08 — FVS is an offline Oracle; the Rust lift is the truth member (DESIGN; C009–C010, ADJ X7 #5/#9, P3A
-  ADR-GROW-11).** FVS (US public domain, tag `2027.1.1` / `5315d09e`, App. E.6/F.1) runs strictly as a pinned Linux
-  subprocess Oracle outside every Cargo graph for fixtures and parity (P3A GATE-GROW-ORACLE-01; subprocess failure
-  refuses via FFOREST-REF-553); inside the sealed gym truth family `M-FVS-SN` (§14) is primary and
-  `FVS-SN-Surrogate@digest` enters only under KILL-GROW-LIFT. The data lane supplies pinned FVS inputs/outputs and owns
-  no growth gate. *Why:* FVS is offline-only and too slow for the gym inner loop (X4 §3.6), while the Rust lift is
-  action-responsive and deterministic under INV-P5. *Rejected:* calling FVS-SN directly in the gym hot loop (KILL,
-  X4 §3.6); promoting a surrogate as primary truth member (only via KILL-GROW-LIFT).
-- **ADR-DATA-09 — Quarantine on import and a dialect registry (DESIGN; B7 §6.7, INV-P2).** All inbound files pass
-  `ImportQuarantineRegion` in `fforest-ingest` using bounded pure-Rust parsers, a `registries/dialects.toml` row
-  fixing vendor, export version, and per column unit, basis, support, CRS and time zone (FMT-DIALECT-1),
-  `Untrusted<Text>` wrappers, and a zero-drop row-conserving `QuarantineReport` (FFOREST-REF-260, 261). *Why:*
-  external CSVs, PDFs, and partner exports are the cheapest vector for prompt injection and silent unit/log-rule
-  corruption (B7 §6.7), and explicit dialect rows make every parse reproducible and auditable. *Rejected:*
-  header-based schema/unit inference (guesses bases); parsers that skip malformed rows (silent drops).
-- **ADR-DATA-10 — Zero silent stand-ins and strict synthetic partition (DESIGN; E066).** Missing registered files
-  refuse with FFOREST-REF-267 (exit 8) and digest mismatches refuse with P2 FFOREST-REF-218 (exit 8), naming every
-  affected path; every synthetic fixture carries an unremovable `synthetic: true` bit disqualified from real-data gates
-  (FFOREST-REF-259). *Why:* `franken_mining` suffered silent stand-in fallbacks (E066) whose synthetic numbers became
-  indistinguishable from real evidence once folded into scores. *Rejected:* silent fallback to synthetic defaults;
-  removable or optional synthetic flags.
+- **ADR-DATA-01 — Enforce §33.4 tiers on import and export.** *Why:* One proprietary input can restrict a
+  whole derived artifact. The full licence union retains every attribution and isolation condition.
+  *Rejected:* TMS-derived reports (paid content); ODbL road joins (share-alike); GEE production exports
+  (platform terms); binary public/private (loses isolation); .gov heuristic (ignores third-party rights).
+- **ADR-DATA-02 — TTPT and TX FIA anchor the South; LDAF is validation-only in native units.** *Why:* TTPT's
+  reported green-ton basis serves the wedge. LDAF suppressions and restatements plus Doyle and cord bases
+  would add unsupported conversion error. *Rejected:* co-anchoring LDAF (support changes); REIT filings as
+  primary (quarter/segment aggregates cannot resolve tract prices).
+- **ADR-DATA-03 — Separate calibration by region, estimand, lane, baseline and window; cluster by release.**
+  *Why:* Shared release shocks reduce independent information. P2 §10 measures eligibility per lane, and the
+  Southern clock supports descriptive reporting until it earns a powered claim.
+  *Rejected:* pool PNW auctions with South (different population); unclustered fixed-n (overstates power).
+- **ADR-DATA-04 — Mirror Week 1 and resolve on hashed first publication (§33.8–§33.9).** *Why:* Live endpoints
+  disappear and can rewrite prior periods. A receipt lets the court reproduce exactly what was knowable at
+  registration and keep later revisions visible. *Rejected:* live fetch in gym (mutable dependency);
+  universal final revision (changes the forecast target and can inject future knowledge). A later-vintage
+  rule needs preregistered publisher policy and a fixed horizon.
+- **ADR-DATA-05 — Prohibit de-fuzzing, inversion and identifiable synthetic attribution (§33.5).** *Why:*
+  Covered FIA information has statutory restrictions and public coordinates are intentionally perturbed.
+  Fine geometry joins create linkage risk even when names are removed.
+  *Rejected:* plot finder (undoes protection); exact locations in MVC (requires separate restricted access).
+- **ADR-DATA-06 — Keep observation type and absence in the record.** *Why:* Missing survey effort can turn
+  apparent zero into biased hazard. Imputed layers can support a prior while leaving measurement claims
+  unearned. *Rejected:* zero-fill (bias); single imputed TreeMap pixel as observed (no field support).
+- **ADR-DATA-07 — Oracle Landbase by Month 2; native geo outside M0 exit.** *Why:* Geometry is an ingest
+  cost and need not stall the kernel loop. A hashed external conversion can exercise the interface while
+  its Transferred class remains ineligible for certification. *Rejected:* early Rust lidar/CHM (blocks M0);
+  geo deps in main (couples the serving graph).
+- **ADR-DATA-08 — FVS runs offline; admitted M-FVS-SN is the gym member (§14).** *Why:* A pinned external
+  Oracle can check parity without adding mutable state to each action. The Rust member keeps action response
+  and determinism under the gym contract. *Rejected:* online FVS (hot-loop coupling); default surrogate
+  (must earn the KILL-GROW-LIFT regime and parity).
+- **ADR-DATA-09 — Quarantine every inbound file against FMT-DIALECT-1.** *Why:* Schema guessing can silently
+  change a reporting basis. Untrusted text and row reconciliation keep parser output reviewable before
+  claims. *Rejected:* infer from headings (ambiguous units); drop bad rows (changes support).
+- **ADR-DATA-10 — Refuse missing or tampered inputs; bind synthetic lineage (267/218/259).** *Why:* A stand-in
+  otherwise appears indistinguishable in downstream scores. A monotone inherited synthetic bit makes that
+  provenance visible in every gate. *Rejected:* silent fallback (false proof); optional bit (easy laundering).
 
```

### 15. Make platform fixtures executable and fail closed

The closure implementation needs bounded promotion and cancellation. Golden readers validate structure, whereas a mirror must run the real candidate through that reader plus provenance and authority checks. Read-only sidecar entry stays a process boundary even if its dependencies later converge. This also removes a circular FA admission dependency and an unmeasurable requirement to close a release based on current tools.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -116,9 +116,8 @@
 
-Files cross as FMT-CAS-1 objects. Producers (`fforest data corpus build`, the Landbase compiler, the worker) may run as
-the agent and write `staging/<format-id>/<blake3>/`. Only `fforest data exchange promote`, run by the mirror role (P5B
-INV-DATA-9), writes `exchange/`: it re-derives the digest (P2 218), runs the format's golden reader, checks every
-input is pinned (`MirrorReceipt`, CardPin or FF-SIM-00; else 518) and refuses an unlisted format (522). Main reads
-only `exchange/`, re-deriving digests on open; the caller records pipe bytes to CAS. Nothing else crosses (`xtask
-check-crossings`). Cost: four workspaces, three toolchains; once fsqlite and fastmcp release on 0.7.x, only the
-worker closure remains (B1 §4).
+Exchange files are FMT-CAS-1. Producers stage by format and root digest. Under the mirror principal (304 if
+unauthorized), open regular staged files no-follow inside that root; verify exact CAS and payload digests (218),
+format is listed (522), and pinned transitive ancestry, terms and caller authority (518/251/253/264).
+Validate the actual bytes with the format reader; atomically install the same bytes under content identity.
+Existing identical bytes return the receipt. Refusal leaves exchange unchanged. Main rechecks digests on
+open. Pipe exchanges retain exact bytes in CAS. Converging runtime ids does not authorize collapsing processes.
 
@@ -150,3 +149,3 @@
 |---|---|---|---|
-| TOML registries | own subset: tables, arrays of tables, inline arrays, basic and literal strings, integers, finite floats, booleans; dates as RFC 3339 strings; else 527 RegistryOutsideSubset | `fforest-core::registry` | every registry file round-trips; toml-test's in-subset cases pass as labelled (FF-ORA [U: release]) |
+| TOML registries | UTF-8 single-line basic/literal strings, dotted bare keys, tables, arrays of tables and arrays, decimal integers/finite floats and booleans; ISO dates quoted. Parse `#` outside strings as comments; reject duplicate keys/tables and array-table collisions. Inline tables, multiline strings, dates and infinities → 527. | `fforest-core::registry` | `registry_minimal.toml` and separate malformed fixtures; parse/re-encode preserves values |
 | SHA-256 for external bytes (P2 ADR-LEDGER-02) | own code, not an edit of L-01 | `fforest-core::sha256` | FIPS 180-4 vectors; 10⁴ inputs vs Oracle `shasum` |
@@ -236,14 +235,15 @@
   ingest's FF-ORA runners, `fforest-fa-bridge`, `fforest-mcp`'s CLI dispatch, `fforest-verify::testpit`, `xtask`.
-- **INV-CX-2.** Kernels take `KernelCtl` and nothing else from the runtime; `determinism` picks the math path (at
-  or above the kernel's `kernels.toml` row, P2 220). Budget exhaustion or cancellation returns `RuntimeRefusal` with
-  the finished replicates (exit 4), never a silent truncation. Stream keys are P2 §12's.
-- **INV-CX-3.** One region task per Monte Carlo replicate or spatial tile; synchronous struct-of-arrays inside;
-  reductions in fixed replicate order. DERIVATION (inputs ASSUMED, FS-1: 2,500 stands × 30 years × 100 replicates =
-  7.5M stand-years; spawn + join 4.4–10.7 µs p50 on 4 workers, E113): a task per stand-year costs 7.5M × 4.4–10.7 µs =
-  33–80 s of spawn overhead and an unordered result; a task per replicate costs 100 × ≤ 10.7 µs ≈ 1.1 ms.
-- **INV-CX-4.** No forestry crate names `franken_kernel::Cx` (`franken_kernel/src/lib.rs:528`) or `fs_exec::Cx`.
-  `fsqlite_types::cx::Cx` stays in ingest, behind `fsqlite::blocking` (a current-thread runtime owned by the caller,
-  `frankensqlite/crates/fsqlite/src/blocking.rs:14–17`).
-- **INV-CX-5.** LabRuntime tests cover protocols (cancel mid-replicate, region quiescence, checkpoint commit,
-  supervisor restart), not compute; compute determinism is tested by replay digests (INV-P5; §12).
+- **INV-CX-2.** Derive each replicate stream under §12 from the root and dense replicate id. Charge each work
+  unit before starting it; on zero budget or cancelled probe stop at that boundary. Publish a vector only when
+  all replicates finish. On failure, join all children and return finished replicate ids sorted, plus the lowest
+  failing id's kernel refusal or the cancel/budget result (exit 4). Invalid plans refuse via the §12 seed/budget
+  checks before spawn.
+- **INV-CX-3.** One region task per replicate or tile; fixed key order for reductions. At 7.5M stand-years,
+  extrapolating E113's historical 4.4–10.7 µs/task gives 33–80 s vs ≤1.1 ms for 100 tasks (DERIVATION,
+  `r3_partv_numbers.py`; E113 medians, not a production timing prediction).
+- **INV-CX-4.** Never name any sibling Cx other than asupersync inside runtime. fsqlite's blocking module owns
+  its current-thread runtime (`v0.5.1:crates/fsqlite/src/blocking.rs:14–17`).
+- **INV-CX-5.** LabRuntime seeds 0–999: cancel mid-unit, close to quiescence, interrupt before/after checkpoint
+  publish, restart supervisor. Assert 0 task leaks, no uncommitted head, last committed head recovered;
+  compute replay is tested under §12.
 
@@ -309,3 +309,3 @@
 | GATE-SUB-02 | quarterly drift record | quarter k (months [3(k−1), 3k) after M0 start) has a record dated in it; its `probe` digest re-derives at the same revisions; each `SiblingMove` has a decision and reason; a `RePin` cites GATE-SUB-01, -LIFT-01, -CARD-01a records at the new pin | quarterly from M0 |
-| GATE-INT-FSQL-02 | `fsqlite::blocking` reads the mirrored TX and LA FIADB SQLite and one GeoPackage | per table, row count and canonical row hash equal a pinned `sqlite3` export [U: version]; per state file ≤ 30 min, ≤ 8 GiB peak RSS (ASSUMED; size in the `MirrorReceipt`) | M0 |
+| GATE-INT-FSQL-02 | fsqlite v0.5.1 vs FF-ORA sqlite3 pinned at admission | For each named table select declared columns, encode null/integer/float/text/blob with disjoint tags, canonical bytes and type-length framing; sort row bytes including duplicates, then hash and count. Equal hashes/counts on TX, LA and one GPKG; each state ≤30 min/8 GiB. Truncated DB or timeout refuses 553. Without the Oracle pin the gate is Pending. | M0 |
 | GATE-INT-FSQL-01 | ingest joins main | crates.io fsqlite on asupersync ^0.7, or an admitted git-rev row at or after `2fd94f0f7`, and GATE-SUB-01 still shows 1 id | any time |
@@ -320,7 +320,6 @@
 - **KILL-SUB-RUNTIME.** BET-B1-2 fires. Fallback: that crate moves behind a process boundary (Worker posture).
-- **KILL-SUB-FSQL.** GATE-INT-FSQL-02 fails, or breaches its budget on two runs. Fallback: an Oracle tool converts
-  those sources to CSV/NDJSON outside every Cargo graph, hashed, `Transferred` (C005/C006 b).
-- **KILL-SUB-CLOSURES.** By M2, a crossing the INV-SUB-1 table lacks, or CI wall time for all four workspaces > 2×
-  main's alone (median of the last 20 PR runs; B1 §4). Fallback: fold each closure whose cause has resolved into
-  main by a release on asupersync ^0.7 or an admitted git-rev row (a `[patch]` cannot, C004).
+- **KILL-SUB-FSQL.** Parity mismatch or twice over budget → pinned Oracle export to CSV/NDJSON, `Transferred`.
+- **KILL-SUB-CLOSURES.** At M2, an unlisted needed crossing or median all-closure/main CI time >2 over 20
+  same-revision PR pairs warrants reviewing an explicit artifact or merging an eligible graph. Until then
+  522 continues to enforce the crossing table. Missing paired samples leave the performance trigger pending.
 
```

### 16. Add deterministic outcomes to the data gates and kill drills

The current plan claims zero false passes from a fixture set. It also treats all Transferred imports alike even though the Oracle Landbase is a valid curriculum input. Define embargoed transitive revocation and a staged switch when the price anchor is lost. The live score gate remains separate from denominator coverage.

```diff
--- a/planning/reviews/R3_inputs/R3_PartV.md
+++ b/planning/reviews/R3_inputs/R3_PartV.md
@@ -992,7 +992,8 @@
   §28.11); `T4Banned` is absorbing (G-DATA-LIC).
-- **INV-DATA-2.** No FIA de-fuzzing (7 U.S.C. § 2276; `PLT_CN` to `< 1 km` raster/lidar/NAIP/parcel) or unstripped
-  parcel PII escapes `ImportQuarantineRegion` (G-DATA-CONF; E253, E282, E293). **Residual PII scan:** the dialect names
-  owner and address columns; quarantine holds their raw tokens (`≥ 3` characters, case-folded) in memory only (never
-  persisted), blanks those columns, then counts dictionary tokens in every emitted text field as `pii_tokens_detected`
-  (`> 0` → FFOREST-REF-265).
+- **INV-DATA-2.** Reject any recovery join from FIA plot ids/perturbed positions to fine external locations
+  (252); enforce P2 120 separately for general resolution. Every protected source has restricted raw custody.
+  Strip dialect-tagged identifier, owner and location fields before staging. Scan normalized emitted text and
+  aliases against the private dictionary of exact multiword names and registered ids, plus standalone
+  address/coordinate fields; preserve only hit counts and redacted row ids. Uncertain matches hold staging.
+  Parcel residue → 265, real-entity disclosure → 266; neither envelope includes protected tokens.
 - **INV-DATA-3.** Every T2 export carries FMT-NOTICE-1; every mirror entry records `content_sha256` and `terms_sha256`
@@ -1023,5 +1024,5 @@
 | G-DATA-OBS | Treating TreeMap pixel, FSim, NIDRM, or VDYP output as `Measured` observation or single-pixel truth | Refuse (FFOREST-REF-255 / 256, exit 3) |
-| G-DATA-VINT | Summing FIADB tree rows across `EVALID`s, resolving or fitting `FiaPairCorpus` against an unpinned snapshot, or conflicting with `OutcomeVintageRule` | Refuse (FFOREST-REF-257, exit 3; 258 / 270, exit 6) |
+| G-DATA-VINT | Missing or cross-group EVALID, unpinned snapshot, conflicting release rule, or mixed NSVB editions | 257 for EVALID, 258 for missing pin, 270 for conflict, P2 113 for incompatible editions |
 | G-DATA-SYNTH | Submitting a `synthetic: true` corpus or oracle-lane `Transferred` Landbase to a real-data reconciliation or area-certification gate | Refuse (FFOREST-REF-259, exit 8) |
-| G-DATA-QUAR | Unregistered dialect column, `rows_dropped > 0`, or violated row-conservation identity (unit/log-rule pooling belongs to P2 105/106) | Refuse (FFOREST-REF-260, exit 3; 261, exit 8) |
+| G-DATA-QUAR | Unregistered dialect column, dropped rows or row-conservation mismatch (105/106 for basis pooling) | Refuse with 260 (exit 3) or 261 (exit 8); `quarantine_one_each` has one emitted, one Redacted and one NotObservable row; planted loss returns 261 |
 
@@ -1037,3 +1038,3 @@
 | FFOREST-REF-252 | `StatutoryConfidentialityJoin` | 7 | FIA de-fuzz (`PLT_CN` to 3DEP/NAIP/parcel/pixel), TPO mill inversion, or NWOS microdata (7 U.S.C. § 2276). Non-recovery sub-radius joins are P2 120. | null / aggregate to analog stand or county; drop `PLT_CN` join |
-| FFOREST-REF-253 | `MissingAttributionOrTermsHash` | 7 | T2 export lacks FMT-NOTICE-1 attribution/change notice, or ingest lacks `terms_sha256`. | `fforest data notice --corpus <id>` / attach notice & snapshot terms URL |
+| FFOREST-REF-253 | MissingAttributionOrTermsHash | 7 | Missing terms digest or missing/stale verified T2 NOTICE for export. | `fforest data notice --corpus <id>` / retain terms snapshot |
 | FFOREST-REF-254 | `AbsenceCoercedToZero` | 3 | Unflown IDS extent, GEDI `> 51.6°N`, missing SSURGO `forprod`, or LDAF `*` coerced to 0. | `fforest data corpus audit --manifest <p> --check-gaps` / emit `NotObservable`/`Redacted` with mask |
@@ -1184,9 +1185,9 @@
 |---|---|---|---|---|
-| GATE-DATA-01 | Gate (Compliance) | 0 `T4Banned` ingests; 0 unattributed T2 exports; 0 `PLT_CN`-to-pixel joins, parcel PII tokens, or real-entity hits (266); 100% pass on planted negative controls (seeded TMS row, seeded PII token, planted real mill name, unflown IDS coerced to 0, missing FMT-NOTICE-1, row-conservation break 261, 1-byte file flip triggering P2 FFOREST-REF-218). Deterministic (0% false pass). | Blocks M0 exit until 100% clean. | M0 (every PR) |
-| GATE-DATA-02 | Gate (Provenance) | 100% of M0 Week-1 at-risk federal sources mirrored by `fforest-mirror` with verified `content_sha256`, `terms_sha256`, `vintage_tag`, and zero silent stand-ins (`--perturb-check`: FFOREST-REF-267 / P2 218). Deterministic. | Blocks M0 calibration start. | M0 Week 2 |
-| GATE-DATA-03 | Gate (Corpus) | MVC-0 compiles to `staging/` and promotes cleanly via `fforest-mirror` with `rows_dropped == 0` (row-conserving, 261), `EVALID` checks passing, `OutcomeVintageRule` bound, `AnalogMillUniverse` passing step-4 conservation (271) and step-6 known answer, every M0–M1 consumer's source present (incl. 3DEP DEM, FIADB TX/LA/MS/AL, ECOMAP 2007, TIGER/Line, EIA diesel), and oracle-lane Landbase compiled (0 FFOREST-REF-553, ADJ X4 #7). FVS parity is P3A GATE-GROW-ORACLE-01. | Fix failing source, dialect, or container hash; never substitute. | Landbase: month 2 (inside M0). Full MVC-0: M1 (month 6). |
-| GATE-DATA-04 | Gate (Resolution supply) | Every MVC-0/1 resolver source captured on its cadence by `fforest-mirror` with hashed first-publication snapshots (C056) and external anchor; 0 cross-domain pools (FFOREST-REF-262); missed releases logged (FFOREST-REF-268). Power thresholds and eligibility are P2's (G-FCST-3, GATE-FCST-03, anytime-valid `n_req`). | Any lane below `n_req` stays `Uncalibrated` (P2 226). | M2 (month 12) / M4 (month 24) |
-| KILL-DATA-01 | Kill (ADJ X4 #9) | TX planted loblolly (`STDORGCD=1`, `FORTYPCD=161`) fails OPEN-DATA-1 (`< 20` counties or `< 200` valid remeasured plot pairs), OR **TTPT** suspends or suppresses `> 50%` cells for 2 consecutive bimonthly issues (re-keyed on TTPT alone; LDAF cannot kill the wedge). | Primary fallback: **East-Texas-only** (drop W. LA). If TX planted FIA itself fails OPEN-DATA-1: fit growth on **pooled Gulf South planted loblolly** (`TX,LA,MS,AL` FIADB, already mirrored), keep TTPT as price anchor, and tag claims `Transferred`. Any region-class change goes to the lead. | M0 week 3 / M1 |
-| KILL-DATA-02 | Kill (Erosion) | USFS restructuring (E269) halts FIADB releases or stretches state publication lag beyond 24 mo across `>= 3` wedge states (OPEN-DATA-7). | Freeze mirrored M0 FIADB snapshots as baseline; switch FIA plot lane to availability-time cohorts + archived panel cross-validation; cap growth claims at `ModelledUncalibrated` beyond frozen vintage. | M2 (month 12) |
-| KILL-DATA-03 | Kill (Legal) | Post-ingest licence change reclassifies a T1/T2 source to T4, or a confidentiality audit detects a re-identification vector in any published world. | Immediately quarantine and tombstone affected `DataSourceRecord`; scrub derived exports; fall back to anonymized marginal-matched synthetic world generator. | Continuous |
+| GATE-DATA-01 | Compliance | All planted controls return their specific §33.6 refusals. Real guarded lanes record zero admitted T4, missing notices, prohibited joins or protected-text hits. | Hold M0 exit if any check fails. | M0 / PR |
+| GATE-DATA-02 | Capture | Every §33.8 manifest entry verified at Week 2; missing → 267, tampered → 218, fetch failure → 268. Record pending sources and affected fits. | Hold dependent calibration. | M0 Week 2 |
+| GATE-DATA-03 | Corpus | Timely hashed Oracle Landbase is Transferred (FFOREST-REF-553 on conversion error); MVC-0 promotes with each required source, 0 row loss, EVALID/vintage isolation, §33.8 mill KAT and mask coverage. References §14 FVS parity. | Use Landbase for trial replay; certification remains held (259). | Month 2 Landbase, M1 MVC-0 |
+| GATE-DATA-04 | Supply | Report due/captured/missing/revised by lane; each first issue verified/witnessed before scoring. Planted cross-pool → 262; weak lane → P2 226. | Missing and underpowered lanes retain frozen roster. | M2/M4 |
+| KILL-DATA-01 | Wedge | <20 TX counties or <200 valid 2015–2025 remeasured pairs (OPEN-DATA-1); or TTPT suspended or >50% of registered cells Redacted in each of two expected consecutive issues. | Where only LA fails, East TX; where TX inventory fails, pooled Gulf South growth as Transferred. When TTPT fails, keep frozen prices for Replay and mark current prices Indeterminate; no LDAF substitution. | M0/M1 and on release |
+| KILL-DATA-02 | Erosion | Official halt, or age since last required publication >24 mo in ≥3 registered states. | Freeze vintage; availability-time only and ModelledUncalibrated beyond it. | M2+ |
+| KILL-DATA-03 | Revocation | Excluded terms or evidence of a protected linkage. | Immediately block source and reverse dependency closure by digest; append tombstones and withdraw served exports, retain restricted receipts, then rebuild from eligible inputs. | Continuous |
 
@@ -1196,6 +1197,3 @@
     fail).
-  - **BET-DATA-2** (M2/M4, months 12–24): High-count public resolvers (pooled multi-state FIA remeasured plot panels and
-    WA DNR/BCTS auctions at `≈ 290/yr`) achieve powered real-world prospective resolution inside 24 months while
-    Southern stumpage (TTPT) operates honestly as a descriptive/coverage monitor without laundering regions
-    (*Falsifier:* KILL-DATA-02 or `< 100` resolved auctions/plots per active lane).
+  - **BET-DATA-2** (M2/M4): Each eligible FIA and auction lane earns P2’s registered power gate inside 24 months. TTPT stays descriptive. Falsify on KILL-DATA-02 or any claimed lane short of its registered power/observation roster.
 - **Pre-mortem hooks (definitions in P6 §38.1):** PM-4 (federal data erosion, paywall laundering, or 7 U.S.C. § 2276
@@ -1228,5 +1226,3 @@
   coordinates remain perturbed/swapped (E253).
-- **No powered Southern stumpage calibration inside 24 months.** TTPT and LDAF cannot certify small skill margins
-  within program time (C059, C099, ADJ X4 #2); real-world skill gates inside 24 months apply strictly to pooled FIA
-  remeasured plot panels and PNW/BC public auctions.
+- **Prospective claims.** TTPT and LDAF stay descriptive in the planned window. Other lanes must meet P2's preregistered eligibility and frozen roster.
 - **No zero-from-absence and no L4 from open data alone.** Missing coverage is `NotObservable` (E270–E271); L4
```

## ADR sweep

ADRs checked 35/35; beads checked 119/119

The ADR selector includes every decision definition in §30–§34, including the unbulleted ADR-UA-01. Only ADR-DATA-04 was near the prose bar as written, and its live-URL rejection needed an explicit failure mode. The table is the defect ledger. Copy-ready fixes are in the indexed diffs.

| ADR | Gap and fix | Change |
|---|---|---:|
| ADR-SUB-01 | One reason sentence and an implicit patch rejection. Explain incompatible ranges and posture ownership. | 11 |
| ADR-SUB-02 | Actual rationale, incomplete rejections. Explain why the old patch, stable compiler and second id fail. | 11 |
| ADR-SUB-03 | Compressed cause. Explain the isolation and what blanket conversion would lose. | 11 |
| ADR-SUB-04 | One rationale and opaque general link rejection. Explain per-pin cost and link/CLI failure modes. | 11 |
| ADR-SUB-05 | One rationale and a bare wait option. Explain the serving boundary and M2 delay. | 11 |
| ADR-SUB-06 | One rationale and cross-references as rejections. Explain two books, runtime coupling and daemon recovery. | 11 |
| ADR-SUB-07 | One rationale, two unreasoned rejections. Explain graph reproducibility and fallback. | 11 |
| ADR-SUB-08 | One explanation and a bare competing-ledger rejection. State schema conflict. | 11 |
| ADR-SUB-09 | One rationale and assumed conservative interpretation. Tie the publication hold to targets and reason each rejection. | 11 |
| ADR-SUB-10 | One rationale and opaque runtime rejection. Explain constrained inputs and scheduling overhead. | 11 |
| ADR-SCOPE-01 | Real rationale but bare alternatives. Explain premature contract and integration work. | 12 |
| ADR-SCOPE-02 | Has a Why. Give each alternative its own reason and make reservation and WIP tests consistent. | 12 |
| ADR-SCOPE-03 | One historical sentence, implicit alternative causes. State the distinction between review size and closure. | 12 |
| ADR-SCOPE-04 | One rationale and a bare README rejection. Explain machine-checked coverage. | 12 |
| ADR-LIFT-01 | One rationale and external link rejection. Explain provenance and import costs. | 12 |
| ADR-LIFT-02 | One rationale overstates the observed domain failure. Describe canopy-specific admission and explain both rejections. | 12 |
| ADR-LIFT-03 | One rationale and implicit rejections. Explain coupling and the durable claim schema. | 12 |
| ADR-FSIM-01 | One rationale. Explain existing consumer reuse and why both upstream alternatives are unsuitable. | 13 |
| ADR-FSIM-02 | One rationale. Explain separate runtime-independent parsing and why a linked reader hurts it. | 13 |
| ADR-FSIM-03 | One rationale and bare alternative. Explain downstream ownership and twin compatibility. | 13 |
| ADR-FSIM-04 | One rationale and external rejection only. Explain missing forestry measurand/consumer regime. | 13 |
| ADR-FSIM-05 | One rationale and vague validation ceiling. Explain held-out simulation discrepancy and hot-loop cost. | 13 |
| ADR-FSIM-06 | Compressed build argument. Explain the qualification trigger and why both early and permanent decisions fail. | 13 |
| ADR-DATA-01 | One compound rationale and hostname citation only. Explain input-taint and per-alternative restrictions. | 14 |
| ADR-DATA-02 | One long rationale and bare LDAF rejection. Separate missingness, vintages and unit support. | 14 |
| ADR-DATA-03 | One dense rationale. Explain dependence and defend both rejections. | 14 |
| ADR-DATA-04 | Minor polish. Cite mutable endpoints as a specific failure and distinguish preregistered horizon rules. | 14 |
| ADR-DATA-05 | One rationale and unresolved statutory cite. Explain linkage risk and exact-coordinate limits. | 14 |
| ADR-DATA-06 | One rationale and bare zero-fill rejection. Explain bias and support. | 14 |
| ADR-DATA-07 | One assumption-heavy sentence. Explain schedule isolation and class ceiling. | 14 |
| ADR-DATA-08 | One rationale, surrogate rejection is a pointer. Explain parity and consumer fit. | 14 |
| ADR-DATA-09 | One rationale. Explain how quarantine and row conservation protect comparability. | 14 |
| ADR-DATA-10 | One rationale and bare rejections. Explain silent synthetic lineage failure. | 14 |
| ADR-FA-05 | One Why sentence tied to mutable status. Explain pinned behavior and reproducible qualification. | 6 |
| ADR-UA-01 | One sentence, bare rejections. Explain fallback scheduling and maintainer ownership. | 6 |

## Bead sweep

Scope is every distinct title/done_when citing §30–§34 or Appendix E/F, plus requested BD-052. A row may be in scope via a consuming clause. The whole current TSV was read. Several rows were already fixed after the validation sample: BD-090 and BD-420 use `ResolverSourceSpec`, BD-431 lists the live verbs, BD-432 calls WP-08, and BD-006/449 already carry 539. The changes below cover their remaining gaps. Bead text is for the integrator. For compound checks use the named section and fixture to stay within 800 characters.

<!-- BEAD-SWEEP -->
| Bead(s) | Plan or closure gap | Copy-ready acceptance adjustment or route |
|---|---|---|
| BD-004/020 | Slot reserved vs ceiling; capability and lift planted codes omitted. | At M1 unapproved slot 12 and any 13th → 523; signed slot 12 passes. Post-M1 ninth active crate emits a warning and exits 0. Use each §30.11/§31.10 planted refusal, including 515/517/516/518/269/522/524/519. |
| BD-005/024 | Imports-only lint misses qualified calls, role-invalid paths and S0 cycles. | Test a qualified back-edge, alias/reexport and Cargo cycle; each returns 524. Clean graph has zero findings. |
| BD-006/092 | Rangewide promises include retired IDs; item 539 already included. | Round-trip the canonical enumerated rows in §§30.9/32.11/33.6 and App. I; reject duplicate/live-tombstone collision or exit 1. Owner §25 supplies 504–513. |
| BD-010/019/027 | Multi-posture rows and append-only/captured-ref rules implicit. | FMT-STACK-1 golden includes all postures and no fabricated CAS proof. A moved tag creates RetargetedTag with both immutable refs, duplicate quarter/probe preserves record, and each candidate has an explicit hold/admit outcome. |
| BD-011/013/072/077 | Check only some closures and assume a feature selection from a manifest. | Verify all workspace ids including worker, runtime origin and post-unification HTTP/process/nightly capability inventory; plant a forbidden unified feature (518) and fsqlite second id (515). Preserve protocol and 1/4-thread goldens. |
| BD-014/015/106 | Counts and inference from repository licence text overstate artifact evidence. | Assert no surplus or unproven skip, and hold packages missing documented distribution text until the pinned artifact and tag are reconciled. Empty target list → 269 on release; internal M0 can exit. |
| BD-016/117 | Mill crossing absent; promotion proof uses only corpus. | Promote both valid corpus and mill goldens, read canonical roots in main, and plant altered bytes 218, unlisted 522, wrong source pin 518, wrong role 304; each refusal preserves exchange. |
| BD-017/440/441/442/443/444/445/446/188 | Some lift checks verify just the recorded origin blob, and exact edits/ranges are incomplete in prose. | Origin replay plus exact source transform and target byte comparison. Use L-04 both det imports, L-05 adapter fixtures and §31.7's defined denominators. Keep differentiated qualifications for rekeyed Owen versus unscrambled equality. |
| BD-018/021 | Activities and logging do not identify per-verb behavior or what stops CI. | Substrate e2e asserts status pin, drift NoOp receipt, lift golden result and scope/contract result, plus 519/523/525. Required CI checks run ordered and planted failures produce the expected nonzero overall status. |
| BD-028 | Grammar and fixtures only named broadly. | Use §30.6's TSV/TOML subset grammar and minimal deterministic clean and negative fixtures. Round-trip quoted date and arrays-of-tables, reject each excluded form with 527. |
| BD-041/073/074/075/076 | One cancellation boundary and reproducible seed/counter expectations need explicit mapping. | Run §30.8 cancellation/checkpoint fixture with sorted completed ids. Missing partial outputs, current scope leaks and the provisional-replay mismatch are distinct checks. Report observed p50 as measurement. |
| BD-052/090/108/303 | Upper-layer Label types, DTO fields and empty grade contract missing. | Assert the §33.7 provenance fold in BD-303 with BD-090 providing the S0 DTO; BD-052 checks empty grade false, six literal false flags (true → 233) and G-NOCLAIM control 491. Use canonical §11.4 flag spellings rather than lineage X6:75. |
| BD-091/113 | Fsqlite candidate status and the parity encoding underdefined. | Require exact tagged graph; use §30.11 typed row hashes and count, budget and truncation fixtures. Leave parity Pending before sqlite3 pin and fixture. |
| BD-093/094/095/096/097 | Tier-set payload losses, leak code mismatch, and dialect basis refusal mismatch. | Fold ACL, synthetic and licence provenance through T2+T3. Missing notice → 253, protected join → 252, parcel PII → 265, planted identity → 266, OCAP → 410. Missing dialect → 260, row loss → 261, incompatible quantity basis → P2 105/106. |
| BD-098/100/110 | Retired codes and 258/270 conflation. | Missing 267, tampered 218, fetch failed 268, unpinned 258, conflicting vintage 270, mixed EVALID 257, NSVB edition mismatch 113. Verify no fallback. |
| BD-099/101/102/103/104/114/115 | Raw capture and typed mirror gates are conflated; Week-1 source sets overlap. | Tie every declared entrance to §33.8 manifest; distinguish pending from captured per exact release. Keep initial capture separate from pinned queries and terms checks. Verify TTPT only with its official series, use direct BLS/Census plus separate FRED cross-check. |
| BD-105/199 | S0 cycle, off-table format, missing Redacted path and invalid residual negative. | §33.8 fixture covers typed promotion, same-basis receipt totals, Redacted county plus state cap, removed allocation and identity leak. Main projects S0 DTOs and keeps economic capacity absent until M2; stress reports use the proper admitted basis. |
| BD-107/109/111/112 | Missing private bind/ancestry, invented gate assurance, duplicated FVS gate and loose kill actions. | Assert promoted roots and private partition custody; use §33.10 planted outcomes and own FVS gate by reference. Test exact TTPT consecutive-issue threshold, FIA halt/three-state threshold and transitive withdrawal with no protected payload leak. |
| BD-160 | Misnamed ask. | UA-FSIM-13. Keep geometry keys and the above-10 Philox fallback. |
| BD-210/215/336/374/405 | Cross-part consumers: regime/allowlist, unresolved refusal and measured outcome gaps. | G-WOOD gate owns unauthorized offer code (§17); scope reports pre/post digest equality. Bench reports zero Landbase dependency and fixed table result. Kiln reports 535 with empirical fallback and 176 for unadmitted surface. MCP adapter includes signed authority rejection and keeps wire/class boundary. |
| BD-281/420/422/431 | Capture transaction owns no ledger; snapshot and revision/outage receipts stale. | Publish FMT-SNAP-1 and append in main with timestamp/role verification. Use release identity and exact digest with dedup, missing 258, outage 268 and revision 270. Directory and test show ingest has no ledger path. Agent command → 304. |
| BD-421/423/435 | 263 is retired; external arithmetic and magic count do not define eligibility. | Use P2 226 and 262. P2 owns Kish, power and named numeric goldens. Underpowered campaign emits Uncalibrated and preserves frozen roster. |
| BD-424/425 | Wrong currency for BCTS and little typed resolution evidence. | Preserve WA USD/native log rule and BCTS CAD/m³, no-bid distinct from publication absence. One awarded, no-bid, withdrawn and unpublished case obey P2 AuctionOutcome, LossSpan and published vintage fixture. |
| BD-426/427/428/429/430 | Exact schedule and eligibility stale or only activity. | Resolve approved FIA slots by source availability and approved episode, not plot publication alone; TTPT descriptive, LDAF Redacted native values and revision, BLS/Census first-release direct, trade descriptive, unflown IDS NotObservable; fixed gate denominator in each fixture. |
| BD-432 | WP-08 delegation and scoring enum already fixed. Missing no-rescore/idempotence, conservative missing and receipt. | `campaign_two_blocks` gives 0 then 1; duplicate digest/revision preserves two updates, missing slot stays in first denominator, 231/256 plant refuses. Emit matched snapshot/resolution/score references. |
| BD-433/434/436 | Counts, alert threshold and accounting of missed cohorts can be read as evidence of skill. | Cohort manifest enumerates due/admitted/missing by lane with externally bounded registrations and baselines. Keep PM-6 threshold in §38 and no promotion while P2 gate is underpowered; include AuctionOutcome/void/no-sale in the report. |
| BD-022/448/449/450/451/453/458/459/460 | Versioned grammar, extra EMC bundle, basis and fixture precision; references to unimplemented pack v9. | §32.5 reader passes 35 species and one EMC; two GTR-190 Basic 0.55; one dry-basis Sitka law row; missing basis 531, spatial 538 and malformed 539. Check arithmetic at full precision and distinguish the upstream proposal from M0 parsing. |
| BD-452/454/455/456/457/461/462/468 | A proposal draft and upstream reply/landing get treated as closure prerequisites. | Require bytes, independently read source page/fixture, local twin and Drafted status for each. Record Sent only after authorized handoff. M2/M3 can carry pending law and licence evidence with the stated fallback. Add ask UA-FA-9 to BD-454. |
| BD-463/464/465/466 | Worker export proof, wire framing, unit types, fit limits and fallback provenance are underspecified. | Pin all three exported revs with a --locked receipt. `surface_2x2` succeeds, invalid category and off-domain 533, invalid payload 218, valid foreign pin 534. Gate worker successes and fallback empirical receipts separately. |
| BD-485/487 | Sovereign and field coverage mainly correct. Dialect inheritance and scoped fields need one home. | Route vendor/version into FMT-DIALECT-1 and §24 references. In-scope receipt carries no protected body; no token → 410, prohibited synthetic identity → 266. |
| BD-502/508/527/529 | Old FA case treats pre-Sent kills as Unknown, uses generic evidence cap and implies native CAD. | §34.3 cases 1–13 by pin. Require signed/compiler boundary, native review, compact key, typed 507, definitive no-publish vs 506 hold, positive read-only lookup and admitted Adjusting. Stub/local CAD evidence gives Pending; two independently failed pins trigger fallback. |
<!-- END-BEAD-SWEEP -->

Other scoped beads with no independent Part V text change after checking their referenced contracts: BD-001, BD-003, BD-012, BD-126, BD-130, BD-447.

Scope IDs (ordered by current TSV): BD-001 BD-003 BD-004 BD-005 BD-006 BD-010 BD-011 BD-012 BD-013 BD-014 BD-015 BD-016 BD-017 BD-018 BD-019 BD-020 BD-021 BD-022 BD-024 BD-027 BD-028 BD-041 BD-052 BD-072 BD-073 BD-074 BD-075 BD-076 BD-077 BD-090 BD-091 BD-092 BD-093 BD-094 BD-095 BD-096 BD-097 BD-098 BD-099 BD-100 BD-101 BD-102 BD-103 BD-104 BD-105 BD-106 BD-107 BD-108 BD-109 BD-110 BD-111 BD-112 BD-113 BD-114 BD-115 BD-117 BD-126 BD-130 BD-160 BD-188 BD-199 BD-210 BD-215 BD-281 BD-303 BD-336 BD-374 BD-405 BD-420 BD-421 BD-422 BD-423 BD-424 BD-425 BD-426 BD-427 BD-428 BD-429 BD-430 BD-431 BD-432 BD-433 BD-434 BD-435 BD-436 BD-440 BD-441 BD-442 BD-443 BD-444 BD-445 BD-446 BD-447 BD-448 BD-449 BD-450 BD-451 BD-452 BD-453 BD-454 BD-455 BD-456 BD-457 BD-458 BD-459 BD-460 BD-461 BD-462 BD-463 BD-464 BD-465 BD-466 BD-468 BD-485 BD-487 BD-502 BD-508 BD-527 BD-529.

## Sibling source audit

The reads were from named git objects. Package archives, Cargo feature resolution, binaries, external oracle availability and reproducible builds are separate admission receipts. The Part V corrections retain historical evidence with its old time and do not move any prescribed pin. Repository sources were queried via revision-scoped `git show`, `git grep`, `git ls-tree` and ref queries.

| Claims | Pinned object evidence and disposition |
|---|---|
| §30 asupersync tag/toolchain, feature defaults, compatibility, LabRuntime | `asupersync@v0.7.0` = `d6364ac476b`, Cargo.toml:24/26/143/196–199, toolchain and CHANGELOG:121–138. Slim selects runtime-core/native-runtime; graph feature unification still governs HTTP and process. Nine lost unwind traits and the no-removal claim are changelog findings. `9c64d5d89:README.md:354–363,489–495,549,1223–1233` confirms the documented oracle subset, exploration caveat and historical timing on `791a2e356`. Ref read saw `22b64e6283`; do not rename the evidence tip HEAD. |
| §30 SQLite, NetworkX, SciPy and MCP | `frankensqlite@v0.5.1` = `545c4ebfd8`, Cargo.toml:216 and lock at 0.6.2; `2fd94f0f7`, `9433883bb` manifests say 0.7.0. Blocking docs at :14–17. `franken_networkx@v0.4.1` = `9b566128fc`, fnx-runtime optional dependency <0.7 and fnx-algorithms rayon; lock at 0.6.2. `frankenscipy@v0.5.1` = `3056a0dbf7`, conformance 0.7.0, linalg feature gate, sparse rayon, serde_json features. `fastmcp_rust@v0.14.0` = `83e9186372`, toolchain nightly-2026-08-25 and exact runtime. Crates.io latest/reachability is outside the source proof. |
| §30 invocation and stack lineage | `franken_mining@4cf651d639` committed Cargo.lock has git 0.6.2/`a5d23e8`, and the stack lock, lifts, plan §§26–28 and deny.toml show provenance and role choices. `deny.toml:235–250` has distinct paths, including const-oid through signatory, so the claimed eight-via-nkeys derivation is unsound. Present trip dates, aggregate lock cohorts and an enabled transitive package count need captured named snapshots and feature matrices. `frankenlife@86bfca8b30` and `frankensearch@59e8cb14ee` show 0.6.2. |
| §30/App. F licences | The nine stated licence blobs match at the named pins and mining/frankentui `v0.11.1`; full SHA-256 32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509. asupersync metadata uses LicenseRef, fsci says MIT and fsqlite points at the file. Missing LICENSE in the named published archive remains an artifact claim. Keep T3 models and third-party dependencies on their own terms. |
| §31 mining analogy | `4cf651d639` plan :6426/:6506 gives 59 packages/1,182k planned LOC; :9263–9266 records the historical silent inputs and closure deficiencies. The current committed tree has 44 crate directories (DERIVATION, object tree), so label the earlier 42 historical or remove it. The budget quotation is line 34 at the inspected rev. Counts and M0 status are historical observations, not assurance of this plan. |
| §31 lifts and analogues | `frankensim@f2cc89fb85` is the only source for L-01–07. Verified paths, source counts, and import edges in `git_receipts.log`; full Cargo crates and extracted files have different graphs. L-04 bernoulli.rs:17 also imports det. L-02 Payne–Hanek thresholds and L-06 max dim=10/QMC versus Stream are present. A-01 fs-evidence→fs-qty; A-02 z0/d bounds; A-03 fs-voi and A-04 fs-robust reach evidence; A-05 assimilate reaches fs-exec. Comparative runtime goldens remain planned. |
| §32 worker and schema | `f2cc89fb85` Cargo.toml:195–205, Cargo.lock:117–118 and toolchain :15 confirm unpinned sibling paths and 0.6.2 record. Carrier manifests reach fs-exec; fs-porous also directly uses fs-qty and its :49–74 documents capillary and kitchen ports. Component v0 in fs-ports CONTRACT :98–103. AGENTS :262–293 gives landing rules. Pack version 8 in pack.rs:34 and schema-policy.json :433–439. A 256³ FS-STEM limit remains [U]. `franken_robotics@fa5c37488f` manifest shows a workspace patch, which is insufficient evidence for an admitted forestry feature airlock. |
| §32 wood-card facts | At `f2cc89fb85` scope is 33 GTR-282 + 2 GTR-190 with bending moduli/SG, plus EMC coefficients in a separate bundle. No qualifying named shortleaf/alder/Pacific silver fir or downstream biology/soil/fuel bundle found in the reviewed seed-v1 scope. Loblolly, coast Douglas-fir and western hemlock lack green MOE/Mp; Sitka has 10800/8500 MPa and 27%. The EMC commit `d7cae69f9c` and mining material commit `197a837fca` resolve with the asserted dates. Source headers, allowed units and record types were inventoried across the admitted packs. No matching explicit moisture-dry-mass in seed-v1. GTR-190 measures green-volume SG. |
| §34 FA, source support and limitations | `b91345bc` Cargo.lock, `registries/exit_codes.toml:10–55`, README :16/:2392–2397/:2898–2903, CLI :4199/:11345–11385 and model limits :17/:105 corroborate source pins, full exits, book limitation, commit certificate fields, 64-byte key and 16 close tasks. `crates/fa-journal/src/external_subledger.rs:38` confirms the 128-row cap. Repo README's RED belongs to `46e48c36102d`. Read-only lookup and approved adjustment remain Pending on a named executable. Pins do not qualify native CAD translation. |
| §34 solver/ask details | fsci v0.5.1 linprog.rs :208–216/:769–781 is dense as cited; interpolate MAX_RBF_POINTS is tagged; fsci-stats has censored.rs, which is source existence and not a supported likelihood admission. Comparing raw token counts at an unspecified HEAD adds little. Historical suite caps and I/O README conflicts are lineage. Keep the upstream advice keyed to an exact target and a local substitute. |
| Appendix E/F external code | USFS FVS 2027.1.1 resolves to 5315d09 and the release licence includes third-party terms. HiGHS upstream licence is MIT; pin the test executable before admission. Candidate model binary rights remain per release. [FVS release](https://github.com/USDAForestService/ForestVegetationSimulator/releases/tag/2027.1.1) · [FVS licence](https://raw.githubusercontent.com/USDAForestService/ForestVegetationSimulator/2027.1.1/license.txt) · [HiGHS licence](https://github.com/ERGO-Code/HiGHS/blob/master/LICENSE.txt). |

## Public-source decisions and evidence

- **Use the publisher and product as the evidence unit.** FIADB is a survey sample, LANDFIRE can provide modelled fuels/vegetation and mapped disturbance, SSURGO component interpretation can include estimates, and the HLS release contains more than one sensor lineage. Label those fields separately. The LANDFIRE release page confirms the 2025 series; the asset ledger still pins the exact geographic bundle. Primary access and public use were checked at the landing/metadata level. [FIA DataMart](https://research.fs.usda.gov/products/dataandtools/fia-datamart) · [NRUM/TPO](https://research.fs.usda.gov/programs/nrum) · [LANDFIRE](https://www.landfire.gov/data/lf2025) · [NAIP](https://catalog.data.gov/dataset/national-agriculture-imagery-program-naip-imagery) · [3DEP](https://www.usgs.gov/3d-elevation-program/about-3dep-products-services) · [PAD-US](https://www.usgs.gov/programs/gap-analysis-project/pad-us-data-history) · [NCED](https://conservationeasement.us/downloads/) · [SSURGO](https://www.nrcs.usda.gov/resources/data-and-reports/soil-survey-geographic-database-ssurgo).
- **Markets and counts.** TMS and Timber Mart-South are one licensed family. A free UADA or LSU AgCenter issue can carry licensed figures. Direct LDAF and Texas A&M serve different native bases. Census distinguishes suppression/publication from payroll/employment noise. The modern methodology says small establishment cells can be absent at release, and an employment range cannot cap establishment count. [TTPT](https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/) · [LDAF](https://www.ldaf.state.la.us/land/forestry/forestry-reports) · [UADA source attribution](https://www.uaex.uada.edu/environment-nature/forestry/timber-price-report.aspx) · [LSU source attribution](https://www.lsuagcenter.com/profiles/lblack/articles/page1786380393672) · [Timber Mart-South usage notice](https://timbermart-south.com/wp-content/uploads/2026/04/1Q2026_bulletin-1.pdf) · [CBP methodology](https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html) · [WA DNR auction results](https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results).
- **US macro and issuer facts.** NASS complements rather than replaces FIA/TPO. BLS allows public-domain reuse of its own material with credit and exceptions. Census is the original HOUST publisher family, mirrored by FRED. EDGAR is access to filers' statements, with SEC fair-access rules and no blanket licence on filings. Preserve the legacy and successor entities across the merger. [NASS](https://www.nass.usda.gov/Quick_Stats/) · [Census NRC](https://www.census.gov/construction/nrc/) · [FRED HOUST](https://fred.stlouisfed.org/series/HOUST) · [BLS copyright](https://www.bls.gov/opub/copyright-information.htm) · [SEC access](https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data) · [Rayonier successor filing](https://www.sec.gov/Archives/edgar/data/1806931/000005282726000106/ryn-20260930.htm).
- **Canada.** NFI releases and request-based material travel separately. BC inventory, provincial mill registry and BCTS outcomes have distinct inference and access conditions. Ontario's status map is coverage evidence rather than an inventory export. Quebec's original and updated forest inventory data are CC BY 4.0; the auction/fee products need their own terms and extract. The fresh endpoint work verifies availability of publisher pages. It leaves product terms pending where the page and asset do not establish rights. [NFI photo plots](https://open.canada.ca/data/en/dataset/6433173f-bca8-44e6-be8e-3e8a19d3c299) · [NFI data request](https://nfi.nfis.org/en/datarequest) · [NRCan CanLaD](https://open.canada.ca/data/en/dataset/902801fd-4d9d-4df4-9e95-319e429545cc) · [BC VRI](https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/data-management-and-access) · [BC mill layer](https://delivery.maps.gov.bc.ca/arcgis/rest/services/mpcm/bcgwpub/MapServer/793) · [BCTS year-end outcomes](https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/forestry/bc-timber-sales/business-plans-performance-reports/fy2026_q4_volume_auctioned_licence_issued_report.pdf) · [Ontario FRI status](https://open.canada.ca/data/en/dataset/3860d06b-5ea0-4133-83a4-351965aa5842) · [Ontario charges](https://data.ontario.ca/dataset/crown-timber-charges-for-forestry-companies) · [Quebec inventory](https://www.donneesquebec.ca/recherche/dataset/resultats-d-inventaire-et-carte-ecoforestiere) · [Quebec BMMB](https://bmmb.gouv.qc.ca/) · [StatCan lumber](https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610001701).
- **Additional candidates.** USFS's Southern timber-price bibliography can find independent sources, but each series retains its original terms. USFWS NWI and ECOS are already named; pin the direct downloads and treat them as constraint inputs rather than definitive parcel determinations. E.5 adds Canadian soils and protected-area data. [Southern timber prices directory](https://srs.fs.usda.gov/econ/timberprices/data.php) · [USFWS NWI](https://www.fws.gov/program/national-wetlands-inventory/data-download) · [USFWS ECOS](https://ecos.fws.gov/ecp/report/table/critical-habitat.html) · [Canada soils](https://open.canada.ca/data/en/dataset/5ad5e20c-f2bb-497d-a2a2-440eec6e10cd) · [CPCAD](https://open.canada.ca/data/dataset/6c343726-1e92-451a-876a-76e17d398a1c).

## Items for other parts

- **P2.** Give S0 stable homes to `EvidenceClass`, the data-only `Label` payload, digest/time/quantity identifiers and `CellId`. Keep authorization logic in P4, project core validity for quantity conversion and retain P3A's growth-specific `ValidityBox`. Use `ResolverSourceSpec` at §10.6. P2 owns `LossSpan`, authoritative frozen-block ordering and weighting, the missing-slot bound, settlement receipts and envelope enums. Align 258 unpinned, 270 revised, 113 edition mismatch and P2 226 power. Add `FMT-SNAP-1` receipt extension, §11.4 empty-data predicate and `noclaim_allowlist.toml` plus template locations. A 27–88 d scheduling range and observed 46–72 d TTPT range may coexist only with those roles and a preserved calendar.
- **P3A.** Keep ECOMAP/ECOMAP07 version and crosswalk in §13. Oracle-lane Landbase is Transferred and supports rehearsal. Independent FVS parity remains §14's gate. In App. E add direct NWI/ECOS endpoints when compiling CON fields.
- **P3B.** Project the mill DTOs in §19, carry haul cell through §17–§19, and resolve M0 versus M2 capacity semantics in §18. Main owns projections and imports the one promoted digest. Use the known-answer capacity without silently changing to annual mill throughput. Route any no-publication assay or slot pricing to its existing domain.
- **P3C/P4.** Land §25 changes and register OPEN-ACCT-4/6 and 513 before the new FF-FA-00 checklist. Retain signed FMT-FAINTENT-1 intent, compare compact FMT-FAKEY-1, native Workpaper review, independently authenticated release and phase-specific publication receipts. Align authority for the bridge and mirror service, proof of signed roster, and Label DTO ownership. A Hold remains in the milestone report.
- **Lead / App. H / App. I / P7.** Install FMT-MILLU-1 crossing and format rows, FMT-MILLEVT-1 and FMT-SURF-1 framing updates, source/licence fields and FMT-ASK-1 UA-FA-9. Couple publication to cross-part register merge. Add BD-508 dependency on BD-504 where absent. Reconcile GATE-LIVE-01 and GATE-DATA-04 against the current §36 aliases; keep denominator eligibility distinct from release records. Add reviewed evidence links alongside Part V's defined OPEN defaults. Normalize resolver vestiges in WP-03/08/13 and correct App. H/I references to legacy FA proofs.
- **Follow-up disposition.** Accept the source/type/closure repairs and the lead's WP-08 ownership fully. Accept GTR-190, surface and CBP probe fixes with the tighter semantics above. Reject using employment brackets as establishment bounds, a gate based on regenerated equal-share conservation alone, and treating an unproven absence as permission to resend FA.

## Verification

- DERIVATION uses `python3 -I $BUILD_SSD/tmp/r3-cod-partv/r3_partv_numbers.py`. Sitka unrounded MPa are 10800, 9813.452474636008 and 8917.023099253665; white ash 119472.60166298805 kPa; EMC 11.9584810955213%; loblolly retained-volume factor 0.9385. With assumed 0.47 basic SG, the 0.51 substitution is +8.51%. E113 gives 33.0–80.25 seconds at 7.5M tasks and at most 1.07 ms for 100 at its higher median. Kiln budget is 55 minutes on declared inputs. Case 9's p99 uses sorted rank 297 of 300. The compact FA golden is 52 bytes. These are arithmetic or source checks, with builds and external runtime trials pending.
- DERIVATION and exhaustive source inventory use `git_receipts.py` and the accompanying source log under the same scratch directory. Paths in proposed tests are implementation deliverables.
- `build_review.py` checks every removed line against its original position, replays each independent diff and the combined diff, preserves the ADR inventory and tests the two size limits. Combined patch has 499 source removal lines. Review inputs: extract SHA-256 `7eaca2979dc12df9e7d8e68464df0cab93d617b604a5414ef05c66f6140f734b`; bead TSV SHA-256 `5dc440a568bc543a37766166fc50457ac6d9a483e8a78855d9ad76c44eacf4a3`.
- `git apply --check` accepted the combined diff. The baseline and the isolated preview both assemble with `problems=0`. Preview registry generation reports 0 problems with UA-FA-9 and the referenced P3C OPEN-ACCT-6 row added to scratch copies. Both xref checks report 11 pre-existing missing-ID citations in P3C (OPEN-RISK-7/8, OPEN-CARB-5, OPEN-FIELD-3) and zero in Part V. The preview deliberately leaves those P3C register rows to their owner. No production gate or sibling build was run.

