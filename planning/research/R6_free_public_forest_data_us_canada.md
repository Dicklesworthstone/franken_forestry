# R6: Free public forest data for the United States and Canada

**Catalog for the FrankenForestry "public-data lane"**

- Prepared: 2026-11-27
- Scope: free (no-fee) data from governments, regulators and other bodies that FrankenForestry can use to calibrate and validate models, and to seed synthetic-but-grounded gym worlds. Coverage is the US and Canada, with emphasis on the US South and on BC and the Pacific Northwest.
- Method: a structured catalog built from prior knowledge, with current status re-checked by web search on 2026-11-27. No datasets were downloaded.
- Status codes used throughout:
  - **V**: verified on 2026-11-27 from an official page or a dated release found by search.
  - **P**: partly verified. The program or page exists, but the latest vintage, the licence or another detail was not confirmed.
  - **U**: unverified. Taken from prior knowledge and must be re-checked before anything depends on it.
- Role codes (what the source does in FrankenForestry):
  - **SEED**: builds the initial world state.
  - **CAL**: calibrates model parameters.
  - **VAL**: held out to validate models.
  - **DRV**: exogenous driver time series.
  - **CON**: regulatory or physical constraint.

---

## 0. Executive summary: what changed in 2025–2026 and why it matters

1. **The USDA Forest Service is being restructured, and FIA is exposed.** On 2026-03-31 USDA announced it would move Forest Service headquarters to Salt Lake City and merge the five regional research stations into one research organization in Fort Collins. Reporting puts the closures at about 57 of 77 research facilities, including the FIA office in L'Anse, Michigan. NPR reported that roughly one third of FIA staff work at facilities under review. The FY26 budget request says FIA staffing is a priority and that high-precision GPS will be added to FIA plots. The House and Senate bills proposed about $34M and $32M for FIA; the final enacted figure was not confirmed. Our plan should assume FIADB keeps publishing, with possible delays in releases and in panel remeasurement. FIADB snapshots should be versioned locally. (V)
2. **Federal fire work was partly reorganized.** Interior created the US Wildland Fire Service (Secretarial Order 3448, 2026-01-12). Forest Service fire programs have not moved, and Senate appropriations language bars funds for such a move. For data, the Forest Service fire-science products such as FSim, Wildfire Risk to Communities and RAVG are unaffected so far. (V)
3. **Aerial insect and disease detection collapsed in places.** The 2025 IDS flights covered under a quarter of the usual area in California, a reduced area in Colorado, and about 75% of forest acres in Washington, where the state DNR flew the survey. The Eastern Region stopped its own flights in 2023. IDS damage polygons after 2024 therefore undercount damage and must not be read as "no damage." (V)
4. **Several sensors ended or are ending.** Suomi-NPP VIIRS active-fire production stopped on 2026-11-02. Terra MODIS is expected to end around January 2027 and Aqua MODIS around September 2027. NOAA-20 and NOAA-21 VIIRS continue. GEDI is back in operation (gap from 2023-03 to 2024-04) and extended to the end of the ISS around 2030. NISAR L-band data became public on 2026-07-20. Sentinel-1D has been operational since spring 2026. Landsat Next is being restructured. (V)
5. **Some products were retired or replaced.** The NHD was retired in 2023 and NHDPlus HR production has stopped; the 3D Hydrography Program (3DHP) is the successor. LCMAP has effectively been replaced by Annual NLCD (Collection 1.1, 1985–2024). NOAA retired the Billion-Dollar Disasters database in 2025 and moved the Storm Events Database to a new address in August 2026. (V)
6. **Some data became free.** PRISM 800 m data has been free since March 2025. USGS reports the first national 3DEP lidar baseline complete as of 2026-09-30. TreeMap 2023 was released (RDS-2026-0038), and LCMS v2025-11 extends through 2025. In Canada, CanLaD v1.1 covers 1985–2025 (released 2026-05-08) and SCANFI v2 was released in January 2026. (V)
7. **The trade regime is new.** The seventh administrative review of the softwood lumber AD/CVD orders (Federal Register 2026-10-19) set the all-others combined rate at 24.75%, and the CVD rate was amended effective 2026-11-18. On top of that sits a 10% Section 232 tariff on softwood lumber, in force since 2025-10-14 under Proclamation 10976 and amended by Proclamation 11000. The cabinet and vanity tariff steps up to 50% on 2027-01-01. Any tariff driver in the gym needs both layers. (V)
8. **Corporate perimeters changed.** Rayonier and PotlatchDeltic closed their merger on 2026-01-30. The combined company keeps the Rayonier name and the RYN ticker, at least initially, and owns more than 4 million acres in 11 states. Canfor, West Fraser and Interfor closed several mills in 2025–2026. Mill lists go stale within months. (V)
9. **Federal data-collection programs narrowed.** EPA proposed removing most GHGRP subparts, including pulp and paper (subpart AA), in September 2025. That rule is not yet final, and the reporting-year 2025 deadline moved to 2026-10-30. The most recent EPA greenhouse-gas inventory edition found is 2025 (covering 1990–2023). The Forest Service's own Resource Bulletin WO-103 (July 2026) carries forest-land estimates through 2024. BLS discontinued about 350 PPIs in July 2025, but the core lumber PPIs (WPU0811 and others) continue. Census folded the Annual Survey of Manufactures into the Annual Integrated Economic Survey (AIES), whose 2024 results were released on 2026-09-03. (V/P)
10. **Platforms changed.** USITC DataWeb queries no longer need a login, but its API needs a Login.gov account. Verra launched a new registry on 2026-07-27. FSC's new search tool is still in beta. (V)

---

## 1. Catalog

Each table has the same six columns:

- **Source (owner)**
- **Coverage, resolution, cadence**
- **Access, format, licence**
- **Status as of 2026-11-27**
- **FrankenForestry use**
- **Gotchas**

### 1.1 USDA Forest Service: inventory, owners and assessments

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **FIA database (FIADB)** (USFS FIA; regional units NRS, SRS, PNW, RMRS) | All US states and territories; about one permanent plot per ~6,000 acres; tree, seedling, condition, site tree, down woody material and plot tables. Annualized panels: East and South remeasure on 5–7-year cycles, the West on about 10-year cycles. | DataMart 2.0: CSV per state and table, SQLite per state and national. Public domain. | **P**: DataMart 2.0 is live. A FIESTA tutorial reports DataMart "technical difficulties" (date unclear). The current FIADB minor version (9.x) was not confirmed. Reorganization risk as in §0.1. | SEED (stand tree lists, ownership group, forest type); CAL (growth, mortality, removals, site index, volume and biomass equations); VAL (state totals from EVALIDator). | **Public coordinates are perturbed**: most within 0.5 mile and some up to 1 mile of the true location. On private land, up to ~20% of plots have their coordinates swapped with a similar plot in the same county (confidentiality law, 7 U.S.C. 2276). Never join public FIA coordinates to pixels or parcels as if they were exact. True coordinates are available only through FIA Spatial Data Services agreements, with aggregated outputs. Expansion factors depend on the evaluation (EVALID), so never sum raw tree rows across evaluations. Panel designs differ by region. Removals are the remeasurement-based component, and harvest is not observed directly. |
| **EVALIDator, FIADB-API, DATIM** (USFS FIA) | The same population estimates (area, volume, biomass, growth, removals, mortality) with sampling errors, by state, county and custom domains. | Web user interface plus a REST API (`apps.fs.usda.gov/fiadb-api`, returning JSON). DATIM is the toolkit that bundles EVALIDator with design-based analysis tools. Public domain. | **P**: the API was live (version string 2.1.5 seen); not otherwise checked in detail. | VAL targets (for example, "loblolly growing-stock volume in Georgia, 2023 evaluation"); CAL for regional growth-to-removals ratios. | Rate-limit scripted calls. The domain syntax is FIADB SQL. County estimates carry large sampling error. Results change when the evaluation is updated, so store the EVALID alongside every result. |
| **rFIA and FIESTA** (Stanke et al. for rFIA; USFS for FIESTA) | R packages that run design-based estimators against FIADB. | CRAN and GitHub; GPL-licensed code. | **U** | A fast way to reproduce EVALIDator estimates offline. | rFIA maintenance has been intermittent. Pin package versions. |
| **Timber Products Output (TPO), under National Resource Use Monitoring (NRUM)** (USFS FIA) | Primary wood-using mills: roundwood receipts by product, species group and county of origin; residue use. State reports plus wood-flow analyses. | TPO Interactive Reporting Tool; "one-click" fact sheets; state PDF reports such as *Timber Product Output and Use for Alabama, 2024*. Public domain. | **V**: 2024 Alabama TPO and wood-flow reports are published. A Federal Register information-collection notice for the mill survey appeared in March 2026. Michigan surveyed calendar-year 2025 mills in early 2026. | CAL for the mill demand and procurement-shed model (where each mill's wood comes from); VAL for synthetic wood flows. | **Survey cycles differ by state**: the South is roughly annual or biennial, other states periodic. National tables mix years. Data on individual mills is confidential and only aggregates are released. Mills that use only residues are not canvassed. Logging-residue factors come from occasional utilization studies. |
| **National Woodland Owner Survey (NWOS)** (USFS FIA) | Family, corporate and other private owners: holding size, objectives, harvest intentions. Cycles 2013, 2018 and 2023. | NWOS dashboard (tables); PDFs; microdata restricted. Public domain. | **V**: the 2023 cycle is on the dashboard (page updated 2026-09-15). | SEED for the ownership-behaviour distributions behind non-industrial supply and the willingness-to-sell model. | Survey weights apply. Responses are stated intentions. Small-state samples are thin. Microdata requires an agreement. |
| **RPA Assessment** (USFS) | National 2020–2070 projections of forest area, inventory, timber markets (the FOR-RPA model), carbon and climate scenarios. | Data explorer; Research Data Archive (RDA) packages; GTR WO-102. Public domain. | **V**: the 2020 Assessment is the current one. The 2030 Assessment is in development, and no 2025 interim update was found. | DRV for long-run scenarios (land-use change, demand paths); VAL for gym macro paths. | Scenario outputs, not forecasts. Resolution is coarse (regional or national). |
| **TreeMap** (USFS Geospatial Office, formerly GTAC, and the Missoula Fire Lab) | Conterminous US, 30 m. Each forested pixel is assigned an FIA plot by imputation, which supplies a full tree list. Vintages 2016, 2020, 2022 and 2023. | RDA (2022: RDS-2025-0032; 2023: RDS-2026-0038); Raster Gateway; Google Earth Engine; model code at `firelab/gtac-treemap`. Public domain. | **V**: TreeMap 2023 is released, and a preprint documenting the 2020–2023 versions is in ESSD. A "TreeMap Product Version 2026-1" asset appears in the Earth Engine catalog and may be a newer vintage (check). | **SEED, and one of the highest-leverage sources**: spatially explicit tree lists for synthetic stands that can be fed straight to FVS. | Imputation is plot-to-pixel matching, so pixel-level accuracy is low and the data is valid only when aggregated. It inherits FIA's coordinate fuzzing. Versions differ in method (2020+ replaced LANDFIRE biophysical predictors with Daymet climate). Do not treat it as observed inventory. |
| **BIGMAP** (USFS FIA) | Conterminous US, 30 m, aboveground biomass (tons/acre) for 327 species from k-nearest-neighbour imputation of FIA plots (around 2014–2018 Landsat). | Raster Gateway and an ArcGIS image service. Public domain. | **P**: the page is live; no update after the 2018 vintage was found. | Species-presence priors for seeding the species mix. | One static vintage. Rare species are noisy. TreeMap is now the better seed. |
| **FIA carbon and Resource Bulletin WO-103** (USFS) | National forest-land greenhouse-gas flux, 1990–2024. | RDA (RDS-2026-0031 and -0032 appear alongside it; not confirmed) and the bulletin PDF. Public domain. | **V**: WO-103 published July 2026. | CAL and VAL for the carbon pools in the gym's carbon ledger. | National and state totals only. Methods change between editions, so do not splice editions together. |
| **Urban FIA** (USFS) | City-level urban tree inventories. | DataMart. | **U** | Low relevance (wildland–urban interface and urban timber only). | Coverage is patchy, and the program was under budget pressure. |

### 1.2 USDA Forest Service: management records, timber sales, infrastructure

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **FACTS activities through the Enterprise Data Warehouse (EDW)** (USFS) | National Forest System lands: harvest, reforestation, fuels and timber-sale project polygons with dates and methods. | EDW geodatabase and shapefile ZIPs; ArcGIS REST services such as `EDW_TimberHarvest_01`. Public domain. | **V**: services live, including the "Timber Harvest (All Years)" layer. | SEED for treatment histories on federal analog tracts; CAL for activity mixes and lags (for example, harvest to planting). | The spatial portion is self-reported and not required, so polygons are incomplete. Planned and accomplished activities are mixed together. Join on the subunit ID (SUID). |
| **Cut and Sold reports** (USFS Forest Management) | Quarterly and annual volume and value cut and sold, by region and forest. | PDF and some tabular files. Public domain. | **V**: 2025 quarterly reports are posted. E&E News reports FY2025 cut at 2.52 billion board feet (BBF). GAO-26-107993 (June 2026) reviews timber-sale management. | DRV for federal supply in the PNW and Inland West; VAL for the national supply model. | Since FY2023, firewood-permit volume counts toward "sold," which breaks the series. Sold volume is not harvested volume (contracts take years). |
| **Timber sale advertisements and bid results** (individual national forests and regions) | Sale-level appraised versus bid prices. | Scattered PDFs on forest websites. Public domain. | **P** | CAL for federal stumpage in the PNW. | Not centralized, so it takes scraping. Formats differ by region. Thin markets. |
| **TSPIRS (Timber Sale Program Information Reporting System)** (USFS, historical) | FY1987 to the late 1990s: below-cost-sales accounting by forest. | Library and archived reports only. | **U**: historical. | Historical CAL for federal sale economics; low priority. | Discontinued. Its methods were disputed (GAO critiques). |
| **Roads, trails, administrative boundaries, Motor Vehicle Use Maps, inventoried roadless areas** (USFS EDW) | National Forest System road and trail lines with maintenance levels; ownership and boundary polygons. | EDW downloads and REST services. Public domain. | **P**: EDW live. A proposed rescission of the Roadless Rule was published 2026-08-20 (91 FR 53827) and is **not final**. | CON (access network, road standards); SEED for haul networks on federal analog tracts. | Road attributes are often stale. Roadless status is in legal flux, so model it as a scenario toggle. |
| **Wildland–urban interface maps** (SILVIS Lab, University of Wisconsin, with USFS; RDS-2015-0012 series) | Conterminous US by census block, decadal 1990–2020. | RDA. Attribution requested. | **U** | CON (fuels-treatment and smoke constraints); risk exposure. | Tied to census-block geometry; vintage 2020. |

### 1.3 Disturbance, forest health and fire (US)

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **Insect and Disease Detection Survey (IDS)** (USFS Forest Health Protection with states) | Annual aerial sketch-mapped damage polygons by agent and severity, plus survey-extent polygons. | Geodatabases by region and year; data explorer. Public domain. | **V**: 2025 coverage was sharply reduced (see §0.3). | CAL for mortality-hazard rates by agent; DRV for insect-outbreak scenarios. | **Always use the survey-extent layer**: no polygon does not mean no damage. Sketch-map positions are approximate. Severity classes changed with the 2019 Digital Mobile Sketch Mapping (DMSM) transition. |
| **National Insect and Disease Risk Map (NIDRM)** (USFS Forest Health Protection) | Conterminous US 2024–2038 risk of more than 25% basal-area loss; earlier editions 2012 and the 2018 update. | Viewer, PDF and map services. The 2012 GIS data carries CC BY 4.0 on ArcGIS Hub. | **V**: the 2024 edition exists. A raw raster download for 2024 was not confirmed. | Priors for mortality risk by host. | Map services cannot be used for geoprocessing. A model, not observations. |
| **LANDFIRE** (USGS and USFS) | US, 30 m: existing vegetation type, cover and height (EVT, EVC, EVH), biophysical settings (BpS), fuel models (FBFM40), canopy fuels (CBD, CBH, CC, CH), annual disturbance, fuel disturbance; the LANDFIRE Reference Database. Annual updates. | landfire.gov download tool, image services, USGS data releases. Public domain. | **V**: LF 2024 is out (several release dates, versions 1.1 and 2.0 in 2026). LF 2025 annual disturbance (Dist25) was released 2026-09-30. | SEED (cover types, fuels); CAL (fire-behaviour inputs); CON (fuel models for FlamMap and FSim). | Version numbering is confusing (LF 2024 is labelled both "2.5.0" and "4th update"). Fuels are calibrated, not measured. Disturbance products lag by about a year. Agricultural classes were revised in 2024. |
| **Wildfire Risk to Communities** (USFS, using FSim) | Conterminous US, Alaska and Hawaii: burn probability, conditional flame length, risk to structures. FSim runs at 270 m, upsampled to 30 m, for 2020 landscape conditions. | Data viewer and downloads; image services. The burn-probability service is listed as CC BY 4.0. | **V**: the April 2026 refresh updated Census and community data only. The comprehensive hazard update is slated for early 2027. A September 2026 listing of "2nd Edition" FSim datasets was not confirmed. | CAL for the stochastic fire-arrival model (annual burn probability by pixel); VAL for gym fire frequency. | Reflects 2020 fuels and weather. The 270 m native resolution matters. Burn probability is an annual mean, not a sampler of extreme years. |
| **MTBS (Monitoring Trends in Burn Severity)** (USGS EROS and USFS) | Fires of at least 1,000 acres in the West and 500 acres in the East, from 1984: perimeters, dNBR and severity classes. Quarterly releases. | Burn Severity Portal direct download; viewer. Public domain. | **V**: most recent release 2026-11-05 (583 fires); archive near 31,000 fires; delivery moved to a new system. | CAL (severity to mortality); VAL (gym fire-size distribution). | Severity is spectral, so map it to mortality with FIA or RAVG relationships. Small fires are missing. Recent years arrive late. |
| **RAVG (Rapid Assessment of Vegetation Condition after Wildfire)** (USFS) | Forested National Forest System land: basal-area and canopy-cover loss classes within weeks of a fire. | Raster Gateway. Public domain. | **V**: 2025 late-season fires were to be added in mid-2026. | CAL for salvage-volume estimates. | National Forest System land only. |
| **LCMS (Landscape Change Monitoring System)** (USFS Geospatial Office) | US, 30 m, annual change (15 classes), land cover and land use, 1985–2025. | Raster Gateway; Earth Engine (v2024-10, v2025-11). Public domain. | **V**: v2025-11 (1985–2025) is out; Puerto Rico, the Virgin Islands and Hawaii follow later. | SEED for disturbance history and stand age since last disturbance; VAL for the harvest-rotation pattern. | Classes are fast and slow loss, not the cause ("harvest" is not a direct class). Boundary effects. Conterminous data extends only to September of the final year. |

### 1.4 Forest Service science archives and publications

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **Forest Service Research Data Archive (RDA)** | Thousands of research datasets with DOIs: growth plots, field studies, TreeMap, WUI. | `fs.usda.gov/rds/archive`. Public domain, with a citation requested. | **V**: active; RDS-2026-0038 was issued in 2026. | CAL from long-term studies such as thinning trials and plantation spacing studies. | Quality varies by dataset. Staff cuts may slow curation. |
| **Treesearch** (USFS publications) | General Technical Reports, Resource Bulletins, Research Papers: equations, cost studies, state inventories. | Free PDFs. | **V**: live. | CAL (volume and taper equations, logging-cost studies). | The site states its content is "under review." Mirror the PDFs you depend on. |
| **Forest Products Laboratory: Wood Handbook (FPL-GTR-282, 2021) and other FPL reports** | Wood properties: density, moisture, strength, shrinkage, conversion factors. | Free PDFs. Public domain. | **U** (2021 edition assumed current). | CAL for mill conversion, drying and grade-yield models; weight-to-volume factors. | The handbook does not give regional log rules or regional conversion factors. |
| **FPL *US Forest Products Annual Market Review and Prospects*** (Alderman, FPL) | National market narrative and tables. The latest edition covers 2022–2026. | Free PDF. | **V**: that edition exists. | VAL for the gym market narrative; DRV assumptions. | It compiles paid sources (Random Lengths and others), so cite it rather than redistribute its figures. |

### 1.5 USGS

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **3DEP lidar and DEMs** (USGS National Geospatial Program) | US. Baseline is Quality Level 2 or better (QL2 is at least 2 points/m²; QL1 at least 8); 1 m DEMs; acquired 2008–2026. | The National Map downloader; LidarExplorer; AWS `usgs-lidar-public` (Entwine/COPC); Planetary Computer (COPC and DEMs). Public domain. | **V**: the FY26 status map shows the first national baseline complete as of 2026-09-30. FY26 and FY27 partnership rounds are running. | SEED (terrain, slope, canopy height model, height percentiles, which give stand structure); CON (equipment operability on steep slopes; road grades). | **Vintages vary by up to about 15 years** between work units. Leaf-on and leaf-off collections are mixed. Older collections were QL3. Ground classification quality and vertical datums differ. Point clouds are huge, so derive per-tile metrics in the cloud. |
| **Annual NLCD (Collection 1.1)** (USGS EROS, with USFS Tree Canopy Cover) | Conterminous US, 30 m, 1985–2024: land cover, change, confidence, fractional impervious surface, impervious descriptor, spectral-change day of year. | MRLC; EarthExplorer; ScienceBase; AWS S3. Public domain. | **V**: Collection 1.1 released 2025-06-25. A 2025 data year was not confirmed. | SEED for the land-cover base; CAL for forest-to-developed conversion rates. | "Forest" classes include young clearcuts as shrub or grass, so do not read class transitions as deforestation. |
| **LCMAP** (USGS) | Conterminous US, annual, 1985–2021. | EarthExplorer. Public domain. | **P**: superseded by Annual NLCD; no new releases expected. | Legacy only. | Do not mix with Annual NLCD classes. |
| **NHD, NHDPlus HR and the 3D Hydrography Program (3DHP)** (USGS) | Streams, waterbodies, catchments. | NHD is static. NHDPlus HR National Release 2 (February 2025) is static. 3DHP has services and downloads. Public domain. | **V**: NHD retired 2023-10-01; NHDPlus HR production halted; 3DHP is the successor and will take years to reach national completion. | CON (riparian buffers and stream classes for streamside-zone rules in harvest planning). | State forest-practice stream types (for example Washington Types F, Np, Ns) do not equal NHD classes. Use state stream layers where they exist. |
| **PAD-US 4.1** (USGS Gap Analysis Project) | Fee ownership, easements and designations of protected and public land, with GAP status codes. | Geodatabase nationally and by state; map services; a community mirror on source.coop. Public domain. | **V**: version 4.1 (March 2025) is the latest; no 4.2 was found. | SEED (public-land mask, conservation easements); CON. | Easement coverage is incomplete (some are withheld). It mixes in data from non-governmental organizations. Use the national conservation easement database (NCED) in addition. |
| **Landsat Collection 2 and EROS** (USGS and NASA) | Global, 30 m, 1972 to present (Landsat 8 and 9 active). | EarthExplorer, M2M API, AWS (requester pays), Earth Engine, Planetary Computer. Public domain. | **P**: Landsat Next is restructuring (FY26 Sustainable Land Imaging funded at $70M). The end date of Landsat 7 operations was not re-checked. | Inputs to change detection and Harmonized Landsat Sentinel-2. | The Landsat 7 scan-line-corrector gap (post-2003). Collection-version differences. |

### 1.6 Satellites, imagery and climate (NASA, NOAA, ESA and others)

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **GEDI L2A, L2B, L4A, L4B** (NASA and the University of Maryland) | **51.6°N to 51.6°S only.** L2A and L2B are footprint (~25 m) height and cover metrics; L4A is footprint biomass (aboveground biomass density, AGBD); L4B is a 1 km grid of mean AGBD (v2.1, 2019-04-18 to 2023-03-16). | LP DAAC and ORNL DAAC (HDF5); Earth Engine. Public domain (NASA). | **V**: L2A V003 is active (2019-04 to 2023-03, then 2024-04 to present). The instrument was extended to the end of the ISS, around 2030. L4B remains v2.1, and no L4A V3 was found. | CAL for height–biomass relationships; VAL for the gym's biomass maps in the South and southern BC and the PNW. | **Most of BC north of about 51.6°N is outside coverage.** Use the quality flags and select by beam. Data gap from 2023-03 to 2024-04. L4B covers mission-period means, not single years. |
| **ICESat-2 ATL08** (NASA) | Global including high latitudes; canopy and terrain heights along track. | NSIDC DAAC. Public domain. | **P**: in extended operations; the 2026 Senior Review covers FY27–FY29. | VAL for canopy height in northern BC and the boreal zone. | Sparse tracks. Photon noise under dense canopy. |
| **NISAR (NASA–ISRO)** | Global L-band synthetic-aperture radar (SAR), about a 12-day repeat. | ASF DAAC (Vertex, asf_search). Free. | **V**: public L-band release since 2026-07-20 (acquisitions from 2026-06-17). A validated collection was listed from 2026-10-21. | Future source of biomass change and disturbance for the lane (all-weather, good in the cloudy PNW and BC). | New mission; product maturity is evolving. The biomass product targets lower biomass ranges. |
| **ESA BIOMASS (P-band)** | Launched 2025. | ESA. | **U** (knowledge-based; not re-checked) | None for us. | **Does not acquire over North America or Europe** because of space-object tracking radar restrictions. Do not plan on it. |
| **Sentinel-1 and Sentinel-2** (ESA, Copernicus) | Sentinel-1 C-band SAR (1C launched December 2024; 1D data opened 2026-04-17). Sentinel-2 at 10–20 m optical (2A, 2B, 2C). | Copernicus Data Space Ecosystem, AWS, Planetary Computer, Earth Engine. Copernicus free, full and open policy, attribution required. | **V** for Sentinel-1D; **P** for Sentinel-2 continuity. | DRV for disturbance detection, harvest detection and phenology in the gym's "observation" layer. | The Copernicus attribution notice is mandatory. Orbit and processing-baseline changes create artifacts. |
| **Harmonized Landsat Sentinel-2 (HLS) v2.0** (NASA) | Near-global, 30 m surface reflectance (L30 and S30), combined revisit about 1.6 days with 2C; 2013 to present. | LP DAAC and AWS (COG). Public domain (NASA). | **V**: v2.0 is published; historical processing was due to finish in 2026. | The best free analysis-ready time series for detecting harvests and thinnings in the South. | Bandpass and BRDF (sun-angle) adjustment residuals remain. |
| **NAIP imagery** (USDA Farm Service Agency, APFO) | Conterminous US, 30 or 60 cm, 4-band, leaf-on. Each state is flown every 2–3 years, subject to funding. | APFO, the NAIP Hub, AWS (requester pays), Planetary Computer, Earth Engine. Public domain. | **V**: 2025 acquisition complete (about half the states at 30 cm). 2026 is partial, and North Dakota reported no 2026 collection. Some states lack recent years. | VAL (visual truth for synthetic-stand realism); SEED for stand delineation research. | Vintages are uneven across states. Raw imagery is not a stand inventory. |
| **Hansen Global Forest Change** (University of Maryland GLAD) | Global, 30 m, tree-cover loss 2001–2025 (v1.13). | Google Cloud tiles; Earth Engine; GFW API. CC BY 4.0. | **V**: v1.13 (through 2025) is in Earth Engine. | CAL for harvest-cycle frequency in the South (industrial loss is rotation harvest). | "Loss" includes harvest; it is not deforestation. Methods changed from 2011 onward, so do not compute net change as gain minus loss. "Tree cover" is not "forest." |
| **Meta and WRI 1 m global canopy height** | Global, about 1 m. Imagery is mostly Maxar 2009–2020, so the map is not a single date. | AWS `dataforgood-fb-data`; Earth Engine community catalog. CC BY 4.0. | **V**: the 2024 release; no version 2 was found. | SEED (texture and gap structure for synthetic stands); VAL. | Reported mean absolute error is 2.8 m; tall PNW conifers saturate. Mixed vintages, so recent harvests may be missing. |
| **North American Forest Dynamics (NAFD-NEX)** (NASA, ORNL DAAC) | Conterminous US, 30 m, forest disturbance 1986–2010. | ORNL DAAC. Public domain. | **U** | Historical disturbance for stand age. | Superseded by LCMS for most uses. |
| **NOAA Storm Events Database and HURDAT2** (NCEI and the National Hurricane Center) | Storm Events: county and zone-level events from 1950. HURDAT2: Atlantic tracks 1851–2025, updated 2026-02-27. | NCEI CSV bulk files; NHC text files. Public domain. | **V**: Storm Events moved to a new URL (old address retired 2026-08-25). HURDAT2 current. Billion-Dollar Disasters retired in 2025 (1980–2024 kept). | DRV and CAL for wind and ice-storm hazard in the South (return periods); damage scenarios. | Storm Events damage figures are rough estimates, and event types changed in 1996. HURDAT2 is track only, with no wind field, so derive wind swaths. |
| **PRISM** (Oregon State University) | Conterminous US; 4 km free and 800 m **free since March 2025**; daily from 1981, monthly and 30-year normals. | FTP and web service (COG). Free with attribution. | **V**: 800 m public. (The FAQ still describes it as paid, which is out of date.) | DRV for site-climate covariates and drought years; CAL for climate-sensitive growth. | Check the terms before redistributing raw grids. Interpolation error is large in complex terrain. |
| **Daymet V4 R1** (ORNL DAAC) | **North America including Canada**; 1 km daily 1980–2024; monthly and annual summaries. | ORNL DAAC, THREDDS, Earth Engine. Public domain (NASA). | **V**: V4 R1 records updated 2025-09 and 2026-03. | DRV for a single climate grid across the US and BC; used by TreeMap. | 1 km is coarse in mountains. R1 changed only 2020–2021. |
| **gridMET** (University of California, Merced, Climatology Lab) | Conterminous US, 4 km daily, 1979 to near real time; includes fire-danger indices. | THREDDS and Earth Engine. Free. | **U** | DRV for fire weather (energy release component, ERC) in the fire module. | Conterminous US only. |
| **NASA FIRMS** | Global active-fire detections: MODIS 1 km, VIIRS 375 m, plus geostationary feeds. | Web, API (map key) and archive downloads. Public domain. | **V**: Suomi-NPP stopped 2026-11-02. Terra and Aqua MODIS are due to end in 2027. NOAA-20 and NOAA-21 continue. | VAL for timing of fire ignitions; near-real-time gym "news." | Sensor transitions change detection rates. Hotspots include industrial heat sources such as mills. |

### 1.7 Soils and site

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **SSURGO, gSSURGO, gNATSGO and STATSGO2** (NRCS) | US. SSURGO is map units at 1:12,000–1:24,000. gSSURGO is a 10 m raster; gNATSGO fills gaps. Annual Soils Refresh on October 1. | Web Soil Survey, Soil Data Access (SQL and REST), SSURGO Portal, state geodatabases. Public domain. | **V**: the 2025 refresh was released 2025-10-01. A 2026 refresh (expected 2026-10-01) was not confirmed. | **SEED and CAL**: the `forprod` table holds site index by species with a base age and productivity in ft³/acre/year. Forestry interpretations cover harvest-equipment operability, log landings, haul roads, erosion hazard on roads and trails, seedling mortality and mechanical site preparation, which drive seasonal operability in the gym. | Site index is a **component-level representative value**, often from surveys done 1960–1990. Base ages vary (25 or 50 years). Many forested map units lack `forprod` rows. Map units are mixtures, so dominant-component logic is lossy. |
| **NRCS site-index curves and forestland ecological site descriptions** | Species curves and productivity references. | Ecological Site Information System (EDIT); handbooks. | **U** | CAL for site-index conversions. | Curves are old. Regionally specific. |

### 1.8 Land ownership, parcels and state regulators (US)

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **BLM western Oregon (O&C lands) timber sales** | Monthly sale notices, prospectuses and results; quarterly press releases. | PDFs on blm.gov. Public domain. | **V**: Q3 2026 revenue $29.8M. FY2025 Oregon/Washington totals: 241 million board feet (MMBF) sold for $67.0M. Q1 2026: 94.4 MMBF and $25.0M. | CAL for PNW stumpage (oral and sealed auctions, bid premiums); DRV for federal supply. | Prospectuses carry cruise volumes and appraisals, and are excellent for CAL. Results are in press releases or PDFs, so they need parsing. |
| **BLM Public Land Survey System (PLSS, CadNSDI) and surface management agency layer** | National cadastral framework and the federal landowning agency. | BLM geospatial portals. Public domain. | **U** | SEED for the legal-description grid used in synthetic parcels. | PLSS does not cover the original colonies or Texas. |
| **Oregon FERNS notifications of operations** (Oregon Department of Forestry) | Notified harvest, chemical and road operations; points, lines and polygons by year. | Public ArcGIS MapServer (JSON, GeoJSON) and ArcGIS Online feature services; the FERNS site holds the official record. | **V**: services live; no documented bulk export. | CAL for harvest timing and unit size; VAL for synthetic harvest patterns in Oregon. | **Notifications are intentions**, not completed harvests. Units are re-notified and overlap. Geometry is approximate. |
| **Oregon harvest by county and ownership** (ODF; Montana BBER compiles) | Annual harvest in MBF by county and owner class; ODF series from 1962, BBER from 2002. | BBER web tables; ODF reports; Council of Forest Trust Land Counties (CFTLC) annual reports. | **P**: BBER has 2002 to the latest year; a current ODF 1962–2024 spreadsheet was not found. | VAL for harvest by owner class in the PNW. | Sources mix methods. Tribal data excluded. |
| **Washington DNR Forest Practices Applications (FPARS and fpOnline)** | Every approved forest-practices application or notification (harvest, roads), with polygons; refreshed nightly. | WA DNR GIS Open Data; REST MapServer; search tool. | **V**: services were restored after a database transition. Submissions are moving to fpOnline. The public viewer shows only the last 10 years. | CAL for harvest unit size and type, and the shares of even-aged and partial cuts; CON for riparian and slope rules. | Approval does not mean harvest. The transition created data-quality risk, so check for duplicates. |
| **Washington DNR state trust timber sale results** (Board of Natural Resources monthly results) | Sale-level appraised versus bid in $/MBF, bidder, species mix. | Monthly PDFs (`em_bc_bnr_*results*`). | **V**: 2026 monthly results are posted. | **CAL for PNW stumpage**: one of the best free sale-level price sources. | State trust timber (heavy Douglas-fir); thin markets in some months. |
| **Washington DOR timber excise tax stumpage value tables** | Semiannual $/MBF by species and stumpage value area (SVA), with haul-zone and harvest adjustments. | Washington State Register filings (for example WSR 26-14-025, effective 2026-07-01); DOR page. | **V**: tables for July–December 2026 adopted. | CAL and DRV for a PNW stumpage index by species and zone. | These are **tax-assessment values** derived from reported sales, so they are smoothed. |
| **CAL FIRE timber harvest plans (CalTREES and Forest Practice GIS)** | Timber harvest plans (THPs), non-industrial timber management plans (NTMPs), notices; polygons for about 15 years plus historical files. | Viewer; CNRA open data (shapefile, geodatabase, GeoJSON); BIOS ds816. | **V**: services live. | CAL for harvest silviculture types in California; CON for permitting lags. | The NTMP metadata advises against redistribution because statuses change. Plans approved are not harvests. |
| **California CDTFA timber yield tax harvest values and statistics** | Semiannual harvest-value schedules by species and area; timber harvest by county. | PDFs on the CDTFA site. | **V**: first-half 2026 schedule adopted. The second-half 2026 draft notes values are "down." | CAL for a California stumpage index; VAL for county harvest. | Tax schedules, not transactions. |
| **Idaho Department of Lands endowment timber sales** | Monthly sale results (appraised versus net sale value, sawlog $/MBF) reported to the Land Board. | Land Board materials (PDF). | **V**: September 2026, 8 sales at 7% over appraised. November 2025: 6-month average sawlog price $311.47/MBF. | CAL for Inland Northwest delivered-log and stumpage proxies. | Prices are delivered "net sale value" constructs. |
| **Montana DNRC trust timber sales** | Sale results. | PDFs. | **U** | Inland West CAL. | Check the format. |
| **Michigan, Wisconsin and Minnesota state sale data** | Michigan DNR stumpage price reports (3, 6, 9 and 12-month); Wisconsin DNR stumpage rates (3-year weighted averages of state and county sales); Minnesota DNR sale notices and annual stumpage review. | FTP or PDF. | **V** for Michigan (2026 reports) and Wisconsin (rate year 2025-11 to 2026-10); **P** for Minnesota. | Lake States CAL (aspen, jack pine, hardwood pulpwood). | Wisconsin rates are for tax purposes. County forest prices do not equal private prices. |
| **Maine Forest Service stumpage and wood-processor reports** | Stumpage by county and unit (2024 data published 2025-12-23); wood-processor receipts by county, product and species (2023 data published 2025-06-20). | PDFs on maine.gov. | **V** | Northeast CAL for wood flows and stumpage. | Lag of more than 12 months; landowner-reported. |
| **County parcels and current-use programs** | Many free statewide parcel layers (examples: Montana Cadastral, North Carolina, Texas StratMap, Florida DOR, Washington). Current-use program rolls (Wisconsin Managed Forest Law open lands, Michigan Commercial Forest lands, Georgia CUVA statistics, Texas 1-d-1). | State GIS portals; reports. Licences vary. | **P** | SEED for ownership-size distributions and tax treatment; CON for current-use penalties. | **Owner names are personal information**: strip them. No free national layer exists (Regrid and LightBox are paid). |
| **State severance and yield taxes** (for example Louisiana, Alabama, Mississippi, Arkansas, Virginia, North Carolina's primary forest product assessment, Oregon's forest products harvest tax, Washington's timber excise tax, California's yield tax) | Statutory rates and, in some states, the volumes that tax collections imply. | Statutes; Louisiana publishes adopted severance values each year (2026 values in force 2026-01-01 to 2026-12-31). | **V** for Louisiana 2026 values; **P** for the others. | DRV (tax cash flows); VAL (harvest volumes derived from collections). | Values are set by administrative boards, so they are smoothed proxies. |

### 1.9 Stumpage price reports (South and other regions)

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **Texas Timber Price Trends (TTPT)** (Texas A&M Forest Service) | East Texas stumpage and delivered prices; bimonthly plus an annual report. Averages are volume-weighted from up to 60 cooperators. | Free PDFs. | **V**: the January–February 2026 issue and a 2021–2025 summary are posted. | **The best free primary price series in the South**, for stumpage-index calibration. | Thin and lumpy samples. Product definitions are specific to Texas. |
| **Louisiana LDAF quarterly report of forest products, and severance values** | Quarterly stumpage at first point of sale; annual production report. | PDFs on the LDAF site. | **P**: the page exists; 2026 quarters not confirmed. 2026 severance values: **V**. | South CAL and VAL. | Prices come from reporting tied to severance tax and are smoothed. LSU AgCenter's separate report likely draws on licensed data. |
| **Mississippi State Extension timber price report** | Quarterly state and regional averages. | PDFs. | **V**: Q2 2026 (pine sawtimber $22.03/ton). | Directional VAL only. | **Built on Timber Mart-South data under licence.** Do not redistribute the series. Use it only to check that synthetic price ranges are plausible. |
| **Arkansas timber price reports** (UADA extension, and the UA Monticello Center for Forest Business) | Quarterly. | PDFs. | **V**: Q3 2026 (pine sawtimber $21.23/ton; Q3 2025 was $23.60). | Directional VAL. | UADA's report uses Timber Mart-South data, so the same licence caution applies. |
| **North Carolina and Oklahoma standing timber price reports** (NC State; Oklahoma State) | Annual or periodic. | PDFs. | **V**: 2026 editions exist. | VAL. | Check the data source (some use licensed data). |
| **Georgia** | No free official stumpage series. | — | **V** (absence) | — | Use TTPT and FIA/TPO for Georgia. |
| **Pennsylvania Timber Market Report** (Penn State) | Quarterly sawtimber by species, and pulpwood by region. | Web tables. | **V**: Q2 2026 posted 2026-10-01. | Northeast hardwood CAL. | **A clear thin-market example**: northern red oak averaged $472/MBF from only 4 responses. |
| **Ohio Timber Price Report** (Ohio State) | Semiannual (January and July): stumpage and delivered prices, by Doyle rule. | PDF. | **V**: January 2026 report; July 2026 not found. | Central hardwood CAL. | Doyle-rule conversions. |

### 1.10 Markets, economics and corporate data

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **USDA ERS** (Major Land Uses; farm income) | National and state land use, every 5 years. | Downloads. Public domain. | **U** | Long-run land-use DRV. | Infrequent. |
| **Census: New Residential Construction (housing starts) and Construction Spending** | Monthly, national and regional. | API and CSV. Public domain. | **U** (the series are long-running) | **DRV**: the primary demand driver for lumber and OSB. | Revisions. The 2025 government shutdown delayed releases. |
| **Census: County Business Patterns, Economic Census 2022, and AIES (which replaced the Annual Survey of Manufactures)** | Establishments, employment and payroll by NAICS (1133, 321, 322) and county. AIES covers revenue, costs and capital spending. | Census API (`api.census.gov`) and data.census.gov. Public domain. | **V**: AIES replaced the ASM starting with reference year 2023; 2024 AIES released 2026-09-03. | CAL for mill cost structures and county mill counts; SEED for the synthetic mill universe. | Cells are suppressed for confidentiality. AIES is not perfectly comparable with ASM history. Whether NAICS 321 is broken out was not confirmed. |
| **Census USA Trade Online** | Monthly trade by HS code and port. | Free login. | **U** | Trade DRV. | Login required. |
| **BLS: Producer Price Indexes, QCEW, OEWS, CFOI and SOII** | PPI monthly: softwood lumber WPU0811, hardwood lumber, plywood, OSB, wood pulp. QCEW: quarterly county by NAICS. OEWS: wages for logging occupations. CFOI and SOII: logging injuries and fatalities. | BLS API v2; FRED. Public domain. | **V**: about 350 PPIs discontinued in July 2025, but WPU0811 continues (February 2026 value 270.307). | DRV (prices); CAL (labour cost, accident rates for logging safety in the gym). | PPIs are index levels, not $/MBF. Check each series ID against the discontinued list. |
| **EIA: Monthly Densified Biomass Fuel Report (form EIA-63C), plus EIA-923, EIA-860 and MECS** | Pellet production, sales, inventory and **average prices**; 74 reporting manufacturers (July 2026); fuel use at mills. | eia.gov tables and API. Public domain. | **V**: continuing, with an October 2026 release for July data. | DRV for pellet and residue demand in the South; SEED for the locations of pellet plants and wood-fired combined heat and power (CHP). | Only plants with capacity of 10,000 tons/year or more report monthly. Some cells withheld. |
| **USITC DataWeb** | US imports and exports by HTS and month: logs (4403), lumber (4407), OSB (4410), plywood (4412), pellets (4401), pulp (47xx). | Queries without login; the **API needs a Login.gov account**; downloads capped at 300,000 rows. Public domain. | **V** | DRV for Canadian import volumes and export demand. | Quantity units differ by HTS code (m³, kg). Data gets revised. |
| **Commerce ITA and the Federal Register: AD/CVD and Section 232** | Review results, cash-deposit rates, proclamations. | federalregister.gov API. Public domain. | **V**: the AR7 finals (2026-10-19) set the all-others combined rate at 24.75% (CVD 14.11%, AD 10.64%). The CVD rate was amended effective 2026-11-18 (new figure not captured). Section 232 adds 10% on softwood lumber. AR8 (2025 entries) began 2026-03-09. | DRV (the tariff wedge in the US–Canada lumber market); scenario inputs. | Company-specific rates differ. Rates are retroactive in effect because final rates true up cash deposits. |
| **FRED** (Federal Reserve Bank of St. Louis) | A mirror of BLS, Census and Fed series. | API with a free key. | **V** | The convenient way to ingest DRV series. | Some series carry third-party copyright. Follow FRED's terms per series. |
| **SEC EDGAR, plus SEDAR+ for Canadian issuers** | 10-K, 10-Q and 40-F filings; XBRL "frames" API. Companies: Weyerhaeuser, Rayonier (after the PotlatchDeltic merger), LP, Boise Cascade, UFP, International Paper, Smurfit Westrock, PCA, Mercer; West Fraser (40-F); Canfor and Interfor (on SEDAR+). | Public. EDGAR asks for a declared User-Agent and at most 10 requests per second. | **V**: the Rayonier merger closed 2026-01-30. Canfor closed Fox Creek (announced 2026-07-28). | **CAL**: realized log and lumber prices by region, harvest volumes, cost per ton, timberland $/acre in deal disclosures. | Segment definitions change after M&A (Rayonier and PotlatchDeltic restate). Canadian issuers report in CAD and metric units. |
| **AF&PA, APA, WWPA** | Paper and packaging statistics; engineered-wood and structural-panel statistics; western lumber statistics. | Mostly member-only or paid; free headline press releases. | **U** | Headline VAL only. | Do not scrape member reports. |
| **CME lumber futures (LBR)** | Daily settlements and delayed quotes. | CME website shows delayed data free; history through DataMine is paid. | **U** | Display-only VAL. | **Redistribution is prohibited without a licence.** |
| **Paid sources to avoid as primary inputs** | Timber Mart-South; Random Lengths and FEA (Fastmarkets); Forest2Market; Forisk; Fastmarkets RISI; NCREIF Timberland Index; Log Lines; Madison's; Hardwood Market Report. | Licensed. | — | Use the proxies in §3. | Many free extension reports republish Timber Mart-South data (see §4). |

### 1.11 Carbon and certification

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **CARB compliance offset program** (ARB Offset Credit Issuance table; US Forest Projects Protocol 2015) | Issuances by project, vintage and protocol; invalidations. | Excel table updated twice a month; quarterly compliance-instrument reports. Public. | **V**: Q1–Q3 2026 reports posted. | CAL for improved-forest-management (IFM) carbon revenue timing and buffer contributions. | Issuance is not price. Buffer pools and reversals (wildfire) matter. Project documents live on the CAR and ACR registries. |
| **Climate Action Reserve and American Carbon Registry** (APX-hosted registries) | Project listings, plan documents, verification reports. | Public web registries (PDF and CSV listings). | **U** | CAL for IFM baselines, common-practice values and crediting curves. | The documents are copyrighted. Extract facts and do not redistribute PDFs. |
| **Verra registry** | Project documents and issuances (VCS). | New registry launched 2026-07-27 (S&P Global). No bulk export; transaction APIs planned for Q4 2026 to Q2 2027. | **V** | Low priority for US and Canadian timberland. | The Verra terms restrict reuse. Migrated data can contain discrepancies. |
| **FSC certificate database** | Certificate holders, scope, area. | search.fsc.org is in **beta**; the official launch is delayed into late 2026; the old dashboard remains. | **V** | SEED for the certified share of the synthetic landbase; a certification-premium constraint. | Export features have changed repeatedly. FSC terms bar bulk commercial reuse. |
| **SFI database** (sfidatabase.org) and audit summaries | Certified organizations; acreage in public audit summaries. | Web; some areas need login. | **P** | Same as FSC. | Hard to export. |
| **EPA greenhouse-gas inventory (LULUCF chapter); USFS WO-103; University of Maryland GHGIA** | National forest carbon flux. | PDF and CSV. | **P**: EPA's latest found edition is 2025 (1990–2023). WO-103 (July 2026) covers 1990–2024. UMD GHGIA 2026 (1990–2024) is independent. | VAL for carbon accounting. | **Which source is authoritative is now ambiguous.** Do not mix editions. |

### 1.12 Regulation, environment and safety

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **EPA ECHO, FRS and NPDES discharge monitoring reports** | Facility register with NAICS codes; permits; compliance; effluent. | ECHO web services and bulk downloads. Public domain. | **U** (long-running) | **SEED for the mill universe** (pulp, sawmill and panel facility locations from NAICS 321 and 322); CON (permit status). | NAICS codes on facilities are noisy. Closed mills linger in the register. |
| **TRI and NEI** | Annual chemical releases (TRI); triennial air emissions (NEI). | Bulk files. Public domain. | **U** | Proxies for mill scale and environmental constraints. | NEI lags. |
| **GHGRP facility data** (including pulp and paper, subpart AA) | Facility CO₂, biogenic CO₂, fuel use. | FLIGHT and Envirofacts. Public domain. | **V**: the reporting-year 2025 deadline moved to 2026-10-30. The September 2025 proposal to remove most subparts is **not final** as far as found. | Proxy for pulp-mill throughput (biogenic CO₂ tracks pulp production). | **The series may end after reporting year 2024 or 2025**, so archive it now. |
| **USFWS ECOS critical habitat and IPaC** | Critical-habitat polygons and species ranges. | Downloads and services. Public domain. | **U** | CON: red-cockaded woodpecker in the South; northern spotted owl and marbled murrelet in the PNW; northern long-eared bat (endangered since 2023, which limits harvest timing in the East). | Ranges are not occupancy. Rules change. |
| **National Wetlands Inventory** (USFWS) | Wetland polygons. | Mapper and downloads. Public domain. | **U**: no program-specific status found for 2025–2026. | CON (wet-season operability; 404(f) context). | Vintage varies (1970s–2020s). |
| **US Army Corps of Engineers regulatory data (permit decisions, RIBITS mitigation banks)** | Section 404 permits; mitigation banks. | Web databases. | **U** | CON (road crossings); ecosystem-service revenue (mitigation credits). | Silviculture is largely exempt under 404(f) when BMPs are followed. |
| **OSHA establishment injury data (Injury Tracking Application) and enforcement data; BLS CFOI and SOII** | Form 300A summaries; inspections; fatality rates for logging. | DOL enforcement-data catalog; BLS. | **U** | CAL for accident hazard in the logging-contractor agents. | Small firms are under-represented. |
| **FMCSA MCMIS census, inspections and crashes** | Carrier registry with fleet size; inspection and crash records. | Bulk files and QCMobile API. | **U** | SEED for log-truck carrier populations; CAL for crash hazard. | Commodity fields are self-declared. |
| **State BMP implementation monitoring** (Southern Group of State Foresters framework) | Periodic state surveys. | PDFs. | **V**: Georgia 2025 (96.76% on 271 sites); East Texas 88.2% (142 sites, 2023–2025). | CAL for compliance-cost and violation-rate parameters. | Scoring is not comparable across states. |

### 1.13 Canada: federal

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **National Forest Inventory (NFI)** (CFS, with provinces) | Photo plots on a 2×2 km grid and about 1,100+ ground plots. T0 baseline 2000–2006; T1 remeasurement 2007–2017; T2 from 2018, in progress. | nfi.nfis.org statistics tables (OGL-Canada). Plot-level data by registration or request. | **V**: ground-plot dataset listing modified 2026-04-17; T2 in progress. | CAL and VAL for national and provincial totals; growth from remeasured ground plots. | **Plot locations are confidential.** Sparse in managed BC compared with provincial inventories. |
| **SCANFI v2** (CFS) | Canada, 30 m, around 2020: land cover, height, crown closure, biomass, species percentages. | Open Government Portal (GeoTIFF). OGL-Canada. | **V**: v2 update report January 2026 (uses T1 photo plots). | SEED for the forest mask and species mix in BC and the boreal zone. | Single epoch. Calibrated only to T1 photo plots. |
| **NTEMS** (CFS Pacific; Hermosilla, White, Wulder) | Canada, 30 m: annual forest change from 1985; structure (height, cover, AGB, 2022); annual leading species 1984–2022. | NFIS open data and the federal portal. OGL-Canada. | **P**: species 1984–2022 and 2022 structure confirmed; the latest change-year release not confirmed. | SEED (stand age from disturbance year, species); CAL. | The Landsat-derived height and volume are modelled, not measured. |
| **CanLaD** (CFS Laurentian; Guindon et al.) | Canada, 30 m, disturbance type and year (fire, harvest, insects including defoliation, windthrow); v1 1985–2024, v1.1 1985–2025; pre-1985 back to 1965. | NRCan download server; open portal. OGL-Canada. | **V**: v1.1 readme dated 2026-05-08 (adds a Sentinel-2 step that cuts false positives in the defoliation classes). | SEED (disturbance history, stand age); CAL (harvest and fire rates). | Partial harvest is often missed. Defoliation classes are noisy (hence the v1.1 fix). |
| **National Forestry Database (NFD)** (Canadian Council of Forest Ministers, CCFM) | By province and year: harvest volume and area by tenure, silviculture (planting, site preparation), fire, pests, revenues. | nfdp.ccfm.org tables; Zenodo archive. | **P**: Zenodo archive updated 2026-04-17; the live site was not reached. Updated about every 2 years with a 14-month lag. | DRV and VAL for provincial harvest and planting. | Provincial definitions differ, and there is a lag. |
| **State of Canada's Forests** (NRCan, annual report) | National indicators. | PDF and statistics profile. | **V**: 2025 edition published. | VAL for the gym narrative. | Secondary compilation. |
| **Statistics Canada** (table 16-10-0017-01 lumber production and shipments; manufacturing and logging surveys; CIMT trade) | Lumber monthly by province and species group. | Tables and API. Statistics Canada Open Licence. | **V**: May 2026 data released around 2026-08-06 (3.87 million m³ production); later months likely published but not confirmed. | DRV for Canadian lumber supply; VAL for the BC mill module. | Not seasonally adjusted; revised; metric units. |
| **CWFIS: national fire database (NFDB), NBAC, hotspots and fire danger** (CFS) | NFDB points and polygons from the 1950s; National Burned Area Composite (NBAC) from 1972 to present; daily fire weather. | CWFIS datamart. OGL-Canada. | **U**: the search did not reach the CWFIS pages. | CAL and DRV for fire regimes in BC. | NBAC is finalized only after the season. Older perimeters are crude. |
| **CanElevation** (NRCan: lidar point clouds and HRDEM) | Wherever provincial and federal lidar exists. | Open portal; S3 and COG. OGL-Canada. | **V**: free under OGL-Canada. | SEED (terrain, canopy height model); CON (steep-slope logging). | Patchy coverage and mixed vintages. |
| **Softwood lumber trade data** (StatCan CIMT; ISED Trade Data Online; Global Affairs Canada; BC monthly forest-product exports) | HS 4407 exports. | Free tables and PDFs. | **V** for BC monthly export reports. | DRV for export flows and duty exposure. | Valuation is in CAD. |
| **National Inventory Report (LULUCF) and CBM-CFS3** | Managed-forest carbon. | ECCC and NRCan. | **U** | VAL for Canadian carbon. | Managed-forest definition. |

### 1.14 Canada: provinces

| Source (owner) | Coverage, resolution, cadence | Access, format, licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **BC Vegetation Resources Inventory (VRI), rank 1 layer** (BC Forest Analysis and Inventory Branch) | Province-wide photo-interpreted polygons (species, age, height, crown closure, site index, VDYP-projected volume). Updated each year for depletions and projected to January 1. | BC Data Catalogue (geodatabase, WMS). OGL-BC. Historical 2002–2022 is a separate dataset. | **V**: "VRI 2024 R1" is in the catalogue; a 2025 R1 was not confirmed. Data standards updated 2025-10-28. | **SEED for BC stands**; CAL with ground samples. | **Photo-interpreted, with vintages ranging from the 1960s to the 2020s.** Attributes are projected, not re-measured, so accuracy decays with time since interpretation. Mixes standards (legacy forest cover versus VRI). Volumes come from VDYP. |
| **BC RESULTS** (openings, activity treatment units, forest cover silviculture, planting) | Silviculture obligations and activities since about 1987. | BC Data Catalogue; `bcdata` R package. OGL-BC. | **V**: published. A catalogue display issue showing 2023 as "current" was noted during an upgrade. | SEED (regeneration history; free-growing status); CAL (planting density, survival, regeneration delay). | Licensee-reported. Mixed geometry quality. |
| **BC Consolidated Cutblocks; Forest Tenures (FTEN)** | Cutblock polygons with harvest year from about 1900 to present; tenure cut permits and roads. | BC Data Catalogue. OGL-BC. | **U** (long-standing) | SEED (cutblock history); CON (tenure). | Block dates come from several sources and carry some uncertainty. |
| **BC Harvest Billing System (HBS)** | Scale volume, species and grade, and stumpage billed, by mark and licence. | Public HBS queries and reports. | **P**: system page updated 2025-11-18; public query capability not re-verified. | **CAL for BC log grade mixes, actual harvest and stumpage paid.** | Scale data reflects billing rules (waste, grade definitions). |
| **BC Timber Sales (BCTS) auction results and reports** | Per-licence bidder counts, issued volume and maximum bids; quarterly "volume auctioned" reports. | BC Bid portal; PDF reports. | **V**: FY2026 Q2 and Q3 reports include rows per licence (for example, one with 7,978 m³ issued on 2025-09-25). | **CAL for BC competitive stumpage, which feeds the Market Pricing System.** | Bonus bids with upset prices. Thin markets by area. |
| **BC Interior and Coast Appraisal Manuals (2026), tabular and controlled-recreation-area rates** | Market Pricing System equations; cost estimates for logging, roads, haul and silviculture; species and grade adjustments. | PDFs (for example `iam_2026_master_b.pdf`; coast instructions for 2026). | **V** | **CAL for phase costs and haul cost by distance**: the best free logging-cost tables in North America. | Policy-adjusted. Must be re-implemented for each manual year. |
| **BC timber supply reviews and allowable annual cut (AAC) determinations** | Analysis inputs by timber supply area (TSA) and tree farm licence (TFL): netdowns, yield curves, AAC rationale. | PDF data packages. | **U** | CAL for long-run sustainable supply; CON (AAC caps). | Inputs differ by TSA. |
| **BC ground plots** (growth and yield samples, VRI ground plots, change monitoring) | Plot-level data. | Open Canada (growth and yield samples; public forest-inventory ground plots). OGL-BC. | **V** (listings exist) | CAL for VDYP and FVS-BC fits; VAL. | Plot designs differ by program. |
| **LidarBC** | Point clouds (LAZ) and derived DEMs; expanding coverage. | LidarBC open portal (tile downloads). | **P**: portal live; licence not stated in the results (likely OGL-BC). | SEED (canopy height, terrain); CON (cable-logging ground). | Confirm the licence. Vintages vary. |
| **Alberta Vegetation Inventory (AVI) Crown; Derived Ecosite Phase; timber dues** | AVI photo-interpreted polygons (Crown land). Monthly dues indexed to market (coniferous lumber, pulp and roundwood total $8.26/m³ for June 2026). | Open Alberta (OGL-Alberta); dues on alberta.ca. | **V** for dues (2026) and licence; **P** for AVI currency (metadata dated 2022). | SEED (Alberta analog); DRV (the dues index is a free lumber-price proxy). | AVI on forest management agreement areas is produced by licensees, so completeness varies. |
| **Saskatchewan inventory** | The older SFVI (1996–2008 imagery) is **restricted**; the newer FRI raster products (volume, basal area, stems per hectare) are open. | Open portal (FRI); request (SFVI). | **V** | Boreal analog. | Restricted use for SFVI. |
| **Manitoba** | Forest dues schedules (2026–2027, including kraft pulp). | PDFs. | **V** (dues) | Dues indices. | The forest lands inventory download was not verified. |
| **Ontario Forest Resources Inventory (eFRI)** | Photo-interpreted polygons; Term 2 runs 2018–2028; leaf-on single-photon lidar (SPL) at 25 or more points/m² with derived DTM, CHM and raster metrics. | Ontario Data Catalogue (OGL-Ontario), tile downloads. | **V**: SPL lidar dataset validated 2025-06-03; T2 inventory listed. | SEED (Great Lakes–St. Lawrence and boreal analogs); lidar–inventory fusion methods. | Polygon vintages vary by management unit. |
| **Ontario forest management plans, historical annual reports, Crown timber charges** | Plan documents; harvest and renewal by management unit; stumpage matrix (minimum price plus a residual value that moves monthly), renewal rates. | e-FMP; Ontario Data Catalogue (XLSX). | **V**: 2026-27 charges posted (stumpage matrix 2026-05-29). | CAL (harvest versus plan); DRV (the residual value is a lumber-price-indexed proxy). | Residual-value formulas depend on product sector. |
| **Québec: carte écoforestière à jour; sample plots (PET, PEP); LiDAR** (MRNF) | Polygons updated each year for disturbances (provincial GeoPackage about 11.9 GB); 4th-inventory temporary plots (2004–2018); permanent plots; LiDAR derivatives. | Données Québec. **CC BY 4.0.** | **V**: map dataset modified 2026-06-19. | SEED and CAL for eastern boreal and mixedwood analogs. | French schema. Releases arrive in summer. The site-quality-index plots (1999–2009) are frozen. |
| **Québec BMMB (Bureau de mise en marché des bois)** | Public timber auctions (about 25% of public-forest timber); auction results; stumpage values extended to other areas by model. | bmmb.gouv.qc.ca and encheres.forets.gouv.qc.ca; annual and 5-year summaries. | **P**: the 2018–2023 five-year summary and the 2025–26 guides were found; current auction-level results not confirmed. | CAL for an auction-based stumpage model. | Auction prices then go through a valuation model before setting non-auction stumpage. |
| **New Brunswick** (Crown timber royalties; inventory and lidar on GeoNB) | Royalty rates for 2025–26. | gnb.ca; GeoNB. | **V** (royalties); **U** (GeoNB inventory) | Acadian analog; royalty DRV. | — |
| **Nova Scotia** (forest inventory; Registry of Buyers) | Inventory cycles 1–4 plus a "current" version; county downloads. The Registry of Buyers report (2026, covering calendar 2025) gives provincial harvest by product and species type, imports and exports, and a 1992–2025 history. | novascotia.ca. | **V** | **VAL for wood flows** (a rare complete buyer-reported census). | Species type is only softwood or hardwood. |

### 1.15 Growth, yield, landscape, fire and carbon models

| Model (owner) | Scope | Access and licence | Status as of 2026-11-27 | FrankenForestry use | Gotchas |
|---|---|---|---|---|---|
| **Forest Vegetation Simulator (FVS)** (USFS) | Individual-tree, distance-independent model. Variants include SN (South), PN, WC, EC, NC, CA, SO, IE, BM, CR, UT, TT, CI, EM, KT, WS, LS, NE, CS, AK, ON (Ontario) and BC (FVS-BC, UBC), plus ORGANON-based OC and OP. Fire and Fuels and economics extensions. | GitHub `USDAForestService/ForestVegetationSimulator` and the interface repo; open-fvs (SourceForge); FVS-Online. Open source. | **V**: September 2026 release (bulletin dated 2026-09-30). | **The core growth engine for gym stands**; pair with TreeMap tree lists. | Official binaries are Windows-first (fvs2py notes that the library release is Windows-only). FVS-SN is weak for intensively managed loblolly plantations. Calibrate with FIA remeasurements. |
| **ORGANON** (Oregon State) | Douglas-fir and mixed conifer in the PNW and SW Oregon; intensive management. | Free download; embedded in FVS OC and OP. | **U** (no change expected) | PNW plantation growth. | Version drift between stand-alone ORGANON and the FVS-embedded variants. |
| **CONIFERS** (USFS Pacific Southwest Station) | Young plantations with competing vegetation, northern California and SW Oregon. | Free. | **U** | Early-plantation competition. | Regional. |
| **PTAEDA4** (Virginia Tech Forest Modeling Research Cooperative, FMRC) | Loblolly plantation individual-tree model. | **Not free** (a historical price of about $295; member cooperative). | **V** (paid) | Avoid. | Free alternatives: FVS-SN calibrated to FIA plantation plots; published yield equations from PMRC and FMRC technical reports (equations only); the University of Florida loblolly carbon model (licence unverified); 3-PG. |
| **3-PG and r3PG** | Process-based stand model for climate-sensitive growth. | CRAN `r3PG` (GPL-3). | **U** | Climate-scenario growth multipliers. | Needs parameterization; copyleft. |
| **"SiMBOL"** | No model by this name was found. | — | **V** (not found) | — | Possibly confused with SIMPPLLE (USFS landscape model) or SORTIE-ND. Flag for whoever proposed it. |
| **BC TIPSY 4.7, TASS, VDYP7 (and VDYP8 in development)** (BC ministry) | Managed-stand yield (TIPSY, from TASS); natural-stand yield (VDYP). | Free downloads (TIPSY under a use policy); VDYP7 console; GitHub `bcgov/nr-vdyp`. | **V**: TIPSY v4.7 (2025-04-30); VDYP7 current; nr-vdyp exists (scope unconfirmed). | **BC yield curves for the gym**, consistent with VRI. | TIPSY's use policy limits redistribution of software; outputs are generally fine. VDYP is tied to VRI attributes. |
| **Ontario models** | FVS-ON variant; provincial yield curves. | FVS; provincial documents. | **U** | Ontario analog. | — |
| **Artémis-2014 and Natura-2014** (MRNF Québec, on Capsis) | Individual-tree (Artémis) and stand-level (Natura) models used for Québec's allowable-cut calculation. | Free download (Capsis, open platform); Artémis version 4.3.0. | **V** | Eastern boreal and mixedwood growth. | No explicit open-source licence found for Artémis itself. |
| **LANDIS-II** | Landscape succession and disturbance, with many extensions. | GitHub (LANDIS-II Foundation), open source. | **U** | Landscape-scale dynamics validation. | Extension versions must be pinned. |
| **iLand** | Individual-based landscape model. | GPL. | **U** | Research comparison. | Copyleft. |
| **FlamMap (with FARSITE and MTT), FSim, BehavePlus, FireFamilyPlus** (Missoula Fire Lab) | Fire behaviour, growth and probability. | Free downloads (FSim is research-only). | **U** | The fire module (FlamMap on LANDFIRE fuels). | Windows. FSim is not openly distributed, so use the published FSim outputs instead. |
| **Cell2Fire** | Cellular fire-spread simulator (Canada and Chile). | GitHub, open source. | **U** | Fast fire-spread engine for gym scenarios. | Check the licence. |
| **Prometheus, W.I.S.E. and FireSTARR** (CFS and partners; Canadian FBP and FWI systems) | Prometheus is deterministic and Windows-only, and **no longer updated**. W.I.S.E. is its successor ecosystem. FireSTARR is probabilistic. | CWFIS documentation. | **V** for Prometheus status (CFS infographic, April 2026). | Fire behaviour in BC; use cffdrs (R) for FWI and FBP. | Licences for WISE and FireSTARR not confirmed. |
| **CBM-CFS3 and libcbm** (NRCan) | Canadian forest-carbon accounting. | Free; libcbm is open source. | **U** | Carbon ledger for Canadian tracts. | Parameter sets differ by ecozone. |

### 1.16 Other sources

| Source | Notes | Status |
|---|---|---|
| **USDA NASS Census of Agriculture** | Woodland acres on farms and forest-product sales; every 5 years (2022; the next is 2027). Minimal value. | **U** |
| **DOE 2023 Billion-Ton Report (BT23)** | Forestry download on the Bioenergy Knowledge Discovery Framework (BioenergyKDF); ForSEAM and BioSUM outputs; harvest and chipping costs by region and system; some datasets CC0. | **V**. CAL for residue supply curves and harvest-system costs. |
| **Hurricane timber-damage assessments** (state forestry agencies) | Alabama: Hurricane Isaias (2026 storm; the 2020 name list is reused) caused about 2.5 million tons and $33.5M of damage (October 2026). North Carolina, Hurricane Helene (2024): 822,000 acres and $214M. Tennessee, Helene: $59.9M. Georgia, Idalia (2023): $9.26M. The USFS Southern Research Station is improving these assessments with FIA data. | **V** (the Alabama 2026 figures come from news reports of the Alabama Forestry Commission). CAL for wind-damage functions and salvage-price shocks. |
| **University and extension datasets** | Free: Oregon State (ORGANON, CIPS reports), H.J. Andrews LTER (CC BY), Hubbard Brook (open data), USFS experimental forests (RDA), and the Montana BBER harvest and mill reports (mill surveys for western states). Member-only: Virginia Tech FMRC, UGA PMRC, the NCSU Forest Productivity Cooperative, the UW Stand Management Cooperative. | **P**. Note that BBER's western mill census reports (for example *Oregon 2022*, published April 2025) list county raw-material volumes and are excellent for CAL. |

---

## 2. (a) M0 public-data lane: the 15 highest-leverage sources for the US South and BC/PNW

Ranked by how much grounded realism each adds to a synthetic world per unit of engineering effort.

| Rank | Source | Role | Why it leads | First ingest (M0 scope) |
|---|---|---|---|---|
| 1 | **FIADB with EVALIDator and FIADB-API** | SEED, CAL, VAL | The only consistent, remeasured, probability-sampled tree-level data across the US. It is the backbone for growth, mortality, removals and ownership. | SQLite for 4 Southern states (Georgia, Alabama, Mississippi, Texas) plus Oregon and Washington. A frozen EVALID set. A pull of 50 EVALIDator targets. |
| 2 | **TreeMap 2023** | SEED | Puts FIA tree lists into a 30 m spatial landscape, which a synthetic tract can sample from directly. | Clip two 250,000-acre analog landscapes: one in the Southern coastal plain, one in the Oregon Coast Range. |
| 3 | **FVS** (SN, PN and WC, BC, and the ORGANON variants) | Model | An open-source, regionally calibrated growth engine that accepts TreeMap and FIA tree lists. | Build SN and PN on Linux. Golden-test against the published example keyword files. |
| 4 | **SSURGO and gSSURGO** (`forprod` table plus forestry interpretations) | SEED, CAL, CON | Site index drives yield. The operability interpretations drive seasonal access and logging cost. | Soil Data Access queries for map units in the analog landscapes. Map the interpretations to operability seasons. |
| 5 | **LANDFIRE (EVT, FBFM40, canopy fuels, disturbance) with LCMS** | SEED, CON | Cover type, fuels and 40 years of disturbance history, which sets stand age where FIA is silent. | LF 2024 rasters plus LCMS v2025-11 change for both analog landscapes. |
| 6 | **BC VRI R1 with RESULTS and Consolidated Cutblocks** | SEED, CAL | A complete BC stand inventory plus silviculture history. TreeMap has no BC equivalent. | One BC Interior timber supply area (for example Kamloops or Prince George) and one Coast TSA. |
| 7 | **3DEP lidar, LidarBC and CanElevation** | SEED, CON | Terrain (slope, which separates cable from ground-based logging), canopy height, road grades. Ground truth for synthetic structure. | Derive DTM, CHM and slope classes per analog landscape. Store per-tile vintage and quality level. |
| 8 | **TPO and state wood-flow analyses** | CAL, VAL | Mill demand by product and the geography of procurement sheds. Calibrates where the wood goes. | 2024 Alabama and South Carolina wood flows. Pacific Northwest TPO and the BBER mill census for Oregon and Washington. |
| 9 | **The mill universe: EPA FRS, ECHO and GHGRP; EIA-63C, -860 and -923; BC mill lists; Census County Business Patterns** | SEED | Free mill locations and capacity proxies. No single free mill database exists. | Build a mill table (location, type, capacity proxy, status) for the analog regions, with 2025–2026 closures applied. |
| 10 | **South stumpage: Texas Timber Price Trends, plus Louisiana severance values and the LDAF quarterly** | CAL, DRV | Free primary price series for pine sawtimber, chip-n-saw and pulpwood. | Digitize TTPT 2010–2026 and the Louisiana 2015–2026 values. Build a South stumpage index with uncertainty bands. |
| 11 | **PNW and BC prices: BCTS results, Interior and Coast Appraisal Manuals 2026, HBS; Washington DNR sale results and DOR stumpage tables; Idaho results** | CAL, DRV | Sale-level bids and explicit cost equations for logging, haul and roads. | Parse 2022–2026 Washington DNR results and the BCTS quarterly reports. Implement the haul and phase-cost tables from the 2026 Interior Appraisal Manual. |
| 12 | **SEC EDGAR and SEDAR+ filings** | CAL, VAL | Realized log and lumber prices, harvest volumes, costs and timberland deal $/acre from actual operators. | XBRL plus parsing of the management discussion for Weyerhaeuser, Rayonier, LP, West Fraser, Interfor and Canfor, 2015–2026. |
| 13 | **Fire risk: Wildfire Risk to Communities (FSim), MTBS, CWFIS/NBAC, FIRMS** | CAL, VAL | Burn-probability priors plus observed fire sizes and severity, for the fire hazard in the PNW and BC. | FSim burn probability and conditional flame length for the Oregon analog. MTBS perimeters from 1984. NBAC for the BC analog. |
| 14 | **Weather and wind: Daymet, PRISM 800 m, gridMET, HURDAT2 and Storm Events** | DRV | One climate driver across the US and BC (Daymet), plus hurricane and ice hazards for the South. | Daymet for 1980–2024 for both regions. HURDAT2 return periods for the Southern analog. |
| 15 | **Macro and trade: Census housing starts and construction spending, BLS PPI (via FRED), USITC DataWeb, StatCan 16-10-0017, Federal Register AD/CVD and Section 232** | DRV | The demand and tariff environment that sets lumber and log prices. | A monthly driver panel from 2000 to 2026 with tariff-regime dummy variables: AR1–AR7 rates, Section 232 from 2025-10-14, and the cabinet step-up on 2027-01-01. |

Next candidates (ranks 16–20): Hansen GFC and HLS, for detecting harvest cadence; IDS and BC aerial overview surveys, for insect hazard; PAD-US and NCED, for public and easement masks; NWOS, for owner behaviour; DOE BT23, for residue supply curves.

---

## 3. (b) What is not freely available, and the best free proxy

| Not free (or restricted) | Typical source | Best free proxy and how to use it |
|---|---|---|
| Southern stumpage by product and sub-region | Timber Mart-South (quarterly) | Texas TTPT (primary), Louisiana LDAF quarterly and severance values, FIA/TPO removals, and the realized Southern log prices in Weyerhaeuser and Rayonier 10-Ks. Treat the Mississippi State and UADA summaries, which are TMS-derived, as check-only. |
| Delivered log prices at mill gate | Forest2Market; TMS delivered prices | Build bottom-up: stumpage proxy plus a cut-and-haul cost. The cost comes from the BC Appraisal Manuals, BT23 harvest-system costs and published logging-cost studies (Treesearch), plus EIA diesel prices. Idaho IDL "net sale value" for the Inland West. |
| Lumber prices (framing composite, by item) | Random Lengths; CME history | BLS PPI WPU0811 and its components; realized lumber prices in the West Fraser, Interfor and Canfor filings; Alberta timber dues and the Ontario residual value (both indexed to lumber prices); delayed CME settlements for display only. |
| OSB and plywood prices | Random Lengths; APA | PPIs for plywood and OSB; LP's and Boise Cascade's disclosed average OSB and plywood prices. |
| Pulp and containerboard prices | Fastmarkets RISI | PPI for wood pulp and paperboard; BLS import price indexes; Manitoba kraft dues schedule; IP, PCA and Smurfit Westrock filings. |
| Mill database (capacity, consumption) | Forisk; Fastmarkets RISI; Forest2Market | EPA FRS, ECHO, GHGRP and TRI; EIA-63C, -860 and -923; Census County Business Patterns counts; BBER mill censuses for western states; state industry directories; TPO aggregates; company filings for capacity. |
| Timberland transaction prices and returns | NCREIF Timberland Index; private broker data | Deal disclosures in SEC filings (for example the Rayonier–PotlatchDeltic merger proxy); state trust land sales; Forest Legacy and easement appraisals in public funding records; county sales where recorded. |
| Logging and haul costs | Forest2Market; contractor surveys | BC Interior and Coast Appraisal Manual cost tables; BT23 harvest-system costs; FPL and Southern Research Station cost studies; QCEW and OEWS wages; FMCSA fleet data. |
| Exact FIA plot coordinates | FIA Spatial Data Services agreement | Public perturbed coordinates plus TreeMap imputation. Do not attempt de-fuzzing. |
| Individual-mill TPO data | Confidential | State wood-flow analyses and county-level TPO. |
| Private industrial cruise and inventory data | Owners and consultants | FIA plus lidar-derived structure, TreeMap, BC VRI. |
| Hardwood lumber prices | Hardwood Market Report | PPI hardwood lumber; the Pennsylvania and Ohio timber reports. |
| Pellet spot prices | Argus | EIA-63C average sales price (domestic and export). |
| Offset credit prices (over the counter) | Brokers; Xpansiv | CARB allowance auction settlement prices; Washington Cap-and-Invest auction results; CARB offset issuance volumes. |
| Nationwide parcels | Regrid; LightBox | Free statewide parcel layers (with owner names stripped); PAD-US; FIA ownership-group codes; NWOS size distributions. |
| Sub-meter commercial imagery | Maxar; Planet | NAIP; Sentinel-2; HLS; the Meta/WRI canopy height model (derived from Maxar, CC BY). |
| PTAEDA4 and cooperative plantation datasets | Virginia Tech FMRC; UGA PMRC | FVS-SN calibrated to FIA plantation conditions; published yield equations (as equations only); 3-PG. |
| Forecasts of housing starts | Private economists | Fannie Mae, MBA and NAHB headline forecasts; RPA scenario paths. |

---

## 4. (c) Licensing hazards when redistributing derived datasets

FrankenForestry will publish synthetic worlds, calibrated parameters and possibly derived rasters. These are the main hazards:

1. **US federal data is public domain, but not everything on a federal portal is.** Federal works (17 U.S.C. 105) are free to reuse. Some federal-hosted layers carry explicit licences: NIDRM 2012 is CC BY 4.0 on ArcGIS Hub, and the Wildfire Risk to Communities burn-probability service is CC BY 4.0. PAD-US mixes in data from non-governmental partners. **Rule:** record the licence per dataset in a provenance registry; never assume a licence from the domain.
2. **Confidentiality-protected data must not be reversed.** FIA true plot locations are protected by 7 U.S.C. 2276, and TPO mill-level and NWOS respondent data are confidential. Derived products must not enable re-identification. Specifically, do not publish an "FIA plot finder" that matches fuzzed plots to lidar or NAIP. **Rule:** publish only aggregates or synthetic draws, and keep the FIA PLT_CN-to-pixel join internal.
3. **Canadian open-government licences require attribution and exclude some content.** OGL-Canada 2.0, OGL-BC, OGL-Alberta, OGL-Ontario and the Statistics Canada Open Licence all require an attribution statement. They exclude personal information, third-party rights and official symbols, and bar any implied endorsement. Québec data is CC BY 4.0. **Rule:** ship a NOTICE file with per-source attribution strings, and do not use provincial crests or logos.
4. **The Copernicus licence requires a notice.** Redistributed derivatives must state "contains modified Copernicus Sentinel data [year]."
5. **CC BY 4.0 datasets** (Hansen GFC, the Meta/WRI canopy height model, NIDRM 2012, Wildfire Risk to Communities burn probability) require attribution and an indication of changes in every derivative.
6. **OpenStreetMap is ODbL, which is share-alike.** If OSM roads go into a published road-network database, ODbL share-alike may apply to that database. **Rule:** prefer USFS EDW roads, TIGER, the Canadian National Road Network, BC's Digital Road Atlas and FTEN roads. If OSM is used, isolate it.
7. **Google Earth Engine terms.** Use is free for non-commercial or research purposes. **Commercial use needs a paid licence**, and outputs created in Earth Engine are bound by Google's terms. **Rule:** pull production data from source servers, AWS Open Data or the Planetary Computer, not Earth Engine.
8. **Licensed price data republished by extension services.** Mississippi State, UADA and possibly other Southern reports carry Timber Mart-South data. Storing or redistributing their series reproduces a licensed product. **Rule:** use them only as plausibility bounds; never ship their numbers in gym data or fit published parameters directly to them. The same applies to CME and Random Lengths figures quoted in FPL reviews.
9. **Market data from exchanges** (CME, including delayed data) cannot be redistributed or stored as a dataset without a licence.
10. **Registry and certification documents.** CAR, ACR and Verra project documents are the developers' copyrighted work, and the registries' terms restrict bulk reuse. FSC and SFI databases restrict bulk commercial reuse and use of their trademarks. **Rule:** extract facts and cite them; do not mirror the PDFs or database exports.
11. **Parcels and personal information.** Owner names and mailing addresses in parcel data and current-use rolls are personal information, and some counties also restrict commercial use. **Rule:** use parcel geometry and acreage only, with synthetic owners.
12. **Copyleft software.** iLand and r3PG are GPL. Linking or modifying and then distributing them can create source-disclosure obligations. FVS and LANDIS-II are open source (check each repository's licence file). TIPSY is distributed under a ministry use policy. PTAEDA4 is proprietary. **Rule:** run copyleft models as separate processes behind file or IPC boundaries, and record the licences in an SBOM.
13. **Indigenous data sovereignty.** First Nations data (Canada, under OCAP principles) and tribal forest data (US) are often excluded from public series; Washington's tribal harvest, for example, is not available. **Rule:** never attribute synthetic harvests, tenures or values to real Nations or reservations. Use clearly synthetic analog geographies.
14. **Real-entity realism.** A gym world seeded from Weyerhaeuser's or Rayonier's disclosures must not present synthetic numbers as those companies' actual data. **Rule:** use anonymized analog companies ("Analog-SouthREIT-A"), with a provenance note.
15. **The terms themselves change** (FSC exports, Verra APIs, USITC login, PRISM). **Rule:** snapshot the terms of use with every ingest and keep a hash.

---

## 5. Cross-cutting ingestion conventions (recommended)

- **Freeze vintages.** Store FIADB as of a date with its EVALID set, LANDFIRE as LF 2024, TreeMap as 2023, NLCD as Collection 1.1, LCMS as v2025-11, and so on. The gym's "world seed" should list the exact vintages it used.
- **Keep a provenance ledger.** For each dataset, record URL, retrieval date, checksum, licence and attribution string, role (SEED, CAL, VAL, DRV, CON), and known biases.
- **Use the observation-versus-model flag.** FIA, MTBS, HBS and sale results are observations. TreeMap, BIGMAP, NIDRM, FSim, NTEMS and VDYP projections are models. Calibrate to observations and use the models as priors.
- **Hold out validation data.** Reserve for VAL: selected EVALIDator state totals; BCTS and Washington DNR sale results after 2024; the Nova Scotia Registry of Buyers; MTBS and NBAC from 2020 onward.
- **Treat thin markets explicitly.** Carry the number of observations wherever a report gives it (Pennsylvania Q2 2026 red oak had n = 4). Fit price-dispersion models, not point prices.
- **Mark coverage gaps.** IDS survey extent, the GEDI latitude limit, NAIP state-years and the Landsat 7 gap should all be encoded as "unobserved," never as zero.
- **Mirror at-risk federal series now.** Given the 2025–2026 restructuring, mirror FIADB state SQLites, TPO reports, IDS geodatabases, Treesearch PDFs that we depend on, GHGRP subpart AA, and EPA LULUCF tables.

---

## 6. Endpoint index (starting points)

- FIA DataMart: https://apps.fs.usda.gov/fia/datamart/datamart.html
- FIADB-API and EVALIDator: https://apps.fs.usda.gov/fiadb-api/
- NRUM and TPO: https://research.fs.usda.gov/programs/nrum
- TPO fact sheets: https://research.fs.usda.gov/products/dataandtools/timber-products-output-tpo-one-click-factsheets
- NWOS dashboard: https://research.fs.usda.gov/products/dataandtools/national-woodland-owner-survey-dashboard
- RPA Assessment: https://research.fs.usda.gov/inventory/rpaa
- TreeMap: https://data.fs.usda.gov/geodata/rastergateway/treemap
- TreeMap 2023 DOI: https://doi.org/10.2737/RDS-2026-0038
- BIGMAP: https://data.fs.usda.gov/geodata/rastergateway/bigmap/index.php
- LCMS: https://data.fs.usda.gov/geodata/rastergateway/LCMS/
- RAVG: https://data.fs.usda.gov/geodata/rastergateway/ravg/index.php
- FVS: https://www.fs.usda.gov/fvs/software
- FVS source code: https://github.com/USDAForestService/ForestVegetationSimulator
- EDW timber harvest service: https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer
- Forest management reports (cut and sold): https://www.fs.usda.gov/managing-land/forest-management/reports
- NIDRM: https://fs.usda.gov/science-technology/data-tools-products/fhp-mapping-reporting/national-insect-disease-risk-and-hazard-mapping
- Research Data Archive: https://www.fs.usda.gov/rds/archive/
- LANDFIRE: https://landfire.gov
- Wildfire Risk to Communities downloads: https://wildfirerisk.org/download/
- MTBS: https://www.mtbs.gov
- USGS Burn Severity Portal: https://burnseverity.cr.usgs.gov
- 3DEP: https://www.usgs.gov/3d-elevation-program
- 3DEP project tracker: https://www.usgs.gov/tools/3d-national-topography-model-data-acquisition-project-tracker
- Annual NLCD data access: https://www.usgs.gov/centers/eros/science/annual-nlcd-data-access
- 3DHP data products: https://www.usgs.gov/3d-hydrography-program/access-3dhp-data-products
- PAD-US download: https://www.usgs.gov/programs/gap-analysis-project/science/pad-us-data-download
- GEDI L4B v2.1: https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2299
- NISAR availability: https://nisar-docs.asf.alaska.edu/availability-overview/
- HLS: https://hls.gsfc.nasa.gov/hls-data
- NAIP Hub: https://naip-usdaonline.hub.arcgis.com/
- Meta canopy height maps: https://ai.meta.com/ai-for-good/datasets/canopy-height-maps/
- Hansen GFC v1.13 in Earth Engine: https://developers.google.com/earth-engine/datasets/catalog/UMD_hansen_global_forest_change_2025_v1_13
- PRISM: https://prism.oregonstate.edu
- Daymet V4 R1: https://daac.ornl.gov/cgi-bin/dsviewer.pl?ds_id=2129
- NOAA Storm Events: https://www.ncei.noaa.gov/stormevents/
- NHC data (HURDAT2): https://www.nhc.noaa.gov/data/
- NASA FIRMS: https://firms.modaps.eosdis.nasa.gov
- NRCS Annual Soils Refresh: https://www.nrcs.usda.gov/conservation-basics/natural-resource-concerns/soil/annual-soils-refresh
- Soil Data Access: https://sdmdataaccess.nrcs.usda.gov
- BLM western Oregon timber sales: https://www.blm.gov/programs/natural-resources/forestry-and-woodlands/timber-sales/western-oregon
- ODF FERNS map service: https://gis.odf.oregon.gov/ags1/rest/services/Public/FERNSNotifications/MapServer
- Montana BBER harvest tables (Oregon): https://bber.umt.edu/FIR/HarvestOR.aspx
- WA DNR forest practices GIS: https://dnr.wa.gov/forest-practices/providing-gis-data-forest-practices-activities-throughout-washington
- WA DOR stumpage tables: https://dor.wa.gov/taxes-rates/other-taxes/forest-tax/stumpage-value-determination-tables
- CAL FIRE Forest Practice GIS: https://www.fire.ca.gov/what-we-do/natural-resource-management/forest-practice/forest-practice-gis
- CDTFA harvest values and statistics: https://cdtfa.ca.gov/taxes-and-fees/timber-yield-tax/harvest-value-and-statistics.htm
- Michigan DNR stumpage reports: https://www2.dnr.state.mi.us/ftp/forestry/tsreports/StumpagePriceReports/
- Wisconsin DNR forest tax rates: https://dnr.wisconsin.gov/topic/ForestLandowners/taxRates.html
- Maine Forest Service annual reports: https://www.maine.gov/dacf/mfs/publications/annual_reports.html
- Texas Timber Price Trends: https://tfsweb.tamu.edu/TimberPriceTrends/
- Louisiana LDAF forestry reports: https://www.ldaf.la.gov/land/forestry/forestry-reports
- Mississippi State timber prices: https://extension.msstate.edu/forestry/forest-economics/timber-prices
- UADA Q3 2026 report: https://uaex.uada.edu/environment-nature/forestry/Q3-2026.pdf
- Penn State Timber Market Report: https://extension.psu.edu/forests-and-wildlife/forestry-business-and-economics/timber-market-report
- Ohio Timber Price Report: https://woodlandstewards.osu.edu/ohio-timber-price-report
- Census AIES: https://www.census.gov/aies
- USITC DataWeb FAQs: https://www.usitc.gov/applications/dataweb/faqs
- Softwood lumber CVD AR7 final: https://www.federalregister.gov/documents/2026/10/19/2026-21286/certain-softwood-lumber-products-from-canada-final-results-of-countervailing-duty-administrative
- Softwood lumber AD AR7 final: https://www.federalregister.gov/documents/2026/10/19/2026-21296/certain-softwood-lumber-products-from-canada-final-results-of-antidumping-duty-administrative-review
- Proclamation 11000: https://www.federalregister.gov/documents/full_text/html/2026/01/09/2026-00327.html
- EIA biomass (densified biomass): https://www.eia.gov/biofuels/biomass/
- FRED softwood lumber PPI: https://fred.stlouisfed.org/series/WPU0811
- BLS notice on discontinued PPIs: https://www.bls.gov/ppi/notices/2025/bls-to-discontinue-selected-ppis.htm
- CARB offset credit issuance: https://ww2.arb.ca.gov/our-work/programs/compliance-offset-program/arb-offset-credit-issuance
- Verra registry transition: https://verra.org/verra-registry-transition/
- FSC search: https://search.fsc.org
- FSC public certificate search: https://connect.fsc.org/fsc-public-certificate-search
- GHGRP reconsideration proposal: https://www.federalregister.gov/documents/2025/09/16/2025-17923/reconsideration-of-the-greenhouse-gas-reporting-program
- Roadless Rule proposed rescission: https://www.federalregister.gov/documents/2026/08/20/2026-16965/special-areas-roadless-area-conservation
- Canada NFI: https://nfi.nfis.org
- SCANFI: https://open.canada.ca/data/en/dataset/18e6a919-53fd-41ce-b4e2-44a9707c52dc
- CanLaD v1.1 readme: https://download-telecharger.services.geo.ca/pub/nrcan_rncan/Forests_Foret/canlad_including_insect_defoliation/v1.1/_readme.txt
- NFIS change data (NTEMS): https://opendata.nfis.org/mapserver/nfis-change_eng.html
- CanElevation lidar point clouds: https://open.canada.ca/data/en/dataset/7069387e-9986-4297-9f55-0288e9676947
- BC forest inventory data management and access: https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/data-management-and-access
- BC silviculture surveys, RESULTS and data: https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/silviculture/surveys-data-reporting
- BC Harvest Billing System: https://www2.gov.bc.ca/gov/content/industry/forestry/competitive-forest-industry/timber-pricing/harvest-billing-system
- BC Timber Sales: https://www2.gov.bc.ca/gov/content/industry/forestry/bc-timber-sales
- BC Interior Appraisal Manual 2026: https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/forestry/timber-pricing/interior-timber-pricing/interior-appraisal-manual/iam_2026_master_b.pdf
- LidarBC: https://www2.gov.bc.ca/gov/content/data/geographic-data-services/topographic-data/lidarbc
- BC forest software downloads: https://www2.gov.bc.ca/gov/content/industry/forestry/managing-our-forest-resources/forest-inventory/field-forms-and-software/software-download
- Alberta AVI Crown: https://open.canada.ca/data/dataset/64b0e73a-da5f-4f7f-bca1-b656b6e86c94
- Alberta timber dues: https://www.alberta.ca/timber-dues-rates-coniferous-pulpwood-and-roundwood
- Ontario FRI leaf-on lidar: https://data.ontario.ca/dataset/forest-resources-inventory-leaf-on-lidar
- Ontario Crown timber charges: https://data.ontario.ca/dataset/crown-timber-charges-for-forestry-companies
- Québec carte écoforestière: https://www.donneesquebec.ca/recherche/dataset/carte-ecoforestiere-avec-perturbations
- Québec BMMB: https://bmmb.gouv.qc.ca
- Artémis-2014: https://donneesquebec.ca/recherche/showcase/simulateur-de-croissance-forestiere-artemis-2014
- Nova Scotia forest inventory: https://novascotia.ca/natr/forestry/gis/forest-inventory.asp
- Nova Scotia Registry of Buyers 2026: https://novascotia.ca/natr/forestry/registry/docs/registry-of-buyers-annual-report-2026.pdf
- New Brunswick timber royalty rates: https://www.gnb.ca/en/topic/environment-resources/forestry-conservation/forest-products/timber-royalty-rates-25-26.html
- Virginia Tech FMRC models: https://fmrc.frec.vt.edu/Models.html
- DOE BT23 forestry download: https://bioenergykdf.ornl.gov/bt23-forestry-download

---

## 7. Verification log and open items

**Verified on 2026-11-27 by search:**

- USFS restructuring and FIA exposure.
- US Wildland Fire Service creation.
- IDS 2025 coverage cuts.
- TreeMap 2023.
- FVS September 2026 release.
- LANDFIRE 2024 and LF 2025 Dist25.
- Wildfire Risk to Communities update timeline.
- MTBS November 2026 release.
- LCMS v2025-11.
- 3DEP baseline completion.
- Annual NLCD 1.1.
- NHD and 3DHP transition.
- PAD-US 4.1.
- GEDI status, L2A V003 and L4B v2.1.
- NISAR public data.
- Sentinel-1D.
- HLS v2.0.
- NAIP 2025 and 2026 status.
- Hansen v1.13.
- PRISM 800 m free.
- Storm Events move and HURDAT2.
- FIRMS sensor transitions.
- SSURGO 2025 refresh.
- State sources: ODF, WA DNR and DOR, CAL FIRE, CDTFA, Idaho IDL.
- Stumpage reports: Texas, Mississippi, Arkansas, Pennsylvania, Ohio, Michigan, Wisconsin, Maine, Louisiana severance.
- Census AIES.
- BLS PPI discontinuations.
- EIA-63C.
- DataWeb access.
- AD/CVD AR7 and Section 232.
- Rayonier–PotlatchDeltic close.
- CARB, Verra, FSC.
- GHGRP status.
- EPA greenhouse-gas inventory and USFS WO-103.
- Canadian federal: NFI, SCANFI v2, CanLaD v1.1, NFD archive, StatCan lumber.
- BC: VRI 2024, RESULTS, BCTS reports, IAM 2026, TIPSY 4.7.
- Alberta: AVI licence and dues.
- Saskatchewan: SFVI restriction.
- Ontario: FRI lidar and Crown charges.
- Québec: carte écoforestière and CC BY licence.
- Nova Scotia: Registry of Buyers 2026.
- Models: Artémis-2014; PTAEDA4 cost; Prometheus no longer updated.
- Other: DOE BT23, Roadless Rule proposal, hurricane assessments (including Isaias in 2026).

**Open items to re-check before depending on them:**

- Current FIADB minor version and DataMart stability.
- Any lengthening of FIA panel cycles under 2026 staffing.
- 2026 SSURGO refresh.
- Whether a 2025 VRI R1 exists.
- LidarBC licence text.
- CWFIS, NBAC and NFDB status (the pages were not reached).
- Montana DNRC and Minnesota DNR result formats.
- 2026 LDAF quarterly reports.
- Amended AR7 CVD rate.
- Final GHGRP rule.
- Whether EPA published a 2026 greenhouse-gas inventory.
- NWI program status.
- Licences for W.I.S.E., FireSTARR, Cell2Fire and LANDIS-II.
- Status of the Landsat 7 decommissioning.
- The ESA BIOMASS coverage restriction (knowledge-based).
- The "SiMBOL" model (not found).
- The "TreeMap Product Version 2026-1" Earth Engine asset (possibly a newer vintage).
