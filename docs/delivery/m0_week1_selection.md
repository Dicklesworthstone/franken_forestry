# M0 Week-1 mirror selection (BD-115, B3D-WP-03-13, -36, -37, -82)

One rationale line per `registries/m0_week1_mirror.toml` row. `tools/week1/capture.py` refuses to start (exit 8, naming
each row) while any manifest row lacks its line here, and a row whose line carries no `verified=` date makes no request
and stays Pending/268.

**Owner review: NOT YET RECORDED.** These lines are a first draft prepared from the bead text. The Data Lead names or
corrects each row, and the owner reviews and records the list here before the live capture. Nothing below is an
owner decision.

## Line format

`- <source_id> <release> | tier=<T1|T2|T3|PROTECTED> | verified=<YYYY-MM-DD> | terms=<url> | note=<text> | <rationale>`

- `tier` decides where raw bytes go: T1 and T2 under `mirror/week1/raw/`, T3 and PROTECTED (statutorily confidential
  or microdata) under `custody/week1/raw/`. A missing or unknown tier is treated as PROTECTED (fail closed).
- `verified` is the Data Lead's verification date for the publisher URL. App. E.7 records its endpoints as verified
  2026-11-28 unless marked; rows marked unverified there carry no date, so they stay Pending/268 until the Data Lead
  verifies them.
- `terms` is the URL of the terms bytes the row's `terms_sha256` pins. The bead gives one (BLS). For every other row
  the Data Lead supplies it; without it the row stays Pending/268 and no request is made.
- `note` carries the POP_EVAL same-table note (the state SQLite member is the same table as the CSV; BD-099 checks it
  by content digest).

Tiers below are proposals, conservative where unsure (T3 for state and commercial-adjacent publishers).

### Checking a reviewed population before staging

Run `python3 -I tools/week1/handoff.py` for the offline list of unmapped rows and streams.
The current draft should exit 8. After actual review, record the decision on a line beginning
`**Owner review: approved** ` followed by its dated reference. Retain one rationale per manifest
release. Add `catalog=<exact sources.toml key> | stream=<exact resolver stream_id> | vintage=<original tag>`
to that line. Use `stream=none` for a non-launch source. For FIADB also give `state=<two uppercase letters>`
per release. Only the Georgia catalog row feeds the Georgia stream. LDAF stays validation-only.
Hold lists come from exact publisher rows in the reviewed source-to-consumer map.

The mirror operator can add `--handoff` to the capture command for an offline verification and
release export. It exits 4 when pending releases remain and 0 when all were captured. Pass the
single JSON value without the trailing newline to `Week1Roster::from_handoff` with the same manifest,
sources and resolvers. Stage only captured stream rows with `stage_capture`, providing separate
publication evidence. Review multiple observed versions under one release before proceeding.
This checks consistency. It does not authenticate a reviewer, establish the firewall verdict,
or replace the separate bootstrap input and witness checks.

## Rationale lines (candidate rows; each is commented out in the manifest until its `terms_sha256` is pinned)

- usfs.tpo program-page | tier=PROTECTED | verified=2026-11-28 | TPO/NRUM program page: TPO mill data are statutorily confidential (7 U.S.C. 2276) and at risk with the USFS restructuring (E269)
- usfs.treemap 2023 | tier=T1 | verified=2026-11-28 | TreeMap 2023 (DOI RDS-2026-0038): pinned vintage for the MVC-0 stand priors (BD-101)
- usfs.lcms v2025-11 | tier=T1 | verified=2026-11-28 | LCMS v2025-11: land-cover and change layer pinned by BD-101
- usfs.rda archive-index | tier=T1 | verified=2026-11-28 | RDA archive index: entry point for the at-least-two loblolly RDA trials the Data Lead selects
- landfire.conus 2025-CONUS-Final | tier=T1 | verified=2026-11-28 | LANDFIRE 2025 CONUS Final: the vintage BD-101 pins
- nrcs.ssurgo download-page | tier=T1 | note=timeout or bot-blocked on 2026-11-28 (App. E.7 dagger); not verified | SSURGO for the East TX + W. LA wedge survey areas the Data Lead names (BD-101)
- nrcs.sda service-root | tier=T1 | verified=2026-11-28 | Soil Data Access service root, the SSURGO query endpoint
- epa.ghgrp_reconsideration 2025-09-16 | tier=T1 | verified=2026-11-28 | GHGRP reconsideration proposal (repeal of subpart AA proposed Sept 2025, E275); facility data URL still needed
- ldaf.quarterly 2026-Q1 | tier=T3 | verified=2026-11-28 | LDAF quarterly Q1 2026 cited in App. E.4 (B3D-WP-03-37); LDAF -28% revision series (C056, C100)
- ldaf.quarterly 2026-Q2 | tier=T3 | verified=2026-11-28 | LDAF quarterly Q2 2026 cited in App. E.4 (B3D-WP-03-37)
- bcgov.iam 2026 | tier=T3 | verified=2026-11-28 | BC Interior Appraisal Manual 2026 master (BD-104)
- ornl.daymet V4R1 | tier=T2 | verified=2026-11-28 | Daymet V4 R1 climate driver (BD-104)
- ornl.bt23 BT23 | tier=T2 | verified=2026-11-28 | BT23 forestry download (BD-104)

## Candidate rows whose release label the Data Lead still has to choose

| source_id | publisher URL (App. E.7) | verification | why it is wanted |
|---|---|---|---|
| tamu.ttpt (two or more issues) | https://tfsweb.tamu.edu/forest-land/forest-industry-economics/timber-price-trends/ | verified 2026-11-28 | TTPT revises prices (TTPT fn. 4, C056); at least the two most recent bi-monthly issues at the capture date |
| wadnr.auction_results | https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/timber-auction-results | verified 2026-11-28 | WA DNR results; pre-sale packages are captured raw only (B3D-WP-03-81) |
| bcgov.bcts | https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales | not verified (BCTS bulk CSV export is [U]) | BCTS (BD-104) |
| bcgov.cam | https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/coast-timber-pricing/coast-appraisal-manual-and-amendments | verified 2026-11-28 | BC CAM, separate from IAM |
| bls.ppi_wpu0811 | https://data.bls.gov/timeseries/WPU0811 (terms: https://www.bls.gov/opub/copyright-information.htm) | verified 2026-11-28 | BLS PPI WPU0811 |
| census.nrc | https://www.census.gov/construction/nrc/ | verified 2026-11-28 | Census NRC |
| census.bps | https://www.census.gov/construction/bps/ | verified 2026-11-28 | Census BPS |
| fred.houst | https://fred.stlouisfed.org/series/HOUST | not verified (dagger) | HOUST as comparison only |
| eia.diesel | https://www.eia.gov/petroleum/gasdiesel/ | verified 2026-11-28 | diesel price driver |
| prism.800m | https://prism.oregonstate.edu | verified 2026-11-28 | PRISM 800 m climate driver |

## Not yet rows: no verified publisher URL (no URL is guessed; each stays Pending/268 until the Data Lead records one)

| Family | What is missing |
|---|---|
| FIADB state SQLite, TX LA AL MS GA OR WA | App. E.7 gives `.../Databases/SQLite_FIADB_<ST>.zip` with an elided prefix; the full URL per state is needed. FIADB is PROTECTED (custody). |
| POP_EVAL CSVs, same states | URLs are not in E.7 (B3D-WP-03-36). The row's line records the verification date and the note that the state SQLite member is the same table. |
| GHGRP subpart AA facility data | URL not in E.7 (B3D-WP-03-36) |
| IDS survey layers and extents, pre-2025 years | URLs not in E.7; IDS years and extents are the Data Lead's choice (E270) |
| Treesearch items | URLs follow the Data Lead's selection; Treesearch is "under review" (R6:90) |
| At least two loblolly RDA trials | trial URLs follow the Data Lead's selection |
| SSURGO survey areas, East TX + W. LA wedge | survey-area list is the Data Lead's; OPEN-DATA-1's county list (week 3) only narrows use later |
| WA DNR archived pre-sale packages | package URLs not in E.7 |
| MVC-0 driver release labels | the Data Lead names them |

### Proposed URLs for these families (found by an agent on 2027-01-02)

For the Data Lead to accept or correct. None is a row, a decision or a verification date, and no data file was
downloaded: "answers" means the publisher's server returned 200 to a header request or the first bytes of the file.

| Family | Proposed URL or item | Checked |
|---|---|---|
| FIADB state SQLite | `https://apps.fs.usda.gov/fia/datamart/Databases/SQLite_FIADB_<ST>.zip` | answers for all seven states; 0.4 to 1.2 GB each, 5.4 GB together; last modified 2026-12-30 or -31 |
| POP_EVAL CSVs | `https://apps.fs.usda.gov/fia/datamart/CSV/<ST>_POP_EVAL.csv` | answers for all seven states; 8 to 25 KB each; same dates, so the two files of a state come from one refresh |
| GHGRP subpart AA facility data | `https://www.epa.gov/system/files/other-files/2024-10/emissions_by_unit_and_fuel_type_c_d_aa.zip` and `.../2024-10/2023_data_summary_spreadsheets.zip`, both linked from `https://www.epa.gov/ghgreporting/data-sets` | both answer (11 MB and 28 MB, October 2024); the page links no newer reporting year |
| Two loblolly RDA trials | RDS-2021-0105, Hitchiti growing-space study, GA (72 thinned plots, 1949 to 2002); RDS-2022-0023, sudden sawlog study, Crossett, AR (12 plots, ages 10 to 57) | catalog entries seen through a search index only |
| SSURGO survey areas | `https://websoilsurvey.sc.egov.usda.gov/DSD/Download/Cache/SSA/wss_SSA_<AREA>_[<saverest>].zip`, with each area's `saverest` date from Soil Data Access `sacatalog` | answers for TX005, TX616 and LA115; the area list is still the Data Lead's |
| IDS layers | `https://www.fs.usda.gov/science-technology/data-tools-products/fhp-mapping-reporting/detection-surveys` (zips per region and year) | page seen through a search index only; no zip URL confirmed |
| WA DNR pre-sale packages | `https://dnr.wa.gov/product-sales-and-leasing/timber-sales/timber-auction-packets/previous-timber-auctions` | page answers; DNR says full packets from 2005 on are sent on request; the address is on that page |
| BCTS results | `https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales/economic-prosperity/business-plans-performance-reports` | quarterly PDF reports list each sale; no bulk CSV export was found |

`www.fs.usda.gov` refused scripted requests with 403 that day, including the RDA archive. The `usfs.rda` row above uses
that host, so its capture may be refused too; the RDA datasets may need a manual download or the publisher's consent.
