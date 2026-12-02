//! Provenance: frankensim crates/fs-rand/src/qmc.rs @ f2cc89fb856c8a187c5ff93f786ab399ffb9fa87
//! Licence: LICENSE sha256 32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509
//! Changes: registries/lifts.toml L-06
//! Excluded: 1–29, 32–46, 218–972
/// Maximum embedded dimension of the v1 table.
pub const MAX_SOBOL_DIM: usize = 10;
/// Joe–Kuo D6 head: (s = degree, a = coefficient bits, m = initial values).
/// Dimension 1 is the van der Corput sequence (handled specially).
const JOE_KUO: [(u32, u32, &[u32]); 9] = [
    (1, 0, &[1]),
    (2, 1, &[1, 3]),
    (3, 1, &[1, 3, 1]),
    (3, 2, &[1, 1, 1]),
    (4, 1, &[1, 1, 3, 3]),
    (4, 4, &[1, 3, 5, 13]),
    (5, 2, &[1, 1, 5, 5, 17]),
    (5, 4, &[1, 1, 5, 5, 5]),
    (5, 7, &[1, 1, 7, 11, 19]),
];

const BITS: u32 = 32;

/// A Sobol' generator over `dim` dimensions with optional Owen scrambling.
#[derive(Debug, Clone)]
pub struct Sobol {
    /// Direction vectors: `v[d][k]` for dimension d, bit k (as 32-bit
    /// binary fractions).
    directions: Vec<[u32; BITS as usize]>,
    /// Owen scrambling seed; `None` = unscrambled net.
    scramble: Option<u64>,
}

impl Sobol {
    /// Unscrambled Sobol' sequence in `dim` dimensions (1..=[`MAX_SOBOL_DIM`]).
    ///
    /// # Panics
    /// If `dim` is 0 or exceeds the embedded table, or if the table violates
    /// the direction-number preconditions (a corrupted table must fail
    /// LOUDLY, not generate a subtly broken net).
    #[must_use]
    pub fn new(dim: usize) -> Sobol {
        assert!(
            (1..=MAX_SOBOL_DIM).contains(&dim),
            "dim {dim} outside 1..={MAX_SOBOL_DIM} (embedded Joe-Kuo head; larger tables are a \
             recorded follow-up)"
        );
        let mut directions = Vec::with_capacity(dim);
        // Dimension 1: van der Corput — v_k = 2^(31-k).
        let mut v0 = [0u32; BITS as usize];
        for (k, v) in v0.iter_mut().enumerate() {
            *v = 1 << (31 - k);
        }
        directions.push(v0);
        for d in 1..dim {
            let (s, a, m) = JOE_KUO[d - 1];
            let s = s as usize;
            for (k, &mk) in m.iter().enumerate() {
                assert!(mk % 2 == 1, "dim {}: m[{k}]={mk} must be odd", d + 1);
                assert!(
                    mk < (2 << k),
                    "dim {}: m[{k}]={mk} must be < 2^{}",
                    d + 1,
                    k + 1
                );
            }
            let mut v = [0u32; BITS as usize];
            for k in 0..BITS as usize {
                if k < s {
                    v[k] = m[k] << (31 - k);
                } else {
                    // Recurrence: v_k = v_{k-s} ^ (v_{k-s} >> s) ^ Σ a_i v_{k-i}.
                    let mut val = v[k - s] ^ (v[k - s] >> s);
                    for i in 1..s {
                        if (a >> (s - 1 - i)) & 1 == 1 {
                            val ^= v[k - i];
                        }
                    }
                    v[k] = val;
                }
            }
            directions.push(v);
        }
        Sobol {
            directions,
            scramble: None,
        }
    }

    /// Owen-scrambled variant (nested uniform scrambling, seed-replayable).
    #[must_use]
    pub fn scrambled(dim: usize, seed: u64) -> Sobol {
        let mut s = Sobol::new(dim);
        s.scramble = Some(seed);
        s
    }

    /// Number of dimensions.
    #[must_use]
    pub fn dim(&self) -> usize {
        self.directions.len()
    }

    /// The n-th point (RANDOM ACCESS; n up to 2³² − 1): Gray-code XOR of
    /// direction vectors, then optional Owen scrambling, then the [0,1)
    /// float ladder.
    pub fn point(&self, n: u32, out: &mut [f64]) {
        assert_eq!(out.len(), self.dim(), "output slice must match dim");
        self.point_with_optional_owen_scramble(n, out, self.scramble);
    }

    /// Evaluate the `n`-th point with one caller-selected Owen scramble.
    ///
    /// This deliberately uses the generator's immutable direction table but
    /// overrides its configured scramble. It lets a consumer assign an
    /// independent nested-uniform scramble to each logical integration block
    /// without rebuilding or reallocating the same direction numbers. For a
    /// fixed `seed`, the result is bit-identical to
    /// `Sobol::scrambled(self.dim(), seed).point(n, out)`.
    pub fn point_with_owen_scramble(&self, n: u32, out: &mut [f64], seed: u64) {
        assert_eq!(out.len(), self.dim(), "output slice must match dim");
        self.point_with_optional_owen_scramble(n, out, Some(seed));
    }

    fn point_with_optional_owen_scramble(&self, n: u32, out: &mut [f64], scramble: Option<u64>) {
        let gray = n ^ (n >> 1);
        for (d, slot) in out.iter_mut().enumerate() {
            let mut x = 0u32;
            for k in 0..BITS {
                if (gray >> k) & 1 == 1 {
                    x ^= self.directions[d][k as usize];
                }
            }
            if let Some(seed) = scramble {
                x = owen_scramble(x, seed, d as u32);
            }
            // x / 2^32: exact ladder into [0, 1).
            *slot = f64::from(x) / 4_294_967_296.0;
        }
    }

    /// Convenience: materialize the first `n` points row-major.
    #[must_use]
    pub fn points(&self, n: u32) -> Vec<f64> {
        let d = self.dim();
        let mut out = vec![0.0; n as usize * d];
        for i in 0..n {
            let start = i as usize * d;
            self.point(i, &mut out[start..start + d]);
        }
        out
    }
}

/// TRUE nested-uniform (Owen) scrambling of a 32-bit digit string: bit b's
/// flip decision is an independent Bernoulli(1/2) determined by the PREFIX
/// (bits above b) — a random binary tree, lazily derived from Philox with
/// counter = (bit index, prefix value), key = (seed, dimension). Determinism
/// and random access come free; no tree is ever stored.
fn owen_scramble(x: u32, seed: u64, dim: u32) -> u32 {
    let mut y = 0u32;
    for b in 0..BITS {
        // Prefix = the bits ABOVE position b (b=31 is the most significant).
        let bit_pos = 31 - b; // process MSB first
        let prefix = if b == 0 { 0 } else { x >> (bit_pos + 1) };
        // Counter encodes (level, prefix) — unique per tree node.
        let idx = (u64::from(b) << 32) | u64::from(prefix);
        let flip = crate::lift::philox::philox4x32_10([idx as u32, (idx >> 32) as u32, dim, 0x0E11], [seed as u32, (seed >> 32) as u32])[0] & 1;
        let bit = ((x >> bit_pos) & 1) ^ flip;
        y |= bit << bit_pos;
    }
    y
}
