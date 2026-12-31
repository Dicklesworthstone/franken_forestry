# fforest-geo contract

Status: partial implementation (§0.4): L-05 exact geometric predicates (`vector::predicates`, `vector::expansion`), owned std-only Classic GeoTIFF/COG reader (`raster`, `cog`, partial `BD-134`), owned std-only planar vector codecs, ESRI Shapefile reader/writer, OGC SF 1.2.1 exact polygon validation, rational `.prj`/GPKG CRS checks, and stage-2/3 receipts (`vector`, `shp`, partial `BD-135` pending `gpkg` via `fsqlite` and live ECOMAP/GPKG fixtures), owned std-only `FMT-CRS-1` CRS registry loader, registered transforms (Albers 9822, LCC 2SP 9802, Krüger 6th-order TM 9807, EPSG:1188), deterministic L-02 transcendentals, horizontal/vertical admission (`132`/`157`), half-to-even mm quantization, `TransformReceipt` / stage-4 receipts, and `RasterTransformMap` (`crs`, partial `BD-136` pending M1 `registries/crs.toml` unlock, `fforest-ingest::compile::stage4`, and live `FF-ORA-PROJ` captures), and owned zero-float exact arbitrary-precision rational stage-5 polygon∩grid overlay, DCEL face extraction, Hamilton largest-remainder rounding, 8-connected opening patch extraction, and `FaceId` packing (`vector::overlay`, partial `BD-137` pending `fforest-ingest::compile` assembly/seal, leaf CLI producer wiring, `--base/--ops` recompile, and `e2e/geo_coverage_seal.sh`). Version: none yet. Determinism: straight-line IEEE arithmetic on exact L-05 predicates, `i128` quantized geometry, L-02 deterministic transcendentals (zero `mul_add`, zero platform libm), and zero-float arbitrary-precision rationals (`BigRat`) for stage-5 overlay; exact byte/sample decoding and rational `Ratio` weights/parameters.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): CRS subset and formats; modules crs, vector, raster, cog, gpkg, shp, las. Layer: V ingest (asupersync-free) (§31.5). Closure: ingest. Unlocked at M0.

## Ownership and exclusions

### vector::predicates (BD-444)

`vector` owns the exact geometric predicates every vector check uses: BD-135's validity checks and BD-137's overlay
call only these, never a float orientation test (B3D-WP-04-12). The predicates are FrankenSim's, lifted (L-05); this
crate adds no predicate of its own.

### raster, cog, terrain, and lcms (partial BD-134, BD-138, BD-146, ADR-LB-06)

`raster` owns the std-only Classic GeoTIFF/COG container parser, strip/tile decoders (None, TIFF 6.0 LZW, zlib
DEFLATE with Adler-32, PackBits), predictors 1/2/3, GeoKey extraction and declared CRS/vertical checks, strict
nodata decoding (`None`, never `0`), `Nearest` / `AreaWeighted` resampling, stage-6 native-support terrain and
fuel-connectivity derivations (`raster::terrain`), and native-grid 8-connected LCMS fast-loss patch extraction
(`raster::lcms`, `>= 5` pixels kept across tile boundaries, smaller dropped and counted, `BET-LB-1` / `BD-146`).
`cog` owns IFD overview chain validation, overview selection, and optional ghost-header inspection. No GeoTIFF
writer exists in production code; `fforest-geo` library code performs no filesystem, network, process, or clock
I/O and stays strictly neutral (zero production dependency on `fforest-landbase`; dev-only path dependency for
`BD-145`/`BD-146` gate harnesses). Live `FF-ORA-GDAL` / `FF-ORA-PROJ` oracle captures and the owner's
`OPEN-GEO-TIFF` decision-log entry remain open.

### vector and shp (partial BD-135, ADR-LB-02, B3D-WP-04-61/-63/-66/-67)

`vector` owns the exact 2D planar feature model (`Ring`, `Polygon`, `Geometry`, `Value`, `Feature`, `CrsEvidence`,
`Layer`, `ReadOptions`, `GeometryMm`, `FeatureRef`), ISO 2D WKB/WKT and GeoPackage binary geometry blob codecs,
OGC Simple Features 1.2.1 exact polygon validation (`validate` using ONLY L-05 `vector::predicates` / `expansion`,
plus `validate_quantized` using exact `i128` cross products), exact-rational `.prj`/GPKG CRS evidence checks
(`CrsRows`, `check_declared_crs`), and deterministic stage-2 (`parse`) and stage-3 (`validate`) receipt rows.
`shp` owns the pure-Rust bytes-in ESRI Shapefile (`.shp`, `.shx`, `.dbf`, `.prj`, `.cpg`) reader and round-trip
writer. `fforest-geo::gpkg` via `fsqlite = 0.5.1` (FF-SQL-00) and live ECOMAP/GPKG fixtures remain pending.

### crs (partial BD-136, ADR-LB-02, FS-03, OPEN-LB-1, B3D-WP-04-61/-62/-63/-64/-65/-75/-94/-98)

`crs` owns the `FMT-CRS-1` §30.6 TOML registry loader (`Registry`, `INITIAL_CRS_TOML`, exact rational decimal/DMS
parameters, `FMT-CRS-1` & `FMT-CRS-1/def` digests, `impl vector::CrsRows`, fixed ESRI→EPSG method table), forward
and inverse methods `EPSG:9822` (Albers Equal Area), `EPSG:9802` (Lambert Conic Conformal 2SP), `EPSG:9807`
(Krüger–Karney 6th-order Transverse Mercator), and `EPSG:1188` (NAD83↔WGS 84 zero-translation geocentric shift),
deterministic transcendentals built solely on `fforest_core::lift::det` (L-02) and IEEE `+`/`-`/`*`/`/`/`sqrt`,
independent horizontal (`132`) and vertical (`157`) admission, vertex-only projection with half-to-even mm
quantization, sealed `TransformReceipt` (`FMT-LB-1/transform`), stage-4 (`project`) receipt builder, and
`RasterTransformMap` implementing `raster::ToSourcePixel`. Neutral types only (zero `fforest-landbase`
dependency). Repo-root `registries/crs.toml` (M1 allowlist), owner §33 EPSG mirror admission,
`fforest-ingest::compile::stage4`, and live `FF-ORA-PROJ` captures remain pending.

### vector::overlay (partial BD-137, ADR-LB-01, INV-LB-1, B3D-WP-04-12/-22/-23/-61/-66/-68/-75)

`vector::overlay` owns the zero-float, std-only arbitrary-precision integer/rational arithmetic (`BigUint`,
`BigInt`, `BigRat`) and stage-5 exact polygon∩grid planar subdivision: Liang–Barsky clipping, pairwise exact
segment splitting, CCW DCEL face extraction, nested-hole attachment, exact slab-scanline interior witness
classification, Hamilton largest-remainder rounding to exact cell area (`9,000,000 cm²` at 30 m), canonical
in-cell face ordering, 64-bit `FaceId` packing/unpacking, 8-connected ≥5-pixel opening patch extraction
(`BET-LB-1`), and stage-5 receipt rows. Neutral types only (zero `fforest-landbase` dependency).
`fforest-ingest::compile` assembly/seal, leaf CLI producer wiring, `--base/--ops` recompile, and
`e2e/geo_coverage_seal.sh` remain pending.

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

### raster, cog, terrain, and lcms (partial BD-134, BD-138, BD-146)

- `raster`: `Tiff<'a>`, `open(&[u8]) -> Result<Tiff<'_>, Refusal>`, `SampleKind`, `Layout`, `NoData`,
  `RasterType`, `KeyValue`, `GeoKeys`, `LevelInfo`, `Band`, `Resample { Nearest, AreaWeighted }`,
  `LayerKind { Continuous, Categorical }`, `TargetGrid`, `ToSourcePixel`, `Resampled`, `resample`,
  `resampling_for(role)`, `check_declared_crs` (132), `check_declared_vertical` (157),
  `raster::lcms::{LCMS_MIN_PATCH_PIXELS, LcmsTileGrid, LcmsPatchRecord, LcmsExtraction, lcms_fast_loss_patches,
  lcms_fast_loss_patches_detailed}`, and `raster::terrain::*`.
- `cog`: `CogLayout`, `levels`, `select_overview`, and `inspect_layout`.

### vector and shp (partial BD-135)

- `vector`: `Ring`, `Polygon`, `Geometry`, `Value`, `Feature`, `CrsEvidence`, `Layer`, `ReadOptions`, `RingMm`,
  `PolygonMm`, `GeometryMm`, `FeatureRef`, `from_wkb`/`to_wkb`, `from_wkt`/`to_wkt`,
  `from_gpkg_blob`/`to_gpkg_blob`, `validate`, `validate_quantized`, `CrsDef`, `CrsRows`, `CrsCheck`,
  `check_declared_crs`, `parse_exact_decimal_ratio`, `VectorStageCounts`, and `StageReceiptRow`.
- `shp`: `ShapefileBytes`, `read`, `read_with_options`, and `write`.

### crs (partial BD-136)

- `crs`: `EpsgCode`, `VerticalSpec`, `Direction`, `CrsKind`, `AxisOrder`, `ParamRow`, `CrsRow`, `OperationRow`,
  `Registry`, `INITIAL_CRS_TOML`, `TransformReceipt`, `Stage4Counts`, `FeatureMm`, `LayerMm`, `CompiledTransform`,
  `RasterTransformMap`, `admit_horizontal`, `admit_horizontal_vector`, `admit_horizontal_raster`,
  `admit_vertical`, `project_layer`, `quantize_mm`, `quantize_mm_direct`, `convergence_e4_at`,
  `stage4_receipt_row`, `parse_decimal_ratio`, `parse_dms_exact_ratio`, `parse_param_ratio`,
  `is_valid_epsg_string`, `det_math::*`, and `methods::{Ellipsoid, Albers9822, Lcc2Sp9802,
  TransverseMercator9807, geocentric_translate}`.

### vector::overlay (partial BD-137)

- `vector::overlay`: `BigUint`, `BigInt`, `BigRat` (in `vector::overlay::bigint`), `RatPoint`, `GridSpec`,
  `OverlayPolygon`, `OpeningRing`, `CellCoord`, `OverlayFace`, `OverlayCell`, `OverlayResult`, `pack_face_id`,
  `unpack_face_id`, `largest_remainder_round`, `overlay_grid`, `extract_opening_patches`, and
  `stage5_receipt_row`.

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

### Vector parsing, validation & CRS evidence (BD-135)

- Never auto-fix: `validate` and `validate_quantized` take immutable references and refuse `FFOREST-REF-131` (exit 3,
  carrying source, feature, part/ring, edge indices, stage, and ZERO coordinates) on any OGC SF 1.2.1 violation;
  consecutive duplicate vertices are tolerated and never silently removed (`B3D-WP-04-66`).
- Every source-coordinate orientation and area test uses ONLY L-05 `vector::predicates` / `vector::expansion` (zero
  float determinants); `validate_quantized` uses exact `i128` cross products for `|coord| < 2^62` mm.
- Curves, MultiPatch, `GeometryCollection`, EWKB flags, extended GPKG blob types, undeclared Z/M (when
  `drop_zm == false`), undeclared non-ASCII DBF text, and `.shp`/`.shx`/`.dbf` disagreements refuse `FFOREST-REF-158`
  with zero partial layer (`B3D-WP-04-67`). Deleted DBF records (`0x2A`) are counted in `dropped_deleted`; DBF `N`
  numerics keep exact decimal text.
- `.prj` (ESRI WKT1) checks compare ellipsoid `a`, `1/f`, prime meridian, projection method, and every parameter by
  exact `Ratio` equality with zero float tolerance (`B3D-WP-04-63`).

### CRS registry, transforms & quantization (BD-136)

- Every EPSG identifier in `FMT-CRS-1` obeys strict `"EPSG:<n>"` syntax; unknown keys or semantic errors refuse
  `FFOREST-REF-218` naming file, row, and key (`B3D-WP-04-62`, `B3D-WP-04-98`). Missing CRS codes, PROJ strings,
  NAD27/NADCON, and unregistered cross-datum transitions refuse `FFOREST-REF-132`.
- Horizontal (`132`) and vertical (`157`) admission are strictly independent (`FS-03`, `B3D-WP-04-65`): `NAVD88`
  requires `units = "m"` and `epoch = None`; `CGVD2013` requires `units = "m"` and the row's declared epoch; any
  unregistered vertical datum, case misspelling, unit mismatch, epoch error, or source ≠ manifest vertical spec
  refuses `FFOREST-REF-157`.
- All projection math uses ONLY L-02 `fforest_core::lift::det` + IEEE `+`/`-`/`*`/`/`/`sqrt` (zero `mul_add`, zero
  platform libm); projection is strictly vertex-only (no edge densification) and quantizes to integer millimetres
  with IEEE half-to-even rounding (`B3D-WP-04-75`). `EPSG:1188` published accuracy (`4000` mm) is sealed strictly as
  receipt metadata and never used as a geometry tolerance.

### Stage-5 exact rational overlay (BD-137)

- Zero floating-point types or operations (`f32`/`f64`/`atan2`/`mul_add`) exist anywhere in `vector::overlay`.
- Every quantized input polygon and opening ring is re-validated via `validate_quantized` (`FFOREST-REF-131`)
  before overlay (`B3D-WP-04-66`).
- Every stored cell's face areas sum to **exact** `cell_area_cm2` (`9,000,000 cm²` for 30 m cells); every atom
  is within `< 1 cm²` of its exact rational area; largest-remainder ties break strictly to the lower canonical
  `idx`; disjoint faces with identical unit tuples stay distinct; 0 cm² faces are retained and counted; opening
  rings split faces without filling any of the 6 coverage slots (`B3D-WP-04-22/-23/-68`).

## Refusals

- `FFOREST-REF-130` (`GeometryContractViolation`, exit 8): invalid grid specification, tile index or cell
  coordinate/face-index overflow (`>= 1024` or `>= 4096`), invalid layer slot or empty unit/opening key, or
  invariant breach in `vector::overlay` (`B3D-WP-04-23`).
- `FFOREST-REF-131` (`InvalidGeometry`, exit 3): OGC SF 1.2.1 polygon validity failure in `vector::validate` /
  `vector::validate_quantized` or uncontained shapefile hole in `shp::read` (`B3D-WP-04-28`, `B3D-WP-04-66`); never
  auto-fixed, carries zero coordinates.
- `FFOREST-REF-132` (`UnregisteredCrs`, exit 3): missing/undeclared CRS, GeoKey mismatch against declared EPSG, or
  user-defined GeoKey `32767` (`raster::check_declared_crs`), or `.prj`/GPKG CRS evidence mismatch or unparseable
  `.prj` (`vector::check_declared_crs`, `B3D-WP-04-63`).
- `FFOREST-REF-157` (`VerticalReferenceMismatch`, exit 3): present `VerticalCSTypeGeoKey` (4096) or
  `VerticalUnitsGeoKey` (4099) disagreeing with declared vertical reference (`check_declared_vertical`,
  `B3D-WP-04-65`).
- `FFOREST-REF-158` (`UnsupportedSourceEncoding`, exit 3): TIFF/GeoTIFF encoding outside the admitted subset or
  structurally malformed bytes (`B3D-WP-04-67`).
- `FFOREST-REF-218` (`DigestMismatch`, exit 8): malformed `FMT-CRS-1` registry TOML, unknown key, or semantic
  violation naming file, row, and key (`B3D-WP-04-62`).

## No claims

### Exact predicates (BD-444)

No claim below the normal range: a computation that underflows to subnormals is outside the certificate (the origin's
no-claim, inherited). No claim of throughput beyond the origin's filter-rate tests.

### GeoTIFF/COG reader (BD-134)

No claim of live `FF-ORA-GDAL` 3DEP/LANDFIRE/TreeMap parity until pinned oracle captures and the owner's
`OPEN-GEO-TIFF` decision-log entry land. The reader returns native pixels and makes no single-pixel TreeMap claim.

### Vector & Shapefile parsers (BD-135)

No claim of GeoPackage SQLite (`fforest-geo::gpkg` via `fsqlite = 0.5.1`) parity or live ECOMAP/GPKG fixture
verification until `fsqlite` enters `ingest/crates/fforest-geo/Cargo.toml` and mirrored fixtures land. No projection
or manifest-CRS geometry is produced outside `crs` (`BD-136`).

### CRS registry & transforms (BD-136)

No claim of live `FF-ORA-PROJ` oracle parity, §33-admitted EPSG Geodetic Parameter Dataset provenance on
`registries/crs.toml` (M1 unlock), `aarch64-darwin` bit-identity confirmation, or `fforest-ingest::compile::stage4`
integration until those M1 artifacts and cross-ISA captures land.

### Stage-5 overlay (BD-137)

No claim of full `FMT-LB-1` tile sealing (`fforest-ingest::compile`), leaf CLI `--producer fforest-geo`
integration, `--base/--ops` incremental recompile, `e2e/geo_coverage_seal.sh`, or `aarch64-darwin` cross-host
`compile_cross_host_identical` confirmation until those downstream integration stages land.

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

### Vector/Shapefile unit, property, integration, and E2E tests (partial BD-135)

`cargo test --manifest-path ingest/Cargo.toml -p fforest-geo` runs all 9 `shp::tests::*` tests, all 30+ named
`vector::tests::*` tests (including the full `invalid_geometry_*` family, L-05 source scan, and 1,000-case Philox
round-trip & bowtie property tests), and `tests/vector_round_trip.rs`. `bash e2e/geo_vector.sh` drives
`examples/geo_vector_probe.rs` across all 12 NDJSON steps.

### CRS registry, transforms & E2E probe (partial BD-136)

`cargo test --manifest-path ingest/Cargo.toml -p fforest-geo` runs all named `crs::tests::*` tests (registry load &
digests, DMS exact rationals, ESRI→EPSG method table, L-02 transcendental reference & no-`mul_add`/libm source scan,
Snyder/IOGP GN 7-2 9822/9802/9807 worked examples, EPSG:1188 shift < 0.11 mm, `unregistered_crs_*` 132 family,
vertical 157 family, sealed receipts, half-to-even quantization, `RasterTransformMap`, and the 22 × 10,000-point
Philox `prop_round_trip_area_of_use` ≤ 1 µm suite). `bash e2e/geo_crs.sh` drives `examples/geo_crs_probe.rs` across
all 13 NDJSON steps.

### Stage-5 exact rational overlay tests (partial BD-137)

`cargo test --manifest-path ingest/Cargo.toml -p fforest-geo` runs all named `vector::overlay::tests::*` tests
(analytic rectangle, rational triangle, holed polygon, 3-4-5 diagonal SMZ strip, largest-remainder exact sum &
tie-breaking to lower `idx`, disjoint same-tuple preservation, 0 cm² sliver retention/counting, 10/10/15 cm²
overlap KAT, canonical face order, `FaceId` packing & overflow `130`, 5-pixel/4-pixel opening split & stage-5
receipt, `131` bowtie refusal, zero-float source scan `predicates_from_l05_only`, and the 1,000-scene Philox
`coverage_sums_to_cell_area` property test).

### WP-04 verification gate harnesses (partial BD-142, BD-143, BD-145, BD-146)

`cargo test --manifest-path ingest/Cargo.toml -p fforest-geo` additionally executes `vector::tests::exact_shoelace_mm2_matches_integer_oracle`,
`raster::tests::{lcms_patch_records, random_raster_patch_partition}`, and the integration/property suites
`tests/gate_geo_01.rs` (`SeedRoot("GATE-GEO-01/v1")` 200 stands + 50 SMZ strips + 10/10/15 KAT),
`tests/gate_geo_02.rs` (`SeedRoot("GATE-GEO-02/v1")` 10⁴-point round-trip, EPSG:1188 shift/metadata, vertical
`157` vs horizontal `132`, testpit `218`/`526`), `tests/gate_lb_04.rs` (360 planted planes, cone, flat, north
straddle, anisotropic `100‰`, straddling `Indeterminate`, 100 polygon-pair bearings, enclosed `None`, 3 route
tie-breaks, double crossing, 8 FS-02 convergence certificates + hidden-flip failure), and `tests/bet_lb_1.rs`
(all 18 `BET-LB-1` 30-year replay tests). `e2e/gate_geo_01.sh`, `e2e/gate_geo_02.sh`, `e2e/gate_lb_04.sh`, and
`e2e/kill_geo_1_bet_lb_1.sh` report `Pending` (exit 5) whenever external `BD-139` FS-1 artifacts, 30-year corpus
mirrors, or `FF-ORA-PROJ` lab captures are absent.

## Split or retirement

No split planned through M4 (§31.4).
