//! FMT-DIALECT-1 (`registries/dialects.toml`) strict §30.6 TOML reader and binder
//! (`BD-097`, §33.4, ADR-DATA-09, B3D-WP-03-16, -20, -55, -64, B3D-WP-01a-24, -28).
//!
//! - Constructs outside §30.6 TOML refuse `FFOREST-REF-527` (exit 8).
//! - A row whose `absence` and `suppressed` lists share a token refuses `FFOREST-REF-260` (exit 3).
//! - Missing `(dialect_id)` or mismatched `(source_id, vendor, version)` refuses `FFOREST-REF-260`.
//! - Every other schema error refuses `FFOREST-REF-218` (exit 8), naming file, `[[dialect]]`
//!   row index, and offending key in `where_`.

pub mod sqlite_literal;
pub use sqlite_literal::{
    SqliteLiteral, encode_rfc4180_field, format_sqlite_literal_csv, frame_sqlite_literal_field,
    parse_rfc4180_csv, parse_sqlite_literal, reframe_sqlite_literal_csv_fsql02,
    sqlite_literal_cell_reader, unquote_rfc4180_field,
};

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fforest_core::ids::MethodEditionId;
use fforest_core::refusal::{REF_105, REF_106, REF_218, REF_260, REF_527, Refusal};
use fforest_core::registry::{self, Table as TomlTable, Value as TomlValue};
use fforest_core::units::{BasisSet, BasisTag, MeasUnit, QuantityKind, UnitRegistry, UnitsError};

fn loc_seg(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dot = true;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
            out.push(ch);
            prev_dot = false;
        } else if ch == '.' && !prev_dot {
            out.push('.');
            prev_dot = true;
        } else {
            out.push('_');
            prev_dot = false;
        }
    }
    while out.ends_with('.') {
        out.pop();
    }
    if out.is_empty() {
        "item".to_owned()
    } else {
        out
    }
}

fn ref218(file: &str, row: usize, key: &str) -> Refusal {
    Refusal::at(
        REF_218,
        format!(
            "dialects.{}.row_{row}.{}",
            loc_seg(file),
            loc_seg(key)
        ),
    )
    .expect("owned refusal 218 with valid locator")
}

fn ref260(where_: &str) -> Refusal {
    Refusal::at(REF_260, where_).expect("owned refusal 260")
}

fn trimmed_nonempty(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control)
}

/// Supported inbound container formats (FMT-DIALECT-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerKind {
    Csv,
    Pdf,
    Gpkg,
    Shp,
    Las,
    Cog,
}

impl ContainerKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "csv" => Some(Self::Csv),
            "pdf" => Some(Self::Pdf),
            "gpkg" => Some(Self::Gpkg),
            "shp" => Some(Self::Shp),
            "las" => Some(Self::Las),
            "cog" => Some(Self::Cog),
            _ => None,
        }
    }

    pub const fn requires_crs(self) -> bool {
        matches!(self, Self::Gpkg | Self::Shp | Self::Las | Self::Cog)
    }
}

/// Cell wire encoding inside a dialect (`BD-097`, B3D-WP-03-55, §30.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellEncoding {
    Plain,
    SqliteLiteral,
}

impl CellEncoding {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "plain" => Some(Self::Plain),
            "sqlite-literal" => Some(Self::SqliteLiteral),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::SqliteLiteral => "sqlite-literal",
        }
    }
}

/// Variant tag matching §9.4 `fforest_claim::claim::support::SpatialSupport`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SupportTag {
    Cell,
    Stand,
    Unit,
    Parcel,
    Smz,
    Ownership,
    Basket,
    County,
    Region,
    NonSpatial,
    FuzzedPoint,
    SealedWorld,
}

impl SupportTag {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "Cell" => Some(Self::Cell),
            "Stand" => Some(Self::Stand),
            "Unit" => Some(Self::Unit),
            "Parcel" => Some(Self::Parcel),
            "Smz" => Some(Self::Smz),
            "Ownership" => Some(Self::Ownership),
            "Basket" => Some(Self::Basket),
            "County" => Some(Self::County),
            "Region" => Some(Self::Region),
            "NonSpatial" => Some(Self::NonSpatial),
            "FuzzedPoint" => Some(Self::FuzzedPoint),
            "SealedWorld" => Some(Self::SealedWorld),
            _ => None,
        }
    }
}

/// Typed `qty` column declaration resolved against WP-01 `UnitRegistry`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QtyColumnSpec {
    pub kind: QuantityKind,
    pub method: MethodEditionId,
    pub unit: MeasUnit,
    pub bases: BasisSet,
    pub support: SupportTag,
}

/// Role of one declared `[[dialect.column]]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColumnRole {
    Qty(QtyColumnSpec),
    Id,
    Time,
    Text,
    Bytes,
    Pii,
}

/// One typed `[[dialect.column]]` binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialectColumn {
    pub source: String,
    pub role: ColumnRole,
}

/// One validated `[[dialect]]` row from `FMT-DIALECT-1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialectRow {
    pub dialect_id: String,
    pub source_id: String,
    pub vendor: String,
    pub version: String,
    pub container: ContainerKind,
    pub cells: CellEncoding,
    pub vintage: String,
    pub crs: Option<String>,
    pub time_zone: Option<String>,
    pub absence: BTreeSet<String>,
    pub suppressed: BTreeSet<String>,
    pub max_bytes: u64,
    pub max_rows: u64,
    pub columns: Vec<DialectColumn>,
}

impl DialectRow {
    /// Names of all columns whose `role = "pii"`, in declaration order.
    pub fn pii_columns(&self) -> Vec<String> {
        self.columns
            .iter()
            .filter(|c| matches!(c.role, ColumnRole::Pii))
            .map(|c| c.source.clone())
            .collect()
    }
}

/// Validated `FMT-DIALECT-1` registry keyed by unique `dialect_id`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DialectRegistry {
    rows: BTreeMap<String, DialectRow>,
}

impl DialectRegistry {
    pub fn get(&self, dialect_id: &str) -> Option<&DialectRow> {
        self.rows.get(dialect_id)
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &DialectRow> {
        self.rows.values()
    }
}

const DIALECT_KEYS: &[&str] = &[
    "dialect_id",
    "source_id",
    "vendor",
    "version",
    "container",
    "cells",
    "vintage",
    "crs",
    "time_zone",
    "absence",
    "suppressed",
    "max_bytes",
    "max_rows",
    "column",
];

const COLUMN_KEYS: &[&str] = &[
    "source", "role", "kind", "method", "unit", "bases", "support",
];

/// Load and validate a `FMT-DIALECT-1` file against the embedded `registries/units.toml`.
pub fn load(path: &Path) -> Result<DialectRegistry, Refusal> {
    let units = UnitRegistry::embedded()
        .map_err(|_| ref218("units.toml", 0, "embedded"))?;
    load_with_units(path, &units)
}

/// Load and validate a `FMT-DIALECT-1` file against an explicit [`UnitRegistry`].
pub fn load_with_units(path: &Path, units: &UnitRegistry) -> Result<DialectRegistry, Refusal> {
    let label = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("dialects.toml");
    let bytes = fs::read(path).map_err(|_| ref218(label, 0, "file"))?;
    parse_bytes(label, &bytes, units)
}

/// Parse and validate `FMT-DIALECT-1` bytes against `units`.
pub fn parse_bytes(
    file: &str,
    bytes: &[u8],
    units: &UnitRegistry,
) -> Result<DialectRegistry, Refusal> {
    let doc = registry::parse(file, bytes).map_err(|e| {
        Refusal::at(
            REF_527,
            format!("dialects.{}.line_{}", loc_seg(file), e.line),
        )
        .expect("owned refusal 527")
    })?;

    for (k, _) in &doc.root.entries {
        if k != "dialect" {
            return Err(ref218(file, 0, k));
        }
    }

    let mut rows = BTreeMap::new();
    let Some(raw_dialects) = doc.root.get("dialect") else {
        return Ok(DialectRegistry { rows });
    };
    let TomlValue::Array(items) = raw_dialects else {
        return Err(ref218(file, 0, "dialect"));
    };

    for (idx, item) in items.iter().enumerate() {
        let TomlValue::Table(t) = item else {
            return Err(ref218(file, idx, "dialect"));
        };
        for (k, _) in &t.entries {
            if !DIALECT_KEYS.contains(&k.as_str()) {
                return Err(ref218(file, idx, k));
            }
        }
        let req_str = |key: &str| -> Result<String, Refusal> {
            match t.get(key) {
                Some(TomlValue::Str(s)) if trimmed_nonempty(s) => Ok(s.clone()),
                _ => Err(ref218(file, idx, key)),
            }
        };
        let opt_str = |key: &str| -> Result<Option<String>, Refusal> {
            match t.get(key) {
                None => Ok(None),
                Some(TomlValue::Str(s)) if trimmed_nonempty(s) => Ok(Some(s.clone())),
                _ => Err(ref218(file, idx, key)),
            }
        };
        let req_u64 = |key: &str| -> Result<u64, Refusal> {
            match t.get(key) {
                Some(TomlValue::Int(n)) if *n >= 0 => Ok(*n as u64),
                _ => Err(ref218(file, idx, key)),
            }
        };
        let req_str_set = |key: &str| -> Result<BTreeSet<String>, Refusal> {
            match t.get(key) {
                Some(TomlValue::Array(arr)) => {
                    let mut set = BTreeSet::new();
                    for v in arr {
                        let TomlValue::Str(s) = v else {
                            return Err(ref218(file, idx, key));
                        };
                        set.insert(s.clone());
                    }
                    Ok(set)
                }
                _ => Err(ref218(file, idx, key)),
            }
        };

        let dialect_id = req_str("dialect_id")?;
        if rows.contains_key(&dialect_id) {
            return Err(ref218(file, idx, "dialect_id"));
        }
        let source_id = req_str("source_id")?;
        let vendor = req_str("vendor")?;
        let version = req_str("version")?;
        let container_s = req_str("container")?;
        let container = ContainerKind::parse(&container_s)
            .ok_or_else(|| ref218(file, idx, "container"))?;
        let cells_s = req_str("cells")?;
        let cells = CellEncoding::parse(&cells_s).ok_or_else(|| ref218(file, idx, "cells"))?;
        let vintage = req_str("vintage")?;
        let crs = opt_str("crs")?;
        let time_zone = opt_str("time_zone")?;
        let absence = req_str_set("absence")?;
        let suppressed = req_str_set("suppressed")?;
        let max_bytes = req_u64("max_bytes")?;
        let max_rows = req_u64("max_rows")?;

        if !absence.is_disjoint(&suppressed) {
            return Err(ref260(&format!(
                "dialects.{}.row_{idx}.shared_token",
                loc_seg(file)
            )));
        }
        if container.requires_crs() && crs.is_none() {
            return Err(ref218(file, idx, "crs"));
        }

        let columns = parse_columns(file, idx, t, units)?;
        if columns.iter().any(|c| matches!(c.role, ColumnRole::Time)) && time_zone.is_none() {
            return Err(ref218(file, idx, "time_zone"));
        }

        let row = DialectRow {
            dialect_id: dialect_id.clone(),
            source_id,
            vendor,
            version,
            container,
            cells,
            vintage,
            crs,
            time_zone,
            absence,
            suppressed,
            max_bytes,
            max_rows,
            columns,
        };
        rows.insert(dialect_id, row);
    }

    Ok(DialectRegistry { rows })
}

fn parse_columns(
    file: &str,
    row_idx: usize,
    dialect_table: &TomlTable,
    units: &UnitRegistry,
) -> Result<Vec<DialectColumn>, Refusal> {
    let Some(TomlValue::Array(raw_cols)) = dialect_table.get("column") else {
        return Err(ref218(file, row_idx, "column"));
    };
    if raw_cols.is_empty() {
        return Err(ref218(file, row_idx, "column"));
    }
    let mut seen_names = BTreeSet::new();
    let mut out = Vec::with_capacity(raw_cols.len());

    for raw in raw_cols {
        let TomlValue::Table(ct) = raw else {
            return Err(ref218(file, row_idx, "column"));
        };
        for (k, _) in &ct.entries {
            if !COLUMN_KEYS.contains(&k.as_str()) {
                return Err(ref218(file, row_idx, k));
            }
        }
        let source = match ct.get("source") {
            Some(TomlValue::Str(s)) if trimmed_nonempty(s) => s.clone(),
            _ => return Err(ref218(file, row_idx, "source")),
        };
        if !seen_names.insert(source.clone()) {
            return Err(ref218(file, row_idx, "source"));
        }
        let role_s = match ct.get("role") {
            Some(TomlValue::Str(s)) => s.as_str(),
            _ => return Err(ref218(file, row_idx, "role")),
        };
        let role = match role_s {
            "id" => ColumnRole::Id,
            "time" => ColumnRole::Time,
            "text" => ColumnRole::Text,
            "bytes" => ColumnRole::Bytes,
            "pii" => ColumnRole::Pii,
            "qty" => {
                let kind_s = match ct.get("kind") {
                    Some(TomlValue::Str(s)) => s.as_str(),
                    _ => return Err(ref218(file, row_idx, "kind")),
                };
                let kind: QuantityKind = kind_s
                    .parse()
                    .map_err(|_| ref218(file, row_idx, "kind"))?;
                let method_s = match ct.get("method") {
                    Some(TomlValue::Str(s)) if trimmed_nonempty(s) => s.clone(),
                    _ => return Err(ref218(file, row_idx, "method")),
                };
                let method = MethodEditionId::new(method_s)
                    .map_err(|_| ref218(file, row_idx, "method"))?;
                let unit_id = match ct.get("unit") {
                    Some(TomlValue::Int(n)) if *n > 0 => {
                        u32::try_from(*n).map(MeasUnit).map_err(|_| ref218(file, row_idx, "unit"))?
                    }
                    _ => return Err(ref218(file, row_idx, "unit")),
                };
                if units.row(unit_id).is_none() {
                    return Err(ref218(file, row_idx, "unit"));
                }
                let bases = match ct.get("bases") {
                    Some(TomlValue::Array(arr)) => {
                        let mut set = BasisSet::new();
                        for v in arr {
                            let TomlValue::Str(bs) = v else {
                                return Err(ref218(file, row_idx, "bases"));
                            };
                            let tag = BasisTag::parse(bs)
                                .map_err(|_| ref218(file, row_idx, "bases"))?;
                            set.insert(tag);
                        }
                        set
                    }
                    _ => return Err(ref218(file, row_idx, "bases")),
                };
                // Validate any cited Rule:/Merch: log-scale identifiers against BD-035's registry.
                let cites_rule_or_merch = bases
                    .iter()
                    .any(|b| matches!(b, BasisTag::Rule(_) | BasisTag::Merch(_)));
                if cites_rule_or_merch {
                    for tag in &bases {
                        match tag {
                            BasisTag::Rule(id) if units.rule_edition(id).is_none() => {
                                return Err(ref218(file, row_idx, "bases"));
                            }
                            BasisTag::Merch(id) if units.merch_spec(id).is_none() => {
                                return Err(ref218(file, row_idx, "bases"));
                            }
                            _ => {}
                        }
                    }
                    if let Err(err) = units.validate_log_scale_basis(&bases) {
                        return Err(match err {
                            UnitsError::LogRuleMix => {
                                Refusal::at(REF_106, "dialects.log_scale.merch_rule_mismatch")
                                    .expect("owned refusal 106")
                            }
                            _ => ref218(file, row_idx, "bases"),
                        });
                    }
                }
                let support_s = match ct.get("support") {
                    Some(TomlValue::Str(s)) => s.as_str(),
                    _ => return Err(ref218(file, row_idx, "support")),
                };
                let support = SupportTag::parse(support_s)
                    .ok_or_else(|| ref218(file, row_idx, "support"))?;
                ColumnRole::Qty(QtyColumnSpec {
                    kind,
                    method,
                    unit: unit_id,
                    bases,
                    support,
                })
            }
            _ => return Err(ref218(file, row_idx, "role")),
        };
        if !matches!(role, ColumnRole::Qty(_)) {
            for qty_only in ["kind", "method", "unit", "bases", "support"] {
                if ct.get(qty_only).is_some() {
                    return Err(ref218(file, row_idx, qty_only));
                }
            }
        }
        out.push(DialectColumn { source, role });
    }
    Ok(out)
}

/// Bind `(dialect_id, source_id, vendor, version)` strictly before parsing any inbound byte.
/// Refuses `FFOREST-REF-260` (exit 3) on missing row or mismatched `source_id`/`vendor`/`version`.
pub fn bind<'a>(
    reg: &'a DialectRegistry,
    dialect_id: &str,
    source_id: &str,
    vendor: &str,
    version: &str,
) -> Result<&'a DialectRow, Refusal> {
    let Some(row) = reg.get(dialect_id) else {
        return Err(ref260(&format!(
            "dialects.bind.missing.{}",
            loc_seg(dialect_id)
        )));
    };
    if row.source_id != source_id || row.vendor != vendor || row.version != version {
        return Err(ref260(&format!(
            "dialects.bind.mismatch.{}",
            loc_seg(dialect_id)
        )));
    }
    Ok(row)
}

/// Check combining two `qty` dialect columns in a single claim using WP-01's basis / log-rule guards:
/// - Mixing distinct log-rule editions or merchandising specs -> `FFOREST-REF-106` (exit 3).
/// - Mixing incompatible mass/moisture/bark/solid-stacked bases or dimensions -> `FFOREST-REF-105` (exit 3).
pub fn check_qty_pool_compatibility(
    a: &QtyColumnSpec,
    b: &QtyColumnSpec,
    units: &UnitRegistry,
) -> Result<(), Refusal> {
    let combined: BasisSet = a.bases.union(&b.bases).cloned().collect();
    let rules = combined
        .iter()
        .filter(|t| matches!(t, BasisTag::Rule(_)))
        .count();
    let merch = combined
        .iter()
        .filter(|t| matches!(t, BasisTag::Merch(_)))
        .count();
    if rules > 1 || merch > 1 {
        return Err(
            Refusal::at(REF_106, "dialects.pool.log_rule_mix").expect("owned refusal 106"),
        );
    }
    if (rules == 1 || merch == 1)
        && let Err(UnitsError::LogRuleMix) = units.validate_log_scale_basis(&combined)
    {
        return Err(
            Refusal::at(REF_106, "dialects.pool.log_rule_merch_mix").expect("owned refusal 106"),
        );
    }
    let row_a = units.row(a.unit);
    let row_b = units.row(b.unit);
    if let (Some(ra), Some(rb)) = (row_a, row_b)
        && (ra.dimension == QuantityKind::LogScaleBoardFeet)
            != (rb.dimension == QuantityKind::LogScaleBoardFeet)
    {
        return Err(
            Refusal::at(REF_106, "dialects.pool.log_scale_vs_volume").expect("owned refusal 106"),
        );
    }
    // Delegate basis-group conflict check via `UnitRegistry::validate_value` (G-UNIT-1 -> 105).
    if a.bases != b.bases {
        let probe = fforest_core::units::QtyValue {
            v: 1.0,
            unit: a.unit,
            bases: combined,
        };
        if let Err(err) = units.validate_value(&probe)
            && matches!(err, UnitsError::BasisMismatch)
        {
            return Err(
                Refusal::at(REF_105, "dialects.pool.basis_mismatch").expect("owned refusal 105"),
            );
        }
        return Err(
            Refusal::at(REF_105, "dialects.pool.basis_mismatch").expect("owned refusal 105"),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let units = UnitRegistry::embedded().unwrap();
        let raw = include_bytes!("../tests/fixtures/quarantine/dialects.toml");
        let reg = parse_bytes("dialects.toml", raw, &units).unwrap();
        assert_eq!(reg.len(), 2);
        let ldaf = bind(&reg, "fx.ldaf.quarterly.v1", "ldaf.quarterly", "LDAF", "2026-q1").unwrap();
        assert_eq!(ldaf.max_bytes, 65536);
        assert_eq!(ldaf.max_rows, 1000);
        assert_eq!(ldaf.pii_columns(), vec!["owner_name".to_owned()]);
        assert_eq!(ldaf.cells, CellEncoding::Plain);

        // Outside §30.6 TOML subset (inline table) -> 527 (exit 8).
        let inline = b"[[dialect]]\nextra = { a = 1 }\n";
        let err = parse_bytes("bad_subset.toml", inline, &units).unwrap_err();
        assert_eq!(err.code(), REF_527);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn schema_violations_218() {
        let units = UnitRegistry::embedded().unwrap();
        let cases: &[(&str, &str, &str, &str)] = &[
            (
                "dup_id.toml",
                "row_1",
                "dialect_id",
                r#"
[[dialect]]
dialect_id = "fx.dup"
source_id = "s"
vendor = "v"
version = "1"
container = "csv"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
max_rows = 10
[[dialect.column]]
source = "id"
role = "id"

[[dialect]]
dialect_id = "fx.dup"
source_id = "s"
vendor = "v"
version = "2"
container = "csv"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
max_rows = 10
[[dialect.column]]
source = "id"
role = "id"
"#,
            ),
            (
                "unknown_key.toml",
                "row_0",
                "bogus_key",
                r#"
[[dialect]]
dialect_id = "fx.unk"
source_id = "s"
vendor = "v"
version = "1"
container = "csv"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
max_rows = 10
bogus_key = "nope"
[[dialect.column]]
source = "id"
role = "id"
"#,
            ),
            (
                "missing_max_rows.toml",
                "row_0",
                "max_rows",
                r#"
[[dialect]]
dialect_id = "fx.nocap"
source_id = "s"
vendor = "v"
version = "1"
container = "csv"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
[[dialect.column]]
source = "id"
role = "id"
"#,
            ),
            (
                "missing_crs.toml",
                "row_0",
                "crs",
                r#"
[[dialect]]
dialect_id = "fx.gpkg"
source_id = "s"
vendor = "v"
version = "1"
container = "gpkg"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
max_rows = 10
[[dialect.column]]
source = "id"
role = "id"
"#,
            ),
            (
                "missing_tz.toml",
                "row_0",
                "time_zone",
                r#"
[[dialect]]
dialect_id = "fx.tz"
source_id = "s"
vendor = "v"
version = "1"
container = "csv"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
max_rows = 10
[[dialect.column]]
source = "ts"
role = "time"
"#,
            ),
            (
                "incomplete_qty.toml",
                "row_0",
                "support",
                r#"
[[dialect]]
dialect_id = "fx.qty"
source_id = "s"
vendor = "v"
version = "1"
container = "csv"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
max_rows = 10
[[dialect.column]]
source = "wt"
role = "qty"
kind = "Mass"
method = "m.v1"
unit = 3
bases = ["Green"]
"#,
            ),
            (
                "unknown_unit.toml",
                "row_0",
                "unit",
                r#"
[[dialect]]
dialect_id = "fx.u"
source_id = "s"
vendor = "v"
version = "1"
container = "csv"
cells = "plain"
vintage = "2026"
absence = []
suppressed = []
max_bytes = 100
max_rows = 10
[[dialect.column]]
source = "wt"
role = "qty"
kind = "Mass"
method = "m.v1"
unit = 99999
bases = ["Green"]
support = "County"
"#,
            ),
        ];

        for (file, expected_row, expected_key, src) in cases {
            let err = parse_bytes(file, src.as_bytes(), &units).unwrap_err();
            assert_eq!(err.code(), REF_218, "case {file}");
            assert_eq!(err.exit().0, 8, "case {file}");
            let loc = err.where_().as_str();
            assert!(loc.contains(file), "{file}: loc={loc}");
            assert!(loc.contains(expected_row), "{file}: loc={loc}");
            assert!(loc.contains(expected_key), "{file}: loc={loc}");
        }

        // Shared token stays 260 (exit 3), NOT 218.
        let shared = r#"
[[dialect]]
dialect_id = "fx.shared"
source_id = "s"
vendor = "v"
version = "1"
container = "csv"
cells = "plain"
vintage = "2026"
absence = ["NA", "-"]
suppressed = ["*", "-"]
max_bytes = 100
max_rows = 10
[[dialect.column]]
source = "id"
role = "id"
"#;
        let es = parse_bytes("shared.toml", shared.as_bytes(), &units).unwrap_err();
        assert_eq!(es.code(), REF_260);
        assert_eq!(es.exit().0, 3);
    }

    #[test]
    fn log_scale_label_rows() {
        let base_units = include_str!("../../../../registries/units.toml");
        let with_label = format!(
            "{base_units}\n\
[[rule_edition]]\n\
id = \"fx-doyle-label\"\n\
family = \"doyle\"\n\
source = \"https://example.gov/ldaf-doyle\"\n\
\n\
[[merch_spec]]\n\
id = \"fx-doyle-empty\"\n\
rule_edition = \"fx-doyle-label\"\n\
limits = []\n\
deductions = []\n"
        );
        let units = UnitRegistry::parse(with_label.as_bytes()).unwrap();

        let dialect_src = r#"
[[dialect]]
dialect_id = "fx.doyle.v1"
source_id = "ldaf.quarterly"
vendor = "LDAF"
version = "2026-q1"
container = "csv"
cells = "plain"
vintage = "2026q1"
absence = ["NA"]
suppressed = ["*"]
max_bytes = 4096
max_rows = 100
[[dialect.column]]
source = "vol"
role = "qty"
kind = "LogScaleBoardFeet"
method = "ldaf.doyle.v1"
unit = 17
bases = ["Rule:fx-doyle-label", "Merch:fx-doyle-empty"]
support = "Region"
"#;
        let reg = parse_bytes("doyle.toml", dialect_src.as_bytes(), &units).unwrap();
        let row = reg.get("fx.doyle.v1").unwrap();
        let ColumnRole::Qty(spec) = &row.columns[0].role else {
            panic!("expected qty");
        };
        assert!(spec.bases.contains(&BasisTag::parse("Rule:fx-doyle-label").unwrap()));
        assert!(spec.bases.contains(&BasisTag::parse("Merch:fx-doyle-empty").unwrap()));

        // Non-empty `limits` refused by BD-035's validator.
        let bad_limits = format!(
            "{base_units}\n\
[[rule_edition]]\n\
id = \"fx-doyle-label\"\n\
family = \"doyle\"\n\
source = \"https://example.gov/ldaf-doyle\"\n\
\n\
[[merch_spec]]\n\
id = \"fx-doyle-bad\"\n\
rule_edition = \"fx-doyle-label\"\n\
limits = [\"min_dib=8in\"]\n\
deductions = []\n"
        );
        assert!(UnitRegistry::parse(bad_limits.as_bytes()).is_err());

        // Citing a `Rule:` id absent from `units.toml` refuses 218.
        let embedded = UnitRegistry::embedded().unwrap();
        assert_eq!(
            parse_bytes("doyle.toml", dialect_src.as_bytes(), &embedded)
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn sqlite_literal_grammar() {
        assert_eq!(parse_sqlite_literal("NULL").unwrap(), SqliteLiteral::Null);
        assert_eq!(parse_sqlite_literal("0").unwrap(), SqliteLiteral::Integer(0));
        assert_eq!(parse_sqlite_literal("-42").unwrap(), SqliteLiteral::Integer(-42));
        assert_eq!(parse_sqlite_literal("i64_bad").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("+1").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal(" 1").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("1.5").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("'it''s'").unwrap(), SqliteLiteral::Text("it's".into()));
        assert_eq!(parse_sqlite_literal("'bad'quote'").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("bare").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("X''").unwrap(), SqliteLiteral::Blob(vec![]));
        assert_eq!(
            parse_sqlite_literal("X'DEADBEEF'").unwrap(),
            SqliteLiteral::Blob(vec![0xDE, 0xAD, 0xBE, 0xEF])
        );
        assert_eq!(parse_sqlite_literal("x'00'").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("X'0a'").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("X'ABC'").unwrap_err().code().0, 261);
        assert_eq!(
            parse_sqlite_literal("F3FB999999999999A").unwrap(),
            SqliteLiteral::RealBits(0.1_f64.to_bits())
        );
        assert_eq!(parse_sqlite_literal("F3fb999999999999a").unwrap_err().code().0, 261);
        assert_eq!(parse_sqlite_literal("F3FB99").unwrap_err().code().0, 261);
    }

    #[test]
    fn real_bits_roundtrip() {
        let samples: [u64; 7] = [
            0.0_f64.to_bits(),
            (-0.0_f64).to_bits(),
            0.1_f64.to_bits(),
            f64::MIN_POSITIVE.to_bits(),
            1u64, // smallest positive subnormal
            f64::INFINITY.to_bits(),
            f64::NEG_INFINITY.to_bits(),
        ];
        for bits in samples {
            let tok = format!("F{bits:016X}");
            assert_eq!(parse_sqlite_literal(&tok).unwrap(), SqliteLiteral::RealBits(bits));
        }
    }

    #[test]
    fn rfc4180_quoting() {
        let fields = vec![
            "'plain'".to_owned(),
            "'has,comma'".to_owned(),
            "'has\"quote'".to_owned(),
            "'line1\r\nline2'".to_owned(),
            "'line1\nline2'".to_owned(),
            "NULL".to_owned(),
        ];
        let encoded_line: Vec<String> = fields.iter().map(|f| encode_rfc4180_field(f)).collect();
        let csv = format!("c0,c1,c2,c3,c4,c5\r\n{}\r\n", encoded_line.join(","));
        let (header, parsed) = parse_rfc4180_csv(csv.as_bytes()).unwrap();
        assert_eq!(header, vec!["c0", "c1", "c2", "c3", "c4", "c5"]);
        assert_eq!(parsed, vec![fields]);
        // Unquoted stray quote and unclosed quote refuse 261.
        assert_eq!(parse_rfc4180_csv(b"a\"b\r\n").unwrap_err().code().0, 261);
        assert_eq!(parse_rfc4180_csv(b"\"unclosed\r\n").unwrap_err().code().0, 261);
    }

    #[test]
    fn missing_dialect_row_260() {
        let units = UnitRegistry::embedded().unwrap();
        let reg = parse_bytes("empty.toml", b"", &units).unwrap();
        let err = bind(&reg, "fia.fiadb.missing.v1", "fia.fiadb.tx", "usfs", "2026")
            .unwrap_err();
        assert_eq!(err.code(), REF_260);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn conservation_identity() {
        use fforest_core::data_contract::{EmittedRow, QuarantineReport, RowState};
        use fforest_core::ids::{Digest32, Sha256};
        let rows: Vec<EmittedRow> = (1..=10)
            .map(|r| EmittedRow {
                row: r,
                state: if r <= 6 {
                    RowState::Emitted
                } else if r <= 8 {
                    RowState::Redacted
                } else {
                    RowState::NotObservable
                },
                cells: Vec::new(),
            })
            .collect();
        let ok = QuarantineReport {
            source_id: "fia.fiadb.tx".into(),
            dialect_id: "fia.fiadb.tree.v1".into(),
            vendor: "usfs".into(),
            version: "2026".into(),
            input_sha256: Sha256([0u8; 32]),
            max_bytes: 1_000_000,
            max_rows: 1_000,
            rows_read: 10,
            rows_emitted: 6,
            rows_redacted: 2,
            rows_not_observable: 2,
            rows_dropped: 0,
            notices: Vec::new(),
            pii_tokens_detected: 0,
            cas_digest: Digest32([0u8; 32]),
            stderr_digest: None,
            transferred: true,
        };
        crate::quarantine::verify_conservation(&ok, &rows).expect("conservation holds");

        let dropped = QuarantineReport {
            rows_dropped: 1,
            rows_emitted: 5,
            ..ok.clone()
        };
        assert_eq!(
            crate::quarantine::verify_conservation(&dropped, &rows)
                .unwrap_err()
                .code()
                .0,
            261
        );

        let mismatch = QuarantineReport {
            rows_emitted: 5,
            ..ok
        };
        assert_eq!(
            crate::quarantine::verify_conservation(&mismatch, &rows)
                .unwrap_err()
                .code()
                .0,
            261
        );
    }
}
