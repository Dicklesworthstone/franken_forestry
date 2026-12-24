//! §10.5 / §10.7 / §10.8 S1 calibration certificate commit, G-FCST-4 (`228`) & G-FCST-5 (`230`)
//! guards, `CalibrationEvidence::verified` capability minter (`ProspectiveReceipt`,
//! `WithinToleranceCert`, `Hindcast`), and the end-to-end §10.7 honesty loop (`BD-283`, `BD-284`,
//! `BD-286`; `B3D-WP-01a-49`, `B3D-WP-01b-12`, `B3D-WP-08-26`, `B3D-WP-08-27`, `B3D-WP-08-46`,
//! `B3D-WP-08-47`, `B3D-WP-08-48`, `B3D-WP-08-50`, `B3D-WP-08-55`, `B3D-WP-08-61`,
//! `B3D-LEAD-18c`, `B3D-LEAD-22f`).
//!
//! Stores zero S1-only persisted types (`B3D-WP-08-01`) and zero gym-weight records
//! (`B3D-WP-08-55`): weights are recomputed on the fly from committed `FMT-SETTLE-2` receipts.
//! Only `CertOutcome::Issued` certificates persist as `RecordKind::Custom(CUSTOM_CALIBRATION_CERTIFICATE)`
//! (`FMT-CALCERT-1` P-8 bytes); `Pending` and `NotWithinTolerance` are recomputed, never stored.

use super::eligibility::{Eligibility, InfoSetSnapshots, batch_eligibility};
use super::investigation::InvestigationStore;
use super::settle::{CommittedSettlement, ExecutionManifestCheck, list_settlements, verify_execution_manifest};
use super::{FcstRegistry, map_store_err_to_refusal};
use crate::cas::CasStore;
use crate::ledger::{ExpectedHead, LedgerRecord, RecordKind, record_digest};
use fforest_claim::claim::assess::{
    AssessAt, AssessEvidence, CalibEvidenceKind, CalibrationEvidence, ClaimAssessment, StateFacts,
    assess,
};
use fforest_claim::claim::Claim;
use fforest_claim::claim::calibration::CalibrationFlag;
use fforest_claim::envelope_summary::CalCertScope;
use fforest_core::ids::{
    CELL_FCST, CalibRecordId, Digest32, ForecastId, Principal, StudyId, VintageSplitId, WorldKind,
};
use fforest_core::refusal::{REF_110, REF_218, REF_230, REF_232, Refusal};
use fforest_core::time::{ForestTime, TimeBounds};
use fforest_core::units::{Color, Interval, Ratio};
use fforest_verify::forecast::calcert::{
    CalibrationCertificate, CertInputs, CertOutcome, cal_cert_scope, cert_digest, decode as decode_calcert,
    encode as encode_calcert, evaluate as evaluate_calcert, segment_digest,
};
use fforest_verify::forecast::honesty::{
    CrossingView, CumulativeLoss, DiscoveryWeight, EValue, Exclusion, LearningRate, SkillSentence,
    discovery_weight, exclusion_for_study, render_skill, weights_for_study,
};
use fforest_verify::forecast::investigation::{AlarmCandidate, InvestigationCase, scan_alarms};
use fforest_verify::scores::RaceEstimand;
use fforest_verify::forecast::power::{PowerAdmission, admit as admit_power};
use fforest_verify::forecast::regime::{
    check_single_regime, is_hindcast, refuse_hindcast_as_prospective,
};
use fforest_verify::forecast::study::{StudyRecord, TestRegime};
use fforest_verify::forecast::{RegistrationRule, SegmentKey, decode_study};
use std::collections::BTreeSet;

/// Permanent, never-reused `CELL-FCST` `RecordKind::Custom` number for issued `FMT-CALCERT-1`
/// `CalibrationCertificate` records (`B3D-WP-08-48`; listed in `crates/fforest-ledger/CONTRACT.md`).
pub const CUSTOM_CALIBRATION_CERTIFICATE: u16 = 2;

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r232(loc: &str) -> Refusal {
    Refusal::at(REF_232, loc).expect("owned refusal 232")
}

/// Receipt timing summary checked by G-FCST-4 (`BD-284`, `B3D-WP-08-50`).
#[derive(Clone, Debug, PartialEq)]
pub struct ProspectiveCheckRow {
    pub forecast_id: ForecastId,
    pub world: WorldKind,
    pub rule: RegistrationRule,
    pub window: Interval<ForestTime>,
    pub receipt_at: TimeBounds,
    pub outcome_available: TimeBounds,
}

/// G-FCST-4 S1 guard (`BD-284`, `NL-12`): checks every contributing forecast row; if ANY is a
/// hindcast (`WorldKind::Replay` OR fails `INV-FCST-1`), refuses `FFOREST-REF-228` (exit 3) naming
/// all offending `ForecastId`s and citing `NL-12`. Writes nothing and mints nothing.
pub fn guard_prospective(rows: &[ProspectiveCheckRow]) -> Result<(), Refusal> {
    let offending: Vec<ForecastId> = rows
        .iter()
        .filter(|r| is_hindcast(&r.world, r.rule, r.window, r.receipt_at, r.outcome_available))
        .map(|r| r.forecast_id)
        .collect();
    if !offending.is_empty() {
        return Err(refuse_hindcast_as_prospective(&offending));
    }
    Ok(())
}

/// Load a committed `FMT-STUDY-1` `StudyRecord` from `CELL-FCST` by `StudyId`.
pub fn load_study_by_id(reg: &FcstRegistry, study: StudyId) -> Result<StudyRecord, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.honesty.cas_open"))?;
    for rec in &records {
        if rec.kind == RecordKind::Custom(super::CUSTOM_STUDY_REGISTRATION)
            && let Ok(bytes) = cas.get(rec.body, 16 * 1024 * 1024)
            && let Ok(st) = decode_study(&bytes)
            && st.id().ok() == Some(study)
        {
            return Ok(st);
        }
    }
    Err(Refusal::at(REF_110, "forecast.honesty.unknown_study").expect("110"))
}

/// G-FCST-5 S1 guard (`BD-284`, `ADR-FCST-04`): reads `StudyRecord.regime` from the committed
/// `FMT-STUDY-1` record in `CELL-FCST` and refuses `FFOREST-REF-230` (exit 3) if `attached`
/// conflicts with the study's frozen regime. Writes nothing.
pub fn guard_regime(
    reg: &FcstRegistry,
    study: StudyId,
    attached: TestRegime,
) -> Result<TestRegime, Refusal> {
    let record = load_study_by_id(reg, study)?;
    check_single_regime(record.regime, attached, "guard_regime")?;
    Ok(record.regime)
}

/// Computed read-time gate eligibility joining BD-280 (`221`/`229` + manifest), BD-278 (`INV-FCST-1`),
/// BD-282 (`225`), and BD-283 lane power (`226`) (`BD-283` Scope D, `B3D-WP-08-47`).
///
/// Never persisted and has no setter:
///
/// ```compile_fail
/// use fforest_ledger::forecast_registry::honesty::ComputedGateEligibility;
/// fn forge(mut g: ComputedGateEligibility) {
///     g.set_gate_eligible(true);
/// }
/// ```
///
/// ```compile_fail
/// use fforest_ledger::forecast_registry::honesty::ComputedGateEligibility;
/// fn forge_field(mut g: ComputedGateEligibility) {
///     g.eligible = true;
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComputedGateEligibility {
    eligible: bool,
    failing_codes: Vec<u16>,
    refusals: Vec<Refusal>,
}

impl ComputedGateEligibility {
    pub const fn is_eligible(&self) -> bool {
        self.eligible
    }

    pub fn failing_codes(&self) -> &[u16] {
        &self.failing_codes
    }

    pub fn refusals(&self) -> &[Refusal] {
        &self.refusals
    }
}

/// Inputs to read-time [`compute_gate_eligibility`] over the scored candidate.
#[derive(Clone, Debug)]
pub struct GateEligibilityCheck<'a> {
    pub study_id: StudyId,
    pub segment: &'a SegmentKey,
    pub batch_seqs: &'a [u64],
    pub earliest_available_lo: Option<ForestTime>,
    pub info_sets: &'a InfoSetSnapshots,
    pub manifest: &'a ExecutionManifestCheck<'a>,
    pub raw_settled_n: u64,
    pub diagnostic_n_eff: f64,
    pub last_cut: ForestTime,
    pub is_registered_output: bool,
}

/// Compute read-time `gate_eligible` as the exact conjunction of:
/// 1. BD-280 registered-output (`221`) + execution-manifest pooling check (`229`),
/// 2. BD-278 `INV-FCST-1` + BD-282 witness / input-cut / outcome-leg check (`225`; Sim exempt,
///    Replay always `225`),
/// 3. BD-283 raw-`n` lane power admission read from the committed `StudyRecord.power` (`226`).
pub fn compute_gate_eligibility(
    reg: &FcstRegistry,
    req: &GateEligibilityCheck<'_>,
) -> Result<ComputedGateEligibility, Refusal> {
    let mut refusals = Vec::new();
    let mut codes = Vec::new();

    // 1. Registered output (221) + execution manifest (229).
    if !req.is_registered_output {
        let r = Refusal::at(fforest_core::refusal::REF_221, "forecast.eligibility.unregistered")
            .expect("221");
        codes.push(r.code().0);
        refusals.push(r);
    }
    if let Err(r) = verify_execution_manifest(req.segment, req.manifest) {
        codes.push(r.code().0);
        refusals.push(r);
    }

    // 2. Witness + INV-FCST-1 + input-cut + outcome legs via BD-282 `batch_eligibility` (225).
    let report = batch_eligibility(reg, req.batch_seqs, req.earliest_available_lo, req.info_sets)?;
    match report.eligibility {
        Eligibility::Eligible | Eligibility::Exempt => {}
        Eligibility::Ineligible(r) => {
            codes.push(r.code().0);
            refusals.push(r);
        }
    }

    // 3. Lane power admission from committed `StudyRecord.power` (raw_n >= n_req, else 226).
    let study = load_study_by_id(reg, req.study_id)?;
    let (n_req, rate_per_year) = match study.power {
        Some(p) => (Some(p.n_req), p.rate_per_year),
        None => (None, Ratio::ZERO),
    };
    if let Err(r) = admit_power(&PowerAdmission {
        raw_n: req.raw_settled_n,
        n_req,
        n_eff: req.diagnostic_n_eff,
        last_cut: req.last_cut,
        rate_per_year,
    }) {
        codes.push(r.code().0);
        refusals.push(r);
    }

    Ok(ComputedGateEligibility {
        eligible: refusals.is_empty(),
        failing_codes: codes,
        refusals,
    })
}

/// Refuse any hand-entered calibration flag, eligibility value, or unverified certificate bytes
/// (`FFOREST-REF-232 HandEnteredCalibration`, exit 3; `NL-8`, `BD-283`).
pub fn reject_hand_entered_flag(_flag: &CalibrationFlag) -> Refusal {
    r232("forecast.calibration.hand_entered_flag")
}

/// Refuse any caller-supplied eligibility boolean (`FFOREST-REF-232`, exit 3; `NL-8`).
pub fn reject_hand_entered_eligibility(_eligible: bool) -> Refusal {
    r232("forecast.calibration.hand_entered_eligibility")
}

/// One committed `FMT-CALCERT-1` certificate read back from `CELL-FCST`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommittedCertificate {
    pub seq: u64,
    pub record_digest: Digest32,
    pub cert_digest: Digest32,
    pub certificate: CalibrationCertificate,
}

/// Evaluate and commit an issued `FMT-CALCERT-1` certificate to `CELL-FCST` (`BD-283`, `BD-284`).
///
/// Guards enforced before any mutation:
/// 1. `guard_prospective(prospective_rows)` (`228` on any Replay or late hindcast receipt).
/// 2. `StudyRecord` loaded from `CELL-FCST`: checks `purpose` (`181` on `ValidationOnly`),
///    `regime` (`230` on mismatch or unallocated fixed-n over `AnytimeValid` repeated looks).
/// 3. Evaluates K4 `calcert::evaluate(&inputs)`:
///    - `Pending` / `NotWithinTolerance`: returns `Ok((outcome, None))` and writes NOTHING.
///    - `Issued(cert)`: commits one `RecordKind::Custom(CUSTOM_CALIBRATION_CERTIFICATE)` record
///      and returns `Ok((CertOutcome::Issued(cert), Some((record_digest, cert_digest))))`.
pub fn commit_certificate(
    reg: &mut FcstRegistry,
    inputs: &CertInputs,
    prospective_rows: &[ProspectiveCheckRow],
    caller: Principal,
    expected: ExpectedHead,
) -> Result<(CertOutcome, Option<(CalibRecordId, Digest32)>), Refusal> {
    // 1. G-FCST-4: refuse 228 if ANY contributing receipt is a hindcast.
    guard_prospective(prospective_rows)?;

    // 2. Verify committed StudyRecord matches study purpose & regime (no caller spoofing).
    let study_rec = load_study_by_id(reg, inputs.study)?;
    if study_rec.purpose != inputs.purpose {
        return Err(r232("forecast.calcert.study_purpose_mismatch"));
    }
    if study_rec.regime != inputs.regime {
        return Err(Refusal::at(REF_230, "forecast.calcert.study_regime_mismatch").expect("230"));
    }

    // 3. Pure K4 evaluation (handles 181 ValidationOnly, 230 unallocated fixed-n, Pending, NotWithinTolerance).
    let outcome = evaluate_calcert(inputs)?;
    let CertOutcome::Issued(cert) = &outcome else {
        // Pending and NotWithinTolerance are recomputed, never persisted (B3D-WP-08-48).
        return Ok((outcome, None));
    };

    let raw = encode_calcert(cert)?;
    let cdig = cert_digest(cert)?;
    let mut cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.calcert.cas_open"))?;
    let root = cas
        .put_bytes(&raw)
        .map_err(|_| r218("forecast.calcert.cas_put"))?
        .root;

    let lrec = LedgerRecord {
        cell: CELL_FCST,
        epoch: expected.epoch,
        seq: expected.seq + 1,
        prev: expected.digest,
        body: root,
        cites: Vec::new(),
        kind: RecordKind::Custom(CUSTOM_CALIBRATION_CERTIFICATE),
        author: Some(caller),
        recorded: reg.ledger_clock(),
    };
    let rec_dig = record_digest(&lrec).map_err(|_| r218("forecast.calcert.rec_dig"))?;
    let mut journal = reg.open_fcst_journal()?;
    let anchor = journal.anchor().map_err(map_store_err_to_refusal)?;
    journal
        .append(expected, &anchor, &[lrec], |_| Ok(()))
        .map_err(map_store_err_to_refusal)?;

    Ok((outcome, Some((CalibRecordId(rec_dig), cdig))))
}

/// Read all committed `FMT-CALCERT-1` certificates for `segment` and verify each against
/// re-derived `expected_digests` when supplied (any mismatched/hand-appended certificate
/// refuses `FFOREST-REF-232`, exit 3; `NL-8`).
pub fn load_verified_certificates(
    reg: &FcstRegistry,
    segment: &SegmentKey,
    expected_digests: Option<&BTreeSet<Digest32>>,
) -> Result<Vec<CommittedCertificate>, Refusal> {
    let journal = reg.open_fcst_journal()?;
    let records = journal.records().map_err(map_store_err_to_refusal)?;
    let cas = CasStore::open(reg.base()).map_err(|_| r218("forecast.calcert.cas_open"))?;
    let mut out = Vec::new();
    for rec in &records {
        if rec.kind != RecordKind::Custom(CUSTOM_CALIBRATION_CERTIFICATE) {
            continue;
        }
        let bytes = cas
            .get(rec.body, 16 * 1024 * 1024)
            .map_err(|_| r218("forecast.calcert.cas_get"))?;
        let cert = decode_calcert(&bytes).map_err(|_| r232("forecast.calcert.tampered_bytes"))?;
        if &cert.segment != segment {
            continue;
        }
        let cdig = cert_digest(&cert)?;
        if let Some(expected) = expected_digests
            && !expected.contains(&cdig)
        {
            return Err(r232("forecast.calcert.unverified_or_hand_appended"));
        }
        let rdig = record_digest(rec).map_err(|_| r218("forecast.calcert.rec_dig"))?;
        out.push(CommittedCertificate {
            seq: rec.seq,
            record_digest: rdig,
            cert_digest: cdig,
            certificate: cert,
        });
    }
    Ok(out)
}

/// Read-time suspension state for a segment's calibration certificates (`BD-283` Scope F,
/// `B3D-WP-08-26`, `B3D-WP-08-48`).
#[derive(Clone, Default)]
pub struct SuspensionContext<'a> {
    /// Optional `InvestigationStore` checked for open/alarmed cases in `segment`.
    pub investigations: Option<&'a InvestigationStore>,
    /// Active certifying (`ProofBacked`, non-Diagnostic) drift or monitor alarms for `segment`.
    pub certifying_alarm_active: bool,
    /// Diagnostic-only alarms are displayed only and NEVER suspend certificates (`B3D-WP-08-26`).
    pub diagnostic_alarm_active: bool,
}

/// Mint verified `CalibrationEvidence` for a segment (`BD-283` Scope G, `B3D-WP-01a-49`,
/// `B3D-WP-08-27`, `B3D-WP-08-48`, `B3D-LEAD-18c`).
///
/// - Mints `ProspectiveReceipt` for every verified gate-eligible prospective settlement receipt
///   (never from `WorldKind::Sim` for Real lanes, never from `WorldKind::Replay`).
/// - Mints `WithinToleranceCert` ONLY for committed certificates that are:
///   1. verified against re-derived digests (else `232`),
///   2. unexpired (`as_of < cert.expires_at`), AND
///   3. unsuspended (no certifying alarm and no open/alarmed `BD-276` `InvestigationCase`).
pub fn calibration_evidence(
    reg: &FcstRegistry,
    segment: &SegmentKey,
    scope: Digest32,
    as_of: ForestTime,
    suspension: &SuspensionContext<'_>,
    expected_cert_digests: Option<&BTreeSet<Digest32>>,
) -> Result<Vec<CalibrationEvidence>, Refusal> {
    let seg_dig = segment_digest(segment)?;
    let mut out = Vec::new();

    // 1. ProspectiveReceipt evidence from verified non-Replay settlements (and never Sim for Real).
    let settlements = list_settlements(reg)?;
    if !matches!(reg.world(), WorldKind::Replay { .. }) {
        for s in &settlements {
            if &s.receipt.segment != segment {
                continue;
            }
            out.push(CalibrationEvidence::verified(
                CalibRecordId(s.record_digest),
                CalibEvidenceKind::ProspectiveReceipt,
                scope,
                seg_dig,
                None,
                None,
                None,
            ));
        }
    }

    // 2. Check read-time certificate suspension (certifying alarms or open BD-276 cases).
    let mut suspended = suspension.certifying_alarm_active;
    if let Some(inv) = suspension.investigations {
        let open = inv.open_cases(segment)?;
        if !open.value.is_empty() {
            suspended = true;
        }
    }
    if suspended {
        return Ok(out);
    }

    // 3. WithinToleranceCert evidence for every committed, verified, unexpired certificate.
    let certs = load_verified_certificates(reg, segment, expected_cert_digests)?;
    for c in certs {
        if as_of >= c.certificate.expires_at {
            continue;
        }
        let cert_scope = cal_cert_scope(&c.certificate)?;
        out.push(CalibrationEvidence::verified(
            CalibRecordId(c.record_digest),
            CalibEvidenceKind::WithinToleranceCert,
            cert_scope.digest(),
            seg_dig,
            None,
            None,
            Some(c.cert_digest),
        ));
    }

    Ok(out)
}

/// Mint `CalibrationEvidence { kind: Hindcast, split: Some(split), certificate: None }` for a
/// committed hindcast receipt (`BD-284`, `B3D-WP-08-50 (5)`, `NL-12`).
///
/// Hindcast receipts remain queryable and inform discovery weight (`BD-286`), and BD-045 derives
/// `HindcastOnly { split }` — NEVER `WithinTolerance`.
pub fn hindcast_evidence(
    record: CalibRecordId,
    scope: Digest32,
    segment: &SegmentKey,
    split: VintageSplitId,
) -> Result<CalibrationEvidence, Refusal> {
    let seg_dig = segment_digest(segment)?;
    Ok(CalibrationEvidence::verified(
        record,
        CalibEvidenceKind::Hindcast,
        scope,
        seg_dig,
        None,
        Some(split),
        None,
    ))
}

/// Authority evidence snapshot queried by §28 earned autonomy (`BD-286` Scope / Acceptance).
#[derive(Clone, Debug, PartialEq)]
pub struct AuthorityEvidence {
    pub segment: SegmentKey,
    pub settled_units: usize,
    pub active_certificates: Vec<(CalibRecordId, Digest32, CalCertScope)>,
    pub suspended_by_alarm_or_case: bool,
    pub recomputed_weights: Vec<f64>,
    pub exclusion: Exclusion,
    pub rendered_skill: Option<SkillSentence>,
    pub calibration_evidence: Vec<CalibrationEvidence>,
}

/// Inputs for one end-to-end §10.7 honesty-loop evaluation (`BD-286` steps 3–5).
#[derive(Clone)]
pub struct HonestyLoopRequest<'a> {
    pub study_id: StudyId,
    pub segment: &'a SegmentKey,
    pub claim: &'a Claim,
    pub claim_scope: Digest32,
    pub as_of: ForestTime,
    pub policy: fforest_core::ids::PolicyDigest,
    pub facts: &'a StateFacts,
    pub member_prior_weights: &'a [Ratio],
    /// Cumulative proper-score losses per member recomputed from committed `FMT-SETTLE-2` receipts.
    pub member_cum_losses: &'a [f64],
    pub eta: f64,
    pub hindcast_only: bool,
    pub causal_identified: bool,
    pub sign_e: f64,
    pub sign_k: u32,
    pub sign_informative: u32,
    pub crossing_view: Option<(&'a CrossingView, RaceEstimand)>,
    pub alarm_settlement: Digest32,
    pub alarm_registrar: &'a Principal,
    pub alarm_candidates: &'a [AlarmCandidate],
    pub suspension: &'a SuspensionContext<'a>,
    pub expected_cert_digests: Option<&'a BTreeSet<Digest32>>,
}

/// Output of one end-to-end §10.7 honesty-loop evaluation (`BD-286` steps 3–5).
#[derive(Clone, Debug)]
pub struct HonestyLoopOutcome {
    pub authority: AuthorityEvidence,
    pub assessment: ClaimAssessment,
    pub new_alarms: Vec<InvestigationCase>,
}

/// Execute §10.7 steps 3–5 over committed `CELL-FCST` settlements and certificates (`BD-286`):
///
/// 1. Loads `StudyRecord` and refuses `181` on `ValidationOnly` studies (`B3D-LEAD-22f`).
/// 2. Recomputes member weights on the fly from settled receipts (no gym weight record exists,
///    `B3D-WP-08-55`); applies vintage-pinned `StudyRecord.hindcast_weight` to lower discovery
///    weight without removing any class (`ADR-FCST-06`).
/// 3. Runs `BD-276` `scan_alarms` over settled monitor crossings (`B3D-WP-08-61`).
/// 4. Evaluates sign-pruning exclusion (never pruning confounded causal mechanisms).
/// 5. Renders the §10.7 skill sentence ONLY when supported (refusing `226` on unsupported raw
///    skill or opposite-sign raw/normalized discrepancy).
/// 6. Attaches `BD-283` `WithinToleranceCert` evidence by digest (never mints a separate colour
///    certificate, `B3D-LEAD-18c`) and runs real K0 BD-045 `assess` so `Color::Validated` is
///    derived strictly when a scope-matched unexpired unsuspended `WithinToleranceCert` exists.
pub fn run_honesty_loop(
    reg: &FcstRegistry,
    req: &HonestyLoopRequest<'_>,
) -> Result<HonestyLoopOutcome, Refusal> {
    let study = load_study_by_id(reg, req.study_id)?;

    // Step 3: recompute weights from receipts (181 on ValidationOnly).
    let losses: Vec<CumulativeLoss> = req
        .member_cum_losses
        .iter()
        .copied()
        .map(CumulativeLoss)
        .collect();
    let mut w = weights_for_study(
        study.purpose,
        req.member_prior_weights,
        &losses,
        LearningRate(req.eta),
    )?;
    if req.hindcast_only {
        for wi in &mut w {
            *wi = discovery_weight(DiscoveryWeight(*wi), study.hindcast_weight)?;
        }
    }

    // Step 4: sign exclusion (181 on ValidationOnly; confounded causal => Ambiguity).
    let excl = exclusion_for_study(
        study.purpose,
        req.causal_identified,
        EValue(req.sign_e),
        req.sign_k,
        req.sign_informative,
    )?;

    // Scan alarms for BD-276 investigation automaton (B3D-WP-08-61).
    let active_keys: BTreeSet<_> = req
        .suspension
        .investigations
        .map(|inv| {
            inv.open_cases(req.segment)
                .map(|a| a.value.into_iter().map(|c| c.key).collect())
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let new_alarms = scan_alarms(
        req.alarm_settlement,
        req.alarm_candidates,
        &active_keys,
        req.alarm_registrar,
    );

    // Render §10.7 skill sentence if requested (226 on unsupported raw skill).
    let rendered_skill = match req.crossing_view {
        Some((cv, requested)) => Some(render_skill(cv, requested)?),
        None => None,
    };

    // Collect committed settlements & BD-283 CalibrationEvidence (by digest, B3D-LEAD-18c).
    let settled: Vec<CommittedSettlement> = list_settlements(reg)?
        .into_iter()
        .filter(|s| &s.receipt.segment == req.segment)
        .collect();
    let evidence = calibration_evidence(
        reg,
        req.segment,
        req.claim_scope,
        req.as_of,
        req.suspension,
        req.expected_cert_digests,
    )?;

    let mut suspended = req.suspension.certifying_alarm_active;
    if let Some(inv) = req.suspension.investigations
        && !inv.open_cases(req.segment)?.value.is_empty()
    {
        suspended = true;
    }

    let mut active_certs = Vec::new();
    if !suspended {
        for c in load_verified_certificates(reg, req.segment, req.expected_cert_digests)? {
            if req.as_of < c.certificate.expires_at {
                active_certs.push((
                    CalibRecordId(c.record_digest),
                    c.cert_digest,
                    cal_cert_scope(&c.certificate)?,
                ));
            }
        }
    }

    // Step 5: run real BD-045 K0 `assess` — `Color::Validated` requires scope-matched
    // `WithinToleranceCert` evidence (NL-4).
    let anchor = reg.open_fcst_journal()?.anchor().map_err(map_store_err_to_refusal)?;
    let assessment = assess(
        req.claim,
        AssessAt {
            as_of: req.as_of,
            anchor,
            policy: req.policy,
        },
        &[],
        &AssessEvidence {
            calibration: &evidence,
            acts: &[],
            facts: req.facts,
        },
    )?;

    Ok(HonestyLoopOutcome {
        authority: AuthorityEvidence {
            segment: req.segment.clone(),
            settled_units: settled.len(),
            active_certificates: active_certs,
            suspended_by_alarm_or_case: suspended,
            recomputed_weights: w,
            exclusion: excl,
            rendered_skill,
            calibration_evidence: evidence,
        },
        assessment,
        new_alarms,
    })
}

/// Convenience check: whether a `ClaimAssessment` reached `Color::Validated`.
pub fn is_validated_color(a: &ClaimAssessment) -> bool {
    matches!(a.color(), Color::Validated { .. })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast_registry::investigation::InvestigationStore;
    use crate::forecast_registry::settle::commit_settlement;
    use crate::ledger::store::{StorageModel, StoreOptions};
    use fforest_claim::claim::interval::IntervalEnds;
    use fforest_claim::claim::provenance::ProvenanceNode;
    use fforest_claim::claim::representation::Representation;
    use fforest_claim::claim::support::{Additivity, SpatialSupport, Support, TemporalSupport};
    use fforest_claim::claim::{ClaimDraft, EpistemicStatus, TransformCap};
    use fforest_claim::measurand::MeasurandFamily;
    use fforest_core::authz::Label;
    use fforest_core::data_contract::{LicenceTier, OutcomeVintageRule, RowState};
    use fforest_core::ids::{
        Anchor, AnchorPoint, AnchorRef, CELL_CLAIM, ClaimId, FamilyDigest, ForecastRef, HostId,
        LaneId, MethodEditionId, PersonId, PolicyDigest, QuestionId, RegionId, ResolverId, RoleId,
        SessionId, Sha256, SnapshotId, SubjectRef, TenantId, TruthCommitment, Url, WorldId,
    };
    use fforest_core::kernelctl::DeterminismClass;
    use fforest_core::refusal::{REF_226, REF_228};
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::{Days, RecordRef, TemporalStamp, TimeEvidence, TimeInterval, TimeSource};
    use fforest_core::units::{
        BasisSet, DistSpec, EvidenceClass, ExactQty, FamilyKind, MeasUnit, MeasurandId, QtySpec,
        QuantityKind, ValidityBox,
    };
    use fforest_verify::forecast::calcert::{
        CertDesign, MetricObservation, MissingnessRule, cal_cert_scope, cert_digest,
    };
    use fforest_verify::forecast::investigation::MonitorKey;
    use fforest_verify::forecast::power::{ArchiveStats, PowerAdmission, admit_detailed, required_n};
    use fforest_verify::forecast::regime::vintage_split_id;
    use fforest_verify::forecast::settle::{
        MonitorSet, SettlementReceipt, SlotInput, SlotState, StudyView, settle_unit,
    };
    use fforest_verify::forecast::{
        CorrectionTag, ForecasterIdentity, LanePower, MetricStatistic, StudyPurpose, UpdateDesign,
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
            .join(format!("ff-hon-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn writable_opts() -> StoreOptions {
        let evidence = Digest32::derive("BD-283-286/test/storage", b"ext4-or-apfs");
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
            world: WorldId(Digest32([0x83; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([0x84; 32])),
                Digest32([0x85; 32]),
                Vec::new(),
                HostId::new("hon-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn real_world() -> WorldKind {
        WorldKind::Real {
            tenant: TenantId::new("public").unwrap(),
        }
    }

    fn replay_world() -> WorldKind {
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::EPOCH,
                Anchor::new(vec![]).unwrap(),
                None,
            )),
        }
    }

    fn human() -> Principal {
        Principal::Human {
            person: PersonId::new("owner").unwrap(),
            role: RoleId::new("steward").unwrap(),
        }
    }

    fn agent() -> Principal {
        Principal::Agent {
            program: "loop".into(),
            model: "m1".into(),
            version: "1".into(),
            session: SessionId::new("s-hon").unwrap(),
        }
    }

    fn ts_days(d: i64) -> ForestTime {
        ForestTime::from_micros(d * 86_400_000_000)
    }

    fn bounds(lo_d: i64, hi_d: i64) -> TimeBounds {
        TimeBounds::new(
            ts_days(lo_d),
            ts_days(hi_d),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap()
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
            LaneId::new("ttpt.pine_saw").unwrap(),
            RegionId::new("us-south").unwrap(),
            Days(90),
            f,
            CorrectionTag::Raw,
        )
    }

    fn sample_study(
        seg: &SegmentKey,
        regime: TestRegime,
        purpose: StudyPurpose,
        power: Option<LanePower>,
    ) -> StudyRecord {
        StudyRecord {
            version: 1,
            lane: seg.lane.clone(),
            calendar: vec![ts_days(90), ts_days(180)],
            roster: vec![
                (ts_days(90), QuestionId(Digest32([1; 32]))),
                (ts_days(180), QuestionId(Digest32([2; 32]))),
            ],
            design: UpdateDesign::SubQuarterSlice { m_b: 2 },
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
            resolver: ResolverId::new("ttpt-v1").unwrap(),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring: ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(5, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            },
            domain: Some(Interval::new(0.0, 100.0).unwrap()),
            regime,
            clusters: vec![("c1".into(), 2)],
            hindcast_weight: Ratio::new(1, 2).unwrap(),
            tolerances: vec![],
            power,
            purpose,
        }
    }

    fn positive_cert_inputs(
        study_id: StudyId,
        seg: &SegmentKey,
        regime: TestRegime,
        purpose: StudyPurpose,
    ) -> CertInputs {
        let band = |lo: i128, hi: i128| IntervalEnds::Closed {
            lo: ExactQty::new(lo, 2, MeasUnit(0)),
            hi: ExactQty::new(hi, 2, MeasUnit(0)),
        };
        CertInputs {
            study: study_id,
            purpose,
            regime,
            segment: seg.clone(),
            anchor: Anchor::new(vec![]).unwrap(),
            population: Digest32([0x22; 32]),
            period: TimeInterval::new(ts_days(0), ts_days(365)).unwrap(),
            horizon: TimeInterval::new(ts_days(365), ts_days(455)).unwrap(),
            alpha: Ratio::new(1, 20).unwrap(),
            design: CertDesign::HoeffdingFixedN {
                looks_allocated: None,
            },
            missingness_rule: MissingnessRule::WorstCaseBounds,
            bounded_domain: true,
            repeated_looks: 1,
            observations: vec![
                MetricObservation {
                    statistic: MetricStatistic::Coverage {
                        level: Ratio::new(4, 5).unwrap(),
                    },
                    acceptable: band(75, 85),
                    total_units: 2000,
                    missing_units: 20,
                    resolved_sum: 1584.0,
                    target: Digest32([0xA1; 32]),
                    conditioning: Digest32([0xB1; 32]),
                },
                MetricObservation {
                    statistic: MetricStatistic::NormalizedWidth,
                    acceptable: band(10, 40),
                    total_units: 2000,
                    missing_units: 20,
                    resolved_sum: 495.0,
                    target: Digest32([0xA2; 32]),
                    conditioning: Digest32([0xB2; 32]),
                },
            ],
        }
    }

    fn make_claim_for_scope(seg: &SegmentKey, scope: Digest32) -> Claim {
        let transform = Digest32::derive("BD-286/test-claim", b"v1");
        let docs = vec![DocRef::ReferenceOnly {
            locator: Url::parse("urn:fforest:claim:bd286").unwrap(),
            sha256: Sha256([0x33; 32]),
            licence: LicenceTier::T1PublicDomain,
        }];
        let (provenance, provenance_spill) =
            ProvenanceNode::from_edges(vec![], transform, vec![], docs).unwrap().into_parts();
        let draft = ClaimDraft {
            world: real_world(),
            subject: SubjectRef(scope),
            measurand: seg.estimand.clone(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(0),
                bases: seg.estimand.bases.clone(),
                scale: Some(2),
            },
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(seg.region.clone()),
                time: TemporalSupport::Span(Interval::new(ts_days(365), ts_days(455)).unwrap()),
                cluster: None,
            },
            additivity: Additivity::NonAdditive { rule: None },
            repr: Representation::Closed(DistSpec::Normal { mu: 25.0, sd: 2.0 }),
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: ValidityBox::new(vec![]).unwrap(),
            provenance,
            provenance_spill,
            confidentiality: Label::public(),
            origin: human(),
            forecast: Some(ForecastRef(scope)),
            time: TemporalStamp {
                valid: Interval::new(ts_days(365), ts_days(455)).unwrap(),
                collected: None,
                available: bounds(360, 360),
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: 1,
                    at: bounds(360, 360),
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        };
        let cap = TransformCap::leaf(transform, EvidenceClass::ModelledUncalibrated, false);
        Claim::new(draft, &[], cap).unwrap()
    }

    fn clean_facts() -> StateFacts {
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

    #[test]
    fn short_lane_refuses_226_and_projected_unknown_and_n_eff_never_admits() {
        let cut = ForestTime::from_micros(1_767_225_600_000_000); // 2026-01-01
        let err = admit_detailed(&PowerAdmission {
            raw_n: 300,
            n_req: Some(546),
            n_eff: 600.0, // even high n_eff NEVER admits when raw_n < n_req!
            last_cut: cut,
            rate_per_year: Ratio::new(290, 1).unwrap(),
        })
        .unwrap_err();
        assert_eq!(err.refusal.code(), REF_226);
        assert_eq!(err.refusal.exit().0, 3);
        assert!(err.what.contains("raw n=300 < n_req=546"));
        assert!(err.what.contains("n_eff=600.0 (diagnostic)"));
        assert!(err.fix_hint.starts_with("projected 2026-"));

        // Zero rate gives "projected unknown".
        let err0 = admit_detailed(&PowerAdmission {
            raw_n: 300,
            n_req: Some(546),
            n_eff: 12.0,
            last_cut: cut,
            rate_per_year: Ratio::ZERO,
        })
        .unwrap_err();
        assert_eq!(err0.fix_hint, "projected unknown");

        // Raw n >= n_req admits even when diagnostic n_eff is small!
        assert!(
            admit_power(&PowerAdmission {
                raw_n: 546,
                n_req: Some(546),
                n_eff: 12.0,
                last_cut: cut,
                rate_per_year: Ratio::new(290, 1).unwrap(),
            })
            .is_ok()
        );
    }

    #[test]
    fn required_n_from_archive_and_admission_reads_study_record() {
        let fc = sample_forecaster();
        let seg = sample_seg(&fc);
        let st = sample_study(
            &seg,
            TestRegime::AnytimeValid,
            StudyPurpose::Calibration,
            Some(LanePower {
                delta: Ratio::new(1, 5).unwrap(),
                sd_d: Ratio::ONE,
                rho_upper: Ratio::new(68, 10_000).unwrap(),
                missing: Ratio::ZERO,
                refused: Ratio::ZERO,
                rate_per_year: Ratio::new(290, 1).unwrap(),
                n_req: 570,
            }),
        );
        let n_zero = required_n(
            &st,
            &ArchiveStats {
                f_observed: 0.0,
                quarters: 40,
                per_quarter: 72,
                q05: Some(1.0),
                runs: 2000,
                max_sales: 1200,
                threshold: 40.0,
                key: fforest_core::rand::PhiloxKey {
                    seed: 283,
                    kernel: 0x2831_0001,
                    tile: 0,
                },
            },
        )
        .unwrap();
        assert!(n_zero.abs_diff(546) <= 22, "n_zero={n_zero}");

        // Descriptive study (power = None) refuses 226 through compute_gate_eligibility.
        let dir = temp_dir("desc_226");
        let mut reg = FcstRegistry::open(&dir, sim_world(), writable_opts()).unwrap();
        let desc_study = sample_study(&seg, TestRegime::AnytimeValid, StudyPurpose::Calibration, None);
        let h0 = reg.expected_head().unwrap();
        let (sid, _) = reg.commit_study(&desc_study, human(), h0).unwrap();
        let manifest_p8 = br#"{"forecaster":"a","info_set":"b","session":"s"}"#;
        let mut admitted = BTreeSet::new();
        admitted.insert(fforest_verify::forecast::execution_manifest_digest(manifest_p8).unwrap());
        let g = compute_gate_eligibility(
            &reg,
            &GateEligibilityCheck {
                study_id: sid,
                segment: &seg,
                batch_seqs: &[1],
                earliest_available_lo: None,
                info_sets: &InfoSetSnapshots::default(),
                manifest: &ExecutionManifestCheck {
                    forecaster: &fc,
                    manifest_p8,
                    admitted_manifests: &admitted,
                },
                raw_settled_n: 1000,
                diagnostic_n_eff: 1000.0,
                last_cut: ts_days(90),
                is_registered_output: true,
            },
        )
        .unwrap();
        assert!(!g.is_eligible());
        assert!(g.failing_codes().contains(&226));

        // Non-admitted execution manifest yields 229.
        let empty = BTreeSet::new();
        let g229 = compute_gate_eligibility(
            &reg,
            &GateEligibilityCheck {
                study_id: sid,
                segment: &seg,
                batch_seqs: &[1],
                earliest_available_lo: None,
                info_sets: &InfoSetSnapshots::default(),
                manifest: &ExecutionManifestCheck {
                    forecaster: &fc,
                    manifest_p8,
                    admitted_manifests: &empty,
                },
                raw_settled_n: 1000,
                diagnostic_n_eff: 1000.0,
                last_cut: ts_days(90),
                is_registered_output: true,
            },
        )
        .unwrap();
        assert!(g229.failing_codes().contains(&229));
    }

    #[test]
    fn hindcast_228_hindcast_only_and_mixed_regime_230() {
        let dir = temp_dir("hindcast_228");
        let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let seg = sample_seg(&fc);
        let study = sample_study(
            &seg,
            TestRegime::AnytimeValid,
            StudyPurpose::Calibration,
            None,
        );
        let h0 = reg.expected_head().unwrap();
        let (sid, _) = reg.commit_study(&study, human(), h0).unwrap();

        // 1. Replay hindcast offered as prospective refuses 228 (exit 3) naming ForecastId & NL-12.
        let replay_row = ProspectiveCheckRow {
            forecast_id: ForecastId(Digest32([0xAA; 32])),
            world: replay_world(),
            rule: RegistrationRule::Strict,
            window: Interval::new(ts_days(100), ts_days(200)).unwrap(),
            receipt_at: bounds(10, 20),
            outcome_available: bounds(250, 260),
        };
        let cert_in = positive_cert_inputs(sid, &seg, TestRegime::AnytimeValid, StudyPurpose::Calibration);
        let h1 = reg.expected_head().unwrap();
        let e228 = commit_certificate(&mut reg, &cert_in, &[replay_row], human(), h1).unwrap_err();
        assert_eq!(e228.code(), REF_228);
        assert_eq!(e228.exit().0, 3);
        assert!(e228.fix_hint().contains("NL-12"));
        assert_eq!(reg.expected_head().unwrap().seq, h1.seq);

        // 2. Late Real-world forecast (at.hi == available.lo) refuses 228 too!
        let late_row = ProspectiveCheckRow {
            forecast_id: ForecastId(Digest32([0xBB; 32])),
            world: real_world(),
            rule: RegistrationRule::Availability,
            window: Interval::new(ts_days(100), ts_days(200)).unwrap(),
            receipt_at: bounds(200, 250),
            outcome_available: bounds(250, 260),
        };
        assert_eq!(guard_prospective(&[late_row]).unwrap_err().code(), REF_228);

        // 3. Hindcast receipts mint Hindcast evidence -> BD-045 derives HindcastOnly { split }, NEVER WithinTolerance.
        let split = vintage_split_id(
            TimeInterval::new(ts_days(0), ts_days(365)).unwrap(),
            ts_days(-1),
            &[SnapshotId(Digest32([1; 32]))],
        );
        let scope = Digest32([0x44; 32]);
        let hev = hindcast_evidence(CalibRecordId(Digest32([0x12; 32])), scope, &seg, split).unwrap();
        let claim = make_claim_for_scope(&seg, scope);
        let anchor = reg.open_fcst_journal().unwrap().anchor().unwrap();
        let assessed = assess(
            &claim,
            AssessAt {
                as_of: ts_days(370),
                anchor,
                policy: PolicyDigest(Digest32([0xEE; 32])),
            },
            &[],
            &AssessEvidence {
                calibration: &[hev],
                acts: &[],
                facts: &clean_facts(),
            },
        )
        .unwrap();
        assert!(
            assessed
                .calibration()
                .contains(&CalibrationFlag::HindcastOnly { split })
        );
        assert!(
            !assessed
                .calibration()
                .iter()
                .any(|f| matches!(f, CalibrationFlag::WithinTolerance(_)))
        );
        assert!(!matches!(assessed.color(), Color::Validated { .. }));

        // 4. Mixed regime (FixedN attached to AnytimeValid study) refuses 230 (exit 3), head unchanged.
        let e230 = guard_regime(&reg, sid, TestRegime::FixedN).unwrap_err();
        assert_eq!(e230.code(), REF_230);
        assert_eq!(e230.exit().0, 3);
        assert_eq!(guard_regime(&reg, sid, TestRegime::AnytimeValid).unwrap(), TestRegime::AnytimeValid);

        // 5. Separate FixedN gym study on same questions is accepted cleanly!
        let mut gym_study = sample_study(&seg, TestRegime::FixedN, StudyPurpose::Calibration, None);
        gym_study.calendar = vec![ts_days(91), ts_days(181)];
        let h2 = reg.expected_head().unwrap();
        let (gym_sid, _) = reg.commit_study(&gym_study, human(), h2).unwrap();
        assert_eq!(guard_regime(&reg, gym_sid, TestRegime::FixedN).unwrap(), TestRegime::FixedN);
        assert_eq!(guard_regime(&reg, gym_sid, TestRegime::AnytimeValid).unwrap_err().code(), REF_230);
    }

    #[test]
    fn cert_commit_suspension_hand_set_232_and_validated_color() {
        let dir = temp_dir("cert_validated");
        let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let seg = sample_seg(&fc);
        let study = sample_study(&seg, TestRegime::FixedN, StudyPurpose::Calibration, None);
        let h0 = reg.expected_head().unwrap();
        let (sid, _) = reg.commit_study(&study, human(), h0).unwrap();

        let prospective = ProspectiveCheckRow {
            forecast_id: ForecastId(Digest32([0x10; 32])),
            world: real_world(),
            rule: RegistrationRule::Strict,
            window: Interval::new(ts_days(100), ts_days(200)).unwrap(),
            receipt_at: bounds(10, 20),
            outcome_available: bounds(250, 260),
        };
        let cert_in = positive_cert_inputs(sid, &seg, TestRegime::FixedN, StudyPurpose::Calibration);
        let h1 = reg.expected_head().unwrap();
        let (outcome, committed) =
            commit_certificate(&mut reg, &cert_in, &[prospective], human(), h1).unwrap();
        let CertOutcome::Issued(cert) = outcome else {
            panic!("must issue");
        };
        let (_, cdig) = committed.expect("committed cert");
        let scope = cal_cert_scope(&cert).unwrap();

        // Hand-set calibration checks refuse 232 (exit 3).
        assert_eq!(reject_hand_entered_flag(&CalibrationFlag::Uncalibrated).code(), REF_232);
        assert_eq!(reject_hand_entered_eligibility(true).code(), REF_232);
        let wrong_expected: BTreeSet<Digest32> = [Digest32([0x99; 32])].into_iter().collect();
        assert_eq!(
            load_verified_certificates(&reg, &seg, Some(&wrong_expected))
                .unwrap_err()
                .code(),
            REF_232
        );

        // Scope-matched certificate mints WithinToleranceCert -> BD-045 derives Validated colour!
        let good_expected: BTreeSet<Digest32> = [cdig].into_iter().collect();
        let claim = make_claim_for_scope(&seg, scope.digest());
        let facts = clean_facts();
        let reg_p = agent();
        let out = run_honesty_loop(
            &reg,
            &HonestyLoopRequest {
                study_id: sid,
                segment: &seg,
                claim: &claim,
                claim_scope: scope.digest(),
                as_of: ts_days(400),
                policy: PolicyDigest(Digest32([0xEE; 32])),
                facts: &facts,
                member_prior_weights: &[Ratio::new(1, 2).unwrap(), Ratio::new(1, 2).unwrap()],
                member_cum_losses: &[2.0, 0.0],
                eta: 1.0,
                hindcast_only: false,
                causal_identified: true,
                sign_e: 25.0,
                sign_k: 1,
                sign_informative: 5,
                crossing_view: None,
                alarm_settlement: Digest32([0x33; 32]),
                alarm_registrar: &reg_p,
                alarm_candidates: &[],
                suspension: &SuspensionContext {
                    investigations: None,
                    certifying_alarm_active: false,
                    diagnostic_alarm_active: true, // Diagnostic alarm NEVER suspends!
                },
                expected_cert_digests: Some(&good_expected),
            },
        )
        .unwrap();
        assert!(is_validated_color(&out.assessment), "scope-matched cert yields Validated color");
        assert!((out.authority.recomputed_weights[0] - 0.119_202_922).abs() < 1e-6);

        // Wrong-scope claim does NOT reach Validated colour!
        let wrong_scope_claim = make_claim_for_scope(&seg, Digest32([0xDE; 32]));
        let out_wrong = run_honesty_loop(
            &reg,
            &HonestyLoopRequest {
                study_id: sid,
                segment: &seg,
                claim: &wrong_scope_claim,
                claim_scope: Digest32([0xDE; 32]),
                as_of: ts_days(400),
                policy: PolicyDigest(Digest32([0xEE; 32])),
                facts: &facts,
                member_prior_weights: &[Ratio::new(1, 2).unwrap(), Ratio::new(1, 2).unwrap()],
                member_cum_losses: &[2.0, 0.0],
                eta: 1.0,
                hindcast_only: false,
                causal_identified: true,
                sign_e: 25.0,
                sign_k: 1,
                sign_informative: 5,
                crossing_view: None,
                alarm_settlement: Digest32([0x33; 32]),
                alarm_registrar: &reg_p,
                alarm_candidates: &[],
                suspension: &SuspensionContext::default(),
                expected_cert_digests: Some(&good_expected),
            },
        )
        .unwrap();
        assert!(!is_validated_color(&out_wrong.assessment));

        // Certifying alarm suspends certificate -> no WithinToleranceCert -> not Validated!
        let out_susp = run_honesty_loop(
            &reg,
            &HonestyLoopRequest {
                study_id: sid,
                segment: &seg,
                claim: &claim,
                claim_scope: scope.digest(),
                as_of: ts_days(400),
                policy: PolicyDigest(Digest32([0xEE; 32])),
                facts: &facts,
                member_prior_weights: &[Ratio::new(1, 2).unwrap(), Ratio::new(1, 2).unwrap()],
                member_cum_losses: &[2.0, 0.0],
                eta: 1.0,
                hindcast_only: false,
                causal_identified: true,
                sign_e: 25.0,
                sign_k: 1,
                sign_informative: 5,
                crossing_view: None,
                alarm_settlement: Digest32([0x33; 32]),
                alarm_registrar: &reg_p,
                alarm_candidates: &[],
                suspension: &SuspensionContext {
                    investigations: None,
                    certifying_alarm_active: true,
                    diagnostic_alarm_active: false,
                },
                expected_cert_digests: Some(&good_expected),
            },
        )
        .unwrap();
        assert!(!is_validated_color(&out_susp.assessment));
        assert!(out_susp.authority.suspended_by_alarm_or_case);

        // Open BD-276 InvestigationCase also suspends the certificate!
        let inv_dir = temp_dir("inv_suspends");
        let mut inv = InvestigationStore::open(&inv_dir, sim_world(), writable_opts()).unwrap();
        let ih = inv.fcst_expected_head().unwrap();
        inv.commit_alarms(
            Digest32([0x77; 32]),
            &[AlarmCandidate {
                key: MonitorKey {
                    segment: seg.clone(),
                    monitor: MonitorKind::Coverage,
                    epoch: 0,
                },
                basis: NullBasis::ConditionalMoments,
                e: 110.0,
                threshold: 100.0,
            }],
            &agent(),
            ih,
            ts_days(400),
        )
        .unwrap();
        let ev_open = calibration_evidence(
            &reg,
            &seg,
            scope.digest(),
            ts_days(400),
            &SuspensionContext {
                investigations: Some(&inv),
                certifying_alarm_active: false,
                diagnostic_alarm_active: false,
            },
            Some(&good_expected),
        )
        .unwrap();
        assert!(
            !ev_open
                .iter()
                .any(|e| e.kind() == CalibEvidenceKind::WithinToleranceCert)
        );

        // Expired certificate (as_of >= expires_at = ts_days(455)) mints no WithinToleranceCert!
        let ev_exp = calibration_evidence(
            &reg,
            &seg,
            scope.digest(),
            ts_days(455),
            &SuspensionContext::default(),
            Some(&good_expected),
        )
        .unwrap();
        assert!(
            !ev_exp
                .iter()
                .any(|e| e.kind() == CalibEvidenceKind::WithinToleranceCert)
        );
    }

    #[test]
    fn validation_only_study_weights_and_pruning_181() {
        let dir = temp_dir("valonly_181");
        let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let seg = sample_seg(&fc);
        let study = sample_study(
            &seg,
            TestRegime::FixedN,
            StudyPurpose::ValidationOnly,
            None,
        );
        let h0 = reg.expected_head().unwrap();
        let (sid, _) = reg.commit_study(&study, human(), h0).unwrap();
        let claim = make_claim_for_scope(&seg, Digest32([0x55; 32]));
        let facts = clean_facts();
        let reg_p = agent();
        let err = run_honesty_loop(
            &reg,
            &HonestyLoopRequest {
                study_id: sid,
                segment: &seg,
                claim: &claim,
                claim_scope: Digest32([0x55; 32]),
                as_of: ts_days(400),
                policy: PolicyDigest(Digest32([0xEE; 32])),
                facts: &facts,
                member_prior_weights: &[Ratio::new(1, 2).unwrap(), Ratio::new(1, 2).unwrap()],
                member_cum_losses: &[2.0, 0.0],
                eta: 1.0,
                hindcast_only: false,
                causal_identified: true,
                sign_e: 25.0,
                sign_k: 1,
                sign_informative: 5,
                crossing_view: None,
                alarm_settlement: Digest32([0x33; 32]),
                alarm_registrar: &reg_p,
                alarm_candidates: &[],
                suspension: &SuspensionContext::default(),
                expected_cert_digests: None,
            },
        )
        .unwrap_err();
        assert_eq!(err.exit().0, 3);
        assert!(err.where_().as_str().contains("ref181"));
    }

    #[test]
    fn prospective_settlement_mints_prospective_receipt_evidence() {
        let dir = temp_dir("prosp_receipt");
        let mut reg = FcstRegistry::open(&dir, real_world(), writable_opts()).unwrap();
        let fc = sample_forecaster();
        let seg = sample_seg(&fc);
        let study = sample_study(&seg, TestRegime::AnytimeValid, StudyPurpose::Calibration, None);
        let h0 = reg.expected_head().unwrap();
        let _ = reg.commit_study(&study, human(), h0).unwrap();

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
                locator: Url::parse("urn:fforest:review:prosp").unwrap(),
                sha256: Sha256([0x77; 32]),
                licence: LicenceTier::T1PublicDomain,
            }),
            alpha: Some(Ratio::new(1, 40).unwrap()),
        };
        let adm = ProofAdmission::ReviewedConditionalMoments {
            contract: c.digest().unwrap(),
        };
        let race = PairwiseRace::new(c, RaceEstimand::WeightedRawScore, adm).unwrap();
        let mut mons = MonitorSet::new(
            MonitorKey {
                segment: seg.clone(),
                monitor: MonitorKind::Race,
                epoch: 0,
            },
            race,
        );
        let view = StudyView {
            record: study,
            record_digest: Digest32([0x90; 32]),
            segment: seg.clone(),
            slots: vec![],
            null: Digest32([0x91; 32]),
            null_basis: NullBasis::ConditionalMoments,
            width: Some(100.0),
        };
        let r0: SettlementReceipt = settle_unit(
            &view,
            &UpdateUnit {
                ordinal: 0,
                cut: ts_days(90),
                snapshots: vec![SnapshotId(Digest32([1; 32]))],
            },
            &[SlotInput {
                forecast: ForecastId(Digest32([1; 32])),
                state: SlotState::Resolved {
                    resolution: ClaimId(Digest32([1; 32])),
                },
                base_loss: Some(Ratio::new(4, 5).unwrap()),
                cand_loss: Some(Ratio::new(1, 5).unwrap()),
                span: Ratio::new(5, 1).unwrap(),
                weight: Ratio::ONE,
                coverage_obs: Some(Ratio::ONE),
                pit: None,
            }],
            &mut mons,
            &[],
        )
        .unwrap();
        let h1 = reg.expected_head().unwrap();
        commit_settlement(&mut reg, &r0, &[], None, Some(agent()), h1).unwrap();

        let ev = calibration_evidence(
            &reg,
            &seg,
            Digest32([0x55; 32]),
            ts_days(100),
            &SuspensionContext::default(),
            None,
        )
        .unwrap();
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].kind(), CalibEvidenceKind::ProspectiveReceipt);
        assert_eq!(ev[0].certificate(), None);
        let CertOutcome::Issued(cert) = evaluate_calcert(&positive_cert_inputs(
            view.record.id().unwrap(),
            &seg,
            TestRegime::FixedN,
            StudyPurpose::Calibration,
        ))
        .unwrap() else {
            panic!("must issue");
        };
        assert_eq!(cert_digest(&cert).unwrap().0.len(), 32);
    }
}
