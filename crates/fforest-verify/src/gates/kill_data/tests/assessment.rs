//! The same threshold failure can have different support and consequences.
use super::*;

fn fired(input: &Kd01Input) -> KillAssessmentArtifact {
    let eval = evaluate_kd01(input, true).unwrap();
    assert!(eval.fired);
    let art = eval.assessment.unwrap();
    assert!(art.synthetic);
    assert_eq!(art.assessment.digest().unwrap(), art.assessment_digest);
    for (bytes, digest) in [
        (&art.support_p8, art.assessment.support),
        (&art.disposition_p8, art.assessment.disposition),
    ] {
        assert_eq!(
            canonical::encode(&canonical::decode(bytes).unwrap()).unwrap(),
            *bytes
        );
        assert_eq!(Digest32::derive(SUPPORT_DOMAIN, bytes), digest);
    }
    art
}

#[test]
fn assessment_replays_the_query_counts_and_actual_la_floor() {
    let mut input = base_kd01(25, 250, clean_ttpt());
    input.query_log.la_thresholds = Some(LaThresholds {
        min_counties: 13,
        min_valid_pairs: 130,
    });
    let a = fired(&input);
    for change in 0..5 {
        let mut x = input.clone();
        let q = &mut x.query_log;
        match change {
            0 => q.query_sql_sha256 = sha256(b"another query"),
            1 => q.w_la_counties -= 1,
            2 => q.w_la_valid_pairs -= 1,
            3 => q.la_thresholds.as_mut().unwrap().min_counties += 1,
            _ => q.la_thresholds.as_mut().unwrap().min_valid_pairs += 1,
        }
        let b = fired(&x);
        assert_ne!(
            a.assessment.support, b.assessment.support,
            "change {change}"
        );
        assert_ne!(a.assessment_digest, b.assessment_digest);
        assert_eq!(a.disposition_p8, b.disposition_p8);
    }
    let doc = canonical::decode(&a.support_p8).unwrap();
    for (key, val) in input.query_log.to_value().as_object().unwrap() {
        // Compare the canonical bytes so object field order is immaterial.
        assert_eq!(
            canonical::encode(doc.get(key).unwrap()).unwrap(),
            canonical::encode(val).unwrap()
        );
    }
    assert_eq!(doc.get("wedge_measurements"), Some(&Value::Null));
}

fn failed_prices() -> Kd01Input {
    base_kd01(
        20,
        200,
        vec![obs_issue("jan", 3, 4, true), obs_issue("mar", 3, 4, false)],
    )
}

#[test]
fn assessment_retains_the_calendar_without_copying_a_notice() {
    let input = failed_prices();
    let initial = fired(&input);
    for change in 0..4 {
        let mut x = input.clone();
        match change {
            0 => x.ttpt_issues[0] = obs_issue("jan", 4, 4, true),
            1 => x.ttpt_issues[0] = obs_issue("jan", 3, 4, false),
            2 => x.ttpt_issues.insert(
                0,
                TtptIssue {
                    issue_id: "nov".into(),
                    status: TtptIssueStatus::Pending268,
                },
            ),
            _ => {
                x.ttpt_issues[0].status = TtptIssueStatus::Observed {
                    share: TtptRedactedShare::new(3, 0, 1),
                    archived: true,
                }
            }
        }
        let changed = fired(&x);
        assert_ne!(initial.assessment.support, changed.assessment.support);
        assert_eq!(initial.disposition_p8, changed.disposition_p8);
    }
    let suspended = |release| {
        let mut x = input.clone();
        let notice = sample_snapshot("tfs.ttpt", release, b"publisher notice text");
        x.ttpt_issues[0].status = TtptIssueStatus::Suspended {
            notice_snapshot: Box::new(notice),
        };
        fired(&x)
    };
    let a = suspended("first");
    let b = suspended("second");
    assert_ne!(a.assessment.support, b.assessment.support);
    let text = std::str::from_utf8(&a.support_p8).unwrap();
    assert!(!text.contains("publisher notice text") && !text.contains("mirror-role"));
    let doc = canonical::decode(&a.support_p8).unwrap();
    let rows = doc.get("ttpt_evidence").unwrap().as_array().unwrap();
    assert_eq!(rows[0].get("notice_release"), Some(&Value::str("first")));
    assert_eq!(rows[1].get("denominator"), Some(&4u128.to_value()));
}

#[test]
fn assessment_disposition_uses_only_the_actual_fallback_sources_and_replay() {
    let input = failed_prices();
    let a = fired(&input);
    let mut x = input.clone();
    x.gulf_south_sources.clear();
    x.tx_sources.reverse();
    x.la_sources.push(input.la_sources[0].clone());
    assert_eq!(a, fired(&x));
    x.frozen_ttpt_snapshot = SnapshotId(Digest32([9; 32]));
    let b = fired(&x);
    assert_eq!(a.assessment.support, b.assessment.support);
    assert_ne!(a.assessment.disposition, b.assessment.disposition);
    let doc = canonical::decode(&b.disposition_p8).unwrap();
    assert_eq!(
        doc.get("frozen_ttpt_snapshot"),
        Some(&x.frozen_ttpt_snapshot.to_value())
    );
    assert_eq!(
        doc.get("current_prices_indeterminate"),
        Some(&Value::Bool(true))
    );
    x.la_sources = vec!["usfs.fia.la.new".into()];
    let c = fired(&x);
    assert_eq!(b.assessment.support, c.assessment.support);
    assert_ne!(b.assessment_digest, c.assessment_digest);
    let mut tx = base_kd01(19, 200, clean_ttpt());
    let d = fired(&tx);
    tx.frozen_ttpt_snapshot = x.frozen_ttpt_snapshot;
    tx.tx_sources.clear();
    assert_eq!(d, fired(&tx));
    let doc = canonical::decode(&d.disposition_p8).unwrap();
    assert_eq!(doc.get("frozen_ttpt_snapshot"), Some(&Value::Null));
    assert_eq!(
        doc.get("active_fia_states"),
        Some(&Value::Array(GULF_SOUTH_FIA_POOL.map(Value::str).to_vec()))
    );
    assert!(
        evaluate_kd01(&base_kd01(20, 200, clean_ttpt()), true)
            .unwrap()
            .assessment
            .is_none()
    );
}

#[test]
fn assessment_refuses_duplicate_periods_and_coordinate_fields() {
    let mut input = failed_prices();
    input.ttpt_issues[1].issue_id = "jan".into();
    assert_eq!(evaluate_kd01(&input, true).unwrap_err().code(), REF_218);
    let mut bad = failed_prices();
    bad.la_sources.push("PREV_TRE_CN".into());
    assert_eq!(
        evaluate_kd01(&bad, true).unwrap_err().code(),
        fforest_core::refusal::REF_252
    );
    let mut x = failed_prices();
    x.ttpt_issues[0].issue_id = "LAT".into();
    assert_eq!(
        evaluate_kd01(&x, true).unwrap_err().code(),
        fforest_core::refusal::REF_252
    );
}

#[test]
fn assessment_requires_only_selected_sources_and_a_pinned_query() {
    let mut input = failed_prices();
    input.frozen_ttpt_snapshot = SnapshotId(Digest32::default());
    assert_eq!(
        evaluate_kd01(&input, true).unwrap_err().code(),
        fforest_core::refusal::REF_258
    );
    let mut tx = base_kd01(19, 200, clean_ttpt());
    tx.frozen_ttpt_snapshot = input.frozen_ttpt_snapshot;
    let expected = fired(&tx);
    tx.la_sources.push("unused\nkey".into());
    assert_eq!(fired(&tx), expected);
    for change in 0..6 {
        let mut invalid = tx.clone();
        match change {
            0 => invalid.gulf_south_sources.clear(),
            1 => invalid.gulf_south_sources.push("bad\nkey".into()),
            2 => invalid.query_log.sqlite3_sha256 = Sha256::default(),
            3 => invalid.query_log.query_sql_sha256 = Sha256::default(),
            4 => invalid.ttpt_issues[1].issue_id = " ".into(),
            _ => invalid.query_log.evalid = "a\nb".into(),
        }
        assert_eq!(
            evaluate_kd01(&invalid, true).unwrap_err().code(),
            REF_218,
            "change {change}"
        );
    }
    let direct = evaluate_kd01(&tx, false).unwrap().assessment.unwrap();
    assert!(!direct.synthetic);
    assert_ne!(direct.assessment_digest, expected.assessment_digest);
}
