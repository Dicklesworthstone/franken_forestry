//! FMT-CARDCONV-1 card-convention registry at string level (§32.5, §32.10, BD-022; LEAD DECISION B3D-WP-00-24).
//!
//! `registries/card_conventions.toml` gives a FrankenSim material card's dimensional moisture axis an explicit basis
//! (INV-CARD-2). At M0 each `[[convention]]` row is four strings: `pack`, `axis`, `basis` (one dotted spelling,
//! B3D-WP-00-16) and `citation` (`"<pack>/manifest.tsv:<line>"`). [`load_card_conventions`] reads bytes, not paths;
//! [`basis_for`] returns the registered basis or FFOREST-REF-531 CardBasisUnmapped. BD-449 (WP-14) maps the strings
//! to the §8.4 `CardBasis`, `SgBasis` and `MoistureBasis` types and owns the typed reading.
//!
//! This module sits beside [`crate::registry`] rather than inside it: `registry.rs` stays byte-identical with
//! `crates/xtask/src/toml.rs` (B3D-WP-00-10), which a BD-028 test enforces.

use std::collections::BTreeSet;
use std::fmt;

use crate::registry::{self, Document, SubsetViolation, Table, Value};

/// The file name a refusal reports.
pub const CARD_CONVENTIONS_TOML: &str = "registries/card_conventions.toml";
/// FFOREST-REF-531 CardBasisUnmapped (§32.11).
pub const CARD_BASIS_UNMAPPED: u16 = 531;
/// Spine §S10 exit for 531.
pub const CARD_BASIS_UNMAPPED_EXIT: i32 = 3;
/// The five fixed basis spellings; `Gravity.AtMoisture.<num>/<den>` is the sixth (B3D-WP-00-16).
pub const FIXED_BASES: [&str; 5] = [
    "Dimensional",
    "Gravity.Basic",
    "Gravity.OvenDryVolume",
    "Moisture.WetBasis",
    "Moisture.DryBasis",
];

const KEYS: [&str; 4] = ["pack", "axis", "basis", "citation"];

/// One FMT-CARDCONV-1 `[[convention]]` row (§32.10 `CardConvention`, string level).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardConventionRow {
    pub pack: String,
    pub axis: String,
    pub basis: String,
    pub citation: String,
}

/// A registry that cannot be loaded: outside the §30.6 subset (527), or a malformed FMT-CARDCONV-1 row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    Subset(SubsetViolation),
    /// A row defect: an unknown or missing key, a non-string value, a basis outside the six spellings, a citation not
    /// of the form `"<pack>/manifest.tsv:<line>"`, or a duplicate (pack, axis). `row` is the 1-based row number.
    /// The plan assigns these no refusal code.
    Malformed {
        row: Option<usize>,
        reason: String,
    },
}

impl RegistryError {
    /// 527 for a subset violation; `None` for a row defect.
    pub fn code(&self) -> Option<u16> {
        match self {
            RegistryError::Subset(v) => Some(v.code),
            RegistryError::Malformed { .. } => None,
        }
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegistryError::Subset(v) => write!(f, "{v}"),
            RegistryError::Malformed {
                row: Some(n),
                reason,
            } => {
                write!(
                    f,
                    "{CARD_CONVENTIONS_TOML}: [[convention]] row {n}: {reason}"
                )
            }
            RegistryError::Malformed { row: None, reason } => {
                write!(f, "{CARD_CONVENTIONS_TOML}: {reason}")
            }
        }
    }
}

impl std::error::Error for RegistryError {}

/// FFOREST-REF-531 CardBasisUnmapped: a consumed SG or moisture property has no basis mapping (§32.11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardBasisUnmapped {
    pub pack: String,
    pub axis: String,
}

impl CardBasisUnmapped {
    pub fn code(&self) -> u16 {
        CARD_BASIS_UNMAPPED
    }

    pub fn exit(&self) -> i32 {
        CARD_BASIS_UNMAPPED_EXIT
    }
}

impl fmt::Display for CardBasisUnmapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-531 CardBasisUnmapped: pack `{}` axis `{}` has no basis mapping (add a convention row or use \
             the basis-named property)",
            self.pack, self.axis
        )
    }
}

impl std::error::Error for CardBasisUnmapped {}

fn malformed(row: Option<usize>, reason: impl Into<String>) -> RegistryError {
    RegistryError::Malformed {
        row,
        reason: reason.into(),
    }
}

/// A decimal with no sign and no leading zero.
fn plain_decimal(s: &str) -> Option<u64> {
    let ok =
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'));
    if ok { s.parse().ok() } else { None }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// One of the six dotted basis spellings; `Gravity.AtMoisture.<num>/<den>` takes a reduced Ratio string (den > 0).
pub fn is_basis(s: &str) -> bool {
    if FIXED_BASES.contains(&s) {
        return true;
    }
    let Some(ratio) = s.strip_prefix("Gravity.AtMoisture.") else {
        return false;
    };
    let Some((num, den)) = ratio.split_once('/') else {
        return false;
    };
    match (plain_decimal(num), plain_decimal(den)) {
        (Some(n), Some(d)) => d > 0 && gcd(n, d) == 1,
        _ => false,
    }
}

/// `"<pack>/manifest.tsv:<line>"` for this row's pack, the line a positive decimal.
fn citation_ok(pack: &str, citation: &str) -> bool {
    citation
        .strip_prefix(pack)
        .and_then(|rest| rest.strip_prefix("/manifest.tsv:"))
        .and_then(plain_decimal)
        .is_some_and(|line| line > 0)
}

/// Read FMT-CARDCONV-1 bytes. An absent `convention` key is an empty registry.
pub fn load_card_conventions(bytes: &[u8]) -> Result<Vec<CardConventionRow>, RegistryError> {
    let doc = registry::parse(CARD_CONVENTIONS_TOML, bytes).map_err(RegistryError::Subset)?;
    let mut rows = Vec::new();
    for (key, value) in &doc.root.entries {
        let (true, Value::Array(items)) = (key == "convention", value) else {
            return Err(malformed(
                None,
                format!("top-level `{key}` is not FMT-CARDCONV-1 (only [[convention]] rows)"),
            ));
        };
        for (i, item) in items.iter().enumerate() {
            let n = Some(i + 1);
            let Value::Table(t) = item else {
                return Err(malformed(None, "`convention` must be an array of tables"));
            };
            rows.push(row_from(t, n)?);
        }
    }
    let mut seen = BTreeSet::new();
    for (i, r) in rows.iter().enumerate() {
        if !seen.insert((r.pack.as_str(), r.axis.as_str())) {
            return Err(malformed(
                Some(i + 1),
                format!("duplicate (pack, axis) = (`{}`, `{}`)", r.pack, r.axis),
            ));
        }
    }
    Ok(rows)
}

fn row_from(t: &Table, n: Option<usize>) -> Result<CardConventionRow, RegistryError> {
    for (key, _) in &t.entries {
        if !KEYS.contains(&key.as_str()) {
            return Err(malformed(
                n,
                format!("`{key}` is not an FMT-CARDCONV-1 field (pack, axis, basis, citation)"),
            ));
        }
    }
    let field = |key: &str| match t.get(key) {
        Some(Value::Str(s)) => Ok(s.clone()),
        Some(_) => Err(malformed(n, format!("`{key}` must be a string"))),
        None => Err(malformed(n, format!("missing `{key}`"))),
    };
    let row = CardConventionRow {
        pack: field("pack")?,
        axis: field("axis")?,
        basis: field("basis")?,
        citation: field("citation")?,
    };
    if !is_basis(&row.basis) {
        return Err(malformed(
            n,
            format!(
                "basis `{}` is not one of the six dotted spellings (Dimensional, Gravity.Basic, Gravity.OvenDryVolume, \
                 Gravity.AtMoisture.<num>/<den>, Moisture.WetBasis, Moisture.DryBasis)",
                row.basis
            ),
        ));
    }
    if !citation_ok(&row.pack, &row.citation) {
        return Err(malformed(
            n,
            format!(
                "citation `{}` is not \"{}/manifest.tsv:<line>\" with a positive line",
                row.citation, row.pack
            ),
        ));
    }
    Ok(row)
}

/// The canonical registry bytes of `rows` (BD-028's canonical form, keys in FMT-CARDCONV-1 order).
pub fn to_canonical(rows: &[CardConventionRow]) -> Vec<u8> {
    let mut doc = Document::default();
    if !rows.is_empty() {
        let items = rows
            .iter()
            .map(|r| {
                let mut t = Table::default();
                for (k, v) in KEYS.iter().zip([&r.pack, &r.axis, &r.basis, &r.citation]) {
                    t.entries.push(((*k).to_owned(), Value::Str(v.clone())));
                }
                Value::Table(t)
            })
            .collect();
        doc.root
            .entries
            .push(("convention".to_owned(), Value::Array(items)));
    }
    registry::to_canonical(&doc)
}

/// The registered basis of (pack, axis): exact match, no prefix or case folding; else 531.
pub fn basis_for<'a>(
    rows: &'a [CardConventionRow],
    pack: &str,
    axis: &str,
) -> Result<&'a str, CardBasisUnmapped> {
    rows.iter()
        .find(|r| r.pack == pack && r.axis == axis)
        .map(|r| r.basis.as_str())
        .ok_or_else(|| CardBasisUnmapped {
            pack: pack.to_owned(),
            axis: axis.to_owned(),
        })
}

#[cfg(test)]
mod tests;
