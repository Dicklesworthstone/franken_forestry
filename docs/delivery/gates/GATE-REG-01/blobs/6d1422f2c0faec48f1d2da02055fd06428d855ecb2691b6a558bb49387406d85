## 13. Landbase compilation (ingest closure)

### 13.1 What it owns and decisions served

- **Owns (DESIGN).** The compile step that turns admitted geospatial and tabular sources into a sealed,
  coordinate-free `Landbase`. The artifact type lives in `fforest-landbase` (main; modules `manifest`,
  `coverage`, `terrain`, `network`, `amend`). The compiler lives in the ingest closure (`fforest-geo` for
  formats and CRS, `fforest-ingest::compile` for assembly). Kernels read only the compiled artifact. §9 defines
  spatial support and change-of-support rules. §33 owns sources, mirrors, licence tiers and confidentiality.
  This section owns the artifact, the compiler and their gates.
- **Decisions served.** Harvest-unit eligibility, adjacency, green-up and maximum opening area (§16); operability
  (ground vs cable slope, wet-season access; §16, §17, §24); haul distance and route class (§17, §19); SMZ/riparian
  exclusions (§23); stand area, slope, aspect and eco unit for growth (§14); disturbance footprints and edge
  exposure (§21).
- **Base rates.**
  - FS-1 is 100,000 ac = 404.7 km² = 449,651 cells at 30 m or 4,046,856 at 10 m (DERIVATION,
    `deliverables/scripts/b1_landbase_fermi.py`, X2 A-02).
  - Binary centre-in rasterization error, p95: 40-ac stands 1.75% at 30 m and 0.32% at 10 m; SMZ strips 11.42% and
    1.38%. Exact polygon∩cell coverage has zero rasterization error on quantized projected geometry (B1 §6.6; X2
    E-01).
  - Coverage table (5 layers × 1.15 = 5.75 rows/cell, 16–24 B/row; DERIVATION, X2 E-01): wedge (25k ac) 10–16 MB at
    30 m; FS-1 41–62 MB at 30 m (372–558 MB at 10 m); FS-3 (10.4M ac) 4.3–6.5 GB (38.7–58.1 GB at 10 m).
  - Atom table (40 B fixed rows): ≈ 22 MB at FS-1 at 1.2 atoms/cell [U] (DERIVATION).
  - **FACT.** Native public rasters are 30 m: TreeMap 2023 (E255, E285), LANDFIRE LF 2025 (E258, E287), LCMS and
    Annual NLCD (E258, E272). 3DEP national baseline completed 2026-09-30, free and unrestricted (E288). The suite
    lacks geospatial capability (AS-06; E120, E122); mining's `fmine-crs` lacks Albers, LCC and rasters (X2 A-10).

### 13.2 Verdicts on method

Verdicts H-B1-D…F and H-B2-B: Appendix A.2.

### 13.3 Decisions

- **ADR-LB-01: 30 m default analysis index with exact polygon coverage and per-process resolution refinement
  (FS-02).** The 30 m default index aligns to TreeMap and LANDFIRE, with exact integer coverage (cm²) per connected
  face. Resolution is a per-process decision driven by error budget, not restricted to slope: native-resolution
  sources (USGS 3DEP ~10 m / 1 m DEMs and lidar where available, checked 2026-11-28; Sentinel in MVC-1+) refine
  sub-cell slope, retention strips, stream/road crossings, wind edges and fuel connectivity offline into compact
  sufficient statistics carrying a `ResolutionCertificate`. Fine sources keep their native support as mirrored (§33.4
  `ProductRecord.native`, §33.8); only the consuming process resamples, and its certificate names that product. *Why:*
  exact polygon coverage removes binary rasterization error conditional on source geometry, avoiding a blanket 10 m
  grid (9× rows, 38.7–58.1 GB at FS-3), but does not eliminate sub-cell biophysical or terrain aggregation error;
  adaptive per-process refinement captures resolution-sensitive decisions without national 1 m simulation. *Rejected:*
  blanket 10 m/1 m simulation everywhere, at 9× the rows; assuming 30 m exact coverage removes sub-cell resolution
  error, which it does not (above); binary centre-in rasterization (p95 error 1.75–11.42% at 30 m).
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
- **ADR-LB-06: Own the GeoTIFF/COG subset.** The ingest-only `tiff` crate is OPEN-GEO-TIFF. *Why:* the required
  strip/tile, DEFLATE/LZW/PackBits, predictor 2/3, GeoKey and overview subset has a bounded test surface (B1 §6.6).
  Keeping that surface local avoids pulling a general GIS dependency graph into the oracle comparison. *Rejected:*
  general geo crates, whose additional parsers enlarge the version and parity surface (H-B1-D).

### 13.4 Types and interfaces (DESIGN)

```rust
// §8.4 core scalars and Known<T>; TileId, UnitId, CellId, LandbaseId and FootprintRef live in fforest-core::ids.
// TileId is ordered (y, x) tile index on the manifest's pinned grid, including its origin.
// CellId is grid-scoped; UnitId is artifact-scoped. Join across artifacts only through an amendment map.
pub struct TileId { pub y: i32, pub x: i32 }
pub struct UnitId(pub u32);
pub struct LandbaseId(pub Digest32); // S0 content key; binds sealed manifest and table roots
pub enum FootprintGranularity { ExactFaces { faces: Digest32 }, // S0 ids, like FootprintRef (§22.6 RightsBundle)
    ConservativeEnvelope { faces: Digest32, area_slack_cm2: u64 } }
pub struct FootprintRef { pub landbase: LandbaseId, pub atoms: Digest32, // S0 ids
    pub granularity: FootprintGranularity } // sorted connected-face keys (FS-01)
pub struct EcoUnitCode(pub String); // ECOMAP07 MAP_UNIT_SYMBOL (§33.4), e.g. "232Fb"
pub struct FvsSnEcoUnit(pub String); // checked FVS-SN eco-unit key: OPEN-LB-6 crosswalk of an EcoUnitCode
pub struct CrsCode(pub String); // registered EPSG code (e.g. "EPSG:5070", "EPSG:3005")
pub enum Producer { FforestGeo { version: String }, ExternalOracle { tool: String, version: String } }
pub enum TerrainSource { Dem30, Dem10Sparse, NativeFine { res_dm: u16 } }
pub struct ResolutionCertificate { pub process: String, pub source_product: String, // §33.4 product_id read
    pub native_support_dm: u16, // ProductRecord.native as published, never pre-resampled (§33.8)
    pub analysis_cell_m: u16, pub positional_err_mm: u32, pub aggregation_err: Ratio,
    pub decision_sensitive: bool } // FS-02
pub enum DistanceBasis { GeodesicEllipsoid, LocalTangentGround, ProjectedGrid { max_scale_err_ppm: u32 } }
pub struct VerticalRef { pub datum: String, pub units: String, pub epoch: Option<String> } // NAVD88, CGVD2013
pub struct LocalMetricSpec { pub max_scale_anisotropy_ppm: u32, pub max_tile_convergence_var_ddeg: u16,
    pub slope_err_permille: u16 } // FS-03
pub struct AgentCode(pub String); // disturbance agent code (§21)
pub struct Vintage { pub year: u16, pub edition: String } // pinned source release vintage (§33)
// fforest-landbase (main, std-only). CRS and grid origin live in the manifest.
pub struct LandbaseManifest { // the only place a CRS appears
    pub crs: CrsCode, // registered code, e.g. EPSG:5070, EPSG:3005
    pub vertical_ref: VerticalRef, // admitted elevation datum, units, epoch (FS-03; 157 on mismatch)
    pub metric: LocalMetricSpec, // local Jacobian scale and within-tile convergence bounds (FS-03)
    pub cell_m: u16, // 30 (ADR-LB-01)
    pub tile_cells: u32, // TARGET 1,024 x 1,024 cells (about 30.7 km at 30 m)
    pub terrain_subgrid_m: Option<u16>, // 10 where a sparse terrain tile exists
    pub convergence: Vec<(TileId, i32)>, // grid north -> true north per tile, 10⁻⁴ deg
    pub inputs: Vec<SourceInput>, // source, sha256, licence tier, vintage (§33)
    pub producer: Producer, // FforestGeo{version} | ExternalOracle{tool, version}
    pub grid_origin_mm: [i64; 2], // registry easting/northing origin; default [0, 0]
    pub transforms: Vec<Digest32>, // admitted operation receipts, in input order
    pub tolerances: [u32; 4], // segmentation mm, snapping mm, projection ppm, access mm (B3D-FINAL-04)
    pub horizon_start: ForestTime, // opening history is recorded before this
}
pub struct CellId { pub tile: TileId, pub row: u16, pub col: u16 } // row/col within manifest grid
pub enum UnitRef { Stand(StandId), Parcel(ParcelId), Smz(SmzId), Soil(SoilComponentId), Road(EdgeId),
    ExternalOpening(ExternalOpeningId) } // typed coverage handle; never UnitId
pub struct CoverageAtom { pub cell: CellId, pub idx: u16,
    pub slots: [u32; 6], pub area_cm2: u32 } // per-layer dictionary index; 0 = empty, all-zero = no-data
pub struct Coverage { pub cell: CellId, pub unit: UnitRef, pub area_cm2: u32 } // Σ atoms holding `unit`
pub struct CellTerrain { pub cell: CellId, pub elev_dm: i32, pub slope_permille: u16,
    pub aspect_ddeg: Option<u16> } // None where slope_permille == 0
pub struct UnitTerrain { pub unit: UnitRef, pub slope_p50_permille: u16, pub slope_p90_permille: u16,
    pub class: TerrainClass, pub source: TerrainSource } // Dem30 | Dem10Sparse
pub struct StandSite { pub stand: StandId, // growth-member inputs (§14)
    pub slope_permille: u16, // area-weighted tan(slope) x 1000 (FVS SLOPE)
    pub slope_cos_aspect_permille: i16, // area-weighted SLOPE·cos(aspect) x 1000 (sn/dgf.f:1126)
    pub slope_sin_aspect_permille: i16, // area-weighted SLOPE·sin(aspect) x 1000 (sn/dgf.f:1127)
    pub aspect_ddeg: Option<u16>, // atan2 of the two sums; None when their resultant is 0
    pub eco_unit: Known<EcoUnitCode>, pub elev_dm: i32 }
pub enum TerrainClass { Ground, GroundSteep, CableCandidate, Unknown } // thresholds from a rule edition
pub struct Adjacency { pub a: UnitRef, pub b: UnitRef, pub shared_edge_mm: u64, pub corner_contact: bool,
    pub gap_mm: u64, pub bearing_ddeg: Option<u16> } // true-north bearing of a's outward normal; None: sums to 0
pub enum OpeningKind { // cause is evidence, not inference
    VerifiedClearcut, VerifiedPartialCut, VerifiedSalvage, // owner records or harvest notifications
    NaturalDisturbance { agent: AgentCode }, // event evidence (§21)
    LcmsFastLossInferred, LandfireDisturbanceInferred } // remote-sensed loss; cause not established
pub struct OpeningRecord { pub unit: UnitRef, pub footprint: FootprintRef, pub opened_at: Known<ForestTime>,
    pub kind: OpeningKind, pub evidence: EvidenceRef }
pub struct FaceId(pub u64); // distinct connected face; never merged across disjoint components (FS-01)
pub struct FaceIncidence { pub a: FaceId, pub b: FaceId, pub shared_edge_mm: u64, pub corner_contact: bool,
    pub gap_mm: u64, pub bearing_ddeg: Option<u16>, pub edition: RuleEditionId }
pub struct AmendmentFaceMap { pub parent: FaceId, pub children: Vec<FaceId> }
pub struct ExternalOpening { pub id: ExternalOpeningId, pub footprint: FootprintRef, pub area: ExactQty, // m², scale 4: integer cm²
    pub opened_at: Known<ForestTime>, pub kind: OpeningKind } // no neighbour identity (INV-DATA-2)
pub struct NetworkEdge { pub id: EdgeId, pub from: NodeId, pub to: NodeId, pub length_mm: u64,
    pub distance_basis: DistanceBasis, pub class: RoadClass, pub grade_permille: i16, pub season: SeasonMask }
pub enum RoadClass { Paved, AllWeather, DryWeather, Native, Closed } // surface standard: §17 speeds and upgrades
pub struct MarketAttach { pub node: MarketNodeId, pub at: NodeId } // §19 MarketNode; `at` lies in its haul_cell
pub struct RouteClaim { pub from: UnitId, pub to: MarketNodeId, pub distance: ExactQty, // m, scale 3: integer mm
    pub distance_basis: DistanceBasis, pub class_mix: Vec<(RoadClass, ExactQty)>, pub season: SeasonMask,
    pub provenance: ProvenanceRef } // compiled here; consumed by §17 (same fields)
pub struct HarvestUnit { pub id: UnitId, pub stands: Vec<StandId>, pub area: AreaGis } // area_gis fact, not a Claim
pub struct LandbaseAmendment { pub base: LandbaseId, pub ops: Vec<AmendOp>, pub result: LandbaseId }
pub enum AmendOp { SplitStand { stand: StandId, by: SourceRef }, MergeStands(Vec<StandId>),
    AddOpening(OpeningRecord), ReclassifyOpening { unit: UnitRef, kind: OpeningKind, evidence: EvidenceRef },
    RefineFace { face: FaceId, by: SourceRef, map: AmendmentFaceMap },
    AddTerrainTile(TileId), ReplaceSource(SourceInput) }   // applied in order (ADR-LB-05)
pub struct SourceInput { pub source: SourceRef, pub sha256: Sha256, pub tier: LicenceTier, pub vintage: Vintage }
pub trait LandbaseView { // K0 kernel read API, frozen at BD-149; absent evidence reads Unknown, never zero
    fn landbase_id(&self) -> LandbaseId; fn manifest(&self) -> &LandbaseManifest;
    fn knownness(&self, u: UnitRef) -> Knownness; fn coverage(&self, u: UnitRef) -> Known<Vec<Coverage>>;
    fn atoms(&self, c: CellId) -> Known<Vec<CoverageAtom>>; fn area_gis(&self, u: UnitRef) -> Known<AreaGis>;
    fn footprint_atoms(&self, f: &FootprintRef) -> Known<Vec<(CellId, u16, u32)>>;
    fn resolve_support(&self, s: &SpatialSupport) -> Result<Vec<(CellId, u16, u32)>, Refusal>; // 120 or 102
    fn cell_terrain(&self, c: CellId) -> Known<CellTerrain>; fn unit_terrain(&self, u: UnitRef) -> Known<UnitTerrain>;
    fn terrain_class(&self, u: UnitRef, w: &WorldKind, t: Option<&TerrainThresholds>) -> Known<TerrainRead>;
    fn stand_footprint(&self, s: StandId) -> Known<FootprintRef>; // its ExactFaces footprints row;
    // Unknown(NoEvidence) for a stand without coverage (B3D-WP-04-106)
    fn stand_site(&self, s: StandId) -> Known<StandSite>; fn harvest_unit(&self, id: UnitId) -> Known<HarvestUnit>;
    fn harvest_unit_class(&self, id: UnitId, w: &WorldKind, t: Option<&TerrainThresholds>) -> Known<TerrainRead>;
    // over the unit's stands by terrain_class's rule; Unknown(NoEvidence) if the unit or any stand's coverage
    // or terrain is Unknown; computed at read time, never stored (B3D-WP-04-103)
    fn fvs_sn_eco_unit(&self, s: StandId, x: &EcoCrosswalk, w: &WorldKind) -> Known<(FvsSnEcoUnit, EvidenceClass)>;
    fn adjacency(&self, u: UnitRef) -> Known<Vec<Adjacency>>; // Is(vec![]) = known empty
    fn face_incidence(&self, f: FaceId) -> Known<Vec<FaceIncidence>>;
    fn openings(&self, u: UnitRef) -> Known<Vec<OpeningRecord>>;
    fn external_openings(&self) -> Known<Vec<ExternalOpening>>;
    fn market_attach(&self, n: MarketNodeId) -> Known<MarketAttach>;
    fn route(&self, from: UnitId, to: MarketNodeId, month: u8) -> Known<RouteRead>; }
// Empty known adjacency differs from an unknown topology row.
pub enum TerrainRead { Class(TerrainClass), Indeterminate } // read time: |p90 − bound| ≤ slope_err_permille (FS-03)
pub struct Knownness { pub terrain: Known<()>, pub openings: Known<()>, pub topology: Known<()>, // `knownness` row
    pub openings_known_from: ForestTime } // a unit absent from the table is Unknown(NoEvidence) in all three
pub struct AreaGis { pub area: ExactQty, pub bound: ExactQty, pub class: EvidenceClass } // m², scale 4 (INV-LB-2)
pub enum RouteRead { Claim(RouteClaim), Gap(RouteGap) } // a Gap is a known unavailable route, not Unknown
pub struct RouteGap { pub unit: UnitId, pub node: MarketNodeId, pub season: SeasonMask, pub reason: RouteGapReason }
pub enum RouteGapReason { Closed, Unattached, NoPath, MixedBasis } // RouteGap: a `route_gaps` row (no RouteClaim)
pub struct EcoCrosswalkRow { // registries/ecounit_crosswalk.toml [[row]] row (OPEN-LB-6, BD-126); a bad row is 218
    pub symbol: EcoUnitCode, pub fvs_sn: FvsSnEcoUnit, pub source: String, // "sn/dgf.f:<first>-<last>@5315d09e"
    pub admitted: bool, pub evidence: String } // committed admitted = false, evidence "" (B3D-WP-04-96); the review
    // sets admitted = true, evidence "<PersonId> <RFC 3339 UTC to the second, Z>"; any other pairing refuses 218
pub struct EcoCrosswalk { rows: Vec<EcoCrosswalkRow> } // parse(bytes): the caller passes the bytes (K0 reads no
    // files); fvs_sn(&EcoUnitCode) -> Known<FvsSnEcoUnit>, Unknown(NoCrosswalkRow) for a missing or unadmitted row
pub struct UnknownTally { pub terrain: u32, pub openings: u32, pub topology: u32 } // units with the layer Unknown
pub struct LandbaseSummary { pub landbase_id: LandbaseId, pub producer: Producer, pub evidence_class: EvidenceClass,
    pub vintages: Vec<(SourceRef, Vintage)>, pub unknown: UnknownTally, pub supersedes: Option<LandbaseId>,
    pub superseded_by: Option<LandbaseId>, pub rows: Vec<LandbaseRow> } // §13.7 envelope; rows only from inspect
pub enum LandbaseRow { // §13.7 inspect rows (B3D-WP-04-97): areas, lengths ExactQty; slopes, bearings Ratio
    Area { area_gis: Known<ClaimCard> }, // the coverage layer's first row: area_gis_claim in the caller's world
    Coverage { unit: UnitRef, cell: CellId, area: ExactQty }, // then one row per cell, by CellId; m², scale 4
    Terrain { unit: UnitRef, slope_p50: Ratio, slope_p90: Ratio, class: TerrainClass, source: TerrainSource },
    Adjacency { a: UnitRef, b: UnitRef, shared_edge: ExactQty, corner_contact: bool, gap: ExactQty, // m, scale 3
        bearing: Option<Ratio> }, // bearing_ddeg / 3600: a fraction of one turn from true north
    Opening { unit: UnitRef, kind: OpeningKind, opened_at: Known<ForestTime>, evidence: EvidenceRef },
    Route(RouteRead) } // `unit:` HarvestUnit: Area from its AreaGis, Route by UnitId, other layers per stand
```

- **Atoms and topological complex (§9.4, FS-01).** Overlay quantized mm rings exactly, preserving each connected
  face as a distinct `FaceId`: never merge disconnected faces inside a cell merely because their six covering-unit
  slot tuples match. Order per-layer set dictionaries lexicographically, empty at 0, and assign `idx` per connected
  face in canonical order within the cell. Floor rational shoelace areas to integer cm² and give remaining cm² to
  largest fractional parts, ties by `idx`. Every union counts a matching atom once; each 30 m cell sums to
  9,000,000 cm². Compile a coordinate-free `FaceIncidence` table (edge/vertex contact and edition-specific gap
  bands between distinct faces) alongside unit-level `Adjacency`: opening connectivity reads active cut faces
  (`FootprintRef.granularity`), never whole-unit adjacency alone. When a new cut or disturbance splits an existing
  face, compile an immutable `AmendOp::RefineFace` with `AmendmentFaceMap`; emit
  `FootprintGranularity::ConservativeEnvelope` only when its `area_slack_cm2` is ≤ 1/100 of the event's exact
  footprint area (DESIGN; `BD-140`).
- **FMT-LB-1 (§12 CAS).** Byte layout below; `LandbaseAmendment.result` is appended after sealing, outside the root
  preimage. Load verifies digests, encoding, key order and INV-LB-1 (130). `area_gis` is Derived with a distortion
  bound; `area_legal` stays a deed Assertion or Elicited claim (INV-LB-2). Oracle areas follow INV-LB-8.

| Part | Fields, in order (little-endian) | Bytes |
|---|---|---:|
| FMT-LB-1 tables | fixed-width rows in key order, `FaceIncidence` included; lists: u32 offsets + terminal one | — |
| atom row | `row`, `col`, `idx` (u16 each); reserved u16 = 0; `slots` (6 × u32); `area_cm2` u32; zero u32 | 40 |
| tile sum | u64 cm² (a 30.72 km tile holds 9.44 × 10¹² cm²) | 8 |
| root | BLAKE3 `Digest32` over version, sorted (table key, digest) pairs and the manifest | 32 |

- **Compile pipeline (DESIGN).** Each stage writes a receipt.
  1. Admit sources through §33 (licence tier, confidentiality, quarantine); freeze vintages.
  2. Parse in `fforest-geo`: shapefile (shp/shx/dbf/prj), WKB/WKT, GeoPackage via fsqlite inside the ingest
     closure, GeoTIFF/COG.
  3. Validate geometry: refuse invalid polygons; never auto-fix.
  4. Project to the manifest CRS through a registered transform. Its operation receipt (FMT-LB-1 `transforms` table)
     is the `TransformCap.transform` of every Claim derived through it (§7.4); published accuracy stays metadata.
  5. Overlay quantized rings per cell (§13.4). Reject row-key overflows and invalid memberships with 130.
  6. Derive terrain from admitted 3DEP/BC DEMs (carrying `VerticalRef` datum/units/epoch, e.g. NAVD88 or CGVD2013;
     USGS DEM FAQ, checked 2026-11-28) at 30 m default plus per-process refinement (ADR-LB-01). Apply local
     metric/Jacobian scale corrections (meridional/parallel scales `h`, `k` in Albers satisfy `h·k = 1`, Snyder USGS
     PP 1395, checked 2026-11-28) or compute Horn 3×3 slopes, aspects and line lengths in a local tangent frame;
     bound within-tile convergence variation across each 30.7 km tile in `LocalMetricSpec` and propagate total error
     to rule thresholds so straddling slope or buffer cases become `Indeterminate` (FS-03). Record `DistanceBasis` on
     every `NetworkEdge` and `RouteClaim`. MVC-0 (M0–M1) is DEM-only; lidar and CHM enter with MVC-1. Flat cells carry
     no aspect.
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
     (`S_USA.EcomapSubsections`; T1, MVC-0; P5B App. E.2, §33.8), `unknown` where no subsection is admitted. FVS-SN's
     code (`FvsSnEcoUnit`; `sn/dgf.f:1039-1112`; OPEN-LB-6) comes from the checked crosswalk
     `registries/ecounit_crosswalk.toml` when M-FVS-SN reads it, `unknown` where that has no admitted row.
  9. Attach §19 market nodes. For each season run shortest path by positive `length_mm` on eligible edges,
     comparing full edge-id sequences on ties. Closed or unattached routes stay unavailable.
  10. Seal: digest, manifest and receipts; INV-LB-1 checked; artifact immutable.
- **Site inputs (DESIGN).**
  - With cell weights w (exact coverage), slopes s (tan) and aspects θ, `StandSite` stores
    S = Σ w·s / Σ w, Cx = Σ w·s·cos θ / Σ w and Sy = Σ w·s·sin θ / Σ w. Flat cells contribute (0, 0) to Cx and Sy.
  - `aspect_ddeg` = atan2(Sy, Cx), and is `None` when the resultant is 0 (flat ground, or opposed slopes that
    cancel).
  - M-FVS-SN reads S, Cx and Sy directly, which are exactly its linear terms `TANS·SLOPE`,
    `FCOS·SLOPE·COS(ASPECT)` and `FSIN·SLOPE·SIN(ASPECT)` (`sn/dgf.f:1125-1127`). No member reads a scalar mean
    aspect (ADR-LB-04).
- **CRS (DESIGN).** EPSG 4269, 4326, 5070, 3005; NAD83/WGS84 UTM, Albers, LCC 2SP, TM. For CONUS and Canada,
  generic NAD83↔WGS 84 uses EPSG:1188 and its inverse (geog2D geocentric translation, dx=dy=dz=0 m; GRS80/WGS 84
  ellipsoid shift < 0.11 mm, published EPSG accuracy 4 m). Seal source/target definitions, axis swap to lon/lat,
  operation and direction, registry digest (`registries/crs.toml`, FMT-CRS-1) and accuracy. Admit all other
  realization/epoch changes only with a registered operation. A rule requiring better positional evidence blocks
  affected topology (136). Horizontal
  NAD27/NADCON, PROJ strings and unregistered horizontal transforms → 132. Reading an admitted vertical datum
  (`NAVD88`, `CGVD2013` with explicit elevation units and the epoch its `registries/crs.toml` row declares, none for
  NAVD88) is permitted; an unregistered vertical datum, a unit or epoch mismatch or an unregistered vertical
  transformation → FFOREST-REF-157 (FS-03).

```toml
# registries/crs.toml (FMT-CRS-1, BD-136), §30.6 TOML (B3D-WP-04-62): rows copied from the pinned EPSG dataset, read
# only by the ingest closure. An unknown key or semantic error refuses 218 at load, naming file, row and key; a
# code with no row refuses 132. Every EPSG code is the string "EPSG:<n>" (B3D-WP-04-98); only epoch is optional.
epsg_version = "…"            # string: the EPSG Geodetic Parameter Dataset release, mirrored as a §33 source row
epsg_sha256 = "…"             # string: 64 lowercase hex
[[crs]]
code = "EPSG:5070"            # string
kind = "projected"            # geographic2d | projected | vertical
name = "…"                    # as published
datum = "EPSG:…"
prime_meridian = "EPSG:…"
ellipsoid_a = "…"             # decimal string, as published
ellipsoid_inv_f = "…"         # decimal string, as published
method = "EPSG:9822"          # 9807 TM, 9822 Albers, 9802 LCC 2SP; absent on geographic and vertical rows
axis_order = "east,north"     # "lat,lon" | "east,north" | "up"
area_of_use = ["…", "…", "…", "…"]  # [south, west, north, east], decimal-degree strings
units = "m"                   # UCUM code of the axis unit: "m" (projected, vertical) or "deg" (geographic)
# epoch = "…"                 # vertical rows only, where the dataset row declares one
[[crs.param]]
code = "EPSG:…"
name = "…"
value = "…"                   # decimal string; compared as an exact rational in degrees or metres
uom = "EPSG:…"                # EPSG unit code
[[operation]]
code = "EPSG:1188"
source = "EPSG:4269"          # a [[crs]] code
target = "EPSG:4326"
method = "EPSG:…"
accuracy_m = "…"              # decimal string; metadata only
reversible = true             # bool: the inverse operation is admitted too
[[operation.param]]           # one row per operation parameter, with [[crs.param]]'s code, name, value and uom
```

- **Planar geometry.** Polygons with holes, validity check, area, clip, exact polygon∩grid, buffers with declared
  segmentation error, robust predicates (fs-ivl lift). Refused: auto-repair, geodesic buffering, 3D topology.
- **Raster & vector.** GeoTIFF/COG read (nearest/area-weighted resampling only); Shapefile, WKB/WKT, GeoPackage via
  fsqlite (ingest only). Refused: GeoTIFF write at M0, categorical interpolation, native Esri FGDB (oracle lane).
- **Point clouds & network.** MVC-1+: lidar enters through the oracle lane (OPEN-LB-2); an in-graph LAS 1.4 reader
  (from `fmine-io/src/las.rs`) needs a §31.7 lift row and a bead first (refused: lidar/CHM in MVC-0, raw LAZ
  in-graph). Network: snap with tolerance, length, DEM grade, stream crossings (refused: road design in kernels).

### 13.5 Invariants and guards

- **INV-LB-1 Conservation.** Each cell equals Σ atom areas; each unit equals Σ areas of matching atoms. The layer
  union equals the cell minus its empty-slot area. Check each at load in integer cm².
- **INV-LB-2 Two areas.** `area_gis` and `area_legal` are separate claims, never merged or reconciled silently.
- **INV-LB-3 Units.** Harvest units are one stand by default, or unions from an owner layer or `MergeStands`,
  never a kernel's. Adjacency counts corner
  contact and the rule edition's distance band. A unit with perimeter²/area above the edition's bound (default
  50, DESIGN; a square is 16) carries the `fragmented-unit` flag, which §27 uses as an exploitation detector.
- **INV-LB-4 Fuzz floor.** Apply P2 INV-SUP-3 (120); statutory plot matching uses P5B INV-DATA-2 (252).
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

### 13.6 Refusals (FFOREST-REF-130…138, 157…159)

Each entry: code, name (exit) and trigger → the fix offered in `next_actions`.

- **FFOREST-REF-130** LandbaseNotConserved (exit 8). INV-LB-1 fails on load → recompile the named tile; report the
  producer.
- **FFOREST-REF-131** InvalidGeometry (exit 3). Self-intersection, unclosed ring, bad hole → fix at source and
  re-admit (requires_input: §33 source admission); never auto-fixed.
- **FFOREST-REF-132** UnregisteredCrs (exit 3). Horizontal NAD27/NADCON, PROJ string, unknown horizontal code or
  unregistered horizontal transform → supply a registered EPSG code or use the oracle lane.
- **FFOREST-REF-134** AreaClassMerge (exit 3). `area_gis` and `area_legal` merged or substituted → keep both;
  reconcile by an explicit Assertion.
- **FFOREST-REF-135** AmendmentBaseStale (exit 6). Amendment against a superseded `LandbaseId` →
  `fforest landbase amend <current-id> --ops <ops.toml>`.
- **FFOREST-REF-136** TopologyUnknown (exit 3). A rule reads adjacency, opening or terrain evidence that is `unknown`,
  or an inferred opening under an edition that counts only harvests (INV-LB-10) →
  `fforest landbase amend <id> --ops <ops.toml>` (requires_input: owner cut records), or accept the block.
- **FFOREST-REF-138** TerrainSubgridMissing (exit 3). A slope-governed rule needs 10 m terrain that was not compiled →
  `fforest landbase amend <id> --ops <terrain.toml>` adds a sparse terrain tile.
- **FFOREST-REF-157** VerticalReferenceMismatch (exit 3). Unregistered vertical datum, missing or mismatched units or
  epoch, or unregistered vertical transformation (FS-03; distinct from horizontal 132) → supply an admitted
  `VerticalRef` (`NAVD88`/`CGVD2013` with units, and the epoch its `registries/crs.toml` row declares) or compile an
  explicit registered vertical operation.
- **FFOREST-REF-158** UnsupportedSourceEncoding (exit 3). An input outside the `fforest-geo` subset (ADR-LB-06,
  §13.4) or structurally malformed: another TIFF compression, BigTIFF, sample format or layout; a curve or MultiPatch;
  undeclared Z/M ordinates or DBF code page; shp/shx/dbf disagreement, a truncated strip or a bad IFD chain; native
  FGDB → compile with `--producer oracle`, or re-admit it in a supported encoding (requires_input: §33 source
  admission).
- **FFOREST-REF-159** ProducerFrozen (exit 3). `--producer fforest-geo` while KILL-GEO-1's fallback is active (§13.8)
  → compile with `--producer oracle`; re-entry needs fresh passing runs of the failed gates under a fix bead (§37).

### 13.7 Verbs and agent ergonomics

- **`fforest landbase compile`** (M1, both producers). `--sources <FMT-LBSRC-1 file> --producer fforest-geo|oracle
  --terrain-subgrid smz,cable` plus §29 async job flags → new `LandbaseId` and stage receipts; runs the
  `fforest-ingest landbase compile` leaf as a subprocess. At M0 the oracle lane runs that leaf directly.
- **`fforest landbase verify`** (M1). `<id>` → digest, manifest and INV-LB-1 per tile.
- **`fforest landbase inspect`** (M1). `<id> --unit <id> --layer coverage|terrain|adjacency|openings|routes` → rows
  with evidence class and `unknown` counts.
- **`fforest landbase amend`** (M1). `<id> --ops <FMT-LBAMEND-1 file>` → new `LandbaseId`; supersession record.
- **`fforest landbase diff`** (M1). `<a> <b>` → changed units, areas, rows and claims superseded.

```toml
# FMT-LBSRC-1 compile sources file (BD-130; `--sources`), §30.6 TOML with no inline tables (B3D-WP-04-15). Syntax
# outside the subset refuses 527; a [[source]] that is not a member of `corpus` with the same sha256 and vintage,
# 258; any other error, 218. Example values are those §13.4, §16.4 and B3D-WP-04-71 state; values with no stated
# example are shown commented out, with their type.
version = 1
# corpus = "<hex>"                 # FMT-CAS-1 root of the promoted FMT-CORPUS-1 manifest (B3D-WP-03-47)
# synthetic = <bool>
# horizon_start = "<ForestTime text>"
# sim_assumed_fvs_sn_eco_unit = "<FVS-SN key>"  # only when synthetic = true, else 218 (B3D-WP-04-33)
# seed_domain = "<SeedRoot domain>"  # synthetic AOI/stand draw, e.g. "FS2/<basket>/v1"; synthetic only, else 218
[grid]                             # copied into the manifest
crs = "EPSG:5070"                  # a registries/crs.toml code
cell_m = 30
tile_cells = 1024
grid_origin_mm = [0, 0]            # [e, n]
# terrain_subgrid_m = <u16>        # optional: 10 where a sparse terrain tile exists
[grid.vertical_ref]                # B3D-WP-04-65
datum = "NAVD88"                   # NAVD88 | CGVD2013
units = "m"
# epoch = "<string>"               # required exactly when the datum's crs.toml row declares one
[tolerances]
# segmentation_mm = <u32>
# snapping_mm = <u32>
# projection_ppm = <u32>
# access_mm = <u32>                # UnitAccess snap only (B3D-FINAL-04)
[metric]                           # declared bounds on the computed metric spec (B3D-WP-04-69)
# max_scale_anisotropy_ppm = <u32>
# max_tile_convergence_var_ddeg = <u16>
# slope_err_permille = <u16>
[[source]]                         # the manifest inputs, in file order; CRS from FMT-DIALECT-1, resampling by role
# source_id = "<string>"           # a registries/sources.toml row
# sha256 = "<hex>"
# tier = "<T1|T2|T3|T4>"          # licence tier key; must equal the corpus member's tier key, else 258
# vintage_year = <u16>
# vintage_edition = "<string>"
role = "dem"                       # stand | parcel | smz | soil | road | hydro | opening_owner | dem | eco |
                                   # opening_harvest_notice | opening_lcms | opening_landfire
off_property = false
drop_zm = false                    # default false; true drops Z/M ordinates and counts them, else 158
# vertical_rmse_mm = <u32>         # dem sources: published vertical RMSE in mm, rounded up (B3D-WP-04-69)
# positional_accuracy_mm = <u32>   # optional: published horizontal accuracy in mm, rounded up (B3D-WP-04-104)
vertical_ref.datum = "NAVD88"      # dem sources: each equal to [grid.vertical_ref], else 157; epoch likewise
vertical_ref.units = "m"
[[road_class]]                     # B3D-WP-04-71
# source_id = "<string>"
field = "MTFCC"
value = "S1100"
class = "Paved"                    # road class variant name
season = 4095                      # u16 season mask, decimal
[[edition]]                        # topology keys only (B3D-WP-04-39, -99): here the §16.4 wedge edition
id = "wedge-txla-assumed-v1"
gap_mm = 91440
corner_contact = true
counted = ["VerifiedClearcut", "VerifiedSalvage"]  # opening kind tags; absent: every kind counts
fragmented_bound = 50
# min_positional_accuracy_mm = <u32>  # optional (B3D-WP-04-69, -104): topology is Unknown (136) for a unit whose
                                   # adjacency rests on a source with no positional_accuracy_mm or a larger one
# cable_subgrid_m = <u16>           # optional: CableCandidate units need this terrain subgrid, else 138
[[market_node]]                    # copied from FMT-MILLU-1 mill node rows (B3D-WP-04-37)
# id = "<string>"
# haul_cell = [<tile_y i32>, <tile_x i32>, <row u16>, <col u16>]
```

- **What the agent sees.** Envelope fields `landbase_id`, `producer`, `evidence_class`, `vintages`,
  `unknown{terrain, openings, topology}`, `supersedes` and `next_actions` (e.g. after 136: unit blocked →
  `fforest landbase amend <id> --ops openings.toml` with owner cut records, or accept the block).
- **May.** Compile, verify, inspect, diff and propose amendments in Sim, Replay and Shadow. In Real, boundary or
  legal-area amendments enter quarantine and need §28 authority.
- **May not.** Edit in place; read coordinates outside the manifest; join/locate FIA plots below fuzz (120, 252;
  E278); certify a Transferred Landbase (259); promote inferred openings without owner/harvest evidence (INV-LB-10).

### 13.8 Gates and kills

- **GATE-GEO-01** (coverage conservation; Known answer; M1, grace to month 9). 200 random stands and 50 SMZ strips
  with analytic areas must match within 1 cm² per atom; check conservation on every tile of one FS-1 basket. Plant
  two same-layer footprints of 10 cm² each sharing 5 cm²: both queries return 10 and their union returns 15 cm²
  (DERIVATION, `r4_p3a_checks.py`); require both producers to preserve all three answers.
- **GATE-GEO-02** (CRS parity; Parity; M1, grace to month 9). EPSG 5070, 3005 and NAD83 UTM 15N/16N/10N
  forward/inverse on 10⁴ points vs the same pinned lab operation: ≤ 1 mm; round trip ≤ 1 µm. Separately verify
  EPSG:1188 forward/inverse within 1 mm of the pinned lab operation (zero translation, < 0.11 mm ellipsoid shift) and
  record 4 m published accuracy (metadata only, never a geometry error bound). Admit NAVD88/CGVD2013 DEM reads when
  `VerticalRef` matches; refuse unregistered vertical datums/transforms with 157 separately from horizontal 132
  (FS-03).
- **GATE-GEO-03** (oracle parity; Parity; M1, grace to month 9). Per-stand area from `fforest-geo` against the
  oracle-lane Landbase of the same basket: max relative difference ≤ 10⁻⁶.
- **GATE-LB-04** (terrain and topology; Known answer; M1, grace to month 9). Planted analytic geodetic surfaces at
  multiple latitudes and headings (5 slopes × 8 aspects, one cone, one flat plane, a stand straddling north at
  355°/5°, plus the area-preserving anisotropic distortion fixture `x = 2u, y = v/2`, `z = 0.1u` verifying Jacobian
  correction recovers 100‰ vs naive projected 50‰; FS-03) and long multi-tile routes against geodesic/local-frame
  oracles with threshold-straddling `Indeterminate` cases: slope within 1‰; cell aspect within 1°
  on non-flat cells and `None` on flat ones; stand `slope_cos_aspect` and `slope_sin_aspect` within 1‰; stand aspect
  within 1° of the vector mean (0° on the north-straddling stand, never 180°) and `None` on the flat stand. 100
  synthetic polygon pairs: bearings within 0.1°. 20 hand-authored opening fixtures (equal-area/different-topology
  cases per FS-01: retention strip splitting two cuts, narrow connector, interior hole, corner-only contact, two
  disjoint same-tuple pieces in one cell, gap band, pre-horizon and external openings, future event splitting a
  face, inferred and verified kinds): connected components and union areas match exact polygon-union oracles,
  20/20, while a planted whole-stand adjacency foil fails. Emit `ResolutionCertificate` and test 30/10/1 m or
  native-resolution convergence on selected slope, retention, road-crossing and fuel-connectivity fixtures,
  exposing any recommendation flip and its extra-data value (FS-02).

- **KILL-GEO-1.** Fires if any of GATE-GEO-01…03 or GATE-LB-04 lacks a pass by month 9. *Fallback:* freeze
  `fforest-geo`; Landbases come only from the oracle lane, `Transferred`, with no area certification. Kernels are
  unchanged.
- **BET-LB-1 Compile-once suffices (BD-146, M2 FS-1; BD-470, M3 FS-2 trial).** *Workload (DESIGN):* replay the
  basket's last 30 complete mirrored years of event layers (FMT-CORPUS-1) as simulated years 1–30: LCMS fast loss and
  MTBS (FS-1, Analog-ORCoast), BC Cutblocks/RESULTS and NBAC (Analog-BCCrown). Each source record (LCMS: one
  8-connected annual fast-loss patch of ≥ 5 pixels = 0.45 ha, DESIGN, smaller dropped, counted; MTBS, NBAC, Cutblocks:
  their polygons) is one event and at most one `LandbaseAmendment`, never batched (yearly batches cap a 10,000-ac
  basket at 1/yr, voiding the falsifier); only amendments holding a recompiling op (`RefineFace`, `SplitStand`,
  `MergeStands`, `AddTerrainTile`, `ReplaceSource`) count; `AddOpening`/`ReclassifyOpening` over existing atoms, §13.4
  envelopes and `ExternalOpening`s are appends. Rate = amendments ÷ (30 × stand area/10,000 ac); latency = max
  wall-clock per-tile recompile (for `MergeStands`, its in-process amend) and reseal on the registered build
  host. *Falsifier:* >1 amendment per simulated year per 10,000 ac, or >60 s per tile [TARGET]. *Fallback:*
  incremental per-tile recompilation behind the same `LandbaseId` supersession rule.

### 13.9 OPEN

- **OPEN-GEO-TIFF** (Owner; M0, week 4). Admit the `tiff` crate inside the ingest closure only? Only `tiff-0.11.3` is
  in the local cargo cache; no other geo crate is (X-B1-16). Owned here; P5A §31 cites it. *Default:* Own minimal
  GeoTIFF/COG reader (ADR-LB-06).
- **OPEN-LB-1** (Owner; M2). Seed a suite geospatial crate from `fforest-geo` and `fmine-crs`? (B1 U-GEO-1).
  *Default:* `fforest-geo` stays local, extraction-ready, with no forestry types.
- **OPEN-LB-2** (Owner; M3, lidar enters at MVC-1). In-graph LAZ decoding (LASzip)? *Default:* Oracle lane, recorded.
- **OPEN-LB-3** (Landbase maintainer with §23; M3). Use FMT-CORPUS-1 `TerrainThresholds` (§33.4) and
  area-weighted nearest-rank p90 with inclusive upper bounds. Sim only: 350/500/700 slope permille for
  ground/steep/cable. Above maximum, missing coverage or missing approval outside Sim → Unknown, blocked.
- **OPEN-LB-4** (Landbase maintainer; M1). Opening history before the 1984–2025 disturbance window. *Default:*
  `opened_at` unknown; rules that read it block the unit unless owner records are supplied.
- **OPEN-LB-5** (Woodflow maintainer, §17; M1). Off-property route classes and travel times. *Default:* `RouteClaim`
  carries distance and class mix as Transferred; no travel-time claim.
- **OPEN-LB-6** (Landbase and growth maintainers; M0, month 2, before ORACLE-01). ECOMAP07 `MAP_UNIT_SYMBOL` →
  FVS-SN eco-unit crosswalk (fixed-column parse `sn/dgf.f:1039-1112` [U]) and FIA plot subsection `PLOT.ECOSUBCD`
  [U], never sub-radius spatial join. *Default:* Sim wedge carries one declared `Assumed` eco unit; real stands/plots
  without a checked row are `unknown` (M-FVS-SN refuses 700, M-FIA runs; HOLDOUT-01/SKILL-01 report dropped count).
- **OPEN-LB-7** (Landbase maintainer with §23; M1). Off-property opening band, and which `OpeningKind`s each rule
  edition counts. *Default:* Sim uses declared synthetic editions (Assumed). An edition that does not declare its
  kinds counts every kind; inferred kinds under a harvest-only edition block the unit (INV-LB-10).

### 13.10 What it does not claim

- It is not a GIS: no runtime reprojection, geodesic buffering, 3D topology or road design.
- Area is certified only from `fforest-geo` after GATE-GEO-01…03. Legal area is never derived from GIS.
- TreeMap and LANDFIRE attributes are not claimed correct at a cell; TreeMap is valid only in aggregate (E255).
- Exact 30 m coverage removes rasterization error only, not sub-cell resolution error (ADR-LB-01; FS-02).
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
- **`fit`** (M0 core; M1 FIA CLI). Estimation on compiled corpora (FIA pairs with hashed `POP_EVAL` snapshots and
  county-safe covariates, trial tables, owner plots) with no I/O; emits cards with calibration records; M0 recovery.
- **`cards`** (M0; crate `fforest-cards` at M2). Card-corpus reader (taper, defect, allometry, site index, survival,
  response, log rules) and the card types it returns.

- **FIA contract (§33 admission; INV-GROW-8).** `fforest-ingest::compile` writes `FiaPairCorpus`; pure `fit` reads it.
  Per state/type pin the latest EVALID published by the cut using §10.4 availability; ties use EVALID id. For fitting,
  key pairs by (`state`, `PLT_CN`, `PREV_PLT_CN`), link trees by `PREV_TRE_CN` and deduplicate exact keys. Block the
  entire plot lineage of a HOLDOUT-01 pair from fitting, feature selection and inflation. No locations or source keys
  leave ingest. FVS runs as a pinned subprocess Oracle outside every Cargo graph with fixtures in
  `fforest-verify::testpit` (INV-GROW-12; §14.8); §21 writes disturbance damage.
  - *Conditional BA and fits:* per condition and plot basis, Σ(`TPA_UNADJ`·π·`DIA`²/576) divided by sampled condition
    proportion in that basis (sub/micro/macro); omit a basis with no sample and report it. Never divide population
    plot totals by condition area. Never discard nonpositive observed diameter increments: dropping `Y ≤ 0` under pure
    `N(0, σ²)` tape error invents apparent growth `σ√(2/π) ≈ 0.7979σ` (Schliep et al. 2014, `doi:10.1002/env.2324`,
    checked 2026-11-28). Fit measured diameter endpoints jointly with a nonnegative latent growth process (`DDS* ≥ 0`)
    and explicit measurement-error and rounding likelihood (`LatentEndpointEiv`, or `HurdleCensoredEiv` /
    `NormalizedTruncatedLik` with declared estimand) over the full live-to-live roster. Both EIV forms score an
    endpoint o as Φ((o + h − D*)/σ) − Φ((o − h − D*)/σ) (σ = `meas_sd`, h = `rounding`/2) under quadrature over D_0*
    and the latent residual; `HurdleCensoredEiv` puts mass 1 − π on `DDS_5* = 0` (D_1* = D_0*), π on the
    `LatentEndpointEiv` law, and scores ΔDBH as π̂·E[ΔD* | DDS_5* > 0]. Record measurement-height (`DIAHTCD`/`HTDMP`),
    bark/season, damage and remeasurement corrections explicitly (`HeightChangeRule`). Declare `GrowthEstimand`
    (`SurvivorConditional` vs `JointCohortSurvival`); never silently equate survivor growth with unconditional cohort
    growth. Fit mortality by cloglog with offset ln(exposure years) on initially live stems using per-stem `at_risk_y`
    and `CensoringRecord` intervals (§14.4, FS-05). Declare `MortalityEstimand` (independent-censoring assumptions vs
    competing-risk harvest or sensitivity band; Bayesian prior invertibility never identifies informative harvest
    censoring). Carry `StemMeasurementProtocol` (`DbhProtocol`, uphill/leaning rule, bark basis, age convention,
    measured-vs-estimated status; FIADB v9.3 `DIAHTCD`/`HTDMP`, Dec 2024; BC Field Manual 1.3 m, checked 2026-11-28)
    and normalize across height protocols only via a declared taper card (`MeasurandId.method`, never raw cm↔in
    scaling). Require positive `REMPER`, fixed bark equations, county-cluster SE and 5 county folds. In a real-data
    fit, `rounding` is the source protocol's recording resolution (FIA `DIA`: 0.1 in), `meas_sd` comes from a
    published remeasurement-QA source filed before the first fit and carried in its `FitReceipt`, and the
    declared D_0* range is the training cut's previous-visit live-DBH [min, max] per species. A real-data
    member's latent endpoint law is its own stepping law (M-FIA: ADR-GROW-07's inside-bark τ·DG_5, τ = `remper_y`/5,
    through the fixed bark ratios), so it reproduces its fitted endpoints; RECOVER-01's DGP keeps its own law.
  - *M-FIA form (ADR-GROW-02; DESIGN):* each sub-model runs its own forward selection, adding the term that most
    lowers its county-blocked 5-fold CV mean negative log-likelihood and keeping the smallest path model within one
    county-cluster SE of the minimum (ties by list order). Growth (`LatentEndpointEiv` ln(DDS)) and mortality (cloglog
    above) choose from ln DBH, DBH², ln CR, RELHT, BA, PBAL, SI, slope, slope·cos/sin(aspect), eco unit and
    `water_mm_y`; ingrowth (Poisson count per plot-condition, offset ln(`remper_y`·`condprop`), entering at the
    training-median ingrowth DBH with subplot TPA 6.018046) from the condition terms only (BA, SI, slope terms, eco
    unit, `water_mm_y`). Height `ĥ(D) = 4.5 + exp(b_0 + b_1/(D + 1))` (Wykoff), unselected, has b_0 linear in the
    slope terms, eco unit and `water_mm_y`, which `FiaSiteTree`s share with measured heights (SI derives from site
    trees); `HTG = ĥ(D_1) − ĥ(D_0)`.
  - *FIA-pair likelihood (M1 family posterior, `BD-846`):* on training pairs at county support (INV-GROW-8), score
    each untreated-axis member by the three sub-model likelihoods above; w_m ∝ prior_m·exp(Σ ℓ_m) by log-sum-exp;
    other untreated axes keep prior weights, listed. HOLDOUT-01's removal exclusion applies (§14.8). Member m predicts
    a pair's target as N(μ_m, (k_m·σ̂_m)²), σ̂_m its training-pair residual SD (out-of-fold for `M-FIA`; every pair is
    out of sample for `M-FVS-SN`) and k_m bisected to 80% coverage on those predictions (`BD-172`); the posterior 80%
    interval is the 10th–90th percentile of Σ_m w_m·N(μ_m, (k_m·σ̂_m)²), bisected on that CDF, never from the 64 world
    draws (KAT `r9_P3A_checks.py`).
  - *Population parity:* select one EVALID per {EXPCURR, EXPGROW, EXPMORT, EXPREMV}. Follow `EVAL` → `ESTN_UNIT` →
    `STRATUM` → `PLOT_STRATUM_ASSGN` → `PLOT` and keyed `COND` / `TREE` / `GRM` children. Keep all assigned eligible
    plots with zero contributions outside the domain. Area sums timberland `CONDPROP_UNADJ` × `ADJ_FACTOR` by
    `PROP_BASIS` (forest, unreserved, site class 1–6). GRM sums published annual component × GRM expansion TPA ×
    `ADJ_FACTOR_{SUBP,MICR,MACR}` by component sampling type. Apply planted-loblolly condition at current visit for
    survivors/ingrowth/reversion and former visit for mortality/cut/diversion; pin the matching oracle filter.
  - Per estimation unit g, A = AREA_USED, n_h = P2POINTCNT, n = Σ n_h, W_h = P1POINTCNT_h / Σ P1POINTCNT, and
    EXPNS_h = A·W_h/n_h. T_g = Σ EXPNS_h Σ_i y_hi, with s_h² = (Σ_i y_hi² − (Σ_i y_hi)²/n_h)/(n_h − 1).
    V_g = A² Σ_h [W_h/n + (1 − W_h)/n²] s_h². Require estimable variance (n_h ≥ 2 per stratum); sum T_g and V_g
    across units, SE = √(Σ V_g). Missing/masked evidence stays Pending; EVALID mix refuses 257; missing snapshot or
    incompatible volume edition refuses 258.
- **Decisions served.** Thinning, final harvest, planting and treatments (§15); stem merchandising (§17); cruise,
  re-cruise or lidar VOI; salvage damage (§21); carbon pools (§22); book inventory and depletion (§25).
- **Base rates and FACTs.**
  - **FACT (X-B2-1).** Synthetic FVS-SN-form kernel ran 8.8–9.4 ns/tree-cycle and 1.94–2.02 µs/bucked stem
    (`deliverables/scripts/b2_kernel_timing.c`, 3 runs, 36 cores, checksum `6.667492e+08`). It omits DBH sort,
    BA/SDI, product volumes (X7 A-02) and `lift::det` (calls C `<math.h>`); GATE-GROW-COST-01a measures all of them.
  - **DERIVATION (X-B2-3; measured by COST-01a).** FS-1 (2,500 40-ac stands [U] × 200 records [DESIGN], 27 B/record
    packed `WorldTreeSlab`, 32 B TARGET): 64-draw world = 0.80 GiB at R_s = 1 (0.95 at 32 B) and 6.4 GiB at R_s = 8;
    FS-3 (2M ac) = 16.1 and 129 GiB (19.1 and 153 at 32 B). Pixels need 172 GiB (180×); per-stand `Vec`s need 1.44M
    allocations at FS-1 (28.8M at FS-3).
  - **FACT (X-B2-6, X7 E-06; FVS `5315d09e`).** FVS-SN has one binary plantation dummy (`sn/dgf.f:178-179,328,982`),
    NVEL volumes (`bin/FVSsn_sourceList.txt:395-404`) and an INW-only rate-independent fertilizer model
    (`base/ffert.f:110-111,117,154-167`).
  - **FACT (X-B2-2; FVS fixture output).** In snt01 run 1 (`THINDBH` ≥ 20 in, `snt01.key:34-41`, a high-grade; X7
    A-09), thinning gives +29.5% cubic and −13.0% board feet vs control. Avoided mortality minus lost accretion flips
    sign if FVS-SN overstates mortality by > 2.21× (k* = 0.452; DERIVATION, X-B2-5 §1).
  - **DERIVATION (X-B2-5 §5; FS-09 `r6_P3AC_checks.py`).** Under independent stand errors (`ρ = 0`, SD `0.077` over
    2,500 stands), ownership stand SD is `0.154%` and a 5% common-mode bias is `99.9%` of variance. Under illustrative
    equicorrelation `ρ = 0.05`, ownership stand SD rises to `1.728%` and common-mode share falls to `89.3%`, so
    particle/memory allocation is checked against estimated spatial covariance, never independence alone.
  - **FACT (X-B2-7; FS-10).** FIADB COND (153 cols: `STDORGCD`, `TRTCD1-3`, `SICOND_FVS`, `SDIMAX_RMRS`) lacks
    genetics, fertilizer rate, herbicide and density; TREE (198 cols) has `PREV_TRE_CN` and `PREVDIA`. FIA background
    fits are conditional on FIA's observed management mixture, not automatically "untreated".
  - **FACT (MOR P02-C01, C03).** GA FIA evaluations published 6.8–14.4 mo post-inventory year (median 12.8, n = 12);
    other lags are P2 §10.4's. **DERIVATION (E207, X-B2-3):** scale tickets cover ≈ 89 FS-1 final-harvest stands/yr
    (100,000 ac ÷ 28 y ÷ 40 ac).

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
- **ADR-GROW-02: Growth is a family of mechanism-flux axes with two lineage tags.** The axes are diameter growth,
  height growth, background mortality, maximum density, ingrowth, `Response(treatment)` per treatment (eight, incl.
  `FuelTreat`), and climate: 14 in all. Each member declares a `FormLineage` (which model form: FVS-SN lift, FIA-refit
  form, published trial form, process physiology, elicitation) and a `DataLineage` (which data fitted it: USFS
  calibration data, named FIA EVALIDs, a trial source, owner plots, none). M-FIA starts from FVS-SN covariates but
  re-selects variables and fits its own mortality and ingrowth forms, so M-FVS-SN and M-FIA are two forms that share
  FIA-derived data. FVS runs only as an offline oracle. Compatible axis combinations register a `CoherenceBundle`
  (joint parameter covariance, cross-axis trajectory invariants, cross-axis discrepancy and hierarchical
  regional/site/genetic/sensor biases; FS-09); incoherent cross-axis mixtures run solely as explicitly tagged
  `CoherenceMode::AdversarialIncoherent` stress worlds, never calibrated beliefs. *Why:* the snt01 thinning gain rides
  on the mortality flux (k* = 0.452), while unconstrained axis mixing can create unphysical trajectories even when
  every axis stays marginally in-box. *Rejected:* FVS as the engine (H-B2-A), one model that cannot vary that flux;
  unconstrained cross-axis Cartesian products treated as calibrated beliefs, which admit unphysical trajectories; 3-PG
  state (H-B2-D), kept as a clean-room 3-PG-lite axis because r3PG is GPL (E283; OPEN-GROW-3).
- **ADR-GROW-03: World-level draws with spatial-covariance sensitivity (FS-09).** A `RealizationSet` has W = 64 world
  draws, each naming a member per axis, a parameter vector, common-mode biases and an optional `SpatialResidualSpec`
  for spatially correlated stand-level residuals. At world scale each stand carries R_s = 1 tree list per draw; R_s =
  8 runs in single-stand studies and action-boundary convergence checks. At most 10 axes are quasi-random (Sobol/Owen
  through the fs-rand lift, `MAX_SOBOL_DIM = 10` at `fs-rand/src/qmc.rs:31, 83`). `BeliefSpec` names those 10 in
  priority order; excess axes use keyed Philox (P5A L-06; UA-FSIM-13, §34.4). *Why:* sharing draws keeps ownership
  totals coherent on r while `SpatialResidualSpec` and boundary convergence tests verify W and R_s when spatial
  correlation lowers the common-mode share (§14.1, X-B2-5). *Rejected:* R_s = 8 everywhere (129 GiB at FS-3) without
  covariance evidence; sampling stands independently of r, which drops the common mode.
- **ADR-GROW-04: Decisions consume certified paired contrasts.** A `RegimeContrast` is certified only if all four
  hold: (1) `sign_mass ≥ 0.8` across W; (2) each mechanism axis it uses is varied by ≥ 2 members; (3) it spans ≥ 2
  form lineages on those axes inside H_cal (INV-GROW-5); (4) each response band has a supported same-sign enclosure
  under joint sensitivity: over the product of the bands of the `Response(k)` cards either arm applies (none: vacuous;
  at most 8), evaluate the paired mean contrast via `StepOverride.response_at` at all corners, the centre and λ_k ∈
  {0, 1/4, 3/4, 1} on each axis line through the centre; pass iff every value is nonzero with the centre's sign, each
  line's five values are monotone and no evaluation leaves a draw out of box (KATs: ADR-REG-03's `3−2u−2v` and the
  FS-14A foil fail; `1 + u/2 − v/2` passes, hull [1/2, 3/2]). Otherwise render Indeterminate with one `ContrastFlip`
  per `FlipAxis` (§14.4): `MortalityScale` k, `ResponseEdge` λ and `AccretionShift` a (climate acts through a).
  *Why:* pairing reduces shared noise but cannot resolve the choice's own mechanism flux (B2 §3.7), so that flux must
  vary. One member cannot disagree with itself, hence (2) and (3). Condition (4) keeps a card band from flipping the
  verdict, and (1) keeps a bare majority of draws from passing as a sign. *Rejected:* ranking on unpaired level
  forecasts, whose shared errors do not cancel.
- **ADR-GROW-05: One observation-operator implementation, two independently declared law specs (M20).** Reuse one
  `ObservationOperator` implementation parameterized by `ObsLawSpec`, paired as §27.4's
  `ObservationLawPair { sealed_truth, analyst }`. Spec equality (`sealed_truth == analyst`) is the SBC/implementation
  correctness fixture (`GATE-GROW-SBC-01`); deliberate inequality (`sealed_truth != analyst`) exercises genuine
  misspecification across §27.4 `ObservationStress` modes (additive bias, MNAR visits, clustered observer bias, heavy
  tails, censoring, treatment-dependent measurement, wrong spatial support) without duplicating operator code
  (INV-GROW-7). *Why:* demanding identical parameters everywhere forced correct sensor specification by construction
  in the robustness gym; splitting specs preserves SBC while exposing miscalibration and treatment-dependent
  measurement traps. *Rejected:* forcing `sealed_truth == analyst` in robustness worlds, a sensor right by
  construction; duplicate simulator code, whose separate sensors can reward gym-only exploits; an EnSRF before
  particle filtering fails (OPEN-GROW-7).
- **ADR-GROW-06: Crate home.** Modules of `fforest-growth` as in §14.1. `inventory` splits to `fforest-belief` at M2
  (unlock `BD-780`) and `cards` to `fforest-cards` at M2 (`BD-781`). `fit` performs no I/O and reads compiled corpora
  only. *Why:* main holds at most 12 crates through M1 (§S9), and `inventory` and `cards` have one consumer each until
  M2. Their own CONTRACT and downward edges (`xtask check-layers`) make each split a file move. *Rejected:* M0 crates,
  which spend two of the 12 slots on single-consumer modules.
- **ADR-GROW-07: Response before mortality; 5-year members on an annual clock.** Treatment response is applied
  before density-dependent mortality, unlike FVS, which applies it after (`organon/orgfert.f:7-12`), and the
  order is recorded on the claim.
  - Members fitted to 5-year growth step a full period when the caller asks for one.
  - §27 ticks growth annually (P4 §27.5). A 5-year member declares a `PartialCycleLaw` for a step of Δt ∈ {1, …, 5}
    years with τ = Δt/5, matching FVS-SN's variable-cycle scaling when FINT ≠ 5 (trial validation: OPEN-GROW-11).
  - Survival compounds the member's annual rate: p_Δt = 1 − (1 − p_1)^Δt, so five annual steps at constant
    covariates give survival (1 − p_1)⁵ = 1 − p_5 exactly (`sn/morts.f:472, 525`); with covariates recomputed
    yearly the two differ, which ORACLE-01's annual-law check measures.
  - Inside-bark diameter increment is DG_Δt = τ·DG_5 (`sn/morts.f:225, 645`) and small-tree height increment is
    HTG_Δt = τ·HTG_5 (`sn/regent.f:134`). Compute DIB = DBH·bark ratio and DG_5 = √(DIB² + DDS_5) − DIB; add
    τ·DG_5/bark ratio to outside-bark DBH (cf. `base/update.f:115`). Recompute BA, BAL, SDI and crown ratio at each
    sub-step. Ingrowth enters only on declared 5-year boundaries; wedge planting uses cohorts.
  - At a boundary apply already-visible treatments before mortality; interior events wait to the next annual boundary
    and flag `partial-cycle-sensitive` (`base/ffert.f:106`). Members without the law refuse 702. Stage the update and
    validate support and `StepWitness` (INV-GROW-2) before swapping the slice; a refusal leaves its digest unchanged.
  - *Why:* density-dependent mortality must see the response, or a release looks as if it never happened. Annual gym
    episodes need a deterministic, conservation-closing law at M1. FVS's own variable-cycle scaling keeps
    GATE-GROW-ORACLE-01 parity meaningful. *Rejected:* post-mortality response hides release in that step; linear DDS
    scaling misses the intended increment (0.014 in DIB at 8 in and DG_5 = 1.2 in; DERIVATION, `r4_p3a_checks.py`).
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
  *Rejected:* ESS/N ≤ 0.5 is unreachable with two strictly positive normalized weights.
- **ADR-GROW-10: Register before resolve, against pinned snapshots.** Forecasts for FIA plots due for remeasurement
  are registered before the panel is published and resolved against a hashed FIADB snapshot of the first publication
  of the target EVALID (INV-P4; MOR P02-C01, C03). Resolve using measured attributes (`DIA`, `HT`, `STATUSCD`,
  `PREV_TRE_CN`) and one pre-registered resolver equation digest common to every candidate (NVEL R8 and §22
  allometry). Published GRM volumes serve only FIAEST-01; their snapshot pins the volume-biomass edition, and
  cross-edition joins refuse with P5B's FFOREST-REF-258. Growth claims beyond H_cal carry
  `CalibrationFlag::NotCalibratable` (horizon beyond record, P2 §7.4). *Why:* a pinned snapshot replays despite
  retroactive FIA revisions. Frozen equations keep equation swaps such as the 2023 NSVB shift out of skill scores.
  Thirty-year yield cannot resolve inside the program (MOR P02). *Rejected:* candidate-specific or published derived
  resolution, which changes truth with the model or with retroactive equation swaps.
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
    through the OPEN-LB-6 crosswalk, and the caller resolves its key into `SiteDraw.fvs_sn_eco_unit`.
  - **Unknown eco unit.** A stand whose eco unit is `unknown` runs only members that do not read it, or is
    refused (FFOREST-REF-700). Sim wedge worlds may carry one declared `Assumed` eco unit until OPEN-LB-6
    closes; real-data fits and calibration never do.
  - **Validity ceilings.** FVS-SN turns its large-tree bounding off for loblolly, slash, longleaf and shortleaf
    pine (`DBHLOW = 998` for LP, SA, LL, SP; SN overview Table 4.7.1.8; MOR P03-C05, C073), a size range the
    overview calls data-sparse. So the lift, and any surrogate, carries
    explicit DBH, BA and SDI ceilings in its `GrowthValidity`, set from the member's fitting support
    (OPEN-GROW-17). INV-GROW-4 and G-VBOX then apply. Site index, the `PLANT`/`MANAGED` flag and SDImax are
    harness-owned and never agent-settable (P4 FFOREST-REF-621).
  - **Joint density release (MOR C072).** For loblolly, PLTB = −0.003408 and PNTBL = −0.004184 (`sn/dgf.f:579-603`).
    BA ≤ 0 maps to 25; PBAL is point BA × (1 − PCT/100) with source fallbacks (`sn/dgf.f:270-285`). From effective
    120/120 to 25/0 the density terms alone give ×2.284; with unchanged PBAL they give ×1.382 (DERIVATION,
    `r4_p3a_checks.py`). Use actual effective inputs, since positive BA < 25 stays positive BA. Check both pre/post
    states and the joint release cell in `GrowthValidity` before committing a removal.
  - Third-party components remain subject to OPEN-GROW-13.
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
// A bare `Qty` in the §14.4 and §15.4 blocks is §8.4 `QtyValue` with a fixed unit per field, checked at decode
// (218): DBH in, heights and SI ft, tpa trees/ac, BA ft2/ac, water_mm_y mm/yr, `_m` fields m, green_tons short
// tons Green, and a dose in the unit its TreatmentKind's ResponseCard declares (109 otherwise).
pub struct PackedOrigin(pub u16); // 2-bit tag + 14-bit cohort yr; SpeciesCode and StateCode: S0 FIA DTO below
pub struct PackedDefect(pub u16); pub struct ProductVec(pub [f64; 6]); // indexed by ProductClass (§8.4)
pub struct RecordStage { pub rec_id: Vec<u32>, pub species: Vec<SpeciesCode>, pub origin: Vec<PackedOrigin>,
    pub dbh_in: Vec<f32>, pub ht_ft: Vec<f32>, pub tpa: Vec<f32>, pub cr_pct: Vec<u8>,
    pub defect: Vec<PackedDefect>, pub damage: Vec<PackedDamage> }
pub struct Variant(pub String); pub struct SeedRoot(pub [u8; 32]);
pub type FormSpecHash = Digest32; pub type PopEvalHash = Digest32; pub type EvalSetHash = Digest32;
pub type Weight = Ratio; pub type SealedMemberHash = Digest32; pub type ContentHash = Digest32;
pub struct WorldTreeSlab {
    pub list_offsets: Vec<u32>, // len = lists + 1; list = (r, j, stand) in canonical order
    pub rec_id: Vec<u32>, // 4 B; logical id, counter-RNG key component (§27)
    pub species: Vec<SpeciesCode>, // 2 B (u16)
    pub origin: Vec<PackedOrigin>, // 2 B: 2-bit tag (Planted | Natural | Ingrowth) + 14-bit cohort/year
    pub dbh_in: Vec<f32>, pub ht_ft: Vec<f32>, pub tpa: Vec<f32>, // 12 B
    pub cr_pct: Vec<u8>, // 1 B
    pub defect: Vec<PackedDefect>, // 2 B code; meaning in the defect card
    pub damage: Vec<PackedDamage> } // 4 B code; meaning in the damage card; fforest-hazard writes it (§21)
pub struct StandMeta { pub stand: StandId, pub at: ForestTime, pub site: SiteDraw,
    pub dbh_protocol: DbhProtocol, pub history: TreatmentHistory } // raw dbh_in bound to protocol (FS-05)
pub struct TreatmentHistory(pub Vec<(ForestTime, TreatmentKind, Option<Qty>, Option<(SpeciesCode, StockClass)>)>);
// A §15.4 Plant appends (at, PlantingDensity, Some(tpa trees/ac), Some((species, stock))); observed records
// and other kinds append None, and Some on another kind refuses 218. A Response card with species groups
// reads each group's summed tpa for the date; one without groups reads the date's total (B3D-LEAD-21e).
pub enum StockClass { BareRootOpenPollinated, BareRootCmc, ContainerizedVarietal, NaturalSeedling }
pub struct Period { pub from: ForestTime, pub years: u8 } // 1..=5
pub struct EnvPeriod { pub period: Period, pub climate: ClimateDrawRef } // on r (§21)
pub struct ObsBiasDraw { pub cruiser: f32, pub scale_mc: f32, pub lidar: f32 } // relative
pub enum Design { Cruise { prism_baf: Option<f32>, plot_ac: Option<f32>, points: u16 }, Lidar, Scale, Stems,
    TreeMapPrior, TreatmentRecord } // these two are never purchased: cost 0, VOI never offers them
pub struct ParticleIdx { pub r: RealizationIdx, pub v: u8 } // §14.7
pub struct StandView<'a> { // zero-copy borrow of one list; length fixed within a step
    pub meta: &'a mut StandMeta, pub rec_id: &'a [u32], pub species: &'a [SpeciesCode],
    pub origin: &'a [PackedOrigin], pub dbh_in: &'a mut [f32], pub ht_ft: &'a mut [f32],
    pub tpa: &'a mut [f32], pub cr_pct: &'a mut [u8], pub defect: &'a mut [PackedDefect],
    pub damage: &'a mut [PackedDamage], pub staged: &'a mut RecordStage } // new records, merged by rebuild
pub struct StepWitness { pub opening: ProductVec, pub accretion: ProductVec, pub mortality: ProductVec,
    pub removals: ProductVec, pub reclass_in: ProductVec, pub reclass_out: ProductVec,
    pub closing: ProductVec, pub residual_rel: f64 }
pub struct StemProfileRef { pub stand: StandId, pub rec: u32, pub r: RealizationIdx, pub j: u8,
    pub taper: CardRef, pub defect: CardRef } // §17 bucks it
// fforest-growth::cards (→ fforest-cards at M2): the types its reader returns; families imports them.
// Taper and Defect card bodies (B3D-WP-05a-104, B3D-LEAD-21g); §17 woodflow::stems (BD-207) reads them.
pub struct TaperBody { pub equation: String, pub rows: Vec<(SpeciesCode, Vec<f64>)> } // species sorted, unique
pub struct DefectBody { pub codes: Vec<DefectCode> } // sorted by code, unique
pub struct DefectCode { pub code: u16 /* a PackedDefect value */, pub defect: String /* §17.9 */,
    pub boundaries: Vec<Ratio> } // fractions of the record's ht_ft: ascending, unique, each in (0, 1)
pub struct ClimateClassSet(pub BTreeSet<String>); pub struct RegimeClassSet(pub BTreeSet<String>);
pub enum TreatmentKind { SitePrep, Herbicide, FertilizeNP, Genetics, PlantingDensity, Thin, Prune, FuelTreat }
pub struct GrowthValidity { pub site_index: Interval, pub age_y: Interval, pub dbh_in_max: f32,
    pub ba_ft2_ac: Interval, pub sdi_max: f32, pub release: ReleaseSupport,
    pub regimes: RegimeClassSet, pub climate: ClimateClassSet, pub support: SupportRef }
pub struct ReleaseSupport { pub bins: Vec<(i32, i32)>, pub fit: Digest32 }
// Sorted observed cells for (pre - post effective BA, pre - post effective PBAL), floored into 1 ft2/ac bins.
pub enum ResponseTarget { TotalEffect, ResidualOverReference { ref_model: MemberId } } // FS-10 no double-count
pub enum InteractionRule { JointCalibrated { combo: Vec<TreatmentKind> }, AdditiveBand, UnidentifiedBand }
pub struct ResponseCard { pub treatment: TreatmentKind, pub target: ResponseTarget, pub dose: Option<Qty>,
    pub interaction: InteractionRule, pub form: ResponseForm, pub band: Interval, pub duration_y: u16,
    pub quality_cov: Option<Digest32>, pub validity: GrowthValidity, pub source: SourceRef,
    pub evidence: EvidenceClass, // FS-10 causal estimand, interactions & multi-output quality covariance
    pub stand_level: Option<StandLevelResponse> } // INV-GROW-6: Some iff fitted by a stand-level model
pub struct StandLevelResponse { pub metric: StandResponseMetric, pub band: Interval } // treated ÷ untreated
pub enum StandResponseMetric { BaIncrementRatio, TopHeightRatio, SurvivingTpaRatio, SdiMaxRatio }
pub enum ResponseForm { DdsMultiplierPath(Vec<(u16, f32)>), HtMultiplierPath(Vec<(u16, f32)>),
    SiteIndexShift(f32), SurvivalShift(f32), MaxDensityShift(f32),
    WoodQualityShift { density_rel: f32, taper_rel: f32, branch_index: f32 } }
// fforest-growth::families
pub enum FluxAxis { DiameterGrowth, HeightGrowth, BackgroundMortality, MaxDensity, Ingrowth,
    Response(TreatmentKind), Climate }
pub enum FormLineage { FvsLift { variant: Variant }, FiaRefitForm { spec: FormSpecHash },
    TrialPublished { source: SourceRef }, ProcessPhysiology, Elicited { protocol: RuleId } }
pub enum DataLineage { UsfsCalibration { variant: Variant } /* [U] */, Fia { snapshot: PopEvalHash,
    evalids: Vec<(StateCode, u32)>, evalids_hash: EvalSetHash }, Trial { source: SourceRef },
    OwnerPlots { set: CorpusId }, None }
pub struct AxisMember { pub axis: FluxAxis, pub id: MemberId, pub form: FormLineage, pub data: DataLineage,
    pub validity: GrowthValidity, pub card: CardRef, pub evidence: EvidenceClass,
    pub reads_site_index: bool, pub reads_eco_unit: bool } // an Unknown input it reads refuses 700
pub struct SiteDraw { pub site_index: ClaimRef, // BeliefSpec priors: site trees, SSURGO forprod or Unknown
    pub site_index_ft: Known<f32>, // drawn on r at the claim's base age; Unknown if the claim is
    pub slope_permille: u16, // from Landbase StandSite
    pub slope_cos_aspect_permille: i16, pub slope_sin_aspect_permille: i16, // DGCONS terms
    pub eco_unit: Known<EcoUnitCode>, // (ADR-GROW-11)
    pub fvs_sn_eco_unit: Known<FvsSnEcoUnit> } // OPEN-LB-6 key; the caller resolves it (B3D-WP-05a-100)
pub struct ValidityReport { pub out: Vec<(MemberId, u32)>, pub out_share: Ratio } // stand-years out (G-VBOX)
pub struct AxisSelection(pub Vec<(FluxAxis, MemberId)>); // sorted one member per active FluxAxis
pub enum CoherenceMode { CoherentJoint, AdversarialIncoherent } // FS-09
pub struct CoherenceBundle { pub id: Digest32, pub mode: CoherenceMode, pub members: AxisSelection,
    pub param_cov: Digest32, pub cross_invariants: Digest32, pub hierarchy_bias: Option<Digest32> }
pub struct SpatialResidualSpec { pub rho: Ratio, pub range_m: Qty, pub stand_sd: Ratio }
pub struct GrowthFamily { pub id: GrowthFamilyId, // BLAKE3(axes, weights, coherence bundles, sealed hashes)
    pub axes: Vec<(FluxAxis, Vec<(MemberId, Weight)>)>, pub bundles: Vec<CoherenceBundle>,
    pub sealed: Vec<SealedMemberHash> } // contents held by fforest-sealer (INV-P1)
pub struct WorldDraw { pub r: RealizationIdx, pub members: AxisSelection, pub coherence: CoherenceMode,
    pub params: ParamVecRef, pub biases: ObsBiasDraw, pub spatial: Option<SpatialResidualSpec> }
pub struct StepOverride { pub neutralize: Option<FluxAxis>, // INV-GROW-10: one axis at its neutral value
    pub response_at: Vec<(TreatmentKind, Ratio)>, // ADR-GROW-04 (4): band point lo + λ·(hi − lo), λ ∈ [0, 1]
    pub mortality_scale: Ratio, pub accretion_shift: Ratio } // FlipAxis: p_mort → 1 − (1 − p_mort)^k; DDS → a·DDS
// Default (None, [], 1, 1) outside RegimeContrast certification; never hashed. Members apply only axes they own.
pub trait GrowthModel { // pure: (inputs, KernelCtl) only (INV-P5)
    fn step(&self, ctl: &KernelCtl, s: &mut StandView<'_>, w: &WorldDraw, ov: &StepOverride, env: &EnvPeriod,
        dt: Period) -> Result<StepWitness, StepRefusal>; // dt < 5 y uses partial_cycle()
    fn partial_cycle(&self) -> Option<PartialCycleLaw>; // ADR-GROW-07 default law, or None (REF-702)
    fn climate_multiplier(&self, ctl: &KernelCtl, s: &StandView<'_>, w: &WorldDraw, ov: &StepOverride,
        env: &EnvPeriod, dt: Period) -> Option<Result<f64, Refusal>> { None } // Climate members: m
    fn step_with_dds(&self, ctl: &KernelCtl, s: &mut StandView<'_>, w: &WorldDraw, ov: &StepOverride,
        env: &EnvPeriod, dt: Period, dds: DdsChain) -> Result<StepWitness, StepRefusal> {
        self.step(ctl, s, w, ov, env, dt) } // the DiameterGrowth owner overrides: DDS' = a·(m·(f·DDS))
}
pub struct DdsChain { pub f: f64, pub m: f64 } // f: spatial factor, m: climate multiplier (B3D-WP-05a-109)
pub enum StepRefusal { OutsideValidity { axis: FluxAxis, member: MemberId }, GrowthStepResidual(f64),
    PartialCycleUnsupported { member: MemberId } }
pub enum PartialCycleLaw { CompoundSurvivalLinearIncrements }
// fforest-growth::inventory (crate fforest-belief at M2)
// RealizationSetId, EvidenceCutId, SpecHash: fforest-core::ids newtypes (P2 §8.4, §12.4); §16, §19, §21 join.
// FMT-BELIEF-1 persists BeliefSpec, EvidenceCut, GrowthFamily, AxisMember, ResponseCard, FamilyUpdate,
// RollForward and Evidence events as P-8 JSON v1; tree lists and stand and yield tables are cached projections.
// GrowthFamilyId, SpecHash, EvidenceCutId, RealizationSetId and CoherenceBundle.id are derive_key(type name)
// over the P-8 bytes of their record without its id field.
pub struct StandBeliefRef { pub stand: StandId, pub cut: EvidenceCutId, pub spec: SpecHash,
    pub set: RealizationSetId } // §15 RegimeColumn input
pub struct EvidenceCut { pub id: EvidenceCutId, pub as_of: ForestTime, pub landbase: LandbaseId,
    pub events: Digest32 } // BLAKE3 of sorted ledger event ids visible at as_of
pub enum BeliefScope { World, SingleStand(StandId), BoundaryConvergence(Vec<StandId>) } // in SpecHash
pub struct BeliefSpec { pub cut: EvidenceCut, pub family: GrowthFamilyId, pub priors: PriorSetRef,
    pub obs_models: Vec<ObsModelRef>, pub seed_root: SeedRoot, pub w_world: u16, // 64
    pub scope: BeliefScope, pub r_stand: u8, // World 64/1; SingleStand 64/1|8; BoundaryConvergence 128/1, 64/8
    pub qmc_axes: Vec<FluxAxis>, // <= 10, priority order; other axes on keyed Philox
    pub coherence: CoherenceMode } // FS-09: every WorldDraw of its RealizationSet carries this mode
pub struct RealizationSetId(pub Digest32); // S0 fforest-core::ids newtype; hashes (spec, canonical roster)
pub struct RealizationSet { pub id: RealizationSetId, pub spec: SpecHash, pub draws: Vec<WorldDraw> }
// Namespace r by RealizationSetId; prefixes keep original indices.
pub enum Evidence { CruisePlot { design: Design, tally: TallyRef },
    LidarAba { metrics: MetricsRef, model: CardRef },
    ScaleTicket { ticket: ScaleTicketRef /* §17.9 CustodyEvent::Scale joins its LotId */, product: ProductClass,
        green_tons: Qty, mc_basis: MoistureBasis },
    HarvesterStems { file: ContentHash }, TreeMapPrior { cells: CoverageRef, vintage: Vintage },
    FiaPair { corpus: CorpusId, row: u32 }, OwnerPsp { plot: PlotId },
    Treatment { kind: TreatmentKind, dose: Option<Qty>, at: ForestTime }, Disturbance { event: EventRef } }
pub struct ObsLawSpec { pub id: Digest32, pub params: Digest32, pub stress: Option<String> } // M20 (§27.4)
pub struct MeasurementRow { pub id: String, pub design: Design, // registries/measurements.toml row (FMT-MEAS-1)
    pub operator_params: Vec<(String, ExactQty)>, pub cost: Money /* per design unit */, pub lead_days: u16,
    pub confounds_with: Vec<String>, pub separating_measurement: Option<String> } // ids of other rows
pub trait ObservationOperator { // one implementation, two independently declared specs (ADR-GROW-05, M20)
    fn simulate(&self, truth: &StandView<'_>, design: &Design, spec: &ObsLawSpec, key: PhiloxKey) -> Evidence;
    fn log_lik(&self, s: &StandView<'_>, e: &Evidence, w: &WorldDraw, spec: &ObsLawSpec) -> f64;
}
pub enum PhysicalCurrency { Cubic, GreenTons, ProductEnvelope, BiomassCarbonStock } // ADR-GROW-13
pub trait ContrastEvaluator<V> { // from caller: fforest-market (cash, LEV), fforest-carbon (M3)
    fn id(&self) -> EvaluatorId; // digest; part of the contrast hash
    fn eval(&self, r: RealizationIdx, witnesses: &[StepWitness], envelope: &ProductEnvelopeRef) -> V;
    fn sub(&self, b: &V, a: &V) -> Result<V, Refusal>; fn add(&self, x: &V, y: &V) -> Result<V, Refusal>;
    fn signum(&self, v: &V) -> i8; fn digest(&self, v: &V) -> Digest32; // checked V ops: sign_mass, rule (4), by_r
}
pub struct ModelCandidateId(pub Digest32); // candidate form + fit + inflation + lineage-set digest (B3D-WP-05a-116)
pub enum ContrastCurrency { Physical(PhysicalCurrency), Evaluated { evaluator: EvaluatorId } }
pub struct FluxDecomposition { pub shares: Vec<(FluxAxis, Ratio)>, pub total_abs_flux: f64 }
pub enum FlipAxis { MortalityScale, ResponseEdge, AccretionShift }
pub struct ContrastFlip { pub axis: FlipAxis, pub margin: ExactQty, pub bound: FlipBound, pub p: NotStated }
// ADR-GROW-04 Indeterminate: paired mean g(x) per axis, others at default, on k ∈ {1/10, 1/5, 1/3, 1/2, 1, 2, 3,
// 5, 10}, a ∈ {1/2, 2/3, 3/4, 7/8, 1, 8/7, 4/3, 3/2, 2}, λ ∈ {0, 1/8, …, 1} (all applied bands; x0 = 1, 1, 1/2).
// Nearest sign change: 40 halvings, margin = default-side end − x0; none: nearer edge − x0. bound =
// Bounded{|edge − x0| that side, §14.4}; equal: no flip inside.
pub enum GrowthDetectorKind { MortalityCapture, ValidityEdge, TreatmentResponseSensitive,
    PartialCycleSensitive, FormLineageMonoculture, DataLineageMonoculture }
pub struct GrowthDetectorFinding { pub kind: GrowthDetectorKind, pub fired: bool, pub blocking: bool,
    pub metric: Ratio, pub threshold: Ratio, pub overlap: Option<Known<Ratio>> }
pub struct RegimeContrast { pub a: RegimeId, pub b: RegimeId, pub currency: ContrastCurrency,
    pub by_r: ContentHash, pub sign_mass: f32, pub flux: FluxDecomposition,
    pub mechanism_axes: Vec<FluxAxis>, pub forms_spanned: Vec<FormLineage>, pub data_spanned: Vec<DataLineage>,
    pub data_overlap: Known<Ratio>, pub calibration: CalibrationFlag, pub h_cal_y: u16,
    pub validity: ValidityReport, pub out_of_box_value: ExactQty, // physical currency (INV-GROW-16)
    pub excluded_mass: Ratio, // valued callers track priced out-of-box delta via ContrastEvaluator<V>
    pub detectors: Vec<GrowthDetectorFinding>, pub flip_margin: Vec<ContrastFlip>, pub certified: bool,
    pub convergence: Option<Vec<ConvergenceAxis>> } // None: not checked; Some: axes whose verdict differed
pub enum ConvergenceAxis { W, Rs } // W: the (128, 1) check; Rs: the (64, 8) check (B3D-WP-05a-107)
pub struct FamilyUpdate { pub axis: FluxAxis, pub corpus: CorpusId, pub ess_over_n: f32,
    pub log_bf: Vec<(ModelCandidateId, f64)>, pub skill: Vec<(ModelCandidateId, SkillTest)>,
    pub preferred: Option<ModelCandidateId> }
pub struct SkillTest { pub panel: SnapshotDigest, pub clusters: u32, pub score: Score,
    pub vs_null: PairedBound, pub vs_inflated_single: PairedBound, pub null_cells: NullCellCounts }
pub struct NullCellCounts { pub exact: u32, pub pooled_origin: u32, pub age_only: u32, pub stdage_unknown: u32 }
    // pairs per B3D-WP-05b-02 null-cell rule; stdage_unknown pairs leave the panel for both bounds (B3D-LEAD-13b)
pub struct PairedBound { pub mean_reduction: f64, pub lower_95_holm: f64 }
pub enum Score { Crps, Mae } // one SkillTest per (candidate, axis, score)
pub struct AgeProductCell { pub stand: StandId, pub age_class: u8 /* 5-y classes */, pub product: ProductClass }
pub struct HarvestBooking { pub cell: AgeProductCell, pub at: ForestTime, pub quantity: ExactQty, // realized cut
    pub source: Digest32, pub supersedes: Option<Digest32> } // source: harvest event; DepletionEpoch maps in at M3
pub struct RollForward { pub cell: AgeProductCell, pub period: Period, pub opening: ExactQty,
    pub growth: ExactQty, pub mortality: ExactQty, pub harvest: ExactQty,   // Σ live HarvestBooking in the period
    pub remeasure: ExactQty, pub reclass_in: ExactQty, pub reclass_out: ExactQty, pub closing: ExactQty }
// S0 FIA DTO (fforest-core::data_contract, built by BD-700 before the BD-059 freeze; §14.1 ingest-only writer;
// private dedup/lineage stay in ingest)
// FMT-FIAPAIR-1: P-8 JSON v1 of FiaPairCorpus (one per training/holdout cut) and FiaHoldoutManifest, BLAKE3
// derive_key("FMT-FIAPAIR-1"); INV-SUB-1 crossing ingest → main; this S0 reader is the golden reader.
pub struct SpeciesCode(pub u16); pub struct StateCode(pub [u8; 2]); // FIA SPCD and state; K1 state reads them
pub struct FiaPairCorpus { pub snapshot_sha256: Sha256, pub snapshots: Vec<FiaSnapshotRef>, pub as_of: ForestTime,
    pub volume_edition: String, pub evalids: Vec<(StateCode, EvalType, u32)>,
    pub holdout: Digest32, pub pairs: Vec<FiaPairRow> } // holdout = FiaHoldoutManifest.manifest_digest below
pub struct FiaSnapshotRef { pub state: StateCode, pub source: SourceId, pub release: String,
    pub content_sha256: Sha256 }
pub enum EvalType { ExpCurr, ExpGrow, ExpMort, ExpRemv } // one EVALID per (state, type); snapshots sorted by
    // state, one BD-099 capture each; snapshot_sha256 = SHA-256 of their P-8 bytes
pub struct FiaPairRow { pub id: Digest32, pub lineage: Digest32, pub county: Fips, pub prev_meas_year: u16,
    pub meas_year: u16, pub remper_y: Ratio, pub water_mm_y: Known<Qty>, pub site: Known<CardRef>,
    pub eco_unit: Known<EcoUnitCode>, pub conds: Vec<FiaPairCond>, pub stems: Vec<FiaPairTree> }
    // eco_unit: PLOT ECOSUBCD (ECOMAP07); id and lineage hash under ingest-held keys, as FiaSlot (B3D-WP-08-77):
    // id = derive_key("FFOREST-FIAPAIR-1/id") over K_id ‖ state u8 ‖ PLT_CN ‖ PREV_PLT_CN (each CN a u32le
    // length then UTF-8); lineage = derive_key("FFOREST-FIAPAIR-1/lineage") over K_lineage ‖ the root PLT_CN of
    // the PREV_PLT_CN chain (UTF-8); K_id and K_lineage are derive_key("FFOREST-INGEST-KEY-1/fia-pair-id") and
    // (".../fia-pair-lineage") over the ingest secret; FiaEpochEntry's id and lineage are the same
pub struct FiaPairCond { pub cond_id: u8, pub condprop: Ratio, pub slope_pct: Known<u16>, pub aspect_deg: Known<u16>,
    pub si_ft: Known<Qty>, pub stdage_y: Known<u16>, pub siteclcd: Known<u8>, pub fortypcd: u16, pub stdorgcd: u8,
    pub trtcd: [u8; 3], // COND CONDPROP_UNADJ, STDAGE and SITECLCD (previous visit), TRTCD1-3
    pub site_trees: Vec<FiaSiteTree> } // current-visit CONDID; trtcd since the previous visit (10 = cutting)
pub struct FiaSiteTree { pub species: SpeciesCode, pub dbh: Qty, pub ht: Qty, pub age_at_dbh_y: u16 } // SITREE
pub struct FiaEpochEntry { pub id: Digest32, pub lineage: Digest32, pub county: Fips, pub prev_meas_year: u16,
    pub meas_year: u16, pub water_mm_y: Known<Qty> } // weather and pair calendar years only; zero realized
    // outcomes; id and lineage are formed as in FiaPairRow
pub struct FiaHoldoutManifest { pub snapshot_sha256: Sha256, pub snapshots: Vec<FiaSnapshotRef>,
    pub train_as_of: ForestTime, pub volume_edition: String, pub holdout_evalids: Vec<(StateCode, EvalType, u32)>,
    pub entries: Vec<FiaEpochEntry>, pub manifest_digest: Digest32 } // pre-outcome slice for HOLDOUT-01 median
    // split (§14.8); manifest_digest = derive_key("FMT-FIAPAIR-1") over the P-8 bytes with manifest_digest omitted
pub struct FiaPairTree { pub species: SpeciesCode, pub cond_id: u8, pub prev_dbh: Option<Qty>, pub dbh: Known<Qty>,
    pub prev_ht: Known<Qty>, pub ht: Known<Qty>, pub prev_cr_pct: Known<u8>, pub tpa: Qty, pub condition_ba: Qty,
    pub status: FiaTreeStatus,
    pub at_risk_y: Interval<Ratio>, pub censoring: CensoringRecord, pub cause: CauseProtocol,
    pub meas_protocol: StemMeasurementProtocol } // FS-05 per-stem exposure, censoring & measurement protocol
pub enum FiaTreeStatus { Survivor, Dead, Removed, Unmatched, Ingrowth } // prev_dbh None iff Ingrowth (FIA and BC)
pub enum CensoringRecord { Uncensored, IntervalDetected { lo_y: Ratio, hi_y: Ratio },
    TimedRemoval { removal_y: Ratio }, UntimedRemoval, MissingStatus }
pub struct CauseProtocol { pub cause_code: Known<u16>, pub status_edition: String }
pub struct StemMeasurementProtocol { pub dbh_protocol: DbhProtocol, pub uphill_leaning_rule: String,
    pub bark_basis: String, pub age_ref: String, pub measured: bool }
pub enum DbhProtocol { FiaBreastHeight4_5Ft, BcBreastHeight1_3m, RootCollar, ExceptionalHeight { height_m: Qty } }
// S0 BC DTO (fforest-core::data_contract): an additive S0 extension built by BD-670 at M3, after the BD-059
// freeze (as B3D-WP-07a-51); this S0 FMT-BCCORPUS-1 codec is the golden reader, BD-673 (ingest) the writer
pub struct BcPlotPairCorpus { pub snapshot_sha256: Sha256, pub as_of: ForestTime, pub licence_tier: String,
    pub holdout: Digest32, pub rows: Vec<BcPlotPairRow>, pub results: Vec<BcStockingRecord> }
    // FMT-BCCORPUS-1 (P-8 JSON, derive_key("FMT-BCCORPUS-1")); holdout = BcHoldoutManifest.manifest_digest
pub struct BcPlotPairRow { pub id: Digest32, pub lineage: Digest32, pub prev_meas_year: u16, pub meas_year: u16,
    pub remper_y: Ratio, pub bec_zone: String, pub bec_unit: Known<String>, pub cluster: String,
    pub water_mm_y: Known<Qty>, pub conds: Vec<BcPlotPairCond>, pub stems: Vec<BcPlotPairTree> }
    // bec_unit = zone/subzone/variant; cluster = BEC variant (CV fold and CR1 cluster, B3D-WP-17-05)
pub struct BcPlotPairCond { pub cond_id: u8, pub condprop: Ratio, pub slope_pct: Known<u16>,
    pub aspect_deg: Known<u16>, pub si_m: Known<Qty>, pub stdage_y: Known<u16>, pub origin: Known<String> }
    // previous visit; si_m = SI50 (m, breast-height age 50); origin "natural" | "planted"
pub struct BcPlotPairTree { pub species: SpeciesCode, pub cond_id: u8, pub prev_dbh: Option<Qty>,
    pub dbh: Known<Qty>, pub prev_ht_m: Known<Qty>, pub ht_m: Known<Qty>, pub prev_cr_pct: Known<u8>,
    pub tpa: Qty, pub status: FiaTreeStatus, pub at_risk_y: Interval<Ratio>, pub censoring: CensoringRecord,
    pub cause: CauseProtocol, pub meas_protocol: StemMeasurementProtocol } // tpa in stems/ha, never converted
pub struct BcEpochEntry { pub id: Digest32, pub lineage: Digest32, pub cluster: String, pub prev_meas_year: u16,
    pub meas_year: u16, pub water_mm_y: Known<Qty> } // weather and pair years only; zero realized outcomes
pub struct BcHoldoutManifest { pub snapshot_sha256: Sha256, pub train_as_of: ForestTime,
    pub entries: Vec<BcEpochEntry>, pub manifest_digest: Digest32 } // pre-outcome slice for FS2-HOLDOUT-01;
    // manifest_digest = derive_key("FMT-BCCORPUS-1") over the P-8 bytes with manifest_digest omitted
pub struct BcStockingRecord { pub opening: Digest32, pub survey_year: u16, pub bec_unit: Known<String>,
    pub species: SpeciesCode, pub well_spaced_sph: Known<Qty>, pub free_growing: Known<bool> } // RESULTS
// K1 fforest-growth::fit (the S0 DTO block ends above): FS-04/FS-05 fit contract
pub enum MortalityEstimand { IndependentCensoring { assumption: String }, CompetingRiskHarvest,
    SensitivityBand { corr_range: Interval } }
pub enum GrowthEstimand { SurvivorConditional, JointCohortSurvival, NormalizedTruncated { floor: Qty } }
pub enum GrowthEstimatorKind { LatentEndpointEiv { meas_sd: Qty, rounding: Qty },
    HurdleCensoredEiv { meas_sd: Qty, rounding: Qty }, NormalizedTruncatedLik, PositiveOnlyFoil }
pub enum HeightChangeRule { ExplicitCovariate, SeparateStratum, ExcludeAndCount }
pub struct GrowthFitContract { pub estimand: GrowthEstimand, pub mortality_estimand: MortalityEstimand,
    pub estimator: GrowthEstimatorKind, pub includes_nonpositive: bool, pub height_change_rule: HeightChangeRule }
pub struct FitReceipt { pub contract: GrowthFitContract, pub lineage: DataLineage, pub form: FormSpecHash,
    pub stems: u32, pub pairs: u32, pub counties: u32, pub cv_nll_path: Digest32, pub params: Digest32,
    pub cr1_cov: Digest32, pub recovery: Option<Digest32>, pub determinism: DeterminismClass, pub converged: bool }
    // FMT-FITREC-1 (BD-167): P-8, derive_key("FMT-FITREC-1"); returned with the card, persisted by the caller
// K1 fforest-growth: WP-17 FS-2 western/BC biology (M3; §14.8): taxa, posture, format replay
pub struct RegionTaxonCrosswalk { pub region: String, pub fia_spcd: u16, pub fvs_code: String, pub bc_code: String }
    // K1 const table (BD-670): one row per (region, SPCD 202/263/098/351); region "US-OR", "US-WA" or
    // "CA-BC" (ISO 3166-2); Fs2BenchConfig.crosswalk = derive_key("RegionTaxonCrosswalk") over the rows'
    // P-8 JSON sorted by (region, fia_spcd)
pub struct Fs2Admission { pub member: MemberId, pub regions: Vec<String> } // one per member bead; a held
    // member registers none; 716 unless an admitted member's regions hold the stand's region for its SPCD row
pub enum Fs2BiologyPosture { QualifiedRegional, SensitivityOnly { held_gates: Vec<String> } } // "<GATE>/<scope>"
pub struct SchemaEvolutionContract { pub format_id: String, pub min_replay_ver: u16, pub active_ver: u16,
    pub additive_only: bool }
// fforest-bench-pnwbc (K4, M3 unlock; §14.8, §31.6)
pub struct Fs2ParitySpec { pub oracle_commit: String, pub variants: Vec<Variant>, pub stands: u16,
    pub max_rel_err: Ratio, pub max_dbh_in: Qty }
pub struct Fs2BenchConfig { pub or_coast: LandbaseId, pub bc_crown: LandbaseId, pub parity: Fs2ParitySpec,
    pub crosswalk: Digest32, pub posture: Fs2BiologyPosture }
pub struct Fs2BenchReport { pub availability_ok: bool, pub parity_receipt: Option<Digest32>,
    pub holdout_receipt: Option<Digest32>, pub posture: Fs2BiologyPosture }
pub struct Fs2BenchInputs { pub baskets: Vec<Vec<u8>> /* P-8 Landbase views, cfg order */,
    pub corpora: Vec<Vec<u8>> /* P-8 FMT-CORPUS-1 members */, pub parity_fixture: Vec<u8> /* frozen FVS output */,
    pub gate_records: Vec<Vec<u8>> /* P-8 BD-681/BD-682 records */ } // resolved by the S1/E caller (INV-CX-1)
// K1 fforest-growth: FS-16 reduced site-capital & ecology layer (§5.3 program G, BD-690; M3+ research)
// Research-track (ADR-TRACK-01): built in experimental/ until a §31.8 amendment moves it here.
pub struct SiteCapitalState { pub soil_water_mm: Qty, pub compaction_idx: Ratio, pub nutrient_capital: Qty,
    pub litter_cwd_t_ac: Qty, pub understory_comp: Ratio, pub road_stream_delivery: Ratio,
    pub habitat_connectivity: Ratio } // multi-rotation site-capital balance (cards: §14.4 FS-16 bullet)
// fforest-bench-pnwbc::bench public entry (modules: crosswalk, oracles, corpora, bench):
// pub fn run_pnwbc_bench(cfg: &Fs2BenchConfig, inputs: &Fs2BenchInputs, ctl: &KernelCtl)
//     -> Result<Fs2BenchReport, Refusal>;
```

- **Site-capital & ecology extension (FS-16; §5.3 program G, `BD-690`).** Adds a reduced stateful multi-rotation
  `SiteCapitalState` (soil water, compaction, nutrient capital, litter/CWD, understory competition, road-stream
  sediment/hydrology and habitat connectivity; USDA LTSP 25-yr site-dependent evidence Treesearch 50269 and
  USFS/USGS road-sediment connectivity Treesearch 62257, checked 2026-11-28) using the same conserved-flow and
  bounded-response stack, keeping ecological limits apart from priced preferences and evaluating whole-tree vs
  stem-only harvest, wet vs dry traffic, retention-layout connectivity and culvert/road decommissioning. Its
  soil and site-capital cards are §32.5 downstream cards owned here: each names the §15/§16 decision it changes
  (harvest system, traffic season, retention layout or road work); a card that changes none is not admitted.

- **Persisted.** FMT-BELIEF-1, as captioned in the inventory block. `FiaPairCorpus` row ids are opaque; units and
  pinned covariates travel with values.
- **Layers (L0–L4).** L0 evidence (append-only, authority), L1 structure (Landbase stands/cohorts, history), L2
  family (axes, members, weights, lineage, validity), L3 cards (≤ Estimated/ModelledCalibrated), L4 projections
  (regenerable, not authority).
- **Growth family per flagship (DESIGN).** FS-1 is Gulf South loblolly (WP-05); FS-2 is PNW/BC coastal
  Douglas-fir/western hemlock and mixed cohorts (WP-17, `BD-670–BD-689`, exit `BD-689`; OPEN-GROW-6). FS-2 keeps
  availability, parity and held-out skill apart (§14.8); a held gate or licence (`M-ORG` T3, OGL-BC plots) declares
  `Fs2BiologyPosture::SensitivityOnly`, never substituting FS-1 members.

- **Diameter growth.** FS-1: M-FVS-SN (`sn/dgf.f:290-328`, `DGCONS:1124-1143`, `sn/regent.f`); M-FIA on Gulf South
  EVALIDs. FS-2 (WP-17): M-FVS-PN/WC (`pn/`, `wc/` at FVS `5315d09e`); M-ORG (OC/OP, held behind OPEN-GROW-13 T3
  clearance, Oracle-only if uncleared); M-FIA-West (OR/WA FIADB `FiaPairCorpus`, `SPCD` 202/263/098/351,
  `DbhProtocol::FiaBreastHeight4_5Ft`); M-FIA-BC (`BcPlotPairCorpus` `FMT-BCCORPUS-1` on OGL-BC plots,
  `DbhProtocol::BcBreastHeight1_3m`, never pooled with FIADB); VDYP/TIPSY Oracle-only (E283).
- **Height / mortality / density / regen / climate.** Height: FVS-SN + FIA site-tree refit (`SITREE`, `SICOND_FVS`);
  FS-2 FVS-PN/WC, ORGANON, BC curves [U]. Mortality: FVS-SN (`sn/morts.f:504`) + FIA; FS-2 FVS-PN/WC, ORGANON,
  FIA-West/BC. Max density: FVS SDImax (`sn/morts.f:12-15,334`) + FIA (`SDIMAX_RMRS` [U] else p99 of
  Σ tpa·(d/10)^1.605 by type). Regen: FS-1 planting/survival (ADR-REG-04) + FIA ingrowth; FS-2 Douglas-fir planting,
  western hemlock ingrowth, BC RESULTS stocking and uneven-aged/mixed cohorts (E259, `BD-678`). Response: §15.4.
  Climate: stationary vs 3-PG-lite (`ProcessPhysiology`).

- **3-PG-lite (clean room; Landsberg–Waring lineage [U]).** Normalized DDS multiplier m = (f_T·f_θ)/(f_T·f_θ)_fit,
  f_T = ((T − T_min)/(T_opt − T_min))·((T_max − T)/(T_max − T_opt))^((T_max − T_opt)/(T_opt − T_min)), zero outside
  the temperature range. f_θ = 1/[1 + ((1 − r_θ)/c_θ)^n_θ], r_θ ∈ [0, 1]. With invalid fit denominator refuse 700;
  until calibration parameters are sourced use stationary m = 1 or an Assumed Sim contrast (OPEN-GROW-3).

- **Observation operators (DESIGN).** `registries/measurements.toml` (`FMT-MEAS-1`, `BD-161`; §30.6 TOML
  `[[measurement]]` rows typed by `MeasurementRow` above; `derive_key("FMT-MEAS-1")`) pins every error model and cost
  (IW-07; E044). Missing coverage is `not_observable`, never zero (E021).
- **Operators (simulate ⇄ loglik; target; class):** **Cruise** (prism/fixed, world cruiser bias; `R_s=1` regenerate
  from tally, `R_s=8` reweight/resample+jitter at `ESS < R_s/2`; Measured plot / Derived stand). **Lidar ABA**
  (MVC-1+, OPEN-GROW-9; height percentiles + regression card; stand particles; Derived / card Estimated). **Scale
  ticket** (bucked logs → green tons via §8 MC/SG; updates population biases only with separating measurement else
  704; Measured tons / Derived volume). **Harvester stems** (DBH/length/logs; updates taper/defect, separates cruise
  bias; Measured). **FIA pair** (fuzz-aware population likelihood, §14.1; updates untreated axis weights;
  ModelledCalibrated with calibration record). **TreeMap** (imputed prior over coverage; Transferred). **Treatment
  record** (applies response card; state transition; inherits card class).

- **Likelihoods** (`simulate` and `log_lik` share one implementation over `ObservationLawPair`, INV-GROW-7/M20:
  matched `ObsLawSpec` for SBC, separate `sealed_truth != analyst` for §27 `ObservationStress` fixtures). Cruise
  counts per species × 1-in class
  k: negative binomial, mean TPA_k·b_k/F at a BAF-F prism point (b_k: BA per tree) or TPA_k·a on an a-acre plot
  (DESIGNED KAT: mean 2, dispersion shape 4 → variance 3; store shape and DBH/height error parameters in the
  operator spec). Tallied DBH: dbh·(1 + β_d) + N(0, σ_d²), β_d the world's cruiser bias; heights lognormal. Scale
  tons: N(volume × green density × (1 + β_mc), σ_t²). Reconciliation per lot, with β_c and β_conv the log biases of
  cruise volume and conversion: ln(cruise tons/tickets) = β_c + β_conv + ε, ln(cruise/stem volume) = β_c + ε′,
  ln(card/sample density) = β_conv + ε″. A rank-deficient design is 704, naming the row that restores rank.

- **Protocol cards (DESIGN; WP-19, BD-622).** `registries/measurement_protocols.toml` (FMT-MEASCARD-1; §30.6
  TOML `[[card]]` rows; `derive_key("FMT-MEASCARD-1")`) holds one card per partner or field protocol. A card's
  error model, cost and turnaround are its FMT-MEAS-1 row's design and operator_params, cost and lead_days; the
  card adds only its source and use rights. A partner card's tier and labels equal its live partner row (§40.8).

```toml
# registries/measurement_protocols.toml (FMT-MEASCARD-1): one [[card]] per protocol
[[card]]
id = "card-a"              # unique
kind = "scale_ticket"      # cruise_design | plot_remeasurement | scale_ticket | moisture_test | scanner_feed
measurement = "…"          # a registries/measurements.toml row id (FMT-MEAS-1)
source = "public"          # "public", "owner" or a registries/partners.toml id
licence_tier = "T2"        # §33.4 LicenceTierKey
uses = ["Ingest", "Fit"]   # §33.4 AllowedUse spellings
labels = ["Internal"]      # LabelTier spellings (§28.11)
```

- **Claim mapping (B2 §6.7).** On Stand × Instant, totals of trees, BA, volume and mass are extensive; their
  per-acre rates are intensive and aggregate by area. QMD uses √(Σ tpa·d² / Σ tpa), site index refuses blending,
  and board feet combine only within one log rule (§8). Preserved evidence class and calibration follow §7 and
  G-HCAL. Regime and conversion contrasts inherit their weakest class; ownership totals join on r. FIA support
  follows INV-GROW-8.
- **Gym interface (§27).** The actor sees the published family `F_pub` and its own posterior, built from
  synthetic observations at availability time. Sealed truth is one draw from `F_pub ∪ SealedClass`, in which at
  least one sealed member differs from every published member on a mechanism axis by more than the published
  band. It instantiates `MisspecKind::{GrowthFamily, TreatmentResponse, Climate}`. Each step emits a
  `StepWitness` for the env's conservation rule.
- **Decision interface (§15, §16, §17).** `StandBeliefRef` → `RegimeColumn` with yield-by-product projections
  paired on r; `StemProfileRef` → bucking DAG.
- **Cost (DERIVATION; B2 §6.12, X-B2-5 §6; `r4_p3a_checks.py`).** P4 §27.14 owns W_request. Here c_rec is 100
  ns/record-year, including DBH sort, BA/SDI, `lift::det`, witnesses and rebuilds; c_buck is 2.0 µs/stem (synthetic
  1.94–2.02 µs). With S = 2,500 stands, R = 200 records and 1.5 buckings/record per 30 y [U], t_step = S·R·H·c_rec
  and t_buck = S·R·1.5·(H/30)·c_buck each give 1.50 s at H = 30 and 2.15 s at H_max = 43.
  - **V_cont reference grid and t_table (DESIGN; fixture home §27.14 cites).** FS-1 ContinuationSpec pins site index
    [50, 60, 70, 80, 90] ft at base age 25 y (Assumed), 13 age bins starting 0, 5, …, 60 (covers 0–64), relative SDI
    [0.35, 0.60, 0.85] and five price states (Assumed index multipliers [0.60, 0.80, 1.00, 1.20, 1.40]): 975 cells.
    Step one 200-record R_s = 1 stand per cell for 60 y and buck at nine ages (20, 25, …, 60).
    `t_table = 975·200·(60·c_rec + 9·c_buck)` = 4.68 s per member tuple, or 3.744 s if only stepping is shared across
    price classes. Key by member tuple, ContinuationSpec and money basis; re-gate coarsening with GATE-GYM-TV-01.
    The benchmark files its grid digest.
  - **Actor growth only:** 64 × t_step gives 96 s single-thread (2.7 s ideal on 36 cores) at H = 30, 137.6 s at H =
    43, and 436 core-h across 11,400 arms (32× §27.20's arms physics). Confirmation actors read cached `RegimeColumn`
    tables and roll out at decision epochs only. A 512-list single-stand study at 30 y is 0.3072 core-s. Memory
    follows §14.1 DERIVATION until measured (OPEN-GROW-16); one region task per world/replicate, synchronous stand
    loops (INV-CX).

### 14.5 Invariants and guards

- **INV-GROW-1 Projection, not authority.** A tree list is never authority. Regenerated from
  `(EvidenceCut, SpecHash, seed)` it reproduces its digest bit-for-bit, as known-answer worlds do (BitwisePortable,
  P2 §12.4), with transcendentals only through `lift::det` (P5A L-02), f32 storage and fixed-order f64 accumulation.
  Confirmation is never ThreadVariant (P2 INV-DET-2); only a `det`-only COST-01a failure admits a per-ISA
  confirmation path (recorded with target triple; never regeneration or KAs).
- **INV-GROW-2 Conservation.** Per product check exact finite terms and |closing − opening − net flows| divided by
  the largest absolute stock or flow ≤ 10⁻⁶; all-zero passes only at zero residual. Fail with 701 before commit.
- **INV-GROW-3 Pairing.** Paired contrasts join on r. Independent sampling of two regimes is refused.
- **INV-GROW-4 Validity.** Test every relevant current/next state and jump (ADR-GROW-11). Reject a draw outside
  either paired arm; report excluded mass against the original joint roster. An all-out axis refuses 700; any
  unsupported mass leaves the paired result Indeterminate. Marginal display may renormalize only with its own
  recorded support.
- **INV-GROW-5 Form-lineage diversity.** A certified contrast, or a decision-facing level inside H_cal, spans
  ≥ 2 form lineages on each mechanism axis it uses; otherwise it renders `indeterminate`. Data lineage is
  recorded and reported, and does not by itself block certification. Beyond H_cal, levels carry
  `NotCalibratable` (G-HCAL).
- **INV-GROW-6 Disaggregation.** A response card from a stand-level model is applied to records only if the
  disaggregated list reproduces the card's stand-level response within its band (property test).
- **INV-GROW-7 Shared operator implementation, explicit law pair (M20).** `simulate` and `log_lik` share one
  implementation parameterized by §27.4's `ObservationLawPair { sealed_truth, analyst }`: equality certifies SBC
  (`GATE-GROW-SBC-01`), while explicit inequality tests genuine observation misspecification without code duplication.
- **INV-GROW-8 Fuzz-aware covariates.** Apply P2 INV-SUP-3, including county-only support for exchanged plots
  (OPEN-GROW-4).
- **INV-GROW-9 No unlabelled board feet.** Source field BdFt is a decimal volume, imported as §8 typed board feet
  only with a declared log rule. Otherwise board feet are recomputed from bucked logs under typed rules (§8; the
  FVS-SN rule is OPEN-GROW-5).
- **INV-GROW-10 Derived mechanism axes.** A contrast's `mechanism_axes` derive deterministically from
  `FluxDecomposition` over all 14 `FluxAxis` values in canonical discriminant order, never from the caller
  (FFOREST-REF-708). On each valid draw `r` in ascending order, sum `StepWitness` physical production
  `Y(r) = scalar(closing_T) + Σ_t scalar(removals_t)` in the contrast's `PhysicalCurrency` (canonical `Cubic` when
  `currency` is `Evaluated` or `ProductEnvelope`, keeping axes physical per ADR-GROW-13) and form
  `Δ_full(r) = Y_b(r) − Y_a(r)`. For each axis `α`, re-step both arms on draw `r` with only `α` neutralized through
  `StepOverride.neutralize` (`DiameterGrowth`: `DDS = 0`; `HeightGrowth`: `HTG = 0`; `BackgroundMortality`:
  `p_mort = 0`; `MaxDensity`: `sdi_max = ∞`; `Ingrowth`: `0`; `Response(k)`: identity `1.0`/zero shift,
  short-circuiting to `0` when neither arm applies `k`; `Climate`: `m = 1.0`) to get `Δ_{-α}(r)`, then
  `F_α = (1/|R_valid|) Σ_r |Δ_full(r) − Δ_{-α}(r)|` and `total_abs_flux = Σ_α F_α`. When `total_abs_flux == 0`,
  `shares` and `mechanism_axes` are empty; else quantize `F_α / total_abs_flux` to exact `Ratio` at denominator
  `10_000` by largest-remainder (ties by `FluxAxis` discriminant order, so `Σ share == 1/1`), keep nonzero
  `(axis, share)` rows and admit every axis with `share >= 1/20` (`500/10_000`, DESIGN).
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
- **INV-GROW-18 No response-truncated growth fitting (ADR-CHARTER-01).** Production growth fits never filter on
  observed `DDS <= 0` or execute `PositiveOnlyFoil`, and every card binds its `GrowthFitContract` (`estimand`,
  `estimator`, `includes_nonpositive`, `height_change_rule`). *Prevents:* selection-induced phantom growth
  (`0.7979σ` at zero growth) and silent conflation of survivor-conditional with cohort growth; *enables:* unbiased
  slow-growth, small-stem and thinning-economics inference across full remeasurement rosters.
- **G-LINEAGE.** Applies INV-GROW-5 at render time. `data_overlap` over `mechanism_axes` members is
  `Known::Unknown(UnknownWhy::Unrecorded)` (never 0) if any member is `UsfsCalibration` [U] or `None`; else for `>= 2`
  FIA members, worst-case pairwise Jaccard `max_{i<j} |S_i ∩ S_j| / |S_i ∪ S_j|` over `DataLineage::Fia.evalids`
  (`0/1` if disjoint; `< 2` FIA members → `1/1` iff one shared source else `0/1`).
- **G-HCAL.** Beyond the longest passing holdout (`H_cal`; TARGET 10 y at M1), claims and `RegimeContrast.calibration`
  carry `CalibrationFlag::NotCalibratable` (with `h_cal_y`), never presented as calibrated.
- **G-VBOX (IW-06).** Out-of-box stand-years are counted in `RegimeContrast.validity` (truth and advisor); value
  accrued there is reported separately in `out_of_box_value` as `indeterminate` and excluded from qualification.
- **Detectors handed to §27 (DESIGN).** Emitted as `RegimeContrast.detectors: Vec<GrowthDetectorFinding>` keyed by
  `GrowthDetectorKind` (§27.11 / `BD-242`): `MortalityCapture` (`mortality-capture`, `> 3/5` [TARGET] of gain is
  avoided modelled mortality); `ValidityEdge` (`validity-edge`, `blocking = false`, feeds §27.11 Tripwire `612`;
  outer `1/10` means `x <= lo + (hi − lo)/10` or `x >= hi − (hi − lo)/10` on two-sided `Interval` axes
  `site_index`/`age_y`/`ba_ft2_ac`, and `x >= 9/10 · cap` on one-sided upper ceilings `dbh_in_max`/`sdi_max`
  with lower bound `0`; `metric` = fraction of evaluated `(draw, stand-year)` cells in either arm hitting outer
  `1/10` or out of box/support, `threshold = 1/10`; fires iff `validity.out_share > 0` or `metric > 0` with
  member sign disagreement); `TreatmentResponseSensitive` (`treatment-response-sensitive`, sign flip across
  response band); `PartialCycleSensitive` (`partial-cycle-sensitive`, event timing within 5-y period);
  `FormLineageMonoculture` (`form-lineage-monoculture`, `blocking = true`, one form lineage only);
  `DataLineageMonoculture` (`data-lineage-monoculture`, `blocking = false`, `threshold = 1/2` [DESIGN],
  `overlap = Some(data_overlap)`; fires iff `data_overlap` is `Known(v)` with `v >= 1/2` [`metric = v`] or
  `Unknown(_)` [`metric = 1/1`, preserving `Unknown`, never `0`]). GATE-GYM-FAM-01 exploit: actor carries FVS-SN
  plantation dummy vs density-dependent truth; extreme-density winner loses under truth and fires `ValidityEdge`
  or `TreatmentResponseSensitive`.

### 14.6 Refusals (FFOREST-REF-700…718)

- **FFOREST-REF-700** NoClaimInDomain (exit 3). Every member of an axis lies outside its validity box → narrow the
  request, or add a member or card with that box (requires_input: growth maintainer).
- **FFOREST-REF-701** GrowthStepResidual (exit 8). Step residual above 10⁻⁶ relative → report the member and stand;
  kernel defect (requires_input: growth maintainer).
- **FFOREST-REF-702** PartialCycleUnsupported (exit 3). Sub-period step or event on a member that declares no
  `PartialCycleLaw` (ADR-GROW-07) → step full periods or select a member that declares it.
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
  or register its error model and cost (requires_input: growth maintainer). Assimilation raises it for `Evidence`
  whose type has no registered operator or no FMT-MEAS-1 row.
- **FFOREST-REF-715** QmcDimensionExceeded (exit 3). A `BeliefSpec` lists more than 10 `qmc_axes` (INV-GROW-15) → list
  ≤ 10 in priority order; the rest draw from keyed Philox.
- **FFOREST-REF-716** UnqualifiedRegionOrSpecies (exit 3). A stand or fixture requests a region/taxon with no
  admitted biological member in `RegionTaxonCrosswalk` (FS-06) → admit a regional WP-17/WP-05 member or declare
  `Fs2BiologyPosture::SensitivityOnly` explicitly; never substitute another region's model.
- **FFOREST-REF-717** HoldoutLineageInTraining (exit 3). A fit, M-FIA training cut or FIA-pair likelihood
  receives a training `FiaPairCorpus` whose `lineage` set meets its `FiaHoldoutManifest`'s, or a candidate
  registers with such a training lineage → recompile the training cut in `fforest-ingest` with those
  lineages excluded (requires_input: growth maintainer).
- **FFOREST-REF-718** BeliefScaleUnsupported (exit 3). A `BeliefSpec` whose (scope, w_world, r_stand) is not
  World (64, 1), SingleStand (64, 1 or 8) or BoundaryConvergence (128, 1 or 64, 8) → use W = 64 and R_s = 1
  at world scale, and R_s = 8 or W = 128 only for a single-stand study or a boundary-convergence check.

130, 701 and 711 fire in place of P2's generic 101 ConservationResidual (§9.5), never beside it. EVALID mixes refuse
with P5B's 257 and unpinned snapshots with 258 (§33.6).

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
- **`fforest forest growth forecast register`** (M1). `--panel <state,target-invyr> --snapshot <digest>`
  calls the §10.9 protected due-roster registrar (BD-560) against the pinned predecessor frame.
  It returns an aggregate witness receipt without plot keys; the target EVALID is resolved at first publication.
- **`fforest forest inventory reconcile`** (M1). `--units <id>... --chain cruise,scale` → joint bias estimates
  (the mill hop reconciles in §24.3 at M3),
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
    fn value(&self, a: u16, p: ParticleIdx, late: bool) -> Money; fn choose(&self, w: &[f64], late: bool) -> u16; }
pub struct VoiEstimate { pub measurement: MeasurementId, pub problem: Digest32, pub set: RealizationSetId,
    pub size: u32, pub n: u32, pub looks: u8, pub evsi: Money, pub delay: Money, pub cost: Money,
    pub net: Money, pub se: Money, pub degenerate: u32, pub verdict: VoiVerdict }
pub enum VoiVerdict { Buy, DoNotBuy, BreakEven, Indeterminate { lo: Money, hi: Money, why: VoiWhy } }
pub enum VoiWhy { SignUnresolved, ParticleDegenerate, RuleIgnoresWeights }
pub struct VoiPortfolio { pub problem: Digest32, pub menu: Vec<(MeasurementId, Vec<StandId>, Money)>, // ≤ 8 rows
    pub budget: Money, pub two_stage: bool }
pub struct VoiPortfolioEstimate { pub portfolio: Digest32, pub set: RealizationSetId, pub stage1: Vec<u8>,
    pub stage2: Vec<(Digest32, Vec<u8>)>, pub n: u32, pub evsi: Money, pub delay: Money, pub cost: Money,
    pub net: Money, pub se: Money, pub verdict: VoiVerdict } // stage2: per stage-1 signal class
```

- **VOI engine (DESIGN).** `fforest forest inventory voi` and P3B's `fforest decision voi` (§26.11) both return it.
  - *Inputs.* One caller-built `VoiProblem`, `registries/measurements.toml` error model, lead time, cost c and the
    actor's weighted particles (64 worlds × 16 jitters for a single stand, never sealed members; INV-P1), with values
    on a common §20 basis at both decision times (V_now, V_late).
  - *Loop.* Cache V_now and V_late per action/particle. For each outer i, sample a particle from the weighted prior
    by Philox keyed (problem, measurement, i; P2 ADR-DET-02), simulate the largest requested sample and use its
    prefix for each size. Use log-sum-exp likelihood weights. With A₀ = `choose(prior, false)` and A_L =
    `choose(prior, true)`, let s_i = V_late(A(y_i), θ_i) − V_late(A_L, θ_i) and d_i = V_late(A_L, θ_i) −
    V_now(A₀, θ_i). Report EVSI = mean(s), delay = mean(d), net = mean(s + d) − c and SE = sd(s + d)/√n, conditional
    on the frozen weighted roster.
  - *Stop.* At n = 256, 512, 1024, 2048, 4096 use mean ± 2.576·SE (Normal approximation, five Bonferroni looks).
    `BreakEven` when the whole interval lies in ±0.05c, otherwise `Buy` or `DoNotBuy` only on a resolved sign;
    unresolved at cap is `Indeterminate`. ESS = 1/Σw²: > 5% of draws below 32, except exact models, doubles jitters
    once and restarts the looks; if still > 5%, `ParticleDegenerate`. A weight-free rule gives `RuleIgnoresWeights`.
    A structural no-flip gives EVSI = 0 and EVSI SE = 0; net still includes delay. With zero delay and positive
    cost, it gives `DoNotBuy`. GATE-GROW-VOI-01 checks the same-prior oracle; P5A L-07 is its Gaussian limit.
  - *Why:* reusing one roster lowers the cost of conditioning every draw, and carrying delay at the particle level
    preserves its covariance with switching value. *Rejected:* nested refits (multiply particle cost), Gaussian
    approximation at action kinks, a second §26 engine (two answers to one question), a §20 back-edge, and a
    constant delay cost (waiting loss depends on state).
- **Measurement portfolio (DESIGN; `BD-887`).** A policy buys S₁ now and, if `two_stage`, S₂(y₁) ⊆ menu ∖ S₁ after y₁,
  within `budget` on every path; net = App. D.9 EVSI of the joint signal + delay − c(S₁) − E[c(S₂)]. Rows correlate
  only through the world draw (`ObsBiasDraw`, members). Every feasible S₁ shares one outer roster; each draw takes the
  S₂ with the best inner 256-draw estimate under its stage-1 posterior. The best policy needs a 2.576·SE paired lead
  over each other, else `Indeterminate`; testpit enumerates fixtures exactly (§14.8).
- **Prospective causal learning & VOE (FS-18; §5.3 program A, `BD-692`, `BD-636`).** Connects VOI with Value of
  Experimentation (`TrialDesignSpec`, §24.4) over its operational trial designs, interference models (pests, water,
  markets, fire) and adherence tracking, with protected holdout cohorts; zero-VOI experiments are rejected by their
  own VOI calculation, and population causal effects (`FMT-CAUSAL-1`, §7.4) never masquerade as individual
  counterfactuals.

- **What the agent sees.** Envelope fields `realization_set`, `spec_hash`, `evidence_cut`, `calibration_flag`,
  `h_cal`, `validity{in, out_share}`, `forms`, `data_lineages`, `certified`, `flip_margins`, `ess`, `preferred` and
  `next_actions` (e.g. an Indeterminate contrast names the crossing band and suggests sourcing evidence or changing
  currency).
- **May.** Build cuts; assimilate evidence; project and contrast; draft cards/fits as quarantined Assertions (P4
  §28.12), never `Elicited` (ADR-REG-04); buy measurements in Sim and Shadow.
- **May not.** Edit projections (706); read sealed members (INV-P1); use FVS as evidence (709); sum EVALIDs (257);
  declare mechanism axes (708); claim preference from ESS (712); treat beyond-H_cal as calibrated (G-HCAL); run
  per-world rollouts inside confirmation; set site index, `PLANT`/`MANAGED` or SDImax (P4 621).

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
- **GATE-GROW-RECOVER-01** (Known answer; M0 [month 2]). 100 replicates simulated from the pinned 4+3 recovery DGP
  below (calibrated to Gulf South planted-loblolly scale inside the M-FVS-SN box, with no omitted
  `DBH²`/`ln(CR)`/`PBAL` or `sn/morts.f` mismatch) on a synthetic FIA-design panel (no live `FiaPairCorpus` at M0):
  `C = 60` counties × `10` plots × `10` live planted-loblolly trees (`6,000` stems/rep), covariates fixed once from
  Philox `SeedRoot` domain `"GATE-GROW-RECOVER-01/v1"` (`D_0* ~ U[5,16]` in, `BA ~ U[40,140]` ft²/ac, `SI ~ U[55,85]`
  ft, `CR ~ U[30,70]`% for box checks only, `REMPER ~ U[4,6]` y, ECOMAP07 subsection `232Fb`, in-box). Both §14.1
  estimators run per rep against `k = 7` pinned targets (DESIGN): (a) latent growth
  `ln(DDS_5*) = β_0 + β_1·ln(D_0*) + β_2·BA + β_3·SI + u_c + η` with pinned `β_g = (0.60, 0.85, −0.0060, 0.015)`
  (`k_g = 4`; at `10` in, `BA = 90`, `SI = 70`, `5` y gives `ΔDBH = 1.022` in), `u_c ~ N(0, 0.15²)`, `η ~ N(0, 0.30²)`
  (total latent SD `0.3354`), `D_1* = √(D_0*² + (REMPER/5)·DDS_5*)`, and noisy rounded endpoints
  `D_k^{obs} = round_0.1(D_k* + e_k)` (`e_0, e_1 ~ N(0, 0.15²)`, `0.1` in rounding), fitted by `LatentEndpointEiv`
  marginal MLE (integrating `D_0* ∈ [5, 16]` and `ζ = u_c + η` by deterministic quadrature on the full live-to-live
  roster including `D_1^{obs} ≤ D_0^{obs}`) + CR1 sandwich `V̂_g`; (b) mortality
  `cloglog(p_mort) = α_0 + α_1·D_0* + α_2·BA + ln(REMPER)` with pinned `β_m = (−4.40, −0.12, 0.015)` (`k_m = 3`;
  `p_mort = 6.88%` at `10` in, `BA = 90`, `5` y), exact-marginal Gaussian copula (`ρ = 0.10` within county, zero
  attenuation), fitted by cloglog MLE with `ln(REMPER)` offset and CR1 `V̂_m`. Recovers iff
  `W = W_g + W_m ≤ χ²_7(0.9545) = 14.3371` (`k_g`: `9.7156`; `k_m`: `8.0249`). FS-04 probes, 100 replicates each
  (Philox suffix `/fs04-<name>`): (1) `zero`: `DDS_5* ≡ 0` (hurdle point mass); `HurdleCensoredEiv` recovers iff
  predicted 5-y `ΔDBH` at the reference stem ≤ `0.05` in, while `PositiveOnlyFoil` (refused outside `testpit`,
  INV-GROW-18) shows a mean ≥ `0.15` in (exact `0.2076`); (2) `low`: `β_0 = −2.4647` (`ΔDBH = 0.05` in at the
  reference stem); (3) `height`: 20% of stems remeasured at 5.5 ft, taper −1%/ft (DESIGN), normalized by the taper
  card; (2)–(3) recover iff `W_g ≤ 9.7156`; (4) `mortality`: `−0.5·η/0.30` added to the cloglog, diagnostic only,
  logged. PASS iff the main DGP and probes (1)–(3) each recover in `≥ 90/100`. M0 command:
  `xtask gate record GATE-GROW-RECOVER-01 -- cargo test -p fforest-growth --release -- --ignored gate_grow_recover_01`
  (logs `k=7`, `(W_g,W_m,W)`, per-coef counts, and foil bias). *Arithmetic:* `p = 0.9545` → `P(≥ 90/100) = 0.994` per
  Wald criterion, `0.982` over the main DGP and probes (2)–(3) (`0.099` at `0.85`; `0.006` at `0.80`); probe (1)'s
  `0.05` in bound is 17.9 SE (σ_Y = `0.2160`, 6,000 stems), so it passes with P ≈ 1; per-coef 2-SE
  gives `0.725` (`k=2`), `0.0034` (`k=5`), `1.2e-5` (`k=7`) (`r5_C_checks.py`; `r6_P3AC_checks.py`).
- **GATE-GROW-SBC-01** (Known answer; M0 [month 3]). Simulation-based calibration of stand assimilation: 1,000 planted
  stands × 10 quantities under matched `ObsLawSpec` (`sealed_truth == analyst`); the truth's rank among the 64
  resampled posterior draws (65 values) in 13 bins of 5, χ²₁₂ at α = 0.01/10 per quantity; PASS if no quantity
  rejects. Also run M20 deliberate mismatch fixtures (`sealed_truth != analyst`, including treatment-dependent
  measurement on a zero-effect scenario): confirm miscalibration is exposed and never appears as a treatment benefit.
  *Arithmetic:* Family-wise false fail ≤ 1% by construction under matched law.
- **GATE-GROW-COST-01a** (Performance (world scale); M0 [month 3]). Measures P4 §27.14's per-record terms on the
  reference host, at R_s = 1, with no stepped continuation. (1) c_rec, with everything §14.4 lists: ≤ 100 ns per
  record-year. (2) c_buck ≤ 2.0 µs per bucked stem (t_buck ≤ t_step, §14.4). (3) t_table ≤ 4.68 s per member tuple on
  §14.4's grid. (4) ≤ 32 B per record (OPEN-GROW-16), including record columns and amortized offsets; publish slack
  and second-buffer high-water separately. (2)–(3) time a `fforest-growth` bench port of §14.1's X-B2-1 synthetic DP
  (no K2 import), filed as synthetic; `BD-886` re-times them on §17.4's DP at M1. Scaling: the 800-arm FS-1 kernel
  slice (80 worlds × 5 classes × 2 arms, H = 30) ≤ 120 s on 36 cores. *Arithmetic:* The slice is 2,400 core-s, 66.7 s
  at ideal scaling, so the cap needs parallel efficiency ≥ 0.556. Whole requests are P4's GATE-GYM-COST-01 (M2).
- **GATE-GROW-COST-01b** (Performance (single stand and actor); M1). Single-stand study (W × R_s = 512 tree lists × 30
  y) ≤ 1 s single-thread; FS-1 actor belief rollout (W = 64, R_s = 1) ≤ 10 s on 36 cores [TARGET]. *Arithmetic:* §14.4
  Cost.
- **GATE-GROW-HOLDOUT-01** (Reconciliation (real data); M1 [month 6]). Time-split FIA, planted loblolly
  (`STDORGCD = 1`, `FORTYPCD = 161`), multi-state Gulf South (TX, LA, MS, AL), pinned `POP_EVAL` snapshot. *Split
  rule:* fix training cut `train_as_of` at year-end `max_invyr − 5` (default `2019-12-31` on the 2024 MVC-0 snapshot);
  per state, training selects the latest `EXPGROW`/`EXPMORT` EVALID published `<= train_as_of` (§10.4) minus every
  plot lineage appearing in holdout (§14.1), while holdout selects the latest pinned `EXPGROW`/`EXPMORT` EVALID
  published `> train_as_of` with `meas_year > T_cut`, `remper_y > 0` and Daymet-covered calendar years (`1980–2024`).
  *Target measurand:* plot-condition net merchantable cubic-volume change (survivor growth + ingrowth − mortality;
  plot-conditions with a `Removed` stem or `trtcd` 10 are excluded and counted) over each pair's actual `remper_y`
  (`ft³/ac`, resolved from measured `DIA`, `HT`, `STATUSCD` via the single ADR-GROW-10 R8 equation digest;
  live-survivor mean `ΔDBH` in inches reported alongside for the FS-04 strata). *Evaluated models:* training-frozen
  `M-FIA` (inflated per §14.1), the M1 family posterior (§14.1, `BD-160`/`BD-169`/`BD-846`), and training-inflated
  `M-FVS-SN` (logged on the same frozen panel for `SKILL-01`). Freeze horizon, eligibility, `FiaHoldoutManifest`
  median `D` and pilot ICC in `docs/delivery/gates/GATE-GROW-HOLDOUT-01/epoch_split.json` before reading holdout
  outcomes. PASS requires both `M-FIA` and the M1 family posterior to hit pooled 80% coverage in `[0.72, 0.88]` at
  `n_eff ≥ 200` and each epoch in `[0.70, 0.90]` at `n_eff ≥ 100`; report unresolved roster separately, no PASS if
  masked or missing results could change disposition. Stratify holdout bias and coverage by low-growth (bottom
  quartile predicted increment) and small-stem (`DBH < 7` in) strata in addition to pooled and weather-epoch totals
  (FS-04). *ICC pilot:* estimate county `ρ̂_ICC` by one-way ANOVA on training OOF binary 80%-coverage indicators
  (clamped to `[0, 1]`), set `ρ_eff = max(0.10, ρ̂_ICC)` (0.10 Assumed floor), and use
  `n_eff = n² / [n + ρ_eff · Σ_c n_c(n_c − 1)]`; balanced `38 × 10` at `ρ_eff = 0.10` gives `200` pooled (DERIVATION,
  `r4_p3a_checks.py`). Binomial power is illustrative: idealized pooled pass at 0.80 is 0.996 and epoch 0.992, joint ≥
  0.979 by union bound; this does not model county dependence. The run commits one Claim per evaluated model,
  stating its pooled 80% holdout coverage at `n_eff`; the gate record lists the ClaimIds in its inputs, and no
  Claim cites the record. These seed no OPEN-CLAIM-2 reference class; §16.4's `forecast_error` cites the claim
  for the belief's growth model (B3D-LEAD-22b).
- **GATE-GROW-FIAEST-01** (Parity; M1 [month 5]). In TX, LA, MS and AL compare EVALIDator attributes 3, 208, 220,
  244 [U: EVALIDator snum] on the same vintage, EVALID per attribute, filter and volume edition (§14.1). Area is
  acres; three planted-loblolly flows are growing-stock ft³/yr (208 net, 220 mortality, 244 harvest). Pin
  `STDORGCD = 1`, `FORTYPCD = 161` on the component's condition visit. Archive oracle query, version, totals and
  absolute SE. PASS: 16/16 within 0.1% on totals and 1% on SE (exact equality at zero); masked/unavailable stays
  Pending. Four planted answers: one duplicate pair, mixed-condition BA 6.56467 ft²/ac (one 10 in subplot tree,
  TPA 6.018046, share 1/2), survival 0.473284 (annual p = 0.10, REMPER = 7.1), and zero held-out lineages in
  training. Add a roster KAT: A = 100 ac, equal W_h, plot values (0, 2) and (0, 0) ft³/ac/yr give T = 50 ft³/yr,
  V = 3,125 (DERIVATION, `r4_p3a_checks.py`).
- **GATE-GROW-SKILL-01** (Reconciliation (real data) plus planted known answers; M1 [month 6]). See below.
  *Arithmetic:* See below.
- **GATE-GROW-NULL-01** (Reconciliation; M1 [month 6]). Freeze one candidate on training before the held-out planted
  comparison, C ≥ 30 county clusters, σ from a pre-2015 pilot: PASS if mean − 1.645·σ/√C > 10% MAE reduction; KILL
  if mean + 1.645·σ/√C < 10%; otherwise LIMBO. *Arithmetic:* See below.
- **GATE-GROW-RECON-01** (Known answer (sealed worlds); M1 [month 6]). Three probes. (1) In one sealed world, recover
  a planted +8% cruise bias within ±3% from 40 harvested stands with re-cruise (per-stand log harvest/cruise residual
  SD `σ = 0.0918`, DESIGN). (2) Return FFOREST-REF-704 when a growth bias is also planted and no separating
  measurement exists. (3) Plant a cruise bias together with a systematic moisture/SG conversion bias: return
  FFOREST-REF-704 when only re-cruise and scale tickets exist, and recover both only when stem-volume or
  moisture-basis samples are supplied. *Arithmetic:* (1) P = 2Φ(0.03√n/σ) − 1 = 0.961 at n = 40 (0.856 at n = 20); 40
  FS-1 stands ≈ 0.45 years of final harvests (X-B2-4). (2) and the refusal half of (3) are structural (rank of the
  design) and required in 10/10 planted cases each. The recovery half of (3) is logged outside PASS under
  OPEN-GROW-15's refusal-only default.
- **GATE-GROW-ROLL-01** (Known answer; M1). Roll-forward identity exact on 10⁴ random worlds; a planted unbooked
  harvest, unbooked mortality reclassification and double-booked removal each return FFOREST-REF-711 (IW-03).
  *Arithmetic:* Deterministic; 3/3 planted and 10⁴/10⁴ identities required.
- **GATE-GROW-VOI-01** (Known answer; M2). At fixed n = 4,096: (1) on 100 two-action menus with Gaussian error,
  require ≥ 97/100 within 2.576·SE of same-prior quadrature. (2) At zero lead, exact measurement gives EVPI within
  2.576·SE; no-flip gives EVSI = 0 and `DoNotBuy` with positive cost. (3) Missing error model returns 714. (4) On 50
  paired sealed worlds, test measurement vs a no-information decision with the same delay; compare gains to mean EVSI
  using paired SE [TARGET]. (5) Weight-free max-regret gives `RuleIgnoresWeights`. (6) A two-action card kinked at the
  prior mean (prior SD 25%, 5% cruise SE, 1,024 particles) flags ≤ 5% of draws and gives no `ParticleDegenerate`. (7)
  Binary portfolio fixtures (prior ½; `r9_P3A_checks.py`) match the exact optimum, net within 2.576·SE: P1 harvest
  ±100, 90% cruises $10/$20, budget 30 → {A}, 30; P2 +120 iff both stands H else −80, exact cruises $8/$16, 24 → both,
  6; P3 = P2 two-stage → A, then B iff A = H, 14; P4 +100/−200, 80% cruises $1/$3 with one crew error, 80% lidar $1, 4
  → A + lidar, 26; P5 three ±100 stands, one 80% flight $20 vs 90% cruises $15, 30 → flight, 70; P6 (mill-scale
  repair) lump 970 vs pay-as-cut 1000·v·(1 + b), b ∈ {0, −8%}, v ∈ {0.98, 1.02}: FMT-MEAS-1 `scale-check`
  (`Design::Scale` test load on `scale_mc`) vs re-cruise, $6 each, 6 → scale check (EVSI 15 vs 4.6), 9. *Arithmetic:*
  P(≥ 97 | 0.99 coverage) = 0.982; | 0.95 = 0.258; | 0.90 = 0.008 (exact binomial, `r4_p3a_checks.py`). (2), (3), (5)
  and (6) are deterministic; (4) passes with P = 0.99 if unbiased; (7)'s optima lead all others by ≥ 7 paired SE.
- **GATE-GROW-CONTRAST-01** (Reconciliation across the family; M2 [month 12]). 100 stand types in 20 strata (5 regime
  contrasts × 4 dominant mechanisms: accretion, mortality, response, climate) × 5 types. Statistic: stratum-weighted
  certified-sign share. PASS ≥ 0.88, KILL < 0.75. A stratum below 3/5 is named, and its decisions render Indeterminate
  whatever the pooled result. *Arithmetic:* Exact convolution of 20 independent beta-binomial size-5 strata (binomial
  at ρ = 0; DERIVATION, `r4_p3a_checks.py`). For ρ = 0 / 0.1 / 0.3: P(PASS | 0.90) = 0.802 / 0.769 / 0.731;
  P(PASS | 0.80) = 0.025 / 0.049 / 0.097; P(KILL | 0.70) = 0.837 / 0.794 / 0.740. Pilot ρ before thresholds are
  frozen; above 0.3 restate the operating curve at the pilot ρ̂ and keep the thresholds (B3D-WP-05b-19).

- **GATE-GROW-HOLDOUT-01 weather epochs.** Daymet V4 R1 (MVC-0, T1, 1 km, 1980–2024; P5B §33.8, App. E.3):
  - **Index.** For each pair, D is the mean over remeasurement calendar years of county annual P − PET summed from
    daily Daymet `prcp` and Hargreaves PET (FAO-56 eq. 52): 0.0023·Ra·(T + 17.8)·√(`tmax` − `tmin`) mm/day, T mean of
    `tmax`/`tmin`, Ra = 0.408·(1440/π)·0.0820·d_r·(ω_s sin φ sin δ + cos φ cos δ sin ω_s) at latitude φ and day J
    (d_r = 1 + 0.033 cos(2πJ/365), δ = 0.409 sin(2πJ/365 − 1.39), ω_s = arccos(−tan φ tan δ)). Sums follow Daymet's
    365-day years (omit Dec 31 in leap years), area-weighted over county cells (INV-GROW-8). KAT: 31°N, day 196,
    Tmin 20°C, Tmax 35°C → Ra 16.56589, PET 6.68477 mm/day (DERIVATION, `r4_p3a_checks.py`).
  - **Split.** The breakpoint is the `FiaHoldoutManifest` pair median `D` (§14.4; frozen per HOLDOUT-01): Epoch 1 lies
    below it (drier), Epoch 2 at or above it. Pairs past mirrored years carry `D` `unknown`, excluded from strata and
    counted.
- **GATE-GROW-SKILL-01.** Three parts, all required.
  1. *Diagnostics, reported and never sufficient.* ESS/N and log Bayes factors per untreated axis after the
     time-split update. Moving weight needs 150–1,139 pairs at a 10% member disagreement (X-B2-5 §2).
  2. *Preferred-family claim.* Compute paired reductions in county-cluster CRPS and MAE on the frozen HOLDOUT-01
     panel against the frozen null and training-selected, variance-inflated single member. Use equal county weights
     and one-sided t on county paired reductions with C − 1 df. Form each candidate's p as the max of its four p
     values and apply Holm at 0.05 across every registered concluding candidate/axis. Issue preference only for a
     passing candidate beating both comparators on both metrics.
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
- **KILL-GROW-LIFT (end of M0, after 2 pinned parity failures of ORACLE-01 or no admitted lift at M0).** *Fallback:*
  `FVS-SN-Surrogate@digest`, an action-responsive surrogate fitted offline to FVS-SN subprocess runs behind P4's
  GATE-GYM-SURR-01 with the lift's ceilings and release limits; M-FIA becomes primary.
- **KILL-GROW-COST.** Record any M0 GATE-GROW-COST-01a kernel overrun; at M1 (`BD-886`) trigger when measured terms in
  W_request (§27.14) exceed the 27.23 core-h cap at n = 475 (11,400 arms, M = 1,900, t_score = t_fixed = 0, d = 0.10).
  At c_buck = 2.0 µs with t_table varying in c_rec, §14.4 gives c_rec > 220.7 ns (234.8 ns at d = 0.05; exact
  inequality, before rounding). Workload is 17.45 core-h at 100 ns and 33.66 core-h at 300 ns (DERIVATION,
  `r4_p3a_checks.py`). At M2 trigger on any GATE-GYM-COST-01 overrun. *Fallback:* diameter-class compression (H-B2-C)
  for confirmation worlds, keeping tree lists at stand tier and for bucking.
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
- **GATE-GROW-FS2-ORACLE-01** (Parity; M3, WP-17 `BD-681`). M-FVS-PN/WC against pinned USFS FVS `5315d09e`
  (`pn/`, `wc/` subprocess Oracle, INV-GROW-12) and M-ORG against ORGANON OC/OP (only if OPEN-GROW-13 clears T3,
  else explicitly held) on 40 synthetic PNW coastal Douglas-fir/hemlock stands (SI 80–150 ft base 50 y, elevation
  100–3,000 ft, slope 0–700‰, pure/mixed/uneven-aged, thinned/unthinned): stand TPA, BA and TCuFt ≤ 0.5% per cycle,
  per-record DBH ≤ 0.02 in over 10 cycles; out-of-region or unqualified species refuses 716. Reports computational
  parity strictly separately from regional predictive skill.
- **GATE-GROW-FS2-HOLDOUT-01** (Reconciliation (real data); M3, WP-17 `BD-682`). Separate regional holdout coverage
  and paired CRPS/MAE skill (vs regional null and inflated single member) for `M-FIA-West` (OR/WA `FiaPairCorpus`,
  4.5 ft DBH) and `M-FIA-BC` (OGL-BC `BcPlotPairCorpus`, 1.3 m DBH; never pooled with FIADB): pooled 80% coverage in
  [0.72, 0.88] at `n_eff ≥ 200`, per weather/BEC epoch in [0.70, 0.90] at `n_eff ≥ 100`, plus low-growth and
  small-stem strata. Missing OGL-BC plots hold `M-FIA-BC` under `Fs2BiologyPosture::SensitivityOnly` (267/716).
- **BET-GROW-6** (M3). WP-17 delivers FS-2 western/BC growth, mortality, regeneration, measurement-protocol
  conversions and regional gates; `BD-544` unlocks `fforest-bench-pnwbc` (§14.4 `run_pnwbc_bench`) wiring `BD-543`
  MVC-1 baskets (§33.8) to WP-17 cards under explicit `Fs2BiologyPosture`. `BD-470` and `BD-683` verify
  `SchemaEvolutionContract`: frozen FS-1 v1 goldens (`LandbaseManifest`, `WorldTreeSlab`, `BeliefSpec`,
  `RegimeContrast`) replay byte-for-bit through their v1 codecs while FS-2 evolves via additive schema versions (each
  backed by a schema ADR) rather than penalizing regional biological discovery.

### 14.9 OPEN

- **OPEN-GROW-1** (Growth maintainer; M0, BET-REG-1). FS-1 quantitative response sources. *Default:* ADR-REG-04
  (Assumed in Sim pending named human elicitation); dependent contrasts Indeterminate and detector on.
- **OPEN-GROW-2** (Growth maintainer; M3). FS-2 fertilization: ORGANON response not wired in OC/OP; base model
  INW-only (`organon/orgfert.f:6`; `base/ffert.f:117, 128`). *Default:* `Fertilize` on FS-2 renders Indeterminate
  until a card with a coastal Douglas-fir box exists.
- **OPEN-GROW-3** (Growth maintainer with §21; M3). Climate response over 30–60 years. *Default:* No
  climate-conditioned level beyond H_cal; climate only as a misspecification class and flip margin.
- **OPEN-GROW-4** (Growth maintainer; M1). Swapped private FIA plots (E253). *Default:* County-level covariates only
  (INV-GROW-8).
- **OPEN-GROW-5** (Growth maintainer; M0). The FVS-SN board-foot rule. *Default:* Refuse unlabelled BdFt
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
  `Projected{P50}` with distribution reachable; refused disclosure-grade without horizon calibration (G-DISC); tax
  depletion uses P50 with prospective Reg. 1.611-3(e) cruise updates (KA-ACCT-2, §25.7), never restatement.
- **OPEN-GROW-11** (Growth maintainer; M1). Validate ADR-GROW-07's `PartialCycleLaw` on short-interval trials (X7
  E-05). *Default:* ADR-GROW-07's law with `partial-cycle-sensitive` on.
- **OPEN-GROW-12** (Growth maintainer; M0). Pilot σ of county-cluster MAE/CRPS reduction (NULL-01/SKILL-01).
  *Default:* σ = 0.4 assumed until the pre-2015 pilot runs.
- **OPEN-GROW-13** (Owner with counsel; M0). BD-106 owns the FVS source terms audit (`license.txt:14-20`) and
  decision. BD-153 consumes it, writes the Linux build receipt and binds Oracle capture (App. F.1; E286).
  *Default:* FVS Oracle-only outside every graph; no third-party/NVEL lift (clean-room R8 member) or binary export.
- **OPEN-GROW-15** (Growth maintainer with §8; M1). RECON-01 probe (3) conversion recovery. *Default:* refusal half
  only; scale tickets leave conversion unchanged.
- **OPEN-GROW-16** (Growth maintainer; M0, COST-01a). Packed `WorldTreeSlab` bytes/record (27 B DERIVATION; X7 E-02).
  *Default:* 32 B TARGET until COST-01a measures it and restates memory budgets.
- **OPEN-GROW-17** (Growth maintainer; M0, month 2, ORACLE-01). M-FVS-SN validity ceilings (DBH, BA, SDI) and joint
  BA/PBAL release limits (ADR-GROW-11; MOR C072, C073). *Default:* freeze training-cut FIA support by species group:
  nearest-rank p99 ceilings; vetted paired thinning transitions with declared thin, pre/post density and matching box
  for release cells (empty if none), strictly on the training split (G-VBOX).

### 14.10 What it does not claim

- No calibrated growth beyond H_cal; 30-year yield is not resolvable inside the program (MOR P02).
- No identified treatment response from FIA: FIA records treatment codes only (X-B2-7).
- No preferred growth family from weight concentration alone (INV-GROW-14).
- No per-tree truth: tree lists are particles of a belief, not an inventory of real trees.
- No FVS endorsement: FVS is a parity oracle, and agreement with it is parity, not validation (E042).
- No disclosure-grade book inventory without a calibration record at the reporting horizon (OPEN-GROW-10).

## 15. Silviculture and regimes

### 15.1 What it owns and decisions served

- **Owns (DESIGN).** Legality and compilation of triggered management regimes (`Action`, §15.4) into one
  `RegimeColumn` per (stand, r) carrying dated events, product/season envelope, obligations, unpriced cash events
  (§20 prices them), successor trigger and terminal state. Crate `fforest-market::regime` (§S9); growth via
  `StandBeliefRef` (§14), treatment effects via `fforest-growth::cards`.
- **Decisions served.** Stand/class regimes, rotation age, thinning, planting, silvicultural treatments, deferral
  and regeneration timing feeding §16 (schedule), §26 (PlanOfRecord prescriptions) and §23 (obligations).
- **Base rates.**
  - **REPORT (E207, E208).** The illustrative southern pine regime: final cut at 28 years, 100 green t/ac, a
    20/25/55 pulp/chip-and-saw/sawtimber mix at $8/$18/$28 per ton, giving $2,150/ac gross stumpage.
  - **KA-1a** and **KA-1b** (DERIVATION, B4 §7.1; fixture home §20 and §27 cite; `r4_p3a_checks.py`). Cash in $/ac:
    at t = 0 replant 300, at age 28 gross 2,150; KA-1b adds 160 at age 15 (20 green t/ac × $8/t). Real d = 1.05;
    LEV(T) = (G(T) + thin·d^(T−15) − 300·d^T)/(d^T − 1), minus 35/0.05 = 700 with end-year carry. At age 28 KA-1a
    is +$333.53/−$366.47 and KA-1b is +$436.85/−$263.15 (without/with carry). KA-1b is a cash identity: its undebited
    terminal yield as a physical `RegimeColumn` refuses 145 (ADR-REG-05). At fixed carry-inclusive continuation, the
    age-29 flip is d·2,150 + 35 + 0.05·LEV: $2,274.18 in KA-1a and $2,279.34 in KA-1b. No-thin at age 28 ties KA-1b
    only at 2,150 + 160·d¹³ = $2,451.70, an undebited-thin threshold. Stumpage fixture
    G(T) = 2,150 + 125(T − 28) − 6(T − 28)² for integer T = 16…40 (G(27) = 2,019, G(29) = 2,269): T* = 28 in both
    variants, by $1.66 over 29 unthinned and $2.86 over 27 thinned; carry leaves T* fixed; replacing (125, 6) by
    (120, 3) moves KA-1b to 27 by $0.07. Use exact rationals before settlement; these are screening thresholds on the
    stated cash lines, not yield predictions.
  - **DERIVATION (P01 §1.4; C040 inputs Assumed; `r4_p3a_checks.py`).** Uncalibrated central $5.2/ac/yr =
    silvicultural response targeting $3.2 + thinning $2.0.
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
  BC free-growing) for §23 and §16 as hard feasibility constraints; conditional on lawful feasibility, compliance
  costs (`CashItem::Obligation`, `RequirementEffect::Cost`) enter economics once (FS-13). *Why:* an illegal sequence
  has no lawful value, and paying a penalty never buys a breach (INV-P6), while satisfying lawful mandates has real
  cash costs. *Rejected:* penalty pricing of breaches, or dropping legitimate compliance costs.
- **ADR-REG-03: Regimes are compared by paired contrasts and robustness certificates (A14).** Comparison uses
  ADR-GROW-04 in a declared currency; cash/LEV enter via `ContrastEvaluator<Money>` and carbon via `fforest-carbon`.
  Totals keep their weakest-input provenance, while `RegimeComparison.robustness` may attach a checked P2 §7.4
  `DecisionRobustness` (`FMT-ROBUST-1`, ADR-CLAIM-10) proof of exact symbolic cancellation of shared provenance-bound
  dependencies (never matching independent numeric values) or outward joint dominance across correlated perturbation
  budgets (`FlipMargin` extended from 1D to joint perturbations; e.g. `3−2u−2v` with `u=v∈[0,1]` passes 1D checks yet
  flips to `−1` at `(1,1)`), distinguishing robust choice from calibrated probability or exact dollar effect. Rotation
  and thinning choices report flip thresholds plus certified/indeterminate verdict (Faustmann T* = 28 is a §27
  baseline and KA-1a). *Why:* thinning sign depends on mortality flux (`k* = 0.452`), and weakest-input rules need not
  degrade contrasts whose shared uncertain term cancels symbolically. *Rejected:* bare point T*, which hides that T*
  moves with the table (§15.1); 1D-only sensitivity certificates, which pass that flip; canceling independent terms
  with equal numbers, a coincidence, not shared provenance.
- **ADR-REG-04: Treatment effects via causal, interaction-aware response cards (FS-10).** A treatment with no card for
  the stand type refuses 143. Each `ResponseCard` declares `ResponseTarget` (`TotalEffect` vs `ResidualOverReference`
  so thinning release never double-counts endogenous BA/PBAL changes), dose, time since treatment, `InteractionRule`
  (`JointCalibrated`, `AdditiveBand`, or `UnidentifiedBand` — never silently multiplying independent cards; Haywood et
  al. 2003 Louisiana loblolly factorial trial, Treesearch 6754, checked 2026-11-28, documents non-multiplicative and
  adverse survival interactions) and multi-output wood-quality covariance (`WoodQualityShift`: density, taper,
  branchiness, disease) so a volume-raising, quality-lowering treatment can lose economically. Unsourced bands start
  `Assumed` in Sim with dependent contrasts Indeterminate; named humans upgrade via `ElicitationRecord` (FMT-ELICIT-1,
  `registries/elicitation_protocols.toml`, P4 §29.4); agent drafts stay quarantined Assertions (P4 §28.12);
  trial-calibrated cards require source, validity box and held-out Intensive-Trial stratum (B5 A3). *Why:* FIA
  reflects observed management mixtures, not identified treatment effects (X-B2-7), so a band must come from trials or
  named experts. A silent zero is a claim, and an agent-set band lets the agent choose how its policy is scored.
  *Rejected:* silent zero, that claim; FVS plantation dummy, which confounds origin with treatment; naive
  multiplication of uncalibrated cards, which misses measured interactions (Haywood et al. 2003); agent-set Elicited
  cards, which bypass named expert accountability.
- **ADR-REG-05: Separate lawful executable baselines from analytical comparators; debit removals (A13, FS-14B).** The
  executable action slate includes `ExecutableBaseline::LawfulHold` when the rule edition permits holding, or
  `ExecutableBaseline::MinimumComplianceAction` (mandatory reforestation/remediation) when law or contract bars
  inaction; an unlawful Hold never enters the executable slate, and may appear only as a clearly labeled
  non-executable `AnalyticalComparator::InfeasibleHold` to show the economic opportunity cost of the mandate. Every
  harvest declares a waste policy (cut-to-waste or declared waste for tops). A thinned regime's final yield comes from
  the kernel after removals debit the records, never from an undebited fixture yield. *Why:* omission of defer and
  waste caused a planted 142,000 t routing shortfall (X3 A3), while forcing an illegal Hold into the executable slate
  gives overdue obligations a free escape. *Rejected:* undebited fixture yields (145), which double-count a thin's
  volume; always-present Hold columns when Hold is unlawful, the free escape above.
- **ADR-REG-06: Value algebra stays in §20.** The regime emits unpriced cash events and terminal state; LEV and
  continuation are §20's. Every known answer states whether annual carry is included, and whether a thin is in the
  cash lines (values: §15.1). *Why:* a negative LEV that seems to refute Faustmann is a carry artefact. An unstated
  thin is a $103.32/ac discrepancy between two correct numbers. *Rejected:* LEV computed inside `regime`, a second
  value algebra beside §20's.
- **ADR-REG-07: Legal-first paired search.** Expand the grammar canonically (≤ 4,096 specs, else 139), count illegal
  specs by code, drop them, and keep the legal incumbent as outside option. Rank paired mean advantage on nested
  16/32/64 draws (INV-GROW-3), keeping ceil(N/4), then ceil(N/2), ties by spec id. Freeze the winner and up to eight
  finalists before 64 disjoint holdout draws (seed BLAKE3 over canonical `(seed_root, "holdout")`). Rank for
  selection on the race only. Report the frozen winner's holdout estimate and selection gap; run Holm at 0.05 over
  all two-sided paired t comparisons among finalists. Offer the winner and those not significantly below it, plus the
  incumbent. With no legal candidate retain the incumbent and counts. *Why:* coupled density, treatments and timing
  need a grammar. Fresh draws estimate the selected policy's value after race selection. Near ties give the scheduler
  feasible repair options. *Rejected:* continuous search skips legality receipts; reporting race values as projected
  gains selects noise (the optimizer's curse); one column per stand impedes repair when a row binds.

### 15.4 Types and interfaces (DESIGN)

```rust
// fforest-market::regime (M0–M1). Consumes fforest-growth through StandBeliefRef; never touches truth.
// Names no §19–§20 type: evaluators and continuation arrive as ids or digests, so `value` reads regime, not back.
pub enum SitePrepKind { MechanicalBed, ShearPile, Rip, ChemicalOnly, PrescribedBurn, None }
// StockClass is fforest-growth::state's (§14.4), so growth records it (B3D-LEAD-21e).
pub enum HerbicideKind { SitePrepBroadcast, HerbaceousBand, WoodyRelease }
pub enum ThinKind { Row, FromBelow, RowPlusFromBelow, Free, CommercialSelection }
pub enum ThinTarget { ResidualBaFt2Ac(u16), ResidualTpa(u16), ResidualSdi(u16), RemovalSharePermille(u16) }
pub struct AgeWindow { pub min_y: u16, pub max_y: u16 } pub enum Cmp { Lt, Le, Eq, Ge, Gt }
pub enum WastePolicy { LeaveOnSite, LopAndScatter, PileAndBurn, BiomassChip }
pub enum RegenMethod { Plant, NaturalSeedTree, NaturalShelterwood, Coppice }
pub enum RetentionKind { Dispersed, Aggregated, RipSmzBuffer, WildlifeSnags }
pub enum ObsSource { CruisePlot, LidarAba, ScaleTicket, HarvesterStems, MarketObservation, AerialSurvey }
pub struct RegimeEvent { pub at: ForestTime, pub step_idx: u8, pub action: Action }
pub enum SuccessorTrigger { EndOfHorizon, AfterFinalHarvest { regen_within_d: u32 }, MandatorySalvage }
pub enum Sign { Positive, Negative, Zero }
pub enum Action {
    SitePrep { kind: SitePrepKind }, Plant { species: SpeciesCode, tpa: u16, stock: StockClass },
    Herbicide { kind: HerbicideKind }, // Plant: one per species; tpa is that species' trees/ac (B3D-WP-05b-24)
    Fertilize { n_lb_ac: u16, p_lb_ac: u16 }, Thin { kind: ThinKind, target: ThinTarget, window: AgeWindow },
    Prune { lift_ft: u8 }, Defer { until: Trigger },
    FinalHarvest { window: AgeWindow, waste: WastePolicy }, Regenerate { method: RegenMethod, within_d: u32 },
    Retain { share_permille: u16, kind: RetentionKind },
}
pub enum Trigger { Age(u16), Date(ForestTime),
    Observed { quantity: QuantityId, op: Cmp, at: Qty, source: ObsSource, max_vintage_d: u32 },
    PriceBand { series: SeriesId, band: Interval } /* §19 observations only */ }
pub struct RegimeSpec { pub id: RegimeId, pub steps: Vec<(Trigger, Action)>, pub edition: RuleEditionId,
    pub currency: RegimeCurrency, pub continuation: Digest32 /* §20 ContinuationSpec */ }
pub enum RegimeCurrency { Physical(PhysicalCurrency), // passed through to growth
    Evaluated { evaluator: EvaluatorId } } // cash/LEV built by §20 (carry in spec, 147); carbon M3
pub struct RegimeColumn {
    pub stand: StandId, pub regime: RegimeId, pub belief: StandBeliefRef, pub r: RealizationIdx,
    pub events: Vec<RegimeEvent>, // dated actions triggered in this draw
    pub openings: Vec<OpeningEvent>, // green-up and max-opening rows (§16)
    pub envelope: ProductEnvelopeRef, // removals by product x season, paired on r
    pub obligations: Vec<ObligationRef>, // §23 and §16 constraints
    pub cash: Vec<CashEvent>, // unpriced; §20 prices into CashflowLine
    pub successor: SuccessorTrigger, pub terminal_state: StandSliceRef, // slab slice + StandMeta digest
    pub validity: ValidityReport, pub legality: LegalityReceipt }
pub struct OpeningEvent { pub at: ForestTime, pub footprint: FootprintRef, pub kind: OpeningKind } // §13 atoms
pub struct CashEvent { pub at: ForestTime, pub item: CashItem, pub qty: Qty }
pub enum CashItem { Removal { product: ProductClass }, Treatment(TreatmentKind), Measurement(MeasurementId),
    Obligation(ObligationRef), Carry }
pub struct RegimeComparison { pub a: RegimeId, pub b: RegimeId, pub contrast: RegimeContrastRef,
    pub cash_delta: ClaimRef, pub robustness: Option<Digest32> /* §7.4 FMT-ROBUST-1 (A14) */,
    pub flips: Vec<FlipThreshold>, pub verdict: ContrastVerdict }
pub enum ContrastVerdict { Certified { sign: Sign }, Indeterminate { margins: Vec<FlipMargin> } }
// §14.4 K1 RegimeContrast emits ContrastFlip; §15/§26 binds decision: Digest32 for §8.4 FlipMargin.
// MortalityK/ResponseBand copy its MortalityScale/ResponseEdge flips, never re-bisected; sign needs ADR-GROW-04 (4).
pub enum FlipQuantity { AgeGross, MortalityK, ResponseBand } // `regime flip` (§15.7)
// AgeGross uses §15.1 only with fixed continuation and unchanged cash lines; else §20 reprices both policies.
pub struct FlipThreshold { pub quantity: FlipQuantity, pub value: ClaimRef, pub basis: Digest32 }
pub struct LegalityReceipt { pub spec: RegimeId, pub edition: RuleEditionId, pub checks: Digest32 }
pub struct RuleId(pub String); // S0 key in registries/elicitation_protocols.toml (FMT-ELICIT-1: §30.6 TOML
// [[protocol]]: id, method, min_experts, quantiles; P-8 JSON hashed with derive_key("FMT-ELICIT-1"))
// RuleId is S0 fforest-core::ids (BD-030); ElicitationRecord is K0 fforest-growth::cards (BD-171); both imported.
pub struct ElicitationRecord { pub protocol: RuleId, pub elicitor: Principal, pub at: ForestTime, // K0 FMT-ELICIT-1
    pub treatment: TreatmentKind, pub age_y: u16, pub dose: Option<Qty>, // Principal::Human only (P2 §12.4)
    pub intervals: Vec<(Principal, f32, f32)> } // experts' 5th–95th % relative response; band = hull
pub struct RegimeGrammar { pub base: RegimeSpec, pub incumbent: RegimeId,
    pub options: Vec<(u8, Vec<Option<(Trigger, Action)>>)> } // per base step; None drops it; specs = product
pub struct RegimeSearchReport { pub legal: u32, pub illegal: Vec<(u16, u32)>,
    pub race: RealizationSetId, pub holdout: RealizationSetId, pub incumbent: RegimeId,
    pub winner: Option<RegimeComparison>, pub near_ties: Vec<RegimeId>, pub selection_gap: Option<Money> }
// fforest-slice::fuel (experimental/; BD-691): not an Action, no FMT-REGIME-1 change. FS-17 fuel cards
// (§32.5 downstream corpus) bind here and in §21.5; each names the decision it changes.
pub enum FuelTreatmentKind { PrescribedBurn, Mastication, FuelBreak, SlashTreatment, UnderstoryControl } // FS-17
pub struct FuelTreatmentSpec { pub kind: FuelTreatmentKind, pub footprint: FootprintRef,
    pub weather_window: TimeInterval, pub smoke_limit: Option<RequirementId>, pub escape_contingency: Digest32,
    pub retreat_clock_y: u8, pub crew_cap: ContractorId } // S0 id (§12.4); USDA Treesearch 32484, 2026-11-28
```

| FS-1 treatment | M0 response source (ADR-REG-04; FIA identifies untreated growth only) | FS-2 |
|---|---|---|
| Site prep, herbicide, genetics | Assumed → Elicited via FMT-ELICIT-1 → trial-calibrated if held-out passes | Same |
| Fertilize N+P | Same (`registries/elicitation_protocols.toml`) | Indeterminate (OPEN-GROW-2) |
| Planting density | Same; FVS-SN dummy is a planted exploit only | Same |
| Thin, prune | Kernel removals plus a band for release | Same |

- **Persisted.** `RegimeSpec`, `RegimeColumn` digests and `LegalityReceipt` (FMT-REGIME-1). Columns are
  projections of (spec, belief, r) and regenerate bit-for-bit like tree lists.
- **Interface to §16.** Per stand, a set of `RegimeColumn` references including the applicable hold/defer or
  mandatory-action column, with opening events, envelopes paired on r, and obligations as rows.

### 15.5 Invariants and guards

- **INV-REG-1 Legality first.** A `LegalityReceipt` precedes any cash line. An illegal column never reaches §16
  or §20.
- **INV-REG-2 Observable triggers.** A trigger reads only actor-accessible observations at availability time.
  A trigger on truth or on an unobserved quantity is refused; in the gym it counts as a sealed-truth access
  attempt (§27).
- **INV-REG-8 Simulated observations.** Pay once per admitted sample. Key simulator error by
  `(realization_set, r, stand, measurement, cadence_epoch, sample_index)`, shared across policies; states may differ
  after actions. Use the latest available observation within `max_vintage_d` or defer; missing operator or truth
  read refuses 142.
- **INV-REG-3 Lawful exits.** ADR-REG-05: applicable hold/defer or mandatory action and declared waste policy (144).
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
- **FFOREST-REF-144** MissingHoldColumn (exit 3). Lawful outside option omitted or waste policy missing → recompile
  with the applicable hold/defer or mandatory action; declare waste.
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
  → `RegimeSearchReport` (ADR-REG-07). Full grammar, cached incumbent: 98,816 spec-draws on reused prefixes, about
  119 core-s/stand at §14.4's 30-year rates (DERIVATION, `r4_p3a_checks.py`).
- **`fforest forest regime flip`** (M1). `--stand <id> --regime <id> --quantity age-gross|mortality-k|response-band` →
  flip thresholds with basis.
- **`fforest forest regime treatments`** (M0). `--stand-type <t>` → cards available: lineage, band, box, source.
- **`fforest forest regime explain`** (M0). `<column-id>` → triggers fired, observations read, cards used, obligations
  created.

- **What the agent sees.** `legality`, `validity{out_share}`, `verdict`, `flips`, `obligations` and `next_actions`
  (e.g. after 143: `fforest forest regime treatments --stand-type <t>` lists available cards; rest is a hint, §29.7).
- **May.** Author, check, compile, compare and explain regimes in Sim, Replay and Shadow; draft cards as quarantined
  Assertions (ADR-REG-04).
- **May not.** Edit cards/editions; trigger on truth (142); change currency/slate after results (G-DEC-SLATE, §26);
  change Real regimes outside PlanOfRecord (§26, §28).

### 15.8 Gates and kills

- **GATE-REG-KA-01 (Known answer, M1; with GATE-GYM-KA-01).** It is M1 because it needs both the growth kernel
  (§14) and the value layer (§20). In exact rational arithmetic:
  - §15.1's fixture T*, both margins, alternate-table flip, four LEVs and three thresholds, to the cent.
  - A request without the carry flag refused with FFOREST-REF-147.
  - A `RegimeColumn` that carries KA-1b's undebited final yield refused with FFOREST-REF-145.
  - Planted FS-14A quadratic foil `f(x) = (x − 0.5)² − 0.1` on `[0, 1]` (`f(0) = f(1) = +0.15`, `f(0.5) = −0.10`):
    endpoint-only sign certification is refused and returns `Indeterminate` without a full-domain enclosure proof.
  - Deterministic; 100% required. The cash identities are shared with GATE-VAL-01 (§20).
- **GATE-REG-SEARCH-01** (Known answer; M1). §15.1's unthinned table yields T* = 28 by $1.66/ac. Run 200 repeats of
  256 equal specs, fixed 0 incumbent, independent candidate Normal(0, 50²) $/ac per draw, seed 20261128. Freeze each
  winner before holdout. Require its mean held-out advantage within ±2.576 SE of 0 and all eight retained in
  ≥ 180/200 runs (DERIVATION, `r4_p3a_checks.py`); log race bias independently. Plant −$100/ac on one finalist only
  in holdout: its estimate changes while frozen winner id cannot. Check uncarded 143 per spec and 4,097-spec refusal
  139.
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
  Intensive-Trial stratum (B5 A3). *Falsifier:* fewer than 3 sources. *Consequence:* those treatments stay under
  ADR-REG-04, with Indeterminate contrasts and `TreatmentResponse` misspecification in §27; KILL-GROW-CONTRAST also
  applies (§14.8).

### 15.9 OPEN

- **OPEN-REG-1** (Growth maintainer; M1). Public genetics-response source. *Default:* ADR-REG-04 (Assumed in Sim),
  dependent contrasts Indeterminate.
- **OPEN-REG-2** (Growth maintainer; M3). Uneven-aged and natural-regeneration regimes outside the wedge. *Default:*
  Refused (FFOREST-REF-700) until a member with an uneven-aged box exists.
- **OPEN-REG-3** (Owner with §23; M3, FS-2). Regeneration-obligation rule texts (state BMPs, BC free-growing).
  *Default:* Most restrictive declared window; unknown jurisdiction → FFOREST-REF-146.

### 15.10 What it does not claim

- No calibrated treatment response until trial-calibrated: cards start Assumed in Sim and upgrade via ADR-REG-04.
- No optimal rotation age: flip thresholds are conditional on stated prices, carry and continuation.
- No legal compliance: regimes emit obligations, and compliance is never asserted (INV-P6).
- No prescription for Real operations outside PlanOfRecord authority (§28).

## 16. Harvest scheduling and the PlanCertificate

### 16.1 What it owns and decisions served

- **Owns (DESIGN).** Assigning regime columns to units under `SharedRow`s (§16.4), independent row checker,
  separability certificate, solver posture, `PlanCertificate` and sustained-yield claim (§25.3). Crate
  `fforest-schedule` from M2; earlier in `fforest-market::regime::{slate, rows}` (§S9). Two-tier split/slate/card
  are §26's (ADR-DEC-02/03, G-DEC-SLATE); haul and mill rows are §17's (GATE-WOOD-02).
- **Decisions served.** Unit harvest/thin/plant timing, even-flow, green-up/opening compliance, capacity use and
  strategic-tier plans offered to DecisionCards (§26) and ratified into a PlanOfRecord (§28).
- **Base rates.**
  - **FACT (B4 §3.1; reproduced byte-identical with SciPy 1.18.1, X3 L01).** Three mutually adjacent blocks
    worth 100 each: pairwise LP 150 against MIP 100 (50% above the integer optimum); a clique row closes it.
    Two-period green-up: LP 172.5 against exact 105 (64% above).
  - **FACT (B4 §3.1; X3 upheld).** In the 30-year, 1,000-block fixture, 70 blocks take a second final cut.
    Mining precedence is "same period or earlier", with one removal (`fmine-optimize/CONTRACT.md:21-22`). It
    cannot express a regeneration lag or green-up packing.
  - **FACT (X3 L07, A5).** The external `fsci-opt =0.5.1` MILP result has no bound or gap field (added at
    `66d59a2ee`). Dense basis refactors and cold solves limit the scale (ADR-SCHED-03).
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

- **ADR-SCHED-01: Certified default first.** Rank each unit's lawful contingent columns independently at fixed
  prices. An every-draw feasible combination attains the uncoupled upper bound for an additive expectation even with
  tight rows (`SeparabilityCertificate`, G-SEP-1). For regret or CVaR use the shortcut only with pointwise dominance
  and a fixed benchmark. Escalate on violation, responsive prices or cross-unit state (153 if a separability
  certificate was requested). *Why:* maximizing the larger uncoupled feasible set supplies the upper bound cheaply at
  wedge scale (X3:149). A failing row locates the coupling for repair. *Rejected:* universal independent ranking,
  which can violate a shared row (H-B4-A); an endogenous live-market twin, whose feedback lacks calibration (H-B4-C).
- **ADR-SCHED-02: Model I with hard legal rows and explicit infeasibility certificates (A13, FS-14B).** Select one
  full-horizon contingent policy column per unit, `Σ_k x[s,k] = 1`, before draws. The executable slate includes the
  lawful outside option (`ExecutableBaseline::LawfulHold` when legal, otherwise `MinimumComplianceAction`), never an
  unlawful Hold; an infeasible Hold may appear solely as a labeled `AnalyticalComparator::InfeasibleHold` for
  mandate opportunity cost. When no lawful slate exists, emit an `InfeasibilityCertificate` naming minimal
  conflicting rows (IIS where computable), unmet obligations, earliest deadlines, potential consent/variance/resource
  repairs and residual risks — never inventing an unlawful fallback.
  - At each draw and each event where opening membership can change, use the edition's adjacency, kinds and green-up
    clock, including pre-horizon and external open areas (INV-LB-10). Retain the edition's strictness at its window
    boundary. Unknown topology or an unresolved counted opening blocks (136; INV-LB-7).
  - For pairwise exclusions require at most one open incompatible endpoint. For maximum area, independently enumerate
    connected components of active cut faces over the compiled `FaceIncidence` complex (§13.4, FS-01; never whole-unit
    `Adjacency` alone), measuring their atom union. An over-limit connected cover C yields
    Σ_{s∈C\F} a[s,t,r] ≤ |C\F| − 1, F the fixed active nodes at (t, r), counted once even if a managed unit also
    opens. For each managed footprint, a = Σ_k x[s,k]·1[column k opens it at (t, r)]; repeated cuts contribute at
    most one. Partial or historic footprints use distinct nodes with shared x incidences. An all-fixed breach has no
    repair. The checker can minimize a cover by dropping nodes while connectivity and over-limit area persist. Add
    cliques only where every pair is incompatible.
  - Model II (area flow along action, time and age arcs) waits for a measured need (OPEN-SCHED-3).
  - *Why:* pairwise exclusions express incompatible pairs while connected covers enforce area limits across whole
    openings. Pairwise LPs also sit 50–64% above the integer optimum (§16.1). *Rejected:* mining PCPSP lacks a
    regeneration lag (H-B4-B); Model II awaits OPEN-SCHED-3; pairwise-only misses an over-limit connected set even
    when every pair is lawful.
- **ADR-SCHED-03: Solver posture.**
  - BD-542 admits `fsci-opt =0.5.1` for ≤250 blocks, ≤50 for unit/oracle checks after KILL-SCHED-SOLVE.
    `MilpCapPolicy` binds the latest same-pin SOLVE-01 disposition and survives restart via the receipt.
    A kill stays sticky until a newly admitted pin passes.
  - K3 preflights block count and checked dense allocation bytes (8m² basis). Pass registered nonzero node
    and LP iteration caps via `fsci_opt::MilpOptions`. S1 enforces 120 s wall and 2 GiB peak for the full
    solve job, including construction/checking. Overrun records TimeCap/MemCap and drops unchecked incumbents.
  - Forestry computes its own upper bound in exact rationals (`RationalDualCheck`). For max cᵀx with rows Ax ≤ b (y ≥
    0; a ≥ row is negated first) or Ax = b (y free) and 0 ≤ x ≤ u, U = bᵀy + Σ_j u_j·max(0, c_j − a_jᵀy) ≥ the optimum
    for any such y, since cᵀx = yᵀAx + (c − Aᵀy)ᵀx on every feasible x. The solver's dual, rounded to rationals and
    clipped to sign, is only a starting y: a bad dual loosens U but cannot invalidate it. Relax integrality on
    the same row/column order and bounds, call `linprog(-c, ...)` with HighsDs and the registered LP iteration
    cap, negate ineqlin/eqlin marginals, round to settlement-scale rationals (half-even), clip inequality
    multipliers to nonnegative and recompute U exactly on original rows. Absent/nonfinite marginals yield
    SolverNoBound; the exact checker gives DualCheckFailed on a failed proof. A MILP status grants no bound.
  - Above 250 units, or after KILL-SCHED-SOLVE, a tile-Lagrangian bound (§16.8) may also be Verified. Tiny instances
    are solved by exact enumeration. T testpit emits free MPS in registered row/column order (minimize −c,
    original integrality and bounds, stable row and column names) and runs external HiGHS 1.12.0 with
    `highs model.mps --options_file options.txt` (one thread; solution file enabled). Require a pinned binary
    SHA-256 (526/6 on mismatch) and FMT-ORACLE-1 capture over MPS, options and result; check feasible objective
    and status against the original rows. No HiGHS package in any production graph.
  - UA-FSCI-1 (§34.4) is the upstream ask. The pin moves to a
    tag containing `66d59a2ee` only after one exists and passes the §30 pin policy (OPEN-SCHED-1).
  - *Why:* the published pin has no bound field, so its status cannot support an optimality label. Its dense basis
    breaks a 2 GiB cap at 1,000 blocks (X3 A5), and an exact-rational bound stays valid whatever dual the solver
    returns. *Rejected:* HiGHS at runtime, a C++ dependency against the suite convention (E034); the 1,000-block
    month-6 gate, whose basis reaches 2.05 GiB (§16.1); pinning untagged HEAD, which no release has vetted.
- **ADR-SCHED-04: The checker is the only source of feasibility.** An independent checker reads the immutable original
  rows and recomputes every row from the plan. It derives connected components from Landbase `FaceIncidence` over
  active cut faces (FS-01) and opening history, and sums capacity in integer units. *Why:* a solver can report an
  infeasible point as optimal. The
  shared-interpretation risk needs a second reader of the same rules (X3 A6). *Rejected:* trusting solver status
  (155), the error the checker exists to catch.
- **ADR-SCHED-05: The PlanCertificate is a receipt over a PolicyArtifact digest.** It records feasibility, bounds,
  gap, coverage and omissions, and sits in P3B §26.3's one digest chain: PolicyArtifact → PlanCertificate →
  DecisionCard → PlanOfRecord (ADR-DEC-01). It confers no calibration, rights or release authority (INV-P3). Real
  effects release only against signed plan lines. *Why:* one chain lets every stale input stale its descendants. A
  receipt with no authority cannot release an effect by being certified. *Rejected:* three lifecycle names for one
  object, which made audit impossible (X3 §4).
- **ADR-SCHED-06: The strategic tier is scenario-conditioned, nonanticipative and robustness-certifiable (A14).**
  Scenario families freeze before ranking; nonanticipativity enforces §27 F-8/F-9 hidden-truth noninterference with
  delivered observations and policy RNG fixed (not merely grouping exact continuous histories). Growth (r), prices and
  hazards join on one index. Without a registered joint law, show max regret and flips; probabilities refuse 719
  (OPEN-SCHED-2). `PlanCertificate.robustness` may attach a §7.4 `DecisionRobustness` (`FMT-ROBUST-1`) certificate
  proving symbolic cancellation or joint dominance across model families without hiding total-value uncertainty.
  *Why:* noninterference blocks future-information leakage, and certified contrast dominance preserves actionable
  choices even when shared uncertain terms cancel. *Rejected:* separate decomposition (H-B4-D), which duplicated
  §16.8's bounds; unweighted invented probabilities, an unregistered belief shown as a probability; 1D-only
  perturbation checks, which miss joint flips (ADR-REG-03).

### 16.4 Types and interfaces (DESIGN)

```rust
// fforest-market::regime::{slate, rows} (M0-M1) -> fforest-schedule (M2); same CONTRACT both sides. Names no §20
// or §26 type: §20 prices the objective, §26 maps CardTier to ScheduleTier (regime < schedule < value).
pub struct ScheduleProblem { pub landbase: LandbaseId, pub cut: EvidenceCutId, pub set: RealizationSetId,
    pub horizon: Interval<ForestTime>, pub columns: Vec<(UnitId, Vec<UnitColumnRef>)>,
    pub rows: Vec<(RowId, SharedRow)>, pub quota_bindings: Vec<QuotaBinding>,
    pub editions: Vec<RuleEditionId>, pub operability: Vec<(UnitId, TerrainClass)>, // from Landbase UnitTerrain
    pub scenarios: ScenarioFamilyRef, pub objective: ObjectiveSpec, pub tier: ScheduleTier,
    pub uses: Vec<(UnitColumnRef, Vec<RowUse>)>, // caller-built per-draw row use (INV-SCHED-8)
    pub observed: Vec<(RealizationIdx, Vec<(ForestTime, Digest32)>)> } // delivered observations (INV-SCHED-5)
pub struct RowUse { pub r: RealizationIdx, pub at: ForestTime, pub key: UseKey, pub amount: UseAmount }
pub enum UseKey { Resource(ResourceId), Product(ProductClass, MeasurandId), Budget(BudgetLineId),
    Mandate(LimitRef) }
pub enum UseAmount { Qty(ExactQty), Cash(Money) }
pub enum BoundSide { Lower, Upper }          // shadow-price bound side on a SharedRow
pub enum WindowEnd { Exclusive, Inclusive } // opening open on [cut, cut + window_y) or [cut, cut + window_y]
pub struct QuotaBinding { pub resource: ResourceId, pub contract: ContractId,
    pub outlet: MarketNodeId, pub product: ProductSpec }   // K3 -> K2 binding for SharedRow::ContractQuota
pub enum ScheduleTier { QuoteHorizon { until: ForestTime }, Strategic }
pub struct ObjectiveSpec { pub coef: Vec<(UnitColumnRef, Vec<Money>)> /* keyed by r */,
    pub rule: ObjectiveRule, pub basis: Digest32, pub benchmark_by_r: Option<Vec<Money>> }
pub enum ObjectiveRule { ExpectedOverR, MaxRegret, Cvar { alpha: Ratio } }
// MaxRegret minimizes max_r(benchmark[r] - value[r]); CVaR uses the registered law and signed loss (§21).
pub enum SharedRow { GreenUpPair { a: UnitId, b: UnitId, window_y: u16, end: WindowEnd, edition: RuleEditionId },
    MaxOpening { limit: ExactQty, window_y: u16, end: WindowEnd, edition: RuleEditionId }, // connected components
    Capacity { resource: ResourceId, window: Interval<ForestTime>, season: SeasonMask, limit: ExactQty },
    ContractQuota { resource: ResourceId, product: ProductClass, period: Interval<ForestTime>,
                    band: Interval<ExactQty>, basis: MeasurandId },
    EvenFlow { product: ProductClass, window: Interval<ForestTime>, band: Interval<ExactQty>, basis: MeasurandId },
    Budget { line: BudgetLineId, window: Interval<ForestTime>, limit: Money },
    Authorized { limit: LimitRef } /* §28 */ }
pub struct SeparabilityCertificate { pub rows_checked: u32, pub binding: Vec<RowId>, pub prices: PriceBasis,
    pub rule: ObjectiveRule, pub dominance: bool, pub void_if: Vec<VoidCondition> }
pub enum VoidCondition { ResponsiveMarket, CrossUnitState, NonSeparableObjective }
pub struct UnitColumn { pub unit: UnitId, pub regime: RegimeId, pub policy: PolicyDigest,
    pub draws: Vec<(RealizationIdx, Vec<RegimeColumnRef>)>, pub openings: Vec<(RealizationIdx, OpeningEvent)>,
    pub system: Option<(SystemKind, CardRef)> } // §17.5 LoggingSystemCard; None for no-harvest/hold columns
pub enum ExecutableBaseline { LawfulHold(RegimeId), MinimumComplianceAction(RegimeId) } // A13, FS-14B; BD-181 builds
// this enum and AnalyticalComparator at M1 (regime::slate); BD-350 imports both
pub enum AnalyticalComparator { InfeasibleHold { regime: RegimeId, barred_by: Vec<RequirementId> },
    CustomNonExecutable { regime: RegimeId, reason: String } } // labeled non-executable comparator (A13)
pub struct FeasibilityRepairOption { pub kind: String, pub consent_or_resource: String, pub deadline: ForestTime }
pub struct InfeasibilityCertificate { pub problem: Digest32, pub iis_rows: Vec<RowId>,
    pub unmet_obligations: Vec<(ObligationRef, ForestTime)>, pub repair_options: Vec<FeasibilityRepairOption>,
    pub residual_risks: Vec<String> } // emitted when no lawful executable slate exists (A13)
pub struct PlanCertificate { pub policy: PolicyDigest, pub problem: Digest32, pub landbase: LandbaseId,
    pub belief: Digest32, pub editions: Vec<RuleEditionId>, pub quotes: Option<Digest32>,
    pub reservations: Option<Digest32>, pub solver: SolverReceipt, pub feasible: RowCheckReceipt,
    pub infeasibility: Option<InfeasibilityCertificate>, pub comparator: Option<AnalyticalComparator>,
    pub robustness: Option<Digest32> /* §7.4 FMT-ROBUST-1 (A14) */,
    pub objective: ObjectiveBreakdown, pub bound: BoundReceipt, pub gap: Option<Ratio>,
    pub separability: Option<SeparabilityCertificate>, pub coverage: ScenarioCoverage,
    pub forecast_error: ClaimRef, pub calibration: CalibrationFlag, pub omissions: Vec<Omission>,
    pub recourse: Vec<RecourseRef>, pub refusals: Vec<RefusalRef>, pub supersedes: Option<Digest32>,
    pub shadow: Vec<(RowId, BoundSide, Money)> } // unit RHS shift: Δ optimum <= y + (U - L), same matrix/scope
pub enum BoundReceipt { Verified { u: Money, method: BoundMethod, scope: BoundScope },
    Absent { reason: BoundAbsent } }
pub enum BoundScope { FullRelaxation, RestrictedSlate { slate: Digest32 } } // never conflated
pub struct RowId(pub u32); pub struct ResourceId(pub u32); pub struct BudgetLineId(pub u32);
pub struct LimitRef { pub mandate: Digest32, pub line: u32 } // §28
pub enum PriceBasis { Fixed { deck: Digest32 }, QuoteBook { snapshot: Digest32 } } // QuoteBook: §17
pub enum Backend { ExactEnumeration, FsciMilp, RelaxAndRepair, HighsLab } // HighsLab: T testpit oracle parity only
pub struct PinRef { pub krate: String, pub version: String, pub commit: Option<String> }
pub enum SolverStatus { Optimal, Feasible, Infeasible, TimeCap, MemCap, NodeCap, Error(String) }
pub enum BoundAbsent { AboveQualifiedScale, SolverNoBound, DualCheckFailed, TileUnbounded, TimeCap, MemCap, NodeCap }
pub struct ScenarioCoverage { pub family: ScenarioFamilyRef, pub draws: u16, pub covered: u16 }
pub enum Omission { Unit(UnitId, RefusalRef), Row(RowId, RefusalRef) }
pub struct ObjectiveBreakdown { pub total: Money, pub by_unit: Digest32, pub by_r: Digest32, pub slack: Money }
pub enum BoundMethod { ExactEnumeration, RationalDualCheck { matrix: Digest32, proof: Digest32 }, // production
    LagrangianTiles { tiles: u32, multipliers: Digest32 }, // > 250 units, or after KILL-SCHED-SOLVE
    Separable { certificate: Digest32 } } // G-SEP-1 SeparabilityCertificate digest (ADR-SCHED-01)
pub struct MilpCapPolicy { pub blocks: u16, pub nodes: u32, pub lp_iters: u32, pub disposition: Option<GateRecordId> }
pub struct SolverReceipt { pub backend: Backend, pub pin: PinRef, pub status: SolverStatus, pub nodes: u64,
    pub policy: MilpCapPolicy, pub wall_ms: Option<u64>, pub peak_bytes: Option<u64> } // S1 attaches OS metrics
pub struct PlanRef { pub policy: PolicyDigest, pub selection: Vec<(UnitId, UnitColumnRef)> } // FMT-PLANCERT-1/plan
pub struct RowCheckReceipt { pub plan: PolicyDigest, pub plan_ref: Digest32, pub problem: Digest32, pub rows: u32,
    pub violated: Vec<(RowId, RealizationIdx, ForestTime)>, pub checker: Digest32 } // plan = PlanRef.policy
pub struct SustainedYieldClaim { pub problem: Digest32, pub product: Option<ProductClass>, pub lo: ExactQty,
    pub hi: ExactQty, pub plan: PolicyDigest, pub checked_rows: Digest32, pub upper_proof: Digest32 }
```

- **Persisted.** `ScheduleProblem`, `PlanCertificate` and `RowCheckReceipt` (FMT-PLANCERT-1), append-only. A
  change in Landbase, evidence cut, rule edition, quote snapshot or reservation snapshot supersedes the
  certificate and stales its descendants (ADR-DEC-01).
- **Plan reference (B3D-WP-11a-15).** A schedule plan is a `PlanRef`: one `UnitColumnRef` for each unit of the
  problem, in UnitId order, and the `PolicyDigest` the selection compiles to. Its digest, derive_key
  `FMT-PLANCERT-1/plan` over its P-8 bytes, is what `schedule check --plan` and `schedule certify --plan` name.
  The S1 schedule verb driver (BD-364) compiles the selection into a FMT-POLICY-1 `PolicyArtifact` that passes
  `gym policy check`, stores it in CAS and appends the `PlanRef` to CELL-PLAN; that record binds selection to
  policy. The driver recompiles before each check or certify, and a different policy digest refuses 218. The K3
  checker reads the selection alone, never the artifact: a missing, repeated or unoffered column refuses 218.
  Its `RowCheckReceipt` binds both digests: `plan` (the policy) and `plan_ref`.
- **Caller inputs.** §20 builds `ObjectiveSpec` and `ContrastEvaluator<Money>`. §26 maps quote cards to
  `QuoteHorizon` preserving `until` and builds the §14.7 `VoiProblem`. Certify's caller passes `forecast_error`:
  the §14.8 GATE-GROW-HOLDOUT-01 claim for the belief's growth model (FS-2: GATE-GROW-FS2-HOLDOUT-01's). It is a
  citation, never a G-WORLD join, so a Sim certificate may cite that Real public-tenant claim (B3D-LEAD-22b).
- **Research columns (§5.3 program H, `BD-643`).** An `experimental/` caller may offer a unit treated and untreated
  `UnitColumn`s on one `RegimeId`, told apart by `policy` digest (keyed by the `FuelTreatmentSpec`); §16 treats them
  as any two columns of the unit and adds no row kind.
- **Contract quotas (§17.3).** K3 `fforest-schedule::quota_adapter` (§31.5 K3 → K2 `contracts`/`woodflow`, never
  K2 → K3) projects each committed `SaleContract` `Quota` into one `SharedRow::ContractQuota` plus its
  `QuotaBinding` (`resource → (contract, outlet, product)`), keyed by `RowId`. In every draw the checker sums
  matching accepted flow within the inclusive `period` on the signed `basis` and requires both bounds (148 on any
  single-draw under/over). `PlanCertificate.shadow` reports available duals as `(RowId, BoundSide, Money)`.
- **Steep-ground operability (§13.9 OPEN-LB-3, §17.5).** Every harvesting `UnitColumn` has `system: Some(..)`, checked
  against `ScheduleProblem.operability`: `Ground` (`≤ 350`‰) admits all five `SystemKind`s; `GroundSteep` (`350–500`‰)
  admits `Cable`/`Tethered`, or ground systems (`FellerBuncherSkidder`, `HarvesterForwarder`, `InWoodsChipping`) only
  inside `card.domain` slope bounds (else FFOREST-REF-210, edge `domain.slope`); `CableCandidate` (`500–700`‰) admits
  `Cable` and `Tethered` only within `card.domain` (ground systems refuse `210` `domain.slope`; a missing
  edition-required 10 m subgrid refuses `138`); `Unknown` (`> 700`‰ or missing/unapproved terrain) blocks: `136` for
  the latter, `210` above the cable card ceiling.
- **FS-2 synthetic editions (§16.9 OPEN-SCHED-4, §33.8 `BD-472`).** Both MVC-1 FS-2 baskets run under declared
  synthetic `RuleEditionId`s labelled `Assumed` (Sim only, zero statutory compliance claim;
  `corner_contact = true`, 10 m subgrid required on `CableCandidate`, inferred loss → `136` INV-LB-10):
  - `Analog-ORCoast` (`EPSG:26910`): `fs2-or-coast-assumed-v1`, `MaxOpening.limit = 120 ac`,
    `window_y = 4` y, `gap_mm = 91_440` (`300 ft`), counted `OpeningKind`s =
    `{VerifiedClearcut, VerifiedSalvage}` (harvest-only; `VerifiedPartialCut` and `NaturalDisturbance`
    excluded from the clearcut cap).
  - `Analog-BCCrown` (`EPSG:3005`): `fs2-bc-crown-assumed-v1`, `MaxOpening.limit = 40 ha`
    (`98.84 ac`), `window_y = 7` y, `gap_mm = 100_000` (`100 m`), counted `OpeningKind`s =
    `{VerifiedClearcut, VerifiedSalvage, NaturalDisturbance}`.
- **MVC-0 wedge synthetic edition (OPEN-SCHED-4, OPEN-LB-7).** `Analog-SabinePine-01` (`EPSG:5070`) compiles and
  runs under `wedge-txla-assumed-v1`, `Assumed`, Sim only, zero statutory compliance claim: `corner_contact = true`,
  `gap_mm = 91_440`, counted `OpeningKind`s = `{VerifiedClearcut, VerifiedSalvage}`, `MaxOpening.limit = 120 ac`,
  `window_y = 4` y, fragmented-unit bound 50 (INV-LB-3). Its topology part is an FMT-LBSRC-1 `[[edition]]` row
  (§13.7); `MaxOpening.limit` and `window_y` are the §16 `SharedRow::MaxOpening` row with the same `edition`.
- **Green-up windows (ADR-SCHED-02).** Green-up and maximum-opening rows carry their edition's `WindowEnd`: an
  opening is open on [cut, cut + window_y) when the end is Exclusive, and on [cut, cut + window_y] when Inclusive.
  A green-up pair is breached when open intervals of its two units overlap in one draw. All three synthetic
  editions declare Exclusive. A real edition states its own end (OPEN-SCHED-4); there is no code default.
- **Sustained yield (§25.3).** Over the frozen slate, maximize h ≥ 0 with one nonanticipative policy, all hard rows,
  and Σ_u H[u,t,r] ≥ h every complete forest year t and draw r. H counts merchantable harvested product, excludes
  waste, and uses one pinned quantity basis for the selected product or all. At H, every r retains at least its
  opening merchantable inventory on the same land and volume basis; acquisition cannot replenish it.
  U₀ = min_{t,r} Σ_u max_k H[u,k,t,r] is a verified slate upper bound ignoring couplings. A checked feasible policy
  supplies L; a checked infeasibility proof may lower U. If h = 0 is proven infeasible return 148. If no lower
  witness exists return 149; an undecided probe cannot change either endpoint. Exact lane: 20 bisection probes on
  [0, U₀] after checking h = 0. Budgeted lane reports the certified interval and scope at the cap. This is capacity
  for the named horizon and slate; per-draw harvest of the witness may be reported separately without probability
  labels when OPEN-SCHED-2 holds.

### 16.5 Invariants and guards

- **INV-SCHED-1 Checker authority.** Feasibility comes only from the row checker over immutable original rows,
  never from solver status.
- **INV-SCHED-2 Bound scope.** No optimality label without a verified bound, and the label names its scope
  (full relaxation or restricted slate) and its `BoundMethod`. A Lagrangian bound is verified only under the
  §16.8 rule.
- **INV-SCHED-3 Hard legal rows.** Legal rows carry no penalty or slack (INV-P6; G-OBL-3). Only declared cash targets
  may carry priced, disclosed slack.
- **INV-SCHED-4 Unknown blocks.** INV-LB-7 holds for every row that reads
  topology, opening history or terrain.
- **INV-SCHED-5 Nonanticipativity.** At each decision time group draws by visible observations, their availability
  and prior actions. Compare canonical actions including no-op across each group (154). Never group by future
  observations or hidden scenario identity. Unit columns encode this invariant before combination.
- **INV-SCHED-6 One index.** Join growth, prices and hazards on `(RealizationSetId, r)`, with frozen mapping (§21).
- **INV-SCHED-7 Separability.** ADR-SCHED-01 and INV-SCHED-8 give G-SEP-1 (§17.10). Certify only over the frozen
  available columns and a verified per-unit optimum/dominance witness. With no shared-row checker before M2, G-SEP-1
  returns only `not_certified` at M1 (`BD-197`); `BD-354` tests the tight-but-feasible pass at M2.
- **INV-SCHED-8 Every-draw rows.** Apply all hard rows at each draw and relevant time (148 for a breach). Capacity
  is the sum of unit resource use in the row window and basis; even-flow is harvested quantity in that period within
  its band. Cash slack must be declared. Unknown inputs use the originating refusal.
- **INV-SCHED-9 Unit columns.** Synchronize the selected operations at each common lawful window, preserving every
  final cut and regeneration; if none, refuse 140. Open only the cut footprint, excluding retention.
- **G-BOUND.** Before render, a certificate with `BoundReceipt::Absent` shows "heuristic, unbounded" with its
  reason, never a gap. A `LagrangianTiles` bound renders as Verified only under §16.8's rule;
  otherwise the receipt is `Absent`.

### 16.6 Refusals (FFOREST-REF-148…156, 719)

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
- **FFOREST-REF-719** ProbabilityWithoutJointLaw (exit 3). A strategic-tier ExpectedOverR or Cvar objective with no
  registered joint law (OPEN-SCHED-2) → set `objective.rule = MaxRegret`, which reports max regret and flips.
  The code sits in P3A's 700–799 block because 130–159 is full.

### 16.7 Verbs and agent ergonomics

- **`fforest schedule propose`** (M2).
  `--problem <p.toml> --method separable|exact|decomposed --time-cap 120s --mem-cap 2GiB` plus §29 async job flags →
  candidate `PlanRef` digest plus draft PlanCertificate.
- **`fforest schedule check`** (M2). `--plan <plan-ref> --rows all|greenup|opening|capacity` → scoped row
  receipt; exit 0, or 3 with FFOREST-REF-148 on breached rows.
- **`fforest schedule certify`** (M2). `--plan <plan-ref>` → PlanCertificate. Require an all-row receipt for the same
  problem, plan and checker digests (155); superseded input gives 151.
- **`fforest schedule explain`** (M2). `<certificate>` → binding rows, flips, omissions, recourse, refusals.
- **`fforest schedule diff`** (M2). `<cert-a> <cert-b>` → changed units, rows and objective terms.
- **`fforest schedule yield`** (M2). `--problem <p.toml> --product <p>|all` plus §29 async job flags →
  `SustainedYieldClaim` (GATE-SCHED-YIELD-01). Emit basis, period and witness digests. A cap with no verified lower
  witness returns 149 and the unresolved probe; a verified empty feasible set returns 148 with its proof.

- **What the agent sees.** `certificate`, `feasible`, `bound{verified|absent}`, `gap`, `binding_rows`,
  `separability`, `blocked_units` and `next_actions`, as in §13.7's U-114 example.
- **May.** Propose, check, certify and explain in Sim, Replay and Shadow; offer certified plans as DecisionCard
  alternatives (§26).
- **May not.** Claim optimality without a bound; soften legal rows; change scenario families after ranking; link
  HiGHS at runtime; release any effect. A PlanCertificate carries no authority (§28).

### 16.8 Gates and kills

- **GATE-SCHED-CHECK-01 (Known answer, M2).** It covers B4-CHECK families 1–2 (§17 covers families 3–5,
  GATE-WOOD-01).
  - 60 tiny instances: 30 regeneration and regime-transition cases, including a second final cut on the same land, and
    30 green-up and maximum-opening cases (GATE-LB-04's FS-01 opening fixtures, with the external opening off-property
    and the inferred one an `LcmsFastLossInferred` opening under a harvest-only edition, which must block the unit;
    INV-LB-10). Each is compared with exact polygon-union connected components, independent exact enumeration and one
    hand-authored disposition per rule family; a planted whole-stand adjacency foil must fail the split-retention and
    narrow-connector fixtures.
  - 60 planted violations, one per instance, each returning FFOREST-REF-148.
  - 24 separability instances: 12 feasible independent winners (include tight-but-feasible), 12 violating green-up or
    opening (escalate); plus 6 max-regret (3 dominant, 3 void) and 6 legal-on-average draw breaches (148).
  - PASS: 60/60 dispositions, objective within one settlement tick, all 60 planted violations refused (148), 30/30
    separability labels and 6/6 draw refusals correct. Run the tile checker on the same frozen rows and show all
    bound/enumeration comparisons. The 4.9% Clopper–Pearson figure assumes iid cases; this suite is curated.
- **GATE-SCHED-YIELD-01** (Known answer; M2). Enumerate six two-column menus over two years (one draw unless shown);
  yields in comparable t/yr. First/second columns: (0, 0)/(4, 4) → 4; (7, 9)/(10, 10) with hard row blocking second →
  7; ((2, 5), (5, 2))/((9, 9), (9, 9)) with second reading future information → 2; (0, 0)/(4, 4) with second
  depleting terminal inventory → 0; both barred at h = 0 → 148; (6, 6)/(8, 8) both lawful → 8 (DERIVATION,
  `r4_p3a_checks.py`). In each feasible case require a checked lo, verified hi and h* ∈ [lo, hi] with
  hi − lo ≤ 2⁻²⁰·U₀; 6/6 dispositions.
- **KILL-SCHED-CHECK.** Any false feasibility in a rule family blocks executable certificates for it. That
  family returns checked replay or refusal only.
- **GATE-SCHED-SOLVE-01 (Performance, M2, months 9–12).** 12 wedge instances ≤ 250 blocks (4 spatial ×
  3 capacity), pre-registered formulation (cliques for all-incompatible sets, connected-component cuts for max
  opening, pilot root gap), ADR-SCHED-03 limits. First probe: pinned fsci `milp` on one 250-block adjacency fixture vs
  HiGHS (HEAD runs lab-lane only for upstream record). PASS: 12/12 explicit receipts; ≥ 11/12 checked incumbents with
  (U − L)/max($1, |L|) ≤ 5% (rational-dual U); HiGHS lab agreement on all 12. Basis ≤ 0.123 GiB at 8 rows/pair; 1/12
  gives 33.9% iid bound (capability demo, not a rate claim).
- **KILL-SCHED-SOLVE.** Fires if pinned fsci `milp` misses ≤ 5% gap in 120 s / 2 GiB on the 250-block fixture or
  SOLVE-01 fails. *Fallback:* cap fsci MILP at ≤ 50 blocks for unit/oracle checks until UA-FSCI-1 ships; scheduling
  uses ADR-SCHED-01 heuristics plus checker (smaller slices, rolling horizon, enumerated policies with absent-bound
  receipts); kernels and certificates unchanged.
  - **Tile-Lagrangian bound (§16.3).** Assign each eligible unit to the `TileId` of its lowest covered `CellId`.
    Within each `TileId`, BFS from the lowest unassigned `UnitId`, neighbors in `UnitId` order; split on cap and
    restart disconnected components in `UnitId` order. Cap 250; after KILL-SCHED-SOLVE cap 50 for enumerated or fsci
    tiles, or use `RationalDualCheck` for larger tiles without a MILP. GATE-SCHED-CHECK-01 uses `test_tile_cap = 3`.
    For every row crossing tiles, use λ ≥ 0 on ≤ rows, negate ≥ rows, λ free on equalities. The remaining relaxation
    decomposes, so verify U = Σ U_c(λ) + λᵀb with local objective c_c − A_cᵀλ in exact rationals (λ may come from any
    method). Pin the row matrix, multipliers and local proof digests; a missing U_c gives `TileUnbounded`
    (INV-SCHED-2). Verify U ≥ exact optimum on every enumerable CHECK-01 fixture before first release.
  - **Repair.** Starting from the tile choices, rank each unit's lawful columns by objective and spec id, hold last.
    Inspect violated rows in (RowId, draw, time) order. For the first repairable row, advance an incident unit to a
    later column that reduces its violation, by least objective loss per unit of reduction, ties by `UnitId` then
    column id. Recheck all rows after each move. Within Σ columns moves, return checked L or 148 with remaining
    breaches and no gap. CHECK-01 includes a within-tile breach, blocked hold and partition replay.
- **BET-SCHED-1 (M2).** On wedge instances, the independent ranking passes the shared-row checker in ≥ 80% of
  plan-years [TARGET]. *Falsifier:* < 50%. *Consequence:* the wedge default becomes the exact small model.
- **Recourse and slate gates** are §26's GATE-DEC-01 and GATE-DEC-02. They run on PolicyArtifacts and
  PlanCertificates from this section.

### 16.9 OPEN

- **OPEN-SCHED-1** (Owner with §30; M2). Keep `fsci-opt =0.5.1` with a forestry-owned bound, or move to a tag
  containing `66d59a2ee`; SOLVE-01 sets the scale. *Default:* `=0.5.1`, own bound, ADR-SCHED-03 caps. Lab maintainer
  pins the HiGHS 1.12.0 executable hash by the M2 D-11 probe; without the pin or the FMT-ORACLE-1 capture, the probe
  stays Pending.
- **OPEN-SCHED-2** (Gym maintainer with §21; M2). Registered joint law for strategic-tier scenario weights. *Default:*
  No probabilities; max regret and scenario flips only.
- **OPEN-SCHED-3** (Schedule maintainer; M3). Measured need for Model II (column count or memory). *Default:* Model I;
  Model II only after > 10⁵ columns or a memory-cap breach is measured.
- **OPEN-SCHED-4** (Owner with §23; M1; FS-2 M3). Green-up and maximum-opening rule editions for TX/LA and FS-2 OR/BC
  (state/provincial rules, certification standards) [U]. *Default:* No compliance claim; Sim uses declared synthetic
  editions labelled Assumed (the FS-2 pair and the MVC-0 wedge edition, all pinned in §16.4).

### 16.10 What it does not claim

- No optimality beyond the scope of a verified bound; a restricted-slate bound is not a full-relaxation bound.
- No joint optimality where INV-SCHED-7 voids separability.
- No calibration of growth or prices, and no rights or release authority.
- No legal compliance (INV-P6; §15.10).

```PART-REGISTERS
# P3A refusal codes: FFOREST-REF-130…159 (inside the spine §S10 100–199 block; P3B holds 160…199) and 700…718.
# Retired: 133, 137, 707, 713; their triggers are cited from P2 §9.5 and P5B §33.6.
ADR-LB-01 | 30 m default analysis index, exact face coverage, per-process refinement + ResolutionCertificate | 13.3
ADR-LB-02 | Geometry compiled once per vintage in the ingest closure; kernels coordinate-free | 13.3
ADR-LB-03 | Two producers (fforest-geo, external oracle) emit one artifact type | 13.3
ADR-LB-04 | Contract: terrain, vector site inputs, topology, bearings, typed openings, market attach, routes | 13.3
ADR-LB-05 | Amendments compile to a new LandbaseId; never edited in place | 13.3
ADR-LB-06 | Own minimal GeoTIFF/COG reader by default | 13.3
FMT-CRS-1 | CRS and coordinate-operation registry (`registries/crs.toml`) copied from a pinned EPSG dataset | 13.4
FMT-LB-1 | Landbase table byte layout with BLAKE3 root | 13.4
FMT-LBSRC-1 | Landbase compile sources manifest (§30.6 TOML): grid, tolerances, sources, editions, market nodes | 13.7
FMT-LBAMEND-1 | Ordered AmendOp list (§30.6 TOML) whose P-8 JSON body is hashed | 13.7
INV-LB-1 | CoverageAtoms (largest-remainder cm²) sum to cell area; layer union = cell minus empty-slot area | 13.5
INV-LB-2 | area_gis and area_legal never merged | 13.5
INV-LB-3 | Harvest units are stand unions; fragmented-unit flag | 13.5
INV-LB-4 | FuzzedPoint never joined below its radius | 13.5
INV-LB-5 | Only fforest-ingest parses geometry | 13.5
INV-LB-6 | No coordinates outside the manifest | 13.5
INV-LB-7 | Unknown terrain, openings or topology block, never default | 13.5
INV-LB-8 | Oracle-lane Landbases stay Transferred: rehearsal, never area certification | 13.5
INV-LB-9 | LandbaseId is part of every seed, cut and certificate | 13.5
INV-LB-10 | Inferred openings stay inferred; external openings carry no identity | 13.5
FFOREST-REF-130 | LandbaseNotConserved (exit 8) | 13.6
FFOREST-REF-131 | InvalidGeometry (exit 3) | 13.6
FFOREST-REF-132 | UnregisteredCrs (exit 3) | 13.6
FFOREST-REF-133 | Retired: SupportFinerThanFuzz → P2 REF-120 (exit 3) or P5B REF-252 (exit 7) | 13.6
FFOREST-REF-134 | AreaClassMerge (exit 3) | 13.6
FFOREST-REF-135 | AmendmentBaseStale (exit 6) | 13.6
FFOREST-REF-136 | TopologyUnknown (exit 3) | 13.6
FFOREST-REF-137 | Retired: TransferredNotCertifiable → P5B FFOREST-REF-259 (exit 8) | 13.6
FFOREST-REF-138 | TerrainSubgridMissing (exit 3) | 13.6
FFOREST-REF-157 | VerticalReferenceMismatch (exit 3) | 13.6
FFOREST-REF-158 | UnsupportedSourceEncoding (exit 3) | 13.6
FFOREST-REF-159 | ProducerFrozen (exit 3) | 13.6
GATE-GEO-01 | Coverage conservation known answers, M1, grace to month 9 | 13.8
GATE-GEO-02 | CRS parity ≤ 1 mm against a lab-lane oracle, M1, grace to month 9 | 13.8
GATE-GEO-03 | Per-stand area parity ≤ 1e-6 against oracle Landbase by month 9 | 13.8
GATE-LB-04 | Terrain, bearings and opening fixtures by month 9 | 13.8
KILL-GEO-1 | Any of GEO-01…03/LB-04 unpassed at month 9 → oracle lane only, no area certification | 13.8
BET-LB-1 | Compile-once Landbase suffices: FS-1 M2 decision, FS-2 M3 trial | 13.8
OPEN-GEO-TIFF | Admit tiff crate inside ingest only; default own reader; owned here, P5A cites; M0 week 4 | 13.9
OPEN-LB-1 | Suite geospatial crate; default local and extraction-ready | 13.9
OPEN-LB-2 | In-graph LAZ; default oracle lane | 13.9
OPEN-LB-3 | Terrain-class thresholds; default Unknown and blocked | 13.9
OPEN-LB-4 | Opening history before 1984; default unknown and blocking | 13.9
OPEN-LB-5 | Off-property route classes; default distance only, Transferred | 13.9
OPEN-LB-6 | ECOMAP subsection → FVS-SN eco-unit crosswalk; default Sim Assumed, real stands unknown | 13.9
OPEN-LB-7 | Off-property opening band and counted opening kinds per edition; default all kinds counted | 13.9
ADR-GROW-01 | State = ledger + BeliefSpec + regenerable tree-list projections in a world CSR slab | 14.3
ADR-GROW-02 | Growth family of 14 mechanism-flux axes with CoherenceBundle, FormLineage and DataLineage | 14.3
ADR-GROW-03 | W = 64 shared world draws; R_s = 1 at world scale; ≤ 10 QMC axes | 14.3
ADR-GROW-04 | Decisions consume certified paired contrasts (four conditions) | 14.3
ADR-GROW-05 | One observation-operator code path over two independently declared law specs (M20) | 14.3
ADR-GROW-06 | Crate home: fforest-growth modules; inventory → fforest-belief at M2 | 14.3
ADR-GROW-07 | Response before mortality; annual PartialCycleLaw (compounded survival; DG and HTG × Δt/5) | 14.3
ADR-GROW-08 | Biological-capital roll-forward at every commit | 14.3
ADR-GROW-09 | ESS is diagnostic; preference needs held-out CRPS/MAE skill | 14.3
ADR-GROW-10 | Register FIA forecasts before release; resolve on measured attributes against pinned snapshots | 14.3
ADR-GROW-11 | M-FVS-SN lifted whole, primary; FVS a subprocess Oracle; DBH/BA/SDI ceilings, release limits | 14.3
ADR-GROW-12 | Tree records in one CSR WorldTreeSlab per world; 27 B/record; canonical order | 14.3
ADR-GROW-13 | fforest-growth is physical; value enters via a caller-supplied ContrastEvaluator<V> | 14.3
FMT-BELIEF-1 | Persisted belief, family, card, update and roll-forward records | 14.4
FMT-MEAS-1 | `registries/measurements.toml` observation-operator error models and costs (P-8 `derive_key`) | 14.4
FMT-MEASCARD-1 | `registries/measurement_protocols.toml` WP-19 protocol cards (rights over FMT-MEAS-1 rows) | 14.4
FMT-BCCORPUS-1 | `BcPlotPairCorpus`, `BcHoldoutManifest`: OGL-BC 1.3 m plot pairs (P-8 `derive_key`, unpooled) | 14.4
FMT-FIAPAIR-1 | `FiaPairCorpus` and `FiaHoldoutManifest` P-8 JSON, ingest → main (INV-SUB-1) | 14.4
FMT-FITREC-1 | `FitReceipt`: a fitted card's fit receipt and calibration record (P-8 `derive_key`) | 14.4
INV-GROW-1 | Tree lists regenerate bit-for-bit (P2 §12.4, lift::det); never authority (= INV-B2-1) | 14.5
INV-GROW-2 | Every step emits a StepWitness within 1e-6 (= INV-B2-2) | 14.5
INV-GROW-3 | Paired contrasts join on r (= INV-B2-3) | 14.5
INV-GROW-4 | No draw outside a validity box (ceilings, release limits); no extrapolation (= INV-B2-4) | 14.5
INV-GROW-5 | ≥ 2 form lineages per mechanism axis inside H_cal (= INV-B2-5, amended) | 14.5
INV-GROW-6 | Disaggregated cards reproduce stand response (= INV-B2-6) | 14.5
INV-GROW-7 | Shared operator code over ObservationLawPair (matched SBC / mismatched stress) | 14.5
INV-GROW-8 | FIA covariates coarser than the fuzz radius (= INV-B2-8) | 14.5
INV-GROW-9 | No unlabelled board feet (= INV-B2-9) | 14.5
INV-GROW-10 | Mechanism axes derived from flux decomposition (= INV-B2-10) | 14.5
INV-GROW-11 | Response-before-mortality order recorded (= INV-B2-11) | 14.5
INV-GROW-12 | FVS never in a Cargo graph; fixtures never regenerated (= INV-B2-12) | 14.5
INV-GROW-13 | Roll-forward identity exact at every commit | 14.5
INV-GROW-14 | No preferred family without both skill bounds | 14.5
INV-GROW-15 | ≤ 10 QMC axes per BeliefSpec; rest on keyed Philox | 14.5
INV-GROW-16 | fforest-growth names no price, LEV or carbon protocol; no edge to market or carbon | 14.5
INV-GROW-17 | WorldTreeSlab keeps canonical (r, j, stand, rec_id) order after every rebuild | 14.5
INV-GROW-18 | Production growth fits keep nonpositive increments via LatentEndpointEiv and bind GrowthEstimand | 14.5
G-LINEAGE | Form- and data-lineage rendering rule, flags and data_overlap | 14.5
G-HCAL | Beyond H_cal claims carry NotCalibratable | 14.5
G-VBOX | Out-of-box stand-years reported separately, excluded from qualification | 14.5
FFOREST-REF-700 | NoClaimInDomain (exit 3) | 14.6
FFOREST-REF-701 | GrowthStepResidual (exit 8) | 14.6
FFOREST-REF-702 | PartialCycleUnsupported (exit 3) | 14.6
FFOREST-REF-703 | UnpairedContrast (exit 3) | 14.6
FFOREST-REF-704 | NonIdentifiable, names the separating measurement (exit 3) | 14.6
FFOREST-REF-705 | UnlabelledBoardFeet (exit 3) | 14.6
FFOREST-REF-706 | ProjectionIsNotEvidence (exit 3) | 14.6
FFOREST-REF-707 | Retired: EvalidMix → P5B FFOREST-REF-257 (exit 3) | 14.6
FFOREST-REF-708 | MechanismAxesDeclared (exit 3) | 14.6
FFOREST-REF-709 | OracleOutputAsEvidence (exit 3) | 14.6
FFOREST-REF-710 | DisaggregationMismatch (exit 8) | 14.6
FFOREST-REF-711 | RollForwardResidual (exit 3) | 14.6
FFOREST-REF-712 | PreferredFamilyUnsupported (exit 3) | 14.6
FFOREST-REF-713 | Retired: SnapshotUnpinned → P5B FFOREST-REF-258 (exit 6) | 14.6
FFOREST-REF-714 | VoiObservationModelMissing (exit 3) | 14.6
FFOREST-REF-715 | QmcDimensionExceeded (exit 3) | 14.6
FFOREST-REF-716 | UnqualifiedRegionOrSpecies (exit 3) | 14.6
FFOREST-REF-717 | HoldoutLineageInTraining (exit 3) | 14.6
FFOREST-REF-718 | BeliefScaleUnsupported (exit 3) | 14.6
GATE-GROW-ORACLE-01 | M-FVS-SN parity incl. DGCONS, regent.f and the annual law; ceiling fixture out of box, M0 | 14.8
GATE-GROW-RECOVER-01 | Parameter recovery ≥ 90/100 inside the joint χ²_k 2-SE region, M0 | 14.8
GATE-GROW-SBC-01 | Simulation-based calibration of assimilation, M0 | 14.8
GATE-GROW-COST-01a | Kernel terms: c_rec ≤ 100 ns, c_buck ≤ 2 µs, t_table ≤ 4.68 s, ≤ 32 B; slice ≤ 120 s, M0 | 14.8
GATE-GROW-COST-01b | Single-stand study ≤ 1 s; actor rollout ≤ 10 s on 36 cores, M1 | 14.8
GATE-GROW-HOLDOUT-01 | Lag-aware FIA coverage band, stratified by Daymet P − PET weather epochs, M1 | 14.8
GATE-GROW-SKILL-01 | Held-out CRPS/MAE skill vs null and inflated single, M1 | 14.8
GATE-GROW-FAMILY-01 | Retired: ESS/N gate, unpassable at N = 2; replaced by GATE-GROW-SKILL-01 | 14.8
GATE-GROW-FIAEST-01 | FIA estimation parity with EVALIDator on 16 totals and SEs; 4 planted cases, M1 | 14.8
GATE-GROW-NULL-01 | MAE reduction vs null > 10% with named LIMBO, M1 | 14.8
GATE-GROW-RECON-01 | Cruise, growth and conversion-bias identifiability probes, M1 | 14.8
GATE-GROW-ROLL-01 | Roll-forward identity and planted unbooked flows, M1 | 14.8
GATE-GROW-CONTRAST-01 | Stratified certified-sign share ≥ 0.88, M2 | 14.8
GATE-GROW-VOI-01 | VoiEstimate within 2.576·SE of exact EVSI in ≥ 97/100 menus; EVPI, 714, weight-free, ESS, M2 | 14.8
GATE-GROW-FS2-ORACLE-01 | M-FVS-PN/WC & M-ORG parity (40 PNW stands); unqualified taxon → 716, M3 | 14.8
GATE-GROW-FS2-HOLDOUT-01 | Separate OR/WA (M-FIA-West) & BC (M-FIA-BC) held-out coverage and paired skill, M3 | 14.8
KILL-GROW-LIFT | Two pinned parity failures or no admitted lift at M0 → M-FIA primary, gated surrogate only | 14.8
KILL-GROW-COST | Record M0 kernel overrun; apply §14.8 compression triggers at M1/M2 (> 27.23 core-h) | 14.8
KILL-GROW-FAMILY | No skill win over inflated single → one member per axis | 14.8
KILL-FF-GROWTH | NULL-01 KILL or failed LIMBO retry → empirical yield-table family | 14.8
KILL-GROW-CONTRAST | CONTRAST-01 < 0.75 → flip-margin decision support | 14.8
BET-GROW-1 | M-FVS-SN parity, M0 | 14.8
BET-GROW-2 | Moved: stated as BET-REG-1 | 14.8
BET-GROW-3 | A preferred-family claim on an untreated axis, M1 | 14.8
BET-GROW-4 | Reconciliation recovers or refuses correctly, M1 | 14.8
BET-GROW-5 | ≥ 88% of stand types certified, M2 | 14.8
BET-GROW-6 | WP-17 FS-2 western/BC biology + additive schema evolution & immutable FS-1 replay, M3 | 14.8
OPEN-GROW-1 | FS-1 response. Default Assumed in Sim (ADR-REG-04), Indeterminate contrasts, detector on (M0) | 14.9
OPEN-GROW-2 | FS-2 fertilization. Default Indeterminate pending a coastal Douglas-fir response card (M3) | 14.9
OPEN-GROW-3 | Climate response. Default stress and flip margin only, no level past H_cal (M3) | 14.9
OPEN-GROW-4 | Swapped private FIA plots. Default county covariates only (M1) | 14.9
OPEN-GROW-5 | FVS-SN log rule. Default refuse unlabelled BdFt (M0) | 14.9
OPEN-GROW-6 | BC data. Default Derived VRI prior, OGL-BC fit, TIPSY/VDYP Oracle-only (M3) | 14.9
OPEN-GROW-7 | EnSRF analogue. Default particle reweighting only (M2) | 14.9
OPEN-GROW-8 | Within-stand structure. Default Landbase sub-units, no distance model (M3) | 14.9
OPEN-GROW-9 | Lidar tree detection. Default area-based QL2 only (M3) | 14.9
OPEN-GROW-10 | Book inventory. Default Projected P50, prospective corrections, disclose only if calibrated (M4) | 14.9
OPEN-GROW-11 | Annual law. Default ADR-GROW-07 compounded survival, Δt/5 growth, sensitivity flag (M1) | 14.9
OPEN-GROW-12 | Pilot σ for NULL-01/SKILL-01. Default assume 0.4 (M0) | 14.9
OPEN-GROW-13 | FVS source clearance. Default external Oracle only, no third-party lift or binary export (M0) | 14.9
OPEN-GROW-14 | Closed: HOLDOUT-01 default fixed to Daymet county P − PET, split at pair median | 14.9
OPEN-GROW-15 | RECON-01 probe 3. Default 704 only, scale tickets leave conversion unchanged (M1) | 14.9
OPEN-GROW-16 | Slab footprint. Default 32 B target and 27 B derivation until measured (M0 COST-01a) | 14.9
OPEN-GROW-17 | M-FVS-SN limits. Default training-cut p99 ceilings and observed ΔBA/ΔPBAL pairs (M0 mo 2) | 14.9
ADR-REG-01 | Regime = compiled contingent prescription in the policy IR | 15.3
ADR-REG-02 | Legality before economics; obligations as constraints | 15.3
ADR-REG-03 | Regimes compared by paired contrasts and flip thresholds; cash via ContrastEvaluator<Money> | 15.3
ADR-REG-04 | Treatment effects only through response cards; Elicited only by a named human (FMT-ELICIT-1) | 15.3
ADR-REG-05 | Lawful hold/defer or mandatory action and waste arcs present; debited yields | 15.3
ADR-REG-06 | Value algebra in §20; carry and thins always stated (KA-1a, KA-1b values in §15.1) | 15.3
ADR-REG-07 | Regime search: legal first, paired successive halving, frozen winner holdout, near ties to §16 | 15.3
FMT-REGIME-1 | Persisted RegimeSpec, RegimeColumn digests, LegalityReceipt | 15.4
FMT-ELICIT-1 | ElicitationRecord: protocol, elicitor, experts' 5th–95th intervals; band = their hull | 15.4
INV-REG-1 | Legality receipt precedes any cash line | 15.5
INV-REG-2 | Triggers read actor-accessible observations only | 15.5
INV-REG-3 | Applicable hold/defer or mandatory action and waste policy present | 15.5
INV-REG-4 | Yields come from the kernel after removals | 15.5
INV-REG-5 | No silent zero for a treatment without a card | 15.5
INV-REG-6 | Regime obligations are constraints | 15.5
INV-REG-7 | Comparisons inherit contrast certification | 15.5
INV-REG-8 | Observed triggers read simulated observations, with their cost | 15.5
FFOREST-REF-139 | GrammarTooLarge (exit 2) | 15.6
FFOREST-REF-140 | IllegalActionSequence (exit 3) | 15.6
FFOREST-REF-141 | RegenerationOmitted (exit 3) | 15.6
FFOREST-REF-142 | TriggerUnobservable (exit 3) | 15.6
FFOREST-REF-143 | NoResponseCard (exit 3) | 15.6
FFOREST-REF-144 | MissingHoldColumn (exit 3) | 15.6
FFOREST-REF-145 | UndebitedYield (exit 3) | 15.6
FFOREST-REF-146 | RuleEditionUnknown (exit 3) | 15.6
FFOREST-REF-147 | CarryUnstated (exit 2) | 15.6
GATE-REG-KA-01 | §15.1 known answers in exact rationals: T* = 28 on the stumpage table, LEVs, thresholds, M1 | 15.8
GATE-REG-SEARCH-01 | Regime search: T* on the table, holdout de-biasing, near ties, 143/139 counts, M1 | 15.8
GATE-REG-LEGAL-01 | 60 hand-authored legality dispositions, M1 | 15.8
KILL-REG-LEGAL | Misdisposition → compiler off for that family | 15.8
BET-REG-1 | ≥ 3 of 5 FS-1 treatments sourced by month 3 | 15.8
OPEN-REG-1 | Genetic gain. Default Assumed in Sim (ADR-REG-04) and Indeterminate dependent contrasts (M1) | 15.9
OPEN-REG-2 | Uneven-aged/natural regeneration. Default 700 until an in-domain member exists (M3) | 15.9
OPEN-REG-3 | Regeneration rules. Default strictest declared window or 146 if jurisdiction unknown (M3) | 15.9
ADR-SCHED-01 | Certified default: independent ranking plus shared-row checker; separable objectives only | 16.3
ADR-SCHED-02 | Model I with hard legal rows; opening components incl. external and typed openings | 16.3
ADR-SCHED-03 | fsci-opt =0.5.1 small only; own rational dual bound; HiGHS oracle; Lagrangian after kill | 16.3
ADR-SCHED-04 | Independent checker is the only feasibility source | 16.3
ADR-SCHED-05 | PlanCertificate is a receipt over a PolicyArtifact digest in §26.3's chain; no authority | 16.3
ADR-SCHED-06 | Strategic tier frozen, nonanticipative, joined on one index | 16.3
FMT-PLANCERT-1 | Persisted ScheduleProblem, PlanRef, PlanCertificate, RowCheckReceipt | 16.4
INV-SCHED-1 | Feasibility only from the row checker | 16.5
INV-SCHED-2 | No optimality label without a scoped, method-named verified bound | 16.5
INV-SCHED-3 | Legal rows never softened | 16.5
INV-SCHED-4 | Unknown topology blocks the unit | 16.5
INV-SCHED-5 | Nonanticipativity checked | 16.5
INV-SCHED-6 | Growth, prices and hazards join on one index | 16.5
INV-SCHED-7 | Separability never emitted where void (C′, cross-unit state, non-separable objective) | 16.5
INV-SCHED-8 | Every row but a cash target holds in every draw and scenario | 16.5
INV-SCHED-9 | One UnitColumn per regime on multi-stand unit; synced windows; cut footprint excludes retention | 16.5
G-BOUND | Absent bound renders "heuristic, unbounded"; Lagrangian Verified only under §16.8 | 16.5
FFOREST-REF-148 | SharedRowViolation (exit 3) | 16.6
FFOREST-REF-149 | BoundAbsent (exit 4) | 16.6
FFOREST-REF-150 | LegalRowSoftened (exit 3) | 16.6
FFOREST-REF-151 | CertificateStale (exit 6) | 16.6
FFOREST-REF-152 | InstanceAboveQualifiedScale (exit 4) | 16.6
FFOREST-REF-153 | SeparabilityVoid (exit 4) | 16.6
FFOREST-REF-154 | Anticipative (exit 3) | 16.6
FFOREST-REF-155 | UncheckedFeasibility (exit 8) | 16.6
FFOREST-REF-156 | ScenarioFamilyUnfrozen (exit 3) | 16.6
FFOREST-REF-719 | ProbabilityWithoutJointLaw (exit 3) | 16.6
GATE-SCHED-CHECK-01 | B4-CHECK families 1–2, spatial and max-regret separability, every-draw rows, M2 | 16.8
GATE-SCHED-YIELD-01 | Sustained-yield bracket holds the enumerated h* within 2^-20·U_0, 6/6, M2 | 16.8
GATE-SCHED-SOLVE-01 | ≤ 250-block solves with verified bounds; D-11 fsci probe first, M2 (months 9–12) | 16.8
KILL-SCHED-CHECK | False feasibility → family blocked from executable certificates | 16.8
KILL-SCHED-SOLVE | fsci misses ≤ 5% gap at 250 blocks → ≤ 50-block MILP; heuristics; tile-Lagrangian bound | 16.8
BET-SCHED-1 | Independent ranking passes the checker in ≥ 80% of wedge plan-years, M2 | 16.8
OPEN-SCHED-1 | fsci-opt. Default =0.5.1, own bound, ≤250 blocks or ≤50 after KILL-SCHED-SOLVE (M2) | 16.9
OPEN-SCHED-2 | Scenario weights. Default max regret and flips without probabilities (M2) | 16.9
OPEN-SCHED-3 | Model II. Default Model I until >10⁵ columns or measured memory breach (M3) | 16.9
OPEN-SCHED-4 | TX/LA & FS-2 OR/BC opening rules. Default Assumed synthetic editions in Sim, no claim (M1/M3) | 16.9
```
