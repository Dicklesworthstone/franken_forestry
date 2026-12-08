//! Canonical binary `FMT-LB-1` 34-table codec and BLAKE3 root (`BD-121`; §13.4, `B3D-WP-04-01`,
//! `-08`, `-21`, `-22`, `-23`, `-24`, `-27`, `-36`, `-37`, `-38`, `-61`, `-64`, `-70`, `-72`,
//! `-91`, `-100`, `-101`, `B3D-FINAL-04`).
//!
//! Pure over bytes: no filesystem, clock, environment, or network access (`INV-CX-1`).
//! Every integer is fixed-width little-endian; no `usize` widths or floats ever enter the wire.
//! Every tagged field is `1 + widest_arm` bytes with shorter arms zero-filled and verified on
//! decode (`B3D-WP-04-100`). Every one of the 34 table keys is always present in the directory
//! and root preimage, even when empty. Any structural, encoding, padding, key-order, digest,
//! root, or trailer defect returns `FFOREST-REF-130` (exit 8) without panicking.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::cas;
use fforest_core::data_contract::EcoUnitCode;
use fforest_core::ids::{
    AoaId, CellId, Digest32, EdgeId, EvidenceRef, ExternalOpeningId, FootprintGranularity,
    FootprintRef, LandbaseId, MarketNodeId, NodeId, ParcelId, ProvenanceRef, SmzId,
    SoilComponentId, SourceRef, StandId, TileId, UnitId, valid_key,
};
use fforest_core::refusal::{REF_130, REF_134, Refusal};
use fforest_core::time::{ForestTime, SeasonMask};
use fforest_core::units::{
    EvidenceClass, ExactQty, Known, MeasUnit, Ratio, RuleEditionId, UnknownWhy,
};

use crate::amend::LandbaseAmendment;
use crate::coverage::{
    Adjacency, AgentCode, AreaGis, Coverage, CoverageAtom, ExternalOpening, FaceId, FaceIncidence,
    HarvestUnit, OpeningKind, OpeningRecord, UnitRef,
};
use crate::manifest::{CrsCode, LandbaseManifest, UNIT_METRE, UNIT_SQUARE_METRE};
use crate::network::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RouteClaim, RouteGap,
    RouteGapReason, RouteProvenance, UnitAccess,
};
use crate::terrain::{
    CellTerrain, ResolutionCertificate, StandSite, TerrainClass, TerrainSource, UnitTerrain,
};

/// 8-byte ASCII magic framing an `FMT-LB-1` sealed artifact container.
pub const FMT_LB1_MAGIC: &[u8; 8] = b"FMT-LB-1";
/// Frozen `FMT-LB-1` container, table, and root-preimage version (`u16le`).
pub const FMT_LB1_VERSION: u16 = 1;
/// Keyed BLAKE3 domain for the sealed `FMT-LB-1` root (`B3D-WP-04-08`).
pub const FMT_LB1_ROOT_DOMAIN: &str = "FMT-LB-1";
/// Keyed BLAKE3 domain for footprint atom-set digests (`B3D-WP-04-24`).
pub const FMT_LB1_FOOTPRINT_ATOMS_DOMAIN: &str = "FMT-LB-1/footprint-atoms";
/// Keyed BLAKE3 domain for footprint face-set digests (`B3D-WP-04-24`).
pub const FMT_LB1_FOOTPRINT_FACES_DOMAIN: &str = "FMT-LB-1/footprint-faces";
/// Keyed BLAKE3 domain for oracle-lane `Transferred { aoa }` area-of-applicability (`B3D-WP-04-25`).
pub const FMT_LB1_AOA_DOMAIN: &str = "FMT-LB-1/aoa";
/// Keyed BLAKE3 domain for CRS transform receipt digests (`B3D-WP-04-64`).
pub const FMT_LB1_TRANSFORM_DOMAIN: &str = "FMT-LB-1/transform";

/// Frozen byte-sorted list of all 34 `FMT-LB-1` v1 table keys (`B3D-WP-04-08`, `-100`).
pub const TABLE_KEYS: [&str; 34] = [
    "adjacency",
    "areas",
    "atoms",
    "cell_terrain",
    "certificates",
    "coverage",
    "crossings",
    "dict_external_opening",
    "dict_parcel",
    "dict_road",
    "dict_smz",
    "dict_soil",
    "dict_stand",
    "external_openings",
    "face_incidence",
    "footprints",
    "fuel_connectivity",
    "harvest_units",
    "knownness",
    "market_attach",
    "network_edges",
    "node_cell",
    "openings",
    "receipts",
    "route_gaps",
    "route_provenance",
    "routes",
    "stand_site",
    "tile_sums",
    "transforms",
    "unit_access",
    "unit_formation",
    "unit_shape",
    "unit_terrain",
];

const RECEIPT_STAGE_NAMES: [&str; 11] = [
    "admit",
    "parse",
    "validate",
    "project",
    "overlay",
    "terrain",
    "topology",
    "openings",
    "routes",
    "seal",
    "oracle_recipe",
];

const CERTIFICATE_PROCESSES: [&str; 5] = [
    "terrain.slope",
    "smz.retention",
    "network.crossing",
    "edge.wind",
    "fuel.connectivity",
];

// ---------------------------------------------------------------------------
// Refusal helpers (strict deterministic locators for P-8 round-trip safety)
// ---------------------------------------------------------------------------

pub(crate) fn ref130_framing(detail: &str) -> Refusal {
    let tok = sanitize_token(detail);
    Refusal::at(REF_130, format!("landbase.130/framing/{tok}"))
        .expect("built-in REF_130 framing locator")
}

pub(crate) fn ref130_encoding(table: &str, detail: &str) -> Refusal {
    let t = sanitize_token(table);
    let d = sanitize_token(detail);
    Refusal::at(REF_130, format!("landbase.130/encoding/{t}/{d}"))
        .expect("built-in REF_130 encoding locator")
}

pub(crate) fn ref130_key_order(table: &str, detail: &str) -> Refusal {
    let t = sanitize_token(table);
    let d = sanitize_token(detail);
    Refusal::at(REF_130, format!("landbase.130/key_order/{t}/{d}"))
        .expect("built-in REF_130 key_order locator")
}

pub(crate) fn ref130_table_digest(table: &str) -> Refusal {
    let t = sanitize_token(table);
    Refusal::at(REF_130, format!("landbase.130/table_digest/{t}"))
        .expect("built-in REF_130 table_digest locator")
}

pub(crate) fn ref130_root() -> Refusal {
    Refusal::at(REF_130, "landbase.130/root").expect("built-in REF_130 root locator")
}

pub(crate) fn ref130_trailer(detail: &str) -> Refusal {
    let d = sanitize_token(detail);
    Refusal::at(REF_130, format!("landbase.130/trailer/{d}"))
        .expect("built-in REF_130 trailer locator")
}

pub(crate) fn ref134(reason: &str) -> Refusal {
    let r = sanitize_token(reason);
    Refusal::at(REF_134, format!("landbase.134/{r}")).expect("built-in REF_134 locator")
}

pub(crate) fn sanitize_token(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(96));
    let mut prev_dot = false;
    for ch in raw.chars().take(96) {
        let mapped = if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | ':' | ',' | '=') {
            prev_dot = false;
            ch
        } else if ch == '.' && !out.is_empty() && !prev_dot {
            prev_dot = true;
            '.'
        } else {
            prev_dot = false;
            '_'
        };
        out.push(mapped);
    }
    while out.ends_with('.') {
        out.pop();
    }
    if out.is_empty() {
        "none".to_string()
    } else {
        out
    }
}

// ---------------------------------------------------------------------------
// Public side-table & codec DTOs (re-exported via manifest and crate root)
// ---------------------------------------------------------------------------

/// Canonical in-cell face ordering key (`B3D-WP-04-23`): smallest quantized ring vertex
/// `(y, then x, mm)`, then `signed_area_mm2`, then `vertex_count`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FaceOrderKey {
    pub min_vertex_y_mm: i64,
    pub min_vertex_x_mm: i64,
    pub signed_area_mm2: i128,
    pub vertex_count: u32,
}

/// Sort in-cell faces into canonical `B3D-WP-04-23` order and return their indices.
pub fn canonical_face_order<T>(items: &[(FaceOrderKey, T)]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&i| items[i].0);
    order
}

/// Derive the `FMT-LB-1/footprint-atoms` digest over sorted 14-byte atom keys (`B3D-WP-04-24`).
pub fn footprint_atoms_digest(atoms: &[(CellId, u16)]) -> Digest32 {
    let mut sorted: Vec<[u8; 14]> = atoms.iter().map(|&(c, idx)| pack_atom_key(c, idx)).collect();
    sorted.sort_unstable();
    let mut buf = Vec::with_capacity(sorted.len() * 14);
    for key in sorted {
        buf.extend_from_slice(&key);
    }
    Digest32::derive(FMT_LB1_FOOTPRINT_ATOMS_DOMAIN, &buf)
}

/// Derive the `FMT-LB-1/footprint-faces` digest over sorted `FaceId` `u64le` values (`B3D-WP-04-24`).
pub fn footprint_faces_digest(faces: &[FaceId]) -> Digest32 {
    let mut sorted: Vec<u64> = faces.iter().map(|f| f.0).collect();
    sorted.sort_unstable();
    let mut buf = Vec::with_capacity(sorted.len() * 8);
    for id in sorted {
        buf.extend_from_slice(&id.to_le_bytes());
    }
    Digest32::derive(FMT_LB1_FOOTPRINT_FACES_DOMAIN, &buf)
}

/// Derive the artifact-scoped oracle `AoaId` (`derive_key("FMT-LB-1/aoa", landbase_id)`,
/// `B3D-WP-04-25`, `-101`).
pub fn aoa_for_landbase(id: &LandbaseId) -> AoaId {
    AoaId(Digest32::derive(FMT_LB1_AOA_DOMAIN, &id.0.0))
}

fn pack_atom_key(cell: CellId, idx: u16) -> [u8; 14] {
    let mut k = [0u8; 14];
    k[0..4].copy_from_slice(&cell.tile.y.to_le_bytes());
    k[4..8].copy_from_slice(&cell.tile.x.to_le_bytes());
    k[8..10].copy_from_slice(&cell.row.to_le_bytes());
    k[10..12].copy_from_slice(&cell.col.to_le_bytes());
    k[12..14].copy_from_slice(&idx.to_le_bytes());
    k
}

fn unpack_atom_key(bytes: &[u8]) -> (CellId, u16) {
    let ty = i32::from_le_bytes(bytes[0..4].try_into().expect("4 bytes"));
    let tx = i32::from_le_bytes(bytes[4..8].try_into().expect("4 bytes"));
    let row = u16::from_le_bytes(bytes[8..10].try_into().expect("2 bytes"));
    let col = u16::from_le_bytes(bytes[10..12].try_into().expect("2 bytes"));
    let idx = u16::from_le_bytes(bytes[12..14].try_into().expect("2 bytes"));
    (
        CellId {
            tile: TileId { y: ty, x: tx },
            row,
            col,
        },
        idx,
    )
}

/// Per-unit layer knownness row (`B3D-WP-04-27`, `-91`, §13.4).
///
/// A unit absent from the `knownness` table reads `Unknown(NoEvidence)` in all three layers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Knownness {
    pub unit: UnitRef,
    pub terrain: Known<()>,
    pub openings: Known<()>,
    pub topology: Known<()>,
    pub openings_known_from: ForestTime,
}

impl Knownness {
    /// Default absent-unit reading (`Unknown(NoEvidence)` in all three layers, `B3D-WP-04-27`).
    pub fn absent(unit: UnitRef) -> Self {
        Self {
            unit,
            terrain: Known::Unknown(UnknownWhy::NoEvidence),
            openings: Known::Unknown(UnknownWhy::NoEvidence),
            topology: Known::Unknown(UnknownWhy::NoEvidence),
            openings_known_from: ForestTime::EPOCH,
        }
    }
}

/// Sealed offline footprint lookup row (`footprints` table, `B3D-WP-04-24`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FootprintRow {
    pub atoms: Digest32,
    pub granularity: FootprintGranularity,
    pub atom_keys: Vec<(CellId, u16)>,
    pub face_ids: Vec<FaceId>,
}

impl FootprintRow {
    /// Build an `ExactFaces` footprint row computing canonical digests over sorted keys.
    pub fn exact(mut atom_keys: Vec<(CellId, u16)>, mut face_ids: Vec<FaceId>) -> Self {
        atom_keys.sort();
        atom_keys.dedup();
        face_ids.sort();
        face_ids.dedup();
        let atoms = footprint_atoms_digest(&atom_keys);
        let faces = footprint_faces_digest(&face_ids);
        Self {
            atoms,
            granularity: FootprintGranularity::ExactFaces { faces },
            atom_keys,
            face_ids,
        }
    }

    /// Build a `ConservativeEnvelope` footprint row computing canonical digests over sorted keys.
    pub fn conservative(
        mut atom_keys: Vec<(CellId, u16)>,
        mut face_ids: Vec<FaceId>,
        area_slack_cm2: u64,
    ) -> Self {
        atom_keys.sort();
        atom_keys.dedup();
        face_ids.sort();
        face_ids.dedup();
        let atoms = footprint_atoms_digest(&atom_keys);
        let faces = footprint_faces_digest(&face_ids);
        Self {
            atoms,
            granularity: FootprintGranularity::ConservativeEnvelope {
                faces,
                area_slack_cm2,
            },
            atom_keys,
            face_ids,
        }
    }

    /// Construct a [`FootprintRef`] bound to `landbase`.
    pub fn to_ref(&self, landbase: LandbaseId) -> FootprintRef {
        FootprintRef {
            landbase,
            atoms: self.atoms,
            granularity: self.granularity,
        }
    }
}

/// One sealed tile's `u64` atom area sum (`tile_sums` table, `B3D-WP-04-22`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TileSumRow {
    pub tile: TileId,
    pub area_cm2: u64,
}

/// Per-tile group of 40-byte [`CoverageAtom`] rows inside the `atoms` table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TileAtomGroup {
    pub tile: TileId,
    pub atoms: Vec<CoverageAtom>,
}

/// Sealed `AreaGis` fact keyed by `UnitRef` (`areas` table, `B3D-WP-04-25`, `-101`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AreaRow {
    pub unit: UnitRef,
    pub area: AreaGis,
}

/// Harvest-unit formation provenance (`unit_formation` table, `B3D-WP-04-36`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Formation {
    SingleStand,
    OwnerLayer { source: SourceRef },
    MergeStands { amendment: Digest32 },
}

/// Row of `unit_formation` (`B3D-WP-04-36`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnitFormation {
    pub unit: UnitId,
    pub source: Formation,
}

/// Row of `unit_shape` (`INV-LB-3`, `B3D-WP-04-36`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnitShape {
    pub unit: UnitId,
    pub perimeter_mm: u64,
    pub fragmented: bool,
}

/// Keyed row of `route_provenance` (`B3D-WP-04-38`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteProvenanceRow {
    pub id: ProvenanceRef,
    pub provenance: RouteProvenance,
}

/// Compiler stage receipt stored inside the root preimage (`receipts` table, `B3D-WP-04-61`).
///
/// Carries no wall-clock, host, path, tool-version, or refusal field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StageReceipt {
    pub stage: u8,
    pub name: String,
    pub inputs: Vec<Digest32>,
    pub outputs: Vec<(String, Digest32)>,
    pub counts: Vec<(String, u64)>,
    pub tolerances: [u32; 4],
}

/// CRS coordinate-operation direction (`B3D-WP-04-64`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Direction {
    Forward,
    Inverse,
}

impl Canonical for Direction {
    fn to_value(&self) -> Value {
        match self {
            Self::Forward => Value::str("Forward"),
            Self::Inverse => Value::str("Inverse"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match String::from_value(value)?.as_str() {
            "Forward" => Ok(Self::Forward),
            "Inverse" => Ok(Self::Inverse),
            _ => Err(CanonicalError::new(0, "unknown Direction")),
        }
    }
}

/// One step in a registered CRS transform pipeline (`B3D-WP-04-64`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransformStep {
    pub operation: String,
    pub direction: Direction,
    pub accuracy_mm: Option<u64>,
}

impl Canonical for TransformStep {
    fn to_value(&self) -> Value {
        obj([
            ("accuracy_mm", self.accuracy_mm.to_value()),
            ("direction", self.direction.to_value()),
            ("operation", self.operation.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["accuracy_mm", "direction", "operation"])?;
        Ok(Self {
            operation: String::from_value(value.get("operation").expect("validated"))?,
            direction: Direction::from_value(value.get("direction").expect("validated"))?,
            accuracy_mm: Option::<u64>::from_value(value.get("accuracy_mm").expect("validated"))?,
        })
    }
}

/// CRS transform receipt per geometry-bearing input (`transforms` table, `B3D-WP-04-64`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransformReceipt {
    pub source: SourceRef,
    pub from: CrsCode,
    pub to: CrsCode,
    pub from_def: Digest32,
    pub to_def: Digest32,
    pub axis_swap: bool,
    pub steps: Vec<TransformStep>,
    pub registry: Digest32,
}

impl TransformReceipt {
    /// Canonical P-8 JSON bytes of this transform receipt.
    pub fn to_p8(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("TransformReceipt is always canonically encodable")
    }

    /// `derive_key("FMT-LB-1/transform")` over canonical P-8 JSON (`B3D-WP-04-64`).
    pub fn digest(&self) -> Digest32 {
        Digest32::derive(FMT_LB1_TRANSFORM_DOMAIN, &self.to_p8())
    }
}

impl Canonical for TransformReceipt {
    fn to_value(&self) -> Value {
        obj([
            ("axis_swap", Value::Bool(self.axis_swap)),
            ("from", self.from.to_value()),
            ("from_def", self.from_def.to_value()),
            ("registry", self.registry.to_value()),
            ("source", self.source.to_value()),
            ("steps", self.steps.to_value()),
            ("to", self.to.to_value()),
            ("to_def", self.to_def.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "axis_swap",
                "from",
                "from_def",
                "registry",
                "source",
                "steps",
                "to",
                "to_def",
            ],
        )?;
        Ok(Self {
            source: SourceRef::from_value(value.get("source").expect("validated"))?,
            from: CrsCode::from_value(value.get("from").expect("validated"))?,
            to: CrsCode::from_value(value.get("to").expect("validated"))?,
            from_def: Digest32::from_value(value.get("from_def").expect("validated"))?,
            to_def: Digest32::from_value(value.get("to_def").expect("validated"))?,
            axis_swap: bool::from_value(value.get("axis_swap").expect("validated"))?,
            steps: Vec::<TransformStep>::from_value(value.get("steps").expect("validated"))?,
            registry: Digest32::from_value(value.get("registry").expect("validated"))?,
        })
    }
}

/// Row of `certificates` (`B3D-WP-04-70`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CertificateRow {
    pub tile: TileId,
    pub cert: ResolutionCertificate,
}

/// Row of `fuel_connectivity` (`B3D-WP-04-70`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuelConnectivity {
    pub unit: UnitRef,
    pub burnable_ppm: u32,
    pub component: u32,
}

/// Row of `crossings` (`B3D-WP-04-72`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamCrossing {
    pub edge: EdgeId,
    pub at_mm: u64,
    pub fcode: u32,
    pub culvert: Known<bool>,
}

/// All 34 `FMT-LB-1` v1 tables in memory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tables {
    pub adjacency: Vec<Adjacency>,
    pub areas: Vec<AreaRow>,
    pub atoms: Vec<TileAtomGroup>,
    pub cell_terrain: Vec<CellTerrain>,
    pub certificates: Vec<CertificateRow>,
    pub coverage: Vec<Coverage>,
    pub crossings: Vec<StreamCrossing>,
    pub dict_stand: Vec<Vec<StandId>>,
    pub dict_parcel: Vec<Vec<ParcelId>>,
    pub dict_smz: Vec<Vec<SmzId>>,
    pub dict_soil: Vec<Vec<SoilComponentId>>,
    pub dict_road: Vec<Vec<EdgeId>>,
    pub dict_external_opening: Vec<Vec<ExternalOpeningId>>,
    pub external_openings: Vec<ExternalOpening>,
    pub face_incidence: Vec<FaceIncidence>,
    pub footprints: Vec<FootprintRow>,
    pub fuel_connectivity: Vec<FuelConnectivity>,
    pub harvest_units: Vec<HarvestUnit>,
    pub knownness: Vec<Knownness>,
    pub market_attach: Vec<MarketAttach>,
    pub network_edges: Vec<NetworkEdge>,
    pub node_cell: Vec<NodeCell>,
    pub openings: Vec<OpeningRecord>,
    pub receipts: Vec<StageReceipt>,
    pub route_gaps: Vec<RouteGap>,
    pub route_provenance: Vec<RouteProvenanceRow>,
    pub routes: Vec<RouteClaim>,
    pub stand_site: Vec<StandSite>,
    pub tile_sums: Vec<TileSumRow>,
    pub transforms: Vec<TransformReceipt>,
    pub unit_access: Vec<UnitAccess>,
    pub unit_formation: Vec<UnitFormation>,
    pub unit_shape: Vec<UnitShape>,
    pub unit_terrain: Vec<UnitTerrain>,
}

impl Tables {
    /// Construct empty tables with slot 0 initialized to the empty set in every layer dictionary.
    pub fn empty() -> Self {
        Self {
            adjacency: Vec::new(),
            areas: Vec::new(),
            atoms: Vec::new(),
            cell_terrain: Vec::new(),
            certificates: Vec::new(),
            coverage: Vec::new(),
            crossings: Vec::new(),
            dict_stand: vec![Vec::new()],
            dict_parcel: vec![Vec::new()],
            dict_smz: vec![Vec::new()],
            dict_soil: vec![Vec::new()],
            dict_road: vec![Vec::new()],
            dict_external_opening: vec![Vec::new()],
            external_openings: Vec::new(),
            face_incidence: Vec::new(),
            footprints: Vec::new(),
            fuel_connectivity: Vec::new(),
            harvest_units: Vec::new(),
            knownness: Vec::new(),
            market_attach: Vec::new(),
            network_edges: Vec::new(),
            node_cell: Vec::new(),
            openings: Vec::new(),
            receipts: Vec::new(),
            route_gaps: Vec::new(),
            route_provenance: Vec::new(),
            routes: Vec::new(),
            stand_site: Vec::new(),
            tile_sums: Vec::new(),
            transforms: Vec::new(),
            unit_access: Vec::new(),
            unit_formation: Vec::new(),
            unit_shape: Vec::new(),
            unit_terrain: Vec::new(),
        }
    }
}

/// Complete decoded `FMT-LB-1` artifact (manifest, 34 tables, optional amendment trailer).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseArtifact {
    pub manifest: LandbaseManifest,
    pub tables: Tables,
    pub amendment: Option<LandbaseAmendment>,
}

/// Sealed `FMT-LB-1` artifact output (`bytes` = container + optional amendment trailer).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sealed {
    pub id: LandbaseId,
    pub bytes: Vec<u8>,
}

/// Compute the `FMT-LB-1` root from sorted `(table_key, cas_digest)` pairs and a manifest digest
/// (`B3D-WP-04-08`).
pub fn root_from_digests(
    table_digests: &[(&str, Digest32)],
    manifest_digest: Digest32,
) -> LandbaseId {
    let mut preimage = Vec::new();
    preimage.extend_from_slice(&FMT_LB1_VERSION.to_le_bytes());
    let count = u32::try_from(table_digests.len()).expect("34 table keys fit in u32");
    preimage.extend_from_slice(&count.to_le_bytes());
    for (key, digest) in table_digests {
        let klen = u16::try_from(key.len()).expect("table key len fits in u16");
        preimage.extend_from_slice(&klen.to_le_bytes());
        preimage.extend_from_slice(key.as_bytes());
        preimage.extend_from_slice(&digest.0);
    }
    preimage.extend_from_slice(&manifest_digest.0);
    LandbaseId(Digest32::derive(FMT_LB1_ROOT_DOMAIN, &preimage))
}

/// Encode `a` into canonical `FMT-LB-1` bytes, sorting every table into canonical key order and
/// verifying dictionary order, slot bounds, `FaceId` packing, cell sparsity/conservation, and
/// trailer result consistency (`BD-121`). Any defect refuses `FFOREST-REF-130` (exit 8) — or
/// `FFOREST-REF-134` (exit 3) if an `areas`/`harvest_units` row carries a non-GIS `EvidenceClass`.
pub fn encode(a: &LandbaseArtifact) -> Result<Sealed, Refusal> {
    encode_inner(a, true)
}

/// Encode `a` structurally with canonical sorting and valid `FMT-CAS-1` table/root digests,
/// skipping cell-area conservation enforcement so callers can build validly sealed planted-leak
/// fixtures for `BD-122` `load` refusal tests. `load` always enforces full `INV-LB-1`.
pub fn encode_structural(a: &LandbaseArtifact) -> Result<Sealed, Refusal> {
    encode_inner(a, false)
}

fn check_manifest_inputs_sorted(manifest: &LandbaseManifest) -> Result<(), Refusal> {
    for pair in manifest.inputs.windows(2) {
        let a = &pair[0];
        let b = &pair[1];
        let ka = (a.source.0.0, a.sha256.0, a.vintage.year, a.vintage.edition.as_str());
        let kb = (b.source.0.0, b.sha256.0, b.vintage.year, b.vintage.edition.as_str());
        if ka >= kb {
            return Err(ref130_key_order("manifest", "unsorted_inputs"));
        }
    }
    Ok(())
}

/// Recompute the `FMT-LB-1` root of `a` (excluding the optional `amendment` trailer).
/// Returns an error (`FFOREST-REF-130`/`134`) only if `a` is structurally invalid.
pub fn try_root(a: &LandbaseArtifact) -> Result<LandbaseId, Refusal> {
    check_manifest_inputs_sorted(&a.manifest)?;
    let (encoded_tables, _) = encode_all_tables(a, false)?;
    let pairs: Vec<(&str, Digest32)> = encoded_tables.iter().map(|(k, d, _)| (*k, *d)).collect();
    Ok(root_from_digests(&pairs, a.manifest.manifest_digest()))
}

/// Compute the `FMT-LB-1` root of a valid artifact, excluding the `amendment` trailer (`BD-121`).
///
/// # Panics
/// Panics only if `a` violates structural `FMT-LB-1` invariants; prefer [`try_root`] for untrusted
/// inputs.
pub fn root(a: &LandbaseArtifact) -> LandbaseId {
    try_root(a).expect("valid LandbaseArtifact for root()")
}

fn encode_inner(a: &LandbaseArtifact, check_cell_sum: bool) -> Result<Sealed, Refusal> {
    check_manifest_inputs_sorted(&a.manifest)?;
    let manifest_bytes = a.manifest.to_p8();
    let manifest_digest = Digest32::derive(crate::manifest::FMT_LB1_MANIFEST_DOMAIN, &manifest_bytes);
    let (encoded_tables, _) = encode_all_tables(a, check_cell_sum)?;
    let pairs: Vec<(&str, Digest32)> = encoded_tables.iter().map(|(k, d, _)| (*k, *d)).collect();
    let id = root_from_digests(&pairs, manifest_digest);

    if let Some(amend) = &a.amendment
        && amend.result != id
    {
        return Err(ref130_trailer("result_mismatch"));
    }

    let mut out = Vec::new();
    out.extend_from_slice(FMT_LB1_MAGIC);
    out.extend_from_slice(&FMT_LB1_VERSION.to_le_bytes());
    let mlen = u32::try_from(manifest_bytes.len()).map_err(|_| ref130_framing("manifest_len"))?;
    out.extend_from_slice(&mlen.to_le_bytes());
    out.extend_from_slice(&manifest_bytes);
    let tcount = u32::try_from(encoded_tables.len()).map_err(|_| ref130_framing("table_count"))?;
    out.extend_from_slice(&tcount.to_le_bytes());

    let mut cursor: u32 = 0;
    for (key, digest, body) in &encoded_tables {
        let klen = u16::try_from(key.len()).map_err(|_| ref130_framing("key_len"))?;
        let blen = u32::try_from(body.len()).map_err(|_| ref130_framing("table_len"))?;
        out.extend_from_slice(&klen.to_le_bytes());
        out.extend_from_slice(key.as_bytes());
        out.extend_from_slice(&digest.0);
        out.extend_from_slice(&cursor.to_le_bytes());
        out.extend_from_slice(&blen.to_le_bytes());
        cursor = cursor
            .checked_add(blen)
            .ok_or_else(|| ref130_framing("payload_overflow"))?;
    }
    for (_, _, body) in &encoded_tables {
        out.extend_from_slice(body);
    }

    match &a.amendment {
        None => out.push(0),
        Some(amend) => {
            let tbytes = amend.to_p8();
            let tlen = u32::try_from(tbytes.len()).map_err(|_| ref130_trailer("trailer_len"))?;
            out.push(1);
            out.extend_from_slice(&tlen.to_le_bytes());
            out.extend_from_slice(&tbytes);
        }
    }

    Ok(Sealed { id, bytes: out })
}

/// Encode individual table bodies and compute each table's `FMT-CAS-1` root.
/// Exposed inside the crate and for golden/receipt construction.
pub fn compute_table_digests(a: &LandbaseArtifact) -> Result<Vec<(&'static str, Digest32)>, Refusal> {
    let (encoded, _) = encode_all_tables(a, false)?;
    Ok(encoded.into_iter().map(|(k, d, _)| (k, d)).collect())
}

/// Strictly decode an `FMT-LB-1` byte slice in the pinned order:
/// 1. Framing and table directory (including exact 34-key set check).
/// 2. Manifest canonical P-8 JSON (`tolerances` length 4).
/// 3. Per-table binary encoding (version, widths, reserved/zero/pad bytes, tags, offsets, UTF-8).
/// 4. Directory key order and per-table strict ascending row key order.
/// 5. Per-table `FMT-CAS-1` digests, manifest digest, root against `expected`, and trailer P-8
///    JSON (`result == recomputed_root`).
///
/// Never runs `INV-LB-1` (that is [`crate::load`]'s step after a clean decode). Never panics.
pub fn decode(bytes: &[u8], expected: Option<LandbaseId>) -> Result<LandbaseArtifact, Refusal> {
    let mut r = Reader::new(bytes);
    let magic = r.take(8).ok_or_else(|| ref130_framing("truncated_magic"))?;
    if magic != FMT_LB1_MAGIC {
        return Err(ref130_framing("bad_magic"));
    }
    let version = r
        .read_u16()
        .ok_or_else(|| ref130_framing("truncated_version"))?;
    if version != FMT_LB1_VERSION {
        return Err(ref130_framing("bad_version"));
    }
    let mlen = r
        .read_u32()
        .ok_or_else(|| ref130_framing("truncated_manifest_len"))? as usize;
    let mbytes = r
        .take(mlen)
        .ok_or_else(|| ref130_framing("truncated_manifest"))?;
    let manifest: LandbaseManifest =
        canonical::from_bytes(mbytes).map_err(|_| ref130_encoding("manifest", "invalid_p8"))?;
    if manifest.cell_m == 0 || manifest.tile_cells == 0 || manifest.tile_cells > 1024 {
        return Err(ref130_encoding("manifest", "invalid_grid"));
    }
    // Enforce exact canonical manifest bytes (no non-canonical JSON representation).
    if manifest.to_p8() != mbytes {
        return Err(ref130_encoding("manifest", "noncanonical_p8"));
    }
    check_manifest_inputs_sorted(&manifest)?;

    let tcount = r
        .read_u32()
        .ok_or_else(|| ref130_framing("truncated_table_count"))? as usize;
    if tcount != TABLE_KEYS.len() {
        return Err(ref130_framing("wrong_table_count"));
    }

    struct DirEntry<'a> {
        key: &'a str,
        digest: Digest32,
        offset: usize,
        len: usize,
    }
    let mut entries = Vec::with_capacity(tcount);
    let mut seen_keys = BTreeSet::new();
    let mut expected_offset: u64 = 0;
    let mut dir_out_of_order = false;
    let mut prev_key: Option<&str> = None;

    for _ in 0..tcount {
        let klen = r
            .read_u16()
            .ok_or_else(|| ref130_framing("truncated_dir_key_len"))? as usize;
        let kbytes = r
            .take(klen)
            .ok_or_else(|| ref130_framing("truncated_dir_key"))?;
        let key = std::str::from_utf8(kbytes)
            .map_err(|_| ref130_encoding("directory", "invalid_utf8"))?;
        if !TABLE_KEYS.contains(&key) {
            return Err(ref130_framing("unknown_table_key"));
        }
        if !seen_keys.insert(key) {
            return Err(ref130_key_order("directory", "duplicate_table_key"));
        }
        if let Some(prev) = prev_key
            && prev >= key
        {
            dir_out_of_order = true;
        }
        prev_key = Some(key);

        let dbytes = r
            .take(32)
            .ok_or_else(|| ref130_framing("truncated_dir_digest"))?;
        let digest = Digest32(dbytes.try_into().expect("32 bytes"));
        let offset_u32 = r
            .read_u32()
            .ok_or_else(|| ref130_framing("truncated_dir_offset"))?;
        let len_u32 = r
            .read_u32()
            .ok_or_else(|| ref130_framing("truncated_dir_len"))?;
        if u64::from(offset_u32) != expected_offset {
            return Err(ref130_framing("noncontiguous_table_offset"));
        }
        expected_offset = expected_offset
            .checked_add(u64::from(len_u32))
            .ok_or_else(|| ref130_framing("payload_overflow"))?;
        entries.push(DirEntry {
            key,
            digest,
            offset: offset_u32 as usize,
            len: len_u32 as usize,
        });
    }

    if seen_keys.len() != TABLE_KEYS.len() {
        return Err(ref130_framing("missing_table_key"));
    }

    let payload_len = usize::try_from(expected_offset)
        .map_err(|_| ref130_framing("payload_len_overflow"))?;
    let payload = r
        .take(payload_len)
        .ok_or_else(|| ref130_framing("truncated_payload"))?;

    let has_trailer = r
        .read_u8()
        .ok_or_else(|| ref130_framing("truncated_trailer_flag"))?;
    let trailer_bytes = match has_trailer {
        0 => None,
        1 => {
            let tlen = r
                .read_u32()
                .ok_or_else(|| ref130_framing("truncated_trailer_len"))? as usize;
            let tb = r
                .take(tlen)
                .ok_or_else(|| ref130_framing("truncated_trailer"))?;
            Some(tb)
        }
        _ => return Err(ref130_encoding("trailer", "invalid_flag")),
    };
    if !r.is_empty() {
        return Err(ref130_framing("trailing_bytes"));
    }

    // Map key -> (stated_digest, slice) while preserving directory order check.
    let mut by_key: BTreeMap<&str, (Digest32, &[u8])> = BTreeMap::new();
    for e in &entries {
        let end = e
            .offset
            .checked_add(e.len)
            .ok_or_else(|| ref130_framing("slice_overflow"))?;
        let slice = payload
            .get(e.offset..end)
            .ok_or_else(|| ref130_framing("slice_oob"))?;
        by_key.insert(e.key, (e.digest, slice));
    }

    // Step 3: Decode every table's binary encoding first (deferring key-order errors until all
    // encodings pass so encoding checks strictly precede key-order and digest checks!).
    let mut first_order_err: Option<Refusal> = if dir_out_of_order {
        Some(ref130_key_order("directory", "unordered_table_keys"))
    } else {
        None
    };
    let mut record_order = |err: Option<Refusal>| {
        if first_order_err.is_none() {
            first_order_err = err;
        }
    };

    let tile_cells = manifest.tile_cells as u16;
    let (dict_stand, o) =
        decode_dict_table("dict_stand", by_key["dict_stand"].1, |s| StandId::new(s))?;
    record_order(o);
    let (dict_parcel, o) =
        decode_dict_table("dict_parcel", by_key["dict_parcel"].1, |s| ParcelId::new(s))?;
    record_order(o);
    let (dict_smz, o) =
        decode_dict_table("dict_smz", by_key["dict_smz"].1, |s| SmzId::new(s))?;
    record_order(o);
    let (dict_soil, o) = decode_dict_table("dict_soil", by_key["dict_soil"].1, |s| {
        SoilComponentId::new(s)
    })?;
    record_order(o);
    let (dict_road, o) =
        decode_dict_table("dict_road", by_key["dict_road"].1, |s| EdgeId::new(s))?;
    record_order(o);
    let (dict_external_opening, o) = decode_dict_table(
        "dict_external_opening",
        by_key["dict_external_opening"].1,
        |s| ExternalOpeningId::new(s),
    )?;
    record_order(o);

    let dict_lens = [
        dict_stand.len(),
        dict_parcel.len(),
        dict_smz.len(),
        dict_soil.len(),
        dict_road.len(),
        dict_external_opening.len(),
    ];

    let (adjacency, o) = decode_adjacency(by_key["adjacency"].1)?;
    record_order(o);
    let (areas, o) = decode_areas(by_key["areas"].1)?;
    record_order(o);
    let (atoms, o) = decode_atoms(by_key["atoms"].1, tile_cells, dict_lens)?;
    record_order(o);
    let (cell_terrain, o) = decode_cell_terrain(by_key["cell_terrain"].1)?;
    record_order(o);
    let (certificates, o) = decode_certificates(by_key["certificates"].1)?;
    record_order(o);
    let (coverage, o) = decode_coverage(by_key["coverage"].1)?;
    record_order(o);
    let (crossings, o) = decode_crossings(by_key["crossings"].1)?;
    record_order(o);
    let (footprints, o) = decode_footprints(by_key["footprints"].1)?;
    record_order(o);
    let fp_map: BTreeMap<Digest32, FootprintGranularity> =
        footprints.iter().map(|f| (f.atoms, f.granularity)).collect();
    let (external_openings, o) =
        decode_external_openings(by_key["external_openings"].1, &fp_map)?;
    record_order(o);
    let (face_incidence, o) = decode_face_incidence(by_key["face_incidence"].1)?;
    record_order(o);
    let (fuel_connectivity, o) = decode_fuel_connectivity(by_key["fuel_connectivity"].1)?;
    record_order(o);
    let (harvest_units, o) = decode_harvest_units(by_key["harvest_units"].1)?;
    record_order(o);
    let (knownness, o) = decode_knownness(by_key["knownness"].1)?;
    record_order(o);
    let (market_attach, o) = decode_market_attach(by_key["market_attach"].1)?;
    record_order(o);
    let (network_edges, o) = decode_network_edges(by_key["network_edges"].1)?;
    record_order(o);
    let (node_cell, o) = decode_node_cell(by_key["node_cell"].1)?;
    record_order(o);
    let (openings, o) = decode_openings(by_key["openings"].1, &fp_map)?;
    record_order(o);
    let (receipts, o) = decode_receipts(by_key["receipts"].1)?;
    record_order(o);
    let (route_gaps, o) = decode_route_gaps(by_key["route_gaps"].1)?;
    record_order(o);
    let (route_provenance, o) = decode_route_provenance(by_key["route_provenance"].1)?;
    record_order(o);
    let (routes, o) = decode_routes(by_key["routes"].1)?;
    record_order(o);
    let (stand_site, o) = decode_stand_site(by_key["stand_site"].1)?;
    record_order(o);
    let (tile_sums, o) = decode_tile_sums(by_key["tile_sums"].1)?;
    record_order(o);
    let (transforms, o) = decode_transforms(by_key["transforms"].1)?;
    record_order(o);
    let (unit_access, o) = decode_unit_access(by_key["unit_access"].1)?;
    record_order(o);
    let (unit_formation, o) = decode_unit_formation(by_key["unit_formation"].1)?;
    record_order(o);
    let (unit_shape, o) = decode_unit_shape(by_key["unit_shape"].1)?;
    record_order(o);
    let (unit_terrain, o) = decode_unit_terrain(by_key["unit_terrain"].1)?;
    record_order(o);

    // Step 4: Enforce strict key order (directory and rows).
    if let Some(err) = first_order_err {
        return Err(err);
    }

    // Step 5: Verify every table's FMT-CAS-1 root digest, manifest digest, overall root, and trailer.
    let mut root_pairs: Vec<(&str, Digest32)> = Vec::with_capacity(TABLE_KEYS.len());
    for &key in &TABLE_KEYS {
        let (stated, slice) = by_key[key];
        let actual = cas::root(slice).map_err(|_| ref130_table_digest(key))?;
        if actual != stated {
            return Err(ref130_table_digest(key));
        }
        root_pairs.push((key, actual));
    }
    let manifest_digest = Digest32::derive(crate::manifest::FMT_LB1_MANIFEST_DOMAIN, mbytes);
    let recomputed = root_from_digests(&root_pairs, manifest_digest);
    if let Some(exp) = expected
        && recomputed != exp
    {
        return Err(ref130_root());
    }

    let amendment = match trailer_bytes {
        None => None,
        Some(tb) => {
            let amend: LandbaseAmendment =
                canonical::from_bytes(tb).map_err(|_| ref130_trailer("invalid_p8"))?;
            if amend.to_p8() != tb {
                return Err(ref130_trailer("noncanonical_p8"));
            }
            if amend.result != recomputed {
                return Err(ref130_trailer("result_mismatch"));
            }
            Some(amend)
        }
    };

    Ok(LandbaseArtifact {
        manifest,
        tables: Tables {
            adjacency,
            areas,
            atoms,
            cell_terrain,
            certificates,
            coverage,
            crossings,
            dict_stand,
            dict_parcel,
            dict_smz,
            dict_soil,
            dict_road,
            dict_external_opening,
            external_openings,
            face_incidence,
            footprints,
            fuel_connectivity,
            harvest_units,
            knownness,
            market_attach,
            network_edges,
            node_cell,
            openings,
            receipts,
            route_gaps,
            route_provenance,
            routes,
            stand_site,
            tile_sums,
            transforms,
            unit_access,
            unit_formation,
            unit_shape,
            unit_terrain,
        },
        amendment,
    })
}

// ---------------------------------------------------------------------------
// Low-level binary reader & table builder helpers
// ---------------------------------------------------------------------------

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn is_empty(&self) -> bool {
        self.pos == self.buf.len()
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let s = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(s)
    }

    fn read_u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    fn read_u16(&mut self) -> Option<u16> {
        self.take(2)
            .map(|b| u16::from_le_bytes(b.try_into().expect("2")))
    }

    fn read_i16(&mut self) -> Option<i16> {
        self.take(2)
            .map(|b| i16::from_le_bytes(b.try_into().expect("2")))
    }

    fn read_u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|b| u32::from_le_bytes(b.try_into().expect("4")))
    }

    fn read_i32(&mut self) -> Option<i32> {
        self.take(4)
            .map(|b| i32::from_le_bytes(b.try_into().expect("4")))
    }

    fn read_u64(&mut self) -> Option<u64> {
        self.take(8)
            .map(|b| u64::from_le_bytes(b.try_into().expect("8")))
    }

    fn read_i64(&mut self) -> Option<i64> {
        self.take(8)
            .map(|b| i64::from_le_bytes(b.try_into().expect("8")))
    }

    fn read_i128(&mut self) -> Option<i128> {
        self.take(16)
            .map(|b| i128::from_le_bytes(b.try_into().expect("16")))
    }

    fn read_digest(&mut self) -> Option<Digest32> {
        self.take(32)
            .map(|b| Digest32(b.try_into().expect("32")))
    }
}

struct VarCol {
    offsets: Vec<u32>,
    heap: Vec<u8>,
}

impl VarCol {
    fn new(cap: usize) -> Self {
        let mut offsets = Vec::with_capacity(cap + 1);
        offsets.push(0);
        Self {
            offsets,
            heap: Vec::new(),
        }
    }

    fn push(&mut self, table: &str, bytes: &[u8]) -> Result<(), Refusal> {
        self.heap.extend_from_slice(bytes);
        let end = u32::try_from(self.heap.len())
            .map_err(|_| ref130_encoding(table, "var_col_overflow"))?;
        self.offsets.push(end);
        Ok(())
    }

    fn write_to(&self, out: &mut Vec<u8>) {
        for &off in &self.offsets {
            out.extend_from_slice(&off.to_le_bytes());
        }
        out.extend_from_slice(&self.heap);
    }
}

fn finish_table(
    table: &str,
    row_count: usize,
    fixed: &[u8],
    vars: &[VarCol],
) -> Result<Vec<u8>, Refusal> {
    let rc = u32::try_from(row_count).map_err(|_| ref130_encoding(table, "row_count_overflow"))?;
    let mut out = Vec::with_capacity(6 + fixed.len());
    out.extend_from_slice(&FMT_LB1_VERSION.to_le_bytes());
    out.extend_from_slice(&rc.to_le_bytes());
    out.extend_from_slice(fixed);
    for v in vars {
        v.write_to(&mut out);
    }
    Ok(out)
}

struct DecodedTable<'a> {
    row_count: usize,
    fixed: &'a [u8],
    vars: Vec<Vec<&'a [u8]>>,
}

fn parse_table<'a>(
    table: &str,
    bytes: &'a [u8],
    row_width: usize,
    num_vars: usize,
) -> Result<DecodedTable<'a>, Refusal> {
    let mut r = Reader::new(bytes);
    let ver = r
        .read_u16()
        .ok_or_else(|| ref130_encoding(table, "truncated_version"))?;
    if ver != FMT_LB1_VERSION {
        return Err(ref130_encoding(table, "bad_version"));
    }
    let row_count = r
        .read_u32()
        .ok_or_else(|| ref130_encoding(table, "truncated_row_count"))? as usize;
    let fixed_len = row_count
        .checked_mul(row_width)
        .ok_or_else(|| ref130_encoding(table, "fixed_len_overflow"))?;
    let fixed = r
        .take(fixed_len)
        .ok_or_else(|| ref130_encoding(table, "truncated_rows"))?;

    let mut vars = Vec::with_capacity(num_vars);
    for _ in 0..num_vars {
        let offset_count = row_count
            .checked_add(1)
            .ok_or_else(|| ref130_encoding(table, "offset_count_overflow"))?;
        let mut offsets = Vec::with_capacity(offset_count);
        for i in 0..offset_count {
            let off = r
                .read_u32()
                .ok_or_else(|| ref130_encoding(table, "truncated_offsets"))? as usize;
            if i == 0 && off != 0 {
                return Err(ref130_encoding(table, "first_offset_nonzero"));
            }
            if let Some(&prev) = offsets.last()
                && off < prev
            {
                return Err(ref130_encoding(table, "decreasing_offset"));
            }
            offsets.push(off);
        }
        let heap_len = *offsets.last().expect("at least terminal offset");
        let heap = r
            .take(heap_len)
            .ok_or_else(|| ref130_encoding(table, "truncated_heap"))?;
        let mut col = Vec::with_capacity(row_count);
        for w in offsets.windows(2) {
            col.push(&heap[w[0]..w[1]]);
        }
        vars.push(col);
    }

    if !r.is_empty() {
        return Err(ref130_encoding(table, "trailing_table_bytes"));
    }

    Ok(DecodedTable {
        row_count,
        fixed,
        vars,
    })
}

fn check_zero_pad(table: &str, bytes: &[u8]) -> Result<(), Refusal> {
    if bytes.iter().any(|&b| b != 0) {
        return Err(ref130_encoding(table, "nonzero_pad"));
    }
    Ok(())
}

fn read_bool(table: &str, r: &mut Reader<'_>) -> Result<bool, Refusal> {
    match r.read_u8() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(ref130_encoding(table, "invalid_bool")),
    }
}

fn read_utf8<'a>(table: &str, bytes: &'a [u8]) -> Result<&'a str, Refusal> {
    std::str::from_utf8(bytes).map_err(|_| ref130_encoding(table, "invalid_utf8"))
}

fn unknown_why_to_u8(w: UnknownWhy) -> u8 {
    match w {
        UnknownWhy::NoEvidence => 0,
        UnknownWhy::NoCrosswalkRow => 1,
        UnknownWhy::OutsideMirror => 2,
        UnknownWhy::Unrecorded => 3,
    }
}

fn u8_to_unknown_why(table: &str, tag: u8) -> Result<UnknownWhy, Refusal> {
    match tag {
        0 => Ok(UnknownWhy::NoEvidence),
        1 => Ok(UnknownWhy::NoCrosswalkRow),
        2 => Ok(UnknownWhy::OutsideMirror),
        3 => Ok(UnknownWhy::Unrecorded),
        _ => Err(ref130_encoding(table, "invalid_unknown_why")),
    }
}

fn write_known_unit(out: &mut Vec<u8>, k: &Known<()>) {
    match k {
        Known::Is(()) => out.extend_from_slice(&[0, 0]),
        Known::Unknown(w) => out.extend_from_slice(&[1, unknown_why_to_u8(*w)]),
    }
}

fn read_known_unit(table: &str, r: &mut Reader<'_>) -> Result<Known<()>, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_known"))?;
    let payload = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_known"))?;
    match tag {
        0 => {
            if payload != 0 {
                return Err(ref130_encoding(table, "nonzero_pad"));
            }
            Ok(Known::Is(()))
        }
        1 => Ok(Known::Unknown(u8_to_unknown_why(table, payload)?)),
        _ => Err(ref130_encoding(table, "invalid_known_tag")),
    }
}

fn write_known_bool(out: &mut Vec<u8>, k: &Known<bool>) {
    match k {
        Known::Is(b) => out.extend_from_slice(&[0, u8::from(*b)]),
        Known::Unknown(w) => out.extend_from_slice(&[1, unknown_why_to_u8(*w)]),
    }
}

fn read_known_bool(table: &str, r: &mut Reader<'_>) -> Result<Known<bool>, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_known_bool"))?;
    let payload = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_known_bool"))?;
    match tag {
        0 => match payload {
            0 => Ok(Known::Is(false)),
            1 => Ok(Known::Is(true)),
            _ => Err(ref130_encoding(table, "invalid_bool")),
        },
        1 => Ok(Known::Unknown(u8_to_unknown_why(table, payload)?)),
        _ => Err(ref130_encoding(table, "invalid_known_tag")),
    }
}

fn write_known_time(out: &mut Vec<u8>, k: &Known<ForestTime>) {
    match k {
        Known::Is(t) => {
            out.push(0);
            out.extend_from_slice(&t.as_micros().to_le_bytes());
        }
        Known::Unknown(w) => {
            out.push(1);
            out.push(unknown_why_to_u8(*w));
            out.extend_from_slice(&[0u8; 7]);
        }
    }
}

fn read_known_time(table: &str, r: &mut Reader<'_>) -> Result<Known<ForestTime>, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_known_time"))?;
    let body = r
        .take(8)
        .ok_or_else(|| ref130_encoding(table, "truncated_known_time"))?;
    match tag {
        0 => Ok(Known::Is(ForestTime::from_micros(i64::from_le_bytes(
            body.try_into().expect("8"),
        )))),
        1 => {
            let why = u8_to_unknown_why(table, body[0])?;
            check_zero_pad(table, &body[1..])?;
            Ok(Known::Unknown(why))
        }
        _ => Err(ref130_encoding(table, "invalid_known_tag")),
    }
}

fn write_opt_angle(table: &str, out: &mut Vec<u8>, a: Option<u16>) -> Result<(), Refusal> {
    match a {
        None => out.extend_from_slice(&[0, 0, 0]),
        Some(v) => {
            if v >= 3600 {
                return Err(ref130_encoding(table, "angle_out_of_range"));
            }
            out.push(1);
            out.extend_from_slice(&v.to_le_bytes());
        }
    }
    Ok(())
}

fn read_opt_angle(table: &str, r: &mut Reader<'_>) -> Result<Option<u16>, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_opt_u16"))?;
    let body = r
        .take(2)
        .ok_or_else(|| ref130_encoding(table, "truncated_opt_u16"))?;
    match tag {
        0 => {
            check_zero_pad(table, body)?;
            Ok(None)
        }
        1 => {
            let v = u16::from_le_bytes(body.try_into().expect("2"));
            if v >= 3600 {
                return Err(ref130_encoding(table, "angle_out_of_range"));
            }
            Ok(Some(v))
        }
        _ => Err(ref130_encoding(table, "invalid_option_tag")),
    }
}

fn write_exact_qty(out: &mut Vec<u8>, q: &ExactQty) {
    out.extend_from_slice(&q.mantissa.to_le_bytes());
    out.push(q.scale);
    out.extend_from_slice(&q.unit.0.to_le_bytes());
}

fn read_exact_qty(table: &str, r: &mut Reader<'_>) -> Result<ExactQty, Refusal> {
    let mantissa = r
        .read_i128()
        .ok_or_else(|| ref130_encoding(table, "truncated_qty"))?;
    let scale = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_qty"))?;
    let unit = MeasUnit(
        r.read_u32()
            .ok_or_else(|| ref130_encoding(table, "truncated_qty"))?,
    );
    Ok(ExactQty {
        mantissa,
        scale,
        unit,
    })
}

fn check_qty_basis(
    table: &str,
    q: &ExactQty,
    expected_unit: MeasUnit,
    expected_scale: u8,
) -> Result<(), Refusal> {
    if q.unit != expected_unit || q.scale != expected_scale {
        return Err(ref130_encoding(table, "invalid_qty_basis"));
    }
    Ok(())
}

fn write_cell(out: &mut Vec<u8>, cell: CellId) {
    out.extend_from_slice(&cell.tile.y.to_le_bytes());
    out.extend_from_slice(&cell.tile.x.to_le_bytes());
    out.extend_from_slice(&cell.row.to_le_bytes());
    out.extend_from_slice(&cell.col.to_le_bytes());
}

fn read_cell(table: &str, r: &mut Reader<'_>) -> Result<CellId, Refusal> {
    let ty = r
        .read_i32()
        .ok_or_else(|| ref130_encoding(table, "truncated_cell"))?;
    let tx = r
        .read_i32()
        .ok_or_else(|| ref130_encoding(table, "truncated_cell"))?;
    let row = r
        .read_u16()
        .ok_or_else(|| ref130_encoding(table, "truncated_cell"))?;
    let col = r
        .read_u16()
        .ok_or_else(|| ref130_encoding(table, "truncated_cell"))?;
    if !(-32767..=32767).contains(&ty) || !(-32767..=32767).contains(&tx) {
        return Err(ref130_encoding(table, "tile_out_of_range"));
    }
    Ok(CellId {
        tile: TileId { y: ty, x: tx },
        row,
        col,
    })
}

fn unit_ref_parts(u: &UnitRef) -> (u8, &str) {
    let (layer, name) = u.layer_and_name();
    (layer as u8, name)
}

fn build_unit_ref(table: &str, tag: u8, raw: &[u8]) -> Result<UnitRef, Refusal> {
    let s = read_utf8(table, raw)?;
    match tag {
        0 => StandId::new(s)
            .map(UnitRef::Stand)
            .map_err(|_| ref130_encoding(table, "invalid_stand_id")),
        1 => ParcelId::new(s)
            .map(UnitRef::Parcel)
            .map_err(|_| ref130_encoding(table, "invalid_parcel_id")),
        2 => SmzId::new(s)
            .map(UnitRef::Smz)
            .map_err(|_| ref130_encoding(table, "invalid_smz_id")),
        3 => SoilComponentId::new(s)
            .map(UnitRef::Soil)
            .map_err(|_| ref130_encoding(table, "invalid_soil_id")),
        4 => EdgeId::new(s)
            .map(UnitRef::Road)
            .map_err(|_| ref130_encoding(table, "invalid_edge_id")),
        5 => ExternalOpeningId::new(s)
            .map(UnitRef::ExternalOpening)
            .map_err(|_| ref130_encoding(table, "invalid_ext_opening_id")),
        _ => Err(ref130_encoding(table, "invalid_unit_ref_tag")),
    }
}

fn write_opening_kind(
    table: &str,
    fixed: &mut Vec<u8>,
    agent_col: &mut VarCol,
    kind: &OpeningKind,
) -> Result<(), Refusal> {
    match kind {
        OpeningKind::VerifiedClearcut => {
            fixed.push(0);
            fixed.extend_from_slice(&0u32.to_le_bytes());
            agent_col.push(table, &[])?;
        }
        OpeningKind::VerifiedPartialCut => {
            fixed.push(1);
            fixed.extend_from_slice(&0u32.to_le_bytes());
            agent_col.push(table, &[])?;
        }
        OpeningKind::VerifiedSalvage => {
            fixed.push(2);
            fixed.extend_from_slice(&0u32.to_le_bytes());
            agent_col.push(table, &[])?;
        }
        OpeningKind::NaturalDisturbance { agent } => {
            if agent.0.is_empty() {
                return Err(ref130_encoding(table, "empty_agent_code"));
            }
            let alen = u32::try_from(agent.0.len())
                .map_err(|_| ref130_encoding(table, "agent_len_overflow"))?;
            fixed.push(3);
            fixed.extend_from_slice(&alen.to_le_bytes());
            agent_col.push(table, agent.0.as_bytes())?;
        }
        OpeningKind::LcmsFastLossInferred => {
            fixed.push(4);
            fixed.extend_from_slice(&0u32.to_le_bytes());
            agent_col.push(table, &[])?;
        }
        OpeningKind::LandfireDisturbanceInferred => {
            fixed.push(5);
            fixed.extend_from_slice(&0u32.to_le_bytes());
            agent_col.push(table, &[])?;
        }
    }
    Ok(())
}

fn read_opening_kind(
    table: &str,
    r: &mut Reader<'_>,
    agent_bytes: &[u8],
) -> Result<OpeningKind, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_opening_kind"))?;
    let pad_or_len = r
        .take(4)
        .ok_or_else(|| ref130_encoding(table, "truncated_opening_kind"))?;
    match tag {
        0 | 1 | 2 | 4 | 5 => {
            check_zero_pad(table, pad_or_len)?;
            if !agent_bytes.is_empty() {
                return Err(ref130_encoding(table, "unexpected_agent_bytes"));
            }
            Ok(match tag {
                0 => OpeningKind::VerifiedClearcut,
                1 => OpeningKind::VerifiedPartialCut,
                2 => OpeningKind::VerifiedSalvage,
                4 => OpeningKind::LcmsFastLossInferred,
                _ => OpeningKind::LandfireDisturbanceInferred,
            })
        }
        3 => {
            let expected_len = u32::from_le_bytes(pad_or_len.try_into().expect("4")) as usize;
            if expected_len == 0 || agent_bytes.len() != expected_len {
                return Err(ref130_encoding(table, "bad_agent_len"));
            }
            let s = read_utf8(table, agent_bytes)?;
            Ok(OpeningKind::NaturalDisturbance {
                agent: AgentCode(s.to_owned()),
            })
        }
        _ => Err(ref130_encoding(table, "invalid_opening_kind_tag")),
    }
}

fn area_class_to_tag(class: &EvidenceClass) -> Result<u8, Refusal> {
    match class {
        EvidenceClass::Derived => Ok(0),
        EvidenceClass::Transferred { .. } => Ok(1),
        EvidenceClass::Assertion => Err(ref134("assertion_in_area_gis")),
        EvidenceClass::Elicited => Err(ref134("elicited_in_area_gis")),
        _ => Err(ref134("disallowed_class_in_area_gis")),
    }
}

fn tag_to_area_class(table: &str, tag: u8) -> Result<EvidenceClass, Refusal> {
    match tag {
        0 => Ok(EvidenceClass::Derived),
        1 => Ok(EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0; 32])),
        }),
        _ => Err(ref130_encoding(table, "invalid_area_class_tag")),
    }
}

fn write_distance_basis(out: &mut Vec<u8>, b: DistanceBasis) {
    match b {
        DistanceBasis::GeodesicEllipsoid => {
            out.push(0);
            out.extend_from_slice(&[0u8; 4]);
        }
        DistanceBasis::LocalTangentGround => {
            out.push(1);
            out.extend_from_slice(&[0u8; 4]);
        }
        DistanceBasis::ProjectedGrid { max_scale_err_ppm } => {
            out.push(2);
            out.extend_from_slice(&max_scale_err_ppm.to_le_bytes());
        }
    }
}

fn read_distance_basis(table: &str, r: &mut Reader<'_>) -> Result<DistanceBasis, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_basis"))?;
    let body = r
        .take(4)
        .ok_or_else(|| ref130_encoding(table, "truncated_basis"))?;
    match tag {
        0 => {
            check_zero_pad(table, body)?;
            Ok(DistanceBasis::GeodesicEllipsoid)
        }
        1 => {
            check_zero_pad(table, body)?;
            Ok(DistanceBasis::LocalTangentGround)
        }
        2 => Ok(DistanceBasis::ProjectedGrid {
            max_scale_err_ppm: u32::from_le_bytes(body.try_into().expect("4")),
        }),
        _ => Err(ref130_encoding(table, "invalid_basis_tag")),
    }
}

fn road_class_to_u8(c: RoadClass) -> u8 {
    match c {
        RoadClass::Paved => 0,
        RoadClass::AllWeather => 1,
        RoadClass::DryWeather => 2,
        RoadClass::Native => 3,
        RoadClass::Closed => 4,
    }
}

fn u8_to_road_class(table: &str, tag: u8) -> Result<RoadClass, Refusal> {
    match tag {
        0 => Ok(RoadClass::Paved),
        1 => Ok(RoadClass::AllWeather),
        2 => Ok(RoadClass::DryWeather),
        3 => Ok(RoadClass::Native),
        4 => Ok(RoadClass::Closed),
        _ => Err(ref130_encoding(table, "invalid_road_class_tag")),
    }
}

fn write_evidence_class(out: &mut Vec<u8>, c: &EvidenceClass) {
    match c {
        EvidenceClass::Measured => {
            out.push(0);
            out.extend_from_slice(&[0u8; 32]);
        }
        EvidenceClass::Derived => {
            out.push(1);
            out.extend_from_slice(&[0u8; 32]);
        }
        EvidenceClass::ModelledCalibrated => {
            out.push(2);
            out.extend_from_slice(&[0u8; 32]);
        }
        EvidenceClass::ModelledUncalibrated => {
            out.push(3);
            out.extend_from_slice(&[0u8; 32]);
        }
        EvidenceClass::Transferred { aoa } => {
            out.push(4);
            out.extend_from_slice(&aoa.0.0);
        }
        EvidenceClass::Elicited => {
            out.push(5);
            out.extend_from_slice(&[0u8; 32]);
        }
        EvidenceClass::Assumed => {
            out.push(6);
            out.extend_from_slice(&[0u8; 32]);
        }
        EvidenceClass::Assertion => {
            out.push(7);
            out.extend_from_slice(&[0u8; 32]);
        }
    }
}

fn read_evidence_class(table: &str, r: &mut Reader<'_>) -> Result<EvidenceClass, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_evidence_class"))?;
    let body = r
        .take(32)
        .ok_or_else(|| ref130_encoding(table, "truncated_evidence_class"))?;
    if tag != 4 {
        check_zero_pad(table, body)?;
    }
    match tag {
        0 => Ok(EvidenceClass::Measured),
        1 => Ok(EvidenceClass::Derived),
        2 => Ok(EvidenceClass::ModelledCalibrated),
        3 => Ok(EvidenceClass::ModelledUncalibrated),
        4 => Ok(EvidenceClass::Transferred {
            aoa: AoaId(Digest32(body.try_into().expect("32"))),
        }),
        5 => Ok(EvidenceClass::Elicited),
        6 => Ok(EvidenceClass::Assumed),
        7 => Ok(EvidenceClass::Assertion),
        _ => Err(ref130_encoding(table, "invalid_evidence_class_tag")),
    }
}

fn write_terrain_source(out: &mut Vec<u8>, s: TerrainSource) {
    match s {
        TerrainSource::Dem30 => out.extend_from_slice(&[0, 0, 0]),
        TerrainSource::Dem10Sparse => out.extend_from_slice(&[1, 0, 0]),
        TerrainSource::NativeFine { res_dm } => {
            out.push(2);
            out.extend_from_slice(&res_dm.to_le_bytes());
        }
    }
}

fn read_terrain_source(table: &str, r: &mut Reader<'_>) -> Result<TerrainSource, Refusal> {
    let tag = r
        .read_u8()
        .ok_or_else(|| ref130_encoding(table, "truncated_terrain_source"))?;
    let body = r
        .take(2)
        .ok_or_else(|| ref130_encoding(table, "truncated_terrain_source"))?;
    match tag {
        0 => {
            check_zero_pad(table, body)?;
            Ok(TerrainSource::Dem30)
        }
        1 => {
            check_zero_pad(table, body)?;
            Ok(TerrainSource::Dem10Sparse)
        }
        2 => Ok(TerrainSource::NativeFine {
            res_dm: u16::from_le_bytes(body.try_into().expect("2")),
        }),
        _ => Err(ref130_encoding(table, "invalid_terrain_source_tag")),
    }
}

fn write_string_list(table: &str, items: &[&str]) -> Result<Vec<u8>, Refusal> {
    let mut buf = Vec::new();
    for s in items {
        let len =
            u32::try_from(s.len()).map_err(|_| ref130_encoding(table, "string_len_overflow"))?;
        buf.extend_from_slice(&len.to_le_bytes());
        buf.extend_from_slice(s.as_bytes());
    }
    Ok(buf)
}

fn read_string_list<'a>(table: &str, raw: &'a [u8]) -> Result<Vec<&'a str>, Refusal> {
    let mut r = Reader::new(raw);
    let mut out = Vec::new();
    while !r.is_empty() {
        let len = r
            .read_u32()
            .ok_or_else(|| ref130_encoding(table, "truncated_list_len"))? as usize;
        let b = r
            .take(len)
            .ok_or_else(|| ref130_encoding(table, "truncated_list_item"))?;
        out.push(read_utf8(table, b)?);
    }
    Ok(out)
}

fn check_strict_asc<K: Ord>(table: &str, prev: &mut Option<K>, cur: K) -> Option<Refusal> {
    let err = match prev {
        Some(p) if *p == cur => Some(ref130_key_order(table, "duplicate_key")),
        Some(p) if *p > cur => Some(ref130_key_order(table, "unordered_rows")),
        _ => None,
    };
    *prev = Some(cur);
    err
}

// ---------------------------------------------------------------------------
// Per-table encoders (all 34 keys in exact byte-sorted TABLE_KEYS order)
// ---------------------------------------------------------------------------

type EncodedTable = (&'static str, Digest32, Vec<u8>);

fn seal_one(key: &'static str, bytes: Vec<u8>) -> Result<EncodedTable, Refusal> {
    let digest = cas::root(&bytes).map_err(|_| ref130_table_digest(key))?;
    Ok((key, digest, bytes))
}

fn encode_all_tables(
    a: &LandbaseArtifact,
    check_cell_sum: bool,
) -> Result<(Vec<EncodedTable>, ()), Refusal> {
    if a.manifest.cell_m == 0 || a.manifest.tile_cells == 0 || a.manifest.tile_cells > 1024 {
        return Err(ref130_encoding("manifest", "invalid_grid"));
    }
    let t = &a.tables;
    let dict_lens = [
        t.dict_stand.len(),
        t.dict_parcel.len(),
        t.dict_smz.len(),
        t.dict_soil.len(),
        t.dict_road.len(),
        t.dict_external_opening.len(),
    ];
    let cell_area_cm2 = u64::from(a.manifest.cell_m) * 100 * u64::from(a.manifest.cell_m) * 100;

    let out = vec![
        seal_one("adjacency", encode_adjacency(&t.adjacency)?)?,
        seal_one("areas", encode_areas(&t.areas)?)?,
        seal_one(
            "atoms",
            encode_atoms(
                &t.atoms,
                a.manifest.tile_cells as u16,
                dict_lens,
                cell_area_cm2,
                check_cell_sum,
            )?,
        )?,
        seal_one("cell_terrain", encode_cell_terrain(&t.cell_terrain)?)?,
        seal_one("certificates", encode_certificates(&t.certificates)?)?,
        seal_one("coverage", encode_coverage(&t.coverage)?)?,
        seal_one("crossings", encode_crossings(&t.crossings)?)?,
        seal_one(
            "dict_external_opening",
            encode_dict_table("dict_external_opening", &t.dict_external_opening, |id| {
                id.as_str()
            })?,
        )?,
        seal_one(
            "dict_parcel",
            encode_dict_table("dict_parcel", &t.dict_parcel, |id| id.as_str())?,
        )?,
        seal_one(
            "dict_road",
            encode_dict_table("dict_road", &t.dict_road, |id| id.as_str())?,
        )?,
        seal_one(
            "dict_smz",
            encode_dict_table("dict_smz", &t.dict_smz, |id| id.as_str())?,
        )?,
        seal_one(
            "dict_soil",
            encode_dict_table("dict_soil", &t.dict_soil, |id| id.as_str())?,
        )?,
        seal_one(
            "dict_stand",
            encode_dict_table("dict_stand", &t.dict_stand, |id| id.as_str())?,
        )?,
        seal_one(
            "external_openings",
            encode_external_openings(&t.external_openings)?,
        )?,
        seal_one("face_incidence", encode_face_incidence(&t.face_incidence)?)?,
        seal_one("footprints", encode_footprints(&t.footprints)?)?,
        seal_one(
            "fuel_connectivity",
            encode_fuel_connectivity(&t.fuel_connectivity)?,
        )?,
        seal_one("harvest_units", encode_harvest_units(&t.harvest_units)?)?,
        seal_one("knownness", encode_knownness(&t.knownness)?)?,
        seal_one("market_attach", encode_market_attach(&t.market_attach)?)?,
        seal_one("network_edges", encode_network_edges(&t.network_edges)?)?,
        seal_one("node_cell", encode_node_cell(&t.node_cell)?)?,
        seal_one("openings", encode_openings(&t.openings)?)?,
        seal_one("receipts", encode_receipts(&t.receipts)?)?,
        seal_one("route_gaps", encode_route_gaps(&t.route_gaps)?)?,
        seal_one(
            "route_provenance",
            encode_route_provenance(&t.route_provenance)?,
        )?,
        seal_one("routes", encode_routes(&t.routes)?)?,
        seal_one("stand_site", encode_stand_site(&t.stand_site)?)?,
        seal_one("tile_sums", encode_tile_sums(&t.tile_sums)?)?,
        seal_one("transforms", encode_transforms(&t.transforms)?)?,
        seal_one("unit_access", encode_unit_access(&t.unit_access)?)?,
        seal_one("unit_formation", encode_unit_formation(&t.unit_formation)?)?,
        seal_one("unit_shape", encode_unit_shape(&t.unit_shape)?)?,
        seal_one("unit_terrain", encode_unit_terrain(&t.unit_terrain)?)?,
    ];
    debug_assert_eq!(out.len(), TABLE_KEYS.len());
    debug_assert!(out.iter().zip(TABLE_KEYS.iter()).all(|((k, _, _), e)| k == e));
    Ok((out, ()))
}

fn encode_dict_table<T: Ord>(
    table: &str,
    sets: &[Vec<T>],
    as_str: impl Fn(&T) -> &str,
) -> Result<Vec<u8>, Refusal> {
    if let Some(first) = sets.first()
        && !first.is_empty()
    {
        return Err(ref130_encoding(table, "slot0_not_empty"));
    }
    if sets.windows(2).any(|w| w[0] >= w[1]) {
        return Err(ref130_key_order(table, "dict_not_lexicographic"));
    }
    let mut fixed = Vec::with_capacity(sets.len() * 4);
    let mut var = VarCol::new(sets.len());
    for set in sets {
        if set.windows(2).any(|w| w[0] >= w[1]) {
            return Err(ref130_key_order(table, "dict_set_not_ascending"));
        }
        let strs: Vec<&str> = set.iter().map(&as_str).collect();
        if strs.iter().any(|s| !valid_key(s)) {
            return Err(ref130_encoding(table, "invalid_dict_key"));
        }
        let cnt =
            u32::try_from(set.len()).map_err(|_| ref130_encoding(table, "dict_set_overflow"))?;
        fixed.extend_from_slice(&cnt.to_le_bytes());
        var.push(table, &write_string_list(table, &strs)?)?;
    }
    finish_table(table, sets.len(), &fixed, &[var])
}

fn decode_dict_table<T: Ord, E>(
    table: &str,
    bytes: &[u8],
    ctor: impl Fn(&str) -> Result<T, E>,
) -> Result<(Vec<Vec<T>>, Option<Refusal>), Refusal> {
    let dt = parse_table(table, bytes, 4, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut sets = Vec::with_capacity(dt.row_count);
    let mut order_err: Option<Refusal> = None;
    for (i, &var0) in dt.vars[0].iter().enumerate() {
        let cnt = r.read_u32().expect("fixed len") as usize;
        let strs = read_string_list(table, var0)?;
        if strs.len() != cnt {
            return Err(ref130_encoding(table, "dict_count_mismatch"));
        }
        let mut set = Vec::with_capacity(cnt);
        for s in strs {
            let item = ctor(s).map_err(|_| ref130_encoding(table, "invalid_dict_key"))?;
            if let Some(prev) = set.last()
                && prev >= &item
                && order_err.is_none()
            {
                order_err = Some(ref130_key_order(table, "dict_set_not_ascending"));
            }
            set.push(item);
        }
        if i == 0 && !set.is_empty() {
            return Err(ref130_encoding(table, "slot0_not_empty"));
        }
        if let Some(prev) = sets.last()
            && prev >= &set
            && order_err.is_none()
        {
            order_err = Some(ref130_key_order(table, "dict_not_lexicographic"));
        }
        sets.push(set);
    }
    Ok((sets, order_err))
}

fn encode_adjacency(rows: &[Adjacency]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| (&x.a, &x.b).cmp(&(&y.a, &y.b)));
    let mut fixed = Vec::with_capacity(sorted.len() * 22);
    let mut a_col = VarCol::new(sorted.len());
    let mut b_col = VarCol::new(sorted.len());
    let mut prev: Option<(&UnitRef, &UnitRef)> = None;
    for row in &sorted {
        if row.a >= row.b {
            return Err(ref130_encoding("adjacency", "requires_a_lt_b"));
        }
        if let Some(err) = check_strict_asc("adjacency", &mut prev, (&row.a, &row.b)) {
            return Err(err);
        }
        let (at, aid) = unit_ref_parts(&row.a);
        let (bt, bid) = unit_ref_parts(&row.b);
        fixed.push(at);
        fixed.push(bt);
        fixed.extend_from_slice(&row.shared_edge_mm.to_le_bytes());
        fixed.push(u8::from(row.corner_contact));
        fixed.extend_from_slice(&row.gap_mm.to_le_bytes());
        write_opt_angle("adjacency", &mut fixed, row.bearing_ddeg)?;
        a_col.push("adjacency", aid.as_bytes())?;
        b_col.push("adjacency", bid.as_bytes())?;
    }
    finish_table("adjacency", sorted.len(), &fixed, &[a_col, b_col])
}

fn decode_adjacency(bytes: &[u8]) -> Result<(Vec<Adjacency>, Option<Refusal>), Refusal> {
    let dt = parse_table("adjacency", bytes, 22, 2)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(UnitRef, UnitRef)> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let at = r.read_u8().expect("fixed");
        let bt = r.read_u8().expect("fixed");
        let a = build_unit_ref("adjacency", at, dt.vars[0][i])?;
        let b = build_unit_ref("adjacency", bt, dt.vars[1][i])?;
        if a >= b {
            return Err(ref130_encoding("adjacency", "requires_a_lt_b"));
        }
        let shared_edge_mm = r.read_u64().expect("fixed");
        let corner_contact = read_bool("adjacency", &mut r)?;
        let gap_mm = r.read_u64().expect("fixed");
        let bearing_ddeg = read_opt_angle("adjacency", &mut r)?;
        if order_err.is_none() {
            order_err = check_strict_asc("adjacency", &mut prev, (a.clone(), b.clone()));
        }
        out.push(Adjacency {
            a,
            b,
            shared_edge_mm,
            corner_contact,
            gap_mm,
            bearing_ddeg,
        });
    }
    Ok((out, order_err))
}

fn encode_areas(rows: &[AreaRow]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.unit.cmp(&y.unit));
    let mut fixed = Vec::with_capacity(sorted.len() * 44);
    let mut u_col = VarCol::new(sorted.len());
    let mut prev: Option<&UnitRef> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("areas", &mut prev, &row.unit) {
            return Err(err);
        }
        check_qty_basis("areas", &row.area.area, UNIT_SQUARE_METRE, 4)?;
        check_qty_basis("areas", &row.area.bound, UNIT_SQUARE_METRE, 4)?;
        if row.area.area.mantissa < 0 || row.area.bound.mantissa < 0 {
            return Err(ref130_encoding("areas", "negative_area"));
        }
        let class_tag = area_class_to_tag(&row.area.class)?;
        let (ut, uid) = unit_ref_parts(&row.unit);
        fixed.push(ut);
        write_exact_qty(&mut fixed, &row.area.area);
        write_exact_qty(&mut fixed, &row.area.bound);
        fixed.push(class_tag);
        u_col.push("areas", uid.as_bytes())?;
    }
    finish_table("areas", sorted.len(), &fixed, &[u_col])
}

fn decode_areas(bytes: &[u8]) -> Result<(Vec<AreaRow>, Option<Refusal>), Refusal> {
    let dt = parse_table("areas", bytes, 44, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitRef> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let ut = r.read_u8().expect("fixed");
        let unit = build_unit_ref("areas", ut, var0)?;
        let area = read_exact_qty("areas", &mut r)?;
        let bound = read_exact_qty("areas", &mut r)?;
        check_qty_basis("areas", &area, UNIT_SQUARE_METRE, 4)?;
        check_qty_basis("areas", &bound, UNIT_SQUARE_METRE, 4)?;
        if area.mantissa < 0 || bound.mantissa < 0 {
            return Err(ref130_encoding("areas", "negative_area"));
        }
        let class = tag_to_area_class("areas", r.read_u8().expect("fixed"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("areas", &mut prev, unit.clone());
        }
        out.push(AreaRow {
            unit,
            area: AreaGis { area, bound, class },
        });
    }
    Ok((out, order_err))
}

fn encode_atoms(
    groups: &[TileAtomGroup],
    tile_cells: u16,
    dict_lens: [usize; 6],
    cell_area_cm2: u64,
    check_cell_sum: bool,
) -> Result<Vec<u8>, Refusal> {
    let mut sorted = groups.to_vec();
    sorted.sort_by_key(|g| g.tile);
    let mut fixed = Vec::with_capacity(sorted.len() * 8);
    let mut col = VarCol::new(sorted.len());
    let mut prev_tile: Option<TileId> = None;
    for group in &mut sorted {
        if !(-32767..=32767).contains(&group.tile.y) || !(-32767..=32767).contains(&group.tile.x) {
            return Err(ref130_encoding("atoms", "tile_out_of_range"));
        }
        if let Some(err) = check_strict_asc("atoms", &mut prev_tile, group.tile) {
            return Err(err);
        }
        if group.atoms.is_empty() {
            return Err(ref130_encoding("atoms", "empty_tile"));
        }
        group.atoms.sort_by_key(|a| (a.cell.row, a.cell.col, a.idx));
        let cnt = u32::try_from(group.atoms.len())
            .map_err(|_| ref130_encoding("atoms", "atom_count_overflow"))?;
        let mut tbuf = Vec::with_capacity(6 + group.atoms.len() * 40);
        tbuf.extend_from_slice(&FMT_LB1_VERSION.to_le_bytes());
        tbuf.extend_from_slice(&cnt.to_le_bytes());
        let mut prev_key: Option<(u16, u16, u16)> = None;
        for atom in &group.atoms {
            if atom.cell.tile != group.tile
                || atom.cell.row >= tile_cells
                || atom.cell.col >= tile_cells
            {
                return Err(ref130_encoding("atoms", "cell_out_of_tile"));
            }
            if let Some(err) = check_strict_asc(
                "atoms",
                &mut prev_key,
                (atom.cell.row, atom.cell.col, atom.idx),
            ) {
                return Err(err);
            }
            for (layer, &slot) in atom.slots.iter().enumerate() {
                if slot as usize >= dict_lens[layer] {
                    return Err(ref130_encoding("atoms", "slot_oob"));
                }
            }
            let row = atom
                .encode_row()
                .map_err(|_| ref130_encoding("atoms", "faceid_overflow"))?;
            tbuf.extend_from_slice(&row);
        }
        if check_cell_sum {
            for cell_atoms in group.atoms.chunk_by(|a, b| a.cell == b.cell) {
                if cell_atoms.iter().all(|a| a.slots == [0; 6]) {
                    return Err(ref130_encoding("atoms", "nodata_cell_stored"));
                }
                let sum: u64 = cell_atoms.iter().map(|a| u64::from(a.area_cm2)).sum();
                if sum != cell_area_cm2 {
                    return Err(ref130_encoding("atoms", "cell_sum_mismatch"));
                }
            }
        }
        fixed.extend_from_slice(&group.tile.y.to_le_bytes());
        fixed.extend_from_slice(&group.tile.x.to_le_bytes());
        col.push("atoms", &tbuf)?;
    }
    finish_table("atoms", sorted.len(), &fixed, &[col])
}

fn decode_atoms(
    bytes: &[u8],
    tile_cells: u16,
    dict_lens: [usize; 6],
) -> Result<(Vec<TileAtomGroup>, Option<Refusal>), Refusal> {
    let dt = parse_table("atoms", bytes, 8, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut groups = Vec::with_capacity(dt.row_count);
    let mut prev_tile: Option<TileId> = None;
    let mut order_err = None;
    for &slice in &dt.vars[0] {
        let tile = TileId {
            y: r.read_i32().expect("fixed"),
            x: r.read_i32().expect("fixed"),
        };
        if !(-32767..=32767).contains(&tile.y) || !(-32767..=32767).contains(&tile.x) {
            return Err(ref130_encoding("atoms", "tile_out_of_range"));
        }
        if order_err.is_none() {
            order_err = check_strict_asc("atoms", &mut prev_tile, tile);
        }
        let mut tr = Reader::new(slice);
        let ver = tr
            .read_u16()
            .ok_or_else(|| ref130_encoding("atoms", "truncated_tile_ver"))?;
        if ver != FMT_LB1_VERSION {
            return Err(ref130_encoding("atoms", "bad_tile_ver"));
        }
        let cnt = tr
            .read_u32()
            .ok_or_else(|| ref130_encoding("atoms", "truncated_tile_count"))? as usize;
        if cnt == 0 {
            return Err(ref130_encoding("atoms", "empty_tile"));
        }
        let body_len = cnt
            .checked_mul(40)
            .ok_or_else(|| ref130_encoding("atoms", "tile_body_overflow"))?;
        let body = tr
            .take(body_len)
            .ok_or_else(|| ref130_encoding("atoms", "truncated_tile_rows"))?;
        if !tr.is_empty() {
            return Err(ref130_encoding("atoms", "trailing_tile_bytes"));
        }
        let mut atoms = Vec::with_capacity(cnt);
        let mut prev_key: Option<(u16, u16, u16)> = None;
        for arr in body.as_chunks::<40>().0 {
            let atom = CoverageAtom::decode_row(tile, arr)
                .map_err(|_| ref130_encoding("atoms", "invalid_atom_row"))?;
            if atom.cell.row >= tile_cells || atom.cell.col >= tile_cells {
                return Err(ref130_encoding("atoms", "cell_out_of_tile"));
            }
            for (layer, &slot) in atom.slots.iter().enumerate() {
                if slot as usize >= dict_lens[layer] {
                    return Err(ref130_encoding("atoms", "slot_oob"));
                }
            }
            if order_err.is_none() {
                order_err = check_strict_asc(
                    "atoms",
                    &mut prev_key,
                    (atom.cell.row, atom.cell.col, atom.idx),
                );
            }
            atoms.push(atom);
        }
        groups.push(TileAtomGroup { tile, atoms });
    }
    Ok((groups, order_err))
}

fn encode_cell_terrain(rows: &[CellTerrain]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.cell);
    let mut fixed = Vec::with_capacity(sorted.len() * 21);
    let mut prev: Option<CellId> = None;
    for row in &sorted {
        CellTerrain::new(row.cell, row.elev_dm, row.slope_permille, row.aspect_ddeg)
            .map_err(|_| ref130_encoding("cell_terrain", "invalid_slope_aspect"))?;
        if let Some(err) = check_strict_asc("cell_terrain", &mut prev, row.cell) {
            return Err(err);
        }
        write_cell(&mut fixed, row.cell);
        fixed.extend_from_slice(&row.elev_dm.to_le_bytes());
        fixed.extend_from_slice(&row.slope_permille.to_le_bytes());
        write_opt_angle("cell_terrain", &mut fixed, row.aspect_ddeg)?;
    }
    finish_table("cell_terrain", sorted.len(), &fixed, &[])
}

fn decode_cell_terrain(bytes: &[u8]) -> Result<(Vec<CellTerrain>, Option<Refusal>), Refusal> {
    let dt = parse_table("cell_terrain", bytes, 21, 0)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<CellId> = None;
    let mut order_err = None;
    for _ in 0..dt.row_count {
        let cell = read_cell("cell_terrain", &mut r)?;
        let elev_dm = r.read_i32().expect("fixed");
        let slope_permille = r.read_u16().expect("fixed");
        let aspect_ddeg = read_opt_angle("cell_terrain", &mut r)?;
        let row = CellTerrain::new(cell, elev_dm, slope_permille, aspect_ddeg)
            .map_err(|_| ref130_encoding("cell_terrain", "invalid_slope_aspect"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("cell_terrain", &mut prev, cell);
        }
        out.push(row);
    }
    Ok((out, order_err))
}

fn encode_certificates(rows: &[CertificateRow]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| (x.cert.process.as_str(), x.tile).cmp(&(y.cert.process.as_str(), y.tile)));
    let mut fixed = Vec::with_capacity(sorted.len() * 33);
    let mut p_col = VarCol::new(sorted.len());
    let mut s_col = VarCol::new(sorted.len());
    let mut prev: Option<(&str, TileId)> = None;
    for row in &sorted {
        if !CERTIFICATE_PROCESSES.contains(&row.cert.process.as_str()) {
            return Err(ref130_encoding("certificates", "unknown_process"));
        }
        if let Some(err) =
            check_strict_asc("certificates", &mut prev, (row.cert.process.as_str(), row.tile))
        {
            return Err(err);
        }
        fixed.extend_from_slice(&row.tile.y.to_le_bytes());
        fixed.extend_from_slice(&row.tile.x.to_le_bytes());
        fixed.extend_from_slice(&row.cert.native_support_dm.to_le_bytes());
        fixed.extend_from_slice(&row.cert.analysis_cell_m.to_le_bytes());
        fixed.extend_from_slice(&row.cert.positional_err_mm.to_le_bytes());
        fixed.extend_from_slice(&row.cert.aggregation_err.num().to_le_bytes());
        fixed.extend_from_slice(&row.cert.aggregation_err.den().to_le_bytes());
        fixed.push(u8::from(row.cert.decision_sensitive));
        p_col.push("certificates", row.cert.process.as_bytes())?;
        s_col.push("certificates", row.cert.source_product.as_bytes())?;
    }
    finish_table("certificates", sorted.len(), &fixed, &[p_col, s_col])
}

fn decode_certificates(bytes: &[u8]) -> Result<(Vec<CertificateRow>, Option<Refusal>), Refusal> {
    let dt = parse_table("certificates", bytes, 33, 2)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(String, TileId)> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let tile = TileId {
            y: r.read_i32().expect("fixed"),
            x: r.read_i32().expect("fixed"),
        };
        let native_support_dm = r.read_u16().expect("fixed");
        let analysis_cell_m = r.read_u16().expect("fixed");
        let positional_err_mm = r.read_u32().expect("fixed");
        let num = r.read_i64().expect("fixed");
        let den = r.read_u64().expect("fixed");
        let aggregation_err = Ratio::from_parts(num, den)
            .map_err(|_| ref130_encoding("certificates", "invalid_ratio"))?;
        if aggregation_err.num() != num || aggregation_err.den() != den {
            return Err(ref130_encoding("certificates", "unreduced_ratio"));
        }
        let decision_sensitive = read_bool("certificates", &mut r)?;
        let process = read_utf8("certificates", dt.vars[0][i])?.to_owned();
        if !CERTIFICATE_PROCESSES.contains(&process.as_str()) {
            return Err(ref130_encoding("certificates", "unknown_process"));
        }
        let source_product = read_utf8("certificates", dt.vars[1][i])?.to_owned();
        if order_err.is_none() {
            order_err = check_strict_asc("certificates", &mut prev, (process.clone(), tile));
        }
        out.push(CertificateRow {
            tile,
            cert: ResolutionCertificate {
                process,
                source_product,
                native_support_dm,
                analysis_cell_m,
                positional_err_mm,
                aggregation_err,
                decision_sensitive,
            },
        });
    }
    Ok((out, order_err))
}

fn encode_coverage(rows: &[Coverage]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| (x.cell, &x.unit).cmp(&(y.cell, &y.unit)));
    let mut fixed = Vec::with_capacity(sorted.len() * 17);
    let mut u_col = VarCol::new(sorted.len());
    let mut prev: Option<(CellId, &UnitRef)> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("coverage", &mut prev, (row.cell, &row.unit)) {
            return Err(err);
        }
        let (ut, uid) = unit_ref_parts(&row.unit);
        write_cell(&mut fixed, row.cell);
        fixed.push(ut);
        fixed.extend_from_slice(&row.area_cm2.to_le_bytes());
        u_col.push("coverage", uid.as_bytes())?;
    }
    finish_table("coverage", sorted.len(), &fixed, &[u_col])
}

fn decode_coverage(bytes: &[u8]) -> Result<(Vec<Coverage>, Option<Refusal>), Refusal> {
    let dt = parse_table("coverage", bytes, 17, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(CellId, UnitRef)> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let cell = read_cell("coverage", &mut r)?;
        let ut = r.read_u8().expect("fixed");
        let area_cm2 = r.read_u32().expect("fixed");
        let unit = build_unit_ref("coverage", ut, var0)?;
        if order_err.is_none() {
            order_err = check_strict_asc("coverage", &mut prev, (cell, unit.clone()));
        }
        out.push(Coverage {
            cell,
            unit,
            area_cm2,
        });
    }
    Ok((out, order_err))
}

fn encode_crossings(rows: &[StreamCrossing]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| (&x.edge, x.at_mm).cmp(&(&y.edge, y.at_mm)));
    let mut fixed = Vec::with_capacity(sorted.len() * 14);
    let mut e_col = VarCol::new(sorted.len());
    let mut prev: Option<(&EdgeId, u64)> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("crossings", &mut prev, (&row.edge, row.at_mm)) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.at_mm.to_le_bytes());
        fixed.extend_from_slice(&row.fcode.to_le_bytes());
        write_known_bool(&mut fixed, &row.culvert);
        e_col.push("crossings", row.edge.as_str().as_bytes())?;
    }
    finish_table("crossings", sorted.len(), &fixed, &[e_col])
}

fn decode_crossings(bytes: &[u8]) -> Result<(Vec<StreamCrossing>, Option<Refusal>), Refusal> {
    let dt = parse_table("crossings", bytes, 14, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(EdgeId, u64)> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let at_mm = r.read_u64().expect("fixed");
        let fcode = r.read_u32().expect("fixed");
        let culvert = read_known_bool("crossings", &mut r)?;
        let edge = EdgeId::new(read_utf8("crossings", var0)?)
            .map_err(|_| ref130_encoding("crossings", "invalid_edge_id"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("crossings", &mut prev, (edge.clone(), at_mm));
        }
        out.push(StreamCrossing {
            edge,
            at_mm,
            fcode,
            culvert,
        });
    }
    Ok((out, order_err))
}

fn encode_external_openings(rows: &[ExternalOpening]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.id.cmp(&y.id));
    let mut fixed = Vec::with_capacity(sorted.len() * 67);
    let mut id_col = VarCol::new(sorted.len());
    let mut ag_col = VarCol::new(sorted.len());
    let mut prev: Option<&ExternalOpeningId> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("external_openings", &mut prev, &row.id) {
            return Err(err);
        }
        check_qty_basis("external_openings", &row.area, UNIT_SQUARE_METRE, 4)?;
        if row.area.mantissa < 0 {
            return Err(ref130_encoding("external_openings", "negative_area"));
        }
        // B3D-WP-04-21/-24: stored FootprintRef omits landbase; only 32 B atoms digest is written.
        fixed.extend_from_slice(&row.footprint.atoms.0);
        write_exact_qty(&mut fixed, &row.area);
        write_known_time(&mut fixed, &row.opened_at);
        write_opening_kind("external_openings", &mut fixed, &mut ag_col, &row.kind)?;
        id_col.push("external_openings", row.id.as_str().as_bytes())?;
    }
    finish_table("external_openings", sorted.len(), &fixed, &[id_col, ag_col])
}

fn decode_external_openings(
    bytes: &[u8],
    fp_map: &BTreeMap<Digest32, FootprintGranularity>,
) -> Result<(Vec<ExternalOpening>, Option<Refusal>), Refusal> {
    let dt = parse_table("external_openings", bytes, 67, 2)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<ExternalOpeningId> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let atoms = r.read_digest().expect("fixed");
        let area = read_exact_qty("external_openings", &mut r)?;
        check_qty_basis("external_openings", &area, UNIT_SQUARE_METRE, 4)?;
        if area.mantissa < 0 {
            return Err(ref130_encoding("external_openings", "negative_area"));
        }
        let opened_at = read_known_time("external_openings", &mut r)?;
        let kind = read_opening_kind("external_openings", &mut r, dt.vars[1][i])?;
        let id = ExternalOpeningId::new(read_utf8("external_openings", dt.vars[0][i])?)
            .map_err(|_| ref130_encoding("external_openings", "invalid_id"))?;
        let granularity = *fp_map
            .get(&atoms)
            .ok_or_else(|| ref130_encoding("external_openings", "missing_footprint_row"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("external_openings", &mut prev, id.clone());
        }
        out.push(ExternalOpening {
            id,
            footprint: FootprintRef {
                landbase: LandbaseId(Digest32([0; 32])),
                atoms,
                granularity,
            },
            area,
            opened_at,
            kind,
        });
    }
    Ok((out, order_err))
}

fn encode_face_incidence(rows: &[FaceIncidence]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| (r.a, r.b));
    let mut fixed = Vec::with_capacity(sorted.len() * 36);
    let mut ed_col = VarCol::new(sorted.len());
    let mut prev: Option<(FaceId, FaceId)> = None;
    for row in &sorted {
        if row.a >= row.b {
            return Err(ref130_encoding("face_incidence", "requires_a_lt_b"));
        }
        if let Some(err) = check_strict_asc("face_incidence", &mut prev, (row.a, row.b)) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.a.0.to_le_bytes());
        fixed.extend_from_slice(&row.b.0.to_le_bytes());
        fixed.extend_from_slice(&row.shared_edge_mm.to_le_bytes());
        fixed.push(u8::from(row.corner_contact));
        fixed.extend_from_slice(&row.gap_mm.to_le_bytes());
        write_opt_angle("face_incidence", &mut fixed, row.bearing_ddeg)?;
        ed_col.push("face_incidence", row.edition.0.as_bytes())?;
    }
    finish_table("face_incidence", sorted.len(), &fixed, &[ed_col])
}

fn decode_face_incidence(bytes: &[u8]) -> Result<(Vec<FaceIncidence>, Option<Refusal>), Refusal> {
    let dt = parse_table("face_incidence", bytes, 36, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(FaceId, FaceId)> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let a = FaceId(r.read_u64().expect("fixed"));
        let b = FaceId(r.read_u64().expect("fixed"));
        if a >= b {
            return Err(ref130_encoding("face_incidence", "requires_a_lt_b"));
        }
        let shared_edge_mm = r.read_u64().expect("fixed");
        let corner_contact = read_bool("face_incidence", &mut r)?;
        let gap_mm = r.read_u64().expect("fixed");
        let bearing_ddeg = read_opt_angle("face_incidence", &mut r)?;
        let edition = RuleEditionId(read_utf8("face_incidence", var0)?.to_owned());
        if order_err.is_none() {
            order_err = check_strict_asc("face_incidence", &mut prev, (a, b));
        }
        out.push(FaceIncidence {
            a,
            b,
            shared_edge_mm,
            corner_contact,
            gap_mm,
            bearing_ddeg,
            edition,
        });
    }
    Ok((out, order_err))
}

fn encode_footprints(rows: &[FootprintRow]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.atoms);
    let mut fixed = Vec::with_capacity(sorted.len() * 73);
    let mut a_col = VarCol::new(sorted.len());
    let mut f_col = VarCol::new(sorted.len());
    let mut prev: Option<Digest32> = None;
    for row in &mut sorted {
        row.atom_keys.sort();
        if row.atom_keys.windows(2).any(|w| w[0] == w[1]) {
            return Err(ref130_key_order("footprints", "duplicate_atom_key"));
        }
        row.face_ids.sort();
        if row.face_ids.windows(2).any(|w| w[0] == w[1]) {
            return Err(ref130_key_order("footprints", "duplicate_face_id"));
        }
        let exp_atoms = footprint_atoms_digest(&row.atom_keys);
        if row.atoms != exp_atoms {
            return Err(ref130_encoding("footprints", "atoms_digest_mismatch"));
        }
        let exp_faces = footprint_faces_digest(&row.face_ids);
        let (gtag, faces, slack) = match row.granularity {
            FootprintGranularity::ExactFaces { faces } => (0u8, faces, 0u64),
            FootprintGranularity::ConservativeEnvelope {
                faces,
                area_slack_cm2,
            } => (1u8, faces, area_slack_cm2),
        };
        if faces != exp_faces {
            return Err(ref130_encoding("footprints", "faces_digest_mismatch"));
        }
        if let Some(err) = check_strict_asc("footprints", &mut prev, row.atoms) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.atoms.0);
        fixed.extend_from_slice(&faces.0);
        fixed.push(gtag);
        fixed.extend_from_slice(&slack.to_le_bytes());

        let mut abuf = Vec::with_capacity(row.atom_keys.len() * 14);
        for &(c, idx) in &row.atom_keys {
            abuf.extend_from_slice(&pack_atom_key(c, idx));
        }
        let mut fbuf = Vec::with_capacity(row.face_ids.len() * 8);
        for &fid in &row.face_ids {
            fbuf.extend_from_slice(&fid.0.to_le_bytes());
        }
        a_col.push("footprints", &abuf)?;
        f_col.push("footprints", &fbuf)?;
    }
    finish_table("footprints", sorted.len(), &fixed, &[a_col, f_col])
}

fn decode_footprints(bytes: &[u8]) -> Result<(Vec<FootprintRow>, Option<Refusal>), Refusal> {
    let dt = parse_table("footprints", bytes, 73, 2)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<Digest32> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let atoms = r.read_digest().expect("fixed");
        let faces = r.read_digest().expect("fixed");
        let gtag = r.read_u8().expect("fixed");
        let slack_bytes = r.take(8).expect("fixed");
        let granularity = match gtag {
            0 => {
                check_zero_pad("footprints", slack_bytes)?;
                FootprintGranularity::ExactFaces { faces }
            }
            1 => FootprintGranularity::ConservativeEnvelope {
                faces,
                area_slack_cm2: u64::from_le_bytes(slack_bytes.try_into().expect("8")),
            },
            _ => return Err(ref130_encoding("footprints", "invalid_granularity_tag")),
        };
        let abytes = dt.vars[0][i];
        if !abytes.len().is_multiple_of(14) {
            return Err(ref130_encoding("footprints", "bad_atom_keys_len"));
        }
        let mut atom_keys = Vec::with_capacity(abytes.len() / 14);
        for ch in abytes.as_chunks::<14>().0 {
            let k = unpack_atom_key(ch);
            if let Some(&pk) = atom_keys.last()
                && pk >= k
                && order_err.is_none()
            {
                order_err = Some(ref130_key_order("footprints", "atom_keys_unordered"));
            }
            atom_keys.push(k);
        }
        let fbytes = dt.vars[1][i];
        if !fbytes.len().is_multiple_of(8) {
            return Err(ref130_encoding("footprints", "bad_face_ids_len"));
        }
        let mut face_ids = Vec::with_capacity(fbytes.len() / 8);
        for &ch in fbytes.as_chunks::<8>().0 {
            let fid = FaceId(u64::from_le_bytes(ch));
            if let Some(&pf) = face_ids.last()
                && pf >= fid
                && order_err.is_none()
            {
                order_err = Some(ref130_key_order("footprints", "face_ids_unordered"));
            }
            face_ids.push(fid);
        }
        if footprint_atoms_digest(&atom_keys) != atoms {
            return Err(ref130_encoding("footprints", "atoms_digest_mismatch"));
        }
        if footprint_faces_digest(&face_ids) != faces {
            return Err(ref130_encoding("footprints", "faces_digest_mismatch"));
        }
        if order_err.is_none() {
            order_err = check_strict_asc("footprints", &mut prev, atoms);
        }
        out.push(FootprintRow {
            atoms,
            granularity,
            atom_keys,
            face_ids,
        });
    }
    Ok((out, order_err))
}

fn encode_fuel_connectivity(rows: &[FuelConnectivity]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.unit.cmp(&y.unit));
    let mut fixed = Vec::with_capacity(sorted.len() * 9);
    let mut u_col = VarCol::new(sorted.len());
    let mut prev: Option<&UnitRef> = None;
    for row in &sorted {
        if row.burnable_ppm > 1_000_000 {
            return Err(ref130_encoding("fuel_connectivity", "ppm_oob"));
        }
        if let Some(err) = check_strict_asc("fuel_connectivity", &mut prev, &row.unit) {
            return Err(err);
        }
        let (ut, uid) = unit_ref_parts(&row.unit);
        fixed.push(ut);
        fixed.extend_from_slice(&row.burnable_ppm.to_le_bytes());
        fixed.extend_from_slice(&row.component.to_le_bytes());
        u_col.push("fuel_connectivity", uid.as_bytes())?;
    }
    finish_table("fuel_connectivity", sorted.len(), &fixed, &[u_col])
}

fn decode_fuel_connectivity(
    bytes: &[u8],
) -> Result<(Vec<FuelConnectivity>, Option<Refusal>), Refusal> {
    let dt = parse_table("fuel_connectivity", bytes, 9, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitRef> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let ut = r.read_u8().expect("fixed");
        let burnable_ppm = r.read_u32().expect("fixed");
        if burnable_ppm > 1_000_000 {
            return Err(ref130_encoding("fuel_connectivity", "ppm_oob"));
        }
        let component = r.read_u32().expect("fixed");
        let unit = build_unit_ref("fuel_connectivity", ut, var0)?;
        if order_err.is_none() {
            order_err = check_strict_asc("fuel_connectivity", &mut prev, unit.clone());
        }
        out.push(FuelConnectivity {
            unit,
            burnable_ppm,
            component,
        });
    }
    Ok((out, order_err))
}

fn encode_harvest_units(rows: &[HarvestUnit]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.id);
    let mut fixed = Vec::with_capacity(sorted.len() * 47);
    let mut s_col = VarCol::new(sorted.len());
    let mut prev: Option<UnitId> = None;
    for row in &mut sorted {
        if let Some(err) = check_strict_asc("harvest_units", &mut prev, row.id) {
            return Err(err);
        }
        row.stands.sort();
        if row.stands.is_empty() || row.stands.windows(2).any(|w| w[0] == w[1]) {
            return Err(ref130_encoding("harvest_units", "invalid_stand_list"));
        }
        check_qty_basis("harvest_units", &row.area.area, UNIT_SQUARE_METRE, 4)?;
        check_qty_basis("harvest_units", &row.area.bound, UNIT_SQUARE_METRE, 4)?;
        if row.area.area.mantissa < 0 || row.area.bound.mantissa < 0 {
            return Err(ref130_encoding("harvest_units", "negative_area"));
        }
        let class_tag = area_class_to_tag(&row.area.class)?;
        fixed.extend_from_slice(&row.id.0.to_le_bytes());
        write_exact_qty(&mut fixed, &row.area.area);
        write_exact_qty(&mut fixed, &row.area.bound);
        fixed.push(class_tag);
        let strs: Vec<&str> = row.stands.iter().map(StandId::as_str).collect();
        s_col.push("harvest_units", &write_string_list("harvest_units", &strs)?)?;
    }
    finish_table("harvest_units", sorted.len(), &fixed, &[s_col])
}

fn decode_harvest_units(bytes: &[u8]) -> Result<(Vec<HarvestUnit>, Option<Refusal>), Refusal> {
    let dt = parse_table("harvest_units", bytes, 47, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitId> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let id = UnitId(r.read_u32().expect("fixed"));
        let area = read_exact_qty("harvest_units", &mut r)?;
        let bound = read_exact_qty("harvest_units", &mut r)?;
        check_qty_basis("harvest_units", &area, UNIT_SQUARE_METRE, 4)?;
        check_qty_basis("harvest_units", &bound, UNIT_SQUARE_METRE, 4)?;
        if area.mantissa < 0 || bound.mantissa < 0 {
            return Err(ref130_encoding("harvest_units", "negative_area"));
        }
        let class = tag_to_area_class("harvest_units", r.read_u8().expect("fixed"))?;
        let strs = read_string_list("harvest_units", var0)?;
        if strs.is_empty() {
            return Err(ref130_encoding("harvest_units", "empty_stand_list"));
        }
        let mut stands = Vec::with_capacity(strs.len());
        for s in strs {
            let sid = StandId::new(s)
                .map_err(|_| ref130_encoding("harvest_units", "invalid_stand_id"))?;
            if let Some(p) = stands.last()
                && p >= &sid
                && order_err.is_none()
            {
                order_err = Some(ref130_key_order("harvest_units", "stands_unordered"));
            }
            stands.push(sid);
        }
        if order_err.is_none() {
            order_err = check_strict_asc("harvest_units", &mut prev, id);
        }
        out.push(HarvestUnit {
            id,
            stands,
            area: AreaGis { area, bound, class },
        });
    }
    Ok((out, order_err))
}

fn encode_knownness(rows: &[Knownness]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.unit.cmp(&y.unit));
    let mut fixed = Vec::with_capacity(sorted.len() * 15);
    let mut u_col = VarCol::new(sorted.len());
    let mut prev: Option<&UnitRef> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("knownness", &mut prev, &row.unit) {
            return Err(err);
        }
        let (ut, uid) = unit_ref_parts(&row.unit);
        fixed.push(ut);
        write_known_unit(&mut fixed, &row.terrain);
        write_known_unit(&mut fixed, &row.openings);
        write_known_unit(&mut fixed, &row.topology);
        fixed.extend_from_slice(&row.openings_known_from.as_micros().to_le_bytes());
        u_col.push("knownness", uid.as_bytes())?;
    }
    finish_table("knownness", sorted.len(), &fixed, &[u_col])
}

fn decode_knownness(bytes: &[u8]) -> Result<(Vec<Knownness>, Option<Refusal>), Refusal> {
    let dt = parse_table("knownness", bytes, 15, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitRef> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let ut = r.read_u8().expect("fixed");
        let unit = build_unit_ref("knownness", ut, var0)?;
        let terrain = read_known_unit("knownness", &mut r)?;
        let openings = read_known_unit("knownness", &mut r)?;
        let topology = read_known_unit("knownness", &mut r)?;
        let openings_known_from = ForestTime::from_micros(r.read_i64().expect("fixed"));
        if order_err.is_none() {
            order_err = check_strict_asc("knownness", &mut prev, unit.clone());
        }
        out.push(Knownness {
            unit,
            terrain,
            openings,
            topology,
            openings_known_from,
        });
    }
    Ok((out, order_err))
}

fn encode_market_attach(rows: &[MarketAttach]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.node.cmp(&y.node));
    let mut fixed = Vec::with_capacity(sorted.len());
    let mut m_col = VarCol::new(sorted.len());
    let mut n_col = VarCol::new(sorted.len());
    let mut prev: Option<&MarketNodeId> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("market_attach", &mut prev, &row.node) {
            return Err(err);
        }
        fixed.push(0);
        m_col.push("market_attach", row.node.as_str().as_bytes())?;
        n_col.push("market_attach", row.at.as_str().as_bytes())?;
    }
    finish_table("market_attach", sorted.len(), &fixed, &[m_col, n_col])
}

fn decode_market_attach(bytes: &[u8]) -> Result<(Vec<MarketAttach>, Option<Refusal>), Refusal> {
    let dt = parse_table("market_attach", bytes, 1, 2)?;
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<MarketNodeId> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        if dt.fixed[i] != 0 {
            return Err(ref130_encoding("market_attach", "nonzero_pad"));
        }
        let node = MarketNodeId::new(read_utf8("market_attach", dt.vars[0][i])?)
            .map_err(|_| ref130_encoding("market_attach", "invalid_market_id"))?;
        let at = NodeId::new(read_utf8("market_attach", dt.vars[1][i])?)
            .map_err(|_| ref130_encoding("market_attach", "invalid_node_id"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("market_attach", &mut prev, node.clone());
        }
        out.push(MarketAttach { node, at });
    }
    Ok((out, order_err))
}

fn encode_network_edges(rows: &[NetworkEdge]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.id.cmp(&y.id));
    let mut fixed = Vec::with_capacity(sorted.len() * 18);
    let mut id_col = VarCol::new(sorted.len());
    let mut f_col = VarCol::new(sorted.len());
    let mut t_col = VarCol::new(sorted.len());
    let mut prev: Option<&EdgeId> = None;
    for row in &sorted {
        if row.length_mm == 0 || !row.season.is_valid() {
            return Err(ref130_encoding("network_edges", "invalid_edge_field"));
        }
        if let Some(err) = check_strict_asc("network_edges", &mut prev, &row.id) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.length_mm.to_le_bytes());
        write_distance_basis(&mut fixed, row.distance_basis);
        fixed.push(road_class_to_u8(row.class));
        fixed.extend_from_slice(&row.grade_permille.to_le_bytes());
        fixed.extend_from_slice(&row.season.0.to_le_bytes());
        id_col.push("network_edges", row.id.as_str().as_bytes())?;
        f_col.push("network_edges", row.from.as_str().as_bytes())?;
        t_col.push("network_edges", row.to.as_str().as_bytes())?;
    }
    finish_table("network_edges", sorted.len(), &fixed, &[id_col, f_col, t_col])
}

fn decode_network_edges(bytes: &[u8]) -> Result<(Vec<NetworkEdge>, Option<Refusal>), Refusal> {
    let dt = parse_table("network_edges", bytes, 18, 3)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<EdgeId> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let length_mm = r.read_u64().expect("fixed");
        if length_mm == 0 {
            return Err(ref130_encoding("network_edges", "zero_length"));
        }
        let distance_basis = read_distance_basis("network_edges", &mut r)?;
        let class = u8_to_road_class("network_edges", r.read_u8().expect("fixed"))?;
        let grade_permille = r.read_i16().expect("fixed");
        let season = SeasonMask(r.read_u16().expect("fixed"));
        if !season.is_valid() {
            return Err(ref130_encoding("network_edges", "invalid_season_mask"));
        }
        let id = EdgeId::new(read_utf8("network_edges", dt.vars[0][i])?)
            .map_err(|_| ref130_encoding("network_edges", "invalid_edge_id"))?;
        let from = NodeId::new(read_utf8("network_edges", dt.vars[1][i])?)
            .map_err(|_| ref130_encoding("network_edges", "invalid_node_id"))?;
        let to = NodeId::new(read_utf8("network_edges", dt.vars[2][i])?)
            .map_err(|_| ref130_encoding("network_edges", "invalid_node_id"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("network_edges", &mut prev, id.clone());
        }
        out.push(NetworkEdge {
            id,
            from,
            to,
            length_mm,
            distance_basis,
            class,
            grade_permille,
            season,
        });
    }
    Ok((out, order_err))
}

fn encode_node_cell(rows: &[NodeCell]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.node.cmp(&y.node));
    let mut fixed = Vec::with_capacity(sorted.len() * 12);
    let mut n_col = VarCol::new(sorted.len());
    let mut prev: Option<&NodeId> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("node_cell", &mut prev, &row.node) {
            return Err(err);
        }
        write_cell(&mut fixed, row.cell);
        n_col.push("node_cell", row.node.as_str().as_bytes())?;
    }
    finish_table("node_cell", sorted.len(), &fixed, &[n_col])
}

fn decode_node_cell(bytes: &[u8]) -> Result<(Vec<NodeCell>, Option<Refusal>), Refusal> {
    let dt = parse_table("node_cell", bytes, 12, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<NodeId> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let cell = read_cell("node_cell", &mut r)?;
        let node = NodeId::new(read_utf8("node_cell", var0)?)
            .map_err(|_| ref130_encoding("node_cell", "invalid_node_id"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("node_cell", &mut prev, node.clone());
        }
        out.push(NodeCell { node, cell });
    }
    Ok((out, order_err))
}

fn encode_openings(rows: &[OpeningRecord]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| {
        (&x.unit, x.footprint.atoms, x.evidence.digest).cmp(&(
            &y.unit,
            y.footprint.atoms,
            y.evidence.digest,
        ))
    });
    let mut fixed = Vec::with_capacity(sorted.len() * 79);
    let mut u_col = VarCol::new(sorted.len());
    let mut ag_col = VarCol::new(sorted.len());
    let mut prev: Option<(&UnitRef, Digest32, Digest32)> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc(
            "openings",
            &mut prev,
            (&row.unit, row.footprint.atoms, row.evidence.digest),
        ) {
            return Err(err);
        }
        let (ut, uid) = unit_ref_parts(&row.unit);
        fixed.push(ut);
        // B3D-WP-04-24: stored FootprintRef omits landbase; only 32 B atoms digest is written.
        fixed.extend_from_slice(&row.footprint.atoms.0);
        write_known_time(&mut fixed, &row.opened_at);
        write_opening_kind("openings", &mut fixed, &mut ag_col, &row.kind)?;
        fixed.extend_from_slice(&row.evidence.digest.0);
        u_col.push("openings", uid.as_bytes())?;
    }
    finish_table("openings", sorted.len(), &fixed, &[u_col, ag_col])
}

fn decode_openings(
    bytes: &[u8],
    fp_map: &BTreeMap<Digest32, FootprintGranularity>,
) -> Result<(Vec<OpeningRecord>, Option<Refusal>), Refusal> {
    let dt = parse_table("openings", bytes, 79, 2)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(UnitRef, Digest32, Digest32)> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let ut = r.read_u8().expect("fixed");
        let unit = build_unit_ref("openings", ut, dt.vars[0][i])?;
        let atoms = r.read_digest().expect("fixed");
        let opened_at = read_known_time("openings", &mut r)?;
        let kind = read_opening_kind("openings", &mut r, dt.vars[1][i])?;
        let evidence = EvidenceRef {
            digest: r.read_digest().expect("fixed"),
        };
        let granularity = *fp_map
            .get(&atoms)
            .ok_or_else(|| ref130_encoding("openings", "missing_footprint_row"))?;
        if order_err.is_none() {
            order_err = check_strict_asc(
                "openings",
                &mut prev,
                (unit.clone(), atoms, evidence.digest),
            );
        }
        out.push(OpeningRecord {
            unit,
            footprint: FootprintRef {
                landbase: LandbaseId(Digest32([0; 32])),
                atoms,
                granularity,
            },
            opened_at,
            kind,
            evidence,
        });
    }
    Ok((out, order_err))
}

fn encode_receipts(rows: &[StageReceipt]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.stage);
    let mut fixed = Vec::with_capacity(sorted.len() * 17);
    let mut name_col = VarCol::new(sorted.len());
    let mut in_col = VarCol::new(sorted.len());
    let mut out_col = VarCol::new(sorted.len());
    let mut cnt_col = VarCol::new(sorted.len());
    let mut prev: Option<u8> = None;
    for row in &mut sorted {
        if !(1..=10).contains(&row.stage) {
            return Err(ref130_encoding("receipts", "invalid_stage"));
        }
        if !RECEIPT_STAGE_NAMES.contains(&row.name.as_str()) {
            return Err(ref130_encoding("receipts", "invalid_stage_name"));
        }
        if let Some(err) = check_strict_asc("receipts", &mut prev, row.stage) {
            return Err(err);
        }
        row.inputs.sort();
        row.outputs.sort_by(|a, b| a.0.cmp(&b.0));
        if row.outputs.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err(ref130_key_order("receipts", "duplicate_output_key"));
        }
        row.counts.sort_by(|a, b| a.0.cmp(&b.0));
        if row.counts.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err(ref130_key_order("receipts", "duplicate_count_key"));
        }
        fixed.push(row.stage);
        for &tol in &row.tolerances {
            fixed.extend_from_slice(&tol.to_le_bytes());
        }
        name_col.push("receipts", row.name.as_bytes())?;
        let mut ibuf = Vec::with_capacity(row.inputs.len() * 32);
        for d in &row.inputs {
            ibuf.extend_from_slice(&d.0);
        }
        in_col.push("receipts", &ibuf)?;
        let mut obuf = Vec::new();
        for (k, d) in &row.outputs {
            let kl = u16::try_from(k.len()).map_err(|_| ref130_encoding("receipts", "key_len"))?;
            obuf.extend_from_slice(&kl.to_le_bytes());
            obuf.extend_from_slice(k.as_bytes());
            obuf.extend_from_slice(&d.0);
        }
        out_col.push("receipts", &obuf)?;
        let mut cbuf = Vec::new();
        for (k, v) in &row.counts {
            let kl = u16::try_from(k.len()).map_err(|_| ref130_encoding("receipts", "key_len"))?;
            cbuf.extend_from_slice(&kl.to_le_bytes());
            cbuf.extend_from_slice(k.as_bytes());
            cbuf.extend_from_slice(&v.to_le_bytes());
        }
        cnt_col.push("receipts", &cbuf)?;
    }
    finish_table(
        "receipts",
        sorted.len(),
        &fixed,
        &[name_col, in_col, out_col, cnt_col],
    )
}

fn decode_receipts(bytes: &[u8]) -> Result<(Vec<StageReceipt>, Option<Refusal>), Refusal> {
    let dt = parse_table("receipts", bytes, 17, 4)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<u8> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let stage = r.read_u8().expect("fixed");
        if !(1..=10).contains(&stage) {
            return Err(ref130_encoding("receipts", "invalid_stage"));
        }
        let tolerances = [
            r.read_u32().expect("fixed"),
            r.read_u32().expect("fixed"),
            r.read_u32().expect("fixed"),
            r.read_u32().expect("fixed"),
        ];
        let name = read_utf8("receipts", dt.vars[0][i])?.to_owned();
        if !RECEIPT_STAGE_NAMES.contains(&name.as_str()) {
            return Err(ref130_encoding("receipts", "invalid_stage_name"));
        }
        let ibytes = dt.vars[1][i];
        if !ibytes.len().is_multiple_of(32) {
            return Err(ref130_encoding("receipts", "bad_inputs_len"));
        }
        let mut inputs = Vec::with_capacity(ibytes.len() / 32);
        for &ch in ibytes.as_chunks::<32>().0 {
            let d = Digest32(ch);
            if let Some(&p) = inputs.last()
                && p > d
                && order_err.is_none()
            {
                order_err = Some(ref130_key_order("receipts", "inputs_unordered"));
            }
            inputs.push(d);
        }
        let mut or = Reader::new(dt.vars[2][i]);
        let mut outputs = Vec::new();
        while !or.is_empty() {
            let kl = or
                .read_u16()
                .ok_or_else(|| ref130_encoding("receipts", "truncated_output"))?
                as usize;
            let kb = or
                .take(kl)
                .ok_or_else(|| ref130_encoding("receipts", "truncated_output"))?;
            let k = read_utf8("receipts", kb)?.to_owned();
            let d = or
                .read_digest()
                .ok_or_else(|| ref130_encoding("receipts", "truncated_output"))?;
            if let Some((pk, _)) = outputs.last()
                && pk >= &k
                && order_err.is_none()
            {
                order_err = Some(ref130_key_order("receipts", "outputs_unordered"));
            }
            outputs.push((k, d));
        }
        let mut cr = Reader::new(dt.vars[3][i]);
        let mut counts = Vec::new();
        while !cr.is_empty() {
            let kl = cr
                .read_u16()
                .ok_or_else(|| ref130_encoding("receipts", "truncated_count"))?
                as usize;
            let kb = cr
                .take(kl)
                .ok_or_else(|| ref130_encoding("receipts", "truncated_count"))?;
            let k = read_utf8("receipts", kb)?.to_owned();
            let v = cr
                .read_u64()
                .ok_or_else(|| ref130_encoding("receipts", "truncated_count"))?;
            if let Some((pk, _)) = counts.last()
                && pk >= &k
                && order_err.is_none()
            {
                order_err = Some(ref130_key_order("receipts", "counts_unordered"));
            }
            counts.push((k, v));
        }
        if order_err.is_none() {
            order_err = check_strict_asc("receipts", &mut prev, stage);
        }
        out.push(StageReceipt {
            stage,
            name,
            inputs,
            outputs,
            counts,
            tolerances,
        });
    }
    Ok((out, order_err))
}

fn encode_route_gaps(rows: &[RouteGap]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| (x.unit, &x.node, x.season.0).cmp(&(y.unit, &y.node, y.season.0)));
    let mut fixed = Vec::with_capacity(sorted.len() * 7);
    let mut n_col = VarCol::new(sorted.len());
    let mut prev: Option<(UnitId, &MarketNodeId, u16)> = None;
    for row in &sorted {
        if !row.season.is_valid() {
            return Err(ref130_encoding("route_gaps", "invalid_season_mask"));
        }
        if let Some(err) =
            check_strict_asc("route_gaps", &mut prev, (row.unit, &row.node, row.season.0))
        {
            return Err(err);
        }
        fixed.extend_from_slice(&row.unit.0.to_le_bytes());
        fixed.extend_from_slice(&row.season.0.to_le_bytes());
        fixed.push(match row.reason {
            RouteGapReason::Closed => 0,
            RouteGapReason::Unattached => 1,
            RouteGapReason::NoPath => 2,
            RouteGapReason::MixedBasis => 3,
        });
        n_col.push("route_gaps", row.node.as_str().as_bytes())?;
    }
    finish_table("route_gaps", sorted.len(), &fixed, &[n_col])
}

fn decode_route_gaps(bytes: &[u8]) -> Result<(Vec<RouteGap>, Option<Refusal>), Refusal> {
    let dt = parse_table("route_gaps", bytes, 7, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(UnitId, MarketNodeId, u16)> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let unit = UnitId(r.read_u32().expect("fixed"));
        let season = SeasonMask(r.read_u16().expect("fixed"));
        if !season.is_valid() {
            return Err(ref130_encoding("route_gaps", "invalid_season_mask"));
        }
        let reason = match r.read_u8().expect("fixed") {
            0 => RouteGapReason::Closed,
            1 => RouteGapReason::Unattached,
            2 => RouteGapReason::NoPath,
            3 => RouteGapReason::MixedBasis,
            _ => return Err(ref130_encoding("route_gaps", "invalid_reason_tag")),
        };
        let node = MarketNodeId::new(read_utf8("route_gaps", var0)?)
            .map_err(|_| ref130_encoding("route_gaps", "invalid_market_id"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("route_gaps", &mut prev, (unit, node.clone(), season.0));
        }
        out.push(RouteGap {
            unit,
            node,
            season,
            reason,
        });
    }
    Ok((out, order_err))
}

fn encode_route_provenance(rows: &[RouteProvenanceRow]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.id);
    let mut fixed = Vec::with_capacity(sorted.len() * 73);
    let mut e_col = VarCol::new(sorted.len());
    let mut prev: Option<ProvenanceRef> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("route_provenance", &mut prev, row.id) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.id.0.0);
        write_evidence_class(&mut fixed, &row.provenance.evidence);
        fixed.extend_from_slice(&row.provenance.off_property_mm.to_le_bytes());
        let strs: Vec<&str> = row.provenance.edges.iter().map(EdgeId::as_str).collect();
        e_col.push(
            "route_provenance",
            &write_string_list("route_provenance", &strs)?,
        )?;
    }
    finish_table("route_provenance", sorted.len(), &fixed, &[e_col])
}

fn decode_route_provenance(
    bytes: &[u8],
) -> Result<(Vec<RouteProvenanceRow>, Option<Refusal>), Refusal> {
    let dt = parse_table("route_provenance", bytes, 73, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<ProvenanceRef> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let id = ProvenanceRef(r.read_digest().expect("fixed"));
        let evidence = read_evidence_class("route_provenance", &mut r)?;
        let off_property_mm = r.read_u64().expect("fixed");
        let strs = read_string_list("route_provenance", var0)?;
        let mut edges = Vec::with_capacity(strs.len());
        for s in strs {
            edges.push(
                EdgeId::new(s)
                    .map_err(|_| ref130_encoding("route_provenance", "invalid_edge_id"))?,
            );
        }
        if order_err.is_none() {
            order_err = check_strict_asc("route_provenance", &mut prev, id);
        }
        out.push(RouteProvenanceRow {
            id,
            provenance: RouteProvenance {
                edges,
                evidence,
                off_property_mm,
            },
        });
    }
    Ok((out, order_err))
}

fn encode_routes(rows: &[RouteClaim]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| (x.from, &x.to, x.season.0).cmp(&(y.from, &y.to, y.season.0)));
    let mut fixed = Vec::with_capacity(sorted.len() * 64);
    let mut to_col = VarCol::new(sorted.len());
    let mut mix_col = VarCol::new(sorted.len());
    let mut prev: Option<(UnitId, &MarketNodeId, u16)> = None;
    for row in &sorted {
        row.validate_units()
            .map_err(|_| ref130_encoding("routes", "invalid_qty_basis"))?;
        if !row.season.is_valid() {
            return Err(ref130_encoding("routes", "invalid_season_mask"));
        }
        if let Some(err) = check_strict_asc("routes", &mut prev, (row.from, &row.to, row.season.0))
        {
            return Err(err);
        }
        fixed.extend_from_slice(&row.from.0.to_le_bytes());
        write_exact_qty(&mut fixed, &row.distance);
        write_distance_basis(&mut fixed, row.distance_basis);
        fixed.extend_from_slice(&row.season.0.to_le_bytes());
        fixed.extend_from_slice(&row.provenance.0.0);
        to_col.push("routes", row.to.as_str().as_bytes())?;
        let mut mbuf = Vec::with_capacity(row.class_mix.len() * 22);
        for (c, q) in &row.class_mix {
            mbuf.push(road_class_to_u8(*c));
            write_exact_qty(&mut mbuf, q);
        }
        mix_col.push("routes", &mbuf)?;
    }
    finish_table("routes", sorted.len(), &fixed, &[to_col, mix_col])
}

fn decode_routes(bytes: &[u8]) -> Result<(Vec<RouteClaim>, Option<Refusal>), Refusal> {
    let dt = parse_table("routes", bytes, 64, 2)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<(UnitId, MarketNodeId, u16)> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let from = UnitId(r.read_u32().expect("fixed"));
        let distance = read_exact_qty("routes", &mut r)?;
        check_qty_basis("routes", &distance, UNIT_METRE, 3)?;
        let distance_basis = read_distance_basis("routes", &mut r)?;
        let season = SeasonMask(r.read_u16().expect("fixed"));
        if !season.is_valid() {
            return Err(ref130_encoding("routes", "invalid_season_mask"));
        }
        let provenance = ProvenanceRef(r.read_digest().expect("fixed"));
        let to = MarketNodeId::new(read_utf8("routes", dt.vars[0][i])?)
            .map_err(|_| ref130_encoding("routes", "invalid_market_id"))?;
        let mbytes = dt.vars[1][i];
        if !mbytes.len().is_multiple_of(22) {
            return Err(ref130_encoding("routes", "bad_class_mix_len"));
        }
        let mut mr = Reader::new(mbytes);
        let mut class_mix = Vec::with_capacity(mbytes.len() / 22);
        while !mr.is_empty() {
            let c = u8_to_road_class("routes", mr.read_u8().expect("22"))?;
            let q = read_exact_qty("routes", &mut mr)?;
            check_qty_basis("routes", &q, UNIT_METRE, 3)?;
            class_mix.push((c, q));
        }
        if order_err.is_none() {
            order_err = check_strict_asc("routes", &mut prev, (from, to.clone(), season.0));
        }
        out.push(RouteClaim {
            from,
            to,
            distance,
            distance_basis,
            class_mix,
            season,
            provenance,
        });
    }
    Ok((out, order_err))
}

fn encode_stand_site(rows: &[StandSite]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.stand.cmp(&y.stand));
    let mut fixed = Vec::with_capacity(sorted.len() * 15);
    let mut s_col = VarCol::new(sorted.len());
    let mut e_col = VarCol::new(sorted.len());
    let mut prev: Option<&StandId> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("stand_site", &mut prev, &row.stand) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.slope_permille.to_le_bytes());
        fixed.extend_from_slice(&row.slope_cos_aspect_permille.to_le_bytes());
        fixed.extend_from_slice(&row.slope_sin_aspect_permille.to_le_bytes());
        write_opt_angle("stand_site", &mut fixed, row.aspect_ddeg)?;
        match &row.eco_unit {
            Known::Is(code) => {
                if code.0.is_empty() {
                    return Err(ref130_encoding("stand_site", "empty_eco_unit"));
                }
                write_known_unit(&mut fixed, &Known::Is(()));
                e_col.push("stand_site", code.0.as_bytes())?;
            }
            Known::Unknown(w) => {
                write_known_unit(&mut fixed, &Known::Unknown(*w));
                e_col.push("stand_site", &[])?;
            }
        }
        fixed.extend_from_slice(&row.elev_dm.to_le_bytes());
        s_col.push("stand_site", row.stand.as_str().as_bytes())?;
    }
    finish_table("stand_site", sorted.len(), &fixed, &[s_col, e_col])
}

fn decode_stand_site(bytes: &[u8]) -> Result<(Vec<StandSite>, Option<Refusal>), Refusal> {
    let dt = parse_table("stand_site", bytes, 15, 2)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<StandId> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let slope_permille = r.read_u16().expect("fixed");
        let slope_cos_aspect_permille = r.read_i16().expect("fixed");
        let slope_sin_aspect_permille = r.read_i16().expect("fixed");
        let aspect_ddeg = read_opt_angle("stand_site", &mut r)?;
        let eco_known = read_known_unit("stand_site", &mut r)?;
        let eco_raw = dt.vars[1][i];
        let eco_unit = match eco_known {
            Known::Is(()) => {
                if eco_raw.is_empty() {
                    return Err(ref130_encoding("stand_site", "empty_eco_unit"));
                }
                Known::Is(EcoUnitCode(read_utf8("stand_site", eco_raw)?.to_owned()))
            }
            Known::Unknown(w) => {
                if !eco_raw.is_empty() {
                    return Err(ref130_encoding("stand_site", "unexpected_eco_unit"));
                }
                Known::Unknown(w)
            }
        };
        let elev_dm = r.read_i32().expect("fixed");
        let stand = StandId::new(read_utf8("stand_site", dt.vars[0][i])?)
            .map_err(|_| ref130_encoding("stand_site", "invalid_stand_id"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("stand_site", &mut prev, stand.clone());
        }
        out.push(StandSite {
            stand,
            slope_permille,
            slope_cos_aspect_permille,
            slope_sin_aspect_permille,
            aspect_ddeg,
            eco_unit,
            elev_dm,
        });
    }
    Ok((out, order_err))
}

fn encode_tile_sums(rows: &[TileSumRow]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.tile);
    let mut fixed = Vec::with_capacity(sorted.len() * 16);
    let mut prev: Option<TileId> = None;
    for row in &sorted {
        if !(-32767..=32767).contains(&row.tile.y) || !(-32767..=32767).contains(&row.tile.x) {
            return Err(ref130_encoding("tile_sums", "tile_out_of_range"));
        }
        if let Some(err) = check_strict_asc("tile_sums", &mut prev, row.tile) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.tile.y.to_le_bytes());
        fixed.extend_from_slice(&row.tile.x.to_le_bytes());
        fixed.extend_from_slice(&row.area_cm2.to_le_bytes());
    }
    finish_table("tile_sums", sorted.len(), &fixed, &[])
}

fn decode_tile_sums(bytes: &[u8]) -> Result<(Vec<TileSumRow>, Option<Refusal>), Refusal> {
    let dt = parse_table("tile_sums", bytes, 16, 0)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<TileId> = None;
    let mut order_err = None;
    for _ in 0..dt.row_count {
        let tile = TileId {
            y: r.read_i32().expect("fixed"),
            x: r.read_i32().expect("fixed"),
        };
        if !(-32767..=32767).contains(&tile.y) || !(-32767..=32767).contains(&tile.x) {
            return Err(ref130_encoding("tile_sums", "tile_out_of_range"));
        }
        let area_cm2 = r.read_u64().expect("fixed");
        if order_err.is_none() {
            order_err = check_strict_asc("tile_sums", &mut prev, tile);
        }
        out.push(TileSumRow { tile, area_cm2 });
    }
    Ok((out, order_err))
}

fn encode_transforms(rows: &[TransformReceipt]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.source);
    let mut fixed = Vec::with_capacity(sorted.len() * 129);
    let mut from_col = VarCol::new(sorted.len());
    let mut to_col = VarCol::new(sorted.len());
    let mut steps_col = VarCol::new(sorted.len());
    let mut prev: Option<SourceRef> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("transforms", &mut prev, row.source) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.source.0.0);
        fixed.extend_from_slice(&row.from_def.0);
        fixed.extend_from_slice(&row.to_def.0);
        fixed.push(u8::from(row.axis_swap));
        fixed.extend_from_slice(&row.registry.0);
        from_col.push("transforms", row.from.0.as_bytes())?;
        to_col.push("transforms", row.to.0.as_bytes())?;
        let mut sbuf = Vec::new();
        for step in &row.steps {
            let ol = u16::try_from(step.operation.len())
                .map_err(|_| ref130_encoding("transforms", "op_len"))?;
            sbuf.extend_from_slice(&ol.to_le_bytes());
            sbuf.extend_from_slice(step.operation.as_bytes());
            sbuf.push(match step.direction {
                Direction::Forward => 0,
                Direction::Inverse => 1,
            });
            match step.accuracy_mm {
                None => {
                    sbuf.push(0);
                    sbuf.extend_from_slice(&[0u8; 8]);
                }
                Some(v) => {
                    sbuf.push(1);
                    sbuf.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        steps_col.push("transforms", &sbuf)?;
    }
    finish_table(
        "transforms",
        sorted.len(),
        &fixed,
        &[from_col, to_col, steps_col],
    )
}

fn decode_transforms(bytes: &[u8]) -> Result<(Vec<TransformReceipt>, Option<Refusal>), Refusal> {
    let dt = parse_table("transforms", bytes, 129, 3)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<SourceRef> = None;
    let mut order_err = None;
    for i in 0..dt.row_count {
        let source = SourceRef(r.read_digest().expect("fixed"));
        let from_def = r.read_digest().expect("fixed");
        let to_def = r.read_digest().expect("fixed");
        let axis_swap = read_bool("transforms", &mut r)?;
        let registry = r.read_digest().expect("fixed");
        let from = CrsCode(read_utf8("transforms", dt.vars[0][i])?.to_owned());
        let to = CrsCode(read_utf8("transforms", dt.vars[1][i])?.to_owned());
        let mut sr = Reader::new(dt.vars[2][i]);
        let mut steps = Vec::new();
        while !sr.is_empty() {
            let ol = sr
                .read_u16()
                .ok_or_else(|| ref130_encoding("transforms", "truncated_step"))?
                as usize;
            let ob = sr
                .take(ol)
                .ok_or_else(|| ref130_encoding("transforms", "truncated_step"))?;
            let operation = read_utf8("transforms", ob)?.to_owned();
            let direction = match sr
                .read_u8()
                .ok_or_else(|| ref130_encoding("transforms", "truncated_step"))?
            {
                0 => Direction::Forward,
                1 => Direction::Inverse,
                _ => return Err(ref130_encoding("transforms", "invalid_direction")),
            };
            let atag = sr
                .read_u8()
                .ok_or_else(|| ref130_encoding("transforms", "truncated_step"))?;
            let abody = sr
                .take(8)
                .ok_or_else(|| ref130_encoding("transforms", "truncated_step"))?;
            let accuracy_mm = match atag {
                0 => {
                    check_zero_pad("transforms", abody)?;
                    None
                }
                1 => Some(u64::from_le_bytes(abody.try_into().expect("8"))),
                _ => return Err(ref130_encoding("transforms", "invalid_option_tag")),
            };
            steps.push(TransformStep {
                operation,
                direction,
                accuracy_mm,
            });
        }
        if order_err.is_none() {
            order_err = check_strict_asc("transforms", &mut prev, source);
        }
        out.push(TransformReceipt {
            source,
            from,
            to,
            from_def,
            to_def,
            axis_swap,
            steps,
            registry,
        });
    }
    Ok((out, order_err))
}

fn encode_unit_access(rows: &[UnitAccess]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.unit);
    let mut fixed = Vec::with_capacity(sorted.len() * 4);
    let mut n_col = VarCol::new(sorted.len());
    let mut prev: Option<UnitId> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("unit_access", &mut prev, row.unit) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.unit.0.to_le_bytes());
        n_col.push("unit_access", row.node.as_str().as_bytes())?;
    }
    finish_table("unit_access", sorted.len(), &fixed, &[n_col])
}

fn decode_unit_access(bytes: &[u8]) -> Result<(Vec<UnitAccess>, Option<Refusal>), Refusal> {
    let dt = parse_table("unit_access", bytes, 4, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitId> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let unit = UnitId(r.read_u32().expect("fixed"));
        let node = NodeId::new(read_utf8("unit_access", var0)?)
            .map_err(|_| ref130_encoding("unit_access", "invalid_node_id"))?;
        if order_err.is_none() {
            order_err = check_strict_asc("unit_access", &mut prev, unit);
        }
        out.push(UnitAccess { unit, node });
    }
    Ok((out, order_err))
}

fn encode_unit_formation(rows: &[UnitFormation]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.unit);
    let mut fixed = Vec::with_capacity(sorted.len() * 37);
    let mut prev: Option<UnitId> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("unit_formation", &mut prev, row.unit) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.unit.0.to_le_bytes());
        match row.source {
            Formation::SingleStand => {
                fixed.push(0);
                fixed.extend_from_slice(&[0u8; 32]);
            }
            Formation::OwnerLayer { source } => {
                fixed.push(1);
                fixed.extend_from_slice(&source.0.0);
            }
            Formation::MergeStands { amendment } => {
                fixed.push(2);
                fixed.extend_from_slice(&amendment.0);
            }
        }
    }
    finish_table("unit_formation", sorted.len(), &fixed, &[])
}

fn decode_unit_formation(bytes: &[u8]) -> Result<(Vec<UnitFormation>, Option<Refusal>), Refusal> {
    let dt = parse_table("unit_formation", bytes, 37, 0)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitId> = None;
    let mut order_err = None;
    for _ in 0..dt.row_count {
        let unit = UnitId(r.read_u32().expect("fixed"));
        let tag = r.read_u8().expect("fixed");
        let body = r.take(32).expect("fixed");
        let source = match tag {
            0 => {
                check_zero_pad("unit_formation", body)?;
                Formation::SingleStand
            }
            1 => Formation::OwnerLayer {
                source: SourceRef(Digest32(body.try_into().expect("32"))),
            },
            2 => Formation::MergeStands {
                amendment: Digest32(body.try_into().expect("32")),
            },
            _ => return Err(ref130_encoding("unit_formation", "invalid_formation_tag")),
        };
        if order_err.is_none() {
            order_err = check_strict_asc("unit_formation", &mut prev, unit);
        }
        out.push(UnitFormation { unit, source });
    }
    Ok((out, order_err))
}

fn encode_unit_shape(rows: &[UnitShape]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|r| r.unit);
    let mut fixed = Vec::with_capacity(sorted.len() * 13);
    let mut prev: Option<UnitId> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("unit_shape", &mut prev, row.unit) {
            return Err(err);
        }
        fixed.extend_from_slice(&row.unit.0.to_le_bytes());
        fixed.extend_from_slice(&row.perimeter_mm.to_le_bytes());
        fixed.push(u8::from(row.fragmented));
    }
    finish_table("unit_shape", sorted.len(), &fixed, &[])
}

fn decode_unit_shape(bytes: &[u8]) -> Result<(Vec<UnitShape>, Option<Refusal>), Refusal> {
    let dt = parse_table("unit_shape", bytes, 13, 0)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitId> = None;
    let mut order_err = None;
    for _ in 0..dt.row_count {
        let unit = UnitId(r.read_u32().expect("fixed"));
        let perimeter_mm = r.read_u64().expect("fixed");
        let fragmented = read_bool("unit_shape", &mut r)?;
        if order_err.is_none() {
            order_err = check_strict_asc("unit_shape", &mut prev, unit);
        }
        out.push(UnitShape {
            unit,
            perimeter_mm,
            fragmented,
        });
    }
    Ok((out, order_err))
}

fn encode_unit_terrain(rows: &[UnitTerrain]) -> Result<Vec<u8>, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|x, y| x.unit.cmp(&y.unit));
    let mut fixed = Vec::with_capacity(sorted.len() * 9);
    let mut u_col = VarCol::new(sorted.len());
    let mut prev: Option<&UnitRef> = None;
    for row in &sorted {
        if let Some(err) = check_strict_asc("unit_terrain", &mut prev, &row.unit) {
            return Err(err);
        }
        let (ut, uid) = unit_ref_parts(&row.unit);
        fixed.push(ut);
        fixed.extend_from_slice(&row.slope_p50_permille.to_le_bytes());
        fixed.extend_from_slice(&row.slope_p90_permille.to_le_bytes());
        fixed.push(match row.class {
            TerrainClass::Ground => 0,
            TerrainClass::GroundSteep => 1,
            TerrainClass::CableCandidate => 2,
            TerrainClass::Unknown => 3,
        });
        write_terrain_source(&mut fixed, row.source);
        u_col.push("unit_terrain", uid.as_bytes())?;
    }
    finish_table("unit_terrain", sorted.len(), &fixed, &[u_col])
}

fn decode_unit_terrain(bytes: &[u8]) -> Result<(Vec<UnitTerrain>, Option<Refusal>), Refusal> {
    let dt = parse_table("unit_terrain", bytes, 9, 1)?;
    let mut r = Reader::new(dt.fixed);
    let mut out = Vec::with_capacity(dt.row_count);
    let mut prev: Option<UnitRef> = None;
    let mut order_err = None;
    for &var0 in &dt.vars[0] {
        let ut = r.read_u8().expect("fixed");
        let unit = build_unit_ref("unit_terrain", ut, var0)?;
        let slope_p50_permille = r.read_u16().expect("fixed");
        let slope_p90_permille = r.read_u16().expect("fixed");
        let class = match r.read_u8().expect("fixed") {
            0 => TerrainClass::Ground,
            1 => TerrainClass::GroundSteep,
            2 => TerrainClass::CableCandidate,
            3 => TerrainClass::Unknown,
            _ => return Err(ref130_encoding("unit_terrain", "invalid_terrain_class_tag")),
        };
        let source = read_terrain_source("unit_terrain", &mut r)?;
        if order_err.is_none() {
            order_err = check_strict_asc("unit_terrain", &mut prev, unit.clone());
        }
        out.push(UnitTerrain {
            unit,
            slope_p50_permille,
            slope_p90_permille,
            class,
            source,
        });
    }
    Ok((out, order_err))
}
