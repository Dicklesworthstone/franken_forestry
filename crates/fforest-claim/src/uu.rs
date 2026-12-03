//! Unknown-unknown accounting terms (§7.4), FMT-REFCLASS-1 registry loaders and
//! §10.6 catch-all floor debit arithmetic (BD-044 declaration + BD-048 checks).
//!
//! `NotStated`, `FlipMargin`, and `FlipBound` are declared in S0
//! `fforest-core::units` (BD-042; B3D-WP-01a-40). `UuTerm` is declared
//! data-only with its FMT-CLAIM-2 declaration-order tags here (BD-044;
//! B3D-WP-01a-47). This module owns all checks, the FMT-REFCLASS-1 registry
//! (`registries/refclass.toml`), `FloorTable`, `catch_all_debit`, and P-8 reads
//! for the `claim refclass` verbs (BD-048; B3D-WP-01b-01/-02/-03).
//!
//! `NotStated` carries no numeric conversion:
//!
//! ```compile_fail
//! use fforest_core::ids::Digest32;
//! use fforest_core::units::{ExactQty, FlipBound, FlipMargin, MeasUnit};
//! let flip = FlipMargin::new(Digest32([0; 32]), ExactQty::new(10, 0, MeasUnit(11)), FlipBound::Unbounded);
//! let _x: f64 = flip.p().into();
//! ```
//!
//! ```compile_fail
//! use fforest_core::ids::Digest32;
//! use fforest_core::units::{ExactQty, FlipBound, FlipMargin, MeasUnit};
//! let flip = FlipMargin::new(Digest32([0; 32]), ExactQty::new(10, 0, MeasUnit(11)), FlipBound::Unbounded);
//! let _x = flip.p() as f64;
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fforest_core::{
    canonical::{self, Canonical, Error as CanonError, Value, obj, require_fields, variant},
    ids::{Digest32, JustificationId, RefClassId},
    refusal::{ExitCode, REF_110, REF_218, Refusal, RefusalCode, VerbTable},
    registry::{self, SubsetViolation, Table, Value as TomlValue},
    units::{ExactQty, FlipMargin, MeasUnit, Ratio},
};

use crate::claim::interval::compare_decimal;
use crate::measurand::MeasurandFamily;

/// Valid `MeasurandFamily` tag strings for `[[uu_floor]]` rows (B3D-WP-01b-01).
pub const MEASURAND_FAMILY_TAGS: [&str; 5] = [
    "World",
    "Contract",
    "Counterfactual",
    "PopulationEffect",
    "ModelContrast",
];

/// Return the §7.4 `MeasurandFamily` variant tag string.
pub const fn measurand_family_tag(family: &MeasurandFamily) -> &'static str {
    match family {
        MeasurandFamily::World => "World",
        MeasurandFamily::Contract { .. } => "Contract",
        MeasurandFamily::Counterfactual { .. } => "Counterfactual",
        MeasurandFamily::PopulationEffect { .. } => "PopulationEffect",
        MeasurandFamily::ModelContrast { .. } => "ModelContrast",
    }
}

/// DESIGN default catch-all floor `h_min = 1/20` (0.05) when a family has no `[[uu_floor]]` row.
pub fn default_h_min() -> Ratio {
    Ratio::new(1, 20).expect("1/20 is valid")
}

/// Unknown-unknown accounting term (plan §7.4, data-only in BD-044).
///
/// Declaration-order FMT-CLAIM-2 tags:
/// - `0`: `RefClass`
/// - `1`: `CatchAll`
/// - `2`: `FlipMargin`
/// - `3`: `NotDecisionRelevant`
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UuTerm {
    RefClass { class: RefClassId, eps: Ratio },
    CatchAll { h0: Ratio },
    FlipMargin(FlipMargin),
    NotDecisionRelevant { why: JustificationId },
}

impl Canonical for UuTerm {
    fn to_value(&self) -> Value {
        match self {
            Self::RefClass { class, eps } => variant(
                "RefClass",
                obj([("class", class.to_value()), ("eps", eps.to_value())]),
            ),
            Self::CatchAll { h0 } => variant("CatchAll", obj([("h0", h0.to_value())])),
            Self::FlipMargin(fm) => variant("FlipMargin", fm.to_value()),
            Self::NotDecisionRelevant { why } => {
                variant("NotDecisionRelevant", obj([("why", why.to_value())]))
            }
        }
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        let fields = v
            .as_object()
            .filter(|f| f.len() == 1)
            .ok_or_else(|| CanonError::new(0, "UuTerm must be a one-key variant object"))?;
        match fields[0].0.as_str() {
            "RefClass" => {
                let p = &fields[0].1;
                require_fields(p, &["class", "eps"])?;
                Ok(Self::RefClass {
                    class: RefClassId::from_value(p.get("class").expect("checked"))?,
                    eps: Ratio::from_value(p.get("eps").expect("checked"))?,
                })
            }
            "CatchAll" => {
                let p = &fields[0].1;
                require_fields(p, &["h0"])?;
                Ok(Self::CatchAll {
                    h0: Ratio::from_value(p.get("h0").expect("checked"))?,
                })
            }
            "FlipMargin" => Ok(Self::FlipMargin(FlipMargin::from_value(&fields[0].1)?)),
            "NotDecisionRelevant" => {
                let p = &fields[0].1;
                require_fields(p, &["why"])?;
                Ok(Self::NotDecisionRelevant {
                    why: JustificationId::from_value(p.get("why").expect("checked"))?,
                })
            }
            _ => Err(CanonError::new(0, "unknown UuTerm variant")),
        }
    }
}

/// Format an `ExactQty` as a unique canonical string `<decimal>@u<unit_id>`.
///
/// Examples: `ExactQty::new(-15, 2, MeasUnit(21))` -> `"-0.15@u21"`,
/// `ExactQty::new(0, 0, MeasUnit(11))` -> `"0@u11"`.
pub fn format_exact_qty(q: &ExactQty) -> String {
    let neg = q.mantissa < 0;
    let abs_digits = q.mantissa.unsigned_abs().to_string();
    let scale = usize::from(q.scale);
    let decimal = if scale == 0 {
        if neg {
            format!("-{abs_digits}")
        } else {
            abs_digits
        }
    } else if abs_digits.len() <= scale {
        let zeros = "0".repeat(scale - abs_digits.len());
        if neg {
            format!("-0.{zeros}{abs_digits}")
        } else {
            format!("0.{zeros}{abs_digits}")
        }
    } else {
        let split = abs_digits.len() - scale;
        let (int_part, frac_part) = abs_digits.split_at(split);
        if neg {
            format!("-{int_part}.{frac_part}")
        } else {
            format!("{int_part}.{frac_part}")
        }
    };
    format!("{decimal}@u{}", q.unit.0)
}

/// Parse a canonical `<decimal>@u<unit_id>` `ExactQty` string. Rejects NaN, inf,
/// scientific notation, leading `+`, negative zero, leading zeros, or non-canonical forms.
pub fn parse_exact_qty(s: &str) -> Result<ExactQty, CanonError> {
    let (dec, unit_str) = s
        .split_once("@u")
        .ok_or_else(|| CanonError::new(0, "ExactQty string must have '@u<unit>' suffix"))?;
    if unit_str.is_empty()
        || !unit_str.bytes().all(|b| b.is_ascii_digit())
        || (unit_str.len() > 1 && unit_str.starts_with('0'))
    {
        return Err(CanonError::new(0, "invalid canonical ExactQty unit id"));
    }
    let unit_id: u32 = unit_str
        .parse()
        .map_err(|_| CanonError::new(0, "ExactQty unit id out of u32 range"))?;

    let (neg, body) = match dec.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, dec),
    };
    if body.is_empty() || body.starts_with('+') {
        return Err(CanonError::new(0, "invalid ExactQty sign or empty body"));
    }
    let (int_part, frac_part) = match body.split_once('.') {
        Some((i, f)) => {
            if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
                return Err(CanonError::new(0, "invalid ExactQty fractional digits"));
            }
            (i, Some(f))
        }
        None => (body, None),
    };
    if int_part.is_empty()
        || !int_part.bytes().all(|b| b.is_ascii_digit())
        || (int_part.len() > 1 && int_part.starts_with('0'))
    {
        return Err(CanonError::new(0, "invalid ExactQty integer digits"));
    }
    let scale = match frac_part {
        Some(f) => u8::try_from(f.len())
            .map_err(|_| CanonError::new(0, "ExactQty scale exceeds u8::MAX"))?,
        None => 0,
    };
    let mut digits = String::with_capacity(int_part.len() + usize::from(scale));
    digits.push_str(int_part);
    if let Some(f) = frac_part {
        digits.push_str(f);
    }
    let trimmed = digits.trim_start_matches('0');
    let mantissa: i128 = if trimmed.is_empty() {
        if neg {
            return Err(CanonError::new(0, "negative zero ExactQty is noncanonical"));
        }
        0
    } else if neg {
        format!("-{trimmed}")
            .parse::<i128>()
            .map_err(|_| CanonError::new(0, "ExactQty mantissa out of i128 range"))?
    } else {
        trimmed
            .parse::<i128>()
            .map_err(|_| CanonError::new(0, "ExactQty mantissa out of i128 range"))?
    };
    let out = ExactQty::new(mantissa, scale, MeasUnit(unit_id));
    if format_exact_qty(&out) != s {
        return Err(CanonError::new(0, "noncanonical ExactQty string spelling"));
    }
    Ok(out)
}

/// One `[[refclass]]` row in FMT-REFCLASS-1 (`registries/refclass.toml`, §7.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefClassRow {
    pub id: RefClassId,
    pub vintage: String,
    pub owner: String,
    pub measurand: Digest32,
    pub population: Digest32,
    pub source: Digest32,
    pub n: u64,
    /// q05, q50, q95 of realized − predicted, finite, single unit, non-decreasing.
    pub error_q: [ExactQty; 3],
    /// Canonical lowest-terms ratio with `0 < eps < 1`.
    pub eps: Ratio,
}

impl RefClassRow {
    pub fn validate(&self) -> Result<(), CanonError> {
        RefClassId::from_value(&self.id.to_value())?;
        if self.vintage.is_empty() || self.vintage.chars().any(char::is_control) {
            return Err(CanonError::new(0, "RefClassRow.vintage must be nonempty"));
        }
        if self.owner.is_empty() || self.owner.chars().any(char::is_control) {
            return Err(CanonError::new(0, "RefClassRow.owner must be nonempty"));
        }
        let [q05, q50, q95] = self.error_q;
        if q05.unit != q50.unit || q50.unit != q95.unit {
            return Err(CanonError::new(
                0,
                "RefClassRow.error_q entries must share one MeasUnit",
            ));
        }
        if compare_decimal(q05, q50).is_gt() || compare_decimal(q50, q95).is_gt() {
            return Err(CanonError::new(
                0,
                "RefClassRow.error_q must be non-decreasing (q05 <= q50 <= q95)",
            ));
        }
        if !(self.eps > Ratio::ZERO && self.eps < Ratio::ONE) {
            return Err(CanonError::new(
                0,
                "RefClassRow.eps must satisfy 0 < eps < 1",
            ));
        }
        Ok(())
    }
}

impl Canonical for RefClassRow {
    fn to_value(&self) -> Value {
        obj([
            ("eps", self.eps.to_value()),
            (
                "error_q",
                Value::Array(
                    self.error_q
                        .iter()
                        .map(|q| Value::str(format_exact_qty(q)))
                        .collect(),
                ),
            ),
            ("id", self.id.to_value()),
            ("measurand", self.measurand.to_value()),
            ("n", self.n.to_value()),
            ("owner", self.owner.to_value()),
            ("population", self.population.to_value()),
            ("source", self.source.to_value()),
            ("vintage", self.vintage.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, CanonError> {
        require_fields(
            v,
            &[
                "eps",
                "error_q",
                "id",
                "measurand",
                "n",
                "owner",
                "population",
                "source",
                "vintage",
            ],
        )?;
        let q_arr = v
            .get("error_q")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 3)
            .ok_or_else(|| CanonError::new(0, "RefClassRow.error_q must be a 3-element array"))?;
        let parse_q = |elem: &Value| -> Result<ExactQty, CanonError> {
            let s = elem
                .as_str()
                .ok_or_else(|| CanonError::new(0, "error_q element must be ExactQty string"))?;
            parse_exact_qty(s)
        };
        let row = Self {
            id: RefClassId::from_value(v.get("id").expect("checked"))?,
            vintage: String::from_value(v.get("vintage").expect("checked"))?,
            owner: String::from_value(v.get("owner").expect("checked"))?,
            measurand: Digest32::from_value(v.get("measurand").expect("checked"))?,
            population: Digest32::from_value(v.get("population").expect("checked"))?,
            source: Digest32::from_value(v.get("source").expect("checked"))?,
            n: u64::from_value(v.get("n").expect("checked"))?,
            error_q: [
                parse_q(&q_arr[0])?,
                parse_q(&q_arr[1])?,
                parse_q(&q_arr[2])?,
            ],
            eps: Ratio::from_value(v.get("eps").expect("checked"))?,
        };
        row.validate()?;
        Ok(row)
    }
}

/// One `[[uu_floor]]` row in FMT-REFCLASS-1 (`registries/refclass.toml`, B3D-WP-01b-01).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UuFloorRow {
    pub family: String,
    pub h_min: Ratio,
}

impl UuFloorRow {
    pub fn validate(&self) -> Result<(), CanonError> {
        if !MEASURAND_FAMILY_TAGS.contains(&self.family.as_str()) {
            return Err(CanonError::new(0, "unknown MeasurandFamily tag in uu_floor"));
        }
        let min_floor = default_h_min();
        if !(self.h_min >= min_floor && self.h_min < Ratio::ONE) {
            return Err(CanonError::new(
                0,
                "uu_floor h_min must lie in [1/20, 1)",
            ));
        }
        Ok(())
    }
}

/// Error returned by [`RefClassRegistry::load`] and [`FloorTable::load`].
///
/// Any failure rejects the whole file atomically:
/// - TOML outside the §30.6 subset refuses `FFOREST-REF-527` (exit 8);
/// - malformed rows, duplicates, or noncanonical spellings refuse `FFOREST-REF-218` (exit 8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RefClassLoadError {
    Subset(SubsetViolation),
    InvalidData(Refusal),
}

impl RefClassLoadError {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::Subset(v) => RefusalCode(v.code),
            Self::InvalidData(r) => r.code(),
        }
    }

    pub fn exit(&self) -> ExitCode {
        match self {
            Self::Subset(_) => ExitCode(registry::EXIT_CODE as u8),
            Self::InvalidData(r) => r.exit(),
        }
    }
}

impl fmt::Display for RefClassLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Subset(v) => write!(f, "{v}"),
            Self::InvalidData(r) => write!(f, "{r}"),
        }
    }
}

impl std::error::Error for RefClassLoadError {}

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("fixed 218 refusal")
}

fn parse_toml_ratio(s: &str) -> Result<Ratio, Refusal> {
    let r: Ratio = s.parse().map_err(|_| ref218("refclass.toml.ratio"))?;
    if r.to_string() != s {
        return Err(ref218("refclass.toml.ratio.noncanonical"));
    }
    Ok(r)
}

fn req_str<'a>(t: &'a Table, key: &str) -> Result<&'a str, Refusal> {
    match t.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        _ => Err(ref218("refclass.toml.field")),
    }
}

fn req_u64(t: &Table, key: &str) -> Result<u64, Refusal> {
    match t.get(key) {
        Some(TomlValue::Int(n)) if *n >= 0 => Ok(*n as u64),
        _ => Err(ref218("refclass.toml.n")),
    }
}

fn parse_refclass_table(t: &Table) -> Result<RefClassRow, Refusal> {
    const KEYS: [&str; 9] = [
        "id",
        "vintage",
        "owner",
        "measurand",
        "population",
        "source",
        "n",
        "error_q",
        "eps",
    ];
    if t.entries.len() != KEYS.len() {
        return Err(ref218("refclass.toml.row_fields"));
    }
    for (k, _) in &t.entries {
        if !KEYS.contains(&k.as_str()) {
            return Err(ref218("refclass.toml.unknown_field"));
        }
    }
    let id = RefClassId::new(req_str(t, "id")?).map_err(|_| ref218("refclass.toml.id"))?;
    let vintage = req_str(t, "vintage")?.to_owned();
    let owner = req_str(t, "owner")?.to_owned();
    let measurand = Digest32::from_hex_full(req_str(t, "measurand")?)
        .map_err(|_| ref218("refclass.toml.measurand"))?;
    let population = Digest32::from_hex_full(req_str(t, "population")?)
        .map_err(|_| ref218("refclass.toml.population"))?;
    let source =
        Digest32::from_hex_full(req_str(t, "source")?).map_err(|_| ref218("refclass.toml.source"))?;
    let n = req_u64(t, "n")?;
    let q_vals = match t.get("error_q") {
        Some(TomlValue::Array(arr)) if arr.len() == 3 => arr,
        _ => return Err(ref218("refclass.toml.error_q")),
    };
    let parse_q = |v: &TomlValue| -> Result<ExactQty, Refusal> {
        let TomlValue::Str(s) = v else {
            return Err(ref218("refclass.toml.error_q"));
        };
        parse_exact_qty(s).map_err(|_| ref218("refclass.toml.error_q"))
    };
    let error_q = [
        parse_q(&q_vals[0])?,
        parse_q(&q_vals[1])?,
        parse_q(&q_vals[2])?,
    ];
    let eps = parse_toml_ratio(req_str(t, "eps")?)?;
    let row = RefClassRow {
        id,
        vintage,
        owner,
        measurand,
        population,
        source,
        n,
        error_q,
        eps,
    };
    row.validate().map_err(|_| ref218("refclass.toml.row"))?;
    Ok(row)
}

fn parse_floor_table(t: &Table) -> Result<UuFloorRow, Refusal> {
    const KEYS: [&str; 2] = ["family", "h_min"];
    if t.entries.len() != KEYS.len() {
        return Err(ref218("refclass.toml.uu_floor.fields"));
    }
    for (k, _) in &t.entries {
        if !KEYS.contains(&k.as_str()) {
            return Err(ref218("refclass.toml.uu_floor.unknown_field"));
        }
    }
    let family = req_str(t, "family")?.to_owned();
    let h_min = parse_toml_ratio(req_str(t, "h_min")?)?;
    let row = UuFloorRow { family, h_min };
    row.validate()
        .map_err(|_| ref218("refclass.toml.uu_floor.row"))?;
    Ok(row)
}

fn parse_refclass_document(
    bytes: &[u8],
) -> Result<(Vec<RefClassRow>, BTreeMap<String, Ratio>), RefClassLoadError> {
    let doc = registry::parse("registries/refclass.toml", bytes)
        .map_err(RefClassLoadError::Subset)?;
    for (key, _) in &doc.root.entries {
        if key != "refclass" && key != "uu_floor" {
            return Err(RefClassLoadError::InvalidData(ref218(
                "refclass.toml.unknown_top_key",
            )));
        }
    }
    let mut rows = Vec::new();
    let mut seen_ids = BTreeSet::new();
    if let Some(val) = doc.root.get("refclass") {
        let TomlValue::Array(arr) = val else {
            return Err(RefClassLoadError::InvalidData(ref218(
                "refclass.toml.refclass_not_array",
            )));
        };
        for item in arr {
            let TomlValue::Table(tbl) = item else {
                return Err(RefClassLoadError::InvalidData(ref218(
                    "refclass.toml.refclass_not_table",
                )));
            };
            let row = parse_refclass_table(tbl).map_err(RefClassLoadError::InvalidData)?;
            if !seen_ids.insert(row.id.clone()) {
                return Err(RefClassLoadError::InvalidData(ref218(
                    "refclass.toml.duplicate_id",
                )));
            }
            rows.push(row);
        }
    }
    rows.sort_by(|a, b| a.id.cmp(&b.id));

    let mut floors = BTreeMap::new();
    if let Some(val) = doc.root.get("uu_floor") {
        let TomlValue::Array(arr) = val else {
            return Err(RefClassLoadError::InvalidData(ref218(
                "refclass.toml.uu_floor_not_array",
            )));
        };
        for item in arr {
            let TomlValue::Table(tbl) = item else {
                return Err(RefClassLoadError::InvalidData(ref218(
                    "refclass.toml.uu_floor_not_table",
                )));
            };
            let row = parse_floor_table(tbl).map_err(RefClassLoadError::InvalidData)?;
            if floors.insert(row.family, row.h_min).is_some() {
                return Err(RefClassLoadError::InvalidData(ref218(
                    "refclass.toml.uu_floor.duplicate_family",
                )));
            }
        }
    }
    Ok((rows, floors))
}

/// Validated `[[refclass]]` registry (FMT-REFCLASS-1, sorted ascending by `id`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RefClassRegistry {
    rows: Vec<RefClassRow>,
}

impl RefClassRegistry {
    /// Load from `registries/refclass.toml` bytes. Whole-file atomic validation:
    /// subset violations refuse `527`; any bad row refuses `218`.
    pub fn load(bytes: &[u8]) -> Result<Self, RefClassLoadError> {
        let (rows, _) = parse_refclass_document(bytes)?;
        Ok(Self { rows })
    }

    pub fn list(&self) -> &[RefClassRow] {
        &self.rows
    }

    pub fn get(&self, id: &RefClassId) -> Option<&RefClassRow> {
        self.rows
            .binary_search_by(|r| r.id.cmp(id))
            .ok()
            .map(|idx| &self.rows[idx])
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Validated `[[uu_floor]]` table (B3D-WP-01b-01; default `1/20` for unlisted families).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FloorTable {
    floors: BTreeMap<String, Ratio>,
}

impl FloorTable {
    /// Load from `registries/refclass.toml` bytes. Whole-file atomic validation:
    /// subset violations refuse `527`; any bad row refuses `218`.
    pub fn load(bytes: &[u8]) -> Result<Self, RefClassLoadError> {
        let (_, floors) = parse_refclass_document(bytes)?;
        Ok(Self { floors })
    }

    /// Return the registered `h_min` for `family_tag`, or `1/20` when absent.
    pub fn h_min(&self, family_tag: &str) -> Ratio {
        self.floors
            .get(family_tag)
            .copied()
            .unwrap_or_else(default_h_min)
    }

    pub fn rows(&self) -> Vec<UuFloorRow> {
        self.floors
            .iter()
            .map(|(family, &h_min)| UuFloorRow {
                family: family.clone(),
                h_min,
            })
            .collect()
    }
}

/// §10.6 exact rational catch-all debit: `h0 − (h0 − h_min)/2 == (h0 + h_min)/2`.
/// Refuses `FFOREST-REF-490` if `h0 < h_min`, `h0 >= 1`, `h_min < 1/20`, or `h_min >= 1`.
pub fn catch_all_debit(h0: &Ratio, h_min: &Ratio) -> Result<Ratio, Refusal> {
    let floor_bound = default_h_min();
    if *h_min < floor_bound || *h_min >= Ratio::ONE || *h0 < *h_min || *h0 >= Ratio::ONE {
        return Err(
            Refusal::unbudgeted_unknowns("debit_below_floor", "World", VerbTable::embedded())
                .expect("fixed 490 refusal"),
        );
    }
    // Exact wide rational (h0 + h_min) / 2.
    let num = i128::from(h0.num())
        .checked_mul(i128::from(h_min.den()))
        .and_then(|a| {
            i128::from(h_min.num())
                .checked_mul(i128::from(h0.den()))
                .and_then(|b| a.checked_add(b))
        })
        .ok_or_else(|| {
            Refusal::unbudgeted_unknowns("debit_below_floor", "World", VerbTable::embedded())
                .expect("fixed 490 refusal")
        })?;
    let den = u128::from(h0.den())
        .checked_mul(u128::from(h_min.den()))
        .and_then(|d| d.checked_mul(2))
        .ok_or_else(|| {
            Refusal::unbudgeted_unknowns("debit_below_floor", "World", VerbTable::embedded())
                .expect("fixed 490 refusal")
        })?;
    let g = gcd_u128(num.unsigned_abs(), den);
    let r_num = i64::try_from(num / (g as i128)).map_err(|_| {
        Refusal::unbudgeted_unknowns("debit_below_floor", "World", VerbTable::embedded())
            .expect("fixed 490 refusal")
    })?;
    let r_den = u64::try_from(den / g).map_err(|_| {
        Refusal::unbudgeted_unknowns("debit_below_floor", "World", VerbTable::embedded())
            .expect("fixed 490 refusal")
    })?;
    let next = Ratio::from_parts(r_num, r_den).map_err(|_| {
        Refusal::unbudgeted_unknowns("debit_below_floor", "World", VerbTable::embedded())
            .expect("fixed 490 refusal")
    })?;
    if next < *h_min {
        return Err(
            Refusal::unbudgeted_unknowns("debit_below_floor", "World", VerbTable::embedded())
                .expect("fixed 490 refusal"),
        );
    }
    Ok(next)
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// P-8 JSON array of all registered `RefClassRow`s (for `fforest claim refclass list`).
pub fn refclass_list_json(reg: &RefClassRegistry) -> Vec<u8> {
    canonical::to_bytes(&reg.rows).expect("validated RefClassRegistry rows always encode")
}

/// P-8 JSON of a single `RefClassRow` (for `fforest claim refclass show`).
/// Unknown id refuses `FFOREST-REF-110` (exit 2).
pub fn refclass_show_json(reg: &RefClassRegistry, id: &RefClassId) -> Result<Vec<u8>, Refusal> {
    let Some(row) = reg.get(id) else {
        return Err(Refusal::at(REF_110, "claim.refclass.id").expect("fixed 110 refusal"));
    };
    canonical::to_bytes(row).map_err(|_| ref218("claim.refclass.row"))
}

#[cfg(test)]
mod types_check {
    use super::*;
    use crate::claim::{Claim, TransformCap, codec, tests::sample_draft};
    use fforest_core::{
        data_contract::LicenceTier,
        ids::{ClaimId, Digest32, Sha256, Url},
        snapshot::DocRef,
        units::{EvidenceClass, ExactQty, FlipBound, FlipMargin, MeasUnit, NotStated},
    };

    fn roundtrip_body_with_uu(uu: UuTerm) -> UuTerm {
        let mut draft = sample_draft(MeasUnit(11));
        draft.uu = Some(uu);
        let cap = TransformCap::assertion(draft.provenance.transform());
        let claim = Claim::new(draft, &[], cap).unwrap();
        let bytes = codec::encode_v2(&claim).unwrap();
        let decoded = codec::decode(&bytes).unwrap();
        let codec::DecodedClaim::V2(c2) = decoded else {
            panic!("expected V2");
        };
        assert_eq!(c2.id, claim.id);
        c2.uu.expect("uu preserved")
    }

    #[test]
    fn flip_margin_roundtrip_unbounded() {
        let fm = FlipMargin::new(
            Digest32([0xaa; 32]),
            ExactQty::new(125, 2, MeasUnit(11)),
            FlipBound::Unbounded,
        );
        let p8 = canonical::to_bytes(&fm).unwrap();
        assert_eq!(canonical::from_bytes::<FlipMargin>(&p8).unwrap(), fm);
        assert_eq!(
            roundtrip_body_with_uu(UuTerm::FlipMargin(fm.clone())),
            UuTerm::FlipMargin(fm)
        );
    }

    #[test]
    fn flip_margin_roundtrip_bounded() {
        let doc = DocRef::ReferenceOnly {
            sha256: Sha256([0x33; 32]),
            locator: Url::parse("https://example.org/bound.pdf").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        };
        let fm = FlipMargin::new(
            Digest32([0xbb; 32]),
            ExactQty::new(500, 1, MeasUnit(11)),
            FlipBound::Bounded {
                ceiling: ExactQty::new(1000, 1, MeasUnit(11)),
                source: doc,
            },
        );
        let p8 = canonical::to_bytes(&fm).unwrap();
        assert_eq!(canonical::from_bytes::<FlipMargin>(&p8).unwrap(), fm);
        assert_eq!(
            roundtrip_body_with_uu(UuTerm::FlipMargin(fm.clone())),
            UuTerm::FlipMargin(fm)
        );
    }

    #[test]
    fn flip_margin_roundtrip_joint() {
        let proof = Digest32([0x7c; 32]);
        let fm = FlipMargin::new(
            Digest32([0xcc; 32]),
            ExactQty::new(42, 0, MeasUnit(11)),
            FlipBound::Joint { proof },
        );
        let p8 = canonical::to_bytes(&fm).unwrap();
        let dec = canonical::from_bytes::<FlipMargin>(&p8).unwrap();
        assert_eq!(dec, fm);
        assert_eq!(dec.bound(), &FlipBound::Joint { proof });
        assert_eq!(
            roundtrip_body_with_uu(UuTerm::FlipMargin(fm.clone())),
            UuTerm::FlipMargin(fm)
        );
    }

    #[test]
    fn not_stated_is_empty_object() {
        assert_eq!(std::mem::size_of::<NotStated>(), 0);
        assert_eq!(canonical::to_bytes(&NotStated).unwrap(), b"{}");
        assert_eq!(canonical::from_bytes::<NotStated>(b"{}").unwrap(), NotStated);
        let fm = FlipMargin::new(
            Digest32([1; 32]),
            ExactQty::new(5, 0, MeasUnit(11)),
            FlipBound::Unbounded,
        );
        let p8 = std::str::from_utf8(&canonical::to_bytes(&fm).unwrap())
            .unwrap()
            .to_owned();
        assert!(p8.contains("\"p\":{}"));
        let _ = ClaimId(Digest32([0; 32]));
        let _ = EvidenceClass::Assertion;
    }

    #[test]
    fn margin_sign_preserved() {
        let fm = FlipMargin::new(
            Digest32([0xdd; 32]),
            ExactQty::new(-987_654, 3, MeasUnit(11)),
            FlipBound::Unbounded,
        );
        let p8 = canonical::to_bytes(&fm).unwrap();
        let dec = canonical::from_bytes::<FlipMargin>(&p8).unwrap();
        assert_eq!(dec.margin().mantissa, -987_654);
        let UuTerm::FlipMargin(body_fm) = roundtrip_body_with_uu(UuTerm::FlipMargin(fm)) else {
            panic!("expected FlipMargin");
        };
        assert_eq!(body_fm.margin().mantissa, -987_654);
    }

    #[test]
    fn codec_roundtrip_refclass() {
        let term = UuTerm::RefClass {
            class: RefClassId::new("rc-growth-se").unwrap(),
            eps: Ratio::new(1, 20).unwrap(),
        };
        let p8 = canonical::to_bytes(&term).unwrap();
        assert_eq!(canonical::from_bytes::<UuTerm>(&p8).unwrap(), term);
        assert_eq!(roundtrip_body_with_uu(term.clone()), term);
    }

    #[test]
    fn codec_roundtrip_catchall() {
        let term = UuTerm::CatchAll {
            h0: Ratio::new(3, 20).unwrap(),
        };
        let p8 = canonical::to_bytes(&term).unwrap();
        assert_eq!(canonical::from_bytes::<UuTerm>(&p8).unwrap(), term);
        assert_eq!(roundtrip_body_with_uu(term.clone()), term);
    }

    #[test]
    fn codec_roundtrip_flipmargin_joint() {
        let fm = FlipMargin::new(
            Digest32([0x55; 32]),
            ExactQty::new(-12, 1, MeasUnit(11)),
            FlipBound::Joint {
                proof: Digest32([0x99; 32]),
            },
        );
        let term = UuTerm::FlipMargin(fm);
        let p8 = canonical::to_bytes(&term).unwrap();
        assert_eq!(canonical::from_bytes::<UuTerm>(&p8).unwrap(), term);
        assert_eq!(roundtrip_body_with_uu(term.clone()), term);
    }

    #[test]
    fn codec_roundtrip_not_decision_relevant() {
        let why = JustificationId(Digest32([0x44; 32]));
        let term = UuTerm::NotDecisionRelevant { why };
        let p8 = canonical::to_bytes(&term).unwrap();
        assert_eq!(canonical::from_bytes::<UuTerm>(&p8).unwrap(), term);
        assert_eq!(roundtrip_body_with_uu(term.clone()), term);
    }

    #[test]
    fn decode_noncanonical_ratio_218() {
        for bad in [
            br#"{"CatchAll":{"h0":"2/40"}}"#.as_slice(),
            br#"{"CatchAll":{"h0":"0.05"}}"#,
            br#"{"RefClass":{"class":"rc-1","eps":"2/40"}}"#,
            br#"{"RefClass":{"class":"rc-1","eps":"0.05"}}"#,
        ] {
            assert_eq!(canonical::from_bytes::<UuTerm>(bad).unwrap_err().code(), 218);
        }
    }
}

#[cfg(test)]
mod registry_tests {
    use super::*;

    const VALID_TOML: &[u8] = include_bytes!("../../../tests/fixtures/uu/refclass_valid.toml");
    const INVERTED_TOML: &[u8] = include_bytes!("../../../tests/fixtures/uu/refclass_inverted.toml");
    const BAD_EPS_TOML: &[u8] = include_bytes!("../../../tests/fixtures/uu/refclass_bad_eps.toml");
    const EMPTY_TOML: &[u8] = include_bytes!("../../../tests/fixtures/uu/refclass_empty.toml");
    const REPO_REFCLASS: &[u8] = include_bytes!("../../../registries/refclass.toml");

    #[test]
    fn refclass_valid_loads() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        assert_eq!(reg.list().len(), 2);
        assert_eq!(reg.list()[0].id.as_str(), "rc-appraisal-bid-v1");
        assert_eq!(reg.list()[1].id.as_str(), "rc-growth-se-v1");
        assert!(reg.get(&RefClassId::new("rc-growth-se-v1").unwrap()).is_some());

        // Repo registries/refclass.toml loads cleanly in seedless mode.
        let repo_reg = RefClassRegistry::load(REPO_REFCLASS).unwrap();
        assert!(repo_reg.is_empty());
        assert!(RefClassRegistry::load(EMPTY_TOML).unwrap().is_empty());
    }

    #[test]
    fn refclass_inverted_quantiles_218() {
        let err = RefClassRegistry::load(INVERTED_TOML).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);

        // Also q50 > q95 rejected.
        let s = std::str::from_utf8(VALID_TOML)
            .unwrap()
            .replace("[\"-0.15@u21\", \"0.00@u21\", \"0.20@u21\"]", "[\"-0.15@u21\", \"0.25@u21\", \"0.20@u21\"]");
        assert_eq!(RefClassRegistry::load(s.as_bytes()).unwrap_err().code().0, 218);
    }

    #[test]
    fn refclass_nonfinite_error_q_218() {
        for bad in ["NaN@u21", "inf@u21", "-inf@u21"] {
            let s = std::str::from_utf8(VALID_TOML)
                .unwrap()
                .replace("\"0.20@u21\"", &format!("\"{bad}\""));
            let err = RefClassRegistry::load(s.as_bytes()).unwrap_err();
            assert_eq!(err.code().0, 218);
            assert_eq!(err.exit().0, 8);
        }
    }

    #[test]
    fn refclass_eps_noncanonical_218() {
        let err = RefClassRegistry::load(BAD_EPS_TOML).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn refclass_eps_zero_218() {
        let s = std::str::from_utf8(VALID_TOML)
            .unwrap()
            .replace("eps = \"1/20\"", "eps = \"0/1\"");
        let err = RefClassRegistry::load(s.as_bytes()).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn refclass_eps_one_218() {
        let s = std::str::from_utf8(VALID_TOML)
            .unwrap()
            .replace("eps = \"1/20\"", "eps = \"1/1\"");
        let err = RefClassRegistry::load(s.as_bytes()).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn refclass_duplicate_id_218() {
        let s = std::str::from_utf8(VALID_TOML)
            .unwrap()
            .replace("id = \"rc-appraisal-bid-v1\"", "id = \"rc-growth-se-v1\"");
        let err = RefClassRegistry::load(s.as_bytes()).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn refclass_mixed_units_218() {
        let s = std::str::from_utf8(VALID_TOML)
            .unwrap()
            .replace("\"0.20@u21\"", "\"0.20@u11\"");
        let err = RefClassRegistry::load(s.as_bytes()).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn refclass_outside_toml_subset_527() {
        let inline = b"[[refclass]]\nid = \"rc-inline\"\nextra = { a = 1 }\n";
        let err = RefClassRegistry::load(inline).unwrap_err();
        assert_eq!(err.code().0, 527);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn refclass_whole_load_rejected() {
        // First row valid, second row has eps = 1/1 -> whole file fails, nothing loaded.
        let s = std::str::from_utf8(VALID_TOML)
            .unwrap()
            .replace("eps = \"3/50\"", "eps = \"1/1\"");
        assert_eq!(RefClassRegistry::load(s.as_bytes()).unwrap_err().code().0, 218);
    }

    #[test]
    fn refclass_golden() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let row = reg.get(&RefClassId::new("rc-growth-se-v1").unwrap()).unwrap();
        let bytes = refclass_show_json(&reg, &row.id).unwrap();
        let decoded: RefClassRow = canonical::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, *row);
        assert_eq!(canonical::to_bytes(&decoded).unwrap(), bytes);
        let text = std::str::from_utf8(&bytes).unwrap();
        for key in [
            "\"id\":",
            "\"measurand\":",
            "\"population\":",
            "\"n\":",
            "\"error_q\":",
            "\"eps\":",
            "\"source\":",
            "\"vintage\":",
            "\"owner\":",
        ] {
            assert!(text.contains(key), "missing key {key} in {text}");
        }
        // Unknown id refuses 110 exit 2.
        let err = refclass_show_json(&reg, &RefClassId::new("rc-missing").unwrap()).unwrap_err();
        assert_eq!(err.code().0, 110);
        assert_eq!(err.exit().0, 2);
    }
}

#[cfg(test)]
mod floor_tests {
    use super::*;

    const FLOOR_010: &[u8] = include_bytes!("../../../tests/fixtures/uu/uu_floor_010.toml");
    const FLOOR_DUP: &[u8] = include_bytes!("../../../tests/fixtures/uu/uu_floor_dup.toml");

    #[test]
    fn uu_floor_loads() {
        let tbl = FloorTable::load(FLOOR_010).unwrap();
        assert_eq!(tbl.h_min("World"), Ratio::new(1, 10).unwrap());
    }

    #[test]
    fn uu_floor_missing_family_defaults_1_20() {
        let tbl = FloorTable::load(FLOOR_010).unwrap();
        assert_eq!(tbl.h_min("Contract"), Ratio::new(1, 20).unwrap());
        assert_eq!(tbl.h_min("Counterfactual"), Ratio::new(1, 20).unwrap());
    }

    #[test]
    fn uu_floor_duplicate_family_218() {
        let err = FloorTable::load(FLOOR_DUP).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn uu_floor_unknown_tag_218() {
        let bad = b"[[uu_floor]]\nfamily = \"BogusFamily\"\nh_min = \"1/10\"\n";
        let err = FloorTable::load(bad).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn uu_floor_below_1_20_218() {
        let bad = b"[[uu_floor]]\nfamily = \"World\"\nh_min = \"1/25\"\n";
        let err = FloorTable::load(bad).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn uu_floor_one_218() {
        let bad = b"[[uu_floor]]\nfamily = \"World\"\nh_min = \"1/1\"\n";
        let err = FloorTable::load(bad).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn uu_floor_noncanonical_218() {
        let bad = b"[[uu_floor]]\nfamily = \"World\"\nh_min = \"2/20\"\n";
        let err = FloorTable::load(bad).unwrap_err();
        assert_eq!(err.code().0, 218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn uu_floor_outside_subset_527() {
        let bad = b"[[uu_floor]]\nfamily = \"World\"\nh_min = { num = 1, den = 10 }\n";
        let err = FloorTable::load(bad).unwrap_err();
        assert_eq!(err.code().0, 527);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn floor_kat_3_20_at_1_20() {
        let out = catch_all_debit(&Ratio::new(3, 20).unwrap(), &Ratio::new(1, 20).unwrap()).unwrap();
        assert_eq!(out, Ratio::new(1, 10).unwrap());
    }

    #[test]
    fn floor_kat_3_20_at_1_10() {
        let out = catch_all_debit(&Ratio::new(3, 20).unwrap(), &Ratio::new(1, 10).unwrap()).unwrap();
        assert_eq!(out, Ratio::new(1, 8).unwrap());
    }

    #[test]
    fn floor_kat_6_100_at_1_10_490() {
        let err =
            catch_all_debit(&Ratio::new(6, 100).unwrap(), &Ratio::new(1, 10).unwrap()).unwrap_err();
        assert_eq!(err.code().0, 490);
        assert_eq!(err.exit().0, 3);
    }
}
