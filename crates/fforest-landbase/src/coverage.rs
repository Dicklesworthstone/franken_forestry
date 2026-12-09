//! FMT-LB-1 coverage atom tables for the M0 30 m grid, §13.4–13.5.
use crate::manifest::{
    LandbaseArtifact, LandbaseTypeError, Producer, UNIT_SQUARE_METRE, aoa_for_landbase,
    check_exact_qty, producer_token, ref134, sanitize_token, unit_ref_label,
};
use fforest_core::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{
    CellId, EdgeId, EvidenceRef, ExternalOpeningId, FootprintRef, LandbaseId, ParcelId, SmzId,
    SoilComponentId, StandId, TileId, UnitId, valid_key,
};
use fforest_core::refusal::{REF_130, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, RuleEditionId, UnknownWhy};
use std::{
    array,
    collections::{BTreeMap, BTreeSet},
    fmt,
};

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum UnitRef {
    Stand(StandId),
    Parcel(ParcelId),
    Smz(SmzId),
    Soil(SoilComponentId),
    Road(EdgeId),
    ExternalOpening(ExternalOpeningId),
}

impl UnitRef {
    pub(crate) fn layer_and_name(&self) -> (usize, &str) {
        match self {
            Self::Stand(id) => (0, id.as_str()),
            Self::Parcel(id) => (1, id.as_str()),
            Self::Smz(id) => (2, id.as_str()),
            Self::Soil(id) => (3, id.as_str()),
            Self::Road(id) => (4, id.as_str()),
            Self::ExternalOpening(id) => (5, id.as_str()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoverageError {
    BadDictionary {
        layer: usize,
    },
    InvalidFaceKey {
        cell: CellId,
        idx: u16,
    },
    InvalidGrid,
    InvalidTile(TileId),
    TileOrder(TileId),
    InvalidTable(TileId),
    NonzeroPadding(TileId),
    InvalidSlot {
        cell: CellId,
        layer: usize,
        slot: u32,
    },
    FaceOrder {
        cell: CellId,
        idx: u16,
    },
    EmptyTile(TileId),
    NoDataCell(CellId),
    CellArea {
        cell: CellId,
        observed_cm2: u64,
    },
    TileArea {
        tile: TileId,
        observed_cm2: u64,
        stated_cm2: u64,
    },
}

impl fmt::Display for CoverageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid Landbase coverage: {self:?}")
    }
}

impl std::error::Error for CoverageError {}

/// Slot zero in every dictionary is the empty set. Subsequent slots hold
/// strictly ordered sets of identifiers. The six dictionaries may span tiles.
#[derive(Debug)]
pub struct CoverageDictionaries([Vec<Vec<UnitRef>>; 6]);

impl CoverageDictionaries {
    pub fn new(layers: [Vec<Vec<UnitRef>>; 6]) -> Result<Self, CoverageError> {
        for (layer, sets) in layers.iter().enumerate() {
            if !sets.first().is_some_and(Vec::is_empty) || sets.windows(2).any(|w| w[0] >= w[1]) {
                return Err(CoverageError::BadDictionary { layer });
            }
            for set in sets {
                if set.windows(2).any(|w| w[0] >= w[1])
                    || set.iter().any(|unit| {
                        let (unit_layer, id) = unit.layer_and_name();
                        unit_layer != layer || !valid_key(id)
                    })
                {
                    return Err(CoverageError::BadDictionary { layer });
                }
            }
        }
        Ok(Self(layers))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FaceId(pub u64);

impl FaceId {
    pub fn new(cell: CellId, idx: u16) -> Result<Self, CoverageError> {
        if !valid_tile(cell.tile) || cell.row >= 1024 || cell.col >= 1024 || idx >= 4096 {
            return Err(CoverageError::InvalidFaceKey { cell, idx });
        }
        let bits = (u64::from(cell.tile.y as u16) << 48)
            | (u64::from(cell.tile.x as u16) << 32)
            | (u64::from(cell.row) << 22)
            | (u64::from(cell.col) << 12)
            | u64::from(idx);
        Ok(Self(bits))
    }

    pub fn bits(self) -> u64 {
        self.0
    }

    pub fn key(self) -> (CellId, u16) {
        let tile = TileId {
            y: i32::from((self.0 >> 48) as i16),
            x: i32::from((self.0 >> 32) as i16),
        };
        let row = ((self.0 >> 22) & 1023) as u16;
        let col = ((self.0 >> 12) & 1023) as u16;
        (CellId { tile, row, col }, (self.0 & 4095) as u16)
    }
}

fn valid_tile(tile: TileId) -> bool {
    (-32767..=32767).contains(&tile.y) && (-32767..=32767).contains(&tile.x)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoverageAtom {
    pub cell: CellId,
    pub idx: u16,
    pub slots: [u32; 6],
    pub area_cm2: u32,
}

impl CoverageAtom {
    /// The tile key is supplied by the enclosing table.
    pub fn encode_row(&self) -> Result<[u8; 40], CoverageError> {
        FaceId::new(self.cell, self.idx)?;
        let mut row = [0; 40];
        row[0..2].copy_from_slice(&self.cell.row.to_le_bytes());
        row[2..4].copy_from_slice(&self.cell.col.to_le_bytes());
        row[4..6].copy_from_slice(&self.idx.to_le_bytes());
        for (i, slot) in self.slots.iter().enumerate() {
            row[8 + 4 * i..12 + 4 * i].copy_from_slice(&slot.to_le_bytes());
        }
        row[32..36].copy_from_slice(&self.area_cm2.to_le_bytes());
        Ok(row)
    }

    pub fn decode_row(tile: TileId, row: &[u8; 40]) -> Result<Self, CoverageError> {
        if row[6..8] != [0; 2] || row[36..] != [0; 4] {
            return Err(CoverageError::NonzeroPadding(tile));
        }
        let read16 = |at: usize| u16::from_le_bytes([row[at], row[at + 1]]);
        let read32 =
            |at: usize| u32::from_le_bytes([row[at], row[at + 1], row[at + 2], row[at + 3]]);
        let cell = CellId {
            tile,
            row: read16(0),
            col: read16(2),
        };
        let idx = read16(4);
        FaceId::new(cell, idx)?;
        Ok(Self {
            cell,
            idx,
            slots: array::from_fn(|i| read32(8 + i * 4)),
            area_cm2: read32(32),
        })
    }
}

/// Authenticated per-tile inputs staged by the caller, in strict TileId order.
pub struct TileAtoms<'a> {
    pub tile: TileId,
    pub table: &'a [u8],
    pub stated_cm2: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub struct CellCoverage {
    pub cell: CellId,
    pub area_cm2: u32,
}

/// Validated coordinate-free faces. The caller owns source admission, root
/// verification and selection of the complete set of tiles for its question.
#[derive(Debug)]
pub struct CoverageIndex<'a> {
    atoms: Vec<CoverageAtom>,
    dictionaries: &'a CoverageDictionaries,
}

impl<'a> CoverageIndex<'a> {
    /// Reads only the atom tables, not the entire sealed Landbase artifact.
    pub fn decode(
        tile_cells: u16,
        dictionaries: &'a CoverageDictionaries,
        tiles: &[TileAtoms<'_>],
    ) -> Result<Self, CoverageError> {
        if !(1..=1024).contains(&tile_cells) {
            return Err(CoverageError::InvalidGrid);
        }
        let mut atoms = Vec::new();
        let mut previous_tile = None;
        for input in tiles {
            if !valid_tile(input.tile) {
                return Err(CoverageError::InvalidTile(input.tile));
            }
            if previous_tile.is_some_and(|t| t >= input.tile) {
                return Err(CoverageError::TileOrder(input.tile));
            }
            previous_tile = Some(input.tile);
            let start = atoms.len();
            let (header, body) = input
                .table
                .split_at_checked(6)
                .ok_or(CoverageError::InvalidTable(input.tile))?;
            let count = u32::from_le_bytes(header[2..6].try_into().unwrap()) as usize;
            let (rows, remainder) = body.as_chunks::<40>();
            if header[..2] != [1, 0] || rows.len() != count || !remainder.is_empty() {
                return Err(CoverageError::InvalidTable(input.tile));
            }
            if rows.is_empty() {
                return Err(CoverageError::EmptyTile(input.tile));
            }
            let mut previous_face = None;
            for row in rows {
                let atom = CoverageAtom::decode_row(input.tile, row)?;
                if atom.cell.row >= tile_cells || atom.cell.col >= tile_cells {
                    return Err(CoverageError::InvalidFaceKey {
                        cell: atom.cell,
                        idx: atom.idx,
                    });
                }
                let key = (atom.cell, atom.idx);
                if previous_face.is_some_and(|prior| prior >= key) {
                    return Err(CoverageError::FaceOrder {
                        cell: atom.cell,
                        idx: atom.idx,
                    });
                }
                previous_face = Some(key);
                for (layer, &slot) in atom.slots.iter().enumerate() {
                    if slot as usize >= dictionaries.0[layer].len() {
                        return Err(CoverageError::InvalidSlot {
                            cell: atom.cell,
                            layer,
                            slot,
                        });
                    }
                }
                atoms.push(atom);
            }
            check_tile_area(input, &atoms[start..])?;
        }
        Ok(Self {
            atoms,
            dictionaries,
        })
    }

    /// Distinct connected faces remain visible even when their memberships agree.
    pub fn atoms(&self, cell: CellId) -> Known<&[CoverageAtom]> {
        let start = self.atoms.partition_point(|a| a.cell < cell);
        let count = self.atoms[start..].partition_point(|a| a.cell == cell);
        if count == 0 {
            return Known::Unknown(UnknownWhy::NoEvidence);
        }
        Known::Is(&self.atoms[start..start + count])
    }

    /// Area by cell of the union, counting each matching face exactly once.
    pub fn union_coverage(&self, units: &[UnitRef]) -> Known<Vec<CellCoverage>> {
        let mut missing: BTreeSet<_> = units.iter().collect();
        if missing.is_empty() {
            return Known::Is(Vec::new());
        }
        // Resolve membership once per dictionary set. Keep track of which
        // matching sets actually have positive area on the supplied tiles.
        let matches: [Vec<bool>; 6] = array::from_fn(|layer| {
            self.dictionaries.0[layer]
                .iter()
                .map(|set| set.iter().any(|unit| missing.contains(unit)))
                .collect()
        });
        let mut seen: [Vec<bool>; 6] = array::from_fn(|i| vec![false; matches[i].len()]);
        let mut cells = Vec::new();
        for faces in self.atoms.chunk_by(|a, b| a.cell == b.cell) {
            let mut area_cm2 = 0;
            for atom in faces {
                let mut matched = false;
                for (layer, &slot) in atom.slots.iter().enumerate() {
                    let index = slot as usize;
                    if atom.area_cm2 > 0 && matches[layer][index] {
                        seen[layer][index] = true;
                        matched = true;
                    }
                }
                if matched {
                    area_cm2 += atom.area_cm2;
                }
            }
            if area_cm2 != 0 {
                cells.push(CellCoverage {
                    cell: faces[0].cell,
                    area_cm2,
                });
            }
        }
        for (layer, slots) in seen.iter().enumerate() {
            for (slot, &present) in slots.iter().enumerate() {
                if present {
                    for unit in &self.dictionaries.0[layer][slot] {
                        missing.remove(unit);
                    }
                }
            }
        }
        if missing.is_empty() {
            Known::Is(cells)
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
    }
}

fn check_tile_area(input: &TileAtoms<'_>, atoms: &[CoverageAtom]) -> Result<(), CoverageError> {
    let mut tile_cm2 = 0;
    for faces in atoms.chunk_by(|a, b| a.cell == b.cell) {
        let cell = faces[0].cell;
        if faces.iter().all(|a| a.slots == [0; 6]) {
            return Err(CoverageError::NoDataCell(cell));
        }
        let observed_cm2 = faces.iter().map(|a| u64::from(a.area_cm2)).sum();
        if observed_cm2 != 9_000_000 {
            return Err(CoverageError::CellArea { cell, observed_cm2 });
        }
        tile_cm2 += observed_cm2;
    }
    if input.stated_cm2 != tile_cm2 {
        return Err(CoverageError::TileArea {
            tile: input.tile,
            observed_cm2: tile_cm2,
            stated_cm2: input.stated_cm2,
        });
    }
    Ok(())
}

mod reconcile;
mod topology;
pub use reconcile::{AreaError, Coverage, UnitArea, projection_bound_cm2};
pub use topology::{
    Counted, DEFAULT_FRAGMENTED_BOUND, DateSource, KindTag, ReclassifyCheck, SourceRole,
    TopologyEdition, TopologyError, UnitError, WEDGE_EDITION_ID, adjacent_under, counts,
    default_units, filter_pre_horizon, is_fragmented, is_inferred, opened_at_from,
    opening_components, reclassify_check, stand_footprints, topology_knownness_for_source,
    true_bearing_ddeg, try_opened_at_from, validate_face_map, validate_opening_evidence,
    validate_refine_face_op, validate_units,
};

fn check_optional_bearing(bearing_ddeg: Option<u16>) -> Result<(), LandbaseTypeError> {
    if let Some(b) = bearing_ddeg
        && b >= 3600
    {
        return Err(LandbaseTypeError::AngleOutOfRange(b));
    }
    Ok(())
}

/// Disturbance agent code (§13.4, §21; re-exported at `fforest_landbase::AgentCode`).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AgentCode(pub String);

/// Evidence-typed opening cause (§13.4; cause is evidence, never inference, `INV-LB-10`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpeningKind {
    VerifiedClearcut,
    VerifiedPartialCut,
    VerifiedSalvage,
    NaturalDisturbance { agent: AgentCode },
    LcmsFastLossInferred,
    LandfireDisturbanceInferred,
}

/// On-property opening history record attached strictly before `horizon_start` (§13.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpeningRecord {
    pub unit: UnitRef,
    pub footprint: FootprintRef,
    pub opened_at: Known<ForestTime>,
    pub kind: OpeningKind,
    pub evidence: EvidenceRef,
}

/// Off-property opening record within the adjacency gap band (§13.4, `B3D-WP-04-21`, `-04`).
///
/// Field order: `id`, `footprint`, `area` (m², scale 4 = integer cm²), `opened_at`, `kind`.
/// Carries **no** parcel, owner, or neighbour identity (`INV-DATA-2`, `INV-LB-10`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalOpening {
    pub id: ExternalOpeningId,
    pub footprint: FootprintRef,
    pub area: ExactQty,
    pub opened_at: Known<ForestTime>,
    pub kind: OpeningKind,
}

impl ExternalOpening {
    /// Construct after verifying `area` is `ExactQty` in `m²` (`MeasUnit(8)`) at scale `4`.
    pub fn new(
        id: ExternalOpeningId,
        footprint: FootprintRef,
        area: ExactQty,
        opened_at: Known<ForestTime>,
        kind: OpeningKind,
    ) -> Result<Self, LandbaseTypeError> {
        check_exact_qty("ExternalOpening.area", &area, UNIT_SQUARE_METRE, 4)?;
        Ok(Self {
            id,
            footprint,
            area,
            opened_at,
            kind,
        })
    }
}

/// Unit-level topology adjacency row (§13.4, `B3D-WP-04-73`).
///
/// `bearing_ddeg` is the true-north bearing of `a`'s outward normal in decidegrees (`0..3600`),
/// or `None` when the summed outward normal is zero (never a sentinel `0`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Adjacency {
    pub a: UnitRef,
    pub b: UnitRef,
    pub shared_edge_mm: u64,
    pub corner_contact: bool,
    pub gap_mm: u64,
    pub bearing_ddeg: Option<u16>,
}

impl Adjacency {
    pub fn new(
        a: UnitRef,
        b: UnitRef,
        shared_edge_mm: u64,
        corner_contact: bool,
        gap_mm: u64,
        bearing_ddeg: Option<u16>,
    ) -> Result<Self, LandbaseTypeError> {
        if a == b {
            return Err(LandbaseTypeError::SelfAdjacency);
        }
        check_optional_bearing(bearing_ddeg)?;
        Ok(Self {
            a,
            b,
            shared_edge_mm,
            corner_contact,
            gap_mm,
            bearing_ddeg,
        })
    }
}

/// Connected-face topology incidence row (`FS-01`, §13.4, `B3D-WP-04-73`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FaceIncidence {
    pub a: FaceId,
    pub b: FaceId,
    pub shared_edge_mm: u64,
    pub corner_contact: bool,
    pub gap_mm: u64,
    pub bearing_ddeg: Option<u16>,
    pub edition: RuleEditionId,
}

impl FaceIncidence {
    pub fn new(
        a: FaceId,
        b: FaceId,
        shared_edge_mm: u64,
        corner_contact: bool,
        gap_mm: u64,
        bearing_ddeg: Option<u16>,
        edition: RuleEditionId,
    ) -> Result<Self, LandbaseTypeError> {
        if a == b {
            return Err(LandbaseTypeError::SelfAdjacency);
        }
        check_optional_bearing(bearing_ddeg)?;
        Ok(Self {
            a,
            b,
            shared_edge_mm,
            corner_contact,
            gap_mm,
            bearing_ddeg,
            edition,
        })
    }
}

/// Sealed GIS area fact (`m²`, scale 4 = integer cm²; `INV-LB-2`, `B3D-WP-04-25`).
///
/// Stores a geometric fact and its projection error bound, never a `Claim` body or deed area.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AreaGis {
    pub area: ExactQty,
    pub bound: ExactQty,
    pub class: EvidenceClass,
}

impl AreaGis {
    pub fn new(
        area: ExactQty,
        bound: ExactQty,
        class: EvidenceClass,
    ) -> Result<Self, LandbaseTypeError> {
        check_exact_qty("AreaGis.area", &area, UNIT_SQUARE_METRE, 4)?;
        check_exact_qty("AreaGis.bound", &bound, UNIT_SQUARE_METRE, 4)?;
        Ok(Self { area, bound, class })
    }
}

/// Artifact-scoped harvest unit composed of one or more stands (§13.4, `B3D-WP-04-25`).
///
/// `area` is the `area_gis` fact, never a `Claim` or legal acreage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestUnit {
    pub id: UnitId,
    pub stands: Vec<StandId>,
    pub area: AreaGis,
}

// ---------------------------------------------------------------------------
// Canonical P-8 impls for LandbaseAmendment trailer types (BD-121)
// ---------------------------------------------------------------------------

impl Canonical for FaceId {
    fn to_value(&self) -> Value {
        Value::Int(i128::from(self.0))
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        Ok(Self(u64::from_value(value)?))
    }
}

impl Canonical for UnitRef {
    fn to_value(&self) -> Value {
        let (kind, id) = match self {
            Self::Stand(s) => ("Stand", s.as_str()),
            Self::Parcel(s) => ("Parcel", s.as_str()),
            Self::Smz(s) => ("Smz", s.as_str()),
            Self::Soil(s) => ("Soil", s.as_str()),
            Self::Road(s) => ("Road", s.as_str()),
            Self::ExternalOpening(s) => ("ExternalOpening", s.as_str()),
        };
        obj([("id", Value::str(id)), ("kind", Value::str(kind))])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["id", "kind"])?;
        let kind = String::from_value(value.get("kind").expect("validated"))?;
        let id = String::from_value(value.get("id").expect("validated"))?;
        let err = |_| CanonicalError::new(0, "invalid UnitRef identifier");
        match kind.as_str() {
            "Stand" => StandId::new(id).map(Self::Stand).map_err(err),
            "Parcel" => ParcelId::new(id).map(Self::Parcel).map_err(err),
            "Smz" => SmzId::new(id).map(Self::Smz).map_err(err),
            "Soil" => SoilComponentId::new(id).map(Self::Soil).map_err(err),
            "Road" => EdgeId::new(id).map(Self::Road).map_err(err),
            "ExternalOpening" => ExternalOpeningId::new(id)
                .map(Self::ExternalOpening)
                .map_err(err),
            _ => Err(CanonicalError::new(0, "unknown UnitRef kind")),
        }
    }
}

impl Canonical for AgentCode {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        Ok(Self(String::from_value(value)?))
    }
}

impl Canonical for OpeningKind {
    fn to_value(&self) -> Value {
        match self {
            Self::VerifiedClearcut => obj([("kind", Value::str("VerifiedClearcut"))]),
            Self::VerifiedPartialCut => obj([("kind", Value::str("VerifiedPartialCut"))]),
            Self::VerifiedSalvage => obj([("kind", Value::str("VerifiedSalvage"))]),
            Self::NaturalDisturbance { agent } => obj([
                ("agent", agent.to_value()),
                ("kind", Value::str("NaturalDisturbance")),
            ]),
            Self::LcmsFastLossInferred => obj([("kind", Value::str("LcmsFastLossInferred"))]),
            Self::LandfireDisturbanceInferred => {
                obj([("kind", Value::str("LandfireDisturbanceInferred"))])
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let kind = String::from_value(
            value
                .get("kind")
                .ok_or_else(|| CanonicalError::new(0, "OpeningKind missing kind"))?,
        )?;
        match kind.as_str() {
            "VerifiedClearcut" => {
                require_fields(value, &["kind"])?;
                Ok(Self::VerifiedClearcut)
            }
            "VerifiedPartialCut" => {
                require_fields(value, &["kind"])?;
                Ok(Self::VerifiedPartialCut)
            }
            "VerifiedSalvage" => {
                require_fields(value, &["kind"])?;
                Ok(Self::VerifiedSalvage)
            }
            "NaturalDisturbance" => {
                require_fields(value, &["agent", "kind"])?;
                Ok(Self::NaturalDisturbance {
                    agent: AgentCode::from_value(value.get("agent").expect("validated"))?,
                })
            }
            "LcmsFastLossInferred" => {
                require_fields(value, &["kind"])?;
                Ok(Self::LcmsFastLossInferred)
            }
            "LandfireDisturbanceInferred" => {
                require_fields(value, &["kind"])?;
                Ok(Self::LandfireDisturbanceInferred)
            }
            _ => Err(CanonicalError::new(0, "unknown OpeningKind")),
        }
    }
}

impl Canonical for OpeningRecord {
    fn to_value(&self) -> Value {
        obj([
            ("evidence", self.evidence.to_value()),
            ("footprint", self.footprint.to_value()),
            ("kind", self.kind.to_value()),
            ("opened_at", self.opened_at.to_value()),
            ("unit", self.unit.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["evidence", "footprint", "kind", "opened_at", "unit"],
        )?;
        Ok(Self {
            unit: UnitRef::from_value(value.get("unit").expect("validated"))?,
            footprint: FootprintRef::from_value(value.get("footprint").expect("validated"))?,
            opened_at: Known::<ForestTime>::from_value(value.get("opened_at").expect("validated"))?,
            kind: OpeningKind::from_value(value.get("kind").expect("validated"))?,
            evidence: EvidenceRef::from_value(value.get("evidence").expect("validated"))?,
        })
    }
}

// ---------------------------------------------------------------------------
// BD-122: INV-LB-1 conservation & INV-LB-2 area-role checks (B3D-WP-04-25)
// ---------------------------------------------------------------------------

/// Compute the outward projection-distortion error bound (`B3D-WP-04-25`) in `m²` at scale `4`
/// (mantissa integer cm²): `ceil(A * ((10^6 + p)^2 - 10^12) / 10^12)` in `u128` arithmetic.
///
/// # Panics
/// Panics only if `area` is negative, not in `m²` scale `4`, or exceeds `u64::MAX` cm².
pub fn area_bound(area: &ExactQty, projection_ppm: u32) -> ExactQty {
    assert_eq!(area.unit, UNIT_SQUARE_METRE, "area_bound expects m²");
    assert_eq!(area.scale, 4, "area_bound expects scale 4 (cm² mantissa)");
    let a_cm2 = u64::try_from(area.mantissa).expect("non-negative u64 cm² area");
    let b_cm2 = projection_bound_cm2(a_cm2, projection_ppm).expect("projection bound fits in u64");
    ExactQty::new(i128::from(b_cm2), 4, UNIT_SQUARE_METRE)
}

/// Verify that an [`AreaGis`] evidence class matches the artifact's [`Producer`] and pinned
/// [`LandbaseId`] (`INV-LB-2`, `INV-LB-8`, `B3D-WP-04-25`, `-101`).
///
/// Refuses `FFOREST-REF-134` (`AreaClassMerge`, exit 3) on deed classes (`Assertion`, `Elicited`),
/// producer/class mismatches, or a `Transferred` AOA belonging to another artifact.
pub fn check_area_gis_class(
    producer: &Producer,
    landbase_id: &LandbaseId,
    class: &EvidenceClass,
) -> Result<(), Refusal> {
    match (producer, class) {
        (Producer::FforestGeo { .. }, EvidenceClass::Derived) => Ok(()),
        (Producer::ExternalOracle { .. }, EvidenceClass::Transferred { aoa }) => {
            if *aoa == aoa_for_landbase(landbase_id) {
                Ok(())
            } else {
                Err(ref134("wrong_oracle_aoa"))
            }
        }
        (_, EvidenceClass::Assertion) => Err(ref134("assertion_substituted_for_area_gis")),
        (_, EvidenceClass::Elicited) => Err(ref134("elicited_substituted_for_area_gis")),
        (Producer::FforestGeo { .. }, EvidenceClass::Transferred { .. }) => {
            Err(ref134("transferred_area_under_fforest_geo"))
        }
        (Producer::ExternalOracle { .. }, EvidenceClass::Derived) => {
            Err(ref134("derived_area_under_external_oracle"))
        }
        _ => Err(ref134("disallowed_evidence_class_for_area_gis")),
    }
}

pub(crate) fn check_area_gis_bound(
    unit_label: &str,
    area: &AreaGis,
    projection_ppm: u32,
    prod: &str,
) -> Result<(), Refusal> {
    let a_cm2 = u64::try_from(area.area.mantissa).map_err(|_| {
        ref130_area_bound(unit_label, 0, u64::MAX, prod)
    })?;
    let expected = projection_bound_cm2(a_cm2, projection_ppm)
        .map_err(|_| ref130_area_bound(unit_label, u64::MAX, 0, prod))?;
    let found = u64::try_from(area.bound.mantissa)
        .map_err(|_| ref130_area_bound(unit_label, expected, u64::MAX, prod))?;
    if area.bound.unit != UNIT_SQUARE_METRE || area.bound.scale != 4 || found != expected {
        return Err(ref130_area_bound(unit_label, expected, found, prod));
    }
    Ok(())
}

fn ref130_c1(cell: CellId, expected: u64, found: u64, prod: &str) -> Refusal {
    Refusal::at(
        REF_130,
        format!(
            "landbase.130/C1/tile={},{}/cell={},{}/expected={expected}/found={found}/producer={prod}",
            cell.tile.y, cell.tile.x, cell.row, cell.col
        ),
    )
    .expect("built-in REF_130 C1 locator")
}

fn ref130_c2(cell: CellId, expected: u64, found: u64, prod: &str) -> Refusal {
    Refusal::at(
        REF_130,
        format!(
            "landbase.130/C2/tile={},{}/cell={},{}/expected={expected}/found={found}/producer={prod}",
            cell.tile.y, cell.tile.x, cell.row, cell.col
        ),
    )
    .expect("built-in REF_130 C2 locator")
}

fn ref130_c3(unit_label: &str, expected: u64, found: u64, prod: &str) -> Refusal {
    let tok = sanitize_token(unit_label);
    Refusal::at(
        REF_130,
        format!(
            "landbase.130/C3/unit={tok}/expected={expected}/found={found}/producer={prod}"
        ),
    )
    .expect("built-in REF_130 C3 locator")
}

fn ref130_c4(tile: TileId, expected: u64, found: u64, prod: &str) -> Refusal {
    Refusal::at(
        REF_130,
        format!(
            "landbase.130/C4/tile={},{}/expected={expected}/found={found}/producer={prod}",
            tile.y, tile.x
        ),
    )
    .expect("built-in REF_130 C4 locator")
}

fn ref130_area_bound(unit_label: &str, expected: u64, found: u64, prod: &str) -> Refusal {
    let tok = sanitize_token(unit_label);
    Refusal::at(
        REF_130,
        format!(
            "landbase.130/area_bound/unit={tok}/expected={expected}/found={found}/producer={prod}"
        ),
    )
    .expect("built-in REF_130 area_bound locator")
}

/// Check `INV-LB-1` integer-cm² conservation (`C1`–`C4`) on a structurally decoded
/// [`LandbaseArtifact`] (`BD-122`; shared with producer stage-10 seal).
///
/// Reports the first failure in canonical order (tiles ascending, cells ascending, units
/// ascending) as `FFOREST-REF-130` (exit 8) naming the identity (`C1`–`C4`), expected and found
/// integer cm², tile/cell locator, and `manifest.producer`.
pub fn check_inv_lb1(a: &LandbaseArtifact) -> Result<(), Refusal> {
    let prod = producer_token(&a.manifest.producer);
    let cell_side_cm = u64::from(a.manifest.cell_m) * 100;
    let expected_cell_cm2 = cell_side_cm
        .checked_mul(cell_side_cm)
        .ok_or_else(|| ref130_c4(TileId { y: 0, x: 0 }, 0, 0, &prod))?;
    let t = &a.tables;

    let mut actual_cov = t.coverage.iter().peekable();
    let mut unit_totals = BTreeMap::<UnitRef, u64>::new();
    let mut tile_totals = Vec::<(TileId, u64)>::with_capacity(t.atoms.len());

    // C1 (cell conservation), C2 (unit-per-cell coverage), and per-cell C4 (layer union).
    for group in &t.atoms {
        if group.atoms.is_empty() {
            return Err(ref130_c4(group.tile, expected_cell_cm2, 0, &prod));
        }
        let mut tile_sum: u64 = 0;
        for faces in group.atoms.chunk_by(|x, y| x.cell == y.cell) {
            let cell = faces[0].cell;
            if faces.iter().all(|f| f.slots == [0; 6]) {
                return Err(ref130_c1(cell, expected_cell_cm2, 0, &prod));
            }
            let cell_sum: u64 = faces.iter().map(|f| u64::from(f.area_cm2)).sum();
            if cell_sum != expected_cell_cm2 {
                return Err(ref130_c1(cell, expected_cell_cm2, cell_sum, &prod));
            }
            tile_sum = tile_sum
                .checked_add(cell_sum)
                .ok_or_else(|| ref130_c4(group.tile, u64::MAX, tile_sum, &prod))?;

            // C4 per-cell per-layer union identity: sum(slot_k != 0) == cell_area - sum(slot_k == 0).
            for layer in 0..6 {
                let occupied: u64 = faces
                    .iter()
                    .filter(|f| f.slots[layer] != 0)
                    .map(|f| u64::from(f.area_cm2))
                    .sum();
                let empty: u64 = faces
                    .iter()
                    .filter(|f| f.slots[layer] == 0)
                    .map(|f| u64::from(f.area_cm2))
                    .sum();
                if occupied != expected_cell_cm2.saturating_sub(empty) {
                    return Err(ref130_c4(
                        group.tile,
                        expected_cell_cm2.saturating_sub(empty),
                        occupied,
                        &prod,
                    ));
                }
            }

            // C2: expected positive (cell, unit) coverage rows.
            let mut expected_cov = BTreeMap::<UnitRef, u64>::new();
            for face in faces.iter().filter(|f| f.area_cm2 > 0) {
                let area = u64::from(face.area_cm2);
                for id in &t.dict_stand[face.slots[0] as usize] {
                    *expected_cov.entry(UnitRef::Stand(id.clone())).or_default() += area;
                }
                for id in &t.dict_parcel[face.slots[1] as usize] {
                    *expected_cov.entry(UnitRef::Parcel(id.clone())).or_default() += area;
                }
                for id in &t.dict_smz[face.slots[2] as usize] {
                    *expected_cov.entry(UnitRef::Smz(id.clone())).or_default() += area;
                }
                for id in &t.dict_soil[face.slots[3] as usize] {
                    *expected_cov.entry(UnitRef::Soil(id.clone())).or_default() += area;
                }
                for id in &t.dict_road[face.slots[4] as usize] {
                    *expected_cov.entry(UnitRef::Road(id.clone())).or_default() += area;
                }
                for id in &t.dict_external_opening[face.slots[5] as usize] {
                    *expected_cov
                        .entry(UnitRef::ExternalOpening(id.clone()))
                        .or_default() += area;
                }
            }
            // Reject any stray coverage row strictly before this cell.
            if let Some(row) = actual_cov.peek()
                && row.cell < cell
            {
                return Err(ref130_c2(row.cell, 0, u64::from(row.area_cm2), &prod));
            }
            for (unit, exp_sum) in expected_cov {
                match actual_cov.peek() {
                    Some(row) if row.cell == cell && row.unit == unit => {
                        let found = u64::from(row.area_cm2);
                        if found != exp_sum || found == 0 {
                            return Err(ref130_c2(cell, exp_sum, found, &prod));
                        }
                        actual_cov.next();
                    }
                    Some(row) if row.cell == cell && row.unit < unit => {
                        return Err(ref130_c2(cell, 0, u64::from(row.area_cm2), &prod));
                    }
                    _ => return Err(ref130_c2(cell, exp_sum, 0, &prod)),
                }
                if matches!(unit, UnitRef::Stand(_) | UnitRef::Parcel(_)) {
                    let tot = unit_totals.entry(unit).or_default();
                    *tot = tot
                        .checked_add(exp_sum)
                        .ok_or_else(|| ref130_c4(group.tile, u64::MAX, *tot, &prod))?;
                }
            }
            if let Some(row) = actual_cov.peek()
                && row.cell == cell
            {
                return Err(ref130_c2(cell, 0, u64::from(row.area_cm2), &prod));
            }
        }
        tile_totals.push((group.tile, tile_sum));
    }

    if let Some(extra) = actual_cov.next() {
        return Err(ref130_c2(extra.cell, 0, u64::from(extra.area_cm2), &prod));
    }

    // C3: Stand and Parcel `areas` totals match Σ matching atoms.
    let mut area_iter = t.areas.iter().peekable();
    for (unit, &exp_cm2) in &unit_totals {
        let label = unit_ref_label(unit);
        match area_iter.peek() {
            Some(row) if &row.unit == unit => {
                let found = u64::try_from(row.area.area.mantissa).unwrap_or(u64::MAX);
                if found != exp_cm2 {
                    return Err(ref130_c3(&label, exp_cm2, found, &prod));
                }
                area_iter.next();
            }
            Some(row) if &row.unit < unit => {
                let extra_label = unit_ref_label(&row.unit);
                let found = u64::try_from(row.area.area.mantissa).unwrap_or(u64::MAX);
                return Err(ref130_c3(&extra_label, 0, found, &prod));
            }
            _ => return Err(ref130_c3(&label, exp_cm2, 0, &prod)),
        }
    }
    if let Some(extra) = area_iter.next() {
        let extra_label = unit_ref_label(&extra.unit);
        let found = u64::try_from(extra.area.area.mantissa).unwrap_or(u64::MAX);
        return Err(ref130_c3(&extra_label, 0, found, &prod));
    }

    // C3: Each HarvestUnit's AreaGis equals the exact Σ over its constituent stands (counting
    // shared faces once via atom sets).
    for hu in &t.harvest_units {
        let label = format!("Unit:{}", hu.id.0);
        let stand_set: BTreeSet<&str> = hu.stands.iter().map(StandId::as_str).collect();
        let matching: Vec<bool> = t
            .dict_stand
            .iter()
            .map(|set| set.iter().any(|s| stand_set.contains(s.as_str())))
            .collect();
        let mut exp_cm2: u64 = 0;
        for group in &t.atoms {
            for atom in &group.atoms {
                if matching[atom.slots[0] as usize] {
                    exp_cm2 = exp_cm2
                        .checked_add(u64::from(atom.area_cm2))
                        .ok_or_else(|| ref130_c3(&label, u64::MAX, exp_cm2, &prod))?;
                }
            }
        }
        let found = u64::try_from(hu.area.area.mantissa).unwrap_or(u64::MAX);
        if found != exp_cm2 {
            return Err(ref130_c3(&label, exp_cm2, found, &prod));
        }
    }

    // C4: One tile_sums row per stored tile matching recomputed u64 Σ stored atom areas.
    let mut ts_iter = t.tile_sums.iter().peekable();
    for (tile, exp_sum) in tile_totals {
        match ts_iter.peek() {
            Some(row) if row.tile == tile => {
                if row.area_cm2 != exp_sum {
                    return Err(ref130_c4(tile, exp_sum, row.area_cm2, &prod));
                }
                ts_iter.next();
            }
            Some(row) if row.tile < tile => {
                return Err(ref130_c4(row.tile, 0, row.area_cm2, &prod));
            }
            _ => return Err(ref130_c4(tile, exp_sum, 0, &prod)),
        }
    }
    if let Some(extra) = ts_iter.next() {
        return Err(ref130_c4(extra.tile, 0, extra.area_cm2, &prod));
    }

    Ok(())
}

/// Specific cause explaining why a guarded read raised `FFOREST-REF-136` (`TopologyUnknown`,
/// exit 3; `BD-123`, `INV-LB-7`, `INV-LB-10`, `B3D-WP-04-28`, `-39`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnknownCause {
    /// Unit lacks terrain evidence or world lacks approved `TerrainThresholds` (`OPEN-LB-3`).
    Terrain,
    /// Unit slope `p90` lies within `slope_err_permille` of a deciding threshold (`B3D-WP-04-69`).
    TerrainIndeterminate,
    /// Opening history is unknown or `since` precedes the unit's `openings_known_from` (`OPEN-LB-4`).
    Openings { since: ForestTime },
    /// An [`OpeningRecord`] carries `opened_at = Known::Unknown(_)` (`OPEN-LB-4`).
    OpenedAt,
    /// Unit topology/adjacency knownness is `Unknown` (`INV-LB-7`).
    Topology,
    /// Inferred disturbance opening is `Indeterminate` under a harvest-only edition (`INV-LB-10`).
    InferredUnderHarvestOnly,
}

/// Construct a deterministic `FFOREST-REF-136` (`TopologyUnknown`, exit 3) refusal for `unit`
/// (`BD-123`, shared with `BD-127` for `INV-LB-10`).
///
/// Below M1 `fix_cmd` renders `None`, `fix_hint` is `"supply owner cut records as ops in an
/// FMT-LBAMEND-1 file, or accept the block"`, `requires_input` is `[Arg { name: "--ops", kind: None }]`,
/// and `alternatives` is empty (`B3D-WP-04-06`, `-28`, `-93`).
pub fn refuse_136(
    lb: &crate::manifest::Landbase,
    unit: &UnitRef,
    cause: UnknownCause,
) -> Refusal {
    let cause_seg = match cause {
        UnknownCause::Terrain => "terrain".to_owned(),
        UnknownCause::TerrainIndeterminate => "terrain_indeterminate".to_owned(),
        UnknownCause::Openings { since } => format!("openings_since={}", since.as_micros()),
        UnknownCause::OpenedAt => "opened_at".to_owned(),
        UnknownCause::Topology => "topology".to_owned(),
        UnknownCause::InferredUnderHarvestOnly => "inferred_under_harvest_only".to_owned(),
    };
    let u_tok = crate::manifest::sanitize_token(&crate::manifest::unit_ref_label(unit));
    let loc = format!(
        "landbase.136/{}/{u_tok}/{cause_seg}",
        lb.id().0.to_hex()
    );
    Refusal::at(fforest_core::refusal::REF_136, loc)
        .expect("registered REF_136 with sanitized landbase.136 locator")
}

/// Prohibited fine-scale Landbase target of an FIA plot-recovery join (`BD-124`, `INV-LB-4`,
/// `INV-DATA-2`, `ADR-DATA-05`, `B3D-WP-04-30`; 7 U.S.C. § 2276).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlotJoinTarget {
    Imagery,
    Lidar,
    Pixel(CellId),
    Parcel(ParcelId),
    Stand(StandId),
}

/// Always refuses `FFOREST-REF-252` (`StatutoryConfidentialityJoin`, exit 7) for any attempt to
/// match an FIA plot to imagery, lidar, a pixel, a parcel, or a stand (`BD-124`, `INV-LB-4`,
/// `B3D-WP-04-30`).
///
/// Never takes a plot identifier and never embeds the target's cell coordinates, parcel id, or
/// stand id in the returned refusal (`INV-DATA-2`: zero protected tokens).
pub fn refuse_plot_recovery(target: PlotJoinTarget) -> Refusal {
    let kind = match target {
        PlotJoinTarget::Imagery => "imagery",
        PlotJoinTarget::Lidar => "lidar",
        PlotJoinTarget::Pixel(_) => "pixel",
        PlotJoinTarget::Parcel(_) => "parcel",
        PlotJoinTarget::Stand(_) => "stand",
    };
    Refusal::at(
        fforest_core::refusal::REF_252,
        format!("landbase.252/{kind}"),
    )
    .expect("registered REF_252 with fixed target-kind locator")
}

struct EmptySupportAtoms;

impl fforest_claim::claim::support::SupportAtoms for EmptySupportAtoms {
    fn atoms(
        &self,
        _landbase: LandbaseId,
        _unit: &fforest_claim::claim::support::SpatialSupport,
        _at: &fforest_claim::claim::support::TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        Known::Unknown(UnknownWhy::NoEvidence)
    }
}

fn refuse_120_for_fuzzed(point: &fforest_claim::claim::support::FuzzedPoint) -> Refusal {
    let loc = match point.coarse() {
        fforest_claim::claim::support::CoarseSupport::County(fips) => {
            format!("landbase.120/county={}", fips.as_str())
        }
        fforest_claim::claim::support::CoarseSupport::Grid { grid, cell } => {
            let g_tok = crate::manifest::sanitize_token(&grid.0);
            format!("landbase.120/grid={g_tok}/cell={cell}")
        }
    };
    Refusal::at(fforest_core::refusal::REF_120, loc)
        .expect("registered REF_120 with sanitized coarse-support locator")
}

/// Fuzz-floor resolution guard (`BD-124`, `INV-LB-4`, `INV-SUP-3`, `B3D-WP-04-30`, `-55`).
///
/// Delegates to `BD-043`'s single lawful-target rule in `fforest_claim::claim::support::check`
/// whenever `from` is a `SpatialSupport::FuzzedPoint`. Refuses `FFOREST-REF-120` (exit 3),
/// naming the point's coarse support (`County <fips>` or `grid <id> cell <n>`), for any target
/// finer than or incompatible with `from`'s coarse support. Never substitutes `252`, and returns
/// `Ok(())` for every non-`FuzzedPoint` `from` (leaving `102`/`103`/`119` to `BD-043`).
pub fn check_support_resolution(
    from: &fforest_claim::claim::support::SpatialSupport,
    to: &fforest_claim::claim::support::SpatialSupport,
) -> Result<(), Refusal> {
    use fforest_claim::claim::support::{
        Additivity, ExtBy, Operand, SpatialSupport, Support, SupportOp, TemporalSupport, check,
    };
    use fforest_core::ids::{Digest32, MethodEditionId};
    use fforest_core::units::{BasisSet, BasisTag, MeasUnit, MeasurandId, QuantityKind};

    let SpatialSupport::FuzzedPoint(point) = from else {
        return Ok(());
    };

    let sentinel_lb = Some(LandbaseId(Digest32([0; 32])));
    let from_sup = Support {
        landbase: sentinel_lb,
        space: from.clone(),
        time: TemporalSupport::Atemporal,
        cluster: None,
    };
    let to_sup = Support {
        landbase: sentinel_lb,
        space: to.clone(),
        time: TemporalSupport::Atemporal,
        cluster: None,
    };
    let bases = BasisSet::from([BasisTag::OvenDry]);
    let measurand = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId("landbase-fuzz-guard".to_owned()),
        bases.clone(),
    )
    .expect("valid static guard measurand");
    let additivity = Additivity::Extensive { by: ExtBy::Mass };
    let evidence = EvidenceClass::Derived;
    let op = Operand {
        support: &from_sup,
        additivity: &additivity,
        measurand: &measurand,
        unit: MeasUnit(1),
        bases: &bases,
        evidence: &evidence,
    };
    match check(&[op], SupportOp::Join, Some(&to_sup), &EmptySupportAtoms, None) {
        Ok(_) => Ok(()),
        // BD-043 returns REF_120 for any finer/incompatible target (and REF_102
        // `sealed-world-mismatch` when pairing a FuzzedPoint with SealedWorld, which is also
        // outside the lawful target set per B3D-WP-01a-45).
        Err(_) => Err(refuse_120_for_fuzzed(point)),
    }
}

// ---------------------------------------------------------------------------
// BD-132: SupportAtoms, AmendmentProof, and per-world area_gis_claim leaf mint
// ---------------------------------------------------------------------------

impl fforest_claim::claim::support::SupportAtoms for crate::manifest::Landbase {
    fn atoms(
        &self,
        landbase: LandbaseId,
        unit: &fforest_claim::claim::support::SpatialSupport,
        _at: &fforest_claim::claim::support::TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        use fforest_claim::claim::support::SpatialSupport;

        if landbase != *self.id() {
            return Known::Unknown(UnknownWhy::NoEvidence);
        }
        let probe_cell = SpatialSupport::Cell(CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col: 0,
        });
        if check_support_resolution(unit, &probe_cell).is_err() {
            return Known::Unknown(UnknownWhy::NoEvidence);
        }
        match unit {
            SpatialSupport::Cell(c) => self.cell_atom_tuples(*c),
            SpatialSupport::Stand(s) => self.unit_atom_tuples(0, s.as_str()),
            SpatialSupport::Parcel(p) => self.unit_atom_tuples(1, p.as_str()),
            SpatialSupport::Smz(z) => self.unit_atom_tuples(2, z.as_str()),
            SpatialSupport::Unit(id) => self.harvest_unit_atom_tuples(*id),
            SpatialSupport::Ownership(_)
            | SpatialSupport::Basket(_)
            | SpatialSupport::County(_)
            | SpatialSupport::Region(_)
            | SpatialSupport::NonSpatial
            | SpatialSupport::FuzzedPoint(_)
            | SpatialSupport::SealedWorld { .. } => Known::Unknown(UnknownWhy::NoEvidence),
        }
    }
}

impl fforest_claim::claim::support::AmendmentProof for crate::manifest::Landbase {
    fn unchanged(
        &self,
        from: LandbaseId,
        to: LandbaseId,
        _unit: &fforest_claim::claim::support::SpatialSupport,
    ) -> Known<bool> {
        // M0 (B3D-WP-04-49): identical LandbaseId is unchanged; any distinct pair returns
        // Unknown(NoEvidence) so callers refuse 119 until M1 BD-140 reads amendment trailers.
        if from == to {
            Known::Is(true)
        } else {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
    }
}

struct ClaimMintCtx {
    world: fforest_core::ids::WorldKind,
    origin: fforest_core::ids::Principal,
    label: fforest_core::authz::Label,
}

fn mint_area_leaf_claim(
    lb: &crate::manifest::Landbase,
    ag: &AreaGis,
    space: fforest_claim::claim::support::SpatialSupport,
    subject_label: &str,
    transform: fforest_core::ids::Digest32,
    ctx: ClaimMintCtx,
) -> fforest_claim::claim::Claim {
    use fforest_claim::claim::interval::{
        ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
    };
    use fforest_claim::claim::provenance::ProvenanceNode;
    use fforest_claim::claim::representation::Representation;
    use fforest_claim::claim::support::{Additivity, ExtBy, Support, TemporalSupport};
    use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
    use fforest_claim::measurand::MeasurandFamily;
    use fforest_core::ids::{CELL_CLAIM, Digest32, MethodEditionId, SubjectRef};
    use fforest_core::kernelctl::DeterminismClass;
    use fforest_core::time::{
        RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
    };
    use fforest_core::units::{BasisSet, Interval, MeasurandId, QtySpec, QuantityKind, ValidityBox};

    let lo_m = ag.area.mantissa.saturating_sub(ag.bound.mantissa).max(0);
    let hi_m = ag
        .area
        .mantissa
        .checked_add(ag.bound.mantissa)
        .expect("AreaGis upper bound fits in i128");
    let lo = ExactQty::new(lo_m, 4, UNIT_SQUARE_METRE);
    let hi = ExactQty::new(hi_m, 4, UNIT_SQUARE_METRE);

    let h = lb.manifest().horizon_start;
    let h_end = h.checked_add_micros(1).unwrap_or(h);
    let target = Digest32::derive("FMT-LB-1/area-gis/target", subject_label.as_bytes());
    let population = lb.id().0;
    let conditioning = transform;
    let method = Digest32::derive("FMT-LB-1/area-gis/method", b"landbase.area_gis.v1");
    let interval = ClaimInterval::new(
        IntervalEnds::Closed { lo, hi },
        IntervalKind::Enclosure,
        None,
        IntervalMetadata {
            target,
            population,
            horizon: TimeInterval::new(h, h_end).expect("valid horizon interval"),
            conditioning,
            method,
            scope: IntervalScope::Marginal,
        },
        UNIT_SQUARE_METRE,
    )
    .expect("valid AreaGis enclosure interval");

    let prep = ProvenanceNode::from_edges(vec![], transform, vec![], vec![])
        .expect("leaf provenance node");
    let (provenance, provenance_spill) = prep.into_parts();
    let bases = BasisSet::new();
    let measurand = MeasurandId::new(
        QuantityKind::Area,
        MethodEditionId::new("landbase.area_gis.v1").expect("valid method id"),
        bases.clone(),
    )
    .expect("valid Area measurand");
    let valid = Interval::new(h, h_end).expect("valid interval");
    let bounds = TimeBounds::new(
        h,
        h_end,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .expect("valid TimeBounds");

    let draft = ClaimDraft {
        world: ctx.world,
        subject: SubjectRef(Digest32::derive(
            "FMT-LB-1/subject",
            subject_label.as_bytes(),
        )),
        measurand,
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: UNIT_SQUARE_METRE,
            bases,
            scale: Some(4),
        },
        support: Support {
            landbase: Some(*lb.id()),
            space,
            time: TemporalSupport::Atemporal,
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr: Representation::Interval(interval),
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: ValidityBox::new(vec![]).expect("empty validity box"),
        provenance,
        provenance_spill,
        confidentiality: ctx.label,
        origin: ctx.origin,
        forecast: None,
        time: TemporalStamp {
            valid,
            collected: None,
            available: bounds,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: 1,
                at: bounds,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };

    // §7.4 leaf capability restricted by `xtask check-caps` to `fforest-landbase::coverage`.
    let cap = TransformCap::leaf(transform, ag.class.clone(), false);
    Claim::new(draft, &[], cap).expect("sealed AreaGis leaf claim is always valid")
}

impl crate::manifest::Landbase {
    /// Mint an ephemeral per-world leaf `Claim` over `u`'s sealed [`AreaGis`] fact
    /// (`BD-132`, `B3D-WP-04-25`, `-64`, `-101`, `B3D-WP-00F-3`).
    ///
    /// Uses `TransformCap::leaf(transform, area_gis.class, false)` (`enclosure_certified = false`)
    /// with closed `IntervalKind::Enclosure` `[A - b, A + b]` (`m²`, scale `4`) and `Support`
    /// naming this `LandbaseId`. Never stored in the artifact; returns
    /// `Known::Unknown(UnknownWhy::NoEvidence)` when `u` has no `areas` row.
    pub fn area_gis_claim(
        &self,
        u: UnitRef,
        world: fforest_core::ids::WorldKind,
        origin: fforest_core::ids::Principal,
        label: fforest_core::authz::Label,
    ) -> Known<fforest_claim::claim::Claim> {
        use fforest_claim::claim::support::SpatialSupport;

        let space = match &u {
            UnitRef::Stand(s) => SpatialSupport::Stand(s.clone()),
            UnitRef::Parcel(p) => SpatialSupport::Parcel(p.clone()),
            UnitRef::Smz(z) => SpatialSupport::Smz(z.clone()),
            UnitRef::Soil(_) | UnitRef::Road(_) | UnitRef::ExternalOpening(_) => {
                return Known::Unknown(UnknownWhy::NoEvidence);
            }
        };
        let Known::Is(ag) = self.area_gis(&u) else {
            return Known::Unknown(UnknownWhy::NoEvidence);
        };
        let subject_label = unit_ref_label(&u);
        let transform = self.layer_transform_digest(&u);
        Known::Is(mint_area_leaf_claim(
            self,
            &ag,
            space,
            &subject_label,
            transform,
            ClaimMintCtx {
                world,
                origin,
                label,
            },
        ))
    }

    /// Mint an ephemeral per-world leaf `Claim` over a [`HarvestUnit`]'s sealed [`AreaGis`] fact
    /// (for §13.7 `inspect unit:` `LandbaseRow::Area`; `B3D-WP-04-25`, `-97`).
    pub fn harvest_unit_area_gis_claim(
        &self,
        id: UnitId,
        world: fforest_core::ids::WorldKind,
        origin: fforest_core::ids::Principal,
        label: fforest_core::authz::Label,
    ) -> Known<fforest_claim::claim::Claim> {
        use crate::LandbaseView;
        use fforest_claim::claim::support::SpatialSupport;

        let Known::Is(hu) = LandbaseView::harvest_unit(self, id) else {
            return Known::Unknown(UnknownWhy::NoEvidence);
        };
        let probe_unit = hu
            .stands
            .first()
            .map(|s| UnitRef::Stand(s.clone()))
            .unwrap_or_else(|| UnitRef::Stand(StandId("unit".to_owned())));
        let transform = self.layer_transform_digest(&probe_unit);
        let subject_label = format!("Unit:{}", id.0);
        Known::Is(mint_area_leaf_claim(
            self,
            &hu.area,
            SpatialSupport::Unit(id),
            &subject_label,
            transform,
            ClaimMintCtx {
                world,
                origin,
                label,
            },
        ))
    }
}
