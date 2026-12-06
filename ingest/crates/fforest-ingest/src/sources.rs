//! Ingest-only SQLite source-reader boundary (`BD-091`, §33.4, §30.11).
//!
//! Under `xtask check-caps` / `check-layers`, `fsqlite` is confined strictly to
//! `fforest-ingest::sources` and `fforest-geo::gpkg`. External crate admission of
//! `fsqlite = "=0.5.1"` (plus its transitive `deny.toml` / `franken-stack.lock` entries)
//! remains tracked on open bead `BD-091` (`ff-bd-091-yf3`).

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
