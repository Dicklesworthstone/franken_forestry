//! BD-018 e2e: the real `xtask check-verbs --static` on the real `registries/verbs.toml` (exit 0, seven staged
//! substrate rows, the three probes 519/523/525 observed), on registry fixtures written under
//! `target/e2e/verbs_static/<run>/` (a staged row removed, a required field removed, `milestone = "M5"`, an MCP
//! bucket grown past seven: each 218, exit 8), `xtask check-allowlist` on a tree copy with an M3 row placed in
//! dispatch (523, exit 8) or as a locked name (exit 0), the FMT-DRIFT-1 output fixture (verifies; unsorted moves and
//! a foreign probe each 218), and `xtask check-contracts` on a contract citing `fforest substrate nope` (525, exit 8).
//! Each step prints one `VERBS-E2E <json>` line; `bash e2e/verbs_static.sh` collects them into
//! `${E2E_LOG_DIR:-target/e2e}/verbs_static.ndjson`. `input_sha256` is the SHA-256 of the registry or fixture under
//! test.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::{allowlist, contracts, drift, p8, refusals, sha256, verbs};

const BIN: &str = env!("CARGO_BIN_EXE_xtask");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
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
fn write(p: &Path, bytes: impl AsRef<[u8]>) {
    fs::create_dir_all(p.parent().expect("parent")).expect("dirs");
    fs::write(p, bytes).expect("write");
}
fn copy(from_root: &Path, to_root: &Path, rel: &str) {
    write(
        &to_root.join(rel),
        fs::read(from_root.join(rel)).expect(rel),
    );
}

fn copy_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("dir");
    for e in fs::read_dir(src).expect("read_dir").flatten() {
        let name = e.file_name();
        if name == "target" {
            continue;
        }
        if e.file_type().expect("type").is_dir() {
            copy_tree(&e.path(), &dst.join(&name));
        } else {
            fs::copy(e.path(), dst.join(&name)).expect("copy");
        }
    }
}

/// A minimal valid row (an M0 read, MCP profile `core`), as `xtask::verbs` tests write it.
fn row_text(name: &str, cluster: &str, milestone: &str, profile: &str) -> String {
    format!(
        "[[verb]]\nname = \"{name}\"\naliases = []\ncluster = \"{cluster}\"\nmilestone = \"{milestone}\"\nkind = \"read\"\naction_class = \"\"\n\
         worlds = [\"sim\"]\ncaveats = []\ninput_schema = \"{name}\"\noutput_schema = \"{name}\"\nlatency_class = \"fast_sync\"\n\
         default_timeout_s = 30\npagination_supported = false\nbatch_stdin_supported = false\nrefusals = [\"FFOREST-REF-110\"]\n\
         exits = [0, 2]\nidempotency = \"none (read)\"\ndry_run = \"n/a\"\nconfirm_digest_required = false\nexamples = [\"fforest {name} --json\"]\n\
         mistakes = [\"passing invalid flags\"]\ndont = []\nnext_action = \"\"\n[verb.mcp]\nprofile = \"{profile}\"\ncluster = \"{cluster}\"\n"
    )
}

/// The check-allowlist tree copy of BD-004's e2e, with the real rows plus an M3 `carbon stock show` row and a
/// placement manifest giving that row `built`.
fn placement_tree(root: &Path, built: &str) -> PathBuf {
    for f in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        allowlist::ALLOWLIST_TOML,
    ] {
        copy(&repo(), root, f);
    }
    for e in fs::read_dir(repo()).expect("repo").flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if e.file_type().expect("type").is_dir() && (name == "crates" || name == "ingest") {
            copy_tree(&e.path(), &root.join(&name));
        }
    }
    let real = fs::read_to_string(repo().join(verbs::REGISTRY)).expect("verbs.toml");
    let text = format!(
        "{real}{}",
        row_text("carbon stock show", "carbon", "M3", "steward")
    );
    write(&root.join(verbs::REGISTRY), &text);
    let mut rows = allowlist::read_verbs(text.as_bytes()).expect("read_verbs");
    rows.sort();
    let mut p = String::new();
    for (n, m) in rows {
        let b = if m.name() == "M3" {
            built.to_owned()
        } else if m.name() != "M0" {
            "\"locked-name\"".to_owned()
        } else {
            "\"dispatch\", \"discovery\", \"robot-docs\"".to_owned()
        };
        p.push_str(&format!(
            "[[verb]]\nname = \"{n}\"\nmilestone = \"{m}\"\nbuilt = [{b}]\n"
        ));
    }
    let placement = root.join(allowlist::PLACEMENT_TOML);
    write(&placement, p);
    placement
}

struct Step {
    name: &'static str,
    args: Vec<String>,
    exit: i32,
    /// Exit 8: a `FFOREST-REF-` stderr line must contain it; else a stdout line.
    needle: String,
    input: PathBuf,
}

fn step(name: &'static str, args: &[&str], exit: i32, needle: &str, input: PathBuf) -> Step {
    Step {
        name,
        args: args.iter().map(|a| (*a).to_owned()).collect(),
        exit,
        needle: needle.to_owned(),
        input,
    }
}

#[test]
fn verbs_static_e2e() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let run = repo()
        .join("target/e2e/verbs_static")
        .join(format!("{}-{nanos}", std::process::id()));
    fs::create_dir_all(&run).expect("run dir");
    let run = fs::canonicalize(&run).expect("canonical");
    let root = repo().display().to_string();
    let reg = repo().join(verbs::REGISTRY);
    let real = fs::read_to_string(&reg).expect("verbs.toml");
    let fixture = |name: &str, text: String| -> String {
        let p = run.join(name);
        write(&p, text);
        p.display().to_string()
    };
    let mut steps = Vec::new();

    let st = ["check-verbs", "--static", "--root", root.as_str()];
    steps.push(step(
        "real_tree_static",
        &st,
        0,
        "check-verbs --static: ok: 85 rows (7 of 7 staged substrate rows), 0 refusals, 0 unchecked",
        reg.clone(),
    ));
    steps.push(step("probe_519_observed", &st, 0, "probe 519 `substrate lift verify` (check-lifts, a lift target with one changed byte; listed in its refusals): observed: FFOREST-REF-519 LiftDrift", reg.clone()));
    steps.push(step("probe_523_observed", &st, 0, "probe 523 `substrate scope status` (check-allowlist, a later milestone's crate planted in the workspace; the build-time check behind it): observed: FFOREST-REF-523", reg.clone()));
    steps.push(step("probe_525_observed", &st, 0, "probe 525 `substrate crate contract` (check-contracts, a contract missing one heading; listed in its refusals): observed: FFOREST-REF-525 ContractIncomplete", reg.clone()));

    // Registry fixtures.
    let blocks: Vec<String> = real[real.find("[[verb]]\n").expect("row")..]
        .split("[[verb]]\n")
        .filter(|b| !b.is_empty())
        .map(|b| format!("[[verb]]\n{b}"))
        .collect();
    let mut invalid_milestone = blocks.clone();
    let target: Vec<_> = invalid_milestone
        .iter_mut()
        .filter(|block| {
            block
                .lines()
                .any(|line| line == "name = \"substrate crate contract\"")
        })
        .collect();
    assert_eq!(
        target.len(),
        1,
        "one canonical substrate crate contract row"
    );
    for block in target {
        assert_eq!(block.matches("milestone = \"M0\"").count(), 1);
        *block = block.replacen("milestone = \"M0\"", "milestone = \"M5\"", 1);
    }
    let cases = [
        (
            "omission_missing_row_218",
            blocks
                .iter()
                .filter(|b| !b.contains("name = \"substrate lift list\""))
                .cloned()
                .collect::<String>(),
            "staged row `substrate lift list` is missing",
        ),
        (
            "omission_missing_field_218",
            real.replace("idempotency = \"quarter+probe\"\n", ""),
            "verb `substrate drift record`: missing required field `idempotency`",
        ),
        (
            "invalid_milestone_m5_218",
            invalid_milestone.concat(),
            "verb `substrate crate contract`: `milestone` \"M5\" is not one of M0 | M1 | M2 | M3 | M4",
        ),
        (
            "mcp_packing_stale_218",
            format!(
                "{real}{}{}",
                row_text("substrate host list", "substrate", "M0", "core"),
                row_text("substrate host show", "substrate", "M0", "core")
            ),
            "the MCP `substrate` bucket holds 12 rows (> 7)",
        ),
    ];
    for (name, text, needle) in cases {
        let path = fixture(&format!("{name}.toml"), text);
        steps.push(Step {
            name,
            args: [
                "check-verbs",
                "--static",
                "--root",
                root.as_str(),
                "--registry",
                path.as_str(),
            ]
            .map(str::to_owned)
            .to_vec(),
            exit: 8,
            needle: format!("FFOREST-REF-218 DigestMismatch: {path}"),
            input: PathBuf::from(&path),
        });
        // The row/field needle on the same run.
        let last = steps.last_mut().expect("step");
        last.needle = format!("{}\u{0}{needle}", last.needle);
    }

    // check-allowlist placement fixtures (BD-004's FMT-VERBPLACE-1 arm).
    for (name, built, exit, needle) in [
        (
            "placement_m3_dispatch_523",
            "\"dispatch\"",
            8,
            "verb `carbon stock show` (M3, ceiling M0) built [\"dispatch\"]",
        ),
        (
            "placement_m3_locked_name_passes",
            "\"locked-name\"",
            0,
            "check-allowlist: ok",
        ),
    ] {
        let tree = run.join(name);
        let placement = placement_tree(&tree, built);
        let t = tree.display().to_string();
        steps.push(step(
            name,
            &["check-allowlist", "--root", t.as_str()],
            exit,
            needle,
            placement,
        ));
    }

    // FMT-DRIFT-1 output fixture.
    let fx = repo().join("crates/xtask/tests/fixtures/verbs");
    let (rec_p, probe_p) = (fx.join("drift_record.json"), fx.join("drift_probe.json"));
    let (rec_s, probe_s) = (rec_p.display().to_string(), probe_p.display().to_string());
    steps.push(step("drift_fixture_verifies", &["check-verbs", "--static", "--root", root.as_str(), "--drift-record", rec_s.as_str(), "--drift-probe", probe_s.as_str()], 0, &format!("drift record `{rec_s}`: moves strictly sorted by (row, kind, from, to, anchor), probe digest re-derives"), rec_p.clone()));
    let mut rec = drift::decode_record(&fs::read(&rec_p).expect("record")).expect("decodes");
    rec.moves.swap(0, 1);
    let unsorted = run.join("drift_unsorted.json");
    write(
        &unsorted,
        p8::encode(&drift::record_json(&rec)).expect("p8"),
    );
    let u = unsorted.display().to_string();
    steps.push(step(
        "drift_unsorted_218",
        &[
            "check-verbs",
            "--static",
            "--root",
            root.as_str(),
            "--drift-record",
            u.as_str(),
            "--drift-probe",
            probe_s.as_str(),
        ],
        8,
        "record moves 1 and 2 are not strictly sorted by (row, kind, from, to, anchor)",
        unsorted.clone(),
    ));
    let mut probe = drift::decode_probe(&fs::read(&probe_p).expect("probe")).expect("decodes");
    probe.host = "another-host".into();
    let foreign = run.join("drift_foreign_probe.json");
    write(
        &foreign,
        p8::encode(&drift::probe_json(&probe)).expect("p8"),
    );
    let fp = foreign.display().to_string();
    steps.push(step("drift_digest_218", &["check-verbs", "--static", "--root", root.as_str(), "--drift-record", rec_s.as_str(), "--drift-probe", fp.as_str()], 8, "record `probe` is 9d540262f6eb1bb3660decd04d8189911f1e729882ca1ac808b1ead992229846, derive_key(\"FMT-DRIFT-1/probe\") of the P-8 probe JSON is", foreign.clone()));

    // check-contracts: a dangling verb citation.
    let ctree = run.join("dangling_verb_525");
    for rel in [
        allowlist::ALLOWLIST_TOML,
        refusals::REGISTRY,
        xtask::lifts::REGISTRY,
        verbs::REGISTRY,
        contracts::TEMPLATE,
    ] {
        copy(&repo(), &ctree, rel);
    }
    for rel in contracts::contract_files(&repo()) {
        copy(&repo(), &ctree, &rel);
    }
    let verify = ctree.join("crates/fforest-verify/CONTRACT.md");
    let text = fs::read_to_string(&verify).expect("contract")
        + "\nReach it with `fforest substrate nope --json`.\n";
    let n = text.lines().count();
    write(&verify, &text);
    let c = ctree.display().to_string();
    steps.push(step(
        "dangling_verb_citation_525",
        &["check-contracts", "--root", c.as_str()],
        8,
        &format!(
            "crates/fforest-verify/CONTRACT.md:{n}: dangling verb citation `fforest substrate nope --json`"
        ),
        verify,
    ));

    let mut failed = Vec::new();
    for s in &steps {
        let out = Command::new(BIN).args(&s.args).output().expect("run xtask");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        let found = if s.exit == 8 {
            s.needle.split('\u{0}').all(|n| {
                stderr
                    .lines()
                    .any(|l| l.contains("FFOREST-REF-") && l.contains(n))
            })
        } else {
            stdout.lines().any(|l| l.contains(&s.needle))
        };
        let pass = code == s.exit && found;
        let observed = format!(
            "{}; {}",
            stdout.lines().last().unwrap_or(""),
            stderr
                .lines()
                .filter(|l| l.contains("FFOREST-REF-"))
                .take(3)
                .collect::<Vec<_>>()
                .join(" | ")
        );
        println!(
            "VERBS-E2E {{\"ts\":{},\"bead\":\"BD-018\",\"step\":{},\"input_sha256\":\"{}\",\"expected\":{},\"observed\":{},\
             \"verdict\":\"{}\",\"exit_code\":{code}}}",
            json_str(&timestamp()),
            json_str(s.name),
            sha256::hex(&fs::read(&s.input).unwrap_or_default()),
            json_str(&format!(
                "exit {}, `{}`",
                s.exit,
                s.needle.replace('\u{0}', "` and `")
            )),
            json_str(&observed),
            if pass { "pass" } else { "fail" },
        );
        if !pass {
            failed.push(format!(
                "{}: exit {code}\nstdout:\n{stdout}\nstderr:\n{stderr}",
                s.name
            ));
        }
    }
    assert!(failed.is_empty(), "failed steps:\n{}", failed.join("\n"));
    let _ = fs::remove_dir_all(&run);
}
