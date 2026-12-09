//! One-leaf-per-call binary dispatcher and staging path layout (`BD-091`, B3D-WP-03-40, -85).
//!
//! Output contract: writes ONLY the single P-8 canonical JSON [`IngestLeafResult`] line
//! returned by the leaf plus a single `\n` to stdout. No banner, progress, or debug text.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use fforest_core::data_contract::{IngestLeafResult, encode};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_110, REF_218, Refusal};

/// Signature of one registered `fforest-ingest` leaf handler.
pub type LeafFn = fn(argv: &[String], staging: &Path) -> Result<Vec<(String, Digest32)>, Refusal>;

/// Canonical staging directory for a staged object: `<root>/staging/<fmt_id>/<blake3>/`
/// (B3D-WP-03-40). Refuses invalid `fmt_id` components containing path separators or `..`.
pub fn staging_dir(fmt_id: &str, digest: &Digest32, root: &Path) -> Result<PathBuf, Refusal> {
    if fmt_id.is_empty()
        || fmt_id == "."
        || fmt_id == ".."
        || fmt_id.contains('/')
        || fmt_id.contains('\\')
        || fmt_id.chars().any(char::is_control)
    {
        return Err(
            Refusal::at(REF_218, "ingest.staging_dir.invalid_fmt_id").expect("owned refusal 218"),
        );
    }
    Ok(root
        .join("staging")
        .join(fmt_id)
        .join(digest.to_string()))
}

/// Dispatch `args` (`[--staging <dir>] <leaf> [leaf-args...]`) against `leaves` and write
/// exactly one P-8 canonical JSON [`IngestLeafResult`] line + `\n` to `out`.
///
/// Returns exit code `0` on success or the refusal's registered Spine exit code (`2..=9`).
pub fn main_with(
    args: &[String],
    leaves: &BTreeMap<&'static str, LeafFn>,
    out: &mut dyn Write,
) -> u8 {
    let (staging, rest) = match args {
        [flag, dir, tail @ ..] if flag == "--staging" => (PathBuf::from(dir), tail),
        other => (PathBuf::from("."), other),
    };

    let (leaf_name, leaf_args) = match rest {
        [a, b, tail @ ..] if a == "landbase" && b == "compile" => ("landbase compile", tail),
        [first, tail @ ..] => (first.as_str(), tail),
        [] => {
            let r = Refusal::at(REF_110, "ingest.dispatch.missing_leaf")
                .expect("owned refusal 110");
            return emit_result("dispatch", Vec::new(), Some(r), out);
        }
    };

    let Some(handler) = leaves.get(leaf_name) else {
        let r = Refusal::at(REF_110, "ingest.dispatch.unknown_leaf")
            .expect("owned refusal 110");
        return emit_result(
            if leaf_name.trim().is_empty() {
                "unknown"
            } else {
                leaf_name
            },
            Vec::new(),
            Some(r),
            out,
        );
    };

    match handler(leaf_args, &staging) {
        Ok(staged) => emit_result(leaf_name, staged, None, out),
        Err(refusal) => emit_result(leaf_name, Vec::new(), Some(refusal), out),
    }
}

fn emit_result(
    leaf: &str,
    staged: Vec<(String, Digest32)>,
    refusal: Option<Refusal>,
    out: &mut dyn Write,
) -> u8 {
    let exit = refusal.as_ref().map_or(0, |r| r.exit().0);
    let safe_leaf = if leaf.is_empty() || leaf.trim() != leaf || leaf.chars().any(char::is_control)
    {
        "dispatch".to_owned()
    } else {
        leaf.to_owned()
    };
    let result = IngestLeafResult {
        leaf: safe_leaf,
        staged,
        refusal,
    };
    let bytes = encode(&result).expect("IngestLeafResult canonical encoding");
    if out.write_all(&bytes).is_err() || out.write_all(b"\n").is_err() {
        return 5;
    }
    exit
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::data_contract::decode;
    use fforest_core::refusal::REF_275;

    fn ok_leaf(_argv: &[String], _staging: &Path) -> Result<Vec<(String, Digest32)>, Refusal> {
        Ok(vec![(
            "FMT-DATASRC-1".into(),
            Digest32::derive("TEST/leaf", b"payload"),
        )])
    }

    fn err_leaf(_argv: &[String], _staging: &Path) -> Result<Vec<(String, Digest32)>, Refusal> {
        Err(Refusal::at(REF_275, "ingest.test.revoked").expect("owned refusal 275"))
    }

    #[test]
    fn dispatcher_writes_leaf_line() {
        let mut leaves: BTreeMap<&'static str, LeafFn> = BTreeMap::new();
        leaves.insert("echo", ok_leaf);
        leaves.insert("fail", err_leaf);

        let mut buf = Vec::new();
        let exit = main_with(&["echo".into()], &leaves, &mut buf);
        assert_eq!(exit, 0);
        assert_eq!(buf.iter().filter(|&&b| b == b'\n').count(), 1);
        assert!(buf.ends_with(b"\n"));
        let decoded: IngestLeafResult = decode(&buf[..buf.len() - 1]).unwrap();
        assert_eq!(decoded.leaf, "echo");
        assert_eq!(decoded.staged.len(), 1);
        assert!(decoded.refusal.is_none());

        let mut err_buf = Vec::new();
        let err_exit = main_with(&["fail".into()], &leaves, &mut err_buf);
        assert_eq!(err_exit, 7);
        assert_eq!(err_buf.iter().filter(|&&b| b == b'\n').count(), 1);
        let decoded_err: IngestLeafResult = decode(&err_buf[..err_buf.len() - 1]).unwrap();
        assert_eq!(decoded_err.refusal.unwrap().code(), REF_275);
    }

    #[test]
    fn staging_dir_layout() {
        let d = Digest32::derive("TEST/staging", b"row-bytes");
        let p = staging_dir("FMT-DATASRC-1", &d, Path::new("/tmp/root")).unwrap();
        assert_eq!(
            p,
            PathBuf::from(format!("/tmp/root/staging/FMT-DATASRC-1/{d}"))
        );
        assert_eq!(
            staging_dir("../escape", &d, Path::new("/tmp/root"))
                .unwrap_err()
                .code(),
            REF_218
        );
    }
}
