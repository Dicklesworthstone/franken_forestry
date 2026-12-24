//! §10.9 Layer-T `GATE-FCST-02` protected FIA due-roster registration audit, `FMT-GATEADD-1`
//! sensitivity addendum writer/bounds engine, and M1 `<st>.fia.plot_grm` resolver-row builder
//! (`BD-296`, `t-layer` feature, `B3D-WP-00-12`, `B3D-WP-00-15`, `B3D-WP-08-02`, `B3D-WP-08-10`,
//! `B3D-WP-08-73`, `B3D-WP-08-74`, `B3D-WP-08-75`, `B3D-WP-08-76`, `B3D-WP-08-78`,
//! `B3D-WP-08-79`, `B3D-WP-08-94`, `B3D-WP-13-02`, `B3D-LEAD-19c`).
//!
//! Pure Layer T library: zero `fforest-ledger` dependency (`B3D-WP-08-94`), zero raw `PLOT.CN`
//! values ever accepted or emitted, exact rational (`Ratio`) Brier sensitivity bounds.

use crate::forecast::record::RegistrationRule;
use crate::forecast::resolution::ResolutionKind;
use crate::gates::{GateEvidence, GateRegistry, ImportFacts, export_addendum, verify_addendum};
use crate::scores::{LossSpan, ScoringRule, SlotWeights, Span};
use fforest_claim::claim::VerifiedHumanAct;
use fforest_core::assurance::{ClaimType, GateAddendum, GateDef, Verdict};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::fia_due::{FiaRotationPin, FiaSlot, FiaSlotOutcome};
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{
    BeadId, Digest32, ForecastId, GateId, GateRecordId, Principal, QuestionId, SnapshotId, StudyId,
    WitnessDigest,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::refusal::{REF_218, REF_222, REF_224, REF_225, REF_240, Refusal};
use fforest_core::authz::AnchoredTime;
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Canonical gate id in `registries/gates.toml`.
pub const GATE_FCST_02_ID: &str = "GATE-FCST-02";
/// Plan bead id required in `GateMeasurementRecord.bead` (`B3D-WP-00-15`).
pub const BD_296_PLAN_ID: &str = "BD-296";
/// Qualifying threshold for non-GA states (AL=1, SC=45, VA=51; `B3D-WP-08-73`).
pub const NON_GA_MIN_FROZEN_ROWS: usize = 300;
/// FIA state FIPS codes participating in `GATE-FCST-02`.
pub const STATECD_AL: u8 = 1;
pub const STATECD_GA: u8 = 13;
pub const STATECD_SC: u8 = 45;
pub const STATECD_VA: u8 = 51;

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn r222(loc: &str) -> Refusal {
    Refusal::at(REF_222, loc).expect("owned refusal 222")
}

fn r224(loc: &str) -> Refusal {
    Refusal::at(REF_224, loc).expect("owned refusal 224")
}

fn r225(loc: &str) -> Refusal {
    Refusal::at(REF_225, loc).expect("owned refusal 225")
}

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("owned refusal 240")
}

/// Return the `GATE-FCST-02` run scope `"<STATECD>:<Y>"` if `statecd` qualifies to run
/// (`B3D-WP-08-73`): GA (13) always runs; AL (1), SC (45), VA (51) run iff `roster_rows >= 300`.
pub fn qualifying_state_scope(statecd: u8, target_year: u16, roster_rows: usize) -> Option<String> {
    match statecd {
        STATECD_GA => Some(format!("{statecd}:{target_year}")),
        STATECD_AL | STATECD_SC | STATECD_VA if roster_rows >= NON_GA_MIN_FROZEN_ROWS => {
            Some(format!("{statecd}:{target_year}"))
        }
        _ => None,
    }
}

/// State abbreviation for M1 `<st>.fia.plot_grm` resolver rows (`B3D-WP-13-02`).
pub const fn state_abbrev(statecd: u8) -> Option<&'static str> {
    match statecd {
        STATECD_AL => Some("al"),
        STATECD_GA => Some("ga"),
        STATECD_SC => Some("sc"),
        STATECD_VA => Some("va"),
        _ => None,
    }
}

/// Owner-supplied sourced values for an M1 `<st>.fia.plot_grm` `registries/resolvers.toml` row
/// (`B3D-WP-13-02`, `B3D-WP-03-11`). Every field must carry both value and source; any missing
/// entry produces no row and leaves that state's run `Pending`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FiaResolverOwnerValues {
    pub region_domain: Option<(String, String)>,
    pub cluster_unit: Option<(String, String)>,
    pub unit_basis: Option<(String, String)>,
    pub lags: Option<(String, String)>,
    pub cadence: Option<(String, String)>,
}

/// Outcome of M1 `<st>.fia.plot_grm` resolver-row generation (`B3D-WP-13-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FiaResolverRowOutcome {
    /// State does not qualify to run -> emits no resolver row.
    NotRunning,
    /// State qualifies, but at least one owner value or source is missing -> no row, run Pending.
    PendingMissingOwnerValues { missing_fields: Vec<&'static str> },
    /// Complete sourced resolver row ready for `registries/resolvers.toml`.
    Emitted {
        stream_id: String,
        region_domain: String,
        cluster_unit: String,
        unit_basis: String,
        lags: String,
        cadence: String,
        sources: Vec<(&'static str, String)>,
    },
}

fn non_empty_pair(opt: &Option<(String, String)>) -> bool {
    matches!(opt, Some((v, s)) if !v.trim().is_empty() && !s.trim().is_empty())
}

/// Produce `<st>.fia.plot_grm` strictly from owner-supplied sourced values (`B3D-WP-13-02`).
pub fn build_fia_resolver_row(
    statecd: u8,
    target_year: u16,
    roster_rows: usize,
    values: &FiaResolverOwnerValues,
) -> FiaResolverRowOutcome {
    if qualifying_state_scope(statecd, target_year, roster_rows).is_none() {
        return FiaResolverRowOutcome::NotRunning;
    }
    let Some(abbr) = state_abbrev(statecd) else {
        return FiaResolverRowOutcome::NotRunning;
    };
    let mut missing = Vec::new();
    if !non_empty_pair(&values.region_domain) {
        missing.push("region_domain");
    }
    if !non_empty_pair(&values.cluster_unit) {
        missing.push("cluster_unit");
    }
    if !non_empty_pair(&values.unit_basis) {
        missing.push("unit_basis");
    }
    if !non_empty_pair(&values.lags) {
        missing.push("lags");
    }
    if !non_empty_pair(&values.cadence) {
        missing.push("cadence");
    }
    if !missing.is_empty() {
        return FiaResolverRowOutcome::PendingMissingOwnerValues {
            missing_fields: missing,
        };
    }
    let (rd_v, rd_s) = values.region_domain.as_ref().expect("checked").clone();
    let (cu_v, cu_s) = values.cluster_unit.as_ref().expect("checked").clone();
    let (ub_v, ub_s) = values.unit_basis.as_ref().expect("checked").clone();
    let (lg_v, lg_s) = values.lags.as_ref().expect("checked").clone();
    let (cd_v, cd_s) = values.cadence.as_ref().expect("checked").clone();
    FiaResolverRowOutcome::Emitted {
        stream_id: format!("{abbr}.fia.plot_grm"),
        region_domain: rd_v,
        cluster_unit: cu_v,
        unit_basis: ub_v,
        lags: lg_v,
        cadence: cd_v,
        sources: vec![
            ("region_domain", rd_s),
            ("cluster_unit", cu_s),
            ("unit_basis", ub_s),
            ("lags", lg_s),
            ("cadence", cd_s),
        ],
    }
}

/// Verify the seeded `GATE-FCST-02` row in `registries/gates.toml` (`B3D-WP-08-02`).
pub fn verify_fcst02_seeded_row(gates_toml_bytes: &[u8]) -> Result<GateDef, Refusal> {
    let reg = GateRegistry::parse("registries/gates.toml", gates_toml_bytes)?;
    let id = GateId::new(GATE_FCST_02_ID).map_err(|_| r240("gates.fcst02.id"))?;
    let row = reg
        .get(&id)
        .ok_or_else(|| r240("gates.fcst02.missing"))?
        .clone();
    if row.claim != ClaimType::Discipline
        || row.owner.as_str() != "10.9"
        || !row.arms.is_empty()
        || row.alpha.is_some()
        || !row.operating_curve.is_empty()
        || row.alias_of.is_some()
    {
        return Err(r240("gates.fcst02.seeded_mismatch"));
    }
    Ok(row)
}

/// Enforce `B3D-WP-00-15`: `GateMeasurementRecord.bead` must be `"BD-296"`, never a br id.
pub fn verify_fcst02_bead_id(bead: &BeadId) -> Result<(), Refusal> {
    if bead.as_str() != BD_296_PLAN_ID {
        return Err(r240("gates.fcst02.bead_must_be_plan_id"));
    }
    Ok(())
}

// ----------------------------------------------------------------------------- Registration Audit

/// One projected `CELL-FCST` registration pair observed for an FIA due slot (`BD-296` Scope §5).
#[derive(Clone, Debug, PartialEq)]
pub struct FiaRegisteredSlot {
    pub slot: Digest32,
    pub question: QuestionId,
    pub study: StudyId,
    pub procedure: Digest32,
    pub candidate_forecast: ForecastId,
    pub candidate_p: Ratio,
    pub reference_forecast: Option<ForecastId>,
    pub reference_p: Option<Ratio>,
    pub same_transaction_reference: bool,
    pub rule: RegistrationRule,
    pub scoring: ScoringRule,
    pub witness: Option<WitnessDigest>,
    pub witness_gate_eligible: bool,
    pub witness_hi: Option<ForestTime>,
}

/// Complete audit output of one state's M1 `GATE-FCST-02` run (`BD-296` Scope §§5–8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fcst02AuditResult {
    pub scope: String,
    pub study_id: StudyId,
    pub named_procedure: Digest32,
    pub n: u64,
    pub covered: u64,
    pub coverage: Ratio,
    pub late_count: u64,
    pub strict_qualified: bool,
    pub pending_reasons: Vec<String>,
    /// Per-segment coverage counts for segments other than `named_procedure` (never pooled).
    pub other_segment_coverage: BTreeMap<Digest32, u64>,
    pub verdict: Verdict,
}

/// Validate a single live registration attempt before committing (`P4/P5/P6` guards):
/// - missing same-transaction reference `p = 1/2` -> `FFOREST-REF-224` (exit 3),
/// - unwitnessed or witness ineligible -> `FFOREST-REF-225` (exit 3),
/// - `witness_hi >= earliest_field_day` or `witness_hi >= earliest_publication` -> `FFOREST-REF-222` (exit 3).
pub fn validate_fia_slot_registration(
    reg: &FiaRegisteredSlot,
    earliest_field_day: ForestTime,
    earliest_publication: Option<ForestTime>,
) -> Result<(), Refusal> {
    let half = Ratio::new(1, 2).expect("1/2");
    if !reg.same_transaction_reference
        || reg.reference_forecast.is_none()
        || reg.reference_p != Some(half)
    {
        return Err(r224("gates.fcst02.reference_missing"));
    }
    if reg.witness.is_none() || !reg.witness_gate_eligible {
        return Err(r225("gates.fcst02.unwitnessed"));
    }
    let hi = reg.witness_hi.ok_or_else(|| r225("gates.fcst02.witness_hi"))?;
    let effective_limit = match earliest_publication {
        Some(pub_lo) if pub_lo < earliest_field_day => pub_lo,
        _ => earliest_field_day,
    };
    if hi >= effective_limit {
        return Err(r222("gates.fcst02.registered_after_bound"));
    }
    Ok(())
}

fn valid_fia_scoring(scoring: &ScoringRule) -> bool {
    let three_quarters = Ratio::new(3, 4).expect("3/4");
    matches!(
        scoring,
        ScoringRule::Brier {
            span: Span::Constant(s),
            weights: SlotWeights::Equal,
        } if s.value() == three_quarters.as_f64()
    )
}

/// Inputs for auditing one state's protected FIA due roster (`BD-296` Scope §§5–6).
#[derive(Clone, Copy, Debug)]
pub struct FiaAuditInput<'a> {
    pub scope: &'a str,
    pub study_id: StudyId,
    pub named_procedure: Digest32,
    pub roster: &'a [FiaSlot],
    pub rotation_pin: Option<&'a FiaRotationPin>,
    pub rotation_ambiguous: bool,
    pub earliest_publication: Option<ForestTime>,
    pub registrations: &'a [FiaRegisteredSlot],
}

/// Audit one state's protected FIA due roster (`BD-296` Scope §§5–6).
pub fn audit_fia_registration(input: &FiaAuditInput<'_>) -> Result<Fcst02AuditResult, Refusal> {
    let FiaAuditInput {
        scope,
        study_id,
        named_procedure,
        roster,
        rotation_pin,
        rotation_ambiguous,
        earliest_publication,
        registrations,
    } = *input;
    let n = roster.len() as u64;
    let mut pending_reasons = Vec::new();
    if n == 0 {
        pending_reasons.push("empty_roster".to_owned());
    }
    let Some(pin) = rotation_pin else {
        pending_reasons.push("missing_rotation_evidence".to_owned());
        return Ok(Fcst02AuditResult {
            scope: scope.to_owned(),
            study_id,
            named_procedure,
            n,
            covered: 0,
            coverage: Ratio::ZERO,
            late_count: 0,
            strict_qualified: false,
            pending_reasons,
            other_segment_coverage: BTreeMap::new(),
            verdict: Verdict::Pending,
        });
    };
    if rotation_ambiguous {
        pending_reasons.push("ambiguous_rotation_evidence".to_owned());
        return Ok(Fcst02AuditResult {
            scope: scope.to_owned(),
            study_id,
            named_procedure,
            n,
            covered: 0,
            coverage: Ratio::ZERO,
            late_count: 0,
            strict_qualified: false,
            pending_reasons,
            other_segment_coverage: BTreeMap::new(),
            verdict: Verdict::Pending,
        });
    }
    if n == 0 {
        return Ok(Fcst02AuditResult {
            scope: scope.to_owned(),
            study_id,
            named_procedure,
            n: 0,
            covered: 0,
            coverage: Ratio::ZERO,
            late_count: 0,
            strict_qualified: false,
            pending_reasons,
            other_segment_coverage: BTreeMap::new(),
            verdict: Verdict::Pending,
        });
    }

    let roster_slots: BTreeSet<Digest32> = roster.iter().map(|s| s.slot).collect();
    let effective_limit = match earliest_publication {
        Some(pub_lo) if pub_lo < pin.field_day_lo => pub_lo,
        _ => pin.field_day_lo,
    };

    // INV-FCST-2: first registration per (procedure, question, study) counts once.
    let mut seen_named_keys: BTreeSet<(Digest32, QuestionId, StudyId)> = BTreeSet::new();
    let mut covered_named_slots: BTreeSet<Digest32> = BTreeSet::new();
    let mut late_count = 0u64;
    let mut any_named_registration = false;
    let mut other_seen: BTreeMap<Digest32, BTreeSet<Digest32>> = BTreeMap::new();

    for reg in registrations {
        if !roster_slots.contains(&reg.slot) || reg.study != study_id {
            continue;
        }
        let is_named = reg.procedure == named_procedure;
        if is_named {
            any_named_registration = true;
            if !seen_named_keys.insert((reg.procedure, reg.question, reg.study)) {
                // Duplicate registration for the same (procedure, question, study) counts once.
                continue;
            }
        }

        let p_valid = reg.candidate_p >= Ratio::ZERO && reg.candidate_p <= Ratio::ONE;
        let basic_ok = p_valid
            && reg.rule == RegistrationRule::Strict
            && valid_fia_scoring(&reg.scoring);
        if !basic_ok {
            continue;
        }

        match validate_fia_slot_registration(reg, pin.field_day_lo, earliest_publication) {
            Ok(()) => {
                if is_named {
                    covered_named_slots.insert(reg.slot);
                } else {
                    other_seen.entry(reg.procedure).or_default().insert(reg.slot);
                }
            }
            Err(e) => {
                if is_named
                    && e.code() == REF_222
                    && reg.witness_hi.is_some_and(|hi| hi >= effective_limit)
                {
                    late_count += 1;
                }
            }
        }
    }

    let other_segment_coverage: BTreeMap<Digest32, u64> = other_seen
        .into_iter()
        .map(|(proc_id, slots)| (proc_id, slots.len() as u64))
        .collect();

    if !any_named_registration {
        pending_reasons.push("named_candidate_segment_unregistered".to_owned());
        return Ok(Fcst02AuditResult {
            scope: scope.to_owned(),
            study_id,
            named_procedure,
            n,
            covered: 0,
            coverage: Ratio::ZERO,
            late_count,
            strict_qualified: false,
            pending_reasons,
            other_segment_coverage,
            verdict: Verdict::Pending,
        });
    }

    let covered = covered_named_slots.len() as u64;
    let coverage = Ratio::new(covered as i64, n as i64)
        .map_err(|_| r218("gates.fcst02.coverage_ratio"))?;
    let verdict = if covered == n && late_count == 0 {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    Ok(Fcst02AuditResult {
        scope: scope.to_owned(),
        study_id,
        named_procedure,
        n,
        covered,
        coverage,
        late_count,
        strict_qualified: verdict == Verdict::Pass,
        pending_reasons,
        other_segment_coverage,
        verdict,
    })
}

/// Build the canonical P-8 `FFOREST_GATE_MEASURE` object for `GATE-FCST-02` (`B3D-WP-00-12`,
/// `B3D-WP-08-09`, `B3D-WP-08-10`). Contains ZERO `PLOT.CN` strings.
pub fn build_fcst02_measure_doc(
    audit: &Fcst02AuditResult,
    inputs: &[String],
    controls: &[Value],
) -> Vec<u8> {
    let mut results = vec![
        Value::Array(vec![
            Value::str("study"),
            Value::str(audit.study_id.0.to_hex()),
            Value::Bool(true),
        ]),
        Value::Array(vec![
            Value::str("n"),
            Value::str(audit.n.to_string()),
            Value::Bool(audit.n > 0),
        ]),
        Value::Array(vec![
            Value::str("covered"),
            Value::str(audit.covered.to_string()),
            Value::Bool(audit.n > 0 && audit.covered == audit.n),
        ]),
        Value::Array(vec![
            Value::str("coverage"),
            Value::str(audit.coverage.to_string()),
            Value::Bool(audit.coverage == Ratio::ONE),
        ]),
        Value::Array(vec![
            Value::str("late_count"),
            Value::str(audit.late_count.to_string()),
            Value::Bool(audit.late_count == 0),
        ]),
        Value::Array(vec![
            Value::str("pending_reasons"),
            Value::str(audit.pending_reasons.join(",")),
            Value::Bool(audit.pending_reasons.is_empty()),
        ]),
    ];
    for (seg, cnt) in &audit.other_segment_coverage {
        results.push(Value::Array(vec![
            Value::str(format!("other_segment:{}", seg.to_hex())),
            Value::str(cnt.to_string()),
            Value::Bool(true),
        ]));
    }
    let doc = obj([
        ("controls", Value::Array(controls.to_vec())),
        (
            "inputs",
            Value::Array(inputs.iter().map(Value::str).collect()),
        ),
        ("n", Value::Int(i128::from(audit.n))),
        ("n_eff", Value::Null),
        ("results", Value::Array(results)),
        ("synthetic", Value::Bool(false)),
        (
            "thresholds",
            Value::Array(vec![Value::Array(vec![
                Value::str("coverage"),
                Value::str("1/1"),
            ])]),
        ),
    ]);
    canonical::encode(&doc).expect("fcst02 measure doc P-8")
}

// ----------------------------------------------------------------------------- Addendum & Brier Bounds

/// One candidate forecast paired with its strict first-publication [`FiaSlotOutcome`] and
/// registration witness bound (`BD-296` Scope §9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiaOutcomeSlotInput {
    pub slot: Digest32,
    pub candidate_p: Ratio,
    pub witness_hi: ForestTime,
    pub first_publication_at: ForestTime,
    pub resolution_kind: ResolutionKind,
    pub outcome: Option<FiaSlotOutcome>,
}

/// Exact rational sensitivity bounds for `GATE-FCST-02`'s `FMT-GATEADD-1` addendum (`B3D-WP-08-75`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fcst02AddendumBounds {
    pub roster_count: u64,
    pub strict_resolved: u64,
    pub rate: Ratio,
    pub m_lo: Ratio,
    pub m_hi: Ratio,
    pub excludes_zero: bool,
    pub assessment_outcome: EvidenceOutcome,
}

/// Compute exact paired Bernoulli Brier difference `d_i = S(1/2, y) - S(p, y) = 1/4 - (p - y)^2`
/// (`B3D-WP-08-75`: status 1 -> `y = 1`, status 2 -> `y = 0`).
pub fn paired_brier_difference(p: Ratio, status: u8) -> Result<Ratio, Refusal> {
    if p < Ratio::ZERO || p > Ratio::ONE {
        return Err(r218("gates.fcst02.p_out_of_range"));
    }
    let y = match status {
        1 => Ratio::ONE,
        2 => Ratio::ZERO,
        _ => return Err(r218("gates.fcst02.invalid_status_for_brier")),
    };
    let diff = p.checked_sub(y).ok_or_else(|| r218("gates.fcst02.sub"))?;
    let cand_loss = diff
        .checked_mul(diff)
        .ok_or_else(|| r218("gates.fcst02.mul"))?;
    let ref_loss = Ratio::new(1, 4).expect("1/4");
    ref_loss
        .checked_sub(cand_loss)
        .ok_or_else(|| r218("gates.fcst02.brier_diff"))
}

/// Compute exact full-roster paired Brier sensitivity bounds `[m_lo, m_hi]` with unresolved
/// slots imputed at `-3/4` then `+3/4` (`§10.9`, `B3D-WP-08-75`).
///
/// Strict resolution filters out:
/// - non-`First` resolutions (e.g. `Restated(k)` or `Void`: restatements stay separate!),
/// - missing outcomes, `ambiguous == true`, `duplicate == true`,
/// - statuses other than `1` (forest) or `2` (nonforest),
/// - outcomes whose measurement timestamp or first publication does not strictly follow `witness_hi`.
pub fn compute_addendum_bounds(slots: &[FiaOutcomeSlotInput]) -> Result<Fcst02AddendumBounds, Refusal> {
    if slots.is_empty() {
        return Err(r218("gates.fcst02.addendum.empty_roster"));
    }
    let n = slots.len() as i64;
    let mut r = 0i64;
    let mut sum_d = Ratio::ZERO;

    for s in slots {
        if s.resolution_kind != ResolutionKind::First {
            continue;
        }
        let Some(out) = &s.outcome else {
            continue;
        };
        if out.ambiguous || out.duplicate {
            continue;
        }
        let Some(status) = out.status else {
            continue;
        };
        if status != 1 && status != 2 {
            continue;
        }
        let Some(measured) = out.measured else {
            continue;
        };
        // Strict: witness_hi must precede BOTH earliest supported measurement and first publication.
        if s.witness_hi >= measured || s.witness_hi >= s.first_publication_at {
            continue;
        }
        let d_i = paired_brier_difference(s.candidate_p, status)?;
        sum_d = sum_d
            .checked_add(d_i)
            .ok_or_else(|| r218("gates.fcst02.addendum.sum_overflow"))?;
        r += 1;
    }

    let unresolved = Ratio::new(n - r, 1).expect("unresolved");
    let three_quarters = Ratio::new(3, 4).expect("3/4");
    let penalty = unresolved
        .checked_mul(three_quarters)
        .ok_or_else(|| r218("gates.fcst02.addendum.penalty"))?;
    let n_ratio = Ratio::new(n, 1).expect("n");

    let m_lo = sum_d
        .checked_sub(penalty)
        .and_then(|num| num.checked_div(n_ratio))
        .ok_or_else(|| r218("gates.fcst02.addendum.m_lo"))?;
    let m_hi = sum_d
        .checked_add(penalty)
        .and_then(|num| num.checked_div(n_ratio))
        .ok_or_else(|| r218("gates.fcst02.addendum.m_hi"))?;
    let rate = Ratio::new(r, n).map_err(|_| r218("gates.fcst02.addendum.rate"))?;
    let excludes_zero = m_lo > Ratio::ZERO || m_hi < Ratio::ZERO;
    let assessment_outcome = if m_lo > Ratio::ZERO {
        EvidenceOutcome::ConfirmedUseful
    } else if m_hi < Ratio::ZERO {
        EvidenceOutcome::ConfirmedHarmful
    } else {
        EvidenceOutcome::InsufficientEvidence
    };

    Ok(Fcst02AddendumBounds {
        roster_count: n as u64,
        strict_resolved: r as u64,
        rate,
        m_lo,
        m_hi,
        excludes_zero,
        assessment_outcome,
    })
}

/// Built `FMT-GATEADD-1` addendum package (addendum DTO + evidence blob + assessment blob).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltFcst02Addendum {
    pub addendum: GateAddendum,
    pub addendum_p8: Vec<u8>,
    pub addendum_digest: Digest32,
    pub evidence_bytes: Vec<u8>,
    pub evidence_digest: Digest32,
    pub assessment_bytes: Vec<u8>,
    pub assessment_digest: Digest32,
    pub bounds: Fcst02AddendumBounds,
}

/// Parameters for building an `FMT-GATEADD-1` sensitivity addendum (`B3D-WP-08-10`, `B3D-WP-08-75`).
#[derive(Clone, Debug)]
pub struct Fcst02AddendumSpec<'a> {
    pub prior: GateRecordId,
    pub study: StudyId,
    pub scope: &'a str,
    pub prior_verdict: Verdict,
    pub checked_at: AnchoredTime,
    pub approved_by: Principal,
    pub bounds: Fcst02AddendumBounds,
    pub restatement_index: Option<u32>,
}

/// Build an `FMT-GATEADD-1` sensitivity addendum repeating `prior_verdict`, binding `prior` and
/// `study`, with zero new alpha/run/draw spend (`B3D-WP-08-10`, `B3D-WP-08-75`).
pub fn build_fcst02_addendum(
    spec: Fcst02AddendumSpec<'_>,
) -> Result<BuiltFcst02Addendum, Refusal> {
    let Fcst02AddendumSpec {
        prior,
        study,
        scope,
        prior_verdict,
        checked_at,
        approved_by,
        bounds,
        restatement_index,
    } = spec;
    let ev_val = obj([
        ("excludes_zero", Value::Bool(bounds.excludes_zero)),
        ("m_hi", bounds.m_hi.to_value()),
        ("m_lo", bounds.m_lo.to_value()),
        ("rate", bounds.rate.to_value()),
        (
            "restatement",
            restatement_index.map_or(Value::Null, |k| Value::Int(i128::from(k))),
        ),
        ("roster_count", Value::Int(i128::from(bounds.roster_count))),
        ("scope", Value::str(scope)),
        (
            "strict_resolved",
            Value::Int(i128::from(bounds.strict_resolved)),
        ),
        ("study", study.0.to_value()),
    ]);
    let evidence_bytes =
        canonical::encode(&ev_val).map_err(|_| r218("gates.fcst02.addendum.ev_p8"))?;
    let evidence_digest = Digest32(hash_bytes(&evidence_bytes).0);

    let assess_val = obj([
        ("outcome", bounds.assessment_outcome.to_value()),
        ("verdict", Value::str(prior_verdict.as_str())),
    ]);
    let assessment_bytes =
        canonical::encode(&assess_val).map_err(|_| r218("gates.fcst02.addendum.assess_p8"))?;
    let assessment_digest = Digest32(hash_bytes(&assessment_bytes).0);

    let addendum = GateAddendum {
        prior,
        study: study.0,
        new_evidence: evidence_digest,
        checked_at,
        verdict: prior_verdict,
        assessment: assessment_digest,
        approved_by,
    };
    let addendum_p8 = addendum
        .to_p8()
        .map_err(|_| r218("gates.fcst02.addendum.encode"))?;
    let addendum_digest = addendum
        .digest()
        .map_err(|_| r218("gates.fcst02.addendum.digest"))?;

    Ok(BuiltFcst02Addendum {
        addendum,
        addendum_p8,
        addendum_digest,
        evidence_bytes,
        evidence_digest,
        assessment_bytes,
        assessment_digest,
        bounds,
    })
}

/// Fail-closed import gate for `GATE-FCST-02` addenda (`B3D-WP-08-75`):
/// requires an explicit `VerifiedHumanAct` matching `approved_by` and distinct from
/// `prior_import.author`; without it, refuses `240` so the addendum may be exported on disk
/// without ever being imported into `CELL-EVID`.
pub fn verify_and_export_fcst02_addendum(
    root: &Path,
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    built: &BuiltFcst02Addendum,
    prior_import: &ImportFacts,
    approver: Option<&VerifiedHumanAct>,
) -> Result<Digest32, Refusal> {
    let Some(act) = approver else {
        return Err(r240("gates.fcst02.addendum.unapproved_fail_closed"));
    };
    let _ = verify_addendum(src, defs, &built.addendum, prior_import, act)?;
    export_addendum(root, src, defs, &built.addendum, prior_import, act)
}

/// CLI entrypoint for `examples/fcst02_probe.rs` (`e2e/wp08_gate_fcst02.sh`, Layer T).
pub fn run_fcst02_probe_cli() -> i32 {
    use crate::gates::{ExportRecordMeta, FallbackStatus, GateScratchDir};
    use fforest_core::assurance::GitObjectId;
    use fforest_core::ids::{KillId, Milestone, PersonId, RoleId};
    use std::path::PathBuf;

    let ts_days = |d: i64| ForestTime::from_micros(d * 86_400_000_000);
    let r = |n: i64, d: i64| Ratio::new(n, d).expect("ratio");
    let fia_scoring = || ScoringRule::Brier {
        span: Span::Constant(LossSpan::from_ratio(r(3, 4)).expect("3/4")),
        weights: SlotWeights::Equal,
    };
    let make_roster = |n: usize| {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let mut b = [0u8; 32];
            b[0] = (i + 1) as u8;
            b[1] = STATECD_GA;
            out.push(FiaSlot {
                slot: Digest32(b),
                statecd: STATECD_GA,
                prev_invyr: 2021,
                prev_cycle: 10,
                prev_subcycle: 2,
            });
        }
        out.sort_by_key(|s| s.slot.0);
        out
    };
    let sample_pin = || FiaRotationPin {
        statecd: STATECD_GA,
        target_y: 2026,
        prev: (2021, 10, 2),
        target: (11, 2),
        field_day_lo: ts_days(100),
        frame: SnapshotId(Digest32([0x99; 32])),
        evidence: Vec::new(),
    };
    let make_reg = |slot: &FiaSlot, i: u8, study: StudyId, proc_id: Digest32, hi: ForestTime| {
        FiaRegisteredSlot {
            slot: slot.slot,
            question: QuestionId(slot.slot),
            study,
            procedure: proc_id,
            candidate_forecast: ForecastId(Digest32([0x40 + i; 32])),
            candidate_p: r(7, 10),
            reference_forecast: Some(ForecastId(Digest32([0x80 + i; 32]))),
            reference_p: Some(r(1, 2)),
            same_transaction_reference: true,
            rule: RegistrationRule::Strict,
            scoring: fia_scoring(),
            witness: Some(WitnessDigest(Digest32([0xaa; 32]))),
            witness_gate_eligible: true,
            witness_hi: Some(hi),
        }
    };

    let step = std::env::args().nth(1).unwrap_or_default();
    let roster = make_roster(5);
    let pin = sample_pin();
    let study = StudyId(Digest32([0x11; 32]));
    let proc_id = Digest32([0x22; 32]);

    match step.as_str() {
        "build_roster" => {
            println!(
                "{{\"ok\":true,\"step\":\"build_roster\",\"scope\":\"13:2026\",\"rows\":{}}}",
                roster.len()
            );
            0
        }
        "audit_pass" => {
            let regs: Vec<FiaRegisteredSlot> = roster
                .iter()
                .enumerate()
                .map(|(i, s)| make_reg(s, i as u8, study, proc_id, ts_days(90)))
                .collect();
            let res = audit_fia_registration(&FiaAuditInput {
                scope: "13:2026",
                study_id: study,
                named_procedure: proc_id,
                roster: &roster,
                rotation_pin: Some(&pin),
                rotation_ambiguous: false,
                earliest_publication: None,
                registrations: &regs,
            })
            .expect("audit");
            let doc = build_fcst02_measure_doc(&res, &["Cargo.lock".into()], &[]);
            let doc_str = String::from_utf8(doc).expect("utf8");
            if res.verdict != Verdict::Pass || doc_str.contains("PLOT.CN") {
                return 8;
            }
            println!(
                "{{\"ok\":true,\"step\":\"audit_pass\",\"verdict\":\"{}\",\"coverage\":\"{}\"}}",
                res.verdict.as_str(),
                res.coverage
            );
            0
        }
        "planted_p1_p7" => {
            let p1 = audit_fia_registration(&FiaAuditInput {
                scope: "13:2026",
                study_id: study,
                named_procedure: proc_id,
                roster: &[],
                rotation_pin: Some(&pin),
                rotation_ambiguous: false,
                earliest_publication: None,
                registrations: &[],
            })
            .expect("p1");
            let p2 = audit_fia_registration(&FiaAuditInput {
                scope: "13:2026",
                study_id: study,
                named_procedure: proc_id,
                roster: &roster,
                rotation_pin: None,
                rotation_ambiguous: false,
                earliest_publication: None,
                registrations: &[],
            })
            .expect("p2");
            let regs4: Vec<_> = roster
                .iter()
                .take(4)
                .enumerate()
                .map(|(i, s)| make_reg(s, i as u8, study, proc_id, ts_days(90)))
                .collect();
            let p3 = audit_fia_registration(&FiaAuditInput {
                scope: "13:2026",
                study_id: study,
                named_procedure: proc_id,
                roster: &roster,
                rotation_pin: Some(&pin),
                rotation_ambiguous: false,
                earliest_publication: None,
                registrations: &regs4,
            })
            .expect("p3");
            let late_reg = make_reg(&roster[0], 0, study, proc_id, ts_days(100));
            let p4_code = validate_fia_slot_registration(&late_reg, pin.field_day_lo, None)
                .unwrap_err()
                .code();
            let mut noref = make_reg(&roster[0], 0, study, proc_id, ts_days(90));
            noref.same_transaction_reference = false;
            let p5_code = validate_fia_slot_registration(&noref, pin.field_day_lo, None)
                .unwrap_err()
                .code();
            let mut unwit = make_reg(&roster[0], 0, study, proc_id, ts_days(90));
            unwit.witness = None;
            let p6_code = validate_fia_slot_registration(&unwit, pin.field_day_lo, None)
                .unwrap_err()
                .code();
            let dup = audit_fia_registration(&FiaAuditInput {
                scope: "13:2026",
                study_id: study,
                named_procedure: proc_id,
                roster: &roster[..2],
                rotation_pin: Some(&pin),
                rotation_ambiguous: false,
                earliest_publication: None,
                registrations: &[
                    make_reg(&roster[0], 0, study, proc_id, ts_days(90)),
                    make_reg(&roster[0], 1, study, proc_id, ts_days(91)),
                ],
            })
            .expect("p7");

            if p1.verdict == Verdict::Pending
                && p2.verdict == Verdict::Pending
                && p3.verdict == Verdict::Fail
                && p3.coverage == r(4, 5)
                && p4_code == REF_222
                && p5_code == REF_224
                && p6_code == REF_225
                && dup.covered == 1
            {
                println!("{{\"ok\":true,\"step\":\"planted_p1_p7\",\"controls\":7}}");
                0
            } else {
                8
            }
        }
        "addendum_kat" => {
            let slots = vec![
                FiaOutcomeSlotInput {
                    slot: Digest32([1; 32]),
                    candidate_p: r(9, 10),
                    witness_hi: ts_days(90),
                    first_publication_at: ts_days(200),
                    resolution_kind: ResolutionKind::First,
                    outcome: Some(FiaSlotOutcome {
                        slot: Digest32([1; 32]),
                        status: Some(1),
                        measured: Some(ts_days(120)),
                        ambiguous: false,
                        duplicate: false,
                    }),
                },
                FiaOutcomeSlotInput {
                    slot: Digest32([2; 32]),
                    candidate_p: r(1, 5),
                    witness_hi: ts_days(90),
                    first_publication_at: ts_days(200),
                    resolution_kind: ResolutionKind::First,
                    outcome: Some(FiaSlotOutcome {
                        slot: Digest32([2; 32]),
                        status: Some(2),
                        measured: Some(ts_days(125)),
                        ambiguous: false,
                        duplicate: false,
                    }),
                },
                FiaOutcomeSlotInput {
                    slot: Digest32([3; 32]),
                    candidate_p: r(1, 2),
                    witness_hi: ts_days(90),
                    first_publication_at: ts_days(200),
                    resolution_kind: ResolutionKind::First,
                    outcome: None,
                },
                FiaOutcomeSlotInput {
                    slot: Digest32([4; 32]),
                    candidate_p: r(1, 2),
                    witness_hi: ts_days(90),
                    first_publication_at: ts_days(200),
                    resolution_kind: ResolutionKind::First,
                    outcome: None,
                },
            ];
            let b = compute_addendum_bounds(&slots).expect("bounds");
            println!(
                "{{\"ok\":true,\"step\":\"addendum_kat\",\"rate\":\"{}\",\"m_lo\":\"{}\",\"m_hi\":\"{}\",\"excludes_zero\":{}}}",
                b.rate, b.m_lo, b.m_hi, b.excludes_zero
            );
            0
        }
        "addendum_restate" => {
            let approver = Principal::Human {
                person: PersonId::new("bob").expect("p"),
                role: RoleId::new("owner").expect("r"),
            };
            let bounds = compute_addendum_bounds(&[FiaOutcomeSlotInput {
                slot: Digest32([1; 32]),
                candidate_p: r(9, 10),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([1; 32]),
                    status: Some(1),
                    measured: Some(ts_days(120)),
                    ambiguous: false,
                    duplicate: false,
                }),
            }])
            .expect("bounds");
            let first = build_fcst02_addendum(Fcst02AddendumSpec {
                prior: Digest32([0x44; 32]),
                study,
                scope: "13:2026",
                prior_verdict: Verdict::Pass,
                checked_at: AnchoredTime {
                    at: ts_days(200),
                    witness: Some(Digest32([0xbb; 32])),
                },
                approved_by: approver.clone(),
                bounds: bounds.clone(),
                restatement_index: None,
            })
            .expect("first");
            let restate = build_fcst02_addendum(Fcst02AddendumSpec {
                prior: Digest32([0x44; 32]),
                study,
                scope: "13:2026",
                prior_verdict: Verdict::Pass,
                checked_at: AnchoredTime {
                    at: ts_days(260),
                    witness: Some(Digest32([0xbc; 32])),
                },
                approved_by: approver,
                bounds,
                restatement_index: Some(1),
            })
            .expect("restate");
            if first.addendum_digest == restate.addendum_digest {
                return 8;
            }
            println!(
                "{{\"ok\":true,\"step\":\"addendum_restate\",\"first\":\"{}\",\"restate\":\"{}\"}}",
                first.addendum_digest.to_hex(),
                restate.addendum_digest.to_hex()
            );
            0
        }
        "addendum_240" => {
            struct EmptyEvidence;
            impl GateEvidence for EmptyEvidence {
                fn record_bytes(
                    &self,
                    _id: GateRecordId,
                ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
                    Err(r240("probe.missing"))
                }
                fn blob_bytes(&self, _gate: &GateId, _name_hex: &str) -> Result<Vec<u8>, Refusal> {
                    Err(r240("probe.missing"))
                }
                fn commit_tree(&self, _commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
                    Err(r240("probe.missing"))
                }
                fn gates_toml_at_commit(&self, _commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
                    Err(r240("probe.missing"))
                }
                fn exported_runs_for(
                    &self,
                    _gate: &GateId,
                    _milestone: Milestone,
                    _scope: &str,
                ) -> Vec<(u32, GateRecordId)> {
                    vec![]
                }
                fn all_record_ids(&self) -> Vec<GateRecordId> {
                    vec![]
                }
                fn addenda_for(
                    &self,
                    _gate: &GateId,
                    _prior: GateRecordId,
                ) -> Vec<(Digest32, Vec<u8>)> {
                    vec![]
                }
                fn kill_exports(&self, _kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
                    vec![]
                }
                fn kill_support_bytes(
                    &self,
                    _kill: &KillId,
                    _digest: Digest32,
                ) -> Result<Vec<u8>, Refusal> {
                    Err(r240("probe.missing"))
                }
                fn decision_bytes(&self, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
                    Err(r240("probe.missing"))
                }
                fn fallback_status(&self, _kill: &KillId, _disposition: Digest32) -> FallbackStatus {
                    FallbackStatus::default()
                }
                fn advcase_bytes(&self, _key: &str) -> Result<Vec<u8>, Refusal> {
                    Err(r240("probe.missing"))
                }
            }
            let approver = Principal::Human {
                person: PersonId::new("bob").expect("p"),
                role: RoleId::new("owner").expect("r"),
            };
            let bounds = compute_addendum_bounds(&[FiaOutcomeSlotInput {
                slot: Digest32([1; 32]),
                candidate_p: r(9, 10),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([1; 32]),
                    status: Some(1),
                    measured: Some(ts_days(120)),
                    ambiguous: false,
                    duplicate: false,
                }),
            }])
            .expect("bounds");
            let built = build_fcst02_addendum(Fcst02AddendumSpec {
                prior: Digest32([0x44; 32]),
                study,
                scope: "13:2026",
                prior_verdict: Verdict::Pass,
                checked_at: AnchoredTime {
                    at: ts_days(200),
                    witness: Some(Digest32([0xbb; 32])),
                },
                approved_by: approver.clone(),
                bounds,
                restatement_index: None,
            })
            .expect("built");
            let scratch = GateScratchDir::new("fcst02_240").expect("scratch");
            let defs = GateRegistry::from_rows(vec![]).expect("defs");
            let import_facts = ImportFacts {
                author: approver,
                recorded_hi: ts_days(100),
                witness_verified: true,
            };
            match verify_and_export_fcst02_addendum(
                scratch.path(),
                &EmptyEvidence,
                &defs,
                &built,
                &import_facts,
                None,
            ) {
                Ok(_) => 1,
                Err(e) => {
                    println!(
                        "{{\"ok\":false,\"step\":\"addendum_240\",\"refusal\":\"{}\",\"exit\":{}}}",
                        e.code(),
                        e.exit().0
                    );
                    i32::from(e.exit().0)
                }
            }
        }
        "resolver_rows" => {
            let full = FiaResolverOwnerValues {
                region_domain: Some(("AL-state".into(), "owner".into())),
                cluster_unit: Some(("county".into(), "owner".into())),
                unit_basis: Some(("plot_status".into(), "owner".into())),
                lags: Some(("6.8-14.4mo".into(), "C052".into())),
                cadence: Some(("annual".into(), "FIA".into())),
            };
            let o1 = build_fia_resolver_row(STATECD_AL, 2026, 350, &full);
            let mut partial = full.clone();
            partial.cadence = None;
            let o2 = build_fia_resolver_row(STATECD_SC, 2026, 350, &partial);
            let o3 = build_fia_resolver_row(STATECD_VA, 2026, 299, &full);
            if matches!(o1, FiaResolverRowOutcome::Emitted { ref stream_id, .. } if stream_id == "al.fia.plot_grm")
                && matches!(o2, FiaResolverRowOutcome::PendingMissingOwnerValues { .. })
                && o3 == FiaResolverRowOutcome::NotRunning
            {
                println!("{{\"ok\":true,\"step\":\"resolver_rows\",\"emitted\":\"al.fia.plot_grm\"}}");
                0
            } else {
                8
            }
        }
        "seeded_row" => {
            let path =
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml");
            let bytes = std::fs::read(&path).expect("gates.toml");
            let row = verify_fcst02_seeded_row(&bytes).expect("seeded row");
            println!(
                "{{\"ok\":true,\"step\":\"seeded_row\",\"gate\":\"{}\",\"owner\":\"{}\"}}",
                row.id.as_str(),
                row.owner.as_str()
            );
            0
        }
        _ => {
            eprintln!("unknown step: {step}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gates::{ExportRecordMeta, FallbackStatus, revalidate_record};
    use fforest_core::assurance::{FMT_GATEREC_DOMAIN, GateMeasurementRecord, GitObjectId};
    use fforest_core::ids::{HostId, KillId, Milestone, PersonId, RoleId};
    use fforest_core::sha256::sha256;
    use std::path::PathBuf;

    struct MemGateEvidence {
        records: BTreeMap<GateRecordId, (Vec<u8>, Option<ExportRecordMeta>)>,
        blobs: BTreeMap<(String, String), Vec<u8>>,
        commit: GitObjectId,
        tree: GitObjectId,
        gates_toml: Vec<u8>,
    }

    impl GateEvidence for MemGateEvidence {
        fn record_bytes(
            &self,
            id: GateRecordId,
        ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
            self.records
                .get(&id)
                .cloned()
                .ok_or_else(|| r240("gates.fcst02.test.record_missing"))
        }
        fn blob_bytes(&self, gate: &GateId, name_hex: &str) -> Result<Vec<u8>, Refusal> {
            self.blobs
                .get(&(gate.as_str().to_owned(), name_hex.to_owned()))
                .cloned()
                .ok_or_else(|| r240("gates.fcst02.test.blob_missing"))
        }
        fn commit_tree(&self, commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
            if commit == &self.commit {
                Ok(self.tree)
            } else {
                Err(r240("gates.fcst02.test.commit"))
            }
        }
        fn gates_toml_at_commit(&self, commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
            if commit == &self.commit {
                Ok(self.gates_toml.clone())
            } else {
                Err(r240("gates.fcst02.test.toml"))
            }
        }
        fn exported_runs_for(
            &self,
            _gate: &GateId,
            _milestone: Milestone,
            _scope: &str,
        ) -> Vec<(u32, GateRecordId)> {
            vec![]
        }
        fn all_record_ids(&self) -> Vec<GateRecordId> {
            self.records.keys().copied().collect()
        }
        fn addenda_for(&self, _gate: &GateId, _prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)> {
            vec![]
        }
        fn kill_exports(&self, _kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
            vec![]
        }
        fn kill_support_bytes(&self, _kill: &KillId, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
            Err(r240("unused"))
        }
        fn decision_bytes(&self, _digest: Digest32) -> Result<Vec<u8>, Refusal> {
            Err(r240("unused"))
        }
        fn fallback_status(&self, _kill: &KillId, _disposition: Digest32) -> FallbackStatus {
            FallbackStatus::default()
        }
        fn advcase_bytes(&self, _key: &str) -> Result<Vec<u8>, Refusal> {
            Err(r240("unused"))
        }
    }

    fn ts_days(d: i64) -> ForestTime {
        ForestTime::from_micros(d * 86_400_000_000)
    }

    fn r(n: i64, d: i64) -> Ratio {
        Ratio::new(n, d).expect("ratio")
    }

    fn fia_scoring() -> ScoringRule {
        ScoringRule::Brier {
            span: Span::Constant(LossSpan::from_ratio(r(3, 4)).expect("span")),
            weights: SlotWeights::Equal,
        }
    }

    fn make_roster(n: usize, statecd: u8) -> Vec<FiaSlot> {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let mut b = [0u8; 32];
            b[0] = (i + 1) as u8;
            b[1] = statecd;
            out.push(FiaSlot {
                slot: Digest32(b),
                statecd,
                prev_invyr: 2021,
                prev_cycle: 10,
                prev_subcycle: 2,
            });
        }
        out.sort_by_key(|s| s.slot.0);
        out
    }

    fn sample_pin() -> FiaRotationPin {
        FiaRotationPin {
            statecd: STATECD_GA,
            target_y: 2026,
            prev: (2021, 10, 2),
            target: (11, 2),
            field_day_lo: ts_days(100),
            frame: SnapshotId(Digest32([0x99; 32])),
            evidence: Vec::new(),
        }
    }

    fn make_reg(
        slot: &FiaSlot,
        idx: u8,
        study: StudyId,
        proc_id: Digest32,
        witness_hi: ForestTime,
    ) -> FiaRegisteredSlot {
        FiaRegisteredSlot {
            slot: slot.slot,
            question: QuestionId(slot.slot),
            study,
            procedure: proc_id,
            candidate_forecast: ForecastId(Digest32([0x40 + idx; 32])),
            candidate_p: r(7, 10),
            reference_forecast: Some(ForecastId(Digest32([0x80 + idx; 32]))),
            reference_p: Some(r(1, 2)),
            same_transaction_reference: true,
            rule: RegistrationRule::Strict,
            scoring: fia_scoring(),
            witness: Some(WitnessDigest(Digest32([0xaa; 32]))),
            witness_gate_eligible: true,
            witness_hi: Some(witness_hi),
        }
    }

    fn build_prior_record_evidence(
        scope: &str,
        study: StudyId,
    ) -> (MemGateEvidence, GateRegistry, GateRecordId) {
        let toml_str = format!(
            "[[gate]]\nid = \"{}\"\nclaim = \"Discipline\"\nowner = \"10.9\"\nthreshold = \"100% strict FIA due-roster registrations; sensitivity addendum at publication (M1)\"\narms = []\noperating_curve = []\n[[gate.runs]]\nmilestone = \"M1\"\nscope = \"{}\"\n",
            GATE_FCST_02_ID, scope
        );
        let toml_bytes = toml_str.into_bytes();
        let reg = GateRegistry::parse("registries/gates.toml", &toml_bytes).expect("parse");
        let def_d = reg
            .get(&GateId::new(GATE_FCST_02_ID).expect("id"))
            .expect("row")
            .definition_digest()
            .expect("d");

        let lock_bytes = b"fixture-cargo-lock-bd296".to_vec();
        let lock_b3 = Digest32(hash_bytes(&lock_bytes).0);
        let argv = vec![
            "cargo".to_owned(),
            "test".to_owned(),
            "--locked".to_owned(),
            "-p".to_owned(),
            "fforest-verify".to_owned(),
            "--release".to_owned(),
            "--features".to_owned(),
            "t-layer".to_owned(),
            "--test".to_owned(),
            "gate_fcst_02".to_owned(),
        ];
        let exec_blob = canonical::encode(&Value::Array(vec![
            Value::str("execution"),
            Value::Array(argv.iter().map(Value::str).collect()),
            Value::Int(0),
            Value::str("6f6b"),
            Value::str(""),
        ]))
        .expect("exec");
        let outputs_d = Digest32::derive(FMT_GATEREC_DOMAIN, &exec_blob);
        let meas_blob = canonical::encode(&Value::Array(vec![
            Value::str("measurements"),
            Value::Array(vec![Value::Array(vec![
                Value::str("Cargo.lock"),
                lock_b3.to_value(),
            ])]),
            Value::Array(vec![Value::Array(vec![
                Value::str("coverage"),
                Value::str("1/1"),
            ])]),
            Value::Array(vec![]),
            Value::Array(vec![
                Value::Array(vec![
                    Value::str("study"),
                    Value::str(study.0.to_hex()),
                    Value::Bool(true),
                ]),
                Value::Array(vec![
                    Value::str("coverage"),
                    Value::str("1/1"),
                    Value::Bool(true),
                ]),
            ]),
        ]))
        .expect("meas");
        let meas_d = Digest32::derive(FMT_GATEREC_DOMAIN, &meas_blob);

        let commit = GitObjectId::parse(&"a".repeat(40)).expect("c");
        let tree = GitObjectId::parse(&"b".repeat(40)).expect("t");
        let rec = GateMeasurementRecord {
            gate: GateId::new(GATE_FCST_02_ID).expect("id"),
            definition: def_d,
            scope: scope.to_owned(),
            milestone: Milestone::M1,
            run: 1,
            alpha_run: None,
            command: argv,
            exit_code: 0,
            inputs: vec![lock_b3],
            outputs: outputs_d,
            commit,
            tree,
            xtask_sha256: sha256(b"xtask-fixture"),
            cargo_lock_sha256: sha256(&lock_bytes),
            host: HostId::new("ci-linux-x86_64").expect("host"),
            measurements: meas_d,
            n: 5,
            n_eff: None,
            synthetic: false,
            verdict: Verdict::Pass,
            applicability_evidence: None,
            dispositions: vec![],
            bead: BeadId::new(BD_296_PLAN_ID).expect("bead"),
        };
        let raw = rec.to_p8().expect("p8");
        let rec_id = GateMeasurementRecord::id_of_bytes(&raw);

        let mut records = BTreeMap::new();
        records.insert(
            rec_id,
            (
                raw,
                Some(ExportRecordMeta {
                    dir_gate: GATE_FCST_02_ID.to_owned(),
                    file_digest: rec_id.to_hex(),
                }),
            ),
        );
        let mut blobs = BTreeMap::new();
        blobs.insert((GATE_FCST_02_ID.to_owned(), lock_b3.to_hex()), lock_bytes);
        blobs.insert((GATE_FCST_02_ID.to_owned(), outputs_d.to_hex()), exec_blob);
        blobs.insert((GATE_FCST_02_ID.to_owned(), meas_d.to_hex()), meas_blob);

        (
            MemGateEvidence {
                records,
                blobs,
                commit,
                tree,
                gates_toml: toml_bytes,
            },
            reg,
            rec_id,
        )
    }

    fn human_person(name: &str) -> Principal {
        Principal::Human {
            person: PersonId::new(name).expect("person"),
            role: RoleId::new("owner").expect("role"),
        }
    }

    #[test]
    fn fcst02_full_coverage_pass() {
        let roster = make_roster(5, STATECD_GA);
        let pin = sample_pin();
        let study = StudyId(Digest32([0x11; 32]));
        let proc_id = Digest32([0x22; 32]);
        let regs: Vec<FiaRegisteredSlot> = roster
            .iter()
            .enumerate()
            .map(|(i, s)| make_reg(s, i as u8, study, proc_id, ts_days(90)))
            .collect();
        let res = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: study,
            named_procedure: proc_id,
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &regs,
        })
        .expect("audit");
        assert_eq!(res.verdict, Verdict::Pass);
        assert_eq!(res.coverage, Ratio::ONE);
        assert_eq!(res.coverage.to_string(), "1/1");
        assert!(res.strict_qualified);

        // No PLOT.CN string ever appears in measurement document.
        let doc = build_fcst02_measure_doc(&res, &["Cargo.lock".into()], &[]);
        let text = String::from_utf8(doc).expect("utf8");
        assert!(!text.contains("PLOT.CN"));
    }

    #[test]
    fn fcst02_empty_roster_pending() {
        let pin = sample_pin();
        let res = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: StudyId(Digest32([0x11; 32])),
            named_procedure: Digest32([0x22; 32]),
            roster: &[],
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &[],
        })
        .expect("audit");
        assert_eq!(res.verdict, Verdict::Pending);
        assert!(!res.strict_qualified);
    }

    #[test]
    fn fcst02_named_segment_only() {
        let roster = make_roster(5, STATECD_GA);
        let pin = sample_pin();
        let study = StudyId(Digest32([0x11; 32]));
        let named = Digest32([0x22; 32]);
        let other = Digest32([0x33; 32]);

        // Only other segment registered -> Pending for named segment, other reported separately.
        let other_regs: Vec<FiaRegisteredSlot> = roster
            .iter()
            .enumerate()
            .map(|(i, s)| make_reg(s, i as u8, study, other, ts_days(90)))
            .collect();
        let res0 = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: study,
            named_procedure: named,
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &other_regs,
        })
        .expect("audit");
        assert_eq!(res0.verdict, Verdict::Pending);
        assert_eq!(res0.covered, 0);
        assert_eq!(res0.other_segment_coverage.get(&other), Some(&5));

        // 4 named + 5 other -> coverage is 4/5 (Fail), never boosted by other segment.
        let mut mixed = other_regs;
        for (i, s) in roster.iter().take(4).enumerate() {
            mixed.push(make_reg(s, 10 + i as u8, study, named, ts_days(90)));
        }
        let res1 = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: study,
            named_procedure: named,
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &mixed,
        })
        .expect("audit");
        assert_eq!(res1.verdict, Verdict::Fail);
        assert_eq!(res1.coverage, r(4, 5));
        assert_eq!(res1.other_segment_coverage.get(&other), Some(&5));
    }

    #[test]
    fn fcst02_scope_per_state() {
        assert_eq!(qualifying_state_scope(STATECD_GA, 2026, 0).as_deref(), Some("13:2026"));
        assert_eq!(qualifying_state_scope(STATECD_AL, 2026, 299), None);
        assert_eq!(qualifying_state_scope(STATECD_AL, 2026, 300).as_deref(), Some("1:2026"));
        assert_eq!(qualifying_state_scope(STATECD_SC, 2026, 300).as_deref(), Some("45:2026"));
        assert_eq!(qualifying_state_scope(STATECD_VA, 2026, 300).as_deref(), Some("51:2026"));
    }

    #[test]
    fn fcst02_study_result_row() {
        let roster = make_roster(5, STATECD_GA);
        let pin = sample_pin();
        let study = StudyId(Digest32([0x5a; 32]));
        let proc_id = Digest32([0x22; 32]);
        let regs: Vec<FiaRegisteredSlot> = roster
            .iter()
            .enumerate()
            .map(|(i, s)| make_reg(s, i as u8, study, proc_id, ts_days(90)))
            .collect();
        let res = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: study,
            named_procedure: proc_id,
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &regs,
        })
        .expect("audit");
        let doc = build_fcst02_measure_doc(&res, &["Cargo.lock".into()], &[]);
        let text = String::from_utf8(doc).expect("utf8");
        assert!(text.contains(&format!("[\"study\",\"{}\",true]", study.0.to_hex())));
    }

    #[test]
    fn fcst02_missing_rotation_pending() {
        let roster = make_roster(5, STATECD_GA);
        let res = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: StudyId(Digest32([0x11; 32])),
            named_procedure: Digest32([0x22; 32]),
            roster: &roster,
            rotation_pin: None,
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &[],
        })
        .expect("audit");
        assert_eq!(res.verdict, Verdict::Pending);
        assert!(!res.strict_qualified);

        let pin = sample_pin();
        let amb = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: StudyId(Digest32([0x11; 32])),
            named_procedure: Digest32([0x22; 32]),
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: true,
            earliest_publication: None,
            registrations: &[],
        })
        .expect("ambiguous");
        assert_eq!(amb.verdict, Verdict::Pending);
        assert!(!amb.strict_qualified);
    }

    #[test]
    fn fcst02_one_slot_missing_fails() {
        let roster = make_roster(5, STATECD_GA);
        let pin = sample_pin();
        let study = StudyId(Digest32([0x11; 32]));
        let proc_id = Digest32([0x22; 32]);
        let regs: Vec<FiaRegisteredSlot> = roster
            .iter()
            .take(4)
            .enumerate()
            .map(|(i, s)| make_reg(s, i as u8, study, proc_id, ts_days(90)))
            .collect();
        let res = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: study,
            named_procedure: proc_id,
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &regs,
        })
        .expect("audit");
        assert_eq!(res.verdict, Verdict::Fail);
        assert_eq!(res.coverage, r(4, 5));
    }

    #[test]
    fn fcst02_late_slot_fails() {
        let roster = make_roster(5, STATECD_GA);
        let pin = sample_pin(); // field_day_lo = day 100
        let study = StudyId(Digest32([0x11; 32]));
        let proc_id = Digest32([0x22; 32]);
        let mut regs: Vec<FiaRegisteredSlot> = roster
            .iter()
            .enumerate()
            .map(|(i, s)| make_reg(s, i as u8, study, proc_id, ts_days(90)))
            .collect();
        // Exact boundary at.hi == field_day_lo is late (strict <).
        regs[0].witness_hi = Some(ts_days(100));
        assert_eq!(
            validate_fia_slot_registration(&regs[0], pin.field_day_lo, None)
                .unwrap_err()
                .code(),
            REF_222
        );
        let res = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: study,
            named_procedure: proc_id,
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &regs,
        })
        .expect("audit");
        assert_eq!(res.verdict, Verdict::Fail);
        assert_eq!(res.late_count, 1);

        // Publication bound earlier than field-day bound governs!
        regs[0].witness_hi = Some(ts_days(85));
        assert_eq!(
            validate_fia_slot_registration(&regs[0], pin.field_day_lo, Some(ts_days(80)))
                .unwrap_err()
                .code(),
            REF_222
        );
    }

    #[test]
    fn fcst02_no_reference_224() {
        let roster = make_roster(1, STATECD_GA);
        let pin = sample_pin();
        let mut reg = make_reg(
            &roster[0],
            0,
            StudyId(Digest32([0x11; 32])),
            Digest32([0x22; 32]),
            ts_days(90),
        );
        reg.same_transaction_reference = false;
        let err = validate_fia_slot_registration(&reg, pin.field_day_lo, None)
            .expect_err("missing reference 224");
        assert_eq!(err.code(), REF_224);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn fcst02_unwitnessed_225() {
        let roster = make_roster(1, STATECD_GA);
        let pin = sample_pin();
        let mut reg = make_reg(
            &roster[0],
            0,
            StudyId(Digest32([0x11; 32])),
            Digest32([0x22; 32]),
            ts_days(90),
        );
        reg.witness = None;
        let err = validate_fia_slot_registration(&reg, pin.field_day_lo, None)
            .expect_err("unwitnessed 225");
        assert_eq!(err.code(), REF_225);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn fcst02_duplicate_counts_once() {
        let roster = make_roster(2, STATECD_GA);
        let pin = sample_pin();
        let study = StudyId(Digest32([0x11; 32]));
        let proc_id = Digest32([0x22; 32]);
        let r0 = make_reg(&roster[0], 0, study, proc_id, ts_days(90));
        let r0_dup = make_reg(&roster[0], 1, study, proc_id, ts_days(91));
        let res = audit_fia_registration(&FiaAuditInput {
            scope: "13:2026",
            study_id: study,
            named_procedure: proc_id,
            roster: &roster,
            rotation_pin: Some(&pin),
            rotation_ambiguous: false,
            earliest_publication: None,
            registrations: &[r0, r0_dup],
        })
        .expect("audit");
        assert_eq!(res.covered, 1);
        assert_eq!(res.coverage, r(1, 2));
        assert_eq!(res.verdict, Verdict::Fail);
    }

    #[test]
    fn fcst02_addendum_bounds_kat() {
        let slots = vec![
            FiaOutcomeSlotInput {
                slot: Digest32([1; 32]),
                candidate_p: r(9, 10),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([1; 32]),
                    status: Some(1),
                    measured: Some(ts_days(120)),
                    ambiguous: false,
                    duplicate: false,
                }),
            },
            FiaOutcomeSlotInput {
                slot: Digest32([2; 32]),
                candidate_p: r(1, 5),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([2; 32]),
                    status: Some(2),
                    measured: Some(ts_days(125)),
                    ambiguous: false,
                    duplicate: false,
                }),
            },
            FiaOutcomeSlotInput {
                slot: Digest32([3; 32]),
                candidate_p: r(1, 2),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: None,
            },
            FiaOutcomeSlotInput {
                slot: Digest32([4; 32]),
                candidate_p: r(1, 2),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: None,
            },
        ];
        let b = compute_addendum_bounds(&slots).expect("kat");
        assert_eq!(b.roster_count, 4);
        assert_eq!(b.strict_resolved, 2);
        assert_eq!(b.rate, r(1, 2));
        assert_eq!(b.m_lo, r(-21, 80));
        assert_eq!(b.m_hi, r(39, 80));
        assert!(!b.excludes_zero);
        assert_eq!(b.assessment_outcome, EvidenceOutcome::InsufficientEvidence);
    }

    #[test]
    fn fcst02_addendum_all_resolved_excludes_zero() {
        let slots = vec![
            FiaOutcomeSlotInput {
                slot: Digest32([1; 32]),
                candidate_p: r(9, 10),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([1; 32]),
                    status: Some(1),
                    measured: Some(ts_days(120)),
                    ambiguous: false,
                    duplicate: false,
                }),
            },
            FiaOutcomeSlotInput {
                slot: Digest32([2; 32]),
                candidate_p: r(1, 5),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([2; 32]),
                    status: Some(2),
                    measured: Some(ts_days(125)),
                    ambiguous: false,
                    duplicate: false,
                }),
            },
        ];
        let b = compute_addendum_bounds(&slots).expect("all resolved");
        assert_eq!(b.m_lo, r(9, 40));
        assert_eq!(b.m_hi, r(9, 40));
        assert!(b.excludes_zero);
        assert_eq!(b.assessment_outcome, EvidenceOutcome::ConfirmedUseful);
    }

    #[test]
    fn fcst02_ambiguous_unresolved() {
        let slots = vec![
            // Duplicate row -> unresolved
            FiaOutcomeSlotInput {
                slot: Digest32([1; 32]),
                candidate_p: r(9, 10),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([1; 32]),
                    status: Some(1),
                    measured: Some(ts_days(120)),
                    ambiguous: false,
                    duplicate: true,
                }),
            },
            // Status 3 -> unresolved
            FiaOutcomeSlotInput {
                slot: Digest32([2; 32]),
                candidate_p: r(9, 10),
                witness_hi: ts_days(90),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([2; 32]),
                    status: Some(3),
                    measured: Some(ts_days(120)),
                    ambiguous: false,
                    duplicate: false,
                }),
            },
            // Measurement before witness_hi -> unresolved
            FiaOutcomeSlotInput {
                slot: Digest32([3; 32]),
                candidate_p: r(9, 10),
                witness_hi: ts_days(120),
                first_publication_at: ts_days(200),
                resolution_kind: ResolutionKind::First,
                outcome: Some(FiaSlotOutcome {
                    slot: Digest32([3; 32]),
                    status: Some(1),
                    measured: Some(ts_days(119)),
                    ambiguous: false,
                    duplicate: false,
                }),
            },
        ];
        let b = compute_addendum_bounds(&slots).expect("all unresolved");
        assert_eq!(b.strict_resolved, 0);
        assert_eq!(b.m_lo, r(-3, 4));
        assert_eq!(b.m_hi, r(3, 4));
    }

    #[test]
    fn fcst02_addendum_verdict_and_assessment() {
        let study = StudyId(Digest32([0x11; 32]));
        let prior = Digest32([0x44; 32]);
        let kat_bounds = Fcst02AddendumBounds {
            roster_count: 4,
            strict_resolved: 2,
            rate: r(1, 2),
            m_lo: r(-21, 80),
            m_hi: r(39, 80),
            excludes_zero: false,
            assessment_outcome: EvidenceOutcome::InsufficientEvidence,
        };
        let a1 = build_fcst02_addendum(Fcst02AddendumSpec {
            prior,
            study,
            scope: "13:2026",
            prior_verdict: Verdict::Pass,
            checked_at: AnchoredTime {
                at: ts_days(200),
                witness: Some(Digest32([0xbb; 32])),
            },
            approved_by: human_person("bob"),
            bounds: kat_bounds,
            restatement_index: None,
        })
        .expect("a1");
        assert_eq!(a1.addendum.verdict, Verdict::Pass);
        assert!(String::from_utf8(a1.assessment_bytes)
            .expect("u")
            .contains("InsufficientEvidence"));

        let all_res_bounds = Fcst02AddendumBounds {
            roster_count: 2,
            strict_resolved: 2,
            rate: Ratio::ONE,
            m_lo: r(9, 40),
            m_hi: r(9, 40),
            excludes_zero: true,
            assessment_outcome: EvidenceOutcome::ConfirmedUseful,
        };
        let a2 = build_fcst02_addendum(Fcst02AddendumSpec {
            prior,
            study,
            scope: "13:2026",
            prior_verdict: Verdict::Pass,
            checked_at: AnchoredTime {
                at: ts_days(200),
                witness: Some(Digest32([0xbb; 32])),
            },
            approved_by: human_person("bob"),
            bounds: all_res_bounds,
            restatement_index: None,
        })
        .expect("a2");
        assert_eq!(a2.addendum.verdict, Verdict::Pass);
        assert!(String::from_utf8(a2.assessment_bytes)
            .expect("u")
            .contains("ConfirmedUseful"));
    }

    #[test]
    fn fcst02_outcome_orientation() {
        // status 1 (forest) -> y = 1: d = 1/4 - (9/10 - 1)^2 = 1/4 - 1/100 = 6/25.
        assert_eq!(paired_brier_difference(r(9, 10), 1).expect("s1"), r(6, 25));
        // status 2 (nonforest) -> y = 0: d = 1/4 - (1/5 - 0)^2 = 1/4 - 1/25 = 21/100.
        assert_eq!(paired_brier_difference(r(1, 5), 2).expect("s2"), r(21, 100));
        // status 1 at p = 1/5 -> d = 1/4 - 16/25 = -39/100 (proves orientation is NOT flipped).
        assert_eq!(paired_brier_difference(r(1, 5), 1).expect("s1_low"), r(-39, 100));
    }

    #[test]
    fn fcst02_record_revalidates() {
        let repo_toml = std::fs::read(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml"),
        )
        .expect("gates.toml");
        verify_fcst02_seeded_row(&repo_toml).expect("seeded GATE-FCST-02 row ok");

        let study = StudyId(Digest32([0x11; 32]));
        let (ev, reg, rec_id) = build_prior_record_evidence("13:2026", study);
        let verified = revalidate_record(&ev, &reg, rec_id).expect("revalidates ok");
        assert_eq!(verified.record.verdict, Verdict::Pass);

        let mut edited = MemGateEvidence {
            records: ev.records,
            blobs: ev.blobs,
            commit: ev.commit,
            tree: ev.tree,
            gates_toml: ev.gates_toml,
        };
        let mk = (
            GATE_FCST_02_ID.to_owned(),
            verified.record.measurements.to_hex(),
        );
        edited.blobs.get_mut(&mk).expect("m")[0] ^= 0x01;
        assert_eq!(
            revalidate_record(&edited, &reg, rec_id).unwrap_err().code(),
            REF_240
        );
    }

    #[test]
    fn fcst02_fia_resolver_rows_owner_values() {
        let complete = FiaResolverOwnerValues {
            region_domain: Some(("AL-state".into(), "owner-decision-al".into())),
            cluster_unit: Some(("county".into(), "owner-decision-al".into())),
            unit_basis: Some(("plot_status".into(), "owner-decision-al".into())),
            lags: Some(("6.8-14.4mo".into(), "C052".into())),
            cadence: Some(("annual".into(), "FIA".into())),
        };
        // Qualifying state with complete sourced owner values emits al.fia.plot_grm.
        match build_fia_resolver_row(STATECD_AL, 2026, 350, &complete) {
            FiaResolverRowOutcome::Emitted {
                stream_id, sources, ..
            } => {
                assert_eq!(stream_id, "al.fia.plot_grm");
                assert_eq!(sources.len(), 5);
            }
            other => panic!("expected Emitted, got {other:?}"),
        }

        // Qualifying state missing an owner value emits NO row and reads Pending.
        let mut incomplete = complete.clone();
        incomplete.cadence = None;
        match build_fia_resolver_row(STATECD_SC, 2026, 350, &incomplete) {
            FiaResolverRowOutcome::PendingMissingOwnerValues { missing_fields } => {
                assert_eq!(missing_fields, vec!["cadence"]);
            }
            other => panic!("expected PendingMissingOwnerValues, got {other:?}"),
        }

        // Non-running state (< 300 rows) gets NO row.
        assert_eq!(
            build_fia_resolver_row(STATECD_VA, 2026, 299, &complete),
            FiaResolverRowOutcome::NotRunning
        );
    }

    #[test]
    fn fcst02_record_bead_is_plan_id() {
        let study = StudyId(Digest32([0x11; 32]));
        let (ev, reg, rec_id) = build_prior_record_evidence("13:2026", study);
        let verified = revalidate_record(&ev, &reg, rec_id).expect("ok");
        verify_fcst02_bead_id(&verified.record.bead).expect("BD-296 ok");

        let br_id = BeadId::new("ff-bd-296-okud").expect("br id");
        assert_eq!(verify_fcst02_bead_id(&br_id).unwrap_err().code(), REF_240);
    }
}
