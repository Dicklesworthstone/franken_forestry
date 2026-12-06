//! §10.6 `ForecastRecord` (`FMT-FCST-1`, `FMT-FCST-2`), `QuestionId` (`FMT-FCST-2/question`),
//! `PUBLIC_TENANT`, bootstrap `ForecastRecordSansWorld`, and the `FFOREST-REF-239` predictive-law
//! admission predicate (BD-277; B3D-WP-08-20/-21/-32/-33/-35/-36/-65).
//!
//! Pure K4 kernel: zero I/O, zero clocks, zero serde, zero bare `f64` parameters in `pub fn`.

use super::{CorrectionTag, LegacyAuthorSegment, SegmentKey};
use crate::scores::{AuctionStatus, ScoringRule, StatusLaw};
use fforest_claim::claim::interval::IntervalEnds;
use fforest_claim::claim::representation::{CodeClassTable, Representation};
use fforest_claim::claim::support::Support;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::data_contract::OutcomeVintageRule;
use fforest_core::ids::{
    Digest32, ForecastId, InputManifestDigest, LaneId, Principal, QuestionId, RegionId, ResolverId,
    SeriesId, SourceId, TenantId, WorldKind,
};
use fforest_core::refusal::{REF_218, REF_239, Refusal};
use fforest_core::time::{Days, ForestTime, TimeInterval};
use fforest_core::units::{DistSpec, FamilyKind, Interval, MeasurandId, Ratio};

/// BLAKE3 derive_key context for `FMT-FCST-2` (`ForecastId`, v2).
pub const FORMAT_FCST_V2: &str = "FMT-FCST-2";
/// BLAKE3 derive_key context for `FMT-FCST-1` (`ForecastId`, v1 legacy).
pub const FORMAT_FCST_V1: &str = "FMT-FCST-1";
/// BLAKE3 derive_key context for `QuestionId` (§10.9).
pub const FORMAT_QUESTION: &str = "FMT-FCST-2/question";
/// BLAKE3 derive_key context for v1 `LegacyAuthorSegment` (B3D-WP-08-36).
pub const FORMAT_FCST_V1_SEGMENT: &str = "FMT-FCST-1/segment";

/// Reserved tenant slug for public-resolver registrations and bootstrap imports (B3D-WP-08-32).
pub const PUBLIC_TENANT: &str = "public";

/// Typed [`TenantId`] for [`PUBLIC_TENANT`].
pub fn public_tenant() -> TenantId {
    TenantId::new(PUBLIC_TENANT).expect("public is a valid tenant slug")
}

/// Canonical `WorldKind::Real { tenant: TenantId("public") }` (B3D-WP-08-32).
pub fn public_real_world() -> WorldKind {
    WorldKind::Real {
        tenant: public_tenant(),
    }
}

/// §10.6 registration timing rule (ADR-FCST-02).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RegistrationRule {
    Strict,
    Availability,
}

impl Canonical for RegistrationRule {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Strict => "Strict",
            Self::Availability => "Availability",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("Strict") => Ok(Self::Strict),
            Some("Availability") => Ok(Self::Availability),
            _ => Err(CanonicalError::new(0, "unknown RegistrationRule variant")),
        }
    }
}

/// §10.9 canonical question specification whose `FMT-FCST-2/question` digest is [`QuestionId`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Question {
    pub source: SourceId,
    pub series: SeriesId,
    pub target: TimeInterval,
}

impl Question {
    /// Canonical P-8 byte encoding (`{"series":...,"source":...,"target":{"end":...,"start":...}}`).
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::encode(&self.to_value()).expect("Question P-8 encoding is infallible")
    }

    /// Strict P-8 decode (`FFOREST-REF-218` on noncanonical or malformed bytes).
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref_218("forecast.question.decode"))?;
        let q = Self::from_value(&val).map_err(|_| ref_218("forecast.question.schema"))?;
        if q.p8_bytes() != bytes {
            return Err(ref_218("forecast.question.noncanonical"));
        }
        Ok(q)
    }

    /// Closed [`Interval<ForestTime>`] equal to `[target.start(), target.end()]` (B3D-WP-08-33).
    pub fn target_window(&self) -> Interval<ForestTime> {
        Interval::new(self.target.start(), self.target.end())
            .expect("TimeInterval guarantees start < end")
    }
}

impl Canonical for Question {
    fn to_value(&self) -> Value {
        obj([
            ("series", self.series.to_value()),
            ("source", self.source.to_value()),
            ("target", self.target.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["series", "source", "target"])?;
        Ok(Self {
            source: SourceId::from_value(value.get("source").expect("checked"))?,
            series: SeriesId::from_value(value.get("series").expect("checked"))?,
            target: TimeInterval::from_value(value.get("target").expect("checked"))?,
        })
    }
}

/// Derive [`QuestionId`] = `BLAKE3 derive_key("FMT-FCST-2/question")` over P-8 `{source, series, target}`.
pub fn question_id(q: &Question) -> QuestionId {
    QuestionId(Digest32::derive(FORMAT_QUESTION, &q.p8_bytes()))
}

/// §10.6 immutable `FMT-FCST-2` forecast record.
///
/// Witness receipts and gate eligibility are separate ledger records joined at read time,
/// never fields of `ForecastRecord`. `recorded` comes solely from ledger time evidence.
#[derive(Clone, Debug, PartialEq)]
pub struct ForecastRecord {
    pub question: QuestionId,
    pub estimand: MeasurandId,
    pub support: Support,
    pub dist: Representation,
    pub info_set: InputManifestDigest,
    pub rule: RegistrationRule,
    pub resolver: ResolverId,
    pub vintage: OutcomeVintageRule,
    pub window: Interval<ForestTime>,
    pub scoring: ScoringRule,
    pub baselines: Vec<ForecastId>,
    pub author: Principal,
    pub segment: SegmentKey,
    pub world: WorldKind,
    pub lane: LaneId,
    /// `AuctionOutcome` only (else `None`): one `Ratio` per frozen `StatusSet` member in
    /// declaration order, summing to 1 (B3D-WP-08-20).
    pub status_p: Option<Vec<(AuctionStatus, Ratio)>>,
}

/// Legacy v1 (`FMT-FCST-1`) author-based segment body preserved for historical reads
/// (ADR-LEDGER-03, B3D-WP-08-36). Never converts to [`SegmentKey`] and never pools (`229`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct V1AuthorSegmentBody {
    pub family: FamilyKind,
    pub estimand: MeasurandId,
    pub lane: LaneId,
    pub region: RegionId,
    pub horizon: Days,
    pub author: Principal,
    pub correction: CorrectionTag,
}

impl V1AuthorSegmentBody {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::encode(&self.to_value())
    }

    /// Derive `LegacyAuthorSegment(derive_key("FMT-FCST-1/segment", p8_bytes))`.
    pub fn to_legacy_segment(&self) -> Result<LegacyAuthorSegment, CanonicalError> {
        let bytes = self.p8_bytes()?;
        Ok(LegacyAuthorSegment(Digest32::derive(
            FORMAT_FCST_V1_SEGMENT,
            &bytes,
        )))
    }
}

impl Canonical for V1AuthorSegmentBody {
    fn to_value(&self) -> Value {
        obj([
            ("author", self.author.to_value()),
            ("correction", self.correction.to_value()),
            ("estimand", self.estimand.to_value()),
            ("family", self.family.to_value()),
            ("horizon", self.horizon.0.to_value()),
            ("lane", self.lane.to_value()),
            ("region", self.region.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "author",
                "correction",
                "estimand",
                "family",
                "horizon",
                "lane",
                "region",
            ],
        )?;
        Ok(Self {
            family: FamilyKind::from_value(value.get("family").expect("checked"))?,
            estimand: MeasurandId::from_value(value.get("estimand").expect("checked"))?,
            lane: LaneId::from_value(value.get("lane").expect("checked"))?,
            region: RegionId::from_value(value.get("region").expect("checked"))?,
            horizon: Days(u32::from_value(value.get("horizon").expect("checked"))?),
            author: Principal::from_value(value.get("author").expect("checked"))?,
            correction: CorrectionTag::from_value(value.get("correction").expect("checked"))?,
        })
    }
}

/// Legacy `FMT-FCST-1` forecast record whose `segment` uses [`V1AuthorSegmentBody`]
/// instead of a procedure-keyed [`SegmentKey`] (B3D-WP-08-36).
#[derive(Clone, Debug, PartialEq)]
pub struct ForecastRecordV1 {
    pub question: QuestionId,
    pub estimand: MeasurandId,
    pub support: Support,
    pub dist: Representation,
    pub info_set: InputManifestDigest,
    pub rule: RegistrationRule,
    pub resolver: ResolverId,
    pub vintage: OutcomeVintageRule,
    pub window: Interval<ForestTime>,
    pub scoring: ScoringRule,
    pub baselines: Vec<ForecastId>,
    pub author: Principal,
    pub segment: V1AuthorSegmentBody,
    pub world: WorldKind,
    pub lane: LaneId,
    pub status_p: Option<Vec<(AuctionStatus, Ratio)>>,
}

/// Bootstrap `FMT-BOOTCHAIN-1` `Forecast` line body: §10.6 `FMT-FCST-2` without `world`
/// (always `Real { tenant: PUBLIC_TENANT }` at import) and with uninterpreted 64-hex line
/// digests in `baselines` (BD-116 / BD-277 / BD-289, B3D-WP-08-65).
#[derive(Clone, Debug, PartialEq)]
pub struct ForecastRecordSansWorld {
    pub question: QuestionId,
    pub estimand: MeasurandId,
    pub support: Support,
    pub dist: Representation,
    pub info_set: InputManifestDigest,
    pub rule: RegistrationRule,
    pub resolver: ResolverId,
    pub vintage: OutcomeVintageRule,
    pub window: Interval<ForestTime>,
    pub scoring: ScoringRule,
    pub baselines: Vec<Digest32>,
    pub author: Principal,
    pub segment: SegmentKey,
    pub lane: LaneId,
    pub status_p: Option<Vec<(AuctionStatus, Ratio)>>,
}

impl ForecastRecordSansWorld {
    /// Reconstruct a full `FMT-FCST-2` [`ForecastRecord`] under `Real { tenant: "public" }`
    /// using caller-mapped baseline `ForecastId`s (B3D-WP-08-65).
    pub fn into_public_v2(self, mapped_baselines: Vec<ForecastId>) -> ForecastRecord {
        ForecastRecord {
            question: self.question,
            estimand: self.estimand,
            support: self.support,
            dist: self.dist,
            info_set: self.info_set,
            rule: self.rule,
            resolver: self.resolver,
            vintage: self.vintage,
            window: self.window,
            scoring: self.scoring,
            baselines: mapped_baselines,
            author: self.author,
            segment: self.segment,
            world: public_real_world(),
            lane: self.lane,
            status_p: self.status_p,
        }
    }
}

fn ref_218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("owned refusal 218")
}

fn ref_239(reason: &str) -> Refusal {
    Refusal::at(REF_239, format!("forecast.239/{reason}")).expect("owned refusal 239")
}

fn status_p_to_value(status_p: &Option<Vec<(AuctionStatus, Ratio)>>) -> Value {
    match status_p {
        None => Value::Null,
        Some(entries) => Value::Array(
            entries
                .iter()
                .map(|(st, p)| Value::Array(vec![st.to_value(), p.to_value()]))
                .collect(),
        ),
    }
}

fn status_p_from_value(value: &Value) -> Result<Option<Vec<(AuctionStatus, Ratio)>>, CanonicalError> {
    match value {
        Value::Null => Ok(None),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let pair = item
                    .as_array()
                    .filter(|p| p.len() == 2)
                    .ok_or_else(|| CanonicalError::new(0, "status_p entry must be [status, ratio]"))?;
                out.push((
                    AuctionStatus::from_value(&pair[0])?,
                    Ratio::from_value(&pair[1])?,
                ));
            }
            Ok(Some(out))
        }
        _ => Err(CanonicalError::new(0, "status_p must be null or array")),
    }
}

fn v2_to_value(record: &ForecastRecord) -> Result<Value, Refusal> {
    let dist = record
        .dist
        .to_canonical_value()
        .map_err(|_| ref_218("forecast.v2.dist"))?;
    record
        .scoring
        .validate()
        .map_err(|_| ref_218("forecast.v2.scoring"))?;
    Ok(obj([
        ("author", record.author.to_value()),
        ("baselines", record.baselines.to_value()),
        ("dist", dist),
        ("estimand", record.estimand.to_value()),
        ("info_set", record.info_set.to_value()),
        ("lane", record.lane.to_value()),
        ("question", record.question.to_value()),
        ("resolver", record.resolver.to_value()),
        ("rule", record.rule.to_value()),
        ("scoring", record.scoring.to_value()),
        ("segment", record.segment.to_value()),
        ("status_p", status_p_to_value(&record.status_p)),
        ("support", record.support.to_value()),
        ("vintage", record.vintage.to_value()),
        ("window", record.window.to_value()),
        ("world", record.world.to_value()),
    ]))
}

/// Encode a `FMT-FCST-2` [`ForecastRecord`] to canonical P-8 JSON bytes.
pub fn encode_v2(record: &ForecastRecord) -> Result<Vec<u8>, Refusal> {
    let val = v2_to_value(record)?;
    canonical::encode(&val).map_err(|_| ref_218("forecast.v2.encode"))
}

/// Strictly decode `FMT-FCST-2` P-8 bytes (re-encodes and compares bytes; any difference
/// refuses `FFOREST-REF-218`, exit 8).
pub fn decode_v2(bytes: &[u8]) -> Result<ForecastRecord, Refusal> {
    decode_v2_with_codes(bytes, &CodeClassTable::default())
}

/// Strictly decode `FMT-FCST-2` P-8 bytes using an explicit [`CodeClassTable`] for any
/// categorical representation.
pub fn decode_v2_with_codes(
    bytes: &[u8],
    codes: &CodeClassTable,
) -> Result<ForecastRecord, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("forecast.v2.decode"))?;
    require_fields(
        &val,
        &[
            "author",
            "baselines",
            "dist",
            "estimand",
            "info_set",
            "lane",
            "question",
            "resolver",
            "rule",
            "scoring",
            "segment",
            "status_p",
            "support",
            "vintage",
            "window",
            "world",
        ],
    )
    .map_err(|_| ref_218("forecast.v2.fields"))?;
    let record = ForecastRecord {
        question: QuestionId::from_value(val.get("question").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.question"))?,
        estimand: MeasurandId::from_value(val.get("estimand").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.estimand"))?,
        support: Support::from_value(val.get("support").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.support"))?,
        dist: Representation::from_canonical_value(val.get("dist").expect("checked"), codes)
            .map_err(|_| ref_218("forecast.v2.dist"))?,
        info_set: InputManifestDigest::from_value(val.get("info_set").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.info_set"))?,
        rule: RegistrationRule::from_value(val.get("rule").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.rule"))?,
        resolver: ResolverId::from_value(val.get("resolver").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.resolver"))?,
        vintage: OutcomeVintageRule::from_value(val.get("vintage").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.vintage"))?,
        window: Interval::<ForestTime>::from_value(val.get("window").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.window"))?,
        scoring: ScoringRule::from_value(val.get("scoring").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.scoring"))?,
        baselines: Vec::<ForecastId>::from_value(val.get("baselines").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.baselines"))?,
        author: Principal::from_value(val.get("author").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.author"))?,
        segment: SegmentKey::from_value(val.get("segment").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.segment"))?,
        world: WorldKind::from_value(val.get("world").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.world"))?,
        lane: LaneId::from_value(val.get("lane").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.lane"))?,
        status_p: status_p_from_value(val.get("status_p").expect("checked"))
            .map_err(|_| ref_218("forecast.v2.status_p"))?,
    };
    let reencoded = encode_v2(&record)?;
    if reencoded != bytes {
        return Err(ref_218("forecast.v2.noncanonical"));
    }
    Ok(record)
}

/// Strictly decode `FMT-FCST-2` bytes and verify that `record.question == question_id(question)`
/// and `record.window == question.target_window()` (B3D-WP-08-33; mismatch refuses `218`).
pub fn decode_v2_for_question(bytes: &[u8], question: &Question) -> Result<ForecastRecord, Refusal> {
    let record = decode_v2(bytes)?;
    if record.question != question_id(question) {
        return Err(ref_218("forecast.v2.question_mismatch"));
    }
    if record.window != question.target_window() {
        return Err(ref_218("forecast.v2.window_differs_from_target"));
    }
    Ok(record)
}

/// Encode a legacy `FMT-FCST-1` [`ForecastRecordV1`] to canonical P-8 JSON bytes.
pub fn encode_v1(record: &ForecastRecordV1) -> Result<Vec<u8>, Refusal> {
    let dist = record
        .dist
        .to_canonical_value()
        .map_err(|_| ref_218("forecast.v1.dist"))?;
    record
        .scoring
        .validate()
        .map_err(|_| ref_218("forecast.v1.scoring"))?;
    let val = obj([
        ("author", record.author.to_value()),
        ("baselines", record.baselines.to_value()),
        ("dist", dist),
        ("estimand", record.estimand.to_value()),
        ("info_set", record.info_set.to_value()),
        ("lane", record.lane.to_value()),
        ("question", record.question.to_value()),
        ("resolver", record.resolver.to_value()),
        ("rule", record.rule.to_value()),
        ("scoring", record.scoring.to_value()),
        ("segment", record.segment.to_value()),
        ("status_p", status_p_to_value(&record.status_p)),
        ("support", record.support.to_value()),
        ("vintage", record.vintage.to_value()),
        ("window", record.window.to_value()),
        ("world", record.world.to_value()),
    ]);
    canonical::encode(&val).map_err(|_| ref_218("forecast.v1.encode"))
}

/// Strictly decode legacy `FMT-FCST-1` bytes, yielding both the v1 record (with `author`
/// readable) and its non-poolable [`LegacyAuthorSegment`] (B3D-WP-08-36).
pub fn decode_v1(bytes: &[u8]) -> Result<(ForecastRecordV1, LegacyAuthorSegment), Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("forecast.v1.decode"))?;
    require_fields(
        &val,
        &[
            "author",
            "baselines",
            "dist",
            "estimand",
            "info_set",
            "lane",
            "question",
            "resolver",
            "rule",
            "scoring",
            "segment",
            "status_p",
            "support",
            "vintage",
            "window",
            "world",
        ],
    )
    .map_err(|_| ref_218("forecast.v1.fields"))?;
    let codes = CodeClassTable::default();
    let record = ForecastRecordV1 {
        question: QuestionId::from_value(val.get("question").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.question"))?,
        estimand: MeasurandId::from_value(val.get("estimand").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.estimand"))?,
        support: Support::from_value(val.get("support").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.support"))?,
        dist: Representation::from_canonical_value(val.get("dist").expect("checked"), &codes)
            .map_err(|_| ref_218("forecast.v1.dist"))?,
        info_set: InputManifestDigest::from_value(val.get("info_set").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.info_set"))?,
        rule: RegistrationRule::from_value(val.get("rule").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.rule"))?,
        resolver: ResolverId::from_value(val.get("resolver").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.resolver"))?,
        vintage: OutcomeVintageRule::from_value(val.get("vintage").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.vintage"))?,
        window: Interval::<ForestTime>::from_value(val.get("window").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.window"))?,
        scoring: ScoringRule::from_value(val.get("scoring").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.scoring"))?,
        baselines: Vec::<ForecastId>::from_value(val.get("baselines").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.baselines"))?,
        author: Principal::from_value(val.get("author").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.author"))?,
        segment: V1AuthorSegmentBody::from_value(val.get("segment").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.segment"))?,
        world: WorldKind::from_value(val.get("world").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.world"))?,
        lane: LaneId::from_value(val.get("lane").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.lane"))?,
        status_p: status_p_from_value(val.get("status_p").expect("checked"))
            .map_err(|_| ref_218("forecast.v1.status_p"))?,
    };
    let reencoded = encode_v1(&record)?;
    if reencoded != bytes {
        return Err(ref_218("forecast.v1.noncanonical"));
    }
    let legacy = record
        .segment
        .to_legacy_segment()
        .map_err(|_| ref_218("forecast.v1.segment_digest"))?;
    Ok((record, legacy))
}

/// Encode a bootstrap `FMT-BOOTCHAIN-1` record body (omitting `world`) to canonical P-8 JSON.
pub fn encode_without_world(record: &ForecastRecordSansWorld) -> Result<Vec<u8>, Refusal> {
    let dist = record
        .dist
        .to_canonical_value()
        .map_err(|_| ref_218("forecast.boot.dist"))?;
    record
        .scoring
        .validate()
        .map_err(|_| ref_218("forecast.boot.scoring"))?;
    let val = obj([
        ("author", record.author.to_value()),
        ("baselines", record.baselines.to_value()),
        ("dist", dist),
        ("estimand", record.estimand.to_value()),
        ("info_set", record.info_set.to_value()),
        ("lane", record.lane.to_value()),
        ("question", record.question.to_value()),
        ("resolver", record.resolver.to_value()),
        ("rule", record.rule.to_value()),
        ("scoring", record.scoring.to_value()),
        ("segment", record.segment.to_value()),
        ("status_p", status_p_to_value(&record.status_p)),
        ("support", record.support.to_value()),
        ("vintage", record.vintage.to_value()),
        ("window", record.window.to_value()),
    ]);
    canonical::encode(&val).map_err(|_| ref_218("forecast.boot.encode"))
}

/// Strictly decode a bootstrap `FMT-BOOTCHAIN-1` record body (omitting `world`).
pub fn decode_without_world(bytes: &[u8]) -> Result<ForecastRecordSansWorld, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("forecast.boot.decode"))?;
    require_fields(
        &val,
        &[
            "author",
            "baselines",
            "dist",
            "estimand",
            "info_set",
            "lane",
            "question",
            "resolver",
            "rule",
            "scoring",
            "segment",
            "status_p",
            "support",
            "vintage",
            "window",
        ],
    )
    .map_err(|_| ref_218("forecast.boot.fields"))?;
    let codes = CodeClassTable::default();
    let record = ForecastRecordSansWorld {
        question: QuestionId::from_value(val.get("question").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.question"))?,
        estimand: MeasurandId::from_value(val.get("estimand").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.estimand"))?,
        support: Support::from_value(val.get("support").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.support"))?,
        dist: Representation::from_canonical_value(val.get("dist").expect("checked"), &codes)
            .map_err(|_| ref_218("forecast.boot.dist"))?,
        info_set: InputManifestDigest::from_value(val.get("info_set").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.info_set"))?,
        rule: RegistrationRule::from_value(val.get("rule").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.rule"))?,
        resolver: ResolverId::from_value(val.get("resolver").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.resolver"))?,
        vintage: OutcomeVintageRule::from_value(val.get("vintage").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.vintage"))?,
        window: Interval::<ForestTime>::from_value(val.get("window").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.window"))?,
        scoring: ScoringRule::from_value(val.get("scoring").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.scoring"))?,
        baselines: Vec::<Digest32>::from_value(val.get("baselines").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.baselines"))?,
        author: Principal::from_value(val.get("author").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.author"))?,
        segment: SegmentKey::from_value(val.get("segment").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.segment"))?,
        lane: LaneId::from_value(val.get("lane").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.lane"))?,
        status_p: status_p_from_value(val.get("status_p").expect("checked"))
            .map_err(|_| ref_218("forecast.boot.status_p"))?,
    };
    let reencoded = encode_without_world(&record)?;
    if reencoded != bytes {
        return Err(ref_218("forecast.boot.noncanonical"));
    }
    Ok(record)
}

/// Derive a `FMT-FCST-2` [`ForecastId`] = `BLAKE3 derive_key("FMT-FCST-2")` over P-8 bytes.
pub fn forecast_id(bytes: &[u8]) -> ForecastId {
    ForecastId(Digest32::derive(FORMAT_FCST_V2, bytes))
}

/// Derive a legacy `FMT-FCST-1` [`ForecastId`] = `BLAKE3 derive_key("FMT-FCST-1")` over P-8 bytes.
pub fn forecast_id_v1(bytes: &[u8]) -> ForecastId {
    ForecastId(Digest32::derive(FORMAT_FCST_V1, bytes))
}

/// Check the standalone predictive-law representation rules (`FFOREST-REF-239`, exit 3;
/// B3D-WP-08-21, B3D-WP-08-35).
///
/// Refuses:
/// - `Projected`, `Category`, `Refused`;
/// - `Gamma`, `Beta`, `StudentT` (until a deterministic special-function lift is pinned);
/// - non-finite parameters, zero/negative scales (`Normal.sd <= 0`, `LogNormal.sigma <= 0`),
///   or degenerate `Uniform` (`lo >= hi`);
/// - invalid `Bernoulli` (`p` outside `[0, 1]`; endpoints `0/1` and `1/1` are admitted);
/// - `Dirac` with an all-zero sentinel basis (`cas_has` presence is additionally checked by
///   [`require_predictive_law_for_record`]).
pub fn require_predictive_law(dist: &Representation) -> Result<(), Refusal> {
    dist.check().map_err(|_| ref_239("invalid_shape"))?;
    match dist {
        Representation::Closed(spec) => check_closed_spec(spec),
        Representation::Ensemble { .. }
        | Representation::Interval(_)
        | Representation::Quantiles(_) => Ok(()),
        Representation::Projected { .. } => Err(ref_239("bare_projection")),
        Representation::Category(_) => Err(ref_239("category_not_predictive")),
        Representation::Refused(_) => Err(ref_239("refused_not_predictive")),
    }
}

fn check_closed_spec(spec: &DistSpec) -> Result<(), Refusal> {
    match *spec {
        DistSpec::Normal { mu, sd } => {
            if !mu.is_finite() || !sd.is_finite() || sd <= 0.0 {
                return Err(ref_239("zero_or_invalid_normal_scale"));
            }
            Ok(())
        }
        DistSpec::LogNormal { mu, sigma } => {
            if !mu.is_finite() || !sigma.is_finite() || sigma <= 0.0 {
                return Err(ref_239("zero_or_invalid_lognormal_scale"));
            }
            Ok(())
        }
        DistSpec::Uniform { lo, hi } => {
            if !lo.is_finite() || !hi.is_finite() || lo >= hi {
                return Err(ref_239("degenerate_uniform"));
            }
            Ok(())
        }
        DistSpec::Dirac { basis, .. } => {
            if basis == Digest32([0u8; 32]) {
                return Err(ref_239("dirac_missing_basis"));
            }
            Ok(())
        }
        DistSpec::Bernoulli { p } => {
            if p < Ratio::ZERO || p > Ratio::ONE {
                return Err(ref_239("bernoulli_out_of_range"));
            }
            Ok(())
        }
        DistSpec::Gamma { .. } => Err(ref_239("unsupported_gamma")),
        DistSpec::Beta { .. } => Err(ref_239("unsupported_beta")),
        DistSpec::StudentT { .. } => Err(ref_239("unsupported_student_t")),
    }
}

/// Full record-level predictive-law check (`FFOREST-REF-239`, exit 3; B3D-WP-08-20/-21/-35):
/// validates `dist` against `scoring`, verifies `Dirac.basis` exists in main's CAS via `cas_has`,
/// and enforces the `status_p` contract on `AuctionOutcome` vs all other rules.
pub fn require_predictive_law_for_record(
    record: &ForecastRecord,
    cas_has: impl Fn(Digest32) -> bool,
) -> Result<(), Refusal> {
    require_predictive_law(&record.dist)?;
    record
        .scoring
        .validate()
        .map_err(|_| ref_239("invalid_scoring_rule"))?;

    if let Representation::Closed(DistSpec::Dirac { basis, .. }) = &record.dist
        && !cas_has(*basis)
    {
        return Err(ref_239("dirac_basis_absent_from_cas"));
    }

    match &record.scoring {
        ScoringRule::AuctionOutcome { statuses, .. } => {
            let Some(ref pairs) = record.status_p else {
                return Err(ref_239("auction_missing_status_p"));
            };
            StatusLaw::new(statuses.clone(), pairs.clone())
                .map_err(|_| ref_239("auction_invalid_status_p"))?;
            if !matches!(record.dist, Representation::Closed(_)) {
                return Err(ref_239("auction_dist_must_be_closed"));
            }
            Ok(())
        }
        other => {
            if record.status_p.is_some() {
                return Err(ref_239("unexpected_status_p"));
            }
            check_dist_matches_rule(&record.dist, other)
        }
    }
}

fn check_dist_matches_rule(dist: &Representation, rule: &ScoringRule) -> Result<(), Refusal> {
    match (dist, rule) {
        (Representation::Closed(DistSpec::Bernoulli { .. }), ScoringRule::Brier { .. }) => Ok(()),
        (_, ScoringRule::Brier { .. }) => Err(ref_239("brier_requires_bernoulli")),
        (Representation::Ensemble { .. }, ScoringRule::Crps { .. }) => Ok(()),
        (Representation::Ensemble { .. }, _) => Err(ref_239("ensemble_only_under_crps")),
        (Representation::Interval(ci), ScoringRule::Interval { level }) => {
            if ci.level() != Some(*level) {
                return Err(ref_239("interval_level_mismatch"));
            }
            if !matches!(ci.ends(), IntervalEnds::Closed { .. }) {
                return Err(ref_239("interval_must_be_closed"));
            }
            Ok(())
        }
        (Representation::Interval(_), _) => Err(ref_239("interval_only_under_interval_rule")),
        (Representation::Quantiles(qs), ScoringRule::Interval { level }) => {
            let half = Ratio::new(1, 2).expect("1/2");
            let one_minus = Ratio::ONE
                .checked_sub(*level)
                .ok_or_else(|| ref_239("invalid_interval_level"))?;
            let lo_q = one_minus
                .checked_mul(half)
                .ok_or_else(|| ref_239("invalid_interval_level"))?
                .as_f64();
            let hi_q = Ratio::ONE
                .checked_sub(
                    one_minus
                        .checked_mul(half)
                        .ok_or_else(|| ref_239("invalid_interval_level"))?,
                )
                .ok_or_else(|| ref_239("invalid_interval_level"))?
                .as_f64();
            let has_lo = qs.iter().any(|&(p, _)| (p - lo_q).abs() <= 1e-12);
            let has_hi = qs.iter().any(|&(p, _)| (p - hi_q).abs() <= 1e-12);
            if has_lo && has_hi {
                Ok(())
            } else {
                Err(ref_239("quantiles_missing_level_endpoints"))
            }
        }
        (Representation::Quantiles(_), _) => Err(ref_239("quantiles_only_under_interval_rule")),
        (Representation::Closed(_), ScoringRule::Crps { .. } | ScoringRule::LogDiagnostic) => {
            Ok(())
        }
        (
            Representation::Closed(
                DistSpec::Normal { .. }
                | DistSpec::LogNormal { .. }
                | DistSpec::Uniform { .. }
                | DistSpec::Dirac { .. },
            ),
            ScoringRule::Interval { .. },
        ) => Ok(()),
        (Representation::Closed(_), ScoringRule::Interval { .. }) => {
            Err(ref_239("closed_dist_incompatible_with_interval"))
        }
        (_, ScoringRule::AuctionOutcome { .. }) => unreachable!("handled above"),
        (
            Representation::Projected { .. }
            | Representation::Category(_)
            | Representation::Refused(_),
            _,
        ) => Err(ref_239("unsupported_representation")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::ForecasterIdentity;
    use crate::scores::{FiniteLaw, LossSpan, PriceNorm, SlotWeights, Span, StatusSet};
    use fforest_claim::claim::interval::{ClaimInterval, IntervalKind, IntervalMetadata, IntervalScope};
    use fforest_claim::claim::representation::{CodeClass, CodeClassTable};
    use fforest_claim::claim::support::{SpatialSupport, TemporalSupport};
    use fforest_core::ids::{
        CodeClassId, CodeId, MethodEditionId, ProjectionPolicyId, RealizationSpaceId, SessionId,
    };
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::units::{BasisSet, ExactQty, MeasUnit, QuantityKind};
    use std::collections::BTreeSet;

    fn d(b: u8) -> Digest32 {
        Digest32([b; 32])
    }

    fn sample_measurand() -> MeasurandId {
        MeasurandId::new(
            QuantityKind::Price,
            MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap()
    }

    fn sample_question() -> Question {
        Question {
            source: SourceId("tx.tfs.ttpt".into()),
            series: SeriesId("pine-saw-east".into()),
            target: TimeInterval::new(
                ForestTime::from_micros(1_704_067_200_000_000),
                ForestTime::from_micros(1_709_251_200_000_000),
            )
            .unwrap(),
        }
    }

    fn sample_support() -> Support {
        Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
            time: TemporalSupport::Span(sample_question().target_window()),
            cluster: None,
        }
    }

    fn sample_agent() -> Principal {
        Principal::Agent {
            program: "codex".into(),
            model: "gpt-5".into(),
            version: "1.0.0".into(),
            session: SessionId("sess-wp08-01".into()),
        }
    }

    fn sample_segment() -> SegmentKey {
        let fi = ForecasterIdentity::new(d(0x11), d(0x22), d(0x33), d(0x44), d(0x55), d(0x66));
        SegmentKey::for_forecaster(
            FamilyKind::World,
            sample_measurand(),
            LaneId::new("tx.ttpt.pine_saw").unwrap(),
            RegionId::new("tx-east").unwrap(),
            Days(60),
            &fi,
            CorrectionTag::Raw,
        )
    }

    fn sample_record() -> ForecastRecord {
        let q = sample_question();
        ForecastRecord {
            question: question_id(&q),
            estimand: sample_measurand(),
            support: sample_support(),
            dist: Representation::Closed(DistSpec::Normal { mu: 32.5, sd: 4.0 }),
            info_set: InputManifestDigest(d(0xAA)),
            rule: RegistrationRule::Availability,
            resolver: ResolverId("tx.ttpt.pine_saw".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            window: q.target_window(),
            scoring: ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            },
            baselines: vec![ForecastId(d(0xB1)), ForecastId(d(0xB2))],
            author: sample_agent(),
            segment: sample_segment(),
            world: public_real_world(),
            lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
            status_p: None,
        }
    }

    #[test]
    fn p8_forms_golden() {
        // Section 10.6 quoted example forms:
        let normal = Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 });
        assert_eq!(
            normal.p8_bytes().unwrap(),
            br#"{"Closed":{"Normal":{"mu":10,"sd":2}}}"#
        );
        let interval_rule = ScoringRule::Interval {
            level: Ratio::new(4, 5).unwrap(),
        };
        assert_eq!(
            canonical::to_bytes(&interval_rule).unwrap(),
            br#"{"Interval":{"level":"4/5"}}"#
        );
        assert_eq!(
            canonical::to_bytes(&ScoringRule::LogDiagnostic).unwrap(),
            br#""LogDiagnostic""#
        );
        let win = Interval::new(ForestTime::from_micros(10), ForestTime::from_micros(20)).unwrap();
        assert_eq!(canonical::to_bytes(&win).unwrap(), br#"{"hi":20,"lo":10}"#);

        // Full ForecastRecord golden round-trip and frozen key order.
        let rec = sample_record();
        let bytes = encode_v2(&rec).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        assert!(text.starts_with(r#"{"author":{"#));
        assert!(text.ends_with(r#""world":{"Real":{"tenant":"public"}}}"#));
        assert_eq!(decode_v2(&bytes).unwrap(), rec);
        let fid = forecast_id(&bytes);
        assert_eq!(fid, ForecastId(Digest32::derive("FMT-FCST-2", &bytes)));
    }

    #[test]
    fn ratio_spellings() {
        assert_eq!(
            canonical::from_bytes::<Ratio>(br#""4/5""#).unwrap(),
            Ratio::new(4, 5).unwrap()
        );
        assert_eq!(
            canonical::from_bytes::<Ratio>(br#""0/1""#).unwrap(),
            Ratio::ZERO
        );
        assert_eq!(
            canonical::from_bytes::<Ratio>(br#""-3/20""#).unwrap(),
            Ratio::new(-3, 20).unwrap()
        );
        for bad in [
            br#""8/10""#.as_slice(),
            br#""+4/5""#,
            br#""4/-5""#,
            br#""04/5""#,
            br#""4/05""#,
            br#""4/0""#,
        ] {
            let err = canonical::from_bytes::<Ratio>(bad).unwrap_err();
            assert_eq!(err.code(), 218);
        }
    }

    #[test]
    fn noncanonical_refuses_218() {
        let bytes = encode_v2(&sample_record()).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();

        // Inserted whitespace.
        let spaced = format!(" {text}");
        assert_eq!(decode_v2(spaced.as_bytes()).unwrap_err().code(), REF_218);

        // Added unknown field `"recorded"`.
        let added = format!(
            "{},\"recorded\":123}}",
            text.strip_suffix('}').unwrap()
        );
        assert_eq!(decode_v2(added.as_bytes()).unwrap_err().code(), REF_218);

        // Unsorted keys (swap world to front).
        let unsorted = br#"{"world":{"Real":{"tenant":"public"}},"author":null}"#;
        let err = decode_v2(unsorted).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);

        // Duplicate key.
        assert_eq!(
            decode_v2(br#"{"a":1,"a":2}"#).unwrap_err().code(),
            REF_218
        );

        // -0 and NaN rejected by P-8.
        assert!(canonical::decode(br#"{"x":-0}"#).is_err());
        assert!(canonical::decode(br#"{"x":NaN}"#).is_err());
    }

    #[test]
    fn separate_domains() {
        let bytes = encode_v2(&sample_record()).unwrap();
        let v1 = forecast_id_v1(&bytes);
        let v2 = forecast_id(&bytes);
        assert_ne!(v1, v2);
        assert_eq!(v2, ForecastId(Digest32::derive("FMT-FCST-2", &bytes)));
    }

    #[test]
    fn question_id_golden() {
        let q = sample_question();
        let bytes = q.p8_bytes();
        assert_eq!(
            std::str::from_utf8(&bytes).unwrap(),
            r#"{"series":"pine-saw-east","source":"tx.tfs.ttpt","target":{"end":1709251200000000,"start":1704067200000000}}"#
        );
        assert_eq!(
            question_id(&q),
            QuestionId(Digest32::derive("FMT-FCST-2/question", &bytes))
        );
        assert_eq!(Question::from_p8(&bytes).unwrap(), q);
    }

    #[test]
    fn bootchain_sans_world_round_trip() {
        let rec = sample_record();
        let sans = ForecastRecordSansWorld {
            question: rec.question,
            estimand: rec.estimand.clone(),
            support: rec.support.clone(),
            dist: rec.dist.clone(),
            info_set: rec.info_set,
            rule: rec.rule,
            resolver: rec.resolver.clone(),
            vintage: rec.vintage,
            window: rec.window,
            scoring: rec.scoring.clone(),
            baselines: vec![d(0xB1), d(0xB2)],
            author: rec.author.clone(),
            segment: rec.segment.clone(),
            lane: rec.lane.clone(),
            status_p: rec.status_p.clone(),
        };
        let bytes = encode_without_world(&sans).unwrap();
        assert!(!std::str::from_utf8(&bytes).unwrap().contains("\"world\""));
        let decoded = decode_without_world(&bytes).unwrap();
        assert_eq!(decoded, sans);
        let rebuilt = decoded.into_public_v2(vec![ForecastId(d(0xB1)), ForecastId(d(0xB2))]);
        assert_eq!(encode_v2(&rebuilt).unwrap(), encode_v2(&rec).unwrap());
    }

    #[test]
    fn v1_decode_preserved() {
        let rec = sample_record();
        let v1_rec = ForecastRecordV1 {
            question: rec.question,
            estimand: rec.estimand.clone(),
            support: rec.support.clone(),
            dist: rec.dist.clone(),
            info_set: rec.info_set,
            rule: rec.rule,
            resolver: rec.resolver.clone(),
            vintage: rec.vintage,
            window: rec.window,
            scoring: rec.scoring.clone(),
            baselines: rec.baselines.clone(),
            author: rec.author.clone(),
            segment: V1AuthorSegmentBody {
                family: rec.segment.family,
                estimand: rec.segment.estimand.clone(),
                lane: rec.segment.lane.clone(),
                region: rec.segment.region.clone(),
                horizon: rec.segment.horizon,
                author: rec.author.clone(),
                correction: rec.segment.correction,
            },
            world: rec.world.clone(),
            lane: rec.lane.clone(),
            status_p: None,
        };
        let bytes = encode_v1(&v1_rec).unwrap();
        let id = forecast_id_v1(&bytes);
        let (decoded, legacy) = decode_v1(&bytes).unwrap();
        assert_eq!(decoded, v1_rec);
        assert_eq!(decoded.author, rec.author);
        assert_eq!(
            legacy,
            LegacyAuthorSegment(Digest32::derive(
                FORMAT_FCST_V1_SEGMENT,
                &v1_rec.segment.p8_bytes().unwrap()
            ))
        );
        assert_eq!(id, ForecastId(Digest32::derive("FMT-FCST-1", &bytes)));
    }

    #[test]
    fn dirac_with_evidence_scores() {
        let basis = d(0x42);
        let mut rec = sample_record();
        rec.dist = Representation::Closed(DistSpec::Dirac {
            at: ExactQty {
                mantissa: 3000,
                scale: 2,
                unit: MeasUnit(1),
            },
            basis,
        });
        require_predictive_law(&rec.dist).unwrap();
        require_predictive_law_for_record(&rec, |dig| dig == basis).unwrap();

        // BD-273 CRPS gives |at - y|, and a wrong Dirac stays scored.
        let law = FiniteLaw::dirac(30.0).unwrap();
        assert!((law.crps(35.0).unwrap() - 5.0).abs() < 1e-12);
        assert!((law.crps(12.0).unwrap() - 18.0).abs() < 1e-12);
    }

    #[test]
    fn bare_projection_refuses_239() {
        let dist = Representation::Projected {
            value: ExactQty {
                mantissa: 30,
                scale: 0,
                unit: MeasUnit(1),
            },
            policy: ProjectionPolicyId(d(0x99)),
        };
        let err = require_predictive_law(&dist).unwrap_err();
        assert_eq!(err.code(), REF_239);
        assert_eq!(err.exit().0, 3);
        assert!(err.fix_hint().contains("register a distribution"));
    }

    #[test]
    fn zero_scale_normal_refuses_239() {
        let dist = Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 0.0 });
        let err = require_predictive_law(&dist).unwrap_err();
        assert_eq!(err.code(), REF_239);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn bernoulli_endpoints_admitted() {
        for p in [Ratio::ZERO, Ratio::ONE] {
            let mut rec = sample_record();
            rec.dist = Representation::Closed(DistSpec::Bernoulli { p });
            rec.scoring = ScoringRule::Brier {
                span: Span::Constant(LossSpan::from_ratio(Ratio::ONE).unwrap()),
                weights: SlotWeights::Equal,
            };
            require_predictive_law(&rec.dist).unwrap();
            require_predictive_law_for_record(&rec, |_| true).unwrap();
        }
    }

    #[test]
    fn upset_rate_dirac_at_one_admitted() {
        let basis = d(0x77);
        let statuses = StatusSet::new([
            AuctionStatus::AwardPriced,
            AuctionStatus::AwardUnpriced,
            AuctionStatus::NoAward,
        ])
        .unwrap();
        let mut rec = sample_record();
        rec.scoring = ScoringRule::AuctionOutcome {
            statuses,
            norm: PriceNorm::UpsetRate,
            w: Ratio::ONE,
            span: Span::PerSlot,
            weights: SlotWeights::Equal,
        };
        rec.dist = Representation::Closed(DistSpec::Dirac {
            at: ExactQty {
                mantissa: 1,
                scale: 0,
                unit: MeasUnit(21),
            },
            basis,
        });
        rec.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(7, 10).unwrap()),
            (AuctionStatus::AwardUnpriced, Ratio::new(2, 10).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(1, 10).unwrap()),
        ]);
        require_predictive_law_for_record(&rec, |dig| dig == basis).unwrap();
    }

    #[test]
    fn predicate_table_239() {
        // Unsupported Closed variants & degenerate Uniform.
        for bad in [
            Representation::Closed(DistSpec::Gamma { k: 2.0, theta: 1.0 }),
            Representation::Closed(DistSpec::Beta { a: 2.0, b: 3.0 }),
            Representation::Closed(DistSpec::StudentT {
                mu: 0.0,
                s: 1.0,
                nu: 5.0,
            }),
            Representation::Closed(DistSpec::Uniform { lo: 5.0, hi: 5.0 }),
            Representation::Refused(Refusal::at(REF_239, "forecast.239/test").unwrap()),
        ] {
            assert_eq!(require_predictive_law(&bad).unwrap_err().code(), REF_239);
        }

        // Category refused 239.
        let mut set = BTreeSet::new();
        set.insert(CodeId("Withdrawn".into()));
        let table =
            CodeClassTable::new(vec![(CodeClassId("auction-status".into()), set)]).unwrap();
        let cc = CodeClass::new(
            CodeClassId("auction-status".into()),
            CodeId("Withdrawn".into()),
            &table,
        )
        .unwrap();
        assert_eq!(
            require_predictive_law(&Representation::Category(cc))
                .unwrap_err()
                .code(),
            REF_239
        );

        // Dirac whose basis is absent from CAS refuses 239.
        let mut dirac_rec = sample_record();
        dirac_rec.dist = Representation::Closed(DistSpec::Dirac {
            at: ExactQty {
                mantissa: 10,
                scale: 0,
                unit: MeasUnit(1),
            },
            basis: d(0x55),
        });
        assert_eq!(
            require_predictive_law_for_record(&dirac_rec, |_| false)
                .unwrap_err()
                .code(),
            REF_239
        );

        // Quantiles under CRPS refuses 239.
        let mut q_rec = sample_record();
        q_rec.dist = Representation::Quantiles(vec![(0.1, 20.0), (0.9, 40.0)]);
        assert_eq!(
            require_predictive_law_for_record(&q_rec, |_| true)
                .unwrap_err()
                .code(),
            REF_239
        );
        // Same Quantiles under Interval(4/5) passes (0.1 and 0.9 match (1 ± 0.8)/2).
        q_rec.scoring = ScoringRule::Interval {
            level: Ratio::new(4, 5).unwrap(),
        };
        require_predictive_law_for_record(&q_rec, |_| true).unwrap();

        // Ensemble under CRPS passes.
        let mut ens_rec = sample_record();
        ens_rec.dist = Representation::Ensemble {
            space: RealizationSpaceId(d(0x12)),
            artifact: d(0x13),
        };
        require_predictive_law_for_record(&ens_rec, |_| true).unwrap();

        // Interval under Interval rule passes.
        let mut int_rec = sample_record();
        int_rec.scoring = ScoringRule::Interval {
            level: Ratio::new(4, 5).unwrap(),
        };
        int_rec.dist = Representation::Interval(
            ClaimInterval::new(
                IntervalEnds::Closed {
                    lo: ExactQty {
                        mantissa: 20,
                        scale: 0,
                        unit: MeasUnit(1),
                    },
                    hi: ExactQty {
                        mantissa: 40,
                        scale: 0,
                        unit: MeasUnit(1),
                    },
                },
                IntervalKind::Prediction,
                Some(Ratio::new(4, 5).unwrap()),
                IntervalMetadata {
                    target: d(1),
                    population: d(2),
                    horizon: sample_question().target,
                    conditioning: d(3),
                    method: d(4),
                    scope: IntervalScope::Marginal,
                },
                MeasUnit(1),
            )
            .unwrap(),
        );
        require_predictive_law_for_record(&int_rec, |_| true).unwrap();
    }

    #[test]
    fn status_p_rules_239() {
        let statuses = StatusSet::new([
            AuctionStatus::AwardPriced,
            AuctionStatus::AwardUnpriced,
            AuctionStatus::NoAward,
        ])
        .unwrap();
        let mut rec = sample_record();
        rec.scoring = ScoringRule::AuctionOutcome {
            statuses,
            norm: PriceNorm::UpsetRate,
            w: Ratio::ONE,
            span: Span::PerSlot,
            weights: SlotWeights::Equal,
        };

        // Null status_p on AuctionOutcome -> 239.
        rec.status_p = None;
        assert_eq!(
            require_predictive_law_for_record(&rec, |_| true)
                .unwrap_err()
                .code(),
            REF_239
        );

        // Missing status -> 239.
        rec.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(1, 2).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(1, 2).unwrap()),
        ]);
        assert_eq!(
            require_predictive_law_for_record(&rec, |_| true)
                .unwrap_err()
                .code(),
            REF_239
        );

        // Extra status -> 239.
        rec.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(1, 4).unwrap()),
            (AuctionStatus::AwardUnpriced, Ratio::new(1, 4).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(1, 4).unwrap()),
            (AuctionStatus::Withdrawn, Ratio::new(1, 4).unwrap()),
        ]);
        assert_eq!(
            require_predictive_law_for_record(&rec, |_| true)
                .unwrap_err()
                .code(),
            REF_239
        );

        // Sum 9/10 -> 239.
        rec.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(5, 10).unwrap()),
            (AuctionStatus::AwardUnpriced, Ratio::new(2, 10).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(2, 10).unwrap()),
        ]);
        assert_eq!(
            require_predictive_law_for_record(&rec, |_| true)
                .unwrap_err()
                .code(),
            REF_239
        );

        // Valid status_p round-trips in declaration order.
        rec.status_p = Some(vec![
            (AuctionStatus::AwardPriced, Ratio::new(5, 10).unwrap()),
            (AuctionStatus::AwardUnpriced, Ratio::new(3, 10).unwrap()),
            (AuctionStatus::NoAward, Ratio::new(2, 10).unwrap()),
        ]);
        require_predictive_law_for_record(&rec, |_| true).unwrap();
        let bytes = encode_v2(&rec).unwrap();
        assert_eq!(decode_v2(&bytes).unwrap(), rec);

        // status_p on CRPS record -> 239.
        let mut crps = sample_record();
        crps.status_p = rec.status_p;
        assert_eq!(
            require_predictive_law_for_record(&crps, |_| true)
                .unwrap_err()
                .code(),
            REF_239
        );
    }

    #[test]
    fn public_tenant_golden() {
        let bytes = canonical::to_bytes(&public_real_world()).unwrap();
        assert_eq!(bytes, br#"{"Real":{"tenant":"public"}}"#);
        assert_eq!(
            canonical::from_bytes::<WorldKind>(&bytes).unwrap(),
            public_real_world()
        );
    }

    #[test]
    fn window_differs_from_target_218() {
        let q = sample_question();
        let mut rec = sample_record();
        rec.window = Interval::new(
            q.target.start(),
            q.target.end().checked_add_days(1).unwrap(),
        )
        .unwrap();
        let bytes = encode_v2(&rec).unwrap();
        let err = decode_v2_for_question(&bytes, &q).unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    mod prop {
        use super::*;

        #[test]
        fn forecast_id_changes_with_any_field() {
            let key_bytes = Digest32::derive("WP08-TEST/forecast-record", b"").0;
            let key = [
                u32::from_le_bytes(key_bytes[0..4].try_into().unwrap()),
                u32::from_le_bytes(key_bytes[4..8].try_into().unwrap()),
            ];
            let base = sample_record();
            for i in 0u64..2_048 {
                let w = philox4x32_10([i as u32, (i >> 32) as u32, 0, 0], key);
                let mut rec = base.clone();
                rec.dist = Representation::Closed(DistSpec::Normal {
                    mu: 20.0 + f64::from(w[0] % 500) / 10.0,
                    sd: 1.0 + f64::from(w[1] % 100) / 10.0,
                });
                let mut info = [0u8; 32];
                info[0..4].copy_from_slice(&w[2].to_le_bytes());
                rec.info_set = InputManifestDigest(Digest32(info));
                rec.rule = if w[3] & 1 == 0 {
                    RegistrationRule::Strict
                } else {
                    RegistrationRule::Availability
                };
                let bytes = encode_v2(&rec).unwrap();
                let id1 = forecast_id(&bytes);
                assert_eq!(decode_v2(&bytes).unwrap(), rec);

                // Mutate one field cyclically across cases and confirm bytes & ID change.
                let mut mutated = rec.clone();
                match i % 6 {
                    0 => mutated.info_set.0.0[31] ^= 0xff,
                    1 => {
                        mutated.rule = match mutated.rule {
                            RegistrationRule::Strict => RegistrationRule::Availability,
                            RegistrationRule::Availability => RegistrationRule::Strict,
                        };
                    }
                    2 => mutated.baselines.push(ForecastId(d(0xFE))),
                    3 => {
                        mutated.vintage = OutcomeVintageRule::FinalRevisionAtHorizon {
                            lag_days: 30,
                        };
                    }
                    4 => mutated.segment.horizon = Days(90),
                    _ => mutated.question.0.0[0] ^= 0x01,
                }
                let bytes2 = encode_v2(&mutated).unwrap();
                let id2 = forecast_id(&bytes2);
                assert_ne!(bytes, bytes2);
                assert_ne!(id1, id2);
            }
        }
    }
}
