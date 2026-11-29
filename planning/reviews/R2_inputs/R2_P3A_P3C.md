<!-- Extract for review round 2: §13–§16 (P3A: Landbase, growth, silviculture, scheduling) and §21–§25 (P3C: hazard, carbon, obligations, field, accounting). -->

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
  - **FACT.** The domain's native public rasters are 30 m: TreeMap 2023 (E255, E285), LANDFIRE LF 2025 (E258,
    E287), LCMS and Annual NLCD (E258, E272). 3DEP reported its national baseline complete on 2026-09-30, free
    and without use restrictions (E288).
  - **FACT.** The suite has no geospatial capability (AS-06; E120, E122). Mining's `fmine-crs` lacks Albers,
    LCC and rasters (X2 A-10).

### 13.2 Verdicts on method

| Candidate | Verdict | Role in the design |
|---|---|---|
| Sealed coordinate-free Landbase compiled offline (H-B1-F, `bb-q3m`) | SURVIVE, amended (X2; ADJ X2) | The design: 30 m grid, exact polygon coverage, sparse 10 m terrain, topology, opening history |
| 10 m default analysis grid | KILL (ADJ X2) | 9× the rows and no gain in area exactness once coverage is exact; 10 m survives only as sparse terrain tiles |
| Runtime CRS and coordinates in kernels (H-B1-E, `bb-9w6`) | DOWNGRADE (X2 UPHOLD) | `fforest-geo` lives in the ingest closure only; suite extraction is OPEN-LB-1 |
| External pure-Rust geo crates as dependencies (H-B1-D, `bb-8fs`) | KILL as dependencies, narrowed (ADJ X2) | Own minimal readers; `tiff` inside ingest only is OPEN-GEO-TIFF |
| Pixel as the unit of forest state (H-B2-B, `bb-zx9`) | KILL as unit, high (B2 §5) | Cell attributes are projections for §21; the stand is the unit (§14) |
| External GIS oracle lane (B1 §6.6) | SURVIVE as the M0 lane (ADJ X4 r7) | Landbase by Month 2 from external tools outside every Cargo graph, `Transferred`, not area-certifiable |
| Ingest closure collapsed into main through fsqlite (X2 E-03) | PARTIAL; separate by default (ADJ X2) | Collapse only when a crates.io fsqlite release depends on asupersync ^0.7 or GATE-INT-FSQL-01 passes |
| Stand graph at runtime, rasters only at ingest, analog worlds (IW-13) | ADOPT | Same shape as H-B1-F; licence taint and analog naming are §33's |

### 13.3 Decisions

- **ADR-LB-01: 30 m analysis grid with exact polygon coverage and sparse 10 m terrain.** The grid aligns to
  TreeMap and LANDFIRE. Stands, SMZs, parcels, soil components and road corridors carry exact integer coverage
  (cm²) per cell. A 10 m DEM-derived terrain sub-grid exists only where slope governs a rule: cable-ground
  candidates and SMZ width rules. *Why:* exact coverage removes rasterization error at any cell size, so 10 m
  everywhere buys nothing and costs 9× the rows (38.7–58.1 GB at FS-3); every source raster is 30 m anyway
  (ADJ X2; X2 E-01).
- **ADR-LB-02: Compile, don't compute.** Geometry is compiled once per source vintage, in the ingest closure,
  into a content-addressed artifact. Kernels are coordinate-free. The ingest closure stays a separate workspace
  until the fsqlite pin condition holds (ADJ X2). *Why:* no FS decision needs runtime coordinates (H-B1-E;
  X2 UPHOLD), and a separate closure keeps CRS code, file parsers and their dependencies out of the main graph.
- **ADR-LB-03: Two producers, one artifact.** `Producer::FforestGeo{version}` or
  `Producer::ExternalOracle{tool, version}`. The M0 loop runs on an oracle-lane Landbase by Month 2, and
  `fforest-geo` matures in parallel, off the M0 gate (ADJ X4 r7). *Why:* geometry was the M0 critical-path risk
  (X4 §3.5). An oracle-lane artifact has the same type, so kernels never change when the producer does.
- **ADR-LB-04: The contract carries what downstream rules read.** Terrain per cell and per unit (elevation,
  slope, aspect, terrain class); per-stand site inputs (area-weighted slope, the area-weighted aspect vector
  terms slope·cos(aspect) and slope·sin(aspect), ecological unit); grid topology (tile, row, col); true-north
  edge bearings on adjacency; typed opening history, including openings just off the property; network
  attachment points for market nodes; compiled route claims. *Why:* connected-opening green-up checks need
  opening dates and kinds (B4 §6.2), FS-2 yarding needs slope classes, windthrow edge exposure needs bearings,
  fire spread needs slope (ADJ X2; X2 E-01; X3 §4), and the M-FVS-SN diameter-growth constant reads `SLOPE`,
  `SLOPE·COS(ASPECT)`, `SLOPE·SIN(ASPECT)` (`sn/dgf.f:1125-1127`) and one of 11 ecological-unit dummies
  (`sn/dgf.f:1132-1143`, set from the eco-unit code at `:1039-1112`; ADJ X7 r5). Aspect is circular, so it is
  averaged as a vector, never as a scalar (R1 R-10).
- **ADR-LB-05: Amendments are compiled, never edited.** An ordered `AmendOp` list against a base `LandbaseId`
  compiles to a new `LandbaseId`. Claims on the old artifact are superseded, never rewritten (E018). *Why:*
  every world seed, receipt and PlanCertificate names a Landbase digest. In-place edits would break replay
  (INV-P5).
- **ADR-LB-06: Own minimal GeoTIFF/COG reader by default.** The `tiff` crate may be admitted inside the ingest
  closure only, and only by an owner decision (OPEN-GEO-TIFF; ADJ X2 on H-B1-D). *Why:* the suite dependency
  convention holds (MOR_CASE project identity), and the reader needs only strips, tiles, DEFLATE/LZW/PackBits,
  predictors 2/3, GeoKeys and overviews (B1 §6.6).

### 13.4 Types and interfaces (DESIGN)

```rust
// fforest-landbase (main, std-only). No coordinates in public types except LandbaseManifest.
pub struct LandbaseId(pub Digest32);                    // BLAKE3 of the sealed artifact
pub struct LandbaseManifest {                           // the only place a CRS appears
    pub crs: CrsCode,                                   // registered code, e.g. EPSG:5070, EPSG:3005
    pub cell_m: u16,                                    // 30 (ADR-LB-01)
    pub tile_cells: u32,                                // TARGET 1,024 x 1,024 cells (about 30.7 km at 30 m)
    pub terrain_subgrid_m: Option<u16>,                 // 10 where a sparse terrain tile exists
    pub convergence: ConvergenceTable,                  // grid north -> true north per tile
    pub inputs: Vec<InputRecord>,                       // source, sha256, licence tier, vintage (§33)
    pub producer: Producer,                             // FforestGeo{version} | ExternalOracle{tool, version}
    pub tolerances: GeoTolerances,                      // segmentation, snapping, distortion bound
    pub horizon_start: ForestTime,                      // opening history is recorded before this
}
pub struct CellRef { pub tile: TileId, pub row: u16, pub col: u16 }      // topology without coordinates
pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
                   ExternalOpening(ExternalOpeningId) }  // off-property opening in the edition's band (R1 R-17)
pub struct Coverage { pub cell: CellRef, pub unit: UnitRef, pub area_cm2: u32 }   // Exact class
pub struct CellTerrain { pub cell: CellRef, pub elev_dm: i32, pub slope_permille: u16,
                         pub aspect_ddeg: Option<u16> }             // None where slope_permille == 0
pub struct UnitTerrain { pub unit: UnitRef, pub slope_p50_permille: u16, pub slope_p90_permille: u16,
                         pub class: TerrainClass, pub source: TerrainSource }      // Dem30 | Dem10Sparse
pub struct StandSite { pub stand: StandId,                         // growth-member inputs (§14), R1 R-10
    pub slope_permille: u16,                    // area-weighted tan(slope) x 1000 (FVS SLOPE)
    pub slope_cos_aspect_permille: i16,         // area-weighted SLOPE·cos(aspect) x 1000 (sn/dgf.f:1126)
    pub slope_sin_aspect_permille: i16,         // area-weighted SLOPE·sin(aspect) x 1000 (sn/dgf.f:1127)
    pub aspect_ddeg: Option<u16>,               // atan2 of the two sums; None when their resultant is 0
    pub eco_unit: Known<EcoUnitCode>, pub elev_dm: i32 }
pub enum TerrainClass { Ground, GroundSteep, CableCandidate, Unknown }     // thresholds from a rule edition
pub struct Adjacency { pub a: UnitRef, pub b: UnitRef, pub shared_edge_mm: u64, pub corner_contact: bool,
                       pub gap_mm: u64, pub bearing_ddeg: u16 }  // true-north bearing of a's outward normal
pub enum OpeningKind {                                              // R1 R-17; cause is evidence, not inference
    VerifiedClearcut, VerifiedPartialCut, VerifiedSalvage,          // owner records or harvest notifications
    NaturalDisturbance { agent: AgentCode },                        // event evidence (§21)
    LcmsFastLossInferred, LandfireDisturbanceInferred }             // remote-sensed loss; cause not established
pub struct OpeningRecord { pub unit: UnitRef, pub opened_at: ForestTime, pub kind: OpeningKind,
                           pub evidence: EvidenceRef }  // pre-horizon openings (stage 8)
pub struct ExternalOpening { pub id: ExternalOpeningId, pub area: Qty, pub opened_at: ForestTime,
                             pub kind: OpeningKind }   // no parcel, owner or address field (INV-DATA-2, §33)
pub struct NetworkEdge { pub id: EdgeId, pub from: NodeId, pub to: NodeId, pub length_mm: u64,
                         pub class: RoadClass, pub grade_permille: i16, pub season: SeasonMask }
pub struct MarketAttach { pub node: MarketNodeId, pub at: NodeId }       // MarketNode itself is §19's type
pub struct RouteClaim { pub from: UnitId, pub to: MarketNodeId, pub distance: Qty,
                        pub class_mix: Vec<(RoadClass, Qty)>, pub season: SeasonMask,
                        pub provenance: ProvenanceRef }  // compiled here; consumed by §17 (same fields)
pub struct HarvestUnit { pub id: UnitId, pub stands: Vec<StandId>, pub area: ClaimRef /* area_gis */ }
pub struct LandbaseAmendment { pub base: LandbaseId, pub ops: Vec<AmendOp>, pub result: LandbaseId }
```

- **Persisted.** `LandbaseManifest`, the coverage, terrain, adjacency, opening, network and route tables, and
  `LandbaseAmendment`, all under one `LandbaseId` in the CAS (§12). FMT-LB-1 fixes the byte layout: little-endian
  fixed-width rows sorted by key, one table per file, with a BLAKE3 root over the table digests.
- **Load interface.** `fforest_landbase::load(id) -> Result<Landbase, Refusal>` verifies the root digest and
  INV-LB-1 on every tile before any read. Consumers: `fforest-growth` (stand area; the TreeMap prior over a
  stand's coverage), `regime` and the scheduler (units, adjacency, openings, terrain), `woodflow` (routes),
  `fforest-hazard` (cells, bearings, slope).
- **Areas.** `area_gis` is Derived: equal-area CRS, distortion bound stated. `area_legal` comes from deeds as
  Assertion or Elicited. They are two claims, never merged (INV-LB-2).
- **Compile pipeline (DESIGN).** Each stage writes a receipt.
  1. Admit sources through §33 (licence tier, confidentiality, quarantine); freeze vintages.
  2. Parse in `fforest-geo`: shapefile (shp/shx/dbf/prj), WKB/WKT, GeoPackage via fsqlite inside the ingest
     closure, GeoTIFF/COG.
  3. Validate geometry: refuse invalid polygons; never auto-fix.
  4. Project to the manifest CRS through a registered transform. The transform is itself a Claim (E030 pattern).
  5. Compute exact polygon∩grid coverage in integer cm², with largest-remainder rounding per cell.
  6. Derive terrain from 3DEP DEMs: 30 m everywhere, 10 m sparse tiles where an SMZ or slope rule reads it.
     MVC-0 (M0–M1) is DEM-only; lidar point clouds and the canopy height model enter with MVC-1 (ADJ X4 r7;
     R1 ruling R-09). Flat cells carry no aspect.
  7. Build topology: adjacency with corner contact and a declared gap band; true-north bearings; network
     snapping with tolerance; stream crossings.
  8. Attach typed opening history, each record with evidence (R1 R-17):
     - Owner cut records and harvest notifications give `Verified*` kinds.
     - LCMS fast loss and LANDFIRE annual disturbance give `LcmsFastLossInferred` and
       `LandfireDisturbanceInferred`. LCMS reports fast and slow loss classes, not harvest cause (P5B App. E.2,
       E258), so an inferred loss is never promoted to a verified harvest without owner or harvest-record evidence.
     - Remote-sensed openings off the property that fall within a rule edition's adjacency band compile to
       `ExternalOpening` units, with area, date and kind only (no parcel or owner identity; INV-DATA-2).

     Attach per-stand site inputs (below). The ecological unit comes from USFS ECOMAP Ecological Subsections
     (`S_USA.EcomapSubsections`, Cleland et al., ECOMAP07; T1, in MVC-0; P5B App. E.2 row and §33.8). It is read
     as `MAP_UNIT_SYMBOL` and mapped through a checked crosswalk to the eco-unit code that FVS-SN parses
     (`sn/dgf.f:1039-1112`; OPEN-LB-6). It is `unknown` where no subsection is admitted or the crosswalk has
     no row.
  9. Attach market nodes (from §19's mill universe) and compile route claims over the network plus declared
     off-property route classes.
  10. Seal: digest, manifest and receipts; INV-LB-1 checked; artifact immutable.
- **Site inputs (DESIGN; R1 R-10).**
  - With cell weights w (exact coverage), slopes s (tan) and aspects θ, `StandSite` stores
    S = Σ w·s / Σ w, Cx = Σ w·s·cos θ / Σ w and Sy = Σ w·s·sin θ / Σ w. Flat cells contribute (0, 0) to Cx and Sy.
  - `aspect_ddeg` = atan2(Sy, Cx), and is `None` when the resultant is 0 (flat ground, or opposed slopes that
    cancel).
  - M-FVS-SN reads S, Cx and Sy directly, which are exactly its linear terms `TANS·SLOPE`,
    `FCOS·SLOPE·COS(ASPECT)` and `FSIN·SLOPE·SIN(ASPECT)` (`sn/dgf.f:1125-1127`). No member reads a scalar mean
    aspect.
  - A scalar mean would put a stand split between 359° and 1° at 180°, due south. The vector mean gives 0°.
- **Build scope (DESIGN, B1 §6.6).**

| Item | In scope | Refused |
|---|---|---|
| CRS | EPSG 4269, 4326, 5070, 3005; UTM NAD83/WGS84; generic Albers; LCC 2SP; Transverse Mercator; NAD83↔WGS84 as a recorded Helmert or declared-tolerance identity | NAD27/NADCON, vertical-datum conversion, PROJ strings, unregistered CRS |
| Planar geometry | Polygons with holes; validity check; area; clip; exact polygon∩grid; buffers with declared segmentation error; robust predicates (fs-ivl lift) | Auto-repair, geodesic buffering, 3D topology |
| Raster | GeoTIFF/COG read; nearest and area-weighted resampling only | Writing GeoTIFF at M0; interpolating categorical rasters |
| Vector | Shapefile, WKB/WKT, GeoPackage via fsqlite (ingest only) | Native Esri FGDB (oracle lane, recorded) |
| Point clouds | MVC-1 onward: LAS 1.4 reader lifted from `fmine-io/src/las.rs` for small tiles | Lidar/CHM in MVC-0 (ADJ X4 r7); raw LAZ in-graph (OPEN-LB-2) |
| Network | Snap lines to nodes with tolerance; edge length; DEM grade; stream crossings | Road design in kernels |

### 13.5 Invariants and guards

- **INV-LB-1 Conservation.** For every cell, Σ `area_cm2` over each partitioning layer equals cell area minus
  declared no-data, in integer arithmetic, checked at load.
- **INV-LB-2 Two areas.** `area_gis` and `area_legal` are separate claims, never merged or reconciled silently.
- **INV-LB-3 Units.** Harvest units are whole-stand unions or compiled candidate units. Adjacency counts corner
  contact and a declared distance band. A unit with perimeter²/area above a declared bound carries the
  `fragmented-unit` flag, which §27 uses as an exploitation detector.
- **INV-LB-4 Fuzz floor.** A `FuzzedPoint` support never joins a cell finer than its radius (P2 INV-SUP-3). A
  sub-radius join refuses with P2's FFOREST-REF-120 SubFuzzJoin (§9.5, exit 3). A plot-to-lidar, plot-to-NAIP,
  `PLT_CN`-to-pixel or plot-to-parcel match refuses with P5B's FFOREST-REF-252 (§33.6, exit 7), which is
  statutory under 7 U.S.C. 2276 (E253, E278; INV-DATA-2).
- **INV-LB-5 Parsing boundary.** No kernel parses a geometry file. Only `fforest-ingest` does.
- **INV-LB-6 No coordinates outside the manifest.** Public types carry `CellRef` and `UnitRef`. Bearings, slopes
  and distances are compiled scalars. `xtask` lints the public API of main-closure crates for coordinate pairs.
- **INV-LB-7 Unknown is not zero.** A unit with no terrain, opening-history or topology evidence carries
  `unknown`. Rules that read it block the unit (§16). They never default to flat ground, never cut or not
  adjacent.
- **INV-LB-8 Transferred stays Transferred.** An oracle-lane Landbase and every area derived from it are
  `Transferred` and never area-certifiable. An area-certification request or a real-data gate submission on one
  refuses with P5B's FFOREST-REF-259 (§33.6, exit 8).
- **INV-LB-9 Seeded vintages.** The `LandbaseId` is part of every world seed, belief cut and PlanCertificate, so
  a source vintage change (for example LF 2025 against LF 2024, E287) is a recorded supersession, never a silent
  drift (IW-13).
- **INV-LB-10 Inferred openings stay inferred (R1 R-17).** `LcmsFastLossInferred` and
  `LandfireDisturbanceInferred` change kind only by amendment with owner or harvest-record evidence. A rule
  edition declares which kinds count toward green-up and maximum opening. Where it counts only harvests, an
  inferred opening is `Indeterminate` for that rule and blocks the unit (INV-LB-7). It neither passes silently
  nor counts as a verified cut. `ExternalOpening` units carry no parcel or owner identity.

### 13.6 Refusals (FFOREST-REF-130…138)

| Code | Name | Trigger | Fix offered in `next_actions` | Exit |
|---|---|---|---|---|
| FFOREST-REF-130 | LandbaseNotConserved | INV-LB-1 fails on load | recompile the named tile; report the producer | 8 verification failure |
| FFOREST-REF-131 | InvalidGeometry | self-intersection, unclosed ring, bad hole | fix at source and re-admit; never auto-fixed | 3 domain-law refusal |
| FFOREST-REF-132 | UnregisteredCrs | NAD27/NADCON, PROJ string, vertical datum, unknown code | supply a registered EPSG code or use the oracle lane | 3 domain-law refusal |
| FFOREST-REF-133 | Retired (R1 R-04) | sub-radius join → P2 FFOREST-REF-120 (§9.5); plot-to-lidar, NAIP, pixel or parcel match → P5B FFOREST-REF-252 (§33.6) | as those codes state | 3 (120); 7 (252) |
| FFOREST-REF-134 | AreaClassMerge | `area_gis` and `area_legal` merged or substituted | keep both; reconcile by an explicit Assertion | 3 domain-law refusal |
| FFOREST-REF-135 | AmendmentBaseStale | amendment against a superseded `LandbaseId` | rebase on the current id | 6 conflict/stale |
| FFOREST-REF-136 | TopologyUnknown | a rule reads adjacency, opening or terrain evidence that is `unknown`, or an inferred opening under an edition that counts only harvests (INV-LB-10) | compile the evidence by amendment (owner cut records), or mark the unit blocked | 3 domain-law refusal |
| FFOREST-REF-137 | Retired (R1 R-04) | area certification or real-data gate on an oracle-lane Landbase → P5B FFOREST-REF-259 (§33.6) | recompile with `fforest-geo` after GATE-GEO-01/02 | 8 (259) |
| FFOREST-REF-138 | TerrainSubgridMissing | a slope-governed rule needs 10 m terrain that was not compiled | add a sparse terrain tile by amendment | 3 domain-law refusal |

P5B §33.6 owns the data-lane codes and P2 §9.5 the support codes, so rows 133 and 137 cite them. A sub-radius
join that also links a plot to imagery or parcels is a de-fuzzing route: 252, not 120, and the stricter exit wins.

### 13.7 Verbs and agent ergonomics

| Verb | Key flags | Result | Milestone |
|---|---|---|---|
| `fforest landbase compile` | `--sources <manifest.toml> --producer fforest-geo\|oracle --terrain-subgrid smz,cable` | new `LandbaseId` and stage receipts; runs the ingest closure as a subprocess | M0 (oracle), M1 (fforest-geo) |
| `fforest landbase verify` | `<id>` | digest, manifest and INV-LB-1 per tile | M0 |
| `fforest landbase inspect` | `<id> --unit <id> --layer coverage\|terrain\|adjacency\|openings\|routes` | rows with evidence class and `unknown` counts | M0 |
| `fforest landbase amend` | `<id> --ops <ops.toml>` | new `LandbaseId`; supersession record | M1 |
| `fforest landbase diff` | `<a> <b>` | changed units, areas, rows and claims superseded | M1 |

- **What the agent sees.** Envelope fields `landbase_id`, `producer`, `evidence_class`, `vintages`,
  `unknown{terrain, openings, topology}`, `supersedes` and `next_actions`. For example, after
  FFOREST-REF-136: "unit U-114 blocked: opening history unknown → `fforest landbase amend --ops openings.toml`
  with owner cut records, or accept the block".
- **May.** Compile, verify, inspect, diff and propose amendments in Sim, Replay and Shadow. In Real, an amendment
  that changes unit boundaries or legal area enters quarantine as an agent proposal and needs the authority §28
  assigns to that action class.
- **May not.** Edit an artifact in place; read coordinates other than through the manifest; join FIA plots below
  the fuzz radius (120, 252); certify area on a Transferred Landbase (259); locate FIA plots (E278); promote an
  inferred opening to a verified cut without owner or harvest-record evidence (INV-LB-10).

### 13.8 Gates and kills

| Gate | Claim type | Milestone | Rule and arithmetic |
|---|---|---|---|
| GATE-GEO-01 coverage conservation | Known answer | M1 | 200 random stands and 50 SMZ strips with analytic areas: Σ exact coverage equals the analytic area within 1 cm² per (cell, unit) rounding; INV-LB-1 holds on every tile of one FS-1 basket. Deterministic; 100% required |
| GATE-GEO-02 CRS | Parity | M1 | EPSG 5070, 3005, UTM 15N/16N/10N forward and inverse on 10⁴ points against an external oracle [U: PROJ, lab lane only]: ≤ 1 mm; round trip ≤ 1 µm |
| GATE-GEO-03 oracle parity | Parity | M1 | Per-stand area from `fforest-geo` against the oracle-lane Landbase of the same basket: max relative difference ≤ 10⁻⁶ |
| GATE-LB-04 terrain and topology | Known answer | M1 | Planted analytic surfaces (5 slopes × 8 aspects, one cone, one flat plane, and a stand straddling north at 355°/5°): slope within 1‰; cell aspect within 1° on non-flat cells and `None` on flat ones; stand `slope_cos_aspect` and `slope_sin_aspect` within 1‰; stand aspect within 1° of the vector mean (0° on the north-straddling stand, never 180°) and `None` on the flat stand (R1 R-10). 100 synthetic polygon pairs: bearings within 0.1°. 20 hand-authored opening fixtures (corner contact, gap band, pre-horizon and external openings, inferred and verified kinds): connected components and kinds equal hand counts, 20/20 |

- **KILL-GEO-1.** Fires if GATE-GEO-01 or GATE-GEO-02 has not passed by month 9. *Fallback:* freeze `fforest-geo`;
  Landbases come only from the oracle lane, `Transferred`, with no area certification. Kernels are unchanged.
- **BET-LB-1 Compile-once suffices for FS-1 and FS-2 (decided M2).** *Falsifier:* more than one amendment per
  simulated year per 10,000 ac, or amendment latency above 60 s per tile [TARGET]. *Fallback:* incremental
  per-tile recompilation behind the same `LandbaseId` supersession rule.
- **Milestone exit (M0).** The wedge (`Analog-SabinePine-01`) runs on an oracle-lane Landbase by Month 2
  (ADJ X4 r7).

### 13.9 OPEN

| ID | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-GEO-TIFF | Admit the `tiff` crate inside the ingest closure only? (ADJ X2.) Only `tiff-0.11.3` is in the local cargo cache; no other geo crate is (X-B1-16). Owned here; P5A §31 cites it (INTEGRATION item 16) | Owner | M0, week 4 | Own minimal GeoTIFF/COG reader (ADR-LB-06) |
| OPEN-LB-1 | Seed a suite geospatial crate from `fforest-geo` and `fmine-crs`? (B1 U-GEO-1) | Owner | M2 | `fforest-geo` stays local, extraction-ready, with no forestry types |
| OPEN-LB-2 | In-graph LAZ decoding (LASzip)? | Owner | M3 (lidar enters at MVC-1) | Oracle lane, recorded |
| OPEN-LB-3 | Terrain-class thresholds (ground, steep ground, cable) per region and rule edition | Landbase maintainer with §23 | M3 (FS-2) | Units above the declared slope bound are `Unknown` and blocked from scheduling |
| OPEN-LB-4 | Opening history before the 1984–2025 disturbance window | Landbase maintainer | M1 | `opened_at` unknown; rules that read it block the unit unless owner records are supplied |
| OPEN-LB-5 | Off-property route classes and travel times | Woodflow maintainer (§17) | M1 | `RouteClaim` carries distance and class mix as Transferred; no travel-time claim |
| OPEN-LB-6 | ECOMAP07 `MAP_UNIT_SYMBOL` → FVS-SN eco-unit code crosswalk (FVS parses fixed character positions, `sn/dgf.f:1039-1112`; the exact string format it expects is [U]); and the eco unit of each FIA plot, which must come from FIA's own plot-level subsection code if one exists [U: PLOT table not read], never from a sub-radius join of the fuzzed point (R1 R-05) | Landbase maintainer with the growth maintainer | M0, month 2 (before GATE-GROW-ORACLE-01) | Sim wedge worlds carry one declared eco unit labelled `Assumed`. Real stands and FIA plots without a checked crosswalk row are `unknown`: M-FVS-SN refuses them (FFOREST-REF-700), and M-FIA, which does not read the eco unit, still runs. HOLDOUT-01 and SKILL-01 report the count dropped |
| OPEN-LB-7 | Off-property opening band, and which `OpeningKind`s each rule edition counts (R1 R-17) | Landbase maintainer with §23 | M1 | Sim uses declared synthetic editions (Assumed). An edition that does not declare its kinds counts every kind; inferred kinds under a harvest-only edition block the unit (INV-LB-10) |

### 13.10 What it does not claim

- It is not a GIS: no runtime reprojection, geodesic buffering, 3D topology or road design.
- Area is certified only from `fforest-geo` after GATE-GEO-01…03. Legal area is never derived from GIS.
- TreeMap and LANDFIRE attributes are not claimed correct at a cell; TreeMap is valid only in aggregate (E255).
- No FIA plot location is recovered or approximated (E278).
- No harvest cause is inferred from LCMS or LANDFIRE loss, and no neighbouring owner is identified.

## 14. Forest state, growth and inventory belief

Confidence note: H-B2-A…F (`bb-3x9`, `bb-zx9`, `bb-rn4`, `bb-ghv`, `bb-5aa`, `bb-b67`) are cross-examined
(X7) and adjudicated (ADJ X7, nine rulings, all applied below). No ruling reverses a verdict, so each keeps
the confidence B2 states. The favoured design (H-B2-F) is held at **low** confidence until
GATE-GROW-SKILL-01 (M1) and GATE-GROW-CONTRAST-01 (M2) run.

### 14.1 What it owns and decisions served

- **Owns (DESIGN).** Forest state at stand support; growth, mortality and regeneration families; inventory
  belief and assimilation; the biological-capital roll-forward; projections to products, carbon pools, fuels and
  cells. Crate `fforest-growth` (main). Its modules:

| Module | Owns | Opens | Later |
|---|---|---|---|
| `state` | `WorldTreeSlab` (CSR SoA, ADR-GROW-12), `StandView`, `StepWitness`, `StemProfileRef`; projections (class and product tables, cell attributes through Landbase `Coverage`) | M0 | — |
| `families` | `GrowthModel`; axis registry; members: M-FVS-SN lift first (large-tree diameter growth with the `DGCONS` site/slope/aspect/eco-unit constant, small-tree growth from `sn/regent.f`, NVEL R8 volumes), then M-FIA, M-FVS-PN/WC, M-ORG for OC/OP, 3-PG-lite modifier; validity boxes; response-card application | M0 | — |
| `regen` | planting cohorts, survival cards, ingrowth for natural stands | M0 | — |
| `inventory` | `EvidenceCut`, `BeliefSpec`, `RealizationSet`, observation operators, reweight and regenerate, `RegimeContrast`, roll-forward ledger | M0 (one member per axis) | crate `fforest-belief` at M2 |
| `fit` | estimation on compiled corpora (FIA pairs with hashed `POP_EVAL` snapshots and county-safe covariates, trial tables, owner plots) with no I/O; emits cards with calibration records; parameter recovery | M1 | — |
| `cards` | card-corpus reader (taper, defect, allometry, site index, survival, response, log rules) | M0 | crate `fforest-cards` at M2 |

- **Outside the crate.** FIADB extraction (EVALID-aware reads of frozen state SQLites, E254) is I/O. It lives in
  `fforest-ingest::{dialects, compile}` and emits a content-addressed `FiaPairCorpus` carrying the hash of the
  `POP_EVAL` snapshot it was cut from and covariates aggregated at or above county-safe support (INV-GROW-8).
  `fit` reads only that corpus (ADJ X7 r6, r8). FVS has Oracle posture: it runs only as a subprocess, from a
  pinned build recipe and fixture generator outside every Cargo graph, with fixtures in `fforest-verify::testpit`
  (INV-GROW-12). The Rust lift M-FVS-SN is the primary FVS-SN member (ADR-GROW-11). Disturbance damage is
  written by `fforest-hazard` (§21), not by a growth crate (ADJ X7 r8). The crate is physical: prices, LEV and
  registry carbon enter only through a caller-supplied `ContrastEvaluator<V>` (ADR-GROW-13).
- **Decisions served.** Thinning timing and residual basal area; final-harvest timing; planting density and
  stock; treatment choice (§15); merchandising through stem profiles (§17); whether to buy a cruise, re-cruise or
  lidar (value of information); salvage through damage state (§21); carbon pools (§22); book inventory and
  depletion (§25).
- **Base rates and FACTs.**
  - **FACT (X-B2-1).** A synthetic FVS-SN-form kernel ran at 8.8–9.4 ns per tree-cycle and 1.94–2.02 µs per
    bucked stem (`deliverables/scripts/b2_kernel_timing.c`, three runs on 36 cores, checksum `6.667492e+08`
    each time). This holds for that kernel only. It omits the per-cycle DBH sort for basal area in larger
    trees, stand BA and SDI, and per-step product volumes (X7 A-02). It also calls C `<math.h>` `log`, `exp`
    and `pow` (`b2_kernel_timing.c:13, 38-42`), not the lifted `det` module (R1 R-14). GATE-GROW-COST-01a
    measures with all of them.
  - **DERIVATION (X-B2-3; R1 R-12, memory to be measured by GATE-GROW-COST-01a).** FS-1 at 40-ac stands is
    2,500 stands [U]. At 200 records per stand [DESIGN], the packed `WorldTreeSlab` columns take 27 B per record
    (ADR-GROW-12; the 32 B TARGET stands until measured, X7 E-02).
    - One 64-draw FS-1 world at R_s = 1 holds 0.80 GiB at 27 B, against 0.95 GiB at 32 B. R_s = 8 holds 6.4 GiB
      (7.6 at 32 B).
    - FS-3 at 2M ac holds 16.1 GiB at R_s = 1 (19.1 at 32 B), and 129 GiB at R_s = 8 (153 at 32 B; ADJ X7 r2).
    - The pixel unit holds 172 GiB, 180× the 32 B records.
    - Per-stand `Vec` columns would need 160,000 tree lists × 9 columns = 1.44M heap allocations per FS-1 world
      (28.8M at FS-3). The slab needs 10.
  - **FACT (X-B2-6, X7 E-06; FVS `5315d09e`).** FVS-SN carries one binary plantation dummy (`sn/dgf.f:178-179,
    328, 982`). Its diameter-growth constant adds site index, slope, slope·cos(aspect), slope·sin(aspect) and
    11 ecological-unit dummies (`sn/dgf.f:1124-1143`; the eco-unit code is parsed at `:1039-1112`). Mortality
    over a cycle of FINT years compounds an annual rate, `1 − (1 − RIP)**FINT` (`sn/morts.f:525`), and the
    5-year diameter increment is scaled by `FINT/5.0` (`sn/morts.f:225, 645`). Small trees (< 5 in for height,
    < 3 in for DBH) grow by `sn/regent.f:6-12`. Volumes
    come from NVEL (`bin/FVSsn_sourceList.txt:395-404`). The fertilizer model is Inland-Northwest-only and
    rate-independent: N/P/K rates are documented but unused (`base/ffert.f:110-111, 117, 154-167`).
  - **FACT (E286 closed; ADJ X7 r9).** FVS is U.S. public domain, with embedded third-party open-source
    components under their own licences (`license.txt:3-20` at `5315d09e`).
  - **FACT (X-B2-2; FVS fixture output, a model result).** In snt01 run 1, thinning gives +29.5% total cubic
    and −13.0% total board feet against the control. Run 1 cuts every tree of 20 in DBH and up (`THINDBH`,
    `snt01.key:34-41`), a high-grade rather than a typical thin (X7 A-09).
  - **DERIVATION (X-B2-5 §1).** That cubic gain is avoided mortality minus lost accretion. Its sign flips if
    FVS-SN overstates mortality by more than 2.21× (k* = 0.452).
  - **DERIVATION (X-B2-5 §5).** At ownership scale, a 5% common-mode bias is 99.9% of the variance; independent
    stand cruise error (SE 0.077, 2,500 stands) contributes 0.15%.
  - **FACT (X-B2-7).** FIADB COND has 153 columns, including `STDORGCD`, `TRTCD1-3`, `SICOND_FVS` and
    `SDIMAX_RMRS`. It has none for genetics, fertilizer rate, herbicide or planting density. TREE has 198
    columns, including `PREV_TRE_CN` and `PREVDIA`. So FIA can identify untreated axes only.
  - **FACT (C051/C052, C03).** Georgia's FIA evaluations appeared 6.8–14.4 months after their inventory year
    ended (median 12.8, n = 12). Plots measured in year R resolve after R + 19–26 months, and published values
    are revised retroactively, so every resolution needs a pinned snapshot.
  - **DIGEST (E253).** Public FIA coordinates are perturbed up to 1 mile; on private land up to about 20% of
    plots are swapped.
  - **DERIVATION (E207 REPORT inputs; X-B2-3).** Harvest scale tickets are the fastest real truth signal: about
    89 FS-1 final-harvest stands per year (100,000 ac ÷ 28 y ÷ 40 ac).

### 14.2 Verdicts on method

| Candidate | Verdict (B2 confidence; X7 disposition) | Role in the design |
|---|---|---|
| H-B2-A `bb-3x9`: run FVS variants as the engine | KILL as engine (high; UPHOLD, lift amended) | Oracle posture at `5315d09e`; equations lifted as M-FVS-SN with `DGCONS`, `regent.f` and NVEL R8, then PN/WC and OC/OP; FVS-SN-Surrogate@digest is the lift's fallback |
| H-B2-B `bb-zx9`: 30 m pixel with imputed tree list as the unit | KILL as unit (high; UPHOLD) | TreeMap is a Transferred prior over a stand's coverage; cell attributes are projections; within-stand structure is OPEN-GROW-8 |
| H-B2-C `bb-rn4`: whole-stand and diameter-class tables as state | DOWNGRADE (medium; UPHOLD with caveat) | Class and product tables are projections and the cost fallback (KILL-GROW-COST); stand-model responses become cards. The downgrade rests on grade thresholds and stem-level assimilation, not on the snt01 high-grade alone |
| H-B2-D `bb-ghv`: process-based 3-PG state | DOWNGRADE (medium; UPHOLD) | Clean-room 3-PG-lite climate/water modifier axis (r3PG is GPL, E283); `Climate` misspecification class (OPEN-GROW-3) |
| H-B2-E `bb-5aa`: own FIADB fits, no FVS | SURVIVE, amended (medium; AMEND) | M-FIA and the `fit` pipeline, on hashed `POP_EVAL` snapshots, county-safe covariates and a lag-aware holdout |
| H-B2-F `bb-b67`: belief over (forest, model), tree-list particles | SURVIVE, amended (low; AMEND) | The design (§14.3), with R_s = 1 at world scale, a 10-dimension QMC cap, split lineages and a split cost gate |
| ESS/N weight concentration as a gate (old GATE-GROW-FAMILY-01) | KILL and replace (ADJ X7 r1; `by_cod.md` §2) | Unpassable with two members, and blind to all-poor members; replaced by GATE-GROW-SKILL-01. ESS and log Bayes factors are diagnostics only |
| EnSRF analogue for assimilation | NOT BUILT in phase A (OPEN-GROW-7) | Particle reweighting only |

### 14.3 Decisions

- **ADR-GROW-01: State is a ledger, a spec and regenerable projections.** Authority is the append-only evidence
  ledger plus a hash-addressed `BeliefSpec` (family, priors, observation models, response cards, seed root).
  The canonical computational form is a tree-record list per (world draw r, stand realization j), held as one
  slice of a world-level CSR slab of SoA columns (ADR-GROW-12) and regenerated bit-for-bit from
  `(EvidenceCut, SpecHash, seed)`. The stand is the unit of management,
  support and claim. *Why:* cruise tallies, harvester stems, bark-thickness scorch and bucking all act per stem.
  A ledger-plus-spec authority is the mining Strata pattern (`mining plan:1690-1705`; R2 §1162 "growth as an
  unobserved flow, never a plug").
- **ADR-GROW-02: Growth is a family of mechanism-flux axes with two lineage tags.** The axes are diameter
  growth, height growth, background mortality, maximum density, ingrowth, `Response(treatment)` per treatment
  (seven), and climate: 13 in all. Each member declares a `FormLineage` (which model form: FVS-SN lift, FIA-refit
  form, published trial form, process physiology, elicitation) and a `DataLineage` (which data fitted it: USFS
  calibration data, named FIA EVALIDs, a trial source, owner plots, none). M-FIA starts from FVS-SN covariates
  but re-selects variables and fits its own mortality and ingrowth forms, so M-FVS-SN and M-FIA are two forms
  that share FIA-derived data (ADJ X7 r4). FVS runs only as an offline oracle. *Why:* the snt01 thinning gain
  rides on the mortality flux (k* = 0.452). A family must vary exactly the flux each decision works through,
  and one model cannot. The split keeps shared-data blind spots visible without making certification
  impossible while only FIA-derived data exist.
- **ADR-GROW-03: World-level draws, one tree list per draw at world scale.** A `RealizationSet` has W = 64 world
  draws, each naming a member per axis, a parameter vector and common-mode observation biases, shared by every
  stand in a wood-basket world. At world scale each stand carries R_s = 1 tree list per draw. R_s = 8 is used
  only in single-stand studies and diagnostics (ADJ X7 r2). Ownership totals join on r and are never sampled
  independently. At most 10 axes are quasi-random (Sobol/Owen through the fs-rand lift, whose `MAX_SOBOL_DIM =
  10` is asserted at `fs-rand/src/qmc.rs:31, 83`). The `BeliefSpec` names those 10 in priority order, mechanism
  axes of the decision under study first. The remaining axes draw from keyed Philox streams until UA-FSIM-QMC
  extends the direction numbers (ADJ X7 r3). *Why:* common-mode bias is 99.9% of ownership-scale variance
  (X-B2-5 §5), so draws buy more there than per-stand sampling. R_s = 8 at world scale multiplies memory 8×
  (152 GiB at FS-3) for a per-stand term worth 0.15% relative SD at ownership scale.
- **ADR-GROW-04: Decisions consume certified paired contrasts.** A `RegimeContrast` is certified only if all
  four hold: (1) `sign_mass ≥ 0.8` across W; (2) each mechanism axis it uses is varied by ≥ 2 members; (3) it
  spans ≥ 2 form lineages on those axes inside H_cal (INV-GROW-5); (4) every response card it depends on has a
  band whose two ends give the same sign. Otherwise it renders `indeterminate` with flip margins: mortality
  multiplier k*, the response-band endpoint and the climate class. *Why:* pairing cancels only the errors
  orthogonal to the decision's own mechanism flux (B2 §3.7).
- **ADR-GROW-05: One observation operator.** Synthetic observations in sealed worlds and real-data likelihood
  use one digest-checked `ObservationOperator` spec. *Why:* if they differed, a gym could reward a policy for
  exploiting the synthetic sensor (INV-GROW-7; B3 identifiability probes).
- **ADR-GROW-06: Crate home.** Modules of `fforest-growth` as in §14.1. `inventory` splits to `fforest-belief`
  at M2 and `cards` to `fforest-cards` at M2. `fit` performs no I/O and reads compiled corpora only. *Why:* the
  spine's crate homes win (§S9), and every boundary is written from day one so each split is mechanical.
- **ADR-GROW-07: Response before mortality; 5-year members on an annual clock.** Treatment response is applied
  before density-dependent mortality, unlike FVS, which applies it after (`organon/orgfert.f:7-12`), and the
  order is recorded on the claim.
  - Members fitted to 5-year growth step a full period when the caller asks for one.
  - §27 ticks growth annually (P4 §27.5), so every 5-year member declares the default `PartialCycle` law below
    for a step of Δt ∈ {1, …, 5} years, with τ = Δt/5 (R1 ruling R-11). It is the scaling FVS-SN itself
    applies when its cycle length FINT is not 5 years. Trial validation is OPEN-GROW-11.
  - Survival compounds the member's annual rate: p_Δt = 1 − (1 − p_1)^Δt, so five annual steps at constant
    covariates give exactly 1 − (1 − p_5) (`sn/morts.f:472, 525`).
  - The inside-bark diameter increment is DG_Δt = τ·DG_5 (`sn/morts.f:225, 645`). Small-tree height increment is
    HTG_Δt = τ·HTG_5 (`sn/regent.f:134`, `SCALE = FNT/REGYR` with REGYR = 5). The DBH update outside
    `sn/morts.f` (`base/update.f`) was not read [U].
  - DG_5 and HTG_5 are evaluated on the state at the start of each sub-step, with BA, BAL, SDI and crown ratio
    recomputed every year.
  - Ingrowth is added only at 5-year boundaries; FS-1 planted stands carry planting cohorts instead.
  - Each sub-step returns its own `StepWitness` (INV-GROW-2), so conservation closes every year, not only at
    period ends.
  - A member that declares no law refuses sub-period steps (FFOREST-REF-702). A treatment inside a period
    applies at the next annual boundary and flags `partial-cycle-sensitive` (FVS precedent, `base/ffert.f:106`).
  - *Why:* density-dependent mortality must see the response; annual gym episodes need a deterministic,
    conservation-closing law at M1, not an M1 open question; and following FVS's own variable-cycle scaling keeps
    GATE-GROW-ORACLE-01 parity meaningful. Scaling DDS linearly instead would differ from FVS by 0.014 in of DBH
    after one year at D = 8 in and DG_5 = 1.2 in, most of ORACLE-01's 0.02 in tolerance.
- **ADR-GROW-08: Biological-capital roll-forward at every commit (IW-03).** Per stand × age class × product
  class: closing = opening + growth − mortality − harvest ± remeasurement or reclassification (E211). Extensive
  quantities add exactly. Intensive per-acre quantities carry an area-weighted rule. An unexplained residual is
  a refusal, never a plug. Growth-to-drain is reported by age and product class, never as one ratio (E212).
  *Why:* the same identity serves the gym, real operations and the close (§25), and it exposes liquidation
  dressed as yield.
- **ADR-GROW-09: Concentration is a diagnostic; preference needs held-out skill.** ESS and log Bayes factors
  show that candidates differ in likelihood, not that the best one beats the untreated null. A preferred-family
  claim on an axis issues only when the candidate's held-out paired CRPS and MAE beat both the null and a
  variance-inflated single member on a frozen FIA panel (GATE-GROW-SKILL-01; ADJ X7 r1). *Why:* two members
  keep ESS/N ≥ 0.5 (§14.8), so an ESS/N ≤ 0.5 gate could never pass. With three biased members of equal
  predictive variance, weight concentrates while every member loses to the null (`by_cod.md` §2).
- **ADR-GROW-10: Register before resolve, against pinned snapshots.** Forecasts for FIA plots due for
  remeasurement are registered before the panel is published and resolved against a hashed FIADB snapshot of the
  first publication of the target EVALID (INV-P4; C051/C052, C03). Growth claims beyond H_cal carry
  `CalibrationFlag::NotCalibratable{horizon > ledger history}` (`mining plan:718`). *Why:* FIA revises
  retroactively, and 30-year yield cannot resolve inside the program (MOR P02).
- **ADR-GROW-11: M-FVS-SN is lifted whole, and it is the primary FVS-SN member.** The lift covers large-tree
  diameter growth with the `DGCONS` constant (site index, slope, slope·cos(aspect), slope·sin(aspect), 11
  ecological-unit dummies; `sn/dgf.f:1124-1143`), small-tree growth (`sn/regent.f`), bark, crown and height
  equations, and NVEL R8 volumes and taper. FVS runs only as a subprocess Oracle, and `FVS-SN-Surrogate@digest`
  is only the KILL-GROW-LIFT fallback (R1 ruling R-02).
  - **Site inputs.** The Landbase supplies `StandSite` (§13.4) into `SiteDraw`: area-weighted slope, the two
    aspect vector terms, which feed `sn/dgf.f:1125-1127` directly, and the eco unit. The eco unit comes from
    ECOMAP07 subsections (P5B App. E.2) through the OPEN-LB-6 crosswalk.
  - **Unknown eco unit.** A stand whose eco unit is `unknown` runs only members that do not read it, or is
    refused (FFOREST-REF-700). Sim wedge worlds may carry one declared `Assumed` eco unit until OPEN-LB-6
    closes; real-data fits and calibration never do (R1 ruling R-05).
  - **Validity ceilings.** FVS-SN turns its large-tree bounding off for loblolly, slash, longleaf and shortleaf
    pine (`DBHLOW = 998` for LP, SA, LL, SP; SN overview Table 4.7.1.8; C072/C073, claim C073 VERIFIED by
    audit AUD03b). The overview calls that size range data-sparse. So the lift, and any surrogate, carries
    explicit DBH, BA and SDI ceilings in its `ValidityBox`, set from the member's fitting support
    (OPEN-GROW-17). INV-GROW-4 and G-VBOX then apply. Site index, the `PLANT`/`MANAGED` flag and SDImax are
    harness-owned and never agent-settable (P4 FFOREST-REF-621).
  - **Density release is bounded, but by more than a BA-only reading suggests** (MOR C072, PARTIALLY_SUPPORTED
    and corrected by audit AUD03b).
    - DDS carries both `PLTB·BA` and `PNTBL·PBAL` (`sn/dgf.f:295-296`; for LP, species index 13,
      PLTB = −0.003408 and PNTBL = −0.004184, `:579-603`).
    - Releasing BA from 120 to 0 multiplies a dominant tree's DDS (PBAL near 0) by at most e^(0.003408·120) =
      ×1.505.
    - A suppressed tree whose PBAL also falls from about 120 to 0 gains up to ×1.505 × e^(0.004184·120) = ×2.49.
    - The code floors a zero BA at 25 (`sn/dgf.f:270`).
    - The no-runaway-growth null still holds, because the density terms are exponentials of linear terms in
      non-negative variables.
    - The box therefore states BA and PBAL release limits jointly, from the member's fitting support: post-thin
      residual BA, and per-record PBAL against the stand BA it was fitted under. It does not read release
      as a BA ceiling alone (OPEN-GROW-17).
  - Third-party components embedded in FVS are not lifted until audited (OPEN-GROW-13).
  - *Why:* a parity gate against a lift that omits the site constant compares two different models (X7 E-06;
    ADJ X7 r5). An unbounded lift would reopen PX-05, out-of-domain growth, inside the Rust kernel (P4 §27.13;
    tripwire §27.11).
- **ADR-GROW-12: Tree records live in one CSR slab per world (R1 ruling R-12; idea-wizard I-27).**
  `WorldTreeSlab` holds every tree list of a world as fixed-width SoA columns, with a `list_offsets` index over
  (r, j, stand). The columns take 27 B per record, with origin, defect and damage packed into codes whose
  meanings live in cards. Kernels borrow a zero-copy `StandView` over one slice.
  - Each stand slice reserves capacity slack. A step that changes a stand's record count beyond it (planting
    after a final harvest, or ingrowth at a 5-year boundary) writes a compacted slab into a second buffer in one
    sequential pass, keeping records in canonical (r, j, stand, rec_id) order (INV-GROW-17).
  - That pass is 13.5 MB for one FS-1 truth world-arm, and its cost counts inside GATE-GROW-COST-01a.
  - Memory figures are DERIVATION until COST-01a measures them (§14.1).
  - *Why:* per-stand `Vec`s cost 1.44M heap allocations per 64-draw FS-1 world. The slab makes checkpointing and
    INV-GROW-1 hashing sequential passes over 10 buffers.
- **ADR-GROW-13: `fforest-growth` is physical; value enters through the caller (R1 ruling R-13).** Growth
  contrasts and projections are stated in `PhysicalCurrency` (cubic, green tons, the product envelope, biomass
  carbon stock).
  - A valued contrast takes a `ContrastEvaluator<V>` from the caller. `fforest-market::regime` supplies cash
    and LEV evaluators from §19–§20 prices (`fforest regime compare`, §15.7). `fforest-carbon` supplies
    registry-pool evaluators from M3.
  - The evaluator's digest enters the contrast hash.
  - *Why:* `fforest-market` depends on `fforest-growth` (§S9), so growth naming a price deck or a carbon
    protocol would create a back-edge. Mechanism axes stay physical whatever V is (INV-GROW-10).

### 14.4 Types and interfaces (DESIGN)

```rust
// fforest-growth::state (ADR-GROW-12; R1 R-12). 10 buffers per world; 27 B per record.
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
pub struct StandBeliefRef { pub stand: StandId, pub cut: EvidenceCutId, pub spec: SpecHash,
                            pub set: RealizationSetId }                        // §15 RegimeColumn input
// fforest-growth::families
pub enum FluxAxis { DiameterGrowth, HeightGrowth, BackgroundMortality, MaxDensity, Ingrowth,
                    Response(TreatmentKind), Climate }
pub enum TreatmentKind { SitePrep, Herbicide, FertilizeNP, Genetics, PlantingDensity, Thin, Prune }
pub enum FormLineage { FvsLift { variant: Variant }, FiaRefitForm { spec: FormSpecHash },
                       TrialPublished { source: SourceRef }, ProcessPhysiology, Elicited { protocol: RuleId } }
pub enum DataLineage { UsfsCalibration { variant: Variant } /* [U] */, Fia { snapshot: PopEvalHash,
                       evalids: EvalSetHash }, Trial { source: SourceRef }, OwnerPlots { set: CorpusId }, None }
pub struct AxisMember { pub axis: FluxAxis, pub id: MemberId, pub form: FormLineage, pub data: DataLineage,
                        pub validity: ValidityBox, pub card: CardRef, pub evidence: EvidenceClass }
pub struct SiteDraw { pub site_index: ClaimRef, pub slope_permille: u16,     // from Landbase StandSite
                      pub slope_cos_aspect_permille: i16, pub slope_sin_aspect_permille: i16,  // DGCONS terms
                      pub eco_unit: Known<EcoUnitCode> }                      // (ADR-GROW-11; R1 R-10)
pub struct ValidityBox { pub site_index: Interval, pub age_y: Interval, pub dbh_in_max: f32,
    pub ba_ft2_ac: Interval, pub sdi_max: f32,          // explicit ceilings (ADR-GROW-11; OPEN-GROW-17)
    pub release: ReleaseHull,                           // joint (ΔBA, ΔPBAL) seen in the support (MOR C072)
    pub regimes: RegimeClassSet, pub climate: ClimateClassSet, pub support: SupportRef }
pub struct GrowthFamily { pub id: GrowthFamilyId,           // BLAKE3(axes, weights, sealed hashes)
    pub axes: Vec<(FluxAxis, Vec<(MemberId, Weight)>)>,
    pub sealed: Vec<SealedMemberHash> }                      // contents held by fforest-sealer (INV-P1)
pub struct ResponseCard { pub treatment: TreatmentKind, pub form: ResponseForm, pub band: Interval,
    pub duration_y: u16, pub validity: ValidityBox, pub source: SourceRef, pub evidence: EvidenceClass }
pub enum ResponseForm { DdsMultiplierPath(Vec<(u16, f32)>), HtMultiplierPath(Vec<(u16, f32)>),
                        SiteIndexShift(f32), SurvivalShift(f32), MaxDensityShift(f32) }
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
pub struct BeliefSpec { pub cut: EvidenceCut, pub family: GrowthFamilyId, pub priors: PriorSetRef,
    pub obs_models: Vec<ObsModelRef>, pub seed_root: SeedRoot, pub w_world: u16,   // 64
    pub r_stand: u8,                            // 1 at world scale; 8 only in single-stand studies
    pub qmc_axes: Vec<FluxAxis> }               // <= 10, priority order; other axes on keyed Philox
pub struct RealizationSetId(pub [u8; 32]);                   // BLAKE3(BeliefSpec); joins prices, hazards on r
pub enum Evidence { CruisePlot { design: CruiseDesign, tally: TallyRef },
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
    pub data_overlap: Known<Ratio>,          // shared (state, EVALID) share across members (G-LINEAGE; R1 R-22)
    pub flip_margin: Vec<FlipMargin>, pub certified: bool }
pub struct FamilyUpdate { pub axis: FluxAxis, pub corpus: CorpusId,
    pub ess_over_n: f32, pub log_bf: Vec<(CandidateId, f64)>,            // diagnostics only
    pub skill: Vec<(CandidateId, SkillTest)>, pub preferred: Option<CandidateId> }
pub struct SkillTest { pub panel: SnapshotDigest, pub clusters: u32, pub score: Score,  // Crps | Mae
    pub vs_null: PairedBound, pub vs_inflated_single: PairedBound }     // preferred only if both lower > 0
pub struct PairedBound { pub mean_reduction: f64, pub lower_95_holm: f64 }
pub struct AgeProductCell { pub stand: StandId, pub age_class: u8, pub product: ProductClass }
pub struct RollForward { pub cell: AgeProductCell, pub period: Period, pub opening: Qty, pub growth: Qty,
    pub mortality: Qty, pub harvest: Qty, pub remeasure: Qty, pub closing: Qty }   // exact identity
```

- **Persisted.** `BeliefSpec`, `EvidenceCut`, `GrowthFamily`, `AxisMember`, `ResponseCard`, `FamilyUpdate`,
  `RollForward` and the evidence events (FMT-BELIEF-1). Tree lists, stand tables and yield tables are cached
  projections with receipts, never persisted as authority.
- **Layers (mining Strata L0–L4 adapted, B2 §6.2).** L0 evidence (append-only, authority), L1 structure (stands
  and cohorts from the Landbase, treatment history), L2 family (axes, members, weights, lineage, validity), L3
  cards (capped at Estimated or ModelledCalibrated), L4 projections (content-addressed, regenerable, not
  authority).
- **Growth family per flagship (DESIGN; B2 §6.5).**

| Axis | FS-1 loblolly members (lineage) | FS-2 Douglas-fir/hemlock and BC (BC data: OPEN-GROW-6) |
|---|---|---|
| Diameter growth | M-FVS-SN lift (`sn/dgf.f:290-328`; `DGCONS` `:1124-1143`; small trees `sn/regent.f`); M-FIA form on Gulf South EVALIDs | M-FVS-PN/WC lift; M-ORG (OC/OP lift); M-FIA-West; M-FIA-BC on BC ground plots [DIGEST]; VDYP and TIPSY only as External Oracle (E283) |
| Height growth | FVS-SN height equations; FIA site-tree refit (`SITREE`, `SICOND_FVS`) | FVS-PN; ORGANON; BC site-index curves [U] |
| Background mortality | FVS-SN logistic (`sn/morts.f:504`); FIA refit | FVS-PN; ORGANON; FIA-BC |
| Maximum density | SDImax band from FVS (`sn/morts.f:12-15, 334`) and FIA (`SDIMAX_RMRS`) | same pattern |
| Ingrowth / regeneration | planting cohort plus Elicited survival card; FIA ingrowth for natural stands | FIA ingrowth (hemlock); RESULTS-reported regeneration as evidence (E259) |
| Response (fertilize N+P, herbicide, site prep, genetics, density) | cards from published trials or equations [U]; Elicited band until sourced (§15) | fertilize: no wired model (`organon/orgfert.f:6`; `base/ffert.f:117`) → OPEN-GROW-2 |
| Climate | stationary against a 3-PG-lite modifier (ProcessPhysiology) | same |

- **Observation operators and assimilation (DESIGN; B2 §6.6).** Measurements are plan actions with costs, and
  each has an error model in `registries/measurements.toml` with `confounds_with` and `separating_measurement`
  fields (IW-07; E044). Missing coverage is `not_observable`, never zero (E021).

| Evidence | Operator (simulate ⇄ log-likelihood) | Updates | Result class |
|---|---|---|---|
| Cruise plot (prism or fixed radius) | design-based sampling of records; cruiser bias from the world draw | at R_s = 1, the stand's records are regenerated per world draw from the tally, conditional on that draw's cruiser bias; at R_s = 8 (single-stand studies), reweight, then resample and jitter when ESS < R_s/2 | Measured at plot, Derived at stand |
| Lidar area-based metrics (MVC-1+; tree detection: OPEN-GROW-9) | height percentiles from records plus canopy model; regression card | stand particles | Derived (card Estimated) |
| Scale ticket | removed records → bucked logs → green tons through moisture and SG-basis claims (§8) | population biases only with a separating measurement, else FFOREST-REF-704 | Measured (tons), Derived (volume) |
| Harvester stems | per-stem DBH, length, logs | taper and defect cards; separates cruise bias | Measured |
| FIA pair | population likelihood over members and parameters, fuzz-aware covariates | family weights on untreated axes only | ModelledCalibrated, with a calibration record |
| TreeMap cells | prior over records from imputed plots over the stand's coverage | prior only | Transferred |
| Treatment record | applies a response card | state transition | inherits the card's class |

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
- **Cost (DERIVATION; B2 §6.12, X-B2-5 §6, ADJ X7 r2; R1 ruling R-03).** P4 §27.14 owns the request
  workload: world_arms = n × C × A, and W_request = world_arms × (t_step + t_buck + t_score) × (1 + d) +
  M × t_table + t_fixed. No continuation is stepped inside a request, because the terminal mark reads a V_cont
  table built once per truth member (P4 §27.9, ADR-GYM-05). This section owns the per-record terms, and
  GATE-GROW-COST-01a measures them:
  - **c_rec**, truth stepping per record-year. The planning budget is 100 ns, with the per-cycle DBH sort,
    stand BA/SDI, `lift::det` transcendentals, `StepWitness` and slab rebuilds included. So t_step = S × R × H
    × c_rec is 1.5 s for one FS-1 world-arm at H = 30 (2,500 stands × 200 records) and 2.15 s at H_max = 43.
  - **c_buck**, bucking per stem: 2.0 µs (X-B2-1 measured 1.94–2.02 µs, synthetic). Each record is bucked about
    1.5 times per 30 years [U] (`b2_family_arith.py:141`), so t_buck = S × R × 1.5 × (H/30) × c_buck. That is
    1.5 s at H = 30 and 2.15 s at H = 43, equal to t_step, which is P4's planning value. One record costs
    6.0 µs of stepping plus bucking per 30-year episode.
  - **t_table**, one V_cont table per truth member: G × (R × H_c × c_rec + R × K × c_buck). Here G is the table's
    cells, H_c the continuation projection years and K the harvest ages bucked per cell. All three come from
    the task's `ContinuationSpec`, sized by P4's V_cont reference grid (G = 975 cells, H_c = 60, K = 9; §27.14).
    Price classes share one physics step, so stepping per cell is an upper bound. COST-01a measures t_table on it. M × t_table is P4's term.
  - **At P4's reference sizes** (C = 4, A = 6), physics is world_arms × (t_step + t_buck):

    | Request | n | World-arms | H = 30 | H_max = 43 |
    |---|---|---|---|---|
    | 80-pair floor | 80 | 1,920 | 1.60 core-h | 2.29 core-h |
    | i = 1, joint 80% (reference) | 391 | 9,384 | 7.82 core-h | 11.21 core-h |

    The 800-arm kernel slice (80 worlds × 5 classes × 2 arms, H = 30) is 2,400 core-s, or 66.7 s on 36 cores.
    Stepping a 60-year continuation inside each of its arms would make it 800 × 2,500 × 200 × 90 y of stepping
    plus bucking, 200 s on 36 cores, above the 120 s cap. The V_cont table removes that term.
  - **Actor belief rollout**, costed separately. One FS-1 rollout (W = 64, R_s = 1) takes 96 s single-thread or
    2.7 s on 36 cores at H = 30, and 138 s at H = 43. One rollout per world-arm of the reference request would
    cost 359 core-h, 32× its physics. So confirmation actors consume cached `RegimeColumn` tables, and rollouts
    run at decision epochs only.
  - **Single-stand study.** W × R_s = 64 × 8 = 512 tree lists × 30 y takes 0.31 s single-thread.
  - **Memory:** 0.80 GiB per 64-draw FS-1 world at R_s = 1 and 27 B per record; 16.1 GiB for FS-3 at 2M ac. This
    is DERIVATION until COST-01a measures it (OPEN-GROW-16).
  - **Runtime grain:** one region task per world or replicate, with synchronous stand loops inside (INV-CX).

### 14.5 Invariants and guards

- **INV-GROW-1 Projection, not authority.** A tree list is never authority. P2 §12.4 owns the determinism
  classes (R1 ruling R-14):
  - Tree-list regeneration and known-answer worlds are BitwisePortable. Regenerating a list from
    `(EvidenceCut, SpecHash, seed)` reproduces its digest bit-for-bit on x86_64-linux and aarch64-darwin (E039).
  - Confirmation runs are DeterministicPerIsa or stronger, never ThreadVariant (P2 INV-DET-2).
  - The growth kernel has one math path. Transcendentals (`exp`, `ln`, `pow`) go only through `lift::det`,
    `det/extended.rs` included (P5A lift L-02). Storage is f32, accumulation f64 in fixed order.
  - If GATE-GROW-COST-01a fails on the `det` path alone, a per-ISA math path may serve confirmation worlds only.
    The receipt records it with the target triple. It never serves tree-list regeneration or known answers.
- **INV-GROW-2 Conservation witness.** Every step returns a `StepWitness`, with |residual| ≤ 10⁻⁶ relative per
  product class, or the step is refused.
- **INV-GROW-3 Pairing.** Paired contrasts join on r. Independent sampling of two regimes is refused.
- **INV-GROW-4 No extrapolation.** A member outside its validity box contributes no draw and the renormalization
  is logged. If every member of an axis is outside, the result is refused, never extrapolated. The box includes
  explicit DBH, BA and SDI ceilings and joint BA/PBAL release limits, whatever the member's own bounding does
  (ADR-GROW-11).
- **INV-GROW-5 Form-lineage diversity.** A certified contrast, or a decision-facing level inside H_cal, spans
  ≥ 2 form lineages on each mechanism axis it uses; otherwise it renders `indeterminate`. Data lineage is
  recorded and reported, and does not by itself block certification (ADJ X7 r4). Beyond H_cal, levels carry
  `NotCalibratable` (G-HCAL).
- **INV-GROW-6 Disaggregation.** A response card from a stand-level model is applied to records only if the
  disaggregated list reproduces the card's stand-level response within its band (property test).
- **INV-GROW-7 One operator.** Synthetic generation and real likelihood use one digest-checked operator spec.
- **INV-GROW-8 Fuzz-aware covariates.** FIA covariates are taken on grids coarser than the fuzz radius (≥ 2 km).
  Swapped private plots get county-level covariates only (OPEN-GROW-4). Plot matching to lidar or NAIP is refused
  (INV-LB-4).
- **INV-GROW-9 No unlabelled board feet.** FVS `BdFt` is imported only with a declared log rule. Otherwise board
  feet are recomputed from bucked logs under typed rules (§8; the FVS-SN rule is OPEN-GROW-5).
- **INV-GROW-10 Derived mechanism axes.** A contrast's `mechanism_axes` come from its flux decomposition, never
  from the caller.
- **INV-GROW-11 Order recorded.** Responses apply before mortality, and the claim records the order.
- **INV-GROW-12 Oracle isolation.** The FVS binary and its outputs never enter a Cargo graph. Oracle fixtures are
  never regenerated from FrankenForestry output (E042).
- **INV-GROW-13 Roll-forward identity.** The ADR-GROW-08 identity holds exactly, at declared granularity, at
  every commit.
- **INV-GROW-14 No preference from concentration.** `FamilyUpdate.preferred` is `None` unless both paired
  held-out skill bounds pass: against the null and against the variance-inflated single member (ADR-GROW-09).
  ESS/N and log Bayes factors never set it.
- **INV-GROW-15 QMC dimension cap.** A `BeliefSpec` with more than 10 `qmc_axes` is rejected at construction.
  Axes outside the list draw from keyed Philox streams, and the split is part of the spec hash.
- **INV-GROW-16 Physical core.** No `fforest-growth` type names a price, price deck, LEV or carbon protocol.
  Valued contrasts take a caller-supplied `ContrastEvaluator<V>` whose digest enters the contrast hash
  (ADR-GROW-13). `xtask` checks that `fforest-growth` has no dependency edge to `fforest-market` or
  `fforest-carbon`.
- **INV-GROW-17 Canonical slab order.** A `WorldTreeSlab` keeps records in (r, j, stand, rec_id) order after every
  rebuild. Its digest therefore does not depend on rebuild history, capacity slack or thread count.
- **G-LINEAGE.** Applies INV-GROW-5 at render time.
  - It adds `form-lineage-monoculture` when certification fails on form.
  - It adds `data-lineage-monoculture` as a visible flag when every member shares one data lineage.
  - Every contrast reports `data_overlap` (R1 R-22): the Jaccard share of (state, EVALID) pairs common to the
    FIA-fitted members on its mechanism axes. It is `unknown`, never 0, when a member's data lineage is
    unrecorded (`UsfsCalibration` [U]).
- **G-HCAL.** Beyond the longest horizon with a passing holdout (H_cal; TARGET 10 years at M1), claims carry
  `NotCalibratable` and are never presented as calibrated.
- **G-VBOX (IW-06).** Stand-years outside a member's or card's validity box are counted for the truth member
  and the advisor. Value earned in them is reported separately as `indeterminate` and excluded from
  qualification.
- **Detectors handed to §27 (DESIGN; B2 §6.10).**
  - `mortality-capture`: more than 60% [TARGET, to be calibrated on planted exploits] of a policy's gain over
    baseline comes from avoided modelled mortality.
  - `validity-edge`: stands are driven into the outer 10% of a member's box, or outside it, where members
    disagree.
  - `treatment-response-sensitive`: the gain changes sign across a response band.
  - `partial-cycle-sensitive`: the gain depends on event timing within a 5-year period.
  - `form-lineage-monoculture`: the gain is certified by members of one form lineage only.
  - `data-lineage-monoculture`: every member behind the gain was fitted to the same data (flag, not a block),
    shown with its `data_overlap`.
  - Planted exploit for GATE-GYM-FAM-01: the actor's model carries the FVS-SN binary plantation dummy while
    truth has a density-dependent response. An in-model winner that plants at extreme density must lose under
    truth, and `validity-edge` or `treatment-response-sensitive` must fire.

### 14.6 Refusals (FFOREST-REF-700…713; 707 and 713 retired)

| Code | Name | Trigger | Fix offered in `next_actions` | Exit |
|---|---|---|---|---|
| FFOREST-REF-700 | NoClaimInDomain | every member of an axis lies outside its validity box | narrow the request, or add a member or card with that box | 3 domain-law refusal |
| FFOREST-REF-701 | GrowthStepResidual | step residual above 10⁻⁶ relative | report the member and stand; kernel defect, not user error | 8 verification failure |
| FFOREST-REF-702 | PartialCycleUnsupported | sub-period step or event on a member that declares no `PartialCycle` law (ADR-GROW-07) | step full periods, or use a member that declares the law | 3 domain-law refusal |
| FFOREST-REF-703 | UnpairedContrast | two regimes evaluated on independent draws | evaluate both on one `RealizationSetId` | 3 domain-law refusal |
| FFOREST-REF-704 | NonIdentifiable | reconciliation without a separating measurement | the named measurement: re-cruise at harvest or harvester stem files | 3 domain-law refusal |
| FFOREST-REF-705 | UnlabelledBoardFeet | board feet without a log rule | declare the rule, or recompute from bucked logs | 3 domain-law refusal |
| FFOREST-REF-706 | ProjectionIsNotEvidence | a projection edited, or submitted as evidence | submit the underlying observation; projections regenerate | 3 domain-law refusal |
| FFOREST-REF-707 | Retired (R1 R-04) | raw FIA tree rows summed across evaluations, or a query without `EVALID` (E254) → P5B FFOREST-REF-257 FiaEvalidAggregationError (§33.6) | select one EVALID, or use the population estimator | 3 (257) |
| FFOREST-REF-708 | MechanismAxesDeclared | caller supplies a contrast's mechanism axes | omit them; they derive from the flux decomposition | 3 domain-law refusal |
| FFOREST-REF-709 | OracleOutputAsEvidence | FVS output offered as evidence or as a card source outside testpit | use it as a parity fixture only | 3 domain-law refusal |
| FFOREST-REF-710 | DisaggregationMismatch | INV-GROW-6 fails at card admission | re-fit the disaggregation, or keep the card stand-level only | 8 verification failure |
| FFOREST-REF-711 | RollForwardResidual | commit breaks the roll-forward identity | book the missing flow (harvest, mortality, reclassification) | 3 domain-law refusal |
| FFOREST-REF-712 | PreferredFamilyUnsupported | preferred-family claim requested without passing skill bounds | run `fforest growth skill test` against the null and the inflated single member on a frozen panel | 3 domain-law refusal |
| FFOREST-REF-713 | Retired (R1 R-04) | FIA forecast resolved against an unpinned snapshot → P5B FFOREST-REF-258 VintageOrRevisionConflict (§33.6), also at fit-corpus construction: a `FiaPairCorpus` needs its `POP_EVAL` hash | resolve against the pinned first-publication `snapshot_sha256` of the target EVALID | 6 (258) |

P2 §9.5's FFOREST-REF-101 ConservationResidual is the generic conservation refusal (exit 8). P3A's specialised
codes fire in its place, never beside it: 130 LandbaseNotConserved (§13.6, exit 8), 701 GrowthStepResidual
(exit 8) and 711 RollForwardResidual (exit 3, a missing booking).

### 14.7 Verbs and agent ergonomics

| Verb | Key flags | Result | Milestone |
|---|---|---|---|
| `fforest inventory cut` | `--as-of <t>` | `EvidenceCutId` | M0 |
| `fforest inventory assimilate` | `--cut <id> --evidence <ref>...` | new cut, ESS per stand, regenerated projections | M0 |
| `fforest inventory show` | `--stand <id>\|--ownership --quantity ba,tpa,vol --support stand\|ownership` | ensemble claims with class, H_cal flag, vintage | M0 |
| `fforest growth project` | `--stand <id> --cut <id> --regime <id> --horizon 30y --currency cubic\|tons\|envelope\|biomass` | physical projection receipt, `StepWitness` digests, validity report; priced views use `fforest regime compare` (§15.7) | M0 |
| `fforest growth contrast` | `--stand <id>\|--type <t> --a <regime> --b <regime> --currency cubic\|tons\|envelope\|biomass` | physical `RegimeContrast`: sign mass, flux decomposition, lineages, `data_overlap`, flip margins, certified or indeterminate | M1 |
| `fforest growth validity` | `--stand <id> --regime <id>` | stand-years outside each box; out-of-domain share | M1 |
| `fforest growth family show` | `--axis <a>` | published members, weights, lineages; sealed members as hashes only | M0 |
| `fforest growth skill test` | `--axis <a> --panel <snapshot> --against null,inflated-single --score crps,mae` | `FamilyUpdate`: ESS/N and log BF (diagnostic), paired skill bounds, preferred or none | M1 |
| `fforest growth fit` | `--corpus <id> --member M-FIA --recover` | card with calibration record; parameter-recovery report | M1 |
| `fforest growth forecast register` | `--panel <state,evalid> --snapshot <digest>` | registered forecasts for plots due for remeasurement | M1 |
| `fforest inventory reconcile` | `--units <id>... --chain cruise,scale,mill` | joint bias estimates, or FFOREST-REF-704 naming the separating measurement | M1 |
| `fforest inventory rollforward` | `--period <p> --by age,product` | roll-forward table; growth-to-drain by age and product class | M1 |
| `fforest inventory drain` | `--by age,product` | drain against normalized age-class capacity (IW-03) | M1 |
| `fforest inventory voi` | `--measurement cruise\|recruise\|lidar --stands <ids> --decision <card>` | value of information under the card's own decision rule, net of cost; OPEN without an observation model | M2 |

- **What the agent sees.** Envelope fields `realization_set`, `spec_hash`, `evidence_cut`, `calibration_flag`,
  `h_cal`, `validity{in, out_share}`, `forms`, `data_lineages`, `certified`, `flip_margins`, `ess`,
  `preferred` and `next_actions`. For example, an Indeterminate contrast returns: "certified=false:
  Response(FertilizeNP) band [−4%, +11%] crosses zero → buy trial evidence (OPEN-GROW-1) or compare on a
  currency the card does not drive".
- **May.** Build cuts; assimilate recorded or synthetic evidence; project and contrast; propose cards and fits,
  which enter quarantine; buy measurements as plan actions in Sim and Shadow.
- **May not.** Edit projections; read sealed members (INV-P1); import FVS output as evidence; sum across
  EVALIDs; declare mechanism axes; claim a preferred family from weight concentration; treat beyond-H_cal levels
  as calibrated; run per-world belief rollouts inside a confirmation request (they read cached tables); set site
  index, the `PLANT`/`MANAGED` flag, SDImax or any other model parameter (P4 FFOREST-REF-621).

### 14.8 Gates and kills

Milestones are the spine's. The B2 month a gate was planned for is given in brackets.

| Gate | Claim type | Milestone | Rule | Arithmetic |
|---|---|---|---|---|
| GATE-GROW-ORACLE-01 | Parity | M0 [month 2] | M-FVS-SN against pinned FVS-SN (subprocess) on snt01 runs 0–2 plus 50 synthetic planted-loblolly stands spanning slope, aspect, all 11 ecological units and a small-tree cohort (`DGCONS`, `regent.f`); NVEL R8 volumes; `NOTRIPLE`, random error off, responses off; validity box disabled for parity. Per cycle, stand TPA, BA and TCuFt within 0.5%; per record, DBH within 0.02 in over 10 cycles. Annual law (ADR-GROW-07): the same stands against FVS-SN run at a 1-year cycle, same tolerances [U: that SN accepts a 1-year cycle is checked when fixtures are generated]. If SN refuses one, five annual lift steps must match one 5-year step within 2% stand BA and TCuFt, untreated [TARGET]. Box: a planted long-rotation, heavy-thin fixture that drives records past the DBH ceiling and the BA/PBAL release limits is reported out of box in 100% of its stand-years (G-VBOX) | Deterministic. The tolerance exists because FVS uses default single-precision `REAL` (`sn/dgf.f:129-134`) and the lift uses f64 `lift::det` math |
| GATE-GROW-RECOVER-01 | Known answer | M0 [month 2] | 100 replicate datasets simulated from M-FVS-SN on FIA's design; PASS if ≥ 90 have every target coefficient within 2 SE | P(PASS \| calibrated, p = 0.954) = 0.994; P(PASS \| p = 0.85) = 0.099; P(PASS \| p = 0.80) = 0.006 (X-B2-5 §4) |
| GATE-GROW-SBC-01 | Known answer | M0 [month 3] | Simulation-based calibration of stand assimilation: 1,000 planted stands × 10 quantities; rank uniformity by χ² at α = 0.01/10 per quantity | Family-wise false fail ≤ 1% by construction |
| GATE-GROW-COST-01a | Performance (world scale) | M0 [month 3] | Measures P4 §27.14's per-record terms on the reference host, at R_s = 1, with no stepped continuation. (1) c_rec, truth stepping with the per-cycle DBH sort, stand BA/SDI, `lift::det` transcendentals, `StepWitness` and slab rebuilds: ≤ 100 ns per record-year. (2) c_buck ≤ 2.0 µs per bucked stem, so t_buck ≤ t_step at 1.5 buckings per record per 30 y. (3) t_table per truth member on the fixture's reference V_cont grid: measured and reported. (4) Bytes per record: measured and reported (OPEN-GROW-16). Scaling: the 800-arm FS-1 kernel slice (80 worlds × 5 classes × 2 arms, H = 30) ≤ 120 s on 36 cores | The slice is 2,400 core-s, 66.7 s at ideal scaling, so the cap needs parallel efficiency ≥ 0.556. At planning values the reference request (n = 391, C = 4, A = 6, H_max = 43) is 11.21 core-h of physics (P4 §27.14). This gate (M0) measures the kernel terms; P4's GATE-GYM-COST-01 (M2) measures whole requests against the formula built from them, with a 22.4 core-h cap on the reference request |
| GATE-GROW-COST-01b | Performance (single stand and actor) | M1 | Single-stand study (W × R_s = 512 tree lists × 30 y) ≤ 1 s single-thread; FS-1 actor belief rollout (W = 64, R_s = 1) ≤ 10 s on 36 cores [TARGET] | 0.31 s and 2.7 s at 100 ns per record-year (§14.4 cost) |
| GATE-GROW-HOLDOUT-01 | Reconciliation (real data) | M1 [month 6] | Time-split FIA, planted loblolly (`STDORGCD = 1`, `FORTYPCD = 161`), multi-state Gulf South (TX, LA, MS, AL), pinned `POP_EVAL` snapshot. The training cut holds only evaluations published by its as-of date (FIA lag 6.8–14.4 months). Strata: two weather epochs on the Daymet water-balance index below, frozen before any holdout is read. PASS if pooled 80% coverage (n_eff ≥ 200) is in [0.72, 0.88] and each epoch (n_eff ≥ 100) is in [0.70, 0.90] | Pooled: P(in band \| 0.80) = 0.996, \| 0.65 = 0.021, \| 0.95 < 0.001. Per epoch at n_eff = 100: P(in band \| 0.80) = 0.992, \| 0.65 = 0.173. Union bound: P(PASS \| 0.80) ≥ 0.979; P(PASS \| 0.65) ≤ 0.021. n_eff = 200 needs ≈ 380 pairs in ≥ 38 counties at 10 per county and ICC 0.1 [U] (X-B2-4) |
| GATE-GROW-SKILL-01 | Reconciliation (real data) plus planted known answers | M1 [month 6] | Replaces GATE-GROW-FAMILY-01 (ADJ X7 r1); see below | See below |
| GATE-GROW-NULL-01 | Reconciliation (real data) | M1 [month 6] | Best candidate against the null on held-out planted panels, C ≥ 30 county clusters, σ from a pilot on pre-2015 panels: PASS if mean − 1.645·σ/√C > 10% MAE reduction; KILL if mean + 1.645·σ/√C < 10%; otherwise LIMBO | See below |
| GATE-GROW-RECON-01 | Known answer (sealed worlds) | M1 [month 6] | Three probes. (1) Recover a planted +8% cruise bias within ±3% from 40 harvested stands with re-cruise. (2) Return FFOREST-REF-704 when a growth bias is also planted and no separating measurement exists. (3) Plant a cruise bias together with a systematic moisture/SG conversion bias: return FFOREST-REF-704 when only re-cruise and scale tickets exist, and recover both only when stem-volume or moisture-basis samples are supplied (ADJ X7 r7) | (1) P = 0.961 at n = 40 (0.856 at n = 20); 40 FS-1 stands ≈ 0.45 years of final harvests (X-B2-4). (2) and the refusal half of (3) are structural (rank of the design) and required in 100% of planted cases. The recovery half of (3) is OPEN-GROW-15 |
| GATE-GROW-ROLL-01 | Known answer | M1 | Roll-forward identity exact on 10⁴ random worlds; a planted unbooked harvest, unbooked mortality reclassification and double-booked removal each return FFOREST-REF-711 (IW-03) | Deterministic; 3/3 planted and 10⁴/10⁴ identities required |
| GATE-GROW-CONTRAST-01 | Reconciliation across the family | M2 [month 12] | 100 stand types in 20 strata (5 regime contrasts × 4 dominant mechanisms: accretion, mortality, response, climate) × 5 types. Statistic: stratum-weighted certified-sign share. PASS ≥ 0.88, KILL < 0.75. A stratum below 3/5 is named, and its decisions render Indeterminate whatever the pooled result (ADJ X7 r7) | Beta-binomial over strata (20,000 trials, seed 20261128; DERIVATION). Within-stratum ICC ρ = 0 / 0.1 / 0.3: P(PASS \| 0.90) = 0.80 / 0.76 / 0.72; P(PASS \| 0.80) = 0.025 / 0.046 / 0.091; P(KILL \| 0.70) = 0.84 / 0.79 / 0.745. ρ comes from a pilot, and the thresholds are restated before first run if ρ > 0.3 |

- **GATE-GROW-HOLDOUT-01 weather epochs (R1 ruling R-22; closes OPEN-GROW-14).** Daymet V4 R1 is in MVC-0 (T1,
  1 km, 1980–2024; P5B §33.8 and App. E.3), so the index needs no new source.
  - **Index.** For each FIA remeasurement pair, D is the mean, over the calendar years of its remeasurement
    interval, of the county's annual climatic water balance P − PET. P is Daymet `prcp`. PET is Hargreaves
    temperature-based PET from Daymet `tmin`, `tmax` and extraterrestrial radiation. Both are aggregated over
    the county's Daymet cells (county-safe support, INV-GROW-8).
  - **Where it is computed.** `fforest-ingest::compile` computes D into the `FiaPairCorpus`; `fit` only reads it.
  - **Breakpoint.** The median of D over the frozen panel's pairs, computed from weather and pair dates only,
    before any growth outcome is read. Epoch 1 is below the median (drier); epoch 2 is at or above it.
    Splitting at the pair median, not at a climatological median, keeps both epochs near half the panel, which
    the per-epoch n_eff ≥ 100 rule needs.
  - **Gaps.** A pair whose interval runs past the mirrored years has D `unknown`. It is left out of the epoch
    strata, not assigned, and the count is reported.
- **GATE-GROW-SKILL-01 (replaces GATE-GROW-FAMILY-01; ADJ X7 r1; `by_cod.md` §2).** The old gate passed at
  ESS/N ≤ 0.5. With FS-1's two-member untreated axes ESS = 1/Σw² ≥ 1, so ESS/N ≥ 0.5 always (0.5499 at a 20:1
  Bayes factor) and the gate could never pass. With more members it could pass while every member was poor.
  The replacement has three parts, all required.
  1. *Diagnostics, reported and never sufficient.* ESS/N and log Bayes factors per untreated axis after the
     time-split update. Moving weight needs 150–1,139 pairs at a 10% member disagreement (X-B2-5 §2).
  2. *Preferred-family claim.* For each candidate X on axis a (up to three members and their mixture), compute
     county-cluster paired held-out reductions in CRPS and in MAE on the frozen HOLDOUT-01 panel, which is
     digest-pinned before the update. Compute them against two comparators: the null (age × site class ×
     origin mean, §14.8 NULL-01) and the best single member with calibrated variance inflation. A claim issues
     only if the one-sided 95% lower bound, Holm-corrected across the candidates tested, exceeds 0 against both
     comparators on both scores. When no candidate beats a comparator, this bounds the family-wise false-claim
     rate at 0.05 by construction.
  3. *Planted cases, run before the real-data run.*
     - (a) Three members with relative 5-year growth biases of +15%, +20% and −25% and equal predictive
       variance, each worse than the null: PASS if at most 9 of 100 replicate panels issue a preferred-family
       claim. At the 0.05 design rate, P(PASS) = 0.972 (exact binomial). A concentration rule fails this case:
       in a 400-replicate simulation (38 counties × 10 pairs, seed 20261128; DERIVATION, to be checked in as
       the gate fixture), ESS/N ≤ 0.5 held in 400/400 replicates while the skill test issued 0/400 claims.
     - (b) One unbiased member and two biased: the claim issues for the unbiased member in ≥ 80 of 100
       replicates [TARGET; the replicate count is re-sized from the pilot σ, OPEN-GROW-12].
     - (c) Two members, one of them a variance-inflated copy of the other: no preferred-family claim may issue
       against the inflated-single comparator, in ≥ 91 of 100 replicates.
- **GATE-GROW-NULL-01 arithmetic (DERIVATION).** It amends the growth-calibration gate the wedge plan specified
  (`B5…md:320`) to X4 §3.7's form. P(pass | g) = 1 − Φ((0.10 − g)/SE + 1.645) and P(kill | g) =
  Φ((0.10 − g)/SE − 1.645), with SE = σ/√C. At C = 30:
  - σ = 0.2: P(pass) = 0.050, 0.391, 0.863 and 0.993 at true gains g = 10%, 15%, 20% and 25%;
    P(kill | g = 5%) = 0.391.
  - σ = 0.4: P(pass) = 0.050, 0.168, 0.391 and 0.659 at the same gains; P(kill | g = 5%) = 0.168.
  - At a true 15% gain the likely outcome is LIMBO. That disposition is named: Estimated, retried once at the
    next pinned FIADB snapshot, then KILL if PASS has still not been reached.
  - The null is age × site class × origin mean 5-year net cubic growth, from the same training cut (B2 §6.14).
- **KILL-GROW-LIFT (end of M0, after 2 remediation cycles of ORACLE-01).** *Fallback:*
  `FVS-SN-Surrogate@digest`, an action-responsive surrogate fitted offline to FVS-SN subprocess runs, behind
  P4's GATE-GYM-SURR-01 agreement gate (ADJ X4 r8, X7 r5). It carries the same validity ceilings and release
  limits as the lift. M-FIA becomes the primary member.
- **KILL-GROW-COST.** Two triggers:
  - (M1) GATE-GROW-COST-01a measures c_rec > 1 µs per record-year.
  - (M2) A GATE-GYM-COST-01 overrun: the reference request above 22.4 core-h end to end, or any request above
    twice the P4 §27.14 physics at the measured c_rec. It fires whether or not the M1 trigger has.
  - *Fallback:* diameter-class compression (the H-B2-C projection) inside confirmation worlds; tree lists only
    at stand tier and for bucking.
- **KILL-GROW-FAMILY (M1; keys on GATE-GROW-SKILL-01, ADJ X7 r1).** Fires if no family candidate earns a
  preferred-family claim against the variance-inflated single member on any untreated axis. *Fallback:* one
  member per axis with calibrated variance inflation. Families remain only as §27 misspecification classes,
  labelled "data do not discriminate". ESS/N is not a trigger.
- **KILL-FF-GROWTH (program kill, M1).** Fires on GATE-GROW-NULL-01 KILL, or on LIMBO that fails its single retry.
  *Fallback:* bottom-up individual-tree growth in the M1 gym is demoted to an interval-bounded empirical FIA
  yield-table family (Estimated only); FVS-SN stays as an exploratory sensitivity arm. It takes precedence over
  KILL-GROW-FAMILY.
- **KILL-GROW-CONTRAST (M2; GATE-GROW-CONTRAST-01 < 0.75).** *Fallback:* regime claims render Indeterminate
  unless robust under §27's minimax rule; the product becomes flip-margin decision support.

| Bet | Statement | Falsifier → consequence | Milestone |
|---|---|---|---|
| BET-GROW-1 | M-FVS-SN reaches parity with pinned FVS-SN | ORACLE-01 fails after 2 cycles → KILL-GROW-LIFT | M0 |
| BET-GROW-3 | At least one untreated axis earns a preferred-family claim on FIA time-split data | SKILL-01 part 2 issues no claim → KILL-GROW-FAMILY | M1 |
| BET-GROW-4 | Reconciliation recovers a planted cruise bias when identifiable and refuses when not | RECON-01 fails → scale tickets stay descriptive | M1 |
| BET-GROW-5 | Top regime contrasts are certified for ≥ 88% of stand types | CONTRAST-01 < 0.75 → KILL-GROW-CONTRAST | M2 |
| BET-GROW-6 | FS-2 adds members and cards with no change to `WorldTreeSlab`, `BeliefSpec` or `RegimeContrast` | a schema migration breaks FS-1 replay digests → schema ADR before FS-2 | M3 |

BET-GROW-2, the treatment-response sources bet, is stated in §15.8 as BET-REG-1.

### 14.9 OPEN

| ID | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-GROW-1 | Quantitative FS-1 treatment-response sources (fertilize N+P, herbicide, site prep, genetics, density) | Growth maintainer | M0 (BET-REG-1) | Elicited bands; dependent contrasts Indeterminate; `treatment-response-sensitive` on |
| OPEN-GROW-2 | FS-2 fertilization: ORGANON response not wired in OC/OP; base model INW-only (`organon/orgfert.f:6`; `base/ffert.f:117, 128`) | Growth maintainer | M3 | `Fertilize` on FS-2 renders Indeterminate until a card with a coastal Douglas-fir box exists |
| OPEN-GROW-3 | Climate response over 30–60 years | Growth maintainer with §21 | M3 | No climate-conditioned level beyond H_cal; climate only as a misspecification class and flip margin |
| OPEN-GROW-4 | Swapped private FIA plots (E253) | Growth maintainer | M1 | County-level covariates only (INV-GROW-8) |
| OPEN-GROW-5 | The FVS-SN board-foot rule | Growth maintainer | M0 | Refuse unlabelled `BdFt` (INV-GROW-9) |
| OPEN-GROW-6 | BC data and licences: ground plots, VDYP scope, TIPSY use policy (E259, E283, E286) | Owner | M3 | VRI is a Derived prior; M-FIA-BC fitted to OGL-BC plots; TIPSY and VDYP only as External Oracle, never redistributed |
| OPEN-GROW-7 | EnSRF analogue (`B1…md:274, 412`) | Growth maintainer | M2 | Not built in phase A; particle reweighting only |
| OPEN-GROW-8 | Within-stand spatial structure (retention, cable corridors, riparian strips; FS-2) | Growth maintainer with §13 | M3 | Split stands into Landbase sub-units; no distance-dependent model |
| OPEN-GROW-9 | Lidar individual-tree detection | Growth maintainer | M3 | Area-based approach only, at QL2 |
| OPEN-GROW-10 | Book-inventory projection policy for depletion (FS-3; §25) | Owner with §25 | M4 | `Projected{P50}` with the distribution reachable; refused as disclosure-grade without a calibration record at the reporting horizon (G-DISC) |
| OPEN-GROW-11 | Validate or refine ADR-GROW-07's default annual `PartialCycle` law against annual or short-interval trial data (X7 E-05) | Growth maintainer | M1 | ADR-GROW-07's law: compounded annual survival, DG and HTG scaled by Δt/5 as FVS-SN does; `partial-cycle-sensitive` on |
| OPEN-GROW-12 | Pilot σ of county-cluster MAE/CRPS reduction for NULL-01 and SKILL-01 | Growth maintainer | M0 | σ = 0.4 assumed (the conservative case above) until the pilot on pre-2015 panels runs |
| OPEN-GROW-13 | FVS third-party-component audit (`license.txt:14-20`) and a Linux build receipt (E286 narrowed; ADJ X7 r9) | Owner | M0 | FVS used only as an oracle outside every graph; embedded third-party components not lifted; no FVS-derived binary redistributed |
| OPEN-GROW-14 | Closed (R1 R-22): weather epochs for HOLDOUT-01 use the Daymet V4 R1 interval-mean county P − PET index, split at the pair median (§14.8) | Growth maintainer with §21 | Closed | — |
| OPEN-GROW-15 | Recovery arithmetic for RECON-01 probe (3) (conversion bias with moisture/stem samples) | Growth maintainer with §8 | M1 | Only the refusal half of probe (3) is claimed; scale tickets do not move conversion claims |
| OPEN-GROW-16 | Bytes per tree record in the packed `WorldTreeSlab` (27 B by design; X7 E-02) | Growth maintainer | M0 (COST-01a) | Memory budgets restated from the COST-01a measurement; 32 B stays the TARGET, and 27 B is DERIVATION until measured |
| OPEN-GROW-17 | Values of M-FVS-SN's validity ceilings (DBH, BA, SDI) and joint BA/PBAL release limits, from the member's fitting support (ADR-GROW-11; MOR C072, C073) | Growth maintainer | M0, month 2 (with ORACLE-01) | The training-cut FIA planted-loblolly support of the pinned snapshot: ceilings at its 99th percentile by species group, and release limited to the (ΔBA, ΔPBAL) pairs it contains. Stand-years beyond them are out of box (G-VBOX) |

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
  season, the obligations it creates, its cash lines (priced by §20, never here), its successor trigger and its
  terminal state. Crate home: `fforest-market::regime` (§S9). Growth comes only through `StandBeliefRef`
  (§14). Treatment effects come only through response cards (`fforest-growth::cards`).
- **Decisions served.** The regime per stand or stand class; rotation age; whether and when to thin, and how
  hard; planting density and stock; fertilize, herbicide or site prep; defer; regeneration timing. These feed
  §16 (schedule), §26 (prescriptions per stand class in the PlanOfRecord) and §23 (obligations).
- **Base rates.**
  - **REPORT (E207, E208).** The illustrative southern pine regime: final cut at 28 years, 100 green t/ac, a
    20/25/55 pulp/chip-and-saw/sawtimber mix at $8/$18/$28 per ton, giving $2,150/ac gross stumpage.
  - **DERIVATION (fixture, B4 §7.1; restated in §20; R1 ruling R-18).** All in exact rationals, at 5% real,
    $35/ac/yr carry and $300/ac replant (1.05²⁸ = 3.920129). There are two variants.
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
    - These are screening thresholds, not yield predictions.
  - **DERIVATION (P01 §1.4; C040).** Silvicultural response targeting is the one uncalibrated lever
    class: central $3.2/ac/yr, 5.4% of FS-1 net cash.
  - **FACT (§14.1).** FVS-SN cannot rank FS-1's treatments: one binary plantation dummy and an INW-only
    fertilizer model. FIA records treatments only as codes (`TRTCD1-3`). Responses are therefore cards with
    bands, not fitted effects.
  - **DIGEST (R6:89, R6:254).** The USFS Research Data Archive holds public-domain growth and field-study
    datasets. PTAEDA4 (the FMRC loblolly plantation model) is not free and is avoided.

### 15.2 Verdicts on method

| Candidate | Verdict | Role in the design |
|---|---|---|
| Stand-wise Faustmann with fixed stumpage as regime selector (H-B4-A, `bb-p3y`) | KILL as scheduler; RESURRECT as certified default (ADJ X3 r1) | Per-stand regime ranking is step one; joint validity comes only from the separability certificate (§16) |
| FVS keyword files as the regime language (H-B2-A) | KILL (engine) | Keyword files are an oracle fixture format only |
| FVS-SN plantation dummy as treatment response | KILL for ranking (§14.1) | Planted exploit fixture for GATE-GYM-FAM-01 (§14.5) |
| Response cards with bands from trials or equations, Elicited by default (B2 §6.5) | ADOPT (B2 medium) | The only route for treatment effects (ADR-REG-04) |
| Contingent regimes in the frozen policy IR (ADJ X1 r2; X3 §4 seam) | ADOPT | Triggers read actor-accessible observations only |
| Whole-stand yield tables as regime state (H-B2-C) | DOWNGRADE | Projections for §20 and the cost fallback |
| Rotation age as a point optimum | REJECT (B4 §7.1) | Rotation is reported as flip thresholds and contrast verdicts |

### 15.3 Decisions

- **ADR-REG-01: A regime is a compiled contingent prescription.** `RegimeSpec` (actions, triggers, windows,
  rule edition, terminal spec) compiles to a `RegimeColumn` per (stand, r) by running the spec through the
  growth kernel under the stand's `BeliefSpec`. Triggers read only actor-accessible observations at
  availability time. A regime is expressible as a fragment of the §27 policy IR, so a policy that contains it
  stays replayable and hashable. *Why:* the gym scores frozen contingent policies (ADJ X1 r2), and a trigger
  that read truth would leak sealed state (INV-P1).
- **ADR-REG-02: Legality before economics.** The compiler rejects an illegal sequence before any cash line
  exists. Legality covers monotone action order, feasible age and prior state, required regeneration within the
  rule-edition window, and validity-box coverage for the members used. The regime emits the obligations it
  creates (reforestation, BC free-growing) for §23 and §16 as constraints, never as costs alone. *Why:* legal
  constraints are never priced (INV-P6; R2:1191).
- **ADR-REG-03: Regimes are compared by paired contrasts.** Comparison uses ADR-GROW-04 in a declared currency.
  Cash and LEV currencies enter through a `ContrastEvaluator<Money>` that `regime` builds from §19–§20 prices
  and passes to the growth contrast (ADR-GROW-13). Carbon currencies come from `fforest-carbon` at M3.
  Rotation and thinning choices are reported as flip thresholds plus a certified or indeterminate verdict,
  never as a bare T*. Deterministic Faustmann T* is a baseline (§27) and a known answer (KA-1a: 28 years).
  *Why:* the sign of the snt01 thinning gain depends on the mortality flux (k* = 0.452), and minimax choices
  depend on the slate (§26).
- **ADR-REG-04: Treatment effects only through response cards.** A treatment with no card for the stand type is
  refused, never simulated as zero effect. Cards default to Elicited bands. A trial-calibrated card needs a
  source, a validity box and a held-out Intensive-Trial stratum (B5 A3). *Why:* FIA cannot identify responses
  (X-B2-7), and a silent zero is a claim.
- **ADR-REG-05: Lawful hold, defer and waste arcs always exist.** Every regime set offered to scheduling
  includes a lawful hold or defer column, and every harvest action declares a waste policy (cut-to-waste or
  declared waste for tops). A thinned regime's final yield comes from the kernel after the removals debit the
  records, never from an undebited fixture yield. *Why:* a missing arc made the FS-1 142,000 t shortfall look
  like a property of the plan (X3 A3; ADJ X3 r7).
- **ADR-REG-06: Value algebra stays in §20.** The regime emits cash lines and terminal state; LEV and
  continuation are §20's. Every known answer states whether annual carry is included, and whether a thin is in
  the cash lines: KA-1a (unthinned) is 333.5 without carry and −366.5 with $35/ac/yr at 5% (ADJ X4); KA-1b
  (thinned) is −263.15 with carry (§15.1). *Why:* the earlier "Faustmann refuter" was a carry artefact, and an
  unstated thin is a $103.32/ac discrepancy between two correct numbers.

### 15.4 Types and interfaces (DESIGN)

```rust
// fforest-market::regime (M0). Consumes fforest-growth through StandBeliefRef; never touches truth.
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
                        pub currency: RegimeCurrency, pub terminal: TerminalSpec }
pub enum RegimeCurrency { Physical(PhysicalCurrency),                 // passed through to growth
    Cash { prices: PriceScenarioRef, carry: CarryFlag },              // regime builds ContrastEvaluator<Money>
    External { evaluator: EvaluatorId } }                             // e.g. fforest-carbon pools (M3)
pub struct RegimeColumn {
    pub stand: StandId, pub regime: RegimeId, pub belief: StandBeliefRef, pub r: RealizationIdx,
    pub events: Vec<RegimeEvent>,            // dated actions actually triggered in this draw
    pub openings: Vec<OpeningEvent>,         // for green-up and max-opening rows (§16)
    pub envelope: ProductEnvelopeRef,        // removals by product x season, paired on r
    pub obligations: Vec<ObligationRef>,     // to §23 and §16 as constraints
    pub cash: Vec<CashflowLineRef>,          // priced by §20
    pub successor: SuccessorTrigger, pub terminal_state: StandSliceRef,    // slab slice + StandMeta digest
    pub validity: ValidityReport, pub legality: LegalityReceipt }
pub struct RegimeComparison { pub a: RegimeId, pub b: RegimeId, pub contrast: RegimeContrastRef,
    pub cash_delta: ClaimRef, pub flips: Vec<FlipThreshold>, pub verdict: ContrastVerdict }
pub enum ContrastVerdict { Certified { sign: Sign }, Indeterminate { margins: Vec<FlipMargin> } }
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
- **INV-REG-3 Lawful exits.** Every regime set offered to scheduling holds a lawful hold or defer column, and
  every harvest action a declared waste policy.
- **INV-REG-4 Debited yield.** No column carries a final yield that the kernel did not produce after earlier
  removals.
- **INV-REG-5 No silent zero.** A treatment with no applicable response card is refused.
- **INV-REG-6 Obligations are constraints.** Obligations a regime creates are emitted as constraints, never only
  as cost (INV-P6).
- **INV-REG-7 Inherited verdicts.** A comparison inherits its contrast's certification. Cash deltas of an
  Indeterminate contrast carry flip margins and are never ranked as certain.
- **G-VBOX applies.** A regime whose stand-years leave validity boxes reports the out-of-box share; value
  from those years is excluded from qualification (§14.5; IW-06). Uneven-aged regimes have no box yet (OPEN-REG-2).

### 15.6 Refusals (FFOREST-REF-140…147)

| Code | Name | Trigger | Fix offered in `next_actions` | Exit |
|---|---|---|---|---|
| FFOREST-REF-140 | IllegalActionSequence | non-monotone order, infeasible age or prior state, harvest before establishment | reorder, or widen the window | 3 domain-law refusal |
| FFOREST-REF-141 | RegenerationOmitted | required regeneration not scheduled within the rule-edition window (rule texts: OPEN-REG-3) | add `Regenerate` within the window | 3 domain-law refusal |
| FFOREST-REF-142 | TriggerUnobservable | trigger reads truth, or a quantity with no observation operator | trigger on a measured quantity with a maximum vintage | 3 domain-law refusal |
| FFOREST-REF-143 | NoResponseCard | treatment lacks a card for the stand type or box | propose an Elicited card (quarantined), or drop the action | 3 domain-law refusal |
| FFOREST-REF-144 | MissingHoldColumn | regime set without a lawful hold/defer column or a waste policy | add the hold column; declare the waste policy | 3 domain-law refusal |
| FFOREST-REF-145 | UndebitedYield | column yield not produced by the kernel after removals | recompile through the kernel | 3 domain-law refusal |
| FFOREST-REF-146 | RuleEditionUnknown | regime or schedule cites a rule edition not in the registry | register the edition (§23), or use a declared synthetic edition in Sim (Assumed) | 3 domain-law refusal |
| FFOREST-REF-147 | CarryUnstated | known answer or LEV request without the carry flag | pass `--carry included\|excluded` | 2 usage |

### 15.7 Verbs and agent ergonomics

| Verb | Key flags | Result | Milestone |
|---|---|---|---|
| `fforest regime check` | `--spec <regime.toml>` | legality receipt only, no cash | M0 |
| `fforest regime compile` | `--spec <regime.toml> --stand <id>\|--class <c> --cut <id>` | `RegimeColumn`s per r, validity report | M0 |
| `fforest regime compare` | `--stand <id> --a <regime> --b <regime> --currency ... --prices <scenario>` | `RegimeComparison`: contrast, cash delta, flips, verdict | M1 |
| `fforest regime flip` | `--stand <id> --regime <id> --quantity age-gross\|mortality-k\|response-band` | flip thresholds with basis | M1 |
| `fforest regime treatments` | `--stand-type <t>` | cards available: lineage, band, box, source | M0 |
| `fforest regime explain` | `<column-id>` | triggers fired, observations read, cards used, obligations created | M0 |

- **What the agent sees.** `legality`, `validity{out_share}`, `verdict`, `flips`, `obligations` and
  `next_actions`. For example, after FFOREST-REF-143: "no FertilizeNP card for site class III planted loblolly →
  `fforest regime treatments --stand-type <t>` lists the cards that exist; otherwise propose an Elicited card
  through quarantine, or remove the action". The command is a registered verb; the rest is a hint (P4 §29.7).
- **May.** Author, check, compile, compare and explain regimes in Sim, Replay and Shadow; propose cards.
- **May not.** Edit cards or rule editions; trigger on truth; change the currency or the slate after seeing
  results (G-DEC-SLATE, §26). In Real, a regime change is a PlanOfRecord line (§26, §28), never a direct act.

### 15.8 Gates and kills

- **GATE-REG-KA-01 (Known answer, M1; with GATE-GYM-KA-01).** It is M1 because it needs both the growth kernel
  (§14) and the value layer (§20). In exact rational arithmetic:
  - Faustmann T* = 28 years on the KA-1a world.
  - KA-1a unthinned LEV with and without carry (−$366.47 and +$333.53/ac), and KA-1b thinned LEV with and
    without carry (−$263.15 and +$436.85/ac).
  - All three fixture thresholds to the cent: $2,279.34/ac (thinned continuation), $2,274.18/ac (unthinned
    continuation) and $2,451.70/ac (thin break-even).
  - A request without the carry flag refused with FFOREST-REF-147.
  - A `RegimeColumn` that carries KA-1b's undebited final yield refused with FFOREST-REF-145.
  - Deterministic; 100% required. The cash identities are shared with GATE-VAL-01 (§20).
- **GATE-REG-LEGAL-01 (Known answer, M1).** 60 hand-authored regime specs taken from rule text: 30 legal and 30
  illegal across six families (order, age, regeneration window, missing hold or waste, trigger observability,
  missing card). Each carries a hand-authored expected disposition, independent of the compiler's encoding of
  the rule (X3 A6). PASS: 60/60. At 0/60 misdispositions, the one-sided 95% upper bound on the misdisposition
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

| ID | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-REG-1 | Public quantitative source for genetic-gain (stock-class) responses | Growth maintainer | M1 | Elicited band; dependent contrasts Indeterminate |
| OPEN-REG-2 | Uneven-aged and natural-regeneration regimes outside the wedge | Growth maintainer | M3 | Refused (FFOREST-REF-700) until a member with an uneven-aged box exists |
| OPEN-REG-3 | Regeneration-obligation rule texts (state BMPs, BC free-growing) | Owner with §23 | M3 (FS-2) | Most restrictive declared window; unknown jurisdiction → FFOREST-REF-146 |

### 15.10 What it does not claim

- No calibrated treatment response: cards are Elicited or Transferred until trial-calibrated.
- No optimal rotation age: flip thresholds are conditional on stated prices, carry and continuation.
- No legal compliance: regimes emit obligations, and compliance is never asserted (INV-P6).
- No prescription for Real operations outside PlanOfRecord authority (§28).

## 16. Harvest scheduling and the PlanCertificate

### 16.1 What it owns and decisions served

- **Owns (DESIGN).** Assignment of regime columns to land units over the horizon, subject to shared rows
  (green-up, maximum opening, capacity envelopes, budgets, authorized limits, even-flow); the independent row
  checker; the separability certificate; the solver posture; and the `PlanCertificate` receipt. Crate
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
  - **FACT (X3 L07, A5; ADJ X3).** Published `fsci-opt =0.5.1` has no MILP bound or gap. `MilpResult` is
    `{x, fun, success, status, message, mip_node_count, nit}`. The global bound arrived in commit `66d59a2ee`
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

| Candidate | Verdict | Role in the design |
|---|---|---|
| Independent stand ranking (H-B4-A, `bb-p3y`) | KILL as universal scheduler; RESURRECT as certified default (ADJ X3 r1) | First pass; jointly optimal at fixed prices when the shared-row checker passes |
| Mining PCPSP with renamed blocks (H-B4-B, `bb-jw3`) | KILL (high; X3 UPHOLD) | Certificate and reconciliation pattern only |
| Joint multistage twin with endogenous market (H-B4-C, `bb-buy`) | KILL for calibrated clearing; C′ as world conditions (ADJ X3 r3) | In response-family worlds the separability certificate is void |
| Decomposition, bounds and operations check (H-B4-D, `bb-tv4`) | Merged into E (ADJ X3 r4) | Candidate generation and bounds |
| Contingent envelope (H-B4-E, `bb-hja`) | Unfired candidate (ADJ X3 r4) | Ranked only after GATE-DEC-01 (§26) |
| 1,000-block solve gate at month 6 on fsci-opt | KILL as specified (ADJ X3 r1) | GATE-SCHED-SOLVE-01 at M2 on ≤ 250 blocks |
| Model I first, Model II later (B4 §6.2; R2:417) | ADOPT | Model II only after a measured need (OPEN-SCHED-3) |
| HiGHS as a runtime dependency | REJECT (ADJ X3 r1; E034) | Oracle posture, test-only, never linked |

### 16.3 Decisions

- **ADR-SCHED-01: Certified default first.** Rank each unit independently: its best lawful column at fixed
  prices in the declared currency. Then run the shared-row checker over the combined plan. If every shared row
  holds, the plan is jointly optimal at those prices: the joint problem is the independent problem plus shared
  rows, and adding constraints cannot raise a maximum. The certificate records `SeparabilityCertificate`
  (G-SEP-1). If any row binds or fails, escalate to the exact small model or decomposed search. The certificate
  is void when prices respond (C′ worlds) or when one unit's column depends on another's state. *Why:* it is
  exact, cheap and often sufficient at wedge scale (X3:149).
- **ADR-SCHED-02: Model I with hard legal rows.** One full-horizon column per unit, `Σ_k x[s,k] = 1`, with the
  hold column always present.
  - Pairwise exclusion `h[s,t] + h[u,k] ≤ 1` applies only where the rule edition declares pairwise overlap.
  - Maximum opening area is checked on connected open components. They include pre-horizon `OpeningRecord`s,
    units opened in earlier periods, and `ExternalOpening` units where the rule edition counts them. Only the
    `OpeningKind`s the edition counts are included, and an inferred kind under a harvest-only edition blocks the
    unit (INV-LB-10).
  - Clique rows are added only where all pairs really are incompatible. Unknown topology blocks the unit
    (INV-LB-7).
  - Legal rows are never softened. Cash-flow targets may carry priced, disclosed slack.
  - Model II (area flow along action, time and age arcs) waits for a measured need.
  - *Why:* pairwise exclusion and maximum opening area have different semantics, and pairwise LPs sit 50–64%
    above the integer optimum (B4 §3.1).
- **ADR-SCHED-03: Solver posture.**
  - `fsci-opt =0.5.1` (Consume) is for small instances only: ≤ 250 blocks while GATE-SCHED-SOLVE-01 is
    pending, and ≤ 50 blocks for unit and oracle checks if KILL-SCHED-SOLVE fires (disagreement register D-11).
  - Forestry computes its own upper bound from a dual solution, checked in exact rational arithmetic with
    outward rounding (the `fmine-lp` pattern, `fmine-lp/CONTRACT.md:74-88`). A solver status without a
    verified bound never earns an optimality label.
  - After KILL-SCHED-SOLVE only, a Lagrangian bound over coupling components may also be Verified (§16.8). It
    is a fallback, not M2 scope.
  - Tiny instances are solved by exact enumeration.
  - HiGHS runs only in the lab lane, under Oracle posture.
  - UA-FSCI-1 is the upstream ask: sparse LP, warm-started branch-and-bound, dual bounds. The pin moves to a
    tag containing `66d59a2ee` only after one exists and passes the §30 pin policy (OPEN-SCHED-1).
  - *Why:* the published pin has no bound, and its dense basis breaks a 2 GiB cap at 1,000 blocks (X3 A5).
- **ADR-SCHED-04: The checker is the only source of feasibility.** An independent checker reads the immutable
  original rows and recomputes every row from the plan. It derives connected components from Landbase
  adjacency and opening history, and sums capacity in integer units. *Why:* a solver can report an infeasible
  point as optimal, and the shared-interpretation risk needs a second reader (X3 A6).
- **ADR-SCHED-05: The PlanCertificate is a receipt over a PolicyArtifact digest.** It records feasibility,
  bounds, gap, coverage and omissions, and sits in the one digest chain: PlanCertificate → DecisionCard →
  PolicyArtifact → PlanOfRecord (ADR-DEC-01). It confers no calibration, rights or release authority (ADJ X1
  r9; INV-P3). Real effects release only against signed plan lines (ADJ X5 r2). *Why:* three lifecycle names
  for one object made audit impossible (X3 §4).
- **ADR-SCHED-06: The strategic tier is scenario-conditioned and nonanticipative.** Scenario families are frozen
  before ranking, and decisions are equal across histories indistinguishable at decision time. Growth (r),
  prices and hazards join on one realization index. Without a registered joint law, only max regret and
  scenario-specific flips are shown, never probabilities (B4 §4; OPEN-SCHED-2). *Why:* §26 can score the
  strategic tier only as policies across conditions (ADR-DEC-02).

### 16.4 Types and interfaces (DESIGN)

```rust
// fforest-market::regime::{slate, rows} (M0-M1) -> fforest-schedule (M2); same CONTRACT both sides.
pub struct ScheduleProblem { pub landbase: LandbaseId, pub cut: EvidenceCutId, pub set: RealizationSetId,
    pub columns: Vec<(UnitId, Vec<RegimeColumnRef>)>,  // hold/defer always present (INV-REG-3)
    pub rows: Vec<SharedRow>, pub editions: Vec<RuleEditionId>, pub scenarios: ScenarioFamilyRef,
    pub objective: ObjectiveSpec, pub terminal: TerminalSpec, pub tier: CardTier /* §26 */ }
pub enum SharedRow { GreenUpPair { a: UnitId, b: UnitId, window_y: u16, edition: RuleEditionId },
    MaxOpening { limit: Qty, window_y: u16, edition: RuleEditionId },   // checked on connected components
    Capacity { resource: ResourceId, season: SeasonMask, limit: Qty },  // harvest, crew, road, gate
    EvenFlow { product: ProductClass, band: Interval }, Budget { line: BudgetLineId, limit: Money },
    Authorized { limit: LimitRef } /* §28 */ }
pub struct SeparabilityCertificate { pub rows_checked: u32, pub binding: Vec<RowId>, pub prices: PriceBasis,
                                     pub void_if: Vec<VoidCondition> }  // ResponsiveMarket | CrossUnitState
pub struct PlanCertificate { pub policy: PolicyDigest, pub problem: Digest32, pub landbase: LandbaseId,
    pub belief: Digest32, pub editions: Vec<RuleEditionId>, pub quotes: Option<Digest32>,
    pub reservations: Option<Digest32>, pub solver: SolverReceipt, pub feasible: RowCheckReceipt,
    pub objective: ObjectiveBreakdown, pub bound: BoundReceipt, pub gap: Option<Ratio>,
    pub separability: Option<SeparabilityCertificate>, pub coverage: ScenarioCoverage,
    pub forecast_error: ClaimRef, pub calibration: CalibrationFlag, pub omissions: Vec<Omission>,
    pub recourse: Vec<RecourseRef>, pub refusals: Vec<RefusalRef>, pub supersedes: Option<Digest32> }
pub enum BoundReceipt { Verified { u: Money, method: BoundMethod, scope: BoundScope },
                        Absent { reason: BoundAbsent } }
pub enum BoundScope { FullRelaxation, RestrictedSlate { slate: Digest32 } }   // never conflated
pub enum BoundMethod { ExactEnumeration, RationalDualCheck,                  // oracle parity: tests only
    LagrangianComponents { components: u32, multipliers: Digest32 } }         // after KILL-SCHED-SOLVE only
pub struct SolverReceipt { pub backend: Backend, pub pin: PinRef, pub status: SolverStatus, pub nodes: u64,
                           pub wall_ms: u64, pub peak_bytes: u64 }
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
- **INV-SCHED-4 Unknown blocks.** A unit whose topology, opening history or terrain is `unknown` for a row
  that reads it is blocked (INV-LB-7).
- **INV-SCHED-5 Nonanticipativity.** Decisions are equal across histories indistinguishable at decision time.
  The checker verifies this.
- **INV-SCHED-6 One index.** Scenario evaluation joins growth, prices and hazards on the shared realization
  index (ADR-GROW-03; §21).
- **INV-SCHED-7 Separability voids.** The separability certificate is never emitted in C′ worlds or under
  cross-unit state dependence.
- **G-BOUND.** Before render, a certificate with `BoundReceipt::Absent` shows "heuristic, unbounded" with its
  reason, never a gap. A `LagrangianComponents` bound renders as Verified only if every component bound is
  itself `ExactEnumeration` or `RationalDualCheck` and the sum recomputes in exact rationals (§16.8);
  otherwise the receipt is `Absent`.

### 16.6 Refusals (FFOREST-REF-148…156)

| Code | Name | Trigger | Fix offered in `next_actions` | Exit |
|---|---|---|---|---|
| FFOREST-REF-148 | SharedRowViolation | `schedule check` finds violated rows | the rows, with repair hints: hold or defer the unit, shift the window | 3 domain-law refusal |
| FFOREST-REF-149 | BoundAbsent | optimality label requested without a verified bound | accept the incumbent label with its reason, or solve a smaller slice exactly | 4 degraded |
| FFOREST-REF-150 | LegalRowSoftened | penalty or slack placed on a legal row | remove it; legal rows are constraints | 3 domain-law refusal |
| FFOREST-REF-151 | CertificateStale | an input digest is superseded | re-run `schedule check` on current inputs | 6 conflict/stale |
| FFOREST-REF-152 | InstanceAboveQualifiedScale | above the qualified size (> 250 blocks before SOLVE-01 passes; > 50 blocks for fsci MILP after KILL-SCHED-SOLVE) or the memory cap | rolling-horizon or heuristic incumbent with an absent-bound receipt | 4 degraded |
| FFOREST-REF-153 | SeparabilityVoid | separability asked where void (responsive market, cross-unit state) | escalate to exact or decomposed search | 4 degraded |
| FFOREST-REF-154 | Anticipative | plan uses information not available at decision time | restructure as a contingent policy | 3 domain-law refusal |
| FFOREST-REF-155 | UncheckedFeasibility | certificate assembled from solver status without a row-check receipt | run the independent checker | 8 verification failure |
| FFOREST-REF-156 | ScenarioFamilyUnfrozen | scenario families or weights changed after ranking began | freeze before ranking | 3 domain-law refusal |

### 16.7 Verbs and agent ergonomics

| Verb | Key flags | Result | Milestone |
|---|---|---|---|
| `fforest schedule propose` | `--problem <p.toml> --method separable\|exact\|decomposed --time-cap 120s --mem-cap 2GiB` | candidate plus draft PlanCertificate | M1 |
| `fforest schedule check` | `--plan <policy-digest> --rows all\|greenup\|opening\|capacity` | authority-free row-check receipt; exit 0, or 3 with FFOREST-REF-148 | M1 |
| `fforest schedule certify` | `--plan <digest>` | PlanCertificate: bound, gap, separability, coverage, omissions | M1 |
| `fforest schedule explain` | `<certificate>` | binding rows, flips, omissions, recourse, refusals | M1 |
| `fforest schedule diff` | `<cert-a> <cert-b>` | changed units, rows and objective terms | M2 |

- **What the agent sees.** `certificate`, `feasible`, `bound{verified|absent}`, `gap`, `binding_rows`,
  `separability`, `blocked_units` and `next_actions`. For example: "unit U-114 blocked: opening history unknown →
  `fforest landbase amend --ops openings.toml`, or accept the block".
- **May.** Propose, check, certify and explain in Sim, Replay and Shadow; offer certified plans as DecisionCard
  alternatives (§26).
- **May not.** Claim optimality without a bound; soften legal rows; change scenario families after ranking; link
  HiGHS at runtime; release any effect. A PlanCertificate carries no authority (§28).

### 16.8 Gates and kills

- **GATE-SCHED-CHECK-01 (Known answer, M1).** It covers B4-CHECK families 1–2 (§17 covers families 3–5,
  GATE-WOOD-01).
  - 60 tiny instances: 30 regeneration and regime-transition cases, including a second final cut on the same
    land, and 30 green-up and maximum-opening cases (corner contact, gap band, pre-horizon openings, an
    off-property `ExternalOpening` that joins a component, and an `LcmsFastLossInferred` opening under a
    harvest-only edition, which must block the unit; INV-LB-10). Each is
    compared with independent exact enumeration and with one hand-authored disposition per rule family, taken
    from the rule text.
  - 60 planted violations, one per instance.
  - 24 separability instances: 12 where the independent plan is jointly optimal, and 12 with a binding green-up
    or opening row (the spatial twin of GATE-WOOD-02).
  - PASS: 60/60 dispositions, objective within one settlement tick after declared rounding, 60/60 planted
    violations rejected, and 24/24 separability labels correct. At 0/60, the one-sided 95% upper bound on the
    misdisposition rate is 4.9%.
- **KILL-SCHED-CHECK.** Any false feasibility in a rule family blocks executable certificates for it. That
  family returns checked replay or refusal only.
- **GATE-SCHED-SOLVE-01 (Performance plus Known answer, M2, months 9–12; ADJ X3 r1).**
  - 12 wedge-sized instances of ≤ 250 blocks (4 spatial × 3 capacity patterns). The formulation is
    pre-registered: clique rows for every all-incompatible set, and connected-component cuts for maximum
    opening. The root gap is pre-registered from a pilot.
  - Limits on pinned hardware: 120 s wall and 2 GiB, including construction and checking.
  - First probe (D-11): fsci `milp` at the pinned release on one 250-block adjacency fixture against HiGHS, at
    the same limits. HEAD runs alongside in the lab lane, for the upstream record only.
  - PASS: 12/12 explicit receipts; ≥ 11/12 checked incumbents with (U − L)/max($1, |L|) ≤ 5%, where U is a
    rational-dual-checked bound; HiGHS objective agreement in the lab lane on all 12.
  - The basis is ≤ 0.123 GiB at 8 rows per pair. At 1/12 the failure bound is 33.9%, so this is a capability
    demonstration, not a rate claim.
- **KILL-SCHED-SOLVE (named now; D-11).** Fires if the pinned fsci `milp` misses a ≤ 5% gap within 120 s and
  2 GiB on the 250-block adjacency fixture, or if SOLVE-01 fails. *Fallback:* fsci MILP is capped at ≤ 50-block
  unit and oracle checks until UA-FSCI-1 (sparse LP, warm start, dual bounds) lands in a pinned release.
  Scheduling uses the certified heuristics of ADR-SCHED-01 plus the shared-row checker: smaller slices, rolling
  horizon and enumerated policies, each with an absent-bound receipt. Kernels and certificates are unchanged.
  - **Lagrangian component bound (fallback only; R1 ruling R-16).** After the kill, a heuristic incumbent may
    carry a `LagrangianComponents` bound instead of an absent one. It is not M2 scope and is built only if the
    kill fires.
    - *Decomposition.* Relax the rows that couple spatial components (capacity, even-flow and cash-target
      rows) with multipliers λ. What remains splits into the connected components of the adjacency graph.
    - *Bound.* For a maximization, U = Σ_c U_c(λ) + λᵀb, where U_c(λ) bounds component c's problem with
      objective c_c − A_cᵀλ. Weak duality makes U ≥ the optimum for any λ of the right sign.
    - *When it is Verified.* Three conditions, all required:
      1. λ ≥ 0 on every relaxed ≤ row, and λ is free only on equality rows.
      2. Every U_c is itself `ExactEnumeration` or `RationalDualCheck` (the component's LP relaxation,
         dual-checked with outward rounding).
      3. The checker recomputes U from the multiplier digest in exact rationals.
    - λ may come from any method, such as f64 subgradient steps, because validity depends only on sign and
      recomputation.
    - A component solved by fsci MILP without its own verified bound gives no U_c (pinned 0.5.1 reports no
      bound; INV-SCHED-2), so the receipt is then `Absent`.
    - *Acceptance.* Before the first Verified receipt, U must be at least the enumerated optimum on every
      GATE-SCHED-CHECK-01 instance (100%).
    - Component sizes on wedge instances are a [HYPOTHESIS], measured when the kill fires.
- **BET-SCHED-1 (M1).** On wedge instances, the independent ranking passes the shared-row checker in ≥ 80% of
  plan-years [TARGET]. *Falsifier:* < 50%. *Consequence:* the wedge default becomes the exact small model.
- **Recourse and slate gates** are §26's GATE-DEC-01 and GATE-DEC-02. They run on PolicyArtifacts and
  PlanCertificates from this section.

### 16.9 OPEN

| ID | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-SCHED-1 | Keep `fsci-opt =0.5.1` with a forestry-owned bound, or move to a tag containing `66d59a2ee`; D-11 probe decides the scale | Owner with §30 | M2 | `=0.5.1`, own bound, ≤ 250 blocks; ≤ 50 blocks after KILL-SCHED-SOLVE |
| OPEN-SCHED-2 | Registered joint law for strategic-tier scenario weights | Gym maintainer with §21 | M2 | No probabilities; max regret and scenario flips only |
| OPEN-SCHED-3 | Measured need for Model II (column count or memory) | Schedule maintainer | M3 | Model I; Model II only after > 10⁵ columns or a memory-cap breach is measured |
| OPEN-SCHED-4 | Green-up and maximum-opening rule editions for TX/LA (state BMPs, certification standards) [U] | Owner with §23 | M1 | No compliance claim; Sim uses declared synthetic editions labelled Assumed |

### 16.10 What it does not claim

- No optimality beyond the scope of a verified bound; a restricted-slate bound is not a full-relaxation bound.
- No calibration of growth or prices, and no rights or release authority.
- No legal compliance: rule editions are inputs, and compliance is never asserted (INV-P6).
- Separability certificates hold only at fixed prices and without cross-unit state dependence.



## 21. Disturbance and risk

### 21.1 What it owns and decisions served

**Owns (DESIGN).** The disturbance path of every sealed world and of every Shadow or Real risk claim: the event set
and its calibration, and the confirmation generator; event → stand damage, and the physics contrast lane; typed survey
absence, and salvage and transmission kernels; insurance terms and loss measurands. Home: `fforest-hazard` (spine §S9;
ADJ X6). M2 ships `eventset`, `damage` and `survey` with the UU tail and joint CVaR; `contrast`, `insure`,
transmission kernels and salvage epochs follow at M3. Before M2 the gym runs an age-only hazard (known answer KA-2),
and the M0–M6 wedge has no catastrophe layer (H-B5-B).

**Decisions served** (owner scope §19, `deep_research_prompt.md:139–143`): fuel treatment and prescribed fire;
age-class and geographic diversification; salvage timing, contracts and degrade deadlines; insurance versus retention;
catastrophe liquidity; road and outlet redundancy; and the risk requirements that gate promotion (§27). Effects on
timber, access, contractors, mills and power, logistics, customers and later supply stay separate kernel channels
(E216), never one "loss" number.

| Source | What it gives | Limits | Anchor |
|---|---|---|---|
| MTBS | perimeters and severity from 1984 | ≥ 1,000 ac West, ≥ 500 ac East; small fires missing | E266 |
| LCMS v2025-11 | 30 m annual change, 1985–2025 | loss types, not causes | E258 |
| CanLaD v1.1 | 30 m type and year, 1985–2025 | partial harvest often missed | E273; R6 §1.13 |
| IDS + survey extent | damage polygons by agent | "no polygon does not mean no damage"; 2025 collapse | E270 |
| HURDAT2 | Atlantic tracks 1851–2025 | track only, no wind field | E267 |
| Storm Events | county/zone events from 1950 | damage "rough estimates"; types changed 1996 | R6 §1.6 |
| WRC burn probability | FSim outputs only, 270 m, 2020 | annual mean, not extremes; CC BY 4.0 | E266; E279 |
| LANDFIRE LF 2025 | fuels, canopy fuels, disturbance | fuels "calibrated, not measured" | E287; R6 §1.3 |

**Tail arithmetic** (DERIVATION; illustrative rates, not a measured ownership; `python3 -I
planning/brenner/deliverables/scripts/b6_risk_probe.py`, sections P§n; X6 A-01 verified). **Independence.** FS-1 is
449,651 pixels of 30 m. Independent pixels at 0.005/yr give P(annual burn ≥ 5%) ≤ 10^−13,897. The same area arriving
as 5,000-ac fires gives 0.0952 (P§2). **The record.** From 41 landscape-years, the 90% interval for annual-loss q95
runs from X₍₃₇₎ past the record (P§3). A 1%/yr event appears at least once with P = 1 − 0.99⁴¹ = 0.338. **The mean.**
At 1%/yr, 0.99³⁰ = 74% of 30-year episodes have no major event (P§10). **Correlation and lag.** Five regions at ρ =
0.3 give n_eff = 5/(1 + 4 × 0.3) = 2.27 (P§8). LANDFIRE disturbance for year Y arrives about 9 months after year end
(2026-09-30 for 2025, 21 months after a 1 January registration), NBAC about 5 (17), and a whole MTBS year takes 21–33
months (C060; P5B §33.9).

### 21.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Rename mining's risk machinery | DOWNGRADE | substrate: triggers, PoF form, A0–A4, BD-354 | H-B6-A; X6 UPHOLD |
| Incumbent products as per-stand rates | DOWNGRADE | CAL/VAL marginals only | H-B6-B; X6 UPHOLD |
| Bottom-up physics as the generator | DOWNGRADE | bounded contrast lane | H-B6-C; X6 AMEND |
| Raw historical bootstrap as generator | DOWNGRADE | calibration and discovery only | H-B6-D; ADJ X6 |
| Independent per-stand loss draws | REJECT | refused as tails from marginals | B6 §3.2; IW-08 |

### 21.3 Decisions

- **ADR-RISK-01 — History calibrates; a fitted clustered generator confirms.** Confirmation worlds come from a fitted
  multi-hazard generator with held-out region and event lineage. *Why:* a 30-year episode drawn from 41 years uses
  21.5 distinct years (P§4), so ten discovery episodes see 1 − (1 − 21.5/41)¹⁰ = 99.94% of the record (X6 E-01), which
  breaks freshness (INV-GYM-6; ADJ X1 #5).
- **ADR-RISK-02 — One common window, 2–3-year blocks.** Joint draws use 1984–2025 landscape-years only, as contiguous
  2- or 3-year blocks. Pre-1984 HURDAT2 informs only the hurricane marginal prior. *Why:* single years scramble
  drought → beetle → salvage lags (E216), and splicing 175 track years onto about 41 raster years severs the joint
  index (X6 E-01).
- **ADR-RISK-03 — Every tail carries UU.** A loss claim beyond the record maximum carries `ReferenceClass{ε}` (a
  REFCLASS row) or a `FlipMargin` (E023). *Why:* about 41 years give q95 no upper bound (P§3).
- **ADR-RISK-04 — Physics enters only as bounded contrasts.** Rothermel, Van Wagner and windthrow mechanics yield
  paired A-versus-B `ResponseModifier`s on one draw, `Estimated` at best. *Why:* ignitions, weather and the record
  drive frequency, and fuels are "calibrated, not measured" (R6 §1.3). A gameable physics hazard would repeat E090.
- **ADR-RISK-05 — Canopy wind lives downstream,** as a log-law profile with displacement height d and z0 > 1 m. *Why:*
  fs-atmo caps z0 at 1.0 m (`frankensim/crates/fs-atmo/src/lib.rs:49`, enforced at `:108–112`; `93cb0d8678`), and
  canopies exceed it (ADJ X2). The values d ≈ 16–38 m and z0 ≈ 2.5–5 m are [U] (X6 A-05).
- **ADR-RISK-06 — Absence is typed and decays.** A survey negative updates belief only inside its extent and season.
  It enters as A2 and decays to A1 after one season by default, because pests spread (B6 §3.1; R2 §1.1(g)).
- **ADR-RISK-07 — Transmission is a registered assumption until scored.** These kernels are versioned and `Assumed`,
  with flip margins (B6 §6.2): disturbance → market (glut, then shortage), → contractors, → access and mills, and →
  insurance capacity. *Why:* no calibrated free estimate exists, and Southern stumpage cannot power a claim inside 24
  months (ADJ X4; PM-6).
- **ADR-RISK-08 — Insurance exists only as declared scenarios.** Terms are Contract claims. Premium and capacity are
  `Assumed`, with flip margins. *Why:* "exclusions, limits and deductibles frequently make retention of material risk
  unavoidable" (report:199), and no free premium data were found (B6 §3.7).
- **ADR-RISK-09 — Promotion is decided on joint-draw tails:** CVaR₀.₉₀ and P(breach of a declared loss threshold) over
  the sealed tail family (B6 §6.6). *Why:* 74% of episodes are eventless, so mean returns reward skipping mitigation.
- **ADR-RISK-10 — Salvage is a timed decision.** A disturbance opens an `Event` epoch (§27) with a degrade deadline
  (stain, insects, char). Salvage work orders and destinations are prepared effects (§24; IW-08).

### 21.4 The backbone and the confirmation generator

**Calibration and discovery lane (DESIGN).** **Records.** The analysis region is the pyrome or ecoregion section
containing the ownership (ADJ X6). Records come from MTBS, LCMS, IDS-with-extent, CanLaD, Storm Events and HURDAT2
tracks on 1984–2025 (42 years). LCMS and CanLaD start in 1985, so their 1984 cells are A0, never zero (E021).
**Blocks** (DERIVATION). 42 years give 41 moving 2-year or 40 moving 3-year blocks (21 or 14 non-overlapping). Both
lengths run, and a ranking that flips between them is flagged `block-sensitive`. **Uses.** The lane fits the
generator. It also builds obfuscated discovery fixtures, each with an unobfuscated twin for the
`memorization-sensitive` detector (H-B3-G). **CAL/VAL.** Products are CAL/VAL only. Mean annual burned fraction per
region must sit inside the WRC/MTBS band, and NIDRM is a prior, never an observation (H-B6-B).

**Confirmation generator** (`ClusteredHazardGenerator`). It has these parts: occurrence per hazard × region, with
multi-year persistence; a body-fitted size law spliced at a registered threshold to a tail family under UU beyond the
record maximum (a generalized Pareto with shape ξ in the UuTerm is one member, not the only one); footprints placed by
matched class: region, cover, Landbase terrain class and, for windthrow, §13 edge bearings (`Adjacency.bearing_ddeg`)
facing the storm track, new harvest edges included; a block-fitted copula for cross-hazard, cross-region and lagged
dependence (hurricane at t → stain and beetle at t+1 and t+2; drought → beetle); an optional `TrendFamily{k}`, and
held-out lineage that only scores fidelity (ADJ X1 #5). Marginals are `ModelledCalibrated` only where
GATE-RISK-BACKBONE-01 passes. Dependence fitted on 14–21 blocks carries a `FlipMargin`, and beyond-record mass is
`Assumed`.

**For §27** (`MisspecKind::DisturbanceRegime`). **Classes:** `HeavierFireSizeTail`, `TrendFamily{k}`,
`CrossRegionCorrelation{ρ}`, `SalvageMarketShock`, `SurveyCollapse`, and `IndependentDraws`. The last keeps the
marginals and drops dependence (the IW-08 falsifier). **Detectors:** `tail-sensitive`, `modifier-sensitive`,
`block-sensitive`, and `absence-exploit`. The last catches harvest in, or skipped treatment of, A0 cells (P4 PX-16,
from B3 PX-7).

### 21.5 Damage, contrasts, absence, salvage and insurance

**Damage** (`damage`, a pure kernel; INV-P5). Fire severity kills through bark thickness and crown scorch. Wind breaks
or uproots through anchorage and green MOR. Insects kill. Drought modifies growth and mortality hazards and is never
an event. The kernel writes `PackedDamage` and tpa through P3A's `StandView` and returns a `StepWitness`, so §27's
F-11 balance closes across disturbances (INV-RISK-5). Output is `ModelledUncalibrated` until scored against FIA
remeasured mortality (B6 §3.7). Bark thickness, green MOR, a wood pyrolysis and char-rate card, and fuel particle
constants are FrankenSim card asks owned by §32. Until they land, they are `Assumed` (E158; E164; B6:312).

**Contrast lane** (`contrast`; ships at M3 only if KILL-RISK-PHYS does not fire). Rothermel surface spread and Van
Wagner crown initiation run on LANDFIRE FBFM40 and canopy fuels, with downstream canopy wind. Windthrow uses turning
moment against anchorage. The output is paired `ResponseModifier`s only. Spread stays downstream until FrankenSim's
Component contract reaches v1 (OPEN-RISK-4).

**Absence** (`survey`). §7's A0–A4 gain an `EffortRecord` (extent, season, agent, detection probability q) and a
per-agent `DecayLaw`. IDS without its extent layer is A0. Post-2024 IDS negatives are A1 unless the extent is ingested
(E270). FS-1 aerial negatives are A1 (OPEN-RISK-3). Drought-versus-insect attribution is refused, naming the
separating measurement.

**Salvage and transmission.** Each E216 effect maps to a kernel channel: timber destroyed → damage (§14); roads
flooded → `Access` (§17); mills and utilities idled → `Mill` (§18); salvage surge and depressed stumpage → `Market`
(§19); stain and insect degrade → the degrade clock (§17); contractor capacity → `Contractor` (§17); later supply cut
→ lagged `Market` (§19). Each `TransmissionKernel` is `Assumed`, with lag and effect intervals and a flip margin. It
becomes `ModelledCalibrated` only after an event-window test on a resolving stream (TTPT for Southern stumpage;
ADJ X3 #3). Under PM-6 that is not expected inside M4.

**Insurance** (`insure`). **Terms.** Deductible, limit, exclusions and coinsurance are Contract claims. **Losses.**
Economic loss (World), policy-eligible loss (Contract) and recovery (a World receivable) form a `LossTriple`, which is
never netted (FM BD-354). **Price and capacity.** Premium and capacity follow a catastrophe-correlated `CapacityPath`,
`Assumed` with a flip margin (OPEN-RISK-5). **Retention.** Self-insurance is a retention policy, evaluated on the same
draws. Write-offs and recoveries go to §25.

**Correlated losses and resilience.** Portfolio quantiles and CVaR come only from joint draws on the shared
ScenarioIndex (§27), and they are `NonAdditive`. Diversification, fuel treatment, robust roads, multiple outlets,
catastrophe liquidity and prearranged salvage contractors (report:198–199) are policies. Each is valued by the paired
change in CVaR₀.₉₀ and breach probability on the same draws, net of its cost.

### 21.6 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-hazard. All persisted; EventSetManifest is FMT-EVENTSET-1. M3: the last four structs.
pub enum HazardKind { Fire, Wind(WindKind /* Hurricane | Convective | Derecho */), Ice, Insect(AgentId),
                      Disease(AgentId), Drought /* modifier, never an event */, Flood }
pub struct EventSetManifest { window: YearRange /* 1984..=2025 */, block_years: u8 /* 2 | 3 */,
    region: AnalysisRegionId, sources: Vec<SourcePin>, held_out: Vec<LineageKey> /* never used to fit */,
    absent: Vec<(SourceId, Year, AbsenceClass)> /* e.g. LCMS 1984 = A0 */, digest: Digest }
pub struct DisturbanceEvent { id: EventId, kind: HazardKind, footprint: FootprintRef, intensity: IntensityField,
    valid: TimeInterval, source: EventSource /* Backbone{block} | Generator{draw} | Tail{refclass} | Trend */,
    placement: PlacementMatch /* region, cover, terrain, edge bearing */, lagged_from: Option<EventId> }
pub struct ClusteredHazardGenerator {  // confirmation worlds only (ADR-RISK-01)
    occurrence: Vec<OccurrenceProcess> /* hazard x region, persistent */, size: Vec<SizeLaw> /* tail family: UU */,
    dependence: CopulaSpec /* fitted on blocks or declared */, trend: Option<TrendFamilyId>, fitted_on: Digest }
pub struct ResponseModifier { treatment: TreatmentKind, hazard: HazardKind, form: Relative, effect: Interval,
    evidence: EvidenceClass /* <= Estimated */, benchmark: Option<BenchmarkCaseId> }
pub struct EffortRecord { survey: SurveyId, extent: FootprintRef, season: TimeInterval, agent: AgentId,
    q_detect: Option<Prob>, decay: DecayLaw /* OPEN-RISK-2 */ }
pub struct TransmissionKernel { id: KernelId, from: HazardKind, to: Channel /* Market|Contractor|Access|Mill|Ins */,
    lag: Interval, effect: Interval, evidence: EvidenceClass /* Assumed until scored */, uu: UuTerm }
pub struct InsuranceTerms { policy: PolicyRef, deductible: Money, limit: Money, exclusions: Vec<Exclusion>,
    coinsurance: Ratio, version: TermsVersion }                               // Contract
pub struct LossTriple { economic: ClaimRef /* World */, policy_eligible: ClaimRef /* Contract */,
    recovery: ClaimRef /* World receivable */ }                              // never netted
pub fn damage(ctl: &KernelCtl, s: &mut StandView<'_>, ev: &DisturbanceEvent)    // P3A §14's slab view
    -> Result<(DamageClaim, StepWitness), Refusal>;   // DamageClaim: salvageable, unrecoverable, consumed
```

The shared ScenarioIndex (§27) gains `disturbance: DisturbancePathId`, `regulatory: RegimePathId` (from §23) and
`insurance: CapacityPathId`. RNG keys derive from event id, family, member, entity and occurrence (ADJ X1 #8).

### 21.7 Invariants, guards and refusals

- **INV-RISK-1.** Confirmation clusters come only from the fitted generator. No raw block or `held_out` event-year
  appears in a confirmation lineage (exact digest scan in GATE-RISK-ABS-01's M2 suite).
- **INV-RISK-2.** Each joint draw uses one block index on the common window. No world presents events from different
  historical years as co-occurring.
- **INV-RISK-3.** A decision-facing loss claim beyond the record maximum carries exactly one UuTerm (E023).
- **INV-RISK-4.** A survey negative changes belief only inside its extent and season, and only above q_min.
- **INV-RISK-5.** Every `damage` call returns a `StepWitness` (INV-GROW-2): killed live volume is mortality, and the
  `DamageClaim`'s salvageable, unrecoverable and consumed parts sum to it within the 10⁻⁶ relative residual.

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-123 | G-RISK-2 | TailFromMarginals | 3 | `fforest risk cvar --world <w>` / joint draws only |
| FFOREST-REF-127 | G-RISK-6 | PlacementOutsideMatchedClass | 3 | `fforest hazard placement show <event>` |
| FFOREST-REF-402 | G-RISK-5 | ContrastOnly | 3 | `fforest hazard contrast --treatment <a> --vs <b> --draw <d>` |
| FFOREST-REF-403 | G-RISK-4 | StaleHazardLandscape | 6 | `fforest hazard vintage show --unit <u>` |
| P2 490 (was 404) | G-RISK-7 | UnbudgetedUnknowns | 3 | null / attach a REFCLASS row or a flip margin |
| P2 122 (was 405) | G-RISK-3 | AbsenceNotEvidence | 3 | `fforest hazard absence show --agent <a> --unit <u>` |
| P2 491 (was 406) | G-RISK-1 | NoClaimWording | 3 | null / render the hazard claim with its state |

Guard triggers are in PART-REGISTERS. Insurance quantities above `Assumed` meet §7's evidence-ceiling refusal.

### 21.8 Verbs and agent view

**Verbs.** `fforest hazard eventset build --region R --window 1984-2025 --block 2|3`; `fforest hazard eventset show
<digest>` (blocks, A0 cells, held-out lineage keys but not content). `fforest hazard generator fit --manifest
<digest>` (fidelity versus GATE-RISK-BACKBONE-01); `fforest hazard contrast --treatment A --vs B --draw D`. `fforest
hazard absence show --agent X --unit U`; `fforest hazard placement show <event>`; `fforest hazard vintage show --unit
U`; `fforest risk cvar --world W --alpha 0.90 --threshold <claim>`. `fforest risk insurance scenario --terms T
--retention R`; `fforest risk transmission show <kernel>`.

**Agent view.** Every number in `data` is a Claim with its measurand family, evidence class and UuTerm. Refusals 123,
402 and P2's 490 teach the joint, contrast and UU paths, and their `next_actions` name the verb. **May:** build
discovery fixtures, fit generators, query risk, and prepare salvage effects. **May not:** open sealed truth, read
held-out content, or set a kernel's evidence class (it is computed).

### 21.9 Gates, kills and bets

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-RISK-TAIL-01 | G-RISK-2 refuses 100% of ≥ 50 planted marginal-sum requests | 0/50 bounds misses < 5.8% | M2 |
| GATE-RISK-BACKBONE-01 | k means and lag covariances, each in a (1 − 0.05/k) block CI | P ≥ 0.95 at spec | M2 |
| GATE-RISK-ABS-01 | 0 updates outside extent; A0/A1 → `not_observable`; ≥ 200 cells | 0/200 bounds < 1.5% | M2 |

- **Bounds** (App. D.6). Zero-failure gates test deterministic guards: a correct one passes with P = 1, and one
  missing at 1 − 0.05^(1/n) (0.058 at n = 50, 0.0149 at n = 200) passes with 0.05.
- **GATE-RISK-BACKBONE-01.** Its k checks (region × hazard means; lag-1 and lag-2 cross-hazard covariances) are
  registered before the run at level 1 − 0.05/k each, so a generator at spec passes all with P ≥ 0.95 under any
  dependence (90% each gave 0.9⁶ = 0.53 at k = 6). At k = 6 a value 4.3 block SEs off fails with P ≥ 0.95 (normal
  approximation; DERIVATION). Tails are lower bounds.
- **KILL-RISK-PHYS** (ADJ X6). A 41-case benchmark table (literature or elicited intervals, unambiguous cases marked)
  is registered before code; fewer than 41 cases means the fallback. The lane survives only with 0 unambiguous sign
  inversions and ≥ 34 of 41 in band: an in-band rate of 0.9 passes with P = 0.952 and 0.7 with 0.046 (12 cases gave
  0.974 and 0.493). *Fallback:* elicited or literature `ResponseModifier`s only; `contrast` does not ship.
- **KILL-RISK-BACKBONE** (ADJ X6). Fires when the analysis region has fewer than 10 landscape-years on 1984–2025 with
  damage ≥ 1% of its area. *Fallback:* a declared dependence family, run as a misspecification class with a flip
  margin, while the backbone keeps marginal CAL only.
- **BET-RISK-1** (from BET-B6-1; M3). Backbone calibration, tail UU and bounded modifiers survive widening by one
  class. *Falsifier:* in > 50% of ≥ 20 planted cases, a base-world winner loses to status quo with one class added.
- **BET-RISK-2** (IW-08; M3). Correlation changes decisions. *Falsifier:* `IndependentDraws` gives the same ranking,
  and a CVaR₀.₉₀ within a pre-registered tolerance, on FS-1 and FS-3. If it does, the copula is dropped.

### 21.10 OPEN

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-RISK-1 | damaging landscape-years per region, incl. BC | hazard maint. | M1 | KILL-RISK-BACKBONE fallback |
| OPEN-RISK-2 | alias of P2 OPEN-CLAIM-1: negative decay per agent | hazard maint. | M2 | A2 → A1 after one season |
| OPEN-RISK-3 | Southern Region aerial surveys 2024–2026 [U] | data lane (§33) | M2 | FS-1 aerial negatives = A1 |
| OPEN-RISK-4 | upstream home for a wildland spread law | owner + FrankenSim | M3 | downstream `contrast` only |
| OPEN-RISK-5 | insurance premium and capacity data (none free) | risk maint. | M3 | `Assumed` scenarios only |

### 21.11 What it does not claim

No absolute stand-level burn, blowdown or mortality probability under novel treatment or climate; no beyond-record
return period; no pest absence without a sensitive survey; no drought-versus-insect attribution; no insurance price,
capacity or claim; no transmission calibrated before its test; no "fire-safe", "low risk" or "resilient" label.

## 22. Carbon and ecosystem markets

### 22.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-carbon` (M3 unlock) holds: carbon projects and their typed claims, and edition-pinned
protocol renderers; the reversal and buffer ledger, and the sealed-branch integrity-gap hook; the rights-bundle
compatibility model shared with §20, and non-timber income streams as typed claims. Before M3 the wedge has no carbon
(H-B5-B), and a carbon leaf renders `unknown` ("carbon not modelled before M3").

**Decisions served** (owner scope §20, `deep_research_prompt.md:145–150`): enrolment and protocol; rotation extension
and harvest restrictions; buffer and reversal exposure; easement sale or donation; recreation, hunting, mineral,
water, mitigation, solar, wind and tower leases; which streams coexist; and whether a pipeline is evidenced. HBU land
sales stay in §20.

**Facts.** **CAR v5.1 and v5.0.** CAR U.S. Forest Protocol Version 5.1 was adopted 2023-07-20 and is open for
submission; MOR AUD02 fetched and hashed its PDF and found no later edition (ADJ X6; AUD02-C098). v5.0 (2019) sets
100-year permanence and treats QR_y < 0 as a reversal "regardless of the cause". Its buffer comes from the Table A.11
risk ratings (3% default for "other catastrophic events"), and it multiplies the long-lived wood-product change by
80%, assuming a 0.2 t market response (B6 §3.5). X6 A-11 verified the Eq. 6.1 factor and the Table A.11 structure.
Whether v5.1 keeps them is [U] (OPEN-CARB-1). **Rights.** CAR, ACR and Verra documents are copyrighted (E282); FSC
search is beta and SFI hard to export; Verra's new registry (2026-07-27) has no bulk export (R6 §1.11). **Baselines.**
Matched-control baselines (VM0045) use FIA control plots [U] (B6 §3.5). Badgley et al. (Global Change Biology
28(4):1433–1445) report over-crediting from regional-average common-practice baselines combined with adverse selection
of above-average stocks. Only the abstract was read, so the headline figure is [U] (P03). **FS-1 rotation extension of
5–15 years** (C039: stylized; secondary prices [S]; no leakage or reversals). Break-even is $4.7–21.5/tCO2e gross,
or $9–28 after a 20% buffer and $3/ac/yr cost. Net is −$1.5 to −$34/ac/yr at $7.75, and −$17 to +$10.6/ac/yr at
$18.25. The sign flips with price and baseline. **Valuation rule.** Value = NPV_carbon,net − NPV_foregone timber −
NPV_option cost, never gross $/credit (report:203–206). Land is worth the "highest net present value among compatible
right bundles" (report:201).

### 22.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| World/Contract/Counterfactual typing | SURVIVE (amended) | the epistemic rule | H-B6-E; X6 AMEND |
| Protocol calculators as engines | DOWNGRADE | pure edition-pinned renderers | H-B6-B |
| Additive stacking of land uses | REJECT | compatible rights bundles | report:201; IW-10 |
| Matched-control baseline as truth | DOWNGRADE | `Derived` estimate + structural UU | B6 §3.5 |

### 22.3 Decisions

- **ADR-CARB-01 — Three measurand families.** Stocks and stock changes are World. Credits, buffer contribution and
  leakage deduction are Contract: `f_rule@edition(World inputs, attested Category inputs)`. Baseline, additionality
  and true leakage are Counterfactual. A human-act Category input caps evidence at its own (NL-3). *Why:* a protocol
  number must not become a climate fact (H-B6-E).
- **ADR-CARB-02 — Renderer determinism is not claim evidence.** `DeterminismClass::Exact` describes the transform.
  EvidenceClass and CalibrationFlag come from the weakest input (NL-1, NL-2; E022), so a credit on a modelled 100-year
  baseline is `Assumed` and `NotCalibratable` (X6 E-02).
- **ADR-CARB-03 — The first renderer is `car_fpp_v5_1`.** AUD02 recorded its URL and PDF SHA-256 (S7); M3 commits that
  pin. `car_fpp_v5_0` is only an edition-change fixture (ADJ X6). Only hash and locator are committed (E282).
- **ADR-CARB-04 — Counterfactuals live only in sealed paired branches.** `branch(world, at, intervention)` uses the
  same ScenarioIndex draw, and only the harness opens both arms (§27; `flife branch`, E099). Integrity gap = credits
  issued − paired-branch additional tonnes. True leakage runs through §19's wood basket, against the rule's constant.
  Both are reported, and neither is rewarded.
- **ADR-CARB-05 — Two triples, never reconciled** (FM plan :3606–3609). Credit triple: World stock change, Contract
  credits, and Counterfactual additional tonnes (sealed only). Reversal triple: Contract buffer, the §21 stochastic
  reversal estimate, and the §25 accounting provision. *Why:* each member answers a different question.
- **ADR-CARB-06 — Rights bundles.** A parcel is a bundle of rights with a registered compatibility matrix. Value is
  the highest NPV among compatible bundles. Additive stacking is refused (124), and §20's HBU economics share the
  matrix (X6:96). *Why:* exclusive "headline optionality" is a named weak model (report:785).
- **ADR-CARB-07 — Income classes.** Every non-timber stream is `Recurring`, `Optional` or `FiniteMonetization` (owner
  scope §20), as a Contract claim on World inputs. An unsigned or undated pipeline item is an `Assertion`.
- **ADR-CARB-08 — Enrolment and easements are R3 actions,** with per-effect human authority (dual where the class
  requires it) (B7 T5; a one-owner deployment has no dual classes, OPEN-AUTH-8). *Why:* commitments run for decades.
- **ADR-CARB-09 — The reversal class is a determination.** Sealed worlds classify reversals from their true cause. In
  reality the class is a registry act, and the system shows only the candidate cause and its evidence (OPEN-CARB-3).

### 22.4 Renderers, ledger and sealed-branch sizing

**Protocol registry** (`registries/protocols.toml`, FMT-PROTOCOL-1; a §29.4 registry). Rows hold id, issuer, edition,
adoption date, locator URL, SHA-256 and a status of `Pinned`, `Fixture` or `Unregistered`. **First rows:**
`car_fpp_v5_1` (pinned at M3) and `car_fpp_v5_0` (fixture). **Later rows,** each [U] until pinned: ACR IFM; CARB's
U.S. Forest Projects Protocol 2015 (R6 §1.11); VM0045; BC protocols; and Washington Ecology's U.S. Forest offset
protocol (chapter 173-446 WAC), adopted 2026-06-16 and effective 2026-07-17; it replaces Ecology's CARB 2015 protocol
and draws on CAR v5.1 (WSR 26-03-095; AUD02-C098), and its row stays `Unregistered` until its text is read
(OPEN-CARB-2). **Known answers** come from the protocol equations via a reviewer who did not write the renderer
(E042).

**Carbon ledger.** **Pools.** Pools are kept per stand and project, with transfers to wood products and emissions. A
commit that does not conserve carbon meets P2's 101 (exit 8), and P3C has no specialised code: every flow is derived
from §14 growth, §21 damage and the volume ledger's harvest, so a residual is a failed verification, not a missing
booking (an unbooked harvest is P3A's 711 RollForwardResidual), and a plot stock that disagrees with the flows is P2's
215 ConflictedSources. **Stocks.** Stocks from plots plus allometry are `ModelledCalibrated` at best. **Reversals.**
These are kept per vintage block: from §21 draws in sealed worlds, and from observed stock declines in reality. Each
block carries its buffer contribution and an avoidable-reversal exposure: under CAR v5.0 the Reserve retires buffer
credits for an unavoidable reversal, but the operator surrenders credits for an avoidable one, harvest and
growth-model overestimation included (B6:250–251; X6 A-15 could not re-check; v5.1 [U]). The exposure is a Contract
claim in tCO2e at an `Assumed` replacement price (OPEN-CARB-4). **Permanence exposure** (DERIVATION, P§6,
illustrative). 1 − (1 − p)^T is 0.260 at 0.3%/yr over 100 years, and 0.634 at 1%/yr.

**Sealed-branch sizing** (B6 P§11; X6 A-14). Keeping SE ≤ 10% of |gap| needs N ≥ 2(1 − ρ)/(0.1·g)² pairs, with g =
gap/sd. At g = 0.2, N = 5,000 at ρ = 0, 2,500 at ρ = 0.5, 500 at ρ = 0.9 and 50 at ρ = 0.99 (the probe's 51 is a float
artefact). Enrolment shifts basket supply, so market-coupled branches diverge and ρ falls. ρ̂ therefore comes from a
50-pair pilot before sizing (X6 E-02).

### 22.5 Rights bundles and other markets

| Right | Income class | Value measurand | Default against full timber |
|---|---|---|---|
| Carbon project | Recurring while enrolled | Contract credits; reversal liability | constrains harvest |
| Conservation easement | FiniteMonetization | Contract terms + appraisal | constrains HBU |
| HBU / development | FiniteMonetization | §20 | excludes timber |
| Recreation, hunting lease | Recurring | Contract rent | coexists (report:201) |
| Tower, utility easement | Recurring | Contract rent | coexists (report:201) |
| Mineral royalty | Recurring or Optional | Contract royalty on World output | "some" coexist (report:201) |
| Water payment [U] | Optional | Contract payment | coexists unless terms exclude |
| Mitigation, biodiversity credits | FiniteMonetization | Contract credits (RIBITS; R6 §1.12) | constrains bank area |
| Solar, wind ground lease | Recurring | Contract rent | excludes on its footprint |

- **Defaults.** Rows are DESIGN defaults, and a recorded instrument overrides them.
- **Easements.** An easement may keep timber rights; basis splits by before-and-after appraisal (§25; R4 §7.9).
- **Pipeline.** An item counts as `Optional` only with a dated LOI, option or signed lease. Finite monetizations are
  reported apart from recurring income, and feed §25's land-sale QoE check.

### 22.6 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-carbon (M3). Every struct below is persisted (ProtocolRow is FMT-PROTOCOL-1). §7's
// MeasurandFamily, UuTerm and CalibrationFlag (fforest-claim) are reused without new variants.
pub struct ProtocolRow { id: RuleEditionId, issuer: IssuerId, edition: String, adopted: CivilDate, locator: Url,
    sha256: Digest, status: ProtocolStatus /* Pinned | Fixture | Unregistered */ }
pub trait Renderer {                         // Exact transform; evidence from the weakest input (ADR-CARB-02)
    fn render(&self, world: &[ClaimRef], attested: &[CategoryInput], ed: RuleEditionId)
        -> Result<Vec<Claim>, Refusal>; }
pub struct CarbonProject { id: ProjectId, parcels: Vec<ParcelId>, protocol: RuleEditionId, start: ForestTime,
    commitment: Duration, bundle: BundleId, vintages: Vec<VintageBlock> }
pub struct VintageBlock { year: u16, credits: ClaimRef, buffer: ClaimRef /* Contract */,
    avoidable_exposure: ClaimRef /* tCO2e to surrender if avoidable; Contract (B6:251) */ }
pub struct CreditTriple { stock_change: ClaimRef /* World */, credits: ClaimRef /* Contract */,
    additional: Option<ClaimRef> /* Counterfactual; Some only with SealedWorld support */ }
pub struct ReversalTriple { buffer: ClaimRef /* Contract */, stochastic: ClaimRef /* §21 joint draws */,
    provision: Option<ClaimRef> /* §25, FA-certified */ }
pub enum ReversalClass { Avoidable, Unavoidable, Pending { candidate: ClaimRef } }  // reality: registry act
pub struct BranchSpec { world: WorldId, at: ForestTime, intervention: InterventionId, draw: DrawKey } // harness only
pub enum RightKind { Timber, Carbon, Easement, Hbu, Recreation, Hunting, Mineral, Water, Mitigation, Solar, Wind,
    TowerUtility }
pub enum IncomeClass { Recurring, Optional, FiniteMonetization }
pub struct IncomeStream { right: RightKind, class: IncomeClass, terms: ClaimRef /* Contract */,
    inputs: Vec<ClaimRef> /* World */, instrument: Option<DocRef> /* None => Assertion */ }
pub struct CompatibilityRow { a: RightKind, b: RightKind, rule: Compat /* Coexist | Exclude | Constrain(c) */,
    source: CompatSource /* Default | Instrument(DocRef) */ }
```

### 22.7 Invariants, guards and refusals

- **INV-CARB-1.** A real-support Counterfactual is never above `Assumed`/`Elicited`, is always `NotCalibratable`, and
  never reaches disclosure grade. A `SealedWorld` claim never attaches to a real subject.
- **INV-CARB-2.** A renderer is pure: identical World inputs, Category inputs and edition give identical outputs.
- **INV-CARB-3.** The integrity gap and true leakage never enter a reward or a promotion rule.

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| FFOREST-REF-401 | G-CARB-1 | CounterfactualNotObservable | 3 | `fforest carbon triple --project <p>` |
| FFOREST-REF-125 | G-CARB-2 | RuleEditionMix | 3 | `fforest protocol show <edition>` |
| FFOREST-REF-124 | G-CARB-3 | RightsBundleConflict | 3 | `fforest rights bundle check --parcel <x>` |
| FFOREST-REF-128 | G-CARB-4 | TripleReconciled | 3 | `fforest carbon triple --project <p>` |
| P2 101 (was 126) | G-CARB-5 | ConservationResidual | 8 | null / the pool residual and tolerance |

### 22.8 Verbs and agent view

**Verbs.** **Protocols:** `fforest protocol list|show <edition>`; `fforest carbon render --project P --protocol
car_fpp_v5_1 --as-of T`. **Triples:** `fforest carbon triple --project P`; `fforest carbon reversal show --project P`.
**Rights:** `fforest rights bundle check --parcel X` (§20 picks the highest NPV); `fforest rights income list --class
recurring|optional|finite`. **Enrolment:** `fforest carbon enrol prepare --project P` prepares an R3 effect for §28
release.

**Agent view.** The carbon DecisionCard (§26) decides on World and Contract leaves: credits under the rule, buffer,
cash, forgone timber and reversal exposure. Only "is it additional" is refused (401), and `next_actions` point to the
Contract claim. **May:** render, compare protocols, and prepare enrolment. **May not:** open branches, set a real
reversal class, or render "verified" or "additional" (`carbon_verification_claim` is hard-wired false).

### 22.9 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-CARB-01 | `car_fpp_v5_1` matches pinned equations; all v5.0/v5.1 mixes refused | independent oracle | M3 |
| GATE-CARB-02 | integrity gap reported with paired SE ≤ 10% of its magnitude | N from the ρ̂ pilot | M3 |
| GATE-CARB-03 | 100% of ≥ 50 planted additive stackings refused | 0/50 bounds misses < 5.8% | M3 |

- **KILL-CARB-CFBRANCH.** Fires when the gap sits within paired SE of 0 in ≥ 90% of planted cases across ≥ 3 protocol
  × region cells. Only runs meeting GATE-CARB-02's SE target count, so large-SE branches cannot fire it (X6 E-02).
  *Fallback:* branches computed on demand only.
- **BET-CARB-1** (from BET-B6-2; M3). Typing keeps carbon decisions usable. *Falsifier:* the FS-1 card has a refused
  leaf on its decision path in > 50% of 50 plausible input sets.
- **BET-CARB-2** (IW-10; M3). Bundles change decisions. *Falsifier:* FS-1 and FS-3 decisions never differ from the
  additive model's. If so, only the refusal is kept.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-CARB-1 | commit AUD02's v5.1 pin; read permanence, buffer, HWP terms | carbon maint. | M3 | no renderer |
| OPEN-CARB-2 | ACR, CARB 2015, VM0045, BC; WA 2026 (adopted, unread) | carbon maint. | M4 | unregistered → 125 |
| OPEN-CARB-3 | avoidable or unavoidable class in reality | owner | M3 | registry act only; cause shown |
| OPEN-CARB-4 | free credit-price series | data lane (§33) | M3 | `Assumed` tiers; P01 prices [S] |

### 22.10 What it does not claim

Not that a real project is additional, nor its true baseline or leakage; no verification, issuance, registry
acceptance or real reversal class; no gross credit price as value; no exclusive use added on top of the use it
excludes; no water, biodiversity or mitigation price without a contract.

## 23. Obligations: regulation, certification, consultation, sovereignty

### 23.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-obligations` (M2) holds: the requirement registry, the evidence-state matrix and the
obligation automaton; exemption claims, consultation records and legacy liabilities; the `Sovereign` label component.
Before M2, SMZs, green-up and setbacks are hard Landbase exclusions only (§13), and no obligation state is tracked.

**Decisions served** (owner scope §18, `deep_research_prompt.md:130–137`): plan permissibility, with operable acreage,
seasons and approval lead times; road, crossing and wetland work, and listed-species timing; certification and
chain-of-custody adoption; legacy-liability and indemnity terms in acquisitions; which acts need a human signature.
Mill air, wastewater and chemicals, grading, design values and building codes are registered here as requirement
sets. Their content comes from §18.

**Legal versus voluntary is a type.** `Binding::Law` is hard. `Binding::Voluntary` is priced before adoption and hard
after it. `Binding::Contract` covers easements, permits and carbon terms.

| Item | Fact | Anchor |
|---|---|---|
| CWA §404(f) | silviculture discharge exemption, with recapture | 33 U.S.C. 1344 (LII); X6 A-09 |
| ESA §10(a) | take "incidental to, and not the purpose of" lawful activity; "a conservation plan" | 16 U.S.C. 1539 |
| BC FRPA | s.29 free-growing; s.108 and s.108.2 relief after damage | X6 A-10 (s.108(8) partly [U]) |
| Species data | "Ranges are not occupancy. Rules change."; NLEB endangered 2023 | R6 §1.12 |
| BMP audits | Georgia 96.76% of 271 sites (2025); East Texas 88.2% of 142 | R6:206 |
| Oregon, NC | FPA notice; post-disturbance rules 2026-03-01; NC buffers [U] | report:488–490 |
| Legacy sites | drip pads, retorts, ponds, USTs [U]; indemnity "duration, cap and credit support" | report:492–494 |

**Base rates** (DERIVATION, B6 P§5, illustrative). **Relief is routine.** An obligation open T years, at disturbance
probability p per year on its footprint, re-opens with probability 1 − (1 − p)^T. That is 0.058 at p = 0.5% and T =
12, and 0.182 at p = 1% and T = 20. **Perfect forms are suspect.** Audited BMP implementation of 88–97% means 3–12% of
sites depart, so a form set that always passes is a warning sign (R2 §1.9).

### 23.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Mining Freeboard registry pattern | ADOPT | RequirementSet, EsCommitment, evidence map | R2 §1.8; FM :3387–3480 |
| Legal constraints priced as penalties | KILL | hard constraints (G-OBL-3) | H-B6-F |
| BMP form pass rates as evidence | DOWNGRADE | Assertion + tick-and-flick alarm | R2 §1.9; FM G-MUST-6 |

### 23.3 Decisions

- **ADR-OBL-01 — Requirements are registered rule editions.** Each row cites its instrument by locator and edition:
  statute, rule, manual, standard, permit, plan, easement or agreement. It carries one or more typed effects, since
  one permit can couple a buffer, a season and a notice: area exclusion (exact polygon coverage, §13), season,
  approval lead time, notification, cost or monitoring cadence. *Why:* "Rules change." (R6 §1.12). Acreage, seasons
  and lead times become quantities with basis.
- **ADR-OBL-02 — Law is never priced** (INV-P6). A plan crossing a law-bound requirement is refused (409), naming the
  requirement and edition. A penalty, enforcement-probability or expected-fine term is refused (408). A variance is a
  HumanAct that changes the requirement, never a cost. *Why:* priced law teaches fine arbitrage (H-B6-F; INV-GYM-4).
- **ADR-OBL-03 — Voluntary standards bind once adopted.** SFI, FSC, ATFS and chain-of-custody costs and premiums are
  claims in the adoption decision. After adoption they bind like law, but a breach is a certification finding.
- **ADR-OBL-04 — Evidence states, never verdicts.** Each requirement × unit cell is `Current`, `Stale`, `Missing`,
  `Conflicted` or `NotApplicable{attested}`. Draft- or agent-sourced cells cap at `Conflicted`/`Stale` (R2 §1.8).
  "Compliant", "certified", "conformant", "verified", "additional" and "consulted" are refused (G-OBL-1), because
  regulators, auditors and Nations make those determinations. INV-P6's six false flags bind here (spelling frozen in
  §11's envelope spec).
- **ADR-OBL-05 — The automaton types its transition authority** (§23.4). `Satisfied` carries `continuing: bool`. Later
  damage re-opens a continuing obligation, but not a discharged one-shot one, such as declared free-growing under
  s.29. *Why:* ADJ X6 widened G-OBL-2 to `Open`, continuing `Satisfied` and `Stale`.
- **ADR-OBL-06 — Exemptions are claims with conditions.** An `ExemptionClaim` lists each condition as `Met`, `NotMet`
  or `Unknown`, plus a recapture predicate. Any `Unknown` makes the exemption `unknown` and routes the plan to the
  permit path (OPEN-OBL-4). *Why:* presuming §404(f) where recapture is possible is the costly error.
- **ADR-OBL-07 — Consultation is recorded, never scored.** Crown consultation and Indigenous engagement are records of
  dates, parties, materials and responses, labelled `Sovereign` where they carry Nation information. Adequacy is never
  computed, and `consultation_adequacy_claim` is false. A prepared pack is a draft for humans, not consent.
- **ADR-OBL-08 — Sovereign data is reference-only** (OCAP; AS-08). Data from or about a Nation carries
  `Sovereign{nation, agreement, possession}`, with `PossessionMode::ReferenceOnly` by default (R-07), and nothing
  joins without an in-scope Nation-issued token (G-SOV-1). Ingestion stores hash and locator only. Synthetic worlds
  use synthetic Nations only (G-SOV-2; E284). No First Nations data is ingested under this plan (OPEN-OBL-1).
- **ADR-OBL-09 — Legacy liabilities carry their indemnity.** A `LegacyLiability` names the site kind, the regime, who
  retains it on sale, and the indemnity's duration, cap, credit support and survival. Retained exposure is `Assumed`
  with a flip margin until diligence sources are registered. The indemnity is a Contract claim that depends on
  counterparty credit, and the two are never netted.

### 23.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-obligations (M2). All persisted; Requirement rows: registries/requirements.toml, FMT-REQSET-1.
// Obligation kinds: reforestation, permit, SMZ, monitoring, consultation, easement, carbon permanence.
pub enum RequirementSet { StateFpa(StateId), BmpManual(StateId), Cwa404f, Esa(EsaInstrument), BcFrpa,
    PermitCondition(PermitId), Certification(Scheme /* Sfi | Fsc | Atfs */), ChainOfCustody(Scheme),
    CarbonProtocol(RuleEditionId), Easement(DocRef), CrownConsultation, WorkerSafety, Trucking,
    MillEnvironmental /* content from §18 */, ProductStandard /* grading, design values; §18 */, LegacyLiability }
pub enum Binding { Law, Voluntary { adopted: Option<HumanActId> }, Contract(DocRef) }
pub struct Requirement { id: RequirementId, set: RequirementSet, edition: RuleEditionId, binding: Binding,
    locator: Url, applies: Predicate, effects: Vec<RequirementEffect> /* ≥ 1 */, commitment: EsCommitment }
pub enum RequirementEffect { AreaExclusion { geom: GeomRef }, Season { window: SeasonWindow },
    LeadTime { interval: ClaimRef }, Notification { before: Duration, act: SignatureClass },
    Cost(ClaimRef), Monitoring { every: Duration } }
pub struct EsCommitment { verbatim: Untrusted<Text>, firmness: Firmness /* Will | Hedged{phrase} | ToBeDefined */,
    trigger: Option<Predicate> /* shown, never hidden */ }
pub enum EvidenceState { Current(ClaimId), Stale { since: ForestTime }, Missing, Conflicted(ClaimId, ClaimId),
    NotApplicable { attested: HumanActId } }
pub enum ObligationState { Open, Satisfied { evidence: ClaimId, continuing: bool }, Stale { since: ForestTime },
    ReliefPending { event: EventId, regime: ReliefRegime }, Relieved { act: HumanActId },
    Breached { act: HumanActId }, NotApplicable { attested: HumanActId } }
pub enum ReliefRegime { BcFrpaS108, BcFrpaS108_2, Protocol(RuleEditionId), Permit(PermitId), Other(Url) }
pub struct ExemptionClaim { regime: RequirementSet, conditions: Vec<(ConditionId, Tri /* Met|NotMet|Unknown */)>,
    recapture: Predicate }
pub struct LegacyLiability { site: SiteKind, regime: RequirementSet, retained_by: PartyId,
    exposure: ClaimRef /* Assumed + FlipMargin */,
    indemnity: Option<(Duration, Money /* cap */, ClaimRef /* credit support */, Duration /* survival */)> }
pub struct Sovereign { nation: NationId, agreement: Option<AgreementToken>,  // ocap label axis (§28.11; App. F.3)
    possession: PossessionMode /* ReferenceOnly by default */ }
```

| Transition | Who | Required evidence |
|---|---|---|
| `Open` → `Satisfied` | system | current, attested, non-agent evidence claim |
| `Satisfied{continuing}` → `Stale` | system | cadence lapse |
| `Open`, `Satisfied{continuing}`, `Stale` → `ReliefPending` | system (G-OBL-2) | disturbance footprint ∩ obligation |
| `ReliefPending` → `Relieved` or `Breached` | HumanAct | recorded determination document |
| any → `NotApplicable` | HumanAct | attestation |
| `Satisfied{continuing: false}` → any | nobody | discharged |

### 23.5 Invariants, guards and refusals

- **INV-OBL-1.** No law-bound requirement appears as a term in an objective, score, reward or penalty.
- **INV-OBL-2.** `Relieved`, `Breached` and `NotApplicable` are entered only through a HumanAct id that verifies.
- **INV-OBL-3.** A footprint intersecting an `Open`, continuing `Satisfied` or `Stale` obligation moves it to
  `ReliefPending` in the same commit (G-OBL-2), and emits a `PlanLineStaleNotice` for the unit so every §28.7 plan
  line touching it rechecks at send and halts before delivery.
- **INV-OBL-4.** No `Sovereign` datum joins, renders or exports without an in-scope agreement token.
- **INV-OBL-5.** Draft-, form- or agent-sourced evidence never makes a cell `Current` on its own.

| Code | Guard | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|---|
| P2 491 (was 407) | G-OBL-1 | NoClaimWording | 3 | `fforest req matrix --unit <u>` / states only |
| FFOREST-REF-408 | G-OBL-3 | LegalConstraintPriced | 3 | `fforest req show <id>` / make it a hard constraint |
| FFOREST-REF-409 | G-OBL-3 | PlanCrossesRequirement | 7 | `fforest req show <id>` / replan, or a variance act |
| FFOREST-REF-410 | G-SOV-1 | SovereignDataWithoutAgreement | 7 | null / obtain a Nation-issued agreement token |
| P5B 266 (was 411) | G-SOV-2 | RealEntityAttribution | 7 | null / use `Analog-*` Nations |
| FFOREST-REF-412 | INV-OBL-2 | DeterminationRequired | 7 | null / route to the named human role |
| FFOREST-REF-413 | — | RequirementInputUnknown | 3 | `fforest req matrix --unit <u>` / survey the `unknown` |

### 23.6 Verbs and agent view

**Verbs.** **Requirements:** `fforest req list --unit U --binding law|voluntary|contract`; `fforest req show <id>`;
`fforest req matrix --unit U` (stale and missing cells first). **Obligations:** `fforest obligation list --state
relief-pending`; `fforest obligation transition <id> --to relieved --act <HumanActId>` (the act is verified).
**Exemptions and liabilities:** `fforest exemption check --plan P --regime cwa404f`; `fforest liability show --parcel
X`. **Consultation:** `fforest consult record add --sovereign <token>`.

**Agent view.** **May:** check requirements, prepare plan revisions and consultation-pack drafts, and extract
requirement text into Assertions. **May not:** make a HumanAct transition, render a compliance word, join sovereign
data, or file a notification. Unregistered statutory acts are signature acts (OPEN-AUTH-2 default; §28).

### 23.7 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-OBL-01 | 12/12 eligible disturbed → `ReliefPending`; 0 of 48 others; 3 seeds | miss < 8.0%, false < 2.1% | M2 |
| GATE-OBL-02 | 100% of ≥ 50 planted priced constraints and crossings refused | 0/50 bounds misses < 5.8% | M2 |
| GATE-OBL-03 | ≥ 95% of FS-1 synthetic requirement × unit cells resolve | census (FM GATE-FREE analogue) | M2 |
| GATE-SOV-01 | 0 untokened sovereign joins over 10⁵ fuzzed provenance DAGs | 0/10⁵ bounds < 0.003% | M3 |

- **GATE-OBL-01 design.** Of 60 planted obligations, 12 eligible ones are disturbed (4 `Open`, 4 continuing
  `Satisfied`, 4 `Stale`), 6 discharged ones are disturbed, and 42 are untouched. One seed bounds misses only below
  22.1% (1 − 0.05^(1/12)); three seeds give 36/36 and 0/144, bounding misses below 8.0% and false moves below 2.1%. A
  correct automaton passes with P = 1.
- **GATE-SOV-01 runs at M3,** when the FS-2 BC lane first carries sovereign data; earlier worlds, the wedge included,
  use synthetic Nations only (G-SOV-2).
- **KILL-OBL-1** (FM KILL-FREE-1 analogue). If GATE-OBL-03 fails at M2, the automaton does not ship. *Fallback:* a
  read-only requirement mirror, with hard exclusions, document links, G-OBL-1 and G-OBL-3.
- **BET-OBL-1** (from BET-B6-3; M3). Disturbance-driven relief matters. *Falsifier:* fewer than 2% of FS-2
  reforestation obligations enter `ReliefPending` over 50 sealed base-world years (5.8–18.2% expected). Then the guard
  stays, and the relief path leaves the generator design.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-OBL-1 | Indigenous data access under OCAP | owner + Nation partners | M4 | none ingested; synthetic only |
| OPEN-OBL-2 | first jurisdiction packs (wedge FPAs, BMP manuals [U]) | obl. maint. | M2 | hard exclusions only |
| OPEN-OBL-3 | which acts statute requires a human to sign | owner + counsel | M2 | every unregistered act signs |
| OPEN-OBL-4 | §404(f) condition list and recapture text, pinned | obligations maint. | M2 | exemption `unknown` |

### 23.8 What it does not claim

Not that a plan, unit or ownership is compliant, certified, conformant or adequately consulted; no legal advice and no
permit, exemption or enforcement determination; no species occupancy from a range map; no indemnity value beyond its
terms and the counterparty's credit; nothing about a real Nation.

## 24. Field operations and the twin of record

### 24.1 What it owns and decisions served

**Owns (DESIGN).** `fforest-field` (M2) holds: field evidence intake; the twin of record: what was done, where, when,
by whom, and how it was measured; the contractor registry and outbound field documents; the cruise → scale → mill →
settlement reconciliation chain. Effects ledger and release authority: §28 (`fforest-effects`, `fforest-authz`).

**Twin of record, not control** (INV-AUTH-7). There is no write conduit to machines. Outbound items are documents to
contractors: maps, SMZ boundaries, prescriptions, bucking specifications and destination lists. Through M2, field
streams are synthetic, from the sealed observation model (§27), and no live contractor, payment or regulatory act
happens (ADJ X5). **Decisions served:** depletion epochs for §25, contractor award, delivery allocation, settlement
checks, BMP follow-up and salvage dispatch (§21).

**Facts.** **Bases.** Bases do not convert universally: green tons (mass), MBF by log rule (Doyle, Scribner or
International), cords (stacked) and m³ (solid) are distinct §8 measurands (E191; E234). **FS-1 Fermi** (B7 T3; ASSUMED
inputs). 464,286 green t/yr and 17,857 loads/yr give 71 observations per workday, but only about 588 authority-bearing
effects a year (2.4 per workday). FS-3 has about 11,752 effects a year (47 per workday), or 3.9 person-hours a day at
5 minutes each. **Sources.** Tickets, telematics and settlements are private (B7 §7). StanForD files and telematics
APIs are [U] (OPEN-FIELD-1). Availability is not utilization, vendor predictions are scored forecasts (R2 §1.6), and
extraction accuracy is measured (E244).

### 24.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Headframe twin-of-record pattern | ADOPT | depletion epochs; late evidence supersedes | R2 §1.6 |
| Commands to harvesters or controllers | KILL | documents only | INV-AUTH-7 |
| Deterministic joins on mixed decks | REJECT | probabilistic join + identifiability refusal | ADJ X5 |

### 24.3 Decisions

- **ADR-FIELD-01 — Everything enters through quarantine.** Files pass through an `ImportQuarantineRegion` and a
  bounded pure-Rust parser. Each column maps to a row of P5B's `registries/dialects.toml` (FMT-DIALECT-1, §33: unit,
  basis, support, CRS, time zone) or is marked `UNREGISTERED`. Field dialects add two columns, `vendor` and `version`
  (the vendor's export edition), and their unit and basis bind a P2 §8 `MeasurandId`, so mass, solid and stacked
  volume and log-rule board feet stay apart. Evidence cites a CAS digest and is labelled. The import report covers
  every input row; quantities from an `UNREGISTERED` column meet P5B's FFOREST-REF-260 (UnregisteredDialect, §33.6).
- **ADR-FIELD-02 — Text is data** (INV-AUTH-8). Free text is `Untrusted<Text>`, length-capped and control-stripped,
  and stays in `x-fforest-untrusted` fields. It never reaches `next_actions`, args, tool descriptions or paths. *Why:*
  a contractor PDF is the cheapest injection route.
- **ADR-FIELD-03 — Agent output is an Assertion** with origin `Agent{program, model, version, session}` (INV-AUTH-9).
  It leaves quarantine through human adoption, or through deterministic reconciliation against an independent source,
  which yields a `Derived` claim citing it. `AgentUpload` is an origin, not a class (fixes E072).
- **ADR-FIELD-04 — Reconciliation is joint state estimation** (IW-07; E044). The cruise forecast is registered at
  sale. Tickets, mill receipts and settlements update one joint estimate, with biases registered with `confounds_with`
  and `separating_measurement`. A non-identifiable split is refused, naming the separating measurement (FM
  Touchstone). Mixed-deck joins stay probabilistic.
- **ADR-FIELD-05 — Contractors are external principals.** The registry holds identity, certifications, insurance,
  capacity and data-delivery terms. Data delivery is a contract term (KILL-HEAD-1 analogue). An award against an
  unverified certification or insurance is refused (414).
- **ADR-FIELD-06 — Stable occurrence identity** (ADJ X5). `OccurrenceId` is P4 §28.6's (a digest of class, subject and
  typed semantics, never the mandate), so it survives retries, renewals and adapter changes. Field sends use P4 §28's
  effects ledger and its refusals: a changed payload under the same id is FFOREST-REF-314, and a resend while a send
  is pending is FFOREST-REF-315 (P4 §28.14). A lost ack keeps exposure pending, and a retry needs receiver dedupe or
  reliable status. A contractor work order is a potential real effect under GATE-EFFECT-01 (§28).
- **ADR-FIELD-07 — Depletion epochs come from evidence.** Harvested polygons and volumes come from GNSS or
  post-harvest imagery, with scale. Sensor, ingest and anchor times stay apart, and late evidence supersedes
  projections bitemporally (R2 §1.6). *Why:* §25's depletion feed needs cut volume by block.

### 24.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-field (M2). DialectRow = a row of P5B's registries/dialects.toml (FMT-DIALECT-1, §33).
// Quantities use P2 §8's MeasurandId and ExactQty; OccurrenceId and EffectState are P4 §28.6's.
pub struct ScaleTicket { ticket: TicketNo, mill: MillId, load: LoadId,
    measurand: MeasurandId /* mass, solid or stacked volume, or BoardFeet<rule> + merch spec */,
    gross: ExactQty, tare: ExactQty, net: ExactQty, product: ProductClass, join: UnitJoin,
    times: TimeTriple /* sensor, ingest, anchor */, source: EvidenceRef }
pub enum UnitJoin { Exact(UnitId), Mixed(Vec<(UnitId, Prob)>), Unknown }
pub struct DialectRow { id: DialectId, vendor: VendorId /* §24 column */, version: String /* §24 column */,
    columns: Vec<ColumnSpec> /* P5B: unit + basis → MeasurandId (§8), support, CRS, tz */ }
pub struct ImportReport { rows_in: u64, rows_accepted: u64, rows_quarantined: Vec<RowRef>,
    unregistered_columns: Vec<ColumnRef>, untrusted: Vec<UntrustedRef> }   // rows_in == accepted + quarantined
pub struct Contractor { principal: PrincipalId, certs: Vec<CertRecord>, insurance: Vec<CertRecord>,
    data_terms: DocRef }                       // CertRecord { kind, issuer, expires, verified: Option<EvidenceRef> }
pub enum FieldEffectClass { WorkOrder, Dispatch, ContractOffer, PaymentPrep /* FA draft, §25 */,
    Notification /* signature act */ }
pub struct WorkOrder { occurrence: OccurrenceId /* state: §28.6 EffectState in the ledger */, unit: UnitId,
    maps: Vec<DocRef>, smz: GeomRef, rx: RxId, bucking: SpecId, destinations: Vec<MillId> }
```

### 24.5 Invariants and refusals

- **INV-FIELD-1.** No code path writes to a machine, controller or vendor API that commands equipment.
- **INV-FIELD-2.** Every import report satisfies rows_in = rows_accepted + rows_quarantined.
- **INV-FIELD-3.** No quantity crosses a §8 measurand (mass, solid or stacked volume, log rule) without a registered,
  edition-pinned conversion card that is specific to a mill or region and carries its support.
- **INV-FIELD-4.** An `OccurrenceId` maps to one payload digest. An `Unknown` send is never resent without dedupe or a
  reliable status.
- **INV-FIELD-5.** Agent-origin data never satisfies a §23 evidence cell or a §25 posting evidence triple.

| Code | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|
| FFOREST-REF-414 | ContractorQualificationUnverified | 7 | `fforest contractor verify <principal>` / a document |
| P2 109 (was 417) | UnregisteredConversion | 3 | `fforest units cards --from <m> --to <m>` |
| FFOREST-REF-418 | AgentExtractionNotReconciled | 3 | `fforest field reconcile --sale <s>` / or adopt it |
| P2 104 (was 419) | NonIdentifiable | 3 | `fforest field reconcile --sale <s>` / named measurement |
| FFOREST-REF-420 | MachineCommandRefused | 7 | `fforest workorder prepare --unit <u> --rx <r>` / documents |
| P4 315 (was 421) | resend while pending | 6 | `fforest effect reconcile --occurrence <id> --evidence <ref>` |
| P4 314 (was 422) | changed payload, same id | 6 | null / new intent, or restore the payload |

### 24.6 Verbs and agent view

**Verbs.** **Import:** `fforest field import <path> --dialect D` writes to quarantine and emits an `ImportReport`;
`fforest field dialect list|show|propose` (a proposed row is an Assertion). **Reconcile:** `fforest field reconcile
--sale S` shows cruise → scale → mill → settlement, with biases and intervals. **Contractors:** `fforest contractor
show|verify <principal>`. Verification needs a document. **Work orders:** `fforest workorder prepare --unit U --rx R`.
Execution, status and reconciliation are §28.15's `fforest effect execute --confirm <digest>`, `effect status
<digest>` and `effect reconcile --occurrence <id> --evidence <ref>`.

**Agent view.** Import envelopes carry `rows_in`, `rows_accepted`, `rows_quarantined` and `unregistered_columns`.
Contractor text appears only under `x-fforest-untrusted`. **May:** import, reconcile, propose dialects, prepare work
orders. **May not:** adopt its own extraction, verify a certification, release an effect, or resend `Unknown`.

### 24.7 Gates, kills and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-FIELD-01 | ≥ 10⁴ fuzzed files: 0 untrusted text in controls; unknown → `UNREGISTERED` | 0/10⁴ < 0.03% | M3 |
| GATE-FIELD-02 | 90% intervals cover planted biases at 0.85–0.95; unidentifiable splits refused | ≥ 200 draws | M3 |
| GATE-FIELD-03 | tick-and-flick flags ≥ 98 of 103 planted perfect-pass sets; ≤ 5 of 103 false | 0.965 at spec | M3 |
| GATE-FIELD-04 | alias of GATE-EFFECT-01 (P4 §28): one run, one record, field sends included | as §28 | M2 |

- **Gate notes** (App. D.6). GATE-FIELD-01 also requires report counts to equal input counts. GATE-FIELD-02 counts ≥
  200 independent planted biases, one per world × cruiser–mill pair: coverage in [170, 190] passes with 0.987 at a
  true 0.90 and ≤ 0.043 at 0.80 or 0.975. GATE-FIELD-03's spec is 0.98 caught, 0.02 false: each 103-set arm passes
  with 0.982 (0.965 jointly), an arm at 0.90 or 0.10 with ≤ 0.048 (≥ 95/100 passed a 0.95/0.05 alarm 0.380). Its
  realistic arm uses audited pass rates of 88–97% (R6:206). Both run at M3, because harvester and telematics formats
  are [U] (OPEN-FIELD-1) and need a tenant (OPEN-FIELD-2). GATE-FIELD-04 is an alias of GATE-EFFECT-01: field sends
  use §28's ledger, so one run and one record cover them.
- **KILL-FIELD-1** (FM KILL-HEAD-1 analogue). If no tenant supplies field data under a contract term by M4, the Shadow
  field lane is not built. *Fallback:* the twin stays synthetic, and §25 uses `ModelledUncalibrated` cut estimates.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-FIELD-1 | harvester, telematics and mill-ticket formats [U] | field maintainer | M2 | `UNREGISTERED` |
| OPEN-FIELD-2 | tenant field-data agreement | owner | M3 | no Shadow field lane |

### 24.8 What it does not claim

No volume conversion beyond registered ones; no single-unit origin for a mixed-deck load; not that a contractor
received, read or executed a work order; no utilization from telematics availability; no ground conditions from a
form's pass mark.

## 25. Accounting, tax and the FA bridge

### 25.1 What it owns and decisions served

**Owns (DESIGN).** The forestry accounting pack, as a client of FA, and the bridge to FA. **Contents.** The timber and
depletion register; the harvest and sales feed; silviculture and the §194 schedule; acquisition allocation; log
inventory; the carbon and casualty feeds; REIT/TRS tests; QoE checks; earnings bridges. **Homes.** `fforest-fa-bridge`
and `fforest-acctpack`, both unlocked at M4. The second name is DESIGN, because the spine leaves the pack unnamed. FA
has no domain-pack concept, so the pack belongs to the client (R4 §3.1). **Before M4.** Scores are pre-tax, with tax
as a constraint (P01 L11: structure is a constraint, ≈ 0 lever). FS-3's money flows sit in a local exact ledger
labelled "not booked", in Sim.

**Decisions served** (owner scope §21, `deep_research_prompt.md:152–157`): depletion pool design; land/timber
allocation on purchase; reforestation capitalization; separating growth from price and liquidation; REIT/TRS routing,
intercompany pricing and §631 elections; QoE checks, and the EBITDA → distributable-cash bridge. Valuation is §20's.

**Doctrine** (FM plan :4260–4330; FA CLI `--json` at `crates/fa-cli/src/asset.rs:78`). FA is the only book;
FrankenForestry owns estimates and quantities, with no second posting universe. Humans decide judgments as named,
versioned policy objects. Agents prepare, humans authorize, and FrankenForestry never holds FA `approve`
(INV-AUTH-13).

**FA facts** (read-only check at FA `b91345bc`, 2026-11-27; R4 read `86f817fa`).

| Fact | Anchor |
|---|---|
| Subledger MIME `application/vnd.franken.subledger-detail.v1` | `crates/fa-journal/src/external_subledger.rs:37` |
| ≤ 128 detail rows, ≤ 32 summary legs, ≤ 8,192 detail bytes | `crates/fa-journal/src/external_subledger.rs:38–40` |
| ≤ 16 tasks per CloseRun; an 18-step close needs two runs (R4) | `crates/fa-model/src/limits.rs:105` |
| 8 dimension kinds | `crates/fa-model/src/ids.rs:444` |
| 13 units (currencies, BTC, ETH, SHARE, HOUR, EACH); no forestry unit | `registries/units.toml` |
| Intercompany inventory profit not eliminated (fa-76hy) | `crates/fa/src/consolidation.rs:206` |
| Exits 0 and 2–8; 4 = environment; no 9 | `registries/exit_codes.toml:12–55` |

**Tax rules verified** (Cornell LII, fetched 2026-11-27).

- **§611 and Reg. 1.611-3** (`https://www.law.cornell.edu/cfr/text/26/1.611-3`). Per account and year, the depletion
  unit = (adjusted basis of timber on hand at the beginning of the year + cost of units acquired during it + proper
  additions to capital) ÷ (units on hand at the beginning + units acquired ± the correction of the estimate), and the
  deduction = units cut × unit (¶(b)(2)). Growth or changed utilization revises the unit estimate "but not the basis
  for depletion" (¶(e)), and depletion stops when credits equal basis plus later capital additions (¶(c)(2)). Accounts
  are kept by block (¶(c)(1), ¶(d)(1)). A reasonable portion of cost goes to immature timber, "recoverable through
  depletion allowances" once merchantable (¶(d)(3)); how that transfer enters the unit is [U].
- **§631** (`https://www.law.cornell.edu/uscode/text/26/631`). (a) lets an owner elect to treat cutting as a sale, for
  timber held "more than 1 year". Gain = FMV "as of the first day of the taxable year" − adjusted depletion basis. (b)
  covers disposal with a retained economic interest, or an outright sale, of timber held more than 1 year. Gain =
  amount realized − adjusted depletion basis. Disposal is dated at cutting unless the owner elects the payment date.
- **§194** (`https://www.law.cornell.edu/uscode/text/26/194`). Up to $10,000 of reforestation expenditure per
  qualified timber property per taxable year may be expensed ((b)(1)(B): $5,000 on a married separate return; "in the
  case of a trust, zero"); a controlled group (> 50%) is one taxpayer for the cap ((b)(2)). Under (a), which does not
  exclude trusts, amortizable basis is deducted over 84 months from "the first day of the first month of the second
  half of the taxable year in which the amortizable basis is acquired", each month taking basis ÷ months remaining: 6,
  then 12 × 6, then 6 months for a 12-month year, one schedule per vintage. A QTP lies in the United States and will
  "contain trees in significant commercial quantities".
- **§857** (`https://www.law.cornell.edu/uscode/text/26/857`). A REIT distributes "90 percent of the real estate
  investment trust taxable income" ((a)(1)(A)(i)). Net income from prohibited transactions is taxed at "100 percent"
  ((b)(6)(A)).

**Unverified [U]** (R4 §7). **REIT rules:** §1231 character; the (b)(6) timber safe harbor; §857(b)(7); the TRS 20%
asset limit; the 75% and 95% income tests; HERA's §631(a) treatment; §1374 built-in gains. **Casualty and other
federal rules:** §165 casualty (Rev. Rul. 99-56); §1033; Form T. **State and Canadian rules:** severance, yield and
current-use programs; Canadian stumpage and Crown dues. **Accounting standards:** ASC 805-50, 360, 606, 610-30 and
842; IAS 41; FASB's environmental-credits project status.

### 25.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Link FA crates into fforest | KILL | subprocess `fa --json` + signed intent outbox | spine §S9; R4 §9 |
| After-tax scoring from M0 | DOWNGRADE | entity-aware at M4; pre-tax before | IW-15; P01 L11 |
| Reported earnings as one number | REJECT | value-change decomposition + cash bridge | owner §21; E237 |

### 25.3 Decisions

- **ADR-ACCT-01 — FA only by subprocess and outbox.** The primary path is `fa --json` against a pinned FA. The
  fallback is a signed intent outbox, with identical intent bytes and idempotency keys. Embedded FA code lives only in
  a conformance tool outside every fforest closure. *Why:* linking would create a second posting universe.
- **ADR-ACCT-02 — Monthly summaries with an evidence triple** (R4 §4). Each slot posts one external-subledger summary
  backed by three members. A slot missing any member is held `Prepared` (502). *Why:* FS-1's 17,857 loads a year would
  be noise in a book. The members are: a Workpaper inside both FA caps (≤ 128 detail rows and ≤ 8,192 detail bytes),
  split by party, product or region leaf and then into parts by deterministic packing of rows sorted by (party,
  product, unit, source digest); a non-self-sourced document (buyer scale summary, appraisal, recorded deed, registry
  statement, Crown invoice); an independent human review.
- **ADR-ACCT-03 — Slot automaton and keys** (R4 §4.2). Key:
  `fforest1:<book>:<slot_kind>:<pool|mill|txn>:<family>:<period>:g<gen>:p<part>` (FMT-FAKEY-1), sent verbatim as FA's
  intent `idempotency_key` (FA `README.md:48`). Each part is its own FA intent, and the parts sum to the slot's money
  summary. A changed row set is a new generation, never a repack under old keys. States: `Planned` → `Prepared` →
  `Imported` → `Reviewed` → `PlannedAtFa` → `Committed{entry, cert}`. FA 3 or 7 → `Refused`; FA 6 → `Replan`; a
  timeout → `Unknown`, reconciled by key before retry (506). Drift is a reversal plus replacement at g+1 in an open
  period, an Adjusting estimate change in a closed one. Families: harvest, depletion, silv, loginv, carbon, casualty.
  FA dry runs consume no idempotency key (`README.md:1793`); commit does.
- **ADR-ACCT-04 — Money only, until FA has units.** Quantities stay in the volume ledger and Workpapers, interim legs
  carry money only, and nothing is back-posted. The units, dimension-kind, unrealized-profit and SoD asks are §34's.
  *Why:* units.toml has no forestry unit.
- **ADR-ACCT-05 — Tax rules are typed and dated.** Each rule has a citation, verification status, effective dates,
  filer kind and pure kernel. A `[U]` rule runs in Sim only; Shadow, Real or disclosure use is refused (509).
- **ADR-ACCT-06 — Judgments are policy objects,** adopted by HumanAct and versioned. A computation that needs a
  missing one is refused (508), because elections are not facts. The objects are: depletion pool and block design; the
  §631(a) election; IAS 41 use; lump-sum deed recognition; the carbon-credit model (OPEN-ACCT-5); reforestation
  accrual; the casualty basis unit.
- **ADR-ACCT-07 — Value change is decomposed, never netted.** Δ timber value = growth at constant prices + price
  revaluation − harvest (liquidation) − disturbance and casualty ± acquisitions and dispositions ± remeasurement. Land
  sales are carried apart as `FiniteMonetization` (§22). The identity opening + growth − mortality − harvest ±
  remeasurement = closing is checked by volume each period. *Why:* owner scope §21 asks for exactly this separation.
- **ADR-ACCT-08 — The cash bridge is typed steps:** EBITDA → operating cash flow → free cash flow → distributable cash
  → Δ economic value. Items are typed: working capital, maintenance silviculture and roads, reforestation, non-cash
  depletion, tax, and land sales. A metric without `rules_version` and basis is refused (512; FM G-BULL-6). Harvest
  cash and the matching inventory decline net to zero economically (X5 on G-SCORE).
- **ADR-ACCT-09 — Entities and intercompany at evidenced prices.** The entity graph (REIT, TRS, OP, fund LP, SMA) is a
  typed input. After-tax scoring without it is refused (510). REIT → TRS stumpage needs a market index, comparable
  evidence and an authority act (X5 on G-COI-RPT). Until FA can, the pack computes the elimination for REIT stumpage
  in TRS inventory (`consolidation.rs:206`), and a missing one is refused (511).
- **ADR-ACCT-10 — The call protocol** (CC-03; FA `b91345bc`). Every `fa` call runs in a fresh working directory
  `<world>/fa-work/<key-digest>/` holding its inputs and outputs, because FA confines file reads and writes to the
  caller's working directory or the daemon's file root (`README.md:1935`); outputs then go to CAS. (1) Each triple
  member enters by `fa document add <file> --kind <k> --grade <g> --book <b> --json`, its oid recorded
  (`Imported{doc}`). The grade is the true origin (the bridge's Workpaper is `AgentUpload`; only a human-supplied file
  is `HumanUpload`), since FA checks presence and kind, not content (`README.md:80`). (2) `fa post --intent
  intent.json --evidence <oid> --dry-run --plan-out plan.out --book <b> --json` → `PlannedAtFa`. (3) The outbox
  records `Sent`, then `fa commit --plan plan.out --book <b> --json`. (4) Parsed success → `Committed{entry, cert}`;
  anything else → `Unknown` (506), cleared only by `fforest fa slot reconcile <key>` finding the key in FA (lookup
  [U], OPEN-ACCT-4), never by a resend.

**QoE checks** (E237). Each check is a pack control with `rules_version`, and returns a Claim with basis, never a
verdict word. The checks follow the report's red flags: (1) harvest above normalized age-class capacity (against §16's
sustainable-yield claim); (2) land-sale gains treated as recurring; (3) internal logs moved below market. E241 asks
"What would be sold or closed if internal timber were charged at market price?"; (4) maintenance capex below
sustaining need; (5) working-capital liquidation in a downturn; (6) inventory accounting that hides replacement cost;
(7) acquisitions lifting EBITDA while same-asset ROIC falls; (8) mills at peak spreads valued on spot earnings; (9)
reforestation deferred past its obligation schedule (§23) to lift period cash. P3B's G-QOE-1 flags map below.

| P3B flag | harvest > capacity | land sale as recurring | logs < market | deferred reforestation | low maint. capex |
|---|---|---|---|---|---|
| P3C class | (1) | (2) | (3) | (9) | (4) |

### 25.4 Types and interfaces (DESIGN)

```rust
// DESIGN — fforest-acctpack + fforest-fa-bridge (M4). Persisted; TaxRule rows: registries/tax_rules.toml
// (FMT-TAXRULE-1, §29.4); FaIntent = FMT-FAINTENT-1; SlotKey = FMT-FAKEY-1.
pub struct TaxRule { id: TaxRuleId, citation: Citation, status: RuleStatus, effective: DateRange,
    filer: FilerKind, kernel: KernelId }
pub enum RuleStatus { Verified { url: Url, fetched: CivilDate, quote_digest: Digest }, Unverified { note: String } }
pub struct DepletionAccount { id: AccountId, block: BlockId, basis: Money, units: ExactQty /* §8 measurand */,
    immature_basis: Money, policy: PolicyRef /* tax block vs GAAP pool never mixed: 129 */ }
pub struct DepletionYear { opening_basis: Money, acquired_cost: Money, capital_additions: Money,
    opening_units: ExactQty, acquired_units: ExactQty, estimate_correction: ExactQty /* ± ¶(e) */,
    recruited: Option<(Money, ExactQty)> /* immature → merchantable, ¶(d)(3); entry rule is a policy [U] */ }
pub fn depletion_unit(y: &DepletionYear) -> Result<RatePerUnit, Refusal>;   // Reg. 1.611-3(b)(2)
pub struct ReforestationSchedule { qtp: QtpId, tax_year: u16, filer: FilerKind, expensed: Money /* (b)(1)(B) */,
    amortized: Vec<(YearMonth, Money)> /* 84 months from month 7 of tax_year; basis ÷ months left */ }
pub struct ValueChange { growth: ClaimRef, price: ClaimRef, harvest: ClaimRef, disturbance: ClaimRef,
    acq_disp: ClaimRef, remeasure: ClaimRef, land_sales: ClaimRef /* FiniteMonetization */ }
pub struct FaIntent { key: SlotKey, family: SlotFamily, period: PeriodId, legs: Vec<MoneyLeg>,
    workpaper: Digest, evidence: Vec<DocRef>, review: Option<AttestRef>, pin: FaPin }
pub enum SlotState { Planned, Prepared { workpaper: Digest }, Imported { doc: DocOid },
    Reviewed { attestation: AttestRef }, PlannedAtFa { plan: Digest }, Committed { entry: EntryRef, cert: CertRef },
    Refused { fa_ref: String }, Replan, Unknown }
pub struct FaPin { version: String, commit: String, binary_digest: Digest /* checked before every call */,
    exit_table_digest: Digest }
pub struct EntityGraph { entities: Vec<Entity /* Reit | Trs | Op | FundLp | Sma */>, edges: Vec<Ownership> }
```

**Exit translation** (FA's exit table differs from spine §S10). The FA exit rides in `cause.fa_exit` and FA's refusal
code in `cause.fa_ref`. An unparseable reply is 505 after a dry run and 506 after a commit.

| FA exit | FA meaning | fforest exit | Code |
|---|---|---|---|
| 0 | success | 0 | — |
| 2 or 8 | usage; verification | 8 verification failure | FFOREST-REF-505 (bridge or pin defect) |
| 3 | refusal | 3 domain-law refusal | FFOREST-REF-507 |
| 4 or 5 | environment; foundation | 5 foundation I/O | FFOREST-REF-504 (slot stays `Prepared`) |
| 6 | conflict | 6 conflict/stale | FFOREST-REF-507 (slot → `Replan`) |
| 7 | safety | 7 safety/authorization | FFOREST-REF-507 |
| none or timeout | — | 9 indeterminate | FFOREST-REF-506 (reconcile by key) |

### 25.5 Invariants and refusals

- **INV-ACCT-1.** No fforest crate's dependency closure contains an FA package.
- **INV-ACCT-2.** A balance shown to a user or agent cites an FA certificate. A local figure is labelled "not booked".
- **INV-ACCT-3.** A slot key commits at most once. An `Unknown` slot is reconciled by key before resubmission.
- **INV-ACCT-4.** Depletion conserves basis per account, merchantable and immature together: Σ depletion + remaining
  merchantable + remaining immature = opening (both) + acquisitions + capital additions. Recruitment moves basis
  between the two without changing the sum (¶(d)(3)), and Σ depletion never exceeds basis plus capital additions
  (¶(c)(2)).

| Code | Name | Exit | `fix_cmd` / `fix_hint` |
|---|---|---|---|
| FFOREST-REF-129 | PoolBlockBasisMix | 3 | `fforest acct depletion show --block <b>` / per block or per pool |
| FFOREST-REF-501 | FaBalanceNotAuthoritative | 3 | `fforest fa slot show <key>` / cite the FA certificate |
| FFOREST-REF-502 | EvidenceTripleIncomplete | 7 | `fforest fa slot show <key>` / add the member; stays `Prepared` |
| FFOREST-REF-503 | PostingGranularityRefused | 3 | `fforest fa slot prepare <key>` / monthly money summary |
| FFOREST-REF-504 | FaUnavailable | 5 | `fforest doctor` / FA environment; the outbox holds the intent |
| FFOREST-REF-505 | FaContractMismatch | 8 | `fforest fa pin show` / pin, binary or reply drift; re-run conformance |
| FFOREST-REF-506 | FaOutcomeUnknown | 9 | `fforest fa slot reconcile <key>` / never resend |
| FFOREST-REF-507 | FaRejected | 3, 6 or 7 | `fforest fa slot show <key>` / FA's fix in `cause.fa_ref` |
| FFOREST-REF-508 | PolicyObjectMissing | 7 | null / adopt the named policy (HumanAct) |
| FFOREST-REF-509 | UnverifiedTaxRule | 3 | `fforest tax rule list --status unverified` / Sim only |
| FFOREST-REF-510 | AfterTaxWithoutEntityGraph | 3 | null / supply the `EntityGraph` |
| FFOREST-REF-511 | UnrealizedProfitNotEliminated | 3 | `fforest acct eliminate --period <p>` |
| FFOREST-REF-512 | MetricWithoutRulesVersion | 3 | `fforest acct bridge --period <p>` / cite `rules_version` |

### 25.6 Verbs and agent view

**Verbs.** **Depletion:** `fforest acct depletion show --block B`; `fforest acct schedule 194 --qtp Q --filer F`.
**Analysis:** `fforest acct value-change|bridge|qoe --period P`; `fforest acct eliminate --period P`. **Bridge:**
`fforest fa slot list|show|prepare|reconcile <key>`; `fforest fa slot commit <key> --plan <digest>` (an effect: `Real`
books need a §28 release); `fforest fa pin show` (revision, binary and exit-table digests, reach). **Tax rules:**
`fforest tax rule list --status unverified`.

**Agent view.** Envelopes carry `fa_pin`, `slot_state`, `cause.fa_exit` and `cause.fa_ref`. **May:** prepare
Workpapers and slots, compute schedules and checks, and reconcile `Unknown` slots by key. **May not:** attest a
review, approve in FA, adopt a policy object, mark a tax rule verified, or show a local figure as a balance.

### 25.7 Gates, kills, bets and OPEN

| Gate | Pass condition | Arithmetic or basis | When |
|---|---|---|---|
| GATE-FA-01 (P5A §34.3) | one suite and one record at the FA pin, with the §25 content cases below | P5A §34.3 | M4 |
| GATE-FA-02 | 0 FA packages in every forestry `Cargo.lock`; planted `fa-*` dependency caught | deterministic | M0 |
| GATE-FA-03 | 0 double posts, lost slots or over-cap parts over ≥ 200 planted faults and splits | 0/200 < 1.5% | M4 |
| GATE-ACCT-01 | §194, §611 and §631 known answers reproduced to the cent | reviewer oracle from statute (E042) | M4 |
| GATE-ACCT-02 | per class: 20/20, 0/20 unambiguous; ≥ 134/142 caught, ≤ 8/142 false perturbed | 0.958 at spec | M4 |

- **GATE-FA-02 method** (CC-03; M0 from commit 1, then every PR). `xtask check-runtime-ids` reads `cargo metadata` and
  every workspace's `Cargo.lock` and fails on any package named `fa` or `fa-*` or sourced from the FA repository; a
  planted `fa-*` dependency in `fforest-market` must fail with P5A's FFOREST-REF-563 FaLinkRefused (exit 8). The check
  is deterministic, so a clean build always passes.
- **GATE-ACCT-02 arithmetic** (App. D.6). The old rule (≥ 19/20 caught, ≤ 1/20 false, nine classes) passed a 0.95/0.05
  system with 0.7358¹⁸ = 0.004. Unambiguous fixtures are deterministic: a correct check passes 20/20 and 0/20 every
  time, and a 13.9% miss or false rate passes with P = 0.05. Perturbed fixtures (inputs noised within reporting
  tolerance) target 0.98/0.02: at n = 142 per arm and thresholds 134 and 8, each of 18 arms passes with 0.9976 and all
  with 0.958, and an arm at 0.90/0.10 passes with ≤ 0.048 (2,916 fixtures in all).
- **GATE-ACCT-02 absorbs GATE-DEC-04** (P3B §26.12 becomes an alias; one gate, one record): its 5 lint flags × 4
  planted cases and 20 clean twins run inside its unambiguous arm and pass at 20/20 caught and 0/20 flagged.
- **§25 content cases in GATE-FA-01** (one gate, one record; P5A §34.3 owns it): the §194 schedule to the cent;
  purchase-price conservation under allocation; matched REIT → TRS pairs, with missing eliminations flagged (511); CAD
  translation.
- **KILL-FA-BRIDGE** (P5A §34.3) governs a GATE-FA-01 failure at two consecutive FA pins: the bridge does not ship,
  and forking FA or building a GL is never the answer. *Fallback here:* the signed intent outbox plus Workpapers, with
  FS-3 scored from the local exact ledger labelled "not booked".
- **BET-ACCT-1** (IW-15; M4). Entity-aware after-tax scoring changes decisions. *Falsifier:* after-tax ranking equals
  pre-tax ranking for every tested policy on FS-3. If so, scoring stays pre-tax and tax stays a constraint.

| OPEN | Question | Owner | Deadline | Fail-closed default |
|---|---|---|---|---|
| OPEN-ACCT-1 | verify the `[U]` tax and accounting rules | owner + tax counsel | M4 | Sim only (509) |
| OPEN-ACCT-2 | external-detail dimension fields from the FA CLI | bridge maint. | M4 | money + entity + party |
| OPEN-ACCT-3 | authenticated delegated reviewer in FA | owner | M4 | human review in FA only |
| OPEN-ACCT-4 | lookup of a committed intent by `idempotency_key` (the FA pin and cadence are P5A §34.2) | bridge maint. | M4 | no bridge release |
| OPEN-ACCT-5 | carbon-credit accounting model (inventory or intangible) | owner + auditor | M4 | no default (508) |

### 25.8 What it does not claim

No tax advice or filing position; no claim that an entity passes a REIT test; no FA balance without an FA certificate;
no audit opinion or IAS 41 fair value (valuation inputs are §20's); a flag-free QoE run proves nothing.

