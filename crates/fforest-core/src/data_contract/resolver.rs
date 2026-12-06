//! §33.4 resolver source specification, outcome vintage rules, product records, and
//! G-DATA-OBS observation admission (`OutcomeVintageRule`, `Cadence`, `ResolverSourceSpec`,
//! `EvidenceMethod`, `NativeSupport`, `ProductRecord`, `OutcomeProductRecord`,
//! `admits_measured`, `admits_measured_product`, `admits_measured_outcome`;
//! BD-090 / BD-096 / BD-108 / BD-281).
//!
//! Pure S0 data-contract types and canonical P-8 codecs: no I/O, no ledger access,
//! and no placeholder resolver rows.

use std::collections::BTreeSet;

use crate::canonical::{Canonical, Error, Value, obj, require_fields, variant};
use crate::ids::{Digest32, EvalId};
use crate::refusal::{REF_218, REF_256, REF_527, Refusal};
use crate::registry::{self, Value as TomlValue};
use crate::units::MeasurandId;

use super::licence_check::locator_segment;

fn trimmed_nonempty(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn ref218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("owned refusal 218")
}

/// §33.4 outcome vintage rule frozen into each `ForecastRecord` at registration.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OutcomeVintageRule {
    /// Default for all M0–M4 lanes: resolves on the earliest independently evidenced
    /// hashed first-publication snapshot (ADR-FCST-03, C056, C100).
    FirstPublicationHashed,
    /// Only on a `resolvers.toml` row citing a publisher revision policy: resolves on the
    /// latest revision whose `published.hi <= First.published.lo + lag_days * 86_400_000_000`.
    FinalRevisionAtHorizon { lag_days: u32 },
}

impl Canonical for OutcomeVintageRule {
    fn to_value(&self) -> Value {
        match *self {
            Self::FirstPublicationHashed => Value::str("FirstPublicationHashed"),
            Self::FinalRevisionAtHorizon { lag_days } => variant(
                "FinalRevisionAtHorizon",
                obj([("lag_days", lag_days.to_value())]),
            ),
        }
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("FirstPublicationHashed") {
            return Ok(Self::FirstPublicationHashed);
        }
        let fields = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "invalid OutcomeVintageRule"))?;
        let (tag, payload) = &fields[0];
        match tag.as_str() {
            "FinalRevisionAtHorizon" => {
                require_fields(payload, &["lag_days"])?;
                let lag_days = u32::from_value(payload.get("lag_days").expect("checked"))?;
                Ok(Self::FinalRevisionAtHorizon { lag_days })
            }
            _ => Err(Error::new(0, "unknown OutcomeVintageRule variant")),
        }
    }
}

/// §33.4 resolver release cadence.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Cadence {
    Monthly,
    Bimonthly,
    Quarterly,
    Annual,
}

impl Cadence {
    /// Number of release periods per civil year (used by seasonal-naive carry rules).
    pub const fn periods_per_year(self) -> usize {
        match self {
            Self::Monthly => 12,
            Self::Bimonthly => 6,
            Self::Quarterly => 4,
            Self::Annual => 1,
        }
    }
}

impl Canonical for Cadence {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Monthly => "Monthly",
            Self::Bimonthly => "Bimonthly",
            Self::Quarterly => "Quarterly",
            Self::Annual => "Annual",
        })
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("Monthly") => Ok(Self::Monthly),
            Some("Bimonthly") => Ok(Self::Bimonthly),
            Some("Quarterly") => Ok(Self::Quarterly),
            Some("Annual") => Ok(Self::Annual),
            _ => Err(Error::new(0, "unknown Cadence variant")),
        }
    }
}

/// §33.4 data-side resolver specification (one row of `registries/resolvers.toml`,
/// including `source_key` per B3D-WP-03-46 and B3D-WP-13-08).
#[derive(Clone, Debug, PartialEq)]
pub struct ResolverSourceSpec {
    /// Unversioned `registries/sources.toml` source key (matches `Question.source`).
    pub source_key: String,
    /// Resolver stream id (matches `ForecastRecord.resolver`, e.g. `"tx.ttpt.pine_saw"`).
    pub stream_id: String,
    /// Per-domain reporting key; cross-domain pooling is banned.
    pub region_domain: String,
    /// Cluster unit (e.g. `"release_epoch"`, `"county_panel"`, `"business_area_quarter"`).
    pub cluster_unit: String,
    /// Explicit quantity basis label (e.g. `"USD/green_short_ton"`).
    pub unit_basis: String,
    /// Bound outcome vintage rule (`FirstPublicationHashed` default).
    pub outcome_vintage_rule: OutcomeVintageRule,
    /// Verified `[min, max]` publication lag window in days (`expected_available` scheduling only;
    /// never written to any `available` field, B3D-WP-08-64).
    pub expected_lag_days: (u32, u32),
    /// Release cadence.
    pub cadence: Cadence,
    /// Optional intracluster correlation range prior `[lo, hi]` in `[0, 1]`, `ASSUMED` until measured.
    pub prior_rho: Option<(f64, f64)>,
}

impl ResolverSourceSpec {
    /// Validate structural invariants (non-empty keys, ordered lag window, finite ordered `prior_rho` in `[0, 1]`).
    /// Refuses `FFOREST-REF-218` (exit 8) on any violation (§33.4, B3D-WP-03-20).
    pub fn validate(&self) -> Result<(), Refusal> {
        for (field, value) in [
            ("source_key", &self.source_key),
            ("stream_id", &self.stream_id),
            ("region_domain", &self.region_domain),
            ("cluster_unit", &self.cluster_unit),
            ("unit_basis", &self.unit_basis),
        ] {
            if !trimmed_nonempty(value) {
                return Err(ref218(&format!("data_contract.resolver_spec.{field}")));
            }
        }
        if self.expected_lag_days.0 > self.expected_lag_days.1 {
            return Err(ref218("data_contract.resolver_spec.expected_lag_days"));
        }
        if let Some((lo, hi)) = self.prior_rho
            && (!lo.is_finite() || !hi.is_finite() || lo < 0.0 || hi > 1.0 || lo > hi)
        {
            return Err(ref218("data_contract.resolver_spec.prior_rho"));
        }
        Ok(())
    }
}

impl Canonical for ResolverSourceSpec {
    fn to_value(&self) -> Value {
        let prior_rho = match self.prior_rho {
            None => Value::Null,
            Some((lo, hi)) => Value::Array(vec![lo.to_value(), hi.to_value()]),
        };
        obj([
            ("cadence", self.cadence.to_value()),
            ("cluster_unit", self.cluster_unit.to_value()),
            (
                "expected_lag_days",
                Value::Array(vec![
                    self.expected_lag_days.0.to_value(),
                    self.expected_lag_days.1.to_value(),
                ]),
            ),
            ("outcome_vintage_rule", self.outcome_vintage_rule.to_value()),
            ("prior_rho", prior_rho),
            ("region_domain", self.region_domain.to_value()),
            ("source_key", self.source_key.to_value()),
            ("stream_id", self.stream_id.to_value()),
            ("unit_basis", self.unit_basis.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "cadence",
                "cluster_unit",
                "expected_lag_days",
                "outcome_vintage_rule",
                "prior_rho",
                "region_domain",
                "source_key",
                "stream_id",
                "unit_basis",
            ],
        )?;
        let lag_arr = value
            .get("expected_lag_days")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 2)
            .ok_or_else(|| Error::new(0, "expected_lag_days must be a 2-element array"))?;
        let expected_lag_days = (u32::from_value(&lag_arr[0])?, u32::from_value(&lag_arr[1])?);
        let prior_rho = match value.get("prior_rho").expect("checked") {
            Value::Null => None,
            Value::Array(pair) if pair.len() == 2 => {
                Some((f64::from_value(&pair[0])?, f64::from_value(&pair[1])?))
            }
            _ => return Err(Error::new(0, "prior_rho must be null or a 2-element array")),
        };
        let spec = Self {
            source_key: String::from_value(value.get("source_key").expect("checked"))?,
            stream_id: String::from_value(value.get("stream_id").expect("checked"))?,
            region_domain: String::from_value(value.get("region_domain").expect("checked"))?,
            cluster_unit: String::from_value(value.get("cluster_unit").expect("checked"))?,
            unit_basis: String::from_value(value.get("unit_basis").expect("checked"))?,
            outcome_vintage_rule: OutcomeVintageRule::from_value(
                value.get("outcome_vintage_rule").expect("checked"),
            )?,
            expected_lag_days,
            cadence: Cadence::from_value(value.get("cadence").expect("checked"))?,
            prior_rho,
        };
        spec.validate()
            .map_err(|_| Error::new(0, "invalid ResolverSourceSpec"))?;
        Ok(spec)
    }
}

/// §33.4 / G-DATA-OBS source evidence method classifying whether a product may supply
/// a `Measured` World observation (`FFOREST-REF-256 ModelPriorAsObservation`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EvidenceMethod {
    /// Direct physical measurement of the claimed measurand.
    DirectMeasurement,
    /// Direct sensor retrieval of the retrieved quantity itself.
    SensorRetrieval,
    /// Registered design-based population estimate (one pinned EVALID).
    DesignBasedEstimate,
    /// Model-based estimate (e.g. GEDI L4A/L4B, NSVB): never admitted as `Measured` (`256`).
    ModelBasedEstimate,
    /// Spatial imputation (e.g. TreeMap 30 m): never admitted as `Measured` (`256`).
    Imputation,
    /// Administrative report of the claimed measurand itself (e.g. reported price or receipt).
    AdministrativeReport,
    /// Simulation output (e.g. FSim, FVS): never admitted as `Measured` (`256`).
    Simulation,
}

impl Canonical for EvidenceMethod {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::DirectMeasurement => "DirectMeasurement",
            Self::SensorRetrieval => "SensorRetrieval",
            Self::DesignBasedEstimate => "DesignBasedEstimate",
            Self::ModelBasedEstimate => "ModelBasedEstimate",
            Self::Imputation => "Imputation",
            Self::AdministrativeReport => "AdministrativeReport",
            Self::Simulation => "Simulation",
        })
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("DirectMeasurement") => Ok(Self::DirectMeasurement),
            Some("SensorRetrieval") => Ok(Self::SensorRetrieval),
            Some("DesignBasedEstimate") => Ok(Self::DesignBasedEstimate),
            Some("ModelBasedEstimate") => Ok(Self::ModelBasedEstimate),
            Some("Imputation") => Ok(Self::Imputation),
            Some("AdministrativeReport") => Ok(Self::AdministrativeReport),
            Some("Simulation") => Ok(Self::Simulation),
            _ => Err(Error::new(0, "unknown EvidenceMethod variant")),
        }
    }
}

/// §33.4 native spatial support as published (FS-02; metres).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeSupport {
    pub cell_m: f64,
    pub positional_rmse_m: Option<f64>,
}

impl NativeSupport {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !self.cell_m.is_finite() || self.cell_m <= 0.0 {
            return Err(ref218("data_contract.native_support.cell_m"));
        }
        if let Some(rmse) = self.positional_rmse_m
            && (!rmse.is_finite() || rmse < 0.0)
        {
            return Err(ref218("data_contract.native_support.positional_rmse_m"));
        }
        Ok(())
    }
}

impl Canonical for NativeSupport {
    fn to_value(&self) -> Value {
        obj([
            ("cell_m", self.cell_m.to_value()),
            ("positional_rmse_m", self.positional_rmse_m.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["cell_m", "positional_rmse_m"])?;
        let out = Self {
            cell_m: f64::from_value(value.get("cell_m").expect("checked"))?,
            positional_rmse_m: Option::<f64>::from_value(
                value.get("positional_rmse_m").expect("checked"),
            )?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid NativeSupport"))?;
        Ok(out)
    }
}

/// §33.4 per-product metadata record in `DataSourceRecord` and `SourceRow` (ADR-DATA-06, BD-090).
#[derive(Clone, Debug, PartialEq)]
pub struct ProductRecord {
    pub product_id: String,
    pub fields: Vec<String>,
    pub method: EvidenceMethod,
    /// Instrument, retrieval or model error and covariance card CAS digest.
    pub error_model: Option<Digest32>,
    /// Calibration/training source ids; shared ids are one line of evidence (`273`).
    pub lineage: BTreeSet<String>,
    pub native: Option<NativeSupport>,
}

impl ProductRecord {
    pub fn validate(&self) -> Result<(), Refusal> {
        if !trimmed_nonempty(&self.product_id) {
            return Err(ref218("data_contract.product.product_id"));
        }
        if self.fields.iter().any(|f| !trimmed_nonempty(f)) {
            return Err(ref218("data_contract.product.fields"));
        }
        if self.lineage.iter().any(|id| !trimmed_nonempty(id)) {
            return Err(ref218("data_contract.product.lineage"));
        }
        if let Some(native) = &self.native {
            native.validate()?;
        }
        Ok(())
    }
}

impl Canonical for ProductRecord {
    fn to_value(&self) -> Value {
        obj([
            ("error_model", self.error_model.to_value()),
            ("fields", self.fields.to_value()),
            ("lineage", self.lineage.to_value()),
            ("method", self.method.to_value()),
            ("native", self.native.to_value()),
            ("product_id", self.product_id.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "error_model",
                "fields",
                "lineage",
                "method",
                "native",
                "product_id",
            ],
        )?;
        let out = Self {
            product_id: String::from_value(value.get("product_id").expect("checked"))?,
            fields: Vec::<String>::from_value(value.get("fields").expect("checked"))?,
            method: EvidenceMethod::from_value(value.get("method").expect("checked"))?,
            error_model: Option::<Digest32>::from_value(
                value.get("error_model").expect("checked"),
            )?,
            lineage: BTreeSet::<String>::from_value(value.get("lineage").expect("checked"))?,
            native: Option::<NativeSupport>::from_value(value.get("native").expect("checked"))?,
        };
        out.validate()
            .map_err(|_| Error::new(0, "invalid ProductRecord"))?;
        Ok(out)
    }
}

/// Forecast-resolution outcome row product descriptor checked by `admits_measured_outcome`
/// (`fforest-ledger::forecast_registry::resolve`, BD-281).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutcomeProductRecord {
    pub product_id: String,
    pub source_key: String,
    pub method: EvidenceMethod,
    pub measurand: MeasurandId,
    /// Required when `method == EvidenceMethod::DesignBasedEstimate`.
    pub evalid: Option<EvalId>,
}

impl Canonical for OutcomeProductRecord {
    fn to_value(&self) -> Value {
        obj([
            ("evalid", self.evalid.to_value()),
            ("measurand", self.measurand.to_value()),
            ("method", self.method.to_value()),
            ("product_id", self.product_id.to_value()),
            ("source_key", self.source_key.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["evalid", "measurand", "method", "product_id", "source_key"],
        )?;
        Ok(Self {
            product_id: String::from_value(value.get("product_id").expect("checked"))?,
            source_key: String::from_value(value.get("source_key").expect("checked"))?,
            method: EvidenceMethod::from_value(value.get("method").expect("checked"))?,
            measurand: MeasurandId::from_value(value.get("measurand").expect("checked"))?,
            evalid: Option::<EvalId>::from_value(value.get("evalid").expect("checked"))?,
        })
    }
}

/// G-DATA-OBS predicate (§33.4, §10.6, BD-096/BD-281): admits `Measured` World observations
/// solely for `DirectMeasurement`, `AdministrativeReport`, `DesignBasedEstimate`, or
/// `SensorRetrieval`; refuses `FFOREST-REF-256` (`ModelPriorAsObservation`, exit 3) otherwise.
pub fn admits_measured(method: EvidenceMethod) -> Result<(), Refusal> {
    match method {
        EvidenceMethod::DirectMeasurement
        | EvidenceMethod::AdministrativeReport
        | EvidenceMethod::DesignBasedEstimate
        | EvidenceMethod::SensorRetrieval => Ok(()),
        EvidenceMethod::ModelBasedEstimate => {
            Err(Refusal::at(REF_256, "data.obs.model_based_estimate").expect("owned refusal 256"))
        }
        EvidenceMethod::Imputation => {
            Err(Refusal::at(REF_256, "data.obs.imputation").expect("owned refusal 256"))
        }
        EvidenceMethod::Simulation => {
            Err(Refusal::at(REF_256, "data.obs.simulation").expect("owned refusal 256"))
        }
    }
}

/// G-DATA-OBS check over a §33.4 [`ProductRecord`].
pub fn admits_measured_product(product: &ProductRecord) -> Result<(), Refusal> {
    admits_measured(product.method)
}

/// G-DATA-OBS check over a forecast-outcome [`OutcomeProductRecord`]: calls [`admits_measured`]
/// and additionally requires a registered `evalid` when `method == EvidenceMethod::DesignBasedEstimate`.
pub fn admits_measured_outcome(product: &OutcomeProductRecord) -> Result<(), Refusal> {
    admits_measured(product.method)?;
    if product.method == EvidenceMethod::DesignBasedEstimate && product.evalid.is_none() {
        return Err(
            Refusal::at(REF_256, "data.obs.design_estimate_missing_evalid")
                .expect("owned refusal 256"),
        );
    }
    Ok(())
}

const RESOLVER_KEYS: &[&str] = &[
    "stream_id",
    "source_key",
    "region_domain",
    "cluster_unit",
    "unit_basis",
    "outcome_vintage_rule",
    "expected_lag_days",
    "cadence",
    "prior_rho",
];

fn ref218_row(file: &str, row: usize, key: &str) -> Refusal {
    Refusal::at(
        REF_218,
        format!(
            "resolvers.{}.row_{row}.{}",
            locator_segment(file),
            locator_segment(key)
        ),
    )
    .expect("owned refusal 218 with valid locator")
}

/// Decode `registries/resolvers.toml` (`FMT-RESOLVER-1`, §33.4, `BD-108`) over the §30.6
/// TOML subset, returning rows sorted ascending by `stream_id`.
///
/// - TOML outside the §30.6 subset refuses `FFOREST-REF-527` (exit 8).
/// - Any semantic/schema violation (unknown key/tag, duplicate `stream_id`, missing `source_key`
///   when `known_source_keys` is `Some`, inverted `expected_lag_days`, `prior_rho` outside `[0, 1]`
///   or inverted, or `FinalRevisionAtHorizon` at M0 per B3D-WP-03-46) refuses `FFOREST-REF-218`
///   (exit 8), naming `file`, `row_<idx>`, and `key` in `where_`.
/// - Pure S0 (no `std::fs`); computes no power, `n_req`, or forecast eligibility.
pub fn decode_resolvers_toml(
    file: &str,
    bytes: &[u8],
    known_source_keys: Option<&BTreeSet<String>>,
) -> Result<Vec<ResolverSourceSpec>, Refusal> {
    let doc = registry::parse(file, bytes).map_err(|e| {
        Refusal::at(
            REF_527,
            format!("resolvers.{}.line_{}", locator_segment(file), e.line),
        )
        .expect("owned refusal 527")
    })?;

    for (k, _) in &doc.root.entries {
        if k != "resolver" {
            return Err(ref218_row(file, 0, k));
        }
    }

    let Some(raw_rows) = doc.root.get("resolver") else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = raw_rows else {
        return Err(ref218_row(file, 0, "resolver"));
    };

    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());

    for (idx, item) in items.iter().enumerate() {
        let TomlValue::Table(t) = item else {
            return Err(ref218_row(file, idx, "resolver"));
        };
        for (k, _) in &t.entries {
            if !RESOLVER_KEYS.contains(&k.as_str()) {
                return Err(ref218_row(file, idx, k));
            }
        }
        let req_str = |key: &str| -> Result<String, Refusal> {
            match t.get(key) {
                Some(TomlValue::Str(s)) if trimmed_nonempty(s) => Ok(s.clone()),
                _ => Err(ref218_row(file, idx, key)),
            }
        };

        let stream_id = req_str("stream_id")?;
        if !seen.insert(stream_id.clone()) {
            return Err(ref218_row(file, idx, "stream_id"));
        }
        let source_key = req_str("source_key")?;
        if let Some(known) = known_source_keys
            && !known.contains(&source_key)
        {
            return Err(ref218_row(file, idx, "source_key"));
        }
        let region_domain = req_str("region_domain")?;
        let cluster_unit = req_str("cluster_unit")?;
        let unit_basis = req_str("unit_basis")?;

        let rule_s = req_str("outcome_vintage_rule")?;
        let outcome_vintage_rule = match rule_s.as_str() {
            "FirstPublicationHashed" => OutcomeVintageRule::FirstPublicationHashed,
            // B3D-WP-03-46: FinalRevisionAtHorizon is refused 218 until a plan edit pins its citation.
            _ => return Err(ref218_row(file, idx, "outcome_vintage_rule")),
        };

        let cadence_s = req_str("cadence")?;
        let cadence = match cadence_s.as_str() {
            "Monthly" => Cadence::Monthly,
            "Bimonthly" => Cadence::Bimonthly,
            "Quarterly" => Cadence::Quarterly,
            "Annual" => Cadence::Annual,
            _ => return Err(ref218_row(file, idx, "cadence")),
        };

        let expected_lag_days = match t.get("expected_lag_days") {
            Some(TomlValue::Array(pair)) if pair.len() == 2 => {
                let lo = match &pair[0] {
                    TomlValue::Int(n) => {
                        u32::try_from(*n).map_err(|_| ref218_row(file, idx, "expected_lag_days"))?
                    }
                    _ => return Err(ref218_row(file, idx, "expected_lag_days")),
                };
                let hi = match &pair[1] {
                    TomlValue::Int(n) => {
                        u32::try_from(*n).map_err(|_| ref218_row(file, idx, "expected_lag_days"))?
                    }
                    _ => return Err(ref218_row(file, idx, "expected_lag_days")),
                };
                if lo > hi {
                    return Err(ref218_row(file, idx, "expected_lag_days"));
                }
                (lo, hi)
            }
            _ => return Err(ref218_row(file, idx, "expected_lag_days")),
        };

        let prior_rho = match t.get("prior_rho") {
            None => None,
            Some(TomlValue::Array(pair)) if pair.len() == 2 => {
                let num = |v: &TomlValue| -> Result<f64, Refusal> {
                    match *v {
                        TomlValue::Float(f) => Ok(f),
                        TomlValue::Int(n) => Ok(n as f64),
                        _ => Err(ref218_row(file, idx, "prior_rho")),
                    }
                };
                let lo = num(&pair[0])?;
                let hi = num(&pair[1])?;
                if !lo.is_finite() || !hi.is_finite() || lo < 0.0 || hi > 1.0 || lo > hi {
                    return Err(ref218_row(file, idx, "prior_rho"));
                }
                Some((lo, hi))
            }
            _ => return Err(ref218_row(file, idx, "prior_rho")),
        };

        let spec = ResolverSourceSpec {
            source_key,
            stream_id,
            region_domain,
            cluster_unit,
            unit_basis,
            outcome_vintage_rule,
            expected_lag_days,
            cadence,
            prior_rho,
        };
        spec.validate()
            .map_err(|_| ref218_row(file, idx, "resolver"))?;
        out.push(spec);
    }

    out.sort_by(|a, b| a.stream_id.cmp(&b.stream_id));
    Ok(out)
}

/// Canonical §30.6 TOML encoding of `ResolverSourceSpec` rows sorted by `stream_id`.
/// Refuses `FFOREST-REF-218` on `FinalRevisionAtHorizon` or duplicate/invalid rows.
pub fn encode_resolvers_toml(rows: &[ResolverSourceSpec]) -> Result<String, Refusal> {
    let mut sorted = rows.to_vec();
    sorted.sort_by(|a, b| a.stream_id.cmp(&b.stream_id));
    let mut seen = BTreeSet::new();
    let mut tables = Vec::with_capacity(sorted.len());
    for (idx, r) in sorted.iter().enumerate() {
        r.validate()?;
        if !seen.insert(r.stream_id.as_str()) {
            return Err(ref218_row("resolvers.toml", idx, "stream_id"));
        }
        let rule = match r.outcome_vintage_rule {
            OutcomeVintageRule::FirstPublicationHashed => "FirstPublicationHashed",
            OutcomeVintageRule::FinalRevisionAtHorizon { .. } => {
                return Err(ref218_row("resolvers.toml", idx, "outcome_vintage_rule"));
            }
        };
        let cadence = match r.cadence {
            Cadence::Monthly => "Monthly",
            Cadence::Bimonthly => "Bimonthly",
            Cadence::Quarterly => "Quarterly",
            Cadence::Annual => "Annual",
        };
        let mut entries = vec![
            ("stream_id".to_owned(), TomlValue::Str(r.stream_id.clone())),
            ("source_key".to_owned(), TomlValue::Str(r.source_key.clone())),
            ("region_domain".to_owned(), TomlValue::Str(r.region_domain.clone())),
            ("cluster_unit".to_owned(), TomlValue::Str(r.cluster_unit.clone())),
            ("unit_basis".to_owned(), TomlValue::Str(r.unit_basis.clone())),
            ("outcome_vintage_rule".to_owned(), TomlValue::Str(rule.to_owned())),
            (
                "expected_lag_days".to_owned(),
                TomlValue::Array(vec![
                    TomlValue::Int(i64::from(r.expected_lag_days.0)),
                    TomlValue::Int(i64::from(r.expected_lag_days.1)),
                ]),
            ),
            ("cadence".to_owned(), TomlValue::Str(cadence.to_owned())),
        ];
        if let Some((lo, hi)) = r.prior_rho {
            entries.push((
                "prior_rho".to_owned(),
                TomlValue::Array(vec![TomlValue::Float(lo), TomlValue::Float(hi)]),
            ));
        }
        tables.push(TomlValue::Table(registry::Table { entries }));
    }
    let doc = registry::Document {
        root: registry::Table {
            entries: if tables.is_empty() {
                Vec::new()
            } else {
                vec![("resolver".to_owned(), TomlValue::Array(tables))]
            },
        },
    };
    let bytes = registry::to_canonical(&doc);
    String::from_utf8(bytes).map_err(|_| ref218("data_contract.resolvers.utf8"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonical::{from_bytes, to_bytes};
    use crate::ids::MethodEditionId;
    use crate::units::{BasisSet, QuantityKind};

    #[test]
    fn outcome_vintage_rule_p8_forms() {
        let first = OutcomeVintageRule::FirstPublicationHashed;
        assert_eq!(to_bytes(&first).unwrap(), br#""FirstPublicationHashed""#);
        assert_eq!(
            from_bytes::<OutcomeVintageRule>(br#""FirstPublicationHashed""#).unwrap(),
            first
        );
        let lag = OutcomeVintageRule::FinalRevisionAtHorizon { lag_days: 30 };
        assert_eq!(
            to_bytes(&lag).unwrap(),
            br#"{"FinalRevisionAtHorizon":{"lag_days":30}}"#
        );
        assert_eq!(
            from_bytes::<OutcomeVintageRule>(br#"{"FinalRevisionAtHorizon":{"lag_days":30}}"#)
                .unwrap(),
            lag
        );
    }

    #[test]
    fn admits_measured_enforces_256() {
        for ok in [
            EvidenceMethod::DirectMeasurement,
            EvidenceMethod::AdministrativeReport,
            EvidenceMethod::DesignBasedEstimate,
            EvidenceMethod::SensorRetrieval,
        ] {
            assert!(admits_measured(ok).is_ok());
        }
        for bad in [
            EvidenceMethod::ModelBasedEstimate,
            EvidenceMethod::Imputation,
            EvidenceMethod::Simulation,
        ] {
            let r = admits_measured(bad).unwrap_err();
            assert_eq!(r.code(), REF_256);
            assert_eq!(r.exit().0, 3);
        }
        let prod = OutcomeProductRecord {
            product_id: "ga-fia-grm".into(),
            source_key: "usfs.fia".into(),
            method: EvidenceMethod::DesignBasedEstimate,
            measurand: MeasurandId {
                kind: QuantityKind::Volume,
                method: MethodEditionId("fia-grm-v1".into()),
                bases: BasisSet::new(),
            },
            evalid: None,
        };
        assert_eq!(admits_measured_outcome(&prod).unwrap_err().code(), REF_256);
    }

    #[test]
    fn resolver_source_spec_round_trips() {
        let spec = ResolverSourceSpec {
            source_key: "tx.tfs.ttpt".into(),
            stream_id: "tx.ttpt.pine_saw".into(),
            region_domain: "tx-east".into(),
            cluster_unit: "release_epoch".into(),
            unit_basis: "USD/green_short_ton".into(),
            outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
            expected_lag_days: (46, 72),
            cadence: Cadence::Bimonthly,
            prior_rho: Some((0.05, 0.25)),
        };
        let bytes = to_bytes(&spec).unwrap();
        let decoded: ResolverSourceSpec = from_bytes(&bytes).unwrap();
        assert_eq!(decoded, spec);
        assert_eq!(spec.cadence.periods_per_year(), 6);
    }

    const SAMPLE_RESOLVERS: &str = r#"
[[resolver]]
stream_id = "wa.dnr.auction"
source_key = "wa.dnr.sales"
region_domain = "pnw-west"
cluster_unit = "sale_quarter"
unit_basis = "USD/MBF_Scribner"
outcome_vintage_rule = "FirstPublicationHashed"
expected_lag_days = [14, 45]
cadence = "Monthly"

[[resolver]]
stream_id = "tx.ttpt.pine_saw"
source_key = "tx.tfs.ttpt"
region_domain = "us-south-tx"
cluster_unit = "release_epoch"
unit_basis = "USD/green_short_ton"
outcome_vintage_rule = "FirstPublicationHashed"
expected_lag_days = [46, 72]
cadence = "Bimonthly"
prior_rho = [0.05, 0.25]
"#;

    #[test]
    fn resolvers_toml_roundtrip() {
        let rows = decode_resolvers_toml("resolvers.toml", SAMPLE_RESOLVERS.as_bytes(), None).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].stream_id, "tx.ttpt.pine_saw");
        assert_eq!(rows[1].stream_id, "wa.dnr.auction");
        let re_encoded = encode_resolvers_toml(&rows).unwrap();
        let rows2 = decode_resolvers_toml("resolvers.toml", re_encoded.as_bytes(), None).unwrap();
        assert_eq!(rows2, rows);
        assert_eq!(encode_resolvers_toml(&rows2).unwrap(), re_encoded);
    }

    #[test]
    fn unknown_tag_rejected() {
        let bad = SAMPLE_RESOLVERS.replace("Bimonthly", "Weekly");
        let e = decode_resolvers_toml("bad.toml", bad.as_bytes(), None).unwrap_err();
        assert_eq!(e.code(), REF_218);
        assert_eq!(e.exit().0, 8);
    }

    #[test]
    fn unknown_key_rejected() {
        let bad = format!("{SAMPLE_RESOLVERS}power = 0.8\n");
        let e = decode_resolvers_toml("bad.toml", bad.as_bytes(), None).unwrap_err();
        assert_eq!(e.code(), REF_218);
        assert!(e.where_().as_str().contains("power"));
    }

    #[test]
    fn inverted_lag_rejected() {
        let bad = SAMPLE_RESOLVERS.replace("[46, 72]", "[72, 46]");
        let e = decode_resolvers_toml("bad.toml", bad.as_bytes(), None).unwrap_err();
        assert_eq!(e.code(), REF_218);
        assert!(e.where_().as_str().contains("expected_lag_days"));
    }

    #[test]
    fn prior_rho_out_of_range_rejected() {
        let bad = SAMPLE_RESOLVERS.replace("[0.05, 0.25]", "[0.05, 1.3]");
        let e = decode_resolvers_toml("bad.toml", bad.as_bytes(), None).unwrap_err();
        assert_eq!(e.code(), REF_218);
        assert!(e.where_().as_str().contains("prior_rho"));
    }

    #[test]
    fn duplicate_stream_id_rejected() {
        let bad = SAMPLE_RESOLVERS.replace("wa.dnr.auction", "tx.ttpt.pine_saw");
        let e = decode_resolvers_toml("dup.toml", bad.as_bytes(), None).unwrap_err();
        assert_eq!(e.code(), REF_218);
        assert!(e.where_().as_str().contains("stream_id"));
    }

    #[test]
    fn no_eligibility_computed() {
        let rows = decode_resolvers_toml("resolvers.toml", SAMPLE_RESOLVERS.as_bytes(), None).unwrap();
        let json = String::from_utf8(to_bytes(&rows[0]).unwrap()).unwrap();
        for forbidden in ["power", "n_req", "eligible", "eligibility"] {
            assert!(!json.contains(forbidden));
        }
    }

    #[test]
    fn semantic_errors_218() {
        let bad = SAMPLE_RESOLVERS.replace("[0.05, 0.25]", "[0.05, 1.3]");
        let e = decode_resolvers_toml("fx_res.toml", bad.as_bytes(), None).unwrap_err();
        assert_eq!(e.code(), REF_218);
        let w = e.where_().as_str();
        assert!(w.contains("fx_res.toml") && w.contains("row_1") && w.contains("prior_rho"));
    }

    #[test]
    fn outside_subset_527() {
        let inline = b"[[resolver]]\noutcome_vintage_rule = { FinalRevisionAtHorizon = 30 }\n";
        let e = decode_resolvers_toml("inline.toml", inline, None).unwrap_err();
        assert_eq!(e.code(), REF_527);
        assert_eq!(e.exit().0, 8);
    }

    #[test]
    fn source_key_without_row_218() {
        let known = BTreeSet::from(["tx.tfs.ttpt".to_owned()]);
        let e = decode_resolvers_toml("res.toml", SAMPLE_RESOLVERS.as_bytes(), Some(&known))
            .unwrap_err();
        assert_eq!(e.code(), REF_218);
        assert!(e.where_().as_str().contains("source_key"));
    }

    #[test]
    fn final_revision_row_218() {
        let bad = SAMPLE_RESOLVERS.replace("FirstPublicationHashed", "FinalRevisionAtHorizon");
        let e = decode_resolvers_toml("res.toml", bad.as_bytes(), None).unwrap_err();
        assert_eq!(e.code(), REF_218);
        assert!(e.where_().as_str().contains("outcome_vintage_rule"));
    }

    #[test]
    fn m0_rows_complete_only() {
        // Committed `registries/resolvers.toml` holds zero placeholder rows while §10 owner values are pending (B3D-WP-03-11).
        let raw = include_bytes!("../../../../registries/resolvers.toml");
        let rows = decode_resolvers_toml("registries/resolvers.toml", raw, None).unwrap();
        for r in &rows {
            assert!(r.prior_rho.is_none(), "M0 rows omit unmeasured prior_rho");
            if r.stream_id == "tx.ttpt.pine_saw" {
                assert_eq!(r.expected_lag_days, (46, 72));
            }
            if r.stream_id.contains("ldaf") {
                assert_eq!(r.expected_lag_days, (58, 150));
            }
        }
    }
}
