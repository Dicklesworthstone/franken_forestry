//! NL-1 composition over the complete direct-input colour roster (BD-045).
//!
//! This is a pure projection of already supplied guarantees. It does not mint
//! `ClaimAssessment` or verify calibration evidence. In particular, raw DTO
//! decoding cannot establish a leaf's Validated status. The future assessment
//! boundary must authenticate inputs and the transform's certified enclosure.

pub use fforest_core::units::Color;

use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{Digest32, EstimatorId};
use fforest_core::lift::hash::DomainHasher;
use fforest_core::units::{AxisBound, BoxError, ExactQty, Interval, ValidityBox};
use std::collections::{BTreeMap, BTreeSet};

/// NL-1 rank order: `Verified` (3) > `Validated` (2) > `Estimated` (1).
pub const fn rank(c: &Color) -> u8 {
    c.rank()
}

/// Pairwise NL-1 colour composition (BD-045; B3D-WP-01a-50).
///
/// Delegates to [`compose_all`] over `[a, b]` and degrades fail-closed to
/// unbounded `Estimated` if a verified transform enclosure is absent or shared
/// regime units conflict, so composition never ranks above `min(rank(a), rank(b))`.
pub fn compose(a: &Color, b: &Color, t: &TransformColor) -> Color {
    match compose_all(&[a, b], t) {
        Ok(comp) => comp.into_color(),
        Err(_) => Color::Estimated {
            estimator: t
                .estimator
                .as_ref()
                .and_then(|e| EstimatorId::new(e.as_str()).ok())
                .unwrap_or_else(|| EstimatorId::new("composed").expect("fixed estimator key")),
            dispersion: None,
        },
    }
}

/// Explicit transform facts used by this projection, not a capability.
/// No enclosure is inferred from the operands' intervals: doing so would be
/// wrong for multiplication, nonlinear maps, or a change of units.
#[derive(Clone, Debug)]
pub struct TransformColor {
    pub estimator: Option<EstimatorId>,
    pub certified_enclosure: Option<Interval<ExactQty>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ColorError {
    NoInputs,
    InvalidData(canonical::Error),
    InvalidRegimes(BoxError),
    MissingTransformEnclosure,
}
impl std::fmt::Display for ColorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoInputs => f.write_str("colour composition requires a direct input"),
            Self::InvalidData(e) => e.fmt(f),
            Self::InvalidRegimes(e) => e.fmt(f),
            Self::MissingTransformEnclosure => f.write_str(
                "Verified composition requires the transform's certified output enclosure",
            ),
        }
    }
}
impl std::error::Error for ColorError {}

/// Immutable composition result with the exact source dataset roster. The
/// roster is sorted and unique; intermediate hash values never replace those
/// inputs during this composition.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorComposition {
    color: Color,
    datasets: Vec<Digest32>,
}
impl ColorComposition {
    pub fn color(&self) -> &Color {
        &self.color
    }
    pub fn datasets(&self) -> &[Digest32] {
        &self.datasets
    }
    pub fn into_color(self) -> Color {
        self.color
    }
}

/// Compose one derivation's entire direct-input roster at once. The caller
/// must not fold pairs and feed their dataset hashes back as if they were the
/// original datasets. Input order and duplicate dataset IDs cannot affect the
/// result. Every DTO is checked even if an Estimated input absorbs the result.
pub fn compose_all(
    inputs: &[&Color],
    transform: &TransformColor,
) -> Result<ColorComposition, ColorError> {
    if inputs.is_empty() {
        return Err(ColorError::NoInputs);
    }
    if let Some(estimator) = &transform.estimator {
        EstimatorId::from_value(&estimator.to_value()).map_err(ColorError::InvalidData)?;
    }
    for color in inputs {
        color.check().map_err(ColorError::InvalidData)?;
    }
    let datasets: Vec<_> = inputs
        .iter()
        .filter_map(|color| match color {
            Color::Validated { dataset, .. } => Some(*dataset),
            _ => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let estimated = |estimator: Option<&EstimatorId>| Color::Estimated {
        estimator: estimator
            .cloned()
            .unwrap_or_else(|| EstimatorId::new("composed").expect("fixed estimator key")),
        dispersion: None,
    };
    if inputs.iter().any(|c| matches!(c, Color::Estimated { .. })) {
        return Ok(ColorComposition {
            color: estimated(transform.estimator.as_ref()),
            datasets,
        });
    }
    // Check every shared numeric axis before an empty intersection can short
    // circuit. Otherwise operand order could turn a unit conflict into a
    // seemingly ordinary out-of-scope result.
    let mut units = BTreeMap::new();
    let mut conflicts = BTreeSet::new();
    for color in inputs {
        if let Color::Validated { regime, .. } = color {
            for (axis, bound) in regime.axes() {
                if let AxisBound::Range { lo, .. } = bound {
                    if units
                        .insert(axis, lo.unit)
                        .is_some_and(|unit| unit != lo.unit)
                    {
                        conflicts.insert(axis.clone());
                    }
                }
            }
        }
    }
    if let Some(axis) = conflicts.into_iter().next() {
        return Err(ColorError::InvalidRegimes(BoxError::UnitMismatch { axis }));
    }
    let mut regime: Option<ValidityBox> = None;
    for color in inputs {
        if let Color::Validated { regime: next, .. } = color {
            regime = match regime {
                None => Some(next.clone()),
                Some(current) => {
                    match current
                        .intersection(next)
                        .map_err(ColorError::InvalidRegimes)?
                    {
                        Some(intersection) => Some(intersection),
                        None => {
                            return Ok(ColorComposition {
                                color: estimated(None),
                                datasets,
                            });
                        }
                    }
                }
            };
        }
    }
    let color = if let Some(regime) = regime {
        let mut hasher = DomainHasher::new("FMT-ASSESS-1/color-dataset");
        for dataset in &datasets {
            hasher.update(&dataset.0);
        }
        Color::Validated {
            regime,
            dataset: Digest32(*hasher.finalize().as_bytes()),
        }
    } else {
        Color::Verified {
            enclosure: transform
                .certified_enclosure
                .ok_or(ColorError::MissingTransformEnclosure)?,
        }
    };
    Ok(ColorComposition { color, datasets })
}

#[cfg(test)]
mod tests;
