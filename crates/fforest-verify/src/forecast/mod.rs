//! §10.6 forecast procedure identity (`FMT-FORECASTER-1`), structural segmentation
//! (`SegmentKey`, `CorrectionTag`), v1 legacy-author exclusion (`LegacyAuthorSegment`,
//! `FFOREST-REF-229`; BD-065, ADR-LEDGER-05, INV-FCST-5), `ForecastRecord` (`FMT-FCST-1/2`,
//! BD-277), `StudyRecord` (`FMT-STUDY-1`, BD-277), strict/availability rules & wording (BD-278),
//! baseline pairing (BD-279), and `Resolution` (`FMT-RESOLVE-1`, BD-281).
//!
//! Pure K4 kernel: `fforest-core`, `fforest-claim`, `crate::scores`, and `std` only; reads no
//! ledger, files, clocks, network, environment, or external randomness.

pub mod cal;
pub mod cal_eval;
pub mod calcert;
pub mod foil;
pub mod honesty;
pub mod investigation;
pub mod live_report;
pub mod pairing;
pub mod pool;
pub mod power;
pub mod record;
pub mod regime;
pub mod resolution;
pub mod rules;
pub mod settle;
pub mod study;

pub use cal::{
    CalArm, CalBudget, CalCampaignKind, CalCampaignResult, CalChallenge, CalRunPlan, CalTarget,
    CalThresholds, CalWorldRow, FORMAT_CALPLAN, FORMAT_CALPLAN_RESULT, GATE_CAL_M1_SCOPE,
    V1_HIDDEN_RANGE, V1_NULL_BLOCKS, V1_NULL_WORLDS, V1_ONSET, V1_SLOTS,
    V1_WORLDS_PER_CHALLENGE, WedgeBindingSpec, WedgeCalSlot, calibration_suite_contracts,
    calibration_suite_digests, encode_wedge_binding_entry, wedge_slots_on_growth_calendar,
};
pub use honesty::{
    BANNED_SKILL_PHRASES, CrossingView, CumulativeLoss, DiscoveryWeight, EValue, Exclusion,
    LearningRate, NullInvalid, ScoreDelta, SignDesign, SignEFactor, SkillSentence,
    default_sign_lambda, discovery_weight, exclusion, exclusion_for_study, lint_skill_wording_text,
    render_descriptive_difference, render_result_wording, render_skill, robustness_wording,
    weights, weights_for_study,
};
pub use investigation::{
    AlarmCandidate, CLOSE_ACT_NAME, CaseDisposition, CloseContext, Correction, FORMAT_CORRECTION,
    FORMAT_INVCASE, FORMAT_INVCASE_CASE, FORMAT_INVCASE_CLOSE, InvCaseRecord, InvestigationCase,
    InvestigationState, MonitorKey, ProbeRef, add_probe, case_id, close_case, close_subject,
    compute_catch_all_debit, decode_correction, decode_invcase_record, encode_correction,
    encode_invcase_record, invcase_record_digest, open_case, open_missing_case_refusal, rearm_case,
    refusal_validation_only_181, scan_alarms, validate_hypothesis_added,
};

pub use live_report::{
    Admission, AuditClaim, ClaimAuditKind, ClaimsAuditReport, FORMAT_LIVE01_REPORT, FlaggedClaim,
    LIVE01_KEYS, LaneAdmission, LaneReportInput, LiveLaneRow, LiveReport, SettlementReceiptSummary,
    admit, admit_calibration_certificate, approximate_power, audit_claims_beyond_power,
    f_stat_from_balanced_quarters, format_ratio_2dp, kish_n_eff, live_report, mde_at_n,
    projected_date_string, require_prospective_calibration, require_single_test_regime,
    rho_from_f_pivot,
};

pub use pairing::{
    PairingObservation, is_baseline_author, pairable, paired_difference, parse_baseline_cli_token,
};
pub use record::{
    FORMAT_FCST_V1, FORMAT_FCST_V1_SEGMENT, FORMAT_FCST_V2, FORMAT_QUESTION, ForecastRecord,
    ForecastRecordSansWorld, ForecastRecordV1, PUBLIC_TENANT, Question, RegistrationRule,
    V1AuthorSegmentBody, decode_v1, decode_v2, decode_v2_for_question, decode_v2_with_codes,
    decode_without_world, encode_v1, encode_v2, encode_without_world, forecast_id, forecast_id_v1,
    public_real_world, public_tenant, question_id, require_predictive_law,
    require_predictive_law_for_record,
};
pub use resolution::{
    FORMAT_RESOLVE, Resolution, ResolutionKind, SnapshotView, decode_resolution, encode_resolution,
    order_release, resolution_id, scoring_choice, unpinned_snapshot_refusal, void_for_status,
};
pub use rules::{RuleWording, counts, rule_wording};
pub use study::{
    FORMAT_METRIC, FORMAT_STUDY, FORMAT_STUDY_RECORD, LanePower, MetricStatistic, StudyPurpose,
    StudyRecord, TestRegime, UpdateDesign, assign_update_units, decode_study, encode_study,
    study_id, study_record_digest,
};

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{ClaimId, Digest32, LaneId, RegionId};
use fforest_core::refusal::{Refusal, RefusalCode};
use fforest_core::time::Days;
use fforest_core::units::{FamilyKind, MeasurandId};

/// BLAKE3 derive_key context for `FMT-FORECASTER-1` (`ForecasterIdentity` id; B3D-WP-02a-02).
pub const FORMAT_CONTEXT: &str = "FMT-FORECASTER-1";

/// BLAKE3 derive_key context for `ForecasterIdentity.pooling_rule` (B3D-WP-08-39).
pub const POOLING_RULE_CONTEXT: &str = "FMT-FORECASTER-1/pooling-rule";

/// BLAKE3 derive_key context for per-batch execution manifests (B3D-WP-08-39).
pub const EXECUTION_CONTEXT: &str = "FMT-FORECASTER-1/execution";

/// `FFOREST-REF-229 PooledProcedures` (exit 3).
pub const REF_POOLED_PROCEDURES: RefusalCode = RefusalCode(229);

/// Content-addressed procedure identity (`FMT-FORECASTER-1`, §10.6).
///
/// Any material change to any of the six component digests produces a distinct
/// `FMT-FORECASTER-1` id and therefore a new eligibility segment.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ForecasterIdentity {
    model: Digest32,
    prompt_and_config: Digest32,
    tools: Digest32,
    fitting_and_update: Digest32,
    data_contract: Digest32,
    pooling_rule: Digest32,
}

impl ForecasterIdentity {
    pub const fn new(
        model: Digest32,
        prompt_and_config: Digest32,
        tools: Digest32,
        fitting_and_update: Digest32,
        data_contract: Digest32,
        pooling_rule: Digest32,
    ) -> Self {
        Self {
            model,
            prompt_and_config,
            tools,
            fitting_and_update,
            data_contract,
            pooling_rule,
        }
    }

    pub const fn model(&self) -> Digest32 {
        self.model
    }
    pub const fn prompt_and_config(&self) -> Digest32 {
        self.prompt_and_config
    }
    pub const fn tools(&self) -> Digest32 {
        self.tools
    }
    pub const fn fitting_and_update(&self) -> Digest32 {
        self.fitting_and_update
    }
    pub const fn data_contract(&self) -> Digest32 {
        self.data_contract
    }
    pub const fn pooling_rule(&self) -> Digest32 {
        self.pooling_rule
    }

    /// Canonical P-8 v1 encoding of all six fields.
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_value()).expect("ForecasterIdentity P-8 encoding is infallible")
    }

    /// Strict P-8 v1 decoder (`FFOREST-REF-218` on noncanonical or malformed bytes).
    pub fn from_p8(bytes: &[u8]) -> Result<Self, canonical::Error> {
        let value = canonical::decode(bytes)?;
        Self::from_value(&value)
    }

    /// The `FMT-FORECASTER-1` identifier: `BLAKE3 derive_key("FMT-FORECASTER-1")` over P-8 bytes.
    pub fn id(&self) -> Digest32 {
        Digest32::derive(FORMAT_CONTEXT, &self.p8_bytes())
    }
}

impl Canonical for ForecasterIdentity {
    fn to_value(&self) -> Value {
        Value::object([
            ("data_contract", self.data_contract.to_value()),
            ("fitting_and_update", self.fitting_and_update.to_value()),
            ("model", self.model.to_value()),
            ("pooling_rule", self.pooling_rule.to_value()),
            ("prompt_and_config", self.prompt_and_config.to_value()),
            ("tools", self.tools.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(
            value,
            &[
                "data_contract",
                "fitting_and_update",
                "model",
                "pooling_rule",
                "prompt_and_config",
                "tools",
            ],
        )?;
        Ok(Self {
            model: Digest32::from_value(value.get("model").expect("checked"))?,
            prompt_and_config: Digest32::from_value(
                value.get("prompt_and_config").expect("checked"),
            )?,
            tools: Digest32::from_value(value.get("tools").expect("checked"))?,
            fitting_and_update: Digest32::from_value(
                value.get("fitting_and_update").expect("checked"),
            )?,
            data_contract: Digest32::from_value(value.get("data_contract").expect("checked"))?,
            pooling_rule: Digest32::from_value(value.get("pooling_rule").expect("checked"))?,
        })
    }
}

/// Digest of a canonical P-8 pooling-rule document under `FMT-FORECASTER-1/pooling-rule`
/// (B3D-WP-08-39). Refuses noncanonical P-8 input with `FFOREST-REF-218`.
pub fn pooling_rule_digest(p8_bytes: &[u8]) -> Result<Digest32, canonical::Error> {
    let _ = canonical::decode(p8_bytes)?;
    Ok(Digest32::derive(POOLING_RULE_CONTEXT, p8_bytes))
}

/// Digest of a canonical P-8 execution manifest under `FMT-FORECASTER-1/execution`
/// (B3D-WP-08-39). Refuses noncanonical P-8 input with `FFOREST-REF-218`.
pub fn execution_manifest_digest(p8_bytes: &[u8]) -> Result<Digest32, canonical::Error> {
    let _ = canonical::decode(p8_bytes)?;
    Ok(Digest32::derive(EXECUTION_CONTEXT, p8_bytes))
}

/// Whether a forecast score segment is raw or post-processed by a registered correction claim.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CorrectionTag {
    Raw,
    Corrected { correction: ClaimId },
}

impl Canonical for CorrectionTag {
    fn to_value(&self) -> Value {
        match self {
            Self::Raw => Value::object([("kind", Value::str("Raw"))]),
            Self::Corrected { correction } => Value::object([
                ("correction", correction.to_value()),
                ("kind", Value::str("Corrected")),
            ]),
        }
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let kind = value
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| canonical::Error::new(0, "CorrectionTag requires a string kind"))?;
        match kind {
            "Raw" => {
                canonical::require_fields(value, &["kind"])?;
                Ok(Self::Raw)
            }
            "Corrected" => {
                canonical::require_fields(value, &["correction", "kind"])?;
                let correction = ClaimId::from_value(value.get("correction").expect("checked"))?;
                Ok(Self::Corrected { correction })
            }
            _ => Err(canonical::Error::new(
                0,
                format!("unknown CorrectionTag kind `{kind}`"),
            )),
        }
    }
}

/// Structural forecast score segment key (§10.6, ADR-LEDGER-05, INV-FCST-5).
///
/// Keyed by registered `ForecasterIdentity` id (`procedure`) and `CorrectionTag`, never by
/// display name, session, or `Principal`.
///
/// No conversion from `Principal` exists:
/// ```compile_fail
/// use fforest_core::ids::{BaselineId, Principal};
/// use fforest_verify::forecast::SegmentKey;
/// let p = Principal::Baseline { id: BaselineId::new("b-1").unwrap() };
/// let _k: SegmentKey = SegmentKey::from(p);
/// ```
///
/// No conversion from `LegacyAuthorSegment` exists:
/// ```compile_fail
/// use fforest_core::ids::Digest32;
/// use fforest_verify::forecast::{LegacyAuthorSegment, SegmentKey};
/// let legacy = LegacyAuthorSegment(Digest32([1u8; 32]));
/// let _k: SegmentKey = legacy.into();
/// ```
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SegmentKey {
    pub family: FamilyKind,
    pub estimand: MeasurandId,
    pub lane: LaneId,
    pub region: RegionId,
    pub horizon: Days,
    pub procedure: Digest32,
    pub correction: CorrectionTag,
}

impl SegmentKey {
    /// Construct a `SegmentKey` whose `procedure` is the `FMT-FORECASTER-1` id of `forecaster`.
    pub fn for_forecaster(
        family: FamilyKind,
        estimand: MeasurandId,
        lane: LaneId,
        region: RegionId,
        horizon: Days,
        forecaster: &ForecasterIdentity,
        correction: CorrectionTag,
    ) -> Self {
        Self {
            family,
            estimand,
            lane,
            region,
            horizon,
            procedure: forecaster.id(),
            correction,
        }
    }

    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&self.to_value())
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, canonical::Error> {
        let value = canonical::decode(bytes)?;
        Self::from_value(&value)
    }
}

impl Canonical for SegmentKey {
    fn to_value(&self) -> Value {
        Value::object([
            ("correction", self.correction.to_value()),
            ("estimand", self.estimand.to_value()),
            ("family", self.family.to_value()),
            ("horizon", self.horizon.0.to_value()),
            ("lane", self.lane.to_value()),
            ("procedure", self.procedure.to_value()),
            ("region", self.region.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(
            value,
            &[
                "correction",
                "estimand",
                "family",
                "horizon",
                "lane",
                "procedure",
                "region",
            ],
        )?;
        Ok(Self {
            family: FamilyKind::from_value(value.get("family").expect("checked"))?,
            estimand: MeasurandId::from_value(value.get("estimand").expect("checked"))?,
            lane: LaneId::from_value(value.get("lane").expect("checked"))?,
            region: RegionId::from_value(value.get("region").expect("checked"))?,
            horizon: Days(u32::from_value(value.get("horizon").expect("checked"))?),
            procedure: Digest32::from_value(value.get("procedure").expect("checked"))?,
            correction: CorrectionTag::from_value(value.get("correction").expect("checked"))?,
        })
    }
}

/// Decoded `FMT-FCST-1` (v1) author-based segment (B3D-LEAD-02, B3D-WP-02a-26).
///
/// Distinct from [`SegmentKey`] with no conversion: no pooled join accepts it, and any runtime
/// pooling attempt that includes one refuses `FFOREST-REF-229` (`PooledProcedures`, exit 3).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LegacyAuthorSegment(pub Digest32);

impl LegacyAuthorSegment {
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_value()).expect("LegacyAuthorSegment P-8 encoding is infallible")
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, canonical::Error> {
        let value = canonical::decode(bytes)?;
        Self::from_value(&value)
    }
}

impl Canonical for LegacyAuthorSegment {
    fn to_value(&self) -> Value {
        Value::object([
            ("author_segment", self.0.to_value()),
            ("version", Value::Int(1)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        canonical::require_fields(value, &["author_segment", "version"])?;
        let version = u16::from_value(value.get("version").expect("checked"))?;
        if version != 1 {
            return Err(canonical::Error::new(
                0,
                format!("LegacyAuthorSegment requires version 1, found {version}"),
            ));
        }
        let digest = Digest32::from_value(value.get("author_segment").expect("checked"))?;
        Ok(Self(digest))
    }
}

/// A stored segment decoded from persisted bytes: either a v2 procedure [`SegmentKey`] or a
/// non-poolable v1 [`LegacyAuthorSegment`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoredSegment {
    V2(SegmentKey),
    LegacyV1(LegacyAuthorSegment),
}

impl StoredSegment {
    pub fn from_p8(bytes: &[u8]) -> Result<Self, canonical::Error> {
        let value = canonical::decode(bytes)?;
        Self::from_value(&value)
    }
}

impl Canonical for StoredSegment {
    fn to_value(&self) -> Value {
        match self {
            Self::V2(key) => Value::object([
                ("segment", key.to_value()),
                ("version", Value::Int(2)),
            ]),
            Self::LegacyV1(legacy) => legacy.to_value(),
        }
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let version = value
            .get("version")
            .ok_or_else(|| canonical::Error::new(0, "StoredSegment requires version"))?;
        let version = u16::from_value(version)?;
        match version {
            1 => Ok(Self::LegacyV1(LegacyAuthorSegment::from_value(value)?)),
            2 => {
                canonical::require_fields(value, &["segment", "version"])?;
                let seg = SegmentKey::from_value(value.get("segment").expect("checked"))?;
                Ok(Self::V2(seg))
            }
            other => Err(canonical::Error::new(
                0,
                format!("unsupported StoredSegment version {other}"),
            )),
        }
    }
}

/// One member of a runtime pooling request assembled from stored ledger records.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PoolingMember {
    pub record: Digest32,
    pub segment: StoredSegment,
}

/// Runtime wall around v1 author segments (BD-065, B3D-WP-02a-26): refuses
/// `FFOREST-REF-229 PooledProcedures` (exit 3), naming the offending v1 record digest, if and only
/// if at least one member decodes as [`LegacyAuthorSegment`].
pub fn check_pooling_members(members: &[PoolingMember]) -> Result<Vec<SegmentKey>, Refusal> {
    let mut keys = Vec::with_capacity(members.len());
    for member in members {
        match &member.segment {
            StoredSegment::V2(key) => keys.push(key.clone()),
            StoredSegment::LegacyV1(_) => {
                let locator = format!("forecast.pool.legacy_v1_record={}", member.record);
                let refusal = Refusal::at(REF_POOLED_PROCEDURES, locator)
                    .expect("FFOREST-REF-229 row and hex digest locator are valid");
                return Err(refusal);
            }
        }
    }
    Ok(keys)
}

/// Strict INV-FCST-5 segment-homogeneity check for pooled forecast queries (`BD-280`, `BD-287`):
/// refuses `FFOREST-REF-229 PooledProcedures` (exit 3) if any member is a legacy v1 author segment,
/// if two members belong to different `ForecasterIdentity` procedures, or if `Raw` and `Corrected`
/// segments are mixed.
pub fn check_homogeneous_segment_pool(
    members: &[PoolingMember],
) -> Result<Vec<SegmentKey>, Refusal> {
    let keys = check_pooling_members(members)?;
    if let Some(first) = keys.first() {
        for key in &keys[1..] {
            if key.procedure != first.procedure {
                return Err(Refusal::at(
                    REF_POOLED_PROCEDURES,
                    "forecast.pool.incompatible_procedure",
                )
                .expect("FFOREST-REF-229"));
            }
            if key.correction != first.correction {
                return Err(Refusal::at(
                    REF_POOLED_PROCEDURES,
                    "forecast.pool.raw_vs_corrected",
                )
                .expect("FFOREST-REF-229"));
            }
        }
    }
    Ok(keys)
}

/// BD-278 INV-FCST-1 property test directly in `fforest_verify::forecast` so
/// `cargo test -p fforest-verify forecast::register_before_resolve` selects it.
#[cfg(test)]
#[test]
fn register_before_resolve() {
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
    use fforest_core::units::Interval;

    let key_bytes = Digest32::derive("WP08-TEST/register-before-resolve", b"").0;
    let key = [
        u32::from_le_bytes(key_bytes[0..4].try_into().unwrap()),
        u32::from_le_bytes(key_bytes[4..8].try_into().unwrap()),
    ];

    let mk_bounds = |lo: i64, hi: i64, source: TimeSource| {
        TimeBounds::new(
            ForestTime::from_micros(lo),
            ForestTime::from_micros(hi),
            TimeEvidence {
                source,
                receipt: None,
            },
        )
        .unwrap()
    };

    for i in 0u64..10_000 {
        let w0 = philox4x32_10([i as u32, (i >> 32) as u32, 0, 0], key);
        let w1 = philox4x32_10([i as u32, (i >> 32) as u32, 1, 0], key);

        let v_lo = i64::from(w0[0] % 100_000);
        let v_hi = v_lo + 1 + i64::from(w0[1] % 20_000);
        let a_lo = i64::from(w0[2] % 100_000);
        let a_hi = a_lo + i64::from(w0[3] % 5_000);

        let (r_lo, r_hi) = match i % 12 {
            // Quarter of cases force exact boundaries and overlaps:
            0 => (a_lo - i64::from(w1[0] % 500), a_lo), // recorded.hi == available.lo
            1 => (v_lo - i64::from(w1[0] % 500), v_lo), // recorded.hi == valid.lo
            2 => {
                // overlap: recorded.lo < available.lo <= recorded.hi
                let lo = a_lo - 1 - i64::from(w1[0] % 500);
                let hi = a_lo + i64::from(w1[1] % 500);
                (lo, hi)
            }
            _ => {
                let lo = i64::from(w1[0] % 100_000);
                let hi = lo + i64::from(w1[1] % 5_000);
                (lo, hi)
            }
        };

        let valid =
            Interval::new(ForestTime::from_micros(v_lo), ForestTime::from_micros(v_hi)).unwrap();
        let available = mk_bounds(a_lo, a_hi, TimeSource::Publisher);
        let recorded = mk_bounds(r_lo, r_hi, TimeSource::Witness);

        let avail_ok = counts(RegistrationRule::Availability, valid, available, recorded);
        let strict_ok = counts(RegistrationRule::Strict, valid, available, recorded);

        assert_eq!(avail_ok, recorded.hi < available.lo);
        assert_eq!(
            strict_ok,
            recorded.hi < available.lo && recorded.hi < *valid.lo()
        );
        // Strict never counts where availability does not.
        if strict_ok {
            assert!(avail_ok);
        }

        // Monotonicity: moving recorded later never turns a non-count into a count.
        let shift = 1 + i64::from(w1[2] % 10_000);
        let later = mk_bounds(r_lo + shift, r_hi + shift, TimeSource::Witness);
        if !avail_ok {
            assert!(!counts(
                RegistrationRule::Availability,
                valid,
                available,
                later
            ));
        }
        if !strict_ok {
            assert!(!counts(RegistrationRule::Strict, valid, available, later));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::MethodEditionId;
    use fforest_core::units::{BasisSet, BasisTag, QuantityKind};

    fn d(byte: u8) -> Digest32 {
        Digest32([byte; 32])
    }

    fn golden_identity() -> ForecasterIdentity {
        ForecasterIdentity::new(d(0x11), d(0x22), d(0x33), d(0x44), d(0x55), d(0x66))
    }

    fn sample_measurand() -> MeasurandId {
        MeasurandId::new(
            QuantityKind::Volume,
            MethodEditionId::new("fia-nsvb-v1").unwrap(),
            BasisSet::from([BasisTag::OutsideBark]),
        )
        .unwrap()
    }

    mod forecaster {
        use super::*;

        const GOLDEN_P8: &str = concat!(
            r#"{"data_contract":"5555555555555555555555555555555555555555555555555555555555555555","#,
            r#""fitting_and_update":"4444444444444444444444444444444444444444444444444444444444444444","#,
            r#""model":"1111111111111111111111111111111111111111111111111111111111111111","#,
            r#""pooling_rule":"6666666666666666666666666666666666666666666666666666666666666666","#,
            r#""prompt_and_config":"2222222222222222222222222222222222222222222222222222222222222222","#,
            r#""tools":"3333333333333333333333333333333333333333333333333333333333333333"}"#,
        );
        const GOLDEN_ID: &str =
            "33de9919e0205d214c078190e2b446d66bf8cac1a6e50fc8012f9b3cd7bdca02";
        const POOLING_P8: &str = concat!(
            r#"{"executions":["agent:codex/*"],"#,
            r#""null":"7777777777777777777777777777777777777777777777777777777777777777","#,
            r#""slots":["ST-0001"]}"#,
        );
        const POOLING_ID: &str =
            "7192b480b32d551fe5a56e120c6f7ae44a6233bf49b44bbcc25fe31b0a043f12";
        const EXEC_P8: &str = concat!(
            r#"{"forecaster":"33de9919e0205d214c078190e2b446d66bf8cac1a6e50fc8012f9b3cd7bdca02","#,
            r#""info_set":"8888888888888888888888888888888888888888888888888888888888888888","#,
            r#""session":"sess-0001"}"#,
        );
        const EXEC_ID: &str =
            "ca13cb844976df63446d8825aeb550e6a18fd0c66c8cd31942c0586a472fda13";

        #[test]
        fn p8_golden() {
            let fi = golden_identity();
            let bytes = fi.p8_bytes();
            assert_eq!(std::str::from_utf8(&bytes).unwrap(), GOLDEN_P8);
            assert_eq!(fi.id().to_string(), GOLDEN_ID);
            assert_eq!(ForecasterIdentity::from_p8(&bytes).unwrap(), fi);
        }

        #[test]
        fn context_is_format_name() {
            let fi = golden_identity();
            let bytes = fi.p8_bytes();
            assert_eq!(fi.id(), Digest32::derive("FMT-FORECASTER-1", &bytes));
            assert_ne!(fi.id(), Digest32::derive("FMT-FORECASTER-1/other", &bytes));
            assert_ne!(
                fi.id(),
                Digest32::derive("FMT-FORECASTER-1/pooling-rule", &bytes)
            );
        }

        #[test]
        fn material_change_new_id() {
            let base = golden_identity();
            let variants = [
                ForecasterIdentity::new(d(0x91), d(0x22), d(0x33), d(0x44), d(0x55), d(0x66)),
                ForecasterIdentity::new(d(0x11), d(0x92), d(0x33), d(0x44), d(0x55), d(0x66)),
                ForecasterIdentity::new(d(0x11), d(0x22), d(0x93), d(0x44), d(0x55), d(0x66)),
                ForecasterIdentity::new(d(0x11), d(0x22), d(0x33), d(0x94), d(0x55), d(0x66)),
                ForecasterIdentity::new(d(0x11), d(0x22), d(0x33), d(0x44), d(0x95), d(0x66)),
                ForecasterIdentity::new(d(0x11), d(0x22), d(0x33), d(0x44), d(0x55), d(0x96)),
            ];
            let mut ids = std::collections::BTreeSet::new();
            ids.insert(base.id());
            for v in variants {
                assert_ne!(v.id(), base.id());
                assert!(ids.insert(v.id()), "collision across mutated fields");
            }
            assert_eq!(ids.len(), 7);
        }

        #[test]
        fn subcontext_pooling_rule_golden() {
            let got = pooling_rule_digest(POOLING_P8.as_bytes()).unwrap();
            assert_eq!(got.to_string(), POOLING_ID);
            assert!(pooling_rule_digest(b"{ \"a\": 1 }").is_err());
        }

        #[test]
        fn subcontext_execution_golden() {
            let got = execution_manifest_digest(EXEC_P8.as_bytes()).unwrap();
            assert_eq!(got.to_string(), EXEC_ID);
            assert!(execution_manifest_digest(b"{\"z\":1,\"a\":2}").is_err());
        }

        #[test]
        fn subcontexts_distinct() {
            let bytes = GOLDEN_P8.as_bytes();
            let a = Digest32::derive(FORMAT_CONTEXT, bytes);
            let b = pooling_rule_digest(bytes).unwrap();
            let c = execution_manifest_digest(bytes).unwrap();
            assert_ne!(a, b);
            assert_ne!(a, c);
            assert_ne!(b, c);
        }
    }

    mod segment {
        use super::*;

        #[test]
        fn procedure_is_forecaster_id() {
            let fi = golden_identity();
            let key = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("lane-stumpage").unwrap(),
                RegionId::new("us-se").unwrap(),
                Days(90),
                &fi,
                CorrectionTag::Raw,
            );
            assert_eq!(key.procedure, fi.id());
            let bytes = key.p8_bytes().unwrap();
            assert_eq!(SegmentKey::from_p8(&bytes).unwrap(), key);
        }

        #[test]
        fn raw_and_corrected_distinct() {
            let fi = golden_identity();
            let raw = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("lane-stumpage").unwrap(),
                RegionId::new("us-se").unwrap(),
                Days(90),
                &fi,
                CorrectionTag::Raw,
            );
            let c1 = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("lane-stumpage").unwrap(),
                RegionId::new("us-se").unwrap(),
                Days(90),
                &fi,
                CorrectionTag::Corrected {
                    correction: ClaimId(d(0xAA)),
                },
            );
            let c2 = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("lane-stumpage").unwrap(),
                RegionId::new("us-se").unwrap(),
                Days(90),
                &fi,
                CorrectionTag::Corrected {
                    correction: ClaimId(d(0xBB)),
                },
            );
            assert_ne!(raw, c1);
            assert_ne!(raw, c2);
            assert_ne!(c1, c2);
            assert_ne!(raw.p8_bytes().unwrap(), c1.p8_bytes().unwrap());
            assert_ne!(c1.p8_bytes().unwrap(), c2.p8_bytes().unwrap());
        }
    }

    mod v1 {
        use super::*;

        #[test]
        fn author_segment_decodes_as_legacy() {
            let raw_digest = d(0xAB);
            let legacy = LegacyAuthorSegment(raw_digest);
            let bytes = legacy.p8_bytes();
            let decoded = StoredSegment::from_p8(&bytes).unwrap();
            assert_eq!(
                decoded,
                StoredSegment::LegacyV1(LegacyAuthorSegment(raw_digest))
            );
            assert_eq!(LegacyAuthorSegment::from_p8(&bytes).unwrap().0, raw_digest);
        }

        #[test]
        fn runtime_pooling_with_legacy_refuses_229() {
            let fi = golden_identity();
            let v2_key = SegmentKey::for_forecaster(
                FamilyKind::World,
                sample_measurand(),
                LaneId::new("lane-stumpage").unwrap(),
                RegionId::new("us-se").unwrap(),
                Days(90),
                &fi,
                CorrectionTag::Raw,
            );
            let mut members: Vec<PoolingMember> = (1u8..=9)
                .map(|i| PoolingMember {
                    record: d(i),
                    segment: StoredSegment::V2(v2_key.clone()),
                })
                .collect();

            let accepted = check_pooling_members(&members).unwrap();
            assert_eq!(accepted.len(), 9);

            let legacy_rec = d(0xEE);
            members.push(PoolingMember {
                record: legacy_rec,
                segment: StoredSegment::LegacyV1(LegacyAuthorSegment(d(0xEF))),
            });
            let refusal = check_pooling_members(&members).unwrap_err();
            assert_eq!(refusal.code(), RefusalCode(229));
            assert_eq!(refusal.exit().0, 3);
            assert!(
                refusal.where_().as_str().contains(&legacy_rec.to_string()),
                "229 refusal locator must name the v1 record: {}",
                refusal.where_().as_str()
            );
        }
    }
}
