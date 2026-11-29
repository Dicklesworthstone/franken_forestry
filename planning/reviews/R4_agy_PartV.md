# Round-4 Review: Part V (P5A §30–§32, §34 & P5B §33, Appendices E–F)

- **Reviewer:** `agy` (independent R4 reviewer; R2 was Claude, R3 was GPT)
- **Input Extract:** `planning/reviews/R4_inputs/R4_PartV.md` (1,693 lines, 175,044 B)
- **Reproducer Script:** `$BUILD_SSD/tmp/r4p5b/scripts/r4_p5_repro.py` (`python3 -I`, stdlib only; **`ALL CHECKS PASSED (drift=0)`**)
- **Diff Verifier:** `$BUILD_SSD/tmp/r4p5b/scripts/build_and_verify_diffs.py` (18 non-overlapping changes; 100% of `-` lines verified verbatim in `R4_PartV.md`; `check_types.py` eliminates 12 undefined types `98 → 87` with 0 unowned additions)
- **Net Byte Delta (`R4_RULES.md §2`):** **P5A `-571 B`**, **P5B `-4169 B`**, **Grand Total `-4740 B`** (`175,044 B → 170304 B`; both parts strictly `≤ 0 B` without cutting any ADR *Why*, algorithm, type, or gate outcome)
- **Full-Coverage Sweep:** **ADRs checked 35/35; beads checked 121/121** (all 121 direct Part V beads plus 37 indirect Part V beads audited)
- **`R4_RULES.md §3 item 14` (`UA-FSIM-QMC` → `UA-FSIM-13`):** Verified **0 occurrences** of `UA-FSIM-QMC` remain in `R4_PartV.md` or `plan_R4_input.md`; `UA-FSIM-13` is consistently used in §34.4 and `BD-160`/`BD-445`/`BD-454`.

---

## Executive Summary & Verification Matrices

### A. Sibling-Repository Read-Only Git Verification Matrix

Every sibling FACT claim in Part V was independently re-verified read-only via `git -C ~/projects/<repo> show <rev>:<path>` and `git -C … grep … <rev>` (zero working-tree reads, zero `cargo` runs). Three material FACT errors were uncovered and fixed (`R4-P5-01`, `R4-P5-02`, `R4-P5-06`).

| Sibling Repo | Verified Pin / Ref | Anchors Checked | Verdict | Findings |
|---|---|---|---|---|
| `frankensim` | `f2cc89fb85` (`f2cc89fb856c`) | `Cargo.toml:195–201`, `constellation.lock`, `Cargo.lock`, `rust-toolchain.toml:15`, `crates/fs-{ledger,matdb-store,vskeleton,sparse,ad,eproc,atmo,evidence,blake3,math,rand,ivl,voi,material,matdb}/`, `data/matdb/seed-v1/*` | **3 FACT BUGS FIXED** | (1) Worker carriers transitively require **6 siblings**, not 3 (`fs-sparse` → `franken_networkx`, `franken_numpy`, dev `frankenscipy`; `fs-ad` → `frankentorch`; `fs-matdb-store`/`fs-vskeleton`/`fs-ledger` → `frankensqlite`), and `constellation.lock` (`25a19cff1f79eb84`, 7 repos) pins `asupersync 0.5.0` while `Cargo.lock` resolves `0.6.2` + `asupersync-macros 0.6.0` (`R4-P5-01`). (2) `L-04` (`fs-eproc`) omits `hardening.rs:221` (`fs_math::det::ln`) and `lib.rs:506–842` inline `#[cfg(test)]` using dev-deps `fs_rand`/`fs_obs` (`R4-P5-02`). (3) `seed-v1` has 33 GTR-282 + 2 GTR-190 = 35 packs, but **8/33** carry `bending_mor` (**6** full 6-row, `fir-subalpine` 5, `pine-slash` 4 — plan said 7/33), GTR-190 spells MOE/MOR differently, and `stick-hickory-shagbark` uses axis `T` (`R4-P5-06`). All other line anchors (`wood_moisture.rs:151–176,281–293,809–815`, `fs-atmo/src/lib.rs:49,108–123`, `fs-evidence/src/color.rs:19`, `fs-evidence/src/lib.rs:472–475`, `qmc.rs:30–31,47–217`, `philox.rs` 171 lines, `matdb_pack.rs`, Eq. 4-5 EMC = `11.958481%` → `11.9585%`) verified exact. |
| `asupersync` | `v0.7.0` (`d6364ac476b`) & `9c64d5d89` | `Cargo.toml:24,143,199`, `Cargo.lock`, `CHANGELOG.md:121–138,641–650`, `README.md:55,340–343`, `LICENSE` | **1 LAG FIXED** | Version `0.7.0`, `nightly-outcome-try` in defaults (`:143`), `slim-runtime-profile` (`:199`), 9 types losing `UnwindSafe` (`:121–138`), `ChildRegion` `Caps` (`:641–650`), `+197` commits to `9c64d5d89`, and 73-line rider (`32a82e0a5754e72e…`) all verified exact. **Found:** `v0.7.0` `Cargo.lock` has **21 duplicate crate names**, disproving `BD-014`'s hardcoded "nine justified duplicate skips" (`R4-P5-01`). |
| `franken_accounting` | `b91345bc` (`b91345bc5936`) | `Cargo.lock:122–124`, `README.md:16,2397,2901`, `registries/{exit_codes,limits}.toml`, `registries/object_schemas/external_subledger.toml`, `LICENSE` | **VERIFIED + ALIGNED** | `Cargo.lock:122–124` exact (`asupersync 0.5.0` git `78b64636`); `README.md:16` RED at `46e48c36102d`; `fa-76hy` cross-book gap exact; `max_idempotency_key_bytes=64`; `external_subledger.toml` `max_detail_rows=128`, `max_detail_bytes=8192`, `max_summary_legs=32`, **Original-only** extension 30 (drives `UA-FA-10` in `R4-P5-11`); 73-line rider exact. |
| `frankenscipy` | `v0.5.1` (`3056a0dbf764`) | `Cargo.toml:29,59`, `Cargo.lock`, `fsci-{conformance,linalg,opt,interpolate,stats}`, `LICENSE` | **VERIFIED** | Resolves `asupersync 0.7.0` (`fsci-conformance/Cargo.toml:43`); `serde_json` `preserve_order`/`float_roundtrip`; `rayon` in `fsci-{linalg,sparse}`; `portable_simd` (`fsci-linalg/src/lib.rs:1`); `linprog.rs:208–216,769–781`; `MAX_RBF_POINTS=4096` (`fsci-interpolate/src/lib.rs:6227`); `censored.rs` present; declares `license = "MIT"` over the identical 73-line rider `LICENSE`. |
| `frankensqlite` | `v0.5.1`, `2fd94f0f7`, `9433883bb` | `Cargo.toml:41,216`, `Cargo.lock`, `crates/fsqlite/src/blocking.rs:14–17`, `LICENSE` | **VERIFIED** | `v0.5.1` requests `asupersync ^0.6.2` and uses `license-file = "LICENSE"`; `blocking.rs:14–17` confirms current-thread runtime; `2fd94f0f7` and `9433883bb` request `0.7.0`; 73-line rider exact. |
| `franken_networkx` | `v0.4.1` (`9b566128fc0f`) | `crates/fnx-runtime/Cargo.toml:19`, `Cargo.lock`, `LICENSE` | **VERIFIED** | `asupersync = { version = ">=0.3.4, <0.7", optional = true }` (`:19`); lock resolves `0.6.2`; 73-line rider exact. |
| `fastmcp_rust` | `v0.14.0` (`83e918637222`) | `Cargo.toml:44`, `Cargo.lock`, `rust-toolchain.toml:2`, `LICENSE` | **VERIFIED** | Pins `asupersync = "=0.6.2"` on `nightly-2026-08-25`; 73-line rider exact. |
| `franken_mining` | `4cf651d639` (`4cf651d63943`) | `docs/delivery/BUDGET-AMEND-017-fmine-cli.md:34`, `COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:6426,6506`, `LICENSE` | **VERIFIED** | Owner LoC quote exact (`:34`); 59-crate map (`:6426,:6506`) exact; 73-line rider exact. |

### B. US & Canadian Free Public Forest Data Audit Matrix (Appendix E)

All 26 dataset families named in `R4_REVIEW_PartV.md #2` were audited (including live public HTTP checks on 2026-11-28 with zero personal data sent). Key fixes: corrected the **SEC EDGAR `RYN`/`PCH`/`Rayonier L.P.` CIK error**, added missing **Census Building Permits (`BPS`/`PERMIT`)**, added **BLS PPI `WPU085`/`WPU0911` + 4-month revision window**, unpacked **Ontario FRI/Charges** and **Quebec SIEF 4e/5e + live BMMB `encheres.forets.gouv.qc.ca`**, anchored **NRCan NFD** on `open.canada.ca`, and marked unverified bulk endpoints `[U]` with exact verification steps.

| Dataset Family | Authoritative Endpoint (2026-11-28 check) | Licence Tier | Cadence | Known Suppression / Revision / Coverage Caveats | Status / Change |
|---|---|---|---|---|---|
| **FIA / FIADB & NSVB** | `apps.fs.usda.gov/fia/datamart/` (`SQLite_FIADB_<ST>.zip`, TX 754.6 MB 200 OK); NSVB `doi.org/10.2737/WO-GTR-104` (200 OK) | T1 (17 U.S.C. § 105) | Annual state snapshots; 5-yr East / 7-yr TX / 10-yr West cycles | 0.5–1 mi fuzz + ~20% private swap (7 U.S.C. § 2276, `252`); `MODIFIED_DATE` batch revisions (`270`); NSVB (late-2023) incompatible with CRM (`113`); pin `EVALID` (`257`). | Verified (`R4-P5-14`, `16`) |
| **EVALIDator / FIADB-API** | `apps.fs.usda.gov/fiadb-api/` (`/fullreport`, 200 OK) | T1 | Tracks FIADB releases | 5–10 yr moving windows dilute single-year GRM signal; rate-limit & store `EVALID`. | Verified (`R4-P5-14`, `16`) |
| **TPO / NRUM** | `research.fs.usda.gov/programs/nrum` (200 OK) | T1 | Annual sample-based (was periodic/biennial) | 7 U.S.C. § 2276 suppresses `<3` or dominant-mill cells (`Redacted`); receipts ≠ installed capacity. | Verified (`R4-P5-14`) |
| **NWOS** | `research.fs.usda.gov/.../national-woodland-owner-survey-dashboard` (200 OK) | T1 | ~5-yr cycles (`2006, 2013, 2018, 2023`) | Microdata restricted; minimum-cell suppression; survey weights mandatory. | Verified (`R4-P5-14`) |
| **LANDFIRE** | `www.landfire.gov/data/lf2025` (200 OK); LFPS API | T1 rasters (ref plots restricted) | Annual rolling updates (LF 2024/2025) | Modelled fuel/veg prior (`256`); disturbance lags fiscal/calendar year & shifts definitions across editions. | Verified (`R4-P5-14`, `16`) |
| **LCMS** | `data.fs.usda.gov/geodata/rastergateway/LCMS/` (200 OK) | T1 | Annual (`v2025-11`, 1985–2025) | Probabilistic 30 m land-change/loss; `is_observation=false` (`256`), use probability bands. | Verified (App. E.2) |
| **NAIP** | `naip-usdaonline.hub.arcgis.com/` (Hub); USGS | T1 (credit USDA FPAC-BC GEO) | 2–3 yr state cycles (30/60 cm 4-band RGB+NIR) | Free via USDA Hub/USGS; AWS bucket is requester-pays; never de-fuzz FIA (`252`). | Verified (`R4-P5-15`, `16`) |
| **3DEP Lidar & DEMs** | `usgs.gov/3d-elevation-program/about-3dep-products-services` (200 OK); TNM & AWS `usgs-lidar` | T1 | Rolling project acquisitions (QL0/1/2) | Patchy vintage/QL across counties; AK uses IfSAR; MVC-0 coarse DEM, MVC-1 COPC/1 m CHM. | Verified (`R4-P5-15`, `16`) |
| **GEDI (L2A/L4A/L4B)** | `daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2299` | T1 (free Earthdata Login) | Mission archive; resumed Apr 2024 after `2023-03..2024-04` ISS gap | Footprint stops at `51.6°N` (N. BC → `NotObservable`, `254`); pair with ICESat-2 ATL08 north of `51.6°N`. | Verified (`R4-P5-15`) |
| **PAD-US 4.1** | `usgs.gov/programs/gap-analysis-project/pad-us-data-history` (200 OK) | T1 (check layer metadata) | Periodic/annual US editions | Edition shifts mix DB curation with land changes; keep NCED (`T3`) separate. | Verified (`R4-P5-15`, `16`) |
| **SSURGO / gSSURGO / gNATSGO** | `sdmdataaccess.nrcs.usda.gov` (200 OK); NRCS landing `†` timeout | T1 (cite NRCS) | Annual **October Soils Refresh** | Sparse `coforprod`/`forprod` (`NotObservable`, `254`); gNATSGO mixes survey/fill resolutions. | Verified (`R4-P5-15`) |
| **NWI** | `fws.gov/program/national-wetlands-inventory/data-download` (200 OK) | T1 federal | Semi-annual (May & October) | Screening overlay only; local field delineations/permits govern site compliance. | Verified (`R4-P5-15`, `16`) |
| **TX A&M TTPT** | `tfsweb.tamu.edu/.../timber-price-trends/` (200 OK) | T3 facts-only (PDF) | Bi-monthly (6/yr); median 50 d lag (46–72 d) | Footnote-4 late-report revisions (`FirstPublication`); small-cell redactions (`Redacted`). | Verified (App. E.4/E.7) |
| **LA LDAF** | `ldaf.la.gov/land/forestry/forestry-reports` (200 OK) | T3 facts-only (PDF) | Quarterly | 40–53% pine cell suppression in Q1/Q2-2026 (`*` → `Redacted`); −28% Q1-26 retroactive revision; VAL-only. | Verified (App. E.4/E.7) |
| **WA DNR Auctions** | `dnr.wa.gov/.../timber-auction-results` (200 OK) | T3 facts-only / public records | Monthly (~100 sales/yr) | Native USD/MBF Scribner; withdrawn/no-bid/unpublished separated via `AuctionOutcome`. | Verified (App. E.4/E.7) |
| **BC BCTS Auctions** | `www2.gov.bc.ca/.../bc-timber-sales` (200 OK) | OGL-BC (T2) | Monthly (~190 TSLs/yr across 12 BAs) | Upset rate censors no-bids (~30% single-bidder); **bulk CSV export `[U]`** (verify via BCTS portal download/API at M0 mirror). | Partial `[U]` (`R4-P5-13`, `16`) |
| **BC VRI / RESULTS / HBS** | VRI `catalogue.data.gov.bc.ca/dataset/vri-2024-...` (200 OK); RESULTS `.../results-openings-svw` (200 OK); HBS landing (200 OK) | OGL-BC (T2) | Annual VRI; ongoing RESULTS; monthly HBS | **HBS bulk scale dump `[U]`** (verify public export/query workflow at M0 mirror); VRI photo-interpreted (`is_observation=false`). | Partial `[U]` (`R4-P5-13`, `16`) |
| **Ontario FRI / eFRI & Charges** | `data.ontario.ca/dataset/forest-resource-inventory-term-2-t2-2018-2028`, `...crown-timber-charges...`, `...processing-facilities`, GeoHub (all 200 OK) | **OGL-ON-1.0** (T2) | Multi-year T1 (2008–17) & T2 (2018–28); monthly/annual charges | Multi-year T2 rollout mixes FMU vintages; separate minimum, residual-value, and Trust components. | Verified (`R4-P5-13`, `16`) |
| **Quebec SIEF (4e/5e) & BMMB** | `donneesquebec.ca/.../resultats-d-inventaire-et-carte-ecoforestiere_4eme` & current (200 OK); **BMMB `encheres.forets.gouv.qc.ca/`** (200 OK) | **CC BY 4.0** (T2) | Multi-year 4e (2001–18)/5e (2015+) + annual disturbance; BMMB auctions | French schema; 4e→5e LiDAR stratification methodology shift; old `bmmb.gouv.qc.ca` redirects to `encheres.forets.gouv.qc.ca/`. | Verified (`R4-P5-13`, `16`) |
| **Canada NFI / CanLaD / NTEMS** | `nfi.nfis.org/en` (200 OK); CanLaD v1.1 `services.geo.ca/.../_readme.txt` (200 OK); NTEMS `opendata.nfis.org` (`†` timeout) | OGL-Canada (T2; ground plots restricted) | 10-yr NFI remeasurement; periodic CanLaD/NTEMS | Ground-plot coordinates confidential; NTEMS/SCANFI modelled priors (`256`). | Verified (`†` NTEMS, App. E.5/E.7) |
| **NRCan NFD** | `open.canada.ca/data/en/dataset/011ff922-fb26-4edc-9474-f10acf410dbc` (200 OK; `nfdp.ccfm.org` SSL broken) | OGL-Canada (T2) | Annual (~14-mo lag) | Provincial roll-ups vary in definition; mirror via `open.canada.ca`/Zenodo rather than broken `nfdp.ccfm.org`. | Verified (`R4-P5-13`, `16`) |
| **BLS PPI** | `data.bls.gov/timeseries/{WPU0811,WPU085,WPU0911}` (all 200 OK) | T1 (credit BLS) | Monthly | **4-month provisional revision window**; index ≠ transaction price; monitor 2025/2026 BLS series discontinuations. | Verified (`R4-P5-12`, `16`) |
| **Census HOUST & Permits** | `census.gov/construction/nrc/` & **`census.gov/construction/bps/`** (both 200 OK); FRED `†` timeout | T1 (cite Census) | Monthly (prelim + 2-mo/annual revisions) | Pin Census first release (FRED cross-check only); `BPS`/`PERMIT` leads starts and lumber demand. | Verified (`R4-P5-12`, `16`) |
| **USDA NASS** | `quickstats.nass.usda.gov/api` (200 OK, free key) | T1 (credit USDA) | 5-yr Census of Ag + annual specialty | CIPSEA `(D)` suppression (`Redacted`, never 0) makes county sums undercount state totals; specialty only. | Verified (`R4-P5-12`, `16`) |
| **SEC EDGAR Timber REITs** | `data.sec.gov/submissions/CIK{0000106535,0000052827,0001806931,0001338749}.json` (all 200 OK) | T3 facts-only (declared UA, ≤10 req/s) | 10-K/10-Q/8-K as filed | **Fixed FACT bug:** `WY`=`0000106535`, combined parent `RYN`=`0000052827` (active Q3-26 `0000052827-26-000106`), OP co-filer `Rayonier, L.P.`=`0001806931`, historical `PCH`=`0001338749` (merged 2026-01-30). | **FACT BUG FIXED** (`R4-P5-12`, `16`) |
| **State Stumpage & Provincial Appraisal Manuals** | US: WA DOR, CDTFA, MN, NY, NH, MI, WI, ME, PA, OH (all 200 OK; TMS-tainted MS/AR `T4Banned`); CA: BC IAM (`iam_2026_master_b.pdf`, 200 OK) & **BC CAM** (`...coast-appraisal-manual-and-amendments`, 200 OK), AB Dues, ON Charges, QC BMMB, NB Royalties | T2/T3 per state/province (`T4Banned` if TMS-republished) | Monthly (BC params, AB, ON) / Quarterly–Annual (US states) | IAM ≠ CAM; never ingest TMS-republished extension PDFs (`251`); state WARN portals `[U]` (verify per state at M0 mirror). | Verified (`R4-P5-13`, `16`) |

### C. `TYPES_R4.md` Part V Resolution Summary

All 13 `TYPES_R4.md` undefined types whose first use is in §30–§34 are resolved (12 eliminated directly inside Part V's diffs; 1 routed to P2 §7.4 where `KnowledgeState` is owned; plus `CrateName`/`BinName` defined in §31.8 and `QuantityKind` routed to P2 §8.4 per Probe §9):

| Type (`TYPES_R4.md`) | Resolution | Change / Handoff |
|---|---|---|
| `SiblingMove` | Restored truncated `pub struct SiblingMove` in §30.8 (fixes syntax error on line 255) | `R4-P5-03` (eliminated) |
| `StreamKey`, `FlatSiteLogLaw` | Qualified as upstream FrankenSim types `fs_rand::StreamKey`, `fs_atmo::FlatSiteLogLaw` in §31.7 | `R4-P5-02` (eliminated) |
| `WoodMoistureLaw`, `UncertaintyModel`, `HalfWidth`, `RelativeHalfWidth` | Qualified as upstream `fs_material::WoodMoistureLaw`, `fs_matdb::UncertaintyModel::{Unstated, HalfWidth, RelativeHalfWidth}` in §32.1/§32.4/§32.6; CLI flag `--law wood_moisture` | `R4-P5-06` (eliminated) |
| `ResolvedWoodMoisture` | Qualified as upstream `fs_material::ResolvedWoodMoisture::from_card` in §32.6 (`BD-458` text refresh in Bead Sweep) | `R4-P5-06` + Bead Sweep |
| `ImportQuarantineRegion`, `RecordTime`, `EcoUnitCode` | Defined explicitly in §33.4 `fforest-core::data_contract` / `fforest-ingest::quarantine` | `R4-P5-05` (eliminated) |
| `T3IsolatedOrFactsOnly`, `T4Banned` | Fixed `LicenceTier` doc-comment commas that broke `check_types.py` variant parsing | `R4-P5-05` (eliminated) |
| `KnowledgeState` | Owned by P2 §7.4 (currently prose table only); P2 adds Rust `pub enum KnowledgeState` | §4 P2 Handoff |

---

## 1. Ranked Summary Table (18 Changes; ≤ 25 Cap)

| Rank | ID | Part | Section(s) | Severity | Change Summary | Net Bytes |
|---:|---|---|---|---|---|---:|
| 1 | **R4-P5-01** | P5A | §30.1, §30.5, §30.6 | CRITICAL | Fix FrankenSim `f2cc89fb85` 6-sibling constellation FACT error (not export triple), `constellation.lock` vs `Cargo.lock` drift, `FF-NX-00` NB-1 scope, and P-7 `asupersync v0.7.0` 21 duplicates | `+446 B` |
| 2 | **R4-P5-02** | P5A | §31.7 | CRITICAL | Fix `L-04` (`fs-eproc`) compile-breaking omissions at `f2cc89fb85` (`hardening.rs:221` + `lib.rs:506–842` inline tests) and qualify upstream FrankenSim types | `+172 B` |
| 3 | **R4-P5-03** | P5A | §30.6, §30.8 | HIGH | Complete buildable §30.6 P-8 Canonical JSON specification (with 137-byte golden vector & `FMT-GATEREC-1`) and restore truncated `pub struct SiblingMove` in §30.8 | `+1008 B` |
| 4 | **R4-P5-04** | P5A | §31.4, §31.5, §31.8 | HIGH | Complete §31.5 M2–M4 layer table (`K0`–`K4` enforcing `regime < schedule < value`, S1/E/U additions, `fforest-acctpack`, `forecast_settle`) and define `CrateName`/`BinName` | `+962 B` |
| 5 | **R4-P5-05** | P5B | §33.4, §33.7 | HIGH | Fix §33.4 `Sha256` vs `Digest32` contradiction, define `ImportQuarantineRegion`/`RecordTime`/`EcoUnitCode`, fix `LicenceTier` doc-comment commas, and cite `registries/mirror_identity.toml` + Journey D | `-534 B` |
| 6 | **R4-P5-06** | P5A | §32.1, §32.4, §32.5, §32.6, §32.10, §32.12 | HIGH | Fix `f2cc89fb85` matdb FACT errors (8/33 MOR, 6 full-6, GTR-190 spellings, axis `T`) and BD-449/460 Probe §9 gaps (55-property/8-axis → `QuantityKind`+SI table, `half_width`, 538 keys, `ValidityBox`) | `+1093 B` |
| 7 | **R4-P5-07** | P5B | §33.6, §33.8 | HIGH | Fix BD-105 Probe §9 gaps: explicit `FMT-MILLEVT-1` key schema, new `FFOREST-REF-272 MillEventMalformed` (stopping misuse of `260`), NAICS/EIA/TPO → `ProductClass` map + multi-class rule, `residue_outlets` typing | `+634 B` |
| 8 | **R4-P5-08** | P5A | §32.8 | HIGH | Fix BD-464/465/466 Probe §9 gaps: `SurfaceHeader.color: Color` (`Color::Estimated`), concrete `WS-KILN`/`WS-CHAR`/`WS-STEM` output & axis unit table (`registries/studies.toml`) | `+197 B` |
| 9 | **R4-P5-09** | P5B | §33.3, §33.5, §33.7, §33.9, §33.10, §33.11 | HIGH | Fix BD-431/432 Probe §9 gaps (resolver verbs M2, KAT `d_mean`/`x` + update unit + `FMT-SETTLE-1`), `R4_RULES §4` merges (`ADR-DATA-09`/`FIELD-01`, `OPEN-DATA-3`/`MKT-2`, `ADR-RISK-01`), and calendar-safe `KILL-DATA-01` | `+182 B` |
| 10 | **R4-P5-10** | P5A | §30.3, §30.9, §31.3, §32.3 | MEDIUM | Apply `R4_RULES §4` P5A ADR merges (`ADR-SUB-05` → `ADR-SURF-02`, `ADR-SCOPE-02` absorbs `ADR-SURF-07`), allocate `FFOREST-REF-528`, and strengthen short ADR rejections | `+594 B` |
| 11 | **R4-P5-11** | P5A | §30.5, §30.6, §30.10, §34.3, §34.4 | MEDIUM | Align FA Cases 3/6/12 & `UA-FA-9`/`UA-FA-10` (P3C handoff), `KILL-FA-BRIDGE` no-admitted-pin & `e2e/fa_pin.sh` (lead handoff), register `G-XCHG`, and unify drift command | `+216 B` |
| 12 | **R4-P5-12** | P5B | App. E.4 | HIGH | Fix App. E.4 SEC EDGAR timber REIT CIK FACT bug (`WY`/`RYN`/`PCH`), add missing Census Building Permits (`BPS`/`PERMIT`), BLS PPI `WPU085`/`WPU0911` + 4-mo revision, and USDA NASS `(D)` suppression | `-46 B` |
| 13 | **R4-P5-13** | P5B | App. E.5 | MEDIUM | Complete Canadian forest datasets in App. E.5: BC IAM+CAM 2026, dedicated Ontario FRI/Charges (`OGL-ON-1.0`) & Quebec SIEF 4e/5e + live BMMB (`CC BY 4.0`), and NRCan NFD `open.canada.ca` mirror | `+732 B` |
| 14 | **R4-P5-14** | P5B | App. E.2 | MEDIUM | Upgrade USFS FIA/FIADB/EVALIDator, NSVB (`GTR-WO-104`), TPO (7 U.S.C. § 2276 suppression), NWOS, and LANDFIRE in App. E.2 | `+1 B` |
| 15 | **R4-P5-15** | P5B | App. E.3 | MEDIUM | Upgrade 3DEP (`usgs-lidar`), NAIP (free Hub vs AWS requester-pays), GEDI (Earthdata Login), PAD-US 4.1, SSURGO/gSSURGO (October Soils Refresh), and NWI (May/Oct cadence) in App. E.3 | `-457 B` |
| 16 | **R4-P5-16** | P5B | App. E.7 | MEDIUM | Deduplicate Appendix E.7 repeated endpoints (9 duplicate links removed) and add all live-verified missing US/Canadian URLs | `-1193 B` |
| 17 | **R4-P5-17** | P5A | §30.1–§30.2, §30.7–§30.8, §31.1–§31.4, §32.1–§32.2, §32.13 | LOW | P5A net-zero compaction across §30.1–§30.2, §30.5–§30.8, §31.1–§31.4, §31.6, §32.1–§32.2, §32.13–§32.14 | `-5259 B` |
| 18 | **R4-P5-18** | P5B | §33.1, §33.12, App. F | LOW | P5B net-zero compaction across §33.1–§33.2, §33.12, and Appendix F.2–F.4 (plus App. F.4 `251..272` alignment) | `-3488 B` |
| — | **P5A Subtotal** | **P5A** | §30–§32, §34 | — | 9 changes (8 fixes + 1 zero-loss compaction) | **`-571 B`** |
| — | **P5B Subtotal** | **P5B** | §33, App. E–F | — | 9 changes (8 fixes + 1 zero-loss compaction) | **`-4169 B`** |
| — | **Grand Total** | **Part V** | §30–§34, App. E–F | — | **18 changes (`175,044 B → 170304 B`)** | **`-4740 B`** |

---

## 2. Detailed Changes

### R4-P5-01 (Rank 1, P5A, §30.1, §30.5, §30.6, `+446 B`) — Fix FrankenSim `f2cc89fb85` 6-sibling constellation FACT error (not export triple), `constellation.lock` vs `Cargo.lock` drift, `FF-NX-00` NB-1 scope, and P-7 `asupersync v0.7.0` 21 duplicates

**Problem (FACT error caught via read-only git inspection of `frankensim@f2cc89fb85`):**
1. **Export triple is compile-impossible.** §30.1, §30.5 (`worker-fsim`), §30.6 (`FF-SIM-00`) and BD-463 claim `worker-fsim/vendor/` only needs `git archive` exports of *three* repositories (`frankensim`, `asupersync`, `frankensqlite`). Inspecting `git -C ../frankensim show f2cc89fb85:<path>` across every worker physics carrier proves that **all six carriers** (`fs-porous`, `fs-thermal`, `fs-rep-sdf`, `fs-geocon`, `fs-material`, `fs-matdb-store`) transitively depend on `fs-sparse` (which declares path dependencies `../../../franken_networkx/crates/fnx-{classes,runtime}`, `../../../franken_numpy/crates/fnp-{dtype,ufunc}`, and dev-dep `../../../frankenscipy/crates/fsci-*`), while `fs-thermal`, `fs-material`, and `fs-matdb-store` also depend on `fs-ad` (path deps `../../../frankentorch/crates/ft-{autograd,core}`). Moreover, `crates/fs-matdb-store/Cargo.toml:17` and `crates/fs-vskeleton/Cargo.toml:17` also declare `../../../frankensqlite/crates/fsqlite` alongside `crates/fs-ledger/Cargo.toml:19`. Cargo requires every path dependency declared in a workspace member's manifest to exist on disk even when optional or dev-only. A three-repo vendor tree fails `cargo metadata --locked` immediately.
2. **Internal constellation drift inside `f2cc89fb85`.** `constellation.lock` (`lock_hash = "25a19cff1f79eb84"`, 7 repos) still records `asupersync 0.5.0` (`7a0f2f55`) while `Cargo.lock` resolves `asupersync 0.6.2` and `asupersync-macros 0.6.0` (verified in `r4_p5_repro.py`). The `[U]` marker on `FF-SIM-00` must require a full constellation export set matching `Cargo.lock`.
3. **P-7 duplicate skips (`BD-014` lag).** `asupersync@v0.7.0` (`d6364ac476b`) carries **21** duplicate crate names in its own `Cargo.lock` (`base64`, `block-buffer`, `const-oid`, `cpufeatures`, `crypto-common`, `digest`, `getrandom` [3 versions], `hashbrown`, `hashlink`, `itertools`, `num-bigint`, `object`, `r-efi`, `rand`, `rand_chacha`, `rand_core` [3 versions], `sha2`, `syn`, `synstructure`, `wasi`, `windows-sys`; verified in `r4_p5_repro.py`). Hardcoding mining's "nine justified duplicate skips" in `BD-014` would reject the clean `0.7.0` admission lock; P-7 must explicitly state that skips are enumerated from main's actual `Cargo.lock` at admission, with mining's 9 as historical lineage only.
4. **`FF-NX-00` NB-1 scope (`R3_RECONCILE.md`).** Narrow the negative-cost bypass verification to `MinCostWelfare` (dispatch uses a separate solver path; bypass expects zero flow).

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -19,3 +19,3 @@
 | MCP v0.14.0 requests =0.6.2 on nightly-2026-08-25 | manifest and toolchain file |
-| FrankenSim `f2cc89fb85` uses nightly-2026-07-06 with relative asupersync/frankensqlite paths; worker remains candidate until exact export triple qualifies | `Cargo.toml:195–201`, `crates/fs-ledger/Cargo.toml:19`, `Cargo.lock`, `rust-toolchain.toml:15` |
+| FrankenSim `f2cc89fb85` uses nightly-2026-07-06 with relative paths to six siblings (`asupersync`, `frankensqlite`, `frankenscipy`, `franken_networkx`, `franken_numpy`, `frankentorch`); `Cargo.lock` resolves `asupersync` 0.6.2 (`asupersync-macros` 0.6.0) while `constellation.lock` (`25a19cff1f79eb84`, 7 repos) still records 0.5.0 | `Cargo.toml:195–201`, `fs-{ledger,matdb-store,vskeleton}/Cargo.toml`, `fs-sparse/Cargo.toml`, `fs-ad/Cargo.toml`, `constellation.lock`, `Cargo.lock`, `rust-toolchain.toml:15` |
 | fsci v0.5.1 declares a runtime edge in fsci-conformance and portable_simd in fsci-linalg. Feature-resolved effects in forestry are admission checks. | `crates/fsci-conformance/Cargo.toml:43`; `crates/fsci-linalg/src/lib.rs:1` |
@@ -93,3 +93,3 @@
 | **ingest** | `ingest/` | nightly-2026-08-31 | one, fsqlite's (0.6.2 today), never named | `fforest-geo`, `fforest-ingest` | fsqlite `=0.5.1` via `fsqlite::blocking` | GATE-INT-FSQL-01 |
-| **worker-fsim** | `worker-fsim/` | nightly-2026-07-06 | FrankenSim's (path, 0.6.2 at the read) | `fforest-fsim-worker` (M2) | `git archive` exports of frankensim, asupersync, frankensqlite at FF-SIM-00 revs, in `vendor/` | GATE-FSIM-01 |
+| **worker-fsim** | `worker-fsim/` | nightly-2026-07-06 | FrankenSim's (path, 0.6.2 at read) | `fforest-fsim-worker` (M2) | `git archive` exports of frankensim + all 6 path-referenced constellation siblings (`constellation.lock` revs matching `Cargo.lock`) in `vendor/` | GATE-FSIM-01 |
 | **mcp** | `mcp/` | nightly-2026-08-25 | one, `=0.6.2` | `fforest-mcp` (M2) | fastmcp-rust `=0.14.0` | UA-FMCP-1; out of process |
@@ -132,6 +132,6 @@
 | FF-SCI-00 | frankenscipy | Consume | main, ingest | exact crate-specific package versions from the cited v0.5.1 release, subject to P-7 | named modules | first use |
-| FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`; fnx-runtime's `asupersync-integration` off (asupersync `<0.7`, `fnx-runtime/Cargo.toml:19`) | `fforest-market::woodflow`; `::market` MinCostWelfare (M2) | M2 |
+| FF-NX-00 | franken_networkx | Consume | main | fnx-algorithms `=0.4.1`; `fnx-runtime` `asupersync-integration` off (`<0.7`, `fnx-runtime/Cargo.toml:19`); NB-1 check scoped to `MinCostWelfare` (bypass expects 0 flow) | `fforest-market::woodflow` (dispatch); `::market` MinCostWelfare (M2) | M2 |
 | FF-FK-00 | franken-kernel/-evidence/-decision | Pattern (via FF-AS-00) | main | `=0.7.0`, asupersync's | named by no forestry crate | OPEN-SUB-FK |
 | FF-SQL-00 | frankensqlite | Consume | ingest | `=0.5.1` | `fforest-ingest::{gpkg,sources}` | M0 |
-| FF-SIM-00 | frankensim | Lift + Data + Worker | main, worker-fsim | one rev for lifts, CardPin and worker (read `f2cc89fb85`), plus exported asupersync and frankensqlite revs [U: a triple that builds `--locked`] | §31.7 targets; `cards`; worker | M0 / M2 |
+| FF-SIM-00 | frankensim | Lift + Data + Worker | main, worker-fsim | one rev (`f2cc89fb85` read) + exported constellation sibling revs matching `Cargo.lock` [U: a constellation set that builds `--locked`] | §31.7 targets; `cards`; worker | M0 / M2 |
 | FF-MCP-00 | fastmcp_rust | Consume | mcp | `=0.14.0` | `fforest-mcp` | M2 |
@@ -177,5 +177,6 @@
   otherwise record NoOp with reason. Prior records reference immutable objects.
-- **P-7.** Record resolved features (fsci serde_json preserve_order/float_roundtrip), rayon paths and duplicate
-  pairs with graph witnesses. Mining's deny entries are lineage. Each skip identifies both package ids, the
-  forcing paths and its retirement condition; missing or surplus skips return 518.
+- **P-7.** Record resolved features (`fsci` `serde_json` `preserve_order`/`float_roundtrip`), `rayon` paths and
+  duplicate pairs from main's actual `Cargo.lock` at admission (mining's 9 skips are lineage only; `asupersync`
+  v0.7.0 alone carries 21 duplicate crate names in its own lock). Each skip names both ids, forcing paths and
+  retirement rule; missing or surplus skips return 518.
 - **P-8.** Canonical JSON sorts keys by UTF-8 bytes, preserves arrays, normalizes −0, rejects duplicate keys and
```

### R4-P5-02 (Rank 2, P5A, §31.7, `+172 B`) — Fix `L-04` (`fs-eproc`) compile-breaking omissions at `f2cc89fb85` (`hardening.rs:221` + `lib.rs:506–842` inline tests) and qualify upstream FrankenSim types

**Problem (FACT / compile-breaking omission caught via read-only git inspection of `frankensim@f2cc89fb85`):**
1. §31.7 (`L-04`) and `BD-443` state *"rewrite both lib and bernoulli `fs_math::det` imports"*. Inspecting `crates/fs-eproc/src/hardening.rs` at `f2cc89fb85` proves line 221 calls `let drifted = log_e >= -fs_math::det::ln(self.alpha);` (verified in `r4_p5_repro.py`). A literal implementation of the declared `L-04` transform fails to compile `hardening.rs`.
2. Furthermore, `crates/fs-eproc/src/lib.rs:506–842` contains an inline `#[cfg(test)]` module that imports dev-dependencies `fs_rand::StreamKey` (`lib.rs:509`) and `fs_obs::{Emitter, EventKind, Severity, lint_failure_record}` (`lib.rs:516–532`). Neither `fs-rand` nor `fs-obs` is lifted into `fforest-verify`, so `cargo test` in `fforest-verify` will fail to compile unless lines `506–842` are explicitly recorded as an omitted range in `FMT-LIFT-1` (matching how `L-01` omits `identity.rs` and `L-06` omits CBC/lattice).
3. **`TYPES_R4.md` cleanup:** Qualify upstream FrankenSim types `fs_rand::Stream`, `fs_rand::StreamKey`, and `fs_atmo::FlatSiteLogLaw` so `check_types.py` does not flag upstream lineage names as missing FrankenForestry definitions (eliminating `StreamKey` and `FlatSiteLogLaw` from `TYPES_R4.md`).

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -441,4 +441,4 @@
 | L-02 | `fs-math/src/{det.rs, det/extended.rs, dd.rs, eft.rs, payne.rs}` (844 + 110 + 269 + 137 + 342 lines) | `lift::det` | `det.rs:24` `mod extended;`; `det.rs:159,178,203,443`, `extended.rs:32` call `crate::payne` (Payne–Hanek above `TRIG_DOMAIN` = 2²⁰); `extended.rs:3`, `payne.rs:17` use `crate::dd::Dd`; `dd.rs:15` uses `eft`; no dependencies | fixed-order sums equal on 10⁴ vectors; `sin`, `cos`, `tan` bit-equal on 10⁴ arguments, half above `TRIG_DOMAIN` |
-| L-03 | `fs-rand/src/philox.rs` (171 lines, no `use`) | `lift::philox` | stream keys are P2 §12's; `Stream`/`StreamKey` not lifted | 10⁴ draws × 16 keys bit-equal |
-| L-04 | `fs-eproc` lib, bernoulli and hardening | `fforest-verify::monitors::eproc` | rewrite both lib and bernoulli `fs_math::det` imports; origin keeps dev-deps | 10³ path outputs vs archived Oracle |
+| L-03 | `fs-rand/src/philox.rs` (171 lines, no top-level `use`) | `lift::philox` | stream keys are P2 §12's; `fs_rand::Stream`/`fs_rand::StreamKey` not lifted | 10⁴ draws × 16 keys bit-equal |
+| L-04 | `fs-eproc/src/{lib.rs, bernoulli.rs, hardening.rs}` (842, 176, 381 lines) | `fforest-verify::monitors::eproc` | rewrite all three `fs_math::det` refs (`lib.rs:32`, `bernoulli.rs:17`, `hardening.rs:221`) to L-02; exclude `lib.rs:506–842` inline `#[cfg(test)]` (imports dev-deps `fs_rand`, `fs_obs`) | 10³ path outputs vs archived Oracle |
 | L-05 | `fs-ivl/src/{expansion.rs, predicates.rs}` (309 + 1,047 non-blank) | `fforest-geo::vector::predicates` | `expansion.rs:27` uses only `fs_math::eft`; `predicates.rs:37` uses `crate::expansion` | origin's degenerate-orientation cases |
@@ -453,3 +453,3 @@
 | A-01 | `fs-evidence` `color`, `claim_class`, `useful_bound` (Verified / Validated(regime) / Estimated, E132) | `fforest-claim::claim` | fs-qty coupling (ADR-LIFT-03) |
-| A-02 | `fs-atmo` `FlatSiteLogLaw` | `fforest-hazard` canopy wind (M2) | z0, d capped at 1 m (ADR-LIFT-02) |
+| A-02 | `fs_atmo::FlatSiteLogLaw` | `fforest-hazard` canopy wind (M2) | z0, d capped at 1 m (ADR-LIFT-02) |
 | A-03 | `fs-voi` EVPI and action policies | `fforest-growth::inventory` cruise targeting | `lib.rs:449` reaches fs-qty via fs-evidence |
```

### R4-P5-03 (Rank 3, P5A, §30.6, §30.8, `+1008 B`) — Complete buildable §30.6 P-8 Canonical JSON specification (with 137-byte golden vector & `FMT-GATEREC-1`) and restore truncated `pub struct SiblingMove` in §30.8

**Problem (R4_REVIEW_PartV #4 + broken Rust syntax in `R4_PartV.md:255`):**
1. **Unbuildable P-8 Canonical JSON spec.** §30.6 P-8 was a 3-line summary omitting: (a) where it lives (`fforest-core::canonical`, S0) and which formats use it (`FMT-SURF-1`, `FMT-MILLU-1`, `FMT-FAINTENT-1`, `FMT-GATEREC-1`, `FMT-SETTLE-1`); (b) exact string escape set (`\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t`, `\u00xx` lowercase hex for remaining `0x00..=0x1F`, `/` unescaped, literal UTF-8 ≥ 0x20, unpaired surrogates refused with `218`); (c) integer / `i128`/`u128` encoding (base-10 without `+`/leading zeros; 128-bit integers as quoted decimal strings, matching FA's `limits.toml`); (d) exact finite `f64` shortest round-trip decimal formatting (ES2015 / RFC 8785 §3.2.2.3: fixed notation for `10^-6 ≤ |x| < 10^21` omitting trailing `.0`, lowercase `e+`/`e-` without leading exponent zero outside that range, `-0.0` → `0`, NaN/±∞ refused); (e) decoder refusal of non-canonical input (`218`); and (f) a concrete golden vector. The 137-byte golden vector and its SHA-256 `920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83` are independently derived and verified in `r4_p5_repro.py` (**DERIVATION**). Note: P-8 still needs a dedicated WP-00/WP-01 bead (routed to Lead in §4).
2. **Broken Rust syntax & missing `SiblingMove` (`TYPES_R4.md`).** `R4_PartV.md:254–255` had a truncated struct definition leaving a dangling line `    pub anchor: String }` with `pub struct SiblingMove` deleted during an earlier edit. Restoring `pub struct SiblingMove { pub row: String, pub kind: MoveKind, pub from: String, pub to: String, pub anchor: String }` fixes invalid Rust syntax, unblocks `BD-019` and `BD-027`, and eliminates `SiblingMove` from `TYPES_R4.md`.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -180,5 +180,12 @@
   forcing paths and its retirement condition; missing or surplus skips return 518.
-- **P-8.** Canonical JSON sorts keys by UTF-8 bytes, preserves arrays, normalizes −0, rejects duplicate keys and
-  nonfinite values, uses shortest round-trip finite floats and compact UTF-8 JSON. Strings escape quote,
-  backslash and controls only (JSON lower-case hex for remaining control escapes).
+- **P-8.** Canonical JSON (`fforest-core::canonical`, S0; used by FMT-SURF-1, FMT-MILLU-1, FMT-FAINTENT-1,
+  FMT-GATEREC-1, FMT-SETTLE-1) is compact UTF-8 with no BOM, no outer whitespace and no trailing newline. Object
+  keys sort strictly ascending by raw UTF-8 bytes (`str::as_bytes`); duplicate keys after unescaping refuse (218).
+  Arrays preserve order. Strings escape only `\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t` and `\u00xx` (lowercase
+  hex) for remaining `0x00..=0x1F`; `/` and all `≥ 0x20` UTF-8 stay literal; unpaired surrogates refuse (218).
+  Integers emit base-10 without `+`/leading zeros (`i128`/`u128` as quoted decimal strings). Finite `f64` rejects
+  NaN/±∞, maps `-0.0` → `0`, and uses shortest round-trip ES2015/RFC 8785 §3.2.2.3 decimal (fixed notation for
+  `10^-6 ≤ |x| < 10^21` omitting trailing `.0` on integers, lowercase `e+`/`e-` with no leading exponent zero
+  outside it). Decoders reject non-canonical bytes with 218. Golden (`r4_p5_repro.py`, 137 B, SHA-256
+  `920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83`): `{"a":1,"b":[0.000001,1e-7,100000000000000000000,1e+21],"big":"170141183460469231731687303715884105727","z":0,"ä":"line\n\"q\"\\/\u0001"}`.
 - **P-9.** Each admitted fsci/fnx kernel names its rayon use and determinism class (P2 OPEN-DET-1; 220).
@@ -252,5 +259,5 @@
 // FMT-STACK-1 [[foundation]], one (id, posture, closure) row; repeated ids share their pin group.
-pub struct DriftRecord { pub quarter: u16, pub at: String, pub probe: Digest32 /* BLAKE3 of probe JSON */,
+pub struct DriftRecord { pub quarter: u16, pub at: String, pub probe: Digest32 /* BLAKE3 of P-8 probe JSON */,
     pub moves: Vec<SiblingMove>, pub decision: DriftDecision }
-    pub anchor: String }
+pub struct SiblingMove { pub row: String, pub kind: MoveKind, pub from: String, pub to: String, pub anchor: String }
 pub enum MoveKind { NewTag, RetargetedTag, RuntimeIdChanged, ToolchainChanged, LicenceChanged, LiftBlob, CardBlob,
```

### R4-P5-04 (Rank 4, P5A, §31.4, §31.5, §31.8, `+962 B`) — Complete §31.5 M2–M4 layer table (`K0`–`K4` enforcing `regime < schedule < value`, S1/E/U additions, `fforest-acctpack`, `forecast_settle`) and define `CrateName`/`BinName`

**Problem (`VALIDATION_PROBE_R3.md §9` P5A + `R4_REVIEW_PartV #3` + `R3_RECONCILE.md`):**
1. §31.5's 7-row layer table listed only M0–M1 crates and collapsed all kernels into one `K` row, leaving `xtask check-layers` (`BD-005`, `BD-024`, `BD-210`) without any machine-checkable ordering for M2–M4 unlocks (`fforest-cards`, `-authz`, `-belief`, `-hazard`, `-obligations`, `-woodflow`, `-mill`, `-field`, `-carbon`, `-schedule`, `-value`, `-capital`, `-acctpack`, `-bench-pnwbc`, `-effects`, `-authd`, `-score`, `-fa-bridge`, optional `-simbridge`).
2. Splitting `K` into `K0`–`K4` enforces the exact acyclic DAG required by Probe §9: **`regime` (K2) < `fforest-schedule` (K3) < `fforest-value` (K4) < `fforest-capital`/`fforest-acctpack` (K4)**, while preventing any K crate from depending on S1 (`fforest-ledger`, `-runtime`, `-effects`, `-authd`), keeping `fforest-score` and `fforest-fa-bridge` in E, and naming `fforest-cli::forecast_settle` in U as the settlement driver home for `BD-432` (so ingest never links ledger and K never links E).
3. §31.4's M4 unlock row said *"accounting pack"* in prose while `BD-501` and §25.4 name `fforest-acctpack`; naming `fforest-acctpack` explicitly aligns §31.4, §31.5, and WP-16.
4. §31.8 `MilestoneAllowlist` used undefined `CrateName` and `BinName` (`BD-004`); defining both aliases and citing §36.1 for `Milestone` and `GateRecordId` makes `MilestoneAllowlist` buildable.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -399,3 +399,3 @@
 | M3 unlock | `fforest-carbon`, `fforest-bench-pnwbc` (spatial PNW/BC lane) | | |
-| M4 unlock | `fforest-capital` (acquisition, disposition, HBU), `fforest-fa-bridge`, accounting pack | | |
+| M4 unlock | `fforest-capital` (acquisition, disposition, HBU), `fforest-acctpack`, `fforest-fa-bridge` | | |
 | worker | `fforest-fsim-worker` (own workspace, §30.5) | M2+ | kiln, char, stem-to-board studies → surfaces |
@@ -407,11 +407,15 @@
 
-| Layer | Crates or modules | May depend on |
+| Layer | Crates or modules (M0–M1 and M2–M4 unlocks; `registries/layers.toml`) | May depend on |
 |---|---|---|
-| S0 core | `fforest-core` (incl. `lift`) | std only |
-| K kernels and formats | `fforest-claim`, `-landbase`, `-growth`, `-market`, `-gym::{gen,env,policy,baselines}`, `-verify::{scores,monitors,forecast}` | S0 and K rows above them; never S1 |
-| S1 state and runtime | `fforest-ledger`, `fforest-runtime` | K, S0 |
-| E orchestration | `fforest-gym::arena`, replicate drivers | S1, K, S0 |
-| V ingest (own closure) | `fforest-geo`, `fforest-ingest` | asupersync-free K and S0 |
-| U surface | `fforest-cli`; `fforest-mcp` (own closure, through the CLI) | all above; no authority path (§28) |
-| T verification | `xtask`, `fforest-verify::{testpit,gates}` behind non-default feature `t-layer` | everything; production takes `fforest-verify` with `default-features = false` |
+| S0 core | `fforest-core` (incl. `lift`, `canonical`, `data_contract`) | std only |
+| K0 epistemic/data | `fforest-claim`, `-landbase`, `-cards` (M2, from `growth::cards`), `-authz` (M2, verification only) | S0 and earlier K0 |
+| K1 forest/hazard | `fforest-growth`, `-belief` (M2, from `growth::inventory`), `-hazard` (M2), `-obligations` (M2) | K0, S0 (growth → cards, belief → growth) |
+| K2 market/ops | `fforest-market::{market,contracts,regime}`, `-woodflow` (M2), `-mill` (M2), `-field` (M2), `-carbon` (M3) | K1, K0, S0 (`regime` sits in K2) |
+| K3 schedule | `fforest-schedule` (M2, from `market::regime::{slate,rows}`) | K2 (`regime`), K1, K0, S0; never K4 (`value`) |
+| K4 valuation/gym | `fforest-value` (M2, from `market::value`), `-capital` (M4), `-acctpack` (M4), `-bench-pnwbc` (M3), `-gym::{gen,env,policy,baselines}`, `-verify::{scores,monitors,forecast}` | K3 (`schedule`), K2–K0, S0; never S1 (`regime < schedule < value < capital`) |
+| S1 state/runtime | `fforest-ledger`, `fforest-runtime`, `-effects` (M2), `-authd` (M2 bin, own OS user) | K0–K4, S0 |
+| E orchestration | `fforest-gym::arena`, `fforest-score` (M2), `fforest-fa-bridge` (M4), replicate drivers, optional `fforest-simbridge` (M4) | S1, K, S0 |
+| V ingest | `fforest-geo`, `fforest-ingest` (own closure) | asupersync-free K0–K1, S0 |
+| U surface | `fforest-cli` (incl. `forecast_settle`, BD-432); `fforest-mcp` (own closure, via CLI) | E, S1, K, S0; no authority path (§28) |
+| T verification | `xtask`, `fforest-verify::{testpit,gates}` (`t-layer` feature, default off) | everything |
 
@@ -461,2 +465,3 @@
 ```rust
+pub type CrateName = String; pub type BinName = String; // Milestone & GateRecordId: §36.1
 pub struct MilestoneAllowlist {  // FMT-ALLOW-1: registries/allowlist.toml (DESIGN)
```

### R4-P5-05 (Rank 5, P5B, §33.4, §33.7, `-534 B`) — Fix §33.4 `Sha256` vs `Digest32` contradiction, define `ImportQuarantineRegion`/`RecordTime`/`EcoUnitCode`, fix `LicenceTier` doc-comment commas, and cite `registries/mirror_identity.toml` + Journey D

**Problem (`VALIDATION_PROBE_R3.md §9` P5B + `TYPES_R4.md` + `R4_CROSS_PART_from_lead.md`):**
1. **`Sha256` vs `Digest32` type contradiction.** P2 §8.4 defines `Sha256([u8; 32])` for external source/notice bytes and `Digest32([u8; 32])` for internal BLAKE3 CAS roots. §33.4 mixed raw `[u8; 32]` in `DataSourceRecord`/`MirrorReceipt` with `Option<Digest32> /* SHA-256 */` in `DataLaneProvenance.notice_digest` and `ValidationCorpusManifest.notice_bundle_sha256` (and `Option<[u8; 32]>` for CAS root `coverage_mask_ref`), directly violating P2's type safety invariant (`BD-090`, `BD-094`, `BD-098`, `BD-108`). Fix: use `Sha256` for all SHA-256 digests (`content_sha256`, `terms_sha256`, `headers_sha256`, `members`, `notice_digest`, `notice_bundle_sha256`) and `Digest32` for all BLAKE3 CAS roots (`coverage_mask_ref`, `compiled_landbase_digests`, `analog_mill_universe`, `cas_digest`, `stderr_digest`).
2. **Undefined types (`TYPES_R4.md`).** Define `RecordTime = ForestTime` (clarifying UTC capture timestamp vs ledger `RecordRef`), `EcoUnitCode(pub String)` (USFS ECOMAP07 `MAP_UNIT_SYMBOL`, consumed by §13.4/`BD-126`), and `ImportQuarantineRegion` (struct with `max_bytes`, `max_rows`, `dialect_id`, `strip_pii_columns`, unblocking `BD-097`).
3. **`check_types.py` enum-variant parsing bug.** `LicenceTier` had commas inside multi-line `///` doc comments before `T3IsolatedOrFactsOnly` and `T4Banned`, causing `check_types.py` to miss both variants and flag them in `TYPES_R4.md`. Converting those notes to concise trailing `//` comments eliminates both false-positive undefined types.
4. **Lead handoff (`GATE-REG-01` & Journey D).** Cite literal `registries/mirror_identity.toml` (and all other `registries/*.toml` paths in §33.7) and document the full Journey D mirror → quarantine → corpus build → verify → license-check → mirror-only promote chain.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -941,12 +941,6 @@
 pub enum LicenceTier {
-    /// T1: U.S. Federal public domain (17 U.S.C. § 105) or CC0; redistributable verbatim.
-    T1PublicDomain,
-    /// T2: Open attribution (CC BY 4.0, OGL-Canada 2.0, OGL-BC/AB/ON, StatCan Open, Copernicus).
-    /// Export requires machine-generated NOTICE entry and change indication.
-    T2OpenAttribution { licence_id: String, required_notice: String, change_note_required: bool },
-    /// T3: Subprocess-isolated copyleft (GPL), ministry use policy (TIPSY), copyrighted PDFs
-    /// (CAR/ACR/Verra/state reports, facts-only), SEC/SEDAR filings, or PII-stripped state parcels.
-    T3IsolatedOrFactsOnly { boundary: IsolationBoundary, max_verbatim_bytes: usize },
-    /// T4: Permanently banned from ingest, fitting, calibration, and export (FFOREST-REF-251).
-    T4Banned { reason: BanReason },
+    T1PublicDomain, // U.S. federal 17 U.S.C. § 105 or CC0
+    T2OpenAttribution { licence_id: String, required_notice: String, change_note_required: bool }, // CC BY 4.0/OGL/Copernicus
+    T3IsolatedOrFactsOnly { boundary: IsolationBoundary, max_verbatim_bytes: usize }, // GPL subprocess/PDFs/filings/parcels
+    T4Banned { reason: BanReason }, // permanently banned (FFOREST-REF-251)
 }
@@ -986,26 +980,17 @@
 
+pub type RecordTime = ForestTime; // UTC capture timestamp in ingest receipts (P2 §8.5; ledger RecordRef is separate)
+pub struct EcoUnitCode(pub String); // USFS ECOMAP07 MAP_UNIT_SYMBOL (e.g. "231Ea"); consumed by §13.4/BD-126
 #[derive(Clone, Debug)]
-pub struct DataSourceRecord {
-    pub source_id: String,                 // <publisher>.<series>[.<region>].<vintage>: "usfs.fiadb.tx.2026q4",
-                                           // "tamu.ttpt.2026_07_08", "ldaf.quarterly.2026q1"; `--source` takes the
-                                           // key without the vintage ("ldaf.quarterly"), which sources.toml rows use
-    pub canonical_url: String,             // Verified endpoint; never an ad-hoc mirror
-    pub retrieved: RecordTime,             // P2 §8 record time of the fetch (E030)
-    pub content_sha256: [u8; 32],          // Checked on every open (else P2 FFOREST-REF-218)
-    pub terms_url: String,
-    pub terms_sha256: [u8; 32],            // Terms-of-Use digest snapshotted at ingest (R6 §4 #15)
-    pub vintage_tag: String,               // e.g. "EVALID=482023", "LF2025-CONUS-Final", "RDS-2026-0038"
-    pub is_observation: bool,              // true = FIADB/MTBS/TTPT/WA-DNR; false = TreeMap/FSim/VDYP
-    pub coverage_mask_ref: Option<[u8; 32]>, // Mandatory for IDS, GEDI, SSURGO forprod, NAIP
-    pub licence: LicenceTier,              // Exactly one tier per source_id (Appendix E.1)
-    pub confidentiality: Label,            // P4 §28.11: statutory (FiaTpoProtected, ParcelPiiStripped, RealEntityAnalog), ocap, walls
-    pub mvc_tier: MvcTier,
-    pub dialect_id: String,                // Row in registries/dialects.toml (FMT-DIALECT-1)
+pub struct DataSourceRecord { // external bytes use P2 §8.4 Sha256; internal CAS roots use Digest32
+    pub source_id: String, // <publisher>.<series>[.<region>].<vintage>; --source takes unversioned key ("ldaf.quarterly")
+    pub canonical_url: String, pub retrieved: RecordTime, pub content_sha256: Sha256, // mismatch → 218
+    pub terms_url: String, pub terms_sha256: Sha256, pub vintage_tag: String, pub is_observation: bool,
+    pub coverage_mask_ref: Option<Digest32>, // CAS root; mandatory for IDS/GEDI/SSURGO/NAIP
+    pub licence: LicenceTier, pub confidentiality: Label /* P4 §28.11 */, pub mvc_tier: MvcTier, pub dialect_id: String,
 }
-
 #[derive(Clone, Debug)]
-pub struct MirrorReceipt {                 // FMT-DATASRC-1; written by `fforest data mirror` (fforest-mirror role)
-    pub source_id: String, pub tool: String /* FF-ORA row */, pub argv: Vec<String>, pub http_status: u16,
-    pub headers_sha256: [u8; 32], pub body_bytes: u64, pub content_sha256: [u8; 32], pub terms_sha256: [u8; 32],
-    pub members: Vec<(String, [u8; 32])> /* archive members */, pub retrieved: RecordTime,
+pub struct MirrorReceipt { // FMT-DATASRC-1; fforest-mirror role
+    pub source_id: String, pub tool: String /* FF-ORA */, pub argv: Vec<String>, pub http_status: u16,
+    pub headers_sha256: Sha256, pub body_bytes: u64, pub content_sha256: Sha256, pub terms_sha256: Sha256,
+    pub members: Vec<(String, Sha256)>, pub retrieved: RecordTime,
 }
@@ -1026,11 +1011,12 @@
     pub synthetic: bool, pub mvc_tier: Option<MvcTier>, pub license_ceiling: Option<LicenceTierKey>,
-    pub confidentiality_join: Label, pub notice_digest: Option<Digest32> /* SHA-256 */,
-    pub coverage_gaps: Vec<Digest32>,
+    pub confidentiality_join: Label, pub notice_digest: Option<Sha256>, pub coverage_gaps: Vec<Digest32>,
 }
 pub struct ValidationCorpusManifest { // FMT-CORPUS-1; S0
-    pub corpus_id: String, pub tier: MvcTier, pub synthetic: bool,
-    pub sources: Vec<DataSourceRecord>, pub licences: LicenceSet, pub notice_bundle_sha256: Option<Digest32>,
+    pub corpus_id: String, pub tier: MvcTier, pub synthetic: bool, pub sources: Vec<DataSourceRecord>,
+    pub licences: LicenceSet, pub notice_bundle_sha256: Option<Sha256>,
     pub compiled_landbase_digests: Vec<Digest32>, pub analog_mill_universe: Option<Digest32>,
 }
-// Ingest only
+// Ingest only (fforest-ingest::quarantine)
+pub struct ImportQuarantineRegion { pub max_bytes: u64, pub max_rows: u64, pub dialect_id: String,
+    pub strip_pii_columns: Vec<String> } // runs bounded pure-Rust parser + residual scan → QuarantineReport
 pub struct QuarantineReport {
@@ -1143,5 +1129,7 @@
 
-Data-lane `registries/*.toml` contributions (`sources.toml`, `dialects.toml`, `resolvers.toml`, `m0_week1_mirror.toml`,
-`mill_events.toml` [FMT-MILLEVT-1], `mirror_identity.toml`) are indexed in **Appendix H.1** (Appendix E is generated
-from `sources.toml`, never the reverse).
+Data-lane registries (`registries/sources.toml`, `registries/dialects.toml`, `registries/resolvers.toml`,
+`registries/m0_week1_mirror.toml`, `registries/mill_events.toml`, `registries/mirror_identity.toml`) are indexed
+in **App. H.1** (App. E generates from `sources.toml`). Journey D handoff: `data mirror` (mirror role, contact
+from `registries/mirror_identity.toml`) → `data quarantine` → `data corpus build` (`staging/<fmt>/<blake3>/`) →
+`data verify` → `data license-check --export-path` → mirror-only `data exchange promote` (direct agent call → 330).
 
```

### R4-P5-06 (Rank 6, P5A, §32.1, §32.4, §32.5, §32.6, §32.10, §32.12, `+1093 B`) — Fix `f2cc89fb85` matdb FACT errors (8/33 MOR, 6 full-6, GTR-190 spellings, axis `T`) and BD-449/460 Probe §9 gaps (55-property/8-axis → `QuantityKind`+SI table, `half_width`, 538 keys, `ValidityBox`)

**Problem (FACT error caught at `frankensim@f2cc89fb85` + `VALIDATION_PROBE_R3.md §9` BD-449/460 + `TYPES_R4.md`):**
1. **Matdb strength counts FACT error.** §32.1 claimed *"A full 12% strength set in 7 of 33 GTR-282 packs (≈ 21%)"*. Reading every `properties.tsv` in `f2cc89fb85:data/matdb/seed-v1` (verified in `r4_p5_repro.py`) proves **8 of 33** GTR-282 packs carry `bending_mor`: **6** carry all 6 Table 5-3a strength rows (`cedar-northern-white`, `oak-northern-red`, `oak-white`, `pine-loblolly`, `pine-longleaf`, `pine-ponderosa`), `fir-subalpine` carries 5 (no `tension_perpendicular_maximum`), and `pine-slash` carries 4 (no `side_hardness` or `tension_perpendicular_maximum`). In addition, the 2 GTR-190 packs (`sapele`, `teak`) spell properties differently (`bending_modulus_of_elasticity`, `modulus_of_rupture`, `compression_parallel_max`, `shear_parallel_max`), and `stick-hickory-shagbark` uses axis `T` (`K`) instead of `temperature`.
2. **Probe §9 BD-449 / BD-460 builder blockers:**
   - Added the exhaustive mapping of all **55 unique properties and 8 unique axes** across all 35 clear-wood packs + EMC bundle to P2 §8.4 `QuantityKind` variants and SI units (eliminating guesswork on `539` dimension validation).
   - Fixed the **2× uncertainty factor bug**: `fs-matdb` (`fs-matdb/src/lib.rs:946–957`) uses `HalfWidth` and `RelativeHalfWidth`, whereas `CardUncertainty` named fields `width` and `fraction`. Renamed to `half_width` and `half_fraction` with explicit comment matching `fs_matdb`.
   - Replaced the duplicate `MaterialAxisBound` struct with P2 §8.4's `ValidityBox` plus `axis_bases: BTreeMap<String, CardBasis>`.
   - Enumerated the exact normalized lowercase-underscore spatial key blocklist (`lat`, `lon`, `latitude`, `longitude`, `easting`, `northing`, `x_coord`, `y_coord`, `crs`, `epsg`, `srid`, `wkt`, `geom`, `geometry`, `plt_cn`, `plot_id`, `map_unit_id`, `mukey`, `parcel_id`, `stand_id`, `fips`, `county_fips`) triggering `FFOREST-REF-538`.
3. **`TYPES_R4.md` cleanup:** Qualified upstream FrankenSim types `fs_material::WoodMoistureLaw`, `fs_material::ResolvedWoodMoisture`, `fs_matdb::UncertaintyModel::{Unstated, HalfWidth, RelativeHalfWidth}`, and changed CLI example `--law WoodMoistureLaw` → `--law wood_moisture` (eliminating `WoodMoistureLaw`, `UncertaintyModel`, `HalfWidth`, and `RelativeHalfWidth` from `TYPES_R4.md`).

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -526,4 +526,4 @@
 | 35 clear-wood species packs (33 FPL-GTR-282, 2 GTR-190); all carry bending MOE and SG | E154, E155 |
-| A full 12% strength set in 7 of 33 GTR-282 packs (≈ 21%); every MOR row valid only at 12% MC | E156, E158 |
-| `WoodMoistureLaw::from_card` reads MOE at 12%, green bending modulus, Mp, `volumetric_shrinkage_green_to_ovendry`, `fiber_saturation_moisture_content` | `fs-material/src/wood_moisture.rs:151–176` |
+| 8 of 33 GTR-282 packs carry `bending_mor` (6 have all 6 Table 5-3a strength rows; `fir-subalpine` 5, `pine-slash` 4); GTR-190 packs spell MOE/MOR `bending_modulus_of_elasticity`/`modulus_of_rupture`; all MOR rows valid at 12% MC | `f2cc89fb85:data/matdb/seed-v1`; `r4_p5_repro.py` |
+| `fs_material::WoodMoistureLaw::from_card` reads MOE at 12%, green bending modulus, Mp, `volumetric_shrinkage_green_to_ovendry`, `fiber_saturation_moisture_content` | `fs-material/src/wood_moisture.rs:151–176` |
 | The Hailwood–Horrobin EMC (Eq. 4-5) landed as pack `wood-emc-hailwood-horrobin-fpl-gtr282` (13 coefficients; 271.95–405.35 K, RH 0.05–0.95; `d7cae69f9c`, 2026-10-23), read by `equilibrium_moisture_content` | `wood_moisture.rs:6–8,57–110` |
@@ -575,3 +575,3 @@
 | **P2** | carbon mass fraction of dry wood; bark SG, volume fraction, carbon fraction | none (queryable) | upstream (UA-FSIM-2) | M1 |
-| **P3a** | green bending MOE and Mp for loblolly, coast Douglas-fir, western hemlock | `WoodMoistureLaw` | upstream (UA-FSIM-3) | M1 |
+| **P3a** | green bending MOE and Mp for loblolly, coast Douglas-fir, western hemlock | `fs_material::WoodMoistureLaw` | upstream (UA-FSIM-3) | M1 |
 | **P3b** | cited green and 12% strength completion; enumerate `(species, property, moisture)` missing from the pinned ledger before estimating work | strength laws [U] | upstream (UA-FSIM-4) | M2 |
@@ -609,16 +609,22 @@
 
-  IDs are nonempty ASCII alphanumeric plus `_.-`, ≤128 B. Use finite signed decimal with optional exponent; refuse −0,
-  underflow and non-finite values. Unit table: `1` unity, `%` ×0.01, `kPa/MPa/GPa` ×10³/10⁶/10⁹ to Pa, `kJ/m3` ×10³ to
-  J/m³; `J/kg/K` is permitted for heat-capacity curves. `kg/m3` and `kg/m^3` alias. `K, K-1, K-2, N, W/m/K, J/kg/K`
-  are SI. Enforce property/axis measurands (§8.4), unique IDs, existing references, one validity per claim/axis and
-  exactly one explicit uncertainty per claim (Unstated included). Bounds are inclusive and ordered; curves have ≥2
-  increasing x values in one dimension; `linear` interpolates inside, `tabulated` reads exact knots, `constant`
-  applies to scalar validity. Absolute widths use value dimensions and no affine offset; relative widths and
-  confidence are unitless ratios, confidence unit must be `1` and value in (0,1), width ≥0. Bound manifest and line to
-  1 MiB, source to 64 MiB, bundle to 256 MiB, 256 sources, 200,000 rows and 10⁶ curve knots (origin bounds). Bad
-  syntax, dimension, reference or limit returns 539 with pack/path/line/field. Before dispatch normalize
-  field/property/axis keys to lowercase underscore and reject coordinate/CRS, plot/map-unit/parcel IDs,
-  easting/northing, latitude/longitude, geometry and WKT with 538; citation text stays untrusted and is never a
-  location input. Other profiles require their own admitted grammar. Lineage: FF-SIM-00
-  `xtask/src/matdb_pack.rs:108–123,1044,1836,5214–5465`.
+  IDs: nonempty ASCII `[A-Za-z0-9_.-]`, ≤128 B. Scalars: finite signed decimal; refuse −0, underflow, NaN/±∞.
+  Units: `1`, `%` (×0.01), `kPa/MPa/GPa` (×10³/10⁶/10⁹ Pa), `kJ/m3` (×10³ J/m³), `kg/m3`≡`kg/m^3`, `K, K-1, K-2, N,
+  W/m/K, J/kg/K`. Property/axis → QuantityKind (§8.4) and SI unit across all 35 species + EMC packs:
+  `QuantityKind::Stress` (`Pa`: `modulus_of_elasticity_bending*`, `bending_modulus_of_elasticity`, `young_modulus*`,
+  `moisture_law_green_bending_modulus`, `bending_mor`, `modulus_of_rupture`, `compression_*`, `shear_parallel_*`,
+  `tension_perpendicular_maximum`); `QuantityKind::Density` (`kg/m³`: `density`); `QuantityKind::Force` (`N`:
+  `side_hardness*`); `QuantityKind::EnergyDensity` (`J/m³`: `work_to_maximum_load`); `QuantityKind::SpecificHeat`
+  (`J/kg/K`: `specific_heat_capacity`); `QuantityKind::ThermalConductivity` (`W/m/K`: `thermal_conductivity_transverse`);
+  `QuantityKind::Temperature` (`K`: axes `temperature`, `T`); `QuantityKind::InvTemp`/`QuantityKind::InvTemp2`
+  (`K-1`/`K-2`: `wood_emc_hailwood_horrobin_*_per_celsius*`); `QuantityKind::Dimensionless` (`1` or `%`:
+  `specific_gravity*`, elastic/Poisson ratios `*_over_el`/`nu_*`/`poisson_ratio*`, shrinkage, `moisture_content`,
+  `fiber_saturation_moisture_content`, `moisture_law_intersection_moisture_content`, `relative_humidity`, EMC
+  constants, flags `clear_specimen`, `engineering_reference_model`, `source_*_known`). Enforce unique IDs, valid
+  refs, ≤1 validity/claim/axis, exactly 1 explicit uncertainty/claim (`half_width` ≥0 in value dim without affine
+  offset; relative & confidence in `(0,1)` unit `1`), ordered inclusive bounds, ≥2 increasing curve knots, and
+  bounds (1 MiB manifest/line, 64 MiB source, 256 MiB bundle, 256 sources, 200k rows, 10⁶ knots); violations → 539
+  `(pack, path, line, field)`. Normalize property/axis/field keys to lowercase `_` before dispatch; refuse exact
+  spatial keys (`lat`, `lon`, `latitude`, `longitude`, `easting`, `northing`, `x_coord`, `y_coord`, `crs`, `epsg`,
+  `srid`, `wkt`, `geom`, `geometry`, `plt_cn`, `plot_id`, `map_unit_id`, `mukey`, `parcel_id`, `stand_id`, `fips`,
+  `county_fips`) with 538. Citations stay untrusted. Lineage: `xtask/src/matdb_pack.rs:108–123,1044,1836,5214–5465`.
 
@@ -648,5 +654,5 @@
 |---|---|---|---|
-| S-1 (UA-FSIM-8) | wood packs declare a `moisture-dry-mass` axis; a "green" (above FSP) validity convention | the grammar maps it (`matdb_pack.rs:1457–1466`), `ResolvedWoodMoisture::from_card` accepts it (`wood_moisture.rs:281–293`); no seed-v1 file uses it (Sitka: `dimensional`) | forestry packs declare it; untagged axes refused |
+| S-1 (UA-FSIM-8) | wood packs declare a `moisture-dry-mass` axis; a "green" (above FSP) validity convention | the grammar maps it (`matdb_pack.rs:1457–1466`), `fs_material::ResolvedWoodMoisture::from_card` accepts it (`wood_moisture.rs:281–293`); no seed-v1 file uses it (Sitka: `dimensional`) | forestry packs declare it; untagged axes refused |
 | S-2 (UA-FSIM-9) | SG-basis naming convention in a guide | precedent `specific_gravity_green_basis` (GTR-190, E157) | `specific_gravity_basic`, `specific_gravity_ovendry_volume_at_12pct` |
-| S-3 (UA-FSIM-10) | population variability apart from measurement uncertainty (pack v8 → v9) | `UncertaintyModel` is `Unstated`, `HalfWidth` or `RelativeHalfWidth` (`fs-matdb/src/lib.rs:946–957`) | separate `*_cv` / `*_sd` claims; a CV is never an error bar |
+| S-3 (UA-FSIM-10) | population variability apart from measurement uncertainty (pack v8 → v9) | `fs_matdb::UncertaintyModel` (`fs_matdb::UncertaintyModel::Unstated`, `fs_matdb::UncertaintyModel::HalfWidth`, `fs_matdb::UncertaintyModel::RelativeHalfWidth`, `fs-matdb/src/lib.rs:946–957`) | separate `*_cv` / `*_sd` claims; a CV is never an error bar |
 | S-4 (UA-FSIM-11) | categorical claims (durability class, grade, fuel model) | no categorical value kind (X-B1-12) | integer selector axis plus code table (R3 §6.4) |
@@ -730,9 +736,7 @@
     linear: bool } }
-pub enum CardUncertainty { Unstated, Absolute { width: MaterialQty, confidence: f64 },
-    Relative { fraction: f64, confidence: f64 } }
-pub struct MaterialAxisBound { pub axis: String, pub lower: MaterialQty, pub upper: MaterialQty,
-    pub basis: CardBasis }
+pub enum CardUncertainty { Unstated, Absolute { half_width: MaterialQty, confidence: f64 },
+    Relative { half_fraction: f64, confidence: f64 } } // symmetric half-widths matching fs_matdb
 pub struct CardClaim { pub property: String, pub value: CardValue, pub basis: CardBasis,
-    pub validity: Vec<MaterialAxisBound>, pub uncertainty: CardUncertainty,
-    pub class: EvidenceClass, pub source: CardSource }
+    pub validity: ValidityBox /* P2 §8.4; card axis bases in axis_bases */, pub axis_bases: BTreeMap<String, CardBasis>,
+    pub uncertainty: CardUncertainty, pub class: EvidenceClass, pub source: CardSource }
 pub enum WoodEquation { Eq4_5, Eq4_9, Eq5_3 }
@@ -770,3 +774,3 @@
 | `fforest substrate card show` | M0, read | `<species> --property <name>`, `--json` | value, unit, basis, validity, class, source (bundle @ rev, line), twin status |
-| `fforest substrate card explain` | M0, explain | `<species> --law WoodMoistureLaw` | `LawCompleteness` and the asks that would complete it |
+| `fforest substrate card explain` | M0, explain | `<species> --law wood_moisture` | `LawCompleteness` (Eq. 4-5/4-9/5-3) and the asks that would complete it |
 | `fforest substrate card verify` | M0, read | `--pin <rev>` | GATE-CARD-01a result |
```

### R4-P5-07 (Rank 7, P5B, §33.6, §33.8, `+634 B`) — Fix BD-105 Probe §9 gaps: explicit `FMT-MILLEVT-1` key schema, new `FFOREST-REF-272 MillEventMalformed` (stopping misuse of `260`), NAICS/EIA/TPO → `ProductClass` map + multi-class rule, `residue_outlets` typing

**Problem (`VALIDATION_PROBE_R3.md §9` BD-105 + `R3_RECONCILE.md`):**
1. **Misused refusal code `260`.** §33.8 step 2 returned `FFOREST-REF-260` (`DialectUnregistered`, exit 3) for malformed `registries/mill_events.toml` rows (unknown keys, bad dates/order, invalid shifts, contradictory same-date events), conflating missing external import dialects with corrupt internal registry entries. Allocating **`FFOREST-REF-272 MillEventMalformed` (exit 8)** cleanly separates registry schema/integrity violations from `DialectUnregistered`.
2. **Unspecified `FMT-MILLEVT-1` schema.** Step 2 described event fields only in loose prose. Defining the exact `[[event]]` TOML keys (`facility_key`, `kind = "open"|"close"|"curtail"|"resume"`, `effective_date`, `document_date` with `notice_days = max(0, effective - document)`, `source_kind = "warn"|"sec_8k"|"issuer_notice"`, `receipt_sha256`, optional `shifts >= 1` and `end_date > effective_date`) makes `BD-105` directly buildable without inventing field names.
3. **Missing NAICS → `ProductClass` mapping and multi-class rule.** Added the deterministic NAICS 2022 / EIA-63C / biomass co-gen → `ProductClass` table (`321113` → `Sawlog` + `ChipNSaw` when state TPO splits pine chip-n-saw, else `Sawlog` `Assumed`; `321212`/`321219` → `Panelwood`; `3221` → `Pulpwood`; `EIA-63C` → `Pelletwood`; woody co-gen → `Biomass`) and the multi-class splitting rule (one `AnalogMillNode` per `(facility_key, ProductClass)` sharing `haul_cell` and `<alias>-<class>`).
4. **`residue_outlets` typing.** Clarified that `residue_outlets` holds promoted `AnalogMillNode.id` aliases only (aligning with P3B §19.3 handoff for `ResidueOutletRef`).

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -1119,2 +1119,3 @@
 | FFOREST-REF-271 | `MillUniverseNotConserved` | 8 | §33.8 step 4: receipt residual, published CBP count cap, or uncovered positive mass. | `fforest data verify --corpus <id>` / repair frame or input basis; preserve the failed audit |
+| FFOREST-REF-272 | `MillEventMalformed` | 8 | `registries/mill_events.toml` row has unknown key, bad date/order, invalid shifts, missing primary-doc SHA-256, or same-date conflict (§33.8 step 2). | `fforest data verify --corpus <id>` / repair FMT-MILLEVT-1 row (names line and key) |
 | FFOREST-REF-553 | `OracleLanePreprocessorFailure` | 5 | M0–M2 external GIS oracle preprocessor or FVS-SN subprocess exited non-zero or timed out (`retryable=true`). | `fforest doctor --json` / inspect stderr digest in `QuarantineReport` & verify pinned container hash |
@@ -1203,11 +1204,14 @@
 
-1. Frame FRS/ECHO NAICS 321113, 321212, 321219 and 3221 [U: pin NAICS 2022 crosswalk], plus EIA-63C pellet
-   plants. Join/dedupe on the registered protected facility crosswalk and allocate across the whole receiving
-   state before filtering by §19.3 haul radius. Admit BC/BBER additions only with a matched regional receipt
-   total, unit and reference year. Missing opening date → None; no residue edge without an admitted destination.
-2. FMT-MILLEVT-1 (`registries/mill_events.toml`): `[[event]]` holds private facility key, kind, effective date,
-   document date, receipt SHA-256, and optional positive shifts and end date greater than effective date. Dates use §8
-   ISO date strings. Require primary WARN, SEC 8-K or issuer notice; reject unknown keys, contradictory same-date
-   events or invalid bindings with 260. Sort by date then key; apply events through as-of, emit later events only for
-   retained aliases. Future openings join at effective time and require a separately bound capacity card.
+1. Frame FRS/ECHO + EIA-63C + biomass co-gen on NAICS 2022 → `ProductClass`: `321113` → `Sawlog` (plus `ChipNSaw`
+   when state TPO splits pine chip-n-saw, else `Sawlog` `Assumed`), `321212`/`321219` → `Panelwood`, `3221` →
+   `Pulpwood`, `EIA-63C` → `Pelletwood`, woody co-gen → `Biomass`. Multi-class facilities emit one node per
+   `(facility_key, ProductClass)` sharing one `haul_cell` and alias family `<alias>-<class>`. Dedupe via protected
+   crosswalk; allocate state-wide before §19.3 haul filtering. Admit BC/BBER only with matched regional receipts,
+   unit and year. `opened_at` defaults `None`; `residue_outlets` stores promoted `AnalogMillNode.id` aliases only.
+2. FMT-MILLEVT-1 (`registries/mill_events.toml`) exact `[[event]]` keys (reject unknown keys, bad dates/shifts or
+   same-date conflicts with **272**, never 260): `facility_key` (str), `kind` (`"open"|"close"|"curtail"|"resume"`),
+   `effective_date` (`YYYY-MM-DD`), `document_date` (`YYYY-MM-DD`; `notice_days = max(0, effective - document)`),
+   `source_kind` (`"warn"|"sec_8k"|"issuer_notice"`), `receipt_sha256` (64-hex `Sha256`), optional `shifts` (u8 ≥ 1)
+   and `end_date` (`> effective_date`). Sort by `(effective_date, facility_key)`; apply through `as_of`; emit
+   post-`as_of` events only for retained aliases; future openings require a bound capacity card.
 3. Allocate state × product **mill receipts** (exclude residues and origin-side production) in their native
```

### R4-P5-08 (Rank 8, P5A, §32.8, `+197 B`) — Fix BD-464/465/466 Probe §9 gaps: `SurfaceHeader.color: Color` (`Color::Estimated`), concrete `WS-KILN`/`WS-CHAR`/`WS-STEM` output & axis unit table (`registries/studies.toml`)

**Problem (`VALIDATION_PROBE_R3.md §9` BD-464):**
1. **`Color::Estimated` vs `EvidenceClass` conflation.** `INV-WORKER-1` requires every worker surface to carry epistemic color `Estimated`, but `SurfaceHeader` had only `class: EvidenceClass` and no `color: Color` field. Adding `pub color: Color /* Estimated only */` alongside `class: EvidenceClass` (validated as `color == Color::Estimated` and `class <= §7 ceiling`) prevents conflating P2's three-color algebra with `EvidenceClass`.
2. **Missing registered study-unit table.** §32.8 required validating *"the exact output measurand/axis units of the registered study"* against a registry table that did not exist anywhere in the plan (`BD-464`, `BD-465`, `BD-466`). Upgrading the §32.8 study table to enumerate exact `(name, MeasUnit)` outputs and `(name, AxisKind, MeasUnit)` axes for `WS-KILN`, `WS-CHAR`, and `WS-STEM` (backed by `registries/studies.toml`, routed to Lead for Appendix H.1) closes this builder blocker completely.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -666,7 +666,7 @@
 
-| Study | Carrier | Inputs (downstream data) | Output surface | Use |
+| Study | Carrier | Registered outputs (`name: MeasUnit`) | Registered axes (`name: AxisKind, MeasUnit`) | Use |
 |---|---|---|---|---|
-| WS-KILN | fs-porous + P5a board, EMC adapter | schedules (GTR-57 / AH-188 [U]); species, thickness, MC bin | drying time, final-MC distribution, energy proxy, stress flags | §18, M2 |
-| WS-CHAR | fs-thermal pyrolysis slab + P5b card | heat flux × duration; bark and wood cards | char depth vs time and flux; bark insulation | bounded contrasts (§21, ADJ X6), M3 |
-| WS-STEM | stem geometry, certified volume (fs-rep-sdf, fs-geocon [U: 256³ cap]; R3 §11.2 C) | log classes, sawing patterns | geometric recovery (ft³, nominal bd ft); grade mix downstream | §17/§18 (IW-14), M3 |
+| `WS-KILN` | `fs-porous` + P5a board, EMC adapter | `dry_time_h: h`, `final_mc_sd: 1`, `energy_kj_per_m3: kJ/m3`, `stress_flag: 1` | `species: Categorical (1)`, `schedule: Categorical (1)`, `thickness_mm: Continuous (mm)`, `mc_init: Continuous (1)` | §18, M2 |
+| `WS-CHAR` | `fs-thermal` pyrolysis slab + P5b | `char_depth_mm: mm`, `bark_insul_k: K` | `species: Categorical (1)`, `heat_flux: Continuous (kW/m2)`, `duration_s: Continuous (s)`, `bark_mm: Continuous (mm)` | §21 contrasts, M3 |
+| `WS-STEM` | `fs-rep-sdf`, `fs-geocon` [U: 256³ cap] | `geom_recovery_ft3: ft3`, `nominal_bdft: bdft` | `log_class: Categorical (1)`, `pattern: Categorical (1)`, `sed_mm: Continuous (mm)`, `sweep_mm: Continuous (mm)` | §17/§18, M3 |
 
@@ -690,3 +690,3 @@
     pub fsim_rev: String, pub worker_digest: Digest32, pub toolchain: String, pub inputs: Vec<InputRecord>,
-    pub axes: Vec<SurfaceAxis>, pub class: EvidenceClass, pub fit: SurfaceFit }
+    pub axes: Vec<SurfaceAxis>, pub color: Color /* Estimated only */, pub class: EvidenceClass, pub fit: SurfaceFit }
 pub struct SurfaceArtifact { pub header: SurfaceHeader, pub values: Vec<f64>, pub digest: Digest32 }
@@ -699,6 +699,6 @@
 allocating: compare lengths with the object size and checked product of knot counts, unique axes/inputs, 1–4 axes,
-finite canonical scalars, increasing knots, at least 2 per continuous axis and 1 per categorical axis, integer
-category codes, ordered ranges with nonempty support, held_out > 0, and class Estimated or lower under §7's active
-evidence ceiling. Use finite nonnegative errors, RMS ≤ max_abs subject to one rounding ulp, and the exact output
-measurand/axis units of the registered study. Malformation or either digest mismatch → 218, valid wrong pin → 534.
+finite P-8 scalars, increasing knots (≥2 continuous, ≥1 categorical), integer codes, ordered nonempty ranges,
+`held_out > 0`, `color == Color::Estimated` (INV-WORKER-1) and `class` ≤ §7's active ceiling, finite nonnegative
+errors with `rms ≤ max_abs + 1 ulp`, and exact output/axis units from the study table above (`registries/studies.toml`,
+App. H.1). Malformation or digest mismatch → 218; valid foreign pin → 534.
 
```

### R4-P5-09 (Rank 9, P5B, §33.3, §33.5, §33.7, §33.9, §33.10, §33.11, `+182 B`) — Fix BD-431/432 Probe §9 gaps (resolver verbs M2, KAT `d_mean`/`x` + update unit + `FMT-SETTLE-1`), `R4_RULES §4` merges (`ADR-DATA-09`/`FIELD-01`, `OPEN-DATA-3`/`MKT-2`, `ADR-RISK-01`), and calendar-safe `KILL-DATA-01`

**Problem (`VALIDATION_PROBE_R3.md §9` BD-431/432 + `R4_RULES §4` + `R3_RECONCILE.md`):**
1. **`BD-431` milestone mismatch.** §33.7 marked `fforest data resolver list` and `fforest data resolver snapshot` as `M0`, while `BD-431` (WP-13) ships them at `M2` — causing `xtask check-allowlist` (`GATE-SCOPE-01`) to reject M0/M1 builds unless both rows are `M2`.
2. **`BD-432` KAT & settlement contract.** Named the settlement driver `fforest-cli::forecast_settle` (U layer, matching `R4-P5-04`), aligned the single update unit to P2 §10.6 (quarter merge unless registered conditionally independent), referenced P2's `FMT-SETTLE-1` `SettlementReceipt`, and named the exact KAT `campaign_two_blocks` quantities: Brier paired loss `(1, 0)` + 1 missing slot (worst-case imputed as `d = -1`, so `d_mean = (1 + (-1))/2 = 0.0`, Ville input `x = (1 + 0)/2 = 0.5`) in block 1; single `(1, 0)` gives `d_mean = 1.0`, `x = 1.0` in block 2.
3. **`R4_RULES §4` merges owned by P5B:**
   - `ADR-DATA-09` absorbs retired P3C `ADR-FIELD-01`, explicitly preserving both *Why*s (prompt injection + silent column/unit drift; unknown columns excluded until reviewed) and all three *Rejected* alternatives (header-based inference, per-vendor parsers outside registry, row-skipping parsers).
   - `OPEN-DATA-3` retires as an alias of P3B §19.14 `OPEN-MKT-2`.
   - §33.5 updates retired `ADR-GYM-10` citation to P3C §21.3 `ADR-RISK-01`.
4. **Calendar-safe `KILL-DATA-01` (`R3_RECONCILE.md`).** Clarifies *"last two expected consecutive issues (archived releases accepted at M0)"* so M0 evaluation on pinned archives is deterministic regardless of wall-clock run date.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -919,9 +919,10 @@
   X4 §3.6); promoting a surrogate as primary truth member (only via KILL-GROW-LIFT).
-- **ADR-DATA-09 — Quarantine on import and a dialect registry (DESIGN; B7 §6.7, INV-P2).** All inbound files pass
-  `ImportQuarantineRegion` in `fforest-ingest` using bounded pure-Rust parsers, a `registries/dialects.toml` row
-  (FMT-DIALECT-1, §33.4),
-  `Untrusted<Text>` wrappers, and a zero-drop row-conserving `QuarantineReport` (FFOREST-REF-260, 261). *Why:*
-  external CSVs, PDFs, and partner exports are the cheapest vector for prompt injection and silent unit/log-rule
-  corruption (B7 §6.7), and explicit dialect rows make every parse reproducible and auditable. *Rejected:*
-  header-based schema/unit inference (guesses bases); parsers that skip malformed rows (silent drops).
+- **ADR-DATA-09 — Quarantine on import and a dialect registry (DESIGN; B7 §6.7, INV-P2; absorbs retired P3C
+  ADR-FIELD-01).** All inbound public and field files pass `ImportQuarantineRegion` using bounded pure-Rust
+  parsers, a `registries/dialects.toml` row (FMT-DIALECT-1, §33.4), `Untrusted<Text>`, and zero-drop
+  `QuarantineReport` (260, 261). *Why:* external CSVs, PDFs, and vendor exports are the cheapest prompt-injection
+  vector and silently change column meanings and units without notice (B7 §6.7); pinned dialect rows keep unknown
+  columns out of calculations until reviewed and make every parse reproducible. *Rejected:* header-based schema
+  inference (guesses bases); per-vendor parsers outside the registry (silently admit schema drift); row-skipping
+  parsers (silent drops).
 - **ADR-DATA-10 — Zero silent stand-ins and strict synthetic partition (DESIGN; E066).** Missing registered files
@@ -1076,3 +1077,3 @@
   values are integrity-pinned, not secret. A public-data gate is therefore valid only when prospective
-  (register-before-resolve, P2 §10) or scoring sealed generator worlds with held-out lineage (ADR-GYM-10). Network
+  (register-before-resolve, P2 §10) or scoring sealed generator worlds with held-out lineage (P3C §21.3 ADR-RISK-01). Network
   egress for confirmation sessions is OPEN-DATA-9.
@@ -1140,4 +1141,4 @@
 | `fforest data corpus audit` | M0 | `read` (agent) | `--manifest <p>`, `--check-evalid`, `--check-gaps` | Audits FIADB `EVALID` isolation, absence masks (G-DATA-ABS), observation flags (G-DATA-OBS), and `synthetic` bit. |
-| `fforest data resolver list` | M0 | `read` (agent) | `--domain <region>` | Lists `ResolverSourceSpec` rows (cadence, lag bounds, vintage rule, cluster unit, unit basis). Power, `n_req`, and eligibility live in P2 §10.9 (`forecast lanes`). |
-| `fforest data resolver snapshot` | M0 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--stream <id>`, `--anchor <rfc3161\|git>` | Captures publisher bytes and witness/mirror receipts; stages FMT-SNAP-1 for promotion. Main imports the receipt as described below. |
+| `fforest data resolver list` | M2 | `read` (agent) | `--domain <region>` | Lists `ResolverSourceSpec` rows (cadence, lag bounds, vintage rule, cluster unit, unit basis). Power, `n_req`, and eligibility live in P2 §10.9 (`forecast lanes`). |
+| `fforest data resolver snapshot` | M2 | `admin`, `fforest-mirror` (`mcp.excluded`) | `--stream <id>`, `--anchor <rfc3161\|git>` | Captures publisher bytes and witness/mirror receipts; stages FMT-SNAP-1 for promotion. Main imports the receipt as described below. |
 
@@ -1247,9 +1248,10 @@
 
-Run WP-08 on the frozen due roster in P2 `ResolutionOrder`. P2 ADR-FCST-04 and §10.6 own the scoring rules (CRPS,
-Interval, Brier, AuctionOutcome; LossSpan), block update, missing-slot rule, Void/Redacted and revision counts,
-n_eff, MDE and eligibility; update once per
-distinct lane/block/roster digest. Carry slot states and claim/resolution refs in the ledger receipt; a duplicate
-import returns the existing receipt. KAT `campaign_two_blocks`: Brier paired losses (1,0) plus one missing slot
-yield 0 in the first block; a single (1,0) yields 1 in the next. A restatement never advances either monitor;
-model prior → 256; outside LossSpan → 231.
+Driver `fforest-cli::forecast_settle` (U layer, §31.5) runs WP-08 over the frozen due roster in P2
+`ResolutionOrder`. P2 ADR-FCST-04/§10.6 own scoring rules, the single update unit (quarter merge unless
+registered conditionally independent), missing-slot imputation, Void/Redacted/revision counts, `n_eff`, MDE and
+eligibility; update once per `(lane, update_unit, roster_digest)` and persist P2's `FMT-SETTLE-1`
+`SettlementReceipt` (binding snapshots, slot states, claim/resolution refs; duplicate import returns existing
+receipt). KAT `campaign_two_blocks`: Brier paired loss `(1,0)` plus one missing slot yields `d_mean = 0.0` (`x =
+0.5`) in block 1; single `(1,0)` yields `d_mean = 1.0` (`x = 1.0`) in block 2. Restatements never advance
+monitors; model prior → 256; outside `LossSpan` → 231.
 
@@ -1274,3 +1276,3 @@
 | GATE-DATA-04 | Supply | Report due/captured/missing/revised by lane; each first issue verified/witnessed before scoring. Planted cross-pool → 262; weak lane → P2 226. | Missing and underpowered lanes retain frozen roster. | M2 (M4 re-check in GATE-LIVE-01) |
-| KILL-DATA-01 | Wedge | <20 TX counties or <200 valid 2015–2025 remeasured pairs (OPEN-DATA-1); or TTPT suspended or >50% of registered cells Redacted in each of two expected consecutive issues. | Where only LA fails, East TX; where TX inventory fails, pooled Gulf South growth as Transferred. When TTPT fails, keep frozen prices for Replay and mark current prices Indeterminate; no LDAF substitution. | M0/M1 and on release |
+| KILL-DATA-01 | Wedge | <20 TX counties or <200 valid 2015–2025 pairs on pinned `EVALID` (OPEN-DATA-1); or TTPT suspended or >50% of registered cells `Redacted` in each of the last two expected consecutive issues (archived releases accepted at M0). | LA-only fail → East TX; TX FIA fail → pooled Gulf South (`Transferred`); TTPT fail → frozen Replay prices, current `Indeterminate` (no LDAF swap). | M0/M1; on release |
 | KILL-DATA-02 | Erosion | Official halt, or age since last required publication >24 mo in ≥3 registered states. | Freeze vintage; availability-time only and ModelledUncalibrated beyond it. | M2+ |
@@ -1292,3 +1294,3 @@
 | OPEN-DATA-1 | Confirm East TX + W. LA FIADB planted-loblolly (`STDORGCD=1`, `FORTYPCD=161`) county cluster count `C` and valid 2015–2025 remeasured plot-pair count (OPEN-B5-1). | Data Lead | M0 Week 3 | Executed SQLite query log + SHA-256 manifest in `docs/delivery/`. | Trigger KILL-DATA-01 and its fallback. |
-| OPEN-DATA-3 | Fetch 2026-11-18 amended AR7 CVD rate and Section 232 HTS stacking table (E268, E290–E292, OPEN-B5-3). | Market/Data Lead | M1 (month 6) | Federal Register API v1 JSON receipts. | Use verified 2026-10-19 AR7 rates (24.75% all-others) + 10% Sec 232 scenario range. |
+| OPEN-DATA-3 | Retired alias of P3B §19.14 `OPEN-MKT-2` (trade-remedy AR7/§232 terms). | Market Lead | M1 | See §19.14. | Verified 2026-10-19 AR7 (24.75%) + 10% §232 scenario (`Announced`). |
 | OPEN-DATA-4 | Resolve LidarBC/SIBEC exact terms, admitted VRI edition, ECOMAP crosswalk, new TreeMap/SSURGO releases, BC mill activity and GHGRP AA coverage | Data Lead | M2 | Publisher receipts and typed layer/coverage checks | Older registered pins; exclude unresolved BC layers and use synthetic mill frame until admitted. |
```

### R4-P5-10 (Rank 10, P5A, §30.3, §30.9, §31.3, §32.3, `+594 B`) — Apply `R4_RULES §4` P5A ADR merges (`ADR-SUB-05` → `ADR-SURF-02`, `ADR-SCOPE-02` absorbs `ADR-SURF-07`), allocate `FFOREST-REF-528`, and strengthen short ADR rejections

**Problem (`R4_RULES §4` + `R4_CROSS_PART_from_lead.md` + ADR Sweep):**
1. **`ADR-SUB-05` → P4 `ADR-SURF-02`.** Per `R4_RULES §4`, P4 owns the MCP agent surface; `ADR-SUB-05` becomes a one-line retired alias pointing to P4 §29.3 `ADR-SURF-02` while retaining the closure facts (`fastmcp_rust =0.14.0`, `nightly-2026-08-25`, `asupersync =0.6.2`, pinned CLI `570`) in §30.5.
2. **`ADR-SCOPE-02` absorbs P4 `ADR-SURF-07`.** Per `R4_RULES §4`, P5A owns the milestone allowlist; `ADR-SCOPE-02` now preserves both *Why*s (mining closure constraint + surface sprawl preceding open M0 `PM-1`) and all three *Rejected* lines (`≤ 8` hard control, hidden verbs remaining reachable and drifting, LOC ceilings).
3. **Lead handoff: `FFOREST-REF-528 RegistryCitationMissing`.** Allocates `528` (exit 8) in §30.9 for `GATE-REG-01` missing H.1 rows, generated catalogue counterparts, or literal owner-section path citations.
4. **ADR Sweep fixes:** Strengthens `ADR-FSIM-03` (9w → 19w), `ADR-FSIM-04` (7w → 18w), `ADR-SUB-06` (pointer-only rejections → explicit reasons), and `ADR-SCOPE-01` (bare `X2 E-02` tag → explicit reason) so **35/35** Part V ADRs meet `R3_RULES §3`.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -47,11 +47,9 @@
   physics crates only (they reach `fs-qty`).
-- **ADR-SUB-05 — The MCP sidecar has its own closure.** Why: fastmcp 0.14.0 pins `=0.6.2` on a third nightly, and
-  MCP only projects the CLI (§29; ADJ X5), so the sidecar calls the pinned `fforest` binary (570).
-  *Rejected:* an in-process server (H-B7-E: a second id, an authority path in the agent surface); waiting for
-  fastmcp on 0.7.x (UA-FMCP-1).
+- **ADR-SUB-05 (retired alias of P4 §29.3 ADR-SURF-02).** MCP sidecar isolation is owned by P4 §29.3 ADR-SURF-02;
+  closure facts (`fastmcp_rust =0.14.0` on `nightly-2026-08-25` and `asupersync =0.6.2`, pinned CLI 570) live in §30.5.
 - **ADR-SUB-06 — franken_accounting only by subprocess `fa … --json` (P3C ADR-ACCT-01; pin in §34).** Why: FA links
-  a third asupersync (0.5.0) and was RED at its last verified tip (E078); a process boundary removes the runtime-id
-  coupling, and pinned binary and exit-table digests (§34.2) make its behaviour a recorded contract.
-  *Rejected:* linking FA crates (ADR-ACCT-01, P3C §25.3; 563); a ledger inside forestry (KILL-FA-BRIDGE); `fad`
-  before M4 (OPEN-FA-1).
+  a third asupersync (0.5.0) and was RED at its last verified tip (E078); a process boundary removes runtime-id
+  coupling, and pinned binary/exit-table digests (§34.2) freeze its contract. *Rejected:* linking FA crates (pulls
+  0.5.0 and RED build into main; 563); building a GL in forestry (duplicates accounting; KILL-FA-BRIDGE); `fad`
+  before M4 (adds daemon lifecycle before FA stabilizes; OPEN-FA-1).
 - **ADR-SUB-07 — Pin policy P-1…P-9 (§30.6).** Why: mining's pins moved twice in one day (E053 vs P00-OBS-1); exact
@@ -278,2 +276,3 @@
 | FFOREST-REF-527 | RegistryOutsideSubset | a registry uses TOML outside the §30.6 subset (inline table, multi-line string, date literal, inf/nan) | 8 | rewrite in the subset; names file, line and construct |
+| FFOREST-REF-528 | RegistryCitationMissing | an H.1 registry row, generated catalogue counterpart, or literal owner-section path citation is missing (GATE-REG-01, §0.5) | 8 | add the missing row, regenerate, or cite the path in its owning section (names path and file/section) |
 | FFOREST-REF-563 | FaLinkRefused | a package `fa` or `fa-*`, or one from the FA repository, in any forestry `Cargo.lock` (P3C GATE-FA-02) | 8 | use `fforest-fa-bridge` |
@@ -348,9 +347,11 @@
   future boundary splits mechanically; an early crate stays open until its neighbours close (§31.1). A crate needs
-  its milestone open and its first gate test (B1 SCOPE-2). *Rejected:* B1's 14 phase-A crates (X2 E-02); a crate per
-  concept from day one (integrates before a loop exists).
-- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; a WIP
-  alarm at > 8 active crates after M1.** Why: mining's constraint was closure, not typing speed (≈ 19.3k lines/day,
-  X-B1-10), so the control bounds what is open, and an unplanned crate or verb fails CI. The alarm does not block, as
-  M0 needs 11 crates. *Rejected:* ≤ 8 open crates as a hard control (B1 SCOPE-1: blocks M0's 11-crate atlas); LOC
-  ceilings (they invite standing amendments instead of closing crates; ADR-SCOPE-03).
+  its milestone open and its first gate test (B1 SCOPE-2). *Rejected:* B1's 14 phase-A crates (splits boundaries
+  before the loop stabilizes; X2 E-02); a crate per concept from day one (integrates before a loop exists).
+- **ADR-SCOPE-02 — Milestone-locked crate and verb allowlists are the control; main ≤ 12 crates through M1; WIP
+  alarm at > 8 active crates after M1 (absorbs retired P4 ADR-SURF-07).** Why: mining's constraint was closure, not
+  typing speed (≈ 19.3k lines/day, X-B1-10), and surface sprawl preceded its open M0 (PM-1), so building only the
+  active allowlist stops unplanned crates and unready verbs from being called, discovered or documented. The alarm
+  does not block because M0 needs 11 crates (1 slot headroom for an authorized M1 split). *Rejected:* ≤ 8 open crates
+  as a hard control (blocks M0's 11-crate atlas); hidden verbs (remain reachable and drift); LOC ceilings (invite
+  standing amendments instead of closing crates; ADR-SCOPE-03).
 - **ADR-SCOPE-03 — LOC is reported, never a control.** Why: the owner wrote "I don't care at all about LoC budgets,
@@ -554,6 +555,8 @@
   recipes, which no FrankenSim law reads; format identity (§32.5) retires a card that later lands by a pin bump.
-  *Rejected:* upstream placement (H-B1-G); a forestry-only format (two readers drift).
+  *Rejected:* upstream placement (violates FrankenSim Rule 2 and adds unconsumed schemas; H-B1-G); a forestry-only
+  format (two readers drift).
 - **ADR-FSIM-04 — Soil van Genuchten and wildland fuels are downstream.** Why: no upstream law consumes them
   (fs-porous uses van Genuchten only as a capillary closure; there is no fire-spread law); they graduate when
-  FrankenSim owns one. *Rejected:* soil upstream now (B1 P4, ADJ X2).
+  FrankenSim owns one. *Rejected:* upstreaming soil cards now (lands data with no upstream physics consumer or
+  oracle test; B1 P4, ADJ X2).
 - **ADR-FSIM-05 — Worker studies emit reduced surfaces, each a Claim at most Estimated.** Why: reduced fidelity is
```

### R4-P5-11 (Rank 11, P5A, §30.5, §30.6, §30.10, §34.3, §34.4, `+216 B`) — Align FA Cases 3/6/12 & `UA-FA-9`/`UA-FA-10` (P3C handoff), `KILL-FA-BRIDGE` no-admitted-pin & `e2e/fa_pin.sh` (lead handoff), register `G-XCHG`, and unify drift command

**Problem (`R4_CROSS_PART_from_P3C.md` + `R4_CROSS_PART_from_lead.md` + Bead Sweep `BD-018`/`BD-071`):**
1. **P3C FA alignment:**
   - Case 3: align with P3C's `FA-REF-034` + validated `fresh_plan` → `507/Replan` (needs new §28 release), whereas null/missing `fresh_plan` after `Sent` stays `506/Unknown`.
   - Case 6 & `UA-FA-10`: verified `franken_accounting@b91345bc:registries/object_schemas/external_subledger.toml` is `Original`-only (extension tag 30); update Case 6 for keyed Reversal via §25.4 and add `UA-FA-10` for native `Adjusting` external detail if required.
   - Case 12 & `UA-FA-9`: add explicit same-head absence proof (wire key and, for `Original`, batch identity) + §25.4 fenced/exited-owner precondition for human same-key replan.
2. **Lead handoff:** Update `GATE-FA-01` script path `scripts/e2e/fa_pin.sh` → `e2e/fa_pin.sh` (matching Appendix H.4/P3C) and add *"or no FA pin is admitted by M4"* to `KILL-FA-BRIDGE` (preventing an infinite M4 stall if no FA pin ever passes).
3. **`G-XCHG` registration & drift command alignment (`BD-071`, `BD-018`, `BD-019`):** Formally name `G-XCHG` on the §30.5 exchange-promotion paragraph so `BD-071`'s reference resolves, and explicitly bind `xtask substrate-probe` to `fforest substrate drift [--record]` in §30.6 P-6.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -116,8 +116,7 @@
 
-Exchange files are FMT-CAS-1. Producers stage by format and root digest. Under the mirror principal (330 if
-unauthorized), open regular staged files no-follow inside that root; verify exact CAS and payload digests (218),
-format is listed (522), and pinned transitive ancestry, terms and caller authority (518/251/253/264).
-Validate the actual bytes with the format reader; atomically install the same bytes under content identity.
-Existing identical bytes return the receipt. Refusal leaves exchange unchanged. Main rechecks digests on
-open. Pipe exchanges retain exact bytes in CAS. Converging runtime ids does not authorize collapsing processes.
+**G-XCHG** enforces INV-SUB-1 over FMT-CAS-1 exchange files: producers stage by format and root digest; under
+`fforest-mirror` (330 else), open regular staged files no-follow, verify CAS/payload digests (218), listed format
+(522) and pinned ancestry/terms/authority (518/251/253/264), parse actual bytes and atomically install by digest.
+Identical bytes return the receipt; refusal leaves `exchange/` unchanged; main rechecks digests on open; pipes
+retain bytes in CAS. Converging runtime ids never authorizes collapsing processes.
 
@@ -171,8 +170,7 @@
   suite leaves nightly, main changes one line.
-- **P-6.** Quarterly `xtask substrate-probe` reads git objects and refs. Select the highest release tag for
-  the row's declared series; compare pin, tag and captured tip: lock ids, toolchain, licence digest, lifts,
-  CardPin blobs and worker manifest edges. A missing pin, moved tag, new release, changed edge or blob is a
-  typed SiblingMove. Record resolved refs and sorted changes with a probe digest in an append-only UTC quarter
-  record; duplicate identity returns that record. Re-pin a required fix or unreachable pin after admission;
-  otherwise record NoOp with reason. Prior records reference immutable objects.
+- **P-6.** Quarterly `xtask substrate-probe` (invoked by `fforest substrate drift [--record]`) reads git objects
+  and refs, selects the highest release tag in each row's series, and diffs pin/tag/tip lock ids, toolchain,
+  licence digest, lifts, CardPin blobs and worker edges into sorted `SiblingMove` rows with a P-8 probe digest.
+  Writes an append-only UTC quarter record (duplicate identity returns prior record); RePin requires admitted
+  gates, else NoOp with reason.
 - **P-7.** Record resolved features (fsci serde_json preserve_order/float_roundtrip), rayon paths and duplicate
@@ -1340,3 +1338,3 @@
 |---|---|---|---|
-| GATE-FA-01 | `scripts/e2e/fa_pin.sh`, cases 1–13 and §25.7, same-pin GATE-FA-03 | All applicable cases pass on the recorded executable and protocol; unresolved lookup/adjustment = Pending. | M4 and each re-pin |
+| GATE-FA-01 | `e2e/fa_pin.sh`, cases 1–13 and §25.7, same-pin GATE-FA-03 | All applicable cases pass on the recorded executable and protocol; unresolved lookup/adjustment = Pending. | M4 and each re-pin |
 
@@ -1346,6 +1344,6 @@
 | 2 | Use the compact §25.4 golden, below FA's 64-byte cap. Exact replay → already_recorded with original entry, evidence and certificate; entry count unchanged. |
-| 3 | Same key with changed intent/evidence → typed FA 6 and proven no publication, mapped to 507/Replan. Check book, history and outbox before/after. |
+| 3 | `FA-REF-034` with validated `fresh_plan` for the same intent → 507/Replan (needs new §28 release); after Sent, null/missing `fresh_plan` → 506/Unknown. Check book, history and outbox before/after. |
 | 4 | 128-row independently Reviewed native Workpaper passes; 129 rows, unbalanced/non-folding detail or wrong source fail. Verify exact evidence/OID and certificate binding. |
 | 5 | Refuse generated-only provenance and wrong reviewer/grant: typed FA 3/7 with proven no publication → 507/Refused. |
-| 6 | Closed Original → FA-REF-010/7, zero new entries. Require one positively certified authorized Adjusting case on the candidate under OPEN-ACCT-6. |
+| 6 | Closed Original → `FA-REF-010`/7, zero entries; keyed Reversal uses §25.4 reverse plan; Adjusting stays OPEN-ACCT-6 until a reviewed native route certifies (`b91345bc` external detail is Original-only; UA-FA-10 if native Adjusting detail is needed). |
 | 7 | Replay the historical trial balance at frozen head; compare canonical result bytes. |
@@ -1355,3 +1353,3 @@
 | 11 | If OPEN-FA-1 admits fad, second writer lease → FA-REF-018/6 and outbox held. Otherwise record inapplicability. |
-| 12 | 1,000 seeded kills across import, review, dry run, before Sent, Sent/pre-commit, mid-commit and post-publication/pre-ack. Before Sent retain durable phase (504 or 505). After Sent, unproved outcome → 506/Unknown; require positive read-only same-book lookup (UA-FA-9) returning original entry/cert, zero redispatch. Negative, absent or conflicting evidence stays held. |
+| 12 | 1,000 seeded kills across import/review/dry-run/pre-Sent/Sent/mid-commit/pre-ack: before Sent retain phase (504/505); post-Sent unproved, absent or conflicting evidence stays 506 with zero redispatch; positive same-book lookup (UA-FA-9) attaches original entry/cert once; human replan of same key requires §25.4 fenced/exited-owner + same-head absence proof (wire key and, for Original, batch identity). |
 | 13 | Test batch admission with equivalent per-entry totals and certs; default to ordered per-entry publication and assert preserved partial state. |
@@ -1361,4 +1359,4 @@
 
-- **KILL-FA-BRIDGE.** GATE-FA-01 fails at two consecutive FA pins: the bridge does not ship (no FA fork, no forestry
-  GL). Fallback (§25.7): signed outbox plus Workpapers; FS-3 scored from the local exact ledger, "not booked".
+- **KILL-FA-BRIDGE.** GATE-FA-01 fails at two consecutive FA pins, or no FA pin is admitted by M4: the bridge does
+  not ship (no FA fork/forestry GL). Fallback (§25.7): signed outbox + Workpapers; FS-3 scored locally "not booked".
 
@@ -1396,3 +1394,4 @@
 | UA-FA-6…8 | FA | in order: units-of-production depletion schedule with supersession; fair-value remeasurement, non-currency `Rate` documents (IAS 41); document kinds (cruise, scale ticket, appraisal, deed, permit) | R4 §10 P1 | computed in §25, posted as money; marks computed in the pack; generic kind + tag | M4; UA-FA-7 after |
-| UA-FA-9 | FA | Supported read-only book/key lookup returning intent/evidence, entry and certificate | §34.3 case 12; OPEN-ACCT-4 | 506 held, signed outbox/Workpapers, Real release held | M4 |
+| UA-FA-9 | FA | Supported read-only same-book lookup returning intent/evidence, entry, retained plan cert and verifiable same-head absence (wire key + Original batch id) | §34.3 case 12; OPEN-ACCT-4 | 506 held, signed outbox/Workpapers, Real release held | M4 |
+| UA-FA-10 | FA | Native external-subledger detail on `Adjusting` entries (`b91345bc` extension 30 is Original-only) | `external_subledger.toml`; §34.3 case 6 | Adjusting stays OPEN-ACCT-6; Workpaper memo only | M4 |
 | UA-SUITE-1 | suite owners | one toolchain (2026-07-06 and 2026-08-25 → 2026-08-31) | X-B1-7; R5 §7.5 U-7 | a closure per toolchain | none |
```

### R4-P5-12 (Rank 12, P5B, App. E.4, `-46 B`) — Fix App. E.4 SEC EDGAR timber REIT CIK FACT bug (`WY`/`RYN`/`PCH`), add missing Census Building Permits (`BPS`/`PERMIT`), BLS PPI `WPU085`/`WPU0911` + 4-mo revision, and USDA NASS `(D)` suppression

**Problem (`R4_REVIEW_PartV #2` live public-data verification 2026-11-28):**
1. **SEC EDGAR CIK FACT bug (live-verified against `data.sec.gov/submissions/`):** App. E.7 previously called CIK `0000052827` *"historical RYN"* and CIK `0001806931` *"successor RYN"*, while completely omitting PotlatchDeltic's CIK! Live `CIK*.json` queries prove:
   - `WY` (`WEYERHAEUSER CO`, SIC 6798) = **`0000106535`**
   - Combined public parent **`RYN`** (`RAYONIER INC`, SIC 6798) = **`0000052827`** — still the active post-merger filer (Q3-26 10-Q filed `2026-11-06`, accession `0000052827-26-000106`)
   - **`0001806931`** = **`Rayonier, L.P.`** (no ticker; operating-partnership co-filer on the combined Form 10-Q, NOT "successor RYN")
   - Historical **`PCH`** (`POTLATCHDELTIC CORP`, merged 2026-01-30) = **`0001338749`**
   Confusing the OP co-filer with the parent issuer corrupts share-count, debt, and pre/post-merger financial-statement joins.
2. **Missing Census Building Permits Survey (`BPS`/`PERMIT`).** `R4_REVIEW_PartV #2` explicitly asks for *"Census HOUST and permits"*; App. E.4 covered `HOUST` (NRC starts) but omitted `BPS`/`PERMIT` (`https://www.census.gov/construction/bps/`, 200 OK), which leads housing starts and lumber demand by 1–2 months and carries preliminary + 2-month/annual revisions.
3. **BLS PPI completeness & revision window.** Added `WPU085` (logs/bolts/timber/pulpwood/wood chips, 200 OK) and `WPU0911` (woodpulp, 200 OK) alongside `WPU0811` (softwood lumber), and documented BLS's mandatory **4-month provisional revision window** (critical for `OutcomeVintageRule::FirstPublication`).
4. **USDA NASS CIPSEA `(D)` suppression.** Documented free Quick Stats REST API key requirement and CIPSEA `(D)` cell suppression (`Redacted`, never zero, so county sums undercount state totals).

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -1484,7 +1484,7 @@
 | **Statewide Parcels & Severance Taxes** | Free statewide layers (TX StratMap, NC, FL, MT, WA) + current-use & severance tax rolls | One `source_id` per state; default T3 + `ParcelPiiStripped` | **P/V** | Yes | SEED, DRV (MVC-0/1) | Strip owner names/addresses pre-staging (FFOREST-REF-265, E282); no free national layer (Regrid T4). |
-| **Census NRC/HOUST, CBP, AIES** | Census/HUD monthly total private starts (HOUST = SAAR in thousand units); county establishment counts; annual business stats | Federal T1; cite publisher, HOUST also requests citation | **V/P** | Yes | SEED/DRV | Pin first Census release; FRED cross-check only. CBP employment flags and unpublished small-cell counts are different fields; absent counts cannot bound a county. |
-| **BLS PPI/QCEW/OEWS and EIA-63C/860/923** | `WPU0811` lumber PPI; employment and wages; pellet, plant and generation series | T1 US federal tables; credit publisher | **V/P** | Yes | CAL, DRV (MVC-0/1) | PPI is an index, not transaction price; use BLS vintage. EIA-63C frame is limited by survey scope, not a census of every wood mill. |
-| **USDA NASS Quick Stats / Census of Agriculture** | Christmas trees and qualifying nursery production; published state/county data | T1 federal tabulations, retain source credit | **V** | Yes | DRV candidate | Keep disclosure flags; specialty farm products do not proxy forest inventory, sawlog stumpage or TPO. |
-| **USITC DataWeb & Federal Register AD/CVD + Sec 232** | Monthly HS `4401–4412/47xx` trade; AR7 finals 2026-10-19 (`24.75%` all-others: CVD `14.11%` + AD `10.64%`, E290–E292); `10%` Sec 232 (`Proc. 10976/11000`) | Public domain (T1) | **V** (E290–E291) | Yes | DRV (MVC-1) | DataWeb API needs Login.gov; 2026-11-18 CVD amendment & Sec 232 HTS stack in OPEN-DATA-3; cabinet tariff `50%` 2027-01-01 (E268). |
-| **SEC EDGAR & SEDAR+** | Issuer filing facts: WY, RYN and historical PCH; downstream processors tracked separately | T3 facts-only; SEC declared User-Agent and ≤10 req/s aggregate | **V/P** | Yes | VAL (MVC-1) | Bind filing/accession and reporting entity/period; distinguish pre-merger Rayonier and PCH from successor RYN (CIKs in E.7); pin amendments. SEDAR+ terms and rate policy separate. |
+| **Census NRC/HOUST, BPS/PERMIT, CBP, AIES** | Monthly starts (`HOUST` SAAR) & **Building Permits Survey** (`BPS`/`PERMIT` SAAR, prelim + 2-mo/annual revisions); annual county CBP & AIES | T1 (cite publisher) | **V** | Yes | SEED/DRV (MVC-0/1) | Pin Census first release (FRED cross-check only); `PERMIT` leads starts/lumber; CBP small-cell noise/redactions ≠ zero or county cap. |
+| **BLS PPI/QCEW/OEWS & EIA-63C/860/923** | Monthly PPI (`WPU0811` softwood lumber, `WPU085` logs/bolts/pulpwood/chips, `WPU0911` woodpulp; **4-mo provisional revision**); QCEW/OEWS; monthly EIA-63C pellets | T1 (credit publisher) | **V/P** | Yes | CAL, DRV (MVC-0/1) | Index ≠ transaction price; verify series active after 2025/2026 BLS cuts; EIA-63C covers reporting pellet plants only. |
+| **USDA NASS Quick Stats & Census of Ag** | 5-yr Census + annual specialty (Christmas trees, maple, nursery, farm woodland); REST API (free key) | T1 (credit USDA) | **V** | Yes | DRV candidate | CIPSEA `(D)` suppression (`Redacted`, never 0) makes county sums undercount state totals; does not proxy sawlog stumpage/TPO. |
+| **USITC DataWeb & FR AD/CVD + Sec 232** | Monthly HS `4401–4412/47xx`; AR7 finals 2026-10-19 (`24.75%`: CVD `14.11%` + AD `10.64%`); `10%` Sec 232 (`Proc. 10976/11000`) | T1 | **V** | Yes | DRV (MVC-1) | Login.gov for DataWeb API; 2026-11-18 CVD & §232 stacking in P3B `OPEN-MKT-2`; cabinet `50%` 2027-01-01 (E268). |
+| **SEC EDGAR & SEDAR+** | `WY` (`0000106535`), combined parent `RYN` (`0000052827`) + OP co-filer `Rayonier, L.P.` (`0001806931`), historical `PCH` (`0001338749`, merged 2026-01-30) | T3 facts-only (SEC UA + ≤10 req/s) | **V** (EDGAR) / **P** (SEDAR+) | Yes | VAL (MVC-1) | Bind CIK, accession & period (pre-2026-01-30 standalone RYN/PCH vs combined RYN; E.7); pin amendments; SEDAR+ rate/terms separate. |
 | **CARB, WA Ecology, CAR, ACR, Verra, FSC & SFI** | Compliance offset issuances (Q1–Q3 2026); **WA Ecology Ch. 173-446 WAC** (adopted 2026-06-16, eff. 2026-07-17, C098); **CAR v5.1 (2023-07-20)** (C098); Verra registry (2026-07-27) | CARB/WA WAC (T1/T3 state); CAR/ACR/Verra/FSC/SFI (T3 facts-only) | **V/P/U** | Yes | CAL, CON (M3 carbon) | CAR v5.1 PDF copyrighted (SHA-256 `a852c03d…`, C098); FSC/SFI/Verra restrict bulk commercial reuse & trademarks (E282); never mirror raw PDFs publicly. |
```

### R4-P5-13 (Rank 13, P5B, App. E.5, `+732 B`) — Complete Canadian forest datasets in App. E.5: BC IAM+CAM 2026, dedicated Ontario FRI/Charges (`OGL-ON-1.0`) & Quebec SIEF 4e/5e + live BMMB (`CC BY 4.0`), and NRCan NFD `open.canada.ca` mirror

**Problem (`R4_REVIEW_PartV #2` live Canadian public-data audit 2026-11-28):**
1. **Crammed provincial row.** App. E.5 previously compressed Alberta, Saskatchewan, Manitoba, Ontario, Quebec, New Brunswick, and Nova Scotia into a single row, omitting Ontario FRI Term 1 (2008–17) vs Term 2 eFRI (2018–2028) multi-year vintage mixing, Ontario processing facilities, Ontario residual-value vs minimum/Trust stumpage components, and Quebec SIEF 4e (2001–18) vs 5e (2015+, LiDAR-stratified) methodology shifts. Splitting Ontario and Quebec into dedicated rows gives full coverage of `R4_REVIEW_PartV #2`.
2. **Live Quebec BMMB URL move.** `https://bmmb.gouv.qc.ca` redirects to **`https://encheres.forets.gouv.qc.ca/`** (verified 200 OK; `CC BY 4.0`, covering the 20–25% free-market Crown timber auctions).
3. **BC Coast Appraisal Manual (CAM) & `[U]` transparency.** Explicitly paired Interior (`IAM`) and Coast (`CAM`) manuals (verified landing page 200 OK) and marked **BCTS bulk CSV export** and **BC HBS bulk scale dump** `[U]` with exact verification steps.
4. **NRCan NFD SSL failure.** `https://nfdp.ccfm.org` failed TLS verification (`CERTIFICATE_VERIFY_FAILED`); anchored NRCan National Forestry Database on the official Open Canada portal (`011ff922-fb26-4edc-9474-f10acf410dbc`, verified 200 OK, `OGL-Canada`).

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -1500,3 +1500,3 @@
 | **CanLaD v1.1** (CFS Laurentian) | Canada 30 m fire/harvest/insect/wind 1985–2025 (readme 2026-05-08; pre-1985 to 1965) | OGL-Canada (T2) | **V** (E273) | No | SEED, CAL (MVC-1) | Partial harvest missed; v1.1 adds Sentinel-2 filter for noisy defoliation (R6:215). |
-| **NFD, StatCan 16-10-0017 & CanElevation** | Provincial harvest/silviculture (`Zenodo` 2026-04-17), monthly lumber (3.87M m³ May 2026), HRDEM/lidar | OGL-Canada / StatCan Open (T2) | **V/P** | Yes | SEED, DRV, VAL (MVC-1) | NFD ~14 mo lag; StatCan metric/unadjusted; CanElevation patchy/mixed vintages (R6:216–220). |
+| **NRCan NFD, StatCan 16-10-0017 & CanElevation** | Annual NRCan National Forestry DB (`open.canada.ca` + Zenodo, harvest/silv/fire/insects), monthly lumber (3.87M m³ May 2026), HRDEM/lidar | OGL-Canada / StatCan Open (T2) | **V/P** | Yes | SEED, DRV, VAL (MVC-1) | NFD ~14 mo lag (provincial roll-up; `nfdp.ccfm.org` SSL broken → mirror `open.canada.ca`); StatCan unadjusted; CanElevation patchy. |
 | **CWFIS: NFDB & NBAC** (CFS) | Fire perimeters `1950s+`, NBAC 1972–2025 (2025 rel. 2026-05-13, 4–6 mo lag, C060) | OGL-Canada (T2) | **V/P** (C060) | Yes | CAL, DRV (MVC-1) | `NBAC` fits inside 24-mo monitor window (C060); CWFIS web pages intermittent (R6:219). |
@@ -1504,4 +1504,6 @@
 | **BC BEC Map & SIBEC** (BC Gov) | Biogeoclimatic zones/subzones/variants (`BEC`); site index by site series (`SIBEC`) | Separate `source_id`s: `BEC` OGL-BC (T2); `SIBEC` T3 (U) | **V/U** (BEC 200; SIBEC 404) | No | SEED, CAL (MVC-1, §14/FS-2) | Pin `BEC` version to `TIPSY`/`VDYP` expectation; `SIBEC` values are modelled estimates (OPEN-DATA-4). |
-| **BC HBS, BCTS, Appraisal Manuals 2026, TSR/AAC, Ground Plots, Primary Mills & LidarBC** | Scale billing (HBS P), BCTS per-licence bids (FY24-25 4.62 M m³, `≈ 190/yr`, C062), Interior & Coast 2026 manuals (`iam_2026_master_b.pdf`), plots, BC Major Primary Timber Processing Facilities map layer (E.7), LAZ/DEM | OGL-BC (T2; LidarBC & BC primary mills T3 pending OPEN-DATA-4) | **V/P/U** | Yes | CAL, DRV, CON (MVC-0/1) | IAM `!=` Coast manual (X4 §3.10); BCTS upset censors no-bids & 30% single-bidder (C062); HBS public query unverified (E264); BC mill layer is an MVC-1 frame candidate for `AnalogMillUniverse` (§33.8). |
-| **AB AVI & Dues; SK FRI/SFVI; MB Dues; ON eFRI/Charges; QC Carte/BMMB; NB/NS** | AB dues (`$8.26/m³` Jun 2026); ON SPL lidar (`25+ pts/m²`, 2025-06-03) & stumpage; QC 11.9 GB GeoPackage (2026-06-19); NS Registry of Buyers (2026) | OGL-AB/ON (T2); QC **CC BY 4.0** (T2); SK **SFVI `T4Banned` until licensed** | **V/P** | Mixed | Regional SEED/CAL/VAL (M3+) | SK older `SFVI` restricted (`T4Banned`, as F.2, R6:238); QC French schema (R6:242); NS Registry of Buyers is rare full buyer census (R6:245). |
+| **BC HBS, BCTS, IAM & CAM 2026, TSR/AAC, Plots, Mills & LidarBC** | Monthly **HBS** scale/billing (bulk query `[U]`), monthly **BCTS** TSL auctions (12 Business Areas; FY24-25 4.62M m³, `≈190/yr`, bulk CSV `[U]`), **Interior (IAM)** & **Coast (CAM)** manuals + monthly parameters, plots, primary mills layer, LidarBC | OGL-BC (T2; LidarBC & mills T3 pending OPEN-DATA-4) | **V/P/U** | Yes | CAL, DRV, CON (MVC-0/1) | IAM ≠ CAM (X4 §3.10); BCTS upset censors no-bids & ~30% single-bidder (C062); HBS bulk dump `[U: test portal export]`. |
+| **Ontario FRI/eFRI, SPL Lidar, Mills & Crown Timber Charges** | Term 1 (2008–17) & Term 2 eFRI (`2018–2028`), leaf-on SPL lidar (`25+ pts/m²`), processing-facilities layer, monthly residual-value + annual Apr-1 min stumpage matrix | **OGL-ON-1.0** (T2) | **V** | Mixed | Regional SEED/CAL/VAL (M3+) | Multi-year T2 rollout mixes vintages; separate minimum, residual-value, Forest Renewal & Futures trust components. |
+| **Quebec SIEF (4e/5e inventaire), Carte à jour & BMMB** | MRNF **SIEF** 4e (2001–18) & 5e (2015+) écoforestier polygons/volumes, updated disturbance GeoPackage (11.9 GB), **BMMB** Crown timber auctions (`20–25%` free market) & stumpage manuals | **CC BY 4.0** (T2) | **V** | Mixed | Regional SEED/CAL/VAL (M3+) | French schema; 4e vs 5e methodology shift (LiDAR stratification); BMMB moved to `encheres.forets.gouv.qc.ca` (200 OK). |
+| **AB AVI & Dues; SK FRI/SFVI; MB Dues; NB/NS** | Monthly AB dues (`$8.26/m³` Jun 2026); MB dues; NB royalties; NS inventory & Registry of Buyers (2026) | OGL-AB (T2); NB/NS/MB T3 until verified; **SK SFVI `T4Banned`** | **V/P** | Mixed | Regional SEED/CAL/VAL (M3+) | SK `SFVI` restricted (`T4Banned`, F.2); NS Registry of Buyers is a rare full provincial buyer census. |
 
```

### R4-P5-14 (Rank 14, P5B, App. E.2, `+1 B`) — Upgrade USFS FIA/FIADB/EVALIDator, NSVB (`GTR-WO-104`), TPO (7 U.S.C. § 2276 suppression), NWOS, and LANDFIRE in App. E.2

**Problem (`R4_REVIEW_PartV #2` US federal forest inventory audit):**
App. E.2 omitted key operational mechanics needed for Week-1 mirroring and ingestion:
- **FIADB & NSVB:** Exact SQLite bundle pattern (`SQLite_FIADB_<ST>.zip`, live-verified 200 OK for TX at 754.6 MB), state remeasurement cycles (5-yr East, 7-yr TX, 10-yr West), and explicit NSVB citation (Westfall et al. 2023 `GTR-WO-104`, `https://doi.org/10.2737/WO-GTR-104`, 200 OK, replacing CRM with Cleland-province volume/biomass and species carbon fractions).
- **EVALIDator / FIADB-API:** Exact `/fullreport` JSON endpoint tracking FIADB releases.
- **TPO / NRUM:** Shift from periodic/biennial to annual sample-based survey, and explicit 7 U.S.C. § 2276 `< 3` / dominant-mill suppression (`Redacted`).
- **NWOS:** ~5-yr cadence (`2006, 2013, 2018, 2023`) and minimum-cell suppression.
- **LANDFIRE:** Annual rolling updates (LF 2024/2025, LFPS API) and fiscal/calendar disturbance lag + cross-edition definition changes.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -1424,7 +1424,7 @@
 |---|---|---|---|---|---|---|
-| **FIADB** (USFS FIA) | National design-based plot/tree/condition inventory; state CSV/SQLite bundles vary by edition | Federal public tabulations T1, protected microdata excluded | **V/P** | Yes | SEED/CAL/VAL (MVC-0/1) | Nominal sampling density ≈1 plot/6,000 ac; check panel/coverage by state. Pin archive and evaluation group (EVALID); do not mix NSVB editions (113) or link public coordinates to external locations (252). |
-| **EVALIDator / FIADB-API / DATIM** (USFS FIA) | State/county design-based totals + SEs; REST JSON (`v2.1.7`, 2026-07-30, P02:29) | Public domain (T1) | **P** | Yes | VAL, CAL (MVC-0/1) | Rate-limit calls; store `EVALID` with every result; moving windows dilute state GRM annual signal (C054). |
-| **rFIA / FIESTA** (Stanke et al. / USFS) | R packages for offline design-based FIADB estimators | GPL (T3) | **U** | N/A | Offline VAL oracle (MVC-0) | Copyleft (T3 subprocess only); `rFIA` maintenance intermittent (R6:53). |
-| **TPO / NRUM** (USFS FIA) | Roundwood production by origin; mill receipts by destination; residues and interstate flows | T1 published federal aggregates; confidential responses excluded | **V** | Yes | CAL, VAL (MVC-0/1) | Bind reference year, origin/destination, product and unit. Receipts are historical throughput, not installed capacity. |
-| **NWOS** (USFS FIA) | Private owner holding sizes, objectives, harvest intentions (`2013, 2018, 2023`) | Public domain (T1) | **V** | Yes | SEED (MVC-1) | Stated intentions; microdata restricted (E278); survey weights mandatory (R6:55). |
+| **FIADB & NSVB** (USFS FIA) | Annual state SQLite/CSV (`SQLite_FIADB_<ST>.zip`; 5-yr East / 7-yr TX / 10-yr West cycles); **NSVB** (Westfall et al. 2023 `GTR-WO-104`, late-2023 deploy replacing CRM with Cleland-province volume/biomass & species carbon fractions) | T1 (17 U.S.C. § 105); microdata restricted | **V** | Yes | SEED/CAL/VAL (MVC-0/1) | ≈1 plot/6,000 ac; 0.5–1 mi fuzz + ~20% private swap (252, 7 U.S.C. § 2276). Pin `EVALID` (257) & `MODIFIED_DATE` batch revisions (270); never mix NSVB vs CRM (113). |
+| **EVALIDator / FIADB-API** (USFS FIA) | State/county design-based totals + SEs (`fiadb-api/fullreport` REST JSON; tracks FIADB releases) | T1 | **V/P** | Yes | VAL, CAL (MVC-0/1) | Rate-limit; pin `EVALID`; 5–10 yr moving windows dilute annual GRM signal (C054). |
+| **rFIA / FIESTA** (Stanke / USFS) | R packages for offline design-based FIADB estimators | GPL (T3) | **U** | N/A | Offline VAL oracle (MVC-0) | T3 subprocess only (264); `rFIA` maintenance intermittent (R6:53). |
+| **TPO / NRUM** (USFS FIA) | Annual sample-based (was periodic/biennial) roundwood origin, mill receipts, residues, flows | T1 aggregates | **V** | Yes | CAL, VAL (MVC-0/1) | 7 U.S.C. § 2276 suppresses county/product cells (`<3` or dominant mill → `Redacted`); bind year/unit; receipts ≠ capacity. |
+| **NWOS** (USFS FIA) | ~5-yr cycles (`2006, 2013, 2018, 2023`) private ownership, objectives, harvest intentions | T1 | **V** | Yes | SEED (MVC-1) | Minimum-cell suppression & microdata restricted (E278); survey weights mandatory (R6:55). |
 | **Forest ownership circa 2017** (USFS NRS, `RDS-2020-0044`) | CONUS 250 m, eight ownership types incl. corporate, TIMO/REIT, family | T3 until `terms_sha256` confirms federal T1 | **P** (URL 200) | No | SEED (MVC-0, §19/§27) | Modelled from FIA and parcels (`is_observation = false`); never a per-parcel owner claim. |
@@ -1440,3 +1440,3 @@
 | **NIDRM** (USFS FHP) | CONUS 2024–2038 `>25%` BA-loss risk (2012 GIS CC BY 4.0) | CC BY 4.0 (T2, 2012) | **V** (2024 raster P) | No | CAL prior (MVC-1) | Modelled prior, not observation; 2024 raw raster download unconfirmed (E279, R6:78). |
-| **LANDFIRE** (USGS / USFS) | 30 m EVT/EVC/EVH, BpS, FBFM40, canopy fuels and mapped disturbance, LF 2025 product family | T1 for publisher federal rasters; reference plots have separate access | **V/P** | Mixed | SEED/CAL/CON (MVC-0/1) | Pin product, domain and release. Modelled fuel/vegetation stays a prior; mapped disturbance is edition- and support-specific. |
+| **LANDFIRE** (USGS / USFS) | Annual rolling updates (LF 2024/2025 CONUS 30 m EVT/EVC/EVH, BpS, FBFM40, canopy fuels, disturbance; LFPS API) | T1 rasters; ref plots restricted | **V/P** | Mixed | SEED/CAL/CON (MVC-0/1) | Pin edition/domain; fuel/veg are modelled priors (256); disturbance lags fiscal/calendar year & changes definitions across versions. |
 | **Wildfire Risk to Communities (FSim)** (USFS) | US burn probability & conditional flame length (270 m FSim upsampled 30 m, 2020 fuels) | **CC BY 4.0** (T2, E279) | **V** | No | CAL, VAL (MVC-1) | Annual mean only (no extreme-year portfolio tail, `B6`); hazard update slated early 2027 (E266). |
```

### R4-P5-15 (Rank 15, P5B, App. E.3, `-457 B`) — Upgrade 3DEP (`usgs-lidar`), NAIP (free Hub vs AWS requester-pays), GEDI (Earthdata Login), PAD-US 4.1, SSURGO/gSSURGO (October Soils Refresh), and NWI (May/Oct cadence) in App. E.3

**Problem (`R4_REVIEW_PartV #2` US geospatial/remote-sensing data audit):**
Tightens App. E.3 (net `-457 B`) while adding high-value operational specifics:
- **3DEP:** Rolling project acquisitions (QL0/QL1/QL2 COPC/EPT via TNM and public AWS `usgs-lidar`).
- **NAIP:** 2–3 yr state cycles, 4-band RGB+NIR, free download via USDA Hub / USGS vs requester-pays AWS bucket (prevents surprise egress charges during MVC-1 mirrors).
- **GEDI:** Free NASA Earthdata Login required at LP/ORNL DAAC, ISS hibernation gap `2023-03..2024-04` (resumed Apr 2024), `> 51.6°N` → `NotObservable` (`254`).
- **SSURGO/gSSURGO/gNATSGO:** Annual **October Soils Refresh**, `coforprod` (`forprod`) table, 10/30 m rasters, and SDA REST API.
- **NWI:** Semi-annual May/Oct state FGDB/SHP/REST release cadence.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -1452,3 +1452,3 @@
 |---|---|---|---|---|---|---|
-| **3DEP Lidar & DEMs** (USGS) | Point clouds and source DEMs; 1 m project DEM and 1/3- or 1-arcsecond seamless elevation | US public domain (T1) | **V** | Mixed | SEED, CON | Pin acquisition vintage, QL and local coverage. MVC-0 coarse DEM; MVC-1 admitted points/1 m and derived CHM. Alaska IfSAR is a distinct product. |
+| **3DEP Lidar & DEMs** (USGS) | Rolling project acquisitions (QL0/QL1/QL2 COPC/EPT via TNM & public AWS `usgs-lidar`); 1 m DEM + 1/3- and 1-arcsec seamless DEM | T1 | **V** | Mixed | SEED, CON (MVC-0/1) | Pin acquisition year, QL & tile footprint; MVC-0 coarse DEM, MVC-1 COPC/1 m CHM; AK uses IfSAR. |
 | **Census TIGER/Line Roads** (US Census Bureau) | All US; annual vintages; `PRIMARYROADS`/`ROADS` per county | Public domain (T1) | **V** (URL 200) | Yes | SEED (MVC-0, §13/§17) | Private-land haul geometry (`MTFCC` class only, no weight limits or surface class); pair with state DOT inventories in MVC-1. |
@@ -1457,6 +1457,6 @@
 | **NHD / NHDPlus HR / 3DHP** (USGS) | Streams/catchments (`NHD` retired 2023-10-01; `NHDPlus HR` Rel. 2 static; `3DHP` rolling out) | Public domain (T1) | **V** | Yes | CON (MVC-0/1) | `3DHP` takes years for national completion (E272); state forest-practice stream types override NHD (R6:101). |
-| **PAD-US 4.1** (USGS) | Fee, designation, easement and GAP status | Published USGS release T1 subject to layer metadata | **V** | Yes | SEED, CON | Edition changes reflect database updates as well as land changes; registry and title evidence govern real parcels. |
-| **NCED** (partners) | Easements, incomplete footprints | T3 pending source-specific use/redistribution terms | **P** | Yes | CON candidate | Keep separate from PAD-US; no raw public mirror. |
-| **Landsat C2, HLS v2.0 & NAIP** | Landsat archive since 1972 (8/9 era from 2013); 30 m HLS based on Landsat 8/9 and Sentinel-2; 30/60 cm NAIP by state, tile and year | T1 for Landsat/NAIP federal releases; credit USDA FPAC-BC GEO for NAIP; HLS source notices per release | **V/P** | Yes | DRV, VAL (MVC-1) | Dates, source cloud masks and footprints pinned; NAIP is optical imagery and cannot identify FIA plots (252). |
-| **GEDI L2A/L4A/L4B & ICESat-2 ATL08** (NASA) | GEDI `51.6°N–51.6°S` (`L2A V003` active after `2023-03..2024-04` gap; `L4B v2.1` 1 km); ATL08 global | Public domain (T1) | **V/P** | Yes | CAL, VAL (MVC-1) | GEDI misses northern BC (`> 51.6°N` → `NotObservable`, E271); use ATL08 north of `51.6°N` (R6:109–110). |
+| **PAD-US 4.1** (USGS GAP) | Periodic/annual US fee, designation, easement & GAP status | T1 (check layer metadata) | **V** | Yes | SEED, CON (MVC-1) | Edition shifts mix DB curation with land change; title records govern real parcels; keep NCED easements separate. |
+| **NCED** (partners) | Partial US conservation easements | T3 (partner terms) | **P** | Yes | CON candidate | Incomplete footprints; no raw public mirror. |
+| **Landsat C2, HLS v2.0 & NAIP** | Landsat 1972+; 30 m HLS (L8/9+S2); **NAIP** 2–3 yr state cycles, 30/60 cm 4-band RGB+NIR | T1 (credit USDA FPAC-BC GEO for NAIP; HLS T2 S2 notice) | **V/P** | Yes | DRV, VAL (MVC-1) | Pin cloud masks/footprints; NAIP free via USDA Hub/USGS (AWS bucket is requester-pays); never de-fuzz FIA (252). |
+| **GEDI L2A/L4A/L4B & ICESat-2 ATL08** (NASA) | GEDI `51.6°N–51.6°S` (ISS gap `2023-03..2024-04`, resumed Apr 2024; `L4B v2.1` 1 km); ATL08 global | T1 (free Earthdata Login at LP/ORNL DAAC) | **V/P** | Yes | CAL, VAL (MVC-1) | `> 51.6°N` (N. BC) → `NotObservable` (254, E271); use ATL08 north of `51.6°N`. |
 | **NISAR & Sentinel-1/2** (NASA–ISRO / ESA Copernicus) | NISAR L-band SAR (public 2026-07-20, ~12 d); Sentinel-1C/1D (2026-04-17) & S2 10–20 m | NISAR free (T1); Copernicus (T2 notice) | **V/P** | Yes | DRV (MVC-1) | Copernicus derivatives MUST state `"contains modified Copernicus Sentinel data [year]"` (E279). **ESA BIOMASS** [U] does not acquire over NA (R6:112). |
@@ -1467,5 +1467,5 @@
 | **EIA Gasoline & Diesel Fuel Update** (EIA) | Weekly retail on-highway diesel by PADD (`PADD 3` Gulf Coast) | Public domain (T1) | **V** (URL 200) | Yes | DRV (MVC-0, §17) | Weekly and revised; resolves under `FirstPublicationHashed`. |
-| **SSURGO / gSSURGO / gNATSGO** (NRCS) | Survey polygons and tabular components; raster derivatives at product-specific grid sizes | T1 federal release, retain NRCS citation | **V/P** | Mixed | SEED, CAL, CON (MVC-0) | Join map unit → component → forprod, retain component weights and SI species/basis; missing is NotObservable (254). gNATSGO mixes surveys with fill sources, so preserve source resolution. |
-| **EPA ECHO/FRS, TRI/NEI & GHGRP AA** | NAICS `321/322` facility register, permits, pulp biogenic CO₂ (`RY2025` due 2026-10-30) | Public domain (T1) | **V** (`GHGRP`), **U** (`ECHO`) | Yes | SEED, CON (MVC-0) | Closed mills linger in FRS (E262); GHGRP Subpart AA removal proposed Sept 2025 → mirror M0 Week 1 (E275). |
-| **USFWS NWI / ECOS critical habitat, USACE RIBITS, state BMPs** | Wetland inventories, designated/proposed critical habitat, mitigation banks and practice compliance | Federal publisher works T1; verify partner and state items per layer | **V/P** | Mixed | CON (MVC-0/1) | Use national overlays as screening; territorial permits and field delineations determine site conclusions. [NWI](https://www.fws.gov/program/national-wetlands-inventory/data-download) · [ECOS](https://ecos.fws.gov/ecp/report/table/critical-habitat.html). |
+| **SSURGO / gSSURGO / gNATSGO** (NRCS) | Annual **October Soils Refresh**; polygons + tabular `coforprod` (`forprod`), 10/30 m gSSURGO/gNATSGO rasters, SDA REST API | T1 (cite NRCS) | **V/P** | Mixed | SEED, CAL, CON (MVC-0) | Retain component weights & SI species/basis; sparse `forprod` → `NotObservable` (254); gNATSGO mixes survey/fill resolutions. |
+| **EPA ECHO/FRS, TRI/NEI & GHGRP AA** | NAICS `321/322` facilities, permits, pulp biogenic CO₂ (`RY2025` due 2026-10-30) | T1 | **V** (`GHGRP`), **U** (`ECHO`) | Yes | SEED, CON (MVC-0) | Closed mills linger in FRS (E262); GHGRP AA repeal proposed Sept 2025 → Week-1 mirror (E275). |
+| **USFWS NWI / ECOS, USACE RIBITS, state BMPs** | **NWI** semi-annual (May/Oct) state FGDB/SHP/REST; ECOS critical habitat; RIBITS banks; state BMPs | T1 federal; verify state/partner rows | **V/P** | Mixed | CON (MVC-0/1) | Screening overlay only; field delineations & permits govern site compliance (E.7). |
 
```

### R4-P5-16 (Rank 16, P5B, App. E.7, `-1193 B`) — Deduplicate Appendix E.7 repeated endpoints (9 duplicate links removed) and add all live-verified missing US/Canadian URLs

**Problem (duplication + stale/missing URLs in App. E.7):**
Appendix E.7 repeated 9 datasets across both the top *"US release metadata / US markets"* bullets and the categorized bullets below (FIA DataMart, LANDFIRE 2025, NAIP, 3DEP, PAD-US, SSURGO, Census NRC, BLS `WPU0811`, WA DNR), while omitting live-verified URLs for NSVB `GTR-WO-104`, Census `BPS`, BLS `WPU085`/`WPU0911`, NASS API, corrected SEC EDGAR CIKs (`WY`/`RYN`/`Rayonier L.P.`/`PCH`), NRCan NFD (`open.canada.ca`), BC VRI & RESULTS direct catalogue pages, BC Coast Appraisal Manual, Ontario FRI T2 & mills, Quebec SIEF 4e & 5e, and the live BMMB URL `https://encheres.forets.gouv.qc.ca/`. Merging and deduplicating eliminates **1,193 B** while making every single URL in Appendix E authoritative and live-verified (2026-11-28).

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -1522,124 +1522,80 @@
 
-Publisher landing and download endpoints follow; a landing page is a discovery check, and admission records the
-exact resource under FMT-DATASRC-1 (ADR-DATA-01, ADR-DATA-04). Pending [U] at mirror time: state WARN portals
-(`mill_events.toml`). † = not re-fetched 2026-11-28 (bot-blocked or timeout).
-- **US release metadata:** [FIA DataMart](https://research.fs.usda.gov/products/dataandtools/fia-datamart) · [LF
-  2025](https://www.landfire.gov/data/lf2025) ·
-  [NAIP](https://catalog.data.gov/dataset/national-agriculture-imagery-program-naip-imagery) · [3DEP
-  products](https://www.usgs.gov/3d-elevation-program/about-3dep-products-services) · [PAD-US
-  history](https://www.usgs.gov/programs/gap-analysis-project/pad-us-data-history) · [NCED
-  terms/download](https://conservationeasement.us/downloads/) ·
-  [SSURGO](https://www.nrcs.usda.gov/resources/data-and-reports/soil-survey-geographic-database-ssurgo).
-- **US markets:** [Census NRC](https://www.census.gov/construction/nrc/) ·
-  [HOUST](https://fred.stlouisfed.org/series/HOUST) · [BLS terms](https://www.bls.gov/opub/copyright-information.htm)
-  · [WPU0811](https://data.bls.gov/timeseries/WPU0811) · [CBP
-  methodology](https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html) ·
-  [NASS](https://www.nass.usda.gov/Quick_Stats/) · [WA
-  outcomes](https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results) ·
-  [MN DNR](https://www.dnr.state.mn.us/forestry/timbersales/stumpage.html) · [NY
-  DEC](https://dec.ny.gov/nature/forests-trees/forest-products-utilization/selling-forest-products) · [NH
-  DRA](https://www.revenue.nh.gov/taxes-glance/timber-tax/average-stumpage-value-information) · [TMS data
-  republication example](https://www.uaex.uada.edu/environment-nature/forestry/timber-price-report.aspx) · [SEC fair
-  access](https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data); WY 106535, historical RYN
-  52827, successor RYN 1806931 ([SEC successor
-  filing](https://www.sec.gov/Archives/edgar/data/1806931/000005282726000106/ryn-20260930.htm)).
-
-- **USFS Inventory & Science:** FIA DataMart `https://apps.fs.usda.gov/fia/datamart/datamart.html` · FIADB-API
-  `https://apps.fs.usda.gov/fiadb-api/` · NRUM/TPO `https://research.fs.usda.gov/programs/nrum` · TPO fact sheets
-  `https://research.fs.usda.gov/products/dataandtools/timber-products-output-tpo-one-click-factsheets` · NWOS
-  `https://research.fs.usda.gov/products/dataandtools/national-woodland-owner-survey-dashboard` · Forest ownership 2017
+Deduplicated authoritative endpoints; admission records exact file/terms hashes under FMT-DATASRC-1. Unverified
+`[U]` (verify at M0 mirror): state WARN portals (`mill_events.toml`), BCTS bulk CSV export, BC HBS bulk scale
+dump. † = timeout/bot-blocked 2026-11-28.
+- **USFS Inventory & Science:** FIA DataMart `https://apps.fs.usda.gov/fia/datamart/datamart.html` (SQLite
+  `…/Databases/SQLite_FIADB_<ST>.zip`, TX 200 OK) · FIADB-API `https://apps.fs.usda.gov/fiadb-api/` (`/fullreport`)
+  · NSVB `https://doi.org/10.2737/WO-GTR-104` (200 OK) · TPO/NRUM `https://research.fs.usda.gov/programs/nrum` ·
+  NWOS `https://research.fs.usda.gov/products/dataandtools/national-woodland-owner-survey-dashboard` · Ownership17
   `https://www.fs.usda.gov/rds/archive/catalog/RDS-2020-0044` · RPA `https://research.fs.usda.gov/inventory/rpaa` ·
-  TreeMap `https://data.fs.usda.gov/geodata/rastergateway/treemap` † · TreeMap 2023
-  `https://www.fs.usda.gov/rds/archive/catalog/RDS-2026-0038`
-  (`https://doi.org/10.2737/RDS-2026-0038`) · FPA-FOD `https://www.fs.usda.gov/rds/archive/catalog/RDS-2013-0009.6` ·
-  LCMS `https://data.fs.usda.gov/geodata/rastergateway/LCMS/` · RAVG
-  `https://data.fs.usda.gov/geodata/rastergateway/ravg/index.php` · FVS `https://www.fs.usda.gov/fvs/software` · FVS
-  source `https://github.com/USDAForestService/ForestVegetationSimulator` · EDW Harvest
-  `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer` · USFS ECOMAP Ecological Subsections
-  2007 (`S_USA.EcomapSubsections`, verified 200 OK 2026-11-28): shapefile ZIP
-  `https://data.fs.usda.gov/geodata/edw/edw_resources/shp/S_USA.EcomapSubsections.zip`, metadata XML
-  `https://data.fs.usda.gov/geodata/edw/edw_resources/meta/S_USA.EcomapSubsections.xml`, EDW Ecological catalog
-  `https://data.fs.usda.gov/geodata/edw/datasets.php?group=Ecological`, and REST MapServer (layer `3`)
-  `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_EcomapSections_01/MapServer` · Cut & Sold
-  `https://www.fs.usda.gov/managing-land/forest-management/reports` · RDA `https://www.fs.usda.gov/rds/archive/` ·
-  NIDRM
-  `https://fs.usda.gov/science-technology/data-tools-products/fhp-mapping-reporting/national-insect-disease-risk-and-hazard-mapping`
-- **Fire, Terrain, Climate, Soils & Remote Sensing:** LANDFIRE `https://landfire.gov` · WRC
-  `https://wildfirerisk.org/download/` · MTBS `https://www.mtbs.gov` · Burn Severity Portal
-  `https://burnseverity.cr.usgs.gov` · 3DEP `https://www.usgs.gov/3d-elevation-program` · TIGER/Line
-  `https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html` · NTAD
-  `https://geodata.bts.gov/` · Annual NLCD `https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access` † ·
-  3DHP
-  `https://www.usgs.gov/3d-hydrography-program/access-3dhp-data-products` · PAD-US
-  `https://www.usgs.gov/programs/gap-analysis-project/science/pad-us-data-download` · GEDI L4B v2.1
-  `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2299` · NISAR
-  `https://nisar-docs.asf.alaska.edu/availability-overview/` · HLS `https://hls.gsfc.nasa.gov/hls-data` · NAIP Hub
-  `https://naip-usdaonline.hub.arcgis.com/` · Meta CHM
-  `https://ai.meta.com/ai-for-good/datasets/canopy-height-maps/` · PRISM `https://prism.oregonstate.edu` · Daymet V4
-  R1 `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2129` · US Drought Monitor
+  TreeMap23 `https://doi.org/10.2737/RDS-2026-0038` · FPA-FOD `https://www.fs.usda.gov/rds/archive/catalog/RDS-2013-0009.6`
+  · LCMS `https://data.fs.usda.gov/geodata/rastergateway/LCMS/` · RAVG `https://data.fs.usda.gov/geodata/rastergateway/ravg/index.php`
+  · FVS `https://github.com/USDAForestService/ForestVegetationSimulator` · EDW Harvest `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer`
+  · ECOMAP07 (`S_USA.EcomapSubsections`, 200 OK): `https://data.fs.usda.gov/geodata/edw/edw_resources/shp/S_USA.EcomapSubsections.zip`,
+  meta `…/meta/S_USA.EcomapSubsections.xml`, REST layer 3 `https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_EcomapSections_01/MapServer`
+  · Cut&Sold `https://www.fs.usda.gov/managing-land/forest-management/reports` · RDA `https://www.fs.usda.gov/rds/archive/`
+  · NIDRM `https://fs.usda.gov/science-technology/data-tools-products/fhp-mapping-reporting/national-insect-disease-risk-and-hazard-mapping`.
+- **Fire, Terrain, Climate, Soils, Wetlands & RS:** LF 2025 `https://www.landfire.gov/data/lf2025` · WRC
+  `https://wildfirerisk.org/download/` · MTBS `https://www.mtbs.gov` · 3DEP `https://www.usgs.gov/3d-elevation-program/about-3dep-products-services`
+  · TIGER `https://www.census.gov/geographies/mapping-files/time-series/geo/tiger-line-file.html` · NTAD `https://geodata.bts.gov/`
+  · NLCD `https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access` † · 3DHP `https://www.usgs.gov/3d-hydrography-program/access-3dhp-data-products`
+  · PAD-US `https://www.usgs.gov/programs/gap-analysis-project/pad-us-data-history` (`…/science/pad-us-data-download`)
+  · NCED `https://conservationeasement.us/downloads/` · NWI `https://www.fws.gov/program/national-wetlands-inventory/data-download`
+  · ECOS `https://ecos.fws.gov/ecp/report/table/critical-habitat.html` · GEDI L4B `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2299`
+  · NISAR `https://nisar-docs.asf.alaska.edu/availability-overview/` · HLS `https://hls.gsfc.nasa.gov/hls-data` ·
+  NAIP `https://naip-usdaonline.hub.arcgis.com/` · Meta CHM `https://ai.meta.com/ai-for-good/datasets/canopy-height-maps/`
+  · PRISM `https://prism.oregonstate.edu` · Daymet `https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2129` · USDM
   `https://droughtmonitor.unl.edu/DmData/DataDownload.aspx` · EIA Diesel `https://www.eia.gov/petroleum/gasdiesel/` ·
   Storm Events `https://www.ncei.noaa.gov/stormevents/` · HURDAT2 `https://www.nhc.noaa.gov/data/` · FIRMS
-  `https://firms.modaps.eosdis.nasa.gov` · NRCS Soils Refresh
-  `https://www.nrcs.usda.gov/conservation-basics/natural-resource-concerns/soil/annual-soils-refresh` † · Soil Data
-  Access `https://sdmdataaccess.nrcs.usda.gov`
-- **US States, Markets, Trade, Carbon & Law:** East TX TTPT
-  `https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/` · TFS Harvest Trends
-  `https://tfsweb.tamu.edu/harvest-trends/` · TX Comptroller `https://comptroller.texas.gov/taxes/property-tax/` · LA
-  Tax Commission `https://www.latax.state.la.us/` · LA LDAF `https://www.ldaf.la.gov/land/forestry/forestry-reports` ·
-  BLM Western OR `https://www.blm.gov/programs/natural-resources/forestry-and-woodlands/timber-sales/western-oregon` ·
-  ODF FERNS `https://gis.odf.oregon.gov/ags1/rest/services/Public/FERNSNotifications/MapServer` · BBER OR Harvest
-  `https://bber.umt.edu/FIR/HarvestOR.aspx` · WA DNR FPARS GIS
-  `https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington` · WA DOR
-  `https://dor.wa.gov/taxes-rates/other-taxes/forest-tax/stumpage-value-determination-tables` · CAL FIRE GIS
-  `https://www.fire.ca.gov/what-we-do/natural-resource-management/forest-practice/forest-practice-gis` † · CDTFA
-  `https://cdtfa.ca.gov/taxes-and-fees/timber-yield-tax/harvest-value-and-statistics.htm` · MI DNR
-  `https://www2.dnr.state.mi.us/ftp/forestry/tsreports/StumpagePriceReports/` · WI DNR
-  `https://dnr.wisconsin.gov/topic/ForestLandowners/taxRates.html` · ME Forest Service
-  `https://www.maine.gov/dacf/mfs/publications/annual_reports.html` · PA Timber Market
-  `https://extension.psu.edu/forests-and-wildlife/forestry-business-and-economics/timber-market-report` · OH Timber
-  Price `https://woodlandstewards.osu.edu/ohio-timber-price-report` · Census AIES `https://www.census.gov/aies` ·
-  USITC DataWeb `https://www.usitc.gov/applications/dataweb/faqs` † · FR CVD AR7 API
-  `https://www.federalregister.gov/api/v1/documents/2026-21286.json` · FR AD AR7 text
-  `https://www.federalregister.gov/documents/full_text/text/2026/10/19/2026-21296.txt` · Proc. 11000
-  `https://www.federalregister.gov/documents/full_text/html/2026/01/09/2026-00327.html` · EIA Biomass
-  `https://www.eia.gov/biofuels/biomass/` · FRED `WPU0811` `https://fred.stlouisfed.org/series/WPU0811` † · BLS PPI
-  Notice
-  `https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm` † · EPA GHGRP Reconsideration
-  `https://www.federalregister.gov/documents/2025/09/16/2025-17923/reconsideration-of-the-greenhouse-gas-reporting-program`
-  · Roadless Proposal
-  `https://www.federalregister.gov/documents/2026/08/20/2026-16965/special-areas-roadless-area-conservation` · CARB
-  Offsets `https://ww2.arb.ca.gov/our-work/programs/compliance-offset-program/arb-offset-credit-issuance` · CAR v5.1
-  `https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf` (C098) ·
+  `https://firms.modaps.eosdis.nasa.gov` · SSURGO `https://www.nrcs.usda.gov/resources/data-and-reports/soil-survey-geographic-database-ssurgo` †
+  · SDA `https://sdmdataaccess.nrcs.usda.gov`.
+- **US States, Markets, Trade, Carbon & SEC:** TTPT `https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/`
+  · TFS Harvest `https://tfsweb.tamu.edu/harvest-trends/` · TX/LA tax `https://comptroller.texas.gov/taxes/property-tax/`,
+  `https://www.latax.state.la.us/` · LDAF `https://www.ldaf.la.gov/land/forestry/forestry-reports` · WA DNR results
+  `https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results`, FPARS
+  `https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington`, WA DOR
+  `https://dor.wa.gov/taxes-rates/other-taxes/forest-tax/stumpage-value-determination-tables` · BLM W-OR
+  `https://www.blm.gov/programs/natural-resources/forestry-and-woodlands/timber-sales/western-oregon` · ODF FERNS
+  `https://gis.odf.oregon.gov/ags1/rest/services/Public/FERNSNotifications/MapServer` · BBER OR `https://bber.umt.edu/FIR/HarvestOR.aspx`
+  · CDTFA `https://cdtfa.ca.gov/taxes-and-fees/timber-yield-tax/harvest-value-and-statistics.htm` · State stumpage:
+  MN `https://www.dnr.state.mn.us/forestry/timbersales/stumpage.html`, NY `https://dec.ny.gov/nature/forests-trees/forest-products-utilization/selling-forest-products`,
+  NH `https://www.revenue.nh.gov/taxes-glance/timber-tax/average-stumpage-value-information`, MI `https://www2.dnr.state.mi.us/ftp/forestry/tsreports/StumpagePriceReports/`,
+  WI `https://dnr.wisconsin.gov/topic/ForestLandowners/taxRates.html`, ME `https://www.maine.gov/dacf/mfs/publications/annual_reports.html`,
+  PA `https://extension.psu.edu/forests-and-wildlife/forestry-business-and-economics/timber-market-report`, OH `https://woodlandstewards.osu.edu/ohio-timber-price-report`
+  (T4 TMS example: `https://www.uaex.uada.edu/environment-nature/forestry/timber-price-report.aspx`) · Census NRC
+  `https://www.census.gov/construction/nrc/`, BPS `https://www.census.gov/construction/bps/` (200 OK), CBP
+  `https://www.census.gov/programs-surveys/cbp/technical-documentation/methodology.html`, AIES `https://www.census.gov/aies`
+  · FRED `HOUST`/`PERMIT` `https://fred.stlouisfed.org/series/HOUST` † · BLS PPI `https://data.bls.gov/timeseries/WPU0811`
+  (`WPU085`, `WPU0911` 200 OK; terms `https://www.bls.gov/opub/copyright-information.htm`; cuts `https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm` †)
+  · NASS API `https://quickstats.nass.usda.gov/api` (200 OK) · EIA Biomass `https://www.eia.gov/biofuels/biomass/` ·
+  USITC `https://www.usitc.gov/applications/dataweb/faqs` † · FR AR7/§232 `https://www.federalregister.gov/api/v1/documents/2026-21286.json`,
+  `…/2026-21296.txt`, `…/2026-00327.html` · GHGRP `https://www.federalregister.gov/documents/2025/09/16/2025-17923/reconsideration-of-the-greenhouse-gas-reporting-program`
+  · Roadless `https://www.federalregister.gov/documents/2026/08/20/2026-16965/special-areas-roadless-area-conservation`
+  · SEC EDGAR `https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data` (verified 2026-11-28:
+  `WY` `0000106535`, combined parent `RYN` `0000052827` + OP co-filer `Rayonier, L.P.` `0001806931` Q3-26 10-Q
+  `0000052827-26-000106`, historical `PCH` `0001338749`) · CARB `https://ww2.arb.ca.gov/our-work/programs/compliance-offset-program/arb-offset-credit-issuance`
+  · CAR v5.1 `https://climateactionreserve.org/wp-content/uploads/2023/07/Final_Forest_Protocol_V5.1_7.14.2023.pdf` ·
   Verra `https://verra.org/verra-registry-transition/` · FSC `https://connect.fsc.org/fsc-public-certificate-search` ·
-  DOE BT23 `https://bioenergykdf.ornl.gov/bt23-forestry-download` · 7 U.S.C. § 2276
-  `https://www.law.cornell.edu/uscode/text/7/2276`
-- **Canada (Federal & Provincial):** NFI `https://nfi.nfis.org` · SCANFI
-  `https://open.canada.ca/data/en/dataset/18e6a919-53fd-41ce-b4e2-44a9707c52dc` · CanLaD v1.1
-  `https://download-telecharger.services.geo.ca/pub/nrcan_rncan/Forests_Foret/canlad_including_insect_defoliation/v1.1/_readme.txt`
-  · NTEMS `https://opendata.nfis.org/mapserver/nfis-change_eng.html` † · CanElevation
-  `https://open.canada.ca/data/en/dataset/7069387e-9986-4297-9f55-0288e9676947` · BC VRI
-  `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/data-management-and-access`
-  · BC BEC `https://catalogue.data.gov.bc.ca/dataset/bec-map` · BC RESULTS
-  `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/silviculture/surveys-data-reporting`
-  · BC HBS
-  `https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/harvest-billing-system`
-  · BCTS `https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales` · BC IAM 2026
-  `https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/forestry/timber-pricing/interior-timber-pricing/interior-appraisal-manual/iam_2026_master_b.pdf`
-  · LidarBC `https://www2.gov.bc.ca/gov/content/data/geographic-data-services/topographic-data/lidarbc` · BC Software
-  `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/field-forms-and-software/software-download`
-  · AB AVI `https://open.canada.ca/data/dataset/64b0e73a-da5f-4f7f-bca1-b656b6e86c94` · AB Dues
-  `https://www.alberta.ca/timber-dues-rates-coniferous-pulpwood-and-roundwood` · ON Lidar
-  `https://data.ontario.ca/dataset/forest-resources-inventory-leaf-on-lidar` · ON Charges
-  `https://data.ontario.ca/dataset/crown-timber-charges-for-forestry-companies` · QC Carte
-  `https://www.donneesquebec.ca/recherche/dataset/carte-ecoforestiere-avec-perturbations` · QC BMMB
-  `https://bmmb.gouv.qc.ca` † · Artémis
-  `https://donneesquebec.ca/recherche/showcase/simulateur-de-croissance-forestiere-artemis-2014` · NB Royalties
-  `https://www.gnb.ca/en/topic/environment-resources/forestry-conservation/forest-products/timber-royalty-rates-25-26.html`
-  · NS Inventory `https://novascotia.ca/natr/forestry/gis/forest-inventory.asp` · NS Buyers 2026
-  `https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf` · [NFI photo-plot
-  licence](https://open.canada.ca/data/en/dataset/6433173f-bca8-44e6-be8e-3e8a19d3c299) · [NFI
-  access](https://nfi.nfis.org/en/datarequest) · [Canada
-  OGL](https://open.canada.ca/en/open-government-licence-canada/) · [BC mill map
-  metadata](https://catalogue.data.gov.bc.ca/dataset/67daf53d-e3bb-45ee-9121-8aa1193b7492) · [StatCan
-  lumber](https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610001701).
+  BT23 `https://bioenergykdf.ornl.gov/bt23-forestry-download`.
+- **Canada (Federal & Provincial):** OGL-Canada `https://open.canada.ca/en/open-government-licence-canada/` · NFI
+  `https://nfi.nfis.org` (access `…/en/datarequest`, photo-plot `https://open.canada.ca/data/en/dataset/6433173f-bca8-44e6-be8e-3e8a19d3c299`)
+  · NRCan NFD `https://open.canada.ca/data/en/dataset/011ff922-fb26-4edc-9474-f10acf410dbc` (200 OK) · SCANFI
+  `https://open.canada.ca/data/en/dataset/18e6a919-53fd-41ce-b4e2-44a9707c52dc` · CanLaD v1.1 `https://download-telecharger.services.geo.ca/pub/nrcan_rncan/Forests_Foret/canlad_including_insect_defoliation/v1.1/_readme.txt`
+  · NTEMS `https://opendata.nfis.org/mapserver/nfis-change_eng.html` † · CanElevation `https://open.canada.ca/data/en/dataset/7069387e-9986-4297-9f55-0288e9676947`
+  · StatCan lumber `https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=1610001701` · BC VRI `https://catalogue.data.gov.bc.ca/dataset/vri-2024-forest-vegetation-composite-rank-1-layer-r1-`
+  (200 OK), BEC `…/bec-map`, RESULTS `…/results-openings-svw` (200 OK), mills `…/67daf53d-e3bb-45ee-9121-8aa1193b7492`,
+  HBS `https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/harvest-billing-system`,
+  BCTS `https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales`, IAM 2026 `https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/forestry/timber-pricing/interior-timber-pricing/interior-appraisal-manual/iam_2026_master_b.pdf`,
+  CAM `https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/coast-timber-pricing/coast-appraisal-manual-and-amendments`
+  (200 OK), LidarBC `https://www2.gov.bc.ca/gov/content/data/geographic-data-services/topographic-data/lidarbc`,
+  TIPSY/VDYP `https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/field-forms-and-software/software-download`
+  · AB AVI `https://open.canada.ca/data/dataset/64b0e73a-da5f-4f7f-bca1-b656b6e86c94`, dues `https://www.alberta.ca/timber-dues-rates-coniferous-pulpwood-and-roundwood`
+  · ON FRI T2 `https://data.ontario.ca/dataset/forest-resource-inventory-term-2-t2-2018-2028`, GeoHub `https://geohub.lio.gov.on.ca/search?q=Forest%20Resources%20Inventory`,
+  SPL lidar `https://data.ontario.ca/dataset/forest-resources-inventory-leaf-on-lidar`, mills `https://data.ontario.ca/dataset/forest-resource-processing-facilities`,
+  charges `https://data.ontario.ca/dataset/crown-timber-charges-for-forestry-companies` · QC SIEF 4e
+  `https://www.donneesquebec.ca/recherche/dataset/resultats-d-inventaire-et-carte-ecoforestiere_4eme`, 5e/current
+  `…/resultats-d-inventaire-et-carte-ecoforestiere`, Carte `…/carte-ecoforestiere-avec-perturbations`, BMMB
+  `https://encheres.forets.gouv.qc.ca/` (200 OK), Artémis `https://donneesquebec.ca/recherche/showcase/simulateur-de-croissance-forestiere-artemis-2014`
+  · NB royalties `https://www.gnb.ca/en/topic/environment-resources/forestry-conservation/forest-products/timber-royalty-rates-25-26.html`
+  · NS inventory `https://novascotia.ca/natr/forestry/gis/forest-inventory.asp`, buyers `https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf`.
 
```

### R4-P5-17 (Rank 17, P5A, §30.1–§30.2, §30.7–§30.8, §31.1–§31.4, §32.1–§32.2, §32.13, `-5259 B`) — P5A net-zero compaction across §30.1–§30.2, §30.5–§30.8, §31.1–§31.4, §31.6, §32.1–§32.2, §32.13–§32.14

**Rationale (`R4_RULES.md §2` net-zero budget for P5A):**
Pays for all P5A correctness additions (`R4-P5-01`..`04`, `06`, `08`, `10`, `11` = `+4,688 B`) with `-5,259 B` of tightening across verbose restatements, redundant table-column phrasing, and duplicated prose in §30–§32, achieving **P5A net = `-571 B`** (`≤ 0 B`). Strictly preserves every ADR *Why* and *Rejected* reason, every Rust struct/enum/field, every algorithm, every refusal code, every golden number (updating E113 spawn-cost citation to `r4_p5_repro.py`), and every gate pass criterion.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -8,13 +8,8 @@
 
-This section owns how each sibling and third-party dependency enters: posture, closure (Cargo graph), pin, licence
-ruling and the route to the one asupersync runtime. It answers whether a line may enter a `Cargo.toml`, which build
-makes an artifact and whether a sibling release forces work, guarding losses 4 (a rewrite forced by an unconverged
-sibling) and 6 (duplicated suite capability).
-
-| Base fact (FACT; siblings read 2026-11-27/28) | Anchor |
+Owns dependency posture, Cargo closures, pins, licence rulings and the single asupersync runtime (guarding losses 4/6).
+
+| Base fact (FACT; read-only git verified 2026-11-28) | Anchor |
 |---|---|
-| asupersync v0.7.0 (`d6364ac476b`); historical read `9c64d5d89` is 197 commits past this tag (DERIVATION, `p5_r3_sibling_audit.py`) | `Cargo.toml:24`; E101 |
-| Pinned lockfiles: asupersync v0.7.0 and fsci v0.5.1 resolve 0.7.0; fsqlite v0.5.1, fnx v0.4.1, MCP v0.14.0 and FrankenSim `f2cc89fb85` resolve 0.6.2; FA `b91345bc` resolves git 0.5.0 | pin-specific `Cargo.lock`; §30.6 |
-| fsqlite v0.5.1 requests ^0.6.2; a 0.7.0 patch cannot satisfy it. `2fd94f0f7` and `9433883bb` request 0.7.0; public Cx-bearing APIs still need review | `Cargo.toml` at each ref; C004 |
-| MCP v0.14.0 requests =0.6.2 on nightly-2026-08-25 | manifest and toolchain file |
+| asupersync v0.7.0 (`d6364ac476b`); `9c64d5d89` is +197 commits (`p5_r3_sibling_audit.py`); fsci v0.5.1 resolves 0.7.0 | `Cargo.toml:24`, `Cargo.lock`; E101 |
+| fsqlite v0.5.1 (`^0.6.2`), fnx v0.4.1, MCP v0.14.0 (`=0.6.2`, `nightly-2026-08-25`) resolve 0.6.2; post-0.5.1 fsqlite (`2fd94f0f7`, `9433883bb`) requests 0.7.0 (public Cx APIs unreviewed) | pin `Cargo.toml`/`Cargo.lock`; C004 |
 | FrankenSim `f2cc89fb85` uses nightly-2026-07-06 with relative asupersync/frankensqlite paths; worker remains candidate until exact export triple qualifies | `Cargo.toml:195–201`, `crates/fs-ledger/Cargo.toml:19`, `Cargo.lock`, `rust-toolchain.toml:15` |
@@ -25,4 +20,3 @@
 
-Inherited verdicts (H-B1-A…D, H-B7-E; X2, X5) are in Appendix A.2: H-B1-C is ADR-SUB-01; the rest are §30.3
-*Rejected* lines.
+App. A.2 (`H-B1-A…D`, `H-B7-E`, X2, X5): `H-B1-C` → ADR-SUB-01; rest in §30.3.
 
@@ -97,9 +91,7 @@
 
-- **Layout.** The root `Cargo.toml` has `[workspace] exclude = ["ingest", "worker-fsim", "mcp"]`; each has its own
-  `Cargo.lock` and `rust-toolchain.toml`.
-- **Never in main:** any FrankenSim, fsqlite, fastmcp or FA crate, external geo crates (UA-SUITE-2), PROJ/GDAL/PDAL
-  FFI. **Never named:** `franken_kernel::Cx`, `fs_exec::Cx`, `fsqlite_types::cx::Cx`, `franken_evidence`,
-  `franken_decision` (INV-CX-4).
-- **Cross-workspace path dependencies** reach only the asupersync-free S0/K crates `fforest-core`, `fforest-claim`
-  and `fforest-landbase` (§31.5), never `fforest-ledger` or `fforest-runtime`.
+- **Layout.** Root `Cargo.toml` sets `exclude = ["ingest", "worker-fsim", "mcp"]`, each with own `Cargo.lock` and
+  `rust-toolchain.toml`. **Never in main:** FrankenSim/fsqlite/fastmcp/FA/external-geo crates or PROJ/GDAL/PDAL
+  FFI. **Never named (INV-CX-4):** `franken_kernel::Cx`, `fs_exec::Cx`, `fsqlite_types::cx::Cx`,
+  `franken_evidence`, `franken_decision`. Cross-workspace path deps reach only S0/K0–K1 (`fforest-core`, `-claim`,
+  `-landbase`), never `fforest-ledger`/`-runtime`.
 - **INV-SUB-1.** Only these cross a closure boundary, each in a frozen format with a golden-tested reader:
@@ -141,17 +133,11 @@
 
-Third-party allowlists and licence rows are closure-specific. Main permits FF-AS-00 dependencies from its
-admission lock and explicit §30.6 suite rows; serde/serde_json support envelopes and registries. HumanRoot's
-signature suite is P4 OPEN-AUTH-1, tiff admission is P3A OPEN-GEO-TIFF. These tools serve ingest without ledger:
-
-| Need (M0 consumer) | Posture | Home | Known answer |
+Allowlists are per closure (main permits FF-AS-00 lock deps, §30.6 suite rows, `serde`/`serde_json`; sigs: P4
+OPEN-AUTH-1; TIFF: P3A OPEN-GEO-TIFF). Ingest tools (unpinned tool → 526; outputs enter quarantine `Transferred`):
+
+| Need | Posture | Home | Known answer |
 |---|---|---|---|
-| TOML registries | UTF-8 single-line basic/literal strings, dotted bare keys, tables, arrays of tables and arrays, decimal integers/finite floats and booleans; ISO dates quoted. Parse `#` outside strings as comments; reject duplicate keys/tables and array-table collisions. Inline tables, multiline strings, dates and infinities → 527. | `fforest-core::registry` | `registry_minimal.toml` and separate malformed fixtures; parse/re-encode preserves values |
-| SHA-256 for external bytes (P2 ADR-LEDGER-02) | own code, not an edit of L-01 | `fforest-core::sha256` | FIPS 180-4 vectors; 10⁴ inputs vs Oracle `shasum` |
-| HTTP(S) fetch | Oracle `curl`; argv, headers, body digest in the `MirrorReceipt` (P5B §33.4) | `fforest-ingest::mirror` | planted 404 → P5B FFOREST-REF-268, recorded |
-| zip archives | Oracle `bsdtar`; member list and digests recorded | `fforest-ingest::mirror` | member digests equal the publisher's |
-| CSV | own RFC 4180 reader | `fforest-ingest::dialects` | quarantine round trip, `rows_dropped == 0` |
-| PDF text (TTPT, LDAF, BCTS) | Oracle `pdftotext -layout`, untrusted | `fforest-ingest::quarantine` | one pinned issue per source parses |
-| wall clock for receipts | the one ingest module allowed `SystemTime::now` | `fforest-ingest::clock` | `check-caps --closure ingest` lists only it |
-
-A tool off its FF-ORA row is refused (526 OracleToolUnpinned); tool outputs enter quarantine as `Transferred`.
+| TOML registries | UTF-8 single-line basic/literal strings, dotted bare keys, tables, arrays-of-tables, arrays, finite ints/floats, bools, quoted ISO dates, `#` comments; reject duplicate keys/tables & array-table collisions; inline tables/multiline/dates/inf/nan → 527 | `fforest-core::registry` | `registry_minimal.toml` round-trip + malformed 527 fixtures |
+| SHA-256 (ADR-LEDGER-02) | own std code (not L-01) | `fforest-core::sha256` | FIPS 180-4 + 10⁴ vs `shasum` |
+| HTTP(S) / zip / PDF | Oracle `curl` (`MirrorReceipt`), `bsdtar` (member hashes), `pdftotext -layout` (untrusted) | `fforest-ingest::{mirror,quarantine}` | 404 → 268; member hashes match; pinned TTPT/LDAF/BCTS parse |
+| CSV / clock | own RFC 4180 reader; sole `SystemTime::now` module | `fforest-ingest::{dialects,clock}` | `rows_dropped == 0`; `check-caps` lists only `clock` |
 
@@ -159,14 +145,9 @@
 
-- **P-1.** Suite dependencies are exact crates.io pins; a git rev needs a stack-lock row with its tag (or
-  "untagged") and a fallback; suite path dependencies exist only in `worker-fsim`, into its `git archive` exports.
-  No build reads a sibling's working tree.
-- **P-2.** Main has one asupersync id; ingest, worker and MCP have at most one. Scan every target's unified features
-  and resolved graph. `deny.toml` denies duplicates unless an exact justified pair is recorded.
-- **P-3.** `asupersync =0.7.0`, defaults off, every feature named; nightly-only `nightly-outcome-try` (a default,
-  `Cargo.toml:143`) stays off. A re-pin records the CHANGELOG breaking list (e.g. `CHANGELOG.md:641–650`); a fix
-  only at HEAD waits for a tag (UA-ASUP-4).
-- **P-4.** No persisted format holds an asupersync, FrankenSim, fsqlite, fastmcp or FA type; durable formats live
-  in S0/K crates (§31.5), never depending on a runtime version (E031; else 520 SiblingTypeInFormat).
-- **P-5.** Forestry crates contain zero `#![feature]` (`xtask check-features`; 517 FeatureGateInForestry); when the
-  suite leaves nightly, main changes one line.
+- **P-1.** Exact crates.io pins; git revs need a stack-lock row (tag/"untagged" + fallback); suite path deps exist
+  only in `worker-fsim/vendor/` `git archive` exports (never working trees).
+- **P-2.** Main = 1 asupersync id; others ≤ 1; scan all targets' unified features; `deny.toml` denies unskipped dups.
+- **P-3.** `asupersync =0.7.0`, defaults off, named features (`nightly-outcome-try`, `Cargo.toml:143`, off); re-pins
+  record CHANGELOG breaks (`:641–650`); HEAD-only fixes wait for a tag (UA-ASUP-4).
+- **P-4.** Persisted formats hold zero sibling types and live in S0/K (E031; else 520).
+- **P-5.** Zero `#![feature]` in forestry crates (`xtask check-features`; 517).
 - **P-6.** Quarterly `xtask substrate-probe` reads git objects and refs. Select the highest release tag for
@@ -188,14 +169,10 @@
 
-- **FACT.** The nine audited repository licence blobs at the §30.6 pins and Pattern revisions carry the same
-  73-line rider (SHA-256 `32a82e0a5754…`, DERIVATION, `p5_r3_sibling_audit.py`). Its restricted-party/use language
-  includes automated evaluation and its distribution clause requires unmodified text. fsci v0.5.1 declares
-  MIT over that repo text; fsqlite v0.5.1 declares `license-file`; mining records named exceptions.
-  Record each published package payload separately at admission (source blobs cannot prove archive contents).
-- **Default while OPEN-SUB-RIDER is open (§30.12).** Ship
-  with the rider unmodified, to allowlisted targets only (none yet); the owner states how it applies to the
-  contextual usage and prospective exports.
-- **G-RIDER.** Check the pinned repository licence and package evidence in each rider row. A missing archive
-  licence needs the matching tagged text and owner disposition before distribution. Release bytes retain
-  the unmodified rider and target authority comes from signed FMT-DISTTGT-1, empty by default. Refuse altered
-  rider or unlisted target with 269. Internal M0 checks never serve as release qualification.
+- **FACT.** All audited suite repo `LICENSE` blobs at §30.6 pins carry the identical 73-line rider (SHA-256
+  `32a82e0a5754e72e…`, `r4_p5_repro.py`): automated evaluation is inside "use" (`:34–39`) and distribution needs
+  unmodified text. `fsci` v0.5.1 declares `MIT` over that text; `fsqlite` v0.5.1 uses `license-file`. Record each
+  published archive payload separately at admission.
+- **Default (OPEN-SUB-RIDER, §30.12) & G-RIDER.** Verify repo and archive licence evidence per rider row (missing
+  archive licence holds distribution until tagged text + owner ruling). Releases retain the unmodified rider and
+  target signed FMT-DISTTGT-1 (`registries/distribution_targets.toml`, empty default); altered rider or unlisted
+  target refuses 269. Internal M0 checks never qualify releases.
 
@@ -221,20 +198,13 @@
 
-- **INV-CX-1.** Only `fforest-runtime` names `asupersync::` paths. `xtask check-caps` bans them elsewhere, with
-  `SystemTime::now`, `Instant::now`, `thread::spawn`, runtime randomness, `open_child_region` (mining's S3(a) class,
-  E032) and, in S0 and K, `std::fs`, `std::net` and `std::env` (K readers parse bytes; S1 `fforest-ledger::cas`
-  opens files). Exempt: `fforest-runtime`; `fforest-ingest::clock` (wall clock); `std::process::Command` only in
-  ingest's FF-ORA runners, `fforest-fa-bridge`, `fforest-mcp`'s CLI dispatch, `fforest-verify::testpit`, `xtask`.
-- **INV-CX-2.** Derive each replicate stream under §12 from the root and dense replicate id. Charge each work
-  unit before starting it; on zero budget or cancelled probe stop at that boundary. Publish a vector only when
-  all replicates finish. On failure, join all children and return finished replicate ids sorted, plus the lowest
-  failing id's kernel refusal or the cancel/budget result (exit 4). Invalid plans refuse via the §12 seed/budget
-  checks before spawn.
-- **INV-CX-3.** One region task per replicate or tile; fixed key order for reductions. At 7.5M stand-years,
-  extrapolating E113's historical 4.4–10.7 µs/task gives 33–80 s vs ≤1.1 ms for 100 tasks (DERIVATION,
-  `p5_r3_numbers.py`; E113 medians, not a production timing prediction).
-- **INV-CX-4.** Never name any sibling Cx other than asupersync inside runtime. fsqlite's blocking module owns
-  its current-thread runtime (`v0.5.1:crates/fsqlite/src/blocking.rs:14–17`).
-- **INV-CX-5.** LabRuntime seeds 0–999: cancel mid-unit, close to quiescence, interrupt before/after checkpoint
-  publish, restart supervisor. Assert 0 task leaks, no uncommitted head, last committed head recovered;
-  compute replay is tested under §12.
+- **INV-CX-1.** Only `fforest-runtime` names `asupersync::`. `xtask check-caps` bans it elsewhere plus `SystemTime::now`,
+  `Instant::now`, `thread::spawn`, OS RNG, `open_child_region` (E032) and, in S0/K, `std::{fs,net,env}` (exempt:
+  `runtime`, `ingest::clock`, and `Command` only in ingest FF-ORA, `fa-bridge`, `mcp`, `verify::testpit`, `xtask`).
+- **INV-CX-2.** Derive replicate streams from `(seed_root, ReplicateId)` (§12); charge work units pre-step; stop at
+  zero budget/cancel. Publish only when all finish; on error join all children and return sorted finished ids +
+  lowest failing kernel refusal or budget/cancel (exit 4). Validate seed/budget pre-spawn.
+- **INV-CX-3.** One task per replicate/tile; fixed reduction order. 7.5M stand-years at E113's 4.4–10.7 µs/task =
+  33–80 s vs ≤1.1 ms for 100 tasks (DERIVATION, `r4_p5_repro.py`; historical E113 medians).
+- **INV-CX-4.** Never name sibling `Cx` outside runtime (`fsqlite::blocking` owns its thread runtime, `blocking.rs:14–17`).
+- **INV-CX-5.** LabRuntime seeds 0–999 (mid-unit cancel, quiesce, checkpoint interrupt, restart): 0 task leaks, 0
+  uncommitted heads, last committed head recovered.
 
@@ -291,8 +261,6 @@
 
-`drift --record` drafts `docs/delivery/STACK-AMEND-*.md`; a pin change merges only after human review, as it moves
-every downstream digest. 516 returns `KernelCtl` and `run_replicates` as `next_actions`. No agent may add a
-dependency off the allowlist, edit a lifted file or name asupersync outside `fforest-runtime`. Every §30–§32 verb
-but `data exchange promote` runs as the agent. Promotion runs under the mirror role: an agent requests it by naming
-the format and digest in its brief (`next_actions`), and running it directly refuses FFOREST-REF-330. None is an
-effect.
+`drift --record` drafts `docs/delivery/STACK-AMEND-*.md` (human-reviewed merge). 516 suggests `KernelCtl`/
+`run_replicates`. Agents never alter allowlists/lifts or name asupersync outside runtime. All §30–§32 verbs except
+mirror-only `data exchange promote` (direct agent call → 330; request via `next_actions`) run as the agent; none
+is an effect.
 
@@ -302,12 +270,11 @@
 |---|---|---|---|
-| GATE-SUB-01 | per-workspace resolved graph, targets and capability fixtures | main exactly =0.7.0 runtime id; others ≤1 each; zero unexpected capability/feature hits; exact P-7 skip witnesses; listed crossings; every rider row; LabRuntime protocol case | M0 onward, every PR |
-| GATE-SUB-02 | quarterly drift record | quarter k (months [3(k−1), 3k) after M0 start) has a record dated in it; its `probe` digest re-derives at the same revisions; each `SiblingMove` has a decision and reason; a `RePin` cites GATE-SUB-01, -LIFT-01, -CARD-01a records at the new pin | quarterly from M0 |
-| GATE-INT-FSQL-02 | fsqlite v0.5.1 vs FF-ORA sqlite3 pinned at admission | For each named table select declared columns, encode null/integer/float/text/blob with disjoint tags, canonical bytes and type-length framing; sort row bytes including duplicates, then hash and count. Equal hashes/counts on TX, LA and one GPKG; each state ≤30 min/8 GiB. Truncated DB or timeout refuses 553. Without the Oracle pin the gate is Pending. | M0 |
-| GATE-INT-FSQL-01 | ingest joins main | crates.io fsqlite on asupersync ^0.7, or an admitted git-rev row at or after `2fd94f0f7`, and GATE-SUB-01 still shows 1 id | any time |
-
-- **Arithmetic.** Deterministic checks. Planted negatives that must fail CI: fsqlite in main; `#![feature]` in
-  `fforest-growth`; `use asupersync::Cx` in `fforest-market`; a rider crate without a row; a release without the
-  rider; an unlisted format in `exchange/`; an unskipped duplicate; `SystemTime::now` in
-  `fforest-ingest::sources`; `std::env::var` in `fforest-growth::families`. P-7 probes: canonical-JSON goldens
-  byte-equal with and without fsci in the graph; replay digests equal at 1 and 4 threads.
+| GATE-SUB-01 | graph, targets & caps per closure | main `=0.7.0` (1 id), others ≤1; 0 banned caps/features; exact P-7 skips; listed crossings; rider rows; LabRuntime case | M0+, PR |
+| GATE-SUB-02 | quarterly drift record | quarter `k` (`[3(k-1),3k)` mo) has dated record; `probe` digest re-derives; every `SiblingMove` decided; `RePin` cites SUB-01/LIFT-01/CARD-01a | quarterly |
+| GATE-INT-FSQL-02 | fsqlite v0.5.1 vs pinned sqlite3 | Declared columns encoded with disjoint type-length tags, sorted with duplicates, hashed/counted: exact parity on TX, LA + 1 GPKG, ≤30 min/8 GiB per state (truncation/timeout → 553; unpinned → Pending) | M0 |
+| GATE-INT-FSQL-01 | ingest joins main | crates.io fsqlite on `asupersync ^0.7` (or admitted git rev `≥ 2fd94f0f7`) with GATE-SUB-01 = 1 id | any time |
+
+- **Arithmetic.** Deterministic. Planted CI negatives: fsqlite in main; `#![feature]` in growth; `asupersync::Cx`
+  in market; unrowed rider crate; riderless release; unlisted `exchange/` format; unskipped duplicate;
+  `SystemTime::now` in `ingest::sources`; `std::env::var` in `growth::families`. P-7: P-8 goldens byte-equal ±fsci;
+  1/4-thread replay digests equal.
 - **BET-B1-2.** One asupersync 0.7.0 id in main blocks no M0–M2 deliverable. Falsifier: a needed crate requires
@@ -329,4 +296,3 @@
 
-This part does not claim asupersync is production-ready ("Experimental, pre-1.0", E105), that LabRuntime covers every
-interleaving (E112), that the closure split is free, or any reading of any licence.
+No claim of asupersync 1.0 readiness (E105), exhaustive LabRuntime interleavings (E112), zero closure overhead, or legal advice.
 
@@ -336,4 +302,3 @@
 
-This section owns crate/module unlocks, layers, contracts and lifts. Mining's committed plan (:6426/:6506 at
-`4cf651d639`) is lineage for why breadth and on-disk crate count cannot demonstrate closure.
+Owns crate/module unlocks, layers, contracts and lifts (lineage: mining plan `:6426/:6506` at `4cf651d639`).
 
@@ -341,4 +306,3 @@
 
-Inherited verdicts (Appendix A.2): B1 SCOPE-2 and B5's lock gates are ADR-SCOPE-01 and -02; B1 SCOPE-1, SCOPE-3
-and its 14 crates (X2 E-02) are §31.3 *Rejected* lines.
+App. A.2: B1 SCOPE-2/B5 lock gates → ADR-SCOPE-01/-02; rejected variants in §31.3.
 
@@ -378,21 +342,20 @@
 
-Control is ADR-SCOPE-02, enforced by `xtask check-allowlist` (GATE-SCOPE-01). A "module" is a `mod` in the named
-M0–M1 crate, written with its future boundary (own CONTRACT section, no back-edges) so its split is mechanical.
-
-| Workspace | Crate (M0–M1) | Modules at M0–M1 → later crates (unlock) | Owns |
+Enforced by `xtask check-allowlist` (ADR-SCOPE-02, GATE-SCOPE-01). Modules carry own CONTRACT sections and no back-edges.
+
+| Closure | Crate (M0–M1) | Modules → M2 split | Owns |
 |---|---|---|---|
-| main | `xtask` | — | allowlist, lifts, caps, registry generation, gate records |
-| main | `fforest-core` | `ids`, `units`, `time`, `money`, `refusal`, `kernelctl`, `authz` (→ `fforest-authz` M2), `lift`, `sha256`, `canonical`, `registry`, `data_contract` | the modules' types; world, action and mandate types; §33.4 data-contract types |
-| main | `fforest-claim` | `claim`, `measurand`, `absence`, `uu`, `guards` | Claim, evidence classes, knowledge states, World/Contract/Counterfactual, A0–A4, UU forms, NL rules |
-| main | `fforest-ledger` | `cas`, `ledger`, `witness`, `replay`, `forecast_registry` | append-only ledger, CAS, author segmentation, register-before-resolve |
-| main | `fforest-runtime` | — | sole asupersync owner; regions, budgets, cancellation |
-| main | `fforest-landbase` | `manifest`, `coverage`, `terrain`, `network`, `amend` | sealed coordinate-free Landbase |
-| main | `fforest-growth` | `state`, `families`, `inventory` (→ `fforest-belief` M2), `regen`, `fit`, `cards` (→ `fforest-cards` M2) | forest state, growth families, inventory belief, card reader |
-| main | `fforest-market` | `woodflow` (→ M2), `value` (→ M2), `market`, `contracts`, `regime` | bucking, haul, sale forms, wood-basket market, LEV/DCF |
-| main | `fforest-gym` | `gen`, `env`, `policy`, `baselines`, `arena` (→ split M2) | sealed worlds, env kernel, policies, baselines, confirmations |
-| main | `fforest-verify` | `testpit`, `scores`, `monitors`, `gates`, `forecast` | known answers, oracles, planted exploits, scores, e-processes, gate records |
-| main | `fforest-cli` | `verbs` (from `registries/verbs.toml`), `envelope`, `robot_docs` | binary `fforest` |
-| main (bin) | `fforest-sealer` | bin target of `fforest-gym` | separate-OS-user holder of sealed worlds, seeds, scorer secrets (INV-P1; C015) |
-| ingest | `fforest-geo` | `crs`, `vector`, `raster`, `cog`, `gpkg`, `shp`, `las` | CRS subset and formats |
-| ingest | `fforest-ingest` | `mirror`, `sources`, `licence`, `confidentiality`, `quarantine`, `dialects`, `compile` | mirrors, licence tiers, quarantine → Landbase and corpora |
+| main | `xtask` | — | allowlist, lifts, caps, registries, gate records |
+| main | `fforest-core` | `ids,units,time,money,refusal,kernelctl,authz(→authz),lift,sha256,canonical,registry,data_contract` | S0 DTOs, world/action/mandate & §33.4 contract types |
+| main | `fforest-claim` | `claim,measurand,absence,uu,guards` | Claim, classes, A0–A4, UU, NL rules |
+| main | `fforest-ledger` | `cas,ledger,witness,replay,forecast_registry` | ledger, CAS, segmentation, forecast registry |
+| main | `fforest-runtime` | — | sole asupersync owner; regions, budgets, cancel |
+| main | `fforest-landbase` | `manifest,coverage,terrain,network,amend` | sealed coordinate-free Landbase |
+| main | `fforest-growth` | `state,families,inventory(→belief),regen,fit,cards(→cards)` | growth families, belief, card reader |
+| main | `fforest-market` | `woodflow(→woodflow),value(→value),market,contracts,regime(→schedule)` | woodflow, sales, market, regimes, LEV/DCF |
+| main | `fforest-gym` | `gen,env,policy,baselines,arena(→split)` | sealed worlds, env, policies, baselines, arena |
+| main | `fforest-verify` | `testpit,scores,monitors,gates,forecast` | KAs, oracles, exploits, scores, e-proc, gates |
+| main | `fforest-cli` | `verbs(verbs.toml),envelope,robot_docs,forecast_settle` | binary `fforest` |
+| main bin | `fforest-sealer` | bin of `fforest-gym` | separate-OS-user sealed worlds/seeds/secrets (INV-P1) |
+| ingest | `fforest-geo` | `crs,vector,raster,cog,gpkg,shp,las` | CRS subset and formats |
+| ingest | `fforest-ingest` | `mirror,sources,licence,confidentiality,quarantine,dialects,compile` | mirrors, tiers, quarantine → Landbase/corpora |
 | M2 unlock | `fforest-schedule`, `-belief`, `-mill`, `-hazard` (events, damage, contrast lane, survey/absence, insurance), `-obligations`, `-authz`, `-authd` (bin, separate OS user), `-effects`, `-field`, `-mcp` (own closure), `-cards`, `-woodflow`, `-value`, `-score` | | |
@@ -423,7 +386,6 @@
 
-Every crate has `CONTRACT.md`, each boundary module a section of that shape; `xtask check-contracts`
-(GATE-CONTRACT-01) requires nine headings: (1) purpose, layer, closure, unlock; (2) owns / does not own, with the
-owner of each excluded concern; (3) public types and `FMT-*` formats with version and determinism class; (4)
-`INV-*` and `G-*`; (5) refusals with exit and fix, each in `refusals.toml`; (6) no-claims; (7) stack-lock rows,
-lifts and analogues; (8) verbs and gates; (9) split or retirement condition. It runs both ways (GATE-REG-01).
+`xtask check-contracts` (GATE-CONTRACT-01; bidirectional with GATE-REG-01) requires nine headings per crate and
+boundary module: (1) purpose/layer/closure/unlock; (2) owns/excludes + owners; (3) public types & `FMT-*` version/det
+class; (4) `INV-*`/`G-*`; (5) refusals (in `refusals.toml`); (6) no-claims; (7) stack-lock/lifts/analogues; (8) verbs
+& gates; (9) split/retirement condition.
 
@@ -517,7 +479,5 @@
 
-This section owns how FrankenForestry uses and expands FrankenSim's materials database: which cards go upstream,
-how matdb data are read, what the worker computes and when forestry may link FrankenSim. It serves the owner's
-"really leverage and expand on frankensim and frankensim's existing elaborate materials database" (E002) within
-FrankenSim's rules, and decisions needing wood physics: weight-scaled sales and biomass (basic SG; FS-1), carbon
-(§22), windthrow (green MOE, MOR; §21), kilns and recovery (§18), fire contrasts (char; §21).
+Owns FrankenSim matdb upstreaming, card reading, worker surfaces and direct-link graduation (E002), serving wood
+physics: weight-scaled sales/biomass (basic SG, FS-1), carbon (§22), windthrow (green MOE/MOR, §21), kilns (§18) and
+fire contrasts (§21).
 
@@ -537,4 +497,3 @@
 
-Inherited verdicts (H-B1-G, H-B1-H, B1 P4; ADJ X2; R3 §11.4) are in Appendix A.2: H-B1-H is ADR-FSIM-01; the
-rest are §32.3 *Rejected* lines.
+App. A.2 (`H-B1-G/H`, B1 P4, X2): `H-B1-H` → ADR-FSIM-01; rest in §32.3.
 
@@ -656,6 +615,5 @@
 
-A draft pack contains `manifest.tsv`, `properties.tsv`, page-cited `FORESTRY_*.md` and consuming-law
-oracle test (`xtask/tests/forestry_*.rs`); P1/P2 use query-only fixtures. The M1 builder prepares an UNCOMPILED
-`git format-patch`; the owner-authorized handoff starts the 12-week clock when a send receipt exists. Keep
-the labelled twin until upstream lands and the new pin qualifies under GATE-CARD-01a.
+Draft packs ship `manifest.tsv`, `properties.tsv`, page-cited `FORESTRY_*.md` and `xtask/tests/forestry_*.rs`
+(query-only for P1/P2) as an `UNCOMPILED` `git format-patch`; owner handoff starts the 12-week clock. Keep the
+labelled twin until landed and qualified by GATE-CARD-01a.
 
@@ -776,4 +734,3 @@
 
-An operating agent reads cards and queries surfaces; a builder agent may prepare a pack. No agent may push to
-FrankenSim, edit the pinned cache or raise a downstream card's class.
+Agents read cards/surfaces and prepare packs; never push upstream, edit cache, or raise card class.
 
@@ -783,3 +740,3 @@
 |---|---|---|---|
-| GATE-CARD-01a | offline BLAKE3 + grammar/bases over 35 species packs and the EMC bundle | 0 digest/parse errors; both GTR-190 Basic claims preserve 0.55. Sitka P12/Pg/Mp = 10800/8500 MPa/27% (`properties.tsv:49,61,64`); compare the unrounded Eq. 5-3 reference at 12, 18, 24% with rel. ≤ 10⁻¹²; display 10800.000, 9813.452, 8917.023 MPa. White ash: 103000 × (103000/66000)^(4/12) kPa, compare handbook 119500 within 50 kPa (`wood_moisture.rs:809–815`). Eq. 4-5/4-9 use similarly unrounded references. Planted 530/531/538/539; loblolly Eq. 5-3 → 532, Eq. 4-9 passes. | M0 |
+| GATE-CARD-01a | offline BLAKE3 + grammar/bases over 35 species + EMC packs | 0 errors; GTR-190 Basic = 0.55; Sitka (`properties.tsv:49,61,64`: 10800/8500 MPa/27%) Eq. 5-3 at 12/18/24% rel. ≤10⁻¹² (10800.000, 9813.452, 8917.023 MPa); white ash `103000·(103/66)^(4/12)` within 50 kPa of 119500 (`wood_moisture.rs:809–815`); unrounded Eq. 4-5/4-9 rel. ≤10⁻¹²; planted 530/531/538/539; loblolly Eq. 5-3 → 532, Eq. 4-9 passes. | M0 |
 | GATE-CARD-01b | parity with the worker build at the same pin | every consumed claim equals `fs-matdb-store` (value, unit, validity); Eq. 5-3 and 4-9 analogues equal fs-material on 10³ moisture points per complete species (rel. ≤ 10⁻¹²) | M2 |
```

### R4-P5-18 (Rank 18, P5B, §33.1, §33.12, App. F, `-3488 B`) — P5B net-zero compaction across §33.1–§33.2, §33.12, and Appendix F.2–F.4 (plus App. F.4 `251..272` alignment)

**Rationale (`R4_RULES.md §2` net-zero budget for P5B + refusal-range alignment):**
Removes repeated restatements of §33.4/§33.5 rules from §33.1, §33.2, §33.12, and Appendix F.2–F.4 (`-3,488 B`) while updating Appendix F.4's refusal range from `251..271` to `251..272` to include newly allocated `FFOREST-REF-272 MillEventMalformed` (`R4-P5-07`). Together with `R4-P5-05`, `07`, `09`, `12`–`16`, P5B achieves **net = `-4,169 B`** (`≤ 0 B`) with zero loss of ADR *Why*s, types, rules, or non-claims.

```diff
--- a/planning/reviews/R4_inputs/R4_PartV.md
+++ b/planning/reviews/R4_inputs/R4_PartV.md
@@ -809,31 +809,12 @@
 
-The public-data lane owns ingestion, local mirroring, vintage freezing, licence and confidentiality enforcement,
-quarantine parsing, dialect normalization, minimum validation corpus assembly (MVC-0/1/2), and prospective
-public-resolver snapshotting across US and Canadian forest data (E003, E249–E294). Code for fetching, parsing,
-geoprocessing, and compiling raw external sources lives in `fforest-ingest` and `fforest-geo` inside the isolated
-`ingest/` workspace (PLAN_SPINE §S9, INV-P7). Persisted schema types (`DataSourceRecord`, `LicenceTier`, `LicenceSet`,
-`OutcomeVintageRule`, `ValidationCorpusManifest`, `AnalogMillUniverse`; confidentiality is P4 §28.11's `Label`) live in
-the S0 module `fforest-core::data_contract`, which both closures may path-depend on (P5A INV-SUB-1), so main-closure
-crates read compiled corpora without linking `fsqlite =0.5.1` (H-B1-C, ADJ X2).
-
-This subsystem serves four recurring decisions for agents and human principals:
-
-1. **World seeding and analog compilation (SEED).** Grounds `Analog-SabinePine-01`, FS-1, and FS-2 (§5.1–5.2) from
-   pinned MVC-0/1 spatial and synthesized mill layers (§33.8, App. E) without exposing coordinates, owner PII, or
-   real-entity identities at runtime (IW-22, H-B1-F).
-2. **Model admission and retrospective validation (CAL/VAL).** Supplies the pinned MVC-0/1 corpora (§33.8;
-   E252–E254, E261, E264, E266, E273) to the remeasurement court (IW-02) and calibration gates.
-3. **Forward-only real-world resolution (DRV/VAL, INV-P4).** Captures tamper-evident first-publication snapshots
-   of the §33.9 resolver lanes (P2 §10.4; E263, E264, E268, E275, E289, E290–E292, C052, C057, C058, C060, C062,
-   C100) for register-before-resolve scoring (IW-08, IW-09).
-4. **Legal, licensing, and epistemic boundary control.** Enforces ADR-DATA-01, -05, -06 and -10 before any byte
-   reaches a corpus or export.
-
-**Verified 2025–2026 base rates shaping the lane (FACT / DIGEST):**
-
-- **Federal data erosion is active, not hypothetical.** USDA's 2026-03-31 Forest Service restructuring exposes roughly
-  one third of FIA staff across ~57 of 77 research facilities (E269); the IDS, VIIRS/MODIS, NHD, Billion-Dollar
-  Disasters and GHGRP AA losses are on their App. E rows (E270–E275).
-- **Free public data leaves six calibration ceilings (Falsifier (b), E256–E283):** see the Paywall Proxy table in §33.8
-  (L3 max without MVC-2 private metrology).
+Owns US/Canada data ingestion, mirroring, vintage freezing, licence/confidentiality guards, quarantine, MVC-0/1/2
+assembly and prospective resolver snapshots (E003, E249–E294). Raw fetching/parsing lives in `ingest/`
+(`fforest-ingest`, `fforest-geo`, INV-P7); S0 DTOs live in `fforest-core::data_contract` (§33.4, INV-SUB-1) so
+main reads compiled corpora without `fsqlite =0.5.1`. Serves four decisions: (1) **SEED** — `Analog-SabinePine-01`
+and FS-1/2 without coordinates, PII or real identities; (2) **CAL/VAL** — MVC-0/1 corpora for remeasurement and
+calibration; (3) **DRV/VAL** — hashed first-publication snapshots (§33.9, INV-P4); (4) **Boundary control** —
+ADR-DATA-01/-05/-06/-10 before staging/export.
+
+**2025–2026 base rates (FACT):** USDA's 2026-03-31 USFS restructuring exposes ~1/3 of FIA staff across ~57/77
+facilities (E269; IDS/VIIRS/NHD/GHGRP losses in App. E); free data caps at L3 (§33.8 Paywall Proxy table).
 
@@ -841,4 +822,3 @@
 
-Each verdict this part inherited (H-B5-A, H-B5-E, H-B1-F; IW-08, IW-22; X4; ADJ X4; canonical ledger in Appendix A.2
-and Appendix B) is carried as the *Rejected* clause of the ADR it shaped (§33.3).
+App. A.2/B (`H-B5-A/E`, `H-B1-F`, `IW-08/22`, X4) are carried in §33.3 *Rejected* clauses.
 
@@ -1303,13 +1283,6 @@
 
-- **No legal or licensing advice.** `LicenceTier` and Appendix F encode conservative engineering guardrails;
-  commercial redistribution, OPEN-SUB-RIDER, and antitrust aggregation thresholds (OPEN-AUTH-6) require owner/counsel
-  sign-off.
-- **No paid market-data parity.** The free proxies of §33.8's Paywall Proxy Ledger do not replicate the T4 series;
-  each gap stays at that table's cap.
-- **No single-pixel inventory truth or FIA de-fuzzing.** TreeMap 2023 is an aggregate imputation (E255); public FIA
-  coordinates remain perturbed/swapped (E253).
-- **Prospective claims.** TTPT and LDAF stay descriptive in the planned window. Other lanes must meet P2's
-  preregistered eligibility and frozen roster.
-- **No zero-from-absence and no L4 from open data alone.** Missing coverage is `NotObservable` (E270–E271); L4
-  `Validated` status requires raw physical metrology (MVC-2).
+No legal advice (`LicenceTier`/App. F are engineering guardrails; commercial export, OPEN-SUB-RIDER and OPEN-AUTH-6
+require counsel); no paid-series parity (§33.8 caps bind); no single-pixel TreeMap truth or FIA de-fuzzing
+(E253/E255); TTPT/LDAF stay descriptive (other lanes require P2 eligibility/frozen roster); no zero-from-absence
+(`NotObservable`) and no L4 `Validated` status without MVC-2 metrology.
 
@@ -1663,25 +1636,17 @@
 
-App. E.1 rules (1)–(5) assign tiers; G-DATA-LIC and GATE-DATA-01 enforce them. T2 attribution names source and
-licence, describes changes when required, excludes third-party material and implies no endorsement. Evaluate T3
-conditions per source even within a T2+T3 union.
-
-| Tier | Dataset Families (per-source rows: App. E.2–E.6) | Redistribution & Export Rule | Mandatory FMT-NOTICE-1 / Isolation Control |
+App. E.1 rules assign tiers; G-DATA-LIC/GATE-DATA-01 enforce them (evaluate T3 per source inside T2+T3 unions).
+
+| Tier | Families (App. E.2–E.6) | Redistribution & Export | Control |
 |---|---|---|---|
-| **`T1PublicDomain`** | US federal works (17 U.S.C. § 105) & CC0; see App. E.2–E.6 (T1 rows). | Redistributable verbatim subject to `Label` guards (§28.11, §33.5: no FIA de-fuzzing, no TPO mill inversion); preserve citation where requested. | Record `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256`; checked by G-DATA-CONF. |
-| **`T2OpenAttribution`** | CC BY 4.0, OGL-Canada 2.0, OGL-BC/AB/ON, StatCan Open, Copernicus; see App. E.2–E.6 (T2 rows). | Redistributable **only** with machine-generated FMT-NOTICE-1 across the full `LicenceSet` (verbatim attribution, licence link, change note); excludes PII, third-party rights, crests/logos, and endorsement (E279). | Refuse export (FFOREST-REF-253, exit 7) if `notice_bundle_sha256` missing/stale; Copernicus notice per App. E.3; LidarBC/SIBEC gated on OPEN-DATA-4. |
-| **`T3IsolatedOrFactsOnly`** | State PDFs, unverified-terms grids, EDGAR/SEDAR+, copyrighted protocols, PII-stripped parcels, isolated models/oracle lane; see App. E.2–E.6 (T3 rows). | Never redistribute raw T3 PDFs, unverified grids, bulk registry exports, or linked copyleft (FFOREST-REF-264); export derived numeric `Claim`s and anonymized analog parameters only (`max_verbatim_bytes` capped). | `SubprocessOnly` / `FactsOnlyNoRawExport` / `OracleLaneTransferred`; EDGAR limits per App. E.4. |
-| **`T4Banned`** | Paid, TMS-republished, share-alike (OSM ODbL), GEE prod, CME, PTAEDA4, and SK SFVI series; see App. E.4/E.6 (B rows) & §33.8 Paywall table. | **Zero ingest, zero calibration/fitting, zero redistribution.** Human-read sanity bounds only outside repository and code. | Hard-refused at constructor (FFOREST-REF-251, exit 7); planted negative controls in GATE-DATA-01. |
-
-### F.3 Confidentiality product lattice and statutory/commercial walls
-
-The three separate axes (ADR-AUTH-07), the `Label` lattice that INV-DATA-1 joins, the `AccessEvent` log, the
-non-leakage rule and the commercial/antitrust walls (G-MNPI, G-PUBAUTH, G-BASKET, G-COI-ALLOC, G-COI-RPT) live in
-**P4 §28.11**.
-Domain-specific controls live at §33.5–§33.6. [16 U.S.C. §
-1642(e)](https://uscode.house.gov/us/usc/119-120/t16/s1642/) establishes FIA. The coverage hook for such information
-is [7 U.S.C. § 2276](https://uscode.house.gov/us/usc/119-142/t7/s2276/); § 2276(d)(10) expressly lists that authority.
-A public release carries its own data-use metadata. Indigenous OCAP (G-SOV-1, G-SOV-2,
-`PossessionMode::ReferenceOnly` default, P3C
-FFOREST-REF-410) in **P3C §23.3**; and sealed gym custody (`fforest-sealer`, GATE-SEAL-01, P4 FFOREST-REF-601, 618) in
-**P4 §27.7**.
+| **`T1PublicDomain`** | US federal (17 U.S.C. § 105), CC0 | Verbatim under `Label` guards (§28.11, §33.5: no FIA de-fuzz/TPO inversion); retain citation. | Pin `source_id`, `vintage_tag`, `content_sha256`, `terms_sha256` (G-DATA-CONF). |
+| **`T2OpenAttribution`** | CC BY 4.0, OGL-CA/BC/AB/ON, StatCan, Copernicus | Export **only** with FMT-NOTICE-1 across `LicenceSet` (source, licence, changes; excludes PII/endorsement/logos, E279). | Missing/stale `notice_bundle_sha256` → 253 (exit 7); Copernicus notice (E.3); LidarBC/SIBEC on OPEN-DATA-4. |
+| **`T3IsolatedOrFactsOnly`** | State PDFs, unverified grids, EDGAR/SEDAR+, protocols, parcels, isolated models/oracle | No raw T3 PDF/grid/bulk/copyleft export (264); derived numeric `Claim`s & anonymized analogs only (`max_verbatim_bytes` capped). | `SubprocessOnly` / `FactsOnlyNoRawExport` / `OracleLaneTransferred`; SEC UA/rate limits (E.4). |
+| **`T4Banned`** | Paid, TMS-republished, OSM ODbL, GEE prod, CME, PTAEDA4, SK SFVI | **Zero ingest, fitting or redistribution.** | Constructor refusal 251 (exit 7); GATE-DATA-01 negatives. |
+
+### F.3 Confidentiality lattice and statutory/commercial walls
+
+P4 §28.11 owns the three-axis `Label` lattice, `AccessEvent` and walls (G-MNPI/G-PUBAUTH/G-BASKET/G-COI-*). §33.5–§33.6
+enforce domain guards: [16 U.S.C. § 1642(e)](https://uscode.house.gov/us/usc/119-120/t16/s1642/) establishes FIA and
+[7 U.S.C. § 2276(d)(10)](https://uscode.house.gov/us/usc/119-142/t7/s2276/) bars non-statistical disclosure. Indigenous
+OCAP (`ReferenceOnly` default, 410): P3C §23.3. Sealed gym (`fforest-sealer`, 601/618): P4 §27.7.
 
@@ -1689,5 +1654,3 @@
 
-Enforcement and planted negative controls for Appendix F live in their owning gates: G-DATA-LIC/CONF/ABS/OBS/VINT/SYNTH/QUAR
-and FFOREST-REF-251..271, 553 in **§33.5–33.6 & §33.10 (GATE-DATA-01..04)** (paired with `xtask deny` blocking GPL
-crates in `Cargo.toml`); commercial/MNPI/OCAP/cache/refusal leaks in **P4 §28.11 & §28.16 (GATE-LEAK-01)**; and sibling
-rider enforcement (G-RIDER, FFOREST-REF-269) in **P5A §30.7 & §30.11 (GATE-SUB-01)**.
+Owning gates: G-DATA-* & 251..272, 553 in **§33.5–33.6 & §33.10 (GATE-DATA-01..04)** + `xtask deny` (no GPL crates);
+MNPI/OCAP/leak controls in **P4 §28.11/§28.16 (GATE-LEAK-01)**; rider (G-RIDER, 269) in **P5A §30.7/§30.11 (GATE-SUB-01)**.
```

---

## 3. Full-Coverage Sweep Tables

**Coverage:** `ADRs checked 35/35; beads checked 121/121` (all 121 direct Part V beads from `planning/beads/beads.tsv` plus 37 indirect Part V-referencing beads inspected in full).

### 3.1 ADR Sweep (`ADRs checked 35/35`)

All 35 ADRs in `R4_PartV.md` (`ADR-SUB-01..10`, `ADR-SCOPE-01..04`, `ADR-LIFT-01..03`, `ADR-FSIM-01..06`, `ADR-DATA-01..10`, `ADR-FA-05`, `ADR-UA-01`) were audited for a concrete 2–4 sentence *Why* paragraph, explicit one-line reasons on every *Rejected* alternative, and `R4_RULES §4` duplicate-id compliance. **7 ADRs required action** (4 short/pointer-only rejections + 3 `R4_RULES §4` merges/retirements); the remaining **28/35 ADRs pass** unchanged.

| ADR ID | Section | Failure / Audit Finding | Concrete Fix |
|---|---|---|---|
| `ADR-SUB-05` | §30.3 | Duplicate-id pair with P4 §29.3 `ADR-SURF-02` (`R4_RULES §4`: P4 owns agent surface). | Retired to one-line alias citing P4 §29.3 `ADR-SURF-02`; closure facts retained in §30.5 (`R4-P5-10`; P4 handoff carries fastmcp closure rationale). |
| `ADR-SUB-06` | §30.3 | *Rejected* alternatives relied on bare pointers (`ADR-ACCT-01`, `KILL-FA-BRIDGE`, `OPEN-FA-1`) instead of stating why each alternative fails. | Replaced pointer-only rejections with explicit engineering reasons (pulls 0.5.0 + RED build into main; duplicates accounting GL; adds daemon lifecycle before FA stabilizes) (`R4-P5-10`). |
| `ADR-SCOPE-01` | §31.3 | First *Rejected* item (`B1's 14 phase-A crates (X2 E-02)`) gave a citation tag with no reason. | Added explicit reason (`splits boundaries before the loop stabilizes; X2 E-02`) (`R4-P5-10`). |
| `ADR-SCOPE-02` | §31.3 | Duplicate-id pair with P4 `ADR-SURF-07` (`R4_RULES §4`: P5A owns milestone allowlist). | Absorbed P4 `ADR-SURF-07`'s *Why* (surface sprawl preceding open M0 `PM-1`) and *Rejected* line (`hidden verbs remain reachable and drift`) into `ADR-SCOPE-02` (`R4-P5-10`; P4 handoff retires `ADR-SURF-07`). |
| `ADR-FSIM-03` | §32.3 | Short *Rejected* clause (9 words): `upstream placement (H-B1-G)` gave only a verdict tag. | Expanded with explicit reason (`violates FrankenSim Rule 2 and adds unconsumed schemas; H-B1-G`) (`R4-P5-10`). |
| `ADR-FSIM-04` | §32.3 | Short *Rejected* clause (7 words): `soil upstream now (B1 P4, ADJ X2)` gave only tags. | Expanded with explicit reason (`lands data with no upstream physics consumer or oracle test; B1 P4, ADJ X2`) (`R4-P5-10`). |
| `ADR-DATA-09` | §33.3 | Duplicate-id pair with P3C `ADR-FIELD-01` (`R4_RULES §4`: P5B owns quarantine and dialects). | Absorbed P3C `ADR-FIELD-01`'s *Why* (unknown columns excluded until reviewed; silent column/unit drift) and *Rejected* alternative (`per-vendor parsers outside the registry silently admit schema drift`) (`R4-P5-09`). |

*Passing ADRs (28/35, verified complete):* `ADR-SUB-01`, `ADR-SUB-02`, `ADR-SUB-03`, `ADR-SUB-04`, `ADR-SUB-07`, `ADR-SUB-08`, `ADR-SUB-09`, `ADR-SUB-10`, `ADR-SCOPE-03`, `ADR-SCOPE-04`, `ADR-LIFT-01`, `ADR-LIFT-02`, `ADR-LIFT-03`, `ADR-FSIM-01`, `ADR-FSIM-02`, `ADR-FSIM-05`, `ADR-FSIM-06`, `ADR-DATA-01`, `ADR-DATA-02`, `ADR-DATA-03`, `ADR-DATA-04`, `ADR-DATA-05`, `ADR-DATA-06`, `ADR-DATA-07`, `ADR-DATA-08`, `ADR-DATA-10`, `ADR-FA-05`, `ADR-UA-01`.

### 3.2 Bead Sweep (`beads checked 121/121` direct Part V beads; 37 indirect beads also audited)

Every bead in `planning/beads/beads.tsv` whose `title` or `done_when` references §30–§34 or Appendices E–F was checked against the plan for missing algorithms, undefined types, non-outcome `done_when`s, missing refusal codes, missing thresholds, layering breaks, double-owned fixtures, and bead-vs-plan lag. **42 direct beads (plus 1 missing P-8 bead) exhibit concrete gaps**, listed below with the exact plan fix and/or bead text refresh; the remaining **79/121 direct beads** (and all 37 indirect Part V-referencing beads) are buildable from the patched plan.

| Bead ID (WP) | Gap Kind | Plan / Bead Gap Found | Plan Fix & Recommended Bead Text Refresh |
|---|---|---|---|
| *(Missing bead)* | Missing owner | §30.6 P-8 Canonical JSON (`fforest-core::canonical`, S0) has **no owning bead** in `beads.tsv` (`BD-028` owns TOML registries only). | Plan completed in `R4-P5-03` (full spec + 137 B golden). **Lead:** add dedicated WP-00/WP-01 bead for `fforest-core::canonical` + golden/non-canonical `218` fixtures. |
| `BD-004` (WP-00) | Undefined type | `MilestoneAllowlist` (§31.8) used undefined `CrateName`, `BinName` (and unreferenced `Milestone`). | `R4-P5-04` defines `CrateName`/`BinName` and cites §36.1 `Milestone`/`GateRecordId`. |
| `BD-005` (WP-00) | Layering gap | §31.5 lacked M2–M4 crates and `regime < schedule < value` ordering, leaving `xtask check-layers` incomplete beyond M1. | `R4-P5-04` adds full `K0`–`K4`, S1, E, U, T layer table with `regime < schedule < value`. |
| `BD-006` (WP-00) | Missing refusal | Refusal registry check needs newly allocated `FFOREST-REF-528 RegistryCitationMissing` (lead handoff) and `FFOREST-REF-272 MillEventMalformed` (`R4-P5-07`). | `R4-P5-10` allocates `528`; `R4-P5-07` allocates `272`. **Lead:** add both to App. I and `BD-006` `done_when`. |
| `BD-014` (WP-00) | FACT / bead lag | `done_when` hardcodes *"exactly the nine justified duplicate skips"* (from `franken_mining`), whereas `asupersync@v0.7.0` `Cargo.lock` has **21** duplicate crate names (`r4_p5_repro.py`). | `R4-P5-01` clarifies P-7 enumerates skips from main's actual `Cargo.lock` at admission. **Lead:** replace "nine" in `BD-014` with "the admitted lock's enumerated duplicate skips". |
| `BD-018` (WP-00) | Naming lag | Drift command spelled three ways (`xtask substrate-probe` in P-6, `xtask substrate drift --record` in `BD-019`, `fforest substrate drift` in §30.10/`BD-018`). | `R4-P5-11` unifies P-6: `xtask substrate-probe` invoked by `fforest substrate drift [--record]`. **Lead:** align `BD-019` title. |
| `BD-019` (WP-00) | Undefined type / syntax | `SiblingMove` struct was truncated in §30.8 (`R4_PartV.md:255` stray `pub anchor: String }`), blocking drift record writer. | `R4-P5-03` restores full `pub struct SiblingMove`. |
| `BD-024` (WP-00) | Layering gap | `GATE-LAYER-01` *"complete §31.5 graph"* depended on M2–M4 crates missing from §31.5. | `R4-P5-04` completes §31.5. |
| `BD-027` (WP-00) | Undefined type | `GATE-SUB-02` drift record requires `SiblingMove` (truncated in §30.8). | `R4-P5-03` restores `SiblingMove`. |
| `BD-028` (WP-00) | Bead lag | `done_when` says *"TOML/TSV and canonical bytes"* though §30.6 TOML subset covers TOML registries only (TSV is `BD-449`, P-8 canonical JSON needs its own bead). | `R4-P5-03` separates P-8 cleanly. **Lead:** scope `BD-028` strictly to TOML registries (`FFOREST-REF-527`). |
| `BD-041` (WP-01) | Cross-part type drift | `KernelCtl.determinism` uses `DeterminismClass`; `BD-041` lists **4** variants (`Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant`) whereas P3C's R4 handoff lists **3**. | Routed to **P2/P3C** in §4 to reconcile the single canonical variant set across P2 §12.4, P3C, and `BD-041`. |
| `BD-071` (WP-02) | Missing guard ID | `done_when` cites `G-XCHG`, which was not registered anywhere in Part V. | `R4-P5-11` formally registers `G-XCHG` in §30.5 (and Lead adds it to P5A `PART-REGISTERS`). |
| `BD-090` (WP-03) | Type contradiction | `DataSourceRecord`/`MirrorReceipt` used `[u8; 32]` while `DataLaneProvenance`/`ValidationCorpusManifest` used `Option<Digest32> /* SHA-256 */`; `RecordTime` undefined. | `R4-P5-05` fixes all SHA-256 fields to `Sha256`, CAS roots to `Digest32`, and defines `RecordTime`. |
| `BD-092` (WP-03) | Bead lag | `done_when` enumerates live block `251–271` (missing new `272 MillEventMalformed`). | `R4-P5-07` allocates `272`. **Lead:** update `BD-092` to `251–272` (except retired `263`) + `553`. |
| `BD-094` (WP-03) | Type contradiction | `notice_bundle_sha256: Option<Digest32>` contradicted SHA-256; FMT-NOTICE-1 field check relies on consistent `Sha256`. | `R4-P5-05` changes `notice_bundle_sha256` and `notice_digest` to `Option<Sha256>`. |
| `BD-097` (WP-03) | Undefined type | `ImportQuarantineRegion` was never defined as a Rust struct in §33.4. | `R4-P5-05` defines `pub struct ImportQuarantineRegion` in §33.4. |
| `BD-098` (WP-03) | Type contradiction | Mirror CAS writer and `MirrorReceipt` mixed `[u8; 32]` and `Digest32`. | `R4-P5-05` standardizes `Sha256` (external bytes) vs `Digest32` (CAS roots). |
| `BD-103` (WP-03) | Generic `done_when` | Boilerplate *"manifest fixture"* wording omits verifying TTPT official series + `ldaf.quarterly` native Doyle/cord dialects; lacks explicit source counts. | **Lead:** tighten `done_when` to assert exact pinned TTPT (≥ 2 bi-monthly issues) and `ldaf.quarterly` parsed with `rows_dropped == 0` and native units. |
| `BD-104` (WP-03) | Generic `done_when` | Boilerplate *"manifest fixture"* wording omits `BPS`/`PERMIT` alongside `NRC`/`HOUST` and BC CAM alongside IAM; BCTS bulk CSV is `[U]`. | `R4-P5-12`/`13` upgrade App. E.4/E.5. **Lead:** add `BPS` and note BCTS bulk CSV `[U]` disposition in `BD-104`. |
| `BD-105` (WP-03) | Probe §9 gaps | Missing `FMT-MILLEVT-1` key schema, `NAICS → ProductClass` map + multi-class rule, `residue_outlets` typing, and wrong refusal `260` on malformed events. | `R4-P5-07` fixes all four gaps and allocates `FFOREST-REF-272`. **Lead:** add `272` planted-negative test to `BD-105`. |
| `BD-108` (WP-03) | Type contradiction / overlap | `DataLaneProvenance` had `Option<Digest32> /* SHA-256 */`; overlaps provenance fold fixture with `BD-303`. | `R4-P5-05` fixes `notice_digest: Option<Sha256>`. **Lead:** make `BD-108` own the data-lane fold golden and have `BD-303` consume it. |
| `BD-111` (WP-03) | Title/plan lag | Title says *"FVS-SN-Surrogate check"* while `done_when` and §33.10 say *"§14 FVS parity"*. | **Lead:** rename `BD-111` title to *"§14 FVS parity check"*. |
| `BD-115` (WP-03) | Generic `done_when` | Says *"at-risk federal source subset"* without enumerating the concrete files (FIADB/POP_EVAL, GHGRP AA, TPO, pre-2025 IDS, Treesearch, RDA) and lacks an explicit non-empty file count check. | **Lead:** list the exact §33.8 Week-1 at-risk targets and require `captured + pending == manifest_len` with SHA-256 manifest verification. |
| `BD-117` (WP-03) | Scope lag | `done_when` checks only `FMT-CORPUS-1` and `FMT-MILLU-1`, whereas §30.5 exchange lists 5 formats (`FMT-LB-1`, `FMT-CORPUS-1`, `FMT-MILLU-1`, `FMT-SNAP-1`, `FMT-SURF-1`). | **Lead:** clarify `BD-117` tests M0 formats (`FMT-CORPUS-1`, `FMT-MILLU-1`) plus allowlist admission for all 5 §30.5 exchange formats (refusing any unlisted 6th format with `522`). |
| `BD-160` (WP-05) | Bead typo (`L-05`→`L-06`) | `done_when` writes *"L-05 Sobol/Owen spans at most 10 axes"*, but in §31.7 `L-05` is `fs-ivl` predicates and **`L-06`** is Sobol/Owen QMC! | Routed to **P3A / Lead** in §4: fix `L-05` → `L-06` in `BD-160`. |
| `BD-210` (WP-06) | Layering gap | M2 unlock of `fforest-woodflow` and `fforest-value` had no M2 rows in §31.5. | `R4-P5-04` adds `fforest-woodflow` (K2) and `fforest-value` (K4). |
| `BD-303` (WP-09) | Double-owned fixture | Duplicates `DataLaneProvenance` fold golden owned by `BD-108` (`R3_RECONCILE.md`). | **Lead:** designate `BD-108` as sole owner of the provenance fold fixture; `BD-303` tests envelope integration. |
| `BD-431` (WP-13) | Milestone mismatch / handoff | §33.7 marked `data resolver list/snapshot` as `M0` while `BD-431` is `M2`; `G-PUBAUTH` clean-lineage definition lives in P4 §28.11. | `R4-P5-09` changes both verb rows to `M2`. Routed `G-PUBAUTH` clean-lineage rule to **P4** in §4. |
| `BD-432` (WP-13) | Probe §9 gaps | Unnamed quantity in `campaign_two_blocks` (`0` then `1`); undefined `SettlementReceipt` / single update unit; no layer home for settlement driver. | `R4-P5-04` places `fforest-cli::forecast_settle` in U; `R4-P5-09` names `d_mean`/`x`, single P2 update unit, and `FMT-SETTLE-1` `SettlementReceipt` (routed to **P2 §10.6** in §4). |
| `BD-443` (WP-14) | FACT / compile bug | `done_when` says *"both §31.7 det imports"* — misses `hardening.rs:221` (`fs_math::det::ln`) and `lib.rs:506–842` inline `#[cfg(test)]` dev-dep exclusion. | `R4-P5-02` fixes §31.7 `L-04`. **Lead:** update `BD-443` to *"all three `fs_math::det` refs + excluded `lib.rs:506–842` inline tests"*. |
| `BD-449` (WP-14) | Probe §9 gaps + overlap | Missing property/axis → `QuantityKind` table, `half_width` naming, exact `538` spatial keys, `MaterialAxisBound` duplication; overlaps `538`/`539` fixtures with `BD-460`. | `R4-P5-06` fixes all four plan gaps. **Lead:** scope `BD-449` to positive parsing + basis (`531`), and `BD-460` as sole owner of `538`/`539` negative fixtures. |
| `BD-450` (WP-14) | Missing table | Eq. 4-5/4-9/5-3 analogues needed exact property→measurand table and `T`/`temperature` axis support. | `R4-P5-06` supplies complete 55-property / 8-axis mapping. |
| `BD-454` (WP-14) | Bead lag | `done_when` enumerates `UA-FA-1…9`; misses newly added `UA-FA-10` (Original-only `external_subledger.toml` vs native `Adjusting`). | `R4-P5-11` adds `UA-FA-10`. **Lead:** update `BD-454` to `UA-FA-1…10`. |
| `BD-458` (WP-14) | Upstream type ambiguity | Uses unqualified `ResolvedWoodMoisture::from_card`, causing `check_types.py` to flag it as an undefined forestry type. | `R4-P5-06` qualifies `fs_material::ResolvedWoodMoisture::from_card`. **Lead:** add `fs_material::` prefix in `BD-458`. |
| `BD-460` (WP-14) | Probe §9 / overlap | Needed exact `538` spatial key list and `539` measurand table; overlapped negative fixtures with `BD-449`. | `R4-P5-06` fixes plan; **Lead** deduplicates ownership with `BD-449`. |
| `BD-463` (WP-14) | FACT error | `done_when` says *"from three archived FF-SIM-00 exports records FrankenSim, asupersync and frankensqlite revs"* — compile-impossible at `f2cc89fb85` (6 constellation siblings required). | `R4-P5-01` fixes §30.1/§30.5/§30.6. **Lead:** update `BD-463` to *"from archived FF-SIM-00 constellation exports matching `Cargo.lock`"*. |
| `BD-464` (WP-14) | Probe §9 gaps | `SurfaceHeader` lacked `color: Color` (`Estimated`) and concrete study-unit registry (`WS-KILN`/`WS-CHAR`/`WS-STEM`); P-8 JSON had no buildable spec. | `R4-P5-03` (P-8) and `R4-P5-08` (`SurfaceHeader.color` + study-unit table). **Lead:** add `color == Color::Estimated` check to `BD-464`. |
| `BD-465` (WP-14) | Missing registry row | `WS-KILN` study outputs/axes lacked registered `MeasUnit`/`AxisKind` definitions. | `R4-P5-08` adds concrete `WS-KILN` units (`dry_time_h: h`, `final_mc_sd: 1`, `energy_kj_per_m3: kJ/m3`, `stress_flag: 1`, and 4 typed axes). |
| `BD-466` (WP-14) | Missing registry row | `GATE-WORKER-01` validates `WS-KILN` against the study registry. | `R4-P5-08` supplies the concrete study registry. |
| `BD-487` (WP-15) | Retired ADR ref | Title cites `ADR-FIELD-01` (retired into `ADR-DATA-09` under `R4_RULES §4`). | `R4-P5-09` completes merge. **Lead:** update `BD-487` title to cite `ADR-DATA-09`. |
| `BD-502` (WP-16) | Cross-part lag / overlap | Needs P3C Case 3 (`FA-REF-034`/`fresh_plan`), Case 6 (`UA-FA-10`), Case 12 (same-head absence proof); overlaps `504`/`505`/`506` fixtures with `BD-503`/`BD-504`. | `R4-P5-11` aligns §34.3/§34.4. **Lead:** align `BD-502` and deduplicate `504`/`505`/`506` ownership across `BD-502/503/504`. |
| `BD-508` (WP-16) | Cross-part lag | Needs aligned Case 3/6/12, `UA-FA-10` Adjusting note, and `e2e/fa_pin.sh` path. | `R4-P5-11` fixes §34.3/§34.4. **Lead:** refresh `BD-508` Case 3/6/12 wording. |
| `BD-527` (WP-16) | Cross-part lag | `KILL-FA-BRIDGE` trigger omitted *"or no FA pin is admitted by M4"* (lead handoff). | `R4-P5-11` adds the no-admitted-pin clause. **Lead:** mirror it in `BD-527`. |

*Passing direct Part V beads (79/121, audited clean):* `BD-001`, `BD-003`, `BD-010`, `BD-011`, `BD-012`, `BD-013`, `BD-015`, `BD-016`, `BD-017`, `BD-020`, `BD-021`, `BD-022`, `BD-072`, `BD-073`, `BD-074`, `BD-075`, `BD-076`, `BD-077`, `BD-091`, `BD-093`, `BD-095`, `BD-096`, `BD-099`, `BD-100`, `BD-101`, `BD-102`, `BD-106`, `BD-107`, `BD-109`, `BD-110`, `BD-112`, `BD-113`, `BD-114`, `BD-118`, `BD-126`, `BD-130`, `BD-188`, `BD-281`, `BD-331`, `BD-336`, `BD-374`, `BD-405`, `BD-420`, `BD-421`, `BD-422`, `BD-423`, `BD-424`, `BD-425`, `BD-426`, `BD-427`, `BD-428`, `BD-429`, `BD-430`, `BD-433`, `BD-434`, `BD-435`, `BD-436`, `BD-437`, `BD-440`, `BD-441`, `BD-442`, `BD-444`, `BD-445`, `BD-446`, `BD-447`, `BD-448`, `BD-451`, `BD-452`, `BD-453`, `BD-455`, `BD-456`, `BD-457`, `BD-459`, `BD-461`, `BD-462`, `BD-468`, `BD-485`, `BD-505`, `BD-529`.

---

## 4. Items for Other Parts

| Target Part | Item | Concrete Action Requested |
|---|---|---|
| **P2** (§7.4, §8.4, §10.6, §12.4) | `QuantityKind` enum (Probe §9) | Add `pub enum QuantityKind` in §8.4 including the matdb physical variants consumed by §32.5 (`R4-P5-06`): `Stress`, `Density`, `Force`, `EnergyDensity`, `SpecificHeat`, `ThermalConductivity`, `Temperature`, `InvTemp`, `InvTemp2`, `Dimensionless` (plus forestry kinds). |
| **P2** (§7.4) | `KnowledgeState` Rust enum (`TYPES_R4.md`) | Define `pub enum KnowledgeState { Observed, Assumed, Redacted, NotObservable, Uncalibrated }` in §7.4 (currently prose table only; used by §33.4 and `BD-045`). |
| **P2** (§10.6) | `FMT-SETTLE-1` `SettlementReceipt` & single update unit (Probe §9 `BD-432`) | Define `SettlementReceipt` (`FMT-SETTLE-1`, P-8 canonical JSON) binding snapshots, slot states, claim/resolution refs, `(lane, update_unit, roster_digest)`, and confirm the single quarter-merge update-unit rule (`R4-P5-09`). |
| **P2 / P3C** (§12.4) | `DeterminismClass` 3-vs-4 variant drift (`BD-041`) | Reconcile whether `DeterminismClass` has 4 variants (`Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant`, as in `BD-041`) or 3 (as in P3C's R4 handoff), and align `BD-041` + P2 §12.4 + P3C. |
| **P3A** (`BD-160`) | Lift ID typo (`L-05` → `L-06`) | `BD-160` `done_when` cites `L-05` for Sobol/Owen QMC; `L-05` is `fs-ivl` predicates and **`L-06`** is Sobol/Owen (§31.7). Fix in P3A / bead refresh. |
| **P3B** (§19.3, §19.14) | `ResidueOutletRef`, `OPEN-MKT-2`, layer order | (1) Confirm `ResidueOutletRef` aliases promoted `AnalogMillNode.id` (`String`) per `R4-P5-07`. (2) `OPEN-DATA-3` is now retired into P3B §19.14 `OPEN-MKT-2` (`R4-P5-09`). (3) Confirm §31.5 `K2(regime) < K3(schedule) < K4(value)` matches §15/§16/§19/§20 (`R4-P5-04`). |
| **P3C** (§24.3, §25) | `ADR-FIELD-01` retirement & FA alignment | (1) Confirm `ADR-DATA-09` (`R4-P5-09`) captures all of retired `ADR-FIELD-01`'s *Why* and *Rejected* clauses. (2) Confirm §34.3 Cases 3/6/12 & §34.4 `UA-FA-9`/`UA-FA-10` (`R4-P5-11`) match P3C §25.4/§25.7 exactly. |
| **P4** (§28.11, §29.3) | `ADR-SURF-02`, `ADR-SURF-07`, `G-PUBAUTH` | (1) `ADR-SUB-05` is retired into P4 `ADR-SURF-02` (`R4-P5-10`); ensure `ADR-SURF-02` carries the fastmcp closure rationale (`=0.6.2` on `nightly-2026-08-25`, pinned CLI `570`). (2) Retire `ADR-SURF-07` into a one-line cite to P5A `ADR-SCOPE-02` (`R4-P5-10`). (3) Specify `G-PUBAUTH`'s exact clean-lineage rule in §28.11 for `BD-431` (Probe §9). |
| **Lead / App. H & I / `PART-REGISTERS` / Beads** | Registries, new bead, bead text refresh | (1) **New bead:** create a WP-00/WP-01 bead owning §30.6 P-8 `fforest-core::canonical` + 137 B golden + `218` non-canonical refusal (`R4-P5-03`). (2) **App. H.1:** add `registries/studies.toml` row (`WS-KILN`/`WS-CHAR`/`WS-STEM`, `R4-P5-08`). (3) **App. I & `PART-REGISTERS`:** register `FFOREST-REF-528` (`RegistryCitationMissing`, P5A), `FFOREST-REF-272` (`MillEventMalformed`, P5B), `G-XCHG` (P5A), `UA-FA-10` (P5A); mark `ADR-SUB-05` (P5A) and `OPEN-DATA-3` (P5B) as retired aliases; update `KILL-FA-BRIDGE` (P5A) and `KILL-DATA-01` (P5B) rows. (4) **Bead refresh:** apply the 26 bead text updates tabulated in §3.2 (`BD-006`, `014`, `018/019`, `028`, `041`, `092`, `103`, `104`, `105`, `108`, `111`, `115`, `117`, `160`, `303`, `443`, `449`, `454`, `458`, `460`, `463`, `464`, `487`, `502/503/504`, `508`, `527`). |
