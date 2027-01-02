//! Fixtures are the real `registries/verbs.toml` and `crates/xtask/tests/fixtures/verbs/` (schema golden; the FMT-DRIFT-1
//! record and probe, whose digest came from `b3sum --derive-key FMT-DRIFT-1/probe` over python-written canonical JSON,
//! independently of this crate). The lift probe owns a private, temporary Git fixture.

use super::*;
use crate::p8;
use crate::testkit::splitmix;

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn real_text() -> String {
    fs::read_to_string(repo().join(REGISTRY)).expect("verbs.toml")
}

fn golden_text() -> String {
    fs::read_to_string(repo().join(SCHEMA_GOLDEN)).expect("schema golden")
}

fn real() -> VerbRegistry {
    parse(REGISTRY, real_text().as_bytes()).expect("the real registry decodes")
}

const BUILT_CLAIM: [&str; 6] = [
    "claim absence",
    "claim refclass list",
    "claim refclass show",
    "claim show",
    "claim support check",
    "claim support show",
];

const BUILT_LEDGER: [&str; 10] = [
    "ledger act commit",
    "ledger act digest",
    "ledger anchor",
    "ledger bundle verify",
    "ledger cas get",
    "ledger cas verify",
    "ledger cert show",
    "ledger head",
    "ledger replay",
    "ledger verify",
];

const BUILT_LANDBASE: [&str; 5] = [
    "landbase amend",
    "landbase compile",
    "landbase diff",
    "landbase inspect",
    "landbase verify",
];

const BUILT_ROBOT_DOCS: [&str; 8] = [
    "robot-docs autonomy",
    "robot-docs ceiling",
    "robot-docs examples",
    "robot-docs exit-codes",
    "robot-docs flags",
    "robot-docs guide",
    "robot-docs refusals",
    "robot-docs schema",
];

const BUILT_SUBSTRATE_CARDS: [&str; 5] = [
    "substrate ask list",
    "substrate card contribute",
    "substrate card explain",
    "substrate card show",
    "substrate card verify",
];

const BUILT_UNITS: [&str; 7] = [
    "units calendar show",
    "units cards",
    "units map",
    "units money rate show",
    "units money show",
    "units show",
    "units time show",
];

const BUILT_DATA: [&str; 12] = [
    "data catalog",
    "data corpus audit",
    "data corpus build",
    "data exchange promote",
    "data exchange withdraw",
    "data license-check",
    "data mirror",
    "data notice",
    "data quarantine",
    "data resolver list",
    "data resolver snapshot",
    "data verify",
];

const BUILT_FORECAST: [&str; 10] = [
    "forecast due",
    "forecast investigate close",
    "forecast investigate open",
    "forecast investigate show",
    "forecast lanes",
    "forecast ledger",
    "forecast monitor show",
    "forecast register",
    "forecast resolve",
    "forecast score",
];

const BUILT_FOREST: [&str; 21] = [
    "forest growth contrast",
    "forest growth family show",
    "forest growth fit",
    "forest growth forecast register",
    "forest growth project",
    "forest growth skill test",
    "forest growth validity",
    "forest inventory assimilate",
    "forest inventory cut",
    "forest inventory drain",
    "forest inventory reconcile",
    "forest inventory rollforward",
    "forest inventory show",
    "forest inventory voi",
    "forest regime check",
    "forest regime compare",
    "forest regime compile",
    "forest regime explain",
    "forest regime flip",
    "forest regime search",
    "forest regime treatments",
];

fn codes() -> BTreeSet<u16> {
    let bytes = fs::read(repo().join(refusals::REGISTRY)).expect("refusals");
    let doc = toml::parse(refusals::REGISTRY, &bytes).expect("subset");
    refusals::decode(&doc)
        .expect("decodes")
        .refusals
        .iter()
        .map(|r| r.code)
        .collect()
}

fn allow() -> AllowFile {
    let bytes = fs::read(repo().join(allowlist::ALLOWLIST_TOML)).expect("allowlist");
    allowlist::parse_allowlist(allowlist::ALLOWLIST_TOML, &bytes).expect("allowlist parses")
}

/// The `[[verb]]` blocks of a registry text, each starting with `[[verb]]\n`.
fn blocks(text: &str) -> Vec<String> {
    let body = &text[text.find("[[verb]]\n").expect("a row")..];
    body.split("[[verb]]\n")
        .filter(|b| !b.is_empty())
        .map(|b| format!("[[verb]]\n{b}"))
        .collect()
}

/// Mutate the named real row, independently of the registry's sort position.
fn replace_real_row(name: &str, from: &str, to: &str) -> String {
    let name_line = format!("name = \"{name}\"");
    let mut matched = 0;
    let text = blocks(&real_text())
        .into_iter()
        .map(|block| {
            if block.lines().any(|line| line == name_line) {
                matched += 1;
                assert_eq!(block.matches(from).count(), 1, "one field in {name}");
                block.replacen(from, to, 1)
            } else {
                block
            }
        })
        .collect();
    assert_eq!(matched, 1, "one canonical row named {name}");
    text
}

fn refused(text: &str) -> Vec<Finding> {
    parse("fixture.toml", text.as_bytes()).expect_err("refused")
}

fn has(findings: &[Finding], code: u16, needle: &str) {
    assert!(
        findings
            .iter()
            .any(|f| f.code == code && f.to_string().contains(needle)),
        "expected {code} containing `{needle}`: {findings:#?}"
    );
}

/// The real rows plus extra row text, validated.
fn validate_with(extra: &str) -> Vec<Finding> {
    let reg = parse("fixture.toml", format!("{}{extra}", real_text()).as_bytes()).expect("decodes");
    validate("fixture.toml", &reg, &codes())
}

/// A minimal valid row text for `name` in `cluster` (an M0 read with MCP profile `core`).
fn row_text(name: &str, cluster: &str, extra: &str) -> String {
    format!(
        "[[verb]]\nname = \"{name}\"\naliases = []\ncluster = \"{cluster}\"\nmilestone = \"M0\"\nkind = \"read\"\naction_class = \"\"\n\
         worlds = [\"sim\"]\ncaveats = []\ninput_schema = \"{name}\"\noutput_schema = \"{name}\"\nlatency_class = \"fast_sync\"\n\
         default_timeout_s = 30\npagination_supported = false\nbatch_stdin_supported = false\nrefusals = [\"FFOREST-REF-110\"]\n\
         exits = [0, 2]\nidempotency = \"none (read)\"\ndry_run = \"n/a\"\nconfirm_digest_required = false\nexamples = []\n\
         mistakes = []\ndont = []\nnext_action = \"\"\n{extra}[verb.mcp]\nprofile = \"core\"\ncluster = \"{cluster}\"\n"
    )
}

// ------------------------------------------------------------------------------------------------ schema

#[test]
fn schema_golden_round_trips() {
    let text = golden_text();
    let reg = parse(SCHEMA_GOLDEN, text.as_bytes()).expect("golden decodes");
    assert_eq!(
        String::from_utf8(toml::to_canonical(&encode(&reg))).expect("utf-8"),
        text,
        "canonical bytes (BD-028)"
    );
    let v = &reg.verbs[0];
    assert_eq!(v.runs_as.as_deref(), Some(&["qual:admin".to_owned()][..]));
    assert_eq!(
        v.args[0],
        Arg {
            name: "--campaign".into(),
            id_kind: Some("CampaignId".into()),
            grant_flag: false
        }
    );
    assert_eq!(v.dangerous.len(), 1);
    assert_eq!(
        v.mcp,
        Mcp::Tool {
            profile: "gym".into(),
            cluster: "gym.act".into()
        }
    );
    // The golden is a valid row on its own terms (the staged rows are another file's).
    let f = validate(SCHEMA_GOLDEN, &reg, &codes());
    assert!(
        f.iter().all(|x| x.message.starts_with("staged row")),
        "{f:#?}"
    );
}

#[test]
fn kind_enum_rejects_unknown() {
    has(
        &refused(&golden_text().replace("kind = \"execute\"", "kind = \"write\"")),
        218,
        "`kind` \"write\" is not one of read | explain | plan | prepare | execute | commit | admin",
    );
}

#[test]
fn worlds_enum_rejects_unknown() {
    has(
        &refused(&golden_text().replace(
            "worlds = [\"sim\", \"replay\"]",
            "worlds = [\"sim\", \"prod\"]",
        )),
        218,
        "`worlds` value \"prod\" is not one of sim | replay | shadow | real",
    );
    let empty = parse(
        "fixture.toml",
        golden_text()
            .replace("worlds = [\"sim\", \"replay\"]", "worlds = []")
            .as_bytes(),
    );
    assert!(empty.is_ok(), "worlds = [] passes");
}

#[test]
fn latency_class_enum_rejects_unknown() {
    has(
        &refused(&golden_text().replace("\"async_job\"", "\"slow\"")),
        218,
        "`latency_class` \"slow\" is not one of fast_sync | bounded_sync | async_job",
    );
}

#[test]
fn dry_run_enum_rejects_unknown() {
    has(
        &refused(&golden_text().replace("dry_run = \"required\"", "dry_run = \"maybe\"")),
        218,
        "`dry_run` \"maybe\" is not one of required | available | n/a",
    );
}

#[test]
fn exit_1_refused() {
    let f = validate_with(
        &row_text("substrate probe one", "substrate", "")
            .replace("exits = [0, 2]", "exits = [0, 1, 2]"),
    );
    has(
        &f,
        218,
        "verb `substrate probe one`: `exits` value 1 is not a spine §S10 exit",
    );
}

#[test]
fn unknown_refusal_code_refused() {
    let f = validate_with(&row_text("substrate probe one", "substrate", "").replace(
        "[\"FFOREST-REF-110\"]",
        "[\"FFOREST-REF-999\", \"REF-110\"]",
    ));
    has(
        &f,
        218,
        "`refusals` code `FFOREST-REF-999` is not in registries/refusals.toml",
    );
    has(
        &f,
        218,
        "`refusals` value \"REF-110\" is not \"FFOREST-REF-nnn\"",
    );
}

#[test]
fn cluster_not_listed_refused() {
    let f = validate_with(&row_text("timber stand show", "timber", ""));
    has(
        &f,
        218,
        "`cluster` `timber` is not one of the 24 clusters or the 7 root words",
    );
}

#[test]
fn root_word_cluster_accepted() {
    let f = validate_with(&row_text("brief stand", "brief", ""));
    assert!(
        f.is_empty(),
        "a root row `brief stand` with cluster `brief` (B3D-WP-09-06): {f:#?}"
    );
    let f = validate_with(&row_text("brief", "brief", ""));
    assert!(
        f.is_empty(),
        "`<root> [<noun…>]`: the bare root is a row: {f:#?}"
    );
}

#[test]
fn cluster_set_is_31_values() {
    let set = cluster_set();
    assert_eq!(set.len(), 31);
    assert!(CLUSTERS.iter().chain(ROOTS.iter()).all(|c| set.contains(c)));
}

#[test]
fn name_not_cluster_prefixed_refused() {
    let f = validate_with(
        &row_text("campaign gym close", "gym", "")
            .replace("profile = \"core\"", "profile = \"gym\""),
    );
    has(
        &f,
        218,
        "verb `campaign gym close`: `name` must start with its cluster",
    );
    let f = validate_with(
        &row_text("gym", "gym", "").replace("profile = \"core\"", "profile = \"gym\""),
    );
    has(&f, 218, "`name` `gym` has no action");
}

#[test]
fn runs_as_optional_parses() {
    let absent = parse("f", row_text("brief", "brief", "").as_bytes()).expect("absent");
    assert_eq!(absent.verbs[0].runs_as, None);
    for (text, want) in [
        ("[]", Some(vec![])),
        (
            "[\"fforest-mirror\"]",
            Some(vec!["fforest-mirror".to_owned()]),
        ),
    ] {
        let t = row_text("brief", "brief", "")
            .replace("milestone = ", &format!("runs_as = {text}\nmilestone = "));
        assert_eq!(
            parse("f", t.as_bytes()).expect("parses").verbs[0].runs_as,
            want
        );
    }
}

#[test]
fn arg_id_kind_optional_parses() {
    let reg = parse(SCHEMA_GOLDEN, golden_text().as_bytes()).expect("golden");
    let kinds: Vec<Option<&str>> = reg.verbs[0]
        .args
        .iter()
        .map(|a| a.id_kind.as_deref())
        .collect();
    assert_eq!(kinds, [Some("CampaignId"), None, None]);
}

#[test]
fn positional_arg_name_parses() {
    let reg = real();
    let cc = reg
        .verbs
        .iter()
        .find(|v| v.name == "substrate crate contract")
        .expect("row");
    assert_eq!(cc.args[0].name, "<crate>");
    assert!(
        arg_name_ok("<crate>")
            && arg_name_ok("--section")
            && !arg_name_ok("crate")
            && !arg_name_ok("-s")
    );
}

#[test]
fn inline_table_refused_527() {
    let t = golden_text()
        .replace(
            "[verb.id_discovery]\ncampaign = \"gym campaign status\"\n",
            "",
        )
        .replace(
            "next_action = ",
            "id_discovery = { campaign = \"gym campaign status\" }\nnext_action = ",
        );
    let f = refused(&t);
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].code, 527, "{f:#?}");
}

#[test]
fn subtable_mappings_parse() {
    let reg = real();
    let by = |n: &str| reg.verbs.iter().find(|v| v.name == n).expect(n).clone();
    assert_eq!(
        by("substrate lift verify").id_discovery,
        [("lift".to_owned(), "substrate lift list".to_owned())]
    );
    assert_eq!(
        by("substrate status").id_discovery,
        [("closure".to_owned(), "substrate status".to_owned())]
    );
    assert!(matches!(
        by("substrate drift record").mcp,
        Mcp::Excluded { .. }
    ));
    let t = golden_text().replace(
        "[verb.mcp]\nprofile",
        "[verb.mcp]\nexcluded = \"x\"\nprofile",
    );
    has(&refused(&t), 218, "`excluded` must be a subtable");
}

// ------------------------------------------------------------------------------------------------ staged rows

/// The B3D-WP-00-20 values (as amended by B3D-FINAL-01 and B3D-WP-09-25), written out independently of the file.
fn decided() -> Vec<Verb> {
    let row = |name: &str,
               kind: Kind,
               out: Option<&str>,
               lat: Latency,
               refs: &[u16],
               exits: &[u8],
               disc: &[(&str, &str)],
               args: &[&str],
               next: &str,
               example: &str,
               mistake: &str| Verb {
        name: name.into(),
        aliases: vec![],
        cluster: "substrate".into(),
        runs_as: None,
        milestone: Milestone::M0,
        kind,
        action_class: String::new(),
        worlds: vec![World::Sim, World::Replay, World::Shadow, World::Real],
        caveats: vec![],
        input_schema: name.into(),
        output_schema: out.unwrap_or(name).into(),
        latency_class: lat,
        default_timeout_s: 30,
        pagination_supported: false,
        batch_stdin_supported: false,
        refusals: refs.iter().map(|c| format!("FFOREST-REF-{c}")).collect(),
        exits: exits.to_vec(),
        idempotency: "none (read)".into(),
        dry_run: DryRun::NotApplicable,
        confirm_digest_required: false,
        examples: vec![example.into()],
        mistakes: vec![mistake.into()],
        dont: vec![],
        next_action: next.into(),
        id_discovery: disc
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
        mcp: Mcp::Tool {
            profile: "core".into(),
            cluster: "substrate".into(),
        },
        args: args
            .iter()
            .map(|a| Arg {
                name: (*a).into(),
                id_kind: None,
                grant_flag: false,
            })
            .collect(),
        dangerous: vec![],
    };
    let (r, p) = (Kind::Read, Kind::Prepare);
    let (fast, bounded) = (Latency::FastSync, Latency::BoundedSync);
    let mut record = row(
        "substrate drift record",
        p,
        Some("FMT-DRIFT-1"),
        bounded,
        &[110, 527],
        &[0, 2, 5, 8],
        &[],
        &["--since"],
        "",
        "fforest substrate drift record --since <date> --dry-run",
        "Omitting --dry-run when previewing a drift record or re-pinning without admitted gates.",
    );
    record.idempotency = "quarter+probe".into();
    record.dry_run = DryRun::Available;
    record.dont = vec!["re-pin without admitted gates (P-6 records NoOp)".into()];
    record.mcp = Mcp::Excluded {
        reason: DRIFT_RECORD_EXCLUDED.into(),
    };
    let mut staged_rows = vec![
        row(
            "substrate crate contract",
            r,
            None,
            fast,
            &[110, 525, 527],
            &[0, 2, 8],
            &[("crate", "substrate scope status")],
            &["<crate>", "--section"],
            "",
            "fforest substrate crate contract <crate> --section refusals",
            "Passing an unlisted crate name or an unknown contract section heading.",
        ),
        row(
            "substrate drift",
            r,
            None,
            bounded,
            &[110, 527],
            &[0, 2, 5, 8],
            &[],
            &["--since"],
            "fforest substrate drift record",
            "fforest substrate drift --since <date>",
            "Treating a drift report as an automatic re-pin without running substrate drift record.",
        ),
        record,
        row(
            "substrate lift list",
            r,
            Some("FMT-LIFT-1"),
            fast,
            &[110, 527],
            &[0, 2, 8],
            &[],
            &["--id"],
            "",
            "fforest substrate lift list --id L-03",
            "Assuming a lift ID exists without checking registries/lifts.toml via lift list.",
        ),
        row(
            "substrate lift verify",
            r,
            None,
            bounded,
            &[110, 519, 527, 529],
            &[0, 2, 8],
            &[("lift", "substrate lift list")],
            &["--id"],
            "",
            "fforest substrate lift verify --id L-03",
            "Editing a lifted file in place instead of updating the registered patch (519).",
        ),
        row(
            "substrate scope status",
            r,
            None,
            fast,
            &[110, 527],
            &[0, 2, 8],
            &[],
            &[],
            "",
            "fforest substrate scope status --json",
            "Expecting scope status to ratify a milestone unlock or mutate registries/allowlist.toml.",
        ),
        row(
            "substrate status",
            r,
            None,
            fast,
            &[110, 527],
            &[0, 2, 8],
            &[("closure", "substrate status")],
            &["--closure"],
            "",
            "fforest substrate status --closure <id> --json",
            "Passing a crate name instead of a registered closure ID to --closure.",
        ),
    ];
    // Recomputed §29.4 MCP packing for 10 MCP substrate rows (BD-821): first 7 -> substrate.read.1, rest -> substrate.read.2.
    for v in &mut staged_rows {
        if let Mcp::Tool { cluster, .. } = &mut v.mcp {
            *cluster = match v.name.as_str() {
                "substrate crate contract" | "substrate drift" | "substrate lift list" => {
                    "substrate.read.1".into()
                }
                _ => "substrate.read.2".into(),
            };
        }
    }
    staged_rows
}

#[test]
fn seven_staged_rows_present_and_valid() {
    let reg = real();
    let mut expected_substrate: Vec<&str> = STAGED
        .iter()
        .chain(BUILT_SUBSTRATE_CARDS.iter())
        .copied()
        .collect();
    expected_substrate.sort();
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "substrate")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        expected_substrate
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "ledger")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_LEDGER
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "claim")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_CLAIM
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "units")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_UNITS
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "data")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_DATA
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "forecast")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_FORECAST
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "forest")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_FOREST
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "landbase")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_LANDBASE
    );
    assert_eq!(
        reg.verbs
            .iter()
            .filter(|v| v.cluster == "robot-docs")
            .map(|v| v.name.as_str())
            .collect::<Vec<_>>(),
        BUILT_ROBOT_DOCS
    );
    assert_eq!(
        reg.verbs.len(),
        STAGED.len()
            + BUILT_SUBSTRATE_CARDS.len()
            + BUILT_CLAIM.len()
            + BUILT_LEDGER.len()
            + BUILT_UNITS.len()
            + BUILT_DATA.len()
            + BUILT_FORECAST.len()
            + BUILT_FOREST.len()
            + BUILT_LANDBASE.len()
            + BUILT_ROBOT_DOCS.len()
    );
    assert_eq!(validate(REGISTRY, &reg, &codes()), Vec::new());
    assert_eq!(
        real_text().into_bytes(),
        to_file(&reg),
        "the file is HEADER + its canonical rows"
    );
}

#[test]
fn verbs_rows_four_m0_card_ask_and_b3d_14_10() {
    let reg = real();
    for (name, kind, out_schema, lat, next_act) in [
        ("substrate ask list", Kind::Read, "FMT-ASK-1", Latency::FastSync, ""),
        (
            "substrate card explain",
            Kind::Explain,
            "substrate card explain",
            Latency::FastSync,
            "fforest substrate ask list --repo frankensim",
        ),
        (
            "substrate card show",
            Kind::Read,
            "substrate card show",
            Latency::FastSync,
            "",
        ),
        (
            "substrate card verify",
            Kind::Read,
            "FMT-GATEREC-1",
            Latency::BoundedSync,
            "",
        ),
    ] {
        let v = reg
            .verbs
            .iter()
            .find(|v| v.name == name)
            .unwrap_or_else(|| panic!("missing BD-821 row `{name}`"));
        assert_eq!(v.milestone, Milestone::M0);
        assert_eq!(v.kind, kind);
        assert_eq!(v.output_schema, out_schema);
        assert_eq!(v.latency_class, lat);
        assert_eq!(v.next_action, next_act);
        assert_eq!(
            v.mcp,
            Mcp::Tool {
                profile: "core".into(),
                cluster: "substrate.read.1".into()
            }
        );
    }
}

#[test]
fn verbs_rows_units() {
    let reg = real();
    let unit_rows: Vec<&Verb> = reg.verbs.iter().filter(|v| v.cluster == "units").collect();
    assert_eq!(unit_rows.len(), 7);
    assert_eq!(
        packing_findings(REGISTRY, &reg.verbs, "units"),
        Vec::new(),
        "7 units rows must pack cleanly into cluster `units`"
    );
    for v in &unit_rows {
        assert_eq!(v.milestone, Milestone::M0, "row `{}`", v.name);
        assert_eq!(v.kind, Kind::Read, "row `{}`", v.name);
        assert_eq!(v.action_class, "", "row `{}`", v.name);
        assert_eq!(
            v.worlds,
            vec![World::Sim, World::Replay, World::Shadow, World::Real],
            "row `{}`",
            v.name
        );
        assert_eq!(v.latency_class, Latency::FastSync, "row `{}`", v.name);
        assert_eq!(v.default_timeout_s, 10, "row `{}`", v.name);
        assert!(!v.batch_stdin_supported, "row `{}`", v.name);
        assert_eq!(v.idempotency, "", "row `{}`", v.name);
        assert!(!v.confirm_digest_required, "row `{}`", v.name);
        assert_eq!(
            v.pagination_supported,
            v.name == "units cards",
            "row `{}`",
            v.name
        );
        assert_eq!(
            v.dry_run,
            if v.name == "units map" {
                DryRun::Available
            } else {
                DryRun::NotApplicable
            },
            "row `{}`",
            v.name
        );
        assert!(
            v.refusals.iter().any(|r| r == "FFOREST-REF-110"),
            "row `{}` must list 110",
            v.name
        );
    }
    let map_row = unit_rows
        .iter()
        .find(|v| v.name == "units map")
        .expect("units map row");
    for code in [
        "FFOREST-REF-105",
        "FFOREST-REF-106",
        "FFOREST-REF-107",
        "FFOREST-REF-109",
        "FFOREST-REF-110",
        "FFOREST-REF-113",
        "FFOREST-REF-210",
    ] {
        assert!(
            map_row.refusals.iter().any(|r| r == code),
            "units map missing refusal {code}"
        );
    }
    // Verify refusal rows 105, 106 and 109 resolve their fix_cmd to `units cards`.
    let ref_bytes = fs::read(repo().join(refusals::REGISTRY)).expect("refusals");
    let ref_doc = toml::parse(refusals::REGISTRY, &ref_bytes).expect("subset");
    let ref_reg = refusals::decode(&ref_doc).expect("decodes");
    let verb_names = names(&reg);
    let cards_row = unit_rows
        .iter()
        .find(|v| v.name == "units cards")
        .expect("units cards row");
    let cards_flags: BTreeSet<&str> = cards_row.args.iter().map(|a| a.name.as_str()).collect();
    assert!(cards_flags.contains("--from"));
    assert!(cards_flags.contains("--to"));
    for code in [105_u16, 106, 109] {
        let row = ref_reg
            .refusals
            .iter()
            .find(|r| r.code == code)
            .expect("refusal row");
        let cmd = row.fix_cmd.as_deref().expect("fix_cmd present");
        assert!(
            cmd.starts_with("fforest units cards "),
            "code {code} fix_cmd {cmd:?} should point to units cards"
        );
        assert!(verb_names.contains("units cards"));
    }
}

#[test]
fn staged_rows_match_decided_values() {
    let reg = real();
    let expected = decided();
    assert_eq!(expected.len(), STAGED.len());
    for want in expected {
        let got = reg
            .verbs
            .iter()
            .find(|v| v.name == want.name)
            .expect("each staged row is present by its canonical name");
        assert_eq!(*got, want, "row `{}`", want.name);
    }
}

#[test]
fn drift_record_output_schema_is_fmt_drift_1() {
    assert_eq!(
        real()
            .verbs
            .iter()
            .find(|v| v.name == "substrate drift record")
            .expect("row")
            .output_schema,
        "FMT-DRIFT-1"
    );
}

#[test]
fn lift_list_output_schema_is_fmt_lift_1() {
    assert_eq!(
        real()
            .verbs
            .iter()
            .find(|v| v.name == "substrate lift list")
            .expect("row")
            .output_schema,
        "FMT-LIFT-1"
    );
}

#[test]
fn mcp_cluster_recomputed_from_packing() {
    // Live registry has 11 MCP substrate rows (> 7): any row keeping unsplit `substrate` is stale.
    let stale = row_text("substrate host list", "substrate", "");
    let f = validate_with(&stale);
    assert_eq!(f.len(), 1, "unsplit `substrate` row is stale: {f:#?}");
    has(
        &f,
        218,
        "verb `substrate host list`: [verb.mcp] cluster is `substrate`, but the MCP `substrate` bucket holds 12 rows (> 7)",
    );
    // On a 6-row staged subset (≤ 7), the packing gives exactly `substrate` and rejects `substrate.read`.
    let mut staged_only = real();
    staged_only
        .verbs
        .retain(|v| !BUILT_SUBSTRATE_CARDS.contains(&v.name.as_str()));
    for v in &mut staged_only.verbs {
        if v.cluster == "substrate"
            && let Mcp::Tool { cluster, .. } = &mut v.mcp
        {
            *cluster = "substrate".into();
        }
    }
    assert_eq!(validate("fixture.toml", &staged_only, &codes()), Vec::new());
    if let Some(v) = staged_only
        .verbs
        .iter_mut()
        .find(|v| v.name == "substrate crate contract")
    {
        v.mcp = Mcp::Tool {
            profile: "core".into(),
            cluster: "substrate.read".into(),
        };
    }
    has(
        &validate("fixture.toml", &staged_only, &codes()),
        218,
        "verb `substrate crate contract`: [verb.mcp] cluster is `substrate.read`; the §29.4 packing of the 6 MCP `substrate` rows (≤ 7) gives `substrate`",
    );
}

#[test]
fn substrate_reads_profile_core() {
    let reg = real();
    let reads: Vec<&Verb> = reg
        .verbs
        .iter()
        .filter(|v| {
            v.cluster == "substrate" && matches!(v.kind, Kind::Read | Kind::Explain)
        })
        .collect();
    assert_eq!(reads.len(), 10);
    for (idx, v) in reads.iter().enumerate() {
        let want_cluster = if idx < 7 {
            "substrate.read.1"
        } else {
            "substrate.read.2"
        };
        assert_eq!(
            v.mcp,
            Mcp::Tool {
                profile: "core".into(),
                cluster: want_cluster.into()
            },
            "{}",
            v.name
        );
    }
}

#[test]
fn drift_record_mcp_excluded() {
    let reg = real();
    let v = reg
        .verbs
        .iter()
        .find(|v| v.name == "substrate drift record")
        .expect("row");
    assert_eq!(v.mcp, Mcp::Excluded { reason: "writes the quarterly drift record through xtask in the checkout (B3D-LEAD-21c); not an agent tool".into() });
    let bucket = reg
        .verbs
        .iter()
        .filter(|v| v.cluster == "substrate" && matches!(v.mcp, Mcp::Tool { .. }))
        .count();
    assert_eq!(bucket, 11, "drift record is left out of the packing");
}

#[test]
fn substrate_profile_refused() {
    let t = replace_real_row(
        "substrate crate contract",
        "profile = \"core\"",
        "profile = \"substrate\"",
    );
    let reg = parse("fixture.toml", t.as_bytes()).expect("decodes");
    has(
        &validate("fixture.toml", &reg, &codes()),
        218,
        "[verb.mcp] profile `substrate` is not a §29.9 profile (core, ops, land, gym, finance, steward)",
    );
    let t = replace_real_row(
        "substrate crate contract",
        "profile = \"core\"",
        "profile = \"ops\"",
    );
    let reg = parse("fixture.toml", t.as_bytes()).expect("decodes");
    has(
        &validate("fixture.toml", &reg, &codes()),
        218,
        "[verb.mcp] profile `ops`: substrate rows project to `core` (B3D-FINAL-01)",
    );
}

#[test]
fn verb_args_verb_specific_grant_false() {
    let reg = real();
    for v in &reg.verbs {
        for a in &v.args {
            assert!(!a.grant_flag, "{} {}", v.name, a.name);
            assert!(
                ![
                    "--json",
                    "--dry-run",
                    "--ndjson",
                    "--color",
                    "--world",
                    "--progress"
                ]
                .contains(&a.name.as_str()),
                "derived flag listed on {}",
                v.name
            );
            let expected_id_kind = match (v.name.as_str(), a.name.as_str()) {
                ("ledger cas get" | "ledger cas verify", "<digest>") => Some("Digest32"),
                ("ledger cert show", "<digest>") | ("ledger replay", "<certificate>") => {
                    Some("CertRef")
                }
                ("ledger replay", "--campaign") => Some("CampaignId"),
                _ => None,
            };
            assert_eq!(
                a.id_kind.as_deref(),
                expected_id_kind,
                "{} {}",
                v.name,
                a.name
            );
        }
        let expected_runs_as: Option<&[&str]> = match v.name.as_str() {
            "data exchange promote"
            | "data exchange withdraw"
            | "data mirror"
            | "data resolver snapshot" => Some(&["fforest-mirror"]),
            "forecast investigate close" => Some(&["human"]),
            "ledger anchor" => Some(&["ledger:operator"]),
            "ledger act commit" | "ledger act digest" => Some(&[]),
            _ => None,
        };
        let actual_runs_as: Option<Vec<&str>> = v
            .runs_as
            .as_ref()
            .map(|r| r.iter().map(String::as_str).collect());
        assert_eq!(
            actual_runs_as.as_deref(),
            expected_runs_as,
            "unexpected runs_as on {}",
            v.name
        );
    }
    let cc = reg
        .verbs
        .iter()
        .find(|v| v.name == "substrate crate contract")
        .expect("row");
    assert_eq!(
        cc.args.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
        ["<crate>", "--section"]
    );
}

// ------------------------------------------------------------------------------------------------ omission, milestone

#[test]
fn omission_missing_row_refused() {
    let t: String = blocks(&real_text())
        .into_iter()
        .filter(|b| !b.contains("name = \"substrate lift list\""))
        .collect();
    let reg = parse("fixture.toml", t.as_bytes()).expect("decodes");
    let f = validate("fixture.toml", &reg, &codes());
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(
        f[0].to_string(),
        "FFOREST-REF-218 DigestMismatch: fixture.toml: staged row `substrate lift list` is missing (one of the seven B3D-WP-00-20 substrate rows)"
    );
}

#[test]
fn omission_missing_field_refused() {
    let t = real_text().replace("idempotency = \"quarter+probe\"\n", "");
    let f = refused(&t);
    assert_eq!(f.len(), 1, "{f:#?}");
    assert_eq!(
        f[0].to_string(),
        "FFOREST-REF-218 DigestMismatch: fixture.toml verb `substrate drift record`: missing required field `idempotency`"
    );
}

#[test]
fn invalid_milestone_m5_refused() {
    let t = replace_real_row(
        "substrate crate contract",
        "milestone = \"M0\"",
        "milestone = \"M5\"",
    );
    has(
        &refused(&t),
        218,
        "verb `substrate crate contract`: `milestone` \"M5\" is not one of M0 | M1 | M2 | M3 | M4",
    );
}

/// check-allowlist over the active row's crates with `crates/fforest-cli/src/verbs/` present: the real rows plus an M3 row
/// `carbon stock show`, and a placement manifest giving that row `built`.
fn placement_refusals(built: &[&str]) -> Vec<String> {
    let file = allow();
    let text = format!(
        "{}{}",
        real_text(),
        row_text("carbon stock show", "carbon", "")
            .replace("milestone = \"M0\"", "milestone = \"M3\"")
            .replace("profile = \"core\"", "profile = \"steward\"")
    );
    let names: Vec<(ClosureId, String)> = file
        .row(file.active)
        .expect("active")
        .crates
        .iter()
        .flat_map(|(c, ns)| ns.iter().map(|n| (*c, n.clone())))
        .collect();
    let mut inv = inventory_of(&names);
    inv.verbs_dir = true;
    inv.verbs = allowlist::read_verbs(text.as_bytes()).expect("read_verbs");
    let mut rows: Vec<(String, Milestone)> = inv.verbs.clone();
    rows.sort();
    let mut p = String::new();
    for (n, m) in rows {
        let b: &[&str] = if m == Milestone::M3 {
            built
        } else if m > Milestone::M0 {
            &allowlist::BUILT_LOCKED
        } else {
            &allowlist::BUILT_FULL
        };
        p.push_str(&format!(
            "[[verb]]\nname = \"{n}\"\nmilestone = \"{m}\"\nbuilt = [{}]\n",
            b.iter()
                .map(|x| format!("\"{x}\""))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    inv.placement = Some(p.into_bytes());
    let approval = |path: &str| fs::read(repo().join(path)).ok();
    allowlist::evaluate(&file, &inv, &approval)
        .refusals
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn placement_m3_row_built_dispatch_refuses_523() {
    let r = placement_refusals(&["dispatch"]);
    assert!(
        !r.is_empty() && r.iter().all(|x| x.starts_with("FFOREST-REF-523")),
        "{r:#?}"
    );
    assert!(
        r.iter()
            .any(|x| x.contains("verb `carbon stock show` (M3, ceiling M0) built [\"dispatch\"]")),
        "{r:#?}"
    );
}

#[test]
fn placement_m3_row_locked_name_passes() {
    assert_eq!(
        placement_refusals(&allowlist::BUILT_LOCKED),
        Vec::<String>::new()
    );
}

// ------------------------------------------------------------------------------------------------ probes

#[test]
fn probe_lift_verify_519() {
    let base = scratch("519-observed");
    match probe_519_at(&Git::default(), &base) {
        ProbeResult::Observed(line) => assert!(
            line.starts_with("FFOREST-REF-519 LiftDrift: L-01 `crates/fs-probe/src/lib.rs`")
                && line.contains("differs from the replayed origin at byte"),
            "{line}"
        ),
        other => panic!("{other:?}"),
    }
    assert!(!base.try_exists().unwrap());
}

#[test]
fn probe_lift_never_claims_an_existing_directory() {
    let base = scratch("519-occupied");
    fs::create_dir(&base).unwrap();
    let marker = base.join("marker");
    fs::write(&marker, b"occupied").unwrap();
    assert!(matches!(
        probe_519_at(&Git::default(), &base),
        ProbeResult::Unchecked(_)
    ));
    assert_eq!(fs::read(&marker).unwrap(), b"occupied");
    fs::remove_file(marker).unwrap();
    fs::remove_dir(base).unwrap();
}

#[test]
fn probe_check_allowlist_523() {
    match probe_523(&repo(), &allow()) {
        ProbeResult::Observed(line) => assert!(line.starts_with("FFOREST-REF-523"), "{line}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn probe_crate_contract_525() {
    match probe_525() {
        ProbeResult::Observed(line) => assert_eq!(
            line,
            "FFOREST-REF-525 ContractIncomplete: probe/CONTRACT.md: missing heading `## Split or retirement`"
        ),
        other => panic!("{other:?}"),
    }
}

#[test]
fn real_tree_static_passes_with_three_probes() {
    let file = allow();
    let o = evaluate(
        &repo(),
        REGISTRY,
        real_text().as_bytes(),
        &codes(),
        &Probes {
            git: Some(Git::default()),
            allow: Some(&file),
        },
    );
    assert_eq!(
        (o.exit(), o.rows, o.staged),
        (
            0,
            STAGED.len()
                + BUILT_SUBSTRATE_CARDS.len()
                + BUILT_CLAIM.len()
                + BUILT_LEDGER.len()
                + BUILT_UNITS.len()
                + BUILT_DATA.len()
                + BUILT_FORECAST.len()
                + BUILT_FOREST.len()
                + BUILT_LANDBASE.len()
                + BUILT_ROBOT_DOCS.len(),
            STAGED.len()
        ),
        "{o:#?}"
    );
    for code in ["probe 519", "probe 523", "probe 525"] {
        assert!(
            o.notes
                .iter()
                .any(|n| n.starts_with(code) && n.contains(": observed: FFOREST-REF-")),
            "{code}: {:#?}",
            o.notes
        );
    }
    assert!(report(&o).ends_with(
        "check-verbs --static: ok: 91 rows (7 of 7 staged substrate rows), 0 refusals, 0 unchecked\n"
    ));
}

#[test]
fn probe_skipped_when_its_row_is_absent() {
    let t: String = blocks(&real_text())
        .into_iter()
        .filter(|b| !b.contains("name = \"substrate lift verify\""))
        .collect();
    let o = evaluate(
        &repo(),
        "fixture.toml",
        t.as_bytes(),
        &codes(),
        &Probes {
            git: Some(Git::default()),
            allow: None,
        },
    );
    assert!(
        !o.notes.iter().any(|n| n.starts_with("probe 519")),
        "{:#?}",
        o.notes
    );
    assert!(o.notes.iter().any(|n| n.starts_with("probe 525")));
    has(
        &o.findings,
        218,
        "staged row `substrate lift verify` is missing",
    );
}

// ------------------------------------------------------------------------------------------------ drift output

fn drift_fixture() -> (Vec<u8>, Vec<u8>) {
    let dir = repo().join("crates/xtask/tests/fixtures/verbs");
    (
        fs::read(dir.join("drift_record.json")).expect("record"),
        fs::read(dir.join("drift_probe.json")).expect("probe"),
    )
}

#[test]
fn drift_output_sorted_sibling_moves() {
    let (r, p) = drift_fixture();
    assert_eq!(check_drift("record.json", &r, &p), Vec::new());
    let mut rec = drift::decode_record(&r).expect("record");
    rec.moves.swap(0, 1);
    let bytes = p8::encode(&drift::record_json(&rec)).expect("p8");
    let f = check_drift("record.json", &bytes, &p);
    has(
        &f,
        218,
        "record.json: record moves 1 and 2 are not strictly sorted by (row, kind, from, to, anchor): (FF-ASUP-00, ToolchainChanged",
    );
    // A duplicate move is not strictly sorted either.
    let mut rec = drift::decode_record(&r).expect("record");
    rec.moves[1] = rec.moves[0].clone();
    let f = check_drift(
        "record.json",
        &p8::encode(&drift::record_json(&rec)).expect("p8"),
        &p,
    );
    has(&f, 218, "record moves 1 and 2 are not strictly sorted");
}

#[test]
fn drift_output_probe_digest_matches() {
    let (r, p) = drift_fixture();
    let rec = drift::decode_record(&r).expect("record");
    let probe = drift::decode_probe(&p).expect("probe");
    // b3sum 1.8.7: `b3sum --no-names --derive-key FMT-DRIFT-1/probe drift_probe.json`.
    let b3sum = "9d540262f6eb1bb3660decd04d8189911f1e729882ca1ac808b1ead992229846";
    assert_eq!(
        drift::probe_digest(&probe)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        b3sum
    );
    assert_eq!(rec.probe, drift::probe_digest(&probe));
    assert_eq!(
        p8::encode(&drift::probe_json(&probe)).expect("p8"),
        p,
        "the probe re-encodes to its bytes"
    );
    let mut other = probe.clone();
    other.host = "another-host".into();
    let p2 = p8::encode(&drift::probe_json(&other)).expect("p8");
    has(
        &check_drift("record.json", &r, &p2),
        218,
        &format!(
            "record `probe` is {b3sum}, derive_key(\"FMT-DRIFT-1/probe\") of the P-8 probe JSON is "
        ),
    );
}

// ------------------------------------------------------------------------------------------------ contracts arm

fn verb_source(reg: &VerbRegistry) -> Vec<Box<dyn CitationSource>> {
    vec![Box::new(VerbNames { names: names(reg) })]
}

fn contract(body: &str) -> String {
    contracts::HEADINGS
        .iter()
        .map(|h| format!("## {h}\n\n{body}\n\n"))
        .collect()
}

#[test]
fn dangling_verb_citation_refuses_525() {
    let text = contract("Reach it with `fforest substrate nope --json`.");
    let f = contracts::check_text("x/CONTRACT.md", &text, &verb_source(&real()));
    assert_eq!(f.len(), 9, "one per section");
    assert_eq!(
        f[0].to_string(),
        "FFOREST-REF-525 ContractIncomplete: x/CONTRACT.md:3: dangling verb citation `fforest substrate nope --json`"
    );
    let ok =
        contract("See `fforest substrate lift verify --id L-08` and `fforest substrate status`.");
    assert_eq!(
        contracts::check_text("x/CONTRACT.md", &ok, &verb_source(&real())),
        Vec::new()
    );
}

#[test]
fn alias_citation_resolves() {
    let t = format!(
        "{}{}",
        real_text(),
        row_text("substrate host list", "substrate", "")
            .replace("aliases = []", "aliases = [\"substrate hosts\"]")
    );
    let reg = parse("f", t.as_bytes()).expect("decodes");
    assert!(names(&reg).contains("substrate hosts"));
    assert_eq!(
        contracts::check_text(
            "x",
            &contract("`fforest substrate hosts`"),
            &verb_source(&reg)
        ),
        Vec::new()
    );
}

#[test]
fn locked_name_citation_resolves() {
    // A row above the verb ceiling is a locked name: still a row, so its name resolves.
    let t = format!(
        "{}{}",
        real_text(),
        row_text("carbon stock show", "carbon", "")
            .replace("milestone = \"M0\"", "milestone = \"M3\"")
    );
    let reg = parse("f", t.as_bytes()).expect("decodes");
    assert_eq!(
        contracts::check_text(
            "x",
            &contract("`fforest carbon stock show <stand>`"),
            &verb_source(&reg)
        ),
        Vec::new()
    );
}

#[test]
fn citation_words_stop_at_flag_or_placeholder() {
    assert_eq!(
        cited_verb("fforest substrate crate contract <crate>").as_deref(),
        Some("substrate crate contract")
    );
    assert_eq!(
        cited_verb("fforest substrate lift verify --id L-03").as_deref(),
        Some("substrate lift verify")
    );
    assert_eq!(
        cited_verb("fforest substrate status [--closure <id>]").as_deref(),
        Some("substrate status")
    );
    assert_eq!(
        cited_verb("fforest --version"),
        None,
        "no verb words: not a verb citation"
    );
    assert_eq!(cited_verb("fforesting it"), None);
    // Fenced blocks and unterminated spans are not code spans.
    let text = "```\n`fforest nope`\n```\nan `unterminated fforest nope\n";
    assert!(
        VerbNames {
            names: BTreeSet::new()
        }
        .citations(text)
        .is_empty()
    );
}

// ------------------------------------------------------------------------------------------------ property

#[test]
fn property_row_permutations_parse_and_encode_identically() {
    // Seed 0x00FF_0018: 50 random permutations of all registered row blocks.
    let text = real_text();
    let base = blocks(&text);
    let want = to_file(&real());
    let mut state = 0x00FF_0018_u64;
    for _ in 0..50 {
        let mut b = base.clone();
        for i in (1..b.len()).rev() {
            let j = (splitmix(&mut state) % (i as u64 + 1)) as usize;
            b.swap(i, j);
        }
        let reg = parse("fixture.toml", b.concat().as_bytes()).expect("a permutation decodes");
        let set: BTreeSet<String> = reg.verbs.iter().map(|v| format!("{v:?}")).collect();
        assert_eq!(set, real().verbs.iter().map(|v| format!("{v:?}")).collect());
        assert_eq!(to_file(&reg), want);
    }
}

// ------------------------------------------------------------------------------------------------ BD-070 ledger verb row checks

fn real_ledger<'a>(reg: &'a VerbRegistry, name: &str) -> &'a Verb {
    reg.verbs
        .iter()
        .find(|v| v.name == name)
        .unwrap_or_else(|| panic!("missing ledger row `{name}`"))
}

#[test]
fn ledger_rows_present() {
    let reg = real();
    let names: Vec<&str> = reg
        .verbs
        .iter()
        .filter(|v| v.cluster == "ledger")
        .map(|v| v.name.as_str())
        .collect();
    assert_eq!(names, BUILT_LEDGER);
    for name in BUILT_LEDGER {
        let row = real_ledger(&reg, name);
        assert_eq!(row.milestone, Milestone::M0, "{name}");
        assert_eq!(row.cluster, "ledger", "{name}");
    }
}

#[test]
fn ledger_rows_schema_valid() {
    let reg = real();
    assert_eq!(validate(REGISTRY, &reg, &codes()), Vec::new());
    assert_eq!(packing_findings(REGISTRY, &reg.verbs, "ledger"), Vec::new());
}

#[test]
fn anchor_is_admin_and_mcp_excluded() {
    let reg = real();
    let anchor = real_ledger(&reg, "ledger anchor");
    assert_eq!(anchor.kind, Kind::Admin);
    assert_eq!(
        anchor.mcp,
        Mcp::Excluded {
            reason: "admin".to_owned()
        }
    );
}

#[test]
fn anchor_runs_as_ledger_operator() {
    let reg = real();
    let anchor = real_ledger(&reg, "ledger anchor");
    assert_eq!(anchor.runs_as, Some(vec!["ledger:operator".to_owned()]));
    assert!(anchor.refusals.iter().any(|r| r == "FFOREST-REF-330"));
    assert_eq!(real_ledger(&reg, "ledger act commit").runs_as, Some(vec![]));
    assert_eq!(real_ledger(&reg, "ledger act digest").runs_as, Some(vec![]));
    for name in [
        "ledger bundle verify",
        "ledger cas get",
        "ledger cas verify",
        "ledger cert show",
        "ledger head",
        "ledger replay",
        "ledger verify",
    ] {
        assert_eq!(real_ledger(&reg, name).runs_as, None, "{name}");
    }
}

#[test]
fn refusals_exist_in_registry() {
    let reg = real();
    let doc = toml::parse(
        refusals::REGISTRY,
        &fs::read(repo().join(refusals::REGISTRY)).unwrap(),
    )
    .unwrap();
    let cat = refusals::decode(&doc).unwrap();
    let by_code: BTreeMap<u16, u8> = cat.refusals.iter().map(|r| (r.code, r.exit)).collect();
    for name in BUILT_LEDGER {
        let row = real_ledger(&reg, name);
        assert!(row.exits.contains(&0), "{name} missing exit 0");
        for r in &row.refusals {
            let code = refusals::parse_code(r).expect("valid code format");
            let exit = *by_code.get(&code).expect("registered refusal code");
            assert!(
                row.exits.contains(&exit),
                "{name} refusal {r} requires exit {exit} in {:?}",
                row.exits
            );
        }
    }
}

#[test]
fn id_discovery_for_required_ids() {
    let reg = real();
    for name in ["ledger cas get", "ledger cas verify", "ledger cert show"] {
        let row = real_ledger(&reg, name);
        assert_eq!(
            row.id_discovery,
            vec![("digest".to_owned(), "ledger verify --cell C".to_owned())],
            "{name}"
        );
    }
    let replay = real_ledger(&reg, "ledger replay");
    assert_eq!(
        replay.id_discovery,
        vec![(
            "certificate".to_owned(),
            "ledger verify --cell C".to_owned()
        )]
    );
    let bundle = real_ledger(&reg, "ledger bundle verify");
    assert!(bundle.id_discovery.is_empty());
    assert!(bundle.caveats.iter().any(|c| c.contains("FMT-BUNDLE-1")));
}

#[test]
fn decided_fields() {
    let reg = real();
    let all_four = vec![World::Sim, World::Replay, World::Shadow, World::Real];
    let cases: [(&str, Kind, &str, &[&str]); 10] = [
        (
            "ledger act commit",
            Kind::Commit,
            "ledger.act.commit.v1",
            &[
                "FFOREST-REF-110",
                "FFOREST-REF-217",
                "FFOREST-REF-218",
                "FFOREST-REF-238",
                "FFOREST-REF-245",
                "FFOREST-REF-247",
                "FFOREST-REF-325",
            ],
        ),
        (
            "ledger act digest",
            Kind::Read,
            "ledger.act.digest.v1",
            &["FFOREST-REF-110"],
        ),
        (
            "ledger anchor",
            Kind::Admin,
            "ledger.anchor.v1",
            &[
                "FFOREST-REF-110",
                "FFOREST-REF-218",
                "FFOREST-REF-238",
                "FFOREST-REF-245",
                "FFOREST-REF-330",
            ],
        ),
        (
            "ledger bundle verify",
            Kind::Read,
            "ledger.bundle.v1",
            &["FFOREST-REF-110", "FFOREST-REF-218", "FFOREST-REF-225"],
        ),
        (
            "ledger cas get",
            Kind::Read,
            "ledger.cas.v1",
            &["FFOREST-REF-110", "FFOREST-REF-217", "FFOREST-REF-218"],
        ),
        (
            "ledger cas verify",
            Kind::Read,
            "ledger.cas.v1",
            &["FFOREST-REF-110", "FFOREST-REF-217", "FFOREST-REF-218"],
        ),
        (
            "ledger cert show",
            Kind::Read,
            "ledger.cert.v1",
            &["FFOREST-REF-110", "FFOREST-REF-217", "FFOREST-REF-218"],
        ),
        (
            "ledger head",
            Kind::Read,
            "ledger.head.v1",
            &["FFOREST-REF-110", "FFOREST-REF-218"],
        ),
        (
            "ledger replay",
            Kind::Read,
            "ledger.replay.v1",
            &[
                "FFOREST-REF-110",
                "FFOREST-REF-217",
                "FFOREST-REF-218",
                "FFOREST-REF-219",
                "FFOREST-REF-243",
            ],
        ),
        (
            "ledger verify",
            Kind::Read,
            "ledger.verify.v1",
            &["FFOREST-REF-110", "FFOREST-REF-218"],
        ),
    ];
    for (name, kind, out_schema, required_refs) in cases {
        let row = real_ledger(&reg, name);
        assert_eq!(row.kind, kind, "{name}");
        assert_eq!(row.output_schema, out_schema, "{name}");
        assert_eq!(row.default_timeout_s, 30, "{name}");
        if name == "ledger act digest" {
            assert!(row.worlds.is_empty(), "{name}");
        } else {
            assert_eq!(row.worlds, all_four, "{name}");
        }
        for r in required_refs {
            assert!(row.refusals.iter().any(|x| x == r), "{name} missing {r}");
        }
    }
}

#[test]
fn replay_campaign_arg() {
    let reg = real();
    let replay = real_ledger(&reg, "ledger replay");
    let camp = replay
        .args
        .iter()
        .find(|a| a.name == "--campaign")
        .expect("--campaign arg");
    assert_eq!(camp.id_kind.as_deref(), Some("CampaignId"));
    assert!(!camp.grant_flag);
}

#[test]
fn bundle_arg_is_path() {
    let reg = real();
    let bundle = real_ledger(&reg, "ledger bundle verify");
    let arg = bundle
        .args
        .iter()
        .find(|a| a.name == "<bundle>")
        .expect("<bundle> arg");
    assert_eq!(arg.id_kind, None);
    assert!(bundle.caveats.iter().any(|c| c.contains("FMT-BUNDLE-1")));
}

#[test]
fn act_rows_exact() {
    let reg = real();
    let digest = real_ledger(&reg, "ledger act digest");
    assert_eq!(digest.kind, Kind::Read);
    assert!(digest.worlds.is_empty());
    assert_eq!(digest.runs_as, Some(vec![]));
    assert_eq!(digest.input_schema, "ledger.act.body.v1");
    assert_eq!(digest.output_schema, "ledger.act.digest.v1");
    assert_eq!(digest.refusals, vec!["FFOREST-REF-110"]);
    assert_eq!(digest.exits, vec![0, 2]);
    assert_eq!(digest.dry_run, DryRun::NotApplicable);
    assert_eq!(
        digest.mcp,
        Mcp::Tool {
            profile: "gym".to_owned(),
            cluster: "ledger.read.1".to_owned()
        }
    );
    assert_eq!(digest.args.len(), 1);
    assert_eq!(digest.args[0].name, "--body");

    let commit = real_ledger(&reg, "ledger act commit");
    assert_eq!(commit.kind, Kind::Commit);
    assert_eq!(commit.runs_as, Some(vec![]));
    assert_eq!(commit.input_schema, "ledger.act.body.v1");
    assert_eq!(commit.output_schema, "ledger.act.commit.v1");
    assert_eq!(commit.idempotency, "principal+inputs");
    assert_eq!(commit.dry_run, DryRun::Available);
    assert!(!commit.confirm_digest_required);
    assert_eq!(
        commit.mcp,
        Mcp::Excluded {
            reason: "human signature act".to_owned()
        }
    );
    let arg_names: Vec<&str> = commit.args.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(arg_names, vec!["--cell", "--body", "--sig"]);
}

#[test]
fn mcp_read_clusters() {
    let reg = real();
    for name in [
        "ledger act digest",
        "ledger bundle verify",
        "ledger cas get",
        "ledger cas verify",
        "ledger cert show",
        "ledger head",
        "ledger replay",
    ] {
        assert_eq!(
            real_ledger(&reg, name).mcp,
            Mcp::Tool {
                profile: "gym".to_owned(),
                cluster: "ledger.read.1".to_owned()
            },
            "{name}"
        );
    }
    assert_eq!(
        real_ledger(&reg, "ledger verify").mcp,
        Mcp::Tool {
            profile: "gym".to_owned(),
            cluster: "ledger.read.2".to_owned()
        }
    );
}

// ------------------------------------------------------------------------------------------------ BD-452 substrate card contribute registry tests

#[test]
fn verbs_row_card_contribute_fields() {
    let reg = real();
    let matches: Vec<&Verb> = reg
        .verbs
        .iter()
        .filter(|v| v.name == "substrate card contribute")
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "exactly one substrate card contribute row"
    );
    let row = matches[0];
    assert_eq!(row.cluster, "substrate");
    assert_eq!(row.milestone, Milestone::M1);
    assert_eq!(row.kind, Kind::Prepare);
    assert!(row.aliases.is_empty());
    assert!(row.action_class.is_empty());
    assert_eq!(
        row.worlds,
        vec![World::Sim, World::Replay, World::Shadow, World::Real]
    );
    assert!(row.runs_as.as_deref().unwrap_or(&[]).is_empty());
    assert!(row.caveats.is_empty());
    assert_eq!(row.input_schema, "substrate card contribute");
    assert_eq!(row.output_schema, "substrate card contribute");
    assert_eq!(row.latency_class, Latency::BoundedSync);
    assert_eq!(row.default_timeout_s, 30);
    assert!(!row.pagination_supported);
    assert!(!row.batch_stdin_supported);
    assert!(!row.confirm_digest_required);
    assert_eq!(row.idempotency, "pack+pin");
    assert_eq!(row.dry_run, DryRun::Available);
    assert_eq!(row.dont, vec!["post the patch upstream (INV-UA-1)"]);
    assert!(row.next_action.is_empty());
    assert_eq!(
        row.id_discovery
            .iter()
            .find(|(k, _)| k == "pack")
            .map(|(_, v)| v.as_str()),
        Some("fforest substrate ask list")
    );
    assert_eq!(
        row.examples,
        vec!["fforest substrate card contribute --prepare pine-loblolly-fpl-gtr282 --json"]
    );
    assert!(
        row.args
            .iter()
            .any(|a| a.name == "--prepare" && !a.grant_flag)
    );
    assert!(row.args.iter().all(|a| !a.grant_flag));
}

#[test]
fn verbs_row_contribute_exits_match_refusals() {
    let reg = real();
    let row = reg
        .verbs
        .iter()
        .find(|v| v.name == "substrate card contribute")
        .expect("substrate card contribute row");
    assert_eq!(
        row.refusals,
        vec![
            "FFOREST-REF-110",
            "FFOREST-REF-527",
            "FFOREST-REF-530",
            "FFOREST-REF-538",
            "FFOREST-REF-539",
        ]
    );
    assert_eq!(row.exits, vec![0, 2, 3, 6, 8]);
}

#[test]
fn check_verbs_static_passes() {
    let reg = real();
    assert_eq!(validate(REGISTRY, &reg, &codes()), Vec::new());
}

#[test]
fn mcp_packing_recomputed() {
    let reg = real();
    let computed = crate::mcp_clusters::compute_buckets(&reg.verbs);
    let mut sub_count = 0usize;
    for v in &reg.verbs {
        if v.cluster != "substrate" {
            continue;
        }
        if let Mcp::Tool { profile, cluster } = &v.mcp {
            sub_count += 1;
            assert_eq!(profile, "core", "{}", v.name);
            assert_eq!(
                computed.get(&v.name).map(String::as_str),
                Some(cluster.as_str()),
                "stale mcp.cluster on {}",
                v.name
            );
        }
    }
    assert_eq!(sub_count, 11);
    let row = reg
        .verbs
        .iter()
        .find(|v| v.name == "substrate card contribute")
        .expect("contribute row");
    assert_eq!(
        row.mcp,
        Mcp::Tool {
            profile: "core".to_owned(),
            cluster: "substrate.act".to_owned(),
        }
    );
}
