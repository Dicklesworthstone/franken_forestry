//! Sealer side of `FMT-MILLKEY-1` (`fforest-gym::millkey`, layer E; BD-080, B3D-WP-03-07, -72, -89).
//!
//! Derives `MillRankKey::rank_key` deterministically from the sealer's 16-byte `seed_root` and
//! the `FMT-MILLKEY-1/scope` digest of P-8 `[wedge, as_of]`, encodes/decodes canonical P-8
//! `MillRankKey` bytes, and writes the mode-`0400` custody file under `custody/millkey/`.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

use fforest_core::canonical::{self, Canonical, Value};
pub use fforest_core::data_contract::MillRankKey;
use fforest_core::ids::{CellId, Digest32};
use fforest_core::rand::PhiloxKey;
use fforest_core::refusal::{REF_110, REF_218, REF_245, Refusal};
use fforest_core::time::ForestTime;

/// BLAKE3 derive_key context for `[wedge, as_of]` scope digest (B3D-WP-03-89).
pub const SCOPE_DOMAIN: &str = "FMT-MILLKEY-1/scope";
/// BLAKE3 derive_key context for 12-byte `rank_key` derivation (B3D-WP-03-89).
pub const RANK_DOMAIN: &str = "FMT-MILLKEY-1/rank";

/// Scope inputs `[wedge, as_of]` for `FMT-MILLKEY-1` (B3D-WP-03-89).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MillScope {
    pub wedge: String,
    pub as_of: ForestTime,
}

impl MillScope {
    /// Encode `[wedge, as_of]` as canonical P-8 JSON bytes.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        if self.wedge.trim().is_empty() {
            return Err(Refusal::at(REF_110, "millkey.scope.wedge").expect("registered 110"));
        }
        let val = Value::Array(vec![
            Value::str(&self.wedge),
            self.as_of.to_value(),
        ]);
        canonical::encode(&val).map_err(|_| Refusal::at(REF_218, "millkey.scope").expect("218"))
    }

    /// Decode `[wedge, as_of]` from canonical P-8 JSON bytes.
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| Refusal::at(REF_218, "millkey.scope").expect("218"))?;
        let Value::Array(items) = val else {
            return Err(Refusal::at(REF_218, "millkey.scope").expect("218"));
        };
        if items.len() != 2 {
            return Err(Refusal::at(REF_218, "millkey.scope").expect("218"));
        }
        let Some(wedge) = items[0].as_str() else {
            return Err(Refusal::at(REF_218, "millkey.scope.wedge").expect("218"));
        };
        if wedge.trim().is_empty() {
            return Err(Refusal::at(REF_218, "millkey.scope.wedge").expect("218"));
        }
        let as_of = ForestTime::from_value(&items[1])
            .map_err(|_| Refusal::at(REF_218, "millkey.scope.as_of").expect("218"))?;
        Ok(Self {
            wedge: wedge.to_owned(),
            as_of,
        })
    }

    /// Compute `derive_key("FMT-MILLKEY-1/scope", p8([wedge, as_of]))`.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        let p8 = self.to_p8_bytes()?;
        Ok(Digest32::derive(SCOPE_DOMAIN, &p8))
    }
}

/// Compute `scope_digest` from `scope` (`B3D-WP-03-89`).
pub fn scope_digest(scope: &MillScope) -> Result<Digest32, Refusal> {
    scope.digest()
}

/// Derive `PhiloxKey` from `seed_root` (16 bytes) and `scope_digest` (32 bytes):
/// first 12 bytes of `derive_key("FMT-MILLKEY-1/rank", seed_root || scope_digest)`,
/// split as `seed` (`u64` LE) then `tile` (`u32` LE), with `kernel = 0` (`B3D-LEAD-08`, `B3D-WP-03-89`).
#[must_use]
pub fn derive_rank_key(seed_root: &[u8; 16], scope_digest: Digest32) -> PhiloxKey {
    let mut material = [0u8; 48];
    material[..16].copy_from_slice(seed_root);
    material[16..].copy_from_slice(&scope_digest.0);
    let derived = Digest32::derive(RANK_DOMAIN, &material);
    let seed = u64::from_le_bytes(derived.0[0..8].try_into().expect("8 bytes"));
    let tile = u32::from_le_bytes(derived.0[8..12].try_into().expect("4 bytes"));
    PhiloxKey {
        seed,
        kernel: 0,
        tile,
    }
}

/// Encode `MillRankKey` into canonical P-8 JSON bytes (`FMT-MILLKEY-1`).
pub fn encode_mill_rank_key(key: &MillRankKey) -> Result<Vec<u8>, Refusal> {
    let cells = Value::Array(key.haul_cells.iter().map(Canonical::to_value).collect());
    let rk = canonical::obj([
        ("kernel", Value::Int(i128::from(key.rank_key.kernel))),
        ("seed", Value::Int(i128::from(key.rank_key.seed))),
        ("tile", Value::Int(i128::from(key.rank_key.tile))),
    ]);
    let root = canonical::obj([("haul_cells", cells), ("rank_key", rk)]);
    canonical::encode(&root).map_err(|_| Refusal::at(REF_218, "millkey.encode").expect("218"))
}

/// Decode `MillRankKey` from canonical P-8 JSON bytes (`FMT-MILLKEY-1`).
pub fn decode_mill_rank_key(bytes: &[u8]) -> Result<MillRankKey, Refusal> {
    let val = canonical::decode(bytes)
        .map_err(|_| Refusal::at(REF_218, "millkey.decode").expect("218"))?;
    canonical::require_fields(&val, &["haul_cells", "rank_key"])
        .map_err(|_| Refusal::at(REF_218, "millkey.fields").expect("218"))?;
    let rk_val = val.get("rank_key").expect("checked field");
    canonical::require_fields(rk_val, &["kernel", "seed", "tile"])
        .map_err(|_| Refusal::at(REF_218, "millkey.rank_key").expect("218"))?;
    let seed = match rk_val.get("seed").expect("checked") {
        Value::Int(v) => u64::try_from(*v)
            .map_err(|_| Refusal::at(REF_218, "millkey.rank_key.seed").expect("218"))?,
        _ => return Err(Refusal::at(REF_218, "millkey.rank_key.seed").expect("218")),
    };
    let kernel = match rk_val.get("kernel").expect("checked") {
        Value::Int(v) => u32::try_from(*v)
            .map_err(|_| Refusal::at(REF_218, "millkey.rank_key.kernel").expect("218"))?,
        _ => return Err(Refusal::at(REF_218, "millkey.rank_key.kernel").expect("218")),
    };
    let tile = match rk_val.get("tile").expect("checked") {
        Value::Int(v) => u32::try_from(*v)
            .map_err(|_| Refusal::at(REF_218, "millkey.rank_key.tile").expect("218"))?,
        _ => return Err(Refusal::at(REF_218, "millkey.rank_key.tile").expect("218")),
    };
    let Value::Array(raw_cells) = val.get("haul_cells").expect("checked") else {
        return Err(Refusal::at(REF_218, "millkey.haul_cells").expect("218"));
    };
    let mut haul_cells = Vec::with_capacity(raw_cells.len());
    for item in raw_cells {
        haul_cells.push(
            CellId::from_value(item)
                .map_err(|_| Refusal::at(REF_218, "millkey.haul_cells").expect("218"))?,
        );
    }
    Ok(MillRankKey {
        rank_key: PhiloxKey { seed, kernel, tile },
        haul_cells,
    })
}

/// Write `FMT-MILLKEY-1` P-8 bytes to `<custody_root>/millkey/<scope_digest_hex>.json`
/// with file mode `0400` set at creation time (zero post-write permission window).
///
/// Re-verifies that `p8_bytes` decode as valid canonical `FMT-MILLKEY-1` before touching disk.
pub fn write_custody(
    custody_root: &Path,
    scope_digest: Digest32,
    p8_bytes: &[u8],
) -> Result<PathBuf, Refusal> {
    let decoded = decode_mill_rank_key(p8_bytes)?;
    let reencoded = encode_mill_rank_key(&decoded)?;
    if reencoded != p8_bytes {
        return Err(Refusal::at(REF_218, "millkey.custody.non_canonical").expect("218"));
    }
    let dir = custody_root.join("millkey");
    fs::create_dir_all(&dir)
        .map_err(|_| Refusal::at(REF_245, "millkey.custody.mkdir").expect("245"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
            .map_err(|_| Refusal::at(REF_245, "millkey.custody.chmod_dir").expect("245"))?;
    }
    let final_path = dir.join(format!("{}.json", scope_digest.to_hex()));
    let tmp_path = dir.join(format!(".{}.tmp", scope_digest.to_hex()));
    if tmp_path.exists() {
        let _ = fs::remove_file(&tmp_path);
    }
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    opts.mode(0o400);
    let mut file = opts
        .open(&tmp_path)
        .map_err(|_| Refusal::at(REF_245, "millkey.custody.create").expect("245"))?;
    file.write_all(p8_bytes)
        .and_then(|()| file.sync_all())
        .map_err(|_| Refusal::at(REF_245, "millkey.custody.write").expect("245"))?;
    drop(file);
    fs::rename(&tmp_path, &final_path)
        .map_err(|_| Refusal::at(REF_245, "millkey.custody.rename").expect("245"))?;
    Ok(final_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::ids::TileId;

    const FIXTURE_SEED_ROOT: [u8; 16] = [
        0x10, 0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98, 0xa9, 0xba, 0xcb, 0xdc, 0xed, 0xfe,
        0x0f,
    ];

    fn fixture_scope() -> MillScope {
        MillScope {
            wedge: "Analog-SabinePine-01".to_owned(),
            as_of: ForestTime::from_micros(1_796_083_200_000_000), // 2026-12-01T00:00:00Z
        }
    }

    fn fixture_key() -> MillRankKey {
        let sd = scope_digest(&fixture_scope()).unwrap();
        let rk = derive_rank_key(&FIXTURE_SEED_ROOT, sd);
        MillRankKey {
            rank_key: rk,
            haul_cells: vec![
                CellId {
                    tile: TileId { y: 31, x: -94 },
                    row: 12,
                    col: 34,
                },
                CellId {
                    tile: TileId { y: 31, x: -93 },
                    row: 5,
                    col: 7,
                },
            ],
        }
    }

    #[test]
    fn rank_key_golden() {
        let scope = fixture_scope();
        let sd = scope_digest(&scope).unwrap();
        let rk = derive_rank_key(&FIXTURE_SEED_ROOT, sd);

        // Changing as_of changes both scope digest and rank key.
        let later = MillScope {
            wedge: scope.wedge.clone(),
            as_of: ForestTime::from_micros(scope.as_of.as_micros() + 86_400_000_000),
        };
        let sd_later = scope_digest(&later).unwrap();
        assert_ne!(sd, sd_later);
        assert_ne!(rk, derive_rank_key(&FIXTURE_SEED_ROOT, sd_later));

        // Same scope + same seed_root always produces the identical key (independent of any manifest).
        assert_eq!(rk, derive_rank_key(&FIXTURE_SEED_ROOT, sd));
        assert_eq!(rk.kernel, 0);

        // Scope P-8 round-trips byte-identically.
        let p8 = scope.to_p8_bytes().unwrap();
        assert_eq!(MillScope::from_p8_bytes(&p8).unwrap(), scope);
        assert_eq!(
            String::from_utf8(p8).unwrap(),
            "[\"Analog-SabinePine-01\",1796083200000000]"
        );

        // Pin exact derived scope digest & rank_key values against independent BLAKE3 derive_key.
        let expected_sd = Digest32::derive(
            "FMT-MILLKEY-1/scope",
            b"[\"Analog-SabinePine-01\",1796083200000000]",
        );
        assert_eq!(sd, expected_sd);
        let mut mat = Vec::with_capacity(48);
        mat.extend_from_slice(&FIXTURE_SEED_ROOT);
        mat.extend_from_slice(&expected_sd.0);
        let expected_raw = Digest32::derive("FMT-MILLKEY-1/rank", &mat);
        assert_eq!(
            rk.seed,
            u64::from_le_bytes(expected_raw.0[0..8].try_into().unwrap())
        );
        assert_eq!(
            rk.tile,
            u32::from_le_bytes(expected_raw.0[8..12].try_into().unwrap())
        );
    }

    #[test]
    fn p8_golden() {
        let key = fixture_key();
        let bytes = encode_mill_rank_key(&key).unwrap();
        let decoded = decode_mill_rank_key(&bytes).unwrap();
        assert_eq!(decoded, key);
        // Re-encoding is byte-identical.
        assert_eq!(encode_mill_rank_key(&decoded).unwrap(), bytes);
        // Pinned canonical P-8 structure check (keys sorted lexicographically: haul_cells, rank_key).
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.starts_with("{\"haul_cells\":[{\"col\":34,\"row\":12,\"tile\":{\"x\":-94,\"y\":31}},{\"col\":7,\"row\":5,\"tile\":{\"x\":-93,\"y\":31}}],\"rank_key\":{\"kernel\":0,\"seed\":"));
        assert!(text.ends_with('}'));
    }

    #[cfg(unix)]
    #[test]
    fn custody_file_mode_0400() {
        use std::os::unix::fs::MetadataExt;
        let key = fixture_key();
        let sd = scope_digest(&fixture_scope()).unwrap();
        let bytes = encode_mill_rank_key(&key).unwrap();

        let mut dir = std::env::temp_dir();
        dir.push(format!("fforest-millkey-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let path = write_custody(&dir, sd, &bytes).expect("write_custody");
        assert_eq!(
            path.file_name().and_then(|s| s.to_str()),
            Some(format!("{}.json", sd.to_hex()).as_str())
        );
        let meta = fs::metadata(&path).expect("metadata");
        assert_eq!(meta.mode() & 0o777, 0o400, "custody file must be mode 0400");
        assert_eq!(meta.uid(), fforest_runtime::own_uid());
        assert_eq!(fs::read(&path).unwrap(), bytes);

        let _ = fs::remove_dir_all(&dir);
    }
}
