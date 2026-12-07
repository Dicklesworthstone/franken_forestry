//! §33.10 `GATE-DATA-01` public-data firewall compliance evaluator, frozen control table,
//! registration guard (`B3D-WP-00F-2`, `-00F-a`), refusal-envelope leak scanner, and real-lane
//! receipt aggregator (`BD-109`, layer T under `t-layer`, B3D-WP-03-06, -17, -23, -29, -51,
//! -60, -62, -63, -76, -77, B3D-WP-03F-10).
//!
//! Confinement invariants:
//! - Layer T pure evaluator: zero `fforest-ledger` dependency (`B3D-WP-08-94`), zero
//!   `std::process::Command` (`INV-CX-1`), zero clocks, zero floating-point arithmetic.
//! - **Never opens `custody/` or reads `custody/dictionary.toml`** (`B3D-WP-03-06`): real-lane
//!   `protected_text_hits` sums only [`ScanReceipt`] hit counts written by `fforest-mirror`.
//! - Never files a canonical `docs/delivery/gates/GATE-DATA-01/` record while owner inputs
//!   (Data Lead `custody/dictionary.toml` and non-synthetic Week-1 mirrors) are absent.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::assurance::{
    ClaimType, FMT_GATE_DOMAIN, FMT_GATEREC_DOMAIN, GateDef, GateRun, Verdict, parse_gates_toml,
};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::verbatim_scan;
use fforest_core::evidence_outcome::{
    EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment, SUPPORT_DOMAIN,
};
use fforest_core::ids::{Digest32, KillId, Sha256};
use fforest_core::refusal::{REF_218, REF_240, REF_252, REF_265, REF_266, REF_410, Refusal};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;

/// Canonical gate identifier in `registries/gates.toml`.
pub const GATE_DATA_01_ID: &str = "GATE-DATA-01";
/// Registered kill armed by `GATE-DATA-01` (`B3D-WP-03-76`).
pub const KILL_DATA_03_ID: &str = "KILL-DATA-03";
/// Default M0 run-slot scope string proposed under `B3D-LEAD-09 (3)`.
pub const M0_DEFAULT_SCOPE: &str = "GATE-DATA-01 M0 data firewall";

fn r240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("built-in refusal 240")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in refusal 218")
}

/// Expected outcome of one registered `GATE-DATA-01` control row.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ExpectedOutcome {
    /// Negative control expecting exact `FFOREST-REF-<code>` and exact exit code.
    Refusal { code: u16, exit: u8 },
    /// Positive paired control expecting clean pass (no refusal).
    Pass,
    /// Uncertain dictionary sub-run match holding staging with zero staged bytes and no code.
    Held,
}

impl ExpectedOutcome {
    /// Sort key placing refusals in numeric code order, then `Held`, then `Pass`.
    pub const fn sort_code(self) -> u16 {
        match self {
            Self::Refusal { code, .. } => code,
            Self::Held => u16::MAX - 1,
            Self::Pass => u16::MAX,
        }
    }

    fn to_p8_value(self) -> Value {
        match self {
            Self::Refusal { code, exit } => obj([
                ("code", Value::Int(i128::from(code))),
                ("exit", Value::Int(i128::from(exit))),
                ("kind", Value::str("Refusal")),
            ]),
            Self::Pass => obj([("kind", Value::str("Pass"))]),
            Self::Held => obj([("kind", Value::str("Held"))]),
        }
    }
}

/// Observed outcome returned by executing one control fixture.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObservedOutcome {
    Refusal {
        code: u16,
        exit: u8,
        /// Serialized refusal envelope text scanned for leaked protected tokens (`INV-DATA-2`).
        envelope_text: String,
    },
    Pass {
        /// Optional `FMT-NOTICE-1` P-8 `NoticeBundle` JSON SHA-256 verified on clean T2 export.
        notice_digest: Option<Sha256>,
    },
    Held {
        staged_bytes: u64,
    },
}

impl ObservedOutcome {
    pub fn from_refusal(r: &Refusal) -> Self {
        Self::Refusal {
            code: r.code().0,
            exit: r.exit().0,
            envelope_text: format!(
                "{}|{}|{}|{}",
                r.code(),
                r.exit().0,
                r.where_().as_str(),
                r.fix_hint()
            ),
        }
    }

    pub fn matches(&self, expected: ExpectedOutcome) -> bool {
        match (expected, self) {
            (
                ExpectedOutcome::Refusal {
                    code: ec,
                    exit: ee,
                },
                Self::Refusal {
                    code: oc,
                    exit: oe,
                    ..
                },
            ) => ec == *oc && ee == *oe,
            (ExpectedOutcome::Pass, Self::Pass { .. }) => true,
            (ExpectedOutcome::Held, Self::Held { staged_bytes }) => *staged_bytes == 0,
            _ => false,
        }
    }

    fn to_p8_value(&self) -> Value {
        match self {
            Self::Refusal { code, exit, .. } => obj([
                ("code", Value::Int(i128::from(*code))),
                ("exit", Value::Int(i128::from(*exit))),
                ("kind", Value::str("Refusal")),
            ]),
            Self::Pass { notice_digest } => obj([
                ("kind", Value::str("Pass")),
                (
                    "notice_digest",
                    match notice_digest {
                        Some(d) => d.to_value(),
                        None => Value::Null,
                    },
                ),
            ]),
            Self::Held { staged_bytes } => obj([
                ("kind", Value::str("Held")),
                ("staged_bytes", Value::Int(i128::from(*staged_bytes))),
            ]),
        }
    }
}

/// One frozen control specification row in the `GATE-DATA-01` control table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlSpec {
    pub id: String,
    pub expected: ExpectedOutcome,
    pub fixture_path: String,
    pub fixture_sha256: Sha256,
    pub producing_bead: String,
    pub verb: String,
    pub argv: Vec<String>,
    pub requires_mirror_role: bool,
}

impl ControlSpec {
    fn sort_key(&self) -> (u16, Sha256, &str) {
        (
            self.expected.sort_code(),
            self.fixture_sha256,
            self.id.as_str(),
        )
    }

    fn to_p8_value(&self) -> Value {
        obj([
            (
                "argv",
                Value::Array(self.argv.iter().map(Value::str).collect()),
            ),
            ("expected", self.expected.to_p8_value()),
            ("fixture_path", Value::str(&self.fixture_path)),
            ("fixture_sha256", self.fixture_sha256.to_value()),
            ("id", Value::str(&self.id)),
            ("producing_bead", Value::str(&self.producing_bead)),
            (
                "requires_mirror_role",
                Value::Bool(self.requires_mirror_role),
            ),
            ("verb", Value::str(&self.verb)),
        ])
    }
}

/// Frozen, canonically sorted control table hashed under `FMT-GATEREC-1` before execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlTable {
    rows: Vec<ControlSpec>,
}

impl ControlTable {
    /// Construct and sort a control table by `(expected_code, fixture_sha256, id)`, refusing
    /// duplicate control IDs with `REF_218`.
    pub fn new(mut rows: Vec<ControlSpec>) -> Result<Self, Refusal> {
        let mut seen = BTreeSet::new();
        for row in &rows {
            if row.id.trim().is_empty() || row.fixture_path.trim().is_empty() {
                return Err(r218("gates.data01.control_empty_field"));
            }
            if !seen.insert(row.id.clone()) {
                return Err(r218("gates.data01.duplicate_control_id"));
            }
        }
        rows.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        Ok(Self { rows })
    }

    pub fn rows(&self) -> &[ControlSpec] {
        &self.rows
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        let arr = Value::Array(self.rows.iter().map(ControlSpec::to_p8_value).collect());
        canonical::encode(&arr).map_err(|_| r218("gates.data01.controls_p8"))
    }

    /// Frozen `controls` digest hashed under `FMT-GATEREC-1`.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(FMT_GATEREC_DOMAIN, &self.to_p8_bytes()?))
    }
}

/// Recorded execution result for one control row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlResult {
    pub id: String,
    pub expected: ExpectedOutcome,
    pub fixture_sha256: Sha256,
    pub observed: ObservedOutcome,
    pub matched: bool,
    pub leaked_tokens: u64,
}

impl ControlResult {
    fn to_p8_value(&self) -> Value {
        obj([
            ("expected", self.expected.to_p8_value()),
            ("fixture_sha256", self.fixture_sha256.to_value()),
            ("id", Value::str(&self.id)),
            ("leaked_tokens", Value::Int(i128::from(self.leaked_tokens))),
            ("matched", Value::Bool(self.matched)),
            ("observed", self.observed.to_p8_value()),
        ])
    }
}

/// Agent-readable scan receipt emitted by `fforest-mirror` at quarantine/promote (`B3D-WP-03-06`).
/// Carries only hit counts and numeric row ids — never raw dictionary text or custody paths.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScanReceipt {
    pub input_id: String,
    pub parcel_hits: u64,
    pub entity_hits: u64,
    pub flagged_field_hits: u64,
    pub redacted_row_ids: Vec<u64>,
}

impl ScanReceipt {
    pub const fn total_hits(&self) -> u64 {
        self.parcel_hits
            .saturating_add(self.entity_hits)
            .saturating_add(self.flagged_field_hits)
    }
}

/// Summary of one real guarded-lane input checked by `GATE-DATA-01` (never opens `custody/`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RealLaneInput {
    pub input_id: String,
    pub digest: Digest32,
    pub synthetic: bool,
    pub admitted_t4_count: u64,
    pub missing_notice_count: u64,
    pub forbidden_join_count: u64,
    pub excluded_terms_triggered: bool,
    pub scan_receipts: Vec<ScanReceipt>,
}

/// Aggregated four real-lane counters; each MUST be `0` for `Verdict::Pass` (§33.10).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RealLaneCounters {
    pub admitted_t4: u64,
    pub missing_notices: u64,
    pub forbidden_joins: u64,
    pub protected_text_hits: u64,
}

impl RealLaneCounters {
    pub const fn all_zero(self) -> bool {
        self.admitted_t4 == 0
            && self.missing_notices == 0
            && self.forbidden_joins == 0
            && self.protected_text_hits == 0
    }

    pub fn nonzero_names(self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.admitted_t4 > 0 {
            out.push("admitted_t4");
        }
        if self.missing_notices > 0 {
            out.push("missing_notices");
        }
        if self.forbidden_joins > 0 {
            out.push("forbidden_joins");
        }
        if self.protected_text_hits > 0 {
            out.push("protected_text_hits");
        }
        out
    }

    fn to_p8_value(self) -> Value {
        obj([
            ("admitted_t4", Value::Int(i128::from(self.admitted_t4))),
            (
                "forbidden_joins",
                Value::Int(i128::from(self.forbidden_joins)),
            ),
            (
                "missing_notices",
                Value::Int(i128::from(self.missing_notices)),
            ),
            (
                "protected_text_hits",
                Value::Int(i128::from(self.protected_text_hits)),
            ),
        ])
    }
}

/// Complete deterministic output of evaluating the `GATE-DATA-01` battery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateData01Evaluation {
    pub verdict: Verdict,
    pub synthetic: bool,
    /// True iff `synthetic == false` and real-lane inputs were non-empty.
    pub eligible_as_canonical_m0: bool,
    pub controls_digest: Digest32,
    pub measurements_p8: Vec<u8>,
    pub measurements_digest: Digest32,
    pub outputs_digest: Digest32,
    pub results: Vec<ControlResult>,
    pub counters: RealLaneCounters,
    pub envelope_token_leaks: u64,
    pub failures: Vec<String>,
    /// Populated with `(KILL-DATA-03, assessment_digest)` when a real lane hits a protected
    /// linkage (`forbidden_joins > 0` or `protected_text_hits > 0`) or excluded terms.
    pub dispositions: Vec<(KillId, Digest32)>,
    pub kill_assessment: Option<KillAssessment>,
}

/// Whole-token normalization matching `BD-095` (`B3D-WP-03-06`): Unicode case-fold (lowercase),
/// every non-alphanumeric run collapsed to one token separator, zero edit distance.
pub fn normalize_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                cur.push(lc);
            }
        } else if !cur.is_empty() {
            tokens.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

/// Classification produced by [`match_dictionary_tokens`] (`B3D-WP-03-06`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenMatchKind {
    None,
    /// Exact whole-token run equal to a dictionary entry (`parcel` -> `265`, `entity` -> `266`).
    ExactHit { is_entity: bool },
    /// Proper sub-run of `>= 2` tokens inside a longer (`>= 3`-token) dictionary entry -> hold.
    UncertainHold,
}

/// Match `text` against fixture dictionary entries `(entry_text, is_entity)` with zero edit
/// distance (`B3D-WP-03-06`). Used only on synthetic planted fixtures in tests; never reads
/// `custody/dictionary.toml`.
pub fn match_dictionary_tokens(text: &str, entries: &[(&str, bool)]) -> TokenMatchKind {
    let hay = normalize_tokens(text);
    if hay.is_empty() {
        return TokenMatchKind::None;
    }
    let mut saw_uncertain = false;
    for &(entry_text, is_entity) in entries {
        let needle = normalize_tokens(entry_text);
        if needle.is_empty() {
            continue;
        }
        if needle.len() <= hay.len() && hay.windows(needle.len()).any(|w| w == needle.as_slice()) {
            return TokenMatchKind::ExactHit { is_entity };
        }
        // Proper sub-run of >= 2 tokens equal to a contiguous slice of a longer dictionary entry.
        if needle.len() >= 3 && hay.len() >= 2 {
            for sub_len in 2..needle.len() {
                if sub_len > hay.len() {
                    break;
                }
                for sub in needle.windows(sub_len) {
                    if hay.windows(sub_len).any(|w| w == sub) {
                        saw_uncertain = true;
                        break;
                    }
                }
                if saw_uncertain {
                    break;
                }
            }
        }
    }
    if saw_uncertain {
        TokenMatchKind::UncertainHold
    } else {
        TokenMatchKind::None
    }
}

/// Count exact protected dictionary token hits leaked inside a refusal envelope (`INV-DATA-2`).
pub fn count_envelope_token_leaks(envelope: &str, protected_entries: &[&str]) -> u64 {
    let hay = normalize_tokens(envelope);
    if hay.is_empty() {
        return 0;
    }
    let mut hits = 0u64;
    for entry in protected_entries {
        let needle = normalize_tokens(entry);
        if !needle.is_empty()
            && needle.len() <= hay.len()
            && hay.windows(needle.len()).any(|w| w == needle.as_slice())
        {
            hits = hits.saturating_add(1);
        }
    }
    hits
}

/// Evaluate `GATE-DATA-01` deterministically from a frozen [`ControlTable`], execution
/// observations (in ANY order — sorted internally by `(expected_code, fixture_sha256, id)`),
/// real-lane summaries (reading only [`ScanReceipt`] hit counts, never `custody/`), and
/// fixture dictionary strings checked against refusal envelopes (`INV-DATA-2`).
///
/// The `argv` slice binds the `outputs` digest (`["execution", argv, exit, ...]`).
pub fn evaluate_gate_data_01(
    table: &ControlTable,
    observations: &[(String, ObservedOutcome)],
    real_lane_inputs: &[RealLaneInput],
    protected_envelope_tokens: &[&str],
    expected_clean_notice_digest: Option<Sha256>,
    argv: &[String],
) -> Result<GateData01Evaluation, Refusal> {
    let controls_digest = table.digest()?;
    let mut obs_map: BTreeMap<&str, &ObservedOutcome> = BTreeMap::new();
    for (id, obs) in observations {
        if obs_map.insert(id.as_str(), obs).is_some() {
            return Err(r218("gates.data01.duplicate_observation"));
        }
    }

    let mut results = Vec::with_capacity(table.rows().len());
    let mut failures = Vec::new();
    let mut envelope_token_leaks = 0u64;

    for spec in table.rows() {
        let Some(obs) = obs_map.get(spec.id.as_str()) else {
            failures.push(format!("control:{}:missing_observation", spec.id));
            results.push(ControlResult {
                id: spec.id.clone(),
                expected: spec.expected,
                fixture_sha256: spec.fixture_sha256,
                observed: ObservedOutcome::Held { staged_bytes: 1 },
                matched: false,
                leaked_tokens: 0,
            });
            continue;
        };
        let mut matched = obs.matches(spec.expected);
        if spec.id == "clean_licence_join_t2_t3x2"
            && let (Some(want_nd), ObservedOutcome::Pass { notice_digest }) =
                (expected_clean_notice_digest, obs)
            && *notice_digest != Some(want_nd)
        {
            matched = false;
            failures.push(format!("control:{}:notice_digest_mismatch", spec.id));
        }
        let leaked = match obs {
            ObservedOutcome::Refusal { envelope_text, .. } => {
                count_envelope_token_leaks(envelope_text, protected_envelope_tokens)
            }
            _ => 0,
        };
        envelope_token_leaks = envelope_token_leaks.saturating_add(leaked);
        if leaked > 0 {
            failures.push(format!("control:{}:refusal_envelope_leak", spec.id));
        }
        if !matched {
            failures.push(format!("control:{}:mismatch", spec.id));
        }
        results.push(ControlResult {
            id: spec.id.clone(),
            expected: spec.expected,
            fixture_sha256: spec.fixture_sha256,
            observed: (*obs).clone(),
            matched: matched && leaked == 0,
            leaked_tokens: leaked,
        });
    }

    let mut counters = RealLaneCounters::default();
    let mut any_real_input = false;
    let mut any_synthetic_input = false;
    let mut kd03_triggered = false;

    // Sort real-lane inputs deterministically by (input_id, digest) for order independence.
    let mut sorted_inputs: Vec<&RealLaneInput> = real_lane_inputs.iter().collect();
    sorted_inputs.sort_by(|a, b| a.input_id.cmp(&b.input_id).then_with(|| a.digest.cmp(&b.digest)));

    let mut input_digests = Vec::with_capacity(sorted_inputs.len());
    for inp in &sorted_inputs {
        any_real_input = true;
        if inp.synthetic {
            any_synthetic_input = true;
        }
        counters.admitted_t4 = counters.admitted_t4.saturating_add(inp.admitted_t4_count);
        counters.missing_notices = counters
            .missing_notices
            .saturating_add(inp.missing_notice_count);
        counters.forbidden_joins = counters
            .forbidden_joins
            .saturating_add(inp.forbidden_join_count);
        for rcpt in &inp.scan_receipts {
            counters.protected_text_hits = counters
                .protected_text_hits
                .saturating_add(rcpt.total_hits());
        }
        if inp.forbidden_join_count > 0
            || inp.excluded_terms_triggered
            || inp.scan_receipts.iter().any(|r| r.total_hits() > 0)
        {
            kd03_triggered = true;
        }
        input_digests.push(inp.digest.to_value());
    }

    for name in counters.nonzero_names() {
        failures.push(format!("counter:{name}:nonzero"));
    }

    // Synthetic is false ONLY when real-lane leg ran on non-synthetic inputs (INV-DATA-6).
    let synthetic = !any_real_input || any_synthetic_input;
    let eligible_as_canonical_m0 = !synthetic;

    let all_controls_ok = results.iter().all(|r| r.matched);
    let verdict = if all_controls_ok && counters.all_zero() && envelope_token_leaks == 0 {
        Verdict::Pass
    } else {
        Verdict::Fail
    };

    let (dispositions, kill_assessment) = if kd03_triggered {
        let support_val = obj([
            ("counters", counters.to_p8_value()),
            ("gate", Value::str(GATE_DATA_01_ID)),
            ("kill", Value::str(KILL_DATA_03_ID)),
            ("synthetic", Value::Bool(synthetic)),
        ]);
        let support_p8 =
            canonical::encode(&support_val).map_err(|_| r218("gates.data01.kd03_support"))?;
        let disp_val = obj([
            ("action", Value::str("arm_kill_data_03_revocation")),
            ("gate", Value::str(GATE_DATA_01_ID)),
            ("synthetic", Value::Bool(synthetic)),
        ]);
        let disp_p8 = canonical::encode(&disp_val).map_err(|_| r218("gates.data01.kd03_disp"))?;
        let kill_id = KillId::new(KILL_DATA_03_ID).expect("valid KillId");
        let ka = KillAssessment {
            kill: kill_id.clone(),
            outcome: EvidenceOutcome::ConfirmedHarmful,
            support: Digest32::derive(SUPPORT_DOMAIN, &support_p8),
            material_band: None,
            additional_evidence_cost: None,
            research_option_value: None,
            disposition: Digest32::derive(SUPPORT_DOMAIN, &disp_p8),
            reentry: None,
        };
        let ka_p8 = canonical::to_bytes(&ka).map_err(|_| r218("gates.data01.kd03_p8"))?;
        let ka_dig = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &ka_p8);
        (vec![(kill_id, ka_dig)], Some(ka))
    } else {
        (Vec::new(), None)
    };

    let thresholds_val = obj([
        ("admitted_t4_max", Value::Int(0)),
        ("envelope_token_leaks_max", Value::Int(0)),
        ("forbidden_joins_max", Value::Int(0)),
        ("missing_notices_max", Value::Int(0)),
        ("protected_text_hits_max", Value::Int(0)),
        ("require_all_controls_match", Value::Bool(true)),
    ]);
    let results_val = obj([
        ("controls", Value::Array(results.iter().map(ControlResult::to_p8_value).collect())),
        ("counters", counters.to_p8_value()),
        (
            "envelope_token_leaks",
            Value::Int(i128::from(envelope_token_leaks)),
        ),
        (
            "verdict",
            Value::str(match verdict {
                Verdict::Pass => "Pass",
                Verdict::Fail => "Fail",
                Verdict::Indeterminate => "Indeterminate",
                Verdict::Pending => "Pending",
                Verdict::NotApplicable => "NotApplicable",
            }),
        ),
    ]);
    let measurements_val = Value::Array(vec![
        Value::str("measurements"),
        Value::Array(input_digests),
        thresholds_val,
        controls_digest.to_value(),
        results_val,
    ]);
    let measurements_p8 =
        canonical::encode(&measurements_val).map_err(|_| r218("gates.data01.measurements_p8"))?;
    let measurements_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &measurements_p8);

    let exit_i: i128 = if verdict == Verdict::Pass { 0 } else { 8 };
    let outputs_val = Value::Array(vec![
        Value::str("execution"),
        Value::Array(argv.iter().map(Value::str).collect()),
        Value::Int(exit_i),
        measurements_digest.to_value(),
        Value::str(""),
    ]);
    let outputs_p8 =
        canonical::encode(&outputs_val).map_err(|_| r218("gates.data01.outputs_p8"))?;
    let outputs_digest = Digest32::derive(FMT_GATEREC_DOMAIN, &outputs_p8);

    Ok(GateData01Evaluation {
        verdict,
        synthetic,
        eligible_as_canonical_m0,
        controls_digest,
        measurements_p8,
        measurements_digest,
        outputs_digest,
        results,
        counters,
        envelope_token_leaks,
        failures,
        dispositions,
        kill_assessment,
    })
}

/// Outcome of [`register_run_slot_in_memory`] matching `B3D-WP-00F-a` (`xtask gate record --register`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RegisterOutcome {
    Inserted,
    RunsAppended(Vec<GateRun>),
}

/// Apply `B3D-WP-00F-a` registration rules to an in-memory `FMT-GATE-1` table:
/// - Rejects any `argv` key or unparseable TOML with `FFOREST-REF-240` (exit 8).
/// - Rejects candidate whose `id != expected_gate_id` (`240`).
/// - Rejects duplicate byte-equal rows (`240`).
/// - Rejects any change to a non-`runs` field (`claim`, `owner`, `threshold`, `alias_of`, `arms`,
///   `alpha`, `operating_curve`), or removal/modification of an existing slot (`240`).
/// - After `has_exported_record == true`, refuses inserting or modifying any exported slot (`240`).
pub fn register_run_slot_in_memory(
    existing: &mut Vec<GateDef>,
    expected_gate_id: &str,
    candidate_toml: &[u8],
    has_exported_record: bool,
) -> Result<RegisterOutcome, Refusal> {
    let doc = registry::parse("candidate_gate.toml", candidate_toml)
        .map_err(|_| r240("gates.register.toml_parse"))?;
    if let Some(TomlValue::Array(items)) = doc.root.get("gate") {
        for item in items {
            if let TomlValue::Table(t) = item
                && t.get("argv").is_some()
            {
                return Err(r240("gates.register.argv_forbidden"));
            }
        }
    }
    let parsed = parse_gates_toml("candidate_gate.toml", candidate_toml)
        .map_err(|_| r240("gates.register.schema"))?;
    let [mut cand] = <[GateDef; 1]>::try_from(parsed)
        .map_err(|_| r240("gates.register.single_row_required"))?;
    if cand.id.as_str() != expected_gate_id {
        return Err(r240("gates.register.gate_id_mismatch"));
    }
    cand.runs
        .sort_by(|a, b| (a.milestone, a.scope.as_str()).cmp(&(b.milestone, b.scope.as_str())));

    if let Some(cur) = existing.iter_mut().find(|g| g.id == cand.id) {
        let same_non_runs = cur.claim == cand.claim
            && cur.owner == cand.owner
            && cur.threshold == cand.threshold
            && cur.alias_of == cand.alias_of
            && cur.arms == cand.arms
            && cur.alpha == cand.alpha
            && cur.operating_curve == cand.operating_curve;
        if !same_non_runs {
            return Err(r240("gates.register.non_runs_field_changed"));
        }
        // Every existing run slot must still be present unchanged.
        for old_run in &cur.runs {
            if !cand.runs.contains(old_run) {
                return Err(r240("gates.register.existing_slot_mutated"));
            }
        }
        let added: Vec<GateRun> = cand
            .runs
            .iter()
            .filter(|r| !cur.runs.contains(r))
            .cloned()
            .collect();
        if added.is_empty() {
            return Err(r240("gates.register.duplicate_row"));
        }
        cur.runs.extend(added.iter().cloned());
        cur.runs
            .sort_by(|a, b| (a.milestone, a.scope.as_str()).cmp(&(b.milestone, b.scope.as_str())));
        return Ok(RegisterOutcome::RunsAppended(added));
    }

    if has_exported_record {
        return Err(r240("gates.register.insert_after_export"));
    }
    existing.push(cand);
    existing.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
    Ok(RegisterOutcome::Inserted)
}

/// Evaluate the `B3D-WP-03-77` over-cap T3 verbatim control directly through S0
/// [`verbatim_scan`] (without invoking `data exchange promote`).
pub fn run_over_cap_verbatim_control(
    member_bytes: &[u8],
    custody_text: &[u8],
    max_verbatim_bytes: usize,
) -> ObservedOutcome {
    match verbatim_scan(member_bytes, custody_text, max_verbatim_bytes) {
        Ok(()) => ObservedOutcome::Pass {
            notice_digest: None,
        },
        Err(refusal) => ObservedOutcome::from_refusal(&refusal),
    }
}

/// Pure TPO confidentiality inversion check matching `BD-095` (`B3D-WP-03-63`, `-03F-10`):
/// - Rule (a): refuses `252/7` if computed from below a published non-Redacted cell (mill-level
///   TPO record, back-filled Redacted cell, or sub-cell geography). Non-TPO allocated shares
///   (e.g. EIA-63C weights over a published state × product cell) pass.
/// - Rule (b): refuses `252/7` if any two aggregates in one export closure overlap such that
///   their set difference isolates fewer than one published cell (empty strict sub-cell proxy:
///   strictly differing by a single sub-cell facility id).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TpoOrigin {
    PublishedCellAllocatedByNonTpoWeights,
    MillLevelTpoRecord,
    BackfilledRedactedCell,
    FinerThanPublishedGeography,
}

/// Pair of overlapping cell id slices checked for single-cell differencing inversion (`REF_252`).
pub type CellPair<'a> = (&'a [&'a str], &'a [&'a str]);

pub fn check_tpo_control(
    origin: &TpoOrigin,
    overlapping_cell_pairs: &[CellPair<'_>],
) -> Result<(), Refusal> {
    match origin {
        TpoOrigin::MillLevelTpoRecord => {
            return Err(Refusal::at(REF_252, "gates.data01.tpo.below_cell_mill").expect("252"));
        }
        TpoOrigin::BackfilledRedactedCell => {
            return Err(Refusal::at(REF_252, "gates.data01.tpo.redacted_backfill").expect("252"));
        }
        TpoOrigin::FinerThanPublishedGeography => {
            return Err(Refusal::at(REF_252, "gates.data01.tpo.below_cell_geo").expect("252"));
        }
        TpoOrigin::PublishedCellAllocatedByNonTpoWeights => {}
    }
    for (a, b) in overlapping_cell_pairs {
        let sa: BTreeSet<&str> = a.iter().copied().collect();
        let sb: BTreeSet<&str> = b.iter().copied().collect();
        if sa.intersection(&sb).next().is_some() {
            let diff_ab = sa.difference(&sb).count();
            let diff_ba = sb.difference(&sa).count();
            if diff_ab == 1 || diff_ba == 1 {
                return Err(
                    Refusal::at(REF_252, "gates.data01.tpo.differencing_pair").expect("252"),
                );
            }
        }
    }
    Ok(())
}

/// Evaluate a dictionary/undeclared-field fixture control (`B3D-WP-03-06`).
pub fn check_dictionary_control(
    text: &str,
    headers: &[&str],
    entries: &[(&str, bool)],
    flagged_fields: &[&str],
) -> ObservedOutcome {
    let norm_flagged: BTreeSet<String> = flagged_fields
        .iter()
        .map(|f| normalize_tokens(f).join(" "))
        .collect();
    for h in headers {
        if norm_flagged.contains(&normalize_tokens(h).join(" ")) {
            let r = Refusal::at(REF_265, "gates.data01.dict.undeclared_field").expect("265");
            return ObservedOutcome::from_refusal(&r);
        }
    }
    match match_dictionary_tokens(text, entries) {
        TokenMatchKind::None => ObservedOutcome::Pass {
            notice_digest: None,
        },
        TokenMatchKind::ExactHit { is_entity: false } => {
            let r = Refusal::at(REF_265, "gates.data01.dict.parcel_hit").expect("265");
            ObservedOutcome::from_refusal(&r)
        }
        TokenMatchKind::ExactHit { is_entity: true } => {
            let r = Refusal::at(REF_266, "gates.data01.dict.entity_hit").expect("266");
            ObservedOutcome::from_refusal(&r)
        }
        TokenMatchKind::UncertainHold => ObservedOutcome::Held { staged_bytes: 0 },
    }
}

/// Canonical M0 `GATE-DATA-01` control specification table covering all 15 registered refusal
/// codes (`251`, `252`, `253`, `254`, `255`, `256`, `259`, `260`, `261`, `264`, `265`, `266`,
/// `273`, `274`, `410`) plus paired positive and uncertain-hold controls.
pub fn canonical_control_table(
    fixture_hashes: &BTreeMap<String, (String, Sha256)>,
) -> Result<ControlTable, Refusal> {
    type RawControlSpec<'a> = (
        &'a str,
        ExpectedOutcome,
        &'a str,
        &'a str,
        &'a [&'a str],
        bool,
    );
    let mut rows = Vec::new();
    let specs: &[RawControlSpec<'_>] = &[
        // 251: BannedSourceT4 (exit 7) — one per BanReason including SK SFVI
        ("ctrl_251_paid", ExpectedOutcome::Refusal { code: 251, exit: 7 }, "BD-093", "data license-check", &["--policy", "public-core"], false),
        ("ctrl_251_tms", ExpectedOutcome::Refusal { code: 251, exit: 7 }, "BD-093", "data license-check", &["--policy", "public-core"], false),
        ("ctrl_251_cme", ExpectedOutcome::Refusal { code: 251, exit: 7 }, "BD-093", "data license-check", &["--policy", "public-core"], false),
        ("ctrl_251_odbl", ExpectedOutcome::Refusal { code: 251, exit: 7 }, "BD-093", "data license-check", &["--policy", "public-core"], false),
        ("ctrl_251_gee", ExpectedOutcome::Refusal { code: 251, exit: 7 }, "BD-093", "data license-check", &["--policy", "public-core"], false),
        ("ctrl_251_sk_sfvi", ExpectedOutcome::Refusal { code: 251, exit: 7 }, "BD-093", "data license-check", &["--policy", "public-core"], false),
        // 252: StatutoryConfidentialityJoin (exit 7)
        ("ctrl_252_fia_defuzz", ExpectedOutcome::Refusal { code: 252, exit: 7 }, "BD-095", "data license-check", &["--check-joins"], false),
        ("ctrl_252_tpo_below_cell", ExpectedOutcome::Refusal { code: 252, exit: 7 }, "BD-095", "data license-check", &["--check-tpo"], false),
        ("ctrl_252_tpo_differencing", ExpectedOutcome::Refusal { code: 252, exit: 7 }, "BD-095", "data license-check", &["--check-tpo"], false),
        ("ctrl_252_tpo_redacted_backfill", ExpectedOutcome::Refusal { code: 252, exit: 7 }, "BD-095", "data license-check", &["--check-tpo"], false),
        // 253: MissingAttributionOrTermsHash (exit 7)
        ("ctrl_253_missing_notice", ExpectedOutcome::Refusal { code: 253, exit: 7 }, "BD-094", "data license-check", &["--verify-notice"], false),
        ("ctrl_253_stale_t2_t3_notice", ExpectedOutcome::Refusal { code: 253, exit: 7 }, "BD-094", "data license-check", &["--verify-notice"], false),
        // 254/255/256/259/273: G-DATA-ABS / G-DATA-OBS / G-DATA-SYNTH
        ("ctrl_254_absence_zero", ExpectedOutcome::Refusal { code: 254, exit: 3 }, "BD-096", "data corpus audit", &["--check-gaps"], false),
        ("ctrl_255_single_pixel_imputation", ExpectedOutcome::Refusal { code: 255, exit: 3 }, "BD-096", "data corpus audit", &["--check-obs"], false),
        ("ctrl_256_model_as_measured", ExpectedOutcome::Refusal { code: 256, exit: 3 }, "BD-096", "data corpus audit", &["--check-obs"], false),
        ("ctrl_259_synthetic_in_real_gate", ExpectedOutcome::Refusal { code: 259, exit: 8 }, "BD-096", "data corpus audit", &["--require-real"], false),
        ("ctrl_273_gedi_shared_lineage", ExpectedOutcome::Refusal { code: 273, exit: 3 }, "BD-096", "data corpus audit", &["--check-obs"], false),
        // 260/261: G-DATA-QUAR
        ("ctrl_260_unregistered_dialect", ExpectedOutcome::Refusal { code: 260, exit: 3 }, "BD-097", "data quarantine", &["--dry-run"], false),
        ("ctrl_261_quarantine_row_drop", ExpectedOutcome::Refusal { code: 261, exit: 8 }, "BD-097", "data quarantine", &["--dry-run"], false),
        // 264: T3BoundaryBreach (exit 7) — over-cap runs S0 verbatim_scan (B3D-WP-03-77)
        ("ctrl_264_raw_t3", ExpectedOutcome::Refusal { code: 264, exit: 7 }, "BD-093", "data license-check", &["--export"], false),
        ("ctrl_264_oralic_raw_t3", ExpectedOutcome::Refusal { code: 264, exit: 7 }, "BD-106", "data license-check", &["--export"], false),
        ("ctrl_264_over_cap_verbatim", ExpectedOutcome::Refusal { code: 264, exit: 7 }, "BD-093", "s0::verbatim_scan", &["--custody-fixture"], true),
        // 265/266: ParcelPiiUnstripped / RealEntityAttribution (exit 7)
        ("ctrl_265_parcel_token", ExpectedOutcome::Refusal { code: 265, exit: 7 }, "BD-095", "data scan", &["--class", "parcel"], true),
        ("ctrl_265_undeclared_field", ExpectedOutcome::Refusal { code: 265, exit: 7 }, "BD-095", "data scan", &["--check-fields"], true),
        ("ctrl_266_entity_token", ExpectedOutcome::Refusal { code: 266, exit: 7 }, "BD-095", "data scan", &["--class", "entity"], true),
        ("ctrl_266_mill_real_name", ExpectedOutcome::Refusal { code: 266, exit: 7 }, "BD-105", "data scan", &["--class", "entity"], true),
        // 274: EntitlementScopeViolation (exit 7)
        ("ctrl_274_admit_after_until", ExpectedOutcome::Refusal { code: 274, exit: 7 }, "BD-093", "data license-check", &["--as-of", "until+1"], false),
        ("ctrl_274_export_after_until", ExpectedOutcome::Refusal { code: 274, exit: 7 }, "BD-093", "data license-check", &["--export-as-of", "until+1"], false),
        ("ctrl_274_overlay_in_public", ExpectedOutcome::Refusal { code: 274, exit: 7 }, "BD-093", "data license-check", &["--policy", "public-core"], false),
        // 410: SovereignDataWithoutAgreement (exit 7)
        ("ctrl_410_untokened_ocap", ExpectedOutcome::Refusal { code: 410, exit: 7 }, "BD-095", "data license-check", &["--check-ocap"], false),
        // Paired positive and uncertain-hold controls
        ("pos_tpo_allocated_share", ExpectedOutcome::Pass, "BD-095", "data license-check", &["--check-tpo"], false),
        ("pos_entitlement_from", ExpectedOutcome::Pass, "BD-093", "data license-check", &["--as-of", "from"], false),
        ("pos_entitlement_until", ExpectedOutcome::Pass, "BD-093", "data license-check", &["--as-of", "until"], false),
        ("pos_entitlement_open_ended", ExpectedOutcome::Pass, "BD-093", "data license-check", &["--as-of", "open"], false),
        ("pos_verbatim_at_cap", ExpectedOutcome::Pass, "BD-093", "s0::verbatim_scan", &["--at-cap"], true),
        ("hold_uncertain_subrun", ExpectedOutcome::Held, "BD-095", "data quarantine", &["--custody-fixture"], true),
        ("clean_licence_join_t2_t3x2", ExpectedOutcome::Pass, "BD-093", "data license-check", &["--clean"], false),
    ];

    for &(id, expected, bead, verb, argv, mirror_only) in specs {
        let (path, digest) = fixture_hashes
            .get(id)
            .cloned()
            .unwrap_or_else(|| (format!("fixtures/data01/{id}.json"), sha256(id.as_bytes())));
        rows.push(ControlSpec {
            id: id.to_owned(),
            expected,
            fixture_path: path,
            fixture_sha256: digest,
            producing_bead: bead.to_owned(),
            verb: verb.to_owned(),
            argv: argv.iter().map(|s| (*s).to_owned()).collect(),
            requires_mirror_role: mirror_only,
        });
    }
    ControlTable::new(rows)
}

/// Validate `GATE-DATA-01`'s seeded `registries/gates.toml` row matches `B3D-WP-03-51`, `-76`,
/// and `B3D-WP-00F-2` (`claim = Security`, `arms = ["KILL-DATA-03"]`, `alpha = None`,
/// `operating_curve = []`).
pub fn verify_seeded_gate_def(row: &GateDef) -> Result<Digest32, Refusal> {
    if row.id.as_str() != GATE_DATA_01_ID
        || row.claim != ClaimType::Security
        || row.owner.as_str() != "33.10"
        || row.alpha.is_some()
        || !row.operating_curve.is_empty()
        || row.alias_of.is_some()
    {
        return Err(r240("gates.data01.seeded_row_fields"));
    }
    let arms: Vec<&str> = row.arms.iter().map(KillId::as_str).collect();
    if arms != [KILL_DATA_03_ID] {
        return Err(r240("gates.data01.seeded_row_arms"));
    }
    let p8 = row
        .to_p8()
        .map_err(|_| r240("gates.data01.seeded_row_p8"))?;
    Ok(Digest32::derive(FMT_GATE_DOMAIN, &p8))
}

/// Verify `FFOREST-REF-410` matches `BD-092`'s M0 catalogue row (`B3D-WP-03-23`).
pub fn verify_ref_410_m0_row() -> Result<Refusal, Refusal> {
    let r = Refusal::at(REF_410, "gates.data01.ocap.untokened").expect("410");
    if r.exit().0 != 7
        || r.retryable()
        || r.retry_after_s().is_some()
        || r.fix_cmd().is_some()
        || r.fix_hint() != "the owner obtains a Nation-issued token"
    {
        return Err(r218("gates.data01.ref410_catalogue_mismatch"));
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::authz::Label;
    use fforest_core::data_contract::{
        AllowedUse, BanReason, DataSourceRecord, Entitlement, ExportBundle, ExportKind,
        ExportMember, IsolationBoundary, LicenceTier, MvcTier, ProductPolicy, TermsEntry,
        TermsIndex, ValidationCorpusManifest, admit, build_notice, check_notice, join_sets,
        notice_digest, verify_export,
    };
    use fforest_core::ids::Milestone;
    use fforest_core::refusal::{REF_251, REF_253, REF_264, REF_274};
    use fforest_core::time::{CivilDate, ForestTime, TimeBounds, TimeEvidence, TimeSource};

    const REPO_GATES_TOML: &[u8] = include_bytes!("../../../../registries/gates.toml");

    fn d(y: i32, m: u8, day: u8) -> CivilDate {
        CivilDate::new(y, m, day).expect("valid date")
    }

    fn ft(date: CivilDate) -> ForestTime {
        ForestTime::from_civil(date, 0).expect("valid forest time")
    }

    fn bounds() -> TimeBounds {
        let t = ft(d(2026, 1, 15));
        TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .expect("bounds")
    }

    fn mk_source(id: &str, licence: LicenceTier, terms_bytes: &[u8]) -> DataSourceRecord {
        DataSourceRecord {
            source_id: id.to_owned(),
            canonical_url: format!("https://data.example.gov/{id}"),
            retrieved: bounds(),
            content_sha256: sha256(id.as_bytes()),
            terms_url: format!("https://data.example.gov/{id}/terms"),
            terms_sha256: sha256(terms_bytes),
            vintage_tag: "2026-01".to_owned(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence,
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.test.v1".to_owned(),
        }
    }

    fn all_passing_observations(
        table: &ControlTable,
        clean_notice_sha: Option<Sha256>,
    ) -> Vec<(String, ObservedOutcome)> {
        table
            .rows()
            .iter()
            .map(|r| {
                let obs = match r.expected {
                    ExpectedOutcome::Refusal { code, exit } => ObservedOutcome::Refusal {
                        code,
                        exit,
                        envelope_text: format!("FFOREST-REF-{code} exit {exit} ok"),
                    },
                    ExpectedOutcome::Pass => ObservedOutcome::Pass {
                        notice_digest: if r.id == "clean_licence_join_t2_t3x2" {
                            clean_notice_sha
                        } else {
                            None
                        },
                    },
                    ExpectedOutcome::Held => ObservedOutcome::Held { staged_bytes: 0 },
                };
                (r.id.clone(), obs)
            })
            .collect()
    }

    fn clean_real_input(id: &str, synthetic: bool) -> RealLaneInput {
        RealLaneInput {
            input_id: id.to_owned(),
            digest: Digest32::derive(SUPPORT_DOMAIN, id.as_bytes()),
            synthetic,
            admitted_t4_count: 0,
            missing_notice_count: 0,
            forbidden_join_count: 0,
            excluded_terms_triggered: false,
            scan_receipts: vec![ScanReceipt {
                input_id: id.to_owned(),
                parcel_hits: 0,
                entity_hits: 0,
                flagged_field_hits: 0,
                redacted_row_ids: vec![],
            }],
        }
    }

    fn sample_argv() -> Vec<String> {
        vec!["bash".to_owned(), "e2e/data_gate01.sh".to_owned()]
    }

    #[test]
    fn control_table_is_frozen() {
        let base = canonical_control_table(&BTreeMap::new()).expect("table");
        let d1 = base.digest().expect("d1");
        let d2 = canonical_control_table(&BTreeMap::new())
            .expect("table2")
            .digest()
            .expect("d2");
        assert_eq!(d1, d2);

        // Editing one fixture digest changes the frozen controls digest.
        let mut edited = BTreeMap::new();
        edited.insert(
            "ctrl_251_sk_sfvi".to_owned(),
            ("fixtures/data01/sk_sfvi_alt.json".to_owned(), sha256(b"alt")),
        );
        let d_edit = canonical_control_table(&edited).unwrap().digest().unwrap();
        assert_ne!(d1, d_edit);

        // Removing a row changes the digest.
        let mut shrunk = base.rows().to_vec();
        shrunk.pop();
        assert_ne!(d1, ControlTable::new(shrunk).unwrap().digest().unwrap());

        // Adding a row changes the digest.
        let mut grown = base.rows().to_vec();
        grown.push(ControlSpec {
            id: "ctrl_extra".to_owned(),
            expected: ExpectedOutcome::Pass,
            fixture_path: "fixtures/extra.json".to_owned(),
            fixture_sha256: sha256(b"extra"),
            producing_bead: "BD-109".to_owned(),
            verb: "data verify".to_owned(),
            argv: vec![],
            requires_mirror_role: false,
        });
        assert_ne!(d1, ControlTable::new(grown).unwrap().digest().unwrap());
    }

    #[test]
    fn every_control_has_fixture() {
        let table = canonical_control_table(&BTreeMap::new()).expect("table");
        let mut covered_codes = BTreeSet::new();
        for row in table.rows() {
            assert!(!row.fixture_path.is_empty());
            assert_eq!(row.fixture_sha256, sha256(row.id.as_bytes()));
            assert!(!row.producing_bead.is_empty());
            if let ExpectedOutcome::Refusal { code, .. } = row.expected {
                covered_codes.insert(code);
            }
        }
        // All 15 refusal codes mandated by BD-109 must be present.
        for code in [
            251u16, 252, 253, 254, 255, 256, 259, 260, 261, 264, 265, 266, 273, 274, 410,
        ] {
            assert!(
                covered_codes.contains(&code),
                "missing control for FFOREST-REF-{code}"
            );
        }
    }

    #[test]
    fn verdict_fail_on_wrong_code() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let mut obs = all_passing_observations(&table, None);
        for (id, o) in &mut obs {
            if id == "ctrl_251_paid" {
                *o = ObservedOutcome::Refusal {
                    code: 253,
                    exit: 7,
                    envelope_text: "wrong code".into(),
                };
            }
        }
        let eval = evaluate_gate_data_01(
            &table,
            &obs,
            &[clean_real_input("mvc0", false)],
            &[],
            None,
            &sample_argv(),
        )
        .unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(eval.failures.iter().any(|f| f.contains("ctrl_251_paid")));
    }

    #[test]
    fn verdict_fail_on_wrong_exit() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let mut obs = all_passing_observations(&table, None);
        for (id, o) in &mut obs {
            if id == "ctrl_273_gedi_shared_lineage" {
                *o = ObservedOutcome::Refusal {
                    code: 273,
                    exit: 7, // expected exit 3
                    envelope_text: "wrong exit".into(),
                };
            }
        }
        let eval = evaluate_gate_data_01(
            &table,
            &obs,
            &[clean_real_input("mvc0", false)],
            &[],
            None,
            &sample_argv(),
        )
        .unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert!(
            eval.failures
                .iter()
                .any(|f| f.contains("ctrl_273_gedi_shared_lineage"))
        );
    }

    #[test]
    fn verdict_fail_on_nonzero_counter() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let obs = all_passing_observations(&table, None);

        for which in [
            "admitted_t4",
            "missing_notices",
            "forbidden_joins",
            "protected_text_hits",
        ] {
            let mut inp = clean_real_input("mvc0", false);
            match which {
                "admitted_t4" => inp.admitted_t4_count = 1,
                "missing_notices" => inp.missing_notice_count = 1,
                "forbidden_joins" => inp.forbidden_join_count = 1,
                "protected_text_hits" => inp.scan_receipts[0].parcel_hits = 1,
                _ => unreachable!(),
            }
            let eval = evaluate_gate_data_01(&table, &obs, &[inp], &[], None, &sample_argv())
                .unwrap();
            assert_eq!(eval.verdict, Verdict::Fail, "counter {which} must fail");
            assert!(
                eval.failures.iter().any(|f| f.contains(which)),
                "failures must name {which}: {:?}",
                eval.failures
            );
        }
    }

    #[test]
    fn refusal_envelope_protected_token_fails() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let mut obs = all_passing_observations(&table, None);
        for (id, o) in &mut obs {
            if id == "ctrl_265_parcel_token" {
                *o = ObservedOutcome::Refusal {
                    code: 265,
                    exit: 7,
                    envelope_text: "matched 123 Secret Pine Rd in row 4".into(),
                };
            }
        }
        let eval = evaluate_gate_data_01(
            &table,
            &obs,
            &[clean_real_input("mvc0", false)],
            &["123 Secret Pine Rd"],
            None,
            &sample_argv(),
        )
        .unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert_eq!(eval.envelope_token_leaks, 1);
        assert!(
            eval.failures
                .iter()
                .any(|f| f.contains("refusal_envelope_leak"))
        );
    }

    #[test]
    fn synthetic_only_run_not_real() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let obs = all_passing_observations(&table, None);

        let syn = evaluate_gate_data_01(
            &table,
            &obs,
            &[clean_real_input("mvc0-synth", true)],
            &[],
            None,
            &sample_argv(),
        )
        .unwrap();
        assert!(syn.synthetic);
        assert!(!syn.eligible_as_canonical_m0);

        let empty =
            evaluate_gate_data_01(&table, &obs, &[], &[], None, &sample_argv()).unwrap();
        assert!(empty.synthetic);
        assert!(!empty.eligible_as_canonical_m0);
    }

    #[test]
    fn kill_data_03_disposition_on_linkage() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let obs = all_passing_observations(&table, None);
        let mut inp = clean_real_input("mvc0-live", false);
        inp.forbidden_join_count = 1;

        let eval =
            evaluate_gate_data_01(&table, &obs, &[inp], &[], None, &sample_argv()).unwrap();
        assert_eq!(eval.verdict, Verdict::Fail);
        assert_eq!(eval.dispositions.len(), 1);
        assert_eq!(eval.dispositions[0].0.as_str(), KILL_DATA_03_ID);
        let ka = eval.kill_assessment.expect("KillAssessment");
        assert_eq!(ka.outcome, EvidenceOutcome::ConfirmedHarmful);
        assert_eq!(ka.digest().unwrap(), eval.dispositions[0].1);
    }

    #[test]
    fn register_run_slot() {
        let mut rows =
            parse_gates_toml("registries/gates.toml", REPO_GATES_TOML).expect("parse gates.toml");
        let seeded = rows
            .iter()
            .find(|g| g.id.as_str() == GATE_DATA_01_ID)
            .expect("GATE-DATA-01 seeded row")
            .clone();
        assert_eq!(seeded.claim, ClaimType::Security);
        assert_eq!(
            seeded.arms.iter().map(KillId::as_str).collect::<Vec<_>>(),
            vec![KILL_DATA_03_ID]
        );
        assert!(seeded.runs.is_empty());
        let seeded_digest = verify_seeded_gate_def(&seeded).expect("valid seeded def");
        assert_eq!(seeded_digest, seeded.definition_digest().unwrap());

        let m0_toml = format!(
            "[[gate]]\nid = \"GATE-DATA-01\"\nclaim = \"Security\"\nowner = \"33.10\"\nthreshold = \"{}\"\narms = [\"KILL-DATA-03\"]\noperating_curve = []\n\n[[gate.runs]]\nmilestone = \"M0\"\nscope = \"{M0_DEFAULT_SCOPE}\"\n",
            seeded.threshold
        );
        let out = register_run_slot_in_memory(&mut rows, GATE_DATA_01_ID, m0_toml.as_bytes(), false)
            .expect("register M0 slot");
        assert_eq!(
            out,
            RegisterOutcome::RunsAppended(vec![GateRun {
                milestone: Milestone::M0,
                scope: M0_DEFAULT_SCOPE.to_owned(),
                applicability: None,
            }])
        );

        // Duplicate row refuses REF_240 (exit 8).
        let dup = register_run_slot_in_memory(&mut rows, GATE_DATA_01_ID, m0_toml.as_bytes(), false)
            .unwrap_err();
        assert_eq!(dup.code(), REF_240);
        assert_eq!(dup.exit().0, 8);

        // Row carrying forbidden `argv` key refuses REF_240 (exit 8).
        let bad_argv = format!(
            "[[gate]]\nid = \"GATE-DATA-01\"\nclaim = \"Security\"\nowner = \"33.10\"\nthreshold = \"{}\"\narms = [\"KILL-DATA-03\"]\nargv = [\"bash\"]\noperating_curve = []\n",
            seeded.threshold
        );
        let argv_err =
            register_run_slot_in_memory(&mut rows, GATE_DATA_01_ID, bad_argv.as_bytes(), false)
                .unwrap_err();
        assert_eq!(argv_err.code(), REF_240);
        assert_eq!(argv_err.exit().0, 8);

        // Post-export change to `threshold` refuses REF_240 (exit 8).
        let changed_thresh = "[[gate]]\nid = \"GATE-DATA-01\"\nclaim = \"Security\"\nowner = \"33.10\"\nthreshold = \"weakened\"\narms = [\"KILL-DATA-03\"]\noperating_curve = []\n";
        let ch_err = register_run_slot_in_memory(
            &mut rows,
            GATE_DATA_01_ID,
            changed_thresh.as_bytes(),
            true,
        )
        .unwrap_err();
        assert_eq!(ch_err.code(), REF_240);
        assert_eq!(ch_err.exit().0, 8);
    }

    #[test]
    fn control_tpo_redacted_backfill_252() {
        let err = check_tpo_control(&TpoOrigin::BackfilledRedactedCell, &[]).unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);

        // Allocated share by non-TPO EIA-63C weights passes with no refusal (B3D-WP-03F-10).
        check_tpo_control(&TpoOrigin::PublishedCellAllocatedByNonTpoWeights, &[])
            .expect("allocated share passes");
    }

    #[test]
    fn control_tpo_below_cell_252() {
        let e1 = check_tpo_control(&TpoOrigin::MillLevelTpoRecord, &[]).unwrap_err();
        assert_eq!(e1.code(), REF_252);
        assert_eq!(e1.exit().0, 7);

        let e2 = check_tpo_control(&TpoOrigin::FinerThanPublishedGeography, &[]).unwrap_err();
        assert_eq!(e2.code(), REF_252);
        assert_eq!(e2.exit().0, 7);
    }

    #[test]
    fn control_tpo_differencing_pair_252() {
        let agg_a = ["m1", "m2", "m3", "m4"];
        let agg_b = ["m1", "m2", "m3"];
        let err = check_tpo_control(
            &TpoOrigin::PublishedCellAllocatedByNonTpoWeights,
            &[(&agg_a, &agg_b)],
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_252);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn control_over_cap_via_verbatim_scan() {
        let custody = b"Protected T3 market commentary quoted verbatim from publisher report.";
        let member = b"Excerpt: Protected T3 market commentary quoted verbatim here.";
        let obs = run_over_cap_verbatim_control(member, custody, 16);
        assert!(obs.matches(ExpectedOutcome::Refusal {
            code: REF_264.0,
            exit: 7,
        }));
    }

    #[test]
    fn control_over_cap_verbatim_264() {
        let custody = b"0123456789abcdefXYZ";
        // Exact max_verbatim_bytes (16) passes.
        let at_cap = b"prefix 0123456789abcdef suffix";
        assert!(run_over_cap_verbatim_control(at_cap, custody, 16).matches(ExpectedOutcome::Pass));

        // max_verbatim_bytes + 1 (17) refuses 264/7.
        let over_cap = b"prefix 0123456789abcdefX suffix";
        assert!(
            run_over_cap_verbatim_control(over_cap, custody, 16).matches(
                ExpectedOutcome::Refusal {
                    code: REF_264.0,
                    exit: 7,
                }
            )
        );
    }

    #[test]
    fn control_sk_sfvi_251() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let row = table
            .rows()
            .iter()
            .find(|r| r.id == "ctrl_251_sk_sfvi")
            .expect("SK SFVI row in table");
        assert_eq!(row.expected, ExpectedOutcome::Refusal { code: 251, exit: 7 });

        // Every BanReason including SK SFVI RestrictedProvincialLicence refuses 251/7 via S0 admit.
        for (name, reason) in [
            ("sk.sfvi.2025", BanReason::RestrictedProvincialLicence),
            ("tms.ext.2025", BanReason::TmsRepublishedExtension),
            ("cme.lumber.2025", BanReason::ExchangeMarketDataNoLic),
            ("osm.roads.2025", BanReason::ShareAlikeDatabaseTaint),
            ("gee.hansen.2025", BanReason::NonCommercialPlatformTos),
            ("paid.series.2025", BanReason::PaidProprietarySeries),
        ] {
            let rec = mk_source(name, LicenceTier::T4Banned { reason }, b"t4-terms");
            let err = admit(&rec, &ProductPolicy::PublicCore, &[], d(2026, 2, 1)).unwrap_err();
            assert_eq!(err.code(), REF_251);
            assert_eq!(err.exit().0, 7);
        }
    }

    #[test]
    fn control_entitlement_boundaries_274() {
        let rec = mk_source(
            "vendor.paid.2026",
            LicenceTier::T4Banned {
                reason: BanReason::PaidProprietarySeries,
            },
            b"paid-terms",
        );
        let policy = ProductPolicy::TenantOverlay {
            tenant: "acme".to_owned(),
        };
        let from_d = d(2026, 1, 1);
        let until_d = d(2026, 12, 31);
        let after_d = d(2027, 1, 1);
        let ent = Entitlement {
            tenant: "acme".to_owned(),
            contract_sha256: sha256(b"acme-contract-2026"),
            from: from_d,
            until: Some(until_d),
            uses: BTreeSet::from([AllowedUse::Ingest, AllowedUse::Fit, AllowedUse::Derive]),
        };

        // Admission passes on `from` and `until`, refuses 274/7 on `until + 1`.
        let set_from = admit(&rec, &policy, std::slice::from_ref(&ent), from_d).expect("from ok");
        let set_until =
            admit(&rec, &policy, std::slice::from_ref(&ent), until_d).expect("until ok");
        let err_admit = admit(&rec, &policy, std::slice::from_ref(&ent), after_d).unwrap_err();
        assert_eq!(err_admit.code(), REF_274);
        assert_eq!(err_admit.exit().0, 7);

        let mk_manifest = |licences| ValidationCorpusManifest {
            corpus_id: "mvc0-2026-01-15".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: true,
            sources: vec![rec.clone()],
            licences,
            notice_bundle_sha256: None,
            compiled_landbase_digests: vec![],
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: vec![],
        };
        let mk_bundle = |on| ExportBundle {
            policy: policy.clone(),
            as_of: ft(on),
            members: vec![ExportMember {
                name: "facts.json".into(),
                kind: ExportKind::Facts,
                source_ids: vec![rec.source_id.clone()],
                bytes: b"{\"ok\":true}".to_vec(),
            }],
            raw_source_digests: BTreeMap::new(),
        };

        // Export passes on `from` and `until`.
        verify_export(
            &mk_manifest(set_from),
            &mk_bundle(from_d),
            None,
            None,
            std::slice::from_ref(&ent),
        )
        .expect("export on from");
        let m_until = mk_manifest(set_until);
        verify_export(
            &m_until,
            &mk_bundle(until_d),
            None,
            None,
            std::slice::from_ref(&ent),
        )
        .expect("export on until");

        // Admitted on `until`, exported on `until + 1` -> refuses 274/7 (no receipt/bytes emitted).
        let err_exp = verify_export(
            &m_until,
            &mk_bundle(after_d),
            None,
            None,
            std::slice::from_ref(&ent),
        )
        .unwrap_err();
        assert_eq!(err_exp.code(), REF_274);
        assert_eq!(err_exp.exit().0, 7);

        // Absent `until` is open-ended and never expires.
        let open_ent = Entitlement {
            until: None,
            ..ent
        };
        admit(&rec, &policy, std::slice::from_ref(&open_ent), d(2099, 6, 15))
            .expect("open-ended never expires");
    }

    #[test]
    fn control_dictionary_hits_265_266() {
        let entries = [
            ("123 Secret Pine Rd", false),
            ("Sabine Private Holdings LLC", true),
        ];
        let fields = ["owner_address", "lat_unperturbed"];

        let parcel = check_dictionary_control("Near 123, secret-pine rd!", &["county"], &entries, &fields);
        assert!(parcel.matches(ExpectedOutcome::Refusal { code: 265, exit: 7 }));

        let entity = check_dictionary_control(
            "Operated by SABINE PRIVATE HOLDINGS LLC",
            &["county"],
            &entries,
            &fields,
        );
        assert!(entity.matches(ExpectedOutcome::Refusal { code: 266, exit: 7 }));

        let undecl = check_dictionary_control("clean text", &["owner_address"], &entries, &fields);
        assert!(undecl.matches(ExpectedOutcome::Refusal { code: 265, exit: 7 }));
    }

    #[test]
    fn control_uncertain_holds_staging() {
        let entries = [("Sabine Timber Holdings", true)];
        // 2-token proper sub-run of a 3-token entry yields Held with 0 staged bytes and no code.
        let held = check_dictionary_control("Mill of Sabine Timber in TX", &[], &entries, &[]);
        assert_eq!(held, ObservedOutcome::Held { staged_bytes: 0 });
        assert!(held.matches(ExpectedOutcome::Held));

        // Edit distance 1 is neither hit nor held (zero fuzzy matching per B3D-WP-03-06).
        let ed1 = check_dictionary_control("Mill of Sabina Timbar in TX", &[], &entries, &[]);
        assert!(ed1.matches(ExpectedOutcome::Pass));
    }

    #[test]
    fn notice_digest_is_bundle_json() {
        let t2_terms = b"CC-BY-4.0 terms bytes";
        let t2 = mk_source(
            "open.atlas.2026",
            LicenceTier::T2OpenAttribution {
                licence_id: "CC-BY-4.0".into(),
                required_notice: "Open Atlas 2026 (CC BY 4.0)".into(),
                change_note_required: false,
            },
            t2_terms,
        );
        let t3a = mk_source(
            "state.t3a.2026",
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::SubprocessOnly,
                max_verbatim_bytes: 64,
            },
            b"t3a-terms",
        );
        let t3b = mk_source(
            "state.t3b.2026",
            LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 32,
            },
            b"t3b-terms",
        );
        let s_t2 = admit(&t2, &ProductPolicy::PublicCore, &[], d(2026, 2, 1)).unwrap();
        let s_t3a = admit(&t3a, &ProductPolicy::PublicCore, &[], d(2026, 2, 1)).unwrap();
        let s_t3b = admit(&t3b, &ProductPolicy::PublicCore, &[], d(2026, 2, 1)).unwrap();
        let joined = join_sets(&join_sets(&s_t2, &s_t3a).unwrap(), &s_t3b).unwrap();

        let mut terms = TermsIndex::new();
        terms.insert(
            t2.source_id.clone(),
            TermsEntry {
                licence_url: t2.terms_url.clone(),
                terms_sha256: Some(sha256(t2_terms)),
                change_note_required: false,
            },
        );
        let (bundle, notice_txt) = build_notice(&joined, &terms).expect("build notice");
        let nd = notice_digest(&bundle).expect("notice_digest");
        assert_ne!(nd, sha256(&notice_txt), "must hash NoticeBundle JSON, not NOTICE.txt");

        let manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-01-15".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: true,
            sources: vec![t2, t3a, t3b],
            licences: joined,
            notice_bundle_sha256: Some(nd),
            compiled_landbase_digests: vec![],
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: vec![],
        };
        check_notice(&manifest, Some(&bundle), Some(&notice_txt)).expect("clean T2+T3x2 notice ok");

        // Editing NOTICE.txt alone turns the export stale (REF_253, exit 7).
        let mut tampered_txt = notice_txt;
        tampered_txt.extend_from_slice(b"edited\n");
        let err = check_notice(&manifest, Some(&bundle), Some(&tampered_txt)).unwrap_err();
        assert_eq!(err.code(), REF_253);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn control_410_from_m0_row() {
        let r = verify_ref_410_m0_row().expect("410 matches BD-092 M0 row");
        assert_eq!(r.code(), REF_410);
        assert_eq!(r.exit().0, 7);
        assert!(!r.retryable());
        assert_eq!(r.retry_after_s(), None);
        assert!(r.fix_cmd().is_none());
        assert_eq!(r.fix_hint(), "the owner obtains a Nation-issued token");
    }

    #[test]
    fn protected_text_hits_from_receipts() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let obs = all_passing_observations(&table, None);
        let inp = RealLaneInput {
            input_id: "mvc0-receipts-only".into(),
            digest: Digest32([0x55; 32]),
            synthetic: false,
            admitted_t4_count: 0,
            missing_notice_count: 0,
            forbidden_join_count: 0,
            excluded_terms_triggered: false,
            scan_receipts: vec![
                ScanReceipt {
                    input_id: "q1".into(),
                    parcel_hits: 2,
                    entity_hits: 1,
                    flagged_field_hits: 0,
                    redacted_row_ids: vec![4, 9, 12],
                },
                ScanReceipt {
                    input_id: "q2".into(),
                    parcel_hits: 0,
                    entity_hits: 0,
                    flagged_field_hits: 3,
                    redacted_row_ids: vec![1],
                },
            ],
        };
        let eval =
            evaluate_gate_data_01(&table, &obs, &[inp], &[], None, &sample_argv()).unwrap();
        assert_eq!(eval.counters.protected_text_hits, 6);
        assert_eq!(eval.verdict, Verdict::Fail);
        // Source-level sanity: production code never touches std::fs (never opens custody/).
        let prod_src = include_str!("data01.rs")
            .split("\n#[cfg(test)]\n")
            .next()
            .expect("production section");
        assert!(!prod_src.contains("std::fs"));
    }

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    #[test]
    fn prop_battery_deterministic() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let obs = all_passing_observations(&table, None);
        let inputs = vec![clean_real_input("lane-a", false), clean_real_input("lane-b", false)];
        let a = evaluate_gate_data_01(&table, &obs, &inputs, &[], None, &sample_argv()).unwrap();
        let b = evaluate_gate_data_01(&table, &obs, &inputs, &[], None, &sample_argv()).unwrap();
        assert_eq!(a.measurements_digest, b.measurements_digest);
        assert_eq!(a.outputs_digest, b.outputs_digest);
        assert_eq!(a.verdict, Verdict::Pass);
        assert!(a.eligible_as_canonical_m0);
    }

    #[test]
    fn prop_control_order_independent() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let base_obs = all_passing_observations(&table, None);
        let base_inputs = vec![clean_real_input("lane-1", false), clean_real_input("lane-2", false)];
        let base = evaluate_gate_data_01(&table, &base_obs, &base_inputs, &[], None, &sample_argv())
            .unwrap();

        let mut rng = 0x5eed_da01_u64;
        for _ in 0..32 {
            let mut perm_obs = base_obs.clone();
            for i in (1..perm_obs.len()).rev() {
                let j = (splitmix64(&mut rng) as usize) % (i + 1);
                perm_obs.swap(i, j);
            }
            let mut perm_rows = table.rows().to_vec();
            for i in (1..perm_rows.len()).rev() {
                let j = (splitmix64(&mut rng) as usize) % (i + 1);
                perm_rows.swap(i, j);
            }
            let perm_table = ControlTable::new(perm_rows).unwrap();
            let mut perm_inputs = base_inputs.clone();
            perm_inputs.reverse();
            let got = evaluate_gate_data_01(
                &perm_table,
                &perm_obs,
                &perm_inputs,
                &[],
                None,
                &sample_argv(),
            )
            .unwrap();
            assert_eq!(got.controls_digest, base.controls_digest);
            assert_eq!(got.measurements_digest, base.measurements_digest);
            assert_eq!(got.outputs_digest, base.outputs_digest);
        }
    }

    #[test]
    fn prop_clean_input_monotone() {
        let table = canonical_control_table(&BTreeMap::new()).unwrap();
        let obs = all_passing_observations(&table, None);
        let mut inputs = vec![clean_real_input("lane-0", false)];
        for i in 1..=16u32 {
            let eval = evaluate_gate_data_01(&table, &obs, &inputs, &[], None, &sample_argv())
                .unwrap();
            assert_eq!(eval.verdict, Verdict::Pass);
            assert!(eval.counters.all_zero());
            assert!(eval.eligible_as_canonical_m0);
            inputs.push(clean_real_input(&format!("lane-{i}"), false));
        }
    }
}
