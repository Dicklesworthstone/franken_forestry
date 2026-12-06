//! S0 `FMT-CROSS-1` row type and decoder for `registries/crossings.toml`
//! (§30.5, §30.8; `BD-117`, LEAD DECISIONS B3D-WP-00-16, B3D-WP-00-18, B3D-LEAD-21a).
//!
//! Pure std-only decoder with zero filesystem I/O. `xtask check-crossings` keeps its own
//! std-only reader because tooling links no forestry crate (B3D-WP-00-10);
//! `fforest_core::assurance::tests::crossings_s0_decoder_golden` freezes byte-level agreement
//! over `registries/crossings.toml`. Note: `FMT-CROSS-1` is not listed in P-4.

use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use crate::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields};
use crate::registry::{self, Value as TomlValue};

/// Repository-relative canonical path of the crossings registry.
pub const CROSSINGS_PATH: &str = "registries/crossings.toml";

const CROSSING_KEYS: [&str; 5] = ["crossing", "from", "to", "formats", "owner"];

/// §30.8 workspace / process closure identifier (B3D-WP-00-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClosureId {
    Main,
    Ingest,
    WorkerFsim,
    Mcp,
    ExternalFa,
    Experimental,
}

impl ClosureId {
    /// All six §30.8 closure variants in canonical order.
    pub const ALL: &'static [Self] = &[
        Self::Main,
        Self::Ingest,
        Self::WorkerFsim,
        Self::Mcp,
        Self::ExternalFa,
        Self::Experimental,
    ];

    /// Canonical §30.8 / `registries/crossings.toml` variant spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Main => "Main",
            Self::Ingest => "Ingest",
            Self::WorkerFsim => "WorkerFsim",
            Self::Mcp => "Mcp",
            Self::ExternalFa => "ExternalFa",
            Self::Experimental => "Experimental",
        }
    }

    /// Parse a §30.8 closure variant spelling.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "Main" => Some(Self::Main),
            "Ingest" => Some(Self::Ingest),
            "WorkerFsim" => Some(Self::WorkerFsim),
            "Mcp" => Some(Self::Mcp),
            "ExternalFa" => Some(Self::ExternalFa),
            "Experimental" => Some(Self::Experimental),
            _ => None,
        }
    }
}

impl fmt::Display for ClosureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ClosureId {
    type Err = CanonicalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or_else(|| CanonicalError::new(0, format!("unknown ClosureId `{s}`")))
    }
}

impl Canonical for ClosureId {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = String::from_value(value)?;
        Self::from_str(&s)
    }
}

/// One `[[crossing]]` row of `registries/crossings.toml` (B3D-WP-00-18, B3D-LEAD-21a).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CrossingRow {
    pub crossing: String,
    pub from: ClosureId,
    pub to: ClosureId,
    pub formats: Vec<String>,
    pub owner: String,
}

impl Canonical for CrossingRow {
    fn to_value(&self) -> Value {
        obj([
            ("crossing", self.crossing.to_value()),
            ("formats", self.formats.to_value()),
            ("from", self.from.to_value()),
            ("owner", self.owner.to_value()),
            ("to", self.to.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["crossing", "formats", "from", "owner", "to"])?;
        let crossing = String::from_value(value.get("crossing").expect("checked"))?;
        let from = ClosureId::from_value(value.get("from").expect("checked"))?;
        let to = ClosureId::from_value(value.get("to").expect("checked"))?;
        let formats = Vec::<String>::from_value(value.get("formats").expect("checked"))?;
        let owner = String::from_value(value.get("owner").expect("checked"))?;
        if crossing.is_empty() || owner.is_empty() || formats.is_empty() {
            return Err(CanonicalError::new(0, "empty CrossingRow field"));
        }
        if formats.iter().any(String::is_empty) {
            return Err(CanonicalError::new(0, "empty format id in CrossingRow"));
        }
        Ok(Self {
            crossing,
            from,
            to,
            formats,
            owner,
        })
    }
}

/// Defect returned when decoding `registries/crossings.toml` (`522` ClosureCrossing or
/// `527` RegistryOutsideSubset, both exit 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrossingError {
    pub code: u16,
    pub locator: String,
    pub detail: String,
}

impl CrossingError {
    fn ref522(locator: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: 522,
            locator: locator.into(),
            detail: detail.into(),
        }
    }

    fn ref527(locator: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: 527,
            locator: locator.into(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for CrossingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{} ({}): {}",
            self.code, self.locator, self.detail
        )
    }
}

/// Decode `registries/crossings.toml` under the §30.6 TOML subset (B3D-LEAD-21a).
///
/// - Syntax outside the §30.6 TOML subset returns code `527`.
/// - Unexpected keys, missing/empty fields, unknown `ClosureId`, empty/non-string `formats`,
///   or duplicate `(crossing, from, to)` tuples return code `522`.
pub fn decode_crossings_toml(bytes: &[u8]) -> Result<Vec<CrossingRow>, CrossingError> {
    let doc = registry::parse(CROSSINGS_PATH, bytes)
        .map_err(|e| CrossingError::ref527("crossings.toml.subset", e.to_string()))?;

    for (k, _) in &doc.root.entries {
        if k != "crossing" {
            return Err(CrossingError::ref522(
                format!("crossings.toml.root.{k}"),
                format!("unexpected top-level key `{k}`"),
            ));
        }
    }

    let items: &[TomlValue] = match doc.root.get("crossing") {
        None => &[],
        Some(TomlValue::Array(arr)) => arr,
        Some(_) => {
            return Err(CrossingError::ref522(
                "crossings.toml.crossing",
                "`crossing` must be [[crossing]] tables",
            ));
        }
    };

    let mut seen = BTreeSet::new();
    let mut rows = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let loc = format!("crossings.toml.row_{idx}");
        let TomlValue::Table(table) = item else {
            return Err(CrossingError::ref522(loc, "crossing entry is not a table"));
        };
        for (k, _) in &table.entries {
            if !CROSSING_KEYS.contains(&k.as_str()) {
                return Err(CrossingError::ref522(
                    format!("{loc}.{k}"),
                    format!("unexpected key `{k}`"),
                ));
            }
        }
        let read_str = |key: &str| -> Result<String, CrossingError> {
            match table.get(key) {
                Some(TomlValue::Str(s)) if !s.is_empty() => Ok(s.clone()),
                Some(TomlValue::Str(_)) => Err(CrossingError::ref522(
                    format!("{loc}.{key}"),
                    format!("`{key}` must be non-empty"),
                )),
                Some(_) => Err(CrossingError::ref522(
                    format!("{loc}.{key}"),
                    format!("`{key}` must be a string"),
                )),
                None => Err(CrossingError::ref522(
                    format!("{loc}.{key}"),
                    format!("missing required key `{key}`"),
                )),
            }
        };
        let crossing = read_str("crossing")?;
        let owner = read_str("owner")?;
        let from_raw = read_str("from")?;
        let from = ClosureId::parse(&from_raw).ok_or_else(|| {
            CrossingError::ref522(
                format!("{loc}.from"),
                format!("unknown ClosureId `{from_raw}`"),
            )
        })?;
        let to_raw = read_str("to")?;
        let to = ClosureId::parse(&to_raw).ok_or_else(|| {
            CrossingError::ref522(format!("{loc}.to"), format!("unknown ClosureId `{to_raw}`"))
        })?;
        let formats = match table.get("formats") {
            Some(TomlValue::Array(arr)) if !arr.is_empty() => {
                let mut out = Vec::with_capacity(arr.len());
                for entry in arr {
                    match entry {
                        TomlValue::Str(s) if !s.is_empty() => out.push(s.clone()),
                        _ => {
                            return Err(CrossingError::ref522(
                                format!("{loc}.formats"),
                                "every `formats` entry must be a non-empty string",
                            ));
                        }
                    }
                }
                out
            }
            Some(TomlValue::Array(_)) => {
                return Err(CrossingError::ref522(
                    format!("{loc}.formats"),
                    "`formats` must not be empty",
                ));
            }
            Some(_) => {
                return Err(CrossingError::ref522(
                    format!("{loc}.formats"),
                    "`formats` must be an array of strings",
                ));
            }
            None => {
                return Err(CrossingError::ref522(
                    format!("{loc}.formats"),
                    "missing required key `formats`",
                ));
            }
        };

        if !seen.insert((crossing.clone(), from, to)) {
            return Err(CrossingError::ref522(
                loc,
                format!("duplicate crossing row (`{crossing}`, {from} -> {to})"),
            ));
        }

        rows.push(CrossingRow {
            crossing,
            from,
            to,
            formats,
            owner,
        });
    }
    Ok(rows)
}

/// True iff `row` represents an INV-SUB-1 disk crossing into `Main` eligible for `exchange/`.
///
/// Process/pipe crossings (`ExternalFa` <-> `Main` such as `FMT-FAINTENT-1`, and `Mcp` <-> `Main`
/// such as `FMT-ENV-1`) and outbound crossings (`to != Main`, e.g. `FMT-MILLKEY-1`) are excluded.
pub fn is_disk_crossing_to_main(row: &CrossingRow) -> bool {
    row.to == ClosureId::Main && matches!(row.from, ClosureId::Ingest | ClosureId::WorkerFsim)
}

/// Sorted unique set of `exchange/` format IDs admitted into `Main` by `rows`.
pub fn listed_exchange_formats(rows: &[CrossingRow]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for row in rows {
        if is_disk_crossing_to_main(row) {
            for fmt_id in &row.formats {
                out.insert(fmt_id.clone());
            }
        }
    }
    out
}
