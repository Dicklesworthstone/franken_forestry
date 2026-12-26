//! Bit-exact OGC/ISO WKB, WKT, and GeoPackage binary geometry blob codecs (`BD-135` Scope §6–§8).
//!
//! Curves, `GeometryCollection`, EWKB flag bits, extended GeoPackage types, and undeclared Z/M
//! ordinates (when `drop_zm == false`) refuse `FFOREST-REF-158` (`UnsupportedSourceEncoding`, exit 3).

use fforest_core::refusal::{REF_158, Refusal};

use super::model::{Geometry, Polygon, ReadOptions, Ring};

fn ref_158(locator: &str) -> Refusal {
    Refusal::at(REF_158, locator).expect("registered REF_158")
}

// ----------------------------------------------------------------------------- WKB

struct WkbCursor<'a> {
    data: &'a [u8],
    pos: usize,
    drop_zm: bool,
    dropped_zm: u64,
}

impl<'a> WkbCursor<'a> {
    fn new(data: &'a [u8], drop_zm: bool) -> Self {
        Self {
            data,
            pos: 0,
            drop_zm,
            dropped_zm: 0,
        }
    }

    fn read_u8(&mut self) -> Result<u8, Refusal> {
        let b = *self
            .data
            .get(self.pos)
            .ok_or_else(|| ref_158("geo.vector.wkb.eof"))?;
        self.pos += 1;
        Ok(b)
    }

    fn read_u32(&mut self, le: bool) -> Result<u32, Refusal> {
        let end = self
            .pos
            .checked_add(4)
            .ok_or_else(|| ref_158("geo.vector.wkb.u32_overflow"))?;
        let s = self
            .data
            .get(self.pos..end)
            .ok_or_else(|| ref_158("geo.vector.wkb.u32_eof"))?;
        self.pos = end;
        let arr = [s[0], s[1], s[2], s[3]];
        Ok(if le {
            u32::from_le_bytes(arr)
        } else {
            u32::from_be_bytes(arr)
        })
    }

    fn read_f64(&mut self, le: bool) -> Result<f64, Refusal> {
        let end = self
            .pos
            .checked_add(8)
            .ok_or_else(|| ref_158("geo.vector.wkb.f64_overflow"))?;
        let s = self
            .data
            .get(self.pos..end)
            .ok_or_else(|| ref_158("geo.vector.wkb.f64_eof"))?;
        self.pos = end;
        let arr = [s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]];
        Ok(if le {
            f64::from_le_bytes(arr)
        } else {
            f64::from_be_bytes(arr)
        })
    }

    fn read_coord(&mut self, le: bool, extra_dims: u32) -> Result<[f64; 2], Refusal> {
        let x = self.read_f64(le)?;
        let y = self.read_f64(le)?;
        for _ in 0..extra_dims {
            let _ = self.read_f64(le)?;
            self.dropped_zm = self
                .dropped_zm
                .checked_add(1)
                .ok_or_else(|| ref_158("geo.vector.wkb.dropped_overflow"))?;
        }
        Ok([x, y])
    }

    fn read_ring(&mut self, le: bool, extra_dims: u32) -> Result<Ring, Refusal> {
        let count = self.read_u32(le)? as usize;
        let bytes_per = (2 + extra_dims as usize) * 8;
        if count.saturating_mul(bytes_per) > self.data.len().saturating_sub(self.pos) {
            return Err(ref_158("geo.vector.wkb.ring_truncated"));
        }
        let mut pts = Vec::with_capacity(count);
        for _ in 0..count {
            pts.push(self.read_coord(le, extra_dims)?);
        }
        Ok(Ring(pts))
    }

    fn read_geometry(&mut self) -> Result<Geometry, Refusal> {
        let bo = self.read_u8()?;
        let le = match bo {
            0 => false,
            1 => true,
            _ => return Err(ref_158("geo.vector.wkb.byte_order")),
        };
        let raw_type = self.read_u32(le)?;
        // EWKB high-bit flags (Z=0x80000000, M=0x40000000, SRID=0x20000000) are outside the subset.
        if (raw_type & 0xF000_0000) != 0 {
            return Err(ref_158("geo.vector.wkb.ewkb_flags_unsupported"));
        }
        let (base_type, extra_dims) = match raw_type {
            1..=6 => (raw_type, 0u32),
            1001..=1006 => {
                if !self.drop_zm {
                    return Err(ref_158("geo.vector.wkb.undeclared_z"));
                }
                (raw_type - 1000, 1)
            }
            2001..=2006 => {
                if !self.drop_zm {
                    return Err(ref_158("geo.vector.wkb.undeclared_m"));
                }
                (raw_type - 2000, 1)
            }
            3001..=3006 => {
                if !self.drop_zm {
                    return Err(ref_158("geo.vector.wkb.undeclared_zm"));
                }
                (raw_type - 3000, 2)
            }
            _ => return Err(ref_158("geo.vector.wkb.unsupported_type")),
        };

        match base_type {
            1 => {
                let p = self.read_coord(le, extra_dims)?;
                if p[0].is_nan() && p[1].is_nan() {
                    Ok(Geometry::Empty)
                } else {
                    Ok(Geometry::Point(p))
                }
            }
            2 => {
                let count = self.read_u32(le)? as usize;
                let bytes_per = (2 + extra_dims as usize) * 8;
                if count.saturating_mul(bytes_per) > self.data.len().saturating_sub(self.pos) {
                    return Err(ref_158("geo.vector.wkb.linestring_truncated"));
                }
                if count == 0 {
                    return Ok(Geometry::Empty);
                }
                let mut pts = Vec::with_capacity(count);
                for _ in 0..count {
                    pts.push(self.read_coord(le, extra_dims)?);
                }
                Ok(Geometry::LineString(pts))
            }
            3 => {
                let num_rings = self.read_u32(le)? as usize;
                if num_rings == 0 {
                    return Ok(Geometry::Empty);
                }
                let exterior = self.read_ring(le, extra_dims)?;
                let mut holes = Vec::with_capacity(num_rings - 1);
                for _ in 1..num_rings {
                    holes.push(self.read_ring(le, extra_dims)?);
                }
                Ok(Geometry::Polygon(Polygon { exterior, holes }))
            }
            4 => {
                let count = self.read_u32(le)? as usize;
                if count == 0 {
                    return Ok(Geometry::Empty);
                }
                let mut pts = Vec::with_capacity(count);
                for _ in 0..count {
                    match self.read_geometry()? {
                        Geometry::Point(p) => pts.push(p),
                        _ => return Err(ref_158("geo.vector.wkb.multipoint_child")),
                    }
                }
                Ok(Geometry::MultiPoint(pts))
            }
            5 => {
                let count = self.read_u32(le)? as usize;
                if count == 0 {
                    return Ok(Geometry::Empty);
                }
                let mut lines = Vec::with_capacity(count);
                for _ in 0..count {
                    match self.read_geometry()? {
                        Geometry::LineString(ls) => lines.push(ls),
                        _ => return Err(ref_158("geo.vector.wkb.multilinestring_child")),
                    }
                }
                Ok(Geometry::MultiLineString(lines))
            }
            6 => {
                let count = self.read_u32(le)? as usize;
                if count == 0 {
                    return Ok(Geometry::Empty);
                }
                let mut polys = Vec::with_capacity(count);
                for _ in 0..count {
                    match self.read_geometry()? {
                        Geometry::Polygon(p) => polys.push(p),
                        _ => return Err(ref_158("geo.vector.wkb.multipolygon_child")),
                    }
                }
                Ok(Geometry::MultiPolygon(polys))
            }
            _ => Err(ref_158("geo.vector.wkb.unsupported_type")),
        }
    }
}

/// Decode ISO 2D WKB (strict `drop_zm = false`; `BD-135` Scope §6).
pub fn from_wkb(b: &[u8]) -> Result<Geometry, Refusal> {
    let (g, _) = from_wkb_with_options(b, ReadOptions::default())?;
    Ok(g)
}

/// Decode ISO WKB with explicit [`ReadOptions`], returning `(geometry, dropped_zm_ordinates)`.
pub fn from_wkb_with_options(b: &[u8], opts: ReadOptions) -> Result<(Geometry, u64), Refusal> {
    let mut cur = WkbCursor::new(b, opts.drop_zm);
    let geom = cur.read_geometry()?;
    if cur.pos != b.len() {
        return Err(ref_158("geo.vector.wkb.trailing_bytes"));
    }
    Ok((geom, cur.dropped_zm))
}

fn push_wkb_ring(out: &mut Vec<u8>, ring: &Ring) {
    out.extend_from_slice(&(ring.0.len() as u32).to_le_bytes());
    for &[x, y] in &ring.0 {
        out.extend_from_slice(&x.to_le_bytes());
        out.extend_from_slice(&y.to_le_bytes());
    }
}

/// Encode [`Geometry`] as little-endian ISO 2D WKB (exact `f64` bit round-trip).
pub fn to_wkb(g: &Geometry) -> Vec<u8> {
    let mut out = Vec::new();
    write_wkb(g, &mut out);
    out
}

fn write_wkb(g: &Geometry, out: &mut Vec<u8>) {
    out.push(1u8); // NDR little-endian
    match g {
        Geometry::Point([x, y]) => {
            out.extend_from_slice(&1u32.to_le_bytes());
            out.extend_from_slice(&x.to_le_bytes());
            out.extend_from_slice(&y.to_le_bytes());
        }
        Geometry::LineString(pts) => {
            out.extend_from_slice(&2u32.to_le_bytes());
            out.extend_from_slice(&(pts.len() as u32).to_le_bytes());
            for &[x, y] in pts {
                out.extend_from_slice(&x.to_le_bytes());
                out.extend_from_slice(&y.to_le_bytes());
            }
        }
        Geometry::Polygon(p) => {
            out.extend_from_slice(&3u32.to_le_bytes());
            out.extend_from_slice(&((1 + p.holes.len()) as u32).to_le_bytes());
            push_wkb_ring(out, &p.exterior);
            for h in &p.holes {
                push_wkb_ring(out, h);
            }
        }
        Geometry::MultiPoint(pts) => {
            out.extend_from_slice(&4u32.to_le_bytes());
            out.extend_from_slice(&(pts.len() as u32).to_le_bytes());
            for &pt in pts {
                write_wkb(&Geometry::Point(pt), out);
            }
        }
        Geometry::MultiLineString(lines) => {
            out.extend_from_slice(&5u32.to_le_bytes());
            out.extend_from_slice(&(lines.len() as u32).to_le_bytes());
            for ls in lines {
                write_wkb(&Geometry::LineString(ls.clone()), out);
            }
        }
        Geometry::MultiPolygon(polys) => {
            out.extend_from_slice(&6u32.to_le_bytes());
            out.extend_from_slice(&(polys.len() as u32).to_le_bytes());
            for poly in polys {
                write_wkb(&Geometry::Polygon(poly.clone()), out);
            }
        }
        Geometry::Empty => {
            out.extend_from_slice(&1u32.to_le_bytes());
            out.extend_from_slice(&f64::NAN.to_le_bytes());
            out.extend_from_slice(&f64::NAN.to_le_bytes());
        }
    }
}

// ----------------------------------------------------------------------------- GeoPackage binary blob

/// Decode a GeoPackage binary geometry blob (`BD-135` Scope §7), returning `(srs_id, geometry)`.
pub fn from_gpkg_blob(b: &[u8]) -> Result<(i32, Geometry), Refusal> {
    let (srs_id, geom, _) = from_gpkg_blob_with_options(b, ReadOptions::default())?;
    Ok((srs_id, geom))
}

/// Decode a GeoPackage binary geometry blob with [`ReadOptions`], returning
/// `(srs_id, geometry, dropped_zm_ordinates)`.
pub fn from_gpkg_blob_with_options(
    b: &[u8],
    opts: ReadOptions,
) -> Result<(i32, Geometry, u64), Refusal> {
    if b.len() < 8 || &b[0..2] != b"GP" {
        return Err(ref_158("geo.vector.gpkg_blob.magic"));
    }
    if b[2] != 0 {
        return Err(ref_158("geo.vector.gpkg_blob.version"));
    }
    let flags = b[3];
    // Bit 5 = extended binary type (1 => outside subset); bits 6..7 reserved (must be 0).
    if (flags & 0xE0) != 0 {
        return Err(ref_158("geo.vector.gpkg_blob.extended_or_reserved_flags"));
    }
    let le = (flags & 0x01) != 0;
    let env_ind = (flags >> 1) & 0x07;
    let is_empty = (flags & 0x10) != 0;
    let env_bytes: usize = match env_ind {
        0 => 0,
        1 => 32,
        2 | 3 => 48,
        4 => 64,
        _ => return Err(ref_158("geo.vector.gpkg_blob.invalid_envelope_indicator")),
    };
    let srs_bytes = [b[4], b[5], b[6], b[7]];
    let srs_id = if le {
        i32::from_le_bytes(srs_bytes)
    } else {
        i32::from_be_bytes(srs_bytes)
    };
    let wkb_start = 8 + env_bytes;
    if b.len() < wkb_start {
        return Err(ref_158("geo.vector.gpkg_blob.truncated_envelope"));
    }
    if is_empty {
        // If WKB payload is present on an empty blob, validate it is well-formed WKB too.
        if wkb_start < b.len() {
            let (_, dropped) = from_wkb_with_options(&b[wkb_start..], opts)?;
            return Ok((srs_id, Geometry::Empty, dropped));
        }
        return Ok((srs_id, Geometry::Empty, 0));
    }
    let (geom, dropped) = from_wkb_with_options(&b[wkb_start..], opts)?;
    Ok((srs_id, geom, dropped))
}

/// Encode `(srs_id, geometry)` as a standard GeoPackage binary geometry blob (envelope indicator 0).
pub fn to_gpkg_blob(srs_id: i32, g: &Geometry) -> Vec<u8> {
    let flags = if matches!(g, Geometry::Empty) {
        0x11u8 // empty + little-endian
    } else {
        0x01u8 // standard + envelope 0 + little-endian
    };
    let wkb = to_wkb(g);
    let mut out = Vec::with_capacity(8 + wkb.len());
    out.extend_from_slice(b"GP");
    out.push(0u8);
    out.push(flags);
    out.extend_from_slice(&srs_id.to_le_bytes());
    out.extend_from_slice(&wkb);
    out
}

// ----------------------------------------------------------------------------- WKT

struct WktParser<'a> {
    src: &'a str,
    pos: usize,
    drop_zm: bool,
    dropped_zm: u64,
}

impl<'a> WktParser<'a> {
    fn new(src: &'a str, drop_zm: bool) -> Self {
        Self {
            src,
            pos: 0,
            drop_zm,
            dropped_zm: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.src.as_bytes().get(self.pos) {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn peek_byte(&mut self) -> Option<u8> {
        self.skip_ws();
        self.src.as_bytes().get(self.pos).copied()
    }

    fn consume_char(&mut self, expected: u8) -> Result<(), Refusal> {
        self.skip_ws();
        if self.src.as_bytes().get(self.pos) == Some(&expected) {
            self.pos += 1;
            Ok(())
        } else {
            Err(ref_158("geo.vector.wkt.expected_char"))
        }
    }

    fn read_word(&mut self) -> Result<String, Refusal> {
        self.skip_ws();
        let start = self.pos;
        while let Some(&b) = self.src.as_bytes().get(self.pos) {
            if b.is_ascii_alphabetic() {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(ref_158("geo.vector.wkt.expected_keyword"));
        }
        Ok(self.src[start..self.pos].to_ascii_uppercase())
    }

    fn peek_word(&mut self) -> Option<String> {
        let saved = self.pos;
        let res = self.read_word().ok();
        self.pos = saved;
        res
    }

    fn read_f64(&mut self) -> Result<f64, Refusal> {
        self.skip_ws();
        let start = self.pos;
        while let Some(&b) = self.src.as_bytes().get(self.pos) {
            if b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(ref_158("geo.vector.wkt.expected_number"));
        }
        let val = self.src[start..self.pos]
            .parse::<f64>()
            .map_err(|_| ref_158("geo.vector.wkt.invalid_number"))?;
        if !val.is_finite() {
            return Err(ref_158("geo.vector.wkt.nonfinite_number"));
        }
        Ok(val)
    }

    fn read_zm_tag(&mut self) -> Result<u32, Refusal> {
        let Some(w) = self.peek_word() else {
            return Ok(0);
        };
        let extra = match w.as_str() {
            "Z" | "M" => 1,
            "ZM" => 2,
            _ => return Ok(0),
        };
        let _ = self.read_word()?;
        if !self.drop_zm {
            return Err(ref_158("geo.vector.wkt.undeclared_zm"));
        }
        Ok(extra)
    }

    fn try_consume_empty(&mut self) -> bool {
        if self.peek_word().as_deref() == Some("EMPTY") {
            let _ = self.read_word();
            true
        } else {
            false
        }
    }

    fn read_coord(&mut self, extra_dims: u32) -> Result<[f64; 2], Refusal> {
        let x = self.read_f64()?;
        let y = self.read_f64()?;
        for _ in 0..extra_dims {
            let _ = self.read_f64()?;
            self.dropped_zm = self
                .dropped_zm
                .checked_add(1)
                .ok_or_else(|| ref_158("geo.vector.wkt.dropped_overflow"))?;
        }
        // Reject undeclared 3rd/4th ordinate even when Z/M keyword was omitted.
        if extra_dims == 0
            && let Some(b) = self.peek_byte()
            && (b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.'))
        {
            return Err(ref_158("geo.vector.wkt.unexpected_extra_ordinate"));
        }
        Ok([x, y])
    }

    fn read_coord_list(&mut self, extra_dims: u32) -> Result<Vec<[f64; 2]>, Refusal> {
        self.consume_char(b'(')?;
        let mut pts = Vec::new();
        loop {
            pts.push(self.read_coord(extra_dims)?);
            match self.peek_byte() {
                Some(b',') => {
                    self.consume_char(b',')?;
                }
                Some(b')') => {
                    self.consume_char(b')')?;
                    break;
                }
                _ => return Err(ref_158("geo.vector.wkt.coord_list_delim")),
            }
        }
        Ok(pts)
    }

    fn read_polygon_body(&mut self, extra_dims: u32) -> Result<Polygon, Refusal> {
        self.consume_char(b'(')?;
        let mut rings = Vec::new();
        loop {
            rings.push(Ring(self.read_coord_list(extra_dims)?));
            match self.peek_byte() {
                Some(b',') => self.consume_char(b',')?,
                Some(b')') => {
                    self.consume_char(b')')?;
                    break;
                }
                _ => return Err(ref_158("geo.vector.wkt.polygon_delim")),
            }
        }
        let mut it = rings.into_iter();
        let exterior = it.next().ok_or_else(|| ref_158("geo.vector.wkt.empty_polygon_body"))?;
        Ok(Polygon {
            exterior,
            holes: it.collect(),
        })
    }

    fn parse(&mut self) -> Result<Geometry, Refusal> {
        let kw = self.read_word()?;
        if kw == "EMPTY" {
            return Ok(Geometry::Empty);
        }
        let extra = self.read_zm_tag()?;
        match kw.as_str() {
            "POINT" => {
                if self.try_consume_empty() {
                    return Ok(Geometry::Empty);
                }
                self.consume_char(b'(')?;
                let pt = self.read_coord(extra)?;
                self.consume_char(b')')?;
                Ok(Geometry::Point(pt))
            }
            "LINESTRING" => {
                if self.try_consume_empty() {
                    return Ok(Geometry::Empty);
                }
                Ok(Geometry::LineString(self.read_coord_list(extra)?))
            }
            "POLYGON" => {
                if self.try_consume_empty() {
                    return Ok(Geometry::Empty);
                }
                Ok(Geometry::Polygon(self.read_polygon_body(extra)?))
            }
            "MULTIPOINT" => {
                if self.try_consume_empty() {
                    return Ok(Geometry::Empty);
                }
                self.consume_char(b'(')?;
                let mut pts = Vec::new();
                loop {
                    if self.peek_byte() == Some(b'(') {
                        self.consume_char(b'(')?;
                        pts.push(self.read_coord(extra)?);
                        self.consume_char(b')')?;
                    } else {
                        pts.push(self.read_coord(extra)?);
                    }
                    match self.peek_byte() {
                        Some(b',') => self.consume_char(b',')?,
                        Some(b')') => {
                            self.consume_char(b')')?;
                            break;
                        }
                        _ => return Err(ref_158("geo.vector.wkt.multipoint_delim")),
                    }
                }
                Ok(Geometry::MultiPoint(pts))
            }
            "MULTILINESTRING" => {
                if self.try_consume_empty() {
                    return Ok(Geometry::Empty);
                }
                self.consume_char(b'(')?;
                let mut lines = Vec::new();
                loop {
                    lines.push(self.read_coord_list(extra)?);
                    match self.peek_byte() {
                        Some(b',') => self.consume_char(b',')?,
                        Some(b')') => {
                            self.consume_char(b')')?;
                            break;
                        }
                        _ => return Err(ref_158("geo.vector.wkt.multilinestring_delim")),
                    }
                }
                Ok(Geometry::MultiLineString(lines))
            }
            "MULTIPOLYGON" => {
                if self.try_consume_empty() {
                    return Ok(Geometry::Empty);
                }
                self.consume_char(b'(')?;
                let mut polys = Vec::new();
                loop {
                    polys.push(self.read_polygon_body(extra)?);
                    match self.peek_byte() {
                        Some(b',') => self.consume_char(b',')?,
                        Some(b')') => {
                            self.consume_char(b')')?;
                            break;
                        }
                        _ => return Err(ref_158("geo.vector.wkt.multipolygon_delim")),
                    }
                }
                Ok(Geometry::MultiPolygon(polys))
            }
            _ => Err(ref_158("geo.vector.wkt.unsupported_type")),
        }
    }
}

/// Parse 2D WKT (`BD-135` Scope §6; strict `drop_zm = false`).
pub fn from_wkt(s: &str) -> Result<Geometry, Refusal> {
    let (g, _) = from_wkt_with_options(s, ReadOptions::default())?;
    Ok(g)
}

/// Parse WKT with [`ReadOptions`], returning `(geometry, dropped_zm_ordinates)`.
pub fn from_wkt_with_options(s: &str, opts: ReadOptions) -> Result<(Geometry, u64), Refusal> {
    let mut p = WktParser::new(s, opts.drop_zm);
    let geom = p.parse()?;
    p.skip_ws();
    if p.pos != s.len() {
        return Err(ref_158("geo.vector.wkt.trailing_tokens"));
    }
    Ok((geom, p.dropped_zm))
}

fn fmt_coords(pts: &[[f64; 2]], out: &mut String) {
    out.push('(');
    for (idx, &[x, y]) in pts.iter().enumerate() {
        if idx > 0 {
            out.push_str(", ");
        }
        out.push_str(&format!("{x} {y}"));
    }
    out.push(')');
}

fn fmt_polygon(poly: &Polygon, out: &mut String) {
    out.push('(');
    fmt_coords(&poly.exterior.0, out);
    for h in &poly.holes {
        out.push_str(", ");
        fmt_coords(&h.0, out);
    }
    out.push(')');
}

/// Format [`Geometry`] in Rust's shortest round-trip WKT representation (bit-exact on `f64`).
pub fn to_wkt(g: &Geometry) -> String {
    let mut out = String::new();
    match g {
        Geometry::Point([x, y]) => out.push_str(&format!("POINT ({x} {y})")),
        Geometry::MultiPoint(pts) => {
            if pts.is_empty() {
                out.push_str("MULTIPOINT EMPTY");
            } else {
                out.push_str("MULTIPOINT (");
                for (i, &[x, y]) in pts.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&format!("({x} {y})"));
                }
                out.push(')');
            }
        }
        Geometry::LineString(pts) => {
            if pts.is_empty() {
                out.push_str("LINESTRING EMPTY");
            } else {
                out.push_str("LINESTRING ");
                fmt_coords(pts, &mut out);
            }
        }
        Geometry::MultiLineString(lines) => {
            if lines.is_empty() {
                out.push_str("MULTILINESTRING EMPTY");
            } else {
                out.push_str("MULTILINESTRING (");
                for (i, ls) in lines.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    fmt_coords(ls, &mut out);
                }
                out.push(')');
            }
        }
        Geometry::Polygon(p) => {
            out.push_str("POLYGON ");
            fmt_polygon(p, &mut out);
        }
        Geometry::MultiPolygon(polys) => {
            if polys.is_empty() {
                out.push_str("MULTIPOLYGON EMPTY");
            } else {
                out.push_str("MULTIPOLYGON (");
                for (i, poly) in polys.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    fmt_polygon(poly, &mut out);
                }
                out.push(')');
            }
        }
        Geometry::Empty => out.push_str("POINT EMPTY"),
    }
    out
}
