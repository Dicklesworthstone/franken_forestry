//! BD-026 item 5: §36.1 scope closure through BD-007's `xtask gate closure --milestone M0` (B3D-WP-00-12), run as the
//! real binary over fixture records in fresh git repositories ([`closure_fixture`]). A run closes iff its record
//! verifies and is `Pass`, a `NotApplicable` with evidence and a predeclared applicability, or a `Fail` with a fired
//! kill and a verified fallback; `Pending`, `Indeterminate`, a fired kill whose fallback is not verified, no record or
//! an unverified record leave it open; a `NotApplicable` without evidence or applicability, or a `Fail` with no fired
//! kill, is a record the rule cannot read and refuses 240.
//!
//! Not covered: the bead's `fail_with_fired_kill_and_verified_fallback_closes`. BD-007's closure has no input that
//! verifies a kill's fallback (the record carries `dispositions` only; the fallback is verified "only once that bead
//! passes", which BD-007 leaves to BD-733), so every fired kill's fallback is unverified here and that run stays open.
//! The exhaustive property below runs over the dimensions the command can be given, fallback verified = false. That
//! test and the property's verified-fallback arm belong to BD-733 (owner ruling 2026-12-02). The latest record of a
//! run decides (owner ruling 2026-12-02; `later_record_decides`).

mod closure_fixture;

use closure_fixture::{Case, Fixture, field, line_for, lines, row, row_for};
use xtask::gates::{Milestone, Verdict};
use xtask::p8::Value as J;

const GATE: &str = "GATE-FIXTURE-CLOSURE";

/// One gate, one record for `case`: the closure run and the export's record id.
fn one(tag: &str, case: Case) -> (closure_fixture::Ran, String) {
    let fx = Fixture::new(tag, &[row_for(GATE, case)]);
    let export = fx.make(GATE, case);
    (fx.closure("M0"), Fixture::id_of(&export))
}

/// The run's line says `state`, names the record `id` (run 1, `verdict`) and gives `why`.
fn assert_line(ran: &closure_fixture::Ran, id: &str, verdict: &str, state: &str, why: &str) {
    assert_eq!(ran.code, 0, "{} / {}", ran.stdout, ran.stderr);
    let ls = lines(&ran.stdout).expect("canonical P-8 closure lines");
    assert_eq!(ls.len(), 1, "{}", ran.stdout);
    let l = &ls[0];
    assert_eq!(field(l, "gate").as_deref(), Some(GATE));
    assert_eq!(field(l, "milestone").as_deref(), Some("M0"));
    assert_eq!(field(l, "scope").as_deref(), Some("repo"));
    assert_eq!(field(l, "record").as_deref(), Some(id));
    assert_eq!(l.get("run"), Some(&J::Int(1)));
    assert_eq!(field(l, "verdict").as_deref(), Some(verdict));
    assert_eq!(field(l, "state").as_deref(), Some(state), "{}", ran.stdout);
    let w = field(l, "why").unwrap_or_default();
    assert!(w.starts_with(why), "why {w:?}, want {why:?}");
}

/// Refused 240 naming the record and the reason, with no line printed.
fn assert_refused(ran: &closure_fixture::Ran, id: &str, reason: &str) {
    assert_eq!(ran.code, 8, "{} / {}", ran.stdout, ran.stderr);
    assert_eq!(ran.stdout, "");
    let want = format!("FFOREST-REF-240 GateRecordRejected: record {id} ({GATE}): {reason}");
    assert!(
        ran.stderr.contains(&want),
        "{:?} lacks {want:?}",
        ran.stderr
    );
}

#[test]
fn pass_closes_run() {
    let (ran, id) = one("pass", Case::new(Verdict::Pass));
    assert_line(&ran, &id, "Pass", "closed", "Pass record verifies");
}

#[test]
fn predeclared_not_applicable_with_evidence_closes() {
    let case = Case {
        evidence: true,
        applicability: true,
        ..Case::new(Verdict::NotApplicable)
    };
    let (ran, id) = one("na-evidence", case);
    assert_line(
        &ran,
        &id,
        "NotApplicable",
        "closed",
        "NotApplicable record verifies",
    );
}

#[test]
fn not_applicable_without_evidence_refuses_240() {
    let case = Case {
        applicability: true,
        ..Case::new(Verdict::NotApplicable)
    };
    let (ran, id) = one("na-no-evidence", case);
    assert_refused(
        &ran,
        &id,
        "NotApplicable without predeclared applicability and evidence",
    );
}

#[test]
fn not_applicable_without_predeclared_applicability_refuses_240() {
    let case = Case {
        evidence: true,
        ..Case::new(Verdict::NotApplicable)
    };
    let (ran, id) = one("na-no-applicability", case);
    assert_refused(
        &ran,
        &id,
        "NotApplicable without predeclared applicability and evidence",
    );
}

#[test]
fn fail_with_fired_kill_unverified_fallback_stays_open() {
    let case = Case {
        kill: true,
        ..Case::new(Verdict::Fail)
    };
    let (ran, id) = one("fail-kill", case);
    assert_line(
        &ran,
        &id,
        "Fail",
        "open",
        "kill fired; its fallback is verified",
    );
}

#[test]
fn fail_without_fired_kill_refuses_240() {
    let (ran, id) = one("fail-no-kill", Case::new(Verdict::Fail));
    assert_refused(&ran, &id, "Fail with no fired kill");
}

#[test]
fn pending_stays_open() {
    let (ran, id) = one("pending", Case::new(Verdict::Pending));
    assert_line(&ran, &id, "Pending", "open", "Pending keeps the run open");
}

#[test]
fn indeterminate_stays_open() {
    let (ran, id) = one("indeterminate", Case::new(Verdict::Indeterminate));
    assert_line(
        &ran,
        &id,
        "Indeterminate",
        "open",
        "Indeterminate keeps the run open",
    );
}

#[test]
fn no_record_stays_open() {
    let fx = Fixture::new("no-record", &[row_for(GATE, Case::new(Verdict::Pass))]);
    let ran = fx.closure("M0");
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    let ls = lines(&ran.stdout).expect("canonical P-8 closure lines");
    assert_eq!(ls.len(), 1);
    let l = &ls[0];
    assert_eq!(field(l, "state").as_deref(), Some("open"));
    assert_eq!(field(l, "why").as_deref(), Some("no exported record"));
    for key in ["record", "run", "verdict"] {
        assert_eq!(l.get(key), Some(&J::Null), "{key}");
    }
}

#[test]
fn unverified_record_ignored() {
    // A readable Pass export whose bytes no longer match its name fails `xtask gate verify` and closes nothing.
    let fx = Fixture::new("unverified", &[row_for(GATE, Case::new(Verdict::Pass))]);
    let export = fx.make(GATE, Case::new(Verdict::Pass));
    let id = Fixture::id_of(&export);
    assert_line(
        &fx.closure("M0"),
        &id,
        "Pass",
        "closed",
        "Pass record verifies",
    );
    fx.rewrite(&export, |r| r.n = 2);
    let verify = fx.xtask(&["gate", "verify", &export.display().to_string()]);
    assert_eq!(verify.code, 8, "{} / {}", verify.stdout, verify.stderr);
    assert!(
        verify.stderr.contains("FFOREST-REF-240"),
        "{}",
        verify.stderr
    );
    assert_line(
        &fx.closure("M0"),
        &id,
        "Pass",
        "open",
        "record fails verification: ",
    );
}

#[test]
fn later_record_decides() {
    // Owner ruling 2026-12-02: the latest record (highest run) of a run decides. A Pass closes run 1; a later
    // Pending record of the same (gate, milestone, scope), made at the next commit, reopens the run and is the one
    // the line names.
    let fx = Fixture::new("latest", &[row_for(GATE, Case::new(Verdict::Pass))]);
    let first = Fixture::id_of(&fx.make(GATE, Case::new(Verdict::Pass)));
    assert_line(
        &fx.closure("M0"),
        &first,
        "Pass",
        "closed",
        "Pass record verifies",
    );
    let ran = fx.record(GATE, "repo", Case::new(Verdict::Pending));
    assert_eq!(ran.code, 0, "{} / {}", ran.stdout, ran.stderr);
    let second = Fixture::id_of(&fx.export_of(GATE, &ran));
    assert_ne!(first, second);
    let c = fx.closure("M0");
    assert_eq!(c.code, 0, "{} / {}", c.stdout, c.stderr);
    let ls = lines(&c.stdout).expect("canonical P-8 closure lines");
    assert_eq!(ls.len(), 1, "{}", c.stdout);
    assert_eq!(field(&ls[0], "record").as_deref(), Some(second.as_str()));
    assert_eq!(ls[0].get("run"), Some(&J::Int(2)));
    assert_eq!(field(&ls[0], "verdict").as_deref(), Some("Pending"));
    assert_eq!(
        field(&ls[0], "state").as_deref(),
        Some("open"),
        "{}",
        c.stdout
    );
}

#[test]
fn one_p8_line_per_registered_run() {
    // GATE-A: runs (M0, other), (M0, repo), (M1, repo); GATE-B: an alias of GATE-A (no runs); GATE-C: no runs;
    // GATE-D: (M1, repo) only. M0 lists GATE-A's two M0 runs, in row then run order; M1 lists GATE-A's and GATE-D's.
    let mut alias = row("GATE-B", &[]);
    alias.alias_of = Some("GATE-A".to_owned());
    alias.arms.clear();
    let rows = [
        row(
            "GATE-A",
            &[
                (Milestone::M0, "other", false),
                (Milestone::M0, "repo", false),
                (Milestone::M1, "repo", false),
            ],
        ),
        alias,
        row("GATE-C", &[]),
        row("GATE-D", &[(Milestone::M1, "repo", false)]),
    ];
    let fx = Fixture::new("per-run", &rows);
    let ran = fx.record("GATE-A", "repo", Case::new(Verdict::Pass));
    assert_eq!(ran.code, 0, "{} / {}", ran.stdout, ran.stderr);
    let id = Fixture::id_of(&fx.export_of("GATE-A", &ran));
    let m0 = fx.closure("M0");
    assert_eq!(m0.code, 0, "{}", m0.stderr);
    let ls = lines(&m0.stdout).expect("canonical P-8 closure lines");
    let slots: Vec<(String, String, String)> = ls
        .iter()
        .map(|l| {
            (
                field(l, "gate").unwrap_or_default(),
                field(l, "scope").unwrap_or_default(),
                field(l, "state").unwrap_or_default(),
            )
        })
        .collect();
    let own = |g: &str, s: &str, st: &str| (g.to_owned(), s.to_owned(), st.to_owned());
    assert_eq!(
        slots,
        [
            own("GATE-A", "other", "open"),
            own("GATE-A", "repo", "closed")
        ]
    );
    assert_eq!(
        line_for(&ls, "GATE-A", "repo").and_then(|l| field(l, "record")),
        Some(id)
    );
    assert!(
        ls.iter()
            .all(|l| field(l, "milestone").as_deref() == Some("M0"))
    );
    assert_eq!(m0.stdout.lines().count(), 2);
    let m1 = fx.closure("M1");
    let ls = lines(&m1.stdout).expect("canonical P-8 closure lines");
    let gates: Vec<String> = ls.iter().filter_map(|l| field(l, "gate")).collect();
    assert_eq!(gates, ["GATE-A", "GATE-D"]);
    assert!(
        ls.iter()
            .all(|l| field(l, "state").as_deref() == Some("open")
                && field(l, "milestone").as_deref() == Some("M1"))
    );
}

/// Exhaustive over verdict × evidence present × applicability declared × kill fired (fallback verified = false; see
/// the module documentation): each run whose one record is the combination is reported closed iff the record
/// satisfies a closing condition, open otherwise, and the combinations the rule cannot read refuse 240.
#[test]
fn property_closure_rule_exhaustive() {
    let cases = Case::all();
    assert_eq!(cases.len(), 40);
    let mut seen = [0usize; 3];
    for (k, case) in cases.into_iter().enumerate() {
        let (ran, id) = one(&format!("prop-{k}"), case);
        match case.expected() {
            Some(closed) => {
                assert_eq!(ran.code, 0, "{}: {}", case.label(), ran.stderr);
                let ls = lines(&ran.stdout).expect("canonical P-8 closure lines");
                let l = line_for(&ls, GATE, "repo").expect("the run's line");
                let state = if closed { "closed" } else { "open" };
                assert_eq!(
                    field(l, "state").as_deref(),
                    Some(state),
                    "{}: {}",
                    case.label(),
                    ran.stdout
                );
                assert_eq!(field(l, "record").as_deref(), Some(id.as_str()));
                assert_eq!(field(l, "verdict").as_deref(), Some(case.verdict.name()));
                seen[usize::from(closed)] += 1;
            }
            None => {
                assert_eq!(ran.code, 8, "{}: {}", case.label(), ran.stdout);
                assert_eq!(ran.stdout, "", "{}", case.label());
                assert!(
                    ran.stderr.contains(&format!(
                        "FFOREST-REF-240 GateRecordRejected: record {id} ({GATE}): "
                    )),
                    "{}: {}",
                    case.label(),
                    ran.stderr
                );
                seen[2] += 1;
            }
        }
    }
    // Open: Fail+kill (4), Pending (8), Indeterminate (8); closed: Pass (8), NotApplicable with both (2); refused:
    // NotApplicable lacking either (6), Fail without a kill (4).
    assert_eq!(seen, [20, 10, 10]);
}
