//! `FMT-MEAS-1` observation-model registry (`registries/measurements.toml`), digest-checked
//! [`ObsLawSpec`] resolution, `law_changed` content comparison, and canonical P-8 tally / stem-file
//! schemas (`BD-161`, §14.4, `B3D-WP-05a-60`, `-61`, `-62`, `-63`).
//!
//! Strictly pure K1 (`INV-CX-1`): callers pass raw registry and payload bytes; no file I/O or
//! `fforest-gym` K4 imports exist here (`FFOREST-REF-516`, `FFOREST-REF-524`).

use crate::state::{ContentHash, Design};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value as CanonValue, obj, require_fields,
};
use fforest_core::data_contract::SpeciesCode;
use fforest_core::ids::{Digest32, TallyRef};
use fforest_core::lift::det;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::money::{FaUnitRef, Money, MoneyBasisId};
use fforest_core::refusal::{REF_218, REF_527, REF_714, Refusal};
use fforest_core::registry::{self, SubsetViolation, Table, Value as TomlValue};
use fforest_core::units::{ExactQty, MeasUnit};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Domain separation label for `FMT-MEAS-1` row, parameter-array, and table digests.
pub const FMT_MEAS_DOMAIN: &str = "FMT-MEAS-1";

/// `registries/units.toml` identifier for feet (`381/1250` m).
pub const UNIT_FOOT: MeasUnit = MeasUnit(6);
/// `registries/units.toml` identifier for inches (`127/5000` m).
pub const UNIT_INCH: MeasUnit = MeasUnit(7);
/// `registries/units.toml` identifier for dimensionless quantities (`MeasUnit(21)`).
pub const UNIT_DIMENSIONLESS: MeasUnit = MeasUnit(21);

/// Local K1 spelling tag mirroring the seven §27.4 `ObservationStress` modes (`B3D-WP-05a-63`)
/// without creating a `K1 -> K4` back-edge onto `fforest-gym`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ObservationStressKind {
    AdditiveBias,
    MissingNotAtRandom,
    ClusteredObserver,
    HeavyTail,
    Censoring,
    TreatmentDependent,
    WrongSpatialSupport,
}

impl ObservationStressKind {
    pub const ALL: [Self; 7] = [
        Self::AdditiveBias,
        Self::MissingNotAtRandom,
        Self::ClusteredObserver,
        Self::HeavyTail,
        Self::Censoring,
        Self::TreatmentDependent,
        Self::WrongSpatialSupport,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AdditiveBias => "AdditiveBias",
            Self::MissingNotAtRandom => "MissingNotAtRandom",
            Self::ClusteredObserver => "ClusteredObserver",
            Self::HeavyTail => "HeavyTail",
            Self::Censoring => "Censoring",
            Self::TreatmentDependent => "TreatmentDependent",
            Self::WrongSpatialSupport => "WrongSpatialSupport",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "AdditiveBias" => Some(Self::AdditiveBias),
            "MissingNotAtRandom" => Some(Self::MissingNotAtRandom),
            "ClusteredObserver" => Some(Self::ClusteredObserver),
            "HeavyTail" => Some(Self::HeavyTail),
            "Censoring" => Some(Self::Censoring),
            "TreatmentDependent" => Some(Self::TreatmentDependent),
            "WrongSpatialSupport" => Some(Self::WrongSpatialSupport),
            _ => None,
        }
    }
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn ref_527(locator: &str) -> Refusal {
    Refusal::at(REF_527, locator).expect("registered REF_527")
}

fn ref_714(locator: &str) -> Refusal {
    Refusal::at(REF_714, locator).expect("registered REF_714")
}

/// Sanitize a row identifier for use as a refusal locator segment (`[A-Za-z0-9._-]`).
pub(crate) fn clean_segment(raw: &str) -> String {
    let seg: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if seg.is_empty() {
        "unknown".to_owned()
    } else {
        seg
    }
}

/// Validate an exact §27.4 `ObservationStress` spelling, refusing `FFOREST-REF-218` (exit 8).
#[allow(clippy::result_large_err)]
pub fn parse_stress_name(name: &str, row_hint: &str) -> Result<ObservationStressKind, Refusal> {
    ObservationStressKind::from_name(name).ok_or_else(|| {
        ref_218(&format!(
            "growth.measurements.unknown_stress.{}",
            clean_segment(row_hint)
        ))
    })
}

/// Digest-pinned reference to one frozen `FMT-MEAS-1` row (§14.4, M20, `B3D-WP-05a-62`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ObsLawSpec {
    pub id: Digest32,
    pub params: Digest32,
    pub stress: Option<String>,
}

impl Canonical for ObsLawSpec {
    fn to_value(&self) -> CanonValue {
        obj([
            ("id", self.id.to_value()),
            ("params", self.params.to_value()),
            (
                "stress",
                self.stress
                    .as_deref()
                    .map_or(CanonValue::Null, CanonValue::str),
            ),
        ])
    }

    fn from_value(value: &CanonValue) -> Result<Self, CanonicalError> {
        require_fields(value, &["id", "params", "stress"])?;
        let stress_val = value.get("stress").expect("required");
        let stress = if matches!(stress_val, CanonValue::Null) {
            None
        } else {
            Some(String::from_value(stress_val)?)
        };
        Ok(Self {
            id: Digest32::from_value(value.get("id").expect("required"))?,
            params: Digest32::from_value(value.get("params").expect("required"))?,
            stress,
        })
    }
}

/// One typed `[[measurement]]` row parsed from `FMT-MEAS-1` (§14.4, `B3D-WP-05a-60`).
#[derive(Clone, Debug, PartialEq)]
pub struct MeasurementRow {
    pub id: String,
    pub design: Design,
    pub operator_params: Vec<(String, ExactQty)>,
    pub cost: Money,
    pub lead_days: u16,
    pub confounds_with: Vec<String>,
    pub separating_measurement: Option<String>,
    pub stress: Option<ObservationStressKind>,
}

impl MeasurementRow {
    /// Canonical P-8 array encoding of `operator_params` (`B3D-WP-05a-62`).
    pub fn params_value(&self) -> CanonValue {
        CanonValue::Array(
            self.operator_params
                .iter()
                .map(|(k, q)| CanonValue::Array(vec![CanonValue::str(k), q.to_value()]))
                .collect(),
        )
    }

    /// `derive_key("FMT-MEAS-1")` over the canonical P-8 bytes of the `operator_params` array.
    pub fn params_digest(&self) -> Digest32 {
        let bytes = canonical::encode(&self.params_value()).expect("canonical measurement params");
        Digest32::derive(FMT_MEAS_DOMAIN, &bytes)
    }

    /// `derive_key("FMT-MEAS-1")` over the canonical P-8 bytes of the full `MeasurementRow`.
    pub fn row_id_digest(&self) -> Digest32 {
        let bytes = canonical::encode(&self.to_value()).expect("canonical measurement row");
        Digest32::derive(FMT_MEAS_DOMAIN, &bytes)
    }

    /// Build the matching digest-pinned [`ObsLawSpec`] for this row.
    pub fn obs_law_spec(&self) -> ObsLawSpec {
        ObsLawSpec {
            id: self.row_id_digest(),
            params: self.params_digest(),
            stress: self.stress.map(|s| s.as_str().to_owned()),
        }
    }

    /// Look up one declared parameter by exact key spelling.
    pub fn param(&self, key: &str) -> Option<ExactQty> {
        self.operator_params
            .iter()
            .find_map(|(k, q)| (k == key).then_some(*q))
    }

    /// Look up a parameter widened deterministically to finite `f64` (via `lift::det::powi`).
    #[allow(clippy::result_large_err)]
    pub fn param_f64(&self, key: &str) -> Result<Option<f64>, Refusal> {
        let Some(q) = self.param(key) else {
            return Ok(None);
        };
        Ok(Some(exact_qty_to_f64(q, &self.id)?))
    }

    /// Return the required error-scale/stress parameter keys for complete operator execution
    /// (`B3D-WP-05a-61`, `B3D-WP-05a-63`). Missing keys fail closed with `FFOREST-REF-714`.
    pub fn required_param_keys(&self) -> Vec<&'static str> {
        let mut keys: Vec<&'static str> = match self.design {
            Design::Cruise { .. } => vec!["dbh_sd_in", "ht_log_sd", "nb_shape"],
            Design::Scale => vec!["tons_sd"],
            Design::Stems => vec!["dbh_sd_in", "length_sd_ft", "vol_log_sd"],
            Design::TreeMapPrior | Design::TreatmentRecord => Vec::new(),
            Design::Lidar => Vec::new(),
        };
        if let Some(stress) = self.stress {
            match stress {
                ObservationStressKind::AdditiveBias => keys.push("bias_add"),
                ObservationStressKind::MissingNotAtRandom => {
                    keys.push("visit_logit_intercept");
                    keys.push("visit_logit_slope");
                }
                ObservationStressKind::ClusteredObserver => {
                    keys.push("crews");
                    keys.push("observer_sd");
                }
                ObservationStressKind::HeavyTail => keys.push("t_nu"),
                ObservationStressKind::Censoring => match self.design {
                    Design::Scale => keys.push("tons_cap"),
                    _ => keys.push("dbh_min_in"),
                },
                ObservationStressKind::TreatmentDependent => keys.push("bias_treated_add"),
                ObservationStressKind::WrongSpatialSupport => keys.push("support_factor"),
            }
        }
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Verify every required operator parameter is present, refusing `FFOREST-REF-714` (exit 3)
    /// naming the row and missing parameter (`B3D-WP-05a-61`).
    #[allow(clippy::result_large_err)]
    pub fn check_complete(&self) -> Result<(), Refusal> {
        if matches!(self.design, Design::Lidar) {
            return Err(ref_714(&format!(
                "growth.measurements.unsupported_design.{}",
                clean_segment(&self.id)
            )));
        }
        for key in self.required_param_keys() {
            if self.param(key).is_none() {
                return Err(ref_714(&format!(
                    "growth.measurements.missing_param.{}.{key}",
                    clean_segment(&self.id)
                )));
            }
        }
        Ok(())
    }
}

impl Canonical for MeasurementRow {
    fn to_value(&self) -> CanonValue {
        obj([
            (
                "confounds_with",
                CanonValue::Array(self.confounds_with.iter().map(CanonValue::str).collect()),
            ),
            ("cost", self.cost.to_value()),
            ("design", self.design.to_value()),
            ("id", CanonValue::str(&self.id)),
            ("lead_days", self.lead_days.to_value()),
            ("operator_params", self.params_value()),
            (
                "separating_measurement",
                self.separating_measurement
                    .as_deref()
                    .map_or(CanonValue::Null, CanonValue::str),
            ),
            (
                "stress",
                self.stress
                    .map_or(CanonValue::Null, |s| CanonValue::str(s.as_str())),
            ),
        ])
    }

    fn from_value(value: &CanonValue) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "confounds_with",
                "cost",
                "design",
                "id",
                "lead_days",
                "operator_params",
                "separating_measurement",
                "stress",
            ],
        )?;
        let id = String::from_value(value.get("id").expect("required"))?;
        let design = Design::from_value(value.get("design").expect("required"))?;
        validate_design_canon(&design)?;
        let raw_params = value
            .get("operator_params")
            .and_then(CanonValue::as_array)
            .ok_or_else(|| CanonicalError::new(0, "operator_params must be an array"))?;
        let mut operator_params = Vec::with_capacity(raw_params.len());
        let mut prev_key: Option<String> = None;
        for entry in raw_params {
            let pair = entry
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "operator_params entry must be [key, qty]"))?;
            let k = String::from_value(&pair[0])?;
            if let Some(prev) = &prev_key
                && k.as_bytes() <= prev.as_bytes()
            {
                return Err(CanonicalError::new(0, "operator_params must be strictly sorted"));
            }
            prev_key = Some(k.clone());
            operator_params.push((k, ExactQty::from_value(&pair[1])?));
        }
        let raw_conf = value
            .get("confounds_with")
            .and_then(CanonValue::as_array)
            .ok_or_else(|| CanonicalError::new(0, "confounds_with must be an array"))?;
        let mut confounds_with = Vec::with_capacity(raw_conf.len());
        for c in raw_conf {
            confounds_with.push(String::from_value(c)?);
        }
        let sep_val = value.get("separating_measurement").expect("required");
        let separating_measurement = if matches!(sep_val, CanonValue::Null) {
            None
        } else {
            Some(String::from_value(sep_val)?)
        };
        let stress_val = value.get("stress").expect("required");
        let stress = if matches!(stress_val, CanonValue::Null) {
            None
        } else {
            let s = String::from_value(stress_val)?;
            Some(
                ObservationStressKind::from_name(&s)
                    .ok_or_else(|| CanonicalError::new(0, "unknown stress mode"))?,
            )
        };
        Ok(Self {
            id,
            design,
            operator_params,
            cost: Money::from_value(value.get("cost").expect("required"))?,
            lead_days: u16::from_value(value.get("lead_days").expect("required"))?,
            confounds_with,
            separating_measurement,
            stress,
        })
    }
}

/// Typed parsing/validation error for `FMT-MEAS-1` documents (`BD-161`, `B3D-WP-05a-60`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeasurementsError {
    Subset(SubsetViolation),
    Schema { line: usize, message: String },
    UnsortedRow { line: usize, id: String, prev: String },
    DuplicateId { line: usize, id: String },
    UnresolvedRef { row: String, target: String },
    SelfRef { row: String },
    InvalidScale { row: String, key: String, detail: String },
}

impl MeasurementsError {
    pub fn to_refusal(&self) -> Refusal {
        match self {
            Self::Subset(v) => ref_527(&format!("growth.measurements.subset.line_{}", v.line)),
            Self::Schema { line, .. } => ref_218(&format!("growth.measurements.schema.line_{line}")),
            Self::UnsortedRow { line, id, .. } => ref_218(&format!(
                "growth.measurements.unsorted.{}.line_{line}",
                clean_segment(id)
            )),
            Self::DuplicateId { line, id } => ref_218(&format!(
                "growth.measurements.duplicate.{}.line_{line}",
                clean_segment(id)
            )),
            Self::UnresolvedRef { row, target } => ref_218(&format!(
                "growth.measurements.unresolved_ref.{}.{}",
                clean_segment(row),
                clean_segment(target)
            )),
            Self::SelfRef { row } => {
                ref_218(&format!("growth.measurements.self_ref.{}", clean_segment(row)))
            }
            Self::InvalidScale { row, key, .. } => ref_218(&format!(
                "growth.measurements.invalid_scale.{}.{}",
                clean_segment(row),
                clean_segment(key)
            )),
        }
    }
}

impl fmt::Display for MeasurementsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Subset(v) => write!(f, "FMT-MEAS-1 subset error at line {}: {v}", v.line),
            Self::Schema { line, message } => write!(f, "FMT-MEAS-1 line {line}: {message}"),
            Self::UnsortedRow { line, id, prev } => {
                write!(f, "FMT-MEAS-1 line {line}: row `{id}` is not sorted after `{prev}`")
            }
            Self::DuplicateId { line, id } => {
                write!(f, "FMT-MEAS-1 line {line}: duplicate row id `{id}`")
            }
            Self::UnresolvedRef { row, target } => {
                write!(f, "FMT-MEAS-1 row `{row}` references missing row `{target}`")
            }
            Self::SelfRef { row } => write!(f, "FMT-MEAS-1 row `{row}` references itself"),
            Self::InvalidScale { row, key, detail } => {
                write!(f, "FMT-MEAS-1 row `{row}` param `{key}` invalid: {detail}")
            }
        }
    }
}

impl std::error::Error for MeasurementsError {}

/// Parse a decimal string (optional leading `-`, digits, optional `.digits`) into `(mantissa, scale)`
/// without floating-point rounding.
pub fn parse_decimal_exact(raw: &str, unit: MeasUnit) -> Result<ExactQty, String> {
    if raw.is_empty() || raw.trim() != raw {
        return Err("empty or padded decimal string".to_owned());
    }
    let (neg, body) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    if body.is_empty() {
        return Err("missing digits".to_owned());
    }
    let (int_part, frac_part) = match body.split_once('.') {
        Some((i, f)) => {
            if i.is_empty() || f.is_empty() || f.contains('.') {
                return Err("malformed fractional decimal".to_owned());
            }
            (i, f)
        }
        None => (body, ""),
    };
    if !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("non-ASCII-digit in decimal string".to_owned());
    }
    let scale = u8::try_from(frac_part.len()).map_err(|_| "decimal scale exceeds u8".to_owned())?;
    let mut digits = String::with_capacity(int_part.len() + frac_part.len() + usize::from(neg));
    if neg {
        digits.push('-');
    }
    digits.push_str(int_part);
    digits.push_str(frac_part);
    let mantissa = digits
        .parse::<i128>()
        .map_err(|_| "decimal mantissa overflows i128".to_owned())?;
    Ok(ExactQty::new(mantissa, scale, unit))
}

/// Format an [`ExactQty`] as its canonical decimal string preserving declared `scale`.
pub fn format_exact_decimal(q: ExactQty) -> String {
    let neg = q.mantissa < 0;
    let abs = q.mantissa.unsigned_abs().to_string();
    let scale = usize::from(q.scale);
    let mut out = String::new();
    if neg && q.mantissa != 0 {
        out.push('-');
    }
    if scale == 0 {
        out.push_str(&abs);
    } else if abs.len() <= scale {
        out.push_str("0.");
        for _ in 0..(scale - abs.len()) {
            out.push('0');
        }
        out.push_str(&abs);
    } else {
        let split = abs.len() - scale;
        out.push_str(&abs[..split]);
        out.push('.');
        out.push_str(&abs[split..]);
    }
    out
}

/// Deterministically widen an [`ExactQty`] to finite `f64` using `lift::det::powi`.
#[allow(clippy::result_large_err)]
pub fn exact_qty_to_f64(q: ExactQty, context: &str) -> Result<f64, Refusal> {
    let denom = det::powi(10.0, i32::from(q.scale));
    let val = (q.mantissa as f64) / denom;
    if val.is_finite() {
        Ok(if val == 0.0 { 0.0 } else { val })
    } else {
        Err(ref_218(&format!(
            "growth.measurements.nonfinite_qty.{}",
            clean_segment(context)
        )))
    }
}

/// Map canonical unit spellings used in `FMT-MEAS-1` to `registries/units.toml` `MeasUnit` ids.
pub fn parse_unit_spelling(spelling: &str) -> Result<MeasUnit, String> {
    match spelling {
        "kg" => Ok(MeasUnit(1)),
        "lb" => Ok(MeasUnit(2)),
        "short_ton" | "st" => Ok(MeasUnit(3)),
        "tonne" | "t" => Ok(MeasUnit(4)),
        "m" => Ok(MeasUnit(5)),
        "ft" => Ok(UNIT_FOOT),
        "in" => Ok(UNIT_INCH),
        "m2" => Ok(MeasUnit(8)),
        "ac" => Ok(MeasUnit(9)),
        "ha" => Ok(MeasUnit(10)),
        "m3" => Ok(MeasUnit(11)),
        "1" | "dimensionless" => Ok(UNIT_DIMENSIONLESS),
        other => other
            .strip_prefix("unit:")
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|&id| id > 0)
            .map(MeasUnit)
            .ok_or_else(|| format!("unknown MeasUnit spelling `{other}`")),
    }
}

fn validate_design_canon(design: &Design) -> Result<(), CanonicalError> {
    if let Design::Cruise {
        prism_baf,
        plot_ac,
        points,
    } = *design
    {
        match (prism_baf, plot_ac) {
            (Some(f), None) if f.is_finite() && f > 0.0 => {}
            (None, Some(a)) if a.is_finite() && a > 0.0 => {}
            _ => {
                return Err(CanonicalError::new(
                    0,
                    "Design::Cruise requires exactly one positive finite prism_baf or plot_ac",
                ));
            }
        }
        if points == 0 {
            return Err(CanonicalError::new(0, "Design::Cruise.points must be >= 1"));
        }
    }
    Ok(())
}

/// Validate a [`Design`] (`Design::Cruise` needs exactly one positive finite `prism_baf` or
/// `plot_ac` and `points >= 1`), refusing `FFOREST-REF-218` otherwise.
#[allow(clippy::result_large_err)]
pub fn validate_design(design: &Design) -> Result<(), Refusal> {
    validate_design_canon(design).map_err(|_| ref_218("growth.measurements.invalid_cruise_design"))
}

fn header_lines(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter_map(|(idx, line)| (line.trim() == "[[measurement]]").then_some(idx + 1))
        .collect()
}

fn is_nonneg_scale_key(key: &str) -> bool {
    matches!(
        key,
        "dbh_sd_in" | "ht_log_sd" | "tons_sd" | "length_sd_ft" | "vol_log_sd" | "observer_sd" | "tons_cap" | "dbh_min_in"
    )
}

fn is_strictly_pos_key(key: &str) -> bool {
    matches!(key, "nb_shape" | "t_nu" | "crews" | "support_factor")
}

fn req_str<'a>(tbl: &'a Table, key: &str, line: usize) -> Result<&'a str, MeasurementsError> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        Some(_) => Err(MeasurementsError::Schema {
            line,
            message: format!("field `{key}` must be a string"),
        }),
        None => Err(MeasurementsError::Schema {
            line,
            message: format!("missing required field `{key}`"),
        }),
    }
}

fn req_i64(tbl: &Table, key: &str, line: usize) -> Result<i64, MeasurementsError> {
    match tbl.get(key) {
        Some(TomlValue::Int(n)) => Ok(*n),
        Some(_) => Err(MeasurementsError::Schema {
            line,
            message: format!("field `{key}` must be an integer"),
        }),
        None => Err(MeasurementsError::Schema {
            line,
            message: format!("missing required field `{key}`"),
        }),
    }
}

fn opt_f32(tbl: &Table, key: &str, line: usize) -> Result<Option<f32>, MeasurementsError> {
    match tbl.get(key) {
        None => Ok(None),
        Some(TomlValue::Float(v)) if v.is_finite() => {
            let f = *v as f32;
            if f.is_finite() {
                Ok(Some(f))
            } else {
                Err(MeasurementsError::Schema {
                    line,
                    message: format!("field `{key}` overflows f32"),
                })
            }
        }
        Some(TomlValue::Int(v)) => Ok(Some(*v as f32)),
        Some(_) => Err(MeasurementsError::Schema {
            line,
            message: format!("field `{key}` must be a finite number"),
        }),
    }
}

/// Frozen, validated collection of `FMT-MEAS-1` rows indexed by row id and `ObsLawSpec.id`.
#[derive(Clone, Debug, PartialEq)]
pub struct Measurements {
    rows: Vec<MeasurementRow>,
    by_id: BTreeMap<String, usize>,
    by_digest: BTreeMap<Digest32, usize>,
}

impl Measurements {
    /// Parse and validate `FMT-MEAS-1` TOML bytes through the S0 §30.6 subset reader
    /// (`fforest_core::registry::parse`, refusing subset violations with `FFOREST-REF-527`).
    pub fn parse(file: &str, bytes: &[u8]) -> Result<Self, MeasurementsError> {
        let doc = registry::parse(file, bytes).map_err(MeasurementsError::Subset)?;
        let text = std::str::from_utf8(bytes).map_err(|_| MeasurementsError::Schema {
            line: 1,
            message: "registry is not valid UTF-8".to_owned(),
        })?;
        let row_lines = header_lines(text);

        for (k, _) in &doc.root.entries {
            if k != "measurement" {
                return Err(MeasurementsError::Schema {
                    line: 1,
                    message: format!("unknown top-level key `{k}`"),
                });
            }
        }
        let raw_rows = match doc.root.get("measurement") {
            Some(TomlValue::Array(arr)) => arr.as_slice(),
            Some(_) => {
                return Err(MeasurementsError::Schema {
                    line: 1,
                    message: "`measurement` must be an array of tables".to_owned(),
                });
            }
            None => &[],
        };

        const ALLOWED_KEYS: &[&str] = &[
            "confounds_with",
            "cost_basis",
            "cost_mantissa",
            "cost_unit",
            "cost_unit_version",
            "design",
            "id",
            "lead_days",
            "param",
            "plot_ac",
            "points",
            "prism_baf",
            "separating_measurement",
            "stress",
        ];

        let mut rows = Vec::with_capacity(raw_rows.len());
        let mut by_id = BTreeMap::new();
        let mut by_digest = BTreeMap::new();

        for (idx, item) in raw_rows.iter().enumerate() {
            let line = row_lines.get(idx).copied().unwrap_or(1);
            let TomlValue::Table(tbl) = item else {
                return Err(MeasurementsError::Schema {
                    line,
                    message: "each `[[measurement]]` entry must be a table".to_owned(),
                });
            };
            for (k, _) in &tbl.entries {
                if !ALLOWED_KEYS.contains(&k.as_str()) {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: format!("unknown measurement field `{k}`"),
                    });
                }
            }
            let id = req_str(tbl, "id", line)?.to_owned();
            if id.is_empty() {
                return Err(MeasurementsError::Schema {
                    line,
                    message: "measurement `id` must be non-empty".to_owned(),
                });
            }
            if by_id.contains_key(&id) {
                return Err(MeasurementsError::DuplicateId { line, id });
            }
            if let Some(prev) = rows.last().map(|r: &MeasurementRow| &r.id)
                && id.as_bytes() <= prev.as_bytes()
            {
                return Err(MeasurementsError::UnsortedRow {
                    line,
                    id,
                    prev: prev.clone(),
                });
            }

            let design_name = req_str(tbl, "design", line)?;
            let prism_baf = opt_f32(tbl, "prism_baf", line)?;
            let plot_ac = opt_f32(tbl, "plot_ac", line)?;
            let points_opt = match tbl.get("points") {
                None => None,
                Some(TomlValue::Int(p)) => {
                    let u = u16::try_from(*p).map_err(|_| MeasurementsError::Schema {
                        line,
                        message: "`points` must fit u16".to_owned(),
                    })?;
                    Some(u)
                }
                Some(_) => {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "`points` must be an integer".to_owned(),
                    });
                }
            };
            let design = match design_name {
                "Cruise" => {
                    let points = points_opt.ok_or_else(|| MeasurementsError::Schema {
                        line,
                        message: "Cruise row requires `points`".to_owned(),
                    })?;
                    let d = Design::Cruise {
                        prism_baf,
                        plot_ac,
                        points,
                    };
                    validate_design_canon(&d).map_err(|e| MeasurementsError::Schema {
                        line,
                        message: e.message,
                    })?;
                    d
                }
                "Scale" | "Stems" | "Lidar" | "TreeMapPrior" | "TreatmentRecord" => {
                    if prism_baf.is_some() || plot_ac.is_some() || points_opt.is_some() {
                        return Err(MeasurementsError::Schema {
                            line,
                            message: format!(
                                "non-Cruise design `{design_name}` forbids prism_baf/plot_ac/points"
                            ),
                        });
                    }
                    match design_name {
                        "Scale" => Design::Scale,
                        "Stems" => Design::Stems,
                        "Lidar" => Design::Lidar,
                        "TreeMapPrior" => Design::TreeMapPrior,
                        _ => Design::TreatmentRecord,
                    }
                }
                other => {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: format!("unknown design variant `{other}`"),
                    });
                }
            };

            let cost_mantissa_str = req_str(tbl, "cost_mantissa", line)?;
            let cost_mantissa =
                cost_mantissa_str
                    .parse::<i128>()
                    .map_err(|_| MeasurementsError::Schema {
                        line,
                        message: "`cost_mantissa` must be a decimal integer string".to_owned(),
                    })?;
            let cost_unit_code = req_str(tbl, "cost_unit", line)?.to_owned();
            if cost_unit_code.is_empty() {
                return Err(MeasurementsError::Schema {
                    line,
                    message: "`cost_unit` must be non-empty".to_owned(),
                });
            }
            let cost_unit_ver_raw = req_i64(tbl, "cost_unit_version", line)?;
            let cost_unit_version =
                u16::try_from(cost_unit_ver_raw).map_err(|_| MeasurementsError::Schema {
                    line,
                    message: "`cost_unit_version` must fit u16".to_owned(),
                })?;
            let cost_basis_hex = req_str(tbl, "cost_basis", line)?;
            let cost_basis_digest =
                Digest32::from_hex_full(cost_basis_hex).map_err(|_| MeasurementsError::Schema {
                    line,
                    message: "`cost_basis` must be 64 lowercase hex characters".to_owned(),
                })?;
            let cost = Money {
                unit: FaUnitRef {
                    code: cost_unit_code,
                    version: cost_unit_version,
                },
                basis: MoneyBasisId(cost_basis_digest),
                mantissa: cost_mantissa,
            };

            let lead_raw = req_i64(tbl, "lead_days", line)?;
            let lead_days = u16::try_from(lead_raw).map_err(|_| MeasurementsError::Schema {
                line,
                message: "`lead_days` must fit u16".to_owned(),
            })?;

            let conf_arr = match tbl.get("confounds_with") {
                Some(TomlValue::Array(arr)) => arr.as_slice(),
                Some(_) => {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "`confounds_with` must be an array of strings".to_owned(),
                    });
                }
                None => {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "missing required field `confounds_with`".to_owned(),
                    });
                }
            };
            let mut confounds_with: Vec<String> = Vec::with_capacity(conf_arr.len());
            for item in conf_arr {
                let TomlValue::Str(s) = item else {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "`confounds_with` entries must be strings".to_owned(),
                    });
                };
                if let Some(prev) = confounds_with.last()
                    && s.as_bytes() <= prev.as_bytes()
                {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "`confounds_with` must be strictly sorted and unique".to_owned(),
                    });
                }
                confounds_with.push(s.clone());
            }

            let separating_measurement = match tbl.get("separating_measurement") {
                None => None,
                Some(TomlValue::Str(s)) if !s.is_empty() => Some(s.clone()),
                Some(_) => {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "`separating_measurement` must be a non-empty string".to_owned(),
                    });
                }
            };

            let stress = match tbl.get("stress") {
                None => None,
                Some(TomlValue::Str(s)) => Some(ObservationStressKind::from_name(s).ok_or_else(
                    || MeasurementsError::Schema {
                        line,
                        message: format!("unknown stress mode `{s}` in row `{id}`"),
                    },
                )?),
                Some(_) => {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "`stress` must be a string".to_owned(),
                    });
                }
            };

            let mut operator_params: Vec<(String, ExactQty)> = Vec::new();
            if let Some(raw_params) = tbl.get("param") {
                let TomlValue::Array(arr) = raw_params else {
                    return Err(MeasurementsError::Schema {
                        line,
                        message: "`param` must be an array of tables (`[[measurement.param]]`)"
                            .to_owned(),
                    });
                };
                let mut seen_keys = BTreeSet::new();
                for p_val in arr {
                    let TomlValue::Table(pt) = p_val else {
                        return Err(MeasurementsError::Schema {
                            line,
                            message: "each `[[measurement.param]]` must be a table".to_owned(),
                        });
                    };
                    for (pk, _) in &pt.entries {
                        if !matches!(pk.as_str(), "key" | "value" | "unit") {
                            return Err(MeasurementsError::Schema {
                                line,
                                message: format!("unknown measurement.param field `{pk}`"),
                            });
                        }
                    }
                    let key = req_str(pt, "key", line)?.to_owned();
                    let val_str = req_str(pt, "value", line)?;
                    let unit_str = req_str(pt, "unit", line)?;
                    if !seen_keys.insert(key.clone()) {
                        return Err(MeasurementsError::Schema {
                            line,
                            message: format!("duplicate param key `{key}` in row `{id}`"),
                        });
                    }
                    if let Some((prev_k, _)) = operator_params.last()
                        && key.as_bytes() <= prev_k.as_bytes()
                    {
                        return Err(MeasurementsError::Schema {
                            line,
                            message: format!(
                                "param key `{key}` is not sorted after `{prev_k}` in row `{id}`"
                            ),
                        });
                    }
                    let unit = parse_unit_spelling(unit_str).map_err(|msg| {
                        MeasurementsError::Schema {
                            line,
                            message: format!("row `{id}` param `{key}`: {msg}"),
                        }
                    })?;
                    let qty = parse_decimal_exact(val_str, unit).map_err(|msg| {
                        MeasurementsError::InvalidScale {
                            row: id.clone(),
                            key: key.clone(),
                            detail: msg,
                        }
                    })?;
                    let widened = exact_qty_to_f64(qty, &id).map_err(|_| {
                        MeasurementsError::InvalidScale {
                            row: id.clone(),
                            key: key.clone(),
                            detail: "non-finite f64 widening".to_owned(),
                        }
                    })?;
                    if is_nonneg_scale_key(&key) && widened < 0.0 {
                        return Err(MeasurementsError::InvalidScale {
                            row: id.clone(),
                            key,
                            detail: "error-scale parameter must be non-negative".to_owned(),
                        });
                    }
                    if is_strictly_pos_key(&key) && widened <= 0.0 {
                        return Err(MeasurementsError::InvalidScale {
                            row: id.clone(),
                            key,
                            detail: "parameter must be strictly positive".to_owned(),
                        });
                    }
                    operator_params.push((key, qty));
                }
            }

            let row = MeasurementRow {
                id: id.clone(),
                design,
                operator_params,
                cost,
                lead_days,
                confounds_with,
                separating_measurement,
                stress,
            };
            let digest = row.row_id_digest();
            let slot = rows.len();
            by_id.insert(id, slot);
            by_digest.insert(digest, slot);
            rows.push(row);
        }

        // Cross-row referential integrity (no self-ref, no dangling id).
        for row in &rows {
            for target in &row.confounds_with {
                if target == &row.id {
                    return Err(MeasurementsError::SelfRef {
                        row: row.id.clone(),
                    });
                }
                if !by_id.contains_key(target) {
                    return Err(MeasurementsError::UnresolvedRef {
                        row: row.id.clone(),
                        target: target.clone(),
                    });
                }
            }
            if let Some(sep) = &row.separating_measurement {
                if sep == &row.id {
                    return Err(MeasurementsError::SelfRef {
                        row: row.id.clone(),
                    });
                }
                if !by_id.contains_key(sep) {
                    return Err(MeasurementsError::UnresolvedRef {
                        row: row.id.clone(),
                        target: sep.clone(),
                    });
                }
            }
        }

        Ok(Self {
            rows,
            by_id,
            by_digest,
        })
    }

    /// Construct a validated [`Measurements`] registry directly from in-memory [`MeasurementRow`]
    /// values (strictly ascending raw UTF-8 `id` order, unique digests, valid cross-row refs).
    #[allow(clippy::result_large_err)]
    pub fn from_rows(rows: Vec<MeasurementRow>) -> Result<Self, Refusal> {
        let mut by_id = BTreeMap::new();
        let mut by_digest = BTreeMap::new();
        let mut prev_id: Option<&str> = None;
        for (slot, row) in rows.iter().enumerate() {
            if let Some(prev) = prev_id
                && row.id.as_bytes() <= prev.as_bytes()
            {
                return Err(ref_218("growth.measurements.from_rows.unsorted_or_duplicate"));
            }
            prev_id = Some(row.id.as_str());
            let digest = row.row_id_digest();
            if by_id.insert(row.id.clone(), slot).is_some()
                || by_digest.insert(digest, slot).is_some()
            {
                return Err(ref_218("growth.measurements.from_rows.duplicate"));
            }
        }
        for row in &rows {
            for target in &row.confounds_with {
                if target == &row.id || !by_id.contains_key(target) {
                    return Err(ref_218("growth.measurements.from_rows.invalid_confounds_ref"));
                }
            }
            if let Some(sep) = &row.separating_measurement
                && (sep == &row.id || !by_id.contains_key(sep))
            {
                return Err(ref_218("growth.measurements.from_rows.invalid_separating_ref"));
            }
        }
        Ok(Self {
            rows,
            by_id,
            by_digest,
        })
    }

    pub fn rows(&self) -> &[MeasurementRow] {
        &self.rows
    }

    pub fn get(&self, id: &str) -> Option<&MeasurementRow> {
        self.by_id.get(id).map(|&idx| &self.rows[idx])
    }

    /// Return the digest-pinned [`ObsLawSpec`] for row `id`, refusing `FFOREST-REF-714` if absent.
    #[allow(clippy::result_large_err)]
    pub fn spec_for(&self, id: &str) -> Result<ObsLawSpec, Refusal> {
        self.get(id).map(MeasurementRow::obs_law_spec).ok_or_else(|| {
            ref_714(&format!(
                "growth.measurements.unknown_row.{}",
                clean_segment(id)
            ))
        })
    }

    /// Digest-checked row lookup (`B3D-WP-05a-62`). Refuses `FFOREST-REF-218` (exit 8) if `spec.id`
    /// is unresolved, if `spec.id` or `spec.params` fails recomputation, or if `spec.stress` is an
    /// unknown spelling or disagrees with the resolved row.
    #[allow(clippy::result_large_err)]
    pub fn resolve(&self, spec: &ObsLawSpec) -> Result<&MeasurementRow, Refusal> {
        let &idx = self
            .by_digest
            .get(&spec.id)
            .ok_or_else(|| ref_218("growth.measurements.digest_unresolved"))?;
        let row = &self.rows[idx];
        let seg = clean_segment(&row.id);
        if let Some(ref s) = spec.stress {
            let parsed = parse_stress_name(s, &row.id)?;
            if row.stress != Some(parsed) {
                return Err(ref_218(&format!(
                    "growth.measurements.stress_mismatch.{seg}"
                )));
            }
        } else if row.stress.is_some() {
            return Err(ref_218(&format!(
                "growth.measurements.stress_mismatch.{seg}"
            )));
        }
        if row.row_id_digest() != spec.id || row.params_digest() != spec.params {
            return Err(ref_218(&format!(
                "growth.measurements.digest_mismatch.{seg}"
            )));
        }
        Ok(row)
    }

    /// Resolve `spec` with full digest verification (`218`) and check that every required operator
    /// parameter is populated (`714`).
    #[allow(clippy::result_large_err)]
    pub fn resolve_complete(&self, spec: &ObsLawSpec) -> Result<&MeasurementRow, Refusal> {
        let row = self.resolve(spec)?;
        row.check_complete()?;
        Ok(row)
    }

    /// Return `true` iff two resolved `ObsLawSpec` rows differ in operative observation law
    /// (`design`, `operator_params`, or `stress`), independent of metadata-only differences
    /// (§27.6 M20, `BD-235`).
    #[allow(clippy::result_large_err)]
    pub fn law_changed(&self, a: &ObsLawSpec, b: &ObsLawSpec) -> Result<bool, Refusal> {
        let ra = self.resolve(a)?;
        let rb = self.resolve(b)?;
        Ok(ra.design != rb.design
            || ra.operator_params != rb.operator_params
            || ra.stress != rb.stress)
    }

    /// Canonical `derive_key("FMT-MEAS-1")` digest of the entire sorted registry.
    pub fn digest(&self) -> Digest32 {
        let val = CanonValue::Array(self.rows.iter().map(Canonical::to_value).collect());
        let bytes = canonical::encode(&val).expect("canonical FMT-MEAS-1 table");
        Digest32::derive(FMT_MEAS_DOMAIN, &bytes)
    }
}

/// One tallied tree record inside a canonical P-8 cruise tally (`B3D-WP-05a-60`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TallyTree {
    pub species: SpeciesCode,
    /// Diameter at breast height in inches (`MeasUnit(7)`).
    pub dbh_in: ExactQty,
    /// Optional total height in feet (`MeasUnit(6)`); omitted when unmeasured.
    pub ht_ft: Option<ExactQty>,
    /// Optional ring count at DBH for site trees.
    pub age_at_dbh_y: Option<u16>,
}

/// Exact numerical ordering across two [`ExactQty`] values of arbitrary `i128` mantissa and `u8`
/// scale without floating-point conversion or intermediate overflow (so `9.5 < 10.0`).
pub fn cmp_exact_decimal(a: ExactQty, b: ExactQty) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let sign_ord = a.mantissa.signum().cmp(&b.mantissa.signum());
    if sign_ord != Ordering::Equal || a.mantissa == 0 {
        return sign_ord;
    }
    let a_raw = a.mantissa.unsigned_abs().to_string();
    let b_raw = b.mantissa.unsigned_abs().to_string();
    let a_exp = (a_raw.len() as i32) - i32::from(a.scale);
    let b_exp = (b_raw.len() as i32) - i32::from(b.scale);
    let a_sig = a_raw.trim_end_matches('0');
    let b_sig = b_raw.trim_end_matches('0');
    let mag_ord = a_exp
        .cmp(&b_exp)
        .then_with(|| a_sig.as_bytes().cmp(b_sig.as_bytes()));
    if a.mantissa < 0 {
        mag_ord.reverse()
    } else {
        mag_ord
    }
}

fn cmp_opt_exact_decimal(a: Option<ExactQty>, b: Option<ExactQty>) -> std::cmp::Ordering {
    match (a, b) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(x), Some(y)) => cmp_exact_decimal(x, y),
    }
}

impl TallyTree {
    /// Canonical numerical ordering by `(species, dbh_in, ht_ft)` (exact base-10, no float).
    pub fn cmp_canonical(&self, other: &Self) -> std::cmp::Ordering {
        self.species
            .0
            .cmp(&other.species.0)
            .then_with(|| cmp_exact_decimal(self.dbh_in, other.dbh_in))
            .then_with(|| cmp_opt_exact_decimal(self.ht_ft, other.ht_ft))
    }
}

impl Canonical for TallyTree {
    fn to_value(&self) -> CanonValue {
        let mut pairs = vec![
            ("dbh_in", CanonValue::str(format_exact_decimal(self.dbh_in))),
            ("species", self.species.to_value()),
        ];
        if let Some(age) = self.age_at_dbh_y {
            pairs.push(("age_at_dbh_y", age.to_value()));
        }
        if let Some(ht) = self.ht_ft {
            pairs.push(("ht_ft", CanonValue::str(format_exact_decimal(ht))));
        }
        obj(pairs)
    }

    fn from_value(value: &CanonValue) -> Result<Self, CanonicalError> {
        let entries = value
            .as_object()
            .ok_or_else(|| CanonicalError::new(0, "TallyTree must be an object"))?;
        for (k, _) in entries {
            if !matches!(k.as_str(), "age_at_dbh_y" | "dbh_in" | "ht_ft" | "species") {
                return Err(CanonicalError::new(0, format!("unknown TallyTree key `{k}`")));
            }
        }
        let species = SpeciesCode::from_value(
            value
                .get("species")
                .ok_or_else(|| CanonicalError::new(0, "missing TallyTree.species"))?,
        )?;
        let dbh_str = String::from_value(
            value
                .get("dbh_in")
                .ok_or_else(|| CanonicalError::new(0, "missing TallyTree.dbh_in"))?,
        )?;
        let dbh_in =
            parse_decimal_exact(&dbh_str, UNIT_INCH).map_err(|m| CanonicalError::new(0, m))?;
        let ht_ft = match value.get("ht_ft") {
            None => None,
            Some(v) => {
                let s = String::from_value(v)?;
                Some(parse_decimal_exact(&s, UNIT_FOOT).map_err(|m| CanonicalError::new(0, m))?)
            }
        };
        let age_at_dbh_y = match value.get("age_at_dbh_y") {
            None => None,
            Some(v) => Some(u16::from_value(v)?),
        };
        Ok(Self {
            species,
            dbh_in,
            ht_ft,
            age_at_dbh_y,
        })
    }
}

/// Canonical P-8 cruise tally: array of points in cruise order, each `Some(trees)` sorted by
/// `(species, dbh_in, ht_ft)` or `None` when a point was unvisited (e.g., MNAR; never coerced to
/// an empty zero-count point; `B3D-WP-05a-60`, `B3D-WP-05a-63`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CruiseTally {
    pub points: Vec<Option<Vec<TallyTree>>>,
}

impl CruiseTally {
    /// Sort each visited point's trees into canonical `(species, dbh_in, ht_ft)` order.
    pub fn sorted(mut self) -> Self {
        for pt in self.points.iter_mut().flatten() {
            pt.sort_by(TallyTree::cmp_canonical);
        }
        self
    }

    fn validate_sorted(&self) -> Result<(), CanonicalError> {
        for pt in self.points.iter().flatten() {
            for pair in pt.windows(2) {
                if pair[0].cmp_canonical(&pair[1]) == std::cmp::Ordering::Greater {
                    return Err(CanonicalError::new(
                        0,
                        "CruiseTally point trees must be sorted by (species, dbh_in, ht_ft)",
                    ));
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        self.validate_sorted()
            .map_err(|_| ref_218("growth.measurements.tally.unsorted"))?;
        canonical::to_bytes(self).map_err(|_| ref_218("growth.measurements.tally.encode"))
    }

    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let tally: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref_218("growth.measurements.tally.decode"))?;
        tally
            .validate_sorted()
            .map_err(|_| ref_218("growth.measurements.tally.unsorted"))?;
        Ok(tally)
    }

    /// Verify `hash_bytes(bytes) == expected.0` and decode canonical P-8 bytes.
    #[allow(clippy::result_large_err)]
    pub fn decode_checked(expected: TallyRef, bytes: &[u8]) -> Result<Self, Refusal> {
        if hash_bytes(bytes).0 != expected.0.0 {
            return Err(ref_218("growth.measurements.tally.digest_mismatch"));
        }
        Self::from_p8_bytes(bytes)
    }

    /// Plain BLAKE3 digest of canonical P-8 bytes (`B3D-WP-05a-60`, `B3D-WP-02b-14`).
    #[allow(clippy::result_large_err)]
    pub fn content_digest(&self) -> Result<TallyRef, Refusal> {
        Ok(TallyRef(Digest32(hash_bytes(&self.to_p8_bytes()?).0)))
    }
}

impl Canonical for CruiseTally {
    fn to_value(&self) -> CanonValue {
        CanonValue::Array(
            self.points
                .iter()
                .map(|pt| match pt {
                    None => CanonValue::Null,
                    Some(trees) => CanonValue::Array(trees.iter().map(Canonical::to_value).collect()),
                })
                .collect(),
        )
    }

    fn from_value(value: &CanonValue) -> Result<Self, CanonicalError> {
        let arr = value
            .as_array()
            .ok_or_else(|| CanonicalError::new(0, "CruiseTally must be an array of points"))?;
        let mut points = Vec::with_capacity(arr.len());
        for pt in arr {
            if matches!(pt, CanonValue::Null) {
                points.push(None);
            } else {
                let t_arr = pt
                    .as_array()
                    .ok_or_else(|| CanonicalError::new(0, "CruiseTally point must be array or null"))?;
                let trees = t_arr
                    .iter()
                    .map(TallyTree::from_value)
                    .collect::<Result<Vec<_>, _>>()?;
                points.push(Some(trees));
            }
        }
        let tally = Self { points };
        tally.validate_sorted()?;
        Ok(tally)
    }
}

/// One bucked log segment inside a [`HarvesterStem`] (`B3D-WP-05a-60`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StemLog {
    pub length_ft: ExactQty,
    pub small_end_in: ExactQty,
}

impl Canonical for StemLog {
    fn to_value(&self) -> CanonValue {
        obj([
            ("length_ft", CanonValue::str(format_exact_decimal(self.length_ft))),
            (
                "small_end_in",
                CanonValue::str(format_exact_decimal(self.small_end_in)),
            ),
        ])
    }

    fn from_value(value: &CanonValue) -> Result<Self, CanonicalError> {
        require_fields(value, &["length_ft", "small_end_in"])?;
        let l = String::from_value(value.get("length_ft").expect("required"))?;
        let d = String::from_value(value.get("small_end_in").expect("required"))?;
        Ok(Self {
            length_ft: parse_decimal_exact(&l, UNIT_FOOT).map_err(|m| CanonicalError::new(0, m))?,
            small_end_in: parse_decimal_exact(&d, UNIT_INCH)
                .map_err(|m| CanonicalError::new(0, m))?,
        })
    }
}

/// One harvester head stem record (`B3D-WP-05a-60`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvesterStem {
    pub stem: u32,
    pub species: SpeciesCode,
    pub dbh_in: ExactQty,
    pub length_ft: ExactQty,
    pub logs: Vec<StemLog>,
}

impl Canonical for HarvesterStem {
    fn to_value(&self) -> CanonValue {
        obj([
            ("dbh_in", CanonValue::str(format_exact_decimal(self.dbh_in))),
            (
                "length_ft",
                CanonValue::str(format_exact_decimal(self.length_ft)),
            ),
            (
                "logs",
                CanonValue::Array(self.logs.iter().map(Canonical::to_value).collect()),
            ),
            ("species", self.species.to_value()),
            ("stem", self.stem.to_value()),
        ])
    }

    fn from_value(value: &CanonValue) -> Result<Self, CanonicalError> {
        require_fields(value, &["dbh_in", "length_ft", "logs", "species", "stem"])?;
        let d = String::from_value(value.get("dbh_in").expect("required"))?;
        let l = String::from_value(value.get("length_ft").expect("required"))?;
        let raw_logs = value
            .get("logs")
            .and_then(CanonValue::as_array)
            .ok_or_else(|| CanonicalError::new(0, "HarvesterStem.logs must be an array"))?;
        let logs = raw_logs
            .iter()
            .map(StemLog::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            stem: u32::from_value(value.get("stem").expect("required"))?,
            species: SpeciesCode::from_value(value.get("species").expect("required"))?,
            dbh_in: parse_decimal_exact(&d, UNIT_INCH).map_err(|m| CanonicalError::new(0, m))?,
            length_ft: parse_decimal_exact(&l, UNIT_FOOT).map_err(|m| CanonicalError::new(0, m))?,
            logs,
        })
    }
}

/// Canonical P-8 array of harvester stem records hashed with plain BLAKE3 (`B3D-WP-05a-60`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StemFile {
    pub stems: Vec<HarvesterStem>,
}

impl StemFile {
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::to_bytes(self).map_err(|_| ref_218("growth.measurements.stems.encode"))
    }

    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|_| ref_218("growth.measurements.stems.decode"))
    }

    /// Verify `hash_bytes(bytes) == expected.0` and decode canonical P-8 bytes.
    #[allow(clippy::result_large_err)]
    pub fn decode_checked(expected: ContentHash, bytes: &[u8]) -> Result<Self, Refusal> {
        if hash_bytes(bytes).0 != expected.0 {
            return Err(ref_218("growth.measurements.stems.digest_mismatch"));
        }
        Self::from_p8_bytes(bytes)
    }

    /// Plain BLAKE3 digest of canonical P-8 bytes (`B3D-WP-05a-60`, `B3D-WP-02b-14`).
    #[allow(clippy::result_large_err)]
    pub fn content_digest(&self) -> Result<ContentHash, Refusal> {
        Ok(Digest32(hash_bytes(&self.to_p8_bytes()?).0))
    }
}

impl Canonical for StemFile {
    fn to_value(&self) -> CanonValue {
        CanonValue::Array(self.stems.iter().map(Canonical::to_value).collect())
    }

    fn from_value(value: &CanonValue) -> Result<Self, CanonicalError> {
        let arr = value
            .as_array()
            .ok_or_else(|| CanonicalError::new(0, "StemFile must be a JSON array"))?;
        let stems = arr
            .iter()
            .map(HarvesterStem::from_value)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { stems })
    }
}
