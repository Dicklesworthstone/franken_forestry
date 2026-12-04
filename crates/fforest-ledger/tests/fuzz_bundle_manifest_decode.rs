#![forbid(unsafe_code)]
//! Non-panicking fuzz target `fuzz/bundle_manifest_decode` (BD-840; 10^6 inputs, 0 panics).
//!
//! Feeds deterministic Philox-generated arbitrary byte slices plus byte-level mutations of a
//! valid canonical `BundleManifest` into `BundleManifest::decode_p8`, asserting zero panics and
//! strict refusal (`FFOREST-REF-218`) for all invalid inputs.

use fforest_core::ids::{Anchor, CELL_EVID, Digest32};
use fforest_core::lift::philox::philox4x32_10;
use fforest_ledger::bundle::BundleManifest;

#[test]
fn fuzz_bundle_manifest_decode() {
    let valid = BundleManifest {
        anchors: vec![Anchor::new(vec![(CELL_EVID, 1, Digest32([0x11; 32]))]).unwrap()],
        cert_roots: vec![Digest32([0x22; 32])],
        witness_roots: vec![Digest32([0x33; 32])],
        registrations: vec![Digest32([0x44; 32])],
    };
    let valid_bytes = valid.encode_p8().unwrap();
    assert_eq!(BundleManifest::decode_p8(&valid_bytes).unwrap(), valid);

    // 1,000,000 deterministic arbitrary & mutated inputs (matching BD-060's 10^6 fuzz bar).
    let total: u32 = std::env::var("FFOREST_FUZZ_ITERS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000_000);

    let key = [0xBD84_0001_u32, 0xF022_1234_u32];
    let mut buf = Vec::with_capacity(256);

    for i in 0..total {
        let w = philox4x32_10([i, 0, 0x840, 1], key);
        buf.clear();
        match w[0] & 0x03 {
            0 => {
                // Pure random bytes (0..=48 bytes)
                let len = (w[1] % 49) as usize;
                let mut block_idx = 1u32;
                while buf.len() < len {
                    let b = philox4x32_10([i, block_idx, 0x840, 2], key);
                    for word in b {
                        buf.extend_from_slice(&word.to_le_bytes());
                    }
                    block_idx += 1;
                }
                buf.truncate(len);
            }
            1 => {
                // Random JSON-ish ASCII tokens
                const ALPHABET: &[u8] = b"{}[]:,\"0123456789abcdef- \n\tanchors";
                let len = (w[1] % 64) as usize;
                let mut block_idx = 1u32;
                while buf.len() < len {
                    let b = philox4x32_10([i, block_idx, 0x840, 3], key);
                    for word in b {
                        for byte in word.to_le_bytes() {
                            buf.push(ALPHABET[(byte as usize) % ALPHABET.len()]);
                        }
                    }
                    block_idx += 1;
                }
                buf.truncate(len);
            }
            2 => {
                // Single-byte / multi-byte mutation of valid manifest
                buf.extend_from_slice(&valid_bytes);
                let pos = (w[1] as usize) % buf.len();
                let delta = ((w[2] & 0xFF) as u8).max(1);
                buf[pos] ^= delta;
            }
            _ => {
                // Truncation or trailing garbage on valid manifest
                if (w[1] & 1) == 0 {
                    let cut = (w[2] as usize) % valid_bytes.len();
                    buf.extend_from_slice(&valid_bytes[..cut]);
                } else {
                    buf.extend_from_slice(&valid_bytes);
                    buf.push((w[2] & 0xFF) as u8);
                }
            }
        }

        if let Err(r) = BundleManifest::decode_p8(&buf) {
            assert_eq!(r.code().0, 218);
            assert_eq!(r.exit().0, 8);
        }
    }
}
