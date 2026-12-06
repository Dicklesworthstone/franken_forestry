//! `FMT-WITNESS-1` witness receipts, `GitReceive` Ed25519 token verification,
//! witness key registry loading (`witness_keys.toml` schema), offline bundle
//! verification, and `gate_eligible` (`FFOREST-REF-225`) (BD-068; OPEN-AUTH-10,
//! B3D-WP-02a-01/-02/-13/-29, B3D-WP-02b-03/-12/-24).

use crate::cas::CasStore;
use crate::ed25519;
use crate::ledger::store::{CellJournal, StoreOptions};
use crate::ledger::{LedgerRecord, RecordKind};
use fforest_core::ids::{
    Anchor, AnchorPoint, BaselineId, Digest32, InstitutionId, LedgerCell, ModelId, PersonId,
    Principal, RoleId, SemVer, SeriesId, SessionId, Sha256, WitnessDigest, WorldKind,
};
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, row};
use fforest_core::registry::{self, Table, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};

/// `FMT-WITNESS-1` receipt binary format version.
pub const RECEIPT_FORMAT_VERSION: u16 = 1;
/// `GitReceive` signed token binary format version (B3D-WP-02a-29).
pub const GIT_RECEIVE_TOKEN_VERSION: u16 = 1;

/// BLAKE3 `derive_key` context for `WitnessDigest` (B3D-WP-02a-02).
pub const WITNESS_DOMAIN: &str = "FMT-WITNESS-1";
/// Ed25519 signature domain prefix for `GitReceive` tokens (`context || 0x00 || signed_bytes`).
pub const GIT_RECEIVE_SIGN_CONTEXT: &[u8] = b"FMT-WITNESS-1/git-receive\0";

/// Witness receipt error carrying the registered refusal code, exit code, failed step, and message.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WitnessError {
    pub code: RefusalCode,
    pub exit: u8,
    pub step: &'static str,
    pub locator: String,
    pub message: String,
}

impl WitnessError {
    pub fn refused(
        code: u16,
        exit: u8,
        step: &'static str,
        locator: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let rc = RefusalCode(code);
        Self {
            code: rc,
            exit: row(rc).map_or(exit, |r| r.exit.0),
            step,
            locator: locator.into(),
            message: message.into(),
        }
    }

    pub fn dangling(step: &'static str, message: impl Into<String>) -> Self {
        Self::refused(217, 6, step, "witness.head", message)
    }

    pub fn digest_mismatch(step: &'static str, message: impl Into<String>) -> Self {
        Self::refused(218, 8, step, "witness.receipt", message)
    }

    pub fn unanchored_for_gate(step: &'static str, message: impl Into<String>) -> Self {
        Self::refused(225, 3, step, "witness.gate", message)
    }

    pub fn toml_outside_subset(message: impl Into<String>) -> Self {
        Self::refused(527, 8, "keys", "witness.keys", message)
    }

    pub fn as_refusal(&self) -> Result<Refusal, RefusalError> {
        Refusal::at(self.code, &self.locator)
    }
}

impl fmt::Display for WitnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (step {}): {}", self.code, self.step, self.message)
    }
}

impl std::error::Error for WitnessError {}

// ------------------------------------------------------------------------------------------------ §12.4 Types

/// §12.4 witness kind.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WitnessKind {
    GitReceive,
    Rfc3161Tsa,
    HarnessVirtual,
}

impl WitnessKind {
    pub const fn tag(self) -> u8 {
        match self {
            Self::GitReceive => 0,
            Self::Rfc3161Tsa => 1,
            Self::HarnessVirtual => 2,
        }
    }

    pub fn from_tag(tag: u8) -> Result<Self, WitnessError> {
        match tag {
            0 => Ok(Self::GitReceive),
            1 => Ok(Self::Rfc3161Tsa),
            2 => Ok(Self::HarnessVirtual),
            other => Err(WitnessError::digest_mismatch(
                "a",
                format!("unknown WitnessKind tag {other}"),
            )),
        }
    }
}

/// §12.4 `FMT-WITNESS-1` witness receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WitnessReceipt {
    pub head: Anchor,
    pub manifest: Digest32,
    pub witness: WitnessKind,
    pub token: Vec<u8>,
    pub at: TimeBounds,
}

impl WitnessReceipt {
    /// Encode as canonical `FMT-WITNESS-1` binary bytes (§12 binary rule).
    pub fn encode(&self) -> Result<Vec<u8>, WitnessError> {
        encode(self)
    }

    /// Decode canonical `FMT-WITNESS-1` binary bytes (`FFOREST-REF-218` on any malformed input).
    pub fn decode(bytes: &[u8]) -> Result<Self, WitnessError> {
        decode(bytes)
    }

    /// Compute `WitnessDigest = derive_key("FMT-WITNESS-1")` over canonical receipt bytes.
    pub fn digest(&self) -> Result<WitnessDigest, WitnessError> {
        digest(self)
    }
}

// ------------------------------------------------------------------------------------------------ GitReceive token

/// Decoded `GitReceive` witness token (B3D-WP-02a-13, B3D-WP-02a-29).
///
/// Binary layout: `signed_bytes || signature (64 bytes)` where `signed_bytes` is a §12 binary
/// encoding starting with `u16le(1)` followed by `(manifest, commit_id, refname, received, key_id)`.
/// `signature` is an Ed25519 signature over `FMT-WITNESS-1/git-receive\0 || signed_bytes`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GitReceiveToken {
    pub manifest: Digest32,
    pub commit_id: String,
    pub refname: String,
    pub received: ForestTime,
    pub key_id: Sha256,
    pub signature: [u8; 64],
}

impl GitReceiveToken {
    fn validate_fields(&self) -> Result<(), WitnessError> {
        if !matches!(self.commit_id.len(), 40 | 64)
            || !self
                .commit_id
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(WitnessError::digest_mismatch(
                "d",
                "GitReceive commit_id must be a full 40- or 64-char lowercase hex object id",
            ));
        }
        if self.refname.is_empty() {
            return Err(WitnessError::digest_mismatch(
                "d",
                "GitReceive refname must be non-empty",
            ));
        }
        Ok(())
    }

    /// Canonical §12 signed payload bytes (starts with `u16le(1)`, B3D-WP-02a-29).
    pub fn signing_bytes(&self) -> Result<Vec<u8>, WitnessError> {
        self.validate_fields()?;
        let mut out = Vec::with_capacity(
            2 + 32 + 4 + self.commit_id.len() + 4 + self.refname.len() + 8 + 32,
        );
        out.extend_from_slice(&GIT_RECEIVE_TOKEN_VERSION.to_le_bytes());
        out.extend_from_slice(&self.manifest.0);
        write_string(&mut out, &self.commit_id, "d")?;
        write_string(&mut out, &self.refname, "d")?;
        out.extend_from_slice(&self.received.as_micros().to_le_bytes());
        out.extend_from_slice(&self.key_id.0);
        Ok(out)
    }

    /// Exact message passed to Ed25519 sign/verify: `FMT-WITNESS-1/git-receive\0 || signing_bytes`.
    pub fn signature_message(&self) -> Result<Vec<u8>, WitnessError> {
        let body = self.signing_bytes()?;
        let mut msg = Vec::with_capacity(GIT_RECEIVE_SIGN_CONTEXT.len() + body.len());
        msg.extend_from_slice(GIT_RECEIVE_SIGN_CONTEXT);
        msg.extend_from_slice(&body);
        Ok(msg)
    }

    /// Encode token as `signing_bytes || signature (64B)`.
    pub fn encode(&self) -> Result<Vec<u8>, WitnessError> {
        let mut out = self.signing_bytes()?;
        out.extend_from_slice(&self.signature);
        Ok(out)
    }

    /// Sign a `GitReceiveToken` deterministically with a 32-byte Ed25519 seed (for synthetic
    /// test/harness fixtures; `key_id` is automatically computed as `SHA-256(public_key)`).
    pub fn sign_with_seed(
        seed: &[u8; 32],
        manifest: Digest32,
        commit_id: impl Into<String>,
        refname: impl Into<String>,
        received: ForestTime,
    ) -> Result<Self, WitnessError> {
        let pubkey = ed25519::public_key_from_seed(seed);
        let key_id = sha256(&pubkey);
        let mut token = Self {
            manifest,
            commit_id: commit_id.into(),
            refname: refname.into(),
            received,
            key_id,
            signature: [0u8; 64],
        };
        let msg = token.signature_message()?;
        token.signature = ed25519::sign(seed, &msg);
        Ok(token)
    }

    /// Decode a `GitReceiveToken` from raw token bytes (`FFOREST-REF-218` on malformed input).
    pub fn decode(bytes: &[u8]) -> Result<Self, WitnessError> {
        if bytes.len() < 64 {
            return Err(WitnessError::digest_mismatch(
                "d",
                "GitReceive token shorter than 64-byte signature",
            ));
        }
        let split = bytes.len() - 64;
        let payload = &bytes[..split];
        let sig: [u8; 64] = bytes[split..].try_into().expect("length checked");
        let mut r = BinReader::new(payload, "d");
        let version = r.u16()?;
        if version != GIT_RECEIVE_TOKEN_VERSION {
            return Err(WitnessError::digest_mismatch(
                "d",
                format!("unsupported GitReceive token version {version}"),
            ));
        }
        let manifest = r.digest()?;
        let commit_id = r.utf8_string()?;
        let refname = r.utf8_string()?;
        let received = ForestTime::from_micros(r.i64()?);
        let key_id = Sha256(r.digest()?.0);
        r.expect_end()?;
        let tok = Self {
            manifest,
            commit_id,
            refname,
            received,
            key_id,
            signature: sig,
        };
        tok.validate_fields()?;
        Ok(tok)
    }

    /// Verify the Ed25519 signature over `FMT-WITNESS-1/git-receive\0 || signing_bytes`.
    pub fn verify_signature(&self, ed25519_pub: &[u8; 32]) -> Result<(), WitnessError> {
        let msg = self.signature_message()?;
        if ed25519::verify(ed25519_pub, &msg, &self.signature) {
            Ok(())
        } else {
            Err(WitnessError::digest_mismatch(
                "d",
                "GitReceive Ed25519 signature verification failed",
            ))
        }
    }
}

/// Derive the Ed25519 public key and `KeyId = SHA-256(pub)` from a 32-byte synthetic seed.
pub fn synthetic_keypair(seed: &[u8; 32]) -> ([u8; 32], Sha256) {
    let pubkey = ed25519::public_key_from_seed(seed);
    (pubkey, sha256(&pubkey))
}

// ------------------------------------------------------------------------------------------------ WitnessKeys registry

/// One `[[key]]` row of the witness key registry (B3D-WP-02b-24).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WitnessKeyRow {
    pub remote: String,
    pub ed25519_pub: [u8; 32],
    pub key_id: Sha256,
    pub added_by: Principal,
}

/// Loaded witness key registry. Trust is strictly pinned to loaded rows; no trust-on-first-use.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WitnessKeys {
    rows: Vec<WitnessKeyRow>,
}

const WITNESS_KEY_FIELDS: [&str; 4] = ["remote", "ed25519_pub", "key_id", "added_by"];

impl WitnessKeys {
    /// Construct from already-validated rows (checks `key_id == SHA-256(ed25519_pub)` and
    /// uniqueness of `(remote, key_id)`).
    pub fn from_rows(rows: Vec<WitnessKeyRow>) -> Result<Self, WitnessError> {
        let mut seen = BTreeSet::new();
        for row in &rows {
            if row.remote.is_empty() {
                return Err(WitnessError::digest_mismatch(
                    "keys",
                    "witness key row `remote` must be non-empty",
                ));
            }
            let expected_id = sha256(&row.ed25519_pub);
            if row.key_id != expected_id {
                return Err(WitnessError::digest_mismatch(
                    "keys",
                    format!(
                        "witness key row for remote `{}` has key_id {} != SHA-256(ed25519_pub) {}",
                        row.remote, row.key_id, expected_id
                    ),
                ));
            }
            if !seen.insert((row.remote.clone(), row.key_id.0)) {
                return Err(WitnessError::digest_mismatch(
                    "keys",
                    format!(
                        "duplicate witness key row for remote `{}` and key_id {}",
                        row.remote, row.key_id
                    ),
                ));
            }
        }
        Ok(Self { rows })
    }

    /// Load witness keys from TOML under the §30.6 subset (`527` outside subset; `218` on
    /// `key_id != SHA-256(ed25519_pub)`, bad hex, missing/extra keys, or invalid `added_by`).
    pub fn load(toml: &str) -> Result<Self, WitnessError> {
        let doc = registry::parse("witness_keys.toml", toml.as_bytes())
            .map_err(|e| WitnessError::toml_outside_subset(e.to_string()))?;
        for (k, _) in &doc.root.entries {
            if k != "key" {
                return Err(WitnessError::digest_mismatch(
                    "keys",
                    format!("unexpected top-level key `{k}` in witness_keys.toml"),
                ));
            }
        }
        let Some(val) = doc.root.get("key") else {
            return Ok(Self { rows: Vec::new() });
        };
        let TomlValue::Array(items) = val else {
            return Err(WitnessError::digest_mismatch(
                "keys",
                "`key` must be a [[key]] array of tables",
            ));
        };
        let mut rows = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(tbl) = item else {
                return Err(WitnessError::digest_mismatch(
                    "keys",
                    format!("key[{idx}] must be a table"),
                ));
            };
            for (k, _) in &tbl.entries {
                if !WITNESS_KEY_FIELDS.contains(&k.as_str()) {
                    return Err(WitnessError::digest_mismatch(
                        "keys",
                        format!("key[{idx}]: unexpected key `{k}`"),
                    ));
                }
            }
            let remote = match tbl.get("remote") {
                Some(TomlValue::Str(s)) if !s.is_empty() => s.clone(),
                _ => {
                    return Err(WitnessError::digest_mismatch(
                        "keys",
                        format!("key[{idx}]: `remote` must be a non-empty string"),
                    ));
                }
            };
            let ed25519_pub = match tbl.get("ed25519_pub") {
                Some(TomlValue::Str(s)) => parse_hex32(s, "ed25519_pub")?,
                _ => {
                    return Err(WitnessError::digest_mismatch(
                        "keys",
                        format!("key[{idx}]: `ed25519_pub` must be a 64-char hex string"),
                    ));
                }
            };
            let key_id = match tbl.get("key_id") {
                Some(TomlValue::Str(s)) => Sha256(parse_hex32(s, "key_id")?),
                _ => {
                    return Err(WitnessError::digest_mismatch(
                        "keys",
                        format!("key[{idx}]: `key_id` must be a 64-char hex string"),
                    ));
                }
            };
            let added_by = match tbl.get("added_by") {
                Some(TomlValue::Table(sub)) => parse_principal_table(sub, idx)?,
                _ => {
                    return Err(WitnessError::digest_mismatch(
                        "keys",
                        format!("key[{idx}]: `[key.added_by]` subtable is required"),
                    ));
                }
            };
            rows.push(WitnessKeyRow {
                remote,
                ed25519_pub,
                key_id,
                added_by,
            });
        }
        Self::from_rows(rows)
    }

    /// Look up the trusted row matching BOTH `remote` and `key_id`. Never mutates or learns keys.
    pub fn lookup(&self, remote: &str, key_id: &Sha256) -> Option<&WitnessKeyRow> {
        self.rows
            .iter()
            .find(|r| r.remote == remote && r.key_id == *key_id)
    }

    pub fn rows(&self) -> &[WitnessKeyRow] {
        &self.rows
    }
}

fn parse_principal_table(tbl: &Table, idx: usize) -> Result<Principal, WitnessError> {
    let get_str = |k: &str| match tbl.get(k) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        _ => Err(WitnessError::digest_mismatch(
            "keys",
            format!("key[{idx}].added_by.{k} must be a string"),
        )),
    };
    let kind = get_str("kind")?;
    match kind {
        "Human" => Ok(Principal::Human {
            person: PersonId::new(get_str("person")?)
                .map_err(|e| WitnessError::digest_mismatch("keys", e.to_string()))?,
            role: RoleId::new(get_str("role")?)
                .map_err(|e| WitnessError::digest_mismatch("keys", e.to_string()))?,
        }),
        "Agent" => Ok(Principal::Agent {
            program: get_str("program")?.to_owned(),
            model: get_str("model")?.to_owned(),
            version: get_str("version")?.to_owned(),
            session: SessionId::new(get_str("session")?)
                .map_err(|e| WitnessError::digest_mismatch("keys", e.to_string()))?,
        }),
        "Model" => {
            let get_u16 = |k: &str| match tbl.get(k) {
                Some(TomlValue::Int(n)) if (0..=i64::from(u16::MAX)).contains(n) => Ok(*n as u16),
                _ => Err(WitnessError::digest_mismatch(
                    "keys",
                    format!("key[{idx}].added_by.{k} must be u16"),
                )),
            };
            Ok(Principal::Model {
                id: ModelId::new(get_str("id")?)
                    .map_err(|e| WitnessError::digest_mismatch("keys", e.to_string()))?,
                version: SemVer {
                    major: get_u16("major")?,
                    minor: get_u16("minor")?,
                    patch: get_u16("patch")?,
                },
            })
        }
        "Reference" => Ok(Principal::Reference {
            institution: InstitutionId::new(get_str("institution")?)
                .map_err(|e| WitnessError::digest_mismatch("keys", e.to_string()))?,
            series: SeriesId::new(get_str("series")?)
                .map_err(|e| WitnessError::digest_mismatch("keys", e.to_string()))?,
        }),
        "Baseline" => Ok(Principal::Baseline {
            id: BaselineId::new(get_str("id")?)
                .map_err(|e| WitnessError::digest_mismatch("keys", e.to_string()))?,
        }),
        other => Err(WitnessError::digest_mismatch(
            "keys",
            format!("key[{idx}].added_by: unknown Principal kind `{other}`"),
        )),
    }
}

fn parse_hex32(s: &str, field: &str) -> Result<[u8; 32], WitnessError> {
    if s.len() != 64 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(WitnessError::digest_mismatch(
            "keys",
            format!("`{field}` must be 64 lowercase hex digits"),
        ));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
            .map_err(|_| WitnessError::digest_mismatch("keys", format!("invalid hex in `{field}`")))?;
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------ FMT-WITNESS-1 Codec

/// Encode a `WitnessReceipt` as canonical `FMT-WITNESS-1` binary bytes (§12 binary rule).
pub fn encode(r: &WitnessReceipt) -> Result<Vec<u8>, WitnessError> {
    // Reject inverted bounds on encode too so invalid bounds can never be serialized.
    TimeBounds::new(r.at.lo, r.at.hi, r.at.evidence)
        .map_err(|e| WitnessError::digest_mismatch("a", e.to_string()))?;
    let anchor_bytes = r.head.encode();
    let token_len = u32::try_from(r.token.len())
        .map_err(|_| WitnessError::digest_mismatch("a", "witness token exceeds u32 length"))?;

    let mut out = Vec::with_capacity(2 + anchor_bytes.len() + 32 + 1 + 4 + r.token.len() + 50);
    out.extend_from_slice(&RECEIPT_FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&anchor_bytes);
    out.extend_from_slice(&r.manifest.0);
    out.push(r.witness.tag());
    out.extend_from_slice(&token_len.to_le_bytes());
    out.extend_from_slice(&r.token);
    out.extend_from_slice(&r.at.lo.as_micros().to_le_bytes());
    out.extend_from_slice(&r.at.hi.as_micros().to_le_bytes());
    out.push(match r.at.evidence.source {
        TimeSource::HostClock => 0,
        TimeSource::Witness => 1,
        TimeSource::Publisher => 2,
        TimeSource::Mirror => 3,
    });
    match r.at.evidence.receipt {
        None => out.push(0),
        Some(d) => {
            out.push(1);
            out.extend_from_slice(&d.0);
        }
    }
    Ok(out)
}

/// Decode canonical `FMT-WITNESS-1` binary bytes (`FFOREST-REF-218` on any malformed input).
pub fn decode(bytes: &[u8]) -> Result<WitnessReceipt, WitnessError> {
    let mut r = BinReader::new(bytes, "a");
    let version = r.u16()?;
    if version != RECEIPT_FORMAT_VERSION {
        return Err(WitnessError::digest_mismatch(
            "a",
            format!("unsupported FMT-WITNESS-1 version {version}"),
        ));
    }
    let anchor_start = r.pos;
    let row_count = r.u32()? as usize;
    if row_count > 8 {
        return Err(WitnessError::digest_mismatch(
            "a",
            format!("anchor row count {row_count} exceeds registered cell count"),
        ));
    }
    r.take(row_count * 42)?;
    let head = Anchor::decode(&bytes[anchor_start..r.pos])
        .map_err(|e| WitnessError::digest_mismatch("a", e.to_string()))?;
    let manifest = r.digest()?;
    let witness = WitnessKind::from_tag(r.u8()?)?;
    let token_len = r.u32()? as usize;
    let token = r.take(token_len)?.to_vec();
    let lo = ForestTime::from_micros(r.i64()?);
    let hi = ForestTime::from_micros(r.i64()?);
    let source = match r.u8()? {
        0 => TimeSource::HostClock,
        1 => TimeSource::Witness,
        2 => TimeSource::Publisher,
        3 => TimeSource::Mirror,
        other => {
            return Err(WitnessError::digest_mismatch(
                "a",
                format!("unknown TimeSource tag {other}"),
            ));
        }
    };
    let receipt = match r.u8()? {
        0 => None,
        1 => Some(r.digest()?),
        other => {
            return Err(WitnessError::digest_mismatch(
                "a",
                format!("unknown Option<Digest32> tag {other}"),
            ));
        }
    };
    r.expect_end()?;
    let at = TimeBounds::new(lo, hi, TimeEvidence { source, receipt })
        .map_err(|e| WitnessError::digest_mismatch("e", e.to_string()))?;
    Ok(WitnessReceipt {
        head,
        manifest,
        witness,
        token,
        at,
    })
}

/// Compute `WitnessDigest = derive_key("FMT-WITNESS-1")` over the receipt's canonical §12 bytes.
pub fn digest(r: &WitnessReceipt) -> Result<WitnessDigest, WitnessError> {
    let bytes = encode(r)?;
    Ok(WitnessDigest(Digest32::derive(WITNESS_DOMAIN, &bytes)))
}

/// Compute the plain committed-head manifest digest: `derive_key("FMT-ANCHOR-1")` over `head`.
pub fn head_manifest(head: &Anchor) -> Digest32 {
    head.digest()
}

// ------------------------------------------------------------------------------------------------ Head sources

/// Abstraction over a retained ledger or offline bundled heads used by step (b) of verification.
pub trait HeadSource {
    /// Validate that every `(cell, seq, digest)` row of `anchor` matches the committed ledger or
    /// bundled heads. Rows above the committed head refuse `217`; digest mismatches refuse `218`.
    fn validate_anchor(&self, anchor: &Anchor) -> Result<(), WitnessError>;
}

/// Read-only retained ledger head source backed by BD-064's `CellJournal::records_through`.
#[derive(Clone, Debug)]
pub struct LedgerHeadSource {
    base: PathBuf,
    world: WorldKind,
}

impl LedgerHeadSource {
    pub fn new(base: impl AsRef<Path>, world: WorldKind) -> Self {
        Self {
            base: base.as_ref().to_owned(),
            world,
        }
    }
}

impl HeadSource for LedgerHeadSource {
    fn validate_anchor(&self, anchor: &Anchor) -> Result<(), WitnessError> {
        for &(cell, seq, expected_digest) in anchor.rows() {
            let journal = CellJournal::open(
                &self.base,
                cell,
                self.world.clone(),
                StoreOptions::default(),
            )
            .map_err(|e| map_store_error("b", e))?;
            journal
                .records_through(seq, expected_digest)
                .map_err(|e| map_store_error("b", e))?;
        }
        Ok(())
    }
}

fn map_store_error(step: &'static str, err: crate::ledger::store::StoreError) -> WitnessError {
    match err.code().map(|c| c.0) {
        Some(217) => WitnessError::dangling(step, err.to_string()),
        Some(code) => WitnessError::refused(code, err.exit_code(), step, "witness.head", err.to_string()),
        None => WitnessError::digest_mismatch(step, err.to_string()),
    }
}

/// Offline bundled-head source for `verify_offline` (BD-840): validates `anchor` strictly against
/// bundled `Anchor` snapshots with zero filesystem writes and zero network access.
pub struct BundledHeads<'a>(pub &'a [Anchor]);

impl HeadSource for BundledHeads<'_> {
    fn validate_anchor(&self, anchor: &Anchor) -> Result<(), WitnessError> {
        if self.0.iter().any(|b| b == anchor) {
            return Ok(());
        }
        // Distinguish above-head (`217`) from digest mismatch (`218`) against bundled heads.
        for &(cell, seq, expected_digest) in anchor.rows() {
            let mut max_seq: Option<u64> = None;
            let mut matched_exact = false;
            let mut digest_mismatch = false;
            for b in self.0 {
                for &(b_cell, b_seq, b_digest) in b.rows() {
                    if b_cell == cell {
                        max_seq = Some(max_seq.map_or(b_seq, |m| m.max(b_seq)));
                        if b_seq == seq {
                            if b_digest == expected_digest {
                                matched_exact = true;
                            } else {
                                digest_mismatch = true;
                            }
                        }
                    }
                }
            }
            if matched_exact {
                continue;
            }
            if digest_mismatch {
                return Err(WitnessError::digest_mismatch(
                    "b",
                    format!(
                        "bundled head for cell {} at seq {seq} has a different digest",
                        cell.get()
                    ),
                ));
            }
            return Err(WitnessError::dangling(
                "b",
                format!(
                    "anchor row (cell {}, seq {seq}) is absent from bundled heads (max bundled seq: {:?})",
                    cell.get(),
                    max_seq
                ),
            ));
        }
        Ok(())
    }
}

// ------------------------------------------------------------------------------------------------ Verification & Gate

/// Verify a `WitnessReceipt` in strict order (a) -> (b) -> (c) -> (d) -> (e) (BD-068).
///
/// - (a) canonical encode/decode round-trip (`218`);
/// - (b) `head` validates against `heads` (`217` above head / `218` digest mismatch);
/// - (c) `manifest == head_manifest(&r.head)` (`218`);
/// - (d) token verification by kind:
///   - `GitReceive`: decodes `GitReceiveToken`, looks up `(remote, key_id)` in `keys` (`218` on
///     unknown remote or key; no TOFU), checks `token.manifest == r.manifest`, verifies Ed25519
///     signature over `FMT-WITNESS-1/git-receive\0 || signed_bytes`, checks
///     `at.lo == at.hi == token.received` and `at.evidence.source == TimeSource::Witness` (`218`);
///   - `Rfc3161Tsa`: decodes canonically, but is not admitted before M2 (OPEN-AUTH-10) -> refuses
///     `225` (`UnanchoredForGate`, exit 3);
///   - `HarnessVirtual`: non-empty virtual token passes verify for LabRuntime/Sim harnesses only
///     (rejected by `gate_eligible` for all non-Sim worlds);
/// - (e) `at.lo <= at.hi` (`218`).
pub fn verify(
    r: &WitnessReceipt,
    remote: &str,
    heads: &dyn HeadSource,
    keys: &WitnessKeys,
) -> Result<WitnessDigest, WitnessError> {
    // Step (a): canonical encoding and decoding.
    let encoded = encode(r)?;
    let decoded = decode(&encoded)?;
    if decoded != *r {
        return Err(WitnessError::digest_mismatch(
            "a",
            "receipt is not canonical under FMT-WITNESS-1",
        ));
    }

    // Step (b): validate `head` against retained ledger / bundled heads.
    heads.validate_anchor(&r.head)?;

    // Step (c): `manifest` must equal FMT-ANCHOR-1 digest of `head`.
    let expected_manifest = head_manifest(&r.head);
    if r.manifest != expected_manifest {
        return Err(WitnessError::digest_mismatch(
            "c",
            format!(
                "receipt manifest {} differs from committed head FMT-ANCHOR-1 digest {expected_manifest}",
                r.manifest
            ),
        ));
    }

    // Step (d): verify token for its `WitnessKind` and bind `manifest` and `at`.
    match r.witness {
        WitnessKind::GitReceive => {
            let token = GitReceiveToken::decode(&r.token)?;
            if token.manifest != r.manifest {
                return Err(WitnessError::digest_mismatch(
                    "d",
                    format!(
                        "GitReceive token manifest {} differs from receipt manifest {}",
                        token.manifest, r.manifest
                    ),
                ));
            }
            let Some(key_row) = keys.lookup(remote, &token.key_id) else {
                return Err(WitnessError::digest_mismatch(
                    "d",
                    format!(
                        "no trusted witness key row for remote `{remote}` and key_id {}",
                        token.key_id
                    ),
                ));
            };
            token.verify_signature(&key_row.ed25519_pub)?;
            if r.at.lo != token.received || r.at.hi != token.received {
                return Err(WitnessError::digest_mismatch(
                    "d",
                    format!(
                        "GitReceive `at` bounds [{}, {}] must equal point [{}, {}]",
                        r.at.lo.as_micros(),
                        r.at.hi.as_micros(),
                        token.received.as_micros(),
                        token.received.as_micros()
                    ),
                ));
            }
            if r.at.evidence.source != TimeSource::Witness {
                return Err(WitnessError::digest_mismatch(
                    "d",
                    "GitReceive `at.evidence.source` must be TimeSource::Witness",
                ));
            }
        }
        WitnessKind::Rfc3161Tsa => {
            return Err(WitnessError::unanchored_for_gate(
                "d",
                "Rfc3161Tsa is not admitted before M2 (OPEN-AUTH-10)",
            ));
        }
        WitnessKind::HarnessVirtual => {
            if r.token.is_empty() {
                return Err(WitnessError::digest_mismatch(
                    "d",
                    "HarnessVirtual witness token must be non-empty",
                ));
            }
        }
    }

    // Step (e): `at.lo <= at.hi`.
    if r.at.lo > r.at.hi {
        return Err(WitnessError::digest_mismatch(
            "e",
            format!(
                "inverted time bounds: lo={} > hi={}",
                r.at.lo.as_micros(),
                r.at.hi.as_micros()
            ),
        ));
    }

    Ok(WitnessDigest(Digest32::derive(WITNESS_DOMAIN, &encoded)))
}

/// Establish an `AnchorPoint` whose `witness` is `Some(receipt_digest)` iff `verify` succeeds.
/// On failure, the caller's anchor stays unwitnessed (no partial credit).
pub fn establish_anchor(
    at: ForestTime,
    r: &WitnessReceipt,
    remote: &str,
    heads: &dyn HeadSource,
    keys: &WitnessKeys,
) -> Result<AnchorPoint, WitnessError> {
    let d = verify(r, remote, heads, keys)?;
    Ok(AnchorPoint::new(at, r.head.clone(), Some(d.0)))
}

/// Offline verification entry point for BD-840 bundle verification.
/// Runs steps (a), (b) against `bundled_heads`, (c), (d), and (e) purely from bytes with zero
/// network calls and zero ledger writes.
pub fn verify_offline(
    bytes: &[u8],
    remote: &str,
    bundled_heads: &[Anchor],
    keys: &WitnessKeys,
) -> Result<WitnessDigest, WitnessError> {
    let receipt = decode(bytes)?;
    let heads = BundledHeads(bundled_heads);
    verify(&receipt, remote, &heads, keys)
}

/// Gate eligibility predicate (`FFOREST-REF-225 UnanchoredForGate`, exit 3; B3D-WP-02b-12, -24).
///
/// A `WorldKind::Sim` world is exempt and always passes. For every non-Sim world (`Replay`,
/// `Shadow`, `Real`), returns `225` unless ALL hold:
/// 1. `receipt.witness == WitnessKind::GitReceive` (`HarnessVirtual` and `Rfc3161Tsa` refuse `225`);
/// 2. `receipt.manifest == head_manifest(head)`;
/// 3. `receipt.at.lo <= receipt.at.hi` and `receipt.at.lo == receipt.at.hi` and
///    `receipt.at.hi < earliest_available_lo`;
/// 4. the `GitReceive` token decodes, binds `manifest` and `at`, resolves `(remote, key_id)` in
///    `keys` (unknown remote or key refuses `225` here), and verifies its Ed25519 signature.
pub fn gate_eligible(
    receipt: &WitnessReceipt,
    head: &Anchor,
    earliest_available_lo: ForestTime,
    world: &WorldKind,
    remote: &str,
    keys: &WitnessKeys,
) -> Result<(), WitnessError> {
    let expected_manifest = head_manifest(head);
    gate_eligible_for_manifest(
        receipt.witness,
        receipt.manifest,
        expected_manifest,
        &receipt.token,
        receipt.at,
        earliest_available_lo,
        world,
        remote,
        keys,
    )
}

/// Core gate eligibility predicate (B3D-WP-02b-12, B3D-WP-03-09, B3D-WP-08-65) shared by both
/// `FMT-WITNESS-1` head receipts (`expected_manifest = head_manifest(head)`) and `FMT-BOOTCHAIN-1`
/// `BootReceipt`s (`expected_manifest = derive_key("FMT-BOOTCHAIN-1/receipt", [head_seq, head, info_sets])`).
#[allow(clippy::too_many_arguments)]
pub fn gate_eligible_for_manifest(
    witness: WitnessKind,
    manifest: Digest32,
    expected_manifest: Digest32,
    token_bytes: &[u8],
    at: TimeBounds,
    earliest_available_lo: ForestTime,
    world: &WorldKind,
    remote: &str,
    keys: &WitnessKeys,
) -> Result<(), WitnessError> {
    if matches!(world, WorldKind::Sim { .. }) {
        return Ok(());
    }
    match witness {
        WitnessKind::GitReceive => {}
        WitnessKind::HarnessVirtual => {
            return Err(WitnessError::unanchored_for_gate(
                "gate",
                "HarnessVirtual witness cannot make non-Sim evidence gate-eligible",
            ));
        }
        WitnessKind::Rfc3161Tsa => {
            return Err(WitnessError::unanchored_for_gate(
                "gate",
                "Rfc3161Tsa is not admitted before M2 (OPEN-AUTH-10)",
            ));
        }
    }
    if manifest != expected_manifest {
        return Err(WitnessError::unanchored_for_gate(
            "gate",
            format!(
                "receipt manifest {manifest} differs from expected manifest {expected_manifest}",
            ),
        ));
    }
    if at.lo > at.hi || at.lo != at.hi {
        return Err(WitnessError::unanchored_for_gate(
            "gate",
            "GitReceive receipt time bounds must be a valid point [received, received]",
        ));
    }
    if at.hi >= earliest_available_lo {
        return Err(WitnessError::unanchored_for_gate(
            "gate",
            format!(
                "receipt at.hi ({}) is not strictly before earliest_available_lo ({})",
                at.hi.as_micros(),
                earliest_available_lo.as_micros()
            ),
        ));
    }
    let token = GitReceiveToken::decode(token_bytes).map_err(|e| {
        WitnessError::unanchored_for_gate("gate", format!("invalid GitReceive token: {}", e.message))
    })?;
    if token.manifest != manifest || token.received != at.lo {
        return Err(WitnessError::unanchored_for_gate(
            "gate",
            "GitReceive token manifest or receive time disagrees with receipt",
        ));
    }
    let Some(key_row) = keys.lookup(remote, &token.key_id) else {
        return Err(WitnessError::unanchored_for_gate(
            "gate",
            format!(
                "unknown witness remote `{remote}` or unregistered key_id {}",
                token.key_id
            ),
        ));
    };
    token.verify_signature(&key_row.ed25519_pub).map_err(|_| {
        WitnessError::unanchored_for_gate("gate", "GitReceive Ed25519 signature invalid")
    })?;
    Ok(())
}

/// Store a verified `WitnessReceipt` in `cas` and assemble its `RecordKind::Witness` ledger record
/// (body = receipt bytes' CAS root).
pub fn prepare_witness_record(
    cas: &mut CasStore,
    receipt: &WitnessReceipt,
    cell: LedgerCell,
    epoch: u64,
    seq: u64,
    prev: Digest32,
) -> Result<(Digest32, LedgerRecord), WitnessError> {
    let bytes = encode(receipt)?;
    let obj = cas
        .put_bytes(&bytes)
        .map_err(|e| WitnessError::digest_mismatch("record", e.to_string()))?;
    let record = LedgerRecord {
        cell,
        epoch,
        seq,
        prev,
        body: obj.root,
        cites: Vec::new(),
        kind: RecordKind::Witness,
        author: None,
        recorded: receipt.at,
    };
    Ok((obj.root, record))
}

// ------------------------------------------------------------------------------------------------ binary helpers

fn write_string(out: &mut Vec<u8>, s: &str, step: &'static str) -> Result<(), WitnessError> {
    let len = u32::try_from(s.len())
        .map_err(|_| WitnessError::digest_mismatch(step, "string exceeds u32 length"))?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

struct BinReader<'a> {
    bytes: &'a [u8],
    pos: usize,
    step: &'static str,
}

impl<'a> BinReader<'a> {
    fn new(bytes: &'a [u8], step: &'static str) -> Self {
        Self {
            bytes,
            pos: 0,
            step,
        }
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], WitnessError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| WitnessError::digest_mismatch(self.step, "length overflow"))?;
        let slice = self.bytes.get(self.pos..end).ok_or_else(|| {
            WitnessError::digest_mismatch(
                self.step,
                format!("truncated FMT-WITNESS-1 payload at byte {}", self.pos),
            )
        })?;
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, WitnessError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, WitnessError> {
        Ok(u16::from_le_bytes(
            self.take(2)?.try_into().expect("checked"),
        ))
    }

    fn u32(&mut self) -> Result<u32, WitnessError> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("checked"),
        ))
    }

    fn i64(&mut self) -> Result<i64, WitnessError> {
        Ok(i64::from_le_bytes(
            self.take(8)?.try_into().expect("checked"),
        ))
    }

    fn digest(&mut self) -> Result<Digest32, WitnessError> {
        Ok(Digest32(self.take(32)?.try_into().expect("checked")))
    }

    fn utf8_string(&mut self) -> Result<String, WitnessError> {
        let len = self.u32()? as usize;
        let at = self.pos;
        let raw = self.take(len)?;
        std::str::from_utf8(raw)
            .map(str::to_owned)
            .map_err(|_| {
                WitnessError::digest_mismatch(self.step, format!("invalid UTF-8 at byte {at}"))
            })
    }

    fn expect_end(&self) -> Result<(), WitnessError> {
        if self.remaining() != 0 {
            return Err(WitnessError::digest_mismatch(
                self.step,
                format!("trailing {} bytes", self.remaining()),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "witness/tests.rs"]
mod tests;
