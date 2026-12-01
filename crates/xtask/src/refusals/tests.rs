//! `xtask::refusals` tests (BD-006). The clean registry and the App. I fixture are read from the repository; planted
//! cases mutate in-memory copies and run the same `check` / `run_check` the command runs.

use super::*;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("xtask sits two levels below the repository root (crates/xtask)")
        .to_path_buf()
}

fn read_text(rel: &str) -> String {
    String::from_utf8(fs::read(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}")))
        .expect("UTF-8")
}

fn appendix() -> Vec<AppendixRow> {
    parse_appendix_tsv(&read_text(APPENDIX)).unwrap_or_else(|e| panic!("{e}"))
}

fn decode_text(name: &str, text: &str) -> Registry {
    let doc = toml::parse(name, text.as_bytes()).unwrap_or_else(|v| panic!("{v}"));
    decode(&doc).unwrap_or_else(|f| panic!("{f:?}"))
}

fn registry() -> Registry {
    decode_text(REGISTRY, &read_text(REGISTRY))
}

fn row(reg: &Registry, code: u16) -> &RefusalRow {
    reg.refusals
        .iter()
        .find(|r| r.code == code)
        .unwrap_or_else(|| panic!("no row {}", code_str(code)))
}

fn row_mut(reg: &mut Registry, code: u16) -> &mut RefusalRow {
    reg.refusals
        .iter_mut()
        .find(|r| r.code == code)
        .unwrap_or_else(|| panic!("no row {}", code_str(code)))
}

fn line_mut(app: &mut [AppendixRow], code: u16) -> &mut AppendixRow {
    app.iter_mut()
        .find(|l| l.code == code)
        .unwrap_or_else(|| panic!("no App. I line {}", code_str(code)))
}

/// Add a live row and its matching App. I line, so only the rule under test can fire.
fn add_live(reg: &mut Registry, app: &mut Vec<AppendixRow>, code: u16, owner: &str) {
    let line = AppendixRow {
        code,
        name: "PlantedCode".to_owned(),
        exit_text: "8".to_owned(),
        owner: owner.to_owned(),
    };
    reg.refusals.push(RefusalRow::seeded(&line, &[8]));
    app.push(line);
}

/// The planted case fires `rule` for `code` in `check`, and the command path exits 8 naming the code.
fn assert_fires(reg: &Registry, app: &[AppendixRow], rule: Rule, code: u16) {
    let all = check(reg, app);
    assert!(
        all.iter().any(|f| f.rule == rule && f.code == Some(code)),
        "{rule:?} for {}: {all:#?}",
        code_str(code)
    );
    let (exit, findings) = run_check(
        "planted",
        &toml::to_canonical(&encode(reg)),
        &render_appendix_tsv(app, "planted"),
    );
    assert_eq!(exit, 8);
    assert!(
        findings
            .iter()
            .any(|f| f.to_string().starts_with(&code_str(code))),
        "{findings:#?}"
    );
}

fn sections(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn registry_is_clean() {
    let (exit, findings) = run_check(
        REGISTRY,
        read_text(REGISTRY).as_bytes(),
        &read_text(APPENDIX),
    );
    assert_eq!((exit, findings), (0, Vec::new()));
}

#[test]
fn import_reseeds_the_committed_registry() {
    let reg = registry();
    let again = seed(&appendix(), Some(&reg)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        String::from_utf8(toml::to_canonical(&encode(&again))).expect("UTF-8"),
        read_text(REGISTRY)
    );
}

#[test]
fn row_full_round_trips() {
    let text = read_text("crates/xtask/tests/fixtures/refusals/row_full.toml");
    let reg = decode_text("row_full.toml", &text);
    assert_eq!(
        String::from_utf8(toml::to_canonical(&encode(&reg))).expect("UTF-8"),
        text
    );
    let r = row(&reg, 629);
    assert_eq!(
        (r.name.as_str(), r.exit, r.owner.as_str()),
        ("ReceiptNotReleased", 6, "27.18")
    );
    assert_eq!((r.retryable, r.retry_after_s), (Some(true), Some(3600)));
    assert_eq!(
        r.fix_cmd.as_deref(),
        Some("fforest sealer receipt <request> --after {deadline}")
    );
    assert_eq!(r.docs.as_deref(), Some("robot-docs#FFOREST-REF-629"));
    assert!(r.what.is_some() && r.fix_hint.is_some());
    assert_eq!(
        r.alternatives.as_deref(),
        Some(&["fforest sealer status <request>".to_owned()][..])
    );
    assert_eq!(
        (r.alt_exits.as_slice(), r.retired_by.as_slice()),
        (&[][..], &[][..])
    );
    assert_eq!(
        reg.blocks,
        vec![Block {
            lo: 600,
            hi: 699,
            subject: "gym".to_owned(),
            sections: Vec::new()
        }]
    );
}

#[test]
fn row_retired_and_alt_exits_fixtures_round_trip() {
    for (file, code) in [("row_retired.toml", 561), ("row_alt_exits.toml", 507)] {
        let text = read_text(&format!("crates/xtask/tests/fixtures/refusals/{file}"));
        let reg = decode_text(file, &text);
        assert_eq!(
            String::from_utf8(toml::to_canonical(&encode(&reg))).expect("UTF-8"),
            text,
            "{file}"
        );
        let r = row(&reg, code);
        match code {
            561 => assert_eq!(r.retired_by, vec![505, 506]),
            _ => assert_eq!((r.exit, r.alt_exits.clone()), (3, vec![6, 7])),
        }
    }
}

#[test]
fn registry_matches_appendix_i() {
    let reg = registry();
    let app = appendix();
    assert_eq!(reg.refusals.len(), app.len());
    for line in &app {
        let rows: Vec<&RefusalRow> = reg
            .refusals
            .iter()
            .filter(|r| r.code == line.code)
            .collect();
        assert_eq!(rows.len(), 1, "{}", code_str(line.code));
        let exits = line.exits().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            (rows[0].name.as_str(), rows[0].exit, rows[0].owner.as_str()),
            (line.name.as_str(), exits[0], line.owner.as_str())
        );
    }
    for r in &reg.refusals {
        assert!(
            app.iter().any(|l| l.code == r.code),
            "{} is not in App. I",
            code_str(r.code)
        );
    }
}

#[test]
fn planted_duplicate_exits_8() {
    let (mut reg, app) = (registry(), appendix());
    let copy = row(&reg, 528).clone();
    reg.refusals.push(copy);
    assert_fires(&reg, &app, Rule::Duplicate, 528);
    let f = check(&reg, &app)
        .into_iter()
        .find(|f| f.rule == Rule::Duplicate)
        .expect("duplicate finding");
    assert_eq!(
        f.message.matches("RegistryCitationMissing").count(),
        2,
        "names both rows: {}",
        f.message
    );
}

#[test]
fn planted_live_tombstone_collision_exits_8() {
    // A live App. I line whose row claims to be retired.
    let (mut reg, app) = (registry(), appendix());
    row_mut(&mut reg, 528).retired_by = vec![505];
    assert_fires(&reg, &app, Rule::Collision, 528);
}

#[test]
fn planted_live_row_named_retired_exits_8() {
    // A `Retired: …` App. I line whose row has an empty retired_by.
    let (mut reg, app) = (registry(), appendix());
    row_mut(&mut reg, 263).retired_by.clear();
    assert_fires(&reg, &app, Rule::Collision, 263);
}

#[test]
fn planted_retired_by_missing_target_exits_8() {
    let (mut reg, app) = (registry(), appendix());
    row_mut(&mut reg, 126).retired_by = vec![999];
    assert_fires(&reg, &app, Rule::Collision, 126);
}

#[test]
fn planted_retired_by_retired_target_exits_8() {
    let (mut reg, app) = (registry(), appendix());
    row_mut(&mut reg, 126).retired_by = vec![133];
    assert_fires(&reg, &app, Rule::Collision, 126);
}

#[test]
fn planted_wrong_owner_block_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    row_mut(&mut reg, 528).owner = "7.5".to_owned();
    line_mut(&mut app, 528).owner = "7.5".to_owned();
    assert_fires(&reg, &app, Rule::Block, 528);
}

#[test]
fn planted_exit_1_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    row_mut(&mut reg, 528).exit = 1;
    line_mut(&mut app, 528).exit_text = "1".to_owned();
    assert_fires(&reg, &app, Rule::Exit, 528);
}

#[test]
fn planted_exit_10_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    row_mut(&mut reg, 528).exit = 10;
    line_mut(&mut app, 528).exit_text = "10".to_owned();
    assert_fires(&reg, &app, Rule::Exit, 528);
}

#[test]
fn planted_alt_exit_1_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    row_mut(&mut reg, 507).alt_exits = vec![6, 1];
    line_mut(&mut app, 507).exit_text = "3, 6 or 1 by FA exit".to_owned();
    assert_fires(&reg, &app, Rule::Exit, 507);
}

#[test]
fn named_rows_present() {
    let reg = registry();
    let fa = [
        (501, 3),
        (502, 7),
        (503, 3),
        (504, 5),
        (505, 8),
        (506, 9),
        (507, 3),
        (508, 7),
        (509, 3),
        (510, 3),
        (511, 3),
        (512, 3),
        (513, 3),
        (514, 7),
    ];
    for (code, exit) in fa {
        let r = row(&reg, code);
        assert_eq!(
            (r.exit, r.owner.as_str()),
            (exit, "25.5"),
            "{}",
            code_str(code)
        );
    }
    assert_eq!(row(&reg, 507).alt_exits, vec![6, 7]);
    for (code, prefix, exit, owner) in [
        (539, "CardRowMalformed", 8, "32.11"),
        (528, "RegistryCitationMissing", 8, "30.9"),
        (272, "MillEventMalformed", 8, "33.6"),
    ] {
        let r = row(&reg, code);
        assert!(r.name.starts_with(prefix), "{}: {}", code_str(code), r.name);
        assert_eq!(
            (r.exit, r.owner.as_str(), r.is_retired()),
            (exit, owner, false)
        );
    }
}

#[test]
fn retryable_defaults() {
    let fresh = seed(&appendix(), None).expect("fresh Appendix I seed");
    for r in &fresh.refusals {
        assert_eq!(
            r.retryable,
            None,
            "{}: seeded rows leave retryable to the owner bead",
            code_str(r.code)
        );
        if r.exit == 5 {
            assert!(r.effective_retryable(), "{}", code_str(r.code));
        } else if r.exit != 6 {
            assert!(!r.effective_retryable(), "{}", code_str(r.code));
        }
    }
}

#[test]
fn block_157_in_p3a() {
    let (reg, app) = (registry(), appendix());
    let p3a = reg
        .blocks
        .iter()
        .find(|b| (b.lo, b.hi) == (130, 159))
        .expect("P3A sub-block");
    assert_eq!(p3a.sections, sections(&["13", "14", "15", "16"]));
    let all = check(&reg, &app);
    for code in [157, 158, 159] {
        assert_eq!(row(&reg, code).owner, "13.6");
        assert!(all.iter().all(|f| f.code != Some(code)));
    }
    let (mut reg, mut app) = (reg, app);
    row_mut(&mut reg, 157).owner = "9.5".to_owned();
    line_mut(&mut app, 157).owner = "9.5".to_owned();
    assert_fires(&reg, &app, Rule::Block, 157);
}

#[test]
fn retired_rows_have_pointers() {
    let (reg, app) = (registry(), appendix());
    let retired: Vec<u16> = app
        .iter()
        .filter(|l| l.is_retired())
        .map(|l| l.code)
        .collect();
    assert_eq!(retired.len(), 27);
    for r in &reg.refusals {
        assert_eq!(
            r.is_retired(),
            retired.contains(&r.code),
            "{}",
            code_str(r.code)
        );
    }
    assert_eq!(row(&reg, 561).retired_by, vec![505, 506]);
    assert_eq!(row(&reg, 164).retired_by, vec![313, 327, 214]);
    assert_eq!(row(&reg, 227).exit, 6);
    assert_eq!(row(&reg, 227).retired_by, vec![258]);
}

#[test]
fn alt_exits_only_507_571() {
    let reg = registry();
    for r in &reg.refusals {
        match r.code {
            507 => assert_eq!((r.exit, r.alt_exits.clone()), (3, vec![6, 7])),
            571 => assert_eq!((r.exit, r.alt_exits.clone()), (5, vec![9])),
            _ => assert!(r.alt_exits.is_empty(), "{}", code_str(r.code)),
        }
    }
}

#[test]
fn codes_are_strings() {
    let base =
        "[[refusal]]\nname = \"X\"\nexit = 8\nowner = \"30.9\"\nalt_exits = []\nretired_by = []\n";
    let as_int = base.replacen("[[refusal]]\n", "[[refusal]]\ncode = 528\n", 1);
    let doc = toml::parse("int", as_int.as_bytes()).unwrap_or_else(|v| panic!("{v}"));
    let err = decode(&doc).expect_err("an integer code is refused");
    assert!(
        err[0].rule == Rule::Decode && err[0].message.contains("`code` must be a string"),
        "{err:?}"
    );
    let as_str = base.replacen(
        "[[refusal]]\n",
        "[[refusal]]\ncode = \"FFOREST-REF-528\"\n",
        1,
    );
    assert_eq!(decode_text("str", &as_str).refusals[0].code, 528);
    for bad in [
        "FFOREST-REF-52",
        "FFOREST-REF-5288",
        "REF-528",
        "FFOREST-REF-52a",
    ] {
        assert_eq!(parse_code(bad), None, "{bad}");
    }
}

#[test]
fn blocks_seeded() {
    let reg = registry();
    assert_eq!(reg.blocks, default_blocks());
    let find = |lo: u16, hi: u16| {
        reg.blocks
            .iter()
            .filter(|b| (b.lo, b.hi) == (lo, hi))
            .collect::<Vec<_>>()
    };
    let p2 = sections(&["7", "8", "9", "10", "11", "12"]);
    for (lo, hi) in [(101, 122), (201, 249)] {
        assert_eq!(find(lo, hi)[0].sections, p2);
    }
    assert!(
        find(490, 499).iter().any(|b| b.sections.is_empty())
            && find(490, 499).iter().any(|b| b.sections == p2)
    );
    assert_eq!(find(580, 599)[0].subject, "reserved");
    for (lo, hi) in [
        (100, 199),
        (200, 299),
        (300, 399),
        (400, 489),
        (500, 599),
        (600, 699),
        (700, 799),
    ] {
        assert!(find(lo, hi)[0].sections.is_empty(), "spine {lo}–{hi}");
    }
}

#[test]
fn planted_code_in_reserved_block_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    add_live(&mut reg, &mut app, 585, "30.9");
    assert_fires(&reg, &app, Rule::Block, 585);
}

#[test]
fn planted_code_in_no_spine_block_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    add_live(&mut reg, &mut app, 850, "14.6");
    assert_fires(&reg, &app, Rule::Block, 850);
}

#[test]
fn planted_live_552_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    let r = row_mut(&mut reg, 552);
    r.retired_by.clear();
    r.name = "ArtifactDigestMismatch".to_owned();
    line_mut(&mut app, 552).name = "ArtifactDigestMismatch".to_owned();
    assert_fires(&reg, &app, Rule::Block, 552);
}

#[test]
fn planted_live_555_exits_8() {
    let (mut reg, mut app) = (registry(), appendix());
    add_live(&mut reg, &mut app, 555, "33.6");
    assert_fires(&reg, &app, Rule::Block, 555);
}

#[test]
fn no_rows_550_555_559() {
    let reg = registry();
    for code in [550, 555, 556, 557, 558, 559] {
        assert!(
            reg.refusals.iter().all(|r| r.code != code),
            "{}",
            code_str(code)
        );
    }
    assert!(!row(&reg, 553).is_retired());
    for code in [551, 552, 554] {
        assert!(row(&reg, code).is_retired());
    }
}

#[test]
fn decided_rows_seeded() {
    let reg = registry();
    let rows: &[(u16, &str, u8, &str)] = &[
        (123, "TailFromMarginals", 3, "21.7"),
        (157, "VerticalReferenceMismatch", 3, "13.6"),
        (158, "UnsupportedSourceEncoding", 3, "13.6"),
        (159, "ProducerFrozen", 3, "13.6"),
        (245, "LedgerUnwritable", 5, "12.5"),
        (246, "DeterminismScanViolation", 8, "12.5"),
        (247, "HumanActUnverified", 7, "12.4"),
        (248, "InvalidEFactor", 3, "10.8"),
        (275, "SourceRevoked", 7, "33.6"),
        (276, "ConflictingSourceObligation", 7, "33.6"),
        (308, "WorldMismatch", 7, "28.14"),
        (410, "SovereignDataWithoutAgreement", 7, "23.5"),
        (423, "AutomatonWithdrawn", 3, "23.5"),
        (601, "TruthAccessOutsideSealer", 0, "27.18"),
        (628, "WitnessUnsupported", 0, "27.18"),
        (629, "ReceiptNotReleased", 6, "27.18"),
        (630, "KnownAnswerNotIndependent", 8, "27.18"),
    ];
    for &(code, prefix, exit, owner) in rows {
        let r = row(&reg, code);
        assert!(r.name.starts_with(prefix), "{}: {}", code_str(code), r.name);
        assert_eq!(r.owner, owner, "{}", code_str(code));
        if exit != 0 {
            assert_eq!(r.exit, exit, "{}", code_str(code));
        }
        assert!(!r.is_retired());
    }
    let names_6xx = [
        "TruthAccessOutsideSealer",
        "RequestScoredBeforeCommit",
        "ClusterReuse",
        "ScoreWithoutFamilyDigest",
        "StateOutsideDomainNoHook",
        "InfeasibleAction",
        "RequirementEdgeIndeterminate",
        "HorizonOrSealedLeak",
        "CallerTerminalValue",
        "AggregateBeforeClose",
        "RequestOffContract",
        "IneligibleCandidate",
        "InsufficientPower",
        "SpendLedgerReset",
        "ClaimExceedsLane",
        "CallerChosenClusterOrSeed",
        "OracleOutsideKnownAnswer",
        "SealerSeparationAbsent",
        "FixtureWithoutHoldout",
        "MemberWithoutAdmission",
        "ParameterNotSettable",
        "SnapshotInEvaluation",
        "FoilBeatsReference",
        "InterpreterLimitExceeded",
        "RequestKeyReused",
        "CampaignNotOpen",
        "QuoteInvalid",
        "WitnessUnsupported",
    ];
    for (i, name) in names_6xx.iter().enumerate() {
        let r = row(&reg, 601 + i as u16);
        assert!(
            r.name.starts_with(name) && r.owner == "27.18",
            "{}: {}",
            code_str(r.code),
            r.name
        );
    }
    for (code, target) in [(263, 226), (551, 267), (552, 218), (554, 268)] {
        assert_eq!(
            row(&reg, code).retired_by,
            vec![target],
            "{}",
            code_str(code)
        );
    }
}

#[test]
fn owner_fields_single_writer() {
    // The importer leaves owner fields absent on a fresh seed. Completed rows
    // in the committed registry are preserved by import_reseeds_the_committed_registry.
    let fresh = seed(&appendix(), None).expect("fresh Appendix I seed");
    for r in &fresh.refusals {
        let c = code_str(r.code);
        assert!(
            r.retry_after_s.is_none() && r.fix_cmd.is_none() && r.docs.is_none(),
            "{c}"
        );
        assert!(
            r.what.is_none() && r.fix_hint.is_none() && r.alternatives.is_none(),
            "{c}"
        );
    }
    // Once an owner bead writes the fields, their types are checked.
    let full = read_text("crates/xtask/tests/fixtures/refusals/row_full.toml");
    decode_text("row_full.toml", &full);
    for (from, to) in [
        ("what = \"the toy", "what = 5\nx = \"the toy"),
        (
            "docs = \"robot-docs#FFOREST-REF-629\"",
            "docs = \"FFOREST-REF-629\"",
        ),
        (
            "alternatives = [\"fforest sealer status <request>\"]",
            "alternatives = [1]",
        ),
        ("retry_after_s = 3600", "retry_after_s = -1"),
        ("retryable = true", "retryable = \"yes\""),
    ] {
        assert_eq!(full.matches(from).count(), 1, "{from}");
        let bad = full.replacen(from, to, 1);
        let doc = toml::parse("bad", bad.as_bytes()).unwrap_or_else(|v| panic!("{v}"));
        let err = decode(&doc).expect_err(to);
        assert!(err.iter().all(|f| f.rule == Rule::Decode), "{err:?}");
    }
}

#[test]
fn prop_owner_mutation_flips_block_check() {
    // For every row inside a part's sub-block, moving its owner to any listed section of another part flips
    // check-refusals to a Block finding for that code (registry and App. I mutated together, so only the block rule
    // can fire). App. I gives the spine blocks 300–399, 400–489, 600–699 and 700–799 no part sub-block, so a row
    // there has no owner-block check; this test pins that gap so it cannot widen silently.
    let (reg, app) = (registry(), appendix());
    let sections = [
        "7.1", "9.5", "12.5", "13.6", "16.6", "17.1", "20.1", "21.7", "23.5", "25.5", "26.1",
        "27.18", "28.14", "30.9", "31.1", "32.11", "33.6", "34.1",
    ];
    let (mut covered, mut flips, mut uncovered) = (0, 0, Vec::new());
    for r in &reg.refusals {
        let subs: Vec<&Block> = reg
            .blocks
            .iter()
            .filter(|b| !b.sections.is_empty() && b.contains(r.code))
            .collect();
        let [sub] = subs.as_slice() else {
            assert!(
                subs.is_empty(),
                "{} in {} sub-blocks",
                code_str(r.code),
                subs.len()
            );
            uncovered.push(r.code);
            continue;
        };
        assert!(
            sub.sections.iter().any(|s| s == leading_section(&r.owner)),
            "{}: owner {} outside its sub-block",
            code_str(r.code),
            r.owner
        );
        covered += 1;
        for other in sections
            .iter()
            .filter(|o| !sub.sections.iter().any(|s| s == leading_section(o)))
        {
            let (mut reg2, mut app2) = (reg.clone(), app.clone());
            row_mut(&mut reg2, r.code).owner = (*other).to_owned();
            line_mut(&mut app2, r.code).owner = (*other).to_owned();
            let all = check(&reg2, &app2);
            assert!(
                all.iter()
                    .any(|f| f.rule == Rule::Block && f.code == Some(r.code)),
                "{} with owner {other}",
                code_str(r.code)
            );
            assert!(
                all.iter().all(|f| f.code == Some(r.code)),
                "only {} may fire: {all:?}",
                code_str(r.code)
            );
            flips += 1;
        }
    }
    assert_eq!(covered + uncovered.len(), reg.refusals.len());
    assert!(
        covered > 200 && flips > covered * 10,
        "covered {covered}, flips {flips}"
    );
    for code in &uncovered {
        assert!(
            [(300, 399), (400, 489), (600, 699), (700, 799)]
                .iter()
                .any(|(lo, hi)| (lo..=hi).contains(&code)),
            "{} has no sub-block outside the known gap",
            code_str(*code)
        );
    }
}

#[test]
fn appendix_parsing() {
    let plan = "# x\n## Appendix I. Refusal catalogue\n\n| Code | Name and condition | Exit | § |\n|---|---|---|---|\n\
                | FFOREST-REF-507 | FaRejected | 3, 6 or 7 by FA exit | 25.5 |\n\
                | FFOREST-REF-164 | Retired: see P4 §28.14 FFOREST-REF-313 and 327, P2 §12.5 FFOREST-REF-214 StaleBasis | 6 | 17.11 |\n\
                ## Appendix J\n| FFOREST-REF-999 | Not App. I | 8 | 1.1 |\n";
    let rows = extract_appendix(plan).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].exits(), Ok(vec![3, 6, 7]));
    assert_eq!(rows[1].replacements(), vec![313, 327, 214]);
    assert_eq!(
        parse_appendix_tsv(&render_appendix_tsv(&rows, "abc")),
        Ok(rows)
    );
    assert!(
        extract_appendix("## Appendix I. Refusal catalogue\n| FFOREST-REF-101 | a | 8 |\n")
            .is_err()
    );
    assert!(extract_appendix("no appendix").is_err());
}

#[test]
fn appendix_fixture_records_its_source() {
    let text = read_text(APPENDIX);
    let header = text.lines().nth(1).expect("second header line");
    let sha = header
        .strip_prefix(&format!("# source {PLAN} sha256 "))
        .expect("source line");
    assert!(
        sha.len() == 64
            && sha
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "{header}"
    );
}
