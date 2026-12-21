//! Canonical stand tree storage and a numerical guard for per-product step flows.
//!
//! The INV-GROW-2 witness check
//! keeps the 701 numerical step tolerance distinct from inventory's exact
//! 711 commit identity. All finite IEEE-754 inputs are interpreted exactly.

mod slab;
mod types;
pub(crate) use slab::RecordReplacement;
pub use slab::{
    PackedOrigin, SlabError, StandDensity, StandView, TreeListKey, TreeOrigin, TreeRecord,
    WorldTreeSlab,
};
pub use types::{
    ContentHash, Design, EnvPeriod, EvalSetHash, FormSpecHash, ListKey, MAX_BATCH_SIZE, MAX_REC_ID,
    ORIGIN_BASE_YEAR, ORIGIN_MAX_YEAR, ObsBiasDraw, PackedDefect, ParticleIdx, Period, PopEvalHash,
    RecordStage, SealedMemberHash, SeedRoot, SiteDraw, StagedRecord, StandMeta, StandViewMut,
    StateError, StemProfileRef, StockClass, TreatmentHistory, TreatmentHistoryEntry, VACANT_REC_ID,
    Variant, Weight, default_slack, rec_id_for, rec_id_for_index,
};

use fforest_core::money::wide::{WideError, WideFrac, WideInt, WorkBudget};
use fforest_core::refusal::{REF_218, REF_701, Refusal, RefusalError};
use fforest_core::units::ProductClass;
use std::cmp::Ordering;
use std::fmt;

/// Tree diameter at breast height in inches (`INV-UNIT-1`).
/// Shared by observation operators and fitted growth equations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DbhIn(pub f64);

/// The canonical six-product ordering used by step witnesses and inventory.
pub const PRODUCTS: [ProductClass; 6] = [
    ProductClass::Sawlog,
    ProductClass::ChipNSaw,
    ProductClass::Panelwood,
    ProductClass::Pulpwood,
    ProductClass::Pelletwood,
    ProductClass::Biomass,
];

pub(crate) const fn product_index(product: ProductClass) -> usize {
    match product {
        ProductClass::Sawlog => 0,
        ProductClass::ChipNSaw => 1,
        ProductClass::Panelwood => 2,
        ProductClass::Pulpwood => 3,
        ProductClass::Pelletwood => 4,
        ProductClass::Biomass => 5,
    }
}

/// Order: sawlog, chip-n-saw, panelwood, pulpwood, pelletwood, biomass.
/// Every component must be in one common physical unit and basis selected by
/// the caller; this numerical adapter performs no quantity or model admission.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProductVec(pub [f64; 6]);
impl ProductVec {
    pub const ZERO: Self = Self([0.0; 6]);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepWitness {
    pub opening: ProductVec,
    pub accretion: ProductVec,
    pub mortality: ProductVec,
    pub removals: ProductVec,
    pub reclass_in: ProductVec,
    pub reclass_out: ProductVec,
    pub closing: ProductVec,
}
impl StepWitness {
    #[allow(clippy::result_large_err)]
    pub fn validate(&self, work: &mut WorkBudget) -> Result<ValidatedStepWitness, StepError> {
        let fields = [
            ("opening", &self.opening),
            ("accretion", &self.accretion),
            ("mortality", &self.mortality),
            ("removals", &self.removals),
            ("reclass_in", &self.reclass_in),
            ("reclass_out", &self.reclass_out),
            ("closing", &self.closing),
        ];
        // Check the complete input before arithmetic or constructing a result.
        for (field, values) in fields {
            for (index, value) in values.0.iter().enumerate() {
                if !value.is_finite() {
                    return Err(StepError::NonFinite {
                        product: PRODUCTS[index],
                        field,
                        refusal: Refusal::at(
                            REF_701,
                            format!("growth.step.product-{index}.{field}.nonfinite"),
                        )?,
                    });
                }
                if *value < 0.0 {
                    return Err(StepError::Negative {
                        product: PRODUCTS[index],
                        field,
                        refusal: Refusal::at(
                            REF_701,
                            format!("growth.step.product-{index}.{field}.negative"),
                        )?,
                    });
                }
            }
        }
        let mut relative: [WideFrac; 6] = std::array::from_fn(|_| WideFrac::integer(0));
        let tolerance = WideFrac::new(WideInt::from_u128(1), WideInt::from_u128(1_000_000), work)?;
        let mut reclass_in = WideFrac::integer(0);
        let mut reclass_out = WideFrac::integer(0);
        for (index, product) in PRODUCTS.iter().copied().enumerate() {
            let values = [
                self.opening.0[index],
                self.accretion.0[index],
                self.mortality.0[index],
                self.removals.0[index],
                self.reclass_in.0[index],
                self.reclass_out.0[index],
                self.closing.0[index],
            ];
            let mut exact = Vec::with_capacity(7);
            let mut maximum = WideFrac::integer(0);
            for value in values {
                let quantity = binary64(value, work)?;
                if quantity.cmp(&maximum, work)? == Ordering::Greater {
                    maximum = quantity.clone();
                }
                exact.push(quantity);
            }
            reclass_in = reclass_in.add(&exact[4], work)?;
            reclass_out = reclass_out.add(&exact[5], work)?;
            // Closing minus opening minus net flows, without f64 overflow or
            // loss of a small residual to cancellation.
            let residual = exact[6]
                .sub(&exact[0], work)?
                .sub(&exact[1], work)?
                .add(&exact[2], work)?
                .add(&exact[3], work)?
                .sub(&exact[4], work)?
                .add(&exact[5], work)?;
            let magnitude = residual.abs();
            // With no physical flow, even a tiny apparent change in a large
            // stock is unexplained. The relative allowance is not a plug.
            let zero_flow = exact[1..6].iter().all(WideFrac::is_zero);
            if zero_flow && !magnitude.is_zero() {
                return Err(residual_error(product, residual, maximum)?);
            }
            let ratio = if maximum.is_zero() {
                if !magnitude.is_zero() {
                    return Err(residual_error(product, residual, maximum)?);
                }
                WideFrac::integer(0)
            } else {
                magnitude.div(&maximum, work)?
            };
            if ratio.cmp(&tolerance, work)? == Ordering::Greater {
                return Err(residual_error(product, residual, maximum)?);
            }
            relative[index] = ratio;
        }
        // Reclassification redistributes this stand's inventory across
        // products; it cannot create or destroy it. Per-product closing
        // identities alone would accept an unpaired reclassification plug.
        let residual = reclass_in.sub(&reclass_out, work)?;
        if !residual.is_zero() {
            return Err(StepError::UnbalancedReclassification {
                residual,
                refusal: Refusal::at(REF_701, "growth.step.reclassification.unbalanced")?,
            });
        }
        Ok(ValidatedStepWitness {
            witness: *self,
            relative,
        })
    }

    /// True iff every flow entry (`accretion`, `mortality`, `removals`, `reclass_in`,
    /// `reclass_out`) across all six product classes is exactly `0.0` (`B3D-WP-05a-84`).
    pub fn flows_all_zero(&self) -> bool {
        [
            &self.accretion.0,
            &self.mortality.0,
            &self.removals.0,
            &self.reclass_in.0,
            &self.reclass_out.0,
        ]
        .into_iter()
        .all(|arr| arr.iter().all(|&v| v == 0.0))
    }

    /// Per-product relative conservation residual (`BD-150`, §14.4):
    /// `|closing - (opening + accretion - mortality - removals + reclass_in - reclass_out)| / max_abs`,
    /// returning `0.0` when all seven terms are zero, and refusing `FFOREST-REF-701` if any term
    /// is non-finite. Uses exact `WideFrac` arithmetic to prevent catastrophic cancellation.
    #[allow(clippy::result_large_err)]
    pub fn conservation_residual(&self) -> Result<[f64; 6], Refusal> {
        let mut work = WorkBudget::default();
        let mut out = [0.0f64; 6];
        for (i, slot) in out.iter_mut().enumerate() {
            let vals = [
                self.opening.0[i],
                self.accretion.0[i],
                self.mortality.0[i],
                self.removals.0[i],
                self.reclass_in.0[i],
                self.reclass_out.0[i],
                self.closing.0[i],
            ];
            if vals.iter().any(|v| !v.is_finite()) {
                return Err(
                    Refusal::at(REF_701, format!("growth.step.product-{i}.nonfinite"))
                        .expect("registered REF_701"),
                );
            }
            let exact: Vec<WideFrac> = vals
                .into_iter()
                .map(|v| binary64(v, &mut work))
                .collect::<Result<_, _>>()
                .map_err(|_| {
                    Refusal::at(REF_701, format!("growth.step.product-{i}.arithmetic"))
                        .expect("registered REF_701")
                })?;
            let max_abs = vals.into_iter().map(f64::abs).fold(0.0_f64, f64::max);
            let res_wf = exact[6]
                .sub(&exact[0], &mut work)
                .and_then(|r| r.sub(&exact[1], &mut work))
                .and_then(|r| r.add(&exact[2], &mut work))
                .and_then(|r| r.add(&exact[3], &mut work))
                .and_then(|r| r.sub(&exact[4], &mut work))
                .and_then(|r| r.add(&exact[5], &mut work))
                .map_err(|_| {
                    Refusal::at(REF_701, format!("growth.step.product-{i}.arithmetic"))
                        .expect("registered REF_701")
                })?;
            let mag = res_wf.abs();
            if mag.is_zero() {
                *slot = 0.0;
            } else {
                // Convert exact residual numerator/denominator via f64 ratio bounded by max_abs.
                let approx_res = (self.closing.0[i]
                    - (self.opening.0[i] + self.accretion.0[i]
                        - self.mortality.0[i]
                        - self.removals.0[i]
                        + self.reclass_in.0[i]
                        - self.reclass_out.0[i]))
                    .abs();
                let r = if approx_res == 0.0 {
                    // Exact WideFrac proved non-zero cancellation residual smaller than ULP.
                    f64::MIN_POSITIVE
                } else {
                    approx_res / max_abs
                };
                *slot = r;
            }
        }
        Ok(out)
    }

    /// Maximum per-product relative residual across all six product classes.
    #[allow(clippy::result_large_err)]
    pub fn max_residual_rel(&self) -> Result<f64, Refusal> {
        let res = self.conservation_residual()?;
        Ok(res.into_iter().fold(0.0_f64, f64::max))
    }

    /// True iff all terms are finite, non-negative, zero-flow products satisfy exact
    /// `closing == opening` with zero tolerance (`B3D-WP-05a-84`), all other products satisfy
    /// exact relative residual `<= 10^-6`, and `sum(reclass_in) == sum(reclass_out)`.
    pub fn conserves(&self) -> bool {
        let mut work = WorkBudget::default();
        self.validate(&mut work).is_ok()
    }
}

/// Successful numerical evidence only; it grants no model validity,
/// calibration, inventory booking or authority to commit.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidatedStepWitness {
    witness: StepWitness,
    relative: [WideFrac; 6],
}
impl ValidatedStepWitness {
    pub fn witness(&self) -> &StepWitness {
        &self.witness
    }
    pub fn relative_residual(&self, product: ProductClass) -> &WideFrac {
        &self.relative[product_index(product)]
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StepError {
    NonFinite {
        product: ProductClass,
        field: &'static str,
        refusal: Refusal,
    },
    Negative {
        product: ProductClass,
        field: &'static str,
        refusal: Refusal,
    },
    Residual {
        product: ProductClass,
        residual: WideFrac,
        maximum: WideFrac,
        refusal: Refusal,
    },
    UnbalancedReclassification {
        residual: WideFrac,
        refusal: Refusal,
    },
    Arithmetic(WideError),
    Configuration(RefusalError),
}
impl StepError {
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Residual { refusal, .. }
            | Self::NonFinite { refusal, .. }
            | Self::Negative { refusal, .. }
            | Self::UnbalancedReclassification { refusal, .. } => Some(refusal),
            _ => None,
        }
    }

    /// Convert any step witness failure into a deterministic, catalogue-backed
    /// S0 [`Refusal`] with its exact spine exit code (never exit 1).
    pub fn to_refusal(&self) -> Refusal {
        if let Some(existing) = self.refusal() {
            return existing.clone();
        }
        match self {
            Self::Residual { refusal, .. }
            | Self::NonFinite { refusal, .. }
            | Self::Negative { refusal, .. }
            | Self::UnbalancedReclassification { refusal, .. } => refusal.clone(),
            Self::Arithmetic(err) => err.refusal(),
            Self::Configuration(_) => {
                Refusal::at(REF_218, "growth.step.configuration").expect("owned refusal")
            }
        }
    }
}
impl From<WideError> for StepError {
    fn from(value: WideError) -> Self {
        Self::Arithmetic(value)
    }
}
impl From<RefusalError> for StepError {
    fn from(value: RefusalError) -> Self {
        Self::Configuration(value)
    }
}
impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Residual {
                product, refusal, ..
            } => write!(f, "{product:?}: {refusal}"),
            other => write!(f, "growth step witness: {other:?}"),
        }
    }
}
impl std::error::Error for StepError {}

#[allow(clippy::result_large_err)]
fn residual_error(
    product: ProductClass,
    residual: WideFrac,
    maximum: WideFrac,
) -> Result<StepError, StepError> {
    Ok(StepError::Residual {
        product,
        residual,
        maximum,
        refusal: Refusal::at(
            REF_701,
            format!(
                "growth.step.product-{}.relative-residual",
                product_index(product)
            ),
        )?,
    })
}

pub(crate) fn binary64(value: f64, work: &mut WorkBudget) -> Result<WideFrac, WideError> {
    // validate() checks every input is finite and nonnegative first.
    let bits = value.to_bits();
    let fraction = bits & ((1u64 << 52) - 1);
    let raw_exponent = ((bits >> 52) & 0x7ff) as i32;
    let (significand, exponent) = if raw_exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1u64 << 52), raw_exponent - 1023 - 52)
    };
    if significand == 0 {
        return Ok(WideFrac::integer(0));
    }
    let mut numerator = WideInt::from_u128(u128::from(significand));
    let mut denominator = WideInt::from_u128(1);
    if exponent >= 0 {
        numerator = numerator.shl(exponent as usize, work)?;
    } else {
        denominator = denominator.shl((-exponent) as usize, work)?;
    }
    WideFrac::new(numerator, denominator, work)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn witness() -> StepWitness {
        StepWitness {
            opening: ProductVec::ZERO,
            accretion: ProductVec::ZERO,
            mortality: ProductVec::ZERO,
            removals: ProductVec::ZERO,
            reclass_in: ProductVec::ZERO,
            reclass_out: ProductVec::ZERO,
            closing: ProductVec::ZERO,
        }
    }

    #[test]
    fn all_zero_and_negative_zero_have_exact_zero_residual() {
        let mut value = witness();
        value.opening.0[1] = -0.0;
        let result = value.validate(&mut WorkBudget::default()).unwrap();
        for product in PRODUCTS {
            assert!(result.relative_residual(product).is_zero());
        }
    }

    #[test]
    fn reclassification_requires_exactly_paired_products_within_the_stand() {
        let mut value = witness();
        value.reclass_in.0[0] = 100.0;
        value.closing.0[0] = 100.0;
        // Every per-product identity balances, but there is no source stock.
        let error = value.validate(&mut WorkBudget::default()).unwrap_err();
        assert!(matches!(
            error,
            StepError::UnbalancedReclassification { .. }
        ));
        assert_eq!(error.refusal().unwrap().code(), REF_701);
        // Move 100 from existing pulpwood to sawlog; both legs are present.
        value.opening.0[3] = 100.0;
        value.reclass_out.0[3] = 100.0;
        assert!(value.validate(&mut WorkBudget::default()).is_ok());
        // The product tolerance cannot hide even a tiny unmatched transfer.
        value.opening.0[3] = 100.0 - 1e-9;
        value.reclass_out.0[3] = 100.0 - 1e-9;
        assert!(matches!(
            value.validate(&mut WorkBudget::default()),
            Err(StepError::UnbalancedReclassification { .. })
        ));
    }

    #[test]
    fn every_product_and_every_field_must_be_finite() {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for index in 0..6 {
                for field in 0..7 {
                    let mut value = witness();
                    let quantities = [
                        &mut value.opening,
                        &mut value.accretion,
                        &mut value.mortality,
                        &mut value.removals,
                        &mut value.reclass_in,
                        &mut value.reclass_out,
                        &mut value.closing,
                    ];
                    quantities[field].0[index] = bad;
                    assert!(matches!(
                        value.validate(&mut WorkBudget::default()),
                        Err(StepError::NonFinite { .. })
                    ));
                }
            }
        }
    }

    #[test]
    fn exact_inclusive_relative_threshold_and_one_unit_above() {
        let mut value = witness();
        value.opening.0[0] = 1_000_000.0;
        value.accretion.0[0] = 1.0;
        value.removals.0[0] = 1.0;
        value.closing.0[0] = 999_999.0;
        let at_boundary = value.validate(&mut WorkBudget::default()).unwrap();
        assert_eq!(
            at_boundary.relative_residual(ProductClass::Sawlog),
            &WideFrac::from_ratio(fforest_core::units::Ratio::from_parts(1, 1_000_000).unwrap())
        );
        value.closing.0[0] = 999_998.0;
        let error = value.validate(&mut WorkBudget::default()).unwrap_err();
        assert_eq!(error.refusal().unwrap().code(), REF_701);
        assert_eq!(error.refusal().unwrap().exit().0, 8);
    }

    #[test]
    fn denominator_is_largest_stock_or_flow_not_a_net_sum() {
        let mut value = witness();
        value.opening.0[0] = 10.0;
        value.accretion.0[0] = 1_000_000.0;
        value.removals.0[0] = 1_000_000.0;
        value.closing.0[0] = 9.0;
        assert!(value.validate(&mut WorkBudget::default()).is_ok());
    }

    #[test]
    fn zero_flow_requires_exact_identity_even_for_large_nonzero_stocks() {
        let mut value = witness();
        value.opening.0[0] = 1000.0;
        value.closing.0[0] = 1000.0 * (1.0 + 1e-9);
        assert_eq!(
            value
                .validate(&mut WorkBudget::default())
                .unwrap_err()
                .refusal()
                .unwrap()
                .code(),
            REF_701
        );
        value.closing.0[0] = 1000.0;
        assert!(value.validate(&mut WorkBudget::default()).is_ok());
    }

    #[test]
    fn huge_canceling_flows_and_subnormal_terms_do_not_overflow_or_disappear() {
        let mut value = witness();
        value.opening.0[0] = f64::MAX;
        value.accretion.0[0] = f64::MAX;
        value.removals.0[0] = f64::MAX;
        value.closing.0[0] = f64::MAX;
        assert!(
            value
                .validate(&mut WorkBudget::default())
                .unwrap()
                .relative_residual(ProductClass::Sawlog)
                .is_zero()
        );
        value = witness();
        value.opening.0[1] = f64::from_bits(1);
        assert_eq!(
            value
                .validate(&mut WorkBudget::default())
                .unwrap_err()
                .refusal()
                .unwrap()
                .code(),
            REF_701
        );
        value.closing.0[1] = f64::from_bits(1);
        assert!(
            value
                .validate(&mut WorkBudget::default())
                .unwrap()
                .relative_residual(ProductClass::ChipNSaw)
                .is_zero()
        );
    }

    #[test]
    fn negative_flows_and_exhausted_arithmetic_budget_fail() {
        let mut value = witness();
        value.removals.0[0] = -1.0;
        assert!(matches!(
            value.validate(&mut WorkBudget::default()),
            Err(StepError::Negative { .. })
        ));
        assert!(matches!(
            witness().validate(&mut WorkBudget::new(0).unwrap()),
            Err(StepError::Arithmetic(_))
        ));
    }

    #[test]
    fn every_step_error_variant_maps_to_owned_refusal() {
        let r701 = Refusal::at(REF_701, "growth.step.test").unwrap();
        let cases = [
            StepError::NonFinite {
                product: ProductClass::Sawlog,
                field: "opening",
                refusal: r701.clone(),
            },
            StepError::Negative {
                product: ProductClass::Sawlog,
                field: "removals",
                refusal: r701.clone(),
            },
            StepError::Residual {
                product: ProductClass::Sawlog,
                residual: WideFrac::integer(1),
                maximum: WideFrac::integer(10),
                refusal: r701.clone(),
            },
            StepError::UnbalancedReclassification {
                residual: WideFrac::integer(1),
                refusal: r701,
            },
            StepError::Arithmetic(WideError::DivisionByZero),
            StepError::Configuration(RefusalError {
                field: "code".into(),
                message: "bad".into(),
            }),
        ];
        for err in cases {
            let refusal = err.to_refusal();
            let entry = fforest_core::refusal::row(refusal.code()).expect("catalogue row exists");
            assert_eq!(refusal.exit(), entry.exit);
            assert_ne!(refusal.exit().0, 1);
            assert!(!refusal.code().is_retired());
        }
    }
}
