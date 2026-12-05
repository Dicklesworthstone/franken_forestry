//! Never-panic mutated-byte corpus tests for FMT-CLAIM-1/2 (BD-044).
//!
//! Covers:
//! 1. Every single-bit flip across every golden.
//! 2. Every prefix truncation across every golden.
//! 3. One appended byte (`0x00`, `0x7F`, `0xFF`) across every golden.
//! 4. 100,000 Philox multi-byte mutations (1–8 byte overwrites, insertions,
//!    or deletions).
//! 5. Deterministic 1,000-entry corpus checked in under
//!    `crates/fforest-claim/tests/fixtures/claim_codec/mutated/`.

use super::props::{Rng, prop_code_table};
use super::tests::all_golden_vectors;
use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn assert_decode_never_panics(kind: &str, bytes: &[u8], table: &CodeClassTable) {
    let outcome = catch_unwind(AssertUnwindSafe(|| match kind {
        "claim" => decode_with_table(bytes, table).map(|_| ()),
        "qtyspec" => decode_qty_spec(bytes).map(|_| ()),
        "validitybox" => decode_validity_box(bytes).map(|_| ()),
        "principal" => decode_principal(bytes).map(|_| ()),
        "distspec" => decode_dist_spec(bytes).map(|_| ()),
        "world" => decode_world_kind(bytes).map(|_| ()),
        "provnode" => decode_provenance_node(bytes).map(|_| ()),
        _ => decode_with_table(bytes, table).map(|_| ()),
    }));
    let res = outcome.expect("codec decoder must never panic on arbitrary bytes");
    if let Err(refusal) = res {
        assert_eq!(
            refusal.code().0,
            218,
            "malformed bytes must refuse 218, got {}",
            refusal.code()
        );
    }
}

pub(super) fn mutate_bytes(rng: &mut Rng, src: &[u8]) -> Vec<u8> {
    let mut buf = src.to_vec();
    let ops = ((rng.next_u64() % 8) + 1) as usize; // 1..=8 mutations
    for _ in 0..ops {
        let mode = rng.next_u64() % 3;
        match mode {
            0 if !buf.is_empty() => {
                // Overwrite 1 random byte.
                let idx = (rng.next_u64() as usize) % buf.len();
                let val = (rng.next_u64() & 0xFF) as u8;
                buf[idx] = val;
            }
            1 => {
                // Insert 1 random byte.
                let idx = (rng.next_u64() as usize) % (buf.len() + 1);
                let val = (rng.next_u64() & 0xFF) as u8;
                buf.insert(idx, val);
            }
            _ if !buf.is_empty() => {
                // Delete 1 random byte.
                let idx = (rng.next_u64() as usize) % buf.len();
                buf.remove(idx);
            }
            _ => {
                buf.push((rng.next_u64() & 0xFF) as u8);
            }
        }
    }
    buf
}

pub(super) fn generate_mutated_corpus(count: usize) -> Vec<Vec<u8>> {
    let claim_goldens: Vec<Vec<u8>> = all_golden_vectors()
        .into_iter()
        .filter(|(_, kind, _)| *kind == "claim")
        .map(|(_, _, b)| b)
        .collect();
    let mut rng = Rng::from_domain("WP01-TEST/claim-codec", 1);
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let base = &claim_goldens[(rng.next_u64() as usize) % claim_goldens.len()];
        out.push(mutate_bytes(&mut rng, base));
    }
    out
}

#[test]
fn single_bit_truncation_and_append_never_panic() {
    let table = prop_code_table();
    for (_name, kind, golden) in all_golden_vectors() {
        // Every single-bit flip.
        let mut flipped = golden.clone();
        for byte_idx in 0..golden.len() {
            for bit in 0..8u8 {
                flipped[byte_idx] ^= 1 << bit;
                assert_decode_never_panics(kind, &flipped, &table);
                flipped[byte_idx] ^= 1 << bit;
            }
        }
        // Every prefix truncation (0..golden.len()).
        for prefix_len in 0..golden.len() {
            assert_decode_never_panics(kind, &golden[..prefix_len], &table);
        }
        // One appended byte of 0x00, 0x7F, 0xFF.
        for extra in [0x00u8, 0x7F, 0xFF] {
            let mut appended = golden.clone();
            appended.push(extra);
            let res = catch_unwind(AssertUnwindSafe(|| match kind {
                "claim" => decode_with_table(&appended, &table).map(|_| ()),
                "qtyspec" => decode_qty_spec(&appended).map(|_| ()),
                "validitybox" => decode_validity_box(&appended).map(|_| ()),
                "principal" => decode_principal(&appended).map(|_| ()),
                "distspec" => decode_dist_spec(&appended).map(|_| ()),
                "world" => decode_world_kind(&appended).map(|_| ()),
                "provnode" => decode_provenance_node(&appended).map(|_| ()),
                _ => unreachable!(),
            }))
            .expect("appended byte decode must never panic");
            assert_eq!(res.unwrap_err().code().0, 218);
        }
    }
}

#[test]
fn philox_100k_mutations_never_panic() {
    let table = prop_code_table();
    let goldens = all_golden_vectors();
    let mut rng = Rng::from_domain("WP01-TEST/claim-codec", 2);
    for _ in 0..100_000 {
        let (_, kind, base) = &goldens[(rng.next_u64() as usize) % goldens.len()];
        let mutated = mutate_bytes(&mut rng, base);
        assert_decode_never_panics(kind, &mutated, &table);
    }
}

#[test]
fn checked_in_mutated_corpus_matches_sha256_and_never_panics() {
    use fforest_core::canonical::{self, Value};
    use fforest_core::sha256::sha256;

    const CORPUS: &str =
        include_str!("../../../tests/fixtures/claim_codec/mutated/corpus.ndjson");
    const SUMS: &str =
        include_str!("../../../tests/fixtures/claim_codec/mutated/SHA256SUMS");

    let (want_sha, fname) = SUMS
        .trim()
        .split_once("  ")
        .expect("mutated SHA256SUMS format");
    assert_eq!(fname, "corpus.ndjson");
    assert_eq!(sha256(CORPUS.as_bytes()).to_string(), want_sha);

    let table = prop_code_table();
    let expected = generate_mutated_corpus(1_000);
    let lines: Vec<&str> = CORPUS.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 1_000);

    for (idx, (line, exp_bytes)) in lines.iter().zip(expected.iter()).enumerate() {
        let v = canonical::decode(line.as_bytes()).unwrap();
        let h = v.get("hex").and_then(Value::as_str).unwrap();
        let sha = v.get("sha256").and_then(Value::as_str).unwrap();
        let mut raw = Vec::with_capacity(h.len() / 2);
        for pair in h.as_bytes().as_chunks::<2>().0 {
            let nibble = |b: u8| match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                _ => panic!("bad hex"),
            };
            raw.push((nibble(pair[0]) << 4) | nibble(pair[1]));
        }
        assert_eq!(&raw, exp_bytes, "corpus drift at index {idx}");
        assert_eq!(sha256(&raw).to_string(), sha);
        assert_decode_never_panics("claim", &raw, &table);
    }
}
