//! Identity-keyed random-access draws (BD-041, plan §§12.4 and 30.8).
//!
//! A draw depends on its logical identity and explicit index, never on how many
//! draws another stand or policy happened to request. The integer Philox kernel
//! is the admitted L-03 lift; this module owns forestry's byte and key layout.
//! These reproducible simulation keys are not authentication or encryption keys.

use crate::ids::{Digest32, RealizationIdx, RealizationSpaceId};
use crate::lift::philox::philox4x32_10;
use std::fmt;

/// One indexed Philox stream. `kernel` is the registered kernel's unique word.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PhiloxKey {
    pub seed: u64,
    pub kernel: u32,
    pub tile: u32,
}

/// A linked event and a linked occurrence remain distinct even with equal bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DrawLink {
    None,
    Event(Digest32),
    Occurrence(Digest32),
}

/// The logical identity of a random stream, independent of execution order.
///
/// Strings are the caller's canonical identity text. Their UTF-8 bytes are
/// preserved exactly: this encoder neither normalizes nor case-folds them.
/// An empty entity is valid, for example for a gate's named DGP stream.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DrawIdentity {
    pub space: RealizationSpaceId,
    pub r: RealizationIdx,
    pub family: String,
    pub member: String,
    pub entity: String,
    pub link: DrawLink,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DrawIdentityError {
    TooLong { field: &'static str },
}

impl fmt::Display for DrawIdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong { field } => {
                write!(f, "draw identity {field} exceeds 65535 UTF-8 bytes")
            }
        }
    }
}

impl std::error::Error for DrawIdentityError {}

impl DrawIdentity {
    /// Encode the fixed §12.4 identity tuple, with no native-endian fields.
    ///
    /// The order is space (32 bytes), replicate (u32 LE), family/member/entity
    /// (each u16 LE byte length followed by UTF-8), and link (u8 tag, followed
    /// by its 32-byte digest for event/occurrence). Lengths are checked before
    /// allocating or narrowing them; oversized identities cannot alias.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, DrawIdentityError> {
        let fields = [
            ("family", self.family.as_bytes()),
            ("member", self.member.as_bytes()),
            ("entity", self.entity.as_bytes()),
        ];
        for (field, bytes) in fields {
            if bytes.len() > usize::from(u16::MAX) {
                return Err(DrawIdentityError::TooLong { field });
            }
        }
        let link_len = if self.link == DrawLink::None { 1 } else { 33 };
        let capacity = 32 + 4 + 6 + fields.iter().map(|(_, x)| x.len()).sum::<usize>() + link_len;
        let mut bytes = Vec::with_capacity(capacity);
        bytes.extend_from_slice(&self.space.0.0);
        bytes.extend_from_slice(&self.r.0.to_le_bytes());
        for (_, value) in fields {
            bytes.extend_from_slice(&(value.len() as u16).to_le_bytes());
            bytes.extend_from_slice(value);
        }
        match self.link {
            DrawLink::None => bytes.push(0),
            DrawLink::Event(id) => {
                bytes.push(1);
                bytes.extend_from_slice(&id.0);
            }
            DrawLink::Occurrence(id) => {
                bytes.push(2);
                bytes.extend_from_slice(&id.0);
            }
        }
        Ok(bytes)
    }
}

impl PhiloxKey {
    /// Derive the 96 identity bits using BLAKE3 derive-key mode.
    ///
    /// This is the identity layer; a kernel running inside a replicate also
    /// composes it with that replicate's key via `kernelctl::draw_key`.
    pub fn derive(id: &DrawIdentity, kernel_word: u32) -> Result<Self, DrawIdentityError> {
        let digest = Digest32::derive("FFOREST-PHILOX-1", &id.canonical_bytes()?);
        Ok(Self::from_digest(digest, kernel_word))
    }

    /// The exact 12-byte identity material used in replicate/draw composition.
    /// The kernel word is carried separately, as required by §12.4.
    pub fn key12(self) -> [u8; 12] {
        let mut bytes = [0; 12];
        bytes[..8].copy_from_slice(&self.seed.to_le_bytes());
        bytes[8..].copy_from_slice(&self.tile.to_le_bytes());
        bytes
    }

    /// Full fixed-field key bytes: seed (u64 LE), kernel (u32 LE), tile (u32 LE).
    pub fn canonical_bytes(self) -> [u8; 16] {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&self.seed.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.kernel.to_le_bytes());
        bytes[12..].copy_from_slice(&self.tile.to_le_bytes());
        bytes
    }

    pub(crate) fn from_digest(digest: Digest32, kernel: u32) -> Self {
        let mut seed = [0; 8];
        seed.copy_from_slice(&digest.0[..8]);
        let mut tile = [0; 4];
        tile.copy_from_slice(&digest.0[8..12]);
        Self {
            seed: u64::from_le_bytes(seed),
            kernel,
            tile: u32::from_le_bytes(tile),
        }
    }
}

/// Draw block `i` using the pinned `fs-rand::Stream::at` counter layout.
/// Every `u64` index is available directly; there is no mutable stream cursor.
#[must_use]
pub fn draw(key: &PhiloxKey, i: u64) -> [u32; 4] {
    philox4x32_10(
        [i as u32, (i >> 32) as u32, key.tile, key.kernel],
        [key.seed as u32, (key.seed >> 32) as u32],
    )
}

/// The first two draw words, with word 0 least significant (w1·2³² + w0).
#[must_use]
pub fn draw_u64(key: &PhiloxKey, i: u64) -> u64 {
    let words = draw(key, i);
    u64::from(words[0]) | (u64::from(words[1]) << 32)
}

/// Derive a named gate-DGP root, retaining all 32 bytes as its realization space.
/// Probes use a distinct domain such as `GATE-GROW-RECOVER-01/v1/fs04-zero`.
#[must_use]
pub fn seed_root(domain: &str, kernel_word: u32) -> (Digest32, PhiloxKey) {
    let digest = Digest32::derive("FFOREST-SEEDROOT-1", domain.as_bytes());
    (digest, PhiloxKey::from_digest(digest, kernel_word))
}
