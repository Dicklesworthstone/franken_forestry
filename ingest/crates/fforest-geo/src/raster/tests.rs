//! Unit tests and 1,000-raster-per-sample-kind property suite for `fforest-geo::raster` (`BD-134`).
//!
//! Reference encoders live strictly under `#[cfg(test)]` (no GeoTIFF writer in production code,
//! `BD-134` Scope §14).

use super::decode::{adler32, decode_lzw, decode_packbits, decode_zlib};
use super::*;

use fforest_core::lift::philox::philox4x32_10;
use fforest_core::rand::seed_root;
use fforest_core::refusal::{InputNeed, REF_132, REF_157, REF_158, Refusal};
use fforest_core::units::Ratio;

// ----------------------------------------------------------------------------- Test-only reference encoders

struct IfdTag {
    tag: u16,
    field_type: u16,
    count: u32,
    bytes: Vec<u8>,
}

fn push_u16(bo: ByteOrder, v: u16, out: &mut Vec<u8>) {
    match bo {
        ByteOrder::Little => out.extend_from_slice(&v.to_le_bytes()),
        ByteOrder::Big => out.extend_from_slice(&v.to_be_bytes()),
    }
}

fn push_u32(bo: ByteOrder, v: u32, out: &mut Vec<u8>) {
    match bo {
        ByteOrder::Little => out.extend_from_slice(&v.to_le_bytes()),
        ByteOrder::Big => out.extend_from_slice(&v.to_be_bytes()),
    }
}

fn push_u64(bo: ByteOrder, v: u64, out: &mut Vec<u8>) {
    match bo {
        ByteOrder::Little => out.extend_from_slice(&v.to_le_bytes()),
        ByteOrder::Big => out.extend_from_slice(&v.to_be_bytes()),
    }
}

fn tag_u16(bo: ByteOrder, tag: u16, vals: &[u16]) -> IfdTag {
    let mut b = Vec::with_capacity(vals.len() * 2);
    for &v in vals {
        push_u16(bo, v, &mut b);
    }
    IfdTag {
        tag,
        field_type: 3,
        count: vals.len() as u32,
        bytes: b,
    }
}

fn tag_u32(bo: ByteOrder, tag: u16, vals: &[u32]) -> IfdTag {
    let mut b = Vec::with_capacity(vals.len() * 4);
    for &v in vals {
        push_u32(bo, v, &mut b);
    }
    IfdTag {
        tag,
        field_type: 4,
        count: vals.len() as u32,
        bytes: b,
    }
}

fn tag_f64(bo: ByteOrder, tag: u16, vals: &[f64]) -> IfdTag {
    let mut b = Vec::with_capacity(vals.len() * 8);
    for &v in vals {
        push_u64(bo, v.to_bits(), &mut b);
    }
    IfdTag {
        tag,
        field_type: 12,
        count: vals.len() as u32,
        bytes: b,
    }
}

fn tag_ascii(tag: u16, s: &str) -> IfdTag {
    let mut b = s.as_bytes().to_vec();
    if !b.ends_with(&[0]) {
        b.push(0);
    }
    IfdTag {
        tag,
        field_type: 2,
        count: b.len() as u32,
        bytes: b,
    }
}

fn encode_packbits(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        // Check for run of >= 3 identical bytes.
        let mut run = 1usize;
        while i + run < data.len() && run < 128 && data[i + run] == data[i] {
            run += 1;
        }
        if run >= 3 {
            out.push((1_isize - run as isize) as i8 as u8);
            out.push(data[i]);
            i += run;
        } else {
            let start = i;
            let mut lit = 0usize;
            while i < data.len() && lit < 128 {
                let mut look = 1usize;
                while i + look < data.len() && look < 3 && data[i + look] == data[i] {
                    look += 1;
                }
                if look >= 3 && lit > 0 {
                    break;
                }
                i += 1;
                lit += 1;
            }
            out.push((lit - 1) as u8);
            out.extend_from_slice(&data[start..start + lit]);
        }
    }
    out
}

struct BitWriterMsb {
    out: Vec<u8>,
    buf: u64,
    bits: u32,
}

impl BitWriterMsb {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            buf: 0,
            bits: 0,
        }
    }

    fn write(&mut self, code: u16, width: u32) {
        self.buf = (self.buf << width) | u64::from(code);
        self.bits += width;
        while self.bits >= 8 {
            self.bits -= 8;
            self.out.push(((self.buf >> self.bits) & 0xFF) as u8);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.out.push(((self.buf << (8 - self.bits)) & 0xFF) as u8);
        }
        self.out
    }
}

fn encode_lzw_tiff(data: &[u8]) -> Vec<u8> {
    use std::collections::BTreeMap;
    const CLEAR: u16 = 256;
    const EOI: u16 = 257;

    let mut w = BitWriterMsb::new();
    let mut dict: BTreeMap<(u16, u8), u16> = BTreeMap::new();
    let mut next_code: u16 = 258;
    let mut width = 9u32;

    w.write(CLEAR, width);
    if data.is_empty() {
        w.write(EOI, width);
        return w.finish();
    }

    let mut prefix = u16::from(data[0]);
    for &byte in &data[1..] {
        if let Some(&code) = dict.get(&(prefix, byte)) {
            prefix = code;
        } else {
            w.write(prefix, width);
            dict.insert((prefix, byte), next_code);
            next_code += 1;
            match next_code {
                512 => width = 10,
                1024 => width = 11,
                2048 => width = 12,
                4094 => {
                    w.write(CLEAR, width);
                    dict.clear();
                    next_code = 258;
                    width = 9;
                }
                _ => {}
            }
            prefix = u16::from(byte);
        }
    }
    w.write(prefix, width);
    w.write(EOI, width);
    w.finish()
}

fn encode_zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 16);
    out.push(0x78); // CM=8, CINFO=7
    out.push(0x01); // FCHECK valid, FDICT=0
    let mut pos = 0;
    loop {
        let rem = data.len() - pos;
        let chunk_len = rem.min(65_535);
        let bfinal = u8::from(pos + chunk_len == data.len());
        out.push(bfinal); // BFINAL | BTYPE=00
        let len16 = chunk_len as u16;
        out.extend_from_slice(&len16.to_le_bytes());
        out.extend_from_slice(&(!len16).to_le_bytes());
        out.extend_from_slice(&data[pos..pos + chunk_len]);
        pos += chunk_len;
        if bfinal == 1 {
            break;
        }
    }
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn apply_predictor2(
    kind: SampleKind,
    bo: ByteOrder,
    cols: usize,
    rows: usize,
    samples: usize,
    buf: &mut [u8],
) {
    let bps = kind.byte_width();
    let row_bytes = cols * samples * bps;
    for r in 0..rows {
        let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
        match bps {
            1 => {
                for i in (samples..row_bytes).rev() {
                    row[i] = row[i].wrapping_sub(row[i - samples]);
                }
            }
            2 => {
                let stride = samples * 2;
                for c in (1..cols).rev() {
                    for s in 0..samples {
                        let cur = c * stride + s * 2;
                        let prev = cur - stride;
                        let p = bo.read_u16(&row[prev..prev + 2]);
                        let v = bo.read_u16(&row[cur..cur + 2]);
                        bo.write_u16(v.wrapping_sub(p), &mut row[cur..cur + 2]);
                    }
                }
            }
            4 => {
                let stride = samples * 4;
                for c in (1..cols).rev() {
                    for s in 0..samples {
                        let cur = c * stride + s * 4;
                        let prev = cur - stride;
                        let p = bo.read_u32(&row[prev..prev + 4]);
                        let v = bo.read_u32(&row[cur..cur + 4]);
                        bo.write_u32(v.wrapping_sub(p), &mut row[cur..cur + 4]);
                    }
                }
            }
            8 => {
                let stride = samples * 8;
                for c in (1..cols).rev() {
                    for s in 0..samples {
                        let cur = c * stride + s * 8;
                        let prev = cur - stride;
                        let p = bo.read_u64(&row[prev..prev + 8]);
                        let v = bo.read_u64(&row[cur..cur + 8]);
                        bo.write_u64(v.wrapping_sub(p), &mut row[cur..cur + 8]);
                    }
                }
            }
            _ => unreachable!(),
        }
    }
}

fn apply_predictor3(
    kind: SampleKind,
    bo: ByteOrder,
    cols: usize,
    rows: usize,
    samples: usize,
    buf: &mut [u8],
) {
    let bps = kind.byte_width();
    let row_samples = cols * samples;
    let row_bytes = row_samples * bps;
    let mut shuffled = vec![0u8; row_bytes];
    for r in 0..rows {
        let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
        for k in 0..row_samples {
            let src = k * bps;
            for b in 0..bps {
                let src_idx = match bo {
                    ByteOrder::Big => src + b,
                    ByteOrder::Little => src + (bps - 1 - b),
                };
                shuffled[b * row_samples + k] = row[src_idx];
            }
        }
        for i in (samples..row_bytes).rev() {
            shuffled[i] = shuffled[i].wrapping_sub(shuffled[i - samples]);
        }
        row.copy_from_slice(&shuffled);
    }
}

struct TestTiffSpec<'a> {
    bo: ByteOrder,
    width: u32,
    height: u32,
    samples: u16,
    kind: SampleKind,
    compression: u16,
    predictor: u16,
    layout: Layout,
    raw_pixels: &'a [u8],
    extra_tags: Vec<IfdTag>,
}

fn sample_format_and_bps(kind: SampleKind) -> (u16, u16) {
    match kind {
        SampleKind::U8 => (1, 8),
        SampleKind::U16 => (1, 16),
        SampleKind::U32 => (1, 32),
        SampleKind::U64 => (1, 64),
        SampleKind::I8 => (2, 8),
        SampleKind::I16 => (2, 16),
        SampleKind::I32 => (2, 32),
        SampleKind::I64 => (2, 64),
        SampleKind::F32 => (3, 32),
        SampleKind::F64 => (3, 64),
    }
}

fn encode_chunk(compression: u16, raw: &[u8]) -> Vec<u8> {
    match compression {
        1 => raw.to_vec(),
        5 => encode_lzw_tiff(raw),
        8 | 32946 => encode_zlib_stored(raw),
        32773 => encode_packbits(raw),
        _ => raw.to_vec(),
    }
}

fn encode_test_tiff(spec: TestTiffSpec<'_>) -> Vec<u8> {
    let bo = spec.bo;
    let bps = spec.kind.byte_width();
    let samples = usize::from(spec.samples);
    let pixel_bytes = samples * bps;
    let (sf, bps_bits) = sample_format_and_bps(spec.kind);

    let mut chunk_payloads = Vec::new();
    match spec.layout {
        Layout::Strips { rows_per_strip } => {
            let n_strips = spec.height.div_ceil(rows_per_strip);
            let row_bytes = (spec.width as usize) * pixel_bytes;
            for s in 0..n_strips {
                let y0 = s * rows_per_strip;
                let rows = (spec.height - y0).min(rows_per_strip) as usize;
                let mut raw =
                    spec.raw_pixels[(y0 as usize) * row_bytes..(y0 as usize + rows) * row_bytes]
                        .to_vec();
                match spec.predictor {
                    2 => apply_predictor2(spec.kind, bo, spec.width as usize, rows, samples, &mut raw),
                    3 => apply_predictor3(spec.kind, bo, spec.width as usize, rows, samples, &mut raw),
                    _ => {}
                }
                chunk_payloads.push(encode_chunk(spec.compression, &raw));
            }
        }
        Layout::Tiles {
            width: tw,
            height: tl,
        } => {
            let tx_n = spec.width.div_ceil(tw);
            let ty_n = spec.height.div_ceil(tl);
            let src_row_bytes = (spec.width as usize) * pixel_bytes;
            let tile_row_bytes = (tw as usize) * pixel_bytes;
            for ty in 0..ty_n {
                for tx in 0..tx_n {
                    let mut raw = vec![0u8; (tl as usize) * tile_row_bytes];
                    let x0 = tx * tw;
                    let y0 = ty * tl;
                    let valid_w = (spec.width - x0).min(tw) as usize;
                    let valid_h = (spec.height - y0).min(tl) as usize;
                    for ry in 0..valid_h {
                        let src_start = ((y0 as usize) + ry) * src_row_bytes + (x0 as usize) * pixel_bytes;
                        let dst_start = ry * tile_row_bytes;
                        raw[dst_start..dst_start + valid_w * pixel_bytes]
                            .copy_from_slice(&spec.raw_pixels[src_start..src_start + valid_w * pixel_bytes]);
                    }
                    match spec.predictor {
                        2 => apply_predictor2(spec.kind, bo, tw as usize, tl as usize, samples, &mut raw),
                        3 => apply_predictor3(spec.kind, bo, tw as usize, tl as usize, samples, &mut raw),
                        _ => {}
                    }
                    chunk_payloads.push(encode_chunk(spec.compression, &raw));
                }
            }
        }
    }

    let mut out = Vec::new();
    match bo {
        ByteOrder::Little => out.extend_from_slice(b"II"),
        ByteOrder::Big => out.extend_from_slice(b"MM"),
    }
    push_u16(bo, 42, &mut out);
    push_u32(bo, 0, &mut out); // placeholder for first IFD offset

    let mut chunk_offsets = Vec::with_capacity(chunk_payloads.len());
    let mut chunk_counts = Vec::with_capacity(chunk_payloads.len());
    for payload in &chunk_payloads {
        chunk_offsets.push(out.len() as u32);
        chunk_counts.push(payload.len() as u32);
        out.extend_from_slice(payload);
    }

    let mut tags = vec![
        tag_u32(bo, TAG_IMAGE_WIDTH, &[spec.width]),
        tag_u32(bo, TAG_IMAGE_LENGTH, &[spec.height]),
        tag_u16(bo, TAG_BITS_PER_SAMPLE, &vec![bps_bits; samples]),
        tag_u16(bo, TAG_COMPRESSION, &[spec.compression]),
        tag_u16(bo, TAG_PHOTOMETRIC, &[1]),
        tag_u16(bo, TAG_SAMPLES_PER_PIXEL, &[spec.samples]),
        tag_u16(bo, TAG_PLANAR_CONFIG, &[1]),
        tag_u16(bo, TAG_PREDICTOR, &[spec.predictor]),
        tag_u16(bo, TAG_SAMPLE_FORMAT, &vec![sf; samples]),
    ];
    match spec.layout {
        Layout::Strips { rows_per_strip } => {
            tags.push(tag_u32(bo, TAG_STRIP_OFFSETS, &chunk_offsets));
            tags.push(tag_u32(bo, TAG_ROWS_PER_STRIP, &[rows_per_strip]));
            tags.push(tag_u32(bo, TAG_STRIP_BYTE_COUNTS, &chunk_counts));
        }
        Layout::Tiles { width, height } => {
            tags.push(tag_u32(bo, TAG_TILE_WIDTH, &[width]));
            tags.push(tag_u32(bo, TAG_TILE_LENGTH, &[height]));
            tags.push(tag_u32(bo, TAG_TILE_OFFSETS, &chunk_offsets));
            tags.push(tag_u32(bo, TAG_TILE_BYTE_COUNTS, &chunk_counts));
        }
    }
    for extra in spec.extra_tags {
        tags.retain(|t| t.tag != extra.tag);
        tags.push(extra);
    }
    tags.sort_by_key(|t| t.tag);

    let mut extra_data_offsets = Vec::with_capacity(tags.len());
    for t in &tags {
        if t.bytes.len() > 4 {
            extra_data_offsets.push(out.len() as u32);
            out.extend_from_slice(&t.bytes);
        } else {
            extra_data_offsets.push(0);
        }
    }

    let ifd_off = out.len() as u32;
    let mut hdr_off = [0u8; 4];
    bo.write_u32(ifd_off, &mut hdr_off);
    out[4..8].copy_from_slice(&hdr_off);

    push_u16(bo, tags.len() as u16, &mut out);
    for (t, &val_off) in tags.iter().zip(extra_data_offsets.iter()) {
        push_u16(bo, t.tag, &mut out);
        push_u16(bo, t.field_type, &mut out);
        push_u32(bo, t.count, &mut out);
        if t.bytes.len() <= 4 {
            let mut inline = [0u8; 4];
            inline[..t.bytes.len()].copy_from_slice(&t.bytes);
            out.extend_from_slice(&inline);
        } else {
            push_u32(bo, val_off, &mut out);
        }
    }
    push_u32(bo, 0, &mut out); // next IFD = 0
    out
}

pub(crate) fn encode_multi_level_cog_u16(
    dims: &[(u32, u32)],
    scale0: [f64; 2],
    with_ghost: bool,
) -> Vec<u8> {
    let bo = ByteOrder::Little;
    let mut out = Vec::new();
    out.extend_from_slice(b"II");
    push_u16(bo, 42, &mut out);
    push_u32(bo, 0, &mut out);
    if with_ghost {
        out.extend_from_slice(b"GDAL_STRUCTURAL_METADATA_SIZE=000040 bytes\nLAYOUT=IFDS_BEFORE_DATA\n");
    }

    let mut prev_next_ptr: usize = 4;
    for (idx, &(w, h)) in dims.iter().enumerate() {
        let tw = w.min(4);
        let tl = h.min(4);
        let tx_n = w.div_ceil(tw);
        let ty_n = h.div_ceil(tl);
        let mut tile_offsets = Vec::new();
        let mut tile_counts = Vec::new();
        for ty in 0..ty_n {
            for tx in 0..tx_n {
                let mut tile = Vec::with_capacity((tw * tl * 2) as usize);
                for py in 0..tl {
                    for px in 0..tw {
                        let v = ((idx as u16) * 100 + (ty * tl + py) as u16 * 10 + (tx * tw + px) as u16) + 1;
                        tile.extend_from_slice(&v.to_le_bytes());
                    }
                }
                tile_offsets.push(out.len() as u32);
                tile_counts.push(tile.len() as u32);
                out.extend_from_slice(&tile);
            }
        }

        let mut tags = vec![
            tag_u32(bo, TAG_NEW_SUBFILE_TYPE, &[u32::from(idx > 0)]),
            tag_u32(bo, TAG_IMAGE_WIDTH, &[w]),
            tag_u32(bo, TAG_IMAGE_LENGTH, &[h]),
            tag_u16(bo, TAG_BITS_PER_SAMPLE, &[16]),
            tag_u16(bo, TAG_COMPRESSION, &[1]),
            tag_u16(bo, TAG_SAMPLES_PER_PIXEL, &[1]),
            tag_u16(bo, TAG_PLANAR_CONFIG, &[1]),
            tag_u16(bo, TAG_PREDICTOR, &[1]),
            tag_u32(bo, TAG_TILE_WIDTH, &[tw]),
            tag_u32(bo, TAG_TILE_LENGTH, &[tl]),
            tag_u32(bo, TAG_TILE_OFFSETS, &tile_offsets),
            tag_u32(bo, TAG_TILE_BYTE_COUNTS, &tile_counts),
            tag_u16(bo, TAG_SAMPLE_FORMAT, &[1]),
        ];
        if idx == 0 {
            tags.push(tag_f64(bo, TAG_MODEL_PIXEL_SCALE, &[scale0[0], scale0[1], 0.0]));
            tags.push(tag_f64(bo, TAG_MODEL_TIEPOINT, &[0.0, 0.0, 0.0, 1000.0, 2000.0, 0.0]));
        }
        tags.sort_by_key(|t| t.tag);

        let mut val_offs = Vec::with_capacity(tags.len());
        for t in &tags {
            if t.bytes.len() > 4 {
                val_offs.push(out.len() as u32);
                out.extend_from_slice(&t.bytes);
            } else {
                val_offs.push(0);
            }
        }

        let ifd_off = out.len() as u32;
        let mut ptr_bytes = [0u8; 4];
        bo.write_u32(ifd_off, &mut ptr_bytes);
        out[prev_next_ptr..prev_next_ptr + 4].copy_from_slice(&ptr_bytes);

        push_u16(bo, tags.len() as u16, &mut out);
        for (t, &vo) in tags.iter().zip(val_offs.iter()) {
            push_u16(bo, t.tag, &mut out);
            push_u16(bo, t.field_type, &mut out);
            push_u32(bo, t.count, &mut out);
            if t.bytes.len() <= 4 {
                let mut inline = [0u8; 4];
                inline[..t.bytes.len()].copy_from_slice(&t.bytes);
                out.extend_from_slice(&inline);
            } else {
                push_u32(bo, vo, &mut out);
            }
        }
        prev_next_ptr = out.len();
        push_u32(bo, 0, &mut out);
    }
    out
}

// ----------------------------------------------------------------------------- Named BD-134 tests

#[test]
fn header_both_byte_orders() {
    let vals: Vec<u16> = (1u16..=16).map(|i| i * 317).collect();
    let mut le_raw = Vec::new();
    let mut be_raw = Vec::new();
    for &v in &vals {
        le_raw.extend_from_slice(&v.to_le_bytes());
        be_raw.extend_from_slice(&v.to_be_bytes());
    }
    let le_tiff = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Little,
        width: 4,
        height: 4,
        samples: 1,
        kind: SampleKind::U16,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 4 },
        raw_pixels: &le_raw,
        extra_tags: Vec::new(),
    });
    let be_tiff = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Big,
        width: 4,
        height: 4,
        samples: 1,
        kind: SampleKind::U16,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 4 },
        raw_pixels: &be_raw,
        extra_tags: Vec::new(),
    });
    let t_le = open(&le_tiff).unwrap();
    let t_be = open(&be_tiff).unwrap();
    let b_le = t_le.read_window(0, 0, 0, 4, 4).unwrap();
    let b_be = t_be.read_window(0, 0, 0, 4, 4).unwrap();
    assert_eq!(b_le, b_be);
    assert_eq!(
        b_le,
        Band::U16(vals.into_iter().map(Some).collect())
    );
}

#[test]
fn ifd_loop_refused() {
    let mut tiff = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Little,
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::U8,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &[1, 2, 3, 4],
        extra_tags: Vec::new(),
    });
    // Point next_ifd back to first_ifd (self-loop).
    let first_ifd = [tiff[4], tiff[5], tiff[6], tiff[7]];
    let end = tiff.len();
    tiff[end - 4..end].copy_from_slice(&first_ifd);
    let err = open(&tiff).expect_err("IFD loop must refuse 158");
    assert_eq!(err.code(), REF_158);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn lzw_known_vectors() {
    // Long varied stream crossing 511, 1023, 2047 code-width bumps and mid-stream ClearCode.
    let mut payload = Vec::with_capacity(12_000);
    for i in 0u32..12_000 {
        payload.push(((i.wrapping_mul(37) ^ (i >> 3)) & 0xFF) as u8);
    }
    let encoded = encode_lzw_tiff(&payload);
    let decoded = decode_lzw(&encoded, payload.len()).unwrap();
    assert_eq!(decoded, payload);

    // Explicitly trigger mid-stream ClearCode (write 2 segments concatenated with ClearCode).
    let mut w = BitWriterMsb::new();
    w.write(256, 9); // CLEAR
    w.write(b'A' as u16, 9);
    w.write(b'B' as u16, 9);
    w.write(258, 9); // "AB"
    w.write(256, 9); // CLEAR mid-stream
    w.write(b'C' as u16, 9);
    w.write(b'C' as u16, 9);
    w.write(258, 9); // "CC" (KwKwK or table entry 258 after reset)
    w.write(257, 9); // EOI
    let stream = w.finish();
    assert_eq!(decode_lzw(&stream, 8).unwrap(), b"ABABCCCC");

    // Explicit KwKwK case (code == next_code): CLEAR, 'A', 258, EOI -> "AAA".
    let mut kw = BitWriterMsb::new();
    kw.write(256, 9);
    kw.write(b'A' as u16, 9);
    kw.write(258, 9);
    kw.write(257, 9);
    assert_eq!(decode_lzw(&kw.finish(), 3).unwrap(), b"AAA");
}

#[test]
fn deflate_block_types() {
    // 1. Stored block (BTYPE=00).
    let msg = b"franken_forestry stored deflate test payload 1234567890";
    let stored = encode_zlib_stored(msg);
    assert_eq!(decode_zlib(&stored, msg.len()).unwrap(), msg);

    // 2. Fixed Huffman block (BTYPE=01) with literals + LZ77 match: "ABCABCABC".
    // Bit stream (LSB-first):
    // BFINAL=1 (1b), BTYPE=01 (2b)
    // Fixed Huffman 8-bit codes are MSB-first reversed in stream:
    // lit c in 0..=143 has code (0x30 + c) in 8 bits, written MSB-first into LSB stream!
    struct BitWriterLsb {
        out: Vec<u8>,
        buf: u64,
        bits: u32,
    }
    impl BitWriterLsb {
        fn new() -> Self {
            Self { out: Vec::new(), buf: 0, bits: 0 }
        }
        fn push_lsb(&mut self, val: u32, width: u32) {
            self.buf |= u64::from(val) << self.bits;
            self.bits += width;
            while self.bits >= 8 {
                self.out.push((self.buf & 0xFF) as u8);
                self.buf >>= 8;
                self.bits -= 8;
            }
        }
        fn push_huff_msb(&mut self, code: u32, width: u32) {
            for b in (0..width).rev() {
                self.push_lsb((code >> b) & 1, 1);
            }
        }
        fn finish(mut self) -> Vec<u8> {
            if self.bits > 0 {
                self.out.push((self.buf & 0xFF) as u8);
            }
            self.out
        }
    }
    let mut bw = BitWriterLsb::new();
    bw.push_lsb(1, 1); // BFINAL = 1
    bw.push_lsb(1, 2); // BTYPE = 01 (fixed Huffman)
    for &ch in b"ABC" {
        bw.push_huff_msb(0x30 + u32::from(ch), 8);
    }
    // Length 6 = symbol 260 (base 6, 0 extra bits) -> fixed code for 260 is (260 - 256) = 4 in 7 bits.
    bw.push_huff_msb(4, 7);
    // Distance 3 = dist symbol 2 (base 3, 0 extra bits) -> fixed 5-bit code = 2.
    bw.push_huff_msb(2, 5);
    // End of block = symbol 256 -> fixed 7-bit code = 0.
    bw.push_huff_msb(0, 7);
    let mut fixed_zlib = vec![0x78, 0x9C];
    fixed_zlib.extend_from_slice(&bw.finish());
    fixed_zlib.extend_from_slice(&adler32(b"ABCABCABC").to_be_bytes());
    assert_eq!(decode_zlib(&fixed_zlib, 9).unwrap(), b"ABCABCABC");

    // 3. Dynamic Huffman block (BTYPE=10): minimal tree encoding literals 'X'(88), 'Y'(89), EOB(256) + match.
    // Code-length alphabet uses only symbols 0 (len 2), 2 (len 2), 18 (len 1):
    // Wait: assign 2-bit codes to CL symbols 0, 2, 17, 18 (complete tree: 4 × 2^-2 = 1):
    // CL len[0]=2, len[2]=2, len[17]=2, len[18]=2.
    // Canonical codes: sym 0 -> 00, sym 2 -> 01, sym 17 -> 10, sym 18 -> 11.
    // Lit/len table (HLIT = 257): len[88]=2, len[89]=2, len[90]=2, len[256]=2 (complete: 4 × 2^-2 = 1).
    // Dist table (HDIST = 1): len[0]=1 (valid single-symbol dist table, unused).
    // cl_order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].
    // Indices needed: 17(pos 1), 18(pos 2), 0(pos 3), 2(pos 15) -> HCLEN = 16 (encodes 16 - 4 = 12).
    let mut dbw = BitWriterLsb::new();
    dbw.push_lsb(1, 1); // BFINAL = 1
    dbw.push_lsb(2, 2); // BTYPE = 10 (dynamic)
    dbw.push_lsb(0, 5); // HLIT = 257
    dbw.push_lsb(0, 5); // HDIST = 1
    dbw.push_lsb(12, 4); // HCLEN = 16
    let cl_order = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2];
    for sym in cl_order {
        let len = match sym {
            0 | 2 | 17 | 18 => 2,
            _ => 0,
        };
        dbw.push_lsb(len, 3);
    }
    // Encode 258 code lengths (257 lit/len + 1 dist):
    // 0..87 (88 zeros): sym 18 (code 11) + 7-bit (88 - 11 = 77)
    dbw.push_huff_msb(0b11, 2);
    dbw.push_lsb(77, 7);
    // 88, 89, 90 -> len 2 (sym 2 = code 01) three times
    for _ in 0..3 {
        dbw.push_huff_msb(0b01, 2);
    }
    // 91..255 (165 zeros): 138 zeros (sym 18 + 127) + 27 zeros (sym 18 + 16)
    dbw.push_huff_msb(0b11, 2);
    dbw.push_lsb(127, 7);
    dbw.push_huff_msb(0b11, 2);
    dbw.push_lsb(16, 7);
    // 256 (EOB) -> len 2 (sym 2 = code 01)
    dbw.push_huff_msb(0b01, 2);
    // dist[0] -> len 0 (sym 0 = code 00) — unused because no back-references!
    dbw.push_huff_msb(0b00, 2);
    // Lit/len canonical codes (all len 2): 88->00, 89->01, 90->10, 256->11.
    // Emit "XYZXY" then EOB:
    for code in [0b00, 0b01, 0b10, 0b00, 0b01, 0b11] {
        dbw.push_huff_msb(code, 2);
    }
    let mut dyn_zlib = vec![0x78, 0x9C];
    dyn_zlib.extend_from_slice(&dbw.finish());
    dyn_zlib.extend_from_slice(&adler32(b"XYZXY").to_be_bytes());
    assert_eq!(decode_zlib(&dyn_zlib, 5).unwrap(), b"XYZXY");

    // 4. Bad Adler-32 refused with 158.
    let mut bad_adler = stored.clone();
    let last = bad_adler.len() - 1;
    bad_adler[last] ^= 0x01;
    assert_eq!(decode_zlib(&bad_adler, msg.len()).unwrap_err().code(), REF_158);

    // 5. Truncated stream refused with 158.
    assert_eq!(
        decode_zlib(&stored[..stored.len() - 5], msg.len()).unwrap_err().code(),
        REF_158
    );

    // 6. Trailing garbage refused with 158.
    let mut trailing = stored;
    trailing.push(0x00);
    assert_eq!(decode_zlib(&trailing, msg.len()).unwrap_err().code(), REF_158);
}

#[test]
fn packbits_runs_and_literals() {
    // Literal 3 bytes [1, 2, 3], no-op 128 (0x80), run of 4 bytes of 0xAA (-3 = 0xFD), literal 1 byte [9].
    let stream = [2u8, 1, 2, 3, 0x80, 0xFD, 0xAA, 0, 9];
    let out = decode_packbits(&stream, 8).unwrap();
    assert_eq!(out, vec![1, 2, 3, 0xAA, 0xAA, 0xAA, 0xAA, 9]);
}

#[test]
fn predictor2_wrapping() {
    // u8, u16, i16, u32 rows with deliberate wraparound across zero/max.
    let u8_vals = vec![250u8, 5, 255, 0, 128, 127];
    let t_u8 = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Little,
        width: 6,
        height: 1,
        samples: 1,
        kind: SampleKind::U8,
        compression: 1,
        predictor: 2,
        layout: Layout::Strips { rows_per_strip: 1 },
        raw_pixels: &u8_vals,
        extra_tags: Vec::new(),
    });
    assert_eq!(
        open(&t_u8).unwrap().read_window(0, 0, 0, 6, 1).unwrap(),
        Band::U8(u8_vals.into_iter().map(Some).collect())
    );

    let u16_vals = vec![65_530u16, 10, 65_535, 0, 32_768, 32_767];
    let u16_raw: Vec<u8> = u16_vals.iter().flat_map(|v| v.to_be_bytes()).collect();
    let t_u16 = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Big,
        width: 6,
        height: 1,
        samples: 1,
        kind: SampleKind::U16,
        compression: 5,
        predictor: 2,
        layout: Layout::Strips { rows_per_strip: 1 },
        raw_pixels: &u16_raw,
        extra_tags: Vec::new(),
    });
    assert_eq!(
        open(&t_u16).unwrap().read_window(0, 0, 0, 6, 1).unwrap(),
        Band::U16(u16_vals.into_iter().map(Some).collect())
    );

    let i16_vals = vec![-32_760i16, 32_760, -1, 0, 15_000, -15_000];
    let i16_raw: Vec<u8> = i16_vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    let t_i16 = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Little,
        width: 6,
        height: 1,
        samples: 1,
        kind: SampleKind::I16,
        compression: 8,
        predictor: 2,
        layout: Layout::Strips { rows_per_strip: 1 },
        raw_pixels: &i16_raw,
        extra_tags: Vec::new(),
    });
    assert_eq!(
        open(&t_i16).unwrap().read_window(0, 0, 0, 6, 1).unwrap(),
        Band::I16(i16_vals.into_iter().map(Some).collect())
    );

    let u32_vals = vec![u32::MAX - 5, 12, u32::MAX, 0];
    let u32_raw: Vec<u8> = u32_vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    let t_u32 = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Little,
        width: 4,
        height: 1,
        samples: 1,
        kind: SampleKind::U32,
        compression: 32773,
        predictor: 2,
        layout: Layout::Strips { rows_per_strip: 1 },
        raw_pixels: &u32_raw,
        extra_tags: Vec::new(),
    });
    assert_eq!(
        open(&t_u32).unwrap().read_window(0, 0, 0, 4, 1).unwrap(),
        Band::U32(u32_vals.into_iter().map(Some).collect())
    );
}

#[test]
fn predictor3_float_rows() {
    let f32_vals = [123.5_f32, -45.25, 0.0, 1.0e-5, 9999.125, -0.001_25];
    let f64_vals = [123.5_f64, -45.25, 0.0, 1.0e-12, 999_999.125, -0.000_125];
    for bo in [ByteOrder::Little, ByteOrder::Big] {
        let f32_raw: Vec<u8> = f32_vals
            .iter()
            .flat_map(|v| match bo {
                ByteOrder::Little => v.to_le_bytes(),
                ByteOrder::Big => v.to_be_bytes(),
            })
            .collect();
        let t32 = encode_test_tiff(TestTiffSpec {
            bo,
            width: 3,
            height: 2,
            samples: 1,
            kind: SampleKind::F32,
            compression: 8,
            predictor: 3,
            layout: Layout::Strips { rows_per_strip: 2 },
            raw_pixels: &f32_raw,
            extra_tags: Vec::new(),
        });
        assert_eq!(
            open(&t32).unwrap().read_window(0, 0, 0, 3, 2).unwrap(),
            Band::F32(f32_vals.iter().copied().map(Some).collect())
        );

        let f64_raw: Vec<u8> = f64_vals
            .iter()
            .flat_map(|v| match bo {
                ByteOrder::Little => v.to_le_bytes(),
                ByteOrder::Big => v.to_be_bytes(),
            })
            .collect();
        let t64 = encode_test_tiff(TestTiffSpec {
            bo,
            width: 3,
            height: 2,
            samples: 1,
            kind: SampleKind::F64,
            compression: 5,
            predictor: 3,
            layout: Layout::Strips { rows_per_strip: 2 },
            raw_pixels: &f64_raw,
            extra_tags: Vec::new(),
        });
        assert_eq!(
            open(&t64).unwrap().read_window(0, 0, 0, 3, 2).unwrap(),
            Band::F64(f64_vals.iter().copied().map(Some).collect())
        );
    }
}

#[test]
fn strips_short_last_strip() {
    // 5 rows with rows_per_strip = 2 -> strips of 2, 2, 1 rows.
    let vals: Vec<u8> = (1u8..=15).collect();
    let tiff = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Little,
        width: 3,
        height: 5,
        samples: 1,
        kind: SampleKind::U8,
        compression: 5,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &vals,
        extra_tags: Vec::new(),
    });
    let opened = open(&tiff).unwrap();
    assert_eq!(
        opened.read_window(0, 0, 0, 3, 5).unwrap(),
        Band::U8(vals.iter().copied().map(Some).collect())
    );
    // Window straddling strip boundaries including the short final strip.
    assert_eq!(
        opened.read_window(0, 1, 3, 2, 2).unwrap(),
        Band::U8(vec![Some(11), Some(12), Some(14), Some(15)])
    );
}

#[test]
fn tiles_padded_edges() {
    // 5x5 image with 4x4 tiles -> 2x2 tiles, right/bottom edge tiles padded to 4x4 and cropped on read.
    let vals: Vec<u16> = (1u16..=25).collect();
    let raw: Vec<u8> = vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    let tiff = encode_test_tiff(TestTiffSpec {
        bo: ByteOrder::Little,
        width: 5,
        height: 5,
        samples: 1,
        kind: SampleKind::U16,
        compression: 8,
        predictor: 2,
        layout: Layout::Tiles { width: 4, height: 4 },
        raw_pixels: &raw,
        extra_tags: Vec::new(),
    });
    let opened = open(&tiff).unwrap();
    assert_eq!(
        opened.read_window(0, 0, 0, 5, 5).unwrap(),
        Band::U16(vals.iter().copied().map(Some).collect())
    );
    // Sub-window touching all 4 tiles including the 1x1 bottom-right padded edge tile.
    assert_eq!(
        opened.read_window(0, 3, 3, 2, 2).unwrap(),
        Band::U16(vec![Some(19), Some(20), Some(24), Some(25)])
    );
}

#[test]
fn geokeys_projected_geographic_vertical() {
    let bo = ByteOrder::Little;
    let gk_dir: Vec<u16> = vec![
        1, 1, 0, 8, // version 1, rev 1.0, 8 keys
        1024, 0, 1, 1, // GTModelType = Projected
        1025, 0, 1, 1, // GTRasterType = PixelIsArea
        2048, 0, 1, 4269, // GeographicType = NAD83
        3072, 0, 1, 5070, // ProjectedCSType = EPSG:5070
        3076, 0, 1, 9001, // ProjLinearUnits = metre
        4096, 0, 1, 5703, // VerticalCSType = NAVD88
        4098, 0, 1, 5103, // VerticalDatum = NAVD88
        4099, 0, 1, 9001, // VerticalUnits = metre
    ];
    let tiff = encode_test_tiff(TestTiffSpec {
        bo,
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::U8,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &[1, 2, 3, 4],
        extra_tags: vec![tag_u16(bo, TAG_GEO_KEY_DIRECTORY, &gk_dir)],
    });
    let opened = open(&tiff).unwrap();
    let gk = opened.geokeys();
    assert_eq!(gk.model_type, Some(1));
    assert_eq!(gk.raster_type, RasterType::PixelIsArea);
    assert_eq!(gk.geographic, Some(4269));
    assert_eq!(gk.projected, Some(5070));
    assert_eq!(gk.linear_units, Some(9001));
    assert_eq!(gk.vertical_cs, Some(5703));
    assert_eq!(gk.vertical_datum, Some(5103));
    assert_eq!(gk.vertical_units, Some(9001));
    assert_eq!(gk.raw.len(), 8);
}

#[test]
fn pixel_is_point_shift() {
    let bo = ByteOrder::Little;
    let gk_area = vec![1, 1, 0, 1, 1025, 0, 1, 1];
    let gk_point = vec![1, 1, 0, 1, 1025, 0, 1, 2];
    let common_tags = |gk: &[u16]| {
        vec![
            tag_f64(bo, TAG_MODEL_PIXEL_SCALE, &[30.0, 30.0, 0.0]),
            tag_f64(bo, TAG_MODEL_TIEPOINT, &[0.0, 0.0, 0.0, 1000.0, 2000.0, 0.0]),
            tag_u16(bo, TAG_GEO_KEY_DIRECTORY, gk),
        ]
    };
    let area_tiff = encode_test_tiff(TestTiffSpec {
        bo,
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::U8,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &[1, 2, 3, 4],
        extra_tags: common_tags(&gk_area),
    });
    let point_tiff = encode_test_tiff(TestTiffSpec {
        bo,
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::U8,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &[1, 2, 3, 4],
        extra_tags: common_tags(&gk_point),
    });
    let t_area = open(&area_tiff).unwrap();
    let t_point = open(&point_tiff).unwrap();
    assert_eq!(t_area.levels()[0].origin, [1000.0, 2000.0]);
    assert_eq!(t_point.levels()[0].origin, [985.0, 2015.0]);
}

#[test]
fn nodata_is_absent_never_zero() {
    let bo = ByteOrder::Little;
    // Integer nodata (-9999) + real zero pixel (0) must stay distinct!
    let i16_vals = [-9999i16, 0, 42, -9999];
    let i16_raw: Vec<u8> = i16_vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    let t_int = encode_test_tiff(TestTiffSpec {
        bo,
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::I16,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &i16_raw,
        extra_tags: vec![tag_ascii(TAG_GDAL_NODATA, "-9999")],
    });
    let b_int = open(&t_int).unwrap().read_window(0, 0, 0, 2, 2).unwrap();
    assert_eq!(b_int, Band::I16(vec![None, Some(0), Some(42), None]));

    // Float nodata (-9999.0) AND NaN both decode to None, never Some(0.0).
    let f32_vals = [-9999.0_f32, f32::NAN, 0.0, 12.5];
    let f32_raw: Vec<u8> = f32_vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    let t_flt = encode_test_tiff(TestTiffSpec {
        bo,
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::F32,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &f32_raw,
        extra_tags: vec![tag_ascii(TAG_GDAL_NODATA, "-9999")],
    });
    let b_flt = open(&t_flt).unwrap().read_window(0, 0, 0, 2, 2).unwrap();
    assert_eq!(b_flt, Band::F32(vec![None, None, Some(0.0), Some(12.5)]));
}

#[test]
fn outside_subset_refused() {
    let bo = ByteOrder::Little;
    let base = |extra: Vec<IfdTag>, compression: u16| {
        encode_test_tiff(TestTiffSpec {
            bo,
            width: 2,
            height: 2,
            samples: 1,
            kind: SampleKind::U8,
            compression,
            predictor: 1,
            layout: Layout::Strips { rows_per_strip: 2 },
            raw_pixels: &[1, 2, 3, 4],
            extra_tags: extra,
        })
    };

    // Compression 7 (JPEG) and 50000 (ZSTD).
    for comp in [7u16, 50_000] {
        let err = open(&base(Vec::new(), comp)).expect_err("unsupported compression");
        assert_eq!(err.code(), REF_158);
        assert_eq!(err.exit().0, 3);
    }

    // BigTIFF (magic 43).
    let bigtiff = [b'I', b'I', 43, 0, 8, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(open(&bigtiff).unwrap_err().code(), REF_158);

    // SampleFormat 4 (undefined).
    let sf4 = base(vec![tag_u16(bo, TAG_SAMPLE_FORMAT, &[4])], 1);
    assert_eq!(open(&sf4).unwrap_err().code(), REF_158);

    // PlanarConfiguration 2 (planar/separate).
    let pc2 = base(vec![tag_u16(bo, TAG_PLANAR_CONFIG, &[2])], 1);
    assert_eq!(open(&pc2).unwrap_err().code(), REF_158);

    // Rotated ModelTransformation (m[1] != 0).
    let rot = base(
        vec![tag_f64(
            bo,
            TAG_MODEL_TRANSFORMATION,
            &[
                10.0, 0.5, 0.0, 100.0, // rotated!
                0.0, -10.0, 0.0, 200.0,
                0.0, 0.0, 0.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
        )],
        1,
    );
    assert_eq!(open(&rot).unwrap_err().code(), REF_158);

    // Mask IFD (NewSubfileType bit 2 = 4).
    let mask = base(vec![tag_u32(bo, TAG_NEW_SUBFILE_TYPE, &[4])], 1);
    assert_eq!(open(&mask).unwrap_err().code(), REF_158);

    // Palette PhotometricInterpretation (3).
    let pal = base(vec![tag_u16(bo, TAG_PHOTOMETRIC, &[3])], 1);
    assert_eq!(open(&pal).unwrap_err().code(), REF_158);
}

#[test]
fn malformed_refused_158() {
    let bo = ByteOrder::Little;
    // Strip whose byte count runs past EOF.
    let strip_oob = encode_test_tiff(TestTiffSpec {
        bo,
        width: 2,
        height: 2,
        samples: 1,
        kind: SampleKind::U8,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: 2 },
        raw_pixels: &[1, 2, 3, 4],
        extra_tags: vec![tag_u32(bo, TAG_STRIP_BYTE_COUNTS, &[99_999])],
    });
    assert_eq!(open(&strip_oob).unwrap_err().code(), REF_158);

    // Short tile (uncompressed tile byte count smaller than tile_w * tile_h * bps).
    let short_tile = encode_test_tiff(TestTiffSpec {
        bo,
        width: 4,
        height: 4,
        samples: 1,
        kind: SampleKind::U8,
        compression: 1,
        predictor: 1,
        layout: Layout::Tiles { width: 4, height: 4 },
        raw_pixels: &[1u8; 16],
        extra_tags: vec![tag_u32(bo, TAG_TILE_BYTE_COUNTS, &[4])],
    });
    let opened = open(&short_tile).unwrap();
    assert_eq!(
        opened.read_window(0, 0, 0, 4, 4).unwrap_err().code(),
        REF_158
    );

    // IFD offset outside file.
    let bad_ifd = [b'I', b'I', 42, 0, 0xFF, 0xFF, 0x00, 0x00];
    assert_eq!(open(&bad_ifd).unwrap_err().code(), REF_158);
}

#[test]
fn refusal_158_row_fields() {
    let r = Refusal::at(REF_158, "geo.raster.test").expect("registered REF_158");
    assert_eq!(r.code(), REF_158);
    assert_eq!(r.exit().0, 3);
    assert!(!r.retryable());
    assert_eq!(r.retry_after_s(), None);
    assert_eq!(r.docs().0.as_str(), "robot-docs#FFOREST-REF-158");
    assert_eq!(r.fix_cmd(), None);
    assert_eq!(
        r.fix_hint(),
        "compile with --producer oracle (Transferred), or re-admit the source in a supported encoding"
    );
    assert_eq!(
        r.requires_input(),
        &[InputNeed::Role {
            role: fforest_core::ids::RoleId("fforest-mirror".into()),
            verb: fforest_core::ids::VerbId("data mirror".into()),
        }]
    );
}

#[test]
fn declared_crs_matches_geokey() {
    let proj_5070 = GeoKeys {
        projected: Some(5070),
        geographic: Some(4269),
        ..GeoKeys::default()
    };
    assert!(check_declared_crs(&proj_5070, 5070).is_ok());
    assert_eq!(
        check_declared_crs(&proj_5070, 3005).unwrap_err().code(),
        REF_132
    );
    assert_eq!(
        check_declared_crs(&proj_5070, 0).unwrap_err().code(),
        REF_132
    );

    let missing = GeoKeys::default();
    assert_eq!(
        check_declared_crs(&missing, 5070).unwrap_err().code(),
        REF_132
    );

    let user_def_proj = GeoKeys {
        projected: Some(32767),
        ..GeoKeys::default()
    };
    assert_eq!(
        check_declared_crs(&user_def_proj, 5070).unwrap_err().code(),
        REF_132
    );

    let user_def_geog = GeoKeys {
        projected: Some(5070),
        geographic: Some(32767),
        ..GeoKeys::default()
    };
    assert_eq!(
        check_declared_crs(&user_def_geog, 5070).unwrap_err().code(),
        REF_132
    );

    let geog_4269 = GeoKeys {
        geographic: Some(4269),
        ..GeoKeys::default()
    };
    assert!(check_declared_crs(&geog_4269, 4269).is_ok());
}

#[test]
fn declared_vertical_matches_geokey() {
    let navd88 = GeoKeys {
        vertical_cs: Some(5703),
        vertical_units: Some(9001),
        ..GeoKeys::default()
    };
    assert!(check_declared_vertical(&navd88, 5703, 9001).is_ok());
    // CGVD2013 (6647) under NAVD88 (5703) declaration refuses 157.
    let cgvd = GeoKeys {
        vertical_cs: Some(6647),
        vertical_units: Some(9001),
        ..GeoKeys::default()
    };
    assert_eq!(
        check_declared_vertical(&cgvd, 5703, 9001).unwrap_err().code(),
        REF_157
    );
    // Mismatched units (9002 feet vs 9001 metres) refuses 157.
    let wrong_units = GeoKeys {
        vertical_cs: Some(5703),
        vertical_units: Some(9002),
        ..GeoKeys::default()
    };
    assert_eq!(
        check_declared_vertical(&wrong_units, 5703, 9001).unwrap_err().code(),
        REF_157
    );
    // Absent vertical keys pass (declaration governs).
    let absent = GeoKeys::default();
    assert!(check_declared_vertical(&absent, 5703, 9001).is_ok());
}

#[test]
fn role_resampling_table() {
    assert_eq!(
        resampling_for("dem"),
        (Resample::AreaWeighted, LayerKind::Continuous)
    );
    for role in [
        "opening_lcms",
        "opening_landfire",
        "landfire_fuel",
        "treemap",
        "eco",
        "soil",
    ] {
        let pair = resampling_for(role);
        assert_eq!(pair, (Resample::Nearest, LayerKind::Categorical));
        assert_ne!(pair, (Resample::AreaWeighted, LayerKind::Categorical));
    }
}

struct AffineMap {
    scale_mm: f64,
    offset_px: [f64; 2],
}

impl ToSourcePixel for AffineMap {
    fn map(&self, x_mm: i64, y_mm: i64) -> Result<[f64; 2], Refusal> {
        Ok([
            (x_mm as f64) / self.scale_mm + self.offset_px[0],
            (y_mm as f64) / self.scale_mm + self.offset_px[1],
        ])
    }
}

fn dummy_info(w: u32, h: u32, kind: SampleKind) -> LevelInfo {
    LevelInfo {
        width: w,
        height: h,
        samples: 1,
        kind,
        compression: 1,
        predictor: 1,
        layout: Layout::Strips { rows_per_strip: h },
        origin: [0.0, 0.0],
        pixel_size: [1.0, -1.0],
        nodata: None,
    }
}

#[test]
fn resample_nearest_keeps_classes() {
    let src = Band::U16(vec![Some(101), Some(205), None, Some(309)]);
    let info = dummy_info(2, 2, SampleKind::U16);
    let target = TargetGrid {
        cell_mm: 1000,
        origin_mm: [0, 0],
        rows: 2,
        cols: 2,
        segmentation_mm: 1000,
    };
    let map = AffineMap {
        scale_mm: 1000.0,
        offset_px: [0.0, 0.0],
    };
    let Resampled::Categorical(out) = resample(
        &src,
        &info,
        &target,
        &map,
        Resample::Nearest,
        LayerKind::Categorical,
    )
    .unwrap() else {
        panic!("expected categorical output");
    };
    assert_eq!(
        out,
        vec![
            Some(vec![(101, Ratio::ONE)]),
            Some(vec![(205, Ratio::ONE)]),
            None,
            Some(vec![(309, Ratio::ONE)]),
        ]
    );
}

#[test]
fn resample_area_weighted_continuous_exact() {
    // 2x2 source [10, 20; 30, 40], target 1x1 offset by half a pixel -> exact quarter weights = 25.0.
    let src = Band::F64(vec![Some(10.0), Some(20.0), Some(30.0), Some(40.0)]);
    let info = dummy_info(2, 2, SampleKind::F64);
    let target = TargetGrid {
        cell_mm: 1000,
        origin_mm: [0, 0],
        rows: 1,
        cols: 1,
        segmentation_mm: 500,
    };
    let map = AffineMap {
        scale_mm: 1000.0,
        offset_px: [0.5, 0.5],
    };
    let Resampled::Continuous(out) = resample(
        &src,
        &info,
        &target,
        &map,
        Resample::AreaWeighted,
        LayerKind::Continuous,
    )
    .unwrap() else {
        panic!("expected continuous output");
    };
    let (mean, frac) = out[0].expect("present overlap");
    assert!((mean - 25.0).abs() < 1.0e-12, "expected 25.0, got {mean}");
    assert_eq!(frac, Ratio::ONE);

    // With one absent corner (None), present fraction is 3/4 and mean is (10 + 20 + 40) / 3.
    let src_gap = Band::F64(vec![Some(10.0), Some(20.0), None, Some(40.0)]);
    let Resampled::Continuous(out_gap) = resample(
        &src_gap,
        &info,
        &target,
        &map,
        Resample::AreaWeighted,
        LayerKind::Continuous,
    )
    .unwrap() else {
        panic!("expected continuous output");
    };
    let (mean_gap, frac_gap) = out_gap[0].expect("present overlap");
    assert!((mean_gap - 70.0 / 3.0).abs() < 1.0e-12);
    assert_eq!(frac_gap, Ratio::new(3, 4).unwrap());
}

#[test]
fn resample_categorical_fractions_sum_to_one() {
    // 2x2 categorical source with 3 present pixels (classes 10, 10, 20) and 1 absent pixel (None).
    // Target cell shifted by (0.5, 0.5) overlaps each quarter equally -> class 10 = 2/3, class 20 = 1/3.
    let src = Band::U16(vec![Some(10), Some(10), Some(20), None]);
    let info = dummy_info(2, 2, SampleKind::U16);
    let target = TargetGrid {
        cell_mm: 1000,
        origin_mm: [0, 0],
        rows: 1,
        cols: 1,
        segmentation_mm: 500,
    };
    let map = AffineMap {
        scale_mm: 1000.0,
        offset_px: [0.5, 0.5],
    };
    let Resampled::Categorical(out) = resample(
        &src,
        &info,
        &target,
        &map,
        Resample::AreaWeighted,
        LayerKind::Categorical,
    )
    .unwrap() else {
        panic!("expected categorical output");
    };
    let dist = out[0].as_ref().expect("present overlap");
    let sum = dist
        .iter()
        .try_fold(Ratio::ZERO, |acc, &(_, r)| acc.checked_add(r))
        .unwrap();
    assert_eq!(sum, Ratio::ONE);
    assert_eq!(
        dist,
        &vec![
            (10, Ratio::new(2, 3).unwrap()),
            (20, Ratio::new(1, 3).unwrap()),
        ]
    );
}

#[test]
fn resample_has_two_methods_only() {
    fn tag(m: Resample) -> u8 {
        match m {
            Resample::Nearest => 1,
            Resample::AreaWeighted => 2,
        }
    }
    assert_eq!(tag(Resample::Nearest), 1);
    assert_eq!(tag(Resample::AreaWeighted), 2);
}

#[test]
fn prop_decode_inverts_reference_encoder() {
    // 1,000 random rasters per SampleKind (10,000 total rasters) across II/MM, strips/tiles,
    // None/LZW/DEFLATE(stored)/PackBits, and predictors 1/2/3.
    let (_, key) = seed_root("test/bd134/prop-raster", 134);
    let key2 = [key.seed as u32, (key.seed >> 32) as u32];
    let compressions = [1u16, 5, 8, 32773];

    for (k_idx, &kind) in SampleKind::ALL.iter().enumerate() {
        let is_float = matches!(kind, SampleKind::F32 | SampleKind::F64);
        let bps = kind.byte_width();
        for case in 0u32..1000 {
            let w0 = philox4x32_10([case, k_idx as u32, key.kernel, key.tile], key2);
            let bo = if (w0[0] & 1) == 0 {
                ByteOrder::Little
            } else {
                ByteOrder::Big
            };
            let width = 1 + (w0[1] % 7); // 1..=7
            let height = 1 + (w0[2] % 7); // 1..=7
            let compression = compressions[(w0[3] as usize) % compressions.len()];
            let predictor = if (w0[0] & 2) == 0 {
                1
            } else if is_float {
                3
            } else {
                2
            };
            let layout = if (w0[0] & 4) == 0 {
                Layout::Strips {
                    rows_per_strip: 1 + ((w0[1] >> 4) % height),
                }
            } else {
                Layout::Tiles {
                    width: 1 + ((w0[1] >> 8) % 4),
                    height: 1 + ((w0[2] >> 8) % 4),
                }
            };

            let n_pix = (width * height) as usize;
            let mut raw = vec![0u8; n_pix * bps];
            for p in 0..n_pix {
                let rw = philox4x32_10([case, k_idx as u32, p as u32 + 1, 0x55AA], key2);
                let dst = &mut raw[p * bps..(p + 1) * bps];
                match kind {
                    SampleKind::U8 | SampleKind::I8 => dst[0] = (rw[0] & 0xFF) as u8,
                    SampleKind::U16 | SampleKind::I16 => bo.write_u16((rw[0] & 0xFFFF) as u16, dst),
                    SampleKind::U32 | SampleKind::I32 => bo.write_u32(rw[0], dst),
                    SampleKind::U64 | SampleKind::I64 => {
                        let v = (u64::from(rw[1]) << 32) | u64::from(rw[0]);
                        bo.write_u64(v, dst);
                    }
                    SampleKind::F32 => {
                        // Finite float (avoid NaN so exact equality holds directly).
                        let f = ((rw[0] as i32) as f32) * 0.001_25;
                        bo.write_u32(f.to_bits(), dst);
                    }
                    SampleKind::F64 => {
                        let f = (f64::from(rw[0] as i32)) * 0.000_125;
                        bo.write_u64(f.to_bits(), dst);
                    }
                }
            }

            let expected = bytes_to_band(&raw, kind, bo, None);
            let encoded = encode_test_tiff(TestTiffSpec {
                bo,
                width,
                height,
                samples: 1,
                kind,
                compression,
                predictor,
                layout,
                raw_pixels: &raw,
                extra_tags: Vec::new(),
            });
            let tiff = open(&encoded).unwrap_or_else(|e| {
                panic!("open failed kind={kind:?} case={case} comp={compression} pred={predictor}: {e}")
            });
            let decoded = tiff.read_window(0, 0, 0, width, height).unwrap_or_else(|e| {
                panic!("read failed kind={kind:?} case={case} comp={compression} pred={predictor}: {e}")
            });
            assert_eq!(
                decoded, expected,
                "mismatch kind={kind:?} case={case} bo={bo:?} comp={compression} pred={predictor} layout={layout:?}"
            );
        }
    }
}

#[test]
fn lcms_patch_records() {
    let origin = [100_000_000_i64, 500_000_000_i64];
    let pix = [30_000_i64, 30_000_i64];

    // 1. 5-pixel diagonal chain is ONE kept 8-connected record (under 4-connectivity it would be
    // 5 dropped singletons!).
    let mut diag = vec![false; 6 * 6];
    for k in 0..5 {
        diag[k * 6 + k] = true;
    }
    let diag_tile = LcmsTileGrid {
        tile_row_offset: 0,
        tile_col_offset: 0,
        width: 6,
        height: 6,
        grid_origin_mm: origin,
        pixel_mm: pix,
        fast_loss: diag,
    };
    let (recs, dropped) = lcms_fast_loss_patches(&[diag_tile], 2020).expect("diag");
    assert_eq!(recs.len(), 1);
    assert_eq!(dropped, 0);
    assert_eq!(recs[0].pixel_count, 5);
    assert_eq!(recs[0].year, 2020);
    assert_eq!(recs[0].polygons.len(), 5); // 5 OGC-valid 4-connected squares sharing one record

    // 2. 4-pixel blob is dropped and counted; two corner-touching 3-pixel blobs form ONE 6-px record.
    let mut mask = vec![false; 8 * 8];
    // 2×2 = 4-pixel blob at (0,0)..(1,1) -> dropped!
    for r in 0..2 {
        for c in 0..2 {
            mask[r * 8 + c] = true;
        }
    }
    // Blob A (3 px): (4,1), (4,2), (5,1); Blob B (3 px) touching only at corner (6,2): (6,2), (6,3), (7,2).
    // Wait: (5,1) and (6,2) are diagonal 8-neighbors!
    for &(r, c) in &[(4, 1), (4, 2), (5, 1), (6, 2), (6, 3), (7, 2)] {
        mask[r * 8 + c] = true;
    }
    let tile = LcmsTileGrid {
        tile_row_offset: 0,
        tile_col_offset: 0,
        width: 8,
        height: 8,
        grid_origin_mm: origin,
        pixel_mm: pix,
        fast_loss: mask,
    };
    let ext = lcms_fast_loss_patches_detailed(std::slice::from_ref(&tile), 2021).expect("blobs");
    assert_eq!(ext.records.len(), 1);
    assert_eq!(ext.records[0].pixel_count, 6);
    assert_eq!(ext.dropped_components, 1);
    assert_eq!(ext.dropped_pixels, 4);
    assert_eq!(ext.kept_pixels + ext.dropped_pixels, 10);

    // 3. Same pixels in two distinct years produce two distinct records (different year & key).
    let (r_y1, _) = lcms_fast_loss_patches(std::slice::from_ref(&tile), 2021).expect("y1");
    let (r_y2, _) = lcms_fast_loss_patches(&[tile], 2022).expect("y2");
    assert_eq!(r_y1.len(), 1);
    assert_eq!(r_y2.len(), 1);
    assert_ne!(r_y1[0].year, r_y2[0].year);
    assert_ne!(r_y1[0].record_key, r_y2[0].record_key);

    // 4. Patch crossing an LCMS tile boundary (3 pixels in left tile, 3 pixels in right tile,
    // touching across col=3 | col=4) is strictly ONE whole record of 6 pixels!
    let mut left = vec![false; 4 * 4];
    left[4 + 3] = true;
    left[2 * 4 + 2] = true;
    left[2 * 4 + 3] = true;
    let mut right = vec![false; 4 * 4];
    right[4] = true;
    right[2 * 4] = true;
    right[2 * 4 + 1] = true;
    let t_left = LcmsTileGrid {
        tile_row_offset: 0,
        tile_col_offset: 0,
        width: 4,
        height: 4,
        grid_origin_mm: origin,
        pixel_mm: pix,
        fast_loss: left,
    };
    let t_right = LcmsTileGrid {
        tile_row_offset: 0,
        tile_col_offset: 4,
        width: 4,
        height: 4,
        grid_origin_mm: origin,
        pixel_mm: pix,
        fast_loss: right,
    };
    let ext_cross = lcms_fast_loss_patches_detailed(&[t_left, t_right], 2023).expect("cross-tile");
    assert_eq!(ext_cross.records.len(), 1);
    assert_eq!(ext_cross.dropped_components, 0);
    assert_eq!(ext_cross.records[0].pixel_count, 6);
    assert_eq!(ext_cross.kept_pixels + ext_cross.dropped_pixels, 6);
}

#[test]
fn random_raster_patch_partition() {
    let (_, pk) = seed_root("BET-LB-1/random_raster_patch_partition/v1", 146);
    let key2 = [pk.seed as u32, (pk.seed >> 32) as u32];
    let origin = [0_i64, 1_000_000_i64];
    let pix = [30_000_i64, 30_000_i64];

    for case in 0u32..128 {
        let w = 12u32;
        let h = 12u32;
        let mut mask = vec![false; (w * h) as usize];
        let mut total_loss = 0u64;
        for (idx, cell) in mask.iter_mut().enumerate() {
            let word = philox4x32_10([case, idx as u32, pk.tile, 0xBE71], key2)[0];
            // ~28% density yields a rich mix of >= 5 kept patches and < 5 dropped components.
            if (word % 100) < 28 {
                *cell = true;
                total_loss += 1;
            }
        }
        // Split each 12×12 raster across two 6×12 tiles to verify tile-boundary invariance too!
        let mut left = vec![false; 6 * 12];
        let mut right = vec![false; 6 * 12];
        for r in 0..12usize {
            for c in 0..6usize {
                left[r * 6 + c] = mask[r * 12 + c];
                right[r * 6 + c] = mask[r * 12 + (c + 6)];
            }
        }
        let whole = LcmsTileGrid {
            tile_row_offset: 0,
            tile_col_offset: 0,
            width: w,
            height: h,
            grid_origin_mm: origin,
            pixel_mm: pix,
            fast_loss: mask,
        };
        let split_l = LcmsTileGrid {
            tile_row_offset: 0,
            tile_col_offset: 0,
            width: 6,
            height: 12,
            grid_origin_mm: origin,
            pixel_mm: pix,
            fast_loss: left,
        };
        let split_r = LcmsTileGrid {
            tile_row_offset: 0,
            tile_col_offset: 6,
            width: 6,
            height: 12,
            grid_origin_mm: origin,
            pixel_mm: pix,
            fast_loss: right,
        };

        let ext_whole = lcms_fast_loss_patches_detailed(&[whole], 2024).expect("whole");
        let ext_split = lcms_fast_loss_patches_detailed(&[split_l, split_r], 2024).expect("split");

        // Exact partition + tile-boundary invariance + >= 5 pixel floor on every kept record.
        assert_eq!(ext_whole.kept_pixels + ext_whole.dropped_pixels, total_loss);
        assert_eq!(ext_whole, ext_split, "tile split changed patch partition on case {case}");
        let mut seen = std::collections::BTreeSet::new();
        for rec in &ext_whole.records {
            assert!(rec.pixel_count >= LCMS_MIN_PATCH_PIXELS as u64);
            assert_eq!(rec.pixels.len() as u64, rec.pixel_count);
            for &p in &rec.pixels {
                assert!(seen.insert(p), "duplicate pixel across kept patches");
            }
        }
    }
}
