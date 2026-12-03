//! Fixture repositories for `xtask gate closure --milestone <M>` (BD-007's command; BD-026's closure tests in
//! `gate_closure.rs` and step 4 of `gate_reg_01_e2e.rs`). A fixture is a fresh git repository holding a fixture
//! `registries/gates.toml` (Discipline rows arming one fixture kill), a hosts.toml row for the running machine, a
//! Cargo.lock, an applicability evidence file and a kill assessment. Records are made by the real recorder
//! (`xtask gate record`) from a measurement document that the fixture check copies into place: the document lowers
//! the verdict to Pending, Indeterminate or NotApplicable, names the evidence, and fires the kill; the check exits 1
//! for a Fail. Records the recorder refuses to make, a NotApplicable without evidence or without a predeclared
//! applicability, are made from a recorded NotApplicable by removing its evidence from the export in place, or the
//! applicability from its run in gates.toml: what a hand-edited export, or a later edit of the frozen definition,
//! leaves behind. Directories are left in place (tests never delete). Each test uses a subset, hence `dead_code`.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use xtask::gates::{self, ClaimType, GateDef, GateRun, MeasureDoc, Milestone, Verdict};
use xtask::p8::{self, Value as J};

pub const BIN: &str = env!("CARGO_BIN_EXE_xtask");
pub const HOST: &str = "closure-host";
pub const KILL: &str = "KILL-FIXTURE-01";
pub const EVIDENCE: &str = "evidence/applicability.md";
pub const ASSESSMENT: &str = "kills/assessment.md";
pub const PREDICATE: &str = "fixture: the measured surface is absent from this tree";
/// The keys of one closure line, in P-8 order.
pub const LINE_KEYS: [&str; 8] = [
    "gate",
    "milestone",
    "record",
    "run",
    "scope",
    "state",
    "verdict",
    "why",
];

/// What a fixture gate's one M0 record says, and whether its run predeclares an applicability predicate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Case {
    pub verdict: Verdict,
    pub evidence: bool,
    pub applicability: bool,
    pub kill: bool,
}

impl Case {
    pub const fn new(verdict: Verdict) -> Self {
        Self {
            verdict,
            evidence: false,
            applicability: false,
            kill: false,
        }
    }

    /// Every combination of verdict × evidence × applicability × kill fired, in a fixed order.
    pub fn all() -> Vec<Case> {
        let mut out = Vec::new();
        for &verdict in Verdict::ALL {
            for bits in 0..8u8 {
                out.push(Case {
                    verdict,
                    evidence: bits & 1 != 0,
                    applicability: bits & 2 != 0,
                    kill: bits & 4 != 0,
                });
            }
        }
        out
    }

    pub fn label(&self) -> String {
        format!(
            "{} evidence={} applicability={} kill={}",
            self.verdict, self.evidence, self.applicability, self.kill
        )
    }

    /// The §36.1 closure rule (BD-026 item 5) for a run whose only record is this case's and verifies: `Some(true)`
    /// closed, `Some(false)` open, `None` refused 240 (a record the rule cannot read). A fired kill's fallback is never
    /// verified here: BD-007's closure has no input for it (BD-733), so a Fail with a fired kill stays open.
    pub fn expected(&self) -> Option<bool> {
        match self.verdict {
            Verdict::Pass => Some(true),
            Verdict::NotApplicable => (self.evidence && self.applicability).then_some(true),
            Verdict::Fail => self.kill.then_some(false),
            Verdict::Pending | Verdict::Indeterminate => Some(false),
        }
    }

    /// The recorder can make this record as it is (the others are made by editing a recorded NotApplicable).
    pub fn recordable(&self) -> bool {
        self.verdict != Verdict::NotApplicable || (self.evidence && self.applicability)
    }
}

/// A fixture Discipline row arming [`KILL`] with `runs` (milestone, scope, with [`PREDICATE`]), sorted by the caller.
pub fn row(id: &str, runs: &[(Milestone, &str, bool)]) -> GateDef {
    GateDef {
        id: id.to_owned(),
        claim: ClaimType::Discipline,
        owner: "36.1".to_owned(),
        runs: runs
            .iter()
            .map(|(m, scope, applicability)| {
                let mut run = GateRun::new(*m, scope);
                if *applicability {
                    run.applicability = Some(PREDICATE.to_owned());
                }
                run
            })
            .collect(),
        threshold: "closure fixture".to_owned(),
        alias_of: None,
        arms: vec![KILL.to_owned()],
        alpha: None,
        operating_curve: Vec::new(),
    }
}

/// The row a case's record needs: its run declares applicability when the case does, or when the record is a
/// NotApplicable (the recorder needs the predicate; [`Fixture::make`] drops it afterwards when the case has none).
pub fn row_for(id: &str, case: Case) -> GateDef {
    let applicability = case.applicability || case.verdict == Verdict::NotApplicable;
    row(id, &[(Milestone::M0, "repo", applicability)])
}

/// The measurement document a fixture check writes for `case`: one met result, lowered to the case's verdict.
pub fn measure_doc(case: Case) -> Vec<u8> {
    gates::encode_measure_doc(&MeasureDoc {
        inputs: vec!["Cargo.lock".to_owned()],
        thresholds: vec![("fixture".to_owned(), "1".to_owned())],
        results: vec![("fixture".to_owned(), "1".to_owned(), true)],
        n: 1,
        verdict: match case.verdict {
            Verdict::Pass | Verdict::Fail => None,
            v => Some(v),
        },
        applicability_evidence: case.evidence.then(|| EVIDENCE.to_owned()),
        dispositions: if case.kill {
            vec![(KILL.to_owned(), ASSESSMENT.to_owned())]
        } else {
            Vec::new()
        },
        ..MeasureDoc::default()
    })
}

fn git(repo: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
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
        .expect("git");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn commit(repo: &Path, msg: &str) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", msg]);
}

/// A process's exit code (-1 for a signal), stdout and stderr.
pub struct Ran {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl From<Output> for Ran {
    fn from(out: Output) -> Self {
        Ran {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }
}

/// One fixture repository (`<dir>/repo`; measurement documents under `<dir>/docs`, outside the checkout).
pub struct Fixture {
    pub dir: PathBuf,
    pub repo: PathBuf,
}

impl Fixture {
    /// A committed repository holding `rows` and the fixture files, under a fresh temp directory named for `tag`.
    pub fn new(tag: &str, rows: &[GateDef]) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("ffclosure-{tag}-{}-{nanos}", std::process::id()));
        let repo = dir.join("repo");
        for d in [
            repo.join("registries"),
            repo.join("evidence"),
            repo.join("kills"),
            dir.join("docs"),
        ] {
            fs::create_dir_all(d).expect("mkdir");
        }
        git(&repo, &["init", "-q"]);
        let mut sorted = rows.to_vec();
        sorted.sort_by(|a, b| a.id.cmp(&b.id));
        fs::write(repo.join(gates::GATES_TOML), gates::to_toml(&sorted)).expect("gates.toml");
        fs::write(
            repo.join(gates::HOSTS_TOML),
            format!(
                "[[host]]\nid = \"{HOST}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
                std::env::consts::OS,
                std::env::consts::ARCH
            ),
        )
        .expect("hosts.toml");
        fs::write(
            repo.join("Cargo.lock"),
            "# closure fixture lockfile\nversion = 4\n",
        )
        .expect("Cargo.lock");
        fs::write(
            repo.join(EVIDENCE),
            "Fixture applicability evidence: the measured surface is absent from this tree.\n",
        )
        .expect("evidence");
        fs::write(
            repo.join(ASSESSMENT),
            format!("Fixture kill assessment: {KILL} fired.\n"),
        )
        .expect("assessment");
        commit(&repo, "closure fixture");
        Fixture { dir, repo }
    }

    /// `xtask <args>` in the repository with the fixture host and no measurement variable.
    pub fn xtask(&self, args: &[&str]) -> Ran {
        Command::new(BIN)
            .args(args)
            .current_dir(&self.repo)
            .env(gates::HOST_ENV, HOST)
            .env_remove(gates::MEASURE_ENV)
            .output()
            .expect("xtask")
            .into()
    }

    /// `xtask gate record <gate> --milestone M0 --scope <scope> --bead BD-026` over a check that writes
    /// [`measure_doc`]`(case)` and exits 1 for a Fail; the export (if any) is committed.
    pub fn record(&self, gate: &str, scope: &str, case: Case) -> Ran {
        let doc = self.dir.join("docs").join(format!("{gate}-{scope}.json"));
        fs::write(&doc, measure_doc(case)).expect("measurement document");
        let doc = doc.display().to_string();
        let exit = if case.verdict == Verdict::Fail {
            "1"
        } else {
            "0"
        };
        let ran = self.xtask(&[
            "gate",
            "record",
            gate,
            "--milestone",
            "M0",
            "--scope",
            scope,
            "--bead",
            "BD-026",
            "--",
            "sh",
            "-c",
            "cp \"$0\" \"$FFOREST_GATE_MEASURE\"; exit \"$1\"",
            &doc,
            exit,
        ]);
        commit(&self.repo, &format!("record {gate} {scope}"));
        ran
    }

    /// The export a successful `gate record` stdout names.
    pub fn export_of(&self, gate: &str, ran: &Ran) -> PathBuf {
        let id = ran
            .stdout
            .split_whitespace()
            .find(|w| w.len() == 64 && w.bytes().all(|b| b.is_ascii_hexdigit()))
            .unwrap_or_else(|| panic!("no record id in {:?} / {:?}", ran.stdout, ran.stderr));
        self.repo
            .join(gates::EXPORT_DIR)
            .join(gate)
            .join(format!("{id}.json"))
    }

    /// The record id an export is named for.
    pub fn id_of(export: &Path) -> String {
        export
            .file_stem()
            .expect("export name")
            .to_string_lossy()
            .into_owned()
    }

    /// Rewrite a readable export in place through `f` (its name then no longer matches its bytes, so it fails
    /// verification) and commit it.
    pub fn rewrite(&self, export: &Path, f: impl FnOnce(&mut gates::GateMeasurementRecord)) {
        let value = p8::decode(&fs::read(export).expect("export")).expect("P-8");
        let mut rec = gates::record_from_json(&value).expect("readable record");
        f(&mut rec);
        fs::write(export, gates::encode_record(&rec)).expect("rewrite export");
        commit(&self.repo, "rewrite an export");
    }

    /// Drop the applicability predicate of `gate`'s runs in gates.toml and commit it.
    pub fn drop_applicability(&self, gate: &str) {
        let path = self.repo.join(gates::GATES_TOML);
        let mut rows = gates::parse_gates(gates::GATES_TOML, &fs::read(&path).expect("gates.toml"))
            .expect("gates.toml parses");
        for r in rows.iter_mut().filter(|r| r.id == gate) {
            for run in &mut r.runs {
                run.applicability = None;
            }
        }
        fs::write(&path, gates::to_toml(&rows)).expect("gates.toml");
        commit(&self.repo, "drop an applicability predicate");
    }

    /// Make `gate`'s one M0 `repo` record for `case` (its row from [`row_for`]) and return the export: recorded as it
    /// is, or (a NotApplicable the recorder refuses) recorded with evidence and applicability, then edited.
    pub fn make(&self, gate: &str, case: Case) -> PathBuf {
        let recorded = if case.recordable() {
            case
        } else {
            Case {
                evidence: true,
                applicability: true,
                ..case
            }
        };
        let ran = self.record(gate, "repo", recorded);
        assert_eq!(
            ran.code,
            0,
            "{}: {} / {}",
            case.label(),
            ran.stdout,
            ran.stderr
        );
        let export = self.export_of(gate, &ran);
        if !case.recordable() {
            if !case.evidence {
                self.rewrite(&export, |r| r.applicability_evidence = None);
            }
            if !case.applicability {
                self.drop_applicability(gate);
            }
            // The recorder itself refuses this record over the edited repository: it can only be made by editing.
            let refused = self.record(gate, "repo", case);
            assert!(
                refused.code == 8
                    && refused
                        .stderr
                        .contains("FFOREST-REF-240 GateRecordRejected: NotApplicable needs"),
                "{}: the recorder made it: {} / {}",
                case.label(),
                refused.stdout,
                refused.stderr
            );
        }
        export
    }

    /// `xtask gate closure --milestone <m>`.
    pub fn closure(&self, milestone: &str) -> Ran {
        self.xtask(&["gate", "closure", "--milestone", milestone])
    }
}

/// The P-8 lines of a closure run's stdout; `None` when any line is not canonical P-8 with exactly [`LINE_KEYS`].
pub fn lines(stdout: &str) -> Option<Vec<J>> {
    stdout
        .lines()
        .map(|l| {
            let v = p8::decode(l.as_bytes()).ok()?;
            let canonical = p8::encode(&v).ok()? == l.as_bytes();
            let keys: Vec<&str> = v.as_object()?.keys().map(String::as_str).collect();
            (canonical && keys == LINE_KEYS).then_some(v)
        })
        .collect()
}

/// A string field of a closure line (`None` for null or absent).
pub fn field(line: &J, key: &str) -> Option<String> {
    line.get(key).and_then(J::as_str).map(str::to_owned)
}

/// The line for (gate, scope).
pub fn line_for<'a>(lines: &'a [J], gate: &str, scope: &str) -> Option<&'a J> {
    lines.iter().find(|l| {
        field(l, "gate").as_deref() == Some(gate) && field(l, "scope").as_deref() == Some(scope)
    })
}
