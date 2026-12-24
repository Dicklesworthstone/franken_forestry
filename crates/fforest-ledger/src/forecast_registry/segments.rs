//! §10.8 S1 forecaster registration, execution-manifest verification (`229`), v1 pooling
//! exclusion (`229`), and G-FCST-2 registered-output guard (`221` + unforgeable [`Registered`]
//! token) (`BD-280`, `B3D-WP-01a-49`, `B3D-WP-02a-26`, `B3D-WP-08-36`, `B3D-WP-08-39`,
//! `B3D-WP-08-62`).

use super::{
    FcstRegistry, RegistrationBatch, decode_registration_body, map_store_err_to_refusal,
};
use crate::cas::CasStore;
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use fforest_claim::claim::assess::{CalibEvidenceKind, CalibrationEvidence};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    CELL_FCST, CalibRecordId, Digest32, ForecastId, ForecastRef, Principal, QuestionId,
};
use fforest_core::refusal::{REF_218, REF_221, REF_229, Refusal};
use fforest_verify::forecast::calcert::segment_digest;
use fforest_verify::forecast::pool::{
    ExecutionManifest, Pool, PoolMember, PoolingRuleDoc, pool,
};
use fforest_verify::forecast::{ForecasterIdentity, SegmentKey, decode_v1, is_baseline_author};
use std::collections::BTreeMap;

/// Permanent, never-reused `CELL-FCST` `RecordKind::Custom` number for `FMT-FORECASTER-1`
/// `ForecasterRegistration` records (`B3D-WP-08-39`; listed in `crates/fforest-ledger/CONTRACT.md`).
pub const CUSTOM_FORECASTER_REGISTRATION: u16 = 3;

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r221(loc: &str) -> Refusal {
    Refusal::at(REF_221, loc).expect("owned refusal 221")
}

fn r229(loc: impl Into<String>) -> Refusal {
    Refusal::at(REF_229, loc.into()).expect("owned refusal 229")
}

/// Unforgeable proof that an output resolves to a committed `RecordKind::Registration`
/// record in `CELL-FCST` (`BD-280`, G-FCST-2, `FFOREST-REF-221`).
///
/// Private fields prevent external construction (`registered_token_unforgeable`):
///
/// ```compile_fail
/// use fforest_core::ids::{BaselineId, Digest32, ForecastId, Principal};
/// use fforest_ledger::forecast_registry::segments::Registered;
/// let _ = Registered {
///     forecast_id: ForecastId(Digest32([0; 32])),
///     seq: 1,
///     record_digest: Digest32([0; 32]),
///     author: Principal::Baseline { id: BaselineId::new("b").unwrap() },
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Registered {
    forecast_id: ForecastId,
    seq: u64,
    record_digest: Digest32,
    segment: SegmentKey,
    author: Principal,
}

impl Registered {
    pub const fn forecast_id(&self) -> ForecastId {
        self.forecast_id
    }

    pub const fn seq(&self) -> u64 {
        self.seq
    }

    pub const fn record_digest(&self) -> Digest32 {
        self.record_digest
    }

    pub fn segment(&self) -> &SegmentKey {
        &self.segment
    }

    pub fn author(&self) -> &Principal {
        &self.author
    }
}

/// Reference offered to [`require_registered`] (`BD-280` Scope §4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutputRef {
    Forecast(ForecastId),
    ClaimForecast(Option<ForecastRef>),
    RawQuestion(QuestionId),
}

/// Register a [`ForecasterIdentity`] and its CAS-stored [`PoolingRuleDoc`] once in `CELL-FCST`
/// as `RecordKind::Custom(CUSTOM_FORECASTER_REGISTRATION)` (`B3D-WP-08-39`).
///
/// Idempotent when the identical `ForecasterIdentity` is already registered; refuses `229`
/// if `rule.digest()` disagrees with `identity.pooling_rule()`.
pub fn register_forecaster(
    reg: &mut FcstRegistry,
    identity: &ForecasterIdentity,
    rule: &PoolingRuleDoc,
    author: Principal,
    expected: ExpectedHead,
) -> Result<Digest32, Refusal> {
    let rule_bytes = rule
        .p8_bytes()
        .map_err(|_| r218("forecast.segments.rule_p8"))?;
    let rule_digest = rule
        .digest()
        .map_err(|_| r218("forecast.segments.rule_digest"))?;
    if rule_digest != identity.pooling_rule() {
        return Err(r229("forecast.segments.pooling_rule_mismatch"));
    }

    let proc_id = identity.id();

    if let Some((existing, _)) = load_forecaster(reg, proc_id)? {
        if existing == *identity {
            return Ok(proc_id);
        }
        return Err(r229("forecast.segments.forecaster_conflict"));
    }

    let mut cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.segments.cas_open"))?;
    let rule_root = cas
        .put_bytes(&rule_bytes)
        .map_err(|_| r218("forecast.segments.cas_put_rule"))?
        .root;
    let envelope = Value::object([
        ("identity", identity.to_value()),
        ("pooling_rule", rule.to_value()),
        ("rule_root", rule_root.to_value()),
    ]);
    let envelope_bytes =
        canonical::encode(&envelope).map_err(|_| r218("forecast.segments.forecaster_p8"))?;
    let body_root = cas
        .put_bytes(&envelope_bytes)
        .map_err(|_| r218("forecast.segments.cas_put_id"))?
        .root;

    let mut journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    let rec = LedgerRecord {
        cell: CELL_FCST,
        epoch: expected.epoch,
        seq: expected.seq + 1,
        prev: expected.digest,
        body: body_root,
        cites: Vec::new(),
        kind: RecordKind::Custom(CUSTOM_FORECASTER_REGISTRATION),
        author: Some(author),
        recorded: reg.ledger_clock(),
    };
    journal
        .append(expected, &anchor, &[rec], |_| Ok(()))
        .map_err(map_store_err_to_refusal)?;
    Ok(proc_id)
}

/// Look up a registered [`ForecasterIdentity`] (and its cited [`PoolingRuleDoc`]) in `CELL-FCST`
/// by its `FMT-FORECASTER-1` procedure id.
pub fn load_forecaster(
    reg: &FcstRegistry,
    procedure: Digest32,
) -> Result<Option<(ForecasterIdentity, Option<PoolingRuleDoc>)>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.segments.cas_open"))?;
    for rec in &records {
        if rec.kind != RecordKind::Custom(CUSTOM_FORECASTER_REGISTRATION) {
            continue;
        }
        let body = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| r218("forecast.segments.cas_get"))?;
        let val = canonical::decode(&body).map_err(|_| r218("forecast.segments.forecaster_p8"))?;
        let (identity, rule_opt) = if let Some(id_val) = val.get("identity") {
            let identity = ForecasterIdentity::from_value(id_val)
                .map_err(|_| r218("forecast.segments.forecaster_p8"))?;
            let rule = if let Some(rr_val) = val.get("rule_root") {
                let rule_root = Digest32::from_value(rr_val)
                    .map_err(|_| r218("forecast.segments.rule_p8"))?;
                let rbytes = cas
                    .get(rule_root, 16 * 1024 * 1024)
                    .map_err(|_| r218("forecast.segments.cas_get_rule"))?;
                Some(
                    PoolingRuleDoc::from_p8(&rbytes)
                        .map_err(|_| r218("forecast.segments.rule_p8"))?,
                )
            } else if let Some(pr_val) = val.get("pooling_rule") {
                Some(
                    PoolingRuleDoc::from_value(pr_val)
                        .map_err(|_| r218("forecast.segments.rule_p8"))?,
                )
            } else {
                None
            };
            (identity, rule)
        } else {
            let identity = ForecasterIdentity::from_p8(&body)
                .map_err(|_| r218("forecast.segments.forecaster_p8"))?;
            (identity, None)
        };
        if identity.id() == procedure {
            return Ok(Some((identity, rule_opt)));
        }
    }
    Ok(None)
}

/// Verify a batch's [`ExecutionManifest`] against a committed `ForecasterRegistration` and its
/// [`PoolingRuleDoc`] (`B3D-WP-08-39`).
///
/// Refuses `FFOREST-REF-229` (exit 3) if:
/// - the forecaster has no committed `ForecasterRegistration` in `CELL-FCST`,
/// - `rule` disagrees with `identity.pooling_rule()`,
/// - `manifest.forecaster != identity.id()`,
/// - any candidate record in `batch` uses a different procedure, a principal not admitted by
///   `rule.executions`, a mismatched agent session, a mismatched `info_set`, or a slot outside
///   `rule.slots`.
pub fn verify_execution(
    reg: &FcstRegistry,
    batch: &RegistrationBatch,
    identity: &ForecasterIdentity,
    rule: &PoolingRuleDoc,
    manifest: &ExecutionManifest,
) -> Result<Digest32, Refusal> {
    let proc_id = identity.id();
    let Some((registered_id, registered_rule)) = load_forecaster(reg, proc_id)? else {
        return Err(r229("forecast.segments.unregistered_forecaster"));
    };
    if registered_id != *identity {
        return Err(r229("forecast.segments.forecaster_identity_mismatch"));
    }
    let rule_digest = rule
        .digest()
        .map_err(|_| r229("forecast.segments.invalid_pooling_rule"))?;
    if rule_digest != identity.pooling_rule() {
        return Err(r229("forecast.segments.pooling_rule_mismatch"));
    }
    if let Some(committed_rule) = registered_rule
        && committed_rule != *rule
    {
        return Err(r229("forecast.segments.committed_rule_mismatch"));
    }
    if manifest.forecaster != proc_id {
        return Err(r229("forecast.segments.manifest_forecaster_mismatch"));
    }
    if batch.records.is_empty() {
        return Err(r229("forecast.segments.empty_batch"));
    }

    let mut checked_candidate = false;
    for rec in &batch.records {
        if is_baseline_author(&rec.author) {
            continue;
        }
        checked_candidate = true;
        if rec.segment.procedure != proc_id {
            return Err(r229("forecast.segments.batch_procedure_mismatch"));
        }
        if !rule.admits_principal(&rec.author) {
            return Err(r229("forecast.segments.execution_not_admitted"));
        }
        if let Principal::Agent { session, .. } = &rec.author
            && session != &manifest.session
        {
            return Err(r229("forecast.segments.manifest_session_mismatch"));
        }
        if rec.info_set != manifest.info_set {
            return Err(r229("forecast.segments.manifest_info_set_mismatch"));
        }
        // Check slot binding against the question id or any open study listing that question.
        let mut slot_admitted = rule.admits_slot(rec.question.0);
        if !slot_admitted
            && let Ok(studies) = reg.studies_for(rec.question, None)
        {
            slot_admitted = studies.value.iter().any(|(sid, _)| rule.admits_slot(sid.0));
        }
        if !slot_admitted {
            return Err(r229("forecast.segments.slot_not_admitted"));
        }
    }
    if !checked_candidate {
        return Err(r229("forecast.segments.no_candidate_in_batch"));
    }

    manifest
        .digest()
        .map_err(|_| r229("forecast.segments.manifest_digest"))
}

/// Verify `manifest` via [`verify_execution`] BEFORE committing `batch` to `CELL-FCST`.
/// On any `229` mismatch, appends nothing and leaves `CELL-FCST` head unchanged.
pub fn register_verified_batch(
    reg: &mut FcstRegistry,
    batch: RegistrationBatch,
    identity: &ForecasterIdentity,
    rule: &PoolingRuleDoc,
    manifest: &ExecutionManifest,
    expected: ExpectedHead,
) -> Result<(Vec<ForecastId>, Digest32), Refusal> {
    let mdig = verify_execution(reg, &batch, identity, rule, manifest)?;
    let ids = reg.register(batch, expected)?;
    Ok((ids, mdig))
}

/// G-FCST-2 registered-output guard (`FFOREST-REF-221`, exit 3; `BD-280`).
///
/// Succeeds ONLY when `output` resolves to a committed `RecordKind::Registration` record in
/// `CELL-FCST`. Any raw `QuestionId`, `ClaimForecast(None)`, or unknown `ForecastId` refuses
/// `221` with the catalogue's register-now fix hint and command.
pub fn require_registered(
    reg: &FcstRegistry,
    output: &OutputRef,
) -> Result<Registered, Refusal> {
    let target_id = match output {
        OutputRef::Forecast(fid) => *fid,
        OutputRef::ClaimForecast(Some(ForecastRef(d))) => ForecastId(*d),
        OutputRef::ClaimForecast(None) => {
            return Err(r221("forecast.segments.claim_without_forecast"));
        }
        OutputRef::RawQuestion(_) => {
            return Err(r221("forecast.segments.raw_question_unregistered"));
        }
    };

    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.segments.cas_open"))?;

    for rec in &records {
        if rec.kind != RecordKind::Registration {
            continue;
        }
        let raw = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| r218("forecast.segments.cas_get"))?;
        if let Ok((fid, decoded, _)) = decode_registration_body(&raw)
            && fid == target_id
        {
            let ldig = record_digest(rec).map_err(|_| r218("forecast.segments.rec_digest"))?;
            return Ok(Registered {
                forecast_id: fid,
                seq: rec.seq,
                record_digest: ldig,
                segment: decoded.segment,
                author: decoded.author,
            });
        }
    }

    Err(r221("forecast.segments.unknown_forecast_id"))
}

/// Mint [`CalibrationEvidence`] (`ProspectiveReceipt`) ONLY after [`require_registered`]
/// proves a committed `CELL-FCST` registration (`B3D-WP-01a-49`, `BD-280`).
///
/// Refuses `221` and mints nothing for any unregistered output so BD-045 keeps the claim
/// `[CalibrationFlag::Uncalibrated]`.
pub fn mint_prospective_for_output(
    reg: &FcstRegistry,
    output: &OutputRef,
    scope: Digest32,
    baseline: Option<ForecastId>,
) -> Result<CalibrationEvidence, Refusal> {
    let registered = require_registered(reg, output)?;
    let seg_dig = segment_digest(registered.segment())?;
    Ok(CalibrationEvidence::verified(
        CalibRecordId(registered.record_digest()),
        CalibEvidenceKind::ProspectiveReceipt,
        scope,
        seg_dig,
        baseline,
        None,
        None,
    ))
}

/// Pool committed `CELL-FCST` registration records by sequence number (`BD-280`, `B3D-WP-08-36`).
///
/// Refuses `FFOREST-REF-229` (exit 3) if ANY selected record decodes as a legacy `FMT-FCST-1`
/// v1 author segment (`LegacyAuthorSegment`), if procedures or corrections differ, or if any
/// candidate lacks a verified execution manifest digest.
pub fn pool_ledger_records(
    reg: &FcstRegistry,
    seqs: &[u64],
    manifests_by_seq: &BTreeMap<u64, Digest32>,
) -> Result<Pool, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.segments.cas_open"))?;

    let mut by_seq = BTreeMap::new();
    for rec in &records {
        by_seq.insert(rec.seq, rec);
    }

    let mut members = Vec::with_capacity(seqs.len());
    for &seq in seqs {
        let rec = by_seq
            .get(&seq)
            .ok_or_else(|| r221("forecast.segments.missing_seq"))?;
        if rec.kind != RecordKind::Registration {
            return Err(r221("forecast.segments.non_registration_seq"));
        }
        let raw = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| r218("forecast.segments.cas_get"))?;
        // Check legacy v1 FMT-FCST-1 explicitly: v1 records NEVER pool (229, B3D-WP-08-36).
        if let Ok((_, legacy)) = decode_v1(&raw) {
            return Err(r229(format!(
                "forecast.segments.legacy_v1_segment={}",
                legacy.0.to_hex()
            )));
        }
        let (fid, decoded, _) = decode_registration_body(&raw)?;
        let &manifest = manifests_by_seq
            .get(&seq)
            .ok_or_else(|| r229("forecast.segments.missing_manifest"))?;
        members.push(PoolMember {
            forecast: fid,
            segment: decoded.segment,
            author: decoded.author,
            manifest,
        });
    }
    pool(&members)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::store::StoreOptions;
    use crate::principal::{ExecutionPrincipalIndex, query_by_principal, query_by_segment};
    use crate::projection::{Projection, ProjectionLimits, ProjectionSource};
    use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
    use fforest_claim::claim::calibration::CalibrationFlag;
    use fforest_claim::claim::representation::Representation;
    use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
    use fforest_claim::claim::{
        Additivity, Claim, ClaimDraft, EpistemicStatus, ProvenanceNode, TransformCap,
    };
    use fforest_claim::measurand::MeasurandFamily;
    use fforest_core::authz::Label;
    use fforest_core::data_contract::{OutcomeVintageRule, RowState};
    use fforest_core::ids::{
        BaselineId, CELL_CLAIM, DocRef, InputManifestDigest, LandbaseId, LaneId, PersonId,
        PolicyDigest, RegionId, ResolverId, RoleId, SeriesId, SessionId, Sha256, SourceId,
        SubjectRef, Url, WorldId, WorldKind,
    };
    use fforest_core::kernelctl::DeterminismClass;
    use fforest_core::data_contract::LicenceTier;
    use fforest_core::time::{
        Days, ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval,
        TimeSource,
    };
    use fforest_core::units::{
        DistSpec, EvidenceClass, FamilyKind, Interval, MeasUnit, MeasurandId, QtySpec, Ratio,
        ValidityBox,
    };
    use fforest_verify::forecast::record::{
        ForecastRecordV1, Question, RegistrationRule, V1AuthorSegmentBody, encode_v1, question_id,
    };
    use fforest_verify::forecast::study::{
        StudyPurpose, StudyRecord, TestRegime, UpdateDesign,
    };
    use fforest_verify::forecast::{CorrectionTag, ForecasterIdentity};
    use fforest_verify::scores::{LossSpan, ScoringRule, SlotWeights, Span};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/bd280-segments-tests")
            .join(format!(
                "{tag}-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("mkdir");
        root
    }

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([0x51; 32])),
            truth: fforest_core::ids::TruthCommitment::new(
                fforest_core::ids::FamilyDigest(Digest32([0x52; 32])),
                Digest32([0x53; 32]),
                vec![],
                fforest_core::ids::HostId::new("sim-segments").expect("host"),
            )
            .expect("truth"),
        }
    }

    fn writable_options() -> StoreOptions {
        #[cfg(target_os = "macos")]
        let storage_model = crate::ledger::store::StorageModel::RecordedApfsDarwinAarch64 {
            evidence: Digest32([0xA5; 32]),
        };
        #[cfg(not(target_os = "macos"))]
        let storage_model = crate::ledger::store::StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0xE4; 32]),
        };
        StoreOptions {
            storage_model,
            ..StoreOptions::default()
        }
    }

    fn ts_days(d: i64) -> ForestTime {
        ForestTime::from_micros(d * 86_400_000_000)
    }

    fn human() -> Principal {
        Principal::Human {
            person: PersonId::new("alice").expect("person"),
            role: RoleId::new("owner").expect("role"),
        }
    }

    fn agent_session(s: &str) -> Principal {
        Principal::Agent {
            program: "p".into(),
            model: "m".into(),
            version: "1".into(),
            session: SessionId::new(s).expect("session"),
        }
    }

    fn baseline_author() -> Principal {
        Principal::Baseline {
            id: BaselineId::new("persistence").expect("baseline"),
        }
    }

    fn sample_question(i: u8) -> Question {
        Question {
            source: SourceId::new("ttpt").expect("source"),
            series: SeriesId::new(format!("tx.pine.saw.{i}")).expect("series"),
            target: TimeInterval::new(ts_days(100 + i64::from(i)), ts_days(160 + i64::from(i)))
                .expect("interval"),
        }
    }

    fn sample_support(q: &Question) -> Support {
        Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").expect("region")),
            time: TemporalSupport::Span(q.target_window()),
            cluster: None,
        }
    }

    fn sample_rule(slot_digests: Vec<Digest32>) -> PoolingRuleDoc {
        PoolingRuleDoc {
            executions: vec!["agent:p:m:1:*".to_owned()],
            slots: slot_digests,
            null: Digest32([0xaa; 32]),
        }
    }

    fn sample_identity(rule: &PoolingRuleDoc) -> ForecasterIdentity {
        ForecasterIdentity::new(
            Digest32([0x11; 32]),
            Digest32([0x22; 32]),
            Digest32([0x33; 32]),
            Digest32([0x44; 32]),
            Digest32([0x55; 32]),
            rule.digest().expect("rule digest"),
        )
    }

    fn sample_measurand() -> MeasurandId {
        MeasurandId::new(
            fforest_core::units::QuantityKind::Volume,
            fforest_core::ids::MethodEditionId::new("pine.sawtimber.stumpage").expect("m"),
            fforest_core::units::BasisSet::new(),
        )
        .expect("meas")
    }

    fn sample_study(questions: &[Question], _identity: &ForecasterIdentity) -> StudyRecord {
        let mut roster: Vec<(ForestTime, QuestionId)> = questions
            .iter()
            .map(|q| (q.target.end(), question_id(q)))
            .collect();
        roster.sort();
        let lane = LaneId::new("tx.ttpt.stumpage").expect("lane");
        let region = RegionId::new("tx-east").expect("region");
        let estimand = sample_measurand();
        StudyRecord {
            version: 1,
            lane,
            calendar: vec![ts_days(160), ts_days(220)],
            roster,
            design: UpdateDesign::FixedEpisodePeriods,
            estimand,
            support: sample_support(&questions[0]),
            family: FamilyKind::World,
            region,
            horizon: Days(60),
            resolver: ResolverId::new("tx.ttpt.stumpage").expect("resolver"),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring: ScoringRule::Brier {
                span: Span::Constant(
                    LossSpan::from_ratio(Ratio::new(3, 4).expect("3/4")).expect("span"),
                ),
                weights: SlotWeights::Equal,
            },
            domain: None,
            regime: TestRegime::AnytimeValid,
            clusters: vec![],
            hindcast_weight: Ratio::ONE,
            tolerances: vec![],
            power: None,
            purpose: StudyPurpose::Calibration,
        }
    }

    fn make_pair_batch(
        reg: &FcstRegistry,
        q: &Question,
        author: Principal,
        procedure: Digest32,
        info_set: InputManifestDigest,
        p_num: i64,
    ) -> RegistrationBatch {
        let base_rec = reg
            .fill_from_study(
                q,
                Representation::Closed(DistSpec::Bernoulli {
                    p: Ratio::new(1, 2).expect("1/2"),
                }),
                RegistrationRule::Strict,
                vec![],
                baseline_author(),
                procedure,
                info_set,
                None,
            )
            .expect("base rec");
        let base_bytes = fforest_verify::forecast::encode_v2(&base_rec).expect("enc base");
        let base_id = fforest_verify::forecast::forecast_id(&base_bytes);

        let cand_rec = reg
            .fill_from_study(
                q,
                Representation::Closed(DistSpec::Bernoulli {
                    p: Ratio::new(p_num, 10).expect("p"),
                }),
                RegistrationRule::Strict,
                vec![base_id],
                author,
                procedure,
                info_set,
                None,
            )
            .expect("cand rec");
        let mut questions = BTreeMap::new();
        questions.insert(question_id(q), q.clone());
        RegistrationBatch {
            records: vec![base_rec, cand_rec],
            questions,
        }
    }

    #[test]
    fn v1_record_never_pools_229() {
        let dir = temp_dir("v1_229");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_options()).expect("open");
        reg.set_fixture_clock(ts_days(10), ts_days(10)).expect("clk");
        let q = sample_question(0);
        let qid = question_id(&q);
        let v1_rec = ForecastRecordV1 {
            question: qid,
            estimand: sample_measurand(),
            support: sample_support(&q),
            dist: Representation::Closed(DistSpec::Bernoulli {
                p: Ratio::new(7, 10).expect("p"),
            }),
            info_set: InputManifestDigest(Digest32([0x55; 32])),
            rule: RegistrationRule::Strict,
            resolver: ResolverId::new("tx.ttpt.stumpage").expect("res"),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            window: q.target_window(),
            scoring: ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(3, 4).expect("3/4")).expect("span")),
                weights: SlotWeights::Equal,
            },
            baselines: vec![],
            author: agent_session("legacy0"),
            segment: V1AuthorSegmentBody {
                family: FamilyKind::World,
                estimand: sample_measurand(),
                lane: LaneId::new("tx.ttpt.stumpage").expect("lane"),
                region: RegionId::new("tx-east").expect("region"),
                horizon: Days(60),
                author: agent_session("legacy0"),
                correction: CorrectionTag::Raw,
            },
            world: sim_world(),
            lane: LaneId::new("tx.ttpt.stumpage").expect("lane"),
            status_p: None,
        };
        let v1_bytes = encode_v1(&v1_rec).expect("encode v1");
        let mut cas = CasStore::open(&dir).expect("cas");
        let root = cas.put_bytes(&v1_bytes).expect("put").root;
        let expected = reg.expected_head().expect("head");
        let mut journal = reg.open_fcst_journal().expect("journal");
        let anchor = journal.anchor().expect("anchor");
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq: expected.seq + 1,
            prev: expected.digest,
            body: root,
            cites: vec![],
            kind: RecordKind::Registration,
            author: Some(agent_session("legacy0")),
            recorded: reg.ledger_clock(),
        };
        journal
            .append(expected, &anchor, &[rec], |_| Ok(()))
            .expect("append v1");

        let mut manifests = BTreeMap::new();
        manifests.insert(expected.seq + 1, Digest32([0x42; 32]));
        let err = pool_ledger_records(&reg, &[expected.seq + 1], &manifests)
            .expect_err("v1 must refuse 229");
        assert_eq!(err.code(), REF_229);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn forecaster_registered_once_before_first_forecast() {
        let dir = temp_dir("reg_once");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_options()).expect("open");
        reg.set_fixture_clock(ts_days(10), ts_days(10)).expect("clk");
        let q = sample_question(0);
        let rule = sample_rule(vec![question_id(&q).0]);
        let id = sample_identity(&rule);
        let study = sample_study(std::slice::from_ref(&q), &id);
        let h0 = reg.expected_head().expect("h0");
        reg.commit_study(&study, human(), h0).expect("study");

        let info = InputManifestDigest(Digest32([0x41; 32]));
        let batch = make_pair_batch(&reg, &q, agent_session("s0"), id.id(), info, 7);
        let manifest = ExecutionManifest {
            session: SessionId::new("s0").expect("s0"),
            forecaster: id.id(),
            info_set: info,
        };

        // Before ForecasterRegistration: verify_execution refuses 229.
        let err = verify_execution(&reg, &batch, &id, &rule, &manifest)
            .expect_err("unregistered forecaster refuses 229");
        assert_eq!(err.code(), REF_229);
        assert_eq!(err.exit().0, 3);

        // Register once; second registration is idempotent.
        let h1 = reg.expected_head().expect("h1");
        let pid1 = register_forecaster(&mut reg, &id, &rule, human(), h1).expect("reg fc");
        assert_eq!(pid1, id.id());
        let h2 = reg.expected_head().expect("h2");
        assert_eq!(h2.seq, h1.seq + 1);
        let pid2 = register_forecaster(&mut reg, &id, &rule, human(), h2).expect("idempotent");
        assert_eq!(pid2, pid1);
        assert_eq!(reg.expected_head().expect("h3").seq, h2.seq);

        // Now verify_execution and register_verified_batch succeed.
        let (ids, mdig) = register_verified_batch(&mut reg, batch, &id, &rule, &manifest, h2)
            .expect("commit verified batch");
        assert_eq!(ids.len(), 2);
        assert_eq!(mdig, manifest.digest().expect("mdig"));
    }

    #[test]
    fn execution_not_admitted_refuses_229() {
        let dir = temp_dir("not_admitted");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_options()).expect("open");
        reg.set_fixture_clock(ts_days(10), ts_days(10)).expect("clk");
        let q = sample_question(0);
        let rule = sample_rule(vec![question_id(&q).0]);
        let id = sample_identity(&rule);
        let study = sample_study(std::slice::from_ref(&q), &id);
        let h0 = reg.expected_head().expect("h0");
        reg.commit_study(&study, human(), h0).expect("study");
        let h1 = reg.expected_head().expect("h1");
        register_forecaster(&mut reg, &id, &rule, human(), h1).expect("reg fc");

        let rogue = Principal::Agent {
            program: "rogue".into(),
            model: "m".into(),
            version: "1".into(),
            session: SessionId::new("s0").expect("s0"),
        };
        let info = InputManifestDigest(Digest32([0x41; 32]));
        let batch = make_pair_batch(&reg, &q, rogue, id.id(), info, 7);
        let manifest = ExecutionManifest {
            session: SessionId::new("s0").expect("s0"),
            forecaster: id.id(),
            info_set: info,
        };
        let h2 = reg.expected_head().expect("h2");
        let err = register_verified_batch(&mut reg, batch, &id, &rule, &manifest, h2)
            .expect_err("rogue agent refuses 229");
        assert_eq!(err.code(), REF_229);
        assert_eq!(err.exit().0, 3);
        assert_eq!(reg.expected_head().expect("unchanged").seq, h2.seq);
    }

    #[test]
    fn manifest_mismatch_refuses_229() {
        let dir = temp_dir("manifest_mismatch");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_options()).expect("open");
        reg.set_fixture_clock(ts_days(10), ts_days(10)).expect("clk");
        let q = sample_question(0);
        let rule = sample_rule(vec![question_id(&q).0]);
        let id = sample_identity(&rule);
        let study = sample_study(std::slice::from_ref(&q), &id);
        let h0 = reg.expected_head().expect("h0");
        reg.commit_study(&study, human(), h0).expect("study");
        let h1 = reg.expected_head().expect("h1");
        register_forecaster(&mut reg, &id, &rule, human(), h1).expect("reg fc");

        let info = InputManifestDigest(Digest32([0x41; 32]));
        let batch = make_pair_batch(&reg, &q, agent_session("s0"), id.id(), info, 7);
        let head_before = reg.expected_head().expect("head");

        // 1. Wrong session
        let wrong_session = ExecutionManifest {
            session: SessionId::new("s9").expect("s9"),
            forecaster: id.id(),
            info_set: info,
        };
        let e1 = register_verified_batch(
            &mut reg,
            batch.clone(),
            &id,
            &rule,
            &wrong_session,
            head_before,
        )
        .expect_err("wrong session 229");
        assert_eq!(e1.code(), REF_229);
        assert_eq!(e1.exit().0, 3);

        // 2. Wrong forecaster id
        let wrong_fc = ExecutionManifest {
            session: SessionId::new("s0").expect("s0"),
            forecaster: Digest32([0xee; 32]),
            info_set: info,
        };
        let e2 = register_verified_batch(
            &mut reg,
            batch.clone(),
            &id,
            &rule,
            &wrong_fc,
            head_before,
        )
        .expect_err("wrong forecaster 229");
        assert_eq!(e2.code(), REF_229);
        assert_eq!(e2.exit().0, 3);

        // 3. Wrong info_set
        let wrong_info = ExecutionManifest {
            session: SessionId::new("s0").expect("s0"),
            forecaster: id.id(),
            info_set: InputManifestDigest(Digest32([0x99; 32])),
        };
        let e3 = register_verified_batch(&mut reg, batch, &id, &rule, &wrong_info, head_before)
            .expect_err("wrong info_set 229");
        assert_eq!(e3.code(), REF_229);
        assert_eq!(e3.exit().0, 3);

        // Appended nothing.
        assert_eq!(reg.expected_head().expect("unchanged").seq, head_before.seq);
    }

    #[test]
    fn sessions_separately_queryable() {
        let dir = temp_dir("ten_sessions_idx");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_options()).expect("open");
        reg.set_fixture_clock(ts_days(10), ts_days(10)).expect("clk");

        let questions: Vec<Question> = (0u8..10).map(sample_question).collect();
        let slot_ids: Vec<Digest32> = questions.iter().map(|q| question_id(q).0).collect();
        let rule = sample_rule(slot_ids);
        let id = sample_identity(&rule);
        let study = sample_study(&questions, &id);
        let h0 = reg.expected_head().expect("h0");
        reg.commit_study(&study, human(), h0).expect("study");
        let h1 = reg.expected_head().expect("h1");
        register_forecaster(&mut reg, &id, &rule, human(), h1).expect("reg fc");

        let mut cand_seqs = Vec::new();
        let mut manifests = BTreeMap::new();
        let mut expected_seg = None;
        for (i, q) in questions.iter().enumerate() {
            let sname = format!("s{i}");
            let info = InputManifestDigest(Digest32([0x60 + i as u8; 32]));
            let batch = make_pair_batch(&reg, q, agent_session(&sname), id.id(), info, 6);
            expected_seg = Some(batch.records[1].segment.clone());
            let manifest = ExecutionManifest {
                session: SessionId::new(&sname).expect("s"),
                forecaster: id.id(),
                info_set: info,
            };
            let h = reg.expected_head().expect("head");
            let (_, mdig) = register_verified_batch(&mut reg, batch, &id, &rule, &manifest, h)
                .expect("commit session");
            let cand_seq = h.seq + 2;
            cand_seqs.push(cand_seq);
            manifests.insert(cand_seq, mdig);
        }

        // Pool all ten candidate records into one segment.
        let pooled = pool_ledger_records(&reg, &cand_seqs, &manifests).expect("pool 10");
        assert_eq!(pooled.members().len(), 10);
        assert_eq!(pooled.distinct_authors().len(), 10);

        // Rebuild BD-065 ExecutionPrincipalIndex and query per exact Principal and per SegmentKey.
        let anchor = reg.open_fcst_journal().expect("j").anchor().expect("anchor");
        let source = ProjectionSource::open(&dir, sim_world(), ProjectionLimits::default())
            .expect("source");
        let index = Projection::<ExecutionPrincipalIndex>::build(&source, &anchor).expect("build");

        for (i, &expected_seq) in cand_seqs.iter().enumerate() {
            let p = agent_session(&format!("s{i}"));
            let recs = query_by_principal(&index, &p);
            assert_eq!(recs.value.len(), 1);
            assert_eq!(recs.value[0].seq, expected_seq);
            assert_eq!(recs.value[0].author.as_ref(), Some(&p));
        }

        let seg = expected_seg.expect("seg");
        let att = query_by_segment(&index, &seg);
        for i in 0..10 {
            assert!(att.value.principals.contains(&agent_session(&format!("s{i}"))));
        }
    }

    #[test]
    fn unregistered_output_refuses_221() {
        let dir = temp_dir("unreg_221");
        let reg = FcstRegistry::open(&dir, sim_world(), StoreOptions::default()).expect("open");

        let raw_q = OutputRef::RawQuestion(QuestionId(Digest32([0xab; 32])));
        let e1 = require_registered(&reg, &raw_q).expect_err("raw question 221");
        assert_eq!(e1.code(), REF_221);
        assert_eq!(e1.exit().0, 3);
        assert!(e1.fix_hint().to_lowercase().contains("register"));

        let unknown_fid = OutputRef::Forecast(ForecastId(Digest32([0xcd; 32])));
        let e2 = require_registered(&reg, &unknown_fid).expect_err("unknown forecast 221");
        assert_eq!(e2.code(), REF_221);
        assert_eq!(e2.exit().0, 3);

        let none_claim = OutputRef::ClaimForecast(None);
        let e3 = require_registered(&reg, &none_claim).expect_err("none forecast 221");
        assert_eq!(e3.code(), REF_221);
        assert_eq!(e3.exit().0, 3);
    }

    #[test]
    fn unregistered_output_stays_uncalibrated() {
        let dir = temp_dir("unreg_uncal");
        let reg = FcstRegistry::open(&dir, sim_world(), StoreOptions::default()).expect("open");
        let scope = Digest32([0x77; 32]);
        let unknown = OutputRef::Forecast(ForecastId(Digest32([0xde; 32])));

        // Mint path refuses 221 and mints nothing.
        let err = mint_prospective_for_output(&reg, &unknown, scope, None)
            .expect_err("mint refuses 221");
        assert_eq!(err.code(), REF_221);
        assert_eq!(err.exit().0, 3);

        // Claim with zero minted CalibrationEvidence derives exact [Uncalibrated] via BD-045.
        let transform = Digest32::derive("BD-280/test-claim", b"v1");
        let docs = vec![DocRef::ReferenceOnly {
            locator: Url::parse("urn:fforest:claim:bd280").expect("url"),
            sha256: Sha256([0x33; 32]),
            licence: LicenceTier::T1PublicDomain,
        }];
        let (provenance, provenance_spill) = ProvenanceNode::from_edges(vec![], transform, vec![], docs)
            .expect("prov")
            .into_parts();
        let tb = TimeBounds::new(
            ts_days(10),
            ts_days(10),
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("tb");
        let draft = ClaimDraft {
            world: sim_world(),
            subject: SubjectRef(scope),
            measurand: sample_measurand(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(0),
                bases: fforest_core::units::BasisSet::new(),
                scale: Some(2),
            },
            support: Support {
                landbase: Some(LandbaseId(Digest32([1; 32]))),
                space: SpatialSupport::Region(RegionId::new("tx-east").expect("reg")),
                time: TemporalSupport::Span(Interval::new(ts_days(100), ts_days(160)).expect("iv")),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Bernoulli {
                p: Ratio::new(7, 10).expect("p"),
            }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: ValidityBox::new(vec![]).expect("vb"),
            provenance,
            provenance_spill,
            confidentiality: Label::public(),
            origin: human(),
            forecast: Some(ForecastRef(Digest32([0xde; 32]))),
            time: TemporalStamp {
                valid: Interval::new(ts_days(100), ts_days(160)).expect("iv"),
                collected: None,
                available: tb,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: 1,
                    at: tb,
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        };
        let cap = TransformCap::leaf(transform, EvidenceClass::ModelledUncalibrated, false);
        let claim = Claim::new(draft, &[], cap).expect("claim");
        let anchor = reg.open_fcst_journal().expect("j").anchor().expect("a");
        let facts = StateFacts {
            rows: RowState::Emitted,
            applicable: true,
            expires: None,
            landbase: None,
            source_revised: false,
            conflicted: false,
            straddles: false,
        };
        let assessed = assess(
            &claim,
            AssessAt {
                as_of: ts_days(110),
                anchor,
                policy: PolicyDigest(Digest32([0xee; 32])),
            },
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[],
                facts: &facts,
            },
        )
        .expect("assess");
        assert_eq!(assessed.calibration(), &[CalibrationFlag::Uncalibrated]);
    }
}
