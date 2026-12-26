//! `FMT-CRS-1` registry loader (`BD-136` Scope §1, `B3D-WP-04-62`, `B3D-WP-04-63`, `B3D-WP-04-94`,
//! `B3D-WP-04-98`).
//!
//! Uses `fforest_core::registry` (§30.6 TOML 1.0.0 subset). Unknown keys or semantic errors refuse
//! `FFOREST-REF-218` (exit 8) naming file, row, and key; looking up a code with no row refuses
//! `FFOREST-REF-132` (exit 3).
//!
//! Note on M0 allowlist: `registries/crs.toml` unlocks at M1 (`registries/allowlist.toml`), so
//! [`INITIAL_CRS_TOML`] embeds the exact initial M1 schema rows here until M1 unlocks the repo-root
//! file and §33 admission fills in the mirrored EPSG Geodetic Parameter Dataset `epsg_version` and
//! `epsg_sha256`.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value as CValue, obj, require_fields,
};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_132, REF_218, Refusal};
use fforest_core::registry::{self, Table, Value as TomlValue};
use fforest_core::units::Ratio;

use crate::vector::{CrsDef, CrsRows};

use super::Direction;

const FMT_CRS_DOMAIN: &str = "FMT-CRS-1";
const FMT_CRS_DEF_DOMAIN: &str = "FMT-CRS-1/def";

fn sanitize_loc_part(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_dot = false;
    for ch in s.chars() {
        let mapped = if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '[' | ']' | ':') {
            ch
        } else if ch == '.' {
            '.'
        } else {
            '_'
        };
        if mapped == '.' {
            if !out.is_empty() && !prev_dot {
                out.push('.');
                prev_dot = true;
            }
        } else {
            out.push(mapped);
            prev_dot = false;
        }
    }
    while out.ends_with('.') {
        out.pop();
    }
    if out.is_empty() {
        "unknown".to_owned()
    } else {
        out
    }
}

pub(crate) fn ref_218(file: &str, row: &str, key: &str) -> Refusal {
    let loc = format!(
        "geo.crs.{}.{}.{}",
        sanitize_loc_part(file),
        sanitize_loc_part(row),
        sanitize_loc_part(key)
    );
    Refusal::at(REF_218, loc).expect("registered REF_218 with sanitized locator")
}

pub(crate) fn ref_132(locator: &str) -> Refusal {
    Refusal::at(REF_132, locator).expect("registered REF_132")
}

/// Kind of CRS row in `FMT-CRS-1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrsKind {
    Geographic2d,
    Projected,
    Vertical,
}

impl CrsKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Geographic2d => "geographic2d",
            Self::Projected => "projected",
            Self::Vertical => "vertical",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "geographic2d" => Some(Self::Geographic2d),
            "projected" => Some(Self::Projected),
            "vertical" => Some(Self::Vertical),
            _ => None,
        }
    }
}

/// Published EPSG axis order for a CRS row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisOrder {
    LatLon,
    EastNorth,
    Up,
}

impl AxisOrder {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LatLon => "lat,lon",
            Self::EastNorth => "east,north",
            Self::Up => "up",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "lat,lon" => Some(Self::LatLon),
            "east,north" => Some(Self::EastNorth),
            "up" => Some(Self::Up),
            _ => None,
        }
    }
}

/// One `[[crs.param]]` or `[[operation.param]]` entry with exact rational representation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamRow {
    pub code: String,
    pub name: String,
    pub value: String,
    pub uom: String,
    /// Exact rational value in degrees (`EPSG:9102`/`EPSG:9110`), metres (`EPSG:9001`), or unity
    /// (`EPSG:9201`).
    pub exact_value: Ratio,
}

impl ParamRow {
    /// Convert exact rational parameter value to IEEE-754 `f64` using single correctly-rounded
    /// division `num / den`.
    pub fn as_f64(&self) -> f64 {
        (self.exact_value.num() as f64) / (self.exact_value.den() as f64)
    }
}

impl Canonical for ParamRow {
    fn to_value(&self) -> CValue {
        obj([
            ("code", self.code.to_value()),
            ("exact_den", self.exact_value.den().to_value()),
            ("exact_num", self.exact_value.num().to_value()),
            ("name", self.name.to_value()),
            ("uom", self.uom.to_value()),
            ("value", self.value.to_value()),
        ])
    }

    fn from_value(value: &CValue) -> Result<Self, CanonicalError> {
        require_fields(value, &["code", "exact_den", "exact_num", "name", "uom", "value"])?;
        let code = String::from_value(
            value
                .get("code")
                .ok_or_else(|| CanonicalError::new(0, "missing code"))?,
        )?;
        let name = String::from_value(
            value
                .get("name")
                .ok_or_else(|| CanonicalError::new(0, "missing name"))?,
        )?;
        let raw_value = String::from_value(
            value
                .get("value")
                .ok_or_else(|| CanonicalError::new(0, "missing value"))?,
        )?;
        let uom = String::from_value(
            value
                .get("uom")
                .ok_or_else(|| CanonicalError::new(0, "missing uom"))?,
        )?;
        let exact_num = i64::from_value(
            value
                .get("exact_num")
                .ok_or_else(|| CanonicalError::new(0, "missing exact_num"))?,
        )?;
        let exact_den_u64 = u64::from_value(
            value
                .get("exact_den")
                .ok_or_else(|| CanonicalError::new(0, "missing exact_den"))?,
        )?;
        let exact_den = i64::try_from(exact_den_u64)
            .map_err(|_| CanonicalError::new(0, "exact_den out of range"))?;
        let exact_value = Ratio::new(exact_num, exact_den)
            .map_err(|_| CanonicalError::new(0, "invalid exact_value ratio"))?;
        Ok(Self {
            code,
            name,
            value: raw_value,
            uom,
            exact_value,
        })
    }
}

/// One `[[crs]]` row in `FMT-CRS-1`.
#[derive(Clone, Debug, PartialEq)]
pub struct CrsRow {
    pub code: String,
    pub kind: CrsKind,
    pub name: String,
    pub datum: String,
    pub prime_meridian: Option<String>,
    pub ellipsoid_a: Option<String>,
    pub ellipsoid_inv_f: Option<String>,
    pub ellipsoid_a_ratio: Option<Ratio>,
    pub ellipsoid_inv_f_ratio: Option<Ratio>,
    pub method: Option<String>,
    pub axis_order: AxisOrder,
    pub area_of_use: [String; 4],
    pub area_of_use_deg: [f64; 4],
    pub units: String,
    pub epoch: Option<String>,
    pub params: Vec<ParamRow>,
}

impl CrsRow {
    /// Definition digest `derive_key("FMT-CRS-1/def")` over this row's P-8 canonical JSON.
    /// Stable across TOML key reordering (`B3D-WP-04-62`).
    pub fn def_digest(&self) -> Digest32 {
        let bytes = canonical::to_bytes(self).expect("CrsRow canonical P-8 JSON");
        Digest32::derive(FMT_CRS_DEF_DOMAIN, &bytes)
    }

    /// Look up a parameter by EPSG code (`"EPSG:<n>"`).
    pub fn param(&self, code: &str) -> Option<&ParamRow> {
        self.params.iter().find(|p| p.code == code)
    }

    /// Exact rational `(a, 1/f)` as IEEE `f64` for horizontal CRSs.
    pub fn ellipsoid_f64(&self) -> Result<(f64, f64), Refusal> {
        let a = self
            .ellipsoid_a_ratio
            .ok_or_else(|| ref_132("geo.crs.ellipsoid.missing_a"))?;
        let inv_f = self
            .ellipsoid_inv_f_ratio
            .ok_or_else(|| ref_132("geo.crs.ellipsoid.missing_inv_f"))?;
        Ok((
            (a.num() as f64) / (a.den() as f64),
            (inv_f.num() as f64) / (inv_f.den() as f64),
        ))
    }
}

impl Canonical for CrsRow {
    fn to_value(&self) -> CValue {
        let mut sorted_params = self.params.clone();
        sorted_params.sort_by(|a, b| a.code.cmp(&b.code).then_with(|| a.name.cmp(&b.name)));
        let area = CValue::Array(self.area_of_use.iter().map(Canonical::to_value).collect());
        let params = CValue::Array(sorted_params.iter().map(Canonical::to_value).collect());
        obj([
            ("area_of_use", area),
            ("axis_order", CValue::str(self.axis_order.as_str())),
            ("code", self.code.to_value()),
            ("datum", self.datum.to_value()),
            ("ellipsoid_a", self.ellipsoid_a.to_value()),
            ("ellipsoid_inv_f", self.ellipsoid_inv_f.to_value()),
            ("epoch", self.epoch.to_value()),
            ("kind", CValue::str(self.kind.as_str())),
            ("method", self.method.to_value()),
            ("name", self.name.to_value()),
            ("params", params),
            ("prime_meridian", self.prime_meridian.to_value()),
            ("units", self.units.to_value()),
        ])
    }

    fn from_value(value: &CValue) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "area_of_use",
                "axis_order",
                "code",
                "datum",
                "ellipsoid_a",
                "ellipsoid_inv_f",
                "epoch",
                "kind",
                "method",
                "name",
                "params",
                "prime_meridian",
                "units",
            ],
        )?;
        let code = String::from_value(
            value
                .get("code")
                .ok_or_else(|| CanonicalError::new(0, "missing code"))?,
        )?;
        let kind_s = String::from_value(
            value
                .get("kind")
                .ok_or_else(|| CanonicalError::new(0, "missing kind"))?,
        )?;
        let kind = CrsKind::parse(&kind_s)
            .ok_or_else(|| CanonicalError::new(0, "invalid kind"))?;
        let name = String::from_value(
            value
                .get("name")
                .ok_or_else(|| CanonicalError::new(0, "missing name"))?,
        )?;
        let datum = String::from_value(
            value
                .get("datum")
                .ok_or_else(|| CanonicalError::new(0, "missing datum"))?,
        )?;
        let prime_meridian = Option::<String>::from_value(
            value
                .get("prime_meridian")
                .ok_or_else(|| CanonicalError::new(0, "missing prime_meridian"))?,
        )?;
        let ellipsoid_a = Option::<String>::from_value(
            value
                .get("ellipsoid_a")
                .ok_or_else(|| CanonicalError::new(0, "missing ellipsoid_a"))?,
        )?;
        let ellipsoid_inv_f = Option::<String>::from_value(
            value
                .get("ellipsoid_inv_f")
                .ok_or_else(|| CanonicalError::new(0, "missing ellipsoid_inv_f"))?,
        )?;
        let ellipsoid_a_ratio = match &ellipsoid_a {
            Some(s) => Some(
                parse_decimal_ratio(s)
                    .ok_or_else(|| CanonicalError::new(0, "invalid ellipsoid_a"))?,
            ),
            None => None,
        };
        let ellipsoid_inv_f_ratio = match &ellipsoid_inv_f {
            Some(s) => Some(
                parse_decimal_ratio(s)
                    .ok_or_else(|| CanonicalError::new(0, "invalid ellipsoid_inv_f"))?,
            ),
            None => None,
        };
        let method = Option::<String>::from_value(
            value
                .get("method")
                .ok_or_else(|| CanonicalError::new(0, "missing method"))?,
        )?;
        let axis_s = String::from_value(
            value
                .get("axis_order")
                .ok_or_else(|| CanonicalError::new(0, "missing axis_order"))?,
        )?;
        let axis_order = AxisOrder::parse(&axis_s)
            .ok_or_else(|| CanonicalError::new(0, "invalid axis_order"))?;
        let area_arr = value
            .get("area_of_use")
            .and_then(CValue::as_array)
            .filter(|a| a.len() == 4)
            .ok_or_else(|| CanonicalError::new(0, "area_of_use[4]"))?;
        let mut area_strs = Vec::with_capacity(4);
        let mut area_deg = [0.0f64; 4];
        for (i, item) in area_arr.iter().enumerate() {
            let s = String::from_value(item)?;
            let r = parse_decimal_ratio(&s)
                .ok_or_else(|| CanonicalError::new(0, "invalid area_of_use"))?;
            area_deg[i] = (r.num() as f64) / (r.den() as f64);
            area_strs.push(s);
        }
        let area_of_use: [String; 4] = area_strs
            .try_into()
            .map_err(|_| CanonicalError::new(0, "area_of_use len"))?;
        let units = String::from_value(
            value
                .get("units")
                .ok_or_else(|| CanonicalError::new(0, "missing units"))?,
        )?;
        let epoch = Option::<String>::from_value(
            value
                .get("epoch")
                .ok_or_else(|| CanonicalError::new(0, "missing epoch"))?,
        )?;
        let params_arr = value
            .get("params")
            .and_then(CValue::as_array)
            .ok_or_else(|| CanonicalError::new(0, "params array"))?;
        let mut params = Vec::with_capacity(params_arr.len());
        for item in params_arr {
            params.push(ParamRow::from_value(item)?);
        }
        Ok(Self {
            code,
            kind,
            name,
            datum,
            prime_meridian,
            ellipsoid_a,
            ellipsoid_inv_f,
            ellipsoid_a_ratio,
            ellipsoid_inv_f_ratio,
            method,
            axis_order,
            area_of_use,
            area_of_use_deg: area_deg,
            units,
            epoch,
            params,
        })
    }
}

/// One `[[operation]]` row in `FMT-CRS-1` (e.g. `EPSG:1188`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationRow {
    pub code: String,
    pub source: String,
    pub target: String,
    pub method: String,
    /// Published EPSG accuracy string in metres (metadata only; never a geometry error bound).
    pub accuracy_m: String,
    /// Published accuracy expressed in millimetres (metadata only).
    pub accuracy_mm: u64,
    pub reversible: bool,
    pub params: Vec<ParamRow>,
}

impl OperationRow {
    pub fn param(&self, code: &str) -> Option<&ParamRow> {
        self.params.iter().find(|p| p.code == code)
    }
}

/// Loaded, validated `FMT-CRS-1` CRS registry.
#[derive(Clone, Debug)]
pub struct Registry {
    epsg_version: String,
    epsg_sha256: String,
    digest: Digest32,
    crs_rows: Vec<CrsRow>,
    crs_by_code: BTreeMap<String, usize>,
    operations: Vec<OperationRow>,
    ops_by_code: BTreeMap<String, usize>,
}

impl Registry {
    /// Load the initial M1 CRS row set from [`INITIAL_CRS_TOML`].
    pub fn load_initial() -> Result<Self, Refusal> {
        Self::parse_toml("registries/crs.toml", INITIAL_CRS_TOML.as_bytes())
    }

    /// Parse and validate an `FMT-CRS-1` TOML registry (§30.6 TOML subset).
    ///
    /// Unknown keys, invalid codes/kinds/units/numbers, or syntax violations refuse
    /// `FFOREST-REF-218` naming file, row, and key (`B3D-WP-04-62`).
    pub fn parse_toml(file: &str, bytes: &[u8]) -> Result<Self, Refusal> {
        let doc = registry::parse(file, bytes)
            .map_err(|e| ref_218(file, &format!("line_{}", e.line), e.construct.name()))?;
        let canonical_bytes = registry::to_canonical(&doc);
        let digest = Digest32::derive(FMT_CRS_DOMAIN, &canonical_bytes);

        check_allowed_keys(
            &doc.root,
            &["epsg_version", "epsg_sha256", "crs", "operation"],
            file,
            "header",
        )?;

        let epsg_version = require_nonempty_str(&doc.root, "epsg_version", file, "header")?;
        let epsg_sha256 = require_nonempty_str(&doc.root, "epsg_sha256", file, "header")?;
        if epsg_sha256.len() != 64
            || !epsg_sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(ref_218(file, "header", "epsg_sha256"));
        }

        let crs_arr = require_table_array(&doc.root, "crs", file, "header")?;
        let mut crs_rows = Vec::with_capacity(crs_arr.len());
        let mut crs_by_code = BTreeMap::new();
        for (idx, tbl) in crs_arr.iter().enumerate() {
            let row_label = format!("crs[{idx}]");
            let row = parse_crs_row(file, &row_label, tbl)?;
            if crs_by_code.insert(row.code.clone(), crs_rows.len()).is_some() {
                return Err(ref_218(file, &row_label, "code"));
            }
            crs_rows.push(row);
        }

        let mut operations = Vec::new();
        let mut ops_by_code = BTreeMap::new();
        if let Some(op_val) = doc.root.get("operation") {
            let TomlValue::Array(items) = op_val else {
                return Err(ref_218(file, "header", "operation"));
            };
            for (idx, item) in items.iter().enumerate() {
                let row_label = format!("operation[{idx}]");
                let TomlValue::Table(tbl) = item else {
                    return Err(ref_218(file, &row_label, "operation"));
                };
                let op = parse_operation_row(file, &row_label, tbl)?;
                if !crs_by_code.contains_key(&op.source) {
                    return Err(ref_218(file, &row_label, "source"));
                }
                if !crs_by_code.contains_key(&op.target) {
                    return Err(ref_218(file, &row_label, "target"));
                }
                if ops_by_code.insert(op.code.clone(), operations.len()).is_some() {
                    return Err(ref_218(file, &row_label, "code"));
                }
                operations.push(op);
            }
        }

        Ok(Self {
            epsg_version,
            epsg_sha256,
            digest,
            crs_rows,
            crs_by_code,
            operations,
            ops_by_code,
        })
    }

    /// Registry digest: `derive_key("FMT-CRS-1")` over canonical registry bytes.
    pub fn digest(&self) -> Digest32 {
        self.digest
    }

    pub fn epsg_version(&self) -> &str {
        &self.epsg_version
    }

    pub fn epsg_sha256(&self) -> &str {
        &self.epsg_sha256
    }

    pub fn crs_rows(&self) -> &[CrsRow] {
        &self.crs_rows
    }

    pub fn operations(&self) -> &[OperationRow] {
        &self.operations
    }

    /// Look up a CRS row by exact `"EPSG:<n>"` string, refusing `FFOREST-REF-132` if absent.
    pub fn get_crs(&self, code: &str) -> Result<&CrsRow, Refusal> {
        self.crs_by_code
            .get(code)
            .map(|&i| &self.crs_rows[i])
            .ok_or_else(|| ref_132("geo.crs.registry.code_not_found"))
    }

    pub fn get_crs_opt(&self, code: &str) -> Option<&CrsRow> {
        self.crs_by_code.get(code).map(|&i| &self.crs_rows[i])
    }

    pub fn get_operation(&self, code: &str) -> Option<&OperationRow> {
        self.ops_by_code.get(code).map(|&i| &self.operations[i])
    }

    /// Find a registered operation connecting `from` → `to` (either forward, or inverse when
    /// `reversible == true`).
    pub fn find_operation(&self, from: &str, to: &str) -> Option<(&OperationRow, Direction)> {
        for op in &self.operations {
            if op.source == from && op.target == to {
                return Some((op, Direction::Forward));
            }
            if op.reversible && op.source == to && op.target == from {
                return Some((op, Direction::Inverse));
            }
        }
        None
    }

    /// Find the geographic 2D base CRS sharing `datum` (e.g. `EPSG:6269` → `EPSG:4269`).
    pub fn geographic_for_datum(&self, datum: &str) -> Option<&CrsRow> {
        self.crs_rows
            .iter()
            .find(|r| r.kind == CrsKind::Geographic2d && r.datum == datum)
    }

    /// Look up the admitted vertical CRS row for exact datum spelling `"NAVD88"` or `"CGVD2013"`.
    pub fn vertical_by_datum_name(&self, datum: &str) -> Option<&CrsRow> {
        let code = match datum {
            "NAVD88" => "EPSG:5703",
            "CGVD2013" => "EPSG:6647",
            _ => return None,
        };
        self.get_crs_opt(code)
            .filter(|r| r.kind == CrsKind::Vertical)
    }

    /// Fixed ESRI WKT1 `PROJECTION[...]` name → EPSG method code table (`B3D-WP-04-63`).
    pub fn esri_method_code(name: &str) -> Option<&'static str> {
        match name {
            "Albers" | "Albers_Equal_Area" | "Albers_Conic_Equal_Area" => Some("EPSG:9822"),
            "Lambert_Conformal_Conic" | "Lambert_Conformal_Conic_2SP" => Some("EPSG:9802"),
            "Transverse_Mercator" => Some("EPSG:9807"),
            _ => None,
        }
    }
}

/// Map EPSG projection parameter codes to canonical lowercase ESRI WKT1 `.prj` parameter names.
fn canonical_prj_param_key(p: &ParamRow) -> String {
    match p.code.as_str() {
        "EPSG:8801" | "EPSG:8821" => "latitude_of_origin".to_owned(),
        "EPSG:8802" | "EPSG:8822" => "central_meridian".to_owned(),
        "EPSG:8823" => "standard_parallel_1".to_owned(),
        "EPSG:8824" => "standard_parallel_2".to_owned(),
        "EPSG:8805" => "scale_factor".to_owned(),
        "EPSG:8806" | "EPSG:8826" => "false_easting".to_owned(),
        "EPSG:8807" | "EPSG:8827" => "false_northing".to_owned(),
        _ => p.name.to_ascii_lowercase(),
    }
}

impl CrsRows for Registry {
    fn row(&self, code: &str) -> Option<CrsDef> {
        let r = self.get_crs_opt(code)?;
        if r.kind == CrsKind::Vertical {
            return None;
        }
        let pm_deg = match r.prime_meridian.as_deref() {
            Some("EPSG:8901") => Ratio::ZERO,
            _ => return None,
        };
        let mut params = BTreeMap::new();
        for p in &r.params {
            params.insert(canonical_prj_param_key(p), p.exact_value);
        }
        Some(CrsDef {
            code: r.code.clone(),
            ellipsoid_a: r.ellipsoid_a_ratio?,
            ellipsoid_inv_f: r.ellipsoid_inv_f_ratio?,
            prime_meridian_deg: pm_deg,
            projection_method: r.method.clone(),
            params,
        })
    }

    fn esri_method(&self, name: &str) -> Option<String> {
        Self::esri_method_code(name).map(str::to_owned)
    }
}

// ----------------------------------------------------------------------------- Exact rational & DMS parsing

/// Check strict `"EPSG:<n>"` grammar (`B3D-WP-04-98`): positive decimal integer with no leading zero.
pub fn is_valid_epsg_string(s: &str) -> bool {
    let Some(num) = s.strip_prefix("EPSG:") else {
        return false;
    };
    !num.is_empty()
        && num.bytes().all(|b| b.is_ascii_digit())
        && (num.len() == 1 || !num.starts_with('0'))
        && num != "0"
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 { 1 } else { a }
}

fn make_ratio(neg: bool, num_abs: u128, den: u128) -> Option<Ratio> {
    if den == 0 {
        return None;
    }
    let g = gcd_u128(num_abs, den);
    let r_num = num_abs / g;
    let r_den = den / g;
    let num_i64 = if neg {
        let pos = i128::try_from(r_num).ok()?;
        i64::try_from(-pos).ok()?
    } else {
        i64::try_from(r_num).ok()?
    };
    let den_i64 = i64::try_from(r_den).ok()?;
    Ratio::new(num_i64, den_i64).ok()
}

/// Parse an exact decimal string into a reduced [`Ratio`] without float rounding.
pub fn parse_decimal_ratio(s: &str) -> Option<Ratio> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (neg, rest) = if let Some(r) = t.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = t.strip_prefix('+') {
        (false, r)
    } else {
        (false, t)
    };
    if rest.is_empty() {
        return None;
    }
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((a, b)) => (a, b),
        None => (rest, ""),
    };
    if (int_part.is_empty() && frac_part.is_empty())
        || !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let frac_trimmed = frac_part.trim_end_matches('0');
    let mut num: u128 = 0;
    for b in int_part.bytes().chain(frac_trimmed.bytes()) {
        num = num.checked_mul(10)?.checked_add(u128::from(b - b'0'))?;
    }
    let mut den: u128 = 1;
    for _ in 0..frac_trimmed.len() {
        den = den.checked_mul(10)?;
    }
    make_ratio(neg, num, den)
}

/// Parse an exact sexagesimal DMS value into degrees as a reduced [`Ratio`]:
/// - EPSG `EPSG:9110` packed `DDD.MMSSssss...` (e.g. `"29.30"` = 29°30' = `59/2`, `"-96.1530"` =
///   `-11551/120`), OR
/// - colon-separated `DD:MM:SS(.frac)` (e.g. `"29:30:00"`, `"-96:15:30.5"`), OR
/// - symbol-separated `DD°MM'SS(.frac)"`.
pub fn parse_dms_exact_ratio(s: &str) -> Option<Ratio> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (neg, rest) = if let Some(r) = t.strip_prefix('-') {
        (true, r.trim())
    } else if let Some(r) = t.strip_prefix('+') {
        (false, r.trim())
    } else {
        (false, t)
    };
    if rest.is_empty() {
        return None;
    }

    if rest.contains(':') || rest.contains('°') {
        let normalized = rest.replace(['°', '\''], ":").replace('"', "");
        let parts: Vec<&str> = normalized.split(':').filter(|p| !p.is_empty()).collect();
        if parts.is_empty() || parts.len() > 3 {
            return None;
        }
        let deg: u128 = parts[0].trim().parse().ok()?;
        let min: u128 = if parts.len() >= 2 {
            parts[1].trim().parse().ok()?
        } else {
            0
        };
        if min >= 60 {
            return None;
        }
        let (sec_int, sec_frac_num, sec_frac_den) = if parts.len() == 3 {
            parse_unsigned_decimal_parts(parts[2].trim())?
        } else {
            (0, 0, 1)
        };
        if sec_int >= 60 {
            return None;
        }
        let total_sec_num = (deg.checked_mul(3600)? + min.checked_mul(60)? + sec_int)
            .checked_mul(sec_frac_den)?
            .checked_add(sec_frac_num)?;
        let total_den = 3600u128.checked_mul(sec_frac_den)?;
        return make_ratio(neg, total_sec_num, total_den);
    }

    // EPSG:9110 packed sexagesimal DMS: `DDD.MMSSsssss...`
    let (deg_s, frac_s) = match rest.split_once('.') {
        Some((a, b)) => (a, b),
        None => (rest, ""),
    };
    if deg_s.is_empty()
        || !deg_s.bytes().all(|b| b.is_ascii_digit())
        || !frac_s.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let deg: u128 = deg_s.parse().ok()?;
    let mut padded = frac_s.to_owned();
    while padded.len() < 4 {
        padded.push('0');
    }
    let min: u128 = padded[0..2].parse().ok()?;
    let sec: u128 = padded[2..4].parse().ok()?;
    if min >= 60 || sec >= 60 {
        return None;
    }
    let rem = padded[4..].trim_end_matches('0');
    let mut rem_num: u128 = 0;
    let mut rem_den: u128 = 1;
    for b in rem.bytes() {
        rem_num = rem_num.checked_mul(10)?.checked_add(u128::from(b - b'0'))?;
        rem_den = rem_den.checked_mul(10)?;
    }
    let total_sec_num = (deg.checked_mul(3600)? + min.checked_mul(60)? + sec)
        .checked_mul(rem_den)?
        .checked_add(rem_num)?;
    let total_den = 3600u128.checked_mul(rem_den)?;
    make_ratio(neg, total_sec_num, total_den)
}

fn parse_unsigned_decimal_parts(s: &str) -> Option<(u128, u128, u128)> {
    if s.is_empty() {
        return None;
    }
    let (int_s, frac_s) = match s.split_once('.') {
        Some((a, b)) => (a, b),
        None => (s, ""),
    };
    if int_s.is_empty()
        || !int_s.bytes().all(|b| b.is_ascii_digit())
        || !frac_s.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let int_val: u128 = int_s.parse().ok()?;
    let trimmed = frac_s.trim_end_matches('0');
    let mut f_num: u128 = 0;
    let mut f_den: u128 = 1;
    for b in trimmed.bytes() {
        f_num = f_num.checked_mul(10)?.checked_add(u128::from(b - b'0'))?;
        f_den = f_den.checked_mul(10)?;
    }
    Some((int_val, f_num, f_den))
}

/// Parse a parameter value string according to its EPSG UOM code into an exact [`Ratio`].
/// - `EPSG:9110` (sexagesimal DMS) → exact degrees via [`parse_dms_exact_ratio`].
/// - `EPSG:9102` (degree), `EPSG:9001` (metre), `EPSG:9201` (unity) → [`parse_decimal_ratio`].
pub fn parse_param_ratio(value: &str, uom: &str) -> Option<Ratio> {
    match uom {
        "EPSG:9110" => parse_dms_exact_ratio(value),
        "EPSG:9102" | "EPSG:9001" | "EPSG:9201" => parse_decimal_ratio(value),
        _ => None,
    }
}

// ----------------------------------------------------------------------------- TOML table parsers

fn check_allowed_keys(tbl: &Table, allowed: &[&str], file: &str, row: &str) -> Result<(), Refusal> {
    let set: BTreeSet<&str> = allowed.iter().copied().collect();
    for (k, _) in &tbl.entries {
        if !set.contains(k.as_str()) {
            return Err(ref_218(file, row, k));
        }
    }
    Ok(())
}

fn require_nonempty_str(tbl: &Table, key: &str, file: &str, row: &str) -> Result<String, Refusal> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) if !s.trim().is_empty() => Ok(s.clone()),
        _ => Err(ref_218(file, row, key)),
    }
}

fn require_epsg_str(tbl: &Table, key: &str, file: &str, row: &str) -> Result<String, Refusal> {
    let s = require_nonempty_str(tbl, key, file, row)?;
    if !is_valid_epsg_string(&s) {
        return Err(ref_218(file, row, key));
    }
    Ok(s)
}

fn optional_epsg_str(
    tbl: &Table,
    key: &str,
    file: &str,
    row: &str,
) -> Result<Option<String>, Refusal> {
    match tbl.get(key) {
        None => Ok(None),
        Some(TomlValue::Str(s)) if is_valid_epsg_string(s) => Ok(Some(s.clone())),
        _ => Err(ref_218(file, row, key)),
    }
}

fn require_table_array<'a>(
    tbl: &'a Table,
    key: &str,
    file: &str,
    row: &str,
) -> Result<Vec<&'a Table>, Refusal> {
    let Some(TomlValue::Array(items)) = tbl.get(key) else {
        return Err(ref_218(file, row, key));
    };
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let TomlValue::Table(t) = item else {
            return Err(ref_218(file, row, key));
        };
        out.push(t);
    }
    Ok(out)
}

fn parse_param_rows(
    tbl: &Table,
    file: &str,
    parent_row: &str,
) -> Result<Vec<ParamRow>, Refusal> {
    let Some(val) = tbl.get("param") else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = val else {
        return Err(ref_218(file, parent_row, "param"));
    };
    let mut out = Vec::with_capacity(items.len());
    let mut seen_codes = BTreeSet::new();
    for (idx, item) in items.iter().enumerate() {
        let row_label = format!("{parent_row}.param[{idx}]");
        let TomlValue::Table(p_tbl) = item else {
            return Err(ref_218(file, &row_label, "param"));
        };
        check_allowed_keys(p_tbl, &["code", "name", "value", "uom"], file, &row_label)?;
        let code = require_epsg_str(p_tbl, "code", file, &row_label)?;
        if !seen_codes.insert(code.clone()) {
            return Err(ref_218(file, &row_label, "code"));
        }
        let name = require_nonempty_str(p_tbl, "name", file, &row_label)?;
        let value = require_nonempty_str(p_tbl, "value", file, &row_label)?;
        let uom = require_epsg_str(p_tbl, "uom", file, &row_label)?;
        let exact_value = parse_param_ratio(&value, &uom)
            .ok_or_else(|| ref_218(file, &row_label, "value"))?;
        out.push(ParamRow {
            code,
            name,
            value,
            uom,
            exact_value,
        });
    }
    Ok(out)
}

fn parse_crs_row(file: &str, row_label: &str, tbl: &Table) -> Result<CrsRow, Refusal> {
    check_allowed_keys(
        tbl,
        &[
            "code",
            "kind",
            "name",
            "datum",
            "prime_meridian",
            "ellipsoid_a",
            "ellipsoid_inv_f",
            "method",
            "axis_order",
            "area_of_use",
            "units",
            "epoch",
            "param",
        ],
        file,
        row_label,
    )?;

    let code = require_epsg_str(tbl, "code", file, row_label)?;
    let kind_s = require_nonempty_str(tbl, "kind", file, row_label)?;
    let kind = CrsKind::parse(&kind_s).ok_or_else(|| ref_218(file, row_label, "kind"))?;
    let name = require_nonempty_str(tbl, "name", file, row_label)?;
    let datum = require_epsg_str(tbl, "datum", file, row_label)?;
    let prime_meridian = optional_epsg_str(tbl, "prime_meridian", file, row_label)?;
    let method = optional_epsg_str(tbl, "method", file, row_label)?;

    let axis_s = require_nonempty_str(tbl, "axis_order", file, row_label)?;
    let axis_order =
        AxisOrder::parse(&axis_s).ok_or_else(|| ref_218(file, row_label, "axis_order"))?;
    let units = require_nonempty_str(tbl, "units", file, row_label)?;

    let epoch = match tbl.get("epoch") {
        None => None,
        Some(TomlValue::Str(s)) if !s.trim().is_empty() => Some(s.clone()),
        _ => return Err(ref_218(file, row_label, "epoch")),
    };

    // Ellipsoid fields.
    let (ellipsoid_a, ellipsoid_a_ratio) = match tbl.get("ellipsoid_a") {
        None => (None, None),
        Some(TomlValue::Str(s)) => {
            let r = parse_decimal_ratio(s).ok_or_else(|| ref_218(file, row_label, "ellipsoid_a"))?;
            if r.num() <= 0 {
                return Err(ref_218(file, row_label, "ellipsoid_a"));
            }
            (Some(s.clone()), Some(r))
        }
        _ => return Err(ref_218(file, row_label, "ellipsoid_a")),
    };
    let (ellipsoid_inv_f, ellipsoid_inv_f_ratio) = match tbl.get("ellipsoid_inv_f") {
        None => (None, None),
        Some(TomlValue::Str(s)) => {
            let r = parse_decimal_ratio(s)
                .ok_or_else(|| ref_218(file, row_label, "ellipsoid_inv_f"))?;
            if i128::from(r.num()) <= i128::from(r.den()) {
                return Err(ref_218(file, row_label, "ellipsoid_inv_f"));
            }
            (Some(s.clone()), Some(r))
        }
        _ => return Err(ref_218(file, row_label, "ellipsoid_inv_f")),
    };

    // Area of use: [south, west, north, east] decimal degree strings.
    let Some(TomlValue::Array(area_items)) = tbl.get("area_of_use") else {
        return Err(ref_218(file, row_label, "area_of_use"));
    };
    if area_items.len() != 4 {
        return Err(ref_218(file, row_label, "area_of_use"));
    }
    let mut area_strs = Vec::with_capacity(4);
    let mut area_deg = [0.0f64; 4];
    for (i, item) in area_items.iter().enumerate() {
        let TomlValue::Str(s) = item else {
            return Err(ref_218(file, row_label, "area_of_use"));
        };
        let r = parse_decimal_ratio(s).ok_or_else(|| ref_218(file, row_label, "area_of_use"))?;
        area_deg[i] = (r.num() as f64) / (r.den() as f64);
        area_strs.push(s.clone());
    }
    if !(area_deg[0] >= -90.0
        && area_deg[2] <= 90.0
        && area_deg[0] < area_deg[2]
        && area_deg[1] >= -180.0
        && area_deg[3] <= 180.0)
    {
        return Err(ref_218(file, row_label, "area_of_use"));
    }
    let area_of_use: [String; 4] = area_strs
        .try_into()
        .map_err(|_| ref_218(file, row_label, "area_of_use"))?;

    let params = parse_param_rows(tbl, file, row_label)?;

    // Cross-field semantic checks per CrsKind (B3D-WP-04-62, B3D-WP-04-98).
    match kind {
        CrsKind::Geographic2d => {
            if units != "deg" {
                return Err(ref_218(file, row_label, "units"));
            }
            if axis_order != AxisOrder::LatLon {
                return Err(ref_218(file, row_label, "axis_order"));
            }
            if prime_meridian.is_none() {
                return Err(ref_218(file, row_label, "prime_meridian"));
            }
            if ellipsoid_a.is_none() {
                return Err(ref_218(file, row_label, "ellipsoid_a"));
            }
            if ellipsoid_inv_f.is_none() {
                return Err(ref_218(file, row_label, "ellipsoid_inv_f"));
            }
            if method.is_some() {
                return Err(ref_218(file, row_label, "method"));
            }
            if epoch.is_some() {
                return Err(ref_218(file, row_label, "epoch"));
            }
            if !params.is_empty() {
                return Err(ref_218(file, row_label, "param"));
            }
        }
        CrsKind::Projected => {
            if units != "m" {
                return Err(ref_218(file, row_label, "units"));
            }
            if axis_order != AxisOrder::EastNorth {
                return Err(ref_218(file, row_label, "axis_order"));
            }
            if prime_meridian.is_none() {
                return Err(ref_218(file, row_label, "prime_meridian"));
            }
            if ellipsoid_a.is_none() {
                return Err(ref_218(file, row_label, "ellipsoid_a"));
            }
            if ellipsoid_inv_f.is_none() {
                return Err(ref_218(file, row_label, "ellipsoid_inv_f"));
            }
            let Some(ref m) = method else {
                return Err(ref_218(file, row_label, "method"));
            };
            if !matches!(m.as_str(), "EPSG:9807" | "EPSG:9822" | "EPSG:9802") {
                return Err(ref_218(file, row_label, "method"));
            }
            if epoch.is_some() {
                return Err(ref_218(file, row_label, "epoch"));
            }
            if params.is_empty() {
                return Err(ref_218(file, row_label, "param"));
            }
        }
        CrsKind::Vertical => {
            if units != "m" {
                return Err(ref_218(file, row_label, "units"));
            }
            if axis_order != AxisOrder::Up {
                return Err(ref_218(file, row_label, "axis_order"));
            }
            if method.is_some() {
                return Err(ref_218(file, row_label, "method"));
            }
            if !params.is_empty() {
                return Err(ref_218(file, row_label, "param"));
            }
        }
    }

    Ok(CrsRow {
        code,
        kind,
        name,
        datum,
        prime_meridian,
        ellipsoid_a,
        ellipsoid_inv_f,
        ellipsoid_a_ratio,
        ellipsoid_inv_f_ratio,
        method,
        axis_order,
        area_of_use,
        area_of_use_deg: area_deg,
        units,
        epoch,
        params,
    })
}

fn parse_operation_row(file: &str, row_label: &str, tbl: &Table) -> Result<OperationRow, Refusal> {
    check_allowed_keys(
        tbl,
        &[
            "code",
            "source",
            "target",
            "method",
            "accuracy_m",
            "reversible",
            "param",
        ],
        file,
        row_label,
    )?;

    let code = require_epsg_str(tbl, "code", file, row_label)?;
    let source = require_epsg_str(tbl, "source", file, row_label)?;
    let target = require_epsg_str(tbl, "target", file, row_label)?;
    let method = require_epsg_str(tbl, "method", file, row_label)?;
    let accuracy_m = require_nonempty_str(tbl, "accuracy_m", file, row_label)?;
    let acc_ratio =
        parse_decimal_ratio(&accuracy_m).ok_or_else(|| ref_218(file, row_label, "accuracy_m"))?;
    if acc_ratio.num() < 0 {
        return Err(ref_218(file, row_label, "accuracy_m"));
    }
    let acc_mm_f = ((acc_ratio.num() as f64) / (acc_ratio.den() as f64)) * 1000.0;
    let accuracy_mm = acc_mm_f.round_ties_even() as u64;

    let Some(TomlValue::Bool(reversible)) = tbl.get("reversible") else {
        return Err(ref_218(file, row_label, "reversible"));
    };
    let params = parse_param_rows(tbl, file, row_label)?;

    Ok(OperationRow {
        code,
        source,
        target,
        method,
        accuracy_m,
        accuracy_mm,
        reversible: *reversible,
        params,
    })
}

/// Initial `FMT-CRS-1` registry rows (`BD-136`, `B3D-WP-04-62`, `B3D-WP-04-98`):
/// - Geographic 2D: `EPSG:4269` (NAD83), `EPSG:4326` (WGS 84)
/// - Projected Albers (9822): `EPSG:5070` (NAD83 / Conus Albers), `EPSG:3005` (NAD83 / BC Albers)
/// - Projected TM (9807): NAD83 UTM zones 10N–19N (`EPSG:26910`–`26919`), WGS 84 UTM zones
///   10N–19N (`EPSG:32610`–`32619`)
/// - Vertical: `EPSG:5703` (NAVD88, no epoch), `EPSG:6647` (CGVD2013, epoch `"2010.0"`)
/// - Operation: `EPSG:1188` (NAD83 → WGS 84 geocentric translation, dx=dy=dz=0 m, reversible=true)
///
/// NOTE: `epsg_version` and `epsg_sha256` hold an explicit M0 pre-mirror sentinel until owner §33
/// admission mirrors the pinned EPSG Geodetic Parameter Dataset release and unlocks
/// `registries/crs.toml` at M1.
pub const INITIAL_CRS_TOML: &str = r#"epsg_version = "11.016-pending-s33-mirror"
epsg_sha256 = "0000000000000000000000000000000000000000000000000000000000000000"

[[crs]]
code = "EPSG:4269"
kind = "geographic2d"
name = "NAD83"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
axis_order = "lat,lon"
area_of_use = ["14.92", "-172.54", "86.46", "-47.74"]
units = "deg"

[[crs]]
code = "EPSG:4326"
kind = "geographic2d"
name = "WGS 84"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
axis_order = "lat,lon"
area_of_use = ["-90.0", "-180.0", "90.0", "180.0"]
units = "deg"

[[crs]]
code = "EPSG:5070"
kind = "projected"
name = "NAD83 / Conus Albers"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9822"
axis_order = "east,north"
area_of_use = ["24.41", "-124.79", "49.38", "-66.91"]
units = "m"

[[crs.param]]
code = "EPSG:8821"
name = "latitude_of_origin"
value = "23"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8822"
name = "central_meridian"
value = "-96"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8823"
name = "standard_parallel_1"
value = "29.5"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8824"
name = "standard_parallel_2"
value = "45.5"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8826"
name = "false_easting"
value = "0"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8827"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:3005"
kind = "projected"
name = "NAD83 / BC Albers"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9822"
axis_order = "east,north"
area_of_use = ["48.25", "-139.04", "60.01", "-114.08"]
units = "m"

[[crs.param]]
code = "EPSG:8821"
name = "latitude_of_origin"
value = "45"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8822"
name = "central_meridian"
value = "-126"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8823"
name = "standard_parallel_1"
value = "50"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8824"
name = "standard_parallel_2"
value = "58.5"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8826"
name = "false_easting"
value = "1000000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8827"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26910"
kind = "projected"
name = "NAD83 / UTM zone 10N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-126.0", "84.0", "-120.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-123"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26911"
kind = "projected"
name = "NAD83 / UTM zone 11N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-120.0", "84.0", "-114.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-117"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26912"
kind = "projected"
name = "NAD83 / UTM zone 12N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-114.0", "84.0", "-108.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-111"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26913"
kind = "projected"
name = "NAD83 / UTM zone 13N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-108.0", "84.0", "-102.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-105"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26914"
kind = "projected"
name = "NAD83 / UTM zone 14N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-102.0", "84.0", "-96.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-99"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26915"
kind = "projected"
name = "NAD83 / UTM zone 15N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-96.0", "84.0", "-90.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-93"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26916"
kind = "projected"
name = "NAD83 / UTM zone 16N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-90.0", "84.0", "-84.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-87"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26917"
kind = "projected"
name = "NAD83 / UTM zone 17N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-84.0", "84.0", "-78.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-81"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26918"
kind = "projected"
name = "NAD83 / UTM zone 18N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-78.0", "84.0", "-72.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-75"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:26919"
kind = "projected"
name = "NAD83 / UTM zone 19N"
datum = "EPSG:6269"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257222101"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["14.92", "-72.0", "84.0", "-66.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-69"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32610"
kind = "projected"
name = "WGS 84 / UTM zone 10N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-126.0", "84.0", "-120.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-123"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32611"
kind = "projected"
name = "WGS 84 / UTM zone 11N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-120.0", "84.0", "-114.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-117"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32612"
kind = "projected"
name = "WGS 84 / UTM zone 12N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-114.0", "84.0", "-108.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-111"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32613"
kind = "projected"
name = "WGS 84 / UTM zone 13N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-108.0", "84.0", "-102.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-105"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32614"
kind = "projected"
name = "WGS 84 / UTM zone 14N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-102.0", "84.0", "-96.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-99"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32615"
kind = "projected"
name = "WGS 84 / UTM zone 15N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-96.0", "84.0", "-90.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-93"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32616"
kind = "projected"
name = "WGS 84 / UTM zone 16N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-90.0", "84.0", "-84.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-87"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32617"
kind = "projected"
name = "WGS 84 / UTM zone 17N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-84.0", "84.0", "-78.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-81"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32618"
kind = "projected"
name = "WGS 84 / UTM zone 18N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-78.0", "84.0", "-72.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-75"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:32619"
kind = "projected"
name = "WGS 84 / UTM zone 19N"
datum = "EPSG:6326"
prime_meridian = "EPSG:8901"
ellipsoid_a = "6378137"
ellipsoid_inv_f = "298.257223563"
method = "EPSG:9807"
axis_order = "east,north"
area_of_use = ["0.0", "-72.0", "84.0", "-66.0"]
units = "m"

[[crs.param]]
code = "EPSG:8801"
name = "latitude_of_origin"
value = "0"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8802"
name = "central_meridian"
value = "-69"
uom = "EPSG:9102"

[[crs.param]]
code = "EPSG:8805"
name = "scale_factor"
value = "0.9996"
uom = "EPSG:9201"

[[crs.param]]
code = "EPSG:8806"
name = "false_easting"
value = "500000"
uom = "EPSG:9001"

[[crs.param]]
code = "EPSG:8807"
name = "false_northing"
value = "0"
uom = "EPSG:9001"

[[crs]]
code = "EPSG:5703"
kind = "vertical"
name = "NAVD88 height"
datum = "EPSG:5103"
axis_order = "up"
area_of_use = ["24.41", "-124.79", "49.38", "-66.91"]
units = "m"

[[crs]]
code = "EPSG:6647"
kind = "vertical"
name = "CGVD2013(CGG2013) height"
datum = "EPSG:1127"
axis_order = "up"
area_of_use = ["40.04", "-141.01", "86.46", "-47.74"]
units = "m"
epoch = "2010.0"

[[operation]]
code = "EPSG:1188"
source = "EPSG:4269"
target = "EPSG:4326"
method = "EPSG:9603"
accuracy_m = "4"
reversible = true

[[operation.param]]
code = "EPSG:8605"
name = "x_axis_translation"
value = "0"
uom = "EPSG:9001"

[[operation.param]]
code = "EPSG:8606"
name = "y_axis_translation"
value = "0"
uom = "EPSG:9001"

[[operation.param]]
code = "EPSG:8607"
name = "z_axis_translation"
value = "0"
uom = "EPSG:9001"
"#;
