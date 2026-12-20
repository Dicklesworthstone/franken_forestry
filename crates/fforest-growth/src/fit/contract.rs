//! FS-04 / FS-05 fit contract enforcement, `ProductionEstimator`, `FitReceipt` (`FMT-FITREC-1`),
//! and P-8 `GrowthCard` v1 binding (`BD-167`, `INV-GROW-18`, `B3D-WP-05a-03`, `-10`, `-46`, `-47`,
//! `-48`, `-56`).

use super::cluster::Cr1Covariance;
use super::{
    GrowthEstimand, GrowthEstimatorKind, GrowthFitContract, HeightChangeRule, MortalityEstimand,
};
use crate::cards::{GROWTH_CARD_DOMAIN, GrowthValidity};
use crate::families::DataLineage;
use crate::state::FormSpecHash;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::FIA_UNIT_INCHES;
use fforest_core::ids::{CardRef, Digest32, SourceRef};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::units::{EvidenceClass, QtyValue};

/// BLAKE3 `derive_key` domain for `FitReceipt` (`FMT-FITREC-1`, `B3D-WP-05a-48`).
pub const FIT_RECEIPT_DOMAIN: &str = "FMT-FITREC-1";

/// Card `kind` label for fitted growth cards (`B3D-WP-05a-10`).
pub const FITTED_GROWTH_CARD_KIND: &str = "GrowthFit";

#[allow(clippy::result_large_err)]
fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, CanonicalError> {
    let field = value
        .get(key)
        .ok_or_else(|| CanonicalError::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

/// Validate a §8.4 `QtyValue` required to be in inches (`MeasUnit(7)` = `FIA_UNIT_INCHES`,
/// `B3D-WP-05a-03`). Refuses `FFOREST-REF-218` on wrong unit, nonfinite value, or out-of-range sign.
#[allow(clippy::result_large_err)]
pub fn validate_inches_qty(qty: &QtyValue, strict_positive: bool) -> Result<f64, Refusal> {
    if qty.unit != FIA_UNIT_INCHES || !qty.v.is_finite() {
        return Err(ref_218("growth.fit.contract.inches_unit"));
    }
    if strict_positive {
        if qty.v <= 0.0 {
            return Err(ref_218("growth.fit.contract.inches_positive"));
        }
    } else if qty.v < 0.0 {
        return Err(ref_218("growth.fit.contract.inches_nonnegative"));
    }
    Ok(qty.v)
}

/// Production-admitted growth estimators (`INV-GROW-18`, `B3D-WP-05a-47`).
///
/// `NormalizedTruncatedLik` and `PositiveOnlyFoil` do **not** convert into this enum, so no
/// production fit or card decoder can accept them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProductionEstimator {
    LatentEndpointEiv { meas_sd_in: f64, rounding_in: f64 },
    HurdleCensoredEiv { meas_sd_in: f64, rounding_in: f64 },
}

impl ProductionEstimator {
    #[allow(clippy::result_large_err)]
    pub fn from_kind(kind: &GrowthEstimatorKind) -> Result<Self, Refusal> {
        match kind {
            GrowthEstimatorKind::LatentEndpointEiv { meas_sd, rounding } => Ok(
                Self::LatentEndpointEiv {
                    meas_sd_in: validate_inches_qty(meas_sd, true)?,
                    rounding_in: validate_inches_qty(rounding, false)?,
                },
            ),
            GrowthEstimatorKind::HurdleCensoredEiv { meas_sd, rounding } => Ok(
                Self::HurdleCensoredEiv {
                    meas_sd_in: validate_inches_qty(meas_sd, true)?,
                    rounding_in: validate_inches_qty(rounding, false)?,
                },
            ),
            GrowthEstimatorKind::NormalizedTruncatedLik | GrowthEstimatorKind::PositiveOnlyFoil => {
                Err(ref_218("growth.fit.contract.non_production_estimator"))
            }
        }
    }

    pub const fn meas_sd_in(self) -> f64 {
        match self {
            Self::LatentEndpointEiv { meas_sd_in, .. }
            | Self::HurdleCensoredEiv { meas_sd_in, .. } => meas_sd_in,
        }
    }

    pub const fn rounding_in(self) -> f64 {
        match self {
            Self::LatentEndpointEiv { rounding_in, .. }
            | Self::HurdleCensoredEiv { rounding_in, .. } => rounding_in,
        }
    }
}

/// Production-admitted mortality estimands at M0–M1 (`B3D-WP-05a-56`).
///
/// Only `IndependentCensoring` is constructible in production; `CompetingRiskHarvest` and
/// `SensitivityBand` are refused (`FFOREST-REF-218`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProductionMortalityEstimand {
    IndependentCensoring { assumption: String },
}

impl ProductionMortalityEstimand {
    #[allow(clippy::result_large_err)]
    pub fn from_estimand(estimand: &MortalityEstimand) -> Result<Self, Refusal> {
        match estimand {
            MortalityEstimand::IndependentCensoring { assumption } => {
                if assumption.trim().is_empty() {
                    return Err(ref_218("growth.fit.contract.empty_censoring_assumption"));
                }
                Ok(Self::IndependentCensoring {
                    assumption: assumption.clone(),
                })
            }
            MortalityEstimand::CompetingRiskHarvest
            | MortalityEstimand::SensitivityBand { .. } => {
                Err(ref_218("growth.fit.contract.non_production_mortality_estimand"))
            }
        }
    }
}

/// Validated production fit contract produced by [`check`].
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedProductionContract {
    pub estimand: GrowthEstimand,
    pub mortality: ProductionMortalityEstimand,
    pub estimator: ProductionEstimator,
    pub height_change_rule: HeightChangeRule,
}

/// Validate a [`GrowthFitContract`] for production estimation and card admission (`INV-GROW-18`,
/// `B3D-WP-05a-03`, `-47`, `-56`).
///
/// Refuses `FFOREST-REF-218` if:
/// - `estimator` does not convert to [`ProductionEstimator`] (rejects `PositiveOnlyFoil` and
///   `NormalizedTruncatedLik`),
/// - `includes_nonpositive` is `false`,
/// - `mortality_estimand` is not `IndependentCensoring` with a nonempty assumption,
/// - `estimand` is `NormalizedTruncated` (not production-admitted) or carries a non-inch floor,
/// - `meas_sd` or `rounding` is not in inches (`FIA_UNIT_INCHES`).
#[allow(clippy::result_large_err)]
pub fn check(contract: &GrowthFitContract) -> Result<CheckedProductionContract, Refusal> {
    if !contract.includes_nonpositive {
        return Err(ref_218("growth.fit.contract.excludes_nonpositive"));
    }
    let estimator = ProductionEstimator::from_kind(&contract.estimator)?;
    let mortality = ProductionMortalityEstimand::from_estimand(&contract.mortality_estimand)?;
    match &contract.estimand {
        GrowthEstimand::SurvivorConditional | GrowthEstimand::JointCohortSurvival => {}
        GrowthEstimand::NormalizedTruncated { floor } => {
            let _ = validate_inches_qty(floor, false)?;
            return Err(ref_218("growth.fit.contract.normalized_truncated_unadmitted"));
        }
    }
    Ok(CheckedProductionContract {
        estimand: contract.estimand.clone(),
        mortality,
        estimator,
        height_change_rule: contract.height_change_rule,
    })
}

/// K1 calibration receipt for a growth/mortality fit (`FMT-FITREC-1`, `B3D-WP-05a-48`).
///
/// Returned in memory alongside the fitted card (or alone with `converged = false` when an
/// optimizer fails to converge). Encoded in P-8 canonical JSON and hashed under
/// `derive_key("FMT-FITREC-1")`.
#[derive(Clone, Debug, PartialEq)]
pub struct FitReceipt {
    pub contract: GrowthFitContract,
    pub lineage: DataLineage,
    pub form: FormSpecHash,
    pub stems: u64,
    pub pairs: u64,
    pub counties: u32,
    pub cv_nll_path: Vec<f64>,
    pub params: Vec<f64>,
    pub cr1_cov: Cr1Covariance,
    pub recovery: Option<Digest32>,
    pub determinism: DeterminismClass,
    pub converged: bool,
}

impl FitReceipt {
    /// Encode as canonical P-8 JSON bytes.
    #[allow(clippy::result_large_err)]
    pub fn to_p8(&self) -> Result<Vec<u8>, Refusal> {
        self.cr1_cov.check()?;
        canonical::to_bytes(self).map_err(|_| ref_218("growth.fit.receipt.encode"))
    }

    /// Decode from canonical P-8 JSON bytes.
    #[allow(clippy::result_large_err)]
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|_| ref_218("growth.fit.receipt.decode"))
    }

    /// Compute `BLAKE3 derive_key("FMT-FITREC-1")` over canonical P-8 bytes (`B3D-WP-05a-48`).
    #[allow(clippy::result_large_err)]
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        let bytes = self.to_p8()?;
        Ok(Digest32::derive(FIT_RECEIPT_DOMAIN, &bytes))
    }
}

impl Canonical for FitReceipt {
    fn to_value(&self) -> Value {
        obj([
            ("contract", self.contract.to_value()),
            ("converged", self.converged.to_value()),
            ("counties", self.counties.to_value()),
            ("cr1_cov", self.cr1_cov.to_value()),
            ("cv_nll_path", self.cv_nll_path.to_value()),
            ("determinism", self.determinism.to_value()),
            ("form", self.form.to_value()),
            ("lineage", self.lineage.to_value()),
            ("pairs", self.pairs.to_value()),
            ("params", self.params.to_value()),
            ("recovery", self.recovery.to_value()),
            ("stems", self.stems.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "contract",
                "converged",
                "counties",
                "cr1_cov",
                "cv_nll_path",
                "determinism",
                "form",
                "lineage",
                "pairs",
                "params",
                "recovery",
                "stems",
            ],
        )?;
        let cv_nll_path: Vec<f64> = read_field(value, "cv_nll_path")?;
        let params: Vec<f64> = read_field(value, "params")?;
        if !cv_nll_path.iter().all(|v| v.is_finite()) || !params.iter().all(|v| v.is_finite()) {
            return Err(CanonicalError::new(0, "nonfinite values in FitReceipt"));
        }
        Ok(Self {
            contract: read_field(value, "contract")?,
            lineage: read_field(value, "lineage")?,
            form: read_field(value, "form")?,
            stems: read_field(value, "stems")?,
            pairs: read_field(value, "pairs")?,
            counties: read_field(value, "counties")?,
            cv_nll_path,
            params,
            cr1_cov: read_field(value, "cr1_cov")?,
            recovery: read_field(value, "recovery")?,
            determinism: read_field(value, "determinism")?,
            converged: read_field(value, "converged")?,
        })
    }
}

/// Fitted parameter payload carried inside a P-8 `GrowthCard` v1 body (`B3D-WP-05a-10`, `-48`).
#[derive(Clone, Debug, PartialEq)]
pub struct FittedCardBody {
    pub contract: GrowthFitContract,
    pub receipt_digest: Digest32,
    pub volume_edition: String,
    pub params: Vec<f64>,
    pub cr1_cov: Cr1Covariance,
}

impl Canonical for FittedCardBody {
    fn to_value(&self) -> Value {
        obj([
            ("contract", self.contract.to_value()),
            ("cr1_cov", self.cr1_cov.to_value()),
            ("params", self.params.to_value()),
            ("receipt_digest", self.receipt_digest.to_value()),
            ("volume_edition", self.volume_edition.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "contract",
                "cr1_cov",
                "params",
                "receipt_digest",
                "volume_edition",
            ],
        )?;
        let params: Vec<f64> = read_field(value, "params")?;
        if !params.iter().all(|v| v.is_finite()) {
            return Err(CanonicalError::new(0, "nonfinite params in FittedCardBody"));
        }
        let volume_edition: String = read_field(value, "volume_edition")?;
        if volume_edition.is_empty() {
            return Err(CanonicalError::new(0, "empty volume_edition"));
        }
        Ok(Self {
            contract: read_field(value, "contract")?,
            receipt_digest: read_field(value, "receipt_digest")?,
            volume_edition,
            params,
            cr1_cov: read_field(value, "cr1_cov")?,
        })
    }
}

/// Canonical P-8 JSON v1 `GrowthCard` envelope (`{ kind, form, validity, source, evidence, body }`,
/// `B3D-WP-05a-10`). `CardRef = derive_key("GrowthCard")` over the canonical P-8 bytes of this struct.
#[derive(Clone, Debug, PartialEq)]
pub struct FittedCardEnvelope {
    pub kind: String,
    pub form: FormSpecHash,
    pub validity: GrowthValidity,
    pub source: SourceRef,
    pub evidence: EvidenceClass,
    pub body: FittedCardBody,
}

impl FittedCardEnvelope {
    /// Encode as canonical P-8 JSON bytes and compute `CardRef = derive_key("GrowthCard")`.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_and_ref(&self) -> Result<(Vec<u8>, CardRef), Refusal> {
        if self.kind != FITTED_GROWTH_CARD_KIND {
            return Err(ref_218("growth.fit.card.kind"));
        }
        check(&self.body.contract)?;
        self.body.cr1_cov.check()?;
        self.validity.validate()?;
        let bytes = canonical::to_bytes(self).map_err(|_| ref_218("growth.fit.card.encode"))?;
        let card_ref = CardRef(Digest32::derive(GROWTH_CARD_DOMAIN, &bytes));
        Ok((bytes, card_ref))
    }
}

impl Canonical for FittedCardEnvelope {
    fn to_value(&self) -> Value {
        obj([
            ("body", self.body.to_value()),
            ("evidence", self.evidence.to_value()),
            ("form", self.form.to_value()),
            ("kind", self.kind.to_value()),
            ("source", self.source.to_value()),
            ("validity", self.validity.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["body", "evidence", "form", "kind", "source", "validity"],
        )?;
        Ok(Self {
            kind: read_field(value, "kind")?,
            form: read_field(value, "form")?,
            validity: read_field(value, "validity")?,
            source: read_field(value, "source")?,
            evidence: read_field(value, "evidence")?,
            body: read_field(value, "body")?,
        })
    }
}

/// Complete in-memory fitted card bound to its `FitReceipt` (`B3D-WP-05a-10`, `-48`).
#[derive(Clone, Debug, PartialEq)]
pub struct FittedCard {
    pub card_bytes: Vec<u8>,
    pub card_ref: CardRef,
    pub envelope: FittedCardEnvelope,
    pub receipt: FitReceipt,
    pub receipt_digest: Digest32,
}

/// Outcome returned by [`bind_card`]: when `receipt.converged == false`, `card` is `None` while the
/// receipt (with `converged = false`) and its digest are still returned (`B3D-WP-05a-46`, `-48`).
#[derive(Clone, Debug, PartialEq)]
pub struct FitOutcome {
    pub card: Option<FittedCard>,
    pub receipt: FitReceipt,
    pub receipt_digest: Digest32,
}

/// Metadata supplied by the caller to bind a converged fit into a `GrowthCard` v1 envelope.
#[derive(Clone, Debug, PartialEq)]
pub struct CardBindingMeta {
    pub validity: GrowthValidity,
    pub source: SourceRef,
    pub evidence: EvidenceClass,
    pub volume_edition: String,
}

/// Bind a [`FitReceipt`] into a canonical P-8 `GrowthCard` (`B3D-WP-05a-10`, `-46`, `-47`, `-48`).
///
/// - Refuses `FFOREST-REF-218` if `receipt.contract` fails [`check`] or `volume_edition` is empty.
/// - If `!receipt.converged`, returns `FitOutcome { card: None, receipt, receipt_digest }` (never
///   emits a card for a non-converged fit).
#[allow(clippy::result_large_err)]
pub fn bind_card(receipt: FitReceipt, meta: CardBindingMeta) -> Result<FitOutcome, Refusal> {
    check(&receipt.contract)?;
    meta.validity.validate()?;
    if meta.volume_edition.is_empty() {
        return Err(ref_218("growth.fit.card.empty_volume_edition"));
    }
    let receipt_digest = receipt.digest()?;
    if !receipt.converged {
        return Ok(FitOutcome {
            card: None,
            receipt,
            receipt_digest,
        });
    }
    let body = FittedCardBody {
        contract: receipt.contract.clone(),
        receipt_digest,
        volume_edition: meta.volume_edition,
        params: receipt.params.clone(),
        cr1_cov: receipt.cr1_cov.clone(),
    };
    let envelope = FittedCardEnvelope {
        kind: FITTED_GROWTH_CARD_KIND.to_owned(),
        form: receipt.form,
        validity: meta.validity,
        source: meta.source,
        evidence: meta.evidence,
        body,
    };
    let (card_bytes, card_ref) = envelope.to_p8_and_ref()?;
    Ok(FitOutcome {
        card: Some(FittedCard {
            card_bytes,
            card_ref,
            envelope,
            receipt: receipt.clone(),
            receipt_digest,
        }),
        receipt,
        receipt_digest,
    })
}

/// Decode and validate a fitted `GrowthCard` from P-8 bytes (`B3D-WP-05a-10`, `-47`).
///
/// Refuses `FFOREST-REF-218` if:
/// - the bytes are malformed P-8 or have the wrong `kind`,
/// - `expected_ref` is `Some(r)` and `derive_key("GrowthCard", bytes) != r.0`,
/// - `body.contract` does not pass [`check`] (e.g. `PositiveOnlyFoil`, `NormalizedTruncatedLik`,
///   `includes_nonpositive = false`, non-inch units, or non-production mortality estimand).
#[allow(clippy::result_large_err)]
pub fn decode_fitted_card(
    bytes: &[u8],
    expected_ref: Option<CardRef>,
) -> Result<(CardRef, FittedCardEnvelope), Refusal> {
    let computed = CardRef(Digest32::derive(GROWTH_CARD_DOMAIN, bytes));
    if let Some(exp) = expected_ref
        && exp != computed
    {
        return Err(ref_218("growth.fit.card.digest_mismatch"));
    }
    let envelope: FittedCardEnvelope =
        canonical::from_bytes(bytes).map_err(|_| ref_218("growth.fit.card.decode"))?;
    if envelope.kind != FITTED_GROWTH_CARD_KIND {
        return Err(ref_218("growth.fit.card.kind"));
    }
    check(&envelope.body.contract)?;
    envelope.validity.validate()?;
    Ok((computed, envelope))
}

#[cfg(test)]
pub(crate) mod test_helpers {
    use super::*;
    use crate::cards::{ClimateClassSet, RegimeClassSet, ReleaseSupport};
    use fforest_core::ids::SupportRef;
    use fforest_core::units::{BasisSet, Interval};
    use std::collections::BTreeSet;

    pub(crate) fn inches(v: f64) -> QtyValue {
        QtyValue {
            v,
            unit: FIA_UNIT_INCHES,
            bases: BasisSet::new(),
        }
    }

    pub(crate) fn sample_validity() -> GrowthValidity {
        let mut regimes = BTreeSet::new();
        regimes.insert("fs1:loblolly-planted-coastal-plain".to_owned());
        let mut climate = BTreeSet::new();
        climate.insert("gulf-south-humid".to_owned());
        GrowthValidity {
            site_index: Interval::new(50.0, 90.0).unwrap(),
            age_y: Interval::new(0.0, 45.0).unwrap(),
            dbh_in_max: 24.0,
            ba_ft2_ac: Interval::new(0.0, 200.0).unwrap(),
            sdi_max: 450.0,
            release: ReleaseSupport::new(
                vec![(20, 10), (50, 25)],
                Digest32::derive("fit/test", b"release"),
            )
            .unwrap(),
            regimes: RegimeClassSet(regimes),
            climate: ClimateClassSet(climate),
            support: SupportRef(Digest32::derive("fit/test", b"support")),
        }
    }

    pub(crate) fn sample_production_contract(estimand: GrowthEstimand) -> GrowthFitContract {
        GrowthFitContract {
            estimand,
            mortality_estimand: MortalityEstimand::IndependentCensoring {
                assumption: "non-informative harvest censoring".to_owned(),
            },
            estimator: GrowthEstimatorKind::LatentEndpointEiv {
                meas_sd: inches(0.15),
                rounding: inches(0.1),
            },
            includes_nonpositive: true,
            height_change_rule: HeightChangeRule::ExplicitCovariate,
        }
    }

    pub(crate) fn sample_receipt(contract: GrowthFitContract, converged: bool) -> FitReceipt {
        FitReceipt {
            contract,
            lineage: DataLineage::None,
            form: Digest32::derive("fit/test", b"form-v1"),
            stems: 6000,
            pairs: 600,
            counties: 60,
            cv_nll_path: vec![1200.0, 950.0, 940.0],
            params: vec![0.60, 0.85, -0.006, 0.015, 0.3354],
            cr1_cov: Cr1Covariance {
                dim: 2,
                clusters: 60,
                entries: vec![0.01, 0.0, 0.0, 0.02],
            }
            .validated()
            .unwrap(),
            recovery: Some(Digest32::derive("fit/test", b"recover")),
            determinism: DeterminismClass::BitwisePortable,
            converged,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_helpers::*;
    use super::*;
    use fforest_core::data_contract::FIA_UNIT_METRES;
    use fforest_core::units::BasisSet;

    #[test]
    fn cr1_refuses_edited_receipts_and_envelopes() {
        let mut receipt = sample_receipt(
            sample_production_contract(GrowthEstimand::SurvivorConditional),
            true,
        );
        let meta = CardBindingMeta {
            validity: sample_validity(),
            source: SourceRef(Digest32::derive("fit/test", b"source")),
            evidence: EvidenceClass::ModelledCalibrated,
            volume_edition: "NSVB-2023".to_owned(),
        };
        let mut card = bind_card(receipt.clone(), meta.clone())
            .unwrap()
            .card
            .unwrap();
        card.envelope.body.cr1_cov.entries[0] = -1.;
        assert_eq!(card.envelope.to_p8_and_ref().unwrap_err().code(), REF_218);
        // The typed encoder also validates the inverse conversion. Feed the
        // wire reader syntactically canonical but semantically invalid bytes.
        assert!(canonical::to_bytes(&card.envelope).is_err());
        let raw = canonical::encode(&card.envelope.to_value()).unwrap();
        assert_eq!(decode_fitted_card(&raw, None).unwrap_err().code(), REF_218);
        receipt.cr1_cov.entries.pop();
        assert_eq!(receipt.digest().unwrap_err().code(), REF_218);
        assert_eq!(
            bind_card(receipt.clone(), meta).unwrap_err().code(),
            REF_218
        );
        assert!(canonical::to_bytes(&receipt).is_err());
        let raw = canonical::encode(&receipt.to_value()).unwrap();
        assert_eq!(FitReceipt::from_p8(&raw).unwrap_err().code(), REF_218);
    }

    #[test]
    fn card_binds_growth_fit_contract() {
        let base_contract = sample_production_contract(GrowthEstimand::SurvivorConditional);
        let receipt = sample_receipt(base_contract.clone(), true);
        let meta = CardBindingMeta {
            validity: sample_validity(),
            source: SourceRef(Digest32::derive("fit/test", b"src")),
            evidence: EvidenceClass::ModelledCalibrated,
            volume_edition: "NSVB-2023".to_owned(),
        };
        let out = bind_card(receipt, meta.clone()).unwrap();
        let card = out.card.expect("converged card");
        assert_eq!(card.envelope.body.contract, base_contract);
        assert_eq!(card.envelope.body.receipt_digest, card.receipt_digest);

        // Changing any contract field changes the card digest.
        let mut alt = base_contract.clone();
        alt.height_change_rule = HeightChangeRule::SeparateStratum;
        let out2 = bind_card(sample_receipt(alt, true), meta.clone()).unwrap();
        assert_ne!(card.card_ref, out2.card.unwrap().card_ref);

        let mut alt2 = base_contract;
        alt2.estimator = GrowthEstimatorKind::HurdleCensoredEiv {
            meas_sd: inches(0.15),
            rounding: inches(0.1),
        };
        let out3 = bind_card(sample_receipt(alt2, true), meta.clone()).unwrap();
        assert_ne!(card.card_ref, out3.card.unwrap().card_ref);

        // Non-converged fit returns no card and a receipt with converged = false.
        let nonconv = bind_card(
            sample_receipt(sample_production_contract(GrowthEstimand::SurvivorConditional), false),
            meta,
        )
        .unwrap();
        assert!(nonconv.card.is_none());
        assert!(!nonconv.receipt.converged);
    }

    #[test]
    fn fit_receipt_fmt_fitrec_1() {
        let contract = sample_production_contract(GrowthEstimand::SurvivorConditional);
        let receipt = sample_receipt(contract, true);
        let p8 = receipt.to_p8().unwrap();
        let decoded = FitReceipt::from_p8(&p8).unwrap();
        assert_eq!(decoded, receipt);
        assert_eq!(decoded.determinism, DeterminismClass::BitwisePortable);
        let expected_dig = Digest32::derive(FIT_RECEIPT_DOMAIN, &p8);
        assert_eq!(receipt.digest().unwrap(), expected_dig);
    }

    #[test]
    fn fitted_card_growthcard_format() {
        let contract = sample_production_contract(GrowthEstimand::SurvivorConditional);
        let receipt = sample_receipt(contract, true);
        let meta = CardBindingMeta {
            validity: sample_validity(),
            source: SourceRef(Digest32::derive("fit/test", b"src")),
            evidence: EvidenceClass::ModelledCalibrated,
            volume_edition: "NSVB-2023".to_owned(),
        };
        let card = bind_card(receipt, meta).unwrap().card.unwrap();
        let expected_ref = CardRef(Digest32::derive(GROWTH_CARD_DOMAIN, &card.card_bytes));
        assert_eq!(card.card_ref, expected_ref);

        let (dec_ref, dec_env) = decode_fitted_card(&card.card_bytes, Some(card.card_ref)).unwrap();
        assert_eq!(dec_ref, card.card_ref);
        assert_eq!(dec_env, card.envelope);

        // Tampered digest refuses 218.
        let wrong_ref = CardRef(Digest32::derive("wrong", b"card"));
        assert_eq!(
            decode_fitted_card(&card.card_bytes, Some(wrong_ref))
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn survivor_conditional_not_cohort() {
        let c1 = sample_production_contract(GrowthEstimand::SurvivorConditional);
        let c2 = sample_production_contract(GrowthEstimand::JointCohortSurvival);
        let meta = CardBindingMeta {
            validity: sample_validity(),
            source: SourceRef(Digest32::derive("fit/test", b"src")),
            evidence: EvidenceClass::ModelledCalibrated,
            volume_edition: "NSVB-2023".to_owned(),
        };
        let card1 = bind_card(sample_receipt(c1, true), meta.clone())
            .unwrap()
            .card
            .unwrap();
        let card2 = bind_card(sample_receipt(c2, true), meta)
            .unwrap()
            .card
            .unwrap();
        assert_ne!(card1.card_ref, card2.card_ref);
        assert_ne!(card1.receipt_digest, card2.receipt_digest);
        assert_eq!(
            card1.envelope.body.contract.estimand,
            GrowthEstimand::SurvivorConditional
        );
        assert_eq!(
            card2.envelope.body.contract.estimand,
            GrowthEstimand::JointCohortSurvival
        );
    }

    #[test]
    fn wrong_inch_unit_refuses_218() {
        let mut contract = sample_production_contract(GrowthEstimand::SurvivorConditional);
        contract.estimator = GrowthEstimatorKind::LatentEndpointEiv {
            meas_sd: QtyValue {
                v: 0.15,
                unit: FIA_UNIT_METRES,
                bases: BasisSet::new(),
            },
            rounding: inches(0.1),
        };
        assert_eq!(check(&contract).unwrap_err().code(), REF_218);
    }

    #[test]
    fn positive_only_foil_testpit_only() {
        use crate::fit::design::build_growth_design;
        use crate::fit::eiv::run_positive_only_foil;
        use crate::fit::recovery::{PROBE_ZERO_FOIL_MIN_IN, Probe, RecoveryDgp};

        // 1) PositiveOnlyFoil and NormalizedTruncatedLik cannot convert to ProductionEstimator.
        assert_eq!(
            ProductionEstimator::from_kind(&GrowthEstimatorKind::PositiveOnlyFoil)
                .unwrap_err()
                .code(),
            REF_218
        );
        assert_eq!(
            ProductionEstimator::from_kind(&GrowthEstimatorKind::NormalizedTruncatedLik)
                .unwrap_err()
                .code(),
            REF_218
        );

        // 2) Any card whose contract names PositiveOnlyFoil or sets includes_nonpositive = false
        //    decodes as malformed (FFOREST-REF-218).
        let foil_contract = GrowthFitContract {
            estimand: GrowthEstimand::SurvivorConditional,
            mortality_estimand: MortalityEstimand::IndependentCensoring {
                assumption: "test".to_owned(),
            },
            estimator: GrowthEstimatorKind::PositiveOnlyFoil,
            includes_nonpositive: true,
            height_change_rule: HeightChangeRule::ExplicitCovariate,
        };
        assert_eq!(check(&foil_contract).unwrap_err().code(), REF_218);

        let mut trunc_contract = sample_production_contract(GrowthEstimand::SurvivorConditional);
        trunc_contract.includes_nonpositive = false;
        assert_eq!(check(&trunc_contract).unwrap_err().code(), REF_218);

        for bad_contract in [foil_contract, trunc_contract] {
            let bad_env = FittedCardEnvelope {
                kind: FITTED_GROWTH_CARD_KIND.to_owned(),
                form: Digest32::derive("fit/test", b"bad-form"),
                validity: sample_validity(),
                source: SourceRef(Digest32::derive("fit/test", b"bad-src")),
                evidence: EvidenceClass::ModelledCalibrated,
                body: FittedCardBody {
                    contract: bad_contract,
                    receipt_digest: Digest32::derive("fit/test", b"bad-rec"),
                    volume_edition: "NSVB-2023".to_owned(),
                    params: vec![0.1, 0.2],
                    cr1_cov: Cr1Covariance {
                        dim: 2,
                        clusters: 10,
                        entries: vec![0.01, 0.0, 0.0, 0.01],
                    }
                    .validated()
                    .unwrap(),
                },
            };
            let raw_bytes = canonical::to_bytes(&bad_env).unwrap();
            assert_eq!(decode_fitted_card(&raw_bytes, None).unwrap_err().code(), REF_218);
        }

        // 3) Under cfg(test), PositiveOnlyFoil on Probe (1) (DDS_5* == 0) shows phantom growth
        //    mean ΔDBH >= 0.15 in (exact ~0.2076 in).
        let corpus = RecoveryDgp::new(Probe::Zero).simulate(0).unwrap();
        let design = build_growth_design(
            &corpus,
            None,
            None,
            HeightChangeRule::ExplicitCovariate,
        )
        .unwrap();
        let foil = run_positive_only_foil(&design).unwrap();
        assert!(
            foil.mean_positive_ddbh_in >= PROBE_ZERO_FOIL_MIN_IN,
            "expected foil mean ΔDBH >= {PROBE_ZERO_FOIL_MIN_IN}, got {}",
            foil.mean_positive_ddbh_in
        );
        assert!(
            (foil.mean_positive_ddbh_in - 0.2076).abs() < 0.02,
            "foil mean ΔDBH {} should be near 0.2076",
            foil.mean_positive_ddbh_in
        );
    }
}
