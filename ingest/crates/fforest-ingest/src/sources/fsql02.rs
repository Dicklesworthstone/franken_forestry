//! §30.11 `FMT-FSQL02-1` cell rendering, disjoint storage-class framing, scope filtering,
//! and sorted multiset per-table hashing (`BD-113`, reused by `BD-905`; `B3D-WP-03-59`, `-67`).
//!
//! Framing schema (§30.11 fence, verbatim tag values):
//! - `Fsql02Tag`: `Null = 1`, `Integer = 2`, `Real = 3`, `Text = 4`, `Blob = 5`.
//! - Each cell is `u8` tag || `u64le` byte length || rendered §30.11 bytes.
//! - Each row is its framed cells in declared (`PRAGMA table_info`) column order.
//! - Rows sort bytewise keeping duplicates.
//! - Table hash is `derive_key("FMT-FSQL02-1")` over concatenated sorted rows, beside row count.
//!
//! REAL values are NEVER rendered with decimal `quote()`: every REAL uses exact IEEE-754
//! binary64 bits (`'F' || uppercase 16-hex`, e.g. `0.1` -> `F3FB999999999999A`).
//!
//! Confinement invariants: zero `unsafe`, zero subprocess execution, zero clocks, zero network.

use std::collections::BTreeSet;

use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, Refusal};

use super::{SqlValue, TableData};

/// BLAKE3 `derive_key` domain for `FMT-FSQL02-1` per-table multiset digests.
pub const FORMAT_FSQL02_1: &str = "FMT-FSQL02-1";

/// SQLite probe confirming the pinned binary exposes built-in `ieee754_to_blob` (§30.11).
pub const FSQL02_IEEE754_PROBE_SQL: &str = "SELECT hex(ieee754_to_blob(0.1));";

/// Expected uppercase IEEE-754 binary64 hex string for `0.1` (`0x3FB999999999999A`).
pub const FSQL02_IEEE754_PROBE_EXPECTED: &str = "3FB999999999999A";

/// Disjoint SQLite storage-class tags for `FMT-FSQL02-1` (§30.11 rust fence, B3D-WP-03-67).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fsql02Tag {
    Null = 1,
    Integer = 2,
    Real = 3,
    Text = 4,
    Blob = 5,
}

impl Fsql02Tag {
    /// Decode a raw `u8` tag byte into its storage-class tag.
    pub const fn from_u8(byte: u8) -> Option<Self> {
        match byte {
            1 => Some(Self::Null),
            2 => Some(Self::Integer),
            3 => Some(Self::Real),
            4 => Some(Self::Text),
            5 => Some(Self::Blob),
            _ => None,
        }
    }

    /// Parse SQLite's `typeof(c)` string (`null`, `integer`, `real`, `text`, `blob`).
    pub fn from_sqlite_typeof(kind: &str) -> Option<Self> {
        match kind {
            "null" => Some(Self::Null),
            "integer" => Some(Self::Integer),
            "real" => Some(Self::Real),
            "text" => Some(Self::Text),
            "blob" => Some(Self::Blob),
            _ => None,
        }
    }
}

/// Format an uppercase hex representation of `bytes`.
fn upper_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 0x0f)] as char);
    }
    out
}

/// Render one [`SqlValue`] into its exact §30.11 storage-class tag and byte slice:
/// - `Null` -> `(Null, b"NULL")`
/// - `Integer(n)` -> `(Integer, decimal ASCII)`
/// - `RealBits(bits)` -> `(Real, b"F" || 16 uppercase IEEE-754 hex digits)`
/// - `Text(s)` -> `(Text, "'" || s with embedded ' doubled || "'")`
/// - `Blob(b)` -> `(Blob, "X'" || uppercase hex || "'")`
pub fn render_cell(val: &SqlValue) -> (Fsql02Tag, Vec<u8>) {
    match val {
        SqlValue::Null => (Fsql02Tag::Null, b"NULL".to_vec()),
        SqlValue::Integer(n) => (Fsql02Tag::Integer, n.to_string().into_bytes()),
        SqlValue::RealBits(bits) => (Fsql02Tag::Real, format!("F{bits:016X}").into_bytes()),
        SqlValue::Text(s) => {
            let mut out = String::with_capacity(s.len() + 2);
            out.push('\'');
            for ch in s.chars() {
                if ch == '\'' {
                    out.push('\'');
                }
                out.push(ch);
            }
            out.push('\'');
            (Fsql02Tag::Text, out.into_bytes())
        }
        SqlValue::Blob(b) => {
            let mut out = String::with_capacity(b.len() * 2 + 3);
            out.push_str("X'");
            out.push_str(&upper_hex(b));
            out.push('\'');
            (Fsql02Tag::Blob, out.into_bytes())
        }
    }
}

/// Double-quote a SQLite identifier safely (`"` doubled).
pub fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

/// Return the §30.11 `sqlite3` SQL expression for one declared column name.
pub fn sqlite3_cell_select_expr(column_name: &str) -> String {
    let q = quote_ident(column_name);
    format!("CASE typeof({q}) WHEN 'real' THEN 'F' || hex(ieee754_to_blob({q})) ELSE quote({q}) END")
}

/// Frame one pre-rendered cell as `FMT-FSQL02-1`: `u8` tag || `u64le` length || `rendered`.
pub fn frame_cell(tag: Fsql02Tag, rendered: &[u8]) -> Vec<u8> {
    let len = rendered.len() as u64;
    let mut out = Vec::with_capacity(1 + 8 + rendered.len());
    out.push(tag as u8);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(rendered);
    out
}

/// Render and frame a single [`SqlValue`].
pub fn frame_sql_value(val: &SqlValue) -> Vec<u8> {
    let (tag, rendered) = render_cell(val);
    frame_cell(tag, &rendered)
}

/// Render and frame one row in declared column order.
pub fn frame_row(cells: &[SqlValue]) -> Vec<u8> {
    let mut out = Vec::new();
    for val in cells {
        let (tag, rendered) = render_cell(val);
        out.push(tag as u8);
        out.extend_from_slice(&(rendered.len() as u64).to_le_bytes());
        out.extend_from_slice(&rendered);
    }
    out
}

/// Strictly decode one `FMT-FSQL02-1` framed row into `(Fsql02Tag, rendered_bytes)` pairs,
/// refusing `FFOREST-REF-218` on invalid tag bytes or truncated frames.
pub fn parse_framed_row(bytes: &[u8]) -> Result<Vec<(Fsql02Tag, Vec<u8>)>, Refusal> {
    let mut cursor = 0usize;
    let mut out = Vec::new();
    while cursor < bytes.len() {
        let tag = Fsql02Tag::from_u8(bytes[cursor]).ok_or_else(|| {
            Refusal::at(REF_218, "fsql02.frame.invalid_tag").expect("owned refusal 218")
        })?;
        cursor += 1;
        if bytes.len().saturating_sub(cursor) < 8 {
            return Err(
                Refusal::at(REF_218, "fsql02.frame.truncated_len").expect("owned refusal 218")
            );
        }
        let mut len_buf = [0u8; 8];
        len_buf.copy_from_slice(&bytes[cursor..cursor + 8]);
        cursor += 8;
        let len_u64 = u64::from_le_bytes(len_buf);
        let len = usize::try_from(len_u64).map_err(|_| {
            Refusal::at(REF_218, "fsql02.frame.length_overflow").expect("owned refusal 218")
        })?;
        if bytes.len().saturating_sub(cursor) < len {
            return Err(
                Refusal::at(REF_218, "fsql02.frame.truncated_payload").expect("owned refusal 218")
            );
        }
        out.push((tag, bytes[cursor..cursor + len].to_vec()));
        cursor += len;
    }
    Ok(out)
}

/// Sort framed rows bytewise keeping duplicates, then compute `derive_key("FMT-FSQL02-1")`
/// over the concatenated sorted rows alongside the total row count.
pub fn table_hash(mut rows: Vec<Vec<u8>>) -> (Digest32, u64) {
    rows.sort();
    let count = rows.len() as u64;
    let total_bytes: usize = rows.iter().map(Vec::len).sum();
    let mut stream = Vec::with_capacity(total_bytes);
    for row in &rows {
        stream.extend_from_slice(row);
    }
    (Digest32::derive(FORMAT_FSQL02_1, &stream), count)
}

/// Frame and hash a [`TableData`] snapshot in declared column order.
/// Refuses `FFOREST-REF-218` if any row's arity differs from `data.columns.len()`.
pub fn hash_table_data(data: &TableData) -> Result<(Digest32, u64), Refusal> {
    let expected_cols = data.columns.len();
    let mut framed = Vec::with_capacity(data.rows.len());
    for row in &data.rows {
        if row.len() != expected_cols {
            return Err(
                Refusal::at(REF_218, "fsql02.table.row_arity_mismatch").expect("owned refusal 218")
            );
        }
        framed.push(frame_row(row));
    }
    Ok(table_hash(framed))
}

/// True iff `name` is a SQLite internal table (`sqlite_*`, case-insensitive prefix).
pub fn is_sqlite_internal_table(name: &str) -> bool {
    name.len() >= 7 && name[..7].eq_ignore_ascii_case("sqlite_")
}

/// Shadow-table suffixes generated by SQLite R-tree virtual tables for GeoPackage spatial indexes.
const RTREE_SHADOW_SUFFIXES: [&str; 3] = ["_node", "_parent", "_rowid"];

/// True iff `name` is an excluded GeoPackage R-tree virtual table `rtree_<t>_<c>` or one of its
/// three shadow tables (`_node`, `_parent`, `_rowid`).
pub fn is_gpkg_rtree_table(name: &str, rtree_vtables: &BTreeSet<String>) -> bool {
    if rtree_vtables.contains(name) {
        return true;
    }
    for vtable in rtree_vtables {
        for suffix in RTREE_SHADOW_SUFFIXES {
            if let Some(stem) = name.strip_suffix(suffix)
                && stem == vtable
            {
                return true;
            }
        }
    }
    false
}

/// §30.11 `GATE-INT-FSQL-02` table scope predicate.
///
/// Includes every ordinary user table — including GeoPackage metadata tables (`gpkg_contents`,
/// `gpkg_spatial_ref_sys`, `gpkg_geometry_columns`, `gpkg_extensions`) and feature tables with
/// geometry BLOBs — while excluding `sqlite_*` internal tables (`sqlite_stat1`, `sqlite_sequence`,
/// etc.) and every registered GeoPackage R-tree virtual table `rtree_<t>_<c>` together with its
/// `_node`, `_parent`, and `_rowid` shadows.
pub fn is_in_scope_table(name: &str, rtree_vtables: &BTreeSet<String>) -> bool {
    !name.is_empty() && !is_sqlite_internal_table(name) && !is_gpkg_rtree_table(name, rtree_vtables)
}

/// Filter `schema_tables` into deterministic sorted order of in-scope user tables.
pub fn filter_in_scope_tables<'a>(
    schema_tables: impl IntoIterator<Item = &'a str>,
    rtree_vtables: &BTreeSet<String>,
) -> Vec<String> {
    let mut out: Vec<String> = schema_tables
        .into_iter()
        .filter(|name| is_in_scope_table(name, rtree_vtables))
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Deterministic `fsql_scope_mini` user table `t(a INTEGER, b REAL, c TEXT, d BLOB)` covering
/// all five storage classes, `0.1`, subnormal `5e-324`, `-0.0`, embedded single quote, blob hex,
/// a text cell matching the REAL 0.1 rendering string, NULL, and one duplicated row.
pub fn fsql_scope_mini_table_t() -> TableData {
    TableData {
        columns: vec!["a".into(), "b".into(), "c".into(), "d".into()],
        rows: vec![
            vec![
                SqlValue::Integer(1),
                SqlValue::RealBits(0.1_f64.to_bits()),
                SqlValue::Text("it's".into()),
                SqlValue::Blob(vec![0x0a, 0x1b]),
            ],
            vec![
                SqlValue::Integer(1),
                SqlValue::RealBits(0.1_f64.to_bits()),
                SqlValue::Text("it's".into()),
                SqlValue::Blob(vec![0x0a, 0x1b]),
            ],
            vec![
                SqlValue::Integer(-7),
                SqlValue::RealBits(5e-324_f64.to_bits()),
                SqlValue::Text("F3FB999999999999A".into()),
                SqlValue::Null,
            ],
            vec![
                SqlValue::Null,
                SqlValue::RealBits((-0.0_f64).to_bits()),
                SqlValue::Text(String::new()),
                SqlValue::Blob(Vec::new()),
            ],
        ],
    }
}

/// Independent cross-implementation golden `FMT-FSQL02-1` digest for [`fsql_scope_mini_table_t`]
/// (4 rows, 276 framed bytes), verified against `tools/bootchain/blake3_ref.py`.
pub const FSQL_SCOPE_MINI_GOLDEN_HEX: &str =
    "876cd990adf44429c26f882669aa67a7617eadb3ec9f8160a9d39d1e436dfd95";

/// Independent `FMT-FSQL02-1` digest for an empty table (`0` rows, `0` bytes).
pub const FSQL02_EMPTY_GOLDEN_HEX: &str =
    "7928501abd20286d92947125ff18296fe0468f7656b1930f94e3a512a48706fd";

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    pub(crate) fn framing_golden() {
        let data = fsql_scope_mini_table_t();
        let (digest, count) = hash_table_data(&data).expect("valid fixture table");
        assert_eq!(count, 4);
        let expected =
            Digest32::from_hex_full(FSQL_SCOPE_MINI_GOLDEN_HEX).expect("valid golden hex");
        assert_eq!(digest, expected);

        let (empty_digest, empty_count) = table_hash(Vec::new());
        assert_eq!(empty_count, 0);
        assert_eq!(
            empty_digest,
            Digest32::from_hex_full(FSQL02_EMPTY_GOLDEN_HEX).expect("valid empty golden hex")
        );
    }

    #[test]
    pub(crate) fn length_is_u64le() {
        let payload = vec![b'a'; 300];
        let framed = frame_cell(Fsql02Tag::Text, &payload);
        assert_eq!(framed.len(), 1 + 8 + 300);
        assert_eq!(framed[0], 4);
        assert_eq!(&framed[1..9], &[0x2C, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(&framed[9..], payload.as_slice());

        // Quoted 298-byte string renders to exactly 300 bytes including surrounding single quotes.
        let text_val = SqlValue::Text("x".repeat(298));
        let framed_val = frame_sql_value(&text_val);
        assert_eq!(framed_val[0], 4);
        assert_eq!(
            &framed_val[1..9],
            &[0x2C, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
    }

    #[test]
    fn real_bits_known_answers() {
        assert_eq!(
            render_cell(&SqlValue::RealBits(0.1_f64.to_bits())),
            (Fsql02Tag::Real, b"F3FB999999999999A".to_vec())
        );
        assert_eq!(
            render_cell(&SqlValue::RealBits(5e-324_f64.to_bits())),
            (Fsql02Tag::Real, b"F0000000000000001".to_vec())
        );
        assert_eq!(
            render_cell(&SqlValue::RealBits((-0.0_f64).to_bits())),
            (Fsql02Tag::Real, b"F8000000000000000".to_vec())
        );
        // -0.0 and +0.0 remain bit-distinct.
        assert_ne!(
            frame_sql_value(&SqlValue::RealBits((-0.0_f64).to_bits())),
            frame_sql_value(&SqlValue::RealBits(0.0_f64.to_bits()))
        );
    }

    #[test]
    fn quote_forms_and_roundtrip() {
        assert_eq!(
            render_cell(&SqlValue::Text("it's".into())),
            (Fsql02Tag::Text, b"'it''s'".to_vec())
        );
        assert_eq!(
            render_cell(&SqlValue::Blob(vec![0x0a, 0x1b])),
            (Fsql02Tag::Blob, b"X'0A1B'".to_vec())
        );
        assert_eq!(render_cell(&SqlValue::Null), (Fsql02Tag::Null, b"NULL".to_vec()));
        assert_eq!(
            render_cell(&SqlValue::Integer(-7)),
            (Fsql02Tag::Integer, b"-7".to_vec())
        );

        let row = &fsql_scope_mini_table_t().rows[0];
        let framed = frame_row(row);
        let parsed = parse_framed_row(&framed).expect("valid framed row");
        assert_eq!(parsed.len(), 4);
        assert_eq!(parsed[0], (Fsql02Tag::Integer, b"1".to_vec()));
        assert_eq!(parsed[1], (Fsql02Tag::Real, b"F3FB999999999999A".to_vec()));
        assert_eq!(parsed[2], (Fsql02Tag::Text, b"'it''s'".to_vec()));
        assert_eq!(parsed[3], (Fsql02Tag::Blob, b"X'0A1B'".to_vec()));

        // Corrupted tag or truncated payload refuses 218.
        let mut bad_tag = framed.clone();
        bad_tag[0] = 9;
        assert_eq!(parse_framed_row(&bad_tag).unwrap_err().code(), REF_218);
        assert_eq!(
            parse_framed_row(&framed[..framed.len() - 1])
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn sqlite3_expr_escapes_identifiers() {
        assert_eq!(
            sqlite3_cell_select_expr("col\"a"),
            "CASE typeof(\"col\"\"a\") WHEN 'real' THEN 'F' || hex(ieee754_to_blob(\"col\"\"a\")) ELSE quote(\"col\"\"a\") END"
        );
    }
}
