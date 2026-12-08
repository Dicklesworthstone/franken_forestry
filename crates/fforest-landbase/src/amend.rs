//! Compiled Landbase amendment DTOs (`BD-120`, §13.4, `ADR-LB-05`).
//!
//! Amendments are compiled, never edited in place: an ordered [`AmendOp`] list applied to a base
//! [`LandbaseId`] produces a new [`LandbaseId`]. `Vec<AmendOp>` order is the semantic order.

use fforest_core::ids::{EvidenceRef, LandbaseId, SourceRef, StandId, TileId};

use crate::coverage::{FaceId, OpeningKind, OpeningRecord, UnitRef};
use crate::manifest::SourceInput;

/// Parent-to-children face map emitted by [`AmendOp::RefineFace`] (`FS-01`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AmendmentFaceMap {
    pub parent: FaceId,
    pub children: Vec<FaceId>,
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

/// Immutable compiled amendment trailer stored beside `FMT-LB-1` tables (`result` sits outside
/// the root preimage; §13.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandbaseAmendment {
    pub base: LandbaseId,
    pub ops: Vec<AmendOp>,
    pub result: LandbaseId,
}
