//! Strict P-8 forms for family DTOs and FMT-CAUSAL-1. Family DTO JSON is
//! descriptive; it is not the pending binary FMT-CLAIM-1/2 body codec.

use super::MeasurandFamily;
use super::causal::{
    AssignUnit, Assignment, CausalDraft, CausalEvidence, Identification, Interference,
};
use crate::claim::ClaimInterval;
use fforest_core::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use fforest_core::ids::{BranchRef, Digest32, JustificationId};
use fforest_core::time::TimeInterval;
use fforest_core::units::{MeasurandId, RuleEditionId};

fn tagged(value: &Value) -> Result<(&str, &Value), Error> {
    match value.as_object() {
        Some(fields) if fields.len() == 1 => Ok((&fields[0].0, &fields[0].1)),
        _ => Err(Error::new(0, "expected exactly one enum variant")),
    }
}

fn field<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| Error::new(0, format!("missing {name}")))?,
    )
}

impl Canonical for MeasurandFamily {
    fn to_value(&self) -> Value {
        match self {
            Self::World => Value::str("World"),
            Self::Contract { rule } => variant("Contract", obj([("rule", rule.to_value())])),
            Self::Counterfactual { branch } => {
                variant("Counterfactual", obj([("branch", branch.to_value())]))
            }
            Self::PopulationEffect { evidence } => {
                variant("PopulationEffect", obj([("evidence", evidence.to_value())]))
            }
            Self::ModelContrast { branch } => {
                variant("ModelContrast", obj([("branch", branch.to_value())]))
            }
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("World") {
            return Ok(Self::World);
        }
        let (tag, payload) = tagged(value)?;
        match tag {
            "Contract" => {
                require_fields(payload, &["rule"])?;
                Ok(Self::Contract {
                    rule: field::<RuleEditionId>(payload, "rule")?,
                })
            }
            "Counterfactual" | "ModelContrast" => {
                require_fields(payload, &["branch"])?;
                let branch = field::<BranchRef>(payload, "branch")?;
                Ok(if tag == "Counterfactual" {
                    Self::Counterfactual { branch }
                } else {
                    Self::ModelContrast { branch }
                })
            }
            "PopulationEffect" => {
                require_fields(payload, &["evidence"])?;
                Ok(Self::PopulationEffect {
                    evidence: field::<Digest32>(payload, "evidence")?,
                })
            }
            _ => Err(Error::new(0, "unknown MeasurandFamily")),
        }
    }
}

impl Canonical for AssignUnit {
    fn to_value(&self) -> Value {
        match self {
            Self::Individual => Value::str("Individual"),
            Self::Cluster { clusters } => {
                variant("Cluster", obj([("clusters", clusters.to_value())]))
            }
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("Individual") {
            return Ok(Self::Individual);
        }
        let (tag, payload) = tagged(value)?;
        if tag != "Cluster" {
            return Err(Error::new(0, "unknown AssignUnit"));
        }
        require_fields(payload, &["clusters"])?;
        Ok(Self::Cluster {
            clusters: field(payload, "clusters")?,
        })
    }
}

impl Canonical for Assignment {
    fn to_value(&self) -> Value {
        match self {
            Self::Randomized {
                unit,
                blocks,
                protocol,
            } => variant(
                "Randomized",
                obj([
                    ("unit", unit.to_value()),
                    ("blocks", blocks.to_value()),
                    ("protocol", protocol.to_value()),
                ]),
            ),
            Self::Observational { unit } => {
                variant("Observational", obj([("unit", unit.to_value())]))
            }
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let (tag, payload) = tagged(value)?;
        match tag {
            "Randomized" => {
                require_fields(payload, &["unit", "blocks", "protocol"])?;
                Ok(Self::Randomized {
                    unit: field(payload, "unit")?,
                    blocks: field(payload, "blocks")?,
                    protocol: field(payload, "protocol")?,
                })
            }
            "Observational" => {
                require_fields(payload, &["unit"])?;
                Ok(Self::Observational {
                    unit: field(payload, "unit")?,
                })
            }
            _ => Err(Error::new(0, "unknown Assignment")),
        }
    }
}

impl Canonical for Interference {
    fn to_value(&self) -> Value {
        match self {
            Self::Absent { why } => variant("Absent", obj([("why", why.to_value())])),
            Self::WithinCluster => Value::str("WithinCluster"),
            Self::Exposure { mapping } => {
                variant("Exposure", obj([("mapping", mapping.to_value())]))
            }
            Self::Unmodelled => Value::str("Unmodelled"),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("WithinCluster") => return Ok(Self::WithinCluster),
            Some("Unmodelled") => return Ok(Self::Unmodelled),
            _ => (),
        }
        let (tag, payload) = tagged(value)?;
        match tag {
            "Absent" => {
                require_fields(payload, &["why"])?;
                Ok(Self::Absent {
                    why: field::<JustificationId>(payload, "why")?,
                })
            }
            "Exposure" => {
                require_fields(payload, &["mapping"])?;
                Ok(Self::Exposure {
                    mapping: field(payload, "mapping")?,
                })
            }
            _ => Err(Error::new(0, "unknown Interference")),
        }
    }
}

impl Canonical for Identification {
    fn to_value(&self) -> Value {
        match self {
            Self::Randomization => Value::str("Randomization"),
            Self::Adjustment {
                covariates,
                overlap,
            } => variant(
                "Adjustment",
                obj([
                    ("covariates", covariates.to_value()),
                    ("overlap", overlap.to_value()),
                ]),
            ),
            Self::Partial { bounds } => variant("Partial", obj([("bounds", bounds.to_value())])),
            Self::Unidentified => Value::str("Unidentified"),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("Randomization") => return Ok(Self::Randomization),
            Some("Unidentified") => return Ok(Self::Unidentified),
            _ => (),
        }
        let (tag, payload) = tagged(value)?;
        match tag {
            "Adjustment" => {
                require_fields(payload, &["covariates", "overlap"])?;
                Ok(Self::Adjustment {
                    covariates: field(payload, "covariates")?,
                    overlap: field(payload, "overlap")?,
                })
            }
            "Partial" => {
                require_fields(payload, &["bounds"])?;
                Ok(Self::Partial {
                    bounds: field(payload, "bounds")?,
                })
            }
            _ => Err(Error::new(0, "unknown Identification")),
        }
    }
}

impl Canonical for CausalEvidence {
    fn to_value(&self) -> Value {
        obj([
            ("treatment", self.treatment().to_value()),
            ("comparator", self.comparator().to_value()),
            ("outcome", self.outcome().to_value()),
            ("population", self.population().to_value()),
            ("horizon", self.horizon().to_value()),
            ("assignment", self.assignment().to_value()),
            ("interference", self.interference().to_value()),
            ("estimator", self.estimator().to_value()),
            ("identification", self.identification().to_value()),
            ("transport", self.transport().to_value()),
            ("uncertainty", self.uncertainty().to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "treatment",
                "comparator",
                "outcome",
                "population",
                "horizon",
                "assignment",
                "interference",
                "estimator",
                "identification",
                "transport",
                "uncertainty",
            ],
        )?;
        Self::new(CausalDraft {
            treatment: field(value, "treatment")?,
            comparator: field(value, "comparator")?,
            outcome: field::<MeasurandId>(value, "outcome")?,
            population: field(value, "population")?,
            horizon: field::<TimeInterval>(value, "horizon")?,
            assignment: field(value, "assignment")?,
            interference: field(value, "interference")?,
            estimator: field(value, "estimator")?,
            identification: field(value, "identification")?,
            transport: field(value, "transport")?,
            uncertainty: field::<ClaimInterval>(value, "uncertainty")?,
        })
    }
}
