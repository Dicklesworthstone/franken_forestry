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

use std::collections::BTreeMap;

use fforest_core::ids::{AoaId, Digest32, LandbaseId, TileId};
use fforest_core::refusal::Refusal;
use fforest_core::units::{EvidenceClass, Known, UnknownWhy};

use crate::LandbaseView;
use crate::amend::LandbaseAmendment;
use crate::coverage::{AreaGis, UnitRef, check_area_gis_bound, check_area_gis_class, check_inv_lb1};
use crate::manifest::{
    FootprintRow, Knownness, LandbaseManifest, Producer, Tables, aoa_for_landbase, decode,
    producer_token, ref134,
};

/// Immutable, verified, coordinate-free sealed Landbase (`BD-122`, `B3D-WP-04-26`).
///
/// Constructed exclusively through [`load`]. Carries no `area_legal` method (`INV-LB-2`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Landbase {
    id: LandbaseId,
    manifest: LandbaseManifest,
    tables: Tables,
    amendment: Option<LandbaseAmendment>,
    areas_idx: BTreeMap<UnitRef, usize>,
    knownness_idx: BTreeMap<UnitRef, usize>,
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
