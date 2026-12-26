# fforest-geo contract

Status: partial implementation (§0.4): L-05 exact geometric predicates (`vector::predicates`, `vector::expansion`) and owned std-only Classic GeoTIFF/COG reader (`raster`, `cog`, partial `BD-134` pending live `FF-ORA-GDAL` captures and owner `OPEN-GEO-TIFF` decision record). Version: none yet. Determinism: straight-line IEEE arithmetic on exact predicates; exact byte/sample decoding and rational `Ratio` resampling weights.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): CRS subset and formats; modules crs, vector, raster, cog, gpkg, shp, las. Layer: V ingest (asupersync-free) (§31.5). Closure: ingest. Unlocked at M0.

## Ownership and exclusions

### vector::predicates (BD-444)

`vector` owns the exact geometric predicates every vector check uses: BD-135's validity checks and BD-137's overlay
call only these, never a float orientation test (B3D-WP-04-12). The predicates are FrankenSim's, lifted (L-05); this
crate adds no predicate of its own.

### raster and cog (partial BD-134, ADR-LB-06)

`raster` owns the std-only Classic GeoTIFF/COG container parser, strip/tile decoders (None, TIFF 6.0 LZW, zlib
DEFLATE with Adler-32, PackBits), predictors 1/2/3, GeoKey extraction and declared CRS/vertical checks, strict
nodata decoding (`None`, never `0`), and `Nearest` / `AreaWeighted` resampling. `cog` owns IFD overview chain
validation, overview selection, and optional ghost-header inspection. No GeoTIFF writer exists in production code;
`fforest-geo` performs no filesystem, network, process, or clock I/O. Live `FF-ORA-GDAL` 3DEP/LANDFIRE/TreeMap
oracle captures and the owner's `OPEN-GEO-TIFF` decision-log entry remain open.

## Public types and formats

### vector::predicates and vector::expansion (BD-444)

- `vector::predicates`: `Sign { Negative, Zero, Positive }` (`Zero`: the determinant is exactly 0),
  `Stage { Filtered, Adaptive, Exact }`, `orient2d`, `orient3d`, `incircle`, `insphere` and their `*_with_stage`
  forms, and the Simulation-of-Simplicity tie-breakers `orient2d_sos(pa, pb, pc, ia, ib, ic)` and
  `orient3d_sos(pa, pb, pc, pd, [u64; 4])`.
- `vector::expansion` (file `vector/predicates/expansion.rs`): Shewchuk expansion arithmetic on
  `fforest_core::lift::eft` (`two_diff`, `fast_expansion_sum_zeroelim`, `scale_expansion_zeroelim`,
  `expansion_product`, `expansion_diff`, `expansion_sign`, `estimate`, `prod_diff`, `diff_expansion`).

The origin names, signatures and bytes are kept.

### raster and cog (partial BD-134)

- `raster`: `Tiff<'a>`, `open(&[u8]) -> Result<Tiff<'_>, Refusal>`, `SampleKind`, `Layout`, `NoData`,
  `RasterType`, `KeyValue`, `GeoKeys`, `LevelInfo`, `Band`, `Resample { Nearest, AreaWeighted }`,
  `LayerKind { Continuous, Categorical }`, `TargetGrid`, `ToSourcePixel`, `Resampled`, `resample`,
  `resampling_for(role)`, `check_declared_crs` (132), and `check_declared_vertical` (157).
- `cog`: `CogLayout`, `levels`, `select_overview`, and `inspect_layout`.

## Invariants and guards

### Exact predicates (BD-444)

- A sign is exact for finite inputs whose coordinate differences and their degree-≤5 monomials stay in the normal f64
  range: a float filter with Shewchuk's proven static bound, then (orient2d) the adaptive stages or the exact
  expansion stage. The four origin degeneracies (collinear, cocircular, coplanar, cospherical) give `Zero`.
- Non-finite coordinates and detected intermediate overflow panic before any sign is returned (fail closed).
- `orient2d_sos` and `orient3d_sos` never return `Zero` for distinct indices, are antisymmetric under argument swaps
  and resolve identical ties identically.
- Straight-line IEEE arithmetic: the same bits on every conforming target.

### GeoTIFF/COG subset & resampling (BD-134)

- Every entry point borrows `&[u8]` (no filesystem paths). Classic TIFF only (`II`/`MM`, magic 42); IFD chain loops,
  truncated chunks, non-decreasing overview sizes, BigTIFF, unsupported compressions/predictors/sample formats,
  `PlanarConfiguration != 1`, palette images, mask IFDs, and rotated/sheared `ModelTransformation` matrices refuse
  `FFOREST-REF-158` with no partial output.
- Absent pixels (`GDAL_NODATA` or `NaN`) decode strictly as `None` and are never coerced to `0` (`INV-LB-7`).
- `Resample` exposes exactly `Nearest` and `AreaWeighted`; `resampling_for("dem")` selects `(AreaWeighted,
  Continuous)` and every categorical role selects `(Nearest, Categorical)` (`B3D-WP-04-70`). Categorical
  area-weighted output returns exact `Ratio` class fractions summing to `1` over present overlap.

## Refusals

- `FFOREST-REF-132` (`UnregisteredCrs`, exit 3): missing/undeclared CRS, GeoKey mismatch against declared EPSG, or
  user-defined GeoKey `32767` (`check_declared_crs`, `B3D-WP-04-63`).
- `FFOREST-REF-157` (`VerticalReferenceMismatch`, exit 3): present `VerticalCSTypeGeoKey` (4096) or
  `VerticalUnitsGeoKey` (4099) disagreeing with declared vertical reference (`check_declared_vertical`,
  `B3D-WP-04-65`).
- `FFOREST-REF-158` (`UnsupportedSourceEncoding`, exit 3): TIFF/GeoTIFF encoding outside the admitted subset or
  structurally malformed bytes (`B3D-WP-04-67`).

## No claims

### Exact predicates (BD-444)

No claim below the normal range: a computation that underflows to subnormals is outside the certificate (the origin's
no-claim, inherited). No claim of throughput beyond the origin's filter-rate tests.

### GeoTIFF/COG reader (BD-134)

No claim of live `FF-ORA-GDAL` 3DEP/LANDFIRE/TreeMap parity until pinned oracle captures and the owner's
`OPEN-GEO-TIFF` decision-log entry land. The reader returns native pixels and makes no single-pixel TreeMap claim.

## Stack, lifts and analogues

### L-05 (BD-444)

`vector::predicates` and `vector::expansion` are lift L-05 (`registries/lifts.toml`, unlock M1): FrankenSim
`crates/fs-ivl/src/predicates.rs` and `crates/fs-ivl/src/expansion.rs` at the FF-SIM-00 pin
`f2cc89fb856c8a187c5ff93f786ab399ffb9fa87` (blobs `1ff2cf9b…` and `7122e623…`). Nothing is excluded. Each file has two
registered patches, the provenance header and one path prefix (`fs_math::eft` → `fforest_core::lift::eft`;
`crate::expansion` → `super::expansion`, with `expansion` declared beside `predicates` in `vector/mod.rs`). Both `mod`
lines carry `#[rustfmt::skip]`; `xtask check-lifts` replays the files, and they are never edited in place
(INV-SCOPE-3). The golden `vector::golden::l05_predicates_match_origin` compares the sign and stage of the origin's
fixtures and of 6 × 10⁴ drawn cases (lattice, ulp-perturbed degeneracies, floats; SeedRoot domain
`GATE-LIFT-01/L-05/v1`) with the origin's at the pin (`tests/golden/lift/L-05/`, origin side from
`crates/xtask/golden_gen`).

The only dependency is `fforest-core` by path (S0, asupersync-free, §30.5). No runtime and no FrankenSim crate enter
the ingest closure.

### Owned GeoTIFF/COG decoder (BD-134)

Pure Rust `std`-only implementation with `fforest-core` only; zero external compression or GIS crates added to
`ingest/Cargo.lock`.

## Verbs and gates

### GATE-LIFT-01 (BD-444)

L-05 is GATE-LIFT-01's M1 row (§31.10). Its record is made once M1 is the active milestone.

### Raster/COG unit, property, and probe tests (partial BD-134)

`cargo test --manifest-path ingest/Cargo.toml -p fforest-geo` runs all 23 named `raster::tests::*` tests (including
the 10,000-raster Philox round-trip property suite across all 10 `SampleKind`s) and
`cog::tests::overview_levels_decrease_and_select`. `examples/geo_cog_probe.rs` exposes the pure bytes-in probe.

## Split or retirement

No split planned through M4 (§31.4).
