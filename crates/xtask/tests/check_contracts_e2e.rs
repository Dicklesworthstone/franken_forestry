//! BD-003 e2e: the real `xtask check-contracts` over a copy of the clean tree (exit 0), then over fresh copies with
//! one planted defect each (missing boundary file, missing heading, duplicate heading, reordered headings, dangling
//! refusal citation), each expecting exit 8 and a `FFOREST-REF-525` line naming the file. Each step prints one
//! `CONTRACT-E2E <json>` line; `bash e2e/check_contracts.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/check_contracts.ndjson`. The test fails when any step fails.
//!
//! `input_sha256` is the SHA-256 of the contract file under test as the step leaves it: for the clean step, of the
//! inventory's 20 contracts concatenated in path order; for the missing-file step the file is absent, so it is the
//! SHA-256 of zero bytes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::sha256;

const BIN: &str = env!("CARGO_BIN_EXE_xtask");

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

/// Every `CONTRACT.md` in the repository (and the template), repository-relative, sorted.
fn contracts(dir: &Path, rel: &str, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let name = e.file_name().to_string_lossy().into_owned();
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if e.file_type().unwrap().is_dir() {
            if !name.starts_with('.') && name != "target" {
                contracts(&e.path(), &child, out);
            }
        } else if name == "CONTRACT.md" {
            out.push(child);
        }
    }
}

/// A copy of what the check reads: the allowlist, the refusal, lift and verb registries, the template and every
/// contract.
fn clean_copy(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dst = std::env::temp_dir().join(format!(
        "ffcontract-e2e-{tag}-{}-{nanos}",
        std::process::id()
    ));
    let mut files = vec![
        "registries/allowlist.toml".to_owned(),
        "registries/refusals.toml".to_owned(),
        "registries/lifts.toml".to_owned(),
        "registries/verbs.toml".to_owned(),
        "docs/templates/CONTRACT.md".to_owned(),
    ];
    contracts(&repo(), "", &mut files);
    for f in files {
        let to = dst.join(&f);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(repo().join(&f), to).unwrap();
    }
    dst
}

fn replace_once(text: &str, old: &str, new: &str) -> String {
    assert_eq!(text.matches(old).count(), 1, "`{old}` must occur once");
    text.replacen(old, new, 1)
}

struct Step {
    name: &'static str,
    /// The contract under test; `None` for the clean step.
    file: Option<&'static str>,
    /// Applied to the file's text; `None` deletes the file.
    plant: Option<fn(&str) -> String>,
    /// The defect text the 525 line must carry after the file name (empty for the clean step).
    defect: &'static str,
}

#[test]
fn check_contracts_e2e() {
    let steps = [
        Step {
            name: "clean_tree",
            file: None,
            plant: None,
            defect: "",
        },
        Step {
            name: "missing_boundary_file",
            file: Some("crates/fforest-market/src/regime/CONTRACT.md"),
            plant: None,
            defect: "missing contract",
        },
        Step {
            name: "missing_heading",
            file: Some("crates/fforest-claim/CONTRACT.md"),
            plant: Some(|t| replace_once(t, "## No claims\n", "")),
            defect: "missing heading `## No claims`",
        },
        Step {
            name: "duplicate_heading",
            file: Some("crates/fforest-gym/src/arena/CONTRACT.md"),
            plant: Some(|t| format!("{t}\n## Refusals\n\nagain\n")),
            defect: "duplicate heading `## Refusals`",
        },
        Step {
            name: "reordered_headings",
            file: Some("crates/xtask/CONTRACT.md"),
            plant: Some(|t| {
                let t = replace_once(t, "## Refusals\n", "## @@\n");
                let t = replace_once(&t, "## No claims\n", "## Refusals\n");
                replace_once(&t, "## @@\n", "## No claims\n")
            }),
            defect: "headings out of order",
        },
        Step {
            name: "dangling_refusal_citation",
            file: Some("crates/fforest-ledger/CONTRACT.md"),
            plant: Some(|t| {
                replace_once(
                    t,
                    "## Refusals\n\n",
                    "## Refusals\n\nFFOREST-REF-999 on x.\n\n",
                )
            }),
            defect: "dangling refusal citation `FFOREST-REF-999`",
        },
    ];
    let mut failed = Vec::new();
    for s in &steps {
        let tree = clean_copy(s.name);
        let input = match (s.file, s.plant) {
            (None, _) => {
                // The inventory, not every CONTRACT.md: a boundary contract off the active row (fforest-market's
                // `market` module) is checked but is not one of the 20.
                let allow = fs::read(tree.join(xtask::allowlist::ALLOWLIST_TOML)).unwrap();
                let file = xtask::allowlist::parse_allowlist("allowlist", &allow).unwrap();
                let inv = xtask::contracts::inventory(&file).unwrap();
                assert_eq!(inv.len(), 20, "{inv:?}");
                inv.iter()
                    .flat_map(|p| fs::read(tree.join(p)).unwrap())
                    .collect()
            }
            (Some(f), None) => {
                fs::remove_file(tree.join(f)).unwrap();
                Vec::new()
            }
            (Some(f), Some(plant)) => {
                let text = plant(&fs::read_to_string(tree.join(f)).unwrap());
                fs::write(tree.join(f), &text).unwrap();
                text.into_bytes()
            }
        };
        let out = Command::new(BIN)
            .args(["check-contracts", "--root"])
            .arg(&tree)
            .output()
            .unwrap();
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let (expected, pass, observed) = match s.file {
            None => (
                "exit 0, `check-contracts: ok: 20 inventory contracts`".to_owned(),
                code == 0 && stderr.is_empty() && stdout.contains("ok: 20 inventory contracts"),
                stdout.lines().next().unwrap_or("").to_owned(),
            ),
            Some(f) => {
                let want = format!("FFOREST-REF-525 ContractIncomplete: {f}");
                let lines: Vec<&str> = stderr.lines().collect();
                let hit = lines
                    .iter()
                    .find(|l| l.starts_with(&want) && l.contains(s.defect));
                (
                    format!("exit 8, `{want}…{}`", s.defect),
                    code == 8
                        && hit.is_some()
                        && lines
                            .iter()
                            .all(|l| l.starts_with("FFOREST-REF-525 ") && l.contains(f)),
                    hit.map_or_else(
                        || stderr.lines().next().unwrap_or("").to_owned(),
                        |l| (*l).to_owned(),
                    ),
                )
            }
        };
        let verdict = if pass { "pass" } else { "fail" };
        println!(
            "CONTRACT-E2E {{\"ts\":{},\"bead\":\"BD-003\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\
             \"observed\":{},\"verdict\":\"{verdict}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(s.name),
            sha256::hex(&input),
            json_str(&expected),
            json_str(&observed),
        );
        if pass {
            let _ = fs::remove_dir_all(&tree);
        } else {
            failed.push(format!(
                "{}: exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}",
                s.name
            ));
        }
    }
    assert!(failed.is_empty(), "failed steps:\n{}", failed.join("\n"));
}
