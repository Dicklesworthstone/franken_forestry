//! Bind a supplied fit to its training population before computing a provisional
//! candidate ID. The identity does not authenticate a source or authorize a card.
use super::{MfiaDesign, bad};
use crate::families::DataLineage;
use crate::fit::contract::{self, FitReceipt};
use crate::fit::{GrowthEstimand, GrowthEstimatorKind, HeightChangeRule};
use crate::inventory::ModelCandidateId;
use crate::inventory::skill::{self, FormSpecHash};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::data_contract::{EvalType, FMT_FIAPAIR_1_DOMAIN, FiaHoldoutManifest, StateCode};
use fforest_core::ids::Digest32;
use fforest_core::refusal::Refusal;
use std::collections::BTreeSet;

impl MfiaDesign {
    /// Full roster in canonical (state, evaluation type, EVALID) order.
    pub fn evaluations(&self) -> &[(StateCode, EvalType, u32)] {
        &self.evalids
    }

    /// Family overlap uses distinct (state, EVALID) pairs. The digest also
    /// binds the purpose of each evaluation, even when two share one number.
    #[allow(clippy::result_large_err)]
    pub fn data_lineage(&self) -> Result<DataLineage, Refusal> {
        if self.evalids.is_empty() {
            return Err(bad("growth.mfia.no_evaluations"));
        }
        let triples = Value::Array(
            self.evalids
                .iter()
                .map(|(state, kind, id)| {
                    Value::Array(vec![state.to_value(), kind.to_value(), id.to_value()])
                })
                .collect(),
        );
        let bytes = canonical::encode(&triples).map_err(|_| bad("growth.mfia.eval_set"))?;
        let distinct: BTreeSet<_> = self
            .evalids
            .iter()
            .map(|&(state, _, eval)| (state, eval))
            .collect();
        Ok(DataLineage::Fia {
            snapshot: Digest32::derive(FMT_FIAPAIR_1_DOMAIN, &self.snapshot.0),
            evalids: distinct.into_iter().collect(),
            evalids_hash: Digest32::derive("EvalSetHash", &bytes),
        })
    }

    /// The distinct lineages include pairs whose trees are all excluded.
    #[allow(clippy::result_large_err)]
    pub fn lineage_set_digest(&self) -> Result<Digest32, Refusal> {
        skill::lineage_set_digest(&self.lineages.iter().copied().collect::<Vec<_>>())
    }

    #[allow(clippy::result_large_err)]
    pub(super) fn check_split(
        &self,
        manifest: &FiaHoldoutManifest,
    ) -> Result<(), Refusal> {
        // Validate the manifest and give shared ancestry the specific 717
        // refusal even if a caller tries to substitute a different split.
        crate::fit::design::check_candidate_training_lineage(&self.lineages, manifest)?;
        if manifest.manifest_digest != self.holdout
            || manifest.train_as_of != self.cut
            || manifest.snapshot_sha256 != self.snapshot
            || manifest.volume_edition != self.volume_edition
        {
            return Err(bad("growth.mfia.frozen_split"));
        }
        Ok(())
    }

    pub(super) fn county_count(&self) -> usize {
        self.stems
            .iter()
            .map(|s| s.id.county)
            .chain(self.ingrowth.iter().map(|r| r.id.county))
            .chain(self.heights.iter().map(|r| r.id.county))
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// Compute the pre-inflation ID of a supplied inline diagnostic fit.
    /// The caller pins its full receipt digest independently. Recheck the
    /// original manifest even though the training roster is immutable.
    /// Use [`Self::fit_candidate`] for a fit with §14.4 digest references.
    ///
    /// Pairs count all training visits. Stems count initially live loblolly
    /// in the common mortality roster, including survivors only once.
    #[allow(clippy::result_large_err)]
    pub fn provisional_id(
        &self,
        manifest: &FiaHoldoutManifest,
        receipt: &FitReceipt,
        expected_receipt: Digest32,
    ) -> Result<ModelCandidateId, Refusal> {
        self.check_split(manifest)?;
        contract::check(&receipt.contract)?;
        let GrowthEstimatorKind::LatentEndpointEiv { meas_sd, rounding } =
            &receipt.contract.estimator
        else {
            return Err(bad("growth.mfia.estimator"));
        };
        if !meas_sd.bases.is_empty()
            || !rounding.bases.is_empty()
            || rounding.v != 0.1
            || receipt.contract.estimand != GrowthEstimand::SurvivorConditional
            || receipt.contract.height_change_rule != HeightChangeRule::ExcludeAndCount
        {
            return Err(bad("growth.mfia.contract"));
        }
        let cov = &receipt.cr1_cov;
        if !receipt.converged
            || receipt.lineage != self.data_lineage()?
            || receipt.form == Digest32::default()
            || self.lineages.is_empty()
            || receipt.pairs != self.pairs as u64
            || receipt.stems == 0
            || receipt.stems != self.stems.len() as u64
            || receipt.counties != cov.clusters
            || receipt.counties as usize != self.county_count()
            || u64::from(receipt.counties) > receipt.pairs
            || receipt.cv_nll_path.is_empty()
            || !receipt
                .params
                .iter()
                .chain(&receipt.cv_nll_path)
                .all(|x| x.is_finite())
            || cov.dim != receipt.params.len()
        {
            return Err(bad("growth.mfia.fit_receipt"));
        }
        if receipt.digest()? != expected_receipt {
            return Err(bad("growth.mfia.receipt_digest"));
        }
        self.candidate_id(manifest, receipt.form, expected_receipt)
    }

    #[allow(clippy::result_large_err)]
    pub(super) fn candidate_id(
        &self,
        manifest: &FiaHoldoutManifest,
        form: Digest32,
        receipt: Digest32,
    ) -> Result<ModelCandidateId, Refusal> {
        skill::reform_candidate_id(
            FormSpecHash(form),
            receipt,
            None,
            &self.lineages.iter().copied().collect::<Vec<_>>(),
            Some(manifest),
        )
    }
}
