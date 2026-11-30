//! BLAKE3 (hash and derive_key, 32-byte output), std only. xtask keeps its own copy because it links no forestry
//! crate (§36.1); the FMT-STACK-1 digest domains (BD-010) and FMT-GATEREC-1 (BD-007) use `derive_key`.

const IV: [u32; 8] = [
    0x6A09_E667,
    0xBB67_AE85,
    0x3C6E_F372,
    0xA54F_F53A,
    0x510E_527F,
    0x9B05_688C,
    0x1F83_D9AB,
    0x5BE0_CD19,
];
const MSG_PERMUTATION: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];
const CHUNK_START: u32 = 1;
const CHUNK_END: u32 = 2;
const PARENT: u32 = 4;
const ROOT: u32 = 8;
const DERIVE_KEY_CONTEXT: u32 = 32;
const DERIVE_KEY_MATERIAL: u32 = 64;
const BLOCK_LEN: usize = 64;
const CHUNK_LEN: usize = 1024;

fn g(s: &mut [u32; 16], (a, b, c, d): (usize, usize, usize, usize), mx: u32, my: u32) {
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(mx);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(12);
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(my);
    s[d] = (s[d] ^ s[a]).rotate_right(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(7);
}

fn round(s: &mut [u32; 16], m: &[u32; 16]) {
    g(s, (0, 4, 8, 12), m[0], m[1]);
    g(s, (1, 5, 9, 13), m[2], m[3]);
    g(s, (2, 6, 10, 14), m[4], m[5]);
    g(s, (3, 7, 11, 15), m[6], m[7]);
    g(s, (0, 5, 10, 15), m[8], m[9]);
    g(s, (1, 6, 11, 12), m[10], m[11]);
    g(s, (2, 7, 8, 13), m[12], m[13]);
    g(s, (3, 4, 9, 14), m[14], m[15]);
}

fn compress(
    cv: &[u32; 8],
    block: &[u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
) -> [u32; 16] {
    let mut s = [
        cv[0],
        cv[1],
        cv[2],
        cv[3],
        cv[4],
        cv[5],
        cv[6],
        cv[7],
        IV[0],
        IV[1],
        IV[2],
        IV[3],
        (counter & 0xFFFF_FFFF) as u32,
        (counter >> 32) as u32,
        block_len,
        flags,
    ];
    let mut m = *block;
    for r in 0..7 {
        round(&mut s, &m);
        if r < 6 {
            m = std::array::from_fn(|i| m[MSG_PERMUTATION[i]]);
        }
    }
    for i in 0..8 {
        s[i] ^= s[i + 8];
        s[i + 8] ^= cv[i];
    }
    s
}

fn words<const N: usize>(bytes: &[u8]) -> [u32; N] {
    let mut out = [0u32; N];
    for (w, b) in out.iter_mut().zip(bytes.as_chunks::<4>().0) {
        *w = u32::from_le_bytes(*b);
    }
    out
}

fn first8(s: [u32; 16]) -> [u32; 8] {
    std::array::from_fn(|i| s[i])
}

/// The inputs of a compression whose output is either a chaining value or, with ROOT, the hash.
struct Output {
    cv: [u32; 8],
    block: [u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
}

impl Output {
    fn chaining_value(&self) -> [u32; 8] {
        first8(compress(
            &self.cv,
            &self.block,
            self.counter,
            self.block_len,
            self.flags,
        ))
    }

    fn root(&self) -> [u8; 32] {
        let s = compress(&self.cv, &self.block, 0, self.block_len, self.flags | ROOT);
        let mut out = [0u8; 32];
        for (o, w) in out.as_chunks_mut::<4>().0.iter_mut().zip(s) {
            *o = w.to_le_bytes();
        }
        out
    }
}

fn chunk_output(key: &[u32; 8], chunk: &[u8], counter: u64, flags: u32) -> Output {
    let mut cv = *key;
    let mut blocks: Vec<&[u8]> = chunk.chunks(BLOCK_LEN).collect();
    let last = blocks.pop().unwrap_or(&[]);
    let mut start = CHUNK_START;
    for block in blocks {
        cv = first8(compress(
            &cv,
            &words(block),
            counter,
            BLOCK_LEN as u32,
            flags | start,
        ));
        start = 0;
    }
    let mut padded = [0u8; BLOCK_LEN];
    padded[..last.len()].copy_from_slice(last);
    Output {
        cv,
        block: words(&padded),
        counter,
        block_len: last.len() as u32,
        flags: flags | start | CHUNK_END,
    }
}

fn parent_output(left: [u32; 8], right: [u32; 8], key: &[u32; 8], flags: u32) -> Output {
    let block = std::array::from_fn(|i| if i < 8 { left[i] } else { right[i - 8] });
    Output {
        cv: *key,
        block,
        counter: 0,
        block_len: BLOCK_LEN as u32,
        flags: PARENT | flags,
    }
}

fn hash_with(key: &[u32; 8], flags: u32, input: &[u8]) -> [u8; 32] {
    let mut chunks: Vec<&[u8]> = input.chunks(CHUNK_LEN).collect();
    let last = chunks.pop().unwrap_or(&[]);
    // The left subtrees as chaining values; merging on each completed power of two (BLAKE3 §5.1.2).
    let mut stack: Vec<[u32; 8]> = Vec::new();
    for (i, chunk) in chunks.iter().enumerate() {
        let mut cv = chunk_output(key, chunk, i as u64, flags).chaining_value();
        let mut total = i as u64 + 1;
        while total & 1 == 0 {
            let left = stack.pop().expect("a left subtree per trailing zero");
            cv = parent_output(left, cv, key, flags).chaining_value();
            total >>= 1;
        }
        stack.push(cv);
    }
    let mut output = chunk_output(key, last, chunks.len() as u64, flags);
    while let Some(left) = stack.pop() {
        output = parent_output(left, output.chaining_value(), key, flags);
    }
    output.root()
}

/// BLAKE3 hash of `input`.
pub fn hash(input: &[u8]) -> [u8; 32] {
    hash_with(&IV, 0, input)
}

/// BLAKE3 `derive_key(context, material)`: the named-domain digest (`<FMT id>/<role>` contexts).
pub fn derive_key(context: &str, material: &[u8]) -> [u8; 32] {
    let context_key = hash_with(&IV, DERIVE_KEY_CONTEXT, context.as_bytes());
    hash_with(&words(&context_key), DERIVE_KEY_MATERIAL, material)
}

/// 64 lowercase hex digits.
pub fn hex(digest: &[u8; 32]) -> String {
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::{derive_key, hash, hex};

    /// `b3sum --no-names` and `b3sum --no-names --derive-key FMT-STACK-1/binary` (b3sum 1.8.7) over
    /// `i % 251` for i in 0..n, the official BLAKE3 test-vector input, at the block, chunk and tree boundaries.
    const VECTORS: &[(usize, &str, &str)] = &[
        (
            0,
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
            "723597bde2ab2f80980e2cf340a4c977b6c20ad7b4d1cf2b4063769a13e88b84",
        ),
        (
            1,
            "2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213",
            "0d16860237b3094e2290db8747522a9b3ee4931d299fbcb2ae4b514ae5345a81",
        ),
        (
            63,
            "e9bc37a594daad83be9470df7f7b3798297c3d834ce80ba85d6e207627b7db7b",
            "e3ae6429a56eb6d44f45c012ea82db22c55b194a4d8127ab65bc60de9e805dba",
        ),
        (
            64,
            "4eed7141ea4a5cd4b788606bd23f46e212af9cacebacdc7d1f4c6dc7f2511b98",
            "65b9a3103b218157e65e7247134c7d9b2b015df5e0d943334dd4e8714d6d7d69",
        ),
        (
            65,
            "de1e5fa0be70df6d2be8fffd0e99ceaa8eb6e8c93a63f2d8d1c30ecb6b263dee",
            "4b0d486d4456f05d79178d0330329c51ff25dabd4089d989cc1024e3c7d258f0",
        ),
        (
            1023,
            "10108970eeda3eb932baac1428c7a2163b0e924c9a9e25b35bba72b28f70bd11",
            "dc1d25c9d94500bd6505cbf3dd6cec4f0fbb080bed801198013bdd6f77be7970",
        ),
        (
            1024,
            "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7",
            "ff4e1ba1e21f93da8c703dc1c7b5c6ea0a2733aab4182ba9562bca217ec68926",
        ),
        (
            1025,
            "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444",
            "7232c8679bff45c8c037dcf8b765057245daf2dbb6d2c9a3a71bc2efdd0dbecc",
        ),
        (
            2048,
            "e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a",
            "ef8b862302ca320c394f64cba22e89439559e41aa14f65348addcb613522db36",
        ),
        (
            2049,
            "5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030",
            "ecee06e50e3ad578902fa6971076b3b25eaee4de4ccc27c6cbdab1736e271f20",
        ),
        (
            3072,
            "b98cb0ff3623be03326b373de6b9095218513e64f1ee2edd2525c7ad1e5cffd2",
            "daf2498e8206e691609e9e7eeb0b68fb58174bdacf3482a9bf6c0b147a4cc160",
        ),
        (
            3073,
            "7124b49501012f81cc7f11ca069ec9226cecb8a2c850cfe644e327d22d3e1cd3",
            "9c080050c1e01eeb59ef5d2f7f1aead13bbb521a0e176406278df6e67a746e6a",
        ),
        (
            4096,
            "015094013f57a5277b59d8475c0501042c0b642e531b0a1c8f58d2163229e969",
            "e48931572a17d706c4295fcce6e205bfc2463b811e975d505c8509d142b6c511",
        ),
        (
            4097,
            "9b4052b38f1c5fc8b1f9ff7ac7b27cd242487b3d890d15c96a1c25b8aa0fb995",
            "153c01e9ac7b3a53aa8d89aca1113ccff6d4a9d7b4479045201a8f32bb0ed6c9",
        ),
        (
            5121,
            "628bd2cb2004694adaab7bbd778a25df25c47b9d4155a55f8fbd79f2fe154cff",
            "15da3ee5b69e5817fdbc249b43de514da6dfba024cc6cbfdccae865cc9075351",
        ),
        (
            8193,
            "bab6c09cb8ce8cf459261398d2e7aef35700bf488116ceb94a36d0f5f1b7bc3b",
            "af6e39abb3bba8b29f98d37f538192c60b8e7ea2011ad935fc429373d0ff5852",
        ),
        (
            16384,
            "f875d6646de28985646f34ee13be9a576fd515f76b5b0a26bb324735041ddde4",
            "59b85e7497a7f5851dd324994360cbc32e9d38f539064eb5fd5c799b105cbb1f",
        ),
        (
            31744,
            "62b6960e1a44bcc1eb1a611a8d6235b6b4b78f32e7abc4fb4c6cdcce94895c47",
            "b026804de2c0df2bb942909f6c44a6c9339ea68aa50011036afc43f9ccdf14ae",
        ),
        (
            102400,
            "bc3e3d41a1146b069abffad3c0d44860cf664390afce4d9661f7902e7943e085",
            "43b762c7eaf4f1d72525094e3a5bc68f37c957084f3cc06e23e2d01dee16b868",
        ),
    ];

    #[test]
    fn matches_b3sum() {
        for &(n, want_hash, want_derived) in VECTORS {
            let input: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
            assert_eq!(hex(&hash(&input)), want_hash, "hash, length {n}");
            assert_eq!(
                hex(&derive_key("FMT-STACK-1/binary", &input)),
                want_derived,
                "derive_key, length {n}"
            );
        }
    }

    #[test]
    fn contexts_separate_domains() {
        let a = derive_key("FMT-STACK-1/binary", b"x");
        let b = derive_key("FMT-STACK-1/exit-table", b"x");
        assert_ne!(a, b);
        assert_ne!(a, hash(b"x"));
    }
}
