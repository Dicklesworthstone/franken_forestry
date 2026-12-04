//! Pure-Rust, std-only RFC 8032 Ed25519 signing and strict verification (SHA-512 + Edwards25519).
//!
//! Used by `fforest_ledger::witness` (BD-068) and `fforest_ledger::humanact` (BD-063) so non-Real
//! Ed25519 signing and verification work with zero external dependencies while `FF-ED25519-00`
//! awaits owner pin in `franken-stack.lock`.

#![allow(clippy::many_single_char_names)]

// ------------------------------------------------------------------------------------------------ SHA-512 (FIPS 180-4)

const SHA512_IV: [u64; 8] = [
    0x6a09_e667_f3bc_c908,
    0xbb67_ae85_84ca_a73b,
    0x3c6e_f372_fe94_f82b,
    0xa54f_f53a_5f1d_36f1,
    0x510e_527f_ade6_82d1,
    0x9b05_688c_2b3e_6c1f,
    0x1f83_d9ab_fb41_bd6b,
    0x5be0_cd19_137e_2179,
];

const SHA512_K: [u64; 80] = [
    0x428a_2f98_d728_ae22, 0x7137_4491_23ef_65cd, 0xb5c0_fbcf_ec4d_3b2f, 0xe9b5_dba5_8189_dbbc,
    0x3956_c25b_f348_b538, 0x59f1_11f1_b605_d019, 0x923f_82a4_af19_4f9b, 0xab1c_5ed5_da6d_8118,
    0xd807_aa98_a303_0242, 0x1283_5b01_4570_6fbe, 0x2431_85be_4ee4_b28c, 0x550c_7dc3_d5ff_b4e2,
    0x72be_5d74_f27b_896f, 0x80de_b1fe_3b16_96b1, 0x9bdc_06a7_25c7_1235, 0xc19b_f174_cf69_2694,
    0xe49b_69c1_9ef1_4ad2, 0xefbe_4786_384f_25e3, 0x0fc1_9dc6_8b8c_d5b5, 0x240c_a1cc_77ac_9c65,
    0x2de9_2c6f_592b_0275, 0x4a74_84aa_6ea6_e483, 0x5cb0_a9dc_bd41_fbd4, 0x76f9_88da_8311_53b5,
    0x983e_5152_ee66_dfab, 0xa831_c66d_2db4_3210, 0xb003_27c8_98fb_213f, 0xbf59_7fc7_beef_0ee4,
    0xc6e0_0bf3_3da8_8fc2, 0xd5a7_9147_930a_a725, 0x06ca_6351_e003_826f, 0x1429_2967_0a0e_6e70,
    0x27b7_0a85_46d2_2ffc, 0x2e1b_2138_5c26_c926, 0x4d2c_6dfc_5ac4_2aed, 0x5338_0d13_9d95_b3df,
    0x650a_7354_8baf_63de, 0x766a_0abb_3c77_b2a8, 0x81c2_c92e_47ed_aee6, 0x9272_2c85_1482_353b,
    0xa2bf_e8a1_4cf1_0364, 0xa81a_664b_bc42_3001, 0xc24b_8b70_d0f8_9791, 0xc76c_51a3_0654_be30,
    0xd192_e819_d6ef_5218, 0xd699_0624_5565_a910, 0xf40e_3585_5771_202a, 0x106a_a070_32bb_d1b8,
    0x19a4_c116_b8d2_d0c8, 0x1e37_6c08_5141_ab53, 0x2748_774c_df8e_eb99, 0x34b0_bcb5_e19b_48a8,
    0x391c_0cb3_c5c9_5a63, 0x4ed8_aa4a_e341_8acb, 0x5b9c_ca4f_7763_e373, 0x682e_6ff3_d6b2_b8a3,
    0x748f_82ee_5def_b2fc, 0x78a5_636f_4317_2f60, 0x84c8_7814_a1f0_ab72, 0x8cc7_0208_1a64_39ec,
    0x90be_fffa_2363_1e28, 0xa450_6ceb_de82_bde9, 0xbef9_a3f7_b2c6_7915, 0xc671_78f2_e372_532b,
    0xca27_3ece_ea26_619c, 0xd186_b8c7_21c0_c207, 0xeada_7dd6_cde0_eb1e, 0xf57d_4f7f_ee6e_d178,
    0x06f0_67aa_7217_6fba, 0x0a63_7dc5_a2c8_98a6, 0x113f_9804_bef9_0dae, 0x1b71_0b35_131c_471b,
    0x28db_77f5_2304_7d84, 0x32ca_ab7b_40c7_2493, 0x3c9e_be0a_15c9_bebc, 0x431d_67c4_9c10_0d4c,
    0x4cc5_d4be_cb3e_42b6, 0x597f_299c_fc65_7e2a, 0x5fcb_6fab_3ad6_faec, 0x6c44_198c_4a47_5817,
];

struct Sha512 {
    state: [u64; 8],
    buf: [u8; 128],
    buf_len: usize,
    total_len: u128,
}

impl Sha512 {
    fn new() -> Self {
        Self {
            state: SHA512_IV,
            buf: [0u8; 128],
            buf_len: 0,
            total_len: 0,
        }
    }

    fn compress(state: &mut [u64; 8], block: &[u8; 128]) {
        let mut w = [0u64; 80];
        for i in 0..16 {
            w[i] = u64::from_be_bytes(block[i * 8..(i + 1) * 8].try_into().unwrap());
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA512_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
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
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_len += data.len() as u128;
        if self.buf_len > 0 {
            let take = (128 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 128 {
                let block = self.buf;
                Self::compress(&mut self.state, &block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 128 {
            let block: &[u8; 128] = data[..128].try_into().unwrap();
            Self::compress(&mut self.state, block);
            data = &data[128..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn finalize(mut self) -> [u8; 64] {
        let bit_len = self.total_len * 8;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 112 {
            self.buf[self.buf_len..128].fill(0);
            let block = self.buf;
            Self::compress(&mut self.state, &block);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..112].fill(0);
        self.buf[112..128].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        Self::compress(&mut self.state, &block);

        let mut out = [0u8; 64];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 8..(i + 1) * 8].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

fn sha512_parts(parts: &[&[u8]]) -> [u8; 64] {
    let mut h = Sha512::new();
    for p in parts {
        h.update(p);
    }
    h.finalize()
}

// ------------------------------------------------------------------------------------------------ Field GF(2^255 - 19)

const MASK51: u64 = (1u64 << 51) - 1;

/// Field element in `GF(2^255 - 19)`, stored in 5 radix-`2^51` limbs.
#[derive(Clone, Copy, Debug)]
struct Fe([u64; 5]);

impl Fe {
    const ZERO: Self = Self([0, 0, 0, 0, 0]);
    const ONE: Self = Self([1, 0, 0, 0, 0]);

    /// `d = -121665 / 121666 mod p`
    const D: Self = Self([
        0x0003_4dca_1359_78a3,
        0x0001_a828_3b15_6ebd,
        0x0005_e7a2_6001_c029,
        0x0007_39c6_63a0_3cbb,
        0x0005_2036_cee2_b6ff,
    ]);

    /// `2 * d mod p`
    const D2: Self = Self([
        0x0006_9b94_26b2_f159,
        0x0003_5050_762a_dd7a,
        0x0003_cf44_c003_8052,
        0x0006_738c_c740_7977,
        0x0002_406d_9dc5_6dff,
    ]);

    /// `sqrt(-1) = 2^((p - 1) / 4) mod p`
    const SQRT_M1: Self = Self([
        0x0006_1b27_4a0e_a0b0,
        0x0000_d5a5_fc8f_189d,
        0x0007_ef5e_9cbd_0c60,
        0x0007_8595_a680_4c9e,
        0x0002_b832_4804_fc1d,
    ]);

    fn from_bytes_unchecked(b: &[u8; 32]) -> Self {
        let load64 = |off: usize| -> u64 {
            u64::from_le_bytes(b[off..off + 8].try_into().unwrap())
        };
        let l0 = load64(0) & MASK51;
        let l1 = (load64(6) >> 3) & MASK51;
        let l2 = (load64(12) >> 6) & MASK51;
        let l3 = (load64(19) >> 1) & MASK51;
        let l4 = (load64(24) >> 12) & MASK51;
        Self([l0, l1, l2, l3, l4])
    }

    /// Strict canonical little-endian decode of a 255-bit integer `< 2^255 - 19` (top bit cleared
    /// by caller). Rejects non-canonical values `p <= y < 2^255`.
    fn from_bytes_canonical(mut b: [u8; 32]) -> Option<Self> {
        b[31] &= 0x7f;
        let fe = Self::from_bytes_unchecked(&b);
        if fe.to_bytes() == b { Some(fe) } else { None }
    }

    fn reduce_weak(mut l: [u64; 5]) -> Self {
        for _ in 0..2 {
            let c0 = l[0] >> 51;
            l[0] &= MASK51;
            l[1] += c0;
            let c1 = l[1] >> 51;
            l[1] &= MASK51;
            l[2] += c1;
            let c2 = l[2] >> 51;
            l[2] &= MASK51;
            l[3] += c2;
            let c3 = l[3] >> 51;
            l[3] &= MASK51;
            l[4] += c3;
            let c4 = l[4] >> 51;
            l[4] &= MASK51;
            l[0] += c4 * 19;
        }
        Self(l)
    }

    fn to_bytes(self) -> [u8; 32] {
        let mut l = Self::reduce_weak(self.0).0;
        // Compute q = (l + 19) >> 255 to check if l >= p.
        let mut q = (l[0] + 19) >> 51;
        q = (l[1] + q) >> 51;
        q = (l[2] + q) >> 51;
        q = (l[3] + q) >> 51;
        q = (l[4] + q) >> 51;

        l[0] += 19 * q;
        let c0 = l[0] >> 51;
        l[0] &= MASK51;
        l[1] += c0;
        let c1 = l[1] >> 51;
        l[1] &= MASK51;
        l[2] += c1;
        let c2 = l[2] >> 51;
        l[2] &= MASK51;
        l[3] += c2;
        let c3 = l[3] >> 51;
        l[3] &= MASK51;
        l[4] += c3;
        l[4] &= MASK51;

        let mut out = [0u8; 32];
        let mut acc: u128 = 0;
        let mut bits = 0u32;
        let mut idx = 0usize;
        for limb in l {
            acc |= (limb as u128) << bits;
            bits += 51;
            while bits >= 8 && idx < 32 {
                out[idx] = acc as u8;
                acc >>= 8;
                bits -= 8;
                idx += 1;
            }
        }
        if idx < 32 {
            out[idx] = acc as u8;
        }
        out
    }

    fn is_zero(self) -> bool {
        self.to_bytes() == [0u8; 32]
    }

    fn is_negative(self) -> bool {
        (self.to_bytes()[0] & 1) == 1
    }

    fn add(self, rhs: Self) -> Self {
        Self::reduce_weak([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
            self.0[3] + rhs.0[3],
            self.0[4] + rhs.0[4],
        ])
    }

    fn sub(self, rhs: Self) -> Self {
        // Add 2*p so every limb stays strictly positive before subtraction.
        const P2_0: u64 = 2 * ((1u64 << 51) - 19);
        const P2_N: u64 = 2 * ((1u64 << 51) - 1);
        let a = Self::reduce_weak(self.0).0;
        let b = Self::reduce_weak(rhs.0).0;
        Self::reduce_weak([
            (a[0] + P2_0) - b[0],
            (a[1] + P2_N) - b[1],
            (a[2] + P2_N) - b[2],
            (a[3] + P2_N) - b[3],
            (a[4] + P2_N) - b[4],
        ])
    }

    fn neg(self) -> Self {
        Self::ZERO.sub(self)
    }

    fn mul(self, rhs: Self) -> Self {
        let a = Self::reduce_weak(self.0).0;
        let b = Self::reduce_weak(rhs.0).0;
        let a0 = a[0] as u128;
        let a1 = a[1] as u128;
        let a2 = a[2] as u128;
        let a3 = a[3] as u128;
        let a4 = a[4] as u128;
        let b0 = b[0] as u128;
        let b1 = b[1] as u128;
        let b2 = b[2] as u128;
        let b3 = b[3] as u128;
        let b4 = b[4] as u128;

        let b1_19 = b1 * 19;
        let b2_19 = b2 * 19;
        let b3_19 = b3 * 19;
        let b4_19 = b4 * 19;

        let mut t0 = a0 * b0 + a1 * b4_19 + a2 * b3_19 + a3 * b2_19 + a4 * b1_19;
        let mut t1 = a0 * b1 + a1 * b0 + a2 * b4_19 + a3 * b3_19 + a4 * b2_19;
        let mut t2 = a0 * b2 + a1 * b1 + a2 * b0 + a3 * b4_19 + a4 * b3_19;
        let mut t3 = a0 * b3 + a1 * b2 + a2 * b1 + a3 * b0 + a4 * b4_19;
        let mut t4 = a0 * b4 + a1 * b3 + a2 * b2 + a3 * b1 + a4 * b0;

        let m = MASK51 as u128;
        t1 += t0 >> 51;
        t0 &= m;
        t2 += t1 >> 51;
        t1 &= m;
        t3 += t2 >> 51;
        t2 &= m;
        t4 += t3 >> 51;
        t3 &= m;
        t0 += (t4 >> 51) * 19;
        t4 &= m;
        t1 += t0 >> 51;
        t0 &= m;

        Self([t0 as u64, t1 as u64, t2 as u64, t3 as u64, t4 as u64])
    }

    fn sq(self) -> Self {
        self.mul(self)
    }

    fn pow2k(mut self, k: usize) -> Self {
        for _ in 0..k {
            self = self.sq();
        }
        self
    }

    /// Compute `self^((p - 5) / 8) = self^(2^252 - 3)`.
    fn pow_p58(self) -> Self {
        let t0 = self.sq();
        let t1 = t0.pow2k(2).mul(self);
        let t2 = t1.mul(t0);
        let t3 = t2.sq().mul(t1);
        let t4 = t3.pow2k(5).mul(t3);
        let t5 = t4.pow2k(10).mul(t4);
        let t6 = t5.pow2k(20).mul(t5);
        let t7 = t6.pow2k(40).mul(t6);
        let t8 = t7.pow2k(80).mul(t7);
        let t9 = t8.pow2k(80).mul(t7);
        let t10 = t9.pow2k(10).mul(t4);
        t10.pow2k(2).mul(self)
    }

    /// Compute `self^(p - 2) = self^(2^255 - 21)` (multiplicative inverse mod `p`).
    fn invert(self) -> Self {
        let t0 = self.sq();
        let t1 = t0.pow2k(2).mul(self);
        let t2 = t1.mul(t0);
        let t3 = t2.sq().mul(t1);
        let t4 = t3.pow2k(5).mul(t3);
        let t5 = t4.pow2k(10).mul(t4);
        let t6 = t5.pow2k(20).mul(t5);
        let t7 = t6.pow2k(40).mul(t6);
        let t8 = t7.pow2k(80).mul(t7);
        let t9 = t8.pow2k(80).mul(t7);
        let t10 = t9.pow2k(10).mul(t4);
        t10.pow2k(5).mul(t2)
    }
}

impl PartialEq for Fe {
    fn eq(&self, other: &Self) -> bool {
        self.to_bytes() == other.to_bytes()
    }
}
impl Eq for Fe {}

// ------------------------------------------------------------------------------------------------ Scalar mod L

/// Group order `L = 2^252 + 27742317777372353535851937790883648493` in 4 little-endian u64 limbs.
const ORDER_L: [u64; 4] = [
    0x5812_631a_5cf5_d3ed,
    0x14de_f9de_a2f7_9cd6,
    0x0000_0000_0000_0000,
    0x1000_0000_0000_0000,
];

fn u256_gte(a: [u64; 4], b: [u64; 4]) -> bool {
    for i in (0..4).rev() {
        if a[i] != b[i] {
            return a[i] > b[i];
        }
    }
    true
}

fn u256_sub(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut out = [0u64; 4];
    let mut borrow = 0u64;
    for i in 0..4 {
        let (d1, b1) = a[i].overflowing_sub(b[i]);
        let (d2, b2) = d1.overflowing_sub(borrow);
        out[i] = d2;
        borrow = u64::from(b1) + u64::from(b2);
    }
    out
}

fn scalar_add_mod_l(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut sum = [0u64; 4];
    let mut carry = 0u64;
    for i in 0..4 {
        let (s1, c1) = a[i].overflowing_add(b[i]);
        let (s2, c2) = s1.overflowing_add(carry);
        sum[i] = s2;
        carry = u64::from(c1) + u64::from(c2);
    }
    if carry != 0 || u256_gte(sum, ORDER_L) {
        u256_sub(sum, ORDER_L)
    } else {
        sum
    }
}

fn scalar_mul_mod_l(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut acc = [0u64; 4];
    let mut cur = a;
    for limb in b {
        for bit in 0..64 {
            if ((limb >> bit) & 1) == 1 {
                acc = scalar_add_mod_l(acc, cur);
            }
            cur = scalar_add_mod_l(cur, cur);
        }
    }
    acc
}

fn scalar_from_le_bytes_mod_l(bytes: &[u8]) -> [u64; 4] {
    let mut acc = [0u64; 4];
    for &byte in bytes.iter().rev() {
        for bit in (0..8).rev() {
            acc = scalar_add_mod_l(acc, acc);
            if ((byte >> bit) & 1) == 1 {
                acc = scalar_add_mod_l(acc, [1, 0, 0, 0]);
            }
        }
    }
    acc
}

fn scalar_from_canonical_bytes(b: &[u8; 32]) -> Option<[u64; 4]> {
    let s = [
        u64::from_le_bytes(b[0..8].try_into().unwrap()),
        u64::from_le_bytes(b[8..16].try_into().unwrap()),
        u64::from_le_bytes(b[16..24].try_into().unwrap()),
        u64::from_le_bytes(b[24..32].try_into().unwrap()),
    ];
    if u256_gte(s, ORDER_L) { None } else { Some(s) }
}

fn scalar_to_bytes(s: [u64; 4]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..4 {
        out[i * 8..(i + 1) * 8].copy_from_slice(&s[i].to_le_bytes());
    }
    out
}

// ------------------------------------------------------------------------------------------------ Edwards25519 Point

/// Extended twisted Edwards coordinates `(X:Y:Z:T)` representing `x = X/Z`, `y = Y/Z`, `x*y = T/Z`.
#[derive(Clone, Copy, Debug)]
struct Point {
    x: Fe,
    y: Fe,
    z: Fe,
    t: Fe,
}

impl Point {
    const IDENTITY: Self = Self {
        x: Fe::ZERO,
        y: Fe::ONE,
        z: Fe::ONE,
        t: Fe::ZERO,
    };

    /// RFC 8032 base point `B`.
    fn basepoint() -> Self {
        let bx = Fe::from_bytes_unchecked(&[
            0x1a, 0xd5, 0x25, 0x8f, 0x60, 0x2d, 0x56, 0xc9, 0xb2, 0xa7, 0x25, 0x95, 0x60, 0xc7,
            0x2c, 0x69, 0x5c, 0xdc, 0xd6, 0xfd, 0x31, 0xe2, 0xa4, 0xc0, 0xfe, 0x53, 0x6e, 0xcd,
            0xd3, 0x36, 0x69, 0x21,
        ]);
        let by = Fe::from_bytes_unchecked(&[
            0x58, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
            0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
            0x66, 0x66, 0x66, 0x66,
        ]);
        Self {
            x: bx,
            y: by,
            z: Fe::ONE,
            t: bx.mul(by),
        }
    }

    /// Unified complete twisted Edwards addition (`a = -1`, RFC 8032 §5.1.4).
    fn add(self, rhs: Self) -> Self {
        let a = self.y.sub(self.x).mul(rhs.y.sub(rhs.x));
        let b = self.y.add(self.x).mul(rhs.y.add(rhs.x));
        let c = self.t.mul(Fe::D2).mul(rhs.t);
        let d = self.z.mul(rhs.z);
        let d = d.add(d);
        let e = b.sub(a);
        let f = d.sub(c);
        let g = d.add(c);
        let h = b.add(a);
        Self {
            x: e.mul(f),
            y: g.mul(h),
            z: f.mul(g),
            t: e.mul(h),
        }
    }

    /// Scalar multiplication `[s] * self` for a 256-bit little-endian scalar `s`.
    fn scalar_mul(self, scalar_bytes: &[u8; 32]) -> Self {
        let mut acc = Self::IDENTITY;
        let mut base = self;
        for &byte in scalar_bytes {
            for bit in 0..8 {
                if ((byte >> bit) & 1) == 1 {
                    acc = acc.add(base);
                }
                base = base.add(base);
            }
        }
        acc
    }

    /// Encode point per RFC 8032 §5.1.2.
    fn encode(self) -> [u8; 32] {
        let z_inv = self.z.invert();
        let x = self.x.mul(z_inv);
        let y = self.y.mul(z_inv);
        let mut out = y.to_bytes();
        if x.is_negative() {
            out[31] |= 0x80;
        }
        out
    }

    /// Strict RFC 8032 §5.1.3 point decoding.
    fn decode_strict(bytes: &[u8; 32]) -> Option<Self> {
        let sign = (bytes[31] >> 7) == 1;
        let y = Fe::from_bytes_canonical(*bytes)?;
        let y2 = y.sq();
        let u = y2.sub(Fe::ONE); // y^2 - 1
        let v = Fe::D.mul(y2).add(Fe::ONE); // d*y^2 + 1
        let v3 = v.sq().mul(v);
        let v7 = v3.sq().mul(v);
        // x = u * v^3 * (u * v^7)^((p - 5) / 8)
        let mut x = u.mul(v3).mul(u.mul(v7).pow_p58());
        let check = v.mul(x.sq());
        if check != u {
            if check == u.neg() {
                x = x.mul(Fe::SQRT_M1);
            } else {
                return None;
            }
        }
        if x.is_zero() && sign {
            return None;
        }
        if x.is_negative() != sign {
            x = x.neg();
        }
        Some(Self {
            x,
            y,
            z: Fe::ONE,
            t: x.mul(y),
        })
    }

    fn eq_point(self, other: Self) -> bool {
        // X1/Z1 == X2/Z2 and Y1/Z1 == Y2/Z2  <=>  X1*Z2 == X2*Z1 and Y1*Z2 == Y2*Z1
        self.x.mul(other.z) == other.x.mul(self.z) && self.y.mul(other.z) == other.y.mul(self.z)
    }
}

// ------------------------------------------------------------------------------------------------ Public RFC 8032 API

fn expand_seed(seed: &[u8; 32]) -> ([u8; 32], [u8; 32]) {
    let h = sha512_parts(&[seed]);
    let mut scalar = [0u8; 32];
    scalar.copy_from_slice(&h[0..32]);
    scalar[0] &= 248;
    scalar[31] &= 127;
    scalar[31] |= 64;
    let mut prefix = [0u8; 32];
    prefix.copy_from_slice(&h[32..64]);
    (scalar, prefix)
}

/// Derive the 32-byte RFC 8032 Ed25519 public key from a 32-byte seed.
pub(crate) fn public_key_from_seed(seed: &[u8; 32]) -> [u8; 32] {
    let (a_bytes, _) = expand_seed(seed);
    Point::basepoint().scalar_mul(&a_bytes).encode()
}

/// Sign `message` deterministically under RFC 8032 §5.1.6 with a 32-byte seed.
pub(crate) fn sign(seed: &[u8; 32], message: &[u8]) -> [u8; 64] {
    let (a_bytes, prefix) = expand_seed(seed);
    let a_pub = Point::basepoint().scalar_mul(&a_bytes).encode();
    let r_hash = sha512_parts(&[&prefix, message]);
    let r_scalar = scalar_from_le_bytes_mod_l(&r_hash);
    let r_bytes = scalar_to_bytes(r_scalar);
    let r_enc = Point::basepoint().scalar_mul(&r_bytes).encode();

    let k_hash = sha512_parts(&[&r_enc, &a_pub, message]);
    let k_scalar = scalar_from_le_bytes_mod_l(&k_hash);
    let a_scalar = scalar_from_le_bytes_mod_l(&a_bytes);
    let s_scalar = scalar_add_mod_l(r_scalar, scalar_mul_mod_l(k_scalar, a_scalar));
    let s_enc = scalar_to_bytes(s_scalar);

    let mut sig = [0u8; 64];
    sig[0..32].copy_from_slice(&r_enc);
    sig[32..64].copy_from_slice(&s_enc);
    sig
}

/// Strict RFC 8032 §5.1.7 Ed25519 signature verification.
pub(crate) fn verify(public_key: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> bool {
    let Some(a_point) = Point::decode_strict(public_key) else {
        return false;
    };
    let r_enc: [u8; 32] = signature[0..32].try_into().unwrap();
    let s_enc: [u8; 32] = signature[32..64].try_into().unwrap();
    let Some(r_point) = Point::decode_strict(&r_enc) else {
        return false;
    };
    if scalar_from_canonical_bytes(&s_enc).is_none() {
        return false;
    }
    let k_hash = sha512_parts(&[&r_enc, public_key, message]);
    let k_bytes = scalar_to_bytes(scalar_from_le_bytes_mod_l(&k_hash));

    let lhs = Point::basepoint().scalar_mul(&s_enc);
    let rhs = r_point.add(a_point.scalar_mul(&k_bytes));
    lhs.eq_point(rhs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unhex(s: &str) -> Vec<u8> {
        assert_eq!(s.len() % 2, 0);
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn rfc8032_official_vectors() {
        // RFC 8032 §7.1 TEST 1 (empty message)
        let sk1: [u8; 32] =
            unhex("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60")
                .try_into()
                .unwrap();
        let pk1: [u8; 32] =
            unhex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
                .try_into()
                .unwrap();
        let sig1: [u8; 64] = unhex(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155\
             5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
        )
        .try_into()
        .unwrap();
        assert_eq!(public_key_from_seed(&sk1), pk1);
        assert_eq!(sign(&sk1, b""), sig1);
        assert!(verify(&pk1, b"", &sig1));

        // RFC 8032 §7.1 TEST 2 (1-byte message 0x72)
        let sk2: [u8; 32] =
            unhex("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb")
                .try_into()
                .unwrap();
        let pk2: [u8; 32] =
            unhex("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c")
                .try_into()
                .unwrap();
        let sig2: [u8; 64] = unhex(
            "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da\
             085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
        )
        .try_into()
        .unwrap();
        assert_eq!(public_key_from_seed(&sk2), pk2);
        assert_eq!(sign(&sk2, &[0x72]), sig2);
        assert!(verify(&pk2, &[0x72], &sig2));

        // RFC 8032 §7.1 TEST 3 (2-byte message 0xaf82)
        let sk3: [u8; 32] =
            unhex("c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7")
                .try_into()
                .unwrap();
        let pk3: [u8; 32] =
            unhex("fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025")
                .try_into()
                .unwrap();
        let sig3: [u8; 64] = unhex(
            "6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac\
             18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a",
        )
        .try_into()
        .unwrap();
        assert_eq!(public_key_from_seed(&sk3), pk3);
        assert_eq!(sign(&sk3, &[0xaf, 0x82]), sig3);
        assert!(verify(&pk3, &[0xaf, 0x82], &sig3));

        // Flip any bit -> verification fails.
        let mut bad = sig3;
        bad[63] ^= 1;
        assert!(!verify(&pk3, &[0xaf, 0x82], &bad));
        assert!(!verify(&pk3, &[0xaf, 0x83], &sig3));
    }
}
