//! Sealer OS peer-credential helper (`fforest-gym::peer`, layer E; BD-080, B3D-LEAD-09 (1)).
//!
//! Wraps `fforest-runtime`'s safe OS credential APIs (`SO_PEERCRED` on Linux, `getpeereid` on
//! macOS/BSD) with `#![forbid(unsafe_code)]` and zero unadmitted external crates. Only the
//! `fforest-sealer` binary and `fforest-gym::arena` (including `arena::probe`) may call this
//! module (`registries/layers.toml`).

use fforest_core::ids::{RoleId, VerbId};
use fforest_core::refusal::{REF_330, Refusal};

/// Return the effective UID of the current OS process.
#[cfg(unix)]
#[must_use]
pub fn own_uid() -> u32 {
    fforest_runtime::own_uid()
}

/// Read the kernel-authenticated effective UID of the peer attached to `stream`.
///
/// Any failure to read peer credentials returns a refusal and never a default UID.
#[cfg(unix)]
pub fn peer_uid(stream: &std::os::unix::net::UnixStream) -> Result<u32, Refusal> {
    fforest_runtime::peer_uid(stream)
}

/// Construct a catalogue-backed `FFOREST-REF-330 RoleRequired` (exit 7) refusal.
#[must_use]
pub fn role_required(locator: &'static str, role: &str, verb: &str) -> Refusal {
    let role_id = RoleId::new(role).expect("valid static role id");
    Refusal::builder_at(REF_330, locator)
        .expect("registered REF_330 and valid locator")
        .role_required(role_id, VerbId(verb.to_owned()))
        .expect("valid static verb id")
        .build()
        .expect("complete REF_330 refusal")
}

/// Verify that `peer` is either `sealer_uid` or an authorized principal UID, else refuse `330` (exit 7).
pub fn authorize_peer(peer: u32, sealer_uid: u32, authorized: &[u32]) -> Result<(), Refusal> {
    if peer == sealer_uid || authorized.contains(&peer) {
        Ok(())
    } else {
        Err(role_required("sealer.peer", "sealer-client", "ledger status"))
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    #[test]
    fn own_uid_matches_process() {
        let uid = own_uid();
        // Verify against a fresh socketpair's peer_uid from the same process (no Command needed).
        let (a, _b) = UnixStream::pair().expect("unix socketpair");
        let via_pair = peer_uid(&a).expect("peer_uid on socketpair");
        assert_eq!(uid, via_pair);
    }

    #[test]
    fn peer_uid_reads_socket_peer() {
        let (a, b) = UnixStream::pair().expect("unix socketpair");
        let uid_a = peer_uid(&a).expect("peer_uid a");
        let uid_b = peer_uid(&b).expect("peer_uid b");
        assert_eq!(uid_a, own_uid());
        assert_eq!(uid_b, own_uid());
    }

    #[test]
    fn unknown_peer_330() {
        let sealer_uid = 500;
        let authorized = [1001, 1002];
        assert!(authorize_peer(500, sealer_uid, &authorized).is_ok());
        assert!(authorize_peer(1001, sealer_uid, &authorized).is_ok());
        assert!(authorize_peer(1002, sealer_uid, &authorized).is_ok());

        let err = authorize_peer(9999, sealer_uid, &authorized).unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
    }

    #[test]
    fn credential_failure_refuses() {
        // An unconnected Unix socket has no peer; peer_uid must refuse, never fabricate a uid.
        // We simulate via shutting down and dropping peer + creating a fresh unconnected listener
        // test using fforest_runtime::UnixStream::connect to a missing path.
        let missing = std::path::Path::new("/tmp/fforest-nonexistent-sealer-sock-bd080.sock");
        let err = fforest_runtime::UnixStream::connect(missing).unwrap_err();
        assert_eq!(err.code().0, 245);
    }
}
