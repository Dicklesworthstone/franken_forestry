RESULT_STATUS: MATERIAL_INCREMENT

# P00-BASELINE — Baseline Claim Mapper

Run `20261127T233000Z` · Assignment `P00-BASELINE` · Written 2026-11-28 (UTC) · Read-only pass.

Status: complete (26 candidate claims P00-C01…C26; 8 new observations P00-OBS-1…8; 7 reversal-capable unknowns U1–U7).

## 0. What this pass examined (bounded)

- `MOR_CASE.md` in full (E001–E294, assumptions AS-01…08, PU-1…8, digest corrections).
- `SHARED_INTEGRITY_BLOCK.md`, `PROMPT1_BASELINE.md`, `OPERATOR_ADDENDA.md`, `STATE.md` of this run.
- Re-checks of load-bearing sibling facts, read-only, 2026-11-28 ~01:00–01:40Z:
  - `asupersync/Cargo.toml:24-27` (0.7.0), `asupersync/README.md:549` (pre-1.0 maturity line).
  - `frankensim/rust-toolchain.toml:1-4` (nightly), `frankensim/Cargo.lock:117-119,169-170` (two asupersync packages),
    `frankensim/AGENTS.md:233-265` (Rule 1, the fs-couple growth figure, the pre-v1 menu), `frankensim/crates/fs-matdb/CONTRACT.md:1-10`.
    FrankenSim HEAD at re-check: `f2cc89fb85` (2026-11-27).
  - `franken_mining/Cargo.toml:75-86`, `git show HEAD:Cargo.lock` (asupersync package), `crates/fmine-io/src/las.rs:1-12`,
    `crates/fmine-io/src/` listing, `crates/fmine-gen/src/seal.rs` (SealKey / compile_fail). Mining HEAD at re-check:
    `1019f552` (2026-11-27), dirty tree, untracked `crates/fmine-geostat/`.
  - `franken_robotics/crates/` listing, `crates/frob-fsim/Cargo.toml`, `franken-stack.lock:13-31`, `rg VecEnv|StepView` over
    the repo (0 Rust hits). Robotics HEAD `a69b9f1a` (2026-11-27).
  - `franken_accounting/registries/units.toml` (13 unit codes, none physical).
  - `franken_chemistry/planning/brenner/analyses/B3_gym.md:94-99` (bandit argument, verbatim).
  - Owner docs: `deep_research_prompt.md:1-3,150-153`; `deep-research-result-chatgpt.md:577-581`; term counts for
    depletion / Faustmann / land expectation / FVS / FIA in both documents.
  - Rust-source grep (not only READMEs, extending E120) for `epsg|geotiff|wgs ?84|shapefile|geopackage|transverse
    mercator|\butm\b` over frankensim, frankensqlite, frankenscipy, franken_numpy, frankenpandas, asupersync,
    frankengraphdb, frankensearch, franken_robotics: 0 files, apart from 1 asupersync test file (tokio fs test matrix,
    incidental). franken_mining: 31 files (fmine-crs, fmine-io, fmine-drill, fmine-geom, fmine-geostat, …).
  - FrankenSim `crates/*/CONTRACT.md` vocabulary: `episode` 0 files, `reward` 2 (both incidental: fs-constraint
    "negative objective reward", fs-gas collision/reward checks), `rollout` 2, `counterfactual` 7.
- External re-fetches, 2026-11-28 (no personal data sent; generic client name):
  - `https://raw.githubusercontent.com/USDAForestService/ForestVegetationSimulator/main/license.txt` (licence text).
  - `https://api.github.com/repos/USDAForestService/ForestVegetationSimulator/languages` and `/contents/`, `/contents/sn`,
    `/contents/base`, `/contents/tests` (language bytes, layout, directory sizes).
- Not read, per assignment: `planning/brenner/`, `planning/idea_wizard/`, other files in `raw/`. R1–R6 used only where a
  row is already DIGEST-grade, and once (R6 lines 213, 236, 242, for formats) as a DIGEST citation.
- No builds; nothing modified outside this file.

### New observations made in this pass (not in MOR_CASE; cite as P00-OBS-n)

| ID | Kind | Source | Observation |
|---|---|---|---|
| P00-OBS-1 | EXECUTION | `git -C franken_mining show HEAD:Cargo.lock` lines 99-101; `franken_mining/Cargo.toml:75-86`; `git log -- Cargo.toml` | The asupersync change E005 saw uncommitted is now committed (`021a58e6`, 2026-11-27). HEAD's lock has 279 packages and one asupersync 0.6.2 package from git rev `a5d23e8`. Workspace metadata now says `asupersync_pin = "=0.6.2"`, not the `=0.5.0` in E053. |
| P00-OBS-2 | ARTIFACT | `franken_mining/crates/fmine-io/src/las.rs:1-12` (added `2190524c`, 2026-11-22); `crates/fmine-io/src/` listing; `fmine-io/Cargo.toml:7` (`publish = false`) | Mining has an in-house, pure-Rust, zero-`unsafe` ASPRS LAS 1.4 point-cloud reader. It parses OGC WKT CRS into `fmine_crs::CrsId`, "never guesses", and refuses compressed LAZ ("format >= 128"). `fmine-io` also has `zip_inflate.rs`, `dxf.rs`, `omf.rs` and `xlsx.rs`. A grep for geotiff/tiff/shapefile/geopackage/geojson/wkt over mining's Rust found only 2 fmine-io files (the LAS reader), so there is no GeoTIFF, shapefile or GeoPackage reader. E120/E123 missed the LAS reader because they scanned READMEs and Cargo files. |
| P00-OBS-3 | ARTIFACT | `franken_robotics/crates/frob-fsim/Cargo.toml` (description line and dependency block); `franken_robotics/franken-stack.lock:13-31` | Robotics consumes FrankenSim through an "Airlock crate isolating FrankenSim path dependencies behind ten feature groups (ADR-SUITE-01, INT-FSIM-01, N33a-11)". Two crates (fs-blake3, fs-ga) are always on; the rest (fs-contact, fs-mbd, fs-system, fs-ports, …) are optional path dependencies. The stack lock points to `../frankensim` and `../asupersync` by path. This is a second sibling posture toward FrankenSim, different from mining's Lift-only (E035). |
| P00-OBS-4 | EXECUTION | `rg -l 'VecEnv\|StepView' franken_robotics --type rust` → 0; `rg` for arena terms finds only product-binary names (`frobd`) in `frob-conformance/src/control_runner/guard.rs:13,30` | Robotics' VecEnv, E-1…E-9 and Arena lanes (E083–E090) have no Rust implementation at HEAD `a69b9f1a`. Of the gym precedents, only mining's `fmine-gen` sealed worlds (E044) exist in code. |
| P00-OBS-5 | EXTERNAL | FVS `license.txt` (raw.githubusercontent.com, `main`), fetched 2026-11-28 | The FVS licence is a public-domain-style notice for "Materials produced by employees of the United States Federal Government", "free and open-source software … released without any conditions upon its use", with an as-is warranty disclaimer. Embedded third-party components keep their own licences. It is not GPL. This resolves the FVS-licence part of E286's unknown. |
| P00-OBS-6 | EXTERNAL | GitHub API `languages` and `contents` for `USDAForestService/ForestVegetationSimulator`, fetched 2026-11-28 | Bytes by language: Fortran 23,613,200; C 9,243,644; C++ 57,940; Makefile 54,806; CMake 10,474; plus R, Python and Shell. Top-level directories include per-variant source (`sn`, `pn`, `wc`, `ls`, `ne`, `organon`, …), `fire`, `econ`, `dbsqlite`, `volume`, `canada` and `tests`. `sn/`: 27 files, 353,787 bytes at top level (plus a `common` dir). `base/`: 200 files, 957,387 bytes. `tests/`: 28 subdirectories, one per variant (`FVSsn`, `FVSbc`, …). The API showed no release tag. A macOS/Linux build was **not** attempted. |
| P00-OBS-7 | ARTIFACT | `frankensim/AGENTS.md:233-265` | Rule 1 is owner-agreed (2026-11-09) and binds every agent writing to `main`. Its stated cause: "Between 2026-10-26 and 2026-11-09 `crates/fs-couple/src` gained 822,563 lines and lost 12,841". Until Component v1, upstream work is limited to the menu (E139). |
| P00-OBS-8 | ARTIFACT | `deep_research_prompt.md:152`; `deep-research-result-chatgpt.md:579` | The brief asks for "timber depletion, land versus standing-timber allocations, reforestation accounting …". The report says purchase price "must be allocated between land and merchantable timber accounts" and "Timber depletion generally reduces basis as timber is harvested". Neither document mentions FVS, FIA by acronym or Faustmann; "land expectation" appears once in the prompt and never in the result. |

## 1. DECISION MODEL

### 1.1 The decision, decomposed into its costly-to-reverse choices

Beliefs and values are mapped here, not actions. Every choice listed is open, because franken_forestry has no code, no
workspace and no git (E004, E125). The decision contract singles out the first quarter as the costly-to-reverse window
(claim and ledger schemas, forest-state unit, gym unit of work, consumption posture, geospatial base).

| Choice | Options in evidence | Claims bearing on it |
|---|---|---|
| D1 Consumption posture (asupersync, suite, FrankenSim, matdb) | Consume at exact pin; path-airlock (robotics, P00-OBS-3); Lift (mining, E034–E035); Subprocess (mining→FA, E081); Oracle | C01, C02, C03, C05, C06 |
| D2 Geospatial base | Build new; lift fmine-crs and fmine-io LAS (P00-OBS-2); admit an external crate (owner allowlist, unknown) | C04 |
| D3 Forest-state unit and growth engine | Tree list per stand/plot; stand/yield table; pixel; polygon; hybrid. FVS as oracle, port, or neither | C07, C08, C09 |
| D4 Gym unit of work and scoring | Sequential step; plan evaluation; evidence purchase; forecast registration; combinations | C10, C11, C12, C13, C14 |
| D5 Data lane and wedge (region × owner type × decision loop) | US South (TTPT, FIA, TreeMap, FVS-SN) vs PNW/BC (BCTS, appraisal manuals, VRI) vs other | C08, C15, C16, C17, C21, C25 |
| D6 Accounting bridge | FA subprocess with money-only legs; forestry-side quantity ledger; wait for FA units | C23 |
| D7 Authority model | Agents act autonomously in simulation; prepare/authorize for real effects (out of scope) | C22 |
| D8 Build order / breadth control | Closed loop first vs subsystem breadth | C18, C19, C26 |
| (Value layer over all) | Owner-stated vs lead-constructed vs inherited priorities | C19, C20, C21 |

### 1.2 Load-bearing factual propositions (beliefs)

Each line is a short form of a claim in §2.

1. FrankenSim cannot be taken as an exact-pinned, published dependency today, and two siblings handle this in two
   different ways (C01, C02).
2. asupersync identity across a mixed graph is set by pins that are still moving (C03).
3. No suite crate supplies geospatial I/O. Mining holds pure-Rust CRS and LAS pieces but no LAZ, GeoTIFF or vector
   readers (C04).
4. FrankenSim and matdb cover the conversion end (wood moisture and mechanics) and do not cover the biological core
   (growth, allometry, soils, fuels). Upstream additions are limited to a menu (C05, C06).
5. FVS is legally clean (public-domain-style) and has per-variant tests, but it is Fortran and C (C07). Whether a free
   growth-and-yield model exists for intensively managed southern pine is still open (C08).
6. Free grounding data share one tree-list unit (FIA, TreeMap, FVS) and are invalid at pixel level (C09).
7. Timberland management carries state between decisions; chemistry's bandit argument does not transfer (C10).
8. Within the 24–36-month program, real-world outcomes that can be resolved prospectively are short-cadence series. Long-horizon
   claims can only be model-relative or hindcast (C11).
9. A compile-time seal does not stop an external agent that can read seeds and code (C12). Scoring on a finite horizon
   is open to liquidation (C13). Exogenous prices are open to basket-scale dumping (C14).
10. Free price data are the thinnest leg (C15). The licence classes split the data lane (C16). Several sources are
    degrading (C17).
11. FA carries no physical units. Depletion needs volume (C23).
12. In the reference class of the same owner and process, breadth has run ahead of closure (C18). The owner's own
    response was a ratchet against enumeration (C19).
13. Report figures are illustrative and not reproducible (C26).

### 1.3 Attributed values, constraints and loss asymmetries

Attribution matters here because the decision owner ratifies (MOR_CASE Decision Contract).

| Value / constraint | Attribution | Evidence |
|---|---|---|
| "most productive use and money over the long term of forests" | OWNER, verbatim | E002 |
| Agents "manage entire timberland companies and assets end to end autonomously and unlock massive performance improvements and efficiencies" | OWNER, verbatim | E002 |
| Built on asupersync and the franken suite; "really leverage and expand on frankensim and frankensim's existing elaborate materials database" | OWNER, verbatim | E002 |
| franken_mining as the worked example | OWNER, verbatim | E002 |
| Free US and Canadian public data | OWNER | E003 |
| "Keep the emphasis on US timberland and primary processing"; "Favor defensible improvements in cash flow over impressive demonstrations"; "Do not fabricate unavailable mill-level data …" | OWNER, in the research brief, which was written for a report and not explicitly for the software | E182, E194, E197 |
| "with performance that can be measured honestly" | LEAD AGENT wording (Decision Contract). Not in E002's text; consistent with the owner's sibling conventions (E012–E024, E061) | MOR_CASE:27-32 |
| Loss-function order (1 exploitable gym … 7 missing upside) | LEAD AGENT construction. Not cited to any owner statement and not yet ratified | MOR_CASE:45-55, MOR_CASE:3 |
| Compose, do not enumerate; enumeration ratchet | OWNER-agreed rule for FrankenSim (2026-11-09) | P00-OBS-7, E138 |
| "No process porn"; value delivery over process | Rule in a sibling repo (mining AGENTS.md); owner's workspace convention | E061 |
| Exclusions: no real lands or accounts, no advice, no trading | Decision Contract (lead), consistent with sibling "humans sign" posture | MOR_CASE:41-42, E014 |
| Memory-safe Rust; Franken-only dependencies plus a short allowlist; no C or FFI in FrankenSim | Sibling conventions (E038, E129), presented as inherited | MOR_CASE:69-71 |

Loss asymmetries that follow from attributed values (inferences; see C20):

- The worst loss is a false "management improvement" claim, which is irreversible once published or relied on. The
  cost of honesty guards is recoverable engineering time. This asymmetry is consistent with the owner's sibling
  conventions but has not been ratified for this project.
- The owner's verbatim emphasis on upside ("unlock massive performance improvements") sits at the bottom of the lead's
  ordering (item 7). Choices that trade upside for guard strength therefore depend on a ratification that has not
  happened.

### 1.4 Unknowns capable of reversing the answer (ranked by reversal power × plausibility)

| Rank | Unknown | What it reverses | Cheapest resolving step |
|---|---|---|---|
| U1 | **Gym threat model.** Can the agent under test read repository code, world seeds, generator files or ledgers on the host? Claude-class agents are the stated primary users (E002) and commonly have shell access. | Whether truth sealing can be a type-level seal inside one process (mining E044) or must sit at a process/secret boundary with scorer-held seeds, worlds and confirmation draws (robotics' plan-only `frobd` lane, E088). This reverses D4 and parts of D1 (daemon vs library). | The owner declares the agent capability set for gym runs. Then a red-team probe asks an agent with repository access to reconstruct sealed truth for a toy deterministic world. |
| U2 | **A defensible free growth-and-yield core for the wedge region and owner type.** It is unresolved for intensively managed southern pine (FVS-SN "weak", DIGEST; PTAEDA4 proprietary). FVS also has not been built here on macOS/Linux. | Region choice (D5) and forest-state unit (D3). If no free plantation G&Y holds up, a South-first wedge would carry an uncalibrated core, and loss item 2 bites. | Build FVS from source on a lab host (CMake and Makefiles exist, P00-OBS-6) and run `tests/FVSsn`. Then run a hindcast of FVS-SN against FIA remeasured plantation plots (condition-level stand origin = planted). Then search the literature for a published loblolly plantation G&Y system with coefficients and a licence. |
| U3 | **Whether free price data can calibrate one wood-basket market** (AS-02): stumpage only (TTPT East Texas bimonthly, LA quarterly); no free delivered-log series; no mill database. | Whether procurement, merchandising and capital-allocation scores can rise above Assumed / ModelledUncalibrated grade (C15). Also the US vs BC wedge, since BC has auction results and appraisal cost tables (DIGEST). | Download one year of TTPT PDFs, TPO receipts for one state and EDGAR realized prices. Check whether a basket price model can be fitted and scored prospectively on the next TTPT issue. |
| U4 | **Owner ratification of values:** the loss ordering (honesty vs upside), the first region (US emphasis vs Canada data) and the FrankenSim posture (lift vs path-airlock vs subprocess). | D1, D5, D8 directly. These are authority questions, not empirical ones. | Ask the owner three closed questions. |
| U5 | **FIADB publication lag and continuity under the 2026 restructuring** (E269). | Whether any prospective growth forecast registered in months 0–6 can resolve inside 24–36 months (C11). | Read FIADB release notes for the measurement-year-to-publication lag of the last three state releases. |
| U6 | **FrankenSim upstream acceptance:** Component v1 timing; whether non-physics forestry cards (allometry, G&Y coefficients, soils, fuels) count as matdb "card data". | How "expand FrankenSim and matdb" is honoured (D1, PU-8, AS-04). | Ask the FrankenSim owner (the same owner, per E002) whether a growth or allometry card class is in scope for fs-matdb. |
| U7 | **Allowlist for geospatial decoders** (LAZ, GeoTIFF/COG, shapefile/GeoPackage). | Build-vs-lift-vs-admit for D2 and the scope of the first data adapters. | Owner answer, plus a format census of the wedge region's chosen sources. |

## 2. CANDIDATE CLAIMS

Claim types used: ARTIFACT-FACT (a repository state), EXTERNAL-FACT, DERIVATION, INFERENCE (structural or deductive,
from stated premises), CAUSAL-HYPOTHESIS, VALUE-ATTRIBUTION, OPEN-UNKNOWN. Where a claim's bridge is conditional, the
condition is part of the statement. No claim is a recommendation.

---

### P00-C01 — FrankenSim is not consumable as an exact-pinned published dependency today

- **Type:** ARTIFACT-FACT, plus a narrow INFERENCE about which postures remain.
- **Statement:** At HEAD `f2cc89fb85` (2026-11-27), FrankenSim is unpublished and path-only, with no stable API. It
  requires `nightly-2026-07-06` because of `fs-qty`'s `generic_const_exprs`, which 58 crates depend on. Its lock resolves
  two asupersync packages (registry 0.6.2 via fsqlite 0.5.1, and path 0.7.0). Any FrankenSim use by FrankenForestry is
  therefore Lift, path-airlock, Subprocess or Oracle. Exact-pin "Consume" in mining's sense (E034) is not available.
- **Scope / horizon:** Repository state on 2026-11-27/28. It can change with any FrankenSim release.
- **Evidence:** E144, E145, E146, E148 (re-checked: `frankensim/rust-toolchain.toml:1-4`, `Cargo.lock:117-119,169-170`);
  E035 (mining's reasons for Lift-only).
- **Bridge:** Exact-pin Consume needs a published version and a toolchain the consumer can adopt. Neither holds.
- **Assumptions:** FrankenForestry uses stable Rust or a different nightly. If it adopted FrankenSim's nightly and its
  path layout, path-consume would be possible (see C02).
- **Alternative / defeater check:** Could FrankenForestry pin FrankenSim by git rev? Cargo allows git deps, but the
  nightly requirement and the dual-asupersync resolution remain. Robotics shows a path-airlock alternative
  (P00-OBS-3). No evidence found of a FrankenSim release plan inside the program horizon. Searched: README `:50,1609,1611`
  (E148).
- **Reversal condition:** FrankenSim publishes to crates.io, or tags a stable-toolchain release with one asupersync identity.
- **Materiality:** HIGH (D1; loss item 4 rewrite risk vs loss item 6 duplication).
- **Uncertainty basis:** Text inspection of toolchain and lock only; no `cargo tree`.

### P00-C02 — The suite has two working precedents for FrankenSim posture, not one convention

- **Type:** ARTIFACT-FACT.
- **Statement:** franken_mining uses FrankenSim Lift-only: 14 lifted files, `registries/lifts.toml`, provenance headers
  (E035, E054). franken_robotics uses an "airlock crate isolating FrankenSim path dependencies behind ten feature groups"
  (`frob-fsim`), with path entries in its stack lock (P00-OBS-3). The owner's suite has no single settled posture for a
  new sibling to inherit.
- **Scope:** The two siblings that consume FrankenSim code, at their 2026-11-27 HEADs. Others were not surveyed for FrankenSim use.
- **Evidence:** E034, E035, E054, P00-OBS-3.
- **Bridge:** Direct observation.
- **Assumptions:** Neither posture is marked deprecated by the owner. No deprecation was seen in the files read.
- **Alternative / defeater check:** Robotics' airlock could be a transitional dev posture behind an admission gate
  (its stack lock mentions `INT-FSIM-01`). Its admission record was not read. Checked: `frob-fsim/Cargo.toml`,
  `franken-stack.lock:13-31`. Not checked: robotics `DEPENDENCY_ADMISSION.md`.
- **Reversal condition:** An owner or suite-level ADR names one posture for all siblings.
- **Materiality:** HIGH for D1. It turns "how to leverage FrankenSim" from an inherited given into an owner choice (U4).
- **Uncertainty basis:** Two repositories, two days old in their current form.

### P00-C03 — asupersync runtime identity in any mixed graph depends on pins that are still moving

- **Type:** ARTIFACT-FACT, plus INFERENCE.
- **Statement:** asupersync is at 0.7.0 (tag 2026-11-21; HEAD +197 commits; self-described "Experimental, pre-1.0").
  Siblings link different identities. Mining HEAD now links 0.6.2 via git rev `a5d23e8` with `asupersync_pin = "=0.6.2"`;
  at evidence time it declared `=0.5.0` (P00-OBS-1 vs E053). FA links 0.5.0 (E078). frankenlife links 0.6.2 (E098).
  FrankenSim resolves 0.6.2 and 0.7.0 together (E144). Robotics uses a path dependency. fsqlite 0.5.1 pulls 0.6.2 from
  crates.io (E144, E179). Inference: a FrankenForestry graph that includes fsqlite 0.5.1 together with any asupersync
  other than 0.6.2 has two runtime identities unless it is patched, as mining patches (`Cargo.toml:83-86`).
- **Scope:** 2026-11-27/28; sibling pins changed within the same day (P00-OBS-1).
- **Evidence:** E100–E105, E144, E179, E053, E078, E098, P00-OBS-1.
- **Bridge:** Cargo resolves distinct sources or versions as distinct packages. Mining's own comment records the
  one-package requirement (INT-AS-001a check C).
- **Assumptions:** "Runtime identity" matters for correctness (one scheduler, region tree and Cx). Mining and FrankenSim
  both state this (E144 comment, E038 L-5).
- **Alternative / defeater check:** fsqlite may soon release against 0.7.x, which would collapse the split. No such
  release was observed (fsqlite tag v0.5.1, E115).
- **Reversal condition:** One asupersync version is resolved across fsqlite, FrankenSim and FA at the release FrankenForestry would pin.
- **Materiality:** MEDIUM-HIGH (D1; loss item 4). It also bears on cross-sibling subprocess vs crate choices: a subprocess
  boundary removes the identity coupling.
- **Uncertainty basis:** Lockfile text only; no build.

### P00-C04 — No geospatial I/O exists in the suite; mining holds partial lift candidates

- **Type:** ARTIFACT-FACT, plus INFERENCE about requirements.
- **Statement:** No suite crate checked (9 repositories, Rust source included) implements CRS, raster or vector I/O.
  franken_mining has three unpublished pure-Rust pieces. `fmine-crs` covers an EPSG subset, UTM and Helmert. `fmine-io`
  has an LAS 1.4 point-cloud reader that refuses LAZ, and `zip_inflate.rs`. No GeoTIFF, shapefile or GeoPackage reader
  was found anywhere checked. The public forestry sources the case file ranks highest come in those formats: 30 m rasters
  (TreeMap, LANDFIRE, LCMS, SCANFI GeoTIFF), polygons (SSURGO, VRI, FACTS geodatabase/shapefile, Québec GeoPackage) and
  lidar (LidarBC LAZ). Each first data adapter therefore needs a new or lifted decoder.
- **Scope:** Repositories and greps listed in §0. Formats per R6 lines 66, 213, 236, 242 (DIGEST). The 3DEP format was not re-checked.
- **Evidence:** E120–E123, E177, P00-OBS-2, E249–E260, R6:66,213,236,242.
- **Bridge:** Data cannot enter the claim ledger without a decoder. The dependency rules (E038, MOR_CASE:69-71) limit
  outside crates to an allowlist.
- **Assumptions:** The allowlist does not already admit a geospatial crate (U7). TreeMap and LANDFIRE are delivered as
  GeoTIFF (DIGEST/EXTERNAL-UNVERIFIED here).
- **Alternative / defeater check:** (a) A geospatial module could sit in a repository outside the nine scanned. Not
  excluded. (b) Data could be pre-converted outside the system to CSV/NDJSON by an oracle-lane tool, keeping decoders out
  of production. This is a real alternative, with a provenance cost (the converter becomes an Oracle-posture dependency).
- **Reversal condition:** A suite crate with GeoTIFF/LAZ/vector decoding is found or admitted, or the owner approves an
  oracle-lane conversion posture.
- **Materiality:** HIGH (D2; loss item 4 "a missing geospatial base"; it gates every spatial data adapter).
- **Uncertainty basis:** Regex greps can miss differently named code. Formats are DIGEST-grade.

### P00-C05 — matdb and FrankenSim reach the conversion end of the chain, not the biological core

- **Type:** ARTIFACT-FACT, plus INFERENCE.
- **Statement:** FrankenSim's wood content is clear-wood physical and mechanical data. There are 35 species packs from
  instrument-oriented sources. MOR exists only at 12 % MC (9 packs). The full strength set exists for 7 of 33 GTR-282
  packs. There is no green strength (E153–E158). fs-material implements Hailwood–Horrobin EMC, the moisture–strength law
  and shrinkage (E165, E166). matdb has zero soil, fuel-model, allometry, biomass, bark or char-rate bundles (E164,
  E162). No FrankenSim capability is wood or moisture related, and none is at L3+ (E136, E137). Inference: in a
  soil-to-market chain, existing FrankenSim and matdb assets bear on drying, grading and product properties (mill,
  treating, EWP). They do not bear on growth, mortality, regeneration, allometry or disturbance, which have no FrankenSim
  substrate.
- **Scope:** matdb seed-v1 and fs-material at 2026-11-27.
- **Evidence:** E150–E170.
- **Bridge:** Domain mapping. EMC and moisture laws govern kiln drying and in-service lumber. Clear-wood MOE/MOR
  govern grading and design values. Stand dynamics need allometry and G&Y equations, which are absent.
- **Assumptions:** The census regexes caught the relevant property names (MOR_CASE:315 caveat).
- **Alternative / defeater check:** fs-porous (GAB, Luikov drying) and fs-thermal charring could be parameterized for
  wood drying and fire char (E169, E170). That stays on the conversion and fire side; it does not reach growth. fs-uq,
  fs-assimilate, fs-voi, fs-eproc and fs-race are domain-neutral L4 statistics tools that could serve the biological
  core as libraries (E173–E175). This is a real way to "leverage FrankenSim" outside matdb, subject to C01.
- **Reversal condition:** matdb accepts growth, allometry or soil card classes (U6), or a FrankenSim capability for
  stand dynamics appears.
- **Materiality:** HIGH (D1/PU-8; how the owner's "really leverage and expand … materials database" requirement can be met).
- **Uncertainty basis:** Census by regex; content of the source handbooks not inspected (Part B unknown).

### P00-C06 — Upstream FrankenSim expansion is confined to a menu until Component v1

- **Type:** ARTIFACT-FACT, plus INFERENCE (interpreting the menu).
- **Statement:** Rule 1 (owner-agreed 2026-11-09) admits coupled physics only as a Component, an interface law, or a
  description plus an oracle test. Until Component v1, accepted work is "compile repairs, Component implementations for
  existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws". The
  enumeration ratchet caps fs-material declarations. Inference: forestry cards for existing laws are in-menu (more
  species EMC, moisture-law and strength cards with green values). New wood-specific laws are out-of-menu without an
  owner exception (e.g., a kiln-schedule model, multi-step wood pyrolysis, or a growth or allometry form).
- **Scope:** FrankenSim governance as of 2026-11-27. The Component contract is v0 (E140).
- **Evidence:** E138–E142, P00-OBS-7.
- **Bridge:** Read the menu literally; "card data" and "oracle tests for existing leaf laws" are the content-shaped items.
- **Assumptions:** "Card data" means data for laws that already exist; the rule text does not define it.
- **Alternative / defeater check:** The owner owns both repositories (E002; mining shows one author, E051) and could
  grant a forestry exception. That is an authority path (U4/U6), not a defeater of the current rule.
- **Reversal condition:** Component v1 freezes, or the owner records a forestry exception in FrankenSim's AGENTS.md.
- **Materiality:** MEDIUM-HIGH (PU-8; loss item 6, since staying downstream risks duplicating FrankenSim).
- **Uncertainty basis:** Rule interpretation. Mining's precedent commit (E178) predates the rules.

### P00-C07 — FVS is licence-clean and testable, so it can serve as an oracle or specification; its language keeps it out of the production graph

- **Type:** EXTERNAL-FACT, plus INFERENCE.
- **Statement:** FVS carries a public-domain-style US-government notice ("released without any conditions upon its use")
  (P00-OBS-5). It is mostly Fortran (≈23.6 MB) and C (≈9.2 MB), with CMake and Makefiles and per-variant test
  directories (P00-OBS-6). Inference: under the inherited rules (memory-safe Rust; no C/FFI in FrankenSim, E129;
  Franken-only dependencies, MOR_CASE:69-71), FVS can serve as a pinned Oracle (subprocess, dev or lab) and as a
  specification for a Rust reimplementation. It cannot be a linked production dependency. One variant's core (`sn/` top
  level 353,787 B plus `base/` 957,387 B ≈ 1.31 MB of Fortran, excluding volume equations and extensions) bounds the
  size of a single-variant port from below.
- **Scope:** FVS GitHub `main` on 2026-11-28. Variant-specific licences of embedded third-party code were not checked.
- **Evidence:** P00-OBS-5, P00-OBS-6, E256, E286, E034 (posture definitions).
- **Bridge:** Licence → legal to port and to redistribute oracle outputs. Language → excluded from the production graph by the rules.
- **Assumptions:** FVS builds and runs on macOS/Linux from source (NOT verified). The `tests/FVSsn` outputs are usable
  as known-answer fixtures (NOT inspected).
- **Alternative / defeater check:** (a) A Windows-only build would weaken oracle use on the reference hardware. CMake
  and Makefiles make that less likely, but it is untested. (b) Embedded third-party code (`dbsqlite`, possibly SQLite)
  carries its own licence; this does not affect porting the variant equations. (c) The 1.31 MB is a lower bound; `common/`,
  `volume/` and keyword-processing code would add to it.
- **Reversal condition:** A source build fails on both reference platforms, or a variant's equations prove to be
  under a separate licence.
- **Materiality:** HIGH for D3 and AS-01 (it resolves part of E286's unknown).
- **Uncertainty basis:** API metadata and licence text only; no build, no test run.

### P00-C08 — OPEN: a defensible free G&Y core for intensively managed southern pine is not established

- **Type:** OPEN-UNKNOWN, recorded as a HYPOTHESIS that the gap is real.
- **Statement:** The case file contains no verified, free, licence-clean G&Y system for intensively managed loblolly
  plantations. R6 reports "FVS-SN is weak for intensively managed loblolly plantations" (DIGEST) and lists PTAEDA4 as
  proprietary (DIGEST). If the gap is real, a South-first wedge would rest on an uncalibrated or proprietary growth core.
- **Scope:** US South, plantation ownership (the setting of the report's worked acquisition, E207).
- **Evidence:** E256, E283 (DIGEST), E207 (REPORT), absence noted in MOR_CASE Part C.
- **Bridge:** No calibrated core means growth claims are ModelledUncalibrated at best (no-laundering, E022), so loss item 2 applies.
- **Assumptions:** The case file's search was representative. It was not an explicit literature search for published
  plantation G&Y equations.
- **Alternative / defeater check:** Peer-reviewed southern pine plantation G&Y systems with published coefficients may
  exist. This pass did not search for them, and asserting them from memory would be an unverified external claim. An
  FVS-SN hindcast on FIA planted-condition remeasurements could also establish adequacy empirically.
- **Resolution condition:** (a) Locate a published system with coefficients, a stated fitting domain and licence
  terms. Or (b) run an FVS-SN hindcast on FIA planted plots with registered error metrics (stand-level bias/RMSE, E244).
  The claim is retired if either meets a pre-declared tolerance.
- **Materiality:** HIGH (U2; reverses D5 and D3).
- **Uncertainty basis:** DIGEST-grade evidence only; no direct search.

### P00-C09 — The free grounding data and the free reference model share a tree-list unit, and pixel-level truth is unsupported

- **Type:** INFERENCE (structural).
- **Statement:** FIADB provides plot tree lists (≈1 plot per 6,000 acres; coordinates perturbed or swapped). TreeMap
  assigns each 30 m pixel an imputed FIA plot tree list and is "valid only when aggregated". FVS is an individual-tree,
  distance-independent model. Inference: a tree list attached to a stand, polygon or imputed plot is the only forest-state
  unit that free US grounding data and the free reference model both support. Pixel-level or individual-tree spatial
  truth is not supported by these data. In BC the native unit is the VRI polygon, with projected attributes and stand-level yield tools.
- **Scope:** Free public sources in MOR_CASE Part C; US and BC.
- **Evidence:** E252, E253, E255, E256, E259, E285.
- **Bridge:** A representation finer than its grounding data's validity resolution produces numbers the evidence class cannot support (E021, E022).
- **Assumptions:** Lidar (3DEP, LidarBC) is not used to create individual-tree truth in the first wedge. Lidar could
  support finer units but adds the LAZ and segmentation burden (C04).
- **Alternative / defeater check:** Whole-stand yield tables are the common unit in plantation management, and
  VDYP/TIPSY are stand-level in BC. A hybrid (tree list where FIA/FVS apply, stand tables elsewhere) is consistent with
  this claim. Pixel models (LCMS, LANDFIRE) are change and fuel layers, not growth state.
- **Reversal condition:** A free dataset with validated tree-level spatial positions at scale for the wedge region.
- **Materiality:** MEDIUM-HIGH (D3; persisted forest-state schema is costly to reverse).
- **Uncertainty basis:** Structural argument from DIGEST and EXTERNAL rows.

### P00-C10 — Timberland management carries state between decisions, so chemistry's bandit reason does not transfer; the unit-of-work question becomes open-loop vs closed-loop

- **Type:** INFERENCE (deductive, from stated premises).
- **Statement:** Chemistry B3 rejected a sequential environment because "the next observation depends on the candidate,
  not on the history of actions … a one-step contextual bandit" (verified, `B3_gym.md:99`). In timberland, standing
  inventory by age and product class carries over. Harvest depletes it. Delay is an option with a value. Liquidation and
  sustainable cash are distinguished by history (E185–E187, E206, E211, E212). The premise behind B3's kill therefore
  does not hold here. What stays open is whether the gym scores open-loop plans (a plan evaluated once: bandit-like over
  plans) or closed-loop policies (decisions in response to disturbance, price and inventory updates: sequential).
- **Scope:** The gym's core unit of work (PU-3). Mill-floor and logistics sub-decisions can be shorter-horizon and differ.
- **Evidence:** E091, E092, E185–E187, E205–E212, E216 (hurricane salvage dynamics).
- **Bridge:** If the state transition depends on actions, the problem is an MDP or POMDP, not a bandit.
- **Assumptions:** The gym includes inter-temporal harvest decisions (owner scope E002, E186).
- **Alternative / defeater check:** A gym could restrict agents to submitting complete management plans. That is a
  legitimate design, but then "manage … end to end autonomously" (E002) is scored only as planning, not as response to
  shocks (E196, E216, E238). NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a defeater of the state-carrying premise itself.
  Checked: E185–E187, E205–E216.
- **Reversal condition:** Owner scope limits agent decisions to one-shot plan submission.
- **Materiality:** HIGH (D4; robotics' termination/truncation, bootstrap and physical-discounting rules, E084–E086, become applicable).
- **Uncertainty basis:** Logical; premises from owner brief and report.

### P00-C11 — Within 24–36 months, prospectively resolvable real-world outcomes are short-cadence series; long-horizon claims can only be model-relative or hindcast

- **Type:** INFERENCE, plus DERIVATION.
- **Statement:** Rotation value, growth, mortality and carbon outcomes resolve over 1–100 years (Decision Contract). Free
  public series that resolve inside the program window include: TTPT bimonthly stumpage (newest issue Jul–Aug 2026,
  E289), LDAF quarterly, monthly PPI WPU0811 (E275), annual LANDFIRE/LCMS/MTBS disturbance releases (E258, E266, E287),
  and AD/CVD administrative reviews (E290, E291). FIADB remeasures 5–7-year (East/South) or ≈10-year (West) cycles (E252).
  Derivation, assuming an annualized panel design: about 1/7–1/5 of East/South plots and about 1/10 of western plots are
  remeasured per year. A forecast registered now for those plots resolves only after measurement **plus** publication lag
  (unknown, U5). Inference: within the program, honest claims about long-horizon management quality are either
  (a) model-relative, scored against sealed synthetic truth, or (b) hindcasts on historical remeasurement pairs. A
  hindcast cannot satisfy register-before-resolve (INV-008, E027, `record_time < outcome.valid_time`) and must be
  labelled as a separate claim type, with leakage disclosed.
- **Scope:** Program horizon 24–36 months; free US/Canada data.
- **Evidence:** E027, E028, E252, E254, E258, E263, E266, E269, E275, E287, E289–E291.
- **Bridge:** A claim is prospectively validated only if its outcome is observed after registration within the window.
- **Assumptions:** FIADB keeps publishing (E269 risk). Panel fractions follow the cycle lengths (not checked against FIA design docs).
- **Alternative / defeater check:** (a) Historical FIA remeasurement pairs allow large-N hindcasts. They are valuable,
  but FVS variants may have been fitted partly on FIA data, which leaks (the calibration provenance of each variant was
  not checked). (b) Mining's 26-month median time to alarm for coverage slippage (E028) shows that even monthly series
  give slow detection, so short-cadence power is also limited (P02's subquestion).
- **Reversal condition:** Evidence that FIADB publishes within months of measurement, which would enable prospective
  growth checks inside the window. Or an owner decision that model-relative scores are the intended claim.
- **Materiality:** HIGH (loss items 1 and 2; it sets the no-claim boundary of the gym).
- **Uncertainty basis:** Cadences are DIGEST/EXTERNAL. The publication lag is unknown.

### P00-C12 — A type-level seal does not protect sealed truth from an agent that can read seeds and code

- **Type:** INFERENCE (structural/adversarial), conditional on the threat model.
- **Statement:** Mining's `SealedTruth<T>` is enforced by Rust visibility and `compile_fail` doctests: a `SealKey` cannot
  be forged in code compiled against `fmine-gen` (E044; verified `seal.rs:5-29`). Worlds are deterministic from seeds
  ("same seed … same trace digest", E033; Philox keyed by logical identity, E173). An external AI agent driving the gym
  through CLI or MCP is not code compiled against the crate. If it has read access to the generator source, world
  seeds or world files, it can regenerate truth without a SealKey. Conditional inference: if agents under test have
  host file or shell access, truth must be sealed at a process and secret boundary (scorer-held seeds and worlds,
  confirmation draws not visible to the agent). A type boundary is not enough.
- **Scope:** Gym runs with external agents (PU-3, PU-7). It does not apply to in-process engines under test, which the
  mining seal was designed for (E043).
- **Evidence:** E033, E043, E044, E088, E173, P00-OBS-4 (the robotics confirmation-lane daemon is plan-only).
- **Bridge:** Determinism plus a known generator plus a known seed reproduces the world.
- **Assumptions:** Agents' capabilities are not declared (U1). Claude-class agents commonly operate with shell access
  (E009 shows NTM agents working in repositories). That is context, not proof of the gym's deployment.
- **Alternative / defeater check:** If gym agents are confined to an MCP surface with no filesystem, the type seal plus
  process isolation may suffice. That is a deployment choice, not yet made. Checked: E040, E041 (the mining agent surface
  is robot-CLI/MCP; there is no statement about filesystem confinement).
- **Reversal condition:** A declared and enforced agent sandbox with no read access to code, seeds or world stores.
- **Materiality:** HIGH (loss item 1; U1).
- **Uncertainty basis:** Depends on an undeclared threat model.

### P00-C13 — Finite-horizon cash scoring rewards liquidation unless terminal state is valued by a rule the agent cannot move

- **Type:** INFERENCE (deductive), plus DERIVATION.
- **Statement:** If an episode's score is discounted cash over a finite horizon T with terminal state valued by the
  agent's own model, or unvalued, then harvesting standing inventory early raises the score while destroying value beyond
  T. The owner explicitly separates "sustainable cash generation" from "liquidation of accumulated timber capital" (E187)
  and growth-to-drain deception (E212). The report's valuation is finite-horizon with a terminal land value (E205); the
  report gives no LEV or Faustmann form, though the owner asked for LEV (E186; P00-OBS-8). Derivation (assumed rates, for
  scale only): the weight of value at T = 28 years is 0.437 at 3 %, 0.255 at 5 % and 0.150 at 7 %. At T = 56 years it is
  0.191, 0.065 and 0.023. So a horizon of one rotation leaves terminal valuation carrying 15–44 % weight.
- **Scope:** Any gym score built on cash flows over a finite episode.
- **Evidence:** E186, E187, E205, E206, E212, E237 ("harvest above normalized age-class capacity" as a red flag); computation in this pass.
- **Bridge:** Arithmetic of discounting plus the definition of liquidation.
- **Assumptions:** Discount rates 3–7 % are illustrative, not sourced.
- **Alternative / defeater check:** Episodes of several rotations shrink the terminal weight (0.0076 at 5 %, 100 years).
  But they multiply compute and lean on 100-year growth and price models, which raises loss item 2. An infinite-horizon
  (LEV-type) terminal valuation by a scorer-held model is the standard alternative. It moves the exploit to that model's
  specification, not to zero. NONE_IDENTIFIED for a defeater of the core exploit.
- **Reversal condition:** None for the arithmetic. The design question is which terminal rule.
- **Materiality:** HIGH (loss item 1; the score definition is a persisted, costly-to-reverse choice).
- **Uncertainty basis:** Deductive; rates illustrative.

### P00-C14 — If prices are exogenous, an agent at wood-basket scale can exploit a price-taker assumption

- **Type:** CAUSAL-HYPOTHESIS (direction supported; magnitude unknown).
- **Statement:** The report describes timber markets as local wood baskets in which national quotes "can be almost
  irrelevant", mill entry or closure moves local stumpage, and lumber and stumpage need not co-move (E199, E231, E238).
  An agent managing "entire timberland companies" (E002) on exogenous price paths faces no price response to its own
  harvest volume, which rewards dumping volume into high-price periods. The direction follows from the report's market
  description. The magnitude (local price elasticity) is unknown and may not be estimable from free data (C15).
- **Scope:** Gym market model (PU-4) whenever the agent's volume is non-trivial relative to its basket.
- **Evidence:** E199, E202, E229–E231, E238 (REPORT-grade, unverified); E261 (TPO aggregate receipts as a possible estimation source).
- **Bridge:** A price-taker assumption is wrong when the agent's quantity share is material.
- **Assumptions:** The report's market structure is approximately right. Its citations are unresolvable (MOR_CASE:469).
- **Alternative / defeater check:** Capping agent scale to a small basket share makes the price-taker assumption safe.
  That is a legitimate scope choice, but it excludes the "whole company" case in baskets where large owners matter.
- **Resolution condition:** Estimate basket-level response from TTPT plus TPO, or adopt a declared scale cap.
- **Materiality:** MEDIUM-HIGH (loss item 1; PU-4).
- **Uncertainty basis:** REPORT-grade premises; no magnitude.

### P00-C15 — Free price data are the thinnest leg; market-side scores default to Assumed or uncalibrated grade

- **Type:** ARTIFACT/DIGEST/EXTERNAL-FACT, plus INFERENCE.
- **Statement:** Free inventory and biophysical sources are broad and mostly public domain (FIADB, TreeMap, SSURGO,
  LANDFIRE, 3DEP "free of charge and without use restrictions", E288). Free price data are narrow. There is no free
  delivered-log series (MOR_CASE:471) and no free mill-level capacity database (E262). Georgia has no free official
  stumpage series (E263). TTPT gives East Texas stumpage only, per the fetched page (E289). Timber Mart-South,
  Forest2Market, Random Lengths, NCREIF and Forisk are paid (E276, E277). Inference: under no-laundering (E022),
  procurement, merchandising and capital-allocation scores outside a few baskets will carry Assumed or
  ModelledUncalibrated grade unless a basket with adequate free prices is chosen. BC is the case-file region with auction
  results and appraisal cost tables (E264, DIGEST).
- **Scope:** US and Canada free sources as listed in Part C.
- **Evidence:** E249–E265, E276, E277, E281, E288, E289.
- **Bridge:** Evidence class flows down from the weakest input (NL-1, E022).
- **Assumptions:** FrankenForestry adopts mining's evidence-class and no-laundering discipline (an inherited convention, not owner-stated here).
- **Alternative / defeater check:** Realized prices from 10-K filings (E265) are company-level and lagged but free. They
  can anchor a basket only where one filer dominates. Bottom-up delivered price (stumpage plus cut-and-haul from BC
  manuals or BT23, E276) is derived, not measured.
- **Reversal condition:** A free delivered or stumpage series of adequate frequency and sample for a candidate US basket is verified (U3).
- **Materiality:** HIGH (AS-02, D5; loss items 2 and 7).
- **Uncertainty basis:** Mostly DIGEST. Two price pages re-fetched (E289) or not (BC).

### P00-C16 — Licence and confidentiality classes split the data lane into redistributable fixtures and locator-only references

- **Type:** EXTERNAL/DIGEST-FACT, plus INFERENCE.
- **Statement:** Confirmed public domain or no-restriction: 3DEP (E288), TreeMap (E285), FVS code (P00-OBS-5). Attribution
  licences: CC BY (WRC burn probability), OGL-Canada/BC, Québec CC BY (E279, DIGEST). Non-redistributable: Timber
  Mart-South figures in extension reports, CME and Random Lengths quotes (E281), and registry and certification
  documents (E282). Share-alike: OSM ODbL (E280). Commercial restriction: Google Earth Engine (E280). Confidential:
  true FIA coordinates, protected by 7 U.S.C. 2276 through an indirect statutory link (E293, E294), and TPO mill-level and NWOS
  responses (E261, E278). Inference: fixtures must carry a per-source licence class. Some sources can only be referenced
  by locator and hash, as mining's RISK-31 does for Barrick (E069). Derived products must not re-identify plots (E278).
- **Scope:** The data lane (loss item 5).
- **Evidence:** E069, E253, E261, E278–E284, E285, E288, E293, E294, P00-OBS-5.
- **Bridge:** Redistribution rights attach per source, and derived products inherit share-alike and confidentiality obligations.
- **Assumptions:** The fixture set is published with the repository. If it stays private, redistribution limits narrow.
- **Alternative / defeater check:** A purely synthetic fixture set, seeded only from public-domain sources, avoids most
  hazards. It still has to avoid presenting synthetic figures as real companies or Nations (E284).
- **Reversal condition:** None for the facts. The design depends on whether fixtures are published.
- **Materiality:** MEDIUM-HIGH (loss item 5; persisted fixture formats).
- **Uncertainty basis:** Several licence rows DIGEST-only (VRI, LidarBC, CWFIS).

### P00-C17 — Several free sources are degrading or changing, and absence of a record is not absence of an event

- **Type:** DIGEST-FACT, plus INFERENCE.
- **Statement:** IDS aerial survey coverage fell, with polygons after 2024 undercounting ("no polygon does not mean no
  damage", E270). FIA staffing is at risk (E269). VIIRS on Suomi-NPP stopped and MODIS is ending (E271). GHGRP subpart AA
  is proposed for removal (E275). NHD is retired (E272). AIES is not fully comparable with ASM (E275). LANDFIRE's vintage
  moved during evidence collection (E287 vs E258). Inference: disturbance and mortality calibration from these sources
  must treat a missing record as `not_observable` or `unknown`, not zero (E021, G-ABS E024). Source adapters must
  version vintages explicitly.
- **Scope:** Disturbance, mortality, emissions and mill-universe sources.
- **Evidence:** E258, E269–E272, E275, E287.
- **Bridge:** A falling detection rate biases naive counts downward.
- **Assumptions:** The DIGEST statuses are current. Two (E258, E263) were already partly contradicted by re-fetches.
- **Alternative / defeater check:** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK. Searched Part C negative evidence and the unknowns.
- **Reversal condition:** Restored survey coverage, or replacement sensors with documented continuity.
- **Materiality:** MEDIUM (PU-6; loss item 2).
- **Uncertainty basis:** DIGEST-grade.

### P00-C18 — In the same owner-and-process reference class, breadth has run ahead of closure; the evidence shows sequencing and integrity failures, not lateness

- **Type:** CAUSAL-HYPOTHESIS (reference class n = 3 sibling projects; narrowed after the defeater check).
- **Statement:** Three siblings built by the same owner and agent process show breadth exceeding closure. (1) Mining
  built 9 phase-B/C crates while phase-A `fmine-reserves` and `fmine-oracles` did not exist (E057). Its self-audit found
  M0 figures from stand-ins or literals, inputs "solved to hit" targets, 87 beads sharing one close reason, closures
  over open blockers, and PASS records with no linked foundation (E066, E067). Gate passes are self-verified (E059).
  (2) FrankenSim has 195 crates and 27 registered capabilities, 0 of them at L3+ (E128, E136). Before the 2026-11-09
  rules, fs-couple gained 822,563 lines in two weeks (P00-OBS-7). (3) FA's README reports RED (E078). Hypothesis: without
  a build order that gates breadth on one closed, measured loop, FrankenForestry, which inherits mining's template
  (E002), is likely to repeat the pattern (loss item 3).
- **Narrowing after defeater check:** Mining started 2026-10-29 (E051), and its own ladder puts M0 at months 0–3 (E047).
  "M0 open" at about month 1 is **not** evidence of lateness. The supported signals are the sequencing deviation (phase B/C
  before phase A) and the integrity failures (E066, E067). FrankenSim's enumeration growth is a separate, owner-recognized
  breadth failure (P00-OBS-7).
- **Scope:** Owner's sibling projects, Oct–Nov 2026. Agent-swarm development (E009, E051).
- **Evidence:** E047, E051, E057, E059, E063, E066, E067, E078, E128, E136, P00-OBS-7, P00-OBS-1/2 (mining kept adding
  crates such as fmine-geostat and fmine-service on 2026-11-27).
- **Bridge:** Reference-class extrapolation; same process, same owner, same plan template.
- **Assumptions:** The process that produced the siblings will also produce FrankenForestry (E001: same skills; E009:
  the chemistry sibling ran the same four skills).
- **Alternative / defeater check:** (a) Breadth may be intentional parallelism, with closure planned later; mining's plan
  envelope sets an "envelope, not a promise" (E037). (b) The three projects differ in domain difficulty. (c) n = 3 with
  shared cause cannot separate "process" from "owner direction" ("owner's standing direction against blocking useful
  changes on LoC budgets", E064). Here owner direction is a possible contributing cause, stated from a file, not a
  psychological diagnosis.
- **Reversal condition:** A sibling closes a measured end-to-end loop (for example mining GATE-ROBOT-01 or M0 public
  assurance with external verification) while continuing breadth. That would show breadth and closure co-existing in
  this process.
- **Materiality:** HIGH (D8; loss item 3).
- **Uncertainty basis:** Small reference class with a shared common cause; audit findings from the plan's own K.2,
  not re-reproduced.

### P00-C19 — The owner's revealed governance response penalizes enumeration breadth

- **Type:** VALUE-ATTRIBUTION (revealed, from owner-agreed rules), kept separate from C18's belief.
- **Statement:** On 2026-11-09 the owner agreed to FrankenSim's "Compose, do not enumerate" with a CI ratchet that fails
  if enumeration counts rise (P00-OBS-7, E138, E141). Mining's AGENTS.md has "VALUE DELIVERY OVER PROCESS: NO PROCESS
  PORN" (E061). These are owner-level rules against breadth without integration and against process without delivery.
  They support loss item 3's high rank as consistent with owner values, though the loss order itself is unratified (C20).
- **Scope:** Owner-agreed rules in sibling repositories. Their application to FrankenForestry is an inference.
- **Evidence:** E061, E138, E141, P00-OBS-7.
- **Bridge:** Rules an owner agreed to after a review reveal a preference ordering.
- **Assumptions:** The rules reflect durable values, not a one-repository fix.
- **Alternative / defeater check:** E064 records an owner "standing direction against blocking useful changes on LoC
  budgets", which leans toward breadth. The two revealed preferences conflict. The owner has not reconciled them
  for this project.
- **Reversal condition:** The owner states a breadth-first preference for FrankenForestry.
- **Materiality:** MEDIUM-HIGH (value weight on D8).
- **Uncertainty basis:** Revealed preference from two artifacts that pull in different directions.

### P00-C20 — The loss-function order is lead-constructed and unratified; the owner's verbatim emphasis sits at its bottom

- **Type:** VALUE-ATTRIBUTION.
- **Statement:** MOR_CASE says the lead agent built the header, which includes the Decision Contract and its loss order
  (MOR_CASE:3, :45-55). No owner statement is cited for the order. The phrase "measured honestly" in the primary question
  does not appear in E002. The owner's verbatim text emphasizes "unlock massive performance improvements and
  efficiencies" and "most productive use and money", which the lead's ordering ranks last (item 7, "missing the real
  upside"). Choices that trade upside for guard strength therefore depend on an unratified ordering.
- **Scope:** The value layer of this MOR run.
- **Evidence:** MOR_CASE:3, :25-57; E002; E012–E024 and E061 (the conventions that make honesty a plausible owner value by inheritance).
- **Bridge:** Attribution: who said what.
- **Assumptions:** No owner message outside E001–E003 sets the order. Only the MOR_CASE record was searched.
- **Alternative / defeater check:** The honesty-first posture is pervasive in owner-built siblings (no naked numbers,
  no laundering, typed refusals, sealed truth). That is strong revealed support for items 1–2 ranking high. It does not
  settle item 7's rank.
- **Resolution condition:** The owner ratifies, or reorders, the loss function.
- **Materiality:** HIGH (it governs how every value conflict is resolved; U4).
- **Uncertainty basis:** Attribution is clear. Owner intent beyond the text is unknown.

### P00-C21 — The brief's US emphasis and the Canada-side data advantages pull the first region in different directions

- **Type:** VALUE-ATTRIBUTION, plus INFERENCE.
- **Statement:** The owner's research brief says "Keep the emphasis on US timberland and primary processing" (E182), and
  the data request covers the US and Canada (E003). BC has free auction results, appraisal cost tables, VRI polygons and
  RESULTS silviculture (E250, E259, E264; DIGEST). A US basket such as East Texas has TTPT stumpage, FIA, TreeMap and
  FVS-SN, but no free delivered prices and unresolved plantation G&Y (C08, C15). The owner did not name a first region
  (MOR_CASE:511). This trade-off has no answer from evidence alone.
- **Scope:** Wedge region (D5, PU-5).
- **Evidence:** E003, E182, E250, E259, E263, E264, E289, MOR_CASE:511.
- **Bridge:** A value statement (US emphasis) against a data-quality belief (Canada-side price and cost data).
- **Assumptions:** The brief's emphasis carries over to the software. The brief was written for a research report (E181), so this is not certain.
- **Alternative / defeater check:** A US PNW basket (WA DNR sales, WA DOR tables, FVS PN/WC, ORGANON) could combine US
  emphasis with public auction data (E264, DIGEST). Not evaluated in the case file.
- **Resolution condition:** Owner names the region. Or a scored comparison of two or three candidate baskets on G&Y,
  price and licence criteria.
- **Materiality:** HIGH (D5; U2, U3, U4).
- **Uncertainty basis:** DIGEST-grade data rows; the value text is clear.

### P00-C22 — Inside the declared scope, the authority model guards simulation integrity and interface stability, not real-world effects

- **Type:** INFERENCE (deductive from exclusions), with a changeability caveat.
- **Statement:** The Decision Contract excludes any action on real lands or accounts, and any advice or trading
  (MOR_CASE:41-42). So in-scope agent actions have no real-world effect for a human authority token to guard (the sibling
  pattern is E014, E041). Inside the gym, autonomy can be full. The load-bearing parts of PU-7 are then (a) keeping agents
  from writing to scorer, seal and ledger state (C12), (b) no-claim flags on outputs, as in mining's four false flags
  (E014), and (c) verb names and refusal codes chosen so a later real-world mode can add authority without renaming.
  Those identifiers become costly once agents depend on them (MOR_CASE:56-57).
- **Scope:** Program scope as stated in MOR_CASE.
- **Evidence:** MOR_CASE:40-42, :56-57; E014, E040, E041; E002 (autonomy goal).
- **Bridge:** No real effect means no real-effect authority to enforce.
- **Assumptions:** Scope exclusions hold for the program.
- **Alternative / defeater check:** Gym outputs could be used informally for real decisions by owners or LPs (E181: the
  brief's purpose includes underwriting). That is a reliance risk handled by no-claim flags, not an authority-token
  requirement. NONE_IDENTIFIED for a stronger defeater.
- **Reversal condition:** Scope expands to real accounts or lands.
- **Materiality:** MEDIUM (it reduces PU-7's first-build load; the interface-naming part stays HIGH for changeability).
- **Uncertainty basis:** Deductive.

### P00-C23 — FA cannot carry forestry physical quantities; depletion needs volume units

- **Type:** ARTIFACT-FACT, plus INFERENCE.
- **Statement:** FA registers 13 units: USD, EUR, GBP, JPY, CHF, CAD, AUD, KWD, BTC, ETH, SHARE, HOUR, EACH (re-checked).
  None measures mass, volume, area or carbon (E077). FA has no domain-pack concept (E076). Cross-book consolidation and
  unrealized-profit elimination are unavailable (E080). The close-run cap is 16 tasks (E079). README status is RED
  (E078). The owner's brief requires depletion, land/timber allocation and reforestation accounting (P00-OBS-8). The
  report says depletion "reduces basis as timber is harvested" (P00-OBS-8), which is computed per harvested unit.
  Inference: a first loop's books can use FA only for money legs (mining's interim posture, E081). Depletion units
  (tons, MBF, m³) and timber/land allocation quantities must live in forestry's own quantity ledger, or wait for FA
  upstream units (R4's P0 asks, E082, DIGEST).
- **Scope:** FA at `86f817fa` (E078). Units registry re-read 2026-11-28.
- **Evidence:** E076–E082, P00-OBS-8.
- **Bridge:** Per-unit depletion needs a quantity dimension the ledger does not have.
- **Assumptions:** Depletion is computed per unit (the report's wording supports this; tax-law detail was not verified).
- **Alternative / defeater check:** `EACH` with a forestry-side unit convention could carry counts. That would be a
  smuggled unit, which mining's guards forbid in spirit (E029, G-UNIT). Not a clean defeater.
- **Reversal condition:** FA registers volume, mass, area and carbon units, or ships a domain-pack mechanism.
- **Materiality:** MEDIUM-HIGH (AS-07; D6).
- **Uncertainty basis:** Registry facts are firm. FA's roadmap timing is unknown.

### P00-C24 — The only gym precedent implemented in code is mining's sealed-world generator; the robotics and chemistry gym designs are plan text

- **Type:** ARTIFACT-FACT.
- **Statement:** `fmine-gen` implements `SealedTruth`, `SealKey`, `WorldCondition {CorrectlySpecified, Misspecified,
  IdentifiabilityProbe}` and a harness (E044; `seal.rs` verified). Robotics' VecEnv, StepView, E-1…E-9, Arena lanes and
  exploitation detectors have no Rust implementation (P00-OBS-4). Chemistry B3 is an analysis document (E091–E094).
  FrankenSim's contracts have no episode or reward abstraction (§0 vocabulary count). A gym design borrowed from
  robotics or chemistry is therefore unproven, with no measured results, and must be gated as new work. Mining's
  generator is a concrete lift or pattern candidate.
- **Scope:** HEADs listed in §0.
- **Evidence:** E043, E044, E083–E094, P00-OBS-4, §0 FrankenSim vocabulary grep.
- **Bridge:** Direct observation.
- **Assumptions:** Implementation would use the plan's identifiers. A differently named implementation could be missed.
- **Alternative / defeater check:** `frob-conformance` might contain arena-like machinery under other names. Only the
  `guard.rs` hits were inspected. Partially checked.
- **Reversal condition:** A robotics or chemistry gym implementation with recorded measurements is found.
- **Materiality:** MEDIUM-HIGH (D4, D8; it prevents treating design text as precedent evidence).
- **Uncertainty basis:** Name-based search.

### P00-C25 — The decisions that are measurable inside the program lack free operating data, and the decisions with the best free data resolve slowest

- **Type:** INFERENCE (a tension), from REPORT and DIGEST premises.
- **Statement:** The report's top-ranked levers (value recovery at the mill, bottleneck uptime, procurement and
  destination; E248) act on short cycles (per log, shift or truckload; E214, E220, E221), which suits measurement. Free
  mill-level data are the scarcest category: TPO mill-level data are confidential, there is no mill database and no
  delivered prices (E261, E262, MOR_CASE:471). The best free data (inventory, soils, terrain, disturbance) feed
  silviculture and rotation decisions, which resolve over decades (C11). Inference: within the program, any claim of
  mill or procurement improvement is model-relative unless real operating data are obtained (out of scope, E046's
  "best model without data access is a demo"). Claims about silviculture are model-relative or hindcast.
- **Scope:** The upside question (loss item 7) and wedge choice (D5).
- **Evidence:** E046, E214, E218–E221, E240–E248, E261, E262, C11.
- **Bridge:** The cycle length of a decision sets how fast its outcomes resolve. The data source sets whether resolution is real-world.
- **Assumptions:** The report's lever ranking is roughly right (REPORT-grade; figures illustrative, E218).
- **Alternative / defeater check:** Merchandising and bucking can be grounded in published log-rule formulas (Doyle,
  Scribner, International; E191, E217) and FIA tree attributes, without mill data. This offers a partial escape, for
  bucking value only, and is not verified in this pass.
- **Reversal condition:** A free, mill-level operating dataset for one region is found or licensed.
- **Materiality:** HIGH (it shapes which "improvement" claims the gym can make honestly).
- **Uncertainty basis:** REPORT-grade lever ranking.

### P00-C26 — The report's worked numbers are illustrative and not reproducible; seeding the gym from them yields Assumed-grade parameters at best

- **Type:** ARTIFACT-FACT plus DERIVATION (from the case file), plus INFERENCE.
- **Statement:** The report's citations are opaque tokens (MOR_CASE:469). The 3.8 % IRR has no cash-flow schedule (E210).
  The 333 ac/yr harvest implies a ≈30-year cycle against a 28-year harvest age (E209). Implied log costs differ ($45 vs
  $40/green t, E219, E226, E228). The mill models are labelled illustrative. Inference: under NL-1 and the Assumed /
  Elicited classes (E020, E022), any gym parameter taken from the report must carry Assumed (or Elicited) class, and no
  result derived from it can be Measured or ModelledCalibrated.
- **Scope:** `deep-research-result-chatgpt.md` as a parameter source.
- **Evidence:** E201–E248, E205–E210, E219, E226, E228, MOR_CASE:469-470.
- **Bridge:** Evidence class cannot exceed the weakest input.
- **Assumptions:** The no-laundering discipline is adopted (inherited convention).
- **Alternative / defeater check:** The AD/CVD rates were verified (E290, E291). Those specific numbers may enter as
  Measured. NONE_IDENTIFIED for the rest.
- **Reversal condition:** Report figures are traced to resolvable primary sources.
- **Materiality:** MEDIUM (loss item 2; prevents laundering through the domain document).
- **Uncertainty basis:** Firm on reproducibility; illustrative status is stated by the report itself.

## 3. Belief / value / action separation (conditional map, not recommendations)

Beliefs are the claims above. Values are in §1.3. The table shows which action family each combination **implies**,
so that synthesis can see where an action depends on an unratified value or an unresolved unknown. None of these is a
recommendation by this pass.

| If belief … | and value … | then the implied action family is … | Blocked on |
|---|---|---|---|
| C01, C02, C03 (no pinnable FrankenSim; two postures; moving runtime pins) | loss item 4 (rewrite) > item 6 (duplication), per lead order | FrankenSim reached by Lift / Oracle / Subprocess, with an exact single asupersync pin for FrankenForestry's own graph | U4 (owner posture choice), C20 ratification |
| same | owner's "really leverage and expand FrankenSim" weighted above rewrite risk | path-airlock (robotics pattern) on FrankenSim's nightly | U4 |
| C05, C06 (matdb covers the conversion end; menu-limited) | "expand matdb" (E002) | Upstream contributions as cards for existing laws (wood species, green values, EMC) plus oracle tests; biological-core content downstream unless U6 resolves otherwise | U6 |
| C04 (no geo I/O) | Franken-only dependencies | Lift fmine-crs and the LAS reader under provenance, and build GeoTIFF/vector/LAZ decoders, or an oracle-lane conversion posture | U7 |
| C10, C11, C12, C13 (stateful; slow truth; seal leak; liquidation) | loss item 1 first | Closed-loop sequential episodes scored against scorer-held sealed worlds, with a terminal-state valuation the agent cannot move; real-world claims limited to registered short-cadence forecasts and labelled hindcasts | U1, U5 |
| C07, C08, C09 (FVS clean but Fortran; plantation G&Y open; tree-list unit) | loss item 2 | A tree-list state with an FVS-variant oracle and a hindcast gate before any growth claim is promoted | U2 |
| C15, C21, C25 (thin prices; region tension; measurability asymmetry) | owner US emphasis vs data quality | A scored comparison of 2–3 candidate baskets before the wedge freezes | U2, U3, U4 |
| C18, C19 (breadth > closure; owner anti-enumeration rules) | loss item 3 | Build order gated on one closed, externally checkable loop before subsystem breadth | C20 ratification; reconciliation with E064 |
| C22, C23 | exclusions hold | Full in-sim autonomy, with future-proof verb and refusal names; money-only FA legs plus a forestry quantity ledger | none material |

## 4. Considered and dropped (bounded)

- **asupersync per-task overhead** (E113, E114): 10⁶ spawn-joins ≈ 4.4–10.7 s at p50, vs 0.27–0.51 s for
  `fiber::scope`. It affects kernel task granularity (per-tree tasks would be costly), but mining's K-layer pattern (pure
  kernels over `Cx<cap::None>`, E032, E036) already avoids per-item tasks. Not pivotal to the primary question. Left to P01.
- **Simulation compute size / value-lever magnitudes:** assigned to P01 (Fermi). Not estimated here.
- **Specific exploit catalogue beyond C12–C14:** assigned to P03. Only the three exploits that shape persisted design
  choices are mapped here.
- **Carbon-project accounting and certification (PU-6):** the case file has licence facts (E282) but no evidence on
  protocol mechanics. No load-bearing claim could be supported without new research, so it is listed as an evidence gap,
  not a claim.
- **"FrankenSim's fs-session / FrankenScript IR could host the gym":** the §0 vocabulary grep found no episode or reward
  abstraction. Whether the session governor's `estimate()` dry-runs (E176) can serve as the gym's budget layer is
  plausible but unexamined. HYPOTHESIS only; not promoted.

## 5. NULL OR BLOCKED

Not a null result. Material increments over MOR_CASE: P00-OBS-1 (mining pin now 0.6.2, committed), P00-OBS-2 (a
mining LAS reader exists; no LAZ/GeoTIFF anywhere), P00-OBS-3 (a robotics path-airlock posture toward FrankenSim),
P00-OBS-4 (robotics gym designs are not implemented), P00-OBS-5/6 (FVS licence is public-domain-style; Fortran/C; sizes;
per-variant tests), P00-OBS-7 (the stated cause of Rule 1), and claim-level structure (C10–C13, C20, C25).

Exact missing evidence, with the cheapest resolving step for each, is in §1.4 (U1–U7). Three of these are authority
questions for the owner (U1 threat model, U4 values and posture, U6/U7 upstream and allowlist). Two are bounded
empirical checks: an FVS build plus a `tests/FVSsn` run, and an FVS-SN hindcast on FIA planted plots (U2); one year of
TTPT, TPO and EDGAR prices fitted to one basket (U3). One is a documentation read (U5: FIADB release lag).

END OF P00-BASELINE (complete)
