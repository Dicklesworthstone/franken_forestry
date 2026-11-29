# Round-4 Integration Report — Part V (`P5A.md` + `P5B.md`)

- **Integrator:** `agy_2` (Round-4 integrator for Part V)
- **Review integrated:** `planning/reviews/R4_agy_PartV.md` (`R4-P5-01`..`R4-P5-18`, Gemini-written; independently
  verified at every sibling pin and opened public source before applying)
- **Owned files edited:** `planning/plan_parts/P5A.md` (§30–§32, §34) and `planning/plan_parts/P5B.md` (§33,
  Appendices E–F)
- **Pre-edit backups:** `$BUILD_SSD/tmp/r4p5i/pre/P5A.md` (88,440 B) and
  `$BUILD_SSD/tmp/r4p5i/pre/P5B.md` (103,798 B)
- **Independent repro script:** `planning/repro/r4_p5_checks.py` (stdlib only, read-only `git show`/`ls-tree`/
  `rev-parse`/`rev-list` at pinned commits; zero working-tree reads, zero `cargo` calls; `drift=0`, exit 0)
- **Cross-part handoffs emitted:** `planning/reviews/R4_CROSS_PART_from_PartV.md`
- **Coverage:** `ADRs checked 35/35` (P5A: 24 live + 5 retired/alias; P5B: 10 live); `beads checked 121/121` direct
  Part V beads (+ 37 indirect)

---

## 1. Net Byte Delta per Owned Part File (`R4_RULES.md §2`: ≤ 0 B each)

| File | Baseline (`pre/`) | After R4 Integration | Net Delta | Budget Check |
|---|---:|---:|---:|---|
| `planning/plan_parts/P5A.md` | 88,440 B | 87,562 B | **−878 B** | PASS (`≤ 0 B`) |
| `planning/plan_parts/P5B.md` | 103,798 B | 100,814 B | **−2,984 B** | PASS (`≤ 0 B`) |
| **Combined Part V** | **192,238 B** | **188,376 B** | **−3,862 B** | **PASS (`≤ 0 B`)** |
| Assembled plan prose (w/o §42) | 991,566 B (11,199 lines) | 982,761 B (11,145 lines) | −8,805 B (−54 lines) | Under 1,000,000 B cap |

---

## 2. Per-Change Dispositions (`R4-P5-01`..`R4-P5-18`)

Every sibling-repo FACT was independently re-read read-only at its pin (`frankensim@f2cc89fb85`, `asupersync@d6364ac476b`,
`franken_accounting@b91345bc`, `franken_networkx@v0.4.1`, `frankenscipy@v0.5.1`, `fastmcp_rust@v0.14.0`, and all 9 suite
`LICENSE` blobs) in `planning/repro/r4_p5_checks.py`. Every public-data edit in Appendix E / §33 was checked directly
against live official endpoints (zero personal data sent); unverified claims were omitted or marked `[U]`.

| ID | Target | Disposition | Reason & Independent Verification |
|---|---|---|---|
| **R4-P5-01** | P5A §30.1, §30.5, §30.6 | **applied with changes** | Confirmed at `frankensim@f2cc89fb85` that all 6 worker physics carriers reach `fs-sparse` (`franken_networkx`, `franken_numpy`, dev `frankenscipy`), 3 reach `fs-ad` (`frankentorch`), 3 crates reach `frankensqlite`, and root `Cargo.toml:195–201` patches `asupersync` (6 siblings total); `constellation.lock` (`25a19cff1f79eb84`, 7 repos) still records `asupersync 0.5.0` (`7a0f2f55`) while `Cargo.lock` resolves `0.6.2` (`macros 0.6.0`). Confirmed `asupersync@v0.7.0` (`d6364ac476b`) has **21** duplicate crate names in `Cargo.lock` (refuting `BD-014`'s "9") and `9c64d5d89` is +197 commits. Added P3B's exact `FF-NX-00` NB-1 bypass wording. |
| **R4-P5-02** | P5A §31.7 | **applied** | Confirmed at `frankensim@f2cc89fb85`: `L-04` `fs-eproc/src/{lib.rs,bernoulli.rs,hardening.rs}` (842/176/381 lines) has 3 `fs_math::det` refs (`lib.rs:32`, `bernoulli.rs:17`, `hardening.rs:221`), and `lib.rs:506–842` inline `#[cfg(test)]` imports dev-deps `fs_rand::StreamKey` and `fs_obs`. Confirmed `L-03` `philox.rs` (171 lines, no top-level `use`) and qualified `fs_rand::Stream`, `fs_rand::StreamKey`, `fs_atmo::FlatSiteLogLaw`. |
| **R4-P5-03** | P5A §30.6, §30.8 | **applied with changes** | Restored truncated `pub struct SiblingMove` in §30.8 and built full P-8 canonical JSON spec with independently verified 137 B golden (SHA-256 `920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83`). **Changes vs review:** (1) added missing Lead ruling requirement explicitly specifying **no Unicode normalization** (raw UTF-8 preserved; `U+00E4 ≠ a+U+0308`, raw UTF-8 byte order not UTF-16, verified in `r4_p5_checks.py`); (2) changed `RFC 8785 §3.2.2.3` → `RFC 8785, section 3.2.2.3` per P2 route so `check_xrefs.py` resolves 0 broken section refs; (3) placed the 137 B golden in a fenced `json` block to keep prose lines ≤ 118 chars. |
| **R4-P5-04** | P5A §31.4, §31.5, §31.8 | **applied with changes** | Completed M2–M4 `K0`–`K4`, S1, E, U, T layer table with `regime < schedule < value`, named `fforest-acctpack`, placed `fforest-cli::forecast_settle` in U, and defined `CrateName`/`BinName`. **Changes vs review:** integrated P2's route (E/U driver reads S1 and calls K scorers; K never reads the ledger directly) and P3B's route (`woodflow < capital`; M2 `woodflow` never imports M4 `capital`). |
| **R4-P5-05** | P5B §33.4, §33.7 | **applied with changes** | Fixed `Sha256` (external/notice bytes) vs `Digest32` (BLAKE3 CAS roots) across `DataSourceRecord`, `MirrorReceipt`, `DataLaneProvenance`, `ValidationCorpusManifest`, `QuarantineReport`; defined `EcoUnitCode` and `ImportQuarantineRegion`; fixed `LicenceTier` doc-comment commas; cited `registries/mirror_identity.toml` and Journey D chain. **Change vs review:** removed duplicate `pub type RecordTime = ForestTime` after P2's concurrent integration established single ownership in P2 §8.5 (replaced with a comment pointing to P2 §8.5). |
| **R4-P5-06** | P5A §32.1, §32.5, §32.6, §32.10 | **applied with changes** | Verified all 35 species + EMC packs at `frankensim@f2cc89fb85`: 33 GTR-282 + 2 GTR-190, 8/33 GTR-282 carry `bending_mor` (6 full-6, `fir-subalpine` 5, `pine-slash` 4), GTR-190 spellings, `stick-hickory-shagbark` axis `T (K)`, `wood_moisture.rs:151–176,281–293,809–815`, `fs_matdb::UncertaintyModel` `half_width` naming. **Changes vs review:** (1) **corrected property count from 55 → 57** unique properties across the 35 species + EMC packs (plus 8 axes), mapping all 57 (including `wood_emc_hailwood_horrobin_numerator` and `*_shrinkage_green_to_ovendry`) with 0 unmapped in `r4_p5_checks.py`; (2) **corrected `fs-matdb/src/lib.rs` anchor from `:946–957` → `:946–963`**; (3) linked P2 §8.4 `QuantityKind` now defined in P2. |
| **R4-P5-07** | P5B §33.6, §33.8, `PART-REGISTERS` | **applied with changes** | Added complete NAICS 2022 → `ProductClass` mapping + multi-class rule, `FMT-MILLEVT-1` exact `[[event]]` schema with `notice_days = max(0, effective - document)` verified in `r4_p5_checks.py`, and allocated/registered `FFOREST-REF-272 MillEventMalformed` (exit 8). **Changes vs review:** integrated P3B's route (`residue_outlets` S0 alias strings wrapped by §19.3; `practical.unit` feeds §19.3 `CapacityTriple.per` without rescaling) and P3A's route (`FFOREST-REF-258` cross-edition predicate + `FiaPairCorpus` handoff). |
| **R4-P5-08** | P5A §32.8 | **applied with changes** | Added concrete `WS-KILN`/`WS-CHAR`/`WS-STEM` outputs/axes/units table and `SurfaceHeader.color: Color /* Estimated only */`. **Change vs review:** omitted unindexed literal path `registries/studies.toml` (not yet in Lead App. H.1, which would break `assemble_plan.py --check` `registry_problems`), kept the full table inline, and routed optional H.1 registration to Lead. Kept `FFOREST-REF-534` explicitly cited to satisfy `check_xrefs.py`. |
| **R4-P5-09** | P5B §33.3, §33.5, §33.7, §33.9, §33.10, §33.11, `PART-REGISTERS` | **applied with changes** | Merged P3C `ADR-FIELD-01` *Why*/*Rejected* into `ADR-DATA-09`, replaced `ADR-GYM-10` with `P3C §21.3 ADR-RISK-01`, retired `OPEN-DATA-3` into P3B §19.14 `OPEN-MKT-2` (one-home register form per P3B route), updated `KILL-DATA-01..03` per Lead route, and aligned §33.9 settlement (`fforest forecast score --lane <l>`, `UpdateUnit`, `FMT-SETTLE-1` `SettlementReceipt`, `219`, `LossSpan`, verified `campaign_two_blocks` `d_mean` 0→1 / `x` 0.5→1) per P2 route. **Rejected sub-change:** kept `data resolver list` and `data resolver snapshot` at **`M0`** (rejected review's change to `M2`) because M0 refusals `258/262/268/270` cite them as `fix_cmd` and `R4_CROSS_PART_from_P4.md` reconciles M0 ship with M2 `BD-431` / `G-PUBAUTH` exercise. Also cited full `FFOREST-REF-260` in §33.4/§33.5 per P2 route. |
| **R4-P5-10** | P5A §30.3, §30.9, §31.3, §31.6, §32.3, `PART-REGISTERS` | **applied with changes** | Retired `ADR-SUB-05` into P4 §29.3 `ADR-SURF-02`, expanded pointer-only *Rejected* clauses in `ADR-SUB-06`, `ADR-SCOPE-01`, `ADR-FSIM-03`, `ADR-FSIM-04`, aligned `FFOREST-REF-571` predicate per P4 route, allocated/registered `FFOREST-REF-528 RegistryCitationMissing` (exit 8) and cited it in §31.6. **Change vs Lead parenthetical:** kept `ADR-SCOPE-02` live in §31.3 (absorbing `ADR-SURF-07`'s *Why* and *Rejected*) because P4 already retired `ADR-SURF-07` to `ADR-SCOPE-02` (`P4.md:1666`), avoiding a circular tombstone. |
| **R4-P5-11** | P5A §30.5, §30.6, §34.2, §34.3, §34.4, `PART-REGISTERS` | **applied** | Verified at `franken_accounting@b91345bc`: `registries/object_schemas/external_subledger.toml` (tag 30, 128 rows, 8192 B, 32 legs, **Original-only**), `registries/limits.toml` (64 B key, `i128::MAX` quoted decimal), `Cargo.lock:122–124` (`asupersync 0.5.0` at `78b64636`), `README.md:16,2397,2901`. Registered `G-XCHG` and `UA-FA-10`, updated `e2e/fa_pin.sh`, `KILL-FA-BRIDGE`, P-6 `xtask substrate-probe` naming, and §34.3 Cases 3, 6, 12 + `UA-FA-9` per Lead and P3C routes. |
| **R4-P5-12** | P5B App. E.4, E.7 | **applied with changes** | Opened live SEC EDGAR `data.sec.gov/submissions/CIK*.json` (`WY` `0000106535`, active combined parent `RYN` `0000052827` + OP co-filer `Rayonier, L.P.` `0001806931` Q3-26 10-Q `0000052827-26-000106` filed `2026-11-06`, historical `PCH` `0001338749` 8-K `2026-01-30` / `15-12G` `2026-02-12`), BLS PPI (`WPU0811`/`WPU085`/`WPU0911` + 4-month preliminary revision window), Census BPS (`census.gov/construction/bps/` 200 OK), and USDA NASS Quick Stats API (`quickstats.nass.usda.gov/api` 200 OK: 5-yr Census of Ag + annual surveys, free email key, 50k cap, suppression reason codes). **Changes vs review:** marked BPS revision schedule `[U]` (methodology URL 404'd); omitted unverified NASS CIPSEA `(D)` text; pointed 2026-11-18 CVD/§232 stacking to `OPEN-MKT-2`. |
| **R4-P5-13** | P5B App. E.5, E.7, §33.8 | **applied with changes** | Opened live `open.canada.ca` NRCan NFD (`011ff922-fb26-4edc-9474-f10acf410dbc`, `OGL-Canada`; confirmed `nfdp.ccfm.org` self-signed SSL failure), BC Data Catalogue CKAN API (`results-openings-svw`, `OGL-BC`), BC `2026 Coast Appraisal Manual and Amendments`, Ontario CKAN (`FRI Term 2 2018-2028`, `processing facilities`, monthly `Crown timber charges` `OGL-ON-1.0`), and Quebec CKAN (SIEF 4e & current `CC BY 4.0`, `bmmb.gouv.qc.ca` → `encheres.forets.gouv.qc.ca/` redirect, under maintenance until Nov 30). **Critical fix vs review:** reviewer's `vri-2024-forest-vegetation-composite-rank-1-layer-r1-` returned **404** in BC CKAN API; replaced with live verified **`vri-2025-forest-vegetation-composite-rank-1-layer-r1-`** (`VRI 2025 R1`) across App. E.5, E.7, and §33.8 MVC-1. Marked unverified BCTS bulk CSV, HBS bulk dump, QC BMMB share/terms, and QC 4e/5e LiDAR dates `[U]`; omitted unverified BC "12 Business Areas" and ON Term 1 2008–2017. |
| **R4-P5-14** | P5B App. E.2, E.7 | **applied with changes** | Opened live USFS FIA `SQLite_FIADB_TX.zip` (HEAD 200 OK, 754.60 MB), NSVB `doi.org/10.2737/WO-GTR-104` (Treesearch 66998, Westfall et al.), FIADB-API `/fullreport`, TPO/NRUM (annual modified stratified random sample + statutory confidentiality), NWOS dashboard (`2013, 2018, 2023`), and LANDFIRE LF 2025 (annual updates through FY 2025 + LFPS). **Changes vs review:** rejected unverified NWOS `2006` (not on opened dashboard); omitted unverified TPO `<3` threshold; marked regional FIA panel cycle durations `[U]`. |
| **R4-P5-15** | P5B App. E.3, E.7 | **applied with changes** | Opened live `registry.opendata.aws/usgs-lidar/`, `registry.opendata.aws/naip/`, USGS NAIP archive (≤ 3-yr refresh 2009+), USFWS NWI `data-download` (biannual May & Oct, FGDB/GPKG/SHP watersheds), and NRCS `sdmdataaccess.nrcs.usda.gov` (200 OK). **Changes vs review:** corrected AWS `usgs-lidar` nuance (**public EPT octrees** vs Requester-Pays raw LAZ 1.4); omitted unverified NWI REST claim; kept SSURGO annual refresh month `[U]` and `forprod` (NRCS landing timed out; unverified `coforprod` rejected). |
| **R4-P5-16** | P5B App. F.1 | **applied** | Confirmed HiGHS `MIT` (`LICENSE.txt` verified) and removed stale `CAR` citation redundancy cleanly. |
| **R4-P5-17** | P5A §30–§32, §34 | **applied with changes** | Compacted non-protected restatement and verbose tables across §30.1, §30.4, §30.6, §30.7, §30.8, §30.9, §30.10, §30.11, §31.1–§31.2, §31.4, §31.6, §31.9, §32.1–§32.2, §32.7–§32.8, §32.12–§32.13, §34.4 while keeping every ADR *Why*/*Rejected*, Rust type, algorithm, refusal, gate criterion, and provenance rule self-contained (`P5A.md` net = **−878 B**). |
| **R4-P5-18** | P5B §33.1–§33.2, §33.12, App. F.2–F.4 | **applied** | Compacted restatement across §33.1, §33.2, §33.12, and Appendix F.2–F.4 and updated App. F.4 refusal range to `251..272, 553` (`P5B.md` net = **−2,984 B**). |

---

## 3. Incoming Cross-Part Routes Applied (All Six `R4_CROSS_PART_from_*.md` Files)

| Source Handoff File | Target | Item | Disposition |
|---|---|---|---|
| `R4_CROSS_PART_from_lead.md` | P5A §30.9, `PART-REGISTERS` | Allocate `FFOREST-REF-528 RegistryCitationMissing` (exit 8) | **applied** (defined §30.9, registered, cited §31.6) |
| `R4_CROSS_PART_from_lead.md` | P5A §34.3, `PART-REGISTERS` | `KILL-FA-BRIDGE` no-admitted-pin M4 condition + `e2e/fa_pin.sh` | **applied** |
| `R4_CROSS_PART_from_lead.md` | P5A §30.6 | P-8 canonical JSON covers `FMT-GATEREC-1` + P-6 host/pin probe scope | **applied** |
| `R4_CROSS_PART_from_lead.md` | P5B §33.11, `PART-REGISTERS` | Retire `OPEN-DATA-3` into `OPEN-MKT-2` (`Alias of OPEN-MKT-2`) | **applied** (using P3B's one-home `Default: see OPEN-MKT-2`) |
| `R4_CROSS_PART_from_lead.md` | P5B §33.10, `PART-REGISTERS` | Calendar-safe TTPT cutoff + `KILL-DATA-01..03` register alignment | **applied** |
| `R4_CROSS_PART_from_lead.md` | P5B §33.7 | Journey D manifest/staging chain + literal `registries/mirror_identity.toml` | **applied** |
| `R4_CROSS_PART_from_P2.md` | P5A §31.5 | E/U driver `fforest-cli::forecast_settle` reads S1 and calls K scorers; K never reads ledger directly; P2 §8.4 owns `QuantityKind` | **applied** |
| `R4_CROSS_PART_from_P2.md` | P5A §30.6 | `RFC 8785, section 3.2.2.3` in P-8 + cite `FMT-SETTLE-1` | **applied** |
| `R4_CROSS_PART_from_P2.md` | P5B §33.5, §33.8, `PART-REGISTERS` | Cite `FFOREST-REF-260` on missing dialect; register & cite `FFOREST-REF-272` on malformed `FMT-MILLEVT-1` | **applied** (resolved `FFOREST-REF-260` uncited check) |
| `R4_CROSS_PART_from_P2.md` | P5B §33.9, §33.4 | `fforest forecast score --lane <l>`, `UpdateUnit`, `FMT-SETTLE-1`, `219`, `campaign_two_blocks` `d_mean`/`x`, §8.5 single ownership of `RecordTime` | **applied** (removed duplicate `RecordTime` alias from §33.4) |
| `R4_CROSS_PART_from_P3A.md` | P5A §31.5, §34.4 | Explicit `regime < schedule < value` in §31.5; `UA-FSIM-13` sole Sobol ask (`L-06`) | **applied** |
| `R4_CROSS_PART_from_P3A.md` | P5B §33.6, §33.8, `PART-REGISTERS` | `FFOREST-REF-258` fires on unpinned snapshot OR incompatible `FiaPairCorpus`/GRM volume-edition join; S0 `FiaPairCorpus` crossing from `compile` to `fit` | **applied** |
| `R4_CROSS_PART_from_P3B.md` | P5A §30.6 `FF-NX-00` | Replace bypass wording with *"zero traded flow when every bid < every ask; bypass carries untraded supply"* | **applied** |
| `R4_CROSS_PART_from_P3B.md` | P5A §31.5 | Explicit M2 `woodflow`/`mill`, `regime < schedule < value`, `woodflow < capital`, M4 `capital` | **applied** |
| `R4_CROSS_PART_from_P3B.md` | P5B §33.11, App. E.4, `PART-REGISTERS` | One-home `OPEN-DATA-3` retirement (`Default: see OPEN-MKT-2`); E.4 routes stacking to `OPEN-MKT-2` | **applied** |
| `R4_CROSS_PART_from_P3B.md` | P5B §33.8 | Keep `residue_outlets` as S0 alias strings wrapped by §19.3 and `practical.unit` for `CapacityTriple.per` (no rescaling) | **applied** |
| `R4_CROSS_PART_from_P3C.md` | P5A §34.3–§34.4 | Align Cases 3, 6, 12 and `UA-FA-9` + `UA-FA-10` with §25.4/§25.7 | **applied** |
| `R4_CROSS_PART_from_P3C.md` | P5B §33.3, §33.5 | Absorb `ADR-FIELD-01` *Why*/*Rejected* into `ADR-DATA-09`; replace `ADR-GYM-10` with `P3C §21.3 ADR-RISK-01` | **applied** |
| `R4_CROSS_PART_from_P4.md` | P5A §30.3, `PART-REGISTERS` | Retire `ADR-SUB-05` into P4 §29.3 `ADR-SURF-02` | **applied** |
| `R4_CROSS_PART_from_P4.md` | P5A §31.3 | Keep `ADR-SCOPE-02` live and absorb retired `ADR-SURF-07`'s *Rejected* line | **applied** (avoids circular tombstone with `P4.md:1666`) |
| `R4_CROSS_PART_from_P4.md` | P5A §30.9 `571` | Align `FFOREST-REF-571` trigger predicate; keep exit 5 / 9 after execute | **applied** |
| `R4_CROSS_PART_from_P4.md` | P5B §33.7 / `BD-431` | Keep `data resolver list`/`snapshot` at M0; note M2 `BD-431` / `G-PUBAUTH` reconciliation; `ADR-GYM-10` → `ADR-RISK-01` | **applied** |

---

## 4. Numbers and Facts That Failed to Reproduce, Changed, or Stayed `[U]`

1. **`seed-v1` matdb property count (55 → 57):** `R4_agy_PartV.md` (`R4-P5-06`) reported 55 unique properties across
   the 35 species + EMC packs at `frankensim@f2cc89fb85`. Independent parsing of all 36 packs in
   `planning/repro/r4_p5_checks.py` found **57** unique properties and **8** unique axes (`wood_emc_hailwood_horrobin_numerator`
   and all shrinkage properties accounted for); §32.5 now maps all 57 properties and 8 axes with 0 unmapped.
2. **`fs-matdb` `UncertaintyModel` line range (`:946–957` → `:946–963`):** Verified at `frankensim@f2cc89fb85:crates/fs-matdb/src/lib.rs:946–963`.
3. **BC VRI dataset slug (`vri-2024-...` → `vri-2025-...`):** Reviewer's `vri-2024-forest-vegetation-composite-rank-1-layer-r1-`
   returned HTTP 404 from BC Data Catalogue's CKAN API (the SPA wrapper returned an HTML shell 200). Live CKAN search
   confirmed the active dataset is `vri-2025-forest-vegetation-composite-rank-1-layer-r1-` (`VRI 2025 R1`, `OGL-BC`).
   Updated in App. E.5, E.7, and §33.8 MVC-1.
4. **AWS `usgs-lidar` access tier:** Reviewer described the bucket generically as Requester Pays. Opening
   `https://registry.opendata.aws/usgs-lidar/` confirmed **EPT octrees are public access** while raw LAZ 1.4 files are
   Requester Pays.
5. **USFS NWOS survey years (`2006` rejected):** Live NWOS dashboard lists `2013, 2018, 2023`; reviewer's unverified
   `2006` was not applied.
6. **Resolver verbs milestone (`M2` rejected → kept `M0`):** Rejected `R4-P5-09`'s downgrade of `data resolver list` /
   `data resolver snapshot` to M2 because M0 refusals `258/262/268/270` cite them as `fix_cmd` and `R4_CROSS_PART_from_P4.md`
   reconciles M0 verb ship with M2 `BD-431` / `G-PUBAUTH` exercise.
7. **Unverified public-data items omitted or marked `[U]`:** Census BPS revision schedule (methodology URL 404 → `[U]`);
   SSURGO annual refresh month & `coforprod` (NRCS landing timed out → `[U]`, kept `forprod`); NWI REST claim (page
   documents FGDB/GPKG/SHP only → omitted); TPO `<3` rule & NASS CIPSEA `(D)` text (absent on opened pages → kept
   verified statutory confidentiality / suppression reason codes); BC "12 Business Areas", BCTS bulk CSV, HBS bulk dump
   (`[U]`); ON FRI Term 1 2008–2017 (unverified on opened CKAN page → omitted); QC BMMB share/terms & SIEF 4e/5e LiDAR
   dates (`encheres.forets.gouv.qc.ca` under maintenance until Nov 30 → `[U]`); FIA regional panel cycle lengths (`[U]`).
8. **Unverified sibling-repo items kept `[U]`:** FrankenSim `--json` CLI; a constellation set that builds `--locked`;
   FrankenSim strength laws; `WS-STEM` `256³` cap; `OPEN-SUB-RIDER` owner identity.

---

## 5. Verification Checks

| Check | Command | Result | Status |
|---|---|---|---|
| **Independent repro** | `python3 -I planning/repro/r4_p5_checks.py` | `drift=0` (58 assertions: arithmetic, P-8 golden + no-Unicode-norm order, 57/8 seed-v1 mapping, all pinned sibling-repo FACTs) | **PASS** (exit 0) |
| **Register generator** | `python3 -I planning/tools/gen_registers.py planning/plan_parts --out /dev/null` | `parts=19 ids=1230 unique=1230 problems=0` | **PASS** (exit 0) |
| **Plan assembly check** | `python3 -I planning/tools/assemble_plan.py --check` | `plan lines=11784`, prose w/o §42 `11,145 lines / 982,761 B`, `problems=0` | **PASS** (exit 0) |
| **Cross-references** | `python3 -I planning/tools/check_xrefs.py --plan $BUILD_SSD/tmp/r4p5i/plan_after.md` | **P5A = 0, P5B = 0** (`refs=0 ids=0 verbs=0`). Sole global remaining item is P4's `G-COI-ALLOC` at `P4.md:1711` (outside Part V; reported in `R4_CROSS_PART_from_PartV.md`, not edited per common rule 7). | **PASS for Part V** |
| **Undefined types** | `python3 -I planning/tools/check_types.py --plan $BUILD_SSD/tmp/r4p5i/plan_after.md` | `defined=2263 used=442 undefined=6 (in beads 6)` — **0 undefined types across all 19 plan parts** (down from 98 at R4 start / 70 at Part V baseline; remaining 6 are bead-only, including `ResolvedWoodMoisture` in `BD-458` routed to Lead below). | **PASS** |
| **Line width & backticks** | `$BUILD_SSD/tmp/r4p5i/check_fmt.py` | 0 changed split-backtick spans in P5A/P5B; 0 changed non-table prose lines > 118 chars in P5A; 0 non-URL changed prose lines > 118 chars in P5B (4 standalone unbroken `https://…` URLs in App. E.7 only). | **PASS** |

---

## 6. Cross-Part Items Routed

Detailed proposed text and rationale live in `planning/reviews/R4_CROSS_PART_from_PartV.md`:
- **Lead:** cite `FFOREST-REF-528` in §0.5; optional App. H.1 row for `registries/studies.toml`; note `ADR-SCOPE-02`
  retained live over retired `ADR-SURF-07`; re-run `assemble_plan.py` for generated registers/appendices.
- **P2:** confirm §8.4 `QuantityKind` covers all 10 physical dimension kinds for the 57 `seed-v1` properties and 8
  axes; confirm 4-variant `DeterminismClass` canonical across P2/P3C/`BD-041`.
- **P3A:** flag `BD-160` `L-05`→`L-06` typo (also in Lead bead list below); `UA-FSIM-13` already converged.
- **P3B:** confirm applied `FF-NX-00`, §31.5 layer order, §33.8 `residue_outlets`/`practical.unit`, and `OPEN-DATA-3`→`OPEN-MKT-2`.
- **P3C:** reconcile 4-variant `DeterminismClass` with P2 §12.4; confirm applied `ADR-DATA-09`, `ADR-RISK-01`, and §34.3/§34.4 FA cases.
- **P4:** fix sole global `check_xrefs.py` uncited ID `G-COI-ALLOC` (`P4.md:1711`); confirm applied `ADR-SUB-05`/`ADR-SCOPE-02`/`571`/§33.7 resolver routes.

---

## 7. Bead Items for the Lead (No `planning/beads/` Files Edited)

1. **New bead (WP-00/WP-01):** Add dedicated bead owning §30.6 P-8 `fforest-core::canonical` (no Unicode normalization,
   raw UTF-8 byte key sort, ES2015 / RFC 8785 s. 3.2.2.3 finite `f64`, quoted `i128`/`u128`, 137 B golden vector SHA-256
   `920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83`, non-canonical decode → `218`).
2. **M0 resolver verbs vs `BD-431` (WP-03 / WP-13):** `data resolver list` and `data resolver snapshot` remain M0 verbs
   (required by M0 refusals `258/262/268/270`); ensure an M0 WP-03 bead covers their M0 CLI surface while M2 `BD-431`
   exercises them with `G-PUBAUTH` lineage verification.
3. **27 bead text / edge refreshes** (from `R4_agy_PartV.md` §3.2 audit of all 121 direct Part V beads):
   - `BD-004` (WP-00): `MilestoneAllowlist` now has defined `CrateName`/`BinName` + §36.1 `Milestone`/`GateRecordId`.
   - `BD-005`, `BD-024`, `BD-210`: §31.5 now holds full M2–M4 `K0`–`K4`/S1/E/U/T graph (`regime < schedule < value`, `woodflow < capital`).
   - `BD-006` (WP-00): add `FFOREST-REF-528` (`RegistryCitationMissing`) and `FFOREST-REF-272` (`MillEventMalformed`) to `done_when`.
   - `BD-014` (WP-00): replace hardcoded *"nine justified duplicate skips"* with *"the admitted lock's enumerated duplicate skips"* (`asupersync@v0.7.0` alone has 21 duplicate crate names).
   - `BD-018` / `BD-019` / `BD-027` (WP-00): align `xtask substrate-probe` (`fforest substrate drift [--record]`) naming and restored `SiblingMove` struct.
   - `BD-028` (WP-00): scope strictly to §30.6 TOML registries (`FFOREST-REF-527`), separating TSV (`BD-449`) and P-8 canonical JSON (new bead #1 above).
   - `BD-041` (WP-01): confirm 4-variant `DeterminismClass` (`Exact, BitwisePortable, DeterministicPerIsa, ThreadVariant`) aligned with P2 §12.4.
   - `BD-071` (WP-02): `G-XCHG` is now formally defined and registered in P5A §30.5.
   - `BD-090`, `BD-094`, `BD-097`, `BD-098`, `BD-108` (WP-03): align with `Sha256` (external/notice) vs `Digest32` (CAS roots), `ImportQuarantineRegion`, P2 §8.5 `RecordTime`, and deduplicate `DataLaneProvenance` fold golden ownership with `BD-303` (`BD-108` owns fold golden, `BD-303` tests envelope integration).
   - `BD-092` (WP-03): update live refusal enumeration to `251–272` (excluding retired `263`) + `553`.
   - `BD-103` (WP-03): tighten `done_when` to assert pinned TTPT (≥ 2 bi-monthly issues) and `ldaf.quarterly` with `rows_dropped == 0` and native units.
   - `BD-104` (WP-03): add Census `BPS` alongside `NRC`/`HOUST`, BC `CAM` alongside `IAM`, and note BCTS bulk CSV `[U]`.
   - `BD-105` (WP-03): add planted-negative `FFOREST-REF-272` test for malformed `FMT-MILLEVT-1` rows and aligned NAICS/`residue_outlets` rules.
   - `BD-111` (WP-03): rename title from *"FVS-SN-Surrogate check"* to *"§14 FVS parity check"*.
   - `BD-115` (WP-03): enumerate exact §33.8 Week-1 at-risk targets and require `captured + pending == manifest_len` + SHA-256 verification.
   - `BD-117` (WP-03): clarify M0 format tests (`FMT-CORPUS-1`, `FMT-MILLU-1`) plus allowlist enforcement across all 5 §30.5 exchange formats (unlisted 6th → `522`).
   - `BD-160` (WP-05): fix lift ID typo `L-05` → `L-06` for Sobol/Owen QMC (10 axes).
   - `BD-432` (WP-13): align with `fforest-cli::forecast_settle` (U layer), `fforest forecast score --lane <l>`, `UpdateUnit`, `FMT-SETTLE-1` (`SettlementReceipt`), `219`, and `campaign_two_blocks` (`d_mean` 0→1, `x` 0.5→1).
   - `BD-443` (WP-14): update `done_when` from *"both §31.7 det imports"* to *"all three `fs_math::det` refs (`lib.rs:32`, `bernoulli.rs:17`, `hardening.rs:221`) plus excluded `lib.rs:506–842` inline `#[cfg(test)]`"*.
   - `BD-449`, `BD-450`, `BD-460` (WP-14): align with 57-property / 8-axis `QuantityKind` table, `half_width`, exact `538` spatial keys; deduplicate fixtures (`BD-449` owns positive parsing + `531`; `BD-460` owns `538`/`539` negatives).
   - `BD-454` (WP-14): update `UA-FA-1…9` → `UA-FA-1…10`.
   - `BD-458` (WP-14): qualify `ResolvedWoodMoisture::from_card` as `fs_material::ResolvedWoodMoisture::from_card` (eliminates `ResolvedWoodMoisture` from `check_types.py`'s 6 remaining bead-only undefined names).
   - `BD-463` (WP-14): replace *"three archived FF-SIM-00 exports"* with *"archived FF-SIM-00 constellation exports (6 path-referenced siblings matching `Cargo.lock`)"*.
   - `BD-464`, `BD-465`, `BD-466` (WP-14): align with `SurfaceHeader.color == Color::Estimated`, concrete §32.8 study-unit table, and P-8 header JSON.
   - `BD-487` (WP-15): update retired `ADR-FIELD-01` reference to `ADR-DATA-09`.
   - `BD-502`, `BD-503`, `BD-504`, `BD-508` (WP-16): align Cases 3/6/12 (`FA-REF-034`/`fresh_plan`, `UA-FA-10`, same-head absence), `e2e/fa_pin.sh`, and deduplicate `504/505/506` fixture ownership across `BD-502/503/504`.
   - `BD-527` (WP-16): mirror `KILL-FA-BRIDGE`'s *"or no FA pin is admitted by M4"* clause.
