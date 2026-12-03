//! Std-only gzip (RFC 1952) over DEFLATE (RFC 1951) and a tar reader, for `.crate` archives (BD-014: a rider crate is
//! identified by the root `LICENSE` bytes inside its archive). The decoder follows the canonical-Huffman scheme of
//! zlib's `puff`: stored, fixed and dynamic blocks; the gzip trailer's CRC-32 and size are verified. Tar entries are
//! read from ustar headers, with GNU `L` long names and PAX `path` records.

/// Decompressed output larger than this refuses (a `.crate` is a source package, not a data set).
pub const MAX_OUTPUT: usize = 256 << 20;

const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEXT: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DEXT: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
/// The order code-length code lengths arrive in (RFC 1951 §3.2.7).
const CLORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    buf: u64,
    n: u32,
}

impl Bits<'_> {
    #[inline]
    fn refill(&mut self) {
        while self.n <= 56 && self.pos < self.data.len() {
            self.buf |= u64::from(self.data[self.pos]) << self.n;
            self.pos += 1;
            self.n += 8;
        }
    }

    #[inline]
    fn bits(&mut self, need: u32) -> Result<u32, String> {
        if need == 0 {
            return Ok(0);
        }
        if self.n < need {
            self.refill();
            if self.n < need {
                return Err("deflate stream ends early".to_owned());
            }
        }
        let v = if need == 32 {
            self.buf as u32
        } else {
            (self.buf & ((1u64 << need) - 1)) as u32
        };
        self.buf >>= need;
        self.n -= need;
        Ok(v)
    }

    /// Drop the leftover bits of the current byte and rewind any prefetched whole bytes so `self.pos`
    /// points at the next unread byte boundary.
    fn align(&mut self) {
        let drop = self.n & 7;
        self.buf >>= drop;
        self.n -= drop;
        let back = (self.n / 8) as usize;
        self.pos -= back;
        self.buf = 0;
        self.n = 0;
    }
}

const FAST_BITS: u32 = 9;
const FAST_MASK: u64 = (1u64 << FAST_BITS) - 1;

/// A canonical Huffman code with a 9-bit fast lookup table (`(len << 16) | sym`, 0 when absent)
/// and canonical fallback for codes of length 10..=15.
struct Huffman {
    fast: [u32; 1 << FAST_BITS],
    count: [u16; 16],
    symbol: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Result<Huffman, String> {
        let mut count = [0u16; 16];
        for &l in lengths {
            count[usize::from(l)] += 1;
        }
        // An over-subscribed code is invalid; an incomplete one is allowed (single-code distance trees).
        let mut left: i32 = 1;
        for &c in &count[1..] {
            left = (left << 1) - i32::from(c);
            if left < 0 {
                return Err("over-subscribed Huffman code".to_owned());
            }
        }
        let mut offs = [0u16; 16];
        for len in 1..15 {
            offs[len + 1] = offs[len] + count[len];
        }
        let mut symbol = vec![0u16; lengths.len()];
        for (s, &l) in lengths.iter().enumerate() {
            if l != 0 {
                symbol[usize::from(offs[usize::from(l)])] = s as u16;
                offs[usize::from(l)] += 1;
            }
        }
        count[0] = 0;
        let mut fast = [0u32; 1 << FAST_BITS];
        let mut code: u32 = 0;
        let mut idx: usize = 0;
        for (len, &c) in count
            .iter()
            .enumerate()
            .take(FAST_BITS as usize + 1)
            .skip(1)
        {
            let cnt = usize::from(c);
            let step = 1usize << len;
            for _ in 0..cnt {
                let sym = u32::from(symbol[idx]);
                idx += 1;
                let rev = (code.reverse_bits() >> (32 - len)) as usize;
                let entry = ((len as u32) << 16) | sym;
                let mut slot = rev;
                while slot < fast.len() {
                    fast[slot] = entry;
                    slot += step;
                }
                code += 1;
            }
            code <<= 1;
        }
        Ok(Huffman {
            fast,
            count,
            symbol,
        })
    }

    #[inline]
    fn decode(&self, b: &mut Bits<'_>) -> Result<u16, String> {
        if b.n < FAST_BITS {
            b.refill();
        }
        let entry = self.fast[(b.buf & FAST_MASK) as usize];
        let flen = entry >> 16;
        if flen != 0 && b.n >= flen {
            b.buf >>= flen;
            b.n -= flen;
            return Ok((entry & 0xffff) as u16);
        }
        self.decode_slow(b)
    }

    #[cold]
    fn decode_slow(&self, b: &mut Bits<'_>) -> Result<u16, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= b.bits(1)? as i32;
            let count = i32::from(self.count[len]);
            if code - count < first {
                return self
                    .symbol
                    .get((index + (code - first)) as usize)
                    .copied()
                    .ok_or_else(|| "Huffman symbol out of range".to_owned());
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err("invalid Huffman code".to_owned())
    }
}

fn codes(b: &mut Bits<'_>, out: &mut Vec<u8>, lit: &Huffman, dist: &Huffman) -> Result<(), String> {
    loop {
        let sym = lit.decode(b)?;
        if sym < 256 {
            out.push(sym as u8);
        } else if sym == 256 {
            return Ok(());
        } else {
            let i = usize::from(sym - 257);
            if i >= LBASE.len() {
                return Err(format!("invalid length symbol {sym}"));
            }
            let len = usize::from(LBASE[i]) + b.bits(u32::from(LEXT[i]))? as usize;
            let d = usize::from(dist.decode(b)?);
            if d >= DBASE.len() {
                return Err(format!("invalid distance symbol {d}"));
            }
            let back = usize::from(DBASE[d]) + b.bits(u32::from(DEXT[d]))? as usize;
            if back > out.len() {
                return Err("distance reaches before the output start".to_owned());
            }
            if out.len() + len > MAX_OUTPUT {
                return Err(format!("output exceeds {MAX_OUTPUT} bytes"));
            }
            let start = out.len() - back;
            if back >= len {
                out.extend_from_within(start..start + len);
            } else {
                out.reserve(len);
                for k in 0..len {
                    let byte = out[start + k];
                    out.push(byte);
                }
            }
        }
        if out.len() > MAX_OUTPUT {
            return Err(format!("output exceeds {MAX_OUTPUT} bytes"));
        }
    }
}

/// Decode a raw DEFLATE stream; returns the output and the number of input bytes consumed.
pub fn inflate(data: &[u8]) -> Result<(Vec<u8>, usize), String> {
    inflate_with_capacity(data, 0)
}

fn inflate_with_capacity(data: &[u8], cap: usize) -> Result<(Vec<u8>, usize), String> {
    let mut b = Bits {
        data,
        pos: 0,
        buf: 0,
        n: 0,
    };
    let mut out = Vec::with_capacity(cap);
    loop {
        let last = b.bits(1)? == 1;
        match b.bits(2)? {
            0 => {
                b.align();
                let hdr = data
                    .get(b.pos..b.pos + 4)
                    .ok_or("stored block header ends early")?;
                let len = usize::from(u16::from_le_bytes([hdr[0], hdr[1]]));
                let nlen = u16::from_le_bytes([hdr[2], hdr[3]]);
                if nlen != !(len as u16) {
                    return Err("stored block length check fails".to_owned());
                }
                b.pos += 4;
                let body = data
                    .get(b.pos..b.pos + len)
                    .ok_or("stored block ends early")?;
                out.extend_from_slice(body);
                b.pos += len;
            }
            1 => {
                let mut l = [0u8; 288];
                l[..144].fill(8);
                l[144..256].fill(9);
                l[256..280].fill(7);
                l[280..].fill(8);
                codes(
                    &mut b,
                    &mut out,
                    &Huffman::new(&l)?,
                    &Huffman::new(&[5u8; 30])?,
                )?;
            }
            2 => {
                let nlen = b.bits(5)? as usize + 257;
                let ndist = b.bits(5)? as usize + 1;
                let ncode = b.bits(4)? as usize + 4;
                if nlen > 286 || ndist > 30 {
                    return Err("too many length or distance codes".to_owned());
                }
                let mut cl = [0u8; 19];
                for &i in &CLORDER[..ncode] {
                    cl[i] = b.bits(3)? as u8;
                }
                let clh = Huffman::new(&cl)?;
                let mut lengths = vec![0u8; nlen + ndist];
                let mut i = 0;
                while i < nlen + ndist {
                    let sym = clh.decode(&mut b)?;
                    let (value, repeat) = match sym {
                        0..=15 => (sym as u8, 1),
                        16 => {
                            let prev = *lengths
                                .get(i.wrapping_sub(1))
                                .filter(|_| i > 0)
                                .ok_or("repeat with no previous length")?;
                            (prev, 3 + b.bits(2)? as usize)
                        }
                        17 => (0, 3 + b.bits(3)? as usize),
                        _ => (0, 11 + b.bits(7)? as usize),
                    };
                    if i + repeat > nlen + ndist {
                        return Err("code lengths overrun".to_owned());
                    }
                    lengths[i..i + repeat].fill(value);
                    i += repeat;
                }
                if lengths[256] == 0 {
                    return Err("no end-of-block code".to_owned());
                }
                let lit = Huffman::new(&lengths[..nlen])?;
                let dist = Huffman::new(&lengths[nlen..])?;
                codes(&mut b, &mut out, &lit, &dist)?;
            }
            _ => return Err("invalid block type 3".to_owned()),
        }
        if last {
            b.align();
            return Ok((out, b.pos));
        }
    }
}

const CRC32_TABLE: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut c = i as u32;
        let mut j = 0;
        while j < 8 {
            c = if c & 1 == 1 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
            j += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
};

/// CRC-32 (IEEE 802.3, reflected, as gzip uses it).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in data {
        crc = (crc >> 8) ^ CRC32_TABLE[((crc ^ u32::from(byte)) & 0xff) as usize];
    }
    !crc
}

/// Decompress one gzip member, verifying its CRC-32 and size.
pub fn gunzip(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 18 || data[0] != 0x1f || data[1] != 0x8b {
        return Err("not a gzip stream".to_owned());
    }
    if data[2] != 8 {
        return Err(format!(
            "gzip compression method {} is not deflate",
            data[2]
        ));
    }
    let flg = data[3];
    let mut pos = 10;
    if flg & 4 != 0 {
        let x = data.get(pos..pos + 2).ok_or("gzip FEXTRA ends early")?;
        pos += 2 + usize::from(u16::from_le_bytes([x[0], x[1]]));
    }
    for bit in [8u8, 16] {
        if flg & bit != 0 {
            let end = data
                .get(pos..)
                .and_then(|r| r.iter().position(|b| *b == 0))
                .ok_or("gzip header string unterminated")?;
            pos += end + 1;
        }
    }
    if flg & 2 != 0 {
        pos += 2;
    }
    let body = data.get(pos..).ok_or("gzip header ends early")?;
    let cap = if data.len() >= pos + 8 {
        let sz = u32::from_le_bytes([
            data[data.len() - 4],
            data[data.len() - 3],
            data[data.len() - 2],
            data[data.len() - 1],
        ]) as usize;
        sz.min(8 << 20)
    } else {
        0
    };
    let (out, used) = inflate_with_capacity(body, cap)?;
    let t = body.get(used..used + 8).ok_or("gzip trailer missing")?;
    let crc = u32::from_le_bytes([t[0], t[1], t[2], t[3]]);
    let size = u32::from_le_bytes([t[4], t[5], t[6], t[7]]);
    if crc != crc32(&out) {
        return Err("gzip CRC-32 mismatch".to_owned());
    }
    if size != out.len() as u32 {
        return Err("gzip size mismatch".to_owned());
    }
    Ok(out)
}

fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|c| *c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

fn tar_size(field: &[u8]) -> Result<usize, String> {
    if field.first().is_some_and(|b| b & 0x80 != 0) {
        // GNU base-256.
        let mut v: u64 = u64::from(field[0] & 0x7f);
        for &b in &field[1..] {
            v = v
                .checked_mul(256)
                .and_then(|v| v.checked_add(u64::from(b)))
                .ok_or("tar size overflows")?;
        }
        return usize::try_from(v).map_err(|_| "tar size overflows".to_owned());
    }
    let s = cstr(field);
    let s = s.trim_matches(|c: char| c == ' ' || c == '\0');
    if s.is_empty() {
        return Ok(0);
    }
    usize::from_str_radix(s, 8).map_err(|_| format!("tar size `{s}` is not octal"))
}

/// Visit each regular file of a tar archive in order without copying unselected member bodies.
pub fn tar_visit<'a>(
    data: &'a [u8],
    mut visit: impl FnMut(String, &'a [u8]) -> Result<(), String>,
) -> Result<(), String> {
    let mut pos = 0;
    let mut long: Option<String> = None;
    while pos + 512 <= data.len() {
        let h = &data[pos..pos + 512];
        if h.iter().all(|b| *b == 0) {
            break;
        }
        let size = tar_size(&h[124..136])?;
        let start = pos + 512;
        let body = data
            .get(start..start + size)
            .ok_or("tar entry ends early")?;
        let name = cstr(&h[0..100]);
        // POSIX ustar keeps a path prefix at 345; GNU headers (magic "ustar  ") use those bytes for other fields.
        let prefix = if &h[257..263] == b"ustar\0" {
            cstr(&h[345..500])
        } else {
            String::new()
        };
        match h[156] {
            b'L' => long = Some(cstr(body)),
            b'x' => {
                for rec in String::from_utf8_lossy(body).split('\n') {
                    if let Some((_, kv)) = rec.split_once(' ')
                        && let Some(path) = kv.strip_prefix("path=")
                    {
                        long = Some(path.to_owned());
                    }
                }
            }
            b'0' | 0 => {
                let path = long.take().unwrap_or_else(|| {
                    if prefix.is_empty() {
                        name
                    } else {
                        format!("{prefix}/{name}")
                    }
                });
                visit(path, body)?;
            }
            _ => {
                long = None;
            }
        }
        pos = start + size.div_ceil(512) * 512;
    }
    Ok(())
}

/// The regular files of a tar archive: (path, bytes), in archive order.
pub fn tar_files(data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    tar_visit(data, |path, body| {
        out.push((path, body.to_vec()));
        Ok(())
    })?;
    Ok(out)
}

#[cfg(test)]
mod tests;
