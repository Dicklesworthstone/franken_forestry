//! K0 rules from §7.4–7.5. An evidence label is not measurement authority.
pub mod calibration;
pub mod color;
pub mod conservation;
pub mod evidence;
pub mod interval;
pub mod provenance;
pub mod representation;
pub mod state;
pub mod support;

pub use evidence::EdgeKind;
pub use fforest_core::units::EvidenceClass;
pub use interval::{ClaimInterval, IntervalEnds, IntervalKind, IntervalScope};
pub use provenance::{
    PreparedProvenance, ProvenanceEdge, ProvenanceError, ProvenanceNode, ResolvedProvenance,
};
pub use representation::{ClaimShapeError, CodeClass, CodeClassTable, Representation};
pub use state::{AbsenceClass, KnowledgeState};
