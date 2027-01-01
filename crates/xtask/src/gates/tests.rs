use super::seed;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU32, Ordering};

// ------------------------------------------------------------------------------------------------ helpers

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn plan() -> String {
    fs::read_to_string(root().join("COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md")).unwrap()
}

fn committed() -> Vec<GateDef> {
    parse_gates(GATES_TOML, &fs::read(root().join(GATES_TOML)).unwrap()).unwrap()
}

fn find<'a>(rows: &'a [GateDef], id: &str) -> &'a GateDef {
    rows.iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("{id} is not in the registry"))
}

fn refusal<T: fmt::Debug>(r: Result<T, GateError>) -> GateError {
    r.expect_err("expected a refusal")
}

fn code<T: fmt::Debug>(r: Result<T, GateError>) -> u16 {
    refusal(r).code
}

fn row(id: &str, claim: ClaimType, runs: Vec<GateRun>) -> GateDef {
    GateDef {
        id: id.to_owned(),
        claim,
        owner: "36.1".to_owned(),
        runs,
        threshold: "fixture threshold".to_owned(),
        alias_of: None,
        arms: Vec::new(),
        alpha: None,
        operating_curve: Vec::new(),
    }
}

fn repo_run() -> Vec<GateRun> {
    vec![GateRun::new(Milestone::M0, "repo")]
}

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A fresh directory under the system temp dir (left in place; tests never delete).
fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("ffgate-{tag}-{}-{nanos}-{n}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_git(dir: &Path, args: &[&str]) -> String {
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
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

const HOST: &str = "fixture-host";

fn host_row(id: &str, os: &str, arch: &str) -> String {
    format!("[[host]]\nid = \"{id}\"\nkind = \"build\"\nos = \"{os}\"\narch = \"{arch}\"\n")
}

/// A committed fixture repository with a gates.toml, hosts.toml (this machine as `fixture-host`) and Cargo.lock.
struct Fx {
    root: PathBuf,
}

impl Fx {
    fn new(tag: &str, rows: &[GateDef]) -> Fx {
        let fx = Fx {
            root: temp_dir(tag),
        };
        run_git(&fx.root, &["init", "-q"]);
        fx.write(GATES_TOML, &to_toml(rows));
        let hosts = host_row(HOST, std::env::consts::OS, std::env::consts::ARCH)
            + &host_row("other-arch", std::env::consts::OS, "no-such-arch")
            + &host_row("other-os", "no-such-os", std::env::consts::ARCH);
        fx.write(HOSTS_TOML, hosts.as_bytes());
        fx.write("Cargo.lock", b"# fixture lockfile\nversion = 4\n");
        fx.write("README", b"fixture\n");
        fx.commit("init");
        fx
    }

    fn write(&self, rel: &str, bytes: &[u8]) {
        let path = self.root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn commit(&self, msg: &str) {
        run_git(&self.root, &["add", "-A"]);
        run_git(&self.root, &["commit", "-q", "--allow-empty", "-m", msg]);
    }

    fn req(&self, gate: &str, argv: Vec<String>) -> RecordRequest {
        RecordRequest {
            repo: self.root.clone(),
            gate: gate.to_owned(),
            milestone: None,
            scope: None,
            bead: "BD-007".to_owned(),
            argv,
            host: Some(HOST.to_owned()),
            custody_dir: None,
            xtask_exe: std::env::current_exe().unwrap(),
        }
    }

    fn gate_dir(&self, gate: &str) -> PathBuf {
        self.root.join(EXPORT_DIR).join(gate)
    }

    fn export(&self, out: &RecordOutcome) -> (Vec<u8>, GateMeasurementRecord) {
        let path = match out {
            RecordOutcome::Written { path, .. } | RecordOutcome::Existing { path, .. } => path,
        };
        let bytes = fs::read(path).unwrap();
        let rec = record_from_json(&p8::decode(&bytes).unwrap()).unwrap();
        (bytes, rec)
    }

    fn blob(&self, gate: &str, digest: &[u8; 32]) -> Vec<u8> {
        fs::read(self.gate_dir(gate).join("blobs").join(hex(digest))).unwrap()
    }
}

/// argv that writes `doc` as the measurement document, then runs `extra` shell commands.
fn check(doc: &str, extra: &str) -> Vec<String> {
    vec![
        "sh".to_owned(),
        "-c".to_owned(),
        format!("printf '%s' '{doc}' > \"$FFOREST_GATE_MEASURE\"{extra}"),
    ]
}

const OK_DOC: &str = r#"{"controls":[],"inputs":["Cargo.lock"],"n":1,"n_eff":null,"results":[["fixture","1",true]],"synthetic":false,"thresholds":[["fixture","1"]]}"#;

fn doc_with(extra: &[(&str, J)]) -> String {
    let mut v = p8::decode(OK_DOC.as_bytes()).unwrap();
    let J::Object(map) = &mut v else {
        unreachable!()
    };
    for (k, x) in extra {
        map.insert((*k).to_owned(), x.clone());
    }
    String::from_utf8(p8::encode(&v).unwrap()).unwrap()
}

fn written(out: &RecordOutcome) -> ([u8; 32], Verdict, u32) {
    match out {
        RecordOutcome::Written {
            id, verdict, run, ..
        } => (*id, *verdict, *run),
        other => panic!("expected a written record, got {other:?}"),
    }
}

fn ok_record(fx: &Fx, gate: &str) -> RecordOutcome {
    record(&fx.req(gate, check(OK_DOC, ""))).unwrap()
}

// ------------------------------------------------------------------------------------------------ registry

#[test]
fn gates_toml_round_trips() {
    let mut a = row(
        "GATE-A-01",
        ClaimType::Security,
        vec![
            GateRun::new(Milestone::M0, "repo"),
            GateRun {
                milestone: Milestone::M2,
                scope: "v1 \"quoted\" ≥ 0.95".to_owned(),
                applicability: Some("NotApplicable if OPEN-WOOD-1 is unadmitted".to_owned()),
            },
        ],
    );
    a.arms = vec!["KILL-A-1".to_owned(), "KILL-B-2".to_owned()];
    a.alpha = Some(Ratio::new(1, 20));
    a.operating_curve = vec![
        ("p = 0".to_owned(), Ratio::new(1, 1)),
        ("13.9% error".to_owned(), Ratio::new(1, 20)),
    ];
    a.threshold = "Security: ≥ 134/142 caught; `x` \\ y".to_owned();
    let mut alias = row("GATE-B-01", ClaimType::KnownAnswer, Vec::new());
    alias.alias_of = Some("GATE-A-01".to_owned());
    let rows = vec![a, alias];
    let bytes = to_toml(&rows);
    assert_eq!(parse_gates("fixture", &bytes).unwrap(), rows);
    check_registry("fixture", &rows).unwrap();

    let file = fs::read(root().join(GATES_TOML)).unwrap();
    let parsed = parse_gates(GATES_TOML, &file).unwrap();
    check_registry(GATES_TOML, &parsed).unwrap();
    assert_eq!(
        to_toml(&parsed),
        file,
        "the committed registry is canonical"
    );
}

#[test]
fn gates_sorted_by_id_and_runs() {
    let a = row("GATE-A-01", ClaimType::Discipline, repo_run());
    let b = row("GATE-B-01", ClaimType::Discipline, repo_run());
    check_registry("t", &[a.clone(), b.clone()]).unwrap();
    assert!(
        refusal(check_registry("t", &[b, a.clone()]))
            .message
            .contains("sort by id")
    );
    let mut c = a.clone();
    c.runs = vec![
        GateRun::new(Milestone::M1, "x"),
        GateRun::new(Milestone::M0, "y"),
    ];
    assert_eq!(code(check_registry("t", &[c.clone()])), 240);
    c.runs = vec![
        GateRun::new(Milestone::M0, "b"),
        GateRun::new(Milestone::M0, "a"),
    ];
    assert_eq!(code(check_registry("t", &[c.clone()])), 240);
    c.runs = vec![
        GateRun::new(Milestone::M0, "a"),
        GateRun::new(Milestone::M0, "b"),
        GateRun::new(Milestone::M1, "a"),
    ];
    check_registry("t", &[c]).unwrap();
    check_registry(GATES_TOML, &committed()).unwrap();
}

#[test]
fn duplicate_gate_key_refused() {
    let text = "[[gate]]\nid = \"GATE-A-01\"\nid = \"GATE-A-01\"\nclaim = \"Discipline\"\nowner = \"1\"\nthreshold = \"t\"\narms = []\noperating_curve = []\n";
    assert_eq!(code(parse_gates("t", text.as_bytes())), 240);
    let a = row("GATE-A-01", ClaimType::Discipline, Vec::new());
    let e = refusal(check_registry("t", &[a.clone(), a]));
    assert!(e.message.contains("duplicate gate key"), "{e}");
}

#[test]
fn duplicate_run_slot_refused() {
    let a = row(
        "GATE-A-01",
        ClaimType::Discipline,
        vec![
            GateRun::new(Milestone::M0, "repo"),
            GateRun::new(Milestone::M0, "repo"),
        ],
    );
    assert!(
        refusal(check_registry("t", std::slice::from_ref(&a)))
            .message
            .contains("duplicate run slot")
    );
    let parsed = parse_gates("t", &to_toml(&[a])).unwrap();
    assert_eq!(code(check_registry("t", &parsed)), 240);
}

#[test]
fn ratio_must_be_reduced() {
    for good in ["1/20", "0/1", "487/10000", "1/1"] {
        assert_eq!(Ratio::parse(good).unwrap().to_string(), good);
    }
    for bad in [
        "2/4", "0/5", "1/0", "01/2", "1/02", "-1/2", "1.5/2", "1", "1/2/3", " 1/2", "",
    ] {
        assert!(Ratio::parse(bad).is_err(), "{bad}");
    }
    let text = "[[gate]]\nid = \"GATE-A-01\"\nclaim = \"Discipline\"\nowner = \"1\"\nthreshold = \"t\"\narms = []\nalpha = \"5/100\"\noperating_curve = []\n";
    let e = refusal(parse_gates("t", text.as_bytes()));
    assert!(
        e.message.contains("field alpha") && e.message.contains("lowest terms"),
        "{e}"
    );
    let text = text.replace(
        "alpha = \"5/100\"\noperating_curve = []",
        "operating_curve = [[\"s\", \"2/4\"]]",
    );
    assert_eq!(code(parse_gates("t", text.as_bytes())), 240);
}

#[test]
fn alias_has_no_independent_run() {
    let owner = row("GATE-A-01", ClaimType::KnownAnswer, repo_run());
    let mut alias = row("GATE-B-01", ClaimType::KnownAnswer, Vec::new());
    alias.alias_of = Some("GATE-A-01".to_owned());
    check_registry("t", &[owner.clone(), alias.clone()]).unwrap();
    let mut with_run = alias.clone();
    with_run.runs = repo_run();
    let e = refusal(check_registry("t", &[owner.clone(), with_run]));
    assert!(e.message.contains("no independent run"), "{e}");
    let mut dangling = alias.clone();
    dangling.alias_of = Some("GATE-Z-99".to_owned());
    assert_eq!(code(check_registry("t", &[owner.clone(), dangling])), 240);
    let mut chained = row("GATE-C-01", ClaimType::KnownAnswer, Vec::new());
    chained.alias_of = Some("GATE-B-01".to_owned());
    assert_eq!(
        code(check_registry(
            "t",
            &[owner.clone(), alias.clone(), chained]
        )),
        240
    );
    // The recorder refuses to record an alias: the owner's run is the canonical one.
    assert!(
        refusal(select_run(&alias, None, None))
            .message
            .contains("alias of GATE-A-01")
    );
}

fn golden_row() -> GateDef {
    GateDef {
        id: "GATE-FIXTURE-01".to_owned(),
        claim: ClaimType::Discipline,
        owner: "36.1".to_owned(),
        runs: repo_run(),
        threshold: "fixture: exits 0 ≥ once".to_owned(),
        alias_of: None,
        arms: vec!["KILL-FIXTURE-1".to_owned()],
        alpha: Some(Ratio::new(1, 20)),
        operating_curve: vec![("p = 0".to_owned(), Ratio::new(1, 1))],
    }
}

#[test]
fn definition_digest_golden() {
    // Bytes from Python `json.dumps(sort_keys=True, separators=(",", ":"), ensure_ascii=False)`; digest from
    // `b3sum --derive-key FMT-GATE-1` (b3sum 1.8.7).
    let bytes = p8::encode(&row_json(&golden_row())).unwrap();
    assert_eq!(
        std::str::from_utf8(&bytes).unwrap(),
        r#"{"alias_of":null,"alpha":"1/20","arms":["KILL-FIXTURE-1"],"claim":"Discipline","id":"GATE-FIXTURE-01","operating_curve":[["p = 0","1/1"]],"owner":"36.1","runs":[{"applicability":null,"milestone":"M0","scope":"repo"}],"threshold":"fixture: exits 0 ≥ once"}"#
    );
    assert_eq!(bytes.len(), 257);
    assert_eq!(
        hex(&definition_digest(&golden_row())),
        "2d061337394d5dd1455a7bcccc747f53d7c2cf137e7f9d83db534193f87a5d41"
    );
    // The digest covers the runs: a later slot changes it (B3D-WP-00F-b).
    let mut later = golden_row();
    later.runs.push(GateRun::new(Milestone::M1, "later"));
    assert_ne!(definition_digest(&later), definition_digest(&golden_row()));
}

#[test]
fn gatedef_argv_refused() {
    let text = "[[gate]]\nid = \"GATE-A-01\"\nclaim = \"Discipline\"\nowner = \"1\"\nthreshold = \"t\"\narms = []\noperating_curve = []\nargv = [\"true\"]\n";
    let e = refusal(parse_gates("t", text.as_bytes()));
    assert_eq!(e.code, 240);
    assert!(
        e.message.contains("field argv") && e.message.contains("no argv"),
        "{e}"
    );
    let unknown = text.replace("argv = [\"true\"]", "command = \"true\"");
    assert!(
        refusal(parse_gates("t", unknown.as_bytes()))
            .message
            .contains("field command")
    );
    let file = String::from_utf8(fs::read(root().join(GATES_TOML)).unwrap()).unwrap();
    assert!(
        !file.lines().any(|l| l.starts_with("argv")),
        "the committed registry carries no argv"
    );
}

// ------------------------------------------------------------------------------------------------ record codec

fn golden_record() -> GateMeasurementRecord {
    GateMeasurementRecord {
        gate: "GATE-FIXTURE-01".to_owned(),
        definition: [0x11; 32],
        scope: "repo".to_owned(),
        milestone: Milestone::M0,
        run: 1,
        alpha_run: None,
        command: vec!["sh".to_owned(), "-c".to_owned(), "true".to_owned()],
        exit_code: 0,
        inputs: vec![[0x22; 32]],
        outputs: [0x33; 32],
        commit: GitObjectId::Sha1([0xab; 20]),
        tree: GitObjectId::Sha1([0xcd; 20]),
        xtask_sha256: [0x44; 32],
        cargo_lock_sha256: [0x55; 32],
        host: HOST.to_owned(),
        measurements: [0x66; 32],
        n: 1,
        n_eff: Some(Ratio::new(3, 4)),
        synthetic: false,
        verdict: Verdict::Pass,
        applicability_evidence: None,
        dispositions: vec![("KILL-FIXTURE-1".to_owned(), [0x77; 32])],
        bead: "BD-007".to_owned(),
    }
}

#[test]
fn record_id_golden() {
    // Bytes from Python `json.dumps(sort_keys=True, separators=(",", ":"))`; id from
    // `b3sum --derive-key FMT-GATEREC-1` (b3sum 1.8.7).
    let bytes = encode_record(&golden_record());
    let want = concat!(
        r#"{"alpha_run":null,"applicability_evidence":null,"bead":"BD-007","cargo_lock_sha256":"5555555555555555555555555555555555555555555555555555555555555555","#,
        r#""command":["sh","-c","true"],"commit":"abababababababababababababababababababab","definition":"1111111111111111111111111111111111111111111111111111111111111111","#,
        r#""dispositions":[["KILL-FIXTURE-1","7777777777777777777777777777777777777777777777777777777777777777"]],"exit_code":0,"gate":"GATE-FIXTURE-01","host":"fixture-host","#,
        r#""inputs":["2222222222222222222222222222222222222222222222222222222222222222"],"measurements":"6666666666666666666666666666666666666666666666666666666666666666","#,
        r#""milestone":"M0","n":1,"n_eff":"3/4","outputs":"3333333333333333333333333333333333333333333333333333333333333333","run":1,"scope":"repo","synthetic":false,"#,
        r#""tree":"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd","verdict":"Pass","xtask_sha256":"4444444444444444444444444444444444444444444444444444444444444444"}"#
    );
    assert_eq!(std::str::from_utf8(&bytes).unwrap(), want);
    assert_eq!(bytes.len(), 940);
    assert_eq!(
        hex(&record_id(&bytes)),
        "c3b27730a7273893e8505f7fa79625f191a14c7cf5f194718cf15edbaddd0b1a"
    );
    // Decoding and re-encoding reproduces the bytes and the id.
    let back = record_from_json(&p8::decode(&bytes).unwrap()).unwrap();
    assert_eq!(back, golden_record());
    assert_eq!(encode_record(&back), bytes);
}

#[test]
fn record_decoder_is_exact() {
    let mut v = record_json(&golden_record());
    let J::Object(map) = &mut v else {
        unreachable!()
    };
    map.insert("argv".to_owned(), J::Null);
    assert!(
        record_from_json(&v)
            .unwrap_err()
            .contains("unknown field argv")
    );
    let mut v = record_json(&golden_record());
    let J::Object(map) = &mut v else {
        unreachable!()
    };
    map.remove("bead");
    assert!(
        record_from_json(&v)
            .unwrap_err()
            .contains("missing field bead")
    );
    let mut v = record_json(&golden_record());
    let J::Object(map) = &mut v else {
        unreachable!()
    };
    map.insert("commit".to_owned(), J::str("abababab"));
    assert!(
        record_from_json(&v)
            .unwrap_err()
            .contains("full lowercase git object id")
    );
}

// ------------------------------------------------------------------------------------------------ writer

#[test]
fn record_binds_execution() {
    let fx = Fx::new(
        "exec",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let argv = check(OK_DOC, "; echo out-one; echo err-one >&2");
    let out = record(&fx.req("GATE-FIXTURE-01", argv.clone())).unwrap();
    let (_, rec) = fx.export(&out);
    let exec = execution_doc(&argv, 0, b"out-one\n", b"err-one\n");
    assert_eq!(rec.outputs, blake3::hash_domain(RECORD_DOMAIN, &exec).0);
    assert_eq!(fx.blob("GATE-FIXTURE-01", &rec.outputs), exec);
    assert_eq!(rec.command, argv);
    assert_eq!(rec.exit_code, 0);
    // Different output, different outputs digest, a new record.
    let argv2 = check(OK_DOC, "; echo out-two; exit 3");
    let out2 = record(&fx.req("GATE-FIXTURE-01", argv2)).unwrap();
    let (_, rec2) = fx.export(&out2);
    assert_ne!(rec2.outputs, rec.outputs);
    assert_eq!(rec2.exit_code, 3);
    assert_eq!(rec2.verdict, Verdict::Fail);
}

#[test]
fn record_binds_measurements() {
    let fx = Fx::new(
        "meas",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (_, rec) = fx.export(&ok_record(&fx, "GATE-FIXTURE-01"));
    let lock = fs::read(fx.root.join("Cargo.lock")).unwrap();
    let doc = measurements_doc(
        &[("Cargo.lock".to_owned(), blake3::hash_bytes(&lock).0)],
        &[("fixture".to_owned(), "1".to_owned())],
        &[],
        &[("fixture".to_owned(), "1".to_owned(), true)],
    );
    assert_eq!(rec.measurements, blake3::hash_domain(RECORD_DOMAIN, &doc).0);
    assert_eq!(fx.blob("GATE-FIXTURE-01", &rec.measurements), doc);
    let other = doc_with(&[(
        "thresholds",
        J::Array(vec![J::Array(vec![J::str("fixture"), J::str("2")])]),
    )]);
    let (_, rec2) = fx.export(&record(&fx.req("GATE-FIXTURE-01", check(&other, ""))).unwrap());
    assert_ne!(rec2.measurements, rec.measurements);
}

#[test]
fn record_binds_commit_tree_lock_xtask() {
    let fx = Fx::new(
        "ids",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (_, rec) = fx.export(&ok_record(&fx, "GATE-FIXTURE-01"));
    let head = run_git(&fx.root, &["rev-parse", "HEAD"]);
    let tree = run_git(&fx.root, &["rev-parse", "HEAD^{tree}"]);
    assert!(head.len() == 40 || head.len() == 64);
    assert_eq!(rec.commit.hex(), head);
    assert_eq!(rec.tree.hex(), tree);
    assert_eq!(
        rec.cargo_lock_sha256,
        sha256::digest(&fs::read(fx.root.join("Cargo.lock")).unwrap())
    );
    assert_eq!(
        rec.xtask_sha256,
        sha256::digest(&fs::read(std::env::current_exe().unwrap()).unwrap())
    );
    assert_eq!(
        rec.definition,
        definition_digest(
            &find(
                &parse_gates("t", &fs::read(fx.root.join(GATES_TOML)).unwrap()).unwrap(),
                "GATE-FIXTURE-01"
            )
            .clone()
        )
    );
}

#[test]
fn dirty_tree_refuses_240() {
    let fx = Fx::new(
        "dirty",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    fx.write("stray.txt", b"untracked\n");
    let e = refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))));
    assert_eq!(e.code, 240);
    assert!(e.message.contains("dirty checkout"), "{e}");
    assert!(!fx.gate_dir("GATE-FIXTURE-01").exists(), "nothing written");
    fx.commit("stray");
    fx.write("README", b"edited\n");
    assert!(
        refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))))
            .message
            .contains("dirty checkout")
    );
}

#[test]
fn new_drift_record_is_not_dirty_but_edits_are() {
    let fx = Fx::new(
        "drift-store",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    fx.write("docs/delivery/drift/1/new.json", b"{}");
    written(&ok_record(&fx, "GATE-FIXTURE-01"));
    // Untracked elsewhere under docs/delivery, or a tracked drift record edited, is still dirty.
    fx.write("docs/delivery/drift-notes.txt", b"stray\n");
    let e = refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))));
    assert!(e.message.contains("dirty checkout"), "{e}");
    fx.commit("drift store");
    fx.write("docs/delivery/drift/1/new.json", b"{\"edited\":1}");
    let e = refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))));
    assert!(e.message.contains("dirty checkout"), "{e}");
}

#[test]
fn tree_mismatch_refuses_240() {
    let fx = Fx::new(
        "tree",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    fx.write("README", b"edited behind git's back\n");
    run_git(&fx.root, &["update-index", "--assume-unchanged", "README"]);
    assert_eq!(
        run_git(&fx.root, &["status", "--porcelain"]),
        "",
        "git status hides the edit"
    );
    let e = refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))));
    assert_eq!(e.code, 240);
    assert!(
        e.message.contains("differs from HEAD's tree at `README`"),
        "{e}"
    );
    assert!(!fx.gate_dir("GATE-FIXTURE-01").exists());
}

#[test]
fn multiple_runs_need_explicit_scope() {
    let runs = vec![
        GateRun::new(Milestone::M0, "a"),
        GateRun::new(Milestone::M1, "b"),
    ];
    let fx = Fx::new(
        "multi",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, runs)],
    );
    let e = refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))));
    assert!(e.message.contains("pass --milestone and --scope"), "{e}");
    let mut req = fx.req("GATE-FIXTURE-01", check(OK_DOC, ""));
    req.milestone = Some(Milestone::M1);
    let (_, rec) = fx.export(&record(&req).unwrap());
    assert_eq!((rec.milestone, rec.scope.as_str()), (Milestone::M1, "b"));
    req.milestone = Some(Milestone::M2);
    assert!(
        refusal(record(&req))
            .message
            .contains("no matching registered run")
    );
    let fx = Fx::new(
        "unslotted",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, Vec::new())],
    );
    assert!(
        refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))))
            .message
            .contains("--register")
    );
    assert!(
        refusal(record(&fx.req("GATE-NOROW-01", check(OK_DOC, ""))))
            .message
            .contains("has no registries/gates.toml row")
    );
}

#[test]
fn discipline_record_round_trips() {
    let fx = Fx::new(
        "rt",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let out = ok_record(&fx, "GATE-FIXTURE-01");
    let (id, verdict, run) = written(&out);
    assert_eq!((verdict, run), (Verdict::Pass, 1));
    let (bytes, rec) = fx.export(&out);
    assert_eq!(encode_record(&rec), bytes);
    assert_eq!(record_id(&bytes), id);
    assert_eq!(rec.bead, "BD-007");
    assert_eq!(rec.host, HOST);
    let path = fx
        .gate_dir("GATE-FIXTURE-01")
        .join(format!("{}.json", hex(&id)));
    assert_eq!(verify_record(&path).unwrap(), rec);
}

fn security_fx(tag: &str, tweak: impl Fn(&mut SecurityScope)) -> (Fx, PathBuf, SecurityScope) {
    let custody = temp_dir(&format!("{tag}-custody"));
    let observed = observe_security(HOST, "sh", Some(&custody), &custody).unwrap();
    let mut frozen = observed.clone();
    tweak(&mut frozen);
    let fx = Fx::new(
        tag,
        &[row(
            "GATE-FIXTURE-SEC",
            ClaimType::Security,
            vec![GateRun::new(Milestone::M0, &frozen.to_scope())],
        )],
    );
    (fx, custody, frozen)
}

#[test]
fn security_scope_tuple_frozen() {
    let (fx, custody, frozen) = security_fx("sec", |_| {});
    let scope = frozen.to_scope();
    assert!(scope.starts_with(&format!("[\"{HOST}\",\"")), "{scope}");
    assert!(
        scope.ends_with(&format!(
            ",[{},{},{}]]",
            frozen.uid, frozen.gid, frozen.mode
        )),
        "{scope}"
    );
    assert_eq!(SecurityScope::parse(&scope).unwrap(), frozen);
    let mut req = fx.req("GATE-FIXTURE-SEC", check(OK_DOC, ""));
    req.custody_dir = Some(custody);
    let out = record(&req).unwrap();
    let (_, rec) = fx.export(&out);
    assert_eq!(rec.scope, scope);
    assert_eq!(rec.host, HOST);
    assert_eq!(rec.verdict, Verdict::Pass);
    let (id, _, _) = written(&out);
    verify_record(
        &fx.gate_dir("GATE-FIXTURE-SEC")
            .join(format!("{}.json", hex(&id))),
    )
    .unwrap();
    for bad in ["repo", "[\"h\",\"00\",[1,2,3]]", "[\"h\", \"x\"]"] {
        assert_eq!(code(SecurityScope::parse(bad)), 240, "{bad}");
    }
}

#[test]
fn security_scope_mismatch_refuses_240() {
    let (fx, custody, _) = security_fx("secbad", |s| s.uid += 1);
    let mut req = fx.req("GATE-FIXTURE-SEC", check(OK_DOC, ""));
    req.custody_dir = Some(custody.clone());
    let e = refusal(record(&req));
    assert_eq!(e.code, 240);
    assert!(e.message.contains("element uid"), "{e}");
    assert!(
        !fx.gate_dir("GATE-FIXTURE-SEC").exists(),
        "refused before execution; nothing written"
    );
    let (fx, custody, _) = security_fx("secmode", |s| s.mode ^= 0o002);
    let mut req = fx.req("GATE-FIXTURE-SEC", check(OK_DOC, ""));
    req.custody_dir = Some(custody);
    assert!(refusal(record(&req)).message.contains("element mode"));
    let (fx, _, _) = security_fx("secnone", |_| {});
    assert!(
        refusal(record(&fx.req("GATE-FIXTURE-SEC", check(OK_DOC, ""))))
            .message
            .contains(CUSTODY_ENV)
    );
}

#[test]
fn export_is_append_only() {
    let dir = temp_dir("append");
    let id = [0x5a; 32];
    let path = write_export(&dir, &id, b"one").unwrap();
    write_export(&dir, &id, b"one").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"one");
    let e = refusal(write_export(&dir, &id, b"two"));
    assert!(e.message.contains("append-only"), "{e}");
    assert_eq!(fs::read(&path).unwrap(), b"one", "untouched");
}

// ------------------------------------------------------------------------------------------------ verifier

/// A valid record with its proof held in memory.
struct Case {
    name: String,
    bytes: Vec<u8>,
    blobs: BTreeMap<String, Vec<u8>>,
    files: BTreeMap<String, Vec<u8>>,
}

impl Case {
    fn new(claim: ClaimType, synthetic: bool) -> Case {
        let gate = row("GATE-FIXTURE-01", claim, repo_run());
        let lock = b"# lock\n".to_vec();
        let argv = vec!["sh".to_owned(), "-c".to_owned(), "true".to_owned()];
        let exec = execution_doc(&argv, 0, b"stdout", b"");
        let input = blake3::hash_bytes(&lock).0;
        let meas = measurements_doc(
            &[("Cargo.lock".to_owned(), input)],
            &[("t".to_owned(), "1".to_owned())],
            &[Control {
                fixture: "planted".to_owned(),
                expected: 8,
                observed: Some(8),
                exit: 8,
                digest: [9; 32],
            }],
            &[("t".to_owned(), "1".to_owned(), true)],
        );
        let mut rec = golden_record();
        rec.definition = definition_digest(&gate);
        rec.command = argv;
        rec.inputs = vec![input];
        rec.outputs = blake3::hash_domain(RECORD_DOMAIN, &exec).0;
        rec.measurements = blake3::hash_domain(RECORD_DOMAIN, &meas).0;
        rec.cargo_lock_sha256 = sha256::digest(&lock);
        rec.dispositions = Vec::new();
        rec.synthetic = synthetic;
        let mut case = Case {
            name: String::new(),
            bytes: Vec::new(),
            blobs: BTreeMap::new(),
            files: BTreeMap::new(),
        };
        case.blobs.insert(hex(&rec.outputs), exec);
        case.blobs.insert(hex(&rec.measurements), meas);
        case.blobs.insert(hex(&input), lock.clone());
        case.files.insert(GATES_TOML.to_owned(), to_toml(&[gate]));
        case.files.insert("Cargo.lock".to_owned(), lock);
        case.set(&rec);
        case
    }

    fn set(&mut self, rec: &GateMeasurementRecord) {
        self.bytes = encode_record(rec);
        self.name = hex(&record_id(&self.bytes));
    }

    fn rec(&self) -> GateMeasurementRecord {
        record_from_json(&p8::decode(&self.bytes).unwrap()).unwrap()
    }

    fn verify(&self) -> Result<GateMeasurementRecord, GateError> {
        let blob = |n: &str| self.blobs.get(n).cloned();
        let at_commit = |_: &GitObjectId, p: &str| self.files.get(p).cloned();
        verify_bytes(
            &self.name,
            &self.bytes,
            &Proof {
                blob: &blob,
                at_commit: &at_commit,
            },
        )
    }
}

#[test]
fn verifier_accepts_a_valid_record() {
    let case = Case::new(ClaimType::Discipline, false);
    assert_eq!(case.verify().unwrap(), case.rec());
}

#[test]
fn missing_blob_refuses_240() {
    let full = Case::new(ClaimType::Discipline, false);
    assert_eq!(
        full.blobs.len(),
        3,
        "execution, measurement and input blobs"
    );
    for name in full.blobs.keys() {
        let mut case = Case::new(ClaimType::Discipline, false);
        case.blobs.remove(name);
        let e = refusal(case.verify());
        assert_eq!(e.code, 240);
        assert!(e.message.contains("missing proof"), "{e}");
    }
}

#[test]
fn forged_outputs_refuses_240() {
    let mut case = Case::new(ClaimType::Discipline, false);
    let rec = case.rec();
    let exec = case.blobs.get_mut(&hex(&rec.outputs)).unwrap();
    exec[3] ^= 1;
    assert!(refusal(case.verify()).message.contains("forged run"));
    // A record that claims Pass for a failing exit: re-derived verdict differs.
    let mut case = Case::new(ClaimType::Discipline, false);
    let mut rec = case.rec();
    let exec = execution_doc(&rec.command, 1, b"stdout", b"");
    rec.exit_code = 1;
    rec.outputs = blake3::hash_domain(RECORD_DOMAIN, &exec).0;
    case.blobs.insert(hex(&rec.outputs), exec);
    case.set(&rec);
    let e = refusal(case.verify());
    assert!(e.message.contains("verdict Pass"), "{e}");
    // A renamed export no longer matches its GateRecordId.
    let mut case = Case::new(ClaimType::Discipline, false);
    case.name = hex(&[0; 32]);
    assert!(refusal(case.verify()).message.contains("forged record"));
}

#[test]
fn wrong_definition_refuses_240() {
    let mut case = Case::new(ClaimType::Discipline, false);
    let mut gate = row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run());
    gate.threshold = "a different threshold".to_owned();
    case.files.insert(GATES_TOML.to_owned(), to_toml(&[gate]));
    let e = refusal(case.verify());
    assert_eq!(e.code, 240);
    assert!(e.message.contains("wrong definition"), "{e}");
}

#[test]
fn wrong_scope_refuses_240() {
    let mut case = Case::new(ClaimType::Discipline, false);
    let mut rec = case.rec();
    rec.scope = "elsewhere".to_owned();
    case.set(&rec);
    let e = refusal(case.verify());
    assert!(e.message.contains("wrong scope"), "{e}");
    let mut case = Case::new(ClaimType::Discipline, false);
    let mut rec = case.rec();
    rec.milestone = Milestone::M1;
    case.set(&rec);
    assert!(refusal(case.verify()).message.contains("wrong scope"));
}

#[test]
fn synthetic_reconciliation_refuses_259() {
    let case = Case::new(ClaimType::Reconciliation, true);
    let e = refusal(case.verify());
    assert_eq!(e.code, 259);
    assert!(
        e.to_string()
            .starts_with("FFOREST-REF-259 SyntheticFixtureInRealGate"),
        "{e}"
    );
    Case::new(ClaimType::Reconciliation, false)
        .verify()
        .unwrap();
    Case::new(ClaimType::KnownAnswer, true).verify().unwrap();
    // The writer refuses it too, before anything is written.
    let fx = Fx::new(
        "synth",
        &[row(
            "GATE-FIXTURE-REC",
            ClaimType::Reconciliation,
            repo_run(),
        )],
    );
    let doc = doc_with(&[("synthetic", J::Bool(true))]);
    assert_eq!(
        code(record(&fx.req("GATE-FIXTURE-REC", check(&doc, "")))),
        259
    );
    assert!(!fx.gate_dir("GATE-FIXTURE-REC").exists());
}

#[test]
fn verify_definition_at_record_commit() {
    let fx = Fx::new(
        "atcommit",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (id, _, _) = written(&ok_record(&fx, "GATE-FIXTURE-01"));
    fx.commit("export run 1");
    let mut slot = row(
        "GATE-FIXTURE-01",
        ClaimType::Discipline,
        vec![GateRun::new(Milestone::M1, "later")],
    );
    slot.runs[0].applicability = None;
    assert_eq!(
        register(&fx.root.join(GATES_TOML), &slot).unwrap(),
        RegisterOutcome::RunsAppended(vec![GateRun::new(Milestone::M1, "later")])
    );
    fx.commit("append slot");
    let path = fx
        .gate_dir("GATE-FIXTURE-01")
        .join(format!("{}.json", hex(&id)));
    let rec = verify_record(&path).unwrap();
    let now = parse_gates("t", &fs::read(fx.root.join(GATES_TOML)).unwrap()).unwrap();
    assert_ne!(
        definition_digest(&now[0]),
        rec.definition,
        "the row digest changed; the old record still verifies"
    );
    // A definition that matches neither the row at the record's commit nor any row refuses.
    let mut case = Case::new(ClaimType::Discipline, false);
    let mut forged = case.rec();
    forged.definition = [0xee; 32];
    case.set(&forged);
    assert!(refusal(case.verify()).message.contains("wrong definition"));
}

#[test]
fn property_byte_flips_refuse_240() {
    let case = Case::new(ClaimType::Discipline, false);
    let rec = case.rec();
    // Re-encoding a decoded record reproduces its bytes and id.
    assert_eq!(encode_record(&rec), case.bytes);
    assert_eq!(hex(&record_id(&encode_record(&rec))), case.name);
    for i in 0..case.bytes.len() {
        let mut c = Case::new(ClaimType::Discipline, false);
        c.bytes[i] ^= 0x01;
        assert_eq!(code(c.verify()), 240, "record byte {i}");
    }
    for blob in [hex(&rec.outputs), hex(&rec.measurements)] {
        for i in 0..case.blobs[&blob].len() {
            let mut c = Case::new(ClaimType::Discipline, false);
            c.blobs.get_mut(&blob).unwrap()[i] ^= 0x01;
            assert_eq!(code(c.verify()), 240, "blob {blob} byte {i}");
        }
    }
}

// ------------------------------------------------------------------------------------------------ seeding

#[test]
fn seed_set_is_plan_stated() {
    let plan = plan();
    let rows = committed();
    let register = seed::register_lines(&plan).unwrap();
    let claims = seed::stated_claims(&plan, &register).unwrap();
    let want: BTreeSet<String> = register
        .iter()
        .filter(|l| claims.contains_key(&l.id))
        .filter(|l| {
            !seed::NOT_SEEDED.contains(&l.id.as_str()) && !l.threshold.starts_with("Alias of ")
        })
        .map(|l| l.id.clone())
        .chain([seed::SEEDED_ALIAS.0.to_owned()])
        .collect();
    // A §36 register row the plan does not seed (no stated claim) is written by its run bead before the first run
    // (BD-053..BD-055); it is admitted only through REGISTERED_BY_RUN_BEADS, with exactly the slots listed there.
    let by_run_beads: BTreeSet<String> = REGISTERED_BY_RUN_BEADS
        .iter()
        .map(|r| r.0.to_owned())
        .filter(|id| !want.contains(id))
        .collect();
    for id in &by_run_beads {
        assert!(
            register.iter().any(|l| &l.id == id),
            "{id}: a run bead's row must be a §36 register line"
        );
        assert_eq!(find(&rows, id).runs, registered_slots(id), "{id}");
    }
    let got: BTreeSet<String> = rows.iter().map(|r| r.id.clone()).collect();
    assert_eq!(got, &want | &by_run_beads);
    let seeded = seed::seed(&plan).unwrap();
    let rows: Vec<GateDef> = rows
        .into_iter()
        .filter(|r| !by_run_beads.contains(&r.id))
        .collect();
    assert_eq!(seeded.len(), rows.len());
    for (c, s) in rows.iter().zip(&seeded) {
        assert_eq!(c.id, s.id);
        let mut c_fields = c.clone();
        c_fields.runs.clear();
        let mut s_fields = s.clone();
        s_fields.runs.clear();
        assert_eq!(
            c_fields, s_fields,
            "{} differs from the plan-derived row",
            c.id
        );
        assert!(
            s.runs.iter().all(|r| c.runs.contains(r)),
            "{} lost a seeded slot",
            c.id
        );
    }
}

#[test]
fn seed_fields_from_register() {
    let plan = plan();
    let register = seed::register_lines(&plan).unwrap();
    for r in committed() {
        let line = register.iter().find(|l| l.id == r.id).unwrap();
        assert_eq!(r.owner, line.owner, "{}", r.id);
        assert_eq!(r.threshold, line.threshold, "{}", r.id);
        assert_eq!(r.arms, line.arms, "{}", r.id);
    }
    let reg01 = register.iter().find(|l| l.id == "GATE-REG-01").unwrap();
    assert_eq!(
        reg01.threshold,
        "registry ↔ plan/catalogue both-direction CI check"
    );
    assert_eq!(
        (reg01.milestone.as_str(), reg01.owner.as_str()),
        ("M0", "0.5")
    );
    assert!(register.iter().any(|l| l.id == "GATE-PROMOTE-<class>"));
}

/// (id, claim, owner or "" to skip, arms)
type Want<'a> = (&'a str, ClaimType, &'a str, &'a [&'a str]);

fn assert_rows(wants: &[Want<'_>]) {
    let rows = committed();
    for &(id, claim, owner, arms) in wants {
        let r = find(&rows, id);
        assert_eq!(r.claim, claim, "{id} claim");
        if !owner.is_empty() {
            assert_eq!(r.owner, owner, "{id} owner");
        }
        assert_eq!(
            r.arms,
            arms.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
            "{id} arms"
        );
    }
}

/// Run slots a run bead registered after commit 1 with `xtask gate record <GATE> --register <row.toml>` (B3D-LEAD-09
/// (4), B3D-WP-00F-a), as (gate, milestone, scope, bead). The seed tests read the committed file, so on a row seeded
/// without a slot, or on a §36 register row the plan does not seed and its run bead writes, these are the only slots
/// they accept.
const REGISTERED_BY_RUN_BEADS: [(&str, Milestone, &str, &str); 9] = [
    ("GATE-LIFT-01", Milestone::M0, "repo", "BD-446"),
    ("GATE-FA-02", Milestone::M0, "repo", "BD-500"),
    ("GATE-TIME-01", Milestone::M0, "time", "BD-053"),
    ("GATE-UNIT-01", Milestone::M0, "units", "BD-054"),
    ("GATE-CLAIM-01", Milestone::M0, "claim", "BD-055"),
    ("GATE-GROW-RECOVER-01", Milestone::M0, "fixture-v1", "BD-168"),
    ("GATE-GROW-ROLL-01", Milestone::M1, "fixture-v1", "BD-165"),
    ("GATE-GROW-SBC-01", Milestone::M0, "fixture-v1", "BD-162"),
    ("GATE-REG-LEGAL-01", Milestone::M1, "testpit:regime-legal-60", "BD-182"),
];

fn registered_slots(id: &str) -> Vec<GateRun> {
    REGISTERED_BY_RUN_BEADS
        .iter()
        .filter(|r| r.0 == id)
        .map(|r| GateRun::new(r.1, r.2))
        .collect()
}

fn assert_unslotted(ids: &[&str]) {
    let rows = committed();
    for id in ids {
        assert_eq!(
            find(&rows, id).runs,
            registered_slots(id),
            "{id} has a run slot at commit 1, or one no run bead registered"
        );
    }
}

fn assert_plain(ids: &[&str]) {
    let rows = committed();
    for id in ids {
        let r = find(&rows, id);
        assert_eq!(
            (r.alpha, r.operating_curve.is_empty()),
            (None, true),
            "{id} alpha/curve"
        );
    }
}

use ClaimType::{
    Discipline as D, KnownAnswer as KA, Parity as P, Performance as PF, Reconciliation as RC,
    RobustValue as RV, Security as S,
};

#[test]
fn seed_wp00_five() {
    let five: &[Want<'_>] = &[
        ("GATE-REG-01", D, "0.5", &[]),
        ("GATE-SCOPE-01", D, "31.10", &[]),
        ("GATE-LAYER-01", D, "31.10", &[]),
        ("GATE-CONTRACT-01", D, "31.10", &[]),
        ("GATE-SUB-02", D, "30.11", &[]),
    ];
    assert_rows(five);
    let rows = committed();
    for (id, ..) in five {
        let want = if *id == "GATE-SUB-02" {
            "quarterly"
        } else {
            "repo"
        };
        assert_eq!(
            find(&rows, id).runs,
            vec![GateRun::new(Milestone::M0, want)],
            "{id}"
        );
    }
    assert_plain(&five.iter().map(|w| w.0).collect::<Vec<_>>());
    let slotted: Vec<&str> = rows
        .iter()
        .filter(|r| !r.runs.is_empty() && r.runs != registered_slots(&r.id))
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(
        slotted.len(),
        5,
        "only the WP-00 rows carry a slot at commit 1: {slotted:?}"
    );
}

#[test]
fn seed_geo02_parity() {
    assert_rows(&[("GATE-GEO-02", P, "13.8", &["KILL-GEO-1"])]);
    assert_plain(&["GATE-GEO-02"]);
    assert_unslotted(&["GATE-GEO-02"]);
}

#[test]
fn seed_wp08_six() {
    assert_rows(&[
        ("GATE-FCST-01", D, "10.9", &[]),
        ("GATE-FCST-02", D, "10.9", &[]),
        ("GATE-CAL-01", KA, "10.9", &[]),
        ("GATE-CAL-02", KA, "10.9", &[]),
        ("GATE-LIVE-01", RC, "10.9", &["KILL-FCST-1"]),
        ("GATE-ORACLE-01", D, "35.2", &[]),
    ]);
    assert_unslotted(&[
        "GATE-FCST-01",
        "GATE-FCST-02",
        "GATE-CAL-01",
        "GATE-CAL-02",
        "GATE-LIVE-01",
        "GATE-ORACLE-01",
    ]);
}

#[test]
fn seed_lift_sub01() {
    assert_rows(&[
        ("GATE-LIFT-01", D, "31.10", &[]),
        ("GATE-SUB-01", D, "30.11", &["KILL-SUB-RUNTIME"]),
    ]);
    let rows = committed();
    assert_eq!(find(&rows, "GATE-LIFT-01").threshold, "lifts equal origin");
    assert_eq!(
        find(&rows, "GATE-SUB-01").threshold,
        "substrate checks on every candidate revision"
    );
    assert_plain(&["GATE-LIFT-01", "GATE-SUB-01"]);
    assert_unslotted(&["GATE-LIFT-01", "GATE-SUB-01"]);
}

#[test]
fn seed_wp03_four() {
    assert_rows(&[
        ("GATE-DATA-01", S, "33.10", &["KILL-DATA-03"]),
        ("GATE-DATA-02", D, "33.10", &[]),
        ("GATE-DATA-03", D, "33.10", &[]),
        ("GATE-INT-FSQL-02", P, "30.11", &["KILL-SUB-FSQL"]),
    ]);
    assert_plain(&[
        "GATE-DATA-01",
        "GATE-DATA-02",
        "GATE-DATA-03",
        "GATE-INT-FSQL-02",
    ]);
    assert_unslotted(&[
        "GATE-DATA-01",
        "GATE-DATA-02",
        "GATE-DATA-03",
        "GATE-INT-FSQL-02",
    ]);
}

#[test]
fn seed_wp06_three() {
    assert_rows(&[
        ("GATE-WOOD-01", KA, "17.13", &[]),
        ("GATE-VAL-01", KA, "20.12", &[]),
        ("GATE-MKT-03", KA, "19.13", &["KILL-MKT-1"]),
    ]);
    assert_plain(&["GATE-WOOD-01", "GATE-VAL-01", "GATE-MKT-03"]);
    assert_unslotted(&["GATE-WOOD-01", "GATE-VAL-01", "GATE-MKT-03"]);
}

#[test]
fn seed_wp09_two() {
    assert_rows(&[
        ("GATE-PARITY-01", D, "29.12", &[]),
        ("GATE-ENV-01", D, "29.12", &[]),
    ]);
    assert_unslotted(&["GATE-PARITY-01", "GATE-ENV-01"]);
}

#[test]
fn seed_wp14_four() {
    assert_rows(&[
        ("GATE-CARD-01a", KA, "32.13", &[]),
        ("GATE-CARD-01b", P, "32.13", &["KILL-SUB-CARDS"]),
        ("GATE-WORKER-01", D, "32.13", &["KILL-SUB-WORKER"]),
        ("GATE-FSIM-01", D, "32.13", &[]),
    ]);
    assert_plain(&[
        "GATE-CARD-01a",
        "GATE-CARD-01b",
        "GATE-WORKER-01",
        "GATE-FSIM-01",
    ]);
    assert_unslotted(&[
        "GATE-CARD-01a",
        "GATE-CARD-01b",
        "GATE-WORKER-01",
        "GATE-FSIM-01",
    ]);
}

#[test]
fn seed_data04_discipline() {
    assert_rows(&[("GATE-DATA-04", D, "33.10", &[])]);
    assert_unslotted(&["GATE-DATA-04"]);
}

#[test]
fn seed_wp11b_nine() {
    assert_rows(&[
        ("GATE-MILL-01", KA, "18.13", &[]),
        ("GATE-MILL-02", RC, "18.13", &["KILL-MILL-1"]),
        ("GATE-MILL-03", KA, "18.13", &[]),
        ("GATE-RISK-TAIL-01", KA, "21.9", &[]),
        ("GATE-RISK-BACKBONE-01", RC, "21.9", &["KILL-RISK-BACKBONE"]),
        ("GATE-RISK-ABS-01", KA, "21.9", &[]),
        ("GATE-OBL-01", KA, "23.7", &[]),
        ("GATE-OBL-02", KA, "23.7", &[]),
        ("GATE-OBL-03", D, "23.7", &["KILL-OBL-1"]),
    ]);
    let rows = committed();
    let mill02 = find(&rows, "GATE-MILL-02");
    assert_eq!(mill02.alpha, None);
    assert_eq!(
        mill02.operating_curve,
        vec![
            ("0.95 within tolerance".to_owned(), Ratio::new(123, 125)),
            ("0.65".to_owned(), Ratio::new(11, 250))
        ]
    );
    assert_plain(&[
        "GATE-MILL-01",
        "GATE-MILL-03",
        "GATE-RISK-TAIL-01",
        "GATE-RISK-BACKBONE-01",
        "GATE-RISK-ABS-01",
        "GATE-OBL-01",
        "GATE-OBL-02",
        "GATE-OBL-03",
    ]);
    assert_unslotted(&[
        "GATE-MILL-01",
        "GATE-MILL-02",
        "GATE-MILL-03",
        "GATE-RISK-TAIL-01",
        "GATE-OBL-03",
    ]);
}

#[test]
fn seed_wp12_eight() {
    assert_rows(&[
        ("GATE-AUTH-01", S, "28.16", &[]),
        ("GATE-LEAK-01", S, "28.16", &["KILL-DATA-03"]),
        ("GATE-AUTH-02", D, "28.16", &[]),
        ("GATE-EFFECT-01", D, "28.16", &[]),
        ("GATE-AUTH-RECOVERY-01", D, "28.16", &[]),
        ("GATE-REVIEW-01", D, "28.16", &["KILL-AUTH-RATIFY"]),
        ("GATE-SCORE-01", KA, "28.16", &[]),
        ("GATE-OPEX-01", PF, "2", &["KILL-OPEX-1"]),
    ]);
    assert!(committed().iter().all(|r| r.id != "GATE-FIELD-04"));
    assert_unslotted(&[
        "GATE-AUTH-01",
        "GATE-LEAK-01",
        "GATE-EFFECT-01",
        "GATE-OPEX-01",
    ]);
}

#[test]
fn seed_wp16_nine() {
    assert_rows(&[
        ("GATE-FA-01", D, "", &["KILL-FA-BRIDGE"]),
        ("GATE-FA-02", D, "", &[]),
        ("GATE-FA-03", S, "", &[]),
        ("GATE-ACCT-01", KA, "", &[]),
        ("GATE-ACCT-02", KA, "", &[]),
        ("GATE-VAL-02", KA, "", &[]),
        ("GATE-MKT-01", RC, "", &[]),
        ("GATE-MKT-02", RC, "", &[]),
        ("GATE-DEC-04", KA, "26.12", &[]),
    ]);
    let rows = committed();
    let fa03 = find(&rows, "GATE-FA-03");
    assert_eq!(fa03.alpha, Some(Ratio::new(1, 20)));
    assert_eq!(
        fa03.operating_curve,
        vec![
            (
                "p = 0.015 failed-draw rate, 200 IID draws".to_owned(),
                Ratio::new(487, 10000)
            ),
            ("p = 0".to_owned(), Ratio::new(1, 1))
        ]
    );
    let acct02 = find(&rows, "GATE-ACCT-02");
    assert_eq!(acct02.alpha, Some(Ratio::new(1, 20)));
    assert_eq!(
        acct02
            .operating_curve
            .iter()
            .map(|(_, r)| r.to_string())
            .collect::<Vec<_>>(),
        ["479/500", "957/1000", "1/20", "6/125"]
    );
    let dec04 = find(&rows, "GATE-DEC-04");
    assert_eq!(dec04.alias_of.as_deref(), Some("GATE-ACCT-02"));
    assert!(dec04.runs.is_empty());
    assert_plain(&[
        "GATE-FA-01",
        "GATE-FA-02",
        "GATE-ACCT-01",
        "GATE-VAL-02",
        "GATE-MKT-01",
        "GATE-MKT-02",
        "GATE-DEC-04",
    ]);
    assert_unslotted(&[
        "GATE-FA-01",
        "GATE-FA-02",
        "GATE-FA-03",
        "GATE-ACCT-02",
        "GATE-MKT-01",
    ]);
}

#[test]
fn seed_wp06b_six() {
    assert_rows(&[
        ("GATE-WOOD-03", RC, "17.13", &[]),
        ("GATE-WOOD-04", D, "17.13", &[]),
        ("GATE-WOOD-05", D, "17.13", &[]),
        ("GATE-DEC-01", KA, "26.12", &["KILL-DEC-1"]),
        ("GATE-DEC-02", KA, "26.12", &[]),
        ("GATE-DEC-03", D, "26.12", &[]),
    ]);
    let rows = committed();
    let curve = |id: &str| {
        find(&rows, id)
            .operating_curve
            .iter()
            .map(|(s, r)| format!("{s}={r}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        curve("GATE-WOOD-03"),
        [
            "nominal IID coverage 0.95=97/100",
            "0.80=33/125",
            "0.70=21/500"
        ]
    );
    assert_eq!(
        curve("GATE-DEC-01"),
        [
            "configuration success 0.95=121/125",
            "0.80=127/1000",
            "0.75=17/500"
        ]
    );
    assert_plain(&["GATE-WOOD-04", "GATE-WOOD-05", "GATE-DEC-02", "GATE-DEC-03"]);
    assert_unslotted(&[
        "GATE-WOOD-03",
        "GATE-WOOD-04",
        "GATE-WOOD-05",
        "GATE-DEC-01",
        "GATE-DEC-02",
        "GATE-DEC-03",
    ]);
}

#[test]
fn seed_slice01() {
    assert_rows(&[("GATE-SLICE-01", KA, "40.1", &[])]);
    assert_plain(&["GATE-SLICE-01"]);
    assert_unslotted(&["GATE-SLICE-01"]);
}

#[test]
fn seed_item2_forty_three() {
    // Scope item 2's 43 rows beyond the LEAD DECISION lines, with the claims, owners and arms it lists.
    assert_rows(&[
        ("GATE-LEDGER-01", D, "12.6", &["KILL-LEDGER-1"]),
        ("GATE-DET-01", D, "12.6", &["KILL-DET-1"]),
        ("GATE-GYM-PX-01", D, "27.20", &["KILL-GYM-7"]),
        ("GATE-GYM-FOIL-01", D, "27.20", &[]),
        ("GATE-GYM-POWER-01", D, "27.20", &[]),
        ("GATE-GYM-PAIR-01", D, "27.20", &[]),
        ("GATE-ANCHOR-01", S, "12.6", &[]),
        ("GATE-SOV-01", S, "23.7", &[]),
        ("GATE-SEAL-01", S, "27.20", &["KILL-GYM-SEAL"]),
        ("GATE-GEO-03", P, "13.8", &["KILL-GEO-1"]),
        ("GATE-GROW-ORACLE-01", P, "14.8", &["KILL-GROW-LIFT"]),
        ("GATE-GROW-FIAEST-01", P, "14.8", &[]),
        ("GATE-GROW-FS2-ORACLE-01", P, "14.8", &[]),
        ("GATE-CARB-01", P, "22.9", &["KILL-CARB-RENDER"]),
        ("GATE-GYM-SURR-01", P, "27.20", &[]),
        ("GATE-GEO-01", KA, "13.8", &["KILL-GEO-1"]),
        ("GATE-LB-04", KA, "13.8", &["KILL-GEO-1"]),
        ("GATE-GROW-RECOVER-01", KA, "14.8", &[]),
        ("GATE-GROW-SBC-01", KA, "14.8", &[]),
        ("GATE-GROW-RECON-01", KA, "14.8", &[]),
        ("GATE-GROW-ROLL-01", KA, "14.8", &[]),
        ("GATE-GROW-VOI-01", KA, "14.8", &[]),
        ("GATE-REG-SEARCH-01", KA, "15.8", &[]),
        ("GATE-SCHED-YIELD-01", KA, "16.8", &[]),
        ("GATE-WOOD-02", KA, "17.13", &[]),
        ("GATE-CARB-02", KA, "22.9", &["KILL-CARB-CFBRANCH"]),
        ("GATE-CARB-03", KA, "22.9", &[]),
        ("GATE-GYM-KA-01", KA, "27.20", &[]),
        ("GATE-GYM-POSCTL-01", KA, "27.20", &["KILL-GYM-7"]),
        ("GATE-GYM-BASE-01", KA, "27.20", &[]),
        ("GATE-GYM-TV-01", KA, "27.20", &[]),
        ("GATE-VALUE-01", RV, "2", &["KILL-VALUE-1"]),
        ("GATE-GYM-FAM-01", RV, "27.20", &["KILL-GYM-FAM"]),
        ("GATE-FCST-03", RC, "10.9", &["KILL-FCST-1"]),
        ("GATE-LIVE-01", RC, "10.9", &["KILL-FCST-1"]),
        ("GATE-GROW-HOLDOUT-01", RC, "14.8", &[]),
        ("GATE-GROW-SKILL-01", RC, "14.8", &["KILL-GROW-FAMILY"]),
        ("GATE-GROW-NULL-01", RC, "14.8", &["KILL-FF-GROWTH"]),
        ("GATE-GROW-CONTRAST-01", RC, "14.8", &["KILL-GROW-CONTRAST"]),
        ("GATE-GROW-FS2-HOLDOUT-01", RC, "14.8", &[]),
        ("GATE-GROW-COST-01a", PF, "14.8", &["KILL-GROW-COST"]),
        ("GATE-GROW-COST-01b", PF, "14.8", &[]),
        (
            "GATE-GYM-COST-01",
            PF,
            "27.20",
            &["KILL-GROW-COST", "KILL-GYM-3"],
        ),
    ]);
}

#[test]
fn seed_excludes_unstated() {
    let rows = committed();
    let ids: BTreeSet<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    for absent in [
        "GATE-WEDGE-01",
        "GATE-FIELD-01",
        "GATE-FIELD-02",
        "GATE-FIELD-03",
        "GATE-FIELD-04",
        "GATE-GYM-RESTORE-01",
        "GATE-GYM-NULL-01",
        "GATE-PROMOTE-<class>",
    ] {
        assert!(!ids.contains(absent), "{absent} is seeded");
    }
    let aliases: Vec<&str> = rows
        .iter()
        .filter(|r| r.alias_of.is_some())
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(aliases, ["GATE-DEC-04"]);
    // A stated claim in a planted plan seeds the row; removing every claim form unseeds it.
    let plan = plan();
    let planted = plan.replace("| GATE-WEDGE-01 | ", "| GATE-WEDGE-01 | Discipline: ");
    assert_ne!(planted, plan, "the planted edit applies");
    assert!(
        seed::seed(&planted)
            .unwrap()
            .iter()
            .any(|r| r.id == "GATE-WEDGE-01")
    );
    // Two different stated claims for one gate refuse.
    let conflicting = plan.replace("| GATE-SEAL-01 | Security: ", "| GATE-SEAL-01 | Parity: ");
    assert!(
        seed::seed(&conflicting)
            .unwrap_err()
            .contains("GATE-SEAL-01")
    );
}

// ------------------------------------------------------------------------------------------------ registration

fn row_file(fx: &Fx, name: &str, text: &str) -> PathBuf {
    let path = temp_dir(&format!("rowfile-{name}")).join("row.toml");
    let _ = fx;
    fs::write(&path, text).unwrap();
    path
}

fn gates_bytes(fx: &Fx) -> Vec<u8> {
    fs::read(fx.root.join(GATES_TOML)).unwrap()
}

#[test]
fn register_inserts_sorted() {
    let fx = Fx::new(
        "reginsert",
        &[row("GATE-B-01", ClaimType::Discipline, repo_run())],
    );
    let new = row("GATE-A-01", ClaimType::KnownAnswer, Vec::new());
    let path = row_file(
        &fx,
        "a",
        &String::from_utf8(to_toml(std::slice::from_ref(&new))).unwrap(),
    );
    assert_eq!(
        register_file(&fx.root, "GATE-A-01", &path).unwrap(),
        RegisterOutcome::Inserted
    );
    let rows = parse_gates("t", &gates_bytes(&fx)).unwrap();
    assert_eq!(
        rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["GATE-A-01", "GATE-B-01"]
    );
    assert_eq!(rows[0], new);
    assert_eq!(to_toml(&rows), gates_bytes(&fx), "rewritten canonically");
}

#[test]
fn register_appends_slot() {
    let fx = Fx::new(
        "regappend",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let slot = row(
        "GATE-FIXTURE-01",
        ClaimType::Discipline,
        vec![GateRun::new(Milestone::M1, "v1")],
    );
    assert_eq!(
        register(&fx.root.join(GATES_TOML), &slot).unwrap(),
        RegisterOutcome::RunsAppended(vec![GateRun::new(Milestone::M1, "v1")])
    );
    fx.commit("slot M1");
    // After the gate's first run, a new slot before its own first run is still accepted.
    let mut req = fx.req("GATE-FIXTURE-01", check(OK_DOC, ""));
    req.milestone = Some(Milestone::M0);
    record(&req).unwrap();
    fx.commit("export");
    let later = row(
        "GATE-FIXTURE-01",
        ClaimType::Discipline,
        vec![GateRun::new(Milestone::M2, "v2")],
    );
    assert_eq!(
        register(&fx.root.join(GATES_TOML), &later).unwrap(),
        RegisterOutcome::RunsAppended(vec![GateRun::new(Milestone::M2, "v2")])
    );
    let rows = parse_gates("t", &gates_bytes(&fx)).unwrap();
    assert_eq!(
        rows[0].runs,
        vec![
            GateRun::new(Milestone::M0, "repo"),
            GateRun::new(Milestone::M1, "v1"),
            GateRun::new(Milestone::M2, "v2")
        ]
    );
}

#[test]
fn register_duplicate_refused_240() {
    let existing = row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run());
    let fx = Fx::new("regdup", std::slice::from_ref(&existing));
    let before = gates_bytes(&fx);
    let e = refusal(register(&fx.root.join(GATES_TOML), &existing));
    assert_eq!(e.code, 240);
    assert!(e.message.contains("duplicate row"), "{e}");
    assert_eq!(gates_bytes(&fx), before, "gates.toml unchanged");
}

#[test]
fn register_malformed_refused_240() {
    let fx = Fx::new(
        "regbad",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let before = gates_bytes(&fx);
    let good = String::from_utf8(to_toml(&[row(
        "GATE-NEW-01",
        ClaimType::Discipline,
        Vec::new(),
    )]))
    .unwrap();
    for (name, text) in [
        ("unparseable", "[[gate]\nid = \"GATE-NEW-01\"\n".to_owned()),
        ("idmismatch", good.replace("GATE-NEW-01", "GATE-OTHER-01")),
        (
            "argv",
            good.replace(
                "operating_curve = []",
                "operating_curve = []\nargv = [\"true\"]",
            ),
        ),
        (
            "unknown",
            good.replace(
                "operating_curve = []",
                "operating_curve = []\ncommand = \"true\"",
            ),
        ),
        (
            "tworows",
            good.clone()
                + &good
                    .replace("GATE-NEW-01", "GATE-NEW-02")
                    .lines()
                    .filter(|l| !l.starts_with('#'))
                    .collect::<Vec<_>>()
                    .join("\n"),
        ),
    ] {
        let path = row_file(&fx, name, &text);
        let e = refusal(register_file(&fx.root, "GATE-NEW-01", &path));
        assert_eq!(e.code, 240, "{name}: {e}");
        assert_eq!(gates_bytes(&fx), before, "{name}: gates.toml unchanged");
    }
}

#[test]
fn register_id_mismatch_refused() {
    let fx = Fx::new(
        "regid",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let text = String::from_utf8(to_toml(&[row(
        "GATE-OTHER-01",
        ClaimType::Discipline,
        Vec::new(),
    )]))
    .unwrap();
    let e = refusal(register_file(
        &fx.root,
        "GATE-NEW-01",
        &row_file(&fx, "id", &text),
    ));
    assert!(
        e.message.contains("field id") && e.message.contains("GATE-NEW-01"),
        "{e}"
    );
}

#[test]
fn register_insert_after_first_run_refused_240() {
    let existing = vec![row("GATE-A-01", ClaimType::Discipline, repo_run())];
    let late = row("GATE-B-01", ClaimType::Discipline, repo_run());
    let e = refusal(merge_row(&existing, &late, true, &|_| true));
    assert!(e.message.contains("late row"), "{e}");
    // Before any record the same insert is fine.
    let (rows, outcome) = merge_row(&existing, &late, false, &|_| false).unwrap();
    assert_eq!((rows.len(), outcome), (2, RegisterOutcome::Inserted));
}

#[test]
fn register_field_change_after_record_refused() {
    let existing = vec![row("GATE-A-01", ClaimType::Discipline, repo_run())];
    for field in [
        "claim",
        "owner",
        "threshold",
        "arms",
        "alpha",
        "operating_curve",
    ] {
        let mut changed = existing[0].clone();
        changed.runs = vec![GateRun::new(Milestone::M1, "new")];
        match field {
            "claim" => changed.claim = ClaimType::Parity,
            "owner" => changed.owner = "99.9".to_owned(),
            "threshold" => changed.threshold = "edited".to_owned(),
            "arms" => changed.arms = vec!["KILL-X-1".to_owned()],
            "alpha" => changed.alpha = Some(Ratio::new(1, 20)),
            _ => changed.operating_curve = vec![("p".to_owned(), Ratio::new(1, 2))],
        }
        let e = refusal(merge_row(&existing, &changed, true, &|_| true));
        assert!(
            e.message.contains(&format!("field {field}")),
            "{field}: {e}"
        );
    }
}

#[test]
fn register_slot_change_after_record_refused() {
    let existing = vec![row("GATE-A-01", ClaimType::Discipline, repo_run())];
    let mut changed = existing[0].clone();
    changed.runs[0].applicability = Some("NotApplicable if unadmitted".to_owned());
    let e = refusal(merge_row(&existing, &changed, true, &|_| true));
    assert!(e.message.contains("has an exported record"), "{e}");
    // A slot with no record may still change before its first run.
    merge_row(&existing, &changed, true, &|_| false).unwrap();
    // --register cannot remove a slot: a row omitting the recorded slot registers nothing and refuses.
    let mut removal = existing[0].clone();
    removal.runs.clear();
    let e = refusal(merge_row(&existing, &removal, true, &|_| true));
    assert!(e.message.contains("duplicate row"), "{e}");
}

#[test]
fn register_then_record_needs_commit() {
    let fx = Fx::new(
        "regcommit",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, Vec::new())],
    );
    let slot = row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run());
    register(&fx.root.join(GATES_TOML), &slot).unwrap();
    let e = refusal(record(&fx.req("GATE-FIXTURE-01", check(OK_DOC, ""))));
    assert!(
        e.message.contains("dirty checkout") && e.message.contains("gates.toml"),
        "{e}"
    );
    fx.commit("register slot");
    let (_, verdict, _) = written(&ok_record(&fx, "GATE-FIXTURE-01"));
    assert_eq!(verdict, Verdict::Pass);
}

// ------------------------------------------------------------------------------------------------ protocol

#[test]
fn measure_doc_missing_refuses_240() {
    let fx = Fx::new(
        "nodoc",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let e = refusal(record(&fx.req("GATE-FIXTURE-01", vec!["true".to_owned()])));
    assert_eq!(e.code, 240);
    assert!(e.message.contains("no measurement document"), "{e}");
    assert!(!fx.gate_dir("GATE-FIXTURE-01").exists(), "nothing written");
}

#[test]
fn measure_doc_noncanonical_refuses_240() {
    let fx = Fx::new(
        "baddoc",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let spaced = OK_DOC.replace(",\"n\":1", ", \"n\": 1");
    for doc in [spaced.as_str(), "{\"inputs\":[]}", "[1]"] {
        let e = refusal(record(&fx.req("GATE-FIXTURE-01", check(doc, ""))));
        assert!(e.message.contains("measurement document"), "{doc}: {e}");
    }
    let unknown = doc_with(&[("extra", J::Null)]);
    assert!(
        refusal(record(&fx.req("GATE-FIXTURE-01", check(&unknown, ""))))
            .message
            .contains("unknown field extra")
    );
    assert!(!fx.gate_dir("GATE-FIXTURE-01").exists(), "nothing written");
}

fn control(expected: i64, observed: Option<i64>) -> Control {
    Control {
        fixture: "planted".to_owned(),
        expected,
        observed,
        exit: 8,
        digest: [0; 32],
    }
}

#[test]
fn verdict_pass_rule() {
    let met = vec![("r".to_owned(), "1".to_owned(), true)];
    let unmet = vec![("r".to_owned(), "1".to_owned(), false)];
    assert_eq!(base_verdict(0, &[], &met), Verdict::Pass);
    assert_eq!(
        base_verdict(0, &[control(240, Some(240))], &met),
        Verdict::Pass
    );
    assert_eq!(base_verdict(1, &[], &met), Verdict::Fail);
    assert_eq!(base_verdict(0, &[], &unmet), Verdict::Fail);
    let fx = Fx::new(
        "verdict",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    assert_eq!(written(&ok_record(&fx, "GATE-FIXTURE-01")).1, Verdict::Pass);
    let unmet_doc = doc_with(&[(
        "results",
        J::Array(vec![J::Array(vec![
            J::str("r"),
            J::str("0"),
            J::Bool(false),
        ])]),
    )]);
    assert_eq!(
        written(&record(&fx.req("GATE-FIXTURE-01", check(&unmet_doc, ""))).unwrap()).1,
        Verdict::Fail
    );
}

#[test]
fn verdict_fail_on_control_mismatch() {
    let met = vec![("r".to_owned(), "1".to_owned(), true)];
    assert_eq!(base_verdict(0, &[control(8, Some(6))], &met), Verdict::Fail);
    assert_eq!(base_verdict(0, &[control(8, None)], &met), Verdict::Fail);
    let fx = Fx::new(
        "ctl",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let planted = J::Array(vec![
        J::str("planted_missing_heading"),
        J::Int(525),
        J::Int(240),
        J::Int(8),
        J::str(hex(&[7; 32])),
    ]);
    let doc = doc_with(&[("controls", J::Array(vec![planted]))]);
    let out = record(&fx.req("GATE-FIXTURE-01", check(&doc, ""))).unwrap();
    assert_eq!(written(&out).1, Verdict::Fail);
    let (_, rec) = fx.export(&out);
    let measured = decode_measurements(&fx.blob("GATE-FIXTURE-01", &rec.measurements)).unwrap();
    assert_eq!(
        measured.controls,
        vec![Control {
            fixture: "planted_missing_heading".to_owned(),
            expected: 525,
            observed: Some(240),
            exit: 8,
            digest: [7; 32]
        }]
    );
}

#[test]
fn verdict_lower_only() {
    let run = GateRun::new(Milestone::M0, "repo");
    assert_eq!(
        lower_verdict(Verdict::Pass, Some(Verdict::Pending), &run, false).unwrap(),
        Verdict::Pending
    );
    assert_eq!(
        lower_verdict(Verdict::Pass, Some(Verdict::Indeterminate), &run, false).unwrap(),
        Verdict::Indeterminate
    );
    assert_eq!(
        lower_verdict(Verdict::Pass, None, &run, false).unwrap(),
        Verdict::Pass
    );
    assert_eq!(
        code(lower_verdict(
            Verdict::Fail,
            Some(Verdict::Pass),
            &run,
            false
        )),
        240
    );
    assert_eq!(
        code(lower_verdict(
            Verdict::Fail,
            Some(Verdict::Pending),
            &run,
            false
        )),
        240
    );
    let fx = Fx::new(
        "lower",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let doc = doc_with(&[("verdict", J::str("Indeterminate"))]);
    assert_eq!(
        written(&record(&fx.req("GATE-FIXTURE-01", check(&doc, ""))).unwrap()).1,
        Verdict::Indeterminate
    );
    let raise = doc_with(&[("verdict", J::str("Pass"))]);
    assert_eq!(
        code(record(
            &fx.req("GATE-FIXTURE-01", check(&raise, "; exit 1"))
        )),
        240
    );
}

#[test]
fn notapplicable_needs_predeclared() {
    let plain = GateRun::new(Milestone::M0, "repo");
    let mut predeclared = plain.clone();
    predeclared.applicability = Some("NotApplicable if OPEN-WOOD-1 is unadmitted".to_owned());
    assert_eq!(
        code(lower_verdict(
            Verdict::Pass,
            Some(Verdict::NotApplicable),
            &plain,
            true
        )),
        240
    );
    assert_eq!(
        code(lower_verdict(
            Verdict::Pass,
            Some(Verdict::NotApplicable),
            &predeclared,
            false
        )),
        240
    );
    assert_eq!(
        lower_verdict(
            Verdict::Pass,
            Some(Verdict::NotApplicable),
            &predeclared,
            true
        )
        .unwrap(),
        Verdict::NotApplicable
    );
    let fx = Fx::new(
        "na",
        &[row(
            "GATE-FIXTURE-01",
            ClaimType::Discipline,
            vec![predeclared],
        )],
    );
    let no_evidence = doc_with(&[("verdict", J::str("NotApplicable"))]);
    assert_eq!(
        code(record(&fx.req("GATE-FIXTURE-01", check(&no_evidence, "")))),
        240
    );
    let with_evidence = doc_with(&[
        ("verdict", J::str("NotApplicable")),
        ("applicability_evidence", J::str("README")),
    ]);
    let out = record(&fx.req("GATE-FIXTURE-01", check(&with_evidence, ""))).unwrap();
    let (_, rec) = fx.export(&out);
    assert_eq!(rec.verdict, Verdict::NotApplicable);
    assert_eq!(
        rec.applicability_evidence,
        Some(blake3::hash_bytes(b"fixture\n").0)
    );
    let (id, ..) = written(&out);
    verify_record(
        &fx.gate_dir("GATE-FIXTURE-01")
            .join(format!("{}.json", hex(&id))),
    )
    .unwrap();
}

#[test]
fn run_numbering_increments() {
    let runs = vec![
        GateRun::new(Milestone::M0, "a"),
        GateRun::new(Milestone::M0, "b"),
    ];
    let fx = Fx::new(
        "runs",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, runs)],
    );
    let mut req = fx.req("GATE-FIXTURE-01", check(OK_DOC, "; echo 1"));
    req.milestone = Some(Milestone::M0);
    req.scope = Some("a".to_owned());
    assert_eq!(written(&record(&req).unwrap()).2, 1);
    req.argv = check(OK_DOC, "; echo 2");
    assert_eq!(written(&record(&req).unwrap()).2, 2);
    fx.commit("exports");
    req.argv = check(OK_DOC, "; echo 3");
    assert_eq!(
        written(&record(&req).unwrap()).2,
        3,
        "numbering continues across commits"
    );
    req.scope = Some("b".to_owned());
    assert_eq!(
        written(&record(&req).unwrap()).2,
        1,
        "each (milestone, scope) numbers its own runs"
    );
}

#[test]
fn equal_record_not_rewritten() {
    let fx = Fx::new(
        "dup",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (id, ..) = written(&ok_record(&fx, "GATE-FIXTURE-01"));
    let listing = |fx: &Fx| {
        let mut names: Vec<String> = fs::read_dir(fx.gate_dir("GATE-FIXTURE-01"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };
    let before = listing(&fx);
    match ok_record(&fx, "GATE-FIXTURE-01") {
        RecordOutcome::Existing { id: again, .. } => assert_eq!(again, id),
        other => panic!("expected the existing record, got {other:?}"),
    }
    assert_eq!(listing(&fx), before, "nothing written");
}

#[test]
fn bead_records_plan_id() {
    let fx = Fx::new(
        "bead",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (_, rec) = fx.export(&ok_record(&fx, "GATE-FIXTURE-01"));
    assert_eq!(rec.bead, "BD-007");
    for bad in ["ff-bd-007-zw2", "BD-7", "BD-", "bd-007"] {
        let mut req = fx.req("GATE-FIXTURE-01", check(OK_DOC, ""));
        req.bead = bad.to_owned();
        assert!(
            refusal(record(&req)).message.contains("plan bead id"),
            "{bad}"
        );
    }
}

#[test]
fn inputs_blobbed_plain_blake3() {
    let fx = Fx::new(
        "inputs",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (_, rec) = fx.export(&ok_record(&fx, "GATE-FIXTURE-01"));
    let lock = fs::read(fx.root.join("Cargo.lock")).unwrap();
    assert_eq!(rec.inputs, vec![blake3::hash_bytes(&lock).0]);
    assert_eq!(fx.blob("GATE-FIXTURE-01", &rec.inputs[0]), lock);
    for bad in ["../outside", "/etc/hosts", "missing.txt"] {
        let doc = doc_with(&[("inputs", J::Array(vec![J::str(bad)]))]);
        assert_eq!(
            code(record(&fx.req("GATE-FIXTURE-01", check(&doc, "")))),
            240,
            "{bad}"
        );
    }
}

// ------------------------------------------------------------------------------------------------ hosts

fn hosts() -> Vec<Host> {
    parse_hosts(
        "t",
        (host_row("a", "linux", "x86_64") + &host_row("b", "macos", "aarch64")).as_bytes(),
    )
    .unwrap()
}

#[test]
fn host_from_env() {
    assert_eq!(
        resolve_host(&hosts(), Some("a"), "linux", "x86_64")
            .unwrap()
            .id,
        "a"
    );
    assert_eq!(
        resolve_host(&hosts(), Some("b"), "macos", "aarch64")
            .unwrap()
            .kind,
        HostKind::Build
    );
    let fx = Fx::new(
        "host",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    assert_eq!(fx.export(&ok_record(&fx, "GATE-FIXTURE-01")).1.host, HOST);
}

#[test]
fn host_missing_row_refuses_240() {
    assert!(
        refusal(resolve_host(&hosts(), Some("nope"), "linux", "x86_64"))
            .message
            .contains("no registries/hosts.toml row")
    );
    assert!(
        refusal(resolve_host(&hosts(), None, "linux", "x86_64"))
            .message
            .contains(HOST_ENV)
    );
    let fx = Fx::new(
        "nohost",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let mut req = fx.req("GATE-FIXTURE-01", check(OK_DOC, ""));
    req.host = Some("unregistered".to_owned());
    assert_eq!(code(record(&req)), 240);
    assert!(!fx.gate_dir("GATE-FIXTURE-01").exists());
}

#[test]
fn host_os_mismatch_refuses_240() {
    assert!(
        refusal(resolve_host(&hosts(), Some("a"), "macos", "x86_64"))
            .message
            .contains("field os")
    );
    let fx = Fx::new(
        "os",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let mut req = fx.req("GATE-FIXTURE-01", check(OK_DOC, ""));
    req.host = Some("other-os".to_owned());
    assert!(refusal(record(&req)).message.contains("field os"));
}

#[test]
fn host_arch_mismatch_refuses_240() {
    assert!(
        refusal(resolve_host(&hosts(), Some("a"), "linux", "aarch64"))
            .message
            .contains("field arch")
    );
    let fx = Fx::new(
        "arch",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let mut req = fx.req("GATE-FIXTURE-01", check(OK_DOC, ""));
    req.host = Some("other-arch".to_owned());
    assert!(refusal(record(&req)).message.contains("field arch"));
}

#[test]
fn hosts_toml_validates() {
    let good = host_row("a", "linux", "x86_64");
    assert_eq!(parse_hosts("t", good.as_bytes()).unwrap().len(), 1);
    for (name, bad) in [
        ("kind", good.replace("\"build\"", "\"server\"")),
        ("duplicate", good.clone() + &good),
        ("extra", good.clone() + "owner = \"x\"\n"),
        ("missing", good.replace("arch = \"x86_64\"\n", "")),
        ("toplevel", "id = \"a\"\n".to_owned()),
    ] {
        assert_eq!(code(parse_hosts("t", bad.as_bytes())), 240, "{name}");
    }
    let committed = parse_hosts(HOSTS_TOML, &fs::read(root().join(HOSTS_TOML)).unwrap()).unwrap();
    assert!(
        committed.iter().all(|h| !h.id.is_empty()),
        "owner-set rows (empty at commit 1)"
    );
}

// ------------------------------------------------------------------------------------------------ blobs

#[test]
fn blob_names_derive_key_and_plain() {
    let fx = Fx::new(
        "blobs",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (_, rec) = fx.export(&ok_record(&fx, "GATE-FIXTURE-01"));
    let exec = fx.blob("GATE-FIXTURE-01", &rec.outputs);
    assert_eq!(
        blake3::hash_domain(RECORD_DOMAIN, &exec).0,
        rec.outputs,
        "outputs: derive-key name"
    );
    let meas = fx.blob("GATE-FIXTURE-01", &rec.measurements);
    assert_eq!(
        blake3::hash_domain(RECORD_DOMAIN, &meas).0,
        rec.measurements,
        "measurements: derive-key name"
    );
    let lock = fs::read(fx.root.join("Cargo.lock")).unwrap();
    let lock_name = blake3::hash_bytes(&lock).0;
    assert_eq!(
        fx.blob("GATE-FIXTURE-01", &lock_name),
        lock,
        "Cargo.lock: plain BLAKE3 name"
    );
    assert_eq!(
        sha256::digest(&lock),
        rec.cargo_lock_sha256,
        "intake rechecks Cargo.lock against its SHA-256"
    );
}

#[test]
fn blobs_under_gate_dir() {
    let fx = Fx::new(
        "blobdir",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let (id, ..) = written(&ok_record(&fx, "GATE-FIXTURE-01"));
    let status = run_git(
        &fx.root,
        &["status", "--porcelain", "--untracked-files=all"],
    );
    for line in status.lines() {
        let path = line.strip_prefix("?? ").unwrap();
        let ok = path == format!("{EXPORT_DIR}/GATE-FIXTURE-01/{}.json", hex(&id))
            || path.starts_with(&format!("{EXPORT_DIR}/GATE-FIXTURE-01/blobs/"));
        assert!(ok, "unexpected write {path}");
    }
    assert_eq!(
        status.lines().count(),
        4,
        "record + execution + measurement + Cargo.lock blobs:\n{status}"
    );
}

// ------------------------------------------------------------------------------------------------ closure

fn fake(gate: &str, scope: &str, run: u32, verdict: Verdict) -> ([u8; 32], GateMeasurementRecord) {
    let mut r = golden_record();
    r.gate = gate.to_owned();
    r.scope = scope.to_owned();
    r.run = run;
    r.verdict = verdict;
    r.dispositions = Vec::new();
    ([run as u8; 32], r)
}

fn closure_rows() -> Vec<GateDef> {
    let mut alias = row("GATE-B-01", ClaimType::KnownAnswer, Vec::new());
    alias.alias_of = Some("GATE-A-01".to_owned());
    let mut na = GateRun::new(Milestone::M0, "na");
    na.applicability = Some("NotApplicable if absent".to_owned());
    vec![
        row(
            "GATE-A-01",
            ClaimType::Discipline,
            vec![
                GateRun::new(Milestone::M0, "repo"),
                GateRun::new(Milestone::M1, "x"),
                na,
            ],
        ),
        alias,
        row(
            "GATE-C-01",
            ClaimType::Discipline,
            vec![GateRun::new(Milestone::M0, "quarterly")],
        ),
    ]
}

fn lines_for(
    records: Vec<([u8; 32], GateMeasurementRecord)>,
    verify_ok: bool,
) -> Result<Vec<ClosureLine>, GateError> {
    let records_of = |gate: &str| {
        Ok::<_, GateError>(
            records
                .iter()
                .filter(|(_, r)| r.gate == gate)
                .cloned()
                .collect(),
        )
    };
    let verify = |_: &str, _: &[u8; 32]| {
        if verify_ok {
            Ok(())
        } else {
            Err(rejected("forged"))
        }
    };
    closure_lines(&closure_rows(), Milestone::M0, &records_of, &verify)
}

#[test]
fn closure_lists_registered_runs() {
    let lines = lines_for(
        vec![
            fake("GATE-A-01", "repo", 1, Verdict::Fail),
            fake("GATE-A-01", "repo", 2, Verdict::Pass),
        ],
        true,
    );
    let lines = lines.unwrap_or_else(|e| {
        // run 1 is a Fail with no kill, but the latest record (run 2) decides.
        panic!("{e}")
    });
    let slots: Vec<(String, String, bool)> = lines
        .iter()
        .map(|l| (l.gate.clone(), l.scope.clone(), l.closed))
        .collect();
    assert_eq!(
        slots,
        [
            ("GATE-A-01".to_owned(), "repo".to_owned(), true),
            ("GATE-A-01".to_owned(), "na".to_owned(), false),
            ("GATE-C-01".to_owned(), "quarterly".to_owned(), false),
        ]
    );
    assert_eq!(lines[0].run, Some(2));
    assert_eq!(lines[2].why, "no exported record");
    let json = String::from_utf8(p8::encode(&lines[0].to_json()).unwrap()).unwrap();
    assert!(
        json.starts_with("{\"gate\":\"GATE-A-01\",\"milestone\":\"M0\",\"record\":\"0202"),
        "{json}"
    );
    assert!(json.contains("\"state\":\"closed\""), "{json}");
}

#[test]
fn closure_na_without_predeclared_refuses_240() {
    let e = refusal(lines_for(
        vec![fake("GATE-A-01", "repo", 1, Verdict::NotApplicable)],
        true,
    ));
    assert!(
        e.message.contains("NotApplicable without predeclared"),
        "{e}"
    );
    let (id, mut rec) = fake("GATE-A-01", "na", 1, Verdict::NotApplicable);
    assert_eq!(
        code(lines_for(vec![(id, rec.clone())], true)),
        240,
        "predeclared but no evidence"
    );
    rec.applicability_evidence = Some([3; 32]);
    let lines = lines_for(vec![(id, rec)], true).unwrap();
    assert!(lines.iter().find(|l| l.scope == "na").unwrap().closed);
}

#[test]
fn closure_fail_without_kill_refuses_240() {
    let e = refusal(lines_for(
        vec![fake("GATE-A-01", "repo", 1, Verdict::Fail)],
        true,
    ));
    assert!(e.message.contains("Fail with no fired kill"), "{e}");
    let (id, mut rec) = fake("GATE-A-01", "repo", 1, Verdict::Fail);
    rec.dispositions = vec![("KILL-A-1".to_owned(), [4; 32])];
    let lines = lines_for(vec![(id, rec)], true).unwrap();
    assert!(!lines[0].closed, "fallback verification is outside BD-007");
}

#[test]
fn closure_pending_keeps_open() {
    for v in [Verdict::Pending, Verdict::Indeterminate] {
        let lines = lines_for(vec![fake("GATE-A-01", "repo", 1, v)], true).unwrap();
        assert!(!lines[0].closed, "{v}");
        assert!(lines[0].why.contains("keeps the run open"));
    }
    let lines = lines_for(vec![fake("GATE-A-01", "repo", 1, Verdict::Pass)], false).unwrap();
    assert!(
        !lines[0].closed,
        "a Pass that fails verification stays open"
    );
    assert!(lines[0].why.contains("fails verification"));
}

#[test]
fn closure_reads_a_real_repository() {
    let fx = Fx::new(
        "closure",
        &[row("GATE-FIXTURE-01", ClaimType::Discipline, repo_run())],
    );
    let lines = closure(&fx.root, Milestone::M0).unwrap();
    assert!(!lines[0].closed);
    ok_record(&fx, "GATE-FIXTURE-01");
    let lines = closure(&fx.root, Milestone::M0).unwrap();
    assert!(lines[0].closed, "{:?}", lines[0]);
    assert!(closure(&fx.root, Milestone::M1).unwrap().is_empty());
}

// ------------------------------------------------------------------------------------------------ layering

#[test]
fn no_forestry_dependency() {
    let out = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--locked",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "cargo metadata: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let meta = p8::parse_lenient(&out.stdout).unwrap();
    let packages = meta.get("packages").and_then(J::as_array).unwrap();
    let xtask = packages
        .iter()
        .find(|p| p.get("name").and_then(J::as_str) == Some("xtask"))
        .unwrap();
    let deps: Vec<&str> = xtask
        .get("dependencies")
        .and_then(J::as_array)
        .unwrap()
        .iter()
        .filter_map(|d| d.get("name").and_then(J::as_str))
        .collect();
    assert!(
        deps.iter().all(|d| !d.starts_with("fforest")),
        "xtask depends on {deps:?}"
    );
    assert!(deps.is_empty(), "xtask stays std-only: {deps:?}");
    assert!(packages.iter().any(|p| {
        p.get("name")
            .and_then(J::as_str)
            .is_some_and(|n| n.starts_with("fforest"))
    }));
}

/// One clock value never yields a shared measurement path: 16 reservations at the same (pid, nanos) get 16
/// distinct directories. (Regression: names were checked with `exists()` only, so two recorders reading the same
/// clock value shared one path and a check that wrote no document read another check's. The reservation is
/// `create_dir`, atomic across threads and processes alike; this replaces a 16-thread race test, since INV-CX-1
/// leaves spawning threads to fforest-runtime and xtask is scanned by check-caps.)
#[test]
fn measure_dirs_unique_for_one_clock_value() {
    let base = fresh_measure_dir().unwrap();
    let dirs: std::collections::BTreeSet<PathBuf> = (0..16)
        .map(|_| fresh_measure_dir_in(&base, 7, 42).unwrap())
        .collect();
    assert_eq!(dirs.len(), 16);
    for d in &dirs {
        assert!(d.is_dir() && d.starts_with(&base));
    }
}

/// BD-168 (`GATE-GROW-RECOVER-01`, B3D-WP-00-13, B3D-LEAD-18d): the FMT-GATE-1 row parses cleanly,
/// freezes the M0 `fixture-v1` slot, binds its definition digest into a recorded KnownAnswer export,
/// and changes its definition digest whenever the threshold text changes.
#[test]
fn recover01_row_frozen() {
    let rows = committed();
    let recover = find(&rows, "GATE-GROW-RECOVER-01").clone();
    assert_eq!(recover.claim, ClaimType::KnownAnswer);
    assert_eq!(recover.owner, "14.8");
    assert!(recover.arms.is_empty(), "RECOVER-01 arms no kill");
    assert_eq!(recover.runs, vec![GateRun::new(Milestone::M0, "fixture-v1")]);

    let dig = definition_digest(&recover);
    let mut changed = recover.clone();
    changed.threshold.push_str(" (mutated)");
    assert_ne!(
        definition_digest(&changed),
        dig,
        "mutating threshold must change definition digest"
    );

    let fx = Fx::new("recover01-frozen", std::slice::from_ref(&recover));
    let doc = String::from_utf8(encode_measure_doc(&MeasureDoc {
        inputs: vec!["Cargo.lock".to_owned()],
        thresholds: vec![("main_wald".to_owned(), "W <= 14.3371 in >= 90/100".to_owned())],
        results: vec![("main".to_owned(), "95/100".to_owned(), true)],
        controls: Vec::new(),
        n: 100,
        n_eff: None,
        synthetic: true,
        verdict: None,
        applicability_evidence: None,
        alpha_run: None,
        dispositions: Vec::new(),
    }))
    .unwrap();
    let mut req = fx.req("GATE-GROW-RECOVER-01", check(&doc, ""));
    req.milestone = Some(Milestone::M0);
    req.scope = Some("fixture-v1".to_owned());
    req.bead = "BD-168".to_owned();

    let out = record(&req).unwrap();
    let (_, rec) = fx.export(&out);
    assert_eq!(rec.gate, "GATE-GROW-RECOVER-01");
    assert_eq!(rec.definition, dig);
    assert_eq!(rec.milestone, Milestone::M0);
    assert_eq!(rec.scope, "fixture-v1");
    assert_eq!(rec.verdict, Verdict::Pass);
    assert!(rec.synthetic);
    assert_eq!(rec.n, 100);
    assert!(rec.dispositions.is_empty());
    assert_eq!(rec.bead, "BD-168");

    let RecordOutcome::Written { path, .. } = out else {
        panic!("expected Written outcome");
    };
    verify_record(&path).unwrap();
}

/// BD-168 (B3D-WP-00F-a): on a fixture registry holding BD-007's seeded GATE-GROW-RECOVER-01 row
/// with `runs = []`, registering the M0 `fixture-v1` slot returns `RunsAppended`, rewrites
/// `registries/gates.toml` canonically, and refuses a duplicate registration with FFOREST-REF-240.
#[test]
fn register_run_slot() {
    let rows = committed();
    let mut seeded = find(&rows, "GATE-GROW-RECOVER-01").clone();
    let slotted = seeded.clone();
    seeded.runs.clear();

    let fx = Fx::new("recover01-slot", std::slice::from_ref(&seeded));
    let row_text = String::from_utf8(to_toml(std::slice::from_ref(&slotted))).unwrap();
    let row_path = fx.root.join("recover01_slot.toml");
    fs::write(&row_path, row_text.as_bytes()).unwrap();

    let outcome = register_file(&fx.root, "GATE-GROW-RECOVER-01", &row_path).unwrap();
    assert_eq!(
        outcome,
        RegisterOutcome::RunsAppended(vec![GateRun::new(Milestone::M0, "fixture-v1")])
    );
    let rewritten = fs::read(fx.root.join(GATES_TOML)).unwrap();
    assert_eq!(
        rewritten,
        to_toml(std::slice::from_ref(&slotted)),
        "gates.toml must be rewritten in canonical order"
    );

    let dup = refusal(register_file(&fx.root, "GATE-GROW-RECOVER-01", &row_path));
    assert_eq!(dup.code, 240);
    assert!(dup.message.contains("duplicate row"), "{dup}");
    assert_eq!(
        fs::read(fx.root.join(GATES_TOML)).unwrap(),
        rewritten,
        "duplicate registration must not modify gates.toml"
    );
}

/// BD-162 (`GATE-GROW-SBC-01`, B3D-WP-00-13, B3D-WP-05a-114): the FMT-GATE-1 row freezes the M0
/// `fixture-v1` slot, binds its definition digest into a recorded KnownAnswer export (`n = 1000`,
/// `synthetic = true`, `alpha_run = 1/1000`), and mutating threshold changes its definition digest.
#[test]
fn sbc01_row_frozen() {
    let rows = committed();
    let sbc = find(&rows, "GATE-GROW-SBC-01").clone();
    assert_eq!(sbc.claim, ClaimType::KnownAnswer);
    assert_eq!(sbc.owner, "14.8");
    assert!(sbc.arms.is_empty(), "SBC-01 arms no kill");
    assert_eq!(sbc.runs, vec![GateRun::new(Milestone::M0, "fixture-v1")]);

    let dig = definition_digest(&sbc);
    let mut changed = sbc.clone();
    changed.threshold.push_str(" (mutated)");
    assert_ne!(definition_digest(&changed), dig);

    let fx = Fx::new("sbc01-frozen", std::slice::from_ref(&sbc));
    let doc = String::from_utf8(encode_measure_doc(&MeasureDoc {
        inputs: vec!["Cargo.lock".to_owned()],
        thresholds: vec![("chi2_df12".to_owned(), "chi2 <= 32.909 at alpha=1/1000".to_owned())],
        results: vec![("matched_sbc".to_owned(), "0/10 rejected".to_owned(), true)],
        controls: Vec::new(),
        n: 1000,
        n_eff: None,
        synthetic: true,
        verdict: None,
        applicability_evidence: None,
        alpha_run: Some(Ratio::new(1, 1000)),
        dispositions: Vec::new(),
    }))
    .unwrap();
    let mut req = fx.req("GATE-GROW-SBC-01", check(&doc, ""));
    req.milestone = Some(Milestone::M0);
    req.scope = Some("fixture-v1".to_owned());
    req.bead = "BD-162".to_owned();

    let out = record(&req).unwrap();
    let (_, rec) = fx.export(&out);
    assert_eq!(rec.gate, "GATE-GROW-SBC-01");
    assert_eq!(rec.definition, dig);
    assert_eq!(rec.milestone, Milestone::M0);
    assert_eq!(rec.scope, "fixture-v1");
    assert_eq!(rec.verdict, Verdict::Pass);
    assert!(rec.synthetic);
    assert_eq!(rec.n, 1000);
    assert_eq!(rec.alpha_run, Some(Ratio::new(1, 1000)));
    assert!(rec.dispositions.is_empty());
    assert_eq!(rec.bead, "BD-162");

    let RecordOutcome::Written { path, .. } = out else {
        panic!("expected Written outcome");
    };
    verify_record(&path).unwrap();
}

/// BD-162 (B3D-WP-00F-a): registering the M0 `fixture-v1` slot onto BD-007's seeded
/// `GATE-GROW-SBC-01` row (`runs = []`) returns `RunsAppended`, rewrites `registries/gates.toml`
/// canonically, and refuses a duplicate registration with `FFOREST-REF-240`.
#[test]
fn register_sbc01_run_slot() {
    let rows = committed();
    let mut seeded = find(&rows, "GATE-GROW-SBC-01").clone();
    let slotted = seeded.clone();
    seeded.runs.clear();

    let fx = Fx::new("sbc01-slot", std::slice::from_ref(&seeded));
    let row_text = String::from_utf8(to_toml(std::slice::from_ref(&slotted))).unwrap();
    let row_path = fx.root.join("sbc01_slot.toml");
    fs::write(&row_path, row_text.as_bytes()).unwrap();

    let outcome = register_file(&fx.root, "GATE-GROW-SBC-01", &row_path).unwrap();
    assert_eq!(
        outcome,
        RegisterOutcome::RunsAppended(vec![GateRun::new(Milestone::M0, "fixture-v1")])
    );
    let rewritten = fs::read(fx.root.join(GATES_TOML)).unwrap();
    assert_eq!(rewritten, to_toml(std::slice::from_ref(&slotted)));

    let dup = refusal(register_file(&fx.root, "GATE-GROW-SBC-01", &row_path));
    assert_eq!(dup.code, 240);
    assert!(dup.message.contains("duplicate row"), "{dup}");
    assert_eq!(fs::read(fx.root.join(GATES_TOML)).unwrap(), rewritten);
}

/// BD-165 (`GATE-GROW-ROLL-01`, B3D-WP-00-13, B3D-LEAD-18d): the FMT-GATE-1 row freezes the M1
/// `fixture-v1` slot, binds its definition digest into a recorded KnownAnswer export (`n = 10003`,
/// `synthetic = true`, `dispositions = []`), and mutating threshold changes its definition digest.
#[test]
fn roll01_row_frozen() {
    let rows = committed();
    let roll = find(&rows, "GATE-GROW-ROLL-01").clone();
    assert_eq!(roll.claim, ClaimType::KnownAnswer);
    assert_eq!(roll.owner, "14.8");
    assert!(roll.arms.is_empty(), "ROLL-01 arms no kill");
    assert_eq!(roll.runs, vec![GateRun::new(Milestone::M1, "fixture-v1")]);

    let dig = definition_digest(&roll);
    let mut changed = roll.clone();
    changed.threshold.push_str(" (mutated)");
    assert_ne!(definition_digest(&changed), dig);

    let fx = Fx::new("roll01-frozen", std::slice::from_ref(&roll));
    let doc = String::from_utf8(encode_measure_doc(&MeasureDoc {
        inputs: vec!["Cargo.lock".to_owned()],
        thresholds: vec![
            ("identities".to_owned(), "10000/10000".to_owned()),
            ("planted_711".to_owned(), "3/3".to_owned()),
        ],
        results: vec![
            ("identities".to_owned(), "10000/10000".to_owned(), true),
            ("planted_711".to_owned(), "3/3".to_owned(), true),
        ],
        controls: vec![Control {
            fixture: "c1_residual_701".to_owned(),
            expected: 701,
            observed: Some(701),
            exit: 8,
            digest: [0u8; 32],
        }],
        n: 10_003,
        n_eff: None,
        synthetic: true,
        verdict: None,
        applicability_evidence: None,
        alpha_run: None,
        dispositions: Vec::new(),
    }))
    .unwrap();
    let mut req = fx.req("GATE-GROW-ROLL-01", check(&doc, ""));
    req.milestone = Some(Milestone::M1);
    req.scope = Some("fixture-v1".to_owned());
    req.bead = "BD-165".to_owned();

    let out = record(&req).unwrap();
    let (_, rec) = fx.export(&out);
    assert_eq!(rec.gate, "GATE-GROW-ROLL-01");
    assert_eq!(rec.definition, dig);
    assert_eq!(rec.milestone, Milestone::M1);
    assert_eq!(rec.scope, "fixture-v1");
    assert_eq!(rec.verdict, Verdict::Pass);
    assert!(rec.synthetic);
    assert_eq!(rec.n, 10_003);
    assert!(rec.alpha_run.is_none());
    assert!(rec.dispositions.is_empty());
    assert_eq!(rec.bead, "BD-165");

    let RecordOutcome::Written { path, .. } = out else {
        panic!("expected Written outcome");
    };
    verify_record(&path).unwrap();
}

/// BD-165 (B3D-WP-00F-a): registering the M1 `fixture-v1` slot onto BD-007's seeded
/// `GATE-GROW-ROLL-01` row (`runs = []`) returns `RunsAppended`, rewrites `registries/gates.toml`
/// canonically, and refuses a duplicate registration with `FFOREST-REF-240`.
#[test]
fn register_roll01_run_slot() {
    let rows = committed();
    let mut seeded = find(&rows, "GATE-GROW-ROLL-01").clone();
    let slotted = seeded.clone();
    seeded.runs.clear();

    let fx = Fx::new("roll01-slot", std::slice::from_ref(&seeded));
    let row_text = String::from_utf8(to_toml(std::slice::from_ref(&slotted))).unwrap();
    let row_path = fx.root.join("roll01_slot.toml");
    fs::write(&row_path, row_text.as_bytes()).unwrap();

    let outcome = register_file(&fx.root, "GATE-GROW-ROLL-01", &row_path).unwrap();
    assert_eq!(
        outcome,
        RegisterOutcome::RunsAppended(vec![GateRun::new(Milestone::M1, "fixture-v1")])
    );
    let rewritten = fs::read(fx.root.join(GATES_TOML)).unwrap();
    assert_eq!(rewritten, to_toml(std::slice::from_ref(&slotted)));

    let dup = refusal(register_file(&fx.root, "GATE-GROW-ROLL-01", &row_path));
    assert_eq!(dup.code, 240);
    assert!(dup.message.contains("duplicate row"), "{dup}");
    assert_eq!(fs::read(fx.root.join(GATES_TOML)).unwrap(), rewritten);
}

/// BD-182 (`GATE-REG-LEGAL-01`, B3D-LEAD-09): the registered FMT-GATE-1 row carries claim
/// KnownAnswer, owner 15.8, arms `["KILL-REG-LEGAL"]`, and M1 slot `testpit:regime-legal-60`,
/// binding its definition digest into a recorded Pass export (`n = 60`, `dispositions = []`).
#[test]
fn legal01_row_frozen() {
    let rows = committed();
    let legal = find(&rows, "GATE-REG-LEGAL-01").clone();
    assert_eq!(legal.claim, ClaimType::KnownAnswer);
    assert_eq!(legal.owner, "15.8");
    assert_eq!(legal.arms, vec!["KILL-REG-LEGAL".to_owned()]);
    assert_eq!(
        legal.runs,
        vec![GateRun::new(Milestone::M1, "testpit:regime-legal-60")]
    );

    let dig = definition_digest(&legal);
    let mut changed = legal.clone();
    changed.threshold.push_str(" (mutated)");
    assert_ne!(definition_digest(&changed), dig);

    let fx = Fx::new("legal01-frozen", std::slice::from_ref(&legal));
    let doc = String::from_utf8(encode_measure_doc(&MeasureDoc {
        inputs: vec!["Cargo.lock".to_owned()],
        thresholds: vec![("dispositions".to_owned(), "60/60".to_owned())],
        results: vec![("dispositions".to_owned(), "60/60".to_owned(), true)],
        controls: Vec::new(),
        n: 60,
        n_eff: None,
        synthetic: true,
        verdict: None,
        applicability_evidence: None,
        alpha_run: None,
        dispositions: Vec::new(),
    }))
    .unwrap();
    let mut req = fx.req("GATE-REG-LEGAL-01", check(&doc, ""));
    req.milestone = Some(Milestone::M1);
    req.scope = Some("testpit:regime-legal-60".to_owned());
    req.bead = "BD-182".to_owned();

    let out = record(&req).unwrap();
    let (_, rec) = fx.export(&out);
    assert_eq!(rec.gate, "GATE-REG-LEGAL-01");
    assert_eq!(rec.definition, dig);
    assert_eq!(rec.milestone, Milestone::M1);
    assert_eq!(rec.scope, "testpit:regime-legal-60");
    assert_eq!(rec.verdict, Verdict::Pass);
    assert_eq!(rec.n, 60);
    assert!(rec.dispositions.is_empty());
    assert_eq!(rec.bead, "BD-182");

    let RecordOutcome::Written { path, .. } = out else {
        panic!("expected Written outcome");
    };
    verify_record(&path).unwrap();
}

/// BD-182 (B3D-LEAD-09): inserting `GATE-REG-LEGAL-01` (not in commit-1 seed set) returns
/// `Inserted`, rewrites `registries/gates.toml` canonically, and refuses a duplicate with 240.
#[test]
fn register_legal01_run_slot() {
    let rows = committed();
    let legal = find(&rows, "GATE-REG-LEGAL-01").clone();
    let reg01 = find(&rows, "GATE-REG-01").clone();

    let fx = Fx::new("legal01-slot", std::slice::from_ref(&reg01));
    let row_text = String::from_utf8(to_toml(std::slice::from_ref(&legal))).unwrap();
    let row_path = fx.root.join("legal01_row.toml");
    fs::write(&row_path, row_text.as_bytes()).unwrap();

    let outcome = register_file(&fx.root, "GATE-REG-LEGAL-01", &row_path).unwrap();
    assert_eq!(outcome, RegisterOutcome::Inserted);
    let rewritten = fs::read(fx.root.join(GATES_TOML)).unwrap();
    assert_eq!(rewritten, to_toml(&[reg01, legal]));

    let dup = refusal(register_file(&fx.root, "GATE-REG-LEGAL-01", &row_path));
    assert_eq!(dup.code, 240);
    assert!(dup.message.contains("duplicate row"), "{dup}");
    assert_eq!(fs::read(fx.root.join(GATES_TOML)).unwrap(), rewritten);
}

/// BD-320 (`GATE-PARITY-01`, `B3D-WP-00F-a`, `B3D-WP-09-23`): registering the M1 slot
/// `cli+help+robot-docs@M1` onto BD-007's seeded `GATE-PARITY-01` row (`runs = []`) returns
/// `RunsAppended`, rewrites `registries/gates.toml` canonically without recording, and refuses
/// duplicates, an `argv` key, a mismatched id, or a changed `threshold` with `FFOREST-REF-240`.
#[test]
fn parity_register_run_slot() {
    let rows = committed();
    let mut seeded = find(&rows, "GATE-PARITY-01").clone();
    seeded.runs.clear();
    assert_eq!(seeded.claim, ClaimType::Discipline);
    assert_eq!(seeded.owner, "29.12");

    let mut slotted = seeded.clone();
    slotted
        .runs
        .push(GateRun::new(Milestone::M1, "cli+help+robot-docs@M1"));

    let fx = Fx::new("parity01-slot", std::slice::from_ref(&seeded));
    let row_text = String::from_utf8(to_toml(std::slice::from_ref(&slotted))).unwrap();
    let row_path = fx.root.join("parity01_slot.toml");
    fs::write(&row_path, row_text.as_bytes()).unwrap();

    let outcome = register_file(&fx.root, "GATE-PARITY-01", &row_path).unwrap();
    assert_eq!(
        outcome,
        RegisterOutcome::RunsAppended(vec![GateRun::new(
            Milestone::M1,
            "cli+help+robot-docs@M1"
        )])
    );
    let rewritten = fs::read(fx.root.join(GATES_TOML)).unwrap();
    assert_eq!(rewritten, to_toml(std::slice::from_ref(&slotted)));
    assert!(!fx.root.join(EXPORT_DIR).join("GATE-PARITY-01").exists());

    // Duplicate registration refuses 240.
    let dup = refusal(register_file(&fx.root, "GATE-PARITY-01", &row_path));
    assert_eq!(dup.code, 240);

    // Row with an `argv` key refuses 240.
    let argv_path = fx.root.join("parity01_argv.toml");
    fs::write(&argv_path, format!("{row_text}argv = [\"xtask\"]\n")).unwrap();
    assert_eq!(refusal(register_file(&fx.root, "GATE-PARITY-01", &argv_path)).code, 240);

    // Row with wrong id refuses 240.
    let wrong_id = fx.root.join("parity01_wrong_id.toml");
    fs::write(&wrong_id, row_text.replace("GATE-PARITY-01", "GATE-ENV-01")).unwrap();
    assert_eq!(refusal(register_file(&fx.root, "GATE-PARITY-01", &wrong_id)).code, 240);

    // Row with changed threshold refuses 240.
    let mut bad_thresh = slotted.clone();
    bad_thresh.threshold.push_str(" mutated");
    let bad_path = fx.root.join("parity01_bad_thresh.toml");
    fs::write(&bad_path, to_toml(std::slice::from_ref(&bad_thresh))).unwrap();
    assert_eq!(refusal(register_file(&fx.root, "GATE-PARITY-01", &bad_path)).code, 240);
}

/// BD-320 (`GATE-PARITY-01`): recording on a clean fixture checkout yields every §36.1 field,
/// `cargo_lock_sha256` equal to SHA-256 of `Cargo.lock`, milestone M1, scope
/// `cli+help+robot-docs@M1`, bead `BD-320`, verifiable GateRecordId, and refuses dirty trees 240.
#[test]
fn parity_record_fields() {
    let rows = committed();
    let mut def = find(&rows, "GATE-PARITY-01").clone();
    def.runs = vec![GateRun::new(Milestone::M1, "cli+help+robot-docs@M1")];

    let fx = Fx::new("parity01-record", std::slice::from_ref(&def));
    let doc = String::from_utf8(encode_measure_doc(&MeasureDoc {
        inputs: vec!["Cargo.lock".to_owned()],
        thresholds: vec![("cli_tree_equals_registry".to_owned(), "exact".to_owned())],
        results: vec![("surface_parity_M1".to_owned(), "90 checks".to_owned(), true)],
        controls: Vec::new(),
        n: 90,
        n_eff: None,
        synthetic: false,
        verdict: None,
        applicability_evidence: None,
        alpha_run: None,
        dispositions: Vec::new(),
    }))
    .unwrap();
    let mut req = fx.req("GATE-PARITY-01", check(&doc, ""));
    req.milestone = Some(Milestone::M1);
    req.scope = Some("cli+help+robot-docs@M1".to_owned());
    req.bead = "BD-320".to_owned();

    let out = record(&req).unwrap();
    let (raw, rec) = fx.export(&out);
    let expected_lock = sha256::digest(&fs::read(fx.root.join("Cargo.lock")).unwrap());
    assert_eq!(rec.gate, "GATE-PARITY-01");
    assert_eq!(rec.milestone, Milestone::M1);
    assert_eq!(rec.scope, "cli+help+robot-docs@M1");
    assert_eq!(rec.bead, "BD-320");
    assert_eq!(rec.cargo_lock_sha256, expected_lock);
    assert_eq!(rec.verdict, Verdict::Pass);
    assert_eq!(rec.command, req.argv);
    assert_eq!(raw, encode_record(&rec));

    let RecordOutcome::Written { id, path, .. } = out else {
        panic!("expected Written");
    };
    assert_eq!(record_id(&raw), id);
    verify_record(&path).unwrap();

    // Dirty tree refuses 240 with no new export.
    fs::write(fx.root.join("dirty.tmp"), b"uncommitted").unwrap();
    assert_eq!(refusal(record(&req)).code, 240);
}

/// BD-321 (`GATE-ENV-01`, `B3D-WP-00F-a`, `B3D-WP-09-23`): registering the M1 slot
/// `envelope+stdout+fix_cmd@M1` onto BD-007's seeded `GATE-ENV-01` row (`runs = []`) returns
/// `RunsAppended`, rewrites `registries/gates.toml` canonically without recording, and refuses
/// duplicates, an `argv` key, or a changed `claim` with `FFOREST-REF-240`.
#[test]
fn env_register_run_slot() {
    let rows = committed();
    let mut seeded = find(&rows, "GATE-ENV-01").clone();
    seeded.runs.clear();
    assert_eq!(seeded.claim, ClaimType::Discipline);
    assert_eq!(seeded.owner, "29.12");

    let mut slotted = seeded.clone();
    slotted
        .runs
        .push(GateRun::new(Milestone::M1, "envelope+stdout+fix_cmd@M1"));

    let fx = Fx::new("env01-slot", std::slice::from_ref(&seeded));
    let row_text = String::from_utf8(to_toml(std::slice::from_ref(&slotted))).unwrap();
    let row_path = fx.root.join("env01_slot.toml");
    fs::write(&row_path, row_text.as_bytes()).unwrap();

    let outcome = register_file(&fx.root, "GATE-ENV-01", &row_path).unwrap();
    assert_eq!(
        outcome,
        RegisterOutcome::RunsAppended(vec![GateRun::new(
            Milestone::M1,
            "envelope+stdout+fix_cmd@M1"
        )])
    );
    let rewritten = fs::read(fx.root.join(GATES_TOML)).unwrap();
    assert_eq!(rewritten, to_toml(std::slice::from_ref(&slotted)));
    assert!(!fx.root.join(EXPORT_DIR).join("GATE-ENV-01").exists());

    // Duplicate registration refuses 240.
    assert_eq!(refusal(register_file(&fx.root, "GATE-ENV-01", &row_path)).code, 240);

    // Row with `argv` refuses 240.
    let argv_path = fx.root.join("env01_argv.toml");
    fs::write(&argv_path, format!("{row_text}argv = [\"cargo\"]\n")).unwrap();
    assert_eq!(refusal(register_file(&fx.root, "GATE-ENV-01", &argv_path)).code, 240);

    // Row with changed `claim` refuses 240.
    let mut bad_claim = slotted.clone();
    bad_claim.claim = ClaimType::Parity;
    let bad_path = fx.root.join("env01_bad_claim.toml");
    fs::write(&bad_path, to_toml(std::slice::from_ref(&bad_claim))).unwrap();
    assert_eq!(refusal(register_file(&fx.root, "GATE-ENV-01", &bad_path)).code, 240);
}

/// BD-321 (`GATE-ENV-01`): recording on a clean fixture checkout yields every §36.1 field,
/// milestone M1, scope `envelope+stdout+fix_cmd@M1`, bead `BD-321`, `cargo_lock_sha256`,
/// verifiable GateRecordId, and refuses dirty trees 240.
#[test]
fn env_record_fields() {
    let rows = committed();
    let mut def = find(&rows, "GATE-ENV-01").clone();
    def.runs = vec![GateRun::new(Milestone::M1, "envelope+stdout+fix_cmd@M1")];

    let fx = Fx::new("env01-record", std::slice::from_ref(&def));
    let doc = String::from_utf8(encode_measure_doc(&MeasureDoc {
        inputs: vec!["Cargo.lock".to_owned()],
        thresholds: vec![
            ("fuzz_exit_1".to_owned(), "0".to_owned()),
            ("probe_intended_rate".to_owned(), ">=90%".to_owned()),
        ],
        results: vec![
            ("fuzz_100k".to_owned(), "0 exit 1".to_owned(), true),
            ("probes_50".to_owned(), "50/50 (100%)".to_owned(), true),
        ],
        controls: Vec::new(),
        n: 100_050,
        n_eff: None,
        synthetic: true,
        verdict: None,
        applicability_evidence: None,
        alpha_run: None,
        dispositions: Vec::new(),
    }))
    .unwrap();
    let mut req = fx.req("GATE-ENV-01", check(&doc, ""));
    req.milestone = Some(Milestone::M1);
    req.scope = Some("envelope+stdout+fix_cmd@M1".to_owned());
    req.bead = "BD-321".to_owned();

    let out = record(&req).unwrap();
    let (raw, rec) = fx.export(&out);
    let expected_lock = sha256::digest(&fs::read(fx.root.join("Cargo.lock")).unwrap());
    assert_eq!(rec.gate, "GATE-ENV-01");
    assert_eq!(rec.milestone, Milestone::M1);
    assert_eq!(rec.scope, "envelope+stdout+fix_cmd@M1");
    assert_eq!(rec.bead, "BD-321");
    assert_eq!(rec.cargo_lock_sha256, expected_lock);
    assert_eq!(rec.verdict, Verdict::Pass);
    assert_eq!(rec.command, req.argv);
    assert_eq!(raw, encode_record(&rec));

    let RecordOutcome::Written { id, path, .. } = out else {
        panic!("expected Written");
    };
    assert_eq!(record_id(&raw), id);
    verify_record(&path).unwrap();

    // Dirty tree refuses 240.
    fs::write(fx.root.join("dirty.tmp"), b"uncommitted").unwrap();
    assert_eq!(refusal(record(&req)).code, 240);
}
