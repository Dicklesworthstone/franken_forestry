//! §10.6 `FMT-STUDY-1` study records (`UpdateDesign`, `TestRegime`, `MetricStatistic`,
//! `LanePower`, `StudyPurpose`, `StudyRecord`, `study_id`, `study_record_digest`,
//! `encode_study`, `decode_study`, `assign_update_units`; BD-277, B3D-WP-08-23/-46/-49/-50/-51/-55,
//! B3D-LEAD-22f).
//!
//! Pure K4 kernel: zero I/O, zero clocks, zero bare `f64` parameters in `pub fn`.

use crate::scores::ScoringRule;
use fforest_claim::claim::interval::IntervalEnds;
use fforest_claim::claim::support::Support;
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields, variant};
use fforest_core::data_contract::OutcomeVintageRule;
use fforest_core::ids::{Digest32, LaneId, QuestionId, RegionId, ResolverId, StudyId};
use fforest_core::refusal::{REF_218, REF_239, Refusal};
use fforest_core::time::{Days, ForestTime};
use fforest_core::units::{FamilyKind, Interval, MeasurandId, Ratio};
use std::collections::BTreeMap;

/// BLAKE3 derive_key context for `StudyId` (`FMT-STUDY-1`, over P-8 `{calendar, roster}`).
pub const FORMAT_STUDY: &str = "FMT-STUDY-1";
/// BLAKE3 derive_key context for a full `StudyRecord` P-8 digest.
pub const FORMAT_STUDY_RECORD: &str = "FMT-STUDY-1/record";
/// BLAKE3 derive_key context for `MetricStatistic` digest.
pub const FORMAT_METRIC: &str = "FMT-CALCERT-1/metric";

/// §10.6 update-unit grouping rule frozen with a study.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum UpdateDesign {
    QuarterMerge,
    SubQuarterSlice { m_b: u16 },
    FixedEpisodePeriods,
}

impl Canonical for UpdateDesign {
    fn to_value(&self) -> Value {
        match *self {
            Self::QuarterMerge => Value::str("QuarterMerge"),
            Self::SubQuarterSlice { m_b } => {
                variant("SubQuarterSlice", obj([("m_b", m_b.to_value())]))
            }
            Self::FixedEpisodePeriods => Value::str("FixedEpisodePeriods"),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return match s {
                "QuarterMerge" => Ok(Self::QuarterMerge),
                "FixedEpisodePeriods" => Ok(Self::FixedEpisodePeriods),
                _ => Err(CanonicalError::new(0, "unknown UpdateDesign unit variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid UpdateDesign"))?;
        match fields[0].0.as_str() {
            "SubQuarterSlice" => {
                require_fields(&fields[0].1, &["m_b"])?;
                let m_b = u16::from_value(fields[0].1.get("m_b").expect("checked"))?;
                if m_b == 0 {
                    return Err(CanonicalError::new(
                        0,
                        "SubQuarterSlice.m_b must be at least 1",
                    ));
                }
                Ok(Self::SubQuarterSlice { m_b })
            }
            _ => Err(CanonicalError::new(0, "unknown UpdateDesign variant")),
        }
    }
}

/// §10.6 / G-FCST-5 single test regime frozen with a study (B3D-WP-08-50).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TestRegime {
    AnytimeValid,
    FixedN,
}

impl Canonical for TestRegime {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::AnytimeValid => "AnytimeValid",
            Self::FixedN => "FixedN",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("AnytimeValid") => Ok(Self::AnytimeValid),
            Some("FixedN") => Ok(Self::FixedN),
            _ => Err(CanonicalError::new(0, "unknown TestRegime variant")),
        }
    }
}

/// §10.6 calibration metric statistic (`derive_key("FMT-CALCERT-1/metric")`).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MetricStatistic {
    Coverage { level: Ratio },
    NormalizedWidth,
    SubgroupCoverage { level: Ratio, subgroup: String },
}

impl MetricStatistic {
    /// Canonical P-8 digest under `FMT-CALCERT-1/metric`.
    pub fn digest(&self) -> Digest32 {
        let bytes = canonical::encode(&self.to_value()).expect("MetricStatistic P-8 is infallible");
        Digest32::derive(FORMAT_METRIC, &bytes)
    }
}

impl Canonical for MetricStatistic {
    fn to_value(&self) -> Value {
        match self {
            Self::Coverage { level } => {
                variant("Coverage", obj([("level", level.to_value())]))
            }
            Self::NormalizedWidth => Value::str("NormalizedWidth"),
            Self::SubgroupCoverage { level, subgroup } => variant(
                "SubgroupCoverage",
                obj([
                    ("level", level.to_value()),
                    ("subgroup", subgroup.to_value()),
                ]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if value.as_str() == Some("NormalizedWidth") {
            return Ok(Self::NormalizedWidth);
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid MetricStatistic"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "Coverage" => {
                require_fields(payload, &["level"])?;
                Ok(Self::Coverage {
                    level: Ratio::from_value(payload.get("level").expect("checked"))?,
                })
            }
            "SubgroupCoverage" => {
                require_fields(payload, &["level", "subgroup"])?;
                Ok(Self::SubgroupCoverage {
                    level: Ratio::from_value(payload.get("level").expect("checked"))?,
                    subgroup: String::from_value(payload.get("subgroup").expect("checked"))?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown MetricStatistic variant")),
        }
    }
}

/// §10.6 lane power specification frozen with a study (OPEN-FCST-2, B3D-WP-08-46).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LanePower {
    pub delta: Ratio,
    pub sd_d: Ratio,
    pub rho_upper: Ratio,
    pub missing: Ratio,
    pub refused: Ratio,
    pub rate_per_year: Ratio,
    pub n_req: u32,
}

impl Canonical for LanePower {
    fn to_value(&self) -> Value {
        obj([
            ("delta", self.delta.to_value()),
            ("missing", self.missing.to_value()),
            ("n_req", self.n_req.to_value()),
            ("rate_per_year", self.rate_per_year.to_value()),
            ("refused", self.refused.to_value()),
            ("rho_upper", self.rho_upper.to_value()),
            ("sd_d", self.sd_d.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "delta",
                "missing",
                "n_req",
                "rate_per_year",
                "refused",
                "rho_upper",
                "sd_d",
            ],
        )?;
        Ok(Self {
            delta: Ratio::from_value(value.get("delta").expect("checked"))?,
            sd_d: Ratio::from_value(value.get("sd_d").expect("checked"))?,
            rho_upper: Ratio::from_value(value.get("rho_upper").expect("checked"))?,
            missing: Ratio::from_value(value.get("missing").expect("checked"))?,
            refused: Ratio::from_value(value.get("refused").expect("checked"))?,
            rate_per_year: Ratio::from_value(value.get("rate_per_year").expect("checked"))?,
            n_req: u32::from_value(value.get("n_req").expect("checked"))?,
        })
    }
}

/// §10.6 study purpose set at commit (B3D-LEAD-22f; `ldaf.quarterly` is `ValidationOnly`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StudyPurpose {
    Calibration,
    ValidationOnly,
}

impl Canonical for StudyPurpose {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Calibration => "Calibration",
            Self::ValidationOnly => "ValidationOnly",
        })
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("Calibration") => Ok(Self::Calibration),
            Some("ValidationOnly") => Ok(Self::ValidationOnly),
            _ => Err(CanonicalError::new(0, "unknown StudyPurpose variant")),
        }
    }
}

/// §10.6 `FMT-STUDY-1` v1 study record (B3D-WP-08-51, B3D-LEAD-22f).
#[derive(Clone, Debug, PartialEq)]
pub struct StudyRecord {
    pub version: u16,
    pub lane: LaneId,
    pub calendar: Vec<ForestTime>,
    pub roster: Vec<(ForestTime, QuestionId)>,
    pub design: UpdateDesign,
    pub estimand: MeasurandId,
    pub support: Support,
    pub family: FamilyKind,
    pub region: RegionId,
    pub horizon: Days,
    pub resolver: ResolverId,
    pub vintage: OutcomeVintageRule,
    pub scoring: ScoringRule,
    pub domain: Option<Interval<f64>>,
    pub regime: TestRegime,
    pub clusters: Vec<(String, u32)>,
    pub hindcast_weight: Ratio,
    pub tolerances: Vec<(MetricStatistic, IntervalEnds)>,
    pub power: Option<LanePower>,
    pub purpose: StudyPurpose,
}

fn ref_218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("owned refusal 218")
}

fn ref_239(reason: &str) -> Refusal {
    Refusal::at(REF_239, format!("forecast.239/{reason}")).expect("owned refusal 239")
}

fn validate_calendar_and_roster(
    calendar: &[ForestTime],
    roster: &[(ForestTime, QuestionId)],
) -> Result<(), Refusal> {
    if calendar.is_empty() {
        return Err(ref_218("forecast.study.empty_calendar"));
    }
    if calendar.windows(2).any(|w| w[0] >= w[1]) {
        return Err(ref_218("forecast.study.calendar_not_ascending"));
    }
    if roster
        .windows(2)
        .any(|w| (w[0].0, w[0].1) >= (w[1].0, w[1].1))
    {
        return Err(ref_218("forecast.study.roster_not_sorted_unique"));
    }
    Ok(())
}

/// Derive [`StudyId`] = `BLAKE3 derive_key("FMT-STUDY-1")` over canonical P-8
/// `{"calendar":[...],"roster":[[cut, qid], ...]}` (B3D-WP-08-51).
pub fn study_id(
    calendar: &[ForestTime],
    roster: &[(ForestTime, QuestionId)],
) -> Result<StudyId, Refusal> {
    validate_calendar_and_roster(calendar, roster)?;
    let val = obj([
        (
            "calendar",
            Value::Array(calendar.iter().map(|t| t.to_value()).collect()),
        ),
        (
            "roster",
            Value::Array(
                roster
                    .iter()
                    .map(|(cut, q)| Value::Array(vec![cut.to_value(), q.to_value()]))
                    .collect(),
            ),
        ),
    ]);
    let bytes = canonical::encode(&val).map_err(|_| ref_218("forecast.study.id_encode"))?;
    Ok(StudyId(Digest32::derive(FORMAT_STUDY, &bytes)))
}

/// Derive the full `FMT-STUDY-1/record` digest over canonical P-8 `StudyRecord` bytes.
pub fn study_record_digest(bytes: &[u8]) -> Digest32 {
    Digest32::derive(FORMAT_STUDY_RECORD, bytes)
}

impl StudyRecord {
    /// Derive this study's [`StudyId`].
    pub fn id(&self) -> Result<StudyId, Refusal> {
        study_id(&self.calendar, &self.roster)
    }

    /// Validate structural (`218`) and bounded-domain (`239`) study invariants.
    pub fn validate(&self) -> Result<(), Refusal> {
        if self.version != 1 {
            return Err(ref_218("forecast.study.version"));
        }
        validate_calendar_and_roster(&self.calendar, &self.roster)?;
        if matches!(self.design, UpdateDesign::SubQuarterSlice { m_b: 0 }) {
            return Err(ref_218("forecast.study.zero_slice"));
        }
        self.scoring
            .validate()
            .map_err(|_| ref_218("forecast.study.scoring"))?;
        if self.hindcast_weight < Ratio::ZERO {
            return Err(ref_218("forecast.study.hindcast_weight"));
        }
        if self.domain.is_none() {
            if self
                .tolerances
                .iter()
                .any(|(m, _)| matches!(m, MetricStatistic::NormalizedWidth))
            {
                return Err(ref_239("normalized_width_requires_domain"));
            }
            if self.scoring.uses_per_slot_span() {
                return Err(ref_239("per_slot_span_requires_domain"));
            }
        }
        Ok(())
    }
}

impl Canonical for StudyRecord {
    fn to_value(&self) -> Value {
        obj([
            (
                "calendar",
                Value::Array(self.calendar.iter().map(|t| t.to_value()).collect()),
            ),
            (
                "clusters",
                Value::Array(
                    self.clusters
                        .iter()
                        .map(|(name, n)| Value::Array(vec![name.to_value(), n.to_value()]))
                        .collect(),
                ),
            ),
            ("design", self.design.to_value()),
            ("domain", self.domain.to_value()),
            ("estimand", self.estimand.to_value()),
            ("family", self.family.to_value()),
            ("hindcast_weight", self.hindcast_weight.to_value()),
            ("horizon", self.horizon.0.to_value()),
            ("lane", self.lane.to_value()),
            ("power", self.power.to_value()),
            ("purpose", self.purpose.to_value()),
            ("regime", self.regime.to_value()),
            ("region", self.region.to_value()),
            ("resolver", self.resolver.to_value()),
            (
                "roster",
                Value::Array(
                    self.roster
                        .iter()
                        .map(|(cut, q)| Value::Array(vec![cut.to_value(), q.to_value()]))
                        .collect(),
                ),
            ),
            ("scoring", self.scoring.to_value()),
            ("support", self.support.to_value()),
            (
                "tolerances",
                Value::Array(
                    self.tolerances
                        .iter()
                        .map(|(m, ends)| Value::Array(vec![m.to_value(), ends.to_value()]))
                        .collect(),
                ),
            ),
            ("version", self.version.to_value()),
            ("vintage", self.vintage.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "calendar",
                "clusters",
                "design",
                "domain",
                "estimand",
                "family",
                "hindcast_weight",
                "horizon",
                "lane",
                "power",
                "purpose",
                "regime",
                "region",
                "resolver",
                "roster",
                "scoring",
                "support",
                "tolerances",
                "version",
                "vintage",
            ],
        )?;
        let calendar = Vec::<ForestTime>::from_value(value.get("calendar").expect("checked"))?;
        let roster_arr = value
            .get("roster")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "roster must be an array"))?;
        let mut roster = Vec::with_capacity(roster_arr.len());
        for item in roster_arr {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "roster entry must be [cut, question]"))?;
            roster.push((
                ForestTime::from_value(&pair[0])?,
                QuestionId::from_value(&pair[1])?,
            ));
        }
        let clusters_arr = value
            .get("clusters")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "clusters must be an array"))?;
        let mut clusters = Vec::with_capacity(clusters_arr.len());
        for item in clusters_arr {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "cluster entry must be [name, count]"))?;
            clusters.push((String::from_value(&pair[0])?, u32::from_value(&pair[1])?));
        }
        let tol_arr = value
            .get("tolerances")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "tolerances must be an array"))?;
        let mut tolerances = Vec::with_capacity(tol_arr.len());
        for item in tol_arr {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "tolerance entry must be [metric, ends]"))?;
            tolerances.push((
                MetricStatistic::from_value(&pair[0])?,
                IntervalEnds::from_value(&pair[1])?,
            ));
        }
        Ok(Self {
            version: u16::from_value(value.get("version").expect("checked"))?,
            lane: LaneId::from_value(value.get("lane").expect("checked"))?,
            calendar,
            roster,
            design: UpdateDesign::from_value(value.get("design").expect("checked"))?,
            estimand: MeasurandId::from_value(value.get("estimand").expect("checked"))?,
            support: Support::from_value(value.get("support").expect("checked"))?,
            family: FamilyKind::from_value(value.get("family").expect("checked"))?,
            region: RegionId::from_value(value.get("region").expect("checked"))?,
            horizon: Days(u32::from_value(value.get("horizon").expect("checked"))?),
            resolver: ResolverId::from_value(value.get("resolver").expect("checked"))?,
            vintage: OutcomeVintageRule::from_value(value.get("vintage").expect("checked"))?,
            scoring: ScoringRule::from_value(value.get("scoring").expect("checked"))?,
            domain: Option::<Interval<f64>>::from_value(value.get("domain").expect("checked"))?,
            regime: TestRegime::from_value(value.get("regime").expect("checked"))?,
            clusters,
            hindcast_weight: Ratio::from_value(value.get("hindcast_weight").expect("checked"))?,
            tolerances,
            power: Option::<LanePower>::from_value(value.get("power").expect("checked"))?,
            purpose: StudyPurpose::from_value(value.get("purpose").expect("checked"))?,
        })
    }
}

/// Validate and encode a [`StudyRecord`] to canonical P-8 `FMT-STUDY-1` bytes.
pub fn encode_study(study: &StudyRecord) -> Result<Vec<u8>, Refusal> {
    study.validate()?;
    canonical::encode(&study.to_value()).map_err(|_| ref_218("forecast.study.encode"))
}

/// Strictly decode `FMT-STUDY-1` P-8 bytes (`218` on noncanonical/malformed; `239` if
/// `NormalizedWidth` or `PerSlot` lacks a bounded `domain`).
pub fn decode_study(bytes: &[u8]) -> Result<StudyRecord, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("forecast.study.decode"))?;
    let study = StudyRecord::from_value(&val).map_err(|_| ref_218("forecast.study.schema"))?;
    study.validate()?;
    let reencoded = encode_study(&study)?;
    if reencoded != bytes {
        return Err(ref_218("forecast.study.noncanonical"));
    }
    Ok(study)
}

/// Group resolved slots `(QuestionId, published_lo)` into update units per [`UpdateDesign`]
/// (B3D-WP-08-51):
///
/// - `QuarterMerge`: groups slots by UTC calendar quarter `(year, (month - 1) / 3 + 1)` of
///   `published_lo`, sorted ascending by quarter.
/// - `SubQuarterSlice { m_b }`: partitions slots in ascending `(published_lo, QuestionId)` order
///   into consecutive chunks of `m_b` sales; any shorter tail forms its own final unit.
/// - `FixedEpisodePeriods`: assigns each slot to the earliest frozen `calendar` cut `>= published_lo`
///   (or a final overflow bucket after the last cut if none exists), ordered by cut.
pub fn assign_update_units(
    design: UpdateDesign,
    calendar: &[ForestTime],
    slots: &[(QuestionId, ForestTime)],
) -> Vec<Vec<QuestionId>> {
    if slots.is_empty() {
        return Vec::new();
    }
    let mut ordered = slots.to_vec();
    ordered.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));

    match design {
        UpdateDesign::QuarterMerge => {
            let mut buckets: BTreeMap<(i32, u8), Vec<QuestionId>> = BTreeMap::new();
            for (qid, pub_lo) in ordered {
                let (civil, _) = pub_lo.to_civil();
                let quarter = (civil.month() - 1) / 3 + 1;
                buckets.entry((civil.year(), quarter)).or_default().push(qid);
            }
            buckets.into_values().collect()
        }
        UpdateDesign::SubQuarterSlice { m_b } => {
            let chunk = usize::from(m_b.max(1));
            ordered
                .chunks(chunk)
                .map(|slice| slice.iter().map(|(qid, _)| *qid).collect())
                .collect()
        }
        UpdateDesign::FixedEpisodePeriods => {
            let mut buckets: BTreeMap<usize, Vec<QuestionId>> = BTreeMap::new();
            for (qid, pub_lo) in ordered {
                let idx = calendar
                    .iter()
                    .position(|&cut| pub_lo <= cut)
                    .unwrap_or(calendar.len());
                buckets.entry(idx).or_default().push(qid);
            }
            buckets.into_values().collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scores::{LossSpan, SlotWeights, Span};
    use fforest_claim::claim::support::{SpatialSupport, TemporalSupport};
    use fforest_core::ids::MethodEditionId;
    use fforest_core::time::CivilDate;
    use fforest_core::units::{BasisSet, ExactQty, MeasUnit, QuantityKind};

    fn d(b: u8) -> Digest32 {
        Digest32([b; 32])
    }

    fn ts(year: i32, month: u8, day: u8) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(year, month, day).unwrap(), 0).unwrap()
    }

    fn sample_study(purpose: StudyPurpose) -> StudyRecord {
        let cal = vec![ts(2026, 3, 31), ts(2026, 6, 30)];
        let roster = vec![
            (ts(2026, 3, 31), QuestionId(d(0x01))),
            (ts(2026, 6, 30), QuestionId(d(0x02))),
        ];
        StudyRecord {
            version: 1,
            lane: LaneId::new("tx.ttpt.pine_saw").unwrap(),
            calendar: cal,
            roster,
            design: UpdateDesign::QuarterMerge,
            estimand: MeasurandId::new(
                QuantityKind::Price,
                MethodEditionId::new("ttpt-pine-saw-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            support: Support {
                landbase: None,
                space: SpatialSupport::Region(RegionId::new("tx-east").unwrap()),
                time: TemporalSupport::Atemporal,
                cluster: None,
            },
            family: FamilyKind::World,
            region: RegionId::new("tx-east").unwrap(),
            horizon: Days(60),
            resolver: ResolverId("tx.ttpt.pine_saw".into()),
            vintage: OutcomeVintageRule::FirstPublicationHashed,
            scoring: ScoringRule::Crps {
                span: Span::Constant(LossSpan::from_ratio(Ratio::new(20, 1).unwrap()).unwrap()),
                weights: SlotWeights::Equal,
            },
            domain: Some(Interval::new(0.0, 100.0).unwrap()),
            regime: TestRegime::AnytimeValid,
            clusters: vec![("release_epoch".into(), 2)],
            hindcast_weight: Ratio::ONE,
            tolerances: vec![(
                MetricStatistic::Coverage {
                    level: Ratio::new(4, 5).unwrap(),
                },
                IntervalEnds::Closed {
                    lo: ExactQty {
                        mantissa: 75,
                        scale: 2,
                        unit: MeasUnit(21),
                    },
                    hi: ExactQty {
                        mantissa: 85,
                        scale: 2,
                        unit: MeasUnit(21),
                    },
                },
            )],
            power: None,
            purpose,
        }
    }

    #[test]
    fn study_id_golden_and_study_record_golden() {
        let cal_study = sample_study(StudyPurpose::Calibration);
        let val_study = sample_study(StudyPurpose::ValidationOnly);

        // StudyId depends only on {calendar, roster}, so Calibration and ValidationOnly share it.
        let id_cal = cal_study.id().unwrap();
        let id_val = val_study.id().unwrap();
        assert_eq!(id_cal, id_val);

        let bytes_cal = encode_study(&cal_study).unwrap();
        let bytes_val = encode_study(&val_study).unwrap();
        assert_ne!(bytes_cal, bytes_val);
        assert_ne!(
            study_record_digest(&bytes_cal),
            study_record_digest(&bytes_val)
        );
        assert_eq!(decode_study(&bytes_cal).unwrap(), cal_study);
        assert_eq!(decode_study(&bytes_val).unwrap(), val_study);
    }

    #[test]
    fn study_cut_rules() {
        let q = |b: u8| QuestionId(d(b));

        // QuarterMerge: two Q1 slots, one Q2 slot.
        let qm = assign_update_units(
            UpdateDesign::QuarterMerge,
            &[],
            &[
                (q(1), ts(2026, 1, 15)),
                (q(2), ts(2026, 3, 20)),
                (q(3), ts(2026, 4, 10)),
            ],
        );
        assert_eq!(qm, vec![vec![q(1), q(2)], vec![q(3)]]);

        // SubQuarterSlice m_b = 3 with 5 slots -> chunk of 3 + tail of 2.
        let sq = assign_update_units(
            UpdateDesign::SubQuarterSlice { m_b: 3 },
            &[],
            &[
                (q(1), ts(2026, 1, 1)),
                (q(2), ts(2026, 1, 2)),
                (q(3), ts(2026, 1, 3)),
                (q(4), ts(2026, 1, 4)),
                (q(5), ts(2026, 1, 5)),
            ],
        );
        assert_eq!(sq, vec![vec![q(1), q(2), q(3)], vec![q(4), q(5)]]);

        // FixedEpisodePeriods: two calendar cuts.
        let cal = vec![ts(2026, 3, 31), ts(2026, 6, 30)];
        let fep = assign_update_units(
            UpdateDesign::FixedEpisodePeriods,
            &cal,
            &[
                (q(1), ts(2026, 2, 1)),
                (q(2), ts(2026, 3, 31)),
                (q(3), ts(2026, 5, 1)),
            ],
        );
        assert_eq!(fep, vec![vec![q(1), q(2)], vec![q(3)]]);
    }

    #[test]
    fn normalized_width_unbounded_239() {
        let mut s = sample_study(StudyPurpose::Calibration);
        s.domain = None;
        s.tolerances = vec![(
            MetricStatistic::NormalizedWidth,
            IntervalEnds::Upper(ExactQty {
                mantissa: 5,
                scale: 1,
                unit: MeasUnit(21),
            }),
        )];
        let err = encode_study(&s).unwrap_err();
        assert_eq!(err.code(), REF_239);
        assert_eq!(err.exit().0, 3);
    }
}
