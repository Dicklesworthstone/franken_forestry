//! K0 rules from §7.4–7.5. An evidence label is not measurement authority.
pub mod calibration;
pub mod evidence;
pub mod interval;
pub mod state;

pub use evidence::EdgeKind;
pub use fforest_core::units::EvidenceClass;
pub use interval::{ClaimInterval, IntervalEnds, IntervalKind, IntervalScope};
pub use state::{AbsenceClass, KnowledgeState};
