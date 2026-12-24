//! Anytime-valid forecast monitors. The eproc module is the §31.7 L-04 lift of FrankenSim's fs-eproc at the FF-SIM-00 pin:
//! byte copies of the origin files after their registries/lifts.toml patches, replayed by xtask check-lifts and
//! never edited in place (INV-SCOPE-3). This file is forestry's own and carries no provenance header; the forestry
//! monitors (BD-274, BD-650) live beside the lift, and each bead adds only its own lines.

// The lifted bytes must stay their patches' replay (xtask check-lifts), so rustfmt leaves them alone.
#[rustfmt::skip]
pub mod eproc;

pub mod drift;
pub use drift::DriftMonitor;

pub mod forestry;
pub use forestry::{
    BlockInput, BlockObservation, BlockPair, BlockRoster, BlockStep, MonitorError,
    MonitorKind, MonitorStep, NullBasis, NullContract, PairwiseRace, PathValidity,
    ProofAdmission, RaceStep,
};

pub mod seqpit;
pub use seqpit::{
    AlarmLevels, ClaimLabel, CusumParams, DiagnosticCusum, FixtureVParams, GateRecordRef, Monitor,
    PitInput, PitObs, PitSlot, PitValue, ResolutionOrder, SeqPitStatus, SeqPitStep, SequentialPit,
    UpdateUnit, alarm_levels, fixture_v, fixture_v_params, latency_label, order_slots,
    pit_histogram_10, pit_value, pit_value_exact, run_seqpit_probe_fixture, seqpit_advance,
};

#[cfg(test)]
mod eproc_golden;
