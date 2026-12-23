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
    BootBody, BootReceipt, bootreceipt_manifest, decode_boot_line, line_digest,
};
use super::snapshot_import::{ImportedSnapshot, first_publication_in, imported_snapshots_in};
use super::{FcstRegistry, decode_registration_body, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::{LedgerRecord, RecordKind, record_digest};
use crate::witness::{
    self, WitnessKind, WitnessReceipt, decode as decode_witness, digest as witness_digest,
};
use fforest_core::ids::{
    Anchor, CELL_FCST, Digest32, ForecastId, InputManifestDigest, QuestionId, SnapshotId, StudyId,
    WitnessDigest, WorldKind,
};
use fforest_core::refusal::{REF_218, REF_225, Refusal};
use fforest_core::time::{ForestTime, TimeBounds};
use fforest_verify::forecast::{
    ForecastRecord, Question, RegistrationRule, decode_study, is_baseline_author, question_id,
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
#[derive(Clone, Copy)]
pub(super) enum Availability<'a> {
    Caller(Option<ForestTime>),
    Ledger(&'a BTreeMap<QuestionId, Question>),
}

fn publication_cut(
    reg: &FcstRegistry,
    forecasts: &[(ForecastId, &ForecastRecord)],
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
    if let Some(report) = fixed_verdict(reg, batch_seqs) {
        return Ok(report);
    }
    let records = reg
        .open_fcst_journal()?
        .records()
        .map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base())
        .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.cas_open").expect("218"))?;
    EligibilityReader::new(
        reg,
        &records,
        &cas,
        Availability::Caller(earliest_available_lo),
        info_sets,
    )
    .evaluate(batch_seqs)
}

fn fixed_verdict(reg: &FcstRegistry, batch_seqs: &[u64]) -> Option<BatchEligibilityReport> {
    if batch_seqs.is_empty() {
        return Some(BatchEligibilityReport {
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
        return Some(BatchEligibilityReport {
            eligibility: Eligibility::Exempt,
            witness: None,
            witness_bounds: None,
        });
    }

    // Replay world batches are always gate-ineligible (B3D-WP-08-42).
    if matches!(reg.world(), WorldKind::Replay { .. }) {
        return Some(BatchEligibilityReport {
            eligibility: Eligibility::Ineligible(ref_225("forecast.eligibility.replay_world")),
            witness: None,
            witness_bounds: None,
        });
    }

    None
}

fn denied(reason: &str) -> BatchEligibilityReport {
    BatchEligibilityReport {
        eligibility: Eligibility::Ineligible(ref_225(reason)),
        witness: None,
        witness_bounds: None,
    }
}

struct Registration {
    id: ForecastId,
    forecast: ForecastRecord,
    boot: Option<(u64, Digest32)>,
    links: Vec<u64>,
    unresolved: usize,
}

/// A read uses one journal prefix, question catalogue and input roster. No
/// conclusion survives into a later read, even at the same journal head.
pub(super) struct EligibilityReader<'a> {
    reg: &'a FcstRegistry,
    records: &'a [LedgerRecord],
    cas: &'a CasStore,
    availability: Availability<'a>,
    info_sets: &'a InfoSetSnapshots,
    registrations: BTreeMap<u64, Registration>,
    imports: Option<Vec<ImportedSnapshot>>,
    reports: BTreeMap<u64, BatchEligibilityReport>,
}

impl<'a> EligibilityReader<'a> {
    pub(super) fn new(
        reg: &'a FcstRegistry,
        records: &'a [LedgerRecord],
        cas: &'a CasStore,
        availability: Availability<'a>,
        info_sets: &'a InfoSetSnapshots,
    ) -> Self {
        Self {
            reg,
            records,
            cas,
            availability,
            info_sets,
            registrations: BTreeMap::new(),
            imports: None,
            reports: BTreeMap::new(),
        }
    }

    pub(super) fn report(&mut self, seq: u64) -> Result<BatchEligibilityReport, Refusal> {
        if let Some(report) = fixed_verdict(self.reg, &[seq]) {
            return Ok(report);
        }
        if let Some(report) = self.reports.get(&seq) {
            return Ok(report.clone());
        }
        self.evaluate(&[seq])
    }

    fn evaluate(&mut self, requested: &[u64]) -> Result<BatchEligibilityReport, Refusal> {
        let mut group = BTreeSet::new();
        let mut pending = requested.to_vec();
        while let Some(seq) = pending.pop() {
            if !group.insert(seq) {
                continue;
            }
            if !self.registrations.contains_key(&seq) {
                let Ok(i) = self.records.binary_search_by_key(&seq, |r| r.seq) else {
                    return Ok(denied("forecast.eligibility.incomplete_batch"));
                };
                if self.records[i].kind != RecordKind::Registration {
                    return Ok(denied("forecast.eligibility.incomplete_batch"));
                }
                self.index_span(i)?;
            }
            let member = &self.registrations[&seq];
            if member.unresolved != 0 {
                return Ok(denied("forecast.eligibility.incomplete_batch"));
            }
            pending.extend_from_slice(&member.links);
        }
        let first = *group.first().expect("nonempty request");
        let binding = self.registrations[&first].boot;
        let mut forecasts = Vec::with_capacity(group.len());
        for seq in &group {
            let member = &self.registrations[seq];
            if member.forecast.world != *self.reg.world() || member.boot != binding {
                return Ok(denied("forecast.eligibility.mixed_batch"));
            }
            forecasts.push((member.id, &member.forecast));
        }
        if super::baselines::check_same_tx_baselines(&forecasts).is_err() {
            return Ok(denied("forecast.eligibility.incomplete_batch"));
        }
        if !matches!(self.availability, Availability::Caller(None)) && self.imports.is_none() {
            self.imports = Some(imported_snapshots_in(self.records, self.cas)?);
        }
        let report = check_group(
            self,
            &forecasts,
            &group,
            first,
            *group.last().expect("nonempty request"),
            binding,
        )?;
        // Only single-row requests are known to address exactly one component.
        if requested.len() == 1 {
            for seq in group {
                self.reports.insert(seq, report.clone());
            }
        }
        Ok(report)
    }

    // RegistrationBatch accepts both orders. Use the latest preceding
    // occurrence of each baseline ID, or its first following occurrence
    // for a candidate-first batch. A new occurrence starts a fresh set
    // of links. Equal clocks alone never connect registrations.
    fn index_span(&mut self, i: usize) -> Result<(), Refusal> {
        let at = &self.records[i];
        let same = |r: &LedgerRecord| {
            r.kind == RecordKind::Registration && r.epoch == at.epoch && r.recorded == at.recorded
        };
        let mut start = i;
        while start > 0 && same(&self.records[start - 1]) {
            start -= 1;
        }
        let mut baselines = BTreeMap::new();
        let mut waiting: BTreeMap<ForecastId, Vec<u64>> = BTreeMap::new();
        let mut boot_batches = BTreeMap::new();
        let mut boot_baselines = BTreeSet::new();
        for r in self.records[start..].iter().take_while(|r| same(r)) {
            let bytes = self
                .cas
                .get(r.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.eligibility.body").expect("218"))?;
            let (id, forecast, binding) = decode_registration_body(&bytes)?;
            let boot = binding.map(|b| (b.batch, b.receipt_line_digest));
            let mut links = Vec::new();
            let mut unresolved = 0;
            if let Some(key) = boot {
                // The original receipt identifies all bootstrap members, even
                // when no baseline is shared. Never cross into ordinary rows.
                baselines.clear();
                waiting.clear();
                if let Some(previous) = boot_batches.insert(key, r.seq) {
                    links.push(previous);
                }
                // Bootstrap references are line digests mapped in chain order.
                // Only an earlier line under this receipt can satisfy them.
                if forecast
                    .baselines
                    .iter()
                    .any(|b| !boot_baselines.contains(&(key, *b)))
                {
                    unresolved = 1;
                }
                if is_baseline_author(&forecast.author) {
                    boot_baselines.insert((key, id));
                }
            } else {
                if is_baseline_author(&forecast.author) {
                    baselines.insert(id, r.seq);
                    links = waiting.remove(&id).unwrap_or_default();
                    for seq in &links {
                        self.registrations
                            .get_mut(seq)
                            .expect("waiting registration")
                            .unresolved -= 1;
                    }
                }
                for wanted in &forecast.baselines {
                    if let Some(&previous) = baselines.get(wanted) {
                        links.push(previous);
                    } else {
                        unresolved += 1;
                        waiting.entry(*wanted).or_default().push(r.seq);
                    }
                }
            }
            for seq in &links {
                self.registrations
                    .get_mut(seq)
                    .expect("indexed earlier registration")
                    .links
                    .push(r.seq);
            }
            self.registrations.insert(
                r.seq,
                Registration {
                    id,
                    forecast,
                    boot,
                    links,
                    unresolved,
                },
            );
        }
        Ok(())
    }
}

fn check_group(
    reader: &EligibilityReader<'_>,
    batch_forecasts: &[(ForecastId, &ForecastRecord)],
    group_seqs: &BTreeSet<u64>,
    min_batch_seq: u64,
    max_batch_seq: u64,
    boot_binding: Option<(u64, Digest32)>,
) -> Result<BatchEligibilityReport, Refusal> {
    let reg = reader.reg;
    let all_records = reader.records;
    let cas = reader.cas;
    let imports = reader.imports.as_deref().unwrap_or_default();
    let info_sets = reader.info_sets;
    let earliest_available_lo =
        publication_cut(reg, batch_forecasts, imports, reader.availability)?;

    // A bootstrap batch is bound to its original receipt. An ordinary
    // registration can acquire a covering witness after an outage.
    let (w_dig, witness_bounds) = if let Some((_, receipt_line_digest)) = boot_binding {
        let Some((boot_receipt, receipt_dig)) =
            find_committed_boot_receipt(all_records, cas, receipt_line_digest)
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
        let report = covering_witness(reg, all_records, cas, max_batch_seq, earliest_available_lo);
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
    // Ordinary non-Sim registrations recorded with the uninitialized EPOCH sentinel (no receipt)
    // or with a recorded upper bound not strictly before the publication cut are never promoted
    // purely by receiving a later witness.
    if boot_binding.is_none() {
        for &seq in group_seqs {
            if let Ok(i) = all_records.binary_search_by_key(&seq, |r| r.seq) {
                let recorded = all_records[i].recorded;
                if super::is_uninitialized_epoch_bounds(recorded) {
                    return Ok(missing("forecast.eligibility.epoch_uninitialized_clock"));
                }
                if let Some(avail_lo) = earliest_available_lo
                    && recorded.hi >= avail_lo
                {
                    return Ok(missing("forecast.eligibility.recorded_not_before_cut"));
                }
            }
        }
    }
    for (_, fcst) in batch_forecasts {
        let Some(inputs) =
            super::inputs::resolve(reg.base(), fcst.info_set, imports, min_batch_seq)?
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
                imp.publisher_bytes(cas, 64 * 1024 * 1024)?;
                input_hashes.insert(imp.snapshot.sha256());
            }
        }
    }

    // 6. Outcome leg (B3D-WP-08-42): no snapshot named by the batch's info_set may resolve any
    //    question of its own study at or after the forecast's cut.
    let mut input_cut = witness_bounds.hi;
    if !batch_info_snaps.is_empty() {
        let studies = load_all_studies(all_records, cas)?;
        // FMT-BOOTCHAIN-1 manifests name SHA-256 values. Importing the same
        // bytes under another release or source cannot hide an outcome.
        let by_snapshot: BTreeMap<_, _> = imports
            .iter()
            .map(|s| (s.id, s.snapshot.sha256()))
            .collect();
        let mut outcomes = BTreeSet::new();
        for (res, _) in super::resolve::load_resolutions(all_records, cas)? {
            let hash = by_snapshot.get(&res.snapshot).ok_or_else(|| {
                Refusal::at(REF_218, "forecast.eligibility.resolution_snapshot").expect("218")
            })?;
            if input_hashes.contains(hash) {
                outcomes.insert(res.question);
            }
        }

        for (_, fcst) in batch_forecasts {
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
