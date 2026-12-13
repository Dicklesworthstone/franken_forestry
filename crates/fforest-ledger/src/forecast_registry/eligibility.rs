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

use super::bootchain::{
    BootBody, BootReceipt, BootRegistrationBinding, bootreceipt_manifest, decode_boot_line,
    line_digest,
};
use super::snapshot_import::{ImportedSnapshot, first_publication_in, imported_snapshots_in};
use super::{FcstRegistry, decode_registration_body, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::{LedgerRecord, RecordKind, record_digest};
use crate::witness::{
    self, WitnessKind, WitnessReceipt, decode as decode_witness, digest as witness_digest,
};
use fforest_core::ids::{
    Anchor, CELL_FCST, Digest32, InputManifestDigest, QuestionId, SnapshotId, StudyId,
    WitnessDigest, WorldKind,
};
use fforest_core::refusal::{REF_218, REF_225, Refusal};
use fforest_core::time::{ForestTime, TimeBounds};
use fforest_verify::forecast::{
    ForecastRecord, Question, RegistrationRule, decode_study, question_id,
};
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

/// Optional caller assertions checked against the retained, digest-bound roster.
/// Missing or late imports cannot be repaired by supplying this map.
#[derive(Clone, Debug, Default)]
pub struct InfoSetSnapshots {
    pub snapshots_by_info_set: BTreeMap<InputManifestDigest, Vec<SnapshotId>>,
    /// Legacy field, ignored. Only the original committed boot receipt may supply its time.
    pub boot_receipts: BTreeMap<u64, WitnessReceipt>,
}

fn ref_225(where_: &str) -> Refusal {
    Refusal::at(REF_225, where_).expect("owned refusal 225")
}

/// A direct caller supplies an upper bound. Ledger reads derive the bound
/// from the questions available to the operator and the registry.
pub(super) enum Availability<'a> {
    Caller(Option<ForestTime>),
    Ledger(&'a BTreeMap<QuestionId, Question>),
}

fn publication_cut(
    reg: &FcstRegistry,
    forecasts: &[(u64, ForecastRecord)],
    imports: &[ImportedSnapshot],
    availability: Availability<'_>,
) -> Result<Option<ForestTime>, Refusal> {
    let mut bound = match availability {
        Availability::Caller(None) => return Ok(None),
        Availability::Caller(Some(t)) => t,
        Availability::Ledger(_) => ForestTime::MAX,
    };
    let mut questions = BTreeMap::new();
    for (_, forecast) in forecasts {
        if forecast.rule == RegistrationRule::Strict {
            bound = bound.min(*forecast.window.lo());
        }
        let (window, needs_publication) = questions
            .entry(forecast.question)
            .or_insert((forecast.window, false));
        if *window != forecast.window {
            return Err(Refusal::at(REF_218, "forecast.eligibility.window_mismatch").expect("218"));
        }
        *needs_publication |= forecast.rule == RegistrationRule::Availability;
    }
    for (id, (window, needs_publication)) in questions {
        let question = match availability {
            Availability::Ledger(known) => known.get(&id).cloned(),
            Availability::Caller(_) => match super::inputs::retained_question(reg.base(), id)? {
                Some(q) => Some(q),
                None => super::verbs::load_store_questions(reg.base())?.remove(&id),
            },
        };
        let Some(q) = question else {
            // External bounds remain available for legacy registrations without
            // a question preimage. The ledger cannot invent such a bound.
            if matches!(availability, Availability::Ledger(_)) {
                return Ok(None);
            }
            continue;
        };
        if question_id(&q) != id || q.target_window() != window {
            return Err(
                Refusal::at(REF_218, "forecast.eligibility.question_mismatch").expect("218"),
            );
        }
        if let Some(first) = first_publication_in(reg, &q, imports)? {
            bound = bound.min(first.snapshot.published().lo);
        } else if needs_publication && matches!(availability, Availability::Ledger(_)) {
            return Ok(None);
        }
    }
    Ok(Some(bound))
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
///   strictly lower `CELL-FCST` seq than `min(batch_seqs)` (B3D-WP-08-42)
///   and retained publisher bytes matching the recorded SHA-256;
/// - outcome leg: no snapshot named in a batch's `info_set` resolves any question of the batch's
///   own study at or after the forecast's cut (B3D-WP-08-42).
///
/// If `earliest_available_lo` is `None` (no outcome availability known yet) and a valid witness
/// covers the batch, returns `witness` and `witness_bounds` with `Ineligible(225)` ("pending
/// availability") without forging `Eligible`.
/// A supplied cutoff can tighten, never relax, the strict target start or
/// the earliest known publication of any question in the connected batch.
pub fn batch_eligibility(
    reg: &FcstRegistry,
    batch_seqs: &[u64],
    earliest_available_lo: Option<ForestTime>,
    info_sets: &InfoSetSnapshots,
) -> Result<BatchEligibilityReport, Refusal> {
    evaluate_batch(
        reg,
        batch_seqs,
        Availability::Caller(earliest_available_lo),
        info_sets,
    )
}

pub(super) fn evaluate_batch(
    reg: &FcstRegistry,
    batch_seqs: &[u64],
    availability: Availability<'_>,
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
            ForestTime::MAX,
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

    // Neither a page boundary nor requesting only the candidate may move
    // the input cut forward. Reconstruct the group before checking receipts.
    let Some(group) = connected_batch(&all_records, &cas, batch_seqs)? else {
        return Ok(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.incomplete_batch")),
            witness: None,
            witness_bounds: None,
        });
    };
    let batch_seqs = group.as_slice();
    let min_batch_seq = *batch_seqs.iter().min().expect("nonempty");
    let max_batch_seq = *batch_seqs.iter().max().expect("nonempty");

    // 1. Walk batch records and decode their bodies to extract every ForecastRecord & info_set
    //    (supporting both live FMT-FCST-2 registrations and FMT-BOOTCHAIN-1 bindings).
    let mut batch_forecasts = Vec::with_capacity(batch_seqs.len());
    let mut boot_binding: Option<BootRegistrationBinding> = None;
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
                eligibility: Eligibility::Ineligible(ref_225(
                    "forecast.eligibility.not_registration",
                )),
                witness: None,
                witness_bounds: None,
            });
        }
        let bytes = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.cas_body").expect("218"))?;
        let (_fid, fcst, binding) = decode_registration_body(&bytes)?;
        if fcst.world != *reg.world()
            || (!batch_forecasts.is_empty()
                && boot_binding
                    .as_ref()
                    .map(|b: &BootRegistrationBinding| (b.batch, b.receipt_line_digest))
                    != binding.as_ref().map(|b| (b.batch, b.receipt_line_digest)))
        {
            return Ok(BatchEligibilityReport {
                eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.mixed_batch")),
                witness: None,
                witness_bounds: None,
            });
        }
        boot_binding = binding;
        batch_forecasts.push((seq, fcst));
    }

    let imports = match availability {
        Availability::Caller(None) => Vec::new(),
        _ => imported_snapshots_in(&all_records, &cas)?,
    };
    let earliest_available_lo = publication_cut(reg, &batch_forecasts, &imports, availability)?;

    // A bootstrap batch is bound to its original receipt. An ordinary
    // registration can acquire a covering witness after an outage.
    let (w_dig, witness_bounds) = if let Some(ref binding) = boot_binding {
        let Some((boot_receipt, receipt_dig)) =
            find_committed_boot_receipt(&all_records, &cas, binding.receipt_line_digest)
        else {
            return Ok(BatchEligibilityReport {
                eligibility: Eligibility::Ineligible(ref_225(
                    "forecast.eligibility.missing_boot_receipt",
                )),
                witness: None,
                witness_bounds: None,
            });
        };
        let expected_manifest = bootreceipt_manifest(
            boot_receipt.head_seq,
            boot_receipt.head,
            boot_receipt.info_sets,
        );
        let Some(avail_lo) = earliest_available_lo else {
            let verified = witness::gate_eligible_for_manifest(
                boot_receipt.witness,
                expected_manifest,
                expected_manifest,
                &boot_receipt.token,
                boot_receipt.at,
                ForestTime::MAX,
                reg.world(),
                reg.witness_remote(),
                reg.witness_keys(),
            );
            return Ok(BatchEligibilityReport {
                eligibility: Eligibility::Ineligible(ref_225(
                    "forecast.eligibility.availability_unknown",
                )),
                witness: verified.ok().map(|()| WitnessDigest(receipt_dig)),
                witness_bounds: Some(boot_receipt.at),
            });
        };
        if let Err(err) = witness::gate_eligible_for_manifest(
            boot_receipt.witness,
            expected_manifest,
            expected_manifest,
            &boot_receipt.token,
            boot_receipt.at,
            avail_lo,
            reg.world(),
            reg.witness_remote(),
            reg.witness_keys(),
        ) {
            let loc = format!("forecast.eligibility.step_{}", err.step);
            return Ok(BatchEligibilityReport {
                eligibility: Eligibility::Ineligible(ref_225(&loc)),
                witness: None,
                witness_bounds: Some(boot_receipt.at),
            });
        }
        (Some(WitnessDigest(receipt_dig)), boot_receipt.at)
    } else {
        let report = covering_witness(
            reg,
            &all_records,
            &cas,
            max_batch_seq,
            earliest_available_lo,
        );
        let (Eligibility::Eligible, Some(digest), Some(bounds)) =
            (&report.eligibility, report.witness, report.witness_bounds)
        else {
            return Ok(report);
        };
        (Some(digest), bounds)
    };

    // 5. Input-cut leg (B3D-WP-08-42): every snapshot named by any batch info_set must have a
    //    committed SnapshotImport record at strictly lower CELL-FCST seq than min_batch_seq.
    let mut batch_info_snaps = BTreeSet::new();
    let mut input_hashes = BTreeSet::new();
    let missing = |reason| BatchEligibilityReport {
        eligibility: Eligibility::Ineligible(ref_225(reason)),
        witness: w_dig,
        witness_bounds: Some(witness_bounds),
    };
    for (_, fcst) in &batch_forecasts {
        let Some(inputs) =
            super::inputs::resolve(reg.base(), fcst.info_set, &imports, min_batch_seq)?
        else {
            return Ok(missing("forecast.eligibility.missing_or_late_input"));
        };
        let ids: BTreeSet<_> = inputs.iter().map(|i| i.id).collect();
        if let Some(claimed) = info_sets.snapshots_by_info_set.get(&fcst.info_set)
            && claimed.iter().copied().collect::<BTreeSet<_>>() != ids
        {
            return Ok(missing("forecast.eligibility.membership_mismatch"));
        }
        for imp in inputs {
            if batch_info_snaps.insert(imp.id) {
                imp.publisher_bytes(&cas, 64 * 1024 * 1024)?;
                input_hashes.insert(imp.snapshot.sha256());
            }
        }
    }

    // 6. Outcome leg (B3D-WP-08-42): no snapshot named by the batch's info_set may resolve any
    //    question of its own study at or after the forecast's cut.
    let mut input_cut = witness_bounds.hi;
    if !batch_info_snaps.is_empty() {
        let studies = load_all_studies(&all_records, &cas)?;
        // FMT-BOOTCHAIN-1 manifests name SHA-256 values. Importing the same
        // bytes under another release or source cannot hide an outcome.
        let by_snapshot: BTreeMap<_, _> = imports
            .iter()
            .map(|s| (s.id, s.snapshot.sha256()))
            .collect();
        let mut outcomes = BTreeSet::new();
        for (res, _) in super::resolve::load_resolutions(&all_records, &cas)? {
            let hash = by_snapshot.get(&res.snapshot).ok_or_else(|| {
                Refusal::at(REF_218, "forecast.eligibility.resolution_snapshot").expect("218")
            })?;
            if input_hashes.contains(hash) {
                outcomes.insert(res.question);
            }
        }

        for (_, fcst) in &batch_forecasts {
            if outcomes.contains(&fcst.question) {
                return Ok(missing("forecast.eligibility.info_set_resolves_own_study"));
            }
            for (_, study) in &studies {
                let Some(cut) = study
                    .roster
                    .iter()
                    .filter(|(_, q)| *q == fcst.question)
                    .map(|(cut, _)| *cut)
                    .min()
                else {
                    continue;
                };
                if study.lane == fcst.lane && study.horizon == fcst.segment.horizon {
                    input_cut = input_cut.min(cut);
                }
                if study
                    .roster
                    .iter()
                    .any(|(at, q)| *at >= cut && outcomes.contains(q))
                {
                    return Ok(missing("forecast.eligibility.info_set_resolves_own_study"));
                }
            }
        }
    }

    if imports.iter().any(|imp| {
        batch_info_snaps.contains(&imp.id)
            && (imp.snapshot.published().hi > input_cut || imp.snapshot.fetched() > input_cut)
    }) {
        return Ok(missing("forecast.eligibility.unavailable_input"));
    }
    Ok(BatchEligibilityReport {
        eligibility: Eligibility::Eligible,
        witness: w_dig,
        witness_bounds: Some(witness_bounds),
    })
}

/// Join candidate and baseline bodies on immutable ids inside the contiguous
/// registration span. Repeated baseline ids in later transactions are distinct.
fn connected_batch(
    records: &[LedgerRecord],
    cas: &CasStore,
    requested: &[u64],
) -> Result<Option<Vec<u64>>, Refusal> {
    use fforest_verify::forecast::is_baseline_author;
    let mut group: BTreeSet<u64> = requested.iter().copied().collect();
    for &seq in requested {
        let Some(i) = records
            .iter()
            .position(|r| r.seq == seq && r.kind == RecordKind::Registration)
        else {
            return Ok(None);
        };
        let decode = |r: &LedgerRecord| {
            decode_registration_body(
                &cas.get(r.body, 16 * 1024 * 1024)
                    .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.body").expect("218"))?,
            )
        };
        let (id, fcst, binding) = decode(&records[i])?;
        let same = |r: &&LedgerRecord| {
            r.kind == RecordKind::Registration && r.recorded == records[i].recorded
        };
        if let Some(b) = binding {
            for r in records[..i]
                .iter()
                .rev()
                .take_while(same)
                .chain(records[i + 1..].iter().take_while(same))
            {
                let (_, _, other) = decode(r)?;
                if other.is_some_and(|v| {
                    v.batch == b.batch && v.receipt_line_digest == b.receipt_line_digest
                }) {
                    group.insert(r.seq);
                }
            }
        } else if is_baseline_author(&fcst.author) {
            for r in records[i + 1..].iter().take_while(same) {
                let (other, candidate, boot) = decode(r)?;
                if boot.is_some() || other == id {
                    break;
                }
                if candidate.baselines.contains(&id) {
                    group.insert(r.seq);
                }
            }
        }
    }
    let mut members = Vec::new();
    for seq in group.clone() {
        let Some(i) = records.iter().position(|r| r.seq == seq) else {
            return Ok(None);
        };
        let (id, fcst, boot) = decode_registration_body(
            &cas.get(records[i].body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.body").expect("218"))?,
        )?;
        for wanted in &fcst.baselines {
            let mut found = false;
            for r in records[..i].iter().rev().take_while(|r| {
                r.kind == RecordKind::Registration && r.recorded == records[i].recorded
            }) {
                let (fid, b, bb) =
                    decode_registration_body(&cas.get(r.body, 16 * 1024 * 1024).map_err(
                        |_| Refusal::at(REF_218, "forecast.eligibility.body").expect("218"),
                    )?)?;
                if &fid == wanted && boot.is_some() == bb.is_some() {
                    group.insert(r.seq);
                    members.push((fid, b));
                    found = true;
                    break;
                }
            }
            if !found {
                return Ok(None);
            }
        }
        members.push((id, fcst));
    }
    let refs = members.iter().map(|(id, r)| (*id, r)).collect::<Vec<_>>();
    if super::baselines::check_same_tx_baselines(&refs).is_err() {
        return Ok(None);
    }
    Ok(Some(group.into_iter().collect()))
}

fn find_committed_boot_receipt(
    all_records: &[LedgerRecord],
    cas: &CasStore,
    expected_line_digest: Digest32,
) -> Option<(BootReceipt, Digest32)> {
    for rec in all_records {
        if rec.kind != RecordKind::Witness {
            continue;
        }
        let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024) else {
            continue;
        };
        if line_digest(&bytes) != expected_line_digest {
            continue;
        }
        if let Ok(line) = decode_boot_line(&bytes)
            && let BootBody::Receipt(receipt) = line.body
        {
            return Some((receipt, expected_line_digest));
        }
    }
    None
}

/// A failed receipt is evidence of a failed attempt. Keep looking for a
/// verified receipt covering this registration in the same journal.
fn covering_witness(
    reg: &FcstRegistry,
    records: &[LedgerRecord],
    cas: &CasStore,
    max_batch_seq: u64,
    cutoff: Option<ForestTime>,
) -> BatchEligibilityReport {
    let mut failure = BatchEligibilityReport {
        eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.no_witness")),
        witness: None,
        witness_bounds: None,
    };
    for rec in records {
        if rec.kind != RecordKind::Witness || rec.seq <= max_batch_seq {
            continue;
        }
        let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024) else {
            continue;
        };
        let Ok(receipt) = decode_witness(&bytes) else {
            continue;
        };
        let Some((seq, digest)) = receipt.head.seq_of(CELL_FCST) else {
            continue;
        };
        // Snapshot witnesses use the same record kind but sign a snapshot id.
        if seq < max_batch_seq
            || seq >= rec.seq
            || receipt.manifest != witness::head_manifest(&receipt.head)
        {
            continue;
        }
        let Ok(i) = records.binary_search_by_key(&seq, |r| r.seq) else {
            continue;
        };
        if record_digest(&records[i]).ok() != Some(digest) {
            continue;
        }
        if let Err(e) = witness::gate_eligible(
            &receipt,
            &receipt.head,
            cutoff.unwrap_or(ForestTime::MAX),
            reg.world(),
            reg.witness_remote(),
            reg.witness_keys(),
        ) {
            if failure.witness_bounds.is_none() {
                failure.eligibility = Eligibility::Ineligible(ref_225(&format!(
                    "forecast.eligibility.step_{}",
                    e.step
                )));
                failure.witness_bounds = Some(receipt.at);
            }
            continue;
        }
        let Ok(digest) = witness_digest(&receipt) else {
            continue;
        };
        return BatchEligibilityReport {
            eligibility: if cutoff.is_some() {
                Eligibility::Eligible
            } else {
                Eligibility::Ineligible(ref_225("forecast.eligibility.availability_unknown"))
            },
            witness: Some(digest),
            witness_bounds: Some(receipt.at),
        };
    }
    failure
}

fn load_all_studies(
    all_records: &[LedgerRecord],
    cas: &CasStore,
) -> Result<Vec<(StudyId, fforest_verify::forecast::StudyRecord)>, Refusal> {
    let mut out = Vec::new();
    for rec in all_records {
        if rec.kind == RecordKind::Custom(super::CUSTOM_STUDY_REGISTRATION) {
            let bytes = cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.study").expect("218"))?;
            let study = decode_study(&bytes)?;
            out.push((study.id()?, study));
        }
    }
    Ok(out)
}
