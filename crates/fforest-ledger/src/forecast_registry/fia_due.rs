//! §10.9 S1 protected FIA due-slot registration API and strict first-publication outcome
//! matching (`BD-560`, `B3D-WP-08-73`, `B3D-WP-08-77`, `B3D-WP-08-78`, `B3D-WP-08-79`).
//!
//! Main never sees `PLOT.CN` or the ingest slot secret: it consumes only BD-880 imported
//! `FMT-SNAP-1` snapshots (`FiaSlot` roster, `FiaRotationPin`, and `FiaSlotOutcome` blobs),
//! registers candidate `Bernoulli { p }` and `Principal::Reference` `Bernoulli { p: 1/2 }`
//! pairs strictly in one atomic `CELL-FCST` transaction under one verified `FMT-WITNESS-1`
//! receipt, returns only counts and digests in [`FiaDueReceipt`], and resolves uniquely
//! matched outcomes into §10.6 `Resolution { kind: First }`.

use std::collections::{BTreeMap, BTreeSet};

use super::snapshot_import::{ImportedSnapshot, WitnessSubmitter, list_imported_snapshots};
use super::{FcstRegistry, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::{CommittedHead, ExpectedHead, LedgerRecord, RecordKind, record_digest};
use crate::witness::{
    encode as encode_witness, head_manifest, verify_offline as verify_witness_offline,
};
use fforest_claim::claim::codec::encode_v2 as encode_claim_v2;
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::{CodeClass, CodeClassTable, Representation};
use fforest_claim::claim::support::{Additivity, ExtBy, Support};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::{
    FiaRotationPin, FiaSlot, FiaSlotOutcome, OutcomeVintageRule, decode_fia_outcomes,
    decode_fia_roster,
};
use fforest_core::ids::{
    CELL_CLAIM, CELL_FCST, ClaimId, CodeClassId, CodeId, Digest32, ForecastId, InputManifestDigest,
    LaneId, Principal, RegionId, ResolverId, SeriesId, SnapshotId, SubjectRef,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{
    REF_110, REF_218, REF_222, REF_223, REF_225, REF_239, REF_258, Refusal,
};
use fforest_core::time::{
    CivilDate, Days, ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval,
    TimeSource,
};
use fforest_core::units::{
    DistSpec, EvidenceClass, FamilyKind, MeasUnit, MeasurandId, QtySpec, Ratio, ValidityBox,
};
use fforest_verify::forecast::{
    CorrectionTag, ForecastRecord, Question, RegistrationRule, Resolution, ResolutionKind,
    SegmentKey, encode_resolution, encode_v2, forecast_id, question_id,
};
use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};

/// Canonical code-class vocabulary for FIA plot status outcome claims (`1 = Forest`, `2 = Nonforest`).
pub const FIA_PLOT_STATUS_CLASS: &str = "fia-plot-status";

fn fia_plot_status_table() -> CodeClassTable {
    let mut codes = BTreeSet::new();
    codes.insert(CodeId("Forest".into()));
    codes.insert(CodeId("Nonforest".into()));
    CodeClassTable::new(vec![(CodeClassId(FIA_PLOT_STATUS_CLASS.into()), codes)])
        .expect("static FIA plot status vocabulary")
}

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref222(loc: &str) -> Refusal {
    Refusal::at(REF_222, loc).expect("owned refusal 222")
}

fn ref223(loc: &str) -> Refusal {
    Refusal::at(REF_223, loc).expect("owned refusal 223")
}

fn ref225(loc: &str) -> Refusal {
    Refusal::at(REF_225, loc).expect("owned refusal 225")
}

fn ref239(loc: &str) -> Refusal {
    Refusal::at(REF_239, loc).expect("owned refusal 239")
}

fn ref258(loc: &str) -> Refusal {
    Refusal::at(REF_258, loc).expect("owned refusal 258")
}

fn ref110_outside_roster(roster: SnapshotId) -> Refusal {
    Refusal::at(
        REF_110,
        format!("forecast.fia_due.110/roster={}", roster.0.to_hex()),
    )
    .expect("owned refusal 110 with roster snapshot fix_hint")
}

/// Caller metadata for the candidate forecaster registering FIA due-slot probabilities
/// (`BD-560` Scope §3, `B3D-WP-08-79`).
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateSpec {
    pub author: Principal,
    pub procedure: Digest32,
    pub info_set: InputManifestDigest,
    pub estimand: MeasurandId,
    pub resolver: ResolverId,
    pub support: Support,
    pub region: RegionId,
    pub horizon: Days,
    /// Must be `Principal::Reference { .. }` naming the `p = 1/2` reference (`B3D-WP-08-79`).
    pub reference_author: Principal,
    pub reference_procedure: Digest32,
}

/// Counts-and-digests-only aggregate receipt published by [`register_fia_due`] (`B3D-WP-08-79`).
///
/// Exact P-8 keys: `candidates, references, refused, roster, roster_rows, witness`.
/// Never contains slot digests or per-slot probabilities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiaDueReceipt {
    pub roster: SnapshotId,
    pub roster_rows: u64,
    pub candidates: u64,
    pub references: u64,
    pub witness: Digest32,
    pub refused: BTreeMap<u16, u64>,
}

impl FiaDueReceipt {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value()).map_err(|_| ref218("forecast.fia_due.receipt.encode"))
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let out: Self =
            canonical::from_bytes(bytes).map_err(|_| ref218("forecast.fia_due.receipt.decode"))?;
        if out.p8_bytes()? != bytes {
            return Err(ref218("forecast.fia_due.receipt.noncanonical"));
        }
        Ok(out)
    }
}

impl Canonical for FiaDueReceipt {
    fn to_value(&self) -> Value {
        let refused_entries: Vec<(String, Value)> = self
            .refused
            .iter()
            .map(|(code, count)| (code.to_string(), count.to_value()))
            .collect();
        let refused = Value::Object(refused_entries);
        obj([
            ("candidates", self.candidates.to_value()),
            ("references", self.references.to_value()),
            ("refused", refused),
            ("roster", self.roster.to_value()),
            ("roster_rows", self.roster_rows.to_value()),
            ("witness", self.witness.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "candidates",
                "references",
                "refused",
                "roster",
                "roster_rows",
                "witness",
            ],
        )?;
        let raw_refused = value
            .get("refused")
            .and_then(Value::as_object)
            .ok_or_else(|| CanonicalError::new(0, "FiaDueReceipt.refused must be an object"))?;
        let mut refused = BTreeMap::new();
        for (k, v) in raw_refused {
            let code: u16 = k
                .parse()
                .map_err(|_| CanonicalError::new(0, "refused key must be numeric code"))?;
            let count = u64::from_value(v)?;
            if refused.insert(code, count).is_some() {
                return Err(CanonicalError::new(0, "duplicate refused code"));
            }
        }
        Ok(Self {
            roster: SnapshotId::from_value(value.get("roster").expect("checked"))?,
            roster_rows: u64::from_value(value.get("roster_rows").expect("checked"))?,
            candidates: u64::from_value(value.get("candidates").expect("checked"))?,
            references: u64::from_value(value.get("references").expect("checked"))?,
            witness: Digest32::from_value(value.get("witness").expect("checked"))?,
            refused,
        })
    }
}

/// Request options for [`register_fia_due`].
pub struct RegisterFiaDueRequest<'a> {
    pub roster: SnapshotId,
    pub rotation: SnapshotId,
    pub candidate: &'a CandidateSpec,
    /// Optional explicit known publication lower bound (e.g. from an earlier known release).
    /// If present and earlier than `field_day_lo`, this bound governs `222` (`INV-FCST-1`).
    pub known_publication_lo: Option<ForestTime>,
    /// Shared witness submitter covering the whole registration batch (`225` if `None` or outage).
    pub witness: Option<&'a dyn WitnessSubmitter>,
}

/// Build the exact per-slot §10.9 `Question` (`B3D-WP-08-79`):
/// `{source: <FIA frame SourceId>, series: "fia.slot.<slot hex>", target: [field_day_lo, Y+1-01-01T00:00Z)}`.
pub fn slot_question(
    frame_source: &fforest_core::ids::SourceId,
    pin: &FiaRotationPin,
    slot: Digest32,
) -> Result<Question, Refusal> {
    let target_end = ForestTime::from_civil(
        CivilDate::new(i32::from(pin.target_y) + 1, 1, 1)
            .map_err(|_| ref218("forecast.fia_due.target_end_date"))?,
        0,
    )
    .ok_or_else(|| ref218("forecast.fia_due.target_end_ts"))?;
    let target = TimeInterval::new(pin.field_day_lo, target_end)
        .map_err(|_| ref218("forecast.fia_due.target_interval"))?;
    let series = SeriesId::new(format!("fia.slot.{}", slot.to_hex()))
        .map_err(|_| ref218("forecast.fia_due.series_id"))?;
    Ok(Question {
        source: frame_source.clone(),
        series,
        target,
    })
}

/// Build the exact per-state FIA plot-status lane identifier (`"<statecd>.fia.plot_status"`).
pub fn fia_lane_id(statecd: u8) -> Result<LaneId, Refusal> {
    LaneId::new(format!("{statecd}.fia.plot_status"))
        .map_err(|_| ref218("forecast.fia_due.lane_id"))
}

/// Exact §10.9 scoring rule for FIA sampled forest status:
/// `Brier { span: Constant(LossSpan(3/4)), weights: Equal }`.
pub fn fia_brier_rule() -> ScoringRule {
    let span = LossSpan::from_ratio(Ratio::new(3, 4).expect("3/4")).expect("valid LossSpan 3/4");
    ScoringRule::Brier {
        span: Span::Constant(span),
        weights: SlotWeights::Equal,
    }
}

fn find_imported_snapshot(
    reg: &FcstRegistry,
    id: SnapshotId,
) -> Result<ImportedSnapshot, Refusal> {
    let all = list_imported_snapshots(reg)?;
    all.into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| ref258("forecast.fia_due.snapshot_not_imported"))
}

fn load_roster_and_pin(
    reg: &FcstRegistry,
    roster_id: SnapshotId,
    rotation_id: SnapshotId,
) -> Result<(ImportedSnapshot, Vec<FiaSlot>, FiaRotationPin), Refusal> {
    let cas = CasStore::open(reg.base()).map_err(|_| ref218("forecast.fia_due.cas_open"))?;
    let roster_imp = find_imported_snapshot(reg, roster_id)?;
    let rot_imp = find_imported_snapshot(reg, rotation_id)?;
    let roster_bytes = roster_imp.publisher_bytes(&cas, 64 * 1024 * 1024)?;
    let rot_bytes = rot_imp.publisher_bytes(&cas, 16 * 1024 * 1024)?;
    let slots = decode_fia_roster(&roster_bytes)?;
    let pin = FiaRotationPin::from_p8(&rot_bytes)?;
    if slots.is_empty() {
        return Err(ref218("forecast.fia_due.empty_roster"));
    }
    if slots.iter().any(|s| s.statecd != pin.statecd || s.prev_invyr != pin.prev.0) {
        return Err(ref258("forecast.fia_due.roster_pin_mismatch"));
    }
    Ok((roster_imp, slots, pin))
}

/// Register candidate `Bernoulli { p }` and `Principal::Reference` `Bernoulli { p: 1/2 }`
/// forecasts for frozen FIA due slots in one atomic `CELL-FCST` transaction under one shared
/// verified `FMT-WITNESS-1` receipt (`BD-560` Scope §3, `B3D-WP-08-79`).
pub fn register_fia_due(
    reg: &mut FcstRegistry,
    req: &RegisterFiaDueRequest<'_>,
    slots_p: &[(Digest32, Ratio)],
    expected: ExpectedHead,
) -> Result<FiaDueReceipt, Refusal> {
    let laws: Vec<(Digest32, Representation)> = slots_p
        .iter()
        .map(|&(slot, p)| (slot, Representation::Closed(DistSpec::Bernoulli { p })))
        .collect();
    register_fia_due_laws(reg, req, &laws, true, expected)
}

/// Lower-level registration entry point accepting explicit candidate `Representation`s and an
/// `include_reference` flag so unit tests can directly exercise `239` (bare / non-Bernoulli law)
/// and `224` (missing reference baseline) through the exact same commit path.
pub fn register_fia_due_laws(
    reg: &mut FcstRegistry,
    req: &RegisterFiaDueRequest<'_>,
    slots_law: &[(Digest32, Representation)],
    include_reference: bool,
    expected: ExpectedHead,
) -> Result<FiaDueReceipt, Refusal> {
    if !matches!(req.candidate.reference_author, Principal::Reference { .. }) {
        return Err(ref218("forecast.fia_due.reference_author_must_be_reference"));
    }
    let (roster_imp, roster_slots, pin) = load_roster_and_pin(reg, req.roster, req.rotation)?;
    let roster_set: BTreeSet<Digest32> = roster_slots.iter().map(|s| s.slot).collect();
    if slots_law.is_empty() {
        return Err(ref218("forecast.fia_due.empty_submission"));
    }

    // Check every submitted slot belongs to the frozen roster (110 with roster SnapshotId in fix_hint)
    // and carries a valid Bernoulli predictive law (239).
    let mut seen_submitted = BTreeSet::new();
    for (slot, law) in slots_law {
        if !roster_set.contains(slot) {
            return Err(ref110_outside_roster(req.roster));
        }
        if !seen_submitted.insert(*slot) {
            return Err(ref218("forecast.fia_due.duplicate_slot_submission"));
        }
        match law {
            Representation::Closed(DistSpec::Bernoulli { p })
                if *p >= Ratio::ZERO && *p <= Ratio::ONE => {}
            _ => return Err(ref239("forecast.239/fia_due_requires_bernoulli")),
        }
    }

    // Check witness availability and strict timing BEFORE any CELL-FCST append (225 / 222).
    let Some(submitter) = req.witness else {
        return Err(ref225("forecast.fia_due.unwitnessed"));
    };
    let pre_anchor = reg
        .open_fcst_journal()?
        .anchor()
        .map_err(map_store_err_to_refusal)?;
    let Some(preview_receipt) = submitter.submit(&pre_anchor, head_manifest(&pre_anchor)) else {
        return Err(ref225("forecast.fia_due.witness_outage"));
    };
    let preview_bytes =
        encode_witness(&preview_receipt).map_err(|_| ref225("forecast.fia_due.witness_encode"))?;
    let _ = verify_witness_offline(
        &preview_bytes,
        reg.witness_remote(),
        std::slice::from_ref(&pre_anchor),
        reg.witness_keys(),
    )
    .map_err(|_| ref225("forecast.fia_due.witness_unverified"))?;

    // Witness at.hi must strictly precede both field_day_lo and any known publication bound (222).
    if preview_receipt.at.hi >= pin.field_day_lo {
        return Err(ref222("forecast.fia_due.witness_after_field_day"));
    }
    if let Some(pub_lo) = req.known_publication_lo
        && preview_receipt.at.hi >= pub_lo
    {
        return Err(ref222("forecast.fia_due.witness_after_publication"));
    }

    // Construct per-slot Question, Reference (p = 1/2), and Candidate records.
    let lane = fia_lane_id(pin.statecd)?;
    let scoring = fia_brier_rule();
    let ref_dist = Representation::Closed(DistSpec::Bernoulli {
        p: Ratio::new(1, 2).expect("1/2"),
    });
    let mut questions = BTreeMap::new();
    let mut records = Vec::with_capacity(slots_law.len() * 2);
    let mut ref_count = 0u64;
    let mut cand_count = 0u64;

    for (slot, cand_dist) in slots_law {
        let q = slot_question(roster_imp.snapshot.source(), &pin, *slot)?;
        let qid = question_id(&q);
        let window = q.target_window();
        questions.insert(qid, q);

        let mut baselines = Vec::new();
        if include_reference {
            let ref_rec = ForecastRecord {
                question: qid,
                estimand: req.candidate.estimand.clone(),
                support: req.candidate.support.clone(),
                dist: ref_dist.clone(),
                info_set: req.candidate.info_set,
                rule: RegistrationRule::Strict,
                resolver: req.candidate.resolver.clone(),
                vintage: OutcomeVintageRule::FirstPublicationHashed,
                window,
                scoring: scoring.clone(),
                baselines: Vec::new(),
                author: req.candidate.reference_author.clone(),
                segment: SegmentKey {
                    family: FamilyKind::World,
                    estimand: req.candidate.estimand.clone(),
                    lane: lane.clone(),
                    region: req.candidate.region.clone(),
                    horizon: req.candidate.horizon,
                    procedure: req.candidate.reference_procedure,
                    correction: CorrectionTag::Raw,
                },
                world: reg.world().clone(),
                lane: lane.clone(),
                status_p: None,
            };
            let ref_bytes = encode_v2(&ref_rec)?;
            let ref_fid = forecast_id(&ref_bytes);
            baselines.push(ref_fid);
            records.push(ref_rec);
            ref_count += 1;
        }

        let cand_rec = ForecastRecord {
            question: qid,
            estimand: req.candidate.estimand.clone(),
            support: req.candidate.support.clone(),
            dist: cand_dist.clone(),
            info_set: req.candidate.info_set,
            rule: RegistrationRule::Strict,
            resolver: req.candidate.resolver.clone(),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            window,
            scoring: scoring.clone(),
            baselines,
            author: req.candidate.author.clone(),
            segment: SegmentKey {
                family: FamilyKind::World,
                estimand: req.candidate.estimand.clone(),
                lane: lane.clone(),
                region: req.candidate.region.clone(),
                horizon: req.candidate.horizon,
                procedure: req.candidate.procedure,
                correction: CorrectionTag::Raw,
            },
            world: reg.world().clone(),
            lane: lane.clone(),
            status_p: None,
        };
        records.push(cand_rec);
        cand_count += 1;
    }

    // Bind ledger clock to witness time bounds for G-FCST-1 check inside FcstRegistry::register.
    let witness_clock = TimeBounds::new(
        preview_receipt.at.lo,
        preview_receipt.at.hi,
        TimeEvidence {
            source: TimeSource::Witness,
            receipt: Some(req.roster.0),
        },
    )
    .map_err(|_| ref218("forecast.fia_due.witness_clock"))?;
    let prev_clock = reg.ledger_clock();
    let _ = reg.admit_ledger_clock(witness_clock)?;

    let batch = super::RegistrationBatch { records, questions };
    let head_before = reg.expected_head()?;
    let reg_result = reg.register(batch, expected);
    if reg_result.is_err() {
        reg.set_ledger_clock(prev_clock);
        return Err(reg_result.expect_err("checked is_err"));
    }
    let head_after = reg.expected_head()?;

    // If idempotent (no new records appended), return the existing witness covering the batch.
    if head_after == head_before {
        let existing_witness = latest_head_witness(reg)?.unwrap_or(preview_receipt.manifest);
        return Ok(FiaDueReceipt {
            roster: req.roster,
            roster_rows: roster_slots.len() as u64,
            candidates: cand_count,
            references: ref_count,
            witness: existing_witness,
            refused: BTreeMap::new(),
        });
    }

    // Commit one shared FMT-WITNESS-1 receipt covering the newly committed registration batch.
    let post_anchor = reg
        .open_fcst_journal()?
        .anchor()
        .map_err(map_store_err_to_refusal)?;
    let Some(final_receipt) = submitter.submit(&post_anchor, head_manifest(&post_anchor)) else {
        return Err(ref225("forecast.fia_due.post_batch_witness_outage"));
    };
    let final_bytes =
        encode_witness(&final_receipt).map_err(|_| ref225("forecast.fia_due.final_witness_enc"))?;
    let w_digest = verify_witness_offline(
        &final_bytes,
        reg.witness_remote(),
        std::slice::from_ref(&post_anchor),
        reg.witness_keys(),
    )
    .map_err(|_| ref225("forecast.fia_due.final_witness_verify"))?;

    let mut cas = CasStore::open(reg.base()).map_err(|_| ref218("forecast.fia_due.cas_open"))?;
    let stored = cas
        .put_bytes(&final_bytes)
        .map_err(|_| ref218("forecast.fia_due.witness_cas_put"))?;
    let mut journal = reg.open_fcst_journal()?;
    let cur_head = journal
        .head()
        .map_err(map_store_err_to_refusal)?
        .ok_or_else(|| ref218("forecast.fia_due.no_head"))?
        .expected();
    let rec = LedgerRecord {
        cell: CELL_FCST,
        epoch: cur_head.epoch,
        seq: cur_head.seq + 1,
        prev: cur_head.digest,
        body: stored.root,
        cites: Vec::new(),
        kind: RecordKind::Witness,
        author: None,
        recorded: final_receipt.at,
    };
    journal
        .append(cur_head, &post_anchor, &[rec], |_| Ok(()))
        .map_err(map_store_err_to_refusal)?;

    Ok(FiaDueReceipt {
        roster: req.roster,
        roster_rows: roster_slots.len() as u64,
        candidates: cand_count,
        references: ref_count,
        witness: w_digest.0,
        refused: BTreeMap::new(),
    })
}

fn latest_head_witness(reg: &FcstRegistry) -> Result<Option<Digest32>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| ref218("forecast.fia_due.cas_open"))?;
    for rec in records.iter().rev() {
        if rec.kind != RecordKind::Witness {
            continue;
        }
        if let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024)
            && let Ok(parsed) = crate::witness::decode(&bytes)
            && parsed.manifest == head_manifest(&parsed.head)
            && let Ok(wd) = crate::witness::digest(&parsed)
        {
            return Ok(Some(wd.0));
        }
    }
    Ok(None)
}

/// Summary of strict first-publication matching over an imported `FiaSlotOutcome` snapshot
/// (`BD-560` Scope §4, offered to `BD-296`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiaMatchReport {
    pub roster: SnapshotId,
    pub outcome_snapshot: SnapshotId,
    pub resolved: Vec<Resolution>,
    pub unresolved_slots: Vec<Digest32>,
}

/// Pure eligibility predicate for one [`FiaSlotOutcome`] under strict first-publication matching
/// (`BD-560` Scope §4): resolves iff unique (`!duplicate`), unambiguous (`!ambiguous`),
/// `status` is `Some(1)` (forest) or `Some(2)` (nonforest), `measured = Some(m)` with
/// `witness_at_hi < m`, AND `witness_at_hi < outcome_published_lo`.
pub const fn fia_outcome_is_resolvable(
    outcome: &FiaSlotOutcome,
    witness_at_hi: ForestTime,
    outcome_published_lo: ForestTime,
) -> Option<u8> {
    if outcome.duplicate || outcome.ambiguous {
        return None;
    }
    let Some(status) = outcome.status else {
        return None;
    };
    if status != 1 && status != 2 {
        return None;
    }
    let Some(measured) = outcome.measured else {
        return None;
    };
    if witness_at_hi.as_micros() >= measured.as_micros()
        || witness_at_hi.as_micros() >= outcome_published_lo.as_micros()
    {
        return None;
    }
    Some(status)
}

/// Request parameters for [`match_fia_outcomes`].
pub struct MatchFiaOutcomesRequest<'a> {
    pub roster_id: SnapshotId,
    pub rotation_id: SnapshotId,
    pub outcome_snapshot_id: SnapshotId,
    pub witness_at_hi: ForestTime,
    pub estimand: &'a MeasurandId,
    pub support: &'a Support,
}

/// Match imported `FiaSlotOutcome` rows strictly against the frozen roster and registration
/// witness bound, committing resolvable slots as §10.6 `Resolution { kind: First }` through
/// `CELL-CLAIM` + `CELL-FCST` while leaving duplicates, ambiguous dates, other statuses, and
/// pre-witness measurements unresolved (`BD-560` Scope §4).
pub fn match_fia_outcomes(
    reg: &mut FcstRegistry,
    req: &MatchFiaOutcomesRequest<'_>,
    expected: ExpectedHead,
) -> Result<FiaMatchReport, Refusal> {
    let roster_id = req.roster_id;
    let rotation_id = req.rotation_id;
    let outcome_snapshot_id = req.outcome_snapshot_id;
    let witness_at_hi = req.witness_at_hi;
    let estimand = req.estimand;
    let support = req.support;
    // Reject empty/unregistered outcome snapshot with 258.
    let (roster_imp, roster_slots, pin) = load_roster_and_pin(reg, roster_id, rotation_id)?;
    let outcome_imp = find_imported_snapshot(reg, outcome_snapshot_id)?;
    let cas = CasStore::open(reg.base()).map_err(|_| ref218("forecast.fia_due.match.cas"))?;
    let outcome_bytes = outcome_imp.publisher_bytes(&cas, 64 * 1024 * 1024)?;
    let outcomes = decode_fia_outcomes(&outcome_bytes)?;
    let outcome_by_slot: BTreeMap<Digest32, FiaSlotOutcome> =
        outcomes.into_iter().map(|o| (o.slot, o)).collect();

    let outcome_pub_lo = outcome_imp.snapshot.published().lo;
    let mut resolved = Vec::new();
    let mut unresolved_slots = Vec::new();

    // Prepare CELL-CLAIM leaf claims + CELL-FCST Resolution { kind: First } records.
    let mut claim_journal = reg.open_claim_journal()?;
    let claim_head = match claim_journal.head().map_err(map_store_err_to_refusal)? {
        Some(h) => h,
        None => claim_journal.genesis().map_err(map_store_err_to_refusal)?,
    };
    let mut claim_cas = CasStore::open(reg.base()).map_err(|_| ref218("forecast.fia_due.cas"))?;
    let mut claim_records: Vec<LedgerRecord> = Vec::new();
    let mut claim_prev = claim_head.digest();
    let mut claim_seq = claim_head.seq();
    let mut claim_digests: BTreeMap<ClaimId, Digest32> = BTreeMap::new();
    let code_table = fia_plot_status_table();

    for slot_row in &roster_slots {
        let Some(outcome) = outcome_by_slot.get(&slot_row.slot) else {
            unresolved_slots.push(slot_row.slot);
            continue;
        };
        let Some(status) = fia_outcome_is_resolvable(outcome, witness_at_hi, outcome_pub_lo) else {
            unresolved_slots.push(slot_row.slot);
            continue;
        };
        let q = slot_question(roster_imp.snapshot.source(), &pin, slot_row.slot)?;
        let qid = question_id(&q);
        let code_name = if status == 1 { "Forest" } else { "Nonforest" };
        let code = CodeClass::new(
            CodeClassId(FIA_PLOT_STATUS_CLASS.into()),
            CodeId(code_name.into()),
            &code_table,
        )
        .map_err(|_| ref218("forecast.fia_due.status_code"))?;
        let (provenance, spill) =
            ProvenanceNode::from_edges(vec![], outcome_imp.id.0, vec![], vec![])
                .map_err(|_| ref218("forecast.fia_due.provenance"))?
                .into_parts();
        claim_seq += 1;
        let draft = ClaimDraft {
            world: reg.world().clone(),
            subject: SubjectRef(qid.0),
            measurand: estimand.clone(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(21),
                bases: estimand.bases.clone(),
                scale: None,
            },
            support: support.clone(),
            additivity: Additivity::Extensive { by: ExtBy::Count },
            repr: Representation::Category(code),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: ValidityBox::new(vec![]).expect("empty validity box"),
            provenance,
            provenance_spill: spill,
            confidentiality: Label::public(),
            origin: outcome_imp.snapshot.mirror().clone(),
            forecast: None,
            time: TemporalStamp {
                valid: q.target_window(),
                collected: None,
                available: outcome_imp.snapshot.published(),
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: claim_seq,
                    at: reg.ledger_clock(),
                },
                vintage: Some(outcome_imp.snapshot.vintage().clone()),
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        };
        let claim = Claim::new(
            draft,
            &[],
            TransformCap::leaf(outcome_imp.id.0, EvidenceClass::Measured, false),
        )?;
        let claim_bytes = encode_claim_v2(&claim)?;
        let obj = claim_cas
            .put_bytes(&claim_bytes)
            .map_err(|_| ref218("forecast.fia_due.claim_cas_put"))?;
        let lr = LedgerRecord {
            cell: CELL_CLAIM,
            epoch: claim_head.epoch(),
            seq: claim_seq,
            prev: claim_prev,
            body: obj.root,
            cites: Vec::new(),
            kind: RecordKind::ClaimCommit,
            author: Some(claim.origin),
            recorded: claim.time.recorded.at,
        };
        claim_prev = record_digest(&lr).map_err(|_| ref218("forecast.fia_due.claim_dig"))?;
        claim_digests.insert(claim.id, claim_prev);
        claim_records.push(lr);
        resolved.push(Resolution {
            question: qid,
            snapshot: outcome_imp.id,
            outcome: claim.id,
            conditional: None,
            kind: ResolutionKind::First,
        });
    }

    if !claim_records.is_empty() {
        let claim_anchor = claim_journal
            .anchor()
            .map_err(map_store_err_to_refusal)?;
        claim_journal
            .append(claim_head.expected(), &claim_anchor, &claim_records, |_| {
                Ok(())
            })
            .map_err(map_store_err_to_refusal)?;

        let mut fcst_journal = reg.open_fcst_journal()?;
        let fcst_anchor = fcst_journal.anchor().map_err(map_store_err_to_refusal)?;
        let mut fcst_records = Vec::with_capacity(resolved.len());
        let mut prev = expected.digest;
        for (seq, res) in (expected.seq + 1..).zip(resolved.iter()) {
            let bytes = encode_resolution(res)?;
            let obj = claim_cas
                .put_bytes(&bytes)
                .map_err(|_| ref218("forecast.fia_due.res_cas_put"))?;
            let cite = *claim_digests
                .get(&res.outcome)
                .ok_or_else(|| ref218("forecast.fia_due.missing_claim_cite"))?;
            let lr = LedgerRecord {
                cell: CELL_FCST,
                epoch: expected.epoch,
                seq,
                prev,
                body: obj.root,
                cites: vec![cite],
                kind: RecordKind::Resolution,
                author: None,
                recorded: reg.ledger_clock(),
            };
            prev = record_digest(&lr).map_err(|_| ref218("forecast.fia_due.res_dig"))?;
            fcst_records.push(lr);
        }
        fcst_journal
            .append(expected, &fcst_anchor, &fcst_records, |_| Ok(()))
            .map_err(map_store_err_to_refusal)?;
    }

    Ok(FiaMatchReport {
        roster: roster_id,
        outcome_snapshot: outcome_snapshot_id,
        resolved,
        unresolved_slots,
    })
}

/// Attempt to amend an already-registered FIA due forecast refuses `223` (`ForecastAmendmentForbidden`).
pub fn amend_fia_due(
    reg: &mut FcstRegistry,
    target: ForecastId,
    replacement_body: &[u8],
    expected: ExpectedHead,
) -> Result<(), Refusal> {
    let _ = (reg, target, replacement_body, expected);
    Err(ref223("forecast.fia_due.amend_forbidden"))
}

/// Re-export [`CommittedHead`] helper check used in tests to assert zero head drift on refusal.
pub fn current_head(reg: &FcstRegistry) -> Result<CommittedHead, Refusal> {
    reg.open_fcst_journal()?
        .head()
        .map_err(map_store_err_to_refusal)?
        .ok_or_else(|| ref218("forecast.fia_due.no_head"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast_registry::snapshot_import::{
        LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
    };
    use crate::ledger::store::{StorageModel, StoreOptions};
    use crate::witness::{WitnessKeyRow, WitnessKeys, synthetic_keypair};
    use fforest_claim::claim::support::{SpatialSupport, TemporalSupport};
    use fforest_core::data_contract::{
        Cadence, LicenceTier, ResolverSourceSpec, encode_fia_outcomes, encode_fia_roster,
    };
    use fforest_core::ids::{
        InstitutionId, MethodEditionId, PersonId, ReleaseId, RoleId, Sha256, SourceId, Url,
    };
    use fforest_core::refusal::REF_224;
    use fforest_core::sha256::sha256;
    use fforest_core::snapshot::{DocRef, Snapshot};
    use fforest_core::time::{PeriodId, VintageRef};
    use fforest_core::units::{BasisSet, ExactQty, Interval, QuantityKind};
    use fforest_verify::forecast::public_real_world;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest_fia_due_{tag}_{}_{n}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir temp");
        dir
    }

    fn writable_options() -> StoreOptions {
        #[cfg(target_os = "macos")]
        let storage_model = StorageModel::RecordedApfsDarwinAarch64 {
            evidence: Digest32([0xA5; 32]),
        };
        #[cfg(not(target_os = "macos"))]
        let storage_model = StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0xE4; 32]),
        };
        StoreOptions {
            storage_model,
            ..StoreOptions::default()
        }
    }

    fn ts(year: i32, month: u8, day: u8) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(year, month, day).expect("date"), 0).expect("ts")
    }

    fn r(n: i64, d: i64) -> Ratio {
        Ratio::new(n, d).expect("ratio")
    }

    fn mirror_principal() -> Principal {
        Principal::Human {
            person: PersonId::new("mirror-op").expect("person"),
            role: RoleId::new(MIRROR_ROLE).expect("role"),
        }
    }

    fn candidate_spec() -> CandidateSpec {
        let estimand = MeasurandId::new(
            QuantityKind::Count,
            MethodEditionId::new("fia-plot-status-v1").expect("method"),
            BasisSet::new(),
        )
        .expect("measurand");
        CandidateSpec {
            author: Principal::Human {
                person: PersonId::new("growth-modeler").expect("person"),
                role: RoleId::new("forecaster").expect("role"),
            },
            procedure: Digest32([0x41; 32]),
            info_set: InputManifestDigest(Digest32([0x42; 32])),
            estimand,
            resolver: ResolverId::new("usfs.fia.ga.plot_status").expect("resolver"),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId::new("us-ga").expect("region")),
                time: TemporalSupport::Period(PeriodId::year(2025)),
                cluster: None,
            },
            region: RegionId::new("us-ga").expect("region"),
            horizon: Days(365),
            reference_author: Principal::Reference {
                institution: InstitutionId::new("usfs").expect("inst"),
                series: SeriesId::new("fia-half-ref").expect("series"),
            },
            reference_procedure: Digest32([0x40; 32]),
        }
    }

    fn setup_registry(
        tag: &str,
    ) -> (
        PathBuf,
        FcstRegistry,
        SnapshotId,
        SnapshotId,
        Vec<FiaSlot>,
        LocalGitReceiveSubmitter,
    ) {
        let dir = temp_dir(tag);
        let mut reg =
            FcstRegistry::open(&dir, public_real_world(), writable_options()).expect("open reg");
        reg.register_resolver(ResolverSourceSpec {
            source_key: "usfs.fia.ga".into(),
            stream_id: "usfs.fia.ga.plot_status".into(),
            region_domain: "us-ga".into(),
            cluster_unit: "plot".into(),
            unit_basis: "status_code".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (200, 450),
            cadence: Cadence::Annual,
            prior_rho: None,
        })
        .expect("register resolver");

        let seed = [0x31u8; 32];
        let (pub_key, key_id) = synthetic_keypair(&seed);
        let keys = WitnessKeys::from_rows(vec![WitnessKeyRow {
            remote: "origin".into(),
            ed25519_pub: pub_key,
            key_id,
            added_by: mirror_principal(),
        }])
        .expect("witness keys");
        reg.set_witness_config("origin", keys);

        let submitter = LocalGitReceiveSubmitter {
            seed,
            commit_id: "a".repeat(40),
            refname: "refs/heads/main".into(),
            received: ts(2024, 12, 20),
        };
        reg.admit_ledger_clock(
            TimeBounds::new(
                ts(2024, 12, 20),
                ts(2024, 12, 20),
                TimeEvidence {
                    source: TimeSource::Witness,
                    receipt: Some(Digest32([0x88; 32])),
                },
            )
            .expect("tb"),
        )
        .expect("admit clock");

        let source = SourceId::new("usfs.fia.ga").expect("source");
        let vintage = VintageRef {
            source: source.clone(),
            tag: "2024-12-01".into(),
        };
        let pub_bounds = TimeBounds::new(
            ts(2024, 12, 1),
            ts(2024, 12, 1),
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .expect("pub");

        let mut slots = vec![
            FiaSlot {
                slot: Digest32([0x10; 32]),
                statecd: 13,
                prev_invyr: 2020,
                prev_cycle: 10,
                prev_subcycle: 1,
            },
            FiaSlot {
                slot: Digest32([0x20; 32]),
                statecd: 13,
                prev_invyr: 2020,
                prev_cycle: 10,
                prev_subcycle: 1,
            },
            FiaSlot {
                slot: Digest32([0x30; 32]),
                statecd: 13,
                prev_invyr: 2020,
                prev_cycle: 10,
                prev_subcycle: 1,
            },
        ];
        slots.sort();
        let roster_blob = encode_fia_roster(&slots).expect("encode roster");
        let roster_snap = Snapshot::new(
            source.clone(),
            vintage.clone(),
            ReleaseId::new("ga-2024-12-01/roster/2025").expect("rel"),
            pub_bounds,
            sha256(&roster_blob),
            ts(2024, 12, 18),
            Sha256([0x99; 32]),
            mirror_principal(),
        )
        .expect("roster snap");
        let roster_id = roster_snap.id();
        let head = reg.expected_head().expect("head");
        import_snapshot(
            &mut reg,
            &StagedSnapshotBundle {
                snapshot_bytes: roster_snap.p8_bytes(),
                publisher_blob: roster_blob,
                mirror_receipt: None,
            },
            roster_id,
            head,
            &submitter,
        )
        .expect("import roster");

        let pin = FiaRotationPin {
            statecd: 13,
            target_y: 2025,
            prev: (2020, 10, 1),
            target: (11, 1),
            field_day_lo: ts(2025, 1, 1),
            frame: SnapshotId(Digest32([0x05; 32])),
            evidence: vec![DocRef::ReferenceOnly {
                sha256: Sha256([0x33; 32]),
                locator: Url::parse("https://apps.fs.usda.gov/fia/ga-2025.pdf").expect("url"),
                licence: LicenceTier::T1PublicDomain,
            }],
        };
        let pin_blob = pin.p8_bytes();
        let pin_snap = Snapshot::new(
            source,
            vintage,
            ReleaseId::new("ga-2024-12-01/rotation/2025").expect("rel"),
            pub_bounds,
            sha256(&pin_blob),
            ts(2024, 12, 15),
            Sha256([0x99; 32]),
            mirror_principal(),
        )
        .expect("pin snap");
        let pin_id = pin_snap.id();
        let head = reg.expected_head().expect("head");
        import_snapshot(
            &mut reg,
            &StagedSnapshotBundle {
                snapshot_bytes: pin_snap.p8_bytes(),
                publisher_blob: pin_blob,
                mirror_receipt: None,
            },
            pin_id,
            head,
            &submitter,
        )
        .expect("import pin");

        (dir, reg, roster_id, pin_id, slots, submitter)
    }

    fn import_outcomes(
        reg: &mut FcstRegistry,
        submitter: &LocalGitReceiveSubmitter,
        pub_time: ForestTime,
        outcomes: &[FiaSlotOutcome],
    ) -> SnapshotId {
        let mut sorted = outcomes.to_vec();
        sorted.sort();
        let blob = encode_fia_outcomes(&sorted).expect("encode outcomes");
        let source = SourceId::new("usfs.fia.ga").expect("source");
        let vintage = VintageRef {
            source: source.clone(),
            tag: "2026-02-01".into(),
        };
        let pub_bounds = TimeBounds::new(
            pub_time,
            pub_time,
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .expect("pub");
        let snap = Snapshot::new(
            source,
            vintage,
            ReleaseId::new("ga-2026-02-01/outcome/2025").expect("rel"),
            pub_bounds,
            sha256(&blob),
            pub_time,
            Sha256([0x99; 32]),
            mirror_principal(),
        )
        .expect("outcome snap");
        let id = snap.id();
        let head = reg.expected_head().expect("head");
        import_snapshot(
            reg,
            &StagedSnapshotBundle {
                snapshot_bytes: snap.p8_bytes(),
                publisher_blob: blob,
                mirror_receipt: None,
            },
            id,
            head,
            submitter,
        )
        .expect("import outcomes");
        id
    }

    #[test]
    fn register_candidate_and_reference() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("cand_ref");
        let cand = candidate_spec();
        let slots_p: Vec<(Digest32, Ratio)> = slots
            .iter()
            .enumerate()
            .map(|(i, s)| (s.slot, r(3 + i as i64, 10)))
            .collect();
        let head = reg.expected_head().expect("head");
        let receipt = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &slots_p,
            head,
        )
        .expect("register");
        assert_eq!(receipt.roster, roster_id);
        assert_eq!(receipt.roster_rows, 3);
        assert_eq!(receipt.candidates, 3);
        assert_eq!(receipt.references, 3);
        assert!(receipt.refused.is_empty());

        // Inspect committed ForecastRecords: all Strict, Brier(Constant(3/4), Equal), p=1/2 ref.
        let idx = reg.build_index().expect("index");
        let regs = idx.query(|st| st.get(&CELL_FCST).map(|s| s.registrations.clone()).unwrap_or_default()).value;
        assert_eq!(regs.len(), 6);
        let mut refs = 0;
        let mut cands = 0;
        for entry in &regs {
            assert_eq!(entry.record.rule, RegistrationRule::Strict);
            assert_eq!(entry.record.scoring, fia_brier_rule());
            assert_eq!(entry.record.vintage, OutcomeVintageRule::FirstPublicationHashed);
            assert_eq!(entry.record.world, public_real_world());
            if matches!(entry.record.author, Principal::Reference { .. }) {
                assert_eq!(
                    entry.record.dist,
                    Representation::Closed(DistSpec::Bernoulli { p: r(1, 2) })
                );
                refs += 1;
            } else {
                assert_eq!(entry.record.baselines.len(), 1);
                cands += 1;
            }
        }
        assert_eq!(refs, 3);
        assert_eq!(cands, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn register_late_witness_222() {
        let (dir, mut reg, roster_id, pin_id, slots, mut submitter) = setup_registry("late_222");
        // at.hi == field_day_lo (2025-01-01) is LATE!
        submitter.received = ts(2025, 1, 1);
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let err = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &[(slots[0].slot, r(7, 10))],
            head,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_222);
        assert_eq!(err.exit().0, 3);
        assert_eq!(reg.expected_head().unwrap(), head);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn register_publication_bound_222() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("pub_222");
        // Witness is 2024-12-20 (< field_day_lo 2025-01-01), but known_publication_lo is 2024-12-19!
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let err = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: Some(ts(2024, 12, 19)),
                witness: Some(&submitter),
            },
            &[(slots[0].slot, r(7, 10))],
            head,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_222);
        assert_eq!(err.exit().0, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn register_unwitnessed_225() {
        let (dir, mut reg, roster_id, pin_id, slots, _) = setup_registry("unwitnessed_225");
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let err = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: None,
            },
            &[(slots[0].slot, r(7, 10))],
            head,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_225);
        assert_eq!(err.exit().0, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn register_missing_reference_224() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("missing_ref_224");
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let err = register_fia_due_laws(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &[(
                slots[0].slot,
                Representation::Closed(DistSpec::Bernoulli { p: r(7, 10) }),
            )],
            false,
            head,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_224);
        assert_eq!(err.exit().0, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn register_amend_223() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("amend_223");
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let _ = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &[(slots[0].slot, r(7, 10))],
            head,
        )
        .expect("register");
        let head2 = reg.expected_head().expect("head2");
        let err = amend_fia_due(&mut reg, ForecastId(Digest32([0x55; 32])), b"{}", head2)
            .unwrap_err();
        assert_eq!(err.code(), REF_223);
        assert_eq!(err.exit().0, 6);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn register_idempotent() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("idempotent");
        let cand = candidate_spec();
        let slots_p = vec![(slots[0].slot, r(7, 10)), (slots[1].slot, r(6, 10))];
        let head1 = reg.expected_head().expect("head1");
        let r1 = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &slots_p,
            head1,
        )
        .expect("first register");
        let head2 = reg.expected_head().expect("head2");
        let r2 = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &slots_p,
            head2,
        )
        .expect("idempotent repeat");
        assert_eq!(r1, r2);
        assert_eq!(reg.expected_head().expect("head3"), head2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn register_bare_number_239() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("bare_239");
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        // Supplying a non-Bernoulli / bare point representation refuses 239 (exit 3).
        let bare = Representation::Closed(DistSpec::Dirac {
            at: ExactQty::new(7, 1, MeasUnit(21)),
            basis: Digest32([0x99; 32]),
        });
        let err = register_fia_due_laws(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &[(slots[0].slot, bare)],
            true,
            head,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_239);
        assert_eq!(err.exit().0, 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn receipt_counts_only() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("receipt_keys");
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let receipt = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &[(slots[0].slot, r(7, 10))],
            head,
        )
        .expect("register");
        let bytes = receipt.p8_bytes().expect("p8");
        let text = std::str::from_utf8(&bytes).unwrap();
        let val = canonical::decode(&bytes).expect("decode");
        let keys: Vec<&str> = val
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, _)| k.as_str())
            .collect();
        assert_eq!(
            keys,
            vec![
                "candidates",
                "references",
                "refused",
                "roster",
                "roster_rows",
                "witness"
            ]
        );
        // No slot digest and no per-slot probability leaks into the receipt.
        assert!(!text.contains(&slots[0].slot.to_hex()));
        assert!(!text.contains("7/10"));
        assert_eq!(FiaDueReceipt::from_p8(&bytes).unwrap(), receipt);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn question_fields_per_slot() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("q_fields");
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let _ = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &[(slots[0].slot, r(8, 10))],
            head,
        )
        .expect("register");

        let source = SourceId::new("usfs.fia.ga").expect("source");
        let pin = FiaRotationPin {
            statecd: 13,
            target_y: 2025,
            prev: (2020, 10, 1),
            target: (11, 1),
            field_day_lo: ts(2025, 1, 1),
            frame: SnapshotId(Digest32([0x05; 32])),
            evidence: vec![],
        };
        let q = slot_question(&source, &pin, slots[0].slot).expect("slot question");
        assert_eq!(q.source, source);
        assert_eq!(q.series.as_str(), format!("fia.slot.{}", slots[0].slot.to_hex()));
        assert_eq!(
            q.target,
            TimeInterval::new(ts(2025, 1, 1), ts(2026, 1, 1)).unwrap()
        );
        let idx = reg.build_index().expect("index");
        let regs = idx
            .query(|st| st.get(&CELL_FCST).map(|s| s.registrations.clone()).unwrap_or_default())
            .value;
        assert_eq!(regs.len(), 2);
        for entry in &regs {
            assert_eq!(entry.record.question, question_id(&q));
            assert_eq!(
                entry.record.window,
                Interval::new(q.target.start(), q.target.end()).expect("window")
            );
            assert_eq!(entry.record.lane.as_str(), "13.fia.plot_status");
        }
        assert!(regs.iter().any(|e| matches!(e.record.author, Principal::Reference { .. })));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn slot_outside_roster_110() {
        let (dir, mut reg, roster_id, pin_id, _, submitter) = setup_registry("outside_110");
        let cand = candidate_spec();
        let head = reg.expected_head().expect("head");
        let err = register_fia_due(
            &mut reg,
            &RegisterFiaDueRequest {
                roster: roster_id,
                rotation: pin_id,
                candidate: &cand,
                known_publication_lo: None,
                witness: Some(&submitter),
            },
            &[(Digest32([0xee; 32]), r(7, 10))],
            head,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_110);
        assert_eq!(err.exit().0, 2);
        assert!(
            err.fix_hint().contains(&roster_id.0.to_hex()),
            "fix_hint must name roster SnapshotId: {}",
            err.fix_hint()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn match_unique_status_resolves() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("match_ok");
        let cand = candidate_spec();
        let outcome_id = import_outcomes(
            &mut reg,
            &submitter,
            ts(2026, 2, 1),
            &[
                FiaSlotOutcome {
                    slot: slots[0].slot,
                    status: Some(1),
                    measured: Some(ts(2025, 5, 10)),
                    ambiguous: false,
                    duplicate: false,
                },
                FiaSlotOutcome {
                    slot: slots[1].slot,
                    status: Some(2),
                    measured: Some(ts(2025, 6, 10)),
                    ambiguous: false,
                    duplicate: false,
                },
            ],
        );
        let head = reg.expected_head().expect("head");
        let report = match_fia_outcomes(
            &mut reg,
            &MatchFiaOutcomesRequest {
                roster_id,
                rotation_id: pin_id,
                outcome_snapshot_id: outcome_id,
                witness_at_hi: ts(2024, 12, 20),
                estimand: &cand.estimand,
                support: &cand.support,
            },
            head,
        )
        .expect("match");
        assert_eq!(report.resolved.len(), 2);
        assert!(report.resolved.iter().all(|r| r.kind == ResolutionKind::First));
        assert_eq!(report.unresolved_slots, vec![slots[2].slot]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn match_duplicate_unresolved() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("match_dup");
        let cand = candidate_spec();
        let outcome_id = import_outcomes(
            &mut reg,
            &submitter,
            ts(2026, 2, 1),
            &[FiaSlotOutcome {
                slot: slots[0].slot,
                status: Some(1),
                measured: Some(ts(2025, 5, 10)),
                ambiguous: false,
                duplicate: true,
            }],
        );
        let head = reg.expected_head().expect("head");
        let report = match_fia_outcomes(
            &mut reg,
            &MatchFiaOutcomesRequest {
                roster_id,
                rotation_id: pin_id,
                outcome_snapshot_id: outcome_id,
                witness_at_hi: ts(2024, 12, 20),
                estimand: &cand.estimand,
                support: &cand.support,
            },
            head,
        )
        .expect("match");
        assert!(report.resolved.is_empty());
        assert_eq!(report.unresolved_slots.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn match_other_status_unresolved() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("match_status3");
        let cand = candidate_spec();
        let outcome_id = import_outcomes(
            &mut reg,
            &submitter,
            ts(2026, 2, 1),
            &[FiaSlotOutcome {
                slot: slots[0].slot,
                status: Some(3),
                measured: Some(ts(2025, 5, 10)),
                ambiguous: false,
                duplicate: false,
            }],
        );
        let head = reg.expected_head().expect("head");
        let report = match_fia_outcomes(
            &mut reg,
            &MatchFiaOutcomesRequest {
                roster_id,
                rotation_id: pin_id,
                outcome_snapshot_id: outcome_id,
                witness_at_hi: ts(2024, 12, 20),
                estimand: &cand.estimand,
                support: &cand.support,
            },
            head,
        )
        .expect("match");
        assert!(report.resolved.is_empty());
        assert_eq!(report.unresolved_slots.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn match_ambiguous_date_unresolved() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("match_ambig");
        let cand = candidate_spec();
        let outcome_id = import_outcomes(
            &mut reg,
            &submitter,
            ts(2026, 2, 1),
            &[FiaSlotOutcome {
                slot: slots[0].slot,
                status: Some(1),
                measured: None,
                ambiguous: true,
                duplicate: false,
            }],
        );
        let head = reg.expected_head().expect("head");
        let report = match_fia_outcomes(
            &mut reg,
            &MatchFiaOutcomesRequest {
                roster_id,
                rotation_id: pin_id,
                outcome_snapshot_id: outcome_id,
                witness_at_hi: ts(2024, 12, 20),
                estimand: &cand.estimand,
                support: &cand.support,
            },
            head,
        )
        .expect("match");
        assert!(report.resolved.is_empty());
        assert_eq!(report.unresolved_slots.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn match_measurement_before_witness_unresolved() {
        let (dir, mut reg, roster_id, pin_id, slots, submitter) = setup_registry("match_early");
        let cand = candidate_spec();
        let outcome_id = import_outcomes(
            &mut reg,
            &submitter,
            ts(2026, 2, 1),
            &[FiaSlotOutcome {
                slot: slots[0].slot,
                status: Some(1),
                measured: Some(ts(2024, 12, 19)),
                ambiguous: false,
                duplicate: false,
            }],
        );
        let head = reg.expected_head().expect("head");
        let report = match_fia_outcomes(
            &mut reg,
            &MatchFiaOutcomesRequest {
                roster_id,
                rotation_id: pin_id,
                outcome_snapshot_id: outcome_id,
                witness_at_hi: ts(2024, 12, 20),
                estimand: &cand.estimand,
                support: &cand.support,
            },
            head,
        )
        .expect("match");
        assert!(report.resolved.is_empty());
        assert_eq!(report.unresolved_slots.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
