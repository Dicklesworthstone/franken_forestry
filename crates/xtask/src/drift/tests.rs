//! FMT-DRIFT-1 decoding; the record/probe verification itself is tested in `verbs::tests` (drift_output_*).

use super::*;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/verbs")
            .join(name),
    )
    .expect(name)
}

#[test]
fn record_and_probe_round_trip_to_their_bytes() {
    let (r, p) = (fixture("drift_record.json"), fixture("drift_probe.json"));
    let rec = decode_record(&r).expect("record");
    assert_eq!(p8::encode(&record_json(&rec)).expect("p8"), r);
    assert_eq!(
        p8::encode(&probe_json(&decode_probe(&p).expect("probe"))).expect("p8"),
        p
    );
    assert_eq!(
        (rec.quarter, rec.moves.len(), rec.moves[0].kind),
        (1, 3, MoveKind::NewTag)
    );
}

#[test]
fn repin_decision_round_trips() {
    let mut rec = decode_record(&fixture("drift_record.json")).expect("record");
    rec.moves[0].decision = DriftDecision::RePin {
        rows: vec!["FF-ASUP-00".into()],
        gates: vec!["ab".repeat(32)],
        reason: "admitted".into(),
    };
    let bytes = p8::encode(&record_json(&rec)).expect("p8");
    assert_eq!(decode_record(&bytes).expect("decodes"), rec);
}

#[test]
fn malformed_records_refused() {
    let r = String::from_utf8(fixture("drift_record.json")).expect("utf-8");
    let cases = [
        (
            r.replacen("\"NewTag\"", "\"Moved\"", 1),
            "record move 1 `kind` \"Moved\" is not a MoveKind",
        ),
        (
            r.replacen("\"quarter\":1", "\"quarter\":1,\"zone\":2", 1),
            "record has keys [at, moves, probe, quarter, zone]",
        ),
        (
            r.replacen("\"probe\":\"9d", "\"probe\":\"9D", 1),
            "record `probe` \"9D",
        ),
        (
            r.replacen("{\"NoOp\":", "{\"Hold\":", 1),
            "record move 1 `decision` is not {\"NoOp\":…} or {\"RePin\":…}",
        ),
        (
            r.replacen("{\"anchor\"", " {\"anchor\"", 1),
            "FFOREST-REF-218 DigestMismatch: P-8 byte",
        ),
    ];
    for (text, needle) in cases {
        let e = decode_record(text.as_bytes()).expect_err(needle);
        assert!(e.contains(needle), "{e} / {needle}");
    }
}

#[test]
fn at_and_quarter_checked() {
    let p = decode_probe(&fixture("drift_probe.json")).expect("probe");
    let mut rec = decode_record(&fixture("drift_record.json")).expect("record");
    rec.at = "2026-11-30 00:00:00".into();
    rec.quarter = 0;
    let f = verify(&rec, &p);
    assert!(
        f.iter()
            .any(|m| m.contains("not RFC 3339 UTC to the second")),
        "{f:?}"
    );
    assert!(f.iter().any(|m| m.contains("`quarter` is 0")), "{f:?}");
}

// ------------------------------------------------------------------------------------------------ BD-019 probe

mod probe_tests {
    use super::super::probe::*;
    use super::super::{
        DriftDecision, MoveKey, MoveKind, Probe, decode_record, hex, probe_digest, probe_json,
        record_json, verify,
    };
    use crate::gates::{
        self, ClaimType, GateDef, GateRun, Milestone, RecordOutcome, RecordRequest, Verdict,
    };
    use crate::p8::{self, Value};
    use crate::pins::Git;
    use crate::stack::{
        self, ClosureId, FoundationRow, GitPin, Pin, Posture, Retrieval, StackLock,
    };
    use crate::{lifts, sha256, toml};
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::sync::atomic::{AtomicU32, Ordering};

    static N: AtomicU32 = AtomicU32::new(0);
    /// Every fixture commit's author and committer date: day 0 of a fixture forest.
    const DAY0: &str = "2026-01-15T10:00:00Z";
    const DAY0_UNIX: i64 = 1_768_471_200;
    const HOST: &str = "fixture-host";
    const AT: &str = "2026-02-01T00:00:00Z";
    const OK_DOC: &str = r#"{"controls":[],"inputs":["Cargo.lock"],"n":1,"n_eff":null,"results":[["fixture","1",true]],"synthetic":false,"thresholds":[["fixture","1"]]}"#;

    /// A fresh directory under the system temp dir (left in place; tests never delete).
    fn temp(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let n = N.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("ffdrift-{tag}-{}-{nanos}-{n}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_DATE", DAY0)
            .env("GIT_COMMITTER_DATE", DAY0)
            .args([
                "-c",
                "user.name=fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "tag.gpgsign=false",
                "-c",
                "init.defaultBranch=main",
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

    fn put(root: &Path, rel: &str, bytes: impl AsRef<[u8]>) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }

    fn cargo_lock(ver: &str) -> String {
        format!(
            "version = 4\n\n[[package]]\nname = \"asupersync\"\nversion = \"{ver}\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n"
        )
    }

    /// A sibling repository (the row's declared remote stand-in).
    struct Sib {
        dir: PathBuf,
    }

    impl Sib {
        fn new(tag: &str) -> Sib {
            let s = Sib { dir: temp(tag) };
            git(&s.dir, &["init", "-q"]);
            s.put("README", "sibling\n");
            s.put(TOOLCHAIN, "[toolchain]\nchannel = \"nightly-2026-08-31\"\n");
            s.put("LICENSE", "MIT License\n");
            s.put("Cargo.lock", cargo_lock("0.7.0"));
            s.commit("init");
            s
        }
        fn put(&self, rel: &str, text: impl AsRef<[u8]>) {
            put(&self.dir, rel, text);
        }
        fn commit(&self, msg: &str) -> String {
            git(&self.dir, &["add", "-A"]);
            git(&self.dir, &["commit", "-q", "--allow-empty", "-m", msg]);
            git(&self.dir, &["rev-parse", "HEAD"])
        }
        fn tag(&self, name: &str, rev: &str) {
            git(&self.dir, &["tag", "-f", name, rev]);
        }
        fn blob(&self, rev: &str, path: &str) -> String {
            git(&self.dir, &["rev-parse", &format!("{rev}:{path}")])
        }
    }

    fn row(
        id: &str,
        repo: &str,
        closure: ClosureId,
        sib: &Sib,
        rev: &str,
        tag: Option<&str>,
    ) -> FoundationRow {
        FoundationRow {
            id: id.into(),
            repo: repo.into(),
            posture: Posture::Lift,
            closure: Some(closure),
            pin: Pin::GitRev {
                pin: GitPin {
                    commit: lifts::full_id(rev).unwrap(),
                    tree: lifts::full_id(&git(
                        &sib.dir,
                        &["rev-parse", &format!("{rev}^{{tree}}")],
                    ))
                    .unwrap(),
                    tag: tag.map(Into::into),
                    retrieval: Retrieval::Unverified,
                },
                fallback: "analogue with its own known answers".into(),
            },
            crates: vec![],
            features: vec![],
            confined_to: vec![],
            licence_text_header: "MIT License".into(),
            licence_ruling: None,
            admitted: None,
            exit_condition: stack::expected_exit_condition(Posture::Lift, Some(closure)).into(),
        }
    }

    /// A forestry checkout: lock, hosts.toml, rust-toolchain.toml, one commit at DAY0.
    struct Forest {
        root: PathBuf,
        origins: BTreeMap<String, PathBuf>,
    }

    impl Forest {
        fn new(rows: &[FoundationRow], origins: &[(&str, &Sib)]) -> Forest {
            let f = Forest {
                root: temp("forest"),
                origins: origins
                    .iter()
                    .map(|(r, s)| ((*r).to_owned(), s.dir.clone()))
                    .collect(),
            };
            git(&f.root, &["init", "-q"]);
            put(
                &f.root,
                stack::LOCK,
                toml::to_canonical(&stack::encode(&StackLock {
                    foundations: rows.to_vec(),
                    archive_licences: vec![],
                })),
            );
            let host = |id: &str| {
                format!(
                    "[[host]]\nid = \"{id}\"\nkind = \"build\"\nos = \"{}\"\narch = \"{}\"\n",
                    std::env::consts::OS,
                    std::env::consts::ARCH
                )
            };
            put(&f.root, gates::HOSTS_TOML, host(HOST) + &host("other-host"));
            put(
                &f.root,
                TOOLCHAIN,
                "[toolchain]\nchannel = \"nightly-2026-08-31\"\n",
            );
            put(&f.root, "Cargo.lock", "# fixture lockfile\nversion = 4\n");
            f.commit();
            f
        }
        fn commit(&self) {
            git(&self.root, &["add", "-A"]);
            git(
                &self.root,
                &["commit", "-q", "--allow-empty", "-m", "fixture"],
            );
        }
        fn opts(&self) -> Options {
            Options {
                root: self.root.clone(),
                host: HOST.into(),
                since: None,
                at: AT.into(),
                origins: self.origins.clone(),
                git: Git::default(),
            }
        }
        fn opts_at(&self, at: &str) -> Options {
            Options {
                at: at.into(),
                ..self.opts()
            }
        }
        fn observe(&self) -> Observed {
            observe(&self.opts()).unwrap()
        }
    }

    /// Probe and record at `at`.
    fn rec(f: &Forest, at: &str, dry_run: bool) -> Result<Recorded, Fail> {
        let o = f.opts_at(at);
        record(&o, &observe(&o)?, dry_run)
    }

    /// FF-SIM-00 pinned at `v1.0.0` (commit A) of a fresh sibling; returns (sibling, A).
    fn sim() -> (Sib, String) {
        let s = Sib::new("sim");
        let a = git(&s.dir, &["rev-parse", "HEAD"]);
        s.tag("v1.0.0", &a);
        (s, a)
    }

    fn sim_forest(s: &Sib, a: &str) -> Forest {
        Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                s,
                a,
                Some("v1.0.0"),
            )],
            &[("FF-SIM-00", s)],
        )
    }

    fn moves(o: &Observed) -> Vec<(String, String, String)> {
        o.probe
            .moves
            .iter()
            .map(|k| (k.kind.clone(), k.from.clone(), k.to.clone()))
            .collect()
    }

    const MIRROR: &str = "target/xtask/origins/frankensim.git";

    #[test]
    fn release_tags_parse() {
        assert_eq!(release("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(release("10.0.1"), Some((10, 0, 1)));
        for t in [
            "v1.2",
            "v1.2.3-rc1",
            "nightly",
            "v1.2.3.4",
            "release-1.2.3",
            "v1..3",
        ] {
            assert_eq!(release(t), None, "{t}");
        }
    }

    #[test]
    fn new_tag_emits_newtag() {
        let (s, a) = sim();
        s.put("README", "two\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let o = sim_forest(&s, &a).observe();
        assert_eq!(moves(&o), vec![("NewTag".into(), a, b.clone())]);
        assert_eq!(
            o.probe.moves[0].anchor,
            format!("{MIRROR} refs/tags/v1.1.0")
        );
        assert_eq!(o.rows[0].candidate.as_deref(), Some(b.as_str()));
    }

    #[test]
    fn moved_tag_emits_retargetedtag_with_full_ids() {
        let (s, a) = sim();
        s.put("README", "moved\n");
        let b = s.commit("b");
        s.tag("v1.0.0", &b);
        let o = sim_forest(&s, &a).observe();
        assert_eq!(
            moves(&o),
            vec![("RetargetedTag".into(), a.clone(), b.clone())]
        );
        assert_eq!((a.len(), b.len()), (40, 40));
        assert_eq!(
            o.probe.moves[0].anchor,
            format!("{MIRROR} refs/tags/v1.0.0")
        );
    }

    #[test]
    fn retargeted_tag_from_prior_record() {
        let (s, a) = sim();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        rec(&f, AT, false).unwrap(); // quarter 1 records NewTag v1.1.0 -> b
        s.put("README", "c\n");
        let c = s.commit("c");
        s.tag("v1.1.0", &c);
        // Same quarter: a record of the current quarter is not history; only the pin-relative NewTag shows.
        assert_eq!(
            moves(&f.observe()),
            vec![("NewTag".into(), a.clone(), c.clone())]
        );
        // Quarter 2: the quarter-1 record is history, and the tag it anchors moved.
        let q2 = f.opts_at("2026-04-20T00:00:00Z");
        let o = observe(&q2).unwrap();
        let mv = moves(&o);
        assert!(
            mv.contains(&("RetargetedTag".into(), b, c.clone())),
            "{mv:?}"
        );
        assert!(mv.contains(&("NewTag".into(), a, c)), "{mv:?}");
        assert!(
            o.history
                .as_deref()
                .is_some_and(|h| h.starts_with("docs/delivery/drift/1/"))
        );
        // Writing the quarter-2 record leaves a re-run's digest unchanged, so the re-run returns it.
        record(&q2, &o, false).unwrap();
        let again = observe(&q2).unwrap();
        assert_eq!(again.digest, o.digest);
        assert_eq!(record(&q2, &again, false).unwrap().stored, Stored::Existing);
    }

    #[test]
    fn toolchain_change_emitted() {
        let (s, a) = sim();
        s.put(TOOLCHAIN, "[toolchain]\nchannel = \"nightly-2026-11-30\"\n");
        let b = s.commit("toolchain");
        s.tag("v1.1.0", &b);
        let o = sim_forest(&s, &a).observe();
        let k = o
            .probe
            .moves
            .iter()
            .find(|k| k.kind == "ToolchainChanged")
            .expect("toolchain move");
        assert_eq!(
            (k.from.as_str(), k.to.as_str()),
            ("nightly-2026-08-31", "nightly-2026-11-30")
        );
        assert_eq!(k.anchor, format!("{MIRROR} {b}:{TOOLCHAIN}"));
    }

    #[test]
    fn licence_change_emitted() {
        let (s, a) = sim();
        s.put("LICENSE", "Apache-2.0\n");
        let b = s.commit("licence");
        s.tag("v1.1.0", &b);
        let o = sim_forest(&s, &a).observe();
        let k = o
            .probe
            .moves
            .iter()
            .find(|k| k.kind == "LicenceChanged")
            .expect("licence move");
        assert_eq!(k.from, hex(&sha256::digest(b"MIT License\n")));
        assert_eq!(k.to, hex(&sha256::digest(b"Apache-2.0\n")));
    }

    #[test]
    fn runtime_id_change_emitted() {
        let (s, a) = sim();
        s.put("Cargo.lock", cargo_lock("0.7.1"));
        let b = s.commit("runtime");
        s.tag("v1.1.0", &b);
        let o = sim_forest(&s, &a).observe();
        let k = o
            .probe
            .moves
            .iter()
            .find(|k| k.kind == "RuntimeIdChanged")
            .expect("runtime move");
        let src = "registry+https://github.com/rust-lang/crates.io-index";
        assert_eq!(k.from, format!("asupersync@0.7.0 {src}"));
        assert_eq!(k.to, format!("asupersync@0.7.1 {src}"));
        assert_eq!(runtime_ids(b"version = 4\n").unwrap(), "none");
    }

    #[test]
    fn unreachable_pin_emits_pinunreachable() {
        // P-10 never reachable: Unverified with no --origin.
        let (s, a) = sim();
        let f = Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                &s,
                &a,
                Some("v1.0.0"),
            )],
            &[],
        );
        let o = f.observe();
        assert_eq!(
            moves(&o),
            vec![("PinUnreachable".into(), a.clone(), "none".into())]
        );
        assert!(
            o.probe.moves[0].anchor.contains("P-10 Unverified"),
            "{}",
            o.probe.moves[0].anchor
        );
        // No longer reachable: the pinned commit was on a branch the source deleted.
        git(&s.dir, &["checkout", "-q", "-b", "side"]);
        s.put("README", "side\n");
        let x = s.commit("side");
        git(&s.dir, &["checkout", "-q", "main"]);
        git(&s.dir, &["branch", "-q", "-D", "side"]);
        let f = Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                &s,
                &x,
                None,
            )],
            &[("FF-SIM-00", &s)],
        );
        let o = f.observe();
        let k = o
            .probe
            .moves
            .iter()
            .find(|k| k.kind == "PinUnreachable")
            .expect("unreachable");
        assert_eq!((k.from.as_str(), k.to.as_str()), (x.as_str(), a.as_str()));
    }

    #[test]
    fn worker_edge_change_emitted() {
        let (s, _) = sim();
        s.put(
            "crates/w/Cargo.toml",
            "[package]\nname = \"w\"\n\n[dependencies]\nserde = \"1\"\n",
        );
        let a2 = s.commit("w");
        s.tag("v1.0.0", &a2);
        s.put(
            "crates/w/Cargo.toml",
            "[package]\nname = \"w\"\n\n[dependencies]\nserde = \"1\"\nfs-core = { path = \"../fs-core\", version = \"0.1\" }\n",
        );
        let b = s.commit("edge");
        s.tag("v1.1.0", &b);
        let f = Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::WorkerFsim,
                &s,
                &a2,
                Some("v1.0.0"),
            )],
            &[("FF-SIM-00", &s)],
        );
        let o = f.observe();
        let k = o
            .probe
            .moves
            .iter()
            .find(|k| k.kind == "WorkerEdgeChanged")
            .expect("edge move");
        assert_eq!(
            (k.from.as_str(), k.to.as_str()),
            ("absent", "crates/w/Cargo.toml: fs-core -> ../fs-core")
        );
        assert_eq!(
            path_deps(
                "[dependencies.fs-qty]\npath = \"../fs-qty\"\n[dev-dependencies]\nx = { version = \"1\", path = \"x\" }\n[features]\npath = \"no\"\n"
            ),
            vec![
                ("fs-qty".to_owned(), "../fs-qty".to_owned()),
                ("x".to_owned(), "x".to_owned())
            ]
        );
    }

    #[test]
    fn moves_sorted_by_row_kind_from_to_anchor() {
        let (s, a) = sim();
        s.put(TOOLCHAIN, "[toolchain]\nchannel = \"nightly-2026-11-30\"\n");
        s.put("LICENSE", "Apache-2.0\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let (t, ta) = sim();
        let f = Forest::new(
            &[
                row(
                    "FF-SIM-00",
                    "frankensim",
                    ClosureId::Main,
                    &s,
                    &a,
                    Some("v1.0.0"),
                ),
                row(
                    "FF-FA-00",
                    "franken_fa",
                    ClosureId::ExternalFa,
                    &t,
                    &ta,
                    Some("v1.0.0"),
                ),
            ],
            &[("FF-SIM-00", &s)],
        );
        let o = f.observe();
        let keys = &o.probe.moves;
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "{keys:?}");
        let order: Vec<(&str, &str)> = keys
            .iter()
            .map(|k| (k.row.as_str(), k.kind.as_str()))
            .collect();
        // Rows in byte order; kinds in §30.6 enum order (byte order would put LicenceChanged first).
        assert_eq!(
            order,
            vec![
                ("FF-FA-00", "PinUnreachable"),
                ("FF-SIM-00", "NewTag"),
                ("FF-SIM-00", "ToolchainChanged"),
                ("FF-SIM-00", "LicenceChanged"),
            ]
        );
    }

    #[test]
    fn probe_digest_rederives_at_same_revisions() {
        let (s, a) = sim();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        let (x, y) = (f.observe(), f.observe());
        assert_eq!((&x.probe, x.digest), (&y.probe, y.digest));
        assert_eq!(x.digest, probe_digest(&x.probe));
        // Another checkout of the same lock on the same host: same observations, same digest.
        let g = sim_forest(&s, &a);
        assert_eq!(g.observe().digest, x.digest);
    }

    #[test]
    fn probe_digest_changes_with_host_or_pin() {
        let (s, a) = sim();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        let base = f.observe().digest;
        let mut other = f.opts();
        other.host = "other-host".into();
        assert_ne!(observe(&other).unwrap().digest, base);
        let repinned = Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                &s,
                &b,
                Some("v1.1.0"),
            )],
            &[("FF-SIM-00", &s)],
        );
        let r = repinned.observe();
        assert!(r.probe.moves.is_empty(), "{:?}", r.probe.moves);
        assert_ne!(r.digest, base);
        let mut unknown = f.opts();
        unknown.host = "nope".into();
        assert_eq!(observe(&unknown).unwrap_err().exit(), 2);
    }

    #[test]
    fn probe_json_shape_golden() {
        let ones = "1".repeat(40);
        let p = Probe {
            host: HOST.into(),
            moves: vec![MoveKey {
                row: "FF-SIM-00".into(),
                kind: "NewTag".into(),
                from: ones.clone(),
                to: "2".repeat(40),
                anchor: format!("{MIRROR} refs/tags/v1.1.0"),
            }],
            scope: vec![("FF-SIM-00".into(), format!("GitRev {ones}"))],
            toolchain: "nightly-2026-08-31".into(),
        };
        let bytes = p8::encode(&probe_json(&p)).unwrap();
        let golden = format!(
            "{{\"host\":\"fixture-host\",\"moves\":[{{\"anchor\":\"{MIRROR} refs/tags/v1.1.0\",\"from\":\"{ones}\",\
             \"kind\":\"NewTag\",\"row\":\"FF-SIM-00\",\"to\":\"{}\"}}],\"scope\":[[\"FF-SIM-00\",\"GitRev {ones}\"]],\
             \"toolchain\":\"nightly-2026-08-31\"}}",
            "2".repeat(40)
        );
        assert_eq!(String::from_utf8(bytes).unwrap(), golden);
        // b3sum 1.8 --derive-key "FMT-DRIFT-1/probe" over the golden bytes (computed outside xtask).
        assert_eq!(
            hex(&probe_digest(&p)),
            "122e949a1fb84c7ffbc2ec96c007a86efbd4c903338e300fcce18a348f1d35ba"
        );
    }

    #[test]
    fn at_is_rfc3339_utc_seconds_z() {
        assert_eq!(utc_second(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_second(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc_second(1_800_000_000), "2027-01-15T08:00:00Z");
        assert_eq!(utc_second(1_784_000_000), "2026-07-14T03:33:20Z");
        let now = now_utc();
        assert_eq!(
            (now.len(), now.ends_with('Z'), &now[10..11]),
            (20, true, "T")
        );
        let (s, a) = sim();
        let f = sim_forest(&s, &a);
        let o = f.observe();
        let r = record(&f.opts(), &o, false).unwrap();
        assert_eq!(decode_record(&r.bytes).unwrap().at, AT);
        for bad in [
            "2026-02-01T00:00:00+00:00",
            "2026-02-01T00:00:00.5Z",
            "2026-02-01",
        ] {
            assert_eq!(observe(&f.opts_at(bad)).unwrap_err().exit(), 2, "{bad}");
        }
    }

    #[test]
    fn quarter_from_root_commit_date() {
        let (s, a) = sim();
        let f = sim_forest(&s, &a);
        assert_eq!(day_zero(&Git::default(), &f.root).unwrap(), DAY0_UNIX);
        let q = |at: &str| quarter(DAY0_UNIX, at);
        assert_eq!(q("2026-01-14T23:59:59Z"), None);
        assert_eq!(q("2026-01-15T00:00:00Z"), Some(1));
        assert_eq!(q("2026-04-14T23:59:59Z"), Some(1));
        assert_eq!(q("2026-04-15T00:00:00Z"), Some(2));
        assert_eq!(q("2026-07-15T00:00:00Z"), Some(3));
        assert_eq!(q("2027-01-15T00:00:00Z"), Some(5));
        // Day 0 on the 31st: a boundary day the month lacks falls at the start of the next month.
        let jan31 = 1_769_853_600;
        assert_eq!(quarter(jan31, "2026-04-30T23:59:59Z"), Some(1));
        assert_eq!(quarter(jan31, "2026-05-01T00:00:00Z"), Some(2));
        let r = rec(&f, "2026-04-15T00:00:00Z", false).unwrap();
        assert!(r.path.starts_with("docs/delivery/drift/2/"), "{}", r.path);
        assert_eq!(
            observe(&f.opts_at("2026-01-01T00:00:00Z"))
                .unwrap_err()
                .exit(),
            5
        );
    }

    #[test]
    fn store_path_quarter_and_probe_hex() {
        assert_eq!(
            store_path(3, &[0xab; 32]),
            format!("docs/delivery/drift/3/{}.json", "ab".repeat(32))
        );
        let (s, a) = sim();
        let f = sim_forest(&s, &a);
        let o = f.observe();
        let r = record(&f.opts(), &o, false).unwrap();
        assert_eq!(
            r.path,
            format!("docs/delivery/drift/1/{}.json", hex(&o.digest))
        );
        assert_eq!(fs::read(f.root.join(&r.path)).unwrap(), r.bytes);
    }

    #[test]
    fn record_append_only() {
        let (s, a) = sim();
        let f = sim_forest(&s, &a);
        let first = record(&f.opts(), &f.observe(), false).unwrap();
        assert_eq!(first.stored, Stored::Written);
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let second = rec(&f, "2026-02-02T00:00:00Z", false).unwrap();
        assert_eq!(second.stored, Stored::Written);
        assert_ne!(first.path, second.path);
        assert_eq!(fs::read(f.root.join(&first.path)).unwrap(), first.bytes);
        assert_eq!(store_records(&f.root).unwrap().len(), 2);
    }

    #[test]
    fn since_selects_the_baseline_before_the_date() {
        let (s, a) = sim();
        let f = sim_forest(&s, &a);
        let feb = record(&f.opts(), &f.observe(), false).unwrap();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let apr = rec(&f, "2026-04-20T00:00:00Z", false).unwrap();
        assert_eq!(f.observe().baseline.map(|x| x.0), Some(apr.path));
        let mut since = f.opts();
        since.since = Some("2026-03-01".into());
        assert_eq!(
            observe(&since).unwrap().baseline.map(|x| x.0),
            Some(feb.path)
        );
        since.since = Some("2026-02-01".into());
        assert_eq!(observe(&since).unwrap().baseline, None);
    }

    #[test]
    fn exact_rerun_returns_prior_record() {
        let (s, a) = sim();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        let first = record(&f.opts(), &f.observe(), false).unwrap();
        let again = rec(&f, "2026-03-01T12:00:00Z", false).unwrap();
        assert_eq!(again.stored, Stored::Existing);
        assert_eq!(
            (again.path.as_str(), again.bytes.as_slice()),
            (first.path.as_str(), first.bytes.as_slice())
        );
        assert_eq!(fs::read(f.root.join(&first.path)).unwrap(), first.bytes);
        assert_eq!(decode_record(&again.bytes).unwrap().at, AT);
    }

    #[test]
    fn dry_run_writes_nothing() {
        let (s, a) = sim();
        let f = sim_forest(&s, &a);
        let r = record(&f.opts(), &f.observe(), true).unwrap();
        assert_eq!(r.stored, Stored::DryRun);
        assert!(decode_record(&r.bytes).is_ok());
        assert!(!f.root.join(STORE).exists());
    }

    #[test]
    fn read_mode_writes_nothing() {
        let (s, a) = sim();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        let o = f.observe();
        let out = read_report(&o);
        assert!(out.contains(&format!("move FF-SIM-00 NewTag from {a} to {b} at {MIRROR} refs/tags/v1.1.0; touches FF-SIM-00; new since baseline")), "{out}");
        assert!(
            out.contains(&format!("probe {} (1 moves)", hex(&o.digest))),
            "{out}"
        );
        let json = out
            .lines()
            .find_map(|l| l.strip_prefix("probe-json "))
            .expect("probe-json line");
        assert_eq!(json.as_bytes(), p8::encode(&probe_json(&o.probe)).unwrap());
        assert!(!f.root.join(STORE).exists());
        assert!(!f.root.join("docs/delivery").exists());
        record(&f.opts(), &o, false).unwrap();
        assert!(read_report(&f.observe()).contains("; in baseline"));
    }

    #[test]
    fn every_move_has_decision_and_reason() {
        let (s, a) = sim();
        s.put(TOOLCHAIN, "[toolchain]\nchannel = \"nightly-2026-11-30\"\n");
        s.put("LICENSE", "Apache-2.0\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        let rec = decode_record(&record(&f.opts(), &f.observe(), false).unwrap().bytes).unwrap();
        assert_eq!(rec.moves.len(), 3);
        for m in &rec.moves {
            let DriftDecision::NoOp { reason } = &m.decision else {
                panic!("{m:?}")
            };
            assert!(
                reason.contains("GATE-SUB-01, GATE-LIFT-01, GATE-CARD-01a") && reason.contains(&b),
                "{reason}"
            );
        }
        // No candidate at all: hold with its own reason.
        let n = Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                &s,
                &a,
                None,
            )],
            &[],
        );
        let rec = decode_record(&record(&n.opts(), &n.observe(), false).unwrap().bytes).unwrap();
        let DriftDecision::NoOp { reason } = &rec.moves[0].decision else {
            panic!()
        };
        assert!(reason.contains("no candidate revision"), "{reason}");
    }

    /// A forest whose gates.toml registers the three RePin gates at the candidate, with genuine records for `with`.
    fn gated(with: &[&str]) -> (Forest, String, BTreeMap<String, String>) {
        let (s, a) = sim();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        let mut defs: Vec<GateDef> = REPIN_GATES
            .iter()
            .map(|g| GateDef {
                id: (*g).into(),
                claim: ClaimType::Discipline,
                owner: "30.11".into(),
                runs: vec![GateRun::new(Milestone::M0, &format!("FF-SIM-00@{b}"))],
                threshold: "fixture threshold".into(),
                alias_of: None,
                arms: vec![],
                alpha: None,
                operating_curve: vec![],
            })
            .collect();
        defs.sort_by(|x, y| x.id.cmp(&y.id));
        put(&f.root, gates::GATES_TOML, gates::to_toml(&defs));
        // The lift recorder binds the run to the checkout's active milestone.
        let path = crate::allowlist::ALLOWLIST_TOML;
        let mut allow = crate::allowlist::parse_allowlist(
            path,
            include_bytes!("../../../../registries/allowlist.toml"),
        )
        .unwrap();
        allow.active = Milestone::M0;
        put(&f.root, path, crate::allowlist::to_toml(&allow));
        f.commit();
        let mut ids = BTreeMap::new();
        for g in with {
            let out = gates::record(&RecordRequest {
                repo: f.root.clone(),
                gate: (*g).into(),
                milestone: Some(Milestone::M0),
                scope: Some(format!("FF-SIM-00@{b}")),
                bead: "BD-019".into(),
                argv: vec![
                    "sh".into(),
                    "-c".into(),
                    format!("printf '%s' '{OK_DOC}' > \"$FFOREST_GATE_MEASURE\""),
                ],
                host: Some(HOST.into()),
                custody_dir: None,
                xtask_exe: std::env::current_exe().unwrap(),
            })
            .unwrap();
            let (id, verdict) = match out {
                RecordOutcome::Written { id, verdict, .. } => Some((id, verdict)),
                RecordOutcome::Existing { .. } => None,
            }
            .expect("a newly written gate record");
            assert_eq!(verdict, Verdict::Pass);
            ids.insert((*g).to_owned(), hex(&id));
        }
        (f, b, ids)
    }

    #[test]
    fn repin_without_admitted_gates_becomes_noop_with_reason() {
        for missing in REPIN_GATES {
            let present: Vec<&str> = REPIN_GATES.into_iter().filter(|g| *g != missing).collect();
            let (f, b, _) = gated(&present);
            let r = record(&f.opts(), &f.observe(), false).unwrap();
            assert_eq!(r.amend, None);
            let rec = decode_record(&r.bytes).unwrap();
            assert!(!rec.moves.is_empty());
            for m in &rec.moves {
                let DriftDecision::NoOp { reason } = &m.decision else {
                    panic!("{missing}: {m:?}")
                };
                assert_eq!(
                    reason,
                    &format!(
                        "hold: no admitted {missing} record for FF-SIM-00 at {b} (P-6: RePin needs admitted gates)"
                    )
                );
            }
        }
    }

    #[test]
    fn repin_gates_hold_three_verified_records() {
        let (f, b, ids) = gated(&REPIN_GATES);
        let r = record(&f.opts(), &f.observe(), false).unwrap();
        let rec = decode_record(&r.bytes).unwrap();
        let DriftDecision::RePin {
            rows,
            gates: cited,
            reason,
        } = &rec.moves[0].decision
        else {
            panic!("{:?}", rec.moves)
        };
        assert_eq!(rows, &vec!["FF-SIM-00".to_owned()]);
        let want: Vec<String> = REPIN_GATES.iter().map(|g| ids[*g].clone()).collect();
        assert_eq!(cited, &want);
        for (g, id) in REPIN_GATES.iter().zip(cited) {
            let p = f
                .root
                .join(gates::EXPORT_DIR)
                .join(g)
                .join(format!("{id}.json"));
            assert_eq!(gates::verify_record(&p).unwrap().verdict, Verdict::Pass);
        }
        assert!(reason.contains(&b));
        let amend = r.amend.expect("STACK-AMEND draft");
        let text = fs::read_to_string(f.root.join(&amend)).unwrap();
        assert!(
            amend.starts_with("docs/delivery/STACK-AMEND-q1-") && text.contains(&want[0]),
            "{amend}\n{text}"
        );
        // A forged SUB-01 (a LIFT-01 export relabelled, so its bytes no longer hash to its name) is not counted.
        let (g, _, ids) = gated(&["GATE-LIFT-01", "GATE-CARD-01a"]);
        let lift = fs::read(
            g.root
                .join(gates::EXPORT_DIR)
                .join("GATE-LIFT-01")
                .join(format!("{}.json", ids["GATE-LIFT-01"])),
        )
        .unwrap();
        let forged = String::from_utf8(lift)
            .unwrap()
            .replace("GATE-LIFT-01", "GATE-SUB-01");
        put(
            &g.root,
            &format!(
                "{}/GATE-SUB-01/{}.json",
                gates::EXPORT_DIR,
                ids["GATE-LIFT-01"]
            ),
            forged,
        );
        let rec = decode_record(&record(&g.opts(), &g.observe(), false).unwrap().bytes).unwrap();
        let DriftDecision::NoOp { reason } = &rec.moves[0].decision else {
            panic!("forged record counted")
        };
        assert!(
            reason.contains("no admitted GATE-SUB-01 record"),
            "{reason}"
        );
    }

    #[test]
    fn empty_lift_and_cardpin_registries_no_moves() {
        let (s, a) = sim();
        s.put("crates/fs-blake3/src/lib.rs", "changed\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        assert_eq!(
            moves(&f.observe()),
            vec![("NewTag".into(), a.clone(), b.clone())]
        );
        put(&f.root, lifts::REGISTRY, "# FMT-LIFT-1: no rows yet\n");
        fs::create_dir_all(f.root.join(CARDPIN_ROOT)).unwrap();
        assert_eq!(moves(&f.observe()), vec![("NewTag".into(), a, b)]);
    }

    #[test]
    fn lift_blob_changed_emits_liftblob() {
        let (s, _) = sim();
        s.put("crates/fs-blake3/src/lib.rs", "origin\n");
        let a = s.commit("lift origin");
        s.tag("v1.0.0", &a);
        s.put("crates/fs-blake3/src/lib.rs", "upstream edit\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                &s,
                &a,
                Some("v1.0.0"),
            )],
            &[("FF-SIM-00", &s)],
        );
        let edit = "e".repeat(64);
        let (pinned, cand) = (
            s.blob(&a, "crates/fs-blake3/src/lib.rs"),
            s.blob(&b, "crates/fs-blake3/src/lib.rs"),
        );
        put(
            &f.root,
            lifts::REGISTRY,
            format!(
                "[[lift]]\nid = \"L-08\"\norigin = \"frankensim\"\nrev = \"{a}\"\ntarget = \"xtask::blake3\"\ngolden = \"blake3_b3sum::golden_l08\"\nunlock = \"M0\"\n[[lift.file]]\npath = \"crates/fs-blake3/src/lib.rs\"\nblob = \"{pinned}\"\nedits = [\"{edit}\"]\nexcluded_ranges = []\n"
            ),
        );
        let o = f.observe();
        let k = o
            .probe
            .moves
            .iter()
            .find(|k| k.kind == "LiftBlob")
            .expect("lift move");
        assert_eq!(
            (k.from.as_str(), k.to.as_str()),
            (pinned.as_str(), cand.as_str())
        );
        assert_eq!(
            k.anchor,
            format!("{MIRROR} {b}:crates/fs-blake3/src/lib.rs (lift L-08)")
        );
    }

    fn cardpin(rev: &str, files: &[(&str, &str)]) -> Vec<u8> {
        let files = files
            .iter()
            .map(|(p, blob)| {
                Value::object([
                    ("digest", Value::str("0".repeat(64))),
                    ("git_blob_hex", Value::str(*blob)),
                    ("path", Value::str(*p)),
                    ("rows", Value::Array(vec![Value::Int(1)])),
                ])
            })
            .collect();
        p8::encode(&Value::object([
            ("files", Value::Array(files)),
            ("fsim_rev", Value::str(rev)),
        ]))
        .unwrap()
    }

    /// FF-SIM-00 pinned at A with two card files; at the candidate B `wood.tsv` changes and `species.tsv` does not.
    fn card_fixture() -> (Forest, Sib, String, String) {
        let (s, _) = sim();
        s.put("data/species.tsv", "sitka\t10800\n");
        s.put("data/wood.tsv", "ash\t119500\n");
        let a = s.commit("cards");
        s.tag("v1.0.0", &a);
        s.put("data/wood.tsv", "ash\t119501\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = Forest::new(
            &[row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                &s,
                &a,
                Some("v1.0.0"),
            )],
            &[("FF-SIM-00", &s)],
        );
        (f, s, a, b)
    }

    #[test]
    fn cardpin_read_at_active_pin() {
        let (f, s, a, b) = card_fixture();
        // The active manifest holds only the unchanged file; a manifest filed under another rev lists the changed
        // one with a wrong blob and is never read.
        put(
            &f.root,
            &format!("{CARDPIN_ROOT}/{a}/cardpin.json"),
            cardpin(&a, &[("data/species.tsv", &s.blob(&a, "data/species.tsv"))]),
        );
        put(
            &f.root,
            &format!("{CARDPIN_ROOT}/{b}/cardpin.json"),
            cardpin(&b, &[("data/wood.tsv", &"f".repeat(40))]),
        );
        assert!(f.observe().probe.moves.iter().all(|k| k.kind != "CardBlob"));
        // A manifest whose fsim_rev is not the rev it is filed under refuses 530.
        let (g, _, ga, _) = card_fixture();
        put(
            &g.root,
            &format!("{CARDPIN_ROOT}/{ga}/cardpin.json"),
            cardpin(&"e".repeat(40), &[]),
        );
        let e = observe(&g.opts()).unwrap_err();
        assert_eq!(
            (e.exit(), e.to_string().starts_with("FFOREST-REF-530")),
            (8, true),
            "{e}"
        );
    }

    #[test]
    fn card_blob_changed_emits_cardblob() {
        let (f, s, a, b) = card_fixture();
        let (pinned, cand) = (s.blob(&a, "data/wood.tsv"), s.blob(&b, "data/wood.tsv"));
        put(
            &f.root,
            &format!("{CARDPIN_ROOT}/{a}/cardpin.json"),
            cardpin(
                &a,
                &[
                    ("data/species.tsv", &s.blob(&a, "data/species.tsv")),
                    ("data/wood.tsv", &pinned),
                ],
            ),
        );
        let o = f.observe();
        let cards: Vec<&MoveKey> = o
            .probe
            .moves
            .iter()
            .filter(|k| k.kind == "CardBlob")
            .collect();
        assert_eq!(cards.len(), 1, "{cards:?}");
        assert_eq!(
            (cards[0].from.as_str(), cards[0].to.as_str()),
            (pinned.as_str(), cand.as_str())
        );
        assert_eq!((pinned.len(), cand.len()), (40, 40));
        assert_eq!(
            cards[0].anchor,
            format!("{MIRROR} {b}:data/wood.tsv ({CARDPIN_ROOT}/{a}/cardpin.json)")
        );
    }

    #[test]
    fn card_blob_unchanged_no_move() {
        let (f, s, a, _) = card_fixture();
        put(
            &f.root,
            &format!("{CARDPIN_ROOT}/{a}/cardpin.json"),
            cardpin(&a, &[("data/species.tsv", &s.blob(&a, "data/species.tsv"))]),
        );
        assert!(f.observe().probe.moves.iter().all(|k| k.kind != "CardBlob"));
    }

    #[test]
    fn drift_record_p8_round_trips() {
        let (f, _, _) = gated(&REPIN_GATES);
        let o = f.observe();
        let r = record(&f.opts(), &o, true).unwrap();
        let rec = decode_record(&r.bytes).unwrap();
        assert_eq!(p8::encode(&record_json(&rec)).unwrap(), r.bytes);
        assert!(verify(&rec, &o.probe).is_empty());
        assert!(
            rec.moves
                .iter()
                .all(|m| matches!(m.decision, DriftDecision::RePin { .. }))
        );
        assert_eq!(
            rec.moves.iter().map(|m| m.kind).collect::<Vec<_>>(),
            vec![MoveKind::NewTag]
        );
    }

    #[test]
    fn corrupt_store_record_refuses_218() {
        let (s, a) = sim();
        let f = sim_forest(&s, &a);
        put(
            &f.root,
            &format!("{STORE}/1/{}.json", "a".repeat(64)),
            "{\"at\":1}",
        );
        let e = observe(&f.opts()).unwrap_err();
        assert_eq!(
            (e.exit(), e.to_string().starts_with("FFOREST-REF-218")),
            (8, true),
            "{e}"
        );
    }

    #[test]
    fn property_row_order_and_unrelated_tags_keep_the_digest() {
        let (s, a) = sim();
        s.put(TOOLCHAIN, "[toolchain]\nchannel = \"nightly-2026-11-30\"\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let (t, ta) = sim();
        t.put("README", "t2\n");
        let tb = t.commit("t2");
        t.tag("v2.0.0", &tb);
        let rows = [
            row(
                "FF-SIM-00",
                "frankensim",
                ClosureId::Main,
                &s,
                &a,
                Some("v1.0.0"),
            ),
            row(
                "FF-FA-00",
                "franken_fa",
                ClosureId::ExternalFa,
                &t,
                &ta,
                Some("v1.0.0"),
            ),
        ];
        let origins = [("FF-SIM-00", &s), ("FF-FA-00", &t)];
        let base = Forest::new(&rows, &origins).observe();
        assert!(base.probe.moves.len() >= 3, "{:?}", base.probe.moves);
        let swapped = Forest::new(&[rows[1].clone(), rows[0].clone()], &origins).observe();
        assert_eq!((&swapped.probe, swapped.digest), (&base.probe, base.digest));
        // Non-release tags (pre-release, nightly, odd shapes) on either side never move the digest.
        for (i, tag) in ["nightly-2026-12-01", "v9.0.0-rc1", "release", "v1.2"]
            .iter()
            .enumerate()
        {
            let (sib, rev) = if i % 2 == 0 { (&s, &b) } else { (&t, &tb) };
            sib.tag(tag, rev);
            let o = Forest::new(&rows, &origins).observe();
            assert_eq!(o.digest, base.digest, "after tag {tag}");
        }
    }

    // -------------------------------------------------------------------------------------------- BD-027

    fn measured(doc: &Value) -> gates::MeasureDoc {
        gates::parse_measure_doc(&p8::encode(doc).unwrap()).unwrap()
    }

    fn result<'a>(m: &'a gates::MeasureDoc, name: &str) -> &'a (String, String, bool) {
        m.results.iter().find(|r| r.0 == name).unwrap()
    }

    /// A quarter-1 record with one NewTag move, and its store path.
    fn one_move_record() -> (Forest, Recorded, super::super::DriftRecord) {
        let (s, a) = sim();
        s.put("README", "b\n");
        let b = s.commit("b");
        s.tag("v1.1.0", &b);
        let f = sim_forest(&s, &a);
        let r = record(&f.opts(), &f.observe(), false).unwrap();
        let rec = decode_record(&r.bytes).unwrap();
        (f, r, rec)
    }

    #[test]
    fn gate_measure_binds_quarter_and_probe() {
        let (f, r, rec) = one_move_record();
        let m = measured(&gate_measure(&rec, &r.path, &rec.probe, &Admitted::new()));
        assert_eq!(result(&m, "quarter"), &("quarter".into(), "1".into(), true));
        assert_eq!(result(&m, "at"), &("at".into(), AT.into(), true));
        assert_eq!(
            result(&m, "probe"),
            &("probe".into(), hex(&rec.probe), true)
        );
        assert_eq!(result(&m, "moves"), &("moves".into(), "1".into(), true));
        assert_eq!(
            result(&m, "undecided_moves"),
            &("undecided_moves".into(), "0".into(), true)
        );
        assert_eq!(m.inputs.len(), 5);
        assert!(
            m.inputs.contains(&r.path) && m.inputs.windows(2).all(|w| w[0] < w[1]),
            "{:?}",
            m.inputs
        );
        assert_eq!(
            m.thresholds,
            vec![
                ("undecided_moves".into(), "0".into()),
                ("repin_without_three_gates".into(), "0".into())
            ]
        );
        assert!(m.controls.is_empty() && m.n == 1 && m.n_eff.is_none() && !m.synthetic);
        // A probe that does not re-derive leaves `probe` unmet; a second probe at the same revisions re-derives it.
        assert!(
            !result(
                &measured(&gate_measure(&rec, &r.path, &[0; 32], &Admitted::new())),
                "probe"
            )
            .2
        );
        assert_eq!(f.observe().digest, rec.probe);
    }

    #[test]
    fn gate_measure_undecided_move_unmet() {
        let (_, r, mut rec) = one_move_record();
        rec.moves[0].decision = DriftDecision::NoOp { reason: " ".into() };
        let m = measured(&gate_measure(&rec, &r.path, &rec.probe, &Admitted::new()));
        assert_eq!(
            result(&m, "undecided_moves"),
            &("undecided_moves".into(), "1".into(), false)
        );
    }

    #[test]
    fn gate_measure_repin_without_gates_unmet() {
        let (_, r, mut rec) = one_move_record();
        let ids: Vec<String> = ["a", "b", "c"].iter().map(|c| c.repeat(64)).collect();
        rec.moves[0].decision = DriftDecision::RePin {
            rows: vec!["FF-SIM-00".into()],
            gates: ids.clone(),
            reason: "re-pin".into(),
        };
        let unbacked = |admitted: &Admitted, rec: &super::super::DriftRecord| {
            result(
                &measured(&gate_measure(rec, &r.path, &rec.probe, admitted)),
                "repin_without_three_gates",
            )
            .clone()
        };
        assert_eq!(
            unbacked(&Admitted::new(), &rec),
            ("repin_without_three_gates".into(), "1".into(), false)
        );
        let mut all = Admitted::new();
        for (g, id) in REPIN_GATES.iter().zip(&ids) {
            all.insert(g, vec![(id.clone(), "FF-SIM-00@x".into())]);
        }
        assert_eq!(
            unbacked(&all, &rec),
            ("repin_without_three_gates".into(), "0".into(), true)
        );
        // Ids under the wrong gates, or only two cited, are not three verified records.
        let mut swapped = Admitted::new();
        for (g, id) in REPIN_GATES.iter().zip(ids.iter().rev()) {
            swapped.insert(g, vec![(id.clone(), "s".into())]);
        }
        assert!(!unbacked(&swapped, &rec).2);
        if let DriftDecision::RePin { gates, .. } = &mut rec.moves[0].decision {
            gates.pop();
        }
        assert!(!unbacked(&all, &rec).2);
    }
}
