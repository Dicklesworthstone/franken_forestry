//! `xtask::registries` tests. Most mutate the inputs loaded from the committed tree in memory; [`evaluate`] is pure
//! over [`Inputs`], so this is the temp-copy edit without the copy. `clean_tree_exits_0` also runs [`check`] on the
//! tree itself, and `e2e/check_registries.sh` runs the binary over planted temp copies.

use super::*;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn inputs() -> Inputs {
    load(&repo()).expect("the committed tree loads")
}

fn lines(o: &Outcome) -> Vec<String> {
    o.refusals.iter().map(ToString::to_string).collect()
}

/// Some 528 line contains every needle.
fn has_528(o: &Outcome, needles: &[&str]) {
    let l = lines(o);
    assert!(
        l.iter().any(
            |x| x.starts_with("FFOREST-REF-528 RegistryCitationMissing: ")
                && needles.iter().all(|n| x.contains(n))
        ),
        "no 528 line with {needles:?} in {l:#?}"
    );
    assert!(
        o.refusals
            .iter()
            .all(|r| (r.code, r.exit()) == (Some(528), 8))
    );
}

fn clean(o: &Outcome) {
    assert_eq!(lines(o), Vec::<String>::new());
}

/// Apply `f` to every line of section `key` (and its subsections) in the parts.
fn edit_section(inp: &mut Inputs, key: &str, f: impl Fn(&str) -> String) {
    let secs = sections(&inp.parts);
    let mut by_part: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
    for s in spans(&secs, key) {
        by_part.entry(s.part).or_default().push((s.start, s.end));
    }
    assert!(!by_part.is_empty(), "no section {key}");
    for (p, ranges) in by_part {
        let doc = &mut inp.parts[p];
        let mut ls: Vec<String> = doc.text.lines().map(str::to_owned).collect();
        for (i, l) in ls.iter_mut().enumerate() {
            if ranges.iter().any(|(a, b)| (*a..*b).contains(&i)) {
                *l = f(l);
            }
        }
        doc.text = ls.join("\n") + "\n";
    }
}

fn root_edit(inp: &mut Inputs, old: &str, new: &str) {
    assert_eq!(
        inp.root_plan.text.matches(old).count(),
        1,
        "`{old}` must occur once in the root plan"
    );
    inp.root_plan.text = inp.root_plan.text.replacen(old, new, 1);
}

/// Every path the allowlist rows list, as if present (so a test isolates one absent path).
fn all_listed(inp: &Inputs) -> BTreeSet<String> {
    inp.allow
        .rows
        .iter()
        .flat_map(|r| r.registries.iter().cloned())
        .collect()
}

/// The first `| <prefix>` row inside the root-plan region that `marker` fills.
fn gen_row(inp: &Inputs, marker: &str, prefix: &str) -> String {
    let (_, region) = gen_region(&inp.parts, &inp.root_plan.text, marker).unwrap();
    let row = format!("| {prefix}");
    region
        .iter()
        .find(|l| l.starts_with(&row))
        .unwrap()
        .to_string()
}

#[test]
fn clean_tree_exits_0() {
    let o = evaluate(&inputs());
    clean(&o);
    assert!(o.h1_rows >= 50, "{}", o.h1_rows);
    assert!(o.register_lines > 1000, "{}", o.register_lines);
    let o2 = check(&repo()).unwrap();
    assert_eq!(o, o2);
}

#[test]
fn plan_row_without_registry_row_exits_8() {
    let mut inp = inputs();
    let header = "| Code | Name and condition | Exit | § |\n|---|---|---|---|\n";
    root_edit(
        &mut inp,
        header,
        &format!("{header}| FFOREST-REF-599 | PlantedRow: no registry row | 8 | 30.9 |\n"),
    );
    has_528(
        &evaluate(&inp),
        &["registries/refusals.toml against App. I", "FFOREST-REF-599"],
    );
}

#[test]
fn registry_row_without_catalogue_row_exits_8() {
    let mut inp = inputs();
    let mut row = inp.refusals.refusals[0].clone();
    row.code = 599;
    row.name = "PlantedRow".to_owned();
    inp.refusals.refusals.push(row);
    has_528(
        &evaluate(&inp),
        &[
            "registries/refusals.toml against App. I",
            "FFOREST-REF-599: the row is not in App. I",
        ],
    );
}

#[test]
fn h1_row_without_owner_citation_exits_8() {
    let mut inp = inputs();
    edit_section(&mut inp, "31.5", |l| {
        l.replace("registries/layers.toml", "the layer registry")
    });
    has_528(
        &evaluate(&inp),
        &["`registries/layers.toml` is not cited in its owner section §31.5"],
    );
}

#[test]
fn uncatalogued_literal_path_exits_8() {
    let mut inp = inputs();
    inp.contracts.push(Doc {
        file: "crates/fforest-core/CONTRACT.md".to_owned(),
        text: "# x\n\n## Refusals\n\nreads `registries/unknown.toml`\n".to_owned(),
    });
    has_528(
        &evaluate(&inp),
        &["crates/fforest-core/CONTRACT.md:5: `registries/unknown.toml` has no App. H.1 row"],
    );
}

#[test]
fn uncited_registry_file_exits_8() {
    let mut inp = inputs();
    inp.registry_files.push("registries/stray.toml".to_owned());
    has_528(
        &evaluate(&inp),
        &["`registries/stray.toml` exists but has no App. H.1 row"],
    );
}

#[test]
fn owner_cell_parsing() {
    let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(owner_cell("§31.8, BD-004"), (s(&["31.8"]), s(&["BD-004"])));
    assert_eq!(owner_cell("§11, App. I"), (s(&["11", "App. I"]), s(&[])));
    assert_eq!(owner_cell("§33, §24"), (s(&["33", "24"]), s(&[])));
    assert_eq!(
        owner_cell("§36.1, BD-007/540"),
        (s(&["36.1"]), s(&["BD-007/540"]))
    );
    assert_eq!(owner_cell("§32/§34"), (s(&["32", "34"]), s(&[])));
    assert_eq!(owner_cell("App. H.2"), (s(&["App. H.2"]), s(&[])));
    assert_eq!(owner_cell("ADR-SCOPE-05, BD-007"), (s(&[]), s(&["BD-007"])));
    assert_eq!(
        owner_cell("§31.10, ADR-SCOPE-05, BD-007"),
        (s(&["31.10"]), s(&["BD-007"]))
    );
    for (h, k) in [
        ("## 36. Gate register", Some("36")),
        ("### 31.5 Layers and dependency law (DESIGN)", Some("31.5")),
        ("## 0.6 Decision register (ADR index)", Some("0.6")),
        (
            "## Appendix H. Registries and persisted formats",
            Some("App. H"),
        ),
        ("## Appendix E · Public-data catalog", Some("App. E")),
        ("### H.1 Registries", Some("App. H.1")),
        ("# PART II — THE EPISTEMIC CORE", None),
        ("# registries/mill_events.toml (a TOML comment)", None),
    ] {
        assert_eq!(heading_key(h).as_deref(), k, "{h}");
    }
}

#[test]
fn whole_section_reference_covers_subsections() {
    let parts = vec![Doc {
        file: "p.md".to_owned(),
        text: "## 11. Guards\n\nintro\n\n### 11.4 Codes\n\nsee `registries/x.toml`\n\n```toml\n# registries/y.toml\n\
               # a comment, not a heading\n```\n\n## 11.7 Flat sibling\n\n`registries/z.toml`\n\n## 12. Next\n\nnone\n"
            .to_owned(),
    }];
    let secs = sections(&parts);
    let t11 = section_text(&parts, &secs, "11").unwrap();
    assert!(
        t11.contains("registries/x.toml")
            && t11.contains("registries/y.toml")
            && t11.contains("registries/z.toml")
    );
    assert!(
        !section_text(&parts, &secs, "12")
            .unwrap()
            .contains("registries/")
    );
    assert!(
        section_text(&parts, &secs, "11.4")
            .unwrap()
            .contains("registries/y.toml"),
        "a fenced `#` is not a heading"
    );
    assert!(section_text(&parts, &secs, "13").is_none());
}

#[test]
fn fa_tables_not_flagged() {
    assert!(
        literal_paths(
            "franken_accounting/registries/sod_policy.toml and registries/exit_codes.toml"
        )
        .is_empty()
    );
    assert!(literal_paths("`registries/rounding_laws.toml`").is_empty());
    assert_eq!(
        literal_paths("`registries/sod_policy.toml`, registries/*.toml"),
        ["registries/sod_policy.toml"]
    );
    let mut inp = inputs();
    inp.contracts.push(Doc {
        file: "x/CONTRACT.md".to_owned(),
        text:
            "FA's franken_accounting/registries/exit_codes.toml and registries/rounding_laws.toml\n"
                .to_owned(),
    });
    clean(&evaluate(&inp));
}

#[test]
fn active_m0_due_path_absent_passes() {
    let mut inp = inputs();
    let p = inp.allow.row(Milestone::M0).unwrap().registries[0].clone();
    inp.existing = all_listed(&inp);
    inp.existing.remove(&p);
    inp.registry_files.retain(|f| *f != p);
    clean(&evaluate(&inp));
}

#[test]
fn active_m1_m0_path_absent_exits_528() {
    let mut inp = inputs();
    let p = inp.allow.row(Milestone::M0).unwrap().registries[0].clone();
    inp.existing = all_listed(&inp);
    inp.existing.remove(&p);
    inp.registry_files.retain(|f| *f != p);
    inp.allow.active = Milestone::M1;
    has_528(
        &evaluate(&inp),
        &[&format!("`{p}` is due by M0"), "active M1"],
    );
}

#[test]
fn existing_unlisted_file_needs_h1_row() {
    let mut inp = inputs();
    // A catalogued path that no allowlist row lists yet may exist; it needs only its H.1 row and citation.
    let listed = all_listed(&inp);
    let secs = sections(&inp.parts);
    let unlisted = h1_rows(&inp.parts, &secs)
        .unwrap()
        .into_iter()
        .map(|r| r.path)
        .find(|p| {
            p.starts_with("registries/") && !listed.contains(p) && !inp.registry_files.contains(p)
        });
    if let Some(p) = unlisted {
        inp.registry_files.push(p);
        clean(&evaluate(&inp));
    }
    inp.registry_files
        .push("registries/unlisted_extra.toml".to_owned());
    has_528(
        &evaluate(&inp),
        &["`registries/unlisted_extra.toml` exists but has no App. H.1 row"],
    );
}

#[test]
fn gen_table_stale_exits_528() {
    let mut inp = inputs();
    let row = gen_row(&inp, "GEN:GATES", "GATE-REG-01 ");
    let stale = row.replacen(
        "both-direction CI check",
        "both-direction CI check, edited",
        1,
    );
    root_edit(&mut inp, &row, &stale);
    has_528(
        &evaluate(&inp),
        &[
            "GEN:GATES: `GATE-REG-01` differs between COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md",
            "planning/plan_parts/",
        ],
    );
}

#[test]
fn part_register_line_missing_from_root_exits_528() {
    let mut inp = inputs();
    let row = gen_row(&inp, "GEN:GATES", "GATE-REG-01 ");
    root_edit(&mut inp, &format!("{row}\n"), "");
    has_528(
        &evaluate(&inp),
        &[
            "GEN:GATES: `GATE-REG-01` is in the part registers",
            "has no row in",
        ],
    );
}

#[test]
fn one_case_per_gen_table() {
    // ADR and OPEN are generated indexes; the four tables are compared cell by cell.
    let mut inp = inputs();
    root_edit(&mut inp, "§6.1 ADR-NAME-01; ", "");
    has_528(
        &evaluate(&inp),
        &["GEN:ADR: `ADR-NAME-01` (§6.1) is in the part registers"],
    );
    let mut inp = inputs();
    root_edit(
        &mut inp,
        "§1.4 OPEN-THESIS-1, OPEN-THESIS-2;",
        "§1.4 OPEN-THESIS-1, OPEN-THESIS-2, OPEN-THESIS-9;",
    );
    has_528(
        &evaluate(&inp),
        &["GEN:OPEN: `OPEN-THESIS-9` (§1.4) is in COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md"],
    );
    for (marker, prefix) in [
        ("GEN:GATES", "GATE-"),
        ("GEN:KILLS", "KILL-"),
        ("GEN:FMT", "FMT-"),
        ("GEN:REFUSALS", "FFOREST-REF-"),
    ] {
        let mut inp = inputs();
        let row = gen_row(&inp, marker, prefix);
        let mut c = cells(&row);
        let id = c[0].clone();
        c[1].push_str(" STALE");
        root_edit(&mut inp, &row, &format!("| {} |", c.join(" | ")));
        has_528(
            &evaluate(&inp),
            &[&format!("{marker}: `{id}` differs between")],
        );
    }
}

#[test]
fn bead_tables_not_checked() {
    let mut inp = inputs();
    let row = gen_row(&inp, "GEN:WP-TABLE", "WP-00 ");
    root_edit(
        &mut inp,
        &row,
        &row.replacen("Workspace", "Workspace (edited)", 1),
    );
    clean(&evaluate(&inp));
}

#[test]
fn gates_row_not_in_register_exits_528() {
    let mut inp = inputs();
    inp.gate_rows.push("GATE-STRAY-01".to_owned());
    has_528(
        &evaluate(&inp),
        &["`GATE-STRAY-01` is a row of registries/gates.toml but not a gate of the §36 register"],
    );
}

#[test]
fn gate_without_row_pending_while_active() {
    let mut inp = inputs();
    inp.gate_rows.retain(|g| g != "GATE-WEDGE-01");
    let o = evaluate(&inp);
    clean(&o);
    assert!(
        o.pending
            .contains(&("GATE-WEDGE-01".to_owned(), "M0".to_owned())),
        "{:?}",
        o.pending
    );
}

#[test]
fn gate_without_row_528_after_exit() {
    let mut inp = inputs();
    inp.gate_rows.retain(|g| g != "GATE-WEDGE-01");
    inp.existing = all_listed(&inp);
    inp.allow.active = Milestone::M1;
    let o = evaluate(&inp);
    has_528(
        &o,
        &[
            "§36 gate `GATE-WEDGE-01` (milestone M0) has no row in registries/gates.toml",
            "active M1",
        ],
    );
    assert!(!o.pending.iter().any(|(g, _)| g == "GATE-WEDGE-01"));
}

#[test]
fn dash_milestone_gate_stays_pending() {
    // The bead names GATE-AUTH-RECOVERY-01, whose register cell is M2 in the current plan; GATE-GROW-FAMILY-01 is
    // an unseeded gate whose cell is `—`.
    let mut inp = inputs();
    assert!(!inp.gate_rows.iter().any(|g| g == "GATE-GROW-FAMILY-01"));
    inp.existing = all_listed(&inp);
    inp.allow.active = Milestone::M4;
    let o = evaluate(&inp);
    assert!(
        o.pending
            .contains(&("GATE-GROW-FAMILY-01".to_owned(), "—".to_owned())),
        "{:?}",
        o.pending
    );
    assert!(!lines(&o).iter().any(|l| l.contains("GATE-GROW-FAMILY-01")));
}

#[test]
fn seeded_commit1_rows_compare_clean() {
    // The bead's 63 seeded / 60 pending were counted at sweep 2's assembly; BD-007 seeded every row whose claim,
    // owner and threshold the plan states. Whatever the split, every row is a register gate and the rest pend.
    let inp = inputs();
    let o = evaluate(&inp);
    clean(&o);
    let (_, region) = gen_region(&inp.parts, &inp.root_plan.text, "GEN:GATES").unwrap();
    let register = gen_table(&region, "GATE-").len();
    assert!(o.gate_rows > 0 && !o.pending.is_empty());
    assert_eq!(
        o.gate_rows + o.pending.len(),
        register,
        "rows {} + pending {} != register {register}",
        o.gate_rows,
        o.pending.len()
    );
    println!(
        "seeded {} rows, {} pending, register {register}",
        o.gate_rows,
        o.pending.len()
    );
}

#[test]
fn crs_toml_row_needs_13_4_citation() {
    let mut inp = inputs();
    inp.registry_files.push("registries/crs.toml".to_owned());
    clean(&evaluate(&inp));
    edit_section(&mut inp, "13.4", |l| {
        l.replace("registries/crs.toml", "the CRS registry")
    });
    has_528(
        &evaluate(&inp),
        &["`registries/crs.toml` is not cited in its owner section §13.4"],
    );
}

#[test]
fn index_pairs_expand_ranges_and_skip_prose() {
    let region = [
        "### 39.3 Index",
        "",
        "Generated (§39.1). Prose; more prose.",
        "",
        "§1.4 OPEN-THESIS-1, OPEN-THESIS-2; §7.3 ADR-CLAIM-01…03, OPEN-X-1;",
        "§8.6 OPEN-UNIT-1.",
        "",
        "§9.9 OPEN-AFTER-1.",
    ];
    let got: Vec<(String, String)> = index_pairs(&region, "OPEN-").into_iter().collect();
    let want = [
        ("OPEN-THESIS-1", "1.4"),
        ("OPEN-THESIS-2", "1.4"),
        ("OPEN-UNIT-1", "8.6"),
        ("OPEN-X-1", "7.3"),
    ];
    assert_eq!(
        got,
        want.map(|(a, b)| (a.to_owned(), b.to_owned())).to_vec()
    );
    let adr: Vec<String> = index_pairs(&["§7.3 ADR-CLAIM-08…10"], "ADR-")
        .into_iter()
        .map(|p| p.0)
        .collect();
    assert_eq!(adr, ["ADR-CLAIM-08", "ADR-CLAIM-09", "ADR-CLAIM-10"]);
}

#[test]
fn register_helpers_match_assemble_plan() {
    assert_eq!(sec("§13.8"), "13.8");
    assert_eq!(sec("§ 13.8, App. I"), "13.8, App. I");
    assert_eq!(sec("App. §I"), "App. §I");
    assert_eq!(esc(" a | b "), "a / b");
    assert_eq!(
        refusal_name("RegistryOutsideSubset (exit 8)"),
        "RegistryOutsideSubset"
    );
    assert_eq!(refusal_name("BasisMismatch (3)"), "BasisMismatch");
    assert_eq!(refusal_name("Foo (bar) baz"), "Foo (bar) baz");
    assert!(
        is_tombstone("Retired: x") && is_tombstone("alias of y") && !is_tombstone("Aliasing rule")
    );
    assert_eq!(earliest_milestone("M1, M3"), Some(Milestone::M1));
    assert_eq!(earliest_milestone("—"), None);
}

/// Metamorphic over every App. H.1 row: deleting its literal path from its owner sections flips the check from 0 to
/// a 528 naming that row; the unedited inputs (the restore) are clean.
#[test]
fn property_every_h1_row_needs_its_owner_citation() {
    let base = inputs();
    clean(&evaluate(&base));
    let secs = sections(&base.parts);
    let rows = h1_rows(&base.parts, &secs).unwrap();
    assert!(rows.len() >= 50);
    for r in &rows {
        let (keys, _) = owner_cell(&r.owner);
        assert!(!keys.is_empty(), "{r:?}");
        let mut inp = base.clone();
        for k in &keys {
            edit_section(&mut inp, k, |l| l.replace(&r.path, "the registry"));
        }
        has_528(
            &evaluate(&inp),
            &[&format!("`{}` is not cited in its owner section", r.path)],
        );
    }
}

// ------------------------------------------------------------------------------------------------ gate measure (BD-026)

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

fn tally(
    one_directional_rows: usize,
    uncited_paths: usize,
    catalogue_mismatches: usize,
    missing_due_registries: usize,
    gate_rows_failed: usize,
) -> Tally {
    Tally {
        one_directional_rows,
        uncited_paths,
        catalogue_mismatches,
        missing_due_registries,
        gate_rows_failed,
    }
}

fn sum(t: Tally) -> usize {
    t.one_directional_rows
        + t.uncited_paths
        + t.catalogue_mismatches
        + t.missing_due_registries
        + t.gate_rows_failed
}

/// The §36 gates pending at `milestone` with no row, from a clean M0 evaluation of the committed tree.
fn pending_at(milestone: &str) -> Vec<String> {
    let o = evaluate(&inputs());
    clean(&o);
    o.pending
        .iter()
        .filter(|(_, m)| m == milestone)
        .map(|(g, _)| g.clone())
        .collect()
}

#[test]
fn gate_measure_clean_counts() {
    let root = repo();
    let doc = gate_measure(&root, "M0", &[], &no_controls).unwrap();
    let o = check(&root).unwrap();
    let mut want: Vec<(String, String, bool)> = THRESHOLDS
        .iter()
        .map(|n| ((*n).to_owned(), "0".to_owned(), true))
        .collect();
    want.push((
        "gates_pending".to_owned(),
        o.pending.len().to_string(),
        true,
    ));
    want.push(("gates_registered".to_owned(), o.gate_rows.to_string(), true));
    assert_eq!(doc.results, want);
    assert!(!o.pending.is_empty() && o.gate_rows > 0);
    assert_eq!(
        doc.thresholds,
        [
            ("one_directional_rows", "0"),
            ("uncited_paths", "0"),
            ("catalogue_mismatches", "0"),
            ("missing_due_registries", "0"),
            ("gate_rows_failed", "0"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    // Inputs: the allowlist, every registry file, the root plan, the parts and every contract, sorted, each a file.
    let inp = inputs();
    let mut sorted = doc.inputs.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(doc.inputs, sorted);
    for path in [
        allowlist::ALLOWLIST_TOML,
        refusals::REGISTRY,
        gates::GATES_TOML,
        refusals::PLAN,
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(inp.registry_files.iter().cloned())
    .chain(inp.parts.iter().map(|d| d.file.clone()))
    .chain(inp.contracts.iter().map(|d| d.file.clone()))
    {
        assert!(doc.inputs.contains(&path), "{path} not an input");
    }
    assert!(doc.inputs.iter().all(|p| root.join(p).is_file()));
    assert_eq!(
        doc.inputs.len(),
        1 + inp.registry_files.len() + inp.parts.len() + inp.contracts.len()
    );
    assert!(doc.controls.is_empty());
    assert_eq!((doc.n, doc.n_eff, doc.synthetic), (1, None, false));
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &doc.results),
        gates::Verdict::Pass
    );
    let err = gate_measure(&root, "M9", &[], &no_controls).unwrap_err();
    assert!(err.message.contains("`M9` is not a milestone"), "{err}");
    assert_eq!(err.exit(), 5);
}

type Plant = Box<dyn Fn(&mut Inputs)>;

fn plant(f: impl Fn(&mut Inputs) + 'static) -> Plant {
    Box::new(f)
}

fn field(t: &Tally, name: &str) -> usize {
    match name {
        "one_directional_rows" => t.one_directional_rows,
        "uncited_paths" => t.uncited_paths,
        "catalogue_mismatches" => t.catalogue_mismatches,
        "missing_due_registries" => t.missing_due_registries,
        "gate_rows_failed" => t.gate_rows_failed,
        _ => unreachable!("{name}"),
    }
}

#[test]
fn tally_counts_each_comparison() {
    // With M1 active over a tree that is clean there, each planted defect moves only its comparison's count, by the
    // refusals it adds, and planted together the counts add up.
    let mut base = inputs();
    base.existing = all_listed(&base);
    base.gate_rows.extend(pending_at("M0"));
    base.allow.active = Milestone::M1;
    let o = evaluate(&base);
    clean(&o);
    assert_eq!(o.tally, Tally::default());
    let header = "| Code | Name and condition | Exit | § |\n|---|---|---|---|\n";
    let cases: [(&str, Plant); 7] = [
        (
            "one_directional_rows",
            plant(|i| {
                edit_section(i, "31.5", |l| {
                    l.replace("registries/layers.toml", "the layer registry")
                });
            }),
        ),
        (
            "one_directional_rows",
            plant(|i| i.registry_files.push("registries/stray.toml".to_owned())),
        ),
        (
            "uncited_paths",
            plant(|i| {
                i.contracts.push(Doc {
                    file: "crates/fforest-core/CONTRACT.md".to_owned(),
                    text: "# x\n\n## Refusals\n\nreads `registries/unknown.toml`\n".to_owned(),
                });
            }),
        ),
        (
            "catalogue_mismatches",
            plant(move |i| {
                root_edit(
                    i,
                    header,
                    &format!(
                        "{header}| FFOREST-REF-599 | PlantedRow: no registry row | 8 | 30.9 |\n"
                    ),
                );
            }),
        ),
        (
            "missing_due_registries",
            plant(|i| {
                let p = i.allow.row(Milestone::M0).unwrap().registries[0].clone();
                i.existing.remove(&p);
                i.registry_files.retain(|f| *f != p);
            }),
        ),
        (
            "gate_rows_failed",
            plant(|i| i.gate_rows.push("GATE-NOPE-01".to_owned())),
        ),
        (
            "gate_rows_failed",
            plant(|i| i.gate_rows.retain(|g| g != "GATE-REG-01")),
        ),
    ];
    let mut want: BTreeMap<&str, usize> = THRESHOLDS.iter().map(|n| (*n, 0)).collect();
    let mut all = base.clone();
    for (name, f) in &cases {
        let mut one = base.clone();
        f(&mut one);
        f(&mut all);
        let o = evaluate(&one);
        let n = o.refusals.len();
        assert!(n > 0, "{name}: nothing refused");
        assert_eq!(field(&o.tally, name), n, "{name}: {:#?}", lines(&o));
        assert_eq!(sum(o.tally), n, "{name}: {:?}", o.tally);
        *want.get_mut(name).unwrap() += n;
    }
    let o = evaluate(&all);
    for name in THRESHOLDS {
        assert_eq!(
            field(&o.tally, name),
            want[name],
            "{name}: {:#?}",
            lines(&o)
        );
    }
    assert_eq!(sum(o.tally), o.refusals.len());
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
            ("reg-plan-row-without-registry-row", 528, Some(528), 8),
            ("reg-registry-row-without-citation", 528, Some(528), 8),
            ("reg-uncited-literal-path", 528, Some(528), 8),
            ("reg-gate-row-without-section-36-gate", 528, Some(528), 8),
            ("reg-gate-missing-past-milestone", 528, Some(528), 8),
        ]
    );
    let digests: BTreeSet<[u8; 32]> = doc.controls.iter().map(|c| c.digest).collect();
    assert_eq!(digests.len(), 5);
    let clean_doc = gate_measure(&repo(), "M0", &[], &no_controls).unwrap();
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &clean_doc.results),
        gates::Verdict::Pass
    );
    // Metamorphic: a second run of a control over the same tree observes the same output, digest included.
    let again = gate_measure(
        &repo(),
        "M0",
        &["reg-gate-row-without-section-36-gate"],
        &in_process,
    )
    .unwrap();
    assert_eq!(again.controls, doc.controls[3..4]);
    // A fixture that is not a check-registries 528 fixture is refused, not recorded.
    let err = gate_measure(&repo(), "M0", &["early-carbon"], &in_process).unwrap_err();
    assert!(
        err.message.contains("not a check-registries control"),
        "{err}"
    );
    let err = gate_measure(&repo(), "M0", &["no-such-fixture"], &in_process).unwrap_err();
    assert!(err.message.contains("no such planted fixture"), "{err}");
}

#[test]
fn gate_measure_control_wrong_code_fails_record() {
    // A control whose run refuses the planted item with another code makes the record Fail.
    let wrong = |_: &Path, _: &[String]| -> Result<controls::Output, String> {
        Ok(controls::Output {
            exit: 8,
            stdout: Vec::new(),
            stderr: "FFOREST-REF-525 ContractIncomplete: `GATE-NOPE-01` is a row of registries/gates.toml but not a \
                     gate of the §36 register\n"
                .as_bytes()
                .to_vec(),
        })
    };
    let doc = gate_measure(
        &repo(),
        "M0",
        &["reg-gate-row-without-section-36-gate"],
        &wrong,
    )
    .unwrap();
    assert_eq!(
        (doc.controls[0].expected, doc.controls[0].observed),
        (528, Some(525))
    );
    let clean_doc = gate_measure(&repo(), "M0", &[], &no_controls).unwrap();
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &clean_doc.results),
        gates::Verdict::Fail
    );
    // A 528 that does not name the planted item (no needle on the line) observes null and fails the record too.
    let elsewhere = |_: &Path, _: &[String]| -> Result<controls::Output, String> {
        Ok(controls::Output {
            exit: 8,
            stdout: Vec::new(),
            stderr: b"FFOREST-REF-528 RegistryCitationMissing: `registries/stray.toml` exists but has no App. H.1 row\n"
                .to_vec(),
        })
    };
    let doc = gate_measure(
        &repo(),
        "M0",
        &["reg-gate-row-without-section-36-gate"],
        &elsewhere,
    )
    .unwrap();
    assert_eq!(doc.controls[0].observed, None);
    assert_eq!(
        gates::base_verdict(0, &doc.controls, &clean_doc.results),
        gates::Verdict::Fail
    );
}

#[test]
fn unregistered_gate_pending_at_or_before_milestone() {
    // An M1 register gate with no row is pending while active is M0 (before) and M1 (at), and fails once M2 is.
    let gate = pending_at("M1")
        .into_iter()
        .next()
        .expect("an M1 §36 gate without a row");
    let mut inp = inputs();
    inp.existing = all_listed(&inp);
    inp.gate_rows.extend(pending_at("M0"));
    for active in [Milestone::M0, Milestone::M1] {
        inp.allow.active = active;
        let o = evaluate(&inp);
        clean(&o);
        assert_eq!(o.tally, Tally::default());
        assert!(
            o.pending.contains(&(gate.clone(), "M1".to_owned())),
            "{active}: {:?}",
            o.pending
        );
    }
    inp.allow.active = Milestone::M2;
    let o = evaluate(&inp);
    has_528(
        &o,
        &[
            &format!("§36 gate `{gate}` (milestone M1"),
            "M1 has exited (active M2)",
        ],
    );
    assert!(!o.pending.iter().any(|(g, _)| *g == gate));
    assert_eq!(o.tally.gate_rows_failed, pending_at("M1").len());
    assert_eq!(sum(o.tally), o.tally.gate_rows_failed);
}

#[test]
fn unregistered_gate_fails_528_after_milestone() {
    // active = M1 and the M0 gate GATE-REG-01 without its row (the reg-gate-missing-past-milestone control, in
    // memory): it fails 528 with every other M0 gate that has no row, and nothing else is refused.
    let mut inp = inputs();
    inp.existing = all_listed(&inp);
    inp.gate_rows.retain(|g| g != "GATE-REG-01");
    let o = evaluate(&inp);
    clean(&o);
    assert!(
        o.pending
            .contains(&("GATE-REG-01".to_owned(), "M0".to_owned()))
    );
    inp.allow.active = Milestone::M1;
    let o = evaluate(&inp);
    has_528(
        &o,
        &[
            "§36 gate `GATE-REG-01` (milestone M0) has no row in registries/gates.toml",
            "M0 has exited (active M1)",
        ],
    );
    let m0 = pending_at("M0").len() + 1;
    assert_eq!(o.tally, tally(0, 0, 0, 0, m0));
    assert!(!o.pending.iter().any(|(_, m)| m == "M0"));
}

#[test]
fn gate_row_without_section_36_gate_fails_528() {
    // A gates.toml row with no §36 gate fails at every active milestone, pending gates unchanged.
    let mut inp = inputs();
    inp.existing = all_listed(&inp);
    let before = evaluate(&inp).pending;
    inp.gate_rows.push("GATE-NOPE-01".to_owned());
    let o = evaluate(&inp);
    has_528(
        &o,
        &["`GATE-NOPE-01` is a row of registries/gates.toml but not a gate of the §36 register"],
    );
    assert_eq!(o.tally, tally(0, 0, 0, 0, 1));
    assert_eq!(o.pending, before);
    assert_eq!(o.gate_rows, inp.gate_rows.len());
}

#[test]
fn due_registry_missing_after_milestone_528() {
    // A path an M0 row lists may be absent while M0 is active and is refused once M1 is; a path the M1 row lists may
    // still be absent at M1.
    let mut inp = inputs();
    inp.existing = all_listed(&inp);
    inp.gate_rows.extend(pending_at("M0"));
    let p0 = inp.allow.row(Milestone::M0).unwrap().registries[0].clone();
    let p1 = inp.allow.row(Milestone::M1).unwrap().registries[0].clone();
    for p in [&p0, &p1] {
        inp.existing.remove(p);
        inp.registry_files.retain(|f| f != p);
    }
    let o = evaluate(&inp);
    clean(&o);
    inp.allow.active = Milestone::M1;
    let o = evaluate(&inp);
    has_528(&o, &[&format!("`{p0}` is due by M0"), "active M1"]);
    assert!(!lines(&o).iter().any(|l| l.contains(&format!("`{p1}`"))));
    assert_eq!(o.tally, tally(0, 0, 0, 1, 0));
}

#[test]
fn gate_measure_doc_is_p8_canonical() {
    let mut doc = gate_measure(&repo(), "M0", &[], &no_controls).unwrap();
    doc.controls = vec![
        gates::Control {
            fixture: "reg-plan-row-without-registry-row".to_owned(),
            expected: 528,
            observed: Some(528),
            exit: 8,
            digest: [7; 32],
        },
        gates::Control {
            fixture: "reg-gate-missing-past-milestone".to_owned(),
            expected: 528,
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
        "[\"reg-plan-row-without-registry-row\",528,528,8,\"0707",
        "[\"reg-gate-missing-past-milestone\",528,null,0,\"0909",
        "\"thresholds\":[[\"one_directional_rows\",\"0\"],[\"uncited_paths\",\"0\"],[\"catalogue_mismatches\",\"0\"],\
         [\"missing_due_registries\",\"0\"],[\"gate_rows_failed\",\"0\"]]",
        "[\"gate_rows_failed\",\"0\",true],[\"gates_pending\",",
    ] {
        assert!(text.contains(needle), "{needle} not in {text}");
    }
}

#[test]
fn report_prints_what_check_command_printed() {
    // The pending lines, the ok line and the refusal lines are the pre-BD-026 output, byte for byte.
    let o = check(&repo()).unwrap();
    let mut pending = String::new();
    for (g, m) in &o.pending {
        pending.push_str(&format!("pending {g} {m}\n"));
    }
    let asks_suffix = o.asks.as_ref().map_or_else(String::new, |a| {
        format!(
            "; asks: {} expected, {} present, {} omitted, {} extra",
            a.expected, a.present, a.omitted, a.extra
        )
    });
    let ok = format!(
        "check-registries: ok: {} App. H.1 rows, {} register lines, {} gate rows ({} §36 gates pending){asks_suffix}\n",
        o.h1_rows,
        o.register_lines,
        o.gate_rows,
        o.pending.len()
    );
    assert_eq!(
        report(&Ok(o.clone())),
        (0, format!("{pending}{ok}"), String::new())
    );
    let mut inp = inputs();
    inp.gate_rows.push("GATE-NOPE-01".to_owned());
    let bad = evaluate(&inp);
    assert_eq!(bad.refusals.len(), 1, "{:#?}", lines(&bad));
    let line = format!("{}\n", bad.refusals[0]);
    assert!(
        line.starts_with("FFOREST-REF-528 RegistryCitationMissing: `GATE-NOPE-01` is a row of"),
        "{line}"
    );
    assert_eq!(report(&Ok(bad)), (8, pending, line));
    assert_eq!(
        report(&Err(io_error("`registries`: gone"))),
        (
            5,
            String::new(),
            "check-registries: `registries`: gone\n".to_owned()
        )
    );
}
