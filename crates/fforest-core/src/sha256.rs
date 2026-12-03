//! Streaming SHA-256 checksums for external byte provenance (BD-030).
//!
//! This is the S0 counterpart of xtask's FIPS 180-4 implementation. It has no
//! I/O and needs only one 64-byte block of working storage, regardless of file
//! size. Internal addresses use Digest32 and BLAKE3, never this checksum.

use crate::ids::Sha256;

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

#[derive(Clone)]
pub struct Sha256Hasher {
    state: [u32; 8],
    buffer: [u8; 64],
    used: usize,
    bytes: u64,
}

impl Default for Sha256Hasher {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256Hasher {
    pub const fn new() -> Self {
        Self {
            state: H0,
            buffer: [0; 64],
            used: 0,
            bytes: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.bytes = self.bytes.wrapping_add(data.len() as u64);
        if self.used != 0 {
            let n = (64 - self.used).min(data.len());
            self.buffer[self.used..self.used + n].copy_from_slice(&data[..n]);
            self.used += n;
            data = &data[n..];
            if self.used < 64 {
                return;
            }
            compress(&mut self.state, &self.buffer);
            self.used = 0;
        }
        while data.len() >= 64 {
            compress(
                &mut self.state,
                data[..64].try_into().expect("64-byte block"),
            );
            data = &data[64..];
        }
        self.buffer[..data.len()].copy_from_slice(data);
        self.used = data.len();
    }

    pub fn finalize(mut self) -> Sha256 {
        let bits = self.bytes.wrapping_mul(8);
        self.buffer[self.used] = 0x80;
        self.used += 1;
        if self.used > 56 {
            self.buffer[self.used..].fill(0);
            compress(&mut self.state, &self.buffer);
            self.buffer.fill(0);
        } else {
            self.buffer[self.used..56].fill(0);
        }
        self.buffer[56..].copy_from_slice(&bits.to_be_bytes());
        compress(&mut self.state, &self.buffer);
        let mut out = [0; 32];
        for (chunk, word) in out.chunks_exact_mut(4).zip(self.state) {
            chunk.copy_from_slice(&word.to_be_bytes());
        }
        Sha256(out)
    }
}

pub fn sha256(data: &[u8]) -> Sha256 {
    let mut hasher = Sha256Hasher::new();
    hasher.update(data);
    hasher.finalize()
}

fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (slot, word) in w.iter_mut().zip(block.chunks_exact(4)) {
        *slot = u32::from_be_bytes(word.try_into().expect("four-byte word"));
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (k, wi) in K.iter().zip(w) {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ (!e & g);
        let t1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(*k)
            .wrapping_add(wi);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    for (x, y) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *x = x.wrapping_add(y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fips_180_4_known_answers() {
        for (message, expected) in [
            (
                &b""[..],
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                &b"abc"[..],
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                &b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"[..],
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
        ] {
            assert_eq!(sha256(message).to_hex(), expected);
        }
        let mut h = Sha256Hasher::new();
        for _ in 0..1000 {
            h.update(&[b'a'; 1000]);
        }
        assert_eq!(
            h.finalize().to_hex(),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn padding_known_answers() {
        for (n, want) in [
            (
                55,
                "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
            ),
            (
                56,
                "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
            ),
            (
                63,
                "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34",
            ),
            (
                64,
                "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
            ),
            (
                65,
                "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0",
            ),
            (
                119,
                "31eba51c313a5c08226adf18d4a359cfdfd8d2e816b13f4af952f7ea6584dcfb",
            ),
            (
                120,
                "2f3d335432c70b580af0e8e1b3674a7c020d683aa5f73aaaedfdc55af904c21c",
            ),
        ] {
            assert_eq!(sha256(&vec![b'a'; n]).to_hex(), want, "length {n}");
        }
    }

    #[test]
    fn every_split_and_empty_update_is_equivalent() {
        for len in [0, 1, 55, 56, 63, 64, 65, 127, 128, 129, 255, 1025] {
            let data: Vec<u8> = (0..len).map(|i| (i * 31 + len) as u8).collect();
            let expected = sha256(&data);
            for split in 0..=len {
                let mut h = Sha256Hasher::new();
                h.update(&data[..split]);
                h.update(&[]);
                h.update(&data[split..]);
                assert_eq!(h.finalize(), expected, "length {len}, split {split}");
            }
            let mut h = Sha256Hasher::new();
            for byte in &data {
                h.update(std::slice::from_ref(byte));
            }
            assert_eq!(h.finalize(), expected);
        }
    }

    #[test]
    fn shasum_capture_10k() {
        use crate::canonical::decode;
        use crate::lift::hash::hash_bytes;

        const CAPTURE: &str = include_str!("../tests/fixtures/sha256/capture.ndjson");
        const ORACLE: &str = include_str!("../tests/fixtures/sha256/capture.oracle.json");

        let oracle = decode(ORACLE.as_bytes()).expect("capture.oracle.json must be canonical P-8");
        assert_eq!(
            oracle.get("bead").and_then(|v| v.as_str()),
            Some("BD-030"),
            "FMT-ORACLE-1 bead must be BD-030"
        );
        assert_eq!(
            oracle
                .get("oracle")
                .and_then(|v| v.get("Tool"))
                .and_then(|v| v.get("row"))
                .and_then(|v| v.as_str()),
            Some("FF-ORA-SHASUM"),
            "FMT-ORACLE-1 oracle row must be FF-ORA-SHASUM"
        );
        let tool_sha = oracle
            .get("tool_sha256")
            .and_then(|v| v.as_str())
            .expect("tool_sha256 present");
        assert_eq!(tool_sha.len(), 64);
        assert!(tool_sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        assert_eq!(
            oracle.get("outputs").and_then(|v| v.as_str()),
            Some(hash_bytes(CAPTURE.as_bytes()).to_hex().as_str()),
            "FMT-ORACLE-1 outputs digest must match capture.ndjson"
        );

        let mut count = 0usize;
        let mut buf = Vec::with_capacity(10_000);
        for (idx, line) in CAPTURE.lines().enumerate() {
            let row = decode(line.as_bytes()).expect("capture.ndjson line must be canonical P-8");
            assert_eq!(row.get("k").and_then(|v| v.as_int()), Some(idx as i128));
            let want = row
                .get("sha256")
                .and_then(|v| v.as_str())
                .expect("sha256 field");
            buf.clear();
            for j in 0..idx {
                buf.push(((idx + 31 * j) & 0xff) as u8);
            }
            assert_eq!(sha256(&buf).to_hex(), want, "mismatch at k={idx}");
            count += 1;
        }
        assert_eq!(count, 10_000);
    }
}
