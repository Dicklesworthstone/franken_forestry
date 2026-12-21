//! Shared K1 identity for a fitted model (§14.4).
//!
//! A fit exists before there is a belief update or an inflation estimate.
//! The skill computation later re-forms this same ID with a frozen scale.

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj};
use fforest_core::data_contract::FiaHoldoutManifest;
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, Refusal};

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Domain separation label for `ModelCandidateId` (`B3D-WP-05a-52`, `B3D-WP-05a-116`).
pub const MODEL_CANDIDATE_ID_DOMAIN: &str = "ModelCandidateId";
/// Domain separation label for training lineage-set digests (`B3D-WP-05a-116`).
pub const LINEAGE_SET_DOMAIN: &str = "FMT-FIAPAIR-1/lineage-set";
/// Domain separation label for inflation factor digests (`B3D-WP-05a-52`).
pub const INFLATION_DIGEST_DOMAIN: &str = "FMT-BELIEF-1/inflation";
/// Domain separation label for `FormSpecHash` (`B3D-WP-05a-52`).
pub const FORM_SPEC_HASH_DOMAIN: &str = "FormSpecHash";

/// Content digest identifying a candidate model `(form, fit, inflation, training lineages)` (§14.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModelCandidateId(pub Digest32);

impl Canonical for ModelCandidateId {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        Ok(Self(Digest32::from_value(value)?))
    }
}

/// Content digest of a candidate model's functional form spec (`B3D-WP-05a-52`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FormSpecHash(pub Digest32);

/// Compute `derive_key("FMT-FIAPAIR-1/lineage-set")` over the P-8 array of distinct training pair
/// `lineage` digests sorted strictly ascending by raw bytes (`B3D-WP-05a-116`).
#[allow(clippy::result_large_err)]
pub fn lineage_set_digest(train_lineages: &[Digest32]) -> Result<Digest32, Refusal> {
    let mut distinct: Vec<Digest32> = train_lineages.to_vec();
    distinct.sort_by_key(|a| a.0);
    distinct.dedup();
    let arr = Value::Array(distinct.iter().map(Canonical::to_value).collect());
    let bytes = canonical::encode(&arr).map_err(|_| ref_218("growth.skill.lineage_set_encode"))?;
    Ok(Digest32::derive(LINEAGE_SET_DOMAIN, &bytes))
}

/// Compute the P-8 inflation digest (`None` for provisional `BD-169` id, `Some(k_m)` once frozen;
/// `B3D-WP-05a-52`).
#[allow(clippy::result_large_err)]
pub(crate) fn inflation_digest(k_m: Option<f64>) -> Result<Digest32, Refusal> {
    let val = match k_m {
        None => Value::Null,
        Some(k) if k.is_finite() && k >= 0.0 => (if k == 0.0 { 0.0 } else { k }).to_value(),
        Some(_) => return Err(ref_218("growth.skill.inflation_scale")),
    };
    let bytes = canonical::encode(&val).map_err(|_| ref_218("growth.skill.inflation_encode"))?;
    Ok(Digest32::derive(INFLATION_DIGEST_DOMAIN, &bytes))
}

/// Form or re-form a [`ModelCandidateId`] over `(FormSpecHash, FitReceipt digest, inflation digest,
/// training lineage-set digest)` (`B3D-WP-05a-52`, `B3D-WP-05a-116`).
///
/// When `holdout_manifest` is supplied, refuses `FFOREST-REF-717` (`HoldoutLineageInTraining`,
/// exit 3) if any training lineage intersects the frozen holdout manifest.
#[allow(clippy::result_large_err)]
pub(crate) fn reform_candidate_id(
    form: FormSpecHash,
    fit_receipt: Digest32,
    k_m: Option<f64>,
    train_lineages: &[Digest32],
    holdout_manifest: Option<&FiaHoldoutManifest>,
) -> Result<ModelCandidateId, Refusal> {
    if let Some(manifest) = holdout_manifest {
        crate::fit::design::check_candidate_training_lineage(
            &train_lineages.iter().copied().collect(),
            manifest,
        )?;
    }
    let infl_digest = inflation_digest(k_m)?;
    let lset_digest = lineage_set_digest(train_lineages)?;
    let body = obj([
        ("fit_receipt", fit_receipt.to_value()),
        ("form", form.0.to_value()),
        ("inflation", infl_digest.to_value()),
        ("lineage_set", lset_digest.to_value()),
    ]);
    let bytes =
        canonical::encode(&body).map_err(|_| ref_218("growth.skill.candidate_id_encode"))?;
    Ok(ModelCandidateId(Digest32::derive(
        MODEL_CANDIDATE_ID_DOMAIN,
        &bytes,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_null_is_distinct_from_zero_and_bad_inflation_refuses() {
        let zero = inflation_digest(Some(0.0)).unwrap();
        assert_eq!(inflation_digest(Some(-0.0)).unwrap(), zero);
        assert_ne!(inflation_digest(None).unwrap(), zero);
        for invalid in [f64::NAN, -0.1, f64::NEG_INFINITY, f64::INFINITY] {
            assert!(inflation_digest(Some(invalid)).is_err());
        }
    }
}
