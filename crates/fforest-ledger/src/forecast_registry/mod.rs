//! §10.6 S1 `forecast_registry` over `CELL-FCST` (`LedgerCell(3)`): immutable registration
//! batches (`BD-277`, `FFOREST-REF-223`), `FMT-STUDY-1` commits (`Custom(1)`, `author_required`,
//! `FFOREST-REF-330`/`223`), strict & availability timing guards (`BD-278`, `FFOREST-REF-222`),
//! same-transaction baselines (`BD-279`, `FFOREST-REF-224`), main-side snapshot import (`BD-880`),
//! first-publication resolution (`BD-281`), witness eligibility (`BD-282`), rebuildable BD-064
//! projections, and the `Elicited` leaf capability mint (`B3D-WP-01a-55`).

pub mod baselines;
pub mod bootchain;
pub mod eligibility;
pub mod fia_due;
pub mod honesty;
pub mod inputs;
pub mod investigation;
pub mod m1_verbs;
pub mod resolve;
pub mod segments;
mod selection;
pub mod settle;
pub mod snapshot_import;
pub mod verbs;

pub use fforest_verify::forecast::{CorrectionTag, ForecasterIdentity};

#[cfg(test)]
mod tests;

use crate::cas::CasStore;
use crate::ledger::store::{CellJournal, CommitPoint, StoreError, StoreOptions, check_author_required};
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use crate::projection::{Anchored, CellProjection, Projection, ProjectionError, ProjectionLimits, ProjectionSource};
use crate::witness::WitnessKeys;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::TransformCap;
use fforest_core::canonical::{self, Canonical, Value, require_fields};
use fforest_core::data_contract::ResolverSourceSpec;
use fforest_core::ids::{
    Anchor, CELL_CLAIM, CELL_FCST, Digest32, ForecastId, InputManifestDigest, LedgerCell,
    Principal, QuestionId, RoleId, StudyId, VerbId, WitnessDigest, WorldKind,
};
use fforest_core::refusal::{
    REF_218, REF_221, REF_222, REF_223, REF_235, REF_330, Refusal, RefusalCode,
};
use fforest_core::time::{Days, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::EvidenceClass;
use fforest_verify::forecast::{
    ForecastRecord, Question, RegistrationRule, SegmentKey, StudyRecord, counts, decode_study,
    decode_v2, encode_study, encode_v2, forecast_id, is_baseline_author, question_id,
    require_predictive_law_for_record, study_record_digest,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

/// Decode either a plain `FMT-FCST-2` `Registration` CAS body or a `FMT-BOOTCHAIN-1`
/// [`bootchain::BootRegistrationBinding`] CAS body committed by [`bootchain::import`].
pub fn decode_registration_body(
    bytes: &[u8],
) -> Result<(ForecastId, ForecastRecord, Option<bootchain::BootRegistrationBinding>), Refusal> {
    if let Some(binding) = bootchain::try_decode_boot_registration(bytes)? {
        let fid = binding.forecast_id;
        let rec = binding.record.clone();
        return Ok((fid, rec, Some(binding)));
    }
    let rec = decode_v2(bytes)?;
    let fid = forecast_id(bytes);
    Ok((fid, rec, None))
}

/// Permanent, never-reused `CELL-FCST` `RecordKind::Custom` number for `FMT-STUDY-1`
/// `StudyRegistration` records (`author_required`, Human only; listed in
/// `crates/fforest-ledger/CONTRACT.md`, B3D-WP-08-51).
pub const CUSTOM_STUDY_REGISTRATION: u16 = 1;

/// Reference to a committed record inside `CELL-FCST`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegistryRecordRef {
    pub cell: LedgerCell,
    pub seq: u64,
    pub at: TimeBounds,
    pub digest: Digest32,
}

/// Caller-supplied registration batch committed atomically in one `CELL-FCST` transaction
/// (BD-277, BD-279).
///
/// Deliberately carries NO `recorded` or timestamp field: registration time comes solely
/// from ledger time evidence (BD-278).
///
/// ```compile_fail
/// use fforest_ledger::forecast_registry::RegistrationBatch;
/// use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
/// let _ = RegistrationBatch {
///     records: vec![],
///     questions: Default::default(),
///     recorded: TimeBounds::new(
///         ForestTime::EPOCH,
///         ForestTime::EPOCH,
///         TimeEvidence { source: TimeSource::HostClock, receipt: None },
///     ).unwrap(),
/// };
/// ```
#[derive(Clone, Debug)]
pub struct RegistrationBatch {
    /// Records to commit in one durable batch (baselines and candidates together, INV-FCST-4).
    /// Returned IDs follow this order. The journal moves a reused baseline
    /// ahead of its candidates if the preceding registration could match.
    pub records: Vec<ForecastRecord>,
    /// Optional metadata for new questions. Committed question files and
    /// the legacy catalogue still enforce the target and publication cutoff
    /// when the caller leaves this map empty.
    pub questions: BTreeMap<QuestionId, Question>,
}

/// Read-only view joining a committed `ForecastRecord`, its `RecordRef`, its earliest verified
/// witness digest, and its computed read-time [`eligibility::Eligibility`] (BD-277, BD-282,
/// B3D-WP-08-47).
///
/// `gate_eligible` is private and computed at read time; there is no public field and no setter:
///
/// ```compile_fail
/// use fforest_ledger::forecast_registry::{ForecastView, eligibility::Eligibility};
/// fn forge_field(mut view: ForecastView) {
///     view.gate_eligible = Eligibility::Eligible;
/// }
/// ```
///
/// ```compile_fail
/// use fforest_ledger::forecast_registry::ForecastView;
/// fn forge_method(mut view: ForecastView) {
///     view.set_gate_eligible(true);
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ForecastView {
    record: ForecastRecord,
    id: ForecastId,
    record_ref: RegistryRecordRef,
    witness: Option<WitnessDigest>,
    gate_eligible: eligibility::Eligibility,
    anchor: Anchor,
}

impl ForecastView {
    pub fn record(&self) -> &ForecastRecord {
        &self.record
    }

    pub const fn id(&self) -> ForecastId {
        self.id
    }

    pub const fn record_ref(&self) -> RegistryRecordRef {
        self.record_ref
    }

    pub const fn witness(&self) -> Option<WitnessDigest> {
        self.witness
    }

    pub fn gate_eligible(&self) -> &eligibility::Eligibility {
        &self.gate_eligible
    }

    pub fn anchor(&self) -> &Anchor {
        &self.anchor
    }
}

/// Provenance of [`FcstRegistry`]'s active ledger clock.
///
/// Separates the uninitialized `ForestTime::EPOCH` default from `WorldKind::Sim` virtual harness
/// time, deterministic fixture overrides (`HostClock`, `receipt: None`), and ledger-admitted
/// receipt-backed time evidence so a fixture override can never confer prospective status.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClockProvenance {
    /// Default value populated by [`FcstRegistry::open`] / [`FcstRegistry::open_existing`]
    /// (`ForestTime::EPOCH`, `receipt: None`). Refused on non-Sim registration writes (`222`) and
    /// excluded on read-time eligibility (`225`).
    UninitializedEpoch,
    /// Virtual harness clock owned by a [`WorldKind::Sim`] environment.
    SimHarness,
    /// Deterministic local/fixture clock override (`HostClock`, `receipt: None`) permitting
    /// unqualified research retention without conferring prospective eligibility on its own.
    FixtureOverride,
    /// Ledger-admitted time bounds backed by an external receipt digest (`Witness`/`Mirror`/
    /// `Publisher` with `receipt: Some(_)`).
    AdmittedLedger,
}

/// Returns `true` iff `tb` is the uninitialized epoch sentinel (`EPOCH..=EPOCH` with no receipt).
pub const fn is_uninitialized_epoch_bounds(tb: TimeBounds) -> bool {
    tb.lo.as_micros() == ForestTime::EPOCH.as_micros()
        && tb.hi.as_micros() == ForestTime::EPOCH.as_micros()
        && tb.evidence.receipt.is_none()
}

/// Durable S1 forecast registry over `CELL-FCST` (and `CELL-CLAIM` for resolved outcomes).
#[derive(Clone, Debug)]
pub struct FcstRegistry {
    base: PathBuf,
    world: WorldKind,
    options: StoreOptions,
    resolvers: BTreeMap<String, ResolverSourceSpec>,
    witness_remote: String,
    witness_keys: WitnessKeys,
    ledger_clock: TimeBounds,
    clock_provenance: ClockProvenance,
}

impl FcstRegistry {
    /// Open (and initialize genesis on `CELL-FCST` if writable and uninitialized) a forecast
    /// registry rooted at `base` for explicit `world`.
    pub fn open(
        base: impl AsRef<Path>,
        world: WorldKind,
        options: StoreOptions,
    ) -> Result<Self, Refusal> {
        let reg = Self::open_existing(base, world, options)?;
        // Ensure genesis exists on CELL-FCST when storage is writable.
        let mut fcst = reg.open_fcst_journal()?;
        if fcst.head().map_err(map_store_err_to_refusal)?.is_none()
            && !matches!(
                reg.options.storage_model,
                crate::ledger::store::StorageModel::ReadOnly
            )
        {
            fcst.genesis().map_err(map_store_err_to_refusal)?;
        }
        Ok(reg)
    }

    /// Attach to a registry without creating a ledger on a read or rejected request.
    pub fn open_existing(
        base: impl AsRef<Path>,
        world: WorldKind,
        mut options: StoreOptions,
    ) -> Result<Self, Refusal> {
        options
            .author_required_custom_kinds
            .insert(CUSTOM_STUDY_REGISTRATION);
        let default_source = if matches!(world, WorldKind::Sim { .. }) {
            TimeSource::Mirror
        } else {
            TimeSource::HostClock
        };
        let clock_provenance = if matches!(world, WorldKind::Sim { .. }) {
            ClockProvenance::SimHarness
        } else {
            ClockProvenance::UninitializedEpoch
        };
        let ledger_clock = TimeBounds::new(
            ForestTime::EPOCH,
            ForestTime::EPOCH,
            TimeEvidence {
                source: default_source,
                receipt: None,
            },
        )
        .expect("epoch time bounds");
        let reg = Self {
            base: base.as_ref().to_owned(),
            world,
            options,
            resolvers: BTreeMap::new(),
            witness_remote: "origin".to_string(),
            witness_keys: WitnessKeys::default(),
            ledger_clock,
            clock_provenance,
        };
        reg.open_fcst_journal()?;
        Ok(reg)
    }

    pub fn base(&self) -> &Path {
        &self.base
    }

    pub fn world(&self) -> &WorldKind {
        &self.world
    }

    pub fn options(&self) -> &StoreOptions {
        &self.options
    }

    /// Register a `ResolverSourceSpec` row (keyed by `stream_id`) for import/resolution checks.
    pub fn register_resolver(&mut self, spec: ResolverSourceSpec) -> Result<(), Refusal> {
        spec.validate()
            .map_err(|_| Refusal::at(REF_218, "forecast.resolver.invalid").expect("218"))?;
        self.resolvers.insert(spec.stream_id.clone(), spec);
        Ok(())
    }

    pub fn resolver_by_stream(&self, stream_id: &str) -> Option<&ResolverSourceSpec> {
        self.resolvers.get(stream_id)
    }

    pub fn resolvers_for_source<'a>(
        &'a self,
        source_key: &'a str,
    ) -> impl Iterator<Item = &'a ResolverSourceSpec> {
        self.resolvers
            .values()
            .filter(move |s| s.source_key == source_key)
    }

    /// Configure trusted `WitnessKeys` and expected witness remote name.
    pub fn set_witness_config(&mut self, remote: impl Into<String>, keys: WitnessKeys) {
        self.witness_remote = remote.into();
        self.witness_keys = keys;
    }

    pub fn witness_remote(&self) -> &str {
        &self.witness_remote
    }

    pub fn witness_keys(&self) -> &WitnessKeys {
        &self.witness_keys
    }

    /// Set the ledger's recorded time evidence (used by Sim harness and deterministic tests;
    /// never supplied by forecasters in `RegistrationBatch`).
    pub fn set_ledger_clock(&mut self, clock: TimeBounds) {
        self.ledger_clock = clock;
        self.clock_provenance = if matches!(self.world, WorldKind::Sim { .. }) {
            ClockProvenance::SimHarness
        } else if is_uninitialized_epoch_bounds(clock) {
            ClockProvenance::UninitializedEpoch
        } else if matches!(
            clock.evidence.source,
            TimeSource::Witness | TimeSource::Mirror | TimeSource::Publisher
        ) && clock.evidence.receipt.is_some()
        {
            ClockProvenance::AdmittedLedger
        } else {
            ClockProvenance::FixtureOverride
        };
    }

    /// Set a deterministic fixture clock interval `[lo, hi]`.
    ///
    /// In [`WorldKind::Sim`] this records harness virtual time (`SimHarness`); in `Shadow`,
    /// `Real`, and `Replay` worlds it always records `TimeSource::HostClock` with `receipt: None`
    /// (`FixtureOverride`) and never labels caller timestamps as `Mirror` or `Witness`.
    /// Rejects inverted bounds (`218`) and the uninitialized epoch sentinel in non-Sim worlds (`222`).
    pub fn set_fixture_clock(&mut self, lo: ForestTime, hi: ForestTime) -> Result<(), Refusal> {
        let source = if matches!(self.world, WorldKind::Sim { .. }) {
            TimeSource::Mirror
        } else {
            TimeSource::HostClock
        };
        let tb = TimeBounds::new(
            lo,
            hi,
            TimeEvidence {
                source,
                receipt: None,
            },
        )
        .map_err(|_| Refusal::at(REF_218, "forecast.clock.inverted").expect("218"))?;
        if !matches!(self.world, WorldKind::Sim { .. }) && is_uninitialized_epoch_bounds(tb) {
            return Err(Refusal::at(REF_222, "forecast.clock.epoch_uninitialized").expect("222"));
        }
        self.ledger_clock = tb;
        self.clock_provenance = if matches!(self.world, WorldKind::Sim { .. }) {
            ClockProvenance::SimHarness
        } else {
            ClockProvenance::FixtureOverride
        };
        Ok(())
    }

    /// Admit ledger-owned time bounds through the explicit registry trust boundary.
    ///
    /// - `WorldKind::Sim`: accepted as [`ClockProvenance::SimHarness`].
    /// - Non-Sim worlds: refuses uninitialized `EPOCH` with `receipt: None` (`222`), and refuses
    ///   `TimeSource::Witness` or `TimeSource::Mirror` without a receipt digest (`218`).
    ///   Receipt-backed external bounds become [`ClockProvenance::AdmittedLedger`]; host-clock
    ///   bounds become [`ClockProvenance::FixtureOverride`] (never conferring prospective status
    ///   without an independent covering witness receipt).
    pub fn admit_ledger_clock(&mut self, clock: TimeBounds) -> Result<ClockProvenance, Refusal> {
        if matches!(self.world, WorldKind::Sim { .. }) {
            self.ledger_clock = clock;
            self.clock_provenance = ClockProvenance::SimHarness;
            return Ok(self.clock_provenance);
        }
        if is_uninitialized_epoch_bounds(clock) {
            return Err(Refusal::at(REF_222, "forecast.clock.epoch_uninitialized").expect("222"));
        }
        if matches!(clock.evidence.source, TimeSource::Witness | TimeSource::Mirror)
            && clock.evidence.receipt.is_none()
        {
            return Err(
                Refusal::at(REF_218, "forecast.clock.unreceipted_external_source").expect("218"),
            );
        }
        self.ledger_clock = clock;
        self.clock_provenance = if matches!(self.world, WorldKind::Replay { .. }) {
            ClockProvenance::FixtureOverride
        } else if clock.evidence.receipt.is_some()
            && matches!(
                clock.evidence.source,
                TimeSource::Witness | TimeSource::Mirror | TimeSource::Publisher
            )
        {
            ClockProvenance::AdmittedLedger
        } else {
            ClockProvenance::FixtureOverride
        };
        Ok(self.clock_provenance)
    }

    pub const fn ledger_clock(&self) -> TimeBounds {
        self.ledger_clock
    }

    pub const fn clock_provenance(&self) -> ClockProvenance {
        self.clock_provenance
    }

    pub const fn is_epoch_uninitialized(&self) -> bool {
        matches!(self.clock_provenance, ClockProvenance::UninitializedEpoch)
    }

    pub(crate) fn open_fcst_journal(&self) -> Result<CellJournal, Refusal> {
        CellJournal::open(&self.base, CELL_FCST, self.world.clone(), self.options.clone())
            .map_err(map_store_err_to_refusal)
    }

    pub(crate) fn open_claim_journal(&self) -> Result<CellJournal, Refusal> {
        CellJournal::open(
            &self.base,
            CELL_CLAIM,
            self.world.clone(),
            self.options.clone(),
        )
        .map_err(map_store_err_to_refusal)
    }

    /// Current committed `ExpectedHead` of `CELL-FCST`.
    pub fn expected_head(&self) -> Result<ExpectedHead, Refusal> {
        let j = self.open_fcst_journal()?;
        let head = j
            .head()
            .map_err(map_store_err_to_refusal)?
            .ok_or_else(|| Refusal::at(REF_218, "forecast.head.uninitialized").expect("218"))?;
        Ok(head.expected())
    }

    /// Commit an immutable `FMT-STUDY-1` [`StudyRecord`] as a `CELL-FCST`
    /// `RecordKind::Custom(CUSTOM_STUDY_REGISTRATION)` record (BD-277 §3a, B3D-WP-08-51):
    ///
    /// - Only `Principal::Human` may commit a study; any other principal refuses `330` (exit 7).
    /// - Identical bytes under an existing `StudyId` return idempotently without appending.
    /// - Different bytes under an existing `StudyId` refuse `223` (exit 6), head unchanged.
    pub fn commit_study(
        &mut self,
        study: &StudyRecord,
        author: Principal,
        expected: ExpectedHead,
    ) -> Result<(StudyId, Digest32), Refusal> {
        let bytes = encode_study(study)?;
        let sid = study.id()?;
        let rec_dig = study_record_digest(&bytes);

        if !matches!(author, Principal::Human { .. }) {
            return Err(
                Refusal::builder_at(REF_330, "forecast.study.human_only")
                    .expect("owned refusal 330")
                    .role_required(RoleId("human".into()), VerbId("forecast study commit".into()))
                    .expect("valid role")
                    .build()
                    .expect("valid 330 refusal"),
            );
        }

        // Check existing StudyRegistration records for idempotency vs conflict (223).
        let journal = self.open_fcst_journal()?;
        let existing = journal.records().map_err(map_store_err_to_refusal)?;
        let mut cas = CasStore::open(&self.base)
            .map_err(|_| Refusal::at(REF_218, "forecast.study.cas_open").expect("218"))?;
        for rec in &existing {
            if rec.kind == RecordKind::Custom(CUSTOM_STUDY_REGISTRATION)
                && let Ok(old_bytes) = cas.get(rec.body, 16 * 1024 * 1024)
                && let Ok(old_study) = decode_study(&old_bytes)
                && old_study.id().ok() == Some(sid)
            {
                if old_bytes == bytes {
                    return Ok((sid, rec_dig));
                }
                return Err(Refusal::at(REF_223, "forecast.study.duplicate_conflict").expect("223"));
            }
        }

        let stored = cas
            .put_bytes(&bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.study.cas_put").expect("218"))?;
        let mut journal = self.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq: expected.seq + 1,
            prev: expected.digest,
            body: stored.root,
            cites: Vec::new(),
            kind: RecordKind::Custom(CUSTOM_STUDY_REGISTRATION),
            author: Some(author),
            recorded: self.ledger_clock,
        };
        check_author_required(&rec, &self.options.author_required_custom_kinds)
            .map_err(map_store_err_to_refusal)?;
        journal
            .append(expected, &anchor, &[rec], |_| Ok(()))
            .map_err(map_store_err_to_refusal)?;
        Ok((sid, rec_dig))
    }

    /// Return all committed `FMT-STUDY-1` studies whose frozen roster lists `question`
    /// (optionally filtered to `horizon == lead` per B3D-LEAD-19a), stating the exact `Anchor`.
    pub fn studies_for(
        &self,
        question: QuestionId,
        lead: Option<Days>,
    ) -> Result<Anchored<Vec<(StudyId, StudyRecord)>>, Refusal> {
        let proj = self.build_index()?;
        Ok(proj.query(|states| {
            let Some(state) = states.get(&CELL_FCST) else {
                return Vec::new();
            };
            let mut matching: Vec<(StudyId, StudyRecord)> = state
                .studies
                .iter()
                .filter(|(_, s)| s.roster.iter().any(|(_, q)| *q == question))
                .map(|(id, s)| (*id, s.clone()))
                .collect();
            if let Some(h) = lead {
                // B3D-LEAD-19a: within any lane having multiple open studies, bind only to the
                // study whose horizon matches `lead`.
                matching.retain(|(_, s)| s.horizon == h);
            }
            matching
        }))
    }

    /// Resolve the open study listing `question` (honoring `lead: Option<Days>` per B3D-FINAL2-08)
    /// and populate a complete [`ForecastRecord`] (BD-277 §5.3, B3D-WP-08-66):
    ///
    /// - No open study listing `question` -> `FFOREST-REF-221` naming `fforest forecast lanes`.
    /// - `lead == None` with several open studies -> `FFOREST-REF-221` naming every `StudyId` and horizon.
    /// - `lead == Some(h)` with no study at horizon `h` -> `FFOREST-REF-221` naming `fforest forecast lanes`.
    #[allow(clippy::too_many_arguments)]
    pub fn fill_from_study(
        &self,
        question: &Question,
        dist: Representation,
        rule: RegistrationRule,
        baselines: Vec<ForecastId>,
        author: Principal,
        procedure: Digest32,
        info_set: InputManifestDigest,
        lead: Option<Days>,
    ) -> Result<ForecastRecord, Refusal> {
        self.fill_from_study_with_correction(
            question,
            dist,
            rule,
            baselines,
            author,
            procedure,
            CorrectionTag::Raw,
            info_set,
            lead,
        )
    }

    /// Same as [`Self::fill_from_study`], binding an explicit [`CorrectionTag`] into the
    /// record's structural [`SegmentKey`].
    #[allow(clippy::too_many_arguments)]
    pub fn fill_from_study_with_correction(
        &self,
        question: &Question,
        dist: Representation,
        rule: RegistrationRule,
        baselines: Vec<ForecastId>,
        author: Principal,
        procedure: Digest32,
        correction: CorrectionTag,
        info_set: InputManifestDigest,
        lead: Option<Days>,
    ) -> Result<ForecastRecord, Refusal> {
        let qid = question_id(question);
        let all_for_q = self.studies_for(qid, None)?.value;
        if all_for_q.is_empty() {
            return Err(Refusal::at(REF_221, "forecast.221/unrostered").expect("owned refusal 221"));
        }
        let chosen = match lead {
            Some(h) => {
                let mut at_h: Vec<_> = all_for_q
                    .into_iter()
                    .filter(|(_, s)| s.horizon == h)
                    .collect();
                if at_h.is_empty() {
                    return Err(
                        Refusal::at(REF_221, format!("forecast.221/lead={}", h.0))
                            .expect("owned refusal 221"),
                    );
                }
                at_h.remove(0).1
            }
            None => {
                if all_for_q.len() > 1 {
                    let pairs: Vec<String> = all_for_q
                        .iter()
                        .map(|(sid, s)| format!("{}={}d", &sid.0.to_hex()[..12], s.horizon.0))
                        .collect();
                    let loc = format!("forecast.221/ambiguous/{}", pairs.join(","));
                    return Err(Refusal::at(REF_221, loc).expect("owned refusal 221"));
                }
                all_for_q.into_iter().next().expect("nonempty").1
            }
        };

        Ok(ForecastRecord {
            question: qid,
            estimand: chosen.estimand.clone(),
            support: chosen.support.clone(),
            dist,
            info_set,
            rule,
            resolver: chosen.resolver.clone(),
            vintage: chosen.vintage,
            window: question.target_window(),
            scoring: chosen.scoring.clone(),
            baselines,
            author,
            segment: SegmentKey {
                family: chosen.family,
                estimand: chosen.estimand,
                lane: chosen.lane.clone(),
                region: chosen.region,
                horizon: chosen.horizon,
                procedure,
                correction,
            },
            world: self.world.clone(),
            lane: chosen.lane,
            status_p: None,
        })
    }

    /// A missing caller entry must not disable a known publication cutoff.
    /// Only recover per-question files for IDs in the journal. An interrupted
    /// writer can leave a file before the first registration. The legacy
    /// catalogue can also describe questions rostered before their first use.
    fn registration_questions(
        &self,
        index: &Projection<FcstIndexProjection>,
        ids: impl Iterator<Item = QuestionId>,
        supplied: Option<&BTreeMap<QuestionId, Question>>,
    ) -> Result<BTreeMap<QuestionId, Question>, Refusal> {
        let mut questions = BTreeMap::new();
        let mut missing = Vec::new();
        for id in ids.collect::<BTreeSet<_>>() {
            if let Some(q) = supplied.and_then(|known| known.get(&id)) {
                if question_id(q) != id {
                    return Err(Refusal::at(REF_218, "forecast.question.digest").expect("218"));
                }
                inputs::already_retained(self.base(), "questions", id.0, &q.p8_bytes())?;
                questions.insert(id, q.clone());
                continue;
            }
            let committed = index.query(|states| {
                states
                    .get(&CELL_FCST)
                    .is_some_and(|s| s.by_question.contains_key(&id))
            });
            if committed.value
                && let Some(q) = inputs::retained_question(self.base(), id)?
            {
                questions.insert(id, q);
            } else {
                missing.push(id);
            }
        }
        if !missing.is_empty() {
            let mut legacy = verbs::load_store_questions(self.base())?;
            for id in missing {
                if let Some(q) = legacy.remove(&id) {
                    inputs::already_retained(self.base(), "questions", id.0, &q.p8_bytes())?;
                    questions.insert(id, q);
                }
            }
        }
        Ok(questions)
    }

    /// Register a batch of forecasts (candidates + same-transaction baselines) atomically in
    /// `CELL-FCST` (BD-277, BD-278, BD-279).
    ///
    /// Strict guard order:
    /// `218 (encode/canonical/window=target)` → `239 (predictive law + Dirac CAS basis + status_p)`
    /// → `235 (author required)` → `224 (same-tx pairable baselines)` → `222 (strict/availability cutoff)`
    /// → `idempotency (same ForecastIds)` → `durable append (238 stale head)`.
    pub fn register(
        &mut self,
        batch: RegistrationBatch,
        expected: ExpectedHead,
    ) -> Result<Vec<ForecastId>, Refusal> {
        self.register_observed(batch, expected, |_| Ok(()))
    }

    /// Same as [`Self::register`], exposing `observe` on BD-060's 7 [`CommitPoint`] boundaries
    /// for crash-injection tests (BD-279).
    pub fn register_observed(
        &mut self,
        batch: RegistrationBatch,
        expected: ExpectedHead,
        observe: impl FnMut(CommitPoint) -> io::Result<()>,
    ) -> Result<Vec<ForecastId>, Refusal> {
        if batch.records.is_empty() {
            return Err(Refusal::at(REF_218, "forecast.register.empty_batch").expect("218"));
        }

        let mut cas = CasStore::open(&self.base)
            .map_err(|_| Refusal::at(REF_218, "forecast.register.cas_open").expect("218"))?;

        let index = self.build_index()?;
        let questions = self.registration_questions(
            &index,
            batch.records.iter().map(|r| r.question),
            Some(&batch.questions),
        )?;

        // Step 1 (218) + Step 2 (239): encode canonically, check window == target if question given,
        // and verify predictive law + Dirac CAS basis + status_p.
        let mut encoded: Vec<(ForecastId, Vec<u8>, &ForecastRecord)> =
            Vec::with_capacity(batch.records.len());
        for rec in &batch.records {
            let bytes = encode_v2(rec)?;
            if let Some(q) = questions.get(&rec.question)
                && rec.window != q.target_window()
            {
                return Err(
                    Refusal::at(REF_218, "forecast.register.window_differs_from_target")
                        .expect("218"),
                );
            }
            require_predictive_law_for_record(rec, |dig| cas.verify_tree(dig, 64 * 1024 * 1024).is_ok())?;
            let id = forecast_id(&bytes);
            encoded.push((id, bytes, rec));
        }

        // Step 4 (224): same-transaction pairable baselines (INV-FCST-4, BD-279).
        let id_refs: Vec<(ForecastId, &ForecastRecord)> =
            encoded.iter().map(|(id, _, r)| (*id, *r)).collect();
        baselines::check_same_tx_baselines(&id_refs)?;

        // Step 5 (222): G-FCST-1 registration timing checks (BD-278).
        if !matches!(self.world, WorldKind::Sim { .. }) && self.is_epoch_uninitialized() {
            return Err(
                Refusal::at(REF_222, "forecast.register.uninitialized_clock").expect("222"),
            );
        }
        let recorded = self.ledger_clock;
        for (_, _, rec) in &encoded {
            // Strict rule: recorded.hi must strictly precede target.lo (= window.lo).
            if rec.rule == RegistrationRule::Strict && recorded.hi >= *rec.window.lo() {
                return Err(
                    Refusal::at(REF_222, "forecast.register.strict_after_valid_start")
                        .expect("222"),
                );
            }
            // Availability & Strict: check BD-278's first_publication(question) over BD-880 imports.
            if let Some(q) = questions.get(&rec.question)
                && let Some(first_pub) = snapshot_import::first_publication(self, q)?
            {
                let available = first_pub.snapshot.published();
                if !counts(rec.rule, rec.window, available, recorded) {
                    return Err(
                        Refusal::at(REF_222, "forecast.register.after_first_publication")
                            .expect("222"),
                    );
                }
            }
        }

        // Step 6: Idempotency by body bytes (ForecastId): if every ForecastId in this batch is
        // already committed in CELL-FCST, return the existing ForecastIds without appending.
        let ids: Vec<_> = encoded.iter().map(|(id, _, _)| *id).collect();
        let (already_present, mut reused) = index
            .query(|states| {
                let mut reused = BTreeSet::new();
                let Some(state) = states.get(&CELL_FCST) else {
                    return (false, reused);
                };
                let known = &state.by_forecast_id;
                let mut seen = BTreeSet::new();
                for (id, rec) in &id_refs {
                    seen.insert(*id);
                    for b in &rec.baselines {
                        if !seen.contains(b) && known.contains_key(b) {
                            reused.insert(*b);
                        }
                    }
                }
                (ids.iter().all(|id| known.contains_key(id)), reused)
            })
            .value;
        if already_present {
            return Ok(ids);
        }
        if !reused.is_empty() {
            // Only an adjacent registration at the same clock could steal
            // a forward reference. Move just those baselines to the front.
            let prior = self
                .open_fcst_journal()?
                .records()
                .map_err(map_store_err_to_refusal)?;
            let mut ambiguous = BTreeSet::new();
            for r in prior.iter().rev().take_while(|r| {
                r.kind == RecordKind::Registration
                    && r.epoch == expected.epoch
                    && r.recorded == recorded
            }) {
                let bytes = cas
                    .get(r.body, 16 * 1024 * 1024)
                    .map_err(|_| Refusal::at(REF_218, "forecast.register.prior").expect("218"))?;
                let (id, _, boot) = decode_registration_body(&bytes)?;
                if boot.is_some() {
                    break;
                }
                if reused.remove(&id) {
                    ambiguous.insert(id);
                    if reused.is_empty() {
                        break;
                    }
                }
            }
            if !ambiguous.is_empty() {
                encoded.sort_by_key(|(id, _, _)| !ambiguous.contains(id));
            }
        }

        self.open_fcst_journal()?
            .check_write_admission()
            .map_err(map_store_err_to_refusal)?;
        if self.expected_head()? != expected {
            return Err(Refusal::at(
                fforest_core::refusal::REF_238,
                "forecast.register.changed_head",
            )
            .expect("238"));
        }
        for (id, q) in questions {
            inputs::retain(self.base(), "questions", id.0, &q.p8_bytes())?;
        }

        // Step 7: Store all bodies in CAS durably, build single CELL-FCST batch (enforcing 235),
        // and append atomically via CellJournal::append_observed.
        let mut ledger_records = Vec::with_capacity(encoded.len());
        let mut prev = expected.digest;
        for (seq, (_, bytes, rec)) in (expected.seq + 1..).zip(encoded.iter()) {
            let obj = cas
                .put_bytes(bytes)
                .map_err(|_| Refusal::at(REF_218, "forecast.register.cas_put").expect("218"))?;
            let lr = LedgerRecord {
                cell: CELL_FCST,
                epoch: expected.epoch,
                seq,
                prev,
                body: obj.root,
                cites: Vec::new(),
                kind: RecordKind::Registration,
                author: Some(rec.author.clone()),
                recorded,
            };
            check_author_required(&lr, &self.options.author_required_custom_kinds)
                .map_err(map_store_err_to_refusal)?;
            prev = record_digest(&lr)
                .map_err(|_| Refusal::at(REF_218, "forecast.register.rec_digest").expect("218"))?;
            ledger_records.push(lr);
        }

        let mut journal = self.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        journal
            .append_observed(expected, &anchor, &ledger_records, |_| Ok(()), observe)
            .map_err(map_store_err_to_refusal)?;

        Ok(ids)
    }

    /// Attempt to append a raw `LedgerRecord` to `CELL-FCST` with explicit G-LEDGER (`235`)
    /// and INV-FCST-2 (`223`: `Amend`/`Supersede` targeting a `Registration` record) guards.
    pub fn append_raw_guarded(
        &mut self,
        record: LedgerRecord,
        expected: ExpectedHead,
    ) -> Result<Digest32, Refusal> {
        check_author_required(&record, &self.options.author_required_custom_kinds)
            .map_err(map_store_err_to_refusal)?;

        if matches!(record.kind, RecordKind::Amend | RecordKind::Supersede) {
            let journal = self.open_fcst_journal()?;
            let existing = journal.records().map_err(map_store_err_to_refusal)?;
            let reg_digests: BTreeSet<Digest32> = existing
                .iter()
                .filter(|r| r.kind == RecordKind::Registration)
                .filter_map(|r| record_digest(r).ok())
                .collect();
            if record.cites.iter().any(|c| reg_digests.contains(c)) {
                return Err(
                    Refusal::at(REF_223, "forecast.amend.registration_immutable").expect("223"),
                );
            }
        }

        let mut journal = self.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let dig = record_digest(&record)
            .map_err(|_| Refusal::at(REF_218, "forecast.raw.rec_digest").expect("218"))?;
        journal
            .append(expected, &anchor, &[record], |_| Ok(()))
            .map_err(map_store_err_to_refusal)?;
        Ok(dig)
    }

    /// Any request to replace/amend the body of an existing registered forecast refuses
    /// `FFOREST-REF-223 ForecastAmendmentForbidden` (exit 6) before touching any segment bytes.
    pub fn amend_forecast(
        &mut self,
        target: ForecastId,
        _replacement_body: &[u8],
        _expected: ExpectedHead,
    ) -> Result<(), Refusal> {
        let _ = target;
        Err(Refusal::at(REF_223, "forecast.amend.body_replace_forbidden").expect("223"))
    }

    /// Return the first committed candidate (`lowest seq`, INV-FCST-2) for `(study, question,
    /// procedure)` via a rebuildable BD-064 projection stating its exact `Anchor`.
    pub fn scored_candidate(
        &self,
        study: StudyId,
        question: QuestionId,
        procedure: Digest32,
    ) -> Result<Anchored<Option<ForecastId>>, Refusal> {
        let proj = self.build_index()?;
        Ok(proj.query(|states| {
            let state = states.get(&CELL_FCST)?;
            let study_rec = state.studies.get(&study)?;
            if !study_rec.roster.iter().any(|(_, q)| *q == question) {
                return None;
            }
            state
                .registrations
                .iter()
                .filter(|r| {
                    r.record.question == question
                        && r.record.segment.procedure == procedure
                        && !is_baseline_author(&r.record.author)
                })
                .min_by_key(|r| r.seq)
                .map(|r| r.id)
        }))
    }

    /// Mint the `Elicited` leaf capability (`TransformCap::leaf`, B3D-WP-01a-55) strictly for a
    /// committed forecast registration in `CELL-FCST`. Returns `Ok(None)` for any unknown id.
    pub fn prior_cap(&self, id: &ForecastId) -> Result<Option<TransformCap>, Refusal> {
        let proj = self.build_index()?;
        let exists = proj.query(|states| {
            states
                .get(&CELL_FCST)
                .is_some_and(|s| s.by_forecast_id.contains_key(id))
        });
        if exists.value {
            Ok(Some(TransformCap::leaf(
                id.0,
                EvidenceClass::Elicited,
                false,
            )))
        } else {
            Ok(None)
        }
    }

    /// Read view joining the committed [`ForecastRecord`], its `RecordRef`, its covering witness
    /// digest, and its computed read-time [`eligibility::Eligibility`] (BD-277, BD-282).
    pub fn view(
        &self,
        id: ForecastId,
        earliest_available_lo: Option<ForestTime>,
        info_sets: &eligibility::InfoSetSnapshots,
    ) -> Result<Option<ForecastView>, Refusal> {
        let journal = self.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let records = journal.records().map_err(map_store_err_to_refusal)?;
        let cas = CasStore::open(&self.base)
            .map_err(|_| Refusal::at(REF_218, "forecast.view.cas_open").expect("218"))?;

        for rec in &records {
            if rec.kind != RecordKind::Registration {
                continue;
            }
            let bytes = cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.view.cas_body").expect("218"))?;
            let (fid, parsed, _) = decode_registration_body(&bytes)?;
            if fid != id {
                continue;
            }
            let dig = record_digest(rec)
                .map_err(|_| Refusal::at(REF_218, "forecast.view.rec_digest").expect("218"))?;
            let elig_report = eligibility::EligibilityReader::new(
                self,
                &records,
                &cas,
                eligibility::Availability::Caller(earliest_available_lo),
                info_sets,
            )
            .report(rec.seq)?;
            if journal.anchor().map_err(map_store_err_to_refusal)? != anchor {
                return Err(Refusal::at(REF_218, "forecast.view.changed_anchor").expect("218"));
            }
            return Ok(Some(ForecastView {
                record: parsed,
                id,
                record_ref: RegistryRecordRef {
                    cell: CELL_FCST,
                    seq: rec.seq,
                    at: rec.recorded,
                    digest: dig,
                },
                witness: elig_report.witness,
                gate_eligible: elig_report.eligibility,
                anchor,
            }));
        }
        Ok(None)
    }

    /// Build a fresh disposable BD-064 [`Projection<FcstIndexProjection>`] anchored at the current
    /// committed `CELL-FCST` head (INV-LEDGER-3).
    pub fn build_index(&self) -> Result<Projection<FcstIndexProjection>, Refusal> {
        let journal = self.open_fcst_journal()?;
        let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
        let source =
            ProjectionSource::open(&self.base, self.world.clone(), ProjectionLimits::default())
                .map_err(|_| Refusal::at(REF_218, "forecast.index.open").expect("218"))?;
        Projection::<FcstIndexProjection>::build(&source, &anchor)
            .map_err(|_| Refusal::at(REF_218, "forecast.index.build").expect("218"))
    }
}

pub(crate) fn map_store_err_to_refusal(err: StoreError) -> Refusal {
    if let Ok(Some(r)) = err.as_refusal() {
        return r;
    }
    let code = err.code().unwrap_or(REF_218);
    if code == REF_235 {
        return Refusal::at(REF_235, "ledger.author.missing").expect("owned refusal 235");
    }
    Refusal::at(code, "forecast.ledger.store")
        .unwrap_or_else(|_| Refusal::at(RefusalCode(218), "forecast.ledger.store").expect("218"))
}

// ------------------------------------------------------------------------------------------------ BD-064 Disposable Projection (INV-LEDGER-3)

#[derive(Clone, Debug, PartialEq)]
pub struct IndexedRegistration {
    pub seq: u64,
    pub id: ForecastId,
    pub record: ForecastRecord,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FcstIndexState {
    pub last_seq: u64,
    pub by_forecast_id: BTreeMap<ForecastId, u64>,
    pub by_question: BTreeMap<QuestionId, Vec<ForecastId>>,
    pub registrations: Vec<IndexedRegistration>,
    pub studies: BTreeMap<StudyId, StudyRecord>,
}

impl Canonical for FcstIndexState {
    fn to_value(&self) -> Value {
        Value::object([
            (
                "by_forecast_id",
                Value::Array(
                    self.by_forecast_id
                        .iter()
                        .map(|(id, seq)| Value::Array(vec![id.to_value(), seq.to_value()]))
                        .collect(),
                ),
            ),
            (
                "by_question",
                Value::Array(
                    self.by_question
                        .iter()
                        .map(|(q, ids)| Value::Array(vec![q.to_value(), ids.to_value()]))
                        .collect(),
                ),
            ),
            ("last_seq", self.last_seq.to_value()),
            (
                "studies",
                Value::Array(
                    self.studies
                        .keys()
                        .map(|sid| sid.to_value())
                        .collect(),
                ),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(
            value,
            &["by_forecast_id", "by_question", "last_seq", "studies"],
        )?;
        let last_seq = u64::from_value(value.get("last_seq").expect("checked"))?;
        Ok(Self {
            last_seq,
            ..Self::default()
        })
    }
}

/// BD-064 [`CellProjection`] building disposable, anchor-stating forecast and study lookups
/// over `CELL-FCST` (INV-LEDGER-3).
pub struct FcstIndexProjection;

impl CellProjection for FcstIndexProjection {
    type State = FcstIndexState;
    const NAME: &'static str = "forecast-registry/v1";

    fn initial(_cell: LedgerCell) -> Self::State {
        FcstIndexState::default()
    }

    fn apply(
        state: &mut Self::State,
        record: &LedgerRecord,
        body: &[u8],
    ) -> Result<(), ProjectionError> {
        state.last_seq = record.seq;
        if record.cell != CELL_FCST {
            return Ok(());
        }
        match record.kind {
            RecordKind::Registration => {
                let (fid, fcst, _) = decode_registration_body(body)
                    .map_err(|e| ProjectionError::Reducer(format!("invalid forecast body: {e}")))?;
                state.by_forecast_id.entry(fid).or_insert(record.seq);
                state
                    .by_question
                    .entry(fcst.question)
                    .or_default()
                    .push(fid);
                state.registrations.push(IndexedRegistration {
                    seq: record.seq,
                    id: fid,
                    record: fcst,
                });
            }
            RecordKind::Custom(k) if k == CUSTOM_STUDY_REGISTRATION => {
                let study = decode_study(body)
                    .map_err(|e| ProjectionError::Reducer(format!("invalid study body: {e}")))?;
                let sid = study
                    .id()
                    .map_err(|e| ProjectionError::Reducer(format!("invalid study id: {e}")))?;
                state.studies.entry(sid).or_insert(study);
            }
            _ => {}
        }
        Ok(())
    }
}
