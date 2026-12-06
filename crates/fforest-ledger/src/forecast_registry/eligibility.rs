//! §10.8 INV-FCST-6 witness check for gate eligibility (`FFOREST-REF-225 UnanchoredForGate`;
//! BD-282, B3D-WP-02b-12, B3D-WP-08-40/-42/-47/-65).
//!
//! Eligibility is strictly a read-time computation: there is no eligibility record kind,
//! no eligibility field in `ForecastRecord`, and no public writer function.
//!
//! ```compile_fail
//! use fforest_ledger::ledger::RecordKind;
//! let _ = RecordKind::Eligibility;
//! ```
//!
//! ```compile_fail
//! use fforest_ledger::forecast_registry::eligibility;
//! eligibility::write_eligibility();
//! ```

use super::snapshot_import::list_imported_snapshots;
use super::{FcstRegistry, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::{LedgerRecord, RecordKind};
use crate::witness::{self, WitnessKind, WitnessReceipt, decode as decode_witness, digest as witness_digest};
use fforest_core::ids::{
    Anchor, CELL_FCST, InputManifestDigest, SnapshotId, StudyId, WitnessDigest, WorldKind,
};
use fforest_core::refusal::{REF_218, REF_225, Refusal};
use fforest_core::time::{ForestTime, TimeBounds};
use fforest_verify::forecast::{decode_resolution, decode_study, decode_v2};
use std::collections::{BTreeMap, BTreeSet};

/// Computed read-time gate eligibility verdict (BD-282, B3D-WP-08-47).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Eligibility {
    /// Non-Sim batch passes witness, head->info_set, input-cut, and outcome-leg checks.
    Eligible,
    /// Non-Sim batch is gate-ineligible (`FFOREST-REF-225 UnanchoredForGate`, exit 3).
    /// Records remain retained and readable; nothing is deleted or rewritten.
    Ineligible(Refusal),
    /// `WorldKind::Sim` batch: harness owns virtual time, exempt from external witness.
    Exempt,
}

impl Eligibility {
    pub fn is_eligible_or_exempt(&self) -> bool {
        matches!(self, Self::Eligible | Self::Exempt)
    }

    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Ineligible(r) => Some(r),
            _ => None,
        }
    }
}

/// Complete read-time eligibility result joining the covering witness receipt and verdict.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchEligibilityReport {
    pub eligibility: Eligibility,
    pub witness: Option<WitnessDigest>,
    pub witness_bounds: Option<TimeBounds>,
}

/// Context mapping each `InputManifestDigest` referenced by a registration batch to the
/// `SnapshotId`s contained in that info-set (for the input-cut and outcome legs of B3D-WP-08-42).
#[derive(Clone, Debug, Default)]
pub struct InfoSetSnapshots {
    pub snapshots_by_info_set: BTreeMap<InputManifestDigest, Vec<SnapshotId>>,
    /// Optional bound `BootReceipt` overrides (`batch_seq -> WitnessReceipt`) for FMT-BOOTCHAIN-1
    /// imports so eligibility time comes from `BootReceipt.at`, never import time (B3D-WP-08-65).
    pub boot_receipts: BTreeMap<u64, WitnessReceipt>,
}

fn ref_225(where_: &str) -> Refusal {
    Refusal::at(REF_225, where_).expect("owned refusal 225")
}

/// Evaluate INV-FCST-6 gate eligibility for a registration batch identified by its `CELL-FCST`
/// sequence numbers `batch_seqs` (BD-282).
///
/// Reuses BD-068's single [`crate::witness::gate_eligible`] predicate (B3D-WP-02b-12) and adds:
/// - `Replay` world -> always `Ineligible(225)` (B3D-WP-08-42);
/// - covering `RecordKind::Witness` receipt join (or bound `BootReceipt`, B3D-WP-08-65);
/// - head -> records -> bodies -> `info_set` walk verifying the witnessed committed head binds
///   every batch `info_set` (B3D-WP-08-40);
/// - input-cut leg: every snapshot named in a batch's `info_set` has a `SnapshotImport` at a
///   strictly lower `CELL-FCST` seq than `min(batch_seqs)` (B3D-WP-08-42);
/// - outcome leg: no snapshot named in a batch's `info_set` resolves any question of the batch's
///   own study at or after the forecast's cut (B3D-WP-08-42).
///
/// If `earliest_available_lo` is `None` (no outcome availability known yet) and a valid witness
/// covers the batch, returns `witness` and `witness_bounds` with `Ineligible(225)` ("pending
/// availability") without forging `Eligible`.
pub fn batch_eligibility(
    reg: &FcstRegistry,
    batch_seqs: &[u64],
    earliest_available_lo: Option<ForestTime>,
    info_sets: &InfoSetSnapshots,
) -> Result<BatchEligibilityReport, Refusal> {
    if batch_seqs.is_empty() {
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.empty_batch")),
            witness: None,
            witness_bounds: None,
        });
    }

    // Sim world is exempt via BD-068's single gate_eligible predicate.
    if matches!(reg.world(), WorldKind::Sim { .. }) {
        let dummy_head = Anchor::new(vec![]).expect("empty anchor");
        let dummy_at = reg.ledger_clock();
        let dummy_receipt = WitnessReceipt {
            head: dummy_head.clone(),
            manifest: witness::head_manifest(&dummy_head),
            witness: WitnessKind::HarnessVirtual,
            token: b"sim-exempt".to_vec(),
            at: dummy_at,
        };
        let _ = witness::gate_eligible(
            &dummy_receipt,
            &dummy_head,
            earliest_available_lo.unwrap_or(ForestTime::MAX),
            reg.world(),
            reg.witness_remote(),
            reg.witness_keys(),
        );
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Exempt,
            witness: None,
            witness_bounds: None,
        });
    }

    // Replay world batches are always gate-ineligible (B3D-WP-08-42).
    if matches!(reg.world(), WorldKind::Replay { .. }) {
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.replay_world")),
            witness: None,
            witness_bounds: None,
        });
    }

    let journal = reg.open_fcst_journal()?;
    let all_records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.cas_open").expect("218"))?;

    let min_batch_seq = *batch_seqs.iter().min().expect("nonempty");
    let max_batch_seq = *batch_seqs.iter().max().expect("nonempty");

    // 1. Walk batch records and decode their bodies to extract every ForecastRecord & info_set.
    let mut batch_forecasts = Vec::with_capacity(batch_seqs.len());
    for &seq in batch_seqs {
        let Some(rec) = all_records.iter().find(|r| r.seq == seq) else {
            return Ok(BatchEligibilityReport {
                eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.missing_seq")),
                witness: None,
                witness_bounds: None,
            });
        };
        if rec.kind != RecordKind::Registration {
            return Ok(BatchEligibilityReport {
                eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.not_registration")),
                witness: None,
                witness_bounds: None,
            });
        }
        let bytes = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.cas_body").expect("218"))?;
        let fcst = decode_v2(&bytes)?;
        batch_forecasts.push((seq, fcst));
    }

    // 2. Find earliest covering receipt (BootReceipt override if bootstrap import, else CELL-FCST Witness).
    let candidate_receipt = find_covering_receipt(
        &all_records,
        &cas,
        max_batch_seq,
        batch_seqs,
        info_sets,
    );
    let Some(receipt) = candidate_receipt else {
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.no_witness")),
            witness: None,
            witness_bounds: None,
        });
    };

    // 3. Reconstruct the committed head anchor at the receipt's CELL-FCST seq so BD-068's
    //    `gate_eligible` checks `manifest == head_manifest(&committed_head)` (B3D-WP-08-40).
    let committed_head = match committed_anchor_for_receipt(&journal, &receipt) {
        Some(a) => a,
        None => {
            return Ok(BatchEligibilityReport {
                eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.step_b_head")),
                witness: None,
                witness_bounds: None,
            });
        }
    };

    // Walk head -> records -> bodies -> info_set: verify all batch seqs lie <= covered head seq.
    let Some((covered_seq, _)) = committed_head.seq_of(CELL_FCST) else {
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.step_b_no_cell")),
            witness: None,
            witness_bounds: None,
        });
    };
    if covered_seq < max_batch_seq {
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.uncovered_batch")),
            witness: None,
            witness_bounds: None,
        });
    }

    // If availability is not yet known, verify the receipt itself (without granting Eligible).
    let Some(avail_lo) = earliest_available_lo else {
        let verified = witness::gate_eligible(
            &receipt,
            &committed_head,
            ForestTime::MAX,
            reg.world(),
            reg.witness_remote(),
            reg.witness_keys(),
        );
        let w_dig = verified
            .ok()
            .and_then(|()| witness_digest(&receipt).ok());
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.availability_unknown")),
            witness: w_dig,
            witness_bounds: Some(receipt.at),
        });
    };

    // 4. Call BD-068's single `witness::gate_eligible` predicate (B3D-WP-02b-12).
    if let Err(err) = witness::gate_eligible(
        &receipt,
        &committed_head,
        avail_lo,
        reg.world(),
        reg.witness_remote(),
        reg.witness_keys(),
    ) {
        let loc = format!("forecast.eligibility.step_{}", err.step);
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225(&loc)),
            witness: None,
            witness_bounds: Some(receipt.at),
        });
    }

    let w_dig = witness_digest(&receipt).ok();

    // 5. Input-cut leg (B3D-WP-08-42): every snapshot named by any batch info_set must have a
    //    committed SnapshotImport record at strictly lower CELL-FCST seq than min_batch_seq.
    let imports = list_imported_snapshots(reg)?;
    let import_seq_by_id: BTreeMap<SnapshotId, u64> = imports
        .iter()
        .map(|imp| (imp.id, imp.record.seq))
        .collect();

    let mut batch_info_snaps: BTreeSet<SnapshotId> = BTreeSet::new();
    for (_, fcst) in &batch_forecasts {
        if let Some(snaps) = info_sets.snapshots_by_info_set.get(&fcst.info_set) {
            for &sid in snaps {
                match import_seq_by_id.get(&sid) {
                    Some(&imp_seq) if imp_seq < min_batch_seq => {
                        batch_info_snaps.insert(sid);
                    }
                    _ => {
                        return Ok(BatchEligibilityReport {
                            eligibility: Eligibility::Ineligible(ref_225(
                                "forecast.eligibility.input_after_cut",
                            )),
                            witness: w_dig,
                            witness_bounds: Some(receipt.at),
                        });
                    }
                }
            }
        }
    }

    // 6. Outcome leg (B3D-WP-08-42): no snapshot named by the batch's info_set may resolve any
    //    question of its own study at or after the forecast's cut.
    if !batch_info_snaps.is_empty() {
        let studies = load_all_studies(&all_records, &cas)?;
        let resolutions = load_all_resolutions(&all_records, &cas)?;

        // Map SnapshotId -> set of QuestionIds it resolves.
        let mut resolved_questions_by_snap: BTreeMap<SnapshotId, BTreeSet<_>> = BTreeMap::new();
        for res in &resolutions {
            resolved_questions_by_snap
                .entry(res.snapshot)
                .or_default()
                .insert(res.question);
        }

        for (_, fcst) in &batch_forecasts {
            for (_sid, study) in &studies {
                let forecast_cut = study
                    .roster
                    .iter()
                    .find(|(_, q)| *q == fcst.question)
                    .map(|(cut, _)| *cut);
                let Some(cut) = forecast_cut else {
                    continue;
                };
                // Any question in the same study with roster cut >= forecast's cut is an
                // evaluation outcome that must not leak into info_set.
                let eval_questions: BTreeSet<_> = study
                    .roster
                    .iter()
                    .filter(|(q_cut, _)| *q_cut >= cut)
                    .map(|(_, q)| *q)
                    .collect();
                for &snap_id in &batch_info_snaps {
                    if let Some(resolved_qs) = resolved_questions_by_snap.get(&snap_id)
                        && resolved_qs.iter().any(|q| eval_questions.contains(q))
                    {
                        return Ok(BatchEligibilityReport {
                            eligibility: Eligibility::Ineligible(ref_225(
                                "forecast.eligibility.info_set_resolves_own_study",
                            )),
                            witness: w_dig,
                            witness_bounds: Some(receipt.at),
                        });
                    }
                }
            }
        }
    }

    Ok(BatchEligibilityReport {
        eligibility: Eligibility::Eligible,
        witness: w_dig,
        witness_bounds: Some(receipt.at),
    })
}

fn find_covering_receipt(
    all_records: &[LedgerRecord],
    cas: &CasStore,
    max_batch_seq: u64,
    batch_seqs: &[u64],
    info_sets: &InfoSetSnapshots,
) -> Option<WitnessReceipt> {
    // Bootstrap import bound BootReceipt takes precedence over import-time receipts (B3D-WP-08-65).
    for &seq in batch_seqs {
        if let Some(boot) = info_sets.boot_receipts.get(&seq) {
            return Some(boot.clone());
        }
    }
    for rec in all_records {
        if rec.kind != RecordKind::Witness {
            continue;
        }
        let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024) else {
            continue;
        };
        let Ok(receipt) = decode_witness(&bytes) else {
            continue;
        };
        if let Some((fcst_seq, _)) = receipt.head.seq_of(CELL_FCST)
            && fcst_seq >= max_batch_seq
        {
            return Some(receipt);
        }
    }
    None
}

fn committed_anchor_for_receipt(
    journal: &crate::ledger::store::CellJournal,
    receipt: &WitnessReceipt,
) -> Option<Anchor> {
    let (seq, digest) = receipt.head.seq_of(CELL_FCST)?;
    // Verify the head row is actually committed in CELL-FCST (or for bootstrap receipts,
    // allow the receipt's own head anchor when its manifest binds the BootReceipt head).
    if journal.records_through(seq, digest).is_ok() {
        return Some(receipt.head.clone());
    }
    // Check if the committed head at `seq` has a DIFFERENT digest (manifest/head forgery attack):
    if let Ok(records) = journal.records()
        && let Some(rec) = records.iter().find(|r| r.seq == seq)
        && let Ok(actual_digest) = crate::ledger::record_digest(rec)
    {
        return Anchor::new(vec![(CELL_FCST, seq, actual_digest)]).ok();
    }
    None
}

fn load_all_studies(
    all_records: &[LedgerRecord],
    cas: &CasStore,
) -> Result<Vec<(StudyId, fforest_verify::forecast::StudyRecord)>, Refusal> {
    let mut out = Vec::new();
    for rec in all_records {
        if rec.kind == RecordKind::Custom(super::CUSTOM_STUDY_REGISTRATION)
            && let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024)
            && let Ok(study) = decode_study(&bytes)
            && let Ok(id) = study.id()
        {
            out.push((id, study));
        }
    }
    Ok(out)
}

fn load_all_resolutions(
    all_records: &[LedgerRecord],
    cas: &CasStore,
) -> Result<Vec<fforest_verify::forecast::Resolution>, Refusal> {
    let mut out = Vec::new();
    for rec in all_records {
        if rec.kind == RecordKind::Resolution
            && let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024)
            && let Ok(res) = decode_resolution(&bytes)
        {
            out.push(res);
        }
    }
    Ok(out)
}
