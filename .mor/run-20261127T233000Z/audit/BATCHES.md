# Audit batches — run 20261127T233000Z

Normalizer output: `MOR_CLAIMS.jsonl` (project root), 104 records C001–C104, all `AUDIT_PENDING`.
The normalizer set no truth status. Every verdict belongs to the auditors.

| Assignment | Records | IDs |
|---|---|---|
| P00-BASELINE (baseline_claim_mapper) | 31 | C001–C031 |
| P01-FQ-value-levers (fermi_quantitative_operator) | 19 | C032–C050 |
| P02-SB-long-horizon-calibration (statistical_bayesian_operator) | 17 | C051–C067 |
| P03-ADV-gym-exploits (adversarial_counterexample_operator) | 22 | C068–C089 |
| BRENNER-ADJ (brenner_adjudication; source `planning/brenner/analyses/ADJ_lead_X1-X7.md`) | 15 | C090–C104 |

Types: deductive 57, observation 16, recommendation 11, question 6, design_option 6, value 3, forecast 3, causal 2.

## 0. Validator state (read before auditing)

`validate_mor_run.py --phase normalized` on the real project reports **98 errors and 9 warnings**.
- 3 errors come from MOR_CASE.md headings: `## Evidence Index` and `## Pivotal Unknowns` are missing.
  The case file has `## Evidence Index — Header (E001–E009)` plus Part A/B/C headings, and `## Pivotal Unknowns (neutral statement; no answer implied)`.
  The validator matches the exact heading text, so it finds 0 E### definitions.
- The other 95 errors are "unresolved evidence refs", one per record that carries refs. They follow from the heading problem.
- Proof that the ledger itself is clean: a scratch mirror differed from the project in two ways only. Its Pivotal Unknowns heading was shortened, and an `## Evidence Index` list of the 294 existing `| E### |` row ids was appended. On that mirror the validator gave **0 errors and 9 warnings**.
- The 9 warnings say "supported claim has no evidence_refs": C035, C042, C043, C047, C048, C055, C075, C094, C101. Each rests only on run-generated evidence that has no E-id yet (section 5).
- Fixing this is the lead's job: the normalizer may not edit MOR_CASE.md. One fix is to rename the two headings, or add an exact `## Evidence Index` section, then rerun the validator.

## 1. AUD01 — Substrate, closure, sibling code and governance (26)

C001 C002 C003 C004 C005 C006 C007 C008 C009 C010 C015 C022 C027 C028 C081 C082 C090 C091 C092 C093 C094 C095 C096 C097 C103 C104

Authors: P00 (C001–C028), P03 (C081–C082), BRENNER-ADJ (C090–C104).

All checks are focused executions against sibling repositories. Pin every read to a stated commit with `git -C <repo> show <rev>:<path>`. Do not edit sibling repositories. Run cargo only through rch, in a scratch crate under `$BUILD_SSD`.

- **C001 (FrankenSim pin):**
  - `git -C frankensim show f2cc89fb85:rust-toolchain.toml`
  - `git -C frankensim show f2cc89fb85:Cargo.lock | grep -n -A2 'name = "asupersync"'` (lines 117-119 and 169-170 per P00)
  - check crates.io for any published fs-* or frankensim crate
  - count the crates that depend on fs-qty via `cargo metadata` (58 per E146)
- **C002 (postures):**
  - read `franken_robotics/crates/frob-fsim/Cargo.toml` and `franken-stack.lock:13-31` at a69b9f1a
  - read robotics `DEPENDENCY_ADMISSION.md` (not read by P00)
  - count the lifts in `franken_mining/registries/lifts.toml` (14 per P00)
- **C003, C004, C090, C091 (asupersync identity):**
  - Mining HEAD moved during the run. The cited HEADs are: 5e95889e (MOR_CASE), 1019f552 and pin commit 021a58e6 (P00), 1ea859e7 (P03), ac1f7c06 (B1/X2). Re-read at one stated HEAD with `git -C franken_mining log --format='%h %cs' -- Cargo.toml`.
  - C004 countermodel: a scratch workspace with `fsqlite =0.5.1` + `asupersync =0.7.0`. Run `cargo metadata` and `cargo tree -i asupersync -e normal`; two package ids are expected.
  - C091: a scratch main workspace built from the B1 closure table (B1:276-282): fsci-* =0.5.1; franken-kernel, -evidence and -decision =0.7.0; asupersync =0.7.0 with default-features off; nightly-2026-08-31. Exactly one asupersync id is expected. Any second id refutes the claim.
  - C090: `git -C frankensqlite show HEAD:Cargo.toml | sed -n 211,218p`, the same at `v0.5.1`, and `git rev-list --count v0.5.1..HEAD` (543 claimed). Query the crates.io API for the fsqlite max_version (0.5.1 claimed).
- **C005, C006, C097 (geo I/O):**
  - rerun P00's Rust-source grep over the nine repos at stated HEADs
  - `sed -n 1,12p franken_mining/crates/fmine-io/src/las.rs`, plus `git log` for that file (2190524c claimed)
  - grep mining for tiff, shapefile, geopackage and wkt readers
  - C006/C097: a format census of the wedge region's sources. The allowlist question (P00 U7) is an owner answer, not an audit finding.
- **C007 (matdb):** rerun the matdb census by property and bundle class. Confirm there are no soil, fuel, allometry, biomass, bark or char-rate bundles.
- **C008:** `sed -n 233,265p frankensim/AGENTS.md`. Check the menu text and the fs-couple line counts.
- **C009, C010, C103 (FVS):**
  - re-fetch `license.txt` (ADJ X7 ruling 9 cites lines 3-20 at 5315d09e; it is the same document as P00-OBS-5, not independent)
  - re-fetch GitHub API `/languages` and `/contents` for /, sn, base and tests
  - build FVS from source on a lab host and run `tests/FVSsn`. This is not yet done by anyone and is load-bearing for C010, C011 and C103.
- **C015, C081, C082 (seal):**
  - `git -C franken_mining show 1ea859e7:crates/fmine-gen/src/{seal,harness,worlds,junior}.rs`, checking the cited lines
  - in an isolated scratch copy (never in the mining tree), a test crate that regenerates truth from `seed_root` through the pub API and compares `truth_commitment()`. Success confirms C081's reachability. Failure, with a reason, refutes it.
  - C015 and C082 are conditional on the unanswered threat model (C031).
- **C022 (reference class):**
  - mining crate inventory by plan phase at a stated HEAD (fmine-reserves and fmine-oracles absent)
  - `git -C frankensim log --numstat --since 2026-10-26 --until 2026-11-09 -- crates/fs-couple/src`
  - FrankenSim capability registry levels (none at L3+)
  - FA README status
- **C027:** re-read the FA units registry at 86f817fa (13 codes).
- **C028:** `rg -l 'VecEnv|StepView' franken_robotics --type rust` at a69b9f1a, and inspect frob-conformance beyond `guard.rs`.
- **C092, C093 (fsci-opt):**
  - `git -C frankenscipy show v0.5.1:crates/fsci-opt/src/lib.rs | grep -c mip_dual_bound` (0) and the same at HEAD (8)
  - `git -C frankenscipy tag --contains 66d59a2ee` (empty claimed)
  - read `linprog.rs` 200-220 and 765-785 at v0.5.1
  - C093 also needs HiGHS's licence checked for test-only Oracle use. Optionally, a dense-LP memory probe at 250 and 1,000 blocks.
- **C094:** `grep -n '^license' asupersync/Cargo.toml asupersync/franken_*/Cargo.toml frankensqlite/Cargo.toml frankensim/Cargo.toml`, then locate the rider text. The owner reading the rider is outside the audit.
- **C095, C096 (Landbase):**
  - rerun `planning/brenner/deliverables/scripts/b1_landbase_fermi.py` read-only, with `python3 -I` and output to scratch
  - recompute 10.4M ac at 10 m against 30 m (the normalizer got 48.4 GB and 5.38 GB at 5.75 rows/cell and 20 B/row)
  - test the normalizer's bounded defeater: boundary rows scale with perimeter, so the true 10 m/30 m ratio is below 9x
- **C104:** locate B5 GATE-FF-WEDGE-LOCK and BUDGET-AMEND-017. Mining's LOC-budget history is in E063–E065.

## 2. AUD02 — Value, economics, data sources and licences (22)

C011 C012 C017 C019 C020 C021 C023 C024 C025 C026 C029 C030 C032 C033 C034 C035 C036 C039 C040 C041 C044 C098

Authors: P00 (C011–C030), P01 (C032–C044), BRENNER-ADJ (C098).

- **C023, C024, C025 (value claims):**
  - Audit attribution only: whose value it is, and whether it is quoted correctly.
  - Sources: E002, E003, E181, E182, E061, E064, E138, E141, MOR_CASE:3 and :25-57.
  - No auditor can decide the owner's loss order or region preference. Those stay owner questions (P00 U4).
- **C032, C034, C035, C036, C039, C040, C041 (P01 models):**
  - `python3 -I repro/p01_levers.py` and `repro/p01_table.py`, diffed against the `.out.txt` files
  - recompute the report arithmetic in E207–E210
  - C032: confirm all 9 grid cells fall within 0.05 pp
- **C033, C034, C039, C040, C044 ([S] figures):**
  - P01's price and carbon inputs are search-engine summaries.
  - Fetch the UADA Q3-2026 stumpage report, Rayonier 2025 results, the 10-K Southern Timber acreage and silviculture capex (EDGAR), Fastmarkets and Sylvera carbon prices, and the UA Monticello Cut & Haul reports.
  - Hash each and propose it as evidence (section 5).
  - E204 limits the Rayonier denominator: >4M ac after the merger, so the 2025 EBITDA needs pre-merger acreage.
- **C098 (CAR v5.1):**
  - fetch the Reserve U.S. Forest Protocol page and the v5.1 PDF, and record URL + SHA-256
  - check the status of the Washington Ecology WAC 173-446 draft
  - Current support is a single adjudicator web search.
- **C011 (plantation growth-and-yield):** a literature search for a published loblolly plantation G&Y system with coefficients, fitting domain and licence terms. P00 did no search, and PTAEDA4's proprietary status is DIGEST-only.
- **C012, C019, C020, C021 (data sources):**
  - re-fetch the DIGEST-only rows: VRI, LidarBC and CWFIS licences, IDS coverage, the GHGRP subpart AA proposal, NHD retirement, the AIES/ASM comparability note, the LANDFIRE vintage
  - check TTPT and LDAF existence and cadence (E263, E289)
  - E258 and E263 were already partly contradicted by re-fetches
- **C017:** search for basket-level stumpage price-response estimates. P01's null list names Bhahurothu 2011 and Kim. A magnitude is not claimed.
- **C026, C029, C030:**
  - check the exclusions text (MOR_CASE:40-42, :56-57)
  - search for any free mill-level operating dataset (C029's reversal)
  - confirm the report citations are opaque tokens (MOR_CASE:469-470)

## 3. AUD03 — Statistics, resolution lanes, gym design and exploits (56)

C013 C014 C016 C018 C031 C037 C038 C042 C043 C045 C046 C047 C048 C049 C050 C051 C052 C053 C054 C055 C056 C057 C058 C059 C060 C061 C062 C063 C064 C065 C066 C067 C068 C069 C070 C071 C072 C073 C074 C075 C076 C077 C078 C079 C080 C083 C084 C085 C086 C087 C088 C089 C099 C100 C101 C102

Authors: P00, P01, P02, P03 and BRENNER-ADJ.

If two auditors are available, split the batch in two:
- **AUD03a, lanes and statistics (25):** C014 C038 C045 C046 C047 C050 C051–C067 C099 C100
- **AUD03b, gym and exploits (31):** C013 C016 C018 C031 C037 C042 C043 C048 C049 C068–C080 C083–C089 C101 C102

Re-executions: run each with `python3 -I` and diff against the saved outputs in `.mor/run-20261127T233000Z/repro/`.
- **P01 scripts:**
  - `p01_identify.py` (C038)
  - `p01_levers.py` section 3 (C037, C042, C043, C047)
  - `p01_compute.py`, plus a Rust micro-benchmark under rch on a less loaded host (C045, C046)
  - `p01_table.py` (C046–C049)
- **P02:**
  - `p02_power.py` (stdlib, fixed seeds), compared with `p02_power_final.out`. `p02_power.out` is a superseded run, kept and not cited.
  - Applies to C014, C054, C057, C059, C061–C063, C065, C066, C099 and C100.
- **P03:** `p03_toy1` … `p03_toy7`, mapped as follows:

  | Toy | Claims |
  |---|---|
  | toy1 | C016, C068, C069, C070 |
  | toy2 | C072, C073, C075 |
  | toy3 | C018, C037, C083 |
  | toy4 | C076, C077 |
  | toy5 | C078 |
  | toy6 | C079, C080 |
  | toy7 | C083, C084 |

Data checks: put downloads in a new empty directory and parse them with `python3 -I`.
- **C051–C057, C067 (Georgia FIA):**
  - `shasum -a 256 repro/dl_fia/GA_POP_EVAL.csv` should equal `f949456dee7868dc3ecfe51a7e77334894738a473cfd2330961daae66338f094` (the normalizer re-hashed it and it matches)
  - re-parse the lags, windows and MODIFIED_DATE
  - fetch `{ST}_POP_EVAL.csv` for 4–5 more Southern states (C052's reversal test)
  - count GA_PLOT rows by INVYR for 2016–2025 (C057, C067)
  - compare an archived and a current estimate for one pre-2023 EVALID (C055, C056)
- **C058, C059, C099, C100 (Southern prices):**
  - open one TTPT issue PDF to get the product-cell count and n per average (5 is assumed)
  - open the LDAF Q2 2026 PDF to check the reported 40%/53% suppression, accepted by ADJ as [U]
  - recheck posting dates
- **C060:** the MTBS `/data-availability` page and a listing of `cwfis.cfs.nrcan.gc.ca/downloads/nbac/` for 2024–2025 releases.
- **C062:** count the rows in the BCTS FY2026 Q3 report and in one WA DNR monthly results PDF. Sale counts are currently derived.
- **C070, C072, C073, C074 (FVS-SN):**
  - re-fetch `FVSsn_Overview.pdf`. P03 recorded only an abbreviated hash (`a1332f1c…a705e`), so record the full one.
  - check sections 3.5 and 5.0 and Tables 4.7.1.x
  - read the open-fvs SN site routine for SI clipping
  - check the multiplier keywords in the official keyword guide (C074's multipliers come from a slide deck)
- **Robotics plan (C082, C084, C085, C086):** read §23.16, §24.13 and §24.20 at a69b9f1a (lines 14097-14169).
- **Brenner analyses:**
  - C101: B5:324 and B3:353
  - C102: B6:548, B3 H-B3-G and ADJ X1 ruling 5
  - C013: the `franken_chemistry/planning/brenner/analyses/B3_gym.md:99` quote
- **C014:** check FIA design documents for panel fractions and cycle lengths (P00 did not).
- **Questions (C031, C050, C087, C089):**
  - check that each is well posed, pivotal and not already answered by case evidence
  - C031 is a threat-model question for the owner, and C015, C082 and C014's lane wording depend on it

## 4. Cross-cutting constraints for auditors

**Auditor independence.** An auditor must differ from every author of a record. Five records merge several passes, and the validator only checks the first author:

| Record | Sources |
|---|---|
| C014 | P00-C11 + P02-C10 |
| C016 | P00-C13 + P03-C01 |
| C018 | P00-C14 + P03-C09 |
| C037 | P01-C05 + P03-C08 |
| C052 | P02-C01 + P00-U5 |

**Shared independence groups.** These are one evidence path each, so do not count members as corroborating each other:

| Group | Members |
|---|---|
| p02-power-sim | C014 C054 C057 C059 C061 C062 C063 C065 C066 C099 C100 |
| r6-digest | C006 C011 C012 C014 C019 C020 C021 C025 C029 C057 C062 |
| p01-levers-sim | C032 C034–C037 C039 C040 C042 C043 C047 |
| p01-table-arith | C033 C040 C041 C046–C050 |
| p02-ga-pop-eval-csv | C051–C057 C067 |
| report-deep-research | C013 C016 C017 C018 C029 C030 C044 |
| sibling-lockfiles | C001 C003 C004 C090 C091 |
| fvs-github-license-and-api | C009 C010 C020 C103 |
| mining-seal-source | C015 C028 C081 C082 |
| fvs-sn-overview-pdf | C070 C072–C074 |
| p03-toy3-price-models | C018 C037 C083 |

- C099 restates P02's power numbers through the ADJ; it is not a second path.
- C095 and C049 share only the 449,651-cell unit conversion.

**Cross-batch support links.** Settle the supporting claim first, or coordinate with the other batch:

| Record (batch) | Supporting claims |
|---|---|
| C096 (AUD01) | C012 (AUD02) |
| C103 (AUD01) | C072, C073 (AUD03) |
| C104 (AUD01) | C023 (AUD02) |
| C029 (AUD02) | C014 (AUD03) |
| C040 (AUD02) | C037 (AUD03) |
| C018 (AUD03) | C017 (AUD02) |
| C042 (AUD03) | C035, C036 (AUD02) |
| C062 (AUD03) | C019 (AUD02) |
| C086 (AUD03) | C082 (AUD01) |

**Definitional flags. Fix the scope before giving a verdict:**
- **C030 vs C032.** P00's raw wording was "not reproducible". It is normalized to "not traceable to resolvable sources", because P01 reconstructs the IRR grid within 0.05 pp from an assumed schedule. Arithmetic consistency is not provenance.
- **C099 vs C059.** "No powered Southern stumpage calibration claim" holds for modest margins (δ below about 0.35). C059 reports power 0.74 at n = 24 for gross miscalibration (nominal 80%, true 58%).

## 5. Evidence the lead should register (proposed E295+, in MOR_CASE, not by the normalizer)

Records cite these in their `inference` text with locations, and no non-E id appears in `evidence_refs`. Registering them would remove the 9 warnings and let auditors cite them.

- **P00 new observations** (raw P00 §0):

  | Observation | Content | Records |
  |---|---|---|
  | OBS-1 | mining lock and pin at 021a58e6 | C003, C022 |
  | OBS-2 | fmine-io LAS reader | C005, C022 |
  | OBS-3 | robotics frob-fsim airlock | C002 |
  | OBS-4 | robotics has no VecEnv implementation; frobd is plan-only | C015, C028 |
  | OBS-5 | FVS license.txt | C009, C020, C103 |
  | OBS-6 | FVS GitHub API | C009, C010 |
  | OBS-7 | frankensim/AGENTS.md:233-265 | C008, C022, C023 |
  | OBS-8 | owner brief depletion lines | C027 |

  Also P00's FrankenSim toolchain and lock re-read at f2cc89fb85 (C001).
- **P01:**
  - `p01_levers.out.txt`: C032, C034–C037, C039, C040, C042, C043, C047
  - `p01_identify.out.txt`: C038
  - `p01_compute.out.txt`: C045
  - `p01_table.out.txt`: C033, C040, C041, C046–C050
  - the [S] web sources after fetching (AUD02)
- **P02:**
  - `GA_POP_EVAL.csv` (sha256 above): C051–C057, C067
  - `p02_power_final.out`: C014, C054, C057, C059, C061–C063, C065, C066, C099, C100
  - web checks 3–7 (TTPT, LDAF, MTBS, CWFIS/NBAC, BCTS): C058, C060, C062, C063
- **P03:**
  - toy outputs 1–7, as mapped in section 3
  - `FVSsn_Overview.pdf`: C070, C072–C074
  - the fmine-gen code read at 1ea859e7: C081, C082
  - robotics plan §23.16, §24.13 and §24.20: C082, C084–C086
- **BRENNER-ADJ re-checks:**

  | Re-check | Records |
  |---|---|
  | X2 premise 2 and X3 premises (fsci) | C092, C093 |
  | X2 premise 3 (licence rider) | C094 |
  | X2 premise 4 (fsqlite) | C090, C091 |
  | X2 premise 5, E-01, A-02 (Landbase) | C095, C096 |
  | X4 premise 1 | C099, C100 |
  | X4 premise 2 (B5:324, B3:353) | C101 |
  | X6 premise 1 (CAR v5.1) | C098 |
  | X6 premise 5 | C102 |
  | X7 ruling 9 (FVS licence at 5315d09e) | C009, C103 |

## 6. Not normalized (listed so nothing is silently dropped)

- **P00 §4 "considered and dropped" items:** asupersync per-task overhead, and fs-session as a gym budget layer. These are the author's own drops, not claims.
- **Raw owner unknowns U2–U7** are merged into their host records:

  | Unknown | Record |
  |---|---|
  | U2 | C011 |
  | U3 | C019 |
  | U4 | C002, C024, C025 |
  | U5 | C052 |
  | U6 | C008 |
  | U7 | C006 |

  Only U1 is its own record, C031.
- **BRENNER-ADJ rulings beyond the 15-record cap:**
  - X1: rulings 1–4 and 6–10. Ruling 2, policy artifacts on a frozen interpreter, is referenced in C048.
  - X3: rulings 3–8.
  - X4: rulings 4–6, 9 and 10, and the LEV-with-carry premise.
  - X5: rulings 1–7 (agency and assurance).
  - X6: premises other than 1 and 5 (the B6 obligation, kill and refusal collisions).
  - X7: premises and rulings 1–8: GATE-GROW-FAMILY-01 unpassable, `MAX_SOBOL_DIM = 10`, the b2_fermi R_s omission. Ruling 9 is used only as context in C009 and C103.

## 7. Integrity notes

- **P03's disclosure:** while listing `raw/`, it printed the first 3 lines of `raw/P00-BASELINE.md`. Treat P03 as possibly not blind to P00's status line when judging independence of C016 and C018. The P00 and P03 evidence paths in those records differ anyway: arithmetic against toy runs.
- **Normalizer checks:**
  - Every number in every record was checked against its source text. The only numbers not found there are the normalizer's own arithmetic, labelled in the records: C070 (1.05^-30 and 1.05^-6) and C095's resolution recomputation.
  - File:line references and commit hashes were also checked against their sources.
  - The Landbase cell counts (4,046,856 and 449,651) and the 3.23x discount ratio were recomputed.
- **Atomic replacement:** the first ledger version was replaced once by `mv`, after C009 and C103 gained the ADJ X7 ruling-9 cross-reference. A copy of v1 is kept at `$BUILD_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-forestry/ae920e0c-a1bd-4244-810f-cfc1cef45ed7/scratchpad/mor_norm/MOR_CLAIMS.v1.jsonl`. No file was deleted.
