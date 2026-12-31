//! Shared `BD-146` (`KILL-GEO-1` month-9 checkpoint, `B3D-WP-04-86`, `B3D-WP-04-87`,
//! `B3D-WP-04-112`, `B3D-WP-06b-01`) evaluator, `KillAssessment` P-8 builder, immutable
//! decision-log writer, and oracle-lane fallback verifier.

use std::collections::BTreeMap;

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::cas;
use fforest_core::evidence_outcome::{EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment};
use fforest_core::ids::{Digest32, GateRecordId, KillId, LandbaseId, Principal};
use fforest_core::refusal::{REF_240, REF_259, Refusal};
use fforest_core::time::ForestTime;
use fforest_core::units::EvidenceClass;
use fforest_landbase::{Producer, load, require_certifiable};

/// Fixed kill identifier for `KILL-GEO-1` (`§13.8`, `§37`).
pub const KILL_GEO_1_ID: &str = "KILL-GEO-1";

/// Four month-9 Landbase geometry gates feeding `KILL-GEO-1` (sorted canonical order).
pub const KILL_GEO_1_GATES: [&str; 4] = [
    "GATE-GEO-01",
    "GATE-GEO-02",
    "GATE-GEO-03",
    "GATE-LB-04",
];

/// Exact §13.8 / `B3D-WP-04-87` fallback text recorded when `KILL-GEO-1` fires.
pub const KILL_GEO_1_FALLBACK_TEXT: &str =
    "freeze fforest-geo; Landbases come only from the oracle lane, Transferred, with no area certification. Kernels are unchanged.";

/// Exact `B3D-WP-04-86` re-entry condition text hashed into `KillAssessment.reentry`.
pub const KILL_GEO_1_REENTRY_TEXT: &str =
    "fresh §36.2 runs of every non-passing gate under a documented fix bead, all Pass";

/// Verdicts carried by exported `FMT-GATEREC-1` gate records.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GateVerdict {
    Pass,
    Fail,
    Pending,
    Indeterminate,
    NotApplicable,
}

impl GateVerdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
            Self::Pending => "Pending",
            Self::Indeterminate => "Indeterminate",
            Self::NotApplicable => "NotApplicable",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "Pass" => Some(Self::Pass),
            "Fail" => Some(Self::Fail),
            "Pending" => Some(Self::Pending),
            "Indeterminate" => Some(Self::Indeterminate),
            "NotApplicable" => Some(Self::NotApplicable),
            _ => None,
        }
    }
}

/// One exported M2 gate record input to the month-9 `KILL-GEO-1` checkpoint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateRecordInput {
    pub gate: String,
    pub milestone: String,
    pub scope: String,
    pub run: u32,
    pub host: String,
    pub verdict: GateVerdict,
    pub anchored_at: ForestTime,
    /// Claimed `GateRecordId` (`derive_key("FMT-GATEREC-1", &canonical_body)`).
    pub id: GateRecordId,
    /// Canonical P-8 body bytes verified against `id` (tampering refuses `FFOREST-REF-240`).
    pub body_bytes: Vec<u8>,
}

impl GateRecordInput {
    /// Build a self-consistent canonical gate record input for tests/probes.
    pub fn signed(
        gate: &str,
        milestone: &str,
        scope: &str,
        run: u32,
        host: &str,
        verdict: GateVerdict,
        anchored_at: ForestTime,
    ) -> Self {
        let doc = obj([
            ("anchored_at", anchored_at.to_value()),
            ("gate", Value::str(gate)),
            ("host", Value::str(host)),
            ("milestone", Value::str(milestone)),
            ("run", Value::Int(i128::from(run))),
            ("scope", Value::str(scope)),
            ("verdict", Value::str(verdict.as_str())),
        ]);
        let body_bytes = canonical::encode(&doc).expect("gate record P-8");
        let id: GateRecordId = Digest32::derive("FMT-GATEREC-1", &body_bytes);
        Self {
            gate: gate.to_owned(),
            milestone: milestone.to_owned(),
            scope: scope.to_owned(),
            run,
            host: host.to_owned(),
            verdict,
            anchored_at,
            id,
            body_bytes,
        }
    }

    /// Verify canonical digest binding and refuse `NotApplicable` (`B3D-WP-04-112`, `REF_240`).
    pub fn verify_integrity(&self) -> Result<(), Refusal> {
        let expected = Digest32::derive("FMT-GATEREC-1", &self.body_bytes);
        if expected != self.id {
            return Err(Refusal::at(REF_240, "kill_geo_1.forged_record_digest").expect("240"));
        }
        let decoded = canonical::decode(&self.body_bytes)
            .map_err(|_| Refusal::at(REF_240, "kill_geo_1.invalid_record_p8").expect("240"))?;
        let v_str = decoded
            .get("verdict")
            .and_then(Value::as_str)
            .ok_or_else(|| Refusal::at(REF_240, "kill_geo_1.missing_verdict").expect("240"))?;
        let parsed = GateVerdict::parse(v_str)
            .ok_or_else(|| Refusal::at(REF_240, "kill_geo_1.unknown_verdict").expect("240"))?;
        if parsed != self.verdict {
            return Err(Refusal::at(REF_240, "kill_geo_1.verdict_tampered").expect("240"));
        }
        if parsed == GateVerdict::NotApplicable {
            // None of the four gates predeclares applicability -> refuse 240 (`B3D-WP-04-112`).
            return Err(Refusal::at(REF_240, "kill_geo_1.not_applicable_refused").expect("240"));
        }
        Ok(())
    }
}

/// Result of evaluating the month-9 `KILL-GEO-1` checkpoint (`B3D-WP-04-86`, `-112`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KillGeo1Decision {
    pub fired: bool,
    pub outcome: EvidenceOutcome,
    pub assessment: KillAssessment,
    pub assessment_bytes: Vec<u8>,
    pub assessment_digest: Digest32,
    pub support_bytes: Vec<u8>,
    pub decision_entry_bytes: Vec<u8>,
    pub decision_entry_root: Digest32,
    pub gate_verdicts: BTreeMap<String, (Option<GateRecordId>, GateVerdict)>,
}

/// Evaluate `KILL-GEO-1` across the four month-9 gates (`GATE-GEO-01`, `GATE-GEO-02`,
/// `GATE-GEO-03`, `GATE-LB-04`), ignoring any record anchored strictly after `month_9_cutoff`.
///
/// Precedence (`B3D-WP-04-86`, `-112`):
/// 1. Any `Fail` -> `ConfirmedHarmful` (fired = true)
/// 2. Else any `Pending` or missing gate -> `BlockedByData` (fired = true)
/// 3. Else any `Indeterminate` -> `InsufficientEvidence` (fired = true)
/// 4. Else all four `Pass` -> `ConfirmedUseful` (fired = false, `reentry = None`)
pub fn evaluate_kill_geo_1(
    records: &[GateRecordInput],
    month_9_cutoff: ForestTime,
    oracle_landbase_id: LandbaseId,
    decision_date: &str,
    author: &Principal,
) -> Result<KillGeo1Decision, Refusal> {
    // 1. Verify every supplied record's cryptographic integrity and ban NotApplicable (240).
    for rec in records {
        rec.verify_integrity()?;
    }

    // 2. Select latest M2-scope record per required gate anchored at or before month_9_cutoff.
    let mut selected: BTreeMap<String, &GateRecordInput> = BTreeMap::new();
    for rec in records {
        if !KILL_GEO_1_GATES.contains(&rec.gate.as_str()) {
            continue;
        }
        if rec.milestone != "M2" {
            continue;
        }
        if rec.anchored_at > month_9_cutoff {
            continue;
        }
        selected
            .entry(rec.gate.clone())
            .and_modify(|cur| {
                if (rec.run, rec.anchored_at) > (cur.run, cur.anchored_at) {
                    *cur = rec;
                }
            })
            .or_insert(rec);
    }

    // 3. Determine verdicts for all four required gates in canonical sorted order.
    let mut gate_verdicts: BTreeMap<String, (Option<GateRecordId>, GateVerdict)> = BTreeMap::new();
    let mut any_fail = false;
    let mut any_pending_or_missing = false;
    let mut any_indeterminate = false;

    for &gate in &KILL_GEO_1_GATES {
        match selected.get(gate) {
            Some(rec) => {
                match rec.verdict {
                    GateVerdict::Fail => any_fail = true,
                    GateVerdict::Pending => any_pending_or_missing = true,
                    GateVerdict::Indeterminate => any_indeterminate = true,
                    GateVerdict::Pass => {}
                    GateVerdict::NotApplicable => {
                        return Err(
                            Refusal::at(REF_240, "kill_geo_1.not_applicable_selected")
                                .expect("240"),
                        );
                    }
                }
                gate_verdicts.insert(gate.to_owned(), (Some(rec.id), rec.verdict));
            }
            None => {
                // Missing M2-scope record counts as Pending -> BlockedByData (`B3D-WP-04-112`).
                any_pending_or_missing = true;
                gate_verdicts.insert(gate.to_owned(), (None, GateVerdict::Pending));
            }
        }
    }

    let outcome = if any_fail {
        EvidenceOutcome::ConfirmedHarmful
    } else if any_pending_or_missing {
        EvidenceOutcome::BlockedByData
    } else if any_indeterminate {
        EvidenceOutcome::InsufficientEvidence
    } else {
        EvidenceOutcome::ConfirmedUseful
    };
    let fired = outcome != EvidenceOutcome::ConfirmedUseful;

    // 4. Build support object = FMT-CAS-1 root of sorted (gate, GateRecordId|null, verdict) triples.
    let support_rows: Vec<Value> = gate_verdicts
        .iter()
        .map(|(gate, (id_opt, verdict))| {
            Value::Array(vec![
                Value::str(gate),
                id_opt.map_or(Value::Null, |id| Value::str(id.to_hex())),
                Value::str(verdict.as_str()),
            ])
        })
        .collect();
    let support_bytes = canonical::encode(&Value::Array(support_rows)).expect("support P-8");
    let support_root = cas::root(&support_bytes).expect("support CAS root");

    let reentry = if fired {
        Some(cas::root(KILL_GEO_1_REENTRY_TEXT.as_bytes()).expect("reentry CAS root"))
    } else {
        None
    };

    // 5. Build canonical 8-field decision-log entry (`B3D-WP-04-17`, `B3D-WP-06b-01`).
    let mut gate_summary = Vec::new();
    let mut inputs_hex: Vec<String> = Vec::new();
    inputs_hex.push(oracle_landbase_id.0.to_hex());
    inputs_hex.push(support_root.to_hex());
    for (gate, (id_opt, verdict)) in &gate_verdicts {
        if let Some(id) = id_opt {
            inputs_hex.push(id.to_hex());
            let rec = selected[gate];
            gate_summary.push(format!(
                "{gate}:verdict={} scope={} run={} host={} anchored_at={}",
                verdict.as_str(),
                rec.scope,
                rec.run,
                rec.host,
                rec.anchored_at
            ));
        } else {
            gate_summary.push(format!("{gate}:verdict=Pending(missing)"));
        }
    }
    inputs_hex.sort();
    inputs_hex.dedup();

    let outcome_text = if fired {
        format!(
            "fired=true outcome={:?} cutoff={} fallback=\"{}\" reentry=\"{}\" gates=[{}]",
            outcome,
            month_9_cutoff,
            KILL_GEO_1_FALLBACK_TEXT,
            KILL_GEO_1_REENTRY_TEXT,
            gate_summary.join("; ")
        )
    } else {
        format!(
            "fired=false outcome={:?} cutoff={} gates=[{}]",
            outcome,
            month_9_cutoff,
            gate_summary.join("; ")
        )
    };

    let entry_id = format!("{decision_date}-kill-geo-1");
    let entry_val = obj([
        ("author", author.to_value()),
        ("bead", Value::str("BD-146")),
        ("date", Value::str(decision_date)),
        ("id", Value::str(&entry_id)),
        (
            "inputs",
            Value::Array(inputs_hex.iter().map(Value::str).collect()),
        ),
        ("outcome", Value::str(&outcome_text)),
        ("subject", Value::str("KILL-GEO-1 month-9 checkpoint")),
        ("supersedes", Value::Null),
    ]);
    let decision_entry_bytes = canonical::encode(&entry_val).expect("decision entry P-8");
    let decision_entry_root = cas::root(&decision_entry_bytes).expect("decision entry CAS root");

    // 6. Build canonical P-8 `KillAssessment` hashed under `FMT-GATEREC-1/kill-assessment`.
    let assessment = KillAssessment {
        kill: KillId(KILL_GEO_1_ID.to_owned()),
        outcome,
        support: support_root,
        material_band: None,
        additional_evidence_cost: None,
        research_option_value: None,
        disposition: decision_entry_root,
        reentry,
    };
    let assessment_bytes = canonical::to_bytes(&assessment).expect("KillAssessment P-8");
    let assessment_digest = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &assessment_bytes);

    Ok(KillGeo1Decision {
        fired,
        outcome,
        assessment,
        assessment_bytes,
        assessment_digest,
        support_bytes,
        decision_entry_bytes,
        decision_entry_root,
        gate_verdicts,
    })
}

/// Record an immutable once-only P-8 decision-log entry into `store`; refuses `FFOREST-REF-240`
/// if an entry at `path` already exists (`BD-146` Scope §1: written once and never rewritten).
pub fn write_decision_entry_once(
    store: &mut BTreeMap<String, Vec<u8>>,
    path: &str,
    bytes: &[u8],
) -> Result<(), Refusal> {
    if store.contains_key(path) {
        return Err(Refusal::at(REF_240, "kill_geo_1.decision_entry_exists").expect("240"));
    }
    store.insert(path.to_owned(), bytes.to_vec());
    Ok(())
}

/// Verify the four `BD-146` oracle-lane fallback conditions when `KILL-GEO-1` fires:
/// 1. Loads with `INV-LB-1` on every tile;
/// 2. Manifest producer is `Producer::ExternalOracle { .. }`;
/// 3. Every `areas` row carries `EvidenceClass::Transferred { .. }`;
/// 4. `require_certifiable` refuses `FFOREST-REF-259` (exit `8`).
pub fn verify_oracle_fallback(bytes: &[u8], id: &LandbaseId) -> Result<(String, String), Refusal> {
    let lb = load(bytes, id)?;
    let Producer::ExternalOracle { tool, version } = &lb.manifest().producer else {
        return Err(Refusal::at(REF_240, "kill_geo_1.fallback_not_oracle").expect("240"));
    };
    if lb.tables().areas.is_empty()
        || !lb
            .tables()
            .areas
            .iter()
            .all(|r| matches!(r.area.class, EvidenceClass::Transferred { .. }))
    {
        return Err(Refusal::at(REF_240, "kill_geo_1.fallback_not_transferred").expect("240"));
    }
    let cert_err = match require_certifiable(lb.manifest()) {
        Ok(()) => {
            return Err(
                Refusal::at(REF_240, "kill_geo_1.fallback_unexpectedly_certifiable").expect("240"),
            );
        }
        Err(r) => r,
    };
    if cert_err.code() != REF_259 || cert_err.exit().0 != 8 {
        return Err(Refusal::at(REF_240, "kill_geo_1.fallback_wrong_cert_code").expect("240"));
    }
    Ok((tool.clone(), version.clone()))
}
