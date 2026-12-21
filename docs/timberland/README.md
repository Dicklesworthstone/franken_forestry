# Timberland field guide

Use this guide to read a national inventory estimate, inspect a Forest
Service activity polygon and decide what additional evidence a stand
forecast would need. The maps run offline. The large source files and
the GIS runtime live on the data drive.

## Where to start

Open **`/Volumes/USBNVME16TB/franken_forestry/index.html`** in a
browser. That is the current atlas. Select **Guide & data** for
the offline guide, tables, source archive and publication manifest.
You can disconnect from the network while using the atlas. Leave
the data drive mounted. The page loads local files as you navigate.
Only links to the original publishers need an internet connection.

In these instructions `DATA` means `/Volumes/USBNVME16TB/franken_forestry`.
Start at the root after copying the data to another drive. Keep the
relative paths under `national`, `us-timberland` and `structure`.
The national map and earlier inventory pages are supporting views.

| Question | View on the data drive | What one row represents |
| --- | --- | --- |
| What can I see at this location and when was it measured? | `index.html` | One of 1,357 public activities in Texas and Louisiana |
| How can I reproduce these measurements? | `guide.html` and `atlas.json` | A method, its source references and the expected file digests |
| Where is estimated timberland concentrated? | `national/index.html` | One FIA reporting area across all owners |
| Where do area estimates and mapped coverage meet both tests? | **US coverage** in `index.html` | One of the same 629 areas, with four sampling errors, plot counts and layer support |
| What changed before and after the recorded work? | `structure/history/activities.csv` | A dated record linked to its annual history and nearby comparison |
| Did overlapping exports return the same colors? | `structure/aerial/repeated.csv` | A pair of activity polygons in one campaign, with counts and a shared 1 m location where available |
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

The acreage cutoff applies to the unrounded estimate. For example,
search for `02201` in **National map**. Prince of Wales-Outer Ketchikan
Census Area remains in the ranking with its historical code. No current
boundary is drawn for it. In the supporting FIA inventory, setting
**Minimum acres** to **250,000** reproduces the same 629 areas from
2,748 reporting codes. Neither view assigns the six historical areas
to new boundaries.

The seven grids measure forest type, height, live volume, modeled ownership
and three annual satellite change classes. The state table counts 596
areas with some support from all seven grids, a 3DEP footprint hit and an
in-state road route. They contain 286.3 million estimated timberland acres.
These layers may cover different places within the same reporting area.
See the [original national replay](../delivery/artifacts/c53141f696a36f2ca1d1f9890d0fa6c59ab34bf549203757c02fded38ccff618)
and the [full source reread](../delivery/artifacts/95056c7928ae3d2d299d9ae34b8dc6d15db4c534c5e644fc2ba34636ea7b1227).

### Where do the national data meet both tests?

Open **US coverage** at the top of the atlas. At the initial 20%
limit, **12 areas** meet both tests. Select **Both tests** to see
them in order of estimated timberland acreage. Use the arrow keys
to move between areas. Their combined estimate is 19.15 million
acres. The acreage is for the reporting areas as a whole. The data
do not establish how many acres have all layers at the same point.

The layer test requires some support on each of the seven grids,
at least one sampled location in a lidar footprint and a positive
mapped road distance to an in-state candidate. A footprint hit does
not verify returns on the ground. The road calculation starts from
a reference point and leaves both straight gaps unpriced.

The precision test requires estimates of timberland acres, growing
stock, net growth and removals. Each relative sampling error (SE)
must be available and at or below the selected percentage. Missing
estimates stay blank in the CSV and appear as dashes in the atlas.
The limit is a way to inspect these area estimates. It gives no
measure of the accuracy of a stand forecast.

| At a 20% SE limit | Reporting areas | Estimated acres, rounded |
| --- | ---: | ---: |
| Both tests | 12 | 19,148,425 |
| Layers only | 584 | 267,177,439 |
| Precision only | 1 | 2,220,689 |
| Neither | 32 | 16,591,858 |

Removals account for most exclusions. At 20%, acreage qualifies
in all 629 areas, stock in 609, growth in 374 and removals in just
14. Ten areas lack a growth estimate and 12 lack a removals estimate.
Try **Precision only**. Piscataquis, Maine (`23021`) meets the
precision test but lacks a supported in-state route in this network.
That result cannot establish whether a truck could reach a mill.

Changing the SE limit to 10%, 30% or 50% gives 0, 119 or 416
areas meeting both tests. The underlying measurements and the
250,000-acre cutoff stay fixed. State and search filters change all
five counts. Choosing a group then narrows the list and the
**Save areas (JSON)** download. The file contains the filters, group
counts, unrounded estimates, errors, plot counts, layer observations,
evaluation codes and SHA-256 digests for the three source tables.

### From a reporting area to a public activity

The regional analysis keeps 1,357 distinct FACTS activity IDs in Texas
and Louisiana. A treatment polygon may span several stands, repeat an
earlier footprint or cover only part of a stand. A completion date may
follow the actual work. Fiscal labels can cross calendar years. Count
one record per activity for an operational question and one location per
grid cell for a spatial question. Adding up all reported acres can count
the same ground several times.

### How many acres does a record represent?

The [Forest Service timber harvest service](https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer)
describes voluntary spatial reporting by individual units. Some work
can be missing. The snapshots cover an envelope in Louisiana and Texas,
using [layer 0](https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer/0)
and [layer 11](https://apps.fs.usda.gov/arcx/rest/services/EDW/EDW_TimberHarvest_01/MapServer/11).
We matched each layer to its saved publisher list of object IDs. There
were 746 and 611 features respectively. All 1,357 activity keys are
distinct. They refer to 251 administrative activity units. A unit key can
group several activities on separate pieces of land. It cannot identify
the same stand through time.

| Question | Measurement | Acres |
| --- | --- | ---: |
| What was planned? | Sum of the planned quantities on the records | 93,783.4 |
| What was reported as accomplished? | Sum of the accomplished quantities | 94,051.4 |
| How much area do the mapped records represent? | Add the polygons, counting every occurrence | 93,114.72 |
| How much distinct land appears in these polygons? | Union of the mapped records | 88,512.07 |
| How much of that land appears at least twice? | Union of all shared areas | 4,534.57 |

The mapped total counts a place covered three times as three
memberships. The distinct total counts it once. The shared total also
counts it once. Subtracting the distinct total from the mapped total
therefore counts **extra occurrences**, which can exceed the shared
area. Of 752 intersecting pairs with positive area, 142 share at least
one acre. Small intersections include narrow boundary slivers.

**Try three records.** The Winn commercial thinning `AC1861343010602`
reports 74 acres planned and accomplished. Its one polygon measures
27.78 acres, with no overlap in this set. In Calcasieu, sanitation cut
`4477535010602` lists 39 planned acres and 870 accomplished acres for
38.84 mapped acres. In Angelina, thinning `AC2011337010602` lists 91
for both quantities and maps to 828.03 acres. Neither a close match to
the plan nor a conspicuous gap establishes which acres were worked.
Keep the raw fields, compare the shape with dated imagery and request
a completion map or field check before using an acreage for inventory.

The mapped area differs from the accomplished figure by more than
10% of the latter on 164 records and by more than 25% on 65. Eleven
shapes cover less than half the reported acres and thirteen cover more
than double. These thresholds help find cases to review. All records
stay in the study. Twenty-two accomplished figures differ from plan.
On 324 records the fiscal year of completion differs from the calendar
year. The image comparisons use the completion day or its calendar year.

**Geometry and sampling.** The original polygons contain 3,868 parts
and 1,463 interior rings. We subtract holes and project the original
vertices to CONUS Albers (EPSG 5070). Computing areas on the WGS84
ellipsoid instead changes the summed area by 0.0053 acre. The largest
per-record difference is less than 18 m². Neither check measures
boundary accuracy. We split the boundaries into regions with identical
activity membership, then independently check each polygon area, every
positive pairwise intersection and the union. Earlier, same-day and
later overlaps can cover the same place and must remain separate.

| Center grid | Distinct centers | Median absolute area discrepancy | 95th percentile | Maximum |
| --- | ---: | ---: | ---: | ---: |
| 1 m aerial window | 358,196,201 | 0.0046% | 0.022% | 0.235% |
| 3 m image comparison | 39,799,807 | 0.0252% | 0.128% | 1.647% |
| 3 m survey window | 39,799,805 | 0.0252% | 0.128% | 1.647% |
| 30 m annual change | 397,831 | 0.869% | 3.678% | 27.058% |

Each discrepancy compares the number of centers inside one polygon times
cell area with its projected area. The denominator is the projected area.
A center counts geometrically even where observations fail. Use measured
counts for image and height statistics. Center support alone says nothing
about valid returns or spectral data. An acre here is 4,046.8564224 m².

**Why the 3 m counts differ.** Both studies place centers at the same
numeric grid coordinates. The survey projects the FACTS outline to
WGS84 Albers. The image and area calculations use NAD83 Albers. Across
115,487,900 window positions, four centers fall on opposite sides of
the outline. Each is within 0.017 mm of both projected edges. The image
study includes three of these centers and the survey includes one. The
tiny distances describe a numerical difference between two calculations.
They say nothing about the accuracy of the source map.

The 15 m inset contains 35,478,641 survey memberships and 35,478,039
image memberships before removing shared ground. It differs at 610
centers in 414 records. Changing the projection alone accounts for
three. The other 607 come from approximating a quarter circle with
16 straight segments in the survey and 32 in the image study. Changing
the two settings in either order gives the same attribution. Keep both
original masks. When comparing cell by cell, use the intersection and
apply the support requirements of each measurement.

Use the **3 m footprint differs by grid** or **15 m inset differs by
method** filter and open **Grid boundary differences** under acreage. In
`4600676010602` the image footprint includes E 266,758.5, N 885,808.5
and the survey omits it. The separate `structure/grid-membership.json`
lists each difference by position, direction and cause. The
[geometry replay](../../ingest/atlas_grid_membership.py) reconstructs
both complete masks from the original vertices. A separate
[standard-library reader](../../ingest/atlas_verify_grids.py) checks
all the saved mask bytes against the list, including changes that
cancel in the totals.

The directory `structure/area` holds the following files.

* `activities.csv` retains both source quantities, activity codes, unit
  and object identifiers, dates, polygon measurements and grid counts.
* `overlap.csv` gives each intersecting pair once with both percentage
  denominators. `regions.csv.gz` groups disjoint regions by their exact
  set of activity IDs. Split the `members` column at the vertical bar.
* `multiplicity.csv` counts ground by the number of covering activities.
  `reporting-units.csv` reports distinct area **within** each unit.
  Aggregating units can still count the same ground more than once.
* `manifest.json` binds the inputs and five tables. The
  [source reconciliation](../../ingest/atlas_area.py),
  [area calculation](../../ingest/atlas_area_geometry.py) and
  [portable audit](../../ingest/atlas_verify_area.py) keep their
  assumptions separate.

```bash
python3 -BI ingest/atlas_verify_area.py "$DATA" --field
python3 -BI ingest/atlas_verify_grids.py "$DATA"
python3.13 -Bu ingest/atlas_area.py "$DATA" --replay
python3.13 -Bu ingest/atlas_grid_membership.py "$DATA" --replay
```

The first two commands use only the standard library. The others use the
GIS runtime described below. Keep the published paths in place for replay.

### Comparing a selection

Choose **Compare filtered records** to see the ground covered by the
current search. The atlas counts each region in `regions.csv.gz` once
if any selected activity covers it. A region counts as repeated only
if at least two of those activities remain in the selection. These
figures change with the filters. The area panel on a single record
still shows its intersections with the whole inventory.

Try **Commercial Thin** in the activity filter. The 930 records add up
to 62,272.40 reported acres and 62,286.59 mapped acres. The selection
contains 62,234.65 distinct acres. Of these, 51.94 occur at least twice.
For completion-year LCMS removal, 883 records have observed centers.
Of those, 310 have zero centers classified as removal. The median share
is 8.7% and the mean is 21.2%. A missing year has no vote in either.
Reset the filters to see 1,284 supported activities, 435 observed zeros
and 73 without support. The median is 12.1% and the mean is 27.6%.

Group the selection by activity, ranger district or calendar year.
The [comparison code](../../ingest/atlas_selection.js) gives each
supported activity equal weight. It groups the Stand Clearcut variants
together. The dot marks the median. The bar covers the middle half of
the activity values, with quartiles interpolated between ordered values.
Open **Values and district sensitivity** to see the mean and its range
when each contributing district is left out in turn. A single district
cannot support this check. These summaries describe the selected records.
The bars and ranges are not confidence intervals.

The LiDAR timing filter compares survey dates with the reported day of
completion. The within-activity height and cover differences require
strictly separate calendar years and use the primary comparison below.
An aerial comparison across completion and one entirely before completion
can cover different activities. Choose **Aerial change across minus earlier**
to subtract the earlier result within each activity supported in both
periods before computing the group summary.

To see why a result changes, choose **Aerial change across completion**
and open **Compare flight rules on the same activities**. Try the 24 m
interior or the season restriction. Compare the two support counts
first. The **Both** column counts records that survived both rules.
Only those records contribute to either mean in this table. The last
column subtracts the alternative from the main contrast within each
record, then averages the differences. A blank estimate means that
the two rules had no records in common. The chart below the table
continues to describe all supported main results. The JSON download
includes the selected alternative, coverage, exclusion codes and
paired results for each group.

For a transport comparison, select **In-state mapped road**, **In-state
share in gaps** or **Extra distance to a substitute**. Each uses the
unrounded one-way lengths. Only the last measure compares two choices.
It counts the two gaps for each choice, leaves them unpriced and requires
a positive mapped length for both destinations.

Open **Records without support** to see how many activities each rule
removed from the selected measure. An activity can fail several rules.
The list gives one reason per omitted activity. **Save comparison (JSON)**
keeps every ID, the filter settings, unrounded values, the group
summaries and the digests of the source catalogs. A missing measurement
is `null`. The exclusion is a separate field. The file also records the
search text. Review that field before sharing a copy.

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

## Forty-one years at the same locations

Use `structure/history` for change over time. This is the complete
1985–2025 USFS LCMS v2025-11 series for the regional activity polygons.
The earlier three-year screen remains a reproducibility check. All
1,255,524 common cell-year memberships match it, including each of its
36,015 class 9 reports. The [Forest Service methods, pages 43–44](https://data.fs.usda.gov/geodata/rastergateway/LCMS/LCMS_v2025-11_Methods.pdf#page=43)
describe possible excess loss detections at the start and end of the
series. Interpret those years with particular caution.

The [sampler](../../ingest/treatment_history.py) reads native raster
windows and checks the full coordinate system, grid, category names,
band, scale, and mask on each annual release. A key is
`row × 154180 + column`, with both indices starting at zero in the
northwest corner of this exact Albers grid. Preserve 64-bit keys.
Across the 397,831 distinct footprint centers, 395,693 have support
in every year. The remaining centers contribute only when observed.

| Observed inside the activity footprints | Distinct 30 m locations |
| --- | ---: |
| Tree removal in at least one year | 152,622 |
| Tree removal in two or more years | 23,052 |
| Tree removal in consecutive years | 7,733 |
| Two removal years separated by an observed year in another class | 17,563 |
| Wildfire in at least one year | 4,383 |
| A growth classification after a removal classification | 123,546 |

A cell can meet both repeat definitions. A missing observation cannot
supply an intervening non-removal year. Adjacent reports can arise from
a single operation. Among 152,622 first observed removals, only 102,794
had a full five years of follow-up. Of those, 92,035 showed a growth
class at least once in years one to five. This measures a satellite
classification, without identifying species, planted stems, stocking,
volume recovery or a return to the former canopy.

### How sensitive is the comparison?

For every record, use the listed calendar completion year. Of 1,357
records, 1,284 have that year in the archive, including 36 natural
changes. Keep the 73 completions in 2026 with blank completion results.
Of the 1,284, 849 have at least one removal pixel and 318 meet the
half-polygon criterion. Both clearcut variants are grouped below.

| Window and spatial rule | Clearcuts meeting half | Commercial thinnings meeting half |
| --- | ---: | ---: |
| Completion year, whole footprint | 97 / 155 | 146 / 883 |
| Same year, records supported in all four zones, whole footprint | 94 / 143 | 141 / 833 |
| Same records, inset 15 m | 95 / 143 | 154 / 833 |
| Same records, cells unique to a single activity | 93 / 143 | 139 / 833 |
| Same records, nearby comparison zone | 0 / 143 | 1 / 833 |
| Three-year eligible records with all zones, whole footprint in completion year alone | 81 / 126 | 118 / 773 |
| Same records, union of completion year and its two adjacent years | 108 / 126 | 173 / 773 |

For the final two rows, each center enters the numerator once if
classified as removal in any included year. The set of observed centers
is identical across those two rows. Widening the time window catches
more signals and increases the opportunity for unrelated change. A
weak signal can reflect thinning intensity, mixed pixels or timing.
These are descriptive agreement rates. No record of the amount cut
or its precise spatial extent serves as a reference measurement.

The nearby zone consists of centers farther than 90 m and at most 300 m
from the footprint, excluding centers inside any of the 1,357 records.
That leaves 501,783 distinct outside centers across 702,473 memberships.
Eleven records have none. Neighbors can share management, contain
unrecorded treatments, differ in initial condition or include other land
uses. The 1,273 matched records compare removal share at completion
with the mean annual share over the preceding five years, then subtract
the same change nearby. Only cells observed throughout the six years
contribute. The mean difference is 25.74 percentage points, giving
each matched activity one vote. Comparisons provide local context
without estimating a treatment effect.

The timing of the survey matters too. Of 794 selected LiDAR acquisitions
that predate completion, 663 leave one to seven full intervening calendar
years. In 167 of those polygons a removal was detected in that gap.
In 31, the union of detections across all intervening years covered at
least half the supported polygon. Six show some wildfire. Always inspect
the intervening years before using a survey as a starting condition.
A zero-year gap leaves the intervening measures blank.

### Working with the tables

Open the [report generator](../../ingest/treatment_history_report.py)
for precise filters. All paths below are relative to `structure/history`.

| File | Unit of analysis and use |
| --- | --- |
| `activities.csv` | One activity with survey dates, shared cells, prior and subsequent five-year windows, whole survey gap years and the six-year comparison. |
| `annual.csv` | Each activity, zone and year. Observed counts are denominators. Paired counts require both adjacent years. A repeat in any prior year can span a missing year. |
| `cohorts.csv` | Activity, district, completion year or survey timing. `available` uses each zone's support. `all_zones` first requires support across zones at completion. Check the supported count for each window. |
| `profiles.csv` | Common panels from five years before completion through year zero, two or five afterward. Each panel fixes both the records and the supported pixels within each zone. |
| `locations.csv` | Distinct footprint, neighbor and multiply assigned locations. The third group is a subset of the first. |
| `subsequent.csv` | One first observed removal or wildfire per location. Right-censored and incomplete follow-up counts are separate. |
| `cell-years.csv.gz` | 899,614 locations with 41 raw class values each. Codes 0, 16 and 255 lack observation support. |
| `membership.csv.gz` | Activity and location links, zone and 15 m inset flag. Footprint multiplicity one identifies unshared cells. |
| `manifest.json` | SHA-256, byte lengths and upstream hashes. The detailed acquisition ledger is `../change-sources.json`. |

From the repository root, the [portable audit](../../ingest/atlas_verify_history.py)
checks all eight tables by digest and independently recomputes annual
counts, overlaps and six-year comparisons from the two compressed
exports. It needs only Python 3.11 or later and the history directory.
See the [replay results and file digests](../delivery/artifacts/6be9e73736fa6f4642f5e313d516aefd64ccac0e33da209090572383fdb8b895).

```bash
DATA=/Volumes/USBNVME16TB/franken_forestry
python3 -BI ingest/atlas_verify_history.py "$DATA/structure/history"
```

For a full replay in the GIS environment, use the following sequence.
The 41 source ZIPs total 15,535,973,526 bytes including the three
reused archives. Normal replay is offline. The ledger records the
original URLs and checksums. The scripts refuse a changed result at
an existing path. Keep the upstream plans and original activity
polygons in their recorded locations.

```bash
python3.13 -Bu ingest/atlas_capture.py "$DATA" change
python3.13 -Bu ingest/treatment_history.py "$DATA"
python3.13 -Bu ingest/treatment_history_report.py "$DATA"
```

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
   The complete selection spans 310,955 LAZ files, 1,853 hierarchy pages,
   eight project descriptions and eight source lists. The hierarchy counts
   15,325,382,450 point records across those tiles, including returns
   outside the study polygons. A tile serving two polygons counts once.
3. [Decode the LAZ records](../../ingest/lidar_points.py) and check node
   counts, horizontal CRS, resolution, coordinate extrema and tile bounds.
   Some headers round the project offsets to six significant digits. Apply
   the per-file offset when decoding coordinates. Preserve the raw return
   class, flags, return order and flight-strip ID. The Neches B2 and B3
   source lists mark all source entries as uninserted even though the
   listed point sums match the EPT totals. That discrepancy remains open.
   All eight project descriptions give horizontal EPSG 3857. None declares
   a vertical code. The matching work-unit records give EPSG 5703, NAVD88
   in metres. Treat the vertical datum as a work-unit attribution. Assert
   the LAZ scale separately. The archive keeps the original bytes.
   Each clipping worker builds its own GEOS spatial index from the same
   immutable polygon bytes. The replay compares every saved clip against
   the original LAZ records, including tiles with zero points in the buffer.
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
7. [Compare terrain](../../ingest/lidar_compare.py) at each 3 m center
   with the [USGS one-third arc-second DEM](https://data.usgs.gov/datacatalog/data/USGS%3A3a81321b-c153-416f-98b7-cc8e5f0e17c3).
   Project to NAD83 longitude and latitude, choose a single tile by degree
   bounds, then interpolate between the four surrounding pixel centers.
   All four must exist. Report the fitted ground minus DEM in metres.
   That coarser product can share source surveys. The comparison can
   expose offsets or unlikely slopes but cannot serve as independent
   validation of absolute height. Stratify both error checks by the
   full-data terrain slope, in percent rise over run.
8. [Join the grids](../../ingest/lidar_report.py) without changing either
   center rule. A 30 m location can contain up to 100 fine centers.
   A boundary pixel may have supported 3 m cells and no native center
   within the polygon, or the opposite. The crosswalk keeps both cases.
   Only the native center can contribute a satellite class to the polygon.
   Use the row and column or global cell ID to locate the observation.
   A global ID can exceed the range of a 32-bit integer.

### What the primary surveys actually measure

All 1,357 activities have some measured structure. Only 514 have it
at every 3 m center. The **Height support** map separates four cases.
Counts below are memberships in activity polygons. The same patch of
ground can contribute to multiple records.

| What exists at the 3 m center | Count | Interpretation |
| --- | ---: | --- |
| Ground and first return | 41,361,191 | P95 and cover can be calculated |
| Ground only | 16,055 | No screened first return for a height |
| First return only | 18,908 | A return without a local ground reference |
| Neither | 473,293 | Both inputs missing |
| Total | 41,869,447 | 98.79% have structure measurements |

On the 15 m inset the count falls to 35,018,390 of 35,478,641 centers.
The inset contains no centers for `4687391010602` and `5438416010602`.
Requiring a native 30 m center changes the population again. There are
1,580,730 fine centers in 73,872 boundary pixels whose native centers
lie outside the activity. Conversely, 4,520 of the 418,508 native
memberships have no usable first-return heights.

The primary clips contain 13,030,907,058 buffered point memberships.
Of the 10,237,898,585 in footprint cells, 7,990,989,912 pass the return
and class screens and have ground support. These include 4,522,347,350
first returns. Another 1,059,184 screened first returns lack a plane.
Among normalized first returns, 4,308 fall below −1 m and 2,124 exceed
60 m. The 162,638,314 plotted observations represent 2.04% of eligible
returns and touch 35,514,545 of 41,376,436 occupied cells.

Across activities, the median of the per-activity median cell P95 is
23.76 m. The middle half spans 21.39–26.11 m. The corresponding
middle half for mean cell cover above 5 m is 53.39–83.88%, with a
median of 68.52%. The median density is 11.30 screened first returns
per square metre of footprint grid area. Each record has equal weight
here. The 2024 and 2023–25 summaries below are subsets of this roster.

### Check ground support before reading heights

Select **Ground bins in fit** or **Fit radius** and inspect a location.
Both layers describe the primary plane used to normalize returns.
Each occupied 1 m bin contributes one averaged location. The radius is
the distance from the 3 m center to the farthest retained location.
Of the 41,377,246 fitted planes, 5,184,146 use fewer than the maximum
48 bins and 238,746 reach farther than 8 m. A small count or a long
reach warrants inspection. Neither is an uncertainty interval.

| Full-data slope | Predicted / held bins | Mean absolute error | Paired DEM centers | Mean absolute DEM gap |
| --- | ---: | ---: | ---: | ---: |
| Under 5% | 5,656,099 / 5,656,469 | 0.0450 m | 18,936,031 | 0.0797 m |
| 5% to under 15% | 6,230,755 / 6,231,184 | 0.0507 m | 20,043,990 | 0.1959 m |
| At least 15% | 770,917 / 771,110 | 0.0838 m | 2,397,225 | 0.4251 m |
| No full-data slope | 196 / 764 | 0.1487 m | 0 | — |
| All slopes | 12,657,967 / 12,659,527 | 0.0502 m | 41,377,246 | 0.1560 m |

The withheld fit uses a different neighborhood after removing a 6 m
square of observations. It can produce a prediction even where the
original robust plane failed. Of 1,560 held bins without predictions,
568 lack a full-data slope. The overall signed error is −0.0011 m
and the 95th percentile absolute error is 0.1447 m.

Select **USGS elevation** to see the coarser reference surface or
**Ground − DEM** to inspect signed differences. A small mean signed
gap of +0.0053 m conceals 101,120 absolute differences over 1 m,
including 84,903 on slopes of at least 15%. The 95th percentile
absolute gap is 0.4619 m and the largest is 3.991 m. A coarse grid
smooths steep ground. Source dates, interpolation, classification and
horizontal alignment can also matter. Never use the DEM to replace a
missing plane in the canopy calculation.

The [independent terrain check](../../ingest/atlas_verify_terrain.py)
reads the original seven USGS files (3,475,565,936 bytes), recovers
locations from the GeoTIFFs and interpolates using a separate sampler.
Across 41,869,447 centers, 141 DEM readings differed in the last bit
of a 32-bit float. Recomputing slope in double precision before
rounding gave 10,972,217 last-bit differences. None exceeded one
representable step. Masks and stored residuals agreed. The check
also reconciles the withheld-bin locations and every one of the
90 slope and survey rows in `structure/field/quality.csv`.

The [portable field reader](../../ingest/atlas_verify.py) checks tables,
source receipts, counts, dates and both grids. Use `--files` to hash all
5,428 primary archives and rasters plus the common annual array. The
remaining commands need the GIS environment. The last three are the
long offline replay, starting from retained LAZ files. They require
the original directory layout. In the current checkout, `--replay` requires
every requested archive and raster to exist. It compares bytes without
creating missing outputs. Use `--ready` only during capture. For a frozen
edition, run the portable file check first and use the scripts bundled
with that edition for exact reproduction.

```bash
python3 -BI ingest/atlas_verify.py "$DATA" --files
python3.13 -Bu ingest/atlas_verify_terrain.py "$DATA"
SURVEY="$DATA/structure"
python3.13 -Bu ingest/lidar_points.py "$DATA" "$SURVEY/footprints-first.json" "$SURVEY/treatments-all.json" --workers 3 --replay
python3.13 -Bu ingest/lidar_surfaces.py "$DATA" "$SURVEY/treatments-all.json" "$SURVEY/surfaces" --sections "$SURVEY/sections" --replay
python3.13 -Bu ingest/lidar_compare.py "$DATA" --replay
```

The current checkout can also check the two earlier selections. Run
`python3 -BI ingest/atlas_verify.py "$DATA" --files --cohorts` with
`cohort-2024.json` and `dated.json` in `structure/`. The portable reader
selects records by completion date and checks each source tile’s point
count and list of activity IDs against the full plan. Each parent and
child tile contributes once to the source count. A return in two
overlapping buffers contributes twice to the membership count.

| Completion years | Activities | LAZ tiles | Source points | Activity clips | Buffered memberships |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2024 | 125 | 27,575 | 1,405,683,932 | 32,310 | 1,027,409,717 |
| 2023–2025 | 288 | 62,235 | 3,199,615,739 | 75,474 | 2,436,497,660 |
| 2010–2026 | 1,357 | 310,955 | 15,325,382,450 | 405,162 | 13,030,907,058 |

The rows overlap. In the 2023–2025 group all 288 primary surveys ended
before recorded completion. Across all years 794 ended before completion,
518 began later and 45 spanned the recorded day.

For a separate check of the input inventory, rerun the
[source traversal](../../ingest/lidar_sources.py). It walks the selected
EPT subtrees, checks the original URLs, timestamps and digests and
reconstructs the ordinal ranges in each activity, including empty
clips. The [field report](../../ingest/lidar_report.py) recomputes the
five measurement tables and checks the existing files byte for byte.
These steps use the saved point databases on the data drive.

```bash
python3.13 -Bu ingest/lidar_report.py "$DATA"
python3.13 -Bu ingest/lidar_sources.py "$DATA"
```

### Where a second survey can help

The primary work unit has the largest mapped overlap, with ties decided
by the smaller numeric work-unit ID. A full outline can hide a gap. For
the Kisatchie thinning `2999363010602`, work unit 1921 covers the entire
polygon on the source map. Only 224 of 6,066 centers have both a ground
plane and a screened first return. For the clearcut `6702218010602`,
the same unit covers 91.24% on the map but supplies structure at just
1,571 of 9,402 centers. Both intersect another work unit.

**Comparison rules set before processing the second survey.** Keep
the primary choice and every original estimate. Include all 42 of
1,357 polygons that intersect two archived work units, even when the
primary coverage is excellent. Keep a zero count if the other work
unit contributes nothing. For each second work unit use the original
polygon, 24 m search margin, additive tile traversal, point screening,
3 m centers, ground estimator and canopy definition. Never merge
returns or substitute a different survey in the LCMS comparison.

1. Record both work-unit IDs, date ranges, positions relative to the
   reported completion day and nominal intersections. Count centers
   supported only by the primary unit, only by the second, by both
   and by neither. Report structure and ground support separately.
   Extra support means a second observation source covers a gap.
   It cannot fill in heights on the primary survey date.
2. Compare the same center in both surveys. For terrain require two
   ground planes. For height and cover require two supported first-return
   measurements. Subtract primary from second. Retain counts even for
   small intersections. Show mean signed difference, mean absolute
   difference, median and 95th percentile of absolute differences
   only with at least 100 common centers for that measure. Give each
   center equal weight. Cover uses the fraction of screened first
   returns above 5 m in each cell and is compared in percentage points.
3. Repeat the support and disagreement checks on the 15 m inset.
   Keep empty insets empty. Aggregate counts as activity memberships
   and report the number of activities gaining any support. Shared
   ground can occur more than once. Overlapping acquisition intervals,
   shared flight lines, different collection dates and classification
   practices prevent interpreting disagreement as growth, a treatment
   effect or an independent accuracy test.

**What the second survey adds.** Of the 42 activities, 26 gain at least
one measurement of structure. Eight have no ground or canopy support
at all in the second survey. The 42 activities account for 474,439 of
the 508,256 gaps across all primary surveys. A second work unit has a
measurement at 471,785 of those locations, or 92.82% of the original
508,256 gaps. **36,471 centers still lack a measurement** across the
entire study. The dates differ, so the primary series keeps its gaps.

| Region and measure | Primary only | Second only | Both | Neither | All centers |
| --- | ---: | ---: | ---: | ---: | ---: |
| Footprint, structure | 1,836,575 | 471,785 | 125,539 | 2,654 | 2,436,553 |
| Footprint, terrain | 1,837,629 | 471,813 | 125,860 | 1,251 | 2,436,553 |
| Inset, structure | 1,671,248 | 431,854 | 100,213 | 2,395 | 2,205,710 |
| Inset, terrain | 1,672,200 | 431,891 | 100,501 | 1,118 | 2,205,710 |

Try **Survey coverage** on `2999363010602`. The second unit supplies
5,829 centers beside the 224 in the primary survey. Only 13 have no
measurement. The other sparse record, `6702218010602`, gains 7,806
centers with 25 still missing. Neither record has a single center with
measurements in both surveys. Those are good examples for inspecting
coverage and poor examples for comparing heights.

Sixteen activities have at least 100 shared structure centers. Across
these 16, the median of the per-activity mean absolute differences is
0.077 m for ground, 1.035 m for cell P95 and 12.73 percentage points
for cover above 5 m. On the inset, 15 activities qualify. The
corresponding medians are 0.076 m, 0.968 m and 11.48 points.
`5029871010602` has only 66 common structure centers inside the inset.
It contributes counts but no inset difference statistic.

**One pair brackets a completion day.** Both collections precede
completion in 18 activities and both follow it in 21. In two activities
one window includes completion. The remaining activity is Sabine
commercial thinning `4872222010602`, completed on 2018-02-03. Here the
second unit is **earlier**. Neches unit 1424 ran from 2016-03-03 to
2017-10-09. Eastern unit 1979 ran from 2018-03-14 to 2018-03-21.
Although the mapped Neches intersection covers just 18.36%, both
surveys supply structure at 16,781 of 22,156 centers.

On those centers the earlier survey gives a mean cell P95 6.072 m
higher and mean cover 23.495 percentage points higher. The median
absolute P95 gap is only 0.917 m, yet the 95th percentile reaches
28.598 m. On 11,448 shared interior centers the mean signed differences
are 6.318 m and 24.741 points. Inspect **P95 difference** and **Ground
difference** side by side with the coverage counts. The acquisition
windows span different seasons, sampling densities differ and the dates
do not say when work began. The comparison cannot isolate the effect
of thinning.

**Reproduce the second surveys.** The [separate traversal](../../ingest/atlas_second_survey.py)
uses six projects and 4,131 source objects, including 4,040 LAZ tiles
containing 200,022,630 returns. Of these objects 967 were already
in the primary selection. Keep the overlapping inventories separate.
The [measurement tables](../../ingest/atlas_survey_pairs.py) in
`structure/second-survey` link the two units in `surveys.csv` and give
both masks in `comparisons.csv`. Read `centers.csv.gz` for each
location. The [point audit](../../ingest/atlas_pair_sections.py) checked
139,555,445 buffered memberships in 4,531 clips. It found 94,569,729
eligible returns and reproduced the 3,668,150 displayed points. The
[portable check](../../ingest/atlas_verify_pairs.py) compares the stored
arrays, CSVs, dates, histograms and browser files with the releases
using the Python standard library. To repeat the more expensive work
from source use the remaining commands in the GIS environment.

```bash
python3 -BI ingest/atlas_verify_pairs.py "$DATA"
python3.13 -Bu ingest/atlas_second_survey.py "$DATA" --replay --workers 3
python3.13 -Bu ingest/atlas_survey_pairs.py "$DATA" --replay
SECOND="$DATA/structure/second-survey"
python3.13 -Bu ingest/lidar_surfaces.py "$DATA" "$SECOND/selection.json" "$SECOND/surfaces" --sections "$SECOND/sections" --replay
python3.13 -Bu ingest/atlas_pair_sections.py "$DATA" --audit --replay
```

### From a survey return to a cross-section

The [point profiles](../../ingest/lidar_sections.py) count every eligible
return in classes 1–5 with ground support. Ground is class 2. Classes 3–5
indicate vegetation where supplied. Keep class 1 as unclassified.
The [USGS classification specification](https://www.usgs.gov/ngp-standards-and-specifications/lidar-base-specification-data-processing-and-handling-requirements)
and the actual observed classes serve different purposes. A classification
can be missing where trees are visible. A return is neither a tree nor a
biomass measurement. A laser pulse can generate several returns.

Eleven height bins retain the tails below −1 m and above 60 m. The second
bin spans −1 through 2 m inclusive. Each subsequent bounded interval
excludes its lower bound and includes its upper bound. Check the exact
first-return counts against the 2 m and 5 m thresholds before rounding
any heights for display.

For drawing, order returns by 3 m row and column and preserve clip order
inside each cell. Select the middle rank of each of up to 120,000 equal
mass intervals. This preserves actual return positions and approximate
relative density. Sparse locations and narrow transects can lose every
point in the sample. Use the full raster and histograms to check coverage.
An empty strip on screen alone cannot establish an opening.

The local coordinates stored with each return are centimetre bin origins,
eastward from the left edge and southward from the top edge. Plot bin
centers. The source elevation uses centimetres and the displayed relative
height uses millimetres. These units describe storage precision. The
error check uses the fitted slope, both half-centimetre horizontal bins,
the half-millimetre vertical rounding and the precision of the archived
plane. Flight-strip IDs are local to the project. The clip index is
zero-based in the concatenation of tiles sorted by their original paths.
The [source export](../../ingest/lidar_sources.py) preserves every start
and exclusive end, including empty intersections.

**Checking an individual return.** The [clip reader](../../ingest/atlas_verify_sections.py)
reads the clipped survey returns in file order and checks the saved hash
of every block, including empty ones. It decodes the raw fields separately
from the producer, applies the class and flag filters and counts the
eligible observations in each 3 m cell. For a displayed observation,
add the counts in all preceding cells to the number of earlier eligible
observations in its own cell. That zero-based rank must equal the floor
of `(j + 0.5) × N / k` for display index `j`, population `N` and
sample size `k`. The check uses integer arithmetic. A correct count
alone would miss a change in the tie order.

Use **WGS84 Albers** for survey points. The LCMS projection has the same
standard parallels as the NAD83 projection used for the aerial exports.
On `4452055010602`, using EPSG 5070 for the survey would move a displayed
point by at most 0.000021 m. Even that small difference puts 266 of
120,000 displayed points in a different centimetre bin and one in a
different 3 m cell. The explicit WGS84 definition reproduced every
stored bin. This tests coordinate arithmetic. The recorded locations
do not have centimetre accuracy.

The reader also checks source elevation, return number, strip and class.
It evaluates the stored ground plane at each eligible return's original
coordinates. The archived coefficients have 32-bit precision. For
counts at a height threshold, the reader computes a lower bound from
returns certainly above it and an upper bound including those that could
cross it after rounding. It applies corresponding bounds to cumulative
height bins and to the rank of the stored first-return P95. The separate
surface replay refits the planes at full precision.

```bash
python3.13 -Bu ingest/atlas_verify_sections.py "$DATA" --ids 4452055010602
python3.13 -Bu ingest/atlas_verify_sections.py "$DATA"
```

**Draw a section.** Choose **Draw A–B** below the survey map. Click
the endpoints, or use arrows and Enter. Shift with an arrow moves ten
map cells. Escape cancels a new line. Dragging pans the map. Endpoints
must be in the survey window and at least one metre apart. The reported
bearing increases clockwise from Albers grid north. Distances are
horizontal grid metres. In **Cross-section**, change the width, shift
the strip perpendicular to its axis or reverse the direction. The
address stores the activity, LCMS year, original local endpoints,
width and signed shift. Bookmark it to revisit the same strip.

**Check the observations.** In **Measured returns**, select **Show A–B
strip only** and **Face the strip**. Rotate to see depth. Use the
elevation view to follow terrain and the above-ground view to remove its
local gradient. The table of height bins always covers the full activity.
In **Aerial photographs**, select **Survey strip** to see where this
same rectangle falls on earlier and later flights. Check the dates before
comparing a canopy outline with the survey.

For the 42 records with two survey units, **Point set** changes the
cloud, section and height histogram together. The camera, strip, filter
and vertical scale stay fixed. The two point sets use their own ground
planes. **Center on returns** can move a horizontal or vertical strip
to the middle of the currently visible returns. The annual chart marks
both collection windows, even if they fall in the same year. The map
layer is independent of the point selector. **Second P95** shows
the second heights, while the ordinary P95 layer keeps the primary
measurements. Empty point sets stay empty.

The [strip calculation](../../ingest/atlas_transect.js) includes both
ends and both long edges. Each plotted return is tested at its own bin
center. The statistics below the profile use **all** footprint grid
centers inside the strip, even when the drawing shows only ground
points. A supported 3 m cell has fitted terrain and at least one
screened first return. Average its P95 with equal weight per supported
cell. For the share above 5 m, pool the supported first returns. These
two denominators answer different questions.

For a reproducible example, append
`#id=4524870010602&year=2025&line=190.5,571.5,310.5,421.5,30,0`
to the atlas address. This 192.09 m strip runs at 38.66° and contains
2,876 of 120,000 displayed observations. All 648 grid centers have
support. Their mean cell P95 is 24.56 m. Of 57,046 first returns,
36,539 exceed 5 m. Reversing the strip changes the reading direction
and preserves those counts.

**Save strip measurements (JSON)** writes the geometry, survey dates,
hashes and one row in `cells` for every 3 m footprint center in the
strip. Use `columns` to read each row. Coordinates are in the WGS84
Albers projection stored in `projection`. Distances along A–B start at
A. A positive cross-track distance lies to the right when facing B.
The screened first-return count can be positive where ground support
is missing. Such a row has `null` P95 and counts above 2 m and 5 m.
The columns `groundBins` and `fitRadiusM` record the number and reach
of bins supporting the primary plane. They are `null` when it is absent.
The export is independent of the drawing sample and point filter.

Try the Sabine line
`#id=4872222010602&year=2018&points=second&line=420,660,660,660,30,0`.
This 240 m section contains 237 supported centers in each survey.
The earlier unit displays 1,787 sampled returns. Its mean cell P95 is
21.53 m and 5,283 of 9,355 first returns exceed 5 m. Switch to the
primary unit to see 1,287 sampled returns, a mean cell P95 of 15.00 m
and 1,601 of 5,132 first returns over 5 m. The JSON includes site-wide
dates and digests in `secondSurvey`, the displayed point set in
`displayedPoints`, both sets of center measurements and separate
strip totals in `summary` and `secondSummary`. The primary totals
remain in `summary` whichever point set is on screen.

Use `pixel30m` to look up each center in `annual.pixels`. Keep the ID
as a 64-bit integer or text. A 30 m pixel can contain many 3 m centers.
The Calcasieu example has 16 distinct native pixels and 656 annual values.
The zone tells you whether the native center belongs to the footprint,
the nearby comparison or neither. A pixel outside the stored history
has no code vector. Codes 0, 16 and 255 lack observation support.
Counting only the distinct footprint pixels avoids weighting the
annual history by the number of fine centers along the line.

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

### All 288 activities completed in 2023–25

All 288 have earlier acquisitions with at least some usable ground and
first returns. A single survey covers 284 completely. In one case fewer
than half the 3 m centers have structure measurements. Of 6,679,795
fine centers, 6,662,675 have support and 310,224 fall outside the native
center mask. These counts can overlap. The 66,757 native center
memberships include 126
without a usable structure measurement. Retain the two denominators.

These records contribute 1,482,923,889 normalized returns, including
781,308,764 first returns. The viewer retains 34,560,000 for point displays.
Across overlapping activities these counts can include the same return
more than once. The error rows include the following comparisons.

| Comparison | Paired observations | Mean signed difference | Mean absolute difference | 95th percentile absolute difference |
| --- | ---: | ---: | ---: | ---: |
| Predicted ground minus held 1 m bins | 2,056,571 of 2,056,704 | −0.0018 m | 0.0494 m | 0.1417 m |
| Fitted ground minus USGS elevation | 6,664,867 of 6,679,795 | 0.0182 m | 0.1938 m | 0.5304 m |

## Reading aerial photographs

Use **Photos** to compare the same piece of ground in two USDA National
Agriculture Imagery Program (NAIP) campaigns. The date printed over each
view identifies a campaign. The dates above the photograph come from
the acquisition polygons across the whole activity. Inspect a point
for its own day. A day can be missing or disputed even when color
values are available.

| State | Activities | Campaigns | Records with a multiple-day campaign |
| --- | ---: | --- | ---: |
| Louisiana | 1,311 | 2010, 2013, 2015, 2017, 2019, 2021, 2023, 2025 | 464 |
| Texas | 46 | 2010, 2012, 2014, 2016, 2018, 2020, 2022, 2024 | 17 |

Of 10,856 activity and campaign combinations, 622 cover two days and
two cover three days. For example, the 2010 photograph of record
`4551863010602` spans August 1, 3 and 8. Of the Louisiana records
in the **2021** campaign, 85 were photographed entirely in 2022 and
23 span both years. Assigning January 1 of the campaign year could put
an observation on the wrong side of completion. The date polygons alone
give 1,230 activities with eligible flights before and after completion,
127 without a later flight and 1,248 with an eligible earlier pair.
Image support can reduce those counts.

### What to look for

* **Calcasieu, `4524870010602`**. Toggle between the April 16, 2023
  and July 29, 2025 photos. There is a visible difference within the
  outline. Both exposures precede the August 13, 2025 completion date.
  The comparison across completion is unavailable. A later report can
  describe work already under way when the picture was taken.
* **Kisatchie, `4452055010602`**. Turn on **Comparison zones**. The
  gold interior avoids the boundary. The blue band skips nearby
  recorded activity buffers. Between July 24, 2015 and September 9,
  2017 the mean index fell by 0.1448 inside but also by 0.1583 outside.
  Subtracting the two changes gives **+0.0134**. An interior change
  alone would miss the change in the surroundings.
* **Inspect a point**. Use **Swipe** or **Side by side**. Drag to pan,
  then click or tap a location. Arrow keys move one metre, Shift and
  an arrow move ten. Use the zoom controls to inspect the same detail
  in both photographs. **Locate on survey** moves the cross-section
  to this location. **Locate on photos** makes the reverse trip.
  Check the survey interval before relating heights to the photograph.

True color shows red, green and blue. Color infrared maps near infrared,
red and green to the display's red, green and blue channels. Near infrared
alone is grayscale. The index view ranges from −1 to 1. **Index change**
subtracts the earlier image from the later at each valid 1 m center.
Colors saturate at ±0.5. Inspect the numerical values for larger changes.
Hatching identifies unsupported pixels. The index needs a positive
red plus infrared sum in addition to a valid image.

The two selectors change the displayed images. They cannot change the
preselected comparisons. **Show these flights** returns to the pair
used by the selected method. The zone overlay identifies the spatial
candidates. The point readout distinguishes the selected 1 m value
from the nearest 3 m center and shows its date-pair eligibility. Expand
the date table to see how many points were retained. A positive weight
in one row can still leave the activity below the required total.

### Following a point through eight flights

Select **Follow this point through 8 flights** under the photographs.
The contact sheet stays at that location as you move the comparison
cursor. Select a frame to compare it with the preceding campaign
(the first opens with the second). The gold crosshair marks the 1 m
pixel. The inside of the white square encloses its 30 m satellite pixel.
Switch among widths of 61, 121 and 241 m. Turn off the marks to see the
original values along the edges. The window stays north up.

For a worked example, append `#id=4524870010602&year=2025&at=190,571`
to the atlas address. The last two numbers count columns east and rows
south from zero in this activity's image window. The point is at
E 319,975.5 m, N 888,013.5 m in EPSG 5070. The 2018 survey found a
24.42 m first-return P95, with 96 of 111 screened first returns above
5 m here. The 30 m pixel `11766181905` has 40 stable annual labels and
then tree removal in 2025. Use the year slider to follow its classes.
The eight images show how much more varied a location can look than
its annual labels suggest.

| Measurement | April 16, 2023 | July 29, 2025 |
| --- | ---: | ---: |
| Red, green, blue, near infrared | 41, 54, 51, 87 | 52, 68, 83, 87 |
| Index at the point | 0.3594 | 0.2518 |
| Mean of the 900 ratios in its 30 m square | 0.1983 | 0.0402 |

The near-infrared value stayed at 87. Red rose, so the ratio fell.
Neither date establishes conditions after completion. A different
pixel inside this square can have a different reading. The 3 m center
happens to coincide with the selected pixel here. Moving one metre
east changes the July values to 54, 68, 88, 109 while leaving the
survey cell and satellite pixel unchanged.

**Save observations** writes a local JSON file with both grids,
source digests, flight dates and band values, survey windows and
counts, and the 41 native classes where stored. For each square the
[point reader](../../ingest/atlas_site.js) counts valid images and
defined ratios separately. It averages the defined ratios across
the entire square, including any ground outside the activity.
Date counts include every position, even where the image is missing.
Check them for seams. The nearest 3 m center has its own date and
ratio. The point, square and center do not replace the study's
matched interior and exterior observations.

### Image sources, scale and alignment

The [USDA FPAC imagery service](https://apps.geo.fpac.usda.gov/geo-imagery/rest/services/naip/conus_naip/ImageServer)
supplied the most recent campaign for each state. Historical images
and the 2010 date polygons come from the
[GeoPlatform IIPP archive](https://imagery.geoplatform.gov/iipp/rest/services/NAIP/).
The [acquisition reader](../../ingest/atlas_naip_dates.py) identifies
the USDA FPAC seamline layers used for 2012–25, including their item IDs.
The [catalog reader](../../ingest/atlas_naip.py) checked 45 replies.
It rejected overviews and used named primary image objects. The date
inventory checked 4,334 features in 109 replies against the publisher
ID lists. Each request is bounded by public activity geometry. No FIA
plot coordinates were used.

The [export plan](../../ingest/atlas_naip_plan.py) fixes the object IDs,
order, windows and nearest-neighbor resampling. Of 952 source objects,
480 had nominal spacing of 1 m, 267 of 0.6 m and 205 of 0.3 m. The
11,208 requests partition the activity windows into rectangles of at
most 2,400 by 2,400 cells. The [image reader](../../ingest/atlas_naip_images.py)
checks the 1 m grid, four unsigned byte bands, exact transform and
dimensions of each GeoTIFF. Masked values, all-black and all-white
four-band observations are excluded. The [display packets](../../ingest/atlas_naip_tiles.py)
retain all four bands and the resulting validity mask.

The offline replay read all 11,208 saved GeoTIFFs, totaling
37,525,886,523 bytes. Their rectangles contain 8,315,128,800 pixel
positions. Of these, 2,139 lacked a usable four-band value. These
counts include margins and repeats across activities and campaigns.
They measure the contents of the downloads. Use `photos.csv` for the
count **inside** each polygon.

Inside the polygons, the eight campaigns supply **3,014,580,404
usable observations out of 3,014,580,648 positions**. All usable
observations have a defined ratio. Seven photographs across seven
activities lack a combined 244 observations. Five are from the 2024
campaign and one each from 2013 and 2025. For `AC2011337010602`,
179 of 3,350,881 positions are missing in 2024. Find these records
with **Gaps in photo coverage**. These are activity memberships.
A missing position shared by two activities counts twice.

The projected grid uses EPSG 5070. At the actual polygon vertices,
the largest numerical difference from the LCMS Albers coordinates
was under 0.000023 m. Each 3 m sample uses the center of the middle
pixel in a three-by-three block. The [date overlay](../../ingest/atlas_naip_calendar.py)
checks 1,013,679 coordinates against the vector polygons. A separate
[zone calculation](../../ingest/atlas_naip_zones.py) checks 112,438
direct distances away from buffer approximation boundaries.
These tests check coordinates and arithmetic. They cannot detect
every image displacement. Crown lean, shadows and mosaic seams can
shift a visible boundary. The flight polygons describe acquisition
dates separately from the choice of image at overlapping tile edges.
Do not substitute a tile's delivery date or infer sub-metre accuracy.

### Do separate exports show the same ground the same way?

Overlapping polygons sometimes request the same image location in
different windows. The acquisition calendar and the geometry counts
were known when these rules were set. We fixed the rules before
comparing the separate exports on that ground.

1. Keep all 752 unordered activity pairs with positive mapped overlap
   in the acreage study. Intersect the two independently stored inside
   masks on the same EPSG 5070 grid. Check the counts at 1 m and at
   the centers of the nested 3 m cells. Preserve a positive intersection
   with zero centers. Eight campaigns give 6,016 rows. At 1 m the sum
   is 18,902,883 pairs of positions per campaign. A location shared
   by three activities contributes three pairs.
2. For each position identify the two export rectangles. Distinguish
   identical requests, the same ordered image IDs in different windows
   and different lists of IDs. Record day disagreements and missing
   values. A band comparison needs two valid observations with the same
   known acquisition date. Compare all four unsigned digital numbers
   exactly, with no tolerance. Also count differences on the 3 m sample.
3. Within each pair and campaign, report the number compared, the
   number differing, the largest absolute single-band difference and
   the sum of absolute differences across all bands. For the image
   index require both red plus infrared sums to be positive. Compare
   the fractions by cross multiplication. Count unequal ratios and
   retain the largest absolute difference.
4. For inspection, choose a shared position with the largest absolute
   single-band difference. Break ties from north to south, then west
   to east. When all four bands agree the example is simply the
   northwesternmost position in the first supported row. Keep the
   measurements in both records unchanged. Check the results against
   the separate display packets.

This checks agreement between requests. Even identical bytes can
share a geometric offset, an incorrect date or a mosaic artifact.
These comparisons cannot establish positional accuracy in the field.

#### What matched

The [comparison](../../ingest/atlas_repeated.py) found **no differences
in the four bands** at 151,223,057 same-day positions across eight
campaigns. All had defined, matching image ratios. All 16,802,840
nested 3 m comparisons agreed as well. No flight dates conflicted or
were missing at the shared positions.

| Export requests at the shared center | Positions | Comparable | Different |
| --- | ---: | ---: | ---: |
| Identical | 4,161,536 | 4,161,529 | 0 |
| Same ordered image IDs, different windows | 105,121,684 | 105,121,684 | 0 |
| Different ordered image lists | 41,939,844 | 41,939,844 | 0 |

An image list can include tiles far from the center. Different lists
can still use the same tile there. Of 752 pairs, 736 are in Louisiana
and 16 in Texas. Only 702 have a shared 1 m center and 641 have a
shared 3 m center. The 50 pairs without a 1 m center account for
400 of the 6,016 campaign rows. They provide no test of agreement.
The other 5,616 rows each have a measured example.

To inspect a pair, select **Photo centers shared with another record**
in the Evidence filter. This finds 699 activities. Under **Area**,
expand **Do the photographs agree on shared ground?** Choose a second
record and campaign. The color swatches use red, green and blue.
The four numbers include near infrared. Follow either link to see
the eight flights, the nearest survey cell and the annual history.
The highlighted frame identifies the campaign. The annual slider
starts in the year of the photographed day, which can differ from
the campaign year.

For example, choose `2654207010602` and `4788849010602` in 2010.
Both show 85, 112, 104, 198 on July 15 at E 295,091.5 m,
N 974,293.5 m. The first window places it at column 296, row 61.
The second puts it at column 806, row 241. The address for the first
view ends in `#id=2654207010602&year=2010&at=296,61&peer=4788849010602&flight=2010`.
Use the link above the images to move between the records.

**Missing image on shared ground** finds the only pair with missing
values, `6252674010602` and `6252696010602` in Texas. In 2024 both
exports lacked values at the same seven positions. The comparison
covers 131,075 of 131,082 shared positions and all 14,566 nested
centers. The [display reader](../../ingest/atlas_verify_repeated.py)
checks the saved table against the packed frames. It locates each
center by projected coordinate, decodes the dates separately for
the two records and compares the bands before computing ratios.

### Comparing the same ground on dated aerial photographs

A dark gap can predate an operation. A difference in the color of two
photographs can affect a whole flight. The comparison therefore uses
the same locations twice and asks how much more the recorded area
changed than nearby ground photographed on those same days.

We fixed these rules before computing the contrasts. The flight schedule,
three example exports, annual satellite counts and treatment dates were
already known. This is an exploratory measurement of image differences.

1. Select the campaign whose last flight over the footprint was closest
   **before** completion and the one whose first flight was closest
   **after**. Use date polygons at every 1 m center inside the activity.
   Exclude an incompletely dated or conflicting campaign and one whose
   range includes completion day. Keep both endpoints within 1,096 days
   of completion, including the farthest flight. Never search farther
   for a better signal or replace an image that fails the support check.
2. Use the 1 m sample at the center of each 3 m cell for the comparison.
   Define the interior by a 15 m inward polygon buffer. Exclude centers
   inside any other activity. Use an outer band from 12 to 36 m around
   the focal area, excluding the 12 m buffers of every recorded activity.
   Compute buffers in the projected plane with 32 segments per quarter
   circle. Small polygons may have little or no interior.
3. Require valid observations at both dates, unambiguous date labels
   strictly on the right sides of completion, and a positive sum of the
   near-infrared and red digital numbers in each image. Compute
   (infrared − red) / (infrared + red) at each point and subtract the
   earlier value from the later one. These are resampled digital values.
   Exposure, sensor, shadows, weather, season and registration can all
   affect the result. No atmospheric or reflectance correction is assumed.
4. Match the exact **pair of flight dates** between interior and outer
   band. For each pair with at least 100 usable points in each zone,
   subtract mean outer change from mean interior change. Average these
   contrasts with weights equal to the smaller zone count. Require total
   weight at least 500. Retain support counts, discarded strata, date
   gaps and both component means. A negative contrast means the ratio
   fell more, or rose less, in the interior.
5. Change one rule at a time. Use a 24 m interior margin, a 24–36 m
   outer band, allow overlap inside, or restrict the two flights to
   within 60 days of the same season on a circular leap-year calendar.
   Also repeat the main spatial comparison between the last two campaigns
   entirely before completion. Bound that earlier interval by 1,461 days
   from first to last flight. This earlier change can itself include work.
6. Give each eligible activity equal weight. Report the median, middle
   half, mean, negative count and range of means omitting one district at
   a time where possible. Report clearcuts and commercial thinning
   separately. Compare with earlier change only among activities supported
   in both periods. Overlap and spatial dependence make a count of
   pixels unsuitable for independent-trial uncertainty calculations.

The comparison area may differ in species or age and may contain
unrecorded treatments. The completion date may be much later than the
start of work. This contrast cannot identify a cause, resolve individual
trees, establish timber volume or validate the annual satellite classes.

#### What the photographs show

Of the 1,357 activities, **1,132 meet the main comparison rules**.
Another 127 have no later dated flight, 78 have an empty comparison
zone and 20 have too little weight across matching flight dates.
The 1,132 include 100 that use more than one pair of dates.
Values are in image index units. They cannot measure the percentage
of wood removed.

| Activity | Supported / recorded | Mean change inside | Mean change nearby | Mean contrast | Median contrast | Negative |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| All activities | 1,132 / 1,357 | −0.1052 | −0.0422 | −0.0630 | −0.0597 | 921 |
| Stand clearcut, both variants | 124 / 173 | −0.1886 | −0.0563 | −0.1324 | −0.1538 | 107 |
| Commercial thin | 781 / 930 | −0.0953 | −0.0466 | −0.0487 | −0.0481 | 625 |

The nearby change matters even for the **direction** of a comparison.
For 88 activities the interior index fell but the surrounding index
fell more. Another 161 had a rising interior index and a larger rise
nearby. That makes **249 of 1,132** where the interior change and the
contrast have opposite signs, including 7 clearcuts and 189 commercial
thinnings. This count describes the observed data. It was not a
prespecified test.

Select **Interior change and contrast have opposite signs** under
Evidence to inspect those records. In **Compare filtered records**
choose **Aerial change across completion**, then expand **How did the
interior change compared with nearby ground?** Each point represents
one supported activity. Its horizontal position shows nearby change.
Its vertical position shows interior change. A point below the diagonal
has a negative contrast. Orange diamonds identify the 249 cases when
all filters are open. Select a point or use the slider to move through
activities in order of contrast. **Inspect these photographs** opens
the recorded pair, including its dates and zone counts. Try
`4452055010602` to see how two decreases give a positive contrast.

Across all activities the middle half of the contrasts runs from
−0.1120 to −0.0155. Omitting one of the seven contributing districts
at a time puts the mean between −0.0642 and −0.0610. The corresponding
ranges are −0.1360 to −0.1273 for clearcuts (six districts) and
−0.0509 to −0.0431 for commercial thinning (seven). These ranges
measure sensitivity to which districts contribute. The polygons and
flight conditions differ between groups.

#### Which changes in the rules matter?

The first count gives the number supported by each alternative alone.
All three means in a row use only the activities supported under both
rules. We compute differences before rounding.

| Alternative | Supported | Both | Main mean | Alternative mean | Main minus alternative |
| --- | ---: | ---: | ---: | ---: | ---: |
| Interior at least 24 m from the edge | 1,127 | 1,127 | −0.06310 | −0.06414 | +0.00104 |
| Exterior band 24–36 m away | 1,106 | 1,106 | −0.06285 | −0.06513 | +0.00227 |
| Include shared interior | 1,150 | 1,132 | −0.06298 | −0.06341 | +0.00043 |
| Seasonal gap at most 60 days | 750 | 750 | −0.06069 | −0.06088 | +0.00018 |
| Two earlier campaigns | 1,153 | 1,029 | −0.06415 | −0.01262 | −0.05153 |

Restricting season removes 382 of the 1,132 main results. It changes
the contrast by more than 10⁻¹² in just 16 of the remaining 750.
The small average difference among those 750 says little about the
382 excluded cases. Including shared interior adds 18 activities.
Moving the inner edge of the exterior band to 24 m gives the largest
mean difference among the four spatial and seasonal alternatives.
For the 117 clearcuts eligible for that comparison, moving the
exterior band changes the mean from −0.13807 to −0.14564.

For the **earlier period**, 109 records lack two earlier campaigns,
77 have an empty zone and 18 have insufficient weight. On the 1,029
records with both periods, the main contrast is lower in 782 cases.
Among clearcuts, 117 records qualify for both periods. Their mean
contrast is −0.1361 across completion and −0.0373 earlier. The
difference is negative in 100 of 117. For 687 commercial thinnings
the means are −0.0489 and −0.0081, with a negative difference in
509 cases. The earlier photographs can already show work, storms
or changes unrelated to the reported activity. Neither comparison
isolates a treatment effect.

The **Guide & data** tables retain 8,142 activity and rule rows in
`aerial-contrasts.csv`, including exclusions. `date-matches.csv` gives
8,067 date-pair rows, of which 7,054 pass the per-pair checks. An
activity still has to reach weight 500. `aerial-summary.csv` gives
176 summaries covering the whole study and ten activity groups.

### How much could a three-metre displacement matter?

This additional check was specified after inspecting the two examples
above and before calculating any displaced result. The six comparisons
above keep their original rules and results. This check asks how much
one 3 m cell of displacement in the **later** image could change the
primary contrast across completion.

* Keep the original campaign pair, earlier observations and both zone
  masks fixed. Read the later image at the original point and also 3 m
  north, east, south and west in the projected grid. Discard a location
  from all five calculations unless all five later values are in bounds,
  valid and on the same unambiguous acquisition day as the unshifted
  later observation. Require a valid, dated earlier observation too.
  Points never wrap across a window edge.
* Apply the primary date and matching rules on this common set. Keep the
  100-per-side minimum and the total weight threshold of 500. Show the
  original weight and contrast separately from the common-set baseline.
  A lost observation can change the baseline even before displacement.
* For each supported activity, record all five contrasts, the largest
  absolute difference from the common baseline and whether their range
  extends **strictly** across zero. Give each activity equal weight.
  Report support, the median and 95th percentile of the largest changes,
  the largest observed change and the count spanning zero for the whole
  study and each activity group. Use linear interpolation between ranks.

This is a sensitivity test. It does not estimate the actual displacement,
correct the photographs or measure absolute positional accuracy.

In the **15 m interior · unshared** view, expand **What if the later
image is off by 3 m?** For Kisatchie record `4452055010602` the common
weight remains 1,965. The contrast ranges from +0.0115 at the eastern
lookup to +0.0142 at the western lookup. The largest change from
+0.0134 is about 0.00191. **Image offsets span zero** in the Evidence
filter selects cases where the direction of the difference changes.
The [calculation](../../ingest/atlas_naip_alignment.py) rereads original
GeoTIFFs. The [independent check](../../ingest/atlas_audit_alignment.py)
uses row and column indices in the decoded display arrays.

For a group of activities open **Compare filtered records**, select
**Sensitivity to a 3 m image offset**, then expand **How often do 3 m
offsets change the sign?** Compare the main count with the count on
common support. A dash under **Span zero** means there was no comparison.
A zero means that none of the supported ranges extended to both sides
of zero. The last three columns summarize the largest absolute change
per activity. The download also keeps the main result and the five
common readings in order from center to north, east, south and west.

#### Results on common support

All 1,132 supported main comparisons still qualify with the five
lookups. **188 have less weight** after excluding positions without
the same date and usable values in all directions. The largest
absolute change from restricting the baseline alone is 0.00235,
at `5387062010602`. The table measures the extra change from moving
the later lookup on that common set.

| Activity | Supported | Less weight | Median | 95th percentile | Largest | Range spans zero |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| All activities | 1,132 | 188 | 0.00272 | 0.01099 | 0.05593 | 26 |
| Stand clearcut | 124 | 20 | 0.00432 | 0.01226 | 0.05593 | 0 |
| Commercial thin | 781 | 127 | 0.00253 | 0.01194 | 0.03411 | 21 |

Two Calcasieu records illustrate why both size and sign matter. The
largest change is at clearcut `4822252010602`. Moving the later lookup
north shifts the contrast from −0.17544 to −0.11951. It stays negative
in every direction. At thinning `4245398010602` the baseline is
−0.00226. The north lookup gives +0.01811 and the south lookup
−0.02054. Neither direction has a stronger claim to the true alignment.

### Replaying the aerial study

Use the environment in [Checking a copy of the atlas](#checking-a-copy-of-the-atlas).
The first six commands read the retained replies, grids and GeoTIFFs
on the data drive. They need the GIS packages. Leave retrieval turned
off. The request plan, dates and checksums describe one edition of
the imagery. A later response at the same address could differ.

```bash
python3.13 -Bu ingest/atlas_naip.py "$DATA"
python3.13 -Bu ingest/atlas_naip_plan.py "$DATA"
python3.13 -Bu ingest/atlas_naip_dates.py "$DATA"
python3.13 -Bu ingest/atlas_naip_calendar.py "$DATA"
python3.13 -Bu ingest/atlas_naip_zones.py "$DATA"
python3.13 -Bu ingest/atlas_naip_images.py "$DATA"
```

The next commands compare the saved files with fresh results. The
[builder](../../ingest/atlas_naip_publish.py) reads the stored TIFFs,
recreates the four bands, date codes and masks in each window and
computes the [matching table](../../ingest/atlas_naip_change.py).
The [summary](../../ingest/atlas_naip_summary.py) gives each qualifying
activity one vote. The [portable reader](../../ingest/atlas_verify_aerial.py)
rebuilds the measurements and the five offset readings from the packed
display bytes using only the Python standard library. The separate
overlap reader needs NumPy and uses the same projected positions in
both windows. These checks can take hours. A checksum alone cannot
verify a transformation.

```bash
IMAGES=47af65ca31419f049cdca53fc31d0d90d4daa798db75483c3469046366e16b55
VIEWS=d19ae67ef3b2cfbff9babc08fe854d964fe9e74535cc1969e33e1525715bffe0
REPEATED=dc96b41493e47fb8b69c29dc8e3446101df0101038c2ab2dd65336a846fccf78
python3.13 -Bu ingest/atlas_naip_publish.py "$DATA" --replay
python3.13 -Bu ingest/atlas_naip_alignment.py "$DATA" --replay
python3.13 -Bu ingest/atlas_repeated.py "$DATA" --images "$IMAGES" --replay
python3 -BI ingest/atlas_verify_aerial.py "$DATA" --pixels --alignment
python3.13 -Bu ingest/atlas_verify_repeated.py "$DATA" --pin "$REPEATED" --views "$VIEWS"
```

The three values are the SHA-256 digests of `images.json`,
`views.json` and `repeated.json` in `structure/aerial`.
The separate `alignment.json` digest is
`55ea659c0a95a53ec2aa017190e54463800da282754ac1bc413e9b7a5370b2d2`. It binds
the displacement tables to this same set of views.

## Comparing structure within one reported activity

A survey can be years away from the reported work. Two places that
look different on a single flight might already have differed before
the activity. This comparison asks whether satellite removal pixels and
other observed pixels **within the same polygon** differ in their measured
height and cover on that flight. This comparison uses the primary
acquisition only, including for the 42 activities with a second survey.
There is no estimate of growth, treatment effect or removed volume.

The following choices were fixed before computing these contrasts.
The annual LCMS counts and summaries of 288 survey footprints were
already known. This is an exploratory comparison.

1. Use all activity IDs. Separate surveys ending before the calendar
   year of completion from those starting after it. Keep a third group
   when even one year overlaps. A reported day within that year cannot
   order an annual classification. A year beyond 2025 is unobserved.
2. The primary comparison uses native 30 m centers at least 15 m inside
   a single recorded footprint. Require at least 80 supported 3 m
   subcells out of 100. In every whole year strictly between the survey
   and completion require a valid LCMS class with neither removal nor
   wildfire. Report each exclusion in order. An empty gap is allowed.
3. Split by completion-year class 9 versus all other observed classes
   (1–15). Require at least five eligible pixels on **each** side.
   Within each group take equal-weight pixel means. Subtract the other
   mean from the class 9 mean. The measures are mean cell P95 in metres,
   first returns above 5 m in percentage points, terrain elevation in
   metres and slope in percentage points. The latter two help detect
   differences in where the groups occur.
4. Report contrasts by acquisition timing and activity. Give each
   supported activity one vote. Show median, middle half, mean,
   fraction positive and the range of means after dropping each
   contributing district in turn. Suppress that range with just one
   district. This range measures sensitivity to grouping. Overlap and
   correlated space preclude treating pixels as independent trials.
5. Repeat on the same roster with one change at a time. Allow shared
   and edge centers, allow any intervening classes, or require a full
   work-unit footprint. As a separate terrain check, compare within
   5 m elevation and five-percentage-point slope bins, weighting bins
   by the smaller of the two counts. Require five pairs in total.
   Repeat the primary analysis using removal in any of the three
   years centered on completion. Require all three observations and
   a survey entirely outside that window. Apply the gap rule to the
   remaining years. Always show how many activities qualify.

Partial survey footprints are retained in the primary analysis because
support is checked at the subcell. A measured cell describes a much
smaller area than the activity. Missing low returns, weak ground support,
canopy penetration and timing can all affect which pixels qualify.

### What the earlier and later surveys show

**On later flights, locations mapped as removal averaged 1.95 m lower
in cell P95 and 9.21 percentage points lower in cover than other
locations in the same activity.** On earlier flights both mean
differences were close to zero. The two sets contain different
activities. Subtracting one row from the other would compare different
ground. Even within a single record the two groups can differ in terrain.

| Position of primary survey relative to completion year | Records | Beyond 2025 | Too few pixels on at least one side | Compared | Districts |
| --- | ---: | ---: | ---: | ---: | ---: |
| Entirely before | 750 | 73 | 341 | 336 | 5 |
| Entirely after | 507 | 0 | 261 | 246 | 6 |

Another 100 records share a calendar year with their survey. This is
why 794 acquisitions before the **day** of completion become 750 before
the **year**, and 518 after the day become 507 after the year.
The Sabine example above has a precisely ordered pair of survey windows
but all 223 native centers are ineligible here. The primary survey and
completion both fell in 2018. A day in February cannot order the
annual satellite classification.

The primary screen starts with 418,508 native center memberships.
Exclusions, in order, are 16,432 outside the time series, 21,340 in the
same survey year, 56,639 near edges, 34,757 shared with another record,
4,515 below the 80-cell support threshold and 15,283 with intervening
removal or wildfire. Neither missing intervening classes nor missing
completion classes removed any of the remaining centers. That leaves
63,909 removal and 205,633 other memberships **before** requiring five
of each in a record. The 582 qualifying activities have median gaps of
three whole intervening years for earlier surveys and two for later ones.

| Survey | Removal minus other | Mean | Median | Middle half | Positive | Mean omitting one district |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Earlier | P95, m | 0.026 | −0.139 | −0.986 to 0.952 | 156/336 | −0.037 to 0.183 |
| Earlier | Cover above 5 m, pp | −0.114 | −0.204 | −2.657 to 1.808 | 161/336 | −0.320 to 0.110 |
| Later | P95, m | −1.946 | −1.664 | −3.103 to −0.622 | 36/246 | −2.074 to −1.701 |
| Later | Cover above 5 m, pp | −9.206 | −8.456 | −12.352 to −3.750 | 17/246 | −9.713 to −7.589 |

**Read individual cases.** On commercial thinning `5208673010602`
in Davy Crockett, the survey ended in 2017 and the recorded work in
2021. The screen excludes 458 edge centers and 413 disturbed in the
gap. Among 745 removal and 1,636 other pixels, earlier P95 differs by
−0.576 m while earlier cover differs by **+6.61** points. On Kisatchie
`3536762010602`, completed in 2013 and surveyed in 2018, 309 removal
pixels average 18.52 m versus 21.40 m for 803 others. Cover averages
56.37% versus 72.31%. Ground in the first group is 1.82 m higher and
slope 4.58 points lower. Select **Comparison groups** to locate the
two groups and the excluded pixels.

| Activity and timing | Compared / records | Mean P95 difference | Mean cover difference |
| --- | ---: | ---: | ---: |
| Commercial thinning, earlier | 234 / 452 | 0.131 m | 0.094 pp |
| Commercial thinning, later | 215 / 423 | −1.788 m | −8.927 pp |
| Stand clearcut, earlier | 24 / 137 | 0.909 m | 1.031 pp |
| Stand clearcut, later | 6 / 24 | −6.215 m | −19.823 pp |

Only six clearcuts in three districts support a later comparison.
Dropping one contributing district at a time gives means from
−7.488 to +0.048 m and −24.262 to +1.524 points. The negative overall
mean is a poor guide to another clearcut. A polygon with nearly all
pixels classified as removal often fails for lack of other pixels.

### Sensitivity to support and terrain

Removal pixels average 2.125 m higher in terrain and 0.782 slope points
flatter on earlier surveys. On later surveys they average 1.659 m
higher and 0.792 points flatter. Matching terrain changes which
locations contribute and reduces the later contrast.

| One change to eligibility | Earlier n | Earlier P95, m | Earlier cover, pp | Later n | Later P95, m | Later cover, pp |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Primary | 336 | 0.026 | −0.114 | 246 | −1.946 | −9.206 |
| Include shared and edge locations | 365 | 0.081 | −0.003 | 286 | −2.026 | −9.572 |
| Allow any intervening classes | 339 | 0.041 | −0.049 | 251 | −1.891 | −8.911 |
| Require full work-unit footprint | 330 | 0.050 | −0.010 | 243 | −1.942 | −9.218 |
| Match by ground and slope bins | 327 | 0.376 | 0.990 | 245 | −1.522 | −7.753 |
| Three-year removal window | 329 | −0.196 | −0.502 | 285 | −1.962 | −9.092 |

For the same 245 later activities with terrain matches, the primary
differences are −1.916 m and −9.078 points. Matching reduces them to
−1.522 m and −7.753 points. The 327 earlier matches move from 0.018 m
and −0.172 points to 0.376 m and 0.990 points. For the wider time
window, only 232 earlier and 195 later activities qualify in both
analyses. Read `common_primary`, `primary_mean` and `variant_mean`
together to distinguish changed membership from changed estimates.

Under `structure/field` the [comparison code](../../ingest/atlas_structure.py)
writes `structure-membership.csv.gz` for all decisions at each native
center, `structure-contrasts.csv` for each activity and variant,
`structure-bins.csv` for terrain strata and `structure-groups.csv` for
the 508 summary rows. The [separate reader](../../ingest/atlas_verify_structure.py)
reconstructs all 2,511,048 decisions and 8,142 contrasts. With
`--geotiffs` it also recomputes the native pixel means from the 3 m files.

```bash
python3 -BI ingest/atlas_structure.py "$DATA" --replay
python3 -BI ingest/atlas_verify_structure.py "$DATA"
python3.13 -Bu ingest/atlas_verify_structure.py "$DATA" --geotiffs
```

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

### How much of the trip is actually mapped?

Open **Haul** on Calcasieu record `5752816010602`. The original
in-state route has just two vertices, 123 m apart by road. The
activity reference is 5,196 m from the first vertex and the candidate
is 1,105 m from the last. A calculation based only on the mapped
segment would price about 2% of the sum of these distances. The two
orange segments on the diagram show where road information is missing.
They do not identify a meter of usable road. The diagram scales to
each trip. Compare the numbers to compare distances.

In **Evidence** choose **In-state gaps at least as long as road**
to find the ten activities with this problem. Search for a registry
ID to find activities where the site appears in any of the four
rankings. Select a ranking on an activity to see its map. Set the
truck rate and short tons yourself. **Save trip comparisons** writes
the four choices, input assumptions, one-way lengths in metres,
simplified lines, unpriced gaps and source digests. The first screen
keeps the previously published metre rounding. All other screens
use unrounded mapped lengths in the calculation.

### What if the first candidate cannot take the load?

The [source check](../../ingest/atlas_road_sources.py) reads the archived
[EPA ECHO export](https://echo.epa.gov/files/echodownloads/echo_exporter.zip).
Of 3,247,913 rows, the two-state screen retains 31 Louisiana and 21
Texas sites. It requires industry code 321113, active flag Y, a usable
position and an unambiguous registry ID among wood-related records.
These are candidates at the date of the source snapshot. There is
no acceptance, capacity, timber specification or price record.

The [road calculation](../../ingest/atlas_road_graph.py) uses classes
S1100 and S1200 of the archived 2025 Census TIGER/Line files for
[Louisiana](https://www2.census.gov/geo/tiger/TIGER2025/PRISECROADS/tl_2025_22_prisecroads.zip)
and [Texas](https://www2.census.gov/geo/tiger/TIGER2025/PRISECROADS/tl_2025_48_prisecroads.zip).
It attaches the activity's original interior point and each registry
coordinate to the nearest published vertex in its own state using
EPSG 5070. It uses GRS80 ellipsoid distances for edges and gaps.
The origin limit is 25 km and the candidate limit is 10 km. These
are screening cutoffs. No local connector is invented.

The joined graph has 1,147,844 vertices and 1,156,045 distinct
undirected edges. Fifteen published vertices occur in both states.
A road crossing in a picture does not create a junction. Conversely,
an identical vertex need not permit a truck to turn there. An
alternative route through a third state is outside this comparison.

The [comparison](../../ingest/atlas_road_choices.py) holds those fitted
endpoints fixed. Each successive row asks a separate question.

| Ranking | What changes |
| --- | --- |
| In-state | Reproduce the previous choice by minimum mapped distance using only roads and candidates in the activity's state. |
| Two-state | Permit both networks and candidate lists. Minimize mapped distance. |
| Count gaps | Minimize mapped distance plus the two straight gaps. This tests sensitivity to the locations used to enter and leave the network. |
| Substitute | Remove the winner of the preceding row, all sites within 1 km of its registry location and all sites at its road vertex. Rank the remaining candidates by the same sum. |

Ties use the shorter candidate gap, then registry ID. If the activity
and candidate use the same vertex, there is no positive road length
to price. The screen preserves that result instead of advancing to
another candidate. A different location can have the same operator,
share roads or face the same closure. The substitute exercise tests
the loss of a location. It does not establish an independent buyer.

### What changed across the 1,357 activities?

All 41,607 in-state pairs and all 70,564 two-state pairs have a
network distance. Those counts include the shared vertex for Calcasieu
record `6976004010602` and site `110071842212`. Their gaps total
6.305 km. The first three rankings select that site and give no
price. The substitute has 22.776 km of mapped road. Without a positive
first trip this record cannot contribute a difference.

Across the other 1,356 activities the original destination and all
three original lengths reproduce to the published metre. Median
mapped distance is 29.394 km and the median combined gap is 2.684 km.
The median of the individual gap shares is 8.5%. In 46 records the
unmapped portion accounts for at least a quarter of the sum.

Joining the two states changed no first choices. Counting both gaps
changed two, Winn records `3500778010602` and `3827015010602`. They
use the same origin vertex. Site `110007302711` adds 274 m of road
compared with `110013389289`, but saves 310 m of gap. A difference
of just 36 m in the sum is small given what is unknown about the
actual entrances. Both are examples of the same network comparison.

Removing the leading location and its neighbors leaves a positive
mapped substitute for all 1,357 activities. On the 1,356 paired
records, the additional one-way distance including gaps has a median
of 4.873 km. The middle half ranges from 3.042 to 11.811 km. The mean
is 10.530 km and varies from 5.386 to 13.993 km when one district at
a time is left out. In **Evidence**, select **Substitute adds at
least 10 km** to see all 367 such cases.
Of these, 255 add at least 20 km.

| Ranger district | Paired activities | Median additional km | Substitutes in the other state |
| --- | ---: | ---: | ---: |
| Angelina | 14 | 0.189 | 0 |
| Calcasieu | 516 | 10.840 | 0 |
| Catahoula | 110 | 5.193 | 0 |
| Davy Crockett | 24 | 1.870 | 0 |
| Kisatchie | 193 | 3.042 | 0 |
| Sabine | 8 | 22.492 | 7 |
| Winn | 491 | 4.462 | 0 |

Only 14 of 52 candidates lead the gap ranking for the paired records.
The most common replacement, from `110071842212` to `110033648658`,
occurs 251 times. Repetition, nearby origins and the eight-record
Sabine denominator all matter when interpreting the district results.
Each record counts once regardless of acreage or potential loads.

### Replaying the road comparisons

Start in the repository with the GIS environment described below.
All files are read locally. The two Python 3.13 commands rebuild the
networks and the path choices, checking against `structure/access`.
The other two use only the standard library.

```bash
NET=ae351453dcff9e75a210dca6e9af2467d0528045ee97523abcf00eb25ee6552b
TRIPS=6a9dd3a7abc26f4e669bac60e28c3d8947918f951ad181230ecd42f852a5c979
python3 -BI ingest/atlas_road_sources.py "$DATA"
python3.13 -Bu ingest/atlas_road_graph.py "$DATA" --replay
python3.13 -Bu ingest/atlas_road_choices.py "$DATA" --pin "$NET" --replay
python3 -BI ingest/atlas_verify_roads.py "$DATA" --pin "$TRIPS"
```

For each of 104 candidate and network combinations the solver checks
that no edge shortens the computed distance and every reachable
nonterminal vertex has an edge to a smaller value that accounts for
the distance. The edge sum tolerance is one millionth of a metre.
The [independent reader](../../ingest/atlas_verify_roads.py) checks
the endpoint tables, all four rankings, 40 summaries and the original
TIGER shape and attribute bytes for the 2,581 selected paths. The
atlas uses 53,424 display vertices from 1,385,032 retained in
`paths.jsonl.gz`. Lengths come from the full paths. The portable
check alone cannot exclude a shorter path elsewhere on the graph.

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

The [individual report check](../delivery/artifacts/7250e22f2e85b3c35ce51e7650f9e817a09417c2bb6cd930e265ff20e76ee3a2)
replays mortality sensitivity replicate 6. Both fits converged, yet the
joint statistic was 14.8684 against a threshold of 14.3371. It counts
as a miss. The aggregate already used the correct rule. Use the corrected
individual report in `6d2b5f1c` or later. The
[worker run](../delivery/artifacts/b3f1e36327d8c3bcdcdeb863909d6898b118ee0bebaf5f1156d7d319181a8863)
also checked negative cases in both the normal build and the test layer,
including a duplicate registration in a temporary fixture.

### What the four equations selected

The M-FIA synthetic panel spans 40 counties and 1,920 eligible initial
stems. Of the 859 measured survivors, 36 had an unchanged or smaller
diameter. The mortality fit uses all 1,920 stems with known status and
predictors. The height and ingrowth fits each use 320 observations.
Each selection path holds out whole counties in five folds and scores
the mean negative log likelihood per held row. The selected step is the
first within one paired county standard error of the lowest loss.

| Equation | Steps including intercept | Minimum-loss step | Selected step | Selected terms beyond the intercept |
| --- | ---: | ---: | ---: | --- |
| Diameter | 13 | 6 | 3 | Log diameter, basal area and site index |
| Mortality | 13 | 5 | 3 | Squared diameter, larger-tree basal area and log crown fraction |
| Ingrowth | 8 | 1 | 1 | Basal area with a sampled exposure offset |

Height uses a fixed Wykoff form. The fitted intercept and slopes match
the noiseless synthetic curve. The estimated growth slopes are 1.4665,
−0.01192 and 0.02341 for targets of 1.45, −0.012 and 0.022. The residual
SD is 0.3264 for a target of 0.33. The county covariance covers all 19
parameters together, including log residual SD. The fitted correlation
between equations matters when projecting growth and survival together.

The simulated mortality law used **no crown effect**. The selection
procedure added log crown with an estimated coefficient of 0.2113 and a
county standard error of 0.0814. A coefficient more than two standard
errors from zero can appear after searching a sequence of models. The
standard error is conditional on the selected form. One synthetic panel
cannot measure how often this happens or justify using the crown term
in a real stand.

The [receipt](../delivery/artifacts/cbd195475f656208c1fb22b78176a596b7f683e7ffba2c6e0ad27bab82afcd12),
[selection paths](../delivery/artifacts/73c4a1d9ac1c105e998c196c16fa86fedcfbacd2100819306c5b1497e81e89dc),
[coefficients](../delivery/artifacts/eb3fb13a87f82917abe7d5ca0f34b39bdee53e59d9b041b457905f471173f1d6)
and [joint covariance](../delivery/artifacts/456cf95f85e4bba09e21c7e3670914e5d0400b25646dc6ee113ed38e2bc55c17)
are the actual P-8 bytes. The [independent reader](../../e2e/wp05_mfia.py)
rebuilds the provisional identity with `b3sum`, checks the measurement
protocol and equations, and audits the selection and coefficient layout.
The `--lineages` option also reconstructs all 1,920 synthetic IDs. The
provisional candidate carries no inflation or registered recovery result.

```bash
python3 -BI e2e/wp05_replay.py
python3 -BI e2e/wp05_mfia.py --lineages
python3 -BI -m unittest discover -s e2e -p 'test_wp05_*.py'
python3 -BI -m unittest discover -s ingest -p 'test_*.py'
```

### How a density change enters a forecast

The [projection](../../crates/fforest-growth/src/fit/mfia/project.rs)
computes competition on the live opening records. All species contribute
to basal area. Two trees of equal diameter see the same basal area in
strictly larger trees. The dominant height calculation takes the last
diameter group in proportion to its live weight when the group crosses
40 trees per acre. Only loblolly records receive predictions here.

For a conditional growth draw, first calculate the five-year change
in squared diameter inside bark. Convert that to a diameter increment
before scaling by years divided by five. Height uses that same five-year
endpoint. Mortality compounds over the requested years. A fresh opening
after an intervention changes all subsequent competition terms.

One [synthetic check](../delivery/artifacts/bf4ddccb19f363ad6c99c185c2d50e73fe97851dee76c4adac95314051338abb)
starts with 90 trees per acre in the smallest diameter group. After two
years the check reduces that group to 15. The fitted arrival rate for
the first two years and the lower rate for the final three give **11.76
expected arrivals on the subplot** at the five-year boundary. Holding
the starting density fixed would give 16.15 and using the final density
throughout would give 8.82. The step accumulates exposure by interval.
These are expected counts. They do not count measured seedlings, predict
a particular operation or establish that thinning causes this response.

### When does another term improve predictions?

The original example prompted a separate experiment. Its seed 124 stays
outside the new sample. We fixed the design at `05d444ee` before the
300 [trial records](../delivery/artifacts/ae0ac8833beeaf96e48a3c59b3a1ea2d1f30505b3cc4190d16b8576bdf013ee7) were drawn.
The [experiment](../../crates/fforest-growth/src/fit/mfia/tests/selection.rs) compares
the same selection rule with a fixed model using squared diameter and
basal area in larger trees. Both include an intercept. For each case there
are 100 fits of each model, 40 training counties per fit, and 40 entirely
new evaluation counties with 48 trees each. All 600 fits completed.

| Simulated law | Selected exactly the planted predictors | Included extras | Selected crown | Better / tied / worse on new counties |
| --- | ---: | ---: | ---: | ---: |
| Two predictors | 84 | 16 | 0 | 0 / 84 / 16 |
| Plus a crown effect | 93 | 7 | 100 | 100 / 0 / 0 |
| Unobserved county effect | 83 | 17 | 3 | 0 / 83 / 17 |

Each pair uses the same trees. A win means lower mean squared error
against the generating five-year mortality probability. This is the
expected excess Brier score over knowing the probability. Ties allow
an absolute difference of 10⁻¹². No evaluation events are used to fit or
choose terms. These probabilities are available because the process
is simulated. In real inventories we observe outcomes subject to censoring.

| Case | Selected risk error | Fixed risk error | Mean selected minus true probability |
| --- | ---: | ---: | ---: |
| Two predictors | 0.000400 | 0.000302 | −0.00127 |
| Crown | 0.000438 | 0.004162 | −0.00131 |
| County | 0.021284 | 0.021114 | +0.00638 |

**Check the high-risk tail.** With a hidden county effect, 13,412
evaluation trees fell in the 80–100% predicted bin. Mean predicted
mortality was 88.78% and mean generating risk 84.42%. The average bias
over all trees was just 0.64 percentage points. Three fits selected
crown with a conditional 1.96-SE interval excluding zero even though
the planted crown effect was zero. One fit, seed 78044, substituted log
diameter for squared diameter. In the real-effect simulation, the mean
selected crown coefficient was −0.556 against a planted −0.55.

The generator uses annual log hazard −5 + 0.007 D² + 0.028 PBAL,
where D is true opening diameter in inches and PBAL is larger-tree
basal area in square feet per acre. The crown case adds
−0.55 ln(crown fraction / 0.5). The third case instead adds a shared
normal county effect with SD 0.65 and mean −0.65²/2. Neither candidate
observes that effect. Comparing to conditional latent risk includes
unpredictable county variation. All cases share the same draws, four-
or six-year checks, independent removals, and 0.12-inch measurement
noise before rounding to tenths. Philox kernel 1001 uses seeds
78000–78099 for training and 79000–79099 for evaluation.

The [reader](../../e2e/wp05_selection.py) checks all paths, denominators,
paired outcomes and five probability bins from the retained records.
The [independent computation](../../e2e/wp05_selection_fit.py) redraws
the synthetic observations, checks the likelihood scores, calculates
county-clustered standard errors and evaluates held risks. With NumPy
and `b3sum`, `--refit-path` also fits every candidate in all five folds.
The figures describe these three designs. They provide no calibration
of forest mortality or crown response in a particular stand.

The independent run reproduced all 300 choices across **118,500 fold
fits**. The largest absolute differences were 1.31 × 10⁻¹² or less for
standard errors and 3.81 × 10⁻¹³ or less for held-bin sums.

```bash
python3 -BI e2e/wp05_selection.py --input docs/delivery/artifacts/ae0ac8833beeaf96e48a3c59b3a1ea2d1f30505b3cc4190d16b8576bdf013ee7 --refit-path
```

## Checking a copy of the atlas

The portable checks ran in isolated Python 3.15.0. The spatial replays
used Python 3.13.9, NumPy 2.3.5, SciPy 1.17.1, Rasterio 1.5.2 with
GDAL 3.12.2, Affine 3.0.1, Shapely 2.2.0 with GEOS 3.14.1, pyproj
3.8.0 with PROJ 9.8.1, laspy 2.7.0 and lazrs 0.8.2. The archive
uses zlib 1.2.12. The raw exports remain on the data drive. A change
in compression or projection software can change bytes even when a
rounded summary looks unchanged.

The following setup uses the owner's mounted read-only GIS environment.
Run from the checkout with the data volume mounted. Elsewhere, use
the same package versions, adjust the paths and keep the relative
layout of the source files. The packaged atlas opens without Python.

```bash
export DATA=/Volumes/USBNVME16TB/franken_forestry
GEO=/Volumes/FForestGeo
PROFILE_BASE=${TMPDIR:-/tmp}
export PYTHONPATH="$PWD/ingest:$GEO/routing:$GEO/lib"
export TMPDIR="$DATA/tmp" PYTHONDONTWRITEBYTECODE=1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 RAYON_NUM_THREADS=1 GDAL_CACHEMAX=192
```

The [read-only check](../../ingest/atlas_verify_catalog.py) uses Python
3.11 or later and the [guide reader](../../ingest/atlas_guide.py).
Run it from the repository root with the data directory as its argument.
It does not execute JavaScript, request a web page or rebuild a measurement.
It reselects the national screen from the FIA table, checks the four
estimates, relative sampling errors and plot counts, and rebuilds the
40 state summaries. It adds the unrounded estimates before rounding
each total. Adding the printed state totals can differ by a few
hundredths of an acre.

```bash
DATA=/Volumes/USBNVME16TB/franken_forestry
python3 -BI ingest/atlas_verify_catalog.py "$DATA"
```

Compare the printed SHA-256 of `atlas.json` with the digest in the
retained publication receipt. Supply that digest with `--sha256` to
require a specific edition. Without a separate digest the result shows
only that the files agree with the manifest on the same disk.

The check reads both pages, their embedded sources, the activity and
image indexes, all downloads, the 11-band GeoTIFFs and the script bytes.
It compares the calendar, image coverage, six contrasts and displacement
results used by the filters with the CSVs, including activities whose
images you never open.
It follows 40 local links in seven supporting pages, including the two
older READMEs. Those links reach six files outside the direct download
list. Publisher links require a connection. The check counts those
links without contacting their hosts.

Use `--sources` with the checkout that produced the atlas to compare
the source files and cited evidence as well. For a faster inventory,
`--quick` skips the byte digests of the annual array, activity scripts,
image scripts and survey rasters. It still checks the two pages and
downloads and detects stale or missing scripts. A same-length change
in a skipped file requires the full check.

### Rechecking the national tables

The catalog check also compares the intermediate ranking with its
source inventory. It checks all 629 selected records in acreage order,
including ownership subtotals, missing estimates, the 20% flags and
historical boundary codes. It verifies the digests recorded by both
earlier studies.

With the original captures and layer summaries on the drive, run
these additional checks from the checkout or extracted archive.
The [FIA reader](../../ingest/fia_counties.py) joins 12 public reports.
The [layer reader](../../ingest/timber_screen.py) joins the 629-area
ranking with 13 saved summaries. Each command compares the resulting
CSV byte for byte with the copy used by the atlas. A successful
comparison prints nothing.

```bash
U="$DATA/us-timberland"
N="$DATA/national"
python3 -BI ingest/fia_counties.py "$U"/report-{3,18}.json \
  "$U"/{middle,north,sabine,south,west}-{208,232}.json | cmp - "$U/atlas/counties.csv"
python3 -BI ingest/timber_screen.py "$U/atlas/major-areas.csv" "$N/results" | cmp - "$N/landscapes.csv"
```

These commands use Bash or zsh brace expansion. They check the joins.
For the original work that generated the layer summaries from raw
spatial inputs, see the [national source checks](../delivery/artifacts/95056c7928ae3d2d299d9ae34b8dc6d15db4c534c5e644fc2ba34636ea7b1227).

### Reproducing this edition away from the original checkout

The **Atlas source, tests and cited files** download is
`atlas-source.zip`. It contains the field atlas scripts, viewer,
checks, tests, license, this Markdown guide and the repository files
the guide cites. The ZIP has neither raw data nor a GIS installation.
The historical growth and national studies have their own dependencies.
To run a field check, use the source that accompanies the atlas.
The current repository may have moved on.

First compare the digests of `atlas.json` and `atlas-source.zip`
with the retained publication receipt. The first command below
prints both. Extract the checked copy into a new directory, separate
from the data. Here `CHECKOUT` is the location of that new directory.

```bash
shasum -a 256 "$DATA/atlas.json" "$DATA/atlas-source.zip"
CHECKOUT=$(mktemp -d)
python3 -BI -m zipfile -e "$DATA/atlas-source.zip" "$CHECKOUT"
cd "$CHECKOUT"
python3 -BI ingest/atlas_verify_catalog.py "$DATA" --sources
python3 -BI -m unittest discover -s ingest -p 'test_*.py'
node --test ingest/test_atlas_*.mjs
```

The standard library run skips tests that require GIS packages.
Repeat the environment setup from the extracted directory, including
the new `$PWD/ingest` on `PYTHONPATH`, then run
`python3.13 -Bu -m unittest discover -s ingest -p 'test_*.py'`.
The [source packer](../../ingest/atlas_source.py) includes a fixed
list of files in sorted order with uniform timestamps. The verifier
checks the ZIP itself and every member against the manifest even
without a checkout. The separate `--sources` step checks the files on
disk as well. A page replay compares all four root files byte for byte.

To compare the contents of the primary browser files with the
underlying measurements, run the [activity reader](../../ingest/atlas_verify_inspect.py)
on a copy that includes the source arrays.

```bash
python3 -BI ingest/atlas_verify_inspect.py "$DATA"
```

This reads each local script as a single literal callback. It checks
the 22 typed arrays against the surface, elevation, point and history
files. It reconstructs the annual pixel identifiers, including nearby
pixels outside the displayed window. It checks the class bytes and
all six comparison flags in position, the activity and survey dates,
the terrain groups and the road geometry linked to each candidate.
That comparison catches a displaced value even if a writer can
reproduce the same displacement. It cannot establish mill availability,
road access or the accuracy of the observations.

The check matched 29,854 arrays, 162,638,314 displayed returns and
45,960,221 annual values. The last count includes masked values and
repeated locations. It equals 41 years for each of the 418,508
footprint and 702,473 nearby memberships.

### Before changing the current pages

The [builder](../../ingest/atlas_catalog.py) requires the complete
regional roster, aerial comparisons, displacement checks, activity files
and GeoTIFFs. From the repository root, stage a full check under
`tmp`. This needs Pandoc, `b3sum`, Node and Chrome in addition to Python.
The browser check uses a private profile and a pipe, with no web server.

```bash
CHECK="$DATA/tmp/atlas-review"
python3 -BI ingest/atlas_catalog.py "$DATA" --review "$CHECK"
python3 -BI ingest/atlas_verify_catalog.py "$DATA" --review "$CHECK" --sources
TMPDIR="${PROFILE_BASE:-/tmp}" node ingest/atlas_browser.mjs "$DATA" --review "$CHECK" --all --frames
```

The staging pages say **Isolated full check**. They load the complete
data and keep the same coverage requirements as a publication. The
separate `--sample` mode accepts a subset and can omit imagery. Neither
mode writes the current root pages. On a prepared drive, `--publish`
creates the root files and refuses to replace different published bytes.
To reproduce them in memory and compare the results, use `--replay`.

```bash
python3 -BI ingest/atlas_catalog.py "$DATA" --replay
TMPDIR="${PROFILE_BASE:-/tmp}" node ingest/atlas_browser.mjs "$DATA" --all --frames
```

The [browser check](../../ingest/atlas_browser.mjs) compares resolved
downloads, raster links and local script requests with the expected
files. It also exercises the timeline, arbitrary sections, photo pairs,
filters, keyboard navigation and narrow layouts. It requires exit
status zero from the browser as well as the test driver. A separate
profile is created in the system temporary directory for each run.
Keep that directory on a local file system that supports Unix sockets.
The downloaded files and any screenshots stay under `$DATA/tmp`.
Set `CHROME_BIN` to select a specific executable. In the 26-record
test, the macOS Chrome app completed the page assertions but its
shutdown watchdog returned status 2. Chrome Headless Shell 159.0.8154.6
passed the same checks and exited cleanly. Passing these checks
establishes what the tested browser could read from this copy. It cannot
establish whether the records match current conditions in the field.

For a shorter check of the supporting maps, run
`node ingest/atlas_browser.mjs "$DATA" --maps` with a local `TMPDIR`.
It checks every displayed rank for all 17 national measures against
`national/landscapes.csv`, the 623 mapped identifiers, the separate
FIA acreage filter and all 1,357 activity IDs in the treatment and
overlap viewers. The full browser run includes these checks.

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
