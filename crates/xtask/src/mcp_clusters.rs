//! `xtask check-mcp-clusters` (§29.4, §29.9, `BD-312`, `B3D-WP-09-16`, `B3D-WP-09-06`,
//! `B3D-WP-00-20`, `B3D-FINAL-01`, `B3D-FINAL2-01`, Layer T).
//!
//! Deterministically computes the MCP cluster projection from `registries/verbs.toml`
//! (`FMT-VERBS-1`) and asserts:
//! - Exclusion of admin, authority-issuing, mirror/qual:admin, mint, and campaign open/close rows
//!   (all must declare `[verb.mcp.excluded]`, never derived silently).
//! - Exclusion of every `grant_flag = true` argument (and refusal of unflagged grant flags).
//! - Exact §29.9 cluster → profile mapping (`B3D-FINAL2-01`).
//! - Exact 4-step §29.4 packing: exclude → sub-noun split (≥ 7 leaves → `<cluster>.<sub-noun>`,
//!   smaller sub-nouns pack into `<cluster>`) → kind split (`.read` vs `.act`) → numbered blocks
//!   of ≤ 7 sorted leaves (`.1`, `.2`, …).
//! - Caps: ≤ 7 tools per cluster, ≤ 40 tools per profile (including the 2 meta-tools
//!   `fforest_discover_verbs` and `macro_start_shift`, which sit outside every cluster).
//! - Every row's declared `[verb.mcp].cluster` equals its computed bucket.
//! - `robot-docs` topics project as `resource://fforest/robot-docs/<topic>`, not tools.
//!
//! Exit 0 when clean, 8 (`FFOREST-REF-218`) on any violation, 2 on usage; never 1.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::allowlist::{self, ALLOWLIST_TOML};
use crate::gates::Milestone;
use crate::p8::{self, Value};
use crate::verbs::{self, Kind, MCP_BUCKET, Mcp, PROFILES, Verb, VerbRegistry};

/// `FFOREST-REF-218` DigestMismatch — registry rule violation (`B3D-WP-09-07`, `BD-312`).
pub const REFUSAL_CODE: u16 = 218;
pub const EXIT_CODE: u8 = 8;

/// Maximum tools allowed per profile, including the two meta-tools (§29.9).
pub const PROFILE_CAP: usize = 40;

/// The two MCP meta-tools present in every profile, counted toward [`PROFILE_CAP`],
/// and sitting outside every cluster (§29.9, `B3D-WP-09-16`).
pub const META_TOOLS: [&str; 2] = ["fforest_discover_verbs", "macro_start_shift"];

/// Reserved CLI grant-flag names that must carry `grant_flag = true` and never enter MCP (§29.4).
pub const GRANT_FLAG_NAMES: [&str; 4] = ["--grant", "--token", "--yes", "--sign-key"];

/// One violation emitted by `xtask check-mcp-clusters` (`FFOREST-REF-218`, exit 8).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct McpViolation {
    pub rule: &'static str,
    pub target: String,
    pub detail: String,
}

impl McpViolation {
    pub fn format_line(&self) -> String {
        format!(
            "FFOREST-REF-218 [{}] {}: {}",
            self.rule, self.target, self.detail
        )
    }
}

/// One projected MCP tool (grant flags stripped).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectedTool {
    pub name: String,
    pub profile: String,
    pub bucket: String,
    pub kind: String,
    pub args: Vec<String>,
}

/// Per-profile MCP projection (meta-tools outside clusters, tools grouped by bucket).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfileProjection {
    pub meta_tools: Vec<String>,
    pub clusters: BTreeMap<String, Vec<ProjectedTool>>,
    pub total_tools: usize,
}

/// Complete deterministic MCP projection document (`--json`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct McpProjection {
    pub profiles: BTreeMap<String, ProfileProjection>,
    pub resources: Vec<String>,
    pub computed_buckets: BTreeMap<String, String>,
}

impl McpProjection {
    /// Encode as canonical P-8 JSON bytes (`profiles`, `resources`, `computed_buckets`).
    pub fn to_canonical_json(&self) -> Result<Vec<u8>, String> {
        let mut profiles_obj = BTreeMap::new();
        for (pname, p) in &self.profiles {
            let mut clusters_obj = BTreeMap::new();
            for (cname, tools) in &p.clusters {
                let tool_vals: Vec<Value> = tools
                    .iter()
                    .map(|t| {
                        Value::object([
                            ("args", Value::Array(t.args.iter().map(Value::str).collect())),
                            ("bucket", Value::str(&t.bucket)),
                            ("kind", Value::str(&t.kind)),
                            ("name", Value::str(&t.name)),
                        ])
                    })
                    .collect();
                clusters_obj.insert(cname.clone(), Value::Array(tool_vals));
            }
            profiles_obj.insert(
                pname.clone(),
                Value::object([
                    ("clusters", Value::Object(clusters_obj)),
                    (
                        "meta_tools",
                        Value::Array(p.meta_tools.iter().map(Value::str).collect()),
                    ),
                    ("total_tools", Value::Int(p.total_tools as i128)),
                ]),
            );
        }
        let buckets_obj: BTreeMap<String, Value> = self
            .computed_buckets
            .iter()
            .map(|(k, v)| (k.clone(), Value::str(v)))
            .collect();
        let root = Value::object([
            ("computed_buckets", Value::Object(buckets_obj)),
            ("profiles", Value::Object(profiles_obj)),
            (
                "resources",
                Value::Array(self.resources.iter().map(Value::str).collect()),
            ),
        ]);
        p8::encode(&root).map_err(|e| e.to_string())
    }
}

/// Authoritative §29.9 cluster → profile table (`B3D-FINAL2-01`).
#[must_use]
pub fn table_profile(verb: &Verb) -> Option<&'static str> {
    if verb.name == "brief company" {
        return Some("finance");
    }
    match verb.cluster.as_str() {
        "triage" | "next" | "capabilities" | "doctor" | "explain" | "robot-docs" | "brief"
        | "job" | "claim" | "units" | "substrate" => Some("core"),
        "world" | "effect" | "plan" | "decision" | "field" => Some("ops"),
        "forest" | "schedule" | "woodflow" => Some("land"),
        "gym" | "forecast" | "ledger" | "risk" => Some("gym"),
        "value" | "market" | "mill" | "acct" => Some("finance"),
        "data" | "landbase" | "obligations" | "carbon" => Some("steward"),
        _ => None,
    }
}

/// True iff `verb` MUST carry `[verb.mcp.excluded]` (`B3D-WP-09-16`, §29.4, §29.9).
///
/// Covers:
/// - `kind = "admin"`
/// - `runs_as` naming `"qual:admin"` or `"fforest-mirror"`
/// - any mint row (`mint` token in name)
/// - `gym campaign open` and `gym campaign close`
/// - authority-issuing rows: token/mandate/charter issue and human signature acts.
#[must_use]
pub fn must_be_excluded(verb: &Verb) -> Option<&'static str> {
    if verb.kind == Kind::Admin {
        return Some("kind = admin must declare [verb.mcp.excluded]");
    }
    if let Some(roles) = &verb.runs_as
        && roles
            .iter()
            .any(|r| matches!(r.as_str(), "qual:admin" | "fforest-mirror"))
    {
        return Some("runs_as qual:admin or fforest-mirror must declare [verb.mcp.excluded]");
    }
    let words: Vec<&str> = verb.name.split(' ').collect();
    if words.contains(&"mint") {
        return Some("mint row must declare [verb.mcp.excluded]");
    }
    if verb.name == "gym campaign open" || verb.name == "gym campaign close" {
        return Some("gym campaign open/close must declare [verb.mcp.excluded]");
    }
    let is_authority_issue = words.contains(&"issue")
        && (words.contains(&"token")
            || words.contains(&"mandate")
            || words.contains(&"charter")
            || words.contains(&"authority"));
    let is_signature_act = verb.name == "ledger act commit"
        || (words.contains(&"signature")
            && matches!(verb.kind, Kind::Commit | Kind::Execute | Kind::Prepare))
        || (words.contains(&"authority") && words.contains(&"ratify"));
    if is_authority_issue || is_signature_act {
        return Some("authority-issuing or human signature act must declare [verb.mcp.excluded]");
    }
    None
}

/// True iff `verb` projects as an MCP resource (`resource://fforest/robot-docs/<topic>`) rather
/// than an MCP tool (§29.4, §29.9).
#[must_use]
pub fn is_robot_docs_resource(verb: &Verb) -> bool {
    verb.cluster == "robot-docs"
}

fn is_read_kind(kind: Kind) -> bool {
    matches!(kind, Kind::Read | Kind::Explain)
}

/// Compute the deterministic §29.4 / `B3D-WP-09-16` MCP bucket name for every non-excluded,
/// non-resource tool row in `verbs`.
///
/// Algorithm (in exact order):
/// 1. Exclude `[verb.mcp.excluded]`, `kind = "admin"`, and `robot-docs` resources.
/// 2. Group by `verb.cluster`. If a cluster holds > 7 leaves, split by sub-noun (`words[1]`):
///    any sub-noun with ≥ 7 leaves gets `<cluster>.<sub-noun>`, and all smaller sub-nouns pack
///    together into `<cluster>`.
/// 3. Split any bucket still > 7 by `kind` into `<bucket>.read` (`read`, `explain`) and
///    `<bucket>.act` (`plan`, `prepare`, `execute`, `commit`).
/// 4. Sort any bucket still > 7 by canonical `name` bytes and partition into 1-indexed blocks
///    `<bucket>.1`, `<bucket>.2`, … of ≤ 7 leaves.
#[must_use]
pub fn compute_buckets(verbs: &[Verb]) -> BTreeMap<String, String> {
    let mut by_cluster: BTreeMap<&str, Vec<&Verb>> = BTreeMap::new();
    for v in verbs {
        if matches!(v.mcp, Mcp::Excluded { .. })
            || v.kind == Kind::Admin
            || is_robot_docs_resource(v)
        {
            continue;
        }
        by_cluster.entry(v.cluster.as_str()).or_default().push(v);
    }

    let mut assignments: BTreeMap<String, String> = BTreeMap::new();
    for (cluster_key, mut group) in by_cluster {
        group.sort_by(|a, b| a.name.cmp(&b.name));

        // Step 2: sub-noun split when cluster > 7.
        let mut step2_buckets: BTreeMap<String, Vec<&Verb>> = BTreeMap::new();
        if group.len() <= MCP_BUCKET {
            step2_buckets.insert(cluster_key.to_owned(), group);
        } else {
            let mut by_sub: BTreeMap<Option<&str>, Vec<&Verb>> = BTreeMap::new();
            for v in group {
                let sub = v.name.split(' ').nth(1);
                by_sub.entry(sub).or_default().push(v);
            }
            for (sub_opt, rows) in by_sub {
                if let Some(sub) = sub_opt
                    && rows.len() >= MCP_BUCKET
                {
                    step2_buckets.insert(format!("{cluster_key}.{sub}"), rows);
                } else {
                    step2_buckets
                        .entry(cluster_key.to_owned())
                        .or_default()
                        .extend(rows);
                }
            }
        }

        // Step 3: kind split for any bucket > 7.
        let mut step3_buckets: BTreeMap<String, Vec<&Verb>> = BTreeMap::new();
        for (bucket_name, mut rows) in step2_buckets {
            rows.sort_by(|a, b| a.name.cmp(&b.name));
            if rows.len() <= MCP_BUCKET {
                step3_buckets.insert(bucket_name, rows);
            } else {
                let mut reads = Vec::new();
                let mut acts = Vec::new();
                for v in rows {
                    if is_read_kind(v.kind) {
                        reads.push(v);
                    } else {
                        acts.push(v);
                    }
                }
                if !reads.is_empty() {
                    step3_buckets.insert(format!("{bucket_name}.read"), reads);
                }
                if !acts.is_empty() {
                    step3_buckets.insert(format!("{bucket_name}.act"), acts);
                }
            }
        }

        // Step 4: numbered blocks of <= 7 sorted leaves for any bucket still > 7.
        for (bucket_name, mut rows) in step3_buckets {
            rows.sort_by(|a, b| a.name.cmp(&b.name));
            if rows.len() <= MCP_BUCKET {
                for v in rows {
                    assignments.insert(v.name.clone(), bucket_name.clone());
                }
            } else {
                for (chunk_idx, chunk) in rows.chunks(MCP_BUCKET).enumerate() {
                    let block = format!("{bucket_name}.{}", chunk_idx + 1);
                    for v in chunk {
                        assignments.insert(v.name.clone(), block.clone());
                    }
                }
            }
        }
    }

    assignments
}

/// Evaluate all `BD-312` MCP cluster projection rules over `reg`, optionally filtering emitted
/// projection tools to `milestone_ceiling` (while always validating every declared row's
/// exclusion, grant-flag, profile, and bucket invariants).
pub fn evaluate(
    reg: &VerbRegistry,
    milestone_ceiling: Option<Milestone>,
) -> Result<McpProjection, Vec<McpViolation>> {
    let mut violations = Vec::new();
    let mut rows: Vec<&Verb> = reg.verbs.iter().collect();
    rows.sort_by(|a, b| a.name.cmp(&b.name));

    // 1. Validate required exclusions and unflagged grant flags across all rows.
    for v in &rows {
        if let Some(reason) = must_be_excluded(v)
            && !matches!(v.mcp, Mcp::Excluded { .. })
        {
            violations.push(McpViolation {
                rule: "missing_mcp_excluded",
                target: v.name.clone(),
                detail: reason.to_owned(),
            });
        }
        if matches!(v.mcp, Mcp::Tool { .. }) && !is_robot_docs_resource(v) {
            for arg in &v.args {
                if !arg.grant_flag && GRANT_FLAG_NAMES.contains(&arg.name.as_str()) {
                    violations.push(McpViolation {
                        rule: "unflagged_grant_arg",
                        target: v.name.clone(),
                        detail: format!(
                            "grant flag `{}` must declare `grant_flag = true` so MCP excludes it",
                            arg.name
                        ),
                    });
                }
            }
        }
    }

    // 2. Compute deterministic buckets over the full non-excluded non-resource set.
    let computed_buckets = compute_buckets(&reg.verbs);

    // 3. Validate declared profile (`B3D-FINAL2-01`) and declared cluster == computed bucket,
    //    and collect declared-bucket sizes to catch hand-declared caps (> 7).
    let mut declared_counts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut profile_all_counts: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for v in &rows {
        if is_robot_docs_resource(v) {
            if let Mcp::Tool { profile, .. } = &v.mcp
                && let Some(expected) = table_profile(v)
                && profile != expected
            {
                violations.push(McpViolation {
                    rule: "profile_table_mismatch",
                    target: v.name.clone(),
                    detail: format!(
                        "declared mcp.profile `{profile}` differs from §29.9 table profile `{expected}`"
                    ),
                });
            }
            continue;
        }
        let Mcp::Tool { profile, cluster } = &v.mcp else {
            continue;
        };
        if let Some(expected_prof) = table_profile(v)
            && profile != expected_prof
        {
            violations.push(McpViolation {
                rule: "profile_table_mismatch",
                target: v.name.clone(),
                detail: format!(
                    "declared mcp.profile `{profile}` differs from §29.9 table profile `{expected_prof}`"
                ),
            });
        } else if !PROFILES.contains(&profile.as_str()) {
            violations.push(McpViolation {
                rule: "unknown_profile",
                target: v.name.clone(),
                detail: format!("unknown mcp.profile `{profile}`"),
            });
        }

        declared_counts
            .entry(cluster.clone())
            .or_default()
            .push(v.name.clone());
        profile_all_counts
            .entry(profile.clone())
            .or_default()
            .push(v.name.clone());

        if let Some(expected_bucket) = computed_buckets.get(&v.name)
            && cluster != expected_bucket
        {
            violations.push(McpViolation {
                rule: "declared_cluster_mismatch",
                target: v.name.clone(),
                detail: format!(
                    "declared mcp.cluster `{cluster}` differs from computed bucket `{expected_bucket}`"
                ),
            });
        }
    }

    // 4. Assert <= 7 tools per declared cluster and <= 40 tools per profile (incl. 2 meta-tools).
    for (bucket, members) in &declared_counts {
        if members.len() > MCP_BUCKET {
            violations.push(McpViolation {
                rule: "cluster_cap_exceeded",
                target: bucket.clone(),
                detail: format!(
                    "cluster `{bucket}` has {} tools (> {MCP_BUCKET}): {}",
                    members.len(),
                    members.join(", ")
                ),
            });
        }
    }
    for (profile, members) in &profile_all_counts {
        let total = members.len() + META_TOOLS.len();
        if total > PROFILE_CAP {
            violations.push(McpViolation {
                rule: "profile_cap_exceeded",
                target: profile.clone(),
                detail: format!(
                    "profile `{profile}` has {} cluster tools + {} meta-tools = {total} (> {PROFILE_CAP})",
                    members.len(),
                    META_TOOLS.len()
                ),
            });
        }
    }

    if !violations.is_empty() {
        return Err(violations);
    }

    // 5. Build canonical projection document (filtered by milestone ceiling when provided).
    let mut profiles: BTreeMap<String, ProfileProjection> = BTreeMap::new();
    for p in PROFILES {
        profiles.insert(
            p.to_owned(),
            ProfileProjection {
                meta_tools: META_TOOLS.iter().map(|s| (*s).to_owned()).collect(),
                clusters: BTreeMap::new(),
                total_tools: META_TOOLS.len(),
            },
        );
    }

    let mut resources: BTreeSet<String> = BTreeSet::new();
    let mut emitted_buckets: BTreeMap<String, String> = BTreeMap::new();

    for v in &rows {
        if let Some(ceil) = milestone_ceiling
            && v.milestone > ceil
        {
            continue;
        }
        if is_robot_docs_resource(v) {
            if let Some(topic) = v.name.strip_prefix("robot-docs ") {
                resources.insert(format!("resource://fforest/robot-docs/{topic}"));
            }
            continue;
        }
        if v.name == "capabilities" {
            resources.insert("resource://fforest/capabilities".to_owned());
        } else if v.name == "triage" {
            resources.insert("resource://fforest/triage".to_owned());
        }
        let Mcp::Tool { profile, .. } = &v.mcp else {
            continue;
        };
        let Some(bucket) = computed_buckets.get(&v.name) else {
            continue;
        };
        let projected_args: Vec<String> = v
            .args
            .iter()
            .filter(|a| !a.grant_flag)
            .map(|a| a.name.clone())
            .collect();
        let tool = ProjectedTool {
            name: v.name.clone(),
            profile: profile.clone(),
            bucket: bucket.clone(),
            kind: v.kind.to_string(),
            args: projected_args,
        };
        if let Some(entry) = profiles.get_mut(profile.as_str()) {
            entry.clusters.entry(bucket.clone()).or_default().push(tool);
            entry.total_tools += 1;
        }
        emitted_buckets.insert(v.name.clone(), bucket.clone());
    }

    Ok(McpProjection {
        profiles,
        resources: resources.into_iter().collect(),
        computed_buckets: emitted_buckets,
    })
}

/// Read `verb_milestone_ceiling` from `registries/allowlist.toml` under `root`.
fn active_ceiling(root: &Path) -> Result<Milestone, String> {
    let bytes = fs::read(root.join(ALLOWLIST_TOML))
        .map_err(|e| format!("read {ALLOWLIST_TOML}: {e}"))?;
    let allow = allowlist::parse_allowlist(ALLOWLIST_TOML, &bytes).map_err(|e| e.to_string())?;
    allow
        .row(allow.active)
        .map(|r| r.verb_milestone_ceiling)
        .ok_or_else(|| format!("active allowlist row {:?} missing", allow.active))
}

/// CLI entrypoint for `xtask check-mcp-clusters [--root DIR] [--registry FILE] [--all-milestones] [--json]`.
///
/// Exits `0` when clean, `8` on any `FFOREST-REF-218` violation, `2` on usage error (never `1`).
pub fn main(args: &[String]) -> i32 {
    let mut root = PathBuf::from(".");
    let mut registry_override: Option<PathBuf> = None;
    let mut emit_json = false;
    let mut all_milestones = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("usage: xtask check-mcp-clusters [--root DIR] [--registry FILE] [--all-milestones] [--json]");
                    return 2;
                };
                root = PathBuf::from(val);
                i += 2;
            }
            "--registry" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("usage: xtask check-mcp-clusters [--root DIR] [--registry FILE] [--all-milestones] [--json]");
                    return 2;
                };
                registry_override = Some(PathBuf::from(val));
                i += 2;
            }
            "--json" => {
                emit_json = true;
                i += 1;
            }
            "--all-milestones" => {
                all_milestones = true;
                i += 1;
            }
            other => {
                eprintln!("unknown argument `{other}`");
                eprintln!("usage: xtask check-mcp-clusters [--root DIR] [--registry FILE] [--all-milestones] [--json]");
                return 2;
            }
        }
    }

    let reg_path = registry_override
        .clone()
        .unwrap_or_else(|| root.join(verbs::REGISTRY));
    let reg_label = reg_path.display().to_string();
    let bytes = match fs::read(&reg_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("check-mcp-clusters: read {reg_label}: {e}");
            return 5;
        }
    };
    let reg = match verbs::parse(&reg_label, &bytes) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("FFOREST-REF-218: invalid verb registry {reg_label}: {e:?}");
            return i32::from(EXIT_CODE);
        }
    };

    let ceiling = if all_milestones || registry_override.is_some() {
        None
    } else {
        match active_ceiling(&root) {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("check-mcp-clusters: {e}");
                return i32::from(EXIT_CODE);
            }
        }
    };

    match evaluate(&reg, ceiling) {
        Ok(proj) => {
            if emit_json {
                match proj.to_canonical_json() {
                    Ok(json_bytes) => {
                        let s = String::from_utf8_lossy(&json_bytes);
                        println!("{s}");
                    }
                    Err(e) => {
                        eprintln!("FFOREST-REF-218: encode projection JSON: {e}");
                        return i32::from(EXIT_CODE);
                    }
                }
            } else {
                let tool_count = proj.computed_buckets.len();
                let res_count = proj.resources.len();
                println!(
                    "check-mcp-clusters: ok ({tool_count} tools projected, {res_count} resources)"
                );
            }
            0
        }
        Err(violations) => {
            for v in &violations {
                eprintln!("{}", v.format_line());
            }
            i32::from(EXIT_CODE)
        }
    }
}

/// CLI entrypoint returning `u8` for `xtask::main`.
pub fn check_command(args: &[String]) -> u8 {
    u8::try_from(main(args)).unwrap_or(EXIT_CODE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verbs::{Arg, DryRun, Latency, World};

    fn mk_verb(
        name: &str,
        cluster: &str,
        kind: Kind,
        profile: &str,
        mcp_cluster: &str,
    ) -> Verb {
        Verb {
            name: name.to_owned(),
            aliases: Vec::new(),
            cluster: cluster.to_owned(),
            runs_as: None,
            milestone: Milestone::M1,
            kind,
            action_class: String::new(),
            worlds: vec![World::Sim],
            caveats: Vec::new(),
            input_schema: name.to_owned(),
            output_schema: name.to_owned(),
            latency_class: Latency::FastSync,
            default_timeout_s: 30,
            pagination_supported: false,
            batch_stdin_supported: false,
            refusals: vec!["FFOREST-REF-110".to_owned()],
            exits: vec![0, 2],
            idempotency: "none (read)".to_owned(),
            dry_run: DryRun::NotApplicable,
            confirm_digest_required: false,
            examples: vec![format!("fforest {name} --json")],
            mistakes: vec!["passing invalid flags".to_owned()],
            dont: Vec::new(),
            next_action: String::new(),
            id_discovery: Vec::new(),
            mcp: Mcp::Tool {
                profile: profile.to_owned(),
                cluster: mcp_cluster.to_owned(),
            },
            args: Vec::new(),
            dangerous: Vec::new(),
        }
    }

    fn mk_excluded(name: &str, cluster: &str, kind: Kind, reason: &str) -> Verb {
        let mut v = mk_verb(name, cluster, kind, "core", cluster);
        v.mcp = Mcp::Excluded {
            reason: reason.to_owned(),
        };
        v
    }

    fn sync_declared_buckets(reg: &mut VerbRegistry) {
        let buckets = compute_buckets(&reg.verbs);
        for v in &mut reg.verbs {
            if let Mcp::Tool { cluster, .. } = &mut v.mcp
                && let Some(b) = buckets.get(&v.name)
            {
                *cluster = b.clone();
            }
        }
    }

    #[test]
    fn forest_fixture_7_7_7() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mcp/forest.toml");
        let bytes = fs::read(&fixture).expect("read forest.toml fixture");
        let reg = verbs::parse("forest.toml", &bytes).expect("parse forest.toml");
        assert_eq!(reg.verbs.len(), 21);
        let proj = evaluate(&reg, None).expect("forest fixture must pass");
        let land = &proj.profiles["land"];
        assert_eq!(land.clusters.len(), 3);
        let growth: Vec<&str> = land.clusters["forest.growth"]
            .iter()
            .map(|t| t.name.as_str())
            .collect();
        let inv: Vec<&str> = land.clusters["forest.inventory"]
            .iter()
            .map(|t| t.name.as_str())
            .collect();
        let regime: Vec<&str> = land.clusters["forest.regime"]
            .iter()
            .map(|t| t.name.as_str())
            .collect();
        assert_eq!(
            growth,
            vec![
                "forest growth contrast",
                "forest growth family show",
                "forest growth fit",
                "forest growth forecast register",
                "forest growth project",
                "forest growth skill test",
                "forest growth validity",
            ]
        );
        assert_eq!(
            inv,
            vec![
                "forest inventory assimilate",
                "forest inventory cut",
                "forest inventory drain",
                "forest inventory reconcile",
                "forest inventory rollforward",
                "forest inventory show",
                "forest inventory voi",
            ]
        );
        assert_eq!(
            regime,
            vec![
                "forest regime check",
                "forest regime compare",
                "forest regime compile",
                "forest regime explain",
                "forest regime flip",
                "forest regime search",
                "forest regime treatments",
            ]
        );
    }

    #[test]
    fn admin_excluded_first() {
        let mut verbs = Vec::new();
        for i in 1..=6 {
            verbs.push(mk_verb(
                &format!("claim r{i}"),
                "claim",
                Kind::Read,
                "core",
                "claim",
            ));
        }
        for i in 1..=3 {
            verbs.push(mk_excluded(
                &format!("claim admin{i}"),
                "claim",
                Kind::Admin,
                "admin",
            ));
        }
        let reg = VerbRegistry { verbs };
        let proj = evaluate(&reg, None).expect("6 tools after excluding 3 admin");
        assert_eq!(proj.profiles["core"].clusters.len(), 1);
        assert_eq!(proj.profiles["core"].clusters["claim"].len(), 6);
    }

    #[test]
    fn mirror_and_campaign_rows_must_be_excluded() {
        let mut mirror = mk_verb("data mirror", "data", Kind::Commit, "steward", "data");
        mirror.runs_as = Some(vec!["fforest-mirror".to_owned()]);
        let err1 = evaluate(&VerbRegistry { verbs: vec![mirror] }, None).unwrap_err();
        assert!(err1.iter().any(|v| v.rule == "missing_mcp_excluded"));

        let camp = mk_verb("gym campaign open", "gym", Kind::Commit, "gym", "gym");
        let err2 = evaluate(&VerbRegistry { verbs: vec![camp] }, None).unwrap_err();
        assert!(err2.iter().any(|v| v.rule == "missing_mcp_excluded"));
    }

    #[test]
    fn grant_args_never_projected() {
        let mut v = mk_verb("effect execute", "effect", Kind::Execute, "ops", "effect");
        v.args = vec![
            Arg {
                name: "--confirm".to_owned(),
                id_kind: None,
                grant_flag: false,
            },
            Arg {
                name: "--sign-key".to_owned(),
                id_kind: None,
                grant_flag: true,
            },
        ];
        let proj = evaluate(&VerbRegistry { verbs: vec![v] }, None).expect("pass");
        let tool = &proj.profiles["ops"].clusters["effect"][0];
        assert_eq!(tool.args, vec!["--confirm"]);
    }

    #[test]
    fn kind_split_read_act() {
        let mut verbs = Vec::new();
        for i in 1..=4 {
            verbs.push(mk_verb(
                &format!("forecast item r{i}"),
                "forecast",
                Kind::Read,
                "gym",
                "forecast.item.read",
            ));
        }
        verbs.push(mk_verb(
            "forecast item ex1",
            "forecast",
            Kind::Explain,
            "gym",
            "forecast.item.read",
        ));
        for i in 1..=7 {
            verbs.push(mk_verb(
                &format!("forecast item a{i}"),
                "forecast",
                Kind::Commit,
                "gym",
                "forecast.item.act",
            ));
        }
        let reg = VerbRegistry { verbs };
        let proj = evaluate(&reg, None).expect("kind split");
        assert_eq!(proj.profiles["gym"].clusters["forecast.item.read"].len(), 5);
        assert_eq!(proj.profiles["gym"].clusters["forecast.item.act"].len(), 7);
    }

    #[test]
    fn numbered_blocks_of_seven() {
        let mut verbs = Vec::new();
        for i in 1..=16 {
            verbs.push(mk_verb(
                &format!("gym op{i:02}"),
                "gym",
                Kind::Commit,
                "gym",
                "gym",
            ));
        }
        let mut reg = VerbRegistry { verbs };
        sync_declared_buckets(&mut reg);
        let proj = evaluate(&reg, None).expect("blocks");
        let c = &proj.profiles["gym"].clusters;
        assert_eq!(c["gym.act.1"].len(), 7);
        assert_eq!(c["gym.act.2"].len(), 7);
        assert_eq!(c["gym.act.3"].len(), 2);
        assert_eq!(c["gym.act.1"][0].name, "gym op01");
        assert_eq!(c["gym.act.3"][1].name, "gym op16");
    }

    #[test]
    fn small_subnouns_pack_into_parent() {
        let mut verbs = Vec::new();
        for i in 1..=7 {
            verbs.push(mk_verb(
                &format!("forest growth a{i}"),
                "forest",
                Kind::Read,
                "land",
                "forest.growth",
            ));
        }
        for i in 1..=5 {
            verbs.push(mk_verb(
                &format!("forest misc{i} show"),
                "forest",
                Kind::Read,
                "land",
                "forest",
            ));
        }
        let reg = VerbRegistry { verbs };
        let proj = evaluate(&reg, None).expect("pack");
        assert_eq!(proj.profiles["land"].clusters["forest.growth"].len(), 7);
        assert_eq!(proj.profiles["land"].clusters["forest"].len(), 5);
    }

    #[test]
    fn gym_qualify_lands_in_gym_act() {
        let verbs = vec![
            mk_verb("gym qualify", "gym", Kind::Commit, "gym", "gym.act"),
            mk_verb("gym discover run", "gym", Kind::Commit, "gym", "gym.act"),
            mk_verb("gym score show", "gym", Kind::Read, "gym", "gym.read"),
            mk_verb("gym receipt show", "gym", Kind::Read, "gym", "gym.read"),
            mk_verb("gym ledger show", "gym", Kind::Read, "gym", "gym.read"),
            mk_verb("gym arena status", "gym", Kind::Read, "gym", "gym.read"),
            mk_verb("gym world show", "gym", Kind::Read, "gym", "gym.read"),
            mk_verb("gym policy check", "gym", Kind::Commit, "gym", "gym.act"),
        ];
        let reg = VerbRegistry { verbs };
        let proj = evaluate(&reg, None).expect("gym qualify -> gym.act");
        assert!(
            proj.profiles["gym"].clusters["gym.act"]
                .iter()
                .any(|t| t.name == "gym qualify")
        );
    }

    #[test]
    fn declared_cluster_must_equal_computed() {
        let mut verbs = Vec::new();
        for i in 1..=8 {
            verbs.push(mk_verb(
                &format!("gym op{i}"),
                "gym",
                Kind::Commit,
                "gym",
                if i == 1 { "gym.read" } else { "gym.act.1" },
            ));
        }
        let err = evaluate(&VerbRegistry { verbs }, None).unwrap_err();
        assert!(err.iter().any(|v| v.rule == "declared_cluster_mismatch"));
    }

    #[test]
    fn meta_tools_count_toward_40() {
        // 38 tools + 2 meta-tools = 40 -> passes
        let mut verbs38 = Vec::new();
        for i in 1..=38 {
            verbs38.push(mk_verb(
                &format!("world op{i:02}"),
                "world",
                Kind::Read,
                "ops",
                "world",
            ));
        }
        let mut reg38 = VerbRegistry { verbs: verbs38 };
        sync_declared_buckets(&mut reg38);
        let proj38 = evaluate(&reg38, None).expect("38 + 2 = 40 passes");
        assert_eq!(proj38.profiles["ops"].total_tools, 40);
        for tools in proj38.profiles["ops"].clusters.values() {
            assert!(tools.iter().all(|t| !META_TOOLS.contains(&t.name.as_str())));
        }

        // 39 tools + 2 meta-tools = 41 -> fails
        reg38.verbs.push(mk_verb(
            "world op39",
            "world",
            Kind::Read,
            "ops",
            "world",
        ));
        sync_declared_buckets(&mut reg38);
        let err39 = evaluate(&reg38, None).unwrap_err();
        assert!(err39.iter().any(|v| v.rule == "profile_cap_exceeded"));
    }

    #[test]
    fn one_profile_per_row() {
        let reg = VerbRegistry {
            verbs: vec![
                mk_verb("claim show", "claim", Kind::Read, "core", "claim"),
                mk_verb("world show", "world", Kind::Read, "ops", "world"),
            ],
        };
        let proj = evaluate(&reg, None).expect("ok");
        assert!(proj.profiles["core"].clusters.contains_key("claim"));
        assert!(!proj.profiles["ops"].clusters.contains_key("claim"));
        assert!(proj.profiles["ops"].clusters.contains_key("world"));
    }

    #[test]
    fn exclusion_required_set() {
        let cases = vec![
            mk_verb("claim nuke", "claim", Kind::Admin, "core", "claim"),
            {
                let mut v = mk_verb("gym seal", "gym", Kind::Commit, "gym", "gym");
                v.runs_as = Some(vec!["qual:admin".to_owned()]);
                v
            },
            {
                let mut v = mk_verb("data fetch", "data", Kind::Commit, "steward", "data");
                v.runs_as = Some(vec!["fforest-mirror".to_owned()]);
                v
            },
            mk_verb("carbon mint", "carbon", Kind::Commit, "steward", "carbon"),
            mk_verb("gym campaign close", "gym", Kind::Commit, "gym", "gym"),
            mk_verb("world token issue", "world", Kind::Commit, "ops", "world"),
            mk_verb("ledger act commit", "ledger", Kind::Commit, "gym", "ledger"),
        ];
        for c in cases {
            let name = c.name.clone();
            let err = evaluate(&VerbRegistry { verbs: vec![c] }, None)
                .expect_err(&format!("{name} must fail without mcp.excluded"));
            assert!(
                err.iter().any(|v| v.rule == "missing_mcp_excluded"),
                "{name}: {err:?}"
            );
        }
    }

    #[test]
    fn substrate_rows_pack() {
        let mut verbs = vec![
            mk_verb("substrate crate contract", "substrate", Kind::Read, "core", "substrate"),
            mk_verb("substrate drift", "substrate", Kind::Read, "core", "substrate"),
            mk_excluded("substrate drift record", "substrate", Kind::Prepare, "checkout only"),
            mk_verb("substrate lift list", "substrate", Kind::Read, "core", "substrate"),
            mk_verb("substrate lift verify", "substrate", Kind::Read, "core", "substrate"),
            mk_verb("substrate scope status", "substrate", Kind::Read, "core", "substrate"),
            mk_verb("substrate status", "substrate", Kind::Read, "core", "substrate"),
        ];
        let proj = evaluate(&VerbRegistry { verbs: verbs.clone() }, None).expect("6 reads in substrate");
        assert_eq!(proj.profiles["core"].clusters["substrate"].len(), 6);
        assert_eq!(proj.profiles["core"].total_tools, 8); // 6 + 2 meta-tools

        // Adding 2 more reads (8 total) breaks unchanged declared cluster `substrate`.
        verbs.push(mk_verb("substrate extra1", "substrate", Kind::Read, "core", "substrate"));
        verbs.push(mk_verb("substrate extra2", "substrate", Kind::Read, "core", "substrate"));
        let err = evaluate(&VerbRegistry { verbs }, None).unwrap_err();
        assert!(err.iter().any(|v| v.rule == "declared_cluster_mismatch"));
    }

    #[test]
    fn root_rows_own_cluster() {
        let reg = VerbRegistry {
            verbs: vec![
                mk_verb("brief", "brief", Kind::Read, "core", "brief"),
                mk_verb("brief stand", "brief", Kind::Read, "core", "brief"),
            ],
        };
        let proj = evaluate(&reg, None).expect("brief rows");
        assert_eq!(proj.profiles["core"].clusters["brief"].len(), 2);
    }

    #[test]
    fn cluster_cap_violation_fails() {
        let mut verbs = Vec::new();
        for i in 1..=8 {
            verbs.push(mk_verb(
                &format!("claim r{i}"),
                "claim",
                Kind::Read,
                "core",
                "claim",
            ));
        }
        let err = evaluate(&VerbRegistry { verbs }, None).unwrap_err();
        assert!(err.iter().any(|v| v.rule == "cluster_cap_exceeded"));
    }

    #[test]
    fn profile_cap_violation_fails() {
        let mut verbs = Vec::new();
        for i in 1..=41 {
            verbs.push(mk_verb(
                &format!("world op{i:02}"),
                "world",
                Kind::Read,
                "ops",
                "world",
            ));
        }
        let mut reg = VerbRegistry { verbs };
        sync_declared_buckets(&mut reg);
        let err = evaluate(&reg, None).unwrap_err();
        assert!(err.iter().any(|v| v.rule == "profile_cap_exceeded"));
    }

    #[test]
    fn profile_table_mismatch_fails() {
        let wrong = mk_verb("data catalog", "data", Kind::Read, "core", "data");
        let err = evaluate(&VerbRegistry { verbs: vec![wrong] }, None).unwrap_err();
        assert!(err.iter().any(|v| v.rule == "profile_table_mismatch"));

        let wrong_brief = mk_verb("brief company", "brief", Kind::Read, "core", "brief");
        let err2 = evaluate(&VerbRegistry { verbs: vec![wrong_brief] }, None).unwrap_err();
        assert!(err2.iter().any(|v| v.rule == "profile_table_mismatch"));
    }

    #[test]
    fn robot_docs_are_resources() {
        let reg = VerbRegistry {
            verbs: vec![
                mk_verb("robot-docs guide", "robot-docs", Kind::Read, "core", "robot-docs"),
                mk_verb("robot-docs schema", "robot-docs", Kind::Read, "core", "robot-docs"),
            ],
        };
        let proj = evaluate(&reg, None).expect("robot-docs");
        assert!(proj.computed_buckets.is_empty());
        assert_eq!(
            proj.resources,
            vec![
                "resource://fforest/robot-docs/guide",
                "resource://fforest/robot-docs/schema",
            ]
        );
    }

    #[test]
    fn projection_deterministic() {
        let base_verbs = vec![
            mk_verb("claim a", "claim", Kind::Read, "core", "claim"),
            mk_verb("claim b", "claim", Kind::Read, "core", "claim"),
            mk_verb("world a", "world", Kind::Read, "ops", "world"),
            mk_verb("robot-docs guide", "robot-docs", Kind::Read, "core", "robot-docs"),
        ];
        let mut rev = base_verbs.clone();
        rev.reverse();
        let j1 = evaluate(&VerbRegistry { verbs: base_verbs }, None)
            .expect("ok")
            .to_canonical_json()
            .expect("json");
        let j2 = evaluate(&VerbRegistry { verbs: rev }, None)
            .expect("ok")
            .to_canonical_json()
            .expect("json");
        assert_eq!(j1, j2);
    }

    // --- Property & metamorphic tests ---

    #[test]
    fn prop_random_registries_caps_and_no_tool_lost() {
        let clusters = [
            ("claim", "core"),
            ("world", "ops"),
            ("forest", "land"),
            ("gym", "gym"),
            ("value", "finance"),
            ("data", "steward"),
        ];
        let subs = ["alpha", "beta", "gamma", "delta", "eps"];
        let kinds = [Kind::Read, Kind::Explain, Kind::Plan, Kind::Prepare, Kind::Commit];
        let mut state: u64 = 0x517c_c1b7_2722_0a95;
        let mut next_u64 = || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            state
        };

        for trial in 0..25 {
            let n = 10 + (next_u64() as usize % 90);
            let mut verbs = Vec::new();
            let mut used_names = BTreeSet::new();
            let mut per_profile: BTreeMap<&str, usize> = BTreeMap::new();
            for idx in 0..n {
                let (cl, prof) = clusters[(next_u64() as usize) % clusters.len()];
                if *per_profile.get(prof).unwrap_or(&0) >= 38 {
                    continue;
                }
                let sub = subs[(next_u64() as usize) % subs.len()];
                let name = format!("{cl} {sub} op{trial}_{idx}");
                if !used_names.insert(name.clone()) {
                    continue;
                }
                let is_excl = (next_u64() % 7) == 0;
                if is_excl {
                    verbs.push(mk_excluded(&name, cl, Kind::Admin, "admin"));
                } else {
                    let kind = kinds[(next_u64() as usize) % kinds.len()];
                    let mut v = mk_verb(&name, cl, kind, prof, cl);
                    v.args = vec![
                        Arg {
                            name: "--id".to_owned(),
                            id_kind: None,
                            grant_flag: false,
                        },
                        Arg {
                            name: "--sign-key".to_owned(),
                            id_kind: None,
                            grant_flag: true,
                        },
                    ];
                    verbs.push(v);
                    *per_profile.entry(prof).or_default() += 1;
                }
            }
            let mut reg = VerbRegistry { verbs };
            sync_declared_buckets(&mut reg);
            let expected_tools: BTreeSet<String> = reg
                .verbs
                .iter()
                .filter(|v| matches!(v.mcp, Mcp::Tool { .. }))
                .map(|v| v.name.clone())
                .collect();
            let proj = evaluate(&reg, None).expect("random valid registry");
            let mut seen = BTreeSet::new();
            for p in proj.profiles.values() {
                assert!(p.total_tools <= PROFILE_CAP);
                for tools in p.clusters.values() {
                    assert!(tools.len() <= MCP_BUCKET);
                    for t in tools {
                        assert!(!t.args.contains(&"--sign-key".to_owned()));
                        assert!(seen.insert(t.name.clone()), "duplicate tool {}", t.name);
                    }
                }
            }
            assert_eq!(seen, expected_tools, "no tool lost or added");
        }
    }

    #[test]
    fn prop_metamorphic_excluded_and_rename_invariance() {
        let mut base = VerbRegistry {
            verbs: vec![
                mk_verb("claim alpha", "claim", Kind::Read, "core", "claim"),
                mk_verb("claim beta", "claim", Kind::Read, "core", "claim"),
                mk_verb("claim gamma", "claim", Kind::Read, "core", "claim"),
            ],
        };
        let j_base = evaluate(&base, None).expect("base").to_canonical_json().expect("json");
        base.verbs.push(mk_excluded("claim admin-op", "claim", Kind::Admin, "admin"));
        let j_with_excl = evaluate(&base, None)
            .expect("with excluded")
            .to_canonical_json()
            .expect("json");
        assert_eq!(j_base, j_with_excl, "adding excluded row must not change projection");

        // Renaming a leaf within its bucket keeps it in the same bucket, re-sorted.
        let renamed = VerbRegistry {
            verbs: vec![
                mk_verb("claim alpha", "claim", Kind::Read, "core", "claim"),
                mk_verb("claim zeta", "claim", Kind::Read, "core", "claim"),
                mk_verb("claim gamma", "claim", Kind::Read, "core", "claim"),
            ],
        };
        let proj = evaluate(&renamed, None).expect("renamed");
        let names: Vec<&str> = proj.profiles["core"].clusters["claim"]
            .iter()
            .map(|t| t.name.as_str())
            .collect();
        assert_eq!(names, vec!["claim alpha", "claim gamma", "claim zeta"]);
    }
}
