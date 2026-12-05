//! §17.5 crew-hour constraints for a supplied operating window.
//! The shared booking table covers every ownership in one scenario.

use super::{HaulDenominator, HaulError, HaulEvidence, logging::LoggingCost};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{ContractorId, Digest32, EvidenceRef, OwnershipId, ReservationId},
    money::wide::{WideFrac, WorkBudget},
    time::TimeInterval,
    units::Ratio,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Solvency {
    Active,
    Stressed,
    Exited,
}

/// A commitment takes its full declared hours when its half-open interval
/// overlaps. An intra-window schedule for prorating hours is not supplied.
#[derive(Clone, Debug)]
pub struct CrewBooking {
    pub id: ReservationId,
    pub contractor: ContractorId,
    pub ownership: OwnershipId,
    pub window: TimeInterval,
    pub hours: Ratio,
}

#[derive(Clone, Debug)]
pub struct BookingTable {
    pub world: Digest32,
    pub bookings: Vec<CrewBooking>,
    pub evidence: HaulEvidence,
}

#[derive(Clone, Debug)]
pub struct CrewWindow {
    pub world: Digest32,
    pub contractor: ContractorId,
    pub ownership: OwnershipId,
    pub window: TimeInterval,
    /// Total available before commitments, across the requested window.
    pub gross_hours: Ratio,
    pub solvency: Solvency,
    pub commitments: BTreeSet<ReservationId>,
    pub evidence: HaulEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CrewAvailability {
    Exited,
    UnknownCommitment(ReservationId),
    NoScheduledHours,
    Booked,
    Available {
        hours: WideFrac,
        /// Counts of the system's explicit mass denominator. None means the
        /// supplied machine chain needs zero crew-hours per unit of output.
        max_output: Option<WideFrac>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CrewCapacity {
    availability: CrewAvailability,
    charged: Vec<ReservationId>,
    output_unit: HaulDenominator,
    cost_source: EvidenceRef,
    evidence: HaulEvidence,
    inputs: Vec<u8>,
}

impl CrewCapacity {
    pub fn availability(&self) -> &CrewAvailability {
        &self.availability
    }
    pub fn overlapping_commitments(&self) -> &[ReservationId] {
        &self.charged
    }
    pub fn output_unit(&self) -> &HaulDenominator {
        &self.output_unit
    }
    pub fn cost_source(&self) -> &EvidenceRef {
        &self.cost_source
    }
    pub fn evidence(&self) -> &HaulEvidence {
        &self.evidence
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.inputs
    }
}

/// Check one proposed contractor assignment. Known reservations on any
/// ownership consume the same contractor's capacity, even when accidentally
/// omitted from its declared commitments. Unknown commitments fail closed.
pub fn crew_capacity(
    request: &CrewWindow,
    table: &BookingTable,
    cost: &LoggingCost,
    work_limit: u64,
) -> Result<CrewCapacity, HaulError> {
    if request.world != table.world {
        return Err(HaulError::new(
            218,
            "crew.world",
            "booking table belongs to another world",
        ));
    }
    if request.gross_hours < Ratio::ZERO {
        return Err(HaulError::new(
            110,
            "crew.gross_hours",
            "negative scheduled crew-hours",
        ));
    }
    if request.commitments.len() > 4096 || table.bookings.len() > 4096 {
        return Err(HaulError::new(
            242,
            "crew.bookings",
            "too many reservations",
        ));
    }
    canonical::to_bytes(&request.contractor)?;
    canonical::to_bytes(&request.ownership)?;
    canonical::to_bytes(&request.evidence.class)?;
    canonical::to_bytes(&table.evidence.class)?;
    for id in &request.commitments {
        canonical::to_bytes(id)?;
    }
    let mut by_id = BTreeMap::new();
    for booking in &table.bookings {
        canonical::to_bytes(&booking.id)?;
        canonical::to_bytes(&booking.contractor)?;
        canonical::to_bytes(&booking.ownership)?;
        if booking.hours <= Ratio::ZERO {
            return Err(HaulError::new(
                110,
                "crew.booking.hours",
                "a reservation must consume positive crew-hours",
            ));
        }
        if by_id.insert(booking.id.clone(), booking).is_some() {
            return Err(HaulError::new(
                218,
                "crew.booking.id",
                "duplicate reservation identity",
            ));
        }
    }
    let mut remaining = WideFrac::from_ratio(request.gross_hours);
    let mut work = WorkBudget::new(work_limit)?;
    let mut charged = Vec::new();
    for row in by_id.values() {
        if row.contractor == request.contractor && row.window.overlaps(&request.window) {
            remaining = remaining.sub(&WideFrac::from_ratio(row.hours), &mut work)?;
            charged.push(row.id.clone());
        }
    }
    let unknown = request.commitments.iter().find(|id| {
        by_id
            .get(*id)
            .is_none_or(|b| b.contractor != request.contractor)
    });
    let availability = if request.solvency == Solvency::Exited {
        CrewAvailability::Exited
    } else if let Some(id) = unknown {
        CrewAvailability::UnknownCommitment(id.clone())
    } else if request.gross_hours == Ratio::ZERO {
        CrewAvailability::NoScheduledHours
    } else if remaining.is_zero() || remaining.is_negative() {
        CrewAvailability::Booked
    } else {
        let demand = cost.crew_hours_per_output();
        let max_output = if demand.is_zero() {
            None
        } else {
            Some(remaining.div(demand, &mut work)?)
        };
        CrewAvailability::Available {
            hours: remaining,
            max_output,
        }
    };

    let inputs = canonical::encode(&obj([
        ("method", Value::str("supplied-contractor-capacity-v1")),
        ("world", request.world.to_value()),
        ("contractor", request.contractor.to_value()),
        ("ownership", request.ownership.to_value()),
        ("window", request.window.to_value()),
        ("gross_hours", request.gross_hours.to_value()),
        ("solvency", Value::str(format!("{:?}", request.solvency))),
        (
            "commitments",
            Value::Array(
                request
                    .commitments
                    .iter()
                    .map(Canonical::to_value)
                    .collect(),
            ),
        ),
        (
            "bookings",
            Value::Array(
                by_id
                    .values()
                    .map(|b| {
                        obj([
                            ("id", b.id.to_value()),
                            ("contractor", b.contractor.to_value()),
                            ("ownership", b.ownership.to_value()),
                            ("window", b.window.to_value()),
                            ("hours", b.hours.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("request_source", request.evidence.source.digest.to_value()),
        ("request_class", request.evidence.class.to_value()),
        ("table_source", table.evidence.source.digest.to_value()),
        ("table_class", table.evidence.class.to_value()),
        ("system_rate", cost.evidence().source.digest.to_value()),
    ]))?;
    if inputs.len() > super::MAX_HAUL_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "crew.inputs",
            "booking inputs exceed one MiB",
        ));
    }
    let digest = Digest32::derive("fforest-market/woodflow/crew-window-v1", &inputs);
    let class = evidence::meet(
        &cost.evidence().class,
        &evidence::meet(&request.evidence.class, &table.evidence.class),
    );
    Ok(CrewCapacity {
        availability,
        charged,
        output_unit: cost.central().per().clone(),
        cost_source: cost.evidence().source.clone(),
        inputs,
        evidence: HaulEvidence {
            source: EvidenceRef { digest },
            class,
        },
    })
}
