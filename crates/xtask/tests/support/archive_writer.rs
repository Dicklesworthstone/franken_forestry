//! Test-only archive writers for the BD-015 fixtures: ustar (with PAX `path` records), gzip, and zip (stored or
//! deflate). They share no code with the readers under test (`xtask::inflate`, `xtask::licences`): own CRC-32, and a
//! fixed-Huffman, literal-only DEFLATE encoder, so a reader bug cannot cancel a writer bug. Included by
//! `xtask::licences::tests` and `crates/xtask/tests/check_licences_e2e.rs` through `#[path]`.

#![allow(dead_code)]

/// CRC-32 (IEEE, reflected), bit by bit.
pub fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for b in data {
        c ^= u32::from(*b);
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xEDB8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

#[derive(Default)]
struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    /// `count` bits of `value`, least significant first (DEFLATE's bit order for header fields).
    fn put(&mut self, value: u32, count: u32) {
        for i in 0..count {
            self.acc |= ((value >> i) & 1) << self.n;
            self.n += 1;
            if self.n == 8 {
                self.out.push(self.acc as u8);
                self.acc = 0;
                self.n = 0;
            }
        }
    }

    /// A Huffman code, most significant bit first.
    fn code(&mut self, code: u32, len: u32) {
        for i in (0..len).rev() {
            self.put((code >> i) & 1, 1);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.out.push(self.acc as u8);
        }
        self.out
    }
}

/// One final fixed-Huffman block (BTYPE 01) of literals only (RFC 1951 §3.2.6).
pub fn deflate_fixed(data: &[u8]) -> Vec<u8> {
    let mut b = Bits::default();
    b.put(1, 1);
    b.put(1, 2);
    for &x in data {
        let x = u32::from(x);
        if x < 144 {
            b.code(0x30 + x, 8);
        } else {
            b.code(0x190 + x - 144, 9);
        }
    }
    b.code(0, 7);
    b.finish()
}

/// Stored blocks (BTYPE 00) of at most 65,535 bytes.
pub fn deflate_stored(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let chunks: Vec<&[u8]> = if data.is_empty() {
        vec![&[][..]]
    } else {
        data.chunks(0xFFFF).collect()
    };
    for (i, chunk) in chunks.iter().enumerate() {
        out.push(u8::from(i + 1 == chunks.len()));
        let len = chunk.len() as u16;
        out.extend(len.to_le_bytes());
        out.extend((!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out
}

/// A gzip member (RFC 1952) over a fixed-Huffman DEFLATE stream.
pub fn gzip(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
    out.extend(deflate_fixed(data));
    out.extend(crc32(data).to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out
}

fn octal(field: &mut [u8], value: usize) {
    let digits = field.len() - 1;
    let text = format!("{value:0digits$o}");
    field[..digits].copy_from_slice(text.as_bytes());
    field[digits] = 0;
}

fn header(name: &str, size: usize, kind: u8) -> [u8; 512] {
    let mut h = [0u8; 512];
    let name = &name.as_bytes()[..name.len().min(100)];
    h[..name.len()].copy_from_slice(name);
    octal(&mut h[100..108], 0o644);
    octal(&mut h[108..116], 0);
    octal(&mut h[116..124], 0);
    octal(&mut h[124..136], size);
    octal(&mut h[136..148], 0);
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[148..156].copy_from_slice(b"        ");
    let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    h
}

fn entry(out: &mut Vec<u8>, name: &str, body: &[u8], kind: u8) {
    out.extend_from_slice(&header(name, body.len(), kind));
    out.extend_from_slice(body);
    out.resize(out.len().div_ceil(512) * 512, 0);
}

/// `<len> key=value\n`, where `len` counts the whole record.
fn pax_record(key: &str, value: &str) -> String {
    let body = format!(" {key}={value}\n");
    let mut len = body.len() + 1;
    while format!("{len}{body}").len() != len {
        len += 1;
    }
    format!("{len}{body}")
}

/// A ustar archive of regular files. With `pax`, or for a name over 100 bytes, each file is preceded by a PAX
/// extended header carrying its `path`.
pub fn tar_with(entries: &[(&str, &[u8])], pax: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, body) in entries {
        if pax || name.len() > 100 {
            entry(
                &mut out,
                "PaxHeader",
                pax_record("path", name).as_bytes(),
                b'x',
            );
            entry(&mut out, "pax-named-member", body, b'0');
        } else {
            entry(&mut out, name, body, b'0');
        }
    }
    out.extend_from_slice(&[0u8; 1024]);
    out
}

pub fn tar(entries: &[(&str, &[u8])]) -> Vec<u8> {
    tar_with(entries, false)
}

/// A zip archive whose members all use `method`: 0 stored, 8 deflate (fixed Huffman); any other id stores the
/// bytes unchanged under that method id (for testing the reader's refusal of other compressions).
pub fn zip_with(entries: &[(&str, &[u8])], method: u16) -> Vec<u8> {
    let le16 = |v: u16| v.to_le_bytes();
    let le32 = |v: u32| v.to_le_bytes();
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, body) in entries {
        let data = if method == 8 {
            deflate_fixed(body)
        } else {
            body.to_vec()
        };
        let (crc, offset) = (crc32(body), out.len() as u32);
        let (csize, usize_) = (data.len() as u32, body.len() as u32);
        let nlen = name.len() as u16;
        out.extend(b"PK\x03\x04");
        for f in [le16(20), le16(0), le16(method), le16(0), le16(0)] {
            out.extend(f);
        }
        for f in [le32(crc), le32(csize), le32(usize_)] {
            out.extend(f);
        }
        out.extend(le16(nlen));
        out.extend(le16(0));
        out.extend(name.as_bytes());
        out.extend(&data);
        central.extend(b"PK\x01\x02");
        for f in [le16(20), le16(20), le16(0), le16(method), le16(0), le16(0)] {
            central.extend(f);
        }
        for f in [le32(crc), le32(csize), le32(usize_)] {
            central.extend(f);
        }
        for f in [le16(nlen), le16(0), le16(0), le16(0), le16(0)] {
            central.extend(f);
        }
        central.extend(le32(0));
        central.extend(le32(offset));
        central.extend(name.as_bytes());
    }
    let (cd_offset, cd_size) = (out.len() as u32, central.len() as u32);
    out.extend(&central);
    out.extend(b"PK\x05\x06");
    let n = entries.len() as u16;
    for f in [le16(0), le16(0), le16(n), le16(n)] {
        out.extend(f);
    }
    out.extend(le32(cd_size));
    out.extend(le32(cd_offset));
    out.extend(le16(0));
    out
}

pub fn zip(entries: &[(&str, &[u8])], deflate: bool) -> Vec<u8> {
    zip_with(entries, if deflate { 8 } else { 0 })
}

/// A `.crate`: a gzip'd tar whose members sit under `<name>-<version>/`.
pub fn crate_archive(name: &str, version: &str, files: &[(&str, &[u8])]) -> Vec<u8> {
    let names: Vec<String> = files
        .iter()
        .map(|(f, _)| format!("{name}-{version}/{f}"))
        .collect();
    let entries: Vec<(&str, &[u8])> = names
        .iter()
        .zip(files)
        .map(|(n, (_, b))| (n.as_str(), *b))
        .collect();
    gzip(&tar(&entries))
}
