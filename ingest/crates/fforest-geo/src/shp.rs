//! Pure-Rust ESRI Shapefile (`.shp`, `.shx`, `.dbf`, `.prj`, `.cpg`) reader and writer
//! (`BD-135` Scope §§3, 4, 8, 13; bytes-in, zero filesystem/clock/process I/O).
//!
//! - Polygon rings are classified strictly by ESRI winding using L-05 exact predicates
//!   (clockwise = exterior shell, counter-clockwise = interior hole), and holes are assigned to
//!   their containing shell via L-05 point-in-ring predicates. A hole inside no shell refuses
//!   `FFOREST-REF-131` (`InvalidGeometry`, exit 3).
//! - Deleted DBF records (`0x2A`) are skipped and counted in `Layer::dropped_deleted`.
//! - DBF numeric (`N`) fields preserve exact text as `Value::Decimal(String)`.
//! - Unsupported shape types (MultiPatch 31, undeclared Z/M without `drop_zm = true`),
//!   `.shp`/`.shx`/`.dbf` disagreements, truncated records, and undeclared non-ASCII DBF text
//!   refuse `FFOREST-REF-158` (`UnsupportedSourceEncoding`, exit 3) with zero partial layer.

use fforest_core::refusal::{REF_131, REF_158, Refusal};

use crate::vector::model::{
    CrsEvidence, Feature, Geometry, Layer, Polygon, ReadOptions, Ring, Value,
};
use crate::vector::predicates::Sign;
use crate::vector::validate::{exact_ring_area_sign_f64, point_strictly_in_ring_f64};

const FILE_CODE: i32 = 9994;
const VERSION: i32 = 1000;
const HEADER_LEN: usize = 100;

fn ref_158(locator: &str) -> Refusal {
    Refusal::at(REF_158, locator).expect("registered REF_158")
}

fn ref_131(fid: u64, ring: usize, reason: &str) -> Refusal {
    Refusal::at(
        REF_131,
        format!("geo.shp.invalid.stage2.fid_{fid}.ring_{ring}.{reason}"),
    )
    .expect("registered REF_131")
}

/// Serialized shapefile member bytes produced by [`write`] for bit-exact round-trip testing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapefileBytes {
    pub shp: Vec<u8>,
    pub shx: Vec<u8>,
    pub dbf: Vec<u8>,
    pub prj: Option<Vec<u8>>,
    pub cpg: Vec<u8>,
}

// ----------------------------------------------------------------------------- Byte helpers

fn be_i32(buf: &[u8], off: usize) -> Result<i32, Refusal> {
    let end = off
        .checked_add(4)
        .ok_or_else(|| ref_158("geo.shp.be_i32_overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or_else(|| ref_158("geo.shp.be_i32_eof"))?;
    Ok(i32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn le_i32(buf: &[u8], off: usize) -> Result<i32, Refusal> {
    let end = off
        .checked_add(4)
        .ok_or_else(|| ref_158("geo.shp.le_i32_overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or_else(|| ref_158("geo.shp.le_i32_eof"))?;
    Ok(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn le_u16(buf: &[u8], off: usize) -> Result<u16, Refusal> {
    let end = off
        .checked_add(2)
        .ok_or_else(|| ref_158("geo.shp.le_u16_overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or_else(|| ref_158("geo.shp.le_u16_eof"))?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn le_u32(buf: &[u8], off: usize) -> Result<u32, Refusal> {
    let end = off
        .checked_add(4)
        .ok_or_else(|| ref_158("geo.shp.le_u32_overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or_else(|| ref_158("geo.shp.le_u32_eof"))?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn le_f64(buf: &[u8], off: usize) -> Result<f64, Refusal> {
    let end = off
        .checked_add(8)
        .ok_or_else(|| ref_158("geo.shp.le_f64_overflow"))?;
    let s = buf
        .get(off..end)
        .ok_or_else(|| ref_158("geo.shp.le_f64_eof"))?;
    Ok(f64::from_le_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

// ----------------------------------------------------------------------------- DBF + CPG

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextEncoding {
    UndeclaredAsciiOnly,
    Ascii,
    Utf8,
    Windows1252,
}

fn resolve_encoding(cpg: Option<&[u8]>, ldid: u8) -> Result<TextEncoding, Refusal> {
    if let Some(raw) = cpg {
        let s = std::str::from_utf8(raw)
            .map_err(|_| ref_158("geo.shp.cpg_non_utf8"))?
            .trim();
        if s.eq_ignore_ascii_case("UTF-8")
            || s.eq_ignore_ascii_case("UTF8")
            || s == "65001"
        {
            return Ok(TextEncoding::Utf8);
        }
        if s.eq_ignore_ascii_case("ASCII") || s.eq_ignore_ascii_case("US-ASCII") {
            return Ok(TextEncoding::Ascii);
        }
        if s.eq_ignore_ascii_case("1252")
            || s.eq_ignore_ascii_case("CP1252")
            || s.eq_ignore_ascii_case("WINDOWS-1252")
            || s.eq_ignore_ascii_case("ISO-8859-1")
            || s.eq_ignore_ascii_case("LATIN1")
        {
            return Ok(TextEncoding::Windows1252);
        }
        return Err(ref_158("geo.shp.cpg_unsupported"));
    }
    match ldid {
        0x00 => Ok(TextEncoding::UndeclaredAsciiOnly),
        0x03 | 0x57 => Ok(TextEncoding::Windows1252),
        _ => Ok(TextEncoding::UndeclaredAsciiOnly),
    }
}

fn decode_cp1252(bytes: &[u8]) -> String {
    const CP1252_HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}',
        '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        if (0x80..=0x9F).contains(&b) {
            out.push(CP1252_HIGH[(b - 0x80) as usize]);
        } else {
            out.push(char::from(b));
        }
    }
    out
}

fn decode_text(bytes: &[u8], enc: TextEncoding) -> Result<String, Refusal> {
    match enc {
        TextEncoding::UndeclaredAsciiOnly => {
            if bytes.iter().any(|&b| b >= 0x80) {
                return Err(ref_158("geo.shp.dbf_non_ascii_undeclared_codepage"));
            }
            let s = std::str::from_utf8(bytes).map_err(|_| ref_158("geo.shp.dbf_ascii_err"))?;
            Ok(s.to_owned())
        }
        TextEncoding::Ascii => {
            if bytes.iter().any(|&b| b >= 0x80) {
                return Err(ref_158("geo.shp.dbf_non_ascii_in_ascii_cpg"));
            }
            let s = std::str::from_utf8(bytes).map_err(|_| ref_158("geo.shp.dbf_ascii_err"))?;
            Ok(s.to_owned())
        }
        TextEncoding::Utf8 => {
            let s = std::str::from_utf8(bytes).map_err(|_| ref_158("geo.shp.dbf_invalid_utf8"))?;
            Ok(s.to_owned())
        }
        TextEncoding::Windows1252 => Ok(decode_cp1252(bytes)),
    }
}

struct DbfField {
    name: String,
    kind: u8,
    len: usize,
}

struct DbfRow {
    deleted: bool,
    attrs: Vec<(String, Value)>,
}

fn parse_dbf(dbf: &[u8], cpg: Option<&[u8]>) -> Result<Vec<DbfRow>, Refusal> {
    if dbf.len() < 33 {
        return Err(ref_158("geo.shp.dbf_header_truncated"));
    }
    let num_records = le_u32(dbf, 4)? as usize;
    let header_len = le_u16(dbf, 8)? as usize;
    let record_len = le_u16(dbf, 10)? as usize;
    let ldid = dbf[29];
    if header_len < 33 || header_len > dbf.len() || record_len < 1 {
        return Err(ref_158("geo.shp.dbf_header_invalid"));
    }
    let enc = resolve_encoding(cpg, ldid)?;

    let mut fields = Vec::new();
    let mut off = 32usize;
    let mut expected_rec_len = 1usize; // deletion flag byte
    loop {
        if off >= header_len {
            return Err(ref_158("geo.shp.dbf_missing_terminator"));
        }
        if dbf[off] == 0x0D {
            break;
        }
        if off + 32 > header_len {
            return Err(ref_158("geo.shp.dbf_field_desc_truncated"));
        }
        let desc = &dbf[off..off + 32];
        let name_end = desc[0..11].iter().position(|&b| b == 0).unwrap_or(11);
        let name = std::str::from_utf8(&desc[0..name_end])
            .map_err(|_| ref_158("geo.shp.dbf_field_name_utf8"))?
            .to_owned();
        let kind = desc[11];
        if !matches!(kind, b'C' | b'N' | b'F' | b'L' | b'D') {
            return Err(ref_158("geo.shp.dbf_unsupported_field_type"));
        }
        let len = usize::from(desc[16]);
        if len == 0 {
            return Err(ref_158("geo.shp.dbf_zero_field_len"));
        }
        expected_rec_len = expected_rec_len
            .checked_add(len)
            .ok_or_else(|| ref_158("geo.shp.dbf_rec_len_overflow"))?;
        fields.push(DbfField { name, kind, len });
        off += 32;
    }
    if expected_rec_len != record_len {
        return Err(ref_158("geo.shp.dbf_record_len_mismatch"));
    }

    let records_bytes = num_records
        .checked_mul(record_len)
        .ok_or_else(|| ref_158("geo.shp.dbf_records_overflow"))?;
    let records_end = header_len
        .checked_add(records_bytes)
        .ok_or_else(|| ref_158("geo.shp.dbf_records_end_overflow"))?;
    if records_end > dbf.len() {
        return Err(ref_158("geo.shp.dbf_records_truncated"));
    }

    let mut rows = Vec::with_capacity(num_records);
    for r in 0..num_records {
        let rec = &dbf[header_len + r * record_len..header_len + (r + 1) * record_len];
        let deleted = match rec[0] {
            0x20 => false,
            0x2A => true,
            _ => return Err(ref_158("geo.shp.dbf_invalid_delete_flag")),
        };
        if deleted {
            rows.push(DbfRow {
                deleted: true,
                attrs: Vec::new(),
            });
            continue;
        }
        let mut attrs = Vec::with_capacity(fields.len());
        let mut pos = 1usize;
        for f in &fields {
            let raw = &rec[pos..pos + f.len];
            pos += f.len;
            let val = match f.kind {
                b'C' => {
                    let mut end = raw.len();
                    while end > 0 && matches!(raw[end - 1], b' ' | 0) {
                        end -= 1;
                    }
                    Value::Text(decode_text(&raw[..end], enc)?)
                }
                b'N' => {
                    let s = std::str::from_utf8(raw)
                        .map_err(|_| ref_158("geo.shp.dbf_numeric_utf8"))?
                        .trim_matches(|c: char| c == ' ' || c == '\0');
                    if s.is_empty() {
                        Value::Null
                    } else {
                        if !s.bytes().all(|b| {
                            b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.')
                        }) {
                            return Err(ref_158("geo.shp.dbf_numeric_syntax"));
                        }
                        Value::Decimal(s.to_owned())
                    }
                }
                b'F' => {
                    let s = std::str::from_utf8(raw)
                        .map_err(|_| ref_158("geo.shp.dbf_float_utf8"))?
                        .trim_matches(|c: char| c == ' ' || c == '\0');
                    if s.is_empty() {
                        Value::Null
                    } else {
                        let v = s
                            .parse::<f64>()
                            .map_err(|_| ref_158("geo.shp.dbf_float_syntax"))?;
                        if !v.is_finite() {
                            return Err(ref_158("geo.shp.dbf_float_nonfinite"));
                        }
                        Value::Real(v)
                    }
                }
                b'L' => {
                    let b = raw[0];
                    match b {
                        b'T' | b't' | b'Y' | b'y' => Value::Bool(Some(true)),
                        b'F' | b'f' | b'N' | b'n' => Value::Bool(Some(false)),
                        b'?' | b' ' | 0 => Value::Bool(None),
                        _ => return Err(ref_158("geo.shp.dbf_bool_invalid")),
                    }
                }
                b'D' => {
                    let s = std::str::from_utf8(raw)
                        .map_err(|_| ref_158("geo.shp.dbf_date_utf8"))?
                        .trim_matches(|c: char| c == ' ' || c == '\0');
                    if s.is_empty() {
                        Value::Null
                    } else {
                        Value::Date(s.to_owned())
                    }
                }
                _ => return Err(ref_158("geo.shp.dbf_unsupported_field_type")),
            };
            attrs.push((f.name.clone(), val));
        }
        rows.push(DbfRow {
            deleted: false,
            attrs,
        });
    }
    Ok(rows)
}

// ----------------------------------------------------------------------------- SHP + SHX reader

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ZmClass {
    None,
    Z,
    M,
}

fn classify_shape_type(code: i32, drop_zm: bool) -> Result<(i32, ZmClass), Refusal> {
    match code {
        0 | 1 | 3 | 5 | 8 => Ok((code, ZmClass::None)),
        11 | 13 | 15 | 18 => {
            if !drop_zm {
                return Err(ref_158("geo.shp.undeclared_z"));
            }
            Ok((code - 10, ZmClass::Z))
        }
        21 | 23 | 25 | 28 => {
            if !drop_zm {
                return Err(ref_158("geo.shp.undeclared_m"));
            }
            Ok((code - 20, ZmClass::M))
        }
        31 => Err(ref_158("geo.shp.multipatch_unsupported")),
        _ => Err(ref_158("geo.shp.unsupported_shape_type")),
    }
}

fn parse_header(buf: &[u8], tag: &str) -> Result<(usize, i32), Refusal> {
    if buf.len() < HEADER_LEN {
        return Err(ref_158(&format!("geo.shp.{tag}_header_truncated")));
    }
    if be_i32(buf, 0)? != FILE_CODE {
        return Err(ref_158(&format!("geo.shp.{tag}_bad_file_code")));
    }
    let file_len_words = be_i32(buf, 24)?;
    if file_len_words < 50 {
        return Err(ref_158(&format!("geo.shp.{tag}_bad_file_length")));
    }
    let expected_bytes = (file_len_words as usize)
        .checked_mul(2)
        .ok_or_else(|| ref_158(&format!("geo.shp.{tag}_length_overflow")))?;
    if expected_bytes != buf.len() {
        return Err(ref_158(&format!("geo.shp.{tag}_length_mismatch")));
    }
    if le_i32(buf, 28)? != VERSION {
        return Err(ref_158(&format!("geo.shp.{tag}_bad_version")));
    }
    let shape_type = le_i32(buf, 32)?;
    Ok((expected_bytes, shape_type))
}

fn classify_polygon_rings(rings: Vec<Ring>, fid: u64) -> Result<Geometry, Refusal> {
    if rings.is_empty() {
        return Ok(Geometry::Empty);
    }
    let mut shells: Vec<Polygon> = Vec::new();
    let mut holes: Vec<(usize, Ring)> = Vec::new();

    for (ring_idx, ring) in rings.into_iter().enumerate() {
        let sign = if ring.0.len() >= 4 && ring.0.first() == ring.0.last() {
            exact_ring_area_sign_f64(&ring.0[..ring.0.len() - 1])
        } else {
            exact_ring_area_sign_f64(&ring.0)
        };
        match sign {
            // ESRI Shapefile convention: clockwise (negative signed area) = exterior shell;
            // counter-clockwise (positive signed area) = interior hole.
            Sign::Negative | Sign::Zero => shells.push(Polygon {
                exterior: ring,
                holes: Vec::new(),
            }),
            Sign::Positive => holes.push((ring_idx, ring)),
        }
    }

    // Assign each hole to the innermost containing shell using ONLY L-05 exact predicates.
    for (ring_idx, hole) in holes {
        let mut containing: Vec<usize> = Vec::new();
        for (s_idx, shell) in shells.iter().enumerate() {
            let inside = hole
                .0
                .iter()
                .any(|&pt| point_strictly_in_ring_f64(pt, &shell.exterior));
            if inside {
                containing.push(s_idx);
            }
        }
        if containing.is_empty() {
            return Err(ref_131(fid, ring_idx, "hole_outside_any_shell"));
        }
        // Pick the innermost shell among containing shells (one that does not strictly contain
        // another containing shell).
        let target = if containing.len() == 1 {
            containing[0]
        } else {
            *containing
                .iter()
                .find(|&&cand| {
                    !containing.iter().any(|&other| {
                        other != cand
                            && shells[other]
                                .exterior
                                .0
                                .iter()
                                .any(|&pt| point_strictly_in_ring_f64(pt, &shells[cand].exterior))
                    })
                })
                .unwrap_or(&containing[0])
        };
        shells[target].holes.push(hole);
    }

    if shells.len() == 1 {
        Ok(Geometry::Polygon(shells.into_iter().next().expect("1 shell")))
    } else {
        Ok(Geometry::MultiPolygon(shells))
    }
}

fn parse_record_geometry(
    content: &[u8],
    header_shape_type: i32,
    drop_zm: bool,
    fid: u64,
) -> Result<(Geometry, u64), Refusal> {
    if content.len() < 4 {
        return Err(ref_158("geo.shp.record_content_too_short"));
    }
    let rec_type = le_i32(content, 0)?;
    if rec_type == 0 {
        if content.len() != 4 {
            return Err(ref_158("geo.shp.null_record_length"));
        }
        return Ok((Geometry::Empty, 0));
    }
    if header_shape_type != 0 && rec_type != header_shape_type {
        return Err(ref_158("geo.shp.record_shape_type_mismatch"));
    }
    let (base, zm) = classify_shape_type(rec_type, drop_zm)?;

    match base {
        1 => {
            if content.len() < 20 {
                return Err(ref_158("geo.shp.point_truncated"));
            }
            let x = le_f64(content, 4)?;
            let y = le_f64(content, 12)?;
            let dropped = match zm {
                ZmClass::None => {
                    if content.len() != 20 {
                        return Err(ref_158("geo.shp.point_length"));
                    }
                    0
                }
                ZmClass::Z => match content.len() {
                    28 => 1,
                    36 => 2,
                    _ => return Err(ref_158("geo.shp.pointz_length")),
                },
                ZmClass::M => {
                    if content.len() != 28 {
                        return Err(ref_158("geo.shp.pointm_length"));
                    }
                    1
                }
            };
            Ok((Geometry::Point([x, y]), dropped))
        }
        8 => {
            if content.len() < 40 {
                return Err(ref_158("geo.shp.multipoint_truncated"));
            }
            let num_pts_i = le_i32(content, 36)?;
            if num_pts_i < 0 {
                return Err(ref_158("geo.shp.multipoint_negative_count"));
            }
            let num_pts = num_pts_i as usize;
            let pts_end = 40usize
                .checked_add(
                    num_pts
                        .checked_mul(16)
                        .ok_or_else(|| ref_158("geo.shp.multipoint_overflow"))?,
                )
                .ok_or_else(|| ref_158("geo.shp.multipoint_end_overflow"))?;
            if pts_end > content.len() {
                return Err(ref_158("geo.shp.multipoint_points_truncated"));
            }
            let mut pts = Vec::with_capacity(num_pts);
            for i in 0..num_pts {
                pts.push([le_f64(content, 40 + i * 16)?, le_f64(content, 48 + i * 16)?]);
            }
            let dropped = check_trailing_zm(content.len(), pts_end, num_pts, zm)?;
            if pts.is_empty() {
                Ok((Geometry::Empty, dropped))
            } else {
                Ok((Geometry::MultiPoint(pts), dropped))
            }
        }
        3 | 5 => {
            if content.len() < 44 {
                return Err(ref_158("geo.shp.poly_truncated"));
            }
            let num_parts_i = le_i32(content, 36)?;
            let num_pts_i = le_i32(content, 40)?;
            if num_parts_i < 0 || num_pts_i < 0 {
                return Err(ref_158("geo.shp.poly_negative_counts"));
            }
            let num_parts = num_parts_i as usize;
            let num_pts = num_pts_i as usize;
            let parts_bytes = num_parts
                .checked_mul(4)
                .ok_or_else(|| ref_158("geo.shp.poly_parts_overflow"))?;
            let pts_off = 44usize
                .checked_add(parts_bytes)
                .ok_or_else(|| ref_158("geo.shp.poly_pts_off_overflow"))?;
            let pts_bytes = num_pts
                .checked_mul(16)
                .ok_or_else(|| ref_158("geo.shp.poly_pts_overflow"))?;
            let pts_end = pts_off
                .checked_add(pts_bytes)
                .ok_or_else(|| ref_158("geo.shp.poly_pts_end_overflow"))?;
            if pts_end > content.len() {
                return Err(ref_158("geo.shp.poly_points_truncated"));
            }

            let mut part_starts = Vec::with_capacity(num_parts);
            for i in 0..num_parts {
                let p = le_i32(content, 44 + i * 4)?;
                if p < 0 || (p as usize) >= num_pts {
                    return Err(ref_158("geo.shp.poly_part_index_oob"));
                }
                let pu = p as usize;
                if i == 0 && pu != 0 {
                    return Err(ref_158("geo.shp.poly_first_part_nonzero"));
                }
                if i > 0 && pu <= part_starts[i - 1] {
                    return Err(ref_158("geo.shp.poly_part_not_monotonic"));
                }
                part_starts.push(pu);
            }

            let mut all_pts = Vec::with_capacity(num_pts);
            for i in 0..num_pts {
                all_pts.push([
                    le_f64(content, pts_off + i * 16)?,
                    le_f64(content, pts_off + i * 16 + 8)?,
                ]);
            }
            let dropped = check_trailing_zm(content.len(), pts_end, num_pts, zm)?;

            let mut parts: Vec<Vec<[f64; 2]>> = Vec::with_capacity(num_parts);
            for i in 0..num_parts {
                let start = part_starts[i];
                let end = if i + 1 < num_parts {
                    part_starts[i + 1]
                } else {
                    num_pts
                };
                parts.push(all_pts[start..end].to_vec());
            }

            if base == 3 {
                let geom = match parts.len() {
                    0 => Geometry::Empty,
                    1 => Geometry::LineString(parts.into_iter().next().expect("1 part")),
                    _ => Geometry::MultiLineString(parts),
                };
                Ok((geom, dropped))
            } else {
                let rings: Vec<Ring> = parts.into_iter().map(Ring).collect();
                let geom = classify_polygon_rings(rings, fid)?;
                Ok((geom, dropped))
            }
        }
        _ => Err(ref_158("geo.shp.unsupported_base_type")),
    }
}

fn check_trailing_zm(
    total_len: usize,
    pts_end: usize,
    num_pts: usize,
    zm: ZmClass,
) -> Result<u64, Refusal> {
    let rem = total_len
        .checked_sub(pts_end)
        .ok_or_else(|| ref_158("geo.shp.zm_underflow"))?;
    let one_block = 16usize
        .checked_add(
            num_pts
                .checked_mul(8)
                .ok_or_else(|| ref_158("geo.shp.zm_block_overflow"))?,
        )
        .ok_or_else(|| ref_158("geo.shp.zm_block_add_overflow"))?;
    match zm {
        ZmClass::None => {
            if rem != 0 {
                return Err(ref_158("geo.shp.unexpected_trailing_bytes"));
            }
            Ok(0)
        }
        ZmClass::Z => {
            if rem == one_block {
                Ok(num_pts as u64)
            } else if rem == one_block.saturating_mul(2) {
                Ok((num_pts as u64).saturating_mul(2))
            } else {
                Err(ref_158("geo.shp.z_block_length"))
            }
        }
        ZmClass::M => {
            if rem == 0 {
                Ok(0)
            } else if rem == one_block {
                Ok(num_pts as u64)
            } else {
                Err(ref_158("geo.shp.m_block_length"))
            }
        }
    }
}

/// Read an ESRI Shapefile from borrowed member slices with strict `drop_zm = false`
/// (`BD-135` Scope §§3, 4, 8).
pub fn read(
    shp: &[u8],
    shx: &[u8],
    dbf: &[u8],
    prj: Option<&[u8]>,
    cpg: Option<&[u8]>,
) -> Result<Layer, Refusal> {
    read_with_options(shp, shx, dbf, prj, cpg, ReadOptions::default())
}

/// Read an ESRI Shapefile from borrowed member slices with explicit [`ReadOptions`].
pub fn read_with_options(
    shp: &[u8],
    shx: &[u8],
    dbf: &[u8],
    prj: Option<&[u8]>,
    cpg: Option<&[u8]>,
    opts: ReadOptions,
) -> Result<Layer, Refusal> {
    let (_, shp_type) = parse_header(shp, "shp")?;
    let (_, shx_type) = parse_header(shx, "shx")?;
    if shp_type != shx_type {
        return Err(ref_158("geo.shp.shx_shape_type_mismatch"));
    }
    // Validate the header shape type upfront (catches MultiPatch / undeclared Z/M even on empty files).
    let _ = classify_shape_type(shp_type, opts.drop_zm)?;

    let shx_body = &shx[HEADER_LEN..];
    if !shx_body.len().is_multiple_of(8) {
        return Err(ref_158("geo.shp.shx_body_alignment"));
    }
    let shx_count = shx_body.len() / 8;
    let dbf_rows = parse_dbf(dbf, cpg)?;
    if dbf_rows.len() != shx_count {
        return Err(ref_158("geo.shp.shp_dbf_count_mismatch"));
    }

    let crs = match prj {
        Some(raw) => {
            let text = std::str::from_utf8(raw).map_err(|_| ref_158("geo.shp.prj_non_utf8"))?;
            CrsEvidence::Prj(text.to_owned())
        }
        None => CrsEvidence::None,
    };

    let mut pos = HEADER_LEN;
    let mut features = Vec::with_capacity(shx_count);
    let mut dropped_deleted = 0u64;
    let mut dropped_zm_ordinates = 0u64;

    for (idx, dbf_row) in dbf_rows.into_iter().enumerate() {
        let shx_off_words = be_i32(shx_body, idx * 8)?;
        let shx_len_words = be_i32(shx_body, idx * 8 + 4)?;
        if shx_off_words < 50 || shx_len_words < 2 {
            return Err(ref_158("geo.shp.shx_entry_invalid"));
        }
        let expected_off = (shx_off_words as usize)
            .checked_mul(2)
            .ok_or_else(|| ref_158("geo.shp.shx_off_overflow"))?;
        let content_bytes = (shx_len_words as usize)
            .checked_mul(2)
            .ok_or_else(|| ref_158("geo.shp.shx_len_overflow"))?;
        if expected_off != pos {
            return Err(ref_158("geo.shp.shx_offset_mismatch"));
        }
        if pos + 8 > shp.len() {
            return Err(ref_158("geo.shp.record_header_truncated"));
        }
        let rec_num = be_i32(shp, pos)?;
        let rec_len_words = be_i32(shp, pos + 4)?;
        let expected_rec_num = i32::try_from(idx + 1)
            .map_err(|_| ref_158("geo.shp.record_num_overflow"))?;
        if rec_num != expected_rec_num {
            return Err(ref_158("geo.shp.record_number_sequence"));
        }
        if rec_len_words != shx_len_words {
            return Err(ref_158("geo.shp.shx_length_mismatch"));
        }
        let rec_end = pos
            .checked_add(8)
            .and_then(|v| v.checked_add(content_bytes))
            .ok_or_else(|| ref_158("geo.shp.record_end_overflow"))?;
        if rec_end > shp.len() {
            return Err(ref_158("geo.shp.record_body_truncated"));
        }
        let content = &shp[pos + 8..rec_end];
        pos = rec_end;

        let fid = (idx + 1) as u64;
        if dbf_row.deleted {
            // Still verify framing shape type on deleted records without failing on dead rings.
            if content.len() < 4 {
                return Err(ref_158("geo.shp.record_content_too_short"));
            }
            let rec_type = le_i32(content, 0)?;
            if rec_type != 0 && shp_type != 0 && rec_type != shp_type {
                return Err(ref_158("geo.shp.record_shape_type_mismatch"));
            }
            dropped_deleted += 1;
            continue;
        }
        let (geometry, dropped) = parse_record_geometry(content, shp_type, opts.drop_zm, fid)?;
        dropped_zm_ordinates = dropped_zm_ordinates
            .checked_add(dropped)
            .ok_or_else(|| ref_158("geo.shp.dropped_zm_overflow"))?;
        features.push(Feature {
            fid,
            geometry,
            attrs: dbf_row.attrs,
        });
    }

    if pos != shp.len() {
        return Err(ref_158("geo.shp.shp_trailing_records"));
    }

    Ok(Layer {
        features,
        crs,
        dropped_deleted,
        dropped_zm_ordinates,
    })
}

// ----------------------------------------------------------------------------- SHP + SHX + DBF writer (round-trips & tests)

fn infer_layer_shape_type(layer: &Layer) -> Result<i32, Refusal> {
    let mut found: Option<i32> = None;
    for f in &layer.features {
        let st = match &f.geometry {
            Geometry::Empty => continue,
            Geometry::Point(_) => 1,
            Geometry::MultiPoint(_) => 8,
            Geometry::LineString(_) | Geometry::MultiLineString(_) => 3,
            Geometry::Polygon(_) | Geometry::MultiPolygon(_) => 5,
        };
        match found {
            None => found = Some(st),
            Some(prev) if prev == st => {}
            Some(_) => return Err(ref_158("geo.shp.write_mixed_geometry_types")),
        }
    }
    Ok(found.unwrap_or(0))
}

fn oriented_ring_for_esri(ring: &Ring, want_cw: bool) -> Vec<[f64; 2]> {
    let sign = if ring.0.len() >= 4 && ring.0.first() == ring.0.last() {
        exact_ring_area_sign_f64(&ring.0[..ring.0.len() - 1])
    } else {
        exact_ring_area_sign_f64(&ring.0)
    };
    let mut pts = ring.0.clone();
    let needs_flip = (want_cw && sign == Sign::Positive) || (!want_cw && sign == Sign::Negative);
    if needs_flip {
        pts.reverse();
    }
    pts
}

fn bbox_of_pts(pts: &[[f64; 2]]) -> [f64; 4] {
    if pts.is_empty() {
        return [0.0; 4];
    }
    let mut xmin = f64::INFINITY;
    let mut ymin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for &[x, y] in pts {
        if x < xmin {
            xmin = x;
        }
        if y < ymin {
            ymin = y;
        }
        if x > xmax {
            xmax = x;
        }
        if y > ymax {
            ymax = y;
        }
    }
    [xmin, ymin, xmax, ymax]
}

fn write_shp_header(file_len_words: i32, shape_type: i32, bbox: [f64; 4]) -> Vec<u8> {
    let mut hdr = Vec::with_capacity(HEADER_LEN);
    hdr.extend_from_slice(&FILE_CODE.to_be_bytes());
    hdr.extend_from_slice(&[0u8; 20]);
    hdr.extend_from_slice(&file_len_words.to_be_bytes());
    hdr.extend_from_slice(&VERSION.to_le_bytes());
    hdr.extend_from_slice(&shape_type.to_le_bytes());
    for v in bbox {
        hdr.extend_from_slice(&v.to_le_bytes());
    }
    hdr.extend_from_slice(&[0u8; 32]); // Zmin, Zmax, Mmin, Mmax
    hdr
}

fn encode_record(geom: &Geometry, shape_type: i32) -> Result<(Vec<u8>, Option<[f64; 4]>), Refusal> {
    let mut out = Vec::new();
    match geom {
        Geometry::Empty => {
            out.extend_from_slice(&0i32.to_le_bytes());
            Ok((out, None))
        }
        Geometry::Point([x, y]) => {
            out.extend_from_slice(&shape_type.to_le_bytes());
            out.extend_from_slice(&x.to_le_bytes());
            out.extend_from_slice(&y.to_le_bytes());
            Ok((out, Some([*x, *y, *x, *y])))
        }
        Geometry::MultiPoint(pts) => {
            let bb = bbox_of_pts(pts);
            out.extend_from_slice(&shape_type.to_le_bytes());
            for v in bb {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend_from_slice(
                &i32::try_from(pts.len())
                    .map_err(|_| ref_158("geo.shp.write_pt_count"))?
                    .to_le_bytes(),
            );
            for &[x, y] in pts {
                out.extend_from_slice(&x.to_le_bytes());
                out.extend_from_slice(&y.to_le_bytes());
            }
            Ok((out, Some(bb)))
        }
        Geometry::LineString(pts) => encode_parts(shape_type, std::slice::from_ref(pts)),
        Geometry::MultiLineString(lines) => encode_parts(shape_type, lines),
        Geometry::Polygon(poly) => {
            let mut parts = Vec::with_capacity(1 + poly.holes.len());
            parts.push(oriented_ring_for_esri(&poly.exterior, true));
            for h in &poly.holes {
                parts.push(oriented_ring_for_esri(h, false));
            }
            encode_parts(shape_type, &parts)
        }
        Geometry::MultiPolygon(polys) => {
            let mut parts = Vec::new();
            for poly in polys {
                parts.push(oriented_ring_for_esri(&poly.exterior, true));
                for h in &poly.holes {
                    parts.push(oriented_ring_for_esri(h, false));
                }
            }
            encode_parts(shape_type, &parts)
        }
    }
}

fn encode_parts(shape_type: i32, parts: &[Vec<[f64; 2]>]) -> Result<(Vec<u8>, Option<[f64; 4]>), Refusal> {
    let mut flat: Vec<[f64; 2]> = Vec::new();
    let mut part_starts: Vec<i32> = Vec::with_capacity(parts.len());
    for p in parts {
        part_starts.push(
            i32::try_from(flat.len()).map_err(|_| ref_158("geo.shp.write_part_offset"))?,
        );
        flat.extend_from_slice(p);
    }
    let bb = bbox_of_pts(&flat);
    let mut out = Vec::with_capacity(44 + parts.len() * 4 + flat.len() * 16);
    out.extend_from_slice(&shape_type.to_le_bytes());
    for v in bb {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(
        &i32::try_from(parts.len())
            .map_err(|_| ref_158("geo.shp.write_parts_count"))?
            .to_le_bytes(),
    );
    out.extend_from_slice(
        &i32::try_from(flat.len())
            .map_err(|_| ref_158("geo.shp.write_pts_count"))?
            .to_le_bytes(),
    );
    for s in part_starts {
        out.extend_from_slice(&s.to_le_bytes());
    }
    for &[x, y] in &flat {
        out.extend_from_slice(&x.to_le_bytes());
        out.extend_from_slice(&y.to_le_bytes());
    }
    Ok((out, if flat.is_empty() { None } else { Some(bb) }))
}

struct WriteField {
    name: String,
    kind: u8,
    len: u8,
    decimals: u8,
    resolved: bool,
}

fn build_dbf(layer: &Layer) -> Result<Vec<u8>, Refusal> {
    let mut schema: Vec<WriteField> = Vec::new();
    for feat in &layer.features {
        for (name, val) in &feat.attrs {
            if name.len() > 11 || !name.is_ascii() {
                return Err(ref_158("geo.shp.write_dbf_field_name"));
            }
            let (kind, need_len, need_dec, is_null) = match val {
                Value::Text(s) => (b'C', s.len().max(1), 0u8, false),
                Value::Decimal(s) => {
                    let dec = s.split_once('.').map(|(_, f)| f.len()).unwrap_or(0);
                    (b'N', s.len().max(1), dec.min(15) as u8, false)
                }
                Value::Integer(i) => (b'N', i.to_string().len().max(1), 0u8, false),
                Value::Real(v) => (b'F', format!("{v}").len().max(1), 6u8, false),
                Value::Bool(_) => (b'L', 1usize, 0u8, false),
                Value::Date(_) => (b'D', 8usize, 0u8, false),
                Value::Null => (b'C', 1usize, 0u8, true),
            };
            if need_len > 254 {
                return Err(ref_158("geo.shp.write_dbf_field_too_wide"));
            }
            if let Some(existing) = schema.iter_mut().find(|f| f.name == *name) {
                if !is_null {
                    if !existing.resolved {
                        existing.kind = kind;
                        existing.resolved = true;
                    }
                    existing.len = existing.len.max(need_len as u8);
                    existing.decimals = existing.decimals.max(need_dec);
                }
            } else {
                schema.push(WriteField {
                    name: name.clone(),
                    kind,
                    len: need_len as u8,
                    decimals: need_dec,
                    resolved: !is_null,
                });
            }
        }
    }

    let num_records = u32::try_from(layer.features.len())
        .map_err(|_| ref_158("geo.shp.write_dbf_too_many_records"))?;
    let header_len = u16::try_from(32 + schema.len() * 32 + 1)
        .map_err(|_| ref_158("geo.shp.write_dbf_header_len"))?;
    let record_len_usize: usize = 1 + schema.iter().map(|f| usize::from(f.len)).sum::<usize>();
    let record_len =
        u16::try_from(record_len_usize).map_err(|_| ref_158("geo.shp.write_dbf_rec_len"))?;

    let mut dbf = Vec::with_capacity(
        usize::from(header_len) + layer.features.len() * record_len_usize + 1,
    );
    // 32-byte deterministic dBASE III header (no wall-clock).
    dbf.push(0x03);
    dbf.extend_from_slice(&[126, 1, 1]);
    dbf.extend_from_slice(&num_records.to_le_bytes());
    dbf.extend_from_slice(&header_len.to_le_bytes());
    dbf.extend_from_slice(&record_len.to_le_bytes());
    dbf.extend_from_slice(&[0u8; 20]);

    for f in &schema {
        let mut desc = [0u8; 32];
        desc[..f.name.len()].copy_from_slice(f.name.as_bytes());
        desc[11] = f.kind;
        desc[16] = f.len;
        desc[17] = f.decimals;
        dbf.extend_from_slice(&desc);
    }
    dbf.push(0x0D); // header terminator

    for feat in &layer.features {
        dbf.push(0x20); // active record
        for f in &schema {
            let width = usize::from(f.len);
            let mut cell = vec![b' '; width];
            let val = feat
                .attrs
                .iter()
                .find(|(k, _)| k == &f.name)
                .map(|(_, v)| v)
                .unwrap_or(&Value::Null);
            match val {
                Value::Text(s) => {
                    let bytes = s.as_bytes();
                    cell[..bytes.len()].copy_from_slice(bytes);
                }
                Value::Decimal(s) => {
                    let bytes = s.as_bytes();
                    let start = width.saturating_sub(bytes.len());
                    cell[start..].copy_from_slice(bytes);
                }
                Value::Integer(i) => {
                    let s = i.to_string();
                    let bytes = s.as_bytes();
                    let start = width.saturating_sub(bytes.len());
                    cell[start..].copy_from_slice(bytes);
                }
                Value::Real(v) => {
                    let s = format!("{v}");
                    let bytes = s.as_bytes();
                    let start = width.saturating_sub(bytes.len());
                    cell[start..].copy_from_slice(bytes);
                }
                Value::Bool(b) => {
                    cell[0] = match b {
                        Some(true) => b'T',
                        Some(false) => b'F',
                        None => b'?',
                    };
                }
                Value::Date(s) => {
                    let bytes = s.as_bytes();
                    let n = bytes.len().min(width);
                    cell[..n].copy_from_slice(&bytes[..n]);
                }
                Value::Null => {}
            }
            dbf.extend_from_slice(&cell);
        }
    }
    dbf.push(0x1A); // EOF marker
    Ok(dbf)
}

/// Write a [`Layer`] to ESRI Shapefile member bytes (`.shp`, `.shx`, `.dbf`, optional `.prj`,
/// `.cpg`) for bit-exact round-trip testing (`BD-135` Scope §13).
pub fn write(layer: &Layer) -> Result<ShapefileBytes, Refusal> {
    let shape_type = infer_layer_shape_type(layer)?;
    let mut shp_body: Vec<u8> = Vec::new();
    let mut shx_body: Vec<u8> = Vec::with_capacity(layer.features.len() * 8);
    let mut global_bb: Option<[f64; 4]> = None;

    for (idx, feat) in layer.features.iter().enumerate() {
        let (content, rec_bb) = encode_record(&feat.geometry, shape_type)?;
        if let Some(bb) = rec_bb {
            global_bb = Some(match global_bb {
                None => bb,
                Some(g) => [
                    g[0].min(bb[0]),
                    g[1].min(bb[1]),
                    g[2].max(bb[2]),
                    g[3].max(bb[3]),
                ],
            });
        }
        let off_words = i32::try_from((HEADER_LEN + shp_body.len()) / 2)
            .map_err(|_| ref_158("geo.shp.write_off_words"))?;
        let len_words = i32::try_from(content.len() / 2)
            .map_err(|_| ref_158("geo.shp.write_len_words"))?;
        let rec_num = i32::try_from(idx + 1).map_err(|_| ref_158("geo.shp.write_rec_num"))?;

        shx_body.extend_from_slice(&off_words.to_be_bytes());
        shx_body.extend_from_slice(&len_words.to_be_bytes());

        shp_body.extend_from_slice(&rec_num.to_be_bytes());
        shp_body.extend_from_slice(&len_words.to_be_bytes());
        shp_body.extend_from_slice(&content);
    }

    let bb = global_bb.unwrap_or([0.0; 4]);
    let shp_len_words = i32::try_from((HEADER_LEN + shp_body.len()) / 2)
        .map_err(|_| ref_158("geo.shp.write_shp_len"))?;
    let shx_len_words = i32::try_from((HEADER_LEN + shx_body.len()) / 2)
        .map_err(|_| ref_158("geo.shp.write_shx_len"))?;

    let mut shp = write_shp_header(shp_len_words, shape_type, bb);
    shp.extend_from_slice(&shp_body);

    let mut shx = write_shp_header(shx_len_words, shape_type, bb);
    shx.extend_from_slice(&shx_body);

    let dbf = build_dbf(layer)?;
    let prj = match &layer.crs {
        CrsEvidence::Prj(s) => Some(s.as_bytes().to_vec()),
        _ => None,
    };
    let cpg = b"UTF-8".to_vec();

    Ok(ShapefileBytes {
        shp,
        shx,
        dbf,
        prj,
        cpg,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::refusal::REF_158;

    fn cw_square(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
        Ring(vec![[x0, y0], [x0, y1], [x1, y1], [x1, y0], [x0, y0]])
    }

    fn ccw_square(x0: f64, y0: f64, x1: f64, y1: f64) -> Ring {
        Ring(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]])
    }

    fn sample_polygon_layer() -> Layer {
        Layer {
            features: vec![Feature {
                fid: 1,
                geometry: Geometry::Polygon(Polygon {
                    exterior: cw_square(0.0, 0.0, 100.0, 100.0),
                    holes: vec![ccw_square(20.0, 20.0, 40.0, 40.0)],
                }),
                attrs: vec![
                    ("STAND_ID".to_owned(), Value::Text("ST-001".to_owned())),
                    ("ACRES".to_owned(), Value::Decimal("1234567.89012345678".to_owned())),
                    ("ACTIVE".to_owned(), Value::Bool(Some(true))),
                    ("PLANTED".to_owned(), Value::Date("20200315".to_owned())),
                ],
            }],
            crs: CrsEvidence::Prj("GEOGCS[\"NAD83\"]".to_owned()),
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        }
    }

    /// Helper to craft a PolygonZ (shape type 15) shapefile from a 2D polygon layer.
    fn make_polygon_z_shapefile(ring: &Ring, z_vals: &[f64]) -> ShapefileBytes {
        assert_eq!(ring.0.len(), z_vals.len());
        let layer = Layer {
            features: vec![Feature {
                fid: 1,
                geometry: Geometry::Polygon(Polygon {
                    exterior: ring.clone(),
                    holes: vec![],
                }),
                attrs: vec![("NAME".to_owned(), Value::Text("ZPOLY".to_owned()))],
            }],
            crs: CrsEvidence::None,
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        };
        let base = write(&layer).unwrap();
        let bb = bbox_of_pts(&ring.0);
        let mut content = Vec::new();
        content.extend_from_slice(&15i32.to_le_bytes()); // PolygonZ
        for v in bb {
            content.extend_from_slice(&v.to_le_bytes());
        }
        content.extend_from_slice(&1i32.to_le_bytes()); // num_parts
        content.extend_from_slice(&(ring.0.len() as i32).to_le_bytes());
        content.extend_from_slice(&0i32.to_le_bytes()); // parts[0]
        for &[x, y] in &ring.0 {
            content.extend_from_slice(&x.to_le_bytes());
            content.extend_from_slice(&y.to_le_bytes());
        }
        let zmin = z_vals.iter().copied().fold(f64::INFINITY, f64::min);
        let zmax = z_vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        content.extend_from_slice(&zmin.to_le_bytes());
        content.extend_from_slice(&zmax.to_le_bytes());
        for &z in z_vals {
            content.extend_from_slice(&z.to_le_bytes());
        }
        let len_words = (content.len() / 2) as i32;
        let mut shp = write_shp_header(50 + 4 + len_words, 15, bb);
        shp.extend_from_slice(&1i32.to_be_bytes());
        shp.extend_from_slice(&len_words.to_be_bytes());
        shp.extend_from_slice(&content);

        let mut shx = write_shp_header(54, 15, bb);
        shx.extend_from_slice(&50i32.to_be_bytes());
        shx.extend_from_slice(&len_words.to_be_bytes());

        ShapefileBytes {
            shp,
            shx,
            dbf: base.dbf,
            prj: None,
            cpg: base.cpg,
        }
    }

    #[test]
    fn header_and_records() {
        let layer = sample_polygon_layer();
        let bytes = write(&layer).expect("write");
        assert_eq!(be_i32(&bytes.shp, 0).unwrap(), 9994);
        assert_eq!(le_i32(&bytes.shp, 28).unwrap(), 1000);
        assert_eq!(le_i32(&bytes.shp, 32).unwrap(), 5);
        let read_back = read(
            &bytes.shp,
            &bytes.shx,
            &bytes.dbf,
            bytes.prj.as_deref(),
            Some(&bytes.cpg),
        )
        .expect("read");
        assert_eq!(read_back, layer);
    }

    #[test]
    fn shx_mismatch_refused() {
        let layer = sample_polygon_layer();
        let mut bytes = write(&layer).expect("write");
        // Corrupt the .shx record content length by +1 word.
        let bad_len = be_i32(&bytes.shx, 104).unwrap() + 1;
        bytes.shx[104..108].copy_from_slice(&bad_len.to_be_bytes());
        let err = read(
            &bytes.shp,
            &bytes.shx,
            &bytes.dbf,
            bytes.prj.as_deref(),
            Some(&bytes.cpg),
        )
        .expect_err("shx mismatch must refuse 158");
        assert_eq!(err.code(), REF_158);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn rings_classified_by_orientation() {
        // Two CW shells and one CCW hole inside the second shell.
        let shell1 = cw_square(0.0, 0.0, 10.0, 10.0);
        let shell2 = cw_square(20.0, 0.0, 40.0, 20.0);
        let hole_in_shell2 = ccw_square(25.0, 5.0, 35.0, 15.0);
        let layer = Layer {
            features: vec![Feature {
                fid: 1,
                geometry: Geometry::MultiPolygon(vec![
                    Polygon {
                        exterior: shell1.clone(),
                        holes: vec![],
                    },
                    Polygon {
                        exterior: shell2.clone(),
                        holes: vec![hole_in_shell2.clone()],
                    },
                ]),
                attrs: vec![],
            }],
            crs: CrsEvidence::None,
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        };
        let bytes = write(&layer).expect("write");
        let back = read(&bytes.shp, &bytes.shx, &bytes.dbf, None, Some(&bytes.cpg)).expect("read");
        assert_eq!(back.features.len(), 1);
        match &back.features[0].geometry {
            Geometry::MultiPolygon(parts) => {
                assert_eq!(parts.len(), 2);
                assert_eq!(parts[0].exterior, shell1);
                assert!(parts[0].holes.is_empty());
                assert_eq!(parts[1].exterior, shell2);
                assert_eq!(parts[1].holes, vec![hole_in_shell2]);
            }
            other => panic!("expected MultiPolygon, got {other:?}"),
        }
    }

    #[test]
    fn dbf_decimal_text_exact() {
        let exact = "1234567.89012345678"; // N(19,11) — would lose precision if rounded via f64
        let layer = Layer {
            features: vec![Feature {
                fid: 1,
                geometry: Geometry::Point([10.0, 20.0]),
                attrs: vec![("BIGDEC".to_owned(), Value::Decimal(exact.to_owned()))],
            }],
            crs: CrsEvidence::None,
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        };
        let bytes = write(&layer).expect("write");
        let back = read(&bytes.shp, &bytes.shx, &bytes.dbf, None, Some(&bytes.cpg)).expect("read");
        assert_eq!(
            back.features[0].attrs[0],
            ("BIGDEC".to_owned(), Value::Decimal(exact.to_owned()))
        );
    }

    #[test]
    fn dbf_deleted_record_counted() {
        let layer = Layer {
            features: vec![
                Feature {
                    fid: 1,
                    geometry: Geometry::Point([1.0, 2.0]),
                    attrs: vec![("ID".to_owned(), Value::Text("KEEP".to_owned()))],
                },
                Feature {
                    fid: 2,
                    geometry: Geometry::Point([3.0, 4.0]),
                    attrs: vec![("ID".to_owned(), Value::Text("DEL".to_owned()))],
                },
            ],
            crs: CrsEvidence::None,
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        };
        let mut bytes = write(&layer).expect("write");
        let hdr_len = le_u16(&bytes.dbf, 8).unwrap() as usize;
        let rec_len = le_u16(&bytes.dbf, 10).unwrap() as usize;
        // Mark record 2 deleted (0x2A).
        bytes.dbf[hdr_len + rec_len] = 0x2A;
        let back = read(&bytes.shp, &bytes.shx, &bytes.dbf, None, Some(&bytes.cpg)).expect("read");
        assert_eq!(back.dropped_deleted, 1);
        assert_eq!(back.features.len(), 1);
        assert_eq!(
            back.features[0].attrs[0],
            ("ID".to_owned(), Value::Text("KEEP".to_owned()))
        );
    }

    #[test]
    fn cpg_utf8_and_undeclared_non_ascii_refused() {
        let layer = Layer {
            features: vec![Feature {
                fid: 1,
                geometry: Geometry::Point([1.0, 2.0]),
                attrs: vec![("LABEL".to_owned(), Value::Text("Chêne".to_owned()))],
            }],
            crs: CrsEvidence::None,
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        };
        let bytes = write(&layer).expect("write");
        // With UTF-8 .cpg => succeeds.
        let ok = read(&bytes.shp, &bytes.shx, &bytes.dbf, None, Some(b"UTF-8")).expect("utf8 cpg");
        assert_eq!(
            ok.features[0].attrs[0],
            ("LABEL".to_owned(), Value::Text("Chêne".to_owned()))
        );
        // Without .cpg (and LDID == 0) => refuses 158.
        let err = read(&bytes.shp, &bytes.shx, &bytes.dbf, None, None)
            .expect_err("undeclared non-ASCII must refuse 158");
        assert_eq!(err.code(), REF_158);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn zm_and_multipatch_refused() {
        let poly_z = make_polygon_z_shapefile(
            &cw_square(0.0, 0.0, 10.0, 10.0),
            &[1.0, 2.0, 3.0, 4.0, 1.0],
        );
        let err_z = read(&poly_z.shp, &poly_z.shx, &poly_z.dbf, None, Some(&poly_z.cpg))
            .expect_err("undeclared Z must refuse 158");
        assert_eq!(err_z.code(), REF_158);
        assert_eq!(err_z.exit().0, 3);

        // MultiPatch (shape type 31) refuses 158 even with drop_zm = true.
        let mp_shp = write_shp_header(50, 31, [0.0; 4]);
        let mp_shx = write_shp_header(50, 31, [0.0; 4]);
        let empty_dbf = build_dbf(&Layer {
            features: vec![],
            crs: CrsEvidence::None,
            dropped_deleted: 0,
            dropped_zm_ordinates: 0,
        })
        .unwrap();
        let err_mp = read_with_options(
            &mp_shp,
            &mp_shx,
            &empty_dbf,
            None,
            None,
            ReadOptions { drop_zm: true },
        )
        .expect_err("MultiPatch must refuse 158");
        assert_eq!(err_mp.code(), REF_158);
        assert_eq!(err_mp.exit().0, 3);
    }

    #[test]
    fn drop_zm_reads_2d_and_counts() {
        let ring = cw_square(0.0, 0.0, 10.0, 10.0);
        let poly_z = make_polygon_z_shapefile(&ring, &[10.0, 20.0, 30.0, 40.0, 10.0]);
        let layer = read_with_options(
            &poly_z.shp,
            &poly_z.shx,
            &poly_z.dbf,
            None,
            Some(&poly_z.cpg),
            ReadOptions { drop_zm: true },
        )
        .expect("drop_zm should read 2D");
        assert_eq!(layer.dropped_zm_ordinates, 5);
        assert_eq!(
            layer.features[0].geometry,
            Geometry::Polygon(Polygon {
                exterior: ring,
                holes: vec![],
            })
        );
    }

    #[test]
    fn shp_dbf_count_mismatch_158() {
        let layer = sample_polygon_layer();
        let mut bytes = write(&layer).expect("write");
        // Set DBF record count to 2 while SHP/SHX has 1.
        bytes.dbf[4..8].copy_from_slice(&2u32.to_le_bytes());
        let err = read(
            &bytes.shp,
            &bytes.shx,
            &bytes.dbf,
            bytes.prj.as_deref(),
            Some(&bytes.cpg),
        )
        .expect_err("count mismatch must refuse 158");
        assert_eq!(err.code(), REF_158);
        assert_eq!(err.exit().0, 3);
    }
}
