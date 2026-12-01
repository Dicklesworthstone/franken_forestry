//! Exact, caller-admitted G-CONS balances (the numeric BD-043 guard).
//!
//! Residual = sum(inputs) - sum(outputs); passing means its absolute value is
//! no greater than the explicit nonnegative tolerance. This checks arithmetic
//! compatibility and balance only. It creates no Claim, posting permission,
//! reconciliation, support proof, or physical eligibility assertion.

use fforest_core::money::wide::{WideError, WideFrac, WideInt, WorkBudget};
pub use fforest_core::refusal::ConservationKind;
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError};
use fforest_core::units::{BasisSet, ExactQty, ExactValue, QuantityKind, UnitRow, UnitsError};
use std::{cmp::Ordering, fmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConservationError {
    Refused(Refusal),
    Arithmetic(WideError),
    Unit(UnitsError),
    NegativeTolerance,
    UnsupportedQuantityContext(QuantityKind),
    Configuration(RefusalError),
}
impl ConservationError {
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Refused(refusal) => Some(refusal),
            _ => None,
        }
    }
}
impl From<WideError> for ConservationError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}
impl From<UnitsError> for ConservationError {
    fn from(value: UnitsError) -> Self {
        Self::Unit(value)
    }
}
impl From<RefusalError> for ConservationError {
    fn from(value: RefusalError) -> Self {
        Self::Configuration(value)
    }
}
impl fmt::Display for ConservationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(value) => value.fmt(f),
            Self::Arithmetic(value) => write!(f, "conservation arithmetic: {value:?}"),
            Self::Unit(value) => value.fmt(f),
            Self::NegativeTolerance => f.write_str("conservation tolerance must be nonnegative"),
            Self::UnsupportedQuantityContext(kind) => write!(
                f,
                "{kind} balance requires its richer rule or nominal-dimension context"
            ),
            Self::Configuration(value) => write!(f, "conservation refusal configuration: {value}"),
        }
    }
}
impl std::error::Error for ConservationError {}

/// Successful arithmetic evidence. The admitted tolerance retains the unit
/// definition and complete bases shared by every input and output term.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConservationBalance {
    kind: ConservationKind,
    residual: WideFrac,
    tolerance: ExactValue,
    input_count: usize,
    output_count: usize,
}
impl ConservationBalance {
    pub fn kind(&self) -> ConservationKind {
        self.kind
    }
    pub fn residual(&self) -> &WideFrac {
        &self.residual
    }
    pub fn tolerance(&self) -> &ExactValue {
        &self.tolerance
    }
    pub fn bases(&self) -> &BasisSet {
        self.tolerance.bases()
    }
    pub fn unit_definition(&self) -> &UnitRow {
        self.tolerance.unit_definition()
    }
    pub fn input_count(&self) -> usize {
        self.input_count
    }
    pub fn output_count(&self) -> usize {
        self.output_count
    }
}

/// Balance all terms exactly without implicit conversion or intermediate i128
/// narrowing. Signed terms are permitted for roll-forwards. Empty sides are
/// zero in the explicit tolerance's admitted unit; they grant no other fact.
/// Log-scale and nominal lumber values require their richer typed context,
/// which ExactValue cannot retain, and are not admitted by this generic path.
/// An owner's incomplete or inappropriate code is a configuration error,
/// never silently replaced by generic ConservationResidual 101.
pub fn check_conservation(
    kind: ConservationKind,
    inputs: &[ExactValue],
    outputs: &[ExactValue],
    tolerance: &ExactValue,
    owner_code: Option<RefusalCode>,
    work: &mut WorkBudget,
) -> Result<ConservationBalance, ConservationError> {
    Refusal::check_conservation_code(owner_code)?;
    if tolerance.value().mantissa < 0 {
        return Err(ConservationError::NegativeTolerance);
    }
    let definition = tolerance.unit_definition();
    if definition.dimension == QuantityKind::LogScaleBoardFeet
        || (definition.dimension == QuantityKind::LumberBoardFeet && definition.si.is_none())
    {
        return Err(ConservationError::UnsupportedQuantityContext(
            definition.dimension,
        ));
    }
    // Compatibility includes the retained UnitRow, not just its numeric id.
    // Compare metadata directly: an admission check must not run unmetered
    // scale-alignment arithmetic before the caller's work budget takes effect.
    for value in inputs.iter().chain(outputs) {
        if tolerance.bases() != value.bases() {
            return Err(ConservationError::Unit(UnitsError::BasisMismatch));
        }
        if definition != value.unit_definition() {
            return Err(ConservationError::Unit(UnitsError::UnregisteredConversion));
        }
    }
    let mut residual = WideFrac::integer(0);
    for value in inputs {
        residual = residual.add(&fraction(value.value(), work)?, work)?;
    }
    for value in outputs {
        residual = residual.sub(&fraction(value.value(), work)?, work)?;
    }
    let limit = fraction(tolerance.value(), work)?;
    if residual.abs().cmp(&limit, work)? == Ordering::Greater {
        return Err(ConservationError::Refused(Refusal::conservation_residual(
            kind, &residual, tolerance, owner_code,
        )?));
    }
    Ok(ConservationBalance {
        kind,
        residual,
        tolerance: tolerance.clone(),
        input_count: inputs.len(),
        output_count: outputs.len(),
    })
}

/// Check a caller-computed admitted residual through the same inclusive guard.
pub fn check_conservation_residual(
    kind: ConservationKind,
    residual: &ExactValue,
    tolerance: &ExactValue,
    owner_code: Option<RefusalCode>,
    work: &mut WorkBudget,
) -> Result<ConservationBalance, ConservationError> {
    check_conservation(
        kind,
        std::slice::from_ref(residual),
        &[],
        tolerance,
        owner_code,
        work,
    )
}

fn fraction(value: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, WideError> {
    let denominator = WideInt::from_u128(10).pow(u128::from(value.scale), work)?;
    WideFrac::new(WideInt::from_i128(value.mantissa), denominator, work)
}

#[cfg(test)]
mod tests;
