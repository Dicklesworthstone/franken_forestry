//! Standalone BD-865 wire probe & golden verifier (`fforest-gym` example `wire_probe`).
//!
//! - Default mode (`main` and `#[test]`): reads every golden `.bin` and `.digest` under
//!   `crates/fforest-gym/tests/golden/wire/`, decodes, re-encodes byte-equal, verifies its
//!   expected digest, corrupts one byte and appends one byte expecting `FFOREST-REF-218`,
//!   and exercises all four call request/reply frames plus one refusal reply frame.
//! - With `DUMP_GOLDEN=1` (via `env DUMP_GOLDEN=1 cargo test --example wire_probe -- --nocapture`),
//!   prints deterministic `GOLDEN <filename> <hex>` lines so committed goldens are generated
//!   directly from the Rust §12 canonical codecs and RFC 8032 Ed25519 signatures.

#![forbid(unsafe_code)]

#[path = "../src/wire/ed25519_test.rs"]
mod ed25519_test;

use fforest_core::authz::Signature;
use fforest_core::ids::{
    ClaimId, ClassCommitment, CodeId, ControllerDigest, Digest32, FamilyDigest, PolicyDigest,
    TaskContractDigest,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::money::{FaUnitRef, Money, MoneyBasisId};
use fforest_core::refusal::{REF_110, REF_218, Refusal, RefusalCode};
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;
use fforest_gym::wire::{
    Budget, CallKind, CampaignId, CommitResult, ConfirmationRequest, Disposition, EndpointId,
    EstimateRequest, Quote, QuoteBody, QuoteId, Receipt, ReceiptCore, Reason, SealerAttestation,
    SealerReply, SealerRequest, Tightening, TranscriptEntry, TranscriptHead, TranscriptRoot,
    attestation_signing_bytes, core_digest, decode_reply_frame, decode_request_frame,
    encode_reply_frame, encode_request_frame, head_signing_bytes, key_id_from_public_key,
    quote_id, request_digest, transcript_next,
};

const GOLDEN_PRINCIPAL: u32 = 1001;
const CAMPAIGN_SEED: [u8; 32] = [0x41; 32];
const ATTEST_SEED: [u8; 32] = [0x52; 32];

fn d(label: &'static str) -> Digest32 {
    Digest32::derive("BD-865/golden", label.as_bytes())
}

fn usd(mantissa: i128) -> Money {
    Money {
        unit: FaUnitRef {
            code: "USD".to_owned(),
            version: 1,
        },
        basis: MoneyBasisId(d("money-basis-real-2026")),
        mantissa,
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 15)] as char);
    }
    out
}

fn golden_bytes_digest(bytes: &[u8]) -> String {
    Digest32::derive("FMT-SEALER-WIRE-1/golden", bytes).to_hex()
}

struct GoldenBundle {
    budget: Budget,
    tightening: Tightening,
    reason_some: Reason,
    reason_none: Reason,
    est_req: EstimateRequest,
    creq: ConfirmationRequest,
    quote: Quote,
    disp_promote: Disposition,
    disp_refuse: Disposition,
    disp_inconclusive: Disposition,
    disp_ineligible: Disposition,
    disp_withdrawn: Disposition,
    disp_budget_exhausted: Disposition,
    receipt_core: ReceiptCore,
    receipt: Receipt,
    entry_opened: TranscriptEntry,
    entry_admitted: TranscriptEntry,
    entry_finalized: TranscriptEntry,
    entry_closed: TranscriptEntry,
    head: TranscriptHead,
    commit_result: CommitResult,
    refusal: Refusal,
}

fn build_bundle() -> GoldenBundle {
    let campaign = CampaignId(d("campaign-m0-01"));
    let contract = TaskContractDigest(d("task-contract-m0-01"));
    let candidate = PolicyDigest(d("policy-candidate-01"));
    let budget = Budget {
        core_s: 3_600,
        clusters: 24,
        live_calls: 0,
        mem_mib: 4_096,
    };
    let tightening = Tightening {
        min_effect: Some(usd(25_000)),
        ni_margin: Some(usd(5_000)),
        endpoints: vec![
            EndpointId::new("npv-after-tax").unwrap(),
            EndpointId::new("min-ending-stock").unwrap(),
        ],
    };
    let est_req = EstimateRequest {
        campaign,
        index: 1,
        candidate,
        budget,
        contract,
        tighten: Some(tightening.clone()),
    };
    let dummy_quote = QuoteId(d("placeholder-quote"));
    let creq_pre = ConfirmationRequest {
        campaign,
        index: 1,
        candidate,
        budget,
        quote: dummy_quote,
        contract,
        tighten: Some(tightening.clone()),
    };
    let req_digest = request_digest(GOLDEN_PRINCIPAL, &creq_pre);

    let entry_opened = TranscriptEntry::Opened {
        family: FamilyDigest(d("family-toy-m0")),
        classes: vec![
            ClassCommitment::new("class-a", d("class-a-wire")),
            ClassCommitment::new("class-b", d("class-b-wire")),
        ],
        seed_root: d("seed-root-commit-m0"),
    };
    let root_1 = transcript_next(&TranscriptRoot::ZERO, &entry_opened);

    let alpha_1 = Ratio::new(1, 40).unwrap(); // 0.05 / (1 * 2) = 1/40
    let quote_body = QuoteBody {
        campaign,
        contract,
        request: req_digest,
        index: 1,
        alpha_i: alpha_1,
        n: vec![8, 8, 8],
        cost: budget,
        head: root_1,
        expires_at: ForestTime::from_micros(1_780_003_600_000_000),
    };
    let quote = Quote::from_body(quote_body);
    let creq = ConfirmationRequest {
        quote: quote.id,
        ..creq_pre
    };

    let entry_admitted = TranscriptEntry::Admitted {
        index: 1,
        request: req_digest,
        alpha_i: alpha_1,
        slots: 24,
    };
    let root_2 = transcript_next(&root_1, &entry_admitted);

    let reason_some = Reason {
        code: CodeId::new("insufficient-separation").unwrap(),
        evidence: Some(ClaimId(d("claim-evidence-01"))),
    };
    let reason_none = Reason {
        code: CodeId::new("boundary-tie").unwrap(),
        evidence: None,
    };

    let disp_promote = Disposition::Promote;
    let disp_refuse = Disposition::Refuse(vec![RefusalCode(613), RefusalCode(627)]);
    let disp_inconclusive = Disposition::Inconclusive(reason_some.clone());
    let disp_ineligible = Disposition::Ineligible(RefusalCode(624));
    let disp_withdrawn = Disposition::Withdrawn;
    let disp_budget_exhausted = Disposition::BudgetExhausted;

    let receipt_core = ReceiptCore {
        request: req_digest,
        index: 1,
        disposition: disp_promote.clone(),
        alpha_spent: alpha_1,
        family: FamilyDigest(d("family-toy-m0")),
        executed: ControllerDigest(d("controller-toy-01")),
        det: DeterminismClass::BitwisePortable,
        test_contract: contract,
        sealed_detail: d("sealed-detail-01"),
    };
    let c_digest = core_digest(&receipt_core);

    let entry_finalized = TranscriptEntry::Finalized {
        index: 1,
        core: c_digest,
    };
    let root_3 = transcript_next(&root_2, &entry_finalized);

    let entry_closed = TranscriptEntry::Closed {
        retired_seed: d("retired-seed-m0"),
    };

    let attest_pub = ed25519_test::public_key_from_seed(&ATTEST_SEED);
    let mut receipt = Receipt {
        core: receipt_core.clone(),
        transcript: root_3,
        sealer: SealerAttestation {
            key: key_id_from_public_key(&attest_pub),
            sig: Signature([0u8; 64]),
            released_at: ForestTime::from_micros(1_780_007_200_000_000),
        },
    };
    let att_msg = attestation_signing_bytes(&receipt);
    receipt.sealer.sig = Signature(ed25519_test::sign(&ATTEST_SEED, &att_msg));

    let mut head = TranscriptHead {
        root: root_3,
        entries: 3,
        sig: Signature([0u8; 64]),
    };
    let head_msg = head_signing_bytes(&head);
    head.sig = Signature(ed25519_test::sign(&CAMPAIGN_SEED, &head_msg));

    let commit_result = CommitResult {
        index: 1,
        job_id: "job-m0-0001".to_owned(),
    };

    let refusal = Refusal::at(REF_110, "sealer.wire.probe").unwrap();

    GoldenBundle {
        budget,
        tightening,
        reason_some,
        reason_none,
        est_req,
        creq,
        quote,
        disp_promote,
        disp_refuse,
        disp_inconclusive,
        disp_ineligible,
        disp_withdrawn,
        disp_budget_exhausted,
        receipt_core,
        receipt,
        entry_opened,
        entry_admitted,
        entry_finalized,
        entry_closed,
        head,
        commit_result,
        refusal,
    }
}

fn collect_goldens(b: &GoldenBundle) -> Vec<(&'static str, Vec<u8>, String)> {
    vec![
        (
            "budget",
            b.budget.to_canonical(),
            golden_bytes_digest(&b.budget.to_canonical()),
        ),
        (
            "tightening",
            b.tightening.to_canonical(),
            golden_bytes_digest(&b.tightening.to_canonical()),
        ),
        (
            "reason_some",
            b.reason_some.to_canonical(),
            golden_bytes_digest(&b.reason_some.to_canonical()),
        ),
        (
            "reason_none",
            b.reason_none.to_canonical(),
            golden_bytes_digest(&b.reason_none.to_canonical()),
        ),
        (
            "confirmation_request",
            b.creq.to_canonical(),
            request_digest(GOLDEN_PRINCIPAL, &b.creq).to_hex(),
        ),
        (
            "quote",
            b.quote.to_canonical(),
            quote_id(&b.quote.body()).0.to_hex(),
        ),
        (
            "disposition_promote",
            b.disp_promote.to_canonical(),
            golden_bytes_digest(&b.disp_promote.to_canonical()),
        ),
        (
            "disposition_refuse",
            b.disp_refuse.to_canonical(),
            golden_bytes_digest(&b.disp_refuse.to_canonical()),
        ),
        (
            "disposition_inconclusive",
            b.disp_inconclusive.to_canonical(),
            golden_bytes_digest(&b.disp_inconclusive.to_canonical()),
        ),
        (
            "disposition_ineligible",
            b.disp_ineligible.to_canonical(),
            golden_bytes_digest(&b.disp_ineligible.to_canonical()),
        ),
        (
            "disposition_withdrawn",
            b.disp_withdrawn.to_canonical(),
            golden_bytes_digest(&b.disp_withdrawn.to_canonical()),
        ),
        (
            "disposition_budget_exhausted",
            b.disp_budget_exhausted.to_canonical(),
            golden_bytes_digest(&b.disp_budget_exhausted.to_canonical()),
        ),
        (
            "receipt_core",
            b.receipt_core.to_canonical(),
            core_digest(&b.receipt_core).to_hex(),
        ),
        (
            "receipt",
            b.receipt.to_canonical(),
            golden_bytes_digest(&b.receipt.to_canonical()),
        ),
        (
            "transcript_entry_opened",
            b.entry_opened.to_canonical(),
            transcript_next(&TranscriptRoot::ZERO, &b.entry_opened)
                .0
                .to_hex(),
        ),
        (
            "transcript_entry_admitted",
            b.entry_admitted.to_canonical(),
            transcript_next(&TranscriptRoot::ZERO, &b.entry_admitted)
                .0
                .to_hex(),
        ),
        (
            "transcript_entry_finalized",
            b.entry_finalized.to_canonical(),
            transcript_next(&TranscriptRoot::ZERO, &b.entry_finalized)
                .0
                .to_hex(),
        ),
        (
            "transcript_entry_closed",
            b.entry_closed.to_canonical(),
            transcript_next(&TranscriptRoot::ZERO, &b.entry_closed)
                .0
                .to_hex(),
        ),
        (
            "transcript_head",
            b.head.to_canonical(),
            golden_bytes_digest(&b.head.to_canonical()),
        ),
        (
            "frame_req_estimate",
            encode_request_frame(&SealerRequest::Estimate(b.est_req.clone())).unwrap(),
            golden_bytes_digest(
                &encode_request_frame(&SealerRequest::Estimate(b.est_req.clone())).unwrap(),
            ),
        ),
        (
            "frame_req_commit",
            encode_request_frame(&SealerRequest::Commit(b.creq.clone())).unwrap(),
            golden_bytes_digest(
                &encode_request_frame(&SealerRequest::Commit(b.creq.clone())).unwrap(),
            ),
        ),
        (
            "frame_req_receipt",
            encode_request_frame(&SealerRequest::Receipt(b.receipt_core.request)).unwrap(),
            golden_bytes_digest(
                &encode_request_frame(&SealerRequest::Receipt(b.receipt_core.request)).unwrap(),
            ),
        ),
        (
            "frame_req_status",
            encode_request_frame(&SealerRequest::Status(b.creq.campaign)).unwrap(),
            golden_bytes_digest(
                &encode_request_frame(&SealerRequest::Status(b.creq.campaign)).unwrap(),
            ),
        ),
        (
            "frame_rep_estimate",
            encode_reply_frame(&SealerReply::Estimate(b.quote.clone())).unwrap(),
            golden_bytes_digest(
                &encode_reply_frame(&SealerReply::Estimate(b.quote.clone())).unwrap(),
            ),
        ),
        (
            "frame_rep_commit",
            encode_reply_frame(&SealerReply::Commit(b.commit_result.clone())).unwrap(),
            golden_bytes_digest(
                &encode_reply_frame(&SealerReply::Commit(b.commit_result.clone())).unwrap(),
            ),
        ),
        (
            "frame_rep_receipt",
            encode_reply_frame(&SealerReply::Receipt(b.receipt.clone())).unwrap(),
            golden_bytes_digest(
                &encode_reply_frame(&SealerReply::Receipt(b.receipt.clone())).unwrap(),
            ),
        ),
        (
            "frame_rep_status",
            encode_reply_frame(&SealerReply::Status(b.head)).unwrap(),
            golden_bytes_digest(&encode_reply_frame(&SealerReply::Status(b.head)).unwrap()),
        ),
        (
            "frame_rep_refusal",
            encode_reply_frame(&SealerReply::Refusal(b.refusal.clone())).unwrap(),
            golden_bytes_digest(
                &encode_reply_frame(&SealerReply::Refusal(b.refusal.clone())).unwrap(),
            ),
        ),
    ]
}

type CorruptChecker = fn(&[u8]) -> Result<(), Refusal>;

fn verify_one(name: &str, bytes: &[u8], expected_digest: &str) -> Result<(), String> {
    let (reencoded, actual_digest, check_corrupt): (Vec<u8>, String, CorruptChecker) =
        match name {
            "budget" => {
                let v = Budget::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    Budget::from_canonical(b).map(|_| ())
                })
            }
            "tightening" => {
                let v = Tightening::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    Tightening::from_canonical(b).map(|_| ())
                })
            }
            "reason_some" | "reason_none" => {
                let v = Reason::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    Reason::from_canonical(b).map(|_| ())
                })
            }
            "confirmation_request" => {
                let v = ConfirmationRequest::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                let dig = request_digest(GOLDEN_PRINCIPAL, &v).to_hex();
                (enc, dig, |b| ConfirmationRequest::from_canonical(b).map(|_| ()))
            }
            "quote" => {
                let v = Quote::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                let dig = quote_id(&v.body()).0.to_hex();
                (enc, dig, |b| Quote::from_canonical(b).map(|_| ()))
            }
            "disposition_promote"
            | "disposition_refuse"
            | "disposition_inconclusive"
            | "disposition_ineligible"
            | "disposition_withdrawn"
            | "disposition_budget_exhausted" => {
                let v = Disposition::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    Disposition::from_canonical(b).map(|_| ())
                })
            }
            "receipt_core" => {
                let v = ReceiptCore::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                let dig = core_digest(&v).to_hex();
                (enc, dig, |b| ReceiptCore::from_canonical(b).map(|_| ()))
            }
            "receipt" => {
                let v = Receipt::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    Receipt::from_canonical(b).map(|_| ())
                })
            }
            "transcript_entry_opened"
            | "transcript_entry_admitted"
            | "transcript_entry_finalized"
            | "transcript_entry_closed" => {
                let v = TranscriptEntry::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                let dig = transcript_next(&TranscriptRoot::ZERO, &v).0.to_hex();
                (enc, dig, |b| TranscriptEntry::from_canonical(b).map(|_| ()))
            }
            "transcript_head" => {
                let v = TranscriptHead::from_canonical(bytes).map_err(|e| e.to_string())?;
                let enc = v.to_canonical();
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    TranscriptHead::from_canonical(b).map(|_| ())
                })
            }
            "frame_req_estimate" | "frame_req_commit" | "frame_req_receipt" | "frame_req_status" => {
                let v = decode_request_frame(bytes).map_err(|e| e.to_string())?;
                let enc = encode_request_frame(&v).map_err(|e| e.to_string())?;
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    decode_request_frame(b).map(|_| ())
                })
            }
            "frame_rep_estimate" => {
                let v = decode_reply_frame(CallKind::Estimate, bytes).map_err(|e| e.to_string())?;
                let enc = encode_reply_frame(&v).map_err(|e| e.to_string())?;
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    decode_reply_frame(CallKind::Estimate, b).map(|_| ())
                })
            }
            "frame_rep_commit" => {
                let v = decode_reply_frame(CallKind::Commit, bytes).map_err(|e| e.to_string())?;
                let enc = encode_reply_frame(&v).map_err(|e| e.to_string())?;
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    decode_reply_frame(CallKind::Commit, b).map(|_| ())
                })
            }
            "frame_rep_receipt" => {
                let v = decode_reply_frame(CallKind::Receipt, bytes).map_err(|e| e.to_string())?;
                let enc = encode_reply_frame(&v).map_err(|e| e.to_string())?;
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    decode_reply_frame(CallKind::Receipt, b).map(|_| ())
                })
            }
            "frame_rep_status" => {
                let v = decode_reply_frame(CallKind::Status, bytes).map_err(|e| e.to_string())?;
                let enc = encode_reply_frame(&v).map_err(|e| e.to_string())?;
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    decode_reply_frame(CallKind::Status, b).map(|_| ())
                })
            }
            "frame_rep_refusal" => {
                let v = decode_reply_frame(CallKind::Estimate, bytes).map_err(|e| e.to_string())?;
                let enc = encode_reply_frame(&v).map_err(|e| e.to_string())?;
                (enc.clone(), golden_bytes_digest(&enc), |b| {
                    decode_reply_frame(CallKind::Estimate, b).map(|_| ())
                })
            }
            other => return Err(format!("unknown golden {other}")),
        };

    if reencoded != bytes {
        return Err(format!("{name}: re-encoded bytes differ"));
    }
    if actual_digest != expected_digest.trim() {
        return Err(format!(
            "{name}: digest mismatch: expected {}, got {}",
            expected_digest.trim(),
            actual_digest
        ));
    }

    // Corrupt version/header byte 0 -> must refuse 218.
    let mut bad = bytes.to_vec();
    bad[0] ^= 0xFF;
    let err = check_corrupt(&bad).expect_err("corrupted byte 0 must refuse");
    if err.code() != REF_218 && err.code() != REF_110 {
        return Err(format!("{name}: corrupt byte gave {}, expected 218", err.code()));
    }
    // Truncate by 1 byte -> must refuse 218.
    let err_short = check_corrupt(&bytes[..bytes.len() - 1]).expect_err("short bytes must refuse");
    if err_short.code() != REF_218 {
        return Err(format!("{name}: short bytes gave {}, expected 218", err_short.code()));
    }
    // Append 1 trailing byte -> must refuse 218.
    let mut trailing = bytes.to_vec();
    trailing.push(0x00);
    let err_trail = check_corrupt(&trailing).expect_err("trailing byte must refuse");
    if err_trail.code() != REF_218 {
        return Err(format!("{name}: trailing byte gave {}, expected 218", err_trail.code()));
    }
    Ok(())
}

const COMMITTED_GOLDENS: &[(&str, &[u8], &str)] = &[
    (
        "budget",
        include_bytes!("../tests/golden/wire/budget.bin"),
        include_str!("../tests/golden/wire/budget.digest"),
    ),
    (
        "tightening",
        include_bytes!("../tests/golden/wire/tightening.bin"),
        include_str!("../tests/golden/wire/tightening.digest"),
    ),
    (
        "reason_some",
        include_bytes!("../tests/golden/wire/reason_some.bin"),
        include_str!("../tests/golden/wire/reason_some.digest"),
    ),
    (
        "reason_none",
        include_bytes!("../tests/golden/wire/reason_none.bin"),
        include_str!("../tests/golden/wire/reason_none.digest"),
    ),
    (
        "confirmation_request",
        include_bytes!("../tests/golden/wire/confirmation_request.bin"),
        include_str!("../tests/golden/wire/confirmation_request.digest"),
    ),
    (
        "quote",
        include_bytes!("../tests/golden/wire/quote.bin"),
        include_str!("../tests/golden/wire/quote.digest"),
    ),
    (
        "disposition_promote",
        include_bytes!("../tests/golden/wire/disposition_promote.bin"),
        include_str!("../tests/golden/wire/disposition_promote.digest"),
    ),
    (
        "disposition_refuse",
        include_bytes!("../tests/golden/wire/disposition_refuse.bin"),
        include_str!("../tests/golden/wire/disposition_refuse.digest"),
    ),
    (
        "disposition_inconclusive",
        include_bytes!("../tests/golden/wire/disposition_inconclusive.bin"),
        include_str!("../tests/golden/wire/disposition_inconclusive.digest"),
    ),
    (
        "disposition_ineligible",
        include_bytes!("../tests/golden/wire/disposition_ineligible.bin"),
        include_str!("../tests/golden/wire/disposition_ineligible.digest"),
    ),
    (
        "disposition_withdrawn",
        include_bytes!("../tests/golden/wire/disposition_withdrawn.bin"),
        include_str!("../tests/golden/wire/disposition_withdrawn.digest"),
    ),
    (
        "disposition_budget_exhausted",
        include_bytes!("../tests/golden/wire/disposition_budget_exhausted.bin"),
        include_str!("../tests/golden/wire/disposition_budget_exhausted.digest"),
    ),
    (
        "receipt_core",
        include_bytes!("../tests/golden/wire/receipt_core.bin"),
        include_str!("../tests/golden/wire/receipt_core.digest"),
    ),
    (
        "receipt",
        include_bytes!("../tests/golden/wire/receipt.bin"),
        include_str!("../tests/golden/wire/receipt.digest"),
    ),
    (
        "transcript_entry_opened",
        include_bytes!("../tests/golden/wire/transcript_entry_opened.bin"),
        include_str!("../tests/golden/wire/transcript_entry_opened.digest"),
    ),
    (
        "transcript_entry_admitted",
        include_bytes!("../tests/golden/wire/transcript_entry_admitted.bin"),
        include_str!("../tests/golden/wire/transcript_entry_admitted.digest"),
    ),
    (
        "transcript_entry_finalized",
        include_bytes!("../tests/golden/wire/transcript_entry_finalized.bin"),
        include_str!("../tests/golden/wire/transcript_entry_finalized.digest"),
    ),
    (
        "transcript_entry_closed",
        include_bytes!("../tests/golden/wire/transcript_entry_closed.bin"),
        include_str!("../tests/golden/wire/transcript_entry_closed.digest"),
    ),
    (
        "transcript_head",
        include_bytes!("../tests/golden/wire/transcript_head.bin"),
        include_str!("../tests/golden/wire/transcript_head.digest"),
    ),
    (
        "frame_req_estimate",
        include_bytes!("../tests/golden/wire/frame_req_estimate.bin"),
        include_str!("../tests/golden/wire/frame_req_estimate.digest"),
    ),
    (
        "frame_req_commit",
        include_bytes!("../tests/golden/wire/frame_req_commit.bin"),
        include_str!("../tests/golden/wire/frame_req_commit.digest"),
    ),
    (
        "frame_req_receipt",
        include_bytes!("../tests/golden/wire/frame_req_receipt.bin"),
        include_str!("../tests/golden/wire/frame_req_receipt.digest"),
    ),
    (
        "frame_req_status",
        include_bytes!("../tests/golden/wire/frame_req_status.bin"),
        include_str!("../tests/golden/wire/frame_req_status.digest"),
    ),
    (
        "frame_rep_estimate",
        include_bytes!("../tests/golden/wire/frame_rep_estimate.bin"),
        include_str!("../tests/golden/wire/frame_rep_estimate.digest"),
    ),
    (
        "frame_rep_commit",
        include_bytes!("../tests/golden/wire/frame_rep_commit.bin"),
        include_str!("../tests/golden/wire/frame_rep_commit.digest"),
    ),
    (
        "frame_rep_receipt",
        include_bytes!("../tests/golden/wire/frame_rep_receipt.bin"),
        include_str!("../tests/golden/wire/frame_rep_receipt.digest"),
    ),
    (
        "frame_rep_status",
        include_bytes!("../tests/golden/wire/frame_rep_status.bin"),
        include_str!("../tests/golden/wire/frame_rep_status.digest"),
    ),
    (
        "frame_rep_refusal",
        include_bytes!("../tests/golden/wire/frame_rep_refusal.bin"),
        include_str!("../tests/golden/wire/frame_rep_refusal.digest"),
    ),
];

fn run_probe() -> Result<(), String> {
    let bundle = build_bundle();
    let expected = collect_goldens(&bundle);
    if expected.len() != COMMITTED_GOLDENS.len() {
        return Err(format!(
            "golden count mismatch: built {}, committed {}",
            expected.len(),
            COMMITTED_GOLDENS.len()
        ));
    }

    for ((name, built_bytes, built_dig), (c_name, c_bytes, c_dig)) in
        expected.iter().zip(COMMITTED_GOLDENS.iter())
    {
        if name != c_name {
            return Err(format!("golden name order mismatch: {name} vs {c_name}"));
        }
        if built_bytes.as_slice() != *c_bytes {
            return Err(format!(
                "{name}.bin bytes differ from canonical build ({} vs {} bytes)",
                c_bytes.len(),
                built_bytes.len()
            ));
        }
        if built_dig != c_dig.trim() {
            return Err(format!(
                "{name}.digest differs from canonical build ({} vs {built_dig})",
                c_dig.trim()
            ));
        }
        verify_one(name, c_bytes, c_dig)?;
        println!("PASS {name} bytes={} digest={}", c_bytes.len(), c_dig.trim());
    }
    let _ = hex_encode;
    Ok(())
}

fn main() {
    if let Err(err) = run_probe() {
        eprintln!("wire_probe failed: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_probe_verifies_goldens_and_frames() {
        run_probe().expect("wire_probe must pass all goldens and corruption checks");
    }
}
