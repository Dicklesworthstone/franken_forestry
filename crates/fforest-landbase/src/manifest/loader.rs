//! Safe, immutable, read-only `FMT-LB-1` loader (`BD-122`; §13.4–§13.5, `B3D-WP-04-01`, `-08`,
//! `-13`, `-22`, `-24`, `-25`, `-26`, `-27`, `-100`, `-101`, `B3D-FINAL-04`).
//!
//! Check order is strictly enforced before returning a [`Landbase`]:
//! 1. Structural decode via [`crate::manifest::decode`] (`framing`, `manifest P-8`, `encoding`,
//!    `key order`, per-table `FMT-CAS-1` digests, manifest digest, root == `expected`, trailer
//!    P-8 & `result == expected`) → `FFOREST-REF-130` (exit 8).
//! 2. `INV-LB-1` integer cm² conservation via [`crate::coverage::check_inv_lb1`] (`C1`–`C4`,
//!    `u64` accumulators) → `FFOREST-REF-130` (exit 8).
//! 3. `INV-LB-2` / `INV-LB-8` area class & distortion bound checks (`areas` and `harvest_units`),
//!    filling `Transferred { aoa = derive_key("FMT-LB-1/aoa", expected) }` and filling
//!    `FootprintRef.landbase = expected` on `openings` and `external_openings` → wrong class
//!    refuses `FFOREST-REF-134` (exit 3); missing/wrong bound refuses `FFOREST-REF-130` (exit 8).
//!
//! Pure over bytes (`INV-CX-1`): no filesystem, network, clock, or env access. Never exposes an
//! `area_legal` accessor (`INV-LB-2`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::TerrainThresholds;
use fforest_core::ids::{AoaId, Digest32, LandbaseId, TileId, WorldKind};
use fforest_core::refusal::Refusal;
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Known, UnknownWhy};

use crate::LandbaseView;
use crate::amend::LandbaseAmendment;
use crate::coverage::{
    Adjacency, AreaGis, OpeningRecord, UnitRef, UnknownCause, check_area_gis_bound,
    check_area_gis_class, check_inv_lb1, refuse_136,
};
use crate::manifest::{
    FootprintRow, Knownness, LandbaseManifest, Producer, Tables, aoa_for_landbase, decode,
    producer_token, ref134,
};
use crate::terrain::{
    TerrainClass, TerrainRead, UnitTerrain, refuse_138, terrain_class, unit_meets_subgrid,
    valid_bounds,
};

/// MVC-0 earliest complete admitted event year (`1985-01-01T00:00:00Z` in µs; `OPEN-LB-4`,
/// `B3D-WP-04-113`: LCMS v2025-11's 1984 cells are A0).
pub const MVC0_OPENINGS_KNOWN_FROM_US: i64 = 473_385_600_000_000;

/// Unit-level count of units whose layer knownness is `Unknown` (§13.4, §13.7, `BD-123`,
/// `B3D-WP-04-27`, `-91`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnknownTally {
    pub terrain: u32,
    pub openings: u32,
    pub topology: u32,
}

impl Canonical for UnknownTally {
    fn to_value(&self) -> Value {
        obj([
            ("openings", Value::Int(i128::from(self.openings))),
            ("terrain", Value::Int(i128::from(self.terrain))),
            ("topology", Value::Int(i128::from(self.topology))),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["openings", "terrain", "topology"])?;
        Ok(Self {
            terrain: u32::from_value(value.get("terrain").expect("validated"))?,
            openings: u32::from_value(value.get("openings").expect("validated"))?,
            topology: u32::from_value(value.get("topology").expect("validated"))?,
        })
    }
}

/// Immutable, verified, coordinate-free sealed Landbase (`BD-122`, `B3D-WP-04-26`).
///
/// Constructed exclusively through [`load`]. Carries no `area_legal` method (`INV-LB-2`) and no
/// `&mut` manifest accessor (`INV-LB-9`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Landbase {
    id: LandbaseId,
    manifest: LandbaseManifest,
    tables: Tables,
    amendment: Option<LandbaseAmendment>,
    areas_idx: BTreeMap<UnitRef, usize>,
    knownness_idx: BTreeMap<UnitRef, usize>,
    unit_terrain_idx: BTreeMap<UnitRef, usize>,
    adjacency_by_unit: BTreeMap<UnitRef, Vec<Adjacency>>,
    openings_ranges: BTreeMap<UnitRef, (usize, usize)>,
    unit_tiles_idx: BTreeMap<UnitRef, Vec<TileId>>,
    footprints_idx: BTreeMap<Digest32, usize>,
    tile_sums_idx: BTreeMap<TileId, u64>,
}

impl LandbaseView for Landbase {}

impl Landbase {
    /// Verified sealed `LandbaseId` (equals `expected` supplied to [`load`]).
    pub fn id(&self) -> &LandbaseId {
        &self.id
    }

    /// Verified `LandbaseManifest` (including 4-entry `tolerances` with `access_mm = tolerances[3]`).
    pub fn manifest(&self) -> &LandbaseManifest {
        &self.manifest
    }

    /// Read-only access to all 34 verified `FMT-LB-1` tables.
    pub fn tables(&self) -> &Tables {
        &self.tables
    }

    /// Optional verified amendment trailer (outside the root preimage; `result == id`).
    pub fn amendment(&self) -> Option<&LandbaseAmendment> {
        self.amendment.as_ref()
    }

    /// Sealed GIS area fact for `unit` (`Stand` or `Parcel`), never a legal/deed acreage
    /// (`INV-LB-2`, `B3D-WP-04-25`). Absent units return `Known::Unknown(UnknownWhy::NoEvidence)`.
    pub fn area_gis(&self, unit: &UnitRef) -> Known<AreaGis> {
        match self.areas_idx.get(unit) {
            Some(&idx) => Known::Is(self.tables.areas[idx].area.clone()),
            None => Known::Unknown(UnknownWhy::NoEvidence),
        }
    }

    /// Layer knownness for `unit` (`B3D-WP-04-27`). An absent unit returns `Unknown(NoEvidence)`
    /// in all three layers (`terrain`, `openings`, `topology`).
    pub fn knownness(&self, unit: &UnitRef) -> Knownness {
        match self.knownness_idx.get(unit) {
            Some(&idx) => self.tables.knownness[idx].clone(),
            None => Knownness::absent(unit.clone()),
        }
    }

    /// Offline footprint row keyed by `atoms` digest (`B3D-WP-04-24`).
    pub fn footprint(&self, atoms: &Digest32) -> Option<&FootprintRow> {
        self.footprints_idx
            .get(atoms)
            .map(|&idx| &self.tables.footprints[idx])
    }

    /// Sealed `u64` stored atom area sum (cm²) for `tile`, or `None` if `tile` is not stored.
    pub fn tile_sum(&self, tile: TileId) -> Option<u64> {
        self.tile_sums_idx.get(&tile).copied()
    }

    /// Artifact-scoped oracle AOA predicate (`B3D-WP-04-25`): returns `true` iff `self` was
    /// produced by `ExternalOracle` and `aoa == derive_key("FMT-LB-1/aoa", self.id)`.
    pub fn owns_oracle_aoa(&self, aoa: AoaId) -> bool {
        matches!(self.manifest.producer, Producer::ExternalOracle { .. })
            && aoa == aoa_for_landbase(&self.id)
    }

    /// Compute the exact per-cell, per-layer union area (cm²) in `cell` for slot `layer`
    /// (`0..6`), counting each matching atom once (`B3D-WP-04-22`, `INV-LB-1`).
    pub fn layer_union_cm2(&self, cell: fforest_core::ids::CellId, layer: usize) -> Known<u64> {
        if layer >= 6 {
            return Known::Unknown(UnknownWhy::NoEvidence);
        }
        let Ok(t_idx) = self
            .tables
            .atoms
            .binary_search_by_key(&cell.tile, |g| g.tile)
        else {
            return Known::Unknown(UnknownWhy::NoEvidence);
        };
        let atoms = &self.tables.atoms[t_idx].atoms;
        let start = atoms.partition_point(|a| a.cell < cell);
        let count = atoms[start..].partition_point(|a| a.cell == cell);
        if count == 0 {
            return Known::Unknown(UnknownWhy::NoEvidence);
        }
        let sum: u64 = atoms[start..start + count]
            .iter()
            .filter(|a| a.slots[layer] != 0)
            .map(|a| u64::from(a.area_cm2))
            .sum();
        Known::Is(sum)
    }

    /// Sum area (cm²) of all stored atoms matching `unit` (re-derivable from slot dictionaries).
    pub fn unit_atom_area_cm2(&self, unit: &UnitRef) -> u64 {
        let (layer, name) = unit.layer_and_name();
        let matching_slots = matching_dict_slots(&self.tables, layer, name);
        let mut total: u64 = 0;
        for group in &self.tables.atoms {
            for atom in &group.atoms {
                if matching_slots
                    .get(atom.slots[layer] as usize)
                    .copied()
                    .unwrap_or(false)
                {
                    total += u64::from(atom.area_cm2);
                }
            }
        }
        total
    }

    /// Guarded read of compiled terrain for `unit` (`BD-123`, `INV-LB-7`).
    ///
    /// Never synthesizes flat ground for missing evidence: returns `Unknown(why)` whenever
    /// `knownness(unit).terrain` is `Unknown(why)` or no `unit_terrain` row is stored.
    pub fn known_terrain(&self, unit: &UnitRef) -> Known<&UnitTerrain> {
        let kn = self.knownness(unit);
        if let Known::Unknown(why) = kn.terrain {
            return Known::Unknown(why);
        }
        match self.unit_terrain_idx.get(unit) {
            Some(&idx) => Known::Is(&self.tables.unit_terrain[idx]),
            None => Known::Unknown(UnknownWhy::NoEvidence),
        }
    }

    /// Guarded read of compiled adjacency rows for `unit` (`BD-123`, `INV-LB-7`).
    ///
    /// Returns `Is(&[])` **only** when `knownness(unit).topology` is `Is(())` and `unit` has zero
    /// adjacency rows (known-empty). Absent or unknown topology returns `Unknown(why)`.
    pub fn known_adjacency(&self, unit: &UnitRef) -> Known<&[Adjacency]> {
        let kn = self.knownness(unit);
        if let Known::Unknown(why) = kn.topology {
            return Known::Unknown(why);
        }
        match self.adjacency_by_unit.get(unit) {
            Some(rows) => Known::Is(rows.as_slice()),
            None => Known::Is(&[]),
        }
    }

    /// Guarded read of opening records for `unit` since `since` (`BD-123`, `OPEN-LB-4`, `INV-LB-7`).
    ///
    /// Returns `Unknown(why)` when `knownness(unit).openings` is `Unknown(why)`, or
    /// `Unknown(UnknownWhy::Unrecorded)` when `since < knownness(unit).openings_known_from`.
    /// Records whose `opened_at` is `Known::Is(t)` are filtered to `[since, manifest.horizon_start)`;
    /// records with `opened_at = Known::Unknown(_)` are preserved so rules cannot drop undated cuts
    /// without calling [`Self::require_opened_at`].
    pub fn known_openings(&self, unit: &UnitRef, since: ForestTime) -> Known<Vec<&OpeningRecord>> {
        let kn = self.knownness(unit);
        if let Known::Unknown(why) = kn.openings {
            return Known::Unknown(why);
        }
        if since < kn.openings_known_from {
            return Known::Unknown(UnknownWhy::Unrecorded);
        }
        let Some(&(start, end)) = self.openings_ranges.get(unit) else {
            return Known::Is(Vec::new());
        };
        let horizon = self.manifest.horizon_start;
        let out = self.tables.openings[start..end]
            .iter()
            .filter(|rec| match rec.opened_at {
                Known::Is(t) => t >= since && t < horizon,
                Known::Unknown(_) => true,
            })
            .collect();
        Known::Is(out)
    }

    /// Require known terrain for `unit`, else refuse `FFOREST-REF-136` (`UnknownCause::Terrain`).
    pub fn require_terrain(&self, unit: &UnitRef) -> Result<&UnitTerrain, Refusal> {
        match self.known_terrain(unit) {
            Known::Is(ut) => Ok(ut),
            Known::Unknown(_) => Err(refuse_136(self, unit, UnknownCause::Terrain)),
        }
    }

    /// Require known topology/adjacency for `unit`, returning `Ok(&[])` when known-empty or
    /// refusing `FFOREST-REF-136` (`UnknownCause::Topology`) when unknown.
    pub fn require_adjacency(&self, unit: &UnitRef) -> Result<&[Adjacency], Refusal> {
        match self.known_adjacency(unit) {
            Known::Is(rows) => Ok(rows),
            Known::Unknown(_) => Err(refuse_136(self, unit, UnknownCause::Topology)),
        }
    }

    /// Require known opening history for `unit` back to `since`, else refuse `FFOREST-REF-136`
    /// (`UnknownCause::Openings { since }`).
    pub fn require_openings(
        &self,
        unit: &UnitRef,
        since: ForestTime,
    ) -> Result<Vec<&OpeningRecord>, Refusal> {
        match self.known_openings(unit, since) {
            Known::Is(rows) => Ok(rows),
            Known::Unknown(_) => Err(refuse_136(self, unit, UnknownCause::Openings { since })),
        }
    }

    /// Require a known `opened_at` timestamp on `rec`, else refuse `FFOREST-REF-136`
    /// (`UnknownCause::OpenedAt`, `OPEN-LB-4`).
    pub fn require_opened_at(&self, rec: &OpeningRecord) -> Result<ForestTime, Refusal> {
        match rec.opened_at {
            Known::Is(t) => Ok(t),
            Known::Unknown(_) => Err(refuse_136(self, &rec.unit, UnknownCause::OpenedAt)),
        }
    }

    /// Require 10 m (or finer `NativeFine { res_dm <= 100 }`) compiled terrain subgrid for `unit`,
    /// else refuse `FFOREST-REF-138` naming the covered `TileId`s (`BD-123`, `B3D-WP-04-29`).
    /// Refuses `136` first if the unit has no known terrain evidence.
    pub fn require_terrain_subgrid(&self, unit: &UnitRef) -> Result<&UnitTerrain, Refusal> {
        self.require_terrain_subgrid_m(unit, Some(10))
    }

    /// Edition-parameterized subgrid guard (`B3D-WP-15a-04`): `need_m = None` asks nothing beyond
    /// known terrain (`136` if unknown); `Some(m)` refuses `138` naming the unit's covered tiles
    /// whenever `manifest.terrain_subgrid_m != Some(m)` or `source` is coarser than `m` metres.
    pub fn require_terrain_subgrid_m(
        &self,
        unit: &UnitRef,
        need_m: Option<u16>,
    ) -> Result<&UnitTerrain, Refusal> {
        let ut = self.require_terrain(unit)?;
        let Some(need) = need_m else {
            return Ok(ut);
        };
        if unit_meets_subgrid(self.manifest.terrain_subgrid_m, ut.source, need) {
            return Ok(ut);
        }
        let tiles = self
            .unit_tiles_idx
            .get(unit)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        Err(refuse_138(self, unit, tiles))
    }

    /// Reclassify `unit`'s nominal `p90` at read time under `world` and optional `approved`
    /// `TerrainThresholds` using `manifest.metric.slope_err_permille` (`BD-123`, `OPEN-LB-3`,
    /// `B3D-WP-04-29`, `-69`).
    ///
    /// - Missing terrain or missing approval outside `Sim` → `Err(136)` (`Terrain`).
    /// - `|p90 - t_k| <= slope_err_permille` (including `err == 0` on an exact bound) →
    ///   `Err(136)` (`TerrainIndeterminate`).
    /// - Known `p90` strictly above `t_2` → `Ok(TerrainRead::Class(TerrainClass::Unknown))`
    ///   (consumer handles §16 `FFOREST-REF-210`).
    pub fn require_terrain_class(
        &self,
        unit: &UnitRef,
        world: &WorldKind,
        approved: Option<&TerrainThresholds>,
    ) -> Result<TerrainRead, Refusal> {
        let ut = self.require_terrain(unit)?;
        let Some(bounds) = valid_bounds(world, approved) else {
            return Err(refuse_136(self, unit, UnknownCause::Terrain));
        };
        let err = self.manifest.metric.slope_err_permille;
        match terrain_class(Known::Is(ut.slope_p90_permille), err, world, approved) {
            Known::Is(TerrainRead::Class(class)) => Ok(TerrainRead::Class(class)),
            Known::Is(TerrainRead::Indeterminate) => {
                Err(refuse_136(self, unit, UnknownCause::TerrainIndeterminate))
            }
            Known::Unknown(_) if ut.slope_p90_permille > bounds[2] => {
                Ok(TerrainRead::Class(TerrainClass::Unknown))
            }
            Known::Unknown(_) => Err(refuse_136(self, unit, UnknownCause::Terrain)),
        }
    }

    /// Unit-level counts of `Unknown` layers across all units known to the artifact, plus the
    /// record-level count of `OpeningRecord`s with `opened_at = Known::Unknown(_)` (`BD-123`,
    /// `B3D-WP-04-27`). A unit present in tables but absent from `knownness` counts as `Unknown`
    /// in all three layers.
    pub fn unknown_counts(&self) -> (UnknownTally, u32) {
        let mut units = BTreeSet::<&UnitRef>::new();
        for r in &self.tables.knownness {
            units.insert(&r.unit);
        }
        for r in &self.tables.coverage {
            units.insert(&r.unit);
        }
        for r in &self.tables.areas {
            units.insert(&r.unit);
        }
        for r in &self.tables.unit_terrain {
            units.insert(&r.unit);
        }
        for r in &self.tables.adjacency {
            units.insert(&r.a);
            units.insert(&r.b);
        }
        for r in &self.tables.openings {
            units.insert(&r.unit);
        }
        let mut tally = UnknownTally {
            terrain: 0,
            openings: 0,
            topology: 0,
        };
        for u in units {
            let kn = self.knownness(u);
            if matches!(kn.terrain, Known::Unknown(_)) {
                tally.terrain = tally.terrain.saturating_add(1);
            }
            if matches!(kn.openings, Known::Unknown(_)) {
                tally.openings = tally.openings.saturating_add(1);
            }
            if matches!(kn.topology, Known::Unknown(_)) {
                tally.topology = tally.topology.saturating_add(1);
            }
        }
        let opened_at_unknown = u32::try_from(
            self.tables
                .openings
                .iter()
                .filter(|r| matches!(r.opened_at, Known::Unknown(_)))
                .count(),
        )
        .unwrap_or(u32::MAX);
        (tally, opened_at_unknown)
    }

    /// Sorted unique `TileId`s touched by `unit` according to the `coverage` table.
    pub fn unit_tiles(&self, unit: &UnitRef) -> &[TileId] {
        self.unit_tiles_idx
            .get(unit)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}

fn matching_dict_slots(tables: &Tables, layer: usize, name: &str) -> Vec<bool> {
    match layer {
        0 => tables
            .dict_stand
            .iter()
            .map(|s| s.iter().any(|id| id.as_str() == name))
            .collect(),
        1 => tables
            .dict_parcel
            .iter()
            .map(|s| s.iter().any(|id| id.as_str() == name))
            .collect(),
        2 => tables
            .dict_smz
            .iter()
            .map(|s| s.iter().any(|id| id.as_str() == name))
            .collect(),
        3 => tables
            .dict_soil
            .iter()
            .map(|s| s.iter().any(|id| id.as_str() == name))
            .collect(),
        4 => tables
            .dict_road
            .iter()
            .map(|s| s.iter().any(|id| id.as_str() == name))
            .collect(),
        5 => tables
            .dict_external_opening
            .iter()
            .map(|s| s.iter().any(|id| id.as_str() == name))
            .collect(),
        _ => Vec::new(),
    }
}

/// Safe single entry point into a sealed `FMT-LB-1` Landbase (`BD-122`, `B3D-WP-04-26`).
///
/// Verifies encoding, key order, per-table `FMT-CAS-1` digests, manifest digest, root equality
/// with `expected`, optional amendment trailer `result == expected`, `INV-LB-1` conservation
/// (`C1`–`C4`), and `INV-LB-2` / `INV-LB-8` `AreaGis` classes & projection bounds before returning
/// an immutable [`Landbase`]. Fills `FootprintRef.landbase = *expected` and oracle
/// `Transferred { aoa = derive_key("FMT-LB-1/aoa", expected) }`.
pub fn load(bytes: &[u8], expected: &LandbaseId) -> Result<Landbase, Refusal> {
    // Step 1: Strict structural, key-order, digest, root, and trailer verification (130).
    let mut artifact = decode(bytes, Some(*expected))?;

    // Step 2: INV-LB-1 integer cm² conservation (C1-C4) (130).
    check_inv_lb1(&artifact)?;

    // Step 3: Fill expected-bound fields and enforce INV-LB-2 / INV-LB-8 on all AreaGis facts.
    let expected_aoa = aoa_for_landbase(expected);
    let ppm = artifact.manifest.tolerances[2];
    let prod = producer_token(&artifact.manifest.producer);

    for row in &mut artifact.tables.areas {
        fill_and_check_area_class(
            &artifact.manifest.producer,
            expected,
            expected_aoa,
            &mut row.area.class,
        )?;
        let ulabel = unit_ref_label(&row.unit);
        check_area_gis_bound(&ulabel, &row.area, ppm, &prod)?;
    }

    for hu in &mut artifact.tables.harvest_units {
        fill_and_check_area_class(
            &artifact.manifest.producer,
            expected,
            expected_aoa,
            &mut hu.area.class,
        )?;
        let ulabel = format!("Unit:{}", hu.id.0);
        check_area_gis_bound(&ulabel, &hu.area, ppm, &prod)?;
    }

    // Fill FootprintRef.landbase = expected (B3D-WP-04-24, -26).
    for op in &mut artifact.tables.openings {
        op.footprint.landbase = *expected;
    }
    for ext in &mut artifact.tables.external_openings {
        ext.footprint.landbase = *expected;
    }

    // Step 4: Construct immutable indexed Landbase (zero partial state on refusal).
    let areas_idx = artifact
        .tables
        .areas
        .iter()
        .enumerate()
        .map(|(i, r)| (r.unit.clone(), i))
        .collect();
    let knownness_idx = artifact
        .tables
        .knownness
        .iter()
        .enumerate()
        .map(|(i, r)| (r.unit.clone(), i))
        .collect();
    let unit_terrain_idx = artifact
        .tables
        .unit_terrain
        .iter()
        .enumerate()
        .map(|(i, r)| (r.unit.clone(), i))
        .collect();
    let mut adjacency_by_unit = BTreeMap::<UnitRef, Vec<Adjacency>>::new();
    for r in &artifact.tables.adjacency {
        adjacency_by_unit.entry(r.a.clone()).or_default().push(r.clone());
        let rev = Adjacency {
            a: r.b.clone(),
            b: r.a.clone(),
            shared_edge_mm: r.shared_edge_mm,
            corner_contact: r.corner_contact,
            gap_mm: r.gap_mm,
            bearing_ddeg: r.bearing_ddeg.map(|d| (d + 1800) % 3600),
        };
        adjacency_by_unit.entry(r.b.clone()).or_default().push(rev);
    }
    for rows in adjacency_by_unit.values_mut() {
        rows.sort_by(|x, y| x.b.cmp(&y.b));
    }
    let mut openings_ranges = BTreeMap::<UnitRef, (usize, usize)>::new();
    for (i, r) in artifact.tables.openings.iter().enumerate() {
        openings_ranges
            .entry(r.unit.clone())
            .and_modify(|range| range.1 = i + 1)
            .or_insert((i, i + 1));
    }
    let mut unit_tiles_sets = BTreeMap::<UnitRef, BTreeSet<TileId>>::new();
    for r in &artifact.tables.coverage {
        unit_tiles_sets
            .entry(r.unit.clone())
            .or_default()
            .insert(r.cell.tile);
    }
    let unit_tiles_idx = unit_tiles_sets
        .into_iter()
        .map(|(u, s)| (u, s.into_iter().collect()))
        .collect();
    let footprints_idx = artifact
        .tables
        .footprints
        .iter()
        .enumerate()
        .map(|(i, r)| (r.atoms, i))
        .collect();
    let tile_sums_idx = artifact
        .tables
        .tile_sums
        .iter()
        .map(|r| (r.tile, r.area_cm2))
        .collect();

    Ok(Landbase {
        id: *expected,
        manifest: artifact.manifest,
        tables: artifact.tables,
        amendment: artifact.amendment,
        areas_idx,
        knownness_idx,
        unit_terrain_idx,
        adjacency_by_unit,
        openings_ranges,
        unit_tiles_idx,
        footprints_idx,
        tile_sums_idx,
    })
}

fn fill_and_check_area_class(
    producer: &Producer,
    expected: &LandbaseId,
    expected_aoa: AoaId,
    class: &mut EvidenceClass,
) -> Result<(), Refusal> {
    match (producer, &*class) {
        (Producer::FforestGeo { .. }, EvidenceClass::Derived) => {}
        (Producer::FforestGeo { .. }, EvidenceClass::Transferred { .. }) => {
            return Err(ref134("transferred_tag_under_fforest_geo"));
        }
        (Producer::ExternalOracle { .. }, EvidenceClass::Transferred { .. }) => {
            *class = EvidenceClass::Transferred { aoa: expected_aoa };
        }
        (Producer::ExternalOracle { .. }, EvidenceClass::Derived) => {
            return Err(ref134("derived_tag_under_external_oracle"));
        }
        _ => return check_area_gis_class(producer, expected, class),
    }
    check_area_gis_class(producer, expected, class)
}

pub(crate) fn unit_ref_label(unit: &UnitRef) -> String {
    let (layer, name) = unit.layer_and_name();
    let prefix = match layer {
        0 => "Stand",
        1 => "Parcel",
        2 => "Smz",
        3 => "Soil",
        4 => "Road",
        _ => "ExternalOpening",
    };
    format!("{prefix}:{name}")
}
