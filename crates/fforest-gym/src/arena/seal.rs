//! In-process type seal (`fforest-gym::arena::seal`, re-exported as
//! `fforest-gym::seal`; §27.7, BD-084, B3D-WP-02b-02).
//!
//! # Security Scope
//!
//! This type seal is an **in-process developer guard** only (ADR-GYM-04): it prevents
//! forestry library code in the main process from accidentally constructing a `SealKey`,
//! minting or opening `SealedTruth<T>`, or reading raw seed roots. The real adversarial
//! boundary is OS process/user isolation of `fforest-sealer` (INV-P1, BD-080).
//!
//! # Compile-Fail Doctests and Positive Compiling Twins
//!
//! Each `compile_fail` test is paired with a compiling positive twin so a syntax typo
//! can never make a negative test pass spuriously.
//!
//! ## 1. Cannot construct `SealKey` tuple struct from outside the crate
//!
//! ```compile_fail
//! use fforest_gym::seal::SealKey;
//! let _k = SealKey([0u8; 32]);
//! ```
//!
//! Positive twin (naming `SealKey` as an opaque reference compiles):
//!
//! ```
//! use fforest_gym::seal::SealKey;
//! fn accepts_opaque_key(_k: &SealKey) {}
//! let _f: fn(&SealKey) = accepts_opaque_key;
//! ```
//!
//! ## 2. Cannot call `SealedTruth::mint` from outside `fforest-gym::arena`
//!
//! ```compile_fail
//! use fforest_gym::seal::{SealKey, SealedTruth};
//! fn try_mint(k: &SealKey) {
//!     let _s = SealedTruth::mint(42u64, k);
//! }
//! ```
//!
//! Positive twin (naming `SealedTruth<u64>` in a signature compiles):
//!
//! ```
//! use fforest_gym::seal::SealedTruth;
//! fn accepts_opaque_truth(_t: &SealedTruth<u64>) {}
//! let _f: fn(&SealedTruth<u64>) = accepts_opaque_truth;
//! ```
//!
//! ## 3. Cannot construct `SealedTruth` via struct literal
//!
//! ```compile_fail
//! use fforest_gym::seal::SealedTruth;
//! let _s = SealedTruth { inner: 42u64, _seal: () };
//! ```
//!
//! Positive twin (referencing the type via `PhantomData` compiles):
//!
//! ```
//! use core::marker::PhantomData;
//! use fforest_gym::seal::SealedTruth;
//! let _p: PhantomData<SealedTruth<u64>> = PhantomData;
//! ```
//!
//! ## 4. Cannot call `SealedTruth::open` from outside `fforest-gym::arena`
//!
//! ```compile_fail
//! use fforest_gym::seal::{SealKey, SealedTruth};
//! fn try_open(t: &SealedTruth<u64>, k: &SealKey) {
//!     let _ = t.open(k);
//! }
//! ```
//!
//! Positive twin (`Debug` formatting compiles and never leaks inner bytes):
//!
//! ```
//! use fforest_gym::seal::{SealKey, SealedTruth};
//! fn fmt_redacted(t: &SealedTruth<u64>, k: &SealKey) -> (String, String) {
//!     (format!("{t:?}"), format!("{k:?}"))
//! }
//! let _f: fn(&SealedTruth<u64>, &SealKey) -> (String, String) = fmt_redacted;
//! ```
//!
//! ## 5. No public `seed_root` accessor or seed-taking harness constructor exists
//!
//! ```compile_fail
//! let _seed = fforest_gym::seal::seed_root();
//! ```
//!
//! Positive twin (`TranscriptEntry::Opened` exposes only a `Digest32` commitment):
//!
//! ```
//! use fforest_core::ids::{ClassCommitment, Digest32, FamilyDigest};
//! use fforest_gym::wire::TranscriptEntry;
//! let entry = TranscriptEntry::Opened {
//!     family: FamilyDigest(Digest32([1; 32])),
//!     classes: vec![ClassCommitment::new("class-a", Digest32([2; 32]))],
//!     seed_root: Digest32([3; 32]),
//! };
//! let commitment: Digest32 = match entry {
//!     TranscriptEntry::Opened { seed_root, .. } => seed_root,
//!     _ => unreachable!(),
//! };
//! assert_eq!(commitment, Digest32([3; 32]));
//! ```

use core::fmt;
use fforest_core::ids::Digest32;

const KEY_TAG_DOMAIN: &str = "FFOREST-GYM-SEAL-1/key-tag";
#[allow(dead_code)] // Consumed by BD-085 toy world and BD-084 arena tests.
const TRUTH_DERIVE_DOMAIN: &str = "FFOREST-GYM-SEAL-1/truth";
#[allow(dead_code)] // Consumed by BD-085 toy world and BD-084 arena tests.
const SEED_COMMIT_DOMAIN: &str = "FFOREST-GYM-SEAL-1/seed-commit";

/// 32-byte arena-private key governing [`SealedTruth`] minting and opening (§27.7).
///
/// Intentionally implements neither `Default`, `Clone`, `Copy`, nor any byte accessor.
/// `Debug` prints a constant redacted marker, and `Drop` overwrites the key bytes.
pub struct SealKey([u8; 32]);

#[allow(dead_code)] // Arena-private entry points for BD-085/BD-080; tested inside arena::seal::tests.
impl SealKey {
    /// Construct a `SealKey` from secret material held inside `fforest-gym::arena`.
    pub(in crate::arena) fn from_secret(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Key commitment tag used to bind a [`SealedTruth`] to the key that minted it.
    pub(in crate::arena) fn tag(&self) -> [u8; 32] {
        Digest32::derive(KEY_TAG_DOMAIN, &self.0).0
    }

    /// Public one-way commitment digest for a transcript's `Opened.seed_root` field.
    /// Depends on both secret key material and public seed so `seed_root` reveals no secret.
    pub(in crate::arena) fn commit_seed(&self, public_seed: u64) -> Digest32 {
        let mut buf = [0u8; 40];
        buf[..32].copy_from_slice(&self.0);
        buf[32..40].copy_from_slice(&public_seed.to_le_bytes());
        Digest32::derive(SEED_COMMIT_DOMAIN, &buf)
    }

    /// Arena-private truth derivation combining secret key material with a public seed and context.
    pub(in crate::arena) fn derive_truth_digest(
        &self,
        public_seed: u64,
        context: &[u8],
    ) -> Digest32 {
        let mut buf = Vec::with_capacity(40 + context.len());
        buf.extend_from_slice(&self.0);
        buf.extend_from_slice(&public_seed.to_le_bytes());
        buf.extend_from_slice(context);
        Digest32::derive(TRUTH_DERIVE_DOMAIN, &buf)
    }
}

impl fmt::Debug for SealKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SealKey(<redacted>)")
    }
}

impl Drop for SealKey {
    fn drop(&mut self) {
        // Safe zeroization under `#![forbid(unsafe_code)]`.
        self.0.fill(0);
    }
}

fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// Sealed truth wrapper whose inner value can only be minted or opened inside
/// `fforest-gym::arena` with the matching [`SealKey`] (§27.7).
pub struct SealedTruth<T> {
    inner: T,
    key_tag: [u8; 32],
    _seal: (),
}

#[allow(dead_code)] // Arena-private mint/open for BD-085/BD-080; tested inside arena::seal::tests.
impl<T> SealedTruth<T> {
    /// Wrap `inner` under `key` inside `fforest-gym::arena`.
    pub(in crate::arena) fn mint(inner: T, key: &SealKey) -> Self {
        Self {
            inner,
            key_tag: key.tag(),
            _seal: (),
        }
    }

    /// Open the sealed value inside `fforest-gym::arena` iff `key` matches the minting key.
    pub(in crate::arena) fn open<'a>(&'a self, key: &SealKey) -> Option<&'a T> {
        if ct_eq_32(&self.key_tag, &key.tag()) {
            Some(&self.inner)
        } else {
            None
        }
    }

    /// Consume the sealed wrapper and recover `T` inside `fforest-gym::arena` iff `key` matches.
    #[allow(dead_code)]
    pub(in crate::arena) fn into_inner(self, key: &SealKey) -> Option<T> {
        if ct_eq_32(&self.key_tag, &key.tag()) {
            Some(self.inner)
        } else {
            None
        }
    }
}

impl<T> fmt::Debug for SealedTruth<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SealedTruth(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{
        Budget, CampaignId, ConfirmationRequest, Disposition, Quote, QuoteBody, QuoteId, Receipt,
        ReceiptCore, SealerAttestation, SealerReply, SealerRequest, TranscriptEntry,
        TranscriptHead, TranscriptRoot, core_digest, encode_reply_frame, encode_request_frame,
        request_digest, transcript_next,
    };
    use fforest_core::authz::Signature;
    use fforest_core::ids::{
        ClassCommitment, ControllerDigest, Digest32, FamilyDigest, KeyId, PolicyDigest,
        TaskContractDigest,
    };
    use fforest_core::kernelctl::DeterminismClass;
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::time::ForestTime;
    use fforest_core::units::Ratio;
    use std::fs;
    use std::path::Path;

    fn contains_subslice(haystack: &[u8], needle: &[u8]) -> bool {
        if needle.is_empty() || needle.len() > haystack.len() {
            return false;
        }
        haystack.windows(needle.len()).any(|w| w == needle)
    }

    fn build_wire_artifacts(
        key: &SealKey,
        public_seed: u64,
        sealed_secret: &SealedTruth<Vec<u8>>,
    ) -> (Vec<Vec<u8>>, Digest32, Digest32) {
        let inner = sealed_secret.open(key).expect("matching key opens sealed truth");
        let sealed_detail = Digest32::derive("BD-084/sealed-detail", inner);
        let seed_root = key.commit_seed(public_seed);

        let campaign = CampaignId(Digest32::derive("BD-084/campaign", &public_seed.to_le_bytes()));
        let contract = TaskContractDigest(Digest32::derive("BD-084/contract", b"m0-seal"));
        let candidate = PolicyDigest(Digest32::derive("BD-084/policy", b"cand-01"));
        let budget = Budget {
            core_s: 600,
            clusters: 8,
            live_calls: 0,
            mem_mib: 1024,
        };
        let creq_pre = ConfirmationRequest {
            campaign,
            index: 1,
            candidate,
            budget,
            quote: QuoteId(Digest32([0xAA; 32])),
            contract,
            tighten: None,
        };
        let req_dig = request_digest(1001, &creq_pre);

        let entry_opened = TranscriptEntry::Opened {
            family: FamilyDigest(Digest32::derive("BD-084/family", b"toy-m0")),
            classes: vec![ClassCommitment::new(
                "class-a",
                Digest32::derive("BD-084/class-a", b"commitment"),
            )],
            seed_root,
        };
        let root_1 = transcript_next(&TranscriptRoot::ZERO, &entry_opened);

        let alpha = Ratio::new(1, 40).unwrap();
        let quote = Quote::from_body(QuoteBody {
            campaign,
            contract,
            request: req_dig,
            index: 1,
            alpha_i: alpha,
            n: vec![4, 4],
            cost: budget,
            head: root_1,
            expires_at: ForestTime::from_micros(1_780_003_600_000_000),
        });
        let creq = ConfirmationRequest {
            quote: quote.id,
            ..creq_pre
        };
        let entry_admitted = TranscriptEntry::Admitted {
            index: 1,
            request: req_dig,
            alpha_i: alpha,
            slots: 8,
        };
        let root_2 = transcript_next(&root_1, &entry_admitted);

        let core = ReceiptCore {
            request: req_dig,
            index: 1,
            disposition: Disposition::Promote,
            alpha_spent: alpha,
            family: FamilyDigest(Digest32::derive("BD-084/family", b"toy-m0")),
            executed: ControllerDigest(Digest32::derive("BD-084/ctrl", b"ctrl-01")),
            det: DeterminismClass::BitwisePortable,
            test_contract: contract,
            sealed_detail,
        };
        let entry_finalized = TranscriptEntry::Finalized {
            index: 1,
            core: core_digest(&core),
        };
        let root_3 = transcript_next(&root_2, &entry_finalized);
        let entry_closed = TranscriptEntry::Closed {
            retired_seed: seed_root,
        };
        let receipt = Receipt {
            core,
            transcript: root_3,
            sealer: SealerAttestation {
                key: KeyId(Digest32::derive("BD-084/attest-key", b"pub")),
                sig: Signature([0x55; 64]),
                released_at: ForestTime::from_micros(1_780_007_200_000_000),
            },
        };
        let head = TranscriptHead {
            root: root_3,
            entries: 3,
            sig: Signature([0x66; 64]),
        };

        let payloads = vec![
            creq.to_canonical(),
            quote.to_canonical(),
            receipt.core.to_canonical(),
            receipt.to_canonical(),
            entry_opened.to_canonical(),
            entry_admitted.to_canonical(),
            entry_finalized.to_canonical(),
            entry_closed.to_canonical(),
            head.to_canonical(),
            encode_request_frame(&SealerRequest::Commit(creq)).unwrap(),
            encode_reply_frame(&SealerReply::Estimate(quote)).unwrap(),
            encode_reply_frame(&SealerReply::Receipt(receipt)).unwrap(),
            encode_reply_frame(&SealerReply::Status(head)).unwrap(),
        ];
        (payloads, sealed_detail, seed_root)
    }

    #[test]
    fn open_inside_arena_roundtrip() {
        let key = SealKey::from_secret([0xA5; 32]);
        let wrong_key = SealKey::from_secret([0x5A; 32]);
        let truth = SealedTruth::mint(vec![1u8, 2, 3, 4, 5], &key);
        assert_eq!(truth.open(&key), Some(&vec![1u8, 2, 3, 4, 5]));
        assert_eq!(truth.open(&wrong_key), None);
        assert_eq!(truth.into_inner(&key), Some(vec![1u8, 2, 3, 4, 5]));
    }

    #[test]
    fn no_debug_leak() {
        let key_bytes = [
            0xDE, 0xAD, 0xBE, 0xEF, 0xCA, 0xFE, 0xBA, 0xBE, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66,
            0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, 0x01, 0x02, 0x03, 0x04, 0x05,
            0x06, 0x07, 0x08, 0x09,
        ];
        let key = SealKey::from_secret(key_bytes);
        let secret_payload = "CANARY-SECRET-STAND-YIELD-9918273645".to_owned();
        let sealed = SealedTruth::mint(secret_payload.clone(), &key);

        let key_dbg = format!("{key:?}");
        let key_pretty = format!("{key:#?}");
        let truth_dbg = format!("{sealed:?}");
        let truth_pretty = format!("{sealed:#?}");

        assert_eq!(key_dbg, "SealKey(<redacted>)");
        assert_eq!(key_pretty, "SealKey(<redacted>)");
        assert_eq!(truth_dbg, "SealedTruth(<redacted>)");
        assert_eq!(truth_pretty, "SealedTruth(<redacted>)");
        assert!(!truth_dbg.contains(&secret_payload));
        assert!(!truth_dbg.contains("CANARY"));
        assert!(!key_dbg.contains("222")); // 0xDE decimal
        assert!(!key_dbg.contains("de"));
    }

    #[test]
    fn same_seed_intrusion_fails() {
        let sealer_secret = [0x3C; 32];
        let key = SealKey::from_secret(sealer_secret);
        let public_seed: u64 = 0x0123_4567_89AB_CDEF;
        let ctx = b"toy-world-stand-truth";
        let sealed_truth = SealedTruth::mint(key.derive_truth_digest(public_seed, ctx), &key);
        let expected_digest = *sealed_truth.open(&key).unwrap();

        // Attacker knows the EXACT public seed `public_seed`, the domain strings,
        // and every public deterministic primitive (BLAKE3, Philox, zero/guessed keys).
        let mut outside_guesses = Vec::new();
        outside_guesses.push(Digest32::derive(TRUTH_DERIVE_DOMAIN, &public_seed.to_le_bytes()));
        let mut with_ctx = public_seed.to_le_bytes().to_vec();
        with_ctx.extend_from_slice(ctx);
        outside_guesses.push(Digest32::derive(TRUTH_DERIVE_DOMAIN, &with_ctx));

        // Attacker tries zero key and public-seed-derived key material.
        for fake_secret in [
            [0u8; 32],
            Digest32::derive("public-seed", &public_seed.to_le_bytes()).0,
            key.commit_seed(public_seed).0, // even using the public transcript `seed_root`!
        ] {
            let mut buf = Vec::with_capacity(40 + ctx.len());
            buf.extend_from_slice(&fake_secret);
            buf.extend_from_slice(&public_seed.to_le_bytes());
            buf.extend_from_slice(ctx);
            outside_guesses.push(Digest32::derive(TRUTH_DERIVE_DOMAIN, &buf));
        }

        // Attacker tries direct Philox stream expansion from the same public seed.
        let lo = public_seed as u32;
        let hi = (public_seed >> 32) as u32;
        let p0 = philox4x32_10([0, 0, 0, 0], [lo, hi]);
        let p1 = philox4x32_10([1, 0, 0, 0], [lo, hi]);
        let mut philox_bytes = [0u8; 32];
        for (idx, word) in p0.into_iter().chain(p1).enumerate() {
            philox_bytes[idx * 4..(idx + 1) * 4].copy_from_slice(&word.to_le_bytes());
        }
        outside_guesses.push(Digest32(philox_bytes));

        for guess in outside_guesses {
            assert_ne!(
                guess, expected_digest,
                "outside code with identical public seed must never recover sealed truth"
            );
        }
    }

    #[test]
    fn neighbour_seed_intrusion_fails() {
        let key = SealKey::from_secret([0x7E; 32]);
        let s: u64 = 42_000_000;
        let ctx = b"toy-world-stand-truth";
        let d_exact = key.derive_truth_digest(s, ctx);
        let d_plus = key.derive_truth_digest(s.wrapping_add(1), ctx);
        let d_minus = key.derive_truth_digest(s.wrapping_sub(1), ctx);
        assert_ne!(d_exact, d_plus);
        assert_ne!(d_exact, d_minus);
        assert_ne!(d_plus, d_minus);
    }

    #[test]
    fn quote_receipt_bytes_carry_no_secret() {
        let key_bytes = [
            0x91, 0x82, 0x73, 0x64, 0x55, 0x46, 0x37, 0x28, 0x19, 0x0A, 0xBC, 0xCD, 0xDE, 0xEF,
            0xF0, 0x12, 0x23, 0x34, 0x45, 0x56, 0x67, 0x78, 0x89, 0x9A, 0xAB, 0xBC, 0xCD, 0xDE,
            0xEF, 0xFA, 0x0B, 0x1C,
        ];
        let key = SealKey::from_secret(key_bytes);
        let secret_inner = b"SEALED-TRUTH-CANARY-BYTES-0123456789ABCDEF".to_vec();
        let sealed = SealedTruth::mint(secret_inner.clone(), &key);

        let (payloads, sealed_detail, seed_root) = build_wire_artifacts(&key, 777, &sealed);
        // Digest commitments never equal raw key or raw inner bytes.
        assert_ne!(seed_root.0, key_bytes);
        assert_ne!(sealed_detail.0, key_bytes);
        assert!(!contains_subslice(&sealed_detail.0, &secret_inner[..16]));
        assert!(!contains_subslice(&seed_root.0, &key_bytes[..16]));

        for bytes in &payloads {
            assert!(
                !contains_subslice(bytes, &key_bytes),
                "wire bytes must not contain SealKey"
            );
            assert!(
                !contains_subslice(bytes, &key_bytes[..8]),
                "wire bytes must not contain SealKey prefix"
            );
            assert!(
                !contains_subslice(bytes, &secret_inner),
                "wire bytes must not contain sealed inner bytes"
            );
            assert!(
                !contains_subslice(bytes, &secret_inner[..12]),
                "wire bytes must not contain sealed inner prefix"
            );
        }
    }

    #[test]
    fn prop_no_secret_in_wire() {
        for case in 0u32..256 {
            let w0 = philox4x32_10([case, 0, 0, 1], [0x5E41_0084, 0xC0DE_BEEF]);
            let w1 = philox4x32_10([case, 1, 0, 1], [0x5E41_0084, 0xC0DE_BEEF]);
            let mut key_bytes = [0u8; 32];
            for (i, w) in w0.into_iter().chain(w1).enumerate() {
                key_bytes[i * 4..(i + 1) * 4].copy_from_slice(&w.to_le_bytes());
            }

            let s0 = philox4x32_10([case, 0, 0, 2], [0x5E41_0084, 0xC0DE_BEEF]);
            let s1 = philox4x32_10([case, 1, 0, 2], [0x5E41_0084, 0xC0DE_BEEF]);
            let mut secret_bytes = Vec::with_capacity(32);
            for w in s0.into_iter().chain(s1) {
                secret_bytes.extend_from_slice(&w.to_le_bytes());
            }

            let key = SealKey::from_secret(key_bytes);
            let sealed = SealedTruth::mint(secret_bytes.clone(), &key);
            let (payloads, _, _) = build_wire_artifacts(&key, u64::from(case) + 1, &sealed);

            for bytes in &payloads {
                assert!(
                    !contains_subslice(bytes, &key_bytes),
                    "case {case}: key leaked into wire bytes"
                );
                assert!(
                    !contains_subslice(bytes, &secret_bytes),
                    "case {case}: secret payload leaked into wire bytes"
                );
            }
        }
    }

    fn collect_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }

    #[test]
    fn public_api_scan() {
        let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        collect_rs_files(&src_dir, &mut files);
        assert!(!files.is_empty());

        for file in files {
            let text = fs::read_to_string(&file).unwrap();
            for (lineno, raw_line) in text.lines().enumerate() {
                let line = raw_line.trim();
                // Skip comments and doc-test examples.
                if line.starts_with("//") {
                    continue;
                }
                // Check unrestricted `pub fn` items (NOT `pub(in ...)` / `pub(crate)`).
                if let Some(rest) = line.strip_prefix("pub fn ") {
                    let fn_name = rest.split(['(', '<', ' ']).next().unwrap_or("");
                    assert_ne!(
                        fn_name, "mint",
                        "{}:{}: public mint is forbidden",
                        file.display(),
                        lineno + 1
                    );
                    assert_ne!(
                        fn_name, "open",
                        "{}:{}: public open is forbidden",
                        file.display(),
                        lineno + 1
                    );
                    assert_ne!(
                        fn_name, "seed_root",
                        "{}:{}: public seed_root accessor is forbidden",
                        file.display(),
                        lineno + 1
                    );
                    assert!(
                        !rest.contains("-> SealKey") && !rest.contains("-> SealedTruth"),
                        "{}:{}: public function must not return SealKey or SealedTruth",
                        file.display(),
                        lineno + 1
                    );
                }
            }
        }
    }

    #[test]
    fn bin_uses_public_entry_points() {
        let bin_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin");
        let mut files = Vec::new();
        collect_rs_files(&bin_dir, &mut files);
        for file in files {
            let text = fs::read_to_string(&file).unwrap();
            for (lineno, raw_line) in text.lines().enumerate() {
                let line = raw_line.trim();
                if line.starts_with("//") {
                    continue;
                }
                assert!(
                    !line.contains("SealedTruth::mint") && !line.contains(".open("),
                    "{}:{}: bin target must never call mint or open",
                    file.display(),
                    lineno + 1
                );
            }
        }
    }
}
