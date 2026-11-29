# B3 batch WP-04-G (decisions on the WP-04-FIX requests)

4 rows, 7 edits, 0 patches, 10 routes. Apply files: EDITS/PATCHES/ROUTE_WP-04-G.tsv. PATCHES has a header only: every bead these rows touch already cites the §13.4 or §13.7 text that changes, and BD-126, BD-130, BD-132, BD-136 and BD-141 are over 800 characters, so the changes are routed.

Owner values: none. Every value here is a spelling or a type; the crosswalk reviewer is whoever reviews.

## B3D-WP-04-96 (plan+beads)

Option (a), with the register's spellings:
- `source` is "sn/dgf.f:<first>-<last>@5315d09e".
  - It uses the plan's own path:line-range citation form (`sn/dgf.f:1039-1112`) and the `id@revision` form of FMT-KA-1's supersedes (B3D-WP-07a-03).
  - first ≤ last, and both lie within 1039–1112, the parsed range. A one-line row is written "<n>-<n>".
  - The revision is part of the value. A re-pinned FVS source therefore makes every row's source stale, rather than silently reusing a review.
- `evidence` is "" while admitted = false. The growth maintainer's review sets admitted = true and evidence = "<PersonId> <RFC 3339 UTC to the second with Z>".
  - The reviewer is the Principal::Human person, named by PersonId as B3D-WP-08-19's reviewer is.
  - The timestamp is spelled as FMT-DRIFT-1's `at` (B3D-WP-00-44).
  - The value is split at its last space.
- Errors: admitted = true with an empty or malformed evidence, admitted = false with a non-empty evidence, or a malformed source refuses 218 at parse (B3D-WP-04-33's malformed-row rule).
- The §13.4 struct keeps both fields as String; its comment now states the spellings.
No owner value is needed. The reviewer's identity is whoever does the review.

Reason: Request B3D-WP-04-96 (raised by WP-04-FIX): the crosswalk's `source` and `evidence` were typed only as String.

Beads: BD-126: parser checks the spellings (routed; its done_when is over 800 characters, so no text is added)

## B3D-WP-04-97 (plan+beads)

Option (a). LandbaseRow is an enum with one variant per §13.7 `--layer` value, plus a leading Area row on the coverage layer (edit below). Each variant is the §13.4 row it reads, with every measured integer typed:
- Areas and lengths become ExactQty in AreaGis's and RouteClaim's units: area_cm2 is m², scale 4, and *_mm is m, scale 3.
- Slopes become Ratio: slope_p50_permille / 1000 and slope_p90_permille / 1000, in lowest terms.
- bearing_ddeg becomes a Ratio of one turn (ddeg / 3600). QuantityKind has no angle kind, so an angle cannot be an ExactQty.
- Ids, bools, Known tags, OpeningKind, SeasonMask and enum tags that name a method (TerrainSource, DistanceBasis) stay as they are. These are -16's non-measurand fields: B3D-WP-04-16 already reads counts and calendar fields that way.
Per layer:
- **coverage:** first `Area { area_gis: Known<ClaimCard> }`. This is the row that carries the area_gis claim. Its ClaimCard is the card of `area_gis_claim` (B3D-WP-04-25), minted in the caller's world with the caller's origin and label and never stored. It is Unknown where the unit has no areas row. Then come the unit's Coverage rows, one per cell in CellId order.
- **terrain:** one Terrain row, the nominal class (B3D-WP-04-69).
- **adjacency:** one Adjacency row per neighbour.
- **openings:** one Opening row per record. The FootprintRef is left out, because its ConservativeEnvelope carries a bare `area_slack_cm2`.
- **routes:** one Route(RouteRead) row per (node, season). RouteClaim's distance and class_mix are already ExactQty.
For `--unit unit:<UnitId>` (a HarvestUnit, B3D-WP-04-54):
- Area comes from HarvestUnit.area, minted the same way.
- Routes are read by the UnitId.
- The other three layers list the rows of each stand in HarvestUnit.stands, each tagged with that Stand.
- Unknown reads keep -54's 136 and 138 refusals.
No owner value is needed.

Reason: Request B3D-WP-04-97 (raised by WP-04-FIX): LandbaseRow had no fields, and no row carried the area_gis ClaimCard that B3D-WP-04-16 requires.

Beads: BD-132: defines the enum; BD-141: fills it for inspect; BD-303 (WP-09): Data::Landbase rows are typed (all routed; BD-132 and BD-141 are over 800 characters, so no text is added)

## B3D-WP-04-98 (plan+beads)

Option (a). The crs.toml fence's commented-out keys become spelled keys (edit below):
- (1) Every EPSG code is the string "EPSG:<n>", as `code` already is. This covers datum, prime_meridian and method on [[crs]]; code and uom on [[crs.param]]; and source, target and method on [[operation]].
  - It matches B3D-WP-04-64's step names: "conversion:" + method gives "conversion:EPSG:<n>".
  - A code row is looked up by this exact string, and a value with no row refuses 132.
- (2) `units` is the UCUM code of the axis unit. It is "m" on projected and vertical rows (B3D-WP-04-65 already spells vertical rows 'm') and "deg" on geographic rows. UCUM is the standard ASCII unit code that 'm' already follows.
- (3) `reversible` is a bool. For EPSG:1188 it is true, because §13.4 admits it and its inverse.
- (4) [[operation.param]] rows have [[crs.param]]'s keys: code, name, value and uom.
The examples use only stated values: 5070 is Albers (9822), and EPSG:1188 maps 4269 to 4326 (§13.4 CRS). Only epoch stays commented out, because it is optional. No owner value is needed.

Reason: Request B3D-WP-04-98 (raised by WP-04-FIX): B3D-WP-04-62 left the value spelling of eight crs.toml keys and the [[operation.param]] keys open.

Beads: BD-136: builds registries/crs.toml with these spellings (routed; its done_when is over 800 characters)

## B3D-WP-04-99 (plan+beads)

Option (a):
- (1) `tier` is the LicenceTierKey variant name, "T1" to "T4". LicenceTierKey is LicenceTier without payload, and §30.6 spells enums by variant name (B3D-WP-00-16). The full LicenceTier, with its T2 and T3 payloads, is read from the corpus member, and a key that differs from the member's refuses 258, like -15's sha256 and vintage mismatch. B3D-WP-00-16's table form could spell the full LicenceTier here, but that would copy the member's obligations into a second file.
- (2) `vertical_rmse_mm` is a u32: the published vertical RMSE converted to mm and rounded up, so the -69 slope bound never shrinks. A dem source without it keeps -69's Unknown terrain.
- (3) `[[edition]]` holds only the TopologyEdition keys (B3D-WP-04-39). MaxOpening.limit and window_y are §16 schedule values: `SharedRow::MaxOpening { limit, window_y, edition }` already carries them, keyed by the same RuleEditionId. So the §16.4 wedge bullet now says that its topology part is the [[edition]] row, and that MaxOpening.limit and window_y are the §16 row with the same edition (edit below). The FS-2 editions follow the same split.
The fence comments change to match. No owner value is needed.
(Plan: 4 edits; all are in EDITS, applied in file order.)

Reason: Request B3D-WP-04-99 (raised by WP-04-FIX): tier's spelling, vertical_rmse_mm's type and the [[edition]] / §16.4 split were unstated.

Beads: BD-130: tier key check (258) and the u32 vertical_rmse_mm; BD-138: reads vertical_rmse_mm; BD-127, BD-131: [[edition]] holds topology keys only; BD-351 (WP-11): MaxOpening from its §16 row (all routed; no done_when changes)

