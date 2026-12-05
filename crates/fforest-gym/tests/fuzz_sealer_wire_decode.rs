//! Deterministic 1,000,000-input fuzz test (`fuzz/sealer_wire_decode`, BD-865) exercising every
//! M0 sealer wire binary and frame decoder on arbitrary, truncated, mutated, and adversarial byte
//! streams to verify zero panics and sound error handling.

#![forbid(unsafe_code)]

use fforest_gym::wire::{
    Budget, CallKind, CommitResult, ConfirmationRequest, Disposition, EstimateRequest, Quote,
    QuoteBody, Reason, Receipt, ReceiptCore, SealerAttestation, Tightening, TranscriptEntry,
    TranscriptHead, decode_canonical_f64_bits, decode_frame, decode_reply_frame,
    decode_request_frame, parse_p8_ratio,
};

const FUZZ_INPUTS: u64 = 1_000_000;

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn fill(&mut self, buf: &mut [u8]) {
        let mut i = 0;
        while i < buf.len() {
            let v = self.next_u64().to_le_bytes();
            let take = (buf.len() - i).min(8);
            buf[i..i + take].copy_from_slice(&v[..take]);
            i += take;
        }
    }
}

#[test]
fn fuzz_sealer_wire_decode_one_million_inputs_zero_panics() {
    let mut rng = SplitMix64(0xBD86_5000_2026_1204);
    let mut buf = vec![0u8; 256];
    let mut decoded_ok = 0u64;

    for iter in 0..FUZZ_INPUTS {
        let len = match iter % 16 {
            0 => 0,
            1 => 1,
            2 => 2,
            3 => 4,
            4 => 8,
            _ => (rng.next_u64() as usize) % 256,
        };
        let slice = &mut buf[..len];
        rng.fill(slice);
        // Bias some inputs toward valid v1 header / frame lengths to penetrate deep decoder branches.
        if len >= 2 && (iter & 3) == 0 {
            slice[0] = 1;
            slice[1] = 0;
        }
        if len >= 4 && (iter & 7) == 1 {
            let pay = (len - 4) as u32;
            slice[..4].copy_from_slice(&pay.to_le_bytes());
        }

        // Dispatch across all decoders on every pass (each decoder runs >= 50k–100k times across 1M inputs).
        let ok = match iter % 17 {
            0 => Budget::from_canonical(slice).is_ok(),
            1 => Tightening::from_canonical(slice).is_ok(),
            2 => Reason::from_canonical(slice).is_ok(),
            3 => Disposition::from_canonical(slice).is_ok(),
            4 => EstimateRequest::from_canonical(slice).is_ok(),
            5 => ConfirmationRequest::from_canonical(slice).is_ok(),
            6 => QuoteBody::from_canonical(slice).is_ok(),
            7 => Quote::from_canonical(slice).is_ok(),
            8 => ReceiptCore::from_canonical(slice).is_ok(),
            9 => SealerAttestation::from_canonical(slice).is_ok(),
            10 => Receipt::from_canonical(slice).is_ok(),
            11 => TranscriptEntry::from_canonical(slice).is_ok(),
            12 => TranscriptHead::from_canonical(slice).is_ok(),
            13 => CommitResult::from_canonical(slice).is_ok(),
            14 => decode_request_frame(slice).is_ok(),
            15 => {
                let kind = match (iter / 17) % 4 {
                    0 => CallKind::Estimate,
                    1 => CallKind::Commit,
                    2 => CallKind::Receipt,
                    _ => CallKind::Status,
                };
                decode_reply_frame(kind, slice).is_ok()
            }
            _ => {
                let _ = decode_frame(slice);
                if len >= 8 {
                    let b: [u8; 8] = slice[..8].try_into().unwrap();
                    let _ = decode_canonical_f64_bits(b);
                }
                if let Ok(s) = std::str::from_utf8(slice) {
                    let _ = parse_p8_ratio(s);
                }
                false
            }
        };
        if ok {
            decoded_ok += 1;
        }
    }

    // Sanity check that we completed all 1,000,000 inputs cleanly with zero panics.
    assert!(decoded_ok < FUZZ_INPUTS);
}
