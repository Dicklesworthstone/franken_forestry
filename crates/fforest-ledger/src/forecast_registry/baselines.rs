//! §10.3 ADR-FCST-01 / INV-FCST-4 same-transaction baseline guard (`FFOREST-REF-224`)
//! and carry-rule Dirac baseline helpers (BD-279; B3D-WP-08-35, B3D-WP-08-37).

use crate::cas::CasStore;
use fforest_core::canonical::{self, Canonical, obj};
use fforest_core::data_contract::Cadence;
use fforest_core::ids::{Digest32, ForecastId, SourceId};
use fforest_core::refusal::{REF_218, REF_224, Refusal};
use fforest_core::units::{DistSpec, ExactQty};
use fforest_verify::forecast::{
    ForecastRecord, is_baseline_author, pairable,
};
use std::collections::BTreeMap;

fn ref_224(reason: &str) -> Refusal {
    Refusal::at(REF_224, format!("forecast.224/{reason}")).expect("owned refusal 224")
}

/// Enforce INV-FCST-4 across one registration batch (BD-279, B3D-WP-08-37):
///
/// - Baseline records (`Principal::Baseline` or `Principal::Reference`) need no baseline of their own.
/// - Every non-baseline candidate record MUST carry a non-empty `baselines` list.
/// - Every cited `ForecastId` MUST identify a baseline record present in THIS SAME BATCH (never an
///   earlier transaction) AND satisfy [`pairable`] (same `info_set`, `question`, and `scoring`).
///
/// Any violation refuses `FFOREST-REF-224 BaselineMissing` (exit 3) before any ledger mutation.
pub fn check_same_tx_baselines(
    batch_records: &[(ForecastId, &ForecastRecord)],
) -> Result<(), Refusal> {
    let mut baselines_in_batch: BTreeMap<ForecastId, &ForecastRecord> = BTreeMap::new();
    for &(id, rec) in batch_records {
        if is_baseline_author(&rec.author) {
            baselines_in_batch.insert(id, rec);
        }
    }

    for &(_, rec) in batch_records {
        if is_baseline_author(&rec.author) {
            continue;
        }
        if rec.baselines.is_empty() {
            return Err(ref_224("missing_baseline"));
        }
        for cited_id in &rec.baselines {
            let Some(&baseline_rec) = baselines_in_batch.get(cited_id) else {
                return Err(ref_224("baseline_not_in_same_batch"));
            };
            pairable(rec, baseline_rec)?;
        }
    }
    Ok(())
}

/// Prepare the exact FMT-CAS-1 identity without provisioning a writable store.
pub(super) struct Basis {
    pub root: Digest32,
    bytes: Vec<u8>,
}
impl Basis {
    pub fn new(doc: fforest_core::canonical::Value) -> Result<Self, Refusal> {
        let bytes = canonical::encode(&doc)
            .map_err(|_| Refusal::at(REF_218, "forecast.baseline.encode").expect("218"))?;
        let root = fforest_core::cas::root(&bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.baseline.root").expect("218"))?;
        Ok(Self { root, bytes })
    }
    pub fn store(&self, cas: &mut CasStore) -> Result<Digest32, Refusal> {
        let obj = cas
            .put_bytes(&self.bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.baseline.cas_put").expect("218"))?;
        if self.root != obj.root {
            return Err(Refusal::at(REF_218, "forecast.baseline.root_mismatch").expect("218"));
        }
        Ok(obj.root)
    }
}

pub(super) fn carry_basis(
    source: &SourceId,
    cadence: Option<Cadence>,
    carry_rule: &str,
) -> Result<Basis, Refusal> {
    Basis::new(match cadence {
        None => obj([
            ("carry_rule", carry_rule.to_string().to_value()),
            ("kind", "persistence".to_string().to_value()),
            ("source", source.to_value()),
        ]),
        Some(c) => obj([
            ("cadence", c.to_value()),
            ("carry_rule", carry_rule.to_string().to_value()),
            ("kind", "seasonal-naive".to_string().to_value()),
            ("season_lag_cuts", (c.periods_per_year() as u64).to_value()),
            ("source", source.to_value()),
        ]),
    })
}

/// Store a canonical P-8 carry-rule + source basis document in main's CAS and build an explicit
/// `DistSpec::Dirac` persistence baseline that passes `239` (B3D-WP-08-35, B3D-WP-08-37).
pub fn build_persistence_dirac(
    cas: &mut CasStore,
    last_eligible: ExactQty,
    source: &SourceId,
    carry_rule: &str,
) -> Result<DistSpec, Refusal> {
    Ok(DistSpec::Dirac {
        at: last_eligible,
        basis: carry_basis(source, None, carry_rule)?.store(cas)?,
    })
}

/// Store a canonical P-8 seasonal-naive carry-rule + source basis document in main's CAS
/// (recording the study cadence's season lag `cadence.periods_per_year()`) and build an explicit
/// `DistSpec::Dirac` at the value one season earlier (B3D-WP-08-37).
pub fn build_seasonal_naive_dirac(
    cas: &mut CasStore,
    one_season_earlier: ExactQty,
    source: &SourceId,
    cadence: Cadence,
    carry_rule: &str,
) -> Result<DistSpec, Refusal> {
    Ok(DistSpec::Dirac {
        at: one_season_earlier,
        basis: carry_basis(source, Some(cadence), carry_rule)?.store(cas)?,
    })
}

/// Store an arbitrary canonical reference-institution basis document in CAS (e.g. BCTS upset
/// rate Dirac at normalized price 1) and return its `FMT-CAS-1` root digest.
pub fn store_reference_basis(
    cas: &mut CasStore,
    institution: &str,
    rule_label: &str,
) -> Result<Digest32, Refusal> {
    let doc = obj([
        ("institution", institution.to_string().to_value()),
        ("kind", "reference".to_string().to_value()),
        ("rule", rule_label.to_string().to_value()),
    ]);
    let bytes = canonical::encode(&doc)
        .map_err(|_| Refusal::at(REF_218, "forecast.baseline.reference_basis").expect("218"))?;
    let stored = cas
        .put_bytes(&bytes)
        .map_err(|_| Refusal::at(REF_218, "forecast.baseline.cas_put").expect("218"))?;
    Ok(stored.root)
}
