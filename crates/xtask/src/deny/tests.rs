use super::*;
use crate::testkit::splitmix;
use std::path::PathBuf;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixtures() -> PathBuf {
    repo().join("crates/xtask/tests/fixtures/deny")
}

fn clean(file: &str) -> String {
    let p = fixtures().join("clean").join(file);
    fs::read_to_string(&p)
        .map_err(|e| format!("{}: {e}", p.display()))
        .expect("fixture readable")
}

fn graph() -> Graph {
    parse_graph(clean("metadata.json").as_bytes()).expect("fixture metadata")
}

fn archive(p: &LockPackage) -> Result<(String, Vec<u8>), String> {
    find_archive(&[fixtures().join("crates")], p)
}

/// Judge fixture texts; the resolve graph is the recorded fixture `metadata.json` unless `g` overrides it.
fn judge(lock: &str, deny: &str, stack: &str, g: Option<Graph>) -> Outcome {
    let g = g.unwrap_or_else(graph);
    run(
        ("Cargo.lock", lock.as_bytes()),
        ("deny.toml", deny.as_bytes()),
        ("franken-stack.lock", stack.as_bytes()),
        &|| Ok(g.clone()),
        &archive,
    )
    .expect("inputs load")
}

fn judge_clean_with(edit: impl Fn(&str, String) -> String) -> Outcome {
    judge(
        &edit("Cargo.lock", clean("Cargo.lock")),
        &edit("deny.toml", clean("deny.toml")),
        &edit("franken-stack.lock", clean("franken-stack.lock")),
        None,
    )
}

fn replaced(text: String, from: &str, to: &str) -> String {
    assert_eq!(
        text.matches(from).count(),
        1,
        "the fixture holds `{from}` once"
    );
    text.replace(from, to)
}

fn refuses(o: &Outcome, needle: &str) {
    assert!(
        o.refusals
            .iter()
            .any(|r| r.0.contains(needle) && r.to_string().starts_with("FFOREST-REF-518 ")),
        "expected a 518 containing `{needle}`, got {:#?}",
        o.refusals
    );
}

const SKIP: &str = "[[bans.skip]]\nids = [\"foo@1.2.0\", \"foo@2.0.1\"]\npaths = [\n    \"app@0.1.0 -> foo@1.2.0\",\n    \
                    \"app@0.1.0 -> bar@0.3.0 -> foo@2.0.1\",\n]\nretire = \"remove when bar 0.4 moves to foo 1\"\n";

fn deny_edit(from: &'static str, to: &'static str) -> impl Fn(&str, String) -> String {
    move |file, text| {
        if file == "deny.toml" {
            replaced(text, from, to)
        } else {
            text
        }
    }
}

#[test]
fn clean_pin_exits_0() {
    let o = judge_clean_with(|_, t| t);
    assert!(o.refusals.is_empty(), "{:#?}", o.refusals);
    assert_eq!(
        o.duplicates,
        vec![(
            "foo".to_owned(),
            vec!["foo@1.2.0".to_owned(), "foo@2.0.1".to_owned()]
        )]
    );
    assert_eq!((o.packages, o.external, o.skips, o.proved), (6, 5, 1, 1));
    let rider_sha =
        sha256::hex(&fs::read(fixtures().join("crates/rider-fixture-0.1.0.crate")).expect("crate"));
    assert_eq!(
        o.riders,
        vec![(
            "rider-fixture@0.1.0".to_owned(),
            rider_sha,
            "LICENSE".to_owned()
        )]
    );
    assert!(
        report("Cargo.lock", &o)
            .ends_with("1 skips (1 proved), 1 rider crates; cargo-deny not run\n")
    );
}

#[test]
fn unskipped_duplicate_refuses_518() {
    let o = judge_clean_with(deny_edit(SKIP, ""));
    refuses(&o, "unskipped duplicate `foo`: foo@1.2.0, foo@2.0.1");
    assert_eq!(o.refusals.len(), 1, "{:#?}", o.refusals);
}

#[test]
fn surplus_skip_refuses_518() {
    let extra = "[[bans.skip]]\nids = [\"bar@0.3.0\", \"bar@0.2.0\"]\npaths = [\"app@0.1.0 -> bar@0.3.0\", \
                 \"app@0.1.0 -> bar@0.2.0\"]\nretire = \"stale\"\n\n[licenses]";
    let o = judge_clean_with(deny_edit("[licenses]", extra));
    refuses(
        &o,
        "surplus skip for `bar` (bar@0.3.0, bar@0.2.0): Cargo.lock has no duplicate of it",
    );
    assert_eq!(o.refusals.len(), 1, "{:#?}", o.refusals);
}

#[test]
fn unproved_skip_wrong_path_refuses_518() {
    let o = judge_clean_with(deny_edit(
        "\"app@0.1.0 -> bar@0.3.0 -> foo@2.0.1\"",
        "\"app@0.1.0 -> foo@2.0.1\"",
    ));
    refuses(
        &o,
        "unproved skip for `foo`: `app@0.1.0 -> foo@2.0.1`: hop `app@0.1.0 -> foo@2.0.1` is not an edge",
    );
}

#[test]
fn skip_missing_retirement_rule_refuses_518() {
    let o = judge_clean_with(deny_edit(
        "retire = \"remove when bar 0.4 moves to foo 1\"\n",
        "",
    ));
    refuses(&o, "[[bans.skip]] #1 (foo) has no `retire` retirement rule");
    assert_eq!(
        o.refusals.len(),
        1,
        "a malformed skip still covers its crate: {:#?}",
        o.refusals
    );
}

#[test]
fn skip_naming_one_id_refuses_518() {
    let o = judge_clean_with(|f, t| {
        let t = deny_edit(
            "ids = [\"foo@1.2.0\", \"foo@2.0.1\"]",
            "ids = [\"foo@2.0.1\"]",
        )(f, t);
        deny_edit("    \"app@0.1.0 -> foo@1.2.0\",\n", "")(f, t)
    });
    refuses(&o, "names one id (foo@2.0.1)");
}

#[test]
fn skip_missing_paths_refuses_518() {
    let o = judge_clean_with(deny_edit(
        "paths = [\n    \"app@0.1.0 -> foo@1.2.0\",\n    \"app@0.1.0 -> bar@0.3.0 -> foo@2.0.1\",\n]\n",
        "",
    ));
    refuses(&o, "has no `paths`");
}

#[test]
fn skip_path_not_from_member_refuses_518() {
    let o = judge_clean_with(deny_edit(
        "\"app@0.1.0 -> bar@0.3.0 -> foo@2.0.1\"",
        "\"bar@0.3.0 -> foo@2.0.1\"",
    ));
    refuses(
        &o,
        "`bar@0.3.0 -> foo@2.0.1` does not start at a workspace member (app@0.1.0)",
    );
}

#[test]
fn skip_path_hop_not_in_resolve_graph_refuses_518() {
    let o = judge_clean_with(deny_edit(
        "\"app@0.1.0 -> bar@0.3.0 -> foo@2.0.1\"",
        "\"app@0.1.0 -> baz@1.0.0 -> foo@2.0.1\"",
    ));
    refuses(&o, "hop `app@0.1.0 -> baz@1.0.0` is not an edge");
}

#[test]
fn skip_proved_against_metadata_locked() {
    // The lock still lists bar -> foo 2.0.1; the proof reads only the metadata graph, so dropping that edge there
    // makes the same skip unproved, and the recorded fixture's edge is what proves it.
    let mut g = graph();
    assert!(
        g.edges
            .remove(&("bar@0.3.0".to_owned(), "foo@2.0.1".to_owned()))
    );
    let o = judge(
        &clean("Cargo.lock"),
        &clean("deny.toml"),
        &clean("franken-stack.lock"),
        Some(g),
    );
    refuses(
        &o,
        "hop `bar@0.3.0 -> foo@2.0.1` is not an edge of the cargo metadata --locked resolve graph",
    );
    assert!(judge_clean_with(|_, t| t).refusals.is_empty());
}

#[test]
fn skip_ids_must_match_the_lock() {
    let o = judge_clean_with(|f, t| {
        let t = deny_edit(
            "\"foo@1.2.0\", \"foo@2.0.1\"]",
            "\"foo@1.2.0\", \"foo@2.0.2\"]",
        )(f, t);
        deny_edit("bar@0.3.0 -> foo@2.0.1", "bar@0.3.0 -> foo@2.0.2")(f, t)
    });
    refuses(
        &o,
        "skip for `foo` names [\"foo@1.2.0\", \"foo@2.0.2\"], but Cargo.lock has",
    );
}

#[test]
fn skip_table_round_trips() {
    let (deny, form) = parse_deny("deny.toml", clean("deny.toml").as_bytes()).expect("parses");
    assert!(form.is_empty(), "{form:?}");
    let doc = toml::parse("deny.toml", clean("deny.toml").as_bytes()).expect("subset");
    let canonical = toml::to_canonical(&doc);
    let (again, form) = parse_deny("canonical", &canonical).expect("canonical parses");
    assert!(form.is_empty(), "{form:?}");
    assert_eq!(again, deny);
    let s = &deny.skips[0];
    assert_eq!(s.ids, ["foo@1.2.0", "foo@2.0.1"]);
    assert_eq!(
        s.paths,
        [
            "app@0.1.0 -> foo@1.2.0",
            "app@0.1.0 -> bar@0.3.0 -> foo@2.0.1"
        ]
    );
    assert_eq!(s.retire, "remove when bar 0.4 moves to foo 1");
    assert_eq!((s.name.as_deref(), s.form_ok), (Some("foo"), true));
    assert_eq!(deny.rider, ["rider-fixture"]);
}

#[test]
fn deny_policy_must_deny_multiple_versions() {
    let o = judge_clean_with(deny_edit(
        "multiple-versions = \"deny\"",
        "multiple-versions = \"warn\"",
    ));
    refuses(&o, "[bans] must set multiple-versions = \"deny\"");
}

#[test]
fn rider_crate_without_row_refuses_518() {
    let o = judge_clean_with(|f, t| {
        if f == "franken-stack.lock" {
            String::new()
        } else {
            t
        }
    });
    refuses(
        &o,
        "rider crate `rider-fixture@0.1.0` (LICENSE) has no [[archive_licence]] row",
    );
    assert_eq!(o.refusals.len(), 1, "{:#?}", o.refusals);
}

#[test]
fn rider_row_wrong_archive_sha256_refuses_518() {
    let real =
        sha256::hex(&fs::read(fixtures().join("crates/rider-fixture-0.1.0.crate")).expect("crate"));
    let o = judge_clean_with(|f, t| {
        if f == "franken-stack.lock" {
            replaced(t, &real, &"ab".repeat(32))
        } else {
            t
        }
    });
    refuses(
        &o,
        &format!(
            "archive_sha256 {} does not match its archive's SHA-256 {real}",
            "ab".repeat(32)
        ),
    );
}

#[test]
fn duplicate_package_archive_row_refuses_518() {
    let o = judge_clean_with(|f, t| {
        if f == "franken-stack.lock" {
            let row = t
                .split_once("[[archive_licence]]")
                .expect("row")
                .1
                .to_owned();
            format!("{t}[[archive_licence]]{row}")
        } else {
            t
        }
    });
    refuses(&o, "2 [[archive_licence]] rows for (rider-fixture@0.1.0, ");
}

#[test]
fn rider_identified_by_licence_bytes_not_manifest() {
    let bytes = fs::read(fixtures().join("crates/rider-fixture-0.1.0.crate")).expect("crate");
    let files = inflate::tar_files(&inflate::gunzip(&bytes).expect("gz")).expect("tar");
    let manifest = files
        .iter()
        .find(|(p, _)| p.ends_with("/Cargo.toml"))
        .expect("manifest");
    assert!(
        String::from_utf8_lossy(&manifest.1).contains("license = \"MIT\""),
        "the manifest says plain MIT"
    );
    assert_eq!(
        rider_licence("rider-fixture", "0.1.0", &bytes),
        Ok(Some("LICENSE".to_owned()))
    );
    // A copy with one extra header line: the whole-file hash differs, the 51 rider lines still match.
    let shifted = fs::read(fixtures().join("crates/rider-shifted-0.1.0.crate")).expect("crate");
    assert_eq!(
        rider_licence("rider-shifted", "0.1.0", &shifted),
        Ok(Some("LICENSE".to_owned()))
    );
    let licence = fs::read(repo().join("LICENSE")).expect("LICENSE");
    assert_eq!(sha256::hex(&licence), LICENSE_SHA256);
    assert!(has_rider(&licence));
    let lines: Vec<&[u8]> = licence.split_inclusive(|b| *b == b'\n').collect();
    assert_eq!(
        sha256::hex(&lines[11..62].concat()),
        RIDER_SHA256,
        "lines 12-62, LF included"
    );
    assert!(
        !has_rider(&lines[11..61].concat()),
        "50 of the 51 lines are not the rider"
    );
}

#[test]
fn non_rider_crate_needs_no_row() {
    let o = judge_clean_with(|_, t| t);
    assert!(
        !o.riders
            .iter()
            .any(|(id, _, _)| id.starts_with("plain-fixture") || id.starts_with("foo"))
    );
    let plain = fs::read(fixtures().join("crates/plain-fixture-0.1.0.crate")).expect("crate");
    assert_eq!(rider_licence("plain-fixture", "0.1.0", &plain), Ok(None));
}

#[test]
fn rider_admission_by_name_both_ways() {
    let o = judge_clean_with(deny_edit("rider = [\"rider-fixture\"]", "rider = []"));
    refuses(
        &o,
        "rider crate `rider-fixture@0.1.0` (LICENSE) is not admitted by name",
    );
    let o = judge_clean_with(deny_edit(
        "rider = [\"rider-fixture\"]",
        "rider = [\"rider-fixture\", \"plain-fixture\"]",
    ));
    refuses(
        &o,
        "admits `plain-fixture`, which is no rider crate in Cargo.lock",
    );
}

#[test]
fn archive_missing_or_drifted_fails_closed() {
    let o = judge_clean_with(|f, t| {
        if f == "Cargo.lock" {
            replaced(
                t,
                "name = \"bar\"\nversion = \"0.3.0\"",
                "name = \"bar\"\nversion = \"0.3.1\"",
            )
        } else {
            t
        }
    });
    refuses(
        &o,
        "`bar@0.3.1`: its licence bytes cannot be checked for the rider: no `bar-0.3.1.crate`",
    );
    let foo = sha256::hex(&fs::read(fixtures().join("crates/foo-1.2.0.crate")).expect("crate"));
    let o = judge_clean_with(|f, t| {
        if f == "Cargo.lock" {
            replaced(t, &foo, &"1".repeat(64))
        } else {
            t
        }
    });
    refuses(
        &o,
        &format!(
            "has SHA-256 {foo}, but Cargo.lock's checksum is {}",
            "1".repeat(64)
        ),
    );
}

#[test]
fn same_version_from_two_sources_refuses_518() {
    let lock = format!(
        "{}\n[[package]]\nname = \"foo\"\nversion = \"1.2.0\"\nsource = \"git+https://example.invalid/foo#abc\"\n",
        clean("Cargo.lock")
    );
    let o = judge(
        &lock,
        &clean("deny.toml"),
        &clean("franken-stack.lock"),
        None,
    );
    refuses(&o, "duplicate `foo`: one `name@version` from two sources");
}

#[test]
fn zero_skips_lock_skips_loaders() {
    let lock = "version = 4\n\n[[package]]\nname = \"fforest-core\"\nversion = \"0.0.0\"\n";
    let deny = "[bans]\nmultiple-versions = \"deny\"\n\n[licenses]\nrider = []\n";
    let stack = clean("franken-stack.lock");
    let o = run(
        (LOCK, lock.as_bytes()),
        (DENY, deny.as_bytes()),
        (stack::LOCK, stack.as_bytes()),
        // Neither source may be consulted: a call fails the load or adds a refusal, and both are asserted below.
        &|| {
            Err(LoadError {
                exit: 99,
                message: "no skip, so no resolve graph is needed".to_owned(),
            })
        },
        &|p| {
            Err(format!(
                "a workspace-only lock has no external package, yet {} was looked up",
                p.id()
            ))
        },
    )
    .expect("workspace-only inputs load");
    assert!(o.refusals.is_empty(), "{:#?}", o.refusals);
    assert_eq!(
        (o.external, o.duplicates.len(), o.skips, o.riders.len()),
        (0, 0, 0, 0)
    );
    assert_eq!(o.packages, 1);
}

#[test]
fn real_lock_skips_and_rider_rows_align() {
    let read = |f: &str| {
        fs::read(repo().join(f))
            .map_err(|e| format!("{f}: {e}"))
            .expect("real input readable")
    };
    let pkgs = parse_lock(LOCK, &read(LOCK)).expect("real Cargo.lock parses");
    let (deny, form_refusals) = parse_deny(DENY, &read(DENY)).expect("real deny.toml parses");
    assert!(form_refusals.is_empty(), "{form_refusals:#?}");
    let doc = toml::parse(stack::LOCK, &read(stack::LOCK)).expect("real franken-stack.lock subset");
    let rows = stack::decode(&doc)
        .expect("real franken-stack.lock decodes")
        .archive_licences;
    let dups = duplicates(&pkgs);
    assert!(pkgs.len() >= 11, "the 11 workspace members");
    assert_eq!(
        deny.skips.len(),
        dups.len(),
        "every duplicate crate name in Cargo.lock has one [[bans.skip]]"
    );
    for (name, ids) in &dups {
        let skip = deny
            .skips
            .iter()
            .find(|s| s.name.as_deref() == Some(name.as_str()))
            .unwrap_or_else(|| panic!("missing skip for duplicate `{name}`"));
        assert!(skip.form_ok, "skip for `{name}` is well-formed");
        let mut s_ids = skip.ids.clone();
        s_ids.sort();
        assert_eq!(s_ids, *ids, "skip ids match Cargo.lock for `{name}`");
    }
    for rider in &deny.rider {
        assert!(
            rows.iter().any(|r| r.package.starts_with(&format!("{rider}@"))),
            "admitted rider `{rider}` has an [[archive_licence]] row"
        );
    }
}

#[test]
fn asupersync_lock_lineage_fixture() {
    // `git show v0.7.0:Cargo.lock` in asupersync (tag commit d6364ac476b51b5dea9abeb10d7897d96ac8fba3), verbatim.
    let bytes = fs::read(fixtures().join("asupersync-0.7.0.Cargo.lock")).expect("lineage lock");
    assert_eq!(
        sha256::hex(&bytes),
        "79c84ee46796559043b0a9ef3a461563935dcf21b15b0058d7946a8a64b7c627"
    );
    let lock = parse_lock("asupersync-0.7.0.Cargo.lock", &bytes).expect("a real v4 lock parses");
    assert_eq!(lock.len(), 472);
    let dups = duplicates(&lock);
    assert_eq!(dups.len(), 21, "P-7 DERIVATION: 21 duplicate crate names");
    let three: Vec<&str> = dups
        .iter()
        .filter(|(_, ids)| ids.len() == 3)
        .map(|(n, _)| n.as_str())
        .collect();
    assert_eq!(
        three,
        ["getrandom", "rand_core"],
        "names with three versions still need one skip each"
    );
    let deny = DenyFile::default();
    let o = evaluate(
        &lock,
        &deny,
        &[],
        None,
        &|_| Err("not looked up".to_owned()),
    );
    assert_eq!(
        o.refusals
            .iter()
            .filter(|r| r.0.starts_with("unskipped duplicate"))
            .count(),
        21
    );
}

#[test]
fn property_required_skips_equal_duplicate_names() {
    let plain = fs::read(fixtures().join("crates/plain-fixture-0.1.0.crate")).expect("crate");
    let no_rider = |_: &LockPackage| -> Result<(String, Vec<u8>), String> {
        Ok(("plain".to_owned(), plain.clone()))
    };
    let mut state = 0x00FF_0014_u64;
    for trial in 0..200 {
        let mut lock = vec![LockPackage {
            name: "app".into(),
            version: "0.1.0".into(),
            source: None,
            checksum: None,
        }];
        let mut g = Graph::default();
        g.members.insert("app@0.1.0".into());
        for n in 0..(1 + splitmix(&mut state) % 8) {
            for v in 0..(1 + splitmix(&mut state) % 3) {
                let p = LockPackage {
                    name: format!("c{n}"),
                    version: format!("1.{v}.0"),
                    source: Some("registry+https://github.com/rust-lang/crates.io-index".into()),
                    checksum: None,
                };
                g.edges.insert(("app@0.1.0".into(), p.id()));
                lock.push(p);
            }
        }
        let dups = duplicates(&lock);
        let skip = |ids: &[String]| Skip {
            paths: ids.iter().map(|id| format!("app@0.1.0 -> {id}")).collect(),
            ids: ids.to_vec(),
            retire: "property".into(),
            name: ids[0].split_once('@').map(|(n, _)| n.to_owned()),
            form_ok: true,
        };
        let full = DenyFile {
            skips: dups.iter().map(|(_, ids)| skip(ids)).collect(),
            rider: Vec::new(),
        };
        let o = evaluate(&lock, &full, &[], Some(&g), &no_rider);
        assert!(o.refusals.is_empty(), "trial {trial}: {:#?}", o.refusals);
        assert_eq!(o.proved, dups.len());
        if !dups.is_empty() {
            let mut fewer = full.clone();
            let k = (splitmix(&mut state) as usize) % fewer.skips.len();
            let gone = fewer.skips.remove(k);
            let o = evaluate(&lock, &fewer, &[], Some(&g), &no_rider);
            assert_eq!(o.refusals.len(), 1, "trial {trial}");
            assert!(o.refusals[0].0.starts_with(&format!(
                "unskipped duplicate `{}`",
                gone.name.expect("name")
            )));
        }
        let mut more = full.clone();
        more.skips
            .push(skip(&["c99@1.0.0".to_owned(), "c99@2.0.0".to_owned()]));
        let o = evaluate(&lock, &more, &[], Some(&g), &no_rider);
        assert_eq!(o.refusals.len(), 1, "trial {trial}");
        assert!(o.refusals[0].0.starts_with("surplus skip for `c99`"));
    }
}
