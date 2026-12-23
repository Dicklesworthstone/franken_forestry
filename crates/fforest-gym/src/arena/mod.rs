//! Sealer-private arena boundary (`fforest-gym::arena`, layer E; §27.7, BD-080..BD-085).
//!
//! Only modules inside `crate::arena` can mint or open [`seal::SealedTruth`] values
//! using a [`seal::SealKey`]. The public `fforest-sealer` binary invokes arena entry
//! points without ever naming `mint` or `open`.

pub mod crypto;
pub mod layout;
pub mod probe;
pub mod protocol;
pub mod public_projection;
pub mod seal;
pub mod toy;
pub mod workload;

#[cfg(test)]
mod test_root {
    use std::{
        fs,
        io::ErrorKind,
        path::{Path, PathBuf},
    };

    /// Own only a directory we created. Parallel runners and stale fixtures
    /// may already have the same label, sequence number or recycled PID.
    pub(super) struct TestRoot(PathBuf);

    impl TestRoot {
        pub(super) fn new(label: &str) -> Self {
            let mut dir = fs::DirBuilder::new();
            #[cfg(unix)]
            std::os::unix::fs::DirBuilderExt::mode(&mut dir, 0o700);
            let tmp = std::env::temp_dir();
            let mut seq = 0u64;
            loop {
                let path = tmp.join(format!("ff-gym-{}-{seq}-{label}", std::process::id()));
                match dir.create(&path) {
                    Ok(()) => return Self(path),
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => seq += 1,
                    Err(e) => panic!("cannot create {}: {e}", path.display()),
                }
            }
        }
    }

    impl std::ops::Deref for TestRoot {
        type Target = Path;

        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn equal_labels_never_share_or_clear_a_live_store() {
        let first = TestRoot::new("replay");
        let marker = first.join("keep");
        fs::write(&marker, b"first").unwrap();
        let second = TestRoot::new("replay");
        let path = second.to_path_buf();
        assert_ne!(&*first, &*second);
        assert!(!second.join("keep").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(second.metadata().unwrap().mode() & 0o777, 0o700);
        }
        drop(second);
        assert!(!path.exists());
        assert_eq!(fs::read(marker).unwrap(), b"first");
    }
}
