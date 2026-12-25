//! §29.8 bare `fforest explain <typed-id>` root verb (`BD-811`, layer U).
//!
//! Answers three classes of input through one deterministic read/explain dispatch engine:
//! 1. **Refusal codes** (`FFOREST-REF-nnn` or bare `nnn`, `B3D-WP-09-75 (1)`): answered directly
//!    from `fforest_core::refusal::row`, masking any milestone-locked fix verb (`B3D-WP-01a-14`),
//!    preserving retired tombstones (e.g. `227 -> 258`), and matching `robot-docs refusals`.
//! 2. **Typed IDs** (`PREFIX-body`, `B3D-WP-01a-05`): dynamically loaded from `registries/ids.toml`
//!    via `fforest_core::ids::load_id_rows`, checking parse + `>= 12`-hex abbreviation expansion →
//!    kind check (including `CertRef` plan-cert-only guard, `B3D-WP-09-75 (6)`) → milestone
//!    allowlist check (`322` with zero locked-verb leak) → typed dispatch into the target verb's
//!    first matching `id_kind` argument (`B3D-WP-09-75 (4)`), returning the target's envelope and
//!    exit byte-for-byte unchanged (`B3D-WP-09-75 (3)`, `B3D-FINAL-27`).
//! 3. **Prefixed IDs without an explain verb** (`FC`, `W`, `TEN`, `LB`, `CUT`, `POL`, `M`, `REQ`,
//!    `OBL`, `CTR`, `RSV`, `TKT`): returns `data.decoded` (`DecodedId`) with exit `0` and zero
//!    handler calls.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    Digest32, IdError, IdRow, IdStorage, load_id_rows, parse_typed, resolve_digest_prefix,
};
use fforest_core::refusal::{self, Milestone, RefusalCode, RefusalRow};

fn obj<const N: usize>(pairs: [(&str, Value); N]) -> Value {
    Value::object(pairs)
}

/// Canonical `registries/verbs.toml` metadata for the root `explain` verb (`B3D-WP-09-02`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplainVerbRow {
    pub name: &'static str,
    pub milestone: Milestone,
    pub cluster: &'static str,
    pub aliases: &'static [&'static str],
    pub kind: &'static str,
    pub action_class: &'static str,
    pub worlds: &'static [&'static str],
    pub runs_as: &'static [&'static str],
    pub caveats: &'static [&'static str],
    pub latency_class: &'static str,
    pub default_timeout_s: u32,
    pub pagination_supported: bool,
    pub batch_stdin_supported: bool,
    pub idempotency: &'static str,
    pub dry_run: &'static str,
    pub confirm_digest_required: bool,
    pub input_schema: &'static str,
    pub output_schema: &'static str,
    pub refusals: &'static [&'static str],
    pub exits: &'static [u8],
    pub mcp_profile: &'static str,
}

/// Decided `explain` row values (`B3D-WP-09-02`, `B3D-FINAL-27`).
pub const EXPLAIN_VERB_ROW: ExplainVerbRow = ExplainVerbRow {
    name: "explain",
    milestone: Milestone::M1,
    cluster: "explain",
    aliases: &[],
    kind: "explain",
    action_class: "",
    worlds: &[],
    runs_as: &[],
    caveats: &[],
    latency_class: "fast_sync",
    default_timeout_s: 30,
    pagination_supported: false,
    batch_stdin_supported: false,
    idempotency: "none (read)",
    dry_run: "n/a",
    confirm_digest_required: false,
    input_schema: "explain",
    output_schema: "explain",
    refusals: &["FFOREST-REF-110", "FFOREST-REF-322"],
    exits: &[0, 2],
    mcp_profile: "core",
};

/// Decoded typed identifier returned when a well-formed prefixed id has no explain verb
/// (`B3D-WP-01a-05`, `B3D-WP-09-60`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedId {
    pub id: String,
    pub prefix: String,
    pub type_name: String,
    pub storage: IdStorage,
    pub body: String,
}

impl DecodedId {
    pub fn storage_str(storage: IdStorage) -> &'static str {
        match storage {
            IdStorage::Digest => "digest",
            IdStorage::Utf8 => "string",
            IdStorage::U32 => "u32",
        }
    }

    pub fn to_value(&self) -> Value {
        obj([
            ("body", Value::str(self.body.as_str())),
            ("id", Value::str(self.id.as_str())),
            ("prefix", Value::str(self.prefix.as_str())),
            ("storage", Value::str(Self::storage_str(self.storage))),
            ("type_name", Value::str(self.type_name.as_str())),
        ])
    }
}

/// One positional argument declaration on a dispatchable target verb (`B3D-WP-09-75 (4)`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetArgSpec {
    pub name: String,
    pub id_kind: Option<String>,
}

/// Target verb descriptor registered in an [`ExplainEngine`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetVerbSpec {
    pub name: String,
    pub kind: String,
    pub milestone: Milestone,
    pub worlds: Vec<String>,
    pub args: Vec<TargetArgSpec>,
}

/// Result returned by [`ExplainEngine::explain`]: canonical JSON stdout bytes and exit code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplainOutput {
    pub stdout: Vec<u8>,
    pub exit: u8,
    pub verb: String,
    pub refusal_code: Option<u16>,
}

/// Resolved object metadata from CAS/store used by Step 2 (abbreviation expansion) and Step 4
/// (kind check, including `CertRef` plan-certificate check).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedObject {
    pub digest: Digest32,
    /// Stored typed-id kind, e.g. `"ClaimId"`, `"ForecastId"`, `"CertRef"`.
    pub kind_name: String,
    /// For `CertRef`, the certificate sub-kind, e.g. `"PlanCertificate"` vs `"CalibrationCertificate"`.
    pub cert_subkind: Option<String>,
}

/// Read-only resolver over local CAS/ledger digests for abbreviation expansion and kind checking.
pub trait ObjectIndex {
    fn known_digests(&self) -> Vec<Digest32>;
    fn lookup_digest(&self, digest: Digest32) -> Option<ResolvedObject>;
}

/// In-memory [`ObjectIndex`] for CLI stores and unit tests.
#[derive(Clone, Debug, Default)]
pub struct MemObjectIndex {
    pub objects: BTreeMap<Digest32, ResolvedObject>,
}

impl MemObjectIndex {
    pub fn insert(&mut self, obj: ResolvedObject) {
        self.objects.insert(obj.digest, obj);
    }
}

impl ObjectIndex for MemObjectIndex {
    fn known_digests(&self) -> Vec<Digest32> {
        self.objects.keys().copied().collect()
    }

    fn lookup_digest(&self, digest: Digest32) -> Option<ResolvedObject> {
        self.objects.get(&digest).cloned()
    }
}

/// Target handler invocation payload passed to [`TargetHandler::call`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetDispatchCall {
    pub verb: String,
    pub arg_name: String,
    pub arg_index: usize,
    pub canonical_id: String,
    pub world: Option<String>,
}

/// Typed dispatch callback (`ADR-SURF-04`: never a shell or string command).
pub trait TargetHandler {
    fn call(&self, call: &TargetDispatchCall) -> ExplainOutput;
}

/// Registry-driven `explain` engine (`BD-811`).
pub struct ExplainEngine {
    pub ceiling: Milestone,
    pub id_rows: Vec<IdRow>,
    pub targets: BTreeMap<String, TargetVerbSpec>,
    pub verb_milestones: BTreeMap<String, Milestone>,
}

impl ExplainEngine {
    /// Load `ids.toml` through `fforest_core::ids::load_id_rows` and enforce `B3D-WP-09-75 (7)`:
    /// any `explain` target whose registered verb row is NOT `kind == "read"` or `"explain"`
    /// fails load with `FFOREST-REF-218` (exit 8).
    pub fn new(
        ceiling: Milestone,
        ids_toml: &str,
        targets: Vec<TargetVerbSpec>,
        extra_verb_milestones: BTreeMap<String, Milestone>,
    ) -> Result<Self, ExplainOutput> {
        let id_rows = load_id_rows(ids_toml).map_err(|e| {
            refusal_output(
                218,
                8,
                "fforest.explain.ids_registry",
                &e.to_string(),
                None,
                &[],
            )
        })?;

        let mut target_map = BTreeMap::new();
        let mut verb_milestones = extra_verb_milestones;
        for t in targets {
            verb_milestones.insert(t.name.clone(), t.milestone);
            target_map.insert(t.name.clone(), t);
        }

        // B3D-WP-09-75 (7): every ids.toml explain target must be a read or explain row.
        for row in &id_rows {
            if let Some(ref verb) = row.explain
                && let Some(spec) = target_map.get(verb.as_str())
                && spec.kind != "read"
                && spec.kind != "explain"
            {
                return Err(refusal_output(
                    218,
                    8,
                    "fforest.explain.non_read_target",
                    &format!(
                        "ids.toml explain target `{}` has forbidden kind `{}` (must be read or explain)",
                        spec.name, spec.kind
                    ),
                    None,
                    &[],
                ));
            }
        }

        Ok(Self {
            ceiling,
            id_rows,
            targets: target_map,
            verb_milestones,
        })
    }

    /// Execute `fforest explain <input>` with optional bound `world` selector (`kind:identity`).
    pub fn explain(
        &self,
        input: &str,
        world: Option<&str>,
        index: &dyn ObjectIndex,
        handlers: &BTreeMap<String, Box<dyn TargetHandler>>,
    ) -> ExplainOutput {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return refusal_output(
                110,
                2,
                "fforest.explain.arg",
                "missing <typed-id> or refusal code",
                None,
                &[],
            );
        }

        // Branch 1: Refusal code (`FFOREST-REF-nnn` or bare `nnn`, B3D-WP-09-75 (1)).
        if let Some(code_res) = try_parse_refusal_code(trimmed) {
            return match code_res {
                Ok(code) => self.answer_refusal_code(code),
                Err(msg) => refusal_output(110, 2, "fforest.explain.refusal_code", &msg, None, &[]),
            };
        }

        // Branch 2: Typed-id prefix parse -> abbreviation expand -> kind check -> allowlist -> dispatch.
        let parsed = match parse_typed(trimmed, &self.id_rows) {
            Ok(p) => p,
            Err(err) => {
                return refusal_output(
                    110,
                    2,
                    "fforest.explain.typed_id",
                    &format!("invalid typed id `{trimmed}`: {err}"),
                    None,
                    &[],
                );
            }
        };

        let Some(id_row) = self
            .id_rows
            .iter()
            .find(|r| r.prefix.as_deref() == Some(parsed.prefix.as_str()))
        else {
            return refusal_output(
                110,
                2,
                "fforest.explain.prefix",
                &format!("unknown typed-id prefix `{}`", parsed.prefix),
                None,
                &[],
            );
        };

        // Step 2: Expand abbreviated digest (>= 12 hex, < 64 hex) against local CAS index.
        let (canonical_body, resolved_digest) = if parsed.storage == IdStorage::Digest {
            if parsed.body.len() == 64 {
                match Digest32::from_hex_full(&parsed.body) {
                    Ok(d) => (d.to_hex(), Some(d)),
                    Err(e) => {
                        return refusal_output(
                            110,
                            2,
                            "fforest.explain.digest",
                            &e.to_string(),
                            None,
                            &[],
                        );
                    }
                }
            } else {
                let known = index.known_digests();
                match resolve_digest_prefix(&parsed.body, &known) {
                    Ok(d) => (d.to_hex(), Some(d)),
                    Err(IdError::Ambiguous { matches }) => {
                        let prefix_lc = parsed.body.to_ascii_lowercase();
                        let alts: Vec<String> = known
                            .iter()
                            .copied()
                            .filter(|d| d.to_hex().starts_with(&prefix_lc))
                            .collect::<BTreeSet<_>>()
                            .into_iter()
                            .map(|d| format!("fforest explain {}-{}", parsed.prefix, d.to_hex()))
                            .collect();
                        return refusal_output(
                            110,
                            2,
                            "fforest.explain.ambiguous_digest",
                            &format!(
                                "abbreviated digest `{}` matches {matches} objects",
                                parsed.body
                            ),
                            None,
                            &alts,
                        );
                    }
                    Err(err) => {
                        return refusal_output(
                            110,
                            2,
                            "fforest.explain.digest_prefix",
                            &format!("digest prefix `{}` failed to resolve: {err}", parsed.body),
                            None,
                            &[],
                        );
                    }
                }
            }
        } else {
            (parsed.body.clone(), None)
        };

        let canonical_id = format!("{}-{canonical_body}", parsed.prefix);

        // Step 3: Prefixed ID with no explain verb -> DecodedId, exit 0, zero dispatches.
        let Some(ref target_verb_id) = id_row.explain else {
            let decoded = DecodedId {
                id: canonical_id,
                prefix: parsed.prefix,
                type_name: parsed.type_name,
                storage: parsed.storage,
                body: canonical_body,
            };
            return explain_envelope(
                "explain",
                "unbound",
                obj([("decoded", decoded.to_value())]),
                0,
            );
        };

        // Step 4: Kind check BEFORE allowlist check (B3D-WP-09-75 (2), (6)).
        if let Some(dig) = resolved_digest
            && let Some(resolved) = index.lookup_digest(dig)
        {
            if resolved.kind_name != id_row.type_name {
                return refusal_output(
                    110,
                    2,
                    "fforest.explain.kind_mismatch",
                    &format!(
                        "typed-id kind mismatch: prefix `{}` expects {} but digest resolves to {}",
                        parsed.prefix, id_row.type_name, resolved.kind_name
                    ),
                    None,
                    &[],
                );
            }
            if id_row.type_name == "CertRef" {
                let sub = resolved.cert_subkind.as_deref().unwrap_or("UnknownCertificate");
                if sub != "PlanCertificate" {
                    return refusal_output(
                        110,
                        2,
                        "fforest.explain.cert_kind_mismatch",
                        &format!(
                            "CertRef explain expects PlanCertificate but digest resolves to {sub}"
                        ),
                        None,
                        &[],
                    );
                }
            }
        }

        // Step 5: Allowlist check (milestone ceiling -> 322, exit 2, NEVER leak locked verb name).
        let target_name = target_verb_id.as_str();
        let target_spec = match self.targets.get(target_name) {
            Some(s) => s,
            None => {
                // Unknown or locked above build ceiling.
                if let Some(&m) = self.verb_milestones.get(target_name)
                    && m > self.ceiling
                {
                    return locked_322_output();
                }
                return refusal_output(
                    110,
                    2,
                    "fforest.explain.missing_target",
                    "explain target is not registered in this build",
                    None,
                    &[],
                );
            }
        };
        if target_spec.milestone > self.ceiling {
            return locked_322_output();
        }

        // Step 6: World rule & typed dispatch into target's first matching `id_kind` argument.
        if !target_spec.worlds.is_empty() {
            match world {
                None => {
                    return refusal_output(
                        110,
                        2,
                        "fforest.world.unbound",
                        "target verb requires a bound world",
                        Some("fforest world list"),
                        &[],
                    );
                }
                Some(w) => {
                    let kind = w.split_once(':').map_or(w, |(k, _)| k);
                    if !target_spec.worlds.iter().any(|allowed| allowed == kind) {
                        return refusal_output(
                            308,
                            7,
                            "fforest.world.disallowed",
                            &format!("world kind `{kind}` is not permitted for target verb"),
                            Some("fforest world list"),
                            &[],
                        );
                    }
                }
            }
        }

        let (arg_index, arg_name) = target_spec
            .args
            .iter()
            .enumerate()
            .find(|(_, a)| a.id_kind.as_deref() == Some(id_row.type_name.as_str()))
            .map(|(i, a)| (i, a.name.clone()))
            .unwrap_or_else(|| {
                let first = target_spec
                    .args
                    .first()
                    .map_or_else(|| "<id>".to_owned(), |a| a.name.clone());
                (0, first)
            });

        let Some(handler) = handlers.get(target_name) else {
            return refusal_output(
                110,
                2,
                "fforest.explain.no_handler",
                "target handler unavailable",
                None,
                &[],
            );
        };

        let call = TargetDispatchCall {
            verb: target_spec.name.clone(),
            arg_name,
            arg_index,
            canonical_id,
            world: world.map(str::to_owned),
        };
        handler.call(&call)
    }

    /// Answer a refusal code from `fforest_core::refusal::row` (`B3D-WP-09-12`, `B3D-WP-01a-14`).
    pub fn answer_refusal_code(&self, code: RefusalCode) -> ExplainOutput {
        let Some(row) = refusal::row(code) else {
            return refusal_output(
                110,
                2,
                "fforest.explain.unknown_refusal",
                &format!("unknown refusal code {code}"),
                None,
                &[],
            );
        };
        let info_val = self.render_refusal_info(row);
        explain_envelope("explain", "unbound", obj([("refusal_info", info_val)]), 0)
    }

    /// Render a `RefusalRow` into canonical `RefusalInfo` matching `robot-docs refusals`,
    /// nulling any `fix_cmd` or `alternatives` entry naming a verb above `self.ceiling`.
    pub fn render_refusal_info(&self, row: &RefusalRow) -> Value {
        let fix_cmd = match &row.fix_cmd {
            Some(cmd) if !self.command_is_locked(cmd) => Value::str(cmd.as_str()),
            _ => Value::Null,
        };
        let alternatives = Value::Array(
            row.alternatives
                .iter()
                .map(|alt| {
                    if self.command_is_locked(alt) {
                        Value::Null
                    } else {
                        Value::str(alt.as_str())
                    }
                })
                .collect(),
        );
        let alt_exits = Value::Array(
            row.alt_exits
                .iter()
                .map(|e| Value::Int(i128::from(e.0)))
                .collect(),
        );
        let retired = !row.retired_by.is_empty() || row.code.is_retired();
        let retired_by = Value::Array(
            row.retired_by
                .iter()
                .map(|c| Value::str(c.to_string()))
                .collect(),
        );
        let why = format!("registries/refusals.toml#{}", row.code);
        let short_name = row
            .name
            .split_once(':')
            .map_or(row.name.as_str(), |(s, _)| s.trim());
        obj([
            ("alt_exits", alt_exits),
            ("alternatives", alternatives),
            ("code", Value::str(row.code.to_string())),
            ("docs", Value::str(row.docs.as_str())),
            ("exit", Value::Int(i128::from(row.exit.0))),
            ("fix_cmd", fix_cmd),
            ("fix_hint", Value::str(row.fix_hint.as_str())),
            ("name", Value::str(short_name)),
            ("owner", Value::str(row.owner.as_str())),
            ("retired", Value::Bool(retired)),
            ("retired_by", retired_by),
            (
                "retry_after_s",
                row.retry_after_s
                    .map_or(Value::Null, |s| Value::Int(i128::from(s))),
            ),
            ("retryable", Value::Bool(row.retryable)),
            ("what", Value::str(row.what.as_str())),
            ("why", Value::str(why)),
        ])
    }

    fn command_is_locked(&self, cmd: &str) -> bool {
        let rest = cmd.trim().strip_prefix("fforest ").unwrap_or(cmd.trim());
        let words: Vec<&str> = rest
            .split_whitespace()
            .take_while(|w| !w.starts_with('-') && !w.starts_with('<') && !w.starts_with('{'))
            .collect();
        for len in (1..=words.len()).rev() {
            let cand = words[..len].join(" ");
            if let Some(&m) = self.verb_milestones.get(&cand) {
                return m > self.ceiling;
            }
        }
        false
    }
}

/// Parse `FFOREST-REF-nnn` or bare `nnn` (3 ASCII digits) into `RefusalCode`.
/// Returns `None` if `s` is not refusal-code shaped (so typed-id parsing handles it).
pub fn try_parse_refusal_code(s: &str) -> Option<Result<RefusalCode, String>> {
    if let Some(digits) = s.strip_prefix("FFOREST-REF-") {
        if digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit()) {
            return match digits.parse::<u16>() {
                Ok(n) => Some(Ok(RefusalCode(n))),
                Err(e) => Some(Err(e.to_string())),
            };
        }
        return Some(Err(format!("malformed refusal code `{s}`")));
    }
    if s.bytes().all(|b| b.is_ascii_digit()) {
        if s.len() == 3 {
            return match s.parse::<u16>() {
                Ok(n) => Some(Ok(RefusalCode(n))),
                Err(e) => Some(Err(e.to_string())),
            };
        }
        return Some(Err(format!("refusal code must be 3 digits: `{s}`")));
    }
    None
}

fn locked_322_output() -> ExplainOutput {
    refusal_output(
        322,
        2,
        "fforest.explain.locked_target",
        "target verb is locked above this build's milestone ceiling",
        Some("fforest capabilities --json"),
        &[],
    )
}

fn explain_envelope(verb: &str, world_kind: &str, data: Value, exit: u8) -> ExplainOutput {
    let env = obj([
        ("data", data),
        ("event", Value::str("explain")),
        ("exit", Value::Int(i128::from(exit))),
        ("status", Value::str("ok")),
        ("verb", Value::str(verb)),
        ("world", obj([("kind", Value::str(world_kind))])),
    ]);
    let stdout = canonical::encode(&env).expect("canonical explain envelope");
    ExplainOutput {
        stdout,
        exit,
        verb: verb.to_owned(),
        refusal_code: None,
    }
}

fn refusal_output(
    code: u16,
    exit: u8,
    locator: &str,
    detail: &str,
    fix_cmd: Option<&str>,
    alternatives: &[String],
) -> ExplainOutput {
    let env = obj([
        (
            "alternatives",
            Value::Array(alternatives.iter().map(|s| Value::str(s.as_str())).collect()),
        ),
        ("code", Value::str(format!("FFOREST-REF-{code:03}"))),
        ("detail", Value::str(detail)),
        ("exit", Value::Int(i128::from(exit))),
        ("fix_cmd", fix_cmd.map_or(Value::Null, Value::str)),
        ("status", Value::str("refused")),
        ("where", Value::str(locator)),
    ]);
    let stdout = canonical::encode(&env).expect("canonical refusal envelope");
    ExplainOutput {
        stdout,
        exit,
        verb: "explain".to_owned(),
        refusal_code: Some(code),
    }
}

/// Build the standard M1 target table matching §29.8 & `B3D-WP-01a-05` for tests and probes.
pub fn standard_explain_targets() -> Vec<TargetVerbSpec> {
    vec![
        TargetVerbSpec {
            name: "claim why".to_owned(),
            kind: "explain".to_owned(),
            milestone: Milestone::M1,
            worlds: vec!["sim".to_owned(), "replay".to_owned(), "shadow".to_owned(), "real".to_owned()],
            args: vec![TargetArgSpec {
                name: "<claim>".to_owned(),
                id_kind: Some("ClaimId".to_owned()),
            }],
        },
        TargetVerbSpec {
            name: "forest regime explain".to_owned(),
            kind: "explain".to_owned(),
            milestone: Milestone::M0,
            worlds: vec!["sim".to_owned(), "replay".to_owned(), "shadow".to_owned()],
            args: vec![TargetArgSpec {
                name: "<column-id>".to_owned(),
                id_kind: Some("ColumnRef".to_owned()),
            }],
        },
        TargetVerbSpec {
            name: "schedule explain".to_owned(),
            kind: "explain".to_owned(),
            milestone: Milestone::M2,
            worlds: vec!["sim".to_owned(), "replay".to_owned(), "shadow".to_owned()],
            args: vec![TargetArgSpec {
                name: "<certificate>".to_owned(),
                id_kind: Some("CertRef".to_owned()),
            }],
        },
        TargetVerbSpec {
            name: "decision inspect".to_owned(),
            kind: "read".to_owned(),
            milestone: Milestone::M2,
            worlds: vec!["sim".to_owned(), "replay".to_owned(), "shadow".to_owned(), "real".to_owned()],
            args: vec![TargetArgSpec {
                name: "<card>".to_owned(),
                id_kind: Some("DecisionCardRef".to_owned()),
            }],
        },
        TargetVerbSpec {
            name: "plan show".to_owned(),
            kind: "read".to_owned(),
            milestone: Milestone::M2,
            worlds: vec!["sim".to_owned(), "replay".to_owned(), "shadow".to_owned()],
            args: vec![TargetArgSpec {
                name: "<plan>".to_owned(),
                id_kind: Some("PlanDigest".to_owned()),
            }],
        },
        TargetVerbSpec {
            name: "effect show".to_owned(),
            kind: "read".to_owned(),
            milestone: Milestone::M1,
            worlds: vec!["sim".to_owned(), "replay".to_owned(), "shadow".to_owned(), "real".to_owned()],
            args: vec![
                TargetArgSpec {
                    name: "<effect>".to_owned(),
                    id_kind: Some("EffectDigest".to_owned()),
                },
                TargetArgSpec {
                    name: "<occurrence>".to_owned(),
                    id_kind: Some("OccurrenceId".to_owned()),
                },
            ],
        },
        TargetVerbSpec {
            name: "job status".to_owned(),
            kind: "read".to_owned(),
            milestone: Milestone::M1,
            worlds: Vec::new(),
            args: vec![TargetArgSpec {
                name: "<job>".to_owned(),
                id_kind: Some("JobId".to_owned()),
            }],
        },
        TargetVerbSpec {
            name: "gym receipt show".to_owned(),
            kind: "read".to_owned(),
            milestone: Milestone::M1,
            worlds: vec!["sim".to_owned()],
            args: vec![TargetArgSpec {
                name: "<receipt>".to_owned(),
                id_kind: Some("ReceiptRef".to_owned()),
            }],
        },
        TargetVerbSpec {
            name: "gym campaign status".to_owned(),
            kind: "read".to_owned(),
            milestone: Milestone::M1,
            worlds: vec!["sim".to_owned()],
            args: vec![TargetArgSpec {
                name: "<campaign>".to_owned(),
                id_kind: Some("CampaignId".to_owned()),
            }],
        },
    ]
}

// ----------------------------------------------------------------------------- Unit & property tests (BD-811)

#[cfg(test)]
pub mod tests {
    use super::*;
    use fforest_core::ids::IdGrammar;
    use std::cell::RefCell;
    use std::rc::Rc;

    const COMMITTED_IDS_TOML: &str = include_str!("../../../registries/ids.toml");

    struct EchoHandler {
        verb: String,
        calls: Rc<RefCell<Vec<TargetDispatchCall>>>,
    }

    impl TargetHandler for EchoHandler {
        fn call(&self, call: &TargetDispatchCall) -> ExplainOutput {
            self.calls.borrow_mut().push(call.clone());
            let payload = obj([
                ("arg_index", Value::Int(call.arg_index as i128)),
                ("arg_name", Value::str(call.arg_name.as_str())),
                ("id", Value::str(call.canonical_id.as_str())),
                ("verb", Value::str(self.verb.as_str())),
            ]);
            let stdout = canonical::encode(&payload).expect("encode");
            ExplainOutput {
                stdout,
                exit: 0,
                verb: self.verb.clone(),
                refusal_code: None,
            }
        }
    }

    type HandlerMap = BTreeMap<String, Box<dyn TargetHandler>>;
    type CallLog = Rc<RefCell<Vec<TargetDispatchCall>>>;

    fn m1_engine_and_handlers() -> (ExplainEngine, HandlerMap, CallLog) {
        let mut extra = BTreeMap::new();
        extra.insert("robot-docs ceiling".to_owned(), Milestone::M1);
        extra.insert("plan show".to_owned(), Milestone::M2);
        extra.insert("schedule explain".to_owned(), Milestone::M2);
        extra.insert("decision inspect".to_owned(), Milestone::M2);
        let engine = ExplainEngine::new(
            Milestone::M1,
            COMMITTED_IDS_TOML,
            standard_explain_targets(),
            extra,
        )
        .expect("engine");
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut handlers: BTreeMap<String, Box<dyn TargetHandler>> = BTreeMap::new();
        for t in standard_explain_targets() {
            handlers.insert(
                t.name.clone(),
                Box::new(EchoHandler {
                    verb: t.name,
                    calls: Rc::clone(&calls),
                }),
            );
        }
        (engine, handlers, calls)
    }

    fn hex64(byte: u8) -> String {
        Digest32([byte; 32]).to_hex()
    }

    #[test]
    fn refusal_code_answer() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let out = engine.explain("FFOREST-REF-492", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(out.exit, 0);
        let val = canonical::decode(&out.stdout).expect("p8");
        let info = val.get("data").and_then(|d| d.get("refusal_info")).expect("refusal_info");
        assert_eq!(info.get("name").and_then(Value::as_str), Some("ClaimAboveCeiling"));
        assert_eq!(info.get("exit").and_then(Value::as_int), Some(3));
        assert_eq!(
            info.get("docs").and_then(Value::as_str),
            Some("robot-docs#FFOREST-REF-492")
        );
        assert_eq!(
            info.get("why").and_then(Value::as_str),
            Some("registries/refusals.toml#FFOREST-REF-492")
        );
        // Matches catalogue row directly (same as robot-docs refusals).
        let row = refusal::row(RefusalCode(492)).expect("492");
        assert_eq!(
            info.get("fix_cmd").and_then(Value::as_str),
            row.fix_cmd.as_deref()
        );
        assert!(info.get("what").and_then(Value::as_str).is_some_and(|w| !w.is_empty()));
        assert_eq!(engine.render_refusal_info(row), *info);
    }

    #[test]
    fn refusal_bare_code_same() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let a = engine.explain("FFOREST-REF-492", None, &MemObjectIndex::default(), &handlers);
        let b = engine.explain("492", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(a.stdout, b.stdout);
        assert_eq!(a.exit, b.exit);
    }

    #[test]
    fn row_values_decided() {
        assert_eq!(EXPLAIN_VERB_ROW.name, "explain");
        assert_eq!(EXPLAIN_VERB_ROW.milestone, Milestone::M1);
        assert_eq!(EXPLAIN_VERB_ROW.cluster, "explain");
        assert_eq!(EXPLAIN_VERB_ROW.kind, "explain");
        assert!(EXPLAIN_VERB_ROW.worlds.is_empty());
        assert_eq!(EXPLAIN_VERB_ROW.latency_class, "fast_sync");
        assert_eq!(EXPLAIN_VERB_ROW.default_timeout_s, 30);
        const {
            assert!(!EXPLAIN_VERB_ROW.pagination_supported);
            assert!(!EXPLAIN_VERB_ROW.batch_stdin_supported);
            assert!(!EXPLAIN_VERB_ROW.confirm_digest_required);
        }
        assert_eq!(EXPLAIN_VERB_ROW.idempotency, "none (read)");
        assert_eq!(EXPLAIN_VERB_ROW.dry_run, "n/a");
        assert_eq!(EXPLAIN_VERB_ROW.input_schema, "explain");
        assert_eq!(EXPLAIN_VERB_ROW.output_schema, "explain");
        assert_eq!(EXPLAIN_VERB_ROW.refusals, &["FFOREST-REF-110", "FFOREST-REF-322"]);
        assert_eq!(EXPLAIN_VERB_ROW.exits, &[0, 2]);
        assert_eq!(EXPLAIN_VERB_ROW.mcp_profile, "core");
    }

    #[test]
    fn runs_unbound_target_rule() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let ref_out = engine.explain("FFOREST-REF-492", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(ref_out.exit, 0);
        let val = canonical::decode(&ref_out.stdout).expect("p8");
        assert_eq!(
            val.get("world").and_then(|w| w.get("kind")).and_then(Value::as_str),
            Some("unbound")
        );

        let id = format!("C-{}", hex64(0x11));
        let unbound_claim = engine.explain(&id, None, &MemObjectIndex::default(), &handlers);
        assert_eq!(unbound_claim.exit, 2);
        assert_eq!(unbound_claim.refusal_code, Some(110));
        let uval = canonical::decode(&unbound_claim.stdout).expect("p8");
        assert_eq!(
            uval.get("fix_cmd").and_then(Value::as_str),
            Some("fforest world list")
        );
    }

    #[test]
    fn dispatch_byte_identical() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let cid = format!("C-{}", hex64(0x22));
        let via_explain =
            engine.explain(&cid, Some("shadow:demo"), &MemObjectIndex::default(), &handlers);
        let direct = handlers["claim why"].call(&TargetDispatchCall {
            verb: "claim why".to_owned(),
            arg_name: "<claim>".to_owned(),
            arg_index: 0,
            canonical_id: cid,
            world: Some("shadow:demo".to_owned()),
        });
        assert_eq!(via_explain.stdout, direct.stdout);
        assert_eq!(via_explain.exit, direct.exit);
        assert_eq!(via_explain.verb, "claim why");
    }

    #[test]
    fn id_to_first_matching_arg() {
        let targets = vec![TargetVerbSpec {
            name: "effect show".to_owned(),
            kind: "read".to_owned(),
            milestone: Milestone::M1,
            worlds: vec!["sim".to_owned()],
            args: vec![
                TargetArgSpec {
                    name: "<first_eff>".to_owned(),
                    id_kind: Some("EffectDigest".to_owned()),
                },
                TargetArgSpec {
                    name: "<first_occ>".to_owned(),
                    id_kind: Some("OccurrenceId".to_owned()),
                },
                TargetArgSpec {
                    name: "<second_occ>".to_owned(),
                    id_kind: Some("OccurrenceId".to_owned()),
                },
            ],
        }];
        let engine =
            ExplainEngine::new(Milestone::M1, COMMITTED_IDS_TOML, targets, BTreeMap::new())
                .expect("engine");
        let calls = Rc::new(RefCell::new(Vec::new()));
        let mut handlers: BTreeMap<String, Box<dyn TargetHandler>> = BTreeMap::new();
        handlers.insert(
            "effect show".to_owned(),
            Box::new(EchoHandler {
                verb: "effect show".to_owned(),
                calls: Rc::clone(&calls),
            }),
        );
        let occ = format!("OCC-{}", hex64(0x33));
        let out = engine.explain(&occ, Some("sim:w1"), &MemObjectIndex::default(), &handlers);
        assert_eq!(out.exit, 0);
        let c = calls.borrow();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].arg_index, 1);
        assert_eq!(c[0].arg_name, "<first_occ>");
    }

    #[test]
    fn abbrev_expands_unique() {
        let (engine, handlers, calls) = m1_engine_and_handlers();
        let d1 = Digest32([0xAA; 32]);
        let mut d2_bytes = [0xAA; 32];
        d2_bytes[31] = 0xBB;
        let d2 = Digest32(d2_bytes);

        let mut idx = MemObjectIndex::default();
        idx.insert(ResolvedObject {
            digest: d1,
            kind_name: "ClaimId".to_owned(),
            cert_subkind: None,
        });
        let abbrev = format!("C-{}", &d1.to_hex()[..12]);
        let ok = engine.explain(&abbrev, Some("shadow:demo"), &idx, &handlers);
        assert_eq!(ok.exit, 0);
        assert_eq!(calls.borrow().last().expect("call").canonical_id, format!("C-{}", d1.to_hex()));

        // Add second colliding prefix -> refuses 110 with both candidates in alternatives.
        idx.insert(ResolvedObject {
            digest: d2,
            kind_name: "ClaimId".to_owned(),
            cert_subkind: None,
        });
        let amb = engine.explain(&abbrev, Some("shadow:demo"), &idx, &handlers);
        assert_eq!(amb.exit, 2);
        assert_eq!(amb.refusal_code, Some(110));
        let aval = canonical::decode(&amb.stdout).expect("p8");
        let alts = aval.get("alternatives").and_then(Value::as_array).expect("alts");
        assert_eq!(alts.len(), 2);
    }

    #[test]
    fn cert_plan_cert_322_at_m1() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let d = Digest32([0x44; 32]);
        let mut idx = MemObjectIndex::default();
        idx.insert(ResolvedObject {
            digest: d,
            kind_name: "CertRef".to_owned(),
            cert_subkind: Some("PlanCertificate".to_owned()),
        });
        let out = engine.explain(&format!("CERT-{}", d.to_hex()), Some("sim:w1"), &idx, &handlers);
        assert_eq!(out.exit, 2);
        assert_eq!(out.refusal_code, Some(322));
        let text = String::from_utf8(out.stdout).expect("utf8");
        assert!(!text.contains("schedule explain"), "must not leak locked verb name");
    }

    #[test]
    fn refusal_unknown_110() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let out = engine.explain("FFOREST-REF-999", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(out.exit, 2);
        assert_eq!(out.refusal_code, Some(110));
    }

    #[test]
    fn refusal_retired_marked() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let out = engine.explain("FFOREST-REF-227", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(out.exit, 0);
        let val = canonical::decode(&out.stdout).expect("p8");
        let info = val.get("data").and_then(|d| d.get("refusal_info")).expect("info");
        assert_eq!(info.get("retired").and_then(Value::as_bool), Some(true));
        let rep = info
            .get("retired_by")
            .and_then(Value::as_array)
            .expect("retired_by");
        assert!(rep.iter().any(|v| v.as_str() == Some("FFOREST-REF-258")));
    }

    #[test]
    fn refusal_fix_locked_renders_null() {
        let (engine, _, _) = m1_engine_and_handlers();
        // Construct a synthetic refusal row whose fix_cmd names M2 verb `plan show`.
        let mut row = refusal::row(RefusalCode(492)).expect("492").clone();
        row.fix_cmd = Some("fforest plan show PLAN-deadbeefdead".to_owned());
        row.alternatives = vec!["fforest schedule explain CERT-deadbeefdead".to_owned()];
        let rendered = engine.render_refusal_info(&row);
        assert_eq!(rendered.get("fix_cmd"), Some(&Value::Null));
        let text = String::from_utf8(canonical::encode(&rendered).expect("p8")).expect("utf8");
        assert!(!text.contains("plan show"));
        assert!(!text.contains("schedule explain"));
        assert!(rendered.get("fix_hint").and_then(Value::as_str).is_some_and(|h| !h.is_empty()));
    }

    #[test]
    fn dispatch_each_prefix() {
        let (engine, handlers, calls) = m1_engine_and_handlers();
        let cases = [
            (format!("C-{}", hex64(0x10)), "claim why"),
            ("COL-regime-col-1".to_owned(), "forest regime explain"),
            (format!("EFF-{}", hex64(0x11)), "effect show"),
            (format!("OCC-{}", hex64(0x12)), "effect show"),
            ("JOB-job-42".to_owned(), "job status"),
            (format!("REC-{}", hex64(0x13)), "gym receipt show"),
            (format!("CAMP-{}", hex64(0x14)), "gym campaign status"),
        ];
        for (id, want_verb) in cases {
            let out = engine.explain(&id, Some("sim:w1"), &MemObjectIndex::default(), &handlers);
            assert_eq!(out.exit, 0, "prefix dispatch failed for {id}");
            assert_eq!(out.verb, want_verb);
            assert_eq!(calls.borrow().last().expect("call").canonical_id, id);
        }
    }

    #[test]
    fn no_explain_prefix_decodes() {
        let (engine, handlers, calls) = m1_engine_and_handlers();
        let cases = [
            (format!("FC-{}", hex64(0x01)), "ForecastId", "digest"),
            (format!("W-{}", hex64(0x02)), "WorldId", "digest"),
            ("TEN-sabine-pine".to_owned(), "TenantId", "string"),
            (format!("LB-{}", hex64(0x03)), "LandbaseId", "digest"),
            (format!("CUT-{}", hex64(0x04)), "EvidenceCutId", "digest"),
            (format!("POL-{}", hex64(0x05)), "PolicyDigest", "digest"),
            (format!("M-{}", hex64(0x06)), "MandateId", "digest"),
            (format!("REQ-{}", hex64(0x07)), "RequirementId", "digest"),
            (format!("OBL-{}", hex64(0x08)), "ObligationId", "digest"),
            ("CTR-logger-01".to_owned(), "ContractorId", "string"),
            ("RSV-rsv-01".to_owned(), "ReservationId", "string"),
            ("TKT-ticket-01".to_owned(), "ScaleTicketRef", "string"),
        ];
        for (id, want_type, want_storage) in cases {
            let out = engine.explain(&id, None, &MemObjectIndex::default(), &handlers);
            assert_eq!(out.exit, 0, "decode failed for {id}");
            let val = canonical::decode(&out.stdout).expect("p8");
            let dec = val.get("data").and_then(|d| d.get("decoded")).expect("decoded");
            assert_eq!(dec.get("id").and_then(Value::as_str), Some(id.as_str()));
            assert_eq!(dec.get("type_name").and_then(Value::as_str), Some(want_type));
            assert_eq!(dec.get("storage").and_then(Value::as_str), Some(want_storage));
        }
        assert!(calls.borrow().is_empty(), "no-explain prefixes must invoke 0 handlers");
    }

    #[test]
    fn kind_mismatch_110_names_both() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let d = Digest32([0x55; 32]);
        let mut idx = MemObjectIndex::default();
        idx.insert(ResolvedObject {
            digest: d,
            kind_name: "ForecastId".to_owned(),
            cert_subkind: None,
        });
        let out = engine.explain(&format!("C-{}", d.to_hex()), Some("shadow:demo"), &idx, &handlers);
        assert_eq!(out.exit, 2);
        assert_eq!(out.refusal_code, Some(110));
        let text = String::from_utf8(out.stdout).expect("utf8");
        assert!(text.contains("ClaimId") && text.contains("ForecastId"), "got: {text}");
    }

    #[test]
    fn cert_non_plan_110() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let d = Digest32([0x66; 32]);
        let mut idx = MemObjectIndex::default();
        idx.insert(ResolvedObject {
            digest: d,
            kind_name: "CertRef".to_owned(),
            cert_subkind: Some("CalibrationCertificate".to_owned()),
        });
        let out = engine.explain(&format!("CERT-{}", d.to_hex()), Some("sim:w1"), &idx, &handlers);
        assert_eq!(out.exit, 2);
        assert_eq!(out.refusal_code, Some(110), "non-plan cert refuses 110 BEFORE 322 allowlist");
        let text = String::from_utf8(out.stdout).expect("utf8");
        assert!(text.contains("PlanCertificate") && text.contains("CalibrationCertificate"));
    }

    #[test]
    fn unallowlisted_target_322() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        for (id, forbidden) in [
            (format!("CARD-{}", hex64(0x77)), "decision inspect"),
            (format!("PLAN-{}", hex64(0x88)), "plan show"),
        ] {
            let out = engine.explain(&id, Some("sim:w1"), &MemObjectIndex::default(), &handlers);
            assert_eq!(out.exit, 2);
            assert_eq!(out.refusal_code, Some(322));
            let text = String::from_utf8(out.stdout).expect("utf8");
            assert!(!text.contains(forbidden), "locked verb leaked for {id}: {text}");
        }
    }

    #[test]
    fn unknown_prefix_110() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let out = engine.explain("XYZ-abc", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(out.exit, 2);
        assert_eq!(out.refusal_code, Some(110));
    }

    #[test]
    fn malformed_body_110() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let out = engine.explain("C-0123456789a", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(out.exit, 2);
        assert_eq!(out.refusal_code, Some(110));
    }

    #[test]
    fn slot_prefix_dropped() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        let out = engine.explain("SLOT-1234567890ab", None, &MemObjectIndex::default(), &handlers);
        assert_eq!(out.exit, 2);
        assert_eq!(out.refusal_code, Some(110));
    }

    #[test]
    fn non_read_explain_target_fails_218() {
        let bad_targets = vec![TargetVerbSpec {
            name: "claim why".to_owned(),
            kind: "commit".to_owned(), // forbidden for explain target (B3D-WP-09-75 (7))
            milestone: Milestone::M1,
            worlds: vec!["sim".to_owned()],
            args: Vec::new(),
        }];
        let err = ExplainEngine::new(Milestone::M1, COMMITTED_IDS_TOML, bad_targets, BTreeMap::new())
            .err()
            .expect("commit target must fail load with 218");
        assert_eq!(err.exit, 8);
        assert_eq!(err.refusal_code, Some(218));
    }

    #[test]
    fn explain_without_prefix_and_duplicate_prefix_fail_218() {
        let no_prefix = "[[id]]\ntype_name = \"BadId\"\nstorage = \"digest\"\ngrammar = \"hex\"\nexplain = \"claim why\"\n";
        let err1 = ExplainEngine::new(Milestone::M1, no_prefix, Vec::new(), BTreeMap::new())
            .err()
            .expect("explain without prefix must fail 218");
        assert_eq!(err1.exit, 8);
        assert_eq!(err1.refusal_code, Some(218));

        let dup_prefix = concat!(
            "[[id]]\ntype_name = \"A\"\nstorage = \"string\"\ngrammar = \"key\"\nprefix = \"DUP\"\n",
            "[[id]]\ntype_name = \"B\"\nstorage = \"string\"\ngrammar = \"key\"\nprefix = \"DUP\"\n",
        );
        let err2 = ExplainEngine::new(Milestone::M1, dup_prefix, Vec::new(), BTreeMap::new())
            .err()
            .expect("duplicate prefix must fail 218");
        assert_eq!(err2.exit, 8);
        assert_eq!(err2.refusal_code, Some(218));
    }

    #[test]
    fn prop_total_dispatch_all_ids_toml_rows() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        for (i, row) in engine.id_rows.iter().enumerate() {
            let Some(ref prefix) = row.prefix else {
                continue;
            };
            let body = match row.grammar {
                IdGrammar::Hex => hex64((i as u8).wrapping_add(1)),
                IdGrammar::Slug => format!("slug-{i}"),
                IdGrammar::Key => format!("key_{i}"),
                IdGrammar::Uint => format!("{}", i + 1),
            };
            let id = format!("{prefix}-{body}");
            let out = engine.explain(&id, Some("sim:w1"), &MemObjectIndex::default(), &handlers);
            assert!(
                out.exit == 0 || out.exit == 2,
                "unexpected exit {} for {id} ({:?})",
                out.exit,
                row.explain
            );
            assert_ne!(out.exit, 1);
            if out.refusal_code == Some(322) {
                let text = String::from_utf8(out.stdout).expect("utf8");
                if let Some(ref target) = row.explain {
                    assert!(
                        !text.contains(target.as_str()),
                        "locked verb leaked for {id}: {text}"
                    );
                }
            }
        }
    }

    #[test]
    fn prop_abbrev_canonicalization_identical() {
        let (engine, handlers, _) = m1_engine_and_handlers();
        for byte in [0x12u8, 0x34, 0x56, 0x78] {
            let d = Digest32([byte; 32]);
            let mut idx = MemObjectIndex::default();
            idx.insert(ResolvedObject {
                digest: d,
                kind_name: "ClaimId".to_owned(),
                cert_subkind: None,
            });
            let full = engine.explain(&format!("C-{}", d.to_hex()), Some("sim:w1"), &idx, &handlers);
            let abbrev = engine.explain(
                &format!("C-{}", &d.to_hex()[..12]),
                Some("sim:w1"),
                &idx,
                &handlers,
            );
            assert_eq!(full.stdout, abbrev.stdout);
            assert_eq!(full.exit, abbrev.exit);
        }
    }
}
