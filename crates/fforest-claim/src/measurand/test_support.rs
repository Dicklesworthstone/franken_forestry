use super::causal::*;
use crate::claim::interval::IntervalMetadata;
use crate::claim::support::{SpatialSupport, Support, TemporalSupport};
use crate::claim::{ClaimInterval, IntervalEnds, IntervalKind, IntervalScope};
use fforest_core::ids::*;
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::*;

pub(super) fn d(n: u8) -> Digest32 {
    Digest32([n; 32])
}
pub(super) fn outcome() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId("tally.v1".into()),
        MassGreen::tags(),
    )
    .unwrap()
}
pub(super) fn horizon() -> TimeInterval {
    TimeInterval::new(ForestTime::from_micros(0), ForestTime::from_micros(10)).unwrap()
}
pub(super) fn interval(kind: IntervalKind) -> ClaimInterval {
    ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(1, 0, MeasUnit(1)),
            hi: ExactQty::new(5, 0, MeasUnit(1)),
        },
        kind,
        if matches!(
            kind,
            IntervalKind::Enclosure | IntervalKind::PartialIdentification
        ) {
            None
        } else {
            Some(Ratio::from_parts(4, 5).unwrap())
        },
        IntervalMetadata {
            target: d(4),
            population: d(3),
            horizon: horizon(),
            conditioning: d(5),
            method: d(6),
            scope: IntervalScope::Marginal,
        },
        MeasUnit(1),
    )
    .unwrap()
}
pub(super) fn draft() -> CausalDraft {
    CausalDraft {
        treatment: d(1),
        comparator: d(2),
        outcome: outcome(),
        population: d(3),
        horizon: horizon(),
        assignment: Assignment::Randomized {
            unit: AssignUnit::Individual,
            blocks: Some(d(7)),
            protocol: d(8),
        },
        interference: Interference::Absent {
            why: JustificationId(d(9)),
        },
        estimator: d(10),
        identification: Identification::Randomization,
        transport: None,
        uncertainty: interval(IntervalKind::Confidence),
    }
}
pub(super) fn record() -> CausalEvidence {
    CausalEvidence::new(draft()).unwrap()
}
pub(super) fn support(sealed: bool) -> Support {
    Support::new(
        None,
        if sealed {
            SpatialSupport::SealedWorld {
                family: FamilyDigest(d(20)),
                draw: DrawId(d(21)),
            }
        } else {
            SpatialSupport::NonSpatial
        },
        TemporalSupport::Atemporal,
        None,
    )
    .unwrap()
}
pub(super) fn sim() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(d(22)),
        truth: TruthCommitment::new(FamilyDigest(d(20)), d(23), vec![], HostId("sealer".into()))
            .unwrap(),
    }
}
pub(super) fn exact(registry: &UnitRegistry, n: i128, scale: u8) -> ExactValue {
    registry
        .bind_exact(ExactQty::new(n, scale, MeasUnit(1)), MassGreen::tags())
        .unwrap()
}
