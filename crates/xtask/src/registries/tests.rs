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
