use super::*;
use crate::gates::Milestone;
use std::sync::atomic::{AtomicU32, Ordering};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The M0 inventory, stated independently of the allowlist: 13 crate roots and the seven §31.6 boundaries.
const M0_PATHS: [&str; 20] = [
    "crates/fforest-claim/CONTRACT.md",
    "crates/fforest-cli/CONTRACT.md",
    "crates/fforest-core/CONTRACT.md",
    "crates/fforest-core/src/authz/CONTRACT.md",
    "crates/fforest-growth/CONTRACT.md",
    "crates/fforest-growth/src/cards/CONTRACT.md",
    "crates/fforest-growth/src/inventory/CONTRACT.md",
    "crates/fforest-gym/CONTRACT.md",
    "crates/fforest-gym/src/arena/CONTRACT.md",
    "crates/fforest-landbase/CONTRACT.md",
    "crates/fforest-ledger/CONTRACT.md",
    "crates/fforest-market/CONTRACT.md",
    "crates/fforest-market/src/regime/CONTRACT.md",
    "crates/fforest-market/src/value/CONTRACT.md",
    "crates/fforest-market/src/woodflow/CONTRACT.md",
    "crates/fforest-runtime/CONTRACT.md",
    "crates/fforest-verify/CONTRACT.md",
    "crates/xtask/CONTRACT.md",
    "ingest/crates/fforest-geo/CONTRACT.md",
    "ingest/crates/fforest-ingest/CONTRACT.md",
];

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A temp-dir copy of the clean tree as the check reads it (allowlist, refusals, template, the 20 contracts),
/// leaving out `except`.
fn tree(tag: &str, except: &[&str]) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ffcontract-{tag}-{}-{nanos}-{n}",
        std::process::id()
    ));
    let files = [
        allowlist::ALLOWLIST_TOML,
        refusals::REGISTRY,
        crate::lifts::REGISTRY,
        crate::verbs::REGISTRY,
        TEMPLATE,
    ]
    .into_iter()
    .chain(M0_PATHS);
    for rel in files.filter(|f| !except.contains(f)) {
        let to = root.join(rel);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(repo().join(rel), to).unwrap();
    }
    root
}

fn edit(root: &Path, rel: &str, f: impl FnOnce(String) -> String) {
    let p = root.join(rel);
    let text = fs::read_to_string(&p).unwrap();
    fs::write(&p, f(text)).unwrap();
}

fn lines(root: &Path) -> Vec<String> {
    check(root)
        .unwrap()
        .refusals
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Exactly one refusal, a 525 containing every needle.
fn one_525(root: &Path, needles: &[&str]) {
    let r = lines(root);
    assert_eq!(r.len(), 1, "{r:?}");
    assert!(
        r[0].starts_with("FFOREST-REF-525 ContractIncomplete: "),
        "{}",
        r[0]
    );
    for n in needles {
        assert!(r[0].contains(n), "{n} not in {}", r[0]);
    }
}

fn nine(order: &[usize]) -> String {
    let mut s = String::from("# t\n\n");
    for &i in order {
        s.push_str(&format!("## {}\n\nbody\n\n", HEADINGS[i]));
    }
    s
}

fn refusal_sources() -> Vec<Box<dyn CitationSource>> {
    sources(&repo()).unwrap()
}

#[test]
fn clean_inventory_exits_0() {
    let root = tree("clean", &[]);
    let o = check(&root).unwrap();
    assert_eq!(o.refusals, Vec::new());
    assert_eq!(o.inventory, M0_PATHS.map(str::to_owned).to_vec());
    assert_eq!(o.checked.len(), 21, "the 20 contracts and the template");
    // The committed tree itself.
    let o = check(&repo()).unwrap();
    assert!(o.refusals.is_empty(), "{:?}", o.refusals);
    assert_eq!(o.inventory.len(), 20);
}

#[test]
fn missing_boundary_file_refuses_525() {
    let root = tree(
        "missingboundary",
        &["crates/fforest-market/src/regime/CONTRACT.md"],
    );
    one_525(
        &root,
        &["crates/fforest-market/src/regime/CONTRACT.md: missing contract"],
    );
}

#[test]
fn missing_heading_refuses_525() {
    let root = tree("missingheading", &[]);
    edit(&root, "crates/fforest-claim/CONTRACT.md", |t| {
        t.replace("## No claims\n", "")
    });
    one_525(
        &root,
        &[
            "crates/fforest-claim/CONTRACT.md",
            "missing heading `## No claims`",
        ],
    );
}

#[test]
fn duplicate_heading_refuses_525() {
    let root = tree("dupheading", &[]);
    edit(&root, "crates/fforest-gym/src/arena/CONTRACT.md", |t| {
        t + "\n## Refusals\n\nagain\n"
    });
    let r = lines(&root);
    assert!(
        r.iter().any(|l| l
            .contains("crates/fforest-gym/src/arena/CONTRACT.md: duplicate heading `## Refusals`")),
        "{r:?}"
    );
    assert!(r.iter().all(|l| l.starts_with("FFOREST-REF-525 ")
        && l.contains("crates/fforest-gym/src/arena/CONTRACT.md")));
}

#[test]
fn reordered_heading_refuses_525() {
    let root = tree("reordered", &[]);
    edit(&root, "crates/xtask/CONTRACT.md", |t| {
        t.replace("## Refusals\n", "## TMP\n")
            .replace("## No claims\n", "## Refusals\n")
            .replace("## TMP\n", "## No claims\n")
    });
    one_525(&root, &["crates/xtask/CONTRACT.md: headings out of order"]);
}

#[test]
fn extra_level2_heading_refuses_525() {
    let root = tree("extra", &[]);
    edit(&root, "crates/fforest-core/CONTRACT.md", |t| {
        t + "\n## Notes\n\nfree text\n"
    });
    one_525(
        &root,
        &[
            "crates/fforest-core/CONTRACT.md:",
            "`## Notes` is not one of the nine contract headings",
        ],
    );
}

#[test]
fn dangling_refusal_citation_refuses_525() {
    let root = tree("dangling", &[]);
    edit(&root, "crates/fforest-ledger/CONTRACT.md", |t| {
        t.replace(
            "## Refusals\n\n",
            "## Refusals\n\nFFOREST-REF-999 at x.\n\n",
        )
    });
    one_525(
        &root,
        &[
            "crates/fforest-ledger/CONTRACT.md:",
            "dangling refusal citation `FFOREST-REF-999`",
        ],
    );
}

#[test]
fn known_refusal_citation_passes() {
    let root = tree("known", &[]);
    edit(&root, "crates/fforest-ledger/CONTRACT.md", |t| {
        t.replace(
            "## Refusals\n\n",
            "## Refusals\n\nFFOREST-REF-525 exit 8.\n\n",
        )
    });
    assert_eq!(lines(&root), Vec::<String>::new());
    // A four-digit tail is not a known code.
    edit(&root, "crates/fforest-ledger/CONTRACT.md", |t| {
        t.replace("FFOREST-REF-525 exit", "FFOREST-REF-5250 exit")
    });
    one_525(&root, &["dangling refusal citation `FFOREST-REF-5250`"]);
}

#[test]
fn level3_headings_ignored() {
    let root = tree("level3", &[]);
    edit(&root, "crates/fforest-cli/CONTRACT.md", |t| {
        t.replace(
            "## Refusals\n\n",
            "## Refusals\n\n### By exit code\n\n#### Detail\n\n",
        )
    });
    assert_eq!(lines(&root), Vec::<String>::new());
    // A `## ` line inside a fenced block is code, not a heading.
    edit(&root, "crates/fforest-cli/CONTRACT.md", |t| {
        t + "\n```md\n## Notes\n```\n"
    });
    assert_eq!(lines(&root), Vec::<String>::new());
}

#[test]
fn inventory_is_active_row() {
    let bytes = fs::read(repo().join(allowlist::ALLOWLIST_TOML)).unwrap();
    let mut file = allowlist::parse_allowlist("t", &bytes).unwrap();
    assert_eq!(
        inventory(&file).unwrap(),
        M0_PATHS.map(str::to_owned).to_vec()
    );
    // fforest-growth::cards on the M1 row only: not in the M0 inventory.
    let row0 = file
        .rows
        .iter_mut()
        .find(|r| r.milestone == Milestone::M0)
        .unwrap();
    row0.boundaries.retain(|b| b != "fforest-growth::cards");
    assert!(
        file.row(Milestone::M1)
            .unwrap()
            .boundaries
            .contains(&"fforest-growth::cards".to_owned())
    );
    let inv = inventory(&file).unwrap();
    assert_eq!(inv.len(), 19);
    assert!(!inv.contains(&"crates/fforest-growth/src/cards/CONTRACT.md".to_owned()));
    // Removing fforest-gym::arena from the M0 row removes its path.
    let row0 = file
        .rows
        .iter_mut()
        .find(|r| r.milestone == Milestone::M0)
        .unwrap();
    row0.boundaries.retain(|b| b != "fforest-gym::arena");
    let inv = inventory(&file).unwrap();
    assert_eq!(inv.len(), 18);
    assert!(!inv.contains(&"crates/fforest-gym/src/arena/CONTRACT.md".to_owned()));
    // The active row decides: at M2 the boundaries are the M2 row's.
    file.active = Milestone::M2;
    let inv = inventory(&file).unwrap();
    assert!(inv.contains(&"crates/fforest-gym/src/arena/CONTRACT.md".to_owned()));
    assert!(!inv.contains(&"crates/fforest-growth/src/cards/CONTRACT.md".to_owned()));
    assert!(inv.contains(&"crates/fforest-cards/CONTRACT.md".to_owned()));
}

#[test]
fn boundary_from_row_missing_refuses_525() {
    let root = tree("rowboundary", &[]);
    let path = root.join(allowlist::ALLOWLIST_TOML);
    let mut file = allowlist::parse_allowlist("t", &fs::read(&path).unwrap()).unwrap();
    let row0 = file
        .rows
        .iter_mut()
        .find(|r| r.milestone == Milestone::M0)
        .unwrap();
    row0.boundaries.push("fforest-core::ids".to_owned());
    row0.boundaries.sort();
    fs::write(&path, allowlist::to_toml(&file)).unwrap();
    one_525(
        &root,
        &["crates/fforest-core/src/ids/CONTRACT.md: missing contract"],
    );
}

#[test]
fn citation_sources_registered() {
    let s = refusal_sources();
    let kinds: Vec<&str> = s.iter().map(|x| x.kind()).collect();
    assert_eq!(
        kinds,
        ["refusal", "lift", "verb"],
        "BD-003 refusal codes, BD-017 lift ids, BD-018 verb names"
    );
    let root = tree("othersources", &[]);
    edit(&root, "crates/fforest-verify/CONTRACT.md", |t| {
        t + "\nLift L-99 and analogue A-42; verb `fforest no such verb --x`.\n"
    });
    let n = fs::read_to_string(root.join("crates/fforest-verify/CONTRACT.md"))
        .unwrap()
        .lines()
        .count();
    // dangling_lift_citation_refuses_525, dangling_analogue_citation_refuses_525 and (BD-018) a dangling verb.
    assert_eq!(
        lines(&root),
        [
            format!(
                "FFOREST-REF-525 ContractIncomplete: crates/fforest-verify/CONTRACT.md:{n}: dangling lift citation `L-99`"
            ),
            format!(
                "FFOREST-REF-525 ContractIncomplete: crates/fforest-verify/CONTRACT.md:{n}: dangling lift citation `A-42`"
            ),
            format!(
                "FFOREST-REF-525 ContractIncomplete: crates/fforest-verify/CONTRACT.md:{n}: dangling verb citation `fforest no such verb --x`"
            ),
        ]
    );
}

#[test]
fn known_lift_and_analogue_citations_pass() {
    let root = tree("knownlifts", &[]);
    edit(&root, "crates/fforest-verify/CONTRACT.md", |t| {
        t + "\nLift L-08; analogues A-01 and A-05 (GATE-A-01 and XL-08 are not citations).\n"
    });
    assert_eq!(lines(&root), Vec::<String>::new());
}

#[test]
fn template_has_nine_headings() {
    let text = fs::read_to_string(repo().join(TEMPLATE)).unwrap();
    let hs: Vec<String> = headings(&text).into_iter().map(|h| h.text).collect();
    assert_eq!(hs, HEADINGS.map(str::to_owned).to_vec());
    assert_eq!(check_text(TEMPLATE, &text, &refusal_sources()), Vec::new());
    // Every section carries a one-line instruction.
    let c = parse_text(&text, &refusal_sources());
    assert_eq!(c.sections.len(), 9);
    for (h, body) in &c.sections {
        assert_eq!(body.lines().count(), 1, "{}: {body:?}", h.text);
    }
}

#[test]
fn parse_reads_sections_and_citations() {
    let text = "# t\n\n## Purpose, layer, closure and unlock\n\nOwns x.\n\n## Refusals\n\nFFOREST-REF-523 and FFOREST-REF-525.\n";
    let c = parse_text(text, &refusal_sources());
    assert_eq!(c.sections.len(), 2);
    assert_eq!(
        (
            c.sections[1].0.text.as_str(),
            c.sections[1].0.line,
            c.sections[1].1.as_str()
        ),
        ("Refusals", 7, "FFOREST-REF-523 and FFOREST-REF-525.")
    );
    let tokens: Vec<(&str, u32)> = c
        .citations
        .iter()
        .map(|x| (x.token.as_str(), x.line))
        .collect();
    assert_eq!(tokens, [("FFOREST-REF-523", 9), ("FFOREST-REF-525", 9)]);
    let p = tree("parse", &[]).join("crates/xtask/CONTRACT.md");
    assert_eq!(parse(&p, &refusal_sources()).unwrap().sections.len(), 9);
}

/// For any permutation of the nine headings other than the identity the check refuses 525; the identity passes.
/// All 36 transpositions plus 2,000 pseudo-random permutations.
#[test]
fn property_any_non_identity_permutation_refuses() {
    let src = refusal_sources();
    let id: Vec<usize> = (0..9).collect();
    assert_eq!(check_text("t", &nine(&id), &src), Vec::new());
    let mut perms = Vec::new();
    for i in 0..9 {
        for j in i + 1..9 {
            let mut p = id.clone();
            p.swap(i, j);
            perms.push(p);
        }
    }
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..2000 {
        let mut p = id.clone();
        for k in (1..9).rev() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            p.swap(k, (state % (k as u64 + 1)) as usize);
        }
        perms.push(p);
    }
    for p in perms {
        let r = check_text("t", &nine(&p), &src);
        if p == id {
            assert!(r.is_empty());
        } else {
            assert!(!r.is_empty(), "{p:?}");
            assert!(r.iter().all(|e| e.code == Some(525)), "{p:?}");
        }
    }
}

// ------------------------------------------------------------------------------------------------ gate measure (BD-025)

/// A control run in-process: the scratch copy checked as the binary would, printed text and exit included.
fn in_process(scratch: &Path, args: &[String]) -> Result<controls::Output, String> {
    assert!(args.is_empty(), "{args:?}");
    let (code, out, err) = report(&check(scratch));
    Ok(controls::Output {
        exit: i32::from(code),
        stdout: out.into_bytes(),
        stderr: err.into_bytes(),
    })
}

fn no_controls(_: &Path, _: &[String]) -> Result<controls::Output, String> {
    panic!("no control runs without fixtures")
}

fn owned3(items: &[(&str, &str, bool)]) -> Vec<(String, String, bool)> {
    items
        .iter()
        .map(|(a, b, c)| ((*a).to_owned(), (*b).to_owned(), *c))
        .collect()
}

fn thresholds() -> Vec<(String, String)> {
    vec![
        ("missing_headings".to_owned(), "0".to_owned()),
        ("dangling_citations".to_owned(), "0".to_owned()),
    ]
}

#[test]
fn gate_measure_clean_counts() {
    let doc = gate_measure(&tree("measure-clean", &[]), "M0", &[], &no_controls).unwrap();
    assert_eq!(
        doc.results,
        owned3(&[
            ("contracts", "20", true),
            ("missing_headings", "0", true),
            ("dangling_citations", "0", true),
        ])
    );
    assert_eq!(doc.thresholds, thresholds());
    let mut inputs: Vec<String> = [
        allowlist::ALLOWLIST_TOML,
        refusals::REGISTRY,
        crate::verbs::REGISTRY,
        crate::lifts::REGISTRY,
    ]
    .into_iter()
    .chain(M0_PATHS)
    .map(str::to_owned)
    .collect();
    inputs.sort();
    assert_eq!(doc.inputs, inputs);
    assert!(doc.controls.is_empty());
    assert_eq!((doc.n, doc.n_eff, doc.synthetic), (1, None, false));
    // Each defect moves its own count: an absent inventory contract, a dropped heading and two unknown codes.
    let root = tree(
        "measure-defects",
        &["crates/fforest-market/src/value/CONTRACT.md"],
    );
    edit(&root, "crates/fforest-market/src/regime/CONTRACT.md", |t| {
        t.replacen("## No claims\n", "", 1)
    });
    edit(&root, "crates/fforest-core/src/authz/CONTRACT.md", |t| {
        t.replacen(
            "## Refusals\n",
            "## Refusals\n\nFFOREST-REF-999 and FFOREST-REF-998.\n",
            1,
        )
    });
    let doc = gate_measure(&root, "M0", &[], &no_controls).unwrap();
    assert_eq!(
        doc.results,
        owned3(&[
            ("contracts", "19", false),
            ("missing_headings", "1", false),
            ("dangling_citations", "2", false),
        ])
    );
    assert!(
        !doc.inputs
            .contains(&"crates/fforest-market/src/value/CONTRACT.md".to_owned())
    );
    assert_eq!(
        gates::base_verdict(8, &doc.controls, &doc.results),
        gates::Verdict::Fail
    );
    let err = gate_measure(&root, "M9", &[], &no_controls).unwrap_err();
    assert!(err.message.contains("`M9` is not a milestone"), "{err}");
}

#[test]
fn gate_measure_controls_in_order() {
    let doc = gate_measure(&repo(), "M0", &GATE_CONTROLS, &in_process).unwrap();
    let got: Vec<(&str, i64, Option<i64>, i64)> = doc
        .controls
        .iter()
        .map(|c| (c.fixture.as_str(), c.expected, c.observed, c.exit))
        .collect();
    assert_eq!(
        got,
        [
            ("contract-missing-heading", 525, Some(525), 8),
            ("contract-unknown-refusal", 525, Some(525), 8),
        ]
    );
    assert_ne!(doc.controls[0].digest, doc.controls[1].digest);
    let clean = gate_measure(&tree("measure-verdict", &[]), "M0", &[], &no_controls).unwrap();
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &clean.results),
        gates::Verdict::Pass
    );
    // Metamorphic: a second run of a control over the same tree observes the same output, digest included.
    let again = gate_measure(&repo(), "M0", &["contract-unknown-refusal"], &in_process).unwrap();
    assert_eq!(again.controls, doc.controls[1..]);
    // A fixture that is not a check-contracts 525 fixture is refused, not recorded.
    let err = gate_measure(&repo(), "M0", &["early-carbon"], &in_process).unwrap_err();
    assert!(
        err.message.contains("not a check-contracts control"),
        "{err}"
    );
    let err = gate_measure(&repo(), "M0", &["no-such-fixture"], &in_process).unwrap_err();
    assert!(err.message.contains("no such planted fixture"), "{err}");
}

#[test]
fn gate_measure_control_wrong_code_fails_record() {
    // A control whose run refuses the planted item with 528, not 525, makes the record Fail.
    let wrong = |_: &Path, _: &[String]| -> Result<controls::Output, String> {
        Ok(controls::Output {
            exit: 8,
            stdout: Vec::new(),
            stderr: b"FFOREST-REF-528 RegistryCitationMissing: \
                      crates/fforest-market/src/regime/CONTRACT.md: missing heading `## No claims`\n"
                .to_vec(),
        })
    };
    let doc = gate_measure(&repo(), "M0", &["contract-missing-heading"], &wrong).unwrap();
    assert_eq!(
        (doc.controls[0].expected, doc.controls[0].observed),
        (525, Some(528))
    );
    let clean = gate_measure(&tree("measure-wrong", &[]), "M0", &[], &no_controls).unwrap();
    assert!(clean.results.iter().all(|r| r.2), "{:?}", clean.results);
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &clean.results),
        gates::Verdict::Fail
    );
    // A control whose run exits 0 observes null and fails the record too.
    let silent = |_: &Path, _: &[String]| -> Result<controls::Output, String> {
        Ok(controls::Output {
            exit: 0,
            stdout: b"check-contracts: ok: 20 inventory contracts, 20 contracts checked\n".to_vec(),
            stderr: Vec::new(),
        })
    };
    let doc = gate_measure(&repo(), "M0", &["contract-unknown-refusal"], &silent).unwrap();
    assert_eq!(doc.controls[0].observed, None);
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &clean.results),
        gates::Verdict::Fail
    );
}

#[test]
fn gate_measure_inventory_from_active_row() {
    // An extra boundary on the active row raises the inventory to 21: `contracts` stays 20 and is not met, and the
    // check refuses the missing contract.
    let root = tree("measure-row", &[]);
    let path = root.join(allowlist::ALLOWLIST_TOML);
    let mut file = allowlist::parse_allowlist("t", &fs::read(&path).unwrap()).unwrap();
    let row0 = file
        .rows
        .iter_mut()
        .find(|r| r.milestone == Milestone::M0)
        .unwrap();
    row0.boundaries.push("fforest-core::ids".to_owned());
    row0.boundaries.sort();
    fs::write(&path, allowlist::to_toml(&file)).unwrap();
    assert_eq!(inventory(&file).unwrap().len(), 21);
    let doc = gate_measure(&root, "M0", &[], &no_controls).unwrap();
    assert_eq!(
        doc.results[0],
        ("contracts".to_owned(), "20".to_owned(), false)
    );
    let (code, _, err) = report(&check(&root));
    assert_eq!(code, 8);
    assert!(
        err.contains("crates/fforest-core/src/ids/CONTRACT.md: missing contract"),
        "{err}"
    );
}

#[test]
fn gate_measure_doc_is_p8_canonical() {
    let mut doc = gate_measure(&tree("measure-p8", &[]), "M0", &[], &no_controls).unwrap();
    doc.controls = vec![
        gates::Control {
            fixture: "contract-missing-heading".to_owned(),
            expected: 525,
            observed: Some(525),
            exit: 8,
            digest: [7; 32],
        },
        gates::Control {
            fixture: "contract-unknown-refusal".to_owned(),
            expected: 525,
            observed: None,
            exit: 0,
            digest: [9; 32],
        },
    ];
    let bytes = gates::encode_measure_doc(&doc);
    let value = crate::p8::decode(&bytes).unwrap();
    assert_eq!(crate::p8::encode(&value).unwrap(), bytes, "canonical P-8");
    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "controls",
            "inputs",
            "n",
            "n_eff",
            "results",
            "synthetic",
            "thresholds"
        ]
    );
    assert_eq!(gates::parse_measure_doc(&bytes).unwrap(), doc);
    let text = String::from_utf8(bytes).unwrap();
    for needle in [
        "[\"contract-missing-heading\",525,525,8,\"0707",
        "[\"contract-unknown-refusal\",525,null,0,\"0909",
        "\"thresholds\":[[\"missing_headings\",\"0\"],[\"dangling_citations\",\"0\"]]",
        "\"results\":[[\"contracts\",\"20\",true],[\"missing_headings\",\"0\",true],[\"dangling_citations\",\"0\",true]]",
    ] {
        assert!(text.contains(needle), "{needle} not in {text}");
    }
}

#[test]
fn report_prints_what_check_command_printed() {
    // The ok line and the refusal lines are the pre-BD-025 output, byte for byte.
    let root = tree("report", &[]);
    assert_eq!(
        report(&check(&root)),
        (
            0,
            "check-contracts: ok: 20 inventory contracts, 21 contracts checked\n".to_owned(),
            String::new()
        )
    );
    edit(&root, "crates/fforest-market/src/regime/CONTRACT.md", |t| {
        t.replacen("## No claims\n", "", 1)
    });
    let (code, out, err) = report(&check(&root));
    assert_eq!((code, out.as_str()), (8, ""));
    assert_eq!(
        err,
        "FFOREST-REF-525 ContractIncomplete: crates/fforest-market/src/regime/CONTRACT.md: missing heading \
         `## No claims`\n"
    );
}
