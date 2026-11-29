<!-- R4 extract 'P3A' from plan.md (sha256 fb9675ed644ce7cb); 1748 lines. The §42 bead table is not included: read planning/beads/beads.tsv. -->

# PART III — THE FOREST END TO END

## 13. Landbase compilation (ingest closure)

### 13.1 What it owns and decisions served

- **Owns (DESIGN).** The compile step that turns admitted geospatial and tabular sources into a sealed,
  coordinate-free `Landbase`. The artifact type lives in `fforest-landbase` (main; modules `manifest`,
  `coverage`, `terrain`, `network`, `amend`). The compiler lives in the ingest closure (`fforest-geo` for
  formats and CRS, `fforest-ingest::compile` for assembly). Kernels read only the compiled artifact. §9 defines
  spatial support and change-of-support rules. §33 owns sources, mirrors, licence tiers and confidentiality.
  This section owns the artifact, the compiler and their gates.
- **Decisions served.** Every decision that depends on where land is and what touches it:
  - harvest-unit eligibility, adjacency, green-up and maximum opening area (§16);
  - operability: ground versus cable by slope; wet-season access (§16, §17, §24);
  - haul distance and route class from unit to market node (§17, §19);
  - SMZ and riparian exclusion area (§23);
  - stand area behind every extensive quantity, and the slope, aspect and ecological unit that growth members
    read (§14); footprint placement and edge exposure for disturbance (§21).
- **Base rates.**
  - FS-1 is 100,000 ac = 404.7 km² = 449,651 cells at 30 m or 4,046,856 at 10 m (DERIVATION,
    `deliverables/scripts/b1_landbase_fermi.py`, reproduced verbatim, X2 A-02).
  - Binary centre-in rasterization error, p95: 40-ac stands 1.75% at 30 m and 0.32% at 10 m; SMZ strips 11.42%
    and 1.38% (same script). Exact polygon∩cell coverage has zero geometric area error at any cell size
    (B1 §6.6; X2 E-01).
  - Coverage table, 5 layers at 1.15 rows per cell per layer (5.75 rows per cell), 16–24 B per row (DERIVATION,
    X2 E-01): wedge (25,000 ac) 10–16 MB at 30 m; FS-1 41–62 MB at 30 m against 372–558 MB at 10 m; FS-3 at
    10.4M ac 4.3–6.5 GB against 38.7–58.1 GB.
  - Atom table (40 B fixed rows): about 22 MB at FS-1 at 1.2 atoms per cell [U] (DERIVATION,
    `planning/repro/p3a_r3_integration.py` §7).
  - **FACT.** The domain's native public rasters are 30 m: TreeMap 2023 (E255, E285), LANDFIRE LF 2025 (E258,
    E287), LCMS and Annual NLCD (E258, E272). 3DEP reported its national baseline complete on 2026-09-30, free
    and without use restrictions (E288).
  - **FACT.** The suite has no geospatial capability (AS-06; E120, E122). Mining's `fmine-crs` lacks Albers,
    LCC and rasters (X2 A-10).

### 13.2 Verdicts on method

Verdicts H-B1-D…F and H-B2-B: Appendix A.2.

### 13.3 Decisions

- **ADR-LB-01: 30 m analysis grid with exact polygon coverage and sparse 10 m terrain.** The grid aligns to TreeMap
  and LANDFIRE. Stands, SMZs, parcels, soil components and road corridors carry exact integer coverage (cm²) per cell.
  A 10 m DEM-derived terrain sub-grid exists only where slope governs a rule: cable-ground candidates and SMZ width
  rules. *Why:* exact coverage removes rasterization error at any cell size, so 10 m everywhere buys nothing and costs
  9× the rows (38.7–58.1 GB at FS-3). Every source raster is 30 m anyway. Only slope rules need 10 m slope, and only
  near their thresholds. *Rejected:* a 10 m default grid (9× the rows); binary centre-in rasterization (p95 error
  1.75–11.42% at 30 m).
- **ADR-LB-02: Compile, don't compute (IW-13 adopted).** Geometry is compiled once per source vintage, in the ingest
  closure, into a content-addressed artifact. Kernels are coordinate-free. The ingest closure stays a separate
  workspace until GATE-INT-FSQL-01 (§30.11) passes. *Why:* no FS decision needs runtime coordinates, so kernels that
  never see them cannot drift with projection code. A separate closure keeps CRS code, file parsers and their
  dependencies out of the main graph until a gate has proven them. *Rejected:* runtime CRS and coordinates in kernels,
  which tie every result to projection code (H-B1-E; suite extraction is OPEN-LB-1); collapsing ingest into main
  before that gate, which admits parsers unproven.
- **ADR-LB-03: Two producers, one artifact.** `Producer::FforestGeo{version}` or
  `Producer::ExternalOracle{tool, version}`. The M0 loop runs on an oracle-lane Landbase by month 3 (§40.2), and
  `fforest-geo` matures in parallel, off the M0 gate. *Why:* geometry was the M0 critical-path risk
  (X4 §3.5). An oracle-lane artifact has the same type, so kernels never change when the producer does.
  *Rejected:* gating the M0 loop on `fforest-geo`, which keeps geometry on the critical path.
- **ADR-LB-04: The contract carries what downstream rules read.** Terrain per cell and per unit (elevation, slope,
  aspect, terrain class); per-stand site inputs (`StandSite`, §13.4); grid topology (tile, row, col); true-north edge
  bearings on adjacency; typed opening history, including openings just off the property; network attachment points
  for market nodes; compiled route claims. *Why:* each field has a downstream reader: connected-opening green-up
  checks need opening dates and kinds, FS-2 yarding needs slope classes, windthrow edge exposure needs bearings, and
  fire spread needs slope (X3 §4). M-FVS-SN's `DGCONS` reads the stand's slope, aspect vector terms and eco unit
  (ADR-GROW-11). Left out, each would need coordinates in a kernel to derive. *Rejected:* terrain or bearings computed
  in kernels, which needs coordinates (ADR-LB-02); a scalar mean aspect, which puts a stand split across north at due
  south.
- **ADR-LB-05: Amendments are compiled, never edited.** An ordered `AmendOp` list against a base `LandbaseId` compiles
  to a new `LandbaseId`. Claims on the old artifact are superseded, never rewritten (E018). *Why:* every world seed,
  receipt and PlanCertificate names a Landbase digest (INV-P5). A new digest per amendment therefore stales exactly
  its descendants and leaves every older result replayable. *Rejected:* in-place edits, which break replay of
  everything that names the old digest.
- **ADR-LB-06: Own minimal GeoTIFF/COG reader by default.** The `tiff` crate may be admitted inside the ingest closure
  only, and only by an owner decision (OPEN-GEO-TIFF). *Why:* the suite dependency convention holds (MOR_CASE project
  identity). The reader needs only strips, tiles, DEFLATE/LZW/PackBits, predictors 2/3, GeoKeys and overviews
  (B1 §6.6), a small surface to own and test. *Rejected:* external pure-Rust geo crates as dependencies (H-B1-D),
  whose graphs are far larger than this subset.

### 13.4 Types and interfaces (DESIGN)

```rust
// Shared core types (Digest32, Qty, ExactQty, Money, ForestTime, ClaimRef, Interval, Ratio, EvidenceClass,
// SeasonMask, ProductClass, Known<T> = Is(T) | Unknown(UnknownWhy)) are P2's (§8.4). CellId, TileId and UnitId are
// defined here; their S0 home is fforest-core::ids. In §13–§16 an *Id is a content or registry key and a *Ref a
// handle to a record its named section defines.
// fforest-landbase (main, std-only). No coordinates in public types except LandbaseManifest.
pub struct LandbaseId(pub Digest32);                    // BLAKE3 of the sealed artifact
pub struct LandbaseManifest {                           // the only place a CRS appears
    pub crs: CrsCode,                                   // registered code, e.g. EPSG:5070, EPSG:3005
    pub cell_m: u16,                                    // 30 (ADR-LB-01)
    pub tile_cells: u32,                                // TARGET 1,024 x 1,024 cells (about 30.7 km at 30 m)
    pub terrain_subgrid_m: Option<u16>,                 // 10 where a sparse terrain tile exists
    pub convergence: Vec<(TileId, i32)>,                // grid north -> true north per tile, 10⁻⁴ deg
    pub inputs: Vec<SourceInput>,                       // source, sha256, licence tier, vintage (§33)
    pub producer: Producer,                             // FforestGeo{version} | ExternalOracle{tool, version}
    pub tolerances: [u32; 3],                           // segmentation mm, snapping mm, distortion ppm
    pub horizon_start: ForestTime,                      // opening history is recorded before this
}
pub struct CellId { pub tile: TileId, pub row: u16, pub col: u16 }   // tiles index the CRS's fixed grid
                                     // (ADR-LB-01): one cell on every Landbase of that (crs, cell_m)
pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
                   ExternalOpening(ExternalOpeningId) }  // off-property opening in the edition's band
pub struct CoverageAtom { pub cell: CellId, pub idx: u16,       // canonical: sorted by (cell, slots)
    pub slots: [u32; 6], pub area_cm2: u32 }  // one per UnitRef layer, 0 = none; all 0 = no-data; Exact
pub struct Coverage { pub cell: CellId, pub unit: UnitRef, pub area_cm2: u32 }   // Σ atoms holding `unit`
pub struct CellTerrain { pub cell: CellId, pub elev_dm: i32, pub slope_permille: u16,
                         pub aspect_ddeg: Option<u16> }             // None where slope_permille == 0
pub struct UnitTerrain { pub unit: UnitRef, pub slope_p50_permille: u16, pub slope_p90_permille: u16,
                         pub class: TerrainClass, pub source: TerrainSource }      // Dem30 | Dem10Sparse
pub struct StandSite { pub stand: StandId,                         // growth-member inputs (§14)
    pub slope_permille: u16,                    // area-weighted tan(slope) x 1000 (FVS SLOPE)
    pub slope_cos_aspect_permille: i16,         // area-weighted SLOPE·cos(aspect) x 1000 (sn/dgf.f:1126)
    pub slope_sin_aspect_permille: i16,         // area-weighted SLOPE·sin(aspect) x 1000 (sn/dgf.f:1127)
    pub aspect_ddeg: Option<u16>,               // atan2 of the two sums; None when their resultant is 0
    pub eco_unit: Known<EcoUnitCode>, pub elev_dm: i32 }
pub enum TerrainClass { Ground, GroundSteep, CableCandidate, Unknown }     // thresholds from a rule edition
pub struct Adjacency { pub a: UnitRef, pub b: UnitRef, pub shared_edge_mm: u64, pub corner_contact: bool,
                       pub gap_mm: u64, pub bearing_ddeg: u16 }  // true-north bearing of a's outward normal
pub enum OpeningKind {                                              // cause is evidence, not inference
    VerifiedClearcut, VerifiedPartialCut, VerifiedSalvage,          // owner records or harvest notifications
    NaturalDisturbance { agent: AgentCode },                        // event evidence (§21)
    LcmsFastLossInferred, LandfireDisturbanceInferred }             // remote-sensed loss; cause not established
pub struct OpeningRecord { pub unit: UnitRef, pub opened_at: ForestTime, pub kind: OpeningKind,
                           pub evidence: EvidenceRef }  // pre-horizon openings (stage 8)
pub struct ExternalOpening { pub id: ExternalOpeningId, pub area: Qty, pub opened_at: ForestTime,
                             pub kind: OpeningKind }   // no parcel, owner or address field (INV-DATA-2, §33)
pub struct NetworkEdge { pub id: EdgeId, pub from: NodeId, pub to: NodeId, pub length_mm: u64,
                         pub class: RoadClass, pub grade_permille: i16, pub season: SeasonMask }
pub enum RoadClass { Paved, AllWeather, DryWeather, Native, Closed }  // surface standard: §17 speeds and upgrades
pub struct MarketAttach { pub node: MarketNodeId, pub at: NodeId }   // §19's MarketNode; `at` lies in its haul_cell
pub struct RouteClaim { pub from: UnitId, pub to: MarketNodeId, pub distance: Qty,
                        pub class_mix: Vec<(RoadClass, Qty)>, pub season: SeasonMask,
                        pub provenance: ProvenanceRef }  // compiled here; consumed by §17 (same fields)
pub struct HarvestUnit { pub id: UnitId /* u32 */, pub stands: Vec<StandId>, pub area: ClaimRef /* area_gis */ }
pub struct LandbaseAmendment { pub base: LandbaseId, pub ops: Vec<AmendOp>, pub result: LandbaseId }
pub enum AmendOp { SplitStand { stand: StandId, by: SourceRef }, MergeStands(Vec<StandId>),
    AddOpening(OpeningRecord), ReclassifyOpening { unit: UnitRef, kind: OpeningKind, evidence: EvidenceRef },
    AddTerrainTile(TileId), ReplaceSource(SourceInput) }   // applied in order (ADR-LB-05)
pub struct SourceInput { pub source: SourceRef, pub sha256: Digest32, pub tier: LicenceTier, pub vintage: Vintage }
pub trait LandbaseView { /* stand_area, coverage, atoms, adjacency, openings, site, terrain, routes: Known<_> */ }
```

- **Coverage atoms (the home P2 §9.4 cites).** In a cell, an atom is a maximal region with one set of covering
  units, at most one per `UnitRef` layer; atoms partition the cell, and an atom with no units is no-data. Area:
  each atom's exact area (shoelace, exact rationals on projected vertices) floored to whole cm², then the
  cell's remaining cm² go one each to the largest fractional parts, ties to the lower `idx`. Atoms sum to the
  cell area exactly (9,000,000 cm² at 30 m); a unit's `Coverage` is the sum of its atoms, and any union of
  units, across overlapping layers too, sums each common atom once.
- **Persisted (FMT-LB-1).** Every table above and `LandbaseAmendment`, under one `LandbaseId` in the CAS (§12):
  little-endian fixed-width rows sorted by key (lists as an offsets column plus a value table), one table per
  file, a BLAKE3 root over the table digests. Sums over cells are u64 (a tile is 9.44 × 10¹² cm²).
  `fforest_landbase::load(id) -> Result<Landbase, Refusal>` checks the root and INV-LB-1 on every tile before any
  read. `area_gis` is Derived (equal-area CRS, distortion bound stated); `area_legal` is a deed Assertion or
  Elicited claim (INV-LB-2).
- **Compile pipeline (DESIGN).** Each stage writes a receipt.
  1. Admit sources through §33 (licence tier, confidentiality, quarantine); freeze vintages.
  2. Parse in `fforest-geo`: shapefile (shp/shx/dbf/prj), WKB/WKT, GeoPackage via fsqlite inside the ingest
     closure, GeoTIFF/COG.
  3. Validate geometry: refuse invalid polygons; never auto-fix.
  4. Project to the manifest CRS through a registered transform. The transform is itself a Claim (E030 pattern).
  5. Overlay every layer per cell into `CoverageAtom`s with largest-remainder integer cm² areas (above).
  6. Derive terrain from 3DEP DEMs: 30 m everywhere, 10 m sparse tiles where an SMZ or slope rule reads it.
     Slope and aspect use Horn's 3×3 differences (slope as tan × 1000; aspect clockwise from grid north,
     rotated by the tile's convergence).
     MVC-0 (M0–M1) is DEM-only; lidar point clouds and the canopy height model enter with MVC-1.
     Flat cells carry no aspect.
  7. Build topology: adjacency with corner contact and a declared gap band; true-north bearings; network
     snapping with tolerance; stream crossings.
  8. Attach typed opening history, each record with evidence:
     - Owner cut records and harvest notifications give `Verified*` kinds.
     - LCMS fast loss and LANDFIRE annual disturbance give `LcmsFastLossInferred` and
       `LandfireDisturbanceInferred`. LCMS reports fast and slow loss classes, not harvest cause (P5B App. E.2,
       E258), so an inferred loss stays inferred (INV-LB-10).
     - Remote-sensed openings off the property that fall within a rule edition's adjacency band compile to
       `ExternalOpening` units, with area, date and kind only (no parcel or owner identity; INV-DATA-2).

     Attach per-stand site inputs (below). The eco unit is ECOMAP07's `MAP_UNIT_SYMBOL`
     (`S_USA.EcomapSubsections`; T1, MVC-0; P5B App. E.2, §33.8) through a checked crosswalk to FVS-SN's code
     (`sn/dgf.f:1039-1112`; OPEN-LB-6), `unknown` where no subsection is admitted or the crosswalk has no row.
  9. Attach market nodes (from §19's mill universe) and compile route claims over the network plus declared
     off-property route classes: Dijkstra on `length_mm` per `SeasonMask`, ties to the lower edge-id sequence.
  10. Seal: digest, manifest and receipts; INV-LB-1 checked; artifact immutable.
- **Site inputs (DESIGN).**
  - With cell weights w (exact coverage), slopes s (tan) and aspects θ, `StandSite` stores
    S = Σ w·s / Σ w, Cx = Σ w·s·cos θ / Σ w and Sy = Σ w·s·sin θ / Σ w. Flat cells contribute (0, 0) to Cx and Sy.
  - `aspect_ddeg` = atan2(Sy, Cx), and is `None` when the resultant is 0 (flat ground, or opposed slopes that
    cancel).
  - M-FVS-SN reads S, Cx and Sy directly, which are exactly its linear terms `TANS·SLOPE`,
    `FCOS·SLOPE·COS(ASPECT)` and `FSIN·SLOPE·SIN(ASPECT)` (`sn/dgf.f:1125-1127`). No member reads a scalar mean
    aspect (ADR-LB-04).
- **Build scope (DESIGN, B1 §6.6).**

- **CRS.** In scope: EPSG 4269, 4326, 5070, 3005; UTM NAD83/WGS84; generic Albers; LCC 2SP; Transverse Mercator;
  NAD83↔WGS84 as a recorded Helmert or declared-tolerance identity. Refused: NAD27/NADCON, vertical-datum conversion,
  PROJ strings, unregistered CRS.
- **Planar geometry.** In scope: Polygons with holes; validity check; area; clip; exact polygon∩grid; buffers with
  declared segmentation error; robust predicates (fs-ivl lift). Refused: Auto-repair, geodesic buffering, 3D topology.
- **Raster.** In scope: GeoTIFF/COG read; nearest and area-weighted resampling only. Refused: Writing GeoTIFF at M0;
  interpolating categorical rasters.
- **Vector.** In scope: Shapefile, WKB/WKT, GeoPackage via fsqlite (ingest only). Refused: Native Esri FGDB (oracle
  lane, recorded).
- **Point clouds.** In scope: MVC-1 onward: LAS 1.4 reader lifted from `fmine-io/src/las.rs` for small tiles. Refused:
  Lidar/CHM in MVC-0; raw LAZ in-graph (OPEN-LB-2).
- **Network.** In scope: Snap lines to nodes with tolerance; edge length; DEM grade; stream crossings. Refused: Road
  design in kernels.

### 13.5 Invariants and guards

- **INV-LB-1 Conservation.** In every cell the `CoverageAtom` areas (§13.4) sum to the cell area, and each
  layer's `Coverage` to it minus the atoms holding none of that layer's units, in integers, checked at load.
- **INV-LB-2 Two areas.** `area_gis` and `area_legal` are separate claims, never merged or reconciled silently.
- **INV-LB-3 Units.** Harvest units are one stand by default, or unions from an owner layer or `MergeStands`,
  never a kernel's. Adjacency counts corner
  contact and the rule edition's distance band. A unit with perimeter²/area above the edition's bound (default
  50, DESIGN; a square is 16) carries the `fragmented-unit` flag, which §27 uses as an exploitation detector.
- **INV-LB-4 Fuzz floor.** A `FuzzedPoint` never joins a cell finer than its radius (P2 INV-SUP-3; 120). A plot
  matched to lidar, NAIP, a pixel or a parcel is P5B's statutory 252 (INV-DATA-2), never also 120.
- **INV-LB-5 Parsing boundary.** No kernel parses a geometry file. Only `fforest-ingest` does.
- **INV-LB-6 No coordinates outside the manifest.** Public types carry `CellId` and `UnitRef`. Bearings, slopes
  and distances are compiled scalars. `xtask` lints the public API of main-closure crates for coordinate pairs.
- **INV-LB-7 Unknown is not zero.** A unit with no terrain, opening-history or topology evidence carries
  `unknown`. Rules that read it block the unit (§16). They never default to flat ground, never cut or not
  adjacent.
- **INV-LB-8 Transferred stays Transferred.** An oracle-lane Landbase and its areas are `Transferred`. They
  support every kernel and Sim, Replay and Shadow rehearsal, never area certification; certifying one, or
  submitting it to a real-data gate, is P5B's 259.
- **INV-LB-9 Seeded vintages.** The `LandbaseId` is part of every world seed, belief cut and PlanCertificate, so
  a source vintage change (for example LF 2025 against LF 2024, E287) is a recorded supersession, never a silent
  drift (IW-13).
- **INV-LB-10 Inferred openings stay inferred.** `LcmsFastLossInferred` and
  `LandfireDisturbanceInferred` change kind only by amendment with owner or harvest-record evidence. A rule
  edition declares which kinds count toward green-up and maximum opening. Where it counts only harvests, an
  inferred opening is `Indeterminate` for that rule and blocks the unit (INV-LB-7). It neither passes silently
  nor counts as a verified cut. `ExternalOpening` units carry no parcel or owner identity.

### 13.6 Refusals (FFOREST-REF-130…138)

Each entry: code, name (exit) and trigger → the fix offered in `next_actions`.

- **FFOREST-REF-130** LandbaseNotConserved (exit 8). INV-LB-1 fails on load → recompile the named tile; report the
  producer.
- **FFOREST-REF-131** InvalidGeometry (exit 3). Self-intersection, unclosed ring, bad hole → fix at source and
  re-admit (requires_input: §33 source admission); never auto-fixed.
- **FFOREST-REF-132** UnregisteredCrs (exit 3). NAD27/NADCON, PROJ string, vertical datum, unknown code → supply a
  registered EPSG code or use the oracle lane.
- **FFOREST-REF-134** AreaClassMerge (exit 3). `area_gis` and `area_legal` merged or substituted → keep both;
  reconcile by an explicit Assertion.
- **FFOREST-REF-135** AmendmentBaseStale (exit 6). Amendment against a superseded `LandbaseId` →
  `fforest landbase amend <current-id> --ops <ops.toml>`.
- **FFOREST-REF-136** TopologyUnknown (exit 3). A rule reads adjacency, opening or terrain evidence that is `unknown`,
  or an inferred opening under an edition that counts only harvests (INV-LB-10) →
  `fforest landbase amend <id> --ops <ops.toml>` (requires_input: owner cut records), or accept the block.
- **FFOREST-REF-138** TerrainSubgridMissing (exit 3). A slope-governed rule needs 10 m terrain that was not compiled →
  `fforest landbase amend <id> --ops <terrain.toml>` adds a sparse terrain tile.

### 13.7 Verbs and agent ergonomics

- **`fforest landbase compile`** (M0, oracle, M1, fforest-geo).
  `--sources <manifest.toml> --producer fforest-geo|oracle --terrain-subgrid smz,cable` plus §29 async job flags → new
  `LandbaseId` and stage receipts; runs the ingest closure as a subprocess.
- **`fforest landbase verify`** (M0). `<id>` → digest, manifest and INV-LB-1 per tile.
- **`fforest landbase inspect`** (M0). `<id> --unit <id> --layer coverage|terrain|adjacency|openings|routes` → rows
  with evidence class and `unknown` counts.
- **`fforest landbase amend`** (M1). `<id> --ops <ops.toml>` → new `LandbaseId`; supersession record.
- **`fforest landbase diff`** (M1). `<a> <b>` → changed units, areas, rows and claims superseded.

- **What the agent sees.** Envelope fields `landbase_id`, `producer`, `evidence_class`, `vintages`,
  `unknown{terrain, openings, topology}`, `supersedes` and `next_actions`. For example, after
  FFOREST-REF-136: "unit U-114 blocked: opening history unknown → `fforest landbase amend <id> --ops
  openings.toml` with owner cut records, or accept the block".
- **May.** Compile, verify, inspect, diff and propose amendments in Sim, Replay and Shadow. In Real, an amendment
  that changes unit boundaries or legal area enters quarantine as an agent proposal and needs the authority §28
  assigns to that action class.
- **May not.** Edit an artifact in place; read coordinates other than through the manifest; join FIA plots below
  the fuzz radius (120, 252); certify area on a Transferred Landbase (259); locate FIA plots (E278); promote an
  inferred opening to a verified cut without owner or harvest-record evidence (INV-LB-10).

### 13.8 Gates and kills

- **GATE-GEO-01** (coverage conservation; Known answer; M1, grace to month 9). 200 random stands and 50 SMZ strips
  with analytic areas: Σ exact coverage equals the analytic area within 1 cm² per atom; INV-LB-1 holds on every tile
  of one FS-1 basket. Deterministic; 100% required.
- **GATE-GEO-02** (CRS; Parity; M1, grace to month 9). EPSG 5070, 3005, UTM 15N/16N/10N forward and inverse on 10⁴
  points against an external oracle [U: PROJ, lab lane only]: ≤ 1 mm; round trip ≤ 1 µm.
- **GATE-GEO-03** (oracle parity; Parity; M1, grace to month 9). Per-stand area from `fforest-geo` against the
  oracle-lane Landbase of the same basket: max relative difference ≤ 10⁻⁶.
- **GATE-LB-04** (terrain and topology; Known answer; M1, grace to month 9). Planted analytic surfaces (5 slopes × 8
  aspects, one cone, one flat plane, and a stand straddling north at 355°/5°): slope within 1‰; cell aspect within 1°
  on non-flat cells and `None` on flat ones; stand `slope_cos_aspect` and `slope_sin_aspect` within 1‰; stand aspect
  within 1° of the vector mean (0° on the north-straddling stand, never 180°) and `None` on the flat stand. 100
  synthetic polygon pairs: bearings within 0.1°. 20 hand-authored opening fixtures (corner contact, gap band,
  pre-horizon and external openings, inferred and verified kinds): connected components and kinds equal hand counts,
  20/20.

- **KILL-GEO-1.** Fires if GATE-GEO-01 or GATE-GEO-02 has not passed by month 9. *Fallback:* freeze `fforest-geo`;
  Landbases come only from the oracle lane, `Transferred`, with no area certification. Kernels are unchanged.
- **BET-LB-1 Compile-once suffices for FS-1 and FS-2 (decided M2).** *Falsifier:* more than one amendment per
  simulated year per 10,000 ac, or amendment latency above 60 s per tile [TARGET]. *Fallback:* incremental
  per-tile recompilation behind the same `LandbaseId` supersession rule.

### 13.9 OPEN

- **OPEN-GEO-TIFF** (Owner; M0, week 4). Admit the `tiff` crate inside the ingest closure only? Only `tiff-0.11.3` is
  in the local cargo cache; no other geo crate is (X-B1-16). Owned here; P5A §31 cites it. *Default:* Own minimal
  GeoTIFF/COG reader (ADR-LB-06).
- **OPEN-LB-1** (Owner; M2). Seed a suite geospatial crate from `fforest-geo` and `fmine-crs`? (B1 U-GEO-1).
  *Default:* `fforest-geo` stays local, extraction-ready, with no forestry types.
- **OPEN-LB-2** (Owner; M3, lidar enters at MVC-1). In-graph LAZ decoding (LASzip)? *Default:* Oracle lane, recorded.
- **OPEN-LB-3** (Landbase maintainer with §23; M3, FS-2). Terrain-class thresholds (ground, steep ground, cable) per
  region and rule edition. *Default:* Units above the declared slope bound are `Unknown` and blocked from scheduling.
- **OPEN-LB-4** (Landbase maintainer; M1). Opening history before the 1984–2025 disturbance window. *Default:*
  `opened_at` unknown; rules that read it block the unit unless owner records are supplied.
- **OPEN-LB-5** (Woodflow maintainer, §17; M1). Off-property route classes and travel times. *Default:* `RouteClaim`
  carries distance and class mix as Transferred; no travel-time claim.
- **OPEN-LB-6** (Landbase maintainer with the growth maintainer; M0, month 2, before GATE-GROW-ORACLE-01). ECOMAP07
  `MAP_UNIT_SYMBOL` → FVS-SN eco-unit code crosswalk (FVS parses fixed character positions, `sn/dgf.f:1039-1112`; the
  exact string format it expects is [U]); and the eco unit of each FIA plot, read from FIADB's plot-level subsection
  code `PLOT.ECOSUBCD` (e.g. `231Ea`) [U: verify in the FIADB User Guide], never from a sub-radius join of the fuzzed
  point. *Default:* Sim wedge worlds carry one declared eco unit labelled `Assumed`. Real stands and FIA plots without
  a checked crosswalk row are `unknown`: M-FVS-SN refuses them (FFOREST-REF-700), and M-FIA, which does not read the
  eco unit, still runs. HOLDOUT-01 and SKILL-01 report the count dropped.
- **OPEN-LB-7** (Landbase maintainer with §23; M1). Off-property opening band, and which `OpeningKind`s each rule
  edition counts. *Default:* Sim uses declared synthetic editions (Assumed). An edition that does not declare its
  kinds counts every kind; inferred kinds under a harvest-only edition block the unit (INV-LB-10).

### 13.10 What it does not claim

- It is not a GIS: no runtime reprojection, geodesic buffering, 3D topology or road design.
- Area is certified only from `fforest-geo` after GATE-GEO-01…03. Legal area is never derived from GIS.
- TreeMap and LANDFIRE attributes are not claimed correct at a cell; TreeMap is valid only in aggregate (E255).
- No FIA plot location is recovered or approximated (E278).
- No harvest cause is inferred from LCMS or LANDFIRE loss, and no neighbouring owner is identified.

## 14. Forest state, growth and inventory belief

Confidence: the design (H-B2-F) is held at **low** confidence until GATE-GROW-SKILL-01 (M1) and
GATE-GROW-CONTRAST-01 (M2) run.

### 14.1 What it owns and decisions served

- **Owns (DESIGN).** Forest state at stand support; growth, mortality and regeneration families; inventory
  belief and assimilation; the biological-capital roll-forward; projections to products, carbon pools, fuels and
  cells. Crate `fforest-growth` (main). Its modules:

- **`state`** (M0). `WorldTreeSlab` (CSR SoA, ADR-GROW-12), `StandView`, `StepWitness`, `StemProfileRef`; projections
  (class and product tables, cell attributes through Landbase `Coverage`).
- **`families`** (M0). `GrowthModel`; axis registry; members: M-FVS-SN lift first (ADR-GROW-11), then M-FIA,
  M-FVS-PN/WC, M-ORG for OC/OP, 3-PG-lite modifier; response-card application.
- **`regen`** (M0). Planting cohorts, survival cards, ingrowth for natural stands.
- **`inventory`** (M0, one member per axis; crate `fforest-belief` at M2). `EvidenceCut`, `BeliefSpec`,
  `RealizationSet`, observation operators, reweight and regenerate, `RegimeContrast`, roll-forward ledger.
- **`fit`** (M1). Estimation on compiled corpora (FIA pairs with hashed `POP_EVAL` snapshots and county-safe
  covariates, trial tables, owner plots) with no I/O; emits cards with calibration records; parameter recovery.
- **`cards`** (M0; crate `fforest-cards` at M2). Card-corpus reader (taper, defect, allometry, site index, survival,
  response, log rules) and the card types it returns.

- **Outside the crate.** FIADB extraction (EVALID-aware reads of frozen state SQLites, E254) is I/O. It lives in
  `fforest-ingest::{dialects, compile}` and emits the content-addressed `FiaPairCorpus` that `fit` reads
  (INV-GROW-8). FVS has Oracle posture: it runs only as a subprocess, from a
  pinned build recipe and fixture generator outside every Cargo graph, with fixtures in `fforest-verify::testpit`
  (INV-GROW-12). Disturbance damage is written by `fforest-hazard` (§21), not by a growth crate.
- **FIA estimation contract** (built in `fforest-ingest::compile`; FIADB columns [U], checked by
  GATE-GROW-FIAEST-01).
  - *Pairs:* one EXPGROW EVALID per state, the latest published by the as-of date; a (`PLT_CN`, `PREV_PLT_CN`)
    pair enters a corpus once, however many windows hold it; a HOLDOUT-01 panel pair never enters a training
    corpus.
  - *Per acre of condition:* Σ `TPA_UNADJ`·x over the condition's trees (6.018 subplot, 74.965 microplot) ÷
    `SUBPPROP_UNADJ` or `MICRPROP_UNADJ`; other conditions' trees are dropped and mixed plots counted.
  - *Interval:* `REMPER` per pair. 5-year DDS = (DIB² − PREV_DIB²)·5/REMPER, DIB from DIA by the member's bark
    ratio; mortality is cloglog with offset ln(REMPER), P(die) = 1 − exp(−exp(Xβ)·REMPER), ADR-GROW-07's law
    with 1 − p_1 = exp(−exp(Xβ)).
  - *Fits:* OLS on ln(DDS), ML mortality, county-cluster SEs, variables by county-blocked 5-fold CV; SKILL-01's
    inflation k by bisection to 80% coverage of training pairs.
  - *Population* (NULL-01 totals, TreeMap priors): post-stratified (Bechtold and Patterson 2005) on one EVALID of
    the matching `EVAL_TYP`, Ŷ = Σ_h EXPNS_h Σ_{i∈h} Σ `TPA_UNADJ`·`ADJ_FACTOR_SUBP|MICR`·x. Variance
    V(Ŷ) = (A²/n)[Σ_h W_h n_h v_h + Σ_h (1 − W_h)(n_h/n) v_h], A the area, W_h stratum weights, v_h the variance
    of stratum h's mean per-acre value [U: Bechtold and Patterson 2005, ch. 4 form].
- **Decisions served.** Thinning timing and residual basal area; final-harvest timing; planting density and
  stock; treatment choice (§15); merchandising through stem profiles (§17); whether to buy a cruise, re-cruise or
  lidar (value of information); salvage through damage state (§21); carbon pools (§22); book inventory and
  depletion (§25).
- **Base rates and FACTs.**
  - **FACT (X-B2-1).** A synthetic FVS-SN-form kernel ran at 8.8–9.4 ns per tree-cycle and 1.94–2.02 µs per
    bucked stem (`deliverables/scripts/b2_kernel_timing.c`, three runs on 36 cores, checksum `6.667492e+08`
    each time). This holds for that kernel only. It omits the per-cycle DBH sort for basal area in larger
    trees, stand BA and SDI, and per-step product volumes (X7 A-02). It also calls C `<math.h>` `log`, `exp`
    and `pow` (`b2_kernel_timing.c:13, 38-42`), not the lifted `det` module. GATE-GROW-COST-01a
    measures with all of them.
  - **DERIVATION (X-B2-3; memory, measured by GATE-GROW-COST-01a).** FS-1 at 40-ac stands is 2,500 stands [U] ×
    200 records [DESIGN] at 27 B per packed `WorldTreeSlab` record (ADR-GROW-12; 32 B is the TARGET until
    measured). One 64-draw FS-1 world holds 0.80 GiB at R_s = 1 (0.95 at 32 B) and 6.4 GiB at R_s = 8; FS-3 at
    2M ac holds 16.1 and 129 GiB (19.1 and 153 at 32 B). The pixel unit would hold 172 GiB, 180× the 32 B
    records. Per-stand `Vec` columns need 160,000 lists × 9 = 1.44M allocations per FS-1 world (28.8M at FS-3).
  - **FACT (X-B2-6, X7 E-06; FVS `5315d09e`).** FVS-SN carries one binary plantation dummy (`sn/dgf.f:178-179,
    328, 982`), takes volumes from NVEL (`bin/FVSsn_sourceList.txt:395-404`), and has an Inland-Northwest-only,
    rate-independent fertilizer model: N/P/K rates are documented but unused (`base/ffert.f:110-111, 117,
    154-167`). Its `DGCONS` terms, cycle scaling and small-tree growth are stated in ADR-GROW-07 and ADR-GROW-11.
  - **FACT (X-B2-2; FVS fixture output, a model result).** In snt01 run 1, thinning gives +29.5% total cubic
    and −13.0% total board feet against the control. Run 1 cuts every tree of 20 in DBH and up (`THINDBH`,
    `snt01.key:34-41`), a high-grade rather than a typical thin (X7 A-09).
  - **DERIVATION (X-B2-5 §1).** That cubic gain is avoided mortality minus lost accretion. Its sign flips if
    FVS-SN overstates mortality by more than 2.21× (k* = 0.452).
  - **DERIVATION (X-B2-5 §5).** At ownership scale, a 5% common-mode bias is 99.9% of the variance; independent
    stand cruise error (SE 0.077 per stand, 2,500 stands) is a 0.077/√2,500 = 0.15% relative SD, 0.095% of it.
  - **FACT (X-B2-7).** FIADB COND has 153 columns, including `STDORGCD`, `TRTCD1-3`, `SICOND_FVS` and
    `SDIMAX_RMRS`. It has none for genetics, fertilizer rate, herbicide or planting density. TREE has 198
    columns, including `PREV_TRE_CN` and `PREVDIA`. So FIA can identify untreated axes only.
  - **FACT (C051/C052, C03).** Georgia's FIA evaluations appeared 6.8–14.4 months after their inventory year
    ended (median 12.8, n = 12); other states' lags, and what resolves by month 24, are P2 §10.4's.
  - **DERIVATION (E207 REPORT inputs; X-B2-3).** Harvest scale tickets are the fastest real truth signal: about
    89 FS-1 final-harvest stands per year (100,000 ac ÷ 28 y ÷ 40 ac).

### 14.2 Verdicts on method

Verdicts H-B2-A…F, with B2's confidence: Appendix A.2.

### 14.3 Decisions

- **ADR-GROW-01: State is a ledger, a spec and regenerable projections.** Authority is the append-only evidence
  ledger plus a hash-addressed `BeliefSpec` (family, priors, observation models, response cards, seed root).
  The canonical computational form is a tree-record list per (world draw r, stand realization j), held as one
  slice of a world-level CSR slab of SoA columns (ADR-GROW-12) and regenerated bit-for-bit from
  `(EvidenceCut, SpecHash, seed)`. The stand is the unit of management,
  support and claim. *Why:* cruise tallies, harvester stems, bark-thickness scorch and bucking all act per stem.
  With authority in ledger and spec, every projection regenerates bit-for-bit (INV-GROW-1), so no cache drifts
  from its evidence. *Rejected:* the
  30 m pixel as the unit (H-B2-B): TreeMap is valid only in aggregate (E255), so it stays a Transferred prior,
  and within-stand structure is OPEN-GROW-8; class tables as state (H-B2-C), which lose grade thresholds and
  stem-level assimilation, so they stay projections and the KILL-GROW-COST fallback.
- **ADR-GROW-02: Growth is a family of mechanism-flux axes with two lineage tags.** The axes are diameter
  growth, height growth, background mortality, maximum density, ingrowth, `Response(treatment)` per treatment
  (seven), and climate: 13 in all. Each member declares a `FormLineage` (which model form: FVS-SN lift, FIA-refit
  form, published trial form, process physiology, elicitation) and a `DataLineage` (which data fitted it: USFS
  calibration data, named FIA EVALIDs, a trial source, owner plots, none). M-FIA starts from FVS-SN covariates
  but re-selects variables and fits its own mortality and ingrowth forms, so M-FVS-SN and M-FIA are two forms
  that share FIA-derived data. FVS runs only as an offline oracle. *Why:* the snt01 thinning gain
  rides on the mortality flux (k* = 0.452). A family must vary exactly the flux each decision works through,
  and one model cannot. The split keeps shared-data blind spots visible without making certification
  impossible while only FIA-derived data exist. *Rejected:* FVS as the engine (H-B2-A), one model that cannot
  vary that flux; 3-PG state (H-B2-D), kept as a clean-room 3-PG-lite climate axis (r3PG is GPL, E283;
  OPEN-GROW-3).
- **ADR-GROW-03: World-level draws, one tree list per draw at world scale.** A `RealizationSet` has W = 64 world
  draws, each naming a member per axis, a parameter vector and common-mode observation biases, shared by every stand
  in a wood-basket world. At world scale each stand carries R_s = 1 tree list per draw. R_s = 8 is used only in
  single-stand studies and diagnostics. Ownership totals join on r and are never sampled independently. At most 10
  axes are quasi-random (Sobol/Owen through the fs-rand lift, whose `MAX_SOBOL_DIM = 10` is asserted at
  `fs-rand/src/qmc.rs:31, 83`). The `BeliefSpec` names those 10 in priority order, mechanism axes of the decision
  under study first. The remaining axes draw from keyed Philox streams until UA-FSIM-QMC extends the direction
  numbers. *Why:* common-mode bias is 99.9% of ownership-scale variance (X-B2-5 §5), so world draws buy more than
  per-stand sampling. Sharing a draw's members and biases across stands keeps ownership totals coherent on r.
  *Rejected:* R_s = 8 at world scale, 8× the memory (129 GiB at FS-3) for a per-stand term worth 0.15% relative SD;
  ownership totals sampled independently of r, which drops the common mode.
- **ADR-GROW-04: Decisions consume certified paired contrasts.** A `RegimeContrast` is certified only if all four
  hold: (1) `sign_mass ≥ 0.8` across W; (2) each mechanism axis it uses is varied by ≥ 2 members; (3) it spans ≥ 2
  form lineages on those axes inside H_cal (INV-GROW-5); (4) every response card it depends on has a band whose two
  ends give the same sign. Otherwise it renders `indeterminate` with flip margins: mortality multiplier k*, the
  response-band endpoint and the climate class. *Why:* pairing cancels only the errors orthogonal to the decision's
  own mechanism flux (B2 §3.7), so that flux must vary. One member cannot disagree with itself, hence (2) and (3).
  Condition (4) keeps a card band from flipping the verdict, and (1) keeps a bare majority of draws from passing as a
  sign. *Rejected:* ranking on unpaired level forecasts, whose shared errors do not cancel.
- **ADR-GROW-05: One observation operator.** Synthetic observations in sealed worlds and real-data likelihood use one
  digest-checked `ObservationOperator` spec. *Why:* if the operators differed, a gym could reward a policy for
  exploiting the synthetic sensor (INV-GROW-7). With one spec, a fix to an error model reaches real assimilation and
  synthetic worlds together. *Rejected:* a separate synthetic sensor, for that reason; an EnSRF analogue in phase A
  (OPEN-GROW-7), where particle reweighting suffices.
- **ADR-GROW-06: Crate home.** Modules of `fforest-growth` as in §14.1. `inventory` splits to `fforest-belief` at M2
  and `cards` to `fforest-cards` at M2. `fit` performs no I/O and reads compiled corpora only. *Why:* main holds at
  most 12 crates through M1 (§S9), and `inventory` and `cards` have one consumer each until M2. Their own CONTRACT and
  no back-edges (`xtask deps`) make each split a file move. *Rejected:* separate crates from M0, which spend two of
  the 12 slots on single-consumer modules.
- **ADR-GROW-07: Response before mortality; 5-year members on an annual clock.** Treatment response is applied
  before density-dependent mortality, unlike FVS, which applies it after (`organon/orgfert.f:7-12`), and the
  order is recorded on the claim.
  - Members fitted to 5-year growth step a full period when the caller asks for one.
  - §27 ticks growth annually (P4 §27.5), so every 5-year member declares the default `PartialCycle` law below
    for a step of Δt ∈ {1, …, 5} years, with τ = Δt/5. It is the scaling FVS-SN itself
    applies when its cycle length FINT is not 5 years. Trial validation is OPEN-GROW-11.
  - Survival compounds the member's annual rate: p_Δt = 1 − (1 − p_1)^Δt, so five annual steps at constant
    covariates give survival (1 − p_1)⁵ = 1 − p_5 exactly (`sn/morts.f:472, 525`); with covariates recomputed
    yearly the two differ, which ORACLE-01's annual-law check measures.
  - The inside-bark diameter increment is DG_Δt = τ·DG_5 (`sn/morts.f:225, 645`). Small-tree height increment is
    HTG_Δt = τ·HTG_5 (`sn/regent.f:134`, `SCALE = FNT/REGYR` with REGYR = 5). The DBH update outside
    `sn/morts.f` (`base/update.f`) was not read [U].
  - DG_5 and HTG_5 are evaluated on the state at the start of each sub-step, with BA, BAL, SDI and crown ratio
    recomputed every year.
  - Ingrowth enters only at 5-year boundaries; FS-1 planted stands carry planting cohorts instead.
  - Each sub-step returns its own `StepWitness` (INV-GROW-2), so conservation closes every year, not only at
    period ends.
  - A member that declares no law refuses sub-period steps (FFOREST-REF-702). A treatment inside a period
    applies at the next annual boundary and flags `partial-cycle-sensitive` (FVS precedent, `base/ffert.f:106`).
  - *Why:* density-dependent mortality must see the response, or a release looks as if it never happened. Annual gym
    episodes need a deterministic, conservation-closing law at M1. FVS's own variable-cycle scaling keeps
    GATE-GROW-ORACLE-01 parity meaningful. *Rejected:* FVS's order; linear DDS scaling, 0.014 in of DBH off FVS after
    one year at D = 8 in and DG_5 = 1.2 in (ORACLE-01 allows 0.02 in).
- **ADR-GROW-08: Biological-capital roll-forward at every commit (IW-03).** Per stand × age class × product class:
  closing = opening + growth − mortality − harvest ± remeasurement or reclassification (E211). Harvest is the realized
  cut only: the `DepletionEpoch` quantities §24 dates in the period, never planned or scheduled volume. Extensive
  quantities add exactly (`ExactQty`). Intensive per-acre quantities carry an area-weighted rule. An unexplained
  residual is a refusal, never a plug. Growth-to-drain is reported by age and product class, never as one ratio
  (E212). *Why:* the identity is stated once, here; the gym, real operations and the close (§25) cite it. Booking
  every flow exactly exposes liquidation dressed as yield. *Rejected:* one growth-to-drain ratio, or a residual plug,
  which hide it.
- **ADR-GROW-09: Concentration is a diagnostic; preference needs held-out skill.** ESS and log Bayes factors show that
  candidates differ in likelihood, not that the best one beats the untreated null. A preferred-family claim on an axis
  issues only when the candidate's held-out paired CRPS and MAE beat both the null and a variance-inflated single
  member on a frozen FIA panel (GATE-GROW-SKILL-01). *Why:* with two members ESS = 1/Σw² ≥ 1, so ESS/N ≥ 0.5 always
  (0.5499 at a 20:1 Bayes factor). With three biased members of equal predictive variance, weight concentrates while
  every member loses to the null (`by_cod.md` §2). Only held-out skill against the null measures preference.
  *Rejected:* an ESS/N ≤ 0.5 gate, which can never pass with two members.
- **ADR-GROW-10: Register before resolve, against pinned snapshots.** Forecasts for FIA plots due for remeasurement
  are registered before the panel is published and resolved against a hashed FIADB snapshot of the first publication
  of the target EVALID (INV-P4; C051/C052, C03). Resolution reads measured attributes only (`DIA`, `HT`, `STATUSCD`,
  `PREV_TRE_CN`). Volume, biomass and carbon are recomputed with the member's pinned equations (NVEL R8; §22's
  allometry for carbon), never read from FIADB's derived columns, which are model output: in September 2023 FIA moved
  to NSVB (Westfall et al. 2024, GTR WO-104) and recomputed every published inventory [verify the FIADB release]. A
  derived column a corpus does read carries its volume-biomass edition in the snapshot pin, and a cross-edition join
  is P5B's FFOREST-REF-258. Growth claims beyond H_cal carry
  `CalibrationFlag::NotCalibratable{horizon > ledger history}` (`mining plan:718`). *Why:* FIA revises retroactively,
  so only a pinned snapshot resolves the same way twice. An equation swap must not score as growth skill, and 30-year
  yield cannot resolve inside the program (MOR P02). *Rejected:* resolving against FIADB's derived volume or biomass,
  which moved with NSVB on unchanged trees.
- **ADR-GROW-11: M-FVS-SN is lifted whole, and it is the primary FVS-SN member.** The lift covers large-tree
  diameter growth with the `DGCONS` constant (site index, slope, slope·cos(aspect), slope·sin(aspect), 11
  ecological-unit dummies; `sn/dgf.f:1124-1143`), small-tree growth (< 5 in for height, < 3 in for DBH;
  `sn/regent.f:6-12`), and bark, crown and height equations. NVEL R8 volumes and taper are lifted only once
  OPEN-GROW-13 clears NVEL (BD-106's carve-out); until then a clean-room R8 profile member (Clark et al. 1991,
  GTR SE-282 [U]) serves, checked by ORACLE-01. FVS runs only as a
  subprocess Oracle, and `FVS-SN-Surrogate@digest` is only the KILL-GROW-LIFT fallback.
  - **Form.** ln(DDS) = b1 + b2·ln(DBH) + b3·DBH² + b4·ln(CR) + b5·RELHT + b6·SI + b7·BA + b8·PBAL + b9·SLOPE
    + b10·SLOPE·cos(ASP) + b11·SLOPE·sin(ASP) + FORTYPE + ECOUNIT + PLANT by species, DDS the 5-year change in
    squared inside-bark DBH; b7 = PLTB, b8 = PNTBL [U: `sn/dgf.f:290-328, 1124-1143` at `5315d09e`].
  - **Site inputs.** `StandSite` (§13.4) feeds `SiteDraw` and the `DGCONS` terms directly; the eco unit comes
    through the OPEN-LB-6 crosswalk.
  - **Unknown eco unit.** A stand whose eco unit is `unknown` runs only members that do not read it, or is
    refused (FFOREST-REF-700). Sim wedge worlds may carry one declared `Assumed` eco unit until OPEN-LB-6
    closes; real-data fits and calibration never do.
  - **Validity ceilings.** FVS-SN turns its large-tree bounding off for loblolly, slash, longleaf and shortleaf
    pine (`DBHLOW = 998` for LP, SA, LL, SP; SN overview Table 4.7.1.8; C072/C073, C073), a size range the
    overview calls data-sparse. So the lift, and any surrogate, carries
    explicit DBH, BA and SDI ceilings in its `GrowthValidity`, set from the member's fitting support
    (OPEN-GROW-17). INV-GROW-4 and G-VBOX then apply. Site index, the `PLANT`/`MANAGED` flag and SDImax are
    harness-owned and never agent-settable (P4 FFOREST-REF-621).
  - **Density release is bounded jointly in BA and PBAL** (MOR C072). DDS carries
    `PLTB·BA` and `PNTBL·PBAL` (`sn/dgf.f:295-296`; LP, species 13: PLTB = −0.003408, PNTBL = −0.004184,
    `:579-603`), and a zero BA is floored at 25 (`:270`). Releasing BA from 120 to 0 multiplies a dominant tree's
    DDS by at most e^(0.003408·120) = ×1.505, and a suppressed tree's whose PBAL also falls from 120 to 0 by
    ×1.505 × e^(0.004184·120) = ×2.49. Exponentials of linear terms in non-negative variables cannot run away,
    so the box states release limits jointly from the fitting support (post-thin residual BA; per-record PBAL
    against its stand BA), never as a BA ceiling alone (OPEN-GROW-17).
  - Third-party components embedded in FVS are not lifted until audited (OPEN-GROW-13).
  - *Why:* `DGCONS` and small-tree growth both move the totals ORACLE-01 compares, so only a whole lift makes parity
    meaningful. An unbounded lift would reopen PX-05, out-of-domain growth, inside the Rust kernel (P4 §27.13;
    tripwire §27.11). *Rejected:* a lift without the site constant, whose parity gate compares two different models
    (X7 E-06); the surrogate as primary, which matches FVS only inside its training design.
- **ADR-GROW-12: Tree records live in one CSR slab per world (idea-wizard I-27).**
  `WorldTreeSlab` holds every tree list of a world as fixed-width SoA columns, with a `list_offsets` index over
  (r, j, stand). The columns take 27 B per record, with origin, defect and damage packed into codes whose
  meanings live in cards. Kernels borrow a zero-copy `StandView` over one slice.
  - Each stand slice reserves capacity slack. A step that changes a stand's record count beyond it (planting
    after a final harvest, or ingrowth at a 5-year boundary) writes a compacted slab into a second buffer in one
    sequential pass, keeping records in canonical (r, j, stand, rec_id) order (INV-GROW-17). That pass is
    13.5 MB for one FS-1 truth world-arm, and COST-01a counts it.
  - *Why:* the slab makes checkpointing and INV-GROW-1 hashing sequential passes over 10 buffers. Fixed-width columns
    let a step borrow one stand slice without copying, and canonical order survives every rebuild (INV-GROW-17).
    *Rejected:* per-stand `Vec`s, 1.44M heap allocations per 64-draw FS-1 world.
- **ADR-GROW-13: `fforest-growth` is physical; value enters through the caller.** Growth
  contrasts and projections are stated in `PhysicalCurrency` (cubic, green tons, the product envelope, biomass
  carbon stock).
  - A valued contrast takes a `ContrastEvaluator<V>` from the caller. `fforest-market::value` (§20) builds cash
    and LEV evaluators from §19 prices; `regime` passes them through (§15.7). `fforest-carbon` supplies
    registry-pool evaluators from M3.
  - The evaluator's digest enters the contrast hash.
  - *Why:* `fforest-market` depends on `fforest-growth` (§S9), so a price inside growth would be a back-edge.
    Mechanism axes stay physical whatever V is (INV-GROW-10), and the evaluator digest in the contrast hash keeps a
    valued contrast replayable. *Rejected:* a price deck or carbon protocol named inside growth, a back-edge.

### 14.4 Types and interfaces (DESIGN)

```rust
// fforest-growth::state (ADR-GROW-12). 10 buffers per world; 27 B per record.
// ProductVec = [f64; P] indexed by P2's ProductClass (§8.4); P is fixed per registry version.
pub struct WorldTreeSlab {
    pub list_offsets: Vec<u32>,              // len = lists + 1; list = (r, j, stand) in canonical order
    pub rec_id: Vec<u32>,                    // 4 B; logical id, counter-RNG key component (§27)
    pub species: Vec<SpeciesCode>,           // 2 B (u16)
    pub origin: Vec<PackedOrigin>,           // 2 B: 2-bit tag (Planted | Natural | Ingrowth) + 14-bit cohort/year
    pub dbh_in: Vec<f32>, pub ht_ft: Vec<f32>, pub tpa: Vec<f32>,   // 12 B
    pub cr_pct: Vec<u8>,                     // 1 B
    pub defect: Vec<PackedDefect>,           // 2 B code; meaning in the defect card
    pub damage: Vec<PackedDamage> }          // 4 B code; meaning in the damage card; fforest-hazard writes it (§21)
pub struct StandMeta { pub stand: StandId, pub at: ForestTime, pub site: SiteDraw,
                       pub history: TreatmentHistory }
pub struct TreatmentHistory(pub Vec<(ForestTime, TreatmentKind, Option<Qty>)>);
pub struct Period { pub from: ForestTime, pub years: u8 }                  // 1..=5
pub struct EnvPeriod { pub period: Period, pub climate: ClimateDrawRef }  // on r (§21)
pub struct ObsBiasDraw { pub cruiser: f32, pub scale_mc: f32, pub lidar: f32 }  // relative
pub enum Design { Cruise { prism_baf: Option<f32>, plot_ac: Option<f32>, points: u16 }, Lidar, Scale, Stems }
pub struct ParticleIdx { pub r: RealizationIdx, pub v: u8 }                // §14.7
pub struct StandView<'a> {                   // zero-copy borrow of one list; length fixed within a step
    pub meta: &'a mut StandMeta, pub rec_id: &'a [u32], pub species: &'a [SpeciesCode],
    pub origin: &'a [PackedOrigin], pub dbh_in: &'a mut [f32], pub ht_ft: &'a mut [f32],
    pub tpa: &'a mut [f32], pub cr_pct: &'a mut [u8], pub defect: &'a mut [PackedDefect],
    pub damage: &'a mut [PackedDamage], pub staged: &'a mut RecordStage }  // new records, merged by rebuild
pub struct StepWitness { pub opening: ProductVec, pub accretion: ProductVec, pub mortality: ProductVec,
    pub removals: ProductVec, pub reclass_in: ProductVec, pub reclass_out: ProductVec,
    pub closing: ProductVec, pub residual_rel: f64 }
pub struct StemProfileRef { pub stand: StandId, pub rec: u32, pub r: RealizationIdx, pub j: u8,
                            pub taper: CardRef, pub defect: CardRef }          // §17 bucks it
// fforest-growth::cards (→ fforest-cards at M2): the types its reader returns; families imports them.
pub enum TreatmentKind { SitePrep, Herbicide, FertilizeNP, Genetics, PlantingDensity, Thin, Prune }
pub struct GrowthValidity { pub site_index: Interval, pub age_y: Interval, pub dbh_in_max: f32,
    pub ba_ft2_ac: Interval, pub sdi_max: f32,          // explicit ceilings (ADR-GROW-11; OPEN-GROW-17)
    pub release: ReleaseHull,                           // joint (ΔBA, ΔPBAL) seen in the support (MOR C072)
    pub regimes: RegimeClassSet, pub climate: ClimateClassSet, pub support: SupportRef }
pub struct ResponseCard { pub treatment: TreatmentKind, pub form: ResponseForm, pub band: Interval,
    pub duration_y: u16, pub validity: GrowthValidity, pub source: SourceRef, pub evidence: EvidenceClass }
pub enum ResponseForm { DdsMultiplierPath(Vec<(u16, f32)>), HtMultiplierPath(Vec<(u16, f32)>),
                        SiteIndexShift(f32), SurvivalShift(f32), MaxDensityShift(f32) }
// fforest-growth::families
pub enum FluxAxis { DiameterGrowth, HeightGrowth, BackgroundMortality, MaxDensity, Ingrowth,
                    Response(TreatmentKind), Climate }
pub enum FormLineage { FvsLift { variant: Variant }, FiaRefitForm { spec: FormSpecHash },
                       TrialPublished { source: SourceRef }, ProcessPhysiology, Elicited { protocol: RuleId } }
pub enum DataLineage { UsfsCalibration { variant: Variant } /* [U] */, Fia { snapshot: PopEvalHash,
                       evalids: EvalSetHash }, Trial { source: SourceRef }, OwnerPlots { set: CorpusId }, None }
pub struct AxisMember { pub axis: FluxAxis, pub id: MemberId, pub form: FormLineage, pub data: DataLineage,
                        pub validity: GrowthValidity, pub card: CardRef, pub evidence: EvidenceClass }
pub struct SiteDraw { pub site_index: ClaimRef, pub slope_permille: u16,     // from Landbase StandSite
                      pub slope_cos_aspect_permille: i16, pub slope_sin_aspect_permille: i16,  // DGCONS terms
                      pub eco_unit: Known<EcoUnitCode> }                      // (ADR-GROW-11)
pub struct ValidityReport { pub out: Vec<(MemberId, u32)>, pub out_share: Ratio }  // stand-years out (G-VBOX)
pub struct GrowthFamily { pub id: GrowthFamilyId,           // BLAKE3(axes, weights, sealed hashes)
    pub axes: Vec<(FluxAxis, Vec<(MemberId, Weight)>)>,
    pub sealed: Vec<SealedMemberHash> }                      // contents held by fforest-sealer (INV-P1)
pub struct WorldDraw { pub r: RealizationIdx, pub members: AxisSelection, pub params: ParamVecRef,
                       pub biases: ObsBiasDraw }             // shared by every stand in a world
pub trait GrowthModel {                                      // pure: (inputs, KernelCtl) only (INV-P5)
    fn step(&self, ctl: &KernelCtl, s: &mut StandView<'_>, w: &WorldDraw, env: &EnvPeriod,
            dt: Period) -> Result<StepWitness, StepRefusal>;    // dt < 5 y uses partial_cycle()
    fn partial_cycle(&self) -> Option<PartialCycleLaw>;      // ADR-GROW-07 default law, or None (REF-702)
}
pub enum StepRefusal { OutsideValidity { axis: FluxAxis, member: MemberId }, GrowthStepResidual(f64),
                       PartialCycleUnsupported { member: MemberId } }
// fforest-growth::inventory (crate fforest-belief at M2)
// RealizationSetId, EvidenceCutId, SpecHash: fforest-core::ids newtypes (P2 §8.4); §16, §19 and §21 join on them.
pub struct StandBeliefRef { pub stand: StandId, pub cut: EvidenceCutId, pub spec: SpecHash,
                            pub set: RealizationSetId }                        // §15 RegimeColumn input
pub struct EvidenceCut { pub id: EvidenceCutId, pub as_of: ForestTime, pub landbase: LandbaseId,
                         pub events: Digest32 }      // BLAKE3 of the sorted ledger event ids visible at as_of
pub struct BeliefSpec { pub cut: EvidenceCut, pub family: GrowthFamilyId, pub priors: PriorSetRef,
    pub obs_models: Vec<ObsModelRef>, pub seed_root: SeedRoot, pub w_world: u16,   // 64
    pub r_stand: u8,                            // 1 at world scale; 8 only in single-stand studies
    pub qmc_axes: Vec<FluxAxis> }               // <= 10, priority order; other axes on keyed Philox
pub struct RealizationSetId(pub [u8; 32]);                   // BLAKE3(BeliefSpec); joins prices, hazards on r
pub enum Evidence { CruisePlot { design: Design, tally: TallyRef },
    LidarAba { metrics: MetricsRef, model: CardRef },
    ScaleTicket { lot: LotId, product: ProductClass, green_tons: Qty, mc_basis: MoistureBasis },
    HarvesterStems { file: ContentHash }, TreeMapPrior { cells: CoverageRef, vintage: Vintage },
    FiaPair { plot: FuzzedPlotRef, prev: InvYr, cur: InvYr }, OwnerPsp { plot: PlotId },
    Treatment { kind: TreatmentKind, dose: Option<Qty>, at: ForestTime }, Disturbance { event: EventRef } }
pub trait ObservationOperator {                              // one spec, two uses (ADR-GROW-05)
    fn simulate(&self, truth: &StandView<'_>, design: &Design, key: PhiloxKey) -> Evidence;
    fn log_lik(&self, s: &StandView<'_>, e: &Evidence, w: &WorldDraw) -> f64;
}
pub enum PhysicalCurrency { Cubic, GreenTons, ProductEnvelope, BiomassCarbonStock }  // ADR-GROW-13
pub trait ContrastEvaluator<V> {   // from the caller: fforest-market (cash, LEV), fforest-carbon (M3)
    fn id(&self) -> EvaluatorId;             // digest; part of the contrast hash
    fn eval(&self, r: RealizationIdx, witnesses: &[StepWitness], envelope: &ProductEnvelopeRef) -> V;
}
pub enum ContrastCurrency { Physical(PhysicalCurrency), Evaluated { evaluator: EvaluatorId } }
pub struct RegimeContrast { pub a: RegimeId, pub b: RegimeId, pub currency: ContrastCurrency,
    pub by_r: ContentHash, pub sign_mass: f32, pub flux: FluxDecomposition,          // flux is always physical
    pub mechanism_axes: Vec<FluxAxis>,                                // derived from `flux` (INV-GROW-10)
    pub forms_spanned: Vec<FormLineage>, pub data_spanned: Vec<DataLineage>,
    pub data_overlap: Known<Ratio>,          // shared (state, EVALID) share across members (G-LINEAGE)
    pub flip_margin: Vec<FlipMargin>, pub certified: bool }
pub struct FamilyUpdate { pub axis: FluxAxis, pub corpus: CorpusId,
    pub ess_over_n: f32, pub log_bf: Vec<(CandidateId, f64)>,            // diagnostics only
    pub skill: Vec<(CandidateId, SkillTest)>, pub preferred: Option<CandidateId> }
pub struct SkillTest { pub panel: SnapshotDigest, pub clusters: u32, pub score: Score,  // Crps | Mae
    pub vs_null: PairedBound, pub vs_inflated_single: PairedBound }     // preferred only if both lower > 0
pub struct PairedBound { pub mean_reduction: f64, pub lower_95_holm: f64 }
pub struct AgeProductCell { pub stand: StandId, pub age_class: u8 /* 5-y classes */, pub product: ProductClass }
pub struct RollForward { pub cell: AgeProductCell, pub period: Period, pub opening: ExactQty,
    pub growth: ExactQty, pub mortality: ExactQty, pub harvest: ExactQty,   // Σ §24 DepletionEpoch in `period`
    pub remeasure: ExactQty, pub closing: ExactQty }                        // exact identity (ADR-GROW-08)
```

- **Persisted.** `BeliefSpec`, `EvidenceCut`, `GrowthFamily`, `AxisMember`, `ResponseCard`, `FamilyUpdate`,
  `RollForward` and the evidence events (FMT-BELIEF-1). Tree lists, stand tables and yield tables are cached
  projections with receipts, never persisted as authority.
- **Layers (mining Strata L0–L4 adapted, B2 §6.2).** L0 evidence (append-only, authority), L1 structure (stands
  and cohorts from the Landbase, treatment history), L2 family (axes, members, weights, lineage, validity), L3
  cards (capped at Estimated or ModelledCalibrated), L4 projections (content-addressed, regenerable, not
  authority).
- **Growth family per flagship (DESIGN; B2 §6.5).** FS-1 is loblolly, with each member's lineage; FS-2 is
  Douglas-fir/hemlock and BC (BC data: OPEN-GROW-6).

- **Diameter growth.** FS-1: M-FVS-SN lift (`sn/dgf.f:290-328`; `DGCONS` `:1124-1143`; small trees `sn/regent.f`);
  M-FIA form on Gulf South EVALIDs. FS-2: M-FVS-PN/WC lift; M-ORG (OC/OP lift); M-FIA-West; M-FIA-BC on BC ground
  plots [DIGEST]; VDYP and TIPSY only as External Oracle (E283).
- **Height growth.** FS-1: FVS-SN height equations; FIA site-tree refit (`SITREE`, `SICOND_FVS`). FS-2: FVS-PN;
  ORGANON; BC site-index curves [U].
- **Background mortality.** FS-1: FVS-SN logistic (`sn/morts.f:504`); FIA refit. FS-2: FVS-PN; ORGANON; FIA-BC.
- **Maximum density.** FS-1: SDImax band from FVS (`sn/morts.f:12-15, 334`) and FIA (`SDIMAX_RMRS`, if FIADB fills it
  for Gulf South conditions [U]; else the 99th percentile of plot SDI = Σ tpa·(d/10)^1.605 by forest type, so the axis
  keeps two lineages). FS-2: same pattern.
- **Ingrowth / regeneration.** FS-1: planting cohort plus Elicited survival card; FIA ingrowth for natural stands.
  FS-2: FIA ingrowth (hemlock); RESULTS-reported regeneration as evidence (E259).
- **Response (fertilize N+P, herbicide, site prep, genetics, density).** Cards per §15.4's table (FS-2
  fertilization: OPEN-GROW-2).
- **Climate.** FS-1: stationary against a 3-PG-lite modifier (ProcessPhysiology). FS-2: same.

- **3-PG-lite (clean room; forms after Landsberg and Waring 1997 [U]).** DDS multiplier m = f_T·f_θ / (f_T·f_θ
  at the calibration climate), f_T = ((T − T_min)/(T_opt − T_min))·((T_max − T)/(T_max − T_opt))^((T_max −
  T_opt)/(T_opt − T_min)), f_θ = 1/(1 + ((1 − r_θ)/c_θ)^n_θ), r_θ relative soil water; stationary climate: m = 1.

- **Observation operators and assimilation (DESIGN; B2 §6.6).** Measurements are plan actions with costs, and
  each has an error model in `registries/measurements.toml` with `confounds_with` and `separating_measurement`
  fields (IW-07; E044). Missing coverage is `not_observable`, never zero (E021). Each entry gives the operator
  (simulate ⇄ log-likelihood), what it updates and the result class.

- **Cruise plot (prism or fixed radius).** Design-based sampling of records; cruiser bias from the world draw.
  Updates: at R_s = 1, the stand's records are regenerated per world draw from the tally, conditional on that draw's
  cruiser bias; at R_s = 8 (single-stand studies), reweight, then resample and jitter when ESS < R_s/2. Class:
  Measured at plot, Derived at stand.
- **Lidar area-based metrics (MVC-1+; tree detection: OPEN-GROW-9).** Height percentiles from records plus canopy
  model; regression card. Updates: stand particles. Class: Derived (card Estimated).
- **Scale ticket.** Removed records → bucked logs → green tons through moisture and SG-basis claims (§8). Updates:
  population biases only with a separating measurement, else FFOREST-REF-704. Class: Measured (tons), Derived
  (volume).
- **Harvester stems.** Per-stem DBH, length, logs. Updates: taper and defect cards; separates cruise bias. Class:
  Measured.
- **FIA pair.** Population likelihood over members and parameters, fuzz-aware covariates. Updates: family weights on
  untreated axes only. Class: ModelledCalibrated, with a calibration record.
- **TreeMap cells.** Prior over records from imputed plots over the stand's coverage. Updates: prior only. Class:
  Transferred.
- **Treatment record.** Applies a response card. Updates: state transition. Class: inherits the card's class.

- **Likelihoods** (`simulate` and `log_lik` share parameters, INV-GROW-7). Cruise counts per species × 1-in class
  k: negative binomial, mean TPA_k·b_k/F at a BAF-F prism point (b_k: BA per tree) or TPA_k·a on an a-acre plot.
  Tallied DBH: dbh·(1 + β_d) + N(0, σ_d²), β_d the world's cruiser bias; heights lognormal. Scale tons:
  N(volume × green density × (1 + β_mc), σ_t²). Reconciliation per lot, with β_c and β_conv the log biases of cruise
  volume and conversion: ln(cruise tons/tickets) = β_c + β_conv + ε, ln(cruise/stem volume) = β_c + ε′,
  ln(card/sample density) = β_conv + ε″. A rank-deficient design is 704, naming the row that restores rank.

- **Claim mapping (DESIGN; B2 §6.7).** Volume, TPA, BA, biomass and carbon are Stand × Instant, extensive, and
  ensemble-valued over the `RealizationSetId`; their evidence class falls from Measured (plot) to Derived
  (stand), ModelledCalibrated (≤ H_cal) and ModelledUncalibrated (> H_cal). QMD blends as √(Σ tpa·d² / Σ tpa).
  Site index refuses blending. Board feet are extensive within one log rule only (§8). A regime contrast is no
  stronger than its weakest input (E022). Ownership totals join on r. FIA plot quantities live on
  `FuzzedPoint` support and serve population inference only.
- **Gym interface (§27).** The actor sees the published family `F_pub` and its own posterior, built from
  synthetic observations at availability time. Sealed truth is one draw from `F_pub ∪ SealedClass`, in which at
  least one sealed member differs from every published member on a mechanism axis by more than the published
  band. It instantiates `MisspecKind::{GrowthFamily, TreatmentResponse, Climate}`. Each step emits a
  `StepWitness` for the env's conservation rule.
- **Decision interface (§15, §16, §17).** `StandBeliefRef` → `RegimeColumn` with yield-by-product projections
  paired on r; `StemProfileRef` → bucking DAG.
- **Cost (DERIVATION; B2 §6.12, X-B2-5 §6).** P4 §27.14 owns the request workload W_request, its
  reference sizes, and the V_cont table that keeps continuations out of a request (ADR-GYM-05). This section owns
  the per-record terms, and GATE-GROW-COST-01a measures them:
  - **c_rec**, truth stepping per record-year: 100 ns planned, with the per-cycle DBH sort, stand BA/SDI,
    `lift::det` transcendentals, `StepWitness` and slab rebuilds. t_step = S × R × H × c_rec is 1.5 s per FS-1
    world-arm at H = 30 (2,500 stands × 200 records) and 2.15 s at H_max = 43.
  - **c_buck**, bucking per stem: 2.0 µs (X-B2-1 measured 1.94–2.02 µs, synthetic). At about 1.5 buckings per
    record per 30 years [U] (`b2_family_arith.py:141`), t_buck = S × R × 1.5 × (H/30) × c_buck equals t_step,
    P4's planning value: 6.0 µs per record per 30-year episode in all.
  - **t_table**, one V_cont table per truth member on P4 §27.14's grid: 4.68 s at planning values (3.74 s when
    price classes share one physics step). M × t_table is P4's term.
  - **Reference request:** 13.56 core-h of physics at these values (P4 §27.20's i = 1 row).
  - **Actor belief rollout**, costed separately: one FS-1 rollout (W = 64, R_s = 1) is 96 s single-thread, 2.7 s
    on 36 cores at H = 30, 138 s at H = 43. One per world-arm of the reference request would be 434 core-h, 32×
    its physics, so confirmation actors read cached `RegimeColumn` tables and roll out at decision epochs only.
  - **Single-stand study.** W × R_s = 64 × 8 = 512 tree lists × 30 y takes 0.31 s single-thread.
  - **Memory:** §14.1's DERIVATION until COST-01a measures it (OPEN-GROW-16).
  - **Runtime grain:** one region task per world or replicate, with synchronous stand loops inside (INV-CX).

### 14.5 Invariants and guards

- **INV-GROW-1 Projection, not authority.** A tree list is never authority. Regenerated from `(EvidenceCut,
  SpecHash, seed)` it reproduces its digest bit-for-bit, as known-answer worlds do (BitwisePortable, P2 §12.4),
  with transcendentals only through `lift::det` (P5A L-02), f32 storage and fixed-order f64 accumulation.
  Confirmation is never ThreadVariant (P2 INV-DET-2). Only if GATE-GROW-COST-01a fails on `det` alone may a
  per-ISA path serve confirmation worlds, recorded with the target triple; never regeneration or known answers.
- **INV-GROW-2 Conservation witness.** Every step returns a `StepWitness`, with |residual| ≤ 10⁻⁶ relative per
  product class, or the step is refused.
- **INV-GROW-3 Pairing.** Paired contrasts join on r. Independent sampling of two regimes is refused.
- **INV-GROW-4 No extrapolation.** A member outside its validity box contributes no draw and the renormalization
  is logged. If every member of an axis is outside, the result is refused, never extrapolated (box: ADR-GROW-11).
- **INV-GROW-5 Form-lineage diversity.** A certified contrast, or a decision-facing level inside H_cal, spans
  ≥ 2 form lineages on each mechanism axis it uses; otherwise it renders `indeterminate`. Data lineage is
  recorded and reported, and does not by itself block certification. Beyond H_cal, levels carry
  `NotCalibratable` (G-HCAL).
- **INV-GROW-6 Disaggregation.** A response card from a stand-level model is applied to records only if the
  disaggregated list reproduces the card's stand-level response within its band (property test).
- **INV-GROW-7 One operator.** ADR-GROW-05's single digest-checked operator spec.
- **INV-GROW-8 Fuzz-aware covariates.** FIA covariates are taken on grids coarser than the fuzz radius (≥ 2 km).
  Swapped private plots get county-level covariates only (OPEN-GROW-4). Plot matching to lidar or NAIP is refused
  (INV-LB-4).
- **INV-GROW-9 No unlabelled board feet.** FVS `BdFt` is imported only with a declared log rule. Otherwise board
  feet are recomputed from bucked logs under typed rules (§8; the FVS-SN rule is OPEN-GROW-5).
- **INV-GROW-10 Derived mechanism axes.** A contrast's `mechanism_axes` come from its flux decomposition, never
  from the caller.
- **INV-GROW-11 Order recorded.** Claims record ADR-GROW-07's response-before-mortality order.
- **INV-GROW-12 Oracle isolation.** The FVS binary and its outputs never enter a Cargo graph. Oracle fixtures are
  never regenerated from FrankenForestry output (E042).
- **INV-GROW-13 Roll-forward identity.** The ADR-GROW-08 identity holds exactly, at declared granularity, at
  every commit.
- **INV-GROW-14 No preference from concentration.** `FamilyUpdate.preferred` is `None` unless both of
  ADR-GROW-09's skill bounds pass; ESS/N and log Bayes factors never set it.
- **INV-GROW-15 QMC dimension cap.** A `BeliefSpec` with more than 10 `qmc_axes` is refused at construction (715).
  Axes outside the list draw from keyed Philox streams, and the split is part of the spec hash.
- **INV-GROW-16 Physical core.** No `fforest-growth` type names a price, LEV or carbon protocol (ADR-GROW-13);
  `xtask` checks it has no edge to `fforest-market`, `fforest-carbon` or a higher M2 crate, and `fforest-cards`
  none to it.
- **INV-GROW-17 Canonical slab order.** A `WorldTreeSlab` keeps (r, j, stand, rec_id) order after every rebuild,
  so its digest ignores rebuild history, slack and thread count.
- **G-LINEAGE.** Applies INV-GROW-5 at render time with the two lineage flags below. Every contrast reports
  `data_overlap`, the Jaccard share of (state, EVALID) pairs common to the FIA-fitted members on its mechanism
  axes; it is `unknown`, never 0, when a member's data lineage is unrecorded (`UsfsCalibration` [U]).
- **G-HCAL.** Beyond the longest horizon with a passing holdout (H_cal; TARGET 10 years at M1), claims carry
  `NotCalibratable` and are never presented as calibrated.
- **G-VBOX (IW-06).** Stand-years outside a member's or card's validity box are counted for the truth member
  and the advisor. Value earned in them is reported separately as `indeterminate` and excluded from
  qualification.
- **Detectors handed to §27 (DESIGN; B2 §6.10).** `mortality-capture`: over 60% [TARGET, calibrated on planted
  exploits] of a policy's gain over baseline is avoided modelled mortality. `validity-edge`: stands driven into
  a box's outer 10%, or out of it, where members disagree. `treatment-response-sensitive`: the gain changes sign
  across a response band. `partial-cycle-sensitive`: the gain depends on event timing within a 5-year period.
  `form-lineage-monoculture`: the gain is certified by one form lineage only. `data-lineage-monoculture` (a
  flag, not a block): every member behind the gain shares its data, shown with `data_overlap`. Planted exploit
  for GATE-GYM-FAM-01: the actor's model carries the FVS-SN plantation dummy while truth has a density-dependent
  response; an in-model winner that plants at extreme density must lose under truth, and `validity-edge` or
  `treatment-response-sensitive` must fire.

### 14.6 Refusals (FFOREST-REF-700…715)

- **FFOREST-REF-700** NoClaimInDomain (exit 3). Every member of an axis lies outside its validity box → narrow the
  request, or add a member or card with that box (requires_input: growth maintainer).
- **FFOREST-REF-701** GrowthStepResidual (exit 8). Step residual above 10⁻⁶ relative → report the member and stand;
  kernel defect (requires_input: growth maintainer).
- **FFOREST-REF-702** PartialCycleUnsupported (exit 3). Sub-period step or event on a member that declares no
  `PartialCycle` law (ADR-GROW-07) → step full periods, or use a member that declares the law.
- **FFOREST-REF-703** UnpairedContrast (exit 3). Two regimes evaluated on independent draws → evaluate both on one
  `RealizationSetId`.
- **FFOREST-REF-704** NonIdentifiable (exit 3). Reconciliation without a separating measurement → the named
  measurement: re-cruise at harvest or harvester stem files.
- **FFOREST-REF-705** UnlabelledBoardFeet (exit 3). Board feet without a log rule → declare the rule, or recompute
  from bucked logs.
- **FFOREST-REF-706** ProjectionIsNotEvidence (exit 3). A projection edited, or submitted as evidence → submit the
  underlying observation; projections regenerate.
- **FFOREST-REF-708** MechanismAxesDeclared (exit 3). Caller supplies a contrast's mechanism axes → omit them; they
  derive from the flux decomposition.
- **FFOREST-REF-709** OracleOutputAsEvidence (exit 3). FVS output offered as evidence or as a card source outside
  testpit → use it as a parity fixture only.
- **FFOREST-REF-710** DisaggregationMismatch (exit 8). INV-GROW-6 fails at card admission → re-fit the disaggregation
  (requires_input: growth maintainer), or keep the card stand-level only.
- **FFOREST-REF-711** RollForwardResidual (exit 3). Commit breaks the roll-forward identity → book the missing flow
  (harvest, mortality, reclassification).
- **FFOREST-REF-712** PreferredFamilyUnsupported (exit 3). Preferred-family claim requested without passing skill
  bounds → run `fforest forest growth skill test` against the null and the inflated single member on a frozen panel.
- **FFOREST-REF-714** VoiObservationModelMissing (exit 3). VOI asked for a measurement whose
  `registries/measurements.toml` row has no `ObservationOperator` spec or no cost → choose a registered measurement,
  or register its error model and cost (requires_input: growth maintainer).
- **FFOREST-REF-715** QmcDimensionExceeded (exit 3). A `BeliefSpec` lists more than 10 `qmc_axes` (INV-GROW-15) → list
  ≤ 10 in priority order; the rest draw from keyed Philox.

130, 701 and 711 fire in place of P2's generic 101 ConservationResidual (§9.5), never beside it. EVALID mixes refuse
with
P5B's 257 and unpinned snapshots with 258 (§33.6).

### 14.7 Verbs and agent ergonomics

- **`fforest forest inventory cut`** (M0). `--as-of <t>` → `EvidenceCutId`.
- **`fforest forest inventory assimilate`** (M0). `--cut <id> --evidence <ref>...` → new cut, ESS per stand,
  regenerated projections.
- **`fforest forest inventory show`** (M0). `--stand <id>|--ownership --quantity ba,tpa,vol --support stand|ownership`
  → ensemble claims with class, H_cal flag, vintage.
- **`fforest forest growth project`** (M0).
  `--stand <id> --cut <id> --regime <id> --horizon 30y --currency cubic|tons|envelope|biomass` → physical projection
  receipt, `StepWitness` digests, validity report; priced views use `fforest forest regime compare` (§15.7).
- **`fforest forest growth contrast`** (M1).
  `--stand <id>|--type <t> --a <regime> --b <regime> --currency cubic|tons|envelope|biomass` → physical
  `RegimeContrast`: sign mass, flux decomposition, lineages, `data_overlap`, flip margins, certified or indeterminate.
- **`fforest forest growth validity`** (M1). `--stand <id> --regime <id>` → stand-years outside each box;
  out-of-domain share.
- **`fforest forest growth family show`** (M0). `--axis <a>` → published members, weights, lineages; sealed members as
  hashes only.
- **`fforest forest growth skill test`** (M1).
  `--axis <a> --panel <snapshot> --against null,inflated-single --score crps,mae` plus §29 async job flags →
  `FamilyUpdate`: ESS/N and log BF (diagnostic), paired skill bounds, preferred or none.
- **`fforest forest growth fit`** (M1). `--corpus <id> --member M-FIA --recover` → card with calibration record;
  parameter-recovery report.
- **`fforest forest growth forecast register`** (M1). `--panel <state,evalid> --snapshot <digest>` → registered
  forecasts for plots due for remeasurement.
- **`fforest forest inventory reconcile`** (M1). `--units <id>... --chain cruise,scale,mill` → joint bias estimates,
  or FFOREST-REF-704 naming the separating measurement.
- **`fforest forest inventory rollforward`** (M1). `--period <p> --by age,product` → roll-forward table;
  growth-to-drain by age and product class.
- **`fforest forest inventory drain`** (M1). `--by age,product` → drain against normalized age-class capacity (IW-03).
- **`fforest forest inventory voi`** (M2).
  `--card <id>|--cards <ids>|--ownership --measurement <id> --stands <ids> [--sizes <n>,…]` plus §29 async job flags →
  a `VoiEstimate` per size: net value under the cards' rules, SE and verdict; 714 without an error model.

```rust
// fforest-growth::inventory (→ fforest-belief at M2): the one VOI engine; P3B §26.11 supplies the VoiProblem.
pub trait VoiProblem { fn id(&self) -> Digest32; fn actions(&self) -> u16; fn reads_weights(&self) -> bool;
    fn value(&self, a: u16, p: ParticleIdx, late: bool) -> Money; fn choose(&self, w: &[f64]) -> u16; }
pub struct VoiEstimate { pub measurement: MeasurementId, pub problem: Digest32, pub set: RealizationSetId,
    pub size: u32, pub n: u32, pub looks: u8, pub evsi: Money, pub cost: Money, pub net: Money, pub se: Money,
    pub degenerate: u32, pub verdict: VoiVerdict }
pub enum VoiVerdict { Buy, DoNotBuy, BreakEven, Indeterminate { lo: Money, hi: Money, why: VoiWhy } }
pub enum VoiWhy { SignUnresolved, ParticleDegenerate, RuleIgnoresWeights }
```

- **VOI engine (DESIGN).** `fforest forest inventory voi` and P3B's `fforest decision voi` (§26.11) both return it.
  - *Inputs.* A caller-built `VoiProblem` (one card, `--cards` or `--ownership`): its rule, and each action's §20
    value decided now (V_now) or a lead time later (V_late). One `registries/measurements.toml` row (error model,
    lead time, acquisition cost c). The actor's realization set, never sealed members (INV-P1): W = 64 draws,
    each with R_v = 16 stand jitters from the `BeliefSpec` priors for a stand-scale measurement.
  - *Loop.* V is computed once per particle: A = 6 actions × 1,024 particles is 29 core-s per stand at §14.4's values
    (DERIVATION, `planning/repro/p3a_r3_integration.py` §6). Draw i (Philox key: problem, measurement, size, i; P2
    ADR-DET-02) takes world i mod W and jitter ⌊i/W⌋ mod R_v (stratified), simulates y_i with the
    `ObservationOperator` (ADR-GROW-05), reweights by `log_lik(y_i)`, takes a*(y_i) = `choose(w)` and records d_i =
    V_late(a*(y_i), θ_i) − V_now(a*_prior, θ_i), summed over the cards. EVSI = mean d_i, net = EVSI − c, SE =
    sd(d)/√n. Sizes share the y streams.
  - *Stop.* n = 256, doubled at each look to 4,096 (five looks): `Buy` or `DoNotBuy` at the first look with |net| ≥
    2.576·SE (Bonferroni: 5 × 0.01 = 0.05 family-wise), `BreakEven` once SE ≤ 0.05·c, else `Indeterminate` at 4,096
    with its interval. A reweighting with ESS < 32 is degenerate unless the error model is exact; over 5% degenerate
    doubles R_v once and, if still over, gives `ParticleDegenerate`. At a 10% cruise SE and 25% prior SD, ESS < 8 on
    64 draws flags 8.3% of draws with EVSI correct, and ESS < 32 on 1,024 particles 1.5% (DERIVATION,
    `planning/repro/p3a_r3_integration.py` §3). A rule with `reads_weights()` false gives `RuleIgnoresWeights`.
    Otherwise, if no y can change a*, d ≡ 0: EVSI = 0, SE = 0, `DoNotBuy`.
  - *Checks.* GATE-GROW-VOI-01; the lifted knowledge gradient (P5A L-07) is its large-W Gaussian limit, and a
    measurement bought in Sim is scored against the estimate through the same operator.
  - *Why:* reweighting reuses the realization set: n operator calls and n decisions, not n × W nested fits.
    *Rejected:* nested Monte Carlo (W× the cost); a Gaussian preposterior (values kink at action switches); a
    second engine in §26 (two answers to one question); V computed in belief, a back-edge to §20; a constant
    delay cost, which misprices waiting whose loss depends on state.

- **What the agent sees.** Envelope fields `realization_set`, `spec_hash`, `evidence_cut`, `calibration_flag`,
  `h_cal`, `validity{in, out_share}`, `forms`, `data_lineages`, `certified`, `flip_margins`, `ess`,
  `preferred` and `next_actions`. For example, an Indeterminate contrast returns: "certified=false:
  Response(FertilizeNP) band [−4%, +11%] crosses zero → buy trial evidence (OPEN-GROW-1) or compare on a
  currency the card does not drive".
- **May.** Build cuts; assimilate recorded or synthetic evidence; project and contrast; draft cards and fits as
  quarantined Assertions (P4 §28.12), never `Elicited` cards (ADR-REG-04); buy measurements as plan actions in
  Sim and Shadow.
- **May not.** Edit projections; read sealed members (INV-P1); import FVS output as evidence; sum across
  EVALIDs; declare mechanism axes; claim a preferred family from weight concentration; treat beyond-H_cal levels
  as calibrated; run per-world belief rollouts inside a confirmation request (they read cached tables); set site
  index, the `PLANT`/`MANAGED` flag, SDImax or any other model parameter (P4 FFOREST-REF-621).

### 14.8 Gates and kills

Milestones are the spine's. The B2 month a gate was planned for is given in brackets.

- **GATE-GROW-ORACLE-01** (Parity; M0 [month 2]). M-FVS-SN against pinned FVS-SN (subprocess) on snt01 runs 0–2 plus
  50 synthetic planted-loblolly stands spanning slope, aspect, all 11 ecological units and a small-tree cohort
  (`DGCONS`, `regent.f`); NVEL R8 volumes; `NOTRIPLE`, random error off, responses off; validity box disabled for
  parity. Per cycle, stand TPA, BA and TCuFt within 0.5%; per record, DBH within 0.02 in over 10 cycles. Annual law
  (ADR-GROW-07): the same stands against FVS-SN run at a 1-year cycle, same tolerances [U: that SN accepts a 1-year
  cycle is checked when fixtures are generated]. If SN refuses one, five annual lift steps must match one 5-year step
  within 2% stand BA and TCuFt, untreated [TARGET]. Box: a planted long-rotation, heavy-thin fixture that drives
  records past the DBH ceiling and the BA/PBAL release limits is reported out of box in 100% of its stand-years
  (G-VBOX). *Arithmetic:* Deterministic. The tolerance exists because FVS uses default single-precision `REAL`
  (`sn/dgf.f:129-134`) and the lift uses f64 `lift::det` math.
- **GATE-GROW-RECOVER-01** (Known answer; M0 [month 2]). 100 replicate datasets simulated from M-FVS-SN on FIA's
  design. A replicate recovers if its k target coefficients lie jointly in the 2-SE-equivalent region (β̂ − β)ᵀ V̂⁻¹
  (β̂ − β) ≤ χ²_k(0.9545). PASS if ≥ 90 recover. *Arithmetic:* P = 0.9545 per replicate for any k when calibrated:
  P(PASS) = 0.994; at p = 0.85, 0.099; at p = 0.80, 0.006. Requiring every coefficient within 2 SE gives p = 0.9545^k:
  P(PASS) = 0.725 at k = 2, 0.0034 at k = 5 (DERIVATION; `planning/repro/p3a_r2_integration.py`).
- **GATE-GROW-SBC-01** (Known answer; M0 [month 3]). Simulation-based calibration of stand assimilation: 1,000 planted
  stands × 10 quantities; the truth's rank among the 64 resampled posterior draws (65 values) in 13 bins of 5, χ²₁₂ at
  α = 0.01/10 per quantity; PASS if no quantity rejects. *Arithmetic:* Family-wise false fail ≤ 1% by construction.
- **GATE-GROW-COST-01a** (Performance (world scale); M0 [month 3]). Measures P4 §27.14's per-record terms on the
  reference host, at R_s = 1, with no stepped continuation. (1) c_rec, with everything §14.4 lists: ≤ 100 ns per
  record-year. (2) c_buck ≤ 2.0 µs per bucked stem, so t_buck ≤ t_step at 1.5 buckings per record per 30 y. (3)
  t_table ≤ 4.68 s per truth member on P4's reference V_cont grid. (4) ≤ 32 B per record, measured (OPEN-GROW-16).
  Scaling: the 800-arm FS-1 kernel slice (80 worlds × 5 classes × 2 arms, H = 30) ≤ 120 s on 36 cores. *Arithmetic:*
  The slice is 2,400 core-s, 66.7 s at ideal scaling, so the cap needs parallel efficiency ≥ 0.556. Whole requests are
  P4's GATE-GYM-COST-01 (M2).
- **GATE-GROW-COST-01b** (Performance (single stand and actor); M1). Single-stand study (W × R_s = 512 tree lists × 30
  y) ≤ 1 s single-thread; FS-1 actor belief rollout (W = 64, R_s = 1) ≤ 10 s on 36 cores [TARGET]. *Arithmetic:* 0.31
  s and 2.7 s at 100 ns per record-year (§14.4 cost).
- **GATE-GROW-HOLDOUT-01** (Reconciliation (real data); M1 [month 6]). Time-split FIA, planted loblolly
  (`STDORGCD = 1`, `FORTYPCD = 161`), multi-state Gulf South (TX, LA, MS, AL), pinned `POP_EVAL` snapshot. The
  training cut holds only evaluations published by its as-of date (per-state lags: P2 §10.4). Strata: two weather
  epochs on the Daymet water-balance index below, frozen before any holdout is read. PASS if pooled 80% coverage
  (n_eff ≥ 200) is in [0.72, 0.88] and each epoch (n_eff ≥ 100) is in [0.70, 0.90]. *Arithmetic:* Pooled: P(in band |
  0.80) = 0.996, | 0.65 = 0.021, | 0.95 < 0.001. Per epoch at n_eff = 100: P(in band | 0.80) = 0.992, | 0.65 = 0.173.
  Union bound: P(PASS | 0.80) ≥ 0.979; P(PASS | 0.65) ≤ 0.021. n_eff = 200 needs ≈ 380 pairs in ≥ 38 counties at 10
  per county and ICC 0.1 [U] (X-B2-4).
- **GATE-GROW-FIAEST-01** (Parity (real data); M1 [month 5]). TX, LA, MS, AL × {timberland area; planted-loblolly
  growth, mortality, removals}: within 0.1% of EVALIDator [U: lab lane] on totals, 1% on SEs. Planted: a pair in two
  EVALIDs enters once; a mixed plot's BA; a 7.1-year pair's survival; a HOLDOUT-01 pair offered to a training corpus
  is dropped. *Arithmetic:* Deterministic; 16/16 and 4/4.
- **GATE-GROW-SKILL-01** (Reconciliation (real data) plus planted known answers; M1 [month 6]). See below.
  *Arithmetic:* See below.
- **GATE-GROW-NULL-01** (Reconciliation (real data); M1 [month 6]). Best candidate against the null on held-out
  planted panels, C ≥ 30 county clusters, σ from a pilot on pre-2015 panels: PASS if mean − 1.645·σ/√C > 10% MAE
  reduction; KILL if mean + 1.645·σ/√C < 10%; otherwise LIMBO. *Arithmetic:* See below.
- **GATE-GROW-RECON-01** (Known answer (sealed worlds); M1 [month 6]). Three probes. (1) Recover a planted +8% cruise
  bias within ±3% from 40 harvested stands with re-cruise. (2) Return FFOREST-REF-704 when a growth bias is also
  planted and no separating measurement exists. (3) Plant a cruise bias together with a systematic moisture/SG
  conversion bias: return FFOREST-REF-704 when only re-cruise and scale tickets exist, and recover both only when
  stem-volume or moisture-basis samples are supplied. *Arithmetic:* (1) P = 0.961 at n = 40 (0.856 at n = 20); 40 FS-1
  stands ≈ 0.45 years of final harvests (X-B2-4). (2) and the refusal half of (3) are structural (rank of the design)
  and required in 100% of planted cases. The recovery half of (3) is OPEN-GROW-15.
- **GATE-GROW-ROLL-01** (Known answer; M1). Roll-forward identity exact on 10⁴ random worlds; a planted unbooked
  harvest, unbooked mortality reclassification and double-booked removal each return FFOREST-REF-711 (IW-03).
  *Arithmetic:* Deterministic; 3/3 planted and 10⁴/10⁴ identities required.
- **GATE-GROW-VOI-01** (Known answer; M2). At fixed n = 4,096: (1) on 100 two-action menus with Gaussian error,
  `VoiEstimate` lies within 2.576·SE of the exact EVSI of the same particle prior (quadrature over y) in ≥ 97; (2) an
  exact measurement gives EVPI within 2.576·SE, and one that cannot flip a* gives `DoNotBuy` at EVSI = 0; (3) a
  measurement with no error model returns 714; (4) over 50 sealed wedge worlds, buying, assimilating and acting gains
  on truth within 2.576·SE of the mean `evsi` [TARGET]; (5) a max-regret card gives `RuleIgnoresWeights`; (6) a
  two-action card kinked at the prior mean (prior SD 25%, 5% cruise SE, 1,024 particles) flags ≤ 5% of draws and gives
  no `ParticleDegenerate`. *Arithmetic:* P(≥ 97 | 0.99 coverage) = 0.982; | 0.95 = 0.258; | 0.90 = 0.008 (exact
  binomial). (2), (3), (5) and (6) are deterministic; (4) passes with P = 0.99 if unbiased.
- **GATE-GROW-CONTRAST-01** (Reconciliation across the family; M2 [month 12]). 100 stand types in 20 strata (5 regime
  contrasts × 4 dominant mechanisms: accretion, mortality, response, climate) × 5 types. Statistic: stratum-weighted
  certified-sign share. PASS ≥ 0.88, KILL < 0.75. A stratum below 3/5 is named, and its decisions render Indeterminate
  whatever the pooled result. *Arithmetic:* Beta-binomial over strata (20,000 trials, seed 20261128; DERIVATION).
  Within-stratum ICC ρ = 0 / 0.1 / 0.3: P(PASS | 0.90) = 0.80 / 0.76 / 0.72; P(PASS | 0.80) = 0.025 / 0.046 / 0.091;
  P(KILL | 0.70) = 0.84 / 0.79 / 0.745. ρ comes from a pilot, and the thresholds are restated before first run if ρ >
  0.3.

- **GATE-GROW-HOLDOUT-01 weather epochs.** Daymet V4 R1 is in MVC-0 (T1,
  1 km, 1980–2024; P5B §33.8 and App. E.3), so the index needs no new source.
  - **Index.** For each FIA remeasurement pair, D is the mean, over the calendar years of its remeasurement
    interval, of the county's annual climatic water balance P − PET, summed from daily values. P is Daymet
    `prcp`. PET is Hargreaves (FAO-56 eq. 52): 0.0023·Ra·(T + 17.8)·√(`tmax` − `tmin`) mm/day, T the mean of
    `tmax` and `tmin`. Ra = 0.408·(1440/π)·0.0820·d_r·(ω_s sin φ sin δ + cos φ cos δ sin ω_s) mm/day at latitude
    φ and day J, with d_r = 1 + 0.033 cos(2πJ/365), δ = 0.409 sin(2πJ/365 − 1.39), ω_s = arccos(−tan φ tan δ).
    Sums follow Daymet's 365-day years (31 December dropped in leap years [verify]). Both are aggregated over
    the county's Daymet cells (county-safe support, INV-GROW-8).
  - **Where it is computed.** `fforest-ingest::compile` computes D into the `FiaPairCorpus`; `fit` only reads it.
  - **Breakpoint.** The median of D over the frozen panel's pairs, computed from weather and pair dates only,
    before any growth outcome is read. Epoch 1 is below the median (drier); epoch 2 is at or above it. The pair
    median, not a climatological one, keeps both epochs near half the panel, as per-epoch n_eff ≥ 100 needs.
  - **Gaps.** A pair whose interval runs past the mirrored years has D `unknown`. It is left out of the epoch
    strata, not assigned, and the count is reported.
- **GATE-GROW-SKILL-01.** Three parts, all
  required.
  1. *Diagnostics, reported and never sufficient.* ESS/N and log Bayes factors per untreated axis after the
     time-split update. Moving weight needs 150–1,139 pairs at a 10% member disagreement (X-B2-5 §2).
  2. *Preferred-family claim.* For each candidate on an axis (up to three members and their mixture), compute
     county-cluster paired held-out CRPS and MAE reductions on the frozen, digest-pinned HOLDOUT-01 panel
     against the NULL-01 null and the best single member with calibrated variance inflation. A claim issues only
     if every one-sided 95% lower bound, Holm-corrected across candidates, exceeds 0, which caps the
     family-wise false-claim rate at 0.05 when no candidate beats a comparator.
  3. *Planted cases, run before the real-data run.*
     - (a) Three members with relative 5-year growth biases of +15%, +20% and −25% and equal predictive
       variance, each worse than the null: PASS if at most 9 of 100 replicate panels issue a preferred-family
       claim. At the 0.05 design rate, P(PASS) = 0.972 (exact binomial); fixture: 38 counties × 10 pairs, seed
       20261128.
     - (b) One unbiased member and two biased: the claim issues for the unbiased member in ≥ 80 of 100
       replicates [TARGET; the replicate count is re-sized from the pilot σ, OPEN-GROW-12].
     - (c) Two members, one of them a variance-inflated copy of the other: no preferred-family claim may issue
       against the inflated-single comparator, in ≥ 91 of 100 replicates.
- **GATE-GROW-NULL-01 arithmetic (DERIVATION; X4 §3.7's form).** P(pass | g) = 1 − Φ((0.10 − g)/SE + 1.645)
  and P(kill | g) = Φ((0.10 − g)/SE − 1.645), with SE = σ/√C. At C = 30:
  - σ = 0.2: P(pass) = 0.050, 0.391, 0.863 and 0.993 at true gains g = 10%, 15%, 20% and 25%;
    P(kill | g = 5%) = 0.391.
  - σ = 0.4: P(pass) = 0.050, 0.168, 0.391 and 0.659 at the same gains; P(kill | g = 5%) = 0.168.
  - At a true 15% gain the likely outcome is LIMBO. That disposition is named: Estimated, retried once at the
    next pinned FIADB snapshot, then KILL if PASS has still not been reached.
  - The null is age × site class × origin mean 5-year net cubic growth, recomputed with NVEL R8 from measured
    attributes of the same training cut (ADR-GROW-10; B2 §6.14).
- **KILL-GROW-LIFT (end of M0, after 2 remediation cycles of ORACLE-01).** *Fallback:*
  `FVS-SN-Surrogate@digest`, an action-responsive surrogate fitted offline to FVS-SN subprocess runs, behind
  P4's GATE-GYM-SURR-01, with the lift's ceilings and release limits; M-FIA becomes primary.
- **KILL-GROW-COST.** At M1, trigger if COST-01a's terms put P4 §27.14's W_request (t_score = t_fixed = 0, d = 0.10, M
  = 1,892) above the 27.12 core-h cap: c_rec > 220 ns at c_buck = 2.0 µs (235 ns at d = 0.05). At 300 ns it is 33.5
  core-h, at 100 ns 17.4 (DERIVATION, `planning/repro/p3a_r3_integration.py` §1). At M2, trigger on any
  GATE-GYM-COST-01 overrun. *Fallback:* diameter-class compression (the H-B2-C projection) in confirmation worlds,
  with tree lists at stand tier and for bucking.
- **KILL-GROW-FAMILY (M1; keys on GATE-GROW-SKILL-01).** Fires if no family candidate earns a
  preferred-family claim against the variance-inflated single member on any untreated axis. *Fallback:* one
  member per axis with calibrated variance inflation. Families remain only as §27 misspecification classes,
  labelled "data do not discriminate". ESS/N is not a trigger.
- **KILL-FF-GROWTH (program kill, M1).** Fires on GATE-GROW-NULL-01 KILL, or on LIMBO that fails its single retry.
  *Fallback:* bottom-up individual-tree growth in the M1 gym is demoted to an interval-bounded empirical FIA
  yield-table family (Estimated only); FVS-SN stays as an exploratory sensitivity arm. It takes precedence over
  KILL-GROW-FAMILY.
- **KILL-GROW-CONTRAST (M2; GATE-GROW-CONTRAST-01 < 0.75).** *Fallback:* regime claims render Indeterminate
  unless robust under §27's minimax rule; the product becomes flip-margin decision support.

- **BET-GROW-1** (M0). M-FVS-SN reaches parity with pinned FVS-SN. *Falsifier:* ORACLE-01 fails after 2 cycles →
  KILL-GROW-LIFT.
- **BET-GROW-3** (M1). At least one untreated axis earns a preferred-family claim on FIA time-split data. *Falsifier:*
  SKILL-01 part 2 issues no claim → KILL-GROW-FAMILY.
- **BET-GROW-4** (M1). Reconciliation recovers a planted cruise bias when identifiable and refuses (704) when not.
  *Falsifier:* RECON-01 fails → scale tickets stay descriptive.
- **BET-GROW-5** (M2). Top regime contrasts are certified for ≥ 88% of stand types. *Falsifier:* CONTRAST-01 < 0.75 →
  KILL-GROW-CONTRAST.
- **BET-GROW-6** (M3). FS-2 adds members and cards with no change to `WorldTreeSlab`, `BeliefSpec` or
  `RegimeContrast`. *Falsifier:* A schema migration breaks FS-1 replay digests → schema ADR before FS-2.

### 14.9 OPEN

- **OPEN-GROW-1** (Growth maintainer; M0, BET-REG-1). Quantitative FS-1 treatment-response sources (fertilize N+P,
  herbicide, site prep, genetics, density). *Default:* Elicited bands; dependent contrasts Indeterminate;
  `treatment-response-sensitive` on.
- **OPEN-GROW-2** (Growth maintainer; M3). FS-2 fertilization: ORGANON response not wired in OC/OP; base model
  INW-only (`organon/orgfert.f:6`; `base/ffert.f:117, 128`). *Default:* `Fertilize` on FS-2 renders Indeterminate
  until a card with a coastal Douglas-fir box exists.
- **OPEN-GROW-3** (Growth maintainer with §21; M3). Climate response over 30–60 years. *Default:* No
  climate-conditioned level beyond H_cal; climate only as a misspecification class and flip margin.
- **OPEN-GROW-4** (Growth maintainer; M1). Swapped private FIA plots (E253). *Default:* County-level covariates only
  (INV-GROW-8).
- **OPEN-GROW-5** (Growth maintainer; M0). The FVS-SN board-foot rule. *Default:* Refuse unlabelled `BdFt`
  (INV-GROW-9).
- **OPEN-GROW-6** (Owner; M3). BC data and licences: ground plots, VDYP scope, TIPSY use policy (E259, E283, E286).
  *Default:* VRI is a Derived prior; M-FIA-BC fitted to OGL-BC plots; TIPSY and VDYP only as External Oracle, never
  redistributed.
- **OPEN-GROW-7** (Growth maintainer; M2). EnSRF analogue (`B1…md:274, 412`). *Default:* Not built in phase A;
  particle reweighting only.
- **OPEN-GROW-8** (Growth maintainer with §13; M3). Within-stand spatial structure (retention, cable corridors,
  riparian strips; FS-2). *Default:* Split stands into Landbase sub-units; no distance-dependent model.
- **OPEN-GROW-9** (Growth maintainer; M3). Lidar individual-tree detection. *Default:* Area-based approach only, at
  QL2.
- **OPEN-GROW-10** (Owner with §25; M4). Book-inventory projection policy for depletion (FS-3; §25). *Default:*
  `Projected{P50}` with the distribution reachable; refused as disclosure-grade without a calibration record at the
  reporting horizon (G-DISC). For tax depletion the P50 is the Reg. 1.611-3 quantity estimate, and each later cruise
  enters as a prospective ¶(e) correction (KA-ACCT-2, §25.7), never a restatement.
- **OPEN-GROW-11** (Growth maintainer; M1). Validate or refine ADR-GROW-07's default annual `PartialCycle` law against
  annual or short-interval trial data (X7 E-05). *Default:* ADR-GROW-07's law: compounded annual survival, DG and HTG
  scaled by Δt/5 as FVS-SN does; `partial-cycle-sensitive` on.
- **OPEN-GROW-12** (Growth maintainer; M0). Pilot σ of county-cluster MAE/CRPS reduction for NULL-01 and SKILL-01.
  *Default:* σ = 0.4 assumed (the conservative case above) until the pilot on pre-2015 panels runs.
- **OPEN-GROW-13** (Owner; M0). FVS third-party-component audit (`license.txt:14-20`) and a Linux build receipt (E286
  narrowed). *Default:* FVS used only as an oracle outside every graph; embedded third-party components, NVEL
  included, not lifted (R8 volumes from the clean-room member); no FVS-derived binary redistributed.
- **OPEN-GROW-15** (Growth maintainer with §8; M1). Recovery arithmetic for RECON-01 probe (3) (conversion bias with
  moisture/stem samples). *Default:* Only the refusal half of probe (3) is claimed; scale tickets do not move
  conversion claims.
- **OPEN-GROW-16** (Growth maintainer; M0, COST-01a). Bytes per tree record in the packed `WorldTreeSlab` (27 B by
  design; X7 E-02). *Default:* Memory budgets restated from the COST-01a measurement; 32 B stays the TARGET, and 27 B
  is DERIVATION until measured.
- **OPEN-GROW-17** (Growth maintainer; M0, month 2, with ORACLE-01). Values of M-FVS-SN's validity ceilings (DBH, BA,
  SDI) and joint BA/PBAL release limits, from the member's fitting support (ADR-GROW-11; MOR C072, C073). *Default:*
  The training-cut FIA planted-loblolly support of the pinned snapshot: ceilings at its 99th percentile by species
  group, and release limited to the (ΔBA, ΔPBAL) pairs it contains. Stand-years beyond them are out of box (G-VBOX).

### 14.10 What it does not claim

- No calibrated growth beyond H_cal; 30-year yield is not resolvable inside the program (MOR P02).
- No identified treatment response from FIA: FIA records treatment codes only (X-B2-7).
- No preferred growth family from weight concentration alone (INV-GROW-14).
- No per-tree truth: tree lists are particles of a belief, not an inventory of real trees.
- No FVS endorsement: FVS is a parity oracle, and agreement with it is parity, not validation (E042).
- No disclosure-grade book inventory without a calibration record at the reporting horizon (OPEN-GROW-10).

## 15. Silviculture and regimes

### 15.1 What it owns and decisions served

- **Owns (DESIGN).** The legality and compilation of management regimes: ordered, triggered sequences of site
  prep, planting (density, stock class), herbicide, fertilization, thinning (type, intensity, window), pruning,
  defer or hold, final harvest with a waste policy, regeneration and retention. A regime compiles to one
  `RegimeColumn` per (stand, world draw r), carrying dated events, a production envelope by product and
  season, the obligations it creates, its unpriced cash events (§20 prices them), its successor trigger and its
  terminal state. Crate home: `fforest-market::regime` (§S9). Growth comes only through `StandBeliefRef`
  (§14). Treatment effects come only through response cards (`fforest-growth::cards`).
- **Decisions served.** The regime per stand or stand class; rotation age; whether and when to thin, and how
  hard; planting density and stock; fertilize, herbicide or site prep; defer; regeneration timing. These feed
  §16 (schedule), §26 (prescriptions per stand class in the PlanOfRecord) and §23 (obligations).
- **Base rates.**
  - **REPORT (E207, E208).** The illustrative southern pine regime: final cut at 28 years, 100 green t/ac, a
    20/25/55 pulp/chip-and-saw/sawtimber mix at $8/$18/$28 per ton, giving $2,150/ac gross stumpage.
  - **DERIVATION (fixture, B4 §7.1; the KA home §20 and §27 cite; `planning/repro/p3a_r2_integration.py`).**
    Exact rationals at 5% real, $35/ac/yr carry and $300/ac replant (1.05²⁸ = 3.920129). Two variants.
    - **KA-1a, unthinned** (the gym's KA-1a, §27). LEV = (2,150 − 300 × 1.05²⁸)/(1.05²⁸ − 1) = +$333.53/ac without
      carry, and 333.53 − 35/0.05 = −$366.47/ac with it.
    - **KA-1b, thinned.** B4's fixture adds an age-15 thin of 20 t/ac pulp at $8/t = $160/ac. That adds
      160 × 1.05¹³/(1.05²⁸ − 1) = +$103.32/ac, giving +$436.85/ac without carry and −$263.15/ac with it.
      KA-1b is a cash-line fixture for the value algebra. Its $2,150 final harvest is a stated input that the
      thin does not debit (X3 A7). As a `RegimeColumn` it would be refused (FFOREST-REF-145, ADR-REG-05).
    - **Flip thresholds.** Age-29 gross must exceed 1.05 × 2,150 + 35 + 0.05 × LEV to beat cutting at 28. That
      is $2,279.34/ac under the thinned continuation (LEV −263.15) and $2,274.18/ac under the unthinned one
      (LEV −366.47).
    - **Thin break-even.** A no-thin regime beats the thinned one only if its age-28 gross exceeds the thinned
      regime's final by more than 160 × 1.05¹³ = $301.70/ac, which is $2,451.70/ac against a $2,150 thinned
      final. Because that final is undebited, the threshold is biased toward thinning (X3 A7).
    - **Stumpage table** (DESIGN fixture, so that T* is derivable). G(T) = 2,150 + 125(T − 28) − 6(T − 28)² $/ac
      for T ∈ [16, 40]: G(27) = 2,019, G(29) = 2,269. LEV(T) = (G(T) − 300 × 1.05^T)/(1.05^T − 1) peaks at T* = 28
      in both variants, by $1.66/ac over T = 29 unthinned and $2.86/ac over T = 27 thinned; carry shifts every LEV
      by −$700 and leaves T* alone. With 120 and 3 in place of 125 and 6 the thinned T* moves to 27 by $0.07/ac, so
      T* belongs to the pinned table, never to the $2,150 point alone.
    - These are screening thresholds, not yield predictions.
  - **DERIVATION (P01 §1.4; C040).** Silvicultural response targeting is the one uncalibrated lever
    class: central $3.2/ac/yr, 5.4% of FS-1 net cash.
  - **DIGEST (R6:89, R6:254).** The USFS Research Data Archive holds public-domain growth and field-study
    datasets. PTAEDA4 (the FMRC loblolly plantation model) is not free and is avoided.

### 15.2 Verdicts on method

Verdicts H-B4-A, H-B2-A and H-B2-C: Appendix A.2.

### 15.3 Decisions

- **ADR-REG-01: A regime is a compiled contingent prescription.** `RegimeSpec` (actions, triggers, windows, rule
  edition, terminal spec) compiles to a `RegimeColumn` per (stand, r) by running the spec through the growth kernel
  under the stand's `BeliefSpec`. Triggers read only actor-accessible observations at availability time, simulated in
  compile by the source's operator (INV-REG-8). A regime is expressible as a fragment of the §27 policy IR, so a
  policy that contains it stays replayable and hashable. *Why:* the gym scores frozen contingent policies, so a regime
  must be a fragment it can replay and hash. A trigger that read truth would leak sealed state (INV-P1). *Rejected:*
  FVS keyword files, which cannot state observation vintages; whole-stand yield tables as regime state (H-B2-C), which
  lose the stem-level removals thinning acts on.
- **ADR-REG-02: Legality before economics.** The compiler rejects an illegal sequence before any cash line exists.
  Legality covers monotone action order, feasible age and prior state, required regeneration within the rule-edition
  window, and validity-box coverage for the members used. The regime emits the obligations it creates (reforestation,
  BC free-growing) for §23 and §16 as constraints, never as costs alone. *Why:* an illegal sequence has no lawful
  value. Pricing it first could let it outrank a legal one before §16 checks it (INV-P6). *Rejected:* obligations as
  penalty costs, which let a plan buy a breach.
- **ADR-REG-03: Regimes are compared by paired contrasts.** Comparison uses ADR-GROW-04 in a declared currency. Cash
  and LEV currencies enter through ADR-GROW-13's `ContrastEvaluator<Money>`. Carbon currencies come from
  `fforest-carbon` at M3. Rotation and
  thinning choices are reported as flip thresholds plus a certified or indeterminate verdict, never as a bare T*.
  Deterministic Faustmann T* is a baseline (§27) and a known answer (KA-1a: 28 years on §15.1's stumpage table).
  *Why:* the sign of the snt01 thinning gain depends on the mortality flux (k* = 0.452), so a bare optimum can have
  the wrong sign. Minimax choices depend on the slate (§26), and flip thresholds name the input that would change the
  answer. *Rejected:* rotation age as a point optimum, which hides that T* moves with the table (§15.1); stand-wise
  Faustmann with fixed stumpage as the scheduler, wrong once a row binds (H-B4-A; ADR-SCHED-01).
- **ADR-REG-04: Treatment effects only through response cards.** A treatment with no card for the stand type is
  refused, never simulated as zero effect. Until a named human enters an Elicited band, the card is an `Assumed` band,
  Sim only and labelled. A card is `Elicited` only when a named human enters it under a registered protocol as an
  `ElicitationRecord` (FMT-ELICIT-1, §15.4; P4 §29.4 enforces it): each expert's 5th–95th percentile relative response
  at a stated age and dose, the band their hull. An agent's draft stays a quarantined Assertion (P4 §28.12). A
  trial-calibrated card needs a source, a validity box and a held-out Intensive-Trial stratum (B5 A3). *Why:* FIA
  cannot identify responses (X-B2-7), so a band must come from trials or named experts. A silent zero is a claim, and
  an agent-set band would let the actor choose the response its policy is scored on. *Rejected:* the FVS-SN plantation
  dummy as a response (a planted exploit for GATE-GYM-FAM-01 only); agent-proposed Elicited cards; a pooled-mean band,
  which hides the expert disagreement the hull keeps.
- **ADR-REG-05: Lawful hold, defer and waste arcs always exist.** Every regime set offered to scheduling includes a
  lawful hold or defer column, and every harvest action declares a waste policy (cut-to-waste or declared waste for
  tops). A thinned regime's final yield comes from the kernel after the removals debit the records, never from an
  undebited fixture yield. *Why:* a missing arc made the FS-1 142,000 t shortfall look like a property of the plan (X3
  A3). With hold always present, no schedule is infeasible for want of a column. *Rejected:* undebited fixture yields
  in columns (145), which count a thin's volume twice.
- **ADR-REG-06: Value algebra stays in §20.** The regime emits unpriced cash events and terminal state; LEV and
  continuation are §20's. Every known answer states whether annual carry is included, and whether a thin is in the
  cash lines (values: §15.1). *Why:* a negative LEV that seems to refute Faustmann is a carry artefact. An unstated
  thin is a $103.32/ac discrepancy between two correct numbers. *Rejected:* LEV computed inside `regime`, a second
  value algebra beside §20's.
- **ADR-REG-07: Regime search is legal first, paired and held out.** `fforest forest regime search` expands a
  `RegimeGrammar` (≤ 4,096 specs, else 139) and drops illegal specs, counted by family (INV-REG-1). Legal specs are
  ranked by paired advantage over the incumbent on common draws (INV-GROW-3): 16 draws keep ¼, 32 keep ½, then 64,
  ties to the lower spec id. The top 8 re-run on a holdout set (seed root BLAKE3(seed_root, "holdout")) that gives
  every reported value; specs not Holm-below the winner (one-sided 95%) go to §16 as near-tie columns. *Why:* finding
  the regime is the owner's largest lever, and density, thinning, treatments and price-band timing interact. The best
  of many noisy estimates is inflated: of 256 equal specs at $50/ac per-draw SD, the in-sample winner shows +$17.28/ac
  and its holdout +$0.06 (DERIVATION, `planning/repro/p3a_r3_integration.py` §5; GATE-REG-SEARCH-01). *Rejected:*
  continuous optimizers (triggers are discrete, and each probe needs a legality receipt); the in-sample winner (the
  optimizer's curse); one column per stand to §16, which forces a worse repair when a row binds.

### 15.4 Types and interfaces (DESIGN)

```rust
// fforest-market::regime (M0). Consumes fforest-growth through StandBeliefRef; never touches truth.
// Names no §19–§20 type: evaluators and continuation arrive as ids or digests, so `value` reads regime, not back.
pub enum Action {
    SitePrep { kind: SitePrepKind }, Plant { tpa: u16, stock: StockClass }, Herbicide { kind: HerbicideKind },
    Fertilize { n_lb_ac: u16, p_lb_ac: u16 }, Thin { kind: ThinKind, target: ThinTarget, window: AgeWindow },
    Prune { lift_ft: u8 }, Defer { until: Trigger }, FinalHarvest { window: AgeWindow, waste: WastePolicy },
    Regenerate { method: RegenMethod, within_d: u32 }, Retain { share_permille: u16, kind: RetentionKind },
}
pub enum Trigger { Age(u16), Date(ForestTime),
    Observed { quantity: QuantityId, op: Cmp, at: Qty, source: ObsSource, max_vintage_d: u32 },
    PriceBand { series: SeriesId, band: Interval } /* §19 observations only */ }
pub struct RegimeSpec { pub id: RegimeId, pub steps: Vec<(Trigger, Action)>, pub edition: RuleEditionId,
                        pub currency: RegimeCurrency, pub continuation: Digest32 /* §20 ContinuationSpec */ }
pub enum RegimeCurrency { Physical(PhysicalCurrency),                 // passed through to growth
    Evaluated { evaluator: EvaluatorId } }  // cash and LEV built by §20 (carry in its spec, 147); carbon from M3
pub struct RegimeColumn {
    pub stand: StandId, pub regime: RegimeId, pub belief: StandBeliefRef, pub r: RealizationIdx,
    pub events: Vec<RegimeEvent>,            // dated actions actually triggered in this draw
    pub openings: Vec<OpeningEvent>,         // for green-up and max-opening rows (§16)
    pub envelope: ProductEnvelopeRef,        // removals by product x season, paired on r
    pub obligations: Vec<ObligationRef>,     // to §23 and §16 as constraints
    pub cash: Vec<CashEvent>,                // unpriced; §20 prices each into a CashflowLine
    pub successor: SuccessorTrigger, pub terminal_state: StandSliceRef,    // slab slice + StandMeta digest
    pub validity: ValidityReport, pub legality: LegalityReceipt }
pub struct CashEvent { pub at: ForestTime, pub item: CashItem, pub qty: Qty }
pub enum CashItem { Removal { product: ProductClass }, Treatment(TreatmentKind), Measurement(MeasurementId),
                    Obligation(ObligationRef), Carry }
pub struct RegimeComparison { pub a: RegimeId, pub b: RegimeId, pub contrast: RegimeContrastRef,
    pub cash_delta: ClaimRef, pub flips: Vec<FlipThreshold>, pub verdict: ContrastVerdict }
pub enum ContrastVerdict { Certified { sign: Sign }, Indeterminate { margins: Vec<FlipMargin> } }
pub enum FlipQuantity { AgeGross, MortalityK, ResponseBand }                       // `regime flip` (§15.7)
// Search: AgeGross in closed form (§15.1); MortalityK by 40-step bisection on k ∈ [0.1, 10] for a sign change of
// the paired mean; ResponseBand at both band ends. No sign change in range: "> 10" or "< 0.1".
pub struct FlipThreshold { pub quantity: FlipQuantity, pub value: ClaimRef, pub basis: Digest32 }
pub struct LegalityReceipt { pub spec: RegimeId, pub edition: RuleEditionId, pub checks: Digest32 }
pub struct ElicitationRecord { pub protocol: RuleId, pub elicitor: Principal, pub at: ForestTime,  // FMT-ELICIT-1
    pub treatment: TreatmentKind, pub age_y: u16, pub dose: Option<Qty>,     // Principal::Human only (P2 §12.4)
    pub intervals: Vec<(Principal, f32, f32)> }   // each expert's 5th–95th % relative response; band = hull
pub struct RegimeGrammar { pub base: RegimeSpec, pub incumbent: RegimeId,
    pub options: Vec<(u8, Vec<Option<(Trigger, Action)>>)> }   // per base step; None drops it; specs = product
pub struct RegimeSearchReport { pub legal: u32, pub illegal: Vec<(u16, u32)> /* code, count */,
    pub holdout: RealizationSetId, pub winner: RegimeComparison, pub near_ties: Vec<RegimeId>,
    pub selection_gap: Money }    // in-sample minus holdout
```

| FS-1 treatment | Card lineage at M0 | FIA identifies it? | FS-2 status |
|---|---|---|---|
| Site prep, herbicide | Elicited band; trial cards when sourced (BET-REG-1) | No (codes only) | Elicited |
| Fertilize N+P | Elicited band; trial cards when sourced | No | Indeterminate (OPEN-GROW-2) |
| Genetics (stock class) | Elicited band (OPEN-REG-1) | No | Elicited |
| Planting density | FVS-SN dummy is a planted exploit only; Elicited band | No | Elicited |
| Thin, prune | Kernel removals plus response card for release | Untreated growth only | Kernel plus card |

- **Persisted.** `RegimeSpec`, `RegimeColumn` digests and `LegalityReceipt` (FMT-REGIME-1). Columns are
  projections of (spec, belief, r) and regenerate bit-for-bit like tree lists.
- **Interface to §16.** Per stand, a set of `RegimeColumn` references that always includes the hold or defer
  column, with opening events, envelopes paired on r, and obligations as rows.

### 15.5 Invariants and guards

- **INV-REG-1 Legality first.** A `LegalityReceipt` precedes any cash line. An illegal column never reaches §16
  or §20.
- **INV-REG-2 Observable triggers.** A trigger reads only actor-accessible observations at availability time.
  A trigger on truth or on an unobserved quantity is refused; in the gym it counts as a sealed-truth access
  attempt (§27).
- **INV-REG-8 Simulated observations.** In compile, an `Observed` trigger reads an observation simulated from the
  draw's state by its source's `ObservationOperator` (Philox key: column, step, epoch), at the source's cadence
  and `max_vintage_d`, and its cost enters as a `CashEvent`; reading the state itself is a free perfect cruise.
- **INV-REG-3 Lawful exits.** ADR-REG-05's hold or defer column and waste policy are always present (144).
- **INV-REG-4 Debited yield.** Final yields come from the kernel after earlier removals (145).
- **INV-REG-5 No silent zero.** A treatment with no applicable response card is refused (143).
- **INV-REG-6 Obligations are constraints.** Never only costs (ADR-REG-02; INV-P6).
- **INV-REG-7 Inherited verdicts.** A comparison inherits its contrast's certification. Cash deltas of an
  Indeterminate contrast carry flip margins and are never ranked as certain.
- **G-VBOX applies.** A regime whose stand-years leave validity boxes reports the out-of-box share; value
  from those years is excluded from qualification (§14.5; IW-06). Uneven-aged regimes have no box yet (OPEN-REG-2).

### 15.6 Refusals (FFOREST-REF-139…147)

- **FFOREST-REF-139** GrammarTooLarge (exit 2). A `RegimeGrammar` over 4,096 specs → split it, or fix the options the
  card does not drive.
- **FFOREST-REF-140** IllegalActionSequence (exit 3). Non-monotone order, infeasible age or prior state, harvest
  before establishment → reorder, or widen the window.
- **FFOREST-REF-141** RegenerationOmitted (exit 3). Required regeneration not scheduled within the rule-edition window
  (rule texts: OPEN-REG-3) → add `Regenerate` within the window.
- **FFOREST-REF-142** TriggerUnobservable (exit 3). Trigger reads truth, or a quantity with no observation operator →
  trigger on a measured quantity with a maximum vintage.
- **FFOREST-REF-143** NoResponseCard (exit 3). Treatment lacks a card for the stand type or box → drop the action, or
  draft a quarantined Assertion for a named human to elicit (requires_input: growth maintainer; ADR-REG-04).
- **FFOREST-REF-144** MissingHoldColumn (exit 3). Regime set without a lawful hold/defer column or a waste policy →
  add the hold column; declare the waste policy.
- **FFOREST-REF-145** UndebitedYield (exit 3). Column yield not produced by the kernel after removals → recompile
  through the kernel.
- **FFOREST-REF-146** RuleEditionUnknown (exit 3). Regime or schedule cites a rule edition not in the registry → use a
  declared synthetic edition in Sim (Assumed), or register the edition (requires_input: §23 owner).
- **FFOREST-REF-147** CarryUnstated (exit 2). Known answer or LEV request without the carry flag → pass
  `--carry included|excluded`.

### 15.7 Verbs and agent ergonomics

- **`fforest forest regime check`** (M0). `--spec <regime.toml>` → legality receipt only, no cash.
- **`fforest forest regime compile`** (M0). `--spec <regime.toml> --stand <id>|--class <c> --cut <id>` →
  `RegimeColumn`s per r, validity report.
- **`fforest forest regime compare`** (M1).
  `--stand <id> --a <regime> --b <regime> --currency ... --prices <scenario>` → `RegimeComparison`: contrast, cash
  delta, flips, verdict.
- **`fforest forest regime search`** (M1).
  `--grammar <g.toml> --stand <id>|--class <c> --cut <id> --currency ... --prices <scenario>` plus §29 async job flags
  → `RegimeSearchReport` (ADR-REG-07). A 4,096-spec grammar is 98,816 spec-draws with draws reused across rounds,
  about 119 core-s per stand at §14.4's planning values (DERIVATION, `planning/repro/p3a_r3_integration.py` §6).
- **`fforest forest regime flip`** (M1). `--stand <id> --regime <id> --quantity age-gross|mortality-k|response-band` →
  flip thresholds with basis.
- **`fforest forest regime treatments`** (M0). `--stand-type <t>` → cards available: lineage, band, box, source.
- **`fforest forest regime explain`** (M0). `<column-id>` → triggers fired, observations read, cards used, obligations
  created.

- **What the agent sees.** `legality`, `validity{out_share}`, `verdict`, `flips`, `obligations` and
  `next_actions`. For example, after FFOREST-REF-143: "no FertilizeNP card for site class III planted loblolly →
  `fforest forest regime treatments --stand-type <t>` lists the cards that exist; otherwise draft one as a quarantined
  Assertion for a named human to elicit, or remove the action". The command is a registered verb; the rest is a
  hint (P4 §29.7).
- **May.** Author, check, compile, compare and explain regimes in Sim, Replay and Shadow; draft cards as
  quarantined Assertions (ADR-REG-04).
- **May not.** Edit cards or rule editions; trigger on truth; change the currency or the slate after seeing
  results (G-DEC-SLATE, §26). In Real, a regime change is a PlanOfRecord line (§26, §28), never a direct act.

### 15.8 Gates and kills

- **GATE-REG-KA-01 (Known answer, M1; with GATE-GYM-KA-01).** It is M1 because it needs both the growth kernel
  (§14) and the value layer (§20). In exact rational arithmetic:
  - Faustmann T* = 28 on §15.1's stumpage table in both variants, with both margins ($1.66 and $2.86/ac).
  - Every §15.1 value to the cent: the four LEVs (KA-1a and KA-1b, with and without carry) and three thresholds.
  - A request without the carry flag refused with FFOREST-REF-147.
  - A `RegimeColumn` that carries KA-1b's undebited final yield refused with FFOREST-REF-145.
  - Deterministic; 100% required. The cash identities are shared with GATE-VAL-01 (§20).
- **GATE-REG-SEARCH-01 (Known answer, M1).** (1) Ages 16–40 on §15.1's unthinned table give T* = 28 by $1.66/ac. (2)
  256 equal specs at $50/ac noise, 200 replicates: mean holdout winner advantage within ±2.576 SE of 0, and all top 8
  near-ties in ≥ 90% (186/200, `planning/repro/p3a_r3_integration.py` §5); P = 0.99 if unbiased. (3) An uncarded
  treatment counts 143 per spec; 4,097 specs refuse FFOREST-REF-139. (1) and (3) are deterministic.
- **GATE-REG-LEGAL-01 (Known answer, M1).** 60 hand-authored regime specs taken from rule text: 30 legal and 30
  illegal across six families (order, age, regeneration window, missing hold or waste, trigger observability,
  missing card). Each carries a hand-authored expected disposition, independent of the compiler's encoding of
  the rule (X3 A6). PASS: 60/60, each illegal spec returning its family's code (140 order or age, 141, 144, 142,
  143). At 0/60 misdispositions, the one-sided 95% upper bound on the misdisposition
  rate is 1 − 0.05^(1/60) = 4.9%.
- **KILL-REG-LEGAL.** Any misdisposition in a family at GATE-REG-LEGAL-01 → the compiler is disabled for that
  family. Only regimes from a frozen, reviewed library run there until the family re-passes.
- **BET-REG-1 (end of M0, month 3).** At least 3 of FS-1's 5 treatment responses (fertilize N+P, herbicide,
  site prep, genetics, planting density) have a citable public quantitative source with a validity box. That
  includes at least two USFS RDA long-term loblolly spacing, thinning or fertilization datasets as a held-out
  Intensive-Trial stratum (B5 A3; R6:89 [DIGEST]). *Falsifier:* fewer than 3. *Consequence:* those treatments
  stay Elicited bands, their contrasts render Indeterminate, and §27 runs them only as `TreatmentResponse`
  misspecification classes. Contrasts on them also fall under KILL-GROW-CONTRAST (§14.8).

### 15.9 OPEN

- **OPEN-REG-1** (Growth maintainer; M1). Public quantitative source for genetic-gain (stock-class) responses.
  *Default:* Elicited band; dependent contrasts Indeterminate.
- **OPEN-REG-2** (Growth maintainer; M3). Uneven-aged and natural-regeneration regimes outside the wedge. *Default:*
  Refused (FFOREST-REF-700) until a member with an uneven-aged box exists.
- **OPEN-REG-3** (Owner with §23; M3, FS-2). Regeneration-obligation rule texts (state BMPs, BC free-growing).
  *Default:* Most restrictive declared window; unknown jurisdiction → FFOREST-REF-146.

### 15.10 What it does not claim

- No calibrated treatment response: cards are Elicited or Transferred until trial-calibrated.
- No optimal rotation age: flip thresholds are conditional on stated prices, carry and continuation.
- No legal compliance: regimes emit obligations, and compliance is never asserted (INV-P6).
- No prescription for Real operations outside PlanOfRecord authority (§28).

## 16. Harvest scheduling and the PlanCertificate

### 16.1 What it owns and decisions served

- **Owns (DESIGN).** Assignment of regime columns to land units over the horizon, subject to shared rows
  (green-up, maximum opening, capacity envelopes, budgets, authorized limits, even-flow); the independent row
  checker; the separability certificate; the solver posture; the `PlanCertificate` receipt; and the
  sustained-yield claim §25.3 reads. Crate
  `fforest-schedule` from M2. Before that, `fforest-market::regime::{slate, rows}` holds the stand-wise ranker,
  the exact small enumerator and the checker (spine §S9). The two-tier split, slate rule and
  DecisionCard are §26's (ADR-DEC-02, ADR-DEC-03, G-DEC-SLATE); haul and mill rows are §17's (GATE-WOOD-02).
- **Decisions served.** Which units are cut, thinned or planted, and when; even-flow; green-up and opening
  compliance as constraints; capacity use; the strategic-tier plan offered to DecisionCards (§26) and ratified
  into a PlanOfRecord (§28).
- **Base rates.**
  - **FACT (B4 §3.1; reproduced byte-identical with SciPy 1.18.1, X3 L01).** Three mutually adjacent blocks
    worth 100 each: pairwise LP 150 against MIP 100 (50% above the integer optimum); a clique row closes it.
    Two-period green-up: LP 172.5 against exact 105 (64% above).
  - **FACT (B4 §3.1; X3 upheld).** In the 30-year, 1,000-block fixture, 70 blocks take a second final cut.
    Mining precedence is "same period or earlier", with one removal (`fmine-optimize/CONTRACT.md:21-22`). It
    cannot express a regeneration lag or green-up packing.
  - **FACT (X3 L07, A5).** Published `fsci-opt =0.5.1`'s `MilpResult` has no bound or gap field. The
    global bound arrived in commit `66d59a2ee`
    (2026-11-23), which no tag contains. Each refactor rebuilds a dense m×m basis (`linprog.rs:769-781`), and
    branch-and-bound nodes cold-solve (`lib.rs:1872-1883`).
  - **DERIVATION (X3 P5, extended).** m = blocks + 90 capacity rows + k × adjacent pairs, the basis is 8m² bytes,
    and an LU refactor is (2/3)m³ flops:
    - 25 × 40 grid (1,000 blocks, 1,935 rook pairs), k = 1, 4, 8: m = 3,025, 8,830, 16,570; basis 0.07, 0.58,
      2.05 GiB; LU 0.02, 0.46, 3.03 TFLOP.
    - 10 × 25 grid (250 blocks, 465 pairs): m = 805, 2,200, 4,060; basis 0.005, 0.036, 0.123 GiB; LU at most
      0.045 TFLOP.
  - **DERIVATION (X3 §0 item 4).** Years 1–2 hold 9.0% of FS-1 normal operating PV, and years 1–5 hold 21.0%.
    The strategic tier carries the rest.
  - **DERIVATION (X3:149).** The wedge (10–25k ac) cuts about 40–110k t/yr from E207 inputs. At that scale shared
    rows are often slack [HYPOTHESIS, BET-SCHED-1].

### 16.2 Verdicts on method

Verdicts H-B4-A…E: Appendix A.2.

### 16.3 Decisions

- **ADR-SCHED-01: Certified default first.** Rank each unit independently: its best lawful column at fixed prices in
  the declared currency. Then run the shared-row checker over the combined plan. If every shared row holds, the plan
  is jointly optimal at those prices: the joint problem is the independent problem plus shared rows, and adding
  constraints cannot raise a maximum. That needs an objective summed over units: the expectation over r is one, but
  max regret and CVaR are not, so under them the certificate is void unless one column is best for its unit in every
  scenario (regret 0). The certificate records `SeparabilityCertificate` (G-SEP-1). If any row binds or fails,
  escalate to the exact small model or decomposed search. The certificate is void when prices respond (C′ worlds) or
  when one unit's column depends on another's state. *Why:* it is exact, cheap and often sufficient at wedge scale
  (X3:149). When a shared row binds, the checker names it, so escalation is targeted. *Rejected:* independent ranking
  as a universal scheduler (H-B4-A), wrong once a row binds; a joint twin with an endogenous market (H-B4-C), not
  calibratable, so its responses enter only as C′ world conditions.
- **ADR-SCHED-02: Model I with hard legal rows.** One full-horizon column per unit, `Σ_k x[s,k] = 1`, with the
  hold column always present.
  - Pairwise exclusion `h[s,t] + h[u,k] ≤ 1` applies only where the rule edition declares pairwise overlap.
  - Maximum opening area is checked on connected open components. They include pre-horizon `OpeningRecord`s,
    units opened in earlier periods, and `ExternalOpening` units where the rule edition counts them. Only the
    `OpeningKind`s the edition counts are included, and an inferred kind under a harvest-only edition blocks the
    unit (INV-LB-10).
  - Opening rows are connected-component cuts: for each period t and each minimal connected set C over the
    edition's area limit, Σ_{s∈C} open[s,t] ≤ |C| − 1 − p, where open[s,t] sums the x[s,k] whose column cuts s in
    the green-up window ending at t, and p counts C's fixed open members (pre-horizon or counted external
    openings), which carry no x. The checker adds cuts lazily from the incumbent's over-limit components; none
    cuts off a legal plan.
  - Clique rows are added only where all pairs really are incompatible. Unknown topology blocks the unit
    (INV-LB-7).
  - Legal rows are never softened. Cash-flow targets may carry priced, disclosed slack.
  - Model II (area flow along action, time and age arcs) waits for a measured need (OPEN-SCHED-3).
  - *Why:* pairwise exclusion and maximum opening area have different semantics, so one row type cannot express both.
    Pairwise LPs sit 50–64% above the integer optimum (B4 §3.1). *Rejected:* mining PCPSP with renamed blocks
    (H-B4-B), whose "same period or earlier" precedence cannot express a regeneration lag; Model II first, with no
    measured need (OPEN-SCHED-3); pairwise-only rows, for the gap above.
- **ADR-SCHED-03: Solver posture.**
  - `fsci-opt =0.5.1` (Consume) is for small instances only: ≤ 250 blocks while GATE-SCHED-SOLVE-01 is
    pending, and ≤ 50 blocks for unit and oracle checks if KILL-SCHED-SOLVE fires.
  - Forestry computes its own upper bound in exact rationals (`RationalDualCheck`). For max cᵀx with rows Ax ≤ b (y ≥
    0; a ≥ row is negated first) or Ax = b (y free) and 0 ≤ x ≤ u, U = bᵀy + Σ_j u_j·max(0, c_j − a_jᵀy) ≥ the optimum
    for any such y, since cᵀx = yᵀAx + (c − Aᵀy)ᵀx on every feasible x. The solver's dual, rounded to rationals and
    clipped to sign, is only a starting y: a bad dual loosens U but cannot invalidate it. A solver status without a
    verified bound never earns an optimality label.
  - Above 250 units, or after KILL-SCHED-SOLVE, a tile-Lagrangian bound (§16.8) may also be Verified. Tiny instances
    are solved by exact enumeration. HiGHS runs only in the lab lane, under Oracle posture.
  - UA-FSCI-1 (§34.4) is the upstream ask. The pin moves to a
    tag containing `66d59a2ee` only after one exists and passes the §30 pin policy (OPEN-SCHED-1).
  - *Why:* the published pin has no bound field, so its status cannot support an optimality label. Its dense basis
    breaks a 2 GiB cap at 1,000 blocks (X3 A5), and an exact-rational bound stays valid whatever dual the solver
    returns. *Rejected:* HiGHS at runtime, a C++ dependency against the suite convention (E034); the 1,000-block
    month-6 gate, whose basis reaches 2.05 GiB (§16.1); pinning untagged HEAD, which no release has vetted.
- **ADR-SCHED-04: The checker is the only source of feasibility.** An independent checker reads the immutable original
  rows and recomputes every row from the plan. It derives connected components from Landbase adjacency and opening
  history, and sums capacity in integer units. *Why:* a solver can report an infeasible point as optimal. The
  shared-interpretation risk needs a second reader of the same rules (X3 A6). *Rejected:* trusting solver status
  (155), the error the checker exists to catch.
- **ADR-SCHED-05: The PlanCertificate is a receipt over a PolicyArtifact digest.** It records feasibility, bounds,
  gap, coverage and omissions, and sits in P3B §26.3's one digest chain: PolicyArtifact → PlanCertificate →
  DecisionCard → PlanOfRecord (ADR-DEC-01). It confers no calibration, rights or release authority (INV-P3). Real
  effects release only against signed plan lines. *Why:* one chain lets every stale input stale its descendants. A
  receipt with no authority cannot release an effect by being certified. *Rejected:* three lifecycle names for one
  object, which made audit impossible (X3 §4).
- **ADR-SCHED-06: The strategic tier is scenario-conditioned and nonanticipative.** Scenario families are frozen
  before ranking, and decisions are equal across histories indistinguishable at decision time. Growth (r), prices and
  hazards join on one realization index. Without a registered joint law, only max regret and scenario-specific flips
  are shown, never probabilities (B4 §4; OPEN-SCHED-2). *Why:* a plan that differs across histories not yet
  distinguishable uses future information. Frozen families stop scenarios being picked after results are seen, and
  without a joint law there is no probability to weight by. *Rejected:* a separate decomposition design (H-B4-D),
  which duplicated §16.8's bounds; the contingent envelope (H-B4-E) before GATE-DEC-01 shows recourse is scorable;
  weights without a joint law, an unregistered belief shown as a probability.

### 16.4 Types and interfaces (DESIGN)

```rust
// fforest-market::regime::{slate, rows} (M0-M1) -> fforest-schedule (M2); same CONTRACT both sides. Names no §20
// or §26 type: §20 prices the objective, §26 maps CardTier to ScheduleTier (regime < schedule < value).
pub struct ScheduleProblem { pub landbase: LandbaseId, pub cut: EvidenceCutId, pub set: RealizationSetId,
    pub columns: Vec<(UnitId, Vec<UnitColumnRef>)>,  // hold/defer always present (INV-REG-3)
    pub rows: Vec<SharedRow>, pub editions: Vec<RuleEditionId>, pub scenarios: ScenarioFamilyRef,
    pub objective: ObjectiveSpec, pub tier: ScheduleTier }
pub enum ScheduleTier { QuoteHorizon { until: ForestTime } /* priced on quotes */, Strategic /* on scenarios */ }
pub struct ObjectiveSpec { pub coef: Vec<(UnitColumnRef, Vec<Money>)> /* by r */, pub rule: ObjectiveRule,
                           pub basis: Digest32 /* §20 deck, carry, continuation */ }
pub enum ObjectiveRule { ExpectedOverR, MaxRegret, Cvar { alpha: Ratio } }   // only ExpectedOverR is separable
pub enum SharedRow { GreenUpPair { a: UnitId, b: UnitId, window_y: u16, edition: RuleEditionId },
    MaxOpening { limit: Qty, window_y: u16, edition: RuleEditionId },   // checked on connected components
    Capacity { resource: ResourceId, season: SeasonMask, limit: Qty },  // harvest, crew, road, gate
    EvenFlow { product: ProductClass, band: Interval }, Budget { line: BudgetLineId, limit: Money },
    Authorized { limit: LimitRef } /* §28 */ }
pub struct SeparabilityCertificate { pub rows_checked: u32, pub binding: Vec<RowId>, pub prices: PriceBasis,
    pub rule: ObjectiveRule, pub dominance: bool, pub void_if: Vec<VoidCondition> }
pub enum VoidCondition { ResponsiveMarket, CrossUnitState, NonSeparableObjective }
pub struct UnitColumn { pub unit: UnitId, pub regime: RegimeId, pub stands: Vec<RegimeColumnRef>,
                        pub openings: Vec<OpeningEvent> }   // INV-SCHED-9
pub struct PlanCertificate { pub policy: PolicyDigest, pub problem: Digest32, pub landbase: LandbaseId,
    pub belief: Digest32, pub editions: Vec<RuleEditionId>, pub quotes: Option<Digest32>,
    pub reservations: Option<Digest32>, pub solver: SolverReceipt, pub feasible: RowCheckReceipt,
    pub objective: ObjectiveBreakdown, pub bound: BoundReceipt, pub gap: Option<Ratio>,
    pub separability: Option<SeparabilityCertificate>, pub coverage: ScenarioCoverage,
    pub forecast_error: ClaimRef, pub calibration: CalibrationFlag, pub omissions: Vec<Omission>,
    pub recourse: Vec<RecourseRef>, pub refusals: Vec<RefusalRef>, pub supersedes: Option<Digest32>,
    pub shadow: Vec<(RowId, Money)> }   // bound's dual on binding non-legal rows: one more unit adds ≤ y + gap
pub enum BoundReceipt { Verified { u: Money, method: BoundMethod, scope: BoundScope },
                        Absent { reason: BoundAbsent } }
pub enum BoundScope { FullRelaxation, RestrictedSlate { slate: Digest32 } }   // never conflated
pub struct RowId(pub u32); pub struct ResourceId(pub u32); pub struct BudgetLineId(pub u32);
pub struct LimitRef { pub mandate: Digest32, pub line: u32 }   // §28
pub enum PriceBasis { Fixed { deck: Digest32 }, QuoteBook { snapshot: Digest32 } }   // QuoteBook: §17
pub enum Backend { ExactEnumeration, FsciMilp, RelaxAndRepair, HighsLab }
pub struct PinRef { pub krate: String, pub version: String, pub commit: Option<String> }
pub enum SolverStatus { Optimal, Feasible, Infeasible, TimeCap, MemCap, NodeCap, Error(String) }
pub enum BoundAbsent { AboveQualifiedScale, SolverNoBound, DualCheckFailed, TileUnbounded, TimeCap }
pub struct ScenarioCoverage { pub family: ScenarioFamilyRef, pub draws: u16, pub covered: u16 }
pub enum Omission { Unit(UnitId, RefusalRef), Row(RowId, RefusalRef) }
pub struct ObjectiveBreakdown { pub total: Money, pub by_unit: Digest32, pub by_r: Digest32, pub slack: Money }
pub enum BoundMethod { ExactEnumeration, RationalDualCheck,                  // oracle parity: tests only
    LagrangianTiles { tiles: u32, multipliers: Digest32 } }       // > 250 units, or after KILL-SCHED-SOLVE
pub struct SolverReceipt { pub backend: Backend, pub pin: PinRef, pub status: SolverStatus, pub nodes: u64,
                           pub wall_ms: u64, pub peak_bytes: u64 }
pub struct RowCheckReceipt { pub plan: PolicyDigest, pub rows: u32, pub violated: Vec<RowId>, pub checker: Digest32 }
// Sustained yield (§25.3): the largest even flow h with a checked plan (harvest ≥ h every year and draw, ending
// inventory ≥ opening, every legal row); hi = verified bound on max h, lo = best of 20 bisection probes on [0, hi].
pub struct SustainedYieldClaim { pub problem: Digest32, pub product: Option<ProductClass>, pub lo: Qty,
    pub hi: Qty, pub per_draw: [Qty; 3] /* P10, P50, P90 */, pub plan: Digest32 }   // capacity, not a forecast
```

- **Persisted.** `ScheduleProblem`, `PlanCertificate` and `RowCheckReceipt` (FMT-PLANCERT-1), append-only. A
  change in Landbase, evidence cut, rule edition, quote snapshot or reservation snapshot supersedes the
  certificate and stales everything downstream in the chain (ADR-DEC-01).

### 16.5 Invariants and guards

- **INV-SCHED-1 Checker authority.** Feasibility comes only from the row checker over immutable original rows,
  never from solver status.
- **INV-SCHED-2 Bound scope.** No optimality label without a verified bound, and the label names its scope
  (full relaxation or restricted slate) and its `BoundMethod`. A Lagrangian bound is verified only under the
  §16.8 rule.
- **INV-SCHED-3 Hard legal rows.** Legal rows carry no penalty or slack (INV-P6; G-OBL-3). Only declared cash
  targets may carry disclosed slack.
- **INV-SCHED-4 Unknown blocks.** INV-LB-7 holds for every row that reads
  topology, opening history or terrain.
- **INV-SCHED-5 Nonanticipativity.** Decisions are equal across histories indistinguishable at decision time.
  The checker groups the draws at each decision time t by the digest of the observations visible at t
  (ADR-REG-01; ScenarioIndex keys up to t). Each group must carry one action per unit; otherwise it is 154.
- **INV-SCHED-6 One index.** Scenario evaluation joins growth, prices and hazards on the shared realization
  index (ADR-GROW-03; §21).
- **INV-SCHED-7 Separability voids.** The separability certificate is never emitted in C′ worlds, under
  cross-unit state dependence, or under `MaxRegret` or `Cvar` without scenario dominance. "Jointly optimal"
  (G-SEP-1, §17.10) therefore needs a passing every-draw checker receipt (INV-SCHED-8) at stated fixed prices,
  an `ExpectedOverR` rule or scenario dominance, and no `VoidCondition`.
- **INV-SCHED-8 Every-draw rows.** Every row but a declared cash target holds in every draw r and scenario;
  legal on average but not in one draw is 148, naming the draw.
- **INV-SCHED-9 Unit columns.** A multi-stand `HarvestUnit` has one `UnitColumn` per regime: one harvest date
  per r, the earliest legal for every member (none: 140), with openings on the unit's area.
- **G-BOUND.** Before render, a certificate with `BoundReceipt::Absent` shows "heuristic, unbounded" with its
  reason, never a gap. A `LagrangianTiles` bound renders as Verified only under §16.8's rule;
  otherwise the receipt is `Absent`.

### 16.6 Refusals (FFOREST-REF-148…156)

- **FFOREST-REF-148** SharedRowViolation (exit 3). `schedule check` finds violated rows → the rows, with repair hints:
  hold or defer the unit, shift the window.
- **FFOREST-REF-149** BoundAbsent (exit 4). Optimality label requested without a verified bound → accept the incumbent
  label with its reason, or solve a smaller slice exactly.
- **FFOREST-REF-150** LegalRowSoftened (exit 3). Penalty or slack placed on a legal row → remove it; legal rows are
  constraints.
- **FFOREST-REF-151** CertificateStale (exit 6). An input digest is superseded → re-run `schedule check` on current
  inputs.
- **FFOREST-REF-152** InstanceAboveQualifiedScale (exit 4). Above the qualified size (> 250 blocks before SOLVE-01
  passes; > 50 blocks for fsci MILP after KILL-SCHED-SOLVE) or the memory cap → `--method decomposed`
  (relax-and-repair with a tile-Lagrangian bound, §16.8), or rolling horizon with an absent-bound receipt.
-  **FFOREST-REF-153** SeparabilityVoid (exit 4). Separability asked where INV-SCHED-7 voids it → escalate to exact
  or decomposed search.
- **FFOREST-REF-154** Anticipative (exit 3). Plan uses information not available at decision time → restructure as a
  contingent policy.
- **FFOREST-REF-155** UncheckedFeasibility (exit 8). Certificate assembled from solver status without a row-check
  receipt → run the independent checker.
- **FFOREST-REF-156** ScenarioFamilyUnfrozen (exit 3). Scenario families or weights changed after ranking began →
  freeze before ranking.

### 16.7 Verbs and agent ergonomics

- **`fforest schedule propose`** (M1).
  `--problem <p.toml> --method separable|exact|decomposed --time-cap 120s --mem-cap 2GiB` plus §29 async job flags →
  candidate plus draft PlanCertificate.
- **`fforest schedule check`** (M1). `--plan <policy-digest> --rows all|greenup|opening|capacity` → authority-free
  row-check receipt; exit 0, or 3 with FFOREST-REF-148.
- **`fforest schedule certify`** (M1). `--plan <digest>` → PlanCertificate: bound, gap, separability, coverage,
  omissions.
- **`fforest schedule explain`** (M1). `<certificate>` → binding rows, flips, omissions, recourse, refusals.
- **`fforest schedule diff`** (M2). `<cert-a> <cert-b>` → changed units, rows and objective terms.
- **`fforest schedule yield`** (M2). `--problem <p.toml> --product <p>|all` plus §29 async job flags →
  `SustainedYieldClaim`, checked by GATE-SCHED-YIELD-01.

- **What the agent sees.** `certificate`, `feasible`, `bound{verified|absent}`, `gap`, `binding_rows`,
  `separability`, `blocked_units` and `next_actions`, as in §13.7's U-114 example.
- **May.** Propose, check, certify and explain in Sim, Replay and Shadow; offer certified plans as DecisionCard
  alternatives (§26).
- **May not.** Claim optimality without a bound; soften legal rows; change scenario families after ranking; link
  HiGHS at runtime; release any effect. A PlanCertificate carries no authority (§28).

### 16.8 Gates and kills

- **GATE-SCHED-CHECK-01 (Known answer, M2).** It covers B4-CHECK families 1–2 (§17 covers families 3–5,
  GATE-WOOD-01).
  - 60 tiny instances: 30 regeneration and regime-transition cases, including a second final cut on the same
    land, and 30 green-up and maximum-opening cases (corner contact, gap band, pre-horizon openings, an
    off-property `ExternalOpening` that joins a component, and an `LcmsFastLossInferred` opening under a
    harvest-only edition, which must block the unit; INV-LB-10). Each is compared with independent exact
    enumeration and with one hand-authored disposition per rule family, taken from the rule text.
  - 60 planted violations, one per instance, each returning FFOREST-REF-148.
  - 24 separability instances: 12 where the independent plan is jointly optimal, and 12 with a binding green-up
    or opening row (the spatial twin of GATE-WOOD-02); plus 6 max-regret instances (3 dominant, 3 void) and 6
    plans legal on average but not in one draw (148).
  - PASS: 60/60 dispositions, objective within one settlement tick after declared rounding, 60/60 planted violations
    refused, 30/30 separability labels and 6/6 draw refusals correct. At 0/60, the one-sided 95% upper bound on the
    misdisposition rate is 4.9%.
- **GATE-SCHED-YIELD-01 (Known answer, M2).** On 6 enumerable instances the enumerated maximum h* lies in
  [`lo`, `hi`] with h* − lo ≤ 2⁻²⁰·hi, in exact rationals; 6/6 required.
- **KILL-SCHED-CHECK.** Any false feasibility in a rule family blocks executable certificates for it. That
  family returns checked replay or refusal only.
- **GATE-SCHED-SOLVE-01 (Performance plus Known answer, M2, months 9–12).**
  - 12 wedge-sized instances of ≤ 250 blocks (4 spatial × 3 capacity patterns). The formulation is
    pre-registered: clique rows for every all-incompatible set, and connected-component cuts for maximum
    opening. The root gap is pre-registered from a pilot.
  - Limits on pinned hardware: 120 s wall and 2 GiB, including construction and checking.
  - First probe: fsci `milp` at the pinned release on one 250-block adjacency fixture against HiGHS, at
    the same limits. HEAD runs alongside in the lab lane, for the upstream record only.
  - PASS: 12/12 explicit receipts; ≥ 11/12 checked incumbents with (U − L)/max($1, |L|) ≤ 5%, where U is a
    rational-dual-checked bound; HiGHS objective agreement in the lab lane on all 12.
  - The basis is ≤ 0.123 GiB at 8 rows per pair. At 1/12 the failure bound is 33.9%, so this is a capability
    demonstration, not a rate claim.
- **KILL-SCHED-SOLVE.** Fires if the pinned fsci `milp` misses a ≤ 5% gap within 120 s and
  2 GiB on the 250-block adjacency fixture, or if SOLVE-01 fails. *Fallback:* fsci MILP is capped at ≤ 50-block
  unit and oracle checks until UA-FSCI-1 lands in a pinned release.
  Scheduling uses the certified heuristics of ADR-SCHED-01 plus the shared-row checker: smaller slices, rolling
  horizon and enumerated policies, each with an absent-bound receipt. Kernels and certificates are unchanged.
  - **Tile-Lagrangian bound (above 250 units, or after the kill).** A contiguous forest is one adjacency component, so
    units split into tiles of ≤ 250 (Landbase tile order, then breadth-first by unit id). An incumbent may carry a
    `LagrangianTiles` bound: relax every row with members in two tiles (capacity, even-flow, cash targets, cross-edge
    green-up and opening rows) with multipliers λ; the rest splits by tile, and U = Σ_c U_c(λ) + λᵀb, where U_c(λ)
    bounds tile c under objective c_c − A_cᵀλ. It is Verified only if λ ≥ 0 on every relaxed row, ≥ rows negated to ≤
    first (free only on equality rows), every U_c is itself `ExactEnumeration` or `RationalDualCheck`, and the checker
    recomputes U from the multiplier digest in exact rationals; λ may come from any method, f64 subgradient steps
    included. A tile without its own verified bound gives no U_c, so the receipt is `Absent` (INV-SCHED-2). Before the
    first Verified receipt, U must be at least the enumerated optimum on every GATE-SCHED-CHECK-01 instance.
  - **Relax-and-repair incumbent.** Solve each tile at the final λ and assemble, each unit's columns ordered by
    objective with hold last. While the checker fails, move the member of a violated cross-tile row with the
    least loss per unit of violation to its next lawful column. Moves only go toward hold, so the loop ends
    within Σ columns moves. Hold breaks no ≤ row (ADR-REG-05), but it can break a ≥ row (even-flow floor, cash
    target): if one is still violated the result is 148 naming it, never a gap. Otherwise L with U gives a
    verified gap at FS-1 scale.
- **BET-SCHED-1 (M2).** On wedge instances, the independent ranking passes the shared-row checker in ≥ 80% of
  plan-years [TARGET]. *Falsifier:* < 50%. *Consequence:* the wedge default becomes the exact small model.
- **Recourse and slate gates** are §26's GATE-DEC-01 and GATE-DEC-02. They run on PolicyArtifacts and
  PlanCertificates from this section.

### 16.9 OPEN

- **OPEN-SCHED-1** (Owner with §30; M2). Keep `fsci-opt =0.5.1` with a forestry-owned bound, or move to a tag
  containing `66d59a2ee`; SOLVE-01 sets the scale. *Default:* `=0.5.1`, own bound, ≤ 250 blocks; ≤ 50 blocks
  after KILL-SCHED-SOLVE.
- **OPEN-SCHED-2** (Gym maintainer with §21; M2). Registered joint law for strategic-tier scenario weights. *Default:*
  No probabilities; max regret and scenario flips only.
- **OPEN-SCHED-3** (Schedule maintainer; M3). Measured need for Model II (column count or memory). *Default:* Model I;
  Model II only after > 10⁵ columns or a memory-cap breach is measured.
- **OPEN-SCHED-4** (Owner with §23; M1). Green-up and maximum-opening rule editions for TX/LA (state BMPs,
  certification standards) [U]. *Default:* No compliance claim; Sim uses declared synthetic editions labelled Assumed.

### 16.10 What it does not claim

- No optimality beyond the scope of a verified bound; a restricted-slate bound is not a full-relaxation bound.
- No joint optimality where INV-SCHED-7 voids separability.
- No calibration of growth or prices, and no rights or release authority.
- No legal compliance: rule editions are inputs, and compliance is never asserted (INV-P6).
