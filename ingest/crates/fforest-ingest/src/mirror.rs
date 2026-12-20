//! Public-data mirror engine, `FMT-CAS-1` ingest writer, `FMT-MIRROR-ID-1` contacts,
//! Week-1 admission, and offline perturbation verifier (`BD-098`, §33.7–§33.9, INV-DATA-6,
//! INV-DATA-9, B3D-WP-03-30, -31, -33, -34, -48, B3D-LEAD-21b).
//!
//! Confinement invariants:
//! - Never links `fforest-ledger` (`522`); all `FMT-CAS-1` framing delegates to S0 `fforest_core::cas`.
//! - Never writes a witness or ledger record (main witnesses snapshots at import, §33.9).
//! - All wall-clock and monotonic reads go strictly through [`crate::clock`] (INV-CX-1, `516`).
//! - All mirror subprocesses (`curl`, `bsdtar`, `pdftotext`, Unix UID fallback) stay in this module.
//! - Protected/T3 payloads and raw HTTP response headers live ONLY under `custody/` (mode `0700`
//!   on Unix), never under `mirror/` or `staging/`.

pub mod cas;
pub mod identity;
#[cfg(unix)]
pub mod pdf;
pub mod perturb;
pub mod subexit;
#[cfg(test)]
mod week1_handoff;

pub use cas::{CasStore, IngestCasStore, PublishFault, PublishHooks};
pub use identity::{MirrorContact, decode_mirror_identity_toml, publisher_of, resolve_contact};
pub use perturb::{PerturbCase, PerturbResult, RegisteredObject, perturb_check, verify};

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::{MirrorReceipt, decode, encode};
use fforest_core::ids::{Digest32, RegistryRef, RoleId, Sha256, VerbId};
use fforest_core::refusal::{
    Locator, REF_218, REF_258, REF_267, REF_268, REF_270, REF_330, REF_526, REF_527, REF_553,
    Refusal, RefusalCode,
};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;

use crate::clock::{MonotonicTick, host_micros, mirror_bounds};

static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
const MAX_REDIRECT_HOPS: usize = 5;

const MANIFEST_ALLOWED_KEYS: [&str; 7] = [
    "source_id",
    "url",
    "release",
    "terms_sha256",
    "terms_url",
    "protected",
    "vintage_tag",
];

fn ref_at(code: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(code, loc).expect("owned refusal code with valid locator")
}

fn ref330_mirror() -> Refusal {
    Refusal::builder(
        REF_330,
        Locator::new("ingest.mirror.role_required").expect("valid locator"),
        RegistryRef::new("registries/refusals.toml#FFOREST-REF-330").expect("valid ref"),
    )
    .expect("330 builder")
    .role_required(
        RoleId::new("fforest-mirror").expect("valid role"),
        VerbId::new("data mirror").expect("valid verb"),
    )
    .expect("role_required")
    .build()
    .expect("330 refusal")
}

/// Read the calling process's effective UID without `unsafe` FFI and without consulting any
/// environment variable (B3D-WP-03-48).
///
/// Uses `/proc/self/status` (`Uid:` column 1 = euid) on Linux; falls back to `/usr/bin/id -u`
/// on Unix targets lacking procfs (e.g. macOS). Fails closed (`None`) otherwise.
pub fn current_euid() -> Option<u32> {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        return status.lines().find_map(|line| {
            let rest = line.strip_prefix("Uid:")?;
            rest.split_whitespace().nth(1)?.parse::<u32>().ok()
        });
    }
    #[cfg(unix)]
    {
        let out = Command::new("/usr/bin/id").arg("-u").output().ok()?;
        if out.status.success() {
            return String::from_utf8(out.stdout).ok()?.trim().parse::<u32>().ok();
        }
    }
    None
}

/// Verify `actual_euid == Some(expected_uid)`; otherwise refuse `FFOREST-REF-330` (exit 7).
pub fn mirror_role_check_uids(actual_euid: Option<u32>, expected_uid: u32) -> Result<(), Refusal> {
    if actual_euid == Some(expected_uid) {
        Ok(())
    } else {
        Err(ref330_mirror())
    }
}

/// Require the calling process's kernel effective UID to equal `expected_uid` (`fforest-mirror`),
/// otherwise refuse `FFOREST-REF-330` (exit 7) before any I/O (B3D-WP-03-48).
///
/// No CLI flag or environment variable can assert or override this role check.
pub fn mirror_role_check(expected_uid: u32) -> Result<(), Refusal> {
    mirror_role_check_uids(current_euid(), expected_uid)
}

/// One `[[source]]` row in a mirror / Week-1 manifest (`FMT-MIRROR-WEEK1-1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestRow {
    pub source_id: String,
    pub url: String,
    pub release: String,
    pub terms_sha256: Sha256,
    pub terms_url: Option<String>,
    /// True for T3 or statutorily confidential sources (payload lands ONLY in `custody/`).
    pub protected: bool,
}

/// Decode a `FMT-MIRROR-WEEK1-1` manifest under the strict §30.6 TOML subset.
///
/// - Constructs outside §30.6 refuse `527`.
/// - Unknown keys, duplicate `(source_id, release)`, empty required strings, or invalid
///   `terms_sha256` refuse `218`.
/// - Optional `vintage_tag != release` refuses `258`.
pub fn decode_week1_manifest_toml(bytes: &[u8]) -> Result<Vec<ManifestRow>, Refusal> {
    let doc = registry::parse("registries/m0_week1_mirror.toml", bytes)
        .map_err(|_| ref_at(REF_527, "mirror.manifest.subset"))?;
    for (k, _) in &doc.root.entries {
        if k != "source" {
            return Err(ref_at(REF_218, &format!("mirror.manifest.root.{k}")));
        }
    }
    let items: &[TomlValue] = match doc.root.get("source") {
        None => &[],
        Some(TomlValue::Array(arr)) => arr,
        Some(_) => return Err(ref_at(REF_218, "mirror.manifest.source")),
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let loc = format!("mirror.manifest.row_{idx}");
        let TomlValue::Table(t) = item else {
            return Err(ref_at(REF_218, &loc));
        };
        for (k, _) in &t.entries {
            if !MANIFEST_ALLOWED_KEYS.contains(&k.as_str()) {
                return Err(ref_at(REF_218, &format!("{loc}.{k}")));
            }
        }
        let req_str = |key: &str| -> Result<String, Refusal> {
            match t.get(key) {
                Some(TomlValue::Str(s)) if !s.trim().is_empty() => Ok(s.clone()),
                _ => Err(ref_at(REF_218, &format!("{loc}.{key}"))),
            }
        };
        let source_id = req_str("source_id")?;
        let url = req_str("url")?;
        let release = req_str("release")?;
        if let Some(val) = t.get("vintage_tag") {
            let TomlValue::Str(v) = val else {
                return Err(ref_at(REF_218, &format!("{loc}.vintage_tag")));
            };
            if v != &release {
                return Err(ref_at(REF_258, &format!("{loc}.vintage_release_mismatch")));
            }
        }
        let terms_hex = req_str("terms_sha256")?;
        let terms_sha256 = Sha256::from_hex_full(&terms_hex)
            .map_err(|_| ref_at(REF_218, &format!("{loc}.terms_sha256")))?;
        let terms_url = match t.get("terms_url") {
            None => None,
            Some(TomlValue::Str(s)) if !s.trim().is_empty() => Some(s.clone()),
            Some(_) => return Err(ref_at(REF_218, &format!("{loc}.terms_url"))),
        };
        let protected = match t.get("protected") {
            None => false,
            Some(TomlValue::Bool(b)) => *b,
            Some(_) => return Err(ref_at(REF_218, &format!("{loc}.protected"))),
        };
        if !seen.insert((source_id.clone(), release.clone())) {
            return Err(ref_at(REF_218, &format!("{loc}.duplicate_release")));
        }
        out.push(ManifestRow {
            source_id,
            url,
            release,
            terms_sha256,
            terms_url,
            protected,
        });
    }
    Ok(out)
}

/// Pinned FF-ORA oracle binary specification (version string + SHA-256 of binary bytes).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OraclePin {
    pub tool: String,
    pub path: PathBuf,
    pub expected_version: String,
    pub expected_sha256: Sha256,
}

/// Pinned oracle tool pair required for mirror captures (`curl` and `bsdtar`, §30.6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OraclePins {
    pub curl: OraclePin,
    pub bsdtar: OraclePin,
}

/// Verify both `curl` and `bsdtar` FF-ORA binary SHA-256 and version before any fetch (`REF_526`).
pub fn verify_tool_pins(
    pins: &OraclePins,
    version_probe: &dyn Fn(&OraclePin) -> Option<String>,
) -> Result<(), Refusal> {
    for pin in [&pins.curl, &pins.bsdtar] {
        let bytes = fs::read(&pin.path)
            .map_err(|_| ref_at(REF_526, &format!("mirror.oracle.missing.{}", pin.tool)))?;
        if sha256(&bytes) != pin.expected_sha256 {
            return Err(ref_at(
                REF_526,
                &format!("mirror.oracle.digest_mismatch.{}", pin.tool),
            ));
        }
        let Some(reported) = version_probe(pin) else {
            return Err(ref_at(
                REF_526,
                &format!("mirror.oracle.version_probe.{}", pin.tool),
            ));
        };
        if reported.trim() != pin.expected_version.trim()
            && !reported.contains(pin.expected_version.trim())
        {
            return Err(ref_at(
                REF_526,
                &format!("mirror.oracle.version_mismatch.{}", pin.tool),
            ));
        }
    }
    Ok(())
}

/// Live FF-ORA tool-pin check executing `<path> --version` for both pinned binaries.
pub fn verify_tool_pins_live(pins: &OraclePins) -> Result<(), Refusal> {
    verify_tool_pins(pins, &|pin| {
        let out = Command::new(&pin.path).arg("--version").output().ok()?;
        if !out.status.success() {
            return None;
        }
        String::from_utf8(out.stdout)
            .ok()
            .and_then(|s| s.lines().next().map(str::to_owned))
    })
}

/// Result of comparing fetched terms bytes against a manifest row's pinned `terms_sha256`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TermsCheck {
    Pinned,
    /// Terms changed: new terms bytes stored in `custody/` CAS at `snapshot`. Never fires KILL-DATA-03.
    Changed {
        snapshot: Digest32,
        new_sha256: Sha256,
    },
}

/// Outcome of mirroring one `(source_id, release)` row (`BD-098`, §33.8–§33.9).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaptureOutcome {
    Captured {
        receipt: MirrorReceipt,
        cas_root: Digest32,
        terms_root: Digest32,
    },
    Duplicate {
        canonical: Digest32,
    },
    Restated {
        canonical: Digest32,
        new_receipt: MirrorReceipt,
        cas_root: Digest32,
    },
    Pending {
        source_id: String,
        release: String,
        refusal: RefusalCode,
        reason: String,
        terms_change: Option<TermsCheck>,
    },
}

/// Replace every credential-bearing argv element with the exact marker `<redacted>` before
/// recording or hashing (B3D-WP-03-30).
pub fn redact_argv(argv: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(argv.len());
    let mut redact_next = false;
    let mut check_header_next = false;

    for tok in argv {
        if redact_next {
            out.push("<redacted>".to_owned());
            redact_next = false;
            continue;
        }
        if check_header_next {
            check_header_next = false;
            if is_sensitive_header(tok) {
                out.push("<redacted>".to_owned());
            } else {
                out.push(tok.clone());
            }
            continue;
        }

        let lower = tok.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "-u" | "--user"
                | "--proxy-user"
                | "-p"
                | "--password"
                | "--passwd"
                | "--token"
                | "--api-key"
                | "--apikey"
                | "--api_key"
                | "--secret"
                | "--key"
                | "--oauth2-bearer"
                | "--bearer"
                | "--pass"
        ) {
            out.push(tok.clone());
            redact_next = true;
            continue;
        }
        if matches!(lower.as_str(), "-h" | "--header") {
            out.push(tok.clone());
            check_header_next = true;
            continue;
        }
        if element_carries_credential(tok, &lower) {
            out.push("<redacted>".to_owned());
        } else {
            out.push(tok.clone());
        }
    }
    out
}

fn is_sensitive_header(val: &str) -> bool {
    let Some((name, _)) = val.split_once(':') else {
        return false;
    };
    let n = name.trim().to_ascii_lowercase();
    matches!(
        n.as_str(),
        "authorization"
            | "proxy-authorization"
            | "cookie"
            | "set-cookie"
            | "x-api-key"
            | "x-auth-token"
            | "x-access-token"
            | "api-key"
    ) || n.contains("token")
        || n.contains("secret")
        || n.contains("password")
        || n.contains("key")
}

fn is_secret_key_name(key: &str) -> bool {
    let k = key.trim().trim_start_matches('-').to_ascii_lowercase();
    matches!(
        k.as_str(),
        "u" | "user"
            | "proxy-user"
            | "token"
            | "access_token"
            | "access-token"
            | "auth"
            | "authorization"
            | "bearer"
            | "oauth2-bearer"
            | "key"
            | "api_key"
            | "api-key"
            | "apikey"
            | "secret"
            | "client_secret"
            | "client-secret"
            | "password"
            | "passwd"
            | "pwd"
            | "pass"
            | "sig"
            | "signature"
            | "credential"
            | "credentials"
            | "private_key"
            | "private-key"
    ) || k.contains("token")
        || k.contains("secret")
        || k.contains("password")
        || k.contains("passwd")
        || k.contains("apikey")
        || k.contains("api-key")
        || k.contains("api_key")
        || k.contains("bearer")
}

fn element_carries_credential(tok: &str, lower: &str) -> bool {
    // 1. Sensitive inline HTTP header (e.g. "Authorization: Bearer xyz").
    if is_sensitive_header(tok) {
        return true;
    }
    // 2. URL containing userinfo (`scheme://user:pass@host`) or secret query param.
    if let Some((_, rest)) = lower.split_once("://") {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        if authority.contains('@') {
            return true;
        }
        if let Some((_, query_and_frag)) = rest.split_once('?') {
            let query = query_and_frag.split('#').next().unwrap_or("");
            for pair in query.split('&') {
                if let Some((k, v)) = pair.split_once('=')
                    && !v.is_empty()
                    && is_secret_key_name(k)
                {
                    return true;
                }
            }
        }
        return false;
    }
    // 3. Inline `flag=value` or `key=value` where key names a credential.
    if let Some((k, _)) = tok.split_once('=')
        && is_secret_key_name(k)
    {
        return true;
    }
    false
}

/// Extract the lowercase host from an `http://` or `https://` URL (stripping userinfo and port).
pub fn extract_url_host(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    let host_port = authority.rsplit('@').next()?;
    if host_port.is_empty() {
        return None;
    }
    if let Some(after_open) = host_port.strip_prefix('[') {
        let (v6, _) = after_open.split_once(']')?;
        if v6.is_empty() {
            return None;
        }
        return Some(v6.to_ascii_lowercase());
    }
    let host = host_port.split(':').next()?;
    if host.is_empty() {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

/// Resolve a `Location` header against `current_url` for host checking.
fn resolve_redirect_url(current_url: &str, location: &str) -> Option<String> {
    let loc = location.trim();
    if loc.is_empty() {
        return None;
    }
    if loc.contains("://") {
        return Some(loc.to_owned());
    }
    let (scheme, rest) = current_url.split_once("://")?;
    if let Some(no_scheme) = loc.strip_prefix("//") {
        return Some(format!("{scheme}://{no_scheme}"));
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    if loc.starts_with('/') {
        Some(format!("{scheme}://{authority}{loc}"))
    } else {
        Some(format!("{scheme}://{authority}/{loc}"))
    }
}

/// Return `true` iff `target_url`'s host matches an entry of `allowed_hosts` **exactly**
/// (case-insensitive ASCII). Subdomains are rejected and an empty list allows zero redirects.
pub fn redirect_allowed(target_url: &str, allowed_hosts: &[String]) -> bool {
    if allowed_hosts.is_empty() {
        return false;
    }
    let Some(host) = extract_url_host(target_url) else {
        return false;
    };
    allowed_hosts.iter().any(|h| h.eq_ignore_ascii_case(&host))
}

/// Aggregate per-publisher rate limiter backed solely by [`MonotonicTick`] (`crate::clock`).
#[derive(Debug, Default)]
pub struct RateLimiter {
    last_request: BTreeMap<String, MonotonicTick>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sleep just enough so aggregate calls for `publisher` never exceed `max_requests_per_s`.
    pub fn wait(&mut self, publisher: &str, max_requests_per_s: u32) {
        let cap = if publisher.eq_ignore_ascii_case("sec") {
            max_requests_per_s.clamp(1, 10)
        } else {
            max_requests_per_s.max(1)
        };
        let min_gap = Duration::from_secs_f64(1.0 / f64::from(cap));
        let key = publisher.to_ascii_lowercase();
        let now = MonotonicTick::now();
        if let Some(prev) = self.last_request.get(&key).copied() {
            let elapsed = now.saturating_duration_since(prev);
            if elapsed < min_gap {
                std::thread::sleep(min_gap - elapsed);
            }
        }
        self.last_request.insert(key, MonotonicTick::now());
    }
}

/// One single-hop HTTP GET request (no automatic redirect following).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpRequest {
    pub url: String,
    pub user_agent: String,
    pub extra_argv: Vec<String>,
}

/// Raw single-hop HTTP response.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HttpResponse {
    pub status: u16,
    pub raw_headers: Vec<u8>,
    pub body: Vec<u8>,
    pub location: Option<String>,
    pub raw_argv: Vec<String>,
}

/// Retryable transport error mapped to `CaptureOutcome::Pending` (`REF_268`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TransportError {
    Timeout(String),
    TruncatedBody { expected: u64, actual: u64 },
    SubprocessFailed(String),
    Network(String),
}

impl TransportError {
    fn reason(&self) -> String {
        match self {
            Self::Timeout(m) => format!("timeout: {m}"),
            Self::TruncatedBody { expected, actual } => {
                format!("truncated body: expected {expected} bytes, got {actual}")
            }
            Self::SubprocessFailed(m) => format!("curl failed: {m}"),
            Self::Network(m) => format!("network error: {m}"),
        }
    }
}

/// Single-hop HTTP GET abstraction (live implementation: [`CurlTransport`]).
pub trait HttpTransport {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse, TransportError>;
}

/// Parse a header value (case-insensitive) from raw HTTP header bytes.
pub fn parse_header_value(raw_headers: &[u8], header_name: &str) -> Option<String> {
    let text = String::from_utf8_lossy(raw_headers);
    for line in text.lines() {
        let trimmed = line.trim_end_matches('\r');
        if let Some((name, val)) = trimmed.split_once(':')
            && name.trim().eq_ignore_ascii_case(header_name)
        {
            return Some(val.trim().to_owned());
        }
    }
    None
}

/// Live HTTP transport invoking the pinned FF-ORA `curl` binary with `--max-redirs 0`.
#[derive(Clone, Debug)]
pub struct CurlTransport {
    pub curl_path: PathBuf,
    pub max_time_secs: u64,
    pub scratch_dir: PathBuf,
}

impl HttpTransport for CurlTransport {
    fn get(&self, req: &HttpRequest) -> Result<HttpResponse, TransportError> {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        fs::create_dir_all(&self.scratch_dir)
            .map_err(|e| TransportError::SubprocessFailed(e.to_string()))?;
        let hdr_path = self.scratch_dir.join(format!("curl-hdr-{pid}-{seq}.bin"));
        let body_path = self.scratch_dir.join(format!("curl-body-{pid}-{seq}.bin"));

        let mut argv = vec![
            self.curl_path.display().to_string(),
            "--silent".to_owned(),
            "--show-error".to_owned(),
            "--max-redirs".to_owned(),
            "0".to_owned(),
            "--max-time".to_owned(),
            self.max_time_secs.to_string(),
            "--user-agent".to_owned(),
            req.user_agent.clone(),
            "--dump-header".to_owned(),
            hdr_path.display().to_string(),
            "--output".to_owned(),
            body_path.display().to_string(),
            "--write-out".to_owned(),
            "%{http_code}".to_owned(),
        ];
        argv.extend(req.extra_argv.iter().cloned());
        argv.push(req.url.clone());

        let output = Command::new(&self.curl_path)
            .args(&argv[1..])
            .output()
            .map_err(|e| {
                let _ = fs::remove_file(&hdr_path);
                let _ = fs::remove_file(&body_path);
                TransportError::SubprocessFailed(e.to_string())
            })?;

        let raw_headers = fs::read(&hdr_path).unwrap_or_default();
        let body = fs::read(&body_path).unwrap_or_default();
        let _ = fs::remove_file(&hdr_path);
        let _ = fs::remove_file(&body_path);

        if !output.status.success() {
            let code = output.status.code().unwrap_or(-1);
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            // curl exit 28 = operation timeout; exit 18 = partial file (truncated body).
            return match code {
                28 => Err(TransportError::Timeout(stderr)),
                18 => Err(TransportError::TruncatedBody {
                    expected: parse_header_value(&raw_headers, "content-length")
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or(body.len() as u64 + 1),
                    actual: body.len() as u64,
                }),
                _ => Err(TransportError::SubprocessFailed(format!(
                    "exit {code}: {stderr}"
                ))),
            };
        }

        let status = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<u16>()
            .map_err(|_| TransportError::SubprocessFailed("non-numeric http_code".into()))?;
        if let Some(cl_s) = parse_header_value(&raw_headers, "content-length")
            && let Ok(expected) = cl_s.parse::<u64>()
            && (body.len() as u64) != expected
            && (200..300).contains(&status)
        {
            return Err(TransportError::TruncatedBody {
                expected,
                actual: body.len() as u64,
            });
        }
        let location = parse_header_value(&raw_headers, "location");
        Ok(HttpResponse {
            status,
            raw_headers,
            body,
            location,
            raw_argv: argv,
        })
    }
}

/// Archive member hasher (members are hashed in archive order, never parsed, §30.6).
pub trait ArchiveLister {
    fn list_members(&self, body: &[u8], hint: &str) -> Result<Vec<(String, Sha256)>, Refusal>;
}

/// Detect whether `body` (or URL/name hint) looks like a ZIP or TAR archive.
pub fn looks_like_archive(body: &[u8], hint: &str) -> bool {
    if body.starts_with(b"PK\x03\x04") || body.starts_with(b"PK\x05\x06") {
        return true;
    }
    if body.len() > 262 && &body[257..262] == b"ustar" {
        return true;
    }
    let lower = hint.to_ascii_lowercase();
    lower.ends_with(".zip")
        || lower.ends_with(".tar")
        || lower.ends_with(".tar.gz")
        || lower.ends_with(".tgz")
}

/// Live archive member lister invoking the pinned FF-ORA `bsdtar` binary.
#[derive(Clone, Debug)]
pub struct BsdtarLister {
    pub bsdtar_path: PathBuf,
    pub scratch_dir: PathBuf,
}

impl ArchiveLister for BsdtarLister {
    fn list_members(&self, body: &[u8], hint: &str) -> Result<Vec<(String, Sha256)>, Refusal> {
        if !looks_like_archive(body, hint) {
            return Ok(Vec::new());
        }
        fs::create_dir_all(&self.scratch_dir)
            .map_err(|_| ref_at(REF_553, "mirror.bsdtar.mkdir"))?;
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = self
            .scratch_dir
            .join(format!("archive-{}-{seq}.bin", std::process::id()));
        fs::write(&tmp, body).map_err(|_| ref_at(REF_553, "mirror.bsdtar.write"))?;

        let list_out = Command::new(&self.bsdtar_path)
            .arg("-tf")
            .arg(&tmp)
            .output()
            .map_err(|_| {
                let _ = fs::remove_file(&tmp);
                ref_at(REF_553, "mirror.bsdtar.list")
            })?;
        if !list_out.status.success() {
            let _ = fs::remove_file(&tmp);
            return Err(ref_at(REF_218, "mirror.bsdtar.corrupt_archive"));
        }
        let listing = String::from_utf8(list_out.stdout).map_err(|_| {
            let _ = fs::remove_file(&tmp);
            ref_at(REF_218, "mirror.bsdtar.non_utf8_member")
        })?;
        let mut members = Vec::new();
        for raw_name in listing.lines() {
            let name = raw_name.trim_end_matches('\r');
            if name.is_empty() || name.ends_with('/') {
                continue;
            }
            let ext = Command::new(&self.bsdtar_path)
                .args(["-xOf"])
                .arg(&tmp)
                .arg("--")
                .arg(name)
                .output()
                .map_err(|_| {
                    let _ = fs::remove_file(&tmp);
                    ref_at(REF_553, "mirror.bsdtar.extract")
                })?;
            if !ext.status.success() {
                let _ = fs::remove_file(&tmp);
                return Err(ref_at(REF_218, "mirror.bsdtar.extract_failed"));
            }
            members.push((name.to_owned(), sha256(&ext.stdout)));
        }
        let _ = fs::remove_file(&tmp);
        Ok(members)
    }
}

/// Pure-std uncompressed (`STORE`, method 0) ZIP member lister used when reading deterministic
/// uncompressed fixture archives without invoking an external process.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoredZipLister;

impl ArchiveLister for StoredZipLister {
    fn list_members(&self, body: &[u8], _hint: &str) -> Result<Vec<(String, Sha256)>, Refusal> {
        if !body.starts_with(b"PK\x03\x04") {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos + 4 <= body.len() && &body[pos..pos + 4] == b"PK\x03\x04" {
            if pos + 30 > body.len() {
                return Err(ref_at(REF_218, "mirror.zip.truncated_header"));
            }
            let method = u16::from_le_bytes([body[pos + 8], body[pos + 9]]);
            if method != 0 {
                return Err(ref_at(REF_218, "mirror.zip.unsupported_compression"));
            }
            let comp_len = u32::from_le_bytes([
                body[pos + 18],
                body[pos + 19],
                body[pos + 20],
                body[pos + 21],
            ]) as usize;
            let name_len = u16::from_le_bytes([body[pos + 26], body[pos + 27]]) as usize;
            let extra_len = u16::from_le_bytes([body[pos + 28], body[pos + 29]]) as usize;
            let name_start = pos + 30;
            let data_start = name_start + name_len + extra_len;
            let data_end = data_start
                .checked_add(comp_len)
                .ok_or_else(|| ref_at(REF_218, "mirror.zip.length_overflow"))?;
            if data_end > body.len() {
                return Err(ref_at(REF_218, "mirror.zip.truncated_member"));
            }
            let name = std::str::from_utf8(&body[name_start..name_start + name_len])
                .map_err(|_| ref_at(REF_218, "mirror.zip.non_utf8_name"))?
                .to_owned();
            if !name.ends_with('/') {
                out.push((name, sha256(&body[data_start..data_end])));
            }
            pos = data_end;
        }
        Ok(out)
    }
}

/// Directory roots separating public `mirror/` (T1/T2 + receipts + custody locators) from
/// agent-unreadable `custody/` (mode `0700` on Unix: raw headers, T3/protected payloads, and
/// changed terms snapshots).
#[derive(Clone, Debug)]
pub struct MirrorWorkspace {
    pub mirror_dir: PathBuf,
    pub custody_dir: PathBuf,
}

impl MirrorWorkspace {
    pub fn new(mirror_dir: impl Into<PathBuf>, custody_dir: impl Into<PathBuf>) -> Self {
        Self {
            mirror_dir: mirror_dir.into(),
            custody_dir: custody_dir.into(),
        }
    }

    pub fn from_root(root: &Path) -> Self {
        Self::new(root.join("mirror"), root.join("custody"))
    }

    pub fn mirror_cas(&self) -> CasStore {
        CasStore::new(&self.mirror_dir)
    }

    pub fn custody_cas(&self) -> CasStore {
        CasStore::new(&self.custody_dir)
    }

    pub fn receipts_dir(&self) -> PathBuf {
        self.mirror_dir.join("receipts")
    }

    pub fn events_dir(&self) -> PathBuf {
        self.mirror_dir.join("events")
    }

    pub fn headers_dir(&self) -> PathBuf {
        self.custody_dir.join("headers")
    }

    pub fn terms_custody_dir(&self) -> PathBuf {
        self.custody_dir.join("terms")
    }

    pub fn canonical_receipt_path(&self, source_id: &str, release: &str) -> PathBuf {
        self.receipts_dir()
            .join(format!("{}__{}.canonical.json", safe_stem(source_id), safe_stem(release)))
    }

    pub fn custody_locator_path(&self, source_id: &str, release: &str) -> PathBuf {
        self.receipts_dir()
            .join(format!("{}__{}.custody.json", safe_stem(source_id), safe_stem(release)))
    }

    fn ensure_custody_dir(&self, dir: &Path) -> Result<(), Refusal> {
        fs::create_dir_all(&self.custody_dir)
            .map_err(|_| ref_at(REF_553, "mirror.custody.mkdir_root"))?;
        set_mode_0700(&self.custody_dir)?;
        if dir != self.custody_dir {
            fs::create_dir_all(dir).map_err(|_| ref_at(REF_553, "mirror.custody.mkdir"))?;
            set_mode_0700(dir)?;
        }
        Ok(())
    }
}

fn safe_stem(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(unix)]
fn set_mode_0700(path: &Path) -> Result<(), Refusal> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .map_err(|_| ref_at(REF_553, "mirror.custody.chmod_0700"))
}

#[cfg(not(unix))]
fn set_mode_0700(_path: &Path) -> Result<(), Refusal> {
    Ok(())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| ref_at(REF_553, "mirror.io.mkdir"))?;
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("tmp.{}.{seq}", std::process::id()));
    let mut f = File::create(&tmp).map_err(|_| ref_at(REF_553, "mirror.io.create"))?;
    f.write_all(bytes)
        .and_then(|()| f.sync_all())
        .map_err(|_| {
            let _ = fs::remove_file(&tmp);
            ref_at(REF_553, "mirror.io.write")
        })?;
    drop(f);
    fs::rename(&tmp, path).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        ref_at(REF_553, "mirror.io.rename")
    })?;
    if let Some(parent) = path.parent()
        && let Ok(d) = File::open(parent)
    {
        let _ = d.sync_all();
    }
    Ok(())
}

fn write_custody_locator(
    ws: &MirrorWorkspace,
    source_id: &str,
    release: &str,
    cas_root: Digest32,
    content_sha256: Sha256,
    headers_sha256: Sha256,
) -> Result<(), Refusal> {
    let hex = cas_root.to_string();
    let rel = format!("custody/cas/{}/{hex}", &hex[..2]);
    let val = obj([
        ("cas_root", Value::str(hex)),
        ("content_sha256", Value::str(content_sha256.to_string())),
        ("custody_rel_path", Value::str(rel)),
        ("headers_sha256", Value::str(headers_sha256.to_string())),
        ("protected", Value::Bool(true)),
        ("release", Value::str(release)),
        ("source_id", Value::str(source_id)),
    ]);
    let bytes =
        canonical::encode(&val).map_err(|_| ref_at(REF_218, "mirror.custody_locator.encode"))?;
    write_atomic(&ws.custody_locator_path(source_id, release), &bytes)
}

fn write_event(
    ws: &MirrorWorkspace,
    source_id: &str,
    release: &str,
    kind: &str,
    code: RefusalCode,
    reason: &str,
    extra: Vec<(&str, Value)>,
) -> Result<(), Refusal> {
    let mut fields = vec![
        ("kind", Value::str(kind)),
        ("reason", Value::str(reason)),
        ("refusal", Value::str(format!("FFOREST-REF-{}", code.0))),
        ("release", Value::str(release)),
        ("source_id", Value::str(source_id)),
    ];
    fields.extend(extra);
    let val = obj(fields);
    let bytes = canonical::encode(&val).map_err(|_| ref_at(REF_218, "mirror.event.encode"))?;
    let path = ws.events_dir().join(format!(
        "{}__{}.{kind}.json",
        safe_stem(source_id),
        safe_stem(release)
    ));
    write_atomic(&path, &bytes)
}

fn fetch_with_allowlisted_redirects(
    initial_url: &str,
    contact: &MirrorContact,
    user_agent: &str,
    extra_argv: &[String],
    limiter: &mut RateLimiter,
    transport: &dyn HttpTransport,
) -> Result<HttpResponse, String> {
    let mut current = initial_url.to_owned();
    for _hop in 0..=MAX_REDIRECT_HOPS {
        limiter.wait(&contact.publisher, contact.max_requests_per_s);
        let resp = transport
            .get(&HttpRequest {
                url: current.clone(),
                user_agent: user_agent.to_owned(),
                extra_argv: extra_argv.to_vec(),
            })
            .map_err(|e| e.reason())?;
        if matches!(resp.status, 301 | 302 | 303 | 307 | 308) {
            let Some(loc) = resp.location.as_deref() else {
                return Err(format!("redirect {} without Location header", resp.status));
            };
            let Some(next_url) = resolve_redirect_url(&current, loc) else {
                return Err(format!("unparseable redirect Location: {loc}"));
            };
            if !redirect_allowed(&next_url, &contact.redirect_hosts) {
                return Err(format!("unlisted redirect host for {next_url}"));
            }
            current = next_url;
            continue;
        }
        return Ok(resp);
    }
    Err(format!("exceeded {MAX_REDIRECT_HOPS} redirect hops"))
}

/// Optional per-call inputs for [`capture_with`].
pub struct CaptureDeps<'a> {
    pub expected_uid: u32,
    pub actual_euid: Option<u32>,
    pub pins: &'a OraclePins,
    pub version_probe: &'a dyn Fn(&OraclePin) -> Option<String>,
    pub transport: &'a dyn HttpTransport,
    pub lister: &'a dyn ArchiveLister,
    pub limiter: &'a mut RateLimiter,
    /// Optional extra CLI args passed to `curl` (redacted before recording/hashing).
    pub extra_argv: &'a [String],
    /// Optional inline pinned terms bytes when `row.terms_url` is `None`.
    pub inline_terms: Option<&'a [u8]>,
}

/// Execute the complete 11-step `BD-098` mirror capture procedure for one `(source_id, release)`.
///
/// - Refuses `FFOREST-REF-330` (exit 7) before any I/O when `actual_euid != Some(expected_uid)`.
/// - Returns `Ok(CaptureOutcome::Pending { refusal: REF_268, .. })` with ZERO network requests
///   when the publisher contact is missing or `user_agent` is unset.
/// - Refuses `FFOREST-REF-526` (exit 6) before any fetch when `curl` or `bsdtar` pin mismatches.
/// - Never writes a witness or ledger file.
pub fn capture_with(
    row: &ManifestRow,
    contacts: &[MirrorContact],
    ws: &MirrorWorkspace,
    deps: &mut CaptureDeps<'_>,
) -> Result<CaptureOutcome, Refusal> {
    // 0. Effective UID check BEFORE any I/O or network request (B3D-WP-03-48).
    mirror_role_check_uids(deps.actual_euid, deps.expected_uid)?;

    // 1. Resolve publisher contact (FMT-MIRROR-ID-1); missing or unset UA -> Pending/268, 0 requests.
    let Some(contact) = resolve_contact(contacts, &row.source_id) else {
        return Ok(CaptureOutcome::Pending {
            source_id: row.source_id.clone(),
            release: row.release.clone(),
            refusal: REF_268,
            reason: format!(
                "missing mirror_identity contact for publisher {}",
                publisher_of(&row.source_id)
            ),
            terms_change: None,
        });
    };
    let Some(user_agent) = contact.configured_user_agent() else {
        return Ok(CaptureOutcome::Pending {
            source_id: row.source_id.clone(),
            release: row.release.clone(),
            refusal: REF_268,
            reason: format!(
                "unset user_agent for publisher {}",
                publisher_of(&row.source_id)
            ),
            terms_change: None,
        });
    };

    // 2. Verify FF-ORA pins of `curl` and `bsdtar` before any fetch -> 526.
    verify_tool_pins(deps.pins, deps.version_probe)?;

    // 3. Stamp `lo` before request and fetch payload with rate cap + exact redirect allowlist.
    let lo = host_micros();
    let resp = match fetch_with_allowlisted_redirects(
        &row.url,
        contact,
        user_agent,
        deps.extra_argv,
        deps.limiter,
        deps.transport,
    ) {
        Ok(r) => r,
        Err(reason) => {
            write_event(
                ws,
                &row.source_id,
                &row.release,
                "pending",
                REF_268,
                &reason,
                Vec::new(),
            )?;
            return Ok(CaptureOutcome::Pending {
                source_id: row.source_id.clone(),
                release: row.release.clone(),
                refusal: REF_268,
                reason,
                terms_change: None,
            });
        }
    };

    if !(200..300).contains(&resp.status) {
        let reason = format!("http status {}", resp.status);
        write_event(
            ws,
            &row.source_id,
            &row.release,
            "pending",
            REF_268,
            &reason,
            vec![("http_status", Value::Int(i128::from(resp.status)))],
        )?;
        return Ok(CaptureOutcome::Pending {
            source_id: row.source_id.clone(),
            release: row.release.clone(),
            refusal: REF_268,
            reason,
            terms_change: None,
        });
    }

    // Store raw response headers ONLY under custody/headers/<sha256> (never in mirror/ or staging/).
    let headers_sha = sha256(&resp.raw_headers);
    let headers_dir = ws.headers_dir();
    ws.ensure_custody_dir(&headers_dir)?;
    let hdr_file = headers_dir.join(headers_sha.to_string());
    if !hdr_file.is_file() {
        write_atomic(&hdr_file, &resp.raw_headers)?;
    }

    let body_sha = sha256(&resp.body);
    let body_len = resp.body.len() as u64;

    // 4. Fetch terms bytes (INV-DATA-3, B3D-WP-03-34).
    let terms_bytes: Vec<u8> = if let Some(turl) = row.terms_url.as_deref() {
        match fetch_with_allowlisted_redirects(
            turl,
            contact,
            user_agent,
            &[],
            deps.limiter,
            deps.transport,
        ) {
            Ok(tr) if (200..300).contains(&tr.status) => tr.body,
            Ok(tr) => {
                let reason = format!("terms fetch http status {}", tr.status);
                write_event(
                    ws,
                    &row.source_id,
                    &row.release,
                    "pending",
                    REF_268,
                    &reason,
                    Vec::new(),
                )?;
                return Ok(CaptureOutcome::Pending {
                    source_id: row.source_id.clone(),
                    release: row.release.clone(),
                    refusal: REF_268,
                    reason,
                    terms_change: None,
                });
            }
            Err(reason) => {
                let msg = format!("terms fetch failed: {reason}");
                write_event(
                    ws,
                    &row.source_id,
                    &row.release,
                    "pending",
                    REF_268,
                    &msg,
                    Vec::new(),
                )?;
                return Ok(CaptureOutcome::Pending {
                    source_id: row.source_id.clone(),
                    release: row.release.clone(),
                    refusal: REF_268,
                    reason: msg,
                    terms_change: None,
                });
            }
        }
    } else if let Some(inline) = deps.inline_terms {
        inline.to_vec()
    } else {
        let reason = "no terms_url or inline terms bytes available".to_owned();
        write_event(
            ws,
            &row.source_id,
            &row.release,
            "pending",
            REF_268,
            &reason,
            Vec::new(),
        )?;
        return Ok(CaptureOutcome::Pending {
            source_id: row.source_id.clone(),
            release: row.release.clone(),
            refusal: REF_268,
            reason,
            terms_change: None,
        });
    };

    let live_terms_sha = sha256(&terms_bytes);
    if live_terms_sha != row.terms_sha256 {
        // B3D-WP-03-34: capture body into custody/ (unverified terms -> T3), record separate terms
        // snapshot, emit Pending/268 terms-change event, admit nothing, NEVER fire KILL-DATA-03.
        ws.ensure_custody_dir(&ws.custody_dir)?;
        let custody_cas = ws.custody_cas();
        let _body_custody_root = custody_cas.put_bytes(&resp.body)?;
        let terms_snapshot = custody_cas.put_bytes(&terms_bytes)?;
        let tdir = ws.terms_custody_dir();
        ws.ensure_custody_dir(&tdir)?;
        write_atomic(&tdir.join(live_terms_sha.to_string()), &terms_bytes)?;
        let reason = format!(
            "terms sha256 changed: pinned {}, observed {}",
            row.terms_sha256, live_terms_sha
        );
        write_event(
            ws,
            &row.source_id,
            &row.release,
            "terms_changed",
            REF_268,
            &reason,
            vec![
                ("kill_data_03", Value::Bool(false)),
                ("new_terms_sha256", Value::str(live_terms_sha.to_string())),
                ("pinned_terms_sha256", Value::str(row.terms_sha256.to_string())),
                ("terms_snapshot_root", Value::str(terms_snapshot.to_string())),
            ],
        )?;
        return Ok(CaptureOutcome::Pending {
            source_id: row.source_id.clone(),
            release: row.release.clone(),
            refusal: REF_268,
            reason,
            terms_change: Some(TermsCheck::Changed {
                snapshot: terms_snapshot,
                new_sha256: live_terms_sha,
            }),
        });
    }

    // 9 (early check). Duplicate release with identical content hash writes zero new CAS objects.
    let canonical_path = ws.canonical_receipt_path(&row.source_id, &row.release);
    if canonical_path.is_file() {
        let prev_bytes = fs::read(&canonical_path)
            .map_err(|_| ref_at(REF_218, "mirror.receipt.read_canonical"))?;
        let prev: MirrorReceipt = decode(&prev_bytes)?;
        let canonical_digest = CasStore::compute_root(&prev_bytes)?;
        if prev.content_sha256 == body_sha {
            return Ok(CaptureOutcome::Duplicate {
                canonical: canonical_digest,
            });
        }
        // Restated release: keep canonical receipt untouched, store new payload separately, log 270.
        let members = deps.lister.list_members(&resp.body, &row.url)?;
        let redacted_argv = redact_argv(&resp.raw_argv);
        let new_root = if row.protected {
            ws.ensure_custody_dir(&ws.custody_dir)?;
            ws.custody_cas().put_bytes(&resp.body)?
        } else {
            ws.mirror_cas().put_bytes(&resp.body)?
        };
        let hi = host_micros();
        let new_receipt = MirrorReceipt {
            source_id: row.source_id.clone(),
            tool: format!("{}:{}", deps.pins.curl.tool, deps.pins.curl.expected_version),
            argv: redacted_argv,
            http_status: resp.status,
            headers_sha256: headers_sha,
            body_bytes: body_len,
            content_sha256: body_sha,
            terms_sha256: live_terms_sha,
            members,
            retrieved: mirror_bounds(lo, hi),
        };
        new_receipt.validate()?;
        let new_bytes = encode(&new_receipt)?;
        let restated_path = ws.receipts_dir().join(format!(
            "{}__{}.restated.{body_sha}.json",
            safe_stem(&row.source_id),
            safe_stem(&row.release)
        ));
        write_atomic(&restated_path, &new_bytes)?;
        write_event(
            ws,
            &row.source_id,
            &row.release,
            &format!("restated.{body_sha}"),
            REF_270,
            "content sha256 changed for previously captured release; first canonical receipt preserved",
            vec![
                ("canonical_receipt_root", Value::str(canonical_digest.to_string())),
                ("canonical_sha256", Value::str(prev.content_sha256.to_string())),
                ("new_cas_root", Value::str(new_root.to_string())),
                ("new_sha256", Value::str(body_sha.to_string())),
            ],
        )?;
        return Ok(CaptureOutcome::Restated {
            canonical: canonical_digest,
            new_receipt,
            cas_root: new_root,
        });
    }

    // 5. Hash archive members in archive order (never parsed).
    let members = deps.lister.list_members(&resp.body, &row.url)?;

    // 6. Redact credential-bearing argv elements to exact `<redacted>` before recording/hashing.
    let redacted_argv = redact_argv(&resp.raw_argv);

    // 8. Store payload & terms in FMT-CAS-1 (protected/T3 raw bytes ONLY in custody/).
    let mirror_cas = ws.mirror_cas();
    let terms_root = mirror_cas.put_bytes(&terms_bytes)?;
    let cas_root = if row.protected {
        ws.ensure_custody_dir(&ws.custody_dir)?;
        let root = ws.custody_cas().put_bytes(&resp.body)?;
        write_custody_locator(
            ws,
            &row.source_id,
            &row.release,
            root,
            body_sha,
            headers_sha,
        )?;
        root
    } else {
        mirror_cas.put_bytes(&resp.body)?
    };

    // 7. Stamp `hi` after last byte is stored.
    let hi = host_micros();
    let receipt = MirrorReceipt {
        source_id: row.source_id.clone(),
        tool: format!("{}:{}", deps.pins.curl.tool, deps.pins.curl.expected_version),
        argv: redacted_argv,
        http_status: resp.status,
        headers_sha256: headers_sha,
        body_bytes: body_len,
        content_sha256: body_sha,
        terms_sha256: live_terms_sha,
        members,
        retrieved: mirror_bounds(lo, hi),
    };
    receipt.validate()?;
    let receipt_bytes = encode(&receipt)?;
    write_atomic(&canonical_path, &receipt_bytes)?;

    // 10. Never write a witness or ledger record.
    Ok(CaptureOutcome::Captured {
        receipt,
        cas_root,
        terms_root,
    })
}

/// Live entry point matching the `BD-098` signature using [`CurlTransport`] and [`BsdtarLister`].
pub fn capture(
    row: &ManifestRow,
    contacts: &[MirrorContact],
    ws: &MirrorWorkspace,
    tools: &OraclePins,
    expected_uid: u32,
    limiter: &mut RateLimiter,
) -> Result<CaptureOutcome, Refusal> {
    let scratch = ws.custody_dir.join("tmp");
    let transport = CurlTransport {
        curl_path: tools.curl.path.clone(),
        max_time_secs: 120,
        scratch_dir: scratch.clone(),
    };
    let lister = BsdtarLister {
        bsdtar_path: tools.bsdtar.path.clone(),
        scratch_dir: scratch,
    };
    let probe = |pin: &OraclePin| -> Option<String> {
        let out = Command::new(&pin.path).arg("--version").output().ok()?;
        if !out.status.success() {
            return None;
        }
        String::from_utf8(out.stdout)
            .ok()
            .and_then(|s| s.lines().next().map(str::to_owned))
    };
    let mut deps = CaptureDeps {
        expected_uid,
        actual_euid: current_euid(),
        pins: tools,
        version_probe: &probe,
        transport: &transport,
        lister: &lister,
        limiter,
        extra_argv: &[],
        inline_terms: None,
    };
    capture_with(row, contacts, ws, &mut deps)
}

/// Admit `BD-115` Week-1 stdlib-captured releases (`B3D-WP-03-33`):
///
/// - Reads P-8 JSON receipts under `<mirror>/week1/receipts/<source_id>__<release>.json`.
/// - Strictly verifies canonical encoding (`218` on reordered keys or non-canonical JSON).
/// - Loads T1/T2 raw bytes from `<mirror>/week1/raw/<sha256>` or protected raw bytes from
///   `<custody>/week1/raw/<sha256>` (`267` if absent, `218` on SHA-256 or length mismatch).
/// - Recomputes archive member hashes with `lister` and issues canonical receipts while
///   preserving the original Week-1 `retrieved` bounds verbatim (never re-fetches).
/// - Leaves all Week-1 files untouched as evidence.
pub fn admit_week1_with(
    ws: &MirrorWorkspace,
    lister: &dyn ArchiveLister,
) -> Result<Vec<MirrorReceipt>, Refusal> {
    let receipts_dir = ws.mirror_dir.join("week1").join("receipts");
    if !receipts_dir.is_dir() {
        return Err(ref_at(REF_267, "mirror.week1.receipts_dir_missing"));
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(&receipts_dir)
        .map_err(|_| ref_at(REF_553, "mirror.week1.read_dir"))?
        .flatten()
    {
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("json") {
            files.push(p);
        }
    }
    files.sort();

    let mirror_cas = ws.mirror_cas();
    let custody_cas = ws.custody_cas();
    let mut admitted = Vec::with_capacity(files.len());

    for path in files {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| ref_at(REF_218, "mirror.week1.filename"))?;
        let (source_id, release) = stem
            .split_once("__")
            .ok_or_else(|| ref_at(REF_218, "mirror.week1.filename_sep"))?;
        if source_id.is_empty() || release.is_empty() {
            return Err(ref_at(REF_218, "mirror.week1.filename_empty"));
        }

        let raw = fs::read(&path).map_err(|_| ref_at(REF_267, "mirror.week1.receipt_read"))?;
        let trimmed = raw.strip_suffix(b"\n").unwrap_or(&raw);
        let w1: MirrorReceipt = decode(trimmed)?;
        w1.validate()?;
        // Reject any non-canonical JSON (e.g. reordered keys, extra whitespace) with 218.
        if encode(&w1)? != trimmed {
            return Err(ref_at(REF_218, "mirror.week1.noncanonical_receipt"));
        }
        if w1.source_id != source_id {
            return Err(ref_at(REF_218, "mirror.week1.source_id_mismatch"));
        }

        let sha_hex = w1.content_sha256.to_string();
        let pub_raw = ws.mirror_dir.join("week1").join("raw").join(&sha_hex);
        let cust_raw = ws.custody_dir.join("week1").join("raw").join(&sha_hex);
        let (is_protected, body) = if pub_raw.is_file() {
            (
                false,
                fs::read(&pub_raw).map_err(|_| ref_at(REF_267, "mirror.week1.raw_read"))?,
            )
        } else if cust_raw.is_file() {
            (
                true,
                fs::read(&cust_raw).map_err(|_| ref_at(REF_267, "mirror.week1.custody_raw_read"))?,
            )
        } else {
            return Err(ref_at(REF_267, "mirror.week1.raw_missing"));
        };

        if body.len() as u64 != w1.body_bytes || sha256(&body) != w1.content_sha256 {
            return Err(ref_at(REF_218, "mirror.week1.raw_digest_mismatch"));
        }

        let members = lister.list_members(&body, source_id)?;
        let cas_root = if is_protected {
            ws.ensure_custody_dir(&ws.custody_dir)?;
            let r = custody_cas.put_bytes(&body)?;
            write_custody_locator(
                ws,
                source_id,
                release,
                r,
                w1.content_sha256,
                w1.headers_sha256,
            )?;
            r
        } else {
            mirror_cas.put_bytes(&body)?
        };
        let _ = cas_root;

        let canonical = MirrorReceipt {
            source_id: w1.source_id.clone(),
            tool: w1.tool.clone(),
            argv: redact_argv(&w1.argv),
            http_status: w1.http_status,
            headers_sha256: w1.headers_sha256,
            body_bytes: w1.body_bytes,
            content_sha256: w1.content_sha256,
            terms_sha256: w1.terms_sha256,
            members,
            // Preserve Week-1 retrieval RecordTime verbatim (B3D-WP-03-33).
            retrieved: w1.retrieved,
        };
        canonical.validate()?;
        let out_bytes = encode(&canonical)?;
        write_atomic(&ws.canonical_receipt_path(source_id, release), &out_bytes)?;
        admitted.push(canonical);
    }

    Ok(admitted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    use fforest_core::time::{ForestTime, TimeEvidence, TimeSource};

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_ws(tag: &str) -> (PathBuf, MirrorWorkspace) {
        let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "fforest-mirror-{tag}-{}-{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let ws = MirrorWorkspace::from_root(&root);
        (root, ws)
    }

    fn make_pins(root: &Path) -> OraclePins {
        let bin_dir = root.join("pins");
        fs::create_dir_all(&bin_dir).unwrap();
        let curl_p = bin_dir.join("curl");
        let tar_p = bin_dir.join("bsdtar");
        let curl_bytes = b"pinned-curl-binary-v8.9.1";
        let tar_bytes = b"pinned-bsdtar-binary-v3.7.4";
        fs::write(&curl_p, curl_bytes).unwrap();
        fs::write(&tar_p, tar_bytes).unwrap();
        OraclePins {
            curl: OraclePin {
                tool: "curl".into(),
                path: curl_p,
                expected_version: "8.9.1".into(),
                expected_sha256: sha256(curl_bytes),
            },
            bsdtar: OraclePin {
                tool: "bsdtar".into(),
                path: tar_p,
                expected_version: "3.7.4".into(),
                expected_sha256: sha256(tar_bytes),
            },
        }
    }

    fn ok_probe(pin: &OraclePin) -> Option<String> {
        Some(pin.expected_version.clone())
    }

    /// Build a minimal valid uncompressed (STORE, method 0) ZIP archive in memory.
    fn make_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        for (name, data) in entries {
            let nb = name.as_bytes();
            out.extend_from_slice(b"PK\x03\x04"); // local file header sig
            out.extend_from_slice(&20u16.to_le_bytes()); // version needed
            out.extend_from_slice(&0u16.to_le_bytes()); // flags
            out.extend_from_slice(&0u16.to_le_bytes()); // compression: STORE
            out.extend_from_slice(&0u16.to_le_bytes()); // mod time
            out.extend_from_slice(&0u16.to_le_bytes()); // mod date
            out.extend_from_slice(&0u32.to_le_bytes()); // crc32 placeholder (not needed for SHA-256 hash)
            out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // compressed size
            out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // uncompressed size
            out.extend_from_slice(&(nb.len() as u16).to_le_bytes()); // name len
            out.extend_from_slice(&0u16.to_le_bytes()); // extra len
            out.extend_from_slice(nb);
            out.extend_from_slice(data);
        }
        out.extend_from_slice(b"PK\x05\x06"); // end of central dir marker
        out.extend_from_slice(&[0u8; 18]);
        out
    }

    #[derive(Clone)]
    enum MockReply {
        Ok {
            status: u16,
            headers: Vec<u8>,
            body: Vec<u8>,
            location: Option<String>,
        },
        Err(TransportError),
    }

    struct MockTransport {
        routes: BTreeMap<String, MockReply>,
        calls: RefCell<Vec<(String, String, MonotonicTick)>>,
    }

    impl MockTransport {
        fn new() -> Self {
            Self {
                routes: BTreeMap::new(),
                calls: RefCell::new(Vec::new()),
            }
        }

        fn add_ok(&mut self, url: &str, headers: &[u8], body: &[u8]) {
            self.routes.insert(
                url.to_owned(),
                MockReply::Ok {
                    status: 200,
                    headers: headers.to_vec(),
                    body: body.to_vec(),
                    location: None,
                },
            );
        }

        fn add_status(&mut self, url: &str, status: u16, location: Option<&str>) {
            let hdr = match location {
                Some(l) => format!("HTTP/1.1 {status}\r\nLocation: {l}\r\n\r\n").into_bytes(),
                None => format!("HTTP/1.1 {status}\r\n\r\n").into_bytes(),
            };
            self.routes.insert(
                url.to_owned(),
                MockReply::Ok {
                    status,
                    headers: hdr,
                    body: Vec::new(),
                    location: location.map(str::to_owned),
                },
            );
        }

        fn add_err(&mut self, url: &str, err: TransportError) {
            self.routes.insert(url.to_owned(), MockReply::Err(err));
        }

        fn call_count(&self) -> usize {
            self.calls.borrow().len()
        }
    }

    impl HttpTransport for MockTransport {
        fn get(&self, req: &HttpRequest) -> Result<HttpResponse, TransportError> {
            self.calls
                .borrow_mut()
                .push((req.url.clone(), req.user_agent.clone(), MonotonicTick::now()));
            let mut argv = vec![
                "curl".to_owned(),
                "--user-agent".to_owned(),
                req.user_agent.clone(),
            ];
            argv.extend(req.extra_argv.iter().cloned());
            argv.push(req.url.clone());
            match self.routes.get(&req.url).cloned() {
                Some(MockReply::Ok {
                    status,
                    headers,
                    body,
                    location,
                }) => Ok(HttpResponse {
                    status,
                    raw_headers: headers,
                    body,
                    location,
                    raw_argv: argv,
                }),
                Some(MockReply::Err(e)) => Err(e),
                None => Ok(HttpResponse {
                    status: 404,
                    raw_headers: b"HTTP/1.1 404 Not Found\r\n\r\n".to_vec(),
                    body: Vec::new(),
                    location: None,
                    raw_argv: argv,
                }),
            }
        }
    }

    fn dir_contains_bytes(dir: &Path, needle: &[u8]) -> bool {
        if !dir.exists() || needle.is_empty() {
            return false;
        }
        let mut stack = vec![dir.to_path_buf()];
        while let Some(cur) = stack.pop() {
            let Ok(rd) = fs::read_dir(&cur) else {
                continue;
            };
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.is_file()
                    && let Ok(bytes) = fs::read(&p)
                    && bytes.windows(needle.len()).any(|w| w == needle)
                {
                    return true;
                }
            }
        }
        false
    }

    fn sample_contact(publisher: &str, rate: u32, redirects: &[&str]) -> MirrorContact {
        MirrorContact {
            publisher: publisher.into(),
            user_agent: Some(format!("FrankenForestryTest/1.0 ({publisher}@example.org)")),
            redirect_hosts: redirects.iter().map(|s| (*s).to_owned()).collect(),
            max_requests_per_s: rate,
        }
    }

    fn sample_row(source_id: &str, url: &str, terms: &[u8], protected: bool) -> ManifestRow {
        ManifestRow {
            source_id: source_id.into(),
            url: url.into(),
            release: "2026q1".into(),
            terms_sha256: sha256(terms),
            terms_url: Some("https://data.example.gov/terms.txt".into()),
            protected,
        }
    }

    #[test]
    fn committed_week1_manifest_parses() {
        const RAW: &[u8] = include_bytes!("../../../../registries/m0_week1_mirror.toml");
        let rows = decode_week1_manifest_toml(RAW).expect("committed m0_week1_mirror.toml");
        assert!(rows.is_empty());
    }

    #[test]
    fn missing_contact_pending_268() {
        let (root, ws) = temp_ws("missing-contact");
        let pins = make_pins(&root);
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/file.csv", b"HTTP/1.1 200\r\n", b"a,b\n");
        let row = sample_row("usfs.fia.tx", "https://data.example.gov/file.csv", b"pd", false);
        let mut limiter = RateLimiter::new();

        // 1. Completely missing contact.
        let mut deps = CaptureDeps {
            expected_uid: 999,
            actual_euid: Some(999),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let out = capture_with(&row, &[], &ws, &mut deps).unwrap();
        assert!(matches!(out, CaptureOutcome::Pending { refusal, .. } if refusal == REF_268));
        assert_eq!(transport.call_count(), 0);

        // 2. Contact row present but `user_agent: None` (owner-unset).
        let unset = MirrorContact {
            publisher: "usfs".into(),
            user_agent: None,
            redirect_hosts: vec![],
            max_requests_per_s: 1,
        };
        let out2 = capture_with(&row, &[unset], &ws, &mut deps).unwrap();
        assert!(matches!(out2, CaptureOutcome::Pending { refusal, .. } if refusal == REF_268));
        assert_eq!(transport.call_count(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn http_404_pending_268() {
        let (root, ws) = temp_ws("404");
        let pins = make_pins(&root);
        let mut transport = MockTransport::new();
        transport.add_status("https://data.example.gov/missing.zip", 404, None);
        let contacts = [sample_contact("usfs", 100, &[])];
        let row = sample_row("usfs.fia.tx", "https://data.example.gov/missing.zip", b"pd", false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 500,
            actual_euid: Some(500),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let out = capture_with(&row, &contacts, &ws, &mut deps).unwrap();
        assert!(matches!(out, CaptureOutcome::Pending { refusal, .. } if refusal == REF_268));
        assert_eq!(ws.mirror_cas().object_count(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn timeout_pending_268() {
        let (root, ws) = temp_ws("timeout");
        let pins = make_pins(&root);
        let mut transport = MockTransport::new();
        transport.add_err(
            "https://data.example.gov/slow.zip",
            TransportError::Timeout("curl exit 28".into()),
        );
        let contacts = [sample_contact("usfs", 100, &[])];
        let row = sample_row("usfs.fia.tx", "https://data.example.gov/slow.zip", b"pd", false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 500,
            actual_euid: Some(500),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let out = capture_with(&row, &contacts, &ws, &mut deps).unwrap();
        assert!(matches!(out, CaptureOutcome::Pending { refusal, .. } if refusal == REF_268));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn truncated_body_pending_268() {
        let (root, ws) = temp_ws("trunc");
        let pins = make_pins(&root);
        let mut transport = MockTransport::new();
        transport.add_err(
            "https://data.example.gov/trunc.zip",
            TransportError::TruncatedBody {
                expected: 1000,
                actual: 42,
            },
        );
        let contacts = [sample_contact("usfs", 100, &[])];
        let row = sample_row("usfs.fia.tx", "https://data.example.gov/trunc.zip", b"pd", false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 500,
            actual_euid: Some(500),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let out = capture_with(&row, &contacts, &ws, &mut deps).unwrap();
        assert!(matches!(out, CaptureOutcome::Pending { refusal, .. } if refusal == REF_268));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tool_pin_mismatch_526() {
        let (root, ws) = temp_ws("pin-526");
        let mut bad_pins = make_pins(&root);
        bad_pins.curl.expected_sha256 = Sha256([0xde; 32]);
        let transport = MockTransport::new();
        let contacts = [sample_contact("usfs", 100, &[])];
        let row = sample_row("usfs.fia.tx", "https://data.example.gov/a.zip", b"pd", false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 500,
            actual_euid: Some(500),
            pins: &bad_pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let err = capture_with(&row, &contacts, &ws, &mut deps).unwrap_err();
        assert_eq!(err.code(), REF_526);
        assert_eq!(err.exit().0, 6);
        assert_eq!(transport.call_count(), 0);

        // Also check bsdtar version mismatch refuses 526 before fetching.
        let good_pins = make_pins(&root);
        let bad_probe = |p: &OraclePin| {
            if p.tool == "bsdtar" {
                Some("9.9.9".to_owned())
            } else {
                Some(p.expected_version.clone())
            }
        };
        let mut deps2 = CaptureDeps {
            expected_uid: 500,
            actual_euid: Some(500),
            pins: &good_pins,
            version_probe: &bad_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        assert_eq!(
            capture_with(&row, &contacts, &ws, &mut deps2).unwrap_err().code(),
            REF_526
        );
        assert_eq!(transport.call_count(), 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn distinct_digests() {
        let (root, ws) = temp_ws("distinct");
        let pins = make_pins(&root);
        let zip = make_stored_zip(&[("data.csv", b"col1,col2\n10,20\n")]);
        let terms = b"public domain notice";
        let headers = b"HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\n\r\n";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/pkg.zip", headers, &zip);
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.fia.tx", "https://data.example.gov/pkg.zip", terms, false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 500,
            actual_euid: Some(500),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let CaptureOutcome::Captured {
            receipt,
            cas_root,
            terms_root,
        } = capture_with(&row, &contacts, &ws, &mut deps).unwrap()
        else {
            panic!("expected Captured");
        };
        // Four distinct digest values (compared strictly as rendered hex strings so Sha256 and
        // Digest32 remain distinct Rust types).
        let mut seen = BTreeSet::new();
        assert!(seen.insert(receipt.headers_sha256.to_string()));
        assert!(seen.insert(receipt.content_sha256.to_string()));
        assert!(seen.insert(receipt.members[0].1.to_string()));
        assert!(seen.insert(cas_root.to_string()));
        assert!(seen.insert(receipt.terms_sha256.to_string()));
        assert!(seen.insert(terms_root.to_string()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn member_hashes_match() {
        let (root, ws) = temp_ws("members");
        let pins = make_pins(&root);
        let m1 = b"plot,ba\n1,85\n";
        let m2 = b"species,code\nloblolly,131\n";
        let zip = make_stored_zip(&[("b_second.csv", m2), ("a_first.csv", m1)]);
        let terms = b"usfs public domain";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/fia.zip", b"HTTP/1.1 200\r\n\r\n", &zip);
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.fia.tx", "https://data.example.gov/fia.zip", terms, false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let CaptureOutcome::Captured { receipt, .. } =
            capture_with(&row, &contacts, &ws, &mut deps).unwrap()
        else {
            panic!("expected Captured");
        };
        // Archive order preserved; member hashes equal independently computed SHA-256.
        assert_eq!(
            receipt.members,
            vec![
                ("b_second.csv".to_owned(), sha256(m2)),
                ("a_first.csv".to_owned(), sha256(m1)),
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn duplicate_dedupes() {
        let (root, ws) = temp_ws("dedupe");
        let pins = make_pins(&root);
        let body = b"quarterly stumpage price 2026Q1";
        let terms = b"public domain";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/q1.csv", b"HTTP/1.1 200\r\n\r\n", body);
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("ldaf", 1000, &[])];
        let row = sample_row("ldaf.quarterly", "https://data.example.gov/q1.csv", terms, false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let first = capture_with(&row, &contacts, &ws, &mut deps).unwrap();
        assert!(matches!(first, CaptureOutcome::Captured { .. }));
        let objs_after_first = ws.mirror_cas().object_count();
        let canonical_raw = fs::read(ws.canonical_receipt_path(&row.source_id, &row.release)).unwrap();
        let expected_canonical = CasStore::compute_root(&canonical_raw).unwrap();

        let second = capture_with(&row, &contacts, &ws, &mut deps).unwrap();
        assert_eq!(
            second,
            CaptureOutcome::Duplicate {
                canonical: expected_canonical
            }
        );
        assert_eq!(ws.mirror_cas().object_count(), objs_after_first);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn restated_270_preserves_first() {
        let (root, ws) = temp_ws("restated");
        let pins = make_pins(&root);
        let v1 = b"ldaf 2026q1 original = 32.10";
        let v2 = b"ldaf 2026q1 revised  = 23.11";
        let terms = b"public domain";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/q1.csv", b"HTTP/1.1 200\r\n\r\n", v1);
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("ldaf", 1000, &[])];
        let row = sample_row("ldaf.quarterly", "https://data.example.gov/q1.csv", terms, false);
        let mut limiter = RateLimiter::new();

        let first_root = {
            let mut deps = CaptureDeps {
                expected_uid: 1,
                actual_euid: Some(1),
                pins: &pins,
                version_probe: &ok_probe,
                transport: &transport,
                lister: &StoredZipLister,
                limiter: &mut limiter,
                extra_argv: &[],
                inline_terms: None,
            };
            match capture_with(&row, &contacts, &ws, &mut deps).unwrap() {
                CaptureOutcome::Captured { cas_root, .. } => cas_root,
                other => panic!("expected Captured, got {other:?}"),
            }
        };
        let canonical_before =
            fs::read(ws.canonical_receipt_path(&row.source_id, &row.release)).unwrap();

        // Publisher retroactively modifies the same release URL.
        transport.add_ok("https://data.example.gov/q1.csv", b"HTTP/1.1 200\r\n\r\n", v2);
        let mut deps2 = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let CaptureOutcome::Restated {
            canonical,
            new_receipt,
            cas_root: second_root,
        } = capture_with(&row, &contacts, &ws, &mut deps2).unwrap()
        else {
            panic!("expected Restated");
        };
        assert_eq!(canonical, CasStore::compute_root(&canonical_before).unwrap());
        assert_ne!(first_root, second_root);
        assert_eq!(new_receipt.content_sha256, sha256(v2));
        // Canonical first receipt is byte-identical.
        let canonical_after =
            fs::read(ws.canonical_receipt_path(&row.source_id, &row.release)).unwrap();
        assert_eq!(canonical_before, canonical_after);
        // Both payloads exist independently in CAS.
        assert_eq!(ws.mirror_cas().get_bytes(first_root, 1024).unwrap(), v1);
        assert_eq!(ws.mirror_cas().get_bytes(second_root, 1024).unwrap(), v2);
        // Restatement event records FFOREST-REF-270.
        let ev = ws
            .events_dir()
            .join(format!("ldaf.quarterly__2026q1.restated.{}.json", sha256(v2)));
        let ev_text = fs::read_to_string(ev).unwrap();
        assert!(ev_text.contains("FFOREST-REF-270"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn record_time_bounds() {
        let (root, ws) = temp_ws("time-bounds");
        let pins = make_pins(&root);
        let terms = b"pd";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/a.txt", b"HTTP/1.1 200\r\n\r\n", b"ok");
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.fia", "https://data.example.gov/a.txt", terms, false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let CaptureOutcome::Captured { receipt, .. } =
            capture_with(&row, &contacts, &ws, &mut deps).unwrap()
        else {
            panic!("expected Captured");
        };
        assert!(receipt.retrieved.lo.as_micros() <= receipt.retrieved.hi.as_micros());
        assert!(receipt.retrieved.lo.as_micros() > 0);
        assert_eq!(receipt.retrieved.evidence.source, TimeSource::Mirror);
        assert!(receipt.retrieved.evidence.receipt.is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn argv_redacted() {
        let (root, ws) = temp_ws("redact");
        let pins = make_pins(&root);
        let terms = b"pd";
        let secret_tok = "tok_live_ULTRASECRET_991";
        let secret_key = "key_SECRET_442";
        let secret_pw = "hunter2_SUPERSECRET";
        let mut transport = MockTransport::new();
        transport.add_ok(
            "https://data.example.gov/feed.csv",
            b"HTTP/1.1 200\r\n\r\n",
            b"x\n",
        );
        transport.add_ok(
            "https://data.example.gov/terms.txt",
            b"HTTP/1.1 200\r\n\r\n",
            terms,
        );
        let contacts = [sample_contact("census", 1000, &[])];
        let row = sample_row("census.cbp", "https://data.example.gov/feed.csv", terms, false);
        let extra = vec![
            "-H".to_owned(),
            format!("Authorization: Bearer {secret_tok}"),
            format!("--api-key={secret_key}"),
            "--password".to_owned(),
            secret_pw.to_owned(),
            format!("https://alice:{secret_pw}@data.example.gov/alt"),
            format!("https://data.example.gov/q?api_key={secret_key}&year=2026"),
        ];
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &extra,
            inline_terms: None,
        };
        let CaptureOutcome::Captured { receipt, .. } =
            capture_with(&row, &contacts, &ws, &mut deps).unwrap()
        else {
            panic!("expected Captured");
        };
        // Every credential-carrying element became the exact string "<redacted>".
        assert_eq!(
            receipt.argv.iter().filter(|a| a.as_str() == "<redacted>").count(),
            5
        );
        let raw_receipt =
            fs::read(ws.canonical_receipt_path(&row.source_id, &row.release)).unwrap();
        for secret in [secret_tok, secret_key, secret_pw] {
            assert!(!raw_receipt.windows(secret.len()).any(|w| w == secret.as_bytes()));
            assert!(receipt.argv.iter().all(|a| !a.contains(secret)));
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn redirect_allowlist() {
        let (root, ws) = temp_ws("redirect");
        let pins = make_pins(&root);
        let terms = b"pd";
        let mut transport = MockTransport::new();
        transport.add_status(
            "https://origin.gov/start",
            302,
            Some("https://cdn.example.gov/final.csv"),
        );
        transport.add_ok(
            "https://cdn.example.gov/final.csv",
            b"HTTP/1.1 200\r\n\r\n",
            b"ok",
        );
        transport.add_status(
            "https://origin.gov/sub",
            302,
            Some("https://sub.cdn.example.gov/final.csv"),
        );
        transport.add_ok(
            "https://sub.cdn.example.gov/final.csv",
            b"HTTP/1.1 200\r\n\r\n",
            b"nope",
        );
        transport.add_ok(
            "https://data.example.gov/terms.txt",
            b"HTTP/1.1 200\r\n\r\n",
            terms,
        );
        let mut limiter = RateLimiter::new();

        // 1. Empty redirect_hosts follows NO redirect -> Pending/268, zero bytes stored.
        let c_empty = [sample_contact("usfs", 1000, &[])];
        let r_start = sample_row("usfs.fia", "https://origin.gov/start", terms, false);
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let o1 = capture_with(&r_start, &c_empty, &ws, &mut deps).unwrap();
        assert!(matches!(o1, CaptureOutcome::Pending { refusal, .. } if refusal == REF_268));
        assert_eq!(ws.mirror_cas().object_count(), 0);

        // 2. Subdomain of an allowlisted host is REJECTED -> Pending/268, zero bytes stored.
        let c_exact = [sample_contact("usfs", 1000, &["cdn.example.gov"])];
        let r_sub = sample_row("usfs.fia", "https://origin.gov/sub", terms, false);
        let o2 = capture_with(&r_sub, &c_exact, &ws, &mut deps).unwrap();
        assert!(matches!(o2, CaptureOutcome::Pending { refusal, .. } if refusal == REF_268));
        assert_eq!(ws.mirror_cas().object_count(), 0);

        // 3. Exact allowlisted host IS followed -> Captured.
        let o3 = capture_with(&r_start, &c_exact, &ws, &mut deps).unwrap();
        assert!(matches!(o3, CaptureOutcome::Captured { .. }));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rate_cap() {
        let (root, ws) = temp_ws("rate-cap");
        let pins = make_pins(&root);
        let terms = b"pd";
        let mut transport = MockTransport::new();
        transport.add_ok("https://pub.gov/1", b"HTTP/1.1 200\r\n\r\n", b"1");
        transport.add_ok("https://pub.gov/2", b"HTTP/1.1 200\r\n\r\n", b"2");
        transport.add_ok("https://sec.gov/10k", b"HTTP/1.1 200\r\n\r\n", b"10k");
        transport.add_ok("https://sec.gov/10q", b"HTTP/1.1 200\r\n\r\n", b"10q");
        transport.add_ok("https://sec.gov/8k", b"HTTP/1.1 200\r\n\r\n", b"8k");
        transport.add_ok("https://sec.gov/def14a", b"HTTP/1.1 200\r\n\r\n", b"def");

        // Unset max_requests_per_s defaults to 1/s (decoded through identity parser).
        let raw_id = b"[[contact]]\npublisher = \"ldaf\"\nuser_agent = \"Test/1.0\"\n\n[[contact]]\npublisher = \"sec\"\nuser_agent = \"Test/1.0\"\nmax_requests_per_s = 10\n";
        let contacts = decode_mirror_identity_toml(raw_id).unwrap();
        assert_eq!(contacts[0].max_requests_per_s, 1);
        assert_eq!(contacts[1].max_requests_per_s, 10);

        let mut limiter = RateLimiter::new();
        let r1 = ManifestRow {
            source_id: "ldaf.a".into(),
            url: "https://pub.gov/1".into(),
            release: "2026q1".into(),
            terms_sha256: sha256(terms),
            terms_url: None,
            protected: false,
        };
        let r2 = ManifestRow {
            source_id: "ldaf.b".into(),
            url: "https://pub.gov/2".into(),
            release: "2026q1".into(),
            terms_sha256: sha256(terms),
            terms_url: None,
            protected: false,
        };
        for r in [&r1, &r2] {
            let mut deps = CaptureDeps {
                expected_uid: 1,
                actual_euid: Some(1),
                pins: &pins,
                version_probe: &ok_probe,
                transport: &transport,
                lister: &StoredZipLister,
                limiter: &mut limiter,
                extra_argv: &[],
                inline_terms: Some(terms),
            };
            assert!(matches!(
                capture_with(r, &contacts, &ws, &mut deps).unwrap(),
                CaptureOutcome::Captured { .. }
            ));
        }

        // SEC aggregate <= 10/s across 4 distinct source_ids of publisher `sec`.
        for (sid, url) in [
            ("sec.form10k", "https://sec.gov/10k"),
            ("sec.form10q", "https://sec.gov/10q"),
            ("sec.form8k", "https://sec.gov/8k"),
            ("sec.def14a", "https://sec.gov/def14a"),
        ] {
            let r = ManifestRow {
                source_id: sid.into(),
                url: url.into(),
                release: "2026q1".into(),
                terms_sha256: sha256(terms),
                terms_url: None,
                protected: false,
            };
            let mut deps = CaptureDeps {
                expected_uid: 1,
                actual_euid: Some(1),
                pins: &pins,
                version_probe: &ok_probe,
                transport: &transport,
                lister: &StoredZipLister,
                limiter: &mut limiter,
                extra_argv: &[],
                inline_terms: Some(terms),
            };
            assert!(matches!(
                capture_with(&r, &contacts, &ws, &mut deps).unwrap(),
                CaptureOutcome::Captured { .. }
            ));
        }

        let calls = transport.calls.borrow();
        let ldaf_gap = calls[1].2.saturating_duration_since(calls[0].2);
        assert!(
            ldaf_gap >= Duration::from_millis(950),
            "default 1 req/s violated: {ldaf_gap:?}"
        );
        for pair in calls[2..6].windows(2) {
            let gap = pair[1].2.saturating_duration_since(pair[0].2);
            assert!(
                gap >= Duration::from_millis(90),
                "SEC 10 req/s aggregate violated: {gap:?}"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn headers_in_custody() {
        let (root, ws) = temp_ws("headers-custody");
        let pins = make_pins(&root);
        let terms = b"pd";
        let secret_hdr = b"HTTP/1.1 200 OK\r\nSet-Cookie: session=SENSITIVE_HDR_MARKER\r\n\r\n";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/f.csv", secret_hdr, b"public-body");
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.fia", "https://data.example.gov/f.csv", terms, false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let CaptureOutcome::Captured { receipt, .. } =
            capture_with(&row, &contacts, &ws, &mut deps).unwrap()
        else {
            panic!("expected Captured");
        };
        let hdr_file = ws.headers_dir().join(receipt.headers_sha256.to_string());
        let stored_hdr = fs::read(&hdr_file).unwrap();
        assert_eq!(stored_hdr, secret_hdr);
        assert_eq!(sha256(&stored_hdr), receipt.headers_sha256);
        assert!(!dir_contains_bytes(&ws.mirror_dir, b"SENSITIVE_HDR_MARKER"));
        assert!(!dir_contains_bytes(&root.join("staging"), b"SENSITIVE_HDR_MARKER"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&ws.custody_dir).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn protected_to_custody() {
        let (root, ws) = temp_ws("protected-custody");
        let pins = make_pins(&root);
        let terms = b"restricted terms";
        let secret_payload = b"CONFIDENTIAL_T3_MILL_RECEIPT_BYTES_8841";
        let mut transport = MockTransport::new();
        transport.add_ok(
            "https://data.example.gov/tpo.csv",
            b"HTTP/1.1 200\r\n\r\n",
            secret_payload,
        );
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.tpo.tx", "https://data.example.gov/tpo.csv", terms, true);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let CaptureOutcome::Captured { cas_root, .. } =
            capture_with(&row, &contacts, &ws, &mut deps).unwrap()
        else {
            panic!("expected Captured");
        };
        // Payload is strictly in custody/, never anywhere under mirror/.
        assert_eq!(
            ws.custody_cas().get_bytes(cas_root, 1024).unwrap(),
            secret_payload
        );
        assert!(!ws.mirror_cas().has_object(&cas_root));
        assert!(!dir_contains_bytes(&ws.mirror_dir, secret_payload));
        assert!(ws.canonical_receipt_path(&row.source_id, &row.release).is_file());
        let loc_text = fs::read_to_string(ws.custody_locator_path(&row.source_id, &row.release)).unwrap();
        assert!(loc_text.contains(&cas_root.to_string()));
        assert!(loc_text.contains("\"protected\":true"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn terms_changed_pending() {
        let (root, ws) = temp_ws("terms-changed");
        let pins = make_pins(&root);
        let old_terms = b"terms v1 public domain";
        let new_terms = b"terms v2 amended attribution clause";
        let body = b"at-risk release bytes preserved in custody";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/rel.csv", b"HTTP/1.1 200\r\n\r\n", body);
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", new_terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.fia", "https://data.example.gov/rel.csv", old_terms, false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        let CaptureOutcome::Pending {
            refusal,
            terms_change,
            ..
        } = capture_with(&row, &contacts, &ws, &mut deps).unwrap()
        else {
            panic!("expected Pending");
        };
        assert_eq!(refusal, REF_268);
        let Some(TermsCheck::Changed {
            snapshot,
            new_sha256,
        }) = terms_change
        else {
            panic!("expected TermsCheck::Changed");
        };
        assert_eq!(new_sha256, sha256(new_terms));
        // Both body and new terms snapshot captured safely in custody/.
        assert_eq!(ws.custody_cas().get_bytes(snapshot, 1024).unwrap(), new_terms);
        let body_root = CasStore::compute_root(body).unwrap();
        assert_eq!(ws.custody_cas().get_bytes(body_root, 1024).unwrap(), body);
        // Nothing admitted to mirror/.
        assert_eq!(ws.mirror_cas().object_count(), 0);
        assert!(!ws.canonical_receipt_path(&row.source_id, &row.release).exists());
        // Event records terms_changed with kill_data_03 = false (no KILL-DATA-03).
        let ev = fs::read_to_string(ws.events_dir().join("usfs.fia__2026q1.terms_changed.json")).unwrap();
        assert!(ev.contains("\"kill_data_03\":false"));
        assert!(ev.contains("FFOREST-REF-268"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn week1_admission() {
        let (root, ws) = temp_ws("week1");
        let w1_rcpts = ws.mirror_dir.join("week1").join("receipts");
        let w1_pub = ws.mirror_dir.join("week1").join("raw");
        let w1_cust = ws.custody_dir.join("week1").join("raw");
        fs::create_dir_all(&w1_rcpts).unwrap();
        fs::create_dir_all(&w1_pub).unwrap();
        fs::create_dir_all(&w1_cust).unwrap();

        let member_bytes = b"county,vol\n48005,1234\n";
        let zip = make_stored_zip(&[("tx_vol.csv", member_bytes)]);
        let zip_sha = sha256(&zip);
        let prot = b"WEEK1_PROTECTED_T3_PAYLOAD";
        let prot_sha = sha256(prot);
        let t_lo = ForestTime::from_micros(1_760_000_000_000_000);
        let t_hi = ForestTime::from_micros(1_760_000_005_000_000);
        let w1_bounds = fforest_core::time::RecordTime {
            lo: t_lo,
            hi: t_hi,
            evidence: TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        };

        let r_pub = MirrorReceipt {
            source_id: "usfs.fia.tx".into(),
            tool: "python3-stdlib:3.12".into(),
            argv: vec!["fetch.py".into()],
            http_status: 200,
            headers_sha256: sha256(b"hdr1"),
            body_bytes: zip.len() as u64,
            content_sha256: zip_sha,
            terms_sha256: sha256(b"terms1"),
            members: Vec::new(),
            retrieved: w1_bounds,
        };
        let r_prot = MirrorReceipt {
            source_id: "usfs.tpo.tx".into(),
            tool: "python3-stdlib:3.12".into(),
            argv: vec!["fetch.py".into()],
            http_status: 200,
            headers_sha256: sha256(b"hdr2"),
            body_bytes: prot.len() as u64,
            content_sha256: prot_sha,
            terms_sha256: sha256(b"terms2"),
            members: Vec::new(),
            retrieved: w1_bounds,
        };
        let p_pub_rcpt = w1_rcpts.join("usfs.fia.tx__2026w1.json");
        let p_prot_rcpt = w1_rcpts.join("usfs.tpo.tx__2026w1.json");
        let pub_rcpt_bytes = encode(&r_pub).unwrap();
        let prot_rcpt_bytes = encode(&r_prot).unwrap();
        fs::write(&p_pub_rcpt, &pub_rcpt_bytes).unwrap();
        fs::write(&p_prot_rcpt, &prot_rcpt_bytes).unwrap();
        fs::write(w1_pub.join(zip_sha.to_string()), &zip).unwrap();
        fs::write(w1_cust.join(prot_sha.to_string()), prot).unwrap();

        let admitted = admit_week1_with(&ws, &StoredZipLister).unwrap();
        assert_eq!(admitted.len(), 2);
        assert_eq!(admitted[0].retrieved, w1_bounds);
        assert_eq!(
            admitted[0].members,
            vec![("tx_vol.csv".to_owned(), sha256(member_bytes))]
        );
        assert_eq!(admitted[1].retrieved, w1_bounds);
        // Protected payload landed ONLY in custody/ CAS, never under mirror/cas or mirror/receipts.
        assert!(!dir_contains_bytes(&ws.mirror_dir.join("cas"), prot));
        assert!(!dir_contains_bytes(&ws.receipts_dir(), prot));
        assert!(ws.custody_locator_path("usfs.tpo.tx", "2026w1").is_file());
        // Week-1 source files stayed byte-identical as evidence.
        assert_eq!(fs::read(&p_pub_rcpt).unwrap(), pub_rcpt_bytes);
        assert_eq!(fs::read(&p_prot_rcpt).unwrap(), prot_rcpt_bytes);
        assert_eq!(fs::read(w1_pub.join(zip_sha.to_string())).unwrap(), zip);

        // Reordered JSON keys refuse 218.
        let noncanon = format!(
            "{{\"tool\":\"x\",\"argv\":[],\"body_bytes\":{},\"content_sha256\":\"{}\",\"headers_sha256\":\"{}\",\"http_status\":200,\"members\":[],\"retrieved\":{{\"evidence\":{{\"receipt\":null,\"source\":\"Mirror\"}},\"hi\":{},\"lo\":{}}},\"source_id\":\"usfs.fia.tx\",\"terms_sha256\":\"{}\"}}",
            zip.len(),
            zip_sha,
            sha256(b"hdr1"),
            t_hi.as_micros(),
            t_lo.as_micros(),
            sha256(b"terms1"),
        );
        fs::write(&p_pub_rcpt, noncanon.as_bytes()).unwrap();
        assert_eq!(
            admit_week1_with(&ws, &StoredZipLister).unwrap_err().code(),
            REF_218
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn role_by_euid() {
        let (root, ws) = temp_ws("role-euid");
        let pins = make_pins(&root);
        let terms = b"pd";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/a.csv", b"HTTP/1.1 200\r\n\r\n", b"a");
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.fia", "https://data.example.gov/a.csv", terms, false);
        let mut limiter = RateLimiter::new();

        // Wrong injected expected uid -> REF_330 (exit 7), zero I/O, zero requests.
        let mut deps_bad = CaptureDeps {
            expected_uid: 4242,
            actual_euid: Some(1000),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &["--role=fforest-mirror".into()],
            inline_terms: None,
        };
        let err = capture_with(&row, &contacts, &ws, &mut deps_bad).unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
        assert_eq!(transport.call_count(), 0);
        assert!(!ws.mirror_dir.exists());
        assert!(!ws.custody_dir.exists());

        // Real kernel euid check also rejects a mismatched expected uid and accepts current euid.
        if let Some(me) = current_euid() {
            assert_eq!(mirror_role_check(me.wrapping_add(1)).unwrap_err().code(), REF_330);
            assert!(mirror_role_check(me).is_ok());
        }

        // Matching uids proceed cleanly.
        let mut deps_ok = CaptureDeps {
            expected_uid: 4242,
            actual_euid: Some(4242),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        assert!(matches!(
            capture_with(&row, &contacts, &ws, &mut deps_ok).unwrap(),
            CaptureOutcome::Captured { .. }
        ));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn no_witness_written() {
        let (root, ws) = temp_ws("no-witness");
        let pins = make_pins(&root);
        let terms = b"pd";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/a.csv", b"HTTP/1.1 200\r\n\r\n", b"data");
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 1000, &[])];
        let row = sample_row("usfs.fia", "https://data.example.gov/a.csv", terms, false);
        let mut limiter = RateLimiter::new();
        let mut deps = CaptureDeps {
            expected_uid: 1,
            actual_euid: Some(1),
            pins: &pins,
            version_probe: &ok_probe,
            transport: &transport,
            lister: &StoredZipLister,
            limiter: &mut limiter,
            extra_argv: &[],
            inline_terms: None,
        };
        assert!(matches!(
            capture_with(&row, &contacts, &ws, &mut deps).unwrap(),
            CaptureOutcome::Captured { .. }
        ));
        let mut stack = vec![root.clone()];
        while let Some(cur) = stack.pop() {
            for ent in fs::read_dir(&cur).unwrap().flatten() {
                let p = ent.path();
                let name = ent.file_name().to_string_lossy().to_ascii_lowercase();
                assert!(!name.contains("witness"), "unexpected witness file: {p:?}");
                assert!(!name.contains("ledger"), "unexpected ledger file: {p:?}");
                if p.is_dir() {
                    stack.push(p);
                }
            }
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prop_capture_idempotent() {
        let (root, ws) = temp_ws("prop-idem");
        let pins = make_pins(&root);
        let terms = b"public domain terms";
        let body = b"unchanged release payload";
        let mut transport = MockTransport::new();
        transport.add_ok("https://data.example.gov/rel.csv", b"HTTP/1.1 200\r\n\r\n", body);
        transport.add_ok("https://data.example.gov/terms.txt", b"HTTP/1.1 200\r\n\r\n", terms);
        let contacts = [sample_contact("usfs", 10_000, &[])];
        let row = sample_row("usfs.fia", "https://data.example.gov/rel.csv", terms, false);
        let mut limiter = RateLimiter::new();

        let mut canonical_seen = None;
        let mut objs_baseline = 0;
        for i in 0..8 {
            let mut deps = CaptureDeps {
                expected_uid: 7,
                actual_euid: Some(7),
                pins: &pins,
                version_probe: &ok_probe,
                transport: &transport,
                lister: &StoredZipLister,
                limiter: &mut limiter,
                extra_argv: &[],
                inline_terms: None,
            };
            let out = capture_with(&row, &contacts, &ws, &mut deps).unwrap();
            if i == 0 {
                assert!(matches!(out, CaptureOutcome::Captured { .. }));
                let raw = fs::read(ws.canonical_receipt_path(&row.source_id, &row.release)).unwrap();
                canonical_seen = Some(CasStore::compute_root(&raw).unwrap());
                objs_baseline = ws.mirror_cas().object_count();
            } else {
                assert_eq!(
                    out,
                    CaptureOutcome::Duplicate {
                        canonical: canonical_seen.unwrap()
                    }
                );
                assert_eq!(ws.mirror_cas().object_count(), objs_baseline);
            }
        }
        let receipt_files: Vec<_> = fs::read_dir(ws.receipts_dir())
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(receipt_files.len(), 1);
        let _ = fs::remove_dir_all(&root);
    }
}
