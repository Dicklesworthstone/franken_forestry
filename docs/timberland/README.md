# Timberland field guide

Use this guide to read a national inventory estimate, inspect a Forest
Service activity polygon and decide what additional evidence a stand
forecast would need. The maps run offline. The large source files and
the GIS runtime live on the data drive.

## Where to start

The atlas root is `/Volumes/USBNVME16TB/franken_forestry`. In these
instructions `DATA` means that directory. The national and regional
views answer different questions.

| Question | View on the data drive | What one row represents |
| --- | --- | --- |
| Where is estimated timberland concentrated? | `national/index.html` | One FIA reporting area across all owners |
| What did the agency report doing here? | `national/treatments.html` | One activity identifier and its mapped footprint |
| Did two signals affect the same ground? | `national/overlap.html` | A group of distinct 30 m locations for the 2023–25 comparison |
| How uncertain is the regional starting inventory? | `us-timberland/atlas/index.html` | Supporting FIA inventory snapshot |

Keep five-digit FIPS, activity keys, evaluation identifiers and EPA
registry numbers as text when importing the CSVs. A blank means that
the necessary observation is unavailable. A measured zero has a
denominator and counts toward summaries.

## Geographic scale and time

The national screen selects 629 reporting areas in 40 states with at least
250,000 estimated timberland acres each. Their combined estimate is
305.1 million acres. The dates vary by inventory. Alaska covers its coastal
inventory. Six historical codes lack exact 2024 boundary matches. Of the
623 matches, 617 fall on the contiguous US grids. Only 13 areas meet a
20% relative sampling error screen on all four inventory measures. Carry
the standard errors and plot counts into comparisons.

The seven grids measure forest type, height, live volume, modeled ownership
and three annual satellite change classes. The state table counts 596
areas with some support from all seven grids, a 3DEP footprint hit and an
in-state road route. They contain 286.3 million estimated timberland acres.
These layers may cover different places within the same reporting area.
See the [original national replay](../delivery/artifacts/c53141f696a36f2ca1d1f9890d0fa6c59ab34bf549203757c02fded38ccff618)
and the [full source reread](../delivery/artifacts/95056c7928ae3d2d299d9ae34b8dc6d15db4c534c5e644fc2ba34636ea7b1227).

The regional analysis keeps 1,357 distinct FACTS activity IDs in Texas
and Louisiana. A treatment polygon may span several stands, repeat an
earlier footprint or cover only part of a stand. A completion date may
follow the actual work. Fiscal labels can cross calendar years. Count
one record per activity for an operational question and one location per
grid cell for a spatial question. Adding up all reported acres can count
the same ground several times.

### Reading the survey layers

* **FIA** reports sampled growing-stock timberland estimates. Growth and
  removals are annual flows in cubic feet. Net growth can be negative.
* **TreeMap 2023** imputes plot characteristics to supported 30 m pixels.
  Dominant height is in feet. Live volume is in cubic feet per acre. A
  treatment average is conditional on grid support. Two polygons have no
  forest-type support. The inventory volume and gridded volume use
  different populations and definitions. Avoid scaling one by the other.
* **LCMS** has a land-change class per supported location and year.
  Class 9 denotes mapped tree removal, 7 wildfire, 14 successional
  growth and 16 a non-processing mask. The [Forest Service methods](https://data.fs.usda.gov/geodata/rastergateway/LCMS/LCMS_v2025-11_Methods.pdf)
  explain the product. A classification may persist across years or miss
  a thinning. It does not identify the party responsible, distinguish all
  harvest types or prove an additional intervention.
* **3DEP** work units describe a survey's geographic footprint and
  acquisition window. Only the detailed return analysis below supports a
  local measurement. The national 5 km sampling grid and overview nodes
  serve as survey locators.

### Why the same location matters

In the fixed 2023–25 window there are 418,508 activity-cell observations
per year, 397,831 distinct locations and 20,367 locations shared between
activities. The [overlap replay](../delivery/artifacts/98fab4ba23229cba743e0d11cca3acf28daf547ab24d0b8d785ddba4de01b16e)
recovers all 4,071 original polygon-year counts. In that short window,
288 activities have a completion-year observation. Of these, 210 show
at least one removal pixel and 93 reach half the supported polygon.
Four describe natural changes.

| Work completed in 2024 | Records | At least half in 2024 only | In both 2024 and 2025 | In 2025 only | Neither year |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stand clearcut | 36 | 14 | 14 | 4 | 4 |
| Commercial thin | 73 | 7 | 0 | 4 | 62 |

For the 14 clearcuts that met the threshold in both years, 1,308 of 1,317
locations flagged in 2025 had already been flagged in 2024. The [timing](../../ingest/treatment_timing.py)
and [overlap](../../ingest/treatment_overlap.py) programs preserve this
three-year comparison as a fixed benchmark.

## Measuring terrain and canopy

1. [Intersect the original polygons](../../ingest/lidar_footprints.py) with
   USGS work units. Resolve invalid shapes consistently and use a projected
   area calculation for partial intersections. Select the largest mapped
   fraction, then the lowest work-unit ID for a tie. Retain every candidate
   in the footprint file. A survey is earlier only if its entire collection
   window precedes completion. Overlap and unavailable dates stay separate.
2. [Traverse the public hierarchy](../../ingest/lidar_tiles.py) for each
   selected project with a 24 m horizontal margin. The [Entwine specification](https://entwine.io/en/latest/entwine-point-tile.html)
   makes the point set additive. Include parent nodes, descendants and all
   height branches. Follow subtree pointers. The [USGS public archive](https://registry.opendata.aws/usgs-lidar/)
   supplies the files. The [capture reader](../../ingest/lidar_capture.py)
   retains each original GET and its URL, retrieval time, length and SHA-256.
3. [Decode the LAZ records](../../ingest/lidar_points.py) and check node
   counts, horizontal CRS, resolution, coordinate extrema and tile bounds.
   Some headers round the project offsets to six significant digits. Apply
   the per-file offset when decoding coordinates. Preserve the raw return
   class, flags, return order and flight-strip ID. The Neches B2 and B3
   source lists mark all source entries as uninserted even though the
   listed point sums match the EPT totals. That discrepancy remains open.
4. Project to the native LCMS Albers grid. The [terrain estimator](../../ingest/lidar_terrain.py)
   averages valid class 2 ground returns in each occupied 1 m bin.
   Exclude synthetic, withheld and overlap-flagged returns and invalid
   return numbers. At each 3 m cell center fit a distance-weighted plane
   to up to 48 nearby bins within 10 m. Refit after excluding residuals
   beyond 4.5 median absolute deviations with a 20 cm floor. Require at
   least six bins, two independent slope directions and neighbors around
   the center. Leave unsupported terrain empty.
5. [Compute structure](../../ingest/lidar_surfaces.py) on that surface.
   Evaluate ground at each first return's horizontal coordinates using
   the center plane and its two slopes. Use classes 1 through 5. Class 1
   includes unclassified objects. First returns above 2 m or 5 m give
   cover proxies that can include non-tree objects. P95 is the nearest-rank
   95th percentile of normalized first returns in a cell. A polygon's
   median cell P95 gives each supported center equal weight. It differs
   from the P95 of all returns, a tree height census and a timber volume.
6. Withhold every 1 m ground bin in the central 6 m square of each 30 m
   cell. Refit with the remaining bins, predict the withheld elevations
   and report the residuals as predicted minus observed metres. Compare
   the full polygon with its interior after a 15 m inward buffer. Report
   sampled area, support and outlier counts alongside the estimates.

### Earlier surveys of 2024 activity polygons

All 125 activities have an earlier acquisition. A single work unit
covers 121 completely and four partially. The search selected 27,575
LAZ files containing 1,405,683,932 points before clipping. The sampled
polygons span about 25.1 square kilometers, including any overlap.

| Quantity | Observations |
| --- | ---: |
| 3 m centers within polygon outlines | 2,788,054 |
| Centers with supported ground | 2,773,637 |
| Centers with ground and an eligible first return | 2,772,806 |
| Eligible first returns normalized | 337,914,805 |
| Withheld 1 m ground bins predicted | 895,100 of 895,185 |
| Mean absolute withheld error | 0.0472 m |
| Root mean square withheld error | 0.0749 m |
| 95th percentile of absolute withheld error | 0.1352 m |

Among the normalized observations, 586 exceed 60 m and 666 fall below
−1 m. Those tails remain in the measurements. Investigate flight lines,
objects and local terrain before interpreting extremes. The error check
measures local interpolation within the survey. It cannot detect a
common vertical bias. Acquisition dates precede the 2024 treatments by
years. Growth and intervening disturbance both matter.

## Ownership, markets and access

A modeled ownership category, a conservation easement intersection or a
statewide company acreage disclosure cannot establish ownership of a
particular stand. Confirm ownership and restrictions independently.
EPA industry codes and an active flag identify potential destinations.
Confirm operations, accepting products, species, capacity and dates.

The route screen uses undirected state primary and secondary roads. It
omits both off-network gaps, traffic, weight limits, access restrictions,
turn restrictions and grade separation. A reference point represents a
polygon. It may differ from a landing or entrance. With an explicit
truck rate and payload, mapped round-trip cost per short ton equals
`2 × network km ÷ 1.609344 × dollars per truck mile ÷ payload tons`.
An unavailable route has no computed cost. The regional public sales
reports do not determine an individual mill's price.

## What the growth experiment establishes

The Rust [growth contract](../../crates/fforest-growth/CONTRACT.md) separates
a fitted model from a registered card. The [quarantine compiler](../../ingest/crates/fforest-ingest/src/compile/fiapair/mod.rs)
handles inventory pairs and earlier plot ancestry. The growth design
uses the earlier visit to define eligibility. Deaths and removals enter
the mortality roster. Diameter changes include nonpositive observations
among survivors. A held-out plot and its earlier visits must stay out
of fitting. Prospective work requires dated state snapshots, approved
field mappings, a sourced measurement-error model and a bark protocol.

The [500 generated trials](../delivery/artifacts/dfd3a9699470c7b215eec16961e4d24eb69abb35d7e9bc0693a43c1fbb214ead)
use a fixed four-coefficient growth law and three-coefficient mortality
law. They check estimation under a known data-generating process.
The separate four-equation M-FIA selection experiment has its own
synthetic panel, predictors, fold choices and covariance estimates.

| Recovery experiment | Converged | Recovered | Role |
| --- | ---: | ---: | --- |
| Main | 100 | 94 | Scored |
| Zero growth | 100 | 100 | Scored |
| Low growth | 99 | 91 | Scored |
| Height protocol | 100 | 96 | Scored |
| Mortality sensitivity | 100 | 71 | Diagnostic |

Each row contains 100 trials. Trial 46 in the low-growth group did
not converge. The positive-only comparison overstates the zero-growth
case by a mean of 0.2074 inches. The [independent reader](../../e2e/wp05_replay.py)
checks recorded statistics, flags, summaries, thresholds and the control.
The [test receipt](../delivery/artifacts/2dd2a34a31f2fadeb796a5ca0934e951ff6cc989872507fb329d585f204ba090)
distinguishes the remote run from this offline audit. No live fit, gate
record or production stand qualification follows.

```bash
python3 -BI e2e/wp05_replay.py
python3 -BI -m unittest discover -s e2e -p 'test_wp05_*.py'
python3 -BI -m unittest discover -s ingest -p 'test_*.py'
```

## Version policy

The repository carries source, tests and small retained results. The
data drive carries the source archives, GIS intermediates and offline
pages. Keep a single current catalog. Preserve a cited snapshot at its
original location if a replay depends on it. Change the dated input
manifest before recomputing a new series. Compare replacement outputs
before changing a published link.

The superseded working pages are outside the active directories. Their
13 files remain under `tmp/retired-previews-20261220` with an inventory
of original locations and SHA-256 values. All 12 retained maps, tables
and manifests matched after that move. The local Eidetic Engine workspace
indexes evidence and decisions. Use this guide and the retained receipts
to verify current claims.
