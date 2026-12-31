//! §30.11 strict `cells = "sqlite-literal"` literal parser, RFC 4180 CRLF CSV codec,
//! `ImportQuarantineRegion` cell reader hook, and `FMT-FSQL02-1` re-framer (`BD-905`,
//! `B3D-WP-03-55`, `B3D-WP-03-59`, `B3D-WP-03F-13`).
//!
//! Grammar (each CSV field after RFC 4180 unquoting MUST be exact — no extra whitespace,
//! no leading `+`, no lowercase `x'`/`a-f`, no decimal float `1.5`, no unquoted text):
//! - `NULL`
//! - INTEGER: optional `-` followed by one or more ASCII digits, fitting `i64`
//! - TEXT: `'` ... `'` with every embedded `'` strictly doubled (`''`)
//! - BLOB: `X'` followed by an even number of uppercase ASCII hex digits (`0-9A-F`) and `'`
//! - REAL: `F` followed by exactly 16 uppercase ASCII hex digits (`0-9A-F`), decoded as
//!   big-endian IEEE-754 binary64 bits (`u64`)
//!
//! Role enforcement (`B3D-WP-03F-13`):
//! - A REAL literal in any non-`qty` column refuses `FFOREST-REF-261` before publication.
//! - A BLOB literal in any non-`bytes` column refuses `FFOREST-REF-261` before publication.
//!
//! Confinement invariants: zero `unsafe`, zero subprocesses, zero clocks, zero network.

use fforest_core::data_contract::{EmittedCell, Untrusted};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_261, Refusal};
use fforest_core::units::ExactQty;

use crate::quarantine::CellOutcome;
use crate::sources::SqlValue;
use crate::sources::fsql02::{Fsql02Tag, frame_cell, render_cell, table_hash};

use super::{ColumnRole, DialectColumn, DialectRow};

fn ref261(loc: &str) -> Refusal {
    Refusal::at(REF_261, loc).expect("owned refusal 261")
}

/// Strictly parsed §30.11 SQLite literal token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SqliteLiteral {
    Null,
    Integer(i64),
    /// Exact big-endian IEEE-754 binary64 bit pattern from `F<16 uppercase hex>`.
    RealBits(u64),
    Text(String),
    Blob(Vec<u8>),
}

impl SqliteLiteral {
    /// Return the disjoint `FMT-FSQL02-1` storage-class tag (`BD-113`).
    pub const fn tag(&self) -> Fsql02Tag {
        match self {
            Self::Null => Fsql02Tag::Null,
            Self::Integer(_) => Fsql02Tag::Integer,
            Self::RealBits(_) => Fsql02Tag::Real,
            Self::Text(_) => Fsql02Tag::Text,
            Self::Blob(_) => Fsql02Tag::Blob,
        }
    }

    /// Convert to owned [`SqlValue`].
    pub fn into_sql_value(self) -> SqlValue {
        match self {
            Self::Null => SqlValue::Null,
            Self::Integer(n) => SqlValue::Integer(n),
            Self::RealBits(bits) => SqlValue::RealBits(bits),
            Self::Text(s) => SqlValue::Text(s),
            Self::Blob(b) => SqlValue::Blob(b),
        }
    }
}

const fn upper_hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn decode_upper_hex(s: &str, loc: &str) -> Result<Vec<u8>, Refusal> {
    let bytes = s.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(ref261(loc));
    }
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let hi = upper_hex_nibble(pair[0]).ok_or_else(|| ref261(loc))?;
        let lo = upper_hex_nibble(pair[1]).ok_or_else(|| ref261(loc))?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

/// Strictly parse one unquoted RFC 4180 CSV field under the §30.11 `sqlite-literal` grammar,
/// refusing `FFOREST-REF-261` (exit 8) on any malformed token.
pub fn parse_sqlite_literal(raw: &str) -> Result<SqliteLiteral, Refusal> {
    if raw.is_empty() {
        return Err(ref261("dialects.sqlite_literal.empty"));
    }
    if raw == "NULL" {
        return Ok(SqliteLiteral::Null);
    }
    let bytes = raw.as_bytes();

    // REAL: 'F' followed by exactly 16 uppercase ASCII hex digits.
    if let Some(hex) = raw.strip_prefix('F') {
        if hex.len() != 16 {
            return Err(ref261("dialects.sqlite_literal.real_hex_len"));
        }
        let decoded = decode_upper_hex(hex, "dialects.sqlite_literal.real_hex_case")?;
        let mut arr = [0u8; 8];
        arr.copy_from_slice(&decoded);
        return Ok(SqliteLiteral::RealBits(u64::from_be_bytes(arr)));
    }

    // BLOB: "X'" followed by even uppercase ASCII hex digits and "'".
    if let Some(rest) = raw.strip_prefix("X'") {
        let Some(hex) = rest.strip_suffix('\'') else {
            return Err(ref261("dialects.sqlite_literal.blob_unclosed"));
        };
        let decoded = decode_upper_hex(hex, "dialects.sqlite_literal.blob_hex")?;
        return Ok(SqliteLiteral::Blob(decoded));
    }

    // TEXT: single-quoted string with embedded single quotes strictly doubled.
    if bytes[0] == b'\'' {
        if bytes.len() < 2 || bytes[bytes.len() - 1] != b'\'' {
            return Err(ref261("dialects.sqlite_literal.text_unclosed"));
        }
        let inner = &raw[1..raw.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\'' {
                if chars.next() != Some('\'') {
                    return Err(ref261("dialects.sqlite_literal.text_unescaped_quote"));
                }
                out.push('\'');
            } else {
                out.push(ch);
            }
        }
        return Ok(SqliteLiteral::Text(out));
    }

    // INTEGER: optional '-' followed by one or more ASCII digits (NO leading '+', NO '.').
    let digits = raw.strip_prefix('-').unwrap_or(raw);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ref261("dialects.sqlite_literal.invalid_token"));
    }
    let val = raw
        .parse::<i64>()
        .map_err(|_| ref261("dialects.sqlite_literal.integer_overflow"))?;
    Ok(SqliteLiteral::Integer(val))
}

/// Strict `BD-905` [`crate::quarantine::CellReaderFn`] for `cells = "sqlite-literal"`.
///
/// Registered in `CellReaderRegistry::default()` with `transferred = true` (`B3D-WP-03-55`).
pub fn sqlite_literal_cell_reader(
    col: &DialectColumn,
    raw_cell: &str,
    row: &DialectRow,
    record_num: u64,
) -> Result<CellOutcome, Refusal> {
    if row.suppressed.contains(raw_cell) {
        return Ok(CellOutcome::Redacted);
    }
    if row.absence.contains(raw_cell) {
        return Ok(CellOutcome::NotObservable);
    }

    let lit = parse_sqlite_literal(raw_cell).map_err(|_| {
        ref261(&format!(
            "dialects.sqlite_literal.malformed.row_{record_num}"
        ))
    })?;

    match (&col.role, lit) {
        // Explicit absence must list "NULL" in dialect.absence; unlisted NULL is malformed.
        (_, SqliteLiteral::Null) => Err(ref261(&format!(
            "dialects.sqlite_literal.unlisted_null.row_{record_num}"
        ))),
        (ColumnRole::Qty(_), SqliteLiteral::RealBits(bits)) => {
            if f64::from_bits(bits).is_nan() {
                return Err(ref261(&format!(
                    "dialects.sqlite_literal.nan_real.row_{record_num}"
                )));
            }
            Ok(CellOutcome::Emitted(EmittedCell::Real(bits)))
        }
        // B3D-WP-03F-13: REAL outside qty refuses 261.
        (_, SqliteLiteral::RealBits(_)) => Err(ref261(&format!(
            "dialects.sqlite_literal.real_outside_qty.row_{record_num}"
        ))),
        (ColumnRole::Bytes, SqliteLiteral::Blob(b)) => {
            Ok(CellOutcome::Emitted(EmittedCell::Bytes(b)))
        }
        // B3D-WP-03F-13: BLOB outside bytes refuses 261.
        (_, SqliteLiteral::Blob(_)) => Err(ref261(&format!(
            "dialects.sqlite_literal.blob_outside_bytes.row_{record_num}"
        ))),
        (ColumnRole::Qty(spec), SqliteLiteral::Integer(n)) => Ok(CellOutcome::Emitted(
            EmittedCell::Qty(Some(ExactQty::new(i128::from(n), 0, spec.unit))),
        )),
        (ColumnRole::Qty(_), SqliteLiteral::Text(_)) => Err(ref261(&format!(
            "dialects.sqlite_literal.text_in_qty.row_{record_num}"
        ))),
        (ColumnRole::Bytes, _) => Err(ref261(&format!(
            "dialects.sqlite_literal.non_blob_in_bytes.row_{record_num}"
        ))),
        (ColumnRole::Id, SqliteLiteral::Text(s)) => Ok(CellOutcome::Emitted(EmittedCell::Id(s))),
        (ColumnRole::Id, SqliteLiteral::Integer(n)) => {
            Ok(CellOutcome::Emitted(EmittedCell::Id(n.to_string())))
        }
        (ColumnRole::Time, SqliteLiteral::Text(s)) => {
            Ok(CellOutcome::Emitted(EmittedCell::Time(s)))
        }
        (ColumnRole::Time, SqliteLiteral::Integer(n)) => {
            Ok(CellOutcome::Emitted(EmittedCell::Time(n.to_string())))
        }
        (ColumnRole::Text, SqliteLiteral::Text(s)) => {
            Ok(CellOutcome::Emitted(EmittedCell::Text(Untrusted(s))))
        }
        (ColumnRole::Text, SqliteLiteral::Integer(n)) => Ok(CellOutcome::Emitted(
            EmittedCell::Text(Untrusted(n.to_string())),
        )),
        (ColumnRole::Pii, _) => Err(ref261(&format!(
            "dialects.sqlite_literal.pii_not_stripped.row_{record_num}"
        ))),
    }
}

/// Encode one RFC 4180 CSV field (quoting iff it contains `,`, `"`, `\r`, or `\n`).
pub fn encode_rfc4180_field(field: &str) -> String {
    if field.contains([',', '"', '\r', '\n']) {
        let mut out = String::with_capacity(field.len() + 2);
        out.push('"');
        for ch in field.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
        out
    } else {
        field.to_owned()
    }
}

/// Format header + §30.11 `SqlValue` rows as strict RFC 4180 CSV with CRLF record separators.
pub fn format_sqlite_literal_csv(columns: &[String], rows: &[Vec<SqlValue>]) -> Result<Vec<u8>, Refusal> {
    let mut out = String::new();
    for (idx, col) in columns.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&encode_rfc4180_field(col));
    }
    out.push_str("\r\n");

    for row in rows {
        if row.len() != columns.len() {
            return Err(ref261("dialects.sqlite_literal.csv_encode_arity"));
        }
        for (idx, val) in row.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let (_, rendered) = render_cell(val);
            let s = std::str::from_utf8(&rendered)
                .map_err(|_| ref261("dialects.sqlite_literal.csv_encode_utf8"))?;
            out.push_str(&encode_rfc4180_field(s));
        }
        out.push_str("\r\n");
    }
    Ok(out.into_bytes())
}

/// Strictly parse RFC 4180 CSV bytes (supports CRLF or LF line endings; rejects unclosed quotes,
/// trailing characters after closing quote, or bare CR inside unquoted fields).
///
/// Returns `(header, data_rows)` where an empty trailing record after the final newline is omitted.
pub fn parse_rfc4180_csv(bytes: &[u8]) -> Result<(Vec<String>, Vec<Vec<String>>), Refusal> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| ref261("dialects.rfc4180.invalid_utf8"))?;
    if text.is_empty() {
        return Err(ref261("dialects.rfc4180.empty"));
    }
    let raw = text.as_bytes();
    let mut i = 0usize;
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut cur_row: Vec<String> = Vec::new();
    let mut in_record = false;

    while i < raw.len() {
        in_record = true;
        if raw[i] == b'"' {
            i += 1;
            let mut field = String::new();
            let mut closed = false;
            while i < raw.len() {
                if raw[i] == b'"' {
                    if i + 1 < raw.len() && raw[i + 1] == b'"' {
                        field.push('"');
                        i += 2;
                    } else {
                        i += 1;
                        closed = true;
                        break;
                    }
                } else {
                    let ch = text[i..].chars().next().expect("valid utf8 boundary");
                    field.push(ch);
                    i += ch.len_utf8();
                }
            }
            if !closed {
                return Err(ref261("dialects.rfc4180.unclosed_quote"));
            }
            cur_row.push(field);
            if i < raw.len() {
                if raw[i] == b',' {
                    i += 1;
                    // Trailing comma at EOF yields an empty field; before CR/LF the next iteration
                    // emits that empty field and terminates the record.
                    if i == raw.len() {
                        cur_row.push(String::new());
                    }
                } else if raw[i] == b'\r' {
                    if i + 1 >= raw.len() || raw[i + 1] != b'\n' {
                        return Err(ref261("dialects.rfc4180.bare_cr"));
                    }
                    i += 2;
                    records.push(std::mem::take(&mut cur_row));
                    in_record = false;
                } else if raw[i] == b'\n' {
                    i += 1;
                    records.push(std::mem::take(&mut cur_row));
                    in_record = false;
                } else {
                    return Err(ref261("dialects.rfc4180.garbage_after_quote"));
                }
            }
        } else {
            let start = i;
            while i < raw.len() && !matches!(raw[i], b',' | b'\r' | b'\n' | b'"') {
                i += 1;
            }
            if i < raw.len() && raw[i] == b'"' {
                return Err(ref261("dialects.rfc4180.quote_in_unquoted_field"));
            }
            cur_row.push(text[start..i].to_owned());
            if i < raw.len() {
                if raw[i] == b',' {
                    i += 1;
                    if i == raw.len() {
                        cur_row.push(String::new());
                    }
                } else if raw[i] == b'\r' {
                    if i + 1 >= raw.len() || raw[i + 1] != b'\n' {
                        return Err(ref261("dialects.rfc4180.bare_cr"));
                    }
                    i += 2;
                    records.push(std::mem::take(&mut cur_row));
                    in_record = false;
                } else if raw[i] == b'\n' {
                    i += 1;
                    records.push(std::mem::take(&mut cur_row));
                    in_record = false;
                }
            }
        }
    }
    if in_record {
        records.push(cur_row);
    }
    if records.is_empty() {
        return Err(ref261("dialects.rfc4180.missing_header"));
    }
    let header = records.remove(0);
    let ncols = header.len();
    for r in &records {
        if r.len() != ncols {
            return Err(ref261("dialects.rfc4180.ragged_row"));
        }
    }
    Ok((header, records))
}

/// Unquote one single RFC 4180 field token (convenience helper for callers & grammar tests).
pub fn unquote_rfc4180_field(raw: &str) -> Result<String, Refusal> {
    let line = format!("{raw}\r\n");
    let (hdr, rows) = parse_rfc4180_csv(line.as_bytes())?;
    if !rows.is_empty() || hdr.len() != 1 {
        return Err(ref261("dialects.rfc4180.not_single_field"));
    }
    Ok(hdr.into_iter().next().expect("len == 1"))
}

/// Parse an exported `sqlite-literal` RFC 4180 CSV and recompute its `FMT-FSQL02-1`
/// `(hash, count)` by calling `BD-113`'s [`frame_cell`] and [`table_hash`] directly
/// (never a copy; `B3D-WP-03-59 (3)`).
pub fn reframe_sqlite_literal_csv_fsql02(
    csv_bytes: &[u8],
) -> Result<(Vec<String>, Digest32, u64), Refusal> {
    let (header, records) = parse_rfc4180_csv(csv_bytes)?;
    let mut framed_rows = Vec::with_capacity(records.len());
    for rec in &records {
        let mut row_buf = Vec::new();
        for field in rec {
            let lit = parse_sqlite_literal(field)?;
            let framed = frame_cell(lit.tag(), field.as_bytes());
            row_buf.extend_from_slice(&framed);
        }
        framed_rows.push(row_buf);
    }
    let (digest, count) = table_hash(framed_rows);
    Ok((header, digest, count))
}

/// Helper framing one raw `sqlite-literal` field directly via `BD-113`'s [`frame_cell`].
pub fn frame_sqlite_literal_field(raw: &str) -> Result<Vec<u8>, Refusal> {
    let lit = parse_sqlite_literal(raw)?;
    Ok(frame_cell(lit.tag(), raw.as_bytes()))
}

#[cfg(test)]
mod trailing_comma_tests {
    use super::*;

    #[test]
    fn parse_rfc4180_csv_preserves_trailing_empty_fields_before_lf_crlf_and_eof() {
        let lf = b"a,b,c\n1,2,\n\"x\",\"y\",\n";
        let (hdr, rows) = parse_rfc4180_csv(lf).expect("LF trailing comma");
        assert_eq!(hdr, vec!["a", "b", "c"]);
        assert_eq!(rows, vec![vec!["1", "2", ""], vec!["x", "y", ""]]);

        let crlf = b"a,b,c\r\n1,2,\r\n\"x\",,\r\n";
        let (hdr2, rows2) = parse_rfc4180_csv(crlf).expect("CRLF trailing comma");
        assert_eq!(hdr2, vec!["a", "b", "c"]);
        assert_eq!(rows2, vec![vec!["1", "2", ""], vec!["x", "", ""]]);

        let eof = b"a,b,c\n1,2,";
        let (hdr3, rows3) = parse_rfc4180_csv(eof).expect("EOF trailing comma");
        assert_eq!(hdr3, vec!["a", "b", "c"]);
        assert_eq!(rows3, vec![vec!["1", "2", ""]]);
    }
}
