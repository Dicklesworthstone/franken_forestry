//! Test-only helpers shared by the primitive known-answer tests.

/// splitmix64.
pub fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Seed of the 10^4 random known-answer inputs (BD-007): splitmix64 from 0x00FF_0007; input i has length
/// `next % 4097` and bytes from successive `next()` values, little-endian. Generated identically by the Python
/// script that produced the `shasum -a 256` and `b3sum` (1.8.7) reference chains.
pub const RANDOM_SEED: u64 = 0x00FF_0007;

pub fn random_inputs() -> Vec<Vec<u8>> {
    let mut state = RANDOM_SEED;
    (0..10_000)
        .map(|_| {
            let n = (splitmix(&mut state) % 4097) as usize;
            let mut buf = Vec::with_capacity(n + 8);
            while buf.len() < n {
                buf.extend_from_slice(&splitmix(&mut state).to_le_bytes());
            }
            buf.truncate(n);
            buf
        })
        .collect()
}

/// SHA-256 hex of the concatenated `"<hex>\n"` lines: one value standing for 10^4 reference digests.
pub fn chain(hexes: impl Iterator<Item = String>) -> String {
    let mut text = String::new();
    for h in hexes {
        text.push_str(&h);
        text.push('\n');
    }
    crate::sha256::hex(text.as_bytes())
}
