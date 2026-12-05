//! Frozen M0 sealer socket wire (BD-865; §27.4, §27.7, ADR-LEDGER-02/-03, B3D-WP-02a-01/-09,
//! B3D-WP-02b-01/-02/-03, B3D-LEAD-02/-05).
//!
//! Layer: K4 (`fforest-gym::wire`), importing S0 (`fforest-core`) types ONLY — no S1, no
//! `asupersync`, no M1 gym types, and no I/O. Every persisted format (`FMT-CREQ-1`,
//! `FMT-RECEIPT-1`, `FMT-TRANSCRIPT-1`) uses the §12 binary rule (u16le format version, fields in
//! declaration order, fixed-width LE integers, checked UTF-8, lowest-terms `Ratio`, u8 tags) and
//! domain-separated BLAKE3 (`derive_key`).

use fforest_core::authz::Signature;
use fforest_core::canonical::{self, Canonical, Value};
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

/// Current binary format version for `FMT-CREQ-1`, `FMT-RECEIPT-1`, and `FMT-TRANSCRIPT-1`.
pub const FORMAT_VERSION_V1: u16 = 1;

/// Maximum payload length in bytes after the u32le frame length prefix (1 MiB; B3D-WP-02b-01).
pub const MAX_FRAME_LEN: usize = 1_048_576;

/// BLAKE3 `derive_key` context for `QuoteId` over all `Quote` fields except `id`.
pub const CTX_QUOTE_ID: &str = "FMT-CREQ-1/quote";
/// BLAKE3 `derive_key` context for request digest binding principal and request fields (not quote).
pub const CTX_REQUEST_DIGEST: &str = "FMT-CREQ-1/request";
/// BLAKE3 `derive_key` context for `ReceiptCore` (`Finalized.core`).
pub const CTX_RECEIPT_CORE: &str = "FMT-RECEIPT-1/core";
/// BLAKE3 `derive_key` context for chaining `TranscriptRoot` across `TranscriptEntry` records.
pub const CTX_TRANSCRIPT_ENTRY: &str = "FMT-TRANSCRIPT-1/entry";
/// Ed25519 signing prefix for `TranscriptHead` (`context || NUL || §12 bytes without sig`).
pub const SIGN_PREFIX_TRANSCRIPT_HEAD: &[u8] = b"FMT-TRANSCRIPT-1/head\0";
/// Ed25519 signing prefix for `Receipt` (`context || NUL || §12 bytes without sealer.sig`).
pub const SIGN_PREFIX_RECEIPT_ATTESTATION: &[u8] = b"FMT-RECEIPT-1/attestation\0";

/// Call tag byte for `estimate` (request fields except `quote` -> `Quote`).
pub const CALL_TAG_ESTIMATE: u8 = 0;
/// Call tag byte for `commit` (`ConfirmationRequest` -> `(u32 index, JobId)`).
pub const CALL_TAG_COMMIT: u8 = 1;
/// Call tag byte for `receipt` (`Digest32` request digest -> `Receipt`).
pub const CALL_TAG_RECEIPT: u8 = 2;
/// Call tag byte for `status` (`CampaignId` -> `TranscriptHead`).
pub const CALL_TAG_STATUS: u8 = 3;

/// Reply status byte indicating a normal call result payload.
pub const REPLY_STATUS_OK: u8 = 0;
/// Reply status byte indicating a P-8 JSON S0 `Refusal` payload.
pub const REPLY_STATUS_REFUSAL: u8 = 1;

/// §27.4 exact rational rate (`Ratio` in lowest terms).
pub type Rate = Ratio;

fn refuse_218(locator: &'static str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered DigestMismatch refusal")
}

fn refuse_110(locator: &'static str) -> Refusal {
    Refusal::at(REF_110, locator).expect("registered UsageError refusal")
}

/// Derive a `KeyId` as `SHA-256(public_key)` (B3D-WP-02b-03).
#[must_use]
pub fn key_id_from_public_key(public_key: &[u8; 32]) -> KeyId {
    KeyId(Digest32(sha256(public_key).0))
}

// ---------------------------------------------------------------------------
// Core frozen M0 sealer wire types (§27.4)
// ---------------------------------------------------------------------------

/// `QuoteId(pub Digest32)`: `derive_key("FMT-CREQ-1/quote")` over all other `Quote` fields.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct QuoteId(pub Digest32);

/// `CampaignId(pub Digest32)`: campaign identity.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CampaignId(pub Digest32);

/// `EndpointId(pub String)`: registry slug matching `^[a-z0-9]+(-[a-z0-9]+)*$`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EndpointId(pub String);

impl EndpointId {
    /// Construct and validate a registry slug matching `^[a-z0-9]+(-[a-z0-9]+)*$`.
    pub fn new(slug: impl Into<String>) -> Result<Self, Refusal> {
        let slug = slug.into();
        if !Self::is_valid_slug(&slug) {
            return Err(refuse_218("gym.wire.endpoint_id"));
        }
        Ok(Self(slug))
    }

    #[must_use]
    pub fn is_valid_slug(s: &str) -> bool {
        if s.is_empty() {
            return false;
        }
        let mut prev_hyphen = true;
        for b in s.bytes() {
            if b == b'-' {
                if prev_hyphen {
                    return false;
                }
                prev_hyphen = true;
            } else if b.is_ascii_lowercase() || b.is_ascii_digit() {
                prev_hyphen = false;
            } else {
                return false;
            }
        }
        !prev_hyphen
    }
}

/// §27.14 admission budget.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Budget {
    pub core_s: u64,
    pub clusters: u32,
    pub live_calls: u32,
    pub mem_mib: u32,
}

/// Optional caller tightening on a confirmation request (§27.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tightening {
    pub min_effect: Option<Money>,
    pub ni_margin: Option<Money>,
    pub endpoints: Vec<EndpointId>,
}

/// `FMT-CREQ-1` confirmation request submitted to `commit` (tag 1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfirmationRequest {
    pub campaign: CampaignId,
    pub index: u32,
    pub candidate: PolicyDigest,
    pub budget: Budget,
    pub quote: QuoteId,
    pub contract: TaskContractDigest,
    pub tighten: Option<Tightening>,
}

/// Request payload for `estimate` (tag 0): every `ConfirmationRequest` field except `quote`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EstimateRequest {
    pub campaign: CampaignId,
    pub index: u32,
    pub candidate: PolicyDigest,
    pub budget: Budget,
    pub contract: TaskContractDigest,
    pub tighten: Option<Tightening>,
}

impl ConfirmationRequest {
    /// Extract the `estimate`-equivalent view (every field except `quote`).
    #[must_use]
    pub fn as_estimate(&self) -> EstimateRequest {
        EstimateRequest {
            campaign: self.campaign,
            index: self.index,
            candidate: self.candidate,
            budget: self.budget,
            contract: self.contract,
            tighten: self.tighten.clone(),
        }
    }
}

/// All `Quote` fields except `id`, used to compute `quote_id`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuoteBody {
    pub campaign: CampaignId,
    pub contract: TaskContractDigest,
    pub request: Digest32,
    pub index: u32,
    pub alpha_i: Rate,
    pub n: Vec<u32>,
    pub cost: Budget,
    pub head: TranscriptRoot,
    pub expires_at: ForestTime,
}

/// Issued admission quote stored by the sealer and returned by `estimate` (§27.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quote {
    pub id: QuoteId,
    pub campaign: CampaignId,
    pub contract: TaskContractDigest,
    pub request: Digest32,
    pub index: u32,
    pub alpha_i: Rate,
    pub n: Vec<u32>,
    pub cost: Budget,
    pub head: TranscriptRoot,
    pub expires_at: ForestTime,
}

impl Quote {
    /// Extract the `QuoteBody` (all fields except `id`).
    #[must_use]
    pub fn body(&self) -> QuoteBody {
        QuoteBody {
            campaign: self.campaign,
            contract: self.contract,
            request: self.request,
            index: self.index,
            alpha_i: self.alpha_i,
            n: self.n.clone(),
            cost: self.cost,
            head: self.head,
            expires_at: self.expires_at,
        }
    }

    /// Build a `Quote` from a `QuoteBody`, deriving `id = quote_id(&body)`.
    #[must_use]
    pub fn from_body(body: QuoteBody) -> Self {
        let id = quote_id(&body);
        Self {
            id,
            campaign: body.campaign,
            contract: body.contract,
            request: body.request,
            index: body.index,
            alpha_i: body.alpha_i,
            n: body.n,
            cost: body.cost,
            head: body.head,
            expires_at: body.expires_at,
        }
    }
}

/// Public-safe inconclusive reason (§27.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reason {
    pub code: CodeId,
    pub evidence: Option<ClaimId>,
}

/// §27.4 gym confirmation disposition (P4 owns `Disposition`; P2's is `CaseDisposition`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Disposition {
    Promote,
    Refuse(Vec<RefusalCode>),
    Inconclusive(Reason),
    Ineligible(RefusalCode),
    Withdrawn,
    BudgetExhausted,
}

/// Core fields of a released receipt (`Finalized.core` digests these bytes under `FMT-RECEIPT-1/core`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiptCore {
    pub request: Digest32,
    pub index: u32,
    pub disposition: Disposition,
    pub alpha_spent: Rate,
    pub family: FamilyDigest,
    pub executed: ControllerDigest,
    pub det: DeterminismClass,
    pub test_contract: TaskContractDigest,
    pub sealed_detail: Digest32,
}

/// Sealer Ed25519 attestation over `FMT-RECEIPT-1/attestation || NUL || Receipt bytes minus sig`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SealerAttestation {
    pub key: KeyId,
    pub sig: Signature,
    pub released_at: ForestTime,
}

/// `FMT-RECEIPT-1` released confirmation receipt (§27.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub core: ReceiptCore,
    pub transcript: TranscriptRoot,
    pub sealer: SealerAttestation,
}

/// `FMT-TRANSCRIPT-1` chained head digest (`root_0` is 32 zero bytes).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TranscriptRoot(pub Digest32);

impl TranscriptRoot {
    /// Initial transcript root `root_0`: 32 zero bytes (B3D-WP-02b-01).
    pub const ZERO: Self = Self(Digest32([0u8; 32]));
}

/// `FMT-TRANSCRIPT-1` ordered campaign transcript entry (§27.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TranscriptEntry {
    Opened {
        family: FamilyDigest,
        classes: Vec<ClassCommitment>,
        seed_root: Digest32,
    },
    Admitted {
        index: u32,
        request: Digest32,
        alpha_i: Rate,
        slots: u32,
    },
    Finalized {
        index: u32,
        core: Digest32,
    },
    Closed {
        retired_seed: Digest32,
    },
}

/// Signed head of a campaign transcript (§27.4).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TranscriptHead {
    pub root: TranscriptRoot,
    pub entries: u64,
    pub sig: Signature,
}

/// Result payload for `commit` (tag 1): u32le admitted index followed by UTF-8 `JobId` string.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitResult {
    pub index: u32,
    pub job_id: String,
}

/// The four M0 agent socket call kinds (§27.7).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum CallKind {
    Estimate,
    Commit,
    Receipt,
    Status,
}

impl CallKind {
    #[must_use]
    pub const fn tag(self) -> u8 {
        match self {
            Self::Estimate => CALL_TAG_ESTIMATE,
            Self::Commit => CALL_TAG_COMMIT,
            Self::Receipt => CALL_TAG_RECEIPT,
            Self::Status => CALL_TAG_STATUS,
        }
    }
}

/// Agent-facing socket request (tags 0..=3 only; any other tag refuses `218`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SealerRequest {
    Estimate(EstimateRequest),
    Commit(ConfirmationRequest),
    Receipt(Digest32),
    Status(CampaignId),
}

impl SealerRequest {
    #[must_use]
    pub const fn kind(&self) -> CallKind {
        match self {
            Self::Estimate(_) => CallKind::Estimate,
            Self::Commit(_) => CallKind::Commit,
            Self::Receipt(_) => CallKind::Receipt,
            Self::Status(_) => CallKind::Status,
        }
    }
}

/// Socket reply payload (status `0` = typed result, status `1` = P-8 JSON S0 `Refusal`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SealerReply {
    Estimate(Quote),
    Commit(CommitResult),
    Receipt(Receipt),
    Status(TranscriptHead),
    Refusal(Refusal),
}

// ---------------------------------------------------------------------------
// §12 binary encoder / decoder primitives (B3D-WP-02a-01)
// ---------------------------------------------------------------------------

/// Encode IEEE-754 little-endian `f64` bits under the §12 binary rule: NaN and ±∞ refuse `218`;
/// `-0.0` bits normalize to `+0.0` bits. Exposed via `u64` bit patterns so no bare `f64` crosses
/// the crate's public boundary (`check-claims`).
pub fn encode_canonical_f64_bits(bits: u64) -> Result<[u8; 8], Refusal> {
    let value = f64::from_bits(bits);
    if !value.is_finite() {
        return Err(refuse_218("gym.wire.f64.nonfinite"));
    }
    let normalized = if value == 0.0 { 0.0_f64 } else { value };
    Ok(normalized.to_bits().to_le_bytes())
}

/// Decode IEEE-754 little-endian `f64` bits under the §12 binary rule: NaN, ±∞, and raw `-0.0`
/// bits refuse `218`. Returns canonical finite IEEE-754 `u64` bits.
pub fn decode_canonical_f64_bits(bytes: [u8; 8]) -> Result<u64, Refusal> {
    let bits = u64::from_le_bytes(bytes);
    if bits == (-0.0_f64).to_bits() {
        return Err(refuse_218("gym.wire.f64.negative_zero"));
    }
    let val = f64::from_bits(bits);
    if !val.is_finite() {
        return Err(refuse_218("gym.wire.f64.nonfinite"));
    }
    Ok(bits)
}

/// Encode an `f64` under the §12 binary rule: NaN and ±∞ refuse `218`; `-0.0` encodes as `+0.0`.
#[allow(dead_code)]
pub(crate) fn encode_canonical_f64(value: f64) -> Result<[u8; 8], Refusal> {
    encode_canonical_f64_bits(value.to_bits())
}

/// Decode an `f64` under the §12 binary rule: NaN, ±∞, and raw `-0.0` bits refuse `218`.
#[allow(dead_code)]
pub(crate) fn decode_canonical_f64(bytes: [u8; 8]) -> Result<f64, Refusal> {
    decode_canonical_f64_bits(bytes).map(f64::from_bits)
}

#[derive(Default)]
struct Encoder {
    buf: Vec<u8>,
}

impl Encoder {
    fn new() -> Self {
        Self { buf: Vec::new() }
    }

    fn version(&mut self) {
        self.u16(FORMAT_VERSION_V1);
    }

    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn i64(&mut self, v: i64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn i128(&mut self, v: i128) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn digest32(&mut self, d: Digest32) {
        self.buf.extend_from_slice(&d.0);
    }

    fn signature(&mut self, s: Signature) {
        self.buf.extend_from_slice(&s.0);
    }

    fn string(&mut self, s: &str) {
        let len = u32::try_from(s.len()).expect("string length fits in u32");
        self.u32(len);
        self.buf.extend_from_slice(s.as_bytes());
    }

    fn forest_time(&mut self, t: ForestTime) {
        self.i64(t.as_micros());
    }

    fn ratio(&mut self, r: Ratio) {
        self.i64(r.num());
        self.u64(r.den());
    }

    fn money(&mut self, m: &Money) {
        self.string(&m.unit.code);
        self.u16(m.unit.version);
        self.digest32(m.basis.0);
        self.i128(m.mantissa);
    }

    fn budget(&mut self, b: &Budget) {
        self.u64(b.core_s);
        self.u32(b.clusters);
        self.u32(b.live_calls);
        self.u32(b.mem_mib);
    }

    fn tightening(&mut self, t: &Tightening) {
        match &t.min_effect {
            None => self.u8(0),
            Some(m) => {
                self.u8(1);
                self.money(m);
            }
        }
        match &t.ni_margin {
            None => self.u8(0),
            Some(m) => {
                self.u8(1);
                self.money(m);
            }
        }
        let len = u32::try_from(t.endpoints.len()).expect("endpoints len fits in u32");
        self.u32(len);
        for ep in &t.endpoints {
            self.string(&ep.0);
        }
    }

    fn option_tightening(&mut self, t: &Option<Tightening>) {
        match t {
            None => self.u8(0),
            Some(inner) => {
                self.u8(1);
                self.tightening(inner);
            }
        }
    }

    fn reason(&mut self, r: &Reason) {
        self.string(&r.code.0);
        match r.evidence {
            None => self.u8(0),
            Some(c) => {
                self.u8(1);
                self.digest32(c.0);
            }
        }
    }

    fn disposition(&mut self, d: &Disposition) {
        match d {
            Disposition::Promote => self.u8(0),
            Disposition::Refuse(codes) => {
                self.u8(1);
                let len = u32::try_from(codes.len()).expect("refusal code list fits in u32");
                self.u32(len);
                for c in codes {
                    self.u16(c.0);
                }
            }
            Disposition::Inconclusive(reason) => {
                self.u8(2);
                self.reason(reason);
            }
            Disposition::Ineligible(code) => {
                self.u8(3);
                self.u16(code.0);
            }
            Disposition::Withdrawn => self.u8(4),
            Disposition::BudgetExhausted => self.u8(5),
        }
    }

    fn determinism_class(&mut self, d: DeterminismClass) {
        let tag = match d {
            DeterminismClass::Exact => 0,
            DeterminismClass::BitwisePortable => 1,
            DeterminismClass::DeterministicPerIsa => 2,
            DeterminismClass::ThreadVariant => 3,
        };
        self.u8(tag);
    }

    fn receipt_core_fields(&mut self, c: &ReceiptCore) {
        self.digest32(c.request);
        self.u32(c.index);
        self.disposition(&c.disposition);
        self.ratio(c.alpha_spent);
        self.digest32(c.family.0);
        self.digest32(c.executed.0);
        self.determinism_class(c.det);
        self.digest32(c.test_contract.0);
        self.digest32(c.sealed_detail);
    }

    fn quote_body_fields(&mut self, q: &QuoteBody) {
        self.digest32(q.campaign.0);
        self.digest32(q.contract.0);
        self.digest32(q.request);
        self.u32(q.index);
        self.ratio(q.alpha_i);
        let len = u32::try_from(q.n.len()).expect("n len fits in u32");
        self.u32(len);
        for &count in &q.n {
            self.u32(count);
        }
        self.budget(&q.cost);
        self.digest32(q.head.0);
        self.forest_time(q.expires_at);
    }

    fn class_commitment(&mut self, cc: &ClassCommitment) {
        self.string(cc.id());
        self.digest32(cc.digest());
    }

    fn into_bytes(self) -> Vec<u8> {
        self.buf
    }
}

struct Decoder<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Decoder<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn finish(self) -> Result<(), Refusal> {
        if self.pos != self.data.len() {
            return Err(refuse_218("gym.wire.trailing_bytes"));
        }
        Ok(())
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], Refusal> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| refuse_218("gym.wire.short_bytes"))?;
        if end > self.data.len() {
            return Err(refuse_218("gym.wire.short_bytes"));
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, Refusal> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, Refusal> {
        let b: [u8; 2] = self.take(2)?.try_into().expect("2 bytes");
        Ok(u16::from_le_bytes(b))
    }

    fn u32(&mut self) -> Result<u32, Refusal> {
        let b: [u8; 4] = self.take(4)?.try_into().expect("4 bytes");
        Ok(u32::from_le_bytes(b))
    }

    fn u64(&mut self) -> Result<u64, Refusal> {
        let b: [u8; 8] = self.take(8)?.try_into().expect("8 bytes");
        Ok(u64::from_le_bytes(b))
    }

    fn i64(&mut self) -> Result<i64, Refusal> {
        let b: [u8; 8] = self.take(8)?.try_into().expect("8 bytes");
        Ok(i64::from_le_bytes(b))
    }

    fn i128(&mut self) -> Result<i128, Refusal> {
        let b: [u8; 16] = self.take(16)?.try_into().expect("16 bytes");
        Ok(i128::from_le_bytes(b))
    }

    fn version(&mut self) -> Result<(), Refusal> {
        let v = self.u16()?;
        if v != FORMAT_VERSION_V1 {
            return Err(refuse_218("gym.wire.unknown_version"));
        }
        Ok(())
    }

    fn option_tag(&mut self) -> Result<bool, Refusal> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(refuse_218("gym.wire.option_tag")),
        }
    }

    fn digest32(&mut self) -> Result<Digest32, Refusal> {
        let b: [u8; 32] = self.take(32)?.try_into().expect("32 bytes");
        Ok(Digest32(b))
    }

    fn signature(&mut self) -> Result<Signature, Refusal> {
        let b: [u8; 64] = self.take(64)?.try_into().expect("64 bytes");
        Ok(Signature(b))
    }

    fn string(&mut self) -> Result<String, Refusal> {
        let len = self.u32()? as usize;
        if len > self.remaining() {
            return Err(refuse_218("gym.wire.short_string"));
        }
        let raw = self.take(len)?;
        let s = std::str::from_utf8(raw).map_err(|_| refuse_218("gym.wire.invalid_utf8"))?;
        Ok(s.to_owned())
    }

    fn vec_count(&mut self, min_elem_bytes: usize) -> Result<usize, Refusal> {
        let count = self.u32()? as usize;
        let max_possible = self
            .remaining()
            .checked_div(min_elem_bytes)
            .unwrap_or(self.remaining());
        if count > max_possible {
            return Err(refuse_218("gym.wire.short_vec"));
        }
        Ok(count)
    }

    fn forest_time(&mut self) -> Result<ForestTime, Refusal> {
        Ok(ForestTime::from_micros(self.i64()?))
    }

    fn ratio(&mut self) -> Result<Ratio, Refusal> {
        let num = self.i64()?;
        let den = self.u64()?;
        if den == 0 {
            return Err(refuse_218("gym.wire.ratio.zero_den"));
        }
        let reduced = Ratio::from_parts(num, den).map_err(|_| refuse_218("gym.wire.ratio"))?;
        // Strict lowest-terms check: noncanonical pairs like 2/4 or 0/2 refuse 218.
        if reduced.num() != num || reduced.den() != den {
            return Err(refuse_218("gym.wire.ratio.not_lowest_terms"));
        }
        Ok(reduced)
    }

    fn money(&mut self) -> Result<Money, Refusal> {
        let code = self.string()?;
        if code.is_empty() {
            return Err(refuse_218("gym.wire.money.unit_code"));
        }
        let version = self.u16()?;
        let basis = MoneyBasisId(self.digest32()?);
        let mantissa = self.i128()?;
        Ok(Money {
            unit: FaUnitRef { code, version },
            basis,
            mantissa,
        })
    }

    fn budget(&mut self) -> Result<Budget, Refusal> {
        Ok(Budget {
            core_s: self.u64()?,
            clusters: self.u32()?,
            live_calls: self.u32()?,
            mem_mib: self.u32()?,
        })
    }

    fn tightening(&mut self) -> Result<Tightening, Refusal> {
        let min_effect = if self.option_tag()? {
            Some(self.money()?)
        } else {
            None
        };
        let ni_margin = if self.option_tag()? {
            Some(self.money()?)
        } else {
            None
        };
        let count = self.vec_count(5)?; // u32 len + >= 1 byte slug
        let mut endpoints = Vec::with_capacity(count);
        for _ in 0..count {
            endpoints.push(EndpointId::new(self.string()?)?);
        }
        Ok(Tightening {
            min_effect,
            ni_margin,
            endpoints,
        })
    }

    fn option_tightening(&mut self) -> Result<Option<Tightening>, Refusal> {
        if self.option_tag()? {
            Ok(Some(self.tightening()?))
        } else {
            Ok(None)
        }
    }

    fn reason(&mut self) -> Result<Reason, Refusal> {
        let raw_code = self.string()?;
        let code = CodeId::new(raw_code).map_err(|_| refuse_218("gym.wire.reason.code"))?;
        let evidence = if self.option_tag()? {
            Some(ClaimId(self.digest32()?))
        } else {
            None
        };
        Ok(Reason { code, evidence })
    }

    fn disposition(&mut self) -> Result<Disposition, Refusal> {
        match self.u8()? {
            0 => Ok(Disposition::Promote),
            1 => {
                let count = self.vec_count(2)?;
                let mut codes = Vec::with_capacity(count);
                for _ in 0..count {
                    codes.push(RefusalCode(self.u16()?));
                }
                Ok(Disposition::Refuse(codes))
            }
            2 => Ok(Disposition::Inconclusive(self.reason()?)),
            3 => Ok(Disposition::Ineligible(RefusalCode(self.u16()?))),
            4 => Ok(Disposition::Withdrawn),
            5 => Ok(Disposition::BudgetExhausted),
            _ => Err(refuse_218("gym.wire.disposition_tag")),
        }
    }

    fn determinism_class(&mut self) -> Result<DeterminismClass, Refusal> {
        match self.u8()? {
            0 => Ok(DeterminismClass::Exact),
            1 => Ok(DeterminismClass::BitwisePortable),
            2 => Ok(DeterminismClass::DeterministicPerIsa),
            3 => Ok(DeterminismClass::ThreadVariant),
            _ => Err(refuse_218("gym.wire.determinism_class_tag")),
        }
    }

    fn receipt_core_fields(&mut self) -> Result<ReceiptCore, Refusal> {
        Ok(ReceiptCore {
            request: self.digest32()?,
            index: self.u32()?,
            disposition: self.disposition()?,
            alpha_spent: self.ratio()?,
            family: FamilyDigest(self.digest32()?),
            executed: ControllerDigest(self.digest32()?),
            det: self.determinism_class()?,
            test_contract: TaskContractDigest(self.digest32()?),
            sealed_detail: self.digest32()?,
        })
    }

    fn quote_body_fields(&mut self) -> Result<QuoteBody, Refusal> {
        let campaign = CampaignId(self.digest32()?);
        let contract = TaskContractDigest(self.digest32()?);
        let request = self.digest32()?;
        let index = self.u32()?;
        let alpha_i = self.ratio()?;
        let count = self.vec_count(4)?;
        let mut n = Vec::with_capacity(count);
        for _ in 0..count {
            n.push(self.u32()?);
        }
        let cost = self.budget()?;
        let head = TranscriptRoot(self.digest32()?);
        let expires_at = self.forest_time()?;
        Ok(QuoteBody {
            campaign,
            contract,
            request,
            index,
            alpha_i,
            n,
            cost,
            head,
            expires_at,
        })
    }

    fn class_commitment(&mut self) -> Result<ClassCommitment, Refusal> {
        let id = self.string()?;
        if id.is_empty() {
            return Err(refuse_218("gym.wire.class_commitment.id"));
        }
        let digest = self.digest32()?;
        Ok(ClassCommitment::new(id, digest))
    }
}

// ---------------------------------------------------------------------------
// to_canonical / from_canonical implementations (BD-865)
// ---------------------------------------------------------------------------

impl Budget {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.budget(self);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let v = dec.budget()?;
        dec.finish()?;
        Ok(v)
    }
}

impl Tightening {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.tightening(self);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let v = dec.tightening()?;
        dec.finish()?;
        Ok(v)
    }
}

impl Reason {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.reason(self);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let v = dec.reason()?;
        dec.finish()?;
        Ok(v)
    }
}

impl Disposition {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.disposition(self);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let v = dec.disposition()?;
        dec.finish()?;
        Ok(v)
    }
}

impl EstimateRequest {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.digest32(self.campaign.0);
        enc.u32(self.index);
        enc.digest32(self.candidate.0);
        enc.budget(&self.budget);
        enc.digest32(self.contract.0);
        enc.option_tightening(&self.tighten);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let campaign = CampaignId(dec.digest32()?);
        let index = dec.u32()?;
        let candidate = PolicyDigest(dec.digest32()?);
        let budget = dec.budget()?;
        let contract = TaskContractDigest(dec.digest32()?);
        let tighten = dec.option_tightening()?;
        dec.finish()?;
        Ok(Self {
            campaign,
            index,
            candidate,
            budget,
            contract,
            tighten,
        })
    }
}

impl ConfirmationRequest {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.digest32(self.campaign.0);
        enc.u32(self.index);
        enc.digest32(self.candidate.0);
        enc.budget(&self.budget);
        enc.digest32(self.quote.0);
        enc.digest32(self.contract.0);
        enc.option_tightening(&self.tighten);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let campaign = CampaignId(dec.digest32()?);
        let index = dec.u32()?;
        let candidate = PolicyDigest(dec.digest32()?);
        let budget = dec.budget()?;
        let quote = QuoteId(dec.digest32()?);
        let contract = TaskContractDigest(dec.digest32()?);
        let tighten = dec.option_tightening()?;
        dec.finish()?;
        Ok(Self {
            campaign,
            index,
            candidate,
            budget,
            quote,
            contract,
            tighten,
        })
    }
}

impl QuoteBody {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.quote_body_fields(self);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let body = dec.quote_body_fields()?;
        dec.finish()?;
        Ok(body)
    }
}

impl Quote {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.digest32(self.id.0);
        enc.quote_body_fields(&self.body());
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let id = QuoteId(dec.digest32()?);
        let body = dec.quote_body_fields()?;
        dec.finish()?;
        Ok(Self {
            id,
            campaign: body.campaign,
            contract: body.contract,
            request: body.request,
            index: body.index,
            alpha_i: body.alpha_i,
            n: body.n,
            cost: body.cost,
            head: body.head,
            expires_at: body.expires_at,
        })
    }
}

impl ReceiptCore {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.receipt_core_fields(self);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let core = dec.receipt_core_fields()?;
        dec.finish()?;
        Ok(core)
    }
}

impl SealerAttestation {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.digest32(self.key.0);
        enc.signature(self.sig);
        enc.forest_time(self.released_at);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let key = KeyId(dec.digest32()?);
        let sig = dec.signature()?;
        let released_at = dec.forest_time()?;
        dec.finish()?;
        Ok(Self {
            key,
            sig,
            released_at,
        })
    }
}

impl Receipt {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.receipt_core_fields(&self.core);
        enc.digest32(self.transcript.0);
        enc.digest32(self.sealer.key.0);
        enc.signature(self.sealer.sig);
        enc.forest_time(self.sealer.released_at);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let core = dec.receipt_core_fields()?;
        let transcript = TranscriptRoot(dec.digest32()?);
        let key = KeyId(dec.digest32()?);
        let sig = dec.signature()?;
        let released_at = dec.forest_time()?;
        dec.finish()?;
        Ok(Self {
            core,
            transcript,
            sealer: SealerAttestation {
                key,
                sig,
                released_at,
            },
        })
    }
}

impl TranscriptEntry {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        match self {
            Self::Opened {
                family,
                classes,
                seed_root,
            } => {
                enc.u8(0);
                enc.digest32(family.0);
                let len = u32::try_from(classes.len()).expect("classes len fits in u32");
                enc.u32(len);
                for cc in classes {
                    enc.class_commitment(cc);
                }
                enc.digest32(*seed_root);
            }
            Self::Admitted {
                index,
                request,
                alpha_i,
                slots,
            } => {
                enc.u8(1);
                enc.u32(*index);
                enc.digest32(*request);
                enc.ratio(*alpha_i);
                enc.u32(*slots);
            }
            Self::Finalized { index, core } => {
                enc.u8(2);
                enc.u32(*index);
                enc.digest32(*core);
            }
            Self::Closed { retired_seed } => {
                enc.u8(3);
                enc.digest32(*retired_seed);
            }
        }
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let entry = match dec.u8()? {
            0 => {
                let family = FamilyDigest(dec.digest32()?);
                let count = dec.vec_count(37)?; // u32 len + >=1 byte id + 32-byte digest
                let mut classes = Vec::with_capacity(count);
                for _ in 0..count {
                    classes.push(dec.class_commitment()?);
                }
                let seed_root = dec.digest32()?;
                Self::Opened {
                    family,
                    classes,
                    seed_root,
                }
            }
            1 => {
                let index = dec.u32()?;
                let request = dec.digest32()?;
                let alpha_i = dec.ratio()?;
                let slots = dec.u32()?;
                Self::Admitted {
                    index,
                    request,
                    alpha_i,
                    slots,
                }
            }
            2 => {
                let index = dec.u32()?;
                let core = dec.digest32()?;
                Self::Finalized { index, core }
            }
            3 => {
                let retired_seed = dec.digest32()?;
                Self::Closed { retired_seed }
            }
            _ => return Err(refuse_218("gym.wire.transcript_entry_tag")),
        };
        dec.finish()?;
        Ok(entry)
    }
}

impl TranscriptHead {
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.version();
        enc.digest32(self.root.0);
        enc.u64(self.entries);
        enc.signature(self.sig);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        dec.version()?;
        let root = TranscriptRoot(dec.digest32()?);
        let entries = dec.u64()?;
        let sig = dec.signature()?;
        dec.finish()?;
        Ok(Self { root, entries, sig })
    }
}

impl CommitResult {
    /// Exact §27.7 commit reply payload: `u32le index` followed by `u32le len || UTF-8 JobId`.
    #[must_use]
    pub fn to_canonical(&self) -> Vec<u8> {
        let mut enc = Encoder::new();
        enc.u32(self.index);
        enc.string(&self.job_id);
        enc.into_bytes()
    }

    pub fn from_canonical(b: &[u8]) -> Result<Self, Refusal> {
        let mut dec = Decoder::new(b);
        let index = dec.u32()?;
        let job_id = dec.string()?;
        if job_id.is_empty() {
            return Err(refuse_218("gym.wire.commit_result.job_id"));
        }
        dec.finish()?;
        Ok(Self { index, job_id })
    }
}

// ---------------------------------------------------------------------------
// Domain-separated digests & Ed25519 signing preimages (BD-865)
// ---------------------------------------------------------------------------

/// `derive_key("FMT-CREQ-1/quote")` over the §12 canonical bytes of every `Quote` field except `id`.
#[must_use]
pub fn quote_id(q: &QuoteBody) -> QuoteId {
    QuoteId(Digest32::derive(CTX_QUOTE_ID, &q.to_canonical()))
}

fn encode_request_digest_preimage(
    principal: u32,
    campaign: CampaignId,
    contract: TaskContractDigest,
    candidate: PolicyDigest,
    budget: &Budget,
    tighten: &Option<Tightening>,
) -> Vec<u8> {
    let mut enc = Encoder::new();
    enc.version();
    enc.u32(principal);
    enc.digest32(campaign.0);
    enc.digest32(contract.0);
    enc.digest32(candidate.0);
    enc.budget(budget);
    enc.option_tightening(tighten);
    enc.into_bytes()
}

/// `derive_key("FMT-CREQ-1/request")` over the §12 canonical bytes of `principal` (socket-authenticated
/// peer uid), `campaign`, `contract`, `candidate`, resolved `budget`, and `tighten`. Never binds `quote`.
#[must_use]
pub fn request_digest(principal: u32, r: &ConfirmationRequest) -> Digest32 {
    let preimage = encode_request_digest_preimage(
        principal,
        r.campaign,
        r.contract,
        r.candidate,
        &r.budget,
        &r.tighten,
    );
    Digest32::derive(CTX_REQUEST_DIGEST, &preimage)
}

/// Matching request digest computed from an `EstimateRequest` (identical preimage to `request_digest`).
#[must_use]
pub fn estimate_request_digest(principal: u32, r: &EstimateRequest) -> Digest32 {
    let preimage = encode_request_digest_preimage(
        principal,
        r.campaign,
        r.contract,
        r.candidate,
        &r.budget,
        &r.tighten,
    );
    Digest32::derive(CTX_REQUEST_DIGEST, &preimage)
}

/// `derive_key("FMT-RECEIPT-1/core")` of `ReceiptCore`'s §12 canonical bytes (`Finalized.core`).
#[must_use]
pub fn core_digest(c: &ReceiptCore) -> Digest32 {
    Digest32::derive(CTX_RECEIPT_CORE, &c.to_canonical())
}

/// `root_i = derive_key("FMT-TRANSCRIPT-1/entry")` over `root_{i-1} || entry.to_canonical()`.
#[must_use]
pub fn transcript_next(prev: &TranscriptRoot, e: &TranscriptEntry) -> TranscriptRoot {
    let entry_bytes = e.to_canonical();
    let mut preimage = Vec::with_capacity(32 + entry_bytes.len());
    preimage.extend_from_slice(&prev.0.0);
    preimage.extend_from_slice(&entry_bytes);
    TranscriptRoot(Digest32::derive(CTX_TRANSCRIPT_ENTRY, &preimage))
}

/// `FMT-TRANSCRIPT-1/head || NUL ||` the head's §12 canonical bytes without `sig`.
#[must_use]
pub fn head_signing_bytes(h: &TranscriptHead) -> Vec<u8> {
    let mut enc = Encoder::new();
    enc.buf.extend_from_slice(SIGN_PREFIX_TRANSCRIPT_HEAD);
    enc.version();
    enc.digest32(h.root.0);
    enc.u64(h.entries);
    enc.into_bytes()
}

/// `FMT-RECEIPT-1/attestation || NUL ||` the `Receipt`'s §12 canonical bytes with `sealer.sig` omitted.
#[must_use]
pub fn attestation_signing_bytes(r: &Receipt) -> Vec<u8> {
    let mut enc = Encoder::new();
    enc.buf.extend_from_slice(SIGN_PREFIX_RECEIPT_ATTESTATION);
    enc.version();
    enc.receipt_core_fields(&r.core);
    enc.digest32(r.transcript.0);
    enc.digest32(r.sealer.key.0);
    enc.forest_time(r.sealer.released_at);
    enc.into_bytes()
}

// ---------------------------------------------------------------------------
// §27.7 u32le length-prefixed framing (<= 1 MiB, tags 0..=3, reply status 0/1)
// ---------------------------------------------------------------------------

/// Wrap a raw payload in a §27.7 frame: `u32le length || payload`.
///
/// Refuses `FFOREST-REF-110` (exit 2) when `payload.len() > MAX_FRAME_LEN` (1 MiB).
pub fn encode_frame(payload: &[u8]) -> Result<Vec<u8>, Refusal> {
    if payload.len() > MAX_FRAME_LEN {
        return Err(refuse_110("gym.wire.frame.too_large"));
    }
    let len = u32::try_from(payload.len()).expect("<= 1 MiB fits in u32");
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

/// Validate a §27.7 frame header and extract its payload slice.
///
/// - A length prefix strictly greater than `MAX_FRAME_LEN` (1,048,576) refuses `FFOREST-REF-110` (exit 2)
///   immediately so callers close the connection without allocating.
/// - Short headers (< 4 bytes) or payload length mismatches refuse `FFOREST-REF-218` (exit 8).
pub fn decode_frame(frame: &[u8]) -> Result<&[u8], Refusal> {
    if frame.len() < 4 {
        return Err(refuse_218("gym.wire.frame.short_header"));
    }
    let len = u32::from_le_bytes(frame[..4].try_into().expect("4 bytes")) as usize;
    if len > MAX_FRAME_LEN {
        return Err(refuse_110("gym.wire.frame.too_large"));
    }
    let payload = &frame[4..];
    if payload.len() != len {
        return Err(refuse_218("gym.wire.frame.length_mismatch"));
    }
    Ok(payload)
}

/// Encode an agent request frame (`u32le len || u8 call_tag || payload`).
pub fn encode_request_frame(req: &SealerRequest) -> Result<Vec<u8>, Refusal> {
    let mut payload = Vec::new();
    match req {
        SealerRequest::Estimate(est) => {
            payload.push(CALL_TAG_ESTIMATE);
            payload.extend_from_slice(&est.to_canonical());
        }
        SealerRequest::Commit(creq) => {
            payload.push(CALL_TAG_COMMIT);
            payload.extend_from_slice(&creq.to_canonical());
        }
        SealerRequest::Receipt(digest) => {
            payload.push(CALL_TAG_RECEIPT);
            payload.extend_from_slice(&digest.0);
        }
        SealerRequest::Status(campaign) => {
            payload.push(CALL_TAG_STATUS);
            payload.extend_from_slice(&campaign.0.0);
        }
    }
    encode_frame(&payload)
}

/// Decode an agent request frame (tags 0..=3 only; any other tag refuses `218`).
pub fn decode_request_frame(frame: &[u8]) -> Result<SealerRequest, Refusal> {
    let payload = decode_frame(frame)?;
    let (&tag, rest) = payload
        .split_first()
        .ok_or_else(|| refuse_218("gym.wire.request.empty"))?;
    match tag {
        CALL_TAG_ESTIMATE => Ok(SealerRequest::Estimate(EstimateRequest::from_canonical(
            rest,
        )?)),
        CALL_TAG_COMMIT => Ok(SealerRequest::Commit(ConfirmationRequest::from_canonical(
            rest,
        )?)),
        CALL_TAG_RECEIPT => {
            if rest.len() != 32 {
                return Err(refuse_218("gym.wire.request.receipt_digest_len"));
            }
            let d: [u8; 32] = rest.try_into().expect("32 bytes");
            Ok(SealerRequest::Receipt(Digest32(d)))
        }
        CALL_TAG_STATUS => {
            if rest.len() != 32 {
                return Err(refuse_218("gym.wire.request.status_campaign_len"));
            }
            let d: [u8; 32] = rest.try_into().expect("32 bytes");
            Ok(SealerRequest::Status(CampaignId(Digest32(d))))
        }
        _ => Err(refuse_218("gym.wire.request.unknown_call_tag")),
    }
}

/// Encode a sealer reply frame (`u32le len || u8 status || payload`).
///
/// Status `0` carries the call-specific §12 binary result; status `1` carries the P-8 JSON of the S0 `Refusal`.
pub fn encode_reply_frame(reply: &SealerReply) -> Result<Vec<u8>, Refusal> {
    let mut payload = Vec::new();
    match reply {
        SealerReply::Estimate(q) => {
            payload.push(REPLY_STATUS_OK);
            payload.extend_from_slice(&q.to_canonical());
        }
        SealerReply::Commit(res) => {
            payload.push(REPLY_STATUS_OK);
            payload.extend_from_slice(&res.to_canonical());
        }
        SealerReply::Receipt(r) => {
            payload.push(REPLY_STATUS_OK);
            payload.extend_from_slice(&r.to_canonical());
        }
        SealerReply::Status(h) => {
            payload.push(REPLY_STATUS_OK);
            payload.extend_from_slice(&h.to_canonical());
        }
        SealerReply::Refusal(refusal) => {
            payload.push(REPLY_STATUS_REFUSAL);
            let p8_bytes = canonical::encode(&refusal.to_value())
                .map_err(|_| refuse_218("gym.wire.reply.refusal_encode"))?;
            payload.extend_from_slice(&p8_bytes);
        }
    }
    encode_frame(&payload)
}

/// Decode a sealer reply frame for a known [`CallKind`].
pub fn decode_reply_frame(call: CallKind, frame: &[u8]) -> Result<SealerReply, Refusal> {
    let payload = decode_frame(frame)?;
    let (&status, rest) = payload
        .split_first()
        .ok_or_else(|| refuse_218("gym.wire.reply.empty"))?;
    match status {
        REPLY_STATUS_OK => match call {
            CallKind::Estimate => Ok(SealerReply::Estimate(Quote::from_canonical(rest)?)),
            CallKind::Commit => Ok(SealerReply::Commit(CommitResult::from_canonical(rest)?)),
            CallKind::Receipt => Ok(SealerReply::Receipt(Receipt::from_canonical(rest)?)),
            CallKind::Status => Ok(SealerReply::Status(TranscriptHead::from_canonical(rest)?)),
        },
        REPLY_STATUS_REFUSAL => {
            let val = canonical::decode(rest)
                .map_err(|_| refuse_218("gym.wire.reply.refusal_p8_decode"))?;
            let refusal = Refusal::from_value(&val)
                .map_err(|_| refuse_218("gym.wire.reply.refusal_invalid"))?;
            let reencoded = canonical::encode(&refusal.to_value())
                .map_err(|_| refuse_218("gym.wire.reply.refusal_reencode"))?;
            if reencoded != rest {
                return Err(refuse_218("gym.wire.reply.refusal_noncanonical"));
            }
            Ok(SealerReply::Refusal(refusal))
        }
        _ => Err(refuse_218("gym.wire.reply.unknown_status")),
    }
}

// ---------------------------------------------------------------------------
// JSON projection helpers (§10.6 P-8 DTO forms — projection ONLY, never persisted)
// ---------------------------------------------------------------------------

/// Format a `Ratio` in §10.6 P-8 lowest-terms `"num/den"` form (`den >= 1`, sign only on `num`).
#[must_use]
pub fn format_p8_ratio(r: Rate) -> String {
    format!("{}/{}", r.num(), r.den())
}

/// Parse a §10.6 P-8 lowest-terms `"num/den"` string; any other spelling refuses `218`.
pub fn parse_p8_ratio(s: &str) -> Result<Rate, Refusal> {
    let (num_s, den_s) = s
        .split_once('/')
        .ok_or_else(|| refuse_218("gym.wire.ratio.p8_format"))?;
    if num_s.is_empty()
        || den_s.is_empty()
        || num_s.starts_with('+')
        || den_s.starts_with('+')
        || den_s.starts_with('-')
    {
        return Err(refuse_218("gym.wire.ratio.p8_sign"));
    }
    let num: i64 = num_s
        .parse()
        .map_err(|_| refuse_218("gym.wire.ratio.p8_num"))?;
    let den: u64 = den_s
        .parse()
        .map_err(|_| refuse_218("gym.wire.ratio.p8_den"))?;
    if den == 0 {
        return Err(refuse_218("gym.wire.ratio.p8_zero_den"));
    }
    let r = Ratio::from_parts(num, den).map_err(|_| refuse_218("gym.wire.ratio.p8_overflow"))?;
    // Reject leading zeros, "-0/1", or unreduced fractions by exact canonical string comparison.
    if format_p8_ratio(r) != s {
        return Err(refuse_218("gym.wire.ratio.p8_noncanonical"));
    }
    Ok(r)
}

impl Quote {
    /// P-8 JSON projection of a `Quote` (for human/robot inspection only; persisted bytes use `to_canonical`).
    #[must_use]
    pub fn to_p8_projection(&self) -> Value {
        Value::object([
            ("alpha_i", Value::str(format_p8_ratio(self.alpha_i))),
            ("campaign", self.campaign.0.to_value()),
            ("contract", self.contract.0.to_value()),
            (
                "cost",
                Value::object([
                    ("clusters", Value::Int(i128::from(self.cost.clusters))),
                    ("core_s", Value::Int(i128::from(self.cost.core_s))),
                    ("live_calls", Value::Int(i128::from(self.cost.live_calls))),
                    ("mem_mib", Value::Int(i128::from(self.cost.mem_mib))),
                ]),
            ),
            ("expires_at", self.expires_at.to_value()),
            ("head", self.head.0.to_value()),
            ("id", self.id.0.to_value()),
            ("index", Value::Int(i128::from(self.index))),
            (
                "n",
                Value::Array(self.n.iter().map(|&v| Value::Int(i128::from(v))).collect()),
            ),
            ("request", self.request.to_value()),
        ])
    }
}
