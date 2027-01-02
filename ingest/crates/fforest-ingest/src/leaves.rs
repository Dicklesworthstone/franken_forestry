//! Registered `fforest-ingest` single-leaf handlers (`BD-108`, `BD-130`, B3D-WP-03-40, -83, -85,
//! B3D-WP-04-07).
//!
//! All 10 leaves (8 ingest-backed §33.7 CLI leaves + `BD-095`'s `scan` + `BD-130`'s
//! `landbase compile`) register in [`registered_leaves`] and emit one canonical P-8
//! `IngestLeafResult` line via `bin_dispatch`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fforest_core::data_contract::{
    ExportBundle, ExportKind, ExportMember, LicenceSet, MirrorReceipt, MvcTier,
    NoticeBundle, ProductPolicy, ValidationCorpusManifest, decode, decode_resolvers_toml,
    decode_sources_toml, encode,
};
use fforest_core::ids::{
    Digest32, LandbaseId, PersonId, Principal, RegistryRef, ReleaseId, RoleId, Sha256, SourceId,
    VerbId,
};
use fforest_core::refusal::{
    Locator, REF_110, REF_119, REF_218, REF_258, REF_267, REF_268, REF_270,
    REF_330, REF_527, REF_553, Refusal, RefusalCode,
};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef};

use crate::bin_dispatch::{LeafFn, staging_dir};
use crate::clock::host_now;
use crate::compile::corpus::{CorpusAuditFlags, audit_corpus_bytes, corpus_id_for, list_promoted_landbase_roots};
use crate::compile::geo::{
    GeoCompileOptions, check_geo_cli_flags, compile_geo_coverage_seal, compile_geo_full,
    load_geo_inputs_from_dir, load_geo_stage6_to_9_inputs_from_dir, stage_geo_artifact,
    touched_tiles_for_amendment,
};
use crate::compile::lbsrc::parse_lbsrc_toml;
use crate::compile::oracle::{
    LiveOracleToolProbe, OracleConvertContext, OracleCsvBundle, OracleRecipeRunner,
    OracleToolProbe, ProcessRecipeRunner, ProducerFlag, RecipeConfig, StageFault,
    check_producer_matches_base, convert_oracle_csvs, parse_recipe_toml, parse_tools_toml,
    fresh_oracle_dir, run_oracle_pipeline, stage_oracle_artifact, verify_oracle_tool_pins,
};
use crate::confidentiality::{effective_user_is_mirror, scan_leaf};
use crate::dialects;
use crate::licence::{TermsEntry, TermsIndex, check_oralic, notice_leaf, verify_export};
use crate::mirror::IngestCasStore;
use crate::quarantine::{self, CellReaderRegistry, ImportQuarantineRegion, QuarantineContext};
use crate::revoke::check_input_closure_not_revoked;
use crate::sources::fiadb::check_manifest_fiadb_pins;

fn check_manifest_not_revoked(
    staging: &Path,
    manifest: &ValidationCorpusManifest,
) -> Result<(), Refusal> {
    let mut sources: Vec<&str> = manifest
        .sources
        .iter()
        .map(|s| s.source_id.as_str())
        .collect();
    sources.extend(manifest.licences.sources.keys().map(String::as_str));
    let mut digests: Vec<Digest32> = Vec::new();
    digests.extend(manifest.compiled_landbase_digests.iter().copied());
    digests.extend(manifest.pair_corpora.iter().copied());
    if let Some(mill_root) = manifest.analog_mill_universe {
        digests.push(mill_root);
    }
    check_input_closure_not_revoked(staging, &sources, &digests)
}

fn ref_at(code: RefusalCode, where_: &str) -> Refusal {
    Refusal::at(code, where_).expect("owned refusal code with valid locator")
}

fn ref330(verb: &str) -> Refusal {
    Refusal::builder(
        REF_330,
        Locator::new("ingest.leaf.role_required").expect("valid locator"),
        RegistryRef::new("registries/refusals.toml#FFOREST-REF-330").expect("valid ref"),
    )
    .expect("330 builder")
    .role_required(
        RoleId::new("fforest-mirror").expect("valid role"),
        VerbId::new(verb).expect("valid verb"),
    )
    .expect("role_required")
    .build()
    .expect("330 refusal")
}

/// Complete map of the 10 registered `fforest-ingest` leaves (`BD-108`, `BD-130`,
/// B3D-WP-03-83, -85, B3D-WP-04-07).
pub fn registered_leaves() -> BTreeMap<&'static str, LeafFn> {
    let mut leaves: BTreeMap<&'static str, LeafFn> = BTreeMap::new();
    leaves.insert("corpus-audit", corpus_audit_leaf);
    leaves.insert("corpus-build", corpus_build_leaf);
    leaves.insert("landbase compile", landbase_compile_leaf);
    leaves.insert("license-check", license_check_leaf);
    leaves.insert("mirror", mirror_leaf);
    leaves.insert("notice", notice_leaf_cmd);
    leaves.insert("quarantine", quarantine_leaf);
    leaves.insert("resolver-snapshot", resolver_snapshot_leaf);
    leaves.insert("scan", scan_leaf);
    leaves.insert("verify", verify_leaf);
    leaves
}

fn parse_kv(argv: &[String], switches: &[&str]) -> Result<BTreeMap<String, String>, Refusal> {
    let mut map = BTreeMap::new();
    let mut i = 0;
    while i < argv.len() {
        let tok = argv[i].as_str();
        if !tok.starts_with("--") {
            return Err(ref_at(REF_110, "ingest.leaf.unexpected_positional"));
        }
        if switches.contains(&tok) {
            map.insert(tok.to_owned(), String::new());
            i += 1;
            continue;
        }
        let Some(val) = argv.get(i + 1) else {
            return Err(ref_at(REF_110, "ingest.leaf.missing_flag_value"));
        };
        if map.insert(tok.to_owned(), val.clone()).is_some() {
            return Err(ref_at(REF_110, "ingest.leaf.duplicate_flag"));
        }
        i += 2;
    }
    Ok(map)
}

fn stage_p8_bytes(
    root: &Path,
    fmt_id: &str,
    payload: &[u8],
) -> Result<(String, Digest32), Refusal> {
    let cas = IngestCasStore::new(root.join("cas"));
    let digest = cas.put_bytes(payload)?;
    let dir = staging_dir(fmt_id, &digest, root)?;
    fs::create_dir_all(&dir).map_err(|_| ref_at(REF_553, "ingest.stage.mkdir"))?;
    fs::write(dir.join("payload.json"), payload)
        .map_err(|_| ref_at(REF_553, "ingest.stage.write"))?;
    Ok((fmt_id.to_owned(), digest))
}

fn path_touches_custody(path: &Path) -> bool {
    path.components()
        .any(|c| c.as_os_str().to_str() == Some("custody"))
}

/// Redact credential-bearing CLI argument values per B3D-WP-03-30.
pub fn redact_argv(argv: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(argv.len());
    let mut redact_next = false;
    for tok in argv {
        if redact_next {
            out.push("<redacted>".to_owned());
            redact_next = false;
            continue;
        }
        let lower = tok.to_ascii_lowercase();
        if lower.contains("token")
            || lower.contains("secret")
            || lower.contains("password")
            || lower.contains("authorization")
            || lower.contains("api-key")
            || lower.contains("apikey")
        {
            if let Some((flag, _)) = tok.split_once('=') {
                out.push(format!("{flag}=<redacted>"));
            } else {
                out.push(tok.clone());
                redact_next = true;
            }
        } else {
            out.push(tok.clone());
        }
    }
    out
}

/// Validate redirect target host against a publisher's exact `redirect_hosts` allowlist (B3D-WP-03-30).
pub fn check_redirect_host(host: &str, allowed_hosts: &[String]) -> Result<(), Refusal> {
    if allowed_hosts.iter().any(|h| h == host) {
        Ok(())
    } else {
        Err(ref_at(REF_268, "ingest.mirror.unlisted_redirect_host"))
    }
}

/// Effective per-publisher rate limit (req/s): unset defaults to 1; SEC capped at 10 (B3D-WP-03-30).
pub fn effective_rate_limit(publisher: &str, configured: Option<u32>) -> u32 {
    let is_sec = publisher.to_ascii_lowercase().contains("sec");
    let raw = configured.unwrap_or(1).max(1);
    if is_sec { raw.min(10) } else { raw }
}

/// `fforest-ingest mirror` leaf (`data mirror`, mirror-role only `330`).
pub fn mirror_leaf(argv: &[String], staging: &Path) -> Result<Vec<(String, Digest32)>, Refusal> {
    mirror_leaf_with(argv, staging, effective_user_is_mirror())
}

pub fn mirror_leaf_with(
    argv: &[String],
    staging: &Path,
    caller_is_mirror: bool,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    if !caller_is_mirror {
        return Err(ref330("data mirror"));
    }
    let flags = parse_kv(argv, &["--verify-only"])?;
    let Some(manifest_p) = flags.get("--manifest") else {
        return Err(ref_at(REF_110, "ingest.mirror.missing_manifest"));
    };
    if !Path::new(manifest_p).is_file() {
        return Err(ref_at(REF_267, "ingest.mirror.missing_manifest_file"));
    }
    if flags.contains_key("--verify-only") {
        let source_filter = flags.get("--source").map(String::as_str);
        return verify_week1_manifest_filtered(Path::new(manifest_p), staging, false, source_filter);
    }
    // Live HTTP mirror capture requires owner-set FMT-MIRROR-ID-1 contact rows and pinned
    // FF-ORA curl/bsdtar descriptors. Validate manifest first and check contact availability so
    // an unset publisher fails closed with retryable 268 (INV-DATA-6, B3D-WP-03-30).
    let manifest_bytes = fs::read(manifest_p)
        .map_err(|_| ref_at(REF_267, "ingest.mirror.missing_manifest_file"))?;
    let rows = crate::mirror::decode_week1_manifest_toml(&manifest_bytes)?;
    let id_path = staging.join("registries").join("mirror_identity.toml");
    let contacts = if id_path.is_file() {
        let raw_id =
            fs::read(&id_path).map_err(|_| ref_at(REF_267, "ingest.mirror.identity_read"))?;
        crate::mirror::decode_mirror_identity_toml(&raw_id)?
    } else {
        Vec::new()
    };
    let source_filter = flags.get("--source").map(String::as_str);
    for row in rows.iter().filter(|r| {
        source_filter.is_none_or(|f| r.source_id == f || r.source_id.starts_with(&format!("{f}.")))
    }) {
        let has_ua = crate::mirror::resolve_contact(&contacts, &row.source_id)
            .and_then(crate::mirror::MirrorContact::configured_user_agent)
            .is_some();
        if !has_ua {
            return Err(ref_at(REF_268, "ingest.mirror.unset_publisher_contact"));
        }
    }
    // Without pinned FF-ORA tool paths wired by the host mirror runner, fail closed retryable 268.
    Err(ref_at(REF_268, "ingest.mirror.fetch_not_configured"))
}

/// `fforest-ingest verify` leaf (`data verify`, B3D-WP-03-31, -53).
pub fn verify_leaf(argv: &[String], staging: &Path) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &["--perturb-check"])?;
    let has_corpus = flags.contains_key("--corpus");
    let has_manifest = flags.contains_key("--manifest");
    if has_corpus == has_manifest {
        return Err(ref_at(REF_110, "ingest.verify.require_one_selector"));
    }
    let perturb = flags.contains_key("--perturb-check");
    if let Some(manifest_p) = flags.get("--manifest") {
        let p = Path::new(manifest_p);
        if path_touches_custody(p) {
            return Err(ref330("data verify"));
        }
        return verify_week1_manifest(p, staging, perturb);
    }
    let corpus_p = Path::new(flags.get("--corpus").expect("checked"));
    if path_touches_custody(corpus_p) {
        return Err(ref330("data verify"));
    }
    let raw = fs::read(corpus_p).map_err(|_| ref_at(REF_267, "ingest.verify.corpus_absent"))?;
    let manifest: ValidationCorpusManifest = decode(&raw)?;
    manifest.validate()?;
    if perturb {
        let mut flipped = raw.clone();
        if let Some(b) = flipped.first_mut() {
            *b ^= 0x01;
        }
        let expected_sha = sha256(&raw);
        if sha256(&flipped) == expected_sha {
            return Err(ref_at(REF_218, "ingest.verify.perturb_flip_undetected"));
        }
    }
    Ok(vec![stage_p8_bytes(staging, "FMT-CORPUS-1", &raw)?])
}

/// Verify Week-1 mirror receipts under `<staging>/mirror/week1/receipts/<source_id>__<release>.json`.
///
/// Enforces B3D-WP-03-53:
/// - missing receipt -> `268` (Pending, retryable);
/// - missing member blob under `<staging>/mirror/week1/blobs/<source_id>__<release>.bin` -> `267`;
/// - `content_sha256` or `terms_sha256` mismatch -> `218`;
/// - `vintage_tag != release` -> `258` (exit 6);
/// - `--perturb-check` verifies a 1-byte scratch flip fails with `218` and hiding a member fails with `267`.
pub fn verify_week1_manifest(
    manifest_path: &Path,
    staging: &Path,
    perturb_check: bool,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    verify_week1_manifest_filtered(manifest_path, staging, perturb_check, None)
}

/// Variant of [`verify_week1_manifest`] supporting optional `--source <id>` filtering.
pub fn verify_week1_manifest_filtered(
    manifest_path: &Path,
    staging: &Path,
    perturb_check: bool,
    source_filter: Option<&str>,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let raw = fs::read(manifest_path)
        .map_err(|_| ref_at(REF_267, "ingest.verify.manifest_unreadable"))?;
    let doc = fforest_core::registry::parse("week1_manifest.toml", &raw)
        .map_err(|_| ref_at(fforest_core::refusal::REF_527, "ingest.verify.manifest_subset"))?;
    let rows = match doc.root.get("source") {
        Some(fforest_core::registry::Value::Array(items)) => items,
        None => return Ok(Vec::new()),
        _ => return Err(ref_at(REF_218, "ingest.verify.manifest_rows")),
    };
    let mut staged = Vec::new();
    for item in rows {
        let fforest_core::registry::Value::Table(t) = item else {
            return Err(ref_at(REF_218, "ingest.verify.manifest_row"));
        };
        let Some(fforest_core::registry::Value::Str(sid)) = t.get("source_id") else {
            return Err(ref_at(REF_218, "ingest.verify.source_id"));
        };
        if let Some(f) = source_filter
            && sid != f
            && !sid.starts_with(&format!("{f}."))
        {
            continue;
        }
        let Some(fforest_core::registry::Value::Str(release)) = t.get("release") else {
            return Err(ref_at(REF_218, "ingest.verify.release"));
        };
        if let Some(fforest_core::registry::Value::Str(vintage)) = t.get("vintage_tag")
            && vintage != release
        {
            return Err(ref_at(REF_258, "ingest.verify.vintage_release_mismatch"));
        }
        let receipt_path = staging
            .join("mirror")
            .join("week1")
            .join("receipts")
            .join(format!("{sid}__{release}.json"));
        if !receipt_path.is_file() {
            return Err(ref_at(REF_268, "ingest.verify.receipt_pending"));
        }
        let rbytes =
            fs::read(&receipt_path).map_err(|_| ref_at(REF_267, "ingest.verify.receipt_read"))?;
        let receipt: MirrorReceipt = decode(&rbytes)?;
        receipt.validate()?;
        if let Some(fforest_core::registry::Value::Str(exp_terms)) = t.get("terms_sha256") {
            let exp: Sha256 = exp_terms
                .parse()
                .map_err(|_| ref_at(REF_218, "ingest.verify.terms_sha256"))?;
            if receipt.terms_sha256 != exp {
                return Err(ref_at(REF_218, "ingest.verify.terms_mismatch"));
            }
        }
        let blob_path = staging
            .join("mirror")
            .join("week1")
            .join("blobs")
            .join(format!("{sid}__{release}.bin"));
        if !blob_path.is_file() {
            return Err(ref_at(REF_267, "ingest.verify.blob_absent"));
        }
        let blob = fs::read(&blob_path).map_err(|_| ref_at(REF_267, "ingest.verify.blob_read"))?;
        if sha256(&blob) != receipt.content_sha256 {
            return Err(ref_at(REF_218, "ingest.verify.content_mismatch"));
        }
        if perturb_check {
            // Exercise scratch-only BD-098 perturbation checker over an isolated CAS copy.
            let probe_root = staging
                .join("scratch")
                .join(format!("perturb-{}-{}", sid, release));
            let _ = fs::remove_dir_all(&probe_root);
            let probe_store = IngestCasStore::new(probe_root.join("mirror"));
            let cas_root = probe_store.put_bytes(&blob)?;
            let reg = crate::mirror::RegisteredObject {
                label: format!("{sid}.{release}"),
                cas_root,
                content_sha256: receipt.content_sha256,
                terms_root: None,
                terms_sha256: None,
                max_bytes: (blob.len() as u64).saturating_add(64),
                scheduled_fetch_failed: false,
            };
            let results =
                crate::mirror::perturb_check(&probe_store, &[reg], &probe_root.join("cases"));
            let _ = fs::remove_dir_all(&probe_root);
            let flip_ok = results.iter().any(|r| {
                r.case == crate::mirror::PerturbCase::FlipByte && r.code == REF_218 && r.exit.0 == 8
            });
            let hide_ok = results.iter().any(|r| {
                r.case == crate::mirror::PerturbCase::HideMember
                    && r.code == REF_267
                    && r.exit.0 == 8
            });
            let fail_ok = results.iter().any(|r| {
                r.case == crate::mirror::PerturbCase::FailScheduledFetch
                    && r.code == REF_268
                    && r.exit.0 == 5
            });
            if !flip_ok {
                return Err(ref_at(REF_218, "ingest.verify.perturb_failed"));
            }
            if !hide_ok {
                return Err(ref_at(REF_267, "ingest.verify.perturb_hide_failed"));
            }
            if !fail_ok {
                return Err(ref_at(REF_268, "ingest.verify.perturb_fetch_failed"));
            }
        }
        staged.push(stage_p8_bytes(staging, "FMT-DATASRC-1", &rbytes)?);
    }
    Ok(staged)
}

/// `fforest-ingest license-check` leaf (`data license-check`, NEVER reads `custody/dictionary.toml`).
pub fn license_check_leaf(
    argv: &[String],
    staging: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &[])?;
    let sbom = flags.get("--oralic-sbom");
    let corpus = flags.get("--corpus");
    let export = flags.get("--export-path");
    // A detached export and an oracle review may be requested together.
    // Never return a successful receipt for only part of the requested work.
    if flags.iter().any(|(key, value)| {
        !matches!(
            key.as_str(),
            "--corpus"
                | "--export-path"
                | "--oralic-sbom"
                | "--oralic-decisions"
                | "--oralic-builds"
        ) || value.trim().is_empty()
            || value.starts_with("--")
    }) || (sbom.is_none()
        && (flags.contains_key("--oralic-decisions") || flags.contains_key("--oralic-builds")))
        || flags
            .get("--oralic-decisions")
            .is_some_and(|paths| paths.split(',').any(|path| path.trim().is_empty()))
    {
        return Err(ref_at(REF_110, "ingest.license_check.invalid_options"));
    }
    let export_pair = match (corpus, export) {
        (Some(c), Some(e)) => Some((c, e)),
        (None, None) if sbom.is_some() => None,
        (None, _) => return Err(ref_at(REF_110, "ingest.license_check.missing_corpus")),
        (_, None) => return Err(ref_at(REF_110, "ingest.license_check.missing_export_path")),
    };

    let mut reports = Vec::new();
    if let Some(sbom_p) = sbom {
        let dec_paths: Vec<PathBuf> = flags
            .get("--oralic-decisions")
            .map(|raw| raw.split(',').map(str::trim).map(PathBuf::from).collect())
            .unwrap_or_default();
        let dec_refs: Vec<&Path> = dec_paths.iter().map(PathBuf::as_path).collect();
        let builds_pb = flags.get("--oralic-builds").map(PathBuf::from);
        let report = check_oralic(&dec_refs, Path::new(sbom_p), builds_pb.as_deref())?;
        reports.push(report.to_p8_bytes()?);
    }
    if let Some((corpus_p, export_p)) = export_pair {
        reports.push(check_detached_export(staging, corpus_p, export_p)?);
    }
    reports
        .iter()
        .map(|bytes| stage_p8_bytes(staging, "FMT-DATASRC-1", bytes))
        .collect()
}

// A detached check covers the complete immutable input supplied by the caller.
// Do not interpret a missing entry, link or unreadable file as an empty export.
fn detached_input(path: &Path) -> Result<fs::FileType, Refusal> {
    if path_touches_custody(path) {
        return Err(ref330("data license-check"));
    }
    let kind = fs::symlink_metadata(path)
        .map_err(|_| ref_at(REF_218, "ingest.license_check.input_missing"))?
        .file_type();
    if !kind.is_file() && !kind.is_dir() {
        return Err(ref_at(REF_218, "ingest.license_check.unsupported_member"));
    }
    let resolved = fs::canonicalize(path)
        .map_err(|_| ref_at(REF_218, "ingest.license_check.resolve_input"))?;
    if path_touches_custody(&resolved) {
        return Err(ref330("data license-check"));
    }
    Ok(kind)
}

fn export_members(root: &Path, directory: bool) -> Result<Vec<ExportMember>, Refusal> {
    let mut files = Vec::new();
    let mut pending = Vec::new();
    let bad_name = || ref_at(REF_218, "ingest.license_check.member_name");
    if directory {
        pending.push((String::new(), root.to_owned()));
    } else {
        let name = root
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(bad_name)?;
        files.push((name.to_owned(), root.to_owned()));
    }
    while let Some((prefix, dir)) = pending.pop() {
        let read_err = |_| ref_at(REF_553, "ingest.license_check.read_dir");
        for entry in fs::read_dir(dir).map_err(read_err)? {
            let entry = entry.map_err(read_err)?;
            let part = entry.file_name().into_string().map_err(|_| bad_name())?;
            let name = format!("{prefix}{part}");
            let path = entry.path();
            if detached_input(&path)?.is_dir() {
                pending.push((format!("{name}/"), path));
            } else {
                files.push((name, path));
            }
        }
    }
    files.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    files
        .into_iter()
        .map(|(name, path)| {
            let bytes =
                fs::read(path).map_err(|_| ref_at(REF_218, "ingest.license_check.read_member"))?;
            Ok(ExportMember {
                name,
                kind: ExportKind::Facts,
                source_ids: Vec::new(),
                bytes,
            })
        })
        .collect()
}

fn check_detached_export(
    staging: &Path,
    corpus_p: &str,
    export_p: &str,
) -> Result<Vec<u8>, Refusal> {
    if !detached_input(Path::new(corpus_p))?.is_file() {
        return Err(ref_at(REF_218, "ingest.license_check.read_corpus"));
    }
    let raw_manifest =
        fs::read(corpus_p).map_err(|_| ref_at(REF_218, "ingest.license_check.read_corpus"))?;
    let manifest: ValidationCorpusManifest = decode(&raw_manifest)?;
    check_manifest_not_revoked(staging, &manifest)?;
    let root = Path::new(export_p);
    let directory = detached_input(root)?.is_dir();
    let bundle = ExportBundle {
        policy: ProductPolicy::PublicCore,
        as_of: host_now().lo,
        members: export_members(root, directory)?,
        // verify_export derives T3 raw digests from the manifest.
        raw_source_digests: BTreeMap::new(),
    };
    // Reuse the very same bytes for the notice checks and member digests.
    // Only sidecars at the directory root have a special meaning.
    let sidecar = |name: &str| {
        bundle
            .members
            .iter()
            .find(|m| directory && m.name == name)
            .map(|m| m.bytes.as_slice())
    };
    let notice: Option<NoticeBundle> = sidecar("attribution.json").map(decode).transpose()?;
    let receipt = verify_export(
        &manifest,
        &bundle,
        notice.as_ref(),
        sidecar("NOTICE.txt"),
        &[],
    )?;
    encode(&receipt)
}

/// `fforest-ingest notice` leaf (`data notice`).
pub fn notice_leaf_cmd(
    argv: &[String],
    staging: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &[])?;
    let Some(corpus_p) = flags.get("--corpus") else {
        return Err(ref_at(REF_110, "ingest.notice.missing_corpus"));
    };
    let Some(out_p) = flags.get("--out") else {
        return Err(ref_at(REF_110, "ingest.notice.missing_out"));
    };
    let raw = fs::read(corpus_p).map_err(|_| ref_at(REF_218, "ingest.notice.read_corpus"))?;
    let manifest: ValidationCorpusManifest = decode(&raw)?;
    let mut terms = TermsIndex::new();
    for src in &manifest.sources {
        let change_note_required = matches!(
            src.licence,
            fforest_core::data_contract::LicenceTier::T2OpenAttribution {
                change_note_required: true,
                ..
            }
        );
        terms.insert(
            src.source_id.clone(),
            TermsEntry {
                licence_url: src.terms_url.clone(),
                terms_sha256: Some(src.terms_sha256),
                change_note_required,
            },
        );
    }
    let out_dir = Path::new(out_p);
    let _digest = notice_leaf(&manifest, &terms, out_dir)?;
    let attr_bytes = fs::read(out_dir.join("attribution.json"))
        .map_err(|_| ref_at(REF_553, "ingest.notice.read_written"))?;
    Ok(vec![stage_p8_bytes(staging, "FMT-NOTICE-1", &attr_bytes)?])
}

/// `fforest-ingest quarantine` leaf (`data quarantine`, NO cap flags per B3D-WP-03-16).
pub fn quarantine_leaf(
    argv: &[String],
    staging: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    quarantine_leaf_with(argv, staging, effective_user_is_mirror())
}

pub fn quarantine_leaf_with(
    argv: &[String],
    staging: &Path,
    caller_is_mirror: bool,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &["--dry-run"])?;
    for forbidden in ["--max-bytes", "--max-rows"] {
        if flags.contains_key(forbidden) {
            return Err(ref_at(REF_110, "ingest.quarantine.cap_flags_forbidden"));
        }
    }
    let Some(file_p) = flags.get("--file") else {
        return Err(ref_at(REF_110, "ingest.quarantine.missing_file"));
    };
    let Some(dialect_id) = flags.get("--dialect") else {
        return Err(ref_at(REF_110, "ingest.quarantine.missing_dialect"));
    };
    let Some(source_id) = flags.get("--source") else {
        return Err(ref_at(REF_110, "ingest.quarantine.missing_source"));
    };
    let input = Path::new(file_p);
    if path_touches_custody(input) && !caller_is_mirror {
        return Err(ref330("data quarantine"));
    }
    check_input_closure_not_revoked(staging, &[source_id], &[])?;
    let dialect_path = flags
        .get("--dialects-file")
        .map(PathBuf::from)
        .unwrap_or_else(|| staging.join("registries").join("dialects.toml"));
    let reg = dialects::load(&dialect_path)?;
    let Some(drow) = reg.get(dialect_id) else {
        return Err(ref_at(
            fforest_core::refusal::REF_260,
            "ingest.quarantine.missing_dialect_row",
        ));
    };
    let region = ImportQuarantineRegion::from_dialect(drow);
    let cas = IngestCasStore::new(staging.join("cas"));
    let readers = CellReaderRegistry::default();
    let dry_run = flags.contains_key("--dry-run");
    let ctx = QuarantineContext {
        dialects: &reg,
        vendor: &drow.vendor,
        version: &drow.version,
        notices: Vec::new(),
        dictionary: None,
        cas: &cas,
        readers: &readers,
        dry_run,
        stderr_digest: None,
    };
    let (report, _rows) = quarantine::run(&region, input, source_id, &ctx)?;
    if dry_run {
        return Ok(Vec::new());
    }
    let rep_bytes = encode(&report)?;
    Ok(vec![stage_p8_bytes(staging, "FMT-DATASRC-1", &rep_bytes)?])
}

/// `fforest-ingest corpus-build` leaf (`data corpus build`, synchronous at M0, NO landbase compile).
pub fn corpus_build_leaf(
    argv: &[String],
    staging: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &["--dry-run"])?;
    let Some(tier_s) = flags.get("--tier") else {
        return Err(ref_at(REF_110, "ingest.corpus_build.missing_tier"));
    };
    let Some(out_p) = flags.get("--out") else {
        return Err(ref_at(REF_110, "ingest.corpus_build.missing_out"));
    };
    let tier = match tier_s.as_str() {
        "mvc0" => MvcTier::Mvc0Wedge,
        "mvc1" => MvcTier::Mvc1DualRegion,
        "mvc2" => MvcTier::Mvc2PrivateMetrology,
        _ => return Err(ref_at(REF_110, "ingest.corpus_build.invalid_tier")),
    };
    // B3D-WP-04-45 / -92: list promoted FMT-LB-1 root digests ONLY; never compile or decode FMT-LB-1.
    let compiled_landbase_digests = list_promoted_landbase_roots(staging)?;
    let manifest = ValidationCorpusManifest {
        corpus_id: corpus_id_for(tier, &[]),
        tier,
        synthetic: false,
        sources: Vec::new(),
        licences: LicenceSet::empty(),
        notice_bundle_sha256: None,
        compiled_landbase_digests,
        analog_mill_universe: None,
        terrain_thresholds: None,
        pair_corpora: Vec::new(),
    };
    manifest.validate()?;
    let bytes = encode(&manifest)?;
    if flags.contains_key("--dry-run") {
        return Ok(Vec::new());
    }
    let out_path = Path::new(out_p);
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|_| ref_at(REF_553, "ingest.corpus_build.create_out_dir"))?;
    }
    fs::write(out_path, &bytes).map_err(|_| ref_at(REF_553, "ingest.corpus_build.write_out"))?;
    Ok(vec![stage_p8_bytes(staging, "FMT-CORPUS-1", &bytes)?])
}

/// `fforest-ingest corpus-audit` leaf (`data corpus audit`).
pub fn corpus_audit_leaf(
    argv: &[String],
    staging: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &["--check-evalid", "--check-gaps", "--require-real"])?;
    let Some(manifest_p) = flags.get("--manifest") else {
        return Err(ref_at(REF_110, "ingest.corpus_audit.missing_manifest"));
    };
    let raw = fs::read(manifest_p).map_err(|_| ref_at(REF_218, "ingest.corpus_audit.read"))?;
    let audit_flags = CorpusAuditFlags {
        check_evalid: flags.contains_key("--check-evalid"),
        check_gaps: flags.contains_key("--check-gaps"),
        require_real: flags.contains_key("--require-real"),
        verify_promoted_roots: false,
    };
    let _report = audit_corpus_bytes(&raw, None, audit_flags, &[])?;
    let manifest: ValidationCorpusManifest = decode(&raw)?;
    check_manifest_not_revoked(staging, &manifest)?;
    if audit_flags.check_evalid {
        check_manifest_fiadb_pins(&manifest)?;
    }
    Ok(vec![stage_p8_bytes(staging, "FMT-CORPUS-1", &raw)?])
}

/// Compute `Snapshot.published` bounds per B3D-WP-13-03.
///
/// - `lo`: `max(period_close, last_negative_attempt_lo)` (stated date never changes bounds).
/// - `hi`: `first_capture_hi` (`Mirror` evidence with optional receipt digest).
pub fn snapshot_published_bounds(
    period_close: ForestTime,
    last_negative_attempt: Option<(ForestTime, Digest32)>,
    first_capture_hi: ForestTime,
    capture_receipt: Option<Digest32>,
) -> Result<TimeBounds, Refusal> {
    let (lo, receipt) = match last_negative_attempt {
        Some((neg_lo, neg_rcpt)) if neg_lo > period_close => (neg_lo, Some(neg_rcpt)),
        _ => (period_close, capture_receipt),
    };
    TimeBounds::new(
        lo,
        first_capture_hi,
        TimeEvidence {
            source: TimeSource::Mirror,
            receipt,
        },
    )
    .map_err(|_| ref_at(REF_218, "ingest.snapshot.inverted_published_bounds"))
}

/// Stage an unwitnessed `FMT-SNAP-1` [`Snapshot`] under `<staging>/staging/FMT-SNAP-1/<root>/`,
/// enforcing B3D-WP-03-48 (`330`), deduplication, and `270` restatement preservation of First.
#[allow(clippy::too_many_arguments)]
pub fn stage_snapshot_bytes(
    staging: &Path,
    caller_is_mirror: bool,
    stream_id: &str,
    source_key: &str,
    release: &str,
    body_bytes: &[u8],
    terms_sha256: Sha256,
    published: TimeBounds,
    fetched: ForestTime,
    operator_person: &str,
) -> Result<(fforest_core::ids::SnapshotId, Digest32, bool), Refusal> {
    stage_snapshot_vintage(
        staging,
        caller_is_mirror,
        stream_id,
        source_key,
        release,
        release,
        body_bytes,
        terms_sha256,
        published,
        fetched,
        operator_person,
    )
}

/// A reviewed publication can have a vintage distinct from its release label.
#[allow(clippy::too_many_arguments)]
pub(crate) fn stage_snapshot_vintage(
    staging: &Path,
    caller_is_mirror: bool,
    stream_id: &str,
    source_key: &str,
    release: &str,
    vintage: &str,
    body_bytes: &[u8],
    terms_sha256: Sha256,
    published: TimeBounds,
    fetched: ForestTime,
    operator_person: &str,
) -> Result<(fforest_core::ids::SnapshotId, Digest32, bool), Refusal> {
    if !caller_is_mirror {
        return Err(ref330("data resolver snapshot"));
    }
    let body_sha = sha256(body_bytes);
    let src_id =
        SourceId::new(source_key).map_err(|_| ref_at(REF_258, "ingest.snapshot.source_id"))?;
    let snap = Snapshot::new(
        src_id.clone(),
        VintageRef {
            source: src_id,
            tag: vintage.to_owned(),
        },
        ReleaseId::new(release).map_err(|_| ref_at(REF_258, "ingest.snapshot.release"))?,
        published,
        body_sha,
        fetched,
        terms_sha256,
        Principal::Human {
            person: PersonId::new(operator_person)
                .map_err(|_| ref_at(REF_218, "ingest.snapshot.person"))?,
            role: RoleId::new("fforest-mirror").expect("valid role"),
        },
    )
    .map_err(|_| ref_at(REF_218, "ingest.snapshot.invalid"))?;

    let snap_id = snap.id();
    let p8 = snap.p8_bytes();
    let idx_dir = staging.join("mirror").join("snapshots");
    let first_marker = idx_dir.join(format!("{stream_id}__{release}.first.json"));
    if first_marker.is_file() {
        let prev_bytes =
            fs::read(&first_marker).map_err(|_| ref_at(REF_218, "ingest.snapshot.read_first"))?;
        let prev: Snapshot = decode(&prev_bytes)?;
        if prev.source() != snap.source()
            || prev.release() != snap.release()
            || prev.vintage() != snap.vintage()
            || prev.terms_sha256() != terms_sha256
            || prev.witness().is_some()
        {
            return Err(ref_at(REF_218, "ingest.snapshot.first_binding_changed"));
        }
        if prev.sha256() == body_sha {
            let cas_root = IngestCasStore::compute_root(&prev_bytes)?;
            return Ok((prev.id(), cas_root, true));
        }
        // Changed hash for the same (stream, release): preserve First untouched, record restatement, refuse 270.
        let restate_path = idx_dir.join(format!("{stream_id}__{release}.restated.{body_sha}.json"));
        fs::write(&restate_path, &p8)
            .map_err(|_| ref_at(REF_553, "ingest.snapshot.write_restated"))?;
        return Err(ref_at(REF_270, "ingest.snapshot.vintage_restated"));
    }

    fs::create_dir_all(&idx_dir).map_err(|_| ref_at(REF_553, "ingest.snapshot.mkdir"))?;
    let (_, cas_root) = stage_p8_bytes(staging, "FMT-SNAP-1", &p8)?;
    fs::write(&first_marker, &p8).map_err(|_| ref_at(REF_553, "ingest.snapshot.write_first"))?;
    Ok((snap_id, cas_root, false))
}

/// `fforest-ingest resolver-snapshot` leaf (`data resolver snapshot`, mirror-role only `330`).
pub fn resolver_snapshot_leaf(
    argv: &[String],
    staging: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    resolver_snapshot_leaf_with(argv, staging, effective_user_is_mirror())
}

pub fn resolver_snapshot_leaf_with(
    argv: &[String],
    staging: &Path,
    caller_is_mirror: bool,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    if !caller_is_mirror {
        return Err(ref330("data resolver snapshot"));
    }
    let flags = parse_kv(argv, &[])?;
    let Some(stream_id) = flags.get("--stream") else {
        return Err(ref_at(REF_110, "ingest.snapshot.missing_stream"));
    };
    let Some(release) = flags.get("--release") else {
        return Err(ref_at(REF_110, "ingest.snapshot.missing_release"));
    };
    let res_path = staging.join("registries").join("resolvers.toml");
    let src_path = staging.join("registries").join("sources.toml");
    let res_bytes =
        fs::read(&res_path).map_err(|_| ref_at(REF_258, "ingest.snapshot.missing_resolvers"))?;
    let src_bytes =
        fs::read(&src_path).map_err(|_| ref_at(REF_258, "ingest.snapshot.missing_sources"))?;
    let sources = {
        let doc = fforest_core::registry::parse("registries/sources.toml", &src_bytes)
            .map_err(|_| ref_at(REF_527, "sources.toml.subset"))?;
        if doc.root.entries.is_empty() {
            Vec::new()
        } else {
            decode_sources_toml(&src_bytes)?
        }
    };
    let known: BTreeSet<String> = sources.iter().map(|s| s.key.clone()).collect();
    let resolvers = decode_resolvers_toml("registries/resolvers.toml", &res_bytes, Some(&known))?;
    let Some(row) = resolvers.iter().find(|r| r.stream_id == *stream_id) else {
        return Err(ref_at(REF_258, "ingest.snapshot.unpinned_stream"));
    };
    let Some(body_path) = flags.get("--body-file") else {
        // Without a live HTTP fetch (BD-098) or staged body fixture, fail closed retryable 268.
        return Err(ref_at(REF_268, "ingest.snapshot.endpoint_unavailable"));
    };
    let body =
        fs::read(body_path).map_err(|_| ref_at(REF_268, "ingest.snapshot.body_unavailable"))?;
    let terms_sha = flags
        .get("--terms-sha256")
        .and_then(|s| Sha256::from_hex_full(s).ok())
        .unwrap_or_else(|| sha256(row.source_key.as_bytes()));
    let now = host_now().lo;
    let published = snapshot_published_bounds(now, None, now, None)?;
    let (_id, root, _dedup) = stage_snapshot_bytes(
        staging,
        caller_is_mirror,
        stream_id,
        &row.source_key,
        release,
        &body,
        terms_sha,
        published,
        now,
        "mirror-operator",
    )?;
    Ok(vec![("FMT-SNAP-1".to_owned(), root)])
}

/// M0 `fforest-ingest landbase compile` leaf (`BD-130`, `B3D-WP-04-07`, `-45`, `-50`, `-107`).
///
/// Runs under any OS account and writes ONLY under `<staging>/staging/FMT-LB-1/<root_hex>/`
/// (never `mirror/` or `exchange/`). Returns `[("FMT-LB-1", root)]` on success; on any refusal
/// nothing is staged and `bin_dispatch` emits the canonical `IngestLeafResult` and Spine exit.
pub fn landbase_compile_leaf(
    argv: &[String],
    staging: &Path,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &[])?;
    let recipe_dir = flags
        .get("--recipe")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("oracles/landbase"));
    let runner = ProcessRecipeRunner { recipe_dir };
    let probe = LiveOracleToolProbe;
    landbase_compile_with(argv, staging, &probe, &runner)
}

struct Recompile {
    base: LandbaseId,
    producer: fforest_landbase::Producer,
    ops: Vec<u8>,
    digest: Digest32,
    touched_tiles: BTreeSet<fforest_core::ids::TileId>,
}

// Validate the selected mode before looking up sources or invoking a tool.
// A producer hint may disqualify a request but cannot establish base identity.
fn recompile_request(
    flags: &BTreeMap<String, String>,
    staging: &Path,
    requested: ProducerFlag,
) -> Result<Option<Recompile>, Refusal> {
    let offline = flags.contains_key("--csv-dir");
    if offline
        && [
            "--base",
            "--ops",
            "--terrain-subgrid",
            "--recipe",
            "--work-dir",
        ]
        .iter()
        .any(|key| flags.contains_key(*key))
    {
        return Err(ref_at(REF_110, "ingest.landbase.csv_with_recipe_options"));
    }
    let version = flags.contains_key("--oracle-version");
    let sha = flags.contains_key("--oracle-sha256");
    if (version || sha) && (!offline || flags.contains_key("--tools")) {
        return Err(ref_at(REF_110, "ingest.landbase.conflicting_tool_pin"));
    }
    if offline && !flags.contains_key("--tools") {
        if !version {
            return Err(ref_at(REF_110, "ingest.landbase.missing_oracle_version"));
        }
        if !sha {
            return Err(ref_at(REF_110, "ingest.landbase.missing_oracle_sha256"));
        }
    }
    if let Some(hint) = flags.get("--base-producer")
        && (!flags.contains_key("--base") || ProducerFlag::parse(hint)? != requested)
    {
        return Err(ref_at(REF_110, "ingest.landbase.conflicting_base_producer"));
    }
    let (base_hex, ops_path) = match (flags.get("--base"), flags.get("--ops")) {
        (None, None) => return Ok(None),
        (Some(id), Some(path)) => (id, path),
        (Some(_), None) => return Err(ref_at(REF_110, "ingest.landbase.base_requires_ops")),
        (None, Some(_)) => return Err(ref_at(REF_110, "ingest.landbase.ops_requires_base")),
    };
    let base = LandbaseId(
        Digest32::from_hex_full(base_hex)
            .map_err(|_| ref_at(REF_110, "ingest.landbase.invalid_base_id"))?,
    );
    // An incomplete or corrupt promoted directory cannot be rescued by a staged copy.
    let promoted = staging.join("exchange/FMT-LB-1").join(base_hex);
    let missing = || ref_at(REF_267, "ingest.landbase.missing_base");
    let dir = match promoted.symlink_metadata() {
        Ok(_) => promoted,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            staging_dir("FMT-LB-1", &base.0, staging)?
        }
        Err(_) => return Err(missing()),
    };
    let bytes = fs::read(dir.join("artifact.lb1")).map_err(|_| missing())?;
    let loaded_base = fforest_landbase::load(&bytes, &base)?;
    let producer = loaded_base.manifest().producer.clone();
    check_producer_matches_base(requested, Some(&producer))?;
    let ops = fs::read(ops_path).map_err(|_| ref_at(REF_267, "ingest.landbase.missing_ops"))?;
    let text =
        std::str::from_utf8(&ops).map_err(|_| ref_at(REF_527, "ingest.landbase.ops_utf8"))?;
    let body = fforest_landbase::parse_lbamend_toml(text)?;
    if body.base != base {
        return Err(fforest_landbase::refuse_135(&base));
    }
    if !body
        .ops
        .iter()
        .any(fforest_landbase::AmendOp::needs_recompiled_tiles)
    {
        return Err(ref_at(
            REF_110,
            "ingest.landbase.no_replacement_tiles_requested",
        ));
    }
    let touched_tiles = touched_tiles_for_amendment(&loaded_base, &body.ops);
    Ok(Some(Recompile {
        base,
        producer,
        ops,
        digest: body.ops_digest(),
        touched_tiles,
    }))
}

/// Testable entry point for `landbase compile` with injectable tool probe and recipe runner
/// (zero mocks of conversion, encoding, `load`, or atomic staging).
pub fn landbase_compile_with(
    argv: &[String],
    staging: &Path,
    probe: &dyn OracleToolProbe,
    runner: &dyn OracleRecipeRunner,
) -> Result<Vec<(String, Digest32)>, Refusal> {
    let flags = parse_kv(argv, &[])?;
    for key in flags.keys() {
        if !matches!(
            key.as_str(),
            "--sources"
                | "--producer"
                | "--terrain-subgrid"
                | "--base"
                | "--ops"
                | "--base-producer"
                | "--corpus-manifest"
                | "--source-dir"
                | "--crs-toml"
                | "--csv-dir"
                | "--recipe"
                | "--tools"
                | "--oracle-version"
                | "--oracle-sha256"
                | "--platform"
                | "--captured-by"
                | "--work-dir"
        ) {
            return Err(ref_at(REF_110, "ingest.landbase.unknown_flag"));
        }
    }

    let Some(producer_raw) = flags.get("--producer") else {
        return Err(ref_at(REF_110, "ingest.landbase.missing_producer"));
    };
    let producer_flag = ProducerFlag::parse(producer_raw)?;

    if producer_flag == ProducerFlag::FforestGeo {
        check_geo_cli_flags(&flags)?;
    }
    let base_ops = recompile_request(&flags, staging, producer_flag)?;

    let Some(sources_arg) = flags.get("--sources") else {
        return Err(ref_at(REF_110, "ingest.landbase.missing_sources"));
    };
    let subgrid: Vec<String> = match flags.get("--terrain-subgrid") {
        None => Vec::new(),
        Some(raw) => {
            let mut out = Vec::new();
            for tok in raw.split(',') {
                if !matches!(tok, "smz" | "cable") {
                    return Err(ref_at(REF_110, "ingest.landbase.invalid_terrain_subgrid"));
                }
                if !out.iter().any(|x| x == tok) {
                    out.push(tok.to_owned());
                }
            }
            out
        }
    };

    let sources_path = PathBuf::from(sources_arg);
    let lbsrc_bytes =
        fs::read(&sources_path).map_err(|_| ref_at(REF_267, "ingest.landbase.missing_sources"))?;
    let lbsrc = parse_lbsrc_toml(&lbsrc_bytes)?;

    // Resolve the promoted FMT-CORPUS-1 manifest named by `lbsrc.corpus`.
    let corpus_hex = lbsrc.corpus.to_string();
    let corpus_path = if let Some(explicit) = flags.get("--corpus-manifest") {
        PathBuf::from(explicit)
    } else {
        let exch = staging
            .join("exchange")
            .join("FMT-CORPUS-1")
            .join(&corpus_hex)
            .join("manifest.json");
        if exch.exists() {
            exch
        } else {
            return Err(ref_at(REF_258, "ingest.landbase.corpus_not_promoted"));
        }
    };
    let corpus_bytes =
        fs::read(&corpus_path).map_err(|_| ref_at(REF_258, "ingest.landbase.missing_corpus"))?;
    let corpus_root = fforest_core::cas::root(&corpus_bytes)
        .map_err(|_| ref_at(REF_218, "ingest.landbase.bad_corpus_cas"))?;
    let corpus: ValidationCorpusManifest =
        decode(&corpus_bytes).map_err(|_| ref_at(REF_218, "ingest.landbase.bad_corpus"))?;
    check_manifest_not_revoked(staging, &corpus)?;

    if producer_flag == ProducerFlag::FforestGeo {
        let crs_registry = if let Some(crs_path) = flags.get("--crs-toml") {
            let bytes = fs::read(crs_path)
                .map_err(|_| ref_at(REF_267, "ingest.landbase.missing_crs_toml"))?;
            fforest_geo::crs::Registry::parse_toml(crs_path, &bytes)?
        } else {
            fforest_geo::crs::Registry::load_initial()?
        };
        let source_dir = flags
            .get("--source-dir")
            .map(PathBuf::from)
            .or_else(|| sources_path.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        let mut geo_inputs = load_geo_inputs_from_dir(&source_dir, &lbsrc)?;
        let only_tiles = base_ops.as_ref().map(|r| r.touched_tiles.clone());
        let opts = GeoCompileOptions {
            crs_registry,
            only_tiles,
            ..GeoCompileOptions::default()
        };
        let stage6_to_9 =
            load_geo_stage6_to_9_inputs_from_dir(&source_dir, &lbsrc, &subgrid, &opts)?;
        for (sid, cas_root) in stage6_to_9.extra_cas_roots {
            geo_inputs.source_cas_roots.entry(sid).or_insert(cas_root);
        }
        let compiled = if stage6_to_9.has_stage6_to_9 {
            compile_geo_full(
                &lbsrc,
                &corpus,
                &corpus_root,
                &geo_inputs,
                &stage6_to_9.inputs,
                &opts,
            )?
        } else {
            compile_geo_coverage_seal(&lbsrc, &corpus, &corpus_root, &geo_inputs, &opts)?
        };
        let _staged = stage_geo_artifact(staging, &compiled, StageFault::None)?;
        return Ok(vec![("FMT-LB-1".to_owned(), compiled.sealed.id.0)]);
    }

    let platform = flags
        .get("--platform")
        .cloned()
        .unwrap_or_else(|| format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS));
    let person_str = flags
        .get("--captured-by")
        .map(String::as_str)
        .unwrap_or("oracle-runner");
    let captured_by = Principal::Human {
        person: PersonId::new(person_str)
            .map_err(|_| ref_at(REF_218, "ingest.landbase.invalid_captured_by"))?,
        role: RoleId::new("data-operator").expect("valid role"),
    };
    let command = format!("fforest-ingest landbase compile {}", argv.join(" "));
    let captured_at = host_now().lo;
    let crs_registry_digest = Digest32::derive("FMT-CRS-1/default-m0", b"m0-design-subset");

    if let Some(csv_dir_raw) = flags.get("--csv-dir") {
        let (gdal_version, gdal_sha256) = if let Some(tools_raw) = flags.get("--tools") {
            let tb =
                fs::read(tools_raw).map_err(|_| ref_at(REF_267, "ingest.landbase.missing_tools"))?;
            let pins = parse_tools_toml(&tb)?;
            verify_oracle_tool_pins(&pins, probe)?;
            (pins.gdal.version, pins.gdal.sha256)
        } else {
            let ver = flags
                .get("--oracle-version")
                .cloned()
                .ok_or_else(|| ref_at(REF_110, "ingest.landbase.missing_oracle_version"))?;
            let sha_raw = flags
                .get("--oracle-sha256")
                .ok_or_else(|| ref_at(REF_110, "ingest.landbase.missing_oracle_sha256"))?;
            let sha = Sha256::from_hex_full(sha_raw)
                .map_err(|_| ref_at(REF_218, "ingest.landbase.invalid_oracle_sha256"))?;
            (ver, sha)
        };
        let bundle = OracleCsvBundle::load_from_dir(Path::new(csv_dir_raw))?;
        let ctx = OracleConvertContext {
            lbsrc_bytes,
            gdal_version,
            gdal_sha256,
            recipe_digest: Digest32::derive("FMT-ORACLE-1/offline-csv", b"pre-captured"),
            capture_input_digest: bundle.intermediates_digest(),
            source_cas_roots: BTreeMap::new(),
            registered_crs: None,
            platform,
            command,
            captured_by,
            reviewed_by: None,
            captured_at,
            licence: corpus.licences.clone(),
            crs_registry_digest,
        };
        let converted = convert_oracle_csvs(&lbsrc, &corpus, &corpus_root, &bundle, &ctx)?;
        let _staged = stage_oracle_artifact(staging, &converted, StageFault::None)?;
        return Ok(vec![("FMT-LB-1".to_owned(), converted.sealed.id.0)]);
    }

    // Standard recipe mode: load tools.toml & recipe.toml, verify pins BEFORE subprocess.
    let recipe_dir = flags
        .get("--recipe")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("oracles/landbase"));
    let tools_path = flags
        .get("--tools")
        .map(PathBuf::from)
        .unwrap_or_else(|| recipe_dir.join("tools.toml"));
    let tools_bytes =
        fs::read(&tools_path).map_err(|_| ref_at(REF_267, "ingest.landbase.missing_tools"))?;
    let pins = parse_tools_toml(&tools_bytes)?;
    if let Some(request) = &base_ops
        && !matches!(&request.producer, fforest_landbase::Producer::ExternalOracle { tool, version }
            if tool == crate::compile::oracle::ORACLE_TOOL_GDAL && version == &pins.gdal.version)
    {
        return Err(ref_at(REF_119, "ingest.landbase.base_tool_version_mismatch"));
    }

    let recipe_toml_bytes = fs::read(recipe_dir.join("recipe.toml"))
        .map_err(|_| ref_at(REF_267, "ingest.landbase.missing_recipe_toml"))?;
    let recipe = parse_recipe_toml(&recipe_toml_bytes)?;
    let recipe_sh_bytes = fs::read(recipe_dir.join("recipe.sh")).unwrap_or_default();
    let recipe_digest = RecipeConfig::digest(&recipe_toml_bytes, &recipe_sh_bytes);

    let work_parent = flags.get("--work-dir").map(PathBuf::from);
    let work_out_dir = fresh_oracle_dir(
        work_parent.as_deref().unwrap_or(&staging.join("staging")),
        "work-oracle",
    )?;

    // Keep plain compiles byte-identical. A change to the base or operations
    // must survive sealing even when two requests produce identical CSVs.
    let source_digest = Digest32::derive("FMT-ORACLE-1/capture-input", &lbsrc_bytes);
    let capture_input_digest = if let Some(request) = &base_ops {
        let mut input = [0_u8; 64];
        input[..32].copy_from_slice(&source_digest.0);
        input[32..].copy_from_slice(&request.digest.0);
        Digest32::derive("FMT-ORACLE-1/recompile-input", &input)
    } else {
        source_digest
    };
    let ctx = OracleConvertContext {
        lbsrc_bytes,
        gdal_version: pins.gdal.version.clone(),
        gdal_sha256: pins.gdal.sha256,
        recipe_digest,
        capture_input_digest,
        source_cas_roots: BTreeMap::new(),
        registered_crs: None,
        platform,
        command,
        captured_by,
        reviewed_by: None,
        captured_at,
        licence: corpus.licences.clone(),
        crs_registry_digest,
    };
    let run = || {
        // Hand the child a private snapshot of the bytes we just parsed.
        let snapshot = work_out_dir.join("request-ops.toml");
        let base_ops_ref = if let Some(request) = &base_ops {
            fs::write(&snapshot, &request.ops)
                .map_err(|_| ref_at(REF_553, "ingest.landbase.write_ops_failed"))?;
            Some((&request.base, snapshot.as_path()))
        } else {
            None
        };
        run_oracle_pipeline(
            &pins,
            probe,
            &recipe,
            runner,
            &sources_path,
            sources_arg,
            &lbsrc,
            &corpus,
            &corpus_root,
            &work_out_dir,
            staging,
            &subgrid,
            base_ops_ref,
            &ctx,
        )
        .map_err(|failure| failure.refusal)
    };
    let res = run();
    if work_parent.is_none() {
        let _ = fs::remove_dir_all(&work_out_dir);
    }
    let (converted, _staged_path) = res?;
    Ok(vec![("FMT-LB-1".to_owned(), converted.sealed.id.0)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bin_dispatch::main_with;
    use fforest_core::data_contract::IngestLeafResult;

    #[test]
    fn ingest_bin_registers_ten_and_emits_one_line() {
        let leaves = registered_leaves();
        assert_eq!(leaves.len(), 10);
        for name in [
            "corpus-audit",
            "corpus-build",
            "landbase compile",
            "license-check",
            "mirror",
            "notice",
            "quarantine",
            "resolver-snapshot",
            "scan",
            "verify",
        ] {
            assert!(leaves.contains_key(name), "missing leaf {name}");
            let mut out = Vec::new();
            let argv: Vec<String> = name.split(' ').map(str::to_owned).collect();
            let _exit = main_with(&argv, &leaves, &mut out);
            assert_eq!(out.iter().filter(|&&b| b == b'\n').count(), 1, "leaf {name}");
            let parsed: IngestLeafResult = decode(&out[..out.len() - 1]).unwrap();
            assert_eq!(parsed.leaf, name);
            assert_eq!(encode(&parsed).unwrap(), &out[..out.len() - 1]);
        }
    }

    #[test]
    fn mirror_helpers_redirect_rate_redaction() {
        check_redirect_host("cdn.example.gov", &["cdn.example.gov".into()]).unwrap();
        assert_eq!(
            check_redirect_host("evil.example", &["cdn.example.gov".into()])
                .unwrap_err()
                .code(),
            REF_268
        );
        assert_eq!(effective_rate_limit("ldaf", None), 1);
        assert_eq!(effective_rate_limit("sec-edgar", Some(50)), 10);
        let red = redact_argv(&[
            "curl".into(),
            "--api-key".into(),
            "supersecret".into(),
            "--token=abc123".into(),
            "https://example.gov".into(),
        ]);
        assert_eq!(
            red,
            vec![
                "curl",
                "--api-key",
                "<redacted>",
                "--token=<redacted>",
                "https://example.gov"
            ]
        );
    }

    #[test]
    fn snapshot_dedup_restatement_and_bounds() {
        let root = std::env::temp_dir().join(format!("fforest-snap-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let close = ForestTime::from_micros(1_000_000);
        let neg = ForestTime::from_micros(2_000_000);
        let cap = ForestTime::from_micros(3_000_000);
        let neg_rcpt = Digest32([0x99; 32]);
        let bounds = snapshot_published_bounds(close, Some((neg, neg_rcpt)), cap, None).unwrap();
        assert_eq!(bounds.lo, neg);
        assert_eq!(bounds.hi, cap);
        assert_eq!(bounds.evidence.source, TimeSource::Mirror);
        assert_eq!(bounds.evidence.receipt, Some(neg_rcpt));

        // Agent (non-mirror) refuses 330 with zero bytes written.
        let e330 = stage_snapshot_bytes(
            &root,
            false,
            "tx.ttpt.pine_saw",
            "tx.tfs.ttpt",
            "2026-01",
            b"v1",
            Sha256([0x11; 32]),
            bounds,
            cap,
            "op",
        )
        .unwrap_err();
        assert_eq!(e330.code(), REF_330);
        assert!(!root.join("staging").exists());

        // First capture stages unwitnessed Snapshot.
        let (id1, r1, d1) = stage_snapshot_bytes(
            &root,
            true,
            "tx.ttpt.pine_saw",
            "tx.tfs.ttpt",
            "2026-01",
            b"v1",
            Sha256([0x11; 32]),
            bounds,
            cap,
            "op",
        )
        .unwrap();
        assert!(!d1);

        // Repeat with same bytes deduplicates.
        let (id2, r2, d2) = stage_snapshot_bytes(
            &root,
            true,
            "tx.ttpt.pine_saw",
            "tx.tfs.ttpt",
            "2026-01",
            b"v1",
            Sha256([0x11; 32]),
            bounds,
            cap,
            "op",
        )
        .unwrap();
        assert!(d2);
        assert_eq!(id1, id2);
        assert_eq!(r1, r2);

        // Changed bytes for same release refuses 270 and keeps First unchanged.
        let e270 = stage_snapshot_bytes(
            &root,
            true,
            "tx.ttpt.pine_saw",
            "tx.tfs.ttpt",
            "2026-01",
            b"v2-restated",
            Sha256([0x11; 32]),
            bounds,
            cap,
            "op",
        )
        .unwrap_err();
        assert_eq!(e270.code(), REF_270);
        let first_raw = fs::read(root.join("mirror/snapshots/tx.ttpt.pine_saw__2026-01.first.json")).unwrap();
        let first: Snapshot = decode(&first_raw).unwrap();
        assert_eq!(first.sha256(), sha256(b"v1"));
        assert!(first.witness().is_none());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn leaves_enforce_kill_data_03_tombstone_275_and_evalid_pin_258() {
        use crate::revoke::TombstoneJournal;
        use fforest_core::authz::Label;
        use fforest_core::data_contract::{DataSourceRecord, LicenceTier, TombstoneCause, TombstoneTarget};
        use fforest_core::refusal::REF_275;

        let root = std::env::temp_dir().join(format!("fforest-leaf-wire-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let t = ForestTime::from_micros(1_700_000_000_000_000);
        let bounds = TimeBounds::new(
            t,
            t,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap();

        // Corpus referencing a FIADB source with placeholder "latest" fails --check-evalid (258).
        let latest_manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-12-07".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: true,
            sources: vec![DataSourceRecord {
                source_id: "fia.fiadb.tx".into(),
                canonical_url: "https://example.gov/fiadb".into(),
                retrieved: bounds,
                content_sha256: sha256(b"tx"),
                terms_url: "https://example.gov/terms".into(),
                terms_sha256: sha256(b"terms"),
                vintage_tag: "latest".into(),
                products: vec![],
                coverage_mask_ref: None,
                licence: LicenceTier::T1PublicDomain,
                confidentiality: Label::public(),
                mvc_tier: MvcTier::Mvc0Wedge,
                dialect_id: "fia.fiadb.tree.v2023nsvb".into(),
            }],
            licences: LicenceSet::empty(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: vec![],
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: vec![],
        };
        let latest_path = root.join("latest.json");
        fs::write(&latest_path, encode(&latest_manifest).unwrap()).unwrap();
        let e258 = corpus_audit_leaf(
            &[
                "--manifest".into(),
                latest_path.to_string_lossy().into_owned(),
                "--check-evalid".into(),
            ],
            &root,
        )
        .unwrap_err();
        assert_eq!(e258.code(), REF_258);

        // Tombstoning fia.fiadb.tx causes corpus-audit, license-check, and quarantine to refuse 275.
        let mut journal = TombstoneJournal::load(&root).unwrap();
        journal
            .append_idempotent(
                &root,
                TombstoneTarget::Source("fia.fiadb.tx".into()),
                TombstoneCause::ExcludedTerms,
                sha256(b"counsel-terms-record"),
                Some(4201),
                4201,
                t,
            )
            .unwrap();

        let e275_audit = corpus_audit_leaf(
            &["--manifest".into(), latest_path.to_string_lossy().into_owned()],
            &root,
        )
        .unwrap_err();
        assert_eq!(e275_audit.code(), REF_275);
        assert_eq!(e275_audit.exit().0, 7);

        let export_file = root.join("export.txt");
        fs::write(&export_file, b"facts").unwrap();
        let e275_lic = license_check_leaf(
            &[
                "--corpus".into(),
                latest_path.to_string_lossy().into_owned(),
                "--export-path".into(),
                export_file.to_string_lossy().into_owned(),
            ],
            &root,
        )
        .unwrap_err();
        assert_eq!(e275_lic.code(), REF_275);

        let e275_quar = quarantine_leaf_with(
            &[
                "--file".into(),
                export_file.to_string_lossy().into_owned(),
                "--dialect".into(),
                "fia.fiadb.tree.v2023nsvb".into(),
                "--source".into(),
                "fia.fiadb.tx".into(),
            ],
            &root,
            false,
        )
        .unwrap_err();
        assert_eq!(e275_quar.code(), REF_275);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn license_check_requires_complete_request_groups_before_io() {
        for flags in [
            "--oralic-builds absent --corpus c --export-path e",
            "--oralic-decisions absent --corpus c --export-path e",
            "--oralic-sbom absent --corpus c",
            "--oralic-sbom absent --export-path e",
            "--oralic-sbom absent --oralic-decisions a,,b",
            "--oralic-sbom absent --oralic-build wrong",
            "--oralic-sbom --oralic-builds",
        ] {
            let args = flags
                .split_whitespace()
                .map(String::from)
                .collect::<Vec<_>>();
            let err = license_check_leaf(&args, Path::new("unused")).unwrap_err();
            assert_eq!(err.code(), REF_110, "{flags}");
        }
    }

    fn synthetic_t3_corpus(root: &Path) -> (PathBuf, &'static [u8]) {
        use crate::licence::admit;
        use fforest_core::authz::Label;
        use fforest_core::data_contract::{DataSourceRecord, IsolationBoundary, LicenceTier};
        use fforest_core::time::CivilDate;

        let raw_t3 = b"PROTECTED T3 ORACLE THIRD-PARTY SOURCE BYTES\n";
        let day = CivilDate::new(2026, 2, 1).unwrap();
        let ft = ForestTime::from_civil(day, 0).unwrap();
        let rt = TimeBounds::new(
            ft,
            ft,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap();
        let rec = DataSourceRecord {
            source_id: "oracle.nvel.2027.1.1".into(),
            canonical_url: "https://oracle.example.invalid/nvel".into(),
            retrieved: rt,
            content_sha256: sha256(raw_t3),
            terms_url: "https://oracle.example.invalid/license.txt".into(),
            terms_sha256: sha256(b"fvs-license-txt"),
            vintage_tag: "2027.1.1".into(),
            products: Vec::new(),
            coverage_mask_ref: None,
            licence: LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::SubprocessOnly,
                max_verbatim_bytes: 0,
            },
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "oracle.sbom.v1".into(),
        };
        let lic = admit(&rec, &ProductPolicy::PublicCore, &[], day).unwrap();
        let manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-2026-02-01".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: true,
            sources: vec![rec],
            licences: lic,
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let corpus_p = root.join("corpus.json");
        fs::write(&corpus_p, encode(&manifest).unwrap()).unwrap();
        (corpus_p, raw_t3)
    }

    #[test]
    fn license_check_directory_covers_every_member() {
        use fforest_core::data_contract::ExportReceipt;
        use fforest_core::refusal::REF_264;

        let root = std::env::temp_dir().join(format!(
            "fforest-detached-{}-{}",
            std::process::id(),
            host_now().lo.as_micros()
        ));
        fs::create_dir(&root).unwrap();
        let (corpus, raw) = synthetic_t3_corpus(&root);
        let output = root.join("result");
        let check = |path: &Path| {
            license_check_leaf(
                &[
                    "--corpus".into(),
                    corpus.to_string_lossy().into_owned(),
                    "--export-path".into(),
                    path.to_string_lossy().into_owned(),
                ],
                &output,
            )
        };
        let tree = root.join("tree");
        fs::create_dir_all(tree.join("west")).unwrap();
        fs::create_dir_all(tree.join("east/map")).unwrap();
        fs::write(tree.join("west/facts"), b"western facts").unwrap();
        fs::write(tree.join("east/map/facts"), raw).unwrap();
        assert_eq!(check(&tree).unwrap_err().code(), REF_264);
        fs::write(tree.join("east/map/facts"), b"eastern facts").unwrap();
        fs::write(tree.join("NOTICE.txt"), raw).unwrap();
        assert_eq!(check(&tree).unwrap_err().code(), REF_264);
        assert_eq!(check(&root.join("absent")).unwrap_err().code(), REF_218);

        let restricted = root.join("restricted");
        fs::create_dir_all(restricted.join("custody")).unwrap();
        assert_eq!(check(&restricted).unwrap_err().code(), REF_330);

        #[cfg(unix)]
        {
            use std::os::unix::{ffi::OsStringExt, fs::symlink};
            let invalid = root.join("invalid");
            fs::create_dir(&invalid).unwrap();
            let written = fs::write(
                invalid.join(std::ffi::OsString::from_vec(vec![0xff])),
                b"data",
            );
            if cfg!(target_os = "macos") && written.is_err() {
                // APFS refuses a name that is not UTF-8, so no tree there can hold such a member.
                assert_eq!(fs::read_dir(&invalid).unwrap().count(), 0);
            } else {
                written.unwrap();
                assert_eq!(check(&invalid).unwrap_err().code(), REF_218);
            }
            let links = root.join("links");
            fs::create_dir(&links).unwrap();
            symlink(&tree, links.join("subdir")).unwrap();
            assert_eq!(check(&links).unwrap_err().code(), REF_218);
            assert_eq!(check(&links.join("subdir")).unwrap_err().code(), REF_218);
        }
        assert!(!output.exists());
        fs::write(tree.join("NOTICE.txt"), b"root notice").unwrap();
        fs::write(tree.join("west/attribution.json"), b"another fact").unwrap();
        let staged = check(&tree).unwrap();
        let [(fmt, id)] = staged.as_slice() else {
            panic!("expected one receipt")
        };
        let payload =
            fs::read(staging_dir(fmt, id, &output).unwrap().join("payload.json")).unwrap();
        let receipt: ExportReceipt = decode(&payload).unwrap();
        assert_eq!(
            receipt.member_digests,
            vec![
                ("NOTICE.txt".into(), sha256(b"root notice")),
                ("east/map/facts".into(), sha256(b"eastern facts")),
                ("west/attribution.json".into(), sha256(b"another fact")),
                ("west/facts".into(), sha256(b"western facts")),
            ]
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn license_check_leaf_blocks_raw_t3_264_and_checks_oralic_526() {
        use fforest_core::refusal::{REF_264, REF_526};
        let root = std::env::temp_dir().join(format!(
            "fforest-oralic-leaf-{}-{}",
            std::process::id(),
            host_now().lo.as_micros()
        ));
        fs::create_dir_all(&root).unwrap();

        let (corpus_p, raw_t3) = synthetic_t3_corpus(&root);

        // Exporting the exact raw T3 payload file refuses REF_264 (exit 7).
        let raw_export = root.join("raw_nvel.f");
        fs::write(&raw_export, raw_t3).unwrap();
        // Share only these synthetic inputs with the two-binary integration test.
        if let Some(dir) = std::env::var_os("FFOREST_ORALIC_FIXTURE_DIR") {
            let dir = PathBuf::from(dir);
            fs::create_dir(&dir).unwrap();
            fs::copy(&corpus_p, dir.join("corpus.json")).unwrap();
            fs::copy(&raw_export, dir.join("raw_nvel.f")).unwrap();
        }
        let err_264 = license_check_leaf(
            &[
                "--corpus".into(),
                corpus_p.to_string_lossy().into_owned(),
                "--export-path".into(),
                raw_export.to_string_lossy().into_owned(),
            ],
            &root,
        )
        .unwrap_err();
        assert_eq!(err_264.code(), REF_264);
        assert_eq!(err_264.exit().0, 7);

        // Standalone --oralic-sbom with matching and mismatched stub build rows.
        let fx = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/oralic");
        let dec = fx.join("OPEN-GROW-13.fixture.md");
        let sbom = fx.join("oracle-sbom.fixture.toml");
        let b_ok = fx.join("fvs-build-match.fixture.toml");
        let b_bad = fx.join("fvs-build-mismatch.fixture.toml");

        let mut combined = vec![
            "--oralic-sbom".into(),
            sbom.to_string_lossy().into_owned(),
            "--corpus".into(),
            corpus_p.to_string_lossy().into_owned(),
            "--export-path".into(),
            raw_export.to_string_lossy().into_owned(),
        ];
        let isolated = root.join("combined");
        assert_eq!(
            license_check_leaf(&combined, &isolated).unwrap_err().code(),
            REF_264
        );
        assert!(
            !isolated.exists(),
            "a refused export staged an oracle report"
        );
        *combined.last_mut().unwrap() = sbom.to_string_lossy().into_owned();
        assert_eq!(license_check_leaf(&combined, &isolated).unwrap().len(), 2);

        let ok_staged = license_check_leaf(
            &[
                "--oralic-decisions".into(),
                dec.to_string_lossy().into_owned(),
                "--oralic-sbom".into(),
                sbom.to_string_lossy().into_owned(),
                "--oralic-builds".into(),
                b_ok.to_string_lossy().into_owned(),
            ],
            &root,
        )
        .expect("matching oralic stub ok");
        assert_eq!(ok_staged.len(), 1);

        let err_526 = license_check_leaf(
            &[
                "--oralic-decisions".into(),
                dec.to_string_lossy().into_owned(),
                "--oralic-sbom".into(),
                sbom.to_string_lossy().into_owned(),
                "--oralic-builds".into(),
                b_bad.to_string_lossy().into_owned(),
            ],
            &root,
        )
        .unwrap_err();
        assert_eq!(err_526.code(), REF_526);
        assert_eq!(err_526.exit().0, 6);

        let _ = fs::remove_dir_all(&root);
    }
}
