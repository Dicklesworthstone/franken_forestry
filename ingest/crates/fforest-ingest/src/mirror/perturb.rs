//! Offline mirror verifier and scratch-only live-dependency perturbation checker
//! (`fforest-ingest::mirror::perturb`, `BD-098`, INV-DATA-6, ADR-DATA-10).
//!
//! Neither [`verify`] nor [`perturb_check`] EVER opens a network socket or invokes `curl`.
//! A missing object refuses `267` (`MissingRegisteredArtifact`, exit 8), a tampered byte refuses
//! `218` (`DigestMismatch`, exit 8), and a failed scheduled fetch refuses `268`
//! (`ResolverEndpointUnavailable`, exit 5, retryable), naming every affected path.

use std::fs;
use std::path::Path;

use fforest_core::ids::{Digest32, Sha256};
use fforest_core::refusal::{ExitCode, REF_218, REF_267, REF_268, Refusal, RefusalCode};
use fforest_core::sha256::sha256;

use super::cas::CasStore;

/// One registered mirrored object verified offline against CAS and external SHA-256 digests.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisteredObject {
    pub label: String,
    pub cas_root: Digest32,
    pub content_sha256: Sha256,
    pub terms_root: Option<Digest32>,
    pub terms_sha256: Option<Sha256>,
    pub max_bytes: u64,
    /// True when the scheduled fetch for this object did not succeed (left Pending/268).
    pub scheduled_fetch_failed: bool,
}

/// Perturbation scenarios required by §33.8 `BD-098`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PerturbCase {
    FlipByte,
    HideMember,
    FailScheduledFetch,
}

/// Recorded outcome of one scratch-only perturbation probe.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PerturbResult {
    pub case: PerturbCase,
    pub code: RefusalCode,
    pub exit: ExitCode,
    pub paths: Vec<String>,
}

/// Sanitize a label into a valid dotted refusal locator segment.
fn sanitize_loc(label: &str) -> String {
    let cleaned: String = label
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "unnamed".to_owned()
    } else {
        cleaned
    }
}

fn check_one_root(
    store: &CasStore,
    root: Digest32,
    expected_sha: Sha256,
    max_bytes: u64,
    tag: &str,
    out: &mut Vec<Refusal>,
) {
    let path_str = store.object_path(&root).display().to_string();
    let _ = path_str;
    let loc = format!("mirror.verify.{tag}.{}", sanitize_loc(&root.to_string()));
    if !store.has_object(&root) {
        out.push(Refusal::at(REF_267, loc).expect("owned 267"));
        return;
    }
    if let Err(r) = store.verify_root(root, max_bytes) {
        out.push(Refusal::at(r.code(), loc).expect("owned refusal"));
        return;
    }
    match store.get_bytes(root, max_bytes) {
        Ok(bytes) => {
            if sha256(&bytes) != expected_sha {
                out.push(Refusal::at(REF_218, loc).expect("owned 218"));
            }
        }
        Err(r) => out.push(Refusal::at(r.code(), loc).expect("owned refusal")),
    }
}

/// Offline verification over `registered` objects (zero network calls, zero writes).
///
/// Returns every refusal collected across all registered objects (`267` missing, `218` digest
/// mismatch, `268` failed scheduled fetch).
pub fn verify(store: &CasStore, registered: &[RegisteredObject]) -> Result<(), Vec<Refusal>> {
    let mut refusals = Vec::new();
    for obj in registered {
        let tag = sanitize_loc(&obj.label);
        if obj.scheduled_fetch_failed {
            refusals.push(
                Refusal::at(REF_268, format!("mirror.verify.pending.{tag}")).expect("owned 268"),
            );
            continue;
        }
        check_one_root(
            store,
            obj.cas_root,
            obj.content_sha256,
            obj.max_bytes,
            &format!("content.{tag}"),
            &mut refusals,
        );
        if let (Some(troot), Some(tsha)) = (obj.terms_root, obj.terms_sha256) {
            check_one_root(
                store,
                troot,
                tsha,
                obj.max_bytes,
                &format!("terms.{tag}"),
                &mut refusals,
            );
        }
    }
    if refusals.is_empty() {
        Ok(())
    } else {
        Err(refusals)
    }
}

/// Run the three §33.8 perturbation probes strictly inside `scratch`, never mutating `store`
/// and never issuing any network request.
pub fn perturb_check(
    store: &CasStore,
    registered: &[RegisteredObject],
    scratch: &Path,
) -> Vec<PerturbResult> {
    let mut results = Vec::new();
    let Some(first) = registered.first() else {
        return results;
    };

    // 1. FlipByte on a scratch copy -> expects 218 (exit 8).
    let flip_dir = scratch.join("flip_byte");
    let _ = fs::remove_dir_all(&flip_dir);
    if let Ok(copy) = store.clone_to(&flip_dir) {
        let target = copy.object_path(&first.cas_root);
        if let Ok(mut bytes) = fs::read(&target)
            && let Some(last) = bytes.last_mut()
        {
            *last ^= 0x01;
            let _ = fs::write(&target, &bytes);
        }
        let path_str = target.display().to_string();
        match verify(&copy, std::slice::from_ref(first)) {
            Err(rs) => {
                let code = rs[0].code();
                results.push(PerturbResult {
                    case: PerturbCase::FlipByte,
                    code,
                    exit: rs[0].exit(),
                    paths: vec![path_str],
                });
            }
            Ok(()) => results.push(PerturbResult {
                case: PerturbCase::FlipByte,
                code: REF_218,
                exit: ExitCode(0),
                paths: vec![path_str],
            }),
        }
    }

    // 2. HideMember (remove root or leaf blob in scratch copy) -> expects 267 (exit 8).
    let hide_dir = scratch.join("hide_member");
    let _ = fs::remove_dir_all(&hide_dir);
    if let Ok(copy) = store.clone_to(&hide_dir) {
        let target = copy.object_path(&first.cas_root);
        let _ = fs::remove_file(&target);
        let path_str = target.display().to_string();
        match verify(&copy, std::slice::from_ref(first)) {
            Err(rs) => results.push(PerturbResult {
                case: PerturbCase::HideMember,
                code: rs[0].code(),
                exit: rs[0].exit(),
                paths: vec![path_str],
            }),
            Ok(()) => results.push(PerturbResult {
                case: PerturbCase::HideMember,
                code: REF_267,
                exit: ExitCode(0),
                paths: vec![path_str],
            }),
        }
    }

    // 3. FailScheduledFetch -> expects 268 (exit 5, retryable).
    let mut failed_obj = first.clone();
    failed_obj.scheduled_fetch_failed = true;
    match verify(store, &[failed_obj]) {
        Err(rs) => results.push(PerturbResult {
            case: PerturbCase::FailScheduledFetch,
            code: rs[0].code(),
            exit: rs[0].exit(),
            paths: vec![first.label.clone()],
        }),
        Ok(()) => results.push(PerturbResult {
            case: PerturbCase::FailScheduledFetch,
            code: REF_268,
            exit: ExitCode(0),
            paths: vec![first.label.clone()],
        }),
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn setup(tag: &str) -> (PathBuf, CasStore, RegisteredObject) {
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-ingest-perturb-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let store = CasStore::new(dir.join("mirror"));
        let body = b"registered federal release payload";
        let terms = b"public domain terms v1";
        let cas_root = store.put_bytes(body).unwrap();
        let terms_root = store.put_bytes(terms).unwrap();
        let reg = RegisteredObject {
            label: "usfs.fia.tx.2026".into(),
            cas_root,
            content_sha256: sha256(body),
            terms_root: Some(terms_root),
            terms_sha256: Some(sha256(terms)),
            max_bytes: 1_048_576,
            scheduled_fetch_failed: false,
        };
        (dir, store, reg)
    }

    #[test]
    fn flip_byte_218() {
        let (dir, store, reg) = setup("flip");
        let scratch = dir.join("scratch");
        let res = perturb_check(&store, std::slice::from_ref(&reg), &scratch);
        let flip = res.iter().find(|r| r.case == PerturbCase::FlipByte).unwrap();
        assert_eq!(flip.code, REF_218);
        assert_eq!(flip.exit.0, 8);
        assert!(!flip.paths.is_empty());
        // Original store remains intact and verifies cleanly.
        assert!(verify(&store, &[reg]).is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hide_member_267() {
        let (dir, store, reg) = setup("hide");
        let scratch = dir.join("scratch");
        let res = perturb_check(&store, std::slice::from_ref(&reg), &scratch);
        let hide = res.iter().find(|r| r.case == PerturbCase::HideMember).unwrap();
        assert_eq!(hide.code, REF_267);
        assert_eq!(hide.exit.0, 8);
        assert!(!hide.paths.is_empty());
        assert!(verify(&store, &[reg]).is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_fetch_268() {
        let (dir, store, reg) = setup("fail");
        let scratch = dir.join("scratch");
        let res = perturb_check(&store, &[reg], &scratch);
        let fail = res
            .iter()
            .find(|r| r.case == PerturbCase::FailScheduledFetch)
            .unwrap();
        assert_eq!(fail.code, REF_268);
        assert_eq!(fail.exit.0, 5);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_live_substitute() {
        // Static proof: perturb.rs references zero network or subprocess APIs, and removing
        // a stored object refuses 267 with zero objects written outside scratch.
        let src = include_str!("perturb.rs");
        let prod = src.split("#[cfg(test)]").next().unwrap();
        assert!(!prod.contains("std::net"));
        assert!(!prod.contains("Command"));

        let (dir, store, reg) = setup("nolive");
        let count_before = store.object_count();
        let scratch = dir.join("scratch");
        let _ = perturb_check(&store, std::slice::from_ref(&reg), &scratch);
        assert_eq!(store.object_count(), count_before);

        fs::remove_file(store.object_path(&reg.cas_root)).unwrap();
        let errs = verify(&store, &[reg]).unwrap_err();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].code(), REF_267);
        assert_eq!(store.object_count(), count_before - 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
