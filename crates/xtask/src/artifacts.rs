//! `xtask check-artifacts` (§0.5, BD-626; review A01; B3D-WP-00-26). Every bead declares the formats, registries and
//! binaries it produces and consumes, as br labels `produces:<artifact>` and `consumes:<artifact>` or the single label
//! `artifacts:none`; every xtask check declares in the [`crate::ci::CHECKS`] table, and its declarations count as its
//! registering bead's. An `<artifact>` is an App. H.2 FMT id (`FMT-LIFT-1`), `reg:<stem>` for an App. H.1
//! `registries/<stem>.toml` that has no FMT id (`reg:refusals`), or `bin:<name>` (`bin:xtask`).
//!
//! The check reads `.beads/issues.jsonl` (it never edits the tracker) and exits 8 when:
//!
//! - a consumed artifact has no producer at all, or no producer among the consumer's ancestors in the br `blocks`
//!   graph (parent-child and related edges never count); several producers pass when any one is an ancestor, and a
//!   bead may consume what it produces itself;
//! - a closed bead has no declaration (an open one is listed and leaves the exit unchanged);
//! - a declaration is malformed: an id outside App. H.2/H.1, a `reg:` stem whose registry has an FMT id, a label
//!   outside br's rule, `artifacts:none` beside a `produces:`/`consumes:` declaration, or a check-table row whose
//!   registering bead is not in the tracker;
//! - a dependency's metadata kind is not epistemic, legal, technical or sequencing, or a `sequencing` edge is not a
//!   `blocks` edge (manual scheduling edges are `blocks` edges with kind `sequencing`, never br's `related`).
//!
//! It prints the derived implementation graph (producer → consumer, with the artifact on each edge), the `blocks`
//! edge counts by kind with the sequencing edges listed separately, the edges no artifact explains (counted; listed
//! where both ends are declared) and the undeclared open beads.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use crate::registries::{self, Doc};
use crate::{ci, p8, toml};

pub const ISSUES: &str = ".beads/issues.jsonl";
/// Where `bash e2e/check_artifacts.sh` stages a copy of [`ISSUES`] before it runs cargo: rch does not sync `.beads/`
/// to its workers, so tests that read the real tracker read this copy there (gitignored, under `e2e/logs/`).
pub const STAGED_ISSUES: &str = "e2e/logs/tracker/issues.jsonl";
/// Verification failure (no refusal code is named for this check).
pub const EXIT_CODE: u8 = 8;
pub const NONE_LABEL: &str = "artifacts:none";
pub const PRODUCES: &str = "produces:";
pub const CONSUMES: &str = "consumes:";
/// The §41.2 prerequisite kinds a dependency's metadata may carry.
pub const KINDS: [&str; 4] = ["epistemic", "legal", "technical", "sequencing"];
/// br's label rule: letters, digits, `-`, `_` and `:`, at most 50 characters.
pub const LABEL_MAX: usize = 50;

/// An input that cannot be read or decoded (`exit` 5), or a check table outside the TOML subset (8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub exit: u8,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

fn unreadable(message: impl Into<String>) -> LoadError {
    LoadError {
        exit: 5,
        message: format!("check-artifacts: {}", message.into()),
    }
}

// ------------------------------------------------------------------------------------------------ catalogue

/// The valid artifact ids: App. H.2 FMT ids and App. H.1 registry stems.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalogue {
    /// FMT ids: the part registers' `FMT-` lines (App. H.2 is generated from them) and those App. H.1 names.
    pub fmt: BTreeSet<String>,
    /// `registries/<stem>.toml` rows of App. H.1 with no FMT id.
    pub reg: BTreeSet<String>,
    /// App. H.1 registries that have an FMT id: stem → id (declared by the id).
    pub reg_fmt: BTreeMap<String, String>,
}

/// The catalogue of the plan parts.
pub fn catalogue(parts: &[Doc]) -> Result<Catalogue, LoadError> {
    let secs = registries::sections(parts);
    let rows = registries::h1_rows(parts, &secs).map_err(|e| LoadError {
        exit: e.exit(),
        message: e.to_string(),
    })?;
    let mut cat = Catalogue::default();
    let (lines, _) = registries::register_lines(parts);
    cat.fmt.extend(
        lines
            .into_iter()
            .map(|l| l.id)
            .filter(|id| id.starts_with("FMT-")),
    );
    for r in rows {
        let line = parts
            .iter()
            .find(|d| d.file == r.file)
            .and_then(|d| d.text.lines().nth(r.line - 1))
            .unwrap_or("");
        let first = line
            .trim()
            .trim_start_matches('|')
            .split('|')
            .next()
            .unwrap_or("");
        let fmt_id = first.find("(FMT-").map(|i| {
            first[i + 1..]
                .split(')')
                .next()
                .unwrap_or("")
                .trim()
                .to_owned()
        });
        if let Some(id) = &fmt_id {
            cat.fmt.insert(id.clone());
        }
        if let Some(stem) = r
            .path
            .strip_prefix("registries/")
            .and_then(|p| p.strip_suffix(".toml"))
        {
            match fmt_id {
                Some(id) => {
                    cat.reg_fmt.insert(stem.to_owned(), id);
                }
                None => {
                    cat.reg.insert(stem.to_owned());
                }
            }
        }
    }
    if cat.fmt.is_empty() {
        return Err(unreadable(
            "the plan parts name no FMT id (App. H.2 is empty)",
        ));
    }
    Ok(cat)
}

/// Whether `label` fits br's label rule.
pub fn label_ok(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= LABEL_MAX
        && label
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
}

/// Check one artifact id against the grammar and the catalogue.
pub fn check_artifact(cat: &Catalogue, a: &str) -> Result<(), String> {
    if let Some(stem) = a.strip_prefix("reg:") {
        if let Some(id) = cat.reg_fmt.get(stem) {
            return Err(format!(
                "`{a}`: registries/{stem}.toml has an FMT id; declare `{id}`"
            ));
        }
        if !cat.reg.contains(stem) {
            return Err(format!("`{a}`: registries/{stem}.toml has no App. H.1 row"));
        }
        return Ok(());
    }
    if let Some(name) = a.strip_prefix("bin:") {
        let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        return if ok {
            Ok(())
        } else {
            Err(format!(
                "`{a}` is not `bin:<name>` (lowercase letters, digits and `-`)"
            ))
        };
    }
    if a.starts_with("FMT-") {
        return if cat.fmt.contains(a) {
            Ok(())
        } else {
            Err(format!("`{a}` is not an App. H.2 format id"))
        };
    }
    Err(format!(
        "`{a}` is not an FMT id, `reg:<stem>` or `bin:<name>`"
    ))
}

// ------------------------------------------------------------------------------------------------ tracker

/// One dependency of an issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dep {
    /// The issue depended on (it comes first).
    pub on: String,
    /// br's dependency type: `blocks`, `parent-child`, `related`, ….
    pub dep_type: String,
    /// The metadata `kind`, if any.
    pub kind: Option<String>,
}

/// One tracker issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub id: String,
    /// `external_ref`: the plan id (`BD-007`), or empty.
    pub plan_id: String,
    pub status: String,
    pub labels: Vec<String>,
    pub deps: Vec<Dep>,
}

impl Issue {
    /// `BD-007 (ff-bd-007-zw2)`, or the br id alone.
    pub fn display(&self) -> String {
        if self.plan_id.is_empty() {
            self.id.clone()
        } else {
            format!("{} ({})", self.plan_id, self.id)
        }
    }

    fn short(&self) -> &str {
        if self.plan_id.is_empty() {
            &self.id
        } else {
            &self.plan_id
        }
    }
}

fn metadata_kind(
    file: &str,
    line: usize,
    v: Option<&p8::Value>,
) -> Result<Option<String>, LoadError> {
    let obj = match v {
        None | Some(p8::Value::Null) => return Ok(None),
        Some(p8::Value::Str(s)) if s.trim().is_empty() => return Ok(None),
        Some(p8::Value::Str(s)) => p8::parse_lenient(s.as_bytes()).map_err(|e| {
            unreadable(format!(
                "{file}:{line}: dependency metadata is not JSON: {e}"
            ))
        })?,
        Some(other) => other.clone(),
    };
    Ok(obj
        .get("kind")
        .and_then(p8::Value::as_str)
        .map(str::to_owned))
}

/// Decode br's JSONL export (one issue per line).
pub fn parse_issues(file: &str, text: &str) -> Result<Vec<Issue>, LoadError> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let n = i + 1;
        let v = p8::parse_lenient(line.as_bytes())
            .map_err(|e| unreadable(format!("{file}:{n}: {e}")))?;
        let s = |k: &str| {
            v.get(k)
                .and_then(p8::Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        let id = s("id");
        if id.is_empty() {
            return Err(unreadable(format!("{file}:{n}: an issue has no `id`")));
        }
        let labels = v
            .get("labels")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
            .iter()
            .filter_map(p8::Value::as_str)
            .map(str::to_owned)
            .collect();
        let mut deps = Vec::new();
        for d in v
            .get("dependencies")
            .and_then(p8::Value::as_array)
            .unwrap_or(&[])
        {
            deps.push(Dep {
                on: d
                    .get("depends_on_id")
                    .and_then(p8::Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                dep_type: d
                    .get("type")
                    .and_then(p8::Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                kind: metadata_kind(file, n, d.get("metadata"))?,
            });
        }
        out.push(Issue {
            id,
            plan_id: s("external_ref"),
            status: s("status"),
            labels,
            deps,
        });
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------ check table

/// One check-table row's declarations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckDecl {
    pub name: String,
    /// The registering bead's plan id.
    pub bead: String,
    pub produces: Vec<String>,
    pub consumes: Vec<String>,
}

/// xtask's own check table.
pub fn table() -> Vec<CheckDecl> {
    let v = |xs: &[&str]| xs.iter().map(|s| (*s).to_owned()).collect();
    ci::CHECKS
        .iter()
        .map(|c| CheckDecl {
            name: c.name.to_owned(),
            bead: c.bead.to_owned(),
            produces: v(c.produces),
            consumes: v(c.consumes),
        })
        .collect()
}

/// A check table as TOML `[[check]]` rows (`name`, `bead`, optional `argv`, `produces`, `consumes`), for fixtures.
pub fn parse_checks(file: &str, bytes: &[u8]) -> Result<Vec<CheckDecl>, LoadError> {
    let doc = toml::parse(file, bytes).map_err(|v| LoadError {
        exit: EXIT_CODE,
        message: v.to_string(),
    })?;
    let bad = |m: String| LoadError {
        exit: EXIT_CODE,
        message: format!("check-artifacts: {file}: {m}"),
    };
    let strs = |v: Option<&toml::Value>, key: &str| -> Result<Vec<String>, LoadError> {
        match v {
            None => Ok(Vec::new()),
            Some(toml::Value::Array(xs)) => xs
                .iter()
                .map(|x| match x {
                    toml::Value::Str(s) => Ok(s.clone()),
                    _ => Err(bad(format!("`{key}` holds a non-string"))),
                })
                .collect(),
            Some(_) => Err(bad(format!("`{key}` must be an array of strings"))),
        }
    };
    let mut out = Vec::new();
    for (key, value) in &doc.root.entries {
        let toml::Value::Array(rows) = value else {
            return Err(bad(format!("top-level `{key}` is not [[check]] rows")));
        };
        if key != "check" {
            return Err(bad(format!("top-level `{key}` is not [[check]] rows")));
        }
        for row in rows {
            let toml::Value::Table(t) = row else {
                return Err(bad("a [[check]] row is not a table".to_owned()));
            };
            if let Some((k, _)) = t.entries.iter().find(|(k, _)| {
                !matches!(
                    k.as_str(),
                    "name" | "bead" | "argv" | "produces" | "consumes"
                )
            }) {
                return Err(bad(format!("a [[check]] row has unknown key `{k}`")));
            }
            let s = |k: &str| match t.get(k) {
                Some(toml::Value::Str(s)) => Ok(s.clone()),
                _ => Err(bad(format!("a [[check]] row has no string `{k}`"))),
            };
            out.push(CheckDecl {
                name: s("name")?,
                bead: s("bead")?,
                produces: strs(t.get("produces"), "produces")?,
                consumes: strs(t.get("consumes"), "consumes")?,
            });
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------ evaluation

/// A derived implementation edge: `producer` writes `artifact`, `consumer` reads it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ImplEdge {
    pub producer: String,
    pub consumer: String,
    pub artifact: String,
}

/// The result of a check.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub beads: usize,
    pub declared: usize,
    pub checks: usize,
    /// Open beads with no declaration (plan ids, else br ids), sorted.
    pub undeclared_open: Vec<String>,
    pub impl_edges: Vec<ImplEdge>,
    /// `blocks` edges per metadata kind (`none` when unset).
    pub kinds: BTreeMap<String, usize>,
    /// The `blocks` edges of kind `sequencing`: (dependent, prerequisite).
    pub sequencing: Vec<(String, String)>,
    /// Non-sequencing `blocks` edges no artifact explains (the prerequisite produces nothing the dependent consumes).
    pub unexplained: usize,
    /// The unexplained edges whose two ends are both declared: (dependent, prerequisite, kind).
    pub unexplained_declared: Vec<(String, String, String)>,
    pub failures: Vec<String>,
}

#[derive(Default, Clone)]
struct Decls {
    produces: BTreeSet<String>,
    consumes: BTreeSet<String>,
    none: bool,
}

impl Decls {
    fn declared(&self) -> bool {
        self.none || !self.produces.is_empty() || !self.consumes.is_empty()
    }
}

/// The `blocks` ancestors of issue `i` (`adj[i]` lists what `i` blocks on).
fn ancestors(adj: &[Vec<usize>], i: usize) -> BTreeSet<usize> {
    let mut seen = BTreeSet::new();
    let mut stack: Vec<usize> = adj[i].clone();
    while let Some(j) = stack.pop() {
        if seen.insert(j) {
            stack.extend(adj[j].iter().copied());
        }
    }
    seen
}

/// The rules over decoded inputs.
pub fn evaluate(cat: &Catalogue, issues: &[Issue], checks: &[CheckDecl]) -> Outcome {
    let issues: Vec<&Issue> = issues.iter().filter(|i| i.status != "tombstone").collect();
    let index: BTreeMap<&str, usize> = issues
        .iter()
        .enumerate()
        .map(|(k, i)| (i.id.as_str(), k))
        .collect();
    let by_plan: BTreeMap<&str, usize> = issues
        .iter()
        .enumerate()
        .filter(|(_, i)| !i.plan_id.is_empty())
        .map(|(k, i)| (i.plan_id.as_str(), k))
        .collect();
    let mut failures = Vec::new();
    let mut decls = vec![Decls::default(); issues.len()];

    let add = |decls: &mut [Decls],
               failures: &mut Vec<String>,
               k: usize,
               produce: bool,
               artifact: &str,
               origin: &str| {
        match check_artifact(cat, artifact) {
            Ok(()) => {
                let d = &mut decls[k];
                let set = if produce {
                    &mut d.produces
                } else {
                    &mut d.consumes
                };
                set.insert(artifact.to_owned());
            }
            Err(e) => failures.push(format!("{} {origin}: {e}", issues[k].display())),
        }
    };
    for (k, issue) in issues.iter().enumerate() {
        for label in &issue.labels {
            let (produce, artifact) = if label == NONE_LABEL {
                decls[k].none = true;
                continue;
            } else if let Some(a) = label.strip_prefix(PRODUCES) {
                (true, a)
            } else if let Some(a) = label.strip_prefix(CONSUMES) {
                (false, a)
            } else {
                continue;
            };
            if !label_ok(label) {
                failures.push(format!(
                    "{}: label `{label}` breaks br's label rule (letters, digits, `-`, `_`, `:`; at most {LABEL_MAX})",
                    issue.display()
                ));
                continue;
            }
            add(
                &mut decls,
                &mut failures,
                k,
                produce,
                artifact,
                &format!("label `{label}`"),
            );
        }
    }
    for c in checks {
        let Some(&k) = by_plan.get(c.bead.as_str()) else {
            failures.push(format!(
                "check-table row `{}`: registering bead `{}` is not in the tracker",
                c.name, c.bead
            ));
            continue;
        };
        for a in &c.produces {
            add(
                &mut decls,
                &mut failures,
                k,
                true,
                a,
                &format!("check-table row `{}` produces", c.name),
            );
        }
        for a in &c.consumes {
            add(
                &mut decls,
                &mut failures,
                k,
                false,
                a,
                &format!("check-table row `{}` consumes", c.name),
            );
        }
    }

    // Declared or not.
    let mut undeclared_open = Vec::new();
    for (k, issue) in issues.iter().enumerate() {
        let d = &decls[k];
        if d.none && (!d.produces.is_empty() || !d.consumes.is_empty()) {
            failures.push(format!(
                "{}: `{NONE_LABEL}` beside produces/consumes declarations ({})",
                issue.display(),
                d.produces
                    .iter()
                    .chain(&d.consumes)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !d.declared() {
            if issue.status == "closed" {
                failures.push(format!(
                    "closed bead {} has no declaration (labels `produces:<artifact>`/`consumes:<artifact>`, or \
                     `{NONE_LABEL}`)",
                    issue.display()
                ));
            } else {
                undeclared_open.push(issue.short().to_owned());
            }
        }
    }

    // Ancestry over `blocks` edges only.
    let adj: Vec<Vec<usize>> = issues
        .iter()
        .map(|i| {
            i.deps
                .iter()
                .filter(|d| d.dep_type == "blocks")
                .filter_map(|d| index.get(d.on.as_str()).copied())
                .collect()
        })
        .collect();
    let mut producers: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (k, d) in decls.iter().enumerate() {
        for a in &d.produces {
            producers.entry(a.as_str()).or_default().push(k);
        }
    }
    let mut impl_edges = Vec::new();
    for (k, d) in decls.iter().enumerate() {
        let mut anc = None;
        for a in &d.consumes {
            if d.produces.contains(a) {
                continue; // a bead may read what it writes itself
            }
            let Some(ps) = producers.get(a.as_str()) else {
                failures.push(format!(
                    "{} consumes `{a}`, which no bead produces (no `produces:{a}` label or check-table row)",
                    issues[k].display()
                ));
                continue;
            };
            let anc = anc.get_or_insert_with(|| ancestors(&adj, k));
            let hits: Vec<usize> = ps.iter().copied().filter(|p| anc.contains(p)).collect();
            if hits.is_empty() {
                failures.push(format!(
                    "{} consumes `{a}`, but no producer of it is among its `blocks` ancestors (producers: {}); add \
                     the `blocks` edge, or move the producer upstream",
                    issues[k].display(),
                    ps.iter().map(|p| issues[*p].display()).collect::<Vec<_>>().join(", ")
                ));
            }
            for p in hits {
                impl_edges.push(ImplEdge {
                    producer: issues[p].short().to_owned(),
                    consumer: issues[k].short().to_owned(),
                    artifact: a.clone(),
                });
            }
        }
    }

    // Edge kinds.
    let mut kinds: BTreeMap<String, usize> = ["none"]
        .iter()
        .chain(KINDS.iter())
        .map(|k| ((*k).to_owned(), 0))
        .collect();
    let (mut sequencing, mut unexplained, mut unexplained_declared) = (Vec::new(), 0, Vec::new());
    for (k, issue) in issues.iter().enumerate() {
        for dep in &issue.deps {
            let kind = dep.kind.as_deref().unwrap_or("none");
            if dep.kind.is_some() && !KINDS.contains(&kind) {
                failures.push(format!(
                    "{} → {}: dependency kind `{kind}` is not epistemic, legal, technical or sequencing",
                    issue.display(),
                    dep.on
                ));
                continue;
            }
            if dep.dep_type != "blocks" {
                if kind == "sequencing" {
                    failures.push(format!(
                        "{} → {}: a sequencing edge must be a `blocks` edge, not `{}`",
                        issue.display(),
                        dep.on,
                        dep.dep_type
                    ));
                }
                continue;
            }
            *kinds.entry(kind.to_owned()).or_default() += 1;
            let target = index.get(dep.on.as_str()).copied();
            let to = target.map_or(dep.on.clone(), |t| issues[t].short().to_owned());
            if kind == "sequencing" {
                sequencing.push((issue.short().to_owned(), to));
                continue;
            }
            let explained = target.is_some_and(|t| {
                decls[k]
                    .consumes
                    .iter()
                    .any(|a| decls[t].produces.contains(a))
            });
            if !explained {
                unexplained += 1;
                if decls[k].declared() && target.is_some_and(|t| decls[t].declared()) {
                    unexplained_declared.push((issue.short().to_owned(), to, kind.to_owned()));
                }
            }
        }
    }

    impl_edges.sort();
    impl_edges.dedup();
    sequencing.sort();
    unexplained_declared.sort();
    undeclared_open.sort();
    Outcome {
        beads: issues.len(),
        declared: decls.iter().filter(|d| d.declared()).count(),
        checks: checks.len(),
        undeclared_open,
        impl_edges,
        kinds,
        sequencing,
        unexplained,
        unexplained_declared,
        failures,
    }
}

// ------------------------------------------------------------------------------------------------ command

/// The tracker export under `root`: [`ISSUES`] when present, else the staged copy [`STAGED_ISSUES`] (tests on an
/// rch worker). A caller that finds neither fails on the read; it never skips.
pub fn tracker_export(root: &Path) -> PathBuf {
    let real = root.join(ISSUES);
    if real.is_file() {
        real
    } else {
        root.join(STAGED_ISSUES)
    }
}

/// The inputs: the catalogue from `root`'s plan parts, the issues, and a check table (xtask's own when None).
pub fn check(
    root: &Path,
    issues: Option<&Path>,
    checks: Option<&Path>,
) -> Result<Outcome, LoadError> {
    let parts = registries::load_parts(root).map_err(|e| LoadError {
        exit: e.exit(),
        message: e.to_string(),
    })?;
    let cat = catalogue(&parts)?;
    let issues_path = issues.map_or_else(|| root.join(ISSUES), Path::to_path_buf);
    let text = fs::read_to_string(&issues_path)
        .map_err(|e| unreadable(format!("`{}`: {e}", issues_path.display())))?;
    let issues = parse_issues(&issues_path.display().to_string(), &text)?;
    let table = match checks {
        None => table(),
        Some(p) => {
            let bytes = fs::read(p).map_err(|e| unreadable(format!("`{}`: {e}", p.display())))?;
            parse_checks(&p.display().to_string(), &bytes)?
        }
    };
    Ok(evaluate(&cat, &issues, &table))
}

/// The report lines (stdout).
pub fn report(o: &Outcome) -> Vec<String> {
    let mut out: Vec<String> = o
        .impl_edges
        .iter()
        .map(|e| format!("impl {} -> {} {}", e.producer, e.consumer, e.artifact))
        .collect();
    out.extend(
        o.sequencing
            .iter()
            .map(|(a, b)| format!("sequencing {a} -> {b}")),
    );
    out.extend(
        o.unexplained_declared
            .iter()
            .map(|(a, b, k)| format!("unexplained {a} -> {b} (kind {k})")),
    );
    out.push(format!(
        "undeclared open ({}): {}",
        o.undeclared_open.len(),
        o.undeclared_open.join(" ")
    ));
    let k = |n: &str| o.kinds.get(n).copied().unwrap_or(0);
    out.push(format!(
        "check-artifacts: {}: {} beads ({} declared, {} undeclared open), {} check-table rows, {} implementation \
         edges; blocks edges: technical {}, epistemic {}, legal {}, sequencing {}, none {}; {} unexplained ({} between \
         declared beads)",
        if o.failures.is_empty() { "ok".to_owned() } else { format!("{} failures", o.failures.len()) },
        o.beads,
        o.declared,
        o.undeclared_open.len(),
        o.checks,
        o.impl_edges.len(),
        k("technical"),
        k("epistemic"),
        k("legal"),
        k("sequencing"),
        k("none"),
        o.unexplained,
        o.unexplained_declared.len()
    ));
    out
}

/// `xtask check-artifacts [--root DIR] [--issues PATH] [--checks PATH]`: 0 clean, 8 on any failure, 5 on an
/// unreadable input, 2 usage.
pub fn check_command(args: &[String]) -> u8 {
    let (mut root, mut issues, mut checks) = (PathBuf::from("."), None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match (a.as_str(), it.next()) {
            ("--root", Some(v)) => root = PathBuf::from(v),
            ("--issues", Some(v)) => issues = Some(PathBuf::from(v)),
            ("--checks", Some(v)) => checks = Some(PathBuf::from(v)),
            _ => {
                eprintln!(
                    "usage: xtask check-artifacts [--root DIR] [--issues PATH] [--checks PATH]"
                );
                return 2;
            }
        }
    }
    let o = match check(&root, issues.as_deref(), checks.as_deref()) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return e.exit;
        }
    };
    for f in &o.failures {
        eprintln!("check-artifacts: {f}");
    }
    for l in report(&o) {
        println!("{l}");
    }
    if o.failures.is_empty() { 0 } else { EXIT_CODE }
}

#[cfg(test)]
mod tests;
