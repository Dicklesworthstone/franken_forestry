//! `xtask::stack` tests (BD-010). Goldens and planted fixtures live in `crates/xtask/tests/fixtures/stack/`; they were
//! written by hand in canonical order, so a byte-for-byte round trip checks the encoder against an independent text.

use super::*;

const FIXTURE_TREE: &str = "0123456789abcdef0123456789abcdef01234567";
const SIM_COMMIT: &str = "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87";
const FA_COMMIT: &str = "b91345bc593669140b3b748cac98781b3ece8c92";
const GOLDENS: [&str; 13] = [
    "consume",
    "lift",
    "data",
    "worker",
    "oracle",
    "pattern",
    "ff_sim_00",
    "ff_fa_00",
    "ff_nix_00",
    "ff_ed25519_00",
    "git_rev",
    "bundle",
    "archive_licence",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("xtask sits two levels below the repository root (crates/xtask)")
        .to_path_buf()
}

fn fixture(rel: &str) -> PathBuf {
    root().join("crates/xtask/tests/fixtures/stack").join(rel)
}

fn text(path: &Path) -> String {
    String::from_utf8(fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .expect("UTF-8")
}

fn golden_text(name: &str) -> String {
    text(&fixture(&format!("{name}.toml")))
}

fn parse_lock(name: &str, t: &str) -> R<StackLock> {
    let doc = toml::parse(name, t.as_bytes()).unwrap_or_else(|v| panic!("{v}"));
    decode(&doc)
}

fn golden(name: &str) -> StackLock {
    parse_lock(name, &golden_text(name)).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn real() -> StackLock {
    parse_lock(LOCK, &text(&root().join(LOCK))).unwrap_or_else(|e| panic!("{e:?}"))
}

fn canonical(lock: &StackLock) -> String {
    String::from_utf8(toml::to_canonical(&encode(lock))).expect("UTF-8")
}

fn host() -> Host {
    Host {
        root: root(),
        tool_path: Vec::new(),
    }
}

fn tool_host() -> Host {
    Host {
        root: root(),
        tool_path: vec![fixture("planted/bin")],
    }
}

fn only_row(lock: &StackLock) -> &FoundationRow {
    assert_eq!(lock.foundations.len(), 1);
    &lock.foundations[0]
}

fn assert_round_trips(name: &str) -> StackLock {
    let lock = golden(name);
    assert_eq!(
        canonical(&lock),
        golden_text(name),
        "{name} re-encodes byte for byte"
    );
    lock
}

fn codes(findings: &[Finding]) -> Vec<Option<u16>> {
    findings.iter().map(|f| f.code).collect()
}

fn sha1(hex: &str) -> GitObjectId {
    match git_id(hex, "test", "id") {
        Ok(id @ GitObjectId::Sha1(_)) => id,
        other => panic!("{hex}: {other:?}"),
    }
}

fn some_digest(seed: &[u8]) -> Digest32 {
    Digest32(crate::blake3::hash_bytes(seed).0)
}

fn admit(row: &mut FoundationRow, artifact: &str) {
    row.admitted = Some(Admission {
        artifact: artifact.to_owned(),
        gate: some_digest(b"gate"),
        probes: vec![ClosureProbe {
            closure: row.closure.unwrap_or(ClosureId::Main),
            config: ProbeConfig::Production,
            features: some_digest(b"features"),
            build_s: 1,
            run_ms: 2,
            peak_rss_kib: 3,
            binary: some_digest(b"binary"),
        }],
    });
}

#[test]
fn real_lock_is_clean() {
    let (exit, findings, notes) = run_check(LOCK, text(&root().join(LOCK)).as_bytes(), &host());
    assert_eq!((exit, findings), (0, Vec::new()));
    assert!(
        notes.iter().all(|n| n.starts_with("unknown: ")),
        "{notes:?}"
    );
    assert_eq!(
        canonical(&real()),
        text(&root().join(LOCK)),
        "the real lock is in canonical form"
    );
}

#[test]
fn golden_consume_round_trips() {
    let lock = assert_round_trips("consume");
    let r = only_row(&lock);
    assert_eq!(
        (r.id.as_str(), r.posture, r.closure),
        ("FF-SQL-00", Posture::Consume, Some(ClosureId::Ingest))
    );
    assert_eq!(
        r.pin,
        Pin::CratesIo {
            exact: "=0.5.1".to_owned()
        }
    );
    assert_eq!(r.crates, ["fsqlite", "fsqlite-*"]);
}

#[test]
fn golden_lift_round_trips() {
    let r = only_row(&assert_round_trips("lift")).clone();
    assert_eq!(
        (r.id.as_str(), r.posture, r.closure),
        ("FF-SIM-00", Posture::Lift, Some(ClosureId::Ingest))
    );
    assert_eq!(r.crates, ["fs-*"]);
}

#[test]
fn golden_data_round_trips() {
    let r = only_row(&assert_round_trips("data")).clone();
    assert_eq!(
        (r.posture, r.closure),
        (Posture::Data, Some(ClosureId::Main))
    );
}

#[test]
fn golden_worker_round_trips() {
    let r = only_row(&assert_round_trips("worker")).clone();
    assert_eq!(
        (r.posture, r.closure, r.exit_condition.as_str()),
        (Posture::Worker, Some(ClosureId::WorkerFsim), "GATE-FSIM-01")
    );
}

#[test]
fn golden_oracle_round_trips() {
    let r = only_row(&assert_round_trips("oracle")).clone();
    assert_eq!(
        (r.posture, r.closure, r.exit_condition.as_str()),
        (Posture::Oracle, None, "none")
    );
}

#[test]
fn golden_pattern_round_trips() {
    let r = only_row(&assert_round_trips("pattern")).clone();
    assert_eq!(
        (r.id.as_str(), r.posture, r.exit_condition.as_str()),
        ("FF-FK-00", Posture::Pattern, "none")
    );
    assert_eq!(
        r.crates,
        ["franken-kernel", "franken-evidence", "franken-decision"]
    );
}

#[test]
fn ff_fa_00_binds_source_binary_exit_table() {
    let lock = assert_round_trips("ff_fa_00");
    let r = only_row(&lock);
    let Pin::Binary {
        pin,
        digest,
        exit_table,
    } = &r.pin
    else {
        panic!("{:?}", r.pin)
    };
    assert_eq!(
        (pin.commit, &pin.retrieval, digest, exit_table),
        (sha1(FA_COMMIT), &Retrieval::Unverified, &None, &None)
    );
    assert!(r.admitted.is_none());
    // Once built, the row binds both digests in their FMT-STACK-1 domains, and they survive the round trip.
    let mut built = lock.clone();
    let bin = fs::read(fixture("digest/fa_binary.bin")).expect("fixture binary");
    let table = fs::read(fixture("digest/fa_exit_table.toml")).expect("fixture exit table");
    built.foundations[0].pin = Pin::Binary {
        pin: pin.clone(),
        digest: Some(binary_digest(&bin)),
        exit_table: Some(exit_table_digest(&table)),
    };
    let again = parse_lock("built", &canonical(&built)).expect("decodes");
    assert_eq!(again, built);
}

#[test]
fn oracle_binds_version_and_digest() {
    let lock = golden("oracle");
    let Pin::Tool { ver, sum } = &only_row(&lock).pin else {
        panic!()
    };
    assert_eq!(ver, "1.0.0");
    let tool = fs::read(fixture("planted/bin/fixture-tool")).expect("fixture tool");
    assert_eq!(sum.map(|s| hexs(&s.0)), Some(sha256::hex(&tool)));
}

#[test]
fn git_rows_full_commit_and_tree() {
    let mut git_rows = 0;
    for name in GOLDENS {
        for r in &golden(name).foundations {
            for p in r.pin.git_pins() {
                git_rows += 1;
                for id in [p.commit, p.tree] {
                    let hex = git_hex(&id);
                    assert!(
                        matches!(
                            (hex.len(), id),
                            (40, GitObjectId::Sha1(_)) | (64, GitObjectId::Sha256(_))
                        ),
                        "{name}: {hex}"
                    );
                }
            }
        }
    }
    assert!(git_rows >= 9, "{git_rows}");
}

#[test]
fn ff_sim_00_unverified_candidate() {
    let lock = assert_round_trips("ff_sim_00");
    for r in &lock.foundations {
        let Pin::Export { revs } = &r.pin else {
            panic!("{:?}", r.pin)
        };
        assert_eq!(revs.len(), 1);
        let (name, pin) = &revs[0];
        assert_eq!(
            (name.as_str(), pin.commit, pin.tree),
            ("frankensim", sha1(SIM_COMMIT), sha1(FIXTURE_TREE))
        );
        assert_eq!(
            (&pin.retrieval, &r.admitted),
            (&Retrieval::Unverified, &None)
        );
    }
}

#[test]
fn ff_fa_00_unverified_candidate() {
    let lock = golden("ff_fa_00");
    let r = only_row(&lock);
    assert_eq!(r.pin.git_pins()[0].tree, sha1(FIXTURE_TREE));
    assert_eq!(
        (&r.pin.git_pins()[0].retrieval, &r.admitted),
        (&Retrieval::Unverified, &None)
    );
}

#[test]
fn unverified_with_admitted_refused() {
    let mut lock = golden("lift");
    admit(&mut lock.foundations[0], "fs-dd 0.1.0");
    let (findings, _) = check(&lock, &host());
    assert!(
        findings
            .iter()
            .any(|f| f.code == Some(518) && f.message.contains("Unverified never admits")),
        "{findings:?}"
    );
}

#[test]
fn no_fabricated_cas_evidence() {
    // No real row carries a CAS digest: crates.io pins, and FF-SIM-00's Export rev retrieved by RemoteRef (a Bundle
    // or Binary row would carry digests that only a real build or bundle may supply).
    for r in &real().foundations {
        assert!(r.admitted.is_none(), "{}", r.label());
        match &r.pin {
            Pin::CratesIo { .. } => {}
            Pin::Export { revs } => assert!(
                r.id == "FF-SIM-00"
                    && revs
                        .iter()
                        .all(|(_, p)| matches!(p.retrieval, Retrieval::RemoteRef { .. })),
                "{}",
                r.label()
            ),
            other => panic!("{}: {other:?}", r.label()),
        }
    }
    let zero = golden_text("oracle").replace(
        &hexs(&only_row(&golden("oracle")).pin_sum()),
        &"0".repeat(64),
    );
    let err = parse_lock("zero", &zero).expect_err("a zero-filled sum is refused");
    assert_eq!(err.code, 518);
    assert!(err.message.contains("never fabricate"), "{err:?}");
}

impl FoundationRow {
    fn pin_sum(&self) -> [u8; 32] {
        match &self.pin {
            Pin::Tool { sum: Some(s), .. } => s.0,
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn missing_consume_lock_line_refuses_518() {
    let planted = text(&fixture("planted/missing_lock_line.toml"));
    let at = Host {
        root: fixture("planted/root"),
        tool_path: Vec::new(),
    };
    let (exit, findings, _) = run_check("planted", planted.as_bytes(), &at);
    assert_eq!(exit, 8);
    assert_eq!(codes(&findings), [Some(518)], "{findings:?}");
    assert!(findings[0].to_string().starts_with(
        "FFOREST-REF-518 DependencyRowIncomplete: FF-SQL-00 (Consume, Ingest): lock line"
    ));
    // The same admitted row passes against a Cargo.lock that has the line.
    let lock = parse_lock("planted", &planted).expect("decodes");
    let dir = std::env::temp_dir().join(format!("bd010-lock-{}", std::process::id()));
    fs::create_dir_all(dir.join("ingest")).expect("temp dir");
    fs::write(
        dir.join("ingest/Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"fsqlite\"\nversion = \"0.5.1\"\n",
    )
    .expect("write");
    let (findings, _) = check(
        &lock,
        &Host {
            root: dir,
            tool_path: Vec::new(),
        },
    );
    assert_eq!(findings, Vec::new());
}

#[test]
fn metadata_only_admission_refuses_518() {
    let mut lock = golden("consume");
    admit(&mut lock.foundations[0], "fsqlite 0.5.1");
    lock.foundations[0]
        .admitted
        .as_mut()
        .expect("admitted")
        .probes
        .clear();
    let (findings, _) = check(&lock, &host());
    assert!(
        findings
            .iter()
            .any(|f| f.code == Some(518) && f.message.contains("metadata-only")),
        "{findings:?}"
    );
    assert!(
        canonical(&lock).contains("probes = []"),
        "zero probes still encode"
    );
}

#[test]
fn wrong_tool_digest_refuses_526() {
    let planted = text(&fixture("planted/wrong_tool_digest.toml"));
    let (exit, findings, _) = run_check("planted", planted.as_bytes(), &tool_host());
    assert_eq!(exit, 6);
    assert_eq!(codes(&findings), [Some(526)], "{findings:?}");
    assert!(
        findings[0]
            .to_string()
            .starts_with("FFOREST-REF-526 OracleToolUnpinned: FF-ORA-FIXTURE (Oracle, none):")
    );
    // The golden's sum is the fixture tool's sha256, so the same host passes it.
    let (exit, findings, notes) =
        run_check("oracle", golden_text("oracle").as_bytes(), &tool_host());
    assert_eq!((exit, findings), (0, Vec::new()));
    assert!(
        notes.iter().any(|n| n.contains("matches its row")),
        "{notes:?}"
    );
}

#[test]
fn tool_version_checked_when_sum_absent() {
    let mut lock = golden("oracle");
    lock.foundations[0].pin = Pin::Tool {
        ver: "1.0.0".to_owned(),
        sum: None,
    };
    assert_eq!(check(&lock, &tool_host()).0, Vec::new());
    lock.foundations[0].pin = Pin::Tool {
        ver: "9.9.9".to_owned(),
        sum: None,
    };
    let (findings, _) = check(&lock, &tool_host());
    assert_eq!(codes(&findings), [Some(526)], "{findings:?}");
}

#[test]
fn pin_group_mismatch_refused() {
    let mut lock = real();
    let sci = lock
        .foundations
        .iter()
        .position(|r| r.id == "FF-SCI-00" && r.closure == Some(ClosureId::Ingest))
        .expect("row");
    lock.foundations[sci].pin = Pin::CratesIo {
        exact: "=0.5.2".to_owned(),
    };
    let (findings, _) = check(&lock, &host());
    assert!(
        findings
            .iter()
            .any(|f| f.code == Some(518) && f.message.contains("pin group")),
        "{findings:?}"
    );
}

#[test]
fn duplicate_row_refused() {
    let mut lock = real();
    let copy = lock.foundations[0].clone();
    lock.foundations.push(copy);
    let (findings, _) = check(&lock, &host());
    assert!(
        findings
            .iter()
            .any(|f| f.code == Some(518) && f.message.contains("2 rows share")),
        "{findings:?}"
    );
}

#[test]
fn enum_spelling_golden() {
    let git_rev = golden_text("git_rev");
    assert!(git_rev.contains("[foundation.pin]\nkind = \"GitRev\"\n"));
    assert!(git_rev.contains("[foundation.pin.pin.retrieval]\nkind = \"RemoteRef\"\n"));
    assert!(
        golden_text("ff_sim_00").contains(
            "[[foundation.pin.revs]]\nname = \"frankensim\"\n[foundation.pin.revs.pin]\n"
        )
    );
    assert!(golden_text("consume").contains("posture = \"Consume\"\nclosure = \"Ingest\"\n"));
    assert!(
        !golden_text("oracle").contains("closure"),
        "an absent Option is an absent key"
    );
    assert!(!golden_text("ff_sim_00").contains("tag ="));
    let lock = golden("git_rev");
    let pin = &only_row(&lock).pin.git_pins()[0].clone();
    assert!(
        matches!(pin.commit, GitObjectId::Sha256(_)),
        "64 hex is SHA-256"
    );
    assert!(matches!(pin.tree, GitObjectId::Sha256(_)));
    assert!(
        matches!(
            golden("bundle").foundations[0].pin.git_pins()[0].commit,
            GitObjectId::Sha1(_)
        ),
        "40 hex is SHA-1"
    );
    assert!(matches!(
        golden("bundle").foundations[0].pin.git_pins()[0].retrieval,
        Retrieval::Bundle { .. }
    ));
}

#[test]
fn inline_table_refused_527() {
    let inline = golden_text("consume").replace(
        "[foundation.pin]\nkind = \"CratesIo\"\nexact = \"=0.5.1\"\n",
        "pin = { kind = \"CratesIo\", exact = \"=0.5.1\" }\n",
    );
    assert!(inline.contains("pin = {"));
    let (exit, findings, _) = run_check("inline", inline.as_bytes(), &host());
    assert_eq!(
        (exit, codes(&findings)),
        (8, vec![Some(527)]),
        "{findings:?}"
    );
}

#[test]
fn uppercase_git_id_refused() {
    let upper = golden_text("ff_fa_00").replace(FA_COMMIT, &FA_COMMIT.to_uppercase());
    let err = parse_lock("upper", &upper).expect_err("uppercase refused");
    assert!(
        err.code == 518 && err.message.contains("uppercase"),
        "{err:?}"
    );
}

#[test]
fn abbreviated_git_id_refused_529() {
    let short = golden_text("ff_fa_00").replace(FA_COMMIT, &FA_COMMIT[..12]);
    let err = parse_lock("short", &short).expect_err("abbreviated refused");
    assert!(
        err.code == 529 && err.message.contains("abbreviated"),
        "{err:?}"
    );
    let (exit, findings, _) = run_check("short", short.as_bytes(), &host());
    assert_eq!((exit, codes(&findings)), (8, vec![Some(529)]));
}

#[test]
fn candidate_binary_omits_digests() {
    let t = canonical(&golden("ff_fa_00"));
    assert!(!t.contains("digest") && !t.contains("exit_table"), "{t}");
}

#[test]
fn candidate_tool_omits_sum() {
    let mut lock = golden("oracle");
    lock.foundations[0].pin = Pin::Tool {
        ver: "1.0.0".to_owned(),
        sum: None,
    };
    assert!(!canonical(&lock).contains("sum"));
}

#[test]
fn admitted_binary_missing_digest_refuses_518() {
    let mut lock = golden("ff_fa_00");
    let r = &mut lock.foundations[0];
    let Pin::Binary { pin, .. } = r.pin.clone() else {
        panic!()
    };
    let verified = GitPin {
        retrieval: Retrieval::RemoteRef {
            remote: "origin".into(),
            refname: "refs/heads/main".into(),
        },
        ..pin
    };
    r.pin = Pin::Binary {
        pin: verified,
        digest: Some(some_digest(b"exe")),
        exit_table: None,
    };
    admit(r, "bound proof");
    let (findings, _) = check(&lock, &host());
    assert_eq!(codes(&findings), [Some(518)], "{findings:?}");
    assert!(findings[0].message.contains("digest and exit_table"));
}

#[test]
fn oracle_run_without_sum_refuses_526() {
    let mut lock = golden("oracle");
    let tool = require_tool(&lock.foundations[0], &tool_host())
        .expect("the pinned fixture tool is admitted to a run");
    assert!(tool.ends_with("fixture-tool"));
    lock.foundations[0].pin = Pin::Tool {
        ver: "1.0.0".to_owned(),
        sum: None,
    };
    let err = require_tool(&lock.foundations[0], &tool_host()).expect_err("no sum");
    assert_eq!(err.code, Some(526));
    let err = require_tool(&golden("oracle").foundations[0], &host()).expect_err("absent tool");
    assert!(
        err.code == Some(526) && err.message.contains("not on the tool path"),
        "{err:?}"
    );
}

#[test]
fn digest_domains_golden() {
    // References: `b3sum --no-names --derive-key FMT-STACK-1/binary` and `--derive-key FMT-STACK-1/exit-table`.
    let bin = fs::read(fixture("digest/fa_binary.bin")).expect("fixture binary");
    let table = fs::read(fixture("digest/fa_exit_table.toml")).expect("fixture exit table");
    assert_eq!(
        hexs(&binary_digest(&bin).0),
        "af685aaea209d36a7a2ba3142edd0cd704be9a23fdde9b2b9cac1cf145332115"
    );
    assert_eq!(
        hexs(&exit_table_digest(&table).0),
        "c3ad4bbf6d77d3a477ed9cbbb9c5db056ab5ddd5b99b7e9d94f83bf59e6d2823"
    );
}

#[test]
fn candidate_consume_without_lock_line_passes() {
    let at = Host {
        root: fixture("planted/root"),
        tool_path: Vec::new(),
    };
    assert_eq!(check(&real(), &at).0, Vec::new());
    assert_eq!(check(&golden("consume"), &at).0, Vec::new());
}

#[test]
fn absent_host_tool_reported_absent() {
    let (exit, findings, notes) = run_check("oracle", golden_text("oracle").as_bytes(), &host());
    assert_eq!((exit, findings), (0, Vec::new()));
    assert!(
        notes
            .iter()
            .any(|n| n.contains("absent from the host (not a refusal)")),
        "{notes:?}"
    );
}

#[test]
fn unknown_fields_listed() {
    let notes = unknowns(&real());
    for (id, posture, closure, _) in WITHHELD {
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with(&format!("unknown: {id} ({posture}, {closure}): withheld"))),
            "{id}"
        );
    }
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("unknown: FF-SCI-00 (Consume, Main): confined_to"))
    );
    assert!(notes.iter().any(|n| n.contains("licence_ruling null")));
    for id in [
        "FF-SIM-00",
        "FF-FA-00",
        "FF-ED25519-00",
        "FF-ORA-CURL",
        "FF-ORA-FVS",
    ] {
        assert!(WITHHELD.iter().any(|w| w.0 == id), "{id}");
    }
}

#[test]
fn row_set_matches_decision() {
    let keys = |lock: &StackLock| {
        lock.foundations
            .iter()
            .map(|r| (r.id.clone(), r.posture, r.closure))
            .collect::<Vec<_>>()
    };
    let k = |id: &str, p, c| (id.to_owned(), p, Some(c));
    use ClosureId::*;
    use Posture::*;
    assert_eq!(
        keys(&real()),
        [
            k("FF-AS-00", Consume, Main),
            k("FF-SCI-00", Consume, Main),
            k("FF-SCI-00", Consume, Ingest),
            k("FF-NX-00", Consume, Main),
            k("FF-FK-00", Pattern, Main),
            k("FF-SQL-00", Consume, Ingest),
            k("FF-SIM-00", Lift, Main),
            k("FF-SIM-00", Lift, Ingest),
            k("FF-NIX-00", Consume, Main),
            k("FF-MCP-00", Consume, Mcp),
        ]
    );
    assert_eq!(
        keys(&golden("ff_sim_00")),
        [
            k("FF-SIM-00", Lift, Main),
            k("FF-SIM-00", Lift, Ingest),
            k("FF-SIM-00", Data, Main),
            k("FF-SIM-00", Worker, WorkerFsim)
        ]
    );
    let sim_withheld: Vec<(&str, &str)> = WITHHELD
        .iter()
        .filter(|w| w.0 == "FF-SIM-00")
        .map(|w| (w.1, w.2))
        .collect();
    assert_eq!(sim_withheld, [("Data", "Main"), ("Worker", "WorkerFsim")]);
}

#[test]
fn exit_condition_by_closure() {
    for name in GOLDENS {
        for r in golden(name)
            .foundations
            .iter()
            .chain(real().foundations.iter())
        {
            assert_eq!(
                r.exit_condition,
                expected_exit_condition(r.posture, r.closure),
                "{name}: {}",
                r.label()
            );
        }
    }
    let mut lock = real();
    lock.foundations[0].exit_condition = "GATE-FSIM-01".to_owned();
    assert!(
        check(&lock, &host())
            .0
            .iter()
            .any(|f| f.message.contains("exit_condition"))
    );
}

#[test]
fn licence_ruling_null() {
    for r in &real().foundations {
        assert_eq!(r.licence_ruling, None, "{}", r.label());
        // nix is the one row from outside the suite; its LICENSE has no rider.
        let header = if r.id == "FF-NIX-00" {
            "The MIT License (MIT)"
        } else {
            "MIT License (with OpenAI/Anthropic Rider)"
        };
        assert_eq!(r.licence_text_header, header, "{}", r.label());
    }
}

#[test]
fn crates_round_trip() {
    let lock = real();
    let sci = lock
        .foundations
        .iter()
        .find(|r| r.id == "FF-SCI-00")
        .expect("row");
    assert_eq!(sci.crates, ["fsci-*"]);
    let again = parse_lock("again", &canonical(&lock)).expect("decodes");
    assert_eq!(again, lock);
    let fk = lock
        .foundations
        .iter()
        .find(|r| r.id == "FF-FK-00")
        .expect("row");
    assert_eq!(fk.crates.len(), 3);
}

#[test]
fn ff_sql_00_confined_two_modules() {
    let lock = real();
    let sql = lock
        .foundations
        .iter()
        .find(|r| r.id == "FF-SQL-00")
        .expect("row");
    assert_eq!(
        sql.confined_to,
        ["fforest-geo::gpkg", "fforest-ingest::sources"]
    );
    assert_eq!(
        only_row(&golden("consume")),
        sql,
        "the consume golden is the real FF-SQL-00 row"
    );
}

#[test]
fn golden_ff_nix_00_round_trips() {
    let lock = assert_round_trips("ff_nix_00");
    let r = only_row(&lock);
    assert!(matches!(&r.pin, Pin::CratesIo { exact } if exact.contains("fixture")));
    assert_eq!(
        (r.crates.as_slice(), r.features.as_slice()),
        (
            &["nix".to_owned()][..],
            &["user".to_owned(), "socket".to_owned()][..]
        )
    );
    assert_eq!(r.confined_to, ["fforest-gym::peer"]);
}

#[test]
fn golden_ff_ed25519_00_round_trips() {
    let lock = assert_round_trips("ff_ed25519_00");
    let r = only_row(&lock);
    assert!(matches!(&r.pin, Pin::CratesIo { exact } if exact.contains("fixture")));
    assert_eq!(r.confined_to.len(), 4);
    assert!(r.confined_to.starts_with(&[
        "fforest-gym::arena".to_owned(),
        "fforest-ledger::witness".to_owned(),
        "fforest-ledger::humanact".to_owned()
    ]));
}

#[test]
fn ff_nix_00_absent_until_owner_pin() {
    // FF-SIM-00's Lift rows are in (the owner's pin is on FrankenSim's `main`, approved 2026-12-01), and so is
    // FF-NIX-00 (approved 2027-01-02); these still wait.
    for r in &real().foundations {
        assert!(
            !["FF-ED25519-00", "FF-FA-00"].contains(&r.id.as_str()),
            "{}",
            r.label()
        );
    }
}

#[test]
fn ff_nix_00_is_what_the_owner_approved() {
    let lock = real();
    let nix: Vec<_> = lock
        .foundations
        .iter()
        .filter(|r| r.id == "FF-NIX-00")
        .collect();
    assert_eq!(nix.len(), 1);
    assert_eq!(nix[0].crates, ["nix"]);
    assert_eq!(nix[0].features, ["fs", "socket", "user"]);
    assert_eq!(
        nix[0].confined_to,
        ["fforest-gym::peer", "fforest-ledger::ledger::apfs"]
    );
    assert!(matches!(&nix[0].pin, Pin::CratesIo { exact } if exact == "=0.31.4"));
}

#[test]
fn archive_licence_schema_round_trips() {
    let lock = assert_round_trips("archive_licence");
    assert_eq!(lock.archive_licences.len(), 2);
    assert_eq!(lock.archive_licences[0].disposition, Disposition::Held);
    assert!(
        matches!(&lock.archive_licences[1].disposition, Disposition::Archive { member_path, .. } if member_path == "LICENSE")
    );
}

#[test]
fn archive_disposition_requires_member_fields() {
    let t = golden_text("archive_licence");
    let without = t.replacen("member_path = \"LICENSE\"\n", "", 1);
    assert!(
        parse_lock("a", &without)
            .expect_err("archive needs member_path")
            .message
            .contains("requires member_path")
    );
    let held_with = t.replacen(
        "disposition = \"held\"\n",
        "disposition = \"held\"\nmember_path = \"LICENSE\"\n",
        1,
    );
    assert!(
        parse_lock("b", &held_with)
            .expect_err("held takes no member")
            .message
            .contains("held archive")
    );
    let other = t.replacen("disposition = \"held\"", "disposition = \"kept\"", 1);
    assert!(parse_lock("c", &other).is_err());
}

#[test]
fn prop_round_trip_and_digit_flip() {
    // decode → encode → decode is the identity for every golden, and flipping one hex digit of any 40/64-hex value
    // changes the decoded value or refuses it (no silent normalisation).
    let mut flips = 0;
    for name in GOLDENS {
        let t = golden_text(name);
        let lock = golden(name);
        assert_eq!(
            parse_lock(name, &canonical(&lock)).expect("re-decodes"),
            lock,
            "{name}"
        );
        for (start, len) in hex_values(&t) {
            for pos in [start, start + len / 2, start + len - 1] {
                let mut bytes = t.clone().into_bytes();
                bytes[pos] = if bytes[pos] == b'a' { b'b' } else { b'a' };
                let flipped = String::from_utf8(bytes).expect("ASCII flip");
                match parse_lock(name, &flipped) {
                    Ok(other) => {
                        assert_ne!(other, lock, "{name}: flip at {pos} was normalised away")
                    }
                    Err(e) => assert_eq!(e.code, 518, "{name}: {e:?}"),
                }
                flips += 1;
            }
        }
    }
    assert!(flips > 60, "{flips}");
}

/// The (offset, length) of every quoted 40- or 64-hex value in a TOML text.
fn hex_values(t: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'"' {
            let start = i + 1;
            let mut j = start;
            while j < b.len() && b[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j < b.len() && b[j] == b'"' && (j - start == 40 || j - start == 64) {
                out.push((start, j - start));
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}
