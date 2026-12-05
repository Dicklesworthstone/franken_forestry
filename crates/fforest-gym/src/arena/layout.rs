//! Sealer host layout, principals config, and startup separation checks (`fforest-gym::arena::layout`,
//! layer E; BD-080, BD-081, B3D-WP-02b-05, B3D-WP-02b-23, B3D-LEAD-09 (2)).

use std::fs;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, Refusal, RefusalCode};
use fforest_core::registry::{self, Value};

use crate::peer;

/// Catalogue refusal codes for gym / sealer operations (§27.18, `registries/refusals.toml`).
pub const REF_613: RefusalCode = RefusalCode(613);
pub const REF_618: RefusalCode = RefusalCode(618);
pub const REF_625: RefusalCode = RefusalCode(625);
pub const REF_626: RefusalCode = RefusalCode(626);
pub const REF_627: RefusalCode = RefusalCode(627);

#[must_use]
pub fn refuse_613(locator: &'static str) -> Refusal {
    Refusal::at(REF_613, locator).expect("registered 613")
}

#[must_use]
pub fn refuse_618(locator: &'static str) -> Refusal {
    Refusal::at(REF_618, locator).expect("registered 618")
}

#[must_use]
pub fn refuse_625(locator: &'static str) -> Refusal {
    Refusal::at(REF_625, locator).expect("registered 625")
}

#[must_use]
pub fn refuse_626(locator: &'static str) -> Refusal {
    Refusal::at(REF_626, locator).expect("registered 626")
}

#[must_use]
pub fn refuse_627(locator: &'static str) -> Refusal {
    Refusal::at(REF_627, locator).expect("registered 627")
}

/// Provisioned host directory layout for `fforest-sealer` (B3D-WP-02b-05).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealerLayout {
    pub service_uid: u32,
    pub store_dir: PathBuf,
    pub scratch_dir: PathBuf,
    pub sock_dir: PathBuf,
    pub sock_path: PathBuf,
    pub principals_path: PathBuf,
}

impl SealerLayout {
    /// Admitted Linux host paths (B3D-WP-02b-05).
    #[must_use]
    pub fn linux(service_uid: u32) -> Self {
        let sock_dir = PathBuf::from("/run/fforest-sealer/sock");
        Self {
            service_uid,
            store_dir: PathBuf::from("/var/lib/fforest-sealer/store"),
            scratch_dir: PathBuf::from("/var/lib/fforest-sealer/scratch"),
            sock_path: sock_dir.join("sealer.sock"),
            sock_dir,
            principals_path: PathBuf::from("/etc/fforest-sealer/sealer_principals.toml"),
        }
    }

    /// Admitted macOS host paths (B3D-WP-02b-05).
    #[must_use]
    pub fn macos(service_uid: u32) -> Self {
        let sock_dir = PathBuf::from("/usr/local/var/run/fforest-sealer/sock");
        Self {
            service_uid,
            store_dir: PathBuf::from("/usr/local/var/fforest-sealer/store"),
            scratch_dir: PathBuf::from("/usr/local/var/fforest-sealer/scratch"),
            sock_path: sock_dir.join("sealer.sock"),
            sock_dir,
            principals_path: PathBuf::from("/usr/local/etc/fforest-sealer/sealer_principals.toml"),
        }
    }

    /// Default layout for the compiled target OS.
    #[must_use]
    pub fn for_current_os(service_uid: u32) -> Self {
        if cfg!(target_os = "macos") {
            Self::macos(service_uid)
        } else {
            Self::linux(service_uid)
        }
    }

    /// Alias for [`Self::for_current_os`].
    #[must_use]
    pub fn host_default(service_uid: u32) -> Self {
        Self::for_current_os(service_uid)
    }

    /// Build a custom root layout (for isolated scratch/E2E fixtures).
    #[must_use]
    pub fn under_root(service_uid: u32, root: &Path) -> Self {
        let sock_dir = root.join("sock");
        Self {
            service_uid,
            store_dir: root.join("store"),
            scratch_dir: root.join("scratch"),
            sock_path: sock_dir.join("sealer.sock"),
            sock_dir,
            principals_path: root.join("sealer_principals.toml"),
        }
    }

    /// Full path to the Unix domain socket.
    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.sock_path
    }

    /// Update `sock_dir` and keep `sock_path` synchronized as `<sock_dir>/sealer.sock`.
    pub fn set_sock_dir(&mut self, dir: PathBuf) {
        self.sock_path = dir.join("sealer.sock");
        self.sock_dir = dir;
    }
}

/// Authorized socket principal roles (`config/sealer_principals.toml`, B3D-WP-02b-23).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PrincipalRole {
    Agent,
    Mirror,
    Admin,
}

impl PrincipalRole {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "agent" => Some(Self::Agent),
            "mirror" => Some(Self::Mirror),
            "admin" | "qual:admin" => Some(Self::Admin),
            _ => None,
        }
    }
}

/// One `[[principal]]` row in `config/sealer_principals.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrincipalEntry {
    pub id: String,
    pub uid: u32,
    pub role: PrincipalRole,
}

/// Decoded `config/sealer_principals.toml` (B3D-WP-02b-23, B3D-LEAD-09 (2)).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrincipalsConfig {
    pub sealer_uid: u32,
    pub principals: Vec<PrincipalEntry>,
    pub digest: Digest32,
}

impl PrincipalsConfig {
    /// Return the authorized principal matching `uid`, if any.
    #[must_use]
    pub fn principal_for_uid(&self, uid: u32) -> Option<&PrincipalEntry> {
        self.principals.iter().find(|p| p.uid == uid)
    }

    /// True if `uid` appears in the configured principals table.
    #[must_use]
    pub fn is_authorized_principal(&self, uid: u32) -> bool {
        self.principal_for_uid(uid).is_some()
    }

    /// All authorized principal UIDs.
    #[must_use]
    pub fn authorized_uids(&self) -> Vec<u32> {
        self.principals.iter().map(|p| p.uid).collect()
    }

    /// True if `uid` is authorized as `PrincipalRole::Mirror` (`fforest-mirror`).
    #[must_use]
    pub fn is_mirror(&self, uid: u32) -> bool {
        self.principals
            .iter()
            .any(|p| p.uid == uid && (p.role == PrincipalRole::Mirror || p.id == "fforest-mirror"))
    }

    /// Compute the canonical domain-separated digest of `(sealer_uid, principals)` (`FMT-SEALER-PRINCIPALS-1`).
    #[must_use]
    pub fn compute_digest(&self) -> Digest32 {
        let mut buf = format!("sealer_uid={}\n", self.sealer_uid);
        for p in &self.principals {
            let role = match p.role {
                PrincipalRole::Agent => "agent",
                PrincipalRole::Mirror => "mirror",
                PrincipalRole::Admin => "admin",
            };
            buf.push_str(&format!("principal={}:{}:{role}\n", p.id, p.uid));
        }
        Digest32::derive("FMT-SEALER-PRINCIPALS-1", buf.as_bytes())
    }
}

/// Parse `config/sealer_principals.toml` under the §30.6 TOML subset.
pub fn parse_principals_toml(path_label: &str, bytes: &[u8]) -> Result<PrincipalsConfig, Refusal> {
    let doc = registry::parse(path_label, bytes)
        .map_err(|_| Refusal::at(REF_218, "sealer.principals.toml").expect("218"))?;
    let sealer_uid = match doc.root.get("sealer_uid") {
        Some(Value::Int(n)) => u32::try_from(*n)
            .map_err(|_| Refusal::at(REF_218, "sealer.principals.sealer_uid").expect("218"))?,
        _ => return Err(Refusal::at(REF_218, "sealer.principals.sealer_uid").expect("218")),
    };
    let mut principals = Vec::new();
    if let Some(val) = doc.root.get("principal") {
        let Value::Array(rows) = val else {
            return Err(Refusal::at(REF_218, "sealer.principals.rows").expect("218"));
        };
        for row in rows {
            let Value::Table(t) = row else {
                return Err(Refusal::at(REF_218, "sealer.principals.row").expect("218"));
            };
            let id = match t.get("id").or_else(|| t.get("name")) {
                Some(Value::Str(s)) => s.clone(),
                _ => return Err(Refusal::at(REF_218, "sealer.principals.id").expect("218")),
            };
            let uid = match t.get("uid") {
                Some(Value::Int(n)) => u32::try_from(*n)
                    .map_err(|_| Refusal::at(REF_218, "sealer.principals.uid").expect("218"))?,
                _ => return Err(Refusal::at(REF_218, "sealer.principals.uid").expect("218")),
            };
            let role = match t.get("role") {
                Some(Value::Str(r)) => PrincipalRole::parse(r)
                    .ok_or_else(|| Refusal::at(REF_218, "sealer.principals.role").expect("218"))?,
                None => {
                    if id == "fforest-mirror" {
                        PrincipalRole::Mirror
                    } else {
                        PrincipalRole::Agent
                    }
                }
                _ => return Err(Refusal::at(REF_218, "sealer.principals.role").expect("218")),
            };
            principals.push(PrincipalEntry { id, uid, role });
        }
    }
    let mut cfg = PrincipalsConfig {
        sealer_uid,
        principals,
        digest: Digest32([0u8; 32]),
    };
    cfg.digest = cfg.compute_digest();
    Ok(cfg)
}

/// Verify startup separation invariants on the sealer process (BD-080):
/// - `current_uid` equals `layout.service_uid`;
/// - `store_dir` and `scratch_dir` exist, are directories, are owned by `layout.service_uid`,
///   and have exact mode `0o700` (zero group/other bits).
///
/// Any failure refuses `FFOREST-REF-618 SealerSeparationAbsent` (exit 7) before opening any store file.
#[cfg(unix)]
pub fn verify_startup_layout(layout: &SealerLayout, current_uid: u32) -> Result<(), Refusal> {
    if current_uid != layout.service_uid {
        return Err(refuse_618("sealer.startup.uid"));
    }
    verify_private_dir(&layout.store_dir, layout.service_uid, "sealer.startup.store")?;
    verify_private_dir(
        &layout.scratch_dir,
        layout.service_uid,
        "sealer.startup.scratch",
    )?;
    Ok(())
}

/// Verify that `dir` exists, is a directory (not a symlink), is owned by `expected_uid`, and has mode `0o700`.
#[cfg(unix)]
pub fn verify_private_dir(
    dir: &Path,
    expected_uid: u32,
    locator: &'static str,
) -> Result<(), Refusal> {
    let meta = fs::symlink_metadata(dir).map_err(|_| refuse_618(locator))?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(refuse_618(locator));
    }
    if meta.uid() != expected_uid {
        return Err(refuse_618(locator));
    }
    if (meta.mode() & 0o777) != 0o700 {
        return Err(refuse_618(locator));
    }
    Ok(())
}

/// B3D-LEAD-09 (2): at start the sealer refuses `330` (exit 7) and does not start unless
/// `sealer_principals.toml`'s `sealer_uid` equals `own_uid()`.
pub fn verify_sealer_principals_uid(
    cfg: &PrincipalsConfig,
    current_uid: u32,
) -> Result<(), Refusal> {
    if cfg.sealer_uid != current_uid {
        return Err(peer::role_required(
            "sealer.startup.principals_uid",
            "fforest-sealer",
            "ledger status",
        ));
    }
    Ok(())
}

/// Read `layout.principals_path` (`218` if unreadable/malformed) and enforce
/// `cfg.sealer_uid == peer::own_uid()` (`330` exit 7) before any store or socket work.
pub fn load_and_verify_principals(layout: &SealerLayout) -> Result<PrincipalsConfig, Refusal> {
    let bytes = fs::read(&layout.principals_path)
        .map_err(|_| Refusal::at(REF_218, "sealer.principals.missing").expect("218"))?;
    let label = layout.principals_path.to_string_lossy();
    let cfg = parse_principals_toml(&label, &bytes)?;
    verify_sealer_principals_uid(&cfg, peer::own_uid())?;
    Ok(cfg)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn make_temp_layout(tag: &str, mode_store: u32, mode_scratch: u32) -> (PathBuf, SealerLayout) {
        let uid = peer::own_uid();
        let root = std::env::temp_dir().join(format!(
            "fforest-sealer-layout-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let layout = SealerLayout::under_root(uid, &root);
        fs::create_dir_all(&layout.store_dir).unwrap();
        fs::create_dir_all(&layout.scratch_dir).unwrap();
        fs::create_dir_all(&layout.sock_dir).unwrap();
        fs::set_permissions(&layout.store_dir, fs::Permissions::from_mode(mode_store)).unwrap();
        fs::set_permissions(&layout.scratch_dir, fs::Permissions::from_mode(mode_scratch)).unwrap();
        (root, layout)
    }

    #[test]
    fn refuses_wrong_uid() {
        let (root, layout) = make_temp_layout("wrong-uid", 0o700, 0o700);
        let other_uid = layout.service_uid.wrapping_add(1);
        let err = verify_startup_layout(&layout, other_uid).unwrap_err();
        assert_eq!(err.code(), REF_618);
        assert_eq!(err.exit().0, 7);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn refuses_loose_store_mode() {
        let (root, layout) = make_temp_layout("loose-store", 0o750, 0o700);
        let err = verify_startup_layout(&layout, layout.service_uid).unwrap_err();
        assert_eq!(err.code(), REF_618);
        assert_eq!(err.exit().0, 7);
        let _ = fs::remove_dir_all(&root);

        let (root2, layout2) = make_temp_layout("loose-scratch", 0o700, 0o755);
        let err2 = verify_startup_layout(&layout2, layout2.service_uid).unwrap_err();
        assert_eq!(err2.code(), REF_618);
        assert_eq!(err2.exit().0, 7);
        let _ = fs::remove_dir_all(&root2);
    }

    #[test]
    fn accepts_provisioned_layout() {
        let (root, layout) = make_temp_layout("ok", 0o700, 0o700);
        verify_startup_layout(&layout, layout.service_uid).expect("valid 0700 layout accepted");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn principals_sealer_uid_mismatch_330() {
        let toml = b"sealer_uid = 999999\n[[principal]]\nid = \"agent-a\"\nuid = 1001\nrole = \"agent\"\n";
        let cfg = parse_principals_toml("config/sealer_principals.toml", toml).unwrap();
        let err = verify_sealer_principals_uid(&cfg, 500).unwrap_err();
        assert_eq!(err.code().0, 330);
        assert_eq!(err.exit().0, 7);
        assert!(verify_sealer_principals_uid(&cfg, 999999).is_ok());
    }
}
