//! FMT-LB-1 coverage atom tables for the M0 30 m grid, §13.4–13.5.
use fforest_core::ids::{
    CellId, EdgeId, ExternalOpeningId, ParcelId, SmzId, SoilComponentId, StandId, TileId, valid_key,
};
use fforest_core::units::{Known, UnknownWhy};
use std::{array, collections::BTreeSet, fmt};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum UnitRef {
    Stand(StandId),
    Parcel(ParcelId),
    Smz(SmzId),
    Soil(SoilComponentId),
    Road(EdgeId),
    ExternalOpening(ExternalOpeningId),
}

impl UnitRef {
    fn layer_and_name(&self) -> (usize, &str) {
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

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FaceId(u64);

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
pub use reconcile::{AreaError, Coverage, UnitArea, projection_bound_cm2};
