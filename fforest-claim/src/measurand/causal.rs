//! Frozen FMT-CAUSAL-1 records and explicit identification/scope checks.
//!
//! Overlap and transport results are caller-supplied, verified upstream. This
//! kernel checks their identity and scope, not the scientific truth of their
//! assumptions. It does not infer individual missing potential outcomes,
//! compute confidence bounds or turn a transported source interval into a new
//! target-population interval.

mod estimate;
pub use estimate::{EstimateError, PairedEffect, paired_mean};

use super::refusal;
use crate::claim::{ClaimInterval, IntervalKind};
use fforest_core::canonical::{self, Error};
use fforest_core::ids::{Digest32, JustificationId};
use fforest_core::refusal::{REF_104, REF_218, Refusal};
use fforest_core::time::TimeInterval;
use fforest_core::units::{EvidenceClass, MeasurandId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssignUnit {
    Individual,
    Cluster { clusters: Digest32 },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Assignment {
    Randomized {
        unit: AssignUnit,
        blocks: Option<Digest32>,
        protocol: Digest32,
    },
    Observational {
        unit: AssignUnit,
    },
}

impl Assignment {
    pub fn unit(&self) -> &AssignUnit {
        match self {
            Self::Randomized { unit, .. } | Self::Observational { unit } => unit,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Interference {
    Absent { why: JustificationId },
    WithinCluster,
    Exposure { mapping: Digest32 },
    Unmodelled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Identification {
    Randomization,
    Adjustment {
        covariates: Digest32,
        overlap: Digest32,
    },
    Partial {
        bounds: Digest32,
    },
    Unidentified,
}

/// Construction input. The immutable record checks structural scope equality;
/// records with inadequate identification remain storable but cannot be admitted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CausalDraft {
    pub treatment: Digest32,
    pub comparator: Digest32,
    pub outcome: MeasurandId,
    pub population: Digest32,
    pub horizon: TimeInterval,
    pub assignment: Assignment,
    pub interference: Interference,
    pub estimator: Digest32,
    pub identification: Identification,
    pub transport: Option<Digest32>,
    pub uncertainty: ClaimInterval,
}

/// FMT-CAUSAL-1 freezes the study's stated design and uncertainty semantics.
/// Decoding a record does not perform identification or population admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CausalEvidence(CausalDraft);

impl CausalEvidence {
    pub fn new(draft: CausalDraft) -> Result<Self, Error> {
        draft.outcome.validate()?;
        // These are the same target population and horizon, not merely
        // conveniently overlapping intervals from a different study.
        if draft.uncertainty.metadata().population != draft.population {
            return Err(Error::new(
                0,
                "causal uncertainty population differs from study population",
            ));
        }
        if draft.uncertainty.metadata().horizon != draft.horizon {
            return Err(Error::new(
                0,
                "causal uncertainty horizon differs from study horizon",
            ));
        }
        canonical::to_bytes(&draft.assignment)?;
        canonical::to_bytes(&draft.interference)?;
        Ok(Self(draft))
    }

    pub fn draft(&self) -> &CausalDraft {
        &self.0
    }
    pub fn treatment(&self) -> Digest32 {
        self.0.treatment
    }
    pub fn comparator(&self) -> Digest32 {
        self.0.comparator
    }
    pub fn outcome(&self) -> &MeasurandId {
        &self.0.outcome
    }
    pub fn population(&self) -> Digest32 {
        self.0.population
    }
    pub fn horizon(&self) -> TimeInterval {
        self.0.horizon
    }
    pub fn assignment(&self) -> &Assignment {
        &self.0.assignment
    }
    pub fn interference(&self) -> &Interference {
        &self.0.interference
    }
    pub fn estimator(&self) -> Digest32 {
        self.0.estimator
    }
    pub fn identification(&self) -> &Identification {
        &self.0.identification
    }
    pub fn transport(&self) -> Option<Digest32> {
        self.0.transport
    }
    pub fn uncertainty(&self) -> &ClaimInterval {
        &self.0.uncertainty
    }
    pub fn p8_bytes(&self) -> Vec<u8> {
        encode(self)
    }
    pub fn digest(&self) -> Digest32 {
        digest(self)
    }
}

pub fn encode(record: &CausalEvidence) -> Vec<u8> {
    canonical::to_bytes(record).expect("checked immutable causal record")
}

pub fn decode(bytes: &[u8]) -> Result<CausalEvidence, Refusal> {
    canonical::from_bytes(bytes).map_err(|_| refusal(REF_218, "causal.record"))
}

pub fn digest(record: &CausalEvidence) -> Digest32 {
    Digest32::derive("FMT-CAUSAL-1", &encode(record))
}

/// Upstream-verified overlap for exactly one population and one design record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OverlapResult {
    pub overlap: Digest32,
    pub population: Digest32,
    pub inside: bool,
}

/// A successful upstream mapping. Absence is failure; there is no default
/// `valid` flag that can bless an unidentified or mismatched population.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransportResult {
    pub transport: Digest32,
    pub population: Digest32,
}

/// A checked admission result, not a claim of observed causal truth. It keeps
/// the source record and requested population distinct. Its class is a ceiling;
/// source evidence and selection inputs may lower a future Claim further.
///
/// ```compile_fail
/// use fforest_claim::measurand::causal::CausalAdmission;
/// fn replace(a: &mut CausalAdmission) { a.population = Default::default(); }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CausalAdmission {
    record: CausalEvidence,
    evidence: Digest32,
    population: Digest32,
    ceiling: EvidenceClass,
}

impl CausalAdmission {
    pub fn evidence_id(&self) -> Digest32 {
        self.evidence
    }
    pub fn population(&self) -> Digest32 {
        self.population
    }
    pub fn source_population(&self) -> Digest32 {
        self.record.population()
    }
    pub fn ceiling(&self) -> &EvidenceClass {
        &self.ceiling
    }
    pub fn record(&self) -> &CausalEvidence {
        &self.record
    }
}

/// Check identification, interference and the exact requested population. In
/// particular a transport digest without its matching upstream result is no
/// evidence. Adjustment additionally requires overlap for the requested scope.
pub fn admit(
    record: &CausalEvidence,
    requested_population: Digest32,
    overlap: Option<&OverlapResult>,
    transport: Option<&TransportResult>,
) -> Result<CausalAdmission, Refusal> {
    match record.identification() {
        Identification::Unidentified => return Err(failure("identification.unidentified")),
        Identification::Randomization
            if !matches!(record.assignment(), Assignment::Randomized { .. }) =>
        {
            return Err(failure(
                "identification.randomization-needs-randomized-assignment",
            ));
        }
        Identification::Partial { .. }
            if record.uncertainty().kind() != IntervalKind::PartialIdentification =>
        {
            return Err(failure("identification.partial-needs-identified-set"));
        }
        _ => (),
    }
    match record.interference() {
        Interference::Unmodelled => return Err(failure("interference.unmodelled")),
        Interference::WithinCluster
            if !matches!(record.assignment().unit(), AssignUnit::Cluster { .. }) =>
        {
            return Err(failure(
                "interference.within-cluster-needs-cluster-assignment",
            ));
        }
        _ => (),
    }
    if requested_population != record.population() {
        let expected = record.transport();
        if !transport.is_some_and(|result| {
            Some(result.transport) == expected && result.population == requested_population
        }) {
            return Err(refusal(
                REF_104,
                format!(
                    "causal.transport.requested={requested_population}.source={}.transport={}",
                    record.population(),
                    expected
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "missing".into()),
                ),
            ));
        }
    }
    if let Identification::Adjustment {
        overlap: expected, ..
    } = record.identification()
    {
        if !overlap.is_some_and(|result| {
            result.overlap == *expected
                && result.population == requested_population
                && result.inside
        }) {
            return Err(refusal(
                REF_104,
                format!("causal.overlap.requested={requested_population}.overlap={expected}",),
            ));
        }
    }
    let ceiling = if matches!(record.assignment(), Assignment::Randomized { .. }) {
        EvidenceClass::Derived
    } else {
        EvidenceClass::ModelledUncalibrated
    };
    Ok(CausalAdmission {
        record: record.clone(),
        evidence: record.digest(),
        population: requested_population,
        ceiling,
    })
}

pub(super) fn failure(reason: &str) -> Refusal {
    refusal(REF_104, format!("causal.{reason}"))
}

#[cfg(test)]
mod tests;
