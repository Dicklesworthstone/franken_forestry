//! §40.8 data-agreement clock and schedule-risk reporting (BD-623; B3D-WP-19-06).
//!
//! Computes due dates (`requested + lead_time_days[1]`), strict lateness (`!ratified && as_of > due`),
//! capability-id dependent expansion, and sorted agreement-clock report lines consumed by
//! [`crate::schedule::render_text`] and [`crate::schedule::render_json`].

use std::collections::BTreeMap;
use std::fmt;

use crate::capabilities::CapabilityRow;
use crate::partners::PartnerRow;
use crate::schedule::{Agreement, LateRow, civil, date_days, day_of};

/// Exact §40.8 / OPEN-PARTNER-1 zero-row text.
pub const ZERO_AGREEMENTS_LINE: &str = "agreements: 0 sought (OPEN-PARTNER-1 default: public data only; registries/partners.toml live with no ratified row)";

/// Proleptic Gregorian civil date represented as days since `1970-01-01`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate(i64);

impl CivilDate {
    pub const fn from_days(days: i64) -> Self {
        Self(days)
    }

    pub fn parse(s: &str) -> Option<Self> {
        let days = date_days(s)?;
        // Reject calendar-overflow dates like 2027-02-30 by round-tripping through civil().
        if civil(days) != s {
            return None;
        }
        Some(Self(days))
    }

    pub const fn days(self) -> i64 {
        self.0
    }

    pub const fn add_days(self, n: i64) -> Self {
        Self(self.0 + n)
    }

    pub const fn days_since(self, earlier: Self) -> i64 {
        self.0 - earlier.0
    }

    pub fn to_iso(self) -> String {
        civil(self.0)
    }
}

impl fmt::Display for CivilDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_iso())
    }
}

/// Capability id -> bead plan ids from `registries/capabilities.toml`.
pub type CapabilityIndex = BTreeMap<String, Vec<String>>;

pub fn capability_index(rows: &[CapabilityRow]) -> CapabilityIndex {
    rows.iter()
        .map(|r| (r.id.clone(), r.beads.clone()))
        .collect()
}

/// One §40.8 agreement-clock line in the `xtask schedule` report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgreementLine {
    pub id: String,
    pub requested: CivilDate,
    pub p50: u32,
    pub p90: u32,
    pub due: CivilDate,
    pub ratified: bool,
    pub late: bool,
    pub elapsed_days: i64,
    /// Expanded bead plan ids (sorted, deduplicated).
    pub dependents: Vec<String>,
    /// Per-dependent P90 shift in whole calendar days (late rows only; empty otherwise).
    pub p90_shift_days: Vec<(String, i64)>,
}

impl AgreementLine {
    pub const fn status_label(&self) -> &'static str {
        if self.ratified {
            "ratified"
        } else if self.late {
            "late"
        } else {
            "on_time"
        }
    }
}

/// Expand any capability ids in `raw` via `caps`, returning sorted, deduplicated bead ids.
pub fn expand_dependents(raw: &[String], caps: &CapabilityIndex) -> Vec<String> {
    let mut out = Vec::new();
    for dep in raw {
        if let Some(beads) = caps.get(dep) {
            out.extend(beads.iter().cloned());
        } else {
            out.push(dep.clone());
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Build sorted §40.8 agreement-clock lines directly from `registries/partners.toml` rows.
///
/// Late starts strictly the day after `due` (`!ratified && as_of > due`), matching
/// `elapsed_days > p90`. Rows are sorted by `(due, id)`.
pub fn agreement_lines(
    rows: &[PartnerRow],
    caps: &CapabilityIndex,
    as_of: CivilDate,
) -> Vec<AgreementLine> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(requested) = CivilDate::parse(&row.requested) else {
            continue;
        };
        let (p50, p90) = row.lead_time_days;
        let due = requested.add_days(i64::from(p90));
        let elapsed_days = as_of.days_since(requested);
        let late = !row.ratified && as_of > due;
        let dependents = expand_dependents(&row.dependents, caps);
        out.push(AgreementLine {
            id: row.id.clone(),
            requested,
            p50,
            p90,
            due,
            ratified: row.ratified,
            late,
            elapsed_days,
            dependents,
            p90_shift_days: Vec::new(),
        });
    }
    out.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| a.id.cmp(&b.id)));
    out
}

/// Build sorted §40.8 agreement-clock lines from the simulated schedule model and late-row shifts.
pub fn from_model(
    agreements: &[Agreement],
    day0: i64,
    as_of: CivilDate,
    late_rows: &[LateRow],
) -> Vec<AgreementLine> {
    let shifts: BTreeMap<&str, Vec<(String, i64)>> = late_rows
        .iter()
        .map(|l| {
            let v = l
                .dependents
                .iter()
                .map(|(dep, with, without)| (dep.clone(), (with - without).round() as i64))
                .collect();
            (l.id.as_str(), v)
        })
        .collect();
    let mut out = Vec::with_capacity(agreements.len());
    for ag in agreements {
        let requested = CivilDate::from_days(day0 + day_of(ag.requested));
        let (p50, p90) = ag.lead_time_days;
        let due = requested.add_days(i64::from(p90));
        let elapsed_days = as_of.days_since(requested);
        let late = !ag.ratified && as_of > due;
        let p90_shift_days = if late {
            shifts.get(ag.id.as_str()).cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        out.push(AgreementLine {
            id: ag.id.clone(),
            requested,
            p50,
            p90,
            due,
            ratified: ag.ratified,
            late,
            elapsed_days,
            dependents: ag.dependents.clone(),
            p90_shift_days,
        });
    }
    out.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| a.id.cmp(&b.id)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::CapabilityRow;
    use crate::partners::PartnerRow;
    use crate::schedule::{
        Config, Inputs, Partner, SplitMix64, build_as_of, days_from_civil, parse_config,
        render_json, render_text, run_once, simulate,
    };

    fn sample_cfg(runs: u32) -> Config {
        let toml = format!(
            "seed = 42\nruns = {runs}\nrework_q = \"0/1\"\ndefault_p50 = 3\ndefault_p90 = 5\n\
             [caps]\nagent = 2\nowner = 1\nspecialist = 1\n"
        );
        parse_config("fixture/schedule.toml", toml.as_bytes()).expect("valid fixture config")
    }

    fn tracker_for(beads: &[(&str, &str)], ts: &str) -> String {
        beads
            .iter()
            .enumerate()
            .map(|(i, (plan_id, extra_labels))| {
                format!(
                    "{{\"id\":\"ff-t-{i}\",\"external_ref\":\"{plan_id}\",\"status\":\"open\",\
                     \"issue_type\":\"task\",\"created_at\":\"{ts}\",\"updated_at\":\"{ts}\",\
                     \"labels\":[{extra_labels}],\"dependencies\":[]}}"
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn partner_row(
        id: &str,
        requested: &str,
        lead: (u32, u32),
        dependents: &[&str],
        ratified: bool,
        real_source_data: bool,
    ) -> PartnerRow {
        PartnerRow {
            id: id.to_owned(),
            data_scope: "synthetic test scope".to_owned(),
            terms: "a".repeat(64),
            licence_tier: "T3".to_owned(),
            labels: vec!["Internal".to_owned()],
            worlds: vec!["Shadow".to_owned()],
            retention: "30d".to_owned(),
            erasure: "delete".to_owned(),
            expires: "2028-12-31".to_owned(),
            real_source_data,
            real_outcome_claim: false,
            real_action: false,
            granted: if ratified && real_source_data {
                vec!["RealSourceData".to_owned()]
            } else {
                Vec::new()
            },
            requested: requested.to_owned(),
            lead_time_days: lead,
            dependents: dependents.iter().map(|s| (*s).to_owned()).collect(),
            ratified,
        }
    }

    #[test]
    fn due_date_is_requested_plus_p90() {
        let caps = CapabilityIndex::new();
        let rows = [
            partner_row("nonleap", "2026-12-01", (30, 120), &["BD-621"], false, true),
            partner_row("leap", "2027-12-01", (30, 120), &["BD-621"], false, true),
        ];
        let as_of = CivilDate::parse("2027-01-01").unwrap();
        let lines = agreement_lines(&rows, &caps, as_of);
        assert_eq!(lines[0].id, "nonleap");
        assert_eq!(lines[0].due.to_iso(), "2027-03-31");
        assert_eq!(lines[1].id, "leap");
        assert_eq!(lines[1].due.to_iso(), "2028-03-30");
    }

    #[test]
    fn late_flag_strictly_past_due() {
        let caps = CapabilityIndex::new();
        let unratified = [partner_row("p1", "2026-12-01", (30, 120), &["BD-621"], false, true)];
        let due = CivilDate::parse("2027-03-31").unwrap();
        let on_due = agreement_lines(&unratified, &caps, due);
        assert!(!on_due[0].late, "as_of == due must not be late");
        assert_eq!(on_due[0].elapsed_days, 120);

        let after_due = agreement_lines(&unratified, &caps, due.add_days(1));
        assert!(after_due[0].late, "as_of == due + 1 must be late");
        assert_eq!(after_due[0].elapsed_days, 121);

        let ratified = [partner_row("p1", "2026-12-01", (30, 120), &["BD-621"], true, true)];
        let ratified_after = agreement_lines(&ratified, &caps, due.add_days(50));
        assert!(!ratified_after[0].late, "ratified row is never late");

        // Confirm BD-627 build_as_of agrees on the exact boundary day.
        let cfg = sample_cfg(20);
        let tr = tracker_for(&[("BD-621", "\"p50:3\",\"p90:5\"")], "2026-12-01T00:00:00Z");
        let day0 = days_from_civil(2026, 12, 1);
        let p = Partner {
            id: "p1".to_owned(),
            requested: day0,
            lead_time_days: (30, 120),
            dependents: vec!["BD-621".to_owned()],
            ratified: false,
        };
        let inp = Inputs {
            tracker_file: ".beads/issues.jsonl",
            tracker: &tr,
            partners: std::slice::from_ref(&p),
            capabilities: &[],
            day0,
        };
        let m_on_due = build_as_of(&cfg, &inp, Some(due.days())).unwrap();
        assert!(!m_on_due.agreements[0].late);
        let m_past = build_as_of(&cfg, &inp, Some(due.add_days(1).days())).unwrap();
        assert!(m_past.agreements[0].late);
    }

    #[test]
    fn every_row_listed_not_only_late() {
        let cfg = sample_cfg(200);
        let day0 = days_from_civil(2026, 12, 1);
        let as_of = CivilDate::parse("2027-04-15").unwrap();
        let tr = tracker_for(
            &[
                ("BD-330", "\"p50:2\",\"p90:3\""),
                ("BD-621", "\"p50:3\",\"p90:5\""),
            ],
            "2026-12-01T00:00:00Z",
        );
        let partners = [
            Partner {
                id: "p-ontime".to_owned(),
                requested: CivilDate::parse("2027-03-01").unwrap().days(),
                lead_time_days: (30, 90), // due 2027-05-30
                dependents: vec!["BD-330".to_owned()],
                ratified: false,
            },
            Partner {
                id: "p-late".to_owned(),
                requested: CivilDate::parse("2026-12-01").unwrap().days(),
                lead_time_days: (30, 120), // due 2027-03-31
                dependents: vec!["BD-621".to_owned()],
                ratified: false,
            },
            Partner {
                id: "p-ratified".to_owned(),
                requested: CivilDate::parse("2026-11-01").unwrap().days(),
                lead_time_days: (15, 60), // due 2026-12-31
                dependents: vec!["BD-621".to_owned()],
                ratified: true,
            },
        ];
        let m = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: &partners,
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        let r = simulate(&m, &cfg);
        let ids: Vec<&str> = r.agreements.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["p-ratified", "p-late", "p-ontime"]);
        assert!(r.agreements[0].ratified && !r.agreements[0].late);
        assert!(!r.agreements[1].ratified && r.agreements[1].late);
        assert!(!r.agreements[2].ratified && !r.agreements[2].late);

        let text = render_text(&r);
        for id in ["p-ratified", "p-late", "p-ontime"] {
            assert!(text.contains(id), "missing {id} in report:\n{text}");
        }
    }

    #[test]
    fn zero_rows_is_valid_reported_state() {
        let cfg = sample_cfg(50);
        let day0 = days_from_civil(2026, 12, 1);
        let tr = tracker_for(&[("BD-330", "\"p50:3\",\"p90:5\"")], "2026-12-01T00:00:00Z");
        let m = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: &[],
                capabilities: &[],
                day0,
            },
            None,
        )
        .unwrap();
        let r = simulate(&m, &cfg);
        assert!(r.agreements.is_empty());
        let text = render_text(&r);
        assert!(
            text.contains(ZERO_AGREEMENTS_LINE),
            "missing zero-row line in:\n{text}"
        );
        let json = render_json(&r);
        assert_eq!(
            json.get("agreements").and_then(|v| v.as_array()).map(<[_]>::len),
            Some(0)
        );
    }

    #[test]
    fn late_row_lists_dependent_p90_shift() {
        let cfg = sample_cfg(1000);
        let day0 = days_from_civil(2026, 12, 1);
        let as_of = CivilDate::parse("2027-05-01").unwrap();
        let tr = tracker_for(&[("BD-621", "\"p50:3\",\"p90:5\"")], "2026-12-01T00:00:00Z");
        let late = Partner {
            id: "late-partner".to_owned(),
            requested: day0,
            lead_time_days: (30, 120),
            dependents: vec!["BD-621".to_owned()],
            ratified: false,
        };
        let m = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: std::slice::from_ref(&late),
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        let r = simulate(&m, &cfg);
        assert_eq!(r.agreements.len(), 1);
        assert!(r.agreements[0].late);
        let &(ref dep, shift) = r.agreements[0]
            .p90_shift_days
            .first()
            .expect("late row must carry dependent P90 shift");
        assert_eq!(dep, "BD-621");
        assert!(shift > 0, "expected positive P90 shift, got {shift}");
    }

    #[test]
    fn ratified_row_shift_is_zero() {
        let cfg = sample_cfg(500);
        let day0 = days_from_civil(2026, 12, 1);
        let as_of = CivilDate::parse("2027-05-01").unwrap();
        let tr = tracker_for(&[("BD-621", "\"p50:3\",\"p90:5\"")], "2026-12-01T00:00:00Z");
        let ratified = Partner {
            id: "ratified-partner".to_owned(),
            requested: day0,
            lead_time_days: (30, 120),
            dependents: vec!["BD-621".to_owned()],
            ratified: true,
        };
        let m_rat = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: std::slice::from_ref(&ratified),
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        let m_none = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: &[],
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        let r_rat = simulate(&m_rat, &cfg);
        assert!(!r_rat.agreements[0].late);
        assert!(r_rat.agreements[0].p90_shift_days.is_empty());
        assert!(r_rat.late.is_empty());
        let o1 = run_once(&m_rat, &cfg, &mut SplitMix64::new(cfg.seed), None);
        let o2 = run_once(&m_none, &cfg, &mut SplitMix64::new(cfg.seed), None);
        assert_eq!(o1.finish, o2.finish);
    }

    #[test]
    fn capability_dependent_expanded() {
        let cap_rows = [CapabilityRow {
            id: "CAP-MILL-1".to_owned(),
            beads: vec!["BD-621".to_owned(), "BD-622".to_owned()],
        }];
        let caps = capability_index(&cap_rows);
        let rows = [partner_row(
            "p-cap",
            "2026-12-01",
            (30, 90),
            &["CAP-MILL-1"],
            false,
            true,
        )];
        let lines = agreement_lines(&rows, &caps, CivilDate::parse("2027-01-01").unwrap());
        assert_eq!(lines[0].dependents, ["BD-621", "BD-622"]);
    }

    #[test]
    fn agreement_not_inside_coding_bead() {
        let cfg = sample_cfg(100);
        let day0 = days_from_civil(2026, 12, 1);
        let as_of = CivilDate::parse("2027-05-01").unwrap();
        let tr = tracker_for(&[("BD-621", "\"p50:4\",\"p90:9\"")], "2026-12-01T00:00:00Z");
        let p = Partner {
            id: "p-late".to_owned(),
            requested: day0,
            lead_time_days: (30, 120),
            dependents: vec!["BD-621".to_owned()],
            ratified: false,
        };
        let without = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: &[],
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        let with = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: std::slice::from_ref(&p),
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        let n_wo = without.nodes.iter().find(|n| n.key == "BD-621").unwrap();
        let n_w = with.nodes.iter().find(|n| n.key == "BD-621").unwrap();
        // Bead's own declared duration parameters are untouched by the partner row.
        assert_eq!((n_wo.p50, n_wo.p90, n_wo.class), (n_w.p50, n_w.p90, n_w.class));

        let idx_wo = without.nodes.iter().position(|n| n.key == "BD-621").unwrap();
        let idx_w = with.nodes.iter().position(|n| n.key == "BD-621").unwrap();
        let out_wo = run_once(&without, &cfg, &mut SplitMix64::new(cfg.seed), None);
        let out_w = run_once(&with, &cfg, &mut SplitMix64::new(cfg.seed), None);
        // BD-621's own drawn duration is identical (same node order: BD-621 precedes partner:p-late);
        // only its start time shifts past the partner node's finish.
        let dur_wo = out_wo.finish[idx_wo] - out_wo.start[idx_wo];
        let dur_w = out_w.finish[idx_w] - out_w.start[idx_w];
        assert!((dur_wo - dur_w).abs() < 1e-9, "duration changed: {dur_wo} vs {dur_w}");
        assert!(out_w.start[idx_w] > out_wo.start[idx_wo]);
    }

    #[test]
    fn report_dates_marked_forecast() {
        let cfg = sample_cfg(50);
        let day0 = days_from_civil(2026, 12, 1);
        let as_of = CivilDate::parse("2027-05-01").unwrap();
        let tr = tracker_for(&[("BD-621", "\"p50:3\",\"p90:5\"")], "2026-12-01T00:00:00Z");
        let p = Partner {
            id: "p1".to_owned(),
            requested: day0,
            lead_time_days: (30, 120),
            dependents: vec!["BD-621".to_owned()],
            ratified: false,
        };
        let m = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: std::slice::from_ref(&p),
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        let r = simulate(&m, &cfg);
        for line in render_text(&r).lines() {
            assert!(line.contains("forecast"), "line missing forecast: {line}");
        }
        assert!(render_json(&r).get("forecast").is_some());
    }

    #[test]
    fn as_of_printed_and_passed_to_model() {
        let cfg = sample_cfg(50);
        let day0 = days_from_civil(2026, 12, 1);
        let as_of = CivilDate::parse("2027-04-10").unwrap();
        let tr = tracker_for(&[("BD-621", "\"p50:3\",\"p90:5\"")], "2026-12-01T00:00:00Z");
        let p = Partner {
            id: "p1".to_owned(),
            requested: day0,
            lead_time_days: (30, 120),
            dependents: vec!["BD-621".to_owned()],
            ratified: false,
        };
        let m = build_as_of(
            &cfg,
            &Inputs {
                tracker_file: ".beads/issues.jsonl",
                tracker: &tr,
                partners: std::slice::from_ref(&p),
                capabilities: &[],
                day0,
            },
            Some(as_of.days()),
        )
        .unwrap();
        // Elapsed passed into conditional draw equals as_of - requested (130 days).
        assert_eq!(m.agreements[0].elapsed, 130.0);
        let r = simulate(&m, &cfg);
        assert_eq!(r.agreements[0].elapsed_days, 130);
        let text = render_text(&r);
        let first_line = text.lines().next().unwrap();
        assert!(first_line.contains("2027-04-10"), "header missing as_of: {first_line}");
        let json = render_json(&r);
        assert_eq!(
            json.get("as_of")
                .and_then(|v| v.get("date"))
                .and_then(|v| v.as_str()),
            Some("2027-04-10")
        );
    }

    #[test]
    fn sought_row_on_clock() {
        // B3D-WP-19-06: unratified row with granted = [] and real_source_data = true is scheduled
        // and reported late by the exact same rule as any other unratified row.
        let caps = CapabilityIndex::new();
        let row = partner_row("sought-mill", "2026-12-01", (30, 120), &["BD-621"], false, true);
        assert!(row.granted.is_empty() && row.real_source_data && !row.ratified);
        let as_of = CivilDate::parse("2027-04-01").unwrap();
        let lines = agreement_lines(std::slice::from_ref(&row), &caps, as_of);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].due.to_iso(), "2027-03-31");
        assert!(lines[0].late);
        assert_eq!(lines[0].elapsed_days, 121);
    }
}

#[cfg(test)]
mod props {
    use super::*;
    use crate::partners::PartnerRow;
    use crate::schedule::{SplitMix64, days_from_civil};

    #[test]
    fn due_and_late_consistent() {
        let caps = CapabilityIndex::new();
        let mut rng = SplitMix64::new(0x00BD_0623_2026_1204);
        let start = days_from_civil(2026, 1, 1);
        let span = days_from_civil(2031, 1, 1) - start;
        for i in 0..2_000_u32 {
            let req = CivilDate::from_days(start + (rng.next_u64() as i64).rem_euclid(span));
            let p50 = 1 + (rng.next_u64() % 400) as u32;
            let p90 = p50 + (rng.next_u64() % u64::from(401 - p50)) as u32;
            let delta = (rng.next_u64() % 1001) as i64 - 500;
            let as_of = req.add_days(delta);
            for ratified in [false, true] {
                let row = PartnerRow {
                    id: format!("p-{i}"),
                    data_scope: "prop".to_owned(),
                    terms: "0".repeat(64),
                    licence_tier: "T3".to_owned(),
                    labels: vec!["Internal".to_owned()],
                    worlds: vec!["Shadow".to_owned()],
                    retention: "30d".to_owned(),
                    erasure: "delete".to_owned(),
                    expires: "2035-12-31".to_owned(),
                    real_source_data: true,
                    real_outcome_claim: false,
                    real_action: false,
                    granted: Vec::new(),
                    requested: req.to_iso(),
                    lead_time_days: (p50, p90),
                    dependents: vec!["BD-621".to_owned()],
                    ratified,
                };
                let lines = agreement_lines(std::slice::from_ref(&row), &caps, as_of);
                assert_eq!(lines.len(), 1);
                let l = &lines[0];
                assert_eq!(l.due.days_since(req), i64::from(p90));
                assert_eq!(l.late, !ratified && as_of > l.due);
                assert_eq!(l.elapsed_days, as_of.days_since(req));
            }
        }
    }
}
