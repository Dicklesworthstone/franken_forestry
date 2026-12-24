//! §10.6 S1 `InvestigationCase` (`FMT-INVCASE-1`) ledger automaton over `CELL-FCST` and
//! `CELL-CLAIM` (`BD-276`, `B3D-WP-08-24`, `B3D-WP-08-59`, `B3D-WP-08-60`, `B3D-WP-08-61`,
//! `B3D-WP-08-62`, `B3D-WP-02b-26`, `B3D-LEAD-22f`).
//!
//! Stores no persisted S1-only types (`B3D-WP-08-01`): every committed transition body is a
//! K4 `FMT-INVCASE-1` `InvCaseRecord` (`RecordKind::Investigation` in `CELL-FCST`), closes
//! consume ONLY BD-063 `humanact::verify` (`VerifiedHumanAct`) covered by a verified BD-068
//! `FMT-WITNESS-1` receipt (`HarnessVirtual` in `Sim`, `GitReceive` outside `Sim`), and
//! `HypothesisAdded` debits `catch_all` via BD-048 `FloorTable` + BD-050 `derive` + BD-045
//! `assess` with `RecordKind::Supersede` in `CELL-CLAIM`.

use crate::cas::CasStore;
use crate::humanact::{self, HumanActBody, HumanKeys};
use crate::ledger::store::{CellJournal, CommitPoint, StoreError, StoreOptions};
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use crate::projection::Anchored;
use crate::witness::{self, HeadSource, WitnessError, WitnessKeys, WitnessKind, WitnessReceipt};
use fforest_claim::claim::assess::{AssessAt, AssessEvidence, ClaimAssessment, StateFacts, assess};
use fforest_claim::claim::codec::{DecodedClaim, decode as decode_claim, encode_v2 as encode_claim_v2};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::Additivity;
use fforest_claim::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, TransformCap};
use fforest_claim::derive::{
    AssessmentContext, DeriveInput, DeriveSpec, Transform, TransformKind, VerbScope, derive,
};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::uu::{FloorTable, UuTerm};
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Value, obj, require_fields};
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, CELL_CLAIM, CELL_FCST, CaseId, ClaimId, Digest32, HumanActId, MemberId, PolicyDigest,
    Principal, RoleId, SubjectRef, Url, VerbId, WitnessDigest, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{
    REF_110, REF_218, REF_235, REF_238, REF_247, REF_325, REF_330, REF_490, Refusal,
};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{DistSpec, EvidenceClass, ExactQty, Interval, MeasUnit, QtySpec, Ratio, ValidityBox};
use fforest_verify::forecast::{
    AlarmCandidate, CLOSE_ACT_NAME, CaseDisposition, CloseContext, Correction, InvCaseRecord,
    InvestigationCase, InvestigationState, MonitorKey, ProbeRef, SegmentKey, StudyPurpose,
    add_probe, close_case, decode_invcase_record, encode_correction, encode_invcase_record,
    invcase_record_digest, open_case, open_missing_case_refusal, rearm_case, scan_alarms,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

/// `RecordKind::Supersede` CAS body linking an old claim to its superseding claim or withdrawal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupersedeRecordBody {
    pub old_claim: ClaimId,
    pub new_claim: Option<ClaimId>,
    pub case_id: CaseId,
    pub reason: String,
}

impl Canonical for SupersedeRecordBody {
    fn to_value(&self) -> Value {
        obj([
            ("case_id", self.case_id.to_value()),
            ("new_claim", self.new_claim.to_value()),
            ("old_claim", self.old_claim.to_value()),
            ("reason", Value::str(&self.reason)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        require_fields(value, &["case_id", "new_claim", "old_claim", "reason"])?;
        Ok(Self {
            old_claim: ClaimId::from_value(value.get("old_claim").expect("checked"))?,
            new_claim: Option::<ClaimId>::from_value(value.get("new_claim").expect("checked"))?,
            case_id: CaseId::from_value(value.get("case_id").expect("checked"))?,
            reason: value
                .get("reason")
                .and_then(Value::as_str)
                .ok_or_else(|| canonical::Error::new(0, "reason string"))?
                .to_owned(),
        })
    }
}

/// Result of closing an `Open` `InvestigationCase` on S1.
#[derive(Clone, Debug, PartialEq)]
pub struct CloseOutcome {
    pub case_record_digest: Digest32,
    pub human_act_id: HumanActId,
    pub fcst_head_seq: u64,
    pub fcst_head_digest: Digest32,
    pub superseded_claims: Vec<ClaimId>,
    pub derived_catch_all: Option<(Claim, ClaimAssessment)>,
    pub correction_claim: Option<(ClaimId, Digest32)>,
}

/// Inputs for `InvestigationStore::close` / `close_observed`.
pub struct S1CloseRequest<'a> {
    pub case_id: CaseId,
    pub caller: &'a Principal,
    pub human_act_body: Option<&'a HumanActBody>,
    pub human_keys: &'a HumanKeys,
    pub disposition: CaseDisposition,
    pub study_purpose: StudyPurpose,
    pub registered_members: &'a BTreeSet<MemberId>,
    pub correction_detail: Option<&'a Correction>,
    pub expected_fcst_head: ExpectedHead,
    pub recorded_at: ForestTime,
}

fn family_tag(family: &MeasurandFamily) -> &'static str {
    match family {
        MeasurandFamily::World => "World",
        MeasurandFamily::Contract { .. } => "Contract",
        MeasurandFamily::Counterfactual { .. } => "Counterfactual",
        MeasurandFamily::PopulationEffect { .. } => "PopulationEffect",
        MeasurandFamily::ModelContrast { .. } => "ModelContrast",
    }
}

fn map_store_err(err: StoreError) -> Refusal {
    if let Ok(Some(r)) = err.as_refusal() {
        return r;
    }
    if err.code() == Some(REF_238) {
        return Refusal::at(REF_238, "forecast.investigate.stale_head").expect("238");
    }
    if err.code() == Some(REF_235) {
        return Refusal::at(REF_235, "forecast.investigate.missing_principal").expect("235");
    }
    Refusal::at(REF_218, "forecast.investigate.store").expect("218")
}

fn make_recorded_bounds(at: ForestTime) -> Result<TimeBounds, Refusal> {
    TimeBounds::new(
        at,
        at,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .map_err(|_| Refusal::at(REF_110, "forecast.investigate.time").expect("110"))
}

fn default_state_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn r330_close_human_only() -> Refusal {
    Refusal::builder_at(REF_330, "forecast.investigate.close.human_only")
        .expect("owned 330")
        .role_required(RoleId("human".into()), VerbId(CLOSE_ACT_NAME.into()))
        .expect("valid role")
        .build()
        .expect("valid 330")
}

struct JournalHeadSource<'a> {
    journal: &'a CellJournal,
}

impl HeadSource for JournalHeadSource<'_> {
    fn validate_anchor(&self, anchor: &Anchor) -> Result<(), WitnessError> {
        let records = self
            .journal
            .records()
            .map_err(|e| WitnessError::dangling("b", e.to_string()))?;
        for &(cell, seq, dig) in anchor.rows() {
            if cell != CELL_FCST {
                continue;
            }
            if seq == 0 {
                if dig != Digest32([0; 32]) {
                    return Err(WitnessError::dangling("b", "non-zero genesis digest"));
                }
                continue;
            }
            let Some(rec) = records.iter().find(|r| r.seq == seq) else {
                return Err(WitnessError::dangling(
                    "b",
                    format!("CELL-FCST seq {seq} not committed"),
                ));
            };
            let rd = record_digest(rec)
                .map_err(|e| WitnessError::digest_mismatch("b", e.to_string()))?;
            if rd != dig {
                return Err(WitnessError::dangling(
                    "b",
                    format!("CELL-FCST seq {seq} digest mismatch"),
                ));
            }
        }
        Ok(())
    }
}

/// S1 `InvestigationStore` backed by real `CELL-FCST` (`LedgerCell(3)`), `CELL-CLAIM`
/// (`LedgerCell(1)`), and `CasStore`.
pub struct InvestigationStore {
    base: PathBuf,
    world: WorldKind,
    options: StoreOptions,
    fcst: CellJournal,
    claims: CellJournal,
    cas: CasStore,
    floors: FloorTable,
    witness_remote: String,
    witness_keys: WitnessKeys,
    segment_catch_all: BTreeMap<SegmentKey, ClaimId>,
    policy: PolicyDigest,
}

impl InvestigationStore {
    pub fn open(
        base: impl AsRef<Path>,
        world: WorldKind,
        options: StoreOptions,
    ) -> Result<Self, Refusal> {
        let base_path = base.as_ref().to_path_buf();
        let mut fcst =
            CellJournal::open(&base_path, CELL_FCST, world.clone(), options.clone())
                .map_err(map_store_err)?;
        if fcst.head().map_err(map_store_err)?.is_none() {
            fcst.genesis().map_err(map_store_err)?;
        }
        let mut claims =
            CellJournal::open(&base_path, CELL_CLAIM, world.clone(), options.clone())
                .map_err(map_store_err)?;
        if claims.head().map_err(map_store_err)?.is_none() {
            claims.genesis().map_err(map_store_err)?;
        }
        let cas = CasStore::open(&base_path)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_open").expect("218"))?;
        let floors = FloorTable::load(b"")
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.floors_default").expect("218"))?;
        let witness_keys = WitnessKeys::from_rows(Vec::new())
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.witness_keys").expect("218"))?;
        Ok(Self {
            base: base_path,
            world,
            options,
            fcst,
            claims,
            cas,
            floors,
            witness_remote: "origin".to_owned(),
            witness_keys,
            segment_catch_all: BTreeMap::new(),
            policy: PolicyDigest(Digest32::derive(
                "FMT-INVCASE-1/policy",
                b"default-investigation-policy",
            )),
        })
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

    pub fn open_existing(
        base: impl AsRef<Path>,
        world: WorldKind,
        options: StoreOptions,
    ) -> Result<Self, Refusal> {
        let base_path = base.as_ref().to_path_buf();
        let fcst = CellJournal::open(&base_path, CELL_FCST, world.clone(), options.clone())
            .map_err(map_store_err)?;
        let claims = CellJournal::open(&base_path, CELL_CLAIM, world.clone(), options.clone())
            .map_err(map_store_err)?;
        let cas = CasStore::open(&base_path)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_open").expect("218"))?;
        let floors = FloorTable::load(b"")
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.floors_default").expect("218"))?;
        let witness_keys = WitnessKeys::from_rows(Vec::new())
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.witness_keys").expect("218"))?;
        Ok(Self {
            base: base_path,
            world,
            options,
            fcst,
            claims,
            cas,
            floors,
            witness_remote: "origin".to_owned(),
            witness_keys,
            segment_catch_all: BTreeMap::new(),
            policy: PolicyDigest(Digest32::derive(
                "FMT-INVCASE-1/policy",
                b"default-investigation-policy",
            )),
        })
    }

    pub fn set_floors(&mut self, refclass_toml: &[u8]) -> Result<(), Refusal> {
        self.floors = FloorTable::load(refclass_toml)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.refclass_toml").expect("218"))?;
        Ok(())
    }

    pub fn set_witness_config(&mut self, remote: impl Into<String>, keys: WitnessKeys) {
        self.witness_remote = remote.into();
        self.witness_keys = keys;
    }

    pub fn register_segment_catch_all(&mut self, segment: SegmentKey, claim: ClaimId) {
        self.segment_catch_all.insert(segment, claim);
    }

    pub fn fcst_expected_head(&self) -> Result<ExpectedHead, Refusal> {
        Ok(self
            .fcst
            .head()
            .map_err(map_store_err)?
            .expect("genesis exists")
            .expected())
    }

    pub fn claim_expected_head(&self) -> Result<ExpectedHead, Refusal> {
        Ok(self
            .claims
            .head()
            .map_err(map_store_err)?
            .expect("genesis exists")
            .expected())
    }

    pub fn current_anchor(&self) -> Result<Anchor, Refusal> {
        let fh = self
            .fcst
            .head()
            .map_err(map_store_err)?
            .expect("fcst genesis");
        let ch = self
            .claims
            .head()
            .map_err(map_store_err)?
            .expect("claim genesis");
        Anchor::new(vec![
            (CELL_CLAIM, ch.seq(), ch.digest()),
            (CELL_FCST, fh.seq(), fh.digest()),
        ])
        .map_err(|_| Refusal::at(REF_218, "forecast.investigate.anchor").expect("218"))
    }

    /// Commit a `Claim` to `CELL-CLAIM` (for test/fixture setup of catch-all or input claims).
    pub fn commit_claim(
        &mut self,
        claim: &Claim,
        author: Principal,
        recorded_at: ForestTime,
    ) -> Result<ClaimId, Refusal> {
        let bytes = encode_claim_v2(claim)?;
        let body = self
            .cas
            .put_bytes(&bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_claim").expect("218"))?
            .root;
        let expected = self.claim_expected_head()?;
        let rec = LedgerRecord {
            cell: CELL_CLAIM,
            epoch: expected.epoch,
            seq: expected.seq + 1,
            prev: expected.digest,
            body,
            cites: Vec::new(),
            kind: RecordKind::ClaimCommit,
            author: Some(author),
            recorded: make_recorded_bounds(recorded_at)?,
        };
        let anchor = self.current_anchor()?;
        self.claims
            .append(expected, &anchor, &[rec], |_| Ok(()))
            .map_err(map_store_err)?;
        Ok(claim.id)
    }

    /// Look up a committed `FMT-CLAIM-2` claim in `CELL-CLAIM` by `ClaimId`.
    pub fn read_claim(&self, id: ClaimId) -> Result<Option<(Claim, Vec<u8>)>, Refusal> {
        let records = self.claims.records().map_err(map_store_err)?;
        for rec in &records {
            if rec.kind != RecordKind::ClaimCommit {
                continue;
            }
            let bytes = self
                .cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_get_claim").expect("218"))?;
            if let Ok(DecodedClaim::V2(c)) = decode_claim(&bytes)
                && c.id == id
            {
                return Ok(Some((c, bytes)));
            }
        }
        Ok(None)
    }

    /// Read all committed `RecordKind::Supersede` bodies from `CELL-CLAIM`.
    pub fn list_supersedes(&self) -> Result<Vec<SupersedeRecordBody>, Refusal> {
        let records = self.claims.records().map_err(map_store_err)?;
        let mut out = Vec::new();
        for rec in &records {
            if rec.kind != RecordKind::Supersede {
                continue;
            }
            let bytes = self
                .cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_get_sup").expect("218"))?;
            let val = canonical::decode(&bytes)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.sup_decode").expect("218"))?;
            let body = SupersedeRecordBody::from_value(&val)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.sup_schema").expect("218"))?;
            out.push(body);
        }
        Ok(out)
    }

    /// Commit a `FMT-WITNESS-1` receipt record to `CELL-FCST` covering an anchor.
    /// Verifies the receipt before appending (`HarnessVirtual` in `Sim`, `GitReceive` outside `Sim`).
    pub fn record_witness_receipt(
        &mut self,
        receipt: &WitnessReceipt,
        recorded_at: ForestTime,
    ) -> Result<WitnessDigest, Refusal> {
        let required_kind = if matches!(self.world, WorldKind::Sim { .. }) {
            WitnessKind::HarnessVirtual
        } else {
            WitnessKind::GitReceive
        };
        if receipt.witness != required_kind {
            return Err(Refusal::at(REF_247, "forecast.investigate.witness.kind").expect("247"));
        }
        let heads = JournalHeadSource { journal: &self.fcst };
        let wdig = witness::verify(receipt, &self.witness_remote, &heads, &self.witness_keys)
            .map_err(|e| {
                e.as_refusal()
                    .unwrap_or_else(|_| Refusal::at(REF_218, "forecast.investigate.witness").expect("218"))
            })?;
        let raw = witness::encode(receipt)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.witness_encode").expect("218"))?;
        let body = self
            .cas
            .put_bytes(&raw)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_witness").expect("218"))?
            .root;
        let expected = self.fcst_expected_head()?;
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq: expected.seq + 1,
            prev: expected.digest,
            body,
            cites: Vec::new(),
            kind: RecordKind::Witness,
            author: None,
            recorded: make_recorded_bounds(recorded_at)?,
        };
        let anchor = self.current_anchor()?;
        self.fcst
            .append(expected, &anchor, &[rec], |_| Ok(()))
            .map_err(map_store_err)?;
        Ok(wdig)
    }

    /// Scan committed `CELL-FCST` records and build the latest `FMT-INVCASE-1` view per `CaseId`.
    /// Enforces B3D-WP-08-59: a `Closed` record reads as `Closed` ONLY once its `CELL-FCST` seq
    /// is covered by a verified `FMT-WITNESS-1` receipt (`HarnessVirtual` in `Sim`, `GitReceive`
    /// outside `Sim`); before that witness receipt exists, the case continues to read `Open`.
    fn scan_state(
        &self,
    ) -> Result<BTreeMap<CaseId, (InvCaseRecord, Digest32, u64)>, Refusal> {
        let records = self.fcst.records().map_err(map_store_err)?;
        let required_kind = if matches!(self.world, WorldKind::Sim { .. }) {
            WitnessKind::HarnessVirtual
        } else {
            WitnessKind::GitReceive
        };
        let heads = JournalHeadSource { journal: &self.fcst };
        let mut max_witnessed_seq: u64 = 0;
        for rec in &records {
            if rec.kind != RecordKind::Witness {
                continue;
            }
            let raw = self
                .cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_get_witness").expect("218"))?;
            if let Ok(wrec) = witness::decode(&raw)
                && wrec.witness == required_kind
                && witness::verify(&wrec, &self.witness_remote, &heads, &self.witness_keys).is_ok()
                && let Some((wseq, _)) = wrec.head.seq_of(CELL_FCST)
                && wseq > max_witnessed_seq
            {
                max_witnessed_seq = wseq;
            }
        }

        let mut latest: BTreeMap<CaseId, (InvCaseRecord, Digest32, u64)> = BTreeMap::new();
        for rec in &records {
            if rec.kind != RecordKind::Investigation {
                continue;
            }
            let bytes = self
                .cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_get_inv").expect("218"))?;
            let inv = decode_invcase_record(&bytes)?;
            let dig = invcase_record_digest(&inv)?;
            // Witness visibility rule (B3D-WP-08-59): a Closed transition is not visible as
            // Closed until its seq is covered by a verified FMT-WITNESS-1 receipt.
            if inv.case.state == InvestigationState::Closed && rec.seq > max_witnessed_seq {
                continue;
            }
            latest.insert(inv.case.id, (inv, dig, rec.seq));
        }
        Ok(latest)
    }

    /// Raw latest committed `FMT-INVCASE-1` per `CaseId` (including unwitnessed closes for
    /// `prev` chaining and crash-recovery idempotency).
    fn scan_raw_latest(&self) -> Result<BTreeMap<CaseId, (InvCaseRecord, Digest32, u64)>, Refusal> {
        let records = self.fcst.records().map_err(map_store_err)?;
        let mut latest: BTreeMap<CaseId, (InvCaseRecord, Digest32, u64)> = BTreeMap::new();
        for rec in &records {
            if rec.kind != RecordKind::Investigation {
                continue;
            }
            let bytes = self
                .cas
                .get(rec.body, 16 * 1024 * 1024)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_get_inv").expect("218"))?;
            let inv = decode_invcase_record(&bytes)?;
            let dig = invcase_record_digest(&inv)?;
            latest.insert(inv.case.id, (inv, dig, rec.seq));
        }
        Ok(latest)
    }

    /// Commit newly alarmed cases from `scan_alarms` in one `CELL-FCST` batch (B3D-WP-08-61).
    pub fn commit_alarms(
        &mut self,
        settlement: Digest32,
        candidates: &[AlarmCandidate],
        registrar: &Principal,
        expected: ExpectedHead,
        recorded_at: ForestTime,
    ) -> Result<Vec<CaseId>, Refusal> {
        let existing_map = self.scan_raw_latest()?;
        let existing_keys: BTreeSet<MonitorKey> = existing_map
            .values()
            .map(|(r, _, _)| r.case.key.clone())
            .collect();
        let new_cases = scan_alarms(settlement, candidates, &existing_keys, registrar);
        if new_cases.is_empty() {
            return Ok(Vec::new());
        }

        // Link epoch+1 alarm's `prev` to the rearmed previous epoch's last record if present (B3D-WP-08-60).
        let mut prev_by_key: BTreeMap<MonitorKey, Digest32> = BTreeMap::new();
        for (r, dig, _) in existing_map.values() {
            prev_by_key.insert(r.case.key.clone(), *dig);
        }

        let mut records_to_commit = Vec::with_capacity(new_cases.len());
        let mut ids = Vec::with_capacity(new_cases.len());
        let mut prev_rec_dig = expected.digest;
        let recorded = make_recorded_bounds(recorded_at)?;

        for (offset, c) in new_cases.into_iter().enumerate() {
            let prev_inv_dig = if c.key.epoch > 0 {
                let mut prev_k = c.key.clone();
                prev_k.epoch -= 1;
                prev_by_key.get(&prev_k).copied()
            } else {
                None
            };
            let inv_rec = InvCaseRecord {
                version: 1,
                case: c.clone(),
                prev: prev_inv_dig,
            };
            let bytes = encode_invcase_record(&inv_rec)?;
            let body = self
                .cas
                .put_bytes(&bytes)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_inv").expect("218"))?
                .root;
            let lrec = LedgerRecord {
                cell: CELL_FCST,
                epoch: expected.epoch,
                seq: expected.seq + (offset as u64) + 1,
                prev: prev_rec_dig,
                body,
                cites: Vec::new(),
                kind: RecordKind::Investigation,
                author: Some(registrar.clone()),
                recorded,
            };
            prev_rec_dig = record_digest(&lrec)
                .map_err(|_| Refusal::at(REF_218, "forecast.investigate.rec_digest").expect("218"))?;
            ids.push(c.id);
            records_to_commit.push(lrec);
        }

        let anchor = self.current_anchor()?;
        self.fcst
            .append(expected, &anchor, &records_to_commit, |_| Ok(()))
            .map_err(map_store_err)?;
        Ok(ids)
    }

    /// `Alarmed -> Open` (idempotent; any principal). Binds `catch_all` from the segment's
    /// registered catch-all claim (or `None` if unregistered; B3D-WP-08-62).
    pub fn open_case(
        &mut self,
        id: CaseId,
        opener: Principal,
        expected: ExpectedHead,
        recorded_at: ForestTime,
    ) -> Result<(InvestigationCase, Digest32), Refusal> {
        let map = self.scan_state()?;
        let Some((cur_rec, cur_dig, _)) = map.get(&id) else {
            return Err(open_missing_case_refusal());
        };
        let catch_all = self.segment_catch_all.get(&cur_rec.case.key.segment).copied();
        let (next_case, transitioned) = open_case(&cur_rec.case, opener.clone(), catch_all)?;
        if !transitioned {
            return Ok((next_case, *cur_dig));
        }
        let inv_rec = InvCaseRecord {
            version: 1,
            case: next_case.clone(),
            prev: Some(*cur_dig),
        };
        let bytes = encode_invcase_record(&inv_rec)?;
        let dig = invcase_record_digest(&inv_rec)?;
        let body = self
            .cas
            .put_bytes(&bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_open").expect("218"))?
            .root;
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq: expected.seq + 1,
            prev: expected.digest,
            body,
            cites: Vec::new(),
            kind: RecordKind::Investigation,
            author: Some(opener),
            recorded: make_recorded_bounds(recorded_at)?,
        };
        let anchor = self.current_anchor()?;
        self.fcst
            .append(expected, &anchor, &[rec], |_| Ok(()))
            .map_err(map_store_err)?;
        Ok((next_case, dig))
    }

    /// Attach a typed `ProbeRef` while `Open` (appends one `FMT-INVCASE-1` record).
    pub fn add_probe(
        &mut self,
        id: CaseId,
        probe: ProbeRef,
        committer: Option<&Principal>,
        expected: ExpectedHead,
        recorded_at: ForestTime,
    ) -> Result<(InvestigationCase, Digest32), Refusal> {
        let map = self.scan_state()?;
        let Some((cur_rec, cur_dig, _)) = map.get(&id) else {
            return Err(open_missing_case_refusal());
        };
        let next_case = add_probe(&cur_rec.case, probe, committer)?;
        let inv_rec = InvCaseRecord {
            version: 1,
            case: next_case.clone(),
            prev: Some(*cur_dig),
        };
        let bytes = encode_invcase_record(&inv_rec)?;
        let dig = invcase_record_digest(&inv_rec)?;
        let body = self
            .cas
            .put_bytes(&bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_probe").expect("218"))?
            .root;
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq: expected.seq + 1,
            prev: expected.digest,
            body,
            cites: Vec::new(),
            kind: RecordKind::Investigation,
            author: committer.cloned(),
            recorded: make_recorded_bounds(recorded_at)?,
        };
        let anchor = self.current_anchor()?;
        self.fcst
            .append(expected, &anchor, &[rec], |_| Ok(()))
            .map_err(map_store_err)?;
        Ok((next_case, dig))
    }

    /// Close an `Open` `InvestigationCase` through a verified BD-063 `HumanAct` (`VerifiedHumanAct`).
    pub fn close(&mut self, req: S1CloseRequest<'_>) -> Result<CloseOutcome, Refusal> {
        self.close_observed(req, |_| Ok(()))
    }

    /// Crash-testable close path with `CellJournal::append_observed` hook on `CELL-FCST` commit
    /// boundaries (enables `crash_atomic_close` over every `CommitPoint`).
    pub fn close_observed(
        &mut self,
        req: S1CloseRequest<'_>,
        mut observe_fcst: impl FnMut(CommitPoint) -> io::Result<()>,
    ) -> Result<CloseOutcome, Refusal> {
        // 1. Non-Human caller refuses 330/exit 7 BEFORE touching any ledger cell.
        if !matches!(req.caller, Principal::Human { .. }) {
            return Err(r330_close_human_only());
        }
        // 2. Real-world HumanAct gate refuses 325 before any key check (OPEN-AUTH-1).
        if matches!(self.world, WorldKind::Real { .. }) {
            return Err(Refusal::at(REF_325, "forecast.investigate.close.real_world").expect("325"));
        }

        // Check current head & case state BEFORE staging or mutating anything.
        let current_head = self.fcst_expected_head()?;
        if current_head != req.expected_fcst_head {
            return Err(Refusal::at(REF_238, "forecast.investigate.close.stale_head").expect("238"));
        }
        let map = self.scan_state()?;
        let Some((cur_rec, cur_dig, _)) = map.get(&req.case_id) else {
            return Err(open_missing_case_refusal());
        };
        if cur_rec.case.state != InvestigationState::Open {
            return Err(
                Refusal::at(
                    REF_110,
                    format!("forecast.investigate.110/{}/close", cur_rec.case.state.name()),
                )
                .expect("110"),
            );
        }

        // 3. Verify HumanAct via BD-063 `humanact::verify` (sole mint of VerifiedHumanAct).
        let Some(hbody) = req.human_act_body else {
            return Err(Refusal::at(REF_247, "forecast.investigate.close.missing_act").expect("247"));
        };
        let hbody_bytes = hbody
            .encode_p8()
            .map_err(|_| Refusal::at(REF_247, "forecast.investigate.close.encode_act").expect("247"))?;
        let hbody_root = fforest_core::cas::root(&hbody_bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.close.act_root").expect("218"))?;
        let recorded = make_recorded_bounds(req.recorded_at)?;
        let human_rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: req.expected_fcst_head.epoch,
            seq: req.expected_fcst_head.seq + 1,
            prev: req.expected_fcst_head.digest,
            body: hbody_root,
            cites: Vec::new(),
            kind: RecordKind::HumanAct,
            author: Some(req.caller.clone()),
            recorded,
        };
        let verified = humanact::verify(&human_rec, &hbody_bytes, req.human_keys, &self.world)
            .map_err(|e| {
                e.as_refusal()
                    .unwrap_or_else(|_| Refusal::at(REF_247, "forecast.investigate.close.verify").expect("247"))
            })?;

        // 4. Prepare disposition-specific K0/K4 inputs and run pure K4 `close_case`.
        let mut catch_all_claim_and_bytes: Option<(Claim, Vec<u8>)> = None;
        let mut catch_all_h0: Option<Ratio> = None;
        let mut family_floor = Ratio::new(1, 20).expect("1/20");
        let mut member_exists = true;

        if let CaseDisposition::HypothesisAdded { ref member, .. } = req.disposition {
            member_exists = req.registered_members.contains(member);
            if let Some(ca_id) = cur_rec.case.catch_all
                && let Some((ca_claim, ca_bytes)) = self.read_claim(ca_id)?
            {
                family_floor = self.floors.h_min(family_tag(&ca_claim.family));
                if let Some(UuTerm::CatchAll { h0 }) = ca_claim.uu {
                    catch_all_h0 = Some(h0);
                }
                catch_all_claim_and_bytes = Some((ca_claim, ca_bytes));
            }
        }

        let (closed_case, new_h0_opt) = close_case(
            &cur_rec.case,
            CloseContext {
                caller: req.caller,
                verified_act: Some(&verified),
                act_name: &hbody.act,
                act_subject: hbody.subject,
                disposition: req.disposition.clone(),
                study_purpose: req.study_purpose,
                catch_all_h0,
                family_floor,
                member_exists,
            },
        )?;

        // 5. Build any K0 derived catch-all claim or Correction CAS object BEFORE committing.
        let mut derived_catch_all: Option<(Claim, ClaimAssessment, Option<Vec<u8>>)> = None;
        let mut superseded_claims: Vec<ClaimId> = Vec::new();
        let mut claim_records_staged: Vec<(Vec<u8>, RecordKind, Vec<Digest32>)> = Vec::new();
        let mut correction_claim_out: Option<(ClaimId, Digest32)> = None;
        let anchor_now = self.current_anchor()?;

        match &req.disposition {
            CaseDisposition::HypothesisAdded { member, .. } => {
                let (old_claim, _) = catch_all_claim_and_bytes.ok_or_else(|| {
                    Refusal::at(REF_490, "forecast.investigate.hypothesis.missing_claim")
                        .expect("490")
                })?;
                let h0_prime = new_h0_opt.expect("HypothesisAdded produces h0_prime");
                let at = AssessAt {
                    as_of: req.recorded_at,
                    anchor: anchor_now.clone(),
                    policy: self.policy,
                };
                let facts = default_state_facts();
                let old_assess = assess(
                    &old_claim,
                    at.clone(),
                    &[],
                    &AssessEvidence {
                        calibration: &[],
                        acts: &[],
                        facts: &facts,
                    },
                )?;
                let new_spec = DeriveSpec {
                    subject: old_claim.subject,
                    measurand: old_claim.measurand.clone(),
                    family: old_claim.family.clone(),
                    qty: old_claim.qty.clone(),
                    support: old_claim.support.clone(),
                    additivity: old_claim.additivity.clone(),
                    repr: old_claim.repr.clone(),
                    epistemic: old_claim.epistemic,
                    absence: old_claim.absence,
                    uu: Some(UuTerm::CatchAll { h0: h0_prime }),
                    validity: old_claim.validity.clone(),
                    origin: req.caller.clone(),
                    forecast: old_claim.forecast,
                    time: old_claim.time.clone(),
                    determinism: old_claim.determinism,
                    supersedes: Some(old_claim.id),
                    docs: Vec::new(),
                };
                // Preserve exact Value edge from old_claim through BD-050 derive.
                let derived = derive(
                    new_spec,
                    &[DeriveInput::new(&old_claim, &old_assess, EdgeKind::Value)],
                    &Transform {
                        digest: Digest32::derive("FMT-INVCASE-1/debit-transform", member.as_str().as_bytes()),
                        kind: TransformKind::Preserve,
                        estimator: None,
                        fallback: None,
                        certified_enclosure: None,
                    },
                    &VerbScope {
                        world: self.world.clone(),
                        tenant: match &self.world {
                            WorldKind::Real { tenant } | WorldKind::Shadow { tenant } => {
                                Some(tenant.clone())
                            }
                            _ => None,
                        },
                        scope: cur_rec.case.id.0,
                    },
                    std::slice::from_ref(&verified),
                    &AssessmentContext {
                        at: at.clone(),
                        facts: &facts,
                        own_calibration: &[],
                    },
                )?;
                // Re-assess via BD-045 `assess` ("the only public way to obtain a ClaimAssessment").
                let refreshed = assess(
                    &derived.claim,
                    at,
                    &[&old_assess],
                    &AssessEvidence {
                        calibration: &[],
                        acts: std::slice::from_ref(&verified),
                        facts: &facts,
                    },
                )?;
                let new_claim_bytes = encode_claim_v2(&derived.claim)?;
                let sup_body = SupersedeRecordBody {
                    old_claim: old_claim.id,
                    new_claim: Some(derived.claim.id),
                    case_id: cur_rec.case.id,
                    reason: format!("HypothesisAdded:{}:h0={}", member.as_str(), h0_prime),
                };
                let sup_bytes = canonical::encode(&sup_body.to_value())
                    .map_err(|_| Refusal::at(REF_218, "forecast.investigate.sup_enc").expect("218"))?;
                claim_records_staged.push((new_claim_bytes, RecordKind::ClaimCommit, Vec::new()));
                claim_records_staged.push((sup_bytes, RecordKind::Supersede, Vec::new()));
                superseded_claims.push(old_claim.id);
                derived_catch_all = Some((derived.claim, refreshed, derived.provenance_spill));
            }
            CaseDisposition::Recalibrated { correction } => {
                let corr = req.correction_detail.ok_or_else(|| {
                    Refusal::at(REF_110, "forecast.investigate.recalibrated.missing_correction")
                        .expect("110")
                })?;
                let (corr_bytes, corr_dig) = encode_correction(corr)?;
                let corr_root = self
                    .cas
                    .put_bytes(&corr_bytes)
                    .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_corr").expect("218"))?
                    .root;
                // Commit a visible Claim referencing the P-8 Correction in CAS (B3D-WP-08-62).
                let next_claim_seq = self.claim_expected_head()?.seq + 1;
                let corr_claim = build_correction_claim(
                    &self.world,
                    corr_root,
                    corr,
                    req.caller.clone(),
                    req.recorded_at,
                    next_claim_seq,
                )?;
                let corr_claim_bytes = encode_claim_v2(&corr_claim)?;
                claim_records_staged.push((corr_claim_bytes, RecordKind::ClaimCommit, Vec::new()));
                correction_claim_out = Some((*correction, corr_dig));
            }
            CaseDisposition::DataDefect { superseded } => {
                for &old_id in superseded {
                    let sup_body = SupersedeRecordBody {
                        old_claim: old_id,
                        new_claim: None,
                        case_id: cur_rec.case.id,
                        reason: "DataDefect".to_owned(),
                    };
                    let sup_bytes = canonical::encode(&sup_body.to_value())
                        .map_err(|_| Refusal::at(REF_218, "forecast.investigate.sup_enc").expect("218"))?;
                    claim_records_staged.push((sup_bytes, RecordKind::Supersede, Vec::new()));
                    superseded_claims.push(old_id);
                }
            }
            CaseDisposition::FalseAlarmLogged { .. } => {}
        }

        // 6. Stage CAS blobs and commit `CELL-FCST` [HumanAct, Investigation(Closed)] atomically.
        let _ = self
            .cas
            .put_bytes(&hbody_bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_act").expect("218"))?;
        let inv_closed = InvCaseRecord {
            version: 1,
            case: closed_case.clone(),
            prev: Some(*cur_dig),
        };
        let inv_bytes = encode_invcase_record(&inv_closed)?;
        let inv_dig = invcase_record_digest(&inv_closed)?;
        let inv_body = self
            .cas
            .put_bytes(&inv_bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_closed").expect("218"))?
            .root;

        let human_rec_dig = record_digest(&human_rec)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.human_dig").expect("218"))?;
        let inv_lrec = LedgerRecord {
            cell: CELL_FCST,
            epoch: req.expected_fcst_head.epoch,
            seq: req.expected_fcst_head.seq + 2,
            prev: human_rec_dig,
            body: inv_body,
            cites: Vec::new(),
            kind: RecordKind::Investigation,
            author: Some(req.caller.clone()),
            recorded,
        };

        let fcst_receipt = self
            .fcst
            .append_batch_with_verified_human_act_observed(
                req.expected_fcst_head,
                &anchor_now,
                &[human_rec, inv_lrec],
                &verified,
                |_| Ok(()),
                &mut observe_fcst,
            )
            .map_err(map_store_err)?;

        // 7. Commit disposition records to `CELL-CLAIM` after `CELL-FCST` HeadCommitted.
        if !claim_records_staged.is_empty() {
            let claim_exp = self.claim_expected_head()?;
            let mut cprev = claim_exp.digest;
            let mut crecs = Vec::with_capacity(claim_records_staged.len());
            for (offset, (raw_bytes, kind, cites)) in claim_records_staged.into_iter().enumerate() {
                let root = self
                    .cas
                    .put_bytes(&raw_bytes)
                    .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_claim_rec").expect("218"))?
                    .root;
                let lr = LedgerRecord {
                    cell: CELL_CLAIM,
                    epoch: claim_exp.epoch,
                    seq: claim_exp.seq + (offset as u64) + 1,
                    prev: cprev,
                    body: root,
                    cites,
                    kind,
                    author: Some(req.caller.clone()),
                    recorded,
                };
                cprev = record_digest(&lr)
                    .map_err(|_| Refusal::at(REF_218, "forecast.investigate.claim_dig").expect("218"))?;
                crecs.push(lr);
            }
            let claim_anchor = self.current_anchor()?;
            self.claims
                .append(claim_exp, &claim_anchor, &crecs, |_| Ok(()))
                .map_err(map_store_err)?;
        }

        Ok(CloseOutcome {
            case_record_digest: inv_dig,
            human_act_id: verified.act(),
            fcst_head_seq: fcst_receipt.head.seq(),
            fcst_head_digest: fcst_receipt.head.digest(),
            superseded_claims,
            derived_catch_all: derived_catch_all.map(|(c, a, _)| (c, a)),
            correction_claim: correction_claim_out,
        })
    }

    /// Rearm a witnessed `Closed` case (`Closed -> Rearmed`), returning `(rearmed_case, new_key, record_digest)`.
    pub fn rearm(
        &mut self,
        id: CaseId,
        actor: Principal,
        expected: ExpectedHead,
        recorded_at: ForestTime,
    ) -> Result<(InvestigationCase, MonitorKey, Digest32), Refusal> {
        let map = self.scan_state()?;
        let Some((cur_rec, cur_dig, _)) = map.get(&id) else {
            return Err(open_missing_case_refusal());
        };
        let (rearmed_case, new_key) = rearm_case(&cur_rec.case)?;
        let inv_rec = InvCaseRecord {
            version: 1,
            case: rearmed_case.clone(),
            prev: Some(*cur_dig),
        };
        let bytes = encode_invcase_record(&inv_rec)?;
        let dig = invcase_record_digest(&inv_rec)?;
        let body = self
            .cas
            .put_bytes(&bytes)
            .map_err(|_| Refusal::at(REF_218, "forecast.investigate.cas_put_rearm").expect("218"))?
            .root;
        let rec = LedgerRecord {
            cell: CELL_FCST,
            epoch: expected.epoch,
            seq: expected.seq + 1,
            prev: expected.digest,
            body,
            cites: Vec::new(),
            kind: RecordKind::Investigation,
            author: Some(actor),
            recorded: make_recorded_bounds(recorded_at)?,
        };
        let anchor = self.current_anchor()?;
        self.fcst
            .append(expected, &anchor, &[rec], |_| Ok(()))
            .map_err(map_store_err)?;
        Ok((rearmed_case, new_key, dig))
    }

    /// Read API: latest witnessed case state for `id`, stating its `Anchor`.
    pub fn case(&self, id: CaseId) -> Result<Anchored<Option<InvestigationCase>>, Refusal> {
        let map = self.scan_state()?;
        let val = map.get(&id).map(|(r, _, _)| r.case.clone());
        Ok(Anchored {
            anchor: self.current_anchor()?,
            world: self.world.clone(),
            value: val,
        })
    }

    /// Read API: all cases for `segment`, stating the `Anchor`.
    pub fn cases_for_segment(
        &self,
        segment: &SegmentKey,
    ) -> Result<Anchored<Vec<InvestigationCase>>, Refusal> {
        let map = self.scan_state()?;
        let vals: Vec<InvestigationCase> = map
            .values()
            .filter(|(r, _, _)| &r.case.key.segment == segment)
            .map(|(r, _, _)| r.case.clone())
            .collect();
        Ok(Anchored {
            anchor: self.current_anchor()?,
            world: self.world.clone(),
            value: vals,
        })
    }

    /// Read API: all `Alarmed` or `Open` cases for `segment` (consumed by INV-FCST-7 certificate
    /// suspension in BD-283 / BD-286), stating the `Anchor`.
    pub fn open_cases(
        &self,
        segment: &SegmentKey,
    ) -> Result<Anchored<Vec<InvestigationCase>>, Refusal> {
        let map = self.scan_state()?;
        let vals: Vec<InvestigationCase> = map
            .values()
            .filter(|(r, _, _)| {
                &r.case.key.segment == segment && r.case.state.is_open_or_alarmed()
            })
            .map(|(r, _, _)| r.case.clone())
            .collect();
        Ok(Anchored {
            anchor: self.current_anchor()?,
            world: self.world.clone(),
            value: vals,
        })
    }

    /// Reopen a fresh `InvestigationStore` on the same directory (for crash-recovery checks).
    pub fn reopen(&self) -> Result<Self, Refusal> {
        Self::open(&self.base, self.world.clone(), self.options.clone())
    }
}

fn build_correction_claim(
    world: &WorldKind,
    corr_cas_root: Digest32,
    corr: &Correction,
    author: Principal,
    recorded_at: ForestTime,
    claim_seq: u64,
) -> Result<Claim, Refusal> {
    let t_end = ForestTime::from_micros(recorded_at.as_micros() + 86_400_000_000);
    let valid = Interval::new(recorded_at, t_end)
        .map_err(|_| Refusal::at(REF_110, "forecast.investigate.corr_time").expect("110"))?;
    let rec_bounds = make_recorded_bounds(recorded_at)?;
    let (provenance, provenance_spill) = ProvenanceNode::from_edges(
        vec![],
        corr_cas_root,
        vec![],
        vec![DocRef::Stored {
            cas: corr_cas_root,
            locator: Url::parse(&format!("urn:fforest:cas:{}", corr_cas_root.to_hex()))
                .map_err(|_| Refusal::at(REF_110, "forecast.investigate.corr_url").expect("110"))?,
            licence: LicenceTier::T1PublicDomain,
        }],
    )
    .map_err(|_| Refusal::at(REF_110, "forecast.investigate.corr_prov").expect("110"))?
    .into_parts();
    let draft = ClaimDraft {
        world: world.clone(),
        subject: SubjectRef(corr_cas_root),
        measurand: corr.target.estimand.clone(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(21),
            bases: corr.target.estimand.bases.clone(),
            scale: Some(2),
        },
        support: fforest_claim::claim::support::Support {
            landbase: None,
            space: fforest_claim::claim::support::SpatialSupport::Region(
                corr.target.region.clone(),
            ),
            time: fforest_claim::claim::support::TemporalSupport::Span(valid),
            cluster: None,
        },
        additivity: Additivity::NonAdditive { rule: None },
        repr: Representation::Closed(DistSpec::Dirac {
            at: ExactQty::new(0, 2, MeasUnit(21)),
            basis: corr_cas_root,
        }),
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: ValidityBox::new(vec![])
            .map_err(|_| Refusal::at(REF_110, "forecast.investigate.corr_vbox").expect("110"))?,
        provenance,
        provenance_spill,
        confidentiality: Label::public(),
        origin: author,
        forecast: None,
        time: TemporalStamp {
            valid,
            collected: None,
            available: rec_bounds,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: claim_seq,
                at: rec_bounds,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    let cap = TransformCap::leaf(corr_cas_root, EvidenceClass::Elicited, false);
    Claim::new(draft, &[], cap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::humanact::{HumanKeyRow, synthetic_keypair};
    use crate::ledger::store::StorageModel;
    use crate::witness::{GitReceiveToken, WitnessKeyRow};
    use fforest_core::ids::{
        FamilyDigest, HostId, LaneId, MeasurementId, MethodEditionId, PersonId, RegionId,
        SessionId, Sha256, TenantId, TruthCommitment, WorldId,
    };
    use fforest_core::refusal::REF_229;
    use fforest_core::time::Days;
    use fforest_core::units::{BasisSet, FamilyKind, MeasurandId, QuantityKind};
    use fforest_verify::forecast::{
        CorrectionTag, PoolingMember, StoredSegment, check_homogeneous_segment_pool, close_subject,
    };
    use fforest_verify::monitors::MonitorKind;
    use fforest_verify::monitors::NullBasis;
    use std::sync::atomic::{AtomicU64, Ordering};

    static DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        // Under target/ so Linux x86_64 ext4 workers satisfy StorageModel::RecordedExt4LinuxX86_64
        // even when /tmp is mounted as tmpfs.
        let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/wp08-tests")
            .join(format!("ff-inv-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("create temp dir");
        p
    }

    fn writable_opts() -> StoreOptions {
        let evidence = Digest32::derive("BD-276/test/storage", b"ext4-or-apfs");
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
            world: WorldId(Digest32([0x76; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x77; 32])),
                Digest32([0x78; 32]),
                Vec::new(),
                HostId::new("inv-sim-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn shadow_world() -> WorldKind {
        WorldKind::Shadow {
            tenant: TenantId::new("tenant-inv").unwrap(),
        }
    }

    fn real_world() -> WorldKind {
        WorldKind::Real {
            tenant: TenantId::new("tenant-real").unwrap(),
        }
    }

    fn ts(secs: i64) -> ForestTime {
        ForestTime::from_micros(1_795_000_000_000_000 + secs * 1_000_000)
    }

    fn seg(corr: CorrectionTag) -> SegmentKey {
        SegmentKey {
            family: FamilyKind::World,
            estimand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            lane: LaneId::new("tx-ttpt").unwrap(),
            region: RegionId::new("us-south-tx").unwrap(),
            horizon: Days(90),
            procedure: Digest32([0x21; 32]),
            correction: corr,
        }
    }

    fn key(epoch: u32) -> MonitorKey {
        MonitorKey {
            segment: seg(CorrectionTag::Raw),
            monitor: MonitorKind::Coverage,
            epoch,
        }
    }

    fn agent() -> Principal {
        Principal::Agent {
            program: "agent-cli".into(),
            model: "m1".into(),
            version: "1.0".into(),
            session: SessionId::new("s-inv-1").unwrap(),
        }
    }

    fn human() -> Principal {
        Principal::Human {
            person: PersonId::new("alice").unwrap(),
            role: RoleId::new("reviewer").unwrap(),
        }
    }

    fn doc(tag: u8) -> DocRef {
        DocRef::ReferenceOnly {
            sha256: Sha256([tag; 32]),
            locator: Url::parse(&format!("urn:fforest:doc:inv:{tag}")).expect("url"),
            licence: LicenceTier::T1PublicDomain,
        }
    }

    fn setup_human_keys(seed: &[u8; 32], worlds: Vec<&str>, nb: ForestTime, na: ForestTime) -> HumanKeys {
        let (pub_key, key_id) = synthetic_keypair(seed);
        HumanKeys::from_rows(vec![HumanKeyRow {
            person: PersonId::new("alice").unwrap(),
            key_id,
            public_key: pub_key,
            worlds: worlds.into_iter().map(str::to_owned).collect(),
            not_before: nb,
            not_after: na,
        }])
        .unwrap()
    }

    fn make_signed_act(
        seed: &[u8; 32],
        scope: Digest32,
        subject: Digest32,
        act: &str,
        effective: ForestTime,
    ) -> HumanActBody {
        HumanActBody::sign_with_seed(seed, human(), scope, subject, effective, act).unwrap()
    }

    fn make_harness_witness(store: &InvestigationStore, at: ForestTime) -> WitnessReceipt {
        let anchor = store.current_anchor().unwrap();
        let manifest = witness::head_manifest(&anchor);
        WitnessReceipt {
            head: anchor,
            manifest,
            witness: WitnessKind::HarnessVirtual,
            token: b"sim-harness-virtual-token".to_vec(),
            at: make_recorded_bounds(at).unwrap(),
        }
    }

    fn make_git_witness(
        store: &InvestigationStore,
        wseed: &[u8; 32],
        at: ForestTime,
    ) -> (WitnessReceipt, WitnessKeys) {
        let (wpub, wkid) = witness::synthetic_keypair(wseed);
        let keys = WitnessKeys::from_rows(vec![WitnessKeyRow {
            remote: "origin".into(),
            ed25519_pub: wpub,
            key_id: wkid,
            added_by: human(),
        }])
        .unwrap();
        let anchor = store.current_anchor().unwrap();
        let manifest = witness::head_manifest(&anchor);
        let tok = GitReceiveToken::sign_with_seed(
            wseed,
            manifest,
            "0c02079000000000000000000000000000000000",
            "refs/heads/main",
            at,
        )
        .unwrap();
        let receipt = WitnessReceipt {
            head: anchor,
            manifest,
            witness: WitnessKind::GitReceive,
            token: tok.encode().unwrap(),
            at: TimeBounds::new(
                at,
                at,
                TimeEvidence {
                    source: TimeSource::Witness,
                    receipt: None,
                },
            )
            .unwrap(),
        };
        (receipt, keys)
    }

    fn make_catch_all_claim(world: &WorldKind, h0: Ratio, at: ForestTime) -> Claim {
        let valid = Interval::new(at, ts(86_400)).unwrap();
        let rec_bounds = make_recorded_bounds(at).unwrap();
        let (provenance, provenance_spill) =
            ProvenanceNode::from_edges(vec![], Digest32([0xCA; 32]), vec![], vec![doc(1)])
                .unwrap()
                .into_parts();
        let draft = ClaimDraft {
            world: world.clone(),
            subject: SubjectRef(Digest32([0xCB; 32])),
            measurand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(21),
                bases: BasisSet::new(),
                scale: Some(2),
            },
            support: fforest_claim::claim::support::Support {
                landbase: None,
                space: fforest_claim::claim::support::SpatialSupport::Region(
                    RegionId::new("us-south-tx").unwrap(),
                ),
                time: fforest_claim::claim::support::TemporalSupport::Span(valid),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Dirac {
                at: ExactQty::new(100, 2, MeasUnit(21)),
                basis: Digest32([0xCA; 32]),
            }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: Some(UuTerm::CatchAll { h0 }),
            validity: ValidityBox::new(vec![]).unwrap(),
            provenance,
            provenance_spill,
            confidentiality: Label::public(),
            origin: human(),
            forecast: None,
            time: TemporalStamp {
                valid,
                collected: None,
                available: rec_bounds,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: 1,
                    at: rec_bounds,
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        };
        let cap = TransformCap::leaf(Digest32([0xCA; 32]), EvidenceClass::Elicited, false);
        Claim::new(draft, &[], cap).unwrap()
    }

    fn open_alarmed_store(tag: &str, world: WorldKind) -> (InvestigationStore, CaseId) {
        let dir = temp_dir(tag);
        let mut store = InvestigationStore::open(&dir, world, writable_opts()).unwrap();
        let h0 = store.fcst_expected_head().unwrap();
        let ids = store
            .commit_alarms(
                Digest32([0x51; 32]),
                &[AlarmCandidate {
                    key: key(0),
                    basis: NullBasis::ConditionalMoments,
                    e: 103.45,
                    threshold: 100.0,
                }],
                &agent(),
                h0,
                ts(10),
            )
            .unwrap();
        let cid = ids[0];
        let h1 = store.fcst_expected_head().unwrap();
        store.open_case(cid, agent(), h1, ts(20)).unwrap();
        (store, cid)
    }

    #[test]
    fn transitions_logged_in_cell_fcst() {
        let (store, cid) = open_alarmed_store("transitions", sim_world());
        let recs: Vec<_> = store
            .fcst
            .records()
            .unwrap()
            .into_iter()
            .filter(|r| r.kind == RecordKind::Investigation)
            .collect();
        assert_eq!(recs.len(), 2);
        let r0 = decode_invcase_record(&store.cas.get(recs[0].body, 16 * 1024 * 1024).unwrap()).unwrap();
        let r1 = decode_invcase_record(&store.cas.get(recs[1].body, 16 * 1024 * 1024).unwrap()).unwrap();
        assert_eq!(r0.version, 1);
        assert!(r0.prev.is_none());
        assert_eq!(r1.prev, Some(invcase_record_digest(&r0).unwrap()));
        assert_eq!(r1.case.id, cid);
        assert_eq!(r1.case.state, InvestigationState::Open);
    }

    #[test]
    fn invcase_record_golden() {
        let (store, cid) = open_alarmed_store("golden", sim_world());
        let recs: Vec<_> = store
            .fcst
            .records()
            .unwrap()
            .into_iter()
            .filter(|r| r.kind == RecordKind::Investigation)
            .collect();
        let open_bytes = store.cas.get(recs[1].body, 16 * 1024 * 1024).unwrap();
        let decoded = decode_invcase_record(&open_bytes).unwrap();
        let expected_dig = Digest32::derive("FMT-INVCASE-1", &open_bytes);
        assert_eq!(invcase_record_digest(&decoded).unwrap(), expected_dig);
        assert_eq!(decoded.case.id, cid);
        assert_eq!(store.case(cid).unwrap().value.unwrap().state, InvestigationState::Open);
    }

    #[test]
    fn rearm_links_prev() {
        let (mut store, cid) = open_alarmed_store("rearm_prev", sim_world());
        let seed = [0xA1; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(7) };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let h = store.fcst_expected_head().unwrap();
        store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap();
        let w = make_harness_witness(&store, ts(31));
        store.record_witness_receipt(&w, ts(31)).unwrap();

        let h2 = store.fcst_expected_head().unwrap();
        let (_, new_key, rearm_dig) = store.rearm(cid, human(), h2, ts(40)).unwrap();
        assert_eq!(new_key.epoch, 1);

        // Next alarm on epoch 1 links `prev = Some(rearm_dig)`!
        let h3 = store.fcst_expected_head().unwrap();
        let ids = store
            .commit_alarms(
                Digest32([0x52; 32]),
                &[AlarmCandidate {
                    key: new_key.clone(),
                    basis: NullBasis::ConditionalMoments,
                    e: 150.0,
                    threshold: 100.0,
                }],
                &agent(),
                h3,
                ts(50),
            )
            .unwrap();
        assert_eq!(ids.len(), 1);
        let recs: Vec<_> = store
            .fcst
            .records()
            .unwrap()
            .into_iter()
            .filter(|r| r.kind == RecordKind::Investigation)
            .collect();
        let last = decode_invcase_record(
            &store
                .cas
                .get(recs.last().unwrap().body, 16 * 1024 * 1024)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(last.prev, Some(rearm_dig));
        assert_eq!(last.case.key.epoch, 1);
    }

    #[test]
    fn close_bad_signature_247() {
        let (mut store, cid) = open_alarmed_store("bad_sig", sim_world());
        let seed = [0xA2; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(2) };
        let mut act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        act.signature[0] ^= 0xff;
        let h = store.fcst_expected_head().unwrap();
        let err = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(err.code(), REF_247);
        assert_eq!(err.exit().0, 7);
        assert_eq!(store.fcst_expected_head().unwrap(), h);
        assert_eq!(store.case(cid).unwrap().value.unwrap().state, InvestigationState::Open);
    }

    #[test]
    fn close_missing_key_row_247() {
        let (mut store, cid) = open_alarmed_store("missing_key", sim_world());
        let seed = [0xA3; 32];
        let empty_keys = HumanKeys::from_rows(Vec::new()).unwrap();
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(3) };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let h = store.fcst_expected_head().unwrap();
        let err = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &empty_keys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(err.code(), REF_247);
        assert_eq!(err.exit().0, 7);
        assert_eq!(store.fcst_expected_head().unwrap(), h);
    }

    #[test]
    fn close_outside_window_247() {
        let (mut store, cid) = open_alarmed_store("outside_win", sim_world());
        let seed = [0xA4; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(100), ts(200));
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(4) };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let h = store.fcst_expected_head().unwrap();
        let err = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(err.code(), REF_247);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn close_real_world_325() {
        let (mut store, cid) = open_alarmed_store("real_325", real_world());
        let seed = [0xA5; 32];
        let hkeys = setup_human_keys(&seed, vec!["Real"], ts(0), ts(3600));
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(5) };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let h = store.fcst_expected_head().unwrap();
        let err = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(err.code(), REF_325);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn close_wrong_subject_or_scope_refused() {
        let (mut store, cid) = open_alarmed_store("wrong_sub_scope", sim_world());
        let seed = [0xA6; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(6) };
        let h = store.fcst_expected_head().unwrap();

        // Wrong subject
        let bad_sub = make_signed_act(&seed, cid.0, Digest32([0xFF; 32]), CLOSE_ACT_NAME, ts(30));
        let e1 = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&bad_sub),
                human_keys: &hkeys,
                disposition: disp.clone(),
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(e1.code(), REF_247);

        // Wrong scope
        let bad_scope = make_signed_act(
            &seed,
            Digest32([0xEE; 32]),
            close_subject(cid, &disp),
            CLOSE_ACT_NAME,
            ts(30),
        );
        let e2 = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&bad_scope),
                human_keys: &hkeys,
                disposition: disp.clone(),
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(e2.code(), REF_247);

        // Wrong act string
        let bad_act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), "wrong act", ts(30));
        let e3 = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&bad_act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(e3.code(), REF_247);
    }

    #[test]
    fn close_verified_human_succeeds_and_close_is_witnessed() {
        let (mut store, cid) = open_alarmed_store("verified_witnessed", shadow_world());
        let seed = [0xA7; 32];
        let hkeys = setup_human_keys(&seed, vec!["Shadow"], ts(0), ts(3600));
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(7) };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let h = store.fcst_expected_head().unwrap();
        let out = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap();
        assert!(out.fcst_head_seq > h.seq);

        // Before verified GitReceive witness receipt, case still reads Open (B3D-WP-08-59)!
        assert_eq!(store.case(cid).unwrap().value.unwrap().state, InvestigationState::Open);
        assert_eq!(store.open_cases(&seg(CorrectionTag::Raw)).unwrap().value.len(), 1);

        // Attach verified GitReceive witness receipt -> now reads Closed!
        let (wrec, wkeys) = make_git_witness(&store, &[0xB7; 32], ts(31));
        store.set_witness_config("origin", wkeys);
        store.record_witness_receipt(&wrec, ts(31)).unwrap();
        assert_eq!(store.case(cid).unwrap().value.unwrap().state, InvestigationState::Closed);
        assert!(store.open_cases(&seg(CorrectionTag::Raw)).unwrap().value.is_empty());
    }

    #[test]
    fn catch_all_bound_at_open() {
        let dir = temp_dir("catch_all_open");
        let w = sim_world();
        let mut store = InvestigationStore::open(&dir, w.clone(), writable_opts()).unwrap();
        let ca = make_catch_all_claim(&w, Ratio::new(3, 20).unwrap(), ts(5));
        let ca_id = store.commit_claim(&ca, human(), ts(5)).unwrap();
        store.register_segment_catch_all(seg(CorrectionTag::Raw), ca_id);

        let h0 = store.fcst_expected_head().unwrap();
        let cid = store
            .commit_alarms(
                Digest32([0x53; 32]),
                &[AlarmCandidate {
                    key: key(0),
                    basis: NullBasis::ConditionalMoments,
                    e: 110.0,
                    threshold: 100.0,
                }],
                &agent(),
                h0,
                ts(10),
            )
            .unwrap()[0];
        let h1 = store.fcst_expected_head().unwrap();
        let (opened, _) = store.open_case(cid, agent(), h1, ts(15)).unwrap();
        assert_eq!(opened.catch_all, Some(ca_id));
    }

    #[test]
    fn agent_close_leaves_head_unchanged() {
        let (mut store, cid) = open_alarmed_store("agent_330", sim_world());
        let fh_before = store.fcst_expected_head().unwrap();
        let ch_before = store.claim_expected_head().unwrap();
        let hkeys = HumanKeys::from_rows(Vec::new()).unwrap();
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(9) };
        let err = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &agent(),
                human_act_body: None,
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: fh_before,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
        assert_eq!(store.fcst_expected_head().unwrap(), fh_before);
        assert_eq!(store.claim_expected_head().unwrap(), ch_before);
    }

    #[test]
    fn hypothesis_added_supersedes_and_reassesses_and_floor_from_refclass() {
        for (refclass_toml, expected_debit, expected_h_prime) in [
            (
                b"" as &[u8],
                Ratio::new(1, 20).unwrap(),
                Ratio::new(1, 10).unwrap(),
            ),
            (
                b"[[uu_floor]]\nfamily = \"World\"\nh_min = \"1/10\"\n" as &[u8],
                Ratio::new(1, 40).unwrap(),
                Ratio::new(1, 8).unwrap(),
            ),
        ] {
            let dir = temp_dir("hyp_added");
            let w = sim_world();
            let mut store = InvestigationStore::open(&dir, w.clone(), writable_opts()).unwrap();
            store.set_floors(refclass_toml).unwrap();
            let old_ca = make_catch_all_claim(&w, Ratio::new(3, 20).unwrap(), ts(5));
            let old_bytes = encode_claim_v2(&old_ca).unwrap();
            let ca_id = store.commit_claim(&old_ca, human(), ts(5)).unwrap();
            store.register_segment_catch_all(seg(CorrectionTag::Raw), ca_id);

            let h0 = store.fcst_expected_head().unwrap();
            let cid = store
                .commit_alarms(
                    Digest32([0x54; 32]),
                    &[AlarmCandidate {
                        key: key(0),
                        basis: NullBasis::ConditionalMoments,
                        e: 112.0,
                        threshold: 100.0,
                    }],
                    &agent(),
                    h0,
                    ts(10),
                )
                .unwrap()[0];
            let h1 = store.fcst_expected_head().unwrap();
            store.open_case(cid, agent(), h1, ts(15)).unwrap();

            let seed = [0xA8; 32];
            let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
            let mem = MemberId::new("new-mech-1").unwrap();
            let mut members = BTreeSet::new();
            members.insert(mem.clone());
            let disp = CaseDisposition::HypothesisAdded {
                member: mem,
                debit: expected_debit,
            };
            let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
            let h2 = store.fcst_expected_head().unwrap();
            let outcome = store
                .close(S1CloseRequest {
                    case_id: cid,
                    caller: &human(),
                    human_act_body: Some(&act),
                    human_keys: &hkeys,
                    disposition: disp,
                    study_purpose: StudyPurpose::Calibration,
                    registered_members: &members,
                    correction_detail: None,
                    expected_fcst_head: h2,
                    recorded_at: ts(30),
                })
                .unwrap();

            let (new_claim, new_assess) = outcome.derived_catch_all.expect("derived catch-all");
            assert_eq!(new_claim.supersedes, Some(ca_id));
            assert_eq!(new_claim.uu, Some(UuTerm::CatchAll { h0: expected_h_prime }));
            assert_eq!(new_assess.claim(), new_claim.id);
            // Old claim bytes are unchanged in CELL-CLAIM (INV-LEDGER-1).
            let (_, stored_old_bytes) = store.read_claim(ca_id).unwrap().unwrap();
            assert_eq!(stored_old_bytes, old_bytes);
            // Supersede record links old -> new.
            let sups = store.list_supersedes().unwrap();
            assert_eq!(sups.len(), 1);
            assert_eq!(sups[0].old_claim, ca_id);
            assert_eq!(sups[0].new_claim, Some(new_claim.id));
        }
    }

    #[test]
    fn recalibrated_scores_separately_and_validation_only_181() {
        let (mut store, cid) = open_alarmed_store("recal", sim_world());
        let seed = [0xA9; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
        let corr_id = ClaimId(Digest32([0xC0; 32]));
        let corr = Correction {
            target: seg(CorrectionTag::Raw),
            model_or_offset: Digest32([0xC1; 32]),
            basis: doc(11),
        };
        let disp = CaseDisposition::Recalibrated {
            correction: corr_id,
        };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));

        // 1. ValidationOnly refuses 181 (exit 3), case stays Open.
        let h = store.fcst_expected_head().unwrap();
        let err181 = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp.clone(),
                study_purpose: StudyPurpose::ValidationOnly,
                registered_members: &BTreeSet::new(),
                correction_detail: Some(&corr),
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(err181.exit().0, 3);
        assert!(err181.where_().as_str().ends_with(".ref181"));
        assert_eq!(store.case(cid).unwrap().value.unwrap().state, InvestigationState::Open);

        // 2. Calibration succeeds, creating distinct Corrected segment; pooling Raw + Corrected -> 229.
        let out = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: Some(&corr),
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap();
        assert!(out.correction_claim.is_some());
        let raw_seg = seg(CorrectionTag::Raw);
        let corr_seg = seg(CorrectionTag::Corrected {
            correction: corr_id,
        });
        assert_ne!(raw_seg, corr_seg);
        let pool_err = check_homogeneous_segment_pool(&[
            PoolingMember {
                record: Digest32([1; 32]),
                segment: StoredSegment::V2(raw_seg),
            },
            PoolingMember {
                record: Digest32([2; 32]),
                segment: StoredSegment::V2(corr_seg),
            },
        ])
        .unwrap_err();
        assert_eq!(pool_err.code(), REF_229);
    }

    #[test]
    fn data_defect_supersedes_inputs_and_false_alarm_retains_evidence() {
        // DataDefect
        let (mut store, cid) = open_alarmed_store("data_defect", sim_world());
        let seed = [0xAA; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
        let bad1 = ClaimId(Digest32([0xD1; 32]));
        let bad2 = ClaimId(Digest32([0xD2; 32]));
        let disp = CaseDisposition::DataDefect {
            superseded: vec![bad1, bad2],
        };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let h = store.fcst_expected_head().unwrap();
        let out = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: h,
                recorded_at: ts(30),
            })
            .unwrap();
        assert_eq!(out.superseded_claims, vec![bad1, bad2]);
        assert_eq!(store.list_supersedes().unwrap().len(), 2);

        // FalseAlarmLogged retains alarm, probes, and evidence
        let (mut s2, cid2) = open_alarmed_store("false_alarm", sim_world());
        let hp = s2.fcst_expected_head().unwrap();
        s2.add_probe(
            cid2,
            ProbeRef {
                measurement: MeasurementId::new("probe-fa").unwrap(),
                proposed_by: agent(),
                doc: doc(12),
            },
            Some(&agent()),
            hp,
            ts(25),
        )
        .unwrap();
        let disp2 = CaseDisposition::FalseAlarmLogged { note: doc(13) };
        let act2 = make_signed_act(&seed, cid2.0, close_subject(cid2, &disp2), CLOSE_ACT_NAME, ts(30));
        let h2 = s2.fcst_expected_head().unwrap();
        s2.close(S1CloseRequest {
            case_id: cid2,
            caller: &human(),
            human_act_body: Some(&act2),
            human_keys: &hkeys,
            disposition: disp2,
            study_purpose: StudyPurpose::Calibration,
            registered_members: &BTreeSet::new(),
            correction_detail: None,
            expected_fcst_head: h2,
            recorded_at: ts(30),
        })
        .unwrap();
        let w = make_harness_witness(&s2, ts(31));
        s2.record_witness_receipt(&w, ts(31)).unwrap();
        let closed = s2.case(cid2).unwrap().value.unwrap();
        assert_eq!(closed.state, InvestigationState::Closed);
        assert_eq!(closed.probes.len(), 1);
        assert!(s2.list_supersedes().unwrap().is_empty());
    }

    #[test]
    fn stale_head_refuses_238() {
        let (mut store, cid) = open_alarmed_store("stale_238", sim_world());
        let stale = ExpectedHead {
            epoch: 1,
            seq: 0,
            digest: Digest32([0; 32]),
        };
        let seed = [0xAB; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
        let disp = CaseDisposition::FalseAlarmLogged { note: doc(14) };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let err = store
            .close(S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &BTreeSet::new(),
                correction_detail: None,
                expected_fcst_head: stale,
                recorded_at: ts(30),
            })
            .unwrap_err();
        assert_eq!(err.code(), REF_238);
        assert_eq!(err.exit().0, 6);
    }

    #[test]
    fn alias_one_settlement_per_period() {
        // §27.20 alias GATE-GYM-RESTORE-01 -> GATE-CAL-01: one run, one case per alarmed key.
        let (mut store, _cid) = open_alarmed_store("alias_sim", sim_world());
        let h = store.fcst_expected_head().unwrap();
        // Attempting to alarm the same MonitorKey a second time under the alias produces 0 new cases.
        let dup = store
            .commit_alarms(
                Digest32([0x51; 32]),
                &[AlarmCandidate {
                    key: key(0),
                    basis: NullBasis::ConditionalMoments,
                    e: 103.45,
                    threshold: 100.0,
                }],
                &agent(),
                h,
                ts(25),
            )
            .unwrap();
        assert!(dup.is_empty());
        assert_eq!(
            store.cases_for_segment(&seg(CorrectionTag::Raw)).unwrap().value.len(),
            1
        );
    }

    #[test]
    fn crash_atomic_close() {
        // Inject a crash BEFORE HeadCommitted on CELL-FCST -> neither close nor supersession commits.
        let dir = temp_dir("crash_atomic");
        let w = sim_world();
        let mut store = InvestigationStore::open(&dir, w.clone(), writable_opts()).unwrap();
        let ca = make_catch_all_claim(&w, Ratio::new(3, 20).unwrap(), ts(5));
        let ca_id = store.commit_claim(&ca, human(), ts(5)).unwrap();
        store.register_segment_catch_all(seg(CorrectionTag::Raw), ca_id);

        let h0 = store.fcst_expected_head().unwrap();
        let cid = store
            .commit_alarms(
                Digest32([0x55; 32]),
                &[AlarmCandidate {
                    key: key(0),
                    basis: NullBasis::ConditionalMoments,
                    e: 120.0,
                    threshold: 100.0,
                }],
                &agent(),
                h0,
                ts(10),
            )
            .unwrap()[0];
        let h1 = store.fcst_expected_head().unwrap();
        store.open_case(cid, agent(), h1, ts(15)).unwrap();

        let seed = [0xAC; 32];
        let hkeys = setup_human_keys(&seed, vec!["Sim"], ts(0), ts(3600));
        let mem = MemberId::new("m-crash").unwrap();
        let mut members = BTreeSet::new();
        members.insert(mem.clone());
        let disp = CaseDisposition::HypothesisAdded {
            member: mem,
            debit: Ratio::new(1, 20).unwrap(),
        };
        let act = make_signed_act(&seed, cid.0, close_subject(cid, &disp), CLOSE_ACT_NAME, ts(30));
        let h2 = store.fcst_expected_head().unwrap();

        let mut saw_temp_head = false;
        let crashed = store.close_observed(
            S1CloseRequest {
                case_id: cid,
                caller: &human(),
                human_act_body: Some(&act),
                human_keys: &hkeys,
                disposition: disp,
                study_purpose: StudyPurpose::Calibration,
                registered_members: &members,
                correction_detail: None,
                expected_fcst_head: h2,
                recorded_at: ts(30),
            },
            |pt| {
                if pt == CommitPoint::TemporaryHeadSynced {
                    saw_temp_head = true;
                    Err(io::Error::other("simulated power loss before head rename"))
                } else {
                    Ok(())
                }
            },
        );
        assert!(crashed.is_err());
        assert!(saw_temp_head, "crash must inject at TemporaryHeadSynced");

        let reopened = store.reopen().unwrap();
        assert_eq!(
            reopened.case(cid).unwrap().value.unwrap().state,
            InvestigationState::Open
        );
        assert!(reopened.list_supersedes().unwrap().is_empty());
    }
}
