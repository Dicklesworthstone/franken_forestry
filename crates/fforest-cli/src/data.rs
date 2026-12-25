//! M0 data-lane CLI logic backing the ten §33.7 `fforest data` leaves (`BD-108`).
//!
//! - `data catalog` and `data resolver list` execute directly inside `main` over S0 codecs.
//! - The eight ingest-backed leaves (`mirror`, `verify`, `license-check`, `notice`, `quarantine`,
//!   `corpus build`, `corpus audit`, `resolver snapshot`) invoke the isolated `fforest-ingest`
//!   binary through `fforest-runtime::run_subprocess` (zero `std::process::Command` in layer U),
//!   parse the single canonical P-8 `IngestLeafResult` line (`218` on 0, 2+, or non-canonical lines),
//!   recheck every staged `(fmt_id, digest)` root, optionally retain the result line in `CasStore`,
//!   and emit the canonical P-8 payload (no `FMT-ENV-1` or `DataLaneProvenance` block at M0,
//!   B3D-LEAD-15c-3, B3D-FINAL-22).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub mod exchange;

use fforest_core::canonical::{Canonical, Value};
use fforest_core::cas::{Builder, CHUNK_SIZE};
use fforest_core::data_contract::{
    EvidenceMethod, IngestLeafResult, LicenceTierKey, MvcTier, SourceRow, decode,
    decode_resolvers_toml, decode_sources_toml, encode,
};
use fforest_core::ids::Digest32;
use fforest_core::refusal::Refusal;
use fforest_core::registry;
use fforest_ledger::cas::CasStore;

use crate::{Failure, Invocation, caller_is_mirror, env_var};

fn data_root() -> PathBuf {
    env_var("FFOREST_DATA_ROOT")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn ingest_bin_path() -> PathBuf {
    if let Some(p) = env_var("FFOREST_INGEST_BIN").filter(|s| !s.is_empty()) {
        return PathBuf::from(p);
    }
    PathBuf::from("fforest-ingest")
}

fn store_root_opt() -> Option<PathBuf> {
    env_var("FFOREST_STORE")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

fn failure_from_refusal(r: Refusal) -> Failure {
    Failure::from(r)
}

fn role_denied_mirror(verb: &str) -> Failure {
    Failure {
        code: Some(330),
        exit: 7,
        locator: Some("data.role.fforest_mirror".to_owned()),
        detail: format!("FFOREST-REF-330 RoleRequired: `{verb}` requires OS account fforest-mirror"),
        role_required: Some(("fforest-mirror".to_owned(), verb.to_owned())),
    }
}

fn path_touches_custody(path: &Path) -> bool {
    path.components()
        .any(|c| c.as_os_str().to_str() == Some("custody"))
}

fn compute_cas_root(payload: &[u8]) -> Result<Digest32, Failure> {
    let mut b = Builder::new();
    for chunk in payload.chunks(CHUNK_SIZE) {
        b.push_leaf(chunk)
            .map_err(|e| Failure::refused_at(218, 8, "data.ingest.cas_leaf", e.to_string()))?;
    }
    b.finish()
        .map(|plan| plan.object.root)
        .map_err(|e| Failure::refused_at(218, 8, "data.ingest.cas_finish", e.to_string()))
}

/// Strictly decode the single P-8 canonical JSON [`IngestLeafResult`] line emitted by
/// `fforest-ingest` (B3D-WP-03-40, B3D-WP-03-85), optionally retain the line in `cas_store`,
/// and recheck every staged `(fmt_id, digest)` directory's `payload.json` against its CAS root.
///
/// Refuses `FFOREST-REF-218` (exit 8) on empty output, multiple lines, non-canonical JSON,
/// missing staged payload, or digest mismatch.
pub fn parse_and_verify_ingest_result(
    raw_stdout: &[u8],
    staging_root: &Path,
    cas_store: Option<&mut CasStore>,
) -> Result<(IngestLeafResult, Option<Digest32>), Failure> {
    let trimmed = raw_stdout.strip_suffix(b"\n").unwrap_or(raw_stdout);
    if trimmed.is_empty() || trimmed.contains(&b'\n') || trimmed.contains(&b'\r') {
        return Err(Failure::refused_at(
            218,
            8,
            "data.ingest.result_line.count",
            "fforest-ingest must emit exactly one canonical P-8 IngestLeafResult line",
        ));
    }
    let result: IngestLeafResult = decode(trimmed).map_err(failure_from_refusal)?;
    result.validate().map_err(failure_from_refusal)?;
    let reencoded = encode(&result).map_err(failure_from_refusal)?;
    if reencoded.as_slice() != trimmed {
        return Err(Failure::refused_at(
            218,
            8,
            "data.ingest.result_line.noncanonical",
            "fforest-ingest result line is not canonical P-8 JSON",
        ));
    }

    let kept_digest = if let Some(cas) = cas_store {
        if cas.is_writable() {
            Some(cas.put_bytes(trimmed)?.root)
        } else {
            None
        }
    } else {
        None
    };

    for (fmt_id, expected_root) in &result.staged {
        if fmt_id.is_empty()
            || fmt_id == "."
            || fmt_id == ".."
            || fmt_id.contains('/')
            || fmt_id.contains('\\')
        {
            return Err(Failure::refused_at(
                218,
                8,
                "data.ingest.staged.fmt_id",
                format!("invalid staged format id `{fmt_id}`"),
            ));
        }
        let payload_path = staging_root
            .join("staging")
            .join(fmt_id)
            .join(expected_root.to_string())
            .join("payload.json");
        let payload = fs::read(&payload_path).map_err(|_| {
            Failure::refused_at(
                218,
                8,
                "data.ingest.staged.missing",
                format!("missing staged artifact {}", payload_path.display()),
            )
        })?;
        let actual = compute_cas_root(&payload)?;
        if actual != *expected_root {
            return Err(Failure::refused_at(
                218,
                8,
                "data.ingest.staged.digest_mismatch",
                format!("staged artifact {fmt_id} digest mismatch: expected {expected_root}, got {actual}"),
            ));
        }
    }

    if let Some(refusal) = result.refusal {
        return Err(Failure::from(refusal));
    }
    Ok((result, kept_digest))
}

fn invoke_ingest_leaf(leaf: &str, leaf_args: Vec<String>) -> Result<Value, Failure> {
    let root = data_root();
    let bin = ingest_bin_path();
    let mut argv = vec![
        "--staging".to_owned(),
        root.to_string_lossy().into_owned(),
        leaf.to_owned(),
    ];
    argv.extend(leaf_args);
    let out = fforest_runtime::run_subprocess(&bin, &argv, Some(&root))
        .map_err(failure_from_refusal)?;
    let mut cas_guard = store_root_opt().and_then(|p| CasStore::open(p).ok());
    let (result, _kept) =
        parse_and_verify_ingest_result(&out.stdout, &root, cas_guard.as_mut())?;
    Ok(result.to_value())
}

fn tier_matches(tier: Option<MvcTier>, filter: &str) -> bool {
    matches!(
        (tier, filter.to_ascii_lowercase().as_str()),
        (Some(MvcTier::Mvc0Wedge), "mvc0" | "mvc0wedge")
            | (Some(MvcTier::Mvc1DualRegion), "mvc1" | "mvc1dualregion")
            | (
                Some(MvcTier::Mvc2PrivateMetrology),
                "mvc2" | "mvc2privatemetrology"
            )
    )
}

fn licence_key_matches(key: LicenceTierKey, filter: &str) -> bool {
    matches!(
        (key, filter.to_ascii_lowercase().as_str()),
        (LicenceTierKey::T1, "t1")
            | (LicenceTierKey::T2, "t2")
            | (LicenceTierKey::T3, "t3")
            | (LicenceTierKey::T4, "t4")
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CatalogRole {
    Observation,
    Prior,
}

impl CatalogRole {
    fn parse(raw: &str) -> Result<Self, Failure> {
        match raw.to_ascii_lowercase().as_str() {
            "observation" | "measured" => Ok(Self::Observation),
            "prior" | "model" => Ok(Self::Prior),
            _ => Err(Failure::usage(
                "--role requires observation (measured) or prior (model)",
            )),
        }
    }

    fn of(method: EvidenceMethod) -> Self {
        match method {
            EvidenceMethod::DirectMeasurement
            | EvidenceMethod::SensorRetrieval
            | EvidenceMethod::DesignBasedEstimate
            | EvidenceMethod::AdministrativeReport => Self::Observation,
            EvidenceMethod::ModelBasedEstimate
            | EvidenceMethod::Imputation
            | EvidenceMethod::Simulation => Self::Prior,
        }
    }
}

/// Decode `registries/sources.toml`, allowing an empty header-only file while keeping
/// `decode_sources_toml` strict on any non-empty document (§30.6 subset -> 527; schema -> 218).
fn decode_sources_or_empty(raw: &[u8]) -> Result<Vec<SourceRow>, Failure> {
    let doc = registry::parse("registries/sources.toml", raw).map_err(|_| {
        Failure::refused_at(
            527,
            8,
            "sources.toml.subset",
            "registries/sources.toml uses syntax outside the §30.6 TOML subset",
        )
    })?;
    if doc.root.entries.is_empty() {
        return Ok(Vec::new());
    }
    decode_sources_toml(raw).map_err(failure_from_refusal)
}

/// `fforest data catalog` — runs directly in `main` over `registries/sources.toml` (B3D-WP-03-01, -02).
pub fn catalog(args: &Invocation) -> Result<Value, Failure> {
    // Validate the query even when the registry is empty or unavailable.
    let role = args
        .flags
        .get("--role")
        .map(|s| CatalogRole::parse(s))
        .transpose()?;
    let root = data_root();
    let path = root.join("registries").join("sources.toml");
    let raw = fs::read(&path).map_err(|e| {
        Failure::refused_at(
            218,
            8,
            "data.catalog.sources_toml",
            format!("cannot read {}: {e}", path.display()),
        )
    })?;
    let mut rows = decode_sources_or_empty(&raw)?;
    rows.sort_by(|a, b| a.key.cmp(&b.key));

    let region = args.flags.get("--region").map(String::as_str);
    let tier = args.flags.get("--tier").map(String::as_str);
    let proxy_for = args.flags.get("--proxy-for").map(String::as_str);
    let source = args.flags.get("--source").map(String::as_str);

    let filtered: Vec<Value> = rows
        .into_iter()
        .filter(|r| source.is_none_or(|s| r.key == s))
        .filter(|r| region.is_none_or(|reg| r.key.contains(reg)))
        .filter(|r| {
            tier.is_none_or(|t| {
                tier_matches(r.mvc_tier, t) || licence_key_matches(r.licence.key(), t)
            })
        })
        .filter(|r| proxy_for.is_none_or(|p| r.proxy_for.iter().any(|x| x == p)))
        .filter(|r| {
            role.is_none_or(|wanted| {
                r.products
                    .iter()
                    .any(|p| CatalogRole::of(p.method) == wanted)
            })
        })
        .map(|r| r.to_value())
        .collect();

    Ok(Value::object([
        ("count", Value::Int(filtered.len() as i128)),
        ("sources", Value::Array(filtered)),
    ]))
}

/// Reject comma-, semicolon-, or whitespace-separated multi-domain queries with `262` before
/// reading any registry row (B3D-WP-03-46).
pub fn validate_single_domain(raw: &str) -> Result<&str, Failure> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(Failure::usage("--domain must be nonempty"));
    }
    if trimmed.contains(',')
        || trimmed.contains(';')
        || trimmed.contains('+')
        || trimmed.chars().any(char::is_whitespace)
    {
        return Err(Failure::refused_at(
            262,
            3,
            "data.resolver.list.domain",
            "cross-domain pooling refused: supply exactly one region_domain",
        ));
    }
    Ok(trimmed)
}

/// `fforest data resolver list --domain <region>` — runs directly in `main` (B3D-WP-03-46).
pub fn resolver_list(args: &Invocation) -> Result<Value, Failure> {
    let raw_domain = args.required("--domain")?;
    // Check single-domain constraint BEFORE reading any row from disk (B3D-WP-03-46).
    let domain = validate_single_domain(raw_domain)?;

    let root = data_root();
    let sources_path = root.join("registries").join("sources.toml");
    let known_keys: Option<BTreeSet<String>> = if sources_path.is_file() {
        let sbytes = fs::read(&sources_path).map_err(|e| {
            Failure::refused_at(218, 8, "data.resolver.sources_toml", e.to_string())
        })?;
        let srows = decode_sources_or_empty(&sbytes)?;
        if srows.is_empty() {
            None
        } else {
            Some(srows.into_iter().map(|r| r.key).collect())
        }
    } else {
        None
    };

    let res_path = root.join("registries").join("resolvers.toml");
    let rbytes = fs::read(&res_path).map_err(|e| {
        Failure::refused_at(
            218,
            8,
            "data.resolver.resolvers_toml",
            format!("cannot read {}: {e}", res_path.display()),
        )
    })?;
    let rows = decode_resolvers_toml("registries/resolvers.toml", &rbytes, known_keys.as_ref())
        .map_err(failure_from_refusal)?;

    let matching: Vec<Value> = rows
        .into_iter()
        .filter(|r| r.region_domain == domain)
        .map(|r| r.to_value())
        .collect();
    let has_rows = !matching.is_empty();

    Ok(Value::object([
        ("decision_grade", Value::Bool(false)),
        ("domain", Value::str(domain)),
        ("empty", Value::Bool(!has_rows)),
        ("resolvers", Value::Array(matching)),
    ]))
}

/// `fforest data mirror` — admin, `fforest-mirror` only (`330` pre-I/O, B3D-WP-03-48).
pub fn mirror(args: &Invocation) -> Result<Value, Failure> {
    if !caller_is_mirror() {
        return Err(role_denied_mirror("data mirror"));
    }
    let manifest = args.required("--manifest")?;
    let mut leaf_args = vec!["--manifest".to_owned(), manifest.to_owned()];
    if let Some(src) = args.flags.get("--source") {
        leaf_args.push("--source".to_owned());
        leaf_args.push(src.clone());
    }
    if args.flags.contains_key("--verify-only") {
        leaf_args.push("--verify-only".to_owned());
    }
    invoke_ingest_leaf("mirror", leaf_args)
}

/// `fforest data verify` — requires strictly one of `--corpus` or `--manifest` (B3D-WP-03-53).
pub fn verify(args: &Invocation) -> Result<Value, Failure> {
    let corpus = args.flags.get("--corpus");
    let manifest = args.flags.get("--manifest");
    if corpus.is_some() == manifest.is_some() {
        return Err(Failure::usage(
            "supply exactly one of --corpus <id> or --manifest <toml>",
        ));
    }
    let mut leaf_args = Vec::new();
    if let Some(c) = corpus {
        if path_touches_custody(Path::new(c)) && !caller_is_mirror() {
            return Err(role_denied_mirror("data verify"));
        }
        leaf_args.push("--corpus".to_owned());
        leaf_args.push(c.clone());
    }
    if let Some(m) = manifest {
        if path_touches_custody(Path::new(m)) && !caller_is_mirror() {
            return Err(role_denied_mirror("data verify"));
        }
        leaf_args.push("--manifest".to_owned());
        leaf_args.push(m.clone());
    }
    if args.flags.contains_key("--perturb-check") {
        leaf_args.push("--perturb-check".to_owned());
    }
    invoke_ingest_leaf("verify", leaf_args)
}

/// `fforest data license-check` — detached export verification without touching `custody/`.
pub fn license_check(args: &Invocation) -> Result<Value, Failure> {
    let corpus = args.required("--corpus")?;
    let export_path = args.required("--export-path")?;
    invoke_ingest_leaf(
        "license-check",
        vec![
            "--corpus".to_owned(),
            corpus.to_owned(),
            "--export-path".to_owned(),
            export_path.to_owned(),
        ],
    )
}

/// `fforest data notice` — generates FMT-NOTICE-1 `NOTICE.txt` + `attribution.json`.
pub fn notice(args: &Invocation) -> Result<Value, Failure> {
    let corpus = args.required("--corpus")?;
    let out = args.required("--out")?;
    invoke_ingest_leaf(
        "notice",
        vec![
            "--corpus".to_owned(),
            corpus.to_owned(),
            "--out".to_owned(),
            out.to_owned(),
        ],
    )
}

/// `fforest data quarantine` — no cap flags (B3D-WP-03-16); `custody/` input requires `fforest-mirror` (330).
pub fn quarantine(args: &Invocation) -> Result<Value, Failure> {
    let file = args.required("--file")?;
    let dialect = args.required("--dialect")?;
    let source = args.required("--source")?;
    if path_touches_custody(Path::new(file)) && !caller_is_mirror() {
        return Err(role_denied_mirror("data quarantine"));
    }
    let mut leaf_args = vec![
        "--file".to_owned(),
        file.to_owned(),
        "--dialect".to_owned(),
        dialect.to_owned(),
        "--source".to_owned(),
        source.to_owned(),
    ];
    if args.flags.contains_key("--dry-run") {
        leaf_args.push("--dry-run".to_owned());
    }
    invoke_ingest_leaf("quarantine", leaf_args)
}

/// `fforest data corpus build` — synchronous at M0 (no `--wait`/`--async`, B3D-WP-09-78).
pub fn corpus_build(args: &Invocation) -> Result<Value, Failure> {
    let tier = args.required("--tier")?;
    let out = args.required("--out")?;
    let mut leaf_args = vec![
        "--tier".to_owned(),
        tier.to_owned(),
        "--out".to_owned(),
        out.to_owned(),
    ];
    if args.flags.contains_key("--dry-run") {
        leaf_args.push("--dry-run".to_owned());
    }
    invoke_ingest_leaf("corpus-build", leaf_args)
}

/// `fforest data corpus audit` — audits an `FMT-CORPUS-1` manifest.
pub fn corpus_audit(args: &Invocation) -> Result<Value, Failure> {
    let manifest = args.required("--manifest")?;
    let mut leaf_args = vec!["--manifest".to_owned(), manifest.to_owned()];
    if args.flags.contains_key("--check-evalid") {
        leaf_args.push("--check-evalid".to_owned());
    }
    if args.flags.contains_key("--check-gaps") {
        leaf_args.push("--check-gaps".to_owned());
    }
    invoke_ingest_leaf("corpus-audit", leaf_args)
}

/// `fforest data resolver snapshot` — admin, `fforest-mirror` only (`330` pre-I/O, B3D-WP-03-48).
pub fn resolver_snapshot(args: &Invocation) -> Result<Value, Failure> {
    if !caller_is_mirror() {
        return Err(role_denied_mirror("data resolver snapshot"));
    }
    let stream = args.required("--stream")?;
    let release = args.required("--release")?;
    invoke_ingest_leaf(
        "resolver-snapshot",
        vec![
            "--stream".to_owned(),
            stream.to_owned(),
            "--release".to_owned(),
            release.to_owned(),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verbs::generated::{built_verbs, run};
    use crate::{with_test_env, with_test_mirror_uid};
    use fforest_core::canonical;
    use fforest_core::ids::{PersonId, Principal, ReleaseId, RoleId, Sha256, SourceId};
    use fforest_core::registry::Value as TomlValue;
    use fforest_core::sha256::sha256;
    use fforest_core::snapshot::Snapshot;
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef};

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    fn temp_root(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("fforest-cli-data-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(p.join("registries")).unwrap();
        p
    }

    const FX_SOURCES: &str = r#"
[[source]]
key = "tx.tfs.ttpt"
publisher = "Texas A&M Forest Service"
canonical_url = "https://tfsweb.tamu.edu/ttpt"
terms_url = "https://tfsweb.tamu.edu/terms"
mvc_tier = "Mvc0Wedge"
proxy_for = ["tms.south"]
gotchas = ["bimonthly release lag"]

[source.licence]
tier = "T1PublicDomain"

[[source.product]]
product_id = "ttpt.pine_saw"
fields = ["price"]
method = "AdministrativeReport"
lineage = ["tx.tfs.ttpt"]

[[source.product]]
product_id = "ttpt.model_idx"
fields = ["idx"]
method = "ModelBasedEstimate"
lineage = ["tx.tfs.ttpt"]
"#;

    const FX_RESOLVERS: &str = r#"
[[resolver]]
stream_id = "tx.ttpt.pine_saw"
source_key = "tx.tfs.ttpt"
region_domain = "us-south-tx"
cluster_unit = "release_epoch"
unit_basis = "USD/green_short_ton"
outcome_vintage_rule = "FirstPublicationHashed"
expected_lag_days = [46, 72]
cadence = "Bimonthly"

[[resolver]]
stream_id = "tx.ttpt.pine_pulp"
source_key = "tx.tfs.ttpt"
region_domain = "us-south-tx"
cluster_unit = "release_epoch"
unit_basis = "USD/green_short_ton"
outcome_vintage_rule = "FirstPublicationHashed"
expected_lag_days = [46, 72]
cadence = "Bimonthly"

[[resolver]]
stream_id = "wa.dnr.auction"
source_key = "tx.tfs.ttpt"
region_domain = "pnw-west"
cluster_unit = "sale_quarter"
unit_basis = "USD/MBF_Scribner"
outcome_vintage_rule = "FirstPublicationHashed"
expected_lag_days = [14, 45]
cadence = "Monthly"
"#;

    #[test]
    fn resolver_list_fields() {
        let root = temp_root("res-fields");
        fs::write(root.join("registries/sources.toml"), FX_SOURCES).unwrap();
        fs::write(root.join("registries/resolvers.toml"), FX_RESOLVERS).unwrap();
        let r_str = root.to_string_lossy().into_owned();
        let out = with_test_env(&[("FFOREST_DATA_ROOT", &r_str)], || {
            run(&args(&["data", "resolver", "list", "--domain", "us-south-tx", "--json"]), None)
        });
        assert_eq!(out.exit, 0, "{}", out.stderr);
        let s = std::str::from_utf8(&out.stdout).unwrap();
        for key in [
            "stream_id",
            "region_domain",
            "cadence",
            "expected_lag_days",
            "outcome_vintage_rule",
            "cluster_unit",
            "unit_basis",
            "prior_rho",
        ] {
            assert!(s.contains(key), "missing key {key} in {s}");
        }
        // Sorted by stream_id: pine_pulp before pine_saw.
        assert!(s.find("tx.ttpt.pine_pulp").unwrap() < s.find("tx.ttpt.pine_saw").unwrap());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn resolver_list_domain_filter() {
        let root = temp_root("res-filter");
        fs::write(root.join("registries/sources.toml"), FX_SOURCES).unwrap();
        fs::write(root.join("registries/resolvers.toml"), FX_RESOLVERS).unwrap();
        let r_str = root.to_string_lossy().into_owned();
        let out = with_test_env(&[("FFOREST_DATA_ROOT", &r_str)], || {
            run(&args(&["data", "resolver", "list", "--domain", "pnw-west"]), None)
        });
        assert_eq!(out.exit, 0);
        let s = std::str::from_utf8(&out.stdout).unwrap();
        assert!(s.contains("wa.dnr.auction"));
        assert!(!s.contains("tx.ttpt.pine_saw"));

        let empty = with_test_env(&[("FFOREST_DATA_ROOT", &r_str)], || {
            run(&args(&["data", "resolver", "list", "--domain", "unknown-domain"]), None)
        });
        assert_eq!(empty.exit, 0);
        let es = std::str::from_utf8(&empty.stdout).unwrap();
        assert!(es.contains("\"resolvers\":[]"));
        assert!(es.contains("\"decision_grade\":false"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn resolver_mixed_domains_262() {
        // B3D-WP-03-46: comma-separated AND repeated `--domain` refuse 262 (exit 3) BEFORE reading any file.
        let bad_dir = "/nonexistent/must/not/be/read";
        let comma = with_test_env(&[("FFOREST_DATA_ROOT", bad_dir)], || {
            run(&args(&["data", "resolver", "list", "--domain", "a,b"]), None)
        });
        assert_eq!(comma.exit, 3, "{}", comma.stderr);
        assert!(std::str::from_utf8(&comma.stdout).unwrap().contains("FFOREST-REF-262"));

        let rep = with_test_env(&[("FFOREST_DATA_ROOT", bad_dir)], || {
            run(&args(&["data", "resolver", "list", "--domain", "a", "--domain", "b"]), None)
        });
        assert_eq!(rep.exit, 3, "{}", rep.stderr);
        assert!(std::str::from_utf8(&rep.stdout).unwrap().contains("FFOREST-REF-262"));
    }

    #[test]
    fn role_by_effective_uid() {
        // B3D-WP-03-48: non-matching euid refuses 330 (exit 7); env vars cannot override it.
        let denied = with_test_env(&[("FFOREST_ROLE", "fforest-mirror")], || {
            with_test_mirror_uid(1000, 999, || {
                run(
                    &args(&[
                        "data", "resolver", "snapshot", "--stream", "tx.ttpt.pine_saw",
                        "--release", "2026-01",
                    ]),
                    None,
                )
            })
        });
        assert_eq!(denied.exit, 7, "{}", denied.stderr);
        let body = std::str::from_utf8(&denied.stdout).unwrap();
        assert!(body.contains("FFOREST-REF-330"));
        assert!(body.contains("fforest-mirror"));

        // Matching injected euid passes the dispatcher gate (proceeds to helper spawn -> 553 when missing).
        let allowed = with_test_env(&[("FFOREST_INGEST_BIN", "/nonexistent/fforest-ingest")], || {
            with_test_mirror_uid(999, 999, || {
                run(
                    &args(&[
                        "data", "resolver", "snapshot", "--stream", "tx.ttpt.pine_saw",
                        "--release", "2026-01",
                    ]),
                    None,
                )
            })
        });
        assert_ne!(allowed.exit, 7);
        assert_eq!(allowed.exit, 5);
    }

    #[test]
    fn ingest_result_line_218() {
        // B3D-WP-03-40: 0 lines, 2 lines, and noncanonical JSON all refuse 218.
        let root = temp_root("result-line");
        assert_eq!(
            parse_and_verify_ingest_result(b"", &root, None).unwrap_err().code,
            Some(218)
        );
        let payload = br#"{"ok":true}"#;
        let digest = compute_cas_root(payload).unwrap();
        let staged_dir = root.join("staging/FMT-DATASRC-1").join(digest.to_string());
        fs::create_dir_all(&staged_dir).unwrap();
        fs::write(staged_dir.join("payload.json"), payload).unwrap();

        let good = IngestLeafResult {
            leaf: "verify".into(),
            staged: vec![("FMT-DATASRC-1".into(), digest)],
            refusal: None,
        };
        let mut line = encode(&good).unwrap();
        line.push(b'\n');

        let mut two_lines = line.clone();
        two_lines.extend_from_slice(&line);
        assert_eq!(
            parse_and_verify_ingest_result(&two_lines, &root, None)
                .unwrap_err()
                .code,
            Some(218)
        );
        let noncanon = b"{ \"leaf\": \"verify\", \"refusal\": null, \"staged\": [] }\n";
        assert_eq!(
            parse_and_verify_ingest_result(noncanon, &root, None)
                .unwrap_err()
                .code,
            Some(218)
        );

        let (parsed, _kept) = parse_and_verify_ingest_result(&line, &root, None).unwrap();
        assert_eq!(parsed, good);

        // Tampered staged payload refuses 218 on recheck.
        fs::write(staged_dir.join("payload.json"), br#"{"ok":false}"#).unwrap();
        assert_eq!(
            parse_and_verify_ingest_result(&line, &root, None)
                .unwrap_err()
                .code,
            Some(218)
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn verbs_rows_all_ten() {
        // B3D-WP-03-12, B3D-WP-09-26: exact 10 §33.7 rows, mirror & snapshot admin + runs_as fforest-mirror + mcp.excluded.
        let raw = include_bytes!("../../../registries/verbs.toml");
        let doc = registry::parse("registries/verbs.toml", raw).unwrap();
        let Some(TomlValue::Array(rows)) = doc.root.get("verb") else {
            panic!("missing verb array");
        };
        let data_rows: Vec<&registry::Table> = rows
            .iter()
            .filter_map(|v| match v {
                TomlValue::Table(t) if matches!(t.get("cluster"), Some(TomlValue::Str(c)) if c == "data") => {
                    Some(t)
                }
                _ => None,
            })
            .collect();
        assert_eq!(data_rows.len(), 12);
        for t in data_rows {
            let Some(TomlValue::Str(name)) = t.get("name") else {
                panic!("missing name");
            };
            let is_mirror_admin = matches!(
                name.as_str(),
                "data exchange promote"
                    | "data exchange withdraw"
                    | "data mirror"
                    | "data resolver snapshot"
            );
            if is_mirror_admin {
                assert_eq!(t.get("kind"), Some(&TomlValue::Str("admin".into())));
                assert_eq!(
                    t.get("runs_as"),
                    Some(&TomlValue::Array(vec![TomlValue::Str("fforest-mirror".into())]))
                );
                let Some(TomlValue::Table(mcp)) = t.get("mcp") else {
                    panic!("missing mcp on {name}");
                };
                assert!(mcp.get("excluded").is_some(), "{name} must be mcp.excluded");
            } else {
                assert!(t.get("runs_as").is_none(), "unexpected runs_as on {name}");
            }
        }
    }

    #[test]
    fn corpus_build_m0_sync() {
        // B3D-WP-09-78: `--wait` and `--async` are rejected at M0.
        for flag in ["--wait", "--async"] {
            let out = run(
                &args(&["data", "corpus", "build", "--tier", "mvc0", "--out", "m.json", flag]),
                None,
            );
            assert_eq!(out.exit, 2);
        }
    }

    #[test]
    fn adapters_all_ten() {
        // B3D-LEAD-15c-2: all 10 data rows resolve to built adapters in VERBS.
        let data_verbs: Vec<&str> = built_verbs()
            .iter()
            .map(|v| v.name)
            .filter(|n| n.starts_with("data "))
            .collect();
        assert_eq!(
            data_verbs,
            vec![
                "data catalog",
                "data corpus audit",
                "data corpus build",
                "data exchange promote",
                "data exchange withdraw",
                "data license-check",
                "data mirror",
                "data notice",
                "data quarantine",
                "data resolver list",
                "data resolver snapshot",
                "data verify",
            ]
        );
    }

    #[test]
    fn leaves_via_generated_bin() {
        // B3D-LEAD-15a, -09-26: Agent on resolver snapshot gets 330 from generated dispatcher.
        let out = with_test_mirror_uid(1000, 500, || {
            run(
                &args(&["data", "resolver", "snapshot", "--stream", "s", "--release", "r"]),
                None,
            )
        });
        assert_eq!(out.exit, 7);
        assert!(std::str::from_utf8(&out.stdout).unwrap().contains("FFOREST-REF-330"));
    }

    #[test]
    fn m0_stdout_is_p8() {
        // B3D-LEAD-15c-3, B3D-FINAL-22: stdout is P-8 canonical JSON with no FMT-ENV-1 or DataLaneProvenance block at M0.
        let root = temp_root("p8-stdout");
        fs::write(root.join("registries/sources.toml"), FX_SOURCES).unwrap();
        let r_str = root.to_string_lossy().into_owned();
        let out = with_test_env(&[("FFOREST_DATA_ROOT", &r_str)], || {
            run(&args(&["data", "catalog", "--json"]), None)
        });
        assert_eq!(out.exit, 0);
        let body = out.stdout.strip_suffix(b"\n").unwrap();
        let val = canonical::decode(body).unwrap();
        assert_eq!(canonical::encode(&val).unwrap(), body);
        let txt = std::str::from_utf8(body).unwrap();
        assert!(!txt.contains("confidentiality_join"));
        assert!(!txt.contains("license_ceiling"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn catalog_role_is_validated_before_reading_the_registry() {
        let root = temp_root("cat-bad-role");
        let path = root.to_str().unwrap();
        with_test_env(&[("FFOREST_DATA_ROOT", path)], || {
            for token in ["", "observtion", "prior ", "mødel"] {
                let failure = CatalogRole::parse(token).unwrap_err();
                assert_eq!((failure.code, failure.exit), (Some(110), 2));
            }
            let bad = run(
                &args(&["data", "catalog", "--role", "observtion", "--json"]),
                None,
            );
            assert_eq!(bad.exit, 2);
            let valid = run(
                &args(&["data", "catalog", "--role", "observation", "--json"]),
                None,
            );
            assert_eq!(valid.exit, 8);
        });
        fs::remove_dir(root.join("registries")).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn catalog_role_aliases_and_product_methods() {
        use EvidenceMethod::*;
        for token in ["observation", "MEASURED"] {
            let role = CatalogRole::parse(token).unwrap();
            assert_eq!(role, CatalogRole::Observation);
            for method in [
                DirectMeasurement,
                SensorRetrieval,
                DesignBasedEstimate,
                AdministrativeReport,
            ] {
                assert_eq!(CatalogRole::of(method), role);
            }
        }
        for token in ["PRIOR", "model"] {
            let role = CatalogRole::parse(token).unwrap();
            assert_eq!(role, CatalogRole::Prior);
            for method in [ModelBasedEstimate, Imputation, Simulation] {
                assert_eq!(CatalogRole::of(method), role);
            }
        }
    }

    #[test]
    fn catalog_sourcerow_fields() {
        // B3D-WP-03-01, -02: per-product EvidenceMethod, licence, proxy_for, gotchas; no source-level observation key.
        let root = temp_root("cat-fields");
        fs::write(root.join("registries/sources.toml"), FX_SOURCES).unwrap();
        let r_str = root.to_string_lossy().into_owned();
        let out = with_test_env(&[("FFOREST_DATA_ROOT", &r_str)], || {
            run(&args(&["data", "catalog", "--proxy-for", "tms.south"]), None)
        });
        assert_eq!(out.exit, 0, "{}", out.stderr);
        let txt = std::str::from_utf8(&out.stdout).unwrap();
        assert!(txt.contains("tx.tfs.ttpt"));
        assert!(txt.contains("AdministrativeReport"));
        assert!(txt.contains("ModelBasedEstimate"));
        assert!(txt.contains("proxy_for"));
        assert!(txt.contains("gotchas"));
        assert!(!txt.contains("\"is_observation\""));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn quarantine_no_cap_flags() {
        // B3D-WP-03-16: `--max-bytes` and `--max-rows` are unknown flags on `data quarantine`.
        for cap in ["--max-bytes", "--max-rows"] {
            let out = run(
                &args(&[
                    "data", "quarantine", "--file", "a.csv", "--dialect", "d", "--source", "s",
                    cap, "10",
                ]),
                None,
            );
            assert_eq!(out.exit, 2);
        }
    }

    #[test]
    fn quarantine_custody_input_330() {
        // B3D-WP-03-31: reading under `custody/` as non-mirror refuses 330 before spawning ingest.
        let out = with_test_mirror_uid(1000, 500, || {
            run(
                &args(&[
                    "data", "quarantine", "--file", "custody/raw.csv", "--dialect", "d",
                    "--source", "s",
                ]),
                None,
            )
        });
        assert_eq!(out.exit, 7);
        assert!(std::str::from_utf8(&out.stdout).unwrap().contains("FFOREST-REF-330"));
    }

    #[test]
    fn verify_rejects_both_selectors_and_custody() {
        // B3D-WP-03-53 & B3D-WP-03-31.
        let both = run(
            &args(&["data", "verify", "--corpus", "c.json", "--manifest", "m.toml"]),
            None,
        );
        assert_eq!(both.exit, 2);

        let cust = with_test_mirror_uid(1000, 500, || {
            run(&args(&["data", "verify", "--corpus", "custody/c.json"]), None)
        });
        assert_eq!(cust.exit, 7);
        assert!(std::str::from_utf8(&cust.stdout).unwrap().contains("FFOREST-REF-330"));
    }

    #[test]
    fn snapshot_agent_330_zero_bytes() {
        let root = temp_root("snap-agent");
        let r_str = root.to_string_lossy().into_owned();
        let out = with_test_env(&[("FFOREST_DATA_ROOT", &r_str)], || {
            with_test_mirror_uid(1001, 42, || {
                run(
                    &args(&[
                        "data", "resolver", "snapshot", "--stream", "tx.ttpt.pine_saw",
                        "--release", "2026-01",
                    ]),
                    None,
                )
            })
        });
        assert_eq!(out.exit, 7);
        assert!(!root.join("staging").exists());
        assert!(!root.join("mirror").exists());
        assert!(!root.join("exchange").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn snapshot_mirror_principal_human() {
        // B3D-WP-08-41: `mirror` is Human with role `fforest-mirror`, `witness` is None.
        let now = ForestTime::from_micros(1_772_323_200_000_000);
        let bounds = TimeBounds::new(
            now,
            now,
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap();
        let snap = Snapshot::new(
            SourceId::new("tx.tfs.ttpt").unwrap(),
            VintageRef {
                source: SourceId::new("tx.tfs.ttpt").unwrap(),
                tag: "2026-01".to_owned(),
            },
            ReleaseId::new("2026-01").unwrap(),
            bounds,
            sha256(b"body"),
            now,
            Sha256([0xaa; 32]),
            Principal::Human {
                person: PersonId::new("op-mirror").unwrap(),
                role: RoleId::new("fforest-mirror").unwrap(),
            },
        )
        .unwrap();
        assert!(snap.witness().is_none());
        assert!(matches!(
            snap.mirror(),
            Principal::Human { role, .. } if role.as_str() == "fforest-mirror"
        ));
    }

    #[test]
    fn verbs_rows_resolver_leaves() {
        let names: Vec<&str> = built_verbs().iter().map(|v| v.name).collect();
        assert!(names.contains(&"data resolver list"));
        assert!(names.contains(&"data resolver snapshot"));
        let snap_def = built_verbs()
            .iter()
            .find(|v| v.name == "data resolver snapshot")
            .unwrap();
        assert_eq!(snap_def.runs_as, &["fforest-mirror"]);
    }
}
