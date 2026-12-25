#![forbid(unsafe_code)]
//! §29.7 & `B3D-WP-09-63` occurrence-state trait and deterministic fixture store (`BD-306`,
//! Layer U).
//!
//! `fforest-cli` defines [`OccurrenceStore`] so the dispatcher reads effect occurrence state
//! and amends `Prepared` occurrences without depending on E-layer `fforest-effects` (which
//! would invert the layer graph) or `BD-246`'s Sim outbox (which adds its adapter here in
//! `fforest-cli`).

use fforest_core::authz::m1_subset::{EffectState, SendOutcome};
use fforest_core::ids::{Digest32, OccurrenceId, RegistryRef, TypedId, VerbId};
use fforest_core::refusal::{
    ArgName, Locator, Milestone, Refusal, StaleRef, VerbKind, VerbSpec, VerbTable,
};

/// Registered refusal code for same occurrence id with changed intent (`§28.14`, `BD-306`).
pub use fforest_core::refusal::REF_314;
use std::collections::BTreeMap;

/// Stored record for one idempotent effect occurrence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OccurrenceRecord {
    pub id: OccurrenceId,
    pub state: EffectState,
    pub intent_digest: Digest32,
    pub intent_history: Vec<Digest32>,
    pub request_digest: Digest32,
    pub stored_envelope_bytes: Vec<u8>,
    pub stored_exit: u8,
}

/// Occurrence-state store read by `fforest-cli::dispatch` (`B3D-WP-09-63`).
///
/// `amend_prepared` succeeds ONLY when the occurrence is in [`EffectState::Prepared`] and
/// refuses `FFOREST-REF-314` (exit 6) from [`EffectState::Reserved`] onward.
pub trait OccurrenceStore {
    fn state(&self, id: &OccurrenceId) -> Option<EffectState>;
    fn amend_prepared(&mut self, id: &OccurrenceId, intent_digest: Digest32)
        -> Result<(), Refusal>;
    fn record(&self, id: &OccurrenceId) -> Option<&OccurrenceRecord>;
    fn insert_new(&mut self, record: OccurrenceRecord);
}

/// Construct a catalogue-backed `FFOREST-REF-314` (exit 6) refusal with non-empty `stale_refs`
/// and `fix_cmd = fforest effect show <digest>` (`BD-306`, `§28.14`).
pub fn refusal_314_changed_intent(
    id: &OccurrenceId,
    expected_intent: Digest32,
    proposed_intent: Digest32,
) -> Refusal {
    let typed_id = TypedId::new(format!("OCC-{}", id.0.to_hex())).expect("valid OCC TypedId");
    let stale = StaleRef {
        id: typed_id,
        expected: expected_intent,
        current: proposed_intent,
    };
    let verbs = VerbTable::new(
        vec![VerbSpec {
            name: VerbId("effect show".to_owned()),
            milestone: Milestone::M2,
            kind: VerbKind::Read,
            args: vec![ArgName::new("<digest>").expect("arg")],
        }],
        Milestone::M2,
    )
    .expect("effect show verb table");
    Refusal::builder_with(
        REF_314,
        Locator::new("effect.intent").expect("locator"),
        RegistryRef("registries/refusals.toml#FFOREST-REF-314".to_owned()),
        &verbs,
    )
    .expect("registered 314")
    .held(
        "digest",
        TypedId::new(expected_intent.to_hex()).expect("digest held id"),
    )
    .expect("held digest")
    .stale(stale)
    .expect("stale")
    .build()
    .expect("build 314")
}

/// Deterministic in-memory fixture implementation of [`OccurrenceStore`] (`BD-306`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FixtureOccurrenceStore {
    entries: BTreeMap<OccurrenceId, OccurrenceRecord>,
}

impl FixtureOccurrenceStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Seed one occurrence at a given [`EffectState`] for testing retry/amend/reconcile rules.
    pub fn seed_state(
        &mut self,
        id: OccurrenceId,
        state: EffectState,
        intent_digest: Digest32,
        request_digest: Digest32,
        stored_envelope_bytes: Vec<u8>,
        stored_exit: u8,
    ) {
        self.entries.insert(
            id,
            OccurrenceRecord {
                id,
                state,
                intent_digest,
                intent_history: vec![intent_digest],
                request_digest,
                stored_envelope_bytes,
                stored_exit,
            },
        );
    }

    /// Snapshot digest of all stored entries for side-effect-free `--dry-run` checks.
    pub fn snapshot_count(&self) -> usize {
        self.entries.len()
    }
}

impl OccurrenceStore for FixtureOccurrenceStore {
    fn state(&self, id: &OccurrenceId) -> Option<EffectState> {
        self.entries.get(id).map(|r| r.state)
    }

    fn amend_prepared(
        &mut self,
        id: &OccurrenceId,
        intent_digest: Digest32,
    ) -> Result<(), Refusal> {
        let Some(entry) = self.entries.get_mut(id) else {
            return Err(refusal_314_changed_intent(id, Digest32([0; 32]), intent_digest));
        };
        match entry.state {
            EffectState::Prepared => {
                if entry.intent_digest != intent_digest {
                    entry.intent_digest = intent_digest;
                    entry.intent_history.push(intent_digest);
                }
                Ok(())
            }
            // Revoked or ConfirmedNotSent allows a new attempt (not in-place amend of Reserved+).
            EffectState::Revoked | EffectState::Reconciled(SendOutcome::ConfirmedNotSent) => {
                entry.state = EffectState::Prepared;
                entry.intent_digest = intent_digest;
                entry.intent_history.push(intent_digest);
                Ok(())
            }
            // Reserved through DispatchClaimed / Acknowledged / Unknown / ConfirmedSent refuse 314.
            EffectState::Reserved
            | EffectState::Released
            | EffectState::Committed
            | EffectState::DispatchClaimed
            | EffectState::Acknowledged
            | EffectState::Unknown
            | EffectState::Reconciled(SendOutcome::ConfirmedSent) => {
                Err(refusal_314_changed_intent(
                    id,
                    entry.intent_digest,
                    intent_digest,
                ))
            }
        }
    }

    fn record(&self, id: &OccurrenceId) -> Option<&OccurrenceRecord> {
        self.entries.get(id)
    }

    fn insert_new(&mut self, record: OccurrenceRecord) {
        self.entries.insert(record.id, record);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn fixture_store_contract() {
        let mut store = FixtureOccurrenceStore::new();
        let unknown_id = OccurrenceId(Digest32([0xfe; 32]));
        assert_eq!(store.state(&unknown_id), None);

        let all_states = [
            EffectState::Prepared,
            EffectState::Reserved,
            EffectState::Released,
            EffectState::Committed,
            EffectState::DispatchClaimed,
            EffectState::Acknowledged,
            EffectState::Unknown,
            EffectState::Reconciled(SendOutcome::ConfirmedSent),
            EffectState::Reconciled(SendOutcome::ConfirmedNotSent),
            EffectState::Revoked,
        ];

        for (idx, &st) in all_states.iter().enumerate() {
            let id = OccurrenceId(Digest32([idx as u8 + 1; 32]));
            let orig_intent = Digest32([0x10 + idx as u8; 32]);
            let new_intent = Digest32([0x80 + idx as u8; 32]);
            store.seed_state(id, st, orig_intent, Digest32([0x20; 32]), b"{}".to_vec(), 0);
            assert_eq!(store.state(&id), Some(st));

            match st {
                EffectState::Prepared => {
                    store
                        .amend_prepared(&id, new_intent)
                        .expect("Prepared amends in place");
                    let rec = store.record(&id).expect("rec");
                    assert_eq!(rec.intent_digest, new_intent);
                    assert_eq!(rec.intent_history, vec![orig_intent, new_intent]);
                }
                EffectState::Revoked | EffectState::Reconciled(SendOutcome::ConfirmedNotSent) => {
                    store
                        .amend_prepared(&id, new_intent)
                        .expect("Revoked/ConfirmedNotSent permits new attempt");
                    assert_eq!(store.state(&id), Some(EffectState::Prepared));
                }
                _ => {
                    let err = store
                        .amend_prepared(&id, new_intent)
                        .expect_err("Reserved+ refuses 314");
                    assert_eq!(err.code(), REF_314);
                    assert_eq!(err.exit().0, 6);
                    assert!(!err.stale_refs().is_empty());
                    assert_eq!(
                        err.fix_cmd().map(|c| c.verb.as_str()),
                        Some("effect show")
                    );
                }
            }
        }
    }
}
