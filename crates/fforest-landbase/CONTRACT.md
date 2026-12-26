# fforest-landbase contract

Status: partial implementation (§0.4), `BD-120` complete 5-module §13.4 coordinate-free public types, `BD-121` 34-table canonical `FMT-LB-1` binary codec & BLAKE3 root, `BD-122` `load`/`Landbase`/`INV-LB-1`/`INV-LB-2` & completed §13.6 refusal rows, `BD-123` `INV-LB-7` unknownness & `136`/`138` guards, `BD-124` `INV-LB-4`/`5`/`9` fuzz floor, plot-recovery `252`, `BindsLandbase`, & vintage supersession, `BD-126` libm-free `StandSite`, `UnitTerrain`, `harvest_unit_terrain`, & `EcoCrosswalk` (`registries/ecounit_crosswalk.toml` pending pinned FVS `sn/dgf.f@5315d09e`), `BD-127` harvest units, `TopologyEdition`, `FaceIncidence` connectivity, bearings, & `INV-LB-10` opening rules, `BD-128` network kernel, `BD-130` `manifest::require_certifiable` (`B3D-WP-04-44`), and `BD-132` frozen 22-method `LandbaseView`, `SupportAtoms`, `AmendmentProof`, `area_gis_claim`, `LandbaseSummary`, & `LandbaseRow`. Version: fmt-lb1-v1.
Determinism: checked integer millimetres, full edge-sequence ordering and canonical sorted inputs.

## Purpose, layer, closure and unlock

Owns (§31.4 atlas): sealed coordinate-free Landbase. Layer: K0 epistemic/data (§31.5). Closure: main. Unlocked at M0.
The implemented network slice depends only on fforest-core and std. It performs no I/O, geometry work,
clock access, randomness, source authentication or ledger writes.

## Ownership and exclusions

`network` supplies shortest paths and monthly route compilation over caller-admitted graph facts.
It implements the BD-128/§13.4 distance, direction, seasonal eligibility, attachment, class-mix and
unavailability rules. The caller supplies complete unit and market rosters, UnitAccess, MarketAttach,
NodeCell rows and market haul cells. Missing unit access or invalid market attachment produces an
Unattached gap; every graph node must have exactly one NodeCell row. Duplicate/conflicting rows and
references to units or markets outside the explicit rosters refuse before any output is returned.

Source compilation (`fforest-geo` and oracle-lane recipe/converter), `registries/ecounit_crosswalk.toml` (blocked on pinned FVS `sn/dgf.f@5315d09e`), promoted MVC-0 data runs (`BD-131`), geometry,
network snapping and scientific/source admission remain pending. No view or authority is fabricated.

### Coverage atoms and area unions

`CoverageIndex::decode` accepts six validated layer dictionaries and the
FMT-LB-1 atom tables of the M0 30 m grid, each paired with its tile key and
independent u64 tile sum. The caller supplies authenticated inputs from the
same grid and vintage. The reader checks version, exact length, padding,
face keys and order, dictionary references, sparse cells, cell conservation
(9,000,000 cm² including no-data faces), and tile sums. A failed check returns
a typed CoverageError before the index becomes available.

`atoms` looks up the distinct faces of a cell. `union_coverage` returns the
covered cm² by cell for any selection of stands, parcels, SMZs, soils, roads
and external openings in the supplied tiles. Each face contributes once,
including when multiple selected units occur in one layer. An absent cell or
a requested unit without positive coverage returns Unknown(NoEvidence).
An explicitly empty selection has a known empty union. The results describe
GIS coverage on the supplied tiles. Legal acreage, full-artifact integrity,
sealed area claims and projection-distortion bounds need their own records.

Run `cargo test -p fforest-landbase --test coverage` for the plan's byte
golden, overlap arithmetic, conservation refusals and tile-boundary cases.

### Coverage and area reconciliation

`CoverageIndex::verify_area_tables` checks each supplied (cell, unit) row
against its faces and each stand and parcel total across the supplied tiles.
Every positive unit-cell area requires exactly one nonzero row. A face
belonging to two SMZs contributes to each individual SMZ. Counts and
bounds stay in integer square centimetres. `projection_bound_cm2` converts
the linear projection tolerance in ppm to the outward-rounded area error
used by §13.4. UnitArea represents the numerical columns only. Producer
identity, evidence class, legal area and harvest-unit rosters still belong
to the full artifact loader.

### Area-weighted terrain (BD-126)

`CoverageIndex::terrain_profile` takes a unit selection and a caller-supplied
lookup for admitted cell slopes (rise/run × 1,000) and their DEM sources.
It weights each slope by the covered square centimetres of its cell in the
selection's union. P50 and p90 are integer nearest ranks, with equal slopes
aggregated at their common value. Selecting a harvest unit's stands in one
call preserves shared faces exactly once. Any missing coverage or terrain
yields Unknown. The reported source is the coarsest contributing cell source. A caller may obtain the nominal M0 Sim class from
p90. The decision-time `terrain_class` uses the approved region/edition thresholds
and the caller's manifest slope error. Without an edition, only Sim may use
350/500/700 ‰. Values at a boundary, including at zero error, and values
within the error band on either side inside the supported range are
Indeterminate. Nominal p90 above the upper limit is outside the supported range.

`CoverageIndex::require_terrain_class` applies this rule to the coverage union
and distinguishes missing evidence or an indeterminate classification (136)
from a known above-ceiling class for the scheduler. A cable candidate with an
edition-specific subgrid requirement also needs a matching manifest and fine
terrain in every covered cell. Error 138 retains the distinct tiles requiring
an amendment. A NativeFine source states its spacing in decimetres. The
caller admits the terrain, manifest and edition for the selected region.

## Public types and formats

NetworkEdge, RoadClass, DistanceBasis, MarketAttach, UnitAccess, NodeCell, RouteClaim, RouteProvenance,
RouteGap, RouteGapReason and RouteRead use the BD-128 fields. RoadNetwork freezes checked edges plus explicit
one-way and off-property edge-ID lists. Unlisted direction means undirected. Unknown or duplicate attribute
IDs refuse. Structural validation does not authenticate the source facts or their producer.

`RoadNetwork::route_search(origin, target, month)` returns an exact RoutePath or None. The convenience
`route_search(edges, origin, target, month)` declares an undirected graph. Month is 1 through 12.
`compile_routes(network, RouteInputs)` returns immutable RouteTables with read-only rows and lookup.
Every supplied unit/market pair has exactly one Claim or Gap for every month. A pair outside these rosters
returns None, not an invented gap. No supplied network is a different condition from an explicitly empty
network. The loader returns Unknown(NoEvidence) for an absent network layer.

`Landbase::replay_oracle_routes` reconstructs RouteTables for a loaded GDAL landbase using
the full market haul-cell roster and explicit one-way and off-property edge IDs. It derives
the transfer area from the sealed oracle recipe's intermediate digest using the same
`RouteEvidence::oracle` function as ingest. It checks every claim, gap and provenance row
against the sealed tables, including paths outside the selected unit. A missing binding or
disagreement refuses with 218. An all-gap artifact has no provenance handle to bind those
declarations. Its recorded gaps remain readable through LandbaseView.

RouteClaim.distance and every class-mix quantity use the append-only FMT-UNITS-1 metre row 5 at scale 3,
so their mantissas are exact integer millimetres. No floating distance or travel duration is produced.

Standalone P-8 diagnostics use domain-separated hashes `fforest-landbase/network/graph-v1`,
`fforest-landbase/network/compile-inputs-v1` and `fforest-landbase/network/provenance-v1`. The graph identity
binds every edge field, one-way flag and off-property flag. The compilation identity additionally binds the
complete canonical rosters, access/attachment/cell rows and supplied evidence context. A provenance reference
binds that compilation identity and the exact RouteProvenance fields, so reusing local EdgeIds or changing
attachments cannot silently reuse another input's reference. These bytes are diagnostic records, not the
registered binary FMT-LB-1 tables, root or source-admission credentials.

### Five-module §13.4 coordinate-free DTO family (`BD-120`, `B3D-WP-04-01`, `BD-130` partial)

Exact five modules (no sixth), all public types re-exported at the crate root alongside the 22-method `pub trait LandbaseView` (`B3D-WP-04-13`, populated in `BD-132`):
- `manifest`: `LandbaseManifest` (`tolerances: [u32; 4]` per `B3D-FINAL-04`; sole holder of `CrsCode` and `grid_origin_mm` under `INV-LB-6`; canonical P-8 JSON and `FMT-LB-1/manifest` BLAKE3 digest), `SourceInput` (`sha256: Sha256`), `Vintage`, `Producer` (`FforestGeo`, `ExternalOracle`), `CrsCode`, `VerticalRef`, `LocalMetricSpec`, `LandbaseTypeError`, `require_certifiable`, `require_certifiable_with_id`, `require_certifiable_producer` (`B3D-WP-04-44`, refusing `FFOREST-REF-259` exit 8 for `ExternalOracle` and returning `Ok(())` for `FforestGeo`).
- `coverage`: `UnitRef`, `CoverageAtom`, `Coverage`, `FaceId(pub u64)`, `FaceIncidence`, `Adjacency` (`bearing_ddeg: Option<u16>`, `a != b`), `OpeningKind`, `AgentCode`, `OpeningRecord`, `ExternalOpening` (`id`, `footprint`, `area: ExactQty` m² scale 4, `opened_at`, `kind`; zero owner/parcel identity), `HarvestUnit`, `AreaGis` (m² scale 4), plus `CoverageIndex` and `reconcile` helpers.
- `terrain`: `CellTerrain` (`new` rejects flat aspect or missing sloped aspect or `>= 3600` ddeg), `UnitTerrain`, `StandSite` (`Known<EcoUnitCode>`), `TerrainClass`, `TerrainSource`, `ResolutionCertificate`, plus `TerrainProfile`, `TerrainRead`, `terrain_class`.
- `network`: `NetworkEdge`, `RoadClass` (`FromStr`/`Display`/`Canonical` accepting strictly `Paved`, `AllWeather`, `DryWeather`, `Native`, `Closed`), `DistanceBasis`, `MarketAttach`, `RouteClaim` (`validate_units` / `new` enforcing `m` scale 3), plus route compilation and Dijkstra search.
- `amend`: `LandbaseAmendment`, `AmendOp` (7 ordered variants), `AmendmentFaceMap` (with canonical P-8 JSON impls for the trailer stored outside the `FMT-LB-1` root preimage).

### `FMT-LB-1` 34-table binary codec & `load` (`BD-121`, `BD-122`)

- `manifest`: `encode`, `encode_structural`, `decode`, `root`, `try_root`, `root_from_digests`, `compute_table_digests`, `TABLE_KEYS` (34 frozen byte-sorted keys), `Tables`, `LandbaseArtifact`, `Sealed`, `Knownness`, `FootprintRow`, `TileAtomGroup`, `TileSumRow`, `AreaRow`, `Formation`, `UnitFormation`, `UnitShape`, `RouteProvenanceRow`, `StageReceipt`, `Direction`, `TransformStep`, `TransformReceipt`, `CertificateRow`, `FuelConnectivity`, `StreamCrossing`, `FaceOrderKey`, `canonical_face_order`, `footprint_atoms_digest`, `footprint_faces_digest`, `aoa_for_landbase`, `Landbase`, and `load(bytes, &expected)`. Every table digest is computed via `fforest_core::cas::root` (`FMT-CAS-1`); every tagged field is zero-padded to its widest arm (`B3D-WP-04-100`); every one of the 34 keys is present even when empty.
- `coverage`: `check_inv_lb1` (`C1`–`C4` integer cm², `u64` tile sums), `area_bound` (`ceil(A * ((10^6 + p)^2 - 10^12) / 10^12)` via `u128`), and `check_area_gis_class` (`FFOREST-REF-134` on deed classes, producer mismatch, or wrong `aoa`). Neither `Landbase` nor `LandbaseView` exposes `area_legal` (`INV-LB-2`).
- Goldens under `tests/golden/fmt_lb1/` (`table_keys.txt`, `lb1_min.bin`, `lb1_min.root.hex`, `lb1_min_amended.bin`). Probes: `examples/lb1_probe.rs` (`e2e/landbase_fmt_lb1.sh`) and `examples/load_probe.rs` (`e2e/landbase_load.sh`).

### `INV-LB-7` unknownness and `136`/`138` guards (`BD-123`)

- `manifest`: `UnknownTally` (with `Canonical`), `MVC0_OPENINGS_KNOWN_FROM_US` (`473_385_600_000_000` µs = `1985-01-01T00:00:00Z`, `B3D-WP-04-113`), and `Landbase::{known_terrain, known_adjacency, known_openings, require_terrain, require_adjacency, require_openings, require_opened_at, require_terrain_subgrid, require_terrain_subgrid_m, require_terrain_class, unknown_counts, unit_tiles}`. Absent `knownness` rows read `Unknown(NoEvidence)` across all three layers; known-empty adjacency reads `Is(&[])`; missing/indeterminate terrain or pre-window openings refuse `FFOREST-REF-136` (exit 3); missing subgrid refuses `FFOREST-REF-138` (exit 3) naming sorted `TileId`s.
- `coverage`: `UnknownCause`, `refuse_136`. `terrain`: `unit_meets_subgrid`, `refuse_138`. Probe: `examples/unknown_probe.rs` (`e2e/landbase_unknown.sh`).

### `INV-LB-4` fuzz floor, `INV-LB-5` boundary, and `INV-LB-9` seeded vintages (`BD-124`)

- `coverage`: `check_support_resolution(from, to)` (delegating to `fforest_claim::claim::support::check`, returning `FFOREST-REF-120` exit 3 naming the point's coarse support), `PlotJoinTarget`, and `refuse_plot_recovery(target)` (always `FFOREST-REF-252` exit 7, carrying only target kind and zero protected tokens). Same-layer `K0 -> K0` edge `fforest-landbase -> fforest-claim` recorded in `registries/layers.toml`.
- `manifest` & crate root: crate-root `BindsLandbase` trait, `SupersessionError`, `validate_vintage_supersession`, and strictly sorted unique `manifest.inputs` enforced by `encode`/`try_root`/`decode` (`FFOREST-REF-130` `key_order/manifest/unsorted_inputs`). Probe: `examples/landbase_fuzz_probe.rs` (`e2e/landbase_fuzz_boundary.sh`).

### Site derivation & `OPEN-LB-6` crosswalk (`BD-126`)

- `terrain`: 3,600-entry `i32` `2^30`-scaled `(cos, sin)` lookup table (`src/terrain/trig.rs`, generated at 60-digit precision with exact quadrant symmetry; zero `libm` calls), `SiteError`, `stand_site` (vector-mean directional terms `Cx`/`Sy`, exact rational `S`, table-search `atan2_ddeg`, flat cells retaining weight in `Σ w`, dominant admitted subsection by largest cm² with byte-order tie-break), `unit_terrain`, `unit_terrain_rows_for_stand_and_smz`, `harvest_unit_terrain` (union over stands, never max), `EcoCrosswalkRow`, `EcoCrosswalk::{parse, fvs_sn, rows}` (`FFOREST-REF-218` exit 8 on malformed source/evidence/keys/duplicate symbols), `SimEcoDefault`, `sim_eco_default` (`218` unless `synthetic = true`), `sim_eco_default_receipt_entry`, and `fvs_sn_for_stand` (`Assumed` default only in `Sim` when crosswalk answers `Unknown`). Probe: `examples/landbase_site_probe.rs` (`e2e/landbase_site.sh`). `registries/ecounit_crosswalk.toml` is not committed offline because pinned FVS `sn/dgf.f@5315d09e` is absent.

### Harvest units, topology editions & `INV-LB-10` openings (`BD-127`)

- `coverage`: `UnitError`, `default_units`, `validate_units` (`KernelFormedUnion` for multi-stand `SingleStand`), `is_fragmented` (strict `u128` `perimeter_mm² > bound * 100 * area_cm2`), `KindTag`, `is_inferred`, `TopologyEdition` (`wedge_txla_assumed_v1`, `fs2_or_coast_assumed_v1`, `fs2_bc_crown_assumed_v1`, `parse_toml_row` refusing `218` on unknown/MaxOpening keys), `adjacent_under` (3-regime contact: shared edge, corner-only gated by `e.corner_contact`, disjoint gap `<= e.gap_mm`), `TopologyError`, `true_bearing_ddeg` (`grid - c` half-even mod `3600`), `opening_components` (union-find over active faces and `e.id` `FaceIncidence` rows), `Counted`, `counts` (`B3D-WP-04-39 (3)`), `SourceRole`, `ReclassifyCheck`, `reclassify_check`, `DateSource`, `opened_at_from`, `try_opened_at_from`, `filter_pre_horizon`, `topology_knownness_for_source`, `stand_footprints`, `validate_opening_evidence` (also enforced in `load` whenever a stage-8 receipt is present), `validate_face_map`, and `validate_refine_face_op`. Probe: `examples/landbase_topology_probe.rs` (`e2e/landbase_topology.sh`).

### Frozen 22-method `LandbaseView` & envelope types (`BD-132`)

- Crate root: `pub trait LandbaseView` (`B3D-WP-04-13`, object-safe `&dyn LandbaseView`, implemented on `Landbase`), covering all 22 frozen read methods with zero coordinates (`INV-LB-6`) and no default values for absent keys (`INV-LB-7`).
- `coverage`: `impl SupportAtoms for Landbase` (calls `check_support_resolution` first, `Unknown(NoEvidence)` on foreign `LandbaseId` / refused fuzz / layerless variants), `impl AmendmentProof for Landbase` (`BD-132` stub upgraded in `BD-140` to read the `FMT-LB-1` amendment trailer via `amend::trailer_unchanged`), and `Landbase::{area_gis_claim, harvest_unit_area_gis_claim}` minting ephemeral per-world leaf `Claim`s via `TransformCap::leaf(..., enclosure_certified = false)` with closed `IntervalKind::Enclosure` `[A - b, A + b]`.
- `manifest`: `LandbaseSummary`, `LandbaseRow` (typed `ExactQty`, lowest-terms `Ratio`, and `ClaimCard` only; `Opening` omits `FootprintRef` so no bare `area_slack_cm2` enters P-8 JSON; `INV-ENV-2`, `B3D-WP-04-16`, `-91`, `-97`), and `Landbase::{summary, route_provenance, sim_eco_default, default_evidence_class}`. Suite: `tests/landbase_view_conformance.rs` (plus `#[ignore = "needs promoted MVC-0 Landbase"]` `mvc0_landbase_view_conformance`). Probe: `examples/view_probe.rs` (`e2e/landbase_view.sh`).

S0 handles (`CellId`, `TileId`, `UnitId`, `LandbaseId`, `FootprintRef`, `FootprintGranularity`, `EcoUnitCode`, `FvsSnEcoUnit`) are consumed from `fforest-core` and never redefined (`B3D-WP-04-02/-03`).

### Convergence to authoritative formats

- **Existing pure kernels:** `coverage` (`CoverageError`, `AreaError`), `terrain`, and `network`
  (`RoadNetwork`, `RouteTables`, `RouteError`) with local diagnostic hashes
  `fforest-landbase/network/{graph,compile-inputs,provenance}-v1`.
- **Target authoritative B3 formats & beads:** `FMT-LB-1` binary tables/root and `LandbaseView`
  (`BD-120..128`, `BD-132`; refusal block `131..138`).
- **Refusal adapter:** `RouteError::to_refusal(&self) -> fforest_core::refusal::Refusal` maps every
  variant deterministically to an owned S0 `FFOREST-REF-nnn` code with exact spine exit code
  (never exit 1).
- **Ratchet rule:** No new unregistered `FFOREST-SUPPLIED-*` digest domains may be added; future
  WP-04 beads wrap and persist these exact kernels under `FMT-LB-1` rather than duplicating them.

## Invariants and guards

Every edge has a positive u64 millimetre length and a valid 12-bit season mask. A zero season mask means
never eligible. M0 eligibility is exactly RoadClass != Closed and the requested month's bit set. Dijkstra minimizes (total millimetres, complete edge-ID sequence in travel order), with UTF-8 byte ordering and
proper prefix ordering. It stores persistent shared-prefix parent-pointer nodes (one sorted EdgeId index per
improving relaxation, comparing full sequences only on equal-distance ties), preserving the exact tie rule without
repeated String or whole-path copies. Checked u64 addition refuses genuine overflow; already settled return cycles
do not cause spurious overflow. Grades are retained source scalars and never change this distance objective.

For each month the compiler chooses the shortest eligible path, then verifies its distance basis. A winning
path mixing bases produces MixedBasis; it does not silently substitute a longer homogeneous path or average
bases. A missing eligible path is Closed when a direction-respecting topological path exists after ignoring
class/season, otherwise NoPath. Identical winning sequences merge by OR of month bits; identical gap reasons
merge likewise. No month is omitted or counted twice. Class mix contains each used class once in declaration
order, excludes Closed, and sums exactly to the route distance.

An attachment is valid only when its network node's NodeCell equals the named market's haul cell. A shortest
path from an admitted node to itself is empty and has distance zero; compilation refuses MissingDistanceBasis
because no edge supplies a basis for that claim. Unknown same-name endpoints do not create a zero path.

RouteEvidence explicitly declares the caller-admitted producer lane and transfer AOA. Native on-property
arithmetic has the plan's Derived class. Any off-property distance, or the oracle lane, produces Transferred
with that supplied AOA. The kernel neither derives an AOA from an unsealed artifact nor verifies its scope.

Resource limits are implementation bounds, not road policies: 16,384 edges, 4,096 nodes, 256 bytes per ID,
1,024 unit/market pairs, 131,072 retained shared-prefix path nodes per search (1 node per improving relaxation,
strictly above the 2 × 16,384 = 32,768 maximum relaxations of any admitted graph), and 1,048,576 arc visits per
search or complete compilation. An exhausted bound returns ResourceLimit with no partial result.

## Refusals

RouteError names invalid identifiers/months/seasons, nonpositive lengths, duplicate keys, unlisted metadata
references, missing NodeCell rows, u64 length overflow, missing zero-edge distance basis and resource exhaustion.
Unavailable routes are successful typed RouteGap data: Closed, Unattached, NoPath or MixedBasis.
The caller/consumer owns the completed refusal envelope; no invented catalogue code is assigned here. Refusal codes raised by this crate family (§13.6, App. I): `119` (`LandbaseVersionMismatch`, exit 3), `120` (`SubFuzzJoin`, 3), `130` (`LandbaseNotConserved`, exit 8), `131` (`InvalidGeometry`, 3), `132` (`UnregisteredCrs`, 3), `134` (`AreaClassMerge`, 3), `135` (`AmendmentBaseStale`, 6, retryable), `136` (`TopologyUnknown`, 3), `138` (`TerrainSubgridMissing`, 3), `157` (`VerticalReferenceMismatch`, 3), `218` (`DigestMismatch` / schema refusal, 8), `252` (`StatutoryConfidentialityJoin`, 7), `256` (`ModelPriorAsObservation`, 3), `259` (`SyntheticFixtureInRealGate`, exit 8, raised by `manifest::require_certifiable` on `Producer::ExternalOracle`), `267` (`UnpromotedArtifact`, 8), and `527` (`RegistryTomlSubsetViolation`, 8). Retired `133` and `137` are never emitted.

## No claims

It is not a GIS: no runtime reprojection, geodesic buffering, 3D topology or road design. Area is certified only from `fforest-geo` after GATE-GEO-01…03. Legal area is never derived from GIS. TreeMap and LANDFIRE attributes are not claimed correct at a cell; TreeMap is valid only in aggregate (E255). Exact 30 m coverage removes rasterization error only, not sub-cell resolution error (ADR-LB-01; FS-02). No FIA plot location is recovered or approximated (E278). No harvest cause is inferred from LCMS or LANDFIRE loss, and no neighbouring owner is identified (§13.10).

No full BD-120/121/122/123/124/126/127/128/130/132/140 closure (beads remain open until retained artifact/gate evidence lands), `xtask check-coords` clean-tree gate, GATE-LB-04, promoted MVC-0 sealed Landbase, `registries/ecounit_crosswalk.toml` FVS rows, geographic/source certification, transit time,
truck suitability, axle-limit check, legal access permission, road upgrade, economic radius or booking approval.
BD-128 explicitly limits M0 eligibility to class and season; vehicle/axle/access checks enter through §17.5/17.6.
The synthetic probe and tests are distance fixtures, not forestry observations or source authority.

## Stack, lifts and analogues

Uses fforest-core checked identifier grammar, SeasonMask, ExactQty, EvidenceClass, canonical JSON and BLAKE3
derive-key primitives. The search uses std collections and no external graph package or geometry library.

## Verbs and gates

`cargo test -p fforest-landbase` covers the N1/N2 full-sequence tie fixtures, seasonal alternative selection,
closure/no-path/attachment/basis gaps, exact class sums, direction, evidence caps, malformed inputs, input-order
invariance, input-bound provenance, checked overflow and bounded storage. An independent integration oracle
enumerates simple paths on 2,000 deterministic small graphs, both endpoint directions and all twelve months,
then reverses input/metadata order and compares again. No external test data or network access is needed.

Pure-stdin `INV-CX-1`-clean `BD-128` probe `examples/landbase_routes_probe.rs` (driven by `e2e/landbase_routes.sh` over `tests/fixtures/routes/*.json`) exercises `route`, `closure`, `season`, `tie1`, `tie2` (including a planted last-edge tie-break foil), `attach`, `offprop`, and `basis`.

### `BD-140` compiled amendments and diff (`amend`)

`fforest_landbase::amend` (`src/amend.rs`, `src/amend/toml_codec.rs`) provides `choose_split` (exact `u128` `100 * slack <= exact`, 130 on smaller envelope), `head` / `head_with_states` (skipping `Quarantined`), `AmendOp::is_boundary_or_legal_area` / `is_recompiling`, `apply` / `apply_with_states` (all 7 `AmendOp` variants in order; `RecompiledTiles` per-tile splicing with `119` foreign-table and `267` missing-tile guards; `135` stale-base naming `<current-id>`; `256` opening reclassification evidence check and `218` inferred-target refusal; out-of-root trailer verified with `base != result` in `load()`), `diff` (`LandbaseDiff`), `canonicalize_face_ids`, trailer-backed `AmendmentProof` on `Landbase`, and the strict §30.6 TOML `FMT-LBAMEND-1` codec (`parse_lbamend_toml` / `format_lbamend_toml`, `527` syntax / `218` semantic). Integration suite: `tests/amend.rs`; probe: `examples/amend_probe.rs` (`e2e/landbase_amend.sh`). Registered M1 `landbase` CLI subcommands (`amend`, `diff`, `history`) belong to `BD-141`.

## Split or retirement

No split planned through M4 (§31.4).
