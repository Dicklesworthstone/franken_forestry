//! `xtask::artifacts` tests: in-memory trackers and check tables over a small catalogue, the real plan catalogue, the
//! real `.beads/issues.jsonl` with the WP-00 labels, and a metamorphic property over random small DAGs.

use super::*;
use crate::testkit::splitmix;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cat() -> Catalogue {
    let s = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect();
    Catalogue {
        fmt: s(&[
            "FMT-GATEREC-1",
            "FMT-P8-CODEC",
            "FMT-LIFT-1",
            "FMT-X-1",
            "FMT-GATE-1",
        ]),
        reg: s(&["sod_policy", "hosts"]),
        reg_fmt: [("gates".to_owned(), "FMT-GATE-1".to_owned())]
            .into_iter()
            .collect(),
    }
}

fn br_id(plan: &str) -> String {
    format!("ff-{}", plan.to_lowercase())
}

/// An issue `plan` with `labels` and `blocks` dependencies on `on` (plan ids).
fn issue(plan: &str, status: &str, labels: &[&str], on: &[&str]) -> Issue {
    Issue {
        id: br_id(plan),
        plan_id: plan.to_owned(),
        status: status.to_owned(),
        labels: labels.iter().map(|l| (*l).to_owned()).collect(),
        deps: on
            .iter()
            .map(|o| Dep {
                on: br_id(o),
                dep_type: "blocks".to_owned(),
                kind: None,
            })
            .collect(),
    }
}

fn open(plan: &str, labels: &[&str], on: &[&str]) -> Issue {
    issue(plan, "open", labels, on)
}

fn run(issues: &[Issue]) -> Outcome {
    evaluate(&cat(), issues, &[])
}

fn fails_with(o: &Outcome, needles: &[&str]) {
    assert!(
        o.failures
            .iter()
            .any(|f| needles.iter().all(|n| f.contains(n))),
        "no failure with {needles:?} in {:#?}",
        o.failures
    );
}

fn clean(o: &Outcome) {
    assert_eq!(o.failures, Vec::<String>::new());
}

/// The A01 shape: a gate recorder consuming a codec built downstream of it (through the WP-00 exit).
fn a01() -> Vec<Issue> {
    vec![
        open("BD-007", &["consumes:FMT-P8-CODEC"], &[]),
        open("BD-029", &[NONE_LABEL], &["BD-007"]),
        open("BD-058", &["produces:FMT-P8-CODEC"], &["BD-029"]),
    ]
}

#[test]
fn gate_recorder_consumes_downstream_codec() {
    let o = run(&a01());
    fails_with(
        &o,
        &[
            "BD-007 (ff-bd-007)",
            "consumes `FMT-P8-CODEC`",
            "producers: BD-058 (ff-bd-058)",
        ],
    );
    assert_eq!(o.failures.len(), 1, "{:#?}", o.failures);
}

fn standalone() -> Vec<Issue> {
    vec![
        open("BD-007", &["produces:FMT-GATEREC-1"], &[]),
        open("BD-029", &[NONE_LABEL], &["BD-007"]),
        open("BD-059", &[NONE_LABEL], &[]),
        open("BD-062", &[NONE_LABEL], &[]),
        open(
            "BD-540",
            &["consumes:FMT-GATEREC-1"],
            &["BD-029", "BD-059", "BD-062"],
        ),
    ]
}

#[test]
fn standalone_export_and_intake_passes() {
    let o = run(&standalone());
    clean(&o);
    assert_eq!(
        o.impl_edges,
        [ImplEdge {
            producer: "BD-007".to_owned(),
            consumer: "BD-540".to_owned(),
            artifact: "FMT-GATEREC-1".to_owned(),
        }]
    );
}

#[test]
fn producer_not_ancestor_exits_8() {
    let o = run(&[
        open("BD-001", &["produces:FMT-X-1"], &[]),
        open("BD-002", &["consumes:FMT-X-1"], &[]),
    ]);
    fails_with(
        &o,
        &[
            "BD-002",
            "no producer of it is among its `blocks` ancestors",
            "BD-001",
        ],
    );
}

#[test]
fn transitive_ancestor_passes() {
    let o = run(&[
        open("BD-001", &["produces:FMT-X-1"], &[]),
        open("BD-002", &[NONE_LABEL], &["BD-001"]),
        open("BD-003", &[NONE_LABEL], &["BD-002"]),
        open("BD-004", &["consumes:FMT-X-1"], &["BD-003"]),
    ]);
    clean(&o);
    assert_eq!(o.impl_edges.len(), 1);
}

#[test]
fn consumed_without_producer_exits_8() {
    let o = run(&[open("BD-002", &["consumes:FMT-X-1"], &[])]);
    fails_with(
        &o,
        &["BD-002", "consumes `FMT-X-1`, which no bead produces"],
    );
}

#[test]
fn several_producers_one_ancestor_passes() {
    let o = run(&[
        open("BD-001", &["produces:FMT-GATEREC-1"], &[]),
        open("BD-002", &["produces:FMT-GATEREC-1"], &[]),
        open("BD-003", &["consumes:FMT-GATEREC-1"], &["BD-002"]),
    ]);
    clean(&o);
    assert_eq!(
        o.impl_edges
            .iter()
            .map(|e| e.producer.as_str())
            .collect::<Vec<_>>(),
        ["BD-002"]
    );
}

#[test]
fn several_producers_none_ancestor_exits_8() {
    let o = run(&[
        open("BD-001", &["produces:FMT-GATEREC-1"], &[]),
        open("BD-002", &["produces:FMT-GATEREC-1"], &[]),
        open("BD-003", &["consumes:FMT-GATEREC-1"], &[]),
    ]);
    fails_with(
        &o,
        &[
            "BD-003",
            "producers: BD-001 (ff-bd-001), BD-002 (ff-bd-002)",
        ],
    );
}

#[test]
fn self_consumption_passes() {
    clean(&run(&[open(
        "BD-004",
        &["produces:FMT-X-1", "consumes:FMT-X-1"],
        &[],
    )]));
}

#[test]
fn open_undeclared_bead_listed_exit_unchanged() {
    let o = run(&[
        open("BD-001", &["b3", "m0"], &[]),
        open("BD-002", &[NONE_LABEL], &[]),
    ]);
    clean(&o);
    assert_eq!(o.undeclared_open, ["BD-001"]);
    assert_eq!(o.declared, 1);
}

#[test]
fn closed_undeclared_bead_exits_8() {
    let o = run(&[issue("BD-001", "closed", &["b3"], &[])]);
    fails_with(&o, &["closed bead BD-001 (ff-bd-001) has no declaration"]);
    assert!(o.undeclared_open.is_empty());
}

#[test]
fn artifacts_none_counts_as_declared() {
    let o = run(&[issue("BD-001", "closed", &[NONE_LABEL], &[])]);
    clean(&o);
    assert_eq!(o.declared, 1);
    let o = run(&[open("BD-001", &[NONE_LABEL, "produces:FMT-X-1"], &[])]);
    fails_with(
        &o,
        &["`artifacts:none` beside produces/consumes declarations (FMT-X-1)"],
    );
}

#[test]
fn label_forms_parsed() {
    let parts = registries::load_parts(&repo()).expect("the plan parts load");
    let real = catalogue(&parts).expect("the real catalogue");
    for a in ["FMT-LIFT-1", "reg:sod_policy", "bin:fforest-sealer"] {
        assert_eq!(check_artifact(&real, a), Ok(()), "{a}");
    }
    assert!(
        label_ok("produces:FMT-LIFT-1")
            && label_ok("consumes:reg:sod_policy")
            && label_ok("produces:bin:xtask")
    );
    assert!(!label_ok(&format!("consumes:{}", "x".repeat(LABEL_MAX))));
    assert!(!label_ok("consumes:FMT LIFT"));
    let o = run(&[open("BD-001", &["produces:bin:Fforest"], &[])]);
    fails_with(&o, &["`bin:Fforest` is not `bin:<name>`"]);
}

#[test]
fn unknown_fmt_id_or_reg_stem_exits_8() {
    let o = run(&[
        open(
            "BD-001",
            &[
                "produces:FMT-NOPE-9",
                "produces:reg:nope",
                "produces:reg:gates",
                "produces:bogus",
            ],
            &[],
        ),
        open("BD-002", &["consumes:FMT-NOPE-9"], &["BD-001"]),
    ]);
    fails_with(&o, &["BD-001", "`FMT-NOPE-9` is not an App. H.2 format id"]);
    fails_with(
        &o,
        &["`reg:nope`: registries/nope.toml has no App. H.1 row"],
    );
    fails_with(
        &o,
        &["`reg:gates`: registries/gates.toml has an FMT id; declare `FMT-GATE-1`"],
    );
    fails_with(&o, &["`bogus` is not an FMT id"]);
    // An id outside the catalogue is refused where it is declared, on the consuming side too.
    fails_with(
        &o,
        &[
            "BD-002 (ff-bd-002) label `consumes:FMT-NOPE-9`",
            "not an App. H.2 format id",
        ],
    );
}

#[test]
fn ancestry_uses_blocks_only() {
    let mut consumer = open("BD-002", &["consumes:FMT-X-1"], &[]);
    for t in ["related", "parent-child"] {
        consumer.deps.push(Dep {
            on: br_id("BD-001"),
            dep_type: t.to_owned(),
            kind: None,
        });
    }
    let o = run(&[open("BD-001", &["produces:FMT-X-1"], &[]), consumer]);
    fails_with(
        &o,
        &[
            "BD-002",
            "no producer of it is among its `blocks` ancestors",
        ],
    );
}

#[test]
fn check_table_declarations_count_for_registering_bead() {
    let checks = [CheckDecl {
        name: "check-thing".to_owned(),
        bead: "BD-900".to_owned(),
        produces: Vec::new(),
        consumes: vec!["FMT-X-1".to_owned()],
    }];
    let issues = [
        open("BD-001", &["produces:FMT-X-1"], &[]),
        issue("BD-900", "closed", &["b3"], &["BD-001"]),
    ];
    let o = evaluate(&cat(), &issues, &checks);
    clean(&o);
    assert_eq!(o.impl_edges[0].consumer, "BD-900");
    assert_eq!(o.checks, 1);
    // A row whose bead is not tracked, and a row consuming what nothing upstream produces.
    let checks = [
        CheckDecl {
            bead: "BD-999".to_owned(),
            ..checks[0].clone()
        },
        CheckDecl {
            consumes: vec!["FMT-GATE-1".to_owned()],
            ..checks[0].clone()
        },
    ];
    let o = evaluate(&cat(), &issues, &checks);
    fails_with(
        &o,
        &["check-table row `check-thing`: registering bead `BD-999` is not in the tracker"],
    );
    fails_with(
        &o,
        &["BD-900 (ff-bd-900) consumes `FMT-GATE-1`, which no bead produces"],
    );
}

#[test]
fn sequencing_edges_listed_separately() {
    let mut a = open("BD-002", &[NONE_LABEL], &[]);
    a.deps.push(Dep {
        on: br_id("BD-001"),
        dep_type: "blocks".to_owned(),
        kind: Some("sequencing".to_owned()),
    });
    a.deps.push(Dep {
        on: br_id("BD-003"),
        dep_type: "blocks".to_owned(),
        kind: Some("technical".to_owned()),
    });
    let o = run(&[
        open("BD-001", &[NONE_LABEL], &[]),
        a,
        open("BD-003", &[NONE_LABEL], &[]),
    ]);
    clean(&o);
    assert_eq!(o.sequencing, [("BD-002".to_owned(), "BD-001".to_owned())]);
    assert_eq!(
        (o.kinds["sequencing"], o.kinds["technical"], o.kinds["none"]),
        (1, 1, 0)
    );
    assert_eq!(
        o.unexplained, 1,
        "the technical edge carries no artifact; the sequencing edge needs none"
    );
    assert_eq!(
        o.unexplained_declared,
        [(
            "BD-002".to_owned(),
            "BD-003".to_owned(),
            "technical".to_owned()
        )]
    );
    // A sequencing edge must be a `blocks` edge, and only the four kinds exist.
    let mut b = open("BD-002", &[NONE_LABEL], &[]);
    b.deps.push(Dep {
        on: br_id("BD-001"),
        dep_type: "related".to_owned(),
        kind: Some("sequencing".to_owned()),
    });
    b.deps.push(Dep {
        on: br_id("BD-001"),
        dep_type: "blocks".to_owned(),
        kind: Some("preference".to_owned()),
    });
    let o = run(&[open("BD-001", &[NONE_LABEL], &[]), b]);
    fails_with(
        &o,
        &["a sequencing edge must be a `blocks` edge, not `related`"],
    );
    fails_with(
        &o,
        &["dependency kind `preference` is not epistemic, legal, technical or sequencing"],
    );
}

#[test]
fn edge_kinds_read_from_metadata() {
    let jsonl = concat!(
        r#"{"id":"ff-a","external_ref":"BD-001","status":"open","labels":["artifacts:none"],"dependencies":[]}"#,
        "\n",
        r#"{"id":"ff-b","external_ref":"BD-002","status":"closed","labels":["produces:FMT-X-1"],"dependencies":["#,
        r#"{"issue_id":"ff-b","depends_on_id":"ff-a","type":"blocks","metadata":"{\"kind\": \"technical\", \"by\": \"B3 review\"}"},"#,
        r#"{"issue_id":"ff-b","depends_on_id":"ff-c","type":"blocks","metadata":"{\"kind\":\"sequencing\"}"},"#,
        r#"{"issue_id":"ff-b","depends_on_id":"ff-wp","type":"parent-child","metadata":"{}"}]}"#,
        "\n",
        r#"{"id":"ff-c","status":"open","labels":[],"dependencies":[{"issue_id":"ff-c","depends_on_id":"ff-a","type":"blocks","metadata":""}]}"#,
        "\n"
    );
    let issues = parse_issues("t.jsonl", jsonl).expect("decodes");
    assert_eq!(issues.len(), 3);
    let kinds: Vec<Option<&str>> = issues[1].deps.iter().map(|d| d.kind.as_deref()).collect();
    assert_eq!(kinds, [Some("technical"), Some("sequencing"), None]);
    assert_eq!(issues[1].plan_id, "BD-002");
    assert_eq!(issues[2].deps[0].kind, None);
    let o = evaluate(&cat(), &issues, &[]);
    assert_eq!(
        (o.kinds["technical"], o.kinds["sequencing"], o.kinds["none"]),
        (1, 1, 1)
    );
    assert_eq!(o.sequencing, [("BD-002".to_owned(), "ff-c".to_owned())]);
    assert_eq!(o.undeclared_open, ["ff-c"]);
    assert!(
        parse_issues("t.jsonl", "{\"title\":\"x\"}\n").is_err(),
        "an issue needs an id"
    );
    assert_eq!(
        parse_issues("t.jsonl", "not json\n").map_err(|e| e.exit),
        Err(5)
    );
}

#[test]
fn parse_checks_reads_the_fixture_form() {
    let text = "[[check]]\nname = \"check-x\"\nbead = \"BD-007\"\nargv = [\"check-x\"]\nconsumes = [\"FMT-X-1\"]\n";
    let rows = parse_checks("t.toml", text.as_bytes()).expect("decodes");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (
            rows[0].bead.as_str(),
            rows[0].consumes.clone(),
            rows[0].produces.len()
        ),
        ("BD-007", vec!["FMT-X-1".to_owned()], 0)
    );
    let e = parse_checks(
        "t.toml",
        b"[[check]]\nname = \"x\"\nbead = \"BD-1\"\nowner = \"y\"\n",
    )
    .expect_err("unknown key");
    assert!(
        e.message.contains("unknown key `owner`") && e.exit == 8,
        "{e}"
    );
}

#[test]
fn check_table_ordered_by_bead() {
    let n: Vec<u32> = ci::CHECKS
        .iter()
        .map(|c| ci::bead_number(c.bead).expect("a BD id"))
        .collect();
    let mut sorted = n.clone();
    sorted.sort_unstable();
    assert_eq!(n, sorted);
    assert!(
        ci::CHECKS
            .iter()
            .any(|c| c.name == "check-artifacts" && c.bead == "BD-626")
    );
}

#[test]
fn real_catalogue_from_the_plan() {
    let parts = registries::load_parts(&repo()).expect("the plan parts load");
    let c = catalogue(&parts).expect("the real catalogue");
    for id in [
        "FMT-GATEREC-1",
        "FMT-STACK-1",
        "FMT-LAYERGRAPH-1",
        "FMT-CIRECEIPT-1",
        "FMT-VERBPLACE-1",
        "FMT-DRIFT-1",
    ] {
        assert!(c.fmt.contains(id), "{id}");
    }
    for stem in [
        "refusals",
        "hosts",
        "schedule",
        "capabilities",
        "sod_policy",
    ] {
        assert!(c.reg.contains(stem), "{stem}");
    }
    assert_eq!(
        c.reg_fmt.get("verbs").map(String::as_str),
        Some("FMT-VERBS-1")
    );
    assert_eq!(
        c.reg_fmt.get("layers").map(String::as_str),
        Some("FMT-LAYER-1")
    );
}

// Follow-up tasks have a tracker ID but no plan ID. They must declare their
// artifacts too, and cannot substitute for a missing member of the plan.
fn wp00_coverage(children: &[&Issue], outcome: &Outcome) -> Result<(), String> {
    let mut planned = Vec::new();
    for issue in children {
        if outcome.undeclared_open.iter().any(|id| id == issue.short()) {
            return Err(format!("{} is undeclared", issue.display()));
        }
        if !issue.plan_id.is_empty() {
            planned.push(issue.plan_id.as_str());
        }
    }
    planned.sort_unstable();
    let expected = (1..=29).chain([626, 627]).map(|n| format!("BD-{n:03}"));
    if !planned.iter().copied().eq(expected) {
        return Err(format!("unexpected WP-00 plan membership: {planned:?}"));
    }
    Ok(())
}

#[test]
fn wp00_followups_need_declarations_and_cannot_replace_plan_members() {
    let mut issues: Vec<_> = (1..=29)
        .chain([626, 627])
        .map(|n| open(&format!("BD-{n:03}"), &[NONE_LABEL], &[]))
        .collect();
    let mut extra = open("", &[NONE_LABEL], &[]);
    extra.id = "ff-wp-00-a5b.extra".into();
    issues.push(extra);
    let outcome = run(&issues);
    let mut children: Vec<_> = issues.iter().collect();
    assert_eq!(wp00_coverage(&children, &outcome), Ok(()));
    children.remove(0);
    assert!(wp00_coverage(&children, &outcome).is_err());
    children.push(children[0]);
    assert!(wp00_coverage(&children, &outcome).is_err());

    issues.last_mut().unwrap().labels.clear();
    let missing = run(&issues);
    assert_eq!(
        wp00_coverage(&issues.iter().collect::<Vec<_>>(), &missing),
        Err("ff-wp-00-a5b.extra is undeclared".into())
    );
}

#[test]
fn wp00_declarations_clean() {
    let export = tracker_export(&repo());
    let o = check(&repo(), Some(&export), None).expect("the real tracker checks");
    clean(&o);
    let text = fs::read_to_string(&export).expect("issues.jsonl");
    let issues = parse_issues(ISSUES, &text).expect("decodes");
    let wp00: Vec<&Issue> = issues
        .iter()
        .filter(|i| {
            i.deps
                .iter()
                .any(|d| d.dep_type == "parent-child" && d.on == "ff-wp-00-a5b")
        })
        .collect();
    wp00_coverage(&wp00, &o).unwrap();
    // The A01 fix holds on the real graph: the standalone gate recorder writes the records the exit and gate runs read,
    // and BD-021's FMT-CIRECEIPT-1 reaches its active consumer (moved from BD-023 to BD-029 under the 2026-12-02
    // 'record now, dsr later' owner ruling, and to BD-330 under the 2026-12-03 'Proceed on code' owner ruling).
    for (p, c) in [
        ("BD-007", "BD-009"),
        ("BD-007", "BD-029"),
        ("BD-004", "BD-002"),
    ] {
        assert!(
            o.impl_edges
                .iter()
                .any(|e| e.producer == p && e.consumer == c),
            "no impl edge {p} -> {c}"
        );
    }
    assert!(
        o.impl_edges
            .iter()
            .any(|e| e.producer == "BD-021" && matches!(e.consumer.as_str(), "BD-029" | "BD-330")),
        "no impl edge BD-021 -> BD-029|BD-330"
    );
}

/// Metamorphic: on a random DAG where a producer is not the consumer's ancestor (nor its descendant), the check
/// fails; adding the `blocks` edge consumer → producer makes it pass; removing that edge (the only path) fails again.
#[test]
fn property_blocks_edge_turns_failure_into_pass() {
    const SEED: u64 = 0x00FF_0626;
    let mut state = SEED;
    let mut trials = 0;
    for t in 0..300 {
        let n = 3 + (splitmix(&mut state) % 6) as usize;
        let plan = |k: usize| format!("BD-{}", 100 + k);
        let mut on: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, deps) in on.iter_mut().enumerate() {
            for j in 0..i {
                if splitmix(&mut state).is_multiple_of(3) {
                    deps.push(j);
                }
            }
        }
        let anc = |on: &[Vec<usize>], i: usize| ancestors(on, i);
        let pairs: Vec<(usize, usize)> = (0..n)
            .flat_map(|c| (0..n).map(move |p| (p, c)))
            .filter(|&(p, c)| p != c && !anc(&on, c).contains(&p) && !anc(&on, p).contains(&c))
            .collect();
        if pairs.is_empty() {
            continue;
        }
        let (p, c) = pairs[(splitmix(&mut state) % pairs.len() as u64) as usize];
        let build = |extra: bool| -> Vec<Issue> {
            (0..n)
                .map(|k| {
                    let mut deps: Vec<String> = on[k].iter().map(|j| plan(*j)).collect();
                    if extra && k == c {
                        deps.push(plan(p));
                    }
                    let label = if k == p {
                        "produces:FMT-X-1"
                    } else if k == c {
                        "consumes:FMT-X-1"
                    } else {
                        NONE_LABEL
                    };
                    let refs: Vec<&str> = deps.iter().map(String::as_str).collect();
                    open(&plan(k), &[label], &refs)
                })
                .collect()
        };
        let before = run(&build(false));
        let after = run(&build(true));
        let removed = run(&build(false));
        assert_eq!(
            before.failures.len(),
            1,
            "seed {SEED:#x} trial {t}: {:#?}",
            before.failures
        );
        assert!(
            after.failures.is_empty(),
            "seed {SEED:#x} trial {t}: {:#?}",
            after.failures
        );
        assert_eq!(
            removed.failures, before.failures,
            "seed {SEED:#x} trial {t}"
        );
        trials += 1;
    }
    assert!(
        trials >= 100,
        "only {trials} trials had a non-ancestor pair (seed {SEED:#x})"
    );
}
