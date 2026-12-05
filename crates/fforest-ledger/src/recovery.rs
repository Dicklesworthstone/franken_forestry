//! `FMT-RECOVERY-1` (`RecoveryManifest`, `RecoveryReceipt`), synthetic fixture backup cipher,
//! clean-host offline restoration drill, post-cut synthetic authority reconciliation, pinned
//! pre-N−1 reader (v1/v2/v3 family), signed tombstone journal, and production `RetentionIndex` /
//! `ReaderIndex` feeding BD-067's `243` check (BD-652; ADR-LEDGER-03, ADR-LEDGER-06, §12.4–§12.6,
//! §28.8, OPEN-LEDGER-2, B3D-WP-00-46, B3D-WP-02a-12, B3D-WP-02b-03/-16, B3D-LEAD-05/-09).
//!
//! All recovery Ed25519 signing/verification calls are confined to this module
//! (`fforest-ledger::recovery`, matching `FF-ED25519-00` `confined_to`). Synthetic keys are
//! generated from `fforest-runtime::entropy` (`KeyId = SHA-256(pub)`); Real recovery signing and
//! the Real backup cipher remain gated on OPEN-AUTH-1 and owner cipher selection.

use crate::cas::CasStore;
use crate::ed25519;
use crate::ledger::store::{CellJournal, StoreOptions};
use crate::replay::{Availability, ReaderIndex, RetentionIndex, RetentionRecord};
use crate::witness::{WitnessKeys, verify_offline};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{Anchor, Digest32, HumanActId, LedgerCell, OccurrenceId, Sha256, WorldKind};
use fforest_core::refusal::{Refusal, RefusalCode};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// BLAKE3 `derive_key` context for `RecoveryManifest` P-8 v1 digest.
pub const MANIFEST_CONTEXT: &str = "FMT-RECOVERY-1/manifest";
/// BLAKE3 `derive_key` context for `RecoveryReceipt` P-8 v1 digest.
pub const RECEIPT_CONTEXT: &str = "FMT-RECOVERY-1/receipt";
/// Ed25519 signing prefix for `RecoveryManifest` (`context || NUL || P-8 bytes`; B3D-LEAD-05).
pub const MANIFEST_SIGN_PREFIX: &[u8] = b"FMT-RECOVERY-1/manifest\0";
/// Ed25519 signing prefix for `RecoveryReceipt` (`context || NUL || P-8 bytes`; B3D-LEAD-05).
pub const RECEIPT_SIGN_PREFIX: &[u8] = b"FMT-RECOVERY-1/receipt\0";
/// Ed25519 signing prefix for the synthetic off-primary authority journal.
pub const AUTHORITY_SIGN_PREFIX: &[u8] = b"FMT-RECOVERY-1/authority-journal\0";
/// Ed25519 signing prefix for the signed tombstone journal.
pub const TOMBSTONE_SIGN_PREFIX: &[u8] = b"FMT-RECOVERY-1/tombstone-journal\0";

/// Test-only backup cipher name recorded in fixture backup metadata (never admitted for Real).
pub const FIXTURE_CIPHER_NAME: &str = "FIXTURE-CIPHER-SYNTHETIC-ONLY-M0";

/// OPEN-LEDGER-2 default synthetic drill RPO target (24 hours in seconds).
pub const OPEN_LEDGER_2_RPO_TARGET_S: u64 = 24 * 3600;
/// OPEN-LEDGER-2 default synthetic drill RTO target (1 day in seconds).
pub const OPEN_LEDGER_2_RTO_TARGET_S: u64 = 24 * 3600;

/// Current version `N` of the v1/v2/v3 archive test family (N = 3, N−1 = 2, pre-N−1 = 1).
pub const ARCHIVE_CURRENT_VERSION: u16 = 3;
/// Magic prefix for the v1/v2/v3 archive test family.
const ARCHIVE_MAGIC: &[u8; 5] = b"FFARC";

fn make_refusal(code: u16, locator: &str) -> Refusal {
    Refusal::at(RefusalCode(code), locator).expect("registered refusal and valid dotted locator")
}

fn sanitize_seg(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '=' | ':') {
                c
            } else {
                '-'
            }
        })
        .collect()
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex_decode_64(s: &str) -> Result<[u8; 64], Refusal> {
    if s.len() != 128 {
        return Err(make_refusal(218, "recovery.sig.hex_len"));
    }
    let mut out = [0u8; 64];
    for i in 0..64 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
            .map_err(|_| make_refusal(218, "recovery.sig.hex"))?;
    }
    Ok(out)
}

fn hex_decode_32(s: &str) -> Result<[u8; 32], Refusal> {
    let d = Digest32::from_hex_full(s).map_err(|_| make_refusal(218, "recovery.hex32"))?;
    Ok(d.0)
}

fn world_label(world: &WorldKind) -> String {
    match world {
        WorldKind::Sim { world, .. } => format!("sim-{}", &world.0.to_hex()[..12]),
        WorldKind::Replay { as_of } => format!("replay-{}", &as_of.anchor().digest().to_hex()[..12]),
        WorldKind::Shadow { tenant } => format!("shadow-{}", sanitize_seg(tenant.as_str())),
        WorldKind::Real { tenant } => format!("real-{}", sanitize_seg(tenant.as_str())),
    }
}

/// Build an `FFOREST-REF-241 RestorePending` (exit 6) reporting world, cut, and outstanding
/// proof or object digests.
pub fn restore_pending_refusal(
    world: &WorldKind,
    cut: ForestTime,
    reason: &str,
    outstanding: &[Digest32],
) -> Refusal {
    let mut loc = format!(
        "recovery.pending.world={}.cut={}.reason={}",
        world_label(world),
        cut.as_micros(),
        sanitize_seg(reason)
    );
    for d in outstanding.iter().take(4) {
        loc.push_str(".missing=");
        loc.push_str(&d.to_hex());
    }
    make_refusal(241, &loc)
}

// ------------------------------------------------------------------------------------------------ synthetic keys

/// Synthetic non-Real Ed25519 keypair for the M0 recovery drill (`KeyId = SHA-256(public_key)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyntheticKeypair {
    seed: [u8; 32],
    pub public_key: [u8; 32],
    pub key_id: Sha256,
}

impl SyntheticKeypair {
    /// Generate a fresh synthetic keypair from `fforest-runtime::entropy` (B3D-WP-02b-03).
    pub fn generate() -> Result<Self, Refusal> {
        let mut seed = [0u8; 32];
        fforest_runtime::entropy(&mut seed)?;
        Ok(Self::from_seed(seed))
    }

    /// Construct from an explicit 32-byte synthetic seed (for deterministic goldens/fixtures).
    pub fn from_seed(seed: [u8; 32]) -> Self {
        let public_key = ed25519::public_key_from_seed(&seed);
        let key_id = sha256(&public_key);
        Self {
            seed,
            public_key,
            key_id,
        }
    }

    pub fn sign_prefixed(&self, prefix: &[u8], payload: &[u8]) -> [u8; 64] {
        let mut msg = Vec::with_capacity(prefix.len() + payload.len());
        msg.extend_from_slice(prefix);
        msg.extend_from_slice(payload);
        ed25519::sign(&self.seed, &msg)
    }
}

/// Verify an Ed25519 signature over `prefix || payload`.
pub fn verify_prefixed(
    public_key: &[u8; 32],
    prefix: &[u8],
    payload: &[u8],
    signature: &[u8; 64],
) -> Result<(), Refusal> {
    let mut msg = Vec::with_capacity(prefix.len() + payload.len());
    msg.extend_from_slice(prefix);
    msg.extend_from_slice(payload);
    if ed25519::verify(public_key, &msg, signature) {
        Ok(())
    } else {
        Err(make_refusal(218, "recovery.signature.invalid"))
    }
}

// ------------------------------------------------------------------------------------------------ scoped object index

/// Bind a strictly sorted, unique object digest index under `context` (refuses unsorted or
/// duplicate entries with `FFOREST-REF-218`, exit 8).
pub fn scoped_object_index_digest(
    context: &'static str,
    digests: &[Digest32],
) -> Result<Digest32, Refusal> {
    for pair in digests.windows(2) {
        if pair[0].0 >= pair[1].0 {
            return Err(make_refusal(218, "recovery.object_index.unsorted_or_dup"));
        }
    }
    let arr = Value::Array(digests.iter().map(Canonical::to_value).collect());
    let p8 = canonical::encode(&arr).map_err(|_| make_refusal(218, "recovery.object_index"))?;
    Ok(Digest32::derive(context, &p8))
}

// ------------------------------------------------------------------------------------------------ §12.4 FMT-RECOVERY-1 DTOs

/// §12.4 `FMT-RECOVERY-1` `RecoveryManifest` (exact 14 fields).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryManifest {
    pub world: WorldKind,
    pub scope: Digest32,
    pub anchor: Anchor,
    pub cut: ForestTime,
    pub frames: Digest32,
    pub cas_roots: Digest32,
    pub exports: Digest32,
    pub readers: Digest32,
    pub key_epochs: Digest32,
    pub revocations: Digest32,
    pub reservations: Digest32,
    pub outbox: Digest32,
    pub spending: Digest32,
    pub witnesses: Digest32,
}

impl RecoveryManifest {
    pub fn encode_p8(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| make_refusal(218, "recovery.manifest.encode"))
    }

    pub fn decode_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| make_refusal(218, "recovery.manifest.noncanonical"))?;
        let re = canonical::encode(&val)
            .map_err(|_| make_refusal(218, "recovery.manifest.noncanonical"))?;
        if re != bytes {
            return Err(make_refusal(218, "recovery.manifest.noncanonical"));
        }
        Self::from_value(&val).map_err(|_| make_refusal(218, "recovery.manifest.schema"))
    }

    /// Scoped BLAKE3 digest under `FMT-RECOVERY-1/manifest`.
    pub fn scoped_digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(MANIFEST_CONTEXT, &self.encode_p8()?))
    }

    /// Sign under `FMT-RECOVERY-1/manifest || NUL || P-8 bytes` (refuses `Real` with `325/7`).
    pub fn sign(&self, keypair: &SyntheticKeypair) -> Result<SignedRecoveryManifest, Refusal> {
        if matches!(self.world, WorldKind::Real { .. }) {
            return Err(make_refusal(325, "recovery.manifest.real_gated"));
        }
        let p8 = self.encode_p8()?;
        let sig = keypair.sign_prefixed(MANIFEST_SIGN_PREFIX, &p8);
        Ok(SignedRecoveryManifest {
            manifest: self.clone(),
            key_id: keypair.key_id,
            signature: sig,
        })
    }
}

impl Canonical for RecoveryManifest {
    fn to_value(&self) -> Value {
        Value::object([
            ("anchor", self.anchor.to_value()),
            ("cas_roots", self.cas_roots.to_value()),
            ("cut", self.cut.to_value()),
            ("exports", self.exports.to_value()),
            ("frames", self.frames.to_value()),
            ("key_epochs", self.key_epochs.to_value()),
            ("outbox", self.outbox.to_value()),
            ("readers", self.readers.to_value()),
            ("reservations", self.reservations.to_value()),
            ("revocations", self.revocations.to_value()),
            ("scope", self.scope.to_value()),
            ("spending", self.spending.to_value()),
            ("witnesses", self.witnesses.to_value()),
            ("world", self.world.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let Value::Object(entries) = value else {
            return Err(canonical::Error::new(0, "RecoveryManifest must be object"));
        };
        if entries.len() != 14 {
            return Err(canonical::Error::new(
                0,
                "RecoveryManifest must have 14 fields",
            ));
        }
        let get = |k: &str| {
            value
                .get(k)
                .ok_or_else(|| canonical::Error::new(0, format!("missing `{k}`")))
        };
        Ok(Self {
            world: WorldKind::from_value(get("world")?)?,
            scope: Digest32::from_value(get("scope")?)?,
            anchor: Anchor::from_value(get("anchor")?)?,
            cut: ForestTime::from_value(get("cut")?)?,
            frames: Digest32::from_value(get("frames")?)?,
            cas_roots: Digest32::from_value(get("cas_roots")?)?,
            exports: Digest32::from_value(get("exports")?)?,
            readers: Digest32::from_value(get("readers")?)?,
            key_epochs: Digest32::from_value(get("key_epochs")?)?,
            revocations: Digest32::from_value(get("revocations")?)?,
            reservations: Digest32::from_value(get("reservations")?)?,
            outbox: Digest32::from_value(get("outbox")?)?,
            spending: Digest32::from_value(get("spending")?)?,
            witnesses: Digest32::from_value(get("witnesses")?)?,
        })
    }
}

/// Signed `RecoveryManifest` carrying `KeyId` and Ed25519 signature.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignedRecoveryManifest {
    pub manifest: RecoveryManifest,
    pub key_id: Sha256,
    pub signature: [u8; 64],
}

impl SignedRecoveryManifest {
    pub fn verify(&self, public_key: &[u8; 32]) -> Result<Digest32, Refusal> {
        if sha256(public_key) != self.key_id {
            return Err(make_refusal(218, "recovery.manifest.key_id_mismatch"));
        }
        let p8 = self.manifest.encode_p8()?;
        verify_prefixed(public_key, MANIFEST_SIGN_PREFIX, &p8, &self.signature)?;
        self.manifest.scoped_digest()
    }
}

/// §12.4 `FMT-RECOVERY-1` `RecoveryReceipt` (exact 6 fields).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryReceipt {
    pub manifest: Digest32,
    pub reconciled_anchor: Anchor,
    pub checked_at: ForestTime,
    pub authority_history: Digest32,
    pub gaps: Vec<Digest32>,
    pub approval: Option<HumanActId>,
}

impl RecoveryReceipt {
    pub fn encode_p8(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| make_refusal(218, "recovery.receipt.encode"))
    }

    pub fn decode_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| make_refusal(218, "recovery.receipt.noncanonical"))?;
        let re = canonical::encode(&val)
            .map_err(|_| make_refusal(218, "recovery.receipt.noncanonical"))?;
        if re != bytes {
            return Err(make_refusal(218, "recovery.receipt.noncanonical"));
        }
        Self::from_value(&val).map_err(|_| make_refusal(218, "recovery.receipt.schema"))
    }

    /// Scoped BLAKE3 digest under `FMT-RECOVERY-1/receipt`.
    pub fn scoped_digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(RECEIPT_CONTEXT, &self.encode_p8()?))
    }

    /// Sign under `FMT-RECOVERY-1/receipt || NUL || P-8 bytes`.
    pub fn sign(&self, keypair: &SyntheticKeypair) -> Result<SignedRecoveryReceipt, Refusal> {
        let p8 = self.encode_p8()?;
        let sig = keypair.sign_prefixed(RECEIPT_SIGN_PREFIX, &p8);
        Ok(SignedRecoveryReceipt {
            receipt: self.clone(),
            key_id: keypair.key_id,
            signature: sig,
        })
    }
}

impl Canonical for RecoveryReceipt {
    fn to_value(&self) -> Value {
        let approval_val = match self.approval {
            Some(id) => id.to_value(),
            None => Value::Null,
        };
        Value::object([
            ("approval", approval_val),
            ("authority_history", self.authority_history.to_value()),
            ("checked_at", self.checked_at.to_value()),
            (
                "gaps",
                Value::Array(self.gaps.iter().map(Canonical::to_value).collect()),
            ),
            ("manifest", self.manifest.to_value()),
            ("reconciled_anchor", self.reconciled_anchor.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let Value::Object(entries) = value else {
            return Err(canonical::Error::new(0, "RecoveryReceipt must be object"));
        };
        if entries.len() != 6 {
            return Err(canonical::Error::new(
                0,
                "RecoveryReceipt must have 6 fields",
            ));
        }
        let get = |k: &str| {
            value
                .get(k)
                .ok_or_else(|| canonical::Error::new(0, format!("missing `{k}`")))
        };
        let approval = match get("approval")? {
            Value::Null => None,
            v => Some(HumanActId::from_value(v)?),
        };
        let Value::Array(gap_vals) = get("gaps")? else {
            return Err(canonical::Error::new(0, "gaps must be array"));
        };
        let mut gaps = Vec::with_capacity(gap_vals.len());
        for g in gap_vals {
            gaps.push(Digest32::from_value(g)?);
        }
        Ok(Self {
            manifest: Digest32::from_value(get("manifest")?)?,
            reconciled_anchor: Anchor::from_value(get("reconciled_anchor")?)?,
            checked_at: ForestTime::from_value(get("checked_at")?)?,
            authority_history: Digest32::from_value(get("authority_history")?)?,
            gaps,
            approval,
        })
    }
}

/// Signed `RecoveryReceipt` governing reopening of writes (ADR-LEDGER-06).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignedRecoveryReceipt {
    pub receipt: RecoveryReceipt,
    pub key_id: Sha256,
    pub signature: [u8; 64],
}

impl SignedRecoveryReceipt {
    pub fn verify(&self, public_key: &[u8; 32]) -> Result<Digest32, Refusal> {
        if sha256(public_key) != self.key_id {
            return Err(make_refusal(218, "recovery.receipt.key_id_mismatch"));
        }
        let p8 = self.receipt.encode_p8()?;
        verify_prefixed(public_key, RECEIPT_SIGN_PREFIX, &p8, &self.signature)?;
        self.receipt.scoped_digest()
    }
}

// ------------------------------------------------------------------------------------------------ fixture backup cipher

/// Test-only authenticated fixture cipher for the M0 recovery drill (B3D-WP-02b-16, B3D-LEAD-09 (3)).
///
/// Explicitly marked synthetic-only in backup metadata and refuses `WorldKind::Real`.
/// A wrong key or tampered ciphertext refuses `FFOREST-REF-241` (exit 6) with writes closed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FixtureCipherKey(pub [u8; 32]);

impl FixtureCipherKey {
    pub fn generate() -> Result<Self, Refusal> {
        let mut key = [0u8; 32];
        fforest_runtime::entropy(&mut key)?;
        Ok(Self(key))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EncryptedBlob {
    pub cipher_name: String,
    pub nonce: [u8; 24],
    pub mac: [u8; 32],
    pub ciphertext: Vec<u8>,
}

fn fixture_keystream(key: &[u8; 32], nonce: &[u8; 24], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut counter: u64 = 0;
    let mut input = [0u8; 32 + 24 + 8];
    input[..32].copy_from_slice(key);
    input[32..56].copy_from_slice(nonce);
    while out.len() < len {
        input[56..64].copy_from_slice(&counter.to_le_bytes());
        let block = Digest32::derive("FMT-RECOVERY-1/fixture-cipher/stream", &input);
        let take = (len - out.len()).min(32);
        out.extend_from_slice(&block.0[..take]);
        counter += 1;
    }
    out
}

fn fixture_mac(key: &[u8; 32], nonce: &[u8; 24], ciphertext: &[u8]) -> [u8; 32] {
    let mut material = Vec::with_capacity(32 + 24 + ciphertext.len());
    material.extend_from_slice(key);
    material.extend_from_slice(nonce);
    material.extend_from_slice(ciphertext);
    Digest32::derive("FMT-RECOVERY-1/fixture-cipher/mac", &material).0
}

pub fn fixture_encrypt(
    world: &WorldKind,
    key: &FixtureCipherKey,
    nonce: [u8; 24],
    plaintext: &[u8],
) -> Result<EncryptedBlob, Refusal> {
    if matches!(world, WorldKind::Real { .. }) {
        return Err(make_refusal(325, "recovery.fixture_cipher.real_forbidden"));
    }
    let ks = fixture_keystream(&key.0, &nonce, plaintext.len());
    let ciphertext: Vec<u8> = plaintext.iter().zip(ks.iter()).map(|(a, b)| a ^ b).collect();
    let mac = fixture_mac(&key.0, &nonce, &ciphertext);
    Ok(EncryptedBlob {
        cipher_name: FIXTURE_CIPHER_NAME.to_owned(),
        nonce,
        mac,
        ciphertext,
    })
}

pub fn fixture_decrypt(
    world: &WorldKind,
    cut: ForestTime,
    key: &FixtureCipherKey,
    blob: &EncryptedBlob,
) -> Result<Vec<u8>, Refusal> {
    if blob.cipher_name != FIXTURE_CIPHER_NAME {
        return Err(restore_pending_refusal(world, cut, "unknown_cipher", &[]));
    }
    let expected = fixture_mac(&key.0, &blob.nonce, &blob.ciphertext);
    let diff = expected
        .iter()
        .zip(blob.mac.iter())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b));
    if diff != 0 {
        return Err(restore_pending_refusal(world, cut, "wrong_cipher_key", &[]));
    }
    let ks = fixture_keystream(&key.0, &blob.nonce, blob.ciphertext.len());
    Ok(blob
        .ciphertext
        .iter()
        .zip(ks.iter())
        .map(|(a, b)| a ^ b)
        .collect())
}

// ------------------------------------------------------------------------------------------------ v1/v2/v3 pre-N-1 archive family

/// Test-only format family v1/v2/v3 for ADR-LEDGER-03 pre-N−1 reader verification (B3D-WP-02b-16).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchiveRecord {
    pub version: u16,
    pub label: String,
    pub payload: Vec<u8>,
}

impl ArchiveRecord {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(ARCHIVE_MAGIC);
        out.extend_from_slice(&self.version.to_le_bytes());
        let lb = self.label.as_bytes();
        out.extend_from_slice(&(lb.len() as u32).to_le_bytes());
        out.extend_from_slice(lb);
        out.extend_from_slice(&(self.payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.payload);
        out
    }

    fn decode_raw(bytes: &[u8]) -> Result<Self, Refusal> {
        if bytes.len() < 5 + 2 + 4 + 4 || &bytes[..5] != ARCHIVE_MAGIC {
            return Err(make_refusal(218, "recovery.archive.magic"));
        }
        let version = u16::from_le_bytes([bytes[5], bytes[6]]);
        let mut pos = 7;
        let label_len = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if pos + label_len + 4 > bytes.len() {
            return Err(make_refusal(218, "recovery.archive.trunc"));
        }
        let label = std::str::from_utf8(&bytes[pos..pos + label_len])
            .map_err(|_| make_refusal(218, "recovery.archive.utf8"))?
            .to_owned();
        pos += label_len;
        let payload_len = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        pos += 4;
        if pos + payload_len != bytes.len() {
            return Err(make_refusal(218, "recovery.archive.len"));
        }
        let payload = bytes[pos..pos + payload_len].to_vec();
        Ok(Self {
            version,
            label,
            payload,
        })
    }
}

/// Live N / N−1 archive reader (accepts v3 and v2; rejects v1 older than N−1 with `243`).
pub fn read_live_archive(bytes: &[u8]) -> Result<ArchiveRecord, Refusal> {
    let rec = ArchiveRecord::decode_raw(bytes)?;
    if rec.version == ARCHIVE_CURRENT_VERSION || rec.version == ARCHIVE_CURRENT_VERSION - 1 {
        Ok(rec)
    } else {
        Err(make_refusal(
            243,
            &format!("recovery.archive.reader=FFARC@v{}", rec.version),
        ))
    }
}

/// Pinned historic pre-N−1 v1 reader, running strictly pure with zero effect transport.
#[derive(Clone, Copy, Debug, Default)]
pub struct PinnedV1ArchiveReader;

impl PinnedV1ArchiveReader {
    pub fn read_v1(&self, bytes: &[u8]) -> Result<ArchiveRecord, Refusal> {
        let rec = ArchiveRecord::decode_raw(bytes)?;
        if rec.version != 1 {
            return Err(make_refusal(218, "recovery.archive.v1_only"));
        }
        Ok(rec)
    }
}

// ------------------------------------------------------------------------------------------------ synthetic authority journal

/// State of an external occurrence in the synthetic off-primary authority journal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OccurrenceState {
    Pending,
    Applied,
    Unknown,
}

impl OccurrenceState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Applied => "Applied",
            Self::Unknown => "Unknown",
        }
    }

    fn from_str(s: &str) -> Option<Self> {
        match s {
            "Pending" => Some(Self::Pending),
            "Applied" => Some(Self::Applied),
            "Unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OccurrenceEntry {
    pub id: OccurrenceId,
    pub state: OccurrenceState,
    pub at: ForestTime,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeaseEntry {
    pub id: Digest32,
    pub holder: String,
    pub expires_at: ForestTime,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SigningEpochEntry {
    pub epoch: u64,
    pub key_id: Sha256,
    pub revoked: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AlphaAdmission {
    pub id: Digest32,
    pub campaign: Digest32,
    pub alpha_millionths: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReservationEntry {
    pub id: Digest32,
    pub scope: Digest32,
    pub amount_units: u64,
    pub active: bool,
}

/// Synthetic P-8 off-primary authority journal (B3D-WP-02b-16).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthorityJournal {
    pub cut: ForestTime,
    pub occurrences: Vec<OccurrenceEntry>,
    pub leases: Vec<LeaseEntry>,
    pub signing_epochs: Vec<SigningEpochEntry>,
    pub alpha_admissions: Vec<AlphaAdmission>,
    pub reservations: Vec<ReservationEntry>,
}

impl Default for AuthorityJournal {
    fn default() -> Self {
        Self {
            cut: ForestTime::from_micros(0),
            occurrences: Vec::new(),
            leases: Vec::new(),
            signing_epochs: Vec::new(),
            alpha_admissions: Vec::new(),
            reservations: Vec::new(),
        }
    }
}

impl AuthorityJournal {
    pub fn encode_p8(&self) -> Result<Vec<u8>, Refusal> {
        let occs = Value::Array(
            self.occurrences
                .iter()
                .map(|o| {
                    Value::object([
                        ("at", o.at.to_value()),
                        ("id", o.id.to_value()),
                        ("state", Value::str(o.state.as_str())),
                    ])
                })
                .collect(),
        );
        let leases = Value::Array(
            self.leases
                .iter()
                .map(|l| {
                    Value::object([
                        ("expires_at", l.expires_at.to_value()),
                        ("holder", Value::str(&l.holder)),
                        ("id", l.id.to_value()),
                    ])
                })
                .collect(),
        );
        let epochs = Value::Array(
            self.signing_epochs
                .iter()
                .map(|e| {
                    Value::object([
                        ("epoch", Value::Int(i128::from(e.epoch))),
                        ("key_id", e.key_id.to_value()),
                        ("revoked", Value::Bool(e.revoked)),
                    ])
                })
                .collect(),
        );
        let alphas = Value::Array(
            self.alpha_admissions
                .iter()
                .map(|a| {
                    Value::object([
                        ("alpha_millionths", Value::Int(i128::from(a.alpha_millionths))),
                        ("campaign", a.campaign.to_value()),
                        ("id", a.id.to_value()),
                    ])
                })
                .collect(),
        );
        let rsvs = Value::Array(
            self.reservations
                .iter()
                .map(|r| {
                    Value::object([
                        ("active", Value::Bool(r.active)),
                        ("amount_units", Value::Int(i128::from(r.amount_units))),
                        ("id", r.id.to_value()),
                        ("scope", r.scope.to_value()),
                    ])
                })
                .collect(),
        );
        let val = Value::object([
            ("alpha_admissions", alphas),
            ("cut", self.cut.to_value()),
            ("leases", leases),
            ("occurrences", occs),
            ("reservations", rsvs),
            ("signing_epochs", epochs),
        ]);
        canonical::encode(&val).map_err(|_| make_refusal(218, "recovery.authority.encode"))
    }

    pub fn sign(&self, keypair: &SyntheticKeypair) -> Result<SignedAuthorityJournal, Refusal> {
        let p8 = self.encode_p8()?;
        let signature = keypair.sign_prefixed(AUTHORITY_SIGN_PREFIX, &p8);
        Ok(SignedAuthorityJournal {
            journal: self.clone(),
            key_id: keypair.key_id,
            signature,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignedAuthorityJournal {
    pub journal: AuthorityJournal,
    pub key_id: Sha256,
    pub signature: [u8; 64],
}

impl SignedAuthorityJournal {
    pub fn verify(&self, public_key: &[u8; 32]) -> Result<Digest32, Refusal> {
        if sha256(public_key) != self.key_id {
            return Err(make_refusal(218, "recovery.authority.key_id"));
        }
        let p8 = self.journal.encode_p8()?;
        verify_prefixed(public_key, AUTHORITY_SIGN_PREFIX, &p8, &self.signature)?;
        Ok(Digest32::derive("FMT-RECOVERY-1/authority-journal", &p8))
    }
}

/// Reconciled post-restore authority state (ADR-LEDGER-06, §28.8).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReconciledAuthority {
    pub occurrences: BTreeMap<Digest32, OccurrenceState>,
    pub leases: BTreeMap<Digest32, LeaseEntry>,
    pub signing_epochs: BTreeMap<u64, SigningEpochEntry>,
    pub alpha_admissions: BTreeMap<Digest32, AlphaAdmission>,
    pub reservations: BTreeMap<Digest32, ReservationEntry>,
}

impl ReconciledAuthority {
    /// Merge an authenticated backup authority snapshot and a newer off-primary authority journal
    /// by original occurrence/identity, deduplicating admissions and preserving revocations.
    pub fn reconcile(backup: &AuthorityJournal, newer: &AuthorityJournal) -> Self {
        let mut out = Self::default();
        for journal in [backup, newer] {
            for o in &journal.occurrences {
                // Applied and Unknown are sticky: a later journal can advance Pending -> Applied/Unknown,
                // never regress Applied or Unknown back to Pending.
                let next = match out.occurrences.get(&o.id.0).copied() {
                    Some(OccurrenceState::Applied) => OccurrenceState::Applied,
                    Some(OccurrenceState::Unknown) if o.state == OccurrenceState::Pending => {
                        OccurrenceState::Unknown
                    }
                    _ => o.state,
                };
                out.occurrences.insert(o.id.0, next);
            }
            for l in &journal.leases {
                out.leases.insert(l.id, l.clone());
            }
            for e in &journal.signing_epochs {
                // Revocation is monotonic and irreversible across restore/reconciliation.
                let prev_revoked = out
                    .signing_epochs
                    .get(&e.epoch)
                    .is_some_and(|prev| prev.revoked);
                out.signing_epochs.insert(
                    e.epoch,
                    SigningEpochEntry {
                        epoch: e.epoch,
                        key_id: e.key_id,
                        revoked: prev_revoked || e.revoked,
                    },
                );
            }
            for a in &journal.alpha_admissions {
                // Deduplicated by admission identity: a duplicate admission record counts once.
                out.alpha_admissions.entry(a.id).or_insert_with(|| a.clone());
            }
            for r in &journal.reservations {
                out.reservations.insert(r.id, r.clone());
            }
        }
        out
    }

    /// Applied and Unknown occurrences cannot resend.
    pub fn can_dispatch(&self, id: &OccurrenceId) -> bool {
        !matches!(
            self.occurrences.get(&id.0),
            Some(OccurrenceState::Applied | OccurrenceState::Unknown)
        )
    }

    pub fn occurrence_state(&self, id: &OccurrenceId) -> Option<OccurrenceState> {
        self.occurrences.get(&id.0).copied()
    }

    /// Expired leases cannot authorize (`now < expires_at` required).
    pub fn can_authorize_lease(&self, id: &Digest32, now: ForestTime) -> bool {
        self.leases
            .get(id)
            .is_some_and(|l| now.as_micros() < l.expires_at.as_micros())
    }

    /// Verify whether `(epoch, key_id)` is active and NOT revoked.
    pub fn verify_signing_epoch(&self, epoch: u64, key_id: &Sha256) -> Result<(), Refusal> {
        let Some(entry) = self.signing_epochs.get(&epoch) else {
            return Err(make_refusal(247, "recovery.epoch.unknown"));
        };
        if entry.revoked || &entry.key_id != key_id {
            return Err(make_refusal(247, "recovery.epoch.revoked"));
        }
        Ok(())
    }

    /// Reissue a fresh non-revoked signing epoch after reconciliation.
    pub fn reissue_epoch(&mut self, epoch: u64, key_id: Sha256) -> Result<(), Refusal> {
        if self.signing_epochs.contains_key(&epoch) {
            return Err(make_refusal(218, "recovery.epoch.already_exists"));
        }
        self.signing_epochs.insert(
            epoch,
            SigningEpochEntry {
                epoch,
                key_id,
                revoked: false,
            },
        );
        Ok(())
    }

    /// Total spent α across all deduplicated admissions (exact millionths).
    pub fn spent_alpha_millionths(&self) -> u64 {
        self.alpha_admissions
            .values()
            .map(|a| a.alpha_millionths)
            .sum()
    }

    /// All surviving active reservations.
    pub fn active_reservations(&self) -> Vec<ReservationEntry> {
        self.reservations
            .values()
            .filter(|r| r.active)
            .cloned()
            .collect()
    }

    /// Canonical BLAKE3 digest summarizing the reconciled authority history for `RecoveryReceipt`.
    pub fn history_digest(&self) -> Result<Digest32, Refusal> {
        let occs = Value::Array(
            self.occurrences
                .iter()
                .map(|(id, st)| {
                    Value::object([("id", id.to_value()), ("state", Value::str(st.as_str()))])
                })
                .collect(),
        );
        let epochs = Value::Array(
            self.signing_epochs
                .values()
                .map(|e| {
                    Value::object([
                        ("epoch", Value::Int(i128::from(e.epoch))),
                        ("key_id", e.key_id.to_value()),
                        ("revoked", Value::Bool(e.revoked)),
                    ])
                })
                .collect(),
        );
        let alphas = Value::Array(
            self.alpha_admissions
                .values()
                .map(|a| {
                    Value::object([
                        ("alpha_millionths", Value::Int(i128::from(a.alpha_millionths))),
                        ("campaign", a.campaign.to_value()),
                        ("id", a.id.to_value()),
                    ])
                })
                .collect(),
        );
        let rsvs = Value::Array(
            self.reservations
                .values()
                .map(|r| {
                    Value::object([
                        ("active", Value::Bool(r.active)),
                        ("amount_units", Value::Int(i128::from(r.amount_units))),
                        ("id", r.id.to_value()),
                        ("scope", r.scope.to_value()),
                    ])
                })
                .collect(),
        );
        let p8 = canonical::encode(&Value::object([
            ("alpha_admissions", alphas),
            ("occurrences", occs),
            ("reservations", rsvs),
            ("signing_epochs", epochs),
        ]))
        .map_err(|_| make_refusal(218, "recovery.authority.history"))?;
        Ok(Digest32::derive("FMT-RECOVERY-1/authority-history", &p8))
    }
}

// ------------------------------------------------------------------------------------------------ tombstones & production RetentionIndex / ReaderIndex

/// One erasure tombstone in the signed tombstone journal (§12.4 Archive, B3D-WP-02a-12).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TombstoneEntry {
    pub digest: Digest32,
    pub disposition: Digest32,
    pub erased_at: ForestTime,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TombstoneJournal {
    pub entries: Vec<TombstoneEntry>,
}

impl TombstoneJournal {
    pub fn encode_p8(&self) -> Result<Vec<u8>, Refusal> {
        let items = Value::Array(
            self.entries
                .iter()
                .map(|e| {
                    Value::object([
                        ("digest", e.digest.to_value()),
                        ("disposition", e.disposition.to_value()),
                        ("erased_at", e.erased_at.to_value()),
                        ("reason", Value::str(&e.reason)),
                    ])
                })
                .collect(),
        );
        canonical::encode(&Value::object([("entries", items)]))
            .map_err(|_| make_refusal(218, "recovery.tombstone.encode"))
    }

    pub fn sign(&self, keypair: &SyntheticKeypair) -> Result<SignedTombstoneJournal, Refusal> {
        let p8 = self.encode_p8()?;
        let signature = keypair.sign_prefixed(TOMBSTONE_SIGN_PREFIX, &p8);
        Ok(SignedTombstoneJournal {
            journal: self.clone(),
            key_id: keypair.key_id,
            signature,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignedTombstoneJournal {
    pub journal: TombstoneJournal,
    pub key_id: Sha256,
    pub signature: [u8; 64],
}

impl SignedTombstoneJournal {
    pub fn verify(&self, public_key: &[u8; 32]) -> Result<Digest32, Refusal> {
        if sha256(public_key) != self.key_id {
            return Err(make_refusal(218, "recovery.tombstone.key_id"));
        }
        let p8 = self.journal.encode_p8()?;
        verify_prefixed(public_key, TOMBSTONE_SIGN_PREFIX, &p8, &self.signature)?;
        Ok(Digest32::derive("FMT-RECOVERY-1/tombstone-journal", &p8))
    }
}

/// Production [`RetentionIndex`] and [`ReaderIndex`] filled by BD-652's restore path and consumed
/// directly by BD-067's `replay` for `FFOREST-REF-243` (B3D-WP-02a-12).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RestoredRetentionIndex {
    records: BTreeMap<Digest32, RetentionRecord>,
    unavailable_readers: BTreeMap<(String, u16), Digest32>,
}

impl RestoredRetentionIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_archived(&mut self, digest: Digest32, record: RetentionRecord) {
        self.records.insert(digest, record);
    }

    pub fn mark_reader_unavailable(
        &mut self,
        format: impl Into<String>,
        version: u16,
        disposition: Digest32,
    ) {
        self.unavailable_readers
            .insert((format.into(), version), disposition);
    }

    /// Apply a verified signed tombstone journal, marking every tombstoned digest erased, deleting
    /// any restored CAS copy, and purging any warm cache entry.
    pub fn apply_tombstones(
        &mut self,
        signed: &SignedTombstoneJournal,
        public_key: &[u8; 32],
        restored_host: &Path,
        cache: &mut BTreeMap<Digest32, Vec<u8>>,
    ) -> Result<Digest32, Refusal> {
        let j_digest = signed.verify(public_key)?;
        for entry in &signed.journal.entries {
            self.records
                .entry(entry.digest)
                .and_modify(|rec| rec.erased = Some(entry.disposition))
                .or_insert_with(|| RetentionRecord {
                    edition: "erased".to_owned(),
                    rule: entry.reason.clone(),
                    class: "tombstoned".to_owned(),
                    expiry: Some(entry.erased_at),
                    key_epoch: "revoked".to_owned(),
                    erased: Some(entry.disposition),
                });
            // Purge cache and delete any copy on restored disk so neither can resurrect it.
            cache.remove(&entry.digest);
            let hex = entry.digest.to_hex();
            let cas_path = restored_host.join("cas").join(&hex[..2]).join(&hex);
            if cas_path.exists() {
                let _ = fs::remove_file(&cas_path);
            }
        }
        Ok(j_digest)
    }

    pub fn is_erased(&self, digest: &Digest32) -> bool {
        self.records
            .get(digest)
            .and_then(|r| r.erased)
            .is_some()
    }
}

impl RetentionIndex for RestoredRetentionIndex {
    fn payload(&self, digest: &Digest32) -> Availability {
        match self.records.get(digest).and_then(|r| r.erased) {
            Some(disposition) => Availability::Unavailable { disposition },
            None => Availability::Available,
        }
    }

    fn metadata(&self, digest: &Digest32) -> Option<RetentionRecord> {
        self.records.get(digest).cloned()
    }
}

impl ReaderIndex for RestoredRetentionIndex {
    fn reader(&self, format: &str, version: u16) -> Availability {
        match self.unavailable_readers.get(&(format.to_owned(), version)) {
            Some(&disposition) => Availability::Unavailable { disposition },
            None => Availability::Available,
        }
    }
}

// ------------------------------------------------------------------------------------------------ backup & clean-host restore drill

/// Encrypted synthetic multi-cell backup package produced from a consistent `Anchor` cut.
#[derive(Clone, Debug)]
pub struct BackupPackage {
    pub signed_manifest: SignedRecoveryManifest,
    pub encrypted_payload: EncryptedBlob,
    pub cas_root_digests: Vec<Digest32>,
    pub witness_receipts: Vec<Vec<u8>>,
    pub witness_remote: String,
    pub retention_entries: BTreeMap<Digest32, RetentionRecord>,
    pub acknowledged_bytes_after_cut: u64,
}

/// Plaintext payload carried inside [`BackupPackage::encrypted_payload`].
#[derive(Clone, Debug)]
struct BackupInner {
    /// Relative paths under the backed-up store (`ledger/...`, `cas/...`) -> raw bytes.
    files: BTreeMap<String, Vec<u8>>,
    /// Backup-cut authority snapshot (before any newer off-primary journal entries).
    backup_authority: AuthorityJournal,
}

fn encode_backup_inner(inner: &BackupInner) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    let auth_p8 = inner.backup_authority.encode_p8()?;
    out.extend_from_slice(&(auth_p8.len() as u32).to_le_bytes());
    out.extend_from_slice(&auth_p8);
    out.extend_from_slice(&(inner.files.len() as u32).to_le_bytes());
    for (rel, data) in &inner.files {
        let rb = rel.as_bytes();
        out.extend_from_slice(&(rb.len() as u32).to_le_bytes());
        out.extend_from_slice(rb);
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(data);
    }
    Ok(out)
}

fn decode_backup_inner(bytes: &[u8]) -> Result<BackupInner, Refusal> {
    let mut pos = 0;
    let take_u32 = |pos: &mut usize| -> Result<usize, Refusal> {
        if *pos + 4 > bytes.len() {
            return Err(make_refusal(218, "recovery.backup.trunc"));
        }
        let n = u32::from_le_bytes(bytes[*pos..*pos + 4].try_into().unwrap()) as usize;
        *pos += 4;
        Ok(n)
    };
    let auth_len = take_u32(&mut pos)?;
    if pos + auth_len > bytes.len() {
        return Err(make_refusal(218, "recovery.backup.auth_trunc"));
    }
    let auth_bytes = &bytes[pos..pos + auth_len];
    pos += auth_len;
    let backup_authority = decode_authority_journal(auth_bytes)?;

    let file_count = take_u32(&mut pos)?;
    let mut files = BTreeMap::new();
    for _ in 0..file_count {
        let rlen = take_u32(&mut pos)?;
        if pos + rlen > bytes.len() {
            return Err(make_refusal(218, "recovery.backup.path_trunc"));
        }
        let rel = std::str::from_utf8(&bytes[pos..pos + rlen])
            .map_err(|_| make_refusal(218, "recovery.backup.path_utf8"))?
            .to_owned();
        pos += rlen;
        let dlen = take_u32(&mut pos)?;
        if pos + dlen > bytes.len() {
            return Err(make_refusal(218, "recovery.backup.data_trunc"));
        }
        let data = bytes[pos..pos + dlen].to_vec();
        pos += dlen;
        files.insert(rel, data);
    }
    if pos != bytes.len() {
        return Err(make_refusal(218, "recovery.backup.trailing"));
    }
    Ok(BackupInner {
        files,
        backup_authority,
    })
}

fn decode_authority_journal(bytes: &[u8]) -> Result<AuthorityJournal, Refusal> {
    let val = canonical::decode(bytes)
        .map_err(|_| make_refusal(218, "recovery.authority.noncanonical"))?;
    let cut = ForestTime::from_value(
        val.get("cut")
            .ok_or_else(|| make_refusal(218, "recovery.authority.cut"))?,
    )
    .map_err(|_| make_refusal(218, "recovery.authority.cut"))?;

    let mut occurrences = Vec::new();
    if let Some(Value::Array(items)) = val.get("occurrences") {
        for item in items {
            let id = OccurrenceId::from_value(
                item.get("id")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.occ_id"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.occ_id"))?;
            let state = item
                .get("state")
                .and_then(Value::as_str)
                .and_then(OccurrenceState::from_str)
                .ok_or_else(|| make_refusal(218, "recovery.authority.occ_state"))?;
            let at = ForestTime::from_value(
                item.get("at")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.occ_at"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.occ_at"))?;
            occurrences.push(OccurrenceEntry { id, state, at });
        }
    }

    let mut leases = Vec::new();
    if let Some(Value::Array(items)) = val.get("leases") {
        for item in items {
            let id = Digest32::from_value(
                item.get("id")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.lease_id"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.lease_id"))?;
            let holder = item
                .get("holder")
                .and_then(Value::as_str)
                .ok_or_else(|| make_refusal(218, "recovery.authority.lease_holder"))?
                .to_owned();
            let expires_at = ForestTime::from_value(
                item.get("expires_at")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.lease_exp"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.lease_exp"))?;
            leases.push(LeaseEntry {
                id,
                holder,
                expires_at,
            });
        }
    }

    let mut signing_epochs = Vec::new();
    if let Some(Value::Array(items)) = val.get("signing_epochs") {
        for item in items {
            let epoch = match item.get("epoch") {
                Some(Value::Int(n)) if *n >= 0 => *n as u64,
                _ => return Err(make_refusal(218, "recovery.authority.epoch")),
            };
            let key_id = Sha256::from_value(
                item.get("key_id")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.epoch_key"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.epoch_key"))?;
            let revoked = match item.get("revoked") {
                Some(Value::Bool(b)) => *b,
                _ => return Err(make_refusal(218, "recovery.authority.epoch_revoked")),
            };
            signing_epochs.push(SigningEpochEntry {
                epoch,
                key_id,
                revoked,
            });
        }
    }

    let mut alpha_admissions = Vec::new();
    if let Some(Value::Array(items)) = val.get("alpha_admissions") {
        for item in items {
            let id = Digest32::from_value(
                item.get("id")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.alpha_id"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.alpha_id"))?;
            let campaign = Digest32::from_value(
                item.get("campaign")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.alpha_camp"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.alpha_camp"))?;
            let alpha_millionths = match item.get("alpha_millionths") {
                Some(Value::Int(n)) if *n >= 0 => *n as u64,
                _ => return Err(make_refusal(218, "recovery.authority.alpha_val")),
            };
            alpha_admissions.push(AlphaAdmission {
                id,
                campaign,
                alpha_millionths,
            });
        }
    }

    let mut reservations = Vec::new();
    if let Some(Value::Array(items)) = val.get("reservations") {
        for item in items {
            let id = Digest32::from_value(
                item.get("id")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.rsv_id"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.rsv_id"))?;
            let scope = Digest32::from_value(
                item.get("scope")
                    .ok_or_else(|| make_refusal(218, "recovery.authority.rsv_scope"))?,
            )
            .map_err(|_| make_refusal(218, "recovery.authority.rsv_scope"))?;
            let amount_units = match item.get("amount_units") {
                Some(Value::Int(n)) if *n >= 0 => *n as u64,
                _ => return Err(make_refusal(218, "recovery.authority.rsv_amt")),
            };
            let active = match item.get("active") {
                Some(Value::Bool(b)) => *b,
                _ => return Err(make_refusal(218, "recovery.authority.rsv_active")),
            };
            reservations.push(ReservationEntry {
                id,
                scope,
                amount_units,
                active,
            });
        }
    }

    Ok(AuthorityJournal {
        cut,
        occurrences,
        leases,
        signing_epochs,
        alpha_admissions,
        reservations,
    })
}

fn collect_store_files(root: &Path, cur: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Result<(), Refusal> {
    if !cur.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(cur).map_err(|_| make_refusal(218, "recovery.backup.scan"))? {
        let p = entry
            .map_err(|_| make_refusal(218, "recovery.backup.scan"))?
            .path();
        if p.is_dir() {
            collect_store_files(root, &p, out)?;
        } else {
            let rel = p
                .strip_prefix(root)
                .map_err(|_| make_refusal(218, "recovery.backup.rel"))?
                .to_string_lossy()
                .replace('\\', "/");
            if rel.ends_with(".writer.lock") {
                continue;
            }
            let bytes = fs::read(&p).map_err(|_| make_refusal(218, "recovery.backup.read"))?;
            out.insert(rel, bytes);
        }
    }
    Ok(())
}

/// Create a signed, encrypted synthetic multi-cell backup from `source_dir` at a consistent `anchor`
/// cut. Refuses `WorldKind::Real` with `325/7`.
#[allow(clippy::too_many_arguments)]
pub fn create_backup(
    source_dir: &Path,
    world: WorldKind,
    scope: Digest32,
    anchor: Anchor,
    cut: ForestTime,
    cas_root_digests: Vec<Digest32>,
    witness_receipts: Vec<Vec<u8>>,
    witness_remote: impl Into<String>,
    backup_authority: AuthorityJournal,
    retention_entries: BTreeMap<Digest32, RetentionRecord>,
    signing_key: &SyntheticKeypair,
    cipher_key: &FixtureCipherKey,
    nonce: [u8; 24],
    acknowledged_bytes_after_cut: u64,
) -> Result<BackupPackage, Refusal> {
    let mut files = BTreeMap::new();
    collect_store_files(source_dir, source_dir, &mut files)?;

    let mut sorted_cas = cas_root_digests;
    sorted_cas.sort_by_key(|d| d.0);
    sorted_cas.dedup();

    let frame_digests: Vec<Digest32> = {
        let mut s: BTreeSet<[u8; 32]> = BTreeSet::new();
        for (_, _, d) in anchor.rows() {
            s.insert(d.0);
        }
        s.into_iter().map(Digest32).collect()
    };
    let witness_digests: Vec<Digest32> = {
        let mut s: BTreeSet<[u8; 32]> = BTreeSet::new();
        for w in &witness_receipts {
            s.insert(Digest32::derive("FMT-WITNESS-1", w).0);
        }
        s.into_iter().map(Digest32).collect()
    };
    let epoch_digests: Vec<Digest32> = {
        let mut s: BTreeSet<[u8; 32]> = BTreeSet::new();
        for e in &backup_authority.signing_epochs {
            s.insert(e.key_id.0);
        }
        s.into_iter().map(Digest32).collect()
    };
    let rev_digests: Vec<Digest32> = {
        let mut s: BTreeSet<[u8; 32]> = BTreeSet::new();
        for e in &backup_authority.signing_epochs {
            if e.revoked {
                s.insert(e.key_id.0);
            }
        }
        s.into_iter().map(Digest32).collect()
    };
    let rsv_digests: Vec<Digest32> = {
        let mut s: BTreeSet<[u8; 32]> = BTreeSet::new();
        for r in &backup_authority.reservations {
            s.insert(r.id.0);
        }
        s.into_iter().map(Digest32).collect()
    };
    let occ_digests: Vec<Digest32> = {
        let mut s: BTreeSet<[u8; 32]> = BTreeSet::new();
        for o in &backup_authority.occurrences {
            s.insert(o.id.0.0);
        }
        s.into_iter().map(Digest32).collect()
    };
    let spend_digests: Vec<Digest32> = {
        let mut s: BTreeSet<[u8; 32]> = BTreeSet::new();
        for a in &backup_authority.alpha_admissions {
            s.insert(a.id.0);
        }
        s.into_iter().map(Digest32).collect()
    };

    let manifest = RecoveryManifest {
        world: world.clone(),
        scope,
        anchor,
        cut,
        frames: scoped_object_index_digest("FMT-RECOVERY-1/frames", &frame_digests)?,
        cas_roots: scoped_object_index_digest("FMT-RECOVERY-1/cas_roots", &sorted_cas)?,
        exports: scoped_object_index_digest("FMT-RECOVERY-1/exports", &[])?,
        readers: scoped_object_index_digest("FMT-RECOVERY-1/readers", &[])?,
        key_epochs: scoped_object_index_digest("FMT-RECOVERY-1/key_epochs", &epoch_digests)?,
        revocations: scoped_object_index_digest("FMT-RECOVERY-1/revocations", &rev_digests)?,
        reservations: scoped_object_index_digest("FMT-RECOVERY-1/reservations", &rsv_digests)?,
        outbox: scoped_object_index_digest("FMT-RECOVERY-1/outbox", &occ_digests)?,
        spending: scoped_object_index_digest("FMT-RECOVERY-1/spending", &spend_digests)?,
        witnesses: scoped_object_index_digest("FMT-RECOVERY-1/witnesses", &witness_digests)?,
    };
    let signed_manifest = manifest.sign(signing_key)?;
    let plaintext = encode_backup_inner(&BackupInner {
        files,
        backup_authority,
    })?;
    let encrypted_payload = fixture_encrypt(&world, cipher_key, nonce, &plaintext)?;
    Ok(BackupPackage {
        signed_manifest,
        encrypted_payload,
        cas_root_digests: sorted_cas,
        witness_receipts,
        witness_remote: witness_remote.into(),
        retention_entries,
        acknowledged_bytes_after_cut,
    })
}

/// Remove a CAS object from an encrypted backup package (simulating backup loss for the 241 drill).
pub fn delete_cas_object_from_backup(
    backup: &mut BackupPackage,
    cipher_key: &FixtureCipherKey,
    target_digest: Digest32,
) -> Result<(), Refusal> {
    let pt = fixture_decrypt(
        &backup.signed_manifest.manifest.world,
        backup.signed_manifest.manifest.cut,
        cipher_key,
        &backup.encrypted_payload,
    )?;
    let mut inner = decode_backup_inner(&pt)?;
    let hex = target_digest.to_hex();
    let rel = format!("cas/{}/{hex}", &hex[..2]);
    inner.files.remove(&rel);
    let new_pt = encode_backup_inner(&inner)?;
    backup.encrypted_payload = fixture_encrypt(
        &backup.signed_manifest.manifest.world,
        cipher_key,
        backup.encrypted_payload.nonce,
        &new_pt,
    )?;
    Ok(())
}

/// Measured RPO/RTO metrics emitted by the clean-host restoration drill for GATE-LEDGER-01.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryMetrics {
    pub rpo_bytes: u64,
    pub authority_loss_count: u64,
    pub rto_ms: u64,
    pub rto_s_ceil: u64,
    pub meets_open_ledger_2_defaults: bool,
}

impl RecoveryMetrics {
    pub fn to_value(&self) -> Value {
        Value::object([
            (
                "authority_loss_count",
                Value::Int(i128::from(self.authority_loss_count)),
            ),
            (
                "meets_open_ledger_2_defaults",
                Value::Bool(self.meets_open_ledger_2_defaults),
            ),
            ("rpo_bytes", Value::Int(i128::from(self.rpo_bytes))),
            ("rto_ms", Value::Int(i128::from(self.rto_ms))),
            ("rto_s", Value::Int(i128::from(self.rto_s_ceil))),
        ])
    }
}

/// Isolated clean-host restoration session enforcing strict ADR-LEDGER-06 order:
/// 1. Starts read-only with writes AND reads closed; never initializes genesis on an empty host.
/// 2. Decrypts backup, verifies manifest + CAS reachability (`241` on missing object / wrong key).
/// 3. Recovers off-host witness trust roots and verifies every witness receipt.
/// 4. Reconciles newer synthetic authority journal before any write.
/// 5. Applies signed tombstone journal BEFORE opening reads (cache/backup cannot resurrect erased).
/// 6. Reopens writes ONLY after signed, gap-free `RecoveryReceipt` + exclusive BD-062 takeover.
pub struct RestoreSession {
    pub host_dir: PathBuf,
    pub world: WorldKind,
    pub cut: ForestTime,
    pub manifest_digest: Digest32,
    pub reconciled_anchor: Anchor,
    pub authority: ReconciledAuthority,
    pub retention: RestoredRetentionIndex,
    pub cache: BTreeMap<Digest32, Vec<u8>>,
    pub reads_open: bool,
    pub writes_open: bool,
    pub verified_witness_count: usize,
    started_at: ForestTime,
    rpo_bytes: u64,
}

impl RestoreSession {
    /// Steps 1–5 of the clean-host restore drill. Leaves BOTH `reads_open == false` (until the
    /// signed tombstone journal is applied) and `writes_open == false` (until a signed, gap-free
    /// `RecoveryReceipt` authorizes reopening).
    #[allow(clippy::too_many_arguments)]
    pub fn restore_offline(
        empty_host_dir: &Path,
        backup: &BackupPackage,
        recovery_pubkey: &[u8; 32],
        cipher_key: &FixtureCipherKey,
        off_host_witness_keys: &WitnessKeys,
        newer_authority: &SignedAuthorityJournal,
        authority_pubkey: &[u8; 32],
    ) -> Result<Self, Refusal> {
        let started_at = fforest_runtime::wall_clock();
        let manifest = &backup.signed_manifest.manifest;

        // Step 1: Verify target host has no initialized ledger; NEVER run genesis on restore.
        if empty_host_dir.join("ledger").exists() {
            return Err(restore_pending_refusal(
                &manifest.world,
                manifest.cut,
                "host_not_empty",
                &[],
            ));
        }

        // Step 2: Verify manifest Ed25519 signature + scoped digest, then decrypt backup.
        let manifest_digest = backup.signed_manifest.verify(recovery_pubkey)?;
        let expected_cas_idx =
            scoped_object_index_digest("FMT-RECOVERY-1/cas_roots", &backup.cas_root_digests)?;
        if expected_cas_idx != manifest.cas_roots {
            return Err(make_refusal(218, "recovery.manifest.cas_roots_mismatch"));
        }

        let plaintext = fixture_decrypt(
            &manifest.world,
            manifest.cut,
            cipher_key,
            &backup.encrypted_payload,
        )?;
        let inner = decode_backup_inner(&plaintext)?;

        // Check transitive CAS reachability offline BEFORE writing anything to host_dir.
        let mut missing = Vec::new();
        for &root in &backup.cas_root_digests {
            let hex = root.to_hex();
            let rel = format!("cas/{}/{hex}", &hex[..2]);
            let Some(raw) = inner.files.get(&rel) else {
                missing.push(root);
                continue;
            };
            // Verify root blob digest and child leaf reachability.
            let as_leaf = Digest32::derive(cas::LEAF_CONTEXT, raw);
            let as_node = Digest32::derive(cas::NODE_CONTEXT, raw);
            if as_leaf != root && as_node != root {
                return Err(make_refusal(
                    218,
                    &format!("recovery.cas.corrupt.{hex}"),
                ));
            }
            // If level >= 1 node (9-byte header + 32-byte child digests), verify children exist too.
            if as_node == root
                && raw.len() >= cas::HEADER_SIZE
                && (raw.len() - cas::HEADER_SIZE).is_multiple_of(32)
            {
                for chunk in raw[cas::HEADER_SIZE..].as_chunks::<32>().0 {
                    let child = Digest32(*chunk);
                    let ch = child.to_hex();
                    let crel = format!("cas/{}/{ch}", &ch[..2]);
                    if !inner.files.contains_key(&crel) {
                        missing.push(child);
                    }
                }
            }
        }
        if !missing.is_empty() {
            // Leave empty_host_dir clean/read-only and refuse 241 naming world, cut, and missing digests.
            return Err(restore_pending_refusal(
                &manifest.world,
                manifest.cut,
                "missing_cas_object",
                &missing,
            ));
        }

        // Step 3: Trust-root recovery — verify every witness receipt off-host against off_host_witness_keys.
        let anchors = vec![manifest.anchor.clone()];
        let mut verified_witness_count = 0usize;
        for w_bytes in &backup.witness_receipts {
            verify_offline(w_bytes, &backup.witness_remote, &anchors, off_host_witness_keys)
                .map_err(|_| make_refusal(218, "recovery.witness.verify_failed"))?;
            verified_witness_count += 1;
        }
        if !backup.witness_receipts.is_empty() && verified_witness_count == 0 {
            return Err(make_refusal(218, "recovery.witness.none_verified"));
        }

        // Step 4: Materialize verified restored bytes onto clean host (no genesis; exact restored bytes).
        // Ledger directories are provisioned at mode 0700 and ledger files at mode 0600 so BD-062's
        // single-writer private-dir and writer.lock checks hold immediately on restore.
        fs::create_dir_all(empty_host_dir)
            .map_err(|_| make_refusal(245, "recovery.host.mkdir"))?;
        for (rel, data) in &inner.files {
            if rel.contains("..") || rel.starts_with('/') {
                return Err(make_refusal(218, "recovery.backup.unsafe_path"));
            }
            let dest = empty_host_dir.join(rel);
            let is_ledger_path = rel.starts_with("ledger/");
            if let Some(parent) = dest.parent() {
                if is_ledger_path {
                    create_private_dir_tree(empty_host_dir, parent)
                        .map_err(|_| make_refusal(245, "recovery.host.mkdir"))?;
                } else {
                    fs::create_dir_all(parent)
                        .map_err(|_| make_refusal(245, "recovery.host.mkdir"))?;
                }
            }
            if is_ledger_path {
                write_private_file(&dest, data)
                    .map_err(|_| make_refusal(245, "recovery.host.write"))?;
            } else {
                fs::write(&dest, data).map_err(|_| make_refusal(245, "recovery.host.write"))?;
            }
        }

        // Verify materialized CAS objects through CasStore read-only.
        let cas = CasStore::open(empty_host_dir)
            .map_err(|_| make_refusal(218, "recovery.cas.open"))?;
        for &root in &backup.cas_root_digests {
            if cas.get(root, 64 * 1024 * 1024).is_err() {
                return Err(restore_pending_refusal(
                    &manifest.world,
                    manifest.cut,
                    "cas_unreachable",
                    &[root],
                ));
            }
        }

        // Step 5: Reconcile newer synthetic authority journal before any write.
        let _auth_digest = newer_authority.verify(authority_pubkey)?;
        let authority =
            ReconciledAuthority::reconcile(&inner.backup_authority, &newer_authority.journal);

        // Populate production RetentionIndex with archived digest metadata from the backup.
        let mut retention = RestoredRetentionIndex::new();
        for (&digest, rec) in &backup.retention_entries {
            retention.register_archived(digest, rec.clone());
        }

        Ok(Self {
            host_dir: empty_host_dir.to_path_buf(),
            world: manifest.world.clone(),
            cut: manifest.cut,
            manifest_digest,
            reconciled_anchor: manifest.anchor.clone(),
            authority,
            retention,
            cache: BTreeMap::new(),
            reads_open: false,
            writes_open: false,
            verified_witness_count,
            started_at,
            rpo_bytes: backup.acknowledged_bytes_after_cut,
        })
    }

    /// Apply the latest signed tombstone journal BEFORE opening reads (ADR-LEDGER-06 / §12.4).
    /// Purges erased digests from both restored CAS storage and warm cache, then opens reads.
    pub fn apply_tombstones_and_open_reads(
        &mut self,
        signed_tombstones: &SignedTombstoneJournal,
        tombstone_pubkey: &[u8; 32],
    ) -> Result<Digest32, Refusal> {
        let d = self.retention.apply_tombstones(
            signed_tombstones,
            tombstone_pubkey,
            &self.host_dir,
            &mut self.cache,
        )?;
        self.reads_open = true;
        Ok(d)
    }

    /// Guarded read path over the restored host:
    /// - Refuses `241` if called BEFORE the tombstone journal has been applied!
    /// - Refuses `243` if the digest is tombstoned (even if still present in cache or old backup!).
    pub fn read_payload(&self, digest: Digest32, max_bytes: u64) -> Result<Vec<u8>, Refusal> {
        if !self.reads_open {
            return Err(restore_pending_refusal(
                &self.world,
                self.cut,
                "tombstone_not_applied",
                &[digest],
            ));
        }
        if let Availability::Unavailable { disposition } = self.retention.payload(&digest) {
            return Err(crate::replay::unavailable_payload_refusal(
                digest,
                disposition,
            ));
        }
        if let Some(cached) = self.cache.get(&digest) {
            return Ok(cached.clone());
        }
        let cas = CasStore::open(&self.host_dir)
            .map_err(|_| make_refusal(218, "recovery.cas.open"))?;
        cas.get(digest, max_bytes)
            .map_err(|_| make_refusal(217, &format!("recovery.cas.missing.{}", digest.to_hex())))
    }

    /// Attempt to re-import a payload from an old backup or cache into the restored host.
    /// Tombstoned digests are permanently refused (`243`) and can NEVER be resurrected!
    pub fn attempt_resurrect(
        &mut self,
        digest: Digest32,
        bytes: &[u8],
    ) -> Result<(), Refusal> {
        if let Availability::Unavailable { disposition } = self.retention.payload(&digest) {
            return Err(crate::replay::unavailable_payload_refusal(
                digest,
                disposition,
            ));
        }
        self.cache.insert(digest, bytes.to_vec());
        Ok(())
    }

    /// Issue a signed `RecoveryReceipt` reflecting the current reconciled authority state.
    pub fn issue_receipt(
        &self,
        checked_at: ForestTime,
        gaps: Vec<Digest32>,
        approval: Option<HumanActId>,
        signing_key: &SyntheticKeypair,
    ) -> Result<SignedRecoveryReceipt, Refusal> {
        let authority_history = self.authority.history_digest()?;
        let receipt = RecoveryReceipt {
            manifest: self.manifest_digest,
            reconciled_anchor: self.reconciled_anchor.clone(),
            checked_at,
            authority_history,
            gaps,
            approval,
        };
        receipt.sign(signing_key)
    }

    /// Reopen writes ONLY after verifying a signed, gap-free `RecoveryReceipt` matching this
    /// session's manifest and taking exclusive BD-062 ownership over the restored cells.
    pub fn reopen_writes(
        &mut self,
        signed_receipt: &SignedRecoveryReceipt,
        receipt_pubkey: &[u8; 32],
        cells: &[LedgerCell],
        store_options: &StoreOptions,
    ) -> Result<RecoveryMetrics, Refusal> {
        // Verify signature and manifest binding.
        if signed_receipt.verify(receipt_pubkey).is_err() {
            return Err(restore_pending_refusal(
                &self.world,
                self.cut,
                "invalid_receipt_signature",
                &[],
            ));
        }
        if signed_receipt.receipt.manifest != self.manifest_digest {
            return Err(restore_pending_refusal(
                &self.world,
                self.cut,
                "receipt_manifest_mismatch",
                &[signed_receipt.receipt.manifest],
            ));
        }
        if !signed_receipt.receipt.gaps.is_empty() {
            return Err(restore_pending_refusal(
                &self.world,
                self.cut,
                "unreconciled_gaps",
                &signed_receipt.receipt.gaps,
            ));
        }

        // Exclusive BD-062 takeover on every restored cell (only existing cells; never genesis).
        for &cell in cells {
            if self
                .host_dir
                .join("ledger")
                .join(cell.get().to_string())
                .join("head")
                .exists()
            {
                let mut journal =
                    CellJournal::open(&self.host_dir, cell, self.world.clone(), store_options.clone())
                        .map_err(|_| {
                            restore_pending_refusal(
                                &self.world,
                                self.cut,
                                "takeover_open_failed",
                                &[],
                            )
                        })?;
                let head = journal
                    .head()
                    .map_err(|_| {
                        restore_pending_refusal(&self.world, self.cut, "takeover_head_failed", &[])
                    })?
                    .ok_or_else(|| {
                        restore_pending_refusal(&self.world, self.cut, "takeover_no_head", &[])
                    })?;
                // Exclusive BD-062 epoch-bumping takeover fences any prior writer before writes open.
                let _next = journal.takeover(head.expected()).map_err(|_| {
                    restore_pending_refusal(&self.world, self.cut, "takeover_failed", &[])
                })?;
                drop(journal);
            }
        }

        self.writes_open = true;
        let elapsed_us = u64::try_from(
            fforest_runtime::wall_clock()
                .as_micros()
                .saturating_sub(self.started_at.as_micros())
                .max(0),
        )
        .unwrap_or(0);
        let rto_ms = elapsed_us / 1_000;
        let rto_s_ceil = elapsed_us.div_ceil(1_000_000);
        Ok(RecoveryMetrics {
            rpo_bytes: self.rpo_bytes,
            authority_loss_count: 0,
            rto_ms,
            rto_s_ceil,
            meets_open_ledger_2_defaults: rto_s_ceil <= OPEN_LEDGER_2_RTO_TARGET_S,
        })
    }
}

fn create_private_dir_tree(root: &Path, target: &Path) -> std::io::Result<()> {
    let rel = target.strip_prefix(root).unwrap_or(target);
    let mut cur = root.to_path_buf();
    for comp in rel.components() {
        cur.push(comp);
        if !cur.exists() {
            let mut builder = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(&cur)?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&cur, fs::Permissions::from_mode(0o700))?;
        }
    }
    Ok(())
}

fn write_private_file(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(path)?;
    file.write_all(data)?;
    file.sync_all()?;
    Ok(())
}

/// Parse hex-encoded 64-byte Ed25519 signature and 32-byte key helpers (used by probes/JSON).
pub fn encode_signature_hex(sig: &[u8; 64]) -> String {
    hex_encode(sig)
}

pub fn decode_signature_hex(hex: &str) -> Result<[u8; 64], Refusal> {
    hex_decode_64(hex)
}

pub fn decode_pubkey_hex(hex: &str) -> Result<[u8; 32], Refusal> {
    hex_decode_32(hex)
}

#[cfg(test)]
#[path = "recovery/tests.rs"]
mod tests;
