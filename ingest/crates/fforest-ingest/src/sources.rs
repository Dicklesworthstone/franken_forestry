//! Ingest-only SQLite source-reader boundary (`BD-091`, `BD-100`, §33.4–§33.5, §30.11).
//!
//! Under `xtask check-caps` / `check-layers`, `fsqlite` is confined strictly to
//! `fforest-ingest::sources` and `fforest-geo::gpkg`. External crate admission of
//! `fsqlite = "=0.5.1"` (plus its transitive `deny.toml` / `franken-stack.lock` entries)
//! remains tracked on open bead `BD-091` (`ff-bd-091-yf3`).
//!
//! Never reads wall-clock or monotonic system timers directly (§30.11 planted CI negative).

pub mod auctions_drivers;
pub mod federal_at_risk;
pub mod fiadb;
mod fiadb_week1;
pub mod fsql02;
pub mod hazard;
pub mod rasters_soils;
pub mod southern_prices;
pub mod week1;

use std::collections::BTreeMap;

use fforest_core::refusal::Refusal;

/// Owned SQLite scalar representation returned across the `sources` boundary without
/// leaking any `fsqlite` type into sibling modules or `main`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SqlValue {
    Null,
    Integer(i64),
    /// Exact IEEE-754 binary64 bit pattern (`f64::to_bits`), matching `EmittedCell::Real`.
    RealBits(u64),
    Text(String),
    Blob(Vec<u8>),
}

impl SqlValue {
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(n) => Some(*n),
            Self::Text(s) => s.parse::<i64>().ok(),
            _ => None,
        }
    }

    pub fn as_id_string(&self) -> Option<String> {
        match self {
            Self::Text(s) => Some(s.clone()),
            Self::Integer(n) => Some(n.to_string()),
            _ => None,
        }
    }
}

/// Owned table snapshot returned by [`read_table`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableData {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<SqlValue>>,
}

impl TableData {
    /// Convert each row into a deterministic `column_name -> &SqlValue` map.
    pub fn row_maps(&self) -> Vec<BTreeMap<&str, &SqlValue>> {
        self.rows
            .iter()
            .map(|vals| {
                self.columns
                    .iter()
                    .zip(vals.iter())
                    .map(|(c, v)| (c.as_str(), v))
                    .collect()
            })
            .collect()
    }
}

/// Generic read-only SQLite table backend confined to `fforest-ingest::sources`.
///
/// Once `fsqlite = "=0.5.1"` is admitted on `BD-091`, the `fsqlite::blocking` adapter
/// implements this trait directly without changing callers in [`fiadb`].
pub trait TableReader {
    fn read_table(&self, table: &str) -> Result<TableData, Refusal>;
}

/// Read one named table through `reader` (`BD-091` generic `sources::read_table` seam).
pub fn read_table(reader: &dyn TableReader, table: &str) -> Result<TableData, Refusal> {
    reader.read_table(table)
}
