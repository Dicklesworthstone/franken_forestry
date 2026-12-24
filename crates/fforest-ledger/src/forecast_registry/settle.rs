//! §10.6 S1 cohort settlement over `CELL-FCST` (`BD-285`, `B3D-WP-08-01`, `B3D-WP-08-24`,
//! `B3D-WP-08-29`, `B3D-WP-08-34`, `B3D-WP-08-39`, `B3D-WP-08-44`, `B3D-WP-08-52`,
//! `B3D-WP-08-53`, `B3D-WP-08-54`).
//!
//! Stores zero persisted S1-only types: every committed settlement body is a canonical K4
//! `FMT-SETTLE-2` [`SettlementReceipt`] (`RecordKind::Settlement`) committed atomically with
//! its K4 `FMT-RANKAUDIT-1` [`RankAudit`] records (`RecordKind::Settlement`) in one
//! `CellJournal::append` batch under `writer.lock` and `ExpectedHead` fencing (`238`).
//!
//! Idempotency key: `(study, lane, segment, ordinal)`.
//! - Identical replay returns the committed receipt digest without appending.
//! - Changed evidence (receipt bytes OR rank audits) refuses `FFOREST-REF-219` (exit 8).
//! - Out-of-order ordinals refuse `FFOREST-REF-110` (exit 2).
//! - Monitor state is never persisted; [`refold_epoch`] refolds every committed unit of the
//!   epoch and refuses `FFOREST-REF-219` on any mismatch (`B3D-WP-08-24`).

use super::{FcstRegistry, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{CELL_FCST, Digest32, LaneId, Principal, StudyId};
use fforest_core::refusal::{REF_110, REF_218, REF_219, REF_229, Refusal};
use fforest_verify::forecast::settle::{
    DecodedSettlement, MonitorSet, PriorRaceX, SettlementReceipt, SlotInput, StudyView, decode,
    encode_v2, receipt_digest, settle_unit,
};
use fforest_verify::forecast::{ForecasterIdentity, SegmentKey, execution_manifest_digest};
use fforest_verify::monitors::drift::RankAudit;
use std::collections::{BTreeMap, BTreeSet};

/// BLAKE3 derive_key context for `forecast score --dry-run` / `--confirm` digests (`B3D-WP-08-54`).
pub const FORMAT_SCORE_PLAN: &str = "FMT-SETTLE-2/score-plan";

fn r110(loc: &str) -> Refusal {
    Refusal::at(REF_110, loc).expect("owned refusal 110")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r219(loc: &str) -> Refusal {
    Refusal::at(REF_219, loc).expect("owned refusal 219")
}

fn r229(loc: &str) -> Refusal {
    Refusal::at(REF_229, loc).expect("owned refusal 229")
}

/// Logical settlement key `(study, lane, segment_digest, ordinal)` (`BD-285` Scope item 8).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SettlementKey {
    pub study: StudyId,
    pub lane: LaneId,
    pub segment: SegmentKey,
    pub ordinal: u32,
}

/// One committed `FMT-SETTLE-2` settlement record read back from `CELL-FCST`.
#[derive(Clone, Debug, PartialEq)]
pub struct CommittedSettlement {
    pub seq: u64,
    pub record_digest: Digest32,
    pub receipt_digest: Digest32,
    pub receipt: SettlementReceipt,
    pub raw_bytes: Vec<u8>,
    pub rank_audits: Vec<(Digest32, RankAudit)>,
}

/// Per-batch execution manifest binding checked before scoring (`B3D-WP-08-39`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutionManifestCheck<'a> {
    pub forecaster: &'a ForecasterIdentity,
    /// Canonical P-8 `{forecaster, info_set, session}` bytes for the batch.
    pub manifest_p8: &'a [u8],
    /// Admitted execution manifest digests authorized by `forecaster.pooling_rule()`.
    pub admitted_manifests: &'a BTreeSet<Digest32>,
}

/// Verify a batch execution manifest under `FMT-FORECASTER-1/execution` against the
/// registered `ForecasterIdentity`'s pooling rule (`B3D-WP-08-39`), refusing `229` (exit 3)
/// on any non-admitted execution or procedure mismatch.
pub fn verify_execution_manifest(
    segment: &SegmentKey,
    check: &ExecutionManifestCheck<'_>,
) -> Result<Digest32, Refusal> {
    if segment.procedure != check.forecaster.id() {
        return Err(r229("forecast.settle.procedure_id_mismatch"));
    }
    let dig = execution_manifest_digest(check.manifest_p8)
        .map_err(|_| r218("forecast.settle.noncanonical_manifest"))?;
    if !check.admitted_manifests.contains(&dig) {
        return Err(r229("forecast.settle.unadmitted_execution_manifest"));
    }
    Ok(dig)
}

/// Read all committed v2 `FMT-SETTLE-2` settlements and their co-committed `FMT-RANKAUDIT-1`
/// audits from `CELL-FCST` in ledger sequence order.
pub fn list_settlements(reg: &FcstRegistry) -> Result<Vec<CommittedSettlement>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.settle.cas_open"))?;

    let mut receipts: Vec<CommittedSettlement> = Vec::new();
    let mut audits_by_settlement: BTreeMap<Digest32, Vec<(Digest32, RankAudit)>> = BTreeMap::new();

    for rec in &records {
        if rec.kind != RecordKind::Settlement {
            continue;
        }
        let raw = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| r218("forecast.settle.cas_get"))?;
        if let Ok(audit) = RankAudit::from_p8(&raw) {
            let adig = audit
                .digest()
                .map_err(|_| r218("forecast.settle.audit_digest"))?;
            audits_by_settlement
                .entry(audit.settlement)
                .or_default()
                .push((adig, audit));
            continue;
        }
        match decode(&raw)? {
            DecodedSettlement::V2(receipt) => {
                let rdig = receipt_digest(&receipt)?;
                let ldig = record_digest(rec).map_err(|_| r218("forecast.settle.rec_digest"))?;
                receipts.push(CommittedSettlement {
                    seq: rec.seq,
                    record_digest: ldig,
                    receipt_digest: rdig,
                    receipt,
                    raw_bytes: raw,
                    rank_audits: Vec::new(),
                });
            }
            DecodedSettlement::V1(_) => {
                // Legacy v1 receipts remain readable through `decode` but are never pooled into v2.
            }
        }
    }

    for item in &mut receipts {
        if let Some(auds) = audits_by_settlement.remove(&item.receipt_digest) {
            item.rank_audits = auds;
        }
    }
    Ok(receipts)
}

/// Filter committed v2 settlements for one `(study, lane, segment)` ordered by ordinal.
pub fn settlements_for_segment(
    reg: &FcstRegistry,
    study: StudyId,
    lane: &LaneId,
    segment: &SegmentKey,
) -> Result<Vec<CommittedSettlement>, Refusal> {
    let mut out: Vec<CommittedSettlement> = list_settlements(reg)?
        .into_iter()
        .filter(|s| {
            s.receipt.study == study && &s.receipt.lane == lane && &s.receipt.segment == segment
        })
        .collect();
    out.sort_by_key(|s| s.receipt.unit.ordinal);
    Ok(out)
}

/// Commit one `FMT-SETTLE-2` [`SettlementReceipt`] and its co-committed BD-650 [`RankAudit`]
/// records atomically to `CELL-FCST` (`BD-285` Scope item 8).
///
/// Enforces:
/// - Optional `manifest` pooling-rule check (`229`, exit 3; `B3D-WP-08-39`).
/// - Every `RankAudit.settlement` equals `receipt_digest(receipt)` (`218`).
/// - Exact idempotency on `(study, lane, segment, ordinal)`:
///   - identical receipt bytes AND identical rank-audit digests -> returns committed digest, appends 0 records;
///   - any changed receipt byte or rank audit -> refuses `FFOREST-REF-219` (exit 8), appends 0 records.
/// - Sequential ordinals (`ordinal == 0` or `ordinal - 1` already committed), else `110` (exit 2).
/// - Stale `expected` head -> `FFOREST-REF-238` (exit 6).
pub fn commit_settlement(
    reg: &mut FcstRegistry,
    receipt: &SettlementReceipt,
    audits: &[RankAudit],
    manifest: Option<&ExecutionManifestCheck<'_>>,
    caller: Option<Principal>,
    expected: ExpectedHead,
) -> Result<Digest32, Refusal> {
    if let Some(m) = manifest {
        let _ = verify_execution_manifest(&receipt.segment, m)?;
    }

    let raw_bytes = encode_v2(receipt)?;
    let rdig = receipt_digest(receipt)?;

    let mut audit_blobs: Vec<(Digest32, Vec<u8>)> = Vec::with_capacity(audits.len());
    for audit in audits {
        if audit.settlement != rdig {
            return Err(r218("forecast.settle.audit_settlement_mismatch"));
        }
        if audit.ordinal != receipt.unit.ordinal {
            return Err(r218("forecast.settle.audit_ordinal_mismatch"));
        }
        let abytes = audit
            .p8_bytes()
            .map_err(|_| r218("forecast.settle.audit_encode"))?;
        let adig = audit
            .digest()
            .map_err(|_| r218("forecast.settle.audit_digest"))?;
        audit_blobs.push((adig, abytes));
    }

    // Check existing committed settlements for this (study, lane, segment).
    let existing = settlements_for_segment(reg, receipt.study, &receipt.lane, &receipt.segment)?;
    if let Some(prev) = existing
        .iter()
        .find(|s| s.receipt.unit.ordinal == receipt.unit.ordinal)
    {
        let prev_aud_digs: Vec<Digest32> = prev.rank_audits.iter().map(|(d, _)| *d).collect();
        let new_aud_digs: Vec<Digest32> = audit_blobs.iter().map(|(d, _)| *d).collect();
        if prev.raw_bytes == raw_bytes && prev_aud_digs == new_aud_digs {
            return Ok(rdig);
        }
        return Err(r219("forecast.settle.divergent_replay"));
    }

    // Enforce dense sequential ordinals: ordinal N requires 0..N-1 committed.
    let expected_ordinal = existing.len() as u32;
    if receipt.unit.ordinal != expected_ordinal {
        return Err(r110("forecast.settle.ordinal_out_of_order"));
    }

    // Stage CAS objects and commit [SettlementReceipt, RankAudit...] in one atomic batch.
    let mut cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.settle.cas_open"))?;
    let receipt_root = cas
        .put_bytes(&raw_bytes)
        .map_err(|_| r218("forecast.settle.cas_put_receipt"))?
        .root;

    let mut batch: Vec<LedgerRecord> = Vec::with_capacity(1 + audit_blobs.len());
    let rec0 = LedgerRecord {
        cell: CELL_FCST,
        epoch: expected.epoch,
        seq: expected.seq + 1,
        prev: expected.digest,
        body: receipt_root,
        cites: Vec::new(),
        kind: RecordKind::Settlement,
        author: caller.clone(),
        recorded: reg.ledger_clock(),
    };
    let rec0_dig = record_digest(&rec0).map_err(|_| r218("forecast.settle.rec0_dig"))?;
    let mut prev_dig = rec0_dig;
    batch.push(rec0);

    for (next_seq, (_, abytes)) in (expected.seq + 2..).zip(audit_blobs) {
        let aroot = cas
            .put_bytes(&abytes)
            .map_err(|_| r218("forecast.settle.cas_put_audit"))?
            .root;
        let arec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq: next_seq,
            prev: prev_dig,
            body: aroot,
            cites: Vec::new(),
            kind: RecordKind::Settlement,
            author: caller.clone(),
            recorded: reg.ledger_clock(),
        };
        prev_dig = record_digest(&arec).map_err(|_| r218("forecast.settle.audit_rec_dig"))?;
        batch.push(arec);
    }

    let mut journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    journal
        .append(expected, &anchor, &batch, |_| Ok(()))
        .map_err(map_store_err_to_refusal)?;

    Ok(rdig)
}

/// Refold every committed settlement of `epoch` in ordinal order starting from fresh wealth 1
/// (`initial_monitors`), verifying that EVERY refolded monitor `log_e` agrees with the committed
/// `SettlementReceipt.monitors` entry (`B3D-WP-08-24`).
///
/// Any mismatch refuses `FFOREST-REF-219 ReplayDivergence` (exit 8). A BD-276 rearm opens a new
/// `epoch`, which folds from fresh wealth 1 on later units (units belonging to earlier epochs
/// are skipped).
pub fn refold_epoch(
    reg: &FcstRegistry,
    def: &StudyView,
    epoch: u32,
    mut initial_monitors: MonitorSet,
    unit_slots: &BTreeMap<u32, Vec<SlotInput>>,
) -> Result<MonitorSet, Refusal> {
    let study_id = def.record.id()?;
    let committed = settlements_for_segment(reg, study_id, &def.record.lane, &def.segment)?;
    let mut prior_xs: Vec<PriorRaceX> = Vec::new();

    for item in committed {
        // Select only units whose committed monitor keys belong to `epoch` (rearm starts fresh).
        let belongs_to_epoch = item
            .receipt
            .monitors
            .iter()
            .any(|(mk, _)| mk.epoch == epoch);
        if !belongs_to_epoch {
            continue;
        }
        let slots = unit_slots
            .get(&item.receipt.unit.ordinal)
            .ok_or_else(|| r219("forecast.settle.refold_missing_unit_inputs"))?;
        let replayed = settle_unit(
            def,
            &item.receipt.unit,
            slots,
            &mut initial_monitors,
            &prior_xs,
        )?;
        // Verify every monitor entry for this epoch matches the committed receipt.
        for (mk, expected_log_e) in &item.receipt.monitors {
            if mk.epoch != epoch {
                continue;
            }
            let Some((_, got_log_e)) = replayed.monitors.iter().find(|(k, _)| k == mk) else {
                return Err(r219("forecast.settle.refold_missing_monitor_key"));
            };
            if (got_log_e - expected_log_e).abs() > 1.0e-12 {
                return Err(r219("forecast.settle.refold_monitor_mismatch"));
            }
        }
        prior_xs.push(PriorRaceX(replayed.x));
    }

    Ok(initial_monitors)
}

/// Execution mode for the M1 `forecast score --lane <l>` leaf (`BD-285` Scope item 9).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScoreMode {
    DryRun,
    Confirm(Digest32),
}

/// Compute the deterministic confirmation digest over the closed unit, roster, snapshots,
/// receipt digest, and scored head (`§10.9`, `B3D-WP-08-54`).
pub fn score_plan_digest(
    lane: &LaneId,
    receipt: &SettlementReceipt,
    audits: &[RankAudit],
    scored_head: &ExpectedHead,
) -> Result<Digest32, Refusal> {
    let rdig = receipt_digest(receipt)?;
    let mut adigs = Vec::with_capacity(audits.len());
    for a in audits {
        adigs.push(
            a.digest()
                .map_err(|_| r218("forecast.score.plan_audit_dig"))?,
        );
    }
    let val = obj([
        ("audits", Value::Array(adigs.into_iter().map(|d| d.to_value()).collect())),
        ("head_digest", scored_head.digest.to_value()),
        ("head_epoch", scored_head.epoch.to_value()),
        ("head_seq", scored_head.seq.to_value()),
        ("lane", lane.to_value()),
        ("receipt_digest", rdig.to_value()),
        ("roster", receipt.roster.to_value()),
        ("unit", receipt.unit.to_value()),
    ]);
    let bytes = canonical::encode(&val).map_err(|_| r218("forecast.score.plan_encode"))?;
    Ok(Digest32::derive(FORMAT_SCORE_PLAN, &bytes))
}

/// Request parameters for M1 [`score_lane`] (`BD-285` Scope item 9).
#[derive(Clone, Debug)]
pub struct ScoreLaneRequest<'a> {
    pub lane: &'a LaneId,
    pub receipt: &'a SettlementReceipt,
    pub audits: &'a [RankAudit],
    pub manifest: Option<&'a ExecutionManifestCheck<'a>>,
    pub mode: ScoreMode,
    pub caller: &'a Principal,
    pub wording_by_slot: &'a BTreeMap<fforest_core::ids::ForecastId, &'static str>,
}

/// Execute M1 `forecast score --lane <l>` in `DryRun` or `Confirm(digest)` mode returning
/// canonical P-8 JSON bytes (`BD-285` Scope item 9, `B3D-WP-08-54`, `B3D-WP-08-58`).
///
/// Any principal (Human or Agent) may invoke `score_lane` because its inputs are mirrored
/// snapshots and committed receipts only.
pub fn score_lane(
    reg: &mut FcstRegistry,
    req: &ScoreLaneRequest<'_>,
) -> Result<Vec<u8>, Refusal> {
    let lane = req.lane;
    let receipt = req.receipt;
    let audits = req.audits;
    let manifest = req.manifest;
    let mode = req.mode;
    let caller = req.caller;
    let wording_by_slot = req.wording_by_slot;
    if &receipt.lane != lane {
        return Err(r110("forecast.score.lane_mismatch"));
    }
    if let Some(m) = manifest {
        let _ = verify_execution_manifest(&receipt.segment, m)?;
    }
    let head = reg.expected_head()?;
    let plan_digest = score_plan_digest(lane, receipt, audits, &head)?;
    let rdig = receipt_digest(receipt)?;

    let wording_arr = Value::Array(
        receipt
            .slots
            .iter()
            .map(|(fid, _)| {
                let cls = wording_by_slot.get(fid).copied().unwrap_or("foresight");
                obj([
                    ("forecast", fid.to_value()),
                    ("wording_class", Value::str(cls)),
                ])
            })
            .collect(),
    );

    match mode {
        ScoreMode::DryRun => {
            let out = obj([
                ("committed", Value::Bool(false)),
                ("confirm_digest", plan_digest.to_value()),
                ("d_mean", receipt.d_mean.to_value()),
                ("head_seq", head.seq.to_value()),
                ("lane", lane.to_value()),
                ("mode", Value::str("dry_run")),
                ("ordinal", receipt.unit.ordinal.to_value()),
                ("receipt_digest", rdig.to_value()),
                ("roster", receipt.roster.to_value()),
                ("slot_wordings", wording_arr),
                ("study", receipt.study.to_value()),
                ("x", receipt.x.to_value()),
            ]);
            canonical::encode(&out).map_err(|_| r218("forecast.score.dry_run_encode"))
        }
        ScoreMode::Confirm(supplied) => {
            if supplied != plan_digest {
                return Err(r218("forecast.score.confirm_digest_mismatch"));
            }
            let committed_dig =
                commit_settlement(reg, receipt, audits, manifest, Some(caller.clone()), head)?;
            let new_head = reg.expected_head()?;
            let out = obj([
                ("committed", Value::Bool(true)),
                ("confirm_digest", plan_digest.to_value()),
                ("d_mean", receipt.d_mean.to_value()),
                ("head_seq", new_head.seq.to_value()),
                ("lane", lane.to_value()),
                ("mode", Value::str("confirm")),
                ("ordinal", receipt.unit.ordinal.to_value()),
                ("receipt_digest", committed_dig.to_value()),
                ("roster", receipt.roster.to_value()),
                ("slot_wordings", wording_arr),
                ("study", receipt.study.to_value()),
                ("x", receipt.x.to_value()),
            ]);
            canonical::encode(&out).map_err(|_| r218("forecast.score.confirm_encode"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::store::{StorageModel, StoreOptions};
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule};
    use fforest_core::ids::{
        ClaimId, FamilyDigest, ForecastId, HostId, MethodEditionId, PersonId, QuestionId, RegionId,
        ResolverId, RoleId, SessionId, Sha256, SnapshotId, TruthCommitment, Url, WorldId,
        WorldKind,
    };
    use fforest_core::refusal::REF_238;
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::{Days, ForestTime};
    use fforest_core::units::{BasisSet, FamilyKind, Interval, MeasurandId, QuantityKind, Ratio};
    use fforest_verify::forecast::investigation::MonitorKey;
    use fforest_verify::forecast::settle::{SlotState, rank_audit_monitor, roster_digest};
    use fforest_verify::forecast::{
        CorrectionTag, StudyPurpose, StudyRecord, TestRegime, UpdateDesign,
    };
    use fforest_verify::monitors::forestry::{
        MonitorKind, NullBasis, NullContract, PairwiseRace, ProofAdmission,
    };
    use fforest_verify::monitors::seqpit::UpdateUnit;
    use fforest_verify::scores::{LossSpan, RaceEstimand, ScoringRule, SlotWeights, Span};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/wp08-tests")
            .join(format!("ff-settle-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn writable_opts() -> StoreOptions {
        let evidence = Digest32::derive("BD-285/test/storage", b"ext4-or-apfs");
        let storage_model = if cfg!(target_os = "macos") {
            StorageModel::RecordedApfsDarwinAarch64 { evidence }
        } else {
            StorageModel::RecordedExt4LinuxX86_64 { evidence }
        };
        StoreOptions {
            storage_model,
            ..StoreOptions::default()
        }
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([0x85; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x86; 32])),
                Digest32([0x87; 32]),
                Vec::new(),
                HostId::new("settle-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn human() -> Principal {
        Principal::Human {
            person: PersonId::new("alice").unwrap(),
            role: RoleId::new("forecaster").unwrap(),
        }
    }

    fn agent() -> Principal {
        Principal::Agent {
            program: "scorer".into(),
            model: "m1".into(),
            version: "1".into(),
            session: SessionId::new("sess-285").unwrap(),
        }
    }

    fn ts_days(d: i64) -> ForestTime {
        ForestTime::from_micros(d * 86_400_000_000)
    }

    fn sample_forecaster() -> ForecasterIdentity {
        ForecasterIdentity::new(
            Digest32([1; 32]),
            Digest32([2; 32]),
            Digest32([3; 32]),
            Digest32([4; 32]),
            Digest32([5; 32]),
            Digest32([6; 32]),
        )
    }

    fn sample_seg(f: &ForecasterIdentity) -> SegmentKey {
        SegmentKey::for_forecaster(
            FamilyKind::World,
            MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            LaneId::new("auction.wa_dnr").unwrap(),
            RegionId::new("us-pnw").unwrap(),
            Days(90),
            f,
            CorrectionTag::Raw,
        )
    }

    fn sample_study_view(f: &ForecasterIdentity) -> StudyView {
        let seg = sample_seg(f);
        let study = StudyRecord {
            version: 1,
            lane: seg.lane.clone(),
            calendar: vec![ts_days(90), ts_days(180)],
            roster: vec![
                (ts_days(90), QuestionId(Digest32([1; 32]))),
                (ts_days(180), QuestionId(Digest32([2; 32]))),
            ],
            design: UpdateDesign::QuarterMerge,
            estimand: seg.estimand.clone(),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(seg.region.clone()),
                time: TemporalSupport::Span(Interval::new(ts_days(0), ts_days(365)).unwrap()),
                cluster: None,
            },
            family: FamilyKind::World,
            region: seg.region.clone(),
            horizon: Days(90),
            resolver: ResolverId::new("wa-dnr-v1").unwrap(),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring: ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            },
            domain: None,
            regime: TestRegime::AnytimeValid,
            clusters: vec![("c1".into(), 2)],
            hindcast_weight: Ratio::new(1, 2).unwrap(),
            tolerances: vec![],
            power: None,
            purpose: StudyPurpose::Calibration,
        };
        StudyView {
            record: study,
            record_digest: Digest32([0x90; 32]),
            segment: seg,
            slots: vec![],
            null: Digest32([0x91; 32]),
            null_basis: NullBasis::ConditionalMoments,
            width: None,
        }
    }

    fn fresh_monitors(seg: &SegmentKey, epoch: u32) -> MonitorSet {
        let c = NullContract {
            monitor: MonitorKind::Race,
            basis: NullBasis::ConditionalMoments,
            order_and_scope: Digest32([0x10; 32]),
            filtration: Digest32([0x11; 32]),
            predictable_bets: Digest32([0x12; 32]),
            moment_or_exchangeability: Digest32([0x13; 32]),
            missingness: Digest32([0x14; 32]),
            randomization: Digest32([0x15; 32]),
            dependence: Digest32([0x16; 32]),
            validity_review: Some(DocRef::ReferenceOnly {
                locator: Url::parse("urn:fforest:review:s1-285").unwrap(),
                sha256: Sha256([0x77; 32]),
                licence: LicenceTier::T1PublicDomain,
            }),
            alpha: Some(Ratio::new(1, 40).unwrap()),
        };
        let adm = ProofAdmission::ReviewedConditionalMoments {
            contract: c.digest().unwrap(),
        };
        let race = PairwiseRace::new(c, RaceEstimand::WeightedRawScore, adm).unwrap();
        MonitorSet::new(
            MonitorKey {
                segment: seg.clone(),
                monitor: MonitorKind::Race,
                epoch,
            },
            race,
        )
    }

    fn slot_ok(id_byte: u8) -> SlotInput {
        SlotInput {
            forecast: ForecastId(Digest32([id_byte; 32])),
            state: SlotState::Resolved {
                resolution: ClaimId(Digest32([id_byte; 32])),
            },
            base_loss: Some(Ratio::new(4, 5).unwrap()),
            cand_loss: Some(Ratio::new(1, 5).unwrap()),
            span: Ratio::ONE,
            weight: Ratio::ONE,
            coverage_obs: Some(Ratio::ONE),
            pit: None,
        }
    }

    #[test]
    fn once_per_ordinal_and_replay_byte_identical() {
        let dir = temp_dir("once_per_ordinal");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let view = sample_study_view(&fc);
        let mut mons = fresh_monitors(&view.segment, 0);

        let u0 = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![SnapshotId(Digest32([1; 32]))],
        };
        let r0 = settle_unit(&view, &u0, &[slot_ok(1)], &mut mons, &[]).unwrap();
        let h0 = reg.expected_head().unwrap();
        let d0 = commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h0).unwrap();
        let h1 = reg.expected_head().unwrap();
        assert_eq!(h1.seq, h0.seq + 1);

        // Identical replay returns exact same digest and appends NOTHING!
        let d0_again = commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h1).unwrap();
        assert_eq!(d0_again, d0);
        assert_eq!(reg.expected_head().unwrap().seq, h1.seq);

        // Settling ordinal 2 before ordinal 1 refuses 110.
        let mut r2 = r0.clone();
        r2.unit.ordinal = 2;
        assert_eq!(
            commit_settlement(&mut reg, &r2, &[], None, Some(agent()), h1)
                .unwrap_err()
                .code(),
            REF_110
        );
    }

    #[test]
    fn changed_evidence_219_and_stale_head_238() {
        let dir = temp_dir("changed_219");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let view = sample_study_view(&fc);
        let mut mons = fresh_monitors(&view.segment, 0);
        let u0 = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![SnapshotId(Digest32([1; 32]))],
        };
        let r0 = settle_unit(&view, &u0, &[slot_ok(1)], &mut mons, &[]).unwrap();
        let h0 = reg.expected_head().unwrap();
        commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h0).unwrap();
        let h1 = reg.expected_head().unwrap();

        // Changed evidence (different snapshot) on ordinal 0 refuses 219 (exit 8) and writes nothing.
        let mut r0_mod = r0.clone();
        r0_mod.unit.snapshots = vec![SnapshotId(Digest32([9; 32]))];
        let err = commit_settlement(&mut reg, &r0_mod, &[], None, Some(agent()), h1).unwrap_err();
        assert_eq!(err.code(), REF_219);
        assert_eq!(err.exit().0, 8);
        assert_eq!(reg.expected_head().unwrap().seq, h1.seq);

        // Stale head on ordinal 1 refuses 238 (exit 6).
        let u1 = UpdateUnit {
            ordinal: 1,
            cut: ts_days(180),
            snapshots: vec![SnapshotId(Digest32([2; 32]))],
        };
        let r1 = settle_unit(&view, &u1, &[slot_ok(2)], &mut mons, &[PriorRaceX(r0.x)]).unwrap();
        let err_stale =
            commit_settlement(&mut reg, &r1, &[], None, Some(agent()), h0).unwrap_err();
        assert_eq!(err_stale.code(), REF_238);
        assert_eq!(err_stale.exit().0, 6);
    }

    #[test]
    fn rankaudit_same_commit_and_manifest_mismatch_229() {
        let dir = temp_dir("rankaudit_229");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let view = sample_study_view(&fc);
        let mut mons = fresh_monitors(&view.segment, 0);
        let u0 = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![SnapshotId(Digest32([1; 32]))],
        };
        let r0 = settle_unit(&view, &u0, &[slot_ok(1)], &mut mons, &[]).unwrap();
        let rdig = receipt_digest(&r0).unwrap();

        let drift_key = MonitorKey {
            segment: view.segment.clone(),
            monitor: MonitorKind::Drift,
            epoch: 0,
        };
        let audit = RankAudit {
            settlement: rdig,
            monitor: rank_audit_monitor(&drift_key).unwrap(),
            epoch: 0,
            ordinal: 0,
            n: 10,
            lo: 3,
            hi: 5,
            rank: 4,
            random_material: Digest32([0xCA; 32]),
        };

        // Manifest mismatch refuses 229 (exit 3) and settles nothing.
        let manifest_p8 = br#"{"forecaster":"a","info_set":"b","session":"s"}"#;
        let empty_admitted = BTreeSet::new();
        let bad_check = ExecutionManifestCheck {
            forecaster: &fc,
            manifest_p8,
            admitted_manifests: &empty_admitted,
        };
        let h0 = reg.expected_head().unwrap();
        let err229 = commit_settlement(
            &mut reg,
            &r0,
            &[audit],
            Some(&bad_check),
            Some(agent()),
            h0,
        )
        .unwrap_err();
        assert_eq!(err229.code(), REF_229);
        assert_eq!(err229.exit().0, 3);
        assert_eq!(reg.expected_head().unwrap().seq, h0.seq);

        // Admitted manifest commits receipt + RankAudit atomically in one append (seq + 2).
        let mut admitted = BTreeSet::new();
        admitted.insert(execution_manifest_digest(manifest_p8).unwrap());
        let ok_check = ExecutionManifestCheck {
            forecaster: &fc,
            manifest_p8,
            admitted_manifests: &admitted,
        };
        let committed = commit_settlement(
            &mut reg,
            &r0,
            &[audit],
            Some(&ok_check),
            Some(agent()),
            h0,
        )
        .unwrap();
        assert_eq!(committed, rdig);
        assert_eq!(reg.expected_head().unwrap().seq, h0.seq + 2);
        let listed = list_settlements(&reg).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].rank_audits.len(), 1);
        assert_eq!(listed[0].rank_audits[0].1, audit);
    }

    #[test]
    fn resume_refold_mismatch_219_and_rearm_epoch_starts_at_one() {
        let dir = temp_dir("refold_219");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let view = sample_study_view(&fc);
        let mut mons = fresh_monitors(&view.segment, 0);
        let u0 = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![SnapshotId(Digest32([1; 32]))],
        };
        let u1 = UpdateUnit {
            ordinal: 1,
            cut: ts_days(180),
            snapshots: vec![SnapshotId(Digest32([2; 32]))],
        };
        let s0 = vec![slot_ok(1)];
        let s1 = vec![slot_ok(2)];
        let r0 = settle_unit(&view, &u0, &s0, &mut mons, &[]).unwrap();
        let mut r1 = settle_unit(&view, &u1, &s1, &mut mons, &[PriorRaceX(r0.x)]).unwrap();
        let h0 = reg.expected_head().unwrap();
        commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h0).unwrap();

        // Corrupt r1's recorded monitor log_e before committing to test resume refold 219.
        r1.monitors[0].1 += 0.5;
        let h1 = reg.expected_head().unwrap();
        commit_settlement(&mut reg, &r1, &[], None, Some(agent()), h1).unwrap();

        let mut unit_slots = BTreeMap::new();
        unit_slots.insert(0u32, s0);
        unit_slots.insert(1u32, s1);
        let err = refold_epoch(&reg, &view, 0, fresh_monitors(&view.segment, 0), &unit_slots)
            .unwrap_err();
        assert_eq!(err.code(), REF_219);
        assert_eq!(err.exit().0, 8);

        // Epoch 1 after rearm skips epoch-0 receipts and starts fresh at wealth 1 (log_e = 0.0)!
        let rearmed_mons =
            refold_epoch(&reg, &view, 1, fresh_monitors(&view.segment, 1), &unit_slots).unwrap();
        assert_eq!(rearmed_mons.race.log_e_value(), 0.0);
        assert_eq!(rearmed_mons.race.next_ordinal(), 0);
    }

    #[test]
    fn score_dry_run_digest_then_confirm_and_any_principal() {
        let dir = temp_dir("score_verb");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let view = sample_study_view(&fc);
        let mut mons = fresh_monitors(&view.segment, 0);
        let u0 = UpdateUnit {
            ordinal: 0,
            cut: ts_days(90),
            snapshots: vec![SnapshotId(Digest32([1; 32]))],
        };
        let r0 = settle_unit(&view, &u0, &[slot_ok(1)], &mut mons, &[]).unwrap();
        let wordings = BTreeMap::new();

        // Dry run returns canonical P-8 with confirm_digest.
        let dry_bytes = score_lane(
            &mut reg,
            &ScoreLaneRequest {
                lane: &view.record.lane,
                receipt: &r0,
                audits: &[],
                manifest: None,
                mode: ScoreMode::DryRun,
                caller: &agent(),
                wording_by_slot: &wordings,
            },
        )
        .unwrap();
        let dry_val = canonical::decode(&dry_bytes).unwrap();
        assert_eq!(canonical::encode(&dry_val).unwrap(), dry_bytes);
        let confirm_dig =
            Digest32::from_value(dry_val.get("confirm_digest").unwrap()).unwrap();

        // Mismatched confirm digest refuses 218 and commits nothing.
        let bad_confirm = score_lane(
            &mut reg,
            &ScoreLaneRequest {
                lane: &view.record.lane,
                receipt: &r0,
                audits: &[],
                manifest: None,
                mode: ScoreMode::Confirm(Digest32([0xFF; 32])),
                caller: &human(),
                wording_by_slot: &wordings,
            },
        )
        .unwrap_err();
        assert_eq!(bad_confirm.code(), REF_218);
        assert!(list_settlements(&reg).unwrap().is_empty());

        // Matching confirm digest commits cleanly (both Agent and Human permitted).
        let ok_bytes = score_lane(
            &mut reg,
            &ScoreLaneRequest {
                lane: &view.record.lane,
                receipt: &r0,
                audits: &[],
                manifest: None,
                mode: ScoreMode::Confirm(confirm_dig),
                caller: &human(),
                wording_by_slot: &wordings,
            },
        )
        .unwrap();
        let ok_val = canonical::decode(&ok_bytes).unwrap();
        assert_eq!(ok_val.get("committed"), Some(&Value::Bool(true)));
        assert_eq!(list_settlements(&reg).unwrap().len(), 1);

        // Verify roster digest equals FMT-SETTLE-1/roster over raw IDs.
        assert_eq!(r0.roster, roster_digest(&[ForecastId(Digest32([1; 32]))]));
    }
}
