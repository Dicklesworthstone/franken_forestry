//! Complete BD-865 unit and property test suite for `fforest-gym::wire` M0 sealer socket wire.

#[path = "ed25519_test.rs"]
mod ed25519_test;

use super::*;
use fforest_core::authz::Signature;
use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::{
    ClaimId, ClassCommitment, CodeId, ControllerDigest, Digest32, FamilyDigest, KeyId,
    PolicyDigest, TaskContractDigest,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::money::{FaUnitRef, Money, MoneyBasisId};
use fforest_core::refusal::{REF_110, REF_218, Refusal, RefusalCode};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;

const GOLDEN_PRINCIPAL: u32 = 1001;
const CAMPAIGN_SEED: [u8; 32] = [0x41; 32];
const ATTEST_SEED: [u8; 32] = [0x52; 32];

fn golden_bytes_digest(bytes: &[u8]) -> String {
    Digest32::derive("FMT-SEALER-WIRE-1/golden", bytes).to_hex()
}

fn d(label: &'static str) -> Digest32 {
    Digest32::derive("BD-865/test", label.as_bytes())
}

fn usd(mantissa: i128) -> Money {
    Money {
        unit: FaUnitRef {
            code: "USD".to_owned(),
            version: 1,
        },
        basis: MoneyBasisId(d("money-basis")),
        mantissa,
    }
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_u32(&mut self) -> u32 {
        self.next_u64() as u32
    }

    fn next_digest(&mut self) -> Digest32 {
        let mut out = [0u8; 32];
        for chunk in out.as_chunks_mut::<8>().0 {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        Digest32(out)
    }

    fn next_ratio(&mut self) -> Ratio {
        let num = ((self.next_u64() % 2001) as i64) - 1000;
        let den = ((self.next_u64() % 500) as i64) + 1;
        Ratio::new(num, den).unwrap()
    }

    fn next_budget(&mut self) -> Budget {
        Budget {
            core_s: self.next_u64() % 100_000,
            clusters: (self.next_u32() % 512) + 1,
            live_calls: self.next_u32() % 64,
            mem_mib: (self.next_u32() % 65_536) + 64,
        }
    }

    fn next_tightening(&mut self) -> Option<Tightening> {
        match self.next_u64() % 3 {
            0 => None,
            1 => Some(Tightening {
                min_effect: None,
                ni_margin: None,
                endpoints: vec![],
            }),
            _ => Some(Tightening {
                min_effect: Some(usd(i128::from((self.next_u64() % 50_000) as i64))),
                ni_margin: Some(usd(i128::from((self.next_u64() % 10_000) as i64))),
                endpoints: vec![
                    EndpointId::new("npv-after-tax").unwrap(),
                    EndpointId::new("stock-floor-01").unwrap(),
                ],
            }),
        }
    }

    fn next_creq(&mut self) -> ConfirmationRequest {
        ConfirmationRequest {
            campaign: CampaignId(self.next_digest()),
            index: (self.next_u32() % 100) + 1,
            candidate: PolicyDigest(self.next_digest()),
            budget: self.next_budget(),
            quote: QuoteId(self.next_digest()),
            contract: TaskContractDigest(self.next_digest()),
            tighten: self.next_tightening(),
        }
    }

    fn next_receipt_core(&mut self) -> ReceiptCore {
        let disposition = match self.next_u64() % 6 {
            0 => Disposition::Promote,
            1 => Disposition::Refuse(vec![RefusalCode(613), RefusalCode(627)]),
            2 => Disposition::Inconclusive(Reason {
                code: CodeId::new("inconclusive-gap").unwrap(),
                evidence: if self.next_u64() & 1 == 0 {
                    Some(ClaimId(self.next_digest()))
                } else {
                    None
                },
            }),
            3 => Disposition::Ineligible(RefusalCode(624)),
            4 => Disposition::Withdrawn,
            _ => Disposition::BudgetExhausted,
        };
        let det = match self.next_u64() % 4 {
            0 => DeterminismClass::Exact,
            1 => DeterminismClass::BitwisePortable,
            2 => DeterminismClass::DeterministicPerIsa,
            _ => DeterminismClass::ThreadVariant,
        };
        ReceiptCore {
            request: self.next_digest(),
            index: (self.next_u32() % 100) + 1,
            disposition,
            alpha_spent: self.next_ratio(),
            family: FamilyDigest(self.next_digest()),
            executed: ControllerDigest(self.next_digest()),
            det,
            test_contract: TaskContractDigest(self.next_digest()),
            sealed_detail: self.next_digest(),
        }
    }

    fn next_entry(&mut self) -> TranscriptEntry {
        match self.next_u64() % 4 {
            0 => TranscriptEntry::Opened {
                family: FamilyDigest(self.next_digest()),
                classes: vec![ClassCommitment::new("class-x", self.next_digest())],
                seed_root: self.next_digest(),
            },
            1 => TranscriptEntry::Admitted {
                index: (self.next_u32() % 100) + 1,
                request: self.next_digest(),
                alpha_i: self.next_ratio(),
                slots: (self.next_u32() % 128) + 1,
            },
            2 => TranscriptEntry::Finalized {
                index: (self.next_u32() % 100) + 1,
                core: self.next_digest(),
            },
            _ => TranscriptEntry::Closed {
                retired_seed: self.next_digest(),
            },
        }
    }
}

// ---------------------------------------------------------------------------
// BD-865 named unit tests
// ---------------------------------------------------------------------------

#[test]
fn creq_golden_roundtrip() {
    let bin = include_bytes!("../../tests/golden/wire/confirmation_request.bin");
    let expected = include_str!("../../tests/golden/wire/confirmation_request.digest").trim();
    let decoded = ConfirmationRequest::from_canonical(bin).unwrap();
    assert_eq!(decoded.to_canonical(), bin);
    assert_eq!(request_digest(GOLDEN_PRINCIPAL, &decoded).to_hex(), expected);
}

#[test]
fn quote_golden_roundtrip() {
    let bin = include_bytes!("../../tests/golden/wire/quote.bin");
    let expected = include_str!("../../tests/golden/wire/quote.digest").trim();
    let decoded = Quote::from_canonical(bin).unwrap();
    assert_eq!(decoded.to_canonical(), bin);
    assert_eq!(quote_id(&decoded.body()).0.to_hex(), expected);
    assert_eq!(decoded.id, quote_id(&decoded.body()));
}

#[test]
fn receipt_golden_roundtrip() {
    let bin = include_bytes!("../../tests/golden/wire/receipt.bin");
    let expected = include_str!("../../tests/golden/wire/receipt.digest").trim();
    let decoded = Receipt::from_canonical(bin).unwrap();
    assert_eq!(decoded.to_canonical(), bin);
    assert_eq!(golden_bytes_digest(bin), expected);
}

#[test]
fn receipt_core_golden_roundtrip() {
    let bin = include_bytes!("../../tests/golden/wire/receipt_core.bin");
    let expected = include_str!("../../tests/golden/wire/receipt_core.digest").trim();
    let decoded = ReceiptCore::from_canonical(bin).unwrap();
    assert_eq!(decoded.to_canonical(), bin);
    assert_eq!(core_digest(&decoded).to_hex(), expected);
}

#[test]
fn transcript_head_golden_roundtrip() {
    let bin = include_bytes!("../../tests/golden/wire/transcript_head.bin");
    let expected = include_str!("../../tests/golden/wire/transcript_head.digest").trim();
    let decoded = TranscriptHead::from_canonical(bin).unwrap();
    assert_eq!(decoded.to_canonical(), bin);
    assert_eq!(golden_bytes_digest(bin), expected);
}

#[test]
fn transcript_entry_goldens_roundtrip() {
    let cases: &[(&[u8], &str)] = &[
        (
            include_bytes!("../../tests/golden/wire/transcript_entry_opened.bin"),
            include_str!("../../tests/golden/wire/transcript_entry_opened.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/transcript_entry_admitted.bin"),
            include_str!("../../tests/golden/wire/transcript_entry_admitted.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/transcript_entry_finalized.bin"),
            include_str!("../../tests/golden/wire/transcript_entry_finalized.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/transcript_entry_closed.bin"),
            include_str!("../../tests/golden/wire/transcript_entry_closed.digest"),
        ),
    ];
    for &(bin, expected_dig) in cases {
        let entry = TranscriptEntry::from_canonical(bin).unwrap();
        assert_eq!(entry.to_canonical(), bin);
        assert_eq!(
            transcript_next(&TranscriptRoot::ZERO, &entry).0.to_hex(),
            expected_dig.trim()
        );
    }
}

#[test]
fn disposition_all_variants_roundtrip() {
    let variants = [
        Disposition::Promote,
        Disposition::Refuse(vec![RefusalCode(613), RefusalCode(627)]),
        Disposition::Inconclusive(Reason {
            code: CodeId::new("insufficient-separation").unwrap(),
            evidence: Some(ClaimId(d("ev-1"))),
        }),
        Disposition::Inconclusive(Reason {
            code: CodeId::new("boundary-tie").unwrap(),
            evidence: None,
        }),
        Disposition::Ineligible(RefusalCode(624)),
        Disposition::Withdrawn,
        Disposition::BudgetExhausted,
    ];
    for disp in &variants {
        let bytes = disp.to_canonical();
        let back = Disposition::from_canonical(&bytes).unwrap();
        assert_eq!(&back, disp);
        assert_eq!(back.to_canonical(), bytes);
    }

    // Verify all 6 committed disposition goldens too.
    let goldens: &[(&[u8], &str)] = &[
        (
            include_bytes!("../../tests/golden/wire/disposition_promote.bin"),
            include_str!("../../tests/golden/wire/disposition_promote.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/disposition_refuse.bin"),
            include_str!("../../tests/golden/wire/disposition_refuse.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/disposition_inconclusive.bin"),
            include_str!("../../tests/golden/wire/disposition_inconclusive.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/disposition_ineligible.bin"),
            include_str!("../../tests/golden/wire/disposition_ineligible.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/disposition_withdrawn.bin"),
            include_str!("../../tests/golden/wire/disposition_withdrawn.digest"),
        ),
        (
            include_bytes!("../../tests/golden/wire/disposition_budget_exhausted.bin"),
            include_str!("../../tests/golden/wire/disposition_budget_exhausted.digest"),
        ),
    ];
    for &(bin, dig) in goldens {
        let back = Disposition::from_canonical(bin).unwrap();
        assert_eq!(back.to_canonical(), bin);
        assert_eq!(golden_bytes_digest(bin), dig.trim());
    }
}

#[test]
fn tightening_option_cases() {
    let base = ConfirmationRequest::from_canonical(include_bytes!(
        "../../tests/golden/wire/confirmation_request.bin"
    ))
    .unwrap();

    let absent = ConfirmationRequest {
        tighten: None,
        ..base.clone()
    };
    assert_eq!(
        ConfirmationRequest::from_canonical(&absent.to_canonical()).unwrap(),
        absent
    );

    let empty_money = ConfirmationRequest {
        tighten: Some(Tightening {
            min_effect: None,
            ni_margin: None,
            endpoints: vec![EndpointId::new("ebitda-floor").unwrap()],
        }),
        ..base.clone()
    };
    assert_eq!(
        ConfirmationRequest::from_canonical(&empty_money.to_canonical()).unwrap(),
        empty_money
    );

    // Fully populated golden.
    assert!(base.tighten.as_ref().unwrap().min_effect.is_some());
    assert!(base.tighten.as_ref().unwrap().ni_margin.is_some());
    assert_eq!(
        ConfirmationRequest::from_canonical(&base.to_canonical()).unwrap(),
        base
    );
}

#[test]
fn rejects_short_bytes() {
    let creq = include_bytes!("../../tests/golden/wire/confirmation_request.bin");
    let quote = include_bytes!("../../tests/golden/wire/quote.bin");
    let receipt = include_bytes!("../../tests/golden/wire/receipt.bin");
    let head = include_bytes!("../../tests/golden/wire/transcript_head.bin");
    let entry = include_bytes!("../../tests/golden/wire/transcript_entry_opened.bin");

    for cut in [0, 1, 2, creq.len() - 1] {
        assert_eq!(
            ConfirmationRequest::from_canonical(&creq[..cut])
                .unwrap_err()
                .code(),
            REF_218
        );
    }
    for cut in [0, 1, 2, quote.len() - 1] {
        assert_eq!(Quote::from_canonical(&quote[..cut]).unwrap_err().code(), REF_218);
    }
    for cut in [0, 1, 2, receipt.len() - 1] {
        assert_eq!(
            Receipt::from_canonical(&receipt[..cut]).unwrap_err().code(),
            REF_218
        );
    }
    for cut in [0, 1, 2, head.len() - 1] {
        assert_eq!(
            TranscriptHead::from_canonical(&head[..cut])
                .unwrap_err()
                .code(),
            REF_218
        );
    }
    for cut in [0, 1, 2, entry.len() - 1] {
        assert_eq!(
            TranscriptEntry::from_canonical(&entry[..cut])
                .unwrap_err()
                .code(),
            REF_218
        );
    }
}

#[test]
fn rejects_trailing_bytes() {
    let append_zero = |src: &[u8]| {
        let mut v = src.to_vec();
        v.push(0);
        v
    };
    assert_eq!(
        ConfirmationRequest::from_canonical(&append_zero(include_bytes!(
            "../../tests/golden/wire/confirmation_request.bin"
        )))
        .unwrap_err()
        .code(),
        REF_218
    );
    assert_eq!(
        Quote::from_canonical(&append_zero(include_bytes!(
            "../../tests/golden/wire/quote.bin"
        )))
        .unwrap_err()
        .code(),
        REF_218
    );
    assert_eq!(
        Receipt::from_canonical(&append_zero(include_bytes!(
            "../../tests/golden/wire/receipt.bin"
        )))
        .unwrap_err()
        .code(),
        REF_218
    );
    assert_eq!(
        TranscriptHead::from_canonical(&append_zero(include_bytes!(
            "../../tests/golden/wire/transcript_head.bin"
        )))
        .unwrap_err()
        .code(),
        REF_218
    );
    assert_eq!(
        TranscriptEntry::from_canonical(&append_zero(include_bytes!(
            "../../tests/golden/wire/transcript_entry_closed.bin"
        )))
        .unwrap_err()
        .code(),
        REF_218
    );
}

#[test]
fn rejects_noncanonical() {
    // 1. Unknown variant tag on Disposition and TranscriptEntry -> 218.
    let bad_disp = [1u8, 0, 6]; // v1, tag 6 (only 0..=5 valid)
    assert_eq!(Disposition::from_canonical(&bad_disp).unwrap_err().code(), REF_218);

    let bad_entry = [1u8, 0, 4]; // v1, tag 4 (only 0..=3 valid)
    assert_eq!(
        TranscriptEntry::from_canonical(&bad_entry)
            .unwrap_err()
            .code(),
        REF_218
    );

    // 2. Non-lowest-terms Ratio (2/4 and 0/2) inside Quote and TranscriptEntry::Admitted -> 218.
    let mut bad_admitted = include_bytes!("../../tests/golden/wire/transcript_entry_admitted.bin").to_vec();
    // Layout: u16 ver (2) + u8 tag (1) + u32 index (4) + Digest32 request (32) = offset 39 -> i64 num, u64 den.
    bad_admitted[39..47].copy_from_slice(&2_i64.to_le_bytes());
    bad_admitted[47..55].copy_from_slice(&4_u64.to_le_bytes());
    assert_eq!(
        TranscriptEntry::from_canonical(&bad_admitted)
            .unwrap_err()
            .code(),
        REF_218
    );
    bad_admitted[39..47].copy_from_slice(&0_i64.to_le_bytes());
    bad_admitted[47..55].copy_from_slice(&2_u64.to_le_bytes());
    assert_eq!(
        TranscriptEntry::from_canonical(&bad_admitted)
            .unwrap_err()
            .code(),
        REF_218
    );

    // 3. Wrong format version (v0 and v2) on every top-level format -> 218.
    for v in [0u16, 2u16] {
        let mut creq = include_bytes!("../../tests/golden/wire/confirmation_request.bin").to_vec();
        creq[0..2].copy_from_slice(&v.to_le_bytes());
        assert_eq!(
            ConfirmationRequest::from_canonical(&creq).unwrap_err().code(),
            REF_218
        );

        let mut quote = include_bytes!("../../tests/golden/wire/quote.bin").to_vec();
        quote[0..2].copy_from_slice(&v.to_le_bytes());
        assert_eq!(Quote::from_canonical(&quote).unwrap_err().code(), REF_218);

        let mut receipt = include_bytes!("../../tests/golden/wire/receipt.bin").to_vec();
        receipt[0..2].copy_from_slice(&v.to_le_bytes());
        assert_eq!(Receipt::from_canonical(&receipt).unwrap_err().code(), REF_218);

        let mut head = include_bytes!("../../tests/golden/wire/transcript_head.bin").to_vec();
        head[0..2].copy_from_slice(&v.to_le_bytes());
        assert_eq!(
            TranscriptHead::from_canonical(&head).unwrap_err().code(),
            REF_218
        );
    }

    // 4. Frame length prefix disagrees with payload -> 218.
    let mut bad_frame = include_bytes!("../../tests/golden/wire/frame_req_status.bin").to_vec();
    let declared = u32::from_le_bytes(bad_frame[0..4].try_into().unwrap());
    bad_frame[0..4].copy_from_slice(&(declared + 1).to_le_bytes());
    assert_eq!(decode_request_frame(&bad_frame).unwrap_err().code(), REF_218);

    // 5. P-8 ratio string rejects noncanonical spellings -> 218.
    assert_eq!(parse_p8_ratio("1/40").unwrap(), Ratio::new(1, 40).unwrap());
    assert_eq!(parse_p8_ratio("-3/7").unwrap(), Ratio::new(-3, 7).unwrap());
    assert_eq!(parse_p8_ratio("0/1").unwrap(), Ratio::ZERO);
    for bad in ["2/4", "0/2", "-0/1", "+1/2", "1/-2", "01/2", "1/0", "abc"] {
        assert_eq!(parse_p8_ratio(bad).unwrap_err().code(), REF_218);
    }
}

#[test]
fn quote_id_is_derive_key_over_other_fields() {
    let q = Quote::from_canonical(include_bytes!("../../tests/golden/wire/quote.bin")).unwrap();
    let recomputed = quote_id(&q.body());
    assert_eq!(q.id, recomputed);

    // Changing only id does NOT change recomputed id.
    let mut diff_id = q.clone();
    diff_id.id = QuoteId(d("different-id"));
    assert_eq!(quote_id(&diff_id.body()), recomputed);

    // Changing every non-id field changes the recomputed id.
    let mut b = q.body();
    b.campaign = CampaignId(d("other-campaign"));
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.contract = TaskContractDigest(d("other-contract"));
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.request = d("other-request");
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.index += 1;
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.alpha_i = Ratio::new(1, 120).unwrap();
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.n[0] += 1;
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.cost.core_s += 1;
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.head = TranscriptRoot(d("other-head"));
    assert_ne!(quote_id(&b), recomputed);

    let mut b = q.body();
    b.expires_at = ForestTime::from_micros(b.expires_at.as_micros() + 1);
    assert_ne!(quote_id(&b), recomputed);
}

#[test]
fn request_digest_excludes_quote_id() {
    let r1 = ConfirmationRequest::from_canonical(include_bytes!(
        "../../tests/golden/wire/confirmation_request.bin"
    ))
    .unwrap();
    let d1 = request_digest(GOLDEN_PRINCIPAL, &r1);
    assert_eq!(d1, estimate_request_digest(GOLDEN_PRINCIPAL, &r1.as_estimate()));

    // Differing only in quote -> identical digest!
    let mut r_other_quote = r1.clone();
    r_other_quote.quote = QuoteId(d("re-quoted-id"));
    assert_eq!(request_digest(GOLDEN_PRINCIPAL, &r_other_quote), d1);

    // Changing principal, campaign, contract, candidate, budget, or tightening each changes it.
    assert_ne!(request_digest(GOLDEN_PRINCIPAL + 1, &r1), d1);

    let mut c = r1.clone();
    c.campaign = CampaignId(d("camp-2"));
    assert_ne!(request_digest(GOLDEN_PRINCIPAL, &c), d1);

    let mut c = r1.clone();
    c.contract = TaskContractDigest(d("contract-2"));
    assert_ne!(request_digest(GOLDEN_PRINCIPAL, &c), d1);

    let mut c = r1.clone();
    c.candidate = PolicyDigest(d("candidate-2"));
    assert_ne!(request_digest(GOLDEN_PRINCIPAL, &c), d1);

    let mut c = r1.clone();
    c.budget.clusters += 1;
    assert_ne!(request_digest(GOLDEN_PRINCIPAL, &c), d1);

    let mut c = r1.clone();
    c.tighten = None;
    assert_ne!(request_digest(GOLDEN_PRINCIPAL, &c), d1);
}

#[test]
fn quote_n_follows_condition_order() {
    let mut q1 = Quote::from_canonical(include_bytes!("../../tests/golden/wire/quote.bin")).unwrap();
    q1.n = vec![4, 8, 12];
    q1.id = quote_id(&q1.body());

    let mut q2 = q1.clone();
    q2.n = vec![8, 4, 12]; // permuted condition order
    q2.id = quote_id(&q2.body());

    assert_ne!(q1.to_canonical(), q2.to_canonical());
    assert_ne!(q1.id, q2.id);
}

#[test]
fn frames_roundtrip_all_four_calls() {
    let req_frames: &[&[u8]] = &[
        include_bytes!("../../tests/golden/wire/frame_req_estimate.bin"),
        include_bytes!("../../tests/golden/wire/frame_req_commit.bin"),
        include_bytes!("../../tests/golden/wire/frame_req_receipt.bin"),
        include_bytes!("../../tests/golden/wire/frame_req_status.bin"),
    ];
    for &frame in req_frames {
        let req = decode_request_frame(frame).unwrap();
        assert_eq!(encode_request_frame(&req).unwrap(), frame);
    }

    let rep_frames: &[(CallKind, &[u8])] = &[
        (
            CallKind::Estimate,
            include_bytes!("../../tests/golden/wire/frame_rep_estimate.bin"),
        ),
        (
            CallKind::Commit,
            include_bytes!("../../tests/golden/wire/frame_rep_commit.bin"),
        ),
        (
            CallKind::Receipt,
            include_bytes!("../../tests/golden/wire/frame_rep_receipt.bin"),
        ),
        (
            CallKind::Status,
            include_bytes!("../../tests/golden/wire/frame_rep_status.bin"),
        ),
        (
            CallKind::Estimate,
            include_bytes!("../../tests/golden/wire/frame_rep_refusal.bin"),
        ),
    ];
    for &(kind, frame) in rep_frames {
        let rep = decode_reply_frame(kind, frame).unwrap();
        assert_eq!(encode_reply_frame(&rep).unwrap(), frame);
    }
}

#[test]
fn frame_length_mismatch_refused() {
    let frame = include_bytes!("../../tests/golden/wire/frame_req_receipt.bin");
    // Length prefix larger than payload.
    let mut larger = frame.to_vec();
    let len = u32::from_le_bytes(larger[..4].try_into().unwrap());
    larger[..4].copy_from_slice(&(len + 4).to_le_bytes());
    assert_eq!(decode_frame(&larger).unwrap_err().code(), REF_218);

    // Length prefix smaller than payload.
    let mut smaller = frame.to_vec();
    smaller[..4].copy_from_slice(&(len - 1).to_le_bytes());
    assert_eq!(decode_frame(&smaller).unwrap_err().code(), REF_218);
}

#[test]
fn frame_over_1mib_refused() {
    // 1,048,577 -> FFOREST-REF-110 (exit 2) immediately on header check.
    let mut over = Vec::from((MAX_FRAME_LEN as u32 + 1).to_le_bytes());
    let err = decode_frame(&over).unwrap_err();
    assert_eq!(err.code(), REF_110);

    // Encode also refuses > 1 MiB with 110.
    over.resize(MAX_FRAME_LEN + 1, 0u8);
    assert_eq!(encode_frame(&over).unwrap_err().code(), REF_110);

    // Payload of exactly 1,048,576 bytes encodes and decodes cleanly.
    let exact = vec![0x5Au8; MAX_FRAME_LEN];
    let framed = encode_frame(&exact).unwrap();
    assert_eq!(framed.len(), 4 + MAX_FRAME_LEN);
    let decoded = decode_frame(&framed).unwrap();
    assert_eq!(decoded.len(), MAX_FRAME_LEN);
    assert_eq!(decoded[0], 0x5A);
    assert_eq!(decoded[MAX_FRAME_LEN - 1], 0x5A);
}

#[test]
fn call_tag_goldens() {
    assert_eq!(
        include_bytes!("../../tests/golden/wire/frame_req_estimate.bin")[4],
        0
    );
    assert_eq!(
        include_bytes!("../../tests/golden/wire/frame_req_commit.bin")[4],
        1
    );
    assert_eq!(
        include_bytes!("../../tests/golden/wire/frame_req_receipt.bin")[4],
        2
    );
    assert_eq!(
        include_bytes!("../../tests/golden/wire/frame_req_status.bin")[4],
        3
    );

    // Tag 4 refuses 218 in the BD-865 agent decoder.
    let tag4_frame = encode_frame(&[4u8, 0, 0, 0]).unwrap();
    assert_eq!(
        decode_request_frame(&tag4_frame).unwrap_err().code(),
        REF_218
    );
}

#[test]
fn reply_status_goldens() {
    for frame in [
        include_bytes!("../../tests/golden/wire/frame_rep_estimate.bin").as_slice(),
        include_bytes!("../../tests/golden/wire/frame_rep_commit.bin").as_slice(),
        include_bytes!("../../tests/golden/wire/frame_rep_receipt.bin").as_slice(),
        include_bytes!("../../tests/golden/wire/frame_rep_status.bin").as_slice(),
    ] {
        assert_eq!(frame[4], REPLY_STATUS_OK);
    }

    let ref_frame = include_bytes!("../../tests/golden/wire/frame_rep_refusal.bin");
    assert_eq!(ref_frame[4], REPLY_STATUS_REFUSAL);
    let payload = decode_frame(ref_frame).unwrap();
    let val = canonical::decode(&payload[1..]).unwrap();
    let refusal = Refusal::from_value(&val).unwrap();
    assert_eq!(refusal.code(), REF_110);

    // Status 2 refuses 218.
    let bad_status = encode_frame(&[2u8, 0]).unwrap();
    assert_eq!(
        decode_reply_frame(CallKind::Status, &bad_status)
            .unwrap_err()
            .code(),
        REF_218
    );
}

#[test]
fn commit_result_layout() {
    let frame = include_bytes!("../../tests/golden/wire/frame_rep_commit.bin");
    let payload = decode_frame(frame).unwrap();
    assert_eq!(payload[0], REPLY_STATUS_OK);
    // Exact layout: u32le index (4 bytes), u32le job_id len (4 bytes), UTF-8 job_id bytes.
    let idx = u32::from_le_bytes(payload[1..5].try_into().unwrap());
    let jlen = u32::from_le_bytes(payload[5..9].try_into().unwrap()) as usize;
    let job = std::str::from_utf8(&payload[9..9 + jlen]).unwrap();
    assert_eq!(payload.len(), 1 + 4 + 4 + jlen);
    assert_eq!(idx, 1);
    assert_eq!(job, "job-m0-0001");
}

#[test]
fn digest_contexts() {
    // 1. Request digest uses FMT-CREQ-1/request and differs from plain BLAKE3 over canonical bytes.
    let creq_bin = include_bytes!("../../tests/golden/wire/confirmation_request.bin");
    let creq = ConfirmationRequest::from_canonical(creq_bin).unwrap();
    let rdig = request_digest(GOLDEN_PRINCIPAL, &creq);
    assert_eq!(
        rdig.to_hex(),
        include_str!("../../tests/golden/wire/confirmation_request.digest").trim()
    );
    let plain_creq = Digest32(fforest_core::lift::hash::hash_bytes(creq_bin).0);
    assert_ne!(rdig, plain_creq);

    // 2. core_digest uses FMT-RECEIPT-1/core and differs from plain BLAKE3 over the same bytes.
    let core_bin = include_bytes!("../../tests/golden/wire/receipt_core.bin");
    let core = ReceiptCore::from_canonical(core_bin).unwrap();
    let cdig = core_digest(&core);
    assert_eq!(
        cdig.to_hex(),
        include_str!("../../tests/golden/wire/receipt_core.digest").trim()
    );
    let plain_core = Digest32(fforest_core::lift::hash::hash_bytes(core_bin).0);
    assert_ne!(cdig, plain_core);

    // 3. transcript_next uses FMT-TRANSCRIPT-1/entry from root_0 = 32 zero bytes and differs from plain BLAKE3.
    assert_eq!(TranscriptRoot::ZERO.0.0, [0u8; 32]);
    let opened_bin = include_bytes!("../../tests/golden/wire/transcript_entry_opened.bin");
    let opened = TranscriptEntry::from_canonical(opened_bin).unwrap();
    let r1 = transcript_next(&TranscriptRoot::ZERO, &opened);
    assert_eq!(
        r1.0.to_hex(),
        include_str!("../../tests/golden/wire/transcript_entry_opened.digest").trim()
    );
    let mut raw = Vec::with_capacity(32 + opened_bin.len());
    raw.extend_from_slice(&[0u8; 32]);
    raw.extend_from_slice(opened_bin);
    let plain_tr = Digest32(fforest_core::lift::hash::hash_bytes(&raw).0);
    assert_ne!(r1.0, plain_tr);
}

#[test]
fn head_signature_verifies() {
    let head = TranscriptHead::from_canonical(include_bytes!(
        "../../tests/golden/wire/transcript_head.bin"
    ))
    .unwrap();
    let pubkey = ed25519_test::public_key_from_seed(&CAMPAIGN_SEED);
    let key_id = key_id_from_public_key(&pubkey);
    assert_eq!(key_id.0.0, sha256(&pubkey).0);

    let msg = head_signing_bytes(&head);
    assert!(msg.starts_with(SIGN_PREFIX_TRANSCRIPT_HEAD));
    assert!(ed25519_test::verify(&pubkey, &msg, &head.sig.0));

    // Flipping any head byte breaks verification.
    let mut bad_entries = head;
    bad_entries.entries += 1;
    assert!(!ed25519_test::verify(
        &pubkey,
        &head_signing_bytes(&bad_entries),
        &head.sig.0
    ));

    let mut bad_root = head;
    bad_root.root.0.0[0] ^= 0x01;
    assert!(!ed25519_test::verify(
        &pubkey,
        &head_signing_bytes(&bad_root),
        &head.sig.0
    ));

    // Changing context string breaks verification.
    let mut wrong_ctx = msg.clone();
    wrong_ctx[0] ^= 0x01;
    assert!(!ed25519_test::verify(&pubkey, &wrong_ctx, &head.sig.0));
}

#[test]
fn attestation_signs_receipt_minus_sig() {
    let receipt =
        Receipt::from_canonical(include_bytes!("../../tests/golden/wire/receipt.bin")).unwrap();
    let pubkey = ed25519_test::public_key_from_seed(&ATTEST_SEED);
    assert_eq!(receipt.sealer.key, key_id_from_public_key(&pubkey));

    let msg = attestation_signing_bytes(&receipt);
    assert!(msg.starts_with(SIGN_PREFIX_RECEIPT_ATTESTATION));
    // Exact byte check: signing bytes = prefix || Receipt bytes with the 64-byte sealer.sig omitted.
    let full = receipt.to_canonical();
    let sig_end = full.len() - 8; // released_at is 8 bytes at end
    let sig_start = sig_end - 64;
    let mut expected = Vec::from(SIGN_PREFIX_RECEIPT_ATTESTATION);
    expected.extend_from_slice(&full[..sig_start]);
    expected.extend_from_slice(&full[sig_end..]);
    assert_eq!(msg, expected);

    // Golden attestation verifies.
    assert!(ed25519_test::verify(&pubkey, &msg, &receipt.sealer.sig.0));

    // Changing transcript, any core field, sealer.key, or sealer.released_at breaks verification.
    let mut r = receipt.clone();
    r.transcript.0.0[0] ^= 1;
    assert!(!ed25519_test::verify(
        &pubkey,
        &attestation_signing_bytes(&r),
        &receipt.sealer.sig.0
    ));

    let mut r = receipt.clone();
    r.core.index += 1;
    assert!(!ed25519_test::verify(
        &pubkey,
        &attestation_signing_bytes(&r),
        &receipt.sealer.sig.0
    ));

    let mut r = receipt.clone();
    r.core.sealed_detail.0[31] ^= 1;
    assert!(!ed25519_test::verify(
        &pubkey,
        &attestation_signing_bytes(&r),
        &receipt.sealer.sig.0
    ));

    let mut r = receipt.clone();
    r.sealer.key.0.0[0] ^= 1;
    assert!(!ed25519_test::verify(
        &pubkey,
        &attestation_signing_bytes(&r),
        &receipt.sealer.sig.0
    ));

    let mut r = receipt.clone();
    r.sealer.released_at = ForestTime::from_micros(r.sealer.released_at.as_micros() + 1);
    assert!(!ed25519_test::verify(
        &pubkey,
        &attestation_signing_bytes(&r),
        &receipt.sealer.sig.0
    ));
}

#[test]
fn binary_rule_cases() {
    // f64 NaN and ±∞ refuse 218; -0.0 encodes as +0.0 and raw -0.0 bits refuse 218 on decode.
    assert_eq!(encode_canonical_f64(f64::NAN).unwrap_err().code(), REF_218);
    assert_eq!(
        encode_canonical_f64(f64::INFINITY).unwrap_err().code(),
        REF_218
    );
    assert_eq!(
        encode_canonical_f64(f64::NEG_INFINITY).unwrap_err().code(),
        REF_218
    );
    let neg_zero_enc = encode_canonical_f64(-0.0_f64).unwrap();
    assert_eq!(neg_zero_enc, 0.0_f64.to_bits().to_le_bytes());
    assert_eq!(
        decode_canonical_f64((-0.0_f64).to_bits().to_le_bytes())
            .unwrap_err()
            .code(),
        REF_218
    );
    assert_eq!(
        decode_canonical_f64(f64::NAN.to_bits().to_le_bytes())
            .unwrap_err()
            .code(),
        REF_218
    );
    assert_eq!(
        decode_canonical_f64(f64::INFINITY.to_bits().to_le_bytes())
            .unwrap_err()
            .code(),
        REF_218
    );
    assert_eq!(
        decode_canonical_f64(encode_canonical_f64(42.5).unwrap()).unwrap(),
        42.5
    );

    // Option tag 2 refuses 218 (on Tightening.min_effect).
    let bad_opt = [1u8, 0, 2, 0, 0, 0, 0, 0];
    assert_eq!(
        Tightening::from_canonical(&bad_opt).unwrap_err().code(),
        REF_218
    );

    // Invalid UTF-8 in String refuses 218 (on CommitResult.job_id).
    let mut bad_utf8 = Vec::new();
    bad_utf8.extend_from_slice(&1u32.to_le_bytes()); // index
    bad_utf8.extend_from_slice(&2u32.to_le_bytes()); // len = 2
    bad_utf8.extend_from_slice(&[0xFF, 0xFE]); // invalid UTF-8
    assert_eq!(
        CommitResult::from_canonical(&bad_utf8).unwrap_err().code(),
        REF_218
    );
}

// ---------------------------------------------------------------------------
// Property and metamorphic tests (BD-865)
// ---------------------------------------------------------------------------

#[test]
fn prop_decode_encode_identity() {
    let mut rng = SplitMix64(0x1111_2222_3333_4444);
    for _ in 0..256 {
        let creq = rng.next_creq();
        assert_eq!(
            ConfirmationRequest::from_canonical(&creq.to_canonical()).unwrap(),
            creq
        );

        let body = QuoteBody {
            campaign: creq.campaign,
            contract: creq.contract,
            request: request_digest(rng.next_u32(), &creq),
            index: creq.index,
            alpha_i: rng.next_ratio(),
            n: vec![rng.next_u32() % 64, rng.next_u32() % 64],
            cost: creq.budget,
            head: TranscriptRoot(rng.next_digest()),
            expires_at: ForestTime::from_micros(rng.next_u64() as i64),
        };
        let q = Quote::from_body(body);
        assert_eq!(Quote::from_canonical(&q.to_canonical()).unwrap(), q);

        let core = rng.next_receipt_core();
        assert_eq!(
            ReceiptCore::from_canonical(&core.to_canonical()).unwrap(),
            core
        );

        let receipt = Receipt {
            core,
            transcript: TranscriptRoot(rng.next_digest()),
            sealer: SealerAttestation {
                key: KeyId(rng.next_digest()),
                sig: Signature([0xAB; 64]),
                released_at: ForestTime::from_micros(rng.next_u64() as i64),
            },
        };
        assert_eq!(
            Receipt::from_canonical(&receipt.to_canonical()).unwrap(),
            receipt
        );

        let entry = rng.next_entry();
        assert_eq!(
            TranscriptEntry::from_canonical(&entry.to_canonical()).unwrap(),
            entry
        );

        let head = TranscriptHead {
            root: TranscriptRoot(rng.next_digest()),
            entries: rng.next_u64(),
            sig: Signature([0xCD; 64]),
        };
        assert_eq!(
            TranscriptHead::from_canonical(&head.to_canonical()).unwrap(),
            head
        );
    }
}

#[test]
fn prop_canonical_uniqueness() {
    let mut rng = SplitMix64(0x5555_6666_7777_8888);
    // Any valid canonical encoding round-trips byte-for-byte; any single-byte mutation either
    // fails to decode or decodes to a different value whose re-encoding equals the mutated bytes.
    let base_creq = ConfirmationRequest::from_canonical(include_bytes!(
        "../../tests/golden/wire/confirmation_request.bin"
    ))
    .unwrap();
    let base_bytes = base_creq.to_canonical();
    for pos in 0..base_bytes.len() {
        let mut mutated = base_bytes.clone();
        mutated[pos] ^= 1 << (rng.next_u32() % 8);
        if let Ok(decoded) = ConfirmationRequest::from_canonical(&mutated) {
            assert_eq!(decoded.to_canonical(), mutated);
            assert_ne!(decoded, base_creq);
        }
    }

    let base_core = ReceiptCore::from_canonical(include_bytes!(
        "../../tests/golden/wire/receipt_core.bin"
    ))
    .unwrap();
    let core_bytes = base_core.to_canonical();
    for pos in 0..core_bytes.len() {
        let mut mutated = core_bytes.clone();
        mutated[pos] ^= 0x01;
        if let Ok(decoded) = ReceiptCore::from_canonical(&mutated) {
            assert_eq!(decoded.to_canonical(), mutated);
            assert_ne!(decoded, base_core);
        }
    }
}

#[test]
fn prop_field_change_changes_digest() {
    let mut rng = SplitMix64(0x9999_AAAA_BBBB_CCCC);
    for _ in 0..64 {
        // 1. ConfirmationRequest: mutating any single field changes canonical bytes and digest.
        let req = rng.next_creq();
        let p = rng.next_u32();
        let base_bytes = req.to_canonical();
        let base_req_dig = request_digest(p, &req);

        let mut r = req.clone();
        r.campaign.0.0[0] ^= 1;
        assert_ne!(r.to_canonical(), base_bytes);
        assert_ne!(request_digest(p, &r), base_req_dig);

        let mut r = req.clone();
        r.index = r.index.wrapping_add(1);
        assert_ne!(r.to_canonical(), base_bytes);

        let mut r = req.clone();
        r.candidate.0.0[0] ^= 1;
        assert_ne!(r.to_canonical(), base_bytes);
        assert_ne!(request_digest(p, &r), base_req_dig);

        let mut r = req.clone();
        r.budget.core_s = r.budget.core_s.wrapping_add(1);
        assert_ne!(r.to_canonical(), base_bytes);
        assert_ne!(request_digest(p, &r), base_req_dig);

        let mut r = req.clone();
        r.quote.0.0[0] ^= 1;
        assert_ne!(r.to_canonical(), base_bytes);
        assert_eq!(request_digest(p, &r), base_req_dig); // quote intentionally excluded from request_digest

        let mut r = req.clone();
        r.contract.0.0[0] ^= 1;
        assert_ne!(r.to_canonical(), base_bytes);
        assert_ne!(request_digest(p, &r), base_req_dig);

        // 2. ReceiptCore: mutating any single field changes canonical bytes and core_digest.
        let core = rng.next_receipt_core();
        let cb = core.to_canonical();
        let cd = core_digest(&core);

        let mut c = core.clone();
        c.request.0[0] ^= 1;
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        let mut c = core.clone();
        c.index = c.index.wrapping_add(1);
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        let mut c = core.clone();
        c.disposition = match c.disposition {
            Disposition::Promote => Disposition::Withdrawn,
            _ => Disposition::Promote,
        };
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        let mut c = core.clone();
        c.alpha_spent = Ratio::new(c.alpha_spent.num().wrapping_add(1), c.alpha_spent.den() as i64 + 1).unwrap();
        if c.alpha_spent != core.alpha_spent {
            assert_ne!(c.to_canonical(), cb);
            assert_ne!(core_digest(&c), cd);
        }

        let mut c = core.clone();
        c.family.0.0[0] ^= 1;
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        let mut c = core.clone();
        c.executed.0.0[0] ^= 1;
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        let mut c = core.clone();
        c.det = match c.det {
            DeterminismClass::Exact => DeterminismClass::BitwisePortable,
            _ => DeterminismClass::Exact,
        };
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        let mut c = core.clone();
        c.test_contract.0.0[0] ^= 1;
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        let mut c = core.clone();
        c.sealed_detail.0[0] ^= 1;
        assert_ne!(c.to_canonical(), cb);
        assert_ne!(core_digest(&c), cd);

        // 3. TranscriptEntry: mutating payload changes canonical bytes and transcript_next.
        let prev = TranscriptRoot(rng.next_digest());
        let entry = rng.next_entry();
        let eb = entry.to_canonical();
        let er = transcript_next(&prev, &entry);
        let mut mutated = entry.clone();
        match &mut mutated {
            TranscriptEntry::Opened { seed_root, .. } => seed_root.0[0] ^= 1,
            TranscriptEntry::Admitted { slots, .. } => *slots = slots.wrapping_add(1),
            TranscriptEntry::Finalized { core, .. } => core.0[0] ^= 1,
            TranscriptEntry::Closed { retired_seed } => retired_seed.0[0] ^= 1,
        }
        assert_ne!(mutated.to_canonical(), eb);
        assert_ne!(transcript_next(&prev, &mutated), er);
    }
}

#[test]
fn prop_transcript_chain() {
    let mut rng = SplitMix64(0xDEAD_BEEF_CAFE_BABE);
    let fold = |entries: &[TranscriptEntry]| {
        entries
            .iter()
            .fold(TranscriptRoot::ZERO, |acc, e| transcript_next(&acc, e))
    };

    for _ in 0..64 {
        let e1 = TranscriptEntry::Opened {
            family: FamilyDigest(rng.next_digest()),
            classes: vec![ClassCommitment::new("c1", rng.next_digest())],
            seed_root: rng.next_digest(),
        };
        let e2 = TranscriptEntry::Admitted {
            index: 1,
            request: rng.next_digest(),
            alpha_i: Ratio::new(1, 40).unwrap(),
            slots: 16,
        };
        let e3 = TranscriptEntry::Finalized {
            index: 1,
            core: rng.next_digest(),
        };

        let full = fold(&[e1.clone(), e2.clone(), e3.clone()]);
        // Reordered -> different root.
        let swapped = fold(&[e1.clone(), e3.clone(), e2.clone()]);
        assert_ne!(full, swapped);
        // Dropped entry -> different root.
        let dropped = fold(&[e1.clone(), e3.clone()]);
        assert_ne!(full, dropped);
        // Duplicated entry -> different root.
        let duped = fold(&[e1, e2.clone(), e2, e3]);
        assert_ne!(full, duped);
    }
}
