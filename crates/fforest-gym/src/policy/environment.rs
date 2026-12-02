//! Adapter in the allowed policy -> env direction. The environment never
//! imports interpreter internals or receives a second policy implementation.
use super::{CheckedPolicy, PolicyError, PolicyState, run};
use crate::{
    env::{Controller, ControllerDecision, ControllerFailure, ProposedAction},
    wire::{ActorFrame, DecisionTier},
};
use fforest_core::ids::Digest32;

fn failure(error: PolicyError) -> ControllerFailure {
    ControllerFailure {
        code: error.code(),
        field: error.field(),
        detail: error.detail(),
    }
}
impl Controller for CheckedPolicy {
    type State = PolicyState;
    fn identity(&self) -> Digest32 {
        self.digest()
    }
    fn bind(&self) -> Self::State {
        CheckedPolicy::bind(self)
    }
    fn state_digest(&self, state: &Self::State) -> Result<Digest32, ControllerFailure> {
        CheckedPolicy::state_digest(self, state).map_err(failure)
    }
    fn validate_frame(&self, frame: &ActorFrame) -> Result<(), ControllerFailure> {
        run::admit_observations(self, frame)
            .map(|_| ())
            .map_err(failure)
    }
    fn decide(
        &self,
        state: &mut Self::State,
        frame: &ActorFrame,
        due: &[DecisionTier],
    ) -> Result<ControllerDecision, ControllerFailure> {
        let batch = CheckedPolicy::decide(self, state, frame, due).map_err(failure)?;
        Ok(ControllerDecision {
            source: batch.digest(),
            // Preserve the interpreter's action order within each tier. Node
            // index order may differ from Seq evaluation order.
            actions: batch
                .actions()
                .iter()
                .enumerate()
                .map(|(i, a)| ProposedAction {
                    tier: a.tier(),
                    ordinal: i as u32,
                    action: a.action().clone(),
                })
                .collect(),
        })
    }
}
