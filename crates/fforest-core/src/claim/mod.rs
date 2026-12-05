//! S0 claim-track contract (`fforest-core::claim`; §40.1 ADR-TRACK-01, BD-600).
//!
//! Additive post-freeze S0 addition (B3D-WP-18-04): carries `Track` and the pure
//! research-output boundary predicates consumed by M1–M4 cards, briefs, receipts,
//! reports, programs, and release rules.

pub mod track;

pub use track::{
    Track, TrackRecord, admit_as_authority_input, admit_as_gate_evidence, admit_realized,
    track_banner,
};
