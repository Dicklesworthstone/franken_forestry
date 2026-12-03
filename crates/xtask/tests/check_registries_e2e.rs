//! BD-008 e2e: the real `xtask check-registries` over a copy of the plan parts, the assembled root plan, the
//! registries, the allowlist and every CONTRACT.md (exit 0, pending gates printed), then over fresh copies with one
//! planted change each: an App. I row with no registry row; `registries/layers.toml` removed from its owner §31.5;
//! an uncatalogued `registries/stray.toml`; a stale root-plan GEN line; a gates.toml row outside §36; and the
//! unregistered M0 gate GATE-WEDGE-01 with `active = "M1"` (each exit 8 with FFOREST-REF-528 naming the path or id and
//! the file or section), and the same gate with `active = "M0"` (exit 0, `pending GATE-WEDGE-01 M0`). Each step prints
//! one `REG-E2E <json>` line; `bash e2e/check_registries.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_registries.ndjson`.
//!
//! `input_sha256` is the SHA-256 over the copy's plan-part files, root plan and registry files (sorted by path, each
//! as path, NUL, bytes, NUL) after the step's change.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::gates::{self, Milestone};
use xtask::{allowlist, sha256};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");
const PLAN: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// UTC `YYYY-MM-DDTHH:MM:SSZ` from the system clock (civil-from-days, std only).
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Every CONTRACT.md under `dir`, repository-relative (hidden directories and `target` skipped).
fn contracts(root: &Path, rel: &str, out: &mut Vec<String>) {
    for e in fs::read_dir(root.join(rel)).unwrap().map(Result::unwrap) {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.file_type().unwrap().is_dir() {
            if !name.starts_with('.') && name != "target" {
                contracts(root, &child, out);
            }
        } else if name == "CONTRACT.md" {
            out.push(child);
        }
    }
}

fn files_in(root: &Path, rel: &str) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(root.join(rel))
        .unwrap()
        .map(Result::unwrap)
        .filter(|e| e.file_type().unwrap().is_file())
        .map(|e| format!("{rel}/{}", e.file_name().to_string_lossy()))
        .collect();
    out.sort();
    out
}

/// What check-registries reads: the plan parts, the root plan, the registries (allowlist included) and every CONTRACT.md.
fn clean_copy(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dst = std::env::temp_dir().join(format!("ffreg-e2e-{tag}-{}-{nanos}", std::process::id()));
    let mut files = vec![PLAN.to_owned()];
    files.extend(files_in(&repo(), "planning/plan_parts"));
    files.extend(files_in(&repo(), "registries"));
    contracts(&repo(), "", &mut files);
    for f in files {
        let to = dst.join(&f);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(repo().join(&f), to).unwrap();
    }
    dst
}

fn digest(tree: &Path) -> String {
    let mut files = vec![PLAN.to_owned()];
    files.extend(files_in(tree, "planning/plan_parts"));
    files.extend(files_in(tree, "registries"));
    files.sort();
    let mut bytes = Vec::new();
    for f in files {
        bytes.extend(f.as_bytes());
        bytes.push(0);
        bytes.extend(fs::read(tree.join(&f)).unwrap());
        bytes.push(0);
    }
    sha256::hex(&bytes)
}

fn rewrite(tree: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = tree.join(rel);
    let text = fs::read_to_string(&p).unwrap();
    let new = f(text.clone());
    assert_ne!(new, text, "the plant changed nothing in {rel}");
    fs::write(p, new).unwrap();
}

/// Replace `old` with `new` inside the text between the first `from` and the next `to` (both exclusive markers).
fn within(text: &str, from: &str, to: &str, old: &str, new: &str) -> String {
    let a = text.find(from).unwrap_or_else(|| panic!("no `{from}`"));
    let b = a + text[a..]
        .find(to)
        .unwrap_or_else(|| panic!("no `{to}` after `{from}`"));
    format!(
        "{}{}{}",
        &text[..a],
        text[a..b].replace(old, new),
        &text[b..]
    )
}

fn set_active(tree: &Path, m: Milestone) {
    let p = tree.join(allowlist::ALLOWLIST_TOML);
    let mut file = allowlist::parse_allowlist("t", &fs::read(&p).unwrap()).unwrap();
    file.active = m;
    fs::write(p, allowlist::to_toml(&file)).unwrap();
}

enum Expect {
    /// Exit 0, the ok line, and stdout lines containing each text.
    Clean(&'static [&'static str]),
    /// Exit 8 and a FFOREST-REF-528 line containing every needle.
    Refused(&'static [&'static str]),
}

#[test]
fn check_registries_e2e() {
    type Plant = fn(&Path);
    let steps: [(&str, Plant, Expect); 8] = [
        (
            "clean_tree",
            |_| {},
            Expect::Clean(&["pending GATE-WEDGE-01 M0"]),
        ),
        (
            "plan_row_without_registry_row",
            |t| {
                rewrite(t, PLAN, |s| {
                    let h = "| Code | Name and condition | Exit | § |\n|---|---|---|---|\n";
                    s.replacen(
                        h,
                        &format!(
                            "{h}| FFOREST-REF-599 | PlantedRow: no registry row | 8 | 30.9 |\n"
                        ),
                        1,
                    )
                })
            },
            Expect::Refused(&["registries/refusals.toml against App. I", "FFOREST-REF-599"]),
        ),
        (
            "registry_row_without_owner_citation",
            |t| {
                rewrite(t, "planning/plan_parts/P5A.md", |s| {
                    within(
                        &s,
                        "\n### 31.5 ",
                        "\n### 31.6 ",
                        "registries/layers.toml",
                        "the layer registry",
                    )
                })
            },
            Expect::Refused(&["`registries/layers.toml` is not cited in its owner section §31.5"]),
        ),
        (
            "uncatalogued_registry_file",
            |t| fs::write(t.join("registries/stray.toml"), "# planted\n").unwrap(),
            Expect::Refused(&["`registries/stray.toml` exists but has no App. H.1 row"]),
        ),
        (
            "stale_root_gen_line",
            |t| {
                rewrite(t, PLAN, |s| {
                    within(
                        &s,
                        "\n## 36. Gate register\n",
                        "\n### 36.1 ",
                        "both-direction CI check |",
                        "both-direction CI check, edited |",
                    )
                })
            },
            Expect::Refused(&[
                "GEN:GATES: `GATE-REG-01` differs between COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md",
                "planning/plan_parts/",
            ]),
        ),
        (
            "gates_row_outside_register",
            |t| {
                let p = t.join(gates::GATES_TOML);
                let mut rows = gates::parse_gates("t", &fs::read(&p).unwrap()).unwrap();
                let mut stray = rows[0].clone();
                stray.id = "GATE-STRAY-01".to_owned();
                rows.push(stray);
                rows.sort_by(|a, b| a.id.cmp(&b.id));
                fs::write(p, gates::to_toml(&rows)).unwrap();
            },
            Expect::Refused(&[
                "`GATE-STRAY-01` is a row of registries/gates.toml but not a gate of the §36 register",
            ]),
        ),
        (
            "unregistered_m0_gate_after_exit",
            |t| set_active(t, Milestone::M1),
            Expect::Refused(&[
                "§36 gate `GATE-WEDGE-01` (milestone M0) has no row in registries/gates.toml",
                "active M1",
            ]),
        ),
        (
            "unregistered_m0_gate_pending_at_m0",
            |t| set_active(t, Milestone::M0),
            Expect::Clean(&["pending GATE-WEDGE-01 M0"]),
        ),
    ];
    let mut failed = Vec::new();
    for (name, plant, expect) in steps {
        let tree = clean_copy(name);
        plant(&tree);
        let out = Command::new(BIN)
            .args(["check-registries", "--root"])
            .arg(&tree)
            .output()
            .unwrap();
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let (expected, pass, observed) = match expect {
            Expect::Clean(texts) => {
                let ok = stdout
                    .lines()
                    .find(|l| l.starts_with("check-registries: ok"))
                    .unwrap_or("");
                (
                    format!(
                        "exit 0, `check-registries: ok`, stdout `{}`",
                        texts.join("`, `")
                    ),
                    code == 0
                        && !ok.is_empty()
                        && texts.iter().all(|x| stdout.lines().any(|l| l == *x)),
                    format!(
                        "{ok}; {}",
                        texts
                            .iter()
                            .filter(|x| stdout.lines().any(|l| l == **x))
                            .copied()
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                )
            }
            Expect::Refused(needles) => {
                let hit = stderr.lines().find(|l| {
                    l.starts_with("FFOREST-REF-528 RegistryCitationMissing: ")
                        && needles.iter().all(|n| l.contains(n))
                });
                (
                    format!("exit 8, FFOREST-REF-528 `{}`", needles.join("`…`")),
                    code == 8 && hit.is_some(),
                    hit.map_or_else(
                        || stderr.lines().next().unwrap_or("").to_owned(),
                        str::to_owned,
                    ),
                )
            }
        };
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "REG-E2E {{\"ts\":{},\"bead\":\"BD-008\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(name),
            digest(&tree),
            json_str(&expected),
            json_str(&observed),
        );
        if pass {
            let _ = fs::remove_dir_all(&tree);
        } else {
            failed.push(format!(
                "{name}: exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}"
            ));
        }
    }
    assert!(failed.is_empty(), "failed steps:\n{}", failed.join("\n"));
}
