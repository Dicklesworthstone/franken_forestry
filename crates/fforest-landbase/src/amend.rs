//! Compiled Landbase amendment DTOs (`BD-120`, `BD-121`, §13.4, `ADR-LB-05`).
//!
//! Amendments are compiled, never edited in place: an ordered [`AmendOp`] list applied to a base
//! [`LandbaseId`] produces a new [`LandbaseId`]. `Vec<AmendOp>` order is the semantic order.

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{EvidenceRef, LandbaseId, SourceRef, StandId, TileId};

use crate::coverage::{FaceId, OpeningKind, OpeningRecord, UnitRef};
use crate::manifest::SourceInput;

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
