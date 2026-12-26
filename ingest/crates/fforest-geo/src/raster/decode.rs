//! Owned std-only TIFF strip/tile decoders and horizontal predictors (`BD-134`, ADR-LB-06):
//! - Compression 1 (None)
//! - Compression 5 (TIFF 6.0 MSB-first LZW with early code-width bump)
//! - Compression 8 / 32946 (zlib RFC 1950 + RFC 1951 inflate: stored, fixed, dynamic Huffman + Adler-32)
//! - Compression 32773 (PackBits)
//! - Predictor 1 (None), Predictor 2 (integer horizontal differencing), Predictor 3 (IEEE float byte-plane)

use fforest_core::refusal::{REF_158, Refusal};

use super::{ByteOrder, SampleKind};

fn ref_158(locator: &str) -> Refusal {
    Refusal::at(REF_158, locator).expect("registered REF_158")
}

/// Decompress one TIFF strip or tile according to `compression` into `expected_len` bytes.
pub(crate) fn decompress(
    compression: u16,
    input: &[u8],
    expected_len: usize,
) -> Result<Vec<u8>, Refusal> {
    let out = match compression {
        1 => {
            if input.len() < expected_len {
                return Err(ref_158("geo.raster.decode.none_truncated"));
            }
            input[..expected_len].to_vec()
        }
        5 => decode_lzw(input, expected_len)?,
        8 | 32946 => decode_zlib(input, expected_len)?,
        32773 => decode_packbits(input, expected_len)?,
        _ => return Err(ref_158("geo.raster.decode.unsupported_compression")),
    };
    if out.len() < expected_len {
        return Err(ref_158("geo.raster.decode.short_output"));
    }
    Ok(out)
}

/// Undo TIFF Predictor 1 (none), 2 (integer horizontal differencing), or 3 (IEEE float byte-plane)
/// in place on `buf`, which contains `rows` rows of `cols` pixels × `samples` chunky samples.
pub(crate) fn undo_predictor(
    predictor: u16,
    kind: SampleKind,
    byte_order: ByteOrder,
    cols: usize,
    rows: usize,
    samples: usize,
    buf: &mut [u8],
) -> Result<(), Refusal> {
    match predictor {
        1 => Ok(()),
        2 => undo_predictor2(kind, byte_order, cols, rows, samples, buf),
        3 => undo_predictor3(kind, byte_order, cols, rows, samples, buf),
        _ => Err(ref_158("geo.raster.predictor.unsupported")),
    }
}

// ----------------------------------------------------------------------------- PackBits (32773)

pub(crate) fn decode_packbits(input: &[u8], expected_len: usize) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::with_capacity(expected_len);
    let mut i = 0usize;
    while i < input.len() && out.len() < expected_len {
        let ctrl = input[i] as i8;
        i += 1;
        if ctrl >= 0 {
            let count = (ctrl as usize) + 1;
            let end = i
                .checked_add(count)
                .ok_or_else(|| ref_158("geo.raster.packbits.literal_overflow"))?;
            if end > input.len() {
                return Err(ref_158("geo.raster.packbits.literal_truncated"));
            }
            out.extend_from_slice(&input[i..end]);
            i = end;
        } else if ctrl != -128 {
            let count = (1_isize - isize::from(ctrl)) as usize;
            if i >= input.len() {
                return Err(ref_158("geo.raster.packbits.run_truncated"));
            }
            let val = input[i];
            i += 1;
            out.resize(out.len() + count, val);
        }
        // ctrl == -128 (0x80) is an explicit no-op in TIFF PackBits.
    }
    if out.len() < expected_len {
        return Err(ref_158("geo.raster.packbits.short_output"));
    }
    Ok(out)
}

// ----------------------------------------------------------------------------- TIFF 6.0 LZW (5)

struct BitReaderMsb<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_buf: u64,
    bits_in_buf: u32,
}

impl<'a> BitReaderMsb<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_pos: 0,
            bit_buf: 0,
            bits_in_buf: 0,
        }
    }

    fn read_bits(&mut self, width: u32) -> Option<u16> {
        while self.bits_in_buf < width {
            if self.byte_pos >= self.data.len() {
                return None;
            }
            self.bit_buf = (self.bit_buf << 8) | u64::from(self.data[self.byte_pos]);
            self.byte_pos += 1;
            self.bits_in_buf += 8;
        }
        self.bits_in_buf -= width;
        let mask = (1u64 << width) - 1;
        Some(((self.bit_buf >> self.bits_in_buf) & mask) as u16)
    }
}

pub(crate) fn decode_lzw(input: &[u8], expected_len: usize) -> Result<Vec<u8>, Refusal> {
    const CLEAR: u16 = 256;
    const EOI: u16 = 257;
    const FIRST_ENTRY: usize = 258;
    const MAX_TABLE: usize = 4096;

    // Prefix-chain table: each entry stores (prefix_code_or_none, suffix_byte, first_byte).
    let mut prefix = vec![u16::MAX; MAX_TABLE];
    let mut suffix = vec![0u8; MAX_TABLE];
    let mut first_byte = vec![0u8; MAX_TABLE];
    for c in 0u16..256 {
        let idx = usize::from(c);
        suffix[idx] = c as u8;
        first_byte[idx] = c as u8;
    }

    let mut reader = BitReaderMsb::new(input);
    let mut out = Vec::with_capacity(expected_len);
    let mut stack = Vec::with_capacity(MAX_TABLE);

    let mut code_width = 9u32;
    let mut next_code = FIRST_ENTRY;
    let mut prev_code: Option<u16> = None;

    while let Some(code) = reader.read_bits(code_width) {
        if code == EOI {
            break;
        }
        if code == CLEAR {
            code_width = 9;
            next_code = FIRST_ENTRY;
            prev_code = None;
            continue;
        }

        let code_idx = usize::from(code);
        if code_idx > next_code || code_idx >= MAX_TABLE {
            return Err(ref_158("geo.raster.lzw.invalid_code"));
        }

        let Some(prev) = prev_code else {
            if code >= 256 {
                return Err(ref_158("geo.raster.lzw.first_code_not_literal"));
            }
            out.push(code as u8);
            prev_code = Some(code);
            continue;
        };

        let prev_idx = usize::from(prev);
        let entry_first = if code_idx == next_code {
            // KwKwK case: entry = string(prev) + first_byte(prev).
            first_byte[prev_idx]
        } else {
            first_byte[code_idx]
        };

        // Add new table entry (prev + entry_first) when space remains.
        if next_code >= MAX_TABLE {
            return Err(ref_158("geo.raster.lzw.table_overflow"));
        }
        prefix[next_code] = prev;
        suffix[next_code] = entry_first;
        first_byte[next_code] = first_byte[prev_idx];
        next_code += 1;

        // Emit decoded sequence for `code` (now guaranteed < next_code).
        stack.clear();
        let mut cur = code;
        let mut steps = 0usize;
        loop {
            let idx = usize::from(cur);
            stack.push(suffix[idx]);
            if prefix[idx] == u16::MAX {
                break;
            }
            cur = prefix[idx];
            steps += 1;
            if steps > MAX_TABLE {
                return Err(ref_158("geo.raster.lzw.cycle"));
            }
        }
        for &b in stack.iter().rev() {
            out.push(b);
            if out.len() > expected_len.saturating_add(65_536) {
                return Err(ref_158("geo.raster.lzw.output_overflow"));
            }
        }

        // TIFF 6.0 early code-width increase (one code earlier than GIF).
        match next_code {
            511 => code_width = 10,
            1023 => code_width = 11,
            2047 => code_width = 12,
            _ => {}
        }

        prev_code = Some(code);
    }

    if out.len() < expected_len {
        return Err(ref_158("geo.raster.lzw.short_output"));
    }
    Ok(out)
}

// ----------------------------------------------------------------------------- DEFLATE / zlib (8, 32946)

struct BitReaderLsb<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_buf: u64,
    bits_in_buf: u32,
}

impl<'a> BitReaderLsb<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_pos: 0,
            bit_buf: 0,
            bits_in_buf: 0,
        }
    }

    fn ensure_bits(&mut self, n: u32) -> Result<(), Refusal> {
        while self.bits_in_buf < n {
            if self.byte_pos >= self.data.len() {
                return Err(ref_158("geo.raster.deflate.unexpected_eof"));
            }
            self.bit_buf |= u64::from(self.data[self.byte_pos]) << self.bits_in_buf;
            self.byte_pos += 1;
            self.bits_in_buf += 8;
        }
        Ok(())
    }

    fn read_bits(&mut self, n: u32) -> Result<u32, Refusal> {
        if n == 0 {
            return Ok(0);
        }
        self.ensure_bits(n)?;
        let mask = (1u64 << n) - 1;
        let val = (self.bit_buf & mask) as u32;
        self.bit_buf >>= n;
        self.bits_in_buf -= n;
        Ok(val)
    }

    fn align_to_byte(&mut self) {
        let drop = self.bits_in_buf % 8;
        self.bit_buf >>= drop;
        self.bits_in_buf -= drop;
    }

    fn read_aligned_byte(&mut self) -> Result<u8, Refusal> {
        if self.bits_in_buf >= 8 {
            let b = (self.bit_buf & 0xFF) as u8;
            self.bit_buf >>= 8;
            self.bits_in_buf -= 8;
            Ok(b)
        } else {
            if self.byte_pos >= self.data.len() {
                return Err(ref_158("geo.raster.deflate.unexpected_eof"));
            }
            let b = self.data[self.byte_pos];
            self.byte_pos += 1;
            Ok(b)
        }
    }

    fn remaining_aligned_bytes(&self) -> usize {
        (self.bits_in_buf as usize / 8) + self.data.len().saturating_sub(self.byte_pos)
    }
}

struct HuffmanTable {
    counts: [u16; 16],
    symbols: Vec<u16>,
    max_bits: usize,
}

impl HuffmanTable {
    fn build(lengths: &[u8]) -> Result<Self, Refusal> {
        let mut counts = [0u16; 16];
        let mut max_bits = 0usize;
        for &len in lengths {
            let l = usize::from(len);
            if l > 15 {
                return Err(ref_158("geo.raster.deflate.huffman_len_gt_15"));
            }
            if l > 0 {
                counts[l] = counts[l]
                    .checked_add(1)
                    .ok_or_else(|| ref_158("geo.raster.deflate.huffman_count_overflow"))?;
                if l > max_bits {
                    max_bits = l;
                }
            }
        }
        if max_bits == 0 {
            return Ok(Self {
                counts,
                symbols: Vec::new(),
                max_bits: 0,
            });
        }
        // Check oversubscription: canonical Huffman tree cannot exceed 2^len codes.
        let mut left = 1i32;
        for &c in &counts[1..=max_bits] {
            left = (left << 1) - i32::from(c);
            if left < 0 {
                return Err(ref_158("geo.raster.deflate.huffman_oversubscribed"));
            }
        }
        // Incomplete trees are forbidden except the trivial single-symbol 1-bit case in dist tables.
        if left > 0 && !(max_bits == 1 && counts[1] == 1) {
            return Err(ref_158("geo.raster.deflate.huffman_incomplete"));
        }

        let mut offsets = [0usize; 16];
        let mut total = 0usize;
        for bits in 1..=max_bits {
            offsets[bits] = total;
            total += usize::from(counts[bits]);
        }
        let mut symbols = vec![0u16; total];
        for (sym, &len) in lengths.iter().enumerate() {
            let l = usize::from(len);
            if l > 0 {
                symbols[offsets[l]] = sym as u16;
                offsets[l] += 1;
            }
        }
        Ok(Self {
            counts,
            symbols,
            max_bits,
        })
    }

    fn decode(&self, reader: &mut BitReaderLsb<'_>) -> Result<u16, Refusal> {
        if self.max_bits == 0 {
            return Err(ref_158("geo.raster.deflate.empty_huffman_table"));
        }
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0usize;
        for bits in 1..=self.max_bits {
            let bit = reader.read_bits(1)? as i32;
            code |= bit;
            let count = i32::from(self.counts[bits]);
            if code - count < first {
                let pos = index + (code - first) as usize;
                return Ok(self.symbols[pos]);
            }
            index += count as usize;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err(ref_158("geo.raster.deflate.invalid_huffman_code"))
    }
}

pub(crate) fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + u32::from(b)) % MOD;
        s2 = (s2 + s1) % MOD;
    }
    (s2 << 16) | s1
}

pub(crate) fn decode_zlib(input: &[u8], expected_len: usize) -> Result<Vec<u8>, Refusal> {
    if input.len() < 6 {
        return Err(ref_158("geo.raster.deflate.zlib_too_short"));
    }
    let cmf = input[0];
    let flg = input[1];
    if (cmf & 0x0F) != 8 {
        return Err(ref_158("geo.raster.deflate.zlib_not_deflate"));
    }
    if (cmf >> 4) > 7 {
        return Err(ref_158("geo.raster.deflate.zlib_bad_window"));
    }
    if ((u16::from(cmf) << 8) | u16::from(flg)) % 31 != 0 {
        return Err(ref_158("geo.raster.deflate.zlib_header_check"));
    }
    if (flg & 0x20) != 0 {
        return Err(ref_158("geo.raster.deflate.zlib_preset_dict_unsupported"));
    }

    let mut reader = BitReaderLsb::new(&input[2..]);
    let mut out = Vec::with_capacity(expected_len);

    let len_base: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    let len_extra: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    let dist_base: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    let dist_extra: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    let cl_order: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];

    loop {
        let bfinal = reader.read_bits(1)?;
        let btype = reader.read_bits(2)?;
        match btype {
            0 => {
                // Stored uncompressed block.
                reader.align_to_byte();
                let lo = reader.read_aligned_byte()?;
                let hi = reader.read_aligned_byte()?;
                let nlo = reader.read_aligned_byte()?;
                let nhi = reader.read_aligned_byte()?;
                let len = u16::from_le_bytes([lo, hi]);
                let nlen = u16::from_le_bytes([nlo, nhi]);
                if len != !nlen {
                    return Err(ref_158("geo.raster.deflate.stored_nlen_mismatch"));
                }
                let count = usize::from(len);
                if out.len().saturating_add(count) > expected_len.saturating_add(65_536) {
                    return Err(ref_158("geo.raster.deflate.stored_overflow"));
                }
                for _ in 0..count {
                    out.push(reader.read_aligned_byte()?);
                }
            }
            1 | 2 => {
                let (lit_table, dist_table) = if btype == 1 {
                    let mut lit_lens = [0u8; 288];
                    for slot in &mut lit_lens[0..=143] {
                        *slot = 8;
                    }
                    for slot in &mut lit_lens[144..=255] {
                        *slot = 9;
                    }
                    for slot in &mut lit_lens[256..=279] {
                        *slot = 7;
                    }
                    for slot in &mut lit_lens[280..=287] {
                        *slot = 8;
                    }
                    let dist_lens = [5u8; 32];
                    (
                        HuffmanTable::build(&lit_lens)?,
                        HuffmanTable::build(&dist_lens)?,
                    )
                } else {
                    let hlit = (reader.read_bits(5)? as usize) + 257;
                    let hdist = (reader.read_bits(5)? as usize) + 1;
                    let hclen = (reader.read_bits(4)? as usize) + 4;
                    if hlit > 286 || hdist > 32 {
                        return Err(ref_158("geo.raster.deflate.dynamic_header_range"));
                    }
                    let mut cl_lens = [0u8; 19];
                    for &sym in cl_order.iter().take(hclen) {
                        cl_lens[sym] = reader.read_bits(3)? as u8;
                    }
                    let cl_table = HuffmanTable::build(&cl_lens)?;
                    let total_codes = hlit + hdist;
                    let mut lengths = Vec::with_capacity(total_codes);
                    while lengths.len() < total_codes {
                        let sym = cl_table.decode(&mut reader)?;
                        match sym {
                            0..=15 => lengths.push(sym as u8),
                            16 => {
                                let prev = *lengths.last().ok_or_else(|| {
                                    ref_158("geo.raster.deflate.repeat_without_prev")
                                })?;
                                let rep = (reader.read_bits(2)? as usize) + 3;
                                if lengths.len() + rep > total_codes {
                                    return Err(ref_158("geo.raster.deflate.repeat_overflow"));
                                }
                                lengths.resize(lengths.len() + rep, prev);
                            }
                            17 => {
                                let rep = (reader.read_bits(3)? as usize) + 3;
                                if lengths.len() + rep > total_codes {
                                    return Err(ref_158("geo.raster.deflate.zero_repeat_overflow"));
                                }
                                lengths.resize(lengths.len() + rep, 0);
                            }
                            18 => {
                                let rep = (reader.read_bits(7)? as usize) + 11;
                                if lengths.len() + rep > total_codes {
                                    return Err(ref_158("geo.raster.deflate.zero_repeat_overflow"));
                                }
                                lengths.resize(lengths.len() + rep, 0);
                            }
                            _ => return Err(ref_158("geo.raster.deflate.bad_cl_sym")),
                        }
                    }
                    if lengths[256] == 0 {
                        return Err(ref_158("geo.raster.deflate.missing_eob_symbol"));
                    }
                    (
                        HuffmanTable::build(&lengths[..hlit])?,
                        HuffmanTable::build(&lengths[hlit..])?,
                    )
                };

                loop {
                    let sym = lit_table.decode(&mut reader)?;
                    if sym < 256 {
                        out.push(sym as u8);
                        if out.len() > expected_len.saturating_add(65_536) {
                            return Err(ref_158("geo.raster.deflate.output_overflow"));
                        }
                    } else if sym == 256 {
                        break;
                    } else if sym <= 285 {
                        let l_idx = usize::from(sym - 257);
                        let length = usize::from(len_base[l_idx])
                            + (reader.read_bits(len_extra[l_idx])? as usize);
                        let d_sym = dist_table.decode(&mut reader)?;
                        if d_sym >= 30 {
                            return Err(ref_158("geo.raster.deflate.invalid_dist_symbol"));
                        }
                        let d_idx = usize::from(d_sym);
                        let dist = usize::from(dist_base[d_idx])
                            + (reader.read_bits(dist_extra[d_idx])? as usize);
                        if dist == 0 || dist > out.len() {
                            return Err(ref_158("geo.raster.deflate.dist_before_start"));
                        }
                        if out.len().saturating_add(length) > expected_len.saturating_add(65_536) {
                            return Err(ref_158("geo.raster.deflate.lz77_overflow"));
                        }
                        for _ in 0..length {
                            let b = out[out.len() - dist];
                            out.push(b);
                        }
                    } else {
                        return Err(ref_158("geo.raster.deflate.invalid_lit_symbol"));
                    }
                }
            }
            _ => return Err(ref_158("geo.raster.deflate.reserved_block_type")),
        }

        if bfinal == 1 {
            break;
        }
    }

    reader.align_to_byte();
    if reader.remaining_aligned_bytes() != 4 {
        return Err(ref_158("geo.raster.deflate.trailing_or_short_adler"));
    }
    let a0 = reader.read_aligned_byte()?;
    let a1 = reader.read_aligned_byte()?;
    let a2 = reader.read_aligned_byte()?;
    let a3 = reader.read_aligned_byte()?;
    let expected_adler = u32::from_be_bytes([a0, a1, a2, a3]);
    let actual_adler = adler32(&out);
    if actual_adler != expected_adler {
        return Err(ref_158("geo.raster.deflate.adler32_mismatch"));
    }
    if out.len() < expected_len {
        return Err(ref_158("geo.raster.deflate.short_output"));
    }
    Ok(out)
}

// ----------------------------------------------------------------------------- Predictors 2 & 3

fn undo_predictor2(
    kind: SampleKind,
    byte_order: ByteOrder,
    cols: usize,
    rows: usize,
    samples: usize,
    buf: &mut [u8],
) -> Result<(), Refusal> {
    if matches!(kind, SampleKind::F32 | SampleKind::F64) {
        return Err(ref_158("geo.raster.predictor2.float_unsupported"));
    }
    let bps = kind.byte_width();
    let row_bytes = cols
        .checked_mul(samples)
        .and_then(|v| v.checked_mul(bps))
        .ok_or_else(|| ref_158("geo.raster.predictor2.row_overflow"))?;
    let needed = row_bytes
        .checked_mul(rows)
        .ok_or_else(|| ref_158("geo.raster.predictor2.buf_overflow"))?;
    if buf.len() < needed {
        return Err(ref_158("geo.raster.predictor2.short_buf"));
    }

    for r in 0..rows {
        let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
        match bps {
            1 => {
                for i in samples..row_bytes {
                    row[i] = row[i].wrapping_add(row[i - samples]);
                }
            }
            2 => {
                let stride = samples * 2;
                for c in 1..cols {
                    for s in 0..samples {
                        let cur = c * stride + s * 2;
                        let prev = cur - stride;
                        let p = byte_order.read_u16(&row[prev..prev + 2]);
                        let d = byte_order.read_u16(&row[cur..cur + 2]);
                        byte_order.write_u16(p.wrapping_add(d), &mut row[cur..cur + 2]);
                    }
                }
            }
            4 => {
                let stride = samples * 4;
                for c in 1..cols {
                    for s in 0..samples {
                        let cur = c * stride + s * 4;
                        let prev = cur - stride;
                        let p = byte_order.read_u32(&row[prev..prev + 4]);
                        let d = byte_order.read_u32(&row[cur..cur + 4]);
                        byte_order.write_u32(p.wrapping_add(d), &mut row[cur..cur + 4]);
                    }
                }
            }
            8 => {
                let stride = samples * 8;
                for c in 1..cols {
                    for s in 0..samples {
                        let cur = c * stride + s * 8;
                        let prev = cur - stride;
                        let p = byte_order.read_u64(&row[prev..prev + 8]);
                        let d = byte_order.read_u64(&row[cur..cur + 8]);
                        byte_order.write_u64(p.wrapping_add(d), &mut row[cur..cur + 8]);
                    }
                }
            }
            _ => return Err(ref_158("geo.raster.predictor2.unsupported_width")),
        }
    }
    Ok(())
}

fn undo_predictor3(
    kind: SampleKind,
    byte_order: ByteOrder,
    cols: usize,
    rows: usize,
    samples: usize,
    buf: &mut [u8],
) -> Result<(), Refusal> {
    if !matches!(kind, SampleKind::F32 | SampleKind::F64) {
        return Err(ref_158("geo.raster.predictor3.non_float_unsupported"));
    }
    let bps = kind.byte_width();
    let row_samples = cols
        .checked_mul(samples)
        .ok_or_else(|| ref_158("geo.raster.predictor3.row_samples_overflow"))?;
    let row_bytes = row_samples
        .checked_mul(bps)
        .ok_or_else(|| ref_158("geo.raster.predictor3.row_bytes_overflow"))?;
    let needed = row_bytes
        .checked_mul(rows)
        .ok_or_else(|| ref_158("geo.raster.predictor3.buf_overflow"))?;
    if buf.len() < needed {
        return Err(ref_158("geo.raster.predictor3.short_buf"));
    }

    let mut scratch = vec![0u8; row_bytes];
    for r in 0..rows {
        let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
        // Step 1: accumulate byte-wise differences across the byte-shuffled row with stride `samples`.
        for i in samples..row_bytes {
            row[i] = row[i].wrapping_add(row[i - samples]);
        }
        // Step 2: un-shuffle MSB-first byte planes back into file byte order per IEEE float sample.
        // Plane 0 holds the most-significant byte of every sample in the row (TIFF Tech Note 3).
        for k in 0..row_samples {
            let dst = k * bps;
            for b in 0..bps {
                let plane_byte = row[b * row_samples + k];
                let out_idx = match byte_order {
                    ByteOrder::Big => dst + b,
                    ByteOrder::Little => dst + (bps - 1 - b),
                };
                scratch[out_idx] = plane_byte;
            }
        }
        row.copy_from_slice(&scratch);
    }
    Ok(())
}
