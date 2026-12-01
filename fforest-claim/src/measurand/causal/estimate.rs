//! Exact matched-pair arithmetic, with design admission kept explicit.

use super::{Assignment, CausalAdmission, Identification, Interference, failure};
use fforest_core::money::wide::{WideError, WideFrac, WideInt, WorkBudget};
use fforest_core::refusal::Refusal;
use fforest_core::units::{
    CardApplyError, ExactQty, ExactValue, MeasurandId, MeasuredQty, QuantityKind, UnitRegistry,
    UnitsError,
};
use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EstimateError {
    Refused(Refusal),
    Arithmetic(WideError),
    Quantity(CardApplyError),
    Unit(UnitsError),
    UnsupportedQuantityContext(QuantityKind),
}
impl EstimateError {
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Refused(value) => Some(value),
            Self::Quantity(value) => value.refusal(),
            _ => None,
        }
    }
}
impl From<WideError> for EstimateError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}
impl From<CardApplyError> for EstimateError {
    fn from(value: CardApplyError) -> Self {
        Self::Quantity(value)
    }
}
impl fmt::Display for EstimateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(value) => value.fmt(f),
            Self::Arithmetic(value) => write!(f, "paired-mean arithmetic: {value:?}"),
            Self::Quantity(value) => value.fmt(f),
            Self::Unit(value) => value.fmt(f),
            Self::UnsupportedQuantityContext(value) => {
                write!(f, "paired means require richer {value} context")
            }
        }
    }
}
impl std::error::Error for EstimateError {}

/// Arithmetic over caller-admitted decimal observations. Every pair uses the
/// same complete unit definition and basis, with the explicit outcome method
/// retained in the result. The exact mean may be a nonterminating fraction;
/// exporting it calls `MeasuredQty::to_exact` with explicit scale/rounding.
/// This arithmetic alone establishes no study design or source evidence class.
pub fn paired_mean(
    outcome: &MeasurandId,
    pairs: &[(ExactValue, ExactValue)],
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<MeasuredQty, EstimateError> {
    let first = &pairs
        .first()
        .ok_or_else(|| EstimateError::Refused(failure("pairs.empty")))?
        .0;
    let definition = first.unit_definition();
    if definition.dimension == QuantityKind::LogScaleBoardFeet
        || (definition.dimension == QuantityKind::LumberBoardFeet && definition.si.is_none())
    {
        return Err(EstimateError::UnsupportedQuantityContext(
            definition.dimension,
        ));
    }
    if outcome.kind != definition.dimension || outcome.bases != *first.bases() {
        return Err(EstimateError::Unit(UnitsError::BasisMismatch));
    }
    if registry.row(definition.id) != Some(definition) {
        return Err(EstimateError::Unit(UnitsError::UnregisteredConversion));
    }
    // Validate the complete target identity before arithmetic. Reconstructing
    // from exact decimal inputs preserves the explicit rounding boundary.
    let checked = MeasuredQty::from_fraction(
        WideFrac::integer(0),
        definition.id,
        outcome.clone(),
        registry,
    )?;
    for (treated, control) in pairs {
        for value in [treated, control] {
            if value.bases() != first.bases() {
                return Err(EstimateError::Unit(UnitsError::BasisMismatch));
            }
            if value.unit_definition() != definition {
                return Err(EstimateError::Unit(UnitsError::UnregisteredConversion));
            }
        }
    }
    let mut total = WideFrac::integer(0);
    for (treated, control) in pairs {
        let difference =
            fraction(treated.value(), work)?.sub(&fraction(control.value(), work)?, work)?;
        total = total.add(&difference, work)?;
    }
    let count = WideFrac::new(
        WideInt::from_u128(pairs.len() as u128),
        WideInt::from_u128(1),
        work,
    )?;
    let mean = total.div(&count, work)?;
    MeasuredQty::from_fraction(mean, checked.unit(), outcome.clone(), registry).map_err(Into::into)
}

fn fraction(value: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, WideError> {
    let denominator = WideInt::from_u128(10).pow(u128::from(value.scale), work)?;
    WideFrac::new(WideInt::from_i128(value.mantissa), denominator, work)
}

/// Numerical result bound to the exact study admission used to compute it.
/// It does not invent standard errors, resampling units or confidence bounds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PairedEffect {
    admission: CausalAdmission,
    quantity: MeasuredQty,
    pair_count: usize,
}
impl PairedEffect {
    pub fn admission(&self) -> &CausalAdmission {
        &self.admission
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn pair_count(&self) -> usize {
        self.pair_count
    }
}

impl CausalAdmission {
    /// The unweighted paired estimator is valid here only for the named
    /// randomized matched-block design. Roster/protocol conformance and source
    /// provenance are still supplied by the study owner. A transported target
    /// or exposure mapping needs its own estimator, never this source mean.
    pub fn paired_mean(
        &self,
        pairs: &[(ExactValue, ExactValue)],
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<PairedEffect, EstimateError> {
        if self.population() != self.source_population() {
            return Err(EstimateError::Refused(failure(
                "pairs.transport-needs-target-estimator",
            )));
        }
        if !matches!(
            self.record().assignment(),
            Assignment::Randomized {
                blocks: Some(_),
                ..
            }
        ) || !matches!(
            self.record().identification(),
            Identification::Randomization
        ) || !matches!(
            self.record().interference(),
            Interference::Absent { .. } | Interference::WithinCluster
        ) {
            return Err(EstimateError::Refused(failure(
                "pairs.requires-randomized-matched-block-design",
            )));
        }
        let quantity = paired_mean(self.record().outcome(), pairs, registry, work)?;
        if quantity.unit() != self.record().uncertainty().unit() {
            return Err(EstimateError::Unit(UnitsError::UnregisteredConversion));
        }
        Ok(PairedEffect {
            admission: self.clone(),
            quantity,
            pair_count: pairs.len(),
        })
    }
}
