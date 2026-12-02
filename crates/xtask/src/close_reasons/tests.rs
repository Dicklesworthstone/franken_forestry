use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;
use crate::gates::{ClaimType, GateRun, Milestone, RecordOutcome, RecordRequest, Verdict};

const HOST: &str = "fixture-host";
const OK_DOC: &str = r#"{"controls":[],"inputs":["Cargo.lock"],"n":1,"n_eff":null,"results":[["fixture","1",true]],"synthetic":false,"thresholds":[["fixture","1"]]}"#;
const ARGV: &str = r#"["xtask","check-layers"]"#;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A fresh directory under the system temp dir (left in place; tests never delete).
fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir =
        std::env::temp_dir().join(format!("ffclose-{tag}-{}-{nanos}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn gate_row(id: &str, scope: &str) -> GateDef {
    GateDef {
        id: id.into(),
        claim: ClaimType::Discipline,
        owner: "30.11".into(),
        runs: vec![GateRun::new(Milestone::M0, scope)],
        threshold: "fixture threshold".into(),
        alias_of: None,
        arms: vec![],
        alpha: None,
        operating_curve: vec![],
    }
}

/// A committed fixture repository (gates.toml with GATE-FIXTURE-01 at (M0, repo), hosts.toml, Cargo.lock).
struct Fx {
    root: PathBuf,
}

impl Fx {
    fn new(tag: &str) -> Fx {
        let fx = Fx {
            root: temp_dir(tag),
        };
        git(&fx.root, &["init", "-q"]);
        fx.write(
            gates::GATES_TOML,
            &gates::to_toml(&[gate_row("GATE-FIXTURE-01", "repo")]),
        );
        fx.write(
            gates::HOSTS_TOML,
            format!(
                "[[host]]\nid = \"{HOST}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
                std::env::consts::OS,
                std::env::consts::ARCH
            )
            .as_bytes(),
        );
        fx.write("Cargo.lock", b"# fixture lockfile\nversion = 4\n");
        fx.commit();
        fx
    }

    fn write(&self, rel: &str, bytes: &[u8]) {
        let p = self.root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }

    fn commit(&self) {
        git(&self.root, &["add", "-A"]);
        git(
            &self.root,
            &["commit", "-q", "--allow-empty", "-m", "fixture"],
        );
    }

    /// A genuine Pass record of GATE-FIXTURE-01 for `bead`, written by the real recorder; returns its id.
    fn record(&self, bead: &str) -> String {
        self.record_doc(bead, OK_DOC, Verdict::Pass)
    }

    /// A record of GATE-FIXTURE-01 for `bead` measuring `doc`, written by the real recorder, whose verdict must be
    /// `want`; returns its id.
    fn record_doc(&self, bead: &str, doc: &str, want: Verdict) -> String {
        let out = gates::record(&RecordRequest {
            repo: self.root.clone(),
            gate: "GATE-FIXTURE-01".into(),
            milestone: Some(Milestone::M0),
            scope: Some("repo".into()),
            bead: bead.into(),
            argv: vec![
                "sh".into(),
                "-c".into(),
                format!("printf '%s' '{doc}' > \"${}\"", gates::MEASURE_ENV),
            ],
            host: Some(HOST.into()),
            custody_dir: None,
            xtask_exe: std::env::current_exe().unwrap(),
        })
        .unwrap();
        match out {
            RecordOutcome::Written { id, verdict, .. } => {
                assert_eq!(verdict, want);
                id.iter().map(|b| format!("{b:02x}")).collect()
            }
            RecordOutcome::Existing { id, .. } => id.iter().map(|b| format!("{b:02x}")).collect(),
        }
    }

    /// Retain `bytes` under docs/delivery/artifacts/<plain BLAKE3>; returns the name.
    fn artifact(&self, bytes: &[u8]) -> String {
        let name = blake3::hash_bytes(bytes).to_hex();
        self.write(&format!("{ARTIFACTS}/{name}"), bytes);
        name
    }

    fn check(&self, rows: &[Row]) -> Outcome {
        check_rows(&self.root, rows)
    }
}

fn closed(id: &str, bead: &str, reason: &str) -> Row {
    Row {
        id: id.into(),
        bead: Some(bead.into()).filter(|b: &String| is_plan_bead(b)),
        external_ref: Some(bead.into()),
        closed: true,
        reason: reason.into(),
    }
}

fn output(name: &str, n: usize) -> String {
    format!("output={} command={ARGV}", &name[..n])
}

/// The single failure's message (asserting there is exactly one), its 240 flag and the rows it names.
fn one_failure(o: &Outcome) -> &Failure {
    assert_eq!(o.failures.len(), 1, "{:?}", o.failures);
    &o.failures[0]
}

fn exit_of(o: &Outcome) -> u8 {
    if o.failures.is_empty() { 0 } else { EXIT_CODE }
}

#[test]
fn open_rows_unchecked() {
    let fx = Fx::new("open");
    let mut r = closed("ff-bd-001-aaa", "BD-001", "");
    r.closed = false;
    let o = fx.check(&[r]);
    assert_eq!((exit_of(&o), o.closed, o.rows), (0, 0, 1));
}

#[test]
fn gate_reason_resolves() {
    let fx = Fx::new("gate-ok");
    let id = fx.record("BD-023");
    let o = fx.check(&[closed(
        "ff-bd-023-6o1",
        "BD-023",
        &format!("gate={id} fixture run"),
    )]);
    assert_eq!(exit_of(&o), 0, "{:?}", o.failures);
    assert!(
        o.passed[0].contains("GATE-FIXTURE-01 M0 repo run 1 Pass"),
        "{:?}",
        o.passed
    );
}

#[test]
fn gate_reason_nonexistent_exits_8() {
    let fx = Fx::new("gate-none");
    let f = one_failure(&fx.check(&[closed(
        "ff-bd-023-6o1",
        "BD-023",
        &format!("gate={}", "a".repeat(64)),
    )]))
    .clone();
    assert!(
        f.gate && f.rows == vec!["ff-bd-023-6o1 (BD-023)".to_owned()],
        "{f}"
    );
    assert!(
        f.to_string()
            .starts_with("FFOREST-REF-240 GateRecordRejected: ff-bd-023-6o1 (BD-023): "),
        "{f}"
    );
    assert!(f.message.contains("names no exported record"), "{f}");
}

#[test]
fn gate_reason_other_bead_exits_8() {
    let fx = Fx::new("gate-other");
    let id = fx.record("BD-007");
    let f =
        one_failure(&fx.check(&[closed("ff-bd-023-6o1", "BD-023", &format!("gate={id}"))])).clone();
    assert!(
        f.gate
            && f.message
                .contains("bead BD-007's evidence, not this row's BD-023"),
        "{f}"
    );
}

#[test]
fn gate_reason_forged_record_exits_8() {
    let fx = Fx::new("gate-forged");
    let id = fx.record("BD-023");
    let dir = fx.root.join(gates::EXPORT_DIR).join("GATE-FIXTURE-01");
    // The genuine record's bytes under another name: the digest no longer re-derives.
    let forged = "b".repeat(64);
    fs::write(
        dir.join(format!("{forged}.json")),
        fs::read(dir.join(format!("{id}.json"))).unwrap(),
    )
    .unwrap();
    let f = one_failure(&fx.check(&[closed("ff-bd-023-6o1", "BD-023", &format!("gate={forged}"))]))
        .clone();
    assert!(f.gate && f.message.contains("fails verification"), "{f}");
}

#[test]
fn gate_reason_unregistered_scope_refuses_240() {
    let fx = Fx::new("gate-scope");
    let id = fx.record("BD-023");
    // The run slot existed at the record's commit (so verify_record passes) but is no longer registered.
    fx.write(
        gates::GATES_TOML,
        &gates::to_toml(&[gate_row("GATE-FIXTURE-01", "other-scope")]),
    );
    let f =
        one_failure(&fx.check(&[closed("ff-bd-023-6o1", "BD-023", &format!("gate={id}"))])).clone();
    assert!(
        f.gate
            && f.message
                .contains("(GATE-FIXTURE-01, M0, repo) is not a registered run"),
        "{f}"
    );
}

#[test]
fn gate_reason_fail_verdict_refuses_240() {
    // A genuine, verifying, registered record of the right bead whose threshold is not met: Fail keeps the run open,
    // so it is no evidence for a close.
    let fx = Fx::new("gate-fail");
    let doc = OK_DOC.replace(r#"["fixture","1",true]"#, r#"["fixture","0",false]"#);
    assert_ne!(doc, OK_DOC);
    let id = fx.record_doc("BD-023", &doc, Verdict::Fail);
    let f =
        one_failure(&fx.check(&[closed("ff-bd-023-6o1", "BD-023", &format!("gate={id}"))])).clone();
    assert!(
        f.gate
            && f.message
                .contains("run 1 is Fail, which does not close (GATE-FIXTURE-01, M0, repo)"),
        "{f}"
    );
    assert_eq!(
        exit_of(&fx.check(&[closed("ff-bd-023-6o1", "BD-023", &format!("gate={id}"))])),
        8
    );
}

#[test]
fn gate_reason_uses_external_ref() {
    let fx = Fx::new("gate-extref");
    let id = fx.record("BD-023");
    assert_eq!(
        exit_of(&fx.check(&[closed("ff-bd-023-6o1", "BD-023", &format!("gate={id}"))])),
        0
    );
    // The br id is never the BeadId: a row whose external_ref is absent does not own BD-023's record. (The recorder
    // refuses a `--bead ff-bd-023-6o1`, so a record naming the br id cannot be produced to test the other direction.)
    let mut r = closed("ff-bd-023-6o1", "BD-023", &format!("gate={id}"));
    (r.bead, r.external_ref) = (None, None);
    let o = fx.check(&[r]);
    let f = one_failure(&o);
    assert!(f.gate && f.message.contains("no plan BeadId"), "{f}");
    assert_eq!(
        o.notes,
        vec!["ff-bd-023-6o1 (external_ref absent)".to_owned()]
    );
}

#[test]
fn output_reason_ok() {
    let fx = Fx::new("out-ok");
    let name = fx.artifact(b"check-layers: ok\n");
    let o = fx.check(&[closed("ff-bd-005-3ji", "BD-005", &output(&name, 16))]);
    assert_eq!(exit_of(&o), 0, "{:?}", o.failures);
    assert_eq!(
        o.passed,
        vec![format!(
            "ff-bd-005-3ji (BD-005): {ARTIFACTS}/{name} from xtask check-layers"
        )]
    );
    // The full 64-digit name is a valid prefix too.
    assert_eq!(
        exit_of(&fx.check(&[closed("ff-bd-005-3ji", "BD-005", &output(&name, 64))])),
        0
    );
}

#[test]
fn output_prefix_no_file_exits_8() {
    let fx = Fx::new("out-none");
    let f = one_failure(&fx.check(&[closed(
        "ff-bd-005-3ji",
        "BD-005",
        &output(&"c".repeat(64), 16),
    )]))
    .clone();
    assert!(!f.gate && f.message.starts_with("missing artifact"), "{f}");
}

#[test]
fn output_prefix_ambiguous_exits_8() {
    let fx = Fx::new("out-ambiguous");
    let name = fx.artifact(b"one\n");
    // A second file sharing the 16-hex prefix (its bytes need not match for the prefix to be ambiguous).
    fx.write(
        &format!("{ARTIFACTS}/{}{}", &name[..16], "0".repeat(48)),
        b"two\n",
    );
    let f =
        one_failure(&fx.check(&[closed("ff-bd-005-3ji", "BD-005", &output(&name, 16))])).clone();
    assert!(
        !f.gate && f.message.starts_with("ambiguous artifact") && f.message.contains("2 files"),
        "{f}"
    );
    // The full name is unambiguous.
    assert_eq!(
        exit_of(&fx.check(&[closed("ff-bd-005-3ji", "BD-005", &output(&name, 64))])),
        0
    );
}

#[test]
fn output_file_bytes_mismatch_exits_8() {
    let fx = Fx::new("out-mismatch");
    let name = blake3::hash_bytes(b"original\n").to_hex();
    fx.write(&format!("{ARTIFACTS}/{name}"), b"edited\n");
    let f =
        one_failure(&fx.check(&[closed("ff-bd-005-3ji", "BD-005", &output(&name, 16))])).clone();
    assert!(
        !f.gate && f.message.starts_with("mismatched artifact"),
        "{f}"
    );
}

#[test]
fn uppercase_hex_malformed_exits_8() {
    let fx = Fx::new("upper");
    let name = fx.artifact(b"upper\n");
    for reason in [
        format!("output={} command={ARGV}", name[..16].to_uppercase()),
        "output=0123456789ABCDEF command=[\"x\"]".to_owned(),
        format!("gate={}", "A".repeat(64)),
    ] {
        let f = one_failure(&fx.check(&[closed("ff-bd-005-3ji", "BD-005", &reason)])).clone();
        assert!(
            !f.gate && f.message.contains("uppercase hex"),
            "{reason}: {f}"
        );
    }
}

#[test]
fn non_gate_failures_have_no_code() {
    let fx = Fx::new("nocode");
    let name = fx.artifact(b"x\n");
    let rows: Vec<Row> = [
        "".to_owned(),
        "done".to_owned(),
        "output=0123 command=[\"x\"]".to_owned(),
        format!("output={} command=[]", &name[..16]),
        format!("output={} command=not-json", &name[..16]),
        output(&"d".repeat(64), 16),
        format!("gate={}", "z".repeat(64)),
        "same evidence".to_owned(),
        "SAME   evidence".to_owned(),
    ]
    .iter()
    .enumerate()
    .map(|(i, r)| closed(&format!("ff-bd-{i:03}-x"), &format!("BD-{i:03}"), r))
    .collect();
    let o = fx.check(&rows);
    // Nine malformed/missing rows (two of them also a duplicate pair): ten failures, none a 240.
    assert_eq!(o.failures.len(), 10, "{:?}", o.failures);
    for f in &o.failures {
        assert!(!f.gate && !f.to_string().contains("FFOREST-REF-"), "{f}");
    }
}

#[test]
fn output_digest_too_short_exits_8() {
    let f = parse_reason(&format!("output={} command={ARGV}", "a".repeat(15))).unwrap_err();
    assert!(f.contains("15 hex digits, not 16-64"), "{f}");
}

#[test]
fn output_digest_too_long_exits_8() {
    let f = parse_reason(&format!("output={} command={ARGV}", "a".repeat(65))).unwrap_err();
    assert!(f.contains("65 hex digits, not 16-64"), "{f}");
    let g = parse_reason(&format!("gate={}", "a".repeat(63))).unwrap_err();
    assert!(g.contains("63 hex digits, not 64"), "{g}");
}

#[test]
fn output_digest_nonhex_exits_8() {
    let f = parse_reason(&format!("output={}g command={ARGV}", "a".repeat(20))).unwrap_err();
    assert!(f.contains("is not lowercase hex"), "{f}");
}

#[test]
fn argv_empty_exits_8() {
    let f = parse_reason(&format!("output={} command=[]", "a".repeat(16))).unwrap_err();
    assert!(
        f.starts_with("bad argv") && f.contains("empty array"),
        "{f}"
    );
}

#[test]
fn argv_not_json_exits_8() {
    let p = "a".repeat(16);
    for (reason, want) in [
        (
            format!("output={p} command=bash e2e/x.sh"),
            "not a JSON array",
        ),
        (format!("output={p} command=[\"a\",]"), "not JSON"),
        (format!("output={p} command=[\"a\" \"b\"]"), "not JSON"),
        (format!("output={p} command=[\"a\""), "not a JSON array"),
        (format!("output={p} command=[\"a\"]x"), "without a space"),
        (format!("output={p}  command=[\"a\"]"), "one space"),
        (format!("output={p}"), "one space"),
    ] {
        let f = parse_reason(&reason).unwrap_err();
        assert!(
            f.starts_with("bad argv") && f.contains(want),
            "{reason}: {f}"
        );
    }
}

#[test]
fn argv_non_string_exits_8() {
    let p = "a".repeat(16);
    for reason in [
        format!("output={p} command=[\"a\",1]"),
        format!("output={p} command=[[\"a\"]]"),
        format!("output={p} command=[null]"),
    ] {
        let f = parse_reason(&reason).unwrap_err();
        assert!(f.contains("non-string element"), "{reason}: {f}");
    }
}

#[test]
fn missing_evidence_exits_8() {
    let fx = Fx::new("missing");
    for reason in [
        "done",
        "",
        "   ",
        "Implemented in 4084949 (pushed).",
        " gate=x",
    ] {
        let f = one_failure(&fx.check(&[closed("ff-bd-002-xdy", "BD-002", reason)])).clone();
        assert!(
            !f.gate && f.message.starts_with("missing evidence"),
            "{reason:?}: {f}"
        );
    }
}

#[test]
fn duplicate_after_normalisation_exits_8() {
    let fx = Fx::new("dup");
    let name = fx.artifact(b"shared evidence\n");
    let a = format!("{} Bulk Close", output(&name, 16));
    let b = format!("{}   bulk\tclose  ", output(&name, 16));
    let o = fx.check(&[
        closed("ff-bd-002-xdy", "BD-002", &a),
        closed("ff-bd-003-2hl", "BD-003", &b),
    ]);
    let f = one_failure(&o);
    assert!(
        !f.gate && f.message.starts_with("duplicate close reason"),
        "{f}"
    );
    assert_eq!(
        f.rows,
        vec![
            "ff-bd-002-xdy (BD-002)".to_owned(),
            "ff-bd-003-2hl (BD-003)".to_owned()
        ]
    );
    assert_eq!(
        o.passed.len(),
        2,
        "each row's evidence resolves; only the duplicate fails"
    );
}

#[test]
fn free_text_after_token_allowed() {
    let fx = Fx::new("free");
    // Record before retaining the artifact: the recorder refuses an untracked file outside its output dirs.
    let id = fx.record("BD-023");
    let name = fx.artifact(b"free\n");
    let o = fx.check(&[
        closed(
            "ff-bd-005-3ji",
            "BD-005",
            &format!(
                "{}\tsolo re-run, not independently verified",
                output(&name, 20)
            ),
        ),
        closed(
            "ff-bd-023-6o1",
            "BD-023",
            &format!("gate={id}\nImplemented in abc1234; see the bead comment"),
        ),
    ]);
    assert_eq!(exit_of(&o), 0, "{:?}", o.failures);
    // An argv holding brackets and quotes inside strings is matched to its real end.
    let r = parse_reason(&format!(
        r#"output={} command=["sh","-c","echo \"]\" [x]"] trailing"#,
        &name[..16]
    ))
    .unwrap();
    assert_eq!(
        r,
        Evidence::Output {
            prefix: name[..16].to_owned(),
            argv: vec!["sh".into(), "-c".into(), "echo \"]\" [x]".into()],
        }
    );
}

#[test]
fn parse_rows_reads_the_four_fields() {
    let text = concat!(
        r#"{"id":"ff-bd-001-q5k","external_ref":"BD-001","status":"closed","close_reason":"done","title":"t"}"#,
        "\n\n",
        r#"{"id":"ff-x","status":"open"}"#,
        "\n",
        r#"{"id":"ff-y","external_ref":"bd-7","status":"in_progress"}"#,
        "\n"
    );
    let rows = parse_rows("issues.jsonl", text).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0], closed("ff-bd-001-q5k", "BD-001", "done"));
    assert!(!rows[1].closed && rows[1].bead.is_none() && rows[1].reason.is_empty());
    assert!(rows[2].bead.is_none() && rows[2].external_ref.as_deref() == Some("bd-7"));
    assert!(parse_rows("issues.jsonl", "{\"status\":\"open\"}\n").is_err());
    assert!(parse_rows("issues.jsonl", "not json\n").is_err());
}

/// xorshift64: a fixed-seed generator for the property test (no dependency).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % n as u64).unwrap()
    }
}

/// Random case flips and extra whitespace in the free text (the token keeps its exact grammar).
fn perturb(rng: &mut Rng, token: &str, text: &str) -> String {
    let mut out = String::from(token);
    for c in text.chars() {
        if c == ' ' {
            out.push_str([" ", "  ", "\t", " \n "][rng.below(4)]);
        } else if rng.below(2) == 0 {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
    }
    if rng.below(2) == 0 {
        out.push_str("   ");
    }
    out
}

#[test]
fn property_distinct_pass_duplicate_names_exactly_two() {
    let fx = Fx::new("property");
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let words = [
        "solo re-run",
        "lib 577 passed",
        "e2e ok",
        "see comment",
        "fixture",
    ];
    for round in 0..40 {
        let n = 2 + rng.below(6);
        let rows: Vec<Row> = (0..n)
            .map(|i| {
                let name = fx.artifact(format!("round {round} row {i} {}", rng.next()).as_bytes());
                let reason = format!(
                    "{} {}",
                    output(&name, 16 + rng.below(49)),
                    words[rng.below(words.len())]
                );
                closed(&format!("ff-bd-{i:03}-p"), &format!("BD-{i:03}"), &reason)
            })
            .collect();
        let o = fx.check(&rows);
        assert_eq!(exit_of(&o), 0, "round {round}: {:?}", o.failures);
        // Duplicate one row's reason with random case and whitespace changes in its free text.
        let src = rng.below(n);
        let (token, text) = rows[src]
            .reason
            .split_at(rows[src].reason.find(" command=").unwrap());
        let (argv_end, _) = text.split_at(text.find(']').unwrap() + 1);
        let free = &text[argv_end.len()..];
        let mut dup = closed(
            "ff-bd-999-d",
            "BD-999",
            &perturb(&mut rng, &format!("{token}{argv_end}"), free),
        );
        if free.is_empty() {
            dup.reason = format!("{token}{argv_end}");
        }
        let mut all = rows.clone();
        all.insert(rng.below(n + 1), dup);
        let o = fx.check(&all);
        let f = one_failure(&o);
        let mut want = vec![rows[src].name(), "ff-bd-999-d (BD-999)".to_owned()];
        want.sort();
        let mut got = f.rows.clone();
        got.sort();
        assert_eq!(got, want, "round {round}: {f}");
        assert!(f.message.starts_with("duplicate close reason"));
    }
}
