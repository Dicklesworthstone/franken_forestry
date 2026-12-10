//! `FMT-ELICIT-1` protocol registry reader, human-only [`ElicitationRecord`] upgrade path,
//! trial-vs-elicited lineage separation, and `BET-REG-1` decision-log validator (`BD-171`, §15.4,
//! §15.8, `ADR-REG-04`, `B3D-WP-05a-73`, `B3D-WP-05a-75`, `B3D-WP-05a-79`, `B3D-WP-04-17`,
//! `B3D-WP-05a-118`).
//!
//! Strictly K0-bound and I/O-free: imports only `fforest-core` (S0), `super::growth`, and `std`.

use super::growth::{ResponseCard, TreatmentKind};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields, unit_variant, variant,
};
use fforest_core::ids::{Digest32, PersonId, Principal, RuleId, SourceRef};
use fforest_core::refusal::{REF_109, REF_143, REF_218, REF_527, REF_709, Refusal};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Interval, QtyValue};
use std::collections::{BTreeMap, BTreeSet};

/// Repository-relative path of the `FMT-ELICIT-1` registry (`App. H.1`, `BD-171`).
pub const ELICITATION_PROTOCOLS_PATH: &str = "registries/elicitation_protocols.toml";
/// Domain label for `FMT-ELICIT-1` protocol row digests (`B3D-WP-05a-75`).
pub const FMT_ELICIT_1_DOMAIN: &str = "FMT-ELICIT-1";
/// Domain label for `FMT-ELICIT-1/record` elicitation-record digests (`B3D-WP-05a-75`).
pub const FMT_ELICIT_1_RECORD_DOMAIN: &str = "FMT-ELICIT-1/record";
/// Domain label for `BET-REG-1` P-8 decision-log entries.
pub const BET_REG_1_ENTRY_DOMAIN: &str = "FMT-DECISION-1/bet-reg-1";

/// M0 protocol id (`B3D-WP-05a-75`).
pub const M0_ELICIT_PROTOCOL_ID: &str = "fs1-response-v1";
/// Whole M0 elicitation method vocabulary (`B3D-WP-05a-75`).
pub const M0_ELICIT_METHOD: &str = "individual-interval-hull";
/// Pinned `derive_key("FMT-ELICIT-1")` digest of the canonical M0 `fs1-response-v1` row.
pub const FS1_RESPONSE_V1_DIGEST_HEX: &str =
    "5c0dd9e99665a519e2d3d616a74ace31d1216427deb0aa03bd9f103758c7ac90";

/// The five FS-1 treatment responses evaluated by `BET-REG-1` (§15.8).
pub const FS1_TREATMENTS: [TreatmentKind; 5] = [
    TreatmentKind::SitePrep,
    TreatmentKind::Herbicide,
    TreatmentKind::FertilizeNP,
    TreatmentKind::Genetics,
    TreatmentKind::PlantingDensity,
];

const PROTOCOL_ALLOWED_KEYS: [&str; 4] = ["id", "method", "min_experts", "quantiles"];

fn ref_109(locator: &str) -> Refusal {
    Refusal::at(REF_109, locator).expect("registered REF_109")
}

fn ref_143(locator: &str) -> Refusal {
    Refusal::at(REF_143, locator).expect("registered REF_143")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_527(locator: &str) -> Refusal {
    Refusal::at(REF_527, locator).expect("registered REF_527")
}

fn ref_709(locator: &str) -> Refusal {
    Refusal::at(REF_709, locator).expect("registered REF_709")
}

fn canon_f32(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { v }
}

fn f32_to_value(v: f32) -> Value {
    f64::from(canon_f32(v)).to_value()
}

fn f32_from_value(value: &Value, label: &str) -> Result<f32, CanonicalError> {
    let raw = f64::from_value(value)?;
    if !raw.is_finite() {
        return Err(CanonicalError::new(0, format!("{label} must be finite")));
    }
    let narrowed = raw as f32;
    if !narrowed.is_finite() {
        return Err(CanonicalError::new(0, format!("{label} overflows f32")));
    }
    Ok(canon_f32(narrowed))
}

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, CanonicalError> {
    let field = value
        .get(key)
        .ok_or_else(|| CanonicalError::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

fn read_opt<T: Canonical>(value: &Value, key: &str) -> Result<Option<T>, CanonicalError> {
    let field = value
        .get(key)
        .ok_or_else(|| CanonicalError::new(0, format!("missing field `{key}`")))?;
    if matches!(field, Value::Null) {
        Ok(None)
    } else {
        Ok(Some(T::from_value(field)?))
    }
}

fn opt_to_value<T: Canonical>(opt: &Option<T>) -> Value {
    match opt {
        Some(v) => v.to_value(),
        None => Value::Null,
    }
}

/// One `[[protocol]]` row from `FMT-ELICIT-1` (`registries/elicitation_protocols.toml`,
/// `B3D-WP-05a-75`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElicitationProtocol {
    pub id: RuleId,
    pub method: String,
    pub min_experts: u8,
    pub quantiles: Vec<String>,
}

impl ElicitationProtocol {
    /// Validate `B3D-WP-05a-75` invariants (`method == "individual-interval-hull"`,
    /// `min_experts >= 1`, `quantiles == ["0.05", "0.95"]`).
    #[allow(clippy::result_large_err)]
    pub fn validate(&self) -> Result<(), Refusal> {
        RuleId::new(self.id.as_str()).map_err(|_| ref_218("growth.cards.elicit.protocol_id"))?;
        if self.method != M0_ELICIT_METHOD {
            return Err(ref_218("growth.cards.elicit.unknown_method"));
        }
        if self.min_experts == 0 {
            return Err(ref_218("growth.cards.elicit.zero_min_experts"));
        }
        if self.quantiles.len() != 2 || self.quantiles[0] != "0.05" || self.quantiles[1] != "0.95" {
            return Err(ref_218("growth.cards.elicit.invalid_quantiles"));
        }
        Ok(())
    }

    /// Encode this protocol row to canonical P-8 JSON bytes.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        self.validate()?;
        canonical::encode(&self.to_value())
            .map_err(|_| ref_218("growth.cards.elicit.protocol_encode"))
    }

    /// Domain-separated `derive_key("FMT-ELICIT-1")` digest over this row's canonical P-8 bytes
    /// (`B3D-WP-05a-75`).
    #[allow(clippy::result_large_err)]
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        let bytes = self.to_p8_bytes()?;
        Ok(Digest32::derive(FMT_ELICIT_1_DOMAIN, &bytes))
    }
}

impl Canonical for ElicitationProtocol {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("method", self.method.to_value()),
            ("min_experts", self.min_experts.to_value()),
            ("quantiles", self.quantiles.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["id", "method", "min_experts", "quantiles"])?;
        let row = Self {
            id: read_field(value, "id")?,
            method: read_field(value, "method")?,
            min_experts: read_field(value, "min_experts")?,
            quantiles: read_field(value, "quantiles")?,
        };
        row.validate()
            .map_err(|_| CanonicalError::new(0, "invalid ElicitationProtocol"))?;
        Ok(row)
    }
}

/// Strictly decode `FMT-ELICIT-1` (`registries/elicitation_protocols.toml`) using the §30.6 TOML
/// subset (`fforest-core::registry`).
///
/// Refuses `FFOREST-REF-527` on excluded TOML forms and `FFOREST-REF-218` on unknown keys,
/// duplicate `id`s, unknown `method`, or invalid `min_experts`/`quantiles`.
#[allow(clippy::result_large_err)]
pub fn decode_protocols_toml(bytes: &[u8]) -> Result<Vec<ElicitationProtocol>, Refusal> {
    let doc = registry::parse(ELICITATION_PROTOCOLS_PATH, bytes)
        .map_err(|_| ref_527("growth.cards.elicit.registry_toml_subset"))?;

    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();

    for (key, val) in &doc.root.entries {
        if key != "protocol" {
            return Err(ref_218("growth.cards.elicit.unknown_root_key"));
        }
        let TomlValue::Array(items) = val else {
            return Err(ref_218("growth.cards.elicit.protocol_not_array"));
        };
        for item in items {
            let TomlValue::Table(t) = item else {
                return Err(ref_218("growth.cards.elicit.protocol_not_table"));
            };
            for (k, _) in &t.entries {
                if !PROTOCOL_ALLOWED_KEYS.contains(&k.as_str()) {
                    return Err(ref_218("growth.cards.elicit.unknown_field"));
                }
            }
            let Some(TomlValue::Str(id_raw)) = t.get("id") else {
                return Err(ref_218("growth.cards.elicit.missing_id"));
            };
            let id = RuleId::new(id_raw.as_str())
                .map_err(|_| ref_218("growth.cards.elicit.invalid_id"))?;
            if !seen.insert(id.clone()) {
                return Err(ref_218("growth.cards.elicit.duplicate_id"));
            }
            let Some(TomlValue::Str(method)) = t.get("method") else {
                return Err(ref_218("growth.cards.elicit.missing_method"));
            };
            let Some(TomlValue::Int(min_raw)) = t.get("min_experts") else {
                return Err(ref_218("growth.cards.elicit.missing_min_experts"));
            };
            let min_experts = u8::try_from(*min_raw)
                .map_err(|_| ref_218("growth.cards.elicit.min_experts_range"))?;
            let Some(TomlValue::Array(q_items)) = t.get("quantiles") else {
                return Err(ref_218("growth.cards.elicit.missing_quantiles"));
            };
            let mut quantiles = Vec::with_capacity(q_items.len());
            for q in q_items {
                let TomlValue::Str(qs) = q else {
                    return Err(ref_218("growth.cards.elicit.quantile_not_str"));
                };
                quantiles.push(qs.clone());
            }
            let row = ElicitationProtocol {
                id,
                method: method.clone(),
                min_experts,
                quantiles,
            };
            row.validate()?;
            rows.push(row);
        }
    }

    if rows.is_empty() {
        return Err(ref_218("growth.cards.elicit.empty_registry"));
    }
    Ok(rows)
}

/// Encode decoded `FMT-ELICIT-1` protocol rows to canonical P-8 JSON array bytes.
#[allow(clippy::result_large_err)]
pub fn encode_protocols_canonical(rows: &[ElicitationProtocol]) -> Result<Vec<u8>, Refusal> {
    for row in rows {
        row.validate()?;
    }
    canonical::encode(&rows.to_vec().to_value())
        .map_err(|_| ref_218("growth.cards.elicit.protocols_encode"))
}

/// K0 card lineage tag separating `Assumed`, quarantined agent `Assertion`, human `Elicited`, and
/// `TrialPublished` response cards without importing K1 `families` (`ADR-REG-04`, `BD-171`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CardLineage {
    Assumed,
    Assertion,
    Elicited { protocol: RuleId },
    TrialPublished { source: SourceRef },
}

impl Canonical for CardLineage {
    fn to_value(&self) -> Value {
        match self {
            Self::Assumed => unit_variant("Assumed"),
            Self::Assertion => unit_variant("Assertion"),
            Self::Elicited { protocol } => {
                variant("Elicited", obj([("protocol", protocol.to_value())]))
            }
            Self::TrialPublished { source } => {
                variant("TrialPublished", obj([("source", source.to_value())]))
            }
        }
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        if let Some(s) = value.as_str() {
            return match s {
                "Assumed" => Ok(Self::Assumed),
                "Assertion" => Ok(Self::Assertion),
                _ => Err(CanonicalError::new(0, "unknown CardLineage variant")),
            };
        }
        let fields = value
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonicalError::new(0, "invalid CardLineage variant"))?;
        match fields[0].0.as_str() {
            "Elicited" => {
                require_fields(&fields[0].1, &["protocol"])?;
                Ok(Self::Elicited {
                    protocol: read_field(&fields[0].1, "protocol")?,
                })
            }
            "TrialPublished" => {
                require_fields(&fields[0].1, &["source"])?;
                Ok(Self::TrialPublished {
                    source: read_field(&fields[0].1, "source")?,
                })
            }
            _ => Err(CanonicalError::new(0, "unknown CardLineage variant")),
        }
    }
}

/// Enforce lineage / evidence separation (`ADR-REG-04`, `FFOREST-REF-709`, `BD-171`):
/// - FVS output offered as a card source outside testpit refuses `FFOREST-REF-709`;
/// - sourced (`TrialPublished`) cards never carry `EvidenceClass::Elicited`;
/// - `Elicited` cards never carry `TrialPublished` lineage;
/// - `Assumed` and `Assertion` cards match their evidence classes.
#[allow(clippy::result_large_err)]
pub fn validate_card_lineage(
    evidence: &EvidenceClass,
    lineage: &CardLineage,
    fvs_origin: bool,
) -> Result<(), Refusal> {
    if fvs_origin {
        return Err(ref_709("growth.cards.response.fvs_output_as_card_source"));
    }
    match lineage {
        CardLineage::Assumed => {
            if *evidence != EvidenceClass::Assumed {
                return Err(ref_218("growth.cards.lineage.assumed_class_mismatch"));
            }
        }
        CardLineage::Assertion => {
            if *evidence != EvidenceClass::Assertion {
                return Err(ref_218("growth.cards.lineage.assertion_class_mismatch"));
            }
        }
        CardLineage::Elicited { .. } => {
            if *evidence != EvidenceClass::Elicited {
                return Err(ref_218("growth.cards.lineage.elicited_class_mismatch"));
            }
        }
        CardLineage::TrialPublished { .. } => {
            if matches!(
                evidence,
                EvidenceClass::Elicited | EvidenceClass::Assumed | EvidenceClass::Assertion
            ) {
                return Err(ref_218("growth.cards.lineage.trial_class_not_sourced"));
            }
        }
    }
    Ok(())
}

/// Human-only expert elicitation record upgrading an `Assumed` response card to `Elicited`
/// (§15.4, `FMT-ELICIT-1`, `BD-171`, `B3D-WP-05a-73`, `B3D-WP-05a-75`).
///
/// Every principal (`elicitor` and every interval expert) must be `Principal::Human`; any
/// `Principal::Agent` refuses `FFOREST-REF-143` and leaves the draft a quarantined `Assertion`.
#[derive(Clone, Debug, PartialEq)]
pub struct ElicitationRecord {
    pub protocol: RuleId,
    pub elicitor: Principal,
    pub at: ForestTime,
    pub treatment: TreatmentKind,
    pub age_y: u16,
    pub dose: Option<QtyValue>,
    pub intervals: Vec<(Principal, f32, f32)>,
}

impl ElicitationRecord {
    /// Encode this record to canonical P-8 JSON bytes.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| ref_218("growth.cards.elicit.record_encode"))
    }

    /// Decode an [`ElicitationRecord`] from canonical P-8 JSON bytes (`FFOREST-REF-218`).
    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|_| ref_218("growth.cards.elicit.record_decode"))
    }

    /// Domain-separated `derive_key("FMT-ELICIT-1/record")` digest (`B3D-WP-05a-75`), distinct
    /// from the protocol-row `FMT-ELICIT-1` digest.
    #[allow(clippy::result_large_err)]
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        let bytes = self.to_p8_bytes()?;
        Ok(Digest32::derive(FMT_ELICIT_1_RECORD_DOMAIN, &bytes))
    }
}

impl Canonical for ElicitationRecord {
    fn to_value(&self) -> Value {
        let intervals = Value::Array(
            self.intervals
                .iter()
                .map(|(p, lo, hi)| Value::Array(vec![p.to_value(), f32_to_value(*lo), f32_to_value(*hi)]))
                .collect(),
        );
        obj([
            ("age_y", self.age_y.to_value()),
            ("at", self.at.to_value()),
            ("dose", opt_to_value(&self.dose)),
            ("elicitor", self.elicitor.to_value()),
            ("intervals", intervals),
            ("protocol", self.protocol.to_value()),
            ("treatment", self.treatment.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "age_y",
                "at",
                "dose",
                "elicitor",
                "intervals",
                "protocol",
                "treatment",
            ],
        )?;
        let raw_intervals = value
            .get("intervals")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "intervals must be array"))?;
        let mut intervals = Vec::with_capacity(raw_intervals.len());
        for entry in raw_intervals {
            let triple = entry
                .as_array()
                .filter(|t| t.len() == 3)
                .ok_or_else(|| CanonicalError::new(0, "interval must be [Principal, lo, hi]"))?;
            intervals.push((
                Principal::from_value(&triple[0])?,
                f32_from_value(&triple[1], "ElicitationRecord.interval.lo")?,
                f32_from_value(&triple[2], "ElicitationRecord.interval.hi")?,
            ));
        }
        Ok(Self {
            protocol: read_field(value, "protocol")?,
            elicitor: read_field(value, "elicitor")?,
            at: read_field(value, "at")?,
            treatment: read_field(value, "treatment")?,
            age_y: read_field(value, "age_y")?,
            dose: read_opt(value, "dose")?,
            intervals,
        })
    }
}

/// Result of a lawful human-only elicitation upgrade (`BD-171`).
#[derive(Clone, Debug, PartialEq)]
pub struct UpgradedResponseCard {
    pub card: ResponseCard,
    pub lineage: CardLineage,
    pub record_digest: Digest32,
}

fn require_human_person(principal: &Principal, locator: &str) -> Result<PersonId, Refusal> {
    match principal {
        Principal::Human { person, .. } => Ok(person.clone()),
        _ => Err(ref_143(locator)),
    }
}

/// Upgrade an `Assumed` [`ResponseCard`] to `EvidenceClass::Elicited` via a human
/// [`ElicitationRecord`] and registered [`ElicitationProtocol`] (`ADR-REG-04`, `B3D-WP-05a-75`).
///
/// Refuses:
/// - `FFOREST-REF-143` (exit 3) if `record.elicitor` or any expert in `record.intervals` is not
///   `Principal::Human` (including any `Principal::Agent`);
/// - `FFOREST-REF-109` (exit 3) if `record.dose` mismatches `card.dose` in unit or presence;
/// - `FFOREST-REF-218` (exit 8) if the protocol is unregistered, `intervals.len() < min_experts`,
///   any expert `PersonId` is duplicated, the elicitor appears as an expert, `treatment` or dose
///   magnitude mismatches, or any interval is non-finite or inverted (`lo > hi`).
#[allow(clippy::result_large_err)]
pub fn upgrade_card(
    card: &ResponseCard,
    record: &ElicitationRecord,
    protocols: &[ElicitationProtocol],
) -> Result<UpgradedResponseCard, Refusal> {
    card.validate()?;

    // 1. Human-only principal enforcement first (so any Agent record always refuses 143).
    let elicitor_person =
        require_human_person(&record.elicitor, "growth.cards.elicit.non_human_elicitor")?;
    let mut expert_persons = BTreeSet::new();
    for (principal, _, _) in &record.intervals {
        let _ = require_human_person(principal, "growth.cards.elicit.non_human_expert")?;
    }

    // 2. Registered protocol check.
    let Some(protocol) = protocols.iter().find(|p| p.id == record.protocol) else {
        return Err(ref_218("growth.cards.elicit.unregistered_protocol"));
    };
    protocol.validate()?;

    // 3. Treatment and dose match (B3D-WP-05a-03: unit mismatch -> 109; None matches only None).
    if record.treatment != card.treatment {
        return Err(ref_218("growth.cards.elicit.treatment_mismatch"));
    }
    match (&card.dose, &record.dose) {
        (None, None) => {}
        (Some(card_dose), Some(rec_dose)) => {
            card.check_dose(rec_dose)?;
            if rec_dose.v != card_dose.v {
                return Err(ref_218("growth.cards.elicit.dose_value_mismatch"));
            }
        }
        (Some(_), None) | (None, Some(_)) => {
            return Err(ref_109("growth.cards.elicit.dose_presence_mismatch"));
        }
    }

    // 4. Distinct Human experts, elicitor excluded, >= min_experts, valid finite intervals.
    let mut min_lo = f64::INFINITY;
    let mut max_hi = f64::NEG_INFINITY;
    for (principal, lo, hi) in &record.intervals {
        let person = require_human_person(principal, "growth.cards.elicit.non_human_expert")?;
        if person == elicitor_person {
            return Err(ref_218("growth.cards.elicit.elicitor_is_expert"));
        }
        if !expert_persons.insert(person) {
            return Err(ref_218("growth.cards.elicit.duplicate_expert_person"));
        }
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            return Err(ref_218("growth.cards.elicit.invalid_interval"));
        }
        min_lo = min_lo.min(f64::from(*lo));
        max_hi = max_hi.max(f64::from(*hi));
    }
    if expert_persons.len() < usize::from(protocol.min_experts) {
        return Err(ref_218("growth.cards.elicit.below_min_experts"));
    }

    let hull = Interval::new(min_lo, max_hi)
        .map_err(|_| ref_218("growth.cards.elicit.hull_invalid"))?;
    let mut upgraded = card.clone();
    upgraded.band = hull;
    upgraded.evidence = EvidenceClass::Elicited;
    upgraded.validate()?;

    let lineage = CardLineage::Elicited {
        protocol: record.protocol.clone(),
    };
    validate_card_lineage(&upgraded.evidence, &lineage, false)?;
    let record_digest = record.digest()?;

    Ok(UpgradedResponseCard {
        card: upgraded,
        lineage,
        record_digest,
    })
}

/// Attempt a human elicitation upgrade; if rejected because a `Principal::Agent` authored or
/// participated in the record (`FFOREST-REF-143`), quarantine the draft card explicitly as
/// `EvidenceClass::Assertion` / `CardLineage::Assertion` so its evidence class never rises
/// (§28.12, `ADR-REG-04`, `BD-171`).
pub fn attempt_upgrade_or_quarantine(
    draft: &ResponseCard,
    record: &ElicitationRecord,
    protocols: &[ElicitationProtocol],
) -> (ResponseCard, CardLineage, Result<Digest32, Refusal>) {
    match upgrade_card(draft, record, protocols) {
        Ok(up) => (up.card, up.lineage, Ok(up.record_digest)),
        Err(err) => {
            let mut quarantined = draft.clone();
            quarantined.evidence = EvidenceClass::Assertion;
            (quarantined, CardLineage::Assertion, Err(err))
        }
    }
}

/// One growth-maintainer-supplied treatment row for `BET-REG-1` (`B3D-WP-05a-79`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BetReg1SourceRow {
    pub treatment: TreatmentKind,
    pub source: Option<SourceRef>,
    pub mirror_digest: Option<Digest32>,
    pub citable_public: bool,
    pub quantitative_with_se_or_interval: bool,
    pub validity_box_stated: bool,
    pub held_out_usfs_rda_loblolly: bool,
}

impl BetReg1SourceRow {
    /// A source counts toward `BET-REG-1` iff it has a source ref, Week-1 mirror digest, and is
    /// citable, public, quantitative with an interval or SE, and box-stated (`B3D-WP-05a-79`).
    pub const fn counts(&self) -> bool {
        self.source.is_some()
            && self.mirror_digest.is_some()
            && self.citable_public
            && self.quantitative_with_se_or_interval
            && self.validity_box_stated
    }
}

impl Canonical for BetReg1SourceRow {
    fn to_value(&self) -> Value {
        obj([
            ("citable_public", self.citable_public.to_value()),
            (
                "held_out_usfs_rda_loblolly",
                self.held_out_usfs_rda_loblolly.to_value(),
            ),
            ("mirror_digest", opt_to_value(&self.mirror_digest)),
            (
                "quantitative_with_se_or_interval",
                self.quantitative_with_se_or_interval.to_value(),
            ),
            ("source", opt_to_value(&self.source)),
            ("treatment", self.treatment.to_value()),
            ("validity_box_stated", self.validity_box_stated.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "citable_public",
                "held_out_usfs_rda_loblolly",
                "mirror_digest",
                "quantitative_with_se_or_interval",
                "source",
                "treatment",
                "validity_box_stated",
            ],
        )?;
        Ok(Self {
            treatment: read_field(value, "treatment")?,
            source: read_opt(value, "source")?,
            mirror_digest: read_opt(value, "mirror_digest")?,
            citable_public: read_field(value, "citable_public")?,
            quantitative_with_se_or_interval: read_field(
                value,
                "quantitative_with_se_or_interval",
            )?,
            validity_box_stated: read_field(value, "validity_box_stated")?,
            held_out_usfs_rda_loblolly: read_field(value, "held_out_usfs_rda_loblolly")?,
        })
    }
}

/// Verdict of the `BET-REG-1` source check (§15.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetReg1Status {
    Pass,
    Fail,
}

impl BetReg1Status {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
        }
    }
}

impl Canonical for BetReg1Status {
    fn to_value(&self) -> Value {
        unit_variant(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        match value.as_str() {
            Some("pass") => Ok(Self::Pass),
            Some("fail") => Ok(Self::Fail),
            _ => Err(CanonicalError::new(0, "unknown BetReg1Status")),
        }
    }
}

/// Per-treatment summary inside a `BET-REG-1` decision-log entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BetReg1TreatmentRecord {
    pub treatment: TreatmentKind,
    pub counted: bool,
    pub source: Option<SourceRef>,
    pub mirror_digest: Option<Digest32>,
    pub validity_box_stated: bool,
    pub held_out_intensive_trial: bool,
    pub stays_under_adr_reg_04: bool,
}

impl Canonical for BetReg1TreatmentRecord {
    fn to_value(&self) -> Value {
        obj([
            ("counted", self.counted.to_value()),
            (
                "held_out_intensive_trial",
                self.held_out_intensive_trial.to_value(),
            ),
            ("mirror_digest", opt_to_value(&self.mirror_digest)),
            ("source", opt_to_value(&self.source)),
            (
                "stays_under_adr_reg_04",
                self.stays_under_adr_reg_04.to_value(),
            ),
            ("treatment", self.treatment.to_value()),
            ("validity_box_stated", self.validity_box_stated.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "counted",
                "held_out_intensive_trial",
                "mirror_digest",
                "source",
                "stays_under_adr_reg_04",
                "treatment",
                "validity_box_stated",
            ],
        )?;
        Ok(Self {
            treatment: read_field(value, "treatment")?,
            counted: read_field(value, "counted")?,
            source: read_opt(value, "source")?,
            mirror_digest: read_opt(value, "mirror_digest")?,
            validity_box_stated: read_field(value, "validity_box_stated")?,
            held_out_intensive_trial: read_field(value, "held_out_intensive_trial")?,
            stays_under_adr_reg_04: read_field(value, "stays_under_adr_reg_04")?,
        })
    }
}

/// Outcome payload of a `BET-REG-1` decision-log entry (no `FMT-GATEREC-1` disposition per
/// `B3D-WP-05a-118`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BetReg1Outcome {
    pub status: BetReg1Status,
    pub sourced_count: u8,
    pub held_out_rda_count: u8,
    pub treatments: Vec<BetReg1TreatmentRecord>,
    pub adr_reg_04_treatments: Vec<TreatmentKind>,
}

impl Canonical for BetReg1Outcome {
    fn to_value(&self) -> Value {
        obj([
            ("adr_reg_04_treatments", self.adr_reg_04_treatments.to_value()),
            ("held_out_rda_count", self.held_out_rda_count.to_value()),
            ("sourced_count", self.sourced_count.to_value()),
            ("status", self.status.to_value()),
            ("treatments", self.treatments.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "adr_reg_04_treatments",
                "held_out_rda_count",
                "sourced_count",
                "status",
                "treatments",
            ],
        )?;
        Ok(Self {
            status: read_field(value, "status")?,
            sourced_count: read_field(value, "sourced_count")?,
            held_out_rda_count: read_field(value, "held_out_rda_count")?,
            treatments: read_field(value, "treatments")?,
            adr_reg_04_treatments: read_field(value, "adr_reg_04_treatments")?,
        })
    }
}

/// Canonical P-8 `B3D-WP-04-17` / `B3D-WP-05a-118` decision-log entry for `BET-REG-1`.
///
/// Exact fields: `id`, `date`, `bead`, `subject`, `inputs` (sorted digests), `outcome`, `author`,
/// `supersedes`. Files no `FMT-GATEREC-1` disposition (`B3D-WP-05a-118`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BetReg1DecisionEntry {
    pub id: String,
    pub date: String,
    pub bead: String,
    pub subject: String,
    pub inputs: Vec<Digest32>,
    pub outcome: BetReg1Outcome,
    pub author: Principal,
    pub supersedes: Option<String>,
}

impl BetReg1DecisionEntry {
    /// Encode this decision entry to canonical P-8 JSON bytes.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| ref_218("growth.cards.bet_reg_1.entry_encode"))
    }

    /// Decode a [`BetReg1DecisionEntry`] from canonical P-8 JSON bytes.
    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|_| ref_218("growth.cards.bet_reg_1.entry_decode"))
    }

    /// Domain-separated BLAKE3 digest of this decision entry's P-8 bytes.
    #[allow(clippy::result_large_err)]
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        let bytes = self.to_p8_bytes()?;
        Ok(Digest32::derive(BET_REG_1_ENTRY_DOMAIN, &bytes))
    }
}

impl Canonical for BetReg1DecisionEntry {
    fn to_value(&self) -> Value {
        obj([
            ("author", self.author.to_value()),
            ("bead", self.bead.to_value()),
            ("date", self.date.to_value()),
            ("id", self.id.to_value()),
            ("inputs", self.inputs.to_value()),
            ("outcome", self.outcome.to_value()),
            ("subject", self.subject.to_value()),
            ("supersedes", opt_to_value(&self.supersedes)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "author",
                "bead",
                "date",
                "id",
                "inputs",
                "outcome",
                "subject",
                "supersedes",
            ],
        )?;
        Ok(Self {
            id: read_field(value, "id")?,
            date: read_field(value, "date")?,
            bead: read_field(value, "bead")?,
            subject: read_field(value, "subject")?,
            inputs: read_field(value, "inputs")?,
            outcome: read_field(value, "outcome")?,
            author: read_field(value, "author")?,
            supersedes: read_opt(value, "supersedes")?,
        })
    }
}

fn is_iso_date(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    parts.len() == 3
        && parts[0].len() == 4
        && parts[1].len() == 2
        && parts[2].len() == 2
        && parts
            .iter()
            .all(|p| p.bytes().all(|b| b.is_ascii_digit()))
}

/// Evaluate a growth-maintainer-supplied `BET-REG-1` source table and produce its canonical P-8
/// `B3D-WP-04-17` decision-log entry (`B3D-WP-05a-79`, `B3D-WP-05a-118`).
///
/// Pass condition (§15.8): at least 3 of FS-1's 5 treatments have a qualifying source (citable,
/// public, quantitative with interval/SE, validity box stated, mirror digest present) AND at least
/// 2 qualifying rows are held out as USFS RDA long-term loblolly Intensive-Trial datasets.
#[allow(clippy::result_large_err)]
pub fn evaluate_bet_reg_1(
    id: impl Into<String>,
    date: impl Into<String>,
    author: Principal,
    supersedes: Option<String>,
    rows: &[BetReg1SourceRow],
) -> Result<BetReg1DecisionEntry, Refusal> {
    let id = id.into();
    let date = date.into();
    if id.is_empty() || !is_iso_date(&date) {
        return Err(ref_218("growth.cards.bet_reg_1.invalid_header"));
    }

    let mut by_treatment: BTreeMap<TreatmentKind, &BetReg1SourceRow> = BTreeMap::new();
    for row in rows {
        if !FS1_TREATMENTS.contains(&row.treatment) {
            return Err(ref_218("growth.cards.bet_reg_1.non_fs1_treatment"));
        }
        if by_treatment.insert(row.treatment, row).is_some() {
            return Err(ref_218("growth.cards.bet_reg_1.duplicate_treatment"));
        }
    }
    if by_treatment.len() != FS1_TREATMENTS.len() {
        return Err(ref_218("growth.cards.bet_reg_1.incomplete_fs1_table"));
    }

    let mut input_digests: BTreeSet<Digest32> = BTreeSet::new();
    let mut treatments = Vec::with_capacity(FS1_TREATMENTS.len());
    let mut adr_reg_04_treatments = Vec::new();
    let mut sourced_count: u8 = 0;
    let mut held_out_rda_count: u8 = 0;

    for t in FS1_TREATMENTS {
        let row = by_treatment[&t];
        if let Some(d) = row.mirror_digest {
            input_digests.insert(d);
        }
        let counted = row.counts();
        if counted {
            sourced_count += 1;
            if row.held_out_usfs_rda_loblolly {
                held_out_rda_count += 1;
            }
        } else {
            adr_reg_04_treatments.push(t);
        }
        treatments.push(BetReg1TreatmentRecord {
            treatment: t,
            counted,
            source: row.source,
            mirror_digest: row.mirror_digest,
            validity_box_stated: row.validity_box_stated,
            held_out_intensive_trial: counted && row.held_out_usfs_rda_loblolly,
            stays_under_adr_reg_04: !counted,
        });
    }

    let status = if sourced_count >= 3 && held_out_rda_count >= 2 {
        BetReg1Status::Pass
    } else {
        BetReg1Status::Fail
    };

    Ok(BetReg1DecisionEntry {
        id,
        date,
        bead: "BD-171".to_owned(),
        subject: "BET-REG-1".to_owned(),
        inputs: input_digests.into_iter().collect(),
        outcome: BetReg1Outcome {
            status,
            sourced_count,
            held_out_rda_count,
            treatments,
            adr_reg_04_treatments,
        },
        author,
        supersedes,
    })
}
