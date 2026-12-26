use super::*;

/// Day 0 of the synthetic trackers: 2026-01-01.
fn d0() -> i64 {
    date_days("2026-01-01").expect("date")
}

/// RFC 3339 UTC of `days` after day 0 (whole seconds).
fn ts(days: f64) -> String {
    let secs = (d0() * 86_400) as f64 + days * 86_400.0;
    let s = secs.round() as i64;
    let (day, rem) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        civil(day),
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[derive(Clone)]
struct B {
    plan: &'static str,
    status: &'static str,
    labels: Vec<&'static str>,
    deps: Vec<(&'static str, Option<&'static str>)>,
    created: f64,
    closed: Option<f64>,
    epic: bool,
}

fn b(plan: &'static str) -> B {
    B {
        plan,
        status: "open",
        labels: Vec::new(),
        deps: Vec::new(),
        created: 0.0,
        closed: None,
        epic: false,
    }
}

impl B {
    fn labels(mut self, l: &[&'static str]) -> B {
        self.labels = l.to_vec();
        self
    }
    fn after(mut self, on: &'static str, kind: Option<&'static str>) -> B {
        self.deps.push((on, kind));
        self
    }
    fn closed(mut self, created: f64, closed: f64) -> B {
        self.status = "closed";
        self.created = created;
        self.closed = Some(closed);
        self
    }
}

fn br_id(plan: &str) -> String {
    format!("ff-{}", plan.to_ascii_lowercase())
}

fn tracker(beads: &[B]) -> String {
    let mut out = String::new();
    for x in beads {
        let deps: Vec<p8::Value> = x
            .deps
            .iter()
            .map(|(on, kind)| {
                let mut pairs = vec![
                    ("issue_id", p8::Value::str(br_id(x.plan))),
                    ("depends_on_id", p8::Value::str(br_id(on))),
                    ("type", p8::Value::str("blocks")),
                ];
                if let Some(k) = kind {
                    pairs.push(("metadata", p8::Value::str(format!("{{\"kind\":\"{k}\"}}"))));
                }
                p8::Value::object(pairs)
            })
            .collect();
        let updated = x.closed.unwrap_or(x.created);
        let v = p8::Value::object([
            ("id", p8::Value::str(br_id(x.plan))),
            ("external_ref", p8::Value::str(x.plan)),
            ("status", p8::Value::str(x.status)),
            (
                "issue_type",
                p8::Value::str(if x.epic { "epic" } else { "task" }),
            ),
            (
                "labels",
                p8::Value::Array(x.labels.iter().map(|l| p8::Value::str(*l)).collect()),
            ),
            ("dependencies", p8::Value::Array(deps)),
            ("created_at", p8::Value::str(ts(x.created))),
            ("updated_at", p8::Value::str(ts(updated))),
            (
                "closed_at",
                x.closed.map_or(p8::Value::Null, |c| p8::Value::str(ts(c))),
            ),
        ]);
        out.push_str(&String::from_utf8(p8::encode(&v).expect("encode")).expect("utf8"));
        out.push('\n');
    }
    out
}

const BASE: &str = "seed = 7\nruns = 200\nrework_q = \"0/1\"\ndefault_p50 = 3\ndefault_p90 = 3\n\n[caps]\nagent = 100\nowner = 1\nspecialist = 100\n";

fn cfg_with(edits: &[(&str, &str)]) -> Config {
    let mut text = BASE.to_owned();
    for (a, b) in edits {
        assert!(text.contains(a), "{a}");
        text = text.replacen(a, b, 1);
    }
    parse_config(FILE, text.as_bytes()).expect("config")
}

fn model_of(
    cfg: &Config,
    beads: &[B],
    partners: &[Partner],
    caps: &[CapabilityRow],
) -> Result<Model, Refusal> {
    let t = tracker(beads);
    build(
        cfg,
        &Inputs {
            tracker_file: ".beads/issues.jsonl",
            tracker: &t,
            partners,
            capabilities: caps,
            day0: d0(),
        },
    )
}

fn model(cfg: &Config, beads: &[B]) -> Model {
    model_of(cfg, beads, &[], &[]).expect("model")
}

fn at(m: &Model, key: &str) -> usize {
    m.nodes
        .iter()
        .position(|n| n.key == key)
        .ok_or(key)
        .expect("a node with this key")
}

fn one_run(m: &Model, cfg: &Config) -> RunOut {
    run_once(m, cfg, &mut SplitMix64::new(cfg.seed), None)
}

fn partner(
    dependents: &[&str],
    requested_days_before_now: i64,
    lead: (u32, u32),
    ratified: bool,
) -> Partner {
    Partner {
        id: "partner-a".to_owned(),
        requested: d0() - requested_days_before_now,
        lead_time_days: lead,
        dependents: dependents.iter().map(|s| (*s).to_owned()).collect(),
        ratified,
    }
}

// ------------------------------------------------------------------------------------------------ agreements

#[test]
fn legal_node_past_p90_moves_dependents() {
    // A synthetic unratified node, lead_time_days [30, 120], requested 150 days before now (day 0 of the run).
    let cfg = cfg_with(&[("runs = 200", "runs = 2000")]);
    let beads = [b("BD-100")];
    let without = model(&cfg, &beads);
    let plain = simulate(&without, &cfg);
    assert!(plain.late.is_empty());
    let with = model_of(
        &cfg,
        &beads,
        &[partner(&["BD-100"], 150, (30, 120), false)],
        &[],
    )
    .expect("model");
    let ag = &with.agreements[0];
    assert!(ag.late && (ag.elapsed - 150.0).abs() < 1e-9, "{ag:?}");
    let n = at(&with, "partner:partner-a");
    assert_eq!(
        with.nodes[at(&with, "BD-100")].preds,
        vec![(n, Kind::Legal)]
    );
    let r = simulate(&with, &cfg);
    // Without the node, BD-100 finishes at 3 in every run.
    let mut rng = SplitMix64::new(cfg.seed);
    assert_eq!(
        run_once(&without, &cfg, &mut rng, None).finish[at(&without, "BD-100")],
        3.0
    );
    assert_eq!(r.late.len(), 1, "the node is listed late");
    let (dep, p90_late, p90_base) = &r.late[0].dependents[0];
    assert_eq!(dep, "BD-100");
    assert!(
        *p90_late > 3.0,
        "the dependent's P90 moves past its no-node finish: {p90_late}"
    );
    assert!(
        p90_late > p90_base,
        "positive P90 shift: {p90_late} vs {p90_base}"
    );
    let text = render_text(&r);
    assert!(
        text.contains("late agreement partner-a") && text.contains("BD-100 P90"),
        "{text}"
    );
    // Every run: the agreement finishes strictly after now (conditional on exceeding the elapsed days).
    let mut rng = SplitMix64::new(9);
    for _ in 0..500 {
        let out = run_once(&with, &cfg, &mut rng, None);
        assert!(out.finish[n] > with.now);
    }
}

#[test]
fn ratified_row_adds_no_delay() {
    let cfg = cfg_with(&[]);
    let m = model_of(
        &cfg,
        &[b("BD-100")],
        &[partner(&["BD-100"], 150, (30, 120), true)],
        &[],
    )
    .expect("model");
    assert!(
        m.nodes.iter().all(|n| n.agreement.is_none()),
        "no node for a ratified row"
    );
    let r = simulate(&m, &cfg);
    assert_eq!(r.ratified, ["partner-a"]);
    assert!(r.late.is_empty());
    assert_eq!(one_run(&m, &cfg).finish[at(&m, "BD-100")], 3.0);
}

#[test]
fn capability_dependent_expands_to_beads() {
    let cfg = cfg_with(&[]);
    let caps = [CapabilityRow {
        id: "cap-x".to_owned(),
        beads: vec!["BD-102".to_owned(), "BD-101".to_owned()],
    }];
    let beads = [b("BD-101"), b("BD-102"), b("BD-103")];
    let m = model_of(
        &cfg,
        &beads,
        &[partner(&["cap-x"], 0, (5, 9), false)],
        &caps,
    )
    .expect("model");
    assert_eq!(m.agreements[0].dependents, ["BD-101", "BD-102"]);
    let n = at(&m, "partner:partner-a");
    for d in ["BD-101", "BD-102"] {
        assert!(m.nodes[at(&m, d)].preds.contains(&(n, Kind::Legal)), "{d}");
    }
    assert!(m.nodes[at(&m, "BD-103")].preds.is_empty());
    // A dependent that is neither a bead nor a capability, or a capability bead outside the export, refuses 218.
    for (deps, caps) in [
        (vec!["cap-y"], caps.to_vec()),
        (
            vec!["cap-x"],
            vec![CapabilityRow {
                id: "cap-x".to_owned(),
                beads: vec!["BD-999".to_owned()],
            }],
        ),
    ] {
        let e = model_of(&cfg, &beads, &[partner(&deps, 0, (5, 9), false)], &caps)
            .expect_err("unknown dependent");
        assert!(
            e.exit == 8 && e.lines[0].starts_with("FFOREST-REF-218 DigestMismatch:"),
            "{e:?}"
        );
    }
}

#[test]
fn partner_node_uses_no_agent_capacity() {
    let cfg = cfg_with(&[("agent = 100", "agent = 1")]);
    let beads = [b("BD-100"), b("BD-101"), b("BD-102")];
    let m = model_of(&cfg, &beads, &[partner(&["BD-102"], 0, (5, 5), false)], &[]).expect("model");
    let out = one_run(&m, &cfg);
    assert_eq!(
        out.start[at(&m, "BD-100")],
        0.0,
        "the agreement holds no agent slot"
    );
    assert_eq!(out.start[at(&m, "BD-101")], 3.0);
    assert_eq!(out.finish[at(&m, "partner:partner-a")], 5.0);
    assert_eq!(
        out.start[at(&m, "BD-102")],
        6.0,
        "ready at 5, then the one agent slot frees at 6"
    );
}

// ------------------------------------------------------------------------------------------------ distributions

#[test]
fn lognormal_median_and_p90_match() {
    let mut rng = SplitMix64::new(0x5EED);
    for (p50, p90) in [(3.0, 10.0), (30.0, 120.0), (2.0, 2.5)] {
        let v = sorted(
            (0..100_000)
                .map(|_| lognormal(p50, p90, rng.unit()))
                .collect(),
        );
        let (med, q90) = (v[49_999], v[89_999]);
        assert!((med / p50 - 1.0).abs() < 0.01, "median {med} vs {p50}");
        assert!((q90 / p90 - 1.0).abs() < 0.01, "p90 {q90} vs {p90}");
    }
    assert!((inv_phi(0.9) - Z90).abs() < 1e-8);
    assert!((inv_phi(0.025) + 1.959_963_984_540_054).abs() < 1e-8);
    assert!(inv_phi(0.5).abs() < 1e-12);
    assert!((erfc(0.0) - 1.0).abs() < 1e-7 && (erfc(1.0) - 0.157_299_207_050_285_1).abs() < 1e-7);
    assert_eq!(
        lognormal(3.0, 3.0, 0.999),
        3.0,
        "p50 = p90 gives exactly p50"
    );
}

#[test]
fn conditional_draw_exceeds_elapsed() {
    let mut rng = SplitMix64::new(1);
    for elapsed in [0.0, 5.0, 30.0, 120.0, 150.0, 400.0, 1e4] {
        for _ in 0..20_000 {
            let d = conditional(30.0, 120.0, elapsed, rng.unit());
            assert!(d > elapsed, "{d} <= {elapsed}");
        }
        assert!(conditional(3.0, 3.0, elapsed, 0.5) > elapsed);
    }
    // Conditioning on a modest elapsed time barely moves the median; far past p90 it is above the elapsed days.
    let v = sorted(
        (0..20_000)
            .map(|_| conditional(30.0, 120.0, 150.0, rng.unit()))
            .collect(),
    );
    assert!(v[0] > 150.0 && v[10_000] < 400.0, "{} {}", v[0], v[10_000]);
}

// ------------------------------------------------------------------------------------------------ labels and edges

#[test]
fn labels_p50_p90_res_read() {
    let cfg = cfg_with(&[]);
    let m = model(
        &cfg,
        &[b("BD-100").labels(&["m0", "p50:2", "p90:5", "res:owner"])],
    );
    let n = &m.nodes[0];
    assert_eq!((n.p50, n.p90, n.class), (2.0, 5.0, Class::Owner));
    assert!(m.unestimated_beads.is_empty());
    for (bad, why) in [
        (vec!["p50:0", "p90:3"], "not a whole number"),
        (vec!["p50:2.5", "p90:3"], "not a whole number"),
        (vec!["p50:4", "p90:3"], "exceeds"),
        (vec!["p50:3"], "come together"),
        (vec!["res:robot"], "not a class"),
        (vec!["res:owner", "res:agent"], "more than one"),
    ] {
        let e = model_of(&cfg, &[b("BD-100").labels(&bad)], &[], &[]).expect_err(why);
        assert!(
            e.exit == 8
                && e.lines
                    .iter()
                    .any(|l| l.contains(why) && l.contains("BD-100")),
            "{e:?}"
        );
    }
}

#[test]
fn missing_labels_use_defaults_and_listed_unestimated() {
    let cfg = cfg_with(&[("default_p90 = 3", "default_p90 = 8")]);
    let m = model(
        &cfg,
        &[b("BD-100"), b("BD-101").labels(&["p50:1", "p90:2"])],
    );
    assert_eq!((m.nodes[0].p50, m.nodes[0].p90), (3.0, 8.0));
    assert_eq!(m.unestimated_beads, ["BD-100"]);
    let text = render_text(&simulate(&m, &cfg));
    assert!(
        text.contains("unestimated beads (1, default p50 3 p90 8): BD-100"),
        "{text}"
    );
}

#[test]
fn missing_res_counts_as_agent() {
    let m = model(&cfg_with(&[]), &[b("BD-100").labels(&["p50:1", "p90:1"])]);
    assert_eq!(m.nodes[0].class, Class::Agent);
}

#[test]
fn edge_without_kind_counts_technical() {
    let m = model(
        &cfg_with(&[]),
        &[b("BD-100"), b("BD-101").after("BD-100", None)],
    );
    assert_eq!(m.nodes[1].preds, vec![(0, Kind::Technical)]);
    assert_eq!(m.unestimated_edges, ["BD-100->BD-101"]);
}

#[test]
fn edge_kind_from_metadata() {
    let cfg = cfg_with(&[]);
    for (k, kind) in [
        ("epistemic", Kind::Epistemic),
        ("legal", Kind::Legal),
        ("technical", Kind::Technical),
        ("sequencing", Kind::Sequencing),
    ] {
        let m = model(&cfg, &[b("BD-100"), b("BD-101").after("BD-100", Some(k))]);
        assert_eq!(m.nodes[1].preds, vec![(0, kind)]);
        assert!(m.unestimated_edges.is_empty());
    }
    let e = model_of(
        &cfg,
        &[b("BD-100"), b("BD-101").after("BD-100", Some("social"))],
        &[],
        &[],
    )
    .expect_err("kind");
    assert!(e.lines[0].contains("kind `social`"), "{e:?}");
}

// ------------------------------------------------------------------------------------------------ constants

#[test]
fn missing_schedule_key_exits_8_naming_it() {
    for (key, line) in [
        ("seed", "seed = 7\n"),
        ("runs", "runs = 200\n"),
        ("rework_q", "rework_q = \"0/1\"\n"),
        ("default_p50", "default_p50 = 3\n"),
        ("default_p90", "default_p90 = 3\n"),
        ("caps.agent", "agent = 100\n"),
        ("caps.owner", "owner = 1\n"),
        ("caps.specialist", "specialist = 100\n"),
    ] {
        let text = BASE.replacen(line, "", 1);
        let e = parse_config(FILE, text.as_bytes()).expect_err(key);
        assert_eq!(e.exit, 8);
        let named: Vec<&String> = e
            .lines
            .iter()
            .filter(|l| l.contains("missing key"))
            .collect();
        assert_eq!(named.len(), 1, "{e:?}");
        assert!(
            named[0].starts_with(
                "FFOREST-REF-218 DigestMismatch: registries/schedule.toml: missing key `"
            ) && named[0].contains(&format!("`{key}`")),
            "{named:?}"
        );
    }
    // The committed fence (owner-set keys commented out) names all five.
    let committed = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(FILE),
    )
    .expect("schedule.toml");
    let e = parse_config(FILE, &committed).expect_err("owner keys unset");
    let missing: Vec<&str> = KEYS
        .iter()
        .map(|(k, _)| *k)
        .filter(|k| {
            e.lines
                .iter()
                .any(|l| l.contains(&format!("missing key `{k}`")))
        })
        .collect();
    assert_eq!(
        missing,
        [
            "seed",
            "rework_q",
            "default_p90",
            "caps.agent",
            "caps.specialist"
        ]
    );
    // Unknown keys refuse too: the fence holds only its keys.
    for extra in ["extra = 1\n", "[caps]\npartner = 2\n"] {
        let text = if extra.starts_with("[caps]") {
            BASE.replacen("[caps]\n", extra, 1)
        } else {
            format!("{extra}{BASE}")
        };
        let e = parse_config(FILE, text.as_bytes()).expect_err(extra);
        assert!(e.lines.iter().any(|l| l.contains("unknown key")), "{e:?}");
    }
}

#[test]
fn rework_q_not_reduced_refuses_218() {
    let e = parse_config(FILE, BASE.replacen("\"0/1\"", "\"2/4\"", 1).as_bytes()).expect_err("2/4");
    assert_eq!(e.exit, 8);
    assert!(
        e.lines[0].starts_with("FFOREST-REF-218 DigestMismatch:")
            && e.lines[0].contains("lowest terms"),
        "{e:?}"
    );
}

#[test]
fn rework_q_above_one_refuses_218() {
    let e = parse_config(FILE, BASE.replacen("\"0/1\"", "\"3/2\"", 1).as_bytes()).expect_err("3/2");
    assert!(
        e.lines[0].starts_with("FFOREST-REF-218 DigestMismatch:")
            && e.lines[0].contains("outside [0, 1]"),
        "{e:?}"
    );
}

#[test]
fn rework_q_reduced_ok() {
    let c = parse_config(FILE, BASE.replacen("\"0/1\"", "\"1/5\"", 1).as_bytes()).expect("1/5");
    assert_eq!(c.rework_q, Ratio::new(1, 5));
    assert_eq!(c.caps, [Some(100), Some(1), Some(100), None, None]);
}

// ------------------------------------------------------------------------------------------------ simulation

#[test]
fn rework_only_on_technical_edges() {
    let always = cfg_with(&[("\"0/1\"", "\"1/1\"")]);
    for (kind, want) in [
        (Some("sequencing"), 3.0),
        (Some("epistemic"), 3.0),
        (Some("legal"), 3.0),
        (Some("technical"), 6.0),
        (None, 6.0),
    ] {
        let m = model(&always, &[b("BD-100"), b("BD-101").after("BD-100", kind)]);
        let out = one_run(&m, &always);
        assert_eq!(out.finish[1] - out.start[1], want, "{kind:?}");
        assert_eq!(out.finish[0], 3.0, "no rework without a technical edge in");
    }
    // Rework probability 1/5 fires in about a fifth of runs.
    let fifth = cfg_with(&[("\"0/1\"", "\"1/5\""), ("runs = 200", "runs = 5000")]);
    let m = model(
        &fifth,
        &[b("BD-100"), b("BD-101").after("BD-100", Some("technical"))],
    );
    let mut rng = SplitMix64::new(3);
    let n = (0..5000)
        .filter(|_| run_once(&m, &fifth, &mut rng, None).finish[1] > 6.0)
        .count();
    assert!((900..1100).contains(&n), "{n}");
}

#[test]
fn caps_limit_concurrency() {
    let cfg = cfg_with(&[]);
    let m = model(
        &cfg,
        &[
            b("BD-100").labels(&["res:owner"]),
            b("BD-101").labels(&["res:owner"]),
        ],
    );
    let out = one_run(&m, &cfg);
    assert_eq!(
        (out.start[0], out.finish[0], out.start[1], out.finish[1]),
        (0.0, 3.0, 3.0, 6.0)
    );
}

#[test]
fn ties_broken_by_plan_id() {
    let cfg = cfg_with(&[]);
    // Listed out of order in the export; BD-100 takes the one owner slot first, and BD-99 sorts before BD-100.
    let m = model(
        &cfg,
        &[
            b("BD-200").labels(&["res:owner"]),
            b("BD-100").labels(&["res:owner"]),
            b("BD-99").labels(&["res:owner"]),
        ],
    );
    let keys: Vec<&str> = m.nodes.iter().map(|n| n.key.as_str()).collect();
    assert_eq!(keys, ["BD-99", "BD-100", "BD-200"]);
    let out = one_run(&m, &cfg);
    assert_eq!(out.start, vec![0.0, 3.0, 6.0]);
}

#[test]
fn partner_and_calendar_uncapped() {
    let cfg = cfg_with(&[
        ("agent = 100", "agent = 1"),
        ("specialist = 100", "specialist = 1"),
    ]);
    let beads: Vec<B> = ["BD-100", "BD-101", "BD-102", "BD-103"]
        .iter()
        .enumerate()
        .map(|(i, p)| {
            b(p).labels(if i % 2 == 0 {
                &["res:partner"]
            } else {
                &["res:calendar"]
            })
        })
        .collect();
    let m = model(&cfg, &beads);
    assert!(one_run(&m, &cfg).start.iter().all(|&s| s == 0.0));
    assert_eq!(cfg.caps[Class::Partner as usize], None);
    assert_eq!(cfg.caps[Class::Calendar as usize], None);
}

#[test]
fn splitmix64_known_answer() {
    // Vigna's splitmix64.c from x = 0.
    let mut r = SplitMix64::new(0);
    assert_eq!(
        [r.next_u64(), r.next_u64(), r.next_u64()],
        [
            0xE220_A839_7B1D_CDAF,
            0x6E78_9E6A_A1B9_65F4,
            0x06C4_5D18_8009_454F
        ]
    );
    let mut a = SplitMix64::new(0);
    let u = a.unit();
    assert!(u > 0.0 && u < 1.0);
}

fn spread_cfg() -> (Config, Vec<B>) {
    let cfg = cfg_with(&[
        ("default_p90 = 3", "default_p90 = 9"),
        ("\"0/1\"", "\"1/4\""),
    ]);
    let beads = vec![
        b("BD-100"),
        b("BD-101").after("BD-100", Some("technical")),
        b("BD-330").after("BD-101", None),
        b("BD-349").after("BD-330", Some("sequencing")),
    ];
    (cfg, beads)
}

#[test]
fn seed_reproduces_report() {
    let (cfg, beads) = spread_cfg();
    let m = model(&cfg, &beads);
    let a = render_text(&simulate(&m, &cfg));
    let b2 = render_text(&simulate(&m, &cfg));
    assert_eq!(a, b2, "same constants, same bytes");
    let ja = p8::encode(&render_json(&simulate(&m, &cfg))).expect("json");
    assert_eq!(
        ja,
        p8::encode(&render_json(&simulate(&m, &cfg))).expect("json")
    );
    let other = cfg_with(&[
        ("default_p90 = 3", "default_p90 = 9"),
        ("\"0/1\"", "\"1/4\""),
        ("seed = 7", "seed = 8"),
    ]);
    assert_ne!(
        simulate(&m, &other).milestones,
        simulate(&m, &cfg).milestones,
        "a different seed draws differently"
    );
}

#[test]
fn report_records_seed_and_schedule_sha256() {
    let (cfg, beads) = spread_cfg();
    let r = simulate(&model(&cfg, &beads), &cfg);
    assert_eq!(r.schedule_sha256, cfg.sha256);
    assert_eq!(cfg.sha256.len(), 64);
    let text = render_text(&r);
    assert!(
        text.contains("seed 7, 200 runs") && text.contains(&format!("sha256 {}", cfg.sha256)),
        "{text}"
    );
    let j = render_json(&r);
    assert_eq!(j.get("seed").and_then(p8::Value::as_int), Some(7));
    assert_eq!(
        j.get("schedule_sha256").and_then(p8::Value::as_str),
        Some(cfg.sha256.as_str())
    );
}

#[test]
fn milestone_date_is_closer_finish() {
    let cfg = cfg_with(&[]);
    let m = model(
        &cfg,
        &[
            b("BD-100"),
            b("BD-330").after("BD-100", Some("technical")),
            b("BD-349").after("BD-330", Some("technical")),
            b("BD-348").after("BD-349", Some("technical")),
            b("BD-499").after("BD-348", Some("technical")),
            b("BD-529").after("BD-499", Some("technical")),
        ],
    );
    let r = simulate(&m, &cfg);
    let got: Vec<(&str, &str, Option<[f64; 3]>)> = r
        .milestones
        .iter()
        .map(|x| (x.milestone, x.closer, x.days))
        .collect();
    assert_eq!(
        got,
        [
            ("M0", "BD-330", Some([6.0; 3])),
            ("M1", "BD-349", Some([9.0; 3])),
            ("M2", "BD-348", Some([12.0; 3])),
            ("M3", "BD-499", Some([15.0; 3])),
            ("M4", "BD-529", Some([18.0; 3])),
        ]
    );
    // A closed closer's date is its close.
    let m = model(&cfg, &[b("BD-330").closed(0.0, 2.0)]);
    assert_eq!(simulate(&m, &cfg).milestones[0].days, Some([2.0; 3]));
    // A closer outside the export has no forecast.
    let m = model(&cfg, &[b("BD-100")]);
    let r = simulate(&m, &cfg);
    assert!(r.milestones.iter().all(|x| x.days.is_none()));
    assert!(
        render_text(&r)
            .contains("M0 (BD-330): no forecast, the closer is not in the tracker export")
    );
}

#[test]
fn report_has_p10_p50_p90_per_milestone() {
    let (cfg, beads) = spread_cfg();
    let r = simulate(&model(&cfg, &beads), &cfg);
    assert_eq!(r.milestones.len(), 5);
    for x in &r.milestones[..2] {
        let [p10, p50, p90] = x.days.expect("present");
        assert!(p10 <= p50 && p50 <= p90 && p10 < p90, "{x:?}");
    }
    let text = render_text(&r);
    for ms in ["M0 (BD-330): P10 day", "M1 (BD-349): P10 day"] {
        let line = text.lines().find(|l| l.contains(ms)).expect(ms);
        assert!(
            line.contains(", P50 day") && line.contains(", P90 day"),
            "{line}"
        );
    }
    let j = render_json(&r);
    let ms = j
        .get("milestones")
        .and_then(p8::Value::as_array)
        .expect("milestones");
    assert!(ms[0].get("p10").and_then(|d| d.get("day")).is_some() && ms[0].get("p90").is_some());
}

#[test]
fn bottleneck_is_largest_queue_wait_on_critical_path() {
    let cfg = cfg_with(&[]);
    // Two owner beads, one owner: BD-101 waits 3 days for the slot, and BD-330 needs BD-101.
    let m = model(
        &cfg,
        &[
            b("BD-100").labels(&["res:owner"]),
            b("BD-101").labels(&["res:owner"]),
            b("BD-330").after("BD-101", Some("technical")),
        ],
    );
    let out = one_run(&m, &cfg);
    let end = at(&m, "BD-330");
    assert_eq!(out.binding[end], Some(at(&m, "BD-101")));
    assert_eq!(out.start[1] - out.ready[1], 3.0);
    assert_eq!(bottleneck(&m, &out, end), Some(Class::Owner));
    let r = simulate(&m, &cfg);
    assert_eq!(r.bottleneck, [("owner".to_owned(), cfg.runs)]);
    // With no wait on the path, no class is the bottleneck.
    let m = model(&cfg, &[b("BD-100"), b("BD-330").after("BD-100", None)]);
    assert_eq!(
        simulate(&m, &cfg).bottleneck,
        [("none".to_owned(), cfg.runs)]
    );
}

#[test]
fn bottleneck_shares_sum_to_one() {
    // Random owner/specialist contention with spread durations: the shares split, and sum to the run count.
    let cfg = cfg_with(&[
        ("default_p90 = 3", "default_p90 = 12"),
        ("specialist = 100", "specialist = 1"),
    ]);
    let m = model(
        &cfg,
        &[
            b("BD-100").labels(&["res:owner"]),
            b("BD-101").labels(&["res:owner"]),
            b("BD-102").labels(&["res:specialist"]),
            b("BD-103").labels(&["res:specialist"]),
            b("BD-330").after("BD-101", None).after("BD-103", None),
        ],
    );
    let r = simulate(&m, &cfg);
    assert_eq!(r.bottleneck.iter().map(|(_, n)| n).sum::<u32>(), cfg.runs);
    assert!(r.bottleneck.len() >= 2, "{:?}", r.bottleneck);
}

// ------------------------------------------------------------------------------------------------ refit

fn closed_agents(n: usize, observed: &[f64]) -> Vec<B> {
    const IDS: [&str; 12] = [
        "BD-200", "BD-201", "BD-202", "BD-203", "BD-204", "BD-205", "BD-206", "BD-207", "BD-208",
        "BD-209", "BD-210", "BD-211",
    ];
    (0..n)
        .map(|i| b(IDS[i]).closed(0.0, observed[i % observed.len()]))
        .collect()
}

#[test]
fn refit_needs_ten_closed_beads() {
    let cfg = cfg_with(&[]);
    let m = model(&cfg, &closed_agents(9, &[6.0]));
    assert!(m.refits.is_empty());
    assert_eq!(m.not_refit, vec![(Class::Agent, 9, 0)]);
    let m = model(&cfg, &closed_agents(10, &[6.0]));
    assert_eq!(m.refits.len(), 1);
    assert_eq!((m.refits[0].class, m.refits[0].n), (Class::Agent, 10));
}

#[test]
fn refit_observed_from_later_of_created_and_last_blocker_close() {
    let cfg = cfg_with(&[]);
    // BD-100 (owner, so not in the agent fit) closes at day 5. Ten agent beads are created at day 1, blocked by it,
    // and close at day 11: observed 6 days (from the blocker's close, not from creation), 2 x p50.
    let mut beads = vec![b("BD-100").labels(&["res:owner"]).closed(0.0, 5.0)];
    for mut x in closed_agents(10, &[11.0]) {
        x.created = 1.0;
        beads.push(x.after("BD-100", Some("technical")));
    }
    let m = model(&cfg, &beads);
    let f = &m.refits[0];
    assert_eq!(f.class, Class::Agent);
    assert!(
        (f.mu - 2f64.ln()).abs() < 1e-9 && f.sigma.abs() < 1e-9,
        "{f:?}"
    );
    // A bead whose blocker is still open, or with a non-positive observed duration, is skipped.
    let mut beads = vec![b("BD-100")];
    beads.extend(
        closed_agents(10, &[11.0])
            .into_iter()
            .map(|x| x.after("BD-100", None)),
    );
    beads.push(b("BD-211").closed(3.0, 3.0));
    let m = model(&cfg, &beads);
    assert!(m.refits.is_empty());
    assert_eq!(m.not_refit, vec![(Class::Agent, 0, 11)]);
}

#[test]
fn refit_scales_p50_and_sets_p90() {
    let cfg = cfg_with(&[]);
    // Observed 3 and 12 days at p50 3: x = 1 and 4, mu = ln 2, sigma = ln 2.
    let mut beads = closed_agents(10, &[3.0, 12.0]);
    beads.push(b("BD-900").labels(&["p50:3", "p90:6"]));
    beads.push(b("BD-901").labels(&["p50:3", "p90:6", "res:owner"]));
    let m = model(&cfg, &beads);
    let f = &m.refits[0];
    assert!(
        (f.mu - 2f64.ln()).abs() < 1e-9 && (f.sigma - 2f64.ln()).abs() < 1e-9,
        "{f:?}"
    );
    let n = &m.nodes[at(&m, "BD-900")];
    assert!(
        (n.p50 - 6.0).abs() < 1e-9 && (n.p90 - 6.0 * (Z90 * 2f64.ln()).exp()).abs() < 1e-9,
        "{n:?}"
    );
    let o = &m.nodes[at(&m, "BD-901")];
    assert_eq!((o.p50, o.p90), (3.0, 6.0), "another class is untouched");
    let text = render_text(&simulate(&m, &cfg));
    assert!(
        text.contains("refit agent: 10 closed beads (0 skipped), mu 0.6931, sigma 0.6931"),
        "{text}"
    );
}

#[test]
fn refit_never_edits_labels() {
    let root = git_root("refit-labels", "2026-01-01T00:00:00Z");
    let mut beads = closed_agents(10, &[3.0, 12.0]);
    beads.push(b("BD-900").labels(&["p50:3", "p90:6"]));
    let t = tracker(&beads);
    write(&root.join(artifacts::ISSUES), &t);
    write(&root.join(FILE), BASE);
    let r = report(&root).expect("report");
    assert_eq!(r.refits.len(), 1);
    assert_eq!(
        fs::read_to_string(root.join(artifacts::ISSUES)).expect("export"),
        t,
        "the export is unchanged"
    );
}

// ------------------------------------------------------------------------------------------------ time and report

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

/// A fresh git repository whose root commit is dated `date` (left in place).
fn git_root(tag: &str, date: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let root = std::env::temp_dir().join(format!("ffsched-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&root).expect("root");
    let git = |args: &[&str], date: &str| {
        let out = pins::Git::default()
            .cmd()
            .arg("-C")
            .arg(&root)
            .args(args)
            .env("GIT_AUTHOR_NAME", "schedule")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_NAME", "schedule")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_DATE", date)
            .output()
            .expect("git");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q", "-b", "main"], date);
    git(
        &[
            "commit",
            "-q",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            "root",
        ],
        date,
    );
    git(
        &[
            "commit",
            "-q",
            "--allow-empty",
            "--no-gpg-sign",
            "-m",
            "later",
        ],
        "2027-06-01T00:00:00Z",
    );
    root
}

#[test]
fn day0_is_root_commit_utc_date() {
    // 23:30 at UTC-5 is 04:30 UTC the next day.
    let root = git_root("day0", "2026-03-04T23:30:00-05:00");
    assert_eq!(day0(&root).map(civil), Ok("2026-03-05".to_owned()));
    assert_eq!(
        unix_seconds("2026-03-04T23:30:00-05:00"),
        unix_seconds("2026-03-05T04:30:00Z")
    );
    assert_eq!(
        unix_seconds("2026-11-30T10:57:37.927626Z").map(|s| s.floor() as i64 % 86_400),
        Some(39_457)
    );
    assert_eq!(date_days("1970-01-02"), Some(1));
    assert_eq!(civil(date_days("2028-02-29").expect("leap")), "2028-02-29");
    // Not a repository (even if nested inside another repository such as RCH's .rch-tmp): exit 5.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let bare = std::env::temp_dir().join(format!("ffsched-nogit-{nanos}"));
    fs::create_dir_all(&bare).expect("dir");
    let e = day0(&bare).expect_err("no git");
    assert!(e.exit == 5 && e.lines[0].contains("root commit"), "{e:?}");
    let nested = root.join("nested-nogit");
    fs::create_dir_all(&nested).expect("nested dir");
    let e2 = day0(&nested).expect_err("nested subdir must not inherit parent git");
    assert!(e2.exit == 5 && e2.lines[0].contains("root commit"), "{e2:?}");
}

#[test]
fn dates_labelled_forecasts() {
    let (cfg, beads) = spread_cfg();
    let mut beads = beads;
    beads.push(B {
        epic: true,
        ..b("WP-00")
    });
    let m = model_of(
        &cfg,
        &beads,
        &[partner(&["BD-100"], 150, (30, 120), false)],
        &[],
    )
    .expect("model");
    let r = simulate(&m, &cfg);
    let text = render_text(&r);
    assert!(text.lines().count() >= 10);
    for l in text.lines() {
        assert!(l.contains("forecast"), "{l}");
    }
    assert!(
        text.contains("excludes 1 epics with no blocks edge"),
        "{text}"
    );
    assert_eq!(
        render_json(&r).get("forecast").and_then(p8::Value::as_str),
        Some(FORECAST)
    );
}

#[test]
fn now_is_the_latest_tracker_timestamp_and_beads_start_no_earlier() {
    let cfg = cfg_with(&[]);
    let m = model(&cfg, &[b("BD-100").closed(0.0, 4.5), b("BD-101")]);
    assert_eq!(m.now, 4.5);
    let out = one_run(&m, &cfg);
    assert_eq!((out.start[1], out.finish[1]), (4.5, 7.5));
}

#[test]
fn constant_durations_give_three_times_the_longest_chain() {
    // Metamorphic check against the §41.2 critical-path rule: p50 = p90 = 3, uncapped, no rework, no partners.
    let cfg = cfg_with(&[("owner = 1", "owner = 1000")]);
    let ids: Vec<&'static str> = (0..40)
        .map(|i| -> &'static str { Box::leak(format!("BD-{}", 100 + i).into_boxed_str()) })
        .collect();
    for seed in 0..12u64 {
        let mut rng = SplitMix64::new(seed);
        let mut beads: Vec<B> = Vec::new();
        let mut preds: Vec<Vec<usize>> = Vec::new();
        for (i, id) in ids.iter().enumerate() {
            let mut x = b(id);
            if rng.next_u64().is_multiple_of(3) {
                x = x.labels(&["res:owner"]);
            }
            let mut ps = Vec::new();
            for (j, pid) in ids.iter().enumerate().take(i) {
                if rng.next_u64().is_multiple_of(7) {
                    x = x.after(
                        pid,
                        if rng.next_u64().is_multiple_of(2) {
                            Some("technical")
                        } else {
                            None
                        },
                    );
                    ps.push(j);
                }
            }
            preds.push(ps);
            beads.push(x);
        }
        let mut closer = b("BD-330");
        let mut cps = Vec::new();
        for (j, pid) in ids.iter().enumerate() {
            if rng.next_u64().is_multiple_of(5) {
                closer = closer.after(pid, Some("sequencing"));
                cps.push(j);
            }
        }
        beads.push(closer);
        // Longest chain (in beads) ending at each bead.
        let mut chain = vec![0usize; ids.len()];
        for (i, ps) in preds.iter().enumerate() {
            chain[i] = 1 + ps.iter().map(|&p| chain[p]).max().unwrap_or(0);
        }
        let longest = 1 + cps.iter().map(|&p| chain[p]).max().unwrap_or(0);
        let r = simulate(&model(&cfg, &beads), &cfg);
        assert_eq!(
            r.milestones[0].days,
            Some([3.0 * longest as f64; 3]),
            "seed {seed}"
        );
    }
}

#[test]
fn closed_beads_with_blockers_are_not_rescheduled() {
    // A closed chain (BD-100 -> BD-101) ahead of an open bead: the closed beads keep their closes, and BD-102 starts
    // at now, once, in every run.
    let cfg = cfg_with(&[("default_p90 = 3", "default_p90 = 6")]);
    let m = model(
        &cfg,
        &[
            b("BD-100").closed(0.0, 1.0),
            b("BD-101")
                .after("BD-100", Some("technical"))
                .closed(1.0, 2.0),
            b("BD-102").after("BD-101", None),
            b("BD-330")
                .after("BD-102", Some("technical"))
                .after("BD-101", None),
        ],
    );
    let mut rng = SplitMix64::new(5);
    for _ in 0..200 {
        let out = run_once(&m, &cfg, &mut rng, None);
        assert_eq!((out.finish[0], out.finish[1]), (1.0, 2.0));
        assert_eq!(out.start[2], 2.0);
        assert!(out.finish[3] > out.finish[2]);
    }
    assert!(simulate(&m, &cfg).milestones[0].days.is_some());
}
