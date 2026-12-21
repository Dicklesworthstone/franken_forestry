//! A fitted M-FIA candidate and its four P-8 documents (§14.4).
//! The receipt contains references. The older inline diagnostics remain
//! readable through fit::contract::FitReceipt. This module performs no I/O.
use super::{DiameterProtocol, MfiaDesign, MfiaFit, Selection, Support, bad, form::term_name};
use crate::fit::candidate::ModelCandidateId;
use crate::fit::cluster::Cr1Covariance;
use crate::fit::contract::FIT_RECEIPT_DOMAIN;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::FiaHoldoutManifest;
use fforest_core::ids::Digest32;
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, KernelStop};
use fforest_core::refusal::Refusal;

const PATH: &str = "CvNllPath";
const PARAMETERS: &str = "ParamVector";
const COVARIANCE: &str = "Cr1Covariance";

/// The three referenced documents and their receipt. Callers may store
/// the bytes separately. Keep the candidate ID or receipt digest separately
/// as well. A checksum cannot attest the original measurement protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MfiaCalibration {
    pub receipt: Vec<u8>,
    pub cv_nll_path: Vec<u8>,
    pub params: Vec<u8>,
    pub cr1_cov: Vec<u8>,
}

/// An in-memory result from a single immutable design and frozen holdout.
/// Prediction, registry admission and qualification are separate operations.
#[derive(Clone, Debug, PartialEq)]
pub struct MfiaCandidate {
    fit: MfiaFit,
    records: MfiaCalibration,
    id: ModelCandidateId,
}

impl MfiaCandidate {
    pub fn fit(&self) -> &MfiaFit {
        &self.fit
    }
    pub fn records(&self) -> &MfiaCalibration {
        &self.records
    }
    pub fn id(&self) -> ModelCandidateId {
        self.id
    }
}

fn refusal() -> Refusal {
    bad("growth.mfia.calibration")
}

#[allow(clippy::result_large_err)]
fn count(n: usize) -> Result<Value, Refusal> {
    Ok(u32::try_from(n).map_err(|_| refusal())?.to_value())
}

#[cfg(all(test, target_pointer_width = "64"))]
#[test]
fn mfia_calibration_support_counts_are_checked_u32() {
    let max = u32::MAX as usize;
    assert_eq!(count(max).unwrap(), u32::MAX.to_value());
    assert!(count(max + 1).is_err());
}

#[allow(clippy::result_large_err)]
fn selection(s: &Selection) -> Result<Value, Refusal> {
    let steps = s
        .path
        .iter()
        .map(|step| {
            obj([
                (
                    "added",
                    step.added
                        .map_or(Value::Null, |term| Value::str(term_name(term))),
                ),
                ("mean_nll", step.mean_nll.to_value()),
                ("paired_county_se", step.paired_county_se.to_value()),
            ])
        })
        .collect();
    Ok(obj([
        ("minimum", count(s.minimum)?),
        ("observations", count(s.held.len())?),
        ("selected", count(s.selected)?),
        ("steps", Value::Array(steps)),
    ]))
}

#[allow(clippy::result_large_err)]
fn support(s: &Support) -> Result<Value, Refusal> {
    Ok(obj([
        ("previous_conditions", count(s.previous_conditions)?),
        ("eligible_conditions", count(s.eligible_conditions)?),
        ("new_conditions", count(s.new_conditions)?),
        ("initial_all_species", count(s.initial_all_species)?),
        ("initial_loblolly", count(s.initial_loblolly)?),
        ("missing_status", count(s.missing_status)?),
        ("excluded_mortality", count(s.excluded_mortality)?),
        ("excluded_growth", count(s.excluded_growth)?),
        (
            "excluded_ingrowth_conditions",
            count(s.excluded_ingrowth_conditions)?,
        ),
        ("excluded_heights", count(s.excluded_heights)?),
        ("nonpositive_increments", count(s.nonpositive_increments)?),
    ]))
}

#[allow(clippy::result_large_err)]
fn encode(value: &Value) -> Result<Vec<u8>, Refusal> {
    canonical::encode(value).map_err(|_| refusal())
}

#[allow(clippy::result_large_err)]
fn decode(bytes: &[u8]) -> Result<Value, Refusal> {
    canonical::decode(bytes).map_err(|_| refusal())
}

#[allow(clippy::result_large_err)]
fn digest_field(obj: &Value, name: &str) -> Result<Digest32, Refusal> {
    Digest32::from_value(obj.get(name).ok_or_else(refusal)?).map_err(|_| refusal())
}

impl MfiaCalibration {
    pub fn digest(&self) -> Digest32 {
        Digest32::derive(FIT_RECEIPT_DOMAIN, &self.receipt)
    }

    /// Verify each document against a separately retained receipt digest.
    /// This checks byte integrity, dimensions and form identity. It does
    /// not repeat the estimation.
    #[allow(clippy::result_large_err)]
    pub fn verify(&self, expected: Digest32) -> Result<(), Refusal> {
        if self.digest() != expected {
            return Err(refusal());
        }
        let receipt = decode(&self.receipt)?;
        for (field, context, bytes) in [
            ("cv_nll_path", PATH, &self.cv_nll_path),
            ("params", PARAMETERS, &self.params),
            ("cr1_cov", COVARIANCE, &self.cr1_cov),
        ] {
            if digest_field(&receipt, field)? != Digest32::derive(context, bytes) {
                return Err(refusal());
            }
        }
        let params: Vec<f64> = canonical::from_bytes(&self.params).map_err(|_| refusal())?;
        let cov: Cr1Covariance = canonical::from_bytes(&self.cr1_cov).map_err(|_| refusal())?;
        let cv = decode(&self.cv_nll_path)?;
        let form = encode(cv.get("form").ok_or_else(refusal)?)?;
        if cov.dim != params.len()
            || receipt.get("counties") != Some(&cov.clusters.to_value())
            || receipt.get("converged") != Some(&Value::Bool(true))
            || digest_field(&receipt, "form")?
                != Digest32::derive(crate::fit::candidate::FORM_SPEC_HASH_DOMAIN, &form)
        {
            return Err(refusal());
        }
        Ok(())
    }
}

impl MfiaDesign {
    #[allow(clippy::result_large_err)]
    fn calibration(
        &self,
        fit: &MfiaFit,
        determinism: DeterminismClass,
    ) -> Result<MfiaCalibration, Refusal> {
        let growth = fit.diameter();
        let protocol = growth.protocol();
        let cv_nll_path = encode(&obj([
            ("form", decode(fit.form().as_p8())?),
            ("design", self.design_digest()?.to_value()),
            ("diameter", selection(growth.selection())?),
            ("mortality", selection(fit.mortality().selection())?),
            ("ingrowth", selection(fit.ingrowth().selection())?),
            (
                "height_observations",
                count(fit.height().fit().observations)?,
            ),
            ("support", support(&self.support)?),
            ("d0_min_in", growth.domain().min_in.to_value()),
            ("d0_max_in", growth.domain().max_in.to_value()),
            ("bark_ratio", f64::from(protocol.bark_ratio).to_value()),
            ("bark_source", protocol.bark_source.to_value()),
            ("qa_source", protocol.qa_source.to_value()),
            (
                "median_entrant_dbh_in",
                self.median_entrant_dbh_in().ok_or_else(refusal)?.to_value(),
            ),
            ("cut", self.cut.to_value()),
            ("holdout", self.holdout.to_value()),
            ("volume_edition", self.volume_edition.to_value()),
        ]))?;
        let params = canonical::to_bytes(&fit.params().to_vec()).map_err(|_| refusal())?;
        let cr1_cov = canonical::to_bytes(fit.covariance()).map_err(|_| refusal())?;
        let receipt = encode(&obj([
            ("contract", growth.contract().to_value()),
            ("lineage", self.data_lineage()?.to_value()),
            ("form", fit.form().digest().to_value()),
            ("stems", count(self.stems.len())?),
            ("pairs", count(self.pairs)?),
            ("counties", count(self.county_count())?),
            (
                "cv_nll_path",
                Digest32::derive(PATH, &cv_nll_path).to_value(),
            ),
            ("params", Digest32::derive(PARAMETERS, &params).to_value()),
            ("cr1_cov", Digest32::derive(COVARIANCE, &cr1_cov).to_value()),
            ("recovery", Value::Null),
            ("determinism", determinism.to_value()),
            ("converged", Value::Bool(true)),
        ]))?;
        Ok(MfiaCalibration {
            receipt,
            cv_nll_path,
            params,
            cr1_cov,
        })
    }

    /// Recheck the frozen split *before* any expensive fitting. Callers
    /// must supply both measurement sources. No recovery result is implied.
    pub fn fit_candidate(
        &self,
        manifest: &FiaHoldoutManifest,
        protocol: Option<&DiameterProtocol>,
        ctl: &KernelCtl<'_>,
    ) -> Result<MfiaCandidate, KernelStop> {
        ctl.meter().checkpoint()?;
        self.check_split(manifest)?;
        if self.lineages.is_empty() || self.pairs < self.county_count() || self.evalids.is_empty() {
            return Err(refusal().into());
        }
        let fit = self.fit(protocol, ctl)?;
        let records = self.calibration(&fit, ctl.determinism)?;
        let id = self.candidate_id(manifest, fit.form().digest(), records.digest())?;
        self.verify_candidate(manifest, id, &records)?;
        Ok(MfiaCandidate { fit, records, id })
    }

    /// Re-form a candidate from archived records using the original
    /// design, manifest and an independently pinned pre-inflation ID.
    #[allow(clippy::result_large_err)]
    pub fn verify_candidate(
        &self,
        manifest: &FiaHoldoutManifest,
        expected: ModelCandidateId,
        records: &MfiaCalibration,
    ) -> Result<(), Refusal> {
        self.check_split(manifest)?;
        let receipt = decode(&records.receipt)?;
        let form = digest_field(&receipt, "form")?;
        let digest = records.digest();
        if self.candidate_id(manifest, form, digest)? != expected {
            return Err(refusal());
        }
        records.verify(digest)?;
        let cv = decode(&records.cv_nll_path)?;
        let (lo, hi) = self.initial_range_in().ok_or_else(refusal)?;
        for (field, value) in [
            ("lineage", self.data_lineage()?.to_value()),
            ("pairs", count(self.pairs)?),
            ("stems", count(self.stems.len())?),
            ("counties", count(self.county_count())?),
        ] {
            let actual = receipt.get(field).ok_or_else(refusal)?;
            if encode(actual)? != encode(&value)? {
                return Err(refusal());
            }
        }
        for (field, value) in [
            ("support", support(&self.support)?),
            ("design", self.design_digest()?.to_value()),
            ("holdout", self.holdout.to_value()),
            ("cut", self.cut.to_value()),
            ("volume_edition", self.volume_edition.to_value()),
            ("d0_min_in", lo.to_value()),
            ("d0_max_in", hi.to_value()),
            (
                "median_entrant_dbh_in",
                self.median_entrant_dbh_in().ok_or_else(refusal)?.to_value(),
            ),
        ] {
            let actual = cv.get(field).ok_or_else(refusal)?;
            if encode(actual)? != encode(&value)? {
                return Err(refusal());
            }
        }
        Ok(())
    }
}
