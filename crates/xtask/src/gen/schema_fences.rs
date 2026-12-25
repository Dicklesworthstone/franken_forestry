//! `BD-308` (`B3D-WP-09-68`) build-time schema-fence extractor for `xtask gen verbs` /
//! `xtask check-generated` (`schema_fences.txt`, `FFOREST-REF-528` exit `8` on staleness)
//! AND `xtask check-verbs` extensions (every verb has non-empty `examples` & `mistakes`, and
//! every `robot-docs#<anchor>` in registries resolves to a topic, refusal code, or FMT id,
//! refusing `FFOREST-REF-218` exit `8`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::refusals::Registry;
use crate::verbs::{Finding, VerbRegistry};

/// Output path relative to repo root for extracted FMT schema fences (`B3D-WP-09-68 (1)`).
pub const SCHEMA_FENCES_REL: &str = "crates/fforest-cli/src/verbs/generated/schema_fences.txt";

/// The 8 canonical `robot-docs` topic anchors (`B3D-WP-09-68 (3)`).
pub const ROBOT_DOCS_TOPICS: [&str; 8] = [
    "guide",
    "schema",
    "exit-codes",
    "refusals",
    "flags",
    "ceiling",
    "autonomy",
    "examples",
];

/// `FFOREST-REF-218` (exit 8) for check-verbs findings; `FFOREST-REF-528` (exit 8) for stale generated file.
pub const REF_218: u16 = 218;
pub const REF_528: u16 = 528;

/// One App. H.2 persisted-format row extracted from `planning/plan_parts/*.md`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FmtRow {
    pub id: String,
    pub what: String,
    pub section: String,
}

/// One extracted schema entry (either the owner section's defining fence or the H.2 row text).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExtractedSchema {
    pub id: String,
    pub section: String,
    pub has_fence: bool,
    pub body: String,
}

fn is_fmt_id(token: &str) -> bool {
    if !token.starts_with("FMT-") {
        return false;
    }
    let parts: Vec<&str> = token.split('-').collect();
    parts.len() >= 3
        && parts.iter().all(|p| !p.is_empty())
        && parts
            .last()
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
        && parts[..parts.len() - 1]
            .iter()
            .all(|p| p.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()))
}

/// Collect all `FMT-*` register rows across `planning/plan_parts/*.md`.
pub fn parse_h2_rows(parts_dir: &Path) -> Result<BTreeMap<String, FmtRow>, String> {
    let mut files: Vec<_> = fs::read_dir(parts_dir)
        .map_err(|e| format!("read {}: {e}", parts_dir.display()))?
        .filter_map(|e| e.ok().map(|d| d.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    files.sort();

    let mut rows = BTreeMap::new();
    for path in files {
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        for raw in text.lines() {
            let line = raw.trim().trim_matches('|').trim();
            let cols: Vec<&str> = line.split('|').map(str::trim).collect();
            if cols.len() >= 3 && is_fmt_id(cols[0]) {
                let id = cols[0].to_owned();
                let what = cols[1].to_owned();
                let sec = cols[2].trim_start_matches('§').trim().to_owned();
                if !sec.is_empty()
                    && sec.bytes().next().is_some_and(|b| b.is_ascii_digit())
                    && !rows.contains_key(&id)
                {
                    rows.insert(
                        id.clone(),
                        FmtRow {
                            id,
                            what,
                            section: sec,
                        },
                    );
                }
            }
        }
    }
    Ok(rows)
}

/// Split markdown text into `(section_number, section_text)` slices by headings `## N` / `### N.M`.
fn extract_sections(md: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut cur_sec: Option<String> = None;
    let mut cur_buf = String::new();
    for line in md.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("## ") || trimmed.starts_with("### ") || trimmed.starts_with("#### ")
        {
            if let Some(sec) = cur_sec.take() {
                out.push((sec, std::mem::take(&mut cur_buf)));
            }
            let after_hashes = trimmed.trim_start_matches('#').trim_start();
            let first_tok = after_hashes.split_whitespace().next().unwrap_or("");
            let cleaned = first_tok.trim_end_matches('.');
            if !cleaned.is_empty()
                && cleaned
                    .bytes()
                    .all(|b| b.is_ascii_digit() || b == b'.')
            {
                cur_sec = Some(cleaned.to_owned());
            }
        }
        if cur_sec.is_some() {
            cur_buf.push_str(line);
            cur_buf.push('\n');
        }
    }
    if let Some(sec) = cur_sec {
        out.push((sec, cur_buf));
    }
    out
}

/// Extract all fenced code blocks (` ```... ``` `) inside a markdown section, returning raw bodies.
fn extract_fences(section_text: &str) -> Vec<String> {
    let mut fences = Vec::new();
    let mut in_fence = false;
    let mut buf = String::new();
    for line in section_text.lines() {
        let trimmed = line.trim_start();
        if !in_fence {
            if trimmed.starts_with("```") {
                in_fence = true;
                buf.clear();
            }
        } else if trimmed.starts_with("```") {
            in_fence = false;
            fences.push(buf.trim_end_matches('\n').to_owned());
        } else {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    fences
}

/// Extract every App. H.2 FMT's defining fence from its owner section in `planning/plan_parts/`
/// (or render its H.2 row text when the owner section has no fence naming the FMT id;
/// `B3D-WP-09-68 (1)`).
pub fn extract_all_schemas(root: &Path) -> Result<Vec<ExtractedSchema>, String> {
    let parts_dir = root.join("planning/plan_parts");
    let rows = parse_h2_rows(&parts_dir)?;

    let mut files: Vec<_> = fs::read_dir(&parts_dir)
        .map_err(|e| format!("read {}: {e}", parts_dir.display()))?
        .filter_map(|e| e.ok().map(|d| d.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    files.sort();

    let mut sections_by_num: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in files {
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        for (sec, body) in extract_sections(&text) {
            sections_by_num.entry(sec).or_default().push(body);
        }
    }

    let mut out = Vec::with_capacity(rows.len());
    for (id, row) in rows {
        let mut found_fence: Option<String> = None;
        if let Some(sec_bodies) = sections_by_num.get(&row.section) {
            'outer: for sec_body in sec_bodies {
                for fence in extract_fences(sec_body) {
                    if fence.contains(&id) {
                        found_fence = Some(fence);
                        break 'outer;
                    }
                }
            }
        }
        match found_fence {
            Some(body) => out.push(ExtractedSchema {
                id,
                section: row.section,
                has_fence: true,
                body,
            }),
            None => out.push(ExtractedSchema {
                id: id.clone(),
                section: row.section.clone(),
                has_fence: false,
                body: format!("{id} | {} | {}", row.what, row.section),
            }),
        }
    }
    Ok(out)
}

/// Render deterministic committed generated text (`schema_fences.txt`) held equal by
/// `xtask check-generated` (`FFOREST-REF-528`, exit `8`).
#[must_use]
pub fn render_schema_fences_txt(entries: &[ExtractedSchema]) -> Vec<u8> {
    let mut out = String::from("# @generated by xtask gen verbs (BD-308, B3D-WP-09-68). Do not edit.\n");
    for e in entries {
        let kind = if e.has_fence { "fence" } else { "h2_row" };
        out.push_str(&format!("=== {} | {} | {} ===\n", e.id, e.section, kind));
        out.push_str(&e.body);
        out.push('\n');
        out.push_str("--- END ---\n");
    }
    out.into_bytes()
}

/// Check that the committed `schema_fences.txt` under `root` is byte-equal to the freshly
/// extracted fences from `planning/plan_parts/`, else return `FFOREST-REF-528` message.
pub fn check_schema_fences_fresh(root: &Path) -> Result<(), (u16, String)> {
    let entries = extract_all_schemas(root).map_err(|e| (REF_528, e))?;
    let want = render_schema_fences_txt(&entries);
    let path = root.join(SCHEMA_FENCES_REL);
    let got = fs::read(&path).map_err(|e| {
        (
            REF_528,
            format!("FFOREST-REF-528: missing generated {SCHEMA_FENCES_REL}: {e}"),
        )
    })?;
    if got != want {
        return Err((
            REF_528,
            format!(
                "FFOREST-REF-528: stale {SCHEMA_FENCES_REL} ({} bytes vs expected {} bytes); run `xtask gen verbs`",
                got.len(),
                want.len()
            ),
        ));
    }
    Ok(())
}

/// `BD-308` (`B3D-WP-09-68 (2)`) check: every verb row (published or locked) MUST have at least
/// one example and at least one mistake, else `FFOREST-REF-218` naming the row.
#[must_use]
pub fn check_examples_and_mistakes(file: &str, reg: &VerbRegistry) -> Vec<Finding> {
    let mut out = Vec::new();
    for v in &reg.verbs {
        let at = format!("{file} verb `{}`", v.name);
        if v.examples.is_empty() {
            out.push(Finding {
                code: REF_218,
                at: at.clone(),
                message: format!(
                    "verb `{}` has empty `examples` (BD-308 / B3D-WP-09-68 requires >= 1 example)",
                    v.name
                ),
            });
        }
        if v.mistakes.is_empty() {
            out.push(Finding {
                code: REF_218,
                at,
                message: format!(
                    "verb `{}` has empty `mistakes` (BD-308 / B3D-WP-09-68 requires >= 1 mistake)",
                    v.name
                ),
            });
        }
    }
    out
}

/// Build the exact allowed `robot-docs#<anchor>` set (`B3D-WP-09-68 (3)`):
/// 8 topic anchors + all refusal codes + all App. H.2 FMT ids.
#[must_use]
pub fn valid_robot_docs_anchors(
    refusal_codes: &BTreeSet<u16>,
    fmt_ids: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    for t in ROBOT_DOCS_TOPICS {
        set.insert(format!("robot-docs#{t}"));
    }
    for &c in refusal_codes {
        set.insert(format!("robot-docs#FFOREST-REF-{c}"));
    }
    for f in fmt_ids {
        set.insert(format!("robot-docs#{f}"));
    }
    set
}

/// Extract every `robot-docs#<token>` reference from arbitrary text.
fn find_anchors(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(idx) = rest.find("robot-docs#") {
        let tail = &rest[idx + "robot-docs#".len()..];
        let tok: String = tail
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !tok.is_empty() {
            out.push(format!("robot-docs#{tok}"));
        }
        rest = &rest[idx + "robot-docs#".len()..];
    }
    out
}

/// `BD-308` (`B3D-WP-09-68 (3)`) anchor check: every `robot-docs#<anchor>` in
/// `registries/refusals.toml` and `registries/verbs.toml` MUST resolve to a topic, refusal code,
/// or FMT id, else `FFOREST-REF-218` naming the unresolved anchor.
#[must_use]
pub fn check_robot_docs_anchors(
    catalogue: &Registry,
    reg: &VerbRegistry,
    fmt_ids: &BTreeSet<String>,
) -> Vec<Finding> {
    let codes: BTreeSet<u16> = catalogue.refusals.iter().map(|r| r.code).collect();
    let allowed = valid_robot_docs_anchors(&codes, fmt_ids);
    let mut out = Vec::new();

    for r in &catalogue.refusals {
        if let Some(docs) = &r.docs
            && !docs.is_empty()
            && !allowed.contains(docs)
        {
            out.push(Finding {
                code: REF_218,
                at: format!("registries/refusals.toml FFOREST-REF-{}", r.code),
                message: format!("unresolved robot-docs anchor `{docs}` (B3D-WP-09-68)"),
            });
        }
    }
    for v in &reg.verbs {
        for field_text in v
            .caveats
            .iter()
            .chain(v.examples.iter())
            .chain(v.mistakes.iter())
            .chain(v.dont.iter())
            .chain(std::iter::once(&v.next_action))
        {
            for anchor in find_anchors(field_text) {
                if !allowed.contains(&anchor) {
                    out.push(Finding {
                        code: REF_218,
                        at: format!("registries/verbs.toml verb `{}`", v.name),
                        message: format!("unresolved robot-docs anchor `{anchor}` (B3D-WP-09-68)"),
                    });
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gates::Milestone;
    use crate::refusals::{RefusalRow, Registry};
    use crate::verbs::{DryRun, Kind, Latency, Mcp, Verb, World};

    fn sample_verb(examples: Vec<&str>, mistakes: Vec<&str>) -> Verb {
        Verb {
            name: "robot-docs guide".to_owned(),
            aliases: Vec::new(),
            cluster: "robot-docs".to_owned(),
            runs_as: None,
            milestone: Milestone::M1,
            kind: Kind::Read,
            action_class: String::new(),
            worlds: vec![World::Sim],
            caveats: Vec::new(),
            input_schema: "robot-docs guide".to_owned(),
            output_schema: "robot-docs guide".to_owned(),
            latency_class: Latency::FastSync,
            default_timeout_s: 30,
            pagination_supported: false,
            batch_stdin_supported: false,
            refusals: vec!["FFOREST-REF-110".to_owned()],
            exits: vec![0, 2],
            idempotency: "none (read)".to_owned(),
            dry_run: DryRun::NotApplicable,
            confirm_digest_required: false,
            examples: examples.into_iter().map(str::to_owned).collect(),
            mistakes: mistakes.into_iter().map(str::to_owned).collect(),
            dont: Vec::new(),
            next_action: String::new(),
            id_discovery: Vec::new(),
            mcp: Mcp::Tool {
                profile: "core".to_owned(),
                cluster: "robot-docs".to_owned(),
            },
            args: Vec::new(),
            dangerous: Vec::new(),
        }
    }

    #[test]
    fn missing_example_fails() {
        let bad = VerbRegistry {
            verbs: vec![sample_verb(vec![], vec!["bad flag"])],
        };
        let f = check_examples_and_mistakes("verbs.toml", &bad);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].code, REF_218);
        assert!(f[0].message.contains("robot-docs guide"));

        let ok = VerbRegistry {
            verbs: vec![sample_verb(vec!["fforest robot-docs guide --json"], vec!["bad flag"])],
        };
        assert!(check_examples_and_mistakes("verbs.toml", &ok).is_empty());
    }

    #[test]
    fn missing_mistake_fails() {
        let bad = VerbRegistry {
            verbs: vec![sample_verb(vec!["fforest robot-docs guide --json"], vec![])],
        };
        let f = check_examples_and_mistakes("verbs.toml", &bad);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].code, REF_218);
        assert!(f[0].message.contains("robot-docs guide"));
    }

    #[test]
    fn unresolved_anchor_fails_218() {
        let cat = Registry {
            blocks: Vec::new(),
            refusals: vec![
                RefusalRow {
                    code: 305,
                    name: "MandateMissing".to_owned(),
                    exit: 7,
                    retryable: Some(false),
                    retry_after_s: None,
                    owner: "28.6".to_owned(),
                    fix_cmd: None,
                    docs: Some("robot-docs#FFOREST-REF-305".to_owned()),
                    what: Some("missing mandate".to_owned()),
                    fix_hint: Some("bind mandate".to_owned()),
                    alternatives: None,
                    alt_exits: Vec::new(),
                    retired_by: Vec::new(),
                },
                RefusalRow {
                    code: 306,
                    name: "BadAnchor".to_owned(),
                    exit: 7,
                    retryable: Some(false),
                    retry_after_s: None,
                    owner: "28.6".to_owned(),
                    fix_cmd: None,
                    docs: Some("robot-docs#mandates".to_owned()),
                    what: Some("bad anchor".to_owned()),
                    fix_hint: Some("fix".to_owned()),
                    alternatives: None,
                    alt_exits: Vec::new(),
                    retired_by: Vec::new(),
                },
            ],
        };
        let reg = VerbRegistry { verbs: Vec::new() };
        let fmts = BTreeSet::from(["FMT-ENV-1".to_owned()]);
        let findings = check_robot_docs_anchors(&cat, &reg, &fmts);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, REF_218);
        assert!(findings[0].message.contains("robot-docs#mandates"));
    }

    #[test]
    fn schema_fences_extracted() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let entries = extract_all_schemas(&root).expect("extract schemas");
        let env1 = entries
            .iter()
            .find(|e| e.id == "FMT-ENV-1")
            .expect("FMT-ENV-1 present");
        assert!(env1.has_fence, "FMT-ENV-1 must extract §11.4 fence");
        assert!(env1.body.contains("pub struct Envelope"));
        let brief1 = entries
            .iter()
            .find(|e| e.id == "FMT-BRIEF-1")
            .expect("FMT-BRIEF-1 present");
        assert!(brief1.has_fence, "FMT-BRIEF-1 must extract §29.8 fence");
        assert!(brief1.body.contains("pub struct Brief"));
    }

    #[test]
    fn stale_schema_fences_528() {
        let dir = std::env::temp_dir().join(format!(
            "xtask_stale_schema_fences_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("planning/plan_parts")).expect("mkdir parts");
        fs::create_dir_all(dir.join("crates/fforest-cli/src/verbs/generated")).expect("mkdir gen");
        fs::write(
            dir.join("planning/plan_parts/P2.md"),
            "### 11.4 Envelope\n\n```rust\npub struct Env {} // FMT-ENV-1\n```\n\n| FMT-ENV-1 | Envelope | 11.4 |\n",
        )
        .expect("write P2");
        let entries = extract_all_schemas(&dir).expect("extract");
        let fresh = render_schema_fences_txt(&entries);
        fs::write(dir.join(SCHEMA_FENCES_REL), &fresh).expect("write fresh");
        assert!(check_schema_fences_fresh(&dir).is_ok());

        // Hand-edit one byte -> must fail 528.
        let mut tampered = fresh;
        tampered.extend_from_slice(b"// hand edit\n");
        fs::write(dir.join(SCHEMA_FENCES_REL), &tampered).expect("write tampered");
        let (code, msg) = check_schema_fences_fresh(&dir).unwrap_err();
        assert_eq!(code, REF_528);
        assert!(msg.contains("528"));
        let _ = fs::remove_dir_all(&dir);
    }
}
