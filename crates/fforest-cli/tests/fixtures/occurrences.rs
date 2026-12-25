#![forbid(unsafe_code)]
//! `BD-306` fixture `OccurrenceStore` helper module (`crates/fforest-cli/tests/fixtures/occurrences.rs`).
//!
//! Shared test fixture backing `BD-306` retry/amend tests (`B3D-WP-09-63`).

pub use fforest_cli::occurrence::{FixtureOccurrenceStore, OccurrenceRecord, OccurrenceStore};
use fforest_core::authz::m1_subset::EffectState;
use fforest_core::ids::{Digest32, OccurrenceId};

/// Build a fixture store pre-seeded with one occurrence in `state`.
pub fn seeded_store(
    id: OccurrenceId,
    state: EffectState,
    intent_digest: Digest32,
    request_digest: Digest32,
) -> FixtureOccurrenceStore {
    let mut store = FixtureOccurrenceStore::new();
    store.seed_state(id, state, intent_digest, request_digest, b"{}".to_vec(), 0);
    store
}
