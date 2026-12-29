//! Compiled Landbase amendments, diff, supersession index, and `FMT-LBAMEND-1` codec
//! (`BD-120`, `BD-121`, `BD-140`, §13.3–§13.4, `ADR-LB-05`).
//!
//! Amendments are compiled, never edited in place: an ordered [`AmendOp`] list applied to a base
//! [`LandbaseId`] produces a new [`LandbaseId`] with an out-of-root `amendment` trailer. `Vec<AmendOp>`
//! order is the semantic order.

mod toml_codec;

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields,
};
use fforest_core::ids::{
    AoaId, CellId, Digest32, EvidenceRef, FootprintGranularity, LandbaseId, SourceRef, StandId,
    TileId, UnitId, WorldKind,
};
use fforest_core::refusal::{REF_119, REF_135, REF_218, REF_256, REF_267, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};

use crate::coverage::{
    AreaGis, CoverageAtom, FaceId, HarvestUnit, OpeningKind, OpeningRecord, ReclassifyCheck,
    SourceRole, UnitRef, area_bound, default_units, reclassify_check, validate_refine_face_op,
    validate_units,
};
use crate::manifest::{
    AreaRow, FootprintRow, Formation, Landbase, LandbaseArtifact, Producer, Sealed, SourceInput,
    StageReceipt, TABLE_KEYS, Tables, TileAtomGroup, TileSumRow, UNIT_SQUARE_METRE, UnitFormation,
    UnitShape, encode, footprint_atoms_digest, footprint_faces_digest, load, ref130_encoding,
    ref130_trailer, sanitize_token, try_root, unit_ref_label,
};

pub use toml_codec::{format_lbamend_toml, format_unit_ref, parse_lbamend_toml, parse_unit_ref};

/// `BLAKE3` `derive_key` domain for `FMT-LBAMEND-1` ops digests (`B3D-WP-04-14`).
pub const FMT_LBAMEND1_DOMAIN: &str = "FMT-LBAMEND-1";

/// Prefix on [`StageReceipt::outputs`] keys tagging the declared source role of an admitted
/// input (stage 1 `admit`) or opening evidence record (stage 8 `openings`).
///
/// Format: `"source_role:<role>:<64-hex digest>"` mapped to `<digest>`, ensuring strict unique
/// output keys in `FMT-LB-1` receipts even when multiple records share a role.
pub const SOURCE_ROLE_OUTPUT_PREFIX: &str = "source_role:";

/// Build a canonical [`StageReceipt::outputs`] entry tagging `digest` with `role`.
pub fn source_role_output_entry(role: &str, digest: Digest32) -> (String, Digest32) {
    (
        format!("{SOURCE_ROLE_OUTPUT_PREFIX}{role}:{}", digest.to_hex()),
        digest,
    )
}

/// Resolve an admitted [`SourceRef`]'s declared role from the stage-1 (`admit`) receipt, if tagged.
pub fn resolve_source_role(receipts: &[StageReceipt], source: SourceRef) -> Option<String> {
    let stage1 = receipts.iter().find(|r| r.stage == 1)?;
    for (k, d) in &stage1.outputs {
        if *d != source.0 {
            continue;
        }
        if let Some(rest) = k.strip_prefix(SOURCE_ROLE_OUTPUT_PREFIX)
            && let Some((role, hex)) = rest.split_once(':')
            && hex == source.0.to_hex()
        {
            return Some(role.to_owned());
        }
    }
    None
}

/// Resolve an opening [`EvidenceRef`]'s declared [`SourceRole`] from the stage-8 (`openings`)
/// receipt, if tagged (`INV-LB-10`, `B3D-WP-04-39`, `-48`).
pub fn resolve_stage8_evidence_role(
    receipts: &[StageReceipt],
    evidence: EvidenceRef,
) -> Option<SourceRole> {
    let stage8 = receipts.iter().find(|r| r.stage == 8)?;
    let target_hex = evidence.digest.to_hex();
    for (k, d) in &stage8.outputs {
        if *d != evidence.digest {
            continue;
        }
        if let Some(rest) = k.strip_prefix(SOURCE_ROLE_OUTPUT_PREFIX)
            && let Some((role, hex)) = rest.split_once(':')
            && hex == target_hex
        {
            return Some(match role {
                "opening_owner" => SourceRole::OpeningOwner,
                "opening_harvest_notice" => SourceRole::OpeningHarvestNotice,
                "opening_lcms" => SourceRole::OpeningLcms,
                "opening_landfire" => SourceRole::OpeningLandfire,
                other => SourceRole::Other(other.to_owned()),
            });
        }
    }
    None
}

/// Parent-to-children face map emitted by [`AmendOp::RefineFace`] (`FS-01`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmendmentFaceMap {
    pub parent: FaceId,
    pub children: Vec<FaceId>,
}

impl Canonical for AmendmentFaceMap {
    fn to_value(&self) -> Value {
        obj([
            ("children", self.children.to_value()),
            ("parent", self.parent.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["children", "parent"])?;
        Ok(Self {
            parent: FaceId::from_value(value.get("parent").expect("validated"))?,
            children: Vec::<FaceId>::from_value(value.get("children").expect("validated"))?,
        })
    }
}

/// One ordered amendment operation (`ADR-LB-05`, §13.4; exact 7 variants in declaration order).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AmendOp {
    SplitStand {
        stand: StandId,
        by: SourceRef,
    },
    MergeStands(Vec<StandId>),
    AddOpening(OpeningRecord),
    ReclassifyOpening {
        unit: UnitRef,
        kind: OpeningKind,
        evidence: EvidenceRef,
    },
    RefineFace {
        face: FaceId,
        by: SourceRef,
        map: AmendmentFaceMap,
    },
    AddTerrainTile(TileId),
    ReplaceSource(SourceInput),
}

impl AmendOp {
    /// Whether this op modifies a property/stand boundary or legal-area-adjacent layer
    /// (`B3D-WP-04-53`). In a `Real` world, any amendment containing such an op enters
    /// [`AmendState::Quarantined`] and never becomes `head`.
    ///
    /// True for `SplitStand`, `MergeStands`, `RefineFace` whose parent face carries a nonzero
    /// Parcel slot (`slots[1] != 0`), and `ReplaceSource` of a `stand` or `parcel` source
    /// (tagged on the stage-1 receipt).
    pub fn is_boundary_or_legal_area(&self, base: &Landbase) -> bool {
        match self {
            Self::SplitStand { .. } | Self::MergeStands(_) => true,
            Self::RefineFace { face, .. } => {
                let (cell, idx) = face.key();
                base.tables()
                    .atoms
                    .iter()
                    .find(|g| g.tile == cell.tile)
                    .and_then(|g| {
                        g.atoms
                            .iter()
                            .find(|a| a.cell == cell && a.idx == idx)
                    })
                    .is_some_and(|a| a.slots[1] != 0)
            }
            Self::ReplaceSource(input) => matches!(
                resolve_source_role(&base.tables().receipts, input.source).as_deref(),
                Some("stand" | "parcel")
            ),
            Self::AddOpening(_) | Self::ReclassifyOpening { .. } | Self::AddTerrainTile(_) => false,
        }
    }

    /// Whether this op counts as a recompiling event under `BET-LB-1` (`B3D-WP-04-88`).
    ///
    /// `AddOpening` and `ReclassifyOpening` over existing atoms are appends (`false`); the other
    /// five ops count as recompiling (`true`).
    pub const fn is_recompiling(&self) -> bool {
        matches!(
            self,
            Self::SplitStand { .. }
                | Self::MergeStands(_)
                | Self::RefineFace { .. }
                | Self::AddTerrainTile(_)
                | Self::ReplaceSource(_)
        )
    }

    /// Whether this op requires producer-staged [`RecompiledTiles`] (`B3D-WP-04-50`).
    pub const fn needs_recompiled_tiles(&self) -> bool {
        matches!(
            self,
            Self::SplitStand { .. }
                | Self::RefineFace { .. }
                | Self::AddTerrainTile(_)
                | Self::ReplaceSource(_)
        )
    }
}

impl Canonical for AmendOp {
    fn to_value(&self) -> Value {
        match self {
            Self::SplitStand { stand, by } => obj([
                ("by", by.to_value()),
                ("kind", Value::str("SplitStand")),
                ("stand", stand.to_value()),
            ]),
            Self::MergeStands(stands) => obj([
                ("kind", Value::str("MergeStands")),
                ("stands", stands.to_value()),
            ]),
            Self::AddOpening(rec) => obj([
                ("kind", Value::str("AddOpening")),
                ("opening", rec.to_value()),
            ]),
            Self::ReclassifyOpening {
                unit,
                kind,
                evidence,
            } => obj([
                ("evidence", evidence.to_value()),
                ("kind", Value::str("ReclassifyOpening")),
                ("opening_kind", kind.to_value()),
                ("unit", unit.to_value()),
            ]),
            Self::RefineFace { face, by, map } => obj([
                ("by", by.to_value()),
                ("face", face.to_value()),
                ("kind", Value::str("RefineFace")),
                ("map", map.to_value()),
            ]),
            Self::AddTerrainTile(tile) => obj([
                ("kind", Value::str("AddTerrainTile")),
                ("tile", tile.to_value()),
            ]),
            Self::ReplaceSource(input) => obj([
                ("input", input.to_value()),
                ("kind", Value::str("ReplaceSource")),
            ]),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let kind = String::from_value(
            value
                .get("kind")
                .ok_or_else(|| CanonicalError::new(0, "AmendOp missing kind"))?,
        )?;
        match kind.as_str() {
            "SplitStand" => {
                require_fields(value, &["by", "kind", "stand"])?;
                Ok(Self::SplitStand {
                    stand: StandId::from_value(value.get("stand").expect("validated"))?,
                    by: SourceRef::from_value(value.get("by").expect("validated"))?,
                })
            }
            "MergeStands" => {
                require_fields(value, &["kind", "stands"])?;
                Ok(Self::MergeStands(Vec::<StandId>::from_value(
                    value.get("stands").expect("validated"),
                )?))
            }
            "AddOpening" => {
                require_fields(value, &["kind", "opening"])?;
                Ok(Self::AddOpening(OpeningRecord::from_value(
                    value.get("opening").expect("validated"),
                )?))
            }
            "ReclassifyOpening" => {
                require_fields(value, &["evidence", "kind", "opening_kind", "unit"])?;
                Ok(Self::ReclassifyOpening {
                    unit: UnitRef::from_value(value.get("unit").expect("validated"))?,
                    kind: OpeningKind::from_value(value.get("opening_kind").expect("validated"))?,
                    evidence: EvidenceRef::from_value(value.get("evidence").expect("validated"))?,
                })
            }
            "RefineFace" => {
                require_fields(value, &["by", "face", "kind", "map"])?;
                Ok(Self::RefineFace {
                    face: FaceId::from_value(value.get("face").expect("validated"))?,
                    by: SourceRef::from_value(value.get("by").expect("validated"))?,
                    map: AmendmentFaceMap::from_value(value.get("map").expect("validated"))?,
                })
            }
            "AddTerrainTile" => {
                require_fields(value, &["kind", "tile"])?;
                Ok(Self::AddTerrainTile(TileId::from_value(
                    value.get("tile").expect("validated"),
                )?))
            }
            "ReplaceSource" => {
                require_fields(value, &["input", "kind"])?;
                Ok(Self::ReplaceSource(SourceInput::from_value(
                    value.get("input").expect("validated"),
                )?))
            }
            _ => Err(CanonicalError::new(0, "unknown AmendOp kind")),
        }
    }
}

/// Canonical `FMT-LBAMEND-1` request body (`LandbaseAmendment` without `result`; `B3D-WP-04-14`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmendmentBody {
    pub base: LandbaseId,
    pub ops: Vec<AmendOp>,
}

impl AmendmentBody {
    /// Encode as canonical P-8 JSON bytes (`{"base":...,"ops":[...]}`).
    pub fn to_p8(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("AmendmentBody is always canonically encodable")
    }

    /// Canonical `FMT-LBAMEND-1` ops digest: `derive_key("FMT-LBAMEND-1", &self.to_p8())`
    /// (`B3D-WP-04-14`, `-36`).
    pub fn ops_digest(&self) -> Digest32 {
        Digest32::derive(FMT_LBAMEND1_DOMAIN, &self.to_p8())
    }
}

impl Canonical for AmendmentBody {
    fn to_value(&self) -> Value {
        obj([
            ("base", self.base.to_value()),
            ("ops", self.ops.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["base", "ops"])?;
        Ok(Self {
            base: LandbaseId::from_value(value.get("base").expect("validated"))?,
            ops: Vec::<AmendOp>::from_value(value.get("ops").expect("validated"))?,
        })
    }
}

/// Immutable compiled amendment trailer stored beside `FMT-LB-1` tables (`result` sits outside
/// the root preimage; §13.4, `B3D-WP-04-08`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseAmendment {
    pub base: LandbaseId,
    pub ops: Vec<AmendOp>,
    pub result: LandbaseId,
}

impl LandbaseAmendment {
    /// Encode as canonical P-8 JSON bytes.
    pub fn to_p8(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("LandbaseAmendment is always canonically encodable")
    }

    /// Return the canonical request body without `result`.
    pub fn body(&self) -> AmendmentBody {
        AmendmentBody {
            base: self.base,
            ops: self.ops.clone(),
        }
    }

    /// Canonical `FMT-LBAMEND-1` ops digest (excluding `result`; `B3D-WP-04-14`).
    pub fn ops_digest(&self) -> Digest32 {
        self.body().ops_digest()
    }
}

impl Canonical for LandbaseAmendment {
    fn to_value(&self) -> Value {
        obj([
            ("base", self.base.to_value()),
            ("ops", self.ops.to_value()),
            ("result", self.result.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["base", "ops", "result"])?;
        Ok(Self {
            base: LandbaseId::from_value(value.get("base").expect("validated"))?,
            ops: Vec::<AmendOp>::from_value(value.get("ops").expect("validated"))?,
            result: LandbaseId::from_value(value.get("result").expect("validated"))?,
        })
    }
}

/// Outcome of the §13.4 1/100 conservative-envelope vs face-refinement decision (`BD-140`, `FS-01`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SplitChoice {
    RefineFace,
    Envelope { area_slack_cm2: u64 },
}

/// Choose between [`SplitChoice::Envelope`] and [`SplitChoice::RefineFace`] using exact `u128`
/// integer arithmetic (`BD-140`, §13.4 `FS-01`).
///
/// Refuses `FFOREST-REF-130` (exit `8`) when `envelope_cm2 < exact_cm2`. Emits `Envelope` iff
/// `100 * (envelope_cm2 - exact_cm2) <= exact_cm2` (so exactly 1/100 is an envelope).
pub fn choose_split(exact_cm2: u64, envelope_cm2: u64) -> Result<SplitChoice, Refusal> {
    if envelope_cm2 < exact_cm2 {
        return Err(ref130_encoding("amend", "envelope_smaller_than_exact"));
    }
    let slack = envelope_cm2 - exact_cm2;
    if u128::from(slack) * 100 <= u128::from(exact_cm2) {
        Ok(SplitChoice::Envelope {
            area_slack_cm2: slack,
        })
    } else {
        Ok(SplitChoice::RefineFace)
    }
}

/// Lifecycle state of a compiled amendment inside a world's supersession index (`B3D-WP-04-53`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AmendState {
    Current,
    Quarantined,
}

/// One entry in a world's append-only supersession index tagged with its [`AmendState`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupersessionEntry {
    pub amendment: LandbaseAmendment,
    pub state: AmendState,
}

/// Replacement `FMT-LB-1` tile tables built by the base artifact's producer via
/// `fforest-ingest landbase compile --base <id> --ops <file>` and promoted before splicing
/// (`BD-140`, `B3D-WP-04-50`, `-108`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecompiledTiles {
    pub base: LandbaseId,
    pub producer: Producer,
    pub tiles: BTreeSet<TileId>,
    pub replacement_tables: Tables,
    pub replacement_transforms: Option<Vec<Digest32>>,
    pub terrain_subgrid_m: Option<u16>,
}

/// Compiled immutable output of [`apply`] (`BD-140`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Amended {
    pub sealed: Sealed,
    pub amendment: LandbaseAmendment,
    pub state: AmendState,
}

/// Follow `base -> result` links across `index` to the unique head starting at `id`
/// (`B3D-WP-04-51`, `-56`). Terminates safely even if `index` contains a cycle.
pub fn head(index: &[LandbaseAmendment], id: &LandbaseId) -> LandbaseId {
    let mut cur = *id;
    let mut seen = BTreeSet::new();
    seen.insert(cur);
    while let Some(next) = index.iter().find(|a| a.base == cur).map(|a| a.result) {
        if !seen.insert(next) {
            break;
        }
        cur = next;
    }
    cur
}

/// Follow `base -> result` links across state-tagged `index`, skipping [`AmendState::Quarantined`]
/// amendments (`B3D-WP-04-51`, `-53`).
pub fn head_with_states(index: &[SupersessionEntry], id: &LandbaseId) -> LandbaseId {
    let mut cur = *id;
    let mut seen = BTreeSet::new();
    seen.insert(cur);
    while let Some(next) = index
        .iter()
        .find(|e| e.state == AmendState::Current && e.amendment.base == cur)
        .map(|e| e.amendment.result)
    {
        if !seen.insert(next) {
            break;
        }
        cur = next;
    }
    cur
}

/// Construct a deterministic `FFOREST-REF-135` (`AmendmentBaseStale`, exit `6`, retryable)
/// naming `current` in 64-char lowercase hex (`BD-140`, `B3D-WP-04-09`, `-51`).
pub fn refuse_135(current: &LandbaseId) -> Refusal {
    Refusal::at(REF_135, format!("landbase.135/{}", current.0.to_hex()))
        .expect("registered REF_135 with sanitized 64-hex locator")
}

fn kind_token(k: &OpeningKind) -> String {
    match k {
        OpeningKind::VerifiedClearcut => "VerifiedClearcut".to_owned(),
        OpeningKind::VerifiedPartialCut => "VerifiedPartialCut".to_owned(),
        OpeningKind::VerifiedSalvage => "VerifiedSalvage".to_owned(),
        OpeningKind::NaturalDisturbance { agent } => {
            format!("NaturalDisturbance_{}", sanitize_token(&agent.0))
        }
        OpeningKind::LcmsFastLossInferred => "LcmsFastLossInferred".to_owned(),
        OpeningKind::LandfireDisturbanceInferred => "LandfireDisturbanceInferred".to_owned(),
    }
}

/// Construct a deterministic `FFOREST-REF-256` (`ModelPriorAsObservation`, exit `3`) naming the
/// opening's unit, source/target kinds, and 64-hex evidence digest (`BD-140`, `INV-LB-10`,
/// `B3D-WP-04-48`).
pub fn refuse_256(
    unit: &UnitRef,
    from: &OpeningKind,
    to: &OpeningKind,
    evidence: &EvidenceRef,
) -> Refusal {
    let u = sanitize_token(&unit_ref_label(unit));
    let f = kind_token(from);
    let t = kind_token(to);
    Refusal::at(
        REF_256,
        format!("landbase.256/{u}/{f}/{t}/{}", evidence.digest.to_hex()),
    )
    .expect("registered REF_256 with sanitized landbase.256 locator")
}

fn ref119(detail: &str) -> Refusal {
    Refusal::at(REF_119, format!("landbase.amend.foreign_tables.{detail}"))
        .expect("registered REF_119")
}

fn ref218(detail: &str) -> Refusal {
    Refusal::at(REF_218, format!("landbase.amend.{detail}")).expect("registered REF_218")
}

fn ref267(detail: &str) -> Refusal {
    Refusal::at(REF_267, format!("landbase.amend.missing_tile.{detail}"))
        .expect("registered REF_267")
}

fn producer_area_class(producer: &Producer) -> EvidenceClass {
    match producer {
        Producer::FforestGeo { .. } => EvidenceClass::Derived,
        Producer::ExternalOracle { .. } => EvidenceClass::Transferred {
            aoa: AoaId(Digest32([0; 32])),
        },
    }
}

fn make_area_gis(cm2: u64, ppm: u32, producer: &Producer) -> AreaGis {
    let area = ExactQty::new(i128::from(cm2), 4, UNIT_SQUARE_METRE);
    AreaGis {
        bound: area_bound(&area, ppm),
        area,
        class: producer_area_class(producer),
    }
}

fn all_stands_in_dict(tables: &Tables) -> Vec<StandId> {
    let mut set = BTreeSet::new();
    for group in &tables.dict_stand {
        for s in group {
            set.insert(s.clone());
        }
    }
    set.into_iter().collect()
}

fn atom_exists(tables: &Tables, cell: CellId, idx: u16) -> bool {
    tables
        .atoms
        .iter()
        .find(|g| g.tile == cell.tile)
        .is_some_and(|g| {
            g.atoms
                .iter()
                .any(|a| a.cell == cell && a.idx == idx)
        })
}

fn recompute_tile_sums(atoms: &[TileAtomGroup]) -> Vec<TileSumRow> {
    let mut out = Vec::with_capacity(atoms.len());
    for g in atoms {
        let sum: u64 = g.atoms.iter().map(|a| u64::from(a.area_cm2)).sum();
        out.push(TileSumRow {
            tile: g.tile,
            area_cm2: sum,
        });
    }
    out.sort_by_key(|r| r.tile);
    out
}

fn unit_atom_keys(tables: &Tables, unit: &UnitRef) -> Vec<(CellId, u16)> {
    let (slot, matches): (usize, Vec<bool>) = match unit {
        UnitRef::Stand(id) => (
            0,
            tables
                .dict_stand
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Parcel(id) => (
            1,
            tables
                .dict_parcel
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Smz(id) => (
            2,
            tables
                .dict_smz
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Soil(id) => (
            3,
            tables
                .dict_soil
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Road(id) => (
            4,
            tables
                .dict_road
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::ExternalOpening(id) => (
            5,
            tables
                .dict_external_opening
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
    };
    let mut keys = Vec::new();
    for g in &tables.atoms {
        for a in &g.atoms {
            if matches.get(a.slots[slot] as usize).copied().unwrap_or(false) {
                keys.push((a.cell, a.idx));
            }
        }
    }
    keys.sort();
    keys
}

fn stand_union_area_cm2(tables: &Tables, stands: &[StandId]) -> Result<u64, Refusal> {
    let set: BTreeSet<&str> = stands.iter().map(StandId::as_str).collect();
    let matching: Vec<bool> = tables
        .dict_stand
        .iter()
        .map(|grp| grp.iter().any(|s| set.contains(s.as_str())))
        .collect();
    let mut sum = 0u64;
    for g in &tables.atoms {
        for a in &g.atoms {
            if matching.get(a.slots[0] as usize).copied().unwrap_or(false) {
                sum = sum
                    .checked_add(u64::from(a.area_cm2))
                    .ok_or_else(|| ref130_encoding("harvest_units", "area_overflow"))?;
            }
        }
    }
    Ok(sum)
}

fn sort_canonical_openings(openings: &mut [OpeningRecord]) {
    openings.sort_by(|x, y| {
        (&x.unit, x.footprint.atoms, x.evidence.digest).cmp(&(
            &y.unit,
            y.footprint.atoms,
            y.evidence.digest,
        ))
    });
}

fn check_recompiled_provenance<'a>(
    base: &Landbase,
    recompiled: Option<&'a RecompiledTiles>,
) -> Result<&'a RecompiledTiles, Refusal> {
    let rec = recompiled.ok_or_else(|| ref267("none_supplied"))?;
    if rec.base != *base.id() {
        return Err(ref119("base_mismatch"));
    }
    if rec.producer != base.manifest().producer {
        return Err(ref119("producer_mismatch"));
    }
    Ok(rec)
}

fn apply_merge_stands(
    artifact: &mut LandbaseArtifact,
    stands: &[StandId],
    ops_digest: Digest32,
) -> Result<(), Refusal> {
    if stands.len() < 2 {
        return Err(ref130_encoding("harvest_units", "merge_requires_two_stands"));
    }
    let mut merge_set = BTreeSet::new();
    for s in stands {
        if !merge_set.insert(s.clone()) {
            return Err(ref130_encoding("harvest_units", "merge_duplicate_stand"));
        }
    }
    let all_stands = all_stands_in_dict(&artifact.tables);
    let all_set: BTreeSet<&StandId> = all_stands.iter().collect();
    for s in &merge_set {
        if !all_set.contains(s) {
            return Err(ref130_encoding("harvest_units", "merge_unknown_stand"));
        }
    }

    let ppm = artifact.manifest.tolerances[2];
    let producer = artifact.manifest.producer.clone();

    // Seed single-stand units from dict_stand when the base artifact carried no harvest_units yet.
    let mut entries: Vec<(Option<UnitId>, Vec<StandId>, Formation)> =
        if artifact.tables.harvest_units.is_empty() {
            default_units(&all_stands)
                .into_iter()
                .map(|(st, form)| (None, st, form))
                .collect()
        } else {
            let form_by_id: BTreeMap<UnitId, Formation> = artifact
                .tables
                .unit_formation
                .iter()
                .map(|uf| (uf.unit, uf.source))
                .collect();
            artifact
                .tables
                .harvest_units
                .iter()
                .map(|hu| {
                    let mut st = hu.stands.clone();
                    st.sort();
                    let f = form_by_id
                        .get(&hu.id)
                        .copied()
                        .unwrap_or(Formation::SingleStand);
                    (Some(hu.id), st, f)
                })
                .collect()
        };

    let mut kept = Vec::with_capacity(entries.len());
    let mut absorbed_stands = BTreeSet::new();
    for (old_id, st, form) in entries.drain(..) {
        let overlap = st.iter().filter(|s| merge_set.contains(*s)).count();
        if overlap == 0 {
            kept.push((old_id, st, form));
        } else if overlap == st.len() {
            for s in st {
                absorbed_stands.insert(s);
            }
        } else {
            return Err(ref130_encoding("harvest_units", "merge_splits_existing_unit"));
        }
    }
    if absorbed_stands != merge_set {
        return Err(ref130_encoding("harvest_units", "merge_incomplete_partition"));
    }

    let merged_stands: Vec<StandId> = merge_set.into_iter().collect();
    kept.push((
        None,
        merged_stands,
        Formation::MergeStands {
            amendment: ops_digest,
        },
    ));
    kept.sort_by(|a, b| {
        let ka: Vec<&[u8]> = a.1.iter().map(|s| s.as_str().as_bytes()).collect();
        let kb: Vec<&[u8]> = b.1.iter().map(|s| s.as_str().as_bytes()).collect();
        ka.cmp(&kb)
    });

    let mut id_remap: BTreeMap<UnitId, UnitId> = BTreeMap::new();
    let mut new_units = Vec::with_capacity(kept.len());
    let mut new_formations = Vec::with_capacity(kept.len());
    for (ord, (old_id, st, form)) in kept.into_iter().enumerate() {
        let uid = UnitId(
            u32::try_from(ord).map_err(|_| ref130_encoding("harvest_units", "unit_id_overflow"))?,
        );
        if let Some(old) = old_id {
            id_remap.insert(old, uid);
        }
        let area_cm2 = stand_union_area_cm2(&artifact.tables, &st)?;
        new_units.push(HarvestUnit {
            id: uid,
            stands: st,
            area: make_area_gis(area_cm2, ppm, &producer),
        });
        new_formations.push(UnitFormation {
            unit: uid,
            source: form,
        });
    }

    validate_units(&new_units, &new_formations, &all_stands)
        .map_err(|_| ref130_encoding("harvest_units", "validate_units_failed"))?;

    // Remap unit-indexed auxiliary rows for untouched units; dropped absorbed units require fresh
    // perimeter/access computation on full compile.
    let mut new_shapes: Vec<UnitShape> = artifact
        .tables
        .unit_shape
        .iter()
        .filter_map(|s| {
            id_remap.get(&s.unit).map(|&nu| UnitShape {
                unit: nu,
                perimeter_mm: s.perimeter_mm,
                fragmented: s.fragmented,
            })
        })
        .collect();
    new_shapes.sort_by_key(|s| s.unit);

    let mut new_access = Vec::new();
    for a in &artifact.tables.unit_access {
        if let Some(&nu) = id_remap.get(&a.unit) {
            new_access.push(crate::network::UnitAccess {
                unit: nu,
                node: a.node.clone(),
            });
        }
    }
    new_access.sort_by_key(|a| a.unit);

    let mut new_routes = Vec::new();
    for r in &artifact.tables.routes {
        if let Some(&nu) = id_remap.get(&r.from) {
            let mut nr = r.clone();
            nr.from = nu;
            new_routes.push(nr);
        }
    }
    new_routes.sort_by(|a, b| (a.from, &a.to, a.season.0).cmp(&(b.from, &b.to, b.season.0)));

    let mut new_gaps = Vec::new();
    for g in &artifact.tables.route_gaps {
        if let Some(&nu) = id_remap.get(&g.unit) {
            let mut ng = g.clone();
            ng.unit = nu;
            new_gaps.push(ng);
        }
    }
    new_gaps.sort_by(|a, b| (a.unit, &a.node, a.season.0).cmp(&(b.unit, &b.node, b.season.0)));

    artifact.tables.harvest_units = new_units;
    artifact.tables.unit_formation = new_formations;
    artifact.tables.unit_shape = new_shapes;
    artifact.tables.unit_access = new_access;
    artifact.tables.routes = new_routes;
    artifact.tables.route_gaps = new_gaps;
    Ok(())
}

fn validate_footprint_row_atoms(tables: &Tables, row: &FootprintRow) -> Result<(), Refusal> {
    if row.atom_keys.is_empty() {
        return Err(ref130_encoding("footprints", "empty_footprint"));
    }
    for &(cell, idx) in &row.atom_keys {
        if !atom_exists(tables, cell, idx) {
            return Err(ref130_encoding("footprints", "dangling_atom_key"));
        }
    }
    if footprint_atoms_digest(&row.atom_keys) != row.atoms {
        return Err(ref130_encoding("footprints", "atoms_digest_mismatch"));
    }
    let expected_faces = match row.granularity {
        FootprintGranularity::ExactFaces { faces }
        | FootprintGranularity::ConservativeEnvelope { faces, .. } => faces,
    };
    if footprint_faces_digest(&row.face_ids) != expected_faces {
        return Err(ref130_encoding("footprints", "faces_digest_mismatch"));
    }
    Ok(())
}

fn apply_add_opening(
    artifact: &mut LandbaseArtifact,
    rec: &OpeningRecord,
    recompiled: Option<&RecompiledTiles>,
) -> Result<(), Refusal> {
    // Resolve footprint row: existing -> recompiled -> synthesized from unit's current atoms.
    if let Some(existing) = artifact
        .tables
        .footprints
        .iter()
        .find(|f| f.atoms == rec.footprint.atoms)
        .cloned()
    {
        if existing.granularity != rec.footprint.granularity {
            return Err(ref130_encoding("openings", "footprint_granularity_mismatch"));
        }
        validate_footprint_row_atoms(&artifact.tables, &existing)?;
    } else if let Some(from_rec) = recompiled.and_then(|rt| {
        rt.replacement_tables
            .footprints
            .iter()
            .find(|f| f.atoms == rec.footprint.atoms)
            .cloned()
    }) {
        if from_rec.granularity != rec.footprint.granularity {
            return Err(ref130_encoding("openings", "footprint_granularity_mismatch"));
        }
        validate_footprint_row_atoms(&artifact.tables, &from_rec)?;
        artifact.tables.footprints.push(from_rec);
        artifact.tables.footprints.sort_by_key(|f| f.atoms);
    } else {
        let keys = unit_atom_keys(&artifact.tables, &rec.unit);
        if keys.is_empty() || footprint_atoms_digest(&keys) != rec.footprint.atoms {
            return Err(ref130_encoding("openings", "unresolved_footprint"));
        }
        let mut face_ids = Vec::with_capacity(keys.len());
        for &(c, idx) in &keys {
            face_ids.push(
                FaceId::new(c, idx).map_err(|_| ref130_encoding("openings", "invalid_face_id"))?,
            );
        }
        let row = FootprintRow {
            atoms: rec.footprint.atoms,
            granularity: rec.footprint.granularity,
            atom_keys: keys,
            face_ids,
        };
        validate_footprint_row_atoms(&artifact.tables, &row)?;
        artifact.tables.footprints.push(row);
        artifact.tables.footprints.sort_by_key(|f| f.atoms);
    }

    // If a stage-8 receipt is present, enforce that rec.evidence resolves to stage 8.
    if let Some(stage8) = artifact.tables.receipts.iter().find(|r| r.stage == 8) {
        let known_ev = stage8.inputs.contains(&rec.evidence.digest)
            || stage8.outputs.iter().any(|(_, d)| *d == rec.evidence.digest);
        if !known_ev {
            return Err(ref130_encoding("openings", "missing_stage8_evidence"));
        }
    }

    let mut normalized = rec.clone();
    normalized.footprint.landbase = LandbaseId(Digest32([0; 32]));
    let dup = artifact.tables.openings.iter().any(|o| {
        o.unit == normalized.unit
            && o.footprint.atoms == normalized.footprint.atoms
            && o.evidence.digest == normalized.evidence.digest
    });
    if dup {
        return Err(ref130_encoding("openings", "duplicate_opening_key"));
    }
    artifact.tables.openings.push(normalized);
    sort_canonical_openings(&mut artifact.tables.openings);
    // Supplying an admitted opening record resolves `openings` knownness for `rec.unit`
    // (closing the §13.6/§13.7 `136 -> landbase amend -> inspect` loop without changing
    // units whose openings were already `Known::Is(())`).
    if let Some(kn) = artifact
        .tables
        .knownness
        .iter_mut()
        .find(|k| k.unit == rec.unit)
    {
        if matches!(kn.openings, Known::Unknown(_)) {
            kn.openings = Known::Is(());
        }
    } else {
        artifact.tables.knownness.push(crate::manifest::Knownness {
            unit: rec.unit.clone(),
            terrain: Known::Unknown(UnknownWhy::NoEvidence),
            openings: Known::Is(()),
            topology: Known::Unknown(UnknownWhy::NoEvidence),
            openings_known_from: ForestTime::from_micros(
                crate::manifest::MVC0_OPENINGS_KNOWN_FROM_US,
            ),
        });
        artifact.tables.knownness.sort_by(|a, b| a.unit.cmp(&b.unit));
    }
    Ok(())
}

fn apply_reclassify_opening(
    artifact: &mut LandbaseArtifact,
    unit: &UnitRef,
    kind: &OpeningKind,
    evidence: &EvidenceRef,
) -> Result<(), Refusal> {
    let matching_indices: Vec<usize> = artifact
        .tables
        .openings
        .iter()
        .enumerate()
        .filter_map(|(i, o)| (&o.unit == unit).then_some(i))
        .collect();
    let Some(&first_idx) = matching_indices.first() else {
        return Err(ref218("reclassify_missing_opening"));
    };
    let from_kind = artifact.tables.openings[first_idx].kind.clone();
    let role = resolve_stage8_evidence_role(&artifact.tables.receipts, *evidence);
    match reclassify_check(kind, role) {
        ReclassifyCheck::InferredTarget => return Err(ref218("reclassify_to_inferred")),
        ReclassifyCheck::NeedsOwnerEvidence => {
            return Err(refuse_256(unit, &from_kind, kind, evidence));
        }
        ReclassifyCheck::Allowed => {}
    }

    for idx in matching_indices {
        artifact.tables.openings[idx].kind = kind.clone();
        artifact.tables.openings[idx].evidence = *evidence;
    }
    sort_canonical_openings(&mut artifact.tables.openings);
    // Reject if two previously distinct openings on the same footprint now collide on key.
    if artifact.tables.openings.windows(2).any(|w| {
        w[0].unit == w[1].unit
            && w[0].footprint.atoms == w[1].footprint.atoms
            && w[0].evidence.digest == w[1].evidence.digest
    }) {
        return Err(ref130_encoding("openings", "duplicate_opening_key_after_reclassify"));
    }
    Ok(())
}

fn apply_refine_face(
    artifact: &mut LandbaseArtifact,
    op: &AmendOp,
    face: FaceId,
    map: &AmendmentFaceMap,
    rec: &RecompiledTiles,
) -> Result<(), Refusal> {
    let (pcell, pidx) = face.key();
    if !rec.tiles.contains(&pcell.tile) {
        return Err(ref267("refine_face_tile_absent"));
    }

    let Some(group_pos) = artifact
        .tables
        .atoms
        .iter()
        .position(|g| g.tile == pcell.tile)
    else {
        return Err(ref130_encoding("atoms", "refine_parent_tile_missing"));
    };
    let Some(parent_pos) = artifact.tables.atoms[group_pos]
        .atoms
        .iter()
        .position(|a| a.cell == pcell && a.idx == pidx)
    else {
        return Err(ref130_encoding("atoms", "refine_parent_face_missing"));
    };
    let parent_area = u64::from(artifact.tables.atoms[group_pos].atoms[parent_pos].area_cm2);

    let max_idx = artifact.tables.atoms[group_pos]
        .atoms
        .iter()
        .filter(|a| a.cell == pcell)
        .map(|a| a.idx)
        .max()
        .unwrap_or(0);
    let next_free = max_idx
        .checked_add(1)
        .filter(|&v| v < 4096)
        .ok_or_else(|| ref130_encoding("atoms", "face_idx_overflow"))?;

    let Some(rec_group) = rec
        .replacement_tables
        .atoms
        .iter()
        .find(|g| g.tile == pcell.tile)
    else {
        return Err(ref267("refine_face_replacement_atoms_missing"));
    };

    let mut child_atoms: Vec<CoverageAtom> = Vec::with_capacity(map.children.len());
    let mut child_area_map: BTreeMap<FaceId, u64> = BTreeMap::new();
    for (offset, &cid) in map.children.iter().enumerate() {
        let (ccell, cidx) = cid.key();
        let expected_idx = next_free
            .checked_add(offset as u16)
            .filter(|&v| v < 4096)
            .ok_or_else(|| ref130_encoding("atoms", "child_idx_overflow"))?;
        let Some(catom) = rec_group
            .atoms
            .iter()
            .find(|a| a.cell == ccell && a.idx == cidx)
        else {
            return Err(ref130_encoding("atoms", "refine_child_atom_missing"));
        };
        child_area_map.insert(cid, u64::from(catom.area_cm2));
        if ccell == pcell && cidx != expected_idx {
            return Err(ref130_encoding("atoms", "refine_child_idx_not_next_free"));
        }
        child_atoms.push(*catom);
    }

    validate_refine_face_op(op, parent_area, &|fid| {
        child_area_map.get(&fid).copied().unwrap_or(0)
    })
    .map_err(|_| ref130_encoding("atoms", "refine_face_map_invalid"))?;

    // Replace only the refined parent atom; every untouched FaceId stays byte-identical.
    let group = &mut artifact.tables.atoms[group_pos];
    group.atoms.remove(parent_pos);
    group.atoms.extend(child_atoms);
    group.atoms.sort_by_key(|a| (a.cell.row, a.cell.col, a.idx));
    artifact.tables.tile_sums = recompute_tile_sums(&artifact.tables.atoms);

    // Replace FaceIncidence rows referencing the refined parent with rows for its children.
    let child_set: BTreeSet<FaceId> = map.children.iter().copied().collect();
    artifact
        .tables
        .face_incidence
        .retain(|fi| fi.a != face && fi.b != face);
    for fi in &rec.replacement_tables.face_incidence {
        if fi.a == face || fi.b == face {
            return Err(ref130_encoding("face_incidence", "replacement_names_parent"));
        }
        if child_set.contains(&fi.a) || child_set.contains(&fi.b) {
            artifact.tables.face_incidence.push(fi.clone());
        }
    }
    artifact
        .tables
        .face_incidence
        .sort_by(|x, y| (x.a, x.b, x.edition.0.as_str()).cmp(&(y.a, y.b, y.edition.0.as_str())));
    artifact
        .tables
        .face_incidence
        .dedup_by(|x, y| x.a == y.a && x.b == y.b && x.edition == y.edition);

    // Expand any existing FootprintRow naming the refined parent face so no dangling FaceId
    // remains, updating any opening referencing that digest, then upsert replacement rows.
    let parent_key = (pcell, pidx);
    let child_keys: Vec<(CellId, u16)> = map.children.iter().map(|c| c.key()).collect();
    let mut fp_digest_remap: BTreeMap<Digest32, (Digest32, FootprintGranularity)> = BTreeMap::new();
    let mut fp_map: BTreeMap<Digest32, FootprintRow> = BTreeMap::new();
    for mut f in artifact.tables.footprints.drain(..) {
        if f.atom_keys.contains(&parent_key) || f.face_ids.contains(&face) {
            let old_atoms = f.atoms;
            f.atom_keys.retain(|k| *k != parent_key);
            f.atom_keys.extend(child_keys.iter().copied());
            f.atom_keys.sort();
            f.atom_keys.dedup();
            f.face_ids.retain(|id| *id != face);
            f.face_ids.extend(map.children.iter().copied());
            f.face_ids.sort();
            f.face_ids.dedup();
            let new_atoms = footprint_atoms_digest(&f.atom_keys);
            let new_faces = footprint_faces_digest(&f.face_ids);
            let new_gran = match f.granularity {
                FootprintGranularity::ExactFaces { .. } => {
                    FootprintGranularity::ExactFaces { faces: new_faces }
                }
                FootprintGranularity::ConservativeEnvelope { area_slack_cm2, .. } => {
                    FootprintGranularity::ConservativeEnvelope {
                        faces: new_faces,
                        area_slack_cm2,
                    }
                }
            };
            f.atoms = new_atoms;
            f.granularity = new_gran;
            fp_digest_remap.insert(old_atoms, (new_atoms, new_gran));
        }
        fp_map.insert(f.atoms, f);
    }
    if !fp_digest_remap.is_empty() {
        for o in &mut artifact.tables.openings {
            if let Some(&(na, ng)) = fp_digest_remap.get(&o.footprint.atoms) {
                o.footprint.atoms = na;
                o.footprint.granularity = ng;
            }
        }
        sort_canonical_openings(&mut artifact.tables.openings);
        for o in &mut artifact.tables.external_openings {
            if let Some(&(na, ng)) = fp_digest_remap.get(&o.footprint.atoms) {
                o.footprint.atoms = na;
                o.footprint.granularity = ng;
            }
        }
    }
    for f in &rec.replacement_tables.footprints {
        fp_map.insert(f.atoms, f.clone());
    }
    artifact.tables.footprints = fp_map.into_values().collect();
    Ok(())
}

fn apply_add_terrain_tile(
    artifact: &mut LandbaseArtifact,
    tile: TileId,
    rec: &RecompiledTiles,
) -> Result<(), Refusal> {
    if !rec.tiles.contains(&tile) {
        return Err(ref267("terrain_tile_absent"));
    }
    artifact
        .tables
        .cell_terrain
        .retain(|ct| ct.cell.tile != tile);
    for ct in &rec.replacement_tables.cell_terrain {
        if ct.cell.tile == tile {
            artifact.tables.cell_terrain.push(*ct);
        }
    }
    artifact.tables.cell_terrain.sort_by_key(|ct| ct.cell);

    if !rec.replacement_tables.unit_terrain.is_empty() {
        let mut by_u: BTreeMap<UnitRef, crate::terrain::UnitTerrain> = artifact
            .tables
            .unit_terrain
            .drain(..)
            .map(|r| (r.unit.clone(), r))
            .collect();
        for r in &rec.replacement_tables.unit_terrain {
            by_u.insert(r.unit.clone(), r.clone());
        }
        artifact.tables.unit_terrain = by_u.into_values().collect();
    }
    if !rec.replacement_tables.stand_site.is_empty() {
        let mut by_s: BTreeMap<StandId, crate::terrain::StandSite> = artifact
            .tables
            .stand_site
            .drain(..)
            .map(|r| (r.stand.clone(), r))
            .collect();
        for r in &rec.replacement_tables.stand_site {
            by_s.insert(r.stand.clone(), r.clone());
        }
        artifact.tables.stand_site = by_s.into_values().collect();
    }
    if !rec.replacement_tables.knownness.is_empty() {
        let mut by_u: BTreeMap<UnitRef, crate::manifest::Knownness> = artifact
            .tables
            .knownness
            .drain(..)
            .map(|r| (r.unit.clone(), r))
            .collect();
        for r in &rec.replacement_tables.knownness {
            by_u.insert(r.unit.clone(), r.clone());
        }
        artifact.tables.knownness = by_u.into_values().collect();
    }
    if !rec.replacement_tables.certificates.is_empty() {
        artifact.tables.certificates.retain(|c| c.tile != tile);
        for c in &rec.replacement_tables.certificates {
            if c.tile == tile {
                artifact.tables.certificates.push(c.clone());
            }
        }
        artifact.tables.certificates.sort_by(|a, b| {
            a.tile
                .cmp(&b.tile)
                .then_with(|| a.cert.process.cmp(&b.cert.process))
        });
    }
    artifact.manifest.terrain_subgrid_m = Some(rec.terrain_subgrid_m.unwrap_or(10));
    Ok(())
}

fn merge_stand_dicts(
    old_dict: &[Vec<StandId>],
    old_atoms: &[TileAtomGroup],
    new_dict: &[Vec<StandId>],
    new_atoms: &[TileAtomGroup],
    touched: &BTreeSet<TileId>,
) -> Result<(Vec<Vec<StandId>>, Vec<TileAtomGroup>), Refusal> {
    let mut set_pool: BTreeSet<Vec<StandId>> = BTreeSet::new();
    set_pool.insert(Vec::new());
    for g in old_atoms {
        if !touched.contains(&g.tile) {
            for a in &g.atoms {
                let s = old_dict
                    .get(a.slots[0] as usize)
                    .ok_or_else(|| ref130_encoding("dict_stand", "slot_oob"))?;
                set_pool.insert(s.clone());
            }
        }
    }
    for g in new_atoms {
        if touched.contains(&g.tile) {
            for a in &g.atoms {
                let s = new_dict
                    .get(a.slots[0] as usize)
                    .ok_or_else(|| ref130_encoding("dict_stand", "slot_oob"))?;
                set_pool.insert(s.clone());
            }
        }
    }
    let merged: Vec<Vec<StandId>> = set_pool.into_iter().collect();
    let idx_of: BTreeMap<&[StandId], u32> = merged
        .iter()
        .enumerate()
        .map(|(i, v)| (v.as_slice(), i as u32))
        .collect();

    let mut out_groups: BTreeMap<TileId, Vec<CoverageAtom>> = BTreeMap::new();
    for g in old_atoms {
        if !touched.contains(&g.tile) {
            let remapped = g
                .atoms
                .iter()
                .map(|a| {
                    let mut na = *a;
                    let key = old_dict[a.slots[0] as usize].as_slice();
                    na.slots[0] = idx_of[key];
                    na
                })
                .collect();
            out_groups.insert(g.tile, remapped);
        }
    }
    for g in new_atoms {
        if touched.contains(&g.tile) {
            let mut remapped: Vec<CoverageAtom> = g
                .atoms
                .iter()
                .map(|a| {
                    let mut na = *a;
                    let key = new_dict[a.slots[0] as usize].as_slice();
                    na.slots[0] = idx_of[key];
                    na
                })
                .collect();
            remapped.sort_by_key(|a| (a.cell.row, a.cell.col, a.idx));
            out_groups.insert(g.tile, remapped);
        }
    }
    let groups = out_groups
        .into_iter()
        .map(|(tile, atoms)| TileAtomGroup { tile, atoms })
        .collect();
    Ok((merged, groups))
}

fn apply_split_stand(
    artifact: &mut LandbaseArtifact,
    stand: &StandId,
    rec: &RecompiledTiles,
) -> Result<(), Refusal> {
    let old_stands: BTreeSet<StandId> = all_stands_in_dict(&artifact.tables).into_iter().collect();
    let stand_match: Vec<bool> = artifact
        .tables
        .dict_stand
        .iter()
        .map(|s| s.iter().any(|x| x == stand))
        .collect();
    let mut touched = BTreeSet::new();
    for g in &artifact.tables.atoms {
        if g.atoms
            .iter()
            .any(|a| stand_match.get(a.slots[0] as usize).copied().unwrap_or(false))
        {
            touched.insert(g.tile);
        }
    }
    if touched.is_empty() {
        return Err(ref130_encoding("atoms", "split_unknown_stand"));
    }
    if !touched.is_subset(&rec.tiles) {
        return Err(ref267("split_stand_tile_absent"));
    }
    if rec
        .replacement_tables
        .dict_stand
        .iter()
        .any(|grp| grp.iter().any(|x| x == stand))
    {
        return Err(ref130_encoding("dict_stand", "split_parent_still_present"));
    }

    let (merged_dict, merged_atoms) = merge_stand_dicts(
        &artifact.tables.dict_stand,
        &artifact.tables.atoms,
        &rec.replacement_tables.dict_stand,
        &rec.replacement_tables.atoms,
        &rec.tiles,
    )?;
    if merged_dict.iter().any(|grp| grp.iter().any(|x| x == stand)) {
        return Err(ref130_encoding("dict_stand", "split_parent_remaining"));
    }
    artifact.tables.dict_stand = merged_dict;
    artifact.tables.atoms = merged_atoms;
    artifact.tables.tile_sums = recompute_tile_sums(&artifact.tables.atoms);

    let parent_ref = UnitRef::Stand(stand.clone());
    // Splice coverage for touched tiles and drop parent stand.
    artifact
        .tables
        .coverage
        .retain(|c| !rec.tiles.contains(&c.cell.tile) && c.unit != parent_ref);
    for c in &rec.replacement_tables.coverage {
        if rec.tiles.contains(&c.cell.tile) {
            artifact.tables.coverage.push(c.clone());
        }
    }
    artifact
        .tables
        .coverage
        .sort_by(|a, b| a.unit.cmp(&b.unit).then_with(|| a.cell.cmp(&b.cell)));

    // Splice areas: drop parent stand and upsert replacement areas.
    let mut areas: BTreeMap<UnitRef, AreaGis> = artifact
        .tables
        .areas
        .drain(..)
        .filter(|r| r.unit != parent_ref)
        .map(|r| (r.unit, r.area))
        .collect();
    for r in &rec.replacement_tables.areas {
        if r.unit == parent_ref {
            return Err(ref130_encoding("areas", "split_parent_area_present"));
        }
        areas.insert(r.unit.clone(), r.area.clone());
    }
    artifact.tables.areas = areas
        .into_iter()
        .map(|(unit, area)| AreaRow { unit, area })
        .collect();

    // Splice footprints: remove obsolete parent-only footprint if unused, upsert replacement rows,
    // and enforce B3D-WP-04-106 (one ExactFaces footprints row per new child stand).
    let used_opening_fps: BTreeSet<Digest32> = artifact
        .tables
        .openings
        .iter()
        .map(|o| o.footprint.atoms)
        .chain(
            artifact
                .tables
                .external_openings
                .iter()
                .map(|o| o.footprint.atoms),
        )
        .collect();
    let mut fp_map: BTreeMap<Digest32, FootprintRow> = artifact
        .tables
        .footprints
        .drain(..)
        .filter(|f| {
            let on_touched = f.atom_keys.iter().any(|(c, _)| rec.tiles.contains(&c.tile));
            !on_touched || used_opening_fps.contains(&f.atoms)
        })
        .map(|f| (f.atoms, f))
        .collect();
    for f in &rec.replacement_tables.footprints {
        fp_map.insert(f.atoms, f.clone());
    }
    artifact.tables.footprints = fp_map.into_values().collect();

    let new_stands = all_stands_in_dict(&artifact.tables);
    let mut child_count = 0usize;
    for s in &new_stands {
        if !old_stands.contains(s) {
            child_count += 1;
            let keys = unit_atom_keys(&artifact.tables, &UnitRef::Stand(s.clone()));
            let digest = footprint_atoms_digest(&keys);
            let mut fids = Vec::with_capacity(keys.len());
            for &(c, idx) in &keys {
                fids.push(
                    FaceId::new(c, idx)
                        .map_err(|_| ref130_encoding("footprints", "invalid_face_id"))?,
                );
            }
            let fdig = footprint_faces_digest(&fids);
            let ok = artifact.tables.footprints.iter().any(|row| {
                row.atoms == digest
                    && row.atom_keys == keys
                    && row.granularity == FootprintGranularity::ExactFaces { faces: fdig }
            });
            if !ok {
                return Err(ref130_encoding("footprints", "split_child_missing_exact_faces"));
            }
        }
    }
    if child_count < 2 {
        return Err(ref130_encoding("dict_stand", "split_requires_two_children"));
    }

    // Splice face_incidence on touched tiles.
    artifact.tables.face_incidence.retain(|fi| {
        !rec.tiles.contains(&fi.a.key().0.tile) && !rec.tiles.contains(&fi.b.key().0.tile)
    });
    for fi in &rec.replacement_tables.face_incidence {
        if rec.tiles.contains(&fi.a.key().0.tile) || rec.tiles.contains(&fi.b.key().0.tile) {
            artifact.tables.face_incidence.push(fi.clone());
        }
    }
    artifact
        .tables
        .face_incidence
        .sort_by(|x, y| (x.a, x.b, x.edition.0.as_str()).cmp(&(y.a, y.b, y.edition.0.as_str())));

    // Splice adjacency, knownness, unit_terrain, stand_site.
    artifact
        .tables
        .adjacency
        .retain(|a| a.a != parent_ref && a.b != parent_ref);
    for a in &rec.replacement_tables.adjacency {
        if !artifact
            .tables
            .adjacency
            .iter()
            .any(|x| x.a == a.a && x.b == a.b)
        {
            artifact.tables.adjacency.push(a.clone());
        }
    }
    artifact
        .tables
        .adjacency
        .sort_by(|x, y| x.a.cmp(&y.a).then_with(|| x.b.cmp(&y.b)));

    let mut kn: BTreeMap<UnitRef, crate::manifest::Knownness> = artifact
        .tables
        .knownness
        .drain(..)
        .filter(|r| r.unit != parent_ref)
        .map(|r| (r.unit.clone(), r))
        .collect();
    for r in &rec.replacement_tables.knownness {
        if r.unit != parent_ref {
            kn.insert(r.unit.clone(), r.clone());
        }
    }
    artifact.tables.knownness = kn.into_values().collect();

    let mut ut: BTreeMap<UnitRef, crate::terrain::UnitTerrain> = artifact
        .tables
        .unit_terrain
        .drain(..)
        .filter(|r| r.unit != parent_ref)
        .map(|r| (r.unit.clone(), r))
        .collect();
    for r in &rec.replacement_tables.unit_terrain {
        if r.unit != parent_ref {
            ut.insert(r.unit.clone(), r.clone());
        }
    }
    artifact.tables.unit_terrain = ut.into_values().collect();

    let mut ss: BTreeMap<StandId, crate::terrain::StandSite> = artifact
        .tables
        .stand_site
        .drain(..)
        .filter(|r| r.stand != *stand)
        .map(|r| (r.stand.clone(), r))
        .collect();
    for r in &rec.replacement_tables.stand_site {
        if r.stand != *stand {
            ss.insert(r.stand.clone(), r.clone());
        }
    }
    artifact.tables.stand_site = ss.into_values().collect();

    if !rec.replacement_tables.harvest_units.is_empty() {
        artifact.tables.harvest_units = rec.replacement_tables.harvest_units.clone();
        artifact.tables.unit_formation = rec.replacement_tables.unit_formation.clone();
        artifact.tables.unit_shape = rec.replacement_tables.unit_shape.clone();
    } else if !artifact.tables.harvest_units.is_empty() {
        let ppm = artifact.manifest.tolerances[2];
        let producer = artifact.manifest.producer.clone();
        let defs = default_units(&new_stands);
        artifact.tables.harvest_units = defs
            .iter()
            .enumerate()
            .map(|(i, (st, _))| {
                let cm2 = stand_union_area_cm2(&artifact.tables, st)?;
                Ok(HarvestUnit {
                    id: UnitId(i as u32),
                    stands: st.clone(),
                    area: make_area_gis(cm2, ppm, &producer),
                })
            })
            .collect::<Result<Vec<_>, Refusal>>()?;
        artifact.tables.unit_formation = defs
            .into_iter()
            .enumerate()
            .map(|(i, (_, form))| UnitFormation {
                unit: UnitId(i as u32),
                source: form,
            })
            .collect();
    }
    if let Some(tr) = &rec.replacement_transforms {
        artifact.manifest.transforms = tr.clone();
    }
    Ok(())
}

fn apply_replace_source(
    artifact: &mut LandbaseArtifact,
    input: &SourceInput,
    rec: &RecompiledTiles,
) -> Result<(), Refusal> {
    let Some(pos) = artifact
        .manifest
        .inputs
        .iter()
        .position(|s| s.source == input.source)
    else {
        return Err(ref130_encoding("manifest", "replace_source_not_in_base"));
    };
    let old = &artifact.manifest.inputs[pos];
    if old.vintage == input.vintage && old.sha256 == input.sha256 {
        return Err(ref130_encoding("manifest", "replace_source_unchanged"));
    }

    let stored_tiles: BTreeSet<TileId> = artifact.tables.atoms.iter().map(|g| g.tile).collect();
    if !stored_tiles.is_subset(&rec.tiles) {
        return Err(ref267("replace_source_tile_absent"));
    }

    artifact.manifest.inputs[pos] = input.clone();
    artifact.manifest.inputs.sort_by(|a, b| {
        (a.source.0.0, a.sha256.0, a.vintage.year, a.vintage.edition.as_str()).cmp(&(
            b.source.0.0,
            b.sha256.0,
            b.vintage.year,
            b.vintage.edition.as_str(),
        ))
    });
    if let Some(tr) = &rec.replacement_transforms {
        artifact.manifest.transforms = tr.clone();
    }
    if let Some(sub) = rec.terrain_subgrid_m {
        artifact.manifest.terrain_subgrid_m = Some(sub);
    }

    // When replacement_tables covers all stored tiles and carries atoms, replace tables wholesale;
    // otherwise splice only the non-empty derived tables (e.g. terrain/opening vintage refresh).
    if !rec.replacement_tables.atoms.is_empty() {
        artifact.tables = rec.replacement_tables.clone();
    } else {
        if !rec.replacement_tables.cell_terrain.is_empty() {
            artifact.tables.cell_terrain = rec.replacement_tables.cell_terrain.clone();
        }
        if !rec.replacement_tables.unit_terrain.is_empty() {
            artifact.tables.unit_terrain = rec.replacement_tables.unit_terrain.clone();
        }
        if !rec.replacement_tables.stand_site.is_empty() {
            artifact.tables.stand_site = rec.replacement_tables.stand_site.clone();
        }
        if !rec.replacement_tables.openings.is_empty() {
            artifact.tables.openings = rec.replacement_tables.openings.clone();
        }
        if !rec.replacement_tables.external_openings.is_empty() {
            artifact.tables.external_openings = rec.replacement_tables.external_openings.clone();
        }
        if !rec.replacement_tables.knownness.is_empty() {
            artifact.tables.knownness = rec.replacement_tables.knownness.clone();
        }
        if !rec.replacement_tables.footprints.is_empty() {
            artifact.tables.footprints = rec.replacement_tables.footprints.clone();
        }
        if !rec.replacement_tables.receipts.is_empty() {
            artifact.tables.receipts = rec.replacement_tables.receipts.clone();
        }
        if !rec.replacement_tables.transforms.is_empty() {
            artifact.tables.transforms = rec.replacement_tables.transforms.clone();
        }
    }
    Ok(())
}

/// Compile an ordered `AmendOp` list against immutable `base`, producing a new sealed `FMT-LB-1`
/// artifact with an out-of-root `amendment` trailer (`BD-140`, `ADR-LB-05`, `B3D-WP-04-50`..`-53`).
///
/// Checks stale base (`FFOREST-REF-135`, exit `6`), applies ops strictly in list order, enforces
/// producer invariance (`FFOREST-REF-119`, exit `3`) and missing replacement tiles
/// (`FFOREST-REF-267`, exit `8`), seals via [`encode`], and verifies via [`load`] before returning.
pub fn apply(
    base: &Landbase,
    ops: &[AmendOp],
    index: &[LandbaseAmendment],
    recompiled: Option<&RecompiledTiles>,
    world: &WorldKind,
) -> Result<Amended, Refusal> {
    let entries: Vec<SupersessionEntry> = index
        .iter()
        .cloned()
        .map(|amendment| SupersessionEntry {
            amendment,
            state: AmendState::Current,
        })
        .collect();
    apply_with_states(base, ops, &entries, recompiled, world)
}

/// Variant of [`apply`] taking state-tagged [`SupersessionEntry`] rows so
/// [`AmendState::Quarantined`] amendments never supersede `base` or become `head`
/// (`B3D-WP-04-51`, `-53`).
pub fn apply_with_states(
    base: &Landbase,
    ops: &[AmendOp],
    index: &[SupersessionEntry],
    recompiled: Option<&RecompiledTiles>,
    world: &WorldKind,
) -> Result<Amended, Refusal> {
    // Step 1: Reject stale base (135, exit 6, retryable, naming unique non-quarantined head).
    let current = head_with_states(index, base.id());
    if current != *base.id() {
        return Err(refuse_135(&current));
    }

    if ops.is_empty() {
        return Err(ref130_encoding("amend", "empty_op_list"));
    }

    let body = AmendmentBody {
        base: *base.id(),
        ops: ops.to_vec(),
    };
    let ops_digest = body.ops_digest();

    // Clone base manifest & tables into fresh candidate (base stays 100% immutable).
    let mut candidate = LandbaseArtifact {
        manifest: base.manifest().clone(),
        tables: base.tables().clone(),
        amendment: None,
    };
    // Clear load-filled FootprintRef.landbase so stored forms stay canonical.
    for o in &mut candidate.tables.openings {
        o.footprint.landbase = LandbaseId(Digest32([0; 32]));
    }
    for o in &mut candidate.tables.external_openings {
        o.footprint.landbase = LandbaseId(Digest32([0; 32]));
    }

    // Step 2: Apply ops strictly in order.
    for op in ops {
        let rec = if op.needs_recompiled_tiles() {
            Some(check_recompiled_provenance(base, recompiled)?)
        } else {
            recompiled
        };
        match op {
            AmendOp::MergeStands(stands) => {
                apply_merge_stands(&mut candidate, stands, ops_digest)?;
            }
            AmendOp::AddOpening(opening) => {
                apply_add_opening(&mut candidate, opening, rec)?;
            }
            AmendOp::ReclassifyOpening {
                unit,
                kind,
                evidence,
            } => {
                apply_reclassify_opening(&mut candidate, unit, kind, evidence)?;
            }
            AmendOp::RefineFace { face, map, .. } => {
                apply_refine_face(
                    &mut candidate,
                    op,
                    *face,
                    map,
                    rec.expect("checked needs_recompiled_tiles"),
                )?;
            }
            AmendOp::AddTerrainTile(tile) => {
                apply_add_terrain_tile(
                    &mut candidate,
                    *tile,
                    rec.expect("checked needs_recompiled_tiles"),
                )?;
            }
            AmendOp::SplitStand { stand, .. } => {
                apply_split_stand(
                    &mut candidate,
                    stand,
                    rec.expect("checked needs_recompiled_tiles"),
                )?;
            }
            AmendOp::ReplaceSource(input) => {
                apply_replace_source(
                    &mut candidate,
                    input,
                    rec.expect("checked needs_recompiled_tiles"),
                )?;
            }
        }
    }

    // Step 3 & 4: Compute root (excluding trailer), reject no-op base == result, attach trailer,
    // encode via BD-121 codec, and verify via BD-122 load before returning.
    let result = try_root(&candidate)?;
    if result == *base.id() {
        return Err(ref130_trailer("base_equals_result"));
    }
    let amendment = LandbaseAmendment {
        base: *base.id(),
        ops: ops.to_vec(),
        result,
    };
    candidate.amendment = Some(amendment.clone());
    let sealed = encode(&candidate)?;
    let _verified = load(&sealed.bytes, &sealed.id)?;

    // Step 5: Real-world boundary/legal-area amendments enter quarantine (B3D-WP-04-53).
    let state = if matches!(world, WorldKind::Real { .. })
        && ops.iter().any(|op| op.is_boundary_or_legal_area(base))
    {
        AmendState::Quarantined
    } else {
        AmendState::Current
    };

    Ok(Amended {
        sealed,
        amendment,
        state,
    })
}

/// Classification of a unit between two sealed Landbases (`B3D-WP-04-52`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum UnitChangeKind {
    Added,
    Removed,
    Changed,
    Unchanged,
}

impl UnitChangeKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Added => "Added",
            Self::Removed => "Removed",
            Self::Changed => "Changed",
            Self::Unchanged => "Unchanged",
        }
    }
}

/// Per-unit entry in [`LandbaseDiff`] carrying `AreaGis` facts (no claim bodies; `B3D-WP-04-52`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitChange {
    pub unit: UnitRef,
    pub kind: UnitChangeKind,
    pub area_a: Option<AreaGis>,
    pub area_b: Option<AreaGis>,
}

/// Per-harvest-unit entry in [`LandbaseDiff`] tracking stand-union additions/removals/changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestUnitChange {
    pub stands: Vec<StandId>,
    pub unit_a: Option<UnitId>,
    pub unit_b: Option<UnitId>,
    pub kind: UnitChangeKind,
    pub area_a: Option<AreaGis>,
    pub area_b: Option<AreaGis>,
}

/// Deterministic structural diff between two sealed Landbases (`BD-140`, `B3D-WP-04-52`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseDiff {
    pub a: LandbaseId,
    pub b: LandbaseId,
    /// Ordered `FMT-LBAMEND-1` ops digests from `a` to `b` along `index` (empty when unrelated).
    pub path: Vec<Digest32>,
    /// Sorted by [`UnitRef`].
    pub units: Vec<UnitChange>,
    /// Sorted by member `StandId` list.
    pub harvest_units: Vec<HarvestUnitChange>,
    /// `(table_key, added, removed)` sorted by table key (only tables with nonzero delta).
    pub rows: Vec<(String, u64, u64)>,
}

impl LandbaseDiff {
    /// Encode as canonical P-8 JSON value for inspection and probe output.
    pub fn to_p8_value(&self) -> Value {
        let units_v = self
            .units
            .iter()
            .map(|u| {
                obj([
                    (
                        "area_a_cm2",
                        u.area_a
                            .as_ref()
                            .map_or(Value::Null, |a| Value::Int(a.area.mantissa)),
                    ),
                    (
                        "area_b_cm2",
                        u.area_b
                            .as_ref()
                            .map_or(Value::Null, |a| Value::Int(a.area.mantissa)),
                    ),
                    ("kind", Value::str(u.kind.as_str())),
                    ("unit", Value::str(format_unit_ref(&u.unit))),
                ])
            })
            .collect();
        let hu_v = self
            .harvest_units
            .iter()
            .map(|h| {
                obj([
                    (
                        "area_a_cm2",
                        h.area_a
                            .as_ref()
                            .map_or(Value::Null, |a| Value::Int(a.area.mantissa)),
                    ),
                    (
                        "area_b_cm2",
                        h.area_b
                            .as_ref()
                            .map_or(Value::Null, |a| Value::Int(a.area.mantissa)),
                    ),
                    ("kind", Value::str(h.kind.as_str())),
                    (
                        "stands",
                        Value::Array(h.stands.iter().map(|s| Value::str(s.as_str())).collect()),
                    ),
                ])
            })
            .collect();
        let rows_v = self
            .rows
            .iter()
            .map(|(k, add, rem)| {
                obj([
                    ("added", Value::Int(i128::from(*add))),
                    ("removed", Value::Int(i128::from(*rem))),
                    ("table", Value::str(k)),
                ])
            })
            .collect();
        obj([
            ("a", Value::str(self.a.0.to_hex())),
            ("b", Value::str(self.b.0.to_hex())),
            ("harvest_units", Value::Array(hu_v)),
            (
                "path",
                Value::Array(self.path.iter().map(|d| Value::str(d.to_hex())).collect()),
            ),
            ("rows", Value::Array(rows_v)),
            ("units", Value::Array(units_v)),
        ])
    }

    /// Encode as canonical P-8 JSON bytes.
    pub fn to_p8(&self) -> Vec<u8> {
        canonical::encode(&self.to_p8_value()).expect("LandbaseDiff P-8 JSON")
    }
}

fn find_path(index: &[LandbaseAmendment], a: LandbaseId, b: LandbaseId) -> Vec<Digest32> {
    if a == b {
        return Vec::new();
    }
    let mut cur = a;
    let mut path = Vec::new();
    let mut seen = BTreeSet::new();
    seen.insert(cur);
    while let Some(step) = index.iter().find(|r| r.base == cur) {
        path.push(step.ops_digest());
        if step.result == b {
            return path;
        }
        if !seen.insert(step.result) {
            break;
        }
        cur = step.result;
    }
    Vec::new()
}

fn collect_unit_keys(lb: &Landbase) -> BTreeSet<UnitRef> {
    let t = lb.tables();
    let mut set = BTreeSet::new();
    for r in &t.areas {
        set.insert(r.unit.clone());
    }
    for r in &t.coverage {
        set.insert(r.unit.clone());
    }
    for r in &t.openings {
        set.insert(r.unit.clone());
    }
    for r in &t.unit_terrain {
        set.insert(r.unit.clone());
    }
    for r in &t.knownness {
        set.insert(r.unit.clone());
    }
    for r in &t.adjacency {
        set.insert(r.a.clone());
        set.insert(r.b.clone());
    }
    for r in &t.stand_site {
        set.insert(UnitRef::Stand(r.stand.clone()));
    }
    set
}

fn unit_atom_multiset(lb: &Landbase, u: &UnitRef) -> Vec<(CellId, u16, u32)> {
    let t = lb.tables();
    let (slot, matches): (usize, Vec<bool>) = match u {
        UnitRef::Stand(id) => (
            0,
            t.dict_stand
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Parcel(id) => (
            1,
            t.dict_parcel
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Smz(id) => (
            2,
            t.dict_smz
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Soil(id) => (
            3,
            t.dict_soil
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::Road(id) => (
            4,
            t.dict_road
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
        UnitRef::ExternalOpening(id) => (
            5,
            t.dict_external_opening
                .iter()
                .map(|s| s.iter().any(|x| x == id))
                .collect(),
        ),
    };
    let mut out = Vec::new();
    for g in &t.atoms {
        for a in &g.atoms {
            if matches.get(a.slots[slot] as usize).copied().unwrap_or(false) {
                out.push((a.cell, a.idx, a.area_cm2));
            }
        }
    }
    out.sort();
    out
}

fn normalized_area_sig(a: &AreaGis) -> (i128, i128, u8) {
    let tag = match a.class {
        EvidenceClass::Derived => 0,
        EvidenceClass::Transferred { .. } => 1,
        _ => 2,
    };
    (a.area.mantissa, a.bound.mantissa, tag)
}

fn normalized_openings_for(lb: &Landbase, u: &UnitRef) -> Vec<String> {
    let mut out: Vec<String> = lb
        .tables()
        .openings
        .iter()
        .filter(|o| &o.unit == u)
        .map(|o| {
            let mut copy = o.clone();
            copy.footprint.landbase = LandbaseId(Digest32([0; 32]));
            format!("{copy:?}")
        })
        .collect();
    out.sort();
    out
}

fn stand_hu_group(lb: &Landbase, s: &StandId) -> Option<Vec<StandId>> {
    lb.tables()
        .harvest_units
        .iter()
        .find(|hu| hu.stands.iter().any(|x| x == s))
        .map(|hu| {
            let mut v = hu.stands.clone();
            v.sort();
            v
        })
}

fn unit_fingerprint_eq(a: &Landbase, b: &Landbase, u: &UnitRef) -> bool {
    if unit_atom_multiset(a, u) != unit_atom_multiset(b, u) {
        return false;
    }
    let aa = a
        .tables()
        .areas
        .iter()
        .find(|r| &r.unit == u)
        .map(|r| normalized_area_sig(&r.area));
    let ab = b
        .tables()
        .areas
        .iter()
        .find(|r| &r.unit == u)
        .map(|r| normalized_area_sig(&r.area));
    if aa != ab {
        return false;
    }
    if normalized_openings_for(a, u) != normalized_openings_for(b, u) {
        return false;
    }
    let uta = a.tables().unit_terrain.iter().find(|r| &r.unit == u);
    let utb = b.tables().unit_terrain.iter().find(|r| &r.unit == u);
    if uta != utb {
        return false;
    }
    let kna = a.tables().knownness.iter().find(|r| &r.unit == u);
    let knb = b.tables().knownness.iter().find(|r| &r.unit == u);
    if kna != knb {
        return false;
    }
    let adja: Vec<_> = a
        .tables()
        .adjacency
        .iter()
        .filter(|r| &r.a == u || &r.b == u)
        .collect();
    let adjb: Vec<_> = b
        .tables()
        .adjacency
        .iter()
        .filter(|r| &r.a == u || &r.b == u)
        .collect();
    if adja != adjb {
        return false;
    }
    if let UnitRef::Stand(s) = u {
        let ssa = a.tables().stand_site.iter().find(|r| &r.stand == s);
        let ssb = b.tables().stand_site.iter().find(|r| &r.stand == s);
        if ssa != ssb {
            return false;
        }
        // Only treat stand harvest-unit membership as changed when a stand's member group changed
        // (treating absent harvest_units row as implicit single-stand `[s]`).
        let ga = stand_hu_group(a, s).unwrap_or_else(|| vec![s.clone()]);
        let gb = stand_hu_group(b, s).unwrap_or_else(|| vec![s.clone()]);
        if ga != gb {
            return false;
        }
    }
    true
}

fn multiset_delta(xs: Vec<String>, ys: Vec<String>) -> (u64, u64) {
    let mut ca: BTreeMap<String, u64> = BTreeMap::new();
    let mut cb: BTreeMap<String, u64> = BTreeMap::new();
    for x in xs {
        *ca.entry(x).or_insert(0) += 1;
    }
    for y in ys {
        *cb.entry(y).or_insert(0) += 1;
    }
    let mut added = 0u64;
    let mut removed = 0u64;
    for (k, va) in &ca {
        let vb = cb.get(k).copied().unwrap_or(0);
        if *va > vb {
            removed += *va - vb;
        }
    }
    for (k, vb) in &cb {
        let va = ca.get(k).copied().unwrap_or(0);
        if *vb > va {
            added += *vb - va;
        }
    }
    (added, removed)
}

fn table_row_tokens(t: &Tables, key: &str) -> Vec<String> {
    match key {
        "adjacency" => t.adjacency.iter().map(|r| format!("{r:?}")).collect(),
        "areas" => t
            .areas
            .iter()
            .map(|r| format!("{:?}:{:?}", r.unit, normalized_area_sig(&r.area)))
            .collect(),
        "atoms" => t
            .atoms
            .iter()
            .flat_map(|g| g.atoms.iter().map(move |a| format!("{:?}:{a:?}", g.tile)))
            .collect(),
        "cell_terrain" => t.cell_terrain.iter().map(|r| format!("{r:?}")).collect(),
        "certificates" => t.certificates.iter().map(|r| format!("{r:?}")).collect(),
        "coverage" => t.coverage.iter().map(|r| format!("{r:?}")).collect(),
        "crossings" => t.crossings.iter().map(|r| format!("{r:?}")).collect(),
        "dict_external_opening" => t
            .dict_external_opening
            .iter()
            .map(|r| format!("{r:?}"))
            .collect(),
        "dict_parcel" => t.dict_parcel.iter().map(|r| format!("{r:?}")).collect(),
        "dict_road" => t.dict_road.iter().map(|r| format!("{r:?}")).collect(),
        "dict_smz" => t.dict_smz.iter().map(|r| format!("{r:?}")).collect(),
        "dict_soil" => t.dict_soil.iter().map(|r| format!("{r:?}")).collect(),
        "dict_stand" => t.dict_stand.iter().map(|r| format!("{r:?}")).collect(),
        "external_openings" => t
            .external_openings
            .iter()
            .map(|r| {
                let mut c = r.clone();
                c.footprint.landbase = LandbaseId(Digest32([0; 32]));
                format!("{c:?}")
            })
            .collect(),
        "face_incidence" => t.face_incidence.iter().map(|r| format!("{r:?}")).collect(),
        "footprints" => t.footprints.iter().map(|r| format!("{r:?}")).collect(),
        "fuel_connectivity" => t
            .fuel_connectivity
            .iter()
            .map(|r| format!("{r:?}"))
            .collect(),
        "harvest_units" => t
            .harvest_units
            .iter()
            .map(|r| {
                format!(
                    "{:?}:{:?}:{:?}",
                    r.id,
                    r.stands,
                    normalized_area_sig(&r.area)
                )
            })
            .collect(),
        "knownness" => t.knownness.iter().map(|r| format!("{r:?}")).collect(),
        "market_attach" => t.market_attach.iter().map(|r| format!("{r:?}")).collect(),
        "network_edges" => t.network_edges.iter().map(|r| format!("{r:?}")).collect(),
        "node_cell" => t.node_cell.iter().map(|r| format!("{r:?}")).collect(),
        "openings" => t
            .openings
            .iter()
            .map(|r| {
                let mut c = r.clone();
                c.footprint.landbase = LandbaseId(Digest32([0; 32]));
                format!("{c:?}")
            })
            .collect(),
        "receipts" => t.receipts.iter().map(|r| format!("{r:?}")).collect(),
        "route_gaps" => t.route_gaps.iter().map(|r| format!("{r:?}")).collect(),
        "route_provenance" => t
            .route_provenance
            .iter()
            .map(|r| format!("{r:?}"))
            .collect(),
        "routes" => t.routes.iter().map(|r| format!("{r:?}")).collect(),
        "stand_site" => t.stand_site.iter().map(|r| format!("{r:?}")).collect(),
        "tile_sums" => t.tile_sums.iter().map(|r| format!("{r:?}")).collect(),
        "transforms" => t.transforms.iter().map(|r| format!("{r:?}")).collect(),
        "unit_access" => t.unit_access.iter().map(|r| format!("{r:?}")).collect(),
        "unit_formation" => t.unit_formation.iter().map(|r| format!("{r:?}")).collect(),
        "unit_shape" => t.unit_shape.iter().map(|r| format!("{r:?}")).collect(),
        "unit_terrain" => t.unit_terrain.iter().map(|r| format!("{r:?}")).collect(),
        _ => Vec::new(),
    }
}

/// Compute a deterministic structural diff between `a` and `b` using `index` for the
/// amendment path (`BD-140`, `B3D-WP-04-52`). Unrelated artifacts produce `path = []` and compare
/// unit-by-unit on atom multisets and table rows.
pub fn diff(a: &Landbase, b: &Landbase, index: &[LandbaseAmendment]) -> LandbaseDiff {
    let path = find_path(index, *a.id(), *b.id());
    let keys_a = collect_unit_keys(a);
    let keys_b = collect_unit_keys(b);
    let all_keys: BTreeSet<UnitRef> = keys_a.union(&keys_b).cloned().collect();

    let mut units = Vec::with_capacity(all_keys.len());
    for u in all_keys {
        let in_a = keys_a.contains(&u);
        let in_b = keys_b.contains(&u);
        let area_a = a
            .tables()
            .areas
            .iter()
            .find(|r| r.unit == u)
            .map(|r| r.area.clone());
        let area_b = b
            .tables()
            .areas
            .iter()
            .find(|r| r.unit == u)
            .map(|r| r.area.clone());
        let kind = match (in_a, in_b) {
            (false, true) => UnitChangeKind::Added,
            (true, false) => UnitChangeKind::Removed,
            (true, true) => {
                if unit_fingerprint_eq(a, b, &u) {
                    UnitChangeKind::Unchanged
                } else {
                    UnitChangeKind::Changed
                }
            }
            (false, false) => unreachable!(),
        };
        units.push(UnitChange {
            unit: u,
            kind,
            area_a,
            area_b,
        });
    }

    // Compare harvest units keyed by their sorted StandId member lists.
    let mut hu_a: BTreeMap<Vec<StandId>, &HarvestUnit> = BTreeMap::new();
    for h in &a.tables().harvest_units {
        let mut st = h.stands.clone();
        st.sort();
        hu_a.insert(st, h);
    }
    let mut hu_b: BTreeMap<Vec<StandId>, &HarvestUnit> = BTreeMap::new();
    for h in &b.tables().harvest_units {
        let mut st = h.stands.clone();
        st.sort();
        hu_b.insert(st, h);
    }
    let all_hu: BTreeSet<Vec<StandId>> = hu_a.keys().chain(hu_b.keys()).cloned().collect();
    let mut harvest_units = Vec::with_capacity(all_hu.len());
    for st in all_hu {
        match (hu_a.get(&st), hu_b.get(&st)) {
            (None, Some(hb)) => harvest_units.push(HarvestUnitChange {
                stands: st,
                unit_a: None,
                unit_b: Some(hb.id),
                kind: UnitChangeKind::Added,
                area_a: None,
                area_b: Some(hb.area.clone()),
            }),
            (Some(ha), None) => harvest_units.push(HarvestUnitChange {
                stands: st,
                unit_a: Some(ha.id),
                unit_b: None,
                kind: UnitChangeKind::Removed,
                area_a: Some(ha.area.clone()),
                area_b: None,
            }),
            (Some(ha), Some(hb)) => {
                let kind = if normalized_area_sig(&ha.area) == normalized_area_sig(&hb.area) {
                    UnitChangeKind::Unchanged
                } else {
                    UnitChangeKind::Changed
                };
                harvest_units.push(HarvestUnitChange {
                    stands: st,
                    unit_a: Some(ha.id),
                    unit_b: Some(hb.id),
                    kind,
                    area_a: Some(ha.area.clone()),
                    area_b: Some(hb.area.clone()),
                });
            }
            (None, None) => unreachable!(),
        }
    }

    let mut rows = Vec::new();
    for &key in &TABLE_KEYS {
        let (added, removed) = multiset_delta(
            table_row_tokens(a.tables(), key),
            table_row_tokens(b.tables(), key),
        );
        if added > 0 || removed > 0 {
            rows.push((key.to_owned(), added, removed));
        }
    }

    LandbaseDiff {
        a: *a.id(),
        b: *b.id(),
        path,
        units,
        harvest_units,
        rows,
    }
}

/// Renumber [`FaceId`] values across `atoms`, `face_incidence`, `footprints`, and `openings`
/// according to `renumber` (`B3D-WP-04-114` canonical equivalence check after `RefineFace`).
pub fn canonicalize_face_ids(tables: &Tables, renumber: &BTreeMap<FaceId, FaceId>) -> Tables {
    let mut out = tables.clone();
    let map_fid = |f: FaceId| renumber.get(&f).copied().unwrap_or(f);

    for g in &mut out.atoms {
        for a in &mut g.atoms {
            if let Ok(fid) = FaceId::new(a.cell, a.idx) {
                let (_, new_idx) = map_fid(fid).key();
                a.idx = new_idx;
            }
        }
        g.atoms.sort_by_key(|a| (a.cell.row, a.cell.col, a.idx));
    }

    for fi in &mut out.face_incidence {
        let na = map_fid(fi.a);
        let nb = map_fid(fi.b);
        if na <= nb {
            fi.a = na;
            fi.b = nb;
        } else {
            fi.a = nb;
            fi.b = na;
            fi.bearing_ddeg = fi.bearing_ddeg.map(|d| (d + 1800) % 3600);
        }
    }
    out.face_incidence
        .sort_by(|x, y| (x.a, x.b, x.edition.0.as_str()).cmp(&(y.a, y.b, y.edition.0.as_str())));

    let mut digest_remap: BTreeMap<Digest32, (Digest32, FootprintGranularity)> = BTreeMap::new();
    for fp in &mut out.footprints {
        let old_atoms = fp.atoms;
        let mut new_keys: Vec<(CellId, u16)> = fp
            .atom_keys
            .iter()
            .map(|&(c, idx)| {
                FaceId::new(c, idx)
                    .map(|f| map_fid(f).key())
                    .unwrap_or((c, idx))
            })
            .collect();
        new_keys.sort();
        let mut new_fids: Vec<FaceId> = fp.face_ids.iter().map(|&f| map_fid(f)).collect();
        new_fids.sort();
        let new_atoms = footprint_atoms_digest(&new_keys);
        let new_faces = footprint_faces_digest(&new_fids);
        let new_gran = match fp.granularity {
            FootprintGranularity::ExactFaces { .. } => {
                FootprintGranularity::ExactFaces { faces: new_faces }
            }
            FootprintGranularity::ConservativeEnvelope { area_slack_cm2, .. } => {
                FootprintGranularity::ConservativeEnvelope {
                    faces: new_faces,
                    area_slack_cm2,
                }
            }
        };
        fp.atom_keys = new_keys;
        fp.face_ids = new_fids;
        fp.atoms = new_atoms;
        fp.granularity = new_gran;
        digest_remap.insert(old_atoms, (new_atoms, new_gran));
    }
    out.footprints.sort_by_key(|f| f.atoms);

    for o in &mut out.openings {
        if let Some(&(na, ng)) = digest_remap.get(&o.footprint.atoms) {
            o.footprint.atoms = na;
            o.footprint.granularity = ng;
        }
    }
    sort_canonical_openings(&mut out.openings);
    for o in &mut out.external_openings {
        if let Some(&(na, ng)) = digest_remap.get(&o.footprint.atoms) {
            o.footprint.atoms = na;
            o.footprint.granularity = ng;
        }
    }
    out
}

/// Evaluate trailer-backed [`fforest_claim::claim::support::AmendmentProof::unchanged`] for
/// `lb` (`BD-140`, `B3D-WP-04-49`).
pub(crate) fn trailer_unchanged(
    lb: &Landbase,
    from: LandbaseId,
    to: LandbaseId,
    unit: &fforest_claim::claim::support::SpatialSupport,
) -> fforest_core::units::Known<bool> {
    use fforest_claim::claim::support::SpatialSupport;
    use fforest_core::units::{Known, UnknownWhy};

    if from == to {
        return Known::Is(true);
    }
    let Some(amend) = lb.amendment() else {
        return Known::Unknown(UnknownWhy::NoEvidence);
    };
    if amend.base != from || amend.result != to {
        return Known::Unknown(UnknownWhy::NoEvidence);
    }

    let current_atoms = match unit {
        SpatialSupport::Cell(c) => lb.cell_atom_tuples(*c),
        SpatialSupport::Stand(s) => lb.unit_atom_tuples(0, s.as_str()),
        SpatialSupport::Parcel(p) => lb.unit_atom_tuples(1, p.as_str()),
        SpatialSupport::Smz(z) => lb.unit_atom_tuples(2, z.as_str()),
        SpatialSupport::Unit(id) => lb.harvest_unit_atom_tuples(*id),
        SpatialSupport::Ownership(_)
        | SpatialSupport::Basket(_)
        | SpatialSupport::County(_)
        | SpatialSupport::Region(_)
        | SpatialSupport::NonSpatial
        | SpatialSupport::FuzzedPoint(_)
        | SpatialSupport::SealedWorld { .. } => return Known::Unknown(UnknownWhy::NoEvidence),
    };

    // Removed unit (no atoms in `result`) is definitely changed -> Is(false).
    let Known::Is(atoms) = current_atoms else {
        return Known::Is(false);
    };
    if atoms.is_empty() {
        return Known::Is(false);
    }

    let current_faces: BTreeSet<(CellId, u16)> = atoms.iter().map(|&(c, idx, _)| (c, idx)).collect();
    for op in &amend.ops {
        match op {
            AmendOp::SplitStand { stand, .. } => {
                if let SpatialSupport::Stand(s) = unit
                    && s == stand
                {
                    return Known::Is(false);
                }
                if matches!(unit, SpatialSupport::Unit(_)) {
                    return Known::Is(false);
                }
            }
            AmendOp::MergeStands(stands) => match unit {
                SpatialSupport::Stand(s) if stands.iter().any(|m| m == s) => {
                    return Known::Is(false);
                }
                SpatialSupport::Unit(_) => return Known::Is(false),
                _ => {}
            },
            AmendOp::RefineFace { face, map, .. } => {
                let (pcell, _) = face.key();
                if let SpatialSupport::Cell(c) = unit
                    && *c == pcell
                {
                    return Known::Is(false);
                }
                if map
                    .children
                    .iter()
                    .any(|child| current_faces.contains(&child.key()))
                {
                    return Known::Is(false);
                }
            }
            AmendOp::ReplaceSource(_) => return Known::Is(false),
            AmendOp::AddOpening(_)
            | AmendOp::ReclassifyOpening { .. }
            | AmendOp::AddTerrainTile(_) => {}
        }
    }
    Known::Is(true)
}
